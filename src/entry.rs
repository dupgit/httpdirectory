use crate::{DATE_FORMAT, date::get_date_from_inputs};

use jiff::civil::DateTime;
use std::{cmp::Ordering, fmt};
use tracing::trace;

/// Defines an Entry for a file or a directory
#[derive(Debug, Clone)]
pub struct Entry {
    /// Name of file or directory
    name: String,

    /// Link to that file or directory (Generally identical to name)
    link: String,

    /// Date of that file or directory
    date: Option<DateTime>,

    /// Apparent size as reported by the HTTP page used for printing
    apparent_size: String,

    /// Computed size used for sorting. None if the size couldn't be
    /// extracted from `apparent_size`
    size: Option<u64>,
}

/// Parses a size as printed by common autoindex pages into bytes.
/// Conventions (matching Apache/nginx/lighttpd and `ls -lh` listings):
///   * bare unit letter (`1.2K`, `34M`) or `iB` suffix (`1.2KiB`):
///     powers of 1024
///   * explicit `B` suffix (`1.2kB`, `3MB`): powers of 1000
///   * no unit or `B`: plain bytes
///
/// The result is an estimate: servers round (`1.2K`), so it is not exact.
/// Returns `None` on unrecognised input, including `-` (directories) or
/// wrong unit specification (`1.2C`)
fn apparent_size(size: &str) -> Option<u64> {
    trace!("To be parsed: {size}");
    let s = size.trim();
    let split = s.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(s.len());
    let (num, unit) = s.split_at(split);
    let value: f64 = num.parse().ok()?; // rejects "", ".", "1.2.3"

    let unit = unit.trim_start().as_bytes();
    let (exp, rest): (u32, &[u8]) = match unit.first().map(u8::to_ascii_lowercase) {
        Some(b'k') => (1, &unit[1..]),
        Some(b'm') => (2, &unit[1..]),
        Some(b'g') => (3, &unit[1..]),
        Some(b't') => (4, &unit[1..]),
        Some(b'p') => (5, &unit[1..]),
        _ => (0, unit),
    };

    let base: u64 = match exp {
        0 if rest.is_empty() || rest.eq_ignore_ascii_case(b"b") => 1,
        0 => return None,
        _ if rest.is_empty() || rest.eq_ignore_ascii_case(b"ib") => 1024,
        _ if rest.eq_ignore_ascii_case(b"b") => 1000,
        _ => return None,
    };

    // base will not exceed 1_125_899_906_842_624 (1024^5) (which means a file
    // of more than a petabyte !)
    #[allow(clippy::cast_precision_loss)]
    let bytes = (value * base.checked_pow(exp)? as f64).round();
    trace!("Parsed {size} as {bytes} bytes");

    // Reject values that do not fit instead of saturating silently.
    // Removing clippy's warning u64::MAX is not used to calculate something
    // and we then know that bytes is castable to an `u64` without saturating
    // and all values here are positive values.
    #[allow(clippy::cast_precision_loss)]
    #[allow(clippy::cast_possible_truncation)]
    #[allow(clippy::cast_sign_loss)]
    (bytes < u64::MAX as f64).then_some(bytes as u64)
}

impl Entry {
    /// Creates a new Entry
    #[must_use]
    pub fn new(name: &str, link: &str, date: &str, size: &str) -> Self {
        trace!("name: {name}, date: {date}, size: {size}, link: {link}");
        let name = name.to_string();
        let link = link.to_string();
        let ndt_date: Option<DateTime>;
        let guessed_size: &str;

        if let Some((date, parsed_size)) = get_date_from_inputs(date, size, false) {
            ndt_date = Some(date);
            guessed_size = parsed_size;
        } else {
            ndt_date = None;
            guessed_size = size; // size here is assumed to be "correct" somehow
        }
        let date = ndt_date;
        trace!("name: {name}, date: {date:?}, size: {guessed_size}, link: {link}");

        Entry {
            name,
            link,
            date,
            apparent_size: guessed_size.to_string(),
            size: apparent_size(guessed_size),
        }
    }

    /// Returns the size of the Entry as an &str as read on the
    /// original website. It may contain a number or ' - ' if
    /// the entry is a directory.
    /// The number may be followed by units ie: K, M, G, T or P.
    #[must_use]
    pub fn apparent_size(&self) -> &str {
        &self.apparent_size
    }

    /// Gets the size of the file as an `Option<usize>` number. This size
    /// has been guessed and calculated when parsing each line of data
    /// scraping the website. If it has been guessed correctly it will
    /// return Some(number) and None otherwise.
    #[must_use]
    pub fn size(&self) -> Option<u64> {
        self.size
    }

