//! Its own test binary: it makes every media check fail, which would break the other checks' tests.

use app::models::Invitation;
use app::support::media;
use app::testing::{Logged, WebM, at};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn a_check_that_fails_still_stores_the_upload(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());
    let invitation = Invitation::factory().create().await?;
    media::fail_every_check(true);

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!"), ("media_kind", "audio")])
        .attach("media", Attachment::from_data(WebM::voice_note().bytes(), "note.webm"))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors", json!({}));
    media::fail_every_check(false);

    let wish = invitation.wishes().first().await?.expect("the wish was stored");
    assert!(wish.media_path.is_some());
    let lines = logged.lines();
    assert!(
        lines.iter().any(
            |line| line.starts_with("Media check failed on a voice note (video/webm,")
                && line.contains("checks are made to fail")
        ),
        "{lines:?}"
    );

    Ok(())
}
