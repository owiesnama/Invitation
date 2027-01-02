# Phase 8 plan: media and storage

Status: done but for enforcing the audio and video checks (pull request 10, waiting for the owner's phone recordings and a release's logs), in #63 to #65, #68, #71 to #75 and the browser check; approved on 2026-12-31, with the decisions as revised after its review (see [Review of #55](#review-of-55)). Covers backlog items P8-2 to P8-6 and requirements MED-1 to MED-6.

The goal is that every invitation's files are its own, checked, private where they should be, removed when nothing needs them, and limited by its package, so storage costs are predictable.
- **Limits:** the package's `storage_megabytes` (Basic 500 MB, Standard 2 GB, Premium 5 GB), recorded in Phase 5, is enforced from this phase, through `Allowance`.
- **Cleanup:** files nothing points to are moved aside and deleted only after 30 days. Guests' attachments are removed some time after an invitation's period ends, by a command that is built in this phase but stays switched off until the platform can send email.

P8-1 is done: files are in the private Cloudflare R2 bucket `owiesandisraa-invitations` (#29). Owies & Israa's invitation, with its 49 wishes and their files, must lose nothing. No file in the bucket is moved by a layout change. Nothing is deleted from it in this phase except what has sat in quarantine for 30 days after a dry run and a backup.

## What exists today

| Today | Where |
| --- | --- |
| Production stores files in the R2 bucket (`FILESYSTEM_DISK=s3`); the `media` disk reads files still on the server while `storage:upload` copies them up. The bucket is never public: every file is served through the app | `src/config/filesystems.rs`, `src/console/stored_files.rs`, README |
| `deploy/backup.sh` mirrors the bucket into `~/backups/invitation/bucket` with `storage:download`, which removes files the bucket no longer has, and keeps a dated `bucket.tar.gz` for 30 days (`KEEP_DAYS`) | `deploy/backup.sh`, `src/console/stored_files.rs` |
| Guests' attachments are stored at `invitations/{id}/wishes/{random}.{ext}`. Owies & Israa's attachments from before invitations existed are at `wishes/{random}.{ext}` at the bucket's root; their rows point there and they are served and deleted through them | `wishes::store_media`, `tests/legacy_migration.rs` |
| The couple's photo is `invitations/{id}/photo-{version}.jpg`, decoded, turned upright, scaled to 2000 px and saved as a JPEG without metadata. Decoding takes one global permit (`DECODING`) and a 256 MB budget, but the upload's bytes are read into memory before the permit is taken. Share cards are `share-cards/{id}/{theme}-{version}.jpg`, and stale ones are deleted when redrawn | `src/support/photos.rs`, `dashboard/photos.rs`, `src/support/share_card.rs` |
| A guest's attachment is accepted when the type read from its first bytes (`UploadedFile::content_type`, `docs/requests.md`) suits its kind: JPEG, PNG or WebP; any `audio/*`, or MP4 or WebM; MP4, WebM or MOV. It is stored as sent, with its metadata (a phone photo's location included). Photos and voice notes may be 10 MB, videos 50 MB, the form 64 MB (`LimitUploads`) | `MediaKind::accepts`, `max_megabytes`, `src/routes/web.rs` |
| A voice note may be an MP4 or WebM with a picture, so a video can be sent as one under a package without videos | comment in `wishes::store_media` |
| `Allowance::media()` gives the attachments the package allows; nothing counts bytes, and no file's size is recorded | `src/models/entitlement.rs` |
| Guests see an attachment once it is public and approved, and the guest who sent it sees it before then; the couple see all from the dashboard, behind `InvitationPolicy` and scoped bindings. An expired or unpublished invitation answers 404. No file response sets a cache header (TD-4) | `src/http/handlers/wish_media.rs`, `dashboard/wish_media.rs`, `photo.rs`, `share_card.rs` |
| Replacing or removing an attachment or photo, deleting a wish, an invitation or an account deletes the files after the rows, and logs a failed delete. Nothing finds the files those failures leave (TD-2, TD-5). Deleting an invitation or account deletes its files one by one inside the request (TD-7) | `wishes::delete_unused`, `Invitation::delete_files` |
| `expires_at` is set by `Entitlement::grant`, cleared by `end_for` (refund or cancellation) and set by `invitation:expire`. `lifetime_over()` says whether it has passed, whatever the status. Expired invitations keep their dashboard, wishes and files indefinitely | `src/models/entitlement.rs`, `src/console/expire_invitation.rs`, `src/models/invitation.rs` |
| Production sends no email: `MAIL_MAILER=log` until Phase 11. There is no scheduler, and no scheduled backup: backups are taken by hand with `deploy/backup.sh` | `deploy/production.env.example`, README |
| Music is one of four built-in pieces; nothing is uploaded | `resources/js/invitation/music.ts` |

So MED-1 holds for everything new, and MED-4 mostly holds. This phase adds sizes, limits, deeper checks, cleanup and the usage shown to the couple.

## Not in this phase

- **Uploaded songs**, deferred here from Phase 3 (P3-5): they wait for a package that sells them, and would count towards storage like any file.
- **A bulk download of the attachments.** The couple can already open and download each one from the dashboard; a ZIP comes in Phase 10 or on demand, with no new crate now.
- **Checkout from the storage warnings:** the upgrade prompt is a hint pointing to the package panel; buying is Phase 6's.
- **Backups that scale with storage** stay Phase 11's (NFR-6). The cleanup's safety net below depends on today's backups, so they must keep working until then.

## Design

### Where files live (MED-1)

- **New files keep today's layout:** everything of an invitation under `invitations/{id}/`, and its share cards under `share-cards/{id}/`.
- **Owies & Israa's early attachments stay at `wishes/`.** Their rows point to them, so they are counted, served and deleted like any other. Moving them would rewrite live production keys for no guest-visible gain. No automated cleanup looks outside `invitations/{id}/` and `share-cards/{id}/`, so they are out of its reach by construction.
- Share cards are drawn by the platform, can be redrawn at any time, and don't count towards storage.

### Counting bytes (P8-2, P8-6)

- **Each stored file records its size:** `wishes.media_bytes` and `invitations.photo_bytes`, written with the path, from the bytes actually stored. A re-encoded photo counts its JPEG, not the upload.
- **Usage is summed, not kept in a counter:** `Invitation::storage_used()` is one query, the photo's bytes plus `SUM(media_bytes)` of its wishes grouped by `media_kind`, on the existing `invitation_id` index. Premium has no wish limit, so this is a sum over however many wishes an invitation has, still one indexed aggregate; there is no counter to drift after a failed write, a deleted wish or a cleanup.
- **Existing files** are measured once by `storage:measure`, which reads each row's file size with `storage::size` (`docs/filesystem.md`, "File metadata") and fills the empty columns. It only writes sizes, can be run again, and lists rows whose file is missing rather than failing. Until measured, a file counts as 0 bytes.

### Limits (P8-2, MED-2)

- **`Allowance` answers every storage question**, so no handler reads `storage_megabytes`:
  - `storage_limit()`, the package's bytes or `None`, for showing;
  - `has_room(used, bytes)`, whether a new file of `bytes` fits;
  - `is_storage_full(used)`, true when less than 1 MB is left;
  - `upload_limit(kind)`, the largest file of a kind. It stays 10 MB for photos and voice notes and 50 MB for videos in every package; `MediaKind::max_megabytes` moves behind it. The same numbers are repeated, unchanged, where a check runs before the request or as a validation rule: the `mediaTooLarge` wording in `translations.ts`, `MOST_MEGABYTES` in the builder's `PhotoAndMusic.vue` and `max_kilobytes(10240)` on the couple's photo in `dashboard/photos.rs`; change them together.
