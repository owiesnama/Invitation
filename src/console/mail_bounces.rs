use laravel::console::{Console, command};

use crate::support::email_events::{self, Queue};

/// Read Cloudflare Email Service's sending events from the queue they are published to, and forget each retention
/// notice that wasn't delivered (a hard or final bounce, or a failed or rejected message), so its guests' attachments
/// aren't removed and the next `storage:expire` sends it again. Every other event is acknowledged and left; nothing is
/// deleted. It fails when the queue can't be read or acknowledged, or an event couldn't be handled.
#[command("mail:bounces")]
pub async fn bounces(console: &mut Console) -> laravel::Result<()> {
    let queue = Queue::configured().map_err(|missing| {
        laravel::Error::msg(format!(
            "The email events queue isn't configured: {} unset.",
            missing.join(", ")
        ))
    })?;

    let read = email_events::read_events(&queue).await?;
    console.info(format!(
        "Read {} email events: {} not delivered, and {} retention notices forgotten, to be sent again. {} messages weren't email events.",
        read.events,
        read.undelivered,
        read.forgotten.len(),
        read.unreadable
    ));

    if !read.forgotten.is_empty() {
        let ids: Vec<String> = read.forgotten.iter().map(u64::to_string).collect();
        console.info(format!("Forgotten the notices of invitations {}.", ids.join(", ")));
    }
    if read.retried > 0 {
        return Err(laravel::Error::msg(format!(
            "{} email events could not be handled and were returned to the queue; see the log.",
            read.retried
        )));
    }

    Ok(())
}
