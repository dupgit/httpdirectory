use chrono::NaiveDateTime;
use tracing::trace;

// Format to try to parse dates
const PARSE_FORMATS: [&str; 15] = [
    "%Y-%m-%d %H:%M",           // 2023-12-03 17:33
    "%d-%b-%Y %H:%M",           // 05-Apr-2024 11:59
    "%Y-%b-%d %H:%M",           // 2021-May-25 20:15
    "%Y-%m-%d %H:%M:%S",        // 2023-12-03 17:33:19
    "%d-%b-%Y %H:%M:%S",        // 05-Apr-2024 11:59:30
    "%Y-%b-%d %H:%M:%S",        // 2021-May-25 20:15:46
    "%Y/%m/%d %H:%M:%S",        // 2025/10/21 21:53:58
    "%m/%d/%Y %I:%M:%S %p %:z", // 05/31/2025 01:54:45 PM +00:00
    "%Y-%m-%dT%H:%MZ",          // 2025-10-20T14:17Z
    "%d-%m-%Y | %H:%M",         // 20-10-2025 | 13:52
    "%Y-%m-%d %H:%M %Z",        // 2025-10-20 16:17 CEST
    "%Y-%m-%d %H:%M:%S %Z",     // 2025-09-06 18:15:23 CST
    "%B %d, %Y %H:%M",          // October 21, 2025 20:53
    "%d %b %Y %H:%M:%S %z",     // 06 Sep 2025 10:15:23 +0000
    "%d-%m-%Y %H:%M",           // 21-10-2025 14:19
];

// Tries to parse a string that should contain a date
// with an array of known formats
fn try_parse_date(date: &str) -> Option<NaiveDateTime> {
    if date.len() > 3 && date.contains(':') {
        for pf in PARSE_FORMATS {
            match NaiveDateTime::parse_from_str(date, pf) {
                Ok(d) => {
                    trace!("Successfully parsed date ({date}) with format '{pf}'");
                    return Some(d);
                }
                Err(e) => trace!("Error while parsing date ({date}) with format '{pf}': {e}"),
            }
        }
    }
    None
}

// Tries to parse a date within date or size fields that
// may be in reverse order in the html page
// reversed is true when we are already testing size instead of date
// so there is no need to reverse twice.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
pub fn get_date_from_inputs<'a>(date: &'a str, size: &'a str, reversed: bool) -> Option<(NaiveDateTime, &'a str)> {
    if let Some(parsed_date) = try_parse_date(date) {
        Some((parsed_date, size))
    } else if !reversed {
        if let Some((parsed_date, _)) = get_date_from_inputs(size, date, true) {
            Some((parsed_date, date))
        } else {
            None
        }
    } else {
        None
    }
}
