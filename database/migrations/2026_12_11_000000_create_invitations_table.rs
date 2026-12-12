use laravel::db::{self, AnyTransaction};

use crate::config::services::Invitations;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("invitations", |table| {
            table.id();
            table.foreign_id("user_id").constrained().restrict_on_delete();
            table.string("slug").length(63).unique();
            table.string("theme").length(63);
            table.text("details").nullable();
            table.timestamps();
        })
        .await?;

    // SQLite can't add a required column to a table that has rows, so it is added empty, filled in below and then
    // made required...
    tx.schema()
        .alter("wishes", |table| {
            table.foreign_id("invitation_id").nullable().index();
        })
        .await?;

    move_the_wedding_in(tx).await?;

    // ...which SQLite does by rebuilding the table, keeping its rows and indexes. An invitation can't be deleted
    // while it has wishes: their attachments must go first.
    tx.schema()
        .alter("wishes", |table| {
            table.foreign_id("invitation_id").change();
            table
                .foreign(["invitation_id"])
                .references("invitations", ["id"])
                .restrict_on_delete();
        })
        .await?;

    Ok(())
}

/// The wedding this app was built for becomes the first invitation, with its theme, details and every wish.
async fn move_the_wedding_in(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let wishes = db::query!(tx, "SELECT COUNT(*) FROM wishes").scalar::<i64>().await?.unwrap_or(0);
    // Administrators run the platform and own no invitation, so only customers can be the owner.
    let users = db::query!(tx, "SELECT COUNT(*) FROM users WHERE role = 'customer'").scalar::<i64>().await?.unwrap_or(0);

    if users == 0 {
        if wishes > 0 {
            return Err(refuse(
                "there are wishes but no customer account to own their invitation; create the couple's account with `account:create` first",
            ));
        }

        return Ok(());
    }

    let owner = match laravel::config().section::<Invitations>().legacy_owner.clone() {
        Some(email) => db::query!(tx, "SELECT id FROM users WHERE role = 'customer' AND lower(email) = lower({email})")
            .scalar::<i64>()
            .await?
            .ok_or_else(|| refuse(&format!("LEGACY_INVITATION_OWNER is {email}, but no customer account has that email address")))?,
        None if users == 1 => db::query!(tx, "SELECT id FROM users WHERE role = 'customer'").scalar::<i64>().await?.unwrap_or_default(),
        None => {
            return Err(refuse(
                "there is more than one customer account, so set LEGACY_INVITATION_OWNER to the email address of the one that owns the wedding's invitation",
            ));
        }
    };

    // The couple's saved details, or the ones the site showed before they could edit them.
    let details = db::query!(tx, "SELECT value FROM settings WHERE key = 'wedding'")
        .scalar::<String>()
        .await?
        .unwrap_or_else(|| LEGACY_DETAILS.to_string());
    let theme = db::query!(tx, "SELECT value FROM settings WHERE key = 'theme'")
        .scalar::<String>()
        .await?
        .unwrap_or_else(|| "gold".to_string());

    db::query!(
        tx,
        "INSERT INTO invitations (user_id, slug, theme, details, created_at, updated_at)
         VALUES ({owner}, 'owies-israa', {theme}, {details}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .statement()
    .await?;

    db::query!(
        tx,
        "UPDATE wishes SET invitation_id = (SELECT id FROM invitations WHERE slug = 'owies-israa')"
    )
    .statement()
    .await?;

    Ok(())
}

fn refuse(reason: &str) -> laravel::Error {
    laravel::Error::from(std::io::Error::other(format!(
        "The wedding can't move into its invitation: {reason}. Nothing was changed."
    )))
}

/// What the site said before its couple could edit it, kept here as it was so later changes to the app can't alter it.
const LEGACY_DETAILS: &str = r#"{
    "groom": {
        "en": "Owies",
        "ar": "أويس"
    },
    "bride": {
        "en": "Israa",
        "ar": "إسراء"
    },
    "groom_family": {
        "en": "The family of Sheikh Mohamed Abdellatif",
        "ar": "آل الشيخ محمد عبداللطيف"
    },
    "bride_family": {
        "en": "The family of Abdelkarim Nour Eldin Hussein",
        "ar": "آل عبدالكريم نور الدين حسين"
    },
    "title": {
        "en": "Wedding Celebration",
        "ar": null
    },
    "invite": {
        "en": "By the grace and generosity of Allah, and with hearts full of joy and gratitude, we are delighted to invite you to share the joy of the wedding of",
        "ar": "بفضل الله وكرمه، وبقلوب يملؤها الفرح والامتنان، يسعدنا دعوتكم لمشاركتنا فرحة زفاف"
    },
    "blessing": {
        "en": "Asking Allah to bless them, to bestow His blessings upon them, and to unite them in goodness, and to fill their days with affection, mercy and happiness.",
        "ar": "سائلين الله أن يبارك لهما ويبارك عليهما ويجمع بينهما في خير، وأن يجعل أيامهما مودة ورحمة وسعادة."
    },
    "closing": {
        "en": "Your presence completes our joy",
        "ar": "حضوركم يكتمل به الفرح"
    },
    "day": "2026-12-17",
    "time_zone": "Asia/Riyadh",
    "agenda": [
        {
            "title": {
                "en": "Wedding Celebration",
                "ar": "حفل الزفاف"
            },
            "start": "20:00",
            "end": "23:30",
            "place": {
                "en": "Al-Amiri Palace",
                "ar": "قصر الأميري"
            },
            "address": {
                "en": "Imam Muslim Road, Alshifa, Riyadh",
                "ar": "طريق الإمام مسلم، حي الشفا، الرياض"
            },
            "map": "https://www.google.com/maps/search/?api=1&query=%D9%82%D8%B5%D8%B1+%D8%A7%D9%84%D8%A3%D9%85%D9%8A%D8%B1%D9%8A+%D8%B7%D8%B1%D9%8A%D9%82+%D8%A7%D9%84%D8%A5%D9%85%D8%A7%D9%85+%D9%85%D8%B3%D9%84%D9%85+%D8%A7%D9%84%D8%B1%D9%8A%D8%A7%D8%B6"
        }
    ],
    "dress_code": {
        "en": null,
        "ar": null
    },
    "rsvp_by": {
        "en": null,
        "ar": null
    }
}"#;
