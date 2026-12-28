use std::fs;
use std::error::Error;
use std::collections::{BTreeSet, HashMap};
use std::fs::File;
use csv::Reader;
use jiff::{civil::Date, ToSpan};

#[path = "../types.rs"]
mod types;
use crate::types::{TrainsPerMonthEntry, CommuterLine, KeyIdentifier, TrainCategory, TrainCategorySimple, TrainEntry, TrainType, TrainsPerDayEntry, DelayCategory, TrainsDelayedEntry, TrainDelayEntry};

struct Writers {
    writer_type: csv::Writer<File>,
    writer_category: csv::Writer<File>,
    writer_category_simple: csv::Writer<File>,
    writer_commuter_line: csv::Writer<File>,
}

impl Writers {
    fn writer(&mut self, key: KeyIdentifier) -> Result<&mut csv::Writer<File>, csv::Error> {
        match key {
            KeyIdentifier::TrainType(_) => Ok(&mut self.writer_type),
            KeyIdentifier::TrainCategory(_) => Ok(&mut self.writer_category),
            KeyIdentifier::TrainCategorySimple(_) => Ok(&mut self.writer_category_simple),
            KeyIdentifier::CommuterLine(_) => Ok(&mut self.writer_commuter_line),
        }
    }

    fn flush(&mut self) -> Result<(), Box<dyn Error>> {
        self.writer_type.flush()?;
        self.writer_category.flush()?;
        self.writer_category_simple.flush()?;
        self.writer_commuter_line.flush()?;
        Ok(())
    }
}

fn writers(name: &str) -> Result<Writers, Box<dyn Error>> {
    Ok(Writers {
        writer_type: csv::Writer::from_path(format!("./../data/analyzed/{}_type.csv", name))?,
        writer_category: csv::Writer::from_path(format!("./../data/analyzed/{}_category.csv", name))?,
        writer_category_simple: csv::Writer::from_path(format!("./../data/analyzed/{}_category_simple.csv", name))?,
        writer_commuter_line: csv::Writer::from_path(format!("./../data/analyzed/{}_commuter_line.csv", name))?,
    })
}

fn calculate_trains_per_day() -> Result<(), Box<dyn Error>> {
    let mut writers = writers("trains_per_day")?;
    let mut writers_average_and_median = crate::writers("average_median_trains_per_day")?;

    for file in get_files()? {
        let mut reader = Reader::from_path(file)?;
        let mut trains_per_day: HashMap<(Date, KeyIdentifier), u32> = HashMap::new();
        let mut trains_in_month: HashMap<(String, KeyIdentifier), (i8, Vec<u32>)> = HashMap::new();
        let mut date_range: Option<(Date, Date)> = None;

        for result in reader.deserialize() {
            let train: TrainEntry = result?;
            let date = train.departure_date;
            date_range = Some(match date_range {
                Some((first, last)) => (first.min(date), last.max(date)),
                None => (date, date),
            });

            *trains_per_day.entry((train.departure_date, KeyIdentifier::TrainType(train.train_type))).or_insert(0) += 1;
            *trains_per_day.entry((train.departure_date, KeyIdentifier::TrainCategory(train.train_category))).or_insert(0) += 1;
            *trains_per_day.entry((train.departure_date, KeyIdentifier::TrainCategorySimple(train.train_category_simple))).or_insert(0) += 1;

            if train.commuter_line_id.is_some() {
                *trains_per_day.entry((train.departure_date, KeyIdentifier::CommuterLine(train.commuter_line_id.unwrap()))).or_insert(0) += 1;
            }
        }

        if let Some((first_date, last_date)) = date_range {
            fill_missing_values(&mut trains_per_day, first_date, last_date)?;
        }

        let mut entries: Vec<_> = trains_per_day.into_iter().collect();
        entries.sort_by_key(|((date, _), _)| *date);
        entries.sort_by_key(|((month_year, key), _)| (month_year.clone(), key.clone()));

        for ((date, key), value) in entries {
            writers.writer(key.clone())?.serialize(TrainsPerDayEntry {
                date,
                key: key.clone(),
                value,
            })?;

            let month_year = format!("{0}-{1:02}", date.year(), date.month());

            trains_in_month
                .entry((month_year.clone(), key))
                .or_insert((date.days_in_month(), Vec::new()))
                .1.push(value);
        }

        let mut entries_for_math: Vec<_> = trains_in_month.into_iter().collect();
        entries_for_math.sort_by_key(|((month_year, key), (_, _))| (month_year.clone(), key.clone()));

        for ((year_month, key), value) in entries_for_math {
            let mut values = value.1.clone();
            values.sort();

            writers_average_and_median.writer(key.clone())?.serialize(TrainsPerMonthEntry {
                year_month: year_month.clone(),
                key: key.clone(),
                average: Some((value.1.iter().sum::<u32>() as f64 / value.0 as f64).round() as u32),
                median: calculate_median(values.iter().map(|v| *v as f64).collect()).and_then(|v| Some(v as u32)),
            })?;
        }
    }

    writers.flush()?;
    writers_average_and_median.flush()?;

    Ok(())
}

