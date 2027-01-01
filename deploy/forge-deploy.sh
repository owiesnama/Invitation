# Forge deploy script for owiesandisraa.space, a zero-downtime site: each deploy builds in a new release folder and
# switches to it only when every step succeeds. Paste this into the site's "Deploy Script" in Forge, with the web
# server daemon's ID in the supervisorctl line (daemon-1278614 is owiesandisraa.space's). The database and guests' files stay in the
# site's own storage/app, shared by releases.

set -e

$CREATE_RELEASE()
cd "${FORGE_RELEASE_DIRECTORY:?}"

if [ -f "$HOME/.cargo/env" ]; then
    source "$HOME/.cargo/env"
fi

test -f .env || { echo 'Missing production .env'; exit 1; }

# The database and guests' files live in the site's own storage/app, which every release shares.
shared="${FORGE_SITE_ROOT:?}/storage/app"
mkdir -p "$shared"
test -w "$shared" || { echo "$shared is not writable by the site user"; exit 1; }
if [ "$(realpath -m storage/app)" != "$(realpath "$shared")" ]; then
    rm -rf storage/app
    ln -s "$shared" storage/app
fi

npm ci --include=dev
npm run build
cargo build --release --locked

# The terms, privacy and refund policies are released as drafts for now (the owner's decision of 2027-01-01), so a
# draft only prints what is left. Phase 6's pull request 8 makes a draft stop the deploy here again before checkout.
./target/release/wedding-invitation legal:check || echo 'Warning: legal:check did not pass (drafts, or see its output above).'
./target/release/wedding-invitation migrate --force

$ACTIVATE_RELEASE()
sudo -n supervisorctl restart 'daemon-1278614:*'
# The queue worker, the site's second daemon, finishes the email it is sending and exits; its daemon starts it again
# from the new release. The signal goes through the database cache, so this needs no daemon ID and succeeds even
# before the worker's daemon exists. The release is already live here, so a failure only warns.
./target/release/wedding-invitation queue:restart || echo 'Warning: queue:restart failed; restart the worker daemon in Forge.'