    /// Returns the name of the file or directory
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the link of the file or directory
    #[must_use]
    pub fn link(&self) -> &str {
        &self.link
    }

    /// Returns the date of the file or directory
    #[must_use]
    pub fn date(&self) -> Option<DateTime> {
        self.date
    }

    /// Compares two `Entry` by name and returns an `Ordering`
    #[must_use]
    pub fn cmp_by_name(&self, other: &Self, ascending: bool) -> Ordering {
        if ascending {
            self.name.cmp(&other.name)
        } else {
            other.name.cmp(&self.name)
        }
    }

    /// Compares two `Entry` by date and returns an `Ordering`
    #[must_use]
    pub fn cmp_by_date(&self, other: &Self, ascending: bool) -> Ordering {
        if ascending {
            self.date.cmp(&other.date)
        } else {
            other.date.cmp(&self.date)
        }
    }

    /// Compares two `Entry` by size and returns an `Ordering`
    #[must_use]
    pub fn cmp_by_size(&self, other: &Self, ascending: bool) -> Ordering {
        if ascending {
            self.size.cmp(&other.size)
        } else {
            other.size.cmp(&self.size)
        }
    }
}

impl fmt::Display for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.date {
            Some(date) => write!(f, "{:>9}  {}  {}", self.apparent_size, date.strftime(DATE_FORMAT), self.name),
            None => write!(f, "{:>9}  {:>16}  {}", self.apparent_size, "", self.name),
        }
    }
}

#[cfg(test)]
mod tests {
    use {super::Entry, crate::DATE_FORMAT, std::cmp::Ordering};
    #[test]
    fn test_apparent_size_float() {
        let entry = Entry::new("name", "link", "2025-05-20 20:19", "5.0K");
        assert_eq!(entry.size, Some(5120));

        let entry = Entry::new("name", "link", "2025-05-20 20:19", "5.3k");
        assert_eq!(entry.size, Some(5427));
    }

    #[test]
    fn test_apparent_size_infinite() {
        let entry = Entry::new(
            "name",
            "link",
            "2025-05-20 20:19",
            "999999999999999999999999999999999999999999999999999999999.0P",
        );

        assert_eq!(entry.size, None);
    }

    #[test]
    fn test_entry_output() {
        let entry = Entry::new("name", "link", "2025-05-20 20:19", "5.0K");
        let output = format!("{entry}");
        assert_eq!(output, "     5.0K  2025-05-20 20:19  name");
    }

    #[test]
    fn test_apparent_size_usize() {
        let entry = Entry::new("name", "link", "2025-05-20 20:19", "524");

        assert_eq!(entry.size, Some(524));
    }

    #[test]
    fn test_apparent_size_modifier_t() {
        let entry = Entry::new("name", "link", "2025-05-20 20:19", "1t");

        assert_eq!(entry.size, Some(1_099_511_627_776));
    }

    #[test]
    fn test_apparent_size_modifier_p() {
        let entry = Entry::new("name", "link", "2025-05-20 20:19", "1P");

        assert_eq!(entry.size, Some(1_125_899_906_842_624));
    }

    #[test]
    fn test_apparent_size_modifier_tb() {
        let entry = Entry::new("name", "link", "2025-05-20 20:19", "1tB");

        assert_eq!(entry.size, Some(1000000000000));
    }

    #[test]
    fn test_apparent_size_modifier_pb() {
        let entry = Entry::new("name", "link", "2025-05-20 20:19", "1Pb");

        assert_eq!(entry.size, Some(1000000000000000));
    }

    #[test]
    fn test_apparent_size_modifier_tib() {
        let entry = Entry::new("name", "link", "2025-05-20 20:19", "1tiB");

        assert_eq!(entry.size, Some(1_099_511_627_776));
    }

    #[test]
    fn test_apparent_size_modifier_pib() {
        let entry = Entry::new("name", "link", "2025-05-20 20:19", "1Pib");

        assert_eq!(entry.size, Some(1_125_899_906_842_624));
    }

    #[test]
    fn test_apparent_size_modifier_tib_with_space() {
        let entry = Entry::new("name", "link", "2025-05-20 20:19", "1 TiB");

        assert_eq!(entry.size, Some(1_099_511_627_776));
    }

    #[test]
    fn test_apparent_size_modifier_pib_with_space() {
        let entry = Entry::new("name", "link", "2025-05-20 20:19", "1 PiB");

        assert_eq!(entry.size, Some(1_125_899_906_842_624));
    }

    #[test]
    fn test_apparent_size_wrong_modifier() {
        let entry = Entry::new("name", "link", "2025-05-20 20:19", "4 ÀiB");

        assert_eq!(entry.size, None);
    }

