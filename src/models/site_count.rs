use laravel::db;
use laravel::model::model;
use url::{Host, Url};

use crate::http::Lang;
use crate::support::hosts::Hosts;

/// One day's total of one event, for one page, language and source. Nothing in it is about a person: no address,
/// user agent, full referrer or identifier, and no cookie is set to count.
#[model]
pub struct SiteCount {
    pub id: u64,
    /// The UTC day, as `2027-01-31`.
    pub day: String,
    pub event: String,
    /// A marketing page's Arabic address, such as `/pricing`; empty for a publication.
    pub page: String,
    /// `ar` or `en`; empty for a publication.
    pub lang: String,
    /// Where visitors came from: `utm:` and the `utm_source`, or the referring site's host, normalised; empty for
    /// none.
    pub source: String,
    pub count: u64,
}

/// What is counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteEvent {
    /// A marketing page served, by a full load or an Inertia visit.
    View,
    /// A call to action followed, through `/start`.
    Start,
    /// An invitation published for the first time.
    Publish,
}

impl SiteEvent {
    pub fn name(self) -> &'static str {
        match self {
            Self::View => "view",
            Self::Start => "start",
            Self::Publish => "publish",
        }
    }
}

impl SiteCount {
    /// How many `utm_source` values, and apart from them how many referring sites, a day keeps apart; past them, new
    /// ones count as `utm:other` or `other`, so made-up campaign names can't crowd out the sites that send visitors.
    pub const SOURCES_PER_DAY: i64 = 50;
    pub const OTHER: &str = "other";
    /// What a `utm_source` is stored after; neither a normalised value nor a host can hold a `:`.
    pub const UTM: &str = "utm:";
    /// Any invitation's host, at a subdomain or a domain of its own, so no couple's address is kept.
    pub const INVITATION: &str = "invitation";
    const SOURCE_LENGTH: usize = 64;

    /// Adds one to today's total, in one statement. A count is a guide, never the page's concern: one that fails is
    /// logged and dropped.
    pub async fn record(event: SiteEvent, page: &str, lang: Option<Lang>, source: &str) {
        if let Err(error) = Self::add_one(event, page, lang, source).await {
            tracing::error!("A `{}` count for `{page}` failed: {error}", event.name());
        }
    }

    async fn add_one(event: SiteEvent, page: &str, lang: Option<Lang>, source: &str) -> laravel::Result<()> {
        let day = laravel::now().timestamp().strftime("%Y-%m-%d").to_string();
        let (event, lang) = (event.name(), lang.map_or("", Lang::code));
        let most = Self::SOURCES_PER_DAY;
        let utm = i64::from(source.starts_with(Self::UTM));
        let other = if utm == 1 {
            format!("{}{}", Self::UTM, Self::OTHER)
        } else {
            Self::OTHER.to_string()
        };

        // A source seen today keeps its row; a new one once the day has its fill of its kind is `other`.
        db::query!(
            "INSERT INTO site_counts (day, event, page, lang, source, count)
             SELECT {day}, {event}, {page}, {lang},
                 CASE
                     WHEN {source} = '' THEN ''
                     WHEN EXISTS (SELECT 1 FROM site_counts WHERE day = {day} AND source = {source}) THEN {source}
                     WHEN (SELECT COUNT(DISTINCT source) FROM site_counts
                           WHERE day = {day} AND source <> '' AND (substr(source, 1, 4) = 'utm:') = {utm}) >= {most}
                         THEN {other}
                     ELSE {source}
                 END,
                 1
             WHERE TRUE
             ON CONFLICT (day, event, page, lang, source) DO UPDATE SET count = count + 1"
        )
        .statement()
        .await?;

        Ok(())
    }

    /// Where a visitor came from: `utm:` and `utm_source` if the address has one, otherwise the referring site's
    /// host. The platform itself is blank, and any invitation's host is `invitation`. Never the full referrer, an IP
    /// address, or a `utm_source` that could name someone (an email address, an IP address, a phone number).
    pub fn source_of(utm_source: Option<&str>, referrer: Option<&str>, hosts: &Hosts) -> String {
        if let Some(utm) = utm_source.filter(|utm| !could_name_someone(utm)).map(normalised)
            && !utm.is_empty()
        {
            return format!("{}{utm}", Self::UTM);
        }
        let Some(host) = referrer
            .and_then(|referrer| Url::parse(referrer).ok())
            .and_then(|url| match url.host() {
                Some(Host::Domain(domain)) => Some(normalised(domain)),
                _ => None,
            })
        else {
            return String::new();
        };

        if host == hosts.platform {
            String::new()
        } else if hosts.slug_for(&host).is_some() {
            Self::INVITATION.to_string()
        } else {
            host
        }
    }
}

/// Whether a `utm_source` looks like an email address, an IP address or a phone number, which a link's maker may put
/// there to tell who followed it; such a value isn't kept.
fn could_name_someone(utm_source: &str) -> bool {
    let digits = utm_source.chars().filter(char::is_ascii_digit).count();
    let dotted_quad = utm_source.trim().split('.').count() == 4
        && utm_source
            .trim()
            .split('.')
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()));

    utm_source.contains('@') || utm_source.contains(':') || dotted_quad || digits >= 7
}

/// Lower case, without `www.`, only letters, digits, `.`, `-` and `_`, and at most 64 characters.
fn normalised(source: &str) -> String {
    let source = source.trim().to_ascii_lowercase();
    let source = source.strip_prefix("www.").unwrap_or(&source);

    source
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_'))
        .take(SiteCount::SOURCE_LENGTH)
        .collect()
}

/// Whether a request's user agent is a robot's, including the fetchers that draw a link's preview in a chat, so they
/// don't count as visits. A request with no user agent is taken for one.
pub fn is_robot(user_agent: Option<&str>) -> bool {
    let agent = user_agent.unwrap_or_default().trim().to_ascii_lowercase();

    agent.is_empty()
        || [
            "bot",
            "crawl",
            "spider",
            "slurp",
            "preview",
            "facebookexternalhit",
            "whatsapp",
        ]
        .iter()
        .any(|robot| agent.contains(robot))
}
