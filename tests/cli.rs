// End-to-end tests of the epo binary.
// Every case names its time zones explicitly so that the output does not depend on the local time zone or the current time.

use std::process::Command;

struct Output {
    code: i32,
    stdout: String,
    stderr: String,
}

fn epo(args: &[&str]) -> Output {
    let out = Command::new(env!("CARGO_BIN_EXE_epo"))
        .args(args)
        .output()
        .expect("failed to run epo");
    Output {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8(out.stdout).unwrap(),
        stderr: String::from_utf8(out.stderr).unwrap(),
    }
}

fn assert_stdout(args: &[&str], expected: &str) {
    let out = epo(args);
    assert_eq!(0, out.code, "args={:?} stderr={}", args, out.stderr);
    assert_eq!(expected, out.stdout, "args={:?}", args);
}

#[test]
fn markdown_table_with_offsets_and_timezones() {
    assert_stdout(
        &["0", "+9", "-5", "tokyo", "london", "new_york"],
        "\
| Epoch |                    +0900 |                    -0500 |               Asia/Tokyo |            Europe/London |         America/New_York |
| ----- | ------------------------ | ------------------------ | ------------------------ | ------------------------ | ------------------------ |
|     0 | 1970-01-01T09:00:00+0900 | 1969-12-31T19:00:00-0500 | 1970-01-01T09:00:00+0900 | 1970-01-01T01:00:00+0100 | 1969-12-31T19:00:00-0500 |
",
    );
}

#[test]
fn plaintext_across_dst_start() {
    assert_stdout(
        &["-p", "1647165300", "1647165600", "los_angeles", "phoenix"],
        "\
1647165300 2022-03-13T01:55:00-0800 2022-03-13T02:55:00-0700
1647165600 2022-03-13T03:00:00-0700 2022-03-13T03:00:00-0700
",
    );
}

#[test]
fn offset_formats() {
    assert_stdout(
        &["-p", "0", "+0530", "-0930", "+14"],
        "0 1970-01-01T05:30:00+0530 1969-12-31T14:30:00-0930 1970-01-01T14:00:00+1400\n",
    );
}

#[test]
fn date_to_epoch() {
    assert_stdout(
        &["2022-04-01T00:00:00", "2022-04-01", "los_angeles", "greenwich", "tokyo"],
        "\
|                Date | America/Los_Angeles |  Greenwich | Asia/Tokyo |
| ------------------- | ------------------- | ---------- | ---------- |
| 2022-04-01T00:00:00 |          1648796400 | 1648771200 | 1648738800 |
| 2022-04-01T00:00:00 |          1648796400 | 1648771200 | 1648738800 |
",
    );
}

#[test]
fn date_to_epoch_formats() {
    assert_stdout(
        &[
            "-p",
            "2022-04-01T12:23:34.567",
            "2022/04/01 12:23:34,567",
            "2022-04-01 12:23",
            "utc",
        ],
        "\
2022-04-01T12:23:34 1648815814
2022-04-01T12:23:34 1648815814
2022-04-01T12:23:00 1648815780
",
    );
}

#[test]
fn date_with_offset_adds_its_offset_column() {
    assert_stdout(
        &["-p", "1970-01-01T09:00:00+0900", "utc"],
        "0 1970-01-01T09:00:00+0900 1970-01-01T00:00:00+0000\n",
    );
    assert_stdout(
        &["-p", "1970-01-01T09:00+09:00", "utc"],
        "0 1970-01-01T09:00:00+0900 1970-01-01T00:00:00+0000\n",
    );
    assert_stdout(
        &["-p", "2022-04-01T12:23:34Z", "tokyo"],
        "1648815814 2022-04-01T12:23:34+0000 2022-04-01T21:23:34+0900\n",
    );
}

#[test]
fn rfc2822_date_keeps_its_offset() {
    assert_stdout(
        &["-p", "Wed, 15 Jun 2022 12:30:45 +0900", "utc"],
        "1655263845 2022-06-15T12:30:45+0900 2022-06-15T03:30:45+0000\n",
    );
}

#[test]
fn invalid_offsets_are_not_offsets() {
    // Not taken as UTC offsets; they fall through to JavaScript, which rejects them
    for arg in ["+あa", "--100"] {
        let out = epo(&["0", arg]);
        assert_eq!(1, out.code, "{}: {}", arg, out.stderr);
        assert!(out.stderr.contains("Invalid JavaScript code"), "{}: {}", arg, out.stderr);
    }
}

