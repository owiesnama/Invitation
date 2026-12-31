# Phase 8 plan: media and storage

Status: proposed on 2026-12-31; awaiting approval. Covers backlog items P8-2 to P8-6 and requirements MED-1 to MED-6.

The goal is that every invitation's files are its own, checked, private where they should be, removed when nothing needs them, and limited by its package, so storage costs are predictable.
- **Limits:** the package's `storage_megabytes` (Basic 500 MB, Standard 2 GB, Premium 5 GB), recorded in Phase 5, is enforced from this phase, through `Allowance`.
- **Cleanup:** files nothing points to, and guests' attachments some time after an invitation expires, are deleted by a command that only reports until told to delete.

P8-1 is done: files are in the private Cloudflare R2 bucket `owiesandisraa-invitations` (#29). Owies & Israa's invitation, with its 49 wishes and their files, must lose nothing: no file in the bucket is moved, and none is deleted without a backup and a dry run first.

## What exists today

| Today | Where |
| --- | --- |
| Production stores files in the R2 bucket (`FILESYSTEM_DISK=s3`); the `media` disk reads files still on the server while `storage:upload` copies them up. The bucket is never public: every file is served through the app | `src/config/filesystems.rs`, `src/console/stored_files.rs`, README |
| `deploy/backup.sh` mirrors the bucket into `~/backups/invitation/bucket` with `storage:download`, which removes files the bucket no longer has, and keeps a dated `bucket.tar.gz` for 30 days (`KEEP_DAYS`) | `deploy/backup.sh`, `src/console/stored_files.rs` |
| Guests' attachments are stored at `invitations/{id}/wishes/{random}.{ext}`. Owies & Israa's attachments from before invitations existed are at `wishes/{random}.{ext}` at the bucket's root; their rows point there and they are served and deleted through them | `wishes::store_media`, `tests/legacy_migration.rs` |
| The couple's photo is `invitations/{id}/photo-{version}.jpg`, decoded, turned upright, scaled to 2000 px and saved as a JPEG without metadata, within a decoding budget. Share cards are `share-cards/{id}/{theme}-{version}.jpg`, and stale ones are deleted when redrawn | `src/support/photos.rs`, `src/support/share_card.rs` |
| A guest's attachment is accepted when the type read from its first bytes (`UploadedFile::content_type`) suits its kind: JPEG, PNG or WebP; any `audio/*`, or MP4 or WebM; MP4, WebM or MOV. It is stored as sent, with its metadata (a phone photo's location included). Photos and voice notes may be 10 MB, videos 50 MB, the form 64 MB (`LimitUploads`) | `MediaKind::accepts`, `max_megabytes`, `src/routes/web.rs` |
| A voice note may be an MP4 or WebM with a picture, so a video can be sent as one under a package without videos | comment in `wishes::store_media` |
| `Allowance::media()` gives the attachments the package allows; nothing counts bytes, and no file's size is recorded | `src/models/entitlement.rs` |
| Guests see an attachment once it is public and approved, and the guest who sent it sees it before then; the couple see all from the dashboard, behind `InvitationPolicy` and scoped bindings. An expired or unpublished invitation answers 404. No cache header is set | `src/http/handlers/wish_media.rs`, `dashboard/wish_media.rs` |
| Replacing or removing an attachment or photo, deleting a wish, an invitation or an account deletes the files after the rows, and logs a failed delete. Nothing finds the files those failures leave | `wishes::delete_unused`, `Invitation::delete_files` |
| Expired invitations keep their dashboard, wishes and files indefinitely. There is no scheduler: the backup is a Forge cron job | `src/models/invitation.rs`, README |
| Music is one of four built-in pieces; nothing is uploaded | `resources/js/invitation/music.ts` |

So MED-1 holds for everything new, and MED-4 mostly holds. This phase adds sizes, limits, deeper checks, cleanup and the usage shown to the couple.

## Design

### Where files live (MED-1)

- **New files keep today's layout:** everything of an invitation under `invitations/{id}/`, and its share cards under `share-cards/{id}/`.
- **Owies & Israa's early attachments stay at `wishes/`.** Their rows point to them, so they are counted, served and deleted like any other. Moving them would rewrite live production keys for no guest-visible gain; see [Decisions to confirm](#decisions-to-confirm).
- Share cards are drawn by the platform, can be redrawn at any time, and don't count towards storage.

