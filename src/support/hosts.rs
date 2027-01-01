use laravel::config::Config;

use crate::config::services::Invitations;
use crate::models::Invitation;

/// Where the platform and each invitation are served: the platform at `APP_URL`'s host, each invitation at a
/// subdomain of it named by its slug, and a few invitations at domains of their own as well.
#[derive(Clone, Debug)]
pub struct Hosts {
    /// `APP_URL` up to its host, such as `https://`.
    scheme: String,
    /// `APP_URL`'s port, such as `:8000`, if it names one.
    port: String,
    pub platform: String,
    /// Domains of their own, each with the slug of the invitation it serves.
    pub own_domains: Vec<(String, String)>,
    /// The slug of the invitation the platform's home page redirects to, if it redirects.
    pub home_invitation: Option<String>,
}

impl Hosts {
    pub fn of(config: &Config) -> Self {
        let app_url = config.app.url.as_str();
        let (scheme, rest) = app_url.split_once("://").unwrap_or(("http", app_url));
        let authority = rest.split('/').next().unwrap_or_default();
        let platform = without_port(authority);
        let port = authority
            .find(':')
            .map(|at| authority[at..].to_string())
            .unwrap_or_default();

        let invitations = config.section::<Invitations>();
        let own_domains = invitations
            .domains
            .iter()
            .filter_map(|entry| {
                let (host, slug) = entry.split_once('=')?;

                Some((host.trim().to_ascii_lowercase(), slug.trim().to_ascii_lowercase()))
            })
            .collect();

        Self {
            scheme: format!("{scheme}://"),
            port,
            platform,
            own_domains,
            home_invitation: invitations
                .platform_home
                .as_deref()
                .map(|slug| slug.trim().to_ascii_lowercase())
                .filter(|slug| !slug.is_empty()),
        }
    }

    pub fn current() -> Self {
        Self::of(&laravel::config())
    }

    /// The platform's own address, such as `https://example.com`.
    pub fn platform_url(&self) -> String {
        format!("{}{}{}", self.scheme, self.platform, self.port)
    }

    /// Where guests open an invitation: a domain of its own if it has one, otherwise its subdomain.
    pub fn invitation_url(&self, invitation: &Invitation) -> String {
        self.url_of(&invitation.slug)
    }

    /// Where guests open the invitation with this slug.
    pub fn url_of(&self, slug: &str) -> String {
        match self.own_domain_of(slug) {
            Some(domain) => format!("{}{domain}", self.scheme),
            None => format!("{}{slug}.{}{}", self.scheme, self.platform, self.port),
        }
    }

    /// Whether this host is the one guests are given for the invitation with this slug, rather than another that
    /// also serves it, such as the subdomain of an invitation with a domain of its own.
    pub fn is_address_of(&self, host: &str, slug: &str) -> bool {
        let host = without_port(host);

        match self.own_domain_of(slug) {
            Some(domain) => host == *domain,
            None => host == format!("{slug}.{}", self.platform),
        }
    }

    fn own_domain_of(&self, slug: &str) -> Option<&String> {
        self.own_domains
            .iter()
            .find(|(_, own)| own == slug)
            .map(|(domain, _)| domain)
    }

    /// The slug of the invitation a host serves, if it serves one.
    pub fn slug_for(&self, host: &str) -> Option<String> {
        let host = without_port(host);

        if let Some((_, slug)) = self.own_domains.iter().find(|(domain, _)| *domain == host) {
            return Some(slug.clone());
        }

        host.strip_suffix(&format!(".{}", self.platform))
            .filter(|slug| !slug.is_empty() && !slug.contains('.'))
            .map(str::to_string)
    }
}

impl Hosts {
    /// Whether a new invitation may take this slug, before checking it isn't taken: a well-formed subdomain the
    /// platform doesn't keep for itself, and not one the configuration already gives an invitation.
    pub fn is_available_subdomain(&self, slug: &str) -> bool {
        is_subdomain(slug) && !self.is_kept(slug)
    }

    /// Whether the configuration serves this invitation outside its subdomain, at a domain of its own or as the
    /// platform's home page. Its guests depend on it, so only the operator may delete it.
    pub fn is_kept(&self, slug: &str) -> bool {
        self.own_domains.iter().any(|(_, own)| own == slug) || self.home_invitation.as_deref() == Some(slug)
    }

    /// Every slug the configuration keeps, once each.
    pub fn kept_slugs(&self) -> Vec<String> {
        let mut slugs: Vec<String> = self
            .own_domains
            .iter()
            .map(|(_, slug)| slug.clone())
            .chain(self.home_invitation.clone())
            .collect();
        slugs.sort();
        slugs.dedup();
        slugs
    }
}

/// The made-up invitation address the landing page shows as an example, kept so no couple's invitation answers there.
pub const EXAMPLE_SLUG: &str = "sara-yousif";

/// Subdomains the platform keeps for itself. `create` is one because the create page's path would hide the
/// dashboard of an invitation with that slug; the marketing site's words are kept so no invitation's address passes
/// for one of its pages. Only a new address is refused: an invitation already at one still answers there.
const RESERVED: [&str; 23] = [
    "www",
    "app",
    "admin",
    "api",
    "mail",
    "static",
    "assets",
    "dashboard",
    "login",
    "help",
    "create",
    EXAMPLE_SLUG,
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

/// 3 to 63 lowercase letters, digits and hyphens, not starting or ending with a hyphen, and not reserved.
pub fn is_subdomain(slug: &str) -> bool {
    !RESERVED.contains(&slug)
        && (3..=63).contains(&slug.len())
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && !slug.starts_with('-')
        && !slug.ends_with('-')
}

impl Hosts {
    /// Whether two hosts are the same site as a browser counts it: the platform and every invitation subdomain are
    /// one site, and each domain of an invitation's own is a site by itself.
    pub fn same_site(&self, one: &str, other: &str) -> bool {
        self.site_of(one) == self.site_of(other)
    }

    fn site_of(&self, host: &str) -> String {
        let host = without_port(host);

        if host == self.platform || host.ends_with(&format!(".{}", self.platform)) {
            self.platform.clone()
        } else {
            host
        }
    }
}

fn without_port(host: &str) -> String {
    host.split(':').next().unwrap_or(host).to_ascii_lowercase()
}
