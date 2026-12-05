use app::models::{Wish, WishStatus};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_invitation_renders_with_the_wedding_details(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Invitation")
        .equals("wedding.groom.en", "Owies")
        .equals("wedding.bride.en", "Israa")
        .has("wedding.events.0.place")
        .has_count("wall", 0)
        .equals("mine", json!(null));
}

#[laravel::test]
async fn only_approved_wishes_reach_the_wall(app: Application) -> laravel::Result<()> {
    let approved = Wish::factory().approved().create().await?;
    Wish::factory().create().await?;

    app.get("/")
        .await
        .assert_inertia()
        .has_count("wall", 1)
        .equals("wall.0.name", &approved.name)
        .missing("wall.0.id")
        .missing("wall.0.status");

    Ok(())
}

#[laravel::test]
async fn a_guest_wish_waits_for_approval(app: Application) -> laravel::Result<()> {
    app.post("/wishes")
        .from("/")
        .form([("name", "Khalid"), ("message", "Mabrouk!")])
        .await
        .assert_redirect_back_without_errors();

    let wish = Wish::query().first().await?.expect("the wish was stored");

    assert_eq!(wish.name, "Khalid");
    assert_eq!(wish.status, WishStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn a_guest_sees_the_status_of_their_own_wish(app: Application) -> laravel::Result<()> {
    let wish = Wish::factory().create().await?;

    app.get("/")
        .with_session(json!({ "wish_id": wish.id }))
        .await
        .assert_inertia()
        .equals("mine.name", &wish.name)
        .equals("mine.status", "pending")
        .has_count("wall", 0);

    Ok(())
}

#[laravel::test]
async fn editing_a_wish_sends_it_back_for_approval(app: Application) -> laravel::Result<()> {
    let wish = Wish::factory().approved().create().await?;

    app.post("/wishes")
        .from("/")
        .with_session(json!({ "wish_id": wish.id }))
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
async fn a_wish_needs_a_name_and_a_short_message(app: Application) -> laravel::Result<()> {
    let long_message = "x".repeat(601);

    app.post("/wishes")
        .from("/")
        .form([("name", ""), ("message", long_message.as_str())])
        .await
        .assert_redirect_back_with_errors(&["name", "message"]);

    assert_eq!(Wish::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_guest_cannot_flood_the_wall(app: Application) -> laravel::Result<()> {
    for _ in 0..6 {
        app.post("/wishes")
            .from("/")
            .form([("name", "Khalid"), ("message", "Mabrouk!")])
            .await
            .assert_redirect_back_without_errors();
    }

    app.post("/wishes")
        .from("/")
        .form([("name", "Khalid"), ("message", "Mabrouk!")])
        .await
        .assert_redirect_back_with_errors(&["message"]);

    Ok(())
}

#[laravel::test]
async fn a_saved_wish_is_confirmed_to_the_guest(app: Application) {
    app.post("/wishes")
        .from("/")
        .form([("name", "Khalid"), ("message", "Mabrouk!")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("wish", "sent")
        .equals("status", json!(null))
        .equals("mine.status", "pending");
}

#[laravel::test]
async fn an_expired_form_is_not_saved_and_says_so(app: Application) -> laravel::Result<()> {
    let expired = app
        .post("/wishes")
        .from("/")
        .header("x-inertia", "true")
        .header("sec-fetch-site", "cross-site")
        .form([("name", "Khalid"), ("message", "Mabrouk!")])
        .await;

    expired.assert_redirect_back().assert_session_has("status", "expired");

    assert_eq!(Wish::query().count().await?, 0);

    app.get("/")
        .with_cookies_from(&expired)
        .await
        .assert_inertia()
        .equals("status", "expired")
        .missing_flash("wish")
        .equals("mine", json!(null));

    Ok(())
}
