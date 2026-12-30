use app::models::{Invitation, InvitationStatus, User};
use app::testing::{at, dashboard};
use laravel::storage;
use laravel::testing::prelude::*;

async fn owner_of(invitation: &Invitation) -> laravel::Result<User> {
    Ok(User::find(invitation.user_id)
        .await?
        .expect("the invitation has an owner"))
}

#[laravel::test]
async fn the_owner_shares_a_published_invitations_address(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("sara-and-omar"))
        .create()
        .await?;
    let title = invitation.wedding().link_preview().title;

    app.get(dashboard(&invitation, ""))
        .acting_as(&owner_of(&invitation).await?)
        .await
        .assert_inertia()
        .equals("share.url", "http://sara-and-omar.localhost:8000")
        .equals("share.message", format!("{title}\nhttp://sara-and-omar.localhost:8000"));

    Ok(())
}

#[laravel::test]
async fn nothing_is_offered_for_sharing_while_guests_cant_open_it(app: Application) -> laravel::Result<()> {
    for status in [
        InvitationStatus::Draft,
        InvitationStatus::Unpublished,
        InvitationStatus::Archived,
    ] {
        let invitation = Invitation::factory()
            .state(move |invitation, _| invitation.status(status))
            .create()
            .await?;

        app.get(dashboard(&invitation, ""))
            .acting_as(&owner_of(&invitation).await?)
            .await
            .assert_inertia()
            .equals("share", json!(null));
    }

    Ok(())
}

#[laravel::test]
async fn the_link_preview_follows_the_invitation_to_its_new_address(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("before-the-move"))
        .create()
        .await?;
    let owner = owner_of(&invitation).await?;

    app.patch(dashboard(&invitation, "/slug"))
        .acting_as(&owner)
        .form([("slug", "after-the-move")])
        .await
        .assert_redirect();
    let moved = Invitation::find_by_slug("after-the-move")
        .await?
        .expect("the invitation moved");

    // Crawlers that saw the old link are sent on, and the page they find names its new address.
    app.get(at(&invitation, "/")).await.assert_redirect_to(at(&moved, "/"));
    app.get(at(&moved, "/"))
        .await
        .assert_see(r#"<meta property="og:url" content="http://after-the-move.localhost:8000">"#)
        .assert_see(r#"<meta property="og:image" content="http://after-the-move.localhost:8000/og-card.jpg?v="#)
        .assert_dont_see("before-the-move");
    app.get(at(&moved, "/og-card.jpg"))
        .await
        .assert_ok()
        .assert_header("content-type", "image/jpeg");
    app.get(dashboard(&moved, ""))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("share.url", "http://after-the-move.localhost:8000");

    Ok(())
}

#[laravel::test]
async fn a_hidden_invitation_gives_link_previews_nothing(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.status(InvitationStatus::Draft))
        .create()
        .await?;

    app.get(at(&invitation, "/"))
        .await
        .assert_not_found()
        .assert_dont_see("og:image");
    app.get(at(&invitation, "/og-card.jpg")).await.assert_not_found();

    Ok(())
}
