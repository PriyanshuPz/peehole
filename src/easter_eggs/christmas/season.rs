use chrono::{Datelike, Local, NaiveDate};

pub fn is_christmas_season() -> bool {
    is_season_date(Local::now().date_naive())
}

fn is_season_date(date: NaiveDate) -> bool {
    match date.month() {
        12 => date.day() >= 20,
        1 => date.day() <= 5,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seasonal_boundaries() {
        for (month, day, expected) in [
            (12, 19, false),
            (12, 20, true),
            (12, 25, true),
            (12, 31, true),
            (1, 1, true),
            (1, 5, true),
            (1, 6, false),
            (7, 1, false),
        ] {
            let date = NaiveDate::from_ymd_opt(2026, month, day).unwrap();

            assert_eq!(is_season_date(date), expected);
        }
    }
}
