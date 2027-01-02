# Moving production to its own server

Status: prepared on 2027-01-02 at the owner's request; nothing here is done yet. The app runs today on `elnamaInventory` (Frankfurt, 164.90.161.42), a Forge server it shares with two other applications. This moves it to a server of its own before checkout opens, and leaves the old server for staging.

The move changes no code and no setting of the app. The new server is set up the same way as the old one, with the same site names and paths, so `deploy/`, the README and the `.env` stay true. Only the web daemon's ID in the deploy script changes.

## What runs today

Read from Forge and Cloudflare on 2027-01-02.

| Part | Today |
| --- | --- |
| Site `owiesandisraa.space` | Builds and runs the app from `main`, with zero-downtime deployments, in `/home/forge/owiesandisraa.space`. Domains: `owiesandisraa.space` (with `www` redirected to it) and the alias `app.owiesandisraa.space`. Certificates: Let's Encrypt, checked over HTTP |
| Site `marhab.app` | No repository: its Nginx passes every request to the same app. Domain `marhab.app` with wildcard subdomains. Certificate: Let's Encrypt for `marhab.app` and `*.marhab.app`, checked over DNS through the `_acme-challenge.marhab.app` CNAME |
| Web daemon | `/home/forge/owiesandisraa.space/current/target/release/wedding-invitation`, as `forge`, in `current` (ID 1278614, named in the deploy script) |
| Queue worker | The same binary with `queue:work database --sleep=3`, as `forge`, in `current` |
| Scheduled jobs | `deploy/backup.sh` nightly and `deploy/schedule.sh` every minute, as `forge` (README, "Backups" and "The schedule") |
| Data | `storage/app/database.sqlite` and `storage/app/private/` in the site's own folder, shared by releases; guests' files in the R2 bucket; backups in `/home/forge/backups/invitation` |
| DNS | Cloudflare zones `marhab.app` and `owiesandisraa.space`. `marhab.app` and `*.marhab.app` are A records to the server, not proxied, with automatic TTL. `owiesandisraa.space`, `app.` and `www.` are **proxied** through Cloudflare (an A record each for the first two, a CNAME for `www`) |

## The new server

Created by the owner in Forge, since it is a purchase on the owner's cloud account.

| Setting | Value |
| --- | --- |
| Provider and region | The same as today: DigitalOcean, Frankfurt |
| Size | 2 CPUs and 4 GB of memory, for the Rust build; 80 GB of disk or more, for the build cache, releases and the nightly copy of the bucket. Check the disk the backups take today (`du -sh ~/backups/invitation`) before choosing |
| Name | `marhab` |
| Type | App server, Ubuntu 24.04. No database is needed: the app uses SQLite |
| PHP | Whatever Forge installs; the app doesn't use it |
| Firewall | Forge's default: SSH, HTTP and HTTPS only. The app listens on `127.0.0.1:8000`, never on a public port |

Then, over SSH as `forge`:

```bash
sudo apt install -y sqlite3 build-essential pkg-config
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # Rust 1.99 or newer
node --version                                                   # 22.18 or newer; install it if Forge's is older
```

## Setting it up, before the move

Nothing in this part touches the running site. Every step can be undone by deleting what it made.

1. **The two sites, as today.** `owiesandisraa.space` with the repository `owiesnama/Invitation`, branch `main`, zero-downtime deployments on and quick deploy off for now; its alias `app.owiesandisraa.space` and the `www` redirect. Then `marhab.app` with no repository and wildcard subdomains allowed.
2. **Nginx.** In both sites, replace the `location /` and PHP blocks with `deploy/nginx-location.conf`, as the README's "On Laravel Forge" says.
3. **The `.env`.** Copy the old site's `.env` into the new site's, unchanged, in Forge's editor and never through a message or a document. `APP_KEY` must be the same: sessions, cookies and queued emails are sealed with it. `BACKUP_PATH` keeps its value, since the paths are the same.
4. **The first build, by hand.** A first build compiles every crate and takes longer than Forge's ten minutes. Over SSH, clone the repository somewhere temporary and run `cargo build --release --locked` once, which fills the shared build cache (`build-dir` in `.cargo/config.toml`); then deploy from Forge.
5. **The daemons.** Both as `forge`, in `/home/forge/owiesandisraa.space/current`, as the README's "The queue worker" has them. **Leave both stopped** until the move: the worker and the scheduler must never run on two servers at once, or an email could be sent twice.
6. **The deploy script.** Paste `deploy/forge-deploy.sh` into the site, with the new web daemon's ID in its `supervisorctl` line. The ID in the repository's copy is updated in a pull request after the move.
7. **The certificates, over DNS, before any traffic.**
   - `marhab.app` and `*.marhab.app`: Let's Encrypt with DNS verification. Forge gives a CNAME for `_acme-challenge.marhab.app`; if its target differs from today's, the record is changed in Cloudflare only at the move (step 5 below), and the certificate is issued then.
   - `owiesandisraa.space`, `www` and `app.owiesandisraa.space`: today's are checked over HTTP, which only works once the domain points at the new server. Ask for them with DNS verification instead, so they exist beforehand. These names are behind Cloudflare's proxy, which connects to the server over HTTPS: check the zone's SSL mode first, since under Full (strict) the new server must hold a valid certificate before the records are switched.
