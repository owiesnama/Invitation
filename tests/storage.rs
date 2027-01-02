use app::models::{Invitation, MediaKind, User, Wish};
use app::testing::{at, dashboard, update_for_guests};
use laravel::http::client::Attachment;
use laravel::model::update;
use laravel::storage;
use laravel::testing::prelude::*;

/// The app as production runs it with a bucket: files on `media`, the bucket first and the server's disk behind it.
fn on_the_bucket() -> Application {
    app::testing::configure().with_env("FILESYSTEM_DISK", "media").create()
}

#[laravel::test]
async fn files_on_the_server_are_copied_to_the_bucket_once(app: Application) -> laravel::Result<()> {
    let server = storage::fake("local")?;
    let bucket = storage::fake("s3")?;
    server.put("invitations/1/wishes/photo.png", "a photo").await?;
    server.put("share-cards/1/gold-0123.jpg", "a card").await?;
    bucket.put("share-cards/1/gold-0123.jpg", "a card").await?;

    app.command("storage:upload")
        .await
        .assert_successful()
        .assert_error_output_contains("Copied 1 of 2 files");

    bucket
        .assert_contents("invitations/1/wishes/photo.png", "a photo")
        .await;
    server.assert_exists("invitations/1/wishes/photo.png").await;

    app.command("storage:upload")
        .await
        .assert_successful()
        .assert_error_output_contains("Copied 0 of 2 files");

    Ok(())
}

/// A folder of its own for a test, empty.
fn folder(name: &str) -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!("invitation-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    folder
}

#[laravel::test]
async fn backups_keep_a_copy_of_the_bucket(app: Application) -> laravel::Result<()> {
    let bucket = storage::fake("s3")?;
    let copy = folder("bucket-copy");
    std::fs::create_dir_all(copy.join("invitations/9/wishes"))?;
    std::fs::write(copy.join("invitations/9/wishes/deleted.mp4"), "a deleted guest's video")?;
    bucket.put("invitations/1/wishes/video.mp4", "a video").await?;

    app.command(&format!("storage:download {}", copy.display()))
        .await
        .assert_successful()
        .assert_error_output_contains("Copied 1 of 1 files from the bucket, and removed 1");

    assert_eq!(
        std::fs::read_to_string(copy.join("invitations/1/wishes/video.mp4"))?,
        "a video"
    );
    assert!(!copy.join("invitations/9/wishes/deleted.mp4").exists());

    Ok(())
}

#[laravel::test]
async fn a_restored_folder_is_uploaded_without_stray_files(app: Application) -> laravel::Result<()> {
    let bucket = storage::fake("s3")?;
    let restored = folder("restored");
    std::fs::create_dir_all(restored.join("invitations/1"))?;
    std::fs::write(restored.join("invitations/1/photo-01.jpg"), "a photo")?;
    std::fs::write(restored.join("invitations/.DS_Store"), "")?;

    app.command(&format!("storage:upload --from={}", restored.display()))
        .await
        .assert_successful()
        .assert_error_output_contains("Copied 1 of 1 files");

    bucket.assert_contents("invitations/1/photo-01.jpg", "a photo").await;
    bucket.assert_missing("invitations/.DS_Store").await;

    Ok(())
}

#[laravel::test(app = on_the_bucket)]
async fn guests_files_from_before_the_bucket_are_still_served(app: Application) -> laravel::Result<()> {
    let server = storage::fake("local")?;
    let bucket = storage::fake("s3")?;
    let invitation = Invitation::factory().create().await?;
    let path = "invitations/1/wishes/photo.png";
    server.put(path, "a photo").await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo(path)
        .approved()
        .with_approved_media()
        .create()
        .await?;

    app.get(at(&invitation, &format!("/wishes/{}/media", wish.id)))
        .await
        .assert_ok()
        .assert_header("content-type", "image/png");

    // Copying is `storage:upload`'s: a read that copied up could race a delete and bring the file back.
    bucket.assert_missing(path).await;

    Ok(())
}

#[laravel::test(app = on_the_bucket)]
async fn new_files_go_to_the_bucket_and_deleting_reaches_both(app: Application) -> laravel::Result<()> {
    let server = storage::fake("local")?;
    let bucket = storage::fake("s3")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let old = format!("invitations/{}/wishes/photo.png", invitation.id);
    server.put(&old, "a photo").await?;

    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .attach("photo", Attachment::fake_image("us.png", 640, 480))
        .await
        .assert_redirect_back_without_errors();
    update_for_guests(&app, &invitation).await?;

    let photo = Invitation::find_or_fail(invitation.id)
        .await?
        .photo
        .expect("the photo is stored");
    bucket.assert_exists(&photo).await;
    server.assert_missing(&photo).await;

    app.delete(dashboard(&invitation, ""))
        .acting_as(&owner)
        .form([("slug", invitation.slug.as_str())])
        .await
        .assert_redirect();

    bucket.assert_missing(&photo).await;
    server.assert_missing(&old).await;

    Ok(())
}

