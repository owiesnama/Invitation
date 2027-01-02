use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Registration {
    /// Whether anyone may make an account at `/register`. Off until the platform launches.
    #[env("REGISTRATION_OPEN", default = false)]
    pub open: bool,
}

#[derive(Debug, Clone, Section)]
pub struct Invitations {
    /// Hosts that each serve one invitation outside the platform's subdomains, as `host=slug`, comma-separated.
    #[env("INVITATION_DOMAINS", separator = ",")]
    pub domains: Vec<String>,
    /// The email address of the account that owns the invitation the single-wedding site becomes, when it moves
    /// onto the platform. Needed only when that database has more than one account.
    #[env("LEGACY_INVITATION_OWNER")]
    pub legacy_owner: Option<String>,
    /// The slug of the invitation the platform's home page sends visitors to, while the platform has no home page of
    /// its own to show.
    #[env("PLATFORM_HOME_INVITATION")]
    pub platform_home: Option<String>,
    /// How many invitations one account may own. Drafts are free, so this keeps anyone from filling the database.
    #[env("INVITATIONS_PER_ACCOUNT", default = 5)]
    pub per_account: u64,
}

#[derive(Debug, Clone, Section)]
pub struct Photos {
    /// How long a photo waits for its turn to be decoded before it is refused as busy, in seconds.
    #[env("PHOTO_DECODING_WAIT_SECONDS", default = 10)]
    pub decoding_wait_seconds: u64,
}

#[derive(Debug, Clone, Section)]
pub struct Retention {
    /// Whether the schedule runs `storage:prune --move` every day. Off until a dry run in production has been checked
    /// against a backup.
    #[env("STORAGE_PRUNE", default = false)]
    pub prune: bool,
    /// Whether `storage:expire` emails its notices and removes guests' attachments once an invitation's period is
    /// over, and whether the schedule runs it every day. Off, and while the mailer is `log`, it only lists what it would
    /// do.
    #[env("STORAGE_EXPIRE", default = false)]
    pub expire: bool,
}

#[derive(Debug, Clone, Section)]
pub struct Backups {
    /// The folder `deploy/backup.sh` writes its dated backups into. The scheduled prune runs only while it is set, and
    /// moves nothing unless a backup there is at most a day old.
    #[env("BACKUP_PATH")]
    pub path: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Support {
    /// The WhatsApp number couples ask for a package at, in international form, such as the country code and the
    /// number without the leading zero. Spaces, dashes and a leading `+` are ignored.
    #[env("SUPPORT_WHATSAPP")]
    pub whatsapp: Option<String>,
    /// The email address couples ask for a package at, beside WhatsApp or in its place.
    #[env("SUPPORT_EMAIL")]
    pub email: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Legal {
    /// The folder the terms, privacy and refund policies are read from, by their pages and `legal:check`.
    #[env("LEGAL_PATH", default = "resources/legal")]
    pub path: String,
}

/// Paddle, the merchant of record that sells packages at checkout. The key and the secrets are read only from the
/// environment, the server's `.env`, and are never written to a log; the section has no `Debug` so none can be.
#[derive(Clone, Section)]
pub struct Paddle {
    /// `sandbox` or `live`.
    #[env("PADDLE_ENVIRONMENT")]
    pub environment: Option<String>,
    /// The server's API key, for creating and reading transactions.
    #[env("PADDLE_API_KEY")]
    pub api_key: Option<String>,
    /// The client-side token Paddle.js opens the checkout with, which pages may see.
    #[env("PADDLE_CLIENT_TOKEN")]
    pub client_token: Option<String>,
    /// The key webhooks are signed with. While it is unset, the webhook refuses every request.
    #[env("PADDLE_WEBHOOK_SECRET")]
    pub webhook_secret: Option<String>,
    /// The catalog product the packages' prices are given on, if one is used.
    #[env("PADDLE_PRODUCT_ID")]
    pub product_id: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Checkout {
    /// Who pays online: `requests` (nobody: couples ask for a package, as before checkout), `admins` (administrators
    /// only, for the owner's live test) or `open` (everyone). Anything but `requests` needs Paddle configured, and
    /// counts as `requests` without it.
    #[env("CHECKOUT", default = "requests")]
    pub mode: String,
}

/// Cloudflare Email Service, which sends the platform's email while `MAIL_MAILER` is `cloudflare`. The token is read
/// only from the environment and is never written to a log; the section has no `Debug` so it can't be.
#[derive(Clone, Section)]
pub struct CloudflareEmail {
    /// The Cloudflare account that sends, as in the dashboard's address.
    #[env("CLOUDFLARE_EMAIL_ACCOUNT_ID")]
    pub account_id: Option<String>,
    /// An API token with the "Email Sending Write" permission.
    #[env("CLOUDFLARE_EMAIL_API_TOKEN")]
    pub api_token: Option<String>,
}

/// The Cloudflare Queue that Email Service publishes marhab.app's sending events to, read by `mail:bounces` through its
/// HTTP pull consumer with the account and token of [`CloudflareEmail`], the token then needing Queues Read and Write.
#[derive(Debug, Clone, Section)]
pub struct CloudflareEmailEvents {
    /// The queue's id, as its page in the dashboard shows it; unset, no event is read.
    #[env("CLOUDFLARE_EMAIL_EVENTS_QUEUE_ID")]
    pub queue_id: Option<String>,
}
