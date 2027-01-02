# The platform's own server

Status: done on 2027-01-02. `marhab.app` and `*.marhab.app` point at the new server. On the old one, at the owner's word, the app's two daemons are stopped and its two scheduled jobs deleted, so `owiesandisraa.space` is down; its site, database, bucket and the backup taken just before (`~/backups/invitation/2027-01-02T184131Z`) are untouched. The new server's two scheduled jobs exist (step 3). Still open from "The switch": the operator's account (step 2) and removing the old `marhab.app` site (step 6); step 1 applies only if the invitation is started again.

The owner's decision of 2027-01-02: the platform, `marhab.app`, runs alone on a server of its own, as a new instance with an empty database and its own bucket. The first invitation, `owiesandisraa.space`, stays on the old server with the database it has, and staging joins it there. Nothing is moved between the two: they are two installations of the same app.

## The two servers

| | `marhab` (new) | `elnamaInventory` (old) |
| --- | --- | --- |
| Where | DigitalOcean, Frankfurt, 134.209.251.74; 2 CPUs, 4 GB, 80 GB; Ubuntu 24.04, no database server | DigitalOcean, Frankfurt, 164.90.161.42; shared with two other applications |
| Serves | `marhab.app` and `*.marhab.app` | `owiesandisraa.space`; later `staging.marhab.app` |
| Forge site that builds the app | `marhab.app`, from `main`, zero-downtime deployments | `owiesandisraa.space`, from `main`, zero-downtime deployments |
| Folder | `/home/forge/marhab.app` | `/home/forge/owiesandisraa.space` |
| Database | `storage/app/database.sqlite` in that folder; started empty | The one it has |
| Bucket | `marhab-invitations` (Western Europe), with a key limited to it | `owiesandisraa-invitations` |
| Daemons | Web server (ID 1340731, named in the site's deploy script) and queue worker | Web server (ID 1278614) and queue worker |
| Certificate | Let's Encrypt for `marhab.app` and `*.marhab.app`, checked over DNS through the `_acme-challenge.marhab.app` CNAME, which both servers' Forge sites share | Let's Encrypt, checked over HTTP |

Each site's deploy script in Forge is `deploy/forge-deploy.sh` with its own web daemon's ID in the `supervisorctl` line. Each site's Nginx has the two blocks from `deploy/nginx-location.conf`.

## The new instance's settings

Its `.env` was copied from the old site's inside Forge, never through a message or a document, and differs only in:

| Setting | New instance |
| --- | --- |
| `APP_KEY` | A key of its own |
| `DATABASE_URL` | The database in `/home/forge/marhab.app/storage/app/` |
| `SESSION_COOKIE` | `marhab_session` |
| `AWS_BUCKET`, `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` | The `marhab-invitations` bucket and its own key |
| `INVITATION_DOMAINS` | Empty: no invitation there has a domain of its own |

Two instances must never share a bucket: each one's `storage:prune` takes the other's files for orphans, and their invitations' numbers collide.

## A first build on a new server

A first build compiles every crate and takes longer than the ten minutes Forge gives a deploy, so the first deploys fail. Run `cargo build --release --locked` once in the failed release's folder, outside Forge's deploy (over SSH, or detached from a site command), which fills the shared build cache (`build-dir` in `.cargo/config.toml`); then deploy from Forge. The server needs Rust for the `forge` user (`rustup`); Forge's own Node and `sqlite3` are enough.

## The switch

The steps as planned; the status above says which are done.

1. **Decide what the old instance's platform address becomes.** Today it is `marhab.app`: the owner signs in there to moderate `owiesandisraa.space`. After the switch it needs an address on the old server, such as `app.owiesandisraa.space`, which Nginx there redirects to `marhab.app` today: change `APP_URL` in the old site's `.env`, remove that redirect, and restart its daemons.
2. **Accounts.** None exists on the new instance, and registration is closed as in production. Whoever registered at `marhab.app` before the switch stays in the old database. Create the operator's account on the new instance, and open registration when the owner says.
3. **The scheduled jobs on the new server,** as the `forge` user: `cd /home/forge/marhab.app/current && deploy/backup.sh` nightly and `/home/forge/marhab.app/current/deploy/schedule.sh` every minute. Check the first backup before relying on `STORAGE_PRUNE`, as the README's "The schedule" says.
4. **Point DNS at the new server,** in Cloudflare: the A records `marhab.app` and `*.marhab.app` to 134.209.251.74. The `owiesandisraa.space` zone doesn't change.
5. **Check:** `https://marhab.app` and `https://marhab.app/en/pricing` load with a valid certificate; sign in and create an invitation; ask for a password reset and see the email arrive; the web daemon's log shows no error or startup warning.
6. **Remove the `marhab.app` site from the old server** once the switch has settled. Its certificate there can no longer renew over HTTP, and nothing reaches it.

Going back is pointing the two A records at 164.90.161.42 again; anything created on the new instance in between stays in its own database.

## Staging

Set up on 2027-01-02 on the old server, as an installation of its own:

| Part | Staging |
| --- | --- |
| Address | `staging.marhab.app` and `*.staging.marhab.app`, A records of their own to 164.90.161.42; Nginx answers every page with `X-Robots-Tag: noindex, nofollow` |
| Forge site | `staging.marhab.app`, from the `saas` branch, zero-downtime deployments, in `/home/forge/staging.marhab.app` |
| Port | `SERVER_PORT=8001`, which its Nginx blocks pass to, so it never meets an app on 8000 |
| Database and bucket | Its own database in the site's `storage/app/`; the bucket `marhab-staging` with a key limited to it |
| Email | `MAIL_MAILER=log`: nothing is sent; a link is read from the worker's log |
| Daemons | Web server (ID 1340975, named in the site's deploy script) and queue worker |
| Scheduled work | None: `STORAGE_PRUNE` and `STORAGE_EXPIRE` are off and no scheduler job runs |
| Paddle | `CHECKOUT=requests` and `PADDLE_ENVIRONMENT=sandbox`; the owner fills in the sandbox key, client token and webhook secret in the site's `.env` in Forge |

## After the switch

- On the new server the scheduler job runs the binary itself (`schedule:run --quiet`, appending to `~/logs/schedule.log`), since `deploy/schedule.sh` on `main` still names the old site's folder; change the job to `/home/forge/marhab.app/current/deploy/schedule.sh` once the script that runs its own site is released.

- Cloudflare's proxy for `marhab.app` (P6-12) is turned on only after the switch has settled.
