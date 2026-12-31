//! Who reaches a guest's attachment, the couple's photo and the share card, and how long each may be kept.

use app::models::{Invitation, InvitationStatus, User, Wish, WishStatus};
use app::support::share_card::ShareCard;
use app::testing::{at, dashboard, guest_session};
use laravel::http::Method;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

const NO_STORE: &str = "no-store";
const PRIVATE_BRIEFLY: &str = "private, max-age=300";
const PUBLIC_BRIEFLY: &str = "public, max-age=300";
const IMMUTABLE: &str = "public, max-age=31536000, immutable";
const A_PHOTO: &str = "invitations/1/wishes/photo.jpg";

/// One wish of each state an attachment can be in, by name: only the first is public.
async fn every_state(invitation: &Invitation) -> laravel::Result<[(&'static str, Wish); 4]> {
    storage::put(A_PHOTO, "a photo").await?;
    let wish = || {
        Wish::factory()
            .for_(Wish::invitation, invitation)
            .approved()
            .with_photo(A_PHOTO)
    };

    Ok([
        ("public", wish().with_approved_media().create().await?),
        (
            "private",
            wish().with_approved_media().with_private_media().create().await?,
        ),
        ("pending", wish().create().await?),
        (
            "rejected",
            wish()
                .state(|wish, _| wish.media_status(WishStatus::Rejected))
                .create()
                .await?,
        ),
    ])
}

fn media(wish: &Wish) -> String {
    format!("/wishes/{}/media", wish.id)
}

#[laravel::test]
async fn a_stranger_sees_only_public_approved_media_kept_briefly_by_their_own_browser(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;

    for (state, wish) in every_state(&invitation).await? {
        let response = app.get(at(&invitation, &media(&wish))).await;
        if state == "public" {
            response.assert_ok().assert_header("cache-control", PRIVATE_BRIEFLY);
        } else {
            response.assert_not_found();
        }
    }

    Ok(())
}

#[laravel::test]
async fn the_sender_sees_their_media_in_every_state_never_kept_until_public(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;

    for (state, wish) in every_state(&invitation).await? {
        let cache = if state == "public" { PRIVATE_BRIEFLY } else { NO_STORE };
        app.get(at(&invitation, &media(&wish)))
            .with_session(guest_session(&invitation, wish.id))
            .await
            .assert_ok()
            .assert_header("cache-control", cache);
    }

    Ok(())
}

#[laravel::test]
async fn heads_and_ranges_carry_the_same_cache_control(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let [(_, public), (_, private), ..] = every_state(&invitation).await?;

    app.request(Method::HEAD, at(&invitation, &media(&public)))
        .await
        .assert_ok()
        .assert_header("cache-control", PRIVATE_BRIEFLY);
    app.get(at(&invitation, &media(&public)))
        .header("range", "bytes=0-1")
        .await
        .assert_status(206)
        .assert_header("cache-control", PRIVATE_BRIEFLY);
    app.get(at(&invitation, &media(&private)))
        .with_session(guest_session(&invitation, private.id))
        .header("range", "bytes=2-")
        .await
        .assert_status(206)
        .assert_header("cache-control", NO_STORE)
        .assert_header_missing("etag")
        .assert_header_missing("last-modified");
    app.request(Method::HEAD, at(&invitation, &media(&private)))
        .with_session(guest_session(&invitation, private.id))
        .await
        .assert_ok()
        .assert_header("cache-control", NO_STORE);

    Ok(())
}

#[laravel::test]
async fn the_couple_see_every_attachment_from_the_dashboard_never_kept(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let someone_else = User::factory().create().await?;

    for (_, wish) in every_state(&invitation).await? {
        let page = dashboard(&invitation, &media(&wish));
        app.get(&page)
            .acting_as(&owner)
            .await
            .assert_ok()
            .assert_header("cache-control", NO_STORE);
        app.request(Method::HEAD, &page)
            .acting_as(&owner)
            .await
            .assert_ok()
            .assert_header("cache-control", NO_STORE);
        app.get(&page).acting_as(&someone_else).await.assert_forbidden();
        app.get(&page).await.assert_redirect_to("/login");
    }

    Ok(())
}

#[laravel::test]
async fn an_invitation_guests_cant_open_serves_no_attachment_but_the_couple_still_see_them(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("local")?;

    for (status, expired) in [
        (InvitationStatus::Published, true),
        (InvitationStatus::Archived, false),
        (InvitationStatus::Unpublished, false),
        (InvitationStatus::Draft, false),
    ] {
        let invitation = Invitation::factory()
            .state(move |invitation, _| {
                invitation
                    .status(status)
                    .expires_at(expired.then_some(Timestamp::UNIX_EPOCH))
            })
            .create()
            .await?;
        let owner = User::find_or_fail(invitation.user_id).await?;

        for (_, wish) in every_state(&invitation).await? {
            app.get(at(&invitation, &media(&wish))).await.assert_not_found();
            app.get(at(&invitation, &media(&wish)))
                .with_session(guest_session(&invitation, wish.id))
                .await
                .assert_not_found();
            app.get(dashboard(&invitation, &media(&wish)))
                .acting_as(&owner)
                .await
                .assert_ok()
                .assert_header("cache-control", NO_STORE);
        }
    }

    Ok(())
}

#[laravel::test]
async fn the_photo_and_share_card_are_kept_for_a_year_at_their_current_version_only(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.photo(Some("invitations/1/photo-0123abcd.jpg".to_string())))
        .create()
        .await?;
    storage::put("invitations/1/photo-0123abcd.jpg", "a photo").await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    let card = ShareCard::of(
        invitation.id,
        &invitation.active_theme(),
        &invitation.wedding(),
        &invitation.look(&invitation.active_theme(), &invitation.allowance().await?),
    )?;
    for (path, version) in [("/photo.jpg", "0123abcd"), ("/og-card.jpg", card.version.as_str())] {
        // A link from before the file changed, or with no version, gets the current file, kept only briefly.
        for stale in [path.to_string(), format!("{path}?v=an-older-one")] {
            app.get(at(&invitation, &stale))
                .await
                .assert_ok()
                .assert_header("cache-control", PUBLIC_BRIEFLY);
        }

        let current = at(&invitation, &format!("{path}?v={version}"));
        // A shared cache keeps it for a year, so it carries no cookie to hand on.
        app.get(&current)
            .await
            .assert_ok()
            .assert_header("cache-control", IMMUTABLE)
            .assert_header_missing("set-cookie");
        app.request(Method::HEAD, &current)
            .await
            .assert_ok()
            .assert_header("cache-control", IMMUTABLE);
        app.get(&current)
            .header("range", "bytes=0-1")
            .await
            .assert_status(206)
            .assert_header("cache-control", IMMUTABLE);
    }

    for page in ["/photo", "/share-card"] {
        app.get(dashboard(&invitation, page))
            .acting_as(&owner)
            .await
            .assert_ok()
            .assert_header("cache-control", NO_STORE);
    }

    Ok(())
}
