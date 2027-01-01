use std::collections::HashMap;

use laravel::console::{Console, command};
use laravel::db;
use laravel::time::ToSpan;

/// Print the marketing site's funnel by day, from the daily counts and what accounts and invitations already record:
/// pages viewed, calls to action followed, accounts made, email addresses confirmed, invitations created, given a
/// package and published for the first time; then the views by page, language and source, and the starts by page.
#[command("site:stats")]
pub async fn site_stats(
    /// How many days to show, today's included.
    #[arg(long, default_value_t = 30)]
    days: u32,
    console: &mut Console,
) -> laravel::Result<()> {
    if days == 0 {
        console.error("--days must be at least 1.");

        return Ok(());
    }
    let now = laravel::now().timestamp();
    let day = |ago: u32| (now - (i64::from(ago) * 24).hours()).strftime("%Y-%m-%d").to_string();
    let first = day(days - 1);
    let funnel = Funnel::since(&first).await?;

    let columns = [
        "view",
        "start",
        "accounts",
        "verified",
        "invitations",
        "packaged",
        "publish",
    ];
    let mut rows: Vec<[String; 8]> = Vec::new();
    let mut totals = [0i64; 7];
    for day in (0..days).rev().map(day) {
        let counts = columns.map(|column| funnel.of(&day, column));
        for (total, count) in totals.iter_mut().zip(counts) {
            *total += count;
        }
        rows.push(row(day, counts));
    }
    rows.push(row("Total".to_string(), totals));
    console.table(
        [
            "Day",
            "Views",
            "Starts",
            "Accounts",
            "Verified",
            "Invitations",
            "With a package",
            "Published",
        ],
        rows,
    );

    let views = db::query!(
        "SELECT page, lang, source, SUM(count) AS total FROM site_counts
         WHERE event = 'view' AND day >= {first} GROUP BY page, lang, source ORDER BY total DESC, page, lang, source"
    )
    .select_as::<(String, String, String, i64)>()
    .await?;
    console.table(
        ["Page", "Language", "Source", "Views"],
        views
            .into_iter()
            .map(|(page, lang, source, total)| [page, lang, or_direct(source), total.to_string()]),
    );

    let starts = db::query!(
        "SELECT page, lang, SUM(count) AS total FROM site_counts
         WHERE event = 'start' AND day >= {first} GROUP BY page, lang ORDER BY total DESC, page, lang"
    )
    .select_as::<(String, String, i64)>()
    .await?;
    console.table(
        ["From", "Language", "Starts"],
        starts.into_iter().map(|(page, lang, total)| {
            [
                if page.is_empty() { "(unknown)".to_string() } else { page },
                lang,
                total.to_string(),
            ]
        }),
    );

    Ok(())
}

fn row(day: String, counts: [i64; 7]) -> [String; 8] {
    let [views, starts, accounts, verified, invitations, packaged, published] = counts.map(|count| count.to_string());

    [day, views, starts, accounts, verified, invitations, packaged, published]
}

fn or_direct(source: String) -> String {
    if source.is_empty() {
        "(direct or the platform)".to_string()
    } else {
        source
    }
}

/// Each day's numbers, by the column they go in.
struct Funnel(HashMap<(String, String), i64>);

impl Funnel {
    /// Timestamps are kept in UTC as text beginning with the day, as the counts' days are.
    async fn since(first: &str) -> laravel::Result<Self> {
        let mut counted = db::query!(
            "SELECT day, event, SUM(count) FROM site_counts WHERE day >= {first} GROUP BY day, event
             UNION ALL
             SELECT substr(created_at, 1, 10), 'accounts', COUNT(*) FROM users
             WHERE role <> 'admin' AND substr(created_at, 1, 10) >= {first} GROUP BY 1
             UNION ALL
             SELECT substr(email_verified_at, 1, 10), 'verified', COUNT(*) FROM users
             WHERE role <> 'admin' AND substr(email_verified_at, 1, 10) >= {first} GROUP BY 1
             UNION ALL
             SELECT substr(created_at, 1, 10), 'invitations', COUNT(*) FROM invitations
             WHERE substr(created_at, 1, 10) >= {first} GROUP BY 1"
        )
        .select_as::<(String, String, i64)>()
        .await?;
        // The day an invitation was first given a package, whatever came after.
        counted.extend(
            db::query!(
                "SELECT day, 'packaged', COUNT(*) FROM (
                     SELECT substr(MIN(created_at), 1, 10) AS day FROM entitlements GROUP BY invitation_id
                 ) WHERE day >= {first} GROUP BY day"
            )
            .select_as::<(String, String, i64)>()
            .await?,
        );

        Ok(Self(
            counted
                .into_iter()
                .map(|(day, column, count)| ((day, column), count))
                .collect(),
        ))
    }

    fn of(&self, day: &str, column: &str) -> i64 {
        self.0.get(&(day.to_string(), column.to_string())).copied().unwrap_or(0)
    }
}
