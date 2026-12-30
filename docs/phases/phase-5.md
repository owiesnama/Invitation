# Phase 5 plan: packages and entitlements

Status: implemented in #47, #48, #49, #50, #51 and #52, in that order of the plan's pull requests. Approved on 2026-12-30, with the decisions as proposed; revised after its review (see [Review of #46](#review-of-46)). Covers backlog items P5-1 to P5-6 and requirements PAY-1 to PAY-5, PAY-10 and PAY-11.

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
- **`Limits`**, in `src/models/package.rs`. "Every theme" and "no limit" are written as `null`:

  | Limit | Meaning | Enforced |
  | --- | --- | --- |
  | `themes` | the themes it allows, or `null` for every theme | this phase |
  | `looks` | whether the couple may choose a theme's palette and font | this phase |
  | `music` | whether the invitation may play music | this phase |
  | `wish_media` | which attachments guests may send: photo, voice note, video | this phase |
  | `wishes` | how many wishes the invitation may have, or `null` | this phase |
  | `rsvps` | how many guests may answer, or `null` | Phase 7 |
  | `storage_megabytes` | the invitation's total storage, or `null` | Phase 8 |
  | `days` | how long the invitation stays up after activation, or `null` for no end | this phase |

  Every package allows the photo, so there is no limit for it until one doesn't. Every package must include `gold`, the theme an invitation falls back to.
- **A field an older snapshot lacks** reads as no limit: a package sold before a limit existed can't have promised less. A snapshot that doesn't read at all is logged as an error and treated the same way, so it never closes a live invitation. A test reads a snapshot of today's shape after a field is added.
- **The packages proposed** are below. A migration adds them, and changing them later is an edit to the table.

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
- **Prices are also shown in Gulf and North African currencies**, as an approximation beside the SAR price, such as «99 ر.س (≈ 96 ر.ق)». Nothing is ever charged or stored in them.
  - Gulf: AED, QAR, KWD, BHD and OMR.
  - North Africa: EGP, SDG, LYD, TND, DZD and MAD.
