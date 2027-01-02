use laravel::auth::Auth;
use laravel::axum::extract::OriginalUri;
use laravel::head::schema::{Organization, WebSite};
use laravel::head::{self, Head};
use laravel::inertia::props;
use laravel::prelude::*;
use serde::Serialize;

use crate::config::services::Registration;
use crate::http::Lang;
use crate::http::handlers::marketing::faq::{self, Facts};
use crate::http::handlers::marketing::pricing::{self, PackagePrice};
use crate::http::handlers::marketing::templates::{self, ThemeCard};
use crate::http::handlers::marketing::{self, About, Visitor, starts};
use crate::models::{Occasion, User};
use crate::support::hosts::{EXAMPLE_SLUG, Hosts};
use crate::support::package_requests::{Contact, Links};
use crate::support::themes::{self, Theme};
use crate::support::wedding::{self, LinkPreview};

/// How many themes the landing page shows before leading to the gallery.
const THEMES_SHOWN: usize = 6;

/// The theme live in the hero's phone. Its pictures, `public/live/{theme}-{lang}.jpg`, are its demo's first screen.
const LIVE_THEME: &str = "gold";

/// The invitation live in the hero.
#[derive(Serialize)]
struct Live {
    src: String,
    picture: String,
    /// The same demo on a page of its own.
    demo: String,
}

/// An invitation's link as a chat shows it.
#[derive(Serialize)]
struct SharedLink {
    title: String,
    summary: String,
    picture: String,
}

/// How to reach the platform, for the join section: to ask to join while sign-up is closed and the visitor has no
/// account, otherwise to ask anything.
#[derive(Serialize)]
pub struct Join {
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
    head::merge(about_the_site(lang, &hosts));
    let LinkPreview { title, summary, .. } = wedding::sample().link_preview(Occasion::Wedding);

    Ok(marketing::render(
        lang,
        "Marketing/Landing",
        About {
            page: "/",
            title: lang.pick(
                "مرحب · دعوات إلكترونية للزفاف وكل مناسبة، بالعربية والإنجليزية",
                "Marhab · Arabic and English invitations for weddings and every occasion",
            ),
            description: lang.pick(
                "صمّموا دعوة زفافكم أو أي مناسبة بالعربية والإنجليزية، وشاركوها مع ضيوفكم برابط واحد على واتساب. يفتحها الضيوف من \
                 هواتفهم، ويتركون لكم تهانيهم، ويردّون على الدعوة.",
                "Design the invitation to your wedding or any occasion, in Arabic and English, and share it with your \
                 guests in one link on WhatsApp. They open it on their phones, leave you their wishes and tell you whether they are coming.",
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
            live => Live {
                src: templates::framed_url(LIVE_THEME, lang),
                picture: format!("/live/{LIVE_THEME}-{}.jpg", lang.code()),
                demo: lang.path(&format!("/templates/{LIVE_THEME}")),
            },
            shared_link => SharedLink { title, summary, picture: templates::card_url(LIVE_THEME, true)? },
            privacy => lang.path("/privacy"),
            // Made-up names, as no real host's are shown.
            example_address => hosts.url_of(EXAMPLE_SLUG).split_once("://").map_or_else(String::new, |(_, address)| address.to_string()),
            join => join(lang, asks_to_join, &Contact::current(), asked.theme.as_deref().and_then(themes::find)),
            one_name_demo => templates::demo_url(LIVE_THEME, lang, Occasion::Graduation),
            themes => ThemeCard::all_of(themes::library().iter().take(THEMES_SHOWN), lang, None)?,
            theme_count => themes::library().len(),
            gallery => lang.path("/templates"),
            packages => PackagePrice::on_sale(lang, pricing::shown_currency(None, user.as_ref()).await?).await?,
            pricing => lang.path("/pricing"),
            questions => faq::questions(lang, &Facts::now(lang, user.as_ref()).await?, "#join")
                .into_iter()
                .take(faq::LANDING_QUESTIONS)
                .collect::<Vec<_>>(),
            help => lang.path("/help"),
        },
    )
    .into_response())
}

/// Who runs the site and what it is, for search results: the platform's name in the page's language, the other as
/// its alternate, and the landing page's address.
fn about_the_site(lang: Lang, hosts: &Hosts) -> Head {
    let (name, alternate) = (lang.pick("مرحب", "Marhab"), lang.other().pick("مرحب", "Marhab"));
    let url = format!("{}{}", hosts.platform_url(), marketing::landing(lang, ""));
    // One identity for both languages' pages, so a crawler takes them for the same organization and site.
    let id = |thing: &str| format!("{}/#{thing}", hosts.platform_url());

    Head::new()
        .schema(
            Organization::new()
                .set("@id", id("organization"))
                .name(name)
                .url(&url)
                .logo(format!("{}/apple-touch-icon.png", hosts.platform_url()))
                .set("alternateName", alternate),
        )
        .schema(
            WebSite::new()
                .set("@id", id("website"))
                .name(name)
                .url(&url)
                .set("alternateName", alternate)
                .set("inLanguage", lang.code())
                .set("publisher", serde_json::json!({ "@id": id("organization") })),
        )
}

pub fn join(lang: Lang, asks_to_join: bool, contact: &Contact, theme: Option<&Theme>) -> Join {
    let (subject, text) = match (asks_to_join, lang) {
        (true, Lang::Ar) => (
            "طلب الانضمام إلى مرحب",
            match theme {
                Some(theme) => format!(
                    "السلام عليكم، أرغب في الانضمام إلى مرحب لإنشاء دعوة بتصميم «{}».",
                    theme.name.ar
                ),
                None => "السلام عليكم، أرغب في الانضمام إلى مرحب لإنشاء دعوة.".to_string(),
            },
        ),
        (true, Lang::En) => (
            "Joining Marhab",
            match theme {
                Some(theme) => format!(
                    "Hello, I would like to join Marhab to make an invitation in the {} design.",
                    theme.name.en
                ),
                None => "Hello, I would like to join Marhab to make an invitation.".to_string(),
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