- **Guests:**
  - a wish whose attachment doesn't fit is refused at `media` with `storage_full`, in both languages, and the guest can send it without the attachment; the text is never refused for storage;
  - once `is_storage_full`, the page's allowed attachments are empty, so the form offers none. Guests are never told how much is used.
- **Replacements** are always allowed when the new file is no larger than the one it replaces, even over the limit; otherwise the usage less the old file plus the new one must fit.
- **The couple:** a new photo follows the same rule; removing anything is always accepted. A full invitation keeps every file it has.
- **Two uploads at the same moment** can pass the limit by one file, as with wishes. A video is at most 50 MB, about 2.5% of Standard.
- **Without a package**, `Allowance` allows everything, as in Phase 5; guests can't reach an unpublished invitation, so only the couple's photo is stored. Owies & Israa's complimentary package has no limit.

### Checking content (P8-3, MED-3)

The first bytes are already read; this phase checks that the rest is what they claim. The checks are in `src/support/media.rs`, beside `photos.rs`, with no new dependency.

- **The order** in `store_media`: the type from the first bytes, the package's kinds, the file's size, the storage left, the rate limit, and only then the structure check or the photo's decoding, so a flood of uploads costs no decoding.
- **Accepted types stay as today**, AAC, AMR, FLAC and AIFF voice notes included. The only new refusal is a video sent as a voice note.
- **The structure checks**, best-effort and limited to what matters:

  | Container | Checked |
  | --- | --- |
  | MP4, M4A, MOV | The top-level boxes, walked by size: a size of 1 reads the 64-bit `largesize`, a size of 0 runs to the end of the file and must be the last box, and the sizes must add up to the file, less fewer than 8 trailing bytes (a newline, padding), which are no box. MP4 starts with `ftyp`; MOV may start with `wide`, `free`, `skip`, `mdat` or `moov`. A `moov` must be present, wherever it is (at the end, as phones often write it). A fragmented file (`moof` boxes, `mvex` in `moov`) is accepted |
  | WebM, Matroska | An EBML header whose DocType is `webm` or `matroska`, then a Segment |
  | Ogg | The first page is a beginning-of-stream page; each stream's codec is read from its first packet (`OpusHead`, `\x01vorbis`, `\x7FFLAC` or the older `fLaC`, `Speex`; a Skeleton stream, `fishead`, is skipped). Any other codec is unsure, not refused |
  | MP3 | After its ID3v2 tags, each skipped by its stated size, an MPEG frame within the next 64 KB, confirmed by another frame header where it ends; a tag may understate its size or be followed by padding. None found is unsure, not refused |

