use laravel::console::{Console, command};

use crate::models::{
    Allowance, Entitlement, EntitlementEnd, EntitlementSource, GrantRefused, Invitation, InvitationStatus, Package,
};
use crate::support::hosts::Hosts;
use crate::support::{money, share_card};

/// Activate a package for an invitation, for a payment made outside the platform, until checkout exists. The
/// package is copied as it is now, so later edits to it change nothing, and the invitation's period starts.
#[command("package:grant")]
pub async fn grant_package(
    /// The invitation's subdomain.
    slug: String,
    /// The package's slug, such as `basic`.
    package: String,
    /// What was paid, in US dollars, such as `5` or `5.50`.
    #[arg(long)]
    paid: String,
    /// Who granted it and why, kept with it.
    #[arg(long)]
    note: String,
    /// Grant it without asking, even when the amount isn't what is due.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let Some(mut invitation) = Invitation::find_by_slug(&slug.to_lowercase()).await? else {
        console.error(format!("There's no invitation `{slug}`."));

        return Ok(());
    };
    let Some(package) = Package::find_by_slug(&package.to_lowercase()).await? else {
        console.error(format!("There's no package `{package}`; `package:list` shows them."));

        return Ok(());
    };
    if !package.available {
        console.error(format!("The package `{}` is no longer sold.", package.slug));

        return Ok(());
    }
    let Some(paid) = money::parse_usd(&paid) else {
        console.error(format!(
            "`{paid}` isn't an amount in US dollars; write it as 5 or 5.50."
        ));

        return Ok(());
    };
    if note.trim().is_empty() {
        console.error("Say who granted it and why with --note.");

        return Ok(());
    }

    let snapshot = package.snapshot();
    let quote = match Entitlement::quote(&invitation, &snapshot).await? {
        Ok(quote) => quote,
        Err(refused) => {
            console.error(refusal(&invitation, &package, refused));

            return Ok(());
        }
    };
    // A lapse unpublishes it, which guests reaching it at a domain the configuration names don't expect.
    let lapsed = matches!(quote.replaces, Some((_, EntitlementEnd::Lapsed)));
    if lapsed && !force && Hosts::current().is_kept(&invitation.slug) {
        console.error(format!(
            "`{}` is served at a domain of its own or as the platform's home page, and buying again unpublishes it. \
             Pass --force to grant it anyway.",
            invitation.slug
        ));

        return Ok(());
    }
    match &quote.replaces {
        Some((_, EntitlementEnd::Upgraded)) => console.info(format!(
            "An upgrade to {}: {} is due, the difference, and the period still counts from the first start.",
            package.name_en,
            money::usd(quote.due)
        )),
        Some((_, _)) => console.info(format!(
            "Its package has lapsed: {} starts a new period at full price{}.",
            package.name_en,
            if invitation.status == InvitationStatus::Published {
                ", and the invitation is unpublished until it is published again"
            } else {
                ""
            }
        )),
        None => {}
    }

    if paid != quote.due
        && !force
        && !console
            .confirm(format!(
                "{} is due, but {} was paid. Grant it anyway?",
                money::usd(quote.due),
                money::usd(paid)
            ))
            .default(false)
            .await?
    {
        console.info("Nothing changed.");

        return Ok(());
    }

    let granted = Entitlement::grant_as_quoted(
        &mut invitation,
        package.id,
        &snapshot,
        paid,
        EntitlementSource::Manual,
        note.trim(),
        &quote,
    )
    .await?;
    if let Err(refused) = granted {
        console.error(refusal(&invitation, &package, refused));

        return Ok(());
    }

    match invitation.expires_at {
        Some(ends) => console.info(format!(
            "`{}` has {} until {}.",
            invitation.slug,
            package.name_en,
            ends.strftime("%Y-%m-%d %H:%M UTC")
        )),
        None => console.info(format!("`{}` has {}, with no end.", invitation.slug, package.name_en)),
    }

    // The period counts from now, so a couple buying early can run out before their guests stop writing.
    if invitation.ends_before_wishes_close() {
        console.warn(format!(
            "It ends before the wedding day and the {} days wishes stay open after it.",
            Invitation::WISHES_STAY_OPEN_FOR_DAYS
        ));
    }
    if !invitation.allowance().await?.allows_theme(&invitation.active_theme()) {
        console.warn(format!(
            "Its theme `{}` isn't in {}: it keeps it while published, and can't be published again in it.",
            invitation.active_theme(),
            package.name_en
        ));
    }
    // The package may show the theme's own look in place of the couple's. Boxed, as drawing it is deep.
    Box::pin(share_card::refresh(&invitation)).await;

    Ok(())
}

