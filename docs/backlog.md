# Backlog

The work items for the [roadmap](roadmap.md), with their status. Requirement IDs (ACC-1, INV-3, ...) refer to the [product requirements](prd.md).

Update this file in the same pull request that changes an item's status. When a phase is planned, its items are split into pull-request-sized tasks here before any code is written.

Status: `Done` (merged into `saas`), `In review` (pull request open), `In progress`, `Ready` (planned and approved), `To do` (not yet planned), `Blocked`, `Deferred` (approved to wait until a later plan).

## Progress

| Phase | Items | Done |
| --- | --- | --- |
| 0. Repository stabilization | 8 | 8 |
| 1. Invitation domain and multi-tenancy | 10 | 10 |
| 2. Customer accounts | 8 | 8 |
| 3. Invitation builder | 7 | 7 |
| 4. Publishing and lifecycle | 8 | 8 |
| 5. Packages and entitlements | 6 | 6 |
| 6. Payments and checkout | 9 | 1 |
| 7. Guests and event management | 6 | 6 |
| 8. Media and storage | 6 | 5 |
| 9. Platform identity, dashboard and marketing site | 18 | 7 |
| 9a. Occasions beyond weddings | 7 | 7 |
| 9b. Guided builder and guest journey | 14 | 0 |
| 10. Platform administration | 6 | 0 |
| 11. Production readiness | 11 | 0 |

## Phase 0: Repository stabilization

| ID | Item | Status | Pull request |
| --- | --- | --- | --- |
| P0-1 | Guests keep their message or attachment private | Done | #5 |
| P0-2 | The invitation's design is a swappable theme | Done | #6 |
| P0-3 | Couple-editable content with live preview, 20 themes, share card per theme | Done | #7 |
| P0-4 | Roadmap, product requirements and this backlog | Done | #8 |
| P0-5 | Require Rust 1.99: already enforced by `rust-version` in `Cargo.toml`, which stops older compilers with a clear error; no toolchain file, so newer compilers keep working | Done | #9 |
| P0-6 | List the single-event assumptions Phase 1 removes (see below) | Done | #8 |
| P0-7 | Back up and restore the live database and attachments (`deploy/backup.sh`, README), tested by restoring a wish written while the app ran | Done | #9 |
| P0-8 | Check the Gold theme matches the live design: same page apart from the wish form's new privacy choice (#5); the preview description drops "، الرياض" and the preview picture becomes the drawn card | Done | #9 |

### Single-event assumptions to remove in Phase 1

- The wedding details and the chosen theme are single site-wide rows in `settings` (`src/support/wedding.rs`, `src/support/themes.rs`).
- `wishes` has no invitation column, and attachments share one `wishes/` folder.
- Share cards share one `share-cards/` folder (`src/support/share_card.rs`).
- A guest's session remembers one wish id for the whole site (`src/http/handlers/wishes.rs`).
- The invitation is served at `/`, its share card at `/og-card.jpg` and the admin at `/admin` (`src/routes/web.rs`).
- Every user account is an administrator; nothing records who owns what.
- `AGENTS.md`, the README and the page title describe one couple's wedding.

## Phase 1: Invitation domain and multi-tenancy

Plan: [phases/phase-1.md](phases/phase-1.md) (approved). The review of #11 and its fixes are in the plan's [review findings](phases/phase-1.md#review-findings). Phase 1 passed its final review and is done.

