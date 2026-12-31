# Phase 9 plan: marketing site

Status: approved on 2026-12-31, with the decisions as revised after its review (see [Review of #56](#review-of-56)). Covers backlog items P9-1 to P9-6 and requirements MKT-1 to MKT-6. The owner approved planning Phase 9 ahead of Phase 6; it is built after Phases 7 and 8.

The goal is that a visitor can find the product, understand it and buy it without help. The site is a few public pages at the platform's host, `marhab.app`, in Arabic and English:
- **Show:** a landing page, a gallery of the 20 themes, and a live demo of each one with made-up details.
- **Sell:** a pricing page comparing the three packages, help with a FAQ and contact details, and the terms, privacy and refund policies.
- **Be found and measured:** search tags, a sitemap and conversion counts kept by the app itself, with no third-party script.

There is no checkout yet: that is Phase 6, and its provider isn't chosen. So "buy" here means: sign up, design the invitation for free, then ask for a package, which the operator activates with `package:grant` after a payment made another way, as Phase 5 left it. The pages are written so that only the last step changes when checkout arrives.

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

There is no sitemap, `robots.txt`, canonical link, analytics or contact address anywhere in the app.

## Design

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
- **The head is the server's.** `createInertiaApp` gets `serverHead: true` (`head.md`, In Inertia pages), so the server's title and tags follow client-side visits. `AdminLayout`'s `<Head><title>` stays, and overrides the title after hydration on the dashboard's pages as today; marketing pages set no `<Head>` title.
- **A `MarketingLayout.vue`** holds the header (name, the sections that exist, the language link, and Sign in or Dashboard), the footer (the legal pages and contact, once they exist) and the `dir`. Its text and each page's are in the page, in `{ ar, en }` objects, as the themes' translations are. No i18n library.
- **`Home.vue` goes**; the landing page takes `/`, with the dashboard link for a signed-in visitor, as Phase 1 promised.
- **With `PLATFORM_HOME_INVITATION` set** (not in production), the marketing routes are still registered and `/` alone redirects. The Arabic landing page then has no address, so it is left out of the sitemap, and the landing page's alternates name only `/en`, which is also its `x-default`: `hreflang` must point at pages that answer 200. Every other page keeps `x-default` on its Arabic address.
- Sign-up, sign-in and the dashboard stay Arabic in this phase (see [Decisions](#decisions-to-confirm)).

### Landing page (P9-1, MKT-1)

- **PR 1's landing page** is the hero (the name, one sentence and the call to action), how it works in three steps (choose a design, write your details, share one link on WhatsApp), and what guests can do. It needs only the contact settings and the call-to-action rule below.
- **Each later pull request adds its own section and link:** six themes and a static picture of a demo that opens it (PR 2), the packages' prices (PR 3), the FAQ's first questions and the footer's legal links (PR 4). No page links to one that doesn't exist yet.
- No iframe, and no customer quotes or counts until there are real ones.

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

### Pricing (P9-3, MKT-2)

- **One table** comparing the packages sold now, from `Package::on_sale()`, with the rows the dashboard's `includes` already writes: themes, palette and font, music, guests' attachments, wishes, how long it stays up. RSVPs and storage are shown only once Phases 7 and 8 enforce them. `includes` moves from `Dashboard/packages.ts` to `resources/js/packages.ts` and learns English.
- **Prices in English.** `money::price` takes the language; its two callers, the package panel and `currency:rate`, pass Arabic. Arabic is unchanged («99 ر.س (تقريباً 96 ر.ق)»). English reuses `money::sar` for "99 SAR" and adds "(approx. 96 QAR)" with the currency's `code`. `money.rs` stays the only code that turns halalas into text, and gains `sar_decimal` ("99.00") for structured data.
- **The visitor's currency:** SAR alone by default. A select under the table offers the shown currencies and reloads with `?currency=QAR`; a signed-in visitor starts with their account's currency. The canonical link leaves the query out. No cookie is added.
- **The call to action, until Phase 6:** **ابدأ مجاناً، وادفع عند النشر** / **Start free, pay when you publish**. Under the table it says how buying works now: design and preview for free, then ask for a package from the invitation's page, pay by the means the reply gives, and the platform activates it. No turnaround is promised.
- **In the dashboard**, the package panel gains a **اطلب هذه الباقة** button under each package: a WhatsApp link with the message filled in from `Hosts::invitation_url` («أرغب في باقة مميّزة لدعوة https://…»), so an invitation with a domain of its own is named by it, and the email address beside it. The operator then grants it with `package:grant` as today.
- **When checkout arrives (Phase 6),** the panel's button becomes the checkout and the sentence under the pricing table changes. The pages, the table and `/start` stay as they are.

### Starting: one door for every call to action

- **`GET /start?from={page}&theme={theme}`** (`marketing::starts::show`), at the platform's host, is where every call to action leads. It is public, `nofollow` from the links, and disallowed in `robots.txt`.
  - `from` must be one of the marketing pages' names, or it is dropped; `theme` must exist, or it is dropped.
  - It counts a `start` (below), then redirects:

    | Visitor | Goes to |
    | --- | --- |
    | Signed in, a customer | `/dashboard/invitations/create?theme=…` |
    | Signed in, an administrator | `/dashboard`, since administrators can't create invitations |
    | Signed out, sign-up open | the create page, which `Authenticate` turns into the sign-in page with the create page kept as the intended address (`authentication.md`, Redirecting guests); the sign-in page offers sign-up, and signing up and verifying in that browser return to it |
    | Signed out, sign-up closed (`REGISTRATION_OPEN=false`) | the help page's contact section, «سجّل اهتمامك» / "Ask to join" |

- So the site can go live before sign-up opens, and no page links to `/register` while it is closed. `/start` sets no session key of its own: the intended address is the framework's, through `Authenticate`.

### Help and contact (P9-4, MKT-3)

- **`/help`** has the FAQ and, below it, how to reach the platform.
- **The FAQ** is written from what the app does: what an invitation is and how guests open it, languages, how long it stays up, what each package includes, changing details after sharing, the subdomain, how paying works now, refunds, guests' privacy and the wishes' moderation, and what happens after the wedding. Each answer comes from the README, so they can't promise what the app doesn't do. The owner approves the text.
- **Contact:** a WhatsApp link (`https://wa.me/{number}`) and an email address, from `SUPPORT_WHATSAPP` and `SUPPORT_EMAIL` in a `Support` section of `src/config/services.rs`, added in PR 1.
  - At least one is required in production: `deploy/production.env.example` and the README say so, and the app logs a warning at startup with `APP_ENV=production` and neither set.
  - With one unset, its line isn't shown. With both unset, the contact section says «سنضيف وسيلة التواصل قريباً» / "Contact details are coming soon", and the closed-sign-up call to action still lands there.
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

- **The head is drawn on the server** with `laravel::head` (`head.md`), since crawlers and link previews read it before JavaScript runs. PR 1 brings the title, description, `canonical()` and the alternates; PR 5 the rest:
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

It only adds a table, so the previous release still runs on the migrated database, and rolling back loses only counts.

## Routes

At the platform's host, each also under `/en`:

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
| `src/routes/web.rs` | The marketing routes, twice; `/`; `/start` and the files |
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
| `resources/js/packages.ts`, `resources/js/pages/Dashboard/lifecycle/PackagePanel.vue` | `includes` moved and bilingual; the request button |
| `resources/js/pages/Register.vue` | Links to the terms and privacy policy |
| `public/og.jpg`, `resources/og/marhab.svg` | New: the site's link preview picture |
| `.github/workflows/ci.yml`, `deploy/forge-deploy.sh`, `deploy/production.env.example` | `legal:check`; the support settings; the session cookie's name |
| `tests/marketing.rs`, `tests/dashboard.rs`, `tests/tenancy.rs`, `tests/accounts.rs` | The scenarios below; `Home` becomes `Marketing/Landing` |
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
- Owies & Israa's invitation and every invitation's page are unchanged.
- Every page works at 360px with no horizontal scrolling.

## Test scenarios

- Each page in each language: the component, `lang`, `dir`, title, canonical, the alternates and `x-default`; an unknown path under `/en` is a 404.
- Marketing paths, `/sitemap.xml` and `/robots.txt` at an own domain and at an invitation's subdomain: 404. At `www.`: the permanent redirect to the platform.
- The landing page signed in and out; with `PLATFORM_HOME_INVITATION` set, `/` redirects, `/en` answers, and the landing page's alternates name only `/en`.
- Signing out and deleting an account redirect to `/`.
- The gallery lists every theme with the packages that include it; a theme only in Standard and Premium says so.
- A demo for each theme in each language renders `Marketing/Demo` with the sample details. With a distinctive invitation, wish and entitlement seeded, none of their text appears. It sets only the session cookie, and counts one view. An unknown theme is a 404.
- A demo opened in English after a real invitation saved `wedding-lang=ar` (component test of `useInvitation`): it starts in English and leaves `ar` saved.
- `card.jpg`: drawn once and served again from storage, both sizes, the old files removed after a redraw, no session row, and an unknown theme a 404.
- `wedding::sample()` passes the wedding's validation, and its day is more than a year away.
- Pricing in each language, with no currency, with `?currency=QAR`, with an unknown currency, with an operator rate 31 days old, and signed in with an account's currency; a package not on sale isn't listed; one `Product` per package with its decimal SAR price.
- `money::price` in English, with and without a converted price, and KWD to one decimal; the Arabic output unchanged for both callers.
- `/start` signed in as a customer and as an administrator, and signed out with sign-up open and closed; an unknown `from` and theme dropped; one `start` counted.
- Signed out from `/start`: the sign-in page, then sign up, verify, and land on the create page with the theme preselected; `store` starts the invitation in it; an unknown theme falls back to the default.
- Counts: a page view counted; a partial reload and a prefetch not; user agents with `Googlebot`, `facebookexternalhit` and `WhatsApp`, and an empty one, not counted. Sources from `utm_source`, a referrer with `www.` and upper case, the platform's host (blank), an invitation's subdomain and own domain (`invitation`), cut to 64 characters, and the 101st source of a day (`other`).
- A count whose insert fails (the table dropped in the test) still serves the page and the redirect, and logs the error.
- A first publication counts one `publish`; publishing again after unpublishing doesn't.
- The package panel's request link names the invitation's address, including one with its own domain; with and without `SUPPORT_WHATSAPP`; the help page with neither contact set; the startup warning in production with neither.
- `/sitemap.xml`'s content type and entries, without unapproved legal pages; `/robots.txt`'s rules.
- A legal page with a marker: `noindex`, the draft note, not in the sitemap. `legal:check` fails while a marker remains and passes once none does.
- A new invitation can't take any of the new reserved subdomains.
- `site:stats` over days with and without counts.
- The isolation tests: no marketing page or demo reads any invitation's data.

## Pull requests

1. **Languages, the layout and a first landing page** (P9-1, MKT-5): `Lang` and `Lang::path`, the routes under `/` and `/en`, `MarketingLayout`, `serverHead`, the root view's language and indexing, canonical and alternates, the landing page's hero, steps and call to action, `/start` with the open and closed rule, the `Support` settings and their warning, the redirects after signing out and deleting an account, `Home` removed.
2. **Gallery and live demos** (P9-2): `wedding::sample()`, `Demo.vue`, the gallery and its cards, the create page's theme picker, the landing page's themes and demo picture, the header's link.
3. **Pricing** (P9-3): the comparison, English prices, the visitor's currency, the package panel's request button, the landing page's prices, the header's link.
4. **Help and legal pages** (P9-4, P9-5): the FAQ, contact, the three policies as JSON with their placeholders and draft state, `legal:check` in CI and the deploy script, the links from sign-up, the landing page's FAQ and the footer's links.
5. **Search, counts and reserved names** (P9-6): structured data, the site picture, the sitemap and `robots.txt` without sessions, `site_counts` with its rules, the `publish` count, `site:stats`, the new reserved subdomains.
6. **Browser check and docs**, in Arabic and English at 320, 390 and 1280 px, with the funnel walked from the landing page to a granted package.

Each follows the usual process: a review, the fixes, green CI, then merged into `saas`. It is released to `main` with your approval, and not before the legal text is approved. At that release, production's `SESSION_COOKIE` is renamed from `owies_israa_session` to `marhab_session`; this signs everyone out once, guests included, who then can't edit a wish sent before. It is an environment change for you to approve at release.

## Decisions to confirm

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
