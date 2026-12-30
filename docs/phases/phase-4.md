# Phase 4 plan: publishing and lifecycle

Status: implemented in #35, #44, #37, #39, #41 and #43, in that order of the plan's pull requests. Approved on 2026-12-30, with the decisions as proposed; revised after its review (see [Review of #34](#review-of-34)). Covers backlog items P4-0 to P4-7 and requirements PUB-1 to PUB-8 and ACC-5.

The goal is that an invitation can be previewed, published, shared and retired safely. A new invitation starts as a private draft that only its owner sees, through the dashboard's preview. It reaches guests at `{slug}.marhab.app` only once its owner publishes it, and it can be taken offline again, archived, or reach its end, and guests then see a defined page. The owner can change the subdomain without breaking links already sent, and share the link to WhatsApp or copy it.

Packages are Phase 5. This phase leaves one place for them: the check that decides whether an invitation may be published, and the date an invitation expires. Sign-up stays closed. This phase is what makes opening it safe, but opening it is decided later.

## What exists today

| Today | Where |
| --- | --- |
| The platform is at `marhab.app`, with a Let's Encrypt certificate for `marhab.app` and `www.marhab.app`. DNS for `*.marhab.app` already points at the server, but the Forge site doesn't accept those names and there is no certificate for them | Forge site `marhab.app`, Cloudflare DNS |
| Every invitation is served at `{slug}.{platform}`, or at a domain of its own from `INVITATION_DOMAINS`, from the moment it exists. `CurrentInvitation` finds it by host and answers 404 for an unknown slug | `src/routes/web.rs`, `src/http/current_invitation.rs`, `src/support/hosts.rs` |
| The owner already has a private preview: `/dashboard/invitations/{slug}/preview` renders the invitation behind sign-in and `InvitationPolicy`, in any theme | `src/http/handlers/dashboard/preview.rs` |
| The slug is chosen when the invitation is created and is fixed afterwards. It is the dashboard's route key | `src/models/invitation.rs` (`route_key = "slug"`), `Hosts::is_available_subdomain` |
| Guests only see applied details, which always passed full validation. Saving them shows to guests at once, so PUB-5 already holds | `src/support/wedding.rs` |
| `WeddingDraft::missing()` lists the required fields a draft still lacks | `src/support/wedding.rs` |
| Each invitation has its own Open Graph tags and share card, redrawn when its theme or details change | `resources/views/app.html`, `src/support/share_card.rs` |
| `Hosts::is_kept` marks the invitations that the configuration serves outside their subdomain (Owies & Israa's). The dashboard refuses to delete them | `src/support/hosts.rs` |
| The dashboard lists invitations with their address. There is no state, no publish button and no share links | `resources/js/pages/Dashboard/Invitations.vue`, `Wishes.vue` |
| Every theme already hides its countdown once the moment has passed (`v-if="remaining > 0"`) and shows «اليوم نحتفل…» instead, forever, under a «Counting down» heading. Guests can keep sending wishes indefinitely | `resources/js/invitation/useInvitation.ts`, `translations.ts`, `resources/js/components/WishForm.vue` |

So PUB-3, PUB-5 and most of PUB-6 already work. This phase adds the states that decide who may see an invitation, and builds the rest around them.

## Design

### Invitation subdomains (P4-0)

- The certificate for `marhab.app` becomes a Let's Encrypt wildcard for `marhab.app` and `*.marhab.app`, checked over DNS. Forge renews it. *As done:* Forge's form needs no Cloudflare token; it gives a CNAME from `_acme-challenge.marhab.app` to a name of Forge's, added in Cloudflare unproxied and left there for renewals.
- The Forge site accepts wildcard subdomains again. It was turned off because a certificate checked over HTTP can't cover them.
- The `marhab.app` Forge site only passes requests to the app, so the wedding's own site and its certificate are untouched.
- Before turning the wildcard on, the production invitations are listed, to be sure none the migration published was meant to stay private.
- The kept invitation's subdomain (`owies-israa.marhab.app`) redirects to its own domain, so it has one address, one session and one `og:url`.
- `Hosts` already routes `{slug}.marhab.app`; the redirect is the only code. The README's deploy section records the setup.
- *Found while doing it:* Forge allows no `www` redirect beside wildcard subdomains, so the app redirects `www.marhab.app` to the platform itself.

### States (P4-2, ACC-5)

- A new column, `invitations.status`, holds one of `draft`, `published`, `unpublished` and `archived`. A nullable `expires_at` goes with it, the end of its life. **Expired** isn't stored: a *published* invitation is expired once `expires_at` has passed, so no scheduled job has to flip it at the right moment. The status always wins: a draft, unpublished or archived invitation is just that, whatever `expires_at` says.
- New invitations and copies start as `draft`, and copies don't take the original's `expires_at`. `invitation:create` makes drafts too. The migration sets every existing invitation to `published`, because all of them are public today. In production that is only Owies & Israa's, which must stay online.
- An archived invitation stays in the dashboard's list (under the others), can still be edited and previewed, and counts towards the invitations an account may own, until Phase 5 sets the limits.
- The moves between states:

  | From | To | Who | When |
  | --- | --- | --- | --- |
  | draft, unpublished | published | owner | the invitation is eligible (P4-4) |
  | published | unpublished | owner | any time |
  | draft, published, unpublished | archived | owner | any time |
  | archived | unpublished | owner | any time; publishing again is a separate step |

  A move the table doesn't list is refused with a validation error. An expired invitation can still be unpublished or archived, but can't be published again until its `expires_at` moves, which is Phase 5's to do (renewal), or the operator's with `invitation:expire`.
- `Invitation::is_public()` is true only when the status is published and the invitation hasn't expired.
- `Hosts::is_kept` invitations (own domain, home page) can't be unpublished, archived or renamed from the dashboard, as they already can't be deleted. Their guests depend on them. If the operator ever needs to, they do it on the server with `sqlite3`, as the README describes; this phase adds no command for it.
- The dashboard's list and each invitation's page show the state as a badge, in Arabic: مسودة, منشورة, غير منشورة, مؤرشفة, and منتهية for a published invitation past `expires_at`. Next to it are the moves allowed from that state. The list stays one query per page.

### Who sees what

- **Guests**, at an invitation's host, see it only while it's public. `CurrentInvitation`, which every guest route takes, turns away anything that isn't: for a draft, unpublished, archived or expired invitation, every guest route (the page, `og-card.jpg`, `photo.jpg`, wishes and their attachments) answers 404 with the same page as an unknown slug. That way it doesn't reveal that the invitation exists or who owns it. The owner signed in on the platform is treated like any guest there, since the platform's session doesn't reach the subdomain.
- **An expired invitation** is the one exception: its page, and only its page, shows the closed page (P4-7). `invitation::show` takes a second extractor, `ExpiredInvitation`, tried when `CurrentInvitation` turns a request away; it admits a published invitation past `expires_at` and nothing else. Every other guest route keeps the single check, so none of them can forget it.
- The dashboard's own routes (preview, wish media, share card, photo) don't go through `CurrentInvitation`: they sit behind sign-in and `InvitationPolicy`, as today.
- **The owner** previews it in any state at `/dashboard/invitations/{slug}/preview` (P4-3). The invitation's page links there as «معاينة خاصة», opened full-size, with a bar saying guests can't see it yet. The bar doesn't show inside the builder's preview frames. Wishes can't be sent from the preview, as today.

### Publishing eligibility (P4-4)

- `Invitation::publishing_problems()` returns what stops publishing, as messages in Arabic, and publishing is allowed when it returns none. In this phase it checks two things:
  - the owner has applied their own details, so guests never get the placeholder. A new invitation stores no details at all (`details` is empty and `wedding()` already falls back to the placeholder), so "applied" is simply `details` being set. Copies take the original's applied details. Existing rows keep theirs.
  - the invitation hasn't expired.
  Invitations made before this phase hold details already, the placeholder's included, so they count as applied: in production that is only Owies & Israa's, with their own.
- Phase 5 adds "the package is active" to this same function, so the rule lives in one place (PUB-4).
- The invitation's page lists the problems next to a disabled publish button, and links to the builder for the details. `store` checks the same function, so a forged request can't publish an ineligible invitation.

### Changing the subdomain (P4-1)

- `PATCH /dashboard/invitations/{invitation}/slug` (`dashboard::slugs::update`) changes the slug. The new slug follows the same rules as a new invitation's (`Hosts::is_available_subdomain`, not taken). The owner lands on the dashboard at the new address.
- A new table, `slug_redirects` (`slug` unique, `invitation_id` cascading on delete), keeps every slug an invitation had. A `GET` or `HEAD` to any guest route at an old address gets a **temporary** redirect (302) to the same path and query string at the new one (media and photo URLs carry `?v=`). It's temporary because the owner can take the old slug back, and a browser that cached a permanent redirect would then loop. Other methods get 404: a redirected `POST /wishes` would turn into a `GET`. So links already sent on WhatsApp keep working, and the share card is fetched from the new address. The redirect is a response `CurrentInvitation` returns; undefined paths still reach the fallback 404.
- The rename form warns that guests who sent a wish can't edit it from the new address, because their session belongs to the old one.
- An old slug stays taken: another account can't claim it and receive the first invitation's guests. Its own invitation can take it back, and the redirect row then goes. Deleting the invitation frees all its slugs.
- The slug check moves into one function used by creating, copying and renaming, and it also looks in `slug_redirects`.

### Sharing (P4-5, P4-6)

- The invitation's page gains a share panel while it's public: the address, a copy button (`navigator.clipboard`, with a selectable field when the clipboard is refused), and a WhatsApp link (`https://wa.me/?text=…`). The WhatsApp text is the invitation's title and couple's names, in Arabic, followed by the address.
- The Open Graph tags and share card already exist per invitation. This phase checks them at a subdomain, after a slug change (the absolute `og:url` and `og:image` follow the new address), and for a non-public invitation, whose card is unreachable to link previews just as to guests.

### After the event and expiry (P4-7)

- **After the wedding day**, counted to the end of that day in the invitation's own time zone, the invitation stays readable.
  - Themes already swap the countdown for «اليوم نحتفل…» once the moment passes. From the day after, that line says the wedding took place instead, and the «Counting down» heading goes. This is a change to `useInvitation` and its translations, plus the heading in each theme, not to the countdowns themselves.
  - Guests can still send wishes for **30 days** after the day. The server decides: it works out, in the invitation's time zone, whether wishes are open, and sends that to the page as `wishes_open`, which `WishForm` reads. After that, `WishForm` closes with a note, and `wishes::store`, `wishes::update` and `wish_media::destroy` refuse.
  - Owies & Israa's invitation keeps its wishes open with no end, as decided on 2026-12-30: it was made before the window existed, and its guests are still writing. The window follows the saved day, so a couple who move their day later reopen it; Phase 5 may want a limit there. PR 5 carries Owies & Israa's as a `wishes_stay_open` flag, which its migration sets for Owies & Israa's alone; a stored closing date would fall behind whenever a couple changed their day.
  - Approved wishes stay on show.
- **After expiry** (`expires_at` passed), guests see a closed page at the invitation's address. It shows the couple's names, says the invitation has ended, and has no wishes, form, photo or music. Attachments, the photo and `/og-card.jpg` answer 404, and the closed page has no `og:image`. The owner still sees everything in the dashboard, and their data is kept. How long it's kept after expiry belongs to Phase 8 (MED-5) and Phase 6's rules (PAY-11).
- Until packages set `expires_at`, it is empty (never expires) for everyone. The operator can set it on the server with `invitation:expire {slug} --at=YYYY-MM-DD`, or clear it with `--never`; for a kept invitation it asks for confirmation. That way the closed page can be seen, and Phase 5 has the column ready.

## Database changes

| Migration | Change |
| --- | --- |
| `2026_12_30_000000_add_status_to_invitations_table` | `status TEXT NOT NULL DEFAULT 'draft'` and `expires_at` nullable; every existing row set to `published` |
| `2026_12_30_000001_create_slug_redirects_table` | `id`, `invitation_id` (foreign key, cascade on delete), `slug` (unique), `created_at`, `updated_at` |
| `2026_12_31_000000_add_wishes_stay_open_to_invitations_table` | `wishes_stay_open` boolean, default false; set for Owies & Israa's |

The migrations only add columns or tables. The previous release's binary still serves the migrated database, so rolling back keeps the data safe, as in Phase 3. It would not keep drafts private: the old binary serves every invitation. So once the wildcard certificate is on (PR 2), never roll back past PR 1.

## Routes

All of these are at the platform's host, inside the existing `/dashboard/invitations/{invitation}` group, behind `InvitationPolicy`. Each operation that isn't a standard verb is a sub-resource of its own, as `AGENTS.md` asks.

| Route | Handler | Does |
| --- | --- | --- |
| `POST /publication` | `dashboard::publication::store` | Publish, if `publishing_problems()` is empty |
| `DELETE /publication` | `dashboard::publication::destroy` | Unpublish |
| `POST /archive` | `dashboard::archive::store` | Archive |
| `DELETE /archive` | `dashboard::archive::destroy` | Restore as unpublished |
| `PATCH /slug` | `dashboard::slugs::update` | Change the subdomain |

The guest routes don't change. `CurrentInvitation` decides whether each request is served, redirected (old slug) or turned away (not public), and the closed page comes from `invitation::show`.

## Affected files

| File | Change |
| --- | --- |
| `src/models/invitation.rs` | `status`, `expires_at`; `InvitationStatus`; `is_public`, `is_expired`, `publishing_problems`; new invitations without details and as drafts, copies as drafts; slug changes with their redirect rows; the factory defaults to published, so existing guest tests keep working |
| `src/models/slug_redirect.rs` | The redirect model; tests make redirects by renaming, so it has no factory |
| `src/http/current_invitation.rs` | Follows old slugs and turns away every non-public invitation; `ExpiredInvitation` for the closed page |
| `src/http/handlers/invitation.rs`, `wishes.rs`, `wish_media.rs`, `photo.rs`, `share_card.rs` | The closed page; wishes closed 30 days after the day; nothing but the closed page once expired |
| `src/http/handlers/dashboard/publication.rs`, `archive.rs`, `slugs.rs` | The new sub-resources |
| `src/http/handlers/dashboard/invitations.rs`, `wishes.rs` | The state and the allowed moves in their props |
| `src/support/hosts.rs` | One slug check for create, copy and rename that also looks at redirects |
| `src/console/` | `invitation:expire`; `invitation:create` uses the shared slug check and makes drafts |
| `resources/js/pages/Dashboard/Invitations.vue`, `Wishes.vue`, `builder/` | State badges, the publish panel with its problems, the slug form, the share panel, «معاينة خاصة» |
| `resources/js/pages/Closed.vue` | The closed page |
| `resources/js/invitation/useInvitation.ts`, `translations.ts`, `resources/js/components/WishForm.vue`, every `Theme.vue` | The after-the-day wording; the «Counting down» heading hidden after the day; the form following `wishes_open` |
| `tests/` | `publishing.rs`, `slugs.rs`, `lifecycle.rs`, and cross-invitation cases in `tenancy.rs` |
| `README.md`, `AGENTS.md`, `docs/backlog.md`, the themes README | The wildcard certificate, the states, the new pages, and the countdown rule for themes |

## Acceptance criteria

- `https://{slug}.marhab.app` has a valid certificate for any slug, and an unknown slug gets the 404 page. `owies-israa.marhab.app` redirects to owiesandisraa.space.
- A new or copied invitation is a draft: guests get 404 at its address, the owner sees it at «معاينة خاصة», and the dashboard shows مسودة.
- Publishing works only once the owner has applied their own details and the invitation hasn't expired. The page says what's missing, and a forged request is refused.
- An unpublished or archived invitation is unreachable at its address, including its photo, share card, wishes and attachments, until its owner publishes it again.
- Owies & Israa's invitation is published after the migration, at owiesandisraa.space, with all 49 wishes. The dashboard can't unpublish, archive or rename it.
- After a slug change, `GET` requests to every guest route at the old address redirect (302) to the same path and query at the new one, and other methods get 404. Another account can't take the old slug, and the owner can take it back.
- The invitation's page offers copy-link and WhatsApp sharing while it is public, and the share card shows at the new address after a slug change.
- After the wedding day the invitation says the wedding took place, without a countdown heading. Wishes can be sent, edited and have their attachment removed for 30 days after the day, and not after, decided on the server.
- After expiry, guests see the closed page and nothing else. The owner still has every wish in the dashboard.
- No move between states, and no slug change, works on another account's invitation (`tenancy.rs`).

## Test scenarios

- **States:** each allowed move, and each refused one (for example archived → published, or publishing an ineligible or expired invitation).
- **Guest routes:** each one for each state: draft, published, unpublished, archived, expired.
- **The migration:** it makes existing invitations published, including one migrated from the single-wedding `settings` table, as production's was.
- **Kept invitations:** unpublishing, archiving or renaming one is refused.
- **Slugs:**
  - A change sets up the redirect, and the redirect keeps its path and query string; a `POST` to an old address gets 404.
  - Taking an old slug back works.
  - Another account can't claim an old slug.
  - A slug that is reserved, malformed or taken is refused.
  - Deleting an invitation frees its slugs.
- **After the event:**
  - The wish form, `store` and `update` the day before, the day after, and 30 days after, in a time zone other than UTC.
  - Expiry turns the page into the closed page, and attachments, the photo and the share card stop.
  - An expired draft or archived invitation is a plain 404, not the closed page.
- **Isolation:** each new route checked against another account's invitation.
- **Browser check:** the badges, the publish panel and the share panel, at 320 px and on a desktop; the preview bar, and its absence in the builder's frames; the closed page; every theme after its day.

## Pull requests

All target `saas`, in this order, each passing the full checks on its own:

1. **States, publishing and the private preview** (P4-2, P4-3, P4-4, ACC-5). The status migration, the model, `CurrentInvitation`'s check, the publication and archive sub-resources, the dashboard's badges and publish panel, and «معاينة خاصة». It comes first because it closes the gap Phase 3 left open: new invitations are public from creation.
2. **Invitation subdomains** (P4-0). The wildcard certificate and the Forge setting, done on the server after PR 1 is deployed, so no draft becomes reachable; in the repository, the kept invitation's redirect, `www`, and the docs.
3. **Changing the subdomain** (P4-1). The redirect table, the slug form and the shared slug check.
4. **Sharing** (P4-5, P4-6). The share panel, and the link preview checks at subdomains and after a slug change.
5. **After the event and expiry** (P4-7). The after-the-day wording and heading, the server's wish window, the closed page, `expires_at` and `invitation:expire`.
6. **Browser check and docs.** The browser check above; the README, `AGENTS.md`, the themes README and the backlog; the phase's notes and review.

Each PR is released when it is merged, as in Phase 3. Releasing PR 1 makes the only live invitation published by the migration.

## Decisions to confirm

| Decision | Proposed |
| --- | --- |
| Wildcard certificate | Let's Encrypt with DNS validation, requested by Forge with a Cloudflare token limited to `marhab.app`'s DNS, entered in Forge by you. The alternative is Cloudflare's proxy with an origin certificate: free and automatic, but every request would then come from Cloudflare's addresses, and the app's per-address limits would need Cloudflare's header to tell guests apart. |
| Existing invitations at the migration | Published, because they are public today. |
| What guests get for a draft, unpublished or archived invitation | The same 404 page as an unknown slug, which reveals nothing. |
| Unpublishing | Keeps the wishes. Publishing again shows them as before. |
| Kept invitations (own domain, home page) | Not unpublished, archived or renamed from the dashboard; the operator does it. |
| Old slugs | Redirect forever, and stay reserved for their invitation, which can take one back. |
| Eligibility before packages | The owner's own applied details, and not expired. Phase 5 adds the active package to the same check. |
| After the wedding day | The invitation stays readable, and wishes stay open for 30 days after the day. Owies & Israa's stay open with no end (confirmed 2026-12-30). |
| After expiry | A closed page with the couple's names, and nothing else. Data is kept; the retention period is Phase 8's. |
| `expires_at` before packages | Empty for every invitation; the operator can set it with `invitation:expire`. |

## Risks

- **Taking Owies & Israa's invitation offline by mistake.** The migration publishes every existing invitation, a test checks it, the dashboard can't unpublish a kept invitation, and the release is checked on the live site as before.
- **A non-public invitation leaking through a route that forgot the check.** The check is in `CurrentInvitation`, which every guest route already takes, so one place decides. The tests cover each guest route in each state.
- **A wildcard certificate before PR 1 would make every draft reachable at its subdomain.** That's why PR 2 comes after PR 1 is deployed, starts by listing the production invitations, and why nothing rolls back past PR 1 afterwards.
- **Rolling back past PR 3 drops the old subdomains' reservation.** The previous binary doesn't read `slug_redirects`, so another account could take an old subdomain during the rollback and, once PR 3 is back, receive its links, since a live invitation wins over a redirect. After such a rollback, check `slug_redirects` against `invitations` for shared slugs before redeploying.
- **One invitation holding many subdomains.** Each old one is kept from everyone else, so an invitation may leave at most five behind (going back to one doesn't count), and an account may change addresses ten times an hour.
- **Slug redirects let a guest who knows an old address learn the new one.** This is intended: the redirect exists so old links work, and the new address belongs to the same invitation.
- **The live wedding is already past its day.** Owies & Israa's day is 2026-12-17, so a 30-day window closes their wish form on 2027-01-16, or on the day PR 5 is deployed if that's later. Their guests could then no longer send or edit wishes. Decided on 2026-12-30: their wishes stay open, with no end.
- **Renaming a published invitation drops guests' own-wish sessions.** Sessions belong to a host, so a guest at the new address can't edit the wish they sent and could send a second one. The rename form warns about it.
- **Every theme's heading changes in PR 5.** The theme matrix test and the browser check guard them, as in Phase 3.
- **Time zones decide when the day is over.** It is computed on the server from the invitation's own time zone, and tests use one that isn't UTC.

## Review of #34

An independent review of this plan, before any code, found no blockers. Its corrections are in the text above:

| Finding | Change |
| --- | --- |
| Expiry let requests past `CurrentInvitation`, so each guest route would need its own check; an expired draft was ambiguous | `CurrentInvitation` turns every non-public invitation away; only the page takes `ExpiredInvitation`; the status wins over `expires_at` |
| The live wedding's day has passed, so the wish window would close its form | Recorded as a risk with the date, and flagged for confirmation before PR 5 |
| Themes already hide the countdown after the moment | PR 5 changes the wording and the heading, not twenty countdowns |
| `isOver` on the client contradicted "decided on the server" | The server sends `wishes_open`; `wish_media::destroy` is refused too |
| "Applied their own details" had no definition | New invitations store no details; applied means `details` is set |
| A permanent redirect loops once a slug is taken back; `POST` redirects break | 302 for `GET` and `HEAD` with the query string, 404 for other methods; "every guest route", not "any path" |
| A rename drops guests' own-wish sessions | A risk, and a warning on the form |
| Archived and `published_at` were undefined | Archived is listed, editable and counted; `published_at` dropped; copies don't take `expires_at` |
| Smaller points | No `og:image` on the closed page; listing production invitations before the wildcard; no rollback past PR 1; the kept invitation's subdomain redirects; `invitation:expire --never`; `invitation:create` makes drafts; the factory defaults to published; the token's Zone Read permission; more test cases |

## Browser check

Run in Chromium on 2026-12-30, against the app with its built assets, at 320, 390 and 1280 px, on a database of its own with a draft, a published invitation, one past its day, one whose wishes had closed, one past its end and a kept one at `owies-israa.test`.

- **States and publishing:** the draft's page showed مسودة, its publish button disabled with what is missing, no share panel and no «عرض الدعوة». Applying the owner's names in the builder and publishing from the page showed منشورة and its notice. The list showed each badge.
- **Preview:** «معاينة خاصة» opened full-size with its bar («لا يراها الضيوف الآن»); the builder's frame had none, and the builder said a draft still needs publishing.
- **Sharing:** the panel's copy button copied the address and said so; the WhatsApp link carried «دعوة زفاف عمر وسارة» and the address. No page was wider than the screen.
- **Address:** the form asked first, the dashboard moved to the new address with its notice, and the old address with a query string landed on the new one.
- **After the day:** every theme, in Arabic and English, at all three widths, hid the countdown heading, said the wedding took place, kept the wish form open within the 30 days, fit the screen, and logged no errors.
- **Wishes closed:** the form gave way to «أُغلق باب التهاني…».
- **Ended:** the closed page showed both names in both languages, with no `og:image`, `noindex`, and its card answered 404; the dashboard showed منتهية and no share panel.
- **Kept:** the page offered only «معاينة خاصة», sharing with its own domain, and no address or delete form.

Found and fixed here:

- **Applying left a stale draft**, a bug from Phase 3. Applying after typing saved a second draft identical to the applied details, so the builder said «حُفظت المسودة. ضيوفك لا يرونها بعد.» instead of the applied notice. Inertia's `form.defaults(values)` leaves `isDirty` as it was, so the builder thought something had been typed during the apply. It now compares the form with what it sent.
- **The closed page had no title** once loaded: Inertia keeps only the titles a page declares, so `Closed.vue` declares one.

Left as they are:

- At 320 px, the address form wraps a long address at its hyphen, and the share field scrolls a long address.
- A kept invitation also answered at its own subdomain; #44 sends it to its own domain.
- Opened over plain HTTP at a domain other than `localhost`, as the check's `owies-israa.test` was, Inertia can't encrypt the page's history. Production is HTTPS.

## Invitation subdomains, as done (#44)

On 2026-12-30, in this order, which differs from the plan's in one step:

1. Wildcard subdomains turned on for the `marhab.app` domain in Forge. Forge then refuses a `www` redirect, so it was set to none.
2. A Let's Encrypt certificate requested through Forge's API with DNS-01. The API takes no DNS details and the request waited without doing anything, so it was deleted. Forge's dashboard form gave a CNAME instead, `_acme-challenge.marhab.app` to Forge's `verify-….ssl.on-forge.com`, which was added in Cloudflare unproxied. The certificate for `marhab.app` and `*.marhab.app` installed, valid to 2027-03-30.
3. The production invitations listed: only Owies & Israa's, published, with its 49 wishes. The plan put this before step 1; it came after, with nothing a draft could have shown, since there were no drafts.
4. Checked from the server: `marhab.app` and owiesandisraa.space 200; `owies-israa.marhab.app` served the invitation, which this PR redirects; an unknown subdomain the app's 404; `www.marhab.app` a 404 until this PR.

A Cloudflare token made for Forge's form, in case it needed one, was revoked unused.
