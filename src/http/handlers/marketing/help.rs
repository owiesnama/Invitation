use laravel::auth::Auth;
use laravel::inertia::props;
use laravel::prelude::*;
use serde::Serialize;

use crate::config::services::Registration;
use crate::http::Lang;
use crate::http::handlers::marketing::landing;
use crate::http::handlers::marketing::pricing::{self, PackagePrice};
use crate::http::handlers::marketing::{self, About, RequestBy, Visitor, starts};
use crate::models::User;
use crate::support::package_requests::Contact;
use crate::support::retention;

/// What the FAQ's answers depend on, so each says what the platform does now: the landing page's first questions and
/// the help page's read the same.
#[derive(Serialize)]
pub struct Facts {
    /// Whether anyone may make an account, or accounts are opened by invitation.
    registration_open: bool,
    /// How the Package tab lets a couple ask for a package; neither while no contact is set.
    request_by: RequestBy,
    /// Whether guests' attachments are removed some time after a period ends.
    retention: bool,
    /// The packages sold now, cheapest first, for their names, prices and periods.
    packages: Vec<PackagePrice>,
    /// The pages the answers lead to, in the page's language.
    help: String,
    pricing: String,
    gallery: String,
    refunds: String,
    privacy: String,
}

impl Facts {
    pub async fn now(lang: Lang, user: Option<&User>) -> laravel::Result<Self> {
        Ok(Self {
            registration_open: laravel::config().section::<Registration>().open,
            request_by: RequestBy::of(&Contact::current()),
            retention: retention::switched_off().is_none(),
            packages: PackagePrice::on_sale(lang, pricing::shown_currency(None, user).await?).await?,
            help: lang.path("/help"),
            pricing: lang.path("/pricing"),
            gallery: lang.path("/templates"),
            refunds: lang.path("/refunds"),
            privacy: lang.path("/privacy"),
        })
    }
}

/// The help page: the FAQ, written from what the platform does, and how to reach it. There is no contact form, so
/// nothing is stored.
pub async fn show(lang: Lang, auth: Auth<User>) -> laravel::Result<Response> {
    let user = auth.user().await?;
    let visitor = Visitor::of(user.as_ref());
    let asks_to_join = !laravel::config().section::<Registration>().open && matches!(visitor, Visitor::Guest);

    Ok(marketing::render(
        lang,
        "Marketing/Help",
        About {
            page: "/help",
            title: lang.pick("المساعدة والأسئلة الشائعة · مرحب", "Help and questions · Marhab"),
            description: lang.pick(
                "أجوبة عن دعوات مرحب: كيف يفتحها الضيوف، واللغات، والباقات والدفع، والعنوان، وتهاني الضيوف ومرفقاتهم، \
                 وما يحدث بعد الزفاف، وكيف تتواصلان معنا.",
                "Answers about Marhab's invitations: how guests open them, languages, packages and paying, the \
                 address, guests' wishes and attachments, what happens after the wedding, and how to reach us.",
            ),
            picture: None,
        },
        props! {
            lang => lang,
            visitor => visitor,
            asks_to_join => asks_to_join,
            start => starts::link("help", lang),
            other_language => lang.other().path("/help"),
            contact => landing::join(lang, asks_to_join, &Contact::current(), None),
            facts => Facts::now(lang, user.as_ref()).await?,
        },
    )
    .into_response())
}
