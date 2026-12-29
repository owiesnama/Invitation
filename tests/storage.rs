use app::models::{Invitation, User, Wish};
use app::testing::{at, dashboard};
use laravel::http::client::Attachment;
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
