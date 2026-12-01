use laravel::time::ToSpan;
use laravel::time::civil::{Date, ISOWeekDate, Weekday};

const FIRST_MODEL_YEAR: i16 = 1970;

/// Weeks up to and including this one were built in the calendar year before the model year...
const LAST_WEEK_OF_PREVIOUS_YEAR: i64 = 43;

/// The model year (1970-1979) from the first digit of a T2 chassis number.
pub fn model_year(chassis_number: &str) -> Option<i16> {
    let digit = chassis_number.chars().next()?.to_digit(10)?;

    Some(FIRST_MODEL_YEAR + digit as i16)
}

/// Turn a "week day" production code (such as "12 3") and the model year into a readable date,
/// such as "Monday 9th of September 1974".
pub fn production_date(production_code: &str, model_year: Option<i16>) -> String {
    let Some(year) = model_year else {
        return String::new();
    };

    let mut parts = production_code.splitn(2, ' ');
    let week = leading_number(parts.next());
    let day = leading_number(parts.next());

    let Ok(first_monday) = ISOWeekDate::new(year, 1, Weekday::Monday).map(Date::from) else {
        return String::new();
    };

    let mut date = first_monday.saturating_add((week - 1).weeks());

    if week <= LAST_WEEK_OF_PREVIOUS_YEAR {
        date = date.saturating_sub(1.year());
    }

    format_date(date.saturating_add(day.days()))
}

/// Read a number the way PHP's `(int)` cast does, so "12" is 12 and anything else is 0.
fn leading_number(part: Option<&str>) -> i64 {
    let part = part.unwrap_or_default().trim_start();
    let digits = part.bytes().take_while(u8::is_ascii_digit).count();

    part[..digits].parse().unwrap_or(0)
}

fn format_date(date: Date) -> String {
    let day = date.day();
    let suffix = match (day % 10, day % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };

    format!("{} {day}{suffix} of {}", date.strftime("%A"), date.strftime("%B %Y"))
}