### Counting bytes (P8-2, P8-6)

- **Each stored file records its size:** `wishes.media_bytes` and `invitations.photo_bytes`, written with the path, from the bytes actually stored.
- **Usage is summed, not kept in a counter:** `Invitation::storage_used()` is one query, the photo's bytes plus `SUM(media_bytes)` of its wishes grouped by `media_kind`, on the existing `invitation_id` index. An invitation has at most a few hundred wishes, so there is no counter to drift after a failed write, a deleted wish or a cleanup.
- **Existing files** are measured once by `storage:measure`, which reads each row's file size with `storage::size` (the framework's `docs/filesystem.md`, "File metadata") and fills the empty columns. It only writes sizes, can be run again, and lists rows whose file is missing rather than failing. Until measured, a file counts as 0 bytes.

### Limits (P8-2, MED-2)

- **`Allowance` answers every storage question**, so no handler reads `storage_megabytes`:
  - `storage_limit()`, the package's bytes or `None`, for showing;
  - `has_room(used, bytes)`, whether a new file of `bytes` fits;
  - `upload_limit(kind)`, the largest file of a kind. It stays 10 MB for photos and voice notes and 50 MB for videos in every package; `MediaKind::max_megabytes` moves behind it.
- **Guests:**
  - a wish whose attachment doesn't fit is refused at `media` with `storage_full`, in both languages, and the guest can send it without the attachment; the text is never refused for storage;
  - the page's allowed attachments are empty once the invitation's storage is full, so the form offers none. Guests are never told how much is used;
  - a replacement is checked against the usage less the file it replaces.
- **The couple:** a new photo is checked the same way, less the photo it replaces; removing anything is always accepted. A full invitation keeps every file it has.
- **Two uploads at the same moment** can pass the limit by one file, as with wishes. A video is at most 50 MB, about 2.5% of Standard.
- **Without a package**, `Allowance` allows everything, as in Phase 5; guests can't reach an unpublished invitation, so only the couple's photo is stored. Owies & Israa's complimentary package has no limit.

### Checking content (P8-3, MED-3)

The first bytes are already read (`UploadedFile::content_type`, `docs/requests.md`); this phase checks that the rest is what they claim. The checks are in `src/support/media.rs`, beside `photos.rs`, with no new dependency.

| Kind | Accepted | Checked by |
| --- | --- | --- |
| Photo | JPEG, PNG, WebP | Decoded by `Photo::prepare`, as the couple's photo is; a file that doesn't decode is refused as `unreadable` |
| Voice note | MP4 (M4A), WebM, Ogg, MP3, WAV, the types browsers record and phones' choosers offer | MP4: its top-level boxes start with `ftyp`, include `moov`, and their sizes add up to the file. WebM: an EBML header whose DocType is `webm`. Ogg, MP3 and WAV: their headers (`OggS`, an ID3 tag or frame sync, `RIFF…WAVE`). An MP4 with a `vide` track or a WebM with a video track is refused, so a video can't come in as a voice note |
| Video | MP4, WebM, MOV | The same MP4 and WebM structure checks |

- `MediaKind::accepts` narrows `audio/*` to the types above.
- Nothing is played or decoded beyond the containers: decoding sound or video needs ffmpeg, which the server doesn't have.
- A refused file is logged with the type it was read as, so a phone whose recordings are refused shows up.

### Compression (P8-3)

- **Guests' photos are stored as the couple's photo is**: upright, at most 2000 px, JPEG at quality 85, without metadata. A 3 to 8 MB phone photo becomes well under 1 MB, and the guest's location no longer travels with it. They use the same decoding budget, one at a time.
- **Voice notes and videos are stored as sent.** They are already compressed (Opus, AAC, H.264), and transcoding would need ffmpeg and a queue worker (production runs `QUEUE_CONNECTION=sync`).
- **Files already stored** are never rewritten.

### Private media (P8-4, MED-4)

