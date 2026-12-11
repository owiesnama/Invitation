use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Invitations {
    /// Hosts that each serve one invitation outside the platform's subdomains, as `host=slug`, comma-separated.
    #[env("INVITATION_DOMAINS", separator = ",")]
    pub domains: Vec<String>,
}