fn get_dates(
    entries: &[((Date, KeyIdentifier, DelayCategory), u32)],
) -> (Vec<(i16, i8, i8)>, Vec<(i16, i8)>, Vec<i16>) {
    let mut days = BTreeSet::new();
    let mut months = BTreeSet::new();
    let mut years = BTreeSet::new();

    for ((date, _, _), _) in entries {
        days.insert((date.year(), date.month(), date.day()));
        months.insert((date.year(), date.month()));
        years.insert(date.year());
    }

    (
        days.into_iter().collect(),
        months.into_iter().collect(),
        years.into_iter().collect(),
    )
}

fn form_train_delay_entry(year: i16, month: Option<i8>, day: Option<i8>, key: KeyIdentifier, delay_entries: Vec<(&(Date, KeyIdentifier), &Vec<i64>)>) -> TrainDelayEntry
{
    let (all_entries, non_negative_entries, non_on_time_entries) = get_delay_entries(&delay_entries, &key);

    TrainDelayEntry {
        year,
        month,
        day,
        key: key.clone(),

        total_delay: all_entries.iter().sum::<f64>() as i64,
        average_delay: calculate_average(&all_entries),
        median_delay: calculate_median(all_entries),
        average_non_negative_delay: calculate_average(&non_negative_entries),
        median_non_negative_delay: calculate_median(non_negative_entries),
        average_non_on_time_delay: calculate_average(&non_on_time_entries),
        median_non_on_time_delay: calculate_median(non_on_time_entries),
    }
}

fn calculate_average(all_entries: &Vec<f64>) -> Option<i64> {
    if all_entries.len() == 0 {
        None
    } else {
        Some((all_entries.iter().sum::<f64>() / all_entries.len() as f64).round() as i64)
    }
}