- **Who sees an attachment** stays as today: everyone once the guest made it public and the couple approved it; before that, or if private, only the couple and the guest who sent it, from the same browser session.
- **No cache keeps a copy:** wish media is served with `Cache-Control: private, no-cache` (`with_header`, `docs/responses.md`), so neither a proxy nor Cloudflare in front of a domain of its own holds a file the couple then reject or a guest makes private. The couple's photo and share cards are part of the public page and keep their own caching.
- **No link reaches the bucket:** files are never served by presigned `temporary_url`s (`docs/filesystem.md`, "Temporary URLs"), which would outlive a moderation change. Every request goes through a handler that checks it.
- **Tests cover every route and state:** each of public, private, pending and rejected media, through the guest route as a stranger, as the sender and from another invitation's host, and through the dashboard as the owner, another account and signed out; and on an expired, archived and unpublished invitation.
- Administrators reach no attachments until Phase 10, with its audit log.

### Orphaned files (P8-5, MED-5)

- **`storage:prune`** lists the files nothing points to, with their sizes, and deletes them only with `--delete`. An orphan is:
  - a file under `invitations/{id}/wishes/` that no wish's `media_path` names;
  - an `invitations/{id}/photo-*.jpg` other than the invitation's `photo`;
  - a file in `share-cards/{id}/` other than the current card;
  - anything under `invitations/{id}/` or `share-cards/{id}/` when invitation `{id}` doesn't exist.
- **It never deletes**:
  - a file less than a day old (`storage::last_modified`), which may be an upload whose row is still being written;
  - anything outside those folders, such as `wishes/`, which it lists as unknown for a person to check;
  - a file of an invitation `Hosts::is_kept` protects, which it lists for a person to remove by hand.
- **It refuses to delete** if the database has no invitations, or if more than a quarter of the bucket's files would go, unless given `--force`: a misread database must not empty the bucket.
- Each deletion is logged. A deleted file stays in the dated backups for `KEEP_DAYS`.

### Retention after expiry (P8-5, MED-5, NFR-7)

An expired invitation keeps its dashboard and wishes (Phase 4). Its guests' attachments are what cost storage.

- **Guests' attachments are kept for 90 days after `expires_at`.** Buying again before then moves `expires_at`, so nothing is removed.
- **What stays:** the wishes' names and messages, the couple's photo and the share card, until the couple delete the invitation or their account. They are small, and the invitation can be brought back with a new package.
- **Removal** is part of `storage:prune`: for each invitation expired more than 90 days, not kept, and not yet cleared, it clears the wishes' media columns and sets `invitations.files_removed_at` in one transaction, then deletes the files, as every delete does today. The dashboard then says when the attachments were removed.
- **The couple are told:** the dashboard shows the date the attachments will be removed from expiry on, and one email (Arabic, then English, `src/mail.rs`) goes 14 days before, recorded in `invitations.files_notice_sent_at`.
- **Downloading first:** the dashboard offers all of an invitation's attachments as one ZIP (`dashboard/media_archive.rs`), written to a temporary file on the server and served with `storage::download`, one at a time per invitation.
- The rules are written into the README and the package panel.

### Running it on a schedule

- **The framework's scheduler** (`docs/scheduling.md`) runs `storage:prune --delete` daily with `without_overlapping`, which works with production's `CACHE_STORE=database`. It needs one cron entry, `schedule:run` every minute, added beside the backup's in Forge.
- **The schedule is only switched on after a dry run in production** (below). Until then the task is not registered.

### Usage for the couple (P8-6, MED-6)

- **The invitation's page in the dashboard** shows the storage used, in the reader's digits, as a bar against the package's limit («٣١٢ م.ب من ٢ غ.ب»), split into photos, voice notes and videos. Without a limit it shows the usage alone.
- **Near the limit:** from 80% it says so; when full, it says guests can no longer attach files and offers an upgrade, as the package panel does.
- **`package:list`** shows each invitation's usage for the operator.
- At 360 px the bar and its labels fit without horizontal scrolling (NFR-4).

### Production, step by step

