//! The couple's spreadsheets. Every cell a guest wrote goes through here, so none is read as a formula.

use laravel::time::Timestamp;
use laravel::time::tz::TimeZone;

/// A CSV file as Excel reads Arabic in it: UTF-8 with a byte order mark, every cell quoted, lines ending in CRLF.
pub struct Csv(String);

impl Csv {
    pub fn with_headings<S: AsRef<str>>(headings: impl IntoIterator<Item = S>) -> Self {
        let mut csv = Self(String::from('\u{feff}'));
        csv.row(headings);

        csv
    }

    pub fn row<S: AsRef<str>>(&mut self, cells: impl IntoIterator<Item = S>) {
        let cells: Vec<String> = cells.into_iter().map(|text| cell(text.as_ref())).collect();
        self.0.push_str(&cells.join(","));
        self.0.push_str("\r\n");
    }

    pub fn into_string(self) -> String {
        self.0
    }
}

/// What a spreadsheet may take as the start of a formula, also in their full-width forms, which some read the same.
const FORMULA_STARTS: [char; 10] = ['=', '+', '-', '@', '\t', '\r', '＝', '＋', '－', '＠'];

/// A quoted cell. One that would start a formula, also after leading spaces or line breaks a spreadsheet may skip, is
/// turned into text with a leading `'` (OWASP's advice on CSV injection).
fn cell(text: &str) -> String {
    let formula = text.starts_with(FORMULA_STARTS) || text.trim_start().starts_with(FORMULA_STARTS);
    let text = if formula { format!("'{text}") } else { text.to_string() };

    format!("\"{}\"", text.replace('"', "\"\""))
}

/// A moment as the couple read it, to the minute.
pub fn time(at: Timestamp, time_zone: &TimeZone) -> String {
    at.to_zoned_datetime(time_zone.clone())
        .strftime("%Y-%m-%d %H:%M")
        .to_string()
}

/// Today's date, for the file's name.
pub fn today(time_zone: &TimeZone) -> String {
    laravel::now()
        .timestamp()
        .to_zoned_datetime(time_zone.clone())
        .strftime("%Y-%m-%d")
        .to_string()
}
