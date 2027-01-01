use laravel::auth::Auth;
use laravel::axum::extract::OriginalUri;
use laravel::inertia::props;
use laravel::prelude::*;
use serde::Serialize;

use crate::config::services::Registration;
use crate::http::Lang;
use crate::http::handlers::marketing::pricing::{self, PackagePrice};
use crate::http::handlers::marketing::templates::ThemeCard;
use crate::http::handlers::marketing::{self, About, starts};
use crate::models::User;
use crate::support::hosts::{EXAMPLE_SLUG, Hosts};
use crate::support::package_requests::{Contact, Links};
use crate::support::themes::{self, Theme};

/// How many themes the landing page shows before leading to the gallery.
const THEMES_SHOWN: usize = 6;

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

/// How to reach the platform, for the join section: to ask to join while sign-up is closed and the visitor has no
/// account, otherwise to ask anything.
#[derive(Serialize)]
struct Join {
    whatsapp: Option<String>,
    email_link: Option<String>,
    email: Option<String>,
}

/// The theme a demo's visitor asked to join with, carried by `/start` while sign-up is closed.
#[laravel::query]
pub struct Asked {
    pub theme: Option<String>,
}

/// The front page: what the product is, how it works, and how to start, or, while sign-up is closed, how to ask to
/// join.
pub async fn show(
    lang: Lang,
    OriginalUri(uri): OriginalUri,
    auth: Auth<User>,
    Query(asked): Query<Asked>,
) -> laravel::Result<Response> {
    // The router answers `/en/` as `/en`; one address keeps search engines from holding two copies.
    if uri.path() == "/en/" {
        return Ok(Redirect::to(lang.path("/")).permanent().into_response());
    }
    let user = auth.user().await?;
    let visitor = Visitor::of(user.as_ref());
    let registration_open = laravel::config().section::<Registration>().open;
    // Only a visitor without an account is told about the closed beta and asked to join; anyone signed in has one.
    let asks_to_join = !registration_open && matches!(visitor, Visitor::Guest);
    let hosts = Hosts::current();
    let other = lang.other();

    Ok(marketing::render(
        lang,
        "Marketing/Landing",
        About {
            page: "/",
            title: lang.pick(
                "مرحب · دعوات زفاف إلكترونية بالعربية والإنجليزية",
                "Marhab · Arabic and English wedding invitations",
            ),
            description: lang.pick(
                "صمّما دعوة زفافكما بالعربية والإنجليزية، وشاركاها مع ضيوفكما برابط واحد على واتساب. يفتحها الضيوف من \
                 هواتفهم، ويتركون لكما تهانيهم، ويردّون على الدعوة.",
                "Design your wedding invitation in Arabic and English and share it with your guests in one link on \
                 WhatsApp. They open it on their phones, leave you their wishes and tell you whether they are coming.",
            ),
            picture: None,
        },
        props! {
            lang => lang,
            visitor => visitor,
            registration_open => registration_open,
            asks_to_join => asks_to_join,
            start => starts::link("landing", lang),
            other_language => marketing::has_address(other, "/", &hosts).then(|| other.path("/")),
            // Made-up names, as no real couple's are shown.
            example_address => hosts.url_of(EXAMPLE_SLUG).split_once("://").map_or_else(String::new, |(_, address)| address.to_string()),
            join => join(lang, asks_to_join, &Contact::current(), asked.theme.as_deref().and_then(themes::find)),
            themes => ThemeCard::all_of(themes::library().iter().take(THEMES_SHOWN), lang, None)?,
            theme_count => themes::library().len(),
            gallery => lang.path("/templates"),
            packages => PackagePrice::on_sale(lang, pricing::shown_currency(None, user.as_ref()).await?).await?,
            pricing => lang.path("/pricing"),
        },
    )
    .into_response())
}

fn join(lang: Lang, asks_to_join: bool, contact: &Contact, theme: Option<&Theme>) -> Join {
    let (subject, text) = match (asks_to_join, lang) {
        (true, Lang::Ar) => (
            "طلب الانضمام إلى مرحب",
            match theme {
                Some(theme) => format!(
                    "السلام عليكم، أرغب في الانضمام إلى مرحب لإنشاء دعوة زفاف بتصميم «{}».",
                    theme.name.ar
                ),
                None => "السلام عليكم، أرغب في الانضمام إلى مرحب لإنشاء دعوة زفاف.".to_string(),
            },
        ),
        (true, Lang::En) => (
            "Joining Marhab",
            match theme {
                Some(theme) => format!(
                    "Hello, I would like to join Marhab to make a wedding invitation in the {} design.",
                    theme.name.en
                ),
                None => "Hello, I would like to join Marhab to make a wedding invitation.".to_string(),
            },
        ),
        (false, Lang::Ar) => ("سؤال عن مرحب", "السلام عليكم، لديّ سؤال عن مرحب.".to_string()),
        (false, Lang::En) => (
            "A question about Marhab",
            "Hello, I have a question about Marhab.".to_string(),
        ),
    };
    let Links { whatsapp, email } = contact.message_links(subject, &text);

    Join {
        whatsapp,
        email_link: email,
        email: contact.email.clone(),
    }
}
