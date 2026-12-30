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

fn with_its_own_domain() -> Application {
    app::testing::configure()
        .with_env("INVITATION_DOMAINS", "owies-israa.test=owies-israa")
        .create()
}

#[laravel::test(app = with_its_own_domain)]
async fn the_server_proxys_forwarded_host_names_the_invitation(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("owies-israa"))
        .create()
        .await?;

    // The router and the invitation's address agree on the forwarded host, so it is served, not sent on in a loop.
    app.get(at(&invitation, "/"))
        .header("x-forwarded-host", "owies-israa.test")
        .await
        .assert_inertia()
        .component("Invitation");

    Ok(())
}
