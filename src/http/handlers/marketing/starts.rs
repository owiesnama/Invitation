use laravel::auth::Auth;
use laravel::prelude::*;

use crate::config::services::Registration;
use crate::http::Lang;
use crate::http::handlers::marketing;
use crate::http::middleware::{is_visit, source};
use crate::models::{Occasion, SiteCount, SiteEvent, User};
use crate::support::themes;

/// What a call to action says about where it was followed.
#[laravel::query]
pub struct Start {
    /// The name of the page it was on, from `marketing::PAGES` or `demo`; anything else is dropped.
    pub from: Option<String>,
    /// The theme to start in, from a demo; one that doesn't exist is dropped.
    pub theme: Option<String>,
    /// The occasion to start with, from a demo; one that doesn't exist is dropped.
    pub occasion: Option<String>,
    /// The language of the page it was followed from, for the join section while sign-up is closed.
    pub lang: Option<String>,
}

/// Where every call to action leads: a customer to creating an invitation, an administrator, who can't, to their
/// dashboard, and a visitor signed out to creating one too, which signing in or up comes before, or, while sign-up is
/// closed, to the landing page's join section in the page's language. Each is counted as a `start` from its page.
pub async fn show(auth: Auth<User>, Query(start): Query<Start>, request: Request) -> laravel::Result<Redirect> {
    let theme = start.theme.filter(|theme| themes::exists(theme));
    let lang = Lang::of_code(start.lang.as_deref().unwrap_or_default());
    if is_visit(&request) {
        let page = page_named(start.from.as_deref(), theme.as_deref()).unwrap_or_default();
        SiteCount::record(SiteEvent::Start, &page, Some(lang), &source(&request)).await;
    }
    let create = match &theme {
        Some(theme) => {
            let occasion = start
                .occasion
                .filter(|occasion| Occasion::named(occasion).is_some())
                .map_or_else(String::new, |occasion| format!("&occasion={occasion}"));
            format!("/dashboard/invitations/create?theme={theme}{occasion}")
        }
        None => "/dashboard/invitations/create".to_string(),
    };

    Ok(match auth.user().await? {
        Some(user) if user.is_admin() => Redirect::to("/dashboard"),
        Some(_) => Redirect::to(create),
        None if laravel::config().section::<Registration>().open => Redirect::to(create),
        // The theme goes with them, so the message asking to join names it.
        None => {
            let join = marketing::landing(lang, "#join");
            Redirect::to(match theme {
                Some(theme) => join.replacen('#', &format!("?theme={theme}#"), 1),
                None => join,
            })
        }
    })
}

/// The address a page's call to action leads to, naming the page it is on and its language.
pub fn link(from: &str, lang: Lang) -> String {
    match lang {
        Lang::Ar => format!("/start?from={from}"),
        Lang::En => format!("/start?from={from}&lang=en"),
    }
}

/// The Arabic address of the page a call to action names: one of the marketing pages, or a demo of a theme that
/// exists.
fn page_named(from: Option<&str>, theme: Option<&str>) -> Option<String> {
    match from? {
        "demo" => theme.map(|theme| format!("/templates/{theme}")),
        name => marketing::PAGES
            .iter()
            .find(|(page, _)| *page == name)
            .map(|(_, address)| address.to_string()),
    }
}
