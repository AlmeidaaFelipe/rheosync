//! Agendamento de sincronização (SDD 6.8).

use chrono::{DateTime, Duration, Local, NaiveTime, TimeZone, Timelike};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Interval {
    Hourly,
    Every6Hours,
    Daily,
    Weekly,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ScheduleError(pub String);

/// Próxima execução estritamente depois de `now`. `at` = "HH:MM".
pub fn next_run(
    now: DateTime<Local>,
    interval: Interval,
    at: &str,
) -> Result<DateTime<Local>, ScheduleError> {
    let time = NaiveTime::parse_from_str(at, "%H:%M")
        .map_err(|_| ScheduleError(format!("horário inválido: {at}")))?;
    let top_of_hour = now
        .with_minute(0)
        .and_then(|d| d.with_second(0))
        .and_then(|d| d.with_nanosecond(0))
        .ok_or_else(|| ScheduleError("data inválida".into()))?;
    Ok(match interval {
        Interval::Hourly => top_of_hour + Duration::hours(1),
        Interval::Every6Hours => {
            let next = i64::from(top_of_hour.hour()) / 6 * 6 + 6;
            top_of_hour + Duration::hours(next - i64::from(top_of_hour.hour()))
        }
        Interval::Daily | Interval::Weekly => {
            let step = if interval == Interval::Daily { 1 } else { 7 };
            let mut date = now.date_naive();
            loop {
                if let Some(c) = Local.from_local_datetime(&date.and_time(time)).earliest() {
                    if c > now {
                        break c;
                    }
                }
                date += Duration::days(step);
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap()
    }

    #[test]
    fn daily_after_time_goes_tomorrow() {
        let n = next_run(at(2026, 1, 1, 2, 0), Interval::Daily, "01:00").unwrap();
        assert_eq!(n, at(2026, 1, 2, 1, 0));
    }

    #[test]
    fn hourly_is_next_full_hour() {
        let n = next_run(at(2026, 1, 1, 2, 30), Interval::Hourly, "00:00").unwrap();
        assert_eq!(n, at(2026, 1, 1, 3, 0));
    }

    #[test]
    fn invalid_time_errors() {
        assert!(next_run(at(2026, 1, 1, 2, 0), Interval::Daily, "25:99").is_err());
    }

    #[test]
    fn weekly_adds_seven_days() {
        let n = next_run(at(2026, 1, 1, 2, 0), Interval::Weekly, "01:00").unwrap();
        assert_eq!(n, at(2026, 1, 8, 1, 0));
    }

    #[test]
    fn six_hours_aligns_to_multiple_of_six() {
        let n = next_run(at(2026, 1, 1, 7, 10), Interval::Every6Hours, "00:00").unwrap();
        assert_eq!(n, at(2026, 1, 1, 12, 0));
    }
}
