mod create_account;
mod create_admin;
mod create_invitation;
mod currency_rate;
mod expire_invitation;
mod packages;
mod stored_files;

use laravel::config::Config;
use laravel::schedule::{self, Schedule};

use crate::config::services::Retention;

// In UTC, as the scheduler reads every time: 04:00 and 04:30 in Riyadh, 03:00 and 03:30 in Khartoum, after Forge's
// nightly backup at midnight and once a wedding's guests have gone home. Half an hour apart, so the two never list
// the bucket at once.
const PRUNE_AT: &str = "01:00";
const EXPIRE_AT: &str = "01:30";

/// Each task is registered only while its setting is on. Never `--force`: a refused prune fails, and the scheduler
/// reports it as an error for a person to look at.
#[schedule::tasks]
fn schedule(schedule: &mut Schedule, config: &Config) {
    let retention = config.section::<Retention>();

    if retention.prune {
        schedule
            .command("storage:prune --move")
            .daily_at(PRUNE_AT)
            .without_overlapping();
    }
    if retention.expire {
        schedule
            .command("storage:expire")
            .daily_at(EXPIRE_AT)
            .without_overlapping();
    }
}