8. **A dry run.** Copy last night's backup (`database.sqlite` and `private.tar.gz`) into the new site's `storage/app`, start the web daemon alone, and check from any machine, without touching DNS:

   ```bash
   curl -sI --resolve marhab.app:443:NEW_IP https://marhab.app/ | head -1
   curl -sI --resolve owies-israa.marhab.app:443:NEW_IP https://owies-israa.marhab.app/ | head -1
   ```

   Then stop the daemon and delete that copy of the data, so the move starts clean.

## The move

Choose a quiet hour. Guests can't open invitations or send wishes for the few minutes between steps 2 and 6.

1. **Tell no one to deploy.** Nothing is merged into `main` during the move.
2. **Stop the old server's app:** in Forge, stop the web daemon and the queue worker, and delete or pause the two scheduled jobs (`schedule.sh` and `backup.sh`). From here nothing writes to the database.
3. **Back up,** over SSH on the old server: `cd /home/forge/owiesandisraa.space/current && deploy/backup.sh`. Check the new folder under `~/backups/invitation` holds `database.sqlite` and `private.tar.gz`.
4. **Copy the data** to the new server: that backup's `database.sqlite` into `/home/forge/owiesandisraa.space/storage/app/`, and `private.tar.gz` unpacked there as `private/`. The bucket isn't copied: both servers read the same one. Check on the new server:

   ```bash
   sqlite3 storage/app/database.sqlite 'PRAGMA integrity_check; SELECT COUNT(*) FROM invitations; SELECT COUNT(*) FROM wishes;'
   ```

   The counts must match the old server's.
5. **Start the new server's app:** the web daemon, then the queue worker. Repeat the dry run's two `curl --resolve` checks.
6. **Point DNS at the new server,** in Cloudflare: the A records `marhab.app` and `*.marhab.app`, and in the `owiesandisraa.space` zone the A records `owiesandisraa.space` and `app.owiesandisraa.space` (proxied, so they switch at once and visitors see no DNS change). Change the `_acme-challenge.marhab.app` CNAME if Forge gave a new target. With automatic TTL the change reaches most visitors within five minutes.
7. **Check, on the real addresses:**
   - `https://marhab.app` and `https://marhab.app/en/pricing` load, with a valid certificate;
   - `https://owiesandisraa.space` shows the invitation, with its photo and a wish's attachment (which come from the bucket);
   - sign in at `https://marhab.app/login` and open a dashboard;
   - send a test wish on a test invitation, and ask for a password reset for your own account: the email arrives;
   - the web daemon's log in Forge shows no error or startup warning.
8. **Turn the rest on:** the two scheduled jobs on the new server, then quick deploy if it was on. After a minute `~/logs/schedule.log` has a new line.
9. **Leave the old server's site stopped and untouched** for a week.

## Going back

Within the first minutes, if a check in step 7 fails: point the DNS records back at 164.90.161.42 and start the old daemons and scheduled jobs. Nothing was written on the old server since step 2, so anything guests sent to the new server in between is lost unless the new `database.sqlite` is copied back first (stop the new daemons, then copy it as in step 4, in the other direction).

After that, the new server is production: a problem is fixed there.

## After a week

- Delete the `owiesandisraa.space` and `marhab.app` sites from the old server, with their daemons, and keep one last copy of `~/backups/invitation`.
- Update the daemon ID in `deploy/forge-deploy.sh` and the server's name in the README, in a pull request.
- Set up staging on the old server (`staging.marhab.app`, from the `saas` branch, with the Paddle sandbox), as planned for Phase 6's sandbox gate.
- Cloudflare's proxy for `marhab.app` (P6-12) is turned on only after this move has settled.

## Who does what

| Step | Who |
| --- | --- |
| Create the server, the sites, the daemons and the certificates in Forge; copy the `.env` | The owner |
| The SSH steps (tools, first build, backup, copying the data) | The owner, or the developer with SSH access |
| The DNS changes in Cloudflare | The developer's session, at the owner's word, or the owner |
| The checks | Both |
