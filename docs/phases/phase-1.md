# Phase 1 plan: invitation domain and multi-tenancy

Status: approved on 2026-12-11. Covers backlog items P1-2 to P1-10 and requirements INV-1, INV-2, INV-10, GST-6, MED-1 and NFR-1.

The goal is several invitations in one app, each owned by an account and reached at its own subdomain, with Owies & Israa's invitation and all its wishes moved in and still served at its current domain. Nothing a customer sees changes: there is still no sign-up (Phase 2) and no way to create a second invitation from the interface (Phase 3). New invitations come from factories in tests and from a console command for the owner.

This plan builds on the theme engine, editable details and share cards (#5, #6, #7). Those, and #8 and #9, should be merged into `saas` first, so Phase 1 pull requests target `saas` directly.

## What exists today

| Today | Where |
| --- | --- |
| One set of details, a site-wide `wedding` row in `settings` | `src/support/wedding.rs` |
| One chosen theme, a site-wide `theme` row in `settings` | `src/support/themes.rs` |
| `wishes` with no owner; attachments in one `wishes/` folder | `src/models/wish.rs`, `src/http/handlers/wishes.rs` |
| Share cards in one `share-cards/` folder, named by theme and version | `src/support/share_card.rs` |
| A guest's session holds one `guest_wish_id` for the whole site | `src/http/handlers/wishes.rs`, `wish_media.rs` |
| Upload and wish rate limits keyed by the guest's address only | `src/http/handlers/wishes.rs` |
| Routes on any host: `/`, `/og-card.jpg`, `/wishes...`, and the couple's area at `/admin...` | `src/routes/web.rs` |
| Every user is an administrator of everything | `src/http/handlers/admin/` |

There is no cache use and there are no background jobs yet, so isolating those is a rule for later phases, not work now.

## Design

### The `Invitation` model

A new table, `invitations`:

| Column | Type | Notes |
| --- | --- | --- |
| `id` | id | |
| `user_id` | foreign key to `users` | the owner; deleting a user with invitations is refused |
| `slug` | string(63), unique | the subdomain; DNS rules: lowercase letters, digits, hyphens, 3 to 63 characters |
| `theme` | string | a theme slug from the library |
| `details` | text (JSON) | the `Wedding` details as stored in `settings` today |
| `created_at`, `updated_at` | timestamps | |

No state, package or expiry columns: those are Phases 4 and 5.

`src/models/invitation.rs` holds the model, its factory (details from today's first draft, theme `gold`) and its policy: a user may view and update an invitation only if they own it. `User` gets its invitations.

What `wedding::current()` / `wedding::save()` and `themes::active()` / `themes::activate()` do today becomes reading and writing the invitation's `details` and `theme`. The `Wedding` type, its validation and the first draft stay as they are.

### Wishes belong to an invitation

`wishes` gets `invitation_id`, indexed. Every wish query is scoped through the invitation (`invitation.wishes()`), never `Wish::query()` on its own. New attachments are stored under `invitations/{id}/wishes/`. Existing attachments keep their paths: each wish records its own `media_path`, so nothing needs moving.

### Moving the live invitation in

One migration, in a single transaction (SQLite rolls it back whole if any step fails):

1. Create `invitations` and add `wishes.invitation_id`.
2. If the database already has users, create invitation 1, owned by the first user (the couple's admin account), with slug `owies-israa`, the saved `wedding` details (or the first draft if none were saved) and the saved `theme` (or `gold`).
3. Set every existing wish's `invitation_id` to 1.

On a fresh database (tests, new installs) steps 2 and 3 do nothing. The old `settings` rows are left in place, unused, and removed in a later pull request once the migration has run in production.

The column is nullable in the schema, because SQLite can't add a non-null column without a default to a table that has rows. The model treats it as required, and the migration leaves no null rows behind.

Before deploying, run `deploy/backup.sh`.

### Finding the invitation from the host

`APP_URL` is the platform domain (`http://localhost:8000` in development). Guest routes are registered twice, for the same handlers:

- `route.domain("{invitation}.<APP_URL host>")`: every invitation's subdomain, such as `owies-israa.localhost:8000`.
- One `route.domain(host)` group per entry in a new `INVITATION_DOMAINS` setting (`owiesandisraa.com=owies-israa`, comma-separated): the live invitation's current domain. Each of these hosts is also added to the trusted hosts.

A `CurrentInvitation` extractor reads the request's host, takes the subdomain or looks the host up in `INVITATION_DOMAINS`, and loads the invitation by slug, or answers 404. Handlers take `CurrentInvitation` instead of reading settings. The bare platform domain doesn't serve invitations; it has the home page and dashboard below.

Guest routes: `/`, `/og-card.jpg`, `POST /wishes`, `PATCH /wishes/mine`, `DELETE /wishes/mine/media`, `GET /wishes/{wish}/media`. A wish in a URL must belong to the current invitation, or the answer is 404.

Generated URLs (share card, attachments, `og:url`) use the invitation's own host.

### Guests are isolated per invitation

- The session cookie is host-only (`SESSION_DOMAIN` stays unset), so a browser keeps a separate session for each invitation's host.
- As a second guard, the session key becomes `guest_wish.{invitation id}`, and the guest's own wish is looked up within the current invitation only.
- Rate limit keys include the invitation id, so a busy invitation doesn't use up a guest's attempts on another.

### Share cards per invitation

Cards are stored at `share-cards/{invitation id}/{theme}-{version}.jpg`, and refreshing a card deletes old cards in that invitation's folder only. The version hash already covers the theme and details.

### The dashboard, scoped to what you own

Today's `/admin` becomes the customer's dashboard at `/dashboard` on the bare platform domain. `/admin` is kept free for the platform owner's own administration (Phase 10), which customers never see.

| Route | Does |
| --- | --- |
| `GET /` | The platform's home page. Signed in, it shows a "لوحة التحكم" (Dashboard) link to `/dashboard`; signed out, a sign-in link. Replaced by the marketing site in Phase 9, which keeps the same link. |
| `GET /login`, `POST /login`, `DELETE /session` | Sign in and out (today's `/admin/login`) |
| `GET /dashboard` | Lists your invitations; with exactly one, goes straight to it |
| `GET /dashboard/invitations/{invitation}` | That invitation's wishes (today's `/admin`) |
| `GET /dashboard/invitations/{invitation}/theme`, `PATCH .../theme`, `PATCH .../details` | Today's theme and details editor |
| `PATCH`/`DELETE /dashboard/invitations/{invitation}/wishes/{wish}...` | Today's moderation |

Every dashboard route checks the policy (403 if you don't own the invitation) and that the wish belongs to the invitation (404 otherwise). The dashboard's pages keep the link back to the home page and a sign-out button.

The sign-in cookie belongs to the bare domain only, so it is never sent to invitation hosts. That is also why an invitation page can't tell that its owner is signed in, and doesn't show them a dashboard link; the link lives on the platform's home page and in the dashboard's emails later.

`/admin` and `/admin/login` on the platform domain and on the live invitation's own domain redirect to `/dashboard` and `/login` on the platform domain, so the couple's bookmarks keep working until Phase 10 takes `/admin` over.

`invitation:create {slug} --owner=email` (console) creates an invitation for testing and for the owner until Phase 3.

### Local development

`owies-israa.localhost:8000` reaches the local server in Chrome, Firefox and Safari without editing `/etc/hosts`. The README explains it.

## Pull requests

All target `saas`. Each one passes the full check suite on its own.

1. **Invitations table and moving the live invitation in** (P1-2, P1-3, P1-8). The model, factory, policy and migration. Details, theme and wishes are read through invitation 1, and routes don't change yet, so the app behaves exactly as before. Tests: the migration moves settings and wishes into invitation 1; a fresh database gets no invitation; the factory makes a valid invitation.
2. **Serve each invitation at its own host** (P1-4, P1-6, P1-7). Domain routes, `CurrentInvitation`, `INVITATION_DOMAINS`, trusted hosts, per-invitation session keys, rate limits, attachment folder and share card folder. Tests: each guest route on two invitations.
3. **The dashboard, scoped to invitations you own** (P1-5). Home page with the dashboard link, `/login`, the invitation list, nested `/dashboard` routes, the policy, redirects from the old `/admin` addresses, `invitation:create`. Tests: the home page link signed in and out, owners and non-owners on every dashboard route, the redirects.
4. **Cross-invitation isolation suite and docs** (P1-9, P1-10). One test file that tries every way of reaching invitation B's data from invitation A: as a guest with A's session, through B's wish ids on A's host, as A's owner in B's dashboard routes, and through share cards and attachments. `AGENTS.md`, README and backlog updated.

Delivered instead as one pull request with these four as its commits. Between the first and the third, the guest pages and the couple's pages would both have needed temporary code to keep working against invitation 1, written only to be removed again.

## Acceptance criteria

- `owies-israa.<platform domain>` and the live domain both show the live invitation with every existing wish and attachment.
- A second invitation at its own subdomain shows only its own details, theme, share card and wishes.
- A guest who left a wish on A can't see, edit or delete anything on B, even with A's session cookie sent to B.
- `GET /wishes/{id}/media` on A's host for a wish of B is 404.
- A user who owns A gets 403 on every dashboard route of B.
- The platform home page shows the dashboard link only when signed in.
- An unknown subdomain is 404.
- The migration on a copy of the production database leaves every wish attached to invitation 1, with the same count before and after.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check` and `npm run build` pass.

## Decisions to confirm

- Invitation 1 is owned by the first user account. Other admin accounts, if there are any, lose access until roles arrive in Phase 2. If several people should keep access now, the migration can make every existing user an owner instead, which needs an owners table rather than `user_id`.
- The live invitation's slug is `owies-israa`.
- The customer area is `/dashboard` on the bare platform domain, linked from the home page when signed in; `/admin` is reserved for the platform owner (Phase 10).

## Risks

- The migration touches every live wish. It runs in one transaction and is tested against a copy of the production database before deploying, after a backup.
- Wildcard DNS and the TLS certificate are needed only when the platform is deployed (P4-0). In development `*.localhost` needs neither.
- Domain routes are built from `APP_URL` when the app starts; a wrong `APP_URL` in production makes every invitation 404. The deploy notes will say so.
