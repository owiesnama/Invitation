use std::time::{Duration, SystemTime};

use app::models::{Invitation, MediaKind, User, Wish};
use app::support::orphans;
use app::support::share_card::ShareCard;
use app::testing::{Logged, dashboard};
use laravel::model::update;
use laravel::storage::{self, FakeDisk};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn signed_in(app: &Application, user: &User) -> TestResponse {
    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    response.assert_authenticated_as(user);

    response
}

/// Stores a file last changed a month ago, old enough for prune to move.
async fn stored(disk: &FakeDisk, path: &str) -> laravel::Result<()> {
    disk.put(path, format!("the file at {path}")).await?;
    let file = disk.path(path)?.expect("a fake disk is local");
    std::fs::File::options()
        .write(true)
        .open(file)?
        .set_modified(SystemTime::now() - Duration::from_secs(30 * 24 * 60 * 60))?;

    Ok(())
}

/// An invitation's attachment, photo and share card, each in use: the wish names the attachment, the invitation its
/// photo, and the card is the one it shows.
async fn with_files(disk: &FakeDisk, invitation: &mut Invitation) -> laravel::Result<Vec<String>> {
    let id = invitation.id;
    let attachment = format!("invitations/{id}/wishes/photo.png");
    let photo = format!("invitations/{id}/photo-01.jpg");
    let paths = vec![
        attachment.clone(),
        photo.clone(),
        ShareCard::current(invitation).await?.path(),
    ];
    for path in &paths {
        stored(disk, path).await?;
    }
    Wish::factory()
        .for_(Wish::invitation, &*invitation)
        .state(move |wish, _| {
            wish.media_kind(Some(MediaKind::Photo))
                .media_path(Some(attachment.clone()))
        })
        .create()
        .await?;
    update!(invitation { photo: Some(photo) }).await?;

    Ok(paths)
}

fn quarantined(path: &str) -> String {
    format!("{}/{}/{path}", orphans::QUARANTINE, laravel::time::today())
}

fn stopped_lines(logged: &Logged) -> Vec<String> {
    logged
        .lines()
        .into_iter()
        .filter(|line| line.starts_with("Deleting the files of deleted invitations stopped"))
        .collect()
}

#[laravel::test]
async fn an_invitation_whose_files_outlast_the_bound_is_deleted_and_prune_takes_the_rest(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let mut invitation = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let left = with_files(&disk, &mut invitation).await?;
    // An attachment from before invitations had folders, which prune never looks at, goes before the bound can stop.
    stored(&disk, "wishes/legacy.png").await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo("wishes/legacy.png")
        .create()
        .await?;
    let mut kept = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let kept_files = with_files(&disk, &mut kept).await?;
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());

    // Past the attachments outside the folders, before the invitation's folders.
    let stalling = Invitation::stall_file_deletes(1);
    app.delete(dashboard(&invitation, ""))
        .acting_as(&owner)
        .form([("slug", invitation.slug.as_str())])
        .await
        .assert_redirect_to(dashboard(&kept, "/overview"));
    drop(stalling);

    assert!(Invitation::find(invitation.id).await?.is_none());
    assert!(invitation.wishes().first().await?.is_none());
    disk.assert_missing("wishes/legacy.png").await;
    for path in &left {
        disk.assert_exists(path).await;
    }
    assert_eq!(
        stopped_lines(&logged),
        [format!(
            "Deleting the files of deleted invitations stopped after 100ms; the next `storage:prune --move` quarantines what is left of invitations [{}].",
            invitation.id
        )]
    );

    app.command("storage:prune --move")
        .await
        .assert_successful()
        .assert_error_output_contains("Quarantined 3 files");
    for path in &left {
        disk.assert_missing(path).await;
        disk.assert_exists(&quarantined(path)).await;
    }
    for path in &kept_files {
        disk.assert_exists(path).await;
    }

    Ok(())
}

#[laravel::test]
async fn an_account_with_more_files_than_the_bound_allows_leaves_the_rest_to_prune(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let mut invitations = Vec::new();
    for _ in 0..3 {
        let mut invitation = Invitation::factory().for_(Invitation::user, &user).create().await?;
        let files = with_files(&disk, &mut invitation).await?;
        invitations.push((invitation, files));
    }
    let mut theirs = Invitation::factory().create().await?;
    let their_files = with_files(&disk, &mut theirs).await?;
    let session = signed_in(&app, &user).await;
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());

    // Within one bound for the whole account: the first invitation's folders go, then the time runs out.
    let stalling = Invitation::stall_file_deletes(2);
    app.delete("/account")
        .with_cookies_from(&session)
        .from("/account")
        .form([("password", "password"), ("email", user.email.as_str())])
        .await
        .assert_redirect_to("/")
        .assert_session_has("status", "account-deleted");
    drop(stalling);

    assert!(User::find(user.id).await?.is_none());
    for (invitation, _) in &invitations {
        assert!(Invitation::find(invitation.id).await?.is_none());
    }
    let [(_, gone), rest @ ..] = invitations.as_slice() else {
        unreachable!("three invitations were made");
    };
    for path in gone {
        disk.assert_missing(path).await;
    }
    for (_, files) in rest {
        for path in files {
            disk.assert_exists(path).await;
        }
    }
    let lines = stopped_lines(&logged);
    let left: Vec<u64> = rest.iter().map(|(invitation, _)| invitation.id).collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].ends_with(&format!("what is left of invitations {left:?}.")),
        "{lines:?}"
    );

    app.command("storage:prune --move")
        .await
        .assert_successful()
        .assert_error_output_contains("Quarantined 6 files");
    for (_, files) in rest {
        for path in files {
            disk.assert_exists(&quarantined(path)).await;
        }
    }
    for path in &their_files {
        disk.assert_exists(path).await;
    }

    Ok(())
}

