use jiff::civil::{Date, DateTime};
use jiff::fmt::{rfc2822, strtime};
use jiff::tz::{self, Offset, TimeZone};
use jiff::{Timestamp, ZonedDateTime};
use std::sync::LazyLock;

pub struct EpochInfo {
    pub epoch_sec: i64,
    pub offset_sec: i32,
}

pub struct DateInfo {
    pub date_time: DateTime,
}

pub struct ParseSettings {
    pub date_formats_10: Vec<String>,
    pub date_formats_16: Vec<String>,
    pub date_formats_19: Vec<String>,
    pub date_formats_23: Vec<String>,
}

const DEFAULT_DATE_FORMAT: &str = "%Y-%m-%dT%H:%M:%S";
const DEFAULT_DATE_FORMAT_WITH_TZ: &str = "%Y-%m-%dT%H:%M:%S%z";

// The range of epoch seconds that can be shown in any time zone (years -9999 to 9999)
// (= jiff::Timestamp::MIN / MAX; checked by test_epoch_range)
pub const MIN_EPOCH: i64 = -377705023201;
pub const MAX_EPOCH: i64 = 253402207200;

pub fn to_datestr_from_ndt(dt: DateTime) -> String {
    dt.strftime(DEFAULT_DATE_FORMAT).to_string()
}

pub fn to_datestr(epoch_sec: i64, offset_sec: i32) -> String {
    to_datestr_in(epoch_sec, fixed_time_zone(offset_sec))
}

pub fn to_datestr_with_tz(epoch_sec: i64, timezone: &str) -> String {
    to_datestr_in(epoch_sec, named_time_zone(timezone))
}

fn to_datestr_in(epoch_sec: i64, tz: TimeZone) -> String {
    let ts = Timestamp::from_second(epoch_sec).expect("epoch out of range");
    ts.to_zoned_datetime(tz).strftime(DEFAULT_DATE_FORMAT_WITH_TZ).to_string()
}

pub fn to_epoch(date_time: DateTime, offset_sec: i32) -> Result<i64, String> {
    to_epoch_in(date_time, fixed_time_zone(offset_sec))
}

pub fn to_epoch_with_tz(date_time: DateTime, timezone: &str) -> Result<i64, String> {
    to_epoch_in(date_time, named_time_zone(timezone))
}

// A local time skipped by a DST transition is moved forward, and a repeated one resolves to the earlier instant
// (the "compatible" disambiguation of RFC 5545 and Temporal)
fn to_epoch_in(date_time: DateTime, tz: TimeZone) -> Result<i64, String> {
    tz.to_ambiguous_zoned_datetime(date_time)
        .compatible()
        .map(|zdt| zdt.timestamp().as_second())
        .map_err(|e| e.to_string())
}

fn fixed_time_zone(offset_sec: i32) -> TimeZone {
    TimeZone::fixed(Offset::from_seconds(offset_sec).expect("offset out of range"))
}

fn named_time_zone(timezone: &str) -> TimeZone {
    tz::db().get(timezone).expect("unknown time zone")
}

// True if `name` is exactly (case-sensitively) an IANA time zone name
pub fn is_timezone_name(name: &str) -> bool {
    tz::db().get(name).is_ok_and(|tz| tz.iana_name() == Some(name))
}

#[derive(Debug, PartialEq)]
pub enum DateParseError {
    // Not in any of the supported formats
    NoMatch,
    // In a supported format, but outside the range of epoch seconds that can be handled
    OutOfRange(String),
}

