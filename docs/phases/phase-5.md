# Phase 5 plan: packages and entitlements

Status: proposed. Covers backlog items P5-1 to P5-6 and requirements PAY-1 to PAY-5, PAY-10 and PAY-11.

The goal is that what an invitation may use comes from the package bought for it, decided in one place on the server.
- **Packages:** each has a price in SAR, is bought once per invitation, and sets the themes, customization, photo and music, guest limits and how long the invitation stays up.
- **The snapshot:** the package as bought is copied onto the purchase, so later edits to a package never change what a customer already has.

There is no payment yet: checkout is Phase 6. In this phase the operator activates a package from the server, which is also how a manual activation will work later (PAY-10). There are no recurring subscriptions.

## What exists today

| Today | Where |
| --- | --- |
| Any account may own up to 5 invitations (`INVITATIONS_PER_ACCOUNT`); every invitation can use everything | `src/config/services.rs`, `Invitation::limit_reached` |
| `Invitation::publishing_problems` is the one check for publishing: applied details and not expired. Phase 4 left it for packages to join | `src/models/invitation.rs` |
| `expires_at` ends an invitation's life; nothing sets it except `invitation:expire` | `src/models/invitation.rs`, `src/console/expire_invitation.rs` |
| 20 themes, each with palettes and fonts the couple may choose (the "look") | `resources/js/themes/`, `src/support/themes.rs`, `dashboard/theme.rs`, `dashboard/theme_settings.rs` |
| One photo per invitation, and a choice of four music pieces or none | `dashboard/photos.rs`, `dashboard/music.rs` |
| Guests send one wish per session, with a photo, voice note or video, without a limit on how many wishes an invitation gets | `src/http/handlers/wishes.rs`, `MediaKind` |
| Accounts have a role (`customer` or `admin`); `/admin` is a placeholder page | `src/models/user.rs`, `src/http/handlers/admin.rs` |
| Sign-up is closed in production; Owies & Israa's invitation is the only one, published, with no end | production |

RSVPs (Phase 7) and storage limits (Phase 8) don't exist yet. A package records its limits for them now, and those phases enforce them when they build the features.

## Design

### Packages (P5-1, P5-2, PAY-1, PAY-2)

