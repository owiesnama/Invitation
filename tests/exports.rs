use app::models::{Invitation, InvitationStatus, Rsvp, User, Wish, WishStatus};
use app::support::csv::Csv;
use app::testing::{at, dashboard};
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, civil};

const RSVP_HEADINGS: &str = "\"الاسم\",\"الحضور\",\"العدد\",\"ملاحظة\",\"وقت الرد\",\"آخر تعديل\"";
const WISH_HEADINGS: &str = "\"الاسم\",\"الرسالة\",\"ظهور الرسالة\",\"حالة الرسالة\",\"نوع المرفق\",\"ظهور المرفق\",\"حالة المرفق\",\"وقت الإرسال\",\"آخر تعديل\"";

async fn owner_of(invitation: &Invitation) -> laravel::Result<User> {
    User::find_or_fail(invitation.user_id).await
}

fn in_tokyo(year: i16, month: i8, day: i8, hour: i8, minute: i8) -> Timestamp {
    civil::date(year, month, day)
        .at(hour, minute, 0, 0)
        .in_tz("Asia/Tokyo")
        .expect("Tokyo is a time zone")
        .timestamp()
}

async fn in_tokyos_time_zone(slug: &'static str) -> laravel::Result<Invitation> {
    let mut invitation = Invitation::factory()
        .state(move |invitation, _| invitation.slug(slug))
        .taking_rsvps()
        .create()
        .await?;
    let mut wedding = app::support::wedding::placeholder();
    wedding.time_zone = "Asia/Tokyo".to_string();
    invitation.save_wedding(&wedding).await?;

    Ok(invitation)
}

/// The file's lines, after its byte order mark, which it must start with.
fn lines(file: &str) -> Vec<&str> {
    let rows = file
        .strip_prefix('\u{feff}')
        .expect("the file starts with a byte order mark");
    assert!(rows.ends_with("\r\n"), "every line ends with CRLF");
    assert!(!rows.replace("\r\n", "").contains('\r'), "no line ends otherwise");

    rows.strip_suffix("\r\n")
        .expect("there is a heading")
        .split("\r\n")
        .collect()
}

#[test]
fn every_cell_is_quoted_and_none_reads_as_a_formula() {
    let mut file = Csv::with_headings(&["a", "b"]);
    file.row(["Khalid, Sara", "She said \"Mabrouk\""]);
    file.row(["one\nline after another", "plain"]);
    for formula in ["=1+1", "+1", "-1", "@SUM(A1)", "\tTAB", "\rCR"] {
        file.row([formula, "ok"]);
    }
    file.row(["1-1=0", "a+b"]);

    assert_eq!(
        file.into_string(),
        "\u{feff}\"a\",\"b\"\r\n\
         \"Khalid, Sara\",\"She said \"\"Mabrouk\"\"\"\r\n\
         \"one\nline after another\",\"plain\"\r\n\
         \"'=1+1\",\"ok\"\r\n\
         \"'+1\",\"ok\"\r\n\
         \"'-1\",\"ok\"\r\n\
         \"'@SUM(A1)\",\"ok\"\r\n\
         \"'\tTAB\",\"ok\"\r\n\
         \"'\rCR\",\"ok\"\r\n\
         \"1-1=0\",\"a+b\"\r\n"
    );
}

#[laravel::test]
async fn the_couple_download_every_answer_in_the_weddings_time_zone(app: Application) -> laravel::Result<()> {
    let invitation = in_tokyos_time_zone("in-tokyo").await?;
    app.travel_to(in_tokyo(2027, 3, 14, 21, 5));
    Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .state(|rsvp, _| {
            rsvp.name("خالد")
                .guests(3)
                .note(Some("=HYPERLINK(\"http://example.com\")".to_string()))
        })
        .create()
        .await?;
    app.travel_to(in_tokyo(2027, 3, 15, 8, 30));
    let mut declined = Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .declined()
        .state(|rsvp, _| rsvp.name("Sara, \"the cousin\""))
        .create()
        .await?;
    app.travel_to(in_tokyo(2027, 3, 16, 23, 59));
    update!(declined {
        note: Some("Travelling\nsorry".to_string())
    })
    .await?;

    // Late on the 16th in Tokyo is still the 16th there, whatever the day is in UTC.
    app.travel_to(in_tokyo(2027, 3, 17, 0, 30));
    let response = app
        .get(dashboard(&invitation, "/rsvps/export?attending=true&q=nobody"))
        .acting_as(&owner_of(&invitation).await?)
        .await;
    response
        .assert_ok()
        .assert_download("in-tokyo-rsvps-2027-03-17.csv")
        .assert_header("content-type", "text/csv; charset=utf-8");

    // Every answer, whatever the page's filters.
    assert_eq!(
        lines(&response.text()),
        [
            RSVP_HEADINGS,
            "\"خالد\",\"نعم\",\"3\",\"'=HYPERLINK(\"\"http://example.com\"\")\",\"2027-03-14 21:05\",\"2027-03-14 21:05\"",
            "\"Sara, \"\"the cousin\"\"\",\"لا\",\"0\",\"Travelling\nsorry\",\"2027-03-15 08:30\",\"2027-03-16 23:59\"",
        ]
    );

    Ok(())
}

