//! The marketing site at the platform's host, each page in Arabic at its own address and in English under `/en`. The
//! same handler serves both, so nothing redirects to one by name: addresses come from `Lang::path`.

use laravel::head::{self, Head, OgImage, OgType};
use laravel::inertia::{self, IntoProps, Page};
use serde::Serialize;

use crate::http::Lang;
use crate::models::User;
use crate::support::hosts::Hosts;
use crate::support::package_requests::Contact;
use crate::support::share_card;

pub mod help;
pub mod landing;
pub mod legal;
pub mod pricing;
pub mod starts;
pub mod template_cards;
pub mod templates;

/// Who is looking, for what the calls to action say: `/start` sends each of them on.
#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Visitor {
    Guest,
    Customer,
    Administrator,
}

impl Visitor {
    pub fn of(user: Option<&User>) -> Self {
        match user {
            Some(user) if user.is_admin() => Self::Administrator,
            Some(_) => Self::Customer,
            None => Self::Guest,
        }
    }
}

/// How a couple can ask for a package now, so a page points only at buttons the Package tab shows.
#[derive(Serialize)]
pub struct RequestBy {
    whatsapp: bool,
    email: bool,
}

impl RequestBy {
    pub fn of(contact: &Contact) -> Self {
        Self {
            whatsapp: contact.has_whatsapp(),
            email: contact.email.is_some(),
        }
    }
}

/// What a page says of itself in search results and link previews, in its language.
pub struct About<'a> {
    /// The page's Arabic address, which `Lang::path` turns into each language's.
    pub page: &'a str,
    pub title: &'a str,
    pub description: &'a str,
    /// What link previews show beside the address: a demo's card.
    pub picture: Option<Picture>,
}

/// A page's link preview picture, drawn at the share card's size.
pub struct Picture {
    pub url: String,
    pub alt: String,
}

/// Renders a marketing page: its head, drawn on the server for crawlers and link previews (the title, description,
/// canonical link and the other language's address), and the root view's language, direction and indexing.
pub fn render(lang: Lang, component: &str, about: About, props: impl IntoProps) -> Page {
    page(lang, component, about, props, true)
}

/// Renders a marketing page search engines are kept from, as a legal text is while it is a draft.
pub fn render_unindexed(lang: Lang, component: &str, about: About, props: impl IntoProps) -> Page {
    page(lang, component, about, props, false)
}

fn page(lang: Lang, component: &str, about: About, props: impl IntoProps, indexable: bool) -> Page {
    head::merge(head(lang, &about, &Hosts::current()));

    inertia::render(component, props)
        .with_view_data("lang", lang.code())
        .with_view_data("dir", lang.dir())
        .with_view_data("indexable", indexable)
}

fn head(lang: Lang, about: &About, hosts: &Hosts) -> Head {
    let url = |lang: Lang| format!("{}{}", hosts.platform_url(), lang.path(about.page));
    let head = Head::new()
        .exact_title(about.title)
        .description(about.description)
        .canonical_url(url(lang));
    let head = match &about.picture {
        Some(picture) => head
            .og_type(OgType::Website)
            .og_locale(lang.pick("ar_SA", "en_GB"))
            .og_image(
                OgImage::new(format!("{}{}", hosts.platform_url(), picture.url))
                    .alt(&picture.alt)
                    .size(share_card::WIDTH, share_card::HEIGHT),
            ),
        None => head,
    };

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

/// Where the landing page answers in this language: in English while Arabic `/` redirects to an invitation
/// (`PLATFORM_HOME_INVITATION`). `section` is a fragment on it, such as `#join`, or empty.
pub fn landing(lang: Lang, section: &str) -> String {
    let lang = match has_address(lang, "/", &Hosts::current()) {
        true => lang,
        false => Lang::En,
    };

    lang.path(&format!("/{section}"))
}

/// Whether the page answers in this language, rather than redirect.
pub fn has_address(lang: Lang, page: &str, hosts: &Hosts) -> bool {
    !(lang == Lang::Ar && page == "/" && hosts.home_invitation.is_some())
}