- **Exchange rates** are in an `exchange_rates` table: the currency, its rate per SAR as an integer in millionths (QAR's 0.970667 is `970667`), whether it's `fixed`, and when it was set.
  - **Fixed:** AED, QAR, BHD and OMR are pegged to the US dollar, as SAR is, so the migration sets their rates as fixed: 0.979333, 0.970667, 0.100267 and 0.102533 per SAR. A fixed rate is always shown, and `currency:rate` changes one only with `--force`.
  - **Set by the operator:** the others aren't pegged to the dollar. KWD and MAD follow currency baskets, LYD the IMF's SDR, and EGP, SDG, TND and DZD the market. The operator sets them with `currency:rate EGP 13.25`, and one older than 30 days isn't shown, so a stale price is never presented. For SDG, whose official and market rates are far apart, the operator enters the rate customers actually pay.
  - No rate service is called, so the app gains no outside dependency.
- **Showing a converted price:** it's rounded to a whole unit, or to one decimal for KWD, BHD and OMR, which are each worth more than 10 SAR. It's labelled approximate («تقريباً», "approx."), and written with the currency's own symbol and the reader's digits.
- **Which currency is shown:** each account chooses one on its account page, or none, which shows SAR alone. Until Phase 9's marketing site, only the dashboard shows prices.
- Prices are shown in Arabic only for now, as the dashboard is; English comes with Phase 9's marketing site.
- `src/support/money.rs` holds the currencies, their symbols in Arabic and English, and the rounding. It is the only code that turns halalas into text.

### Purchases and the snapshot (P5-3, PAY-3)

- **An `entitlements` table**, one row each time a package is activated for an invitation. Each row records:
  - the invitation, and the package, which is empty for a complimentary one;
  - **the snapshot**: the package's names, its SAR price and its limits as they were, as JSON;
  - what was paid, in SAR halalas;
  - how it came: `manual` (by the operator), `complimentary` and, in Phase 6, `order`;
  - a note, required, saying who granted it and why. A console command has no signed-in user, so the note and a log line are the record until Phase 10's audit log;
  - when it started;
  - when and why it ended, if it has: `upgraded`, `lapsed`, `refunded` or `cancelled`.
- **Only the snapshot counts.** Everything after activation reads the row's own limits, never the package's current ones.
- **An invitation has at most one entitlement that hasn't ended.** A partial unique index keeps it, written as raw SQL in the migration, since the schema builder has none: `CREATE UNIQUE INDEX entitlements_active ON entitlements (invitation_id) WHERE ended_at IS NULL`.
- **The invitation's `expires_at` is the one end date.** An entitlement stores when it started, and its snapshot how many days it gives; activation and upgrades set `expires_at` from them. `invitation:expire` stays the operator's override, and refuses an invitation with a package unless given `--force`.
- **Owies & Israa's invitation** gets a `complimentary` entitlement in the migration, with no package, every limit `null` and no end. The insert does nothing on a database without `owies-israa`, such as a fresh one. Its guests notice nothing, and its wishes stay open (`wishes_stay_open`) as before.
- **Copies** (`Invitation::copy_for`) start without a package: a package belongs to the invitation it was bought for.
- **Deleting** an invitation deletes its entitlements, in `Invitation::delete_rows` beside its other rows. The delete forms warn, when there is a package, that it goes with the invitation and isn't refunded. Phase 6 decides how orders and receipts outlive it (PAY-9).

### One entitlement check (P5-4, PAY-4)

- **`Allowance`** (`src/models/entitlement.rs`) is what an invitation may use, loaded with `invitation.allowance().await`. It is one type for both cases, so no handler branches on whether there is a package:
  - with an active entitlement, it answers from the snapshot;
  - with none, it allows everything, so the couple can try anything in the private preview, and it says publishing needs a package.

  Every check asks it: `allows_theme`, `allows_looks`, `allows_music`, `allows_media(kind)`, `is_full(sent)` and `can_publish`. No other code reads limits.
- **What isn't included isn't shown.** When the package excludes looks, `Invitation::look` gives the theme's default; when it excludes music, the page plays none. So a look or a piece chosen before buying never blocks publishing, and the couple has nothing to undo.
- **Publishing** (PUB-4): `publishing_problems` loads the allowance, so `dashboard/publication.rs` awaits it, and adds:
  - `package` when there is none;
  - `theme` when the active theme (`active_theme()`, which falls back to `gold`) isn't in the package.
- **Choosing**, once a package is active: the server refuses a theme, a look or a piece of music the package doesn't include, with a validation error naming the package, at `theme`, `theme_settings` and `music`. It always accepts going back: the default look, `music=none`, and removing the photo.
- **Guests** (the wish form):
  - an attachment of a kind the package doesn't include is refused, when a wish is sent or edited;
  - **wishes** counts every row the invitation has: pending, approved, rejected and private. A wish the couple deletes frees its place. Once the count reaches the package's limit, new wishes are refused with `full`, and the form says so in both languages. Two guests sending at the same moment can pass the limit by one, as with the per-account limit;
  - a guest may still edit their own wish after the limit;
  - wishes already sent are never touched;
  - the page tells the form only whether it's full and which attachments are allowed, never how many wishes there are.
- **What the couple sees:**
  - the invitation's page shows its package, what it includes and when it ends, or, without one, the packages and their prices, with a note that the platform activates them for now. It warns when the package ends before the wedding day plus the 30 days wishes stay open;
  - the builder marks the themes and options the active package doesn't include, and, without a package, the cheapest package that includes each theme.
- **Tests:** `InvitationFactory` keeps making invitations with no package, which the allowance treats as allowing everything. A `with_package(slug)` state grants one.
- **Invitations per account** stay limited by `INVITATIONS_PER_ACCOUNT`: drafts are free, so the limit stops anyone filling the database. Packages are per invitation (PAY-1), not per account.

### Activation, the period and upgrades (P5-5, PAY-5, PAY-10)

- **Activation** is a console command for the operator, `package:grant {slug} {package} --paid=AMOUNT --note=TEXT`, with the amount in SAR as written, such as `99` or `99.50`.
  - It snapshots the package, records the payment and sets `expires_at` to the start plus the package's days, or no end.
  - It warns when the period ends before the wedding day plus the 30 days wishes stay open.
  - `--paid` records what was actually paid. The command shows the price due and asks for confirmation when they differ.
  - Phase 6 activates through the same function after a verified payment, and Phase 10 adds the administrator's button.
- **The period starts at activation**, not at the wedding day. A couple usually buys weeks before their day. A fixed end also never moves when the couple changes their day.
- **Buying again after a lapse:** a grant on an invitation whose package has lapsed ends that entitlement as `lapsed`, then starts a new one at full price. If the invitation was published, it becomes unpublished, so it reaches guests again only through the publishing check, against what the new package includes.
- **Upgrades** go to a package with a higher price, for the difference between the two packages' prices: the new snapshot's less the current one's. That stays right after several upgrades.
  - The current entitlement ends as `upgraded` and the new one starts.
  - The period still counts from the first entitlement's start: Basic bought on day 0 and upgraded to Standard runs to day 180. If either package has no end, neither does the upgrade.
  - There are no downgrades.
- **`package:list`** shows the packages, and each invitation's package and its end.

### Refunds, cancellation and expiry (P5-6, PAY-11)

The rules, written into the README and the package panel:

- **Expiry:** when the period ends, the invitation expires as in Phase 4. Guests see the closed page, and the couple keeps its dashboard and wishes. Buying again starts a new period, as above.
- **Refund:** `package:end {slug} --reason=refunded --note=TEXT` ends the active entitlement and clears `expires_at`.
  - If the invitation was published, it becomes unpublished; a draft stays a draft. Nothing is deleted, and it can be published again with a new package.
  - A refund is due in full within 7 days of activation if the invitation was never published, and otherwise at the operator's discretion.
  - It covers the active entitlement's payment; payments for the earlier entitlements of an upgrade are refunded by the same rule, each on its own.
  - Phase 6 makes the refund itself with the provider.
- **Cancellation:** `--reason=cancelled` is for the operator ending a package without a refund, for example after abuse. It has the same effect.
- **Both** ask for confirmation, are logged, and refuse an invitation that `Hosts::is_kept` protects unless given `--force`.

## Database changes

| Migration | Change |
| --- | --- |
| `create_packages_table` | `packages`, with the three proposed packages |
| `create_entitlements_table` | `entitlements`, with a foreign key to `invitations` that cascades on delete and a nullable one to `packages` that doesn't; the partial unique index, in raw SQL; the complimentary entitlement for `owies-israa` if it exists |
| `create_exchange_rates_table` | `exchange_rates`, with the fixed Gulf rates |
| `add_currency_to_users_table` | `users.currency`, the currency an account sees prices in beside SAR, empty by default |

They only add tables and a column, so the previous release's binary still runs on the migrated database. Rolling back would let any invitation be published without a package, but no data is lost.

## Routes

- `PATCH /account/currency`, by a new `account::currency::update` handler; the profile form requires the name, so the currency has its own.
- The invitation's page (`wishes::index`) and the builder (`invitations::edit`) get `package` and `packages` props. The invitation's page for guests gets `wishes_full` and the allowed attachments.
- Console: `package:grant`, `package:end`, `package:list` and `currency:rate`.

## Affected files

| File | Change |
| --- | --- |
| `src/models/package.rs`, `src/models/entitlement.rs`, `src/models/mod.rs` | New: models, factories, `Limits`, `Allowance` |
| `src/models/invitation.rs` | `allowance()`, `publishing_problems`, `look`, `delete_rows` |
| `src/http/handlers/dashboard/publication.rs` | Awaits the publishing check |
| `src/http/handlers/dashboard/theme.rs`, `theme_settings.rs`, `music.rs`, `wishes.rs`, `invitations.rs` | The check and the props; the "until packages" comment in `invitations.rs` |
| `src/http/handlers/wishes.rs`, `invitation.rs` | Guests' limits, music, and props |
| `src/http/handlers/account/currency.rs`, `src/routes/web.rs` | New: the account's currency |
| `src/support/money.rs` | New: SAR amounts, the shown currencies, their symbols and rates, and the rounding |
| `src/console/packages.rs`, `src/console/currency_rate.rs`, `src/console/mod.rs` | New: `package:grant`, `package:end`, `package:list`, `currency:rate` |
| `src/console/expire_invitation.rs` | Refuses an invitation with a package unless `--force` |
| `src/config/services.rs` | The "until packages" comment on `INVITATIONS_PER_ACCOUNT` |
| `resources/js/pages/Dashboard/lifecycle/PackagePanel.vue`, `StatePanel.vue`, `Dashboard/Wishes.vue` | New panel; the `package` and `theme` problems worded |
| `resources/js/pages/Dashboard/Builder.vue`, `builder/ThemePicker.vue`, `ThemeSettings.vue`, `PhotoAndMusic.vue` | Marks what the package doesn't include |
| `resources/js/pages/Invitation.vue`, `resources/js/invitation/preview.ts`, `translations.ts` | The wish form's allowance and its messages |
| `resources/js/components/WishForm.vue`, `WishMediaPicker.vue` | Only the allowed attachments; the `full` message |
| `resources/js/pages/Account.vue`, `resources/js/types.ts` | The currency choice; the new props |
| `tests/` | The scenarios below |
| `README.md`, `AGENTS.md`, `docs/backlog.md`, this file | The packages, the rules, the commands |

## Acceptance criteria

- An invitation without a package can be built and previewed in every theme, but not published; the dashboard says why.
- `package:grant` activates a package. The invitation can then be published, and expires when the package's period ends.
- Editing a package changes no purchase made before.
- With a package active, the server refuses a theme, look or music the package doesn't include, whatever the browser sends, and always accepts going back to the defaults. A look or music chosen before buying is not shown under a package that excludes it.
- Guests can't send an attachment the package doesn't include, nor a new wish once the invitation has as many as its package allows.
- Buying again after a lapse starts a new period at full price and leaves the invitation unpublished until it passes the publishing check.
- An upgrade charges the difference between the two packages' prices, counts its period from the first start, and ends the old entitlement as upgraded.
- A refund or cancellation unpublishes a published invitation, leaves a draft a draft, and deletes nothing.
- Prices show in SAR, and beside them, approximately, in the account's chosen currency: always for a fixed rate, and for one set by the operator while it is less than 30 days old.
- Owies & Israa's invitation keeps everything, with no end, and every wish it has; guests can still send videos.
- The isolation tests cover entitlements: one account's package never shows or applies to another's invitation.

## Test scenarios

- Publishing with no package, with a package that doesn't include the theme, and with one that does.
- Basic with the default music and with a look chosen before buying: published, with neither shown.
- The builder's choices with and without a package; a forged request for a theme outside the package; going back to the default look and to no music under Basic.
- A package's price and limits edited after a grant; the entitlement keeps the old ones. A snapshot without a field added later.
- SAR amounts read from `package:grant` (`99`, `99.50`, and refused: `99.555`, `-1`, `abc`) and shown; `--paid` different from the price due.
- A converted price in a fixed currency more than 30 days after the migration (shown), in an operator-set one, with a rate 31 days old (not shown), in KWD with one decimal, and with no currency chosen; in Arabic and English.
- `currency:rate` for a currency that isn't shown, with a rate of zero or less, and on a fixed one with and without `--force`.
- Wishes up to and past the limit, counting pending, rejected and private ones; one deleted by the couple freeing a place; an existing wish edited after the limit, and given an attachment of a kind the package excludes.
- `package:grant` for an unknown slug or package, twice, as an upgrade, twice as an upgrade in a row, and after a lapse for the same and for a cheaper package.
- A grant after a lapse on a published invitation whose theme the new package doesn't include.
- A grant whose period ends before the wedding day plus 30 days.
- `package:end` with each reason, on a draft and on a published invitation, on a kept invitation with and without `--force`, and declined at the prompt.
- `invitation:expire` on an invitation with a package, with and without `--force`.
- Expiry at the end of the period, with `app.travel_to`.
- A copy of an invitation that has a package; deleting an invitation and an account that have entitlements.
- The migration on a copy of the production database: the complimentary entitlement and nothing else changed; on a fresh database, no entitlement.
- Dashboard pages of two accounts: each sees only its own package.

## Pull requests

1. **Packages and entitlements** (P5-1, P5-2, P5-3): the tables, the models, `Limits`, the proposed packages, Owies & Israa's complimentary entitlement, `package:grant` for a first grant (a second is refused until PR 5) and `package:list`, copies and deletion.
2. **One entitlement check** (P5-4): `Allowance`, publishing, the builder's choices, what isn't shown, the package panel without prices, the builder's marks, `invitation:expire`'s refusal.
3. **Guests' limits** (P5-4): wishes and attachments.
4. **Currencies**: `exchange_rates`, `money.rs`, `currency:rate`, the account's currency, and the prices in the package panel.
5. **Upgrades, lapses, refunds and cancellation** (P5-5, P5-6): a second grant as an upgrade or after a lapse, `package:end`, the written rules.
6. **Browser check and docs.**

Each follows the usual process: a review, the fixes, green CI, then merged into `saas`. It is released to `main` with your approval.

## Decisions to confirm

| Decision | Proposed |
| --- | --- |
| Packages and prices (P5-1) | The three above, in SAR |
| Currencies | Stored and charged in SAR only; shown approximately in AED, QAR, KWD, BHD, OMR, EGP, SDG, LYD, TND, DZD and MAD |
| Exchange rates | AED, QAR, BHD and OMR fixed in the migration; the rest set by the operator with `currency:rate`, hidden after 30 days |
| Which currency a customer sees | SAR, and beside it the one their account chooses |
| Basic's themes | Gold, Minimal, Blush, Pearl, Lavender, Olive, Kraft, Letterpress |
| Where packages live | A table, editable later from the administration |
| Before a package | Build and preview everything; publishing needs a package |
| When the period starts | At activation |
| Upgrades | To a pricier package for the difference between the two prices; the period counts from the first start; no downgrades |
| Refunds | In full within 7 days if never published; otherwise at the operator's discretion |
| Invitations per account | Still `INVITATIONS_PER_ACCOUNT`, as drafts are free |
| RSVP and storage limits | Recorded now, enforced in Phases 7 and 8 |

## Risks

- **Owies & Israa's invitation losing anything.** The migration grants it everything with no end, and a test runs the migration on a copy of the production database.
- **A limit enforced only in the browser.** Every check is in `Allowance`, on the server, with a test that sends the request directly.
- **A rule spread across handlers.** Only `Allowance` reads limits; handlers ask it questions, and none branches on whether there is a package.
- **Two end dates drifting apart.** `expires_at` is the only end; entitlements store their start and days.
- **A stale or wrong rate misleading a customer.** Converted prices are labelled approximate, the charge is always in SAR, and an operator-set rate older than 30 days isn't shown.
- **A payment provider that can't charge SAR.** Phase 6 picks a provider that can; the plan for it confirms this first.
- **Prices in the database diverging from what's shown.** The dashboard reads them from the same table, and purchases keep their own copy.

## Review of #46

A Fable review of the plan, before any code, found these; the decisions approved stayed as they were.

| Found | Now |
| --- | --- |
| Buying again after a lapse hit the one-active-entitlement index, and would have been read as an upgrade | A grant after a lapse ends the old one as `lapsed` and starts anew at full price |
| A grant on a lapsed, published invitation put it back in front of guests without the publishing check | It becomes unpublished first |
| Music defaults to the first piece, so every Basic invitation would have failed a `music` check, and a look chosen before buying couldn't be undone | What a package excludes isn't shown; going back to the defaults is always accepted; publishing checks only the package and the theme |
| A second upgrade would have been priced against the last difference paid | The difference between the two packages' prices; the period counts from the first start |
| The complimentary entitlement had no package; older snapshots would meet new fields | The package is nullable; a missing field reads as no limit |
| The 30-day rule would have hidden the pegged rates | Rates are marked fixed and always shown |
| Two end dates and two commands setting them | `expires_at` is the only end; `invitation:expire` needs `--force` on an invitation with a package |
| The example price (≈ 26 ر.ق) and whole-unit rounding of three-decimal currencies; "float" for basket currencies | ≈ 96 ر.ق, the four fixed rates written down, one decimal for KWD, BHD and OMR, and each currency's anchor named |
| No partial unique index in the schema builder | Raw SQL in the migration |
| Currencies in no pull request; a currency route and several files missing | Their own pull request; `PATCH /account/currency`; the files listed |
| "Wishes", copies, deletion, no package, `package:end` on a draft or a kept invitation, who granted it, the period before the wedding | Each defined in the design |
| A `photo` limit every package allows; `entitlements()` clashing with a relation's name | Dropped; `allowance()` |

## Browser check

Run in Chromium on 2026-12-30, against the app with its built assets, at 320, 390 and 1280 px, on a database of its own. It held a draft with no package, a published Basic invitation, one whose Basic snapshot allowed a single wish, one whose period had ended, and a complimentary one kept at `owies-israa.test`. Their owner's account chose QAR.

- **No package:** the panel offered the three packages at «99 ر.س (تقريباً 96 ر.ق)», «199 ر.س (تقريباً 193 ر.ق)» and «349 ر.س (تقريباً 339 ر.ق)», with what each includes, and the refund rule.
- **Choosing a currency:** choosing EGP on the account page said «حُفظت العملة». With no rate set the panel showed SAR alone; choosing QAR again brought its price back.
- **Basic:**
  - the panel showed what it includes, its end, the warning that it ends before the wishes close, and the upgrade hint;
  - the builder marked each theme outside it, and locked the looks and music with «ليس في باقتك»;
  - guests were offered a photo only.
- **Full:** a guest sent the one wish and kept their own form. A second guest saw «اكتمل عدد التهاني لهذه الدعوة» and no form.
- **Ended:** the panel said when it ended and how to bring it back, and guests saw the closed page.
- **Kept:**
  - the panel showed the complimentary package with no end, and no upgrade hint or refund rule;
  - `package:end` refused it without `--force`, and `package:grant` refused it as complimentary.
- **Operator:** an upgrade from Basic to Standard asked 100 SAR and kept the first start. A refund unpublished the invitation. Buying Basic again after the end unpublished it until it is published again.
- **Everywhere:** no page was wider than the screen, and no page logged an error.

Found and fixed here:

- After a package had ended, the panel still warned that it ends before the wishes close.
- A package with no end said «لا تنتهي» twice. The active package's list no longer gives its period, which the sentence below it states from the invitation's real end, so the two can't disagree after an upgrade or `invitation:expire`.
