# Phase 7 plan: guests and event management

Status: done, in #57 to #62; approved on 2026-12-31, with the decisions as proposed; revised after its review (see [Review of #54](#review-of-54)). Covers backlog items P7-1 to P7-6 and requirements GST-1 to GST-6 and NFR-4.

The goal is that the couple manage wishes and attendance from their dashboard:
- **RSVPs:** guests say whether they will come and how many they will be, from the invitation, and can change their answer later from the same browser.
- **The couple's view:** statistics, filters, search and pages for wishes and RSVPs, and a CSV download of each.

Everything stays per invitation. RSVPs are counted against the package's `rsvps` limit, which Phase 5 recorded and this phase enforces through `Allowance`. Wishes keep working as they do today, and nothing about Owies & Israa's invitation or its 49 wishes changes.

## What exists today

| Today | Where |
| --- | --- |
| Guests send one wish per browser session, with an optional photo, voice note or video, a separate privacy choice for the message and for the attachment, and edit it later. The session keeps its id under `guest_wish.{invitation_id}`, for the 90 days of `SESSION_LIFETIME` | `src/http/handlers/wishes.rs`, `wish_media.rs`, `src/models/wish.rs` |
| The couple approve or reject each message and each attachment, and delete wishes | `src/http/handlers/dashboard/wishes.rs`, `dashboard/wish_media.rs` |
| The invitation's dashboard page (`dashboard::wishes::index`) loads **every** wish in one query. «الكل» is unfiltered and «الخاصة» holds the private messages; the status tabs (pending, approved, rejected) hold only public ones. No search, no pages | `dashboard/wishes.rs`, `resources/js/pages/Dashboard/Wishes.vue` |
| `Wishes.vue` writes every time in `Asia/Riyadh`, whatever the wedding's time zone | `resources/js/pages/Dashboard/Wishes.vue` |
| The same page holds the state, package, share, address, copy and delete panels. The package panel lists what a package includes from `packages.ts`, which names no RSVP limit | `resources/js/pages/Dashboard/lifecycle/`, `Dashboard/packages.ts` |
| Guests see at most 500 approved wishes on the invitation | `src/http/handlers/invitation.rs` |
| Wishes close 30 days after the wedding day, unless `wishes_stay_open` (Owies & Israa's). A package's `wishes` limit refuses new wishes once full; guests are told only that it is full | `Invitation::wishes_open`, `Invitation::wishes_full`, `Allowance::is_full` |
| `Limits.rsvps` is recorded in every snapshot (Basic 150, Standard 500, Premium and the complimentary one none) and read by nothing | `src/models/package.rs` |
| The wedding has one day, a time zone and an agenda. The «تأكيد الحضور» wording (`rsvp_by`) is free text the themes show among the notes | `src/support/wedding.rs`, `useInvitation.ts` (`notes`) |
| 20 themes place the shared `<WishForm>` and `<ApprovedWishes>`; the page provides `WISHES_OPEN`, `WISHES_FULL` and `WISH_MEDIA` to them. `tests/themes.rs` checks the theme files but renders none, and there is no JavaScript test runner | `resources/js/themes/*/Theme.vue`, `resources/js/invitation/preview.ts`, `tests/themes.rs` |
| The owner's preview calls `invitation::render(…, None, true)` with the saved details' day | `dashboard/preview.rs` |
| Guest routes are in `invitation_routes`, served at subdomains and at domains of their own | `src/routes/web.rs` |
| `tests/tenancy.rs` proves a guest's session, wishes, attachments and rate limits on one invitation give nothing on another; `tests/legacy_migration.rs` runs the migrations on the site as it was | `tests/` |
| Deleting an invitation deletes its wishes, old subdomains and entitlements in `Invitation::delete_rows`; copies take none of them. Migrations are found by `migrations!`, with no list to edit | `src/models/invitation.rs`, `src/app.rs` |

So GST-1 and GST-6 already hold for wishes. This phase keeps them holding as the lists gain pages and search, and builds RSVPs on the same patterns.

## Design

### RSVPs for guests (P7-2, GST-2, GST-6)

- **An `rsvps` table**, one row per answer. Columns:

  | Column | |
  | --- | --- |
  | `invitation_id` | foreign key, cascading on delete, indexed |
  | `name` | up to 60 characters, required, as for wishes |
  | `attending` | yes or no |
  | `guests` | how many people come, the guest included: 1 to 10 when attending, 0 when not |
  | `note` | up to 300 characters, optional, seen by the couple only (such as «سنصل بعد العشاء») |
  | `created_at`, `updated_at` | when they answered and last changed it |

  `Rsvp` lives in `src/models/rsvp.rs` with its factory. Like `Wish`, it has `#[serde(skip)] invitation_id` and `#[belongs_to] invitation`, and `Invitation` gains `#[has_many] rsvps`. Every query goes through `invitation.rsvps()`, and the dashboard's `{rsvp}` is resolved by `scope_bindings()` through that relation.
- **Validation:** `RsvpAnswer` (`#[laravel::input]`, `#[validate(anyone)]`) requires `name` (max 60) and `attending`, takes `guests` with `required_if(attending, true)` and `between(1, 10)` (`validation.md`, Conditional rules), and `note` with `max_length(300)`. On a decline the handler stores `guests = 0`, whatever was sent.
- **One answer per guest's session**, kept as for wishes: `rsvps::store` puts the new id under `guest_rsvp.{invitation_id}`, and `own_rsvp(session, invitation)` finds it only among `invitation.rsvps()`. An id from another invitation's session finds nothing.
- **Errors and confirmations** have their own keys, so they never touch the wish form: `invalid!(rsvp => "already_sent" | "not_editable" | "full" | "closed" | "throttled")`, and `inertia::flash("rsvp", "sent" | "updated")`.
- **Editing one's own answer:** `PATCH /rsvps/mine` changes the name, the answer, the number and the note, until RSVPs close, for as long as the session lasts (90 days, `SESSION_LIFETIME`). There is no delete: answering «لن أحضر» is how a guest withdraws, and the couple see the change. A guest in another browser, or who cleared their cookies, answers anew, and so does a guest whose answer the couple deleted. The couple can delete a duplicate.
- **RSVPs and wishes are separate.** A guest can answer without writing a wish, and the other way round. `Invitation.vue` provides the guest's own wish's name under a new `OWN_WISH_NAME` key in `preview.ts`, and the form fills it in, in the browser only.
- **Turning RSVPs on:** a new column, `invitations.takes_rsvps`, off by default. The couple turn it on from their RSVPs page, through `PATCH /dashboard/invitations/{invitation}/rsvp-settings` (`dashboard::rsvp_settings::update`, authorized by `InvitationPolicy::update`), in any state of the invitation. Every invitation, Owies & Israa's included, starts with it off, so no guest sees anything new until its couple choose to. Copies take the setting, not the answers.
- **When RSVPs close:** `Invitation::rsvps_open()` is true while `takes_rsvps` is on and the saved wedding day isn't over where it takes place (`wedding.days_are_over(0)`). An unreadable day or time zone counts as not over, as it already does for wishes. `wishes_stay_open` doesn't apply to RSVPs: Owies & Israa's close with their day like any other. After that, `store` and `update` are refused with `closed`, and the form isn't shown. The couple can also turn them off earlier, which closes them at once. `rsvp_by` stays free wording.
- **Limits** (see [the RSVP limit](#the-rsvp-limit-p7-2-pay-4)): `store` is refused with `full` once the invitation has as many answers as its package allows. A guest may still change their own answer after that.
- **Rate limits:** `store` and `update` share one bucket, six tries a minute per invitation and address (`rsvps:{invitation_id}:{ip}`), so a busy invitation never uses up a guest's tries on another.
- **Routes** are in `invitation_routes`, beside the wishes', so they take `CurrentInvitation` and are served at subdomains and at domains of their own alike.
- **Guests learn nothing about other answers.** The page gets `rsvps_open`, `rsvps_full` and `own_rsvp` (the guest's own answer, or nothing), never a count or a name. `render` takes the guest's own answer beside their wish; the preview passes `None` for both, so the preview never shows a guest's answer, and carries `rsvps_open` from the saved day, not the draft being typed.

### The RSVP form in every theme (P7-2, NFR-3)

- **A shared `<RsvpForm>`** in `resources/js/components/`, coloured by the theme's tokens like `<WishForm>`, with:
  - the name;
  - «سأحضر» / «لن أحضر» ("I'll be there" / "I can't come") as two large buttons, not a select;
  - when attending, how many «بمن فيهم أنت» ("including you"), with − and + buttons from 1 to 10 rather than a number field, so phones show no keyboard;
  - the optional note;
  - after sending, the guest's answer with «تعديل الرد» ("Change my answer").
- **Messages** come from the server's `rsvp` codes as `WishForm`'s come from `wish`, each worded in Arabic and English in `translations.ts`. When the invitation is full and the guest has no answer yet, the form is replaced by «اكتمل عدد الردود لهذه الدعوة» ("This invitation has all the replies it can take").
- **Where it goes:** `Invitation.vue` provides `RSVPS_OPEN`, `RSVPS_FULL`, `OWN_RSVP` and `OWN_WISH_NAME` (new keys in `preview.ts`), so no theme passes props to it. `useInvitation` exposes `rsvpsOpen`, and each of the 20 themes places `<RsvpForm :t="t" />` in a section of its own, `v-if="rsvpsOpen"`, after the details and before the wishes, under the existing «تأكيد الحضور» / "RSVP" heading word. The `rsvp_by` note stays where it is.
- **In the couple's preview** the form shows as guests see it once RSVPs are on and open, but sends nothing, as the wish form does.
- **A guard in `tests/themes.rs`** checks that every `Theme.vue` contains `<RsvpForm` and uses `rsvpsOpen`, so a theme added later can't leave it out.
- The themes README gains `<RsvpForm>` and `rsvpsOpen` beside `<WishForm>`, in the same pull request.

### The RSVP limit (P7-2, PAY-4)

- **What counts:** every answer the invitation has, attending or not, as `wishes` counts every wish. One the couple deletes frees its place. Basic takes 150 answers, Standard 500, Premium and the complimentary package no limit.
- **Only `Allowance` reads it:** `Allowance::rsvps_full(answers)` and `Allowance::rsvp_limit()` (for the dashboard's "120 of 150"), beside `is_full`. `Invitation::rsvps_full(&allowance)` counts `invitation.rsvps()` and asks it, as `wishes_full` does. No handler reads `Limits`.
- A snapshot without `rsvps` reads as no limit, as Phase 5 already does. An upgrade raises the limit at once, and the form opens again.
- Two guests answering at the same moment can pass the limit by one, as with wishes.
- **The package panel** names it: `packages.ts`'s `includes` gains «حتى 150 رداً على الحضور», or «ردود الحضور بلا حد», in the dashboard's Latin digits.
- **What the couple see:**
  - from 90% of the limit, the RSVPs page warns «اقتربت الردود من حدّ باقتك: 135 من 150»;
  - once full, it says «اكتمل عدد الردود في باقتك (150). لن تُقبل ردود جديدة، ويستطيع من ردّ تعديل ردّه. رقِّ باقتك لقبول المزيد.», linking to the package panel. The same line shows in the invitation page's statistics.

### The couple's RSVPs page and statistics (P7-3, GST-3)

- **`GET /dashboard/invitations/{invitation}/rsvps`** (`dashboard::rsvps::index`) is a new page, `Dashboard/Rsvps.vue`, linked from the invitation's page as «الحضور». It has:
  - the switch that turns RSVPs on or off. It gets `takes_rsvps`, `rsvps_open` and the closing moment: while open it says «تُغلق الردود بنهاية يوم الزفاف» with the date; on but closed, «أُغلقت الردود بنهاية يوم الزفاف»;
  - the statistics below;
  - the answers, newest change first, with name, answer, number, note and when; 25 a page from the start;
  - a delete button for each answer (`DELETE /rsvps/{rsvp}`, `dashboard::rsvps::destroy`), for a duplicate or a prank.
- **In every state:** the page, its statistics, deleting and both downloads work for a draft, published, unpublished, archived or expired invitation, as the wishes page does; only guests are turned away.
- **Statistics for RSVPs**, each one query on `invitation.rsvps()`, using the query builder's `count` and `sum` (`queries.md`, Aggregates):
  - answers in all, and of the package's limit when it has one;
  - attending answers and the people they bring: `sum(Rsvp::guests)` where attending, `.unwrap_or(0)` since `sum` is `None` with no rows;
  - declined answers.
- **Statistics for wishes:** the counts the wishes page already has (all, private, pending, approved, rejected), plus wishes with an attachment.
- **On the invitation's page**, a strip above the wishes sums both: «49 تهنئة · 12 بانتظار الموافقة · 80 رداً · 215 سيحضرون», each linking to its list. The RSVP half shows only when `takes_rsvps` is on or the invitation has answers, so an invitation that never took RSVPs shows no «0 رداً».
- **Times** on both lists are written in the wedding's time zone, passed to the pages, and in UTC when it doesn't read, so the pages and the CSV agree. `Wishes.vue` loses its `Asia/Riyadh`.
- Route model binding with `scope_bindings()` finds an `{rsvp}` only among the invitation's own; the handler also authorizes the owner with `dashboard::authorize`.

### Filters, search and pagination (P7-4, P7-1, GST-1, GST-4)

- **Wishes** keep their tabs and gain:
  - `q`, a search over the name and the message, with `contains` (`queries.md`, which escapes `%` and `_`), trimmed;
  - `with_media=true`, «بمرفق فقط», for wishes with an attachment, combining with any tab and the search; the strip's «بمرفق» links to it;
  - pages of 20, with `paginate(20)`, `with_query_string()` so a page keeps its tab and search, and `on_each_side(1)` to fit a phone (`pagination.md`).
- **RSVPs** filter by all, attending and declined (`attending=true|false`) and search the name and the note the same way.
- **Both are fields of the handler's `#[laravel::query]` struct**, which is lenient (`requests.md`, Query string input): `q: Option<String>` with `#[validate(max_length(100))]`, and an unknown status, a non-boolean `attending` or an over-long `q` is dropped, so the page falls back to the whole list rather than failing.
- Ordering stays a unique pair (`updated_at desc, id desc`), so rows don't repeat across pages. Moderating a wish still moves it to the top, as today.
- **The pages:** a shared `Dashboard/Pagination.vue` draws the paginator's `links` with `<Link>`. It labels the first and last link «السابق» and «التالي» itself rather than rendering the framework's English labels as HTML. A page past the last, such as after deleting or moderating away the only row on it, redirects to the last page, keeping the filters, on both lists. While searching, a status line says how many were found.
- **What stays the same (GST-1):** sending, editing, attachments, privacy and moderation are untouched. Private wishes stay in «الكل» and «الخاصة» and never in the status tabs, also when searching. Searching or paging never reaches another invitation's wishes, and the counts cover the whole invitation, not the page. Tests guard each.
- Search is by substring: SQLite's `LIKE` ignores case for Latin letters only, and Arabic letter forms (أ and ا, ة and ه) aren't treated as the same.

### CSV export (P7-5, GST-5, NFR-7)

- **Two downloads**, each a sub-resource of its own, authorized as the owner, throttled to 10 a minute, in every state of the invitation:
  - `GET /dashboard/invitations/{invitation}/rsvps/export` (`dashboard::rsvp_exports::show`): `{slug}-rsvps-{date}.csv`;
  - `GET /dashboard/invitations/{invitation}/wishes/export` (`dashboard::wish_exports::show`): `{slug}-wishes-{date}.csv`.

  The date in the name is today in the wedding's time zone.
- **Built in memory with `Download::new`** (`responses.md`, Downloads of generated content). At these sizes (hundreds of rows, a few thousand at most) a string is small, and a failure gives a proper 500. A stream over `cursor()` would hold a database connection until the download ends, and an error midway would leave a truncated file behind a 200. Each download holds every row of the invitation, whatever filter is on the page.
- **Columns**, with Arabic headings, as the dashboard is Arabic:
  - RSVPs: «الاسم», «الحضور» (نعم / لا), «العدد», «ملاحظة», «وقت الرد», «آخر تعديل».
  - Wishes: «الاسم», «الرسالة», «ظهور الرسالة» (عامة / خاصة), «حالة الرسالة» (بانتظار الموافقة / معروضة / مرفوضة, and «—» for a private message, which isn't moderated), «نوع المرفق» (صورة / رسالة صوتية / فيديو), «ظهور المرفق», «حالة المرفق», «وقت الإرسال», «آخر تعديل». The three attachment columns are «—» for a wish without one.
  - Times are written as `2027-03-14 21:05`, in the wedding's time zone, or UTC when it doesn't read. Attachments are named, not linked: their files stay behind the dashboard's sign-in.
- **Safe for spreadsheets:** `src/support/csv.rs` is the one place that writes a row.
  - Every cell is quoted, with quotes doubled.
  - A cell that starts with `=`, `+`, `-`, `@`, a tab or a carriage return gets a leading `'`, so Excel, Numbers and Google Sheets never read a guest's text as a formula (OWASP's CSV injection advice).
  - Lines end with CRLF, and the file starts with a UTF-8 byte order mark, so Excel shows Arabic correctly.
  - No new dependency: the `csv` crate wouldn't guard formulas either, and the module is a few lines.
- Buttons «تنزيل الردود (CSV)» and «تنزيل التهاني (CSV)» sit on the two lists. They are plain `<a href>` links, not Inertia `<Link>`s, so the browser downloads the file.

### Deleting, copies and privacy (P7-1, NFR-7)

- `Invitation::delete_rows` runs `DELETE FROM rsvps` with the wishes, before the invitations, so deleting an invitation or an account takes them too.
- `copy_for` takes no answers: they belong to the invitation the guests answered.
- RSVPs are seen only by the invitation's owner: on the dashboard and in its downloads. Administrators get them in Phase 10, and the retention period is Phase 8's.

### Phones (P7-6, NFR-4)

- The guest page with both forms is opened with RSVPs on in all 20 themes at 360 px, and at 320 and 390 px in six (Gold, Minimal, Blush, Emerald, Celestial and Art Deco), in Arabic and English. The dashboard's two lists are checked at the same widths. Nothing is wider than the screen.
- In the shared forms (`RsvpForm`, `WishForm` and its attachment picker) and on the couple's two lists, buttons and the stepper are at least 44 px tall. Fields use 16 px text, so iOS doesn't zoom into them. The themes' own controls, the invitations list and the builder are left for P11-7.
- The wish form's recording, upload progress and messages are checked on a phone too, and what the check finds is fixed in its pull request.
- Left for the owner, by hand: the guest page on a real iPhone (Safari not zooming into fields, recording and uploading in the wish form), and both CSV files opened by double-click in Windows Excel with an Arabic regional format (TD-9).

## Database changes

| Migration | Change |
| --- | --- |
| `2027_01_03_000000_create_rsvps_table` | `rsvps`, with a foreign key to `invitations` that cascades on delete |
| `2027_01_03_000001_add_takes_rsvps_to_invitations_table` | `invitations.takes_rsvps`, boolean, `false` for every row |

Both only add, so the previous release still runs on the migrated database. No migration touches `wishes`, and no invitation's page changes until its couple turn RSVPs on. `migrations!` finds them; `src/app.rs` doesn't change.

## Routes

- Guests, in `invitation_routes`, taking `CurrentInvitation`: `POST /rsvps` (`rsvps::store`) and `PATCH /rsvps/mine` (`rsvps::update`).
- Dashboard, under `/dashboard/invitations/{invitation}`:
  - `GET /rsvps` (`dashboard::rsvps::index`) and `DELETE /rsvps/{rsvp}` (`dashboard::rsvps::destroy`);
  - `PATCH /rsvp-settings` (`dashboard::rsvp_settings::update`);
  - `GET /rsvps/export` and `GET /wishes/export` (`dashboard::rsvp_exports::show`, `dashboard::wish_exports::show`), throttled.
- `GET /` (`dashboard::wishes::index`) takes `q` and `page`, and gets the statistics strip and the time zone.
- The invitation's page gets `rsvps_open`, `rsvps_full` and `own_rsvp`.

## Affected files

| File | Change |
| --- | --- |
| `database/migrations/` | The two migrations |
| `src/models/rsvp.rs`, `src/models/mod.rs` | New: `Rsvp` and its factory |
| `src/models/invitation.rs` | `rsvps` relation, `takes_rsvps`, `rsvps_open`, `rsvps_full`, `delete_rows`, `copy_for` |
| `src/models/entitlement.rs` | `Allowance::rsvps_full`, `rsvp_limit` |
| `src/http/handlers/rsvps.rs`, `src/http/handlers/mod.rs` | New: guests' answers |
| `src/http/handlers/invitation.rs`, `dashboard/preview.rs` | The RSVP props; `render` takes the guest's own answer |
| `src/http/handlers/dashboard/rsvps.rs`, `rsvp_settings.rs`, `rsvp_exports.rs`, `wish_exports.rs`, `mod.rs` | New: the couple's side |
| `src/http/handlers/dashboard/wishes.rs` | Search, pages, statistics, time zone |
| `src/support/csv.rs`, `src/support/mod.rs` | New: safe CSV rows |
| `src/routes/web.rs` | The routes above |
| `resources/js/components/RsvpForm.vue` | New |
| `resources/js/invitation/preview.ts`, `useInvitation.ts`, `translations.ts`, `resources/js/pages/Invitation.vue` | The keys, `rsvpsOpen`, the wording |
| `resources/js/themes/*/Theme.vue`, `resources/js/themes/README.md` | The RSVP section in each theme |
| `resources/js/pages/Dashboard/Rsvps.vue`, `Pagination.vue`, `Wishes.vue`, `packages.ts` | New page and pages; search, statistics, downloads, time zone; the RSVP limit in the package panel |
| `resources/js/types.ts` | `Rsvp`, `OwnRsvp`, `Paginated<T>`, the new props |
| `tests/rsvps.rs`, `tests/guest_lists.rs`, `tests/exports.rs`, `tests/tenancy.rs`, `tests/guest_limits.rs`, `tests/themes.rs`, `tests/legacy_migration.rs` | The scenarios below; the theme guard; the production-copy migration |
| `README.md`, `AGENTS.md`, `docs/backlog.md`, this file | RSVPs, exports, the phase's notes, each in the pull request that adds it |

## Acceptance criteria

- With RSVPs off, an invitation's page is as it was. Owies & Israa's page, wishes and dashboard are unchanged apart from the new statistics, search, pages and time zone.
- With RSVPs on, a guest answers attending with a number or declining, sees their answer, and changes it from the same browser until the end of the wedding day.
- A guest's answer on one invitation is neither found nor changed from another invitation's host or session, at a subdomain or a domain of its own.
- Once an invitation has as many answers as its package allows, new answers are refused on the server, whatever the browser sends. Guests are told it is full, and guests who answered can still change their answer. The couple see the limit coming and reached, and the package panel names it.
- The couple see the number of answers, attending, people coming and declined, and the wish counts, and search, filter and page through both lists, in every state of the invitation.
- The two CSV downloads open in Excel with Arabic intact, hold every row of the invitation and no other's, and a cell starting with `=` is shown as text.
- Deleting an invitation or account deletes its answers; a copy has none.
- The guest page and both dashboard lists have no horizontal scrolling at 320 px.

## Test scenarios

- An answer attending with 3, declining with `guests` sent as 4 (stored as 0), attending with no number, with no name, with 0 or 11 people, and with a 301-character note.
- A second answer from the same session; changing one's own answer from attending to declining and back; `PATCH /rsvps/mine` with no answer in the session; answering again after the couple deleted one's answer.
- An RSVP error or confirmation never setting `wish`, and the other way round.
- RSVPs off, turned on, and turned off again; answering after the wedding day in its time zone, with `app.travel_to`, also on an invitation with `wishes_stay_open`; an unreadable day counting as open; on a draft, unpublished, archived and expired invitation (404, as for wishes).
- The switch changed on a draft and on an archived invitation; the RSVPs page of an invitation whose RSVPs are on but closed.
- The limit under Basic: the 150th answer accepted, the 151st refused, a declined answer counting, one deleted by the couple freeing a place, an existing answer changed after the limit; an upgrade to Standard opening the form again; the complimentary package with no limit.
- The page's props never holding a count of answers or another guest's answer; the preview carrying `rsvps_open` and no guest's answer.
- Rate limits: a seventh try in a minute across `store` and `update` refused, and a busy invitation not using up a guest's tries on another.
- In `tests/tenancy.rs`: a session holding an RSVP id from another invitation, at a subdomain and at a domain of its own; a forged `DELETE /rsvps/{id}` and export for another owner's invitation; one owner's statistics and downloads never counting another's rows.
- The RSVPs page and the strip with no answers (0 people, no error), and an invitation with RSVPs off and no answers showing no RSVP half.
- Wishes: search by name and by message, with `%`, `_` and `\` in the term, inside a tab; the attachment filter alone and with a tab; page 2 keeping the tab and the search; a page past the last redirecting to the last with its filters, also after deleting an answer from the last filtered page of RSVPs; private wishes appearing in All and Private, never in the status tabs, and a search inside a status tab never returning a private message; counts covering the whole invitation.
- RSVP filters (attending, declined) with a search; a non-boolean `attending`, an unknown status and a 101-character `q` each falling back to the whole list.
- CSV: headings, the BOM, CRLF, quotes and commas and new lines inside a message, cells starting with `=`, `+`, `-`, `@` and a tab, «—» for a private message's status and a wish without an attachment, an invitation with no rows, times and the file name's date in the wedding's time zone and in UTC when it doesn't read; a download from an expired invitation.
- Deleting an invitation and an account with answers; copying an invitation with answers and RSVPs on.
- Every `Theme.vue` containing `<RsvpForm` and using `rsvpsOpen` (`tests/themes.rs`).
- In `tests/legacy_migration.rs`, the migrations on the site as it was, from its fixture: `takes_rsvps` is 0, there are no `rsvps` rows, and every wish and attachment is unchanged.

## Pull requests

1. **RSVPs** (P7-2): the `rsvps` table and the `takes_rsvps` column, `Rsvp`, `rsvp-settings`, guests' answers and edits by session, closing at the end of the day, the limit through `Allowance` and in `packages.ts`, the page's props and `render`'s new argument, with the test that props never hold a count, deletion and copies, the isolation tests and the migration test.
2. **The RSVP form in every theme** (P7-2): `<RsvpForm>`, the keys and `rsvpsOpen`, the wording in both languages, the 20 themes, their README and the guard in `tests/themes.rs`, the preview.
3. **The couple's RSVPs page and statistics** (P7-2, P7-3): `Rsvps.vue` with its answers in pages of 25, the switch and its closed notice, the statistics, deleting an answer, the limit notices, the strip on the invitation's page, the wedding's time zone on both lists.
4. **Filters, search and pagination** (P7-4, P7-1): the filters and search on both lists, `Pagination.vue`, pages of wishes, and the tests that wishes keep their privacy and moderation.
5. **CSV export** (P7-5): `csv.rs` and the two downloads.
6. **Phones, browser check and docs** (P7-6): all 20 themes at 360 px with RSVPs on and the other widths, and the fixes; the README and the phase's notes. A manual check for the owner: open both CSV files by double-click in Windows Excel with an Arabic regional format, whose list separator may be `;` (TD-9).

Each pull request updates its own backlog rows, and `AGENTS.md` and the themes README for what it adds. Each follows the usual process: a review, the fixes, green CI, then merged into `saas`. It is released to `main` with your approval.

## Decisions to confirm

| Decision | Proposed |
| --- | --- |
| RSVPs per invitation | Optional: off until the couple turn them on. Every existing invitation, Owies & Israa's included, starts off |
| What a guest gives | One name, coming or not, how many people including themselves, and an optional note for the couple. No name for each person, and no phone number |
| Most people per answer | 10, the same for every invitation. A maximum the couple set can come later if they ask |
| Deadline | No date field: RSVPs close at the end of the wedding day where it takes place, or earlier when the couple turn them off. «تأكيد الحضور» stays free wording |
| A wedding running past midnight | Guests can't change their answer after 00:00 of the day after, even while the party goes on |
| RSVPs and wishes | Separate answers, each optional; the RSVP form fills in the name from the guest's wish |
| Changing an answer | From the same browser until RSVPs close, even once the limit is reached. No delete: «لن أحضر» withdraws |
| What the RSVP limit counts | Answers, whether coming or not (Basic 150, Standard 500, Premium none), not people. One the couple deletes frees its place |
| What guests see of RSVPs | Only their own answer; no counts and no list |
| The couple adding answers by hand (guests who phoned) | Not in this phase |
| Search | By substring of name and message or note; no matching of Arabic letter forms |
| Pages | 20 wishes and 25 answers a page |
| CSV | Every row of the invitation, Arabic headings, UTF-8 with a byte order mark, formulas neutralized; attachments named, not linked |

## Risks

- **Owies & Israa's invitation changing.** RSVPs start off for it, no migration touches wishes, and `tests/legacy_migration.rs` checks the migrations on the site as it was. Its couple's list gains pages and its times their wedding's zone; nothing is removed.
- **A guest's answer reaching another invitation.** Answers are found only through `invitation.rsvps()` under a key holding the invitation's id, as wishes are; the isolation tests cover answers, deletes and downloads, at subdomains and domains of their own.
- **A limit enforced only in the browser.** `Allowance` decides on the server, and a test sends the request directly.
- **Duplicate answers** from a guest in two browsers inflate the counts, as wishes can. The couple see the names and can delete one. Linking answers to people needs guest lists, which this phase doesn't build.
- **A guest's text run as a formula** when the couple open the CSV. Every cell goes through `csv.rs`, with tests for each starting character.
- **A download held in memory.** At hundreds or a few thousand rows it is small; if invitations ever reach far more, a stream can replace it, with the connection and truncation caveats it brings.
- **Editing 20 themes at once** can break a layout, and no test renders a theme. `tests/themes.rs` guards that each places the form, `npm run types:check` and `npm run build` compile them all, and the browser check opens all 20 at 360 px with RSVPs on.
- **Search missing Arabic spellings** (أحمد and احمد). It is a known limit, named in the decisions; normalization can follow if couples ask.

## Review of #54

A Fable review of the plan, before any code, found these; the decisions approved stayed as they were.

| Found | Now |
| --- | --- |
| `#[laravel::query]` drops a bad optional field rather than refusing it | An unknown status, non-boolean `attending` or over-long `q` (`max_length(100)`) falls back to the whole list, and the test says so |
| Private wishes are in «الكل» as well as «الخاصة» today | They stay in both and never in the status tabs, also when searching; the test checks that |
| The wishes CSV repeated «الرسالة» and «المرفق» | Distinct headings, with «—» for a private message's status and for a wish without an attachment |
| The package panel didn't name the RSVP limit | `packages.ts` lists it, in PR 1 |
| RSVPs turned on after the day, and `wishes_stay_open` | The page says they have closed; `wishes_stay_open` doesn't apply, with a test; an unreadable day counts as open; the midnight cut-off is a decision |
| The dashboard side in each state, and own domains | Page, statistics, deletes, downloads and the switch work in every state; guests get 404 when archived too; the routes are in `invitation_routes`, with a tenancy test at an own domain and a download after expiry |
| The form couldn't read the guest's wish's name | `OWN_WISH_NAME`, provided by `Invitation.vue` |
| Error and flash keys unnamed | `invalid!(rsvp => …)` and `flash("rsvp", …)`, tested apart from `wish` |
| No test renders themes | A guard in `tests/themes.rs`; the browser check opens all 20 at 360 px |
| A streamed download holds a connection and can truncate behind a 200 | `Download::new` in memory; the links are plain `<a href>` |
| `Wishes.vue` writes times in `Asia/Riyadh` | Both lists and the CSV use the wedding's time zone, UTC when it doesn't read |
| `sum` is `None` with no rows | `.unwrap_or(0)`, with a scenario for no answers |
| The strip would show «0 رداً» for an invitation without RSVPs | The RSVP half shows only when they are on or answers exist |
| `src/app.rs`, migration names, `delete_rows`, the model's shape | `app.rs` dropped; migrations dated `2027_01_03`; `rsvps` deleted before invitations; `Rsvp` mirrors `Wish`, resolved through `Invitation::rsvps` |
| The production-copy migration test had no home | `tests/legacy_migration.rs`, with its fixture |
| Pull requests' contents | The page's props and `render` in PR 1; the answers paged from PR 3; filters and `Pagination.vue` in PR 4; each PR updates its backlog rows and docs |
| The preview's RSVP state | `render(…, None, true)` shows no guest answer; `rsvps_open` reads the saved day; tested |
| How guests' answers are validated | `required_if(attending, true)` and `between(1, 10)`; a decline stored as 0; one throttle bucket for store and update; answering again after a delete; edits for the 90-day session |