#[laravel::test]
async fn an_account_within_the_bound_loses_every_file_at_once(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let mut files = Vec::new();
    for _ in 0..3 {
        let mut invitation = Invitation::factory().for_(Invitation::user, &user).create().await?;
        files.extend(with_files(&disk, &mut invitation).await?);
    }
    let session = signed_in(&app, &user).await;
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());

    app.delete("/account")
        .with_cookies_from(&session)
        .from("/account")
        .form([("password", "password"), ("email", user.email.as_str())])
        .await
        .assert_redirect_to("/");

    for path in &files {
        disk.assert_missing(path).await;
    }
    assert!(stopped_lines(&logged).is_empty());

    Ok(())
}

#[laravel::test]
async fn attachments_outside_the_folders_left_by_the_bound_are_logged_by_path(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let mut invitation = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let left = with_files(&disk, &mut invitation).await?;
    stored(&disk, "wishes/legacy.png").await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo("wishes/legacy.png")
        .create()
        .await?;
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());

    let stalling = Invitation::stall_file_deletes(0);
    app.delete(dashboard(&invitation, ""))
        .acting_as(&owner)
        .form([("slug", invitation.slug.as_str())])
        .await
        .assert_redirect_to("/dashboard");
    drop(stalling);

    assert!(Invitation::find(invitation.id).await?.is_none());
    disk.assert_exists("wishes/legacy.png").await;
    for path in &left {
        disk.assert_exists(path).await;
    }
    let lines = logged.lines();
    assert!(lines.contains(&"The attachment `wishes/legacy.png` of a deleted invitation was not deleted within 100ms; prune never looks there, so delete it by hand.".to_string()), "{lines:?}");
    assert_eq!(stopped_lines(&logged).len(), 1);

    Ok(())
}

#[laravel::test]
async fn an_attachment_outside_the_folders_that_fails_is_logged_by_path(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let mut invitation = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let files = with_files(&disk, &mut invitation).await?;
    // A folder where the attachment should be, which deleting a file can't remove.
    stored(&disk, "wishes/legacy.png/inside.png").await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo("wishes/legacy.png")
        .create()
        .await?;
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());

    app.delete(dashboard(&invitation, ""))
        .acting_as(&owner)
        .form([("slug", invitation.slug.as_str())])
        .await
        .assert_redirect_to("/dashboard");

    assert!(Invitation::find(invitation.id).await?.is_none());
    for path in &files {
        disk.assert_missing(path).await;
    }
    let lines = logged.lines();
    assert!(
        lines.iter().any(|line| line
            .starts_with("The attachment `wishes/legacy.png` of a deleted invitation could not be deleted (")
            && line.ends_with("prune never looks there, so delete it by hand.")),
        "{lines:?}"
    );
    assert!(stopped_lines(&logged).is_empty());

    Ok(())
}

#[laravel::test]
async fn a_folder_that_fails_is_logged_and_the_next_invitation_still_goes(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let failing = Invitation::factory().for_(Invitation::user, &user).create().await?;
    // A file where the invitation's folder should be, which deleting a folder can't remove.
    stored(&disk, &format!("invitations/{}", failing.id)).await?;
    let mut next = Invitation::factory().for_(Invitation::user, &user).create().await?;
    let files = with_files(&disk, &mut next).await?;
    let session = signed_in(&app, &user).await;
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());

    app.delete("/account")
        .with_cookies_from(&session)
        .from("/account")
        .form([("password", "password"), ("email", user.email.as_str())])
        .await
        .assert_redirect_to("/");

    assert!(User::find(user.id).await?.is_none());
    for path in &files {
        disk.assert_missing(path).await;
    }
    let lines = logged.lines();
    let folder = format!(
        "The folder `invitations/{}` of a deleted invitation could not be deleted (",
        failing.id
    );
    assert!(lines.iter().any(|line| line.starts_with(&folder)), "{lines:?}");
    assert!(stopped_lines(&logged).is_empty());

    Ok(())
}
