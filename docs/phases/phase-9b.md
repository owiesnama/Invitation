# Phase 9b plan: guided builder and guest journey

Status: proposed on 2027-01-01, awaiting approval. Covers backlog items P9b-1 to P9b-11, requirements UX-3 to UX-8, and the [UX and identity audit](../audits/2027-01-ux-audit.md)'s findings M-06 to M-11, M-13, M-14, the reporting half of M-15 and M-16, following its §4 pull requests 3 to 6. It is built after Phase 9, whose platform components, tabs and theme cards it uses, and before Phase 10.

The goal is that a couple build, review and publish an invitation without guessing, that nothing reaches their guests until they say so, and that guests know what they share and find what they came for:
- **Build:** a builder in steps, with real theme pictures, saving as it goes and saying so, required fields marked, and sample details that look like samples and can't be published.
- **Publish deliberately:** one editing model, in which the design, the photo, the music and the details all wait in a draft until the couple publish or update.
- **Guests:** an explicit choice of what is public, a clear RSVP page, a first screen that shows names, date and the way to answer, and a keepsake after the wedding.

Why "9b" and not a renumbering: Phases 10 and 11 and their item ids (P10-1, P11-7 and the rest) are named about 50 times across the plans, the product requirements and the backlog, and in past pull requests. A new number would rename them all for no gain; "9b" keeps every existing id and says where it falls.

The audit's M-03 (the create page says the address can't be changed) and the «في 0 من الردود» wording of M-14 are fixed in a separate small pull request, not planned here.

## What exists today

| Today | Where |
| --- | --- |
| The builder is one page: the theme cards (swatches, the Arabic and English names, «الحالي», a package note on each card that needs one), the theme's palette and font, the photo and music, then the details form (names, families, wording, day, time zone, agenda, notes), and a fixed bar with the apply button | `resources/js/pages/Dashboard/Builder.vue`, `builder/` |
| The details already save as a draft once typing pauses, with «جارٍ حفظ المسودة…», «حُفظت المسودة. ضيوفك لا يرونها بعد.», a refusal, an offline failure and a signed-out state, and the missing required fields listed before applying (`WeddingDraft::missing`, `missingLabel`). So the audit's "one save at bottom" is half right: the draft saves incrementally; what's missing is steps, marks by the field and a place to resume | `builder/draft.ts`, `dashboard/drafts.rs`, `src/support/wedding.rs` |
| Choosing a theme (`PATCH /theme`), its palette and font (`/theme-settings`), the photo (`/photo`) and the music (`/music`) take effect at once, for guests too; the builder says so («تُحفظ فوراً، ويراها ضيوفك ما دامت الدعوة منشورة»). Only the details wait for «احفظ وانشر للضيوف» | `dashboard/theme.rs`, `theme_settings.rs`, `photos.rs`, `music.rs`, `PhotoAndMusic.vue`, `ThemeSettings.vue` |
| The share card shown in the builder is drawn from the applied details, not the draft | `ThemePicker.vue`, `dashboard/share_card.rs` |
| The preview frames have no loading, error or retry state | `builder/PreviewFrame.vue` |
| A new invitation has no applied details; the builder's fields start filled with the placeholder («اسم العريس», a day six months ahead, Asia/Riyadh, a 20:00 celebration), which can be applied as they are. Publishing needs applied details (`publishing_problems`: `details`), not different ones | `wedding::placeholder()`, `Builder.vue`, `src/models/invitation.rs` |
| The English page title reads "Groom's name & Bride's name's Wedding" for the placeholder (`` `${groom.en} & ${bride.en}'s Wedding` ``) | `resources/js/pages/Invitation.vue` |
| The time zone is a select of every IANA zone (`Intl.supportedValuesOf`). Every invitation is in both languages, with a language switch in each theme, and every name required in both | `builder/DetailsForm.vue`, `WeddingDraft::missing` |
| RSVPs are switched on the RSVPs page (`takes_rsvps`), at once; the builder doesn't show the RSVP form | `Dashboard/Rsvps.vue`, `dashboard/rsvp_settings.rs` |
| The wish form's two boxes, «أظهر رسالتي على حائط التهاني» and the attachment's, are ticked by default (`?? true`), and the server takes a missing value as public (`#[serde(default = "public")]`). Every wish and attachment then waits for the couple's approval, and the guest is told so | `components/WishForm.vue`, `src/http/handlers/wishes.rs`, `translations.ts` |
| The couple's wishes have tabs with counts, «بانتظار الموافقة» among them, times on each wish, and deleting asks first (`window.confirm`). A public attachment pending on a private or approved wish has no tab (TD-8) | `Dashboard/Wishes.vue` |
| After the wedding day, themes drop the countdown's heading and show `celebration`; the calendar link and the map links stay. Owies & Israa's guestbook stays open (`wishes_stay_open`) on a package that doesn't end | `invitation/useInvitation.ts`, `src/models/invitation.rs` |
| The RSVPs page shows answers, people coming and declines, the export, search and filters even with no answers, and a switch whose on and off differ by colour alone. There is no guest list, so "not yet answered" can't be counted | `Dashboard/Rsvps.vue` |
| Each theme lays out its own first screen; the RSVP and wishes sections come after the details | `resources/js/themes/*/Theme.vue` |

