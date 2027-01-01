//! The terms, privacy and refund policies: their text is the owner's, kept as JSON in `resources/legal/` (`LEGAL_PATH`), read by
//! `marketing::legal` and checked by `legal:check`. Each sentence only the owner can supply or approve carries a
//! marker, «[للمالك: …]» in Arabic and "[owner: …]" in English, and a policy stays a draft, shown as one and kept out
//! of search, until every marker is gone and the owner has set `approved`.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::config::services::Legal;
use crate::http::Lang;

/// The policies, each by its page's name: `/terms`, `/privacy` and `/refunds`.
pub const POLICIES: [&str; 3] = ["terms", "privacy", "refunds"];

/// What follows the bracket of a marker of what only the owner can supply or approve, in either language, whatever
/// its case and the spaces before it.
const MARKERS: [&str; 2] = ["للمالك", "owner"];

/// Where the policies are read from: `resources/legal/`, beside the app's other resources, unless `LEGAL_PATH` says.
pub fn folder() -> String {
    laravel::config().section::<Legal>().path.clone()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    /// Set by the owner once the text, in both languages, is theirs.
    pub approved: bool,
    /// The day the text last changed, as YYYY-MM-DD.
    pub updated: String,
    pub ar: Text,
    pub en: Text,
}

/// A policy in one language.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub title: String,
    /// What the page says of itself in search results and link previews.
    pub summary: String,
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub heading: String,
    #[serde(default)]
    pub paragraphs: Vec<String>,
    /// A list after the paragraphs.
    #[serde(default)]
    pub items: Vec<String>,
}

/// One thing the owner still has to supply or approve, and where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placeholder {
    pub lang: Lang,
    /// The section's heading, or the title or summary.
    pub place: String,
    pub text: String,
}

impl Policy {
    /// A policy from the policies' folder; `name` must be one of `POLICIES`.
    pub fn find(name: &str) -> laravel::Result<Self> {
        Self::read(Path::new(&folder()), name)
    }

    pub fn read(folder: &Path, name: &str) -> laravel::Result<Self> {
        let path = folder.join(format!("{name}.json"));
        let json = fs::read_to_string(&path)
            .map_err(|error| laravel::Error::msg(format!("{} can't be read: {error}", path.display())))?;

        serde_json::from_str(&json)
            .map_err(|error| laravel::Error::msg(format!("{} isn't a policy: {error}", path.display())))
    }

    pub fn text(&self, lang: Lang) -> &Text {
        match lang {
            Lang::Ar => &self.ar,
            Lang::En => &self.en,
        }
    }

    /// Whether the page must say it is a draft and stay out of search: the owner hasn't approved it, or a marker is
    /// left in either language.
    pub fn is_draft(&self) -> bool {
        !self.approved || !self.placeholders().is_empty()
    }

    /// Every marker left, in either language, with where it is.
    pub fn placeholders(&self) -> Vec<Placeholder> {
        Lang::ALL
            .into_iter()
            .flat_map(|lang| {
                let text = self.text(lang);
                let mut found = Vec::new();
                for (place, line) in text.lines() {
                    for marker in markers_in(line) {
                        found.push(Placeholder {
                            lang,
                            place: place.to_string(),
                            text: marker.to_string(),
                        });
                    }
                }
                found
            })
            .collect()
    }

    /// What is wrong with the file's shape, whatever the owner has left to fill: each language titled, with the same
    /// number of sections, none empty, and the day it changed written as a date.
    pub fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.updated.parse::<laravel::time::civil::Date>().is_err() {
            problems.push(format!(
                "`updated` is `{}`, not a day written as YYYY-MM-DD",
                self.updated
            ));
        }
        if self.ar.sections.len() != self.en.sections.len() {
            problems.push(format!(
                "Arabic has {} sections and English {}",
                self.ar.sections.len(),
                self.en.sections.len()
            ));
        }
        for lang in Lang::ALL {
            let text = self.text(lang);
            if text.title.trim().is_empty() || text.summary.trim().is_empty() {
                problems.push(format!("the {} title or summary is empty", lang.code()));
            }
            for section in &text.sections {
                if section.heading.trim().is_empty() || (section.paragraphs.is_empty() && section.items.is_empty()) {
                    problems.push(format!("a {} section is empty: `{}`", lang.code(), section.heading));
                }
                if section
                    .paragraphs
                    .iter()
                    .chain(&section.items)
                    .any(|line| line.trim().is_empty())
                {
                    problems.push(format!(
                        "`{}` ({}) has an empty paragraph or item",
                        section.heading,
                        lang.code()
                    ));
                }
            }
            // Approved text has nothing left in brackets but markers, which make it a draft: a marker mistyped, such
            // as «[الملك: …]» or "[ownr: …]", would otherwise pass.
            if self.approved {
                for (place, line) in text.lines() {
                    let unmarked = markers_in(line)
                        .iter()
                        .fold(line.to_string(), |line, marker| line.replace(marker, ""));
                    if unmarked.contains(['[', ']']) {
                        problems.push(format!(
                            "a bracket is left in the approved {} text, in {place}: `{line}`",
                            lang.code()
                        ));
                    }
                }
            }
        }

        problems
    }
}

impl Text {
    /// Every line of the text, each with the place it is in.
    fn lines(&self) -> impl Iterator<Item = (&str, &str)> {
        [("title", self.title.as_str()), ("summary", self.summary.as_str())]
            .into_iter()
            .chain(self.sections.iter().flat_map(|section| {
                std::iter::once(section.heading.as_str())
                    .chain(section.paragraphs.iter().map(String::as_str))
                    .chain(section.items.iter().map(String::as_str))
                    .map(move |line| (section.heading.as_str(), line))
            }))
    }
}

/// The markers in a line, each from its opening bracket to its closing one, or to the end of the line if it never
/// closes. Either language's marker counts in either language, so none slips through in the wrong one.
fn markers_in(line: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(start) = line[from..].find('[').map(|at| from + at) {
        let marked = &line[start..];
        let end = marked.find(']').map_or(marked.len(), |end| end + 1);
        let after = marked[1..].trim_start();
        let is_marker = MARKERS.iter().any(|marker| {
            after
                .get(..marker.len())
                .is_some_and(|word| word.eq_ignore_ascii_case(marker))
        });
        match is_marker {
            true => {
                found.push(&marked[..end]);
                from = start + end;
            }
            false => from = start + 1,
        }
    }

    found
}

#[cfg(test)]
mod tests {
    use super::markers_in;

    #[test]
    fn markers_are_found_in_either_language_and_unclosed_ones_too() {
        assert_eq!(
            markers_in("يديره [للمالك: اسم الجهة]، في [للمالك: العنوان]."),
            ["[للمالك: اسم الجهة]", "[للمالك: العنوان]"]
        );
        assert_eq!(
            markers_in("Run by [owner: the entity's name]."),
            ["[owner: the entity's name]"]
        );
        assert_eq!(markers_in("Left open [owner: the address"), ["[owner: the address"]);
        assert!(markers_in("Nothing to fill [here].").is_empty());
    }

    #[test]
    fn markers_are_found_whatever_their_case_and_spaces() {
        for line in [
            "[Owner: x]",
            "[OWNER: x]",
            "[ owner: x]",
            "[  Owner x]",
            "[ للمالك: x]",
            "[للمالك x]",
        ] {
            assert_eq!(markers_in(&format!("a {line} b")), [line], "{line}");
        }
        assert_eq!(markers_in("[a] [ owner: x]"), ["[ owner: x]"]);
    }
}
