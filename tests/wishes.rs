use app::http::handlers::wishes::own_wish_key;
use app::models::{Invitation, Wish, WishStatus};
use app::testing::{at, guest_session};
use laravel::testing::prelude::*;

const KHALIDS_WISH: [(&str, &str); 2] = [("name", "Khalid"), ("message", "Mabrouk!")];

#[laravel::test]
async fn the_invitation_renders_with_the_wedding_details(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    app.get(at(&invitation, "/"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Invitation")
        .equals("wedding.groom.en", "Groom's name")
        .equals("wedding.bride.en", "Bride's name")
        .has("wedding.agenda.0.place")
        .has_count("approved_wishes", 0)
        .equals("own_wish", json!(null));

    Ok(())
}

#[laravel::test]
async fn only_approved_wishes_appear_on_the_invitation(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let approved = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .create()
        .await?;
    Wish::factory().for_(Wish::invitation, &invitation).create().await?;

    app.get(at(&invitation, "/"))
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
    let invitation = Invitation::factory().create().await?;
    let sent = app
        .post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form(KHALIDS_WISH)
        .await;

    sent.assert_redirect_back_without_errors().assert_guest();

    let wish = Wish::query().first().await?.expect("the wish was stored");

    assert_eq!(wish.name, "Khalid");
    assert_eq!(wish.status, WishStatus::Pending);
    sent.assert_session_has(&own_wish_key(&invitation), wish.id);

    Ok(())
}

#[laravel::test]
async fn a_guest_sees_the_status_of_their_own_wish(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let wish = Wish::factory().for_(Wish::invitation, &invitation).create().await?;

    app.get(at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .await
        .assert_inertia()
        .equals("own_wish.name", &wish.name)
        .equals("own_wish.status", "pending")
        .has_count("approved_wishes", 0);

    Ok(())
}

#[laravel::test]
async fn a_session_keeps_a_single_wish(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .create()
        .await?;

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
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
    let invitation = Invitation::factory().create().await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .create()
        .await?;

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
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
    let invitation = Invitation::factory().create().await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .create()
        .await?;
    let id = wish.id.to_string();

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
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
    let invitation = Invitation::factory().create().await?;
    let own = Wish::factory().for_(Wish::invitation, &invitation).create().await?;
    let someone_elses = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .create()
        .await?;
    let id = someone_elses.id.to_string();

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, own.id))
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
    let invitation = Invitation::factory().create().await?;
    let long_message = "x".repeat(601);
    let wish = Wish::factory().for_(Wish::invitation, &invitation).create().await?;

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form([("name", ""), ("message", long_message.as_str())])
        .await
        .assert_redirect_back_with_errors(&["name", "message"]);

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .form([("name", ""), ("message", long_message.as_str())])
        .await
        .assert_redirect_back_with_errors(&["name", "message"]);

    assert_eq!(Wish::all().await?.len(), 1);
    assert_eq!(Wish::find_or_fail(wish.id).await?.message, wish.message);

    Ok(())
}

#[laravel::test]
async fn a_guest_cannot_flood_the_invitation_with_attempts(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let wish = Wish::factory().for_(Wish::invitation, &invitation).create().await?;

    for _ in 0..6 {
        app.patch(at(&invitation, "/wishes/mine"))
            .from(&at(&invitation, "/"))
            .with_session(guest_session(&invitation, wish.id))
            .form(KHALIDS_WISH)
            .await
            .assert_redirect_back_without_errors();
    }

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .form([("name", "Khalid"), ("message", "One too many")])
        .await
        .assert_redirect_back_with_errors(&["wish"]);

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form(KHALIDS_WISH)
        .await
        .assert_redirect_back_with_errors(&["wish"]);

    assert_eq!(Wish::all().await?.len(), 1);
    assert_eq!(Wish::find_or_fail(wish.id).await?.message, "Mabrouk!");

    Ok(())
}

#[laravel::test]
async fn a_guest_cannot_dodge_the_limit_by_changing_ipv6_address(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let wish = Wish::factory().for_(Wish::invitation, &invitation).create().await?;

    // One phone's /64 network, a new address each time.
    for host in 1..=6 {
        app.patch(at(&invitation, "/wishes/mine"))
            .from(&at(&invitation, "/"))
            .with_ip([0x2001, 0xdb8, 0, 1, 0, 0, 0, host])
            .with_session(guest_session(&invitation, wish.id))
            .form(KHALIDS_WISH)
            .await
            .assert_redirect_back_without_errors();
    }

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_ip([0x2001, 0xdb8, 0, 1, 0, 0, 0, 7])
        .with_session(guest_session(&invitation, wish.id))
        .form([("name", "Khalid"), ("message", "One too many")])
        .await
        .assert_redirect_back_with_errors(&["wish"]);

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .with_ip([0x2001, 0xdb8, 0, 2, 0, 0, 0, 1])
        .form(KHALIDS_WISH)
        .await
        .assert_redirect_back_without_errors();

    Ok(())
}

#[laravel::test]
async fn a_sent_wish_is_confirmed_to_the_guest(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form(KHALIDS_WISH)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("wish", "sent")
        .equals("status", json!(null))
        .equals("own_wish.status", "pending");

    Ok(())
}

#[laravel::test]
async fn saved_changes_are_confirmed_to_the_guest(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .create()
        .await?;

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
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
    let invitation = Invitation::factory().create().await?;
    let wish = Wish::factory().for_(Wish::invitation, &invitation).create().await?;

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .form(KHALIDS_WISH)
        .follow_redirects()
        .await
        .assert_inertia()
        .missing_flash("wish")
        .equals("errors.wish", "already_sent");

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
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
    let invitation = Invitation::factory().create().await?;
    let expired = app
        .post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .header("x-inertia", "true")
        .header("sec-fetch-site", "same-site")
        .form(KHALIDS_WISH)
        .await;

    expired.assert_redirect_back().assert_session_has("status", "expired");

    assert_eq!(Wish::query().count().await?, 0);

    app.get(at(&invitation, "/"))
        .with_cookies_from(&expired)
        .await
        .assert_inertia()
        .equals("status", "expired")
        .missing_flash("wish")
        .equals("own_wish", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_invitation_carries_its_link_preview_card(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    app.get(at(&invitation, "/"))
        .await
        .assert_ok()
        .assert_see(r#"<title data-inertia="title">دعوة زفاف اسم العريس واسم العروس</title>"#)
        .assert_see(r#"<meta property="og:title" content="دعوة زفاف اسم العريس واسم العروس">"#)
        .assert_see(&format!(
            r#"<meta property="og:image" content="{}?v="#,
            at(&invitation, "/og-card.jpg")
        ))
        .assert_see(r#"<meta name="twitter:card" content="summary_large_image">"#)
        .assert_see(r#"<link rel="icon" href="/favicon.svg" type="image/svg+xml">"#)
        .assert_dont_see("noindex");

    Ok(())
}

#[laravel::test]
async fn a_wish_is_public_unless_its_guest_keeps_it_private(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form(KHALIDS_WISH)
        .await;

    let public = Wish::query().first().await?.expect("the wish was stored");

    assert!(public.message_is_public);
    assert!(public.media_is_public);

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, public.id))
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
    let invitation = Invitation::factory().create().await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .with_private_message()
        .create()
        .await?;

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .has_count("approved_wishes", 0);

    app.get(at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .await
        .assert_inertia()
        .has_count("approved_wishes", 0)
        .equals("own_wish.message", &wish.message)
        .equals("own_wish.message_is_public", false);

    Ok(())
}
