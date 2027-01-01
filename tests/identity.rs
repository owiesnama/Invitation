//! The platform's look is apart from the invitations': the contrast of every pair of `ui` tokens the platform draws,
//! the theme-facing tokens frozen at the values themes were made with, and no theme token in a platform page.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use laravel::testing::prelude::*;

const CSS: &str = "resources/css/app.css";

/// What the themes, the shared guest components and the owner's bar draw with. Changing any of these changes an
/// invitation, which the platform's look must never do.
const THEME_TOKENS: &[(&str, &str)] = &[
    ("--color-paper", "#faf7f1"),
    ("--color-card", "#fffdf9"),
    ("--color-gold", "#a9853a"),
    ("--color-gold-light", "#d8c08a"),
    ("--color-gold-wash", "#f3ead6"),
    ("--color-ink", "#3b3128"),
    ("--color-muted", "#7d7266"),
    ("--color-rose", "#b4766a"),
    ("--color-rose-wash", "#f5e6e2"),
    ("--color-sage", "#5c7a4d"),
    ("--color-sage-wash", "#e7efe2"),
    ("--color-line", "rgba(169, 133, 58, 0.35)"),
    ("--color-field", "#e3d7bd"),
    ("--font-sans", "'Tajawal', 'Segoe UI', Tahoma, sans-serif"),
    (
        "--font-verse",
        "'Amiri', 'Traditional Arabic', 'Times New Roman', serif",
    ),
    ("--font-display-en", "'Marcellus', Georgia, serif"),
    ("--font-display-ar", "'Aref Ruqaa', 'Amiri', serif"),
    ("--font-body-en", "'Jost', 'Helvetica Neue', Arial, sans-serif"),
    ("--font-body-ar", "'Tajawal', 'Segoe UI', Tahoma, sans-serif"),
    ("--radius-field", "6px"),
    ("--radius-button", "999px"),
    ("--radius-photo", "1rem"),
];

/// Text needs 4.5:1; a control's boundary, the focus ring and disabled text 3:1 (WCAG 2.2).
const TEXT: f64 = 4.5;
const BOUNDARY: f64 = 3.0;

/// Every pair of `ui` tokens a platform page or component draws: a foreground on a background, and what it needs.
/// A component that draws a new pair adds it here.
const PAIRS: &[(&str, &str, f64)] = &[
    ("ui-text", "ui-surface", TEXT),
    ("ui-text", "ui-raised", TEXT),
    ("ui-text", "ui-primary-wash", TEXT),
    ("ui-muted", "ui-surface", TEXT),
    ("ui-muted", "ui-raised", TEXT),
    ("ui-muted", "ui-primary-wash", TEXT),
    // Links, tertiary and secondary buttons, the wordmark; the last on a hovered button too.
    ("ui-primary", "ui-surface", TEXT),
    ("ui-primary", "ui-raised", TEXT),
    ("ui-primary", "ui-primary-wash", TEXT),
    // The primary and danger buttons.
    ("ui-on-primary", "ui-primary", TEXT),
    ("ui-on-primary", "ui-danger", TEXT),
    ("ui-accent", "ui-surface", TEXT),
    ("ui-accent", "ui-raised", TEXT),
    ("ui-accent", "ui-primary-wash", TEXT),
    ("ui-danger", "ui-surface", TEXT),
    ("ui-success", "ui-surface", TEXT),
    // The builder's and the share panel's confirmations, on a card.
    ("ui-success", "ui-raised", TEXT),
    // A state's colour on a hovered option or secondary button, such as a theme's package note.
    ("ui-danger", "ui-primary-wash", TEXT),
    ("ui-success", "ui-primary-wash", TEXT),
    ("ui-warning", "ui-surface", TEXT),
    // A field's error and the danger zone's heading, inside a card.
    ("ui-danger", "ui-raised", TEXT),
    // Notices (`ui-text`) and badges (the state's colour) on their wash.
    ("ui-text", "ui-danger-wash", TEXT),
    ("ui-danger", "ui-danger-wash", TEXT),
    ("ui-text", "ui-success-wash", TEXT),
    ("ui-success", "ui-success-wash", TEXT),
    ("ui-text", "ui-warning-wash", TEXT),
    ("ui-warning", "ui-warning-wash", TEXT),
    // Fields' and secondary buttons' borders, and disabled text.
    ("ui-control", "ui-surface", BOUNDARY),
    ("ui-control", "ui-raised", BOUNDARY),
    // A field's border once it has an error.
    ("ui-danger", "ui-raised", BOUNDARY),
    // The focus ring, 2 px with a 2 px gap, so drawn on the page or card around the control.
    ("ui-primary", "ui-surface", BOUNDARY),
    ("ui-primary", "ui-raised", BOUNDARY),
];