- **A video sent as a voice note** is refused when the file has a video track with real frames: in MP4 a `trak` whose `hdlr` is `vide` and whose sample table holds more than one sample (an M4A's cover art is a single image, and usually not a track at all); in WebM a Tracks entry with TrackType 1; in Ogg a Theora stream (`\x80theora`). This is best-effort: a file whose tracks can't be found within its first few megabytes is logged and accepted.
- **Log-only for one release.** The audio and video checks first log, with the type read and what failed, every file they would refuse, and refuse nothing. The owner records real voice notes and videos on an iPhone (Safari), an Android phone (Chrome) and Firefox, recorded in the page and picked from the gallery, and sends them as fixtures; once those and a release's logs pass, a later pull request makes the checks refuse. Tests use small, valid MP4 and WebM files built by a shared helper in `src/testing.rs`, with variants (`largesize`, `moov` at the end, fragmented, a video track), so no real recording is committed.
- **Photos are enforced from the start**, as their decoding is the couple's photo's, proven since Phase 3: a guest's photo that doesn't decode is refused as `unreadable`.
- Nothing is decoded beyond the containers: decoding sound or video needs ffmpeg, which the server doesn't have.

### Compression (P8-3)

- **Guests' photos are stored as the couple's photo is**: upright, at most 2000 px, JPEG at quality 85, without metadata. A 3 to 8 MB phone photo becomes well under 1 MB, and the guest's location no longer travels with it.
- **Memory:** a photo's bytes are read only once its decoding permit is taken, for guests and the couple alike, so photos waiting their turn hold no memory beyond their temporary file. A photo waits at most 10 seconds for the permit, then is refused as `busy`, «حاول مجدداً» / "try again". At any moment decoding uses at most the 256 MB budget plus one 10 MB upload. The budget covers the decoder's output and what it holds beside it, reserved before decoding as measured per format (a progressive JPEG's coefficients, a WebP's own frame or lossless picture), so the worst measured decode is about 260 MB; freed pages go back to the system lazily, so photos queued one after another can peak at about 1.5 times one decode. The browser check measured the app's memory (see [Browser check](#browser-check)); whether the server has about 400 MB free beside the app is step 4 of [Production, step by step](#production-step-by-step).
- **Voice notes and videos are stored as sent.** They are already compressed (Opus, AAC, H.264), and transcoding would need ffmpeg and a queue worker (production runs `QUEUE_CONNECTION=sync`).
- **Files already stored** are never rewritten.

### Private media and caching (P8-4, MED-4, TD-4)

- **Who sees an attachment** stays as today: everyone once the guest made it public and the couple approved it; before that, or if private, only the couple and the guest who sent it, from the same browser session.
- **Cache headers**, with `with_header` on the file response (`IntoResponse::with_header`, `docs/responses.md`; in 0.7.0, as in 0.3.0, the handler's headers win over the served file's, by `in_place_of` in `laravel-rust-http`'s `errors/boundary.rs`, and `storage::response` sets no `Cache-Control`, `ETag` or `Last-Modified` of its own, so there are no conditional requests and `304`s to square with `no-store`; `HEAD` and range responses carry the same header):
  - approved public media: `Cache-Control: private, max-age=300`, so only the guest's own browser keeps it, and briefly, since the couple can still reject it;
  - private or pending media, and everything served from the dashboard: `Cache-Control: private, no-store`, the one constant the couple's CSV downloads use too;
  - the couple's photo (`/photo.jpg`) and the share card, whose URLs carry a version: `Cache-Control: public, max-age=31536000, s-maxage=300, immutable`, only when the link's `v` is the current version: a browser keeps it a year, a shared cache such as a CDN five minutes, so unpublishing, removing the photo or deleting the account reaches every shared cache within five minutes. A link with an older version or none, as an app's cached preview may hold, gets the current file with `public, max-age=300`, rather than a redirect that some link-preview crawlers don't follow, so a year's cache never holds anything but the version its URL names. Both routes skip `StartSession` and `PreventRequestForgery`, so a response anyone may cache carries no cookie.
  - anything else these routes and the guest media route answer, such as a 404, an error or a redirect from an old subdomain: `private, no-store`, by the `cache_only_files` middleware on them. A handler chooses its header before the boundary opens the file, so a missing or unreadable file's error page would otherwise carry the file's header, and the photo's year with it; and a 404 or redirect at a `.jpg` path with no header at all may be kept by a CDN by its extension. That closes TD-4.
- **No link reaches the bucket:** files are never served by presigned `temporary_url`s (`docs/filesystem.md`, "Temporary URLs"), which would outlive a moderation change. Every request goes through a handler that checks it.
- **Tests cover every route and state:** each of public, private, pending and rejected media, through the guest route as a stranger, as the sender and from another invitation's host, and through the dashboard as the owner, another account and signed out; on an expired, archived and unpublished invitation; and each response's `Cache-Control`.
- Administrators reach no attachments until Phase 10, with its audit log.

### Orphaned files (P8-5, MED-5, TD-2, TD-5)

- **`storage:prune`** finds the files nothing points to and moves them into a quarantine, `pruned/{date}/{original key}`. It deletes nothing else in this phase: a later run deletes a `pruned/{date}/` folder once it is more than 30 days old. Without `--move` it only lists, with sizes; `--restore={date}` moves a quarantine back.
- **What it looks at** is only `invitations/{id}/` and `share-cards/{id}/`. An orphan there is:
  - a file under `invitations/{id}/wishes/` that no wish's `media_path` names;
  - an `invitations/{id}/photo-*.jpg` other than the invitation's `photo` (the loser of two uploads at once, TD-5);
  - a file in `share-cards/{id}/` other than the current card;
  - anything under those folders when invitation `{id}` doesn't exist.
- **It keeps**:
  - a file less than 7 days old, or whose `last_modified` can't be read, which may be an upload whose row is still being written;
  - every file of an invitation `Hosts::is_kept` protects or with a complimentary entitlement, which it lists for a person to check.
- **It refuses to move anything**, and exits with an error, when:
  - the database has no invitations;
  - the bucket holds an `invitations/{id}/` above the database's highest invitation id, so the database is older than the bucket, as after restoring an old backup;
  - any key the database names, a wish's `media_path` or an invitation's `photo`, is missing from the listing, so the listing is incomplete or of the wrong bucket;
  - more than a quarter of the files it looked at would move;
  - the default disk is `media`, whose listing mixes the server's disk with the bucket.

  `--force` passes the quarter rule only, and the scheduled run never uses it.
- **Before each move** it reads the row again and asks the bucket for that file's `last_modified`, so an upload made since the listing is never moved. Only candidates are asked, not every file.
- Each move is logged. The dated backups also hold every file for `KEEP_DAYS`, so a mistake has two ways back.
- **Deleting an invitation or account (TD-7)** still deletes its rows in the request, then its files for at most 10 seconds. What is left is a folder of an invitation that no longer exists, which the next prune quarantines. A deleted account's files are thus gone at once in the usual case, and within 7 plus 30 days at worst, which the privacy policy states.
- **As built (PR 6)**, where the plan left a choice open or the code differs:
  - The highest id is the highest the database has *given* (SQLite's sequence for `invitations`, or the highest row if higher), not the highest row: otherwise the folder TD-7 leaves behind when the newest invitation is deleted would refuse every run. A restored old database has an older sequence too, so it is still refused. A folder above it under `share-cards/` refuses as well as one under `invitations/`.
  - A named key counts as missing only if a row names it both before and after the listing, and a file named either time is never a candidate, so a wish added or deleted during the listing neither refuses the run nor moves its file. Only keys under the two folders are checked; Owies & Israa's early attachment at `wishes/` is never looked for.
  - A refusal fails the run without `--move` too, after printing the list, so the production dry run shows it. `Survey::quarantine` and `Survey::purge` check the refusals themselves, so no caller can skip them; `--force` passes the quarter rule alone; at exactly a quarter nothing is refused.
  - The quarter counts only orphans in folders of invitations that exist, against the files in those folders. The folder a deleted account leaves (TD-7 leaves them to prune) would otherwise stop the daily run until someone passed `--force`; a folder of an invitation that no longer exists is instead guarded by the highest id, the missing keys and the rule below.
  - Two more refusals, not forceable: files in existing invitations' folders while no row names any key in them (a database of another site, or emptied of rows), and a slug the configuration keeps (`INVITATION_DOMAINS`, `PLATFORM_HOME_INVITATION`) that no invitation has. The highest id is read again after the listing and the larger used, so an invitation made meanwhile isn't a refusal.
  - After each move the key's rows are read once more; a file a row came to name as it moved is moved back and counted with those that came into use.
  - Quarantines are deleted only with `--move` and only by a run that isn't refused; a dry run lists them. A quarantine's age is read from its folder's date, not from its files, and a folder under `pruned/` not named by a date is left alone.
  - `--restore=DATE` takes a calendar date only, refuses on `media` like the rest, and leaves in the quarantine, listed, any file whose original place has been taken since and any file of an invitation that no longer exists, whose guests' files must not come back. It moves only the files it listed: no folder is deleted, since on a bucket that would delete everything under the prefix, files a concurrent `--move` added included; on the server's disk only empty folders are removed. A failure is logged and the rest still move, and the counts so far are reported. A file moved back on the server's disk keeps its old time, so it is quarantined again by the next `--move` unless a row has come to name it.
  - Complimentary means any complimentary entitlement, ended or not; kept means `Hosts::is_kept`. Every such invitation is listed by name with why and its number of files, those with none included, never file by file, and its files are not among those the quarter is taken of.
  - Every column that holds a storage key must be read by `orphans::named_keys`; a test reads the schema and fails on a new column whose name says it holds a file (Phase 9b's pending photo will need it).
  - Tested on the server's disk only. The release's dry run on `s3` (step 6 of [Production, step by step](#production-step-by-step)) is the check of the bucket's listing, moves and times.
  - Only recognised orphans move: a file in an existing invitation's folder that is neither under `wishes/`, a `photo-*.jpg` nor a share card stays, as do hidden files and any folder not named by a number. An invitation whose current card can't be worked out keeps all its cards.
  - The listing and the move are two steps of `Survey` in `src/support/orphans.rs`, so the test for a row added between them runs them apart. A local disk always reports a time, so "an unknown `last_modified` keeps the file" is tested on `orphans::settled` directly.

### Retention after the period (P8-5, MED-5, NFR-7)

An invitation whose period is over keeps its dashboard and wishes (Phase 4). Its guests' attachments are what cost storage.

- **`storage:expire`** is its own command, apart from prune. It is built and tested in this phase but **removes nothing in production** while the mailer is `log` or `STORAGE_EXPIRE` is off: it then lists what it would notify and remove, and sends nothing. It is switched on once Phase 11 brings a real mailer.
- **Which invitations:** `lifetime_over()`, whatever the status (published, unpublished or archived), and not kept, not complimentary.
- **The notice:** 76 days after `expires_at`, one email (Arabic, then English, `src/mail.rs`) says the attachments will be removed in 14 days and that each can be downloaded from the dashboard. `files_notice_sent_at` is stamped only after the mailer accepted it.
- **Removal:** only when a notice was delivered at least 14 days before, for the current `expires_at`. It clears the wishes' media columns and stamps `files_removed_at` in one transaction, then deletes the files, as every delete does today. What stays: the wishes' names and messages, the couple's photo and the share card, until the couple delete the invitation or their account.
- **A new period resets it:** `Invitation::set_expiry`, the one way `expires_at` changes, used by `grant`, `end_for` and `invitation:expire`, clears both stamps. A notice for an old period never leads to removal in a new one.
- **Refunded and cancelled invitations** have no `expires_at` after `end_for`, so their attachments are kept until deleted. Whether they too get a retention period is left for Phase 10 or 11.
- **The dashboard** shows, once the period is over, the date the attachments will be removed, or that they were.
- The rules go into the README and the package panel, worded so Phase 9's privacy policy (P9-5, MKT-4) can quote them.
- **As built (PR 8)**, where the plan left a choice open or the code differs:
  - `storage:expire` is in `src/console/stored_files.rs`, its rules in `src/support/retention.rs`: `Expiry::take` lists, and `notify` and `remove` act, so the test of a period changed between the listing and the removal runs them apart. The setting is `Retention::expire` in `src/config/services.rs`. "The mailer is `log`" is read as an allow-list: retention runs only when the default mailer is Resend or SES, or a failover whose every mailer is, resolved through nested failovers; `log`, a custom transport and anything unknown count as not delivering. Switched off, it prints the same lists and `Nothing was sent or removed: …` with the reason, and succeeds.
  - Removal is from the later of 90 days after the period and 14 days after the notice, so a notice sent late (switched on long after a period, or retried after a failed send) still gives the couple 14 days. The email names that day in the wedding's time zone, in Arabic with Latin digits and in English, and says buying a new package before it keeps everything. It is sent with `send`, not queued, so "accepted" is the provider's answer; a failure is logged with the invitation's id, retried by the next run, and fails the run after the rest.
  - An invitation with no attachment gets no notice and no removal: a notice of nothing would only alarm the couple. A removal whose transaction finds no attachment left (the couple removed them since the notice) stamps and announces nothing.
  - The notice goes only to a confirmed address: changing an account's email clears `email_verified_at`, and a notice to an unconfirmed one may reach no one. Such invitations are listed as waiting for a confirmed email, and are sent nothing, so nothing is removed, until the owner confirms; `send_notice` checks again at send time.
  - **Known limit, now handled (P11-8):** "accepted" is the provider's acceptance, not delivery, so a notice that later bounced counted as delivered. Cloudflare publishes sending events only to a Cloudflare Queue, not a webhook, so `mail:bounces` (`src/support/email_events.rs`, scheduled every ten minutes while `CLOUDFLARE_EMAIL_EVENTS_QUEUE_ID` is set) pulls them over the queue's HTTP pull consumer. A `message.bounced` that is hard or terminal, or a terminal `message.failed` or `message.rejected`, to the owner of an invitation whose notice was stamped at most an hour after the event was published and at most 14 days before it, with its attachments still there, clears `files_notice_sent_at` (`retention::forget_undelivered_notice`, re-reading the row in a transaction). So nothing is removed, and the next `storage:expire` sends the notice again; if Cloudflare has suppressed the address by then, the send is refused, logged with the invitation's id and the run fails, for the operator. The match is on the recipient and that window rather than Cloudflare's message id: the send API's `message_id` (`<…@…>`) and the event's `messageId` aren't documented as the same value, and the window needs nothing new stored. The 14 days between a notice and its removal leave room for Cloudflare's retries and the ten-minute reads. The Cloudflare setup (queue `marhab-email-events` with 14 days' retention, an HTTP pull consumer with 100 retries and the dead-letter queue `marhab-email-events-dlq`, and a subscription to `message.bounced`, `message.failed` and `message.rejected` on `marhab.app`) was done on 2027-01-02. A message that isn't an event, or an event that can't be handled, is returned to the queue and fails the run, until Queues moves it to the dead-letter queue. Changing an account's email forgets its invitations' notices, so a notice to an old address is sent again to the new one. Caveats: Cloudflare's page says events are published for messages "to verified destination addresses", which may mean no event for a couple's address (to be checked in production); an event published before the stamp is written, within the same second, is missed; a bounce of another email to the same address in the window also clears the stamp, which only delays removal.
  - The schedule (PR 9) must run `storage:expire` with `without_overlapping`: two runs at once could both send a notice, though only one stamps it (the other is reported as already sent or the period changed meanwhile).
  - A staging copy of production data must keep `STORAGE_EXPIRE` off, or scrub the accounts' emails first, so no real couple is notified from it (P9b-14).
  - The notice's stamp and the removal each re-read the row inside a transaction (SQLite takes the write lock as it begins) and act only if `expires_at`, and for removal the notice, are still those listed and it is still due and unprotected. A notice sent while the period changed is reported as counting for nothing.
  - `set_expiry` writes the end and clears both stamps on every call, with a statement by id rather than `update!`, which skips columns equal to the copy in memory and so could leave a stamp written since it was read. Setting the same end again thus forgets the notice too, which can only lead to another notice, never an earlier removal.
  - Protected is as for prune: `Hosts::is_kept`, or any complimentary entitlement, ended or not (`Entitlement::complimentary_invitations`, moved there from `orphans.rs`). Such invitations whose period is over are listed by name with why, stamps or not, and never touched.
  - Removal clears `media_kind`, `media_path` and `media_bytes` and sets `media_status` back to pending, as a guest's own removal does; `media_is_public` and the wishes' `updated_at` stay. The files are then deleted by name in one batch (`storage::delete_many`), not within a time bound: it runs in a console command, with no proxy to outlast. A file not deleted is logged by path (through `DeleteFailed::failures`) and, named by no row, is quarantined by the next prune. Delete failures aren't tested, as the fake disk doesn't fail them.
  - The dashboard's `storage` prop gains `retention` (retention runs and the invitation isn't protected) and `removal`: the day attachments will be removed while retention runs and the period is over with attachments to remove, and the day they were whenever it is stamped. The storage panel writes these days in the wedding's time zone, as the email names them. While switched off it shows no day, so it never promises a removal that won't happen; the package panel's retention rule is shown on the same condition, for a package with an end.

### Running it on a schedule

- **The framework's scheduler** (`docs/scheduling.md`): a `#[schedule::tasks]` function in `src/console/mod.rs` registers `storage:prune --move` and `storage:expire` daily, each `without_overlapping`, which works with production's `CACHE_STORE=database`. It needs one cron entry, `schedule:run` every minute, and the scheduled prune a backup job in Forge, which doesn't exist yet (see [Production, step by step](#production-step-by-step)).
- **Each is switched on by its own setting**, `STORAGE_PRUNE` and `STORAGE_EXPIRE`, off by default. `STORAGE_PRUNE` is turned on only after a dry run in production has been checked (below).
- **A refusal is an error**: the scheduler reports a failed task to the error handler, so the log has it at error level and the operator sees it.
- **As built (PR 9)**, where the plan left a choice open or the code differs, revised after the review of #75:
  - Each task is registered only while its setting is on (`Retention::prune` and `Retention::expire` in `src/config/services.rs`, read by the schedule function through its `&Config`), so with both off `schedule:list` is empty and `schedule:run` has nothing to do. `storage:expire` still checks its setting and the mailer itself.
  - **A backup first.** The server has no scheduled backup today. The prune is registered only while `BACKUP_PATH` (`Backups::path`, the folder `deploy/backup.sh` writes dated backups into) is set too, and is scheduled as `storage:prune --move --require-backup`. With that flag, `--move` moves nothing and fails, like the other refusals, unless `BACKUP_PATH` holds a folder named by `backup.sh`'s time format (`2027-01-31T000000Z`) at most 26 hours old (`backups::MAX_AGE_HOURS`) with `database.sqlite`, and with `FILESYSTEM_DISK=s3` `bucket.tar.gz` (`src/support/backups.rs`). The check is a flag, not a `when` filter, so it fails the run and is reported; by hand `--move` doesn't check, as a person runs it after taking a backup. Known limit: a backup still being written is not told apart from a finished one, since its archives exist while they are written; the backup at midnight and the prune at 01:00 leave an hour.
  - Times, in UTC as the scheduler reads them: `storage:prune` at 01:00 and `storage:expire` at 01:30, 04:00 and 04:30 in Riyadh (03:00 and 03:30 in Khartoum), an hour after the backup job at `0 0 * * *` and once guests have gone home, half an hour apart so the two never list the bucket together.
  - Both are scheduled as application commands, which `schedule:run` starts as processes of the same binary, so a refused prune is a nonzero exit, which the scheduler reports to the error handler (`the process exited with status 1`, at error level) after the prune's own reason. Tests run them in-process, as the framework does under test, with the same outcome.
  - Both use `without_overlapping_for(12.hours())` on the default cache store, which in production is `database`; no `use_cache`, so the store stays the one `.env` names. The framework's default, 24 hours on a 24-hour cadence, would let a lock a crashed run left skip the next day. The framework offers no way to read a task's lock from a test; the tests read `schedule:list`'s warning that the memory store can't share a lock, which it gives only for a task that takes one, with one task switched on at a time.
  - The cron entry is `/home/forge/owiesandisraa.space/current/deploy/schedule.sh`, which runs `./target/release/wedding-invitation schedule:run --quiet >> /home/forge/logs/schedule.log 2>&1` from `current` (revised after the review of #76): Forge appends its own `> ~/.forge/scheduled-<id>.log 2>&1` to a job, which would override a redirection written in the job, and keeps only the last run's output. `--quiet` writes nothing when idle and keeps tasks' output and failures. With `LOG_CHANNEL=stderr` a command's errors are written as console lines, without a timestamp; the file is read in order. A notification on failure (`on_failure`) waits for Phase 11's mailer (P11-5). `schedule:interrupt` isn't added to the deploy script: it only matters for tasks that repeat within a minute.
  - Settings are read by each minute's `schedule:run`, so turning `STORAGE_PRUNE` off needs no restart and stops scheduling from the next minute, though not a run already going.
  - `app::testing::Logged` keeps each line's level, so a test can ask for the errors alone.

### Usage for the couple (P8-6, MED-6)

- **The invitation's page in the dashboard** shows the storage used, in Latin digits as the rest of the dashboard writes its numbers, as a bar against the package's limit («312 م.ب من 2 غ.ب»), split into photos, voice notes and videos; below a tenth of a megabyte in kilobytes, so a few files never read as nothing. A kind the package doesn't allow is left out while it holds nothing. Without a limit it shows the usage alone.
- **Near the limit:** from 80% it says so; when full, it says guests can no longer attach files and points to an upgrade in the package panel.
- **`package:list`** shows each invitation's usage for the operator.
- At 360 px the bar and its labels fit without horizontal scrolling (NFR-4).

### Production, step by step

For the owner, in this order, on the server over SSH from `/home/forge/owiesandisraa.space/current` as the `forge` user, with `./target/release/wedding-invitation` for the commands. Pull requests 1 to 3 went out with #67; this release takes the rest, apart from pull request 10. It has no migrations.

1. **Backup.** Run `deploy/backup.sh`. It needs the `sqlite3` command (`sudo apt install sqlite3`; the script stops at once without it) and makes `storage/app/private` if it is missing. It must end by printing its dated folder, with exit status 0 (`echo $?`): a failed bucket download still leaves a `bucket.tar.gz`, of the copy as it was, and exits 1 after the folder. Check that the folder holds `database.sqlite` and `bucket.tar.gz`, and that the N of `storage:download`'s line, `Copied X of N files from the bucket, …`, equals `tar -tzf <folder>/bucket.tar.gz | grep -vc '/$'`.
2. **Deploy** `saas` to `main`. Check that both sites answer and that `owies-israa` still has its 49 wishes and their attachments load.
3. **Sizes.** `storage:measure` was run by hand on 2026-12-31, after #67's release; nothing to run again. It is needed again only after a rollback to a release without sizes, as `storage:measure --all`.
4. **Memory and clock.** With the app running, `free -m` should show about 400 MB available: a photo's decoding takes up to about 260 MB, and about 1.5 times that while photos queue one after another. With less, keep the server as it is and tell the lead before guests send many photos. `date` must print `UTC`: the backup job's time and the scheduler's are read in it.
5. **The nightly backup.** Add a Forge scheduled job, `0 0 * * *` as `forge`, running `cd /home/forge/owiesandisraa.space/current && deploy/backup.sh`. Confirm, on at least one morning, that a dated folder with `database.sqlite` and `bucket.tar.gz` appeared in `/home/forge/backups/invitation` on its own. Steps 6 to 8 need not wait for it; step 9 does.
6. **The dry run**, compared file by file with step 1's backup (or a later one): orphans are at least 7 days old, so any backup since holds them.
   - `sqlite3 storage/app/database.sqlite "SELECT id FROM invitations WHERE slug = 'owies-israa'"` gives its id, `<id>` below.
   - `tar -tzf <folder>/bucket.tar.gz | grep -v '/$' | sed 's#^bucket/##' > /tmp/backup-files.txt` lists the backup by key (`backup.sh` archives the copy's folder, `bucket/`, so every entry starts with it).
   - Run `storage:prune` without `--move`, saving its output. A refusal fails it with its reason: stop there and tell the lead.
   - "Never moved" lists `owies-israa`, and its Files count equals `grep -cE '^(invitations|share-cards)/<id>/' /tmp/backup-files.txt`.
   - No row of the File table starts with `invitations/<id>/`, `share-cards/<id>/` or `wishes/`. Other invitations' orphaned attachments do live under their own `invitations/{id}/wishes/`, so only these prefixes matter.
   - Every File row is in the backup: each path, checked with `grep -Fx '<path>' /tmp/backup-files.txt`, is found.
   - The totals roughly match: the number of files it says it looked at is about the backup's files under `invitations/` and `share-cards/` less `owies-israa`'s, and the size it gives for them all is about the sum of the File table's sizes.
7. **The first move, by hand.** Run `deploy/backup.sh` again and see it exit 0, then `storage:prune --move`. Its `Quarantined N files in …` line, naming that day's `pruned/<date>/`, must give the N of step 6's list, less any it says had changed or come into use. Check that the invitations still show every attachment.
8. **The scheduler.** Add a Forge scheduled job, every minute as `forge`, running `/home/forge/owiesandisraa.space/current/deploy/schedule.sh`. The script makes `/home/forge/logs` and appends the scheduler's output to `schedule.log` there: Forge adds its own redirection to `~/.forge/scheduled-<id>.log` to the end of a job, which would override one written in the job itself. Check the real line with `crontab -l` as `forge`.
9. **Turn on the prune**, once step 5's job has run on its own. Add `BACKUP_PATH=/home/forge/backups/invitation` and `STORAGE_PRUNE=true` to the `.env` in the site's root, `/home/forge/owiesandisraa.space/.env` (production's `.env` has neither yet); no restart is needed. `schedule:list` must show `storage:prune --move --require-backup` at `0 1 * * *`; an empty list means the settings weren't read. The morning after the first scheduled prune, `/home/forge/logs/schedule.log` must hold the prune's lines (`Looking at invitations' own folders …`); an empty file means the logging is broken, so fix step 8 before relying on it. If the backup job fails or is removed, set `STORAGE_PRUNE=false`. One missed night is tolerated: the backup before it is 25 hours old at 01:00, within the 26 hours `--require-backup` allows; from the second missed night the prune is refused and the log says so.
10. **Retention.** `STORAGE_EXPIRE=true` once production sent email through a real mailer (Phase 11, P11-5). While it is off, or the mailer is `log`, `storage:expire` only lists, and the dashboard shows no removal day.

**Done on 2027-01-02:** steps 4 to 10. The server had about 1.26 GB available and its clock on UTC; the nightly backup (Forge job 2270373) had run on its own at 00:00; the dry run against that backup looked at 6 files, found none orphaned and listed `owies-israa` as never moved with its 2 files, matching the backup, so step 7's first move had nothing to move and was skipped; the scheduler (Forge job 2270524, every minute) has run since 2027-01-01; `BACKUP_PATH`, `STORAGE_PRUNE=true` and `STORAGE_EXPIRE=true` were set, and `schedule:list` shows the prune at 01:00, `storage:expire` at 01:30 and the failed emails' flush at 02:00. No invitation was then due a notice or a removal.

**Pull request 10's gate**, after this release has had guests: the owner records voice notes and videos on an iPhone (Safari), an Android phone (Chrome) and Firefox, in the page and from the gallery, and sends them; and `grep "Media check would refuse"` over the app's log since the release must show only files that should be refused. Only then do the checks refuse.

## Database changes

| Migration | Change |
| --- | --- |
| `add_media_bytes_to_wishes_table` | `wishes.media_bytes`, a nullable integer |
| `add_storage_columns_to_invitations_table` | `invitations.photo_bytes`, nullable; `files_notice_sent_at` and `files_removed_at`, nullable timestamps |

They only add nullable columns, so the previous release's binary still runs on the migrated database, and rolling back loses nothing but the sizes. A wish whose attachment a guest replaced while the previous binary ran keeps the old file's size, so after a rollback run `storage:measure --all`, which reads every row's size again and still writes only sizes.

## Routes

- No new routes. The dashboard's invitation page (`dashboard::wishes::index`) gets a `storage` prop: used, by kind, the limit, and the removal date. The guest page's allowed attachments also follow `is_storage_full`.
- `wish_media::show`, `dashboard::wish_media::show`, `photo::show`, `share_card::show` and their dashboard siblings return the file with its `Cache-Control`.
- Console: `storage:measure`, `storage:prune [--move] [--force] [--restore=DATE]`, `storage:expire`; the scheduled tasks.

## Affected files

| File | Change |
| --- | --- |
| `src/models/entitlement.rs` | `Allowance::storage_limit`, `has_room`, `is_storage_full`, `upload_limit`; `set_expiry` in `grant` and `end_for` |
| `src/models/wish.rs`, `src/models/invitation.rs` | `media_bytes`, `photo_bytes`, `storage_used`, `set_expiry`, the retention stamps, sizes on copy, bounded file deletes |
| `src/http/handlers/wishes.rs` | Sizes, the storage check and replacement rule, the order of checks, photos through `Photo` |
| `src/http/handlers/wish_media.rs`, `photo.rs`, `share_card.rs`, `dashboard/wish_media.rs`, `dashboard/photos.rs`, `dashboard/share_card.rs` | `Cache-Control`; the photo's size and room |
| `src/http/handlers/dashboard/wishes.rs` | The `storage` prop |
| `src/support/photos.rs` | Reading the bytes after the permit; the wait bound |
| `src/support/media.rs` | New: the container checks |
| `src/support/orphans.rs`, `src/support/share_card.rs` | New: prune's listing, guards, quarantine and restore, which `storage:prune` runs; `ShareCard::current`, the card an invitation's links show |
| `src/console/stored_files.rs`, `src/console/packages.rs`, `src/console/expire_invitation.rs`, `src/console/mod.rs` | `storage:measure`, `storage:prune`, `storage:expire`; usage in `package:list`; `set_expiry`; the scheduled tasks |
| `src/config/services.rs` | `STORAGE_PRUNE`, `STORAGE_EXPIRE` |
| `src/mail.rs`, `resources/views/mail/` | The 14-day notice |
| `src/testing.rs` | Minimal MP4 and WebM builders |
| `resources/js/pages/Dashboard/Wishes.vue`, `lifecycle/StoragePanel.vue`, `PackagePanel.vue` | Usage, warnings, removal date |
| `resources/js/components/WishForm.vue`, `WishMediaPicker.vue`, `translations.ts`, `resources/js/types.ts` | `storage_full`, `unreadable`, `busy`, the new props |
| `tests/` | The scenarios below |
| `README.md`, `AGENTS.md`, `deploy/`, `docs/backlog.md`, this file | Limits, retention, the commands, the settings, the cron entry; P8 and TD rows each updated in the pull request that changes them |

## Acceptance criteria

- Each invitation's usage counts only its own files, and matches the bytes stored.
- Guests can't attach a file that would take an invitation past its package's storage, and can still send their wish without it; a replacement no larger than the old file is always accepted; the couple can always remove files.
- A guest's photo that doesn't decode is refused; new guests' photos are stored without metadata and at most 2000 px.
- The audio and video checks log, and after their enforcing pull request refuse, a renamed file, a truncated MP4 and a video sent as a voice note, while every owner-supplied phone recording passes.
- Private and unapproved media are served only to the couple and the sender, with `no-store`, and never from another invitation's host; the photo and share card are cached for a year by browsers and five minutes by shared caches, and nothing but the file itself is cached.
- `storage:prune` without `--move` changes nothing; with it, it quarantines only orphans older than 7 days in invitations' own folders, and refuses in each case listed above. Nothing leaves the quarantine for 30 days, and `--restore` brings it back.
- `storage:expire` removes nothing while the mailer is `log` or its setting is off; once on, it removes attachments only after a delivered notice for the current period, at least 14 days old.
- **As built (PR 7)**, where the plan left a choice open or the code differs:
  - No queue: `Invitation::delete_files` runs after the rows are committed, inside `tokio::time::timeout` of `FILE_DELETION_BOUND` (10 seconds, a constant; the plan names no setting). A timeout or a failed delete is logged at `warn` and never fails the request or touches the rows. The log names the ids of the invitations whose folders weren't finished, and nothing about their guests.
  - An account's invitations share the one bound, deleted in turn.
  - Each invitation's two folders are deleted whole with `delete_directory`, which on the bucket is a listing of up to 1,000 keys and one batch delete per page in laravel-rust 0.7, so the usual invitation takes a few calls. Attachments in an invitation's folder are no longer deleted one by one; only those stored elsewhere (root `wishes/`, which prune never looks at) are deleted by name, in one batch and first.
  - A delete already handed to the server's disk when the bound ends may still finish; whatever it leaves is the same orphaned folder.
  - An attachment at root `wishes/` that fails or isn't reached within the bound is logged by path (a failed batch is read through `DeleteFailed::failures`, whose message names only the first), since prune never looks there and it must be deleted by hand.
  - The privacy promise holds while the daily prune runs and isn't refused: a quarantine is deleted once its date is more than 30 days old, so about 7 plus 30 days.
  - Deleting an account is refused («kept», shown on the account page) while it owns an invitation `Hosts::is_kept` protects, the rule the dashboard's delete already had (403), so an accidental deletion can't take the first wedding's wishes.
  - Tests stall the file step with a test-only switch (`Invitation::stall_file_deletes`, per thread, as a `#[laravel::test]` handles its requests on its own thread, and reset when its guard drops), which also shortens the bound to 100 ms so the suite doesn't wait 10 seconds.
- The couple see their usage against the limit, in Arabic and English, at 360 px.
- Owies & Israa's invitation keeps every wish and every file, has no limit, and is never touched by prune or expiry.

## Test scenarios

- `storage:measure` on rows with files, a missing file and already measured rows; run twice.
- Usage with a photo, each kind of attachment, a re-encoded photo, a replaced attachment and a deleted wish; two invitations side by side.
- Guests at the limit: a wish with an attachment that doesn't fit, the same without it, a replacement smaller than the old file over the limit, a larger one that fits only less the old file, and the page offering no attachments with less than 1 MB left. The couple's photo at the limit and its removal.
- An upgrade raising the limit; a complimentary invitation with no limit.
- The order of checks: an oversized file and a throttled guest never reach decoding.
- Content, with the test helper's files: valid MP4, MOV without `ftyp`, `largesize`, size 0 as the last box, `moov` at the end, fragmented; truncated; a PNG renamed `.mp4`; an M4A with cover art (accepted); MP4 and WebM voice notes with a video track; Ogg Opus and Theora; MP3 after ID3 with and without a frame sync. Each logged only, then refused once enforcing.
- A guest photo with location metadata, stored without it and scaled; one that doesn't decode; one that waits past the bound (`busy`).
- Media responses' `Cache-Control`, and each access case listed under [Private media](#private-media-and-caching-p8-4-med-4-td-4).
- `storage:prune` with each kind of orphan, a file less than 7 days old, one without `last_modified`, files under `wishes/` (never listed), a kept and a complimentary invitation's orphan, an empty database, a folder above the highest id, a named key missing from the listing, more than a quarter, the `media` disk, with and without `--force`; a row that points to a candidate between the listing and the move; quarantine older and younger than 30 days; `--restore`.
- Deleting an account with more files than 10 seconds allows: the rest quarantined by the next prune.
- `storage:expire` with `app.travel_to` and `mail::fake`: with the mailer `log` and the setting off (nothing sent or removed); the notice at 76 days, sent once; removal at 90 days only after a delivered notice; a failed send (no stamp, no removal); a new period after the notice (stamps cleared, nothing removed); an unpublished and an archived invitation whose period is over; a refunded one (nothing); a kept one (nothing).
- The scheduled tasks registered only with their settings on; a refusal reported as an error.
- Tenancy: one invitation's usage, prune and expiry never touch another's files.
- The migrations and `storage:measure` on a copy of the production database and bucket listing: nothing but sizes changes.

## Pull requests

1. **Sizes and usage** (P8-6): the columns, sizes written on upload, `storage:measure`, `storage_used`, the storage panel and `package:list`. The bar shows the usage against the limit before the next pull request enforces it.
2. **Storage limits** (P8-2): `Allowance`'s storage and upload limits, guests and the couple at the limit, replacements, "full".
3. **Guests' photos** (P8-3): re-encoded through `Photo`, bytes read after the permit, the wait bound, the order of checks.
4. **Audio and video checks, log-only** (P8-3): `src/support/media.rs` and the test helper.
5. **Private media and caching** (P8-4, TD-4): cache headers and the access tests.
6. **Quarantine of orphaned files** (P8-5, TD-2, TD-5): `storage:prune` with its guards, `--restore` and the 30-day purge; then the production dry run.
7. **Bounded deletes** (TD-7): deleting an invitation or account leaves what it can't finish to prune.
8. **Retention, built and switched off** (P8-5): `storage:expire`, `set_expiry`, the notice, the dashboard's dates.
9. **The schedule**: the tasks, their settings and the cron entry.
10. **Enforcing the audio and video checks** (P8-3; still to come, gated as in [Production, step by step](#production-step-by-step)), after a release's logs and the owner's recordings pass. The owner sends recordings from an iPhone (Safari), an Android phone (Chrome) and Firefox, recorded in the page and picked from the gallery; each is run through `media::check` (a test per recording, kept outside the repository if they are private) and must pass, and `grep "Media check would refuse"` over the release's logs must show only files that should be refused. Then a `would refuse` becomes a refusal, with its own message to the guest; `could not tell` (an MP3 with no frame found in 64 KB, an unknown Ogg codec, tracks past what is read) and `failed` (the check itself broke) stay accepted and logged.
11. **Browser check and docs.**

Each is reviewable alone and follows the usual process: a review, the fixes, green CI, then merged into `saas`. It is released to `main` with your approval, and the steps under [Production, step by step](#production-step-by-step) run with the releases they name.

## Decisions to confirm

Approved on 2026-12-31 as below, revised after the review.

| Decision | Proposed |
| --- | --- |
| Counting bytes | Each file's size on its row, summed per invitation; no running counter |
| Upload size per file | Fixed for every package: 10 MB photos and voice notes, 50 MB videos; packages differ in total storage |
| At the limit | Guests' attachments refused, their text accepted; replacements no larger than the old file always accepted; the couple can always remove; nothing deleted for being over |
| Owies & Israa's early files at `wishes/` | Left where they are, counted through their rows; out of every automated cleanup's reach |
| Guests' photos | Re-encoded like the couple's photo: upright, 2000 px, JPEG 85, no metadata; existing files untouched |
| Audio and video checks | Container structure only, best-effort; logged for one release, enforced after the owner's phone recordings pass; accepted types unchanged except a video sent as a voice note |
| Video and voice transcoding | None |
| Who sees private media | The couple and the guest who sent it, as today |
| Orphan cleanup | `storage:prune` quarantines orphans older than 7 days, in invitations' own folders only, with the guards above; deletes a quarantine only after 30 days |
| Retention after the period | Attachments removed 90 days after it ends, only after a delivered notice 14 days before; built now, switched off until Phase 11's mailer |
| Refunded or cancelled invitations | Attachments kept until deleted; revisited in Phase 10 or 11 |
| Bulk download | Not in this phase; each attachment downloads from the dashboard |
| Running it | The framework's scheduler, each task behind its own setting, off by default; never `--force` |

## Risks

- **Moving or losing Owies & Israa's files.** A backup comes first; prune only lists until told to move, never looks outside invitations' own folders, skips kept and complimentary invitations, refuses on a database older than the bucket or a listing missing a named key, and only quarantines. A quarantine is kept 30 days, and dated backups another 30.
- **The safety net depends on backups.** The quarantine and the backups are the way back from a mistake; if `deploy/backup.sh` stops, prune must be switched off until it runs again.
- **A size missing or wrong.** Usage is summed from rows, so a failed write can't leave a counter behind; `storage:measure` fills and reports what's missing.
- **Real recordings refused.** The checks log only until the owner's recordings and a release's logs pass, and the "video as voice note" check is best-effort.
- **Decoding guests' photos under load.** One at a time, with no memory held while waiting and the turn held until a decoding ends even when its guest has left, and refused as `busy` after 10 seconds rather than exhausting memory.
- **Removing attachments couples didn't know about.** Removal needs a delivered notice for the current period, and is off until real email exists.
- **Backups growing with storage.** Each day's `bucket.tar.gz` holds the whole bucket, which with many 2 to 5 GB invitations becomes costly; Phase 11 revisits it (NFR-6).
- **A limit enforced only in the browser.** The checks are in `Allowance`, on the server, with tests that send the request directly.

## Review of #55

A Fable review of the plan, before any code, found these; the lead's decisions on them are written into the design.

| Found | Now |
| --- | --- |
| A ZIP of every attachment needed a new crate and a temporary file of up to 5 GB on the server | Not in this phase; each attachment already downloads from the dashboard |
| Removal could happen without the couple being told: production's mailer is `log`, and the notice wasn't required to have been delivered | `storage:expire` removes only after a delivered notice at least 14 days old, and stays off while the mailer is `log` |
| A notice stamped for one period would have allowed removal in the next, after a renewal | `Invitation::set_expiry` clears the stamps whenever `expires_at` changes, in `grant`, `end_for` and `invitation:expire` |
| Prune's guards wouldn't catch a database older than the bucket or a partial listing; one day was too short; `--force` and an unknown `last_modified` were open | Refuses on a folder above the highest id or a named key missing from the listing; 7 days; no `--force` from the schedule; an unknown `last_modified` keeps the file |
| Prune deleted for good | It quarantines in `pruned/{date}/`, with `--restore`; only a quarantine older than 30 days is deleted |
| The structure checks missed `largesize`, size 0, fragmented files, MOV without `ftyp` and `moov` at the end; a `vide` handler alone would refuse cover art; Theora and MP3 after ID3 weren't handled | Each handled as in the table; a video track must hold real frames; Ogg's codec and MP3's frame sync read; the check is best-effort |
| Real phone recordings were promised as committed fixtures, and narrowing `audio/*` would refuse AAC, AMR, FLAC and AIFF | The owner supplies recordings; tests build minimal files with a shared helper; types stay as today; the checks log for a release before refusing |
| Decoding guests' photos under the one global permit, with bytes read before it, could hold many uploads in memory | Bytes are read after the permit; a 10-second wait bound answers `busy`; the memory needed is stated and checked |
| Retention and orphan cleanup were one command | `storage:expire` and `storage:prune` |
| Automation could reach root `wishes/`, and complimentary invitations weren't skipped | Only `invitations/{id}/` and `share-cards/{id}/` are looked at; kept and complimentary invitations are skipped |
| TD-7 (deletes inside the request) and TD-4 (no cache headers) were not covered; TD-2 and TD-5 weren't named | Bounded deletes with the rest left to prune; a year's cache for the versioned photo and share card, verified to work on file responses in 0.3.0; TD-2 and TD-5 closed by prune |
| "Expired" meant `is_expired()`, which is published only | `lifetime_over()`, whatever the status |
| Pull requests were too large to review alone | Eleven, each reviewable alone; the usage bar ships before enforcement |
| "Full" wasn't defined, and a replacement could be refused over the limit even when smaller | Full is less than 1 MB left; a replacement no larger than the old file is always accepted; tested |
| "At most a few hundred wishes" ignored Premium's no limit; one cache header for all media | The sum is one indexed aggregate whatever the count; `private, max-age=300` for approved public media, `no-store` for the rest |
| Moving or listing on the `media` disk, and moving a file a new row points to since the listing | Refused on `media`; the row and `last_modified` are read again before each move, for candidates only |
| Uploaded songs, the bulk download, checkout from the warnings, the privacy page and backup growth were unplaced | Listed under [Not in this phase](#not-in-this-phase), with Phase 9's privacy page quoting the retention rules and backups left to Phase 11 |

## Browser check

Run in Chromium on 2026-12-31, against the app with its built assets, on a database and local disk of its own, at 360 px (a phone) and 1280 px, in Arabic. The mailer was set to Resend with a made-up key, so retention counted as running, and every outbound request went to a closed port; no command that sends mail was run. One account owned five Premium invitations, their storage set lower in the package's snapshot: one near its limit (5.8 MB of 7 MB), one full (3.1 MB of 4 MB, Standard so an upgrade exists), one whose period had ended 60 days before, one whose attachments had been removed, and one for large photos. Every file was sent by a guest through the wish form.

- **A guest's photo:** a 9 MB, 4000 by 3000 photo with an EXIF orientation of 6, a camera name and a GPS position was stored as a 1.4 MB, 1500 by 2000 JPEG, upright, with no EXIF at all. A 64 MP baseline JPEG (8.8 MB) and a 24 MP progressive one were stored at most 2000 px; a 64 MP progressive one was refused for its dimensions («هذه الصورة كبيرة الأبعاد»), as its coefficients would pass the 256 MB budget.
- **Voice notes and videos** (an AAC M4A and H.264 MP4s) were stored as sent, with their sizes, and the log had no `Media check would refuse`.
- **The storage panel:**
  - near: «5.8 م.ب من 7 م.ب», split into photos, voice notes and videos, and «اقتربت الملفات من حدّ مساحة باقتك»;
  - full: «امتلأت مساحة باقتك…» and the link to the package panel, which scrolls to it;
  - period over: the day attachments will be removed, 30 January 2027 for a period that ended on 1 November 2026, in the wedding's time zone;
  - removed: the day they were removed, and that names, messages and the photo stayed.
- **Guests at the limit:** a 1.8 MB video with 1.2 MB left was refused with «لا تتسع هذه الدعوة لهذا الملف. جرّب ملفاً أصغر، أو أرسل تهنئتك دونه.», and the same wish was then sent once the file was removed. A full invitation's form offered no attachment.
- **Who sees what:** a stranger got the approved public photo (`200`, and `206` for a range, `private, max-age=300`) and nothing else: a private or pending attachment, the same photo at another invitation's host and another guest's pending video were `404` with `private, no-store`. The guest who sent a pending voice note got it (`200` and `206`, `private, no-store`) and saw it on the page, where a stranger saw only the approved one. The owner got every attachment from the dashboard with `private, no-store`; another account got `403`, and a signed-out visitor was sent to sign in.
- **Everywhere:** no page was wider than the screen (`scrollWidth` equal to the width), every page was right to left, no page logged an error, and the new controls were at least 44 px high once fixed. `storage:prune` without `--move` found no orphan among the 17 files, and `storage:expire` with `STORAGE_EXPIRE` off listed nothing due and said `Nothing was sent or removed: STORAGE_EXPIRE is off`.
- **Memory:** the app (a debug build) used 131 MB idle and at most 356 MB while three large photos, 64 MP and 24 MP, were decoded one after another, so one decode added about 225 MB, within the plan's 260 MB. The server's own free memory is step 4 of [Production, step by step](#production-step-by-step).

Found and fixed here:

- The full panel's upgrade link was a word inside the sentence, 34 px high at 360 px and 14 px at 1280 px. It is now on a line of its own, «رقِّ باقتك لمساحة أكبر», 44 px high, and a test reads the panel and fails on a link under `min-h-11`.

Left as they are: the RSVP limit notice's link of the same kind and the strip of wish numbers (20 px), both from Phase 7, move to the `ui` components of P9-7; the themes' language switch (26 px) and music button (41 px) are P11-7's.