- **A `packages` table**, so that the administration in Phase 10 can edit packages and prices without a deploy (ADM-1). Each package has:
  - `slug`, and an Arabic and an English name;
  - its price in SAR, as an integer number of halalas (see [Currencies](#currencies));
  - its limits as JSON, read into one typed struct, `Limits`;
  - `position` for ordering, and `available`. A package that is no longer sold stays for the purchases that have it.
- **`Limits`**, in `src/models/package.rs`:

  | Limit | Meaning | Enforced |
  | --- | --- | --- |
  | `themes` | the themes it allows, or every theme | this phase |
  | `looks` | whether the couple may choose a theme's palette and font | this phase |
  | `photo` | whether the invitation may have the couple's photo | this phase |
  | `music` | whether the invitation may play music | this phase |
  | `wish_media` | which attachments guests may send: photo, voice note, video | this phase |
  | `wishes` | how many wishes guests may send, or no limit | this phase |
  | `rsvps` | how many guests may answer, or no limit | Phase 7 |
  | `storage_megabytes` | the invitation's total storage | Phase 8 |
  | `days` | how long the invitation stays up after activation, or no end | this phase |

- **The packages proposed** are below. The prices and Basic's themes are yours to decide (P5-1). A migration adds them, and changing them later is an edit to the table.

  | | أساسية Basic | مميّزة Standard | فاخرة Premium |
  | --- | --- | --- | --- |
  | Price in SAR | 99 | 199 | 349 |
  | Themes | 8: Gold, Minimal, Blush, Pearl, Lavender, Olive, Kraft, Letterpress | all | all |
  | Palette and font | no, the theme's default | yes | yes |
  | Photo | yes | yes | yes |
  | Music | no | yes | yes |
  | Guests' attachments | photos | photos and voice notes | photos, voice notes and videos |
  | Wishes | 150 | 500 | no limit |
  | RSVPs (Phase 7) | 150 | 500 | no limit |
  | Storage (Phase 8) | 500 MB | 2 GB | 5 GB |
  | Stays up | 90 days | 180 days | 365 days |

### Currencies

- **Prices are stored and charged in SAR only.** A package has one price, in halalas, so 99 SAR is `9900`. Every purchase, refund and upgrade is in SAR, and amounts are never floating point.
- **Prices are also shown in Gulf and North African currencies**, as an approximation beside the SAR price, such as «99 ر.س (≈ 26 ر.ق)». Nothing is ever charged or stored in them.
  - Gulf: AED, QAR, KWD, BHD and OMR.
  - North Africa: EGP, SDG, LYD, TND, DZD and MAD.
- **Exchange rates** are in an `exchange_rates` table, as each currency per SAR:
  - The Gulf currencies, except the Kuwaiti dinar, are pegged to the US dollar, as SAR is, so their rates are fixed and the migration sets them.
  - The Kuwaiti dinar and the North African currencies float, some fast (the Sudanese and Egyptian pounds). The operator sets their rates with `currency:rate EGP 13.25`, and a rate older than 30 days isn't shown, so a stale price is never presented.
  - No rate service is called, so the app gains no outside dependency. One can replace the command later if keeping rates by hand proves a chore.
- **Showing a converted price:** it's rounded to a whole unit of that currency, labelled approximate («تقريباً», "approx."), and written with the currency's own symbol and the reader's digits.
- **Which currency is shown:** each account chooses one on its account page, or none, which shows SAR alone. Until Phase 9's marketing site, only the dashboard shows prices.
- `src/support/money.rs` holds the currencies, their symbols in Arabic and English, and the rounding. It is the only code that turns halalas into text.

### Purchases and the snapshot (P5-3, PAY-3)

- **An `entitlements` table**, one row each time a package is activated for an invitation. Each row records:
  - the invitation and the package;
  - **the snapshot**: the package's names, its SAR price and its limits as they were, as JSON;
  - what was paid, in SAR;
  - how it came: `manual` (by the operator), `complimentary` (Owies & Israa's) and, in Phase 6, `order`;
  - a note, when it started and when its period ends;
  - when and why it ended, if it has: `upgraded`, `refunded` or `cancelled`.
- **Only the snapshot counts.** Everything after activation reads the row's own limits, never the package's current ones. An invitation has at most one entitlement that hasn't ended, kept by a partial unique index.
- **Owies & Israa's invitation** gets a `complimentary` entitlement in the migration, with every limit open and no end. Its guests notice nothing.

### One entitlement check (P5-4, PAY-4)

- **`Entitlements`** (`src/models/entitlement.rs`) is the invitation's active snapshot, loaded with `invitation.entitlements().await`, or none. Every check asks it: `allows_theme`, `allows_looks`, `allows_photo`, `allows_music`, `allows_media(kind)` and `wishes_left(sent)`. No other code reads limits.
- **Publishing** (PUB-4): `publishing_problems` adds:
  - `package` when there is none;
  - `theme`, `looks`, `photo` or `music` when the invitation uses something its package doesn't include, so the couple knows what to change.
- **Trying before buying:** without a package, the builder lets the couple try every theme, look, photo and music in the private preview; the publishing check catches what the package they later buy doesn't cover. Once a package is active, the server refuses a choice it doesn't include, with a validation error naming the package, at the same handlers: `theme`, `theme_settings`, `photos` and `music`.
- **Guests** (the wish form):
  - an attachment of a kind the package doesn't include is refused;
  - once the invitation has had as many wishes as its package allows, new ones are refused with `full`, and the form says so in both languages;
  - wishes already sent are never touched.
- **What the couple sees:**
  - the invitation's page shows its package, what it includes and when it ends, or, without one, the packages and their prices with a note that the platform activates them for now;
  - the builder marks the themes and options the active package doesn't include, and, without a package, the cheapest package that includes each theme.
- **Invitations per account** stay limited by `INVITATIONS_PER_ACCOUNT`: drafts are free, so the limit stops anyone filling the database. Packages are per invitation (PAY-1), not per account.

### Activation, the period and upgrades (P5-5, PAY-5, PAY-10)

- **Activation** is a console command for the operator, `package:grant {slug} {package} --paid=AMOUNT [--note=]`, with the amount in SAR as written, such as `99` or `99.50`. It snapshots the package, records the payment and sets `expires_at` to the activation plus the package's days, or no end. It logs who ran it and why. Phase 6 activates through the same function after a verified payment, and Phase 10 adds the administrator's button.
- **The period starts at activation**, not at the wedding day. A couple usually buys weeks before their day, and 90 days still covers the day and the wishes afterwards. A fixed end also never moves when the couple changes their day.
- **Upgrades** go to a package with a higher price, for the difference: the new price less what the current entitlement paid, in SAR. The current entitlement ends as `upgraded`, the new one starts, and the invitation keeps the later of the two ends. There are no downgrades.
- **`package:list`** shows the packages, and each invitation's package and its end.

### Refunds, cancellation and expiry (P5-6, PAY-11)

The rules, written into the README and the dashboard's help:

- **Expiry:** when a package's period ends, the invitation expires as in Phase 4. Guests see the closed page, and the couple keeps its dashboard, wishes and downloads. Buying a package again (a new entitlement) gives a new period and lets it be published again.
- **Refund:** `package:end {slug} --reason=refunded` ends the entitlement and unpublishes the invitation. Nothing is deleted, and it can be published again with a new package. A refund is due in full within 7 days of activation if the invitation was never published, and otherwise not, unless the operator decides it. Phase 6 makes the refund itself with the provider.
- **Cancellation:** `--reason=cancelled` is for the operator ending a package without a refund, for example after abuse. It has the same effect.
- Both are logged, and both ask for confirmation.

## Database changes

| Migration | Change |
| --- | --- |
| `create_packages_table` | `packages`, with the three proposed packages |
| `create_exchange_rates_table` | `exchange_rates`, with the pegged Gulf rates |
| `add_currency_to_users_table` | `users.currency`, the currency an account sees prices in beside SAR, empty by default |
| `create_entitlements_table` | `entitlements`, with a foreign key to `invitations` that cascades on delete and one to `packages` that doesn't; the partial unique index on `invitation_id` where `ended_at` is null; the complimentary entitlement for `owies-israa` |

They only add tables and a column, so the previous release's binary still runs on the migrated database. Rolling back would let any invitation be published without a package, but no data is lost.

## Routes

No new routes; the account page's existing update takes the currency. The invitation's page (`wishes::index`) and the builder (`invitations::edit`) get `package` and `packages` props, and the wish form gets the attachments and the room left from the page's props. Console: `package:grant`, `package:end`, `package:list` and `currency:rate`.

## Affected files

| File | Change |
| --- | --- |
| `src/models/package.rs`, `src/models/entitlement.rs` | New: models, factories, `Limits`, `Entitlements`, prices |
| `src/support/money.rs` | New: SAR amounts, the shown currencies, their symbols and rates, and the rounding |
| `src/models/user.rs`, `src/http/handlers/account/`, `resources/js/pages/Account.vue` | The currency an account sees prices in |
| `src/console/currency_rate.rs` | New: `currency:rate` |
| `src/models/invitation.rs` | `entitlements()`, `publishing_problems` |
| `src/http/handlers/dashboard/theme.rs`, `theme_settings.rs`, `photos.rs`, `music.rs`, `wishes.rs`, `invitations.rs` | The check and the props |
| `src/http/handlers/wishes.rs`, `invitation.rs` | Guest limits and props |
| `src/console/packages.rs` | New: `package:grant`, `package:end`, `package:list` |
| `resources/js/pages/Dashboard/lifecycle/PackagePanel.vue` | New: the package and the list |
| `resources/js/pages/Dashboard/builder/ThemePicker.vue`, `ThemeSettings.vue`, `PhotoAndMusic.vue` | Marks what the package doesn't include |
| `resources/js/components/WishForm.vue`, `WishMediaPicker.vue` | Only the allowed attachments; the `full` message |
| `README.md`, `AGENTS.md`, `docs/backlog.md`, this file | The packages, the rules, the commands |

## Acceptance criteria

- An invitation without a package can be built and previewed in every theme, but not published; the dashboard says why.
- `package:grant` activates a package. The invitation can then be published, and expires when the package's period ends.
- Editing a package changes no purchase made before.
- Prices show in SAR, and beside them, approximately, in the account's chosen currency, when its rate is less than 30 days old.
- With a package active, the server refuses a theme, look, photo or music the package doesn't include, whatever the browser sends.
- Guests can't send an attachment the package doesn't include, nor a wish past the package's limit.
- An upgrade charges the difference, keeps the later end and ends the old entitlement as upgraded.
- A refund or cancellation unpublishes the invitation and deletes nothing.
- Owies & Israa's invitation keeps everything, with no end, and its 49 wishes.
- The isolation tests cover entitlements: one account's package never shows or applies to another's invitation.

## Test scenarios

- Publishing with no package, with a package that doesn't include the theme, the look, the photo or the music, and with one that does.
- The builder's choices with and without a package; a forged request for a theme outside the package.
- A package's price and limits edited after a grant; the entitlement keeps the old ones.
- SAR amounts read from `package:grant` (`99`, `99.50`, and refused: `99.555`, `-1`, `abc`) and shown.
- A converted price in a pegged currency, in a floating one, with a rate 31 days old (not shown), and with none chosen; in Arabic and English.
- `currency:rate` for a currency that isn't shown, and with a rate of zero or less.
- Wishes up to and past the limit; attachments of each kind for each package; an existing wish edited after the limit is reached.
- `package:grant` for an unknown slug or package, twice, and as an upgrade; `package:end` with each reason, declined at the prompt and with `--force`.
- Expiry at the end of the period, with `app.travel_to`; publishing again after a new grant.
- The migration on a copy of the production database: the complimentary entitlement and nothing else changed.
- Dashboard pages of two accounts: each sees only its own package.

## Pull requests

1. **Packages and entitlements** (P5-1, P5-2, P5-3): the tables, the models, the proposed packages, Owies & Israa's complimentary entitlement, and `package:grant` and `package:list`.
2. **One entitlement check** (P5-4): publishing, the builder's choices, the package panel and the builder's marks.
3. **Guests' limits** (P5-4): wishes and attachments.
4. **Upgrades, refunds, cancellation and expiry** (P5-5, P5-6): the upgrade path, `package:end`, the written rules.
5. **Browser check and docs.**

Each follows the usual process: a review, the fixes, green CI, then merged into `saas`. It is released to `main` with your approval.

## Decisions to confirm

| Decision | Proposed |
| --- | --- |
| Packages and prices (P5-1) | The three above, in SAR |
| Currencies | Stored and charged in SAR only; shown approximately in AED, QAR, KWD, BHD, OMR, EGP, SDG, LYD, TND, DZD and MAD |
| Exchange rates | Pegged Gulf rates fixed in the migration; the rest set by the operator with `currency:rate`, hidden after 30 days |
| Which currency a customer sees | SAR, and beside it the one their account chooses |
| Basic's themes | Gold, Minimal, Blush, Pearl, Lavender, Olive, Kraft, Letterpress |
| Where packages live | A table, editable later from the administration |
| Before a package | Build and preview everything; publishing needs a package |
| When the period starts | At activation |
| Upgrades | To a pricier package for the difference; no downgrades |
| Refunds | In full within 7 days if never published; otherwise at the operator's discretion |
| Invitations per account | Still `INVITATIONS_PER_ACCOUNT`, as drafts are free |
| RSVP and storage limits | Recorded now, enforced in Phases 7 and 8 |

## Risks

- **Owies & Israa's invitation losing anything.** The migration grants it everything with no end, and a test runs the migration on a copy of the production database.
- **A limit enforced only in the browser.** Every check is in `Entitlements`, on the server, with a test that sends the request directly.
- **A rule spread across handlers.** Only `Entitlements` reads limits; handlers ask it questions.
- **A stale or wrong rate misleading a customer.** Converted prices are labelled approximate, the charge is always in SAR, and a rate older than 30 days isn't shown.
- **A payment provider that can't charge SAR.** Phase 6 picks a provider that can; the plan for it confirms this first.
- **Prices in the database diverging from what's shown.** The dashboard reads them from the same table, and purchases keep their own copy.