pub fn parse_datestr_with_offset(datestr: &str, parse_settings: &ParseSettings) -> Result<EpochInfo, DateParseError> {
    let out_of_range = || DateParseError::OutOfRange(format!("date is out of range: {}", datestr));

    if let Some(naive) = datestr.strip_suffix('Z') {
        if let Ok(date_info) = parse_naive_datestr(naive, parse_settings) {
            let zdt = date_info.date_time.to_zoned_datetime(TimeZone::UTC).map_err(|_| out_of_range())?;
            return Ok(EpochInfo {
                epoch_sec: zdt.timestamp().as_second(),
                offset_sec: 0,
            });
        }
        // Not an ISO 8601 date; it may still be RFC 2822 with the "Z" zone (below)
    }

    let formats: &[String] = match datestr.len() {
        15 | 16 => &parse_settings.date_formats_10,
        21 | 22 => &parse_settings.date_formats_16,
        24 | 25 => &parse_settings.date_formats_19,
        28 | 29 => &parse_settings.date_formats_23,
        _ => &[],
    };

    for format in formats {
        // %z: +hhmm, %:z: +hh:mm
        for offset_format in ["%z", "%:z"] {
            let Ok(tm) = strtime::parse(format!("{}{}", format, offset_format), datestr) else {
                continue;
            };
            let Some(offset) = tm.offset() else {
                continue;
            };
            // A nonexistent date such as 2022-02-30 is not a match; only a valid date beyond the range is out of range
            let Ok(dt) = tm.to_datetime() else {
                continue;
            };
            let zdt = dt.to_zoned_datetime(TimeZone::fixed(offset)).map_err(|_| out_of_range())?;
            return Ok(EpochInfo {
                epoch_sec: zdt.timestamp().as_second(),
                offset_sec: offset.seconds(),
            });
        }
    }

    if let Ok(zdt) = rfc2822::parse(datestr) {
        return Ok(EpochInfo {
            epoch_sec: zdt.timestamp().as_second(),
            offset_sec: zdt.offset().seconds(),
        });
    }

    Err(DateParseError::NoMatch)
}

pub fn parse_naive_datestr(datestr: &str, parse_settings: &ParseSettings) -> Result<DateInfo, String> {
    let formats = match datestr.len() {
        10 => &parse_settings.date_formats_10,
        16 => &parse_settings.date_formats_16,
        19 => &parse_settings.date_formats_19,
        23 => &parse_settings.date_formats_23,
        _ => return Err("Parse error".to_string()),
    };

    for format in formats {
        if let Ok(date_time) = parse_datestr(datestr, format) {
            return Ok(date_time);
        }
    }
    Err("Parse error".to_string())
}

fn parse_datestr(datestr: &str, format: &str) -> Result<DateInfo, String> {
    if datestr.len() <= 10 {
        if let Ok(date) = Date::strptime(format, datestr) {
            let date_time = date.to_datetime(jiff::civil::Time::midnight());
            return Ok(DateInfo { date_time });
        }
    }

    if datestr.len() >= 16 {
        if let Ok(date_time) = DateTime::strptime(format, datestr) {
            return Ok(DateInfo { date_time });
        }
    }

    Err("Parse error".to_string())
}

static START_DATE_TIME: LazyLock<ZonedDateTime> = LazyLock::new(ZonedDateTime::now);

pub fn current_epoch() -> i64 {
    START_DATE_TIME.timestamp().as_second()
}

pub fn current_date_info() -> EpochInfo {
    to_date_value(&START_DATE_TIME)
}

pub fn get_utc_offset_sec() -> i32 {
    START_DATE_TIME.offset().seconds()
}

// The IANA name of the local time zone, if it is known and in the bundled database
pub fn local_timezone_name() -> Option<String> {
    let name = START_DATE_TIME.time_zone().iana_name()?;
    is_timezone_name(name).then(|| name.to_string())
}

fn to_date_value(time: &ZonedDateTime) -> EpochInfo {
    EpochInfo {
        epoch_sec: time.timestamp().as_second(),
        offset_sec: time.offset().seconds(),
    }
}

pub fn parse_offset_str(offset_str: &str) -> Result<i32, String> {
    if offset_str.len() == 5 {
        return parse_5letters_offset_str(offset_str);
    }

    parse_hours_offset_str(offset_str)
}

pub fn to_offset_str(offset_sec: i32) -> String {
    let sign = if offset_sec >= 0 { "+" } else { "-" };

    let hour = (offset_sec / 3600).abs();
    let min = (offset_sec % 3600).abs() / 60;

    format!("{}{:02}{:02}", sign, hour, min)
}

// Splits "+..." / "-..." into the sign and the digits after it. The digits must be ASCII digits only
fn split_offset_sign(offset_str: &str) -> Result<(i32, &str), String> {
    let (sign, digits) = if let Some(digits) = offset_str.strip_prefix('+') {
        (1, digits)
    } else if let Some(digits) = offset_str.strip_prefix('-') {
        (-1, digits)
    } else {
        return Err("Invalid offset".to_string());
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Invalid offset".to_string());
    }
    Ok((sign, digits))
}

