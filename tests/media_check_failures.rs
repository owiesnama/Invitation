//! Its own test binary: it makes every media check fail, which would break the other checks' tests.

use std::sync::{Arc, Mutex};

use app::models::Invitation;
use app::support::media;
use app::testing::{WebM, at};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

/// The messages logged on this thread; see `tests/media_checks.rs`.
#[derive(Clone, Default)]
struct Logged(Arc<Mutex<Vec<String>>>);

struct Message<'a>(&'a mut String);

impl Visit for Message<'_> {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            self.0.push_str(&format!("{value:?}"));
        }
    }
}

impl Subscriber for Logged {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut message = String::new();
        event.record(&mut Message(&mut message));
        self.0.lock().expect("the log is writable").push(message);
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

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
    let lines = logged.0.lock().expect("the log is readable").clone();
    assert!(
        lines.iter().any(
            |line| line.starts_with("Media check failed on a voice note (video/webm,")
                && line.contains("checks are made to fail")
        ),
        "{lines:?}"
    );

    Ok(())
}