fn calculate_trains_delayed_entry() -> Result<(), Box<dyn Error>> {
    let mut writers_per_day = writers("delayed_trains_per_day")?;
    let mut writers_per_month = writers("delayed_trains_per_month")?;
    let mut writers_per_year = writers("delayed_trains_per_year")?;

    let mut writers_delay_per_year = writers("delay_per_year")?;
    let mut writers_delay_per_month = writers("delay_per_month")?;
    let mut writers_delay_per_day = writers("delay_per_day")?;

    for file in get_files()? {
        let mut reader = Reader::from_path(file)?;
        let mut trains_delayed_per_day: HashMap<(Date, KeyIdentifier, DelayCategory), u32> = HashMap::new();
        let mut all_trains_per_day: HashMap<(Date, KeyIdentifier), u32> = HashMap::new();
        let mut delay_values_per_day: HashMap<(Date, KeyIdentifier), Vec<i64>> = HashMap::new();

        get_delay_data(&mut reader, &mut trains_delayed_per_day, &mut all_trains_per_day, &mut delay_values_per_day)?;

        let mut trains_delayed_per_day_entries: Vec<_> = trains_delayed_per_day.into_iter().collect();
        trains_delayed_per_day_entries.sort_by_key(|((date, key, cat), _)| (date.clone(), key.clone(), cat.clone()));

        let (year_month_day, year_months, years) = get_dates(&trains_delayed_per_day_entries);

        for ((date, key, category), count) in trains_delayed_per_day_entries.iter() {
            let all = all_trains_per_day.get(&(*date, key.clone())).unwrap_or(&0);

            writers_per_day.writer(key.clone())?.serialize(TrainsDelayedEntry {
                year: date.year(),
                month: Some(date.month()),
                day: Some(date.day()),
                key: key.clone(),
                delay_category: category.clone(),
                value: *count,
                all: *all,
                // this is times a 1000 so that we can store a XX.YY% value in an integer
                // I could use a float or a decimal, but either would be more work and complication
                percentage_of_all: ((*count as f64 / *all as f64) * 10000.0).round() as u32,
            })?;
        }

        for year_month in year_months.clone() {
            let year = year_month.0;
            let month = year_month.1;

            let mut trains_delayed_per_day_filtered_entries = trains_delayed_per_day_entries
                .iter()
                .filter(|((date, _, _), _)| date.year() == year && date.month() == month)
                .collect::<Vec<_>>();

            trains_delayed_per_day_filtered_entries.sort_by_key(|((date, key, cat), _)| (date.clone(), key.clone(), cat.clone()));

            let unique_keys = trains_delayed_per_day_filtered_entries.iter().map(|((_, key, _), _)| key).collect::<BTreeSet<_>>();
            let unique_delay_categories = trains_delayed_per_day_filtered_entries.iter().map(|((_, _, category), _)| category).collect::<BTreeSet<_>>();

            for key in unique_keys {
                for category in unique_delay_categories.iter() {
                    let value = trains_delayed_per_day_filtered_entries.iter()
                        .filter(|((_, key_, category_), _)| key_ == key && category_ == category.clone())
                        .map(|((_, _, _), v)| v)
                        .sum();
                    let all = all_trains_per_day.iter()
                        .filter(|((date, key_), _)| date.year() == year && date.month() == month && key_ == key)
                        .map(|((_, _), v)| v)
                        .sum();

                    writers_per_month.writer(key.clone())?.serialize(TrainsDelayedEntry {
                        year,
                        month: Some(month),
                        day: None,
                        key: key.clone(),
                        delay_category: category.clone().clone(),
                        value,
                        all,
                        percentage_of_all: ((value as f64 / all as f64) * 10000.0).round() as u32,
                    })?;
                }
            }
        }

        for year in years.clone() {
            let mut trains_delayed_per_day_filtered_entries = trains_delayed_per_day_entries
                .iter()
                .filter(|((date, _, _), _)| date.year() == year)
                .collect::<Vec<_>>();
            trains_delayed_per_day_filtered_entries.sort_by_key(|((date, key, cat), _)| (date.clone(), key.clone(), cat.clone()));

            let unique_keys = trains_delayed_per_day_filtered_entries.iter().map(|((_, key, _), _)| key).collect::<BTreeSet<_>>();
            let unique_delay_categories = trains_delayed_per_day_filtered_entries.iter().map(|((_, _, category), _)| category).collect::<BTreeSet<_>>();

            for key in unique_keys {
                for category in unique_delay_categories.iter() {
                    let value = trains_delayed_per_day_filtered_entries.iter()
                        .filter(|((_, key_, category_), _)| key_ == key && category_ == category.clone())
                        .map(|((_, _, _), v)| v)
                        .sum();
                    let all = all_trains_per_day.iter()
                        .filter(|((date, key_), _)| date.year() == year && key_ == key)
                        .map(|((_, _), v)| v)
                        .sum();

                    writers_per_year.writer(key.clone())?.serialize(TrainsDelayedEntry {
                        year,
                        month: None,
                        day: None,
                        key: key.clone(),
                        delay_category: category.clone().clone(),
                        value,
                        all,
                        percentage_of_all: ((value as f64 / all as f64) * 10000.0).round() as u32
                    })?;
                }
            }
        }

        for (year, month, day) in year_month_day.clone()  {
            let mut delay_entries = delay_values_per_day
                .iter()
                .filter(|((date, _), _)| date.year() == year && date.month() == month && date.day() == day)
                .collect::<Vec<_>>();
            delay_entries.sort_by_key(|((date, key), _)| (date, key));

            let mut unique_keys = delay_entries
                .iter()
                .map(|((_, key), _)| key).collect::<BTreeSet<_>>();

            for key in unique_keys {
                writers_delay_per_day.writer(key.clone())?.serialize(
                    form_train_delay_entry(year, Some(month), Some(day), key.clone(), delay_entries.clone())
                )?;
            }
        }

        for year_month in year_months.clone()  {
            let year = year_month.0;
            let month = year_month.1;

            let mut delay_entries = delay_values_per_day
                .iter()
                .filter(|((date, _), _)| date.year() == year && date.month() == month)
                .collect::<Vec<_>>();
            delay_entries.sort_by_key(|((date, key), _)| (date, key));

            let mut unique_keys = delay_entries
                .iter()
                .map(|((_, key), _)| key).collect::<BTreeSet<_>>();

            for key in unique_keys {
                writers_delay_per_month.writer(key.clone())?.serialize(
                    form_train_delay_entry(year, Some(month), None, key.clone(), delay_entries.clone())
                )?;
            }
        }

        for year in years.clone()  {
            let mut delay_entries = delay_values_per_day
                .iter()
                .filter(|((date, _), _)| date.year() == year)
                .collect::<Vec<_>>();
            delay_entries.sort_by_key(|((date, key), _)| (date, key));

            let mut unique_keys = delay_entries
                .iter()
                .map(|((_, key), _)| key).collect::<BTreeSet<_>>();

            for key in unique_keys {
                writers_delay_per_year.writer(key.clone())?.serialize(
                    form_train_delay_entry(year, None, None, key.clone(), delay_entries.clone())
                )?;

            }
        }
    }

    writers_per_day.flush()?;
    writers_per_month.flush()?;
    writers_per_year.flush()?;

    writers_delay_per_year.flush()?;
    writers_delay_per_month.flush()?;
    writers_delay_per_day.flush()?;

    Ok(())
}

