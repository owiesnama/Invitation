use app::models::{Wish, WishStatus};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_invitation_renders(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_view_is("invitation")
        .assert_see("wish-form");
}

#[laravel::test]
async fn only_approved_wishes_reach_the_wall(app: Application) -> laravel::Result<()> {
    let approved = Wish::factory().approved().create().await?;
    let pending = Wish::factory().create().await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_view_has("wall.0.name", &approved.name)
        .assert_view_where("wall", |wall: Vec<serde_json::Value>| wall.len() == 1)
        .assert_dont_see(&pending.message);

    Ok(())
}

#[laravel::test]
async fn a_guest_wish_waits_for_approval(app: Application) -> laravel::Result<()> {
    app.post("/wishes")
        .json(json!({ "name": "Khalid", "message": "Mabrouk!" }))
        .await
        .assert_ok()
        .assert_json(json!({ "status": "pending" }));

    let wish = Wish::query().first().await?.expect("the wish was stored");

    assert_eq!(wish.name, "Khalid");
    assert_eq!(wish.status, WishStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn editing_a_wish_sends_it_back_for_approval(app: Application) -> laravel::Result<()> {
    let wish = Wish::factory().approved().create().await?;

    app.post("/wishes")
        .with_session(json!({ "wish_id": wish.id }))
        .json(json!({ "name": "Khalid", "message": "Edited" }))
        .await
        .assert_ok();

    let wishes = Wish::all().await?;

    assert_eq!(wishes.len(), 1);
    assert_eq!(wishes[0].message, "Edited");
    assert_eq!(wishes[0].status, WishStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn a_wish_needs_a_name_and_a_short_message(app: Application) -> laravel::Result<()> {
    app.post("/wishes")
        .json(json!({ "name": "", "message": "x".repeat(601) }))
        .await
        .assert_unprocessable();

    assert_eq!(Wish::query().count().await?, 0);

    Ok(())
}
