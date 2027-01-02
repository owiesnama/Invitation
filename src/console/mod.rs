mod create_account;
mod create_admin;
mod create_invitation;
mod currency_rate;
mod expire_invitation;
mod legal_check;
mod mail_bounces;
mod packages;
mod paddle_catalog;
mod site_stats;
mod stored_files;

use laravel::config::Config;
use laravel::schedule::{self, Schedule};
use laravel::time::ToSpan;

use crate::config::services::{Backups, CloudflareEmail, CloudflareEmailEvents, Retention};
use crate::support::email_events::Queue;

// In UTC, as the scheduler reads every time: 04:00 and 04:30 in Riyadh, 03:00 and 03:30 in Khartoum, once a
// wedding's guests have gone home, and an hour after the backup job the README asks for at midnight. Half an hour
// apart, so the two never list the bucket at once.
const PRUNE_AT: &str = "01:00";
const EXPIRE_AT: &str = "01:30";
const FLUSH_FAILED_AT: &str = "02:00";

/// Each storage task is registered only while its setting is on, and prune only while `BACKUP_PATH` names where
/// backups are. Emails the worker gave up on keep their recipient's address, so they are deleted a week after failing,
/// whatever the settings. Never `--force`: a refused prune fails, and the scheduler reports it as an error for a person to look at. The
/// overlap lock lasts 12 hours, so one a crashed run left has expired before the next day's run. `mail:bounces` runs
/// every ten minutes while the email events queue is configured, one run at a time.
#[schedule::tasks]
fn schedule(schedule: &mut Schedule, config: &Config) {
    let retention = config.section::<Retention>();

    if retention.prune && config.section::<Backups>().path.is_some() {
        schedule
            .command("storage:prune --move --require-backup")
            .daily_at(PRUNE_AT)
            .without_overlapping_for(12.hours());
    }
    if retention.expire {
        schedule
            .command("storage:expire")
            .daily_at(EXPIRE_AT)
            .without_overlapping_for(12.hours());
    }
    schedule.command("queue:flush --hours=168").daily_at(FLUSH_FAILED_AT);
    // Well within the 14 days between a notice and the removal it announces, and within the queue's retention.
    if Queue::new(
        config.section::<CloudflareEmail>(),
        config.section::<CloudflareEmailEvents>(),
    )
    .is_ok()
    {
        schedule
            .command("mail:bounces")
            .every_ten_minutes()
            .without_overlapping_for(30.minutes());
    }
}
