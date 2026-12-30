use laravel::console::{Console, command};

use crate::models::{Entitlement, GrantRefused, Invitation, Package};
use crate::support::{money, share_card};

/// Activate a package for an invitation, for a payment made outside the platform, until checkout exists. The
/// package is copied as it is now, so later edits to it change nothing, and the invitation's period starts.
#[command("package:grant")]
pub async fn grant_package(
    /// The invitation's subdomain.
    slug: String,
    /// The package's slug, such as `basic`.
    package: String,
    /// What was paid, in SAR, such as `99` or `99.50`.
    #[arg(long)]
    paid: String,
    /// Who granted it and why, kept with it.
    #[arg(long)]
    note: String,
    /// Grant it without asking, even when the amount isn't the package's price.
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
    let Some(paid) = money::parse_sar(&paid) else {
        console.error(format!("`{paid}` isn't an amount in SAR; write it as 99 or 99.50."));

        return Ok(());
    };
    if note.trim().is_empty() {
        console.error("Say who granted it and why with --note.");

        return Ok(());
    }

    if paid != package.price
        && !force
        && !console
            .confirm(format!(
                "{} costs {}, but {} was paid. Grant it anyway?",
                package.name_en,
                money::sar(package.price),
                money::sar(paid)
            ))
            .default(false)
            .await?
    {
        console.info("Nothing changed.");

        return Ok(());
    }

    match Entitlement::grant(&mut invitation, &package, paid, note.trim()).await? {
        Ok(_) => {}
        Err(GrantRefused::AlreadyHasOne) => {
            console.error(format!(
                "`{}` already has a package; upgrading it or buying again isn't possible yet.",
                invitation.slug
            ));

            return Ok(());
        }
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

/// List the packages, and each invitation's package and when it ends.
#[command("package:list")]
pub async fn list_packages(console: &mut Console) -> laravel::Result<()> {
    let packages = Package::in_order().await?;
    console.table(
        ["Package", "Name", "Price", "Sold"],
        packages.iter().map(|package| {
            [
                package.slug.clone(),
                format!("{} · {}", package.name_ar, package.name_en),
                money::sar(package.price),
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

        rows.push([
            invitation.slug.clone(),
            package.name_en,
            money::sar(entitlement.paid),
            invitation
                .expires_at
                .map_or("no end".to_string(), |ends| ends.strftime("%Y-%m-%d").to_string()),
        ]);
    }
    console.table(["Invitation", "Package", "Paid", "Ends"], rows);

    Ok(())
}
