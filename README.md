# Owies & Israa — Wedding Invitation

A small [Laravel for Rust](https://laravel.com/rust) application that serves the wedding invitation and collects guests' wishes in a SQLite database, with a password-protected panel for the couple to read and moderate them.

- **`/`** — the bilingual (Arabic / English) invitation: countdown, venue, calendar link, music, and the wishes wall.
- **`POST /wishes`** — a guest leaves one wish (name + message). It is stored as *pending*; editing it later sends it back for approval. Limited to 6 requests a minute per visitor.
- **`/admin`** — sign in to see every message, filter by status, approve, decline, or delete. Only approved wishes appear on the invitation.

## Running it

Requires Rust 1.99 or newer.

```sh
cp .env.example .env
cargo run -- key:generate      # writes APP_KEY into .env
cargo run -- migrate           # creates storage/app/database.sqlite
cargo run -- admin:create      # asks for a name, email and password
cargo run                      # http://127.0.0.1:8000
```

`cargo run -- db:seed` adds a few sample wishes for local development. `admin:create` also accepts `--name`, `--email` and `--password` for scripted setups.

## Changing the wedding details

Names, families, date, times, venue and the map link live in the `CONFIG` block at the bottom of `resources/views/invitation.html`. Views are read at runtime, so no rebuild is needed. The start and end times are still placeholders.

Texts and translations are in `public/js/invitation.js` (the `T` object); styles are in `public/css/`.

## Layout

| Path | What it holds |
| --- | --- |
| `src/routes/web.rs` | All routes |
| `src/http/handlers/invitation.rs`, `wishes.rs` | The public page and the guest wish endpoint |
| `src/http/handlers/admin/` | Admin sign-in and wish moderation |
| `src/models/wish.rs` | The `Wish` model and its status |
| `src/console/create_admin.rs` | The `admin:create` command |
| `database/migrations/` | Schema, including the `wishes` table |
| `resources/views/` | Invitation and admin templates |
| `tests/` | Feature tests (`cargo test`) |

## Deploying

Build with `cargo build --release` and ship the binary together with `resources/views/`, `public/`, a writable `storage/` directory and a production `.env` (`APP_ENV=production`, `APP_DEBUG=false`, its own `APP_KEY`, and `APP_URL` set to the public address). Run `migrate` and `admin:create` once on the server. Keep `storage/app/database.sqlite` backed up — it holds every guest message.
