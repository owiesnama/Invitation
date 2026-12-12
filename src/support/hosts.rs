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

        let own_domains = config
            .section::<Invitations>()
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
        match self.own_domains.iter().find(|(_, slug)| *slug == invitation.slug) {
            Some((domain, _)) => format!("{}{domain}", self.scheme),
            None => format!("{}{}.{}{}", self.scheme, invitation.slug, self.platform, self.port),
        }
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
