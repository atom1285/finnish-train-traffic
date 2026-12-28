use jiff::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Copy, Clone, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub enum TrainType {
    IC,  // intercity
    S,   // pendolino
    HL,  // commuter
    HDM, // commuter railbus
    T,   // cargo
}

impl TryFrom<&str> for TrainType {
    type Error = &'static str;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        match s {
            "IC" => Ok(TrainType::IC),
            "S" => Ok(TrainType::S),
            "HL" => Ok(TrainType::HL),
            "HDM" => Ok(TrainType::HDM),
            "T" => Ok(TrainType::T),
            _ => Err("Unknown TrainType"),
        }
    }
}

#[derive(Serialize, Deserialize, Copy, Clone, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub enum TrainCategorySimple {
    Passenger,
    Cargo,
}

impl TryFrom<TrainCategory> for TrainCategorySimple {
    type Error = &'static str;

    fn try_from(s: TrainCategory) -> Result<Self, Self::Error> {
        match s {
            TrainCategory::PassengerLongDistance
            | TrainCategory::PassengerCommuter
            | TrainCategory::PassengerRailBus => Ok(TrainCategorySimple::Passenger),
            TrainCategory::Cargo => Ok(TrainCategorySimple::Cargo),
        }
    }
}

#[derive(Serialize, Deserialize, Copy, Clone, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub enum TrainCategory {
    PassengerLongDistance,
    PassengerCommuter,
    PassengerRailBus,
    Cargo,
}

impl TryFrom<TrainType> for TrainCategory {
    type Error = &'static str;

    fn try_from(s: TrainType) -> Result<Self, Self::Error> {
        match s {
            TrainType::S | TrainType::IC => Ok(TrainCategory::PassengerLongDistance),
            TrainType::HL => Ok(TrainCategory::PassengerCommuter),
            TrainType::HDM => Ok(TrainCategory::PassengerRailBus),
            TrainType::T => Ok(TrainCategory::Cargo),
        }
    }
}

#[derive(Serialize, Deserialize, Copy, Clone, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub enum CommuterLine {
    A,
    D,
    E,
    G,
    H,
    I,
    K,
    L,
    M,
    O,
    P,
    R,
    T,
    U,
    V,
    X,
    Y,
    Z,
}

impl TryFrom<&str> for CommuterLine {
    type Error = &'static str;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        match s {
            "A" => Ok(CommuterLine::A),
            "D" => Ok(CommuterLine::D),
            "E" => Ok(CommuterLine::E),
            "G" => Ok(CommuterLine::G),
            "H" => Ok(CommuterLine::H),
            "I" => Ok(CommuterLine::I),
            "K" => Ok(CommuterLine::K),
            "L" => Ok(CommuterLine::L),
            "M" => Ok(CommuterLine::M),
            "O" => Ok(CommuterLine::O),
            "P" => Ok(CommuterLine::P),
            "R" => Ok(CommuterLine::R),
            "T" => Ok(CommuterLine::T),
            "U" => Ok(CommuterLine::U),
            "V" => Ok(CommuterLine::V),
            "X" => Ok(CommuterLine::X),
            "Y" => Ok(CommuterLine::Y),
            "Z" => Ok(CommuterLine::Z),
            _ => Err("Unknown CommuterLine")
        }
    }
}

#[derive(Serialize, Clone, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub enum KeyIdentifier {
    TrainType(TrainType),
    TrainCategorySimple(TrainCategorySimple),
    TrainCategory(TrainCategory),
    CommuterLine(CommuterLine),
}

#[derive(Serialize, Clone, Eq, Hash, PartialEq)]
pub enum TimeFrame {
    // Year(u32),
    // YearMonth((u32, u32)),
    YearMonthDay((i16, i8, i8)),
}

#[derive(Serialize, Clone, Eq, Hash, PartialEq)]
pub enum DelayCategory {
    OnTime,
    FiveToTen,
    TenToFifteen,
    FifteenToThirty,
    ThirtyToSixty,
    SixtyPlus,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RawTimeTableRow {
    pub station_short_code: Option<String>,
    pub station_uic_code: Option<u32>,
    pub country_code: Option<String>,
    pub r#type: String,
    pub train_stopping: bool,
    pub commercial_stop: Option<bool>,
    pub cancelled: Option<bool>,
    pub scheduled_time: Option<String>,
    pub difference_in_minutes: Option<i64>,
    pub actual_time: Option<String>,
    pub live_estimate_time: Option<String>,
    pub estimate_source: Option<String>,
    pub unknown_delay: Option<bool>,
    pub unknown_track: Option<bool>,
    pub commercial_track: Option<String>,
    pub stop_sector: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RawTrain {
    pub train_number: u32,
    pub train_type: String,
    pub train_category: String,
    #[serde(alias = "commuterLineID")]
    pub commuter_line_id: Option<String>,
    pub cancelled: Option<bool>,
    pub deleted: Option<bool>,
    pub timetable_type: Option<String>,
    pub timetable_acceptance_date: Option<String>,
    pub departure_date: String,
    pub operator_short_code: Option<String>,
    pub version: Option<u64>,
    pub time_table_rows: Vec<RawTimeTableRow>,
}

#[derive(Serialize, Deserialize)]
pub struct TrainEntry {
    pub departure_date: Date,
    pub train_number: u32,
    pub train_type: TrainType,
    pub train_category_simple: TrainCategorySimple,
    pub train_category: TrainCategory,
    pub commuter_line_id: Option<CommuterLine>,
    pub cancelled: Option<bool>,
    pub deleted: Option<bool>,
    pub operator_short_code: Option<String>,

    pub planned_departure_time: Option<Timestamp>,
    pub planned_arrival_time: Option<Timestamp>,

    pub first_delay: Option<i64>,
    pub average_delay: Option<i64>,
    pub last_delay: Option<i64>,
}

#[derive(Serialize, Clone)]
pub struct TrainsPerDayEntry {
    pub date: Date,
    pub key: KeyIdentifier,
    pub value: u32,
}

#[derive(Serialize, Clone)]
pub struct TrainsPerMonthEntry {
    pub year_month: String,
    pub key: KeyIdentifier,
    pub average: Option<u32>,
    pub median: Option<u32>,
}

#[derive(Serialize, Clone)]
pub struct TrainsDelayedEntry {
    pub year: i16,
    pub month: Option<i8>,
    pub day: Option<i8>,
    pub key: KeyIdentifier,
    pub delay_category: DelayCategory,

    pub value: u32,
    pub all: u32,
    pub percentage_of_all: u32,
}

#[derive(Serialize, Clone)]
pub struct TrainDelayEntry {
    pub year: i16,
    pub month: Option<i8>,
    pub day: Option<i8>,
    pub key: KeyIdentifier,
    
    pub total_delay: i64,
    pub average_delay: Option<i64>,
    pub median_delay: Option<i64>,

    pub average_non_negative_delay: Option<i64>,
    pub median_non_negative_delay: Option<i64>,

    pub average_non_on_time_delay: Option<i64>,
    pub median_non_on_time_delay: Option<i64>,
}