/// A hovered primary or danger button is its colour at 90%, over the page or a card.
const HOVERS: &[(&str, &str, &str)] = &[
    ("ui-on-primary", "ui-primary", "ui-surface"),
    ("ui-on-primary", "ui-primary", "ui-raised"),
    ("ui-on-primary", "ui-danger", "ui-surface"),
    ("ui-on-primary", "ui-danger", "ui-raised"),
];

/// The folders holding the platform's own pages, layouts and components.
const PLATFORM: &[&str] = &["resources/js/pages", "resources/js/layouts", "resources/js/platform"];

/// Pages that render a theme, and so may use its tokens.
const RENDERS_A_THEME: &[&str] = &[
    "resources/js/pages/Invitation.vue",
    "resources/js/pages/Marketing/Demo.vue",
];

const THEME_COLOURS: &[&str] = &[
    "paper",
    "card",
    "gold",
    "gold-light",
    "gold-wash",
    "ink",
    "muted",
    "rose",
    "rose-wash",
    "sage",
    "sage-wash",
    "line",
    "field",
];
/// Tailwind's own palette, which the platform doesn't draw with either: only `ui-*`, `transparent`, `current` and
/// `inherit` are its colours.
const DEFAULT_PALETTE: &[&str] = &[
    "red", "orange", "amber", "yellow", "lime", "green", "emerald", "teal", "cyan", "sky", "blue", "indigo", "violet",
    "purple", "fuchsia", "pink", "rose", "slate", "gray", "zinc", "neutral", "stone", "taupe", "mauve", "mist",
    "olive",
];

const THEME_FONTS: &[&str] = &["sans", "verse", "display-en", "display-ar", "body-en", "body-ar"];
const THEME_RADII: &[&str] = &["field", "button", "photo"];

const COLOUR_UTILITIES: &[&str] = &[
    "text",
    "bg",
    "border",
    "border-x",
    "border-y",
    "border-s",
    "border-e",
    "border-t",
    "border-r",
    "border-b",
    "border-l",
    "ring",
    "ring-offset",
    "inset-ring",
    "outline",
    "accent",
    "caret",
    "fill",
    "stroke",
    "decoration",
    "divide",
    "from",
    "via",
    "to",
    "shadow",
    "inset-shadow",
    "text-shadow",
    "drop-shadow",
];
const RADIUS_UTILITIES: &[&str] = &[
    "rounded",
    "rounded-s",
    "rounded-e",
    "rounded-t",
    "rounded-r",
    "rounded-b",
    "rounded-l",
    "rounded-ss",
    "rounded-se",
    "rounded-es",
    "rounded-ee",
    "rounded-tl",
    "rounded-tr",
    "rounded-bl",
    "rounded-br",
];

/// The `--name: value` declarations of `app.css`'s `@theme` block.
fn theme_tokens() -> BTreeMap<String, String> {
    let css = fs::read_to_string(CSS).expect("app.css reads");
    let start = css.find("@theme {").expect("app.css has an @theme block");
    let block = &css[start..];
    let block = &block[..block.find("\n}").expect("the @theme block closes")];

    block
        .lines()
        .map(str::trim)
        .filter_map(|line| line.strip_prefix("--"))
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (format!("--{name}"), value.trim().trim_end_matches(';').to_string()))
        .collect()
}

