# Forge deploy script for owiesandisraa.space.
# Paste this into the site's "Deploy Script" in Forge, and replace DAEMON_ID with the ID Forge shows for the daemon.

# Stop at the first failure, so a migration that refuses to run leaves the running app as it was.
set -e

cd $FORGE_SITE_PATH
git pull origin $FORGE_SITE_BRANCH

source $HOME/.cargo/env

npm ci
npm run build
cargo build --release

./target/release/wedding-invitation migrate --force

sudo -S supervisorctl restart daemon-DAEMON_ID:*
