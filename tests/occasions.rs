use std::path::Path;

use app::models::{Invitation, InvitationStatus, Occasion, User};
use app::support::{themes, wedding};
use app::testing::{at, dashboard};
use laravel::db;
use laravel::testing::prelude::*;

const OCCASIONS: [(&str, Occasion); 3] = [
    ("wedding", Occasion::Wedding),
    ("engagement", Occasion::Engagement),
    ("marriage_contract", Occasion::MarriageContract),
];

async fn owner_of(invitation: &Invitation) -> laravel::Result<User> {
    User::find_or_fail(invitation.user_id).await
}

/// A draft no guest has seen, for an engagement, with no details of its owner's yet.
async fn a_new_engagement() -> laravel::Result<Invitation> {
    Invitation::factory()
        .state(|invitation, _| {
            invitation
                .occasion(Occasion::Engagement)
                .status(InvitationStatus::Draft)
                .details(None::<String>)
        })
        .create()
        .await
}

#[laravel::test]
async fn a_customer_says_what_the_invitation_is_for(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;

    for (name, occasion) in OCCASIONS {
        let slug = format!("for-a-{}", name.replace('_', "-"));
        app.post("/dashboard/invitations")
            .acting_as(&customer)
            .form([("slug", slug.as_str()), ("occasion", name)])
            .await
            .assert_redirect_to(format!("/dashboard/invitations/{slug}/edit"));

        let invitation = Invitation::find_by_slug(&slug).await?.expect("created");
        assert_eq!(invitation.occasion, occasion);
        app.get(dashboard(&invitation, "/edit"))
            .acting_as(&customer)
            .await
            .assert_inertia()
            .equals("invitation.occasion", name)
            .equals("can_change_occasion", true)
            .equals("wedding.title.ar", json!(wedding::placeholder_for(occasion).title.ar))
            .equals(
                "placeholder.title.ar",
                json!(wedding::placeholder_for(occasion).title.ar),
            );
    }

    Ok(())
}

#[laravel::test]
async fn an_occasion_the_platform_does_not_offer_is_refused(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;

    app.post("/dashboard/invitations")
        .acting_as(&customer)
        .from("/dashboard/invitations/create")
        .form([("slug", "a-funeral"), ("occasion", "funeral")])
        .await
        .assert_invalid(&["occasion"]);
    assert!(Invitation::find_by_slug("a-funeral").await?.is_none());

    Ok(())
}