fn get_delay_entries(
    delay_entries: &[(&(Date, KeyIdentifier), &Vec<i64>)],
    key: &KeyIdentifier,
) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let mut values: Vec<i64> = Vec::new();

    for ((_, entry_key), delays) in delay_entries {
        if entry_key == key {
            values.extend(delays.iter().copied());
        }
    }

    values.sort_unstable();

    let all = values.iter().map(|&value| value as f64).collect();
    let non_negative = values.iter()
        .copied()
        .filter(|&value| value >= 0)
        .map(|value| value as f64)
        .collect();
    let non_on_time = values.iter()
        .copied()
        .filter(|&value| value > 5)
        .map(|value| value as f64)
        .collect();

    (all, non_negative, non_on_time)
}

fn get_delay_data(reader: &mut Reader<File>, trains_delayed_per_day: &mut HashMap<(Date, KeyIdentifier, DelayCategory), u32>, all_trains_per_day: &mut HashMap<(Date, KeyIdentifier), u32>, delay_values_per_day: &mut HashMap<(Date, KeyIdentifier), Vec<i64>>) -> Result<(), Box<dyn Error>> {
    for result in reader.deserialize() {
        let train: TrainEntry = result?;
        let delay_option = train.last_delay;

        if delay_option.is_none() {
            continue;
        }

        let delay = delay_option.unwrap();
        let delay_category = get_delay_category(delay);

        *trains_delayed_per_day
            .entry((train.departure_date, KeyIdentifier::TrainType(train.train_type), delay_category.clone()))
            .or_insert(0) += 1;
        *trains_delayed_per_day
            .entry((train.departure_date, KeyIdentifier::TrainCategory(train.train_category), delay_category.clone()))
            .or_insert(0) += 1;
        *trains_delayed_per_day
            .entry((train.departure_date, KeyIdentifier::TrainCategorySimple(train.train_category_simple), delay_category.clone()))
            .or_insert(0) += 1;

        if train.last_delay.is_some() {
            delay_values_per_day
                .entry((train.departure_date, KeyIdentifier::TrainType(train.train_type)))
                .or_insert(vec![]).push(train.last_delay.unwrap());
            delay_values_per_day
                .entry((train.departure_date, KeyIdentifier::TrainCategory(train.train_category)))
                .or_insert(vec![]).push(train.last_delay.unwrap());
            delay_values_per_day
                .entry((train.departure_date, KeyIdentifier::TrainCategorySimple(train.train_category_simple)))
                .or_insert(vec![]).push(train.last_delay.unwrap());
        }

        *all_trains_per_day
            .entry((train.departure_date, KeyIdentifier::TrainType(train.train_type)))
            .or_insert(0) += 1;

        *all_trains_per_day
            .entry((train.departure_date, KeyIdentifier::TrainCategory(train.train_category)))
            .or_insert(0) += 1;

        *all_trains_per_day
            .entry((train.departure_date, KeyIdentifier::TrainCategorySimple(train.train_category_simple)))
            .or_insert(0) += 1;

        if train.commuter_line_id.is_some() {
            *trains_delayed_per_day
                .entry((train.departure_date, KeyIdentifier::CommuterLine(train.commuter_line_id.unwrap()), delay_category.clone()))
                .or_insert(0) += 1;

            *all_trains_per_day
                .entry((train.departure_date, KeyIdentifier::CommuterLine(train.commuter_line_id.unwrap())))
                .or_insert(0) += 1;

            if train.last_delay.is_some() {
                delay_values_per_day
                    .entry((train.departure_date, KeyIdentifier::CommuterLine(train.commuter_line_id.unwrap())))
                    .or_insert(vec![]).push(train.last_delay.unwrap());
            }
        }
    }
    Ok(())
}

