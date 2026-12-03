// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Date functions on Excel's serial calendar.
//
// Excel's serial 1 is 1900-01-01 and — famously — serial 60 is the nonexistent
// 1900-02-29, a Lotus 1-2-3 compatibility bug Excel still carries. That means
// dates up to 1900-02-28 use a base of 1899-12-31 while later dates use
// 1899-12-30; both branches are explicit here so the off-by-one cannot spread.

use super::{check_arity, number, Arg};
use crate::error::SpError;
use crate::value::Value;

/// Days since 1970-01-01 (Howard Hinnant's civil calendar algorithms).
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u32, d as u32)
}

fn base_days() -> i64 {
    days_from_civil(1899, 12, 31)
}

/// (y, m, d) -> Excel serial (no time part). Dates up to 1900-02-28 sit on the
/// 1899-12-31 base; later dates add one to account for the phantom leap day.
pub fn date_to_serial(y: i64, m: u32, d: u32) -> i64 {
    let d1 = days_from_civil(y, m, d) - base_days();
    if d1 <= 59 {
        d1
    } else {
        d1 + 1
    }
}

/// Excel serial -> (y, m, d), reporting the phantom 1900-02-29 at serial 60.
pub fn serial_to_date(serial: i64) -> Option<(i64, u32, u32)> {
    if serial < 0 {
        return None;
    }
    if serial == 0 {
        return Some((1900, 1, 0));
    }
    if serial == 60 {
        return Some((1900, 2, 29));
    }
    let days = if serial < 60 { serial } else { serial - 1 };
    Some(civil_from_days(base_days() + days))
}

fn serial_arg(arg: &Arg) -> Result<i64, SpError> {
    let n = number(arg)?;
    if n < 0.0 || !n.is_finite() || n > 2_958_465.0 {
        return Err(SpError::num());
    }
    Ok(n.trunc() as i64)
}

fn ymd_of_serial(arg: &Arg) -> Result<(i64, u32, u32), SpError> {
    let s = serial_arg(arg)?;
    serial_to_date(s).ok_or_else(SpError::num)
}

fn last_day_of_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

