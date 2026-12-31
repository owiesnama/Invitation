//! Its own test binary: it holds the one turn to decode photos, which every other photo test in a binary shares.

use app::models::{Invitation, User};
use app::support::photos::Photo;
use app::testing::{at, dashboard};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

/// A photo waits no time at all for its turn here, so the test needn't wait ten seconds.
fn without_waiting() -> Application {
    app::testing::configure()
        .with_env("PHOTO_DECODING_WAIT_SECONDS", "0")
        .create()
}

#[laravel::test(app = without_waiting)]
async fn a_photo_that_waits_too_long_for_its_turn_is_refused_as_busy(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let turn = Photo::take_turn().await?.expect("nothing else is decoding");

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!"), ("media_kind", "photo")])
        .attach("media", Attachment::fake_image("photo.png", 32, 32))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.media", "busy");
    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .attach("photo", Attachment::fake_image("us.png", 32, 32))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.photo", "busy");
    assert_eq!(invitation.wishes().count().await?, 0);

    // Once the turn is free, the same photo is taken.
    drop(turn);
    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!"), ("media_kind", "photo")])
        .attach("media", Attachment::fake_image("photo.png", 32, 32))
        .await
        .assert_redirect_back_without_errors();

    Ok(())
}