// +hhmm / -hhmm
fn parse_5letters_offset_str(offset_str: &str) -> Result<i32, String> {
    let (sign, digits) = split_offset_sign(offset_str)?;
    let h: i32 = digits[0..2].parse().map_err(|_| "Invalid offset".to_string())?;
    let m: i32 = digits[2..4].parse().map_err(|_| "Invalid offset".to_string())?;
    if h >= 24 || m >= 60 {
        return Err("Invalid offset".to_string());
    }
    Ok((h * 3600 + m * 60) * sign)
}

// +h / -hh
fn parse_hours_offset_str(offset_str: &str) -> Result<i32, String> {
    let (sign, digits) = split_offset_sign(offset_str)?;
    if digits.len() > 2 {
        return Err("Invalid offset".to_string());
    }
    let h: i32 = digits.parse().map_err(|_| "Invalid offset".to_string())?;
    if h >= 24 {
        return Err("Invalid offset".to_string());
    }
    Ok(h * 3600 * sign)
}

#[cfg(test)]
mod tests {
    use super::super::arg::get_parse_settings;
    use super::*;

    #[test]
    fn test_to_datestr() {
        assert_eq!("1970-01-01T00:00:00+0000", to_datestr(0, 0));
        assert_eq!("1970-01-01T09:00:00+0900", to_datestr(0, 32400));
        assert_eq!("2022-04-17T21:09:49+0900", to_datestr(1650197389, 32400));
        assert_eq!("2022-04-17T12:09:49+0000", to_datestr(1650197389, 0));
        assert_eq!("2022-04-17T07:09:49-0500", to_datestr(1650197389, -18000));
    }

    #[test]
    fn test_parse_date_with_offset_str1() {
        let s = get_parse_settings();
        assert_date(0, 0, parse_datestr_with_offset("1970-01-01T00:00:00+0000", &s).unwrap());
        assert_date(3600 * 9, 0, parse_datestr_with_offset("1970-01-01T09:00:00+0000", &s).unwrap());
        assert_date(0, 32400, parse_datestr_with_offset("1970-01-01T09:00:00+0900", &s).unwrap());
        assert_date(0, 0, parse_datestr_with_offset("1970/01/01T00:00:00+0000", &s).unwrap());
        assert_date(32400, 0, parse_datestr_with_offset("1970/01/01T09:00:00+0000", &s).unwrap());
        assert_date(0, 32400, parse_datestr_with_offset("1970/01/01T09:00:00+0900", &s).unwrap());
    }

    #[test]
    fn test_parse_rfc2822() {
        let s = get_parse_settings();
        let utc = parse_datestr_with_offset("Wed, 15 Jun 2022 03:30:45 Z", &s).unwrap();
        assert_eq!(1655263845, utc.epoch_sec);
        assert_eq!(0, utc.offset_sec);
        for d in ["Wed, 15 Jun 2022 12:30:45 +0900", "15 Jun 2022 12:30:45 +0900"] {
            let info = parse_datestr_with_offset(d, &s).unwrap();
            assert_eq!(1655263845, info.epoch_sec, "{}", d);
            assert_eq!(32400, info.offset_sec, "{}", d);
        }
    }

    #[test]
    fn test_parse_date_with_offset_errors() {
        let s = get_parse_settings();
        for d in ["2022-02-30T00:00:00+0900", "2022-04-31T00:00+09:00", "2022-02-29T00:00:00Z"] {
            assert_eq!(Err(DateParseError::NoMatch), parse_datestr_with_offset(d, &s).map(|_| ()), "{}", d);
        }
        for d in ["9999-12-31T00:00:00+0000", "9999-12-31T00:00:00Z"] {
            assert!(
                matches!(parse_datestr_with_offset(d, &s), Err(DateParseError::OutOfRange(_))),
                "{}",
                d
            );
        }
    }

