use std::fs;
use std::error::Error;
use std::collections::{HashMap, HashSet};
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
        writer_type: csv::Writer::from_path(format!("./data/analyzed/{}_type.csv", name))?,
        writer_category: csv::Writer::from_path(format!("./data/analyzed/{}_category.csv", name))?,
        writer_category_simple: csv::Writer::from_path(format!("./data/analyzed/{}_category_simple.csv", name))?,
        writer_commuter_line: csv::Writer::from_path(format!("./data/analyzed/{}_commuter_line.csv", name))?,
    })
}

fn calculate_trains_per_day() -> Result<(), Box<dyn Error>> {
    let mut writers = writers("trains_per_day")?;
    let mut writers_average = crate::writers("average_trains_per_day")?;
    let mut writers_median = crate::writers("median_trains_per_day")?;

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
        entries_for_math.sort_by_key(|((month_year, _), (_, _))| month_year.clone());

        for ((year_month, key), value) in entries_for_math {
            writers_average.writer(key.clone())?.serialize(TrainsPerMonthEntry {
                year_month: year_month.clone(),
                key: key.clone(),
                value: Some((value.1.iter().sum::<u32>() as f64 / value.0 as f64).round() as u32),
            })?;

            writers_median.writer(key.clone())?.serialize(TrainsPerMonthEntry {
                year_month,
                key: key.clone(),
                value: calculate_median(value.1.clone().iter().map(|v| *v as f64).collect()).unwrap().and_then(|v| Some(v as u32)),
            })?;
        }
    }

    writers.flush()?;
    writers_average.flush()?;
        writers_median.flush()?;

    Ok(())
}

