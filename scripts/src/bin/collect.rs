use jiff::{civil::Date, ToSpan};
use std::error::Error;
use std::fs;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::{
    thread,
    time::{Duration, Instant},
};
#[path = "../types.rs"]
mod types;
use crate::types::RawTrain;

const START_DATE: &str = "2024-01-01";
const END_DATE: &str = "2026-12-25";
const MIN_INTERVAL: Duration = Duration::from_millis(1100);

fn get_path(month_year: (i8, i16)) -> String {
    let month = month_year.0;
    format!("./../data/raw/trains-raw-{0}-{month:02}.jsonl", month_year.1)
}

fn fetch_data() -> Result<u64, Box<dyn std::error::Error>> {
    let start: Date = START_DATE.parse()?;
    let end: Date = END_DATE.parse()?;
    let mut total_trains: u64 = 0;
    let mut month_year: (i8, i16) = (0, 0); // assign wrong the default values to trigger the if statement lower

    let mut date = start;
    while date <= end {
        if date.month() != month_year.0 {
            month_year = (date.month(), date.year());

            if fs::exists(get_path(month_year))? {
                // remove the file to clear the data for this month year
                fs::remove_file(get_path(month_year))?;
            }
        }

        let mut file = get_file(month_year)?;

        println!("Processing {date}");
        let started = Instant::now();
        let url = format!("https://rata.digitraffic.fi/api/v1/trains/{date}");
        let response = reqwest::blocking::get(url)?.error_for_status()?;

        let trains: Vec<RawTrain> = response.json()?;
        total_trains += trains.len() as u64;

        // write periodically to save on memory and save time compared to writing later
        write_trains(&mut file, &trains)?;

        thread::sleep(MIN_INTERVAL.saturating_sub(started.elapsed()));
        date = date.checked_add(1.days())?;
    }

    Ok(total_trains)
}

fn write_trains(file: &mut File, trains: &Vec<RawTrain>) -> Result<(), Box<dyn Error>> {
    for t in trains {
        let json = serde_json::to_string(t)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        writeln!(file, "{}", json)?;
    }

    Ok(())
}

fn get_file(month_year: (i8, i16)) -> Result<File, Box<dyn Error>> {
    Ok(OpenOptions::new()
        .append(true)
        .create(true)
        .open(get_path(month_year))?)
}

fn main() {
    let trains = fetch_data().unwrap();
    println!("Trains: {:#?}", trains);
}
