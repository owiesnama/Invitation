use laravel::console::{Console, command};
use laravel::model::update;
use laravel::time::civil::Date;

use crate::models::Invitation;
use crate::support::hosts::Hosts;

/// Set when an invitation's lifetime ends, or clear it, until packages decide lifetimes. Once it has ended, guests see
/// a page saying so at its address, and nothing else it held.
#[command("invitation:expire")]
pub async fn expire_invitation(
    /// The invitation's subdomain.
    slug: String,
    /// The day it ends, as YYYY-MM-DD: at the start of that day in the wedding's time zone.
    #[arg(long, conflicts_with = "never")]
    at: Option<String>,
    /// Never end it.
    #[arg(long)]
    never: bool,
    /// End it without asking, even when a domain of its own or the platform's home page serves it.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let Some(mut invitation) = Invitation::find_by_slug(&slug.to_lowercase()).await? else {
        console.error(format!("There's no invitation `{slug}`."));

        return Ok(());
    };

    let expires_at = match (at, never) {
        (_, true) => None,
        (Some(day), false) => {
            let Ok(day) = day.parse::<Date>() else {
                console.error(format!("`{day}` isn't a day; write it as YYYY-MM-DD."));

                return Ok(());
            };
            let Ok(start) = day.at(0, 0, 0, 0).in_tz(&invitation.wedding().time_zone) else {
                console.error("The wedding's time zone isn't one this server knows.");

                return Ok(());
            };

            Some(start.timestamp())
        }
        (None, false) => {
            console.error("Pass --at=YYYY-MM-DD to set the day it ends, or --never to clear it.");

            return Ok(());
        }
    };

    // Guests reach these at a domain the configuration names, and expect to.
    if expires_at.is_some()
        && !force
        && Hosts::current().is_kept(&invitation.slug)
        && !console
            .confirm(format!(
                "`{}` is served at a domain of its own or as the platform's home page. End it anyway?",
                invitation.slug
            ))
            .default(false)
            .await?
    {
        console.info("Nothing changed.");

        return Ok(());
    }

    update!(invitation { expires_at }).await?;

    match expires_at {
        Some(_) => console.info(format!(
            "`{}` ends at the start of that day in the wedding's time zone.",
            invitation.slug
        )),
        None => console.info(format!("`{}` no longer ends.", invitation.slug)),
    }

    Ok(())
}
