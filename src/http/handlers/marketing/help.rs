use laravel::auth::Auth;
use laravel::head::{self, Head};
use laravel::inertia::props;
use laravel::prelude::*;

use crate::config::services::Registration;
use crate::http::Lang;
use crate::http::handlers::marketing::faq::{self, Facts};
use crate::http::handlers::marketing::{self, About, Visitor, landing, starts};
use crate::models::User;
use crate::support::package_requests::Contact;

/// The help page: the FAQ, written from what the platform does, and how to reach it. There is no contact form, so
/// nothing is stored.
pub async fn show(lang: Lang, auth: Auth<User>) -> laravel::Result<Response> {
    let user = auth.user().await?;
    let visitor = Visitor::of(user.as_ref());
    let asks_to_join = !laravel::config().section::<Registration>().open && matches!(visitor, Visitor::Guest);
    let questions = faq::questions(lang, &Facts::now(lang, user.as_ref()).await?, "#contact");
    head::merge(Head::new().schema(faq::schema(&questions)));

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
            questions => questions,
        },
    )
    .into_response())
}