#[laravel::test]
async fn guests_read_the_words_of_the_occasion(app: Application) -> laravel::Result<()> {
    for (name, title) in [
        ("wedding", "دعوة زفاف اسم العريس واسم العروس"),
        ("engagement", "دعوة خطوبة اسم العريس واسم العروس"),
        ("marriage_contract", "دعوة عقد قران اسم العريس واسم العروس"),
    ] {
        let occasion = OCCASIONS.iter().find(|(key, _)| *key == name).expect("an occasion").1;
        let invitation = Invitation::factory()
            .state(move |invitation, _| {
                invitation
                    .occasion(occasion)
                    .details(serde_json::to_string(&wedding::placeholder_for(occasion)).ok())
            })
            .create()
            .await?;

        let page = app.get(at(&invitation, "/")).await;
        page.assert_see(&format!(r#"<meta property="og:title" content="{title}">"#))
            .assert_inertia()
            .equals("occasion", name);
        if occasion != Occasion::Wedding {
            page.assert_dont_see("زفاف").assert_dont_see("Wedding");
        }

        // Once it is over, it is still called what it was.
        let id = invitation.id;
        db::query!("UPDATE invitations SET expires_at = '2020-01-01 00:00:00' WHERE id = {id}")
            .statement()
            .await?;
        app.get(at(&invitation, "/"))
            .await
            .assert_inertia()
            .component("Closed")
            .equals("title", title);
    }

    Ok(())
}

#[laravel::test]
async fn changing_the_occasion_rewords_only_the_starter_text(app: Application) -> laravel::Result<()> {
    let mut invitation = a_new_engagement().await?;
    let owner = owner_of(&invitation).await?;
    let mut details = wedding::placeholder_for(Occasion::Engagement);
    details.groom.ar = "عمر".to_string();
    details.invite.ar = Some("بكلماتنا نحن".to_string());
    invitation.save_wedding(&details).await?;

    app.patch(dashboard(&invitation, "/occasion"))
        .acting_as(&owner)
        .form([("occasion", "marriage_contract")])
        .await
        .assert_redirect_to(dashboard(&invitation, "/edit"));

    let invitation = Invitation::find_or_fail(invitation.id).await?;
    let draft = invitation.wedding_draft().expect("the details went back to the draft");
    let new = wedding::placeholder_for(Occasion::MarriageContract);
    assert_eq!(invitation.occasion, Occasion::MarriageContract);
    // Nothing applied for the engagement can be published as it was.
    assert_eq!(invitation.details, None);
    assert_eq!(draft.groom.ar.as_deref(), Some("عمر"));
    assert_eq!(draft.invite.ar.as_deref(), Some("بكلماتنا نحن"));
    assert_eq!(draft.invite.en, new.invite.en);
    assert_eq!(draft.title.ar, new.title.ar);
    assert_eq!(draft.agenda[0].title.ar.as_deref(), Some("عقد القران"));
    assert!(draft.missing().is_empty());

    Ok(())
}

#[laravel::test]
async fn a_newer_draft_is_kept_over_the_applied_details(_app: Application) -> laravel::Result<()> {
    let mut invitation = a_new_engagement().await?;
    let mut details = wedding::placeholder_for(Occasion::Engagement);
    invitation.save_wedding(&details).await?;
    details.groom.ar = "عمر".to_string();
    invitation
        .save_draft(&serde_json::from_value(serde_json::to_value(&details)?)?)
        .await?;

    invitation.change_occasion(Occasion::Wedding).await?;

    let draft = invitation.wedding_draft().expect("a draft");
    assert_eq!(draft.groom.ar.as_deref(), Some("عمر"));
    assert_eq!(draft.title.ar.as_deref(), Some("حفل زفاف"));

    Ok(())
}

#[laravel::test]
async fn the_occasion_is_fixed_once_guests_have_had_it(app: Application) -> laravel::Result<()> {
    for status in [
        InvitationStatus::Published,
        InvitationStatus::Unpublished,
        InvitationStatus::Archived,
    ] {
        let invitation = Invitation::factory()
            .state(move |invitation, _| invitation.status(status))
            .create()
            .await?;
        let owner = owner_of(&invitation).await?;

        app.patch(dashboard(&invitation, "/occasion"))
            .acting_as(&owner)
            .from(&dashboard(&invitation, "/edit"))
            .form([("occasion", "engagement")])
            .await
            .assert_invalid(&["occasion"]);

        let after = Invitation::find_or_fail(invitation.id).await?;
        assert_eq!(after.occasion, Occasion::Wedding);
        assert_eq!(after.details, invitation.details);
    }

    Ok(())
}

#[laravel::test]
async fn only_the_owner_changes_the_occasion(app: Application) -> laravel::Result<()> {
    let invitation = a_new_engagement().await?;
    let stranger = User::factory().create().await?;

    app.patch(dashboard(&invitation, "/occasion"))
        .acting_as(&stranger)
        .form([("occasion", "wedding")])
        .await
        .assert_forbidden();
    assert_eq!(
        Invitation::find_or_fail(invitation.id).await?.occasion,
        Occasion::Engagement
    );

    Ok(())
}

#[laravel::test]
async fn a_copy_is_for_the_same_occasion_and_may_change_it(_app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.occasion(Occasion::Engagement))
        .create()
        .await?;
    let owner = owner_of(&invitation).await?;

    let copy = invitation.copy_for(&owner, "a-copy").await?;

    assert_eq!(copy.occasion, Occasion::Engagement);
    assert!(copy.can_change_occasion());
    assert!(!invitation.can_change_occasion());

    Ok(())
}

/// A verse written into a theme would show for every occasion; `useInvitation` gives it only for those it suits.
#[laravel::test]
async fn no_theme_writes_the_verse_on_marriage_itself(_app: Application) -> laravel::Result<()> {
    for theme in themes::library() {
        let layout = std::fs::read_to_string(Path::new("resources/js/themes").join(&theme.slug).join("Theme.vue"))?;

        assert!(!layout.contains('﴿'), "the `{}` theme writes a verse", theme.slug);
        assert!(
            !layout.contains("verse.") || layout.contains(r#"<template v-if="verse">"#),
            "the `{}` theme shows the verse for every occasion",
            theme.slug
        );
    }

    Ok(())
}
