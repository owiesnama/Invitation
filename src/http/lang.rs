use std::convert::Infallible;

use laravel::axum::extract::FromRequestParts;
use laravel::axum::http::request::Parts;
use serde::Serialize;

/// The language of a marketing page, from its address: Arabic, the first language, at the pages' own addresses and
/// English under `/en`. Nothing else decides it, so each language has an address of its own to index and share.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Ar,
    En,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::Ar, Lang::En];

    /// The language a request's path is in.
    pub fn of_path(path: &str) -> Self {
        match path.strip_prefix("/en") {
            Some(rest) if rest.is_empty() || rest.starts_with('/') => Self::En,
            _ => Self::Ar,
        }
    }

    /// The language a written code names, such as a query's `lang=en`; anything else is Arabic.
    pub fn of_code(code: &str) -> Self {
        match code {
            "en" => Self::En,
            _ => Self::Ar,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Ar => "ar",
            Self::En => "en",
        }
    }

    pub fn dir(self) -> &'static str {
        match self {
            Self::Ar => "rtl",
            Self::En => "ltr",
        }
    }

    pub fn other(self) -> Self {
        match self {
            Self::Ar => Self::En,
            Self::En => Self::Ar,
        }
    }

    /// A marketing page's address in this language, the page named by its Arabic address: `/` is `/en` in English,
    /// `/pricing` is `/en/pricing`. Every marketing address is built here, so none is written twice.
    pub fn path(self, page: &str) -> String {
        let (path, fragment) = match page.split_once('#') {
            Some((path, fragment)) => (path, format!("#{fragment}")),
            None => (page, String::new()),
        };
        let path = match (self, path) {
            (Self::Ar, _) => path.to_string(),
            (Self::En, "/") => "/en".to_string(),
            (Self::En, _) => format!("/en{path}"),
        };

        format!("{path}{fragment}")
    }

    /// Picks this language's text.
    pub fn pick<'a>(self, ar: &'a str, en: &'a str) -> &'a str {
        match self {
            Self::Ar => ar,
            Self::En => en,
        }
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Lang {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self::of_path(parts.uri.path()))
    }
}