fn refusal(invitation: &Invitation, package: &Package, refused: GrantRefused) -> String {
    match refused {
        GrantRefused::AlreadyHasOne => format!(
            "`{}` was given a package at the same moment; nothing changed.",
            invitation.slug
        ),
        GrantRefused::NotAnUpgrade => format!(
            "`{}` already has {} or a pricier package; there are no downgrades.",
            invitation.slug, package.name_en
        ),
        GrantRefused::Changed => format!(
            "What is due for `{}` changed while you were confirming; nothing changed. Run the command again.",
            invitation.slug
        ),
        GrantRefused::Complimentary => format!(
            "`{}` has a complimentary package; end it with `package:end` before granting another.",
            invitation.slug
        ),
    }
}

/// End an invitation's package, for a refund or a cancellation. It no longer ends, a published invitation is
/// unpublished, and nothing is deleted; it can be published again with a new package.
#[command("package:end")]
pub async fn end_package(
    /// The invitation's subdomain.
    slug: String,
    /// Why: `refunded`, or `cancelled` for one ended without a refund.
    #[arg(long)]
    reason: String,
    /// Who ended it and why, logged with it.
    #[arg(long)]
    note: String,
    /// End it without asking, even when a domain of its own or the platform's home page serves it.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let Some(mut invitation) = Invitation::find_by_slug(&slug.to_lowercase()).await? else {
        console.error(format!("There's no invitation `{slug}`."));

        return Ok(());
    };
    let reason = match reason.as_str() {
        "refunded" => EntitlementEnd::Refunded,
        "cancelled" => EntitlementEnd::Cancelled,
        _ => {
            console.error("Pass --reason=refunded or --reason=cancelled.");

            return Ok(());
        }
    };
    if note.trim().is_empty() {
        console.error("Say who ended it and why with --note.");

        return Ok(());
    }
    let Some(active) = Entitlement::active_for(&invitation).await? else {
        console.error(format!("`{}` has no package to end.", invitation.slug));

        return Ok(());
    };
    // Guests reach these at a domain the configuration names, and expect to.
    if !force && Hosts::current().is_kept(&invitation.slug) {
        console.error(format!(
            "`{}` is served at a domain of its own or as the platform's home page. Pass --force to end its package anyway.",
            invitation.slug
        ));

        return Ok(());
    }
    if !force
        && !console
            .confirm(format!(
                "End `{}`'s {}, paid {} on {}? {}",
                invitation.slug,
                active.package().name_en,
                money::written(active.paid, active.paid_currency),
                active.created_at.strftime("%Y-%m-%d"),
                if invitation.status == InvitationStatus::Published {
                    "It will be unpublished."
                } else {
                    "It stays as it is."
                }
            ))
            .default(false)
            .await?
    {
        console.info("Nothing changed.");

        return Ok(());
    }

    Entitlement::end_for(&mut invitation, reason, note.trim()).await?;
    console.info(format!("`{}` no longer has a package.", invitation.slug));

    Ok(())
}

/// List the packages, and each invitation's package, when it ends and the storage its files take.
#[command("package:list")]
pub async fn list_packages(console: &mut Console) -> laravel::Result<()> {
    let packages = Package::in_order().await?;
    console.table(
        ["Package", "Name", "Price", "Sold"],
        packages.iter().map(|package| {
            [
                package.slug.clone(),
                format!("{} · {}", package.name_ar, package.name_en),
                money::usd(package.price),
                if package.available { "yes" } else { "no" }.to_string(),
            ]
        }),
    );

    let mut rows = Vec::new();
    for entitlement in Entitlement::query()
        .filter(Entitlement::ended_at.is_null())
        .order_by(Entitlement::id.asc())
        .get()
        .await?
    {
        let Some(invitation) = Invitation::find(entitlement.invitation_id).await? else {
            continue;
        };
        let package = entitlement.package();
        let used = invitation.storage_used().await?.total();
        let storage = match Allowance::from_active(Some(&entitlement)).storage_limit() {
            Some(limit) => format!("{} of {}", size(used), size(limit)),
            None => size(used),
        };

        rows.push([
            invitation.slug.clone(),
            package.name_en,
            money::written(entitlement.paid, entitlement.paid_currency),
            invitation
                .expires_at
                .map_or("no end".to_string(), |ends| ends.strftime("%Y-%m-%d").to_string()),
            storage,
        ]);
    }
    console.table(["Invitation", "Package", "Paid", "Ends", "Storage"], rows);

    Ok(())
}

/// A size as the operator reads it, in binary megabytes: kilobytes below a tenth of one, so a few files never read
/// as nothing, and gigabytes from a thousand.
pub(super) fn size(bytes: u64) -> String {
    let megabytes = bytes as f64 / (1024.0 * 1024.0);

    if bytes > 0 && megabytes < 0.1 {
        format!("{} KB", bytes.div_ceil(1024))
    } else if megabytes >= 1000.0 {
        format!("{:.1} GB", megabytes / 1024.0).replace(".0 ", " ")
    } else if megabytes < 10.0 && bytes > 0 {
        format!("{megabytes:.1} MB")
    } else {
        format!("{megabytes:.0} MB")
    }
}
