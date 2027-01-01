use laravel::config::mail::{Mail, MailerConfig};
use laravel::config::{self, Env};

use crate::support::cloudflare_email;

/// The framework's mailers, plus `cloudflare`, which sends through Cloudflare Email Service (`MAIL_MAILER=cloudflare`).
#[config::section]
fn mail(env: &Env) -> Mail {
    let mut mail = Mail::from_env(env);

    mail.add_mailer(cloudflare_email::DRIVER, MailerConfig::custom(cloudflare_email::DRIVER));

    mail
}