fn get_dates(trains_delayed_per_day_entries: Vec<((Date, KeyIdentifier, DelayCategory), u32)>) -> (Vec<(i16, i8, i8)>, Vec<(i16, i8)>, Vec<i16>) {
    let mut year_month_days: Vec<(i16, i8, i8)> = Vec::new();
    let mut year_months: Vec<(i16, i8)> = Vec::new();
    let mut years: Vec<i16> = Vec::new();

    for ((date, key, category), count) in trains_delayed_per_day_entries.iter() {
        if ! year_month_days.contains(&(date.year(), date.month(), date.day())) {
            year_month_days.push((date.year(), date.month(), date.day()));
        }

        if ! year_months.contains(&(date.year(), date.month())) {
            year_months.push((date.year(), date.month()));
        }

        if ! years.contains(&date.year()) {
            years.push(date.year());
        }
    }

    year_month_days.sort();
    year_months.sort();
    years.sort();

    return (year_month_days, year_months, years)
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
        trains_delayed_per_day_entries.sort_by_key(|((date, _, _), _)| date.clone());

        let (year_month_day, year_months, years) = get_dates(trains_delayed_per_day_entries.clone());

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

            let trains_delayed_per_day_filtered_entries = trains_delayed_per_day_entries
                .iter()
                .filter(|((date, _, _), _)| date.year() == year && date.month() == month)
                .collect::<Vec<_>>();

            let unique_keys = trains_delayed_per_day_filtered_entries.iter().map(|((_, key, _), _)| key).collect::<HashSet<_>>();
            let unique_delay_categories = trains_delayed_per_day_filtered_entries.iter().map(|((_, _, category), _)| category).collect::<HashSet<_>>();

            for key in unique_keys {
                for category in unique_delay_categories.iter() {
                    let value = trains_delayed_per_day_entries.iter()
                        .filter(|((_, key_, category_), _)| key_ == key && category_ == category.clone())
                        .map(|((_, _, _), v)| v)
                        .sum();
                    let all = all_trains_per_day.iter()
                        .filter(|((_, key_), _)| key_ == key)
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
            let trains_delayed_per_day_filtered_entries = trains_delayed_per_day_entries
                .iter()
                .filter(|((date, _, _), _)| date.year() == year)
                .collect::<Vec<_>>();

            let unique_keys = trains_delayed_per_day_filtered_entries.iter().map(|((_, key, _), _)| key).collect::<HashSet<_>>();
            let unique_delay_categories = trains_delayed_per_day_filtered_entries.iter().map(|((_, _, category), _)| category).collect::<HashSet<_>>();

            for key in unique_keys {
                for category in unique_delay_categories.iter() {
                    let value = trains_delayed_per_day_entries.iter()
                        .filter(|((_, key_, category_), _)| key_ == key && category_ == category.clone())
                        .map(|((_, _, _), v)| v)
                        .sum();
                    let all = all_trains_per_day.iter()
                        .filter(|((_, key_), _)| key_ == key)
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
            let delay_entries = delay_values_per_day
                .iter()
                .filter(|((date, _), _)| date.year() == year && date.month() == month && date.day() == day)
                .collect::<Vec<_>>();

            let unique_keys = delay_entries.iter().map(|((_, key), _)| key).collect::<HashSet<_>>();

            for key in unique_keys {
                let (all_entries, non_negative_entries, non_on_time_entries) = get_delay_entries(delay_entries.clone(), key);

                writers_delay_per_day.writer(key.clone())?.serialize(TrainDelayEntry {
                    year,
                    month: Some(month),
                    day: Some(day),
                    key: key.clone(),

                    average_delay: Some((all_entries.iter().sum::<f64>() / all_entries.len() as f64) as i64),
                    median_delay: calculate_median(all_entries)?.and_then(|median| Some(median as i64)),
                    average_non_negative_delay: Some((non_negative_entries.iter().sum::<f64>() / non_negative_entries.len() as f64) as i64),
                    median_non_negative_delay: calculate_median(non_negative_entries)?.and_then(|median| Some(median as i64)),
                    average_non_on_time_delay: Some((non_on_time_entries.iter().sum::<f64>() / non_on_time_entries.len() as f64) as i64),
                    median_non_on_time_delay: calculate_median(non_on_time_entries)?.and_then(|median| Some(median as i64)),
                })?;
            }
        }

        for year_month in year_months.clone()  {
            let year = year_month.0;
            let month = year_month.1;

            let delay_entries = delay_values_per_day
                .iter()
                .filter(|((date, _), _)| date.year() == year && date.month() == month)
                .collect::<Vec<_>>();

            let unique_keys = delay_entries.clone().iter().map(|((_, key), _)| key).collect::<HashSet<_>>();

            for key in unique_keys {
                let (all_entries, non_negative_entries, non_on_time_entries) = get_delay_entries(delay_entries.clone(), key);

                writers_delay_per_month.writer(key.clone())?.serialize(TrainDelayEntry {
                    year,
                    month: Some(month),
                    day: None,
                    key: key.clone(),

                    average_delay: Some((all_entries.iter().sum::<f64>() / all_entries.len() as f64) as i64),
                    median_delay: calculate_median(all_entries)?.and_then(|median| Some(median as i64)),
                    average_non_negative_delay: Some((non_negative_entries.iter().sum::<f64>() / non_negative_entries.len() as f64) as i64),
                    median_non_negative_delay: calculate_median(non_negative_entries)?.and_then(|median| Some(median as i64)),
                    average_non_on_time_delay: Some((non_on_time_entries.iter().sum::<f64>() / non_on_time_entries.len() as f64) as i64),
                    median_non_on_time_delay: calculate_median(non_on_time_entries)?.and_then(|median| Some(median as i64)),
                })?;
            }
        }

        for year in years.clone()  {
            let delay_entries = delay_values_per_day
                .iter()
                .filter(|((date, _), _)| date.year() == year)
                .collect::<Vec<_>>();

            let unique_keys = delay_entries.iter().map(|((_, key), _)| key).collect::<HashSet<_>>();

            for key in unique_keys {
                let (all_entries, non_negative_entries, non_on_time_entries) = get_delay_entries(delay_entries.clone(), key);

                writers_delay_per_year.writer(key.clone())?.serialize(TrainDelayEntry {
                    year,
                    month: None,
                    day: None,
                    key: key.clone(),

                    average_delay: Some((all_entries.iter().sum::<f64>() / all_entries.len() as f64) as i64),
                    median_delay: calculate_median(all_entries)?.and_then(|median| Some(median as i64)),
                    average_non_negative_delay: Some((non_negative_entries.iter().sum::<f64>() / non_negative_entries.len() as f64) as i64),
                    median_non_negative_delay: calculate_median(non_negative_entries)?.and_then(|median| Some(median as i64)),
                    average_non_on_time_delay: Some((non_on_time_entries.iter().sum::<f64>() / non_on_time_entries.len() as f64) as i64),
                    median_non_on_time_delay: calculate_median(non_on_time_entries)?.and_then(|median| Some(median as i64)),
                })?;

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

fn get_delay_entries(delay_entries: Vec<(&(Date, KeyIdentifier), &Vec<i64>)>, key: &KeyIdentifier) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let mut all_entries = Vec::new();

    delay_entries
        .iter()
        .filter(|((_, key2), _)| key2 == key)
        .for_each(|(_, vec)| all_entries.append(&mut vec.clone().clone()));

    all_entries.sort();

    let mut non_negative_entries = all_entries.iter().filter(|&&value| value >= 0).collect::<Vec<_>>();
    let mut non_on_time_entries = all_entries.iter().filter(|&&value| value >= 5).collect::<Vec<_>>();

    non_negative_entries.sort();
    non_on_time_entries.sort();

    let all_entries_casted = all_entries.iter().map(|&value| value as f64).collect::<Vec<_>>();
    let non_negative_entries_casted = non_negative_entries.iter().map(|&value| *value as f64).collect::<Vec<_>>();
    let non_on_time_entries_casted = non_on_time_entries.iter().map(|&value| *value as f64).collect::<Vec<_>>();

    (all_entries_casted, non_negative_entries_casted, non_on_time_entries_casted)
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

fn calculate_median(vector: Vec<f64>) -> Result<Option<f64>, Box<dyn Error>> {
    // keys: 0 1 3 4 5 6 -> here the middle would be (3 + 4) / 2
    // keys: 0 1 3 4 5 -> here the middle would 3
    if (vector.len() == 0) {
        return Ok(None);
    }
    if (vector.len() == 1) {
        return Ok(Some(vector[0]));
    }

    let is_len_odd = vector.len() % 2 == 1 ;

    if is_len_odd {
        Ok(Some(*vector.get((vector.len() as f32 / 2f32).round() as usize).unwrap()))
    } else {
        let first_val = vector.get(vector.len() / 2 - 1).unwrap();
        let second_val = vector.get(vector.len() / 2).unwrap();

        Ok(Some((first_val + second_val) / 2f64))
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
    let mut paths: Vec<_> = fs::read_dir("./data/processed")?
        .map(|r| r.unwrap().path().display().to_string())
        .collect();

    paths.sort_by_key(|entry| entry.to_string());

    Ok(paths)
}

fn main() {
    calculate_trains_per_day().unwrap();
    calculate_trains_delayed_entry().unwrap();
}