use app::models::{Invitation, Wish};
use app::testing::at;
use laravel::testing::prelude::*;

const A_WISH: [(&str, &str); 2] = [("name", "Khalid"), ("message", "Mabrouk!")];

#[laravel::test]
async fn guests_behind_the_server_proxy_are_limited_separately(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    for _ in 0..7 {
        app.post(at(&invitation, "/wishes"))
            .from(&at(&invitation, "/"))
            .header("x-forwarded-for", "203.0.113.7")
            .form(A_WISH)
            .await;
    }

    assert_eq!(Wish::query().count().await?, 6);

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .header("x-forwarded-for", "198.51.100.9")
        .form(A_WISH)
        .await
        .assert_redirect_back_without_errors();

    assert_eq!(Wish::query().count().await?, 7);

    Ok(())
}