| ID | Item | Requirements | Status |
| --- | --- | --- | --- |
| P1-1 | Decide the URL scheme and where the live invitation lives (one subdomain per invitation on a new domain; the live invitation keeps its current domain) | decisions | Done |
| P1-2 | `invitations` table with owner, slug, details, theme and share card | INV-1 | Done (#11) |
| P1-3 | Wishes and attachments belong to an invitation | INV-1, MED-1 | Done (#11) |
| P1-4 | Routes resolve the invitation from the subdomain; queries scoped to it | INV-2 | Done (#11) |
| P1-5 | Customer dashboard at `/dashboard` (today's `/admin`), linked from the platform home page when signed in; ownership policy on every action | INV-2 | Done (#11) |
| P1-6 | Guest sessions kept per invitation | GST-6 | Done (#11) |
| P1-7 | Attachments, share cards and cache keys stored per invitation | MED-1 | Done (#11) |
| P1-8 | Migrate the live wedding, its wishes and attachments into the first invitation, still served at its current domain | INV-10 | Done (#11) |
| P1-9 | Cross-invitation isolation tests | NFR-1 | Done (#11) |
| P1-10 | Update `AGENTS.md` and the README for many invitations | | Done (#11) |

## Phase 2: Customer accounts

Plan: [phases/phase-2.md](phases/phase-2.md) (approved).

| ID | Item | Requirements | Status |
| --- | --- | --- | --- |
| P2-1 | Sign up, sign in, sign out | ACC-1, ACC-2 | Done (#14) |
| P2-2 | Email verification and password reset; a reset ends existing known-device exemptions ([plan](phases/phase-2.md#rate-limits-p2-7)) | ACC-1, ACC-2 | Done (#14, #15) |
| P2-3 | Account settings and account deletion; password change, email change, "sign out other devices" and deletion end existing known-device exemptions ([plan](phases/phase-2.md#rate-limits-p2-7)) | ACC-3, ACC-8 | Done (#16) |
| P2-4 | Customer dashboard; each invitation's state is shown once states exist (P4-2) | ACC-5 | Done (#17) |
| P2-5 | Onboarding: for now the empty dashboard's welcome; the guided first invitation comes with the builder (Phase 3) | ACC-4 | Done (#17) |
| P2-6 | Separate customer and administrator roles | ACC-6 | Done (#13) |
| P2-7 | Rate limits on authentication forms | ACC-7 | Done (#13, #14, #15, #16) |
| P2-8 | A form on another site that posts to the platform signs the user out: the browser withholds the `Lax` session cookie on the cross-site post, the request is refused with 419 (403 with `X-CSRF-Error` since `laravel-rust` 0.3) and its response replaces the session cookie (found in the Phase 1 review) | ACC-7 | Done (#13) |

## Phase 3: Invitation builder

Plan: [phases/phase-3.md](phases/phase-3.md) (approved; the browser check and what waits are recorded there). Six pull requests: create and delete (P3-1), the builder with drafts and previews (P3-2, P3-6, P3-7), theme settings (P3-3, P3-4), photo, music and every theme with any data (P3-5), duplicate (P3-1), and the browser check and docs.

| ID | Item | Requirements | Status |
| --- | --- | --- | --- |
| P3-1 | Create, edit, duplicate and delete invitations; the empty dashboard leads a new customer into creating the first | INV-3, ACC-4 | Done: create and delete (#23), edit (#24), duplicate (#27) |
| P3-2 | Move today's details editor and live preview into the per-invitation builder | INV-5, INV-8 | Done: the builder (#24), photo and music (#26), the browser check (#28) |
| P3-3 | Theme choice per invitation | INV-4 | Done (#25); limiting themes to a package waits for Phase 5 |
| P3-4 | Theme settings (colours, fonts) | INV-6 | Done (#25) |
| P3-5 | Images and music | INV-7 | Done (#26); a gallery waits for packages, uploaded songs for Phase 8 |
| P3-6 | Desktop preview alongside the phone preview | INV-8 | Done (#24) |
| P3-7 | Drafts and publish-time validation | INV-9 | Done (#24) |

## Phase 4: Publishing and lifecycle

Plan: [phases/phase-4.md](phases/phase-4.md) (approved). Six pull requests: states, publishing and the private preview (P4-2, P4-3, P4-4), invitation subdomains (P4-0), changing the subdomain (P4-1), sharing (P4-5, P4-6), after the event and expiry (P4-7), and the browser check and docs (#43, recorded in the plan).

| ID | Item | Requirements | Status |
| --- | --- | --- | --- |
| P4-0 | Register the platform domain with a DNS provider that supports wildcard certificates | decisions | Done: `marhab.app`, DNS on Cloudflare, serves the platform and, with a Let's Encrypt wildcard certificate checked over DNS, invitation subdomains (#44) |
| P4-1 | Subdomain per invitation, editable slug with reserved names, redirect after a slug change | PUB-1 | Done: the slug change and redirects (#37); subdomains served, the kept invitation's subdomain sending guests to its own domain (#44) |
| P4-2 | Invitation states and transitions, shown on the dashboard; must land before sign-up opens, since Phase 3's invitations are public from creation | PUB-2, ACC-5 | Done (#35); what guests see after expiry is P4-7 |
| P4-3 | Private preview for the owner | PUB-3 | Done (#35) |
| P4-4 | Publishing eligibility | PUB-4 | Done (#35); the active package joins the same check in Phase 5 |
| P4-5 | Open Graph tags and share card per invitation | PUB-6 | Done (#39): they already followed the host; now checked at a subdomain, after a slug change and while hidden |
| P4-6 | WhatsApp and copy-link sharing | PUB-7 | Done (#39) |
| P4-7 | After-event and expiry behaviour | PUB-8 | Done (#41) |

## Phase 5: Packages and entitlements

Plan: [phases/phase-5.md](phases/phase-5.md) (approved; done, with its browser check in #52). Six pull requests: packages and entitlements (P5-1, P5-2, P5-3), one entitlement check (P5-4), guests' limits (P5-4), currencies, upgrades, lapses, refunds and cancellation (P5-5, P5-6), and the browser check and docs.

| ID | Item | Requirements | Status |
| --- | --- | --- | --- |
| P5-1 | Decide packages and prices | open decisions | Done (#46) |
| P5-2 | Packages with price, currency and limits | PAY-1, PAY-2 | Done: packages priced in SAR with their limits (#47), prices shown in the account's currency (#50) |
| P5-3 | Purchase-time package snapshot | PAY-3 | Done (#47) |
| P5-4 | One entitlement check used everywhere | PAY-4 | Done: publishing and the builder's choices (#48), guests' limits (#49) |
| P5-5 | Activation and upgrades | PAY-5 | Done: activation (#47), upgrades and buying again after a lapse (#51) |
| P5-6 | Refund, cancellation and expiry rules | PAY-11 | Done (#51) |

## Phase 6: Payments and checkout

Plan: [phases/phase-6.md](phases/phase-6.md) (written on 2027-01-01 and revised after its review, #91; approved by the owner on 2027-01-01, with the refund rule decided; built after Phase 9 and before Phase 9b, released after Phase 9's site release). Nine pull requests: orders, the settings and the policies (P6-2, merged before Phase 9's site release; the owner then moved the policies' Paddle passages out on 2027-01-01, so they are approved for the site's release and again when pull request 8 puts them back), the Paddle client (P6-3), then, once the gate is settled with the Paddle account first, applying Paddle's state and signed webhooks (P6-4), checkout for admins first (P6-3, P6-9), interrupted checkout and reconciliation (P6-5, P6-8), purchase history and receipts (P6-6), refunds and manual activation (P6-7), open checkout and its words (P6-9), and the sandbox gate on staging or the developer's machine, browser check and docs. Checkout opens to customers only after the owner's live test, with `CHECKOUT=open`. Revised on 2027-01-02: dollar prices, a Paddle catalog and the visitor's currency (P6-10 to P6-12), three pull requests built before the gate.

| ID | Item | Requirements | Status |
| --- | --- | --- | --- |
| P6-1 | Choose the payment provider | open decisions | Done: Paddle, chosen by the owner on 2027-01-01 |
| P6-2 | Orders and payment records | PAY-6 | Done (#92, pull request 1 of the plan): the `orders` and `payment_events` tables, with every key but the package's set to null on delete so orders outlive their invitation, account and entitlement; `Order` with its forward-only statuses (`may_become`) and factory, and `PaymentEvent`; `EntitlementSource::Order`, `quote` and `grant_as_quoted` on the order's own snapshot, and `end_by_id`; `money::charged` (USD at the 3.75 peg until SAR is found to be charged); `CHECKOUT` (default `requests`) and the `PADDLE_*` settings with their startup warning; deleting keeps orders and cancels an open one; the three policies rewritten true in every `CHECKOUT` state, with owner markers, and the owner's refund rule (14 days, never published, no RSVPs, to confirm with Paddle) in `packageRules`, the FAQ and the README. Nothing calls Paddle yet. By the owner's decision of 2027-01-01 the policies' Paddle passages were then moved out (`policies-without-paddle`): they say online payment isn't offered yet, keep the refund rule for today's packages granted by hand (checked with Paddle before checkout), and can be approved for Phase 9's site release; pull request 8 (P6-9) restores #92's text from commit 84e5200 for the owner to approve again before `CHECKOUT=open` |
| P6-3 | Checkout with the provider | PAY-6 | In review (#93, pull request 2 of the plan): the Paddle client, `src/support/paddle.rs`, on the framework's HTTP client: create an order's transaction, read and cancel one, its invoice link, list and read adjustments (by page, in id order), and ask for a refund, at the sandbox or live API as `PADDLE_ENVIRONMENT` says, with a 10-second timeout, URLs logged by host only and the key in no error or `Debug`; each call tested with `client::fake()`. The fields it sends and reads are to confirm in the plan's sandbox run (`tests/paddle_sandbox.rs`, by hand), which answers the gate's items 2 to 8. P6-3 stays open after it: the checkout itself is pull request 4, after the gate Pull request 4 of the plan is in review: `orders::store`, `show` and `destroy`, `order_confirmations::store`, the order's page with Paddle.js, `/pay`, and the Package tab's pay buttons under `CHECKOUT` |
| P6-4 | Verified webhooks, idempotent and order-safe | PAY-7 | Done (#116, pull request 3 of the plan): `POST /api/webhooks/payment` at the platform's host, refused without Paddle's signature of the exact body and answered `503` without a secret; each event read from Paddle's API before anything changes (`Order::apply`, `Order::apply_adjustments`), kept once by its id in `payment_events`; activation from the order's snapshot in one database transaction; refunds and chargebacks ending only the package the order bought; the problems listed on the order |
| P6-5 | Interrupted checkout recovery | PAY-8 | To do |
| P6-6 | Purchase history and receipts | PAY-9 | To do |
| P6-7 | Manual activation by an administrator | PAY-10 | To do |
| P6-8 | Reconciliation and payment problem view | PAY-11 | To do |
| P6-9 | The journey the customer sees: choose, review the exact fee and what it includes, pay, see the package active, publish; pending, failed, cancelled, refunded and retry states in plain words; checkout replaces P9-9's request button, and no page claims automatic payment before it is deployed and tested (audit M-02); the choice must not sell a package that doesn't include the invitation's design without saying so, since no operator is in the loop to notice (today's Package tab offers Basic for a Standard-only design, Phase 9's browser check); the policies' Paddle passages come back with it (pull request 8, from #92's text at 84e5200), approved again by the owner before checkout opens | PAY-6, PAY-8, PAY-12 | To do |
| P6-10 | Dollar prices: Basic 5, Standard 15 and Premium 25 USD, stored, quoted and charged in US cents; what was granted in SAR stays as it was; rates per dollar, with SAR a shown currency; every page's words (the owner's decision of 2027-01-02, the plan's revision) | PAY-1 | In review (pull request A of the revision, approved by the owner on 2027-01-02): `packages.price` in US cents (500, 1500, 2500) by a migration; `Snapshot::currency` and `entitlements.paid_currency`, SAR for what was granted before, with `Snapshot::cents` at the peg for an upgrade from one (one that cost more than the new package isn't an upgrade); `money` writes dollars and the peg conversion of charges is gone; rates per dollar, with SAR the twelfth shown currency; the pages, the FAQ, pricing's structured data, the policies' drafts, the README and the PRD say dollars |
| P6-11 | The Paddle catalog: three products and six prices (each package, and each upgrade) made from the `packages` table by `paddle:catalog`, their ids kept per environment in `paddle_prices`, and sent on each transaction | PAY-6 | In review (pull request B). The sandbox's catalog was made on 2027-01-02 and the command recognises it |
| P6-12 | The visitor's currency: with none chosen, prices are also shown in the currency of the visitor's country, from `CF-IPCountry`, with Cloudflare's proxy turned on for `marhab.app` only and the privacy policy saying so | PAY-1 | To do (pull request C, released with the Cloudflare switch) |

## Phase 7: Guests and event management

Plan: [phases/phase-7.md](phases/phase-7.md) (approved, done). Six pull requests, #57 to #62: RSVPs (P7-2), the RSVP form in every theme (P7-2), the couple's RSVPs page and statistics (P7-2, P7-3), filters, search and pagination (P7-4, P7-1), CSV export (P7-5), and phones, the browser check and docs (P7-6).

| ID | Item | Requirements | Status |
| --- | --- | --- | --- |
| P7-1 | Keep wishes, attachments, privacy and moderation per invitation | GST-1 | Done (#60): private wishes stay in «الكل» and «الخاصة» and out of the status tabs when searching and paging, moderation returns to the filtered page, and searching never reaches another invitation's wishes, with tests; deleting and copies stay as #57 left them |
| P7-2 | RSVP with attendance and guest count | GST-2 | Done: guests' answers and edits, the couple's switch and the package's limit (#57), the form in every theme (#58), the couple's RSVPs page (#59) |
| P7-3 | Guest statistics | GST-3 | Done (#59): the RSVPs page's numbers and the strip on the invitation's page |
| P7-4 | Filtering, search and pagination | GST-4 | Done (#60): wishes searched by name and message, in their tabs or with an attachment, 20 a page; answers filtered by attending or declined and searched by name and note, 25 a page; filters kept across pages, a page past the last sent to the last |
| P7-5 | CSV export | GST-5 | Done (#61): every answer and every wish of the invitation as CSV from both lists, with Arabic headings, times in the wedding's time zone, private messages marked and attachments named, formulas neutralized, throttled to 10 a minute |
| P7-6 | Guest experience review on phones | NFR-4 | Done (#62): all 20 themes at 360 px with RSVPs on, in Arabic and English, and six at 320 and 390 px, through sending, changing, cancelling, declining, closing and the full limit, beside the wish form, and the couple's two lists at the same widths; fields at 16 px, and the shared forms' and the two lists' controls at 44 px. Open for the owner: a real iPhone (Safari's zoom, recording and upload in the wish form) and the CSV files in Windows Excel with a `;` list separator (TD-9) |

## Phase 8: Media and storage

Plan: [phases/phase-8.md](phases/phase-8.md) (approved). Eleven pull requests: sizes and usage (P8-6, #63), storage limits (P8-2, #64), guests' photos (P8-3, #65), audio and video checks, log-only (P8-3, #68), private media and caching (P8-4, TD-4, #71), quarantine of orphaned files (P8-5, TD-2, TD-5, #72), bounded deletes (TD-7, #73), retention, built and switched off (P8-5, #74), the schedule (#75), enforcing the audio and video checks (P8-3, still to come: it waits for the owner's phone recordings and a release's logs), and the browser check and docs. The owner's release steps are in [Production, step by step](phases/phase-8.md#production-step-by-step).

| ID | Item | Requirements | Status |
| --- | --- | --- | --- |
| P8-1 | Decide local disk or object storage | open decisions | Done: a private R2 bucket (`s3`), moved into through the `media` disk; backups keep a copy of it (#29) |
| P8-2 | Upload and total storage limits from the package | MED-2 | Done (#64): guests' attachments refused at `media` with `storage_full` when they don't fit, the text still sent without them; no attachments offered with less than 1 MB left; replacements no larger than the old file always taken, larger ones counted less it; the couple's photo under the same rule, removal always accepted; the upload limit per kind through `Allowance::upload_limit`, the same in every package |
| P8-3 | Content-based media validation | MED-3 | In progress (parts 1 and 2 of 3, #65 and #68): guests' photos decoded and re-encoded as the couple's photo is (upright, at most 2000 px, JPEG 85, no metadata), refused as unreadable when they don't decode, decoded one at a time with the bytes read after the turn, the turn held until the decoding ends even when the guest leaves, and refused as busy after 10 seconds without spending an upload, every cheaper check first; up to 64 MP and 20,000 px a side, a phone's panorama included, with what each format's decoder holds beside the picture (a progressive JPEG's coefficients, a WebP's own frame) reserved within the 256 MB budget, else refused for its dimensions. Voice notes and videos are checked by `src/support/media.rs` (MP4, M4A and MOV boxes, WebM's EBML header and Segment, Ogg's first pages and codecs, MP3's frames after its ID3 tags, and a video track in a voice note), reading headers only within 4 MB, after the rate limit; for now each file they would refuse is logged as `Media check would refuse …` and still stored, and a check that breaks fails no upload. To come, in Phase 8's tenth pull request: enforcing them once the owner's phone recordings (an iPhone with Safari, an Android phone with Chrome and Firefox, recorded in the page and from the gallery) and `grep "Media check would refuse"` over a release's logs pass |
| P8-4 | Private media access checks | MED-4 | Done (#71): who sees an attachment is unchanged and tested in every state (public, private, pending, rejected) as a stranger, the sender, from another invitation's host, and from the dashboard as the owner, another account and signed out, on open, expired, archived, unpublished and draft invitations. Approved public media is sent `Cache-Control: private, max-age=300`, the sender's unapproved or private media, everything from the dashboard and any answer that is not the file `private, no-store`, on `GET`, `HEAD` and ranges alike; no file is served from a presigned link; the browser check repeated the cases as a stranger, the sender, from another invitation's host and from the dashboard |
| P8-5 | Cleanup of replaced, orphaned and expired files | MED-5 | Done: quarantine (#72), bounded deletes (#73), retention (#74) and the schedule (#75). `storage:prune` lists the files in `invitations/{id}/` and `share-cards/{id}/` that nothing points to (an attachment no wish names, a photo other than the invitation's, a card other than the current one, anything of an invitation that doesn't exist), with sizes, and with `--move` moves those unchanged for 7 days into `pruned/{date}/{original key}`, reading each one's row and time again first; root `wishes/` is never listed, and kept and complimentary invitations are listed by name and never touched. It refuses on an empty database, a folder above the highest id the database has given, a named key missing from the listing, the `media` disk, and more than a quarter of the files looked at unless `--force`; a quarantine is deleted only after 30 days, by a run that isn't refused, and `--restore=DATE` moves one back. `storage:expire` emails the couple 76 days after their period and removes guests' attachments (names, messages, the couple's photo and the share card stay) only after a notice accepted by the mailer, to a confirmed address, at least 14 days before for the current period, 90 days after it at the earliest, whatever the invitation's status, never for kept or complimentary invitations or refunded and cancelled ones; `Invitation::set_expiry`, the one way the period changes, forgets the notice; the storage panel shows the day attachments will be removed or that they were. Built and switched off: while `STORAGE_EXPIRE` is off or the mailer is `log` it only lists. The schedule (`schedule:run`, one cron entry) runs `storage:prune --move --require-backup` daily at 01:00 UTC and `storage:expire` at 01:30, each holding a 12-hour lock, prune only while `STORAGE_PRUNE` is on and `BACKUP_PATH` set and expire only while `STORAGE_EXPIRE` is on, all off by default; the scheduled prune moves nothing without a backup from the last 26 hours, never `--force`, and a refused prune is reported as an error. In production, prune is turned on and retention stays off as in [Production, step by step](phases/phase-8.md#production-step-by-step) |
| P8-6 | Storage usage for the customer | MED-6 | Done (#63): each file's size recorded on upload and on copy, `storage:measure` for files from before, the storage panel on the invitation's dashboard page (used by kind against the package's storage, near at 80%, full with less than 1 MB left) and usage in `package:list`; checked in the browser at 360 and 1280 px, where the full panel's upgrade link became a 44 px control |

## Phase 9: Platform identity, dashboard and marketing site

Plan: [phases/phase-9.md](phases/phase-9.md) (approved; planned ahead of Phase 6, built after Phase 8 and before Phase 6; revised on 2027-01-01 for the [UX audit](audits/2027-01-ux-audit.md) and its reviews, the revision approved on 2027-01-01). Eleven pull requests, all merged: the identity's tokens, components and shell (P9-7, #78), the dashboard and builder in the new look (P9-7, #80), each invitation's tabs (P9-8, #81), asking for a package (P9-9, #82), the list and the account (P9-10, P9-11, #83), languages, the marketing layout and the landing page (P9-1, #84), gallery and live demos (P9-2, #85), pricing (P9-3, #86), help and legal pages (P9-4, P9-5, #87), search, counts and reserved names (P9-6, #88), and the browser check and docs (its [results](phases/phase-9.md#as-built-pr-11-the-browser-check)). MKT-5 covers the marketing pages: sign-in, sign-up and the dashboard stay Arabic in this phase. Done; the owner's release steps, the dashboard first and the site once the policies are approved, are in [Production, step by step](phases/phase-9.md#production-step-by-step).

| ID | Item | Requirements | Status |
| --- | --- | --- | --- |
| P9-7 | Platform identity: `ui` tokens beside the unchanged theme tokens, Tajawal for the interface and Aref Ruqaa only in the wordmark, components with contrast-tested states and 44 px controls, `PlatformLayout`; no invitation changes (audit M-12) | UX-1, NFR-4 | Done: the `ui` tokens and the self-hosted faces, `resources/js/platform/` (`Wordmark`, `Button`, `Field`, `Notice`, `Badge`, `Card`, `EmptyState`, `BilingualInput` moved there), `PlatformLayout` in place of `AdminLayout`, the sign-in, sign-up, verification and password pages, the account, `Error.vue`, `Home.vue`, `Admin/Home.vue` and `Closed.vue` (PR 1, #78); every page under `Dashboard/`, its `builder/` and `lifecycle/`, the owner's bar, the shell's full header, `StateBadge` replaced by `Badge`, the dashboard's controls at 44 px and the themes' Google Fonts only on the pages that draw a theme (PR 2); `tests/identity.rs` with no exemption but the pages that render a theme; the 20 themes and the invitation under the owner's bar identical to their screenshots from before |
| P9-8 | Each invitation's dashboard in six tabs, the bare address opening on what its state calls for and each action returning straight to its tab (audit M-04) | UX-2 | Done |
| P9-10 | The list of invitations, always shown, with picture, day, state, last change and next step (audit M-05) | UX-2, ACC-5 | Done: `/dashboard` always lists, each card with its share card, names, day, state badge, last change, the Overview's next step and «أكمل التصميم», «انسخ الرابط» or «إدارة الدعوة»; «أنشئ دعوة» the one primary button; deleting lands on the list (PR 5) |
| P9-11 | The account in four sections (audit M-15) | ACC-3 | Done: profile, security, packages and payments (links to each invitation's Package tab) and the danger zone, linked from the top, with the dashboard's header; the same forms and routes (PR 5) |
| P9-9 | Asking for a package from the Package tab, by WhatsApp or email, with the next step said; nothing stored, granted with `package:grant`; `SUPPORT_WHATSAPP` set in Forge at its release, the owner giving the number (audit M-02, closed beta) | PAY-12 | Done: **اطلب هذه الباقة** under each package the invitation can take, an upgrade for the difference, the message naming the package, the address and what is due; the `Support` settings and their startup warning; the overview's next step, the RSVP limit and full storage leading to it (PR 4). `SUPPORT_WHATSAPP` is set in Forge at its release |
| P9-1 | Landing page in the new look, honest about the closed beta while sign-up is closed (audit M-01) | MKT-1 | Done: the landing page at `/` and `/en` (hero, three steps, the private preview, what guests can do and the join section), «اطلب الانضمام» while `REGISTRATION_OPEN=false` leading through `/start` to the join section's WhatsApp and email links, «ابدأ مجاناً» otherwise; `Lang` and `Lang::path`, `MarketingLayout`, the server's head (title, description, canonical, `hreflang` alternates and `x-default`) with `serverHead`, the root view's `lang`, `dir` and indexing; signing out and deleting an account land on `/`; `Home` removed (PR 6). The gallery, pricing, help and legal pages add their own sections (P9-2 to P9-5) |
| P9-2 | Template gallery and live demos | MKT-1 | Done: the gallery at `/templates` and `/en/templates` with every theme's card, name, description, colours and the packages including it; each theme's demo at `/templates/{theme}` with `wedding::sample()`, forms that send nothing, its own bar and «استخدم هذا التصميم» through `/start`; the demo cards in two sizes under `share-cards/demos/`; the create page's theme picker from `?theme=`; the landing page's six themes and the header's link (PR 7) |
| P9-3 | Pricing page | MKT-2 | Done: `/pricing` and `/en/pricing` comparing the packages on sale (`Package::on_sale()`) in a table with row and column headers from the width three columns fit and a list per package on a phone, each line in the Package tab's words (`resources/js/packages.ts`, now bilingual and with a storage line); prices from `money` in SAR («99 ر.س», "99 SAR") and approximately in the visitor's currency (`?currency=`, else the account's, only while its rate is recent), offered from a select of the currencies with a recent rate; how to get a package now in the Package tab's steps, with no online payment and activation by hand said; «ابدأ مجاناً، وادفع عند النشر» through `/start`, «اطلب الانضمام» while sign-up is closed; the landing page's prices section, the gallery's link and the header's «الأسعار» / "Pricing" (PR 8) |
| P9-4 | FAQ, contact and support | MKT-3 | Done: `/help` and `/en/help` with thirteen questions written from what the app does (the closed beta, free design and preview, activation by hand with no online payment and no turnaround, the languages, the packages' periods, changes, the address, who sees wishes and RSVPs, attachments and, only while retention runs, their removal, after the wedding, refunds, deleting), as disclosures, and a contact section with the WhatsApp and email links from `SUPPORT_WHATSAPP` and `SUPPORT_EMAIL` (asking to join while sign-up is closed, «سنضيف وسيلة التواصل قريباً» with neither), no contact form; the landing page's first four questions; the header's «المساعدة» / "Help" and the footer's help, contact and policy links (PR 9) |
| P9-5 | Terms, privacy and refund policies | MKT-4 | Done: drafts of `/terms`, `/privacy` and `/refunds` in both languages from `resources/legal/*.json`, written from what the app stores, sets and does, with every fact only the owner can give marked «[للمالك: …]» / "[owner: …]"; while a marker or `approved: false` remains the page shows «مسودة: لم يُعتمد هذا النص بعد» and the markers highlighted, and is served `noindex`; `legal:check` fails until all three are approved, in CI into `main` (reporting only on other branches) and in `deploy/forge-deploy.sh` before migrating; sign-up links to the terms and privacy policy, pricing to the refund policy (PR 9). The owner fills the placeholders and approves the text before the site's release; until Phase 6's checkout the policies name no payment provider and say online payment isn't offered yet (the owner's decision of 2027-01-01, `policies-without-paddle`) |
| P9-6 | SEO and conversion tracking | MKT-6 | Done: every marketing page's head with Open Graph (`og:url`, `og:locale` and its alternate, the site's name and picture, `public/og.jpg` drawn from `resources/og/marhab.svg`, or a demo's card) and `twitter:card`; structured data: `Organization` and `WebSite` on the landing page, a `Product` per package on sale with its `Offer` in SAR (`money::sar_decimal`) on pricing, and the FAQ's `FAQPage` on help, the FAQ moved to the server so both say the same; `/sitemap.xml` (every indexable page in both languages with alternates, the demos, approved policies only) and `/robots.txt`, without sessions; `site_counts`, daily totals of views, starts (with `/start`'s `from` checked against the pages) and first publications by page, language and normalised source, without robots, cookies or anything about a person, a failed count swallowed; `site:stats`; the privacy policy describing the counts; `pricing`, `support`, `demo`, `templates`, `terms`, `privacy`, `refunds`, `start`, `pay`, `checkout` and `en` kept from new invitations (PR 10) |

### Homepage feedback of 2027-01-01

A first-impression review of the public site on a desktop, kept here as the point of reference for the landing page's later changes. The owner approved acting on it on 2027-01-01, ahead of the rest of Phase 6. Its ratings: brand identity 8.5/10, the Gold invitation 9/10, product concept 9/10, homepage 7/10, conversion potential 6.5/10, market potential 9/10. Its main point: the invitation is more impressive than the homepage makes it look, so let the product do the selling.

| ID | What it said | What we do | Status |
| --- | --- | --- | --- |
| P9-12 | Show the product at once: an interactive invitation in a phone in the hero | The Gold demo live in the hero's phone (`LivePhone.vue`, `/templates/gold?frame=1`, not counted as a view); a picture until it loads, by itself on a wide screen and on a tap on a phone | Done (#104) |
| P9-13 | Words with more feeling («فرحتكم تبدأ من أول دعوة») and two buttons, try and explore | «فرحتكما تبدأ من الدعوة», in the dual as the rest of the site, with «جرّبا دعوتكما الآن» and «استكشفا التصاميم» | Done (#104) |
| P9-14 | Less friction: let anyone see their own names and date before asking for access | Names and a day typed in the hero show in the phone, kept in the browser only; carried further by P9-18 | Done (#104) |
| P9-15 | Packages that feel worth more: voice and video, guestbook, RSVPs, music | The landing page's cards lead with guests' attachments, music, wishes and RSVPs, each only as its package includes it | Done (#104) |
| P9-16 | Trust: testimonials, published examples, a WhatsApp demonstration, privacy assurances | The guests' privacy section and an example of the link in a chat (`SharedLink.vue`). Testimonials and real invitations wait for couples who agree; none is invented | Done (#104) |
| P9-17 | Position Marhab as a wedding experience that preserves memories, with downloadable memories | Not claimed until it is true: after the keepsake (P9b-5), and a download of every photo, voice note and video together, which doesn't exist (the downloads today are CSV files) and could be the top package's benefit | To do |
| P9-18 | Follows P9-14: who likes the preview shouldn't start again | The names and day are kept in the browser for 30 days (`resources/js/tried.ts`, named in the privacy policy), written into the WhatsApp and email messages asking to join, and offered on the create page, whose invitation starts with them as its draft (`WeddingDraft::started`), each name in the language it was typed in; an occasion with one name takes only the day | Done (#107) |

## Phase 9a: Occasions beyond weddings

Plan: [phases/phase-9a.md](phases/phase-9a.md) (started on 2027-01-01 at the owner's request, ahead of the rest of Phase 6; its [progress](phases/phase-9a.md#progress) says what is next). Until it, every invitation was a wedding: a groom and a bride always required, and wedding words for guests whatever the title said. Found by the owner on 2027-01-01, who agreed the seven occasions, the two parts and the order. Part 1, the couple occasions (خطوبة, عقد قران), is P9a-1 to P9a-3; part 2, the one-name ones (تخرج, عيد ميلاد, مولود / عقيقة, مناسبة أخرى), is P9a-4 to P9a-7. Part 1 is one pull request (#105), P9a-4 to P9a-6 a second (#106), both released on 2027-01-01 (#108), and P9a-7 a third (#111), released on 2027-01-02 (#113). Existing weddings don't change.

| ID | Item | Requirements | Status |
| --- | --- | --- | --- |
| P9a-1 | `Occasion` on the invitation's row (default `wedding`), starter text by occasion, copied with the invitation, and only the released occasions accepted | INV-11 | Done (#105) |
| P9a-2 | Guests' words by occasion in both languages: the forms' messages, headings, titles, link preview, calendar, closed page and email; the marriage verse that 19 themes print moved to one place and shown only where it suits; weddings word for word as today | INV-13 | Done (#105) |
| P9a-3 | «نوع المناسبة» first on the create page and in the builder, changeable until first published; the dashboard's words; opens خطوبة and عقد قران | INV-11, INV-13 | Done (#105) |
| P9a-4 | One-name details (`honoree`), required by the invitation's own occasion on the server; `names` for themes; the builder's names section; details saved before still read | INV-12 | Done (#106) |
| P9a-5 | One name in all 20 themes and their share cards, with no «و», "&" or gap left; the themes' README | INV-12, PUB-6 | Done (#106) |
| P9a-6 | Opens تخرج, عيد ميلاد, مولود / عقيقة and مناسبة أخرى, with their starter text and words, after a browser check of every theme | INV-11, INV-13 | Done (#106) |
| P9a-7 | The public site, its structured data and a one-name demo speak of more than weddings; the policies' text drafted for the owner's approval | MKT-1, MKT-4 | Done (#111) |

## Phase 9b: Guided builder and guest journey

Plan: [phases/phase-9b.md](phases/phase-9b.md) (approved on 2027-01-01; after Phase 6, before Phase 10, starting once staging exists, P9b-14). Nine pull requests: the editing model on the server (P9b-3), the editing model in the builder, the steps and the review (P9b-1, P9b-3, P9b-4, P9b-13), themes in the builder (P9b-2), guest options and consent (P9b-4, P9b-6), time zones (P9b-7), the RSVP page and the guests' lists (P9b-8, P9b-9), the keepsake (P9b-5), the first screen (P9b-10), and the end-to-end gate (P9b-11), with staging provisioned first (P9b-14).

| ID | Item | Requirements | Status |
| --- | --- | --- | --- |
| P9b-1 | Builder in steps (essentials, design, content, guest options, review), each opened directly; required fields marked and errors by the field; the draft's state in the step bar; resuming where something is missing (audit M-06) | UX-3, INV-9 | To do |
| P9b-2 | Theme pictures from Phase 9's link-preview demo cards (a partial answer: they are each theme's card, not its page), tags and filters, the draft badge, one package note (which also says, on the Package tab, when a package doesn't include the invitation's design: Phase 9's browser check), the preview's skeleton, error and retry, the share card's caption; previewing is already apart from choosing (audit M-07) | UX-3, INV-4 | To do |
| P9b-3 | One editing model: theme, palette and font, photo, music and details wait in the draft until publish or update, the package enforced at applying; pending photos counted, copied and deleted; live actions labelled; the review step (audit M-08) | UX-4, PUB-5 | In progress: the server side and the builder's update action built (pull request 1 of the plan, in review); the review step and labelling live actions are pull request 2 |
| P9b-4 | Sample details as hints, labelled in the preview, refused at publishing; RSVPs in the guest options step with their preview (audit M-09) | UX-5, PUB-4 | To do |
| P9b-5 | A keepsake from the day after the wedding (`dayOver`) in every theme, without the calendar and map links; Owies & Israa's page adopts it with no exemption, released after the owner sees it in their theme with their wishes, their guestbook kept open (audit M-10) | UX-6, PUB-8 | To do |
| P9b-6 | Guests must choose whether their message and attachment are public before sending, nothing preselected, on every invitation (decided 2027-01-01); the server refuses a missing choice; editing prefills; existing wishes keep theirs; the review queue first on the Overview and a filter for waiting attachments (audit M-11, TD-8). One more step for every guest; released with the owner's approval | UX-7, GST-1 | To do |
| P9b-7 | Time zones by city; the copy reviewed for mixed directions (audit M-13) | UX-8, NFR-3 | To do |
| P9b-8 | The RSVP page explained before switching on, its state in words, no empty tools (audit M-14; the «في 0 من الردود» wording is fixed separately) | GST-3 | To do |
| P9b-9 | The Guests and RSVP tabs share their toolbar, counters and empty, loading and error words; the storage panel adds what is left and a sentence without a package (audit M-15) | GST-4, MED-6 | To do |
| P9b-10 | In every theme, names and date on the first phone screen, with shortcuts to the RSVP and the wishes (audit M-16) | NFR-4 | To do |
| P9b-11 | End-to-end gate on staging with a disposable account, the audit's §4 PR 6 list, paying through Phase 6's sandbox; needs P8-4, P8-5 and P9b-14 | NFR-8 | To do |
| P9b-12 | Arabic-only invitations, reaching every reader of the English fields; deferred on 2027-01-01, not in Phase 9b's pull requests (audit M-13) | NFR-3 | Deferred |
| P9b-13 | M-03's remainder: an address suggested from the names; the Settings tab saying a kept address can't change | PUB-1 | To do |
| P9b-14 | Provision staging before Phase 9b starts (decided 2027-01-01): a second Forge site, which may share the server, with its own wildcard subdomain and certificate, a separate R2 bucket, a test mail inbox and Phase 6's sandbox; a copy of production data there keeps `STORAGE_EXPIRE` off or has its accounts' emails scrubbed, so no real couple is emailed a retention notice | NFR-6 | In progress: the site runs at `staging.marhab.app` from `saas` (a Forge site on the production server, seen on 2027-01-02); its bucket, test mail inbox, invitation subdomains and payment sandbox are still to confirm before the gate (P9b-11) |

## Phase 10: Platform administration

| ID | Item | Requirements | Status |
| --- | --- | --- | --- |
| P10-1 | Administrator dashboard | ADM-5 | To do |
| P10-2 | Customers and invitations | ADM-1 | To do |
| P10-3 | Packages and prices | ADM-1 | To do |
| P10-4 | Orders, payments, refunds and manual entitlements | ADM-2, ADM-3 | To do |
| P10-5 | Abuse reports and suspension | ADM-4 | To do |
| P10-6 | Audit log | ADM-6 | To do |

## Phase 11: Production readiness

| ID | Item | Requirements | Status |
| --- | --- | --- | --- |
| P11-1 | Production database decision and configuration | open decisions | To do |
| P11-2 | Security, authorization and tenant isolation review | NFR-1, NFR-2 | To do |
| P11-3 | Payment and entitlement integrity review | PAY-4, PAY-7 | To do |
| P11-4 | Rate limits, error monitoring and structured logs; logs shipped off the server drop or mask password reset paths, which hold tokens (review of #15) | NFR-2 | To do |
| P11-5 | Background jobs and scheduled tasks in production; mail goes through a queue worker, not `QUEUE_CONNECTION=sync`, before a real mailer is configured, so sending can neither slow nor fail the response (review of #15); once mail goes out, the scheduled storage tasks notify the operator when they fail (`on_failure`), which until then only `/home/forge/logs/schedule.log` shows (review of #75) | | In progress: mail is queued on the database queue for a worker daemon, restarted by the deploy with `queue:restart`, with 5 tries over about 21 minutes, and `storage:expire` still sends and stamps its notice itself (README, "The queue worker"); live since 2027-01-01: the worker's daemon (Forge background process 1338649) runs, `QUEUE_CONNECTION=database` is set, and the scheduler runs each minute (Forge scheduled job 2270524); left: the failure notifications |
| P11-6 | Backups with a tested restore; deploy and rollback procedure; wildcard DNS and TLS certificate | NFR-6 | To do |
| P11-7 | Phone and browser testing; end-to-end tests of the main journeys. Also bring to 44 px the controls Phase 7 left under it: the themes' own language switch, music button and calendar link (the `/dashboard` header and «إدارة الدعوة» buttons and the builder's buttons were done in P9-7) | NFR-4, NFR-8 | To do |
| P11-8 | Privacy, retention and account deletion review; since `STORAGE_EXPIRE` was switched on (2027-01-02), clear a retention notice's stamp from the mail provider's bounce webhook, since `storage:expire` counts a notice the provider accepted as delivered (Phase 8). Bounce handling built: `mail:bounces` reads Cloudflare's sending events from the `marhab-email-events` queue (HTTP pull) every ten minutes and forgets an undelivered notice so it is sent again; the Cloudflare setup (queue, dead-letter queue, HTTP pull consumer, subscription) was done on 2027-01-02; waiting on `CLOUDFLARE_EMAIL_EVENTS_QUEUE_ID` in production and on whether events arrive for unverified addresses. The rest of the review is still to do | NFR-7 | In progress |
| P11-9 | Capacity and cost check, then a limited beta | | To do |
| P11-10 | Separate session policies for administrators and customers: a short administrator session and the password asked again before privileged actions. Required before commercial launch (review of #13, F06) | NFR-2 | To do |
| P11-11 | Email sending through Cloudflare Email Service: the `cloudflare` mailer (`MAIL_MAILER=cloudflare`, `CLOUDFLARE_EMAIL_ACCOUNT_ID`, `CLOUDFLARE_EMAIL_API_TOKEN`), counted as delivering by `storage:expire`, and the privacy policy naming it (the owner's choice of 2027-01-01). `marhab.app` was onboarded for Email Sending on 2027-01-01 (the `cf-bounce` records, DKIM and `_dmarc` with `p=reject`), with email preview off, and Email Routing is on, forwarding `support@marhab.app` to the owner's mailbox; the platform's emails reply to `SUPPORT_EMAIL`. Live since 2027-01-01: production has `MAIL_MAILER=cloudflare`, sent from `no-reply@marhab.app` as Marhab through the queue worker (P11-5), and a test password reset was accepted by Cloudflare | ACC-1, ACC-2 | Done |

## UX audit findings

Each finding of the [UX and identity audit](audits/2027-01-ux-audit.md) of 1 January 2027 and where it is handled. Its release gate: M-01 and M-02 before paid public acquisition; M-03 to M-09 and M-12 before a broad launch.

| Finding | Severity | Phase | Item | Status |
| --- | --- | --- | --- | --- |
| M-01 Public home: no discovery, sample, pricing or customer path | P0 | 9 | P9-1 (with P9-2 to P9-5) | In progress: the landing page in both languages, with how it works, the closed-beta state and a way to ask to join (P9-1); the gallery of every theme with a live demo in made-up details, leading to creating an invitation in it (P9-2); the packages compared with their prices and how to get one now (P9-3); help with the FAQ and contact, and the terms, privacy and refund policies as drafts for the owner to complete and approve (P9-4, P9-5); search, link previews and the site's own counts (P9-6). Done once the owner approves the policies and the site is released |
| M-02 No way to ask for or buy a package | P0 | 9, 6 | P9-9 (request, closed beta), P6-9 (checkout states); open as a P0 until Phase 6 | Request done (P9-9), and the pricing page says how it works until checkout (P9-3); checkout to do |
| M-03 The create page says the address can't be changed, yet it can | P1 | 4, 9b | The copy (#69); the remainder P9b-13 | Copy done (#69); remainder to do |
| M-04 The invitation's page is titled for guests' messages but holds everything | P1 | 9 | P9-8 | Done |
| M-05 The list has no picture, date or next step; the primary action doesn't stand out | P1 | 9 | P9-10 | Done |
| M-06 The builder is one long form with no steps or required marks | P1 | 9b | P9b-1 | To do |
| M-07 Themes shown as swatches; preview and apply confused; no preview states | P1 | 9b | P9b-2 (link-preview cards, a partial answer; previewing is already apart from choosing) | To do |
| M-08 Photo, music and design go live at once, details wait | P1 | 9b | P9b-3 | In progress |
| M-09 Placeholder details look real and can be applied | P1 | 9b | P9b-4 | To do |
| M-10 After the event, calendar and directions remain; invitation-first layout | P1 | 9b | P9b-5 | To do |
| M-11 Public display ticked by default; waiting items hard to find | P1 | 9b | P9b-6 | To do |
| M-12 Gold controls fail contrast; the platform borrows a theme's look | P1 | 9 | P9-7; a table, toasts, a wizard and mobile bottom navigation not yet | In progress: P9-7 done; the rest waits for a page that needs it |
| M-13 Raw time-zone list; every field in both languages | P2 | 9b | P9b-7 (cities), P9b-12 (Arabic-only) | To do |
| M-14 RSVP page's empty tools, faint switch and «في 0 من الردود» | P2 | 9b | The wording (#69); the rest P9b-8 | Wording done (#69); rest to do |
| M-15 Account a stack of forms; reports without plan context | P2 | 9, 9b | P9-11 (account), P9b-9 (reports) | Account done (P9-11); reports to do |
| M-16 Names and date below the fold; guest actions far down | P2 | 9b | P9b-10 | To do |

## Technical debt

Known shortcuts, each with where it was found. Pay one off in the phase that touches its code, or plan it as an item.

| ID | Debt | Found in | Status |
| --- | --- | --- | --- |
| TD-1 | Concurrent edits to one wish are last-write-wins. A guest editing their wish while the couple moderate it, or two tabs of the same guest, can overwrite each other's change (for example, a moderation decision made on the old attachment applying to a replacement uploaded at the same moment). No version column or conditional update guards it. | Phase 1 review | Open |
| TD-2 | Attachments no wish points to are left on disk when a delete fails after the database changed; they are logged, and need a command to find and remove them. | Phase 1 review | Done (#72): `storage:prune` finds them and quarantines them for 30 days (P8-5) |
| TD-3 | Tests occasionally fail at start with "database is locked" in the framework's test database setup, and still on `laravel-rust` 0.3.0 (CI of #21). Two requests sent at once in one test make it frequent, so tests send requests one at a time (review of #15). Likely cause, from `laravel-rust-database` 0.3.0's `db/migrations/refresh.rs`: the test's slot, a database held by a file lock (`Slot { _lock: File }`), belongs to the test's `Refresh` and is released when that is dropped, while the connection pools, which share only the slot's database, can still hold connections; the next test leases the slot and its `DELETE FROM refreshed_database` meets the lingering write. 0.7.0 keeps the slot in an `Arc<Slot>` that the pools share, so it goes back once the last pool drops, and unlocks it explicitly on drop. Fixed by upgrading `laravel-rust` to 0.7.0 (its 0.6.0 changelog: "Tests that refresh a SQLite file no longer fail with 'database is locked'"); six full runs of the suite after the upgrade had no such failure. | Phase 1 CI | Done |
| TD-4 | The couple's photo (`/photo.jpg`) and the share card are served without caching headers, since the framework's file responses take none; their URLs carry a version, so a long cache would be safe once they can. | Phase 3 | Done (#71): `/photo.jpg` and `/og-card.jpg` at their current `?v=` are sent `Cache-Control: public, max-age=31536000, s-maxage=300, immutable` (a year in a browser, five minutes in a shared cache), without the session's cookies; a link with an older version or none gets the current file with `public, max-age=300`, and any other answer there, such as a 404, error or redirect, `private, no-store` |
| TD-5 | Two photo uploads for one invitation at the same moment can leave the losing upload's file on disk with nothing pointing to it. | Review of #26 | Done (#72): `storage:prune` quarantines a photo other than the invitation's once it is 7 days old (P8-5) |
| TD-6 | Photos are re-encoded without their colour profile, so a wide-gamut photo looks a little duller, and a PNG's own orientation (`eXIf`) is ignored. | Review of #26 | Open |
| TD-7 | Deleting an invitation or an account deletes its files one by one inside the request; with the bucket that is a network call each. An account with hundreds of attachments could outlast the proxy's timeout, and a request cut off leaves files in the bucket that nothing points to. | Review of #29 | Done (#73): the rows go first, then the files for at most 10 seconds (`FILE_DELETION_BOUND`), each folder deleted whole (a listing and batch deletes on the bucket); what is left is logged with the invitations' ids and quarantined by the next `storage:prune --move`, and an attachment left at root `wishes/` is logged by path for deleting by hand; an account owning a kept invitation can't be deleted (Phase 8) |
| TD-8 | A filter and count for attachments awaiting approval, which the status tabs don't show: a public attachment still pending on a wish whose message is private or already approved is found only by paging through «الكل» or «بمرفق فقط». | Review of #60 | Open (Phase 9b, P9b-6) |
| TD-9 | CSV in Excel with a semicolon list separator: Excel on such a locale, as some Arabic regional formats are, may put every column of the two downloads into column A. Check it, then add a semicolon or tab variant, or a help line, if needed. | Review of #61 | Open |
| TD-10 | A wrong password on the Arabic sign-in page reads "These credentials do not match our records.", the framework's English message, as a wrong current password on the account reads "The password is incorrect." (found in PR 5 of Phase 9). Translate the framework's messages the platform shows, or replace them with the app's own. | Browser check of Phase 9 (PR 11) | Open |