    #[test]
    fn test_parse_date_with_offset_str2() {
        let s = get_parse_settings();

        let datestrs = vec![
            "1970-01-01T00:00+0000",
            "1970-01-01T00:00+00:00",
            "1970-01-01T00:00:00+0000",
            "1970-01-01T00:00:00+00:00",
            "1970-01-01T09:00+0900",
            "1970-01-01T09:00+09:00",
            "1970-01-01T09:00:00+0900",
            "1970-01-01T09:00:00+09:00",
            "1970-01-01T05:00+0500",
            "1970-01-01T05:00+05:00",
            "1970-01-01T05:00:00+0500",
            "1970-01-01T05:00:00+05:00",
            "1969-12-31T23:00-0100",
            "1969-12-31T23:00-01:00",
            "1969-12-31T23:00:00-0100",
            "1969-12-31T23:00:00-01:00",
            "1969-12-31T20:00-0400",
            "1969-12-31T20:00-04:00",
            "1969-12-31T20:00:00-0400",
            "1969-12-31T20:00:00-04:00",
            "1969-12-31T10:00-1400",
            "1969-12-31T10:00-14:00",
            "1969-12-31T10:00:00-1400",
            "1969-12-31T10:00:00-14:00",
            "1970-01-01T00:00Z",
            "1970-01-01T00:00:00Z",
            "1970-01-01T00:00:00.000Z",
        ];

        for d in datestrs {
            assert_eq!(0, parse_datestr_with_offset(d, &s).unwrap().epoch_sec);
            assert_eq!(0, parse_datestr_with_offset(&d.replace('T', " "), &s).unwrap().epoch_sec);
        }
    }

    #[test]
    fn test_to_datestr2() {
        assert_eq!("1970-01-01T00:00:00+0000", to_datestr_with_tz(0, "UTC"));
        assert_eq!("1970-01-01T00:00:00+0000", to_datestr_with_tz(0, "GMT"));
        assert_eq!("1970-01-01T09:00:00+0900", to_datestr_with_tz(0, "Asia/Tokyo"));

        assert_eq!("2022-04-17T21:09:49+0900", to_datestr_with_tz(1650197389, "Asia/Tokyo"));
        assert_eq!("2022-04-17T12:09:49+0000", to_datestr_with_tz(1650197389, "UTC"));
        assert_eq!("2022-04-17T08:09:49-0400", to_datestr_with_tz(1650197389, "America/New_York"));
        assert_eq!("2022-04-17T05:09:49-0700", to_datestr_with_tz(1650197389, "America/Phoenix"));

        assert_eq!("2022-01-01T02:30:40+0900", to_datestr_with_tz(1640971840, "Asia/Tokyo"));
        assert_eq!("2021-12-31T17:30:40+0000", to_datestr_with_tz(1640971840, "UTC"));
        assert_eq!("2021-12-31T12:30:40-0500", to_datestr_with_tz(1640971840, "America/New_York"));
        assert_eq!("2021-12-31T10:30:40-0700", to_datestr_with_tz(1640971840, "America/Phoenix"));
    }
    #[test]
    fn test_to_date_value() {
        let zdt: ZonedDateTime = "2023-12-07T22:45:56+09:00[Asia/Tokyo]".parse().unwrap();
        let info = to_date_value(&zdt);
        assert_eq!(1701956756, info.epoch_sec);
        assert_eq!(32400, info.offset_sec);
    }

    #[test]
    fn test_epoch_range() {
        assert_eq!(Timestamp::MIN.as_second(), MIN_EPOCH);
        assert_eq!(Timestamp::MAX.as_second(), MAX_EPOCH);
    }

    #[test]
    fn test_dst_transition() {
        let la = "America/Los_Angeles";
        // Skipped by DST start: moved forward to 03:30 PDT
        assert_eq!(Ok(1647167400), to_epoch_with_tz("2022-03-13T02:30:00".parse().unwrap(), la));
        // Repeated at DST end: the earlier instant (01:30 PDT)
        assert_eq!(Ok(1667723400), to_epoch_with_tz("2022-11-06T01:30:00".parse().unwrap(), la));
    }

    fn assert_date(epoch_sec: i64, offset: i32, date_value: EpochInfo) {
        assert_eq!(epoch_sec, date_value.epoch_sec);
        assert_eq!(offset, date_value.offset_sec);
    }

