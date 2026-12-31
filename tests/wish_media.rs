use app::models::{Invitation, MediaKind, User, Wish, WishStatus};
use app::testing::{at, dashboard, guest_session};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;

const A_PHOTO_ON_DISK: &str = "wishes/photo.png";

fn a_photo() -> Attachment {
    Attachment::fake_image("photo.png", 320, 240)
}

fn a_file_of(megabytes: usize, signature: &[u8], name: &str) -> Attachment {
    let mut contents = signature.to_vec();
    contents.resize(megabytes * 1024 * 1024, 0);

    Attachment::from_data(contents, name)
}

async fn stored_media() -> laravel::Result<Vec<String>> {
    storage::all_files("")?.try_collect().await
}

async fn a_wish_with_a_photo(
    invitation: &Invitation,
    approved_wish: bool,
    approved_media: bool,
) -> laravel::Result<Wish> {
    storage::put(A_PHOTO_ON_DISK, "a photo").await?;

    let mut wish = Wish::factory()
        .for_(Wish::invitation, invitation)
        .with_photo(A_PHOTO_ON_DISK);

    if approved_wish {
        wish = wish.approved();
    }
    if approved_media {
        wish = wish.with_approved_media();
    }

    wish.create().await
}

#[laravel::test]
async fn a_guest_can_attach_a_photo_to_their_wish(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let disk = storage::fake("local")?;

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!"), ("media_kind", "photo")])
        .attach("media", a_photo())
        .await
        .assert_redirect_back_without_errors();

    let wish = Wish::query().first().await?.expect("the wish was stored");
    let path = wish.media_path.expect("the photo was stored");

    assert_eq!(wish.media_kind, Some(MediaKind::Photo));
    assert_eq!(wish.media_status, WishStatus::Pending);
    // Stored as the JPEG it was re-encoded as, whatever it was sent as.
    assert!(path.starts_with(&format!("invitations/{}/wishes/", invitation.id)) && path.ends_with(".jpg"));
    disk.assert_exists(&path).await;

    Ok(())
}

