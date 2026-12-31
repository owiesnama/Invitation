use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    on_database("sqlite://storage/app/testing.sqlite?mode=rwc").refresh_database()
}

/// An application for tests on a database of their own, such as one built as an older version of the app left it.
pub fn on_database(url: &str) -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("APP_URL", "http://localhost:8000"),
            ("CACHE_STORE", "memory"),
            ("DB_CONNECTION", "sqlite"),
            ("FEATURE_STORE", "memory"),
            // Tests that don't fake the disk still draw share cards and delete invitations' folders; never in the
            // developer's own.
            ("FILESYSTEM_LOCAL_ROOT", "storage/app/testing"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("REGISTRATION_OPEN", "true"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .with_env("DATABASE_URL", url)
}

/// The address of a page of an invitation, at its own subdomain.
pub fn at(invitation: &crate::models::Invitation, path: &str) -> String {
    format!("http://{}.localhost:8000{path}", invitation.slug)
}

/// The address of a page of an invitation in its owner's dashboard.
pub fn dashboard(invitation: &crate::models::Invitation, path: &str) -> String {
    format!("/dashboard/invitations/{}{path}", invitation.slug)
}

/// A guest's session that remembers sending `wish_id` to the invitation.
pub fn guest_session(invitation: &crate::models::Invitation, wish_id: u64) -> serde_json::Value {
    serde_json::json!({ crate::http::handlers::wishes::own_wish_key(invitation): wish_id })
}

/// A guest's session that remembers giving the invitation the answer `rsvp_id`.
pub fn rsvp_session(invitation: &crate::models::Invitation, rsvp_id: u64) -> serde_json::Value {
    serde_json::json!({ crate::http::handlers::rsvps::own_rsvp_key(invitation): rsvp_id })
}
