# Phase 3 plan: invitation builder

Status: approved on 2026-12-28, with the decisions as proposed; revised after its review (see [Review of #22](#review-of-22)). Covers backlog items P3-1 to P3-7 and requirements INV-3 to INV-9 and ACC-4.

The goal is that a customer builds a complete invitation in the app, without help: they create one from the empty dashboard, choose its theme and the theme's colours, write every detail in Arabic and English, add a photo and music, see it on a phone and a desktop as they type, and keep unfinished work as a draft that guests never see. They can also duplicate and delete invitations.

Publishing is Phase 4. In this phase an invitation is reachable at its subdomain as soon as it exists, as today; guests only ever see details that passed full validation, and a new invitation shows the placeholder until its owner applies their own. Sign-up stays closed in production for this whole phase, so only accounts the operator makes can create invitations (see [Risks](#risks)).

Structured forms are enough; a drag-and-drop editor is out of scope, as are packages (Phase 5), uploaded music and per-invitation storage limits (Phase 8).

## What exists today

| Today | Where |
| --- | --- |
| Invitations are created only on the server with `invitation:create`, which checks the slug (3 to 63 lowercase letters, digits and hyphens, not one of ten reserved names) and gives the placeholder's details and the Gold theme | `src/console/create_invitation.rs` |
| `/dashboard` lists the account's invitations, opens the only one directly, and welcomes an account with none | `src/http/handlers/dashboard/invitations.rs`, `resources/js/pages/Dashboard/Invitations.vue` |
| The details editor and the theme choice are one page, `/dashboard/invitations/{slug}/theme`, with a live preview in an iframe that receives unsaved details by `postMessage`; on a phone the editor and the preview take turns | `resources/js/pages/Dashboard/Theme.vue`, `src/http/handlers/dashboard/theme.rs`, `details.rs`, `preview.rs`, `resources/js/invitation/preview.ts` |
| `Wedding` is validated as one input and saved to `invitations.details` as JSON; saving needs every required field, so nothing incomplete can be kept | `src/support/wedding.rs`, `src/models/invitation.rs` |
| Twenty themes, found by folder, each with `theme.json` (name, description, author, swatches), `Theme.vue`, optional `theme.css` setting the colour tokens, and `og.svg` | `resources/js/themes/`, `src/support/themes.rs` |
| The share card is redrawn whenever the theme or details change | `src/support/share_card.rs` |
| Music is one original piece played by the browser's audio engine, the same for every invitation; no images other than guests' attachments | `resources/js/invitation/music.ts` |
| An invitation's files live under `invitations/{id}/` and `share-cards/{id}/`; account deletion removes its invitations' rows and both folders | `src/http/handlers/account/mod.rs` |
| `InvitationPolicy::update` lets only the owner act on an invitation; administrators have no bypass | `src/models/invitation.rs` |

So P3-2 and most of P3-3 already work for one invitation: this phase gives them a builder to live in, adds what is missing around them, and lets customers make invitations at all.

## Design

### Creating an invitation (P3-1, ACC-4)

- `GET /dashboard/invitations/create` and `POST /dashboard/invitations` (`dashboard::invitations::create`, `store`). The form asks only for the subdomain; the page shows the address it will have (`{slug}.{platform}`) and checks it as typed.
- The slug rules move from the console command to `src/support/hosts.rs` (`Hosts::is_available_subdomain`), shared by the command and the form, with one list of reserved names, which gains `create`: a fixed route segment wins over a parameter, so an invitation called `create` would lose its dashboard to the create page. A slug also may not be one that `INVITATION_DOMAINS` or `PLATFORM_HOME_INVITATION` names, or already taken, compared in lower case. A unique index on `invitations.slug` already exists; a race between two forms ends in a validation error, not a 500.
- The new invitation gets the placeholder's details and the default theme, as `invitation:create` does, and the customer lands in its builder (today's `/theme` page until PR 2 brings `/edit`).
- The empty dashboard's welcome gains the button that starts this; the list of invitations gets a "new invitation" link too. An account with one invitation never sees the list (`/dashboard` opens it directly), so its wishes page carries the new, duplicate and delete links as well. Administrators can't create invitations: `create` and `store` have no invitation for `InvitationPolicy` to check, so they sit outside the `{invitation}` group and refuse administrators with an explicit 403, as `account::destroy` does.
- Until packages exist, one account may own at most **5** invitations (`INVITATIONS_PER_ACCOUNT`, default 5). Past that, the create page says so and `store` refuses. Phase 5 replaces this with the package's limit.
- `invitation:create` keeps working for the operator and follows the limit unless given `--force`, so the operator can still set up an exception.

### Duplicating and deleting (P3-1)

- `POST /dashboard/invitations/{invitation}/copies` (`dashboard::invitation_copies::store`), a sub-resource as AGENTS.md asks. It asks for the copy's subdomain, and copies the theme, theme settings, applied details, draft, photo (the file is copied, not shared) and music. It is built after the columns it copies exist (PR 5). Wishes, guests' attachments and the share card are not copied; the copy's card is drawn on first request. The limit above counts copies.
- `DELETE /dashboard/invitations/{invitation}` (`dashboard::invitations::destroy`), with the slug typed out, as account deletion asks for the email. It deletes the invitation's wishes and the invitation in one transaction, then its attachments and its `invitations/{id}/` and `share-cards/{id}/` folders, in the order account deletion already uses, so a failure leaves an unused file, never a wish without one. That code moves into the model in two halves: `Invitation::delete_rows(ids)`, which runs inside the caller's transaction (every query in a `db::transaction` closure joins it, and its own `db::transaction` becomes a savepoint), and `Invitation::delete_files(ids, attachments)`, run after it commits. Account deletion keeps its single transaction (wishes, invitations, sessions and the account together) and calls both halves, so a failure can't leave an account with some invitations gone.
- An invitation served at a domain of its own (`INVITATION_DOMAINS`) or named by `PLATFORM_HOME_INVITATION` can't be deleted from the dashboard: the page says to ask the operator, and `destroy` returns 403. Today that is Owies & Israa's, whose guests are still visiting, and whose deletion would also leave the platform's home page redirecting to a 404.

### The builder (P3-2, P3-6)

- `GET /dashboard/invitations/{invitation}/edit` (`dashboard::invitations::edit`) is the builder, and the invitation's dashboard links to it as "تصميم الدعوة". It has three sections, each saved by its own form: **Details**, **Theme** (choice and settings) and **Photo and music**. `/theme` redirects to `/edit` so old links keep working.
- The preview stays the iframe the theme page has now, fed unsaved details by `postMessage`. Theme settings, the photo and the music are saved as they are chosen, and the frame reloads to show them, so every section previews as it is changed. Themes expect a whole `Wedding`, so the preview fills a draft's missing required fields from the placeholder before sending it (a blank name shows "اسم العريس", a missing day today's placeholder day).
- A switch above the preview shows it as a phone (390 px wide) or a desktop (1280 px wide, scaled down to fit). On a narrow screen the editor and the preview still take turns, and the switch picks how the preview is drawn.
- `Theme.vue` is split into `Dashboard/Builder.vue` and components under `resources/js/pages/Dashboard/builder/` (`DetailsForm.vue`, `ThemePicker.vue`, `ThemeSettings.vue`, `PhotoAndMusic.vue`, `PreviewFrame.vue`), because one 400-line page would become four times that.

### Drafts and validation (P3-7, INV-9)

- A new nullable column, `invitations.draft`, holds the details as the customer left them, as JSON, without required fields: an empty name, a missing day or an empty agenda can be kept. Lengths, URL and time formats, the time zone and the agenda's maximum are still checked, so a draft never holds what could never be applied. This needs draft twins of the types that carry `required`: `WeddingDraft`, `NameDraft` and `AgendaItemDraft`, with every field optional and the same per-field rules.
- The Details form saves its draft on its own (on a pause in typing, and when the page is left, with `fetch` and `keepalive` carrying the `X-XSRF-TOKEN` header, since an Inertia visit can't outlive the page), to `PUT /dashboard/invitations/{invitation}/draft` (`dashboard::drafts::update`), and says "saved as a draft".
- "Apply" (`PATCH /details`, as today) validates the whole `Wedding`, writes it to `details`, clears the draft and redraws the share card. Errors point at the fields, in Arabic. Only `details` reaches guests and the share card, so a live invitation never shows a half-edited version.
- The builder opens on the draft when there is one, says so, and offers to discard it (`DELETE /draft`).
- `wedding.rs` gains `WeddingDraft::missing()`, the list of required fields the draft still lacks, which the builder shows as a checklist. Phase 4 uses the same check to decide whether an invitation can be published (PUB-4).

### Themes and their settings (P3-3, P3-4, INV-4, INV-6)

- Choosing a theme stays as it is (`PATCH /theme`). INV-4's "themes their package allows" waits for packages: every theme is allowed until Phase 5.
- A theme may offer **palettes** and **font pairs** in `theme.json`:

  ```json
  "settings": {
      "palettes": [
          { "key": "classic", "name": { "en": "Classic", "ar": "كلاسيكي" }, "tokens": {} },
          { "key": "night", "name": { "en": "Night", "ar": "ليلي" }, "tokens": { "--color-paper": "#16130f", "--color-ink": "#f3ecd9" } }
      ],
      "fonts": [
          { "key": "amiri", "name": { "en": "Amiri", "ar": "أميري" }, "tokens": { "--font-display-ar": "Amiri", "--font-display-en": "Cormorant Garamond" } }
      ]
  }
  ```

  The first of each is the theme's default. A palette sets only the colour tokens the shared components already read (`--color-paper`, `--color-gold` and the rest), and a font pair only the font tokens the app already defines (`--font-display-en`, `--font-display-ar`, `--font-body-en`, `--font-body-ar`, in `resources/css/app.css`). A theme offers only fonts it loads itself in `Theme.vue` and that are in `resources/fonts/`, so its share card can draw them too.
- A customer picks from those lists only; there is no free colour picker, so every combination is one the theme's author checked for contrast in both languages. Saved in `invitations.theme_settings` per theme, as `{"gold": {"palette": "night", "font": "amiri"}}` (`PATCH /dashboard/invitations/{invitation}/theme-settings`, `dashboard::theme_settings::update`), validated against the active theme's lists.
- Guests' pages set the chosen tokens as inline CSS variables on the theme's root. Only the active theme's entry applies, so a theme change shows the new theme's defaults even when it has a palette of the same name, and switching back restores the old choice. A key the theme no longer offers falls back to its default, as an unknown theme falls back to the default theme today.
- `og.svg` receives `settings.tokens`, so a share card can follow the palette; themes that ignore it still draw. The resolved tokens join the card's version fingerprint, and `theme_settings::update` redraws the card, as choosing a theme does.
- Themes whose ornaments or `og.svg` hard-code colours (Gold has ten literals, Heritage six) get them turned into tokens before they can offer palettes; that is part of PR 3's work.
- This phase gives settings to at least six themes chosen for range (Gold, Emerald, Minimal, Heritage, Celestial, Bold), two or three palettes each and fonts where the layout allows. The others keep one look and show no settings section. The themes README documents how to add settings.

### Photo and music (P3-5, INV-7)

- **Photo:** one photo per invitation, optional: JPEG, PNG or WebP up to 10 MB (`mimes("jpg", "png", "webp")`, since the framework's `image` rule also lets GIF and BMP through). The server decodes it with size limits set before it allocates, turns it the right way up from its EXIF orientation, drops its metadata (location included), scales it to at most 2000 px on the long side and stores it as JPEG under `invitations/{id}/photo-{version}.jpg`. It is served at `/photo.jpg` on the invitation's host with a version in the link, like the share card, and from the dashboard for the builder's preview. Photo, theme settings and music take effect when saved; only the details have a draft. `POST` and `DELETE /dashboard/invitations/{invitation}/photo` (`dashboard::photos::store`, `destroy`). Resizing uses the `image` crate, the only new dependency, with only its JPEG, PNG and WebP features.
- Themes receive `photo` (its URL or `null`) in their props. A shared `<InvitationPhoto>` component draws it in the theme's frame shape (`--radius-photo`, round or arched), and every theme places it where it fits or leaves it out; the theme check below makes sure none breaks with or without it.
- **Music:** a choice of **none** or one of several original pieces generated in the browser like today's (today's piece plus three more in different moods), stored as `invitations.music`. Uploaded songs are left out: they raise copyright questions and need the storage limits of Phase 8.
- Guests still start the music themselves; nothing plays on its own.

### Every theme with any data (roadmap: "Every theme works with any invitation's data")

- A test renders every theme's page and share card with full details, with every optional field blank, with and without a photo, and with each palette and font it offers. The existing share-card test is extended; the page test checks the props reach the page and the server doesn't fail.
- A browser check of each theme with the longest names and with blank wording is recorded in the phase notes, as the Phase 1 review did for the forced sign-out.

## Database changes

One migration, `add_builder_columns_to_invitations_table`:

- `invitations.draft`: text, nullable.
- `invitations.theme_settings`: text, nullable.
- `invitations.photo`: string, nullable, the stored path.
- `invitations.music`: string, nullable; empty means today's piece, `none` means no music, so every existing invitation keeps playing what it plays now.

Nothing changes for existing rows; Owies & Israa's invitation looks and sounds the same after the migration.

## Routes

All on the platform's host, behind `Authenticate` and `RequireVerifiedEmail`, and every route under `{invitation}` behind `InvitationPolicy::update`, as the dashboard is today; `create` and `store` refuse administrators themselves:

| Method and path | Handler |
| --- | --- |
| `GET /dashboard/invitations/create`, `POST /dashboard/invitations` | `dashboard::invitations::create`, `store` |
| `GET /dashboard/invitations/{invitation}/edit` | `dashboard::invitations::edit` |
| `DELETE /dashboard/invitations/{invitation}` | `dashboard::invitations::destroy` |
| `POST /dashboard/invitations/{invitation}/copies` | `dashboard::invitation_copies::store` |
| `PUT`, `DELETE /dashboard/invitations/{invitation}/draft` | `dashboard::drafts::update`, `destroy` |
| `PATCH /dashboard/invitations/{invitation}/theme-settings` | `dashboard::theme_settings::update` |
| `POST`, `DELETE /dashboard/invitations/{invitation}/photo`; `GET …/photo` for the builder | `dashboard::photos::store`, `destroy`, `show` |
| `PATCH /dashboard/invitations/{invitation}/music` | `dashboard::music::update` |
| `GET /photo.jpg` on invitation hosts | `photo::show` |

`/dashboard/invitations/{invitation}/theme` redirects to `/edit`. `PATCH /theme` and `PATCH /details` stay.

## Affected files

| File | Change |
| --- | --- |
| `database/migrations/…_add_builder_columns_to_invitations_table.rs` | New |
| `src/models/invitation.rs` | New columns, `delete_rows`, `delete_files`, `draft()`, settings and photo helpers; factory states |
| `src/support/wedding.rs` | `WeddingDraft`, `NameDraft`, `AgendaItemDraft`, `WeddingDraft::missing()` |
| `src/support/hosts.rs` | Slug rules and reserved names, moved from the console command |
| `src/support/themes.rs` | Reads `settings` from `theme.json`, resolves a choice to tokens |
| `src/support/share_card.rs` | Passes the settings' tokens to `og.svg` and into the card's fingerprint |
| `src/support/photos.rs` | New: checks, strips, scales and stores a photo |
| `Cargo.toml` | `image`, with JPEG, PNG and WebP only |
| `.env.example`, `deploy/production.env.example` | `INVITATIONS_PER_ACCOUNT` |
| `src/config/services.rs` | `INVITATIONS_PER_ACCOUNT` |
| `src/routes/web.rs` | The routes above |
| `src/http/handlers/dashboard/invitations.rs` | `create`, `store`, `edit`, `destroy` |
| `src/http/handlers/dashboard/invitation_copies.rs`, `drafts.rs`, `theme_settings.rs`, `photos.rs`, `music.rs` | New |
| `src/http/handlers/dashboard/theme.rs` | `edit` redirects to the builder |
| `src/http/handlers/dashboard/details.rs`, `preview.rs`, `mod.rs` | Applying clears the draft; the preview takes settings, photo and music; new modules |
| `src/http/handlers/invitation.rs`, `photo.rs` | Settings, photo and music in the guests' page; the photo route |
| `src/http/handlers/account/mod.rs` | Deletion calls `Invitation::delete_rows` and `delete_files` in its own transaction |
| `src/console/create_invitation.rs` | Shared slug rules, the limit and `--force` |
| `resources/js/pages/Dashboard/Builder.vue`, `builder/*.vue`, `CreateInvitation.vue` | New; `Theme.vue` removed |
| `resources/js/pages/Dashboard/Invitations.vue`, `Wishes.vue` | Create, duplicate, delete, builder links |
| `resources/js/components/InvitationPhoto.vue` | New |
| `resources/js/invitation/useInvitation.ts`, `music.ts` | The music choice |
| `resources/js/themes/*/Theme.vue`, `theme.json`, `theme.css` | The photo in every theme; settings in six |
| `resources/js/types.ts` | `ThemeProps` gains `photo` and `music`; settings types |
| `tests/builder.rs`, `tests/invitations.rs`, `tests/photos.rs` | New |
| `tests/tenancy.rs`, `tests/themes.rs`, `tests/share_card.rs`, `tests/account.rs`, `tests/legacy_migration.rs` | Isolation of the new routes; every theme with any data; cards follow settings; deletion through the shared code; the migration |
| README, `AGENTS.md`, `resources/js/themes/README.md`, backlog, this plan | Updated |

## Acceptance criteria

- A new customer goes from the empty dashboard to a new invitation's builder, fills in every detail, chooses a theme, a palette, a photo and music, sees them in the phone and desktop previews as they type, applies the details and opens the invitation at its subdomain, all without help.
- A slug that is reserved (`create` included), taken, named by `INVITATION_DOMAINS` or `PLATFORM_HOME_INVITATION`, malformed or over the limit is refused with a message in Arabic, and two forms racing for one slug don't produce a 500.
- An account with five invitations can't create or duplicate a sixth; `invitation:create --force` can.
- A duplicate has the original's theme, settings, details, draft, photo and music, and none of its wishes or attachments; deleting either leaves the other intact.
- Deleting an invitation needs its slug typed out, removes its wishes, attachments, photo and share cards, and leaves the account's other invitations and every other account untouched. An invitation at a domain of its own can't be deleted from the dashboard.
- A draft with missing required fields saves and comes back on the next visit; guests and the share card still see the applied details; applying an incomplete draft lists what is missing and changes nothing.
- A palette or font the theme doesn't offer is refused; after a theme change, guests see the new theme's defaults until the customer picks again, and switching back restores the old choice; the share card follows a new palette.
- A photo that isn't an image, is over 10 MB or is another format (GIF included) is refused; a stored photo is upright, has no metadata and is at most 2000 px on its long side; the photo of one invitation can't be fetched from another invitation's host.
- Every theme renders, page and share card, with full and blank details, with and without a photo, in each of its palettes and fonts.
- Owies & Israa's invitation looks, sounds and works the same after the migration.
- Another account gets 403 on every new route, as on today's dashboard routes.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check` and `npm run build` pass.

## Test scenarios

Feature tests, with `storage::fake` for files:

- **Creating** (`tests/invitations.rs`): success lands in the builder with the placeholder; each refused slug, `create` and the platform home's included; the limit, and `--force` on the console; an administrator gets 403; the welcome links to the create page.
- **Duplicating**: what is copied and what isn't, the photo file copied rather than shared, the limit, the copy's slug rules.
- **Deleting**: the typed slug; rows and files gone; another invitation of the same account and another account's invitation untouched; an own-domain or platform-home invitation refused; account deletion still removes everything in one transaction.
- **Drafts** (`tests/builder.rs`): an incomplete draft saves and is shown back; field rules still apply to a draft; applying a complete draft writes `details`, clears the draft and redraws the card; applying an incomplete one fails with the missing fields and leaves `details` alone; guests see `details` throughout; discarding.
- **Theme settings**: a valid choice saves and reaches the guests' page as tokens; an unknown key is refused; a theme change shows defaults even with a palette of the same name, and switching back restores it; the share card's version changes with the palette.
- **Photo** (`tests/photos.rs`): accepted formats, GIF refused, metadata removed, a rotated photo stored upright, size capped, non-images and files between 10 and 16 MB refused (above 16 MB the framework answers 413 before validation), replacing deletes the old file, removing, served only on its own invitation's host.
- **Music**: none, each piece, and the default for existing invitations.
- **Every theme** (`tests/themes.rs`): the matrix above, page and share card.
- **Isolation** (`tests/tenancy.rs`): every new route refuses another account, and none exists on invitation hosts.
- **Migration** (`tests/legacy_migration.rs`): the columns arrive empty and the moved-in invitation reads the same details.

## Pull requests

All target `saas`, in this order, each passing the full checks on its own:

1. **Create and delete invitations** (P3-1 part, ACC-4). Shared slug rules, the limit, the create page and the links to it, deletion and the split `delete_rows` and `delete_files`. A new invitation opens on today's `/theme` page.
2. **The builder, drafts and previews** (P3-2, P3-6, P3-7). The migration, `Builder.vue` and its sections, the draft types, autosave, apply, the phone and desktop previews, the redirect from `/theme`.
3. **Theme settings** (P3-3, P3-4). Settings in `theme.json`, the route, tokens on guests' pages and share cards, hard-coded colours turned into tokens, six themes.
4. **Photo and music, and every theme with any data** (P3-5). `image`, the photo routes, `<InvitationPhoto>` in every theme, three new pieces of music, and the theme matrix test, in the same pull request as the change to all twenty themes it guards.
5. **Duplicate invitations** (P3-1 rest), once everything it copies exists.
6. **Browser check and docs**. The browser check of every theme, with the longest names, blank wording and blank required fields in the preview; README, `AGENTS.md`, the themes README, backlog.

## Decisions to confirm

| Decision | Proposed |
| --- | --- |
| Invitations reachable before Phase 4's states | Yes, as today; sign-up stays closed in production until Phase 4 has private drafts and publishing. |
| Invitations per account before packages | 5, set by `INVITATIONS_PER_ACCOUNT`; the operator can exceed it on the server. |
| Slug after creation | Fixed in this phase; editing it, with a redirect from the old one, is Phase 4. |
| Deleting an invitation at a domain of its own | Refused in the dashboard; done by the operator. |
| Drafts | One draft per invitation beside the applied details, saved automatically; no version history. |
| Theme settings | The theme author's palettes and font pairs only; no free colour picker. Six themes get settings in this phase. |
| Photo | One per invitation, up to 10 MB, stored as a scaled JPEG without metadata. A gallery waits for packages. |
| Music | None or one of four original browser-generated pieces; uploaded songs wait for Phase 8. |
| What a duplicate copies | Theme, settings, details, draft, photo and music; never wishes or guests' files. |

## Risks

- A new invitation is public at its subdomain from the moment it is made, before Phase 4 adds private drafts. It shows only the placeholder until its owner applies details, and sign-up is closed, but an invitation applied by mistake is visible. Phase 4 must land before sign-up opens; the backlog says so on P4-2.
- Deletion is irreversible and removes guests' messages. It asks for the slug, refuses the own-domain invitation, and the README says backups keep deleted data for their retention period. Deleting the whole account still removes every invitation it owns, the own-domain one included: that is deliberate, since an account's owner may leave the platform, and it already asks for the password and the typed email.
- Uploaded photos are untrusted files. They are decoded and re-encoded rather than stored as sent, served with their own content type and `nosniff`, and only from their own invitation's host. Decoding a very large image can use a lot of memory; the decoder is given width and height limits, a photo's pixel count is checked and its memory reserved against a budget (`image::Limits`) before it is decoded, and photos are decoded one at a time.
- Twenty themes change in PR 4. The theme matrix test and the browser check guard them, and a theme that can't place the photo well may leave it out.
- The builder page grows large. Splitting it into components from PR 2 keeps each one small, and the existing preview protocol is reused rather than replaced.

## Review of #22

An independent review of this plan, before any code, found no blockers. Its corrections are in the text above:

| Finding | Change |
| --- | --- |
| Duplicating came before the columns and files it copies | Duplication moved to PR 5; PR 1 opens new invitations on today's `/theme` page |
| The font tokens named didn't exist | The app's four `--font-*-en`/`-ar` tokens; fonts must be loaded by the theme and in `resources/fonts/` |
| A stored palette could apply to a new theme with the same key | Settings stored per theme |
| The share card wouldn't follow a palette | Tokens join the card's fingerprint, and saving settings redraws it; hard-coded colours become tokens first |
| A per-invitation delete would split account deletion's transaction | Row and file halves, with the rows in the caller's transaction |
| `create` as a slug would shadow the create page; the platform home's slug was claimable and deletable; `create` and `store` have no invitation to authorize | `create` reserved; `PLATFORM_HOME_INVITATION` treated like an own domain; an explicit administrator check |
| Smaller points | The preview fills a draft's missing fields; the theme test lands with the theme changes; photo orientation, formats and features; music in duplicates; links on the wishes page; draft types and leaving the page; the console limit's wording; account deletion and the own domain; missing files in the table |

## Browser check

Run in Chromium, at 320, 360, 390 and 1280 px, against the app with its built assets (`npm run build`), on the builder's preview of one invitation with a photo and music, for every theme in Arabic and English, with motion allowed and reduced. Five sets of details:

- **Long**: five-part names in both languages (such as "Abdelrahman Mohamed Osman Ahmed Altayeb"), long family names, the longest wording and four agenda items.
- **Unbroken**: each name one word of 26 to 30 letters.
- **Blank wording**: every optional field empty and short names.
- **The placeholder** a new invitation starts with.
- **Ordinary**: "Owies" and "Israa", and a two-part name with one long word.

The check measured the page's width and any text outside the screen, found every word on the page laid out across two lines, compared each name's size with the theme's, looked for the names in the page, and failed on any error response or script error; the phone pages were also looked at in full. The review of #28 found the first fix splitting countdowns and shrinking ordinary names, which the second check covers.

Found and fixed in #28:

- Long names pushed the page wider than the phone in eleven themes, up to 478 px on 390, and an unbroken name up to 1019 px; Heritage, Ink, Minimal and Pearl also on a desktop. Every theme's root now breaks a word that would run off the screen (`overflow-wrap: break-word`, which leaves a countdown's digits and a button's label whole). Each name, in the header and the closing line, is a `.couple-name` box of its own, and `fitNames.ts` shrinks it while one of its words runs onto a second line, measured on the page as laid out. Five-part names fit whole words in every theme at 320, 360, 390 and 1280 px, and names of ordinary length keep the theme's size. A name stops at half the theme's size, so a single word of 26 letters or more is broken.
- Olive scrolled sideways while its sprigs swayed (460 px); its root clips them.
- On a 320 px phone Burgundy's date and countdown rows were wider than the screen and Minimal split its countdown's digits; both narrow on small phones now.
- Clearing the names and the day in the builder previews the placeholders ("اسم العريس") in every theme with no errors.

Found while checking: tests that store no files of their own still drew share cards and deleted invitations' folders in `storage/app/private/`, removing a developer's own photos. Tests now use `storage/app/testing/` (`FILESYSTEM_LOCAL_ROOT`).

Left as they are: Olive's wreath is drawn at one size, so very long names run over its leaves, readably; calligraphic Arabic fonts (Emerald, Ink, Kraft, Olive, Peacock) stack letters, as the script does.

### Deferred

- Caching headers for the photo and the share card (TD-4).
- A photo file left by two uploads at once (TD-5, with TD-2).
- Colour profiles and PNG orientation (TD-6).
- Limiting themes to a package (Phase 5), a gallery (packages), uploaded songs (Phase 8), editing the slug and private drafts (Phase 4).