#[laravel::test]
async fn measuring_fills_only_the_sizes_missing_and_lists_missing_files(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let mut invitation = Invitation::factory().create().await?;
    let photo = format!("invitations/{}/photo-ab12.jpg", invitation.id);
    storage::put(&photo, "a photo of the couple").await?;
    update!(invitation {
        photo: Some(photo.clone())
    })
    .await?;
    // The first wedding's early attachments are at the bucket's root.
    storage::put("wishes/early.png", "an early photo").await?;
    let early = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo("wishes/early.png")
        .approved()
        .with_approved_media()
        .create()
        .await?;
    let newer_path = "invitations/1/wishes/photo.png";
    storage::put(newer_path, "a guest's photo").await?;
    let newer = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo(newer_path)
        .create()
        .await?;
    let measured = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_media(MediaKind::Video, "wishes/measured.mp4", 12345)
        .create()
        .await?;
    let lost = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo("wishes/lost.png")
        .create()
        .await?;
    let invitation = Invitation::find_or_fail(invitation.id).await?;

    app.command("storage:measure")
        .await
        .assert_successful()
        .assert_error_output_contains("Measured 2 attachments and 1 photos")
        .assert_error_output_contains("1 files are missing")
        .assert_output_contains(&format!("wish {}", lost.id))
        .assert_output_contains("wishes/lost.png");

    let after = Wish::find_or_fail(early.id).await?;
    assert_eq!(after.media_bytes, Some("an early photo".len() as u64));
    // Nothing but the size is written: the wall's order and the media's links follow `updated_at`.
    assert_eq!(after.updated_at, early.updated_at);
    assert_eq!(after.media_path, early.media_path);
    assert_eq!((after.status, after.media_status), (early.status, early.media_status));
    let after = Wish::find_or_fail(newer.id).await?;
    assert_eq!(after.media_bytes, Some("a guest's photo".len() as u64));
    assert_eq!(after.updated_at, newer.updated_at);
    assert_eq!(Wish::find_or_fail(measured.id).await?.media_bytes, Some(12345));
    assert_eq!(Wish::find_or_fail(lost.id).await?.media_bytes, None);
    let measured_invitation = Invitation::find_or_fail(invitation.id).await?;
    assert_eq!(
        measured_invitation.photo_bytes,
        Some("a photo of the couple".len() as u64)
    );
    assert_eq!(measured_invitation.updated_at, invitation.updated_at);
    assert_eq!(measured_invitation.photo.as_deref(), Some(photo.as_str()));

    // Run again, it measures nothing more and still lists what is missing: the sizes it recorded show the disk is
    // the right one.
    app.command("storage:measure")
        .await
        .assert_successful()
        .assert_error_output_contains("Measured 0 attachments and 0 photos")
        .assert_error_output_contains("1 files are missing")
        .assert_output_contains("wishes/lost.png");
    assert_eq!(
        Wish::find_or_fail(early.id).await?.media_bytes,
        Some("an early photo".len() as u64)
    );

    Ok(())
}

#[laravel::test]
async fn measuring_fails_when_every_file_is_missing(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    for path in ["wishes/one.png", "wishes/two.png"] {
        Wish::factory()
            .for_(Wish::invitation, &invitation)
            .with_photo(path)
            .create()
            .await?;
    }

    app.command("storage:measure")
        .await
        .assert_failed()
        .assert_error_output_contains("Reading sizes from the `local` disk")
        .assert_error_output_contains("None of the 2 files is on the `local` disk");

    // Every row is looked for with --all, so it fails there too.
    app.command("storage:measure --all")
        .await
        .assert_failed()
        .assert_error_output_contains("None of the 2 files");

    // With nothing left to measure there is nothing to miss.
    laravel::db::query!("DELETE FROM wishes").statement().await?;
    app.command("storage:measure")
        .await
        .assert_successful()
        .assert_error_output_contains("Measured 0 attachments and 0 photos");

    Ok(())
}

#[laravel::test]
async fn measuring_fails_on_a_size_that_cant_be_read(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    storage::put("wishes/fine.png", "a photo").await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo("wishes/fine.png")
        .create()
        .await?;
    let unreadable = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo("../outside.png")
        .create()
        .await?;

    app.command("storage:measure")
        .await
        .assert_failed()
        .assert_error_output_contains("Measured 1 attachments")
        .assert_error_output_contains("1 sizes could not be read");
    assert_eq!(Wish::find_or_fail(unreadable.id).await?.media_bytes, None);

    Ok(())
}

#[laravel::test]
async fn measuring_everything_again_corrects_stale_sizes(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    storage::put("wishes/replaced.mp4", "a video replaced under the old release").await?;
    let stale = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_media(MediaKind::Video, "wishes/replaced.mp4", 3)
        .create()
        .await?;
    let lost = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_media(MediaKind::Photo, "wishes/lost.png", 99)
        .create()
        .await?;

    app.command("storage:measure")
        .await
        .assert_successful()
        .assert_error_output_contains("Measured 0 attachments");
    assert_eq!(Wish::find_or_fail(stale.id).await?.media_bytes, Some(3));

    app.command("storage:measure --all")
        .await
        .assert_successful()
        .assert_error_output_contains("Measured 1 attachments")
        .assert_output_contains("wishes/lost.png");
    let measured = Wish::find_or_fail(stale.id).await?;
    assert_eq!(
        measured.media_bytes,
        Some("a video replaced under the old release".len() as u64)
    );
    assert_eq!(measured.updated_at, stale.updated_at);
    assert_eq!(Wish::find_or_fail(lost.id).await?.media_bytes, Some(99));

    Ok(())
}