1. Run `deploy/backup.sh` and check that `bucket.tar.gz` holds as many files as the bucket.
2. Deploy the measuring pull request and run `storage:measure`. It writes only sizes; the previous binary ignores the columns.
3. Deploy cleanup and run `storage:prune` without `--delete`. Compare its list with the backup: no file a wish of `owies-israa` names may be listed, and `wishes/` appears only as unknown.
4. Only then run it with `--delete`, and switch on the schedule.

## Database changes

| Migration | Change |
| --- | --- |
| `add_media_bytes_to_wishes_table` | `wishes.media_bytes`, a nullable integer |
| `add_storage_columns_to_invitations_table` | `invitations.photo_bytes`, nullable; `files_notice_sent_at` and `files_removed_at`, nullable timestamps |

They only add nullable columns, so the previous release's binary still runs on the migrated database, and rolling back loses nothing but the sizes.

## Routes

- `GET /dashboard/invitations/{invitation}/media-archive`, by `dashboard::media_archive::show`, behind `InvitationPolicy` and scoped bindings like its siblings.
- The dashboard's invitation page (`dashboard::wishes::index`) gets a `storage` prop: used, by kind, the limit, and the removal date. The guest page's allowed attachments also follow the storage left.
- Console: `storage:measure` and `storage:prune [--delete] [--force]`; the scheduled task.

## Affected files

| File | Change |
| --- | --- |
| `src/models/entitlement.rs` | `Allowance::storage_limit`, `has_room`, `upload_limit` |
| `src/models/wish.rs`, `src/models/invitation.rs` | `media_bytes`, `photo_bytes`, `storage_used`, retention dates, sizes on copy |
| `src/http/handlers/wishes.rs` | Sizes, the storage check, photos through `Photo`, the content checks |
| `src/http/handlers/wish_media.rs`, `dashboard/wish_media.rs` | `Cache-Control` |
| `src/http/handlers/dashboard/photos.rs`, `dashboard/wishes.rs` | The photo's size and room; the `storage` prop |
| `src/http/handlers/dashboard/media_archive.rs`, `src/routes/web.rs` | New: the ZIP of attachments |
| `src/support/media.rs` | New: the audio and video structure checks |
| `src/console/stored_files.rs`, `src/console/packages.rs` | `storage:measure`, `storage:prune`; usage in `package:list` |
| `src/app.rs` | The scheduled task |
| `src/mail.rs`, `resources/views/mail/` | The 14-day notice |
| `resources/js/pages/Dashboard/Wishes.vue`, `lifecycle/StoragePanel.vue`, `PackagePanel.vue` | Usage, warnings, removal date, the archive link |
| `resources/js/components/WishForm.vue`, `WishMediaPicker.vue`, `translations.ts`, `resources/js/types.ts` | `storage_full`, `unreadable`, the new props |
| `tests/` | The scenarios below; fixture recordings from Chrome, Safari and Firefox |
| `README.md`, `AGENTS.md`, `deploy/`, `docs/backlog.md`, this file | Limits, retention, the commands, the cron entry |

## Acceptance criteria

- Each invitation's usage counts only its own files, and matches the bytes stored.
- Guests can't attach a file that would take an invitation past its package's storage, and can still send their wish without it; the couple can't upload a photo that doesn't fit, and can always remove files.
- A file whose content isn't the kind claimed is refused, including a renamed file, a truncated MP4 and a video sent as a voice note.
- New guests' photos are stored without metadata and at most 2000 px.
- Private and unapproved media are served only to the couple and the sender, never cached by a shared cache, and never from another invitation's host.
- `storage:prune` without `--delete` changes nothing; with it, it removes orphans older than a day and nothing else, and refuses when the database is empty or a quarter of the bucket would go.
- Guests' attachments of an invitation expired more than 90 days are removed, after a notice 14 days before; its wishes' text, photo and dashboard remain.
- The couple see their usage against the limit, in Arabic and English, at 360 px.
- Owies & Israa's invitation keeps every wish and every file, has no limit, and is never cleaned by the schedule.

## Test scenarios

