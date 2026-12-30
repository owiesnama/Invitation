use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("packages", |table| {
            table.id();
            table.string("slug").length(40).unique();
            table.string("name_ar");
            table.string("name_en");
            // In halalas: packages are priced and charged in SAR only.
            table.integer("price");
            table.json("limits");
            table.integer("position").default(0);
            table.boolean("available").default(true);
            table.timestamps();
        })
        .await?;

    // The packages as first sold. Purchases keep their own copy, so editing these later changes none of them.
    for (position, slug, name_ar, name_en, price, limits) in [
        (
            1,
            "basic",
            "أساسية",
            "Basic",
            9_900,
            r#"{"themes":["gold","minimal","blush","pearl","lavender","olive","kraft","letterpress"],"looks":false,"music":false,"wish_media":["photo"],"wishes":150,"rsvps":150,"storage_megabytes":500,"days":90}"#,
        ),
        (
            2,
            "standard",
            "مميّزة",
            "Standard",
            19_900,
            r#"{"themes":null,"looks":true,"music":true,"wish_media":["photo","audio"],"wishes":500,"rsvps":500,"storage_megabytes":2048,"days":180}"#,
        ),
        (
            3,
            "premium",
            "فاخرة",
            "Premium",
            34_900,
            r#"{"themes":null,"looks":true,"music":true,"wish_media":["photo","audio","video"],"wishes":null,"rsvps":null,"storage_megabytes":5120,"days":365}"#,
        ),
    ] {
        db::query!(
            tx,
            "INSERT INTO packages (slug, name_ar, name_en, price, limits, position, available, created_at, updated_at)
             VALUES ({slug}, {name_ar}, {name_en}, {price}, {limits}, {position}, 1, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
        )
        .statement()
        .await?;
    }

    Ok(())
}