    #[test]
    fn test_parse_5letters_offset_str() {
        assert_eq!(0, parse_offset_str("+0000").unwrap());
        assert_eq!(0, parse_offset_str("-0000").unwrap());
        assert_eq!(1800, parse_offset_str("+0030").unwrap());
        assert_eq!(-1800, parse_offset_str("-0030").unwrap());
        assert_eq!(3600 * 5, parse_offset_str("+0500").unwrap());
        assert_eq!(-(3600 * 5), parse_offset_str("-0500").unwrap());
        assert_eq!(3600 * 9, parse_offset_str("+0900").unwrap());
        assert_eq!(-(3600 * 9), parse_offset_str("-0900").unwrap());
        assert_eq!(3600 * 12 + 1800, parse_offset_str("+1230").unwrap());
        assert_eq!(-(3600 * 12 + 1800), parse_offset_str("-1230").unwrap());
        assert_eq!(3600 * 23, parse_offset_str("+2300").unwrap());
        assert_eq!(-(3600 * 23), parse_offset_str("-2300").unwrap());
        assert_eq!(3600 * 23 + 3540, parse_offset_str("+2359").unwrap());
        assert_eq!(-(3600 * 23 + 3540), parse_offset_str("-2359").unwrap());
        assert!(parse_offset_str("+2400").is_err());
        assert!(parse_offset_str("-2400").is_err());
        assert!(parse_offset_str("+00xx").is_err());
        assert!(parse_offset_str("-00xx").is_err());
        assert!(parse_offset_str("+xx00").is_err());
        assert!(parse_offset_str("-xx00").is_err());
        assert!(parse_offset_str("+0060").is_err());
        assert!(parse_offset_str("+0099").is_err());
        assert!(parse_offset_str("--100").is_err());
        assert!(parse_offset_str("+-100").is_err());
        assert!(parse_offset_str("+00-5").is_err());
        assert!(parse_offset_str("+あa").is_err());
        assert!(parse_offset_str("+1あ").is_err());
        assert!(parse_offset_str("+009").is_err());
        assert!(parse_offset_str("-00009").is_err());
    }

    #[test]
    fn test_parse_hours_offset_str() {
        assert_eq!(0, parse_hours_offset_str("+0").unwrap());
        assert_eq!(0, parse_hours_offset_str("-0").unwrap());
        assert_eq!(3600, parse_hours_offset_str("+1").unwrap());
        assert_eq!(-(3600), parse_hours_offset_str("-1").unwrap());
        assert_eq!(3600 * 9, parse_hours_offset_str("+9").unwrap());
        assert_eq!(-(3600 * 9), parse_hours_offset_str("-9").unwrap());
        assert_eq!(3600 * 15, parse_hours_offset_str("+15").unwrap());
        assert_eq!(-(3600 * 15), parse_hours_offset_str("-15").unwrap());
        assert_eq!(3600 * 23, parse_hours_offset_str("+23").unwrap());
        assert_eq!(-(3600 * 23), parse_hours_offset_str("-23").unwrap());
        assert!(parse_hours_offset_str("+24").is_err());
        assert!(parse_hours_offset_str("-24").is_err());
        assert!(parse_hours_offset_str("").is_err());
        assert!(parse_hours_offset_str("+").is_err());
        assert!(parse_hours_offset_str("-").is_err());
        assert!(parse_hours_offset_str("++").is_err());
        assert!(parse_hours_offset_str("--").is_err());
    }

    #[test]
    fn test_to_offset_str() {
        assert_eq!("+0000", to_offset_str(0));
        assert_eq!("+0030", to_offset_str(1800));
        assert_eq!("-0030", to_offset_str(-1800));
        assert_eq!("+0500", to_offset_str(3600 * 5));
        assert_eq!("-0500", to_offset_str(-3600 * 5));
        assert_eq!("+0900", to_offset_str(3600 * 9));
        assert_eq!("-0900", to_offset_str(-3600 * 9));
        assert_eq!("+1230", to_offset_str(3600 * 12 + 1800));
        assert_eq!("-1230", to_offset_str(-(3600 * 12 + 1800)));
        assert_eq!("+2300", to_offset_str(3600 * 23));
        assert_eq!("-2300", to_offset_str(-3600 * 23));
        assert_eq!("+2359", to_offset_str(3600 * 23 + 3540));
        assert_eq!("-2359", to_offset_str(-(3600 * 23 + 3540)));
    }
}