#[test]
fn invalid_hhmm_offset_is_an_error() {
    let out = epo(&["0", "+0099"]);
    assert_eq!(1, out.code);
    assert_eq!("Invalid UTC offset: +0099\n", out.stderr);
    // A negative epoch is still an epoch
    assert_stdout(&["-p", "-8640", "utc"], "-8640 1969-12-31T21:36:00+0000\n");
}

#[test]
fn nan_is_an_error() {
    let out = epo(&["NaN", "utc"]);
    assert_eq!(1, out.code);
    assert!(out.stderr.contains("epoch value is NaN"), "{}", out.stderr);
}

// jiff reads TZ for the local time zone on Unix (Windows uses the system setting)
#[cfg(unix)]
#[test]
fn local_timezone_applies_dst_per_epoch() {
    let out = Command::new(env!("CARGO_BIN_EXE_epo"))
        .args(["-p", "1640995200", "1656633600"])
        .env("TZ", "America/Los_Angeles")
        .output()
        .unwrap();
    assert_eq!(
        "1640995200 2021-12-31T16:00:00-0800\n1656633600 2022-06-30T17:00:00-0700\n",
        String::from_utf8(out.stdout).unwrap()
    );
}

#[test]
fn javascript() {
    assert_stdout(
        &["-p", "range(3).map(a=>a*86400)", "utc"],
        "\
0 1970-01-01T00:00:00+0000
86400 1970-01-02T00:00:00+0000
172800 1970-01-03T00:00:00+0000
",
    );
}

#[test]
fn timezone_search() {
    assert_stdout(
        &["0", "asia/tok"],
        "| Epoch |               Asia/Tokyo |\n| ----- | ------------------------ |\n|     0 | 1970-01-01T09:00:00+0900 |\n",
    );
    assert_stdout(
        &["0", "kyiv"],
        "| Epoch |              Europe/Kyiv |\n| ----- | ------------------------ |\n|     0 | 1970-01-01T03:00:00+0300 |\n",
    );
}

#[test]
fn local_mean_time() {
    assert_stdout(&["-p", "-2199943386", "Pacific/Tarawa"], "-2199943386 1900-04-16T04:08:58+113204\n");
}

#[test]
fn date_to_epoch_across_dst_transitions() {
    // 02:30 does not exist (moved forward to 03:30 PDT); 01:30 occurs twice (the earlier, PDT)
    assert_stdout(
        &["-p", "2022-03-13T02:30:00", "2022-11-06T01:30:00", "los_angeles"],
        "\
2022-03-13T02:30:00 1647167400
2022-11-06T01:30:00 1667723400
",
    );
}

#[test]
fn epoch_out_of_range_is_an_error() {
    let out = epo(&["1647165000000", "utc"]);
    assert_eq!(1, out.code);
    assert!(out.stderr.contains("try 1647165000000/1000"), "{}", out.stderr);
    assert_stdout(&["-p", "1647165000000/1000", "utc"], "1647165000 2022-03-13T09:50:00+0000\n");
}

#[test]
fn date_out_of_range_is_an_error() {
    let out = epo(&["-p", "2022-01-01", "9999-12-31", "utc"]);
    assert_eq!(1, out.code);
    assert_eq!("", out.stdout);
    assert!(
        out.stderr.contains("date is out of range in UTC: 9999-12-31T00:00:00"),
        "{}",
        out.stderr
    );

    for date in ["9999-12-31T00:00:00+0000", "9999-12-31T00:00:00Z"] {
        let out = epo(&["-p", date, "utc"]);
        assert_eq!(1, out.code);
        assert_eq!(format!("date is out of range: {}\n", date), out.stderr);
    }
}

#[test]
fn largest_supported_epoch() {
    assert_stdout(&["-p", "253402207200", "utc"], "253402207200 9999-12-30T22:00:00+0000\n");
}

#[test]
fn ambiguous_timezone_is_an_error() {
    let out = epo(&["0", "ist"]);
    assert_eq!(1, out.code);
    assert!(out.stderr.contains("Ambiguous timezone"), "{}", out.stderr);
}

#[test]
fn unknown_argument_is_an_error() {
    let out = epo(&["0", "tokyoo"]);
    assert_eq!(1, out.code);
    assert!(out.stderr.contains("Invalid JavaScript code: tokyoo"), "{}", out.stderr);
}

#[test]
fn version() {
    assert_stdout(&["--version"], &format!("epo {}\n", env!("CARGO_PKG_VERSION")));
}
