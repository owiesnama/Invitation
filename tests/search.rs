use std::fs;

use app::models::{Invitation, Package, User};
use app::support::money;
use app::support::share_card::{self, Size};
use app::support::themes;
use app::testing::{at, dashboard};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::Value;

/// The site's link preview picture is the SVG kept beside it, drawn with the platform's fonts, so it can't drift from
/// its source. `DRAW_SITE_PICTURE=1 cargo test site_picture` draws it again after the SVG changes. Compared by its
/// pixels rather than its bytes, so JPEG's rounding on another machine isn't a change, but closely enough that one
/// letter changed is: a pixel is different when a channel is off by more than 48, and twenty such pixels fail.
#[test]
fn the_site_picture_is_drawn_from_its_svg() {
    let svg = fs::read_to_string("resources/og/marhab.svg").unwrap();
    let drawn = share_card::draw_svg(&svg, Size::Full).unwrap();
    if std::env::var_os("DRAW_SITE_PICTURE").is_some() {
        fs::write("public/og.jpg", &drawn).unwrap();
    }

    let drawn = image::load_from_memory(&drawn).unwrap().to_rgb8();
    let served = image::load_from_memory(&fs::read("public/og.jpg").unwrap())
        .unwrap()
        .to_rgb8();
    assert_eq!(served.dimensions(), (share_card::WIDTH, share_card::HEIGHT));
    assert_eq!(drawn.dimensions(), served.dimensions());
    let different = drawn
        .pixels()
        .zip(served.pixels())
        .filter(|(one, other)| one.0.iter().zip(other.0).any(|(a, b)| a.abs_diff(b) > 48))
        .count();
    assert!(
        different < 20,
        "public/og.jpg is not resources/og/marhab.svg drawn ({different} pixels differ): run `DRAW_SITE_PICTURE=1 cargo test site_picture`"
    );
}

fn with_its_own_domain() -> Application {
    app::testing::configure()
        .with_env("INVITATION_DOMAINS", "layla-adam.test=layla-adam")
        .create()
}

fn sending_the_platform_home_to_an_invitation() -> Application {
    app::testing::configure()
        .with_env("PLATFORM_HOME_INVITATION", "layla-adam")
        .create()
}

/// The policies as in `resources/legal/`, with every marker filled and approved, so the sitemap can list them
/// whether or not the owner has approved the real ones yet.
fn with_approved_policies() -> Application {
    let folder = std::path::PathBuf::from("storage/app/testing/legal/search-approved");
    fs::create_dir_all(&folder).unwrap();
    for name in app::support::legal::POLICIES {
        let json = fs::read_to_string(format!("resources/legal/{name}.json")).unwrap();
        let mut policy: Value = serde_json::from_str(&json).unwrap();
        fill(&mut policy);
        policy["approved"] = Value::Bool(true);
        fs::write(folder.join(format!("{name}.json")), policy.to_string()).unwrap();
    }

    app::testing::configure()
        .with_env("LEGAL_PATH", folder.to_str().unwrap())
        .create()
}

fn fill(value: &mut Value) {
    match value {
        Value::String(text) => {
            let mut filled = String::new();
            let mut rest = text.as_str();
            while let Some(start) = rest.find('[') {
                filled.push_str(&rest[..start]);
                rest = rest[start..].find(']').map_or("", |end| &rest[start + end + 1..]);
                filled.push_str("filled in");
            }
            filled.push_str(rest);
            *text = filled;
        }
        Value::Array(values) => values.iter_mut().for_each(fill),
        Value::Object(fields) => fields.values_mut().for_each(fill),
        _ => {}
    }
}

/// Every JSON-LD document in a page as served, each parsed, as a crawler reads them.
fn structured_data(html: &str) -> Vec<Value> {
    html.split(r#"type="application/ld+json""#)
        .skip(1)
        .map(|rest| {
            let json = &rest[rest.find('>').unwrap() + 1..rest.find("</script>").unwrap()];
            serde_json::from_str(json).unwrap_or_else(|error| panic!("{json} is JSON: {error}"))
        })
        .collect()
}

fn of_type<'a>(data: &'a [Value], kind: &str) -> Vec<&'a Value> {
    data.iter().filter(|document| document["@type"] == kind).collect()
}

