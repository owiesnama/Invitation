//! The marketing site at the platform's host, each page in Arabic at its own address and in English under `/en`. The
//! same handler serves both, so nothing redirects to one by name: addresses come from `Lang::path`.

use laravel::head::{self, Head};
use laravel::inertia::{self, IntoProps, Page};

use crate::http::Lang;
use crate::support::hosts::Hosts;

pub mod landing;
pub mod starts;

/// What a page says of itself in search results and link previews, in its language.
pub struct About<'a> {
    /// The page's Arabic address, which `Lang::path` turns into each language's.
    pub page: &'a str,
    pub title: &'a str,
    pub description: &'a str,
}

/// Renders a marketing page: its head, drawn on the server for crawlers and link previews (the title, description,
/// canonical link and the other language's address), and the root view's language, direction and indexing.
pub fn render(lang: Lang, component: &str, about: About, props: impl IntoProps) -> Page {
    head::merge(head(lang, &about, &Hosts::current()));

    inertia::render(component, props)
        .with_view_data("lang", lang.code())
        .with_view_data("dir", lang.dir())
        .with_view_data("indexable", true)
}

fn head(lang: Lang, about: &About, hosts: &Hosts) -> Head {
    let url = |lang: Lang| format!("{}{}", hosts.platform_url(), lang.path(about.page));
    let head = Head::new()
        .exact_title(about.title)
        .description(about.description)
        .canonical_url(url(lang));

    // `hreflang` must name addresses that answer: with `PLATFORM_HOME_INVITATION`, Arabic `/` is a redirect.
    let languages: Vec<Lang> = Lang::ALL
        .into_iter()
        .filter(|lang| has_address(*lang, about.page, hosts))
        .collect();
    let default = if languages.contains(&Lang::Ar) {
        Lang::Ar
    } else {
        Lang::En
    };

    languages
        .into_iter()
        .fold(head, |head, lang| head.alternate(lang.code(), url(lang)))
        .alternate("x-default", url(default))
}

/// Whether the page answers in this language, rather than redirect.
pub fn has_address(lang: Lang, page: &str, hosts: &Hosts) -> bool {
    !(lang == Lang::Ar && page == "/" && hosts.home_invitation.is_some())
}