## Not in this phase

- **Checkout:** the review step names the package and links to the Package tab; paying is Phase 6's.
- **A guest list** with invitees and their pending answers: a feature of its own, not in the audit's scope of fixes.
- **Screenshots of themes** drawn by a headless browser, which would add a browser to the server (see [Decisions](#decisions-to-confirm)).
- **An English dashboard** (M-13's host language), as Phase 9 decided.
- **Automated end-to-end tests** in a browser stay P11-7's; this phase's gate is a recorded walk-through plus feature tests.

## Design

### Builder in steps (P9b-1, UX-3, M-06)

- **Five steps**, each a section of the same page with its own address (`/edit?step=…`): **الأساسيات** (names, day, time zone, languages), **التصميم** (theme, palette and font), **المحتوى** (families, wording, agenda and places, notes, photo, music), **خيارات الضيوف** (RSVPs, the wish form's attachments, as the package allows) and **المراجعة** (below). A step bar at the top, a list of sections on desktop, «التالي» and «السابق» at the bottom; any step can be opened directly, so an experienced couple go where they want.
- **Required and optional are marked** by each field, and the errors `missing()` and validation give are shown beside their field, not only in a list. A step with something missing carries a mark in the step bar.
- **The draft's state is shown in the step bar,** using the states the draft already has (saving, saved, refused, offline, signed out), so it is visible from every step, not only in the bottom bar.
- **Resuming:** `/edit` without a step opens the first step with something missing, or the review once nothing is. The Design tab (Phase 9) opens it.
- Nothing about how the draft saves changes; the fields are the same `Wedding` and every theme still receives every field.

### Sample details (P9b-4, UX-5, M-09)

- **A new invitation's fields start empty,** with the placeholder's text as each field's hint (`placeholder`), not its value. The invitation wording, which is a suggestion rather than an identity, still starts filled.
- **The preview still shows the theme complete:** `previewable` fills what is empty from the placeholder, as today, and the preview's owner's bar says «الأسماء والتاريخ في المعاينة نموذجية حتى تكتبها» while it does. The calendar and map links are hidden in the preview while the day or the place is the sample's.
- **Never published:** publishing and updating refuse names equal to the placeholder's (`wedding::is_placeholder`), besides the required fields, so a draft opened and applied untouched can't go out.
- The English title follows `calTitle`'s "Wedding of X & Y".

### Themes in the builder (P9b-2, UX-3, M-07)

- **Real pictures:** each theme's card shows its design drawn with the sample details, the half-size demo card Phase 9 draws (`/templates/{theme}/card.jpg?size=half`), cached and lazy-loaded; the selected theme's own card, drawn from this invitation's details, is shown beside the preview.
- **Tags:** `theme.json` gains `tags` from a fixed list (تراثي heritage, زهري floral, بسيط minimal, عصري modern); the README and `cargo test themes` require at least one. The builder filters by tag and by «المتاحة في باقتي» or «الكل».
- **Preview and apply are two things:** clicking a card previews it; «اختر هذا التصميم» puts it in the draft (see the editing model). «الحالي» names what guests see; «في المسودة» what will replace it.
- **The package note once:** a badge on the cards a package doesn't include, and one sentence above the cards, instead of a note on each.
- **The preview's states:** a skeleton until the frame says it is ready (`PREVIEW_READY`), an error with «أعد المحاولة» if it doesn't within 10 seconds, and «معاينة المسودة» over it.
- **The share card says when it changes:** «تُحدَّث بطاقة المشاركة حين تنشر أو تحدّث الدعوة».

### One editing model (P9b-3, UX-4, M-08)

- **Everything guests see waits in the draft:** the theme, its palette and font, the photo, the music and the details. Guests see what was last published until the couple publish (a draft or unpublished invitation) or press **حدّث الدعوة للضيوف** (a published one).
- **Stored beside the draft:** `invitations` gains `draft_theme`, `draft_theme_settings`, `draft_music` and `draft_photo` with `draft_photo_bytes` and `draft_photo_removed`. Empty means unchanged. The existing routes write them instead of the live columns.
- **One action applies them all:** `POST /update` (`dashboard::updates::store`) validates the details as applying does today, moves every pending value into place in one transaction, deletes the photo it replaced after the commit, redraws the share card and clears the draft. `publication::store` applies the draft first, so publishing a new invitation is one step. `DELETE /draft` discards all of it, the pending photo's file included.
- **Live actions stay live and say so:** the RSVP switch, moderating wishes, the address, archiving and deleting are actions, not content; each says «يُطبَّق فوراً», and those guests notice ask first, as the address already does.
- **The preview shows the draft:** the builder's frames and `/preview` show the pending revision; `/preview?published=1` shows what guests see.
- **Not lost:** leaving the builder while a draft save is waiting or failed asks first (Inertia's `before` event and `beforeunload`).
- **Storage:** a pending photo counts towards storage (`storage_used` adds `draft_photo_bytes`), and the orphan cleanup (P8-5) counts `draft_photo` as referenced, with a test.
- **Owies & Israa:** their live page changes only when they press update, as every invitation's.

### Review (P9b-3, M-08)

- **A checklist:** required fields, a picture of the first screen at phone and desktop width, the address and whether it is public, the share card, the package and what it allows, and what will change for guests (each pending part named).
- **One button** for the state: «انشر الدعوة» (with a package), «حدّث الدعوة للضيوف» (published), or «اطلب باقة» to the Package tab (without one). After publishing: the exact address, copy and WhatsApp, and when it was published.

### Guest options and consent (P9b-4, P9b-6, UX-7, M-09, M-11)

- **Guest options step:** the RSVP switch (live, as above), with the preview showing the RSVP form on and off; what the map link is for and what the guest count means; which attachments guests may send, as the package allows.
- **An explicit choice of what is public.** The wish form asks, separately for the message and for the attachment: «على حائط التهاني» or «للعروسين فقط», with neither chosen until the guest chooses, and the server requires the answer (no default). Below, one sentence: everything public waits for the couple's approval first. After sending, the guest's notice says which parts are public and pending. **This changes how guests of a live invitation, Owies & Israa's included, are asked; existing wishes keep their choices.** It needs your decision (see [Decisions](#decisions-to-confirm)).
- **Words:** "after the couple see it" becomes "after the couple approve it", in both languages; text and attachment are always named apart.
- **The review queue:** the Overview (Phase 9) leads with what waits, wishes and attachments; the Guests tab gains a «مرفقات بانتظار الموافقة» filter with its count (TD-8). Deleting keeps its confirmation; approving and rejecting say what guests will see.
- Private media stays unreachable to guests: Phase 8's access tests (P8-4) cover it, and this phase adds the cases of a choice changed after approval.

### Time zones and guest languages (P9b-7, UX-8, NFR-3, M-13)

- **Cities, not zones:** a searchable list of cities in Arabic and English (the Gulf, Egypt, Sudan, the Levant, Iraq, the Maghreb, Turkey, the UK, Malaysia and others customers use), each stored as its IANA zone as today; «مدينة أخرى» opens the full list. The browser's zone is suggested, and stays a suggestion until chosen. Existing invitations keep their zone.
- **Guest languages:** the essentials step asks «العربية والإنجليزية» or «العربية فقط». `Wedding` gains `languages`, defaulting to both, so existing details read as they are. With Arabic only, the English fields are folded away and not required, themes hide their language switch (`useInvitation` gives `bilingual`, checked by `cargo test themes`), and the share card draws the Arabic names.
- **Copy:** the preview's owner's bar and the builder's labels are reviewed for mixed right-to-left and left-to-right strings, punctuation and digits.

### RSVP page (P9b-8, GST-3, M-14)

- **Before switching on:** what guests will be asked, what the couple will see, and when answers close.
- **The switch says its state in words,** «مشغّلة» or «متوقفة», with a notice after each change.
- **With no answers:** no export, search or filters; an empty state with copying the invitation's link and sharing it.
- **Numbers kept apart:** answers, coming (people), declined, as today, each labelled; "not yet answered" isn't shown, as there is no guest list.

### The guests' lists and reports (P9b-9, MED-6, M-15)

- The Guests and RSVP tabs share one toolbar (search, filters, export), one counter style and the same empty, loading and error words, from Phase 9's components.
- The Package tab's storage names the package's budget, used and left, in units a couple read (م.ب and غ.ب), and without a package says that storage is counted once one is active.

### After the wedding (P9b-5, UX-6, PUB-8, M-10)

- **A keepsake, from the day after,** where the wedding takes place: `useInvitation` gives `keepsake`, drops the calendar link and the agenda's map links, and themes put the wishes first after the names, keeping the day, the places and the photo below as memories. Each theme does it in its own design; `cargo test themes` checks each reads `keepsake`.
- **Owies & Israa's guestbook** stays open as long as their invitation does (`wishes_stay_open`), and their package still doesn't end. Their page changes to the keepsake order with the release, with your approval.
- The expired page (`Closed.vue`) is unchanged.

### The first screen (P9b-10, NFR-4, M-16)

- **In every theme, at 390 × 844,** the names and the date are on the first screen, and the way to answer and to write a wish is reachable from it: a shared `<GuestShortcuts>` (links to `#rsvp` and `#wishes`, shown when each is open) that each theme places in its own style, checked by `cargo test themes` like `RsvpForm`.
- **Themes whose first screen is a long lead-in** (the Andalusian's narrow desktop hero among them) are adjusted within their own design.
- Checked with long names (`fitNames`), 200% text and 48 wishes.

## Database changes

| Migration | Change |
| --- | --- |
| `add_draft_revision_to_invitations_table` | `draft_theme`, `draft_theme_settings`, `draft_music`, `draft_photo` (nullable strings), `draft_photo_bytes` (nullable), `draft_photo_removed` (boolean, false) |

The previous release ignores the new columns, so it still runs on the migrated database. `Wedding.languages` and `theme.json`'s `tags` are in JSON with defaults and need no migration.

## Routes

Under `/dashboard/invitations/{invitation}`:

| Route | Change |
| --- | --- |
| `GET /edit?step=` | The builder's step |
| `POST /update` | New: `dashboard::updates::store`, applying the draft for guests |
| `PATCH /details` | Removed: applying is `POST /update`, or publishing |
| `PATCH /theme`, `PATCH /theme-settings`, `PATCH /music`, `POST /photo`, `DELETE /photo` | Write the draft |
| `DELETE /draft` | Discards the whole draft, the pending photo included |
| `POST /publication` | Applies the draft, then publishes |
| `GET /preview?published=1` | What guests see; without it, the draft |
| `GET /wishes?media=pending` | The attachments waiting (TD-8) |

At an invitation's host, `POST /wishes` and `PATCH /wishes/mine` require `message_is_public`, and `media_is_public` with an attachment.

## Affected files

| File | Change |
| --- | --- |
| `resources/js/pages/Dashboard/Builder.vue`, `builder/` (`Steps.vue` new, `DetailsForm.vue`, `ThemePicker.vue`, `ThemeSettings.vue`, `PhotoAndMusic.vue`, `PreviewFrame.vue`, `Review.vue` new, `GuestOptions.vue` new, `timeZones.ts` new, `draft.ts`) | The steps, the review, guest options, cities, the preview's states |
| `src/http/handlers/dashboard/` (`updates.rs` new, `details.rs` removed, `drafts.rs`, `theme.rs`, `theme_settings.rs`, `music.rs`, `photos.rs`, `publication.rs`, `preview.rs`, `invitations.rs`, `wishes.rs`, `rsvps.rs`) | The draft revision, applying, the preview of either, the review's data, the pending-attachment filter |
| `src/models/invitation.rs` | The draft columns, `apply_draft`, `storage_used`, `publishing_problems` reading the draft |
| `src/support/wedding.rs` | `languages`, `is_placeholder`, `missing()` by language |
| `src/support/share_card.rs`, `resources/js/themes/*/og.svg` | Arabic-only cards |
| `src/console/` (the prune command from P8-5) | `draft_photo` counted as referenced |
| `src/http/handlers/wishes.rs`, `resources/js/components/WishForm.vue`, `resources/js/invitation/translations.ts` | The required choice and its words |
| `resources/js/invitation/useInvitation.ts`, `resources/js/components/GuestShortcuts.vue` (new), `resources/js/themes/*/Theme.vue`, `theme.json`, `README.md` | `keepsake`, `bilingual`, the shortcuts, tags, the first screen |
| `resources/js/pages/Invitation.vue` | The English title; the owner's bar's sample note |
| `resources/js/pages/Dashboard/` (`Rsvps.vue`, `Wishes.vue`, `Overview.vue`, `Package.vue`), `lifecycle/StoragePanel.vue` | The RSVP states, the shared toolbar, the queue, storage words |
| `database/migrations/` | The draft revision |
| `tests/` (`builder.rs`, `publishing.rs`, `wishes.rs`, `wish_media.rs`, `rsvps.rs`, `themes.rs`, `storage_usage.rs`, `tenancy.rs`) | The scenarios below |
| `README.md`, `AGENTS.md`, `docs/backlog.md`, this file | The editing model, steps and options |

## Acceptance criteria

- A new couple reach a first preview and a first publish by following the steps, without help, and can open any step directly.
- Every required field is marked and its error shown beside it; the draft's state is visible from every step; `/edit` resumes where something is missing.
- A placeholder name can't be published or updated; sample details in the preview are labelled.
- Theme cards show each design's picture, can be filtered by tag and by package, and previewing a theme never changes what guests see.
- Nothing guests see changes until the couple publish or update: not the theme, palette, font, photo, music or details. Discarding the draft removes all of it, its photo included. Live actions say they apply at once.
- The review names everything that will change for guests and leads to the one action the state allows.
- A guest can't send a wish without choosing, for the message and for an attachment, whether it is public; existing wishes keep their choices; nothing private is shown publicly.
- The couple find every waiting wish and attachment from the Overview and the Guests tab.
- The time zone is chosen by city; an Arabic-only invitation shows no English, no language switch, and requires no English field.
- The RSVP page explains itself before switching on, says its state in words, and shows no empty tools.
- From the day after the wedding, every theme leads with the wishes and shows no calendar or map link; Owies & Israa's guestbook stays open.
- In every theme at 390 × 844, the names and date are on the first screen with a way to the RSVP and the wishes.
- Every theme and every existing field still renders with any invitation's data.

## Test scenarios

- `/edit` for a new invitation (essentials), one with only the agenda missing (content), and a complete one (review); `?step=` unknown falls back.
- Applying or publishing with the placeholder's names: refused; with empty required fields: refused, each named.
- `PATCH /theme`, `/theme-settings`, `/music`, `POST` and `DELETE /photo` on a published invitation: guests' page unchanged (its props and the share card's version), the draft holds the change, `/preview` shows it and `/preview?published=1` doesn't.
- `POST /update`: everything applied at once, the old photo deleted after the commit, the card redrawn, the draft cleared; a validation failure applies nothing. `DELETE /draft` removes the pending photo's file.
- `POST /publication` on a new invitation with a package: the draft applied and published in one; without a package: refused as today.
- Storage counts a pending photo; prune doesn't touch it.
- Theme tags: every `theme.json` has a known tag (`cargo test themes`); a theme outside the package is filtered under «المتاحة في باقتي».
- `POST /wishes` without `message_is_public`: refused at that field, in both languages; with an attachment and without `media_is_public`: refused; with both: stored as chosen. Editing an existing wish keeps its choices. A public attachment made private after approval is no longer served to guests.
- `GET /wishes?media=pending` lists public attachments waiting on private or approved wishes, and nothing of another invitation.
- `languages` absent from existing details reads as both; Arabic only: English names not required, the switch hidden in every theme, the card drawn in Arabic.
- `keepsake` from the day after where the wedding takes place, not before; the calendar and map links gone; `wishes_stay_open` still keeps Owies & Israa's form open.
- Every theme reads `keepsake`, `bilingual` and places `<GuestShortcuts>` (`cargo test themes`).
- RSVP page with the switch off, on with no answers, on with answers, and closed.
- The isolation tests for the new routes.

## Pull requests

1. **Builder in steps and sample details** (P9b-1, P9b-4, M-06, M-09; audit PR 3): the steps and their addresses, marks and errors by the field, the draft's state in the step bar, resuming, empty fields with hints, placeholder names refused, the labelled preview, the English title. Delivers: a guided builder over the same fields.
2. **Themes in the builder and the preview's states** (P9b-2, M-07; audit PR 3): pictures from Phase 9's cards, tags and filters, preview and choose apart, the single package note, the frames' skeleton, error and retry, the share card's note. Delivers: choosing a design by what it looks like.
3. **One editing model and the review** (P9b-3, M-08; audit PR 4): the draft columns, `POST /update`, publishing that applies, the preview of either, live actions labelled, the navigation guard, storage and prune, the review step and its checklist. Delivers: nothing reaches guests without an explicit publish or update.
4. **Guest options and consent** (P9b-4, P9b-6, M-09, M-11; audit PR 4): the guest options step with the RSVP preview, the wish form's required choice and its words, the review queue and the pending-attachment filter (TD-8). Delivers: guests choose what is public, the couple see what waits. Merged only after your decision on consent.
5. **Time zones and guest languages** (P9b-7, M-13): cities, the suggestion, `languages` through the builder, the themes and the cards, the copy review. Delivers: a quicker essentials step and Arabic-only invitations.
6. **The RSVP page and the guests' lists** (P9b-8, P9b-9, M-14, M-15; audit PR 5): the RSVP states and empty state, the shared toolbar and words, the storage words. Delivers: the two lists read alike and explain themselves.
7. **The keepsake after the wedding** (P9b-5, M-10; audit PR 5): `keepsake` in `useInvitation` and in all 20 themes. Delivers: a memory-first page after the day, Owies & Israa's guestbook kept.
8. **The first screen** (P9b-10, M-16; audit PR 5): `<GuestShortcuts>` in all 20 themes and the long lead-ins shortened. Delivers: names, date and the way to answer at once on a phone.
9. **End-to-end gate** (P9b-11; audit PR 6): on a staging copy with a disposable account: sign up, verify and reset; create a draft; an invalid and a taken address; resume a draft; every theme in both languages and Arabic only; a save interrupted offline; a package asked for and granted with `package:grant` (no checkout exists to sandbox until Phase 6); publish and open anonymously; an RSVP and a wish sent, moderated, public and private media; 320, 390, 768 and 1280 px; keyboard, focus, contrast and 200% zoom; archive, rename and delete on disposable fixtures; an old address redirecting; Owies & Israa's guestbook still working, opened and not written to. Time to first preview and first publish measured during the walk, not from analytics. Then the docs.

Each follows the usual process: a review, the fixes, green CI, then merged into `saas`. It is released to `main` with your approval. PRs 3, 4 and 7 change what guests of live invitations see or are asked, so each is released only with your explicit approval, and Owies & Israa's page is checked after each.

## Decisions to confirm

| Decision | Proposed |
| --- | --- |
| Where the phase goes | "Phase 9b", after Phase 9 and before Phase 10, keeping every later id |
| Steps | Essentials, design, content, guest options, review; each also opened directly |
| What waits in the draft | The theme, palette and font, photo, music and details; RSVP switch, moderation, address, archiving and deleting stay live, labelled «يُطبَّق فوراً». This refines PUB-5 ("show to guests once saved") into UX-4 |
| Theme pictures | Phase 9's demo cards with the sample details, and the invitation's own card for the chosen theme; no screenshots by a headless browser |
| Theme tags | تراثي, زهري, بسيط, عصري, one or more per theme |
| Placeholder names | Refused at publishing and updating |
| Guests' consent | **Your decision; it changes a default for a live invitation's guests.** Proposed: a required choice for the message and for an attachment, none preselected. Other options: unticked boxes (private unless the guest ticks, which may empty a public wall), or today's ticked boxes with clearer words. Existing wishes keep their choices either way |
| Guest languages | Arabic and English, or Arabic only; English only isn't offered for an Arabic-first product |
| Time zones | A searchable list of cities stored as IANA zones, the full list behind «مدينة أخرى», the browser's zone suggested and confirmed |
| The keepsake for Owies & Israa | **Your decision.** Proposed: their page takes the keepsake order like every invitation once you've seen it on staging; or they keep today's order |
| "Not yet answered" RSVPs | Not shown: there is no guest list |
| The gate | A recorded walk-through on staging with a disposable account, plus feature tests; automated browser tests stay with P11-7 |

## Risks

- **Changing what live guests see.** PRs 3, 4 and 7 are released one at a time with approval; Owies & Israa's page is checked after each, and nothing is written to their data.
- **A draft revision losing work or files.** One transaction applies it; the replaced photo is deleted only after the commit; a pending photo is counted and kept from prune; discarding is explicit.
- **Twenty themes each changed twice** (keepsake, first screen). Each change is small and the same in kind, `cargo test themes` checks each theme, and the browser check covers every theme in both languages.
- **The consent change lowering public wishes.** The proposed required choice doesn't push either way; the copy is reviewed by the owner before release.
- **Arabic-only cards.** Every `og.svg` is drawn with Arabic-only details in the tests before release.
- **The demo cards not matching the page.** They are each theme's own card design; the preview beside them is the page itself.
- **Steps hiding fields.** Every section stays reachable from the list, and nothing is required that wasn't before, except the guest's choice and real names.
