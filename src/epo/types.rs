use super::date;

pub struct Settings {
    pub epochs: Vec<date::EpochInfo>,
    pub dates: Vec<date::DateInfo>,
    pub timezones: Vec<Zone>,
    #[allow(dead_code)] // -m is accepted but milliseconds are not implemented yet
    pub time_mode: TimeMode,
    pub print_mode: PrintMode,
    pub help: bool,
    pub version: bool,
}

pub enum Zone {
    Offset(i32),
    Tzname(String),
}

pub enum TimeMode {
    Seconds,
    Milliseconds,
}

pub enum PrintMode {
    Markdown,
    PlainText,
}
