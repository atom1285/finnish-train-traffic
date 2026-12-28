use std::fs::File;
use std::io::{BufRead, BufReader};
use std::{fs};
use std::error::Error;
use std::collections::{hash_map::Entry, HashMap};
use jiff::Timestamp;

#[path = "../types.rs"]
mod types;
use crate::types::{RawTrain, TrainEntry, TrainCategory, TrainCategorySimple, TrainType, CommuterLine};

fn read_jsonl(path: &str) -> std::io::Result<Vec<RawTrain>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut records = Vec::new();

    for (line_num, line) in reader.lines().enumerate() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue; // Skip empty lines
        }
        match serde_json::from_str::<RawTrain>(trimmed) {
            Ok(value) => records.push(value),
            Err(e) => {
                eprintln!("Skipping invalid JSON at line {}: {}", line_num + 1, e);
            }
        }
    }

    Ok(records)
}

fn process_trains(raw_trains: Vec<RawTrain>) -> Result<Vec<TrainEntry>, Box<dyn Error>> {
    let mut trains: Vec<TrainEntry> = Vec::new();

    for raw_train in raw_trains {
        let train_type_result = TrainType::try_from(&*raw_train.train_type);

        // ignore trains of types we don't care about, like night trains or shunting trains
        if train_type_result.is_err() {
            continue
        }

        let train_type = train_type_result?;

        let train_category_result = TrainCategory::try_from(train_type);

        // also ignore trains of categories we don't care about,
        // yet this shouldn't happen because they will already be ignored by the train type check
        if train_category_result.is_err() {
            continue
        }

        let train_category = train_category_result?;
        // get a vector of delay entries in minutes
        let delay_entries: Vec<i64> = raw_train.time_table_rows.iter()
            .filter(|row| row.difference_in_minutes.is_some())
            .map(|row| row.difference_in_minutes.unwrap())
            .collect();

        trains.push(TrainEntry {
            departure_date: raw_train.departure_date.parse()?,
            train_number: raw_train.train_number,
            train_type,
            train_category_simple: TrainCategorySimple::try_from(train_category)?,
            train_category,
            commuter_line_id: raw_train.commuter_line_id.and_then(|line| CommuterLine::try_from(line.as_str()).ok()),
            cancelled: raw_train.cancelled,
            deleted: raw_train.deleted,
            operator_short_code: raw_train.operator_short_code,

            // planned departure time is the time of the first scheduled time table row
            planned_departure_time: parse_scheduled_time(raw_train.time_table_rows.first()
                .and_then(|row| row.scheduled_time.as_deref()))?,
            // planned arrival time is the time of the last scheduled time table row
            planned_arrival_time: parse_scheduled_time(raw_train.time_table_rows.last()
                .and_then(|row| row.scheduled_time.as_deref()))?,

            first_delay: raw_train.time_table_rows.first().and_then(|row| row.difference_in_minutes),
            average_delay: if delay_entries.len() > 0 { Some(delay_entries.iter().sum::<i64>() / delay_entries.len() as i64) } else { None },
            last_delay:  raw_train.time_table_rows.last().and_then(|row| row.difference_in_minutes),
        })
    }

    trains.sort_by_key(|train| (train.departure_date, train.train_number));

    Ok(trains)
}

fn parse_scheduled_time(time: Option<&str>) -> Result<Option<Timestamp>, jiff::Error> {
    time.map(str::parse).transpose()
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut year_iter = 0;
    let mut writers: HashMap<u32, csv::Writer<File>> = HashMap::new();

    for entry in get_files()? {
        let trains = read_jsonl(&*entry)?;

        if trains.len() == 0 {
            continue;
        }

        let Some((year, month)) = year_month(&entry) else {
            eprintln!("Unexpected file name: {}", entry);
            continue;
        };

        if year != year_iter {
            year_iter = year;
        }

        println!(
            "Read {} records from {}, year {}, month {}",
            trains.len(),
            entry,
            year,
            month
        );

        let processed_trains_this_round = process_trains(trains)?;

        if processed_trains_this_round.len() > 0 {
            println!("Processed {} records, year {}, month {}", processed_trains_this_round.len(), year, month);
            let path = format!("./../data/processed/trains-processed-{}.csv", year);

            let writer = match writers.entry(year) {
                Entry::Occupied(e) => e.into_mut(),
                Entry::Vacant(e) => {
                    e.insert(csv::Writer::from_path(path)?)
                }
            };

            for train in &processed_trains_this_round {
                writer.serialize(train)?;
            }

            writer.flush()?;
        }
    }

    Ok(())
}

fn year_month(path: &str) -> Option<(u32, u32)> {
    let rest = path.strip_prefix("./../data/raw/trains-raw-")?; // "2024-10"
    let (year, month_day) = rest.split_once('-')?; // ("2024", "10-02")
    let (month, _) = month_day.split_once('-')?; // ("10", "02")
    Some((
        year.parse().ok()?,
        month.parse().ok()?,
    )) // (2024, 10)
}

fn get_files() -> Result<Vec<String>, Box<dyn Error>> {
    let mut paths: Vec<_> = fs::read_dir("./../data/raw")?
        .map(|r| r.unwrap().path().display().to_string())
        .collect();

    paths.sort_by_key(|entry| entry.to_string());

    Ok(paths)
}