fn colour(tokens: &BTreeMap<String, String>, name: &str) -> [f64; 3] {
    let value = tokens
        .get(&format!("--color-{name}"))
        .unwrap_or_else(|| panic!("app.css has no `--color-{name}`"));
    let hex = value
        .strip_prefix('#')
        .filter(|hex| hex.len() == 6)
        .unwrap_or_else(|| panic!("`--color-{name}` is `{value}`, not a #rrggbb colour"));
    let channel = |at: usize| f64::from(u8::from_str_radix(&hex[at..at + 2], 16).expect("a hex colour"));

    [channel(0), channel(2), channel(4)]
}

fn luminance([r, g, b]: [f64; 3]) -> f64 {
    let linear = |channel: f64| {
        let channel = channel / 255.0;
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    };

    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

fn contrast(foreground: [f64; 3], background: [f64; 3]) -> f64 {
    let (a, b) = (luminance(foreground), luminance(background));

    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn over(colour: [f64; 3], alpha: f64, background: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|at| colour[at] * alpha + background[at] * (1.0 - alpha))
}

/// The pairs below their ratio, as the failure would list them.
fn failing(tokens: &BTreeMap<String, String>) -> Vec<String> {
    let pairs = PAIRS.iter().map(|&(foreground, background, needs)| {
        let ratio = contrast(colour(tokens, foreground), colour(tokens, background));
        (format!("{foreground} on {background}"), ratio, needs)
    });
    let hovers = HOVERS.iter().map(|&(foreground, button, page)| {
        let hovered = over(colour(tokens, button), 0.9, colour(tokens, page));
        let ratio = contrast(colour(tokens, foreground), hovered);
        (format!("{foreground} on a hovered {button} over {page}"), ratio, TEXT)
    });

    pairs
        .chain(hovers)
        .filter(|(_, ratio, needs)| ratio < needs)
        .map(|(pair, ratio, needs)| format!("{pair}: {ratio:.2}:1, needs {needs}:1"))
        .collect()
}

#[laravel::test]
async fn every_pair_the_platform_draws_meets_its_contrast(_app: Application) -> laravel::Result<()> {
    let failures = failing(&theme_tokens());

    assert!(failures.is_empty(), "below their contrast:\n{}", failures.join("\n"));

    Ok(())
}

#[laravel::test]
async fn a_weakened_pair_fails_the_contrast_check(_app: Application) -> laravel::Result<()> {
    let mut tokens = theme_tokens();
    // The audit's first muted grey, which falls to 4.40:1 on the selected tab's wash.
    tokens.insert("--color-ui-muted".to_string(), "#746c63".to_string());

    assert_eq!(
        failing(&tokens),
        vec!["ui-muted on ui-primary-wash: 4.40:1, needs 4.5:1"]
    );

    Ok(())
}

#[laravel::test]
async fn the_tokens_themes_draw_with_keep_their_values(_app: Application) -> laravel::Result<()> {
    let theme_facing: BTreeMap<String, String> = theme_tokens()
        .into_iter()
        .filter(|(name, _)| {
            ["--color-", "--font-", "--radius-"]
                .iter()
                .any(|kind| name.starts_with(kind))
        })
        .filter(|(name, _)| !name.starts_with("--color-ui-") && !name.starts_with("--font-ui"))
        .collect();
    let frozen: BTreeMap<String, String> = THEME_TOKENS
        .iter()
        .map(|&(name, value)| (name.to_string(), value.to_string()))
        .collect();

    assert_eq!(theme_facing, frozen);

    Ok(())
}

#[laravel::test]
async fn platform_pages_use_no_theme_token(_app: Application) -> laravel::Result<()> {
    let mut found = Vec::new();
    for file in platform_files() {
        let path = file.to_string_lossy().replace('\\', "/");
        if RENDERS_A_THEME.contains(&path.as_str()) {
            continue;
        }
        let source = fs::read_to_string(&file)?;
        found.extend(
            theme_tokens_in(&source)
                .into_iter()
                .map(|token| format!("{path}: {token}")),
        );
    }

    assert!(
        found.is_empty(),
        "theme tokens on platform pages:\n{}",
        found.join("\n")
    );

    Ok(())
}

#[laravel::test]
async fn the_check_finds_a_theme_token_however_it_is_written(_app: Application) -> laravel::Result<()> {
    let source = r#"<p class="text-gold md:hover:bg-paper/80 font-display-ar rounded-s-button bg-card! [&[open]]:border-line" :style="{ color: 'var(--color-ink)' }">"#;

    assert_eq!(
        theme_tokens_in(source),
        vec![
            "text-gold",
            "md:hover:bg-paper/80",
            "font-display-ar",
            "rounded-s-button",
            "bg-card!",
            "[&[open]]:border-line",
            "--color-ink"
        ]
    );
    assert!(
        theme_tokens_in(r#"<p class="text-ui-muted bg-ui-surface font-ui border-ui-control var(--color-ui-text)">"#)
            .is_empty()
    );

    Ok(())
}

#[laravel::test]
async fn platform_pages_colour_only_with_the_platforms_tokens(_app: Application) -> laravel::Result<()> {
    let mut found = Vec::new();
    for file in platform_files() {
        let path = file.to_string_lossy().replace('\\', "/");
        if RENDERS_A_THEME.contains(&path.as_str()) {
            continue;
        }
        let source = fs::read_to_string(&file)?;
        found.extend(
            foreign_colours_in(&source)
                .into_iter()
                .map(|class| format!("{path}: {class}")),
        );
    }

    assert!(
        found.is_empty(),
        "colours outside the ui tokens on platform pages:\n{}",
        found.join("\n")
    );

    Ok(())
}

#[laravel::test]
async fn the_check_finds_a_colour_from_outside_the_tokens(_app: Application) -> laravel::Result<()> {
    let source = r#"<p class="bg-white text-stone-500 hover:border-red-600/50 text-[#a9853a] drop-shadow-black text-shadow-amber-200 text-sm border-2 ring-offset-2 text-ui-text bg-transparent border-current shadow-md">"#;

    assert_eq!(
        foreign_colours_in(source),
        vec![
            "bg-white",
            "text-stone-500",
            "hover:border-red-600/50",
            "text-[#a9853a]",
            "drop-shadow-black",
            "text-shadow-amber-200"
        ]
    );

    Ok(())
}

/// A checkbox or radio keeps the browser's own look, so the platform's focus ring must be written on it or on the
/// label around it (`has-focus-visible:`); the sign-in page's «تذكّرني» had neither (found by Phase 9's browser check).
#[laravel::test]
async fn every_checkbox_and_radio_shows_the_focus_ring(_app: Application) -> laravel::Result<()> {
    let mut found = Vec::new();
    for file in platform_files() {
        let path = file.to_string_lossy().replace('\\', "/");
        let source = fs::read_to_string(&file)?;
        found.extend(
            unringed_choices_in(&source)
                .into_iter()
                .map(|input| format!("{path}: {input}")),
        );
    }

    assert!(
        found.is_empty(),
        "checkboxes and radios without a focus ring:\n{}",
        found.join("\n")
    );

    Ok(())
}

#[laravel::test]
async fn the_check_finds_a_checkbox_without_a_focus_ring(_app: Application) -> laravel::Result<()> {
    let source = r#"
        <label class="flex"><input type="checkbox" class="size-5" /> Bare</label>
        <label class="flex"><input type="checkbox" class="size-5 focus-visible:outline-ui-primary" /> Its own</label>
        <label class="flex has-focus-visible:outline-ui-primary"><input type="radio" class="size-4" /> The label's</label>
        <label class="flex"><input type="checkbox" class="focus-visible:outline-none" /> None</label>
        <label class="flex has-focus-visible:outline-hidden"><input type="radio" /> Hidden</label>
        <input @change="count > 0 && save()" type="checkbox" class="size-4" />
        <input :type="kind" class="size-4" />
        <input type='radio' class='size-4' />
        <label class="flex"><span class="focus-visible:outline-ui-primary">Not the label</span><input type="checkbox" /></label>
        <input data-type="checkbox" type="text" class="w-full" />
        <input type="text" class="w-full" />
    "#;

    assert_eq!(
        unringed_choices_in(source),
        vec![
            r#"<input type="checkbox" class="size-5" />"#,
            r#"<input type="checkbox" class="focus-visible:outline-none" />"#,
            r#"<input type="radio" />"#,
            r#"<input @change="count > 0 && save()" type="checkbox" class="size-4" />"#,
            r#"<input :type="kind" class="size-4" />"#,
            "<input type='radio' class='size-4' />",
            r#"<input type="checkbox" />"#,
        ]
    );

    Ok(())
}

#[laravel::test]
async fn only_the_wordmark_draws_in_the_wordmark_face(_app: Application) -> laravel::Result<()> {
    let users: Vec<String> = platform_files()
        .into_iter()
        .chain(vue_files(Path::new("resources/js/components")))
        .filter(|file| fs::read_to_string(file).is_ok_and(|source| source.contains("font-ui-wordmark")))
        .map(|file| file.to_string_lossy().replace('\\', "/"))
        .collect();

    assert_eq!(users, vec!["resources/js/platform/Wordmark.vue"]);

    Ok(())
}

/// The platform's `.vue` files, and the `.ts` beside its pages, layouts and components.
fn platform_files() -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = PLATFORM
        .iter()
        .flat_map(|folder| vue_files(Path::new(folder)))
        .collect();
    for folder in PLATFORM {
        files.extend(files_with(Path::new(folder), "ts"));
    }
    files
}

fn vue_files(folder: &Path) -> Vec<PathBuf> {
    files_with(folder, "vue")
}

fn files_with(folder: &Path, kind: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .flat_map(|entry| {
            let path = entry.path();
            if path.is_dir() {
                files_with(&path, kind)
            } else if path.extension().is_some_and(|extension| extension == kind) {
                vec![path]
            } else {
                Vec::new()
            }
        })
        .collect();
    files.sort();
    files
}

/// Each checkbox or radio `<input …>` in `source` with no platform focus ring (`focus-visible:outline-ui-…`) of its own
/// or on the opening tag of the nearest unclosed `<label` before it. An input whose type is bound (`:type`) counts as a
/// choice, since it may be one.
fn unringed_choices_in(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (start, _) in source.match_indices("<input") {
        let input = opening_tag(&source[start..]);
        let attributes = attributes_of(input);
        let is_choice = attributes.iter().any(|(name, value)| match *name {
            "type" => matches!(*value, "checkbox" | "radio"),
            ":type" | "v-bind:type" => true,
            _ => false,
        });
        if !is_choice {
            continue;
        }
        let label = source[..start]
            .rfind("<label")
            .filter(|&at| !source[at..start].contains("</label>"))
            .map(|at| opening_tag(&source[at..]));
        let ringed =
            has_ring(input, "focus-visible") || label.is_some_and(|label| has_ring(label, "has-focus-visible"));
        if !ringed {
            found.push(input.split_whitespace().collect::<Vec<_>>().join(" "));
        }
    }
    found
}

/// The tag `source` starts with, up to the `>` that closes it outside any quoted attribute value.
fn opening_tag(source: &str) -> &str {
    let mut quote = None;
    for (at, c) in source.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(open), _) if c == open => quote = None,
            (None, '>') => return &source[..=at],
            _ => {}
        }
    }
    source
}

