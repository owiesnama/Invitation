# Owies & Israa — Wedding Invitation

A small [Laravel for Rust](https://laravel.com/rust) application that serves the wedding invitation and collects guests' wishes in a SQLite database, with a password-protected panel for the couple to read and moderate them. Pages are Inertia + Vue 3 components styled with Tailwind CSS.

- **`/`** — the bilingual (Arabic / English) invitation: countdown, venue, calendar link, music, and the wishes wall.
- **`POST /wishes`** — a guest sends a wish (name + message) without an account. It is stored as *pending* and its ID is kept in the guest's server-side session, so each browser session has one wish. A second POST from the same session is refused.
- **`PATCH /wishes/mine`** — the guest edits that wish from the same browser while the session lasts. The wish is found from the session only and goes back to *pending*. A new browser or an expired session cannot edit it. Both routes share a limit of 6 attempts a minute per visitor.
- **Media** — a wish may carry one photo (JPEG, PNG or WebP, up to 10 MB), one voice note (up to 10 MB) or one video (MP4, WebM or MOV, up to 50 MB). Guests record voice notes (2 minutes) and videos (30 seconds) in the page, or pick a file with their phone's chooser. Files are stored privately in `storage/app/private/wishes` and served through `GET /wishes/{wish}/media`. `DELETE /wishes/mine/media` removes a guest's own attachment.
- **Public or private** — the guest chooses, separately for the message and for the attachment, whether it may appear on the wishes wall. Both are public unless unticked. A private message or attachment is only ever seen by the couple.
- **`/admin`** — sign in to see every message, filter by status, approve, decline, or delete. A message and its attachment are approved separately, and each appears on the invitation once its guest made it public and the couple approved it. Private messages need no moderation and are listed under their own tab. Until an attachment is public, only its sender and the couple can open it.

## Running it

Requires Rust 1.99 or newer and Node 22.18 or newer.

```sh
cp .env.example .env
npm install
cargo run -- key:generate      # writes APP_KEY into .env
cargo run -- migrate           # creates storage/app/database.sqlite
cargo run -- admin:create      # asks for a name, email and password
npm run dev                    # app on http://127.0.0.1:8000 with Vite hot reload
```

To run without the Vite dev server, build the assets once with `npm run build` and start the app with `cargo run`.

`cargo run -- db:seed` adds a few sample wishes for local development. `admin:create` also accepts `--name`, `--email` and `--password` for scripted setups.

## Themes

The invitation's whole design is a theme, and the library holds twenty: Gold, Minimal white, Emerald night, Blush floral, Sudanese heritage, Art deco, Andalusian courtyard, Desert dusk, Red Sea, Olive grove, Lavender field, Burgundy velvet, Bold modern, Kraft & twine, Peacock, Nubian colours, Celestial, Pearl, Ink & parchment and Letterpress. Sign in and open `/admin/theme` to preview one and make it the theme guests see; the change takes effect at once.

Each theme is a folder in `resources/js/themes/` that the app discovers by itself. See [`resources/js/themes/README.md`](resources/js/themes/README.md) to add one.

## Changing the wedding details

Everything the invitation says is edited at `/admin/theme`, next to the theme: the couple's names and families, the occasion's title, the invitation wording, the blessing and closing line, the day and time zone, the agenda (each item with its title, times, place, address and map link) and notes on dress code and RSVP. Each is written in Arabic and English; wording left blank in one language disappears from the invitation in that language.

A phone-sized preview beside the form shows the chosen theme with the details as they are typed, before they are saved. Guests see nothing until the couple press **احفظ وانشر للضيوف** (save and publish). The countdown runs to the first agenda item's start, and the link preview card that messaging apps show follows the saved details too.

The details are stored as JSON in the `settings` table. Until the couple save any, the invitation shows the first draft in `src/support/wedding.rs`.

The picture in the link preview (`/og-card.jpg`) is drawn by the server from the active theme's `og.svg` and the saved details. It is redrawn when the couple choose a theme or save the details, and the page links it with a version in the URL, so messaging apps fetch the new card instead of a cached one. The admin page shows the card under the previewed theme. Cards are kept in `storage/app/private/share-cards/`, and the fonts they are drawn with are in `resources/fonts/`.

The interface's own texts and translations are in `resources/js/invitation/translations.ts`. The default colour and font tokens are in `resources/css/app.css`; each theme sets its own in its `theme.css`.

## Admin accounts

Every account can moderate wishes, and accounts can only be created with `admin:create` on the server. There is no sign-up page.

## Layout

| Path | What it holds |
| --- | --- |
| `src/routes/web.rs` | All routes |
| `src/http/handlers/invitation.rs`, `wishes.rs` | The public page and the guest wish form |
| `src/http/handlers/admin/` | Admin sign-in and wish moderation |
| `src/models/wish.rs` | The `Wish` model and its status |
| `src/support/wedding.rs` | The wedding details, their validation and storage, and the link preview card |
| `src/support/share_card.rs` | Draws the share card picture from a theme's `og.svg` |
| `resources/fonts/` | Fonts the share cards are drawn with |
| `src/console/create_admin.rs` | The `admin:create` command |
| `database/migrations/` | Schema, including the `wishes` table |
| `resources/js/pages/` | Inertia pages: `Invitation.vue`, `Admin/Login.vue`, `Admin/Wishes.vue`, `Admin/Theme.vue` |
| `resources/js/themes/` | The theme library, one folder per theme |
| `src/support/themes.rs` | Reads the theme library and remembers the couple's choice |
| `resources/views/app.html` | The Inertia root view |
| `tests/` | Feature tests (`cargo test`) |

## Deploying

Run `npm run build` and `cargo build --release`, then run `target/release/wedding-invitation` from the project directory with a production `.env`. The app needs `resources/views/`, each theme's `resources/js/themes/*/theme.json` and `og.svg`, `resources/fonts/`, `public/` (including `public/build/`) and a writable `storage/` next to it, and listens on `127.0.0.1:8000`. `storage/app/database.sqlite` and `storage/app/private/` hold every guest message and attachment; back them up as described below. Attachments are not transcoded or resized, so watch the server's free disk space.

### On Laravel Forge

The `deploy/` folder has what Forge needs for a site that proxies Nginx to the app:

| File | Where it goes |
| --- | --- |
| `deploy/production.env.example` | The site's environment file, with `APP_KEY` filled in from `key:generate --show` |
| `deploy/forge-deploy.sh` | The site's deploy script |
| `deploy/nginx-location.conf` | The `location /` block of the site's Nginx configuration |

Nginx must accept uploads of 64 MB (`client_max_body_size` in `deploy/nginx-location.conf`). The server needs Rust 1.99 or newer (`rustup`) and Node 22.18 or newer for the `forge` user, and a daemon that runs `./target/release/wedding-invitation` from the site directory. The app trusts a proxy on `127.0.0.1`, so the per-guest rate limit sees each guest's own address; run it behind Nginx on the same server, not exposed directly. After the first deploy, create the admin account over SSH with `./target/release/wedding-invitation admin:create`.

### Backups

`deploy/backup.sh` copies the database and every attachment into a dated folder under `~/backups/invitation` (or the folder given as its argument) and deletes backups older than 30 days (`KEEP_DAYS`). It uses SQLite's own backup, because the database runs in WAL mode and a plain file copy can miss the latest wishes, so it is safe to run while guests are using the site. The server needs the `sqlite3` command (`sudo apt install sqlite3`).

On Forge, add a daily scheduled job that runs, as the `forge` user:

```sh
cd /home/forge/<site> && deploy/backup.sh
```

Backups on the same server are lost with the server, so copy `~/backups/invitation` somewhere else too, for example with `rclone` to object storage.

To restore a backup, stop the app's daemon, then from the site directory:

```sh
backup=~/backups/invitation/<folder>
cp "$backup/database.sqlite" storage/app/database.sqlite
rm -f storage/app/database.sqlite-wal storage/app/database.sqlite-shm
rm -rf storage/app/private && tar -xzf "$backup/private.tar.gz" -C storage/app
```

and start the daemon again. Remove the `-wal` and `-shm` files: left behind, they belong to the old database and SQLite would apply them to the restored one.
