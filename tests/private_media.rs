//! Who reaches a guest's attachment, the couple's photo and the share card, and how long each may be kept.

use app::models::{Invitation, InvitationStatus, User, Wish, WishStatus};
use app::support::share_card::ShareCard;
use app::testing::{at, dashboard, guest_session};
use laravel::http::Method;
use laravel::model::update;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

const NO_STORE: &str = "private, no-store";
const PRIVATE_BRIEFLY: &str = "private, max-age=300";
const PUBLIC_BRIEFLY: &str = "public, max-age=300";
const IMMUTABLE: &str = "public, max-age=31536000, s-maxage=300, immutable";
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
            response
                .assert_ok()
                .assert_header("cache-control", PRIVATE_BRIEFLY)
                .assert_header("content-type", "image/jpeg");
        } else {
            response.assert_not_found().assert_header("cache-control", NO_STORE);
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
            .assert_header("cache-control", cache)
            .assert_header("content-type", "image/jpeg");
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

    let card = card_of(&invitation).await?;
    for (path, version) in [("/photo.jpg", "0123abcd"), ("/og-card.jpg", card.version.as_str())] {
        // A link from before the file changed, or with no version, gets the current file, kept only briefly.
        for stale in [path.to_string(), format!("{path}?v=an-older-one")] {
            app.get(at(&invitation, &stale))
                .await
                .assert_ok()
                .assert_header("cache-control", PUBLIC_BRIEFLY)
                .assert_header("content-type", "image/jpeg")
                .assert_header_missing("set-cookie");
        }

        let current = at(&invitation, &format!("{path}?v={version}"));
        // A browser keeps it for a year, and a shared cache briefly, so it carries no cookie to hand on.
        app.get(&current)
            .await
            .assert_ok()
            .assert_header("cache-control", IMMUTABLE)
            .assert_header("content-type", "image/jpeg")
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

async fn card_of(invitation: &Invitation) -> laravel::Result<ShareCard> {
    let theme = invitation.active_theme();
    ShareCard::of(
        invitation.id,
        &theme,
        &invitation.wedding(),
        &invitation.look(&theme, &invitation.allowance().await?),
    )
}

fn photo_of(invitation: &Invitation, version: &str) -> String {
    format!("invitations/{}/photo-{version}.jpg", invitation.id)
}

#[laravel::test]
async fn a_replaced_photos_old_version_is_kept_only_briefly(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let mut invitation = Invitation::factory().create().await?;
    for version in ["0123abcd", "89abcdef"] {
        storage::put(&photo_of(&invitation, version), "a photo").await?;
    }
    let first = photo_of(&invitation, "0123abcd");
    update!(invitation { photo: Some(first) }).await?;
    app.get(at(&invitation, "/photo.jpg?v=0123abcd"))
        .await
        .assert_ok()
        .assert_header("cache-control", IMMUTABLE);

    let second = photo_of(&invitation, "89abcdef");
    update!(invitation { photo: Some(second) }).await?;

    app.get(at(&invitation, "/photo.jpg?v=0123abcd"))
        .await
        .assert_ok()
        .assert_header("cache-control", PUBLIC_BRIEFLY);
    app.get(at(&invitation, "/photo.jpg?v=89abcdef"))
        .await
        .assert_ok()
        .assert_header("cache-control", IMMUTABLE);

    Ok(())
}

#[laravel::test]
async fn another_invitations_photo_version_is_kept_only_briefly(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let [ours, theirs] = [
        Invitation::factory().create().await?,
        Invitation::factory().create().await?,
    ];
    for (invitation, version) in [(&ours, "0123abcd"), (&theirs, "89abcdef")] {
        let photo = photo_of(invitation, version);
        storage::put(&photo, "a photo").await?;
        let mut invitation = invitation.clone();
        update!(invitation { photo: Some(photo) }).await?;
    }

    app.get(at(&ours, "/photo.jpg?v=89abcdef"))
        .await
        .assert_ok()
        .assert_header("cache-control", PUBLIC_BRIEFLY);

    Ok(())
}

#[laravel::test]
async fn a_file_that_cant_be_served_is_never_kept(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let photo = "invitations/1/photo-0123abcd.jpg";
    let invitation = Invitation::factory()
        .state(move |invitation, _| invitation.photo(Some(photo.to_string())))
        .create()
        .await?;
    assert_eq!(photo_of(&invitation, "0123abcd"), photo);
    // The photo's file is gone, and something that can't be read as a file stands where the card would be.
    let card = card_of(&invitation).await?;
    storage::put(&format!("{}/unreadable", card.path()), "").await?;

    for path in [
        "/photo.jpg?v=0123abcd".to_string(),
        format!("/og-card.jpg?v={}", card.version),
    ] {
        let response = app.get(at(&invitation, &path)).await;
        assert!(
            response.status().is_client_error() || response.status().is_server_error(),
            "{path} answered {}",
            response.status()
        );
        response
            .assert_header("cache-control", NO_STORE)
            .assert_header_missing("set-cookie");
        app.request(Method::HEAD, at(&invitation, &path))
            .await
            .assert_header("cache-control", NO_STORE);
    }

    Ok(())
}

#[laravel::test]
async fn no_photo_and_an_invitation_guests_cant_open_answer_without_being_kept(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("local")?;
    let no_photo = Invitation::factory().create().await?;
    let unpublished = Invitation::factory()
        .state(|invitation, _| invitation.status(InvitationStatus::Unpublished))
        .create()
        .await?;

    for (invitation, path) in [
        (&no_photo, "/photo.jpg"),
        (&no_photo, "/photo.jpg?v=0123abcd"),
        (&unpublished, "/photo.jpg"),
        (&unpublished, "/og-card.jpg"),
    ] {
        app.get(at(invitation, path))
            .await
            .assert_not_found()
            .assert_header("cache-control", NO_STORE)
            .assert_header_missing("set-cookie");
    }

    Ok(())
}
