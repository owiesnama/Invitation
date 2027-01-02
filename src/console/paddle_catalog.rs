use laravel::console::{Console, command};

use crate::support::paddle::Api;
use crate::support::paddle_catalog;

/// Compare Paddle's catalog with the packages on sale: a product per package, its price, and a price per upgrade.
/// It only reads unless `--apply` is given, and works in the environment `PADDLE_ENVIRONMENT` names.
#[command("paddle:catalog")]
pub async fn sync_paddle_catalog(
    /// Create what is missing in Paddle, archive what is no longer sold, and keep Paddle's price ids.
    #[arg(long)]
    apply: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let api = match Api::configured() {
        Ok(api) => api,
        Err(error) => {
            console.error(error.to_string());

            return Ok(());
        }
    };
    let environment = api.environment().name();
    let report = match paddle_catalog::sync(&api, apply).await? {
        Ok(report) => report,
        Err(error) => {
            console.error(format!(
                "Paddle's {environment} catalog couldn't be {}: {error}. Run it again: what was made is recognised.",
                if apply { "made" } else { "read" }
            ));

            return Ok(());
        }
    };

    console.line(format!("Paddle's {environment} catalog, against the packages on sale:"));
    for line in &report.lines {
        console.line(line);
    }
    match (report.changes, apply) {
        (0, true) => console.success("Nothing to change in Paddle; its price ids are kept."),
        (0, false) => console.success("Nothing to change in Paddle. Run with --apply to keep its price ids."),
        (changes, true) => {
            tracing::info!("paddle:catalog made {changes} changes to Paddle's {environment} catalog.");
            console.success(format!("{changes} changes made in Paddle; its price ids are kept."));
        }
        (changes, false) => console.warn(format!(
            "{changes} changes to make in Paddle. Nothing was changed: run with --apply."
        )),
    }

    Ok(())
}
