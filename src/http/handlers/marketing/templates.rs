use laravel::auth::Auth;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde::Serialize;

use crate::config::services::Registration;
use crate::http::Lang;
use crate::http::handlers::marketing::{self, About, Picture, starts};
use crate::models::{MediaKind, Occasion, Package, Snapshot, User};
use crate::support::share_card::ShareCard;
use crate::support::themes::{self, Bilingual, Look, Theme};
use crate::support::wedding::{self, Wedding};

/// The occasion whose demo has one name, as its address and `/start` write it.
const GRADUATION: &str = "graduation";

/// A theme as the gallery and the landing page show it, in the page's language.
#[derive(Serialize)]
pub struct ThemeCard {
    slug: String,
    name: String,
    description: String,
    swatches: Vec<String>,
    /// Its half-size share card, drawn with the sample details.
    picture: String,
    demo: String,
    /// The packages that include it, cheapest first, by their names in the page's language; left out where the
    /// page doesn't say.
    #[serde(skip_serializing_if = "Option::is_none")]
    packages: Option<Vec<String>>,
    /// Whether every package sold includes it.
    #[serde(skip_serializing_if = "Option::is_none")]
    in_every_package: Option<bool>,
}

impl ThemeCard {
    /// `themes` in the library's order, the default first, each with the packages including it when given them.
    pub fn all_of<'a>(
        themes: impl IntoIterator<Item = &'a Theme>,
        lang: Lang,
        packages: Option<&[Snapshot]>,
    ) -> laravel::Result<Vec<Self>> {
        themes
            .into_iter()
            .map(|theme| Self::of(theme, lang, packages))
            .collect()
    }

    fn of(theme: &Theme, lang: Lang, packages: Option<&[Snapshot]>) -> laravel::Result<Self> {
        let including: Option<Vec<String>> = packages.map(|packages| {
            packages
                .iter()
                .filter(|package| package.limits.allows_theme(&theme.slug))
                .map(|package| lang.pick(&package.name_ar, &package.name_en).to_string())
                .collect()
        });

        Ok(Self {
            name: pick(&theme.name, lang),
            description: pick(&theme.description, lang),
            swatches: theme.swatches.clone(),
            picture: card_url(&theme.slug, true)?,
            demo: lang.path(&format!("/templates/{}", theme.slug)),
            in_every_package: packages
                .zip(including.as_ref())
                .map(|(packages, including)| !packages.is_empty() && including.len() == packages.len()),
            packages: including,
            slug: theme.slug.clone(),
        })
    }
}

/// The gallery: every theme in the library, each with its picture, what it says of itself, the packages that
/// include it and a link to its demo.
pub async fn index(lang: Lang, auth: Auth<User>) -> laravel::Result<Response> {
    let packages = Package::on_sale().await?;

    Ok(marketing::render(
        lang,
        "Marketing/Templates",
        About {
            page: "/templates",
            title: lang.pick("تصاميم الدعوات · مرحب", "Invitation designs · Marhab"),
            description: lang.pick(
                "تصاميم دعوات للزفاف وكل مناسبة، بالعربية والإنجليزية، لكلٍّ منها عرض حيّ بتفاصيل افتراضية. اختاروا تصميماً وابدؤوا دعوتكم.",
                "Invitation designs for weddings and every occasion, in Arabic and English, each with a live demo in \
                 made-up details. Choose one and start your invitation.",
            ),
            picture: None,
        },
        props! {
            lang => lang,
            signed_in => auth.user().await?.is_some(),
            other_language => lang.other().path("/templates"),
            themes => ThemeCard::all_of(themes::library(), lang, Some(&packages))?,
        },
    )
    .into_response())
}

/// What a demo's guests' wall shows: made-up wishes, approved.
#[derive(Serialize)]
struct SampleWish {
    name: &'static str,
    message: Option<&'static str>,
    created_at: Timestamp,
    media: Option<()>,
}

/// The props every theme reads, as `Invitation.vue` passes them, and the demo's own bar.
#[derive(Serialize)]
struct DemoPage {
    lang: Lang,
    theme: String,
    name: String,
    occasion: Occasion,
    wedding: Wedding,
    look: Look,
    photo: Option<String>,
    /// `None`, which plays the first piece.
    music: Option<String>,
    approved_wishes: Vec<SampleWish>,
    own_wish: Option<()>,
    wish_media: Vec<MediaKind>,
    gallery: String,
    start: String,
    /// Signed out while sign-up is closed: the button asks to join, as `/start` leads there.
    asks_to_join: bool,
    framed: bool,
    /// The demo with two names and with one, the one shown first.
    demos: [OtherDemo; 2],
}

/// How a demo is asked for.
#[laravel::query]
pub struct Shown {
    /// Given by the landing page's phone (`framed_url`): the demo without its bar, which isn't counted as a view.
    pub frame: Option<String>,
    /// What the demo is for: `graduation` shows it with one name; anything else is a wedding.
    pub occasion: Option<String>,
}

/// The same demo for another occasion, as its bar offers it.
#[derive(Serialize)]
struct OtherDemo {
    occasion: Occasion,
    href: String,
}

