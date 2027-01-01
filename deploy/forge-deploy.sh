# Forge deploy script for owiesandisraa.space, a zero-downtime site: each deploy builds in a new release folder and
# switches to it only when every step succeeds. Paste this into the site's "Deploy Script" in Forge, with the
# daemon's ID in the last line (daemon-1278614 is owiesandisraa.space's). The database and guests' files stay in the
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

# The terms, privacy and refund policies must be the owner's approved text: a draft, or a placeholder left in one,
# stops the deploy here, before anything changes.
./target/release/wedding-invitation legal:check
./target/release/wedding-invitation migrate --force

$ACTIVATE_RELEASE()
sudo -n supervisorctl restart 'daemon-1278614:*'