#[laravel::test]
async fn the_couple_download_every_wish_with_private_ones_marked(app: Application) -> laravel::Result<()> {
    let invitation = in_tokyos_time_zone("wishes-in-tokyo").await?;
    app.travel_to(in_tokyo(2027, 3, 14, 21, 5));
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .state(|wish, _| wish.name("Khalid").message("Mabrouk, both of you!"))
        .create()
        .await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_private_message()
        .with_photo("wishes/photo.png")
        .with_approved_media()
        .state(|wish, _| wish.name("Sara").message("-just for you").status(WishStatus::Rejected))
        .create()
        .await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo("wishes/other.png")
        .with_private_media()
        .state(|wish, _| wish.name("@Omar").message("Pending words"))
        .create()
        .await?;

    let response = app
        .get(dashboard(&invitation, "/wishes/export"))
        .acting_as(&owner_of(&invitation).await?)
        .await;
    response
        .assert_ok()
        .assert_download("wishes-in-tokyo-wishes-2027-03-14.csv");
    assert_eq!(
        lines(&response.text()),
        [
            WISH_HEADINGS,
            "\"Khalid\",\"Mabrouk, both of you!\",\"عامة\",\"معروضة\",\"—\",\"—\",\"—\",\"2027-03-14 21:05\",\"2027-03-14 21:05\"",
            // A private message is the couple's to read, marked as private and not moderated.
            "\"Sara\",\"'-just for you\",\"خاصة\",\"—\",\"صورة\",\"عامة\",\"معروضة\",\"2027-03-14 21:05\",\"2027-03-14 21:05\"",
            "\"'@Omar\",\"Pending words\",\"عامة\",\"بانتظار الموافقة\",\"صورة\",\"خاصة\",\"—\",\"2027-03-14 21:05\",\"2027-03-14 21:05\"",
        ]
    );
    assert!(
        !response.text().contains("wishes/photo.png"),
        "attachments are named, not linked"
    );

    Ok(())
}

#[laravel::test]
async fn an_empty_list_downloads_its_headings_alone(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = owner_of(&invitation).await?;

    for (export, headings) in [("/rsvps/export", RSVP_HEADINGS), ("/wishes/export", WISH_HEADINGS)] {
        let response = app.get(dashboard(&invitation, export)).acting_as(&owner).await;
        response.assert_ok();
        assert_eq!(lines(&response.text()), [headings]);
    }

    Ok(())
}

#[laravel::test]
async fn times_are_in_utc_when_the_time_zone_does_not_read(app: Application) -> laravel::Result<()> {
    let mut invitation = Invitation::factory().create().await?;
    let mut wedding = invitation.wedding();
    wedding.time_zone = "Mars/Olympus".to_string();
    invitation.save_wedding(&wedding).await?;
    app.travel_to(in_tokyo(2027, 3, 15, 8, 30));
    Rsvp::factory().for_(Rsvp::invitation, &invitation).create().await?;

    let response = app
        .get(dashboard(&invitation, "/rsvps/export"))
        .acting_as(&owner_of(&invitation).await?)
        .await;
    response
        .assert_ok()
        .assert_download(&format!("{}-rsvps-2027-03-14.csv", invitation.slug));
    assert!(lines(&response.text())[1].ends_with("\"2027-03-14 23:30\",\"2027-03-14 23:30\""));

    Ok(())
}

#[laravel::test]
async fn both_downloads_work_in_every_state(app: Application) -> laravel::Result<()> {
    let mut expired = Invitation::factory().create().await?;
    update!(expired {
        expires_at: Some(laravel::now().timestamp())
    })
    .await?;
    let mut invitations = vec![expired];
    for status in [
        InvitationStatus::Draft,
        InvitationStatus::Published,
        InvitationStatus::Unpublished,
        InvitationStatus::Archived,
    ] {
        invitations.push(
            Invitation::factory()
                .state(move |invitation, _| invitation.status(status))
                .create()
                .await?,
        );
    }

    for invitation in &invitations {
        let owner = owner_of(invitation).await?;
        Rsvp::factory().for_(Rsvp::invitation, invitation).create().await?;
        Wish::factory().for_(Wish::invitation, invitation).create().await?;

        for export in ["/rsvps/export", "/wishes/export"] {
            let response = app.get(dashboard(invitation, export)).acting_as(&owner).await;
            response.assert_ok();
            assert_eq!(lines(&response.text()).len(), 2, "{} {export}", invitation.state());
        }
    }

    Ok(())
}

#[laravel::test]
async fn guests_cannot_download_the_couples_lists(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    Rsvp::factory().for_(Rsvp::invitation, &invitation).create().await?;

    for export in ["/rsvps/export", "/wishes/export"] {
        app.get(dashboard(&invitation, export))
            .await
            .assert_redirect_to("/login");
        app.get(at(&invitation, export)).await.assert_not_found();
    }
    let admin = User::factory().admin().create().await?;
    app.get(dashboard(&invitation, "/rsvps/export"))
        .acting_as(&admin)
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn downloads_are_throttled(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = owner_of(&invitation).await?;

    for _ in 0..10 {
        app.get(dashboard(&invitation, "/wishes/export"))
            .acting_as(&owner)
            .await
            .assert_ok();
    }
    app.get(dashboard(&invitation, "/rsvps/export"))
        .acting_as(&owner)
        .await
        .assert_status(429);

    Ok(())
}