/// A tag's attributes as (name, value), values without their quotes and an attribute without a value given as "".
fn attributes_of(tag: &str) -> Vec<(&str, &str)> {
    let inner = tag.trim_start_matches('<').trim_end_matches('>').trim_end_matches('/');
    let mut rest = inner.trim_start_matches(|c: char| !c.is_whitespace());
    let mut attributes = Vec::new();
    loop {
        rest = rest.trim_start();
        let name_end = rest.find(|c: char| c.is_whitespace() || c == '=').unwrap_or(rest.len());
        if name_end == 0 {
            break;
        }
        let name = &rest[..name_end];
        rest = rest[name_end..].trim_start();
        let Some(after) = rest.strip_prefix('=') else {
            attributes.push((name, ""));
            continue;
        };
        let after = after.trim_start();
        let (value, remainder) = match after.chars().next() {
            Some(quote @ ('"' | '\'')) => {
                let close = after[1..].find(quote).map_or(after.len(), |at| at + 1);
                (&after[1..close], after.get(close + 1..).unwrap_or(""))
            }
            _ => {
                let end = after.find(char::is_whitespace).unwrap_or(after.len());
                (&after[..end], &after[end..])
            }
        };
        attributes.push((name, value));
        rest = remainder;
    }
    attributes
}

