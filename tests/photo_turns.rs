//! Its own test binary: it holds the one turn to decode photos, which every other photo test in a binary shares.

use std::time::{Duration, Instant};

use app::models::{Invitation, User};
use app::support::photos::Photo;
use app::testing::{at, dashboard};
use laravel::http::client::Attachment;
use laravel::rate_limit::{self, Limit};
use laravel::storage;
use laravel::testing::prelude::*;

/// The tests here share the one turn, so they take it in turn.
static ONE_AT_A_TIME: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A photo waits no time at all for its turn here, so the test needn't wait ten seconds.
fn without_waiting() -> Application {
    app::testing::configure()
        .with_env("PHOTO_DECODING_WAIT_SECONDS", "0")
        .create()
}

#[laravel::test(app = without_waiting)]
async fn a_photo_that_waits_too_long_for_its_turn_is_refused_as_busy(app: Application) -> laravel::Result<()> {
    let _one_at_a_time = ONE_AT_A_TIME.lock().await;
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    // One upload left this hour, which a refusal as busy doesn't spend.
    let uploads = format!("wish-media:{}:127.0.0.1", invitation.id);
    for _ in 0..29 {
        rate_limit::hit(&uploads, Limit::per_hour(30)).await?;
    }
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

    // Once the turn is free, the same photo is taken with the upload left.
    drop(turn);
    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!"), ("media_kind", "photo")])
        .attach("media", Attachment::fake_image("photo.png", 32, 32))
        .await
        .assert_redirect_back_without_errors();

    Ok(())
}

#[laravel::test(app = without_waiting)]
async fn a_photo_given_up_on_keeps_its_turn_until_its_decoding_is_done(_app: Application) -> laravel::Result<()> {
    let _one_at_a_time = ONE_AT_A_TIME.lock().await;
    let mut large = Vec::new();
    image::RgbImage::from_fn(4000, 3000, |x, y| [(x % 256) as u8, (y % 256) as u8, 90].into())
        .write_to(&mut std::io::Cursor::new(&mut large), image::ImageFormat::Png)
        .expect("a PNG is written");
    let turn = Photo::take_turn().await?.expect("nothing else is decoding");

    // As when the guest leaves mid-upload: the request stops waiting, the decoding goes on.
    let given_up = tokio::time::timeout(Duration::from_millis(1), Photo::decode(turn, large)).await;
    assert!(given_up.is_err(), "the decoding was still going");
    assert!(
        Photo::take_turn().await?.is_none(),
        "the turn went before the decoding was done"
    );

    let started = Instant::now();
    loop {
        if Photo::take_turn().await?.is_some() {
            break;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "the turn never came back");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    Ok(())
}