/// A theme's live demo: the theme drawn with the sample details, as guests would see it, with forms that send
/// nothing. It reads no invitation, wish or entitlement and writes nothing.
pub async fn show(
    lang: Lang,
    Params(slug): Params<String>,
    Query(shown): Query<Shown>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(theme) = themes::find(&slug) else {
        laravel::abort!(404);
    };
    // Only a full load draws the root view, which links the themes' faces; a visit from a platform page has none.
    if request.header("X-Inertia").is_some() {
        return Ok(inertia::location(request.full_url())?.into_response());
    }

    let occasion = match shown.occasion.as_deref() {
        Some(GRADUATION) => Occasion::Graduation,
        _ => Occasion::Wedding,
    };
    let sample = wedding::sample_for(occasion);
    let start = format!("{}&theme={slug}", starts::link("demo", lang));
    let name = pick(&theme.name, lang);
    let page = format!("/templates/{slug}");
    let title = match lang {
        Lang::Ar => format!("تصميم {name} · مرحب"),
        Lang::En => format!("{name} design · Marhab"),
    };
    let description = pick(&theme.description, lang);

    Ok(marketing::render(
        lang,
        "Marketing/Demo",
        About {
            page: &page,
            title: &title,
            description: &description,
            picture: Some(Picture {
                url: card_url(&slug, false)?,
                alt: title.clone(),
            }),
        },
        DemoPage {
            lang,
            theme: slug.clone(),
            name,
            occasion,
            look: theme.look(None),
            photo: None,
            music: None,
            approved_wishes: sample_wishes(lang, occasion, &sample),
            wedding: sample,
            own_wish: None,
            wish_media: vec![MediaKind::Photo, MediaKind::Audio, MediaKind::Video],
            gallery: lang.path("/templates"),
            start: match occasion {
                Occasion::Graduation => format!("{start}&occasion={GRADUATION}"),
                _ => start,
            },
            asks_to_join: !laravel::config().section::<Registration>().open && auth.user().await?.is_none(),
            framed: shown.frame.is_some(),
            demos: [Occasion::Wedding, Occasion::Graduation].map(|occasion| OtherDemo {
                occasion,
                href: demo_url(&slug, lang, occasion),
            }),
        },
    )
    .into_response())
}

/// Where a theme's demo is, for a wedding or, with one name, a graduation.
pub fn demo_url(slug: &str, lang: Lang, occasion: Occasion) -> String {
    let demo = lang.path(&format!("/templates/{slug}"));

    match occasion {
        Occasion::Graduation => format!("{demo}?occasion={GRADUATION}"),
        _ => demo,
    }
}

/// A theme's demo as the landing page's phone draws it.
pub fn framed_url(slug: &str, lang: Lang) -> String {
    lang.path(&format!("/templates/{slug}?frame=1"))
}

/// Where a theme's demo card is served, at its current version: in full for link previews, or half-size.
pub fn card_url(slug: &str, half: bool) -> laravel::Result<String> {
    let version = ShareCard::demo(slug)?.map(|card| card.version).unwrap_or_default();
    let size = if half { "&size=half" } else { "" };

    Ok(format!("/templates/{slug}/card.jpg?v={version}{size}"))
}

fn sample_wishes(lang: Lang, occasion: Occasion, sample: &Wedding) -> Vec<SampleWish> {
    let wishes = match (occasion, lang) {
        (Occasion::Graduation, Lang::Ar) => [
            ("منى", "ألف مبروك التخرج يا ليان! تعبك وسهرك أثمرا."),
            ("عمر", "فخورون بكِ، ومن نجاح إلى نجاح إن شاء الله."),
            ("ليلى", "فرحتي بكِ لا توصف، وهذه أول الطريق."),
        ],
        (Occasion::Graduation, Lang::En) => [
            ("Mona", "Congratulations, Layan! All that hard work paid off."),
            ("Omar", "So proud of you. Here is to many more successes."),
            ("Layla", "I could not be happier for you. This is only the start."),
        ],
        (_, Lang::Ar) => [
            (
                "منى",
                "ألف مبروك يا سارة ويا يوسف، جعله الله زواجاً مباركاً وأيامكما كلها فرح.",
            ),
            ("عمر", "بالرفاء والبنين، ونراكما في القاعة إن شاء الله!"),
            ("ليلى", "فرحتي بكما لا توصف، ربنا يتمم لكما على خير."),
        ],
        (_, Lang::En) => [
            (
                "Mona",
                "Congratulations, Sara and Yousif! Wishing you a blessed marriage and many happy years.",
            ),
            ("Omar", "Mabrook to you both. See you at the hall!"),
            ("Layla", "So happy for you two. May it all go beautifully."),
        ],
    };
    // Sent in the weeks before the sample's day, newest first, as the wall lists them.
    let sent = [(15, 18, 20), (21, 9, 5), (27, 20, 40)];

    wishes
        .into_iter()
        .zip(sent)
        .map(|((name, message), (days_before, hour, minute))| SampleWish {
            name,
            message: Some(message),
            created_at: sample
                .day
                .checked_sub(days_before.days())
                .ok()
                .and_then(|day| day.at(hour, minute, 0, 0).in_tz("UTC").ok())
                .map(|moment| moment.timestamp())
                .expect("a sample wish's time reads"),
            media: None,
        })
        .collect()
}

fn pick(text: &Bilingual, lang: Lang) -> String {
    lang.pick(&text.ar, &text.en).to_string()
}