    #[test]
    fn test_apparent_size_zero() {
        let entry = Entry::new("name", "link", "2025-05-20 20:19", "0");

        assert_eq!(entry.size, Some(0));
    }

    #[test]
    fn test_apparent_size_directory() {
        let entry = Entry::new("name", "link", "2025-05-20 20:19", " - ");

        assert_eq!(entry.size, None);
    }

    #[test]
    fn test_apparent_size_wrong_input() {
        let entry = Entry::new("name", "link", "2025-05-20 20:19", "Not_A_Size");

        assert_eq!(entry.size, None);
    }

    #[test]
    fn test_capture_size_and_unit() {
        use crate::entry::apparent_size;
        let size = apparent_size("12 Kib");
        assert!(size.is_some());
        let size = size.unwrap();
        assert_eq!(size, 12 * 1024);
    }

    #[test]
    fn test_capture_empty_size_and_unit() {
        use crate::entry::apparent_size;
        let size = apparent_size("");
        assert!(size.is_none());
    }

    #[test]
    fn test_capture_wrong_size_and_unit() {
        use crate::entry::apparent_size;
        let size = apparent_size("Not_A_Size");
        assert!(size.is_none());
    }

    #[test]
    fn test_apparent_size_wrong_input_with_modifier() {
        let entry = Entry::new("name", "link", "2025-05-20 20:19", "Not_A_SizeT");

        assert_eq!(entry.size, None);
    }

    #[test]
    fn test_wrong_date_format_inverted_with_size() {
        let entry = Entry::new("name", "link", "12.0K", "05-2025-20 20:19");

        assert_eq!(entry.date, None);
    }

    #[test]
    fn test_wrong_date_format() {
        let entry = Entry::new("name", "link", "05-2025-20 20:19", "12.0K");

        assert_eq!(entry.date, None);
    }

    #[test]
    fn test_entry_output_wrong_date_format() {
        let entry = Entry::new("name", "link", "05-2025-20 20:19", "12.0K");
        let output = format!("{entry}");
        assert_eq!(output, "    12.0K                    name");
    }

    #[test]
    fn test_cmp_by_name() {
        let entry1 = Entry::new("name", "link", "2025-05-20 20:19", "112");
        let entry2 = Entry::new("othername", "link", "2025-05-20 20:19", "112");

        assert_eq!(entry1.cmp_by_name(&entry2, true), Ordering::Less);
        assert_eq!(entry2.cmp_by_name(&entry1, true), Ordering::Greater);
        assert_eq!(entry1.cmp_by_name(&entry2, false), Ordering::Greater);
        assert_eq!(entry2.cmp_by_name(&entry1, false), Ordering::Less);
    }

    #[test]
    fn test_cmp_by_date() {
        let entry1 = Entry::new("name", "link", "2025-05-21 03:45", "112");
        let entry2 = Entry::new("othername", "link", "2025-05-20 20:19", "112");

        assert_eq!(entry1.cmp_by_date(&entry2, true), Ordering::Greater);
        assert_eq!(entry2.cmp_by_date(&entry1, true), Ordering::Less);
        assert_eq!(entry1.cmp_by_date(&entry2, false), Ordering::Less);
        assert_eq!(entry2.cmp_by_date(&entry1, false), Ordering::Greater);
    }

    #[test]
    fn test_cmp_by_size() {
        let entry1 = Entry::new("name", "link", "2025-05-21 03:45", "4.0k");
        let entry2 = Entry::new("othername", "link", "2025-05-20 20:19", "112");

        assert_eq!(entry1.cmp_by_size(&entry2, true), Ordering::Greater);
        assert_eq!(entry2.cmp_by_size(&entry1, true), Ordering::Less);
        assert_eq!(entry1.cmp_by_size(&entry2, false), Ordering::Less);
        assert_eq!(entry2.cmp_by_size(&entry1, false), Ordering::Greater);
    }

    #[test]
    fn test_date_format_1() {
        let entry = Entry::new("name", "link", "2023-12-03 17:33", "4.0 kib");
        let date_str = entry.date.expect("`2023-12-03 17:33` is a valid date").strftime(DATE_FORMAT).to_string();
        assert_eq!(date_str, "2023-12-03 17:33");
    }

    #[test]
    fn test_date_format_2() {
        let entry = Entry::new("name", "link", "05-Apr-2024 11:59", "4.0 kib");
        let date_str = entry.date.expect("`05-Apr-2024 11:59` is a valid date").strftime(DATE_FORMAT).to_string();
        assert_eq!(date_str, "2024-04-05 11:59");
    }