/// Whether `tag` has a class drawing the platform's outline on `variant` (`focus-visible`, `has-focus-visible`), with
/// or without other variants before it; `outline-none` and `outline-hidden` are no ring.
fn has_ring(tag: &str, variant: &str) -> bool {
    let ring = format!("{variant}:outline-ui-");
    tag.split(|c: char| c.is_whitespace() || "\"'`".contains(c))
        .any(|class| class.starts_with(&ring) || class.contains(&format!(":{ring}")))
}

/// Each class or CSS variable in `source` that names a theme's colour, font or radius.
fn theme_tokens_in(source: &str) -> Vec<String> {
    source
        .split(|c: char| c.is_whitespace() || "\"'`,;{}()".contains(c))
        .filter(|word| !word.is_empty())
        .filter(|word| is_theme_class(word) || is_theme_variable(word))
        .map(str::to_string)
        .collect()
}

/// A class without its variants (`md:hover:`), its importance (`!` before or after) and its opacity (`/80`).
fn utility(word: &str) -> &str {
    let mut depth = 0;
    let mut start = 0;
    for (at, c) in word.char_indices() {
        match c {
            '[' => depth += 1,
            ']' => depth -= 1,
            ':' if depth == 0 => start = at + 1,
            _ => {}
        }
    }
    let class = word[start..].trim_start_matches('!').trim_end_matches('!');
    match class.rfind('/') {
        Some(at) if !class[at..].contains(']') => &class[..at],
        _ => class,
    }
}

