# Laravel for Rust Application

This is a Laravel for Rust application serving wedding invitations, each with a guest wishes wall stored in SQLite, and a dashboard at `/dashboard` where each couple moderates wishes and edits their invitation. The platform is at `APP_URL`'s host, each invitation at `{slug}.` that host or at a domain of its own listed in `INVITATION_DOMAINS`; Owies & Israa's is the first. Pages are Inertia v3 + Vue 3 + TypeScript components styled with Tailwind CSS v4 and built by Vite.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource; the couple's are in `dashboard/`, scoped to an `{invitation}` route parameter and checked with `InvitationPolicy`; `invitations::show` sends the bare address to the tab its state calls for (`invitations::opening`), while every action redirects straight to its own tab so its flash isn't spent on a redirect in between; `rsvp_exports` and `wish_exports` download every answer and wish as CSV.
- `src/http/current_invitation.rs` — The `CurrentInvitation` extractor: the invitation the request's host names, while guests may open it (published and not expired); any other answers 404, and reads at a subdomain the invitation had before, or at the subdomain of one with a domain of its own, redirect to its address (`Hosts::is_address_of`). Every guest-facing handler takes `CurrentInvitation` and scopes its queries to it; `InvitationVisit`, taken only by the invitation's page, also lets through one whose lifetime is over, for `Closed.vue`.
- `src/http/cache.rs` — The `Cache-Control` every served file is sent with: `no-store` for what only the couple or its sender may see, `private, max-age=300` for approved public media, a year for the photo and share card at their current `?v=` (`versioned`).
- `src/http/middleware/` — Application middleware.
- `src/models/` — Database models and factories. Every invitation's data hangs off `Invitation`; query wishes through `invitation.wishes()` and RSVPs through `invitation.rsvps()`, never across invitations. An `Rsvp` is a guest's answer to whether they will come and how many they will be, taken once the couple turn on `takes_rsvps` and until the wedding day ends (`Invitation::rsvps_open`); guests' own wish and answer are found by ids their session keeps per invitation (`own_wish`, `own_rsvp`). `SlugRedirect` keeps the subdomains an invitation had, and `Invitation::slug_problem` is the one check for a new subdomain. `Package` holds what is sold, priced in SAR halalas (`src/support/money.rs`, which also shows prices approximately in the account's currency at an `ExchangeRate`); an `Entitlement` is one activated for an invitation, with a snapshot of the package that alone decides what it may use. Every stored file's size is on its row (`wishes.media_bytes`, `invitations.photo_bytes`), written with its path, and `Invitation::storage_used` sums them per invitation. Ask `invitation.allowance()` (`Allowance`) whether something is included; nothing else reads limits, and no handler branches on whether there is a package.
- `src/config/` — Application configuration structs; `filesystems.rs` adds the `media` disk (the R2 bucket, with the server's disk behind it) for moving a site's files into the bucket; production then uses `s3`, the bucket itself.
- `src/console/` — Console commands; `storage:upload` copies files into the R2 bucket, `storage:download` keeps a backup copy of it and `storage:measure` fills the sizes of files stored before sizes were kept, and `storage:prune` (`src/support/orphans.rs`) lists the files in invitations' own folders that nothing points to and with `--move` quarantines them in `pruned/{date}/` for 30 days (`--restore=DATE` brings one back); every column that stores a storage key must be read by `orphans::named_keys`, or prune takes its files for orphans; `storage:expire` (`src/support/retention.rs`) emails couples 76 days after their period and removes guests' attachments 90 days after it, only after a delivered notice for the current period, and only lists while `STORAGE_EXPIRE` is off or the mailer isn't Resend or SES (or a failover through only those), as with `log`; change `expires_at` only through `Invitation::set_expiry`, which forgets the notice; the `#[schedule::tasks]` function in `src/console/mod.rs` runs `storage:prune --move --require-backup` and `storage:expire` daily, each only while `STORAGE_PRUNE` or `STORAGE_EXPIRE` is on (prune also needs `BACKUP_PATH`, and with `--require-backup` refuses without a backup there from the last 26 hours, `src/support/backups.rs`), and never with `--force`; `package:grant`, `package:end` and `package:list` activate, upgrade, end and list packages, and `currency:rate` sets a shown currency's rate.
- `src/mail.rs` — Mailables; their views are in `resources/views/mail/`, Arabic first, then English.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `src/support/wedding.rs` — The wedding details: the couple edit them in the dashboard's builder with a live preview, saved as they type as a draft (`WeddingDraft`, nothing required) until they apply it; applied details are validated as one input, stored as JSON on the invitation's row, and passed to every theme as typed props. New invitations get `wedding::placeholder()`; never put a real couple's details in code.
- `src/support/hosts.rs` — The platform's host, invitation subdomains and domains of their own; routes are grouped by host in `src/routes/web.rs`.
- `src/support/csv.rs` — Writes the couple's CSV downloads: a byte order mark, every cell quoted, CRLF, and a leading `'` on any cell a spreadsheet would read as a formula; every exported row goes through it.
- `src/support/photos.rs` — Reads the couple's photo and guests' photo attachments within a memory budget, one at a time and only once their turn comes (`PHOTO_DECODING_WAIT_SECONDS`, then busy), turns them upright and stores them as scaled JPEGs without metadata.
- `src/support/media.rs` — Checks a voice note's or video's container (MP4/M4A/MOV, WebM, Ogg, MP3) and whether a voice note holds video, reading only headers; for now `store_media` only logs what it would refuse (`Media check would refuse …`). `src/testing.rs` builds the minimal files its tests use (`Mp4`, `WebM`, `ogg`, `mp3`).
- `src/support/share_card.rs` — Draws each invitation's link preview picture from its theme's `og.svg` and the saved details with the fonts in `resources/fonts/`; redrawn whenever the theme or details change.
- `resources/js/components/` — Components every theme shares (`WishForm.vue`, `ApprovedWishes.vue`, `WishMedia.vue`, `WishMediaPicker.vue`, `RsvpForm.vue`, `InvitationPhoto.vue`), coloured by the theme's tokens.
- `resources/js/themes/` — The theme library: one folder per theme (`Theme.vue`, `theme.json`, optional `theme.css`), discovered automatically. Read its `README.md` before adding or changing a theme, and never hard-code a couple's details in one.
- `resources/js/invitation/` — What every theme shares: `useInvitation.ts` (language, dates, countdown, links, music and whether RSVPs are open), the music pieces in `music.ts`, the builder's preview messages and the keys the page provides to the shared forms in `preview.ts`, and `fitNames.ts`, which shrinks the couple's names (`.couple-name`) to fit a phone.
- `resources/js/pages/` — Inertia Vue page components (`Invitation.vue`, `Home.vue`, `Login.vue`, `Register.vue`, `VerifyEmail.vue`, `ForgotPassword.vue`, `ResetPassword.vue`, `ResetLinkExpired.vue`, `Account.vue`, `Closed.vue`, `Admin/`, `Dashboard/` (the list, `CreateInvitation.vue`, each invitation's tabs in `InvitationLayout` (`resources/js/layouts/`): `Overview.vue` with the next step, publishing, sharing and the strip of wish and RSVP numbers, `Builder.vue`, `Wishes.vue` with the wishes alone, `Rsvps.vue` with the RSVP switch, numbers and answers, and `RsvpLimitNotice.vue` for the package's RSVP limit, `Package.vue` with the package and storage panels, `Settings.vue` with the address, copy, archive and delete forms, `SearchBox.vue` and `Pagination.vue`, which both lists share, the builder's parts in `builder/`, the publishing, archive, package, storage, share and address panels in `lifecycle/`, and the slug rules in `slug.ts`), `Error.vue`); shared types in `resources/js/types.ts`.
- `resources/css/app.css` — Tailwind entry point, the default tokens that themes override (frozen by `tests/identity.rs`), and the platform's own `ui-*` tokens and faces (`font-ui`, `font-ui-wordmark`, served from `resources/css/fonts/`), which themes never reach.
- `resources/js/platform/` — The platform's components (`Wordmark`, `Button`, `Field`, `Notice`, `Badge`, `Card`, `EmptyState`, `BilingualInput`), drawn with the `ui-*` tokens only, and `button.ts`, the button and field classes for a `<label>` or plain `<a>` that can't be a `Button`; platform pages, the dashboard's included, use these and `layouts/PlatformLayout.vue` (given `customer`, the dashboard's header), never a theme token.
- `resources/views/app.html` — The Inertia root view.
- `tests/` — Feature and direct component tests (`#[laravel::test]`). Request an invitation's pages at its host with `app::testing::at(&invitation, path)` and its dashboard with `dashboard(&invitation, path)`; `tests/tenancy.rs` holds the cross-invitation isolation tests. Tests that store files call `storage::fake("local")`; the rest write to `storage/app/testing/`, never `storage/app/private/`.

## Roadmap

The app is becoming a multi-tenant invitation platform. `docs/roadmap.md` holds the phases and how each is run, `docs/prd.md` the product requirements, and `docs/backlog.md` the work items and their status. Platform pull requests target the `saas` branch, not `main`. Work only on the current phase, and update the backlog in the same pull request that changes an item's status.

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Build frontend assets: `npm run build`

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Never add Claude or AI attribution to commits: no `Co-Authored-By` trailers, session links, or generated-with lines.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