    #[test]
    fn test_date_format_3() {
        let entry = Entry::new("name", "link", "2021-May-25 20:15", "4.0 kib");
        let date_str = entry.date.expect("`2021-May-25 20:15` is a valid date").strftime(DATE_FORMAT).to_string();
        assert_eq!(date_str, "2021-05-25 20:15");
    }

    #[test]
    fn test_date_format_4() {
        let entry = Entry::new("name", "link", "2023-12-03 17:33:19", "4.0 kib");
        let date_str = entry.date.expect("`2023-12-03 17:33:19` is a valid date").strftime(DATE_FORMAT).to_string();
        assert_eq!(date_str, "2023-12-03 17:33");
    }

    #[test]
    fn test_date_format_5() {
        let entry = Entry::new("name", "link", "05-Apr-2024 11:59:30", "4.0 kib");
        let date_str = entry.date.expect("`05-Apr-2024 11:59:30` is a valid date").strftime(DATE_FORMAT).to_string();
        assert_eq!(date_str, "2024-04-05 11:59");
    }

    #[test]
    fn test_date_format_6() {
        let entry = Entry::new("name", "link", "2021-May-25 20:15:46", "4.0 kib");
        let date_str = entry.date.expect("`2021-May-25 20:15:46` is a valid date").strftime(DATE_FORMAT).to_string();
        assert_eq!(date_str, "2021-05-25 20:15");
    }

    #[test]
    fn test_date_format_7() {
        let entry = Entry::new("name", "link", "2025/10/21 21:53:58", "4.0 kib");
        let date_str = entry.date.expect("`2025/10/21 21:53:58` is a valid date").strftime(DATE_FORMAT).to_string();
        assert_eq!(date_str, "2025-10-21 21:53");
    }

    #[test]
    fn test_date_format_8() {
        let entry = Entry::new("name", "link", "05/31/2025 01:54:45 PM +00:00", "4.0 kib");
        let date_str =
            entry.date.expect("`05/31/2025 01:54:45 PM +00:00` is a valid date").strftime(DATE_FORMAT).to_string();
        assert_eq!(date_str, "2025-05-31 13:54");
    }

    #[test]
    fn test_date_format_9() {
        let entry = Entry::new("name", "link", "2025-10-20T14:17Z", "4.0 kib");
        let date_str = entry.date.expect("`2025-10-20T14:17Z` is a valid date").strftime(DATE_FORMAT).to_string();
        assert_eq!(date_str, "2025-10-20 14:17");
    }

    #[test]
    fn test_date_format_10() {
        let entry = Entry::new("name", "link", "20-10-2025 | 13:52", "4.0 kib");
        let date_str = entry.date.expect("`20-10-2025 | 13:52` is a valid date").strftime(DATE_FORMAT).to_string();
        assert_eq!(date_str, "2025-10-20 13:52");
    }

    #[test]
    fn test_date_format_11() {
        let entry = Entry::new("name", "link", "2025-10-20 16:17 CEST", "4.0 kib");
        let date_str = entry.date.expect("`2025-10-20 16:17 CEST` is a valid date").strftime(DATE_FORMAT).to_string();
        assert_eq!(date_str, "2025-10-20 16:17");
    }

    #[test]
    fn test_date_format_12() {
        let entry = Entry::new("name", "link", "2025-09-06 18:15:23 CST", "4.0 kib");
        let date_str = entry.date.expect("`2025-09-06 18:15:23 CST` is a valid date").strftime(DATE_FORMAT).to_string();
        assert_eq!(date_str, "2025-09-06 18:15");
    }

    #[test]
    fn test_date_format_13() {
        let entry = Entry::new("name", "link", "October 21, 2025 20:53", "4.0 kib");
        let date_str = entry.date.expect("`October 21, 2025 20:53` is a valid date").strftime(DATE_FORMAT).to_string();
        assert_eq!(date_str, "2025-10-21 20:53");
    }

    #[test]
    fn test_date_format_14() {
        let entry = Entry::new("name", "link", "06 Sep 2025 10:15:23 +0000", "4.0 kib");
        let date_str =
            entry.date.expect("`06 Sep 2025 10:15:23 +0000` is a valid date").strftime(DATE_FORMAT).to_string();
        assert_eq!(date_str, "2025-09-06 10:15");
    }

    #[test]
    fn test_date_format_15() {
        let entry = Entry::new("name", "link", "21-10-2025 14:19", "4.0 kib");
        let date_str = entry.date.expect("`21-10-2025 14:19` is a valid date").strftime(DATE_FORMAT).to_string();
        assert_eq!(date_str, "2025-10-21 14:19");
    }

    #[test]
    fn test_date_not_a_format() {
        let entry = Entry::new("name", "link", "21-2025-10, 14:19", "4.0 kib");
        assert!(entry.date.is_none());
    }
}
