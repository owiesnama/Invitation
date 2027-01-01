use laravel::auth::Auth;
use laravel::inertia::{Page, props};
use serde::Serialize;

use crate::config::services::Registration;
use crate::http::Lang;
use crate::http::handlers::marketing::{self, About, starts};
use crate::models::User;
use crate::support::hosts::Hosts;
use crate::support::package_requests::{Contact, Links};

/// Who is looking, for what the calls to action say: `/start` sends each of them on.
#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Visitor {
    Guest,
    Customer,
    Administrator,
}

/// How to reach the platform, for the join section: to ask to join while sign-up is closed, otherwise to ask anything.
#[derive(Serialize)]
struct Join {
    whatsapp: Option<String>,
    email_link: Option<String>,
    email: Option<String>,
}

/// The front page: what the product is, how it works, and how to start, or, while sign-up is closed, how to ask to
/// join.
pub async fn show(lang: Lang, auth: Auth<User>) -> laravel::Result<Page> {
    let visitor = match auth.user().await? {
        Some(user) if user.is_admin() => Visitor::Administrator,
        Some(_) => Visitor::Customer,
        None => Visitor::Guest,
    };
    let registration_open = laravel::config().section::<Registration>().open;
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
        },
        props! {
            lang => lang,
            visitor => visitor,
            registration_open => registration_open,
            start => starts::link("landing", lang),
            other_language => marketing::has_address(other, "/", &hosts).then(|| other.path("/")),
            // Made-up names, as no real couple's are shown.
            example_address => hosts.url_of("sara-yousif").split_once("://").map_or_else(String::new, |(_, address)| address.to_string()),
            join => join(lang, registration_open, &Contact::current()),
        },
    ))
}

fn join(lang: Lang, registration_open: bool, contact: &Contact) -> Join {
    let (subject, text) = match (registration_open, lang) {
        (false, Lang::Ar) => (
            "طلب الانضمام إلى مرحب",
            "السلام عليكم، أرغب في الانضمام إلى مرحب لإنشاء دعوة زفاف.",
        ),
        (false, Lang::En) => (
            "Joining Marhab",
            "Hello, I would like to join Marhab to make a wedding invitation.",
        ),
        (true, Lang::Ar) => ("سؤال عن مرحب", "السلام عليكم، لديّ سؤال عن مرحب."),
        (true, Lang::En) => ("A question about Marhab", "Hello, I have a question about Marhab."),
    };
    let Links { whatsapp, email } = contact.message_links(subject, text);

    Join {
        whatsapp,
        email_link: email,
        email: contact.email.clone(),
    }
}
