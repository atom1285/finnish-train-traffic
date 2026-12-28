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

fn get_path(date: (i16, i8, i8)) -> String {
    let year = date.0;
    let month = date.1;
    let day = date.2;

    format!("./../data/raw/trains-raw-{year}-{month:02}-{day:02}.jsonl")
}

fn fetch_data() -> Result<u64, Box<dyn std::error::Error>> {
    let start: Date = START_DATE.parse()?;
    let end: Date = END_DATE.parse()?;
    let mut total_trains: u64 = 0;

    let mut date = start;
    while date <= end {
        let mut file = get_file((date.year(), date.month(), date.day()))?;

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

fn get_file(date_tuple: (i16, i8, i8)) -> Result<File, Box<dyn Error>> {
    Ok(OpenOptions::new()
        .append(true)
        .create(true)
        .open(get_path(date_tuple))?)
}

fn main() {
    let trains = fetch_data().unwrap();
    println!("Trains: {:#?}", trains);
}
