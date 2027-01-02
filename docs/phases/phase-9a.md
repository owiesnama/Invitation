# Phase 9a plan: occasions beyond weddings

Status: done, released on 2027-01-01 and 2027-01-02. The owner asked for the work to start on 2027-01-01, ahead of the rest of Phase 6, so it is built with the decisions proposed in [Decisions to confirm](#decisions-to-confirm), which the owner can still change. Part 1 (pull requests 1 to 3, sent as one) and pull requests 4 to 6, also sent as one, were released on 2027-01-01 (#108); pull request 7 on 2027-01-02 (#113); [Progress](#progress) has what was done and what is next. Covers backlog items P9a-1 to P9a-7 and requirements INV-11 to INV-13.

The problem: the platform is for anyone hosting an event, "at first a wedding" ([product requirements](../prd.md)), but every invitation is a wedding. There is no occasion type. «عنوان المناسبة» is free text, so someone can write «حفل تخرج» there and still has to name a groom and a bride, and their guests still read «تهاني للعروسين».

The goal: the customer first says what they are hosting, and the builder, the invitation, its link preview and the dashboard then speak of that occasion. Every wedding, Owies & Israa's first, stays exactly as it is.

Why before Phase 9b: that phase rebuilds the builder into steps, whose first is the names, and rewrites the sample details. Built first, occasions are an input to that work; built after, they would redo it. It is named "9a" so that no existing phase or item id changes.

## The occasions

| Key | In the builder | Names | Part |
| --- | --- | --- | --- |
| `wedding` | زفاف | Couple | Today's, the default |
| `engagement` | خطوبة | Couple | 1 |
| `marriage_contract` | عقد قران | Couple | 1 |
| `graduation` | تخرج | One | 2 |
| `birthday` | عيد ميلاد | One | 2 |
| `newborn` | مولود / عقيقة | One | 2 |
| `other` | مناسبة أخرى | One: a name or a title | 2 |

**Couple** is today's layout: two required names joined by «و», with two optional families. **One** is a single required name or title and one optional family or host line. Two people in a one-name occasion, such as twins, are written in the one field.

## What exists today

| Today | Where |
| --- | --- |
| `groom` and `bride` are required in both languages; `groom_family` and `bride_family` are optional; the details are JSON in `invitations.details`, and the unfinished ones in `draft` | `Wedding`, `WeddingDraft` and `missing()` in `src/support/wedding.rs` |
| A new invitation's starter text is a wedding's; it is also what shows while `details` is `NULL` | `wedding::placeholder()`, `Invitation::wedding()` |
| The link preview's title is always «دعوة زفاف … و…» | `Wedding::link_preview` |
| The browser title is «دعوة زفاف … · …'s Wedding»; the closed page's is «دعوة زفاف …» | `resources/js/pages/Invitation.vue`, `Closed.vue` |
| Guests' words name the wedding or the couple in both languages: `married`, `celebrated`, `detailsTitle`, `wishesTitle`, `wishesLede`, the approval, privacy and RSVP messages, and `calTitle` | `resources/js/invitation/translations.ts` |
| **19 of the 20 themes print the verse on marriage (Ar-Rum 30:21)**, its Arabic written in each `Theme.vue` and its English in `translations.ts`; only `minimal` has none | `resources/js/themes/*/Theme.vue` |
| All 20 themes draw `couple.groom`, a joining ornament or «و», and `couple.bride` in the heading, the closing and the photo's `alt`; each `og.svg` joins the two names, in six of them (`bold`, `burgundy`, `ink`, `kraft`, `lavender`, `red-sea`) with a coloured «و», and `minimal` on two lines | `resources/js/themes/` |
| The dashboard speaks of «العروسان», «اسم العروس», «يوم الزفاف» and «للعروسين فقط» | `DetailsForm.vue`, `draft.ts`, `InvitationCard.vue`, `Overview.vue`, `Rsvps.vue`, `Wishes.vue`, `PackagePanel.vue`, `InvitationLayout.vue` |
| The list's summary and the retention email join two names | `InvitationSummary::of` in `src/http/handlers/dashboard/mod.rs`, `src/support/retention.rs` |
| The public site, its structured data and the policies sell wedding invitations | `src/http/handlers/marketing/`, `resources/js/pages/Marketing/`, `MarketingLayout.vue`, `resources/og/marhab.svg`, `resources/legal/` |
| Creating asks for the address and the theme only | `CreateInvitation.vue`, `NewInvitation` |
| `InvitationStatus::Draft` means never published; a copy starts as one | `src/models/invitation.rs` |
| The day, time zone, agenda, countdown, photo, music, wishes, RSVPs, packages and storage do not depend on the occasion | |

## Not in this phase

- **Condolences (عزاء)** and other solemn occasions: the countdown, music, ornaments and «تهاني» are all celebratory. They would need their own design.
- **Business events, tickets and paid entry.**
- **Fields of its own per occasion**, such as a university, an age or a birth date: the title, the wording and the agenda hold them.
- **Themes made for one occasion**, and a filter by occasion in the gallery. Every theme serves every occasion.
- **Prices by occasion.** Packages stay as they are.
- **Renaming `Wedding`, `wedding.rs` or the `wedding` prop.** It would touch every theme and test for no gain to anyone using the app. The names stay, as the theme tokens kept `gold`.

## Design

### The occasion (P9a-1, INV-11)

- `Occasion`, an enum beside `Invitation`, stored in a new column `invitations.occasion`, not null, default `wedding`, so every existing row is a wedding without being written to. It is a column and not part of the details because a new invitation has no details, yet its starter text already depends on it.
- `Occasion::names()` answers `Couple` or `One`. Code branches on that for layout and on the occasion for words only.
- `wedding::placeholder()` takes the occasion. `copy_for` copies it.
- An occasion is accepted only if it is offered: `Occasion::offered()` lists the released ones, so each part is merged in pieces and opened by its last pull request. The server refuses the rest.

### Changing it later

- **Free until first published** (`status` is `Draft`), then fixed, and the Settings tab says why. Guests who answered a graduation must not find it an engagement, and a copy, which starts as a draft, covers the rare mistake.
- Changing it moves any applied details back into the draft, in one update, so nothing applied under one occasion is published under another. Wording still equal to the old occasion's starter text becomes the new one's; anything the customer wrote is kept. Names stay in the draft in their own fields, so changing back loses nothing.

### The names (P9a-4, INV-12)

- `Wedding` gains `honoree: Option<Name>` and `honoree_family: Wording`; `groom` and `bride` become optional. Which are required depends on the occasion **on the invitation's row, never on the request**, in applying and in `WeddingDraft::missing`.
- Details saved before this phase must still read: every new field has a default. New fields are left out of the JSON when empty, so a wedding's saved details, and the share card version made from them, don't change for that reason.
- One function on the server and one in `useInvitation` turn names into text («يوسف وسارة», «ليان»), replacing each `format!("{} و{}")`. `useInvitation` gives themes `names.first`, `names.second` (absent for one name) and `names.joined`.

### Words by occasion (P9a-2, INV-13)

- `translations.ts` keeps its keys; those that name the occasion or its hosts take their text from the occasion. Themes keep reading `t`, so most need no change for this.
- Weddings keep today's sentences to the letter, held by a test. Engagement and marriage contract keep «العروسان» where it is right and change what names the event.
- One-name occasions say **«أصحاب الدعوة»**, "the hosts", for whoever approves and reads. It avoids guessing the honoree's gender, as «صاحب» or «صاحبة» would.
- **The verse** moves from the themes into one shared place, shown only for the occasions it suits; without it a theme leaves no gap, as `minimal` already shows.

First wording, for the owner to correct:

| Occasion | Link preview and title | Details heading | After the day |
| --- | --- | --- | --- |
| `wedding` | دعوة زفاف يوسف وسارة | تفاصيل حفل الزفاف | تمّ الزفاف بحمد الله. شكراً لكونكم جزءاً من فرحتنا. |
| `engagement` | دعوة خطوبة يوسف وسارة | تفاصيل حفل الخطوبة | تمّت الخطوبة بحمد الله. شكراً لكونكم جزءاً من فرحتنا. |
| `marriage_contract` | دعوة عقد قران يوسف وسارة | تفاصيل عقد القران | تمّ عقد القران بحمد الله. شكراً لكونكم جزءاً من فرحتنا. |
| `graduation` | دعوة حفل تخرج ليان | تفاصيل حفل التخرج | تمّ حفل التخرج بحمد الله. شكراً لمشاركتكم فرحتنا. |
| `birthday` | دعوة عيد ميلاد ليان | تفاصيل الحفل | انتهى الحفل. شكراً لمشاركتكم فرحتنا. |
| `newborn` | دعوة عقيقة ليان | تفاصيل العقيقة | تمّت العقيقة بحمد الله. شكراً لمشاركتكم فرحتنا. |
| `other` | دعوة: followed by the name or title | تفاصيل المناسبة | انتهت المناسبة. شكراً لحضوركم. |

### Creating and the dashboard (P9a-3, P9a-6)

- «نوع المناسبة» is the first question on the create page, above the address, as radio cards like the theme's, with زفاف selected. `/start` from a demo is unchanged.
- The builder shows it above the names, changeable while the invitation is a draft. The names section, its labels, hints and the missing-field list follow it: for a graduation, «اسم الخريج أو الخريجة».
- The list, tabs and emails say «يوم المناسبة» where they said «يوم الزفاف» for anything but a wedding.

### Themes and share cards (P9a-5)

- In all 20 themes, one name stands alone in the heading, the closing and the photo's `alt`, with the joining ornament and «و» gone and the space rebalanced. `.couple-name` stays, so `fitNames` keeps working.
- Every `og.svg` draws one name with no «و» and no «&». Editing a template changes every card's version, so each live card is redrawn once when next asked for; a wedding's picture must come out the same.
- `resources/js/themes/README.md` tells theme authors about both layouts.

### The public site and the policies (P9a-7)

- Marketing says "weddings" until part 2 is released; no page promises an occasion that can't be made. Then the landing page, gallery, pricing, FAQ, structured data, site picture and tagline widen, with weddings still leading.
- A demo can be seen as a one-name invitation, with invented details like `wedding::sample()`.
- The terms and privacy policy speak of «العروسين» and «زفافك». Their text is the owner's, so the change is drafted and waits for the owner's approval.

## Database changes

One forward-only migration: `invitations.occasion`, string, not null, default `wedding`. No row is rewritten, and the details stay JSON.

## Routes

| Route | Change |
| --- | --- |
| `POST /dashboard/invitations` | Takes `occasion`; missing means `wedding`; one not offered is refused |
| `PATCH /dashboard/invitations/{invitation}/occasion` | New, `occasion::update`, through `InvitationPolicy::update`; refused once published |
| The details and draft routes | The same addresses; required names follow the invitation's occasion |

## Acceptance criteria

1. A customer can create each of the seven occasions, and is never asked for a groom or a bride outside the three couple ones.
2. No guest of a one-name invitation meets «زفاف», «عروس», "wedding", "couple", "bride", "groom" or the marriage verse that the host didn't write, in either language, on the page, in its title, link preview, share card, calendar entry, closed page or any message of its forms.
3. An existing wedding shows the same page, title, link preview and share card picture as before, and its stored details are unchanged.
4. In every theme, one name looks designed: no stray «و», "&", ornament or gap, at 320, 390, 768 and 1280 px, in both languages.
5. The occasion can change until first published and never after, and changing it loses nothing the customer wrote.
6. The server decides what is required from the invitation's own occasion.

## Test scenarios

- Creating with each offered occasion, with none (a wedding), and with one unknown or not offered (refused).
- Details JSON saved before this phase reads, and serializes back the same.
- Each occasion: applying without its names is refused, `missing()` lists them, and the other layout's names aren't asked for.
- A request naming another occasion in its details changes nothing about what is required.
- Changing the occasion: applied details return to the draft, starter text is replaced, written text is kept, changing back restores the names; refused once published, unpublished, archived or expired, and for another account's invitation.
- A copy keeps the occasion and may change it.
- The link preview, titles, closed page and retention email for each occasion; a wedding's guest texts, compared word for word with today's.
- For every theme: one name in `Theme.vue` and `og.svg`, no marriage verse outside its occasions, and a share card drawn for each layout.
- The marketing pages don't name an occasion that isn't offered.

## Pull requests

Part 1, the couple occasions:

1. **The occasion** (P9a-1): the migration, `Occasion`, starter text by occasion, copying, `offered()` with the wedding alone. Nothing changes for anyone.
2. **Guests' words by occasion** (P9a-2): the translations, the verse in one place, titles, link preview, calendar, closed page, email. Weddings unchanged.
3. **Choosing it** (P9a-3): the create page, the builder, changing it before publishing, the dashboard's words; opens خطوبة and عقد قران.

Part 2, the one-name occasions:

4. **One name** (P9a-4): `honoree`, what is required, `names` in `useInvitation`, the builder's names section. Not yet offered.
5. **Themes and share cards** (P9a-5): all 20, in both languages, with the README. May be split in two by theme.
6. **Opening them** (P9a-6): the starter text, wording and dashboard words of the four, and a browser check of every theme with every occasion; opens تخرج, عيد ميلاد, مولود / عقيقة and مناسبة أخرى.
7. **The public site and the policies** (P9a-7): the wider wording, a one-name demo, the policies' draft for the owner.

Each is reviewed, merged into `saas` on green CI and released with the owner's approval. Owies & Israa's page is checked after pull requests 2 and 5, which touch what it is drawn with.

## Progress

**Part 1, built on 2027-01-01 and merged into `saas` as #105** (P9a-1 to P9a-3), in one pull request instead of three, since the words and the choice are small and only make sense together. Where it differs from the design above:

- There is no `offered()`: the enum (`src/models/occasion.rs`) holds only what is open, so anything else is refused as unknown.
- The platform's names for each occasion and the verse are in `resources/js/occasions.ts`; guests' sentences in `translations.ts` (`wordsFor`); the starter text in `wedding::placeholder_for`. A new occasion needs all three, and `Occasion::invitation_ar`.
- The dashboard names each occasion's own day («يوم الخطوبة», «يوم عقد القران») instead of «يوم المناسبة».
- After publishing, the builder no longer shows the choice.
- The retention email names only the couple, so it didn't change.

Checked: the 20 themes' wedding demos in both languages read the same, with the same calendar entry and page height, before and after; an engagement in every theme in both languages shows no wedding word and no verse; creating, changing, and a failed change offline, in a browser at 390 px.

**One name, built on 2027-01-01 and merged into `saas` as #106** (P9a-4 to P9a-6), in one pull request instead of three: the names, the themes and the four occasions can only be seen working together, and nothing unfinished is merged. Where it differs from the design above:

- Applied details keep only the names of the invitation's own kind, so a guest's page never carries the others. The draft keeps both, so changing the occasion and back loses none; names typed for the other kind are lost only once details are applied without them.
- A name still at its starter text is replaced with the new occasion's when it changes, as the wording is.
- مناسبة أخرى starts with no title, since its name may already be one («لقاء العائلة»).
- One family alone no longer shows a stray «و», for weddings too. The calendar entry's description and the photo's `alt` now say «يوسف وسارة» where they had «يوسف و سارة». Nothing else a wedding's guests see changed.
- The Settings tab names the occasion and says when it can change.

Checked: 80 wedding share cards (20 themes, four sets of details) are byte for byte the same, and the 20 wedding demos in both languages read the same at the same height; details stored before read and are stored back the same; the four occasions in every theme in both languages (160 pages) show no wedding word, verse or stray «و»; one name in every theme at 320, 390, 768 and 1280 px doesn't scroll sideways; creating, changing and applying in a browser.

**Released on 2027-01-01** (#108), with #104. Owies & Israa's page read the same at the same height before and after, and its share card was redrawn.

**The public site, built and released on 2027-01-02** (P9a-7, #111, #113). As built:

- The landing page, gallery, pricing, FAQ, structured data, site picture, tagline and the message asking to join widen to every occasion, weddings first. The landing page lists the seven and leads to a graduation demo, and the FAQ has a question on them, its fourteenth.
- The site's Arabic speaks to its readers in the plural («دعوتكم») where it used the dual («دعوتكما»), which only fits a couple.
- Every theme's demo can be seen as a graduation, with one invented name, at `?occasion=graduation`, from a switch in its bar. Its canonical address stays the demo's, and «استخدم هذا التصميم» carries the occasion to the create page. The hero's phone and its form stay a wedding's, for a couple's names.
- The terms and privacy policy speak of hosts («أصحاب الدعوة») and name the occasions. They are still drafts. For the owner: an invitation can now name a child, which the policies don't address on their own.

**Next:** nothing is left to build. The owner still has the policies to approve and the Arabic wording to correct.

## What it changes in Phase 9b

Phase 9b's plan was approved for weddings. When this phase is done, read it with these in mind:

- The essentials step (P9b-1) starts with the occasion, and its names follow it.
- Sample details and refusing placeholder names (P9b-4) apply to each occasion's starter text.
- The address suggested from the names (P9b-13) works from one name as from two.
- One editing model (P9b-3): the occasion stays out of the draft, since it can't change after publishing.
- The keepsake (P9b-5) and the first screen (P9b-10) are built for both layouts.

## Decisions to confirm

Agreed by the owner on 2027-01-01: the seven occasions, the two parts, and the place before Phase 9b. The rest was proposed in the plan the owner then asked to build; part 1 follows it, and each is still the owner's to change.

| Decision | Proposed |
| --- | --- |
| Changing the occasion | Free until first published, then fixed |
| The marriage verse (Ar-Rum 30:21) | Shown for زفاف and عقد قران, left out of خطوبة and the one-name occasions; no other verse in its place |
| Who the hosts are in one-name occasions | «أصحاب الدعوة» |
| مولود / عقيقة | One occasion, titled «دعوة عقيقة»; a welcome that isn't an aqiqah uses مناسبة أخرى |
| Themes | Every theme for every occasion, none hidden |
| Packages | The same packages and prices for every occasion |
| Releasing | Part 1 may be released on its own; the public site widens only after part 2 |
| The wording table | The owner corrects it before pull request 2 |

## Risks

- **Changing live weddings.** Pull requests 2 and 5 edit what every wedding is drawn with. Word-for-word tests, comparing share cards before and after, and checking Owies & Israa's page guard it.
- **Old details no longer reading.** `Invitation::wedding()` falls back to the placeholder when the JSON doesn't read, so a mistake here would show «اسم العريس» to guests. The test with JSON saved before this phase comes first.
- **Twenty themes changed here, then again in Phase 9b.** The heading is touched here and P9b-10 moves it; doing one name first means P9b-10 is designed once for both.
- **A missed wedding word.** The test for criterion 2 searches what is rendered and the texts, not a list of known places.
- **Part 1 released without part 2.** It stands alone: the builder offers only what works, and the public site still says weddings.