fn meta<'a>(html: &'a str, property: &str) -> Option<&'a str> {
    let at =
        html.find(&format!(r#"property="{property}" content=""#))? + property.len() + r#"property="" content=""#.len();

    Some(&html[at..at + html[at..].find('"')?])
}

#[laravel::test]
async fn the_landing_page_says_who_runs_the_site_and_what_it_is(app: Application) {
    for (path, name, url) in [
        ("/", "مرحب", "http://localhost:8000/"),
        ("/en", "Marhab", "http://localhost:8000/en"),
    ] {
        let html = app.get(path).await.assert_ok().text();
        let data = structured_data(&html);
        let organization = of_type(&data, "Organization");
        assert_eq!(organization.len(), 1, "{path}: {data:?}");
        assert_eq!(organization[0]["@context"], "https://schema.org");
        assert_eq!(organization[0]["name"], name);
        assert_eq!(organization[0]["url"], url);
        assert_eq!(organization[0]["logo"], "http://localhost:8000/apple-touch-icon.png");
        // The same identity in both languages.
        assert_eq!(organization[0]["@id"], "http://localhost:8000/#organization");
        let website = of_type(&data, "WebSite");
        assert_eq!(website.len(), 1, "{path}: {data:?}");
        assert_eq!(website[0]["url"], url);
        assert_eq!(website[0]["@id"], "http://localhost:8000/#website");
        assert_eq!(website[0]["publisher"]["@id"], "http://localhost:8000/#organization");
        assert_eq!(data.len(), 2, "{path} has only these: {data:?}");
    }
}

#[laravel::test]
async fn pricing_describes_each_package_on_sale_as_a_product_in_dollars(app: Application) -> laravel::Result<()> {
    let mut premium = Package::find_by_slug("premium").await?.unwrap();
    update!(premium { available: false }).await?;
    let sold = Package::on_sale().await?;
    assert_eq!(sold.len(), 2);

    for (path, lang) in [("/pricing", "ar"), ("/en/pricing", "en")] {
        let data = structured_data(&app.get(path).await.assert_ok().text());
        let products = of_type(&data, "Product");
        assert_eq!(products.len(), sold.len(), "{path}: {data:?}");
        for (product, package) in products.iter().zip(&sold) {
            let name = if lang == "ar" {
                &package.name_ar
            } else {
                &package.name_en
            };
            assert_eq!(product["name"], name.as_str());
            assert_eq!(product["sku"], package.slug.as_str());
            assert!(
                product["image"]
                    .as_str()
                    .is_some_and(|image| image.starts_with("http://localhost:8000/og.jpg?v=")),
                "{product}"
            );
            assert!(product["description"].as_str().is_some_and(|text| !text.is_empty()));
            let offer = &product["offers"];
            assert_eq!(offer["@type"], "Offer");
            assert_eq!(offer["price"], money::usd_decimal(package.price).as_str());
            assert_eq!(offer["priceCurrency"], "USD");
            assert_eq!(offer["availability"], "https://schema.org/InStock");
            assert_eq!(offer["url"], format!("http://localhost:8000{path}"));
        }
    }
    assert_eq!(money::usd_decimal(500), "5.00");
    assert_eq!(money::usd_decimal(19_950), "199.50");
    assert_eq!(money::usd_decimal(5), "0.05");

    Ok(())
}

/// The help page's structured data is its FAQ, word for word, from the one source both are written from.
#[laravel::test]
async fn help_describes_its_faq_as_it_shows_it(app: Application) {
    for path in ["/help", "/en/help"] {
        let response = app.get(path).await;
        let data = structured_data(&response.text());
        let faq = of_type(&data, "FAQPage");
        assert_eq!(faq.len(), 1, "{path}: {data:?}");
        let page = response.assert_inertia();
        let shown = page.prop("questions").and_then(Value::as_array).unwrap();
        let described = faq[0]["mainEntity"].as_array().unwrap();
        assert_eq!(described.len(), shown.len());
        for (described, shown) in described.iter().zip(shown) {
            assert_eq!(described["@type"], "Question");
            assert_eq!(described["name"], shown["question"]);
            assert_eq!(described["acceptedAnswer"]["@type"], "Answer");
            let text = described["acceptedAnswer"]["text"].as_str().unwrap();
            for paragraph in shown["answer"].as_array().unwrap() {
                assert!(text.contains(paragraph.as_str().unwrap()), "{text} says {paragraph}");
            }
        }
    }
}

#[laravel::test]
async fn every_marketing_page_has_its_link_preview(app: Application) {
    for (path, locale, alternate, site_name) in [
        ("/", "ar_SA", "en_GB", "مرحب"),
        ("/en", "en_GB", "ar_SA", "Marhab"),
        ("/templates", "ar_SA", "en_GB", "مرحب"),
        ("/en/pricing", "en_GB", "ar_SA", "Marhab"),
        ("/help", "ar_SA", "en_GB", "مرحب"),
        ("/en/privacy", "en_GB", "ar_SA", "Marhab"),
    ] {
        let html = app.get(path).await.assert_ok().text();
        let url = format!("http://localhost:8000{path}");
        assert_eq!(meta(&html, "og:url"), Some(url.as_str()), "{path}");
        assert_eq!(meta(&html, "og:type"), Some("website"), "{path}");
        assert_eq!(meta(&html, "og:locale"), Some(locale), "{path}");
        assert_eq!(meta(&html, "og:locale:alternate"), Some(alternate), "{path}");
        assert_eq!(meta(&html, "og:site_name"), Some(site_name), "{path}");
        let picture = meta(&html, "og:image").unwrap();
        assert!(
            picture.starts_with("http://localhost:8000/og.jpg?v="),
            "{path}: {picture}"
        );
        assert!(
            meta(&html, "og:title").is_some() && meta(&html, "og:description").is_some(),
            "{path}"
        );
        assert!(
            html.contains(r#"name="twitter:card" content="summary_large_image""#),
            "{path}"
        );
    }

    // A demo keeps its theme's card as its picture.
    let html = app.get("/en/templates/gold").await.assert_ok().text();
    assert!(
        meta(&html, "og:image")
            .unwrap()
            .starts_with("http://localhost:8000/templates/gold/card.jpg?v=")
    );
    assert_eq!(meta(&html, "og:url"), Some("http://localhost:8000/en/templates/gold"));
}

#[laravel::test]
async fn the_site_picture_is_served(app: Application) {
    let response = app.get("/og.jpg").await;
    response.assert_ok();
    assert_eq!(response.bytes().as_ref(), fs::read("public/og.jpg").unwrap().as_slice());
}

/// The sitemap, read as a crawler would: every indexable page in each language at its absolute address, with its
/// alternates, the demos included and the draft policies left out.
#[laravel::test]
async fn the_sitemap_lists_every_indexable_page_in_both_languages(app: Application) {
    let response = app.get("/sitemap.xml").await;
    response
        .assert_ok()
        .assert_header("content-type", "application/xml; charset=utf-8")
        .assert_header_missing("set-cookie");
    let entries = sitemap(&response.text());

    let mut pages = vec!["/", "/templates", "/pricing", "/help"]
        .into_iter()
        .map(String::from)
        .collect::<Vec<_>>();
    pages.extend(
        themes::library()
            .iter()
            .map(|theme| format!("/templates/{}", theme.slug)),
    );
    let mut expected = Vec::new();
    for page in &pages {
        let english = if page == "/" {
            "/en".to_string()
        } else {
            format!("/en{page}")
        };
        for loc in [page.clone(), english.clone()] {
            expected.push((
                format!("http://localhost:8000{loc}"),
                vec![
                    ("ar".to_string(), format!("http://localhost:8000{page}")),
                    ("en".to_string(), format!("http://localhost:8000{english}")),
                    ("x-default".to_string(), format!("http://localhost:8000{page}")),
                ],
            ));
        }
    }
    assert_eq!(entries, expected);
    // While they are drafts, the policies are left out.
    for policy in ["/terms", "/privacy", "/refunds"] {
        assert!(
            !entries.iter().any(|(loc, _)| loc.ends_with(policy)),
            "{policy} is left out"
        );
    }
}

/// Each `<url>`'s address and its alternates, checked to be well-formed XML in the sitemap's namespaces.
fn sitemap(xml: &str) -> Vec<(String, Vec<(String, String)>)> {
    let document = roxmltree::Document::parse(xml).unwrap_or_else(|error| panic!("the sitemap is XML: {error}"));
    let root = document.root_element();
    assert_eq!(root.tag_name().name(), "urlset");
    assert_eq!(
        root.tag_name().namespace(),
        Some("http://www.sitemaps.org/schemas/sitemap/0.9")
    );

    root.children()
        .filter(|node| node.is_element())
        .map(|url| {
            let loc = url
                .children()
                .find(|node| node.has_tag_name("loc"))
                .and_then(|node| node.text())
                .unwrap()
                .to_string();
            let alternates = url
                .children()
                .filter(|node| node.tag_name().name() == "link")
                .map(|link| {
                    assert_eq!(link.tag_name().namespace(), Some("http://www.w3.org/1999/xhtml"));
                    assert_eq!(link.attribute("rel"), Some("alternate"));
                    (
                        link.attribute("hreflang").unwrap().to_string(),
                        link.attribute("href").unwrap().to_string(),
                    )
                })
                .collect();
            (loc, alternates)
        })
        .collect()
}

#[laravel::test(app = with_approved_policies)]
async fn an_approved_policy_is_in_the_sitemap(app: Application) {
    let entries = sitemap(&app.get("/sitemap.xml").await.text());
    for policy in ["/terms", "/privacy", "/refunds"] {
        for loc in [policy.to_string(), format!("/en{policy}")] {
            assert!(
                entries
                    .iter()
                    .any(|(listed, _)| *listed == format!("http://localhost:8000{loc}")),
                "{loc} is listed"
            );
        }
    }
}

/// While Arabic `/` redirects to an invitation, the landing page is listed at `/en` alone, its own `x-default`.
#[laravel::test(app = sending_the_platform_home_to_an_invitation)]
async fn with_the_home_sent_to_an_invitation_the_sitemap_lists_english_alone(app: Application) {
    let entries = sitemap(&app.get("/sitemap.xml").await.text());
    assert!(!entries.iter().any(|(loc, _)| loc == "http://localhost:8000/"));
    let landing = entries
        .iter()
        .find(|(loc, _)| loc == "http://localhost:8000/en")
        .expect("the landing page is listed in English");
    assert_eq!(
        landing.1,
        vec![
            ("en".to_string(), "http://localhost:8000/en".to_string()),
            ("x-default".to_string(), "http://localhost:8000/en".to_string()),
        ]
    );
    assert!(entries.iter().any(|(loc, _)| loc == "http://localhost:8000/pricing"));
}

/// The sign-in pages stay open to crawlers: they are `noindex`, which a crawler kept out would never read.
#[laravel::test]
async fn robots_keep_crawlers_out_of_the_dashboard_and_start(app: Application) {
    let response = app.get("/robots.txt").await;
    response
        .assert_ok()
        .assert_header("content-type", "text/plain; charset=utf-8")
        .assert_header_missing("set-cookie");
    let rules = response.text();
    assert!(rules.starts_with("User-agent: *\n"), "{rules}");
    for path in ["/start", "/dashboard", "/account", "/admin"] {
        assert!(rules.contains(&format!("\nDisallow: {path}\n")), "{path}: {rules}");
    }
    assert_eq!(rules.matches("Disallow:").count(), 4, "{rules}");
    for path in [
        "/login",
        "/register",
        "/forgot-password",
        "/reset-password",
        "/verify-email",
    ] {
        assert!(!rules.contains(path), "{path}: {rules}");
    }
    for path in ["/login", "/forgot-password"] {
        app.get(path).await.assert_ok().assert_see("noindex");
    }
    assert!(rules.contains("\nAllow: /\n"));
    assert!(
        rules.ends_with("\nSitemap: http://localhost:8000/sitemap.xml\n"),
        "{rules}"
    );
}

/// `www.` the platform sends both files to the platform's own, as it does every page.
#[laravel::test]
async fn the_files_at_www_move_to_the_platform(app: Application) {
    for path in ["/robots.txt", "/sitemap.xml"] {
        app.get(format!("http://www.localhost:8000{path}"))
            .await
            .assert_status(301)
            .assert_redirect_to(format!("http://localhost:8000{path}"))
            .assert_header_missing("set-cookie");
    }
}

/// An invitation's hosts answer neither file, so nothing about the platform is said at a couple's address.
#[laravel::test(app = with_its_own_domain)]
async fn the_files_are_only_at_the_platforms_host(app: Application) -> laravel::Result<()> {
    Invitation::factory()
        .state(|invitation, _| invitation.slug("layla-adam"))
        .create()
        .await?;
    let other = Invitation::factory().create().await?;

    for host in ["http://layla-adam.test".to_string(), at(&other, "")] {
        for path in ["/robots.txt", "/sitemap.xml", "/pricing", "/en/templates"] {
            app.get(format!("{host}{path}")).await.assert_not_found();
        }
    }

    Ok(())
}

const RESERVED_FOR_THE_SITE: [&str; 11] = [
    "pricing",
    "support",
    "demo",
    "templates",
    "terms",
    "privacy",
    "refunds",
    "start",
    "pay",
    "checkout",
    "en",
];

#[laravel::test]
async fn a_new_invitation_cant_take_the_sites_words(app: Application) -> laravel::Result<()> {
    for slug in RESERVED_FOR_THE_SITE {
        // One account each, as creating is limited per account.
        let customer = User::factory().create().await?;
        app.post("/dashboard/invitations")
            .acting_as(&customer)
            .from("/dashboard/invitations/create")
            .form([("slug", slug)])
            .follow_redirects()
            .await
            .assert_inertia()
            .equals("errors.slug", "unavailable");
        assert!(Invitation::find_by_slug(slug).await?.is_none(), "{slug}");
    }

    for slug in RESERVED_FOR_THE_SITE {
        let invitation = Invitation::factory().create().await?;
        let owner = User::find(invitation.user_id).await?.unwrap();
        app.patch(dashboard(&invitation, "/slug"))
            .acting_as(&owner)
            .from(&dashboard(&invitation, "/settings"))
            .form([("slug", slug)])
            .follow_redirects()
            .await
            .assert_inertia()
            .equals("errors.slug", "unavailable");
    }
    let customer = User::factory().create().await?;
    app.command(&format!("invitation:create pricing --owner={}", customer.email))
        .await
        .assert_error_output_contains("isn't one the platform keeps");

    Ok(())
}

/// Keeping a word only refuses new addresses: an invitation already at one, as production was checked for before
/// the words were kept, still answers there, and its couple still reach and keep it.
#[laravel::test]
async fn an_invitation_already_at_a_kept_word_keeps_its_address(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("templates"))
        .create()
        .await?;
    let owner = User::find(invitation.user_id).await?.unwrap();

    app.get(at(&invitation, "/"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Invitation");
    app.get(dashboard(&invitation, "/settings"))
        .acting_as(&owner)
        .await
        .assert_ok();
    app.patch(dashboard(&invitation, "/slug"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/settings"))
        .form([("slug", "templates")])
        .await
        .assert_redirect_to(dashboard(&invitation, "/settings"));
    assert_eq!(Invitation::find_by_slug("templates").await?.unwrap().id, invitation.id);

    Ok(())
}
