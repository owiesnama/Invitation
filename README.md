# Owies & Israa — Wedding Invitation

A small [Laravel for Rust](https://laravel.com/rust) application that serves the wedding invitation and collects guests' wishes in a SQLite database, with a password-protected panel for the couple to read and moderate them. Pages are Inertia + Vue 3 components styled with Tailwind CSS.

- **`/`** — the bilingual (Arabic / English) invitation: countdown, venue, calendar link, music, and the wishes wall.
- **`POST /wishes`** — a guest sends a wish (name + message) without an account. It is stored as *pending* and its ID is kept in the guest's server-side session, so each browser session has one wish. A second POST from the same session is refused.
- **`PATCH /wishes/mine`** — the guest edits that wish from the same browser while the session lasts. The wish is found from the session only and goes back to *pending*. A new browser or an expired session cannot edit it. Both routes share a limit of 6 attempts a minute per visitor.
- **Media** — a wish may carry one photo (JPEG, PNG or WebP, up to 10 MB), one voice note (up to 10 MB) or one video (MP4, WebM or MOV, up to 50 MB). Guests record voice notes (2 minutes) and videos (30 seconds) in the page, or pick a file with their phone's chooser. Files are stored privately in `storage/app/private/wishes` and served through `GET /wishes/{wish}/media`. `DELETE /wishes/mine/media` removes a guest's own attachment.
- **`/admin`** — sign in to see every message, filter by status, approve, decline, or delete. Only approved wishes appear on the invitation. A wish's media is approved separately from its text, and is public only when both are approved; until then only its sender and the couple can open it.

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

## Changing the wedding details

Names, families, date, times, venue and the map link live in `src/support/wedding.rs` and reach the page as typed props. The start and end times are still placeholders.

Texts and translations are in `resources/js/invitation/translations.ts`. The colour and font tokens are in `resources/css/app.css`; the invitation's ornamental styles are in `resources/css/invitation.css`.

## Admin accounts

Every account can moderate wishes, and accounts can only be created with `admin:create` on the server. There is no sign-up page.

## Layout

| Path | What it holds |
| --- | --- |
| `src/routes/web.rs` | All routes |
| `src/http/handlers/invitation.rs`, `wishes.rs` | The public page and the guest wish form |
| `src/http/handlers/admin/` | Admin sign-in and wish moderation |
| `src/models/wish.rs` | The `Wish` model and its status |
| `src/support/wedding.rs` | The wedding details |
| `src/console/create_admin.rs` | The `admin:create` command |
| `database/migrations/` | Schema, including the `wishes` table |
| `resources/js/pages/` | Inertia pages: `Invitation.vue`, `Admin/Login.vue`, `Admin/Wishes.vue` |
| `resources/views/app.html` | The Inertia root view |
| `tests/` | Feature tests (`cargo test`) |

## Deploying

Run `npm run build` and `cargo build --release`, then run `target/release/wedding-invitation` from the project directory with a production `.env`. The app needs `resources/views/`, `public/` (including `public/build/`) and a writable `storage/` next to it, and listens on `127.0.0.1:8000`. `storage/app/database.sqlite` and `storage/app/private/` hold every guest message and attachment; back them up as described below. Attachments are not transcoded or resized, so watch the server's free disk space.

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