#[laravel::test]
async fn a_file_that_is_not_the_stated_kind_of_media_is_refused(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    storage::fake("local")?;

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!"), ("media_kind", "photo")])
        .attach("media", Attachment::from_data("<script>alert(1)</script>", "photo.png"))
        .await
        .assert_redirect_back_with_errors(&["media"]);

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!"), ("media_kind", "video")])
        .attach("media", a_photo())
        .await
        .assert_redirect_back_with_errors(&["media"]);

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!")])
        .attach("media", a_photo())
        .await
        .assert_redirect_back_with_errors(&["media"]);

    assert_eq!(Wish::query().count().await?, 0);
    assert!(stored_media().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn media_over_its_size_limit_is_refused(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    storage::fake("local")?;

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!"), ("media_kind", "photo")])
        .attach("media", a_file_of(11, b"\x89PNG\r\n\x1a\n", "photo.png"))
        .await
        .assert_redirect_back_with_errors(&["media"]);

    assert_eq!(Wish::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn media_stays_hidden_until_the_couple_approve_it(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    storage::fake("local")?;

    for approved_wish in [false, true] {
        let wish = a_wish_with_a_photo(&invitation, approved_wish, false).await?;

        app.get(at(&invitation, &format!("/wishes/{}/media", wish.id)))
            .await
            .assert_not_found();
    }

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .has_count("approved_wishes", 1)
        .equals("approved_wishes.0.media", json!(null));

    let wish = a_wish_with_a_photo(&invitation, true, true).await?;

    app.get(at(&invitation, &format!("/wishes/{}/media", wish.id)))
        .await
        .assert_ok();
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("approved_wishes.0.media.kind", "photo")
        .missing("approved_wishes.0.media.path");

    Ok(())
}

#[laravel::test]
async fn the_sender_and_the_couple_can_see_media_awaiting_approval(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    storage::fake("local")?;

    let owner = User::find_or_fail(invitation.user_id).await?;
    let wish = a_wish_with_a_photo(&invitation, false, false).await?;

    app.get(at(&invitation, &format!("/wishes/{}/media", wish.id)))
        .with_session(guest_session(&invitation, wish.id))
        .await
        .assert_ok();

    app.get(dashboard(&invitation, &format!("/wishes/{}/media", wish.id)))
        .acting_as(&owner)
        .await
        .assert_ok();

    app.get(at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .await
        .assert_inertia()
        .equals("own_wish.media.kind", "photo")
        .equals("own_wish.media.status", "pending");

    Ok(())
}

#[laravel::test]
async fn the_couple_approve_media_separately_from_the_text(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    storage::fake("local")?;

    let owner = User::find_or_fail(invitation.user_id).await?;
    let wish = a_wish_with_a_photo(&invitation, false, false).await?;

    app.patch(dashboard(&invitation, &format!("/wishes/{}/media", wish.id)))
        .acting_as(&owner)
        .form([("status", "approved")])
        .await;

    let moderated = Wish::find_or_fail(wish.id).await?;

    assert_eq!(moderated.media_status, WishStatus::Approved);
    assert_eq!(moderated.status, WishStatus::Pending);

    app.patch(dashboard(&invitation, &format!("/wishes/{}", wish.id)))
        .acting_as(&owner)
        .form([("status", "approved")])
        .await;
    app.patch(dashboard(&invitation, &format!("/wishes/{}/media", wish.id)))
        .acting_as(&owner)
        .form([("status", "rejected")])
        .await;

    let moderated = Wish::find_or_fail(wish.id).await?;

    assert_eq!(moderated.status, WishStatus::Approved);
    assert_eq!(moderated.media_status, WishStatus::Rejected);
    app.get(at(&invitation, &format!("/wishes/{}/media", wish.id)))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn guests_cannot_moderate_media(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    storage::fake("local")?;

    let wish = a_wish_with_a_photo(&invitation, true, false).await?;

    app.patch(dashboard(&invitation, &format!("/wishes/{}/media", wish.id)))
        .form([("status", "approved")])
        .await;

    assert_eq!(Wish::find_or_fail(wish.id).await?.media_status, WishStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn replacing_media_removes_the_old_file_and_awaits_approval_again(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let disk = storage::fake("local")?;

    let wish = a_wish_with_a_photo(&invitation, true, true).await?;

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .form([("name", "Khalid"), ("message", "Edited"), ("media_kind", "photo")])
        .attach("media", a_photo())
        .await
        .assert_redirect_back_without_errors();

    let edited = Wish::find_or_fail(wish.id).await?;
    let path = edited.media_path.expect("the new photo was stored");

    assert_ne!(path, A_PHOTO_ON_DISK);
    assert_eq!(edited.media_status, WishStatus::Pending);
    disk.assert_exists(&path).await;
    disk.assert_missing(A_PHOTO_ON_DISK).await;

    Ok(())
}

#[laravel::test]
async fn editing_only_the_text_keeps_the_media(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let disk = storage::fake("local")?;

    let wish = a_wish_with_a_photo(&invitation, true, true).await?;

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .form([("name", "Khalid"), ("message", "Edited")])
        .await
        .assert_redirect_back_without_errors();

    let edited = Wish::find_or_fail(wish.id).await?;

    assert_eq!(edited.media_path.as_deref(), Some(A_PHOTO_ON_DISK));
    assert_eq!(edited.media_status, WishStatus::Approved);
    assert_eq!(edited.status, WishStatus::Pending);
    disk.assert_exists(A_PHOTO_ON_DISK).await;

    Ok(())
}

#[laravel::test]
async fn a_guest_can_remove_the_media_from_their_own_wish_only(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let disk = storage::fake("local")?;

    let wish = a_wish_with_a_photo(&invitation, true, true).await?;

    app.delete(at(&invitation, "/wishes/mine/media"))
        .from(&at(&invitation, "/"))
        .await
        .assert_redirect_back();

    disk.assert_exists(A_PHOTO_ON_DISK).await;

    app.delete(at(&invitation, "/wishes/mine/media"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .await
        .assert_redirect_back();

    let wish = Wish::find_or_fail(wish.id).await?;

    assert_eq!(wish.media_kind, None);
    assert_eq!(wish.media_path, None);
    disk.assert_missing(A_PHOTO_ON_DISK).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_wish_deletes_its_media(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let disk = storage::fake("local")?;

    let owner = User::find_or_fail(invitation.user_id).await?;
    let wish = a_wish_with_a_photo(&invitation, true, true).await?;

    app.delete(dashboard(&invitation, &format!("/wishes/{}", wish.id)))
        .acting_as(&owner)
        .await;

    assert!(Wish::find(wish.id).await?.is_none());
    disk.assert_missing(A_PHOTO_ON_DISK).await;

    Ok(())
}

#[laravel::test]
async fn private_media_is_never_public_even_when_approved(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    storage::fake("local")?;
    storage::put(A_PHOTO_ON_DISK, "a photo").await?;

    let owner = User::find_or_fail(invitation.user_id).await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .with_photo(A_PHOTO_ON_DISK)
        .with_approved_media()
        .with_private_media()
        .create()
        .await?;

    app.get(at(&invitation, &format!("/wishes/{}/media", wish.id)))
        .await
        .assert_not_found();
    app.get(dashboard(&invitation, &format!("/wishes/{}/media", wish.id)))
        .acting_as(&owner)
        .await
        .assert_ok();
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("approved_wishes.0.message", &wish.message)
        .equals("approved_wishes.0.media", json!(null));

    Ok(())
}

#[laravel::test]
async fn public_media_can_accompany_a_private_message(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    storage::fake("local")?;
    storage::put(A_PHOTO_ON_DISK, "a photo").await?;

    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo(A_PHOTO_ON_DISK)
        .with_approved_media()
        .with_private_message()
        .create()
        .await?;

    app.get(at(&invitation, &format!("/wishes/{}/media", wish.id)))
        .await
        .assert_ok();
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .has_count("approved_wishes", 1)
        .equals("approved_wishes.0.name", &wish.name)
        .equals("approved_wishes.0.message", json!(null))
        .equals("approved_wishes.0.media.kind", "photo");

    Ok(())
}

#[laravel::test]
async fn making_private_media_public_sends_it_for_approval(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    storage::fake("local")?;
    storage::put(A_PHOTO_ON_DISK, "a photo").await?;

    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo(A_PHOTO_ON_DISK)
        .with_approved_media()
        .with_private_media()
        .create()
        .await?;

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .form([("name", "Khalid"), ("message", "Edited"), ("media_is_public", "true")])
        .await
        .assert_redirect_back_without_errors();

    let wish = Wish::find_or_fail(wish.id).await?;

    assert!(wish.media_is_public);
    assert_eq!(wish.media_status, WishStatus::Pending);
    app.get(at(&invitation, &format!("/wishes/{}/media", wish.id)))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_refused_upload_changes_neither_the_attachment_nor_who_may_see_it(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let disk = storage::fake("local")?;
    storage::put(A_PHOTO_ON_DISK, "a photo").await?;

    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo(A_PHOTO_ON_DISK)
        .with_approved_media()
        .with_private_media()
        .create()
        .await?;

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .form([
            ("name", "Khalid"),
            ("message", "Edited"),
            ("media_kind", "photo"),
            ("media_is_public", "true"),
        ])
        .attach("media", Attachment::from_data("<script>alert(1)</script>", "photo.png"))
        .await
        .assert_redirect_back_with_errors(&["media"]);

    let unchanged = Wish::find_or_fail(wish.id).await?;
    assert!(!unchanged.media_is_public);
    assert_eq!(unchanged.media_status, WishStatus::Approved);
    assert_eq!(unchanged.message, wish.message);
    assert_eq!(unchanged.media_path.as_deref(), Some(A_PHOTO_ON_DISK));
    disk.assert_exists(A_PHOTO_ON_DISK).await;
    assert_eq!(stored_media().await?, vec![A_PHOTO_ON_DISK.to_string()]);

    Ok(())
}

/// Make the database refuse every change to a wish, as a full disk or a lost connection would.
async fn refuse_changes_to_wishes() -> laravel::Result<()> {
    laravel::db::query!(
        "CREATE TEMP TRIGGER refuse_wish_changes BEFORE UPDATE ON wishes BEGIN SELECT RAISE(ABORT, 'refused'); END"
    )
    .statement()
    .await?;
    laravel::db::query!(
        "CREATE TEMP TRIGGER refuse_wish_deletes BEFORE DELETE ON wishes BEGIN SELECT RAISE(ABORT, 'refused'); END"
    )
    .statement()
    .await?;

    Ok(())
}

#[laravel::test]
async fn an_attachment_survives_a_replacement_the_database_refused(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let disk = storage::fake("local")?;
    let wish = a_wish_with_a_photo(&invitation, true, true).await?;
    refuse_changes_to_wishes().await?;

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .form([("name", "Khalid"), ("message", "Edited"), ("media_kind", "photo")])
        .attach("media", a_photo())
        .await
        .assert_server_error();

    // The original stays, and the upload the wish never pointed to is gone.
    disk.assert_exists(A_PHOTO_ON_DISK).await;
    assert_eq!(stored_media().await?, vec![A_PHOTO_ON_DISK.to_string()]);

    Ok(())
}

#[laravel::test]
async fn an_attachment_survives_a_removal_the_database_refused(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let disk = storage::fake("local")?;
    let wish = a_wish_with_a_photo(&invitation, true, true).await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    refuse_changes_to_wishes().await?;

    app.delete(at(&invitation, "/wishes/mine/media"))
        .with_session(guest_session(&invitation, wish.id))
        .await
        .assert_server_error();
    app.delete(dashboard(&invitation, &format!("/wishes/{}", wish.id)))
        .acting_as(&owner)
        .await
        .assert_server_error();

    disk.assert_exists(A_PHOTO_ON_DISK).await;

    Ok(())
}