fn is_theme_class(word: &str) -> bool {
    let class = utility(word);
    let names = |utilities: &[&str], tokens: &[&str]| {
        utilities
            .iter()
            .any(|utility| tokens.iter().any(|token| class == format!("{utility}-{token}")))
    };

    names(COLOUR_UTILITIES, THEME_COLOURS) || names(&["font"], THEME_FONTS) || names(RADIUS_UTILITIES, THEME_RADII)
}

/// Each class in `source` that colours with anything but the platform's tokens: Tailwind's palette, white, black or
/// a colour written out.
fn foreign_colours_in(source: &str) -> Vec<String> {
    source
        .split(|c: char| c.is_whitespace() || "\"'`,;{}()".contains(c))
        .filter(|word| is_foreign_colour(word))
        .map(str::to_string)
        .collect()
}

fn is_foreign_colour(word: &str) -> bool {
    let class = utility(word);
    COLOUR_UTILITIES.iter().any(|utility| {
        let Some(value) = class.strip_prefix(utility).and_then(|rest| rest.strip_prefix('-')) else {
            return false;
        };
        let palette = DEFAULT_PALETTE.iter().any(|colour| {
            value
                .strip_prefix(colour)
                .and_then(|shade| shade.strip_prefix('-'))
                .is_some_and(|shade| !shade.is_empty() && shade.chars().all(|c| c.is_ascii_digit()))
        });
        let written = ["[#", "[rgb", "[hsl", "[oklch", "[oklab", "[color:"]
            .iter()
            .any(|start| value.starts_with(start));

        palette || written || value == "white" || value == "black"
    })
}

fn is_theme_variable(word: &str) -> bool {
    let tokens = THEME_COLOURS
        .iter()
        .map(|token| format!("--color-{token}"))
        .chain(THEME_FONTS.iter().map(|token| format!("--font-{token}")))
        .chain(THEME_RADII.iter().map(|token| format!("--radius-{token}")));

    tokens.into_iter().any(|token| word == token)
}
