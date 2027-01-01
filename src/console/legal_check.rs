use std::path::Path;

use laravel::console::{Console, command};

use crate::support::legal::{self, Policy};

/// Check that the terms, privacy and refund policies are ready to release: each approved by the owner, with no
/// «[للمالك: …]» or "[owner: …]" left in either language. Fails while any is a draft, so CI into `main` and the deploy
/// script stop a release that would publish one.
#[command("legal:check")]
pub async fn check_legal_texts(
    /// The folder the policies are read from.
    #[arg(long, default_value = legal::FOLDER)]
    path: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let mut drafts = 0;
    for name in legal::POLICIES {
        let policy = Policy::read(Path::new(&path), name)?;
        let problems = policy.problems();
        if !problems.is_empty() {
            return Err(laravel::Error::msg(format!("{name}.json: {}", problems.join("; "))));
        }
        if !policy.is_draft() {
            console.info(format!("{name}: approved, updated {}.", policy.updated));
            continue;
        }

        drafts += 1;
        let placeholders = policy.placeholders();
        console.error(format!(
            "{name}: a draft{}, {} placeholders left.",
            if policy.approved { "" } else { ", not approved" },
            placeholders.len()
        ));
        for placeholder in placeholders {
            console.line(format!(
                "  {name} ({}), {}: {}",
                placeholder.lang.code(),
                placeholder.place,
                placeholder.text
            ));
        }
    }

    match drafts {
        0 => Ok(()),
        _ => Err(laravel::Error::msg(format!(
            "{drafts} of {} policies are drafts: fill every placeholder, then set `approved` to true in resources/legal/.",
            legal::POLICIES.len()
        ))),
    }
}
