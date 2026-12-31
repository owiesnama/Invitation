# Phase 9 plan: marketing site

Status: proposed on 2026-12-31; awaiting approval. Covers backlog items P9-1 to P9-6 and requirements MKT-1 to MKT-6.

The goal is that a visitor can find the product, understand it and buy it without help. The site is a few public pages at the platform's host, `marhab.app`, in Arabic and English:
- **Show:** a landing page, a gallery of the 20 themes, and a live demo of each one with made-up details.
- **Sell:** a pricing page comparing the three packages, help with a FAQ and contact details, and the terms, privacy and refund policies.
- **Be found and measured:** search tags, a sitemap and conversion counts kept by the app itself, with no third-party script.

There is no checkout yet: that is Phase 6, and its provider isn't chosen. So "buy" here means: sign up, design the invitation for free, then ask for a package, which the operator activates with `package:grant` after a payment made another way, as Phase 5 left it. The pages are written so that only the last step changes when checkout arrives.

## What exists today

| Today | Where |
| --- | --- |
| `/` at the platform's host shows `Home.vue`: the name Marhab, one Arabic sentence, and a sign-in or dashboard link. With `PLATFORM_HOME_INVITATION` set, `/` redirects to that invitation | `src/routes/web.rs`, `src/http/handlers/home.rs`, `resources/js/pages/Home.vue` |
| Every page but an invitation's is served `noindex, nofollow`, and the root view always says `lang="ar" dir="rtl"` | `resources/views/app.html` |
| Platform pages and the dashboard are in Arabic only (`AdminLayout`). An invitation switches language in the browser and remembers it in `localStorage` | `resources/js/layouts/AdminLayout.vue`, `resources/js/invitation/useInvitation.ts` |
| 20 themes, found from their folders, each with a bilingual name, description, swatches and an `og.svg` share card | `resources/js/themes/`, `src/support/themes.rs`, `src/support/share_card.rs` |
| The owner's preview renders an invitation in any theme with the wish form shown but sending nothing (`previewing`) | `src/http/handlers/dashboard/preview.rs`, `invitation::render`, `resources/js/invitation/preview.ts` |
| `wedding::placeholder()` gives new invitations placeholder details ("Groom's name") | `src/support/wedding.rs` |
| Three packages in the `packages` table, priced in SAR halalas; `Package::on_sale()` lists them; the dashboard shows what each includes (`includes`) | `src/models/package.rs`, `resources/js/pages/Dashboard/packages.ts` |
| `money::price` writes a price in Arabic only, with an approximation in the account's currency; `ExchangeRate::current` hides an operator-set rate after 30 days | `src/support/money.rs`, `src/models/exchange_rate.rs` |
| Sign-up is closed in production (`REGISTRATION_OPEN`, default false); the sign-up page is Arabic; signing in and verifying the email return to the page asked for (`Redirect::intended`) | `src/config/services.rs`, `resources/js/pages/Register.vue`, `sessions.rs`, `email_verification_link.rs` |
| The package panel lists the packages and says the platform activates them for now; the refund rule is written in the README | `resources/js/pages/Dashboard/lifecycle/PackagePanel.vue`, `README.md` (Packages) |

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

- **The language is in the address.** Arabic, the first language, has no prefix; English is under `/en`. Each language then has its own address to index, link and share, which a cookie or `?lang=` can't give.
  - The routes are registered once in a `marketing` function in `web.rs` and called twice, the second time inside `.prefix("/en")` (`routing.md`, Route groups).
  - A `Lang` extractor (`src/http/lang.rs`) reads the prefix from the request path, so handlers take `lang: Lang` and nothing else decides it.
  - Nothing redirects by `Accept-Language`: crawlers would only ever see one language. A visitor switches with a link in the header to the same page in the other language.
