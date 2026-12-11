use app::models::{Wish, WishStatus};
use laravel::testing::prelude::*;

const KHALIDS_WISH: [(&str, &str); 2] = [("name", "Khalid"), ("message", "Mabrouk!")];

#[laravel::test]
async fn the_invitation_renders_with_the_wedding_details(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Invitation")
        .equals("wedding.groom.en", "Owies")
        .equals("wedding.bride.en", "Israa")
        .has("wedding.agenda.0.place")
        .has_count("approved_wishes", 0)
        .equals("own_wish", json!(null));
}

#[laravel::test]
async fn only_approved_wishes_appear_on_the_invitation(app: Application) -> laravel::Result<()> {
    let approved = Wish::factory().approved().create().await?;
    Wish::factory().create().await?;

    app.get("/")
        .await
        .assert_inertia()
        .has_count("approved_wishes", 1)
        .equals("approved_wishes.0.name", &approved.name)
        .missing("approved_wishes.0.id")
        .missing("approved_wishes.0.status");

    Ok(())
}

#[laravel::test]
async fn an_anonymous_guest_can_send_a_wish(app: Application) -> laravel::Result<()> {
    let sent = app.post("/wishes").from("/").form(KHALIDS_WISH).await;

    sent.assert_redirect_back_without_errors().assert_guest();

    let wish = Wish::query().first().await?.expect("the wish was stored");

    assert_eq!(wish.name, "Khalid");
    assert_eq!(wish.status, WishStatus::Pending);
    sent.assert_session_has("guest_wish_id", wish.id);

    Ok(())
}

#[laravel::test]
async fn a_guest_sees_the_status_of_their_own_wish(app: Application) -> laravel::Result<()> {
    let wish = Wish::factory().create().await?;

    app.get("/")
        .with_session(json!({ "guest_wish_id": wish.id }))
        .await
        .assert_inertia()
        .equals("own_wish.name", &wish.name)
        .equals("own_wish.status", "pending")
        .has_count("approved_wishes", 0);

    Ok(())
}

#[laravel::test]
async fn a_session_keeps_a_single_wish(app: Application) -> laravel::Result<()> {
    let wish = Wish::factory().approved().create().await?;

    app.post("/wishes")
        .from("/")
        .with_session(json!({ "guest_wish_id": wish.id }))
        .form([("name", "Khalid"), ("message", "A second wish")])
        .await
        .assert_redirect_back_with_errors(&["wish"]);

    let wishes = Wish::all().await?;

    assert_eq!(wishes.len(), 1);
    assert_eq!(wishes[0].message, wish.message);
    assert_eq!(wishes[0].status, WishStatus::Approved);

    Ok(())
}

