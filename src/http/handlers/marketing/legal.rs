use laravel::auth::Auth;
use laravel::axum::extract::OriginalUri;
use laravel::inertia::props;
use laravel::prelude::*;

use crate::http::Lang;
use crate::http::handlers::marketing::{self, About, Visitor};
use crate::models::User;
use crate::support::legal::{self, Policy};

/// The terms, privacy or refund policy, whichever the address names, in its language. While it is a draft, with a
/// placeholder left or not yet approved, the page says so and search engines are kept from it.
pub async fn show(lang: Lang, OriginalUri(uri): OriginalUri, auth: Auth<User>) -> laravel::Result<Response> {
    let Some(name) = legal::POLICIES
        .into_iter()
        .find(|name| uri.path().ends_with(&format!("/{name}")))
    else {
        return Err(laravel::abort(404));
    };
    let policy = Policy::find(name)?;
    let draft = policy.is_draft();
    let text = policy.text(lang);
    let page = format!("/{name}");
    let title = format!("{} · {}", text.title, lang.pick("مرحب", "Marhab"));
    let about = About {
        page: &page,
        title: &title,
        description: &text.summary,
        picture: None,
    };
    let props = props! {
        lang => lang,
        signed_in => !matches!(Visitor::of(auth.user().await?.as_ref()), Visitor::Guest),
        other_language => lang.other().path(&page),
        policy => name,
        text => text,
        updated => &policy.updated,
        draft => draft,
        help => lang.path("/help#contact"),
    };

    Ok(match draft {
        true => marketing::render_unindexed(lang, "Marketing/Legal", about, props),
        false => marketing::render(lang, "Marketing/Legal", about, props),
    }
    .into_response())
}