- **The root view gets the language** with `with_view_data("lang", …)`, so `<html lang dir>` are right in the HTML a crawler reads, not only after JavaScript. Pages without it stay `ar`/`rtl`.
- **A `MarketingLayout.vue`** holds the header (name, Templates, Pricing, Help, the language link, and Sign in or Dashboard), the footer (the legal pages and contact) and the `dir`. Its text and each page's are in the page, in `{ ar, en }` objects, as the themes' translations are. No i18n library.
- **`Home.vue` goes**; the landing page takes `/`. It keeps the dashboard link for a signed-in visitor, as Phase 1 promised. `PLATFORM_HOME_INVITATION` keeps working where it is set; production must not set it once the site is live (see [Risks](#risks)).
- Sign-up, sign-in and the dashboard stay Arabic in this phase (see [Decisions](#decisions-to-confirm)).

### Landing page (P9-1, MKT-1)

- What it is, in one screen: the name, one sentence, a phone-sized live demo in a frame, and two buttons, **ابدأ تصميم دعوتك** / **Design your invitation** and **تصفّح التصاميم** / **Browse designs**.
- Below: how it works in three steps (choose a design, write your details, share one link on WhatsApp), what guests can do (read in Arabic or English, find the venue, leave a wish with a photo, voice note or video), six themes from the gallery, the three packages' prices with a link to pricing, and the FAQ's first questions.
- No customer quotes or counts until there are real ones.

### Gallery and live demos (P9-2, MKT-1)

- **The gallery** lists every theme from `themes::all()`, so a new theme appears by itself. Each card shows its name and description in the page's language, its swatches, a picture, and which packages include it (Basic's eight, or all three), read from `Package::on_sale()`.
- **The picture** is the theme's share card drawn with the sample details, at `/templates/{theme}/card.jpg`. `ShareCard` gains a way to draw one for a theme without an invitation, stored under `share-cards/demos/` and redrawn when its fingerprint changes, as invitations' are. They are lazy-loaded, so the gallery stays light on a phone (NFR-5).
- **A demo** is the invitation's own page, `Invitation.vue`, rendered at the platform's host from the theme and the sample details, with no invitation row:
  - `invitation.rs` gains `demo(theme, lang)`, which fills the same `InvitationPage` with the sample details, the theme's default look, no photo, the first music piece, every attachment kind, and three made-up approved wishes. Nothing is read from or written to the database.
  - It is `previewing`, so the wish form is shown and sends nothing, and says so.
  - A `demo` prop shows a bar over it, in the page's language: «تصميم تجريبي بتفاصيل افتراضية» / "A demo with made-up details", a link back to the gallery, and **استخدم هذا التصميم** / **Use this design**.
  - The theme opens in the page's language: the page passes it, and `useInvitation` takes it as its starting language instead of `ar`.
  - An unknown theme is a 404.
  - The root view uses the marketing head for it, not the couple's link preview block.
- **The sample details** are `wedding::sample()`, beside `placeholder()`: invented names (سارة ويوسف / Sara & Yousif), families, wording, a day three months ahead, a two-item agenda with an invented hall and no address or map link. No real couple's details, and Owies & Israa's invitation is not used as a demo.
- **Use this design** goes to `/dashboard/invitations/create?theme={theme}`. The create form keeps the theme and `store` starts the invitation in it. Signed out, the visitor is sent to sign in, can sign up from there, and returns to it after verifying the email, through `Redirect::intended` as today.

### Pricing (P9-3, MKT-2)

- **One table** comparing the packages sold now, from `Package::on_sale()`, with the rows the dashboard's `includes` already writes: themes, palette and font, music, guests' attachments, wishes, how long it stays up. RSVPs and storage are shown only once Phases 7 and 8 enforce them. `includes` moves from `Dashboard/packages.ts` to `resources/js/packages.ts` and learns English.
- **Prices in English.** `money::price` takes the language. Arabic is unchanged («99 ر.س (تقريباً 96 ر.ق)»); English is "99 SAR (approx. 96 QAR)", written with the currency's `code`. `money.rs` stays the only code that turns halalas into text.
- **The visitor's currency:** SAR alone by default. A select under the table offers the shown currencies and reloads with `?currency=QAR`; a signed-in visitor starts with their account's currency. The canonical link leaves the query out. No cookie is set.
- **The call to action, until Phase 6:** **ابدأ مجاناً، وادفع عند النشر** / **Start free, pay when you publish**, leading to `/dashboard/invitations/create`. Under the table it says how buying works now: design and preview for free, then ask for a package from the invitation's page, pay by the means the reply gives, and it is activated, usually within a day.
- **In the dashboard**, the package panel gains a **اطلب هذه الباقة** button under each package: a WhatsApp link with the message filled in («أرغب في باقة مميّزة لدعوة {slug}.marhab.app»), and the email address beside it. The operator then grants it with `package:grant` as today.
- **When checkout arrives (Phase 6),** the panel's button becomes the checkout and the sentence under the pricing table changes. The pages, the table and the path to sign-up stay as they are.
- **With sign-up closed** (`REGISTRATION_OPEN=false`), the calls to action lead to the help page's contact section instead, «سجّل اهتمامك» / "Ask to join", so the site can go live before sign-up opens.

### Help and contact (P9-4, MKT-3)

- **`/help`** has the FAQ and, below it, how to reach the platform.
- **The FAQ** is written from what the app does: what an invitation is and how guests open it, languages, how long it stays up, what each package includes, changing details after sharing, the subdomain, how paying works now, refunds, guests' privacy and the wishes' moderation, and what happens after the wedding. Each answer comes from the README, so they can't promise what the app doesn't do. The owner approves the text.
- **Contact:** a WhatsApp link (`https://wa.me/{number}`) and an email address, from `SUPPORT_WHATSAPP` and `SUPPORT_EMAIL` in a `Support` section of `src/config/services.rs`. With either unset, its line isn't shown. There is no contact form, so nothing is stored and there is nothing to spam.

### Legal pages (P9-5, MKT-4)

- **`/terms`, `/privacy` and `/refunds`** share one `Marketing/Legal.vue`. Their text is in `resources/js/pages/Marketing/legal/{terms,privacy,refunds}.ts`, as `{ ar, en }` lists of headings and paragraphs, with a version date shown at the top. No Markdown library.
- **The text is the owner's.** This phase writes the sections and marks every sentence the owner must supply or approve with «[للمالك]» / "[owner]":
  - **Terms:** who runs the platform, the account, what may be published, the package bought once per invitation, the period, ending an account, liability, changes, the governing law.
  - **Privacy:** what is collected from customers (name, email, password, invitation details, photo) and from guests (name, wish, attachments, the session cookie), who sees it, where it is kept (the server and the R2 bucket), how long, deleting an account, the conversion counts below and that they hold no personal data, and contact.
  - **Refunds:** the rule as the README states it, word for word in meaning: a refund in full within 7 days of activation if the invitation was never published, otherwise at the operator's discretion; an upgrade's payments refunded by the same rule, each on its own; a refund unpublishes the invitation and deletes nothing; how to ask.
- `legal:check` fails while any «[للمالك]» or "[owner]" remains. It is run before every release to `main`, so placeholders never go live.
- The sign-up form links to the terms and privacy policy.

### Search and link previews (P9-6, MKT-6)

- **The head is drawn on the server** with `laravel::head` (`head.md`), since crawlers and link previews read it before JavaScript runs:
  - a title and description per page and language;
  - `canonical()` for the page's own address, without its query;
  - `alternate("ar", …)`, `alternate("en", …)` and `x-default` to the Arabic page, on every page;
  - Open Graph tags with `og:locale` per language and one site picture, `public/og.jpg`, drawn once from an SVG kept in the repo with the platform's fonts; a demo uses its theme's card;
  - structured data with `head::schema`: `Organization` and `WebSite` on the landing page, a `Product` with an `Offer` per package in SAR on pricing, and `Faq` on help.
- **Indexing:** the marketing pages are indexable; the root view keeps `noindex, nofollow` for every other platform page (sign-in, the dashboard, errors). Invitations are unchanged.
- **`/sitemap.xml`** lists every marketing page in both languages with their `xhtml:link` alternates, the demos included. It is a view served as `application/xml` (`responses.md`, Status codes and headers). **`/robots.txt`**, at the platform's host only, allows the marketing pages, disallows `/dashboard`, `/account`, `/admin` and the auth pages, and names the sitemap.
- **No server-side rendering.** The page body is drawn in the browser as today; Google renders it, and the head carries what other crawlers and previews read. Inertia's SSR (`inertia.md`, Server-side rendering) would add a Node process in production; it is a decision for later if Search Console shows pages left unindexed.

### Conversion counts (P9-6, MKT-6)

- **Kept by the app, with no cookie and nothing about the person:** a `site_counts` table of daily totals, one row per day, event, page, language and source, incremented in one statement.
  - `view`: a marketing page served, counted by its handler. Requests whose user agent says it is a bot aren't counted.
  - `start`: a call to action followed. The links carry `?from={page}`, which `invitations::create` counts and drops.
  - The source is `utm_source` if the address has one, otherwise the referring site's host, else empty, at most 64 characters. Never a full referrer, IP address or user agent.
- **The rest of the funnel** is read from what already exists: accounts made, emails verified, invitations created, published and with a package, by day.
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
| `GET /` | `marketing::landing::show` (replaces `home::show`, unless `PLATFORM_HOME_INVITATION` is set) |
| `GET /templates` | `marketing::templates::index` |
| `GET /templates/{theme}` | `marketing::templates::show`, the demo |
| `GET /pricing` | `marketing::pricing::show` |
| `GET /help` | `marketing::help::show` |
| `GET /terms`, `/privacy`, `/refunds` | `marketing::legal::show` |

Once, without a language:

- `GET /templates/{theme}/card.jpg`: `marketing::template_cards::show`.
- `GET /sitemap.xml`, `GET /robots.txt`: `marketing::sitemap::show`, `marketing::robots::show`.
- `GET /dashboard/invitations/create` takes `?theme=` and `?from=`.

## Affected files

| File | Change |
| --- | --- |
| `src/routes/web.rs` | The marketing routes, twice; `/` |
| `src/http/lang.rs`, `src/http/mod.rs` | New: the `Lang` extractor |
| `src/http/handlers/marketing/` (`landing.rs`, `templates.rs`, `template_cards.rs`, `pricing.rs`, `help.rs`, `legal.rs`, `sitemap.rs`, `robots.rs`, `mod.rs`) | New: the pages, with their heads and counts |
| `src/http/handlers/home.rs`, `resources/js/pages/Home.vue` | Removed |
| `src/http/handlers/invitation.rs` | `demo` beside `render` |
| `src/http/handlers/dashboard/invitations.rs`, `resources/js/pages/Dashboard/CreateInvitation.vue` | The chosen theme; counting `from` |
| `src/models/invitation.rs` | `create_for` with a theme |
| `src/models/site_count.rs`, `src/models/mod.rs` | New: the counts |
| `src/support/wedding.rs` | `sample()` |
| `src/support/share_card.rs` | Cards for a theme's demo |
| `src/support/money.rs` | Prices in English |
| `src/config/services.rs` | `Support`: `SUPPORT_WHATSAPP`, `SUPPORT_EMAIL` |
| `src/console/site_stats.rs`, `src/console/legal_check.rs`, `src/console/mod.rs` | New: `site:stats`, `legal:check` |
| `resources/views/app.html`, `resources/views/sitemap.xml` | The language, indexing and the demo's head; the sitemap |
| `resources/js/layouts/MarketingLayout.vue` | New |
| `resources/js/pages/Marketing/` (`Landing.vue`, `Templates.vue`, `Pricing.vue`, `Help.vue`, `Legal.vue`, `legal/*.ts`) | New |
| `resources/js/pages/Invitation.vue`, `resources/js/invitation/useInvitation.ts` | The demo bar; the starting language |
| `resources/js/packages.ts`, `resources/js/pages/Dashboard/lifecycle/PackagePanel.vue` | `includes` moved and bilingual; the request button |
| `resources/js/pages/Register.vue` | Links to the terms and privacy policy |
| `public/og.jpg`, `resources/og/marhab.svg` | New: the site's link preview picture |
| `tests/marketing.rs`, `tests/dashboard.rs`, `tests/tenancy.rs` | The scenarios below; `Home` becomes `Marketing/Landing` |
| `README.md`, `AGENTS.md`, `docs/backlog.md`, this file | The site, its settings and commands |

## Acceptance criteria

- A visitor arriving from a search result can, alone and on a phone: read what the product is, browse every theme, open its demo, compare the packages and their prices, find how to pay, sign up, and land on creating an invitation in the theme they chose, then ask for a package from its page.
- Every marketing page exists in Arabic at its address and in English under `/en`, right-to-left and left-to-right in the HTML served, with a canonical link and `hreflang` alternates for both and `x-default`.
- The gallery lists every theme in `resources/js/themes/`, and a theme added there appears with its demo and card without other changes.
- A demo shows only made-up details, sends nothing and writes nothing.
- Prices on the pricing page come from the `packages` table, in SAR, and in English as "99 SAR"; a converted price is shown only under the Phase 5 rules.
- The refund policy states the README's rule.
- With `REGISTRATION_OPEN=false`, no page links to sign-up.
- `/sitemap.xml` lists every marketing page in both languages; `/robots.txt` keeps crawlers out of the dashboard; every non-marketing platform page stays `noindex`.
- Views and calls to action are counted per day with no cookie and nothing identifying a person; `site:stats` prints the funnel.
- Owies & Israa's invitation and every invitation's page are unchanged.
- Every page works at 360px with no horizontal scrolling.

## Test scenarios

- Each page in each language: the component, `lang`, `dir`, title, canonical, the alternates and `x-default`; an unknown path under `/en` is a 404.
- The landing page signed in and out; with `PLATFORM_HOME_INVITATION` set, `/` still redirects.
- The gallery lists every theme with the packages that include it; a theme only in Standard and Premium says so.
- A demo for each theme renders with the sample details and the `demo` prop, in each language; an unknown theme is a 404; no row is written; its card is drawn once and served again from storage.
- `wedding::sample()` passes the wedding's validation.
- Pricing in each language, with no currency, with `?currency=QAR`, with an unknown currency, with an operator rate 31 days old, and signed in with an account's currency; a package not on sale isn't listed.
- `money::price` in English, with and without a converted price, and KWD to one decimal.
- The calls to action with sign-up open and closed.
- `create?theme=emerald` signed out: sign in, then the create page with the theme kept; `store` starts the invitation in it; an unknown theme falls back to the default.
- `?from=pricing` counted once as a `start`; a page view counted, a bot's not; the source from `utm_source`, from a referrer, cut to 64 characters.
- The package panel's request link with and without `SUPPORT_WHATSAPP`; the help page with neither contact set.
- `/sitemap.xml`'s content type and entries; `/robots.txt` at the platform and its absence (404) at an invitation's host.
- `legal:check` fails while a placeholder remains and passes once none does.
- `site:stats` over days with and without counts.
- The isolation tests: no marketing page or demo reads any invitation's data.

## Pull requests

1. **Languages, the layout and the landing page** (P9-1, MKT-5): `Lang`, the routes under `/` and `/en`, `MarketingLayout`, the root view's language and indexing, the head with canonical and alternates, the landing page replacing `Home`, the `Support` settings.
2. **Gallery and live demos** (P9-2): `wedding::sample()`, the demo page, the gallery and its cards, `create?theme=`.
3. **Pricing** (P9-3): the comparison, English prices, the visitor's currency, the calls to action with sign-up open and closed, the package panel's request button.
4. **Help and legal pages** (P9-4, P9-5): the FAQ, contact, the three policies with their placeholders, `legal:check`, the links from sign-up.
5. **Search and conversion counts** (P9-6): structured data, the site picture, the sitemap and `robots.txt`, `site_counts`, the counting and `site:stats`.
6. **Browser check and docs**, in Arabic and English at 320, 390 and 1280 px, with the funnel walked from the landing page to a granted package.

Each follows the usual process: a review, the fixes, green CI, then merged into `saas`. It is released to `main` with your approval, and not before the legal text is approved.

## Decisions to confirm

| Decision | Proposed |
| --- | --- |
| How the language is chosen | In the address: Arabic at `/`, English under `/en`; `hreflang` for both and `x-default` to Arabic; no redirect by the browser's language |
| Page addresses | `/templates`, `/templates/{theme}`, `/pricing`, `/help`, `/terms`, `/privacy`, `/refunds` |
| Live demos | Rendered from each theme on the platform with invented details, sending and storing nothing; not Owies & Israa's invitation |
| Sample details | Invented names (سارة ويوسف / Sara & Yousif) and an invented hall, with no address, map link or photo |
| Buying before Phase 6 | "Start free, pay when you publish": sign up, design, then ask for a package from the invitation's page; the operator grants it with `package:grant` |
| Sign-up while the site is live | The site works either way; with sign-up closed its calls to action lead to contact. Opening it stays your decision |
| Contact channel | WhatsApp and email, from `SUPPORT_WHATSAPP` and `SUPPORT_EMAIL`; no contact form |
| Analytics | The app's own daily counts, with no cookie, no personal data and no third-party script |
| English prices | "99 SAR (approx. 96 QAR)", with Western digits and currency codes |
| A visitor's currency | SAR, with a select that adds `?currency=`; a signed-in visitor's account currency |
| Legal text | This phase writes the structure, the facts and marked placeholders; you supply or approve the text, ideally with a lawyer, before release |
| Refund policy | The README's rule: in full within 7 days of activation if never published, otherwise at the operator's discretion |
| Server-side rendering | Not in this phase; the head is server-rendered, and SSR is revisited if pages go unindexed |
| Sign-up and sign-in in English | Not in this phase; they and the dashboard stay Arabic |

## Risks

- **Pages not indexed without server rendering.** The head, the sitemap and the alternates are in the HTML served; Search Console is checked after release, and SSR is the fallback.
- **A real couple's details on the site.** Demos use only `wedding::sample()`, read no row, and a test checks that no demo reads the database.
- **Placeholder legal text going live.** `legal:check` fails release while one remains.
- **The site promising what the app doesn't do.** The FAQ, the policies and the comparison are written from the README and the `packages` table, not separately.
- **`PLATFORM_HOME_INVITATION` hiding the landing page.** Production doesn't set it (checked on 2026-12-31: marhab.app's `/` serves the platform's page), and the README says the setting replaces the landing page. Production also has `REGISTRATION_OPEN=false`, so until it is opened the calls to action lead to contact.
- **English visitors meeting an Arabic sign-up.** Accepted for this phase, as an Arabic-first product; noted for NFR-3.
- **Inflated or polluted counts.** Bots are excluded by user agent and sources are cut short; they are a guide, not accounting.
- **A heavy gallery on a phone.** Cards are small JPEGs, lazy-loaded; the demos load one theme at a time.
- **The manual step not scaling.** The request reaches the operator by WhatsApp or email and is granted by hand until Phase 6, which replaces only that button.
