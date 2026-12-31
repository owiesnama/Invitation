# Phase 7 plan: guests and event management

Status: proposed on 2026-12-31; awaiting approval. Covers backlog items P7-1 to P7-6 and requirements GST-1 to GST-6 and NFR-4.

The goal is that the couple manage wishes and attendance from their dashboard:
- **RSVPs:** guests say whether they will come and how many they will be, from the invitation, and can change their answer later from the same browser.
- **The couple's view:** statistics, filters, search and pages for wishes and RSVPs, and a CSV download of each.

Everything stays per invitation. RSVPs are counted against the package's `rsvps` limit, which Phase 5 recorded and this phase enforces through `Allowance`. Wishes keep working as they do today, and nothing about Owies & Israa's invitation or its 49 wishes changes.

## What exists today

| Today | Where |
| --- | --- |
| Guests send one wish per browser session, with an optional photo, voice note or video, a separate privacy choice for the message and for the attachment, and edit it later. The session keeps its id under `guest_wish.{invitation_id}` | `src/http/handlers/wishes.rs`, `wish_media.rs`, `src/models/wish.rs` |
| The couple approve or reject each message and each attachment, and delete wishes | `src/http/handlers/dashboard/wishes.rs`, `dashboard/wish_media.rs` |
| The invitation's dashboard page (`dashboard::wishes::index`) loads **every** wish in one query, with tabs and counts for all, private, pending, approved and rejected. No search, no pages | `dashboard/wishes.rs`, `resources/js/pages/Dashboard/Wishes.vue` |
| The same page holds the state, package, share, address, copy and delete panels | `resources/js/pages/Dashboard/lifecycle/` |
| Guests see at most 500 approved wishes on the invitation | `src/http/handlers/invitation.rs` |
| Wishes close 30 days after the wedding day, unless `wishes_stay_open` (Owies & Israa's). A package's `wishes` limit refuses new wishes once full; guests are told only that it is full | `Invitation::wishes_open`, `Invitation::wishes_full`, `Allowance::is_full` |
| `Limits.rsvps` is recorded in every snapshot (Basic 150, Standard 500, Premium and the complimentary one none) and read by nothing | `src/models/package.rs` |
| The wedding has one day, a time zone and an agenda. The «تأكيد الحضور» wording (`rsvp_by`) is free text the themes show among the notes, such as «قبل ١٠ ديسمبر على ٠٥٠٠٠٠٠٠٠٠» | `src/support/wedding.rs`, `useInvitation.ts` (`notes`) |
| 20 themes place the shared `<WishForm>` and `<ApprovedWishes>`; the page provides `WISHES_OPEN`, `WISHES_FULL` and `WISH_MEDIA` to them | `resources/js/themes/*/Theme.vue`, `resources/js/invitation/preview.ts` |
| `tests/tenancy.rs` proves a guest's session, wishes, attachments and rate limits on one invitation give nothing on another | `tests/tenancy.rs` |
| Deleting an invitation deletes its wishes, old subdomains and entitlements in `Invitation::delete_rows`; copies take none of them | `src/models/invitation.rs` |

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

  `Rsvp` lives in `src/models/rsvp.rs` with its factory, and `Invitation` gains `#[has_many] rsvps`. Every query goes through `invitation.rsvps()`.
- **One answer per guest's session**, kept as for wishes: `rsvps::store` puts the new id under `guest_rsvp.{invitation_id}`, and `own_rsvp(session, invitation)` finds it only among `invitation.rsvps()`. An id from another invitation's session finds nothing. A second `store` from the same session is refused with `already_sent`.
- **Editing one's own answer:** `PATCH /rsvps/mine` changes the name, the answer, the number and the note, until RSVPs close. There is no delete: answering «لن أحضر» is how a guest withdraws, and the couple see the change. A guest in another browser, or who cleared their cookies, answers anew. The couple can delete a duplicate.
- **RSVPs and wishes are separate.** A guest can answer without writing a wish, and the other way round. The form fills in the name from the guest's own wish, if they have one, in the browser only.
- **Turning RSVPs on:** a new column, `invitations.takes_rsvps`, off by default. The couple turn it on from their RSVPs page, through `PATCH /dashboard/invitations/{invitation}/rsvp-settings` (`dashboard::rsvp_settings::update`, authorized by `InvitationPolicy::update`). Every invitation, Owies & Israa's included, starts with it off, so no guest sees anything new until its couple choose to. Copies take the setting, not the answers.
- **When RSVPs close:** `Invitation::rsvps_open()` is true while `takes_rsvps` is on and the wedding day isn't over where it takes place (`wedding.days_are_over(0)`). After that, `store` and `update` are refused with `closed`, and the form isn't shown. The couple can also turn them off earlier, which closes them at once. `rsvp_by` stays free wording.
- **Limits** (see [the RSVP limit](#the-rsvp-limit-p7-2-pay-4)): `store` is refused with `full` once the invitation has as many answers as its package allows. A guest may still change their own answer after that.
- **Rate limits:** as for wishes, six tries a minute per invitation and address (`rsvps:{invitation_id}:{ip}`), so a busy invitation never uses up a guest's tries on another.
- **Guests learn nothing about other answers.** The page gets `rsvps_open`, `rsvps_full` and `own_rsvp` (the guest's own answer, or nothing), never a count or a name.

### The RSVP form in every theme (P7-2, NFR-3)

- **A shared `<RsvpForm>`** in `resources/js/components/`, coloured by the theme's tokens like `<WishForm>`, with:
  - the name;
  - «سأحضر» / «لن أحضر» ("I'll be there" / "I can't come") as two large buttons, not a select;
  - when attending, how many «بمن فيهم أنت» ("including you"), with − and + buttons from 1 to 10 rather than a number field, so phones show no keyboard;
  - the optional note;
  - after sending, the guest's answer with «تعديل الرد» ("Change my answer").
- **Messages** come from the server's codes as `WishForm`'s do: `full`, `closed`, `throttled`, `already_sent`, `not_editable`. Each is worded in Arabic and English in `translations.ts`. When the invitation is full and the guest has no answer yet, the form is replaced by «اكتمل عدد الردود لهذه الدعوة» ("This invitation has all the replies it can take").
- **Where it goes:** `Invitation.vue` provides `RSVPS_OPEN`, `RSVPS_FULL` and `OWN_RSVP` (new keys in `preview.ts`). `useInvitation` exposes `rsvpsOpen`, and each of the 20 themes places `<RsvpForm :t="t" />` in a section of its own, `v-if="rsvpsOpen"`, after the details and before the wishes, under the existing «تأكيد الحضور» / "RSVP" heading word. The `rsvp_by` note stays where it is.
- **In the couple's preview** the form shows as guests see it, but sends nothing, as the wish form does. The builder's preview shows it once RSVPs are on.
- The themes README gains `<RsvpForm>` and `rsvpsOpen` beside `<WishForm>`.

### The RSVP limit (P7-2, PAY-4)

- **What counts:** every answer the invitation has, attending or not, as `wishes` counts every wish. One the couple deletes frees its place. Basic takes 150 answers, Standard 500, Premium and the complimentary package no limit.
- **Only `Allowance` reads it:** `Allowance::rsvps_full(answers)` and `Allowance::rsvp_limit()` (for the dashboard's "120 of 150"), beside `is_full`. `Invitation::rsvps_full(&allowance)` counts `invitation.rsvps()` and asks it, as `wishes_full` does. No handler reads `Limits`.
- A snapshot without `rsvps` reads as no limit, as Phase 5 already does. An upgrade raises the limit at once, and the form opens again.
- Two guests answering at the same moment can pass the limit by one, as with wishes.
- **What the couple see:**
  - from 90% of the limit, the RSVPs page warns «اقتربت الردود من حدّ باقتك: ١٣٥ من ١٥٠»;
  - once full, it says «اكتمل عدد الردود في باقتك (١٥٠). لن تُقبل ردود جديدة، ويستطيع من ردّ تعديل ردّه. رقِّ باقتك لقبول المزيد.», linking to the package panel. The same line shows in the invitation page's statistics.

### The couple's RSVPs page and statistics (P7-3, GST-3)

- **`GET /dashboard/invitations/{invitation}/rsvps`** (`dashboard::rsvps::index`) is a new page, `Dashboard/Rsvps.vue`, linked from the invitation's page as «الحضور». It has:
  - the switch that turns RSVPs on or off, saying when they close («تُغلق الردود بنهاية يوم الزفاف»);
  - the statistics below;
  - the answers, newest change first, with name, answer, number, note and when; a filter and search (see below); pages of 25;
  - a delete button for each answer (`DELETE /rsvps/{rsvp}`, `dashboard::rsvps::destroy`), for a duplicate or a prank.
- **Statistics for RSVPs**, each one query on `invitation.rsvps()`, using the query builder's `count` and `sum` (`queries.md`, Aggregates):
  - answers in all, and of the package's limit when it has one;
  - attending answers and the people they bring: `sum(guests)` where attending, the number a couple plans seats with;
  - declined answers.
- **Statistics for wishes:** the counts the wishes page already has (all, private, pending, approved, rejected), plus wishes with an attachment.
- **On the invitation's page**, a strip above the wishes sums both: «٤٩ تهنئة · ١٢ بانتظار الموافقة · ٨٠ رداً · ٢١٥ سيحضرون», each linking to its list.
- Route model binding with `scope_bindings()`, as for wishes, finds an `{rsvp}` only among the invitation's own; the handler also authorizes the owner with `dashboard::authorize`.

### Filters, search and pagination (P7-4, P7-1, GST-1, GST-4)

- **Wishes** keep their tabs (all, private, pending, approved, rejected) and gain:
  - `q`, a search over the name and the message, with `contains` (`queries.md`, which escapes `%` and `_`), trimmed and at most 100 characters;
  - pages of 20, with `paginate(20)`, `with_query_string()` so a page keeps its tab and search, and `on_each_side(1)` to fit a phone (`pagination.md`).
- **RSVPs** filter by all, attending and declined (`attending=true|false`) and search the name and the note the same way.
- Both are fields of the handler's `Query` struct (`#[laravel::query]`), so an unknown status or a non-boolean is refused, not ignored.
- Ordering stays a unique pair (`updated_at desc, id desc`), so rows don't repeat across pages. Moderating a wish still moves it to the top, as today.
- **The pages:** a shared `Dashboard/Pagination.vue` draws the paginator's `links` with `<Link>`. It labels the first and last link «السابق» and «التالي» itself rather than rendering the framework's English labels as HTML. A page past the last, after deleting, says so and links to the first.
- **What stays the same (GST-1):** sending, editing, attachments, privacy and moderation are untouched. Searching or paging never reaches another invitation's wishes, private messages stay in their own tab, and the counts cover the whole invitation, not the page. Tests guard each.
- Search is by substring: SQLite's `LIKE` ignores case for Latin letters only, and Arabic letter forms (أ and ا, ة and ه) aren't treated as the same.

### CSV export (P7-5, GST-5, NFR-7)

- **Two downloads**, each a sub-resource of its own, authorized as the owner, and throttled to 10 a minute:
  - `GET /dashboard/invitations/{invitation}/rsvps/export` (`dashboard::rsvp_exports::show`): `{slug}-rsvps-{date}.csv`;
  - `GET /dashboard/invitations/{invitation}/wishes/export` (`dashboard::wish_exports::show`): `{slug}-wishes-{date}.csv`.
- **Built with `Download::try_stream`** over the model's `cursor()` (`responses.md`, Downloads of generated content), so a large invitation is never held in memory and no temporary file is written. Each exports every row of the invitation, whatever filter is on the page.
- **Columns**, with Arabic headings, as the dashboard is Arabic:
  - RSVPs: «الاسم», «الحضور» (نعم / لا), «العدد», «ملاحظة», «وقت الرد», «آخر تعديل».
  - Wishes: «الاسم», «الرسالة», «الرسالة» (عامة / خاصة), «حالة الرسالة», «المرفق» (صورة / رسالة صوتية / فيديو / —), «حالة المرفق», «المرفق» (عام / خاص), «وقت الإرسال».
  - Times are written as `2027-03-14 21:05`, in the wedding's time zone. Attachments are named, not linked: their files stay behind the dashboard's sign-in.
- **Safe for spreadsheets:** `src/support/csv.rs` is the one place that writes a row.
  - Every cell is quoted, with quotes doubled.
  - A cell that starts with `=`, `+`, `-`, `@`, a tab or a carriage return gets a leading `'`, so Excel, Numbers and Google Sheets never read a guest's text as a formula (OWASP's CSV injection advice).
  - Lines end with CRLF, and the file starts with a UTF-8 byte order mark, so Excel shows Arabic correctly.
  - No new dependency: the `csv` crate wouldn't guard formulas either, and the module is a few lines.
- Buttons «تنزيل الردود (CSV)» and «تنزيل التهاني (CSV)» sit on the two lists.

### Deleting, copies and privacy (P7-1, NFR-7)

- `Invitation::delete_rows` deletes RSVPs with the wishes, so deleting an invitation or an account takes them too.
- `copy_for` takes no answers: they belong to the invitation the guests answered.
- RSVPs are seen only by the invitation's owner: on the dashboard and in its downloads. Administrators get them in Phase 10, and the retention period is Phase 8's.

### Phones (P7-6, NFR-4)

- The guest page with both forms, and the dashboard's two lists, are checked at 320, 360 and 390 px in at least 6 themes (Gold, Minimal, Blush, Emerald, Celestial and Art Deco), in Arabic and English. Nothing is wider than the screen.
- Buttons and the stepper are at least 44 px tall. Fields use 16 px text, so iOS doesn't zoom into them.
- The wish form's recording, upload progress and messages are checked on a phone too, and what the check finds is fixed in its pull request.

## Database changes

| Migration | Change |
| --- | --- |
| `create_rsvps_table` | `rsvps`, with a foreign key to `invitations` that cascades on delete |
| `add_takes_rsvps_to_invitations_table` | `invitations.takes_rsvps`, boolean, `false` for every row |

Both only add, so the previous release still runs on the migrated database. No migration touches `wishes`, and no invitation's page changes until its couple turn RSVPs on.

## Routes

- Guests, at the invitation's host, taking `CurrentInvitation`: `POST /rsvps` (`rsvps::store`) and `PATCH /rsvps/mine` (`rsvps::update`).
- Dashboard, under `/dashboard/invitations/{invitation}`:
  - `GET /rsvps` (`dashboard::rsvps::index`) and `DELETE /rsvps/{rsvp}` (`dashboard::rsvps::destroy`);
  - `PATCH /rsvp-settings` (`dashboard::rsvp_settings::update`);
  - `GET /rsvps/export` and `GET /wishes/export` (`dashboard::rsvp_exports::show`, `dashboard::wish_exports::show`), throttled.
- `GET /` (`dashboard::wishes::index`) takes `q` and `page`, and gets the statistics strip.
- The invitation's page gets `rsvps_open`, `rsvps_full` and `own_rsvp`.

## Affected files

| File | Change |
| --- | --- |
| `database/migrations/`, `src/app.rs` | The two migrations |
| `src/models/rsvp.rs`, `src/models/mod.rs` | New: `Rsvp` and its factory |
| `src/models/invitation.rs` | `rsvps` relation, `takes_rsvps`, `rsvps_open`, `rsvps_full`, `delete_rows`, `copy_for` |
| `src/models/entitlement.rs` | `Allowance::rsvps_full`, `rsvp_limit` |
| `src/http/handlers/rsvps.rs`, `src/http/handlers/mod.rs` | New: guests' answers |
| `src/http/handlers/invitation.rs` | The RSVP props |
| `src/http/handlers/dashboard/rsvps.rs`, `rsvp_settings.rs`, `rsvp_exports.rs`, `wish_exports.rs`, `mod.rs` | New: the couple's side |
| `src/http/handlers/dashboard/wishes.rs` | Search, pages, statistics |
| `src/support/csv.rs`, `src/support/mod.rs` | New: safe CSV rows |
| `src/routes/web.rs` | The routes above |
| `resources/js/components/RsvpForm.vue` | New |
| `resources/js/invitation/preview.ts`, `useInvitation.ts`, `translations.ts`, `resources/js/pages/Invitation.vue` | The keys, `rsvpsOpen`, the wording |
| `resources/js/themes/*/Theme.vue`, `resources/js/themes/README.md` | The RSVP section in each theme |
| `resources/js/pages/Dashboard/Rsvps.vue`, `Pagination.vue`, `Wishes.vue` | New page and pages; search, statistics, downloads |
| `resources/js/types.ts` | `Rsvp`, `OwnRsvp`, `Paginated<T>`, the new props |
| `tests/rsvps.rs`, `tests/guest_lists.rs`, `tests/exports.rs`, `tests/tenancy.rs`, `tests/guest_limits.rs` | The scenarios below |
| `README.md`, `AGENTS.md`, `docs/backlog.md`, this file | RSVPs, exports, the phase's notes |

## Acceptance criteria

- With RSVPs off, an invitation's page is as it was. Owies & Israa's page, wishes and dashboard are unchanged apart from the new statistics, search and pages.
- With RSVPs on, a guest answers attending with a number or declining, sees their answer, and changes it from the same browser until the end of the wedding day.
- A guest's answer on one invitation is neither found nor changed from another invitation's host or session.
- Once an invitation has as many answers as its package allows, new answers are refused on the server, whatever the browser sends. Guests are told it is full, and guests who answered can still change their answer. The couple see the limit coming and reached.
- The couple see the number of answers, attending, people coming and declined, and the wish counts, and search, filter and page through both lists.
- The two CSV downloads open in Excel with Arabic intact, hold every row of the invitation and no other's, and a cell starting with `=` is shown as text.
- Deleting an invitation or account deletes its answers; a copy has none.
- The guest page and both dashboard lists have no horizontal scrolling at 320 px.

## Test scenarios

- An answer attending with 3, declining (stored with 0), with no name, with 0 or 11 people, and with a 301-character note.
- A second answer from the same session; changing one's own answer from attending to declining and back; `PATCH /rsvps/mine` with no answer in the session.
- RSVPs off, turned on, and turned off again; answering after the wedding day in its time zone, with `app.travel_to`; on a draft, unpublished and expired invitation (404, as for wishes).
- The limit under Basic: the 150th answer accepted, the 151st refused, a declined answer counting, one deleted by the couple freeing a place, an existing answer changed after the limit; an upgrade to Standard opening the form again; the complimentary package with no limit.
- The page's props never holding a count of answers or another guest's answer.
- Rate limits: a seventh try in a minute refused, and a busy invitation not using up a guest's tries on another.
- In `tests/tenancy.rs`: a session holding an RSVP id from another invitation; a forged `DELETE /rsvps/{id}` and export for another owner's invitation; one owner's statistics and downloads never counting another's rows.
- Wishes: search by name and by message, with `%` and `_` in the term, inside a tab; page 2 keeping the tab and the search; a page past the last; private wishes appearing only in their tab; counts covering the whole invitation.
- RSVP filters (attending, declined) with a search; a non-boolean `attending` refused.
- CSV: headings, the BOM, CRLF, quotes and commas and new lines inside a message, cells starting with `=`, `+`, `-`, `@` and a tab, an invitation with no rows, Arabic times in the wedding's time zone.
- Deleting an invitation and an account with answers; copying an invitation with answers and RSVPs on.
- The migrations on a copy of the production database: `takes_rsvps` off, the 49 wishes and their attachments unchanged.

## Pull requests

1. **RSVPs** (P7-2): the two tables, `Rsvp`, `takes_rsvps` and `rsvp-settings`, guests' answers and edits by session, closing at the end of the day, the limit through `Allowance`, deletion and copies, the isolation tests.
2. **The RSVP form in every theme** (P7-2): `<RsvpForm>`, the keys and `rsvpsOpen`, the wording in both languages, the 20 themes and their README, the preview.
3. **The couple's RSVPs page and statistics** (P7-2, P7-3): `Rsvps.vue`, the switch, the statistics, deleting an answer, the limit notices, the strip on the invitation's page.
4. **Filters, search and pagination** (P7-4, P7-1): both lists, `Pagination.vue`, and the tests that wishes keep their privacy and moderation.
5. **CSV export** (P7-5): `csv.rs` and the two downloads.
6. **Phones, browser check and docs** (P7-6): the check at 320, 360 and 390 px and its fixes; the README, `AGENTS.md`, the backlog and the phase's notes.

Each follows the usual process: a review, the fixes, green CI, then merged into `saas`. It is released to `main` with your approval.

## Decisions to confirm

| Decision | Proposed |
| --- | --- |
| RSVPs per invitation | Optional: off until the couple turn them on. Every existing invitation, Owies & Israa's included, starts off |
| What a guest gives | One name, coming or not, how many people including themselves, and an optional note for the couple. No name for each person, and no phone number |
| Most people per answer | 10, the same for every invitation. A maximum the couple set can come later if they ask |
| Deadline | No date field: RSVPs close at the end of the wedding day where it takes place, or earlier when the couple turn them off. «تأكيد الحضور» stays free wording |
| RSVPs and wishes | Separate answers, each optional; the RSVP form fills in the name from the guest's wish |
| Changing an answer | From the same browser until RSVPs close, even once the limit is reached. No delete: «لن أحضر» withdraws |
| What the RSVP limit counts | Answers, whether coming or not (Basic 150, Standard 500, Premium none), not people. One the couple deletes frees its place |
| What guests see of RSVPs | Only their own answer; no counts and no list |
| The couple adding answers by hand (guests who phoned) | Not in this phase |
| Search | By substring of name and message or note; no matching of Arabic letter forms |
| Pages | 20 wishes and 25 answers a page |
| CSV | Every row of the invitation, Arabic headings, UTF-8 with a byte order mark, formulas neutralized; attachments named, not linked |

## Risks

- **Owies & Israa's invitation changing.** RSVPs start off for it, no migration touches wishes, and a test runs the migrations on a copy of the production database. Its couple's list gains pages; nothing is removed.
- **A guest's answer reaching another invitation.** Answers are found only through `invitation.rsvps()` under a key holding the invitation's id, as wishes are; the isolation tests cover answers, deletes and downloads.
- **A limit enforced only in the browser.** `Allowance` decides on the server, and a test sends the request directly.
- **Duplicate answers** from a guest in two browsers inflate the counts, as wishes can. The couple see the names and can delete one. Linking answers to people needs guest lists, which this phase doesn't build.
- **A guest's text run as a formula** when the couple open the CSV. Every cell goes through `csv.rs`, with tests for each starting character.
- **Editing 20 themes at once** can break a layout. The section is the same in each, and the browser check covers six themes at phone widths. `npm run build` and the themes test render all of them.
- **Search missing Arabic spellings** (أحمد and احمد). It is a known limit, named in the decisions; normalization can follow if couples ask.