#[laravel::test]
async fn editing_a_wish_from_the_same_session_sends_it_back_for_review(app: Application) -> laravel::Result<()> {
    let wish = Wish::factory().approved().create().await?;

    app.patch("/wishes/mine")
        .from("/")
        .with_session(json!({ "guest_wish_id": wish.id }))
        .form([("name", "Khalid"), ("message", "Edited")])
        .await
        .assert_redirect_back_without_errors();

    let wishes = Wish::all().await?;

    assert_eq!(wishes.len(), 1);
    assert_eq!(wishes[0].message, "Edited");
    assert_eq!(wishes[0].status, WishStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn another_or_expired_session_cannot_edit_a_wish(app: Application) -> laravel::Result<()> {
    let wish = Wish::factory().approved().create().await?;
    let id = wish.id.to_string();

    app.patch("/wishes/mine")
        .from("/")
        .form([("id", id.as_str()), ("name", "Khalid"), ("message", "Edited")])
        .await
        .assert_redirect_back_with_errors(&["wish"]);

    let wishes = Wish::all().await?;

    assert_eq!(wishes.len(), 1);
    assert_eq!(wishes[0].message, wish.message);
    assert_eq!(wishes[0].status, WishStatus::Approved);

    Ok(())
}

#[laravel::test]
async fn the_wish_to_edit_comes_from_the_session_not_the_request(app: Application) -> laravel::Result<()> {
    let own = Wish::factory().create().await?;
    let someone_elses = Wish::factory().approved().create().await?;
    let id = someone_elses.id.to_string();

    app.patch("/wishes/mine")
        .from("/")
        .with_session(json!({ "guest_wish_id": own.id }))
        .form([("id", id.as_str()), ("name", "Khalid"), ("message", "Edited")])
        .await
        .assert_redirect_back_without_errors();

    assert_eq!(Wish::find_or_fail(own.id).await?.message, "Edited");
    assert_eq!(
        Wish::find_or_fail(someone_elses.id).await?.message,
        someone_elses.message
    );
    assert_eq!(Wish::find_or_fail(someone_elses.id).await?.status, WishStatus::Approved);

    Ok(())
}

#[laravel::test]
async fn a_wish_needs_a_name_and_a_short_message(app: Application) -> laravel::Result<()> {
    let long_message = "x".repeat(601);
    let wish = Wish::factory().create().await?;

    app.post("/wishes")
        .from("/")
        .form([("name", ""), ("message", long_message.as_str())])
        .await
        .assert_redirect_back_with_errors(&["name", "message"]);

    app.patch("/wishes/mine")
        .from("/")
        .with_session(json!({ "guest_wish_id": wish.id }))
        .form([("name", ""), ("message", long_message.as_str())])
        .await
        .assert_redirect_back_with_errors(&["name", "message"]);

    assert_eq!(Wish::all().await?.len(), 1);
    assert_eq!(Wish::find_or_fail(wish.id).await?.message, wish.message);

    Ok(())
}

#[laravel::test]
async fn a_guest_cannot_flood_the_invitation_with_attempts(app: Application) -> laravel::Result<()> {
    let wish = Wish::factory().create().await?;

    for _ in 0..6 {
        app.patch("/wishes/mine")
            .from("/")
            .with_session(json!({ "guest_wish_id": wish.id }))
            .form(KHALIDS_WISH)
            .await
            .assert_redirect_back_without_errors();
    }

    app.patch("/wishes/mine")
        .from("/")
        .with_session(json!({ "guest_wish_id": wish.id }))
        .form([("name", "Khalid"), ("message", "One too many")])
        .await
        .assert_redirect_back_with_errors(&["wish"]);

    app.post("/wishes")
        .from("/")
        .form(KHALIDS_WISH)
        .await
        .assert_redirect_back_with_errors(&["wish"]);

    assert_eq!(Wish::all().await?.len(), 1);
    assert_eq!(Wish::find_or_fail(wish.id).await?.message, "Mabrouk!");

    Ok(())
}

#[laravel::test]
async fn a_sent_wish_is_confirmed_to_the_guest(app: Application) {
    app.post("/wishes")
        .from("/")
        .form(KHALIDS_WISH)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("wish", "sent")
        .equals("status", json!(null))
        .equals("own_wish.status", "pending");
}

#[laravel::test]
async fn saved_changes_are_confirmed_to_the_guest(app: Application) -> laravel::Result<()> {
    let wish = Wish::factory().approved().create().await?;

    app.patch("/wishes/mine")
        .from("/")
        .with_session(json!({ "guest_wish_id": wish.id }))
        .form(KHALIDS_WISH)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("wish", "updated")
        .equals("own_wish.message", "Mabrouk!")
        .equals("own_wish.status", "pending");

    Ok(())
}

#[laravel::test]
async fn a_refused_wish_is_never_confirmed(app: Application) -> laravel::Result<()> {
    let wish = Wish::factory().create().await?;

    app.post("/wishes")
        .from("/")
        .with_session(json!({ "guest_wish_id": wish.id }))
        .form(KHALIDS_WISH)
        .follow_redirects()
        .await
        .assert_inertia()
        .missing_flash("wish")
        .equals("errors.wish", "already_sent");

    app.patch("/wishes/mine")
        .from("/")
        .form(KHALIDS_WISH)
        .follow_redirects()
        .await
        .assert_inertia()
        .missing_flash("wish")
        .equals("errors.wish", "not_editable")
        .equals("own_wish", json!(null));

    Ok(())
}

#[laravel::test]
async fn an_expired_form_is_not_saved_and_says_so(app: Application) -> laravel::Result<()> {
    let expired = app
        .post("/wishes")
        .from("/")
        .header("x-inertia", "true")
        .header("sec-fetch-site", "cross-site")
        .form(KHALIDS_WISH)
        .await;

    expired.assert_redirect_back().assert_session_has("status", "expired");

    assert_eq!(Wish::query().count().await?, 0);

    app.get("/")
        .with_cookies_from(&expired)
        .await
        .assert_inertia()
        .equals("status", "expired")
        .missing_flash("wish")
        .equals("own_wish", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_invitation_carries_its_link_preview_card(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see(r#"<meta property="og:title" content="دعوة زفاف أويس وإسراء">"#)
        .assert_see(r#"<meta property="og:image" content="http://localhost:8000/og-card.jpg?v="#)
        .assert_see(r#"<meta name="twitter:card" content="summary_large_image">"#)
        .assert_see(r#"<link rel="icon" href="/favicon.svg" type="image/svg+xml">"#)
        .assert_dont_see("noindex");
}

#[laravel::test]
async fn a_wish_is_public_unless_its_guest_keeps_it_private(app: Application) -> laravel::Result<()> {
    app.post("/wishes").from("/").form(KHALIDS_WISH).await;

    let public = Wish::query().first().await?.expect("the wish was stored");

    assert!(public.message_is_public);
    assert!(public.media_is_public);

    app.patch("/wishes/mine")
        .from("/")
        .with_session(json!({ "guest_wish_id": public.id }))
        .form([
            ("name", "Khalid"),
            ("message", "Just for you two"),
            ("message_is_public", "false"),
            ("media_is_public", "false"),
        ])
        .await
        .assert_redirect_back_without_errors();

    let private = Wish::find_or_fail(public.id).await?;

    assert!(!private.message_is_public);
    assert!(!private.media_is_public);

    Ok(())
}

#[laravel::test]
async fn a_private_message_never_appears_on_the_invitation(app: Application) -> laravel::Result<()> {
    let wish = Wish::factory().approved().with_private_message().create().await?;

    app.get("/").await.assert_inertia().has_count("approved_wishes", 0);

    app.get("/")
        .with_session(json!({ "guest_wish_id": wish.id }))
        .await
        .assert_inertia()
        .has_count("approved_wishes", 0)
        .equals("own_wish.message", &wish.message)
        .equals("own_wish.message_is_public", false);

    Ok(())
}
