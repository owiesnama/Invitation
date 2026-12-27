# Forge deploy script for owiesandisraa.space, a zero-downtime site: each deploy builds in a new release folder and
# switches to it only when every step succeeds. Paste this into the site's "Deploy Script" in Forge, with the
# daemon's ID in the last line. The database and guests' files stay in the site's own storage/app, shared by releases.

set -e

$CREATE_RELEASE()
cd "$FORGE_RELEASE_DIRECTORY"

if [ -f "$HOME/.cargo/env" ]; then
    source "$HOME/.cargo/env"
fi

test -f .env || { echo 'Missing production .env'; exit 1; }
test -w "$FORGE_SITE_ROOT/storage/app" || {
    echo 'The shared SQLite directory is not writable by the site user'
    exit 1
}
mkdir -p storage/app

# Guests' attachments and share cards live outside the releases, like the database.
for dir in private public; do
    mkdir -p "$FORGE_SITE_ROOT/storage/app/$dir"
    rm -rf "storage/app/$dir"
    ln -sfn "$FORGE_SITE_ROOT/storage/app/$dir" "storage/app/$dir"
done

npm ci --include=dev
npm run build
cargo build --release --locked

./target/release/wedding-invitation migrate --force

$ACTIVATE_RELEASE()
sudo -n supervisorctl restart 'daemon-1278614:*'