- `storage:measure` on rows with files, a missing file and already measured rows; run twice.
- Usage with a photo, each kind of attachment, a replaced attachment and a deleted wish; two invitations side by side.
- Guests at the limit: a wish with an attachment that doesn't fit, the same without it, a replacement that fits only less the old file, and the page offering no attachments when full. The couple's photo at the limit and its removal.
- An upgrade raising the limit; a complimentary invitation with no limit.
- Content: a PNG renamed `.mp4`, a truncated MP4, an MP4 voice note with a video track, a WebM voice note with one, an HTML file named `.jpg`, a photo that doesn't decode, and real recordings from each browser accepted.
- A guest photo with location metadata, stored without it and scaled.
- Media responses' `Cache-Control`, and each access case listed under [Private media](#private-media-p8-4-med-4).
- `storage:prune` with each kind of orphan, a file less than a day old, files under `wishes/`, a kept invitation's orphan, an empty database, more than a quarter of the bucket orphaned, with and without `--force`.
- Retention with `app.travel_to`: 76 days after expiry (the notice, sent once), 90 days (removal), a renewal before then (nothing removed), and a kept invitation (nothing).
- The ZIP for the owner, another account and signed out; an invitation without attachments.
- Tenancy: one invitation's usage, prune and retention never touch another's files.
- The migrations and `storage:measure` on a copy of the production database and bucket listing: nothing but sizes changes.

## Pull requests

1. **Measuring and usage** (P8-6): the columns, sizes written on upload, `storage:measure`, `storage_used`, the storage panel and `package:list`.
2. **Storage limits** (P8-2): `Allowance`'s storage and upload limits, guests and the couple at the limit.
3. **Content checks and photo compression** (P8-3): `src/support/media.rs`, narrowed types, guests' photos through `Photo`.
4. **Private media** (P8-4): cache headers and the access tests.
5. **Orphaned files** (P8-5): `storage:prune` with its guards, then the production dry run.
6. **Retention after expiry** (P8-5): removal, the notice, the ZIP, the scheduler and its cron entry.
7. **Browser check and docs.**

Each follows the usual process: a review, the fixes, green CI, then merged into `saas`. It is released to `main` with your approval, and the steps under [Production, step by step](#production-step-by-step) run with each release.

## Decisions to confirm

| Decision | Proposed |
| --- | --- |
| Counting bytes | Each file's size on its row, summed per invitation; no running counter |
| Upload size per file | Fixed for every package: 10 MB photos and voice notes, 50 MB videos; packages differ in total storage |
| At the limit | Guests' attachments refused, their text accepted; the couple can always remove; nothing deleted for being over |
| Owies & Israa's early files at `wishes/` | Left where they are, counted through their rows; never moved or pruned automatically |
| Guests' photos | Re-encoded like the couple's photo: upright, 2000 px, JPEG 85, no metadata; existing files untouched |
| Video and voice transcoding | None; checked by container structure only |
| Who sees private media | The couple and the guest who sent it, as today |
| Retention after expiry | Guests' attachments kept 90 days after expiry, with a notice 14 days before; texts, photo and dashboard kept until deleted |
| Download before removal | One ZIP of the attachments from the dashboard |
| Orphan cleanup | `storage:prune`, a dry run by default; files older than a day; refuses on an empty database or more than a quarter of the bucket |
| Running it | The framework's scheduler, daily, switched on only after a dry run in production has been checked |

## Risks

- **Deleting Owies & Israa's files.** A backup comes first; `storage:prune` reports until told to delete, never touches `wishes/` or a kept invitation, and refuses on an empty database or a large share of the bucket. Dated backups keep deleted files for 30 days.
- **A size missing or wrong.** Usage is summed from rows, so a failed write can't leave a counter behind; `storage:measure` fills and reports what's missing.
- **Real recordings refused.** The structure checks are tested on fixtures recorded by Chrome on Android, Safari on iPhone and Firefox, and a refusal logs the type read.
- **Decoding guests' photos under load.** They share the photo budget, one at a time; a wedding day's burst waits briefly rather than exhausting memory.
- **Backups growing with storage.** Each day's `bucket.tar.gz` holds the whole bucket, which with many 2 to 5 GB invitations becomes costly. The backup scheme needs revisiting before launch (NFR-6); this phase only measures it.
- **A limit enforced only in the browser.** The checks are in `Allowance`, on the server, with tests that send the request directly.
