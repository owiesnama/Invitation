use app::models::{Invitation, InvitationStatus, SiteCount, SiteEvent, User, is_robot};
use app::support::hosts::Hosts;
use app::testing::{Logged, at, dashboard};
use laravel::db;
use laravel::http::Method;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

/// A browser's user agent: requests without one are taken for robots and not counted.
const BROWSER: &str =
    "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148 Safari/604.1";

fn with_its_own_domain() -> Application {
    app::testing::configure()
        .with_env("INVITATION_DOMAINS", "layla-adam.test=layla-adam")
        .create()
}

/// Today's counts as `(event, page, lang, source, count)`, in a fixed order.
async fn counted() -> laravel::Result<Vec<(String, String, String, String, u64)>> {
    Ok(SiteCount::query()
        .order_by(SiteCount::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|count| (count.event, count.page, count.lang, count.source, count.count))
        .collect())
}

fn row(event: &str, page: &str, lang: &str, source: &str, count: u64) -> (String, String, String, String, u64) {
    (event.into(), page.into(), lang.into(), source.into(), count)
}

fn asset_version(html: &str) -> String {
    let start = html.find(r#""version":""#).expect("the page names its asset version") + r#""version":""#.len();
    html[start..][..html[start..].find('"').expect("the version closes")].to_string()
}

#[laravel::test]
async fn a_page_served_is_counted_once_a_day_by_page_and_language(app: Application) -> laravel::Result<()> {
    for path in [
        "/pricing",
        "/pricing",
        "/en/pricing",
        "/en",
        "/",
        "/templates/gold",
        "/en/templates/emerald",
        "/en/privacy",
    ] {
        app.get(path).header("user-agent", BROWSER).await.assert_ok();
    }

    let today = laravel::now().timestamp().strftime("%Y-%m-%d").to_string();
    assert!(SiteCount::query().get().await?.iter().all(|count| count.day == today));
    assert_eq!(
        counted().await?,
        vec![
            row("view", "/pricing", "ar", "", 2),
            row("view", "/pricing", "en", "", 1),
            row("view", "/", "en", "", 1),
            row("view", "/", "ar", "", 1),
            row("view", "/templates/gold", "ar", "", 1),
            row("view", "/templates/emerald", "en", "", 1),
            row("view", "/privacy", "en", "", 1),
        ]
    );

    // Another day has rows of its own.
    app.travel(1.day());
    app.get("/pricing").header("user-agent", BROWSER).await.assert_ok();
    let days: Vec<String> = SiteCount::query()
        .get()
        .await?
        .into_iter()
        .map(|count| count.day)
        .collect();
    assert_eq!(days.iter().filter(|day| **day != today).count(), 1);

    Ok(())
}

/// An Inertia visit is a page seen; a partial reload and a prefetch aren't, nor a redirect, an error, or the demo's
/// answer to a visit, which a full load follows.
#[laravel::test]
async fn only_a_page_seen_is_counted(app: Application) -> laravel::Result<()> {
    let version = asset_version(&app.get("/en").await.text());

    app.get("/en/pricing")
        .header("user-agent", BROWSER)
        .header("x-inertia", "true")
        .header("x-inertia-version", version.as_str())
        .await
        .assert_ok();
    app.get("/en/pricing?currency=QAR")
        .header("user-agent", BROWSER)
        .header("x-inertia", "true")
        .header("x-inertia-version", version.as_str())
        .header("x-inertia-partial-component", "Marketing/Pricing")
        .header("x-inertia-partial-data", "packages")
        .await
        .assert_ok();
    for (name, value) in [("purpose", "prefetch"), ("sec-purpose", "prefetch;prerender")] {
        app.get("/en/pricing")
            .header("user-agent", BROWSER)
            .header(name, value)
            .await
            .assert_ok();
    }
    app.get("/templates/gold")
        .header("user-agent", BROWSER)
        .header("x-inertia", "true")
        .header("x-inertia-version", version.as_str())
        .await
        .assert_status(409);
    // The demo in the landing page's phone comes with that page's own view.
    app.get("/templates/gold?frame=1")
        .header("user-agent", BROWSER)
        .await
        .assert_ok();
    app.get("/en/").header("user-agent", BROWSER).await.assert_status(301);
    app.get("/templates/nothing")
        .header("user-agent", BROWSER)
        .await
        .assert_not_found();
    app.get("/en/nothing")
        .header("user-agent", BROWSER)
        .await
        .assert_not_found();
    app.get("/login").header("user-agent", BROWSER).await.assert_ok();
    app.request(Method::HEAD, "/en/help")
        .header("user-agent", BROWSER)
        .await
        .assert_ok();

    assert_eq!(counted().await?, vec![row("view", "/pricing", "en", "", 1)]);

    Ok(())
}

#[laravel::test]
async fn robots_and_link_previews_are_not_counted(app: Application) -> laravel::Result<()> {
    for agent in [
        "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)",
        "facebookexternalhit/1.1 (+http://www.facebook.com/externalhit_uatext.php)",
        "WhatsApp/2.23.20.0 A",
        "Mozilla/5.0 (compatible; bingbot/2.0)",
        "TelegramBot (like TwitterBot)",
        "Slackbot-LinkExpanding 1.0",
        "Mozilla/5.0 (compatible; Discordbot/2.0)",
        "Applebot Preview",
        "  ",
    ] {
        app.get("/").header("user-agent", agent).await.assert_ok();
        app.get("/start?from=landing")
            .header("user-agent", agent)
            .await
            .assert_redirect();
        assert!(is_robot(Some(agent)), "{agent}");
    }
    app.get("/").await.assert_ok();
    assert!(is_robot(None));
    assert!(!is_robot(Some(BROWSER)));

    assert_eq!(counted().await?, vec![]);

    Ok(())
}

#[laravel::test(app = with_its_own_domain)]
async fn the_source_is_utm_source_or_the_referring_sites_host(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let visit = |path: &str| app.get(path).header("user-agent", BROWSER);

    visit("/?utm_source=Newsletter")
        .from("https://www.google.com/search?q=private")
        .await
        .assert_ok();
    visit("/")
        .from("https://WWW.Google.COM/search?q=marhab")
        .await
        .assert_ok();
    visit("/").from("http://localhost:8000/en").await.assert_ok();
    visit("/").from("http://www.localhost:8000/").await.assert_ok();
    visit("/").from(&at(&invitation, "/")).await.assert_ok();
    visit("/").from("http://layla-adam.test/").await.assert_ok();
    visit(&format!("/?utm_source={}", "a".repeat(80))).await.assert_ok();
    visit("/?utm_source=%3Cscript%3Ex.com%20%2F%20y").await.assert_ok();
    visit("/").from("not an address").await.assert_ok();

    let sources: Vec<(String, u64)> = counted()
        .await?
        .into_iter()
        .map(|(_, _, _, source, count)| (source, count))
        .collect();
    assert_eq!(
        sources,
        vec![
            ("utm:newsletter".to_string(), 1),
            ("google.com".to_string(), 1),
            (String::new(), 3),
            ("invitation".to_string(), 2),
            (format!("utm:{}", "a".repeat(64)), 1),
            ("utm:scriptx.comy".to_string(), 1),
        ]
    );

    let hosts = Hosts::current();
    assert_eq!(SiteCount::source_of(Some("  "), Some("https://t.co/x"), &hosts), "t.co");
    assert_eq!(SiteCount::source_of(None, None, &hosts), "");

    Ok(())
}

/// Nothing that could name someone is kept: a `utm_source` that looks like an email address, an IP address or a phone
/// number is left out, and a referrer at an IP address is blank.
#[laravel::test]
async fn a_source_never_names_someone(app: Application) -> laravel::Result<()> {
    let visit = |path: &str| app.get(path).header("user-agent", BROWSER);
    for utm in [
        "sara%40example.com",
        "sara.yousif@example",
        "%40",
        "192.168.1.20",
        "2001:db8::1",
        "%2B966%20555%20123%20456",
        "0555123456",
    ] {
        visit(&format!("/?utm_source={utm}")).await.assert_ok();
    }
    for referrer in [
        "http://203.0.113.7/page",
        "https://[2001:db8::1]/",
        "http://10.0.0.1:8080/",
    ] {
        visit("/").from(referrer).await.assert_ok();
    }
    // One that could name someone gives way to the referring site, as no `utm_source` would.
    visit("/?utm_source=me%40example.com")
        .from("https://t.co/x")
        .await
        .assert_ok();
    visit("/?utm_source=spring-2027").await.assert_ok();

    assert_eq!(
        counted().await?,
        vec![
            row("view", "/", "ar", "", 10),
            row("view", "/", "ar", "t.co", 1),
            row("view", "/", "ar", "utm:spring-2027", 1),
        ]
    );

    Ok(())
}

/// Past 50 `utm_source` values in a day, a new one counts as `utm:other`, and past 50 referring sites a new one as
/// `other`; those already seen keep their own, and one kind filling up leaves the other room.
#[laravel::test]
async fn a_day_keeps_at_most_fifty_sources_of_each_kind(app: Application) -> laravel::Result<()> {
    for source in 1..=SiteCount::SOURCES_PER_DAY {
        SiteCount::record(SiteEvent::View, "/", None, &format!("utm:campaign-{source}")).await;
    }
    let visit = |path: &str| app.get(path).header("user-agent", BROWSER);
    visit("/pricing?utm_source=one-more").await.assert_ok();
    visit("/pricing?utm_source=campaign-7").await.assert_ok();
    // Made-up campaigns filling their share leave the referring sites theirs.
    visit("/pricing").from("https://t.co/x").await.assert_ok();
    for source in 2..=SiteCount::SOURCES_PER_DAY {
        SiteCount::record(SiteEvent::View, "/", None, &format!("site-{source}.example")).await;
    }
    visit("/pricing").from("https://news.example/").await.assert_ok();
    visit("/pricing").from("https://t.co/y").await.assert_ok();
    visit("/pricing?utm_source=and-another").await.assert_ok();
    visit("/pricing").await.assert_ok();

    let pricing: Vec<(String, u64)> = counted()
        .await?
        .into_iter()
        .filter(|(_, page, ..)| page == "/pricing")
        .map(|(_, _, _, source, count)| (source, count))
        .collect();
    assert_eq!(
        pricing,
        vec![
            ("utm:other".to_string(), 2),
            ("utm:campaign-7".to_string(), 1),
            ("t.co".to_string(), 2),
            ("other".to_string(), 1),
            (String::new(), 1)
        ]
    );

    // A new day starts with room again.
    app.travel(1.day());
    visit("/pricing?utm_source=one-more").await.assert_ok();
    assert!(counted().await?.iter().any(|(.., source, _)| source == "utm:one-more"));

    Ok(())
}

#[laravel::test]
async fn a_call_to_action_is_counted_as_a_start_from_its_page(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    for path in [
        "/start?from=landing",
        "/start?from=pricing&lang=en",
        "/start?from=help",
        "/start?from=demo&theme=gold&lang=en",
        "/start?from=demo&theme=nothing",
        "/start?from=somewhere-else",
        "/start",
    ] {
        app.get(path).header("user-agent", BROWSER).await.assert_redirect();
    }
    app.get("/start?from=landing")
        .acting_as(&customer)
        .header("user-agent", BROWSER)
        .await
        .assert_redirect_to("/dashboard/invitations/create");

    assert_eq!(
        counted().await?,
        vec![
            row("start", "/", "ar", "", 2),
            row("start", "/pricing", "en", "", 1),
            row("start", "/help", "ar", "", 1),
            row("start", "/templates/gold", "en", "", 1),
            // A page or theme that isn't one is dropped.
            row("start", "", "ar", "", 3),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn only_a_first_publication_is_counted(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.status(InvitationStatus::Draft))
        .with_package("premium")
        .create()
        .await?;
    let owner = User::find(invitation.user_id).await?.unwrap();
    let publish = || {
        app.post(dashboard(&invitation, "/publication"))
            .acting_as(&owner)
            .from(&dashboard(&invitation, "/overview"))
    };

    publish().await.assert_redirect_to(dashboard(&invitation, "/overview"));
    assert_eq!(counted().await?, vec![row("publish", "", "", "", 1)]);

    app.delete(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/overview"))
        .await
        .assert_redirect_to(dashboard(&invitation, "/overview"));
    publish().await.assert_redirect_to(dashboard(&invitation, "/overview"));
    assert_eq!(counted().await?, vec![row("publish", "", "", "", 1)]);

    Ok(())
}

/// A draft archived and brought back is unpublished, as one taken offline is, and nothing tells them apart, so its
/// first publication isn't counted: a known gap, in the plan's notes, rather than a column kept for the count.
#[laravel::test]
async fn a_draft_archived_and_restored_is_not_counted_when_published(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.status(InvitationStatus::Draft))
        .with_package("premium")
        .create()
        .await?;
    let owner = User::find(invitation.user_id).await?.unwrap();
    let back = dashboard(&invitation, "/settings");

    app.post(dashboard(&invitation, "/archive"))
        .acting_as(&owner)
        .from(&back)
        .await
        .assert_redirect();
    app.delete(dashboard(&invitation, "/archive"))
        .acting_as(&owner)
        .from(&back)
        .await
        .assert_redirect();
    assert_eq!(
        Invitation::find(invitation.id).await?.unwrap().status,
        InvitationStatus::Unpublished
    );
    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/overview"))
        .await
        .assert_redirect_to(dashboard(&invitation, "/overview"));

    assert_eq!(
        Invitation::find(invitation.id).await?.unwrap().status,
        InvitationStatus::Published
    );
    assert_eq!(counted().await?, vec![]);

    Ok(())
}

/// Nothing is counted at an invitation's hosts: guests' pages are not the marketing site's.
#[laravel::test(app = with_its_own_domain)]
async fn guests_pages_are_never_counted(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    Invitation::factory()
        .state(|invitation, _| invitation.slug("layla-adam"))
        .create()
        .await?;
    for url in [at(&invitation, "/"), "http://layla-adam.test/".to_string()] {
        app.get(url).header("user-agent", BROWSER).await.assert_ok();
    }
    for url in [at(&invitation, "/start?from=landing"), at(&invitation, "/pricing")] {
        app.get(url).header("user-agent", BROWSER).await.assert_not_found();
    }

    assert_eq!(counted().await?, vec![]);

    Ok(())
}

/// A count that can't be written costs the visitor nothing: the page and the redirect still answer, and the error is
/// logged.
#[laravel::test]
async fn a_count_that_fails_fails_nothing(app: Application) -> laravel::Result<()> {
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());
    db::query!("DROP TABLE site_counts").statement().await?;

    app.get("/en/pricing").header("user-agent", BROWSER).await.assert_ok();
    app.get("/start?from=pricing&lang=en")
        .header("user-agent", BROWSER)
        .await
        .assert_redirect_to("/dashboard/invitations/create");
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.status(InvitationStatus::Draft))
        .with_package("premium")
        .create()
        .await?;
    let owner = User::find(invitation.user_id).await?.unwrap();
    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/overview"))
        .await
        .assert_redirect_to(dashboard(&invitation, "/overview"));
    assert_eq!(
        Invitation::find(invitation.id).await?.unwrap().status,
        InvitationStatus::Published
    );

    let errors = logged.errors();
    for event in ["view", "start", "publish"] {
        assert!(
            errors
                .iter()
                .any(|error| error.starts_with(&format!("A `{event}` count for"))),
            "{event}: {errors:?}"
        );
    }

    Ok(())
}

#[laravel::test]
async fn site_stats_prints_the_funnel_by_day(app: Application) -> laravel::Result<()> {
    let day = |ago: i64| {
        (laravel::now().timestamp() - (ago * 24).hours())
            .strftime("%Y-%m-%d")
            .to_string()
    };

    // With nothing counted, each day is there with nothing in it.
    app.command("site:stats --days=3")
        .await
        .assert_successful()
        .assert_output_contains(&day(0))
        .assert_output_contains(&day(1))
        .assert_output_contains(&day(2))
        .assert_output_contains("Total");

    let visit = |path: &str| app.get(path).header("user-agent", BROWSER);
    visit("/pricing?utm_source=newsletter").await.assert_ok();
    visit("/pricing?utm_source=newsletter").await.assert_ok();
    visit("/en").await.assert_ok();
    visit("/start?from=pricing").await.assert_redirect();
    let customer = User::factory().create().await?;
    Invitation::factory()
        .for_(Invitation::user, &customer)
        .with_package("basic")
        .create()
        .await?;
    User::factory().admin().create().await?;

    app.command("site:stats --days=2")
        .await
        .assert_successful()
        .assert_output_contains(&day(0))
        .assert_output_contains(&day(1))
        .assert_output_contains("With a package")
        .assert_output_contains("/pricing")
        .assert_output_contains("newsletter")
        .assert_output_contains("(direct or the platform)");
    let output = app.command("site:stats --days=1").await.output().to_string();
    let today = output
        .lines()
        .find(|line| line.contains(&day(0)))
        .expect("today has a row");
    let cells: Vec<&str> = today
        .split(|character: char| !character.is_ascii_alphanumeric() && character != '-')
        .filter(|cell| !cell.is_empty())
        .collect();
    // Views, starts, accounts (the administrator left out), verified, invitations, with a package, published.
    assert_eq!(
        cells,
        vec![day(0).as_str(), "3", "1", "1", "1", "1", "1", "0"],
        "{output}"
    );

    app.command("site:stats --days=0")
        .await
        .assert_error_output_contains("at least 1");

    Ok(())
}

/// The privacy policy says what is counted and what isn't kept, in both languages.
#[test]
fn the_privacy_policy_describes_the_counts() {
    let privacy = std::fs::read_to_string("resources/legal/privacy.json").unwrap();
    for said in [
        "عدّ الزيارات",
        "Visit counts",
        "ونشر دعوة لأول مرة",
        "an invitation being published for the first time",
        "ولا نحفظ معه عنوان IP ولا وصف المتصفح ولا أي معرّف",
        "No IP address, user agent or identifier is kept with it",
        "utm_source",
        "ما لم تشبه بريداً إلكترونياً أو عنوان IP أو رقم هاتف",
        "unless it looks like an email address, an IP address or a phone number",
        "مجاميع الزيارات اليومية",
        "The daily visit totals",
    ] {
        assert!(privacy.contains(said), "the privacy policy says {said}");
    }
}
