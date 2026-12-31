# Owies & Israa — Wedding Invitation

A small [Laravel for Rust](https://laravel.com/rust) application that serves wedding invitations and collects guests' wishes in a SQLite database, with a password-protected dashboard for each couple to read and moderate them. Pages are Inertia + Vue 3 components styled with Tailwind CSS.

It is becoming a platform for many invitations (see [`docs/roadmap.md`](docs/roadmap.md)). The platform lives at `APP_URL`'s host, and each invitation at a subdomain of it named by the invitation's slug: with `APP_URL=https://example.com`, the invitation `owies-israa` is at `https://owies-israa.example.com`. An invitation can also keep a domain of its own (see [Domains](#domains)). Everything below is per invitation: each has its own details, theme, share card, wishes and attachments, and a guest's session on one invitation means nothing on another.

On an invitation's host:

- **`/`** — the bilingual (Arabic / English) invitation: countdown, venue, calendar link, music, and the wishes wall.
- **`POST /wishes`** — a guest sends a wish (name + message) without an account. It is stored as *pending* and its ID is kept in the guest's server-side session, so each browser session has one wish. A second POST from the same session is refused.
- **`PATCH /wishes/mine`** — the guest edits that wish from the same browser while the session lasts. The wish is found from the session only and goes back to *pending*. A new browser or an expired session cannot edit it. Both routes share a limit of 6 attempts a minute per visitor.
- **Media** — a wish may carry one photo (JPEG, PNG or WebP, up to 10 MB), one voice note (up to 10 MB) or one video (MP4, WebM or MOV, up to 50 MB). Guests record voice notes (2 minutes) and videos (30 seconds) in the page, or pick a file with their phone's chooser. Files are stored privately in `storage/app/private/invitations/{id}/wishes` and served through `GET /wishes/{wish}/media`, never by a link to the bucket: to everyone once public and approved, sent `Cache-Control: private, max-age=300` so only the guest's own browser keeps it briefly; before that, or if private, only to the guest who sent it, from the same session, with `private, no-store`. The couple see every attachment from the dashboard, always `private, no-store`. `DELETE /wishes/mine/media` removes a guest's own attachment. A guest's photo is stored as the couple's is: decoded, turned upright, scaled to at most 2000 px and saved as a JPEG at quality 85 without its metadata, so the guest's location never travels with it; one that doesn't decode is refused, and so is one over 64 megapixels or 20,000 px on a side (a phone's panorama fits), or whose decoding would take more than 256 MB, as "too large in dimensions". The 256 MB covers the decoded picture and what its decoder holds beside it, as measured: a baseline JPEG or a PNG needs little, so a 64 MP panorama takes about 200 MB; a progressive JPEG keeps its coefficients (up to about 27 MP at 4:4:4, 38 MP at 4:2:0), a lossy WebP its own frame (about 53 MP), a lossless one or a lossy one with transparency more (about 38 and 24 MP). The worst measured decode stays near 260 MB; the allocator hands freed memory back lazily, so photos decoded one after another can hold about 1.5 times one decode. Voice notes and videos are stored as sent. Their containers are checked (`src/support/media.rs`): an MP4, M4A or MOV's boxes, a WebM's EBML header and Segment, an Ogg's first pages and codecs, an MP3's first frames after its ID3 tags, and whether a voice note holds a video track with frames, reading only headers, at most 4 MB of a file. For now the checks only log: a file they would refuse is still stored, and logged as a warning such as `Media check would refuse a voice note (video/mp4, 48213 bytes) on invitation 3: it has a video track with frames, sent as a voice note.`, one they couldn't tell (past 4 MB, an MP3 with no frame in its first 64 KB, an unknown Ogg codec) at info as `Media check could not tell a …`, and a check that broke at warn as `Media check failed on a …`; none of them fails the upload. `grep "Media check"` in the logs finds all three. Photos, the guests' and the couple's, are decoded one at a time and read into memory only once their turn comes; one that waits more than `PHOTO_DECODING_WAIT_SECONDS` (10) is refused as busy, and the guest or couple are asked to try again without it counting against the guest's uploads. A photo keeps its turn until its decoding ends, even if the guest leaves first. Files stored before are never rewritten.
- **Public or private** — the guest chooses, separately for the message and for the attachment, whether it may appear on the wishes wall. Both are public unless unticked. A private message or attachment is only ever seen by the couple.
- **`POST /rsvps`** and **`PATCH /rsvps/mine`** — once the couple turn RSVPs on, every theme shows a form beside the wishes: the guest's name, whether they will come and, if so, how many they will be (1 to 10, themselves included), with an optional note for the couple. As with a wish, the answer's ID is kept in the guest's session, so they see it and can change it from the same browser, until the end of the wedding day in its time zone, or earlier if the couple turn RSVPs off. A package's RSVP limit (Basic 150 answers, Standard 500, Premium none) counts every answer, coming or not; once it is reached new answers are refused and the form says so, while those who answered can still change theirs. Guests see only their own answer, never anyone else's or a count. Both routes share a limit of 6 attempts a minute per visitor.
On the platform's host:

- **`/`** — the platform's home page, with a link to the dashboard when signed in.
- **`/login`**, then **`/dashboard`** — the couple's invitations; with only one, it opens straight away. A new customer with none yet is welcomed by name and told that creating an invitation comes next; the dashboard and `/account` link to each other. Each invitation's dashboard has six tabs under `/dashboard/invitations/{slug}`: **نظرة عامة** (`/overview`: its state and the one thing to do next, publishing, sharing, its numbers and the latest wishes waiting), **التصميم** (`/edit`, the builder), **الضيوف** (`/wishes`), **الحضور** (`/rsvps`), **الباقة** (`/package`: the package and its storage) and **الإعدادات** (`/settings`: the address, copying, archiving and deleting). The bare address opens the tab the state calls for: the design for a draft or unpublished invitation whose details were never applied, the guests once the wedding day is over, otherwise the overview; a link with the wishes' old filters (`?status=pending`) opens them on the guests' tab. Each action returns straight to its tab with its notice: publishing and taking offline to the overview, archiving, restoring and a new address to the settings, moderation to the list it was made from. **الضيوف** lists every message: filter by status, approve, decline, or delete. A message and its attachment are approved separately, and each appears on the invitation once its guest made it public and the couple approved it. Private messages need no moderation and are listed under their own tab, and also under «الكل», never under the status tabs. The list comes 20 to a page, searched by name and message, and filtered to wishes with an attachment; the numbers above it count the whole invitation. Until an attachment is public, only its sender and the couple can open it. **الحضور** (`/dashboard/invitations/{slug}/rsvps`) turns RSVPs on or off and shows the answers, people coming and declines, then every answer, 25 to a page, filtered by coming or declined and searched by name and note, each one deletable (a duplicate or a prank; it frees its place under the limit). Both lists write times in the wedding's time zone, and both download as CSV (`…/wishes/export` and `…/rsvps/export`, ten a minute): every row of the invitation whatever the filters, Arabic headings, UTF-8 with a byte order mark for Excel, private messages marked as such, attachments named but not linked, and any cell a spreadsheet would read as a formula turned into text. A couple can only open their own invitations. The old `/admin/login` link redirects to the sign-in page.
- **`/admin`** — the platform administrators' area, closed to customers; a placeholder until the administration tools arrive.

## Running it

Requires Rust 1.99 or newer and Node 22.18 or newer.

```sh
cp .env.example .env
npm install
cargo run -- key:generate      # writes APP_KEY into .env
cargo run -- migrate           # creates storage/app/database.sqlite
cargo run -- account:create    # asks for a name, email and password
cargo run -- invitation:create owies-israa --owner=you@example.com
npm run dev                    # app on http://localhost:8000 with Vite hot reload
```

With `APP_URL=http://localhost:8000`, the platform is at `http://localhost:8000` and that invitation at `http://owies-israa.localhost:8000`: browsers send every `*.localhost` name to your own machine, so no hosts file changes are needed.

To run without the Vite dev server, build the assets once with `npm run build` and start the app with `cargo run`.

Tests keep their files in `storage/app/testing/`, apart from `storage/app/private/`, so running `cargo test` never touches your own invitations' photos and share cards.

`cargo run -- db:seed` adds a few sample wishes for local development. `account:create` and `admin:create` also accept `--name`, `--email` and `--password` for scripted setups. `invitation:create` makes a draft invitation with placeholder details ("اسم العريس", "Groom's name" and the like, for the couple to replace) and the Gold theme; a slug is 3 to 63 lowercase letters, digits and hyphens, and names the platform keeps for itself (`www`, `app`, `admin`, `api`, `dashboard`, `login`, `create` and a few more), or that `INVITATION_DOMAINS` or `PLATFORM_HOME_INVITATION` name, are refused. It keeps to the per-account limit unless given `--force`.

## Themes

The invitation's whole design is a theme, and the library holds twenty: Gold, Minimal white, Emerald night, Blush floral, Sudanese heritage, Art deco, Andalusian courtyard, Desert dusk, Red Sea, Olive grove, Lavender field, Burgundy velvet, Bold modern, Kraft & twine, Peacock, Nubian colours, Celestial, Pearl, Ink & parchment and Letterpress. Sign in and open the invitation's builder (**تصميم الدعوة**, `/dashboard/invitations/{slug}/edit`; the old `/theme` link leads there) to preview one and make it the theme guests see; the change takes effect at once. Six of them (Gold, Emerald night, Minimal white, Sudanese heritage, Celestial and Bold modern) also offer two or three palettes, and Gold and Emerald night a second font pair, picked in the same place; each theme keeps its own choice, so switching themes and back restores it. The share card follows them. The couple may add one photo (JPEG, PNG or WebP, up to 10 MB), which every theme shows under the names: it is turned upright, stripped of its metadata, scaled to at most 2000 px and stored as a JPEG in `storage/app/private/invitations/{id}/`, and served at `/photo.jpg` on the invitation's host. They also choose the music: one of four original pieces the browser plays (Nahawand, the first, and Ajam, Hijaz and a music box) or none. Nothing plays until a guest presses the music button.

Each theme is a folder in `resources/js/themes/` that the app discovers by itself. See [`resources/js/themes/README.md`](resources/js/themes/README.md) to add one.

## Changing the wedding details

Everything the invitation says is edited on the same page, next to the theme: the couple's names and families, the occasion's title, the invitation wording, the blessing and closing line, the day and time zone, the agenda (each item with its title, times, place, address and map link) and notes on dress code and RSVP. Each is written in Arabic and English; wording left blank in one language disappears from the invitation in that language.

A preview beside the form shows the chosen theme with the details as they are typed, on a phone or, drawn at a desktop's width and scaled down, on a computer; on a phone the form and the preview take turns. What the couple type is saved as they go, as a draft guests never see, also when they leave the page. A draft may leave required fields empty: the builder lists what is still missing, and the preview shows the placeholder's wording in their place. The builder opens on the draft and offers to discard it. Pressing **احفظ التفاصيل** (save the details, or **احفظ وانشر للضيوف** once the invitation is published) checks every required field, applies the details and lets the draft go; guests see them while the invitation is published. The countdown runs to the first agenda item's start, and the link preview card that messaging apps show follows the saved details too.

The details are stored as JSON on the invitation's row in the `invitations` table, with its theme and any draft. A new invitation starts with the placeholder in `src/support/wedding.rs`, which is also shown if saved details ever stop reading, so an invitation never shows another's.

The picture in the link preview (`/og-card.jpg` on the invitation's host) is drawn by the server from the active theme's `og.svg` and the saved details. It is redrawn when the couple choose a theme, a palette or a font pair, or save the details, and the page links it with a version in the URL, so messaging apps fetch the new card instead of a cached one. The dashboard shows the card under the previewed theme. Cards are kept in `storage/app/private/share-cards/{invitation id}/`, and the fonts they are drawn with are in `resources/fonts/`. `/og-card.jpg` and the couple's `/photo.jpg` are kept for a year by a browser and five minutes by a shared cache such as a CDN (`public, max-age=31536000, s-maxage=300, immutable`, with no cookie) when the link's `?v=` is the current version, which changes with the picture, so unpublishing, removing the photo or deleting the account reaches every shared cache within five minutes; a link with an older version or none gets the current picture, kept for five minutes. Any answer on these routes and on `/wishes/{wish}/media` that is not the file itself, such as a 404, an error or a redirect, is sent `private, no-store`.

The interface's own texts and translations are in `resources/js/invitation/translations.ts`. The default colour and font tokens are in `resources/css/app.css`; each theme sets its own in its `theme.css`.

## The platform's look

The platform's own pages (sign-in and sign-up, the account, the home page, the error pages, `Closed.vue`, the page guests of an ended invitation see, the dashboard and its builder, and the owner's bar over a private preview) have a look of their own, apart from the themes': forest green on cream, Tajawal for every text and heading, and the calligraphic Aref Ruqaa only in the wordmark «مرحب». Their tokens are the `ui-*` ones in `resources/css/app.css` (`bg-ui-surface`, `text-ui-muted`, `font-ui` and the rest), beside the theme tokens, which keep their names and values because the themes, the shared guest components and the owner's bar draw with them; a theme overrides only those on its root, so it never reaches the platform's. The platform's pieces are in `resources/js/platform/` (`Wordmark`, `Button`, `Field`, `Notice`, `Badge`, `Card`, `EmptyState`, `Tabs` and the builder's `BilingualInput`) and its frame is `resources/js/layouts/PlatformLayout.vue`, with `InvitationLayout.vue` inside it for one invitation's header and tabs.

The two faces are served with the app, from `resources/css/fonts/` (Arabic and Latin subsets of Tajawal at 400, 500 and 700, and Aref Ruqaa cut down to the wordmark's four letters, from Fontsource, under the SIL Open Font License, whose text is beside them), under names of their own (`Tajawal UI`, `Aref Ruqaa UI`) so an invitation never draws with them. The themes' typefaces still come from Google Fonts, linked from the root view only on the pages that draw a theme (`Invitation`, which the builder's preview frames too); since only a full load draws the root view, the private preview answers an Inertia visit, such as signing in's to the page asked for, with a full load. The shared guest components a dashboard page shows, such as `WishMedia` in the wish list, take the platform's colours from the `ui-guest-components` class in `app.css`, which sets their theme tokens to `ui` values on that element alone.

`cargo test identity` checks it: every pair of `ui` tokens a platform page draws against its WCAG contrast (4.5:1 for text, 3:1 for a control's boundary and the focus ring), the theme tokens, fonts and radii at their values, and no theme token's class (`text-gold`, `bg-paper`, `font-display-ar`, …) in `resources/js/pages/`, `layouts/` or `platform/`, except in the pages that render a theme. A component that draws a new pair of tokens adds it to the test's table.

## Accounts

Accounts are customers or administrators. Customers own invitations. They sign up at `/register` when `REGISTRATION_OPEN=true` (it is off in the production example until launch; closed, `/register` is a 404 and the sign-in page hides its link), or are created with `account:create` on the server; administrators run the platform, are created only with `admin:create`, and reach `/admin`, where signing in takes them. Neither command takes a role from anywhere but its own name, and no form takes one at all. A new account must confirm its email address before it reaches the dashboard or `/admin`: sign-up emails a link, in Arabic and English, valid for an hour, and `/verify-email` asks for another. Until then the account sees only that notice and can sign out. Accounts made on the server need no confirmation. `/account`, reachable before the address is confirmed so a mistyped one can be fixed, changes the name, the email address (with the current password; the new address must be confirmed again, and links sent to the old one stop working), and the password (with the current one; every other device is signed out). It can also sign out every other device, and delete the account, with the current password and the account's email typed out: the account goes with every invitation it owns, their wishes, attachments and share cards, and its sessions. Nothing can be undone, and backups keep deleted data for as long as they are kept. Administrators are removed on the server instead. An account that owns an invitation `INVITATION_DOMAINS` or `PLATFORM_HOME_INVITATION` serves can't be deleted either, as that invitation can't be from the dashboard; the form says the platform must release it first. These forms share five password checks a minute per account. A forgotten password is reset from `/forgot-password`: the answer is the same whether or not the address has an account, and the emailed link, in Arabic and English, works once within an hour. A reset signs the account out everywhere and doesn't sign it in. One address may ask for five links an hour and try ten resets. One address may sign up five times an hour, and the platform takes a hundred sign-ups a day; new links are limited to six a minute. Mail is only logged (`MAIL_MAILER=log`) until a real mailer is configured, so keep sign-up closed in production until then. Customers create invitations themselves from the dashboard (`/dashboard/invitations/create`), choosing the subdomain; the new invitation is a draft in the Gold theme that shows the placeholder's details until the owner applies their own.

An invitation is a draft, published, unpublished or archived, and a published one is expired once its `expires_at` has passed (a package's period sets it; see Packages). Only a published invitation that hasn't expired reaches guests: for any other, every address at its host (the page, its photo, share card, wishes and attachments) answers 404, as an unknown subdomain does, except that an expired one's page says it has ended (below). Its owner sees it in any state at **معاينة خاصة** (`/dashboard/invitations/{slug}/preview`), which says whether guests can see it. The invitation's overview shows its state and the moves allowed from it: publishing a draft or unpublished invitation once the owner has applied their own details, it has a package that includes its theme, and it hasn't expired; unpublishing; and, in its settings, archiving and bringing an archived one back as unpublished, to publish again. Wishes stay through all of them. The list of invitations shows each one's state, with archived ones last. An invitation that `INVITATION_DOMAINS` or `PLATFORM_HOME_INVITATION` serves can't be unpublished or archived from the dashboard, as it can't be deleted there; the operator does it on the server, for example `sqlite3 storage/app/database.sqlite "UPDATE invitations SET status = 'unpublished' WHERE slug = 'owies-israa'"`, after removing it from `INVITATION_DOMAINS` or `PLATFORM_HOME_INVITATION`. Every invitation that existed before publishing did was published by its migration.

After the wedding day, counted to midnight in the wedding's time zone, the invitation stays readable: its countdown's place says the wedding took place, without the heading. Guests can still send wishes, change them and remove their attachment for 30 days after the day, to midnight in that time zone; the server decides, and refuses them afterwards, while approved wishes stay on show. An invitation with `wishes_stay_open` keeps them open with no end: Owies & Israa's, as its couple chose. Once an invitation's `expires_at` has passed, its address shows only a page with the couple's names saying it has ended; its wishes, photo, music, attachments and share card are gone from guests, and an old subdomain leads to that page. The owner keeps everything in the dashboard. A package's period sets it (see Packages below); the operator can also set it with `invitation:expire {slug} --at=YYYY-MM-DD` (the start of that day in the wedding's time zone) or clears it with `--never`, and is asked first for an invitation `INVITATION_DOMAINS` or `PLATFORM_HOME_INVITATION` serves, unless they pass `--force`.

While an invitation is published and hasn't expired, its overview offers its address to share: a copy button, which selects the address for copying by hand where the browser refuses the clipboard, and a WhatsApp link whose message is the invitation's title with the couple's names, then the address (only the address while it still shows the placeholder's details). Link previews read the Open Graph tags and share card at whatever address the invitation is served, so they follow it to a new subdomain; a hidden invitation gives them nothing, as it gives guests nothing.

The owner changes an invitation's subdomain from its settings, under the same rules as a new one. Every subdomain it had stays reserved for it, in `slug_redirects`: no other invitation can take one, and its own can go back to it. At an old subdomain, a `GET` or `HEAD` to any of the invitation's addresses gets a temporary redirect (302) to the same path and query at the current one while the invitation is published, so links already shared keep working; anything else, and every request while it is hidden, gets the 404. Guests who sent a wish from the old address can't edit it from the new one, as the form warns, because their session belongs to the old host. An invitation may leave five subdomains behind (going back to one doesn't add to them), and an account may change addresses ten times an hour. Deleting the invitation frees all its subdomains. An invitation that `INVITATION_DOMAINS` or `PLATFORM_HOME_INVITATION` serves keeps its subdomain. One account owns at most `INVITATIONS_PER_ACCOUNT` invitations (5 unless set); `invitation:create` makes one on the server, for customers only. An invitation is copied from its settings to a new subdomain, counting towards the limit: the copy is a draft, and starts with its theme, palettes and fonts, details, draft, photo (a file of its own) and music, and none of its wishes or guests' files. An invitation is deleted from its settings with its subdomain typed out, and goes with its wishes, attachments and share cards; one that `INVITATION_DOMAINS` or `PLATFORM_HOME_INVITATION` serves can't be deleted there, since its guests depend on it. An account, administrators included, sees and changes only the invitations it owns.

Forms on other sites can't post to the platform: a write whose browser marks it `Sec-Fetch-Site: cross-site` is refused with 403 before a session starts, so it can't sign anyone out. Browsers that don't send `Sec-Fetch-Site` are judged by their `Origin` header instead. Sign-in allows 20 attempts a minute from one address, 5 wrong passwords a minute for one account from one address, and 20 an hour for one account from anywhere; a browser that signed in to the account in the last 90 days skips the last limit, so nobody can lock an owner out by guessing. Pages are encrypted in the browser history, and signing out discards the key, so the back button can't show them again.

## Packages

Every invitation is bought once, with a package, priced and charged in SAR; `package:list` shows them: Basic (99 SAR), Standard (199 SAR) and Premium (349 SAR). Each has its limits, such as the themes, music and guests' attachments it allows, how many wishes the invitation may have and how many days it stays up after activation. Packages live in the `packages` table, and a purchase keeps its own copy of the package as it was, so editing a package changes nothing already sold.

Until checkout exists the operator activates one after a payment made another way:

```bash
laravel package:grant {slug} basic --paid=99 --note='Paid by bank transfer, ref 123'
```

`--paid` is what was actually paid, in SAR (`99` or `99.50`), and the command shows what is due and asks first when the two differ, unless given `--force`. The note is required: say who granted it and why. The period starts now and sets the invitation's `expires_at`; the command warns when it ends before the wedding day and the 30 days wishes stay open after it. Before a package, the couple can try every theme and option in the private preview, but publishing needs one. With one, the server refuses a theme, palette and font or music it doesn't include, and always accepts going back to the theme's own look and to no music; what a package excludes isn't shown to guests, so a choice made before buying never has to be undone, and a theme outside the package keeps the invitation from being published. The dashboard shows the invitation's package and when it ends, or the packages there are, and the builder marks what isn't included. Guests can attach only what the package includes, and once the invitation has as many wishes as the package allows (every wish counts, pending, rejected or private, until the couple delete it), new ones are refused and the form says so; a guest can still change the wish they sent. Two guests sending at the same moment can pass the limit by one. `invitation:expire` changes an end a package set only with `--force`.

Each stored file records its size: a guest's voice note or video as sent, a photo, the guest's or the couple's, as the JPEG it is stored as (a copy keeps its photo's). The invitation's package tab shows the storage its photo and guests' attachments take, split into photos, voice notes and videos, against the package's storage (Basic 500 MB, Standard 2 GB, Premium 5 GB; none without a package or with a complimentary one). From 80% it says the files are near the limit, and with less than 1 MB left that the storage is full, pointing to an upgrade in the package panel. The server enforces it: a guest's attachment that doesn't fit is refused («لا تتسع هذه الدعوة لهذا الملف» / "This invitation has no room for that file") and the guest can send the wish without it, as the text is never refused for storage; once less than 1 MB is left the wish form offers no attachments. Guests are never shown how much is used. A replacement no larger than the file it replaces is always accepted, even over the limit; a larger one must fit once the old one is counted out. The couple's photo follows the same rule, and removing a photo or deleting a wish is always accepted; a full invitation keeps every file it has. Two uploads at the same moment can pass the limit by one file. The largest file stays 10 MB for photos and voice notes and 50 MB for videos in every package. `package:list` shows each invitation's usage beside its package.

Prices are charged and stored in SAR only. Each account can choose, on its account page, a Gulf or North African currency (AED, QAR, KWD, BHD, OMR, EGP, SDG, LYD, TND, DZD or MAD) to see them in too, approximately, beside SAR: «99 ر.س (تقريباً 96 ر.ق)». AED, QAR, BHD and OMR are pegged to the US dollar as SAR is, so their rates are fixed by a migration and always shown. The operator sets the others, as the rate customers actually pay:

```bash
laravel currency:rate EGP 13.25
```

A rate is shown for 30 days after it is set, so a stale price is never presented; changing a fixed one takes `--force`. KWD, BHD and OMR are shown to one decimal. An invitation has one package at a time:

- **Upgrades** go to a pricier package, for the difference between the two prices; the period still counts from the first activation (Basic bought on day 0 and upgraded to Standard runs to day 180), and if either package has no end, neither does the upgrade. There are no downgrades. A complimentary package is ended before another is granted.
- **Expiry:** when the period ends the invitation closes, as above, and the couple keep their dashboard and wishes. Granting a package again starts a new period at full price, and a published invitation becomes unpublished, to reach guests again only through the publishing check against what the new package includes; for an invitation `INVITATION_DOMAINS` or `PLATFORM_HOME_INVITATION` serves this takes `--force`. An upgrade never brings an end the operator moved with `invitation:expire` any earlier.
- **Retention:** guests' photos, voice notes and videos are what cost storage, so they are removed 90 days after the period ends, and only after an email to the couple at least 14 days before, sent 76 days after it ends, says so and that each can be downloaded from the dashboard until then. Guests' names and messages, the couple's photo and the share card stay until the couple delete the invitation or their account. A new period, by buying a package again or by `invitation:expire`, forgets an earlier notice, so nothing is removed for a period that has been renewed. This applies whatever the invitation's status, and never to a complimentary invitation, one `INVITATION_DOMAINS` or `PLATFORM_HOME_INVITATION` serves, or a refunded or cancelled one, which no longer ends. Once the period is over, the invitation's package tab shows the day its attachments will be removed, or that they were. It is built but switched off, as below, until real email exists.
- **Refunds** are due in full within 7 days of activation if the invitation was never published, and otherwise at the operator's discretion; an upgrade's payments are refunded by the same rule, each on its own. `package:end {slug} --reason=refunded --note=TEXT` ends the package; `--reason=cancelled` ends one without a refund, for example after abuse. Either way the invitation no longer ends, a published one is unpublished, a draft stays a draft, and nothing is deleted. `package:end` asks first, and refuses an invitation `INVITATION_DOMAINS` or `PLATFORM_HOME_INVITATION` serves unless given `--force`. The refund itself is made outside the platform until checkout exists.

Owies & Israa's has a complimentary one with everything and no end. A copy of an invitation starts without a package, and deleting an invitation or an account deletes its packages, unrefunded, as the delete forms say.

## Domains

The platform answers on `APP_URL`'s host, and an invitation on `{slug}.` that host, so production needs DNS (a wildcard `*` record), Nginx and a TLS certificate for both the domain and its subdomains. Any other host gets a 404.

An invitation can also be served at a domain of its own, so a link already sent to guests keeps working. List each such domain with the invitation's slug in `INVITATION_DOMAINS`, separated by commas:

```sh
INVITATION_DOMAINS=owiesandisraa.space=owies-israa
```

That domain then serves the invitation, and its `/admin` and `/admin/login` redirect to the platform's dashboard and sign-in page. The invitation's subdomain sends guests' reads there, so they share one address, session and link preview; a form sent to the subdomain gets a 404. A domain of its own must not be `APP_URL`'s host: there the platform's home page wins.

`www.` the platform's host redirects permanently to the same path on the platform, without its query string: `www` is one of the names kept from invitations. If one invitation is listed with more than one domain, the first is its address and the others redirect to it like its subdomain does.

## Layout

| Path | What it holds |
| --- | --- |
| `src/routes/web.rs` | All routes |
| `src/http/handlers/invitation.rs`, `wishes.rs`, `rsvps.rs` | The public page, the guest wish form and guests' RSVPs |
| `src/http/current_invitation.rs` | Finds the invitation a request's host names |
| `src/http/handlers/sessions.rs`, `home.rs` | Sign-in and the platform's home page |
| `src/http/handlers/dashboard/` | The couple's dashboard: their invitations, each one's tabs (overview, wishes, RSVPs, package, settings), wish moderation, the CSV downloads, theme and details |
| `src/models/invitation.rs` | The `Invitation` model, who may change it, and its details and theme |
| `src/models/wish.rs`, `rsvp.rs` | The `Wish` model and its status, and the `Rsvp` model |
| `src/support/csv.rs` | Writes the CSV downloads, safe to open in a spreadsheet |
| `src/support/hosts.rs` | The platform's host, invitation subdomains and domains of their own |
| `src/support/wedding.rs` | The wedding details and their validation |
| `src/support/share_card.rs` | Draws the share card picture from a theme's `og.svg` |
| `resources/fonts/` | Fonts the share cards are drawn with |
| `resources/css/fonts/` | The platform's own faces, Tajawal and the wordmark's Aref Ruqaa |
| `resources/js/platform/`, `resources/js/layouts/PlatformLayout.vue` | The platform's components and its frame |
| `src/mail.rs`, `resources/views/mail/` | Emails the platform sends: the address confirmation, the password reset and the notice that guests' attachments will be removed |
| `src/console/` | The `account:create`, `admin:create`, `invitation:create`, `invitation:expire`, `package:grant`, `package:end`, `package:list`, `currency:rate`, `storage:upload`, `storage:download`, `storage:measure`, `storage:prune` and `storage:expire` commands, and the daily schedule of the last two |
| `database/migrations/` | Schema, including the `invitations`, `wishes` and `rsvps` tables |
| `resources/js/pages/` | Inertia pages: `Invitation.vue`, `Home.vue`, `Login.vue`, `Register.vue`, `VerifyEmail.vue`, `ForgotPassword.vue`, `ResetPassword.vue`, `ResetLinkExpired.vue`, `Account.vue`, `Closed.vue` (an invitation past its end), `Error.vue`, `Admin/` and `Dashboard/` |
| `resources/js/themes/` | The theme library, one folder per theme |
| `src/support/themes.rs` | Reads the theme library |
| `resources/views/app.html` | The Inertia root view |
| `tests/` | Feature tests (`cargo test`) |

## Deploying

Run `npm run build` and `cargo build --release`, then run `target/release/wedding-invitation` from the project directory with a production `.env`. The app needs `resources/views/`, each theme's `resources/js/themes/*/theme.json` and `og.svg`, `resources/fonts/`, `public/` (including `public/build/`) and a writable `storage/` next to it, and listens on `127.0.0.1:8000`. `storage/app/database.sqlite` holds every guest message, and back it up as described below, always before a deploy that runs new migrations.

Guests' attachments, couples' photos and share cards are kept in a private Cloudflare R2 bucket with `FILESYSTEM_DISK=s3` and the `AWS_*` variables that name it (see `deploy/production.env.example`), or in `storage/app/private/` with `FILESYSTEM_DISK=local`. The bucket is never public: every file is still served through the app, which checks who may see it. If the bucket is out of reach, files can't be shown or uploaded until it is back, while the invitation's page and wishes without attachments keep working; a share card that can't be redrawn is logged and drawn when next asked for.

To move a site's files into the bucket without taking any offline:

1. Add the `AWS_*` variables to `.env` and set `FILESYSTEM_DISK=media`, then restart. `media` writes new files to the bucket and reads a file the bucket doesn't have yet from `storage/app/private/`; deletes reach both.
2. Run `storage:upload`, which copies every file the bucket lacks (it can be run again). A file at least 8 MB, such as a guest's video, checks that large uploads reach the bucket.
3. Set `FILESYSTEM_DISK=s3` and restart. New files have gone to the bucket since step 1, so nothing is left behind. `s3` serves byte ranges of videos straight from the bucket, which `media` can't.

Files stored before sizes were recorded count as 0 bytes until `storage:measure` reads each one's size from storage. It fills only empty sizes and writes nothing else, so it can be run again, and lists rows whose file is missing rather than failing; run it by hand once after deploying the release that adds sizes. It first names the disk it reads (`s3` in production); expect "Measured N attachments" with N close to the number of attachments, and no table of missing files. It fails when the disk holds none of the files, as when it reads the wrong one: every row it looked for is missing and no row has a size yet (with `--all`, every row is missing). A run again after a few missing files succeeds and lists them. After rolling back to a release without sizes, during which guests may have replaced attachments, run `storage:measure --all`, which reads every row's size again.

`storage/app/private/` then holds only the old copies, which can be removed by hand once a backup holds the bucket's files. Voice notes and videos are not transcoded.

An attachment's file is deleted only after the database has let go of it, and a new upload is deleted again if its wish can't be saved, so a failure never leaves a wish pointing at a missing file. The one case that leaves something behind is a delete that fails after the database has changed: the file stays in storage with no wish pointing to it, and the app logs `The unused attachment … could not be deleted`. Such files lose nothing, and `storage:prune` finds them.

`storage:prune` lists the files in `invitations/{id}/` and `share-cards/{id}/` that nothing points to, with their sizes and why, and changes nothing; `storage:prune --move` moves those unchanged for 7 days into `pruned/{date}/{original key}` and deletes quarantines older than 30 days. It never looks at root `wishes/`, and lists the kept and complimentary invitations, whose files it never touches. It refuses to move anything, and fails, when the database has no invitations, when the disk holds a folder above the highest invitation id the database has given (as with an old database restored), when a file a row names is missing from the listing, when invitations' folders hold files but no row names any, when a slug the configuration keeps has no invitation, when the default disk is `media`, and when more than a quarter of the files in existing invitations' folders would move, which `--force` alone passes after a person has checked the list (folders of deleted invitations don't count toward it). `storage:prune --restore=2027-01-31` moves that day's quarantine back, leaving in it any file whose place has been taken since or whose invitation no longer exists. Each move is logged. Run it without `--move` first and compare its list with a backup. Deleting an invitation or an account deletes its rows, then its files for at most 10 seconds, so a request never waits on hundreds of them; anything left is logged as `Deleting the files of deleted invitations stopped …` with the invitations' ids, and is a folder of an invitation that no longer exists, which the next `storage:prune --move` quarantines. Attachments stored before invitations had folders, at root `wishes/`, go first; prune never looks there, so any left are logged by path, each in a line that ends `delete it by hand`, and are deleted by hand. A deleted account's files are thus gone at once in the usual case, and otherwise about 7 plus 30 days later, while the daily prune runs (a refused run moves nothing).

`storage:expire` applies the retention rule under Packages. It lists the kept and complimentary invitations whose period is over, which it never touches, the invitations due the notice (76 days after their period, with attachments to remove; with the number, size and the day they will be removed from) and those due removal (a notice delivered at least 14 days before, for the current period, and the period over for 90 days). It emails each notice, only to a confirmed address (an owner who changed their email and hasn't confirmed it is listed as waiting for a confirmed email, and is sent nothing, so nothing is removed), and stamps `files_notice_sent_at` only once the mailer accepted it; a bounce still counts, as the provider accepted it; a notice that fails is logged and sent by the next run, and the run fails. Removal clears the wishes' attachments and stamps `files_removed_at` in one transaction, then deletes the files; a file that can't be deleted is logged by path, and as no wish names it the next `storage:prune --move` quarantines it. While `STORAGE_EXPIRE` is off, the default, or the mailer isn't Resend or SES (or a failover through only those), as with `MAIL_MAILER=log`, it only lists and says `Nothing was sent or removed`, so a couple is never left untold: production keeps it off until Phase 11 brings a real mailer. A staging copy of production data must keep `STORAGE_EXPIRE` off or have its accounts' emails scrubbed.

### The schedule

`schedule:run` runs the two daily storage tasks, each only while its own setting is on, both off by default:

| Task | Runs while | When (UTC) | In Riyadh / Khartoum |
| --- | --- | --- | --- |
| `storage:prune --move --require-backup` | `STORAGE_PRUNE` is on and `BACKUP_PATH` is set | 01:00 | 04:00 / 03:00 |
| `storage:expire` | `STORAGE_EXPIRE` is on | 01:30 | 04:30 / 03:30 |

The scheduler reads every time in UTC. Both run once guests across the Gulf and Sudan have gone home from the night's weddings, an hour after the backup job below, and half an hour apart, so they never list the bucket at once.

There is no backup on the server unless a scheduled job runs `deploy/backup.sh`, so the scheduled prune requires one. `BACKUP_PATH` is the folder the script writes its dated backups into, `/home/forge/backups/invitation` for the `forge` user (the script's default, `~/backups/invitation`). With `--require-backup`, which the schedule always passes, `storage:prune --move` moves nothing and fails unless that folder holds a backup from the last 26 hours with `database.sqlite`, and with the files in the bucket (`FILESYSTEM_DISK=s3`) `bucket.tar.gz`. A backup is read by its folder's name, the time the script started. Without `BACKUP_PATH` the prune isn't scheduled at all. By hand, `storage:prune --move` doesn't check: a person runs it right after taking a backup.

The schedule never passes `--force`. A refused prune moves nothing and fails, and the scheduler reports it as an error (`storage:prune --move --require-backup failed`, `the process exited with status 1`) after the prune's own reason. It is refused again every day until a person looks. A notification when a task fails waits for Phase 11's mailer; until then, the log below is where failures show.

Each task holds a lock for 12 hours while it runs, so a run still going when the next is due is skipped, and a lock a crashed run left has expired before the next day's run. The lock needs a cache every run of the scheduler shares, as production's `CACHE_STORE=database` is. `schedule:list` shows what is scheduled and when it next runs. `schedule:clear-cache` releases a lock a crashed run left, but only for the tasks registered, those whose settings are on.

A setting is read by each minute's `schedule:run`, so no restart is needed: set `STORAGE_PRUNE=false` and nothing more is scheduled from the next minute. A run already going finishes; to stop one, find its `storage:prune` process and stop it.

On Forge, two scheduled jobs run as the `forge` user. First the backup, `0 0 * * *` (each night at midnight UTC):

```sh
cd /home/forge/owiesandisraa.space/current && deploy/backup.sh
```

Then the scheduler, every minute:

```sh
/home/forge/owiesandisraa.space/current/deploy/schedule.sh
```

`deploy/schedule.sh` makes `/home/forge/logs`, goes into `current` and runs `./target/release/wedding-invitation schedule:run --quiet`, appending its output to `/home/forge/logs/schedule.log`. The redirection is in the script because Forge adds its own (`> ~/.forge/scheduled-<id>.log 2>&1`) to the end of a job's command, which would override one written in the job, and keeps only the last run's output there. After adding the job, `crontab -l` as `forge` shows the real line. The binary reads `.env` from the directory it runs in, so it must start in `current`: from anywhere else it finds no settings and silently schedules nothing. `--quiet` writes nothing in a minute with no task due, and keeps each task's output and failures. `/home/forge/logs/schedule.log` is where a failed or refused run shows, with the command's own reason; its lines carry no timestamp, as a command writes its errors to the console rather than as log lines, so read them by their order, one night after another. Check it, and `schedule:list`, after the first nights.

Before turning `STORAGE_PRUNE` on in production, follow the steps, in order, in [Phase 8's plan](docs/phases/phase-8.md#production-step-by-step): a backup checked against the bucket, the nightly backup job seen to run on its own, the dry run compared file by file with a backup, the first `--move` by hand, the scheduler job, and only then the settings.

The scheduler reads times in UTC, and the server's clock should be too (`date` prints `UTC`). One missed night's backup is tolerated, as the one before is 25 hours old at the prune's time, within 26; from a second missed night the prune is refused, and the log says so.

If the backup job fails or is removed, set `STORAGE_PRUNE=false`; it takes effect from the next minute. `STORAGE_EXPIRE` stays off until Phase 11 brings a real mailer.

### On Laravel Forge

The `deploy/` folder has what Forge needs for a site that proxies Nginx to the app:

| File | Where it goes |
| --- | --- |
| `deploy/production.env.example` | The site's environment file, with `APP_KEY` filled in from `key:generate --show` |
| `deploy/forge-deploy.sh` | The site's deploy script |
| `deploy/nginx-location.conf` | The `location /` block of the site's Nginx configuration, and a `location /build/` that lets browsers keep the fingerprinted assets for a year |
| `deploy/backup.sh` | A Forge scheduled job each night, `0 0 * * *` (see [Backups](#backups)) |
| `deploy/schedule.sh` | A Forge scheduled job every minute (see [The schedule](#the-schedule)) |

The site uses Forge's zero-downtime deployments: each deploy builds in `releases/<id>` and switches `current` to it only when every step succeeds. The site's own `storage/app` holds the database and guests' attachments, and the deploy script links it into each release as `storage/app`, so the relative `DATABASE_URL` in the example reaches the same database from every release. Forge stops a deploy after ten minutes. Compiled crates are kept between releases (`build-dir` in `.cargo/config.toml`), so a deploy normally rebuilds only the app, but after a dependency or toolchain change everything is rebuilt and can take about that long; when a build will be that slow, run `cargo build --release --locked` once over SSH first. A deploy cut off after its migrations leaves the old release serving a newer database: deploy again. Forge's rollback only points `current` at the previous release, so restart the daemon afterwards; it doesn't undo migrations, so if the older code can't read the database, restore the backup taken before the deploy.

Nginx must accept uploads of 64 MB (`client_max_body_size` in `deploy/nginx-location.conf`). The server needs Rust 1.99 or newer (`rustup`) and Node 22.18 or newer for the `forge` user, and a daemon that runs `./target/release/wedding-invitation` from the site's `current` directory. The app trusts a proxy on `127.0.0.1`, so the per-guest rate limit sees each guest's own address; run it behind Nginx on the same server, not exposed directly. After the first deploy, create the couple's account over SSH, from the site's `current` directory, with `./target/release/wedding-invitation account:create`, and your own with `admin:create`.

### Moving a live single invitation onto the platform

The migration that adds invitations moves the existing site into an invitation named `owies-israa`, with the theme and every wish it had, their privacy choices, statuses and attachment paths unchanged; attachments stay where they are on disk. Its details are the ones the couple saved, or, if they never saved any, the ones the site has always shown, kept in the migration as they were.

The invitation's owner is never guessed, and is always a customer: administrators are not considered. With one customer account, that account owns it. With more than one, set `LEGACY_INVITATION_OWNER` to the owner's email address, and the migration stops if no customer account has it. It also stops if there are wishes but no account to own them, so create the account with `account:create` first. Accounts that exist when the roles arrive become customers with a confirmed email address. Whenever it stops, it says why and changes nothing. Only the owner can open the invitation in the dashboard afterwards; other accounts can't until accounts can share an invitation.

Guests who sent a wish before the move can still edit it from the same browser: their session is found under its old key, only for the invitation that wish belongs to, and moved to the new one. That needs the session cookie to keep its old name, `owies_israa_session`, which came from the old `APP_NAME`; `deploy/production.env.example` sets it with `SESSION_COOKIE`.

Before deploying it, and in this order:

1. Stop the app's daemon, so no guest writes while the backup is taken, and run `deploy/backup.sh`. This is required: a backup taken while guests write can hold a database and attachments from slightly different moments (see [Backups](#backups)), and the move must be undoable exactly. Check that the backup folder holds `database.sqlite` and `private.tar.gz` before going on.
2. Set `APP_URL` to the platform's domain, `INVITATION_DOMAINS` to the invitation's current domain, such as `owiesandisraa.space=owies-israa`, `SESSION_COOKIE=owies_israa_session`, and `LEGACY_INVITATION_OWNER` if there is more than one account (`sqlite3 storage/app/database.sqlite 'SELECT id, name, email FROM users'` lists them). Keep `APP_KEY` as it is: sessions and cookies are sealed with it.
3. Point the platform's domain at the server and add it to the site in Forge, with a certificate covering it and the invitation's domain. Only when invitations live on subdomains does the platform's domain also need a wildcard record and certificate.
4. Make sure the deploy script starts with `set -e`, as `deploy/forge-deploy.sh` does, then deploy.

The couple then sign in at the platform's `/login`, and the invitation's old `/admin` links take them there.

The platform is served at its own domain, `APP_URL=https://marhab.app`, as in `deploy/production.env.example`. In Forge, `marhab.app` is a site of its own with no deploys: its nginx passes every request to the app that owiesandisraa.space's site deploys and runs, so there is still one app and one database. The address the platform had before, `app.owiesandisraa.space`, redirects to it, and the wedding keeps its own domain. Its home page is the platform's own; sign-up stays closed.

Invitations are at `{slug}.marhab.app`. In Cloudflare, `marhab.app` and `*.marhab.app` are A records to the server, not proxied. In Forge, the `marhab.app` domain allows wildcard subdomains, with no `www` redirect (Forge allows none beside a wildcard; the app sends `www` to the platform), and its certificate is a Let's Encrypt one for `marhab.app` and `*.marhab.app`, checked over DNS. Forge's form for it gives a CNAME, `_acme-challenge.marhab.app` to a `verify-….ssl.on-forge.com` name of Forge's, which stays in Cloudflare, not proxied, so Forge can renew the certificate. No Cloudflare token is involved.

To undo the move, stop the daemon, check out and build the `main` commit from before the release, restore the backup's `database.sqlite` and `private/` into `storage/app/`, put back the old `.env`, and start the daemon.

### Backups

`deploy/backup.sh` copies the database and every attachment into a dated folder: the server's own files as `private.tar.gz` and, when a bucket is configured, the bucket's as `bucket.tar.gz`. The bucket's files come from a copy kept in `~/backups/invitation/bucket`, which `storage:download` brings up to date each time, removing files the bucket no longer has. A backup whose bucket download fails still holds the rest, and the script exits with an error under `~/backups/invitation` (or the folder given as its argument) and deletes backups older than 30 days (`KEEP_DAYS`). It uses SQLite's own backup, because the database runs in WAL mode and a plain file copy can miss the latest wishes, so it is safe to run while guests are using the site. The server needs the `sqlite3` command (`sudo apt install sqlite3`); the script stops at once without it, and makes `storage/app/private` if it is missing, as on a site whose files are all in the bucket. It prints the dated folder last and exits with 0 only when everything was copied: a failed bucket download still leaves a `bucket.tar.gz`, of the copy as it was, so check the exit status and that `storage:download`'s line, `Copied X of N files from the bucket, …`, came before it.

On Forge, add a scheduled job that runs it each night, `0 0 * * *`, as the `forge` user (until one is added, backups are only those taken by hand):

```sh
cd /home/forge/<site>/current && deploy/backup.sh
```

The scheduled prune requires a backup from it (see [The schedule](#the-schedule)).

The database is copied before the attachments, so a backup taken while guests are writing may hold an attachment uploaded between the two copies that no wish in the copied database points to. That file is harmless. The other order would be worse: a wish in the backup could point to an attachment the backup doesn't hold.

Backups on the same server are lost with the server, so copy `~/backups/invitation` somewhere else too, for example with `rclone` to object storage.

To restore a backup, stop the app's daemon, then from the site's `current` directory (its `storage/app` is the shared one):

```sh
backup=~/backups/invitation/<folder>
cp "$backup/database.sqlite" storage/app/database.sqlite
rm -f storage/app/database.sqlite-wal storage/app/database.sqlite-shm
rm -rf storage/app/private && tar -xzf "$backup/private.tar.gz" -C storage/app
```

With the files in the bucket, also put the backup's files back into it (files already there are left alone; files added after the backup stay, with nothing pointing to them):

```sh
mkdir -p /tmp/restore && tar -xzf "$backup/bucket.tar.gz" -C /tmp/restore
./target/release/wedding-invitation storage:upload --from=/tmp/restore/bucket
```

and start the daemon again. Remove the `-wal` and `-shm` files: left behind, they belong to the old database and SQLite would apply them to the restored one.
