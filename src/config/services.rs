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
