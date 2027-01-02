# Phase 9b plan: guided builder and guest journey

Status: in progress, started on 2027-01-02 once staging existed; approved on 2027-01-01, after its reviews (#70), with your decisions of the same day. [Progress](#progress) has what was built and what is next. Covers backlog items P9b-1 to P9b-14, requirements UX-3 to UX-7 and UX-8's time zones (its guest languages wait with Arabic-only invitations, P9b-12, deferred), and the [UX and identity audit](../audits/2027-01-ux-audit.md)'s findings M-06 to M-11, M-13, M-14, the remainder of M-03, the reporting half of M-15 and M-16, following its §4 pull requests 3 to 6. The order is Phase 9, Phase 6, this phase, then Phase 10: it uses Phase 9's components, tabs and theme cards, and its end-to-end gate pays through Phase 6's payment sandbox.

Phase 9a ([occasions beyond weddings](phase-9a.md)), added on 2027-01-01 after this plan was approved, comes before this phase; [what it changes here](phase-9a.md#what-it-changes-in-phase-9b) is listed in its plan.

The goal is that a couple build, review and publish an invitation without guessing, that nothing reaches their guests until they say so, and that guests know what they share and find what they came for:
- **Publish deliberately:** one editing model, in which the design, the photo, the music and the details all wait in a draft until the couple publish or update.
- **Build:** a builder in steps, with theme pictures, saving as it goes and saying so, required fields marked, and sample details that look like samples and can't be published.
- **Guests:** an explicit choice of what is public, a clear RSVP page, a first screen that shows names, date and the way to answer, and a keepsake after the wedding.

Why "9b" and not a renumbering: Phases 10 and 11 and their item ids (P10-1, P11-7 and the rest) are named about 50 times across the plans, the product requirements and the backlog, and in past pull requests. A new number would rename them all for no gain; "9b" keeps every existing id. It is built after Phase 6, as you decided.

The audit's M-03 copy and the «في 0 من الردود» wording of M-14 were fixed in #69. M-03's remainder (a suggested address, and saying which can't change) is P9b-13.

## What exists today

| Today | Where |
| --- | --- |
| The builder is one page: the theme cards (swatches, the Arabic and English names, «الحالي», a package note on each card that needs one), the theme's palette and font, the photo and music, then the details form (names, families, wording, day, time zone, agenda, notes), and a fixed bar with the apply button | `resources/js/pages/Dashboard/Builder.vue`, `builder/` |
| The details already save as a draft once typing pauses (`DRAFT_PAUSE_MS`), with «جارٍ حفظ المسودة…», «حُفظت المسودة. ضيوفك لا يرونها بعد.», a refusal, an offline failure and a signed-out state, and the missing required fields listed before applying (`WeddingDraft::missing`, `missingLabel`). So the audit's "one save at bottom" is half right: the draft saves incrementally; what's missing is steps, marks by the field and a place to resume | `builder/draft.ts`, `dashboard/drafts.rs`, `src/support/wedding.rs` |
| Previewing a theme is already apart from choosing it: a click previews («اضغط على مظهر لمعاينته. لا يتغيّر شيء حتى تختاره.»), and «استخدم هذا المظهر» chooses. The share card's caption already says it is drawn from the saved details and asks to save first | `builder/ThemePicker.vue` |
| Choosing a theme (`PATCH /theme`), its palette and font (`/theme-settings`, validated against `active_theme()`), the photo (`/photo`) and the music (`/music`, which stores the first piece, `nahawand`, as `NULL`) take effect at once, for guests too; the builder says so («تُحفظ فوراً، ويراها ضيوفك ما دامت الدعوة منشورة»). Only the details wait for «احفظ وانشر للضيوف». Theme, look and music are refused when the package doesn't include them | `dashboard/theme.rs`, `theme_settings.rs`, `photos.rs`, `music.rs`, `PhotoAndMusic.vue`, `ThemeSettings.vue` |
| Replacing the photo counts the new one less the old against storage (P8-2); removal is always accepted | `dashboard/photos.rs` |
| `copy_for` copies the theme, details, draft, looks, music and the photo's file; `Invitation::delete_files` and account deletion delete the photo and attachments | `src/models/invitation.rs` |
| The preview frames have no loading, error or retry state | `builder/PreviewFrame.vue` |
| A new invitation has no applied details; the builder's fields start filled with the placeholder («اسم العريس», a day six months ahead, Asia/Riyadh, a 20:00 celebration with no place or map), which can be applied as they are. Publishing needs applied details (`publishing_problems`: `details`), not different ones | `wedding::placeholder()`, `Builder.vue`, `src/models/invitation.rs` |
| The English page title reads "Groom's name & Bride's name's Wedding" for the placeholder (`` `${groom.en} & ${bride.en}'s Wedding` ``); it is every live invitation's `<title>` | `resources/js/pages/Invitation.vue` |
| The time zone is a select of every IANA zone (`Intl.supportedValuesOf`). Every invitation is in both languages, with a language switch in each theme, and every name required in both | `builder/DetailsForm.vue`, `WeddingDraft::missing` |
| The attachments guests may send come only from the package (`Allowance::media()`); the couple have no setting | `src/models/entitlement.rs` |
| RSVPs are switched on the RSVPs page (`takes_rsvps`), at once; the builder doesn't show the RSVP form | `Dashboard/Rsvps.vue`, `dashboard/rsvp_settings.rs` |
| The wish form's two boxes, «أظهر رسالتي على حائط التهاني» and the attachment's, are ticked by default (`?? true`, or the guest's own wish's choice when editing), and the server takes a missing value as public (`#[serde(default = "public")]`). Every wish and attachment then waits for the couple's approval, and the guest is told so | `components/WishForm.vue`, `src/http/handlers/wishes.rs`, `translations.ts` |
| The couple's wishes have tabs with counts, «بانتظار الموافقة» among them, times on each wish, and deleting asks first (`window.confirm`). A public attachment pending on a private or approved wish has no tab (TD-8) | `Dashboard/Wishes.vue` |
| After the wedding day (`dayOver`), themes drop the countdown's heading and show `celebration`; the calendar link and the map links stay. Owies & Israa's guestbook stays open (`wishes_stay_open`) on a package that doesn't end | `invitation/useInvitation.ts`, `src/models/invitation.rs` |
| The RSVPs page shows answers, people coming and declines, the export, search and filters even with no answers, and a switch whose on and off differ by colour alone. There is no guest list, so "not yet answered" can't be counted | `Dashboard/Rsvps.vue` |
| The storage panel already shows the use by kind against the package's storage; it doesn't say what is left, or say anything particular without a package | `lifecycle/StoragePanel.vue` |
| Each theme lays out its own first screen; the RSVP and wishes sections come after the details | `resources/js/themes/*/Theme.vue` |
| The create page suggests no address; changing a kept invitation's address (one served at its own domain, `Hosts::is_kept`) answers 403 | `CreateInvitation.vue`, `dashboard/slugs.rs` |
| There is no staging environment | `deploy/` |

## Not in this phase

- **A guest list** with invitees and their pending answers: a feature of its own, not in the audit's scope of fixes.
- **Screenshots of themes** drawn by a headless browser, which would add a browser to the server (see [Decisions](#decisions-to-confirm)).
- **An English dashboard** (M-13's host language), as Phase 9 decided.
- **Arabic-only invitations** (P9b-12), deferred (decided 2027-01-01): they stay in the backlog and out of this phase's pull requests.
- **Automated end-to-end tests** in a browser stay P11-7's; this phase's gate is a recorded walk-through plus feature tests.

## Design

### One editing model (P9b-3, UX-4, M-08)

- **Everything guests see waits in the draft:** the theme, its palette and font, the photo, the music and the details. For an invitation that has been published, guests see what was last published until the couple press **حدّث الدعوة للضيوف**, or publish again if it is offline; an invitation never published applies as today (below).
- **Stored beside the draft:** `invitations` gains `draft_theme`, `draft_theme_settings`, `draft_music` and `draft_photo` (nullable), `draft_photo_bytes` (nullable) and `draft_photo_removed` (boolean, default false). `NULL` and `false` mean no pending change, so every existing row reads as having none. The existing routes write them instead of the live columns.
  - `draft_music` stores the chosen piece by name, the first piece as `nahawand`, since `NULL` means unchanged; applying turns `nahawand` into today's `NULL`, as `music.rs` does.
  - `theme_settings::update` validates the palette and font against the draft's theme, `draft_theme` or else `active_theme()`.
  - A pending photo is stored as a file like today's, at its own versioned path; replacing a pending photo deletes the pending one it replaces.
- **Package limits:** staging takes any theme, look and music the theme offers, so a couple can try before buying; applying and publishing refuse what the package doesn't include, naming it (see [Decisions](#decisions-to-confirm)).
- **One action applies them all:** `POST /update` (`dashboard::updates::store`) reads the stored draft, not the request. The builder first waits for its pending debounced save to finish, then posts, so what was typed last is applied. It validates the details as applying does today, checks the package, moves every pending value into place in one transaction, deletes the photo it replaced after the commit, redraws the share card and clears the draft. `publication::store` applies the draft first, so publishing a new invitation is one step. `DELETE /draft` discards all of it, the pending photo's file included.
- **Never-published invitations still apply as today.** Until an invitation is first published, nothing it holds reaches guests, so its details draft can still be applied with «احفظ التفاصيل» as now: the applied details are what `InvitationSummary::of`, `/share-card`, the list's cards, `InvitationLayout`'s header and `publishing_problems` read, so they show the couple's names, not the placeholder's. Its theme, look, photo and music may apply at once as today. The one editing model, everything waiting for **حدّث الدعوة للضيوف**, applies to an invitation that has been published at least once (published, unpublished, archived or expired since).
- **Storage:** a pending photo counts in addition to the live one, since both files are kept until applying; replacing a pending photo counts the new one less the pending one it replaces (P8-2's rule, applied to the pending slot); a pending removal frees nothing until it is applied, when the live photo's bytes go. `storage_used` adds `draft_photo_bytes`.
- **Every file is accounted for:** `copy_for` copies the pending columns and the pending photo's file, as it copies the photo; `Invitation::delete_files` and account deletion delete the pending photo too (NFR-7); the orphan cleanup (P8-5) counts `draft_photo` as referenced.
- **"Details never applied" becomes "never published and the draft incomplete"** in Phase 9's lifecycle rule (`invitations::show`, `invitations::destroy`), the Overview's next step and the list card's next action.
- **Live actions stay live and say so:** the RSVP switch, moderating wishes, the address, archiving and deleting are actions, not content; each says «يُطبَّق فوراً», and those guests notice ask first, as the address already does.
- **The preview shows the draft:** the builder's frames and `/preview` show the pending revision; `/preview?published=1` shows what guests see.
- **Not lost:** leaving the builder while a draft save is waiting or failed asks first (Inertia's `before` event and `beforeunload`).
- **Owies & Israa:** their live page changes only when they press update, as every invitation's.

### Builder in steps (P9b-1, UX-3, M-06)

- **Five steps**, each a section of the same page with its own address (`/edit?step=…`): **الأساسيات** (names, day, time zone), **التصميم** (theme, palette and font), **المحتوى** (families, wording, agenda and places, notes, photo, music), **خيارات الضيوف** (below) and **المراجعة** (below). A step bar at the top, a list of sections on desktop, «التالي» and «السابق» at the bottom; any step can be opened directly.
- **Required and optional are marked** by each field, and the errors `missing()` and validation give are shown beside their field, not only in a list. A step with something missing carries a mark in the step bar.
- **The draft's state is shown in the step bar,** using the states the draft already has (saving, saved, refused, offline, signed out), so it is visible from every step.
- **Resuming:** `/edit` without a step opens the first step with something missing, or the review once nothing is. The Design tab (Phase 9) opens it.
- Nothing about how the draft saves changes; the fields are the same `Wedding` and every theme still receives every field.

### The address (P9b-13, M-03)

- On the create page, an address is suggested from the names once typed in English, and can be changed.
- The Settings tab says which addresses can't be changed: an invitation served at a domain of its own, whose rename answers 403 today, says so instead of offering the form.

### Sample details (P9b-4, UX-5, M-09)

- **A new invitation's fields start empty,** with the placeholder's text as each field's hint (`placeholder`), not its value. The invitation wording, which is a suggestion rather than an identity, still starts filled.
- **The preview still shows the theme complete:** `previewable` fills what is empty from the placeholder, as today, and the preview's owner's bar says «الأسماء والتاريخ في المعاينة نموذجية حتى تكتبها» while it does. The calendar link is hidden in the preview while the day is the sample's.
- **Never published:** publishing and updating refuse names equal to the placeholder's (`wedding::is_placeholder`), besides the required fields.
- The English title follows `calTitle`'s "Wedding of X & Y". It is the `<title>` of every live invitation in English.

### Review (P9b-3, M-08)

- **A checklist:** required fields, the preview frame at phone and desktop width (the first screen as guests will see it, not a separate picture), the address and whether it is public, the share card, the package and what it allows, and what will change for guests (each pending part named).
- **One button** for the state: «انشر الدعوة» (with a package), «حدّث الدعوة للضيوف» (published), or «اختر باقة» to the Package tab (without one), which by then has Phase 6's checkout. After publishing: the exact address, copy and WhatsApp, and when it was published. Publishing from the review stays in place: the review shows the published state where the button was. This replaces Phase 9's "publishing lands on Overview" for publishing from the builder; publishing from the Overview still returns there.

### Themes in the builder (P9b-2, UX-3, M-07)

- **Pictures:** each theme's card shows its link-preview design drawn with the sample details, the half-size demo card Phase 9 draws (`/templates/{theme}/card.jpg?size=half`), cached and lazy-loaded; the selected theme's own card, drawn from this invitation's details, sits beside the preview. This is a partial answer to M-07: a link-preview card is each theme's `og.svg`, not the page itself; the live preview beside it is the page.
- **Tags:** `theme.json` gains `tags` from a fixed list (تراثي heritage, زهري floral, بسيط minimal, عصري modern); the README and `cargo test themes` require at least one. The builder filters by tag and by «المتاحة في باقتي» or «الكل».
- **Preview and choose** stay apart as they are; «الحالي» names what guests see, and a new «في المسودة» badge what will replace it.
- **The package note once:** a badge on the cards a package doesn't include, and one sentence above the cards, instead of a note on each.
- **The preview's states:** a skeleton (`Skeleton`, new in `resources/js/platform/`) until the frame says it is ready (`PREVIEW_READY`), an error with «أعد المحاولة» if it doesn't within 10 seconds, and «معاينة المسودة» over it.
- **The share card's caption** says it is redrawn when the couple publish or update, instead of asking them to save.

### Guest options and consent (P9b-4, P9b-6, UX-7, M-09, M-11)

- **Guest options step:** the RSVP switch (live, as above), with the preview showing the RSVP form on and off; what the map link is for and what the guest count means; and, shown only, which attachments guests may send under the package, with a link to the Package tab (see [Decisions](#decisions-to-confirm)).
- **Guests must choose what is public** (decided by you on 2027-01-01). The wish form asks, separately for the message and for an attachment: «على حائط التهاني» or «للعروسين فقط», with nothing preselected, and can't be sent until each shown choice is made, each missing one with its own message in `formFeedback` (today's fallback, `t.needBoth`, doesn't name it). The server takes the fields without a default: a new wish without `message_is_public`, or with an attachment and without `media_is_public`, is refused at that field in both languages, and so is a null or empty value, instead of being taken as public. Existing wishes keep their choices.
  - **Editing:** the form prefills the message's choice from the guest's own wish, and the attachment's only when that wish already has one. `wishes.media_is_public` is `NOT NULL` with a default of true, so every wish sent without an attachment holds a true nobody chose: from this phase a wish sent without an attachment stores false, and `PATCH /wishes/mine` requires `media_is_public` whenever a file arrives on a wish that had none, so a first attachment added later is never public without a choice.
  - **A tab opened before the release** still runs today's form, which sends both fields as true (`WishForm.vue`), and is accepted until the page is reloaded; the next load brings the new form.
  - **Consequence:** every guest of every invitation, Owies & Israa's live guestbook included, has one more required step before sending.
  - Below the choices, one sentence: everything public waits for the couple's approval first. After sending, the guest's notice says which parts are public and pending.
- **Words:** "after the couple see it" becomes "after the couple approve it", in both languages; text and attachment are always named apart.
- **The review queue:** the Overview (Phase 9) leads with what waits, wishes and attachments; the Guests tab gains a «مرفقات بانتظار الموافقة» filter with its count (TD-8). Deleting keeps its confirmation; approving and rejecting say what guests will see.
- Private media stays unreachable to guests: Phase 8's access tests (P8-4) cover it, and this phase adds the cases of a choice changed after approval.

### Time zones (P9b-7, UX-8, M-13)

- **Cities, not zones:** a searchable list of cities in Arabic and English (the Gulf, Egypt, Sudan, the Levant, Iraq, the Maghreb, Turkey, the UK, Malaysia and others customers use), each stored as its IANA zone as today; «مدينة أخرى» opens the full list. The browser's zone is suggested, and stays a suggestion until chosen. Existing invitations keep their zone.
- **Copy:** the preview's owner's bar and the builder's labels are reviewed for mixed right-to-left and left-to-right strings, punctuation and digits.

### Arabic-only invitations (P9b-12, NFR-3, M-13), deferred

Deferred (decided 2027-01-01), as it reaches every reader of the English fields, which a later plan must cover:

- the 20 themes and their language switch, and the 20 `og.svg` cards;
- `Closed.vue`'s English block;
- `Invitation.vue`'s English title and `calTitle`'s English calendar title;
- the dashboard list's names, if it shows English ones;
- `BilingualInput` and `WeddingDraft::missing`, which require both;
- `Wedding::link_preview()`, which reads Arabic only today and is unaffected.

When it is planned: `Wedding` gains `languages`, defaulting to both, so existing details read as they are; with Arabic only, the English fields are folded away and not required, themes hide their switch, and every reader above falls back to Arabic.

### RSVP page (P9b-8, GST-3, M-14)

- **Before switching on:** what guests will be asked, what the couple will see, and when answers close.
- **The switch says its state in words,** «مشغّلة» or «متوقفة», with a notice after each change.
- **With no answers:** no export, search or filters; an empty state with copying the invitation's link and sharing it.
- **Numbers kept apart:** answers, coming (people), declined, as today, each labelled; "not yet answered" isn't shown, as there is no guest list.

### The guests' lists and reports (P9b-9, MED-6, M-15)

- The Guests and RSVP tabs share one toolbar (search, filters, export), one counter style and the same empty, loading and error words, from Phase 9's components.
- The storage panel adds what is left, and without a package says that storage is counted against one once it is active.

### After the wedding (P9b-5, UX-6, PUB-8, M-10)

- **A keepsake, from the day after,** where the wedding takes place, reusing `dayOver`: `useInvitation` drops the calendar link and the agenda's map links while `dayOver` is true, and themes put the wishes first after the names when it is, keeping the day, the places and the photo below as memories. Each theme does it in its own design; `cargo test themes` checks each orders its sections on `dayOver`.
- **Owies & Israa's page adopts it too,** with no exemption switch (decided by you on 2027-01-01). Their guestbook stays open as long as their invitation does (`wishes_stay_open`), and their package still doesn't end. It is released only after you have seen it in their real theme with their real number of wishes, on staging or on a copy of production.
- The expired page (`Closed.vue`) is unchanged.

### The first screen (P9b-10, NFR-4, M-16)

- **In every theme, at 390 × 844,** the names and the date are on the first screen, and the way to answer and to write a wish is reachable from it: a shared `<GuestShortcuts>` (links to `#rsvp` and `#wishes`, shown when each is open) that each theme places in its own style, checked by `cargo test themes` like `RsvpForm`.
- **Themes whose first screen is a long lead-in** (the Andalusian's narrow desktop hero among them, which may be a live invitation's theme) are adjusted within their own design.
- Checked with long names (`fitNames`), 200% text and 48 wishes.

### Staging (P9b-14)

The gate needs somewhere to run that isn't production: a staging host with its own wildcard DNS and certificate, its own bucket, a mailer that delivers to a test inbox, and Phase 6's payment sandbox. None exists. It is provisioned before this phase starts (decided 2027-01-01): a second Forge site, which may share the server, with its own wildcard subdomain and certificate, a separate R2 bucket and a test mail inbox.

## Database changes

| Migration | Change |
| --- | --- |
| `add_draft_revision_to_invitations_table` | `draft_theme`, `draft_theme_settings`, `draft_music`, `draft_photo` (nullable strings), `draft_photo_bytes` (nullable), `draft_photo_removed` (boolean, default false) |

Existing rows read as having no pending change, and the previous release ignores the new columns, so it still runs on the migrated database. `theme.json`'s `tags` (and `Wedding.languages`, if built) are in JSON with defaults and need no migration.

## Routes

Under `/dashboard/invitations/{invitation}`:

| Route | Change |
| --- | --- |
| `GET /edit?step=` | The builder's step |
| `POST /update` | New: `dashboard::updates::store`, applying the stored draft for guests |
| `PATCH /details` | Kept for an invitation never published, applying its details as today; refused for one that has been published, which applies with `POST /update` |
| `PATCH /theme`, `PATCH /theme-settings`, `PATCH /music`, `POST /photo`, `DELETE /photo` | Write the draft |
| `DELETE /draft` | Discards the whole draft, the pending photo included |
| `POST /publication` | Applies the draft, then publishes |
| `GET /preview?published=1` | What guests see; without it, the draft |
| `GET /wishes?media=pending` | The attachments waiting (TD-8) |

At an invitation's host, `POST /wishes` requires `message_is_public`, and `media_is_public` with an attachment, refusing a missing, null or empty value; without an attachment `media_is_public` is stored as false. `PATCH /wishes/mine` keeps the wish's choices unless they are sent, and requires `media_is_public` when it brings the first file to a wish that had none.

## Affected files

| File | Change |
| --- | --- |
| `database/migrations/` | The draft revision |
| `src/models/invitation.rs` | The draft columns, `apply_draft`, `storage_used`, `copy_for`, `delete_files`, `publishing_problems` reading the draft |
| `src/http/handlers/dashboard/` (`updates.rs` new, `details.rs` only before the first publication, `drafts.rs`, `theme.rs`, `theme_settings.rs`, `music.rs`, `photos.rs`, `publication.rs`, `preview.rs`, `invitations.rs`, `overviews.rs`, `wishes.rs`, `rsvps.rs`, `slugs.rs`) | The draft revision, applying, the preview of either, the lifecycle rule and next step on the draft, the pending-attachment filter, the kept address |
| `src/http/handlers/account/` | Account deletion deletes pending photos |
| `src/console/` (the prune command from P8-5) | `draft_photo` counted as referenced |
| `src/support/wedding.rs` | `is_placeholder` |
| `resources/js/pages/Dashboard/Builder.vue`, `builder/` (`Steps.vue` new, `DetailsForm.vue`, `ThemePicker.vue`, `ThemeSettings.vue`, `PhotoAndMusic.vue`, `PreviewFrame.vue`, `Review.vue` new, `GuestOptions.vue` new, `timeZones.ts` new, `draft.ts`) | The steps, the review, guest options, cities, the preview's states, flushing the draft before updating |
| `resources/js/platform/Skeleton.vue` | New |
| `resources/js/pages/Dashboard/CreateInvitation.vue`, `Settings.vue` | The suggested address; the kept address said |
| `src/http/handlers/wishes.rs`, `resources/js/components/WishForm.vue`, `resources/js/invitation/translations.ts` | The required choice and its words |
| `resources/js/invitation/useInvitation.ts`, `resources/js/components/GuestShortcuts.vue` (new), `resources/js/themes/*/Theme.vue`, `theme.json`, `README.md` | The keepsake on `dayOver`, the shortcuts, tags, the first screen |
| `resources/js/pages/Invitation.vue` | The English title; the owner's bar's sample note |
| `resources/js/pages/Dashboard/` (`Rsvps.vue`, `Wishes.vue`, `Overview.vue`, `Package.vue`), `lifecycle/StoragePanel.vue` | The RSVP states, the shared toolbar, the queue, storage left |
| `tests/` (`builder.rs`, `publishing.rs`, `invitations.rs`, `account.rs`, `wishes.rs`, `wish_media.rs`, `rsvps.rs`, `themes.rs`, `storage_usage.rs`, `storage_limits.rs`, `slugs.rs`, `tenancy.rs`) | The scenarios below |
| `README.md`, `AGENTS.md`, `docs/backlog.md`, this file | The editing model, steps and options |

## Acceptance criteria

- Nothing guests see changes until the couple publish or update: not the theme, palette, font, photo, music or details. Discarding the draft removes all of it, its photo included. Live actions say they apply at once. No pending photo's file is left behind by a copy, a deletion or prune.
- A new couple reach a first preview and a first publish by following the steps, without help, and can open any step directly.
- Every required field is marked and its error shown beside it; the draft's state is visible from every step; `/edit` resumes where something is missing.
- A placeholder name can't be published or updated; sample details in the preview are labelled.
- Theme cards show each design's picture, can be filtered by tag and by package, and previewing a theme never changes what guests see.
- The review names everything that will change for guests and leads to the one action the state allows.
- A guest can't send a wish without choosing, for the message and for an attachment, whether it is public; existing wishes keep their choices; nothing private is shown publicly.
- The couple find every waiting wish and attachment from the Overview and the Guests tab.
- The time zone is chosen by city.
- The RSVP page explains itself before switching on, says its state in words, and shows no empty tools.
- From the day after the wedding, every theme leads with the wishes and shows no calendar or map link; Owies & Israa's guestbook stays open.
- In every theme at 390 × 844, the names and date are on the first screen with a way to the RSVP and the wishes.
- Every theme and every existing field still renders with any invitation's data.

## Test scenarios

Each is a feature test, a text guard in a Rust test that reads source files (as `tests/themes.rs` does), or a browser check; there is no JavaScript test runner, and none is added.

- Feature test: `PATCH /theme`, `/theme-settings`, `/music`, `POST` and `DELETE /photo` on a published invitation: guests' page unchanged (its props and the share card's version), the draft holds the change, `/preview` shows it and `/preview?published=1` doesn't.
- Feature test: `/theme-settings` checked against the draft's theme; the first piece staged as `nahawand` and applied as `NULL`; a theme outside the package staged, then refused at `POST /update` and at publishing.
- Feature test: `POST /update` applies everything at once, deletes the old photo after the commit, redraws the card and clears the draft; a validation failure applies nothing. `DELETE /draft` removes the pending photo's file.
- Feature test: `POST /publication` on a new invitation with a package: the draft applied and published in one; without a package: refused as today.
- Feature test: storage with a live and a pending photo, replacing the pending one, a pending removal; prune leaves a pending photo; a copy gets its own copy of the pending photo; deleting the invitation and the account deletes it.
- Feature test: existing invitations after the migration have no pending change.
- Feature test: Phase 9's bare address and list card for a never-published invitation with an incomplete and a complete draft.
- Browser check: typing then pressing update at once applies the last keystrokes (the flush before posting).
- Feature test: `/edit` for a new invitation (essentials), one with only the agenda missing (content), and a complete one (review); an unknown `?step=` falls back.
- Feature test: applying or publishing with the placeholder's names: refused; with empty required fields: refused, each named.
- Feature test: the create page's suggestion; the Settings tab of a kept invitation without the address form.
- Text guard (`tests/themes.rs`): every `theme.json` has a known tag; every theme places `<GuestShortcuts>` and orders its sections on `dayOver`.
- Feature test: `POST /wishes` without `message_is_public`: refused at that field, in both languages; with an attachment and without `media_is_public`: refused; with both: stored as chosen. Editing an existing wish keeps its choices. A public attachment made private after approval is no longer served to guests.
- Feature test: a wish sent without an attachment stores `media_is_public` false; `PATCH /wishes/mine` adding the first file without `media_is_public`: refused; with it: stored as chosen; replacing an existing file keeps the earlier choice unless one is sent.
- Feature test: a never-published invitation applies its details draft as today, and its summary, share card, list card and `publishing_problems` read the applied names; once published, `PATCH /details` is refused, and guests' page stays unchanged until `POST /update`.
- Browser check: the wish form with nothing preselected, editing prefilled from the guest's own wish, in both languages.
- Feature test: `GET /wishes?media=pending` lists public attachments waiting on private or approved wishes, and nothing of another invitation.
- Browser check: the keepsake from the day after where the wedding takes place, not before; no calendar or map link; Owies & Israa's form still open in their real theme with their wishes.
- Feature test: the RSVP page's props with the switch off, on with no answers, on with answers, and closed; browser check of their words.
- Feature test: the isolation tests for the new routes.

## Pull requests

1. **The editing model on the server, with the builder's update action** (P9b-3, M-08; audit PR 4): the migration, the routes writing the draft, `POST /update`, publishing that applies, `DELETE /draft`, the preview of either, the package checks at applying, storage, `copy_for`, deletions and prune, the lifecycle rule on the draft, never-published invitations applying as today. In the builder: `apply()` waits for the pending debounced save, then posts to `POST /update` instead of `PATCH /details` once the invitation has been published; a published invitation with only a pending theme, look, photo or music shows «حدّث الدعوة للضيوف» and what is pending; the existing controls' words say a change waits. Delivers: nothing reaches a published invitation's guests without an explicit update.
2. **The editing model in the builder, the steps and the review** (P9b-1, P9b-3, P9b-4, P9b-13, M-06, M-08, M-09, M-03; audit PR 3 and 4): the pending badges, live actions labelled, the navigation guard; the steps, marks and errors by the field, the draft's state in the step bar, resuming; empty fields with hints, placeholder names refused, the labelled preview, the English title; the guest options step with the RSVP switch, so it isn't empty; the review step; the suggested and kept address. Delivers: a guided builder over the same fields.
3. **Themes in the builder** (P9b-2, M-07; audit PR 3): pictures from Phase 9's cards, tags and filters, the «في المسودة» badge, the single package note, `Skeleton` and the frames' skeleton, error and retry, the share card's caption. Delivers: choosing a design by its picture.
4. **Guest options and consent** (P9b-4, P9b-6, M-09, M-11; audit PR 4): the rest of the guest options step (the RSVP preview, the map link and guest count help, the attachments shown), the wish form's required choice, its messages and words, `media_is_public` false without an attachment and required on a first attachment, the review queue and the pending-attachment filter (TD-8). Delivers: guests choose what is public, the couple see what waits.
5. **Time zones** (P9b-7, M-13): cities, the suggestion, the copy review. Delivers: a quicker essentials step. Arabic-only invitations (P9b-12) are deferred and not in this sequence.
6. **The RSVP page and the guests' lists** (P9b-8, P9b-9, M-14, M-15; audit PR 5): the RSVP states and empty state, the shared toolbar and words, storage left. Delivers: the two lists read alike and explain themselves.
7. **The keepsake after the wedding** (P9b-5, M-10; audit PR 5): `useInvitation` on `dayOver` and all 20 themes. Delivers: a memory-first page after the day, Owies & Israa's guestbook kept.
8. **The first screen** (P9b-10, M-16; audit PR 5): `<GuestShortcuts>` in all 20 themes and the long lead-ins shortened. Delivers: names, date and the way to answer at once on a phone.
9. **End-to-end gate** (P9b-11; audit PR 6), on staging with a disposable account: sign up, verify and reset; create a draft; an invalid and a taken address; resume a draft; every theme in both languages; a save interrupted offline; a package bought through Phase 6's payment sandbox, with a failure, a cancel and a retry; publish and open anonymously; an RSVP and a wish sent, moderated, public and private media; 320, 390, 768 and 1280 px; keyboard, focus, contrast and 200% zoom; archive, rename and delete on disposable fixtures; an old address redirecting; Owies & Israa's guestbook still working, opened and not written to. Time to first preview and first publish measured during the walk, not from analytics. It needs staging and Phase 8's private media and cleanup (P8-4, P8-5). Then the docs.

Each follows the usual process: a review, the fixes, green CI, then merged into `saas`. It is released to `main` with your approval. These change what guests of live invitations see or are asked, so each is released only with your explicit approval, with Owies & Israa's page checked after it: PR 1 (when changes reach guests), PR 2 (the English `<title>` of every live invitation), PR 4 (the required choice for every guest), PR 7 (the keepsake, after you have seen it in their theme with their wishes), PR 8 (every theme's first screen, the Andalusian's included). Arabic-only invitations (P9b-12), deferred, would join this list when planned.

## Progress

**Pull request 1, the editing model, built on 2027-01-02** (P9b-3, in review). As built, where it goes beyond or differs from the design above:

- **The builder and its preview read `Invitation::revised()`**, the invitation as the next update would leave it, never saved itself; everything guests see still reads the live columns. `pending_changes` names what waits (`theme`, `looks`, `music`, `photo`, `details`), and a change taken back by hand waits for nothing.
- **A copy takes what waits as its own.** A copy is a draft, whose design changes at once, so pending columns on it would hide later choices. It starts with the original's pending theme, looks, music and a file of its own of the pending photo; its unapplied details stay a draft.
- **Only a pending change is checked against the package.** What guests already have never stops an update, so a couple whose package became smaller can still correct a detail. Before the first publish, theme, looks and music are refused when chosen, as before.
- **Unfinished details hold back the whole update,** and publishing too: `details` when none were ever applied, `draft` when applied ones were since left unfinished.
- **While offline,** the builder's button is «اعتمد التعديلات», which applies for the next publish; publishing takes the draft with it either way.
- **The «في المسودة» badge** on the theme cards, planned for pull request 3, came with this one, as «الحالي» now names what guests see.
- **The preview's owner's bar** says when it shows changes guests don't have yet.
- **After the release,** a builder page opened before it still sends `PATCH /details`, which a published invitation now refuses; what was typed is kept as the draft, and reloading brings the new button.

**Next:** pull request 2, the steps, the review, sample details and the address, read with [what Phase 9a changes here](phase-9a.md#what-it-changes-in-phase-9b).

## Decisions to confirm

Approved on 2027-01-01 as below.

| Decision | Proposed |
| --- | --- |
| What waits in the draft, and when package limits apply | Decided: the theme, palette and font, photo, music and details wait; the RSVP switch, moderation, address, archiving and deleting stay live, labelled «يُطبَّق فوراً». Anything may be staged; the package is enforced at applying and publishing. This refines PUB-5 into UX-4 |
| Arabic-only invitations | Decided: cities now (PR 5), Arabic-only deferred (P9b-12 stays in the backlog), as it touches every reader of the English fields listed above |
| Theme pictures | Decided: Phase 9's link-preview cards with the sample details, and the invitation's own card for the chosen theme, a partial answer to M-07; no screenshots by a headless browser |
| Attachment kinds in guest options | Decided: shown only, from the package, as today; no setting for the couple |
| Staging | Decided: provisioned before this phase starts (P9b-14): a second Forge site, which may share the server, with its own wildcard subdomain and certificate, a separate R2 bucket, a test mail inbox and Phase 6's sandbox; used for your look at the keepsake and the gate |
| M-03's remainder | Decided: a suggested address from the names, and the Settings tab saying a kept address can't change, in PR 2 |
| Steps | Essentials, design, content, guest options, review; each also opened directly |
| Theme tags | تراثي, زهري, بسيط, عصري, one or more per theme |
| Placeholder names | Refused at publishing and updating |
| Time zones | A searchable list of cities stored as IANA zones, the full list behind «مدينة أخرى», the browser's zone suggested and confirmed |
| "Not yet answered" RSVPs | Not shown: there is no guest list |
| The gate | A recorded walk-through on staging with a disposable account, plus feature tests; automated browser tests stay with P11-7 |

Decided by you on 2027-01-01:

| Decision | Decided |
| --- | --- |
| Where the phase goes | "Phase 9b", after Phase 9 and Phase 6, before Phase 10, keeping every later id; the gate pays through Phase 6's sandbox |
| Guests' consent | Guests must choose public or private, for the message and for an attachment, before sending, with nothing preselected, on every invitation, Owies & Israa's included; the server refuses a missing choice instead of taking it as public; editing prefills the guest's own choices; existing wishes keep theirs. One more required step for every guest; released with your approval and their page checked |
| The keepsake for Owies & Israa | Their page adopts it, with no exemption switch, released only after you have seen it in their real theme with their wishes |

## Risks

- **Changing what live guests see.** The pull requests listed above are released one at a time with approval; Owies & Israa's page is checked after each, and nothing is written to their data.
- **A draft revision losing work or files.** One transaction applies it; the builder flushes its save before updating; the replaced photo is deleted only after the commit; a pending photo is counted, copied, deleted with its invitation and kept from prune; discarding is explicit.
- **Twenty themes each changed twice** (keepsake, first screen). Each change is small and the same in kind, `cargo test themes` checks each theme, and the browser check covers every theme in both languages.
- **Fewer wishes sent** because of the required choice. The copy is short and reviewed by you before release; the wish count is watched after it.
- **The cards not matching the page.** They are each theme's own link-preview design; the preview beside them is the page itself.
- **Steps hiding fields.** Every section stays reachable from the list, and nothing is required that wasn't before, except the guest's choice and real names.
- **No staging.** Without it, your look at the keepsake and the gate run on a copy of production on a private machine, which is slower and riskier for guests' data.
