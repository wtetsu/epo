use super::types::{PrintMode, Settings};
use super::{date, help, print};

pub fn run(settings: &Settings) -> Result<(), String> {
    if settings.help || settings.version {
        if settings.version {
            println!("{}", help::version());
        }
        if settings.help {
            println!("{}", help::usage(date::current_epoch()));
        }
        return Ok(());
    }

    // Build both tables before printing anything, so that an error leaves no partial output
    let epoch_table = (!settings.epochs.is_empty()).then(|| print::to_string_rows_from_epochs(&settings.epochs, &settings.timezones));
    let date_table = if settings.dates.is_empty() {
        None
    } else {
        Some(print::to_string_rows_from_dates(&settings.dates, &settings.timezones)?)
    };

    if let Some((header, data)) = &epoch_table {
        print(header, data, &settings.print_mode);
    }
    if let Some((header, data)) = &date_table {
        if epoch_table.is_some() {
            println!();
        }
        print(header, data, &settings.print_mode);
    }
    Ok(())
}

pub fn print(header: &[String], data: &[Vec<String>], mode: &PrintMode) {
    match mode {
        PrintMode::Markdown => print::print_markdown_table(header, data),
        PrintMode::PlainText => print::print_as_plaintext(data, " "),
    }
}

#[cfg(test)]
mod tests {
    use super::super::date;
    use super::super::types::{PrintMode, Settings, TimeMode, Zone};
    use super::*;

    #[test]
    fn test_run_empty() {
        let settings = Settings {
            timezones: vec![],
            epochs: vec![],
            dates: vec![],
            time_mode: TimeMode::Seconds,
            print_mode: PrintMode::Markdown,
            help: false,
            version: false,
        };
        run(&settings).unwrap();
    }

    #[test]
    fn test_run_epochs_markdown() {
        let settings = Settings {
            timezones: vec![
                Zone::Offset(3600 * 9),
                Zone::Offset(0),
                Zone::Offset(-3600 * 5), //
            ],
            epochs: vec![
                date::EpochInfo {
                    epoch_sec: 0,
                    offset_sec: 0,
                },
                date::EpochInfo {
                    epoch_sec: 1651306548,
                    offset_sec: 0,
                },
            ],
            dates: vec![],
            time_mode: TimeMode::Seconds,
            print_mode: PrintMode::Markdown,
            help: false,
            version: false,
        };
        run(&settings).unwrap();
    }

    #[test]
    fn test_run_epochs_plaintext() {
        let settings = Settings {
            timezones: vec![
                Zone::Offset(3600 * 9),
                Zone::Offset(0),
                Zone::Offset(-3600 * 5),
                //
            ],
            epochs: vec![
                date::EpochInfo {
                    epoch_sec: 0,
                    offset_sec: 0,
                },
                date::EpochInfo {
                    epoch_sec: 1651306548,
                    offset_sec: 0,
                },
            ],
            dates: vec![],
            time_mode: TimeMode::Seconds,
            print_mode: PrintMode::PlainText,
            help: false,
            version: false,
        };
        run(&settings).unwrap();
    }

    #[test]
    fn test_run_help() {
        let settings = Settings {
            timezones: vec![],
            epochs: vec![],
            dates: vec![],
            time_mode: TimeMode::Seconds,
            print_mode: PrintMode::Markdown,
            help: true,
            version: false,
        };
        run(&settings).unwrap();
    }
}