pub fn call(name: &str, args: &[Arg]) -> Option<Result<Value, SpError>> {
    Some(match name {
        "DATE" => (|| {
            check_arity(args, 3, 3)?;
            let mut y = number(&args[0])?.trunc() as i64;
            let m = number(&args[1])?.trunc() as i64;
            let d = number(&args[2])?.trunc() as i64;
            if y < 0 {
                return Err(SpError::num());
            }
            if y < 1900 {
                y += 1900;
            }
            if y > 9999 {
                return Err(SpError::num());
            }
            // Normalise month overflow, then let day overflow roll the date.
            let total_months = y * 12 + (m - 1);
            let ny = total_months.div_euclid(12);
            let nm = (total_months.rem_euclid(12) + 1) as u32;
            let base = date_to_serial(ny, nm, 1);
            let serial = base + (d - 1);
            if serial < 0 || serial > 2_958_465 {
                return Err(SpError::num());
            }
            Ok(Value::number(serial as f64))
        })(),
        "YEAR" | "MONTH" | "DAY" => {
            let which = name;
            (|| {
                check_arity(args, 1, 1)?;
                let (y, m, d) = ymd_of_serial(&args[0])?;
                let v = match which {
                    "YEAR" => y as f64,
                    "MONTH" => m as f64,
                    _ => d as f64,
                };
                Ok(Value::number(v))
            })()
        }
        "EDATE" | "EOMONTH" => {
            let end_of_month = name == "EOMONTH";
            (|| {
                check_arity(args, 2, 2)?;
                let (y, m, d) = ymd_of_serial(&args[0])?;
                let months = number(&args[1])?.trunc() as i64;
                let total = y * 12 + (m as i64 - 1) + months;
                let ny = total.div_euclid(12);
                let nm = (total.rem_euclid(12) + 1) as u32;
                let nd = if end_of_month {
                    last_day_of_month(ny, nm)
                } else {
                    d.min(last_day_of_month(ny, nm))
                };
                let serial = date_to_serial(ny, nm, nd);
                if serial < 0 {
                    return Err(SpError::num());
                }
                Ok(Value::number(serial as f64))
            })()
        }
        "WEEKDAY" => (|| {
            check_arity(args, 1, 2)?;
            let s = serial_arg(&args[0])?;
            let kind = match args.get(1) {
                Some(a) => number(a)?.trunc() as i64,
                None => 1,
            };
            // Serial 1 is treated as Sunday by Excel's own calendar.
            let sunday_based = ((s - 1) % 7 + 7) % 7; // 0 = Sunday
            let n = match kind {
                1 | 17 => sunday_based + 1,
                2 | 11 => (sunday_based + 6) % 7 + 1, // Monday = 1
                3 => sunday_based % 7,                // Monday = 0
                _ => return Err(SpError::num()),
            };
            Ok(Value::number(n as f64))
        })(),
        "DAYS" => (|| {
            check_arity(args, 2, 2)?;
            let end = serial_arg(&args[0])?;
            let start = serial_arg(&args[1])?;
            Ok(Value::number((end - start) as f64))
        })(),
        "HOUR" | "MINUTE" | "SECOND" => {
            let which = name;
            (|| {
                check_arity(args, 1, 1)?;
                let n = number(&args[0])?;
                if n < 0.0 || !n.is_finite() {
                    return Err(SpError::num());
                }
                let frac = n - n.floor();
                let total_seconds = (frac * 86400.0).round() as i64;
                let v = match which {
                    "HOUR" => (total_seconds / 3600) % 24,
                    "MINUTE" => (total_seconds % 3600) / 60,
                    _ => total_seconds % 60,
                };
                Ok(Value::number(v as f64))
            })()
        }
        "TIME" => (|| {
            check_arity(args, 3, 3)?;
            let h = number(&args[0])?.trunc() as i64;
            let m = number(&args[1])?.trunc() as i64;
            let s = number(&args[2])?.trunc() as i64;
            if h < 0 || m < 0 || s < 0 {
                return Err(SpError::num());
            }
            let total = h * 3600 + m * 60 + s;
            Ok(Value::number((total % 86400) as f64 / 86400.0))
        })(),
        "DATEVALUE" => (|| {
            check_arity(args, 1, 1)?;
            let text = super::string(&args[0])?;
            match parse_date_text(&text) {
                Some(serial) => Ok(Value::number(serial as f64)),
                None => Err(SpError::value()),
            }
        })(),
        "DATEDIF" => (|| {
            check_arity(args, 3, 3)?;
            let (y1, m1, d1) = ymd_of_serial(&args[0])?;
            let (y2, m2, d2) = ymd_of_serial(&args[1])?;
            let unit = super::string(&args[2])?.to_uppercase();
            if y2 < y1 || (y2 == y1 && (m2 < m1 || (m2 == m1 && d2 < d1))) {
                return Err(SpError::num());
            }
            let days = date_to_serial(y2, m2, d2) - date_to_serial(y1, m1, d1);
            let months_between = |y: i64, m: u32, d: u32, ry: i64, rm: u32, rd: u32| -> i64 {
                let mut months = (ry - y) * 12 + (rm as i64 - m as i64);
                if (rd as i64) < d as i64 {
                    months -= 1;
                }
                months
            };
            let v = match unit.as_str() {
                "Y" => months_between(y1, m1, d1, y2, m2, d2).div_euclid(12),
                "M" => months_between(y1, m1, d1, y2, m2, d2),
                "D" => days,
                "MD" => {
                    let mut dd = d2 as i64 - d1 as i64;
                    if dd < 0 {
                        let prev_month = if m2 == 1 { 12 } else { m2 - 1 };
                        let prev_year = if m2 == 1 { y2 - 1 } else { y2 };
                        dd += last_day_of_month(prev_year, prev_month) as i64;
                    }
                    dd
                }
                "YM" => months_between(y1, m1, d1, y2, m2, d2).rem_euclid(12),
                "YD" => {
                    let mut start = (y2, m1, d1);
                    if (m1, d1) > (m2, d2) {
                        start.0 = y2 - 1;
                    }
                    date_to_serial(y2, m2, d2) - date_to_serial(start.0, start.1, start.2)
                }
                _ => return Err(SpError::num()),
            };
            Ok(Value::number(v as f64))
        })(),
        "WORKDAY" | "NETWORKDAYS" => (|| {
            check_arity(args, 2, 3)?;
            let start = serial_arg(&args[0])?;
            let second = number(&args[1])?;
            if second.fract() != 0.0 {
                return Err(SpError::value());
            }
            let holidays: Vec<i64> = match args.get(2) {
                Some(a) => a
                    .eval
                    .flatten()
                    .iter()
                    .filter_map(|v| v.to_number().ok())
                    .map(|n| n.trunc() as i64)
                    .collect(),
                None => Vec::new(),
            };
            let is_workday = |s: i64| -> bool {
                let wd = ((s - 1) % 7 + 7) % 7; // 0 = Sunday
                wd != 0 && wd != 6 && !holidays.contains(&s)
            };
            if name == "NETWORKDAYS" {
                let end = second as i64;
                let (lo, hi) = if start <= end {
                    (start, end)
                } else {
                    (end, start)
                };
                let count = (lo..=hi).filter(|s| is_workday(*s)).count();
                Ok(Value::number(count as f64))
            } else {
                let mut days = second as i64;
                let step = if days >= 0 { 1 } else { -1 };
                let mut s = start;
                while days != 0 {
                    s += step;
                    if is_workday(s) {
                        days -= step;
                    }
                }
                Ok(Value::number(s as f64))
            }
        })(),
        "YEARFRAC" => (|| {
            check_arity(args, 2, 3)?;
            let s1 = serial_arg(&args[0])?;
            let s2 = serial_arg(&args[1])?;
            let basis = match args.get(2) {
                Some(a) => number(a)?.trunc() as i64,
                None => 0,
            };
            let d1 = serial_to_date(s1).ok_or_else(SpError::num)?;
            let d2 = serial_to_date(s2).ok_or_else(SpError::num)?;
            let days = (s2 - s1).abs() as f64;
            let v = match basis {
                0 => {
                    // US 30/360
                    let (mut dd1, mut dd2) = (d1.2 as i64, d2.2 as i64);
                    if dd1 == 31 {
                        dd1 = 30;
                    }
                    if dd2 == 31 && dd1 == 30 {
                        dd2 = 30;
                    }
                    let months = (d2.0 - d1.0) * 12 + d2.1 as i64 - d1.1 as i64;
                    (months as f64 + (dd2 - dd1) as f64 / 30.0) / 12.0
                }
                1 => {
                    let years = (d2.0 - d1.0).abs() as f64;
                    years + days / if is_leap(d2.0) { 366.0 } else { 365.0 }
                }
                2 => days / 360.0,
                3 => days / 365.0,
                4 => {
                    let months = (d2.0 - d1.0) * 12 + d2.1 as i64 - d1.1 as i64;
                    months as f64 / 12.0
                }
                _ => return Err(SpError::num()),
            };
            Ok(Value::number(v.abs()))
        })(),
        _ => return None,
    })
}

fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

/// Accept ISO `YYYY-MM-DD` and `/`-separated `M/D/YYYY` (Excel's US default).
fn parse_date_text(text: &str) -> Option<i64> {
    let t = text.trim();
    let parts: Vec<&str> = if t.contains('-') {
        t.split('-').collect()
    } else {
        t.split('/').collect()
    };
    if parts.len() != 3 {
        return None;
    }
    let nums: Vec<i64> = parts
        .iter()
        .map(|p| p.trim().parse::<i64>().ok())
        .collect::<Option<Vec<_>>>()?;
    let (y, m, d) = if t.contains('-') {
        (nums[0], nums[1], nums[2])
    } else {
        (nums[2], nums[0], nums[1])
    };
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || !(1900..=9999).contains(&y) {
        return None;
    }
    if d > last_day_of_month(y, m as u32) as i64 {
        return None;
    }
    Some(date_to_serial(y, m as u32, d as u32))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::{Eval, Value};

    fn n(v: f64) -> Arg {
        Arg {
            eval: Eval::Value(Value::Number(v)),
            origin: None,
            from_ref: false,
        }
    }

    fn v(name: &str, args: &[Arg]) -> Result<Value, SpError> {
        call(name, args).expect("known")
    }

    #[test]
    fn serial_boundaries_of_the_1900_bug() {
        assert_eq!(date_to_serial(1900, 1, 1), 1);
        assert_eq!(date_to_serial(1900, 2, 28), 59);
        assert_eq!(date_to_serial(1900, 3, 1), 61);
        assert_eq!(serial_to_date(60), Some((1900, 2, 29)));
        assert_eq!(serial_to_date(61), Some((1900, 3, 1)));
        assert_eq!(date_to_serial(2020, 1, 1), 43831);
        assert_eq!(serial_to_date(43831), Some((2020, 1, 1)));
    }

    #[test]
    fn date_parts_round_trip() {
        let s = date_to_serial(2024, 2, 29);
        assert_eq!(v("YEAR", &[n(s as f64)]).unwrap(), Value::Number(2024.0));
        assert_eq!(v("MONTH", &[n(s as f64)]).unwrap(), Value::Number(2.0));
        assert_eq!(v("DAY", &[n(s as f64)]).unwrap(), Value::Number(29.0));
        assert_eq!(
            v("DATE", &[n(2024.0), n(2.0), n(29.0)]).unwrap(),
            Value::Number(s as f64)
        );
    }

    #[test]
    fn date_normalises_month_overflow() {
        assert_eq!(
            v("DATE", &[n(2020.0), n(13.0), n(1.0)]).unwrap(),
            Value::Number(date_to_serial(2021, 1, 1) as f64)
        );
        assert_eq!(
            v("DATE", &[n(2020.0), n(1.0), n(0.0)]).unwrap(),
            Value::Number(date_to_serial(2019, 12, 31) as f64)
        );
        assert_eq!(
            v("DATE", &[n(0.0), n(1.0), n(1.0)]).unwrap(),
            Value::Number(1.0)
        );
    }

    #[test]
    fn edate_and_eomonth_clip_day() {
        let jan31 = date_to_serial(2021, 1, 31) as f64;
        assert_eq!(
            v("EDATE", &[n(jan31), n(1.0)]).unwrap(),
            Value::Number(date_to_serial(2021, 2, 28) as f64)
        );
        assert_eq!(
            v("EOMONTH", &[n(jan31), n(1.0)]).unwrap(),
            Value::Number(date_to_serial(2021, 2, 28) as f64)
        );
        assert_eq!(
            v("EOMONTH", &[n(jan31), n(0.0)]).unwrap(),
            Value::Number(jan31)
        );
    }

    #[test]
    fn weekday_and_days() {
        // 2021-01-01 was a Friday.
        let s = date_to_serial(2021, 1, 1) as f64;
        assert_eq!(v("WEEKDAY", &[n(s)]).unwrap(), Value::Number(6.0));
        assert_eq!(v("WEEKDAY", &[n(s), n(2.0)]).unwrap(), Value::Number(5.0));
        assert_eq!(v("DAYS", &[n(s), n(1.0)]).unwrap(), Value::Number(s - 1.0));
    }

    #[test]
    fn time_parts() {
        assert_eq!(
            v("TIME", &[n(13.0), n(30.0), n(0.0)]).unwrap(),
            Value::Number(13.5 / 24.0)
        );
        let t = 0.5 + 30.0 / 86400.0;
        assert_eq!(v("HOUR", &[n(t)]).unwrap(), Value::Number(12.0));
        assert_eq!(v("MINUTE", &[n(t)]).unwrap(), Value::Number(0.0));
        assert_eq!(
            v("SECOND", &[n(t + 15.0 / 86400.0)]).unwrap(),
            Value::Number(45.0)
        );
    }

    #[test]
    fn workdays_skip_weekends() {
        let fri = date_to_serial(2021, 1, 1) as f64;
        assert_eq!(
            v("WORKDAY", &[n(fri), n(1.0)]).unwrap(),
            Value::Number(fri + 3.0)
        ); // Monday
        assert_eq!(
            v("NETWORKDAYS", &[n(fri), n(fri + 6.0)]).unwrap(),
            Value::Number(5.0)
        );
    }

    #[test]
    fn datevalue_and_datedif() {
        assert_eq!(
            v(
                "DATEVALUE",
                &[Arg {
                    eval: Eval::Value(Value::text("2021-01-01")),
                    origin: None,
                    from_ref: false
                }]
            )
            .unwrap(),
            Value::Number(date_to_serial(2021, 1, 1) as f64)
        );
        let d1 = date_to_serial(2020, 1, 15) as f64;
        let d2 = date_to_serial(2021, 3, 14) as f64;
        assert_eq!(
            v(
                "DATEDIF",
                &[
                    n(d1),
                    n(d2),
                    Arg {
                        eval: Eval::Value(Value::text("Y")),
                        origin: None,
                        from_ref: false
                    }
                ]
            )
            .unwrap(),
            Value::Number(1.0)
        );
        assert_eq!(
            v(
                "DATEDIF",
                &[
                    n(d1),
                    n(d2),
                    Arg {
                        eval: Eval::Value(Value::text("M")),
                        origin: None,
                        from_ref: false
                    }
                ]
            )
            .unwrap(),
            Value::Number(13.0)
        );
    }
}
