use laravel::auth::Auth;
use laravel::prelude::*;

use crate::config::services::Registration;
use crate::http::Lang;
use crate::http::handlers::marketing;
use crate::models::User;
use crate::support::themes;

/// What a call to action says about where it was followed.
#[laravel::query]
pub struct Start {
    /// The theme to start in, from a demo; one that doesn't exist is dropped.
    pub theme: Option<String>,
    /// The language of the page it was followed from, for the join section while sign-up is closed.
    pub lang: Option<String>,
}

/// Where every call to action leads: a customer to creating an invitation, an administrator, who can't, to their
/// dashboard, and a visitor signed out to creating one too, which signing in or up comes before, or, while sign-up is
/// closed, to the landing page's join section in the page's language.
pub async fn show(auth: Auth<User>, Query(start): Query<Start>) -> laravel::Result<Redirect> {
    let theme = start.theme.filter(|theme| themes::exists(theme));
    let create = match &theme {
        Some(theme) => format!("/dashboard/invitations/create?theme={theme}"),
        None => "/dashboard/invitations/create".to_string(),
    };

    Ok(match auth.user().await? {
        Some(user) if user.is_admin() => Redirect::to("/dashboard"),
        Some(_) => Redirect::to(create),
        None if laravel::config().section::<Registration>().open => Redirect::to(create),
        // The theme goes with them, so the message asking to join names it.
        None => {
            let join = marketing::landing(Lang::of_code(start.lang.as_deref().unwrap_or_default()), "#join");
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
