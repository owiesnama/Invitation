# Phase 9 plan: platform identity, dashboard and marketing site

Status: approved on 2026-12-31, with the decisions as revised after its review (see [Review of #56](#review-of-56)); revised on 2027-01-01 to fold in the [UX and identity audit](../audits/2027-01-ux-audit.md), and revised again after its reviews (#70) with your decisions of the same day; the revision approved on 2027-01-01 (see [Revision of 2027-01-01](#revision-of-2027-01-01)). Phase 6 follows this phase, then Phase 9b. Covers backlog items P9-1 to P9-11, requirements MKT-1 to MKT-6, UX-1, UX-2 and PAY-12, and audit findings M-01, M-04, M-05, M-12, the account half of M-15 and the closed-beta half of M-02. The owner approved planning Phase 9 ahead of Phase 6; it is built after Phases 7 and 8.

The goal is that the platform looks like itself, that a couple find their way around their invitation, and that a visitor can find the product, understand it and buy it without help:
- **Look like Marhab:** a platform identity of its own (tokens, type, components and a shell), apart from the 20 invitation themes, which stay exactly as they are.
- **Find their way:** each invitation's dashboard arranged in tabs that open on what its state calls for, a real list of invitations, and an account page in sections.
- **Show:** a landing page, a gallery of the 20 themes, and a live demo of each one with made-up details.
- **Sell:** a pricing page comparing the three packages, a clear way to ask for one, help with a FAQ and contact details, and the terms, privacy and refund policies.
- **Be found and measured:** search tags, a sitemap and conversion counts kept by the app itself, with no third-party script.

The site, the dashboard and the identity are a few public pages at the platform's host, `marhab.app`, in Arabic and English, and the dashboard behind them, in Arabic.

There is no checkout yet: that is Phase 6, and its provider isn't chosen. So "buy" here means: sign up, design the invitation for free, then ask for a package, which the operator activates with `package:grant` after a payment made another way, as Phase 5 left it. The pages are written so that only the last step changes when checkout arrives.

The guided builder, one editing model, guests' consent, the keepsake after the event and the rest of the audit's guest journey are [Phase 9b](phase-9b.md). The audit's M-03 copy (the create page said the address can't be changed) and the «في 0 من الردود» wording of M-14 were fixed in #69.

## What exists today

| Today | Where |
| --- | --- |
| `/` at the platform's host shows `Home.vue`: the name Marhab, one Arabic sentence, and a sign-in or dashboard link. With `PLATFORM_HOME_INVITATION` set, `/` redirects to that invitation; production doesn't set it | `src/routes/web.rs`, `src/http/handlers/home.rs`, `resources/js/pages/Home.vue` |
| Signing out (`sessions::destroy`) and deleting the account (`account::destroy`) redirect with `redirect!(home::show)` | `src/http/handlers/sessions.rs`, `src/http/handlers/account/mod.rs` |
| Every page but an invitation's is served `noindex, nofollow`, and the root view always says `lang="ar" dir="rtl"`. `createInertiaApp` doesn't set `serverHead`, so the server's head isn't updated on client-side visits; `AdminLayout` sets the title with Inertia's `<Head>` | `resources/views/app.html`, `resources/js/app.ts`, `resources/js/layouts/AdminLayout.vue` |
| Platform pages and the dashboard are in Arabic only. An invitation switches language in the browser and remembers it in `localStorage` (`wedding-lang`) | `resources/js/invitation/useInvitation.ts` |
| 20 themes, found from their folders (`themes::library()`), each with a bilingual name, description, swatches and an `og.svg` share card | `resources/js/themes/`, `src/support/themes.rs`, `src/support/share_card.rs` |
| The owner's preview renders an invitation in any theme with the wish form shown but sending nothing (`previewing`), with an owner's bar | `src/http/handlers/dashboard/preview.rs`, `invitation::render`, `resources/js/pages/Invitation.vue` |
| `wedding::placeholder()` gives new invitations placeholder details ("Groom's name") | `src/support/wedding.rs` |
| Three packages in the `packages` table, priced in SAR halalas; `Package::on_sale()` lists them; the dashboard shows what each includes (`includes`) | `src/models/package.rs`, `resources/js/pages/Dashboard/packages.ts` |
| `money::sar` writes "99 SAR" for the console; `money::price` writes the Arabic price with an approximation, for the dashboard's package panel and `currency:rate` | `src/support/money.rs`, `dashboard/wishes.rs`, `src/console/currency_rate.rs` |
| Sign-up is closed in production (`REGISTRATION_OPEN=false`); the sign-up page is Arabic; signing in and verifying the email return to the page asked for (`Redirect::intended`), kept in that browser's session. Administrators can't create invitations (`refuse_administrators`) | `src/config/services.rs`, `sessions.rs`, `email_verification_link.rs`, `dashboard/invitations.rs` |
| Every web route starts a session; production's cookie is still called `owies_israa_session`. The root view loads Google Fonts | `deploy/production.env.example`, `resources/views/app.html` |
| No invitation records when it was first published | `src/models/invitation.rs` |
| `RESERVED` keeps 11 subdomains, `help` among them | `src/support/hosts.rs` |
| One set of tokens in `app.css` serves the platform and the invitations: `paper` #FAF7F1, `card` #FFFDF9, `gold` #A9853A, `ink`, `muted` #7D7266 and the rest, with Tajawal, Amiri, Aref Ruqaa, Marcellus and Jost. Nineteen themes override twelve of the colour tokens on their root class; the Gold theme overrides none and draws with the defaults ("the palette and typefaces are the defaults in app.css"), as do the shared guest components, the owner's bar and `Closed.vue` | `resources/css/app.css`, `resources/js/themes/gold/theme.css` |
| The audit's contrast numbers are right: gold on `card` 3.39:1 and on `paper` 3.22:1, `muted` on `paper` 4.39:1, below 4.5:1 for text. Every platform page uses gold for headings, links and primary buttons, and Aref Ruqaa (`font-display-ar`) for page titles, 23 pages and parts in all | `resources/js/pages/` |
| Every platform page, the dashboard and the auth pages included, wraps itself in `AdminLayout`, which only sets the title, `lang` and `dir`; each page draws its own header | `resources/js/layouts/AdminLayout.vue` |
| An invitation's dashboard page is `dashboard::wishes::index` at `/dashboard/invitations/{invitation}`, titled «رسائل الضيوف», holding the state and publishing, package, storage and share panels, the wish and RSVP strip, the wishes, the address, the copy form and deletion. The builder is `/edit`, the RSVPs `/rsvps` | `src/routes/web.rs`, `resources/js/pages/Dashboard/Wishes.vue` |
| `/dashboard` redirects a customer with one invitation straight into it; with none or several it lists names, state badge and address, with «إدارة الدعوة» and a «دعوة جديدة» button styled like «حسابي» and «خروج». Each invitation's share card is already drawn on demand in any theme at `/share-card` | `dashboard/invitations.rs`, `Dashboard/Invitations.vue`, `dashboard/share_card.rs` |
| The account page stacks six forms: name, currency, email, password, other devices and deletion | `resources/js/pages/Account.vue` |
| The package panel says the platform activates a package after payment, with no way to ask for one | `Dashboard/lifecycle/PackagePanel.vue` |
| Controls under 44 px that Phase 7 left for P11-7: the `/dashboard` header and «إدارة الدعوة» buttons and the builder's buttons, besides the themes' own | `docs/backlog.md` |

There is no sitemap, `robots.txt`, canonical link, analytics or contact address anywhere in the app.

## Not in this phase

- **The builder's structure, editing model, guests' consent and the after-event view** are Phase 9b. This phase restyles the builder with the new tokens and puts it in the Design tab, and changes nothing about how it works.
- **The invitations' themes** change in nothing: no token they read changes value, and their own controls under 44 px stay with P11-7.
- **Checkout** stays Phase 6; this phase only lets a couple ask for a package, so M-02's P0 stays open until then.
- **A table, toasts, a wizard and a mobile bottom navigation** from the audit's component list (M-12).
- **The dashboard and sign-in in English**, as already decided; the audit's host-language preference (M-13) is left for when English customers are targeted.
- **A dark mode** and an illustration set: the tokens leave room for them, nothing more.

## Design

### Platform identity (P9-7, UX-1, NFR-4, M-12)

The audit's Direction A, "modern Arabic hospitality": a calm workspace, with the couple's invitation as the only ceremonial thing on screen. The name Marhab and its Arabic wordmark stay.

- **Platform tokens are new names, so no theme moves.** `app.css` gains a `ui` set in `@theme`. The existing tokens keep their names and values: every `--color-*` that themes override, the six `--font-*` and the three `--radius-*`, since the Gold theme, the shared guest components and the owner's bar draw with them. Themes override only the old names on their root class, so they can't reach the new ones.
- **The values, each pair measured** (WCAG 2.2: 4.5:1 for text, 3:1 for a control's boundary and the focus ring). `ui-muted` is darker than the audit's #746C63, which falls to 4.40:1 on `ui-primary-wash`:

  | Token | Value | Use |
  | --- | --- | --- |
  | `ui-surface`, `ui-raised` | #FAF7F1, #FFFFFF | the page; cards and fields |
  | `ui-text` | #263D37 | text |
  | `ui-muted` | #6B635A | secondary text |
  | `ui-primary`, `ui-on-primary` | #20564A, #FFFDF9 | primary buttons, links, the focus ring |
  | `ui-primary-wash` | #E6EFE9 | a selected tab or row, always with a non-colour sign too (a 3 px `ui-primary` underline or edge and `aria-current`), since the wash itself is 1.10:1 against `ui-surface`; the information notice |
  | `ui-accent` | #A64A36 | celebratory accents, never the main call to action |
  | `ui-danger`, `ui-success`, `ui-warning` | #B3261E, #2F6B3A, #8A5A00 | states and their text |
  | `ui-danger-wash`, `ui-success-wash`, `ui-warning-wash` | #F8E4E1, #E5F0E7, #FBF0DB | notices and badges |
  | `ui-control` | #8A8279 | a field's or secondary button's border; disabled text |
  | `ui-divider` | #E4DED3 | decorative lines only, never a control's only boundary |
  | `--font-ui`, `--font-ui-wordmark` | Tajawal; Aref Ruqaa | the interface; the wordmark alone |

  The pairs `tests/identity.rs` checks:

  | Pair | Ratio | Needs |
  | --- | --- | --- |
  | `ui-text` on `ui-surface`, `ui-raised`, `ui-primary-wash` | 10.88, 11.63, 9.91 | 4.5 |
  | `ui-muted` on `ui-surface`, `ui-raised`, `ui-primary-wash` | 5.52, 5.90, 5.03 | 4.5 |
  | `ui-primary` as text on `ui-surface`, `ui-raised`, `ui-primary-wash` | 7.88, 8.43, 7.18 | 4.5 |
  | `ui-on-primary` on `ui-primary` (primary button), on `ui-danger` (danger button) | 8.30, 6.43 | 4.5 |
  | `ui-accent` on `ui-surface`, `ui-raised`, `ui-primary-wash` | 5.37, 5.75, 4.90 | 4.5 |
  | `ui-danger`, `ui-success`, `ui-warning` on `ui-surface` | 6.11, 5.98, 5.54 | 4.5 |
  | `ui-success` on `ui-raised` (PR 2) | 6.39 | 4.5 |
  | `ui-danger`, `ui-success` on `ui-primary-wash`, a hovered option or secondary button (PR 2) | 5.57, 5.45 | 4.5 |
  | Notices and badges: `ui-text` and the state's colour on its wash (danger, success, warning) | 9.52 and 5.35, 9.94 and 5.46, 10.30 and 5.25 | 4.5 |
  | `ui-control` on `ui-surface`, `ui-raised` (borders; disabled text) | 3.54, 3.78 | 3 (disabled text is exempt from 4.5, kept at 3) |
  | The focus ring, `ui-primary` 2 px with a 2 px gap, on `ui-surface` and `ui-raised` | 7.88, 8.43 | 3 |

  Badges: published in success, unpublished in warning, expired in danger, draft and archived in `ui-text` on `ui-raised` with a `ui-control` border. Any pair a component uses that isn't in the table is added to it with the component. Gold stays available as an ornament (a short rule, an underline), never as text or a control's colour.
- **Type:** Tajawal (`--font-ui`), already loaded, for every platform text and heading, its weight and size making the hierarchy; its Latin glyphs serve English. Aref Ruqaa only in the wordmark («مرحب»), through `--font-ui-wordmark`, never in a page title. No new font is loaded. Long Arabic names, Arabic and Latin digits and mixed strings are checked at 320 px.
- **Components** in `resources/js/platform/`, beside `resources/js/invitation/`: `Wordmark`, `Button` (primary, secondary, tertiary and danger, at least 44 px high, a visible focus ring), `Field` (label, hint and error tied with `aria-describedby`), `Notice` (information, success, warning, error, as `status` or `alert`), `Badge` (the invitation states, replacing `StateBadge`'s colours), `Card` and `EmptyState`. `Tabs` comes with the tabs (PR 3). Motion is limited to short transitions, none under `prefers-reduced-motion`.
- **Shared components the platform uses:** `BilingualInput.vue`, used only by the builder, moves from `resources/js/components/` to `resources/js/platform/` and takes the `ui` tokens. `WishMedia.vue` draws both the guests' wall and the couple's wishes, so it keeps the theme tokens, and the dashboard's wish list sets those tokens to `ui` values on its own element (`--color-gold: var(--color-ui-primary)` and the rest), which `WishMedia` inherits there and nowhere else.
- **Checked, not trusted:** `tests/identity.rs` reads `app.css` and fails if a pair above falls below its ratio, or if a theme-facing token (`--color-*`, `--font-*`, `--radius-*`) changes value. It also reads every `.vue` file in `resources/js/pages/`, `resources/js/layouts/` and `resources/js/platform/` and fails on a theme token's class (`text-gold`, `bg-paper`, `font-display-ar` and the rest), except `Invitation.vue` and `Marketing/Demo.vue`; `Closed.vue` is checked like any platform page. So the two looks can't drift back together.
- **No invitation-rendering regression,** a merge condition of every pull request that touches `Invitation.vue`, `app.css` or `resources/js/components/` (PRs 1 and 2 at least): the 20 themes are screenshotted at 390 and 1280 px, in both languages, with RSVPs on and with wishes, before and after; any difference blocks the merge. The final browser check repeats it. The owner's bar inside a preview moves to the `ui` tokens, which themes don't override, in PR 2, whose check covers it.
- **`Closed.vue`**, what guests see once an invitation has ended, is written by the platform, not a theme. Its gold on `paper` is 3.22:1: enough for the 30 px Arabic names as large text, not for the 20 px English names; its `text-muted` sentences are 4.39:1, also below 4.5. It moves to the `ui` tokens in PR 1, and the identity check covers it (decided 2027-01-01).
- **Not in this phase,** of the audit's component list: a table, toasts, a wizard and a mobile bottom navigation. Phase 9b's steps may bring the wizard; the rest wait for a page that needs them, so M-12 stays open for them.
- **As built (PR 1)**, where the plan left a choice open or the code differs:
  - **The faces are served with the app.** The plan said no new font is loaded; PR 1 instead serves Tajawal (Arabic and Latin, 400, 500, 700) and the wordmark's Aref Ruqaa from `resources/css/fonts/`, Fontsource's files under the SIL Open Font License, under names of their own (`Tajawal UI`, `Aref Ruqaa UI`), so an invitation, which loads its theme's Tajawal and Aref Ruqaa from Google, never draws with the platform's copies, and a face no element uses is never downloaded. The wordmark's file is subset to the four letters of «مرحب» and the spaces, which set its line height (4 KB instead of 38; drawn pixel for pixel as the full file). The root view still loads Google Fonts on every page, as before: it is rendered once per full load, so a dashboard reached by an Inertia visit from sign-in or the account would otherwise lose the themes' fonts until a reload (found in review). PR 2 narrows it once the dashboard's own pages no longer draw with them; the builder's preview, a full page in its frame, loads them itself.
  - **`PlatformLayout`** has the wordmark, linking to `/`, and a `nav` slot for the page's own links: the account's (dashboard or verify, and sign out) and the administrator's sign-out are there. The full header, with the customer's name, «دعواتي», «حسابي» and «خروج», comes with PR 2, when the dashboard's pages give up the headers they draw. `plain` leaves the header out for `Home.vue`, whose title is the wordmark; `bare` gives the dashboard's pages only the title, `lang` and `dir`, in the page's default colours and type, as `AdminLayout` drew them, so the dashboard looks as it did until PR 2.
  - **The identity check skips `pages/Dashboard/`** (`NOT_YET_MOVED` in `tests/identity.rs`) until PR 2 moves it, which removes the exemption. It also checks that only `Wordmark.vue` uses `font-ui-wordmark`, and that the check itself finds a theme token written with variants, an opacity, important or as a CSS variable.
  - **Pairs added to the table:** `ui-danger` on `ui-raised` (6.54:1), for a field's error and the danger zone's heading inside a card, and as an errored field's border; and a hovered primary or danger button, its colour at 90% over the page or a card, under `ui-on-primary` (6.36 to 6.44:1, and 5.45 to 5.49:1 for danger).
  - **`Badge`** is built with the states' colours; `StateBadge`, in `lifecycle/`, moves to it with the dashboard in PR 2.
  - **Pages:** the account's title moved from its header into the page, its currency sentence became the field's hint, tied with `aria-describedby`, and each form is a `Card`; links in a sentence («أنشئ حساباً», «نسيت كلمة المرور؟») are 44 px high too. `Closed.vue`'s names are in Tajawal bold in `ui-primary`, since Aref Ruqaa is the wordmark's alone. The sign-in checkbox stays 20 px, inside a 44 px label that toggles it.
  - **The theme comparison** ran on a scratch database with the 20 themes published, RSVPs on and three approved wishes each, in Arabic and English at 390 and 1280 px, full page, with `Math.random` seeded, the clock paused and animations off: 80 screenshots, and `Closed.vue` at both widths. Chromium's anti-aliasing varies from run to run on a few themes even with nothing changed: the bold, kraft, desert and andalusian pages came out in two or three variants, differing by tens to a few thousand edge pixels with no visible change, and the unchanged tree itself produced each variant. Every screenshot after the change was identical, pixel for pixel, to one taken before it, the varying ones once re-taken; the review's independent re-run matched 80 of 80. `Closed.vue` changed, as decided. Not covered: the owner's bar (PR 2's check) and the wish and RSVP forms once sent or answered, which no file in PR 1 touches. The dashboard was compared reached by clicks from sign-in, as a couple reach it: its list, wishes and create pages are identical, the RSVPs page differs by 18 edge pixels by one level of a channel, and the builder only in `BilingualInput`.
  - **Also in PR 1:** the Inertia progress bar is `ui-primary`; the identity check also rejects Tailwind's default palette, white, black and written-out colours in a platform page (only `ui-*`, `transparent`, `current` and `inherit` colour it), reads the `.ts` files of `layouts/` and `platform/`, and counts `text-shadow-*` and `drop-shadow-*` as colour utilities; `deploy/nginx-location.conf` documents a `location /build/` that lets browsers keep the fingerprinted assets for a year (not applied to production).
- **As built (PR 2)**, where the plan left a choice open or the code differs:
  - **The header.** `PlatformLayout` lost `bare`; given `customer`, its header is the dashboard's: the wordmark, the customer's name, «دعواتي» (`aria-current` on the list), «حسابي» and «خروج». `wide` gives it the builder's width. Each page's title moved from the header it drew into the page, with the page's own actions beside it («دعوة جديدة», «تصميم الدعوة», «الحضور», «عرض الدعوة», «صفحة الدعوة ونشرها»). The name comes as a `customer` prop from the five dashboard handlers that render a page, not as shared data, so the invitation's page and the other pages carry the props they did.
  - **`platform/button.ts`** holds the button classes `Button.vue` draws with, for what can't be a `Button`: a plain `<a>` that downloads a CSV or opens a new tab, and the photo picker's `<label>`, which shows the focus ring of its hidden input (`has-focus-visible`). It adds a `quiet-danger` variant, a `ui-danger` underlined text button, for removing one thing (a wish, an answer, the photo). Its `fieldClass` styles the dashboard's own fields, which keep their structure (a label around its input, errors after it) instead of moving into `Field`.
  - **`WishMedia`'s tokens** are set by a class in `app.css`, `ui-guest-components`, outside `@theme`, on the wish list's element: `--color-paper`, `card`, `ink`, `muted`, `gold` and `line` take `ui` values there. Written in the page, they would be theme variables in a platform file, which the identity check rejects.
  - **States:** a wish pending is `ui-warning`, shown `ui-success`, refused `ui-danger`, private `ui-text` with a `ui-control` border, as the draft badge; each card keeps its 3 px start edge in the state's colour. A selected filter (the wishes' and the answers') is `ui-primary-wash` with a `ui-primary` border, a 3 px bottom edge, bold and `aria-current`. Flashes, the draft's note and the package and storage limits are `Notice`s; the two that a limit reached shows keep `role="status"`.
  - **Fewer borders:** panels are `Card`s; boxes inside them (the packages offered, an agenda item, the theme looked at, a wish's attachment, an empty list) are a `ui-surface` fill without a border. An option to pick (a theme, a palette, a font, a piece of music) keeps a `ui-control` border, its only boundary as a control. The phone and desktop bezels around the preview are `ui-text`.
  - **Pairs added:** `ui-success` on `ui-raised` (6.39:1), the builder's and the share panel's confirmations; `ui-danger` and `ui-success` on `ui-primary-wash` (5.57 and 5.45:1), text in a state's colour on a hovered option or secondary button. A disabled text button (tertiary, `quiet-danger`) stays borderless; an option waiting while a choice is saved keeps its look, and only one the package excludes is drawn in `ui-control`. The 44 px rule now covers every dashboard control, the agenda's move and remove buttons (were 32 px), the preview's device switch, the theme and option cards, the statistics strip's links, the links inside notices and the preview's «افتح النسخة المحفوظة في نافذة».
  - **Google Fonts** are linked only when the page is `Invitation`, which the builder's preview and the private preview also render. The root view is drawn only by a full load, so an `Invitation` reached by an Inertia visit from a platform page would draw with system fonts: signing in, or confirming the email, follows the page asked for with one (`Redirect::intended`), and a signed-out owner opening a private preview goes that way (found in review). The preview therefore answers an Inertia visit with a full load (`inertia::location` to the same address, a 409 with `X-Inertia-Location`). The guests' page doesn't: it is reached by a visit only from itself, once a wish or an answer is sent, and a full load there would lose the notice it brings. **TODO for PR 7:** the root view's condition must include `Marketing/Demo`, and a demo reached by a visit from the gallery needs the same full load or the link.
  - **The account** keeps its own links in the `nav` slot and shows no customer's name in its header until PR 5 rearranges it.
  - **The comparison** ran as in PR 1, on a scratch database copied from PR 1's with wishes of each state (one with a photo) and answers added to the customer's invitation. The 20 themes in both languages at 390 and 1280 px and `Closed.vue` (82 screenshots): a first run after the change matched a run from before on 81, the nubian page in English at 390 px differing in edge pixels, as before runs do among themselves; a second run matched on 82 of 82. The owner's bar, signed in as the owner over the private preview in each of the 20 themes (80 screenshots): the bar moved to `ui-primary` with `ui-on-primary` text, still 36 px high; the invitation under it matched a run from before on 79, then on 80 once the nubian page in English at 390 px was taken again (three times). The builder's preview, reached by clicks from sign-in, with the bar fixed over it hidden: identical inside the frame on the phone; on the desktop, scaled to the space, only the 4 rows and last column where the bezel shows past the scaled frame differ, the bezel being `ui-text` instead of `ink`. The dashboard's pages at 360 and 1280 px: no horizontal overflow, every control at least 44 px (the photo picker's hidden input aside), a visible focus ring on every one reached by Tab but the preview's frame, whose focus is the theme's own, as before.

### The platform shell (P9-7, P9-8)

- **`PlatformLayout.vue`** replaces `AdminLayout.vue` for the dashboard, the account and the auth pages: the wordmark, the customer's name, «دعواتي», «حسابي» and «خروج» in one header, the title through `<Head>` as `AdminLayout` sets it today, `lang` and `dir`. The auth pages take a slim version, the wordmark alone. `MarketingLayout` (below) shares its components but has its own header. `Admin/Home.vue` moves to it too and waits for Phase 10.
- Pages keep their content in PRs 1 and 2; only their chrome and colours change, so their review is about looks.

### Each invitation's dashboard (P9-8, UX-2, M-04)

- **`InvitationLayout.vue`**, inside the shell: the couple's names, the state badge, the address, and six tabs. On a phone the tabs scroll sideways under the header.

  | Tab | Address under `/dashboard/invitations/{invitation}` | What it holds |
  | --- | --- | --- |
  | نظرة عامة / Overview | `/overview` | the state and its next step, publishing and its problems, sharing, the wish and RSVP numbers, the latest wishes waiting |
  | التصميم / Design | `/edit` | the builder, as it is |
  | الضيوف / Guests | `/wishes` | the wishes and their moderation, search and export |
  | الحضور / RSVP | `/rsvps` | as today |
  | الباقة / Package | `/package` | the package panel, the storage panel, asking for a package |
  | الإعدادات / Settings | `/settings` | the address, copying, archiving and deleting |

- **The invitation's bare address opens the tab its state calls for.** `GET /dashboard/invitations/{invitation}` becomes `dashboard::invitations::show`, which redirects (Phase 9b re-keys "details never applied" on the draft's completeness):

  | State, the first that matches | Opens |
  | --- | --- |
  | Draft or unpublished, details never applied | Design |
  | Any state once the wedding day is over | Guests, the guestbook first |
  | Any other | Overview |

  So Owies & Israa's dashboard opens on their wishes, as it does today. Old links and bookmarks to the bare address keep working through it.
- **Actions redirect straight to their tab, never through `show`:** a flash is spent on a redirect in between, as `invitations::destroy` already notes. A changed address (`slugs::update`, flash `address`) returns to Settings; archiving and restoring to Settings; publishing and taking offline to Overview; a wish's moderation and deletion stay on Guests (`Redirect::back`). Deleting an invitation (flash `invitation`) goes to the list, or, until PR 5 makes the list always shown, with one invitation left to that one's lifecycle tab, computed in the handler by the same rule as `show` (one function both call), not by redirecting to `show`; from PR 5 it always lands on the list. Phase 9b's review step publishes in place, and that wins for publishing from the builder.
- **The Overview** names one next step from what blocks it: apply the details, choose a package, publish, share, or look at the wishes waiting. It reads only what the page already reads (`publishing_problems`, the counts, the share panel's data).
- **Panels move, they don't change.** `StatePanel`, `PackagePanel`, `StoragePanel`, `SharePanel` and `AddressForm` move to their tab as they are. `Wishes.vue` keeps only the wishes; its title becomes «الضيوف». `RsvpLimitNotice`'s link to `#package` points to the Package tab. The create page's sentence, «يمكنك تغييره لاحقاً من صفحة الدعوة» since #69, names the Settings tab.
- **Handlers:** `dashboard::overviews::show`, `dashboard::packages::show` and `dashboard::settings::show` are new, each behind `InvitationPolicy` like their siblings, reading what `wishes::index` reads today for their panels; `wishes::index` moves to `/wishes` and reads only the wishes.
- **As built (PR 3)**, where the plan left a choice open or the code differs:
  - **The tabs are links, each its own page,** in `platform/Tabs.vue`: a `nav` with `aria-current="page"` on the one shown, which has a 3 px `ui-primary` bottom edge, bold `ui-primary` text and the `ui-primary-wash` fill (all pairs already in the table). They are reached with Tab and opened with Enter; no `role="tablist"` and no arrow keys, since each tab is a separate address. On a phone the row scrolls sideways inside itself (the `nav` is `min-w-0`, or the grid around it widened the page by 170 to 200 px) and starts with the one shown scrolled into view; the focus ring is drawn inside the link so the scroller doesn't clip it.
  - **`InvitationLayout.vue`** holds the couple's names as the page's `h1`, the state badge, the address, «عرض الدعوة» while published, «دعوة جديدة» (kept from the old page, since until PR 5 an account with one invitation never sees the list's button) and the notice that another invitation was deleted, so it shows on whichever tab the deletion lands. Each tab's title is `{tab} · {names}`. The builder's and the RSVPs' own headers went; the builder's title is an `h2`, and its sentence links to «نظرة عامة» instead of «صفحة الدعوة ونشرها».
  - **The lifecycle rule** is `invitations::opening`, which `show`, `destroy` and the list's lone redirect call: a draft or unpublished invitation whose `details` is `NULL` opens on Design; otherwise one whose wedding day is over (`days_are_over(0)`, to midnight in its time zone) on Guests; otherwise Overview. A draft past its wedding day with details never applied still opens on Design, the first rule winning. The list's lone redirect goes straight to the tab too, rather than through `show`.
  - **Old links:** the bare address with a query (the wishes' filters, `?status=pending`, from bookmarks or the old strip) redirects to `/wishes` with the same query, so a filtered bookmark keeps its filter; without one it follows the rule. The retention email links to `/wishes?with_media=true`, the attachments it says to download, since the bare address opens on the Overview when a period ends before the wedding day (found in review). After a rename, the owner's reads (`GET`, `HEAD`) at an old subdomain's dashboard addresses redirect to the same path and query at the current one (`follow_renamed_invitations`, a middleware on the invitation's group, as `SlugRedirect` does for guests); anyone else's, and every form, get the same 404 as a subdomain never used, so nobody learns it was.
  - **Archiving moved out of `StatePanel`** into `lifecycle/ArchivePanel.vue` on Settings, with its own notice and refusals; `StatePanel` keeps publishing, taking offline and the private preview, and its words now name «التصميم». A panel was needed, not a move as it was, since archiving was two buttons inside the state panel. Settings passes `needs_package` for the archive question that publishing again needs a package.
  - **The Overview's next step** is chosen on the server (`next_step`: `details`, `theme`, `package`, `renew`, `publish`, `restore`, `wishes`, `share` or `keepsake`), so PR 5's list card can share it: an archived invitation restores from Settings, an expired one renews from Package, an unpublished or draft one takes the first of its details, a theme its package includes, a package (an ended period counting as one) or publishing; a published one looks at the wishes waiting, else shares until the wedding day is over and, after it, reads and downloads the guests' wishes (`keepsake`, found in review: Owies & Israa's was told to send its link). For publishing it names the button below rather than repeating it. The latest three wishes waiting are shown with a link to all of them.
  - **Tests:** every test that read the panels at the bare address reads them at their tab; `tests/dashboard.rs` has the rule for each state and past the wedding day, the old filtered links, each tab for the owner, a stranger (403) and a signed-out visitor, each action landing on its tab with its flash, and the next step; `tests/legacy_migration.rs` checks that Owies & Israa's migrated invitation opens on Guests; `tests/tenancy.rs` adds the four new addresses to the cross-invitation list and a test that each tab's props are its own invitation's; `tests/roles.rs` refuses administrators on them.
  - **The browser check** ran on a scratch database with a draft without details, a published invitation with wishes waiting and RSVPs, an archived one and one past its wedding day, each reached by clicks from sign-in through the list's «إدارة الدعوة», at 360, 390 and 1280 px: each opened on its rule's tab, each of the six tabs had one `aria-current` with its 3 px edge, `lang="ar"` and `dir="rtl"`, no horizontal overflow, every control at least 44 px and a focus ring on every one reached by Tab; Tab then Enter from Overview opened Design. Publishing and taking offline showed their notices on Overview, archiving, restoring and a new address theirs on Settings, approving a wish from the filtered guests' list stayed on it, and deleting from Settings, with four invitations left, landed on the list with its notice.

### The list of invitations (P9-10, ACC-5, M-05)

- **Always a list.** `/dashboard` no longer redirects a customer with one invitation: the shell's «دعواتي» must lead somewhere, and the list is where a second invitation starts. The cost: a couple with one invitation, Owies & Israa among them, take one more click after signing in, unless they followed a link to the invitation, since signing in still returns to the intended address (see [Decisions](#decisions-to-confirm)).
- **Each card:** the invitation's share card as its picture (`/share-card`, already drawn on demand and versioned, lazy-loaded), the names, the wedding day, the state badge, when it was last changed, and one action from its state: «أكمل التصميم», «إدارة الدعوة» or «انسخ الرابط» for a published one. Archived ones stay last.
- **«أنشئ دعوة»** is the page's one primary button. The empty state keeps its welcome, in the new components.
- `InvitationSummary` gains `day`, `updated_at`, `card_url` and `next`.

### Account (P9-11, ACC-3, M-15)

- The six forms are grouped in four sections, with links to each at the top: **الملف الشخصي** (name, currency), **الأمان** (email, password, other devices), **الباقات والمدفوعات** (for now a line pointing to each invitation's Package tab; Phase 6 puts the purchases here) and **منطقة الخطر** (deleting the account), last, apart.
- One page, the same forms and routes: nothing about how they work changes.
- **As built (PR 5)**, where the plan left a choice open or the code differs:
  - **The card's props are the list's own,** `InvitationCard` in `dashboard/invitations.rs`: `InvitationSummary` flattened, with `day`, `updated_at`, `card_url` and `next`, instead of `InvitationSummary` gaining them. Every tab sends the summary, and `next` costs the invitation's allowance and its wishes waiting, which only the list needs. `next` is the Overview's `overviews::next_step`, so a card and its Overview never disagree. `day` is `null` until details are applied, since the placeholder's day isn't the couple's; the card says «لم يُحدَّد يوم الزفاف بعد». The last change is the row's `updated_at`, which every saved change (the builder's draft included) already moves; no column was added. The platform's own stamps on the row, the retention notice's `files_notice_sent_at` and the removal's `files_removed_at`, now keep `updated_at` as it was (found in review), so a card never says the couple changed something they didn't; a package granted or ended (`set_expiry`) still moves it, being a change to the invitation's period. `storage:measure` and the share card's redrawing never wrote it.
  - **The picture** is `/dashboard/invitations/{slug}/share-card?v={version}`, the builder's address, drawn once and stored. Linked at the card's current version, as the list does, it is `private, max-age=31536000, immutable`, kept by the owner's own browser and never by a shared cache; any other link, the builder's after each change included, stays `no-store` (found in review). It is `loading="lazy"` with its 1200×630 size given, so nothing shifts, and `alt=""`, the names beside it saying the same. It is the invitation's share card, as planned, not the couple's photo, which the card doesn't draw.
  - **The actions:** «أكمل التصميم» to Design while the next step is `details` or `theme`, «انسخ الرابط» (the clipboard, or, when the browser refuses, a read-only field with the whole link, scheme included, focused and selected, with a status line) while it is published, each with «إدارة الدعوة» beside it as a text button; otherwise «إدارة الدعوة» alone, to the bare address, which opens the tab the state calls for. The names are that link too, held in one inner span so long names wrap as one line of text rather than as columns either side of «و». A line words the next step. The list is `max-w-6xl`, one column on a phone, two from `sm`, three from `lg` (audit M-05's unused desktop space); «أنشئ دعوة» is the one primary button, in the empty state too.
  - **Gone with the lone redirect:** `destroy` always lands on the list with its `invitation` flash, and `InvitationLayout` lost «دعوة جديدة» and its «حُذفت الدعوة الأخرى» notice, both there only because a lone invitation never showed the list.
  - **The account** takes the dashboard's header (`customer`), with «حسابي» marked `aria-current` as «دعواتي» is on the list, for a confirmed customer; an administrator and an unconfirmed address keep the page's own links (the dashboard or confirming the address, and signing out), as the dashboard doesn't open for either. Each section is an `h2` with its forms' titles as `h3`; each form's notice is shown in its own card, where the page stays once it is sent (`preserveScroll`), rather than once at the top; a link at the top scrolls to each; the danger zone, shown only when the account can be deleted, is last behind a divider. «الباقات والمدفوعات» lists a link to each invitation's Package tab (`invitations`, the account's own, newest first), for a confirmed customer alone: an administrator owns none, and an unconfirmed account's links would only lead to confirming its address, so neither is sent them or shown the section.
  - **Tests:** `tests/dashboard.rs` lists a lone invitation with every card field, the next step of a new draft, an unpaid draft, a published one with and without a wish waiting and an archived one in the list's order, the theme, publish, renew and keepsake steps on cards, a change moving the last change, and the card kept at its version alone; `tests/invitations.rs` and `tests/bounded_deletes.rs` land deletions on the list; `tests/tenancy.rs` checks the list holds only the account's invitations, a next step counting only their own wishes, and another's card refused; `tests/retention.rs` checks its stamps leave `updated_at` alone; `tests/account.rs` checks the sections' props for a customer, an unconfirmed account with an invitation and an administrator beside the existing test of each form.
  - **The browser check** ran on a scratch database with an account with none, one with a lone published invitation, and one with five (a new draft, a draft with details and no package, a published one with a wish waiting and a photo, one past its wedding day and an archived one), reached by clicks from sign-in, at 360 and 1280 px: `lang="ar"`, `dir="rtl"`, no horizontal overflow, every control at least 44 px, a focus ring on each one reached by Tab, one «أنشئ دعوة», every picture lazy and loaded, «انسخ الرابط» copying the address and saying so, «أكمل التصميم» opening Design. The account, reached by «حسابي» with `aria-current`, had its four section links land on their sections; the name, currency, password, other devices and email forms each showed their notice, a wrong password its error, deleting with another email `mismatch`, and once the email changed the header went back to the page's own links; deleting the empty account landed on `/`. After review, a re-check at 360 and 1280 px: «عبدالرحمن بن عبدالعزيز و الجوهرة بنت عبدالمحسن» wrapping as one text in a 44 px link with no overflow; a refused clipboard showing the whole link selected in its field; the currency's and the name's notices each in their own card, in view, one at a time; the packages section shown to a customer with five links and to neither an unconfirmed account with an invitation nor an administrator; and each list card's picture served `private, max-age=31536000, immutable`. Found and left as it was: a wrong current password reads «The password is incorrect.», the framework's English message, as before this pull request.

### Asking for a package (P9-9, PAY-12, M-02)

Moved here from the pricing pull request into a small pull request of its own (PR 4), so a couple can ask for a package as soon as the dashboard has a Package tab, before the marketing site is out (see [Decisions](#decisions-to-confirm)).

- Under each package, **اطلب هذه الباقة**: a WhatsApp link with the message filled in from `Hosts::invitation_url` and the package's name («أرغب في الباقة المميّزة لدعوة https://…»), and the email address beside it, from the `Support` settings, which this pull request brings with their startup warning. **At its release production needs `SUPPORT_WHATSAPP` or `SUPPORT_EMAIL` set**, a step for you.
- Above the packages, what happens next, in plain words: you send the request, we reply with how to pay, and once paid the platform activates the package and you can publish. No turnaround is promised, and nothing says the payment is automatic.
- Nothing is stored: the request is a message. The operator grants with `package:grant` as today. With neither contact setting set, the button isn't shown and the panel says how to reach the platform is coming soon.
- Once a package is active, the tab says which, until when, what it includes and the storage used, as the panels already do.
- **As built (PR 4)**, where the plan left a choice open or the code differs:
  - **Which packages can be asked for** is `Entitlement::quote`'s answer, the one `package:grant` acts on, not a second rule: every package before the invitation has one and once its period is over (a new period at full price), only pricier ones while a paid one is active (an upgrade, for the difference), none with a complimentary one. The plan said "under each package"; a request for a package the operator would refuse, such as a downgrade, would only lead to a refusal, and the RSVP limit's and full storage's «رقِّ باقتك» links, which used to point at a panel with nothing to choose once a package was active, now lead to the upgrades under the active package (headed «الترقية», or «باقة جديدة» once the period is over).
  - **The message** reads «السلام عليكم، أرغب في باقة «مميّزة» لدعوتي:», then the address on a line of its own, then «السعر: 199 ر.س», or, for an upgrade, «أرغب في الترقية إلى باقة «فاخرة»» and «فرق السعر: 250 ر.س». The plan's «أرغب في الباقة المميّزة» put the article on the name, which the names in the `packages` table (أساسية, مميّزة, فاخرة) don't take in every case, so the name is quoted; the address on its own line keeps it left to right inside a right-to-left chat; the amount is what is due as the tab shows it, with the account's approximate currency when it has one («99 ر.س (تقريباً 96 ر.ق)»), so the operator and the couple start from the same figure. The address is `Hosts::invitation_url`, so an invitation with a domain of its own names that domain.
  - **The links are built on the server** (`support/package_requests.rs`), percent-encoded with `%20` and `%0A` rather than a form's `+`, which `wa.me` and mail clients read alike, so the feature tests decode exactly what the couple send. The email is a `mailto:` with the subject «طلب باقة «…»» and the same text, its lines broken with `%0D%0A` as RFC 6068 asks (`wa.me` keeps `%0A`); names and addresses with `&`, `#` or `+` stay part of the text; with both settings it is «أو بالبريد» under the WhatsApp button and the address is shown under the steps, and with email alone it is the button. The WhatsApp button opens in a new tab with `noopener noreferrer`, which its accessible name says.
  - **A setting that isn't usable counts as unset,** so a mistyped value never gives a broken link: `SUPPORT_WHATSAPP` is read as digits, tolerating spaces, dashes and a leading `+` or `00`, and must then be 8 to 15 digits not starting with 0 (a local number such as `05…` would open the wrong chat); `SUPPORT_EMAIL` needs an `@` and no spaces, `?`, `&`, `#` or `%`, which would end the `mailto:` address or start its query. The documented form is digits only, country code first; each setting given but unusable is named in a warning at startup in any environment (found in review). With neither usable, the buttons and the steps are not shown and the panel says «سنضيف هنا قريباً طريقة التواصل معنا لطلب باقة.»; the packages are still listed.
  - **The next step** is said above the packages in three steps: send the request from its button, with the package's name and the invitation's link in the message; we reply with how to pay; once paid we activate the package, it shows on this page and the invitation can be published (for an upgrade, that the new package shows on this page; for one after the period, that a new period starts and it can be published again). No turnaround, nothing automatic. The panel's sentence «وتفعّلها المنصة لك حالياً بعد الدفع» went, as the steps say it.
  - **Leading to it:** the Overview's `package` step says the invitation needs a package asked for from «الباقة» and its button is «اطلب باقة»; `renew`'s is «اطلب باقة جديدة»; both, and the RSVP limit's link on the Overview and the RSVP tab, go to `/package#packages`; full storage's link goes to `#packages` on the same tab. The RSVP limit's and full storage's «رقِّ باقتك» show only while the invitation has a package to ask for (`has_offers`, the same `Entitlement::quote` answer), so a Premium or complimentary invitation isn't sent to an empty list (found in review). The builder's notes on what a package includes stay as they were, since the plan gives them no link.
  - **The startup warnings** are a `booted` callback: each setting given but unusable, in any environment, and, in production only, that neither is usable. They don't stop the app, so a missing number never takes the invitations down. `booted` runs for every console command too, and `schedule:run` starts each minute, so the callback logs only when the binary serves: `serve`, or no command, or only options, which the framework passes to `serve` (`app::is_serving`, reading the arguments as the framework's own default does, since it doesn't say which command runs). Tests always run as `testing`, so their tests call `package_requests::startup_warnings` with each environment directly; the browser check saw the warning logged by `serve` with `APP_ENV=production`.
  - **Tests:** `tests/package_requests.rs`: each package's link and its decoded text with the invitation's address, a package name with `&`, `#` and `+`, CRLF in email and LF in WhatsApp, a leading `00` dropped and a local number refused, addresses with `?`, `&`, `#` or `%` refused, each unusable setting named while the other works, `has_offers` on the Overview and RSVP tab, one with a domain of its own, the price in the account's currency, an upgrade for the difference and nothing left to ask for at the top, an ended period at full price, a complimentary package asking for nothing, email beside WhatsApp and alone, neither and an unusable number (no link), a stranger refused, and the warning. `app::testing::configure` blanks both settings, so a developer's own `.env` never reaches a test.
  - **The browser check** ran on a scratch database with a draft with details and no package, a published one on Basic with its 150 answers and its 500 MB used, and one whose Standard period had ended, at 360 and 1280 px, each reached by clicks from sign-in through the list: the Overview's «اطلب باقة» and «اطلب باقة جديدة», the RSVP limit's link on the Overview and the RSVP tab, and full storage's link each landed on the Package tab with the packages scrolled into view; `lang="ar"`, `dir="rtl"`, no horizontal overflow, every control at least 44 px, a focus ring on each control reached by Tab among the packages, and each `wa.me` link decoding to the message above. With neither setting, no link and the note, and the warning in the log.
- **At PR 4's release (a step for you):** set `SUPPORT_WHATSAPP` in the site's environment in Forge to the number you give then, digits only with the country code first and no spaces, `+` or leading zero, as `deploy/production.env.example` says: a value with an unquoted space makes the environment file invalid and stops the whole site, invitations included, from starting; and `SUPPORT_EMAIL` too if requests should also come by email; restart the daemon, check the log shows no warning naming `SUPPORT_WHATSAPP` or `SUPPORT_EMAIL`, and open a Package tab to see «اطلب هذه الباقة» open WhatsApp at that number with the message written. The number is never in the code or the docs.

### Pages and languages (MKT-5)

- **The pages**, each in both languages:

  | Page | Arabic | English |
  | --- | --- | --- |
  | Landing | `/` | `/en` |
  | Gallery | `/templates` | `/en/templates` |
  | A theme's demo | `/templates/{theme}` | `/en/templates/{theme}` |
  | Pricing | `/pricing` | `/en/pricing` |
  | Help: FAQ and contact | `/help` | `/en/help` |
  | Terms, privacy, refunds | `/terms`, `/privacy`, `/refunds` | `/en/terms`, `/en/privacy`, `/en/refunds` |

- **The language is in the address.** Arabic, the first language, has no prefix; English is under `/en`. Each language has its own address to index, link and share, which a cookie or `?lang=` can't give.
  - The routes are registered once in a `marketing` function in `web.rs`, at the platform's host only, and called twice, the second time inside `.prefix("/en")` (`routing.md`, Route groups). An own domain or invitation subdomain never answers them.
  - A `Lang` extractor (`src/http/lang.rs`) reads the prefix from the request path, so handlers take `lang: Lang` and nothing else decides it. `Lang::path(page)` builds every marketing address, for links, canonicals, alternates and the sitemap, so no address is written twice.
  - Nothing redirects by `Accept-Language`: crawlers would only ever see one language. A visitor switches with a plain `<a>` in the header to the same page in the other language, a full load, so the server's head and `<html lang dir>` are fresh.
- **Nothing redirects to a marketing handler by name.** `sessions::destroy` and `account::destroy` become `Redirect::to("/")`, and no marketing handler appears in `redirect!` or `route()`, as the same handler serves two addresses.
- **The root view gets the language** with `with_view_data("lang", …)`, so `<html lang dir>` are right in the HTML a crawler reads. `MarketingLayout` also sets them in a `watchEffect`, for client-side visits between pages. Pages without it stay `ar`/`rtl`.
- **The head is the server's.** `createInertiaApp` gets `serverHead: true` (`head.md`, In Inertia pages), so the server's title and tags follow client-side visits. `PlatformLayout`'s `<Head><title>`, carried over from `AdminLayout`, overrides the title after hydration on the dashboard's pages as today; marketing pages set no `<Head>` title.
- **A `MarketingLayout.vue`**, built from the platform's components, holds the header (the wordmark, the sections that exist, the language link, and Sign in or Dashboard), the footer (the legal pages and contact, once they exist) and the `dir`. Its text and each page's are in the page, in `{ ar, en }` objects, as the themes' translations are. No i18n library.
- **`Home.vue` goes**; the landing page takes `/`, with the dashboard link for a signed-in visitor, as Phase 1 promised.
- **With `PLATFORM_HOME_INVITATION` set** (not in production), the marketing routes are still registered and `/` alone redirects. The Arabic landing page then has no address, so it is left out of the sitemap, and the landing page's alternates name only `/en`, which is also its `x-default`: `hreflang` must point at pages that answer 200. Every other page keeps `x-default` on its Arabic address.
- Sign-up, sign-in and the dashboard stay Arabic in this phase (see [Decisions](#decisions-to-confirm)).

### Landing page (P9-1, MKT-1)

- **Built in the new look,** with the platform's components, after PRs 1 to 5.
- **The first landing page** is the hero (the wordmark, one sentence and the call to action), how it works in three steps (choose a design, write your details, share one link on WhatsApp), how the private preview works, what guests can do, and how to reach the platform. It needs only the contact settings and the call-to-action rule below.
- **Honest about the closed beta.** While `REGISTRATION_OPEN=false`, the hero says so: «مرحب في مرحلة تجريبية: نفتح الحسابات بدعوة» / "Marhab is in a closed beta: accounts are opened by invitation", and the call to action is **اطلب الانضمام** / **Ask to join**, leading through `/start` to the page's own **join** section with the WhatsApp and email links. With sign-up open, it is **ابدأ مجاناً** / **Start free** and leads to sign-up. Nothing on the page claims checkout.
- **Each later pull request adds its own section and link:** six themes and a static picture of a demo that opens it (gallery), the packages' prices (pricing), the FAQ's first questions and the footer's legal links (help and legal). No page links to one that doesn't exist yet.
- No iframe, and no customer quotes or counts until there are real ones.
- **As built (PR 6)**, where the plan left a choice open or the code differs:
  - **Routes.** `marketing_pages` in `web.rs` registers the pages once, called at the platform's host and again inside `.prefix("/en")`; for now it holds only `/`, which the Arabic call leaves out while `PLATFORM_HOME_INVITATION` is set, so `/` alone redirects and `/en` still answers. `/start` is registered once beside them. Invitations' hosts and own domains answer neither (`tests/marketing.rs`), and their routes are untouched.
  - **One address each:** the router ignores a trailing slash, so `/en/` would answer as a copy of `/en`; the landing page redirects it permanently to `/en` (found in review). Signing out and deleting an account land on `marketing::landing`, which is `/`, or `/en` while Arabic `/` redirects to an invitation, as `/start`'s join section does.
  - **`Lang`** (`src/http/lang.rs`) is an extractor reading `/en` from the path; `Lang::path("/pricing")` gives `/pricing` or `/en/pricing` and keeps a fragment (`/#join`, `/en#join`). `marketing::render` is the one way a marketing page renders: it merges the head and gives the root view `lang`, `dir` and `indexable`.
  - **The head as served:** an exact title per language («مرحب · دعوات زفاف إلكترونية بالعربية والإنجليزية» / "Marhab · Arabic and English wedding invitations"), a description, the canonical link and the `hreflang` alternates for `ar`, `en` and `x-default`, each written as `data-inertia` keyed tags that `serverHead: true` keeps current on client-side visits. The canonical link is `canonical_url` with the platform's address from `Hosts` and `Lang::path` rather than `canonical()`, so it always shares its origin with the alternates whatever headers a proxy forwards; it has no query either way. With `PLATFORM_HOME_INVITATION` set, the alternates are `en` and `x-default`, both `/en`, and the header's language link is left out on `/en`. Open Graph, structured data and the site picture stay with PR 10.
  - **Indexing:** the root view writes `noindex, nofollow` unless the page is indexable, which only the marketing pages say, so sign-in, the dashboard and the error pages (an unknown `/en/…` included) keep it. That tag is drawn once per full load, so a landing page reached by a client-side visit from the dashboard (signing out) still carries the dashboard's `noindex` in the browser's DOM until a reload; crawlers load each address afresh and never see it. Guests' pages render exactly as before: their head, title and `lang`/`dir` were compared in the browser, before and after.
  - **`/start`** takes `lang=en` from an English page's links (`starts::link`), since a route without a language can't read it from its path; with sign-up closed it sends a signed-out visitor to `/#join` or `/en#join` (to `/en#join` while Arabic `/` redirects to an invitation). `from` is carried in every link for PR 10 to count, and not read yet, since nothing counts before then. The links are plain `<a rel="nofollow">`, a full load, so the browser scrolls to the join section after the redirect.
  - **The join section** is always the page's last: «اطلب الانضمام» / "Ask to join" with a message asking to join while sign-up is closed, «تواصل معنا» / "Contact us" with a question otherwise, its WhatsApp and `mailto:` links built on the server by PR 4's `Contact::message_links` (the package request's encoding), the email address shown, and «سنضيف وسيلة التواصل قريباً» / "Contact details are coming soon" with neither setting usable. The calls to action are «ابدأ مجاناً» / "Start free" or «اطلب الانضمام», «أنشئ دعوة» / "Create an invitation" for a signed-in customer and «لوحة التحكم» / "Dashboard" for an administrator, all through `/start`. The closed-beta sentence is a line under the hero's text. Both the sentence and asking to join are for a visitor signed out while sign-up is closed (`asks_to_join`): anyone signed in has an account, so they get the question and «تواصل معنا» (found in review).
  - **The page's words** name no theme count, package name or price, which PRs 7 and 8 bring with their sections: the steps say "a library of designs", and the preview says designing and previewing are free and a package is asked for before publishing. An example address uses made-up names (`sara-yousif.` the platform's host), and `hosts::EXAMPLE_SLUG` keeps that subdomain among the reserved ones so no invitation can take it (found in review). After deleting an account, the landing page shows «حُذف حسابك وكل ما فيه.» from the `account-deleted` flash, which `Home.vue` never showed.
  - **`MarketingLayout`** has a skip link, the wordmark linking to the page's language's `/`, the other language as a plain `<a hreflang lang>`, and «تسجيل الدخول» / "Sign in" or «لوحة التحكم» / "Dashboard", marked `hreflang="ar"` as those pages are Arabic; its footer holds the wordmark, a line and the language link until the legal pages exist. `PlatformLayout` lost `plain`, which only `Home.vue` used.
  - **The browser check** ran on a scratch database at 320, 390 and 1280 px in both languages, with sign-up open and closed and both contact settings made up: `lang` and `dir` right in the served HTML and the DOM, no horizontal overflow, every control at least 44 px, one `h1` then `h2`s and the steps' `h3`s, a focus ring on each control reached by Tab, no `robots` tag served, and each call to action's destination (signed out: `/login` while open, `/#join` and `/en#join` while closed, scrolled to; a customer: the create page; an administrator: `/admin`; the WhatsApp and email links decoding to their messages). Signing out from the dashboard reached `/` by an Inertia visit with its title, canonical and alternates in the DOM, `lang="ar"`, and Tajawal loaded. The themes gold, emerald, nubian, andalusian, kraft, minimal and celestial in both languages at 390 and 1280 px and `Closed.vue` were screenshotted with the assets and root view from before and after (30 screenshots): every one after matched one before pixel for pixel, celestial's English page varying by about 220 edge pixels between runs of the same tree, as PR 1 found for other themes.

### Gallery and live demos (P9-2, MKT-1)

- **The gallery** lists every theme from `themes::library()`, so a new theme appears by itself. Each card shows its name and description in the page's language, its swatches, a picture, and which packages include it (Basic's eight, or all three), read from `Package::on_sale()`.
- **The picture** is the theme's link-preview design, its `og.svg` share card, drawn with the sample details at `/templates/{theme}/card.jpg?v={version}`:
  - `ShareCard` gains a way to draw one for a theme without an invitation, under `share-cards/demos/{theme}/`, with a full-size card for link previews and a half-size one for the gallery (`?size=half`), lazy-loaded (NFR-5);
  - the sample day is fixed, so the fingerprint changes only when the theme's card does; a redrawn card replaces the old files, which are deleted;
  - the version in the query lets it be cached for a year;
  - an unknown theme is a 404.
- **A demo is its own page, `Marketing/Demo.vue`,** reusing the theme renderer: it loads the theme's `Theme.vue` as `Invitation.vue` does, with the shared components. `Invitation.vue` and the root view's guest branch are untouched.
  - `marketing::templates::show` passes the sample details, the theme's default look, no photo, the first music piece, every attachment kind and three made-up approved wishes. It reads no invitation, wish or entitlement, and writes nothing.
  - It provides `PREVIEWING`, so the wish form sends nothing; a `DEMO` flag gives the form its own note, «هذا نموذج تجريبي، لا تُرسل التهنئة» / "This is a demo; nothing is sent", in place of the owner's.
  - There is no owner's bar. Its own bar, in the page's language, says «تصميم تجريبي بتفاصيل افتراضية» / "A demo with made-up details", with a link back to the gallery and **استخدم هذا التصميم** / **Use this design**.
  - The theme opens in the page's language: `useInvitation` takes a starting language and, given one, neither reads nor writes `wedding-lang`, so a demo never changes the language a guest chose on a real invitation.
  - Its title is the marketing site's («تصميم الذهبي · مرحب» / "Gold design · Marhab"), with the card as its picture.
  - Links into a demo are plain `<a>`: a theme's styles and fonts load with a full page.
- **The sample details** are `wedding::sample()`, beside `placeholder()`: invented names (سارة ويوسف / Sara & Yousif), families, wording, a fixed day, a two-item agenda with an invented hall and no address or map link. A demo's countdown then shows the day as passed once it has; `sample()`'s day is set well ahead, and a test fails a year before it arrives. No real couple's details, and Owies & Israa's invitation is not used as a demo.
- **Use this design** leads to `/start?from=demo&theme={theme}` (below). The create page gains a theme picker, preselected from `?theme=`, and `store` starts the invitation in the chosen theme. A visitor who verifies their email in another browser, as with a phone's mail app, arrives without the theme and picks it there; this is accepted.
- **As built (PR 7)**, where the plan left a choice open or the code differs:
  - **Routes.** `/templates` and `/templates/{theme}` are in `marketing_pages`, so they answer in Arabic and under `/en`; `/templates/{theme}/card.jpg` once, at the platform's host, without `StartSession` or `PreventRequestForgery` and with `cache_only_files`, as the invitations' own files are. An unknown theme is a 404 on the demo and the card, and invitations' hosts answer none of them.
  - **The sample** is groom Yousif / يوسف and bride Sara / سارة (the themes write the groom first, so pages read «يوسف و سارة»), «آل خالد الأمين» and «آل حمزة النور», Thursday 17 April 2031 in `Asia/Riyadh`, two items at «قاعة الياسمين» / Jasmine Hall with no address or map, dress code and a reply-by line. The three wishes are made up per language, sent 15, 21 and 27 days before the sample's day, so none is dated after it.
  - **The cards.** `ShareCard::demo(theme)` is the theme's default look with the sample, its version the same fingerprint as an invitation's card; `store_demo` draws the asked size once under `share-cards/demos/{theme}/` (`{theme}-{version}.jpg` and `-half.jpg`, the half drawn at 600×315 by scaling the same SVG) and then deletes the folder's other files once they are 15 minutes old, so a release and the one before it, serving each its own version for a while, never delete what the other serves; it reads only its own folder, never an invitation's `share-cards/{id}/`. Any `size` but `half` is the full card. Served with `cache::versioned`: a year at the current `?v=`, five minutes otherwise.
  - **The demo's head** is `marketing::render`'s (title «تصميم الذهبي · مرحب» / "Gold design · Marhab", the theme's description, canonical and alternates) plus `og:type`, `og:locale` and `og:image` with the full card, its size and alt, since the plan gives the demo its card as its picture and the full card exists for link previews; the other pages' Open Graph tags stay with PR 10. Demos are indexable, each its own address with its own canonical, as the sitemap (PR 10) will list them.
  - **Fonts both ways.** The root view links Google Fonts for `Marketing/Demo` as for `Invitation` (PR 2's TODO), every link into a demo is a plain `<a>`, and the demo also answers an Inertia visit with a full load (`inertia::location`, a 409), as the preview does, so a visit from any platform page still draws with the theme's faces. The demo's bar links out with plain `<a>` too, so no theme style outlives it.
  - **Inert forms.** `Demo.vue` provides `PREVIEWING`, so neither form sends, and the new `DEMO`, which gives the wish form «هذا نموذج تجريبي، لا تُرسل التهنئة.» / "This is a demo; nothing is sent." and, beyond the plan, the RSVP form «هذا نموذج تجريبي، لا يُرسل الرد.» / "This is a demo; no answer is sent.", since RSVPs are shown open and the owner's «معاينة» note would be wrong there. Nothing changes for guests or the preview: both read `DEMO` as false.
  - **The starting language** is an injection, `START_LANG`, that `useInvitation` reads, since the 20 themes call `useInvitation(props)` and none had to change; given one it neither reads nor writes `wedding-lang`, and the theme's own switch still changes the page's language for the visit.
  - **The bar** is sticky, in `ui` tokens and the page's language: the theme's name, «تصميم تجريبي بتفاصيل افتراضية» / "A demo with made-up details", «بعض المزايا حسب الباقة» / "Some features depend on the package" (a demo shows music, RSVPs and every attachment, which Basic doesn't include; PR 8's pricing details them, and the gallery's lead says the same), «كل التصاميم» / "All designs" and «استخدم هذا التصميم», 97 px high on a 320 px phone. While it is mounted, `<html>` has a `scroll-padding-top` of its height and 12 px (found in review: Gold's dock scrolled «التهاني» under it), removed when it goes. For a visitor signed out while sign-up is closed (`asks_to_join`, as on the landing page) the button reads «اطلب الانضمام» / "Ask to join", and `/start` carries the theme to `/?theme=…#join`, whose join message then names it («…بتصميم «ليلة الزمرد».»); the landing page's canonical leaves the query out.
  - **The gallery and the landing page** share `Marketing/ThemeCard.vue`: the half card (`loading="lazy"`, 600×315 given, `alt=""` with the name beside it) and the name linking to the demo, the description, the swatches, «في كل الباقات» / "In every package" or «في باقتي «مميّزة» و«فاخرة»» / "In the Standard and Premium packages" from `Package::on_sale()`, and «شاهد العرض» / "See the demo". The landing page's "static picture of a demo" is its six themes' cards (the library's first six), each opening its demo, with «كل التصاميم (20)» to the gallery and no package line, prices and packages being PR 8's, so its props carry none; the header's «التصاميم» / "Designs" is marked `aria-current` on the gallery.
  - **The create page's picker** lists every theme as a radio with its name and three swatches, one column below 400 px (found in review: two columns let long names run out of their options at 320 and 360 px), preselected from `?theme=` (the default for one the library doesn't have); `store` takes `theme` and `Invitation::create_in` starts the draft in it, the default for an unknown one. `create_for` stays, in the default theme.
  - **Cookies:** the plan said a demo sets only the session cookie; every web page also sets `XSRF-TOKEN`, so the test checks the demo sets exactly what the landing page sets and nothing more. Counting its view is PR 10's.
  - **Tests** (`tests/templates.rs`): the gallery in each language with every theme, its head and pictures; the packages including Gold and Emerald, in both languages; a demo for every theme in both languages with the sample, its head and `og:image`; unknown themes and `/en/…/card.jpg` 404; an Inertia visit answered with a full load; a seeded invitation with its details, wish, answer and package leaving no word on the gallery or a demo; no cookie beyond the landing page's and nowhere to post a wish or answer; the card in both sizes drawn once, served again from storage, cached by version and without a session; old cards deleted on a redraw; the sample passing the details' validation with its day more than a year away and no address or map; the landing page's six themes; `/start` to the create page with the theme preselected and created in it, an unknown theme falling back; signing up from `/start` and verifying landing on the create page with the theme; the text guard on `useInvitation` and `Demo.vue`; after review, a junk `size`, a demo's button and `/start?theme=` with sign-up closed (the theme in the join message, dropped when unknown), the sample wishes before the day, and a redraw deleting only settled old versions and never an invitation's card.
  - **The browser check** ran on a scratch database at 320, 390 and 1280 px in both languages: the gallery (`lang`, `dir`, no horizontal overflow, every control at least 44 px, a focus ring on each reached by Tab, 20 lazy pictures all loaded, «التصاميم» marked), Emerald reached by a click from the gallery and Nubian by an Inertia visit from it (a 409, then a full load), Gold by a full load: each with the Google faces linked and the names' face loaded, its bar's controls at 44 px with focus rings, both forms disabled with the demo's notes and pressing send making no request; the landing page's designs and its link to the gallery, whose title followed the Inertia visit; a saved `wedding-lang` of `ar` or `en` left as it was by a demo in the other language and by its switch used both ways; and the create page reached from a demo's «استخدم هذا التصميم» signed out, through sign-up and confirming the address, with Emerald checked, no overflow and 44 px options, and an invitation created in the theme picked. The 20 themes in both languages at 390 and 1280 px and `Closed.vue` (82 screenshots), with PR 1's freezing, against two runs from before: 77 matched a before run pixel for pixel at once and the other five (emerald, gold, heritage, minimal and red-sea pages, 121 to 8,406 edge pixels) once re-taken, as the two before runs themselves differed on celestial's and olive's English pages; a second full run after the last change matched on 81, and gold's English page at 390 px on each of two re-takes.

### Pricing (P9-3, MKT-2)

- **One table** comparing the packages sold now, from `Package::on_sale()`, with the rows the dashboard's `includes` already writes: themes, palette and font, music, guests' attachments, wishes, how long it stays up. RSVPs and storage are rows, as Phases 7 and 8 enforce them. Their English counts need English forms beside `Dashboard/counts.ts`'s Arabic plurals. `includes` moves from `Dashboard/packages.ts` to `resources/js/packages.ts` and learns English.
- **Prices in English.** `money::price` takes the language; its two callers, the package panel and `currency:rate`, pass Arabic. Arabic is unchanged («99 ر.س (تقريباً 96 ر.ق)»). English reuses `money::sar` for "99 SAR" and adds "(approx. 96 QAR)" with the currency's `code`. `money.rs` stays the only code that turns halalas into text, and gains `sar_decimal` ("99.00") for structured data.
- **The visitor's currency:** SAR alone by default. A select under the table offers the shown currencies and reloads with `?currency=QAR`; a signed-in visitor starts with their account's currency. The canonical link leaves the query out. No cookie is added.
- **The call to action, until Phase 6:** **ابدأ مجاناً، وادفع عند النشر** / **Start free, pay when you publish**. Under the table it says how buying works now: design and preview for free, then ask for a package from the invitation's page, pay by the means the reply gives, and the platform activates it. No turnaround is promised.
- **In the dashboard**, the Package tab's **اطلب هذه الباقة** is already there ([Asking for a package](#asking-for-a-package-p9-9-pay-12-m-02)); the pricing page's sentence matches its words.
- **When checkout arrives (Phase 6),** the panel's button becomes the checkout and the sentence under the pricing table changes. The pages, the table and `/start` stay as they are.
- **As built (PR 8)**, where the plan left a choice open or the code differs:
  - **Routes.** `/pricing` is in `marketing_pages`, so it answers in Arabic and under `/en` (`marketing::pricing::show`); invitations' hosts and own domains answer neither. Its head is `marketing::render`'s: «أسعار الباقات · مرحب» / "Pricing · Marhab", a description, the canonical link without the query and the alternates.
  - **One source for the words.** The whole of `Dashboard/packages.ts` moved to `resources/js/packages.ts`, as `includes` alone would have left its siblings behind; `features(limits, lang)` gives each line with its feature (themes, colours and fonts, music, attachments, wishes, RSVPs, storage, period), `includes` maps it to lines as before, and the table's rows are those features, so a cell is the Package tab's line word for word. Storage is a new line, «مساحة الملفات 500 م.ب» / "500 MB of file storage", which the Package tab now lists too; its size is written by `resources/js/sizes.ts`, moved out of `StoragePanel` so the two write it alike («2 غ.ب» for 2048 MB). The English counts are beside the Arabic plurals in `counts.ts` ("Up to 150 RSVPs", "Up to 150 wishes from guests").
  - **Prices.** `money::price` takes a `Lang`; the Package tab and `currency:rate` pass Arabic, unchanged. It is now `in_sar` («99 ر.س» / "99 SAR", `money::sar`) and `approximately` («(تقريباً 96 ر.ق)» / "(approx. 96 QAR)", the currency's code in English) joined by a space, and the pricing page and the landing page take the two parts, so the SAR price is drawn large and the approximation under it; a test joins them and compares with the Package tab's `price_shown` for the same account. `sar_decimal` and the `Product` structured data stay with PR 10, which brings the rest of the structured data; nothing would call it before then.
  - **The currency.** `?currency=` names a shown currency (any case) or `SAR` for SAR alone; anything else is ignored and the account's currency, or SAR, is used. A currency is shown only with a fixed rate or one set in the last 30 days (`ExchangeRate::current`), the Phase 5 rule, so the select offers SAR alone and only the currencies with such a rate (named by the browser's `Intl.DisplayNames`, «ريال قطري (ر.ق)» / "Qatari Riyal (QAR)"), rather than all eleven, some of which would show nothing. It reloads with a «اعرض» / "Show" button, an Inertia visit keeping the scroll, rather than on change (a select that navigates on change is WCAG 3.2.2's failure); the hint says packages are priced and paid in SAR and another currency is approximate. No cookie.
  - **The comparison** is a `<table>` from `md` (768 px) with a hidden caption, the packages' names as `th scope="col"`, a price row and one row per feature as `th scope="row"`; below `md`, where three columns don't fit at 320 px, a list with a card per package holding the same lines. Only one is displayed at a width.
  - **How to get a package now** follows the Package tab's steps, addressed to the couple: design and preview for free; ask for it from the «الباقة» tab with «اطلب هذه الباقة», a WhatsApp message or email with the package's name and the invitation's link; we reply with how to pay; once paid we activate it, it shows in the tab and the invitation can be published. Then that there is no online payment yet and each package is activated by hand, that an upgrade costs the difference, and the Package tab's own refund sentence (the refunds page is PR 9's, so it isn't linked). No turnaround. In English the dashboard's Arabic names are kept in `<bdi lang="ar">` (they reordered the guillemets around them at 320 px) with "The dashboard is in Arabic for now". While sign-up is closed and the visitor is signed out, the closed-beta sentence is shown too.
  - **The call to action** is «ابدأ مجاناً، وادفع عند النشر» / "Start free, pay when you publish" (`/start?from=pricing`), «اطلب الانضمام» / "Ask to join" for `asks_to_join`, «أنشئ دعوة» for a customer and «لوحة التحكم» for an administrator, as on the landing page (`landing::Visitor`, now shared).
  - **The landing page's prices** are a section after its designs: each package's name, price (with the account's approximate currency for a signed-in visitor, no query read), its designs and period lines, and «قارن الباقات» / "Compare the packages" to the pricing page. The gallery's lead, which says some features depend on the package, links there too; the demo's bar is unchanged, to keep its height. The header's «الأسعار» / "Pricing" is marked `aria-current` on the page.
  - **No package on sale:** the page says «لا باقات معروضة الآن. يبقى التصميم والمعاينة مجانيين.» / "No packages are on sale right now. Designing and previewing stay free." with the steps and the call to action still shown, and the landing page leaves its prices section out.
  - **Tests** (`tests/pricing.rs`): each language's component, `lang`, `dir`, title, canonical and alternates, names, prices and limits; the currencies offered, the fixed four then one the operator set; `?currency=QAR` in both languages and BHD to one decimal with the canonical without the query; unknown, empty, `SAR` and `USD` showing SAR alone; an operator rate shown, then gone after 31 days; a signed-in account's currency, overridden by the query, and one without a rate; the pricing and landing pages' prices and limits equal to the Package tab's for the same account; a package not on sale left out, and none on sale; the landing page's prices; asking to join while sign-up is closed; not at an invitation's host; `money::price` in both languages with and without a currency, and KWD to one decimal. `tests/templates.rs`'s seeded invitation leaves no word on pricing or the landing page either.
  - **The browser check** ran on a scratch database with the seeded packages, the four fixed rates and EGP and SDG set, at 320, 390 and 1280 px: pricing in Arabic and English in SAR, QAR, EGP and SDG and the landing page in both languages, each with the right `lang` and `dir`, no element outside the viewport or overflowing its box, every control at least 44 px, a focus ring on each stop reached by Tab, the table (3 column and 9 row headers, its caption) at 1280 and the list at 320 and 390, and the served head right. A first run found the English page 68 px too wide at 320 (the select's longest option widening the grid's track) and the reordered Arabic names; both were fixed. Choosing Qatari riyal and «Show» reloaded with `?currency=QAR` and kept the canonical; the header's link from the landing page reached `/pricing` by a client-side visit with its title and canonical. Signed in with EGP, the pricing page's price and lines for each package were identical to the Package tab's, and the landing page's prices matched. With no package on sale, the note and no landing section.

### Starting: one door for every call to action

- **`GET /start?from={page}&theme={theme}`** (`marketing::starts::show`), at the platform's host, is where every call to action leads. It is public, `nofollow` from the links, and disallowed in `robots.txt`.
  - `from` names the page the call to action was on; it is checked against the marketing pages' names, and dropped if it is none of them, when PR 10 counts starts (until then it is carried in the links and not read). `theme` must exist, or it is dropped.
  - It counts a `start` (below), then redirects:

    | Visitor | Goes to |
    | --- | --- |
    | Signed in, a customer | `/dashboard/invitations/create?theme=…` |
    | Signed in, an administrator | `/dashboard`, since administrators can't create invitations |
    | Signed out, sign-up open | the create page, which `Authenticate` turns into the sign-in page with the create page kept as the intended address (`authentication.md`, Redirecting guests); the sign-in page offers sign-up, and signing up and verifying in that browser return to it |
    | Signed out, sign-up closed (`REGISTRATION_OPEN=false`) | the landing page's join section, in the page's language, «اطلب الانضمام» / "Ask to join" |

- So the site can go live before sign-up opens, and no page links to `/register` while it is closed. `/start` sets no session key of its own: the intended address is the framework's, through `Authenticate`.

### Help and contact (P9-4, MKT-3)

- **`/help`** has the FAQ and, below it, how to reach the platform.
- **The FAQ** is written from what the app does: what an invitation is and how guests open it, languages, how long it stays up, what each package includes, changing details after sharing, the subdomain, how paying works now, refunds, guests' privacy and the wishes' moderation, and what happens after the wedding. Each answer comes from the README, so they can't promise what the app doesn't do. The owner approves the text.
- **Contact:** a WhatsApp link (`https://wa.me/{number}`) and an email address, from `SUPPORT_WHATSAPP` and `SUPPORT_EMAIL` in a `Support` section of `src/config/services.rs`, added with asking for a package (PR 4). The landing page's join section uses the same.
  - At least one is required in production: `deploy/production.env.example` and the README say so, and the app logs a warning at startup with `APP_ENV=production` and neither set.
  - With one unset, its line isn't shown. With both unset, the contact and join sections say «سنضيف وسيلة التواصل قريباً» / "Contact details are coming soon", and the closed-sign-up call to action still lands there.
  - There is no contact form, so nothing is stored and there is nothing to spam.

### Legal pages (P9-5, MKT-4)

- **`/terms`, `/privacy` and `/refunds`** share one `Marketing/Legal.vue`. Their text is server data, `resources/legal/{terms,privacy,refunds}.json`, `{ ar, en }` lists of headings and paragraphs with a version date, read by `marketing::legal::show` and by `legal:check`. No Markdown library.
- **The text is the owner's.** This phase writes the sections and marks every sentence the owner must supply or approve with «[للمالك]» / "[owner]":
  - **Terms:** who runs the platform, the account, what may be published, the package bought once per invitation, the period, ending an account, liability, changes, the governing law.
  - **Privacy:** what is collected from customers (name, email, password, invitation details, photo) and from guests (name, wish, attachments); the session cookie every page sets, and that it is the only cookie; the fonts loaded from Google Fonts, which see the visitor's address; who sees what, where it is kept (the server and the R2 bucket), how long, deleting an account, the conversion counts below and that they hold no personal data, and contact.
  - **Refunds:** the README's rule: a refund in full within 7 days of activation if the invitation was never published, otherwise at the operator's discretion; an upgrade's payments refunded by the same rule, each on its own; a refund unpublishes the invitation and deletes nothing; how to ask.
- **While a marker remains,** the page is `noindex`, left out of the sitemap, and shows «مسودة: لم يُعتمد هذا النص بعد» / "Draft: this text is not yet approved" at the top.
- **`legal:check`** fails while any marker remains. CI runs it on pull requests into `main`, and `deploy/forge-deploy.sh` runs it before migrating, so placeholders can't be released.
- The sign-up form links to the terms and privacy policy.

### Search and link previews (P9-6, MKT-6)

- **The head is drawn on the server** with `laravel::head` (`head.md`), since crawlers and link previews read it before JavaScript runs. The landing page's pull request (PR 6) brings the title, description, `canonical()` and the alternates; search and counts (PR 10) the rest:
  - a title and description per page and language;
  - `canonical()` for the page's own address, without its query;
  - `alternate("ar", …)`, `alternate("en", …)` and `x-default`, from `Lang::path`;
  - Open Graph tags with `og:locale` per language and one site picture, `public/og.jpg`, drawn once from an SVG kept in the repo with the platform's fonts; a demo uses its theme's card;
  - structured data with `head::schema`: `Organization` and `WebSite` on the landing page, one `Product` per package with its `Offer` in SAR (`money::sar_decimal`) on pricing, and `Faq` on help.
- **Indexing:** the marketing pages are indexable, the legal ones once approved; the root view keeps `noindex, nofollow` for every other platform page (sign-in, the dashboard, errors). Invitations are unchanged.
- **`/sitemap.xml`** lists every indexable marketing page in both languages with their `xhtml:link` alternates, the demos included. It is built in Rust and returned as text with `content-type: application/xml` (`responses.md`, Status codes and headers), since views are `.html` templates. **`/robots.txt`**, at the platform's host only, allows the marketing pages, disallows `/start`, `/dashboard`, `/account`, `/admin` and the auth pages, and names the sitemap.
- **No session for files:** `robots.txt`, `sitemap.xml` and `card.jpg` skip the `web` group's `StartSession` with `without_middleware` (`middleware.md`, Excluding middleware), so a crawler fetching them makes no session row.
- **No server-side rendering.** The page body is drawn in the browser as today; Google renders it, and the head carries what other crawlers and previews read. Inertia's SSR (`inertia.md`, Server-side rendering) would add a Node process in production; it is a decision for later if Search Console shows pages left unindexed.
- **Reserved subdomains:** `RESERVED` gains `pricing`, `support`, `demo`, `templates`, `terms`, `privacy`, `pay`, `checkout` and `en` (`help` is already kept), so no invitation's address can pass for a platform page. It only refuses new slugs; before merging, production is checked for an invitation already using one, and none may be renamed by the change.

### Conversion counts (P9-6, MKT-6)

- **Kept by the app, with no additional cookie and nothing about the person:** a `site_counts` table of daily totals, one row per day, event, page, language and source, incremented in one statement.
  - `view`: a marketing page served, counted by its handler on a full page load or an Inertia visit, not on a partial reload or a prefetch.
  - `start`: a call to action followed, counted by `/start` with its `from`.
  - `publish`: an invitation published for the first time, counted by `publication::store` when it moves from draft, since no column records it. Its page and language are empty.
  - The source is `utm_source` if the address has one, otherwise the referring site's host, normalised: lower case, without `www.`, only letters, digits, `.`, `-` and `_`, at most 64 characters. The platform's own host is blank, and any invitation's host, subdomain or own domain, is `invitation`. Past 100 sources in a day, new ones count as `other`. Never a full referrer, IP address or user agent.
  - **Robots** aren't counted: `site_count::is_robot` matches an empty user agent and one containing `bot`, `crawl`, `spider`, `slurp`, `preview`, `facebookexternalhit` or `whatsapp`, so link previews in chats don't count as visits.
  - A count that fails is logged and swallowed: it never fails the page or the redirect.
- **The rest of the funnel** is read from what already exists: accounts made, emails verified, invitations created and with a package, by day.
- **`site:stats --days=30`** prints the funnel by day and the views by page, language and source, until the administration's numbers in Phase 10 (ADM-5).
- No third-party script. Adding one (Plausible, Cloudflare Web Analytics) would be a decision, a change to the privacy policy and its own pull request.

## Database changes

| Migration | Change |
| --- | --- |
| `create_site_counts_table` | `site_counts`: `day`, `event`, `page`, `lang`, `source` (empty, not null, so the unique index holds), `count`; a unique index over the first five |

It only adds a table, so the previous release still runs on the migrated database, and rolling back loses only counts. The identity, the dashboard's tabs and asking for a package change no table.

## Routes

The dashboard, under `/dashboard/invitations/{invitation}`, each behind `InvitationPolicy`:

| Route | Handler |
| --- | --- |
| `GET /` | `dashboard::invitations::show`, redirecting bare links to the tab the state calls for (was `wishes::index`); actions never redirect here |
| `GET /overview` | `dashboard::overviews::show` (new) |
| `GET /wishes` | `dashboard::wishes::index` (moved from `/`) |
| `GET /package` | `dashboard::packages::show` (new) |
| `GET /settings` | `dashboard::settings::show` (new) |

`/edit`, `/rsvps` and every action route stay where they are. `GET /dashboard` no longer redirects to a lone invitation.

The marketing site, at the platform's host, each also under `/en`:

| Route | Handler |
| --- | --- |
| `GET /` | `marketing::landing::show` (replaces `home::show`; with `PLATFORM_HOME_INVITATION` set, `/` still redirects) |
| `GET /templates` | `marketing::templates::index` |
| `GET /templates/{theme}` | `marketing::templates::show`, the demo |
| `GET /pricing` | `marketing::pricing::show` |
| `GET /help` | `marketing::help::show` |
| `GET /terms`, `/privacy`, `/refunds` | `marketing::legal::show` |

Once, without a language, at the platform's host:

- `GET /start`: `marketing::starts::show`.
- `GET /templates/{theme}/card.jpg`: `marketing::template_cards::show`, without a session.
- `GET /sitemap.xml`, `GET /robots.txt`: `marketing::sitemap::show`, `marketing::robots::show`, without a session.
- `GET /dashboard/invitations/create` takes `?theme=`.

## Affected files

| File | Change |
| --- | --- |
| `src/routes/web.rs` | The dashboard's tabs; the marketing routes, twice; `/`; `/start` and the files |
| `resources/css/app.css` | The `ui` tokens; the theme-facing tokens unchanged |
| `resources/js/platform/` (`Wordmark.vue`, `Button.vue`, `Field.vue`, `Notice.vue`, `Badge.vue`, `Card.vue`, `EmptyState.vue`; `Tabs.vue` in PR 3), `BilingualInput.vue` moved from `resources/js/components/` | New: the platform's components |
| `resources/js/pages/Closed.vue` | The `ui` tokens |
| `resources/js/layouts/AdminLayout.vue` → `PlatformLayout.vue`, `resources/js/layouts/InvitationLayout.vue` | The shell; the invitation's header and tabs |
| `resources/js/pages/` (`Login.vue`, `Register.vue`, `VerifyEmail.vue`, `ForgotPassword.vue`, `ResetPassword.vue`, `ResetLinkExpired.vue`, `Error.vue`, `Account.vue`, `Admin/Home.vue`, `Dashboard/` and its `builder/` and `lifecycle/`), `resources/js/pages/Invitation.vue` (the owner's bar only) | Moved to the platform's tokens and components |
| `resources/js/pages/Dashboard/` (`Overview.vue`, `Package.vue`, `Settings.vue`) | New: the tabs; `Wishes.vue` keeps only the wishes |
| `resources/js/pages/Dashboard/Invitations.vue`, `resources/js/types.ts` | The cards; `InvitationSummary`'s new fields |
| `src/http/handlers/dashboard/` (`overviews.rs`, `packages.rs`, `settings.rs`, `invitations.rs`, `wishes.rs`, `slugs.rs`, `archive.rs`, `publication.rs`) | New tabs; `show`, its lifecycle rule and `destroy` using the same rule; the list without the lone redirect; each action redirecting straight to its tab |
| `resources/js/pages/Dashboard/CreateInvitation.vue` | The address sentence names the Settings tab |
| `tests/identity.rs` | New: the contrast pairs, the frozen theme tokens, fonts and radii, no theme token in `pages/`, `layouts/` or `platform/` |
| `src/http/lang.rs`, `src/http/mod.rs` | New: the `Lang` extractor and `Lang::path` |
| `src/http/handlers/marketing/` (`landing.rs`, `templates.rs`, `template_cards.rs`, `starts.rs`, `pricing.rs`, `help.rs`, `legal.rs`, `sitemap.rs`, `robots.rs`, `mod.rs`) | New: the pages, with their heads and counts |
| `src/http/handlers/home.rs`, `resources/js/pages/Home.vue` | Removed |
| `src/http/handlers/sessions.rs`, `src/http/handlers/account/mod.rs` | `Redirect::to("/")` |
| `src/http/handlers/dashboard/invitations.rs`, `resources/js/pages/Dashboard/CreateInvitation.vue` | The theme picker and `?theme=` |
| `src/http/handlers/dashboard/publication.rs` | Counts a first publication |
| `src/models/invitation.rs` | `create_for` with a theme |
| `src/models/site_count.rs`, `src/models/mod.rs` | New: the counts, the source rule, `is_robot` |
| `src/support/wedding.rs` | `sample()` |
| `src/support/share_card.rs` | Cards for a theme's demo, in two sizes |
| `src/support/money.rs` | Prices in English; `sar_decimal` |
| `src/support/hosts.rs` | The new reserved subdomains |
| `src/config/services.rs`, `src/app.rs` | `Support`: `SUPPORT_WHATSAPP`, `SUPPORT_EMAIL`, and the startup warning |
| `src/console/site_stats.rs`, `src/console/legal_check.rs`, `src/console/mod.rs` | New: `site:stats`, `legal:check` |
| `resources/legal/{terms,privacy,refunds}.json` | New: the policies' text |
| `resources/views/app.html` | The language and indexing |
| `resources/js/app.ts` | `serverHead: true` |
| `resources/js/layouts/MarketingLayout.vue` | New |
| `resources/js/pages/Marketing/` (`Landing.vue`, `Templates.vue`, `Demo.vue`, `Pricing.vue`, `Help.vue`, `Legal.vue`) | New |
| `resources/js/invitation/useInvitation.ts`, `preview.ts`, `translations.ts`, `resources/js/components/WishForm.vue` | The starting language; `DEMO` and its note |
| `resources/js/packages.ts`, `resources/js/pages/Dashboard/lifecycle/PackagePanel.vue` | `includes` moved and bilingual; the request button and the next step |
| `resources/js/pages/Register.vue` | Links to the terms and privacy policy |
| `public/og.jpg`, `resources/og/marhab.svg` | New: the site's link preview picture |
| `.github/workflows/ci.yml`, `deploy/forge-deploy.sh`, `deploy/production.env.example` | `legal:check`; the support settings; the session cookie's name |
| `tests/marketing.rs`, `tests/dashboard.rs`, `tests/tenancy.rs`, `tests/accounts.rs` and every test that opens `dashboard(&invitation, "/")` | The scenarios below; `Home` becomes `Marketing/Landing`; the invitation's page becomes its tabs |
| `README.md`, `AGENTS.md`, `docs/backlog.md`, this file | The site, its settings and commands |

## Acceptance criteria

- A visitor arriving from a search result can, alone and on a phone: read what the product is, browse every theme, open its demo, compare the packages and their prices, find how to pay, sign up, and land on creating an invitation in the theme they chose, then ask for a package from its page.
- Every marketing page exists in Arabic at its address and in English under `/en`, right-to-left and left-to-right in the HTML served and after client-side visits, with a canonical link and `hreflang` alternates that all answer 200.
- At no point in the pull requests does a page link to one that doesn't exist.
- The gallery lists every theme in `resources/js/themes/`, and a theme added there appears with its demo and card without other changes.
- A demo shows only made-up details, reads no invitation, wish or entitlement, sends and writes nothing, and leaves `wedding-lang` as it was.
- Every call to action goes through `/start`, which counts it and sends customers, administrators and signed-out visitors, with sign-up open or closed, to the right place.
- Prices on the pricing page come from the `packages` table, in SAR, and in English as "99 SAR"; a converted price is shown only under the Phase 5 rules.
- The refund policy states the README's rule; no legal page with a placeholder is indexed or released.
- With `REGISTRATION_OPEN=false`, no page links to sign-up.
- `/sitemap.xml` lists every indexable marketing page in both languages; `/robots.txt` keeps crawlers out of the dashboard and `/start`; every non-marketing platform page stays `noindex`; none of the three files starts a session.
- Views, starts and first publications are counted per day with no additional cookie and nothing identifying a person; a failed count fails nothing; `site:stats` prints the funnel.
- Signing out and deleting an account land on `/`.
- Owies & Israa's invitation and every invitation's page are unchanged, except `Closed.vue`, which moves to the platform's look.
- Every page works at 360px with no horizontal scrolling.
- Every text and control on a platform page meets the measured contrast (4.5:1 for text, 3:1 for a control's boundary and focus), every control is at least 44 px high, and focus is visible; the check runs in CI.
- No theme token, font or radius changes value, and the 20 themes look the same before and after PR 1, in both languages, at 390 and 1280 px.
- Each invitation's dashboard has its six tabs, opens on the one its state calls for, and every panel works as before in its tab; old links to the invitation still arrive, and every action's notice is shown on the tab it returns to.
- `/dashboard` lists every invitation with its picture, day, state, last change and next step.
- A couple can ask for a package from the Package tab, told what happens next, without any claim of automatic payment.

## Test scenarios

Each scenario is a feature test (a request to the app with `app.get`, `app.post` and the rest), a text guard in a Rust test that reads source files (as `tests/themes.rs` does), or a browser check; there is no JavaScript test runner, and none is added.

- Text guard (`tests/identity.rs`): each pair in the table at or above its ratio; the theme-facing colours, fonts and radii at their values; no theme token's class in `pages/`, `layouts/` or `platform/` outside the exemptions; a deliberately weakened pair fails.
- Browser check, before PR 1 merges: the 20 themes before and after, both languages, 390 and 1280 px.
- Feature test: `GET /dashboard/invitations/{invitation}` for a new draft (Design), a draft with details, a published one, an unpublished one and an archived one (Overview), and one past its wedding day, Owies & Israa's fixture included (Guests).
- Feature test: each tab for the owner, another customer (403 or 404, as the policy answers today) and a signed-out visitor; each tab's props hold what its panels need and nothing of another invitation (`tests/tenancy.rs`).
- Feature test: changing the address lands on Settings with the `address` flash; archiving and restoring on Settings, publishing and taking offline on Overview, each with its flash; deleting an invitation lands, with the `invitation` flash, on the other's lifecycle tab when one is left (PRs 3 and 4) and on the list from PR 5.
- Feature test: `/dashboard` with none, one and several invitations: the list, with each card's next step for a draft without details, a published and an archived invitation.
- Feature test: the Package tab's request link names the package and the invitation's address, including one with its own domain; with and without `SUPPORT_WHATSAPP`; with neither contact set, no link and the note; the startup warning in production with neither.
- Feature test: the account page's sections hold the same forms, each still working.
- Feature test: each page in each language: the component, `lang`, `dir`, title, canonical, the alternates and `x-default`; an unknown path under `/en` is a 404.
- Feature test: marketing paths, `/sitemap.xml` and `/robots.txt` at an own domain and at an invitation's subdomain: 404. At `www.`: the permanent redirect to the platform.
- Feature test: the landing page signed in and out, with sign-up open and closed (the closed-beta words and the join section); with `PLATFORM_HOME_INVITATION` set, `/` redirects, `/en` answers, and the landing page's alternates name only `/en`.
- Feature test: signing out and deleting an account redirect to `/`.
- Feature test: the gallery lists every theme with the packages that include it; a theme only in Standard and Premium says so.
- Feature test: a demo for each theme in each language renders `Marketing/Demo` with the sample details. With a distinctive invitation, wish and entitlement seeded, none of their text appears. It sets only the session cookie, and counts one view. An unknown theme is a 404.
- Text guard and browser check: `useInvitation` given a starting language neither reads nor writes `wedding-lang` (the guard reads the source; the browser check opens a demo in English after a real invitation saved `ar`, and `ar` stays saved).
- Feature test: `card.jpg` drawn once and served again from storage, both sizes, the old files removed after a redraw, no session row, and an unknown theme a 404.
- Feature test: `wedding::sample()` passes the wedding's validation, and its day is more than a year away.
- Feature test: pricing in each language, with no currency, with `?currency=QAR`, with an unknown currency, with an operator rate 31 days old, and signed in with an account's currency; a package not on sale isn't listed; one `Product` per package with its decimal SAR price.
- Feature test: `money::price` in English, with and without a converted price, and KWD to one decimal; the Arabic output unchanged for both callers.
- Feature test: `/start` signed in as a customer and as an administrator, and signed out with sign-up open and closed (the join section); an unknown `from` and theme dropped; one `start` counted.
- Feature test: signed out from `/start`: the sign-in page, then sign up, verify, and land on the create page with the theme preselected; `store` starts the invitation in it; an unknown theme falls back to the default.
- Feature test: counts: a page view counted; a partial reload and a prefetch not; user agents with `Googlebot`, `facebookexternalhit` and `WhatsApp`, and an empty one, not counted. Sources from `utm_source`, a referrer with `www.` and upper case, the platform's host (blank), an invitation's subdomain and own domain (`invitation`), cut to 64 characters, and the 101st source of a day (`other`).
- Feature test: a count whose insert fails (the table dropped in the test) still serves the page and the redirect, and logs the error.
- Feature test: a first publication counts one `publish`; publishing again after unpublishing doesn't.
- Feature test: the help page with neither contact set.
- Feature test: `/sitemap.xml`'s content type and entries, without unapproved legal pages; `/robots.txt`'s rules.
- Feature test: a legal page with a marker: `noindex`, the draft note, not in the sitemap. `legal:check` fails while a marker remains and passes once none does.
- Feature test: a new invitation can't take any of the new reserved subdomains.
- Feature test: `site:stats` over days with and without counts.
- Feature test: the isolation tests: no marketing page or demo reads any invitation's data.
- Browser check: keyboard, focus and 200% zoom on the platform's pages; contrast of real component states (hover, focus, disabled, errors).

## Pull requests

1. **Platform identity: tokens, components and shell** (P9-7, M-12): the `ui` tokens and fonts, the components, `BilingualInput` moved, `PlatformLayout` in place of `AdminLayout`, the auth pages, the account, `Error.vue`, `Home.vue` and `Closed.vue` moved onto them with their structure unchanged, and `tests/identity.rs`. Merged only once the 20 themes match their screenshots from before it. Delivers: the identity, proven not to touch an invitation.
2. **The dashboard and the builder in the new look** (P9-7): every page under `Dashboard/`, `builder/` and `lifecycle/`, the owner's bar, `WishMedia`'s inherited tokens on the dashboard, 44 px controls (the dashboard's from P11-7), structure unchanged, merged only once the 20 themes and the owner's bar match their screenshots from before it. Delivers: the whole platform on the identity.
3. **Each invitation's tabs** (P9-8, M-04): `Tabs`, `InvitationLayout`, `invitations::show` and its lifecycle rule, the Overview with its next step, the Package and Settings tabs, `Wishes.vue` reduced to the wishes, every action redirecting straight to its tab, the create page's sentence naming the Settings tab. Delivers: a couple land where their invitation's state needs them.
4. **Asking for a package** (P9-9, M-02): the request button and its next step, the `Support` settings and their startup warning. Released with `SUPPORT_WHATSAPP` or `SUPPORT_EMAIL` set in production. Delivers: a way to ask for a package during the closed beta.
5. **The list of invitations and the account** (P9-10, P9-11, M-05, M-15): the list without the lone redirect, its cards with picture, day, state, last change and next step, the primary «أنشئ دعوة», the account's four sections. Delivers: the dashboard's front door and a readable account page.
6. **Languages, the marketing layout and the landing page** (P9-1, MKT-5, M-01): `Lang` and `Lang::path`, the routes under `/` and `/en`, `MarketingLayout`, `serverHead`, the root view's language and indexing, canonical and alternates, the landing page in the new look with its hero, steps, preview, guests, join section and the closed-beta state, `/start` with the open and closed rule, the redirects after signing out and deleting an account, `Home` removed. Delivers: a public front page that says honestly how to join.
7. **Gallery and live demos** (P9-2): `wedding::sample()`, `Demo.vue`, the gallery and its cards, the create page's theme picker, the landing page's themes and demo picture, the header's link.
8. **Pricing** (P9-3): the comparison, English prices, the visitor's currency, the sentence matching the Package tab, the landing page's prices, the header's link.
9. **Help and legal pages** (P9-4, P9-5): the FAQ, contact, the three policies as JSON with their placeholders and draft state, `legal:check` in CI and the deploy script, the links from sign-up, the landing page's FAQ and the footer's links.
10. **Search, counts and reserved names** (P9-6): structured data, the site picture, the sitemap and `robots.txt` without sessions, `site_counts` with its rules, the `publish` count, `site:stats`, the new reserved subdomains.
11. **Browser check and docs**, in Arabic and English at 320, 390 and 1280 px, with the funnel walked from the landing page to a granted package, the dashboard's tabs for each state, keyboard, focus and 200% zoom on the platform's pages, and the 20 themes against the screenshots taken before PR 1.

Each follows the usual process: a review, the fixes, green CI, then merged into `saas`. PRs 1 to 5 are released to `main` before the marketing pages, each with your approval. What they change outside the dashboard, exactly: the look of `/` (`Home.vue`, until PR 6 replaces it), of sign-in, sign-up, email verification and password reset, and of the error pages; `Closed.vue`, the page guests of an ended invitation see; and the owner's bar, seen only in the couple's private preview. No invitation's page changes. At PR 4's release, `SUPPORT_WHATSAPP` is set in Forge, with the number you give then. The marketing pages are released with your approval, and not before the legal text is approved. At that release, production's `SESSION_COOKIE` is renamed from `owies_israa_session` to `marhab_session`; this signs everyone out once, guests included, who then can't edit a wish sent before. It is an environment change for you to approve at release.

## Decisions to confirm

Approved on 2027-01-01 as below, the revision's rows included.

| Decision | Proposed |
| --- | --- |
| How the language is chosen | In the address: Arabic at `/`, English under `/en`; `hreflang` for both and `x-default` to Arabic; no redirect by the browser's language |
| Page addresses | `/templates`, `/templates/{theme}`, `/pricing`, `/help`, `/terms`, `/privacy`, `/refunds`, and `/start` for every call to action |
| Live demos | Their own page, rendered from each theme on the platform with invented details, sending and storing nothing; not Owies & Israa's invitation |
| Sample details | Invented names (سارة ويوسف / Sara & Yousif), a fixed day well ahead and an invented hall, with no address, map link or photo |
| Buying before Phase 6 | "Start free, pay when you publish": sign up, design, then ask for a package from the invitation's page; the operator grants it with `package:grant`; no turnaround promised |
| Sign-up while the site is live | The site works either way; with sign-up closed its calls to action lead to contact. Opening it stays your decision |
| A theme chosen before sign-up | Kept through sign-up in the same browser; lost if the email is verified in another, where the create page's picker asks again |
| Contact channel | WhatsApp and email, from `SUPPORT_WHATSAPP` and `SUPPORT_EMAIL`, at least one required in production; no contact form |
| Analytics | The app's own daily counts, with no additional cookie, no personal data and no third-party script |
| English prices | "99 SAR (approx. 96 QAR)", with Western digits and currency codes |
| A visitor's currency | SAR, with a select that adds `?currency=`; a signed-in visitor's account currency |
| Legal text | This phase writes the structure, the facts and marked placeholders; you supply or approve the text, ideally with a lawyer; drafts are `noindex`, and `legal:check` blocks release |
| Refund policy | The README's rule: in full within 7 days of activation if never published, otherwise at the operator's discretion |
| Server-side rendering | Not in this phase; the head is server-rendered, and SSR is revisited if pages go unindexed |
| Sign-up and sign-in in English | Not in this phase; they and the dashboard stay Arabic |
| The session cookie's name | Renamed to `marhab_session` at release, signing everyone out once |
| Order of the phase (revision) | The identity and the dashboard first (PRs 1 to 5), then the landing page in the new look and the rest of the site |
| `Closed.vue` (revision) | Decided: it moves to the `ui` tokens in PR 1, as the platform writes it and it fails contrast (3.22:1 for its 20 px English names, 4.39:1 for its sentences); the identity check covers it |
| The invitation's dashboard (revision) | Six tabs: Overview, Design, Guests, RSVP, Package, Settings; the bare address opens Design for a draft without details, Guests after the wedding day, Overview otherwise; actions return straight to their tab |
| A lone invitation (revision) | Decided: `/dashboard` always shows the list. Consequence: a couple with one invitation, Owies & Israa among them, take one more click after signing in, unless a link took them to the invitation itself |
| Asking for a package (revision) | Brought forward from pricing into its own small pull request (PR 4): a WhatsApp or email message with the package and the address, and the next step said; nothing stored, granted by `package:grant`. A request kept as a record waits for Phase 6's orders |
| Releasing the dashboard early, and the support contact (revision) | Decided: PRs 1 to 5 released before the marketing pages, changing the look of the auth and error pages, `Closed.vue` and today's `/`; at PR 4's release `SUPPORT_WHATSAPP` is set in Forge, with the number you give then; the cookie rename stays with the site's release |
| `/start` with sign-up closed (revision) | The landing page's join section, which exists from the landing page's pull request, instead of the help page's contact section, which comes three pull requests later |

Decided by you on 2027-01-01: the platform's look is the audit's Direction A (forest green #20564A, deep green-charcoal text on cream, terracotta for accents), with Tajawal for every platform text and heading, Aref Ruqaa only in the wordmark through `--font-ui-wordmark`, and gold only inside invitation themes. The token values are those in the table (`ui-muted` darkened to #6B635A to pass on every surface it meets), final once `tests/identity.rs` passes. Platform tokens are new `ui-*` names, so the theme tokens, fonts and radii keep their values. The order of phases is 9, then 6, then 9b.

## Risks

- **Pages not indexed without server rendering.** The head, the sitemap and the alternates are in the HTML served; Search Console is checked after release, and SSR is the fallback.
- **A real couple's details on the site.** Demos use only `wedding::sample()`, and a test seeds a real invitation and checks that none of it appears.
- **Placeholder legal text going live.** Drafts aren't indexed and say so, and `legal:check` fails CI into `main` and the deploy.
- **The site promising what the app doesn't do.** The FAQ, the policies and the comparison are written from the README and the `packages` table, not separately, and no turnaround is promised.
- **`PLATFORM_HOME_INVITATION` hiding the landing page.** Production doesn't set it (checked on 2026-12-31: marhab.app's `/` serves the platform's page), and the README says the setting replaces the Arabic landing page. Production also has `REGISTRATION_OPEN=false`, so until it is opened the calls to action lead to contact.
- **No way to buy.** With both contact settings unset, nobody can ask for a package; production requires one and warns at startup.
- **English visitors meeting an Arabic sign-up.** Accepted for this phase, as an Arabic-first product; noted for NFR-3.
- **Inflated or polluted counts.** A named robot rule, normalised and capped sources; they are a guide, not accounting.
- **Crawlers filling the sessions table.** The three files skip the session; the pages still start one, as every web page does.
- **Signing everyone out at release.** The cookie rename is done once, with your approval, at the release that brings the site.
- **A heavy gallery on a phone.** Half-size cards, lazy-loaded and cached; the landing page shows a picture, not a frame.
- **The manual step not scaling.** The request reaches the operator by WhatsApp or email and is granted by hand until Phase 6, which replaces only that button.
- **Restyling the platform changing an invitation.** The theme tokens keep their names and values, a test pins them, platform pages may not use them, and the 20 themes are compared before and after.
- **Moving the dashboard breaking old links and redirects.** The invitation's address stays and redirects to a tab; each action's redirect is tested.
- **A large first pull request.** The restyle is split: PR 1 the tokens, components, shell and the few pages outside the dashboard, PR 2 the dashboard and builder; both change chrome and colours only, with no change of structure or behaviour, so they are reviewed by screenshot.
- **A notice lost on the way to a tab.** Actions redirect straight to their tab; only bare links go through `show`; each action's flash is tested where it lands.
- **Contrast passing in tokens and failing on screen,** where a token is used on the wrong surface. The browser check measures the real component states, hover, focus, disabled and errors included.

## Review of #56

A Fable review of the plan, before any code, found these; the decisions approved stayed as they were, except where the table says.

| Found | Now |
| --- | --- |
| Signing out and deleting an account redirect to `home::show`, which goes; a handler serving two addresses can't be redirected to by name | `Redirect::to("/")`, no marketing handler in `redirect!` or `route()`, every address from `Lang::path`, and tests |
| The landing page in PR 1 linked to pages from later pull requests | PR 1 has a minimal landing page; each later one adds its section and its own link |
| `<html lang dir>` and the head went stale on client-side visits; `serverHead` was off; a demo wrote `wedding-lang` | `MarketingLayout`'s `watchEffect`, `serverHead: true` with `AdminLayout`'s title noted, plain `<a>` for the language switch and demos, and a starting language that neither reads nor writes `wedding-lang` |
| `?from=` on the signed-in create page lost signed-out visitors' counts, and administrators got a 403 | A public `/start` that validates, counts and redirects for each kind of visitor |
| Sources were unbounded and taken as sent | Normalised, capped at 64 characters and 100 a day, the platform blank and invitations' hosts `invitation` |
| The demo reused `Invitation.vue`, its owner's bar and the root view's guest branch | Its own `Marketing/Demo.vue`; `Invitation.vue` and the guest branch untouched; its own bar, title and wish-form note |
| "Reads no row" couldn't be tested as written; an iframe on the landing page was heavy | "Reads no invitation, wish or entitlement", tested by seeding one; a static picture that opens the demo |
| A sample day relative to today redrew every card daily; old cards stayed; no cache version or gallery size | A fixed day, old files deleted, `?v=`, a half-size variant, 404 for an unknown theme; the card is the link-preview design |
| Link-preview fetchers and bots would count as visits; a count could fail a page | A named robot rule with `facebookexternalhit` and `whatsapp`; count errors logged and swallowed |
| With both contact settings unset there was no way to buy | One required in production, documented, warned at startup, and a defined text when neither is set |
| Legal text in TypeScript couldn't be checked by a Rust command, and the check ran nowhere | JSON read by the page and `legal:check`, run in CI into `main` and in the deploy; drafts `noindex` with a note |
| "No cookie" was untrue: every web page sets the session cookie, and Google Fonts sees visitors; the files would create sessions; the cookie is named for one couple | "No additional cookie"; the privacy outline names both; the three files skip `StartSession`; the cookie renamed at release |
| The intended address lives in one browser's session, so the theme is lost when the email is verified elsewhere | Accepted and stated; the create page's picker preselects `?theme=` |
| A `sitemap.xml` view: views are `.html` templates | Built in Rust with the content type |
| Marketing words were free as invitation subdomains | `pricing`, `support`, `demo`, `templates`, `terms`, `privacy`, `pay`, `checkout` and `en` reserved (`help` already was), production checked first |
| `themes::all()` doesn't exist | `themes::library()` |
| One `Product` with an offer per package; no decimal SAR | One `Product` per package; `money::sar_decimal` |
| English prices duplicated `money::sar`; `price`'s callers unnamed | English reuses `sar`; the panel and `currency:rate` pass Arabic |
| With `PLATFORM_HOME_INVITATION` set, whether the pages exist, and alternates pointing at a redirect | The routes stay and `/` alone redirects; the landing page's alternates and `x-default` name `/en` |
| The WhatsApp message wrote `{slug}.marhab.app`, wrong for an own domain | `Hosts::invitation_url` |
| "Usually within a day" promised a turnaround nobody had agreed | Dropped |
| Administrators' calls to action | `/start` sends them to the dashboard |
| No funnel step for publishing, and no column to read it from | A `publish` count on the first publication |
| The backlog didn't say MKT-5 leaves sign-in, sign-up and the dashboard Arabic | Said in the backlog's plan line |
| Missing tests: own domains and `www`, the demo's cookie and count, a failing count, sources, the card's unknown theme, a saved `wedding-lang` | In the test scenarios |

## Revision of 2027-01-01

The [UX and identity audit](../audits/2027-01-ux-audit.md) of the live product was folded in at the owner's choice: the identity and the dashboard's structure come first, and the landing page is built in the new look. The approved decisions stand, except:

| Changed | Why |
| --- | --- |
| Five pull requests before the site: the identity in two, each invitation's tabs, asking for a package, the list and account | Audit §2 and §4 PR 1 and 2, M-12, M-04, M-05, M-15; a site in the old look would be redone |
| The landing page says the platform is in a closed beta and asks to join while sign-up is closed | Audit M-01: an honest invitation-only state |
| `/start` with sign-up closed goes to the landing page's join section | The help page comes three pull requests after the landing page, and no page links to one that doesn't exist |
| The request button moved from pricing into its own pull request, with the next step said | Audit M-02: a clearly labelled request path, available before the site |
| The `Support` settings come with the request button | They are needed there first |
| Requirements UX-1, UX-2 and PAY-12 added | The audit's findings in the product requirements |

A review of the revision (#70) then found: actions sent through `show` would lose their flash; the identity check missed `BilingualInput`, `WishMedia`, the wordmark's font and the fonts and radii; `ui-muted` failed on `ui-primary-wash` (4.40:1) and the notice, badge, danger and focus pairs were unlisted; `Closed.vue` fails contrast; PR 1 was too large; the theme comparison came only at the end; "no public page" was loose; the request button and its production setting deserved their own pull request; and the cost of always listing was unstated. Each is fixed above.

The audit's guided builder and guest journey are [Phase 9b](phase-9b.md); its checkout states are Phase 6's.