fn get_delay_category(delay: i64) -> DelayCategory {
    if delay <= 5 {
        return DelayCategory::OnTime
    }

    if delay <= 10 {
        return DelayCategory::FiveToTen;
    }

    if delay <= 15 {
        return DelayCategory::TenToFifteen;
    }

    if delay <= 30 {
        return DelayCategory::FifteenToThirty;
    }

    if delay <= 60 {
        return DelayCategory::ThirtyToSixty;
    }

    DelayCategory::SixtyPlus
}

fn calculate_median(vector: Vec<f64>) -> Option<i64> {
    if vector.is_empty() {
        return None;
    }

    if vector.len() % 2 == 1 {
        Some(vector[vector.len() / 2].round() as i64)
    } else {
        let first_val = vector.get(vector.len() / 2 - 1).unwrap();
        let second_val = vector.get(vector.len() / 2).unwrap();

        Some(((first_val + second_val) / 2f64).round() as i64)
    }
}

fn fill_missing_values(
    trains_per_day: &mut HashMap<(Date, KeyIdentifier), u32>,
    first_date: Date,
    last_date: Date,
) -> Result<(), jiff::Error> {
    let keys = [
        KeyIdentifier::TrainType(TrainType::IC),
        KeyIdentifier::TrainType(TrainType::S),
        KeyIdentifier::TrainType(TrainType::HL),
        KeyIdentifier::TrainType(TrainType::HDM),
        KeyIdentifier::TrainType(TrainType::T),
        KeyIdentifier::TrainCategory(TrainCategory::PassengerLongDistance),
        KeyIdentifier::TrainCategory(TrainCategory::PassengerCommuter),
        KeyIdentifier::TrainCategory(TrainCategory::PassengerRailBus),
        KeyIdentifier::TrainCategory(TrainCategory::Cargo),
        KeyIdentifier::TrainCategorySimple(TrainCategorySimple::Passenger),
        KeyIdentifier::TrainCategorySimple(TrainCategorySimple::Cargo),
        KeyIdentifier::CommuterLine(CommuterLine::A),
        KeyIdentifier::CommuterLine(CommuterLine::D),
        KeyIdentifier::CommuterLine(CommuterLine::E),
        KeyIdentifier::CommuterLine(CommuterLine::G),
        KeyIdentifier::CommuterLine(CommuterLine::H),
        KeyIdentifier::CommuterLine(CommuterLine::I),
        KeyIdentifier::CommuterLine(CommuterLine::K),
        KeyIdentifier::CommuterLine(CommuterLine::L),
        KeyIdentifier::CommuterLine(CommuterLine::M),
        KeyIdentifier::CommuterLine(CommuterLine::O),
        KeyIdentifier::CommuterLine(CommuterLine::P),
        KeyIdentifier::CommuterLine(CommuterLine::R),
        KeyIdentifier::CommuterLine(CommuterLine::T),
        KeyIdentifier::CommuterLine(CommuterLine::U),
        KeyIdentifier::CommuterLine(CommuterLine::V),
        KeyIdentifier::CommuterLine(CommuterLine::X),
        KeyIdentifier::CommuterLine(CommuterLine::Y),
        KeyIdentifier::CommuterLine(CommuterLine::Z),
    ];

    if first_date > last_date {
        return Ok(());
    }

    let mut date = first_date;
    loop {
        for key in &keys {
            trains_per_day.entry((date, key.clone())).or_insert(0);
        }

        if date == last_date {
            break;
        }
        date = date.checked_add(1.days())?;
    }

    Ok(())
}

fn get_files() -> Result<Vec<String>, Box<dyn Error>> {
    let mut paths: Vec<_> = fs::read_dir("./../data/processed")?
        .map(|r| r.unwrap().path().display().to_string())
        .collect();

    paths.sort_by_key(|entry| entry.to_string());

    Ok(paths)
}

fn main() {
    calculate_trains_per_day().unwrap();
    calculate_trains_delayed_entry().unwrap();
}