//! The couple's spreadsheets. Every cell a guest wrote goes through here, so none is read as a formula.

use laravel::time::Timestamp;

/// A CSV file as Excel reads Arabic in it: UTF-8 with a byte order mark, every cell quoted, lines ending in CRLF.
pub struct Csv(String);

impl Csv {
    pub fn with_headings(headings: &[&str]) -> Self {
        let mut csv = Self(String::from('\u{feff}'));
        csv.row(headings.iter().copied());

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

/// A quoted cell. One that would start with a formula's first character is turned into text with a leading `'`
/// (OWASP's advice on CSV injection).
fn cell(text: &str) -> String {
    let text = if text.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{text}")
    } else {
        text.to_string()
    };

    format!("\"{}\"", text.replace('"', "\"\""))
}

/// A moment as the couple read it, to the minute, in the wedding's time zone.
pub fn time(at: Timestamp, time_zone: &str) -> String {
    at.in_tz(time_zone)
        .map(|local| local.strftime("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|_| at.strftime("%Y-%m-%d %H:%M").to_string())
}

/// Today's date in the wedding's time zone, for the file's name.
pub fn today(time_zone: &str) -> String {
    let now = laravel::now().timestamp();

    now.in_tz(time_zone)
        .map(|local| local.strftime("%Y-%m-%d").to_string())
        .unwrap_or_else(|_| now.strftime("%Y-%m-%d").to_string())
}
