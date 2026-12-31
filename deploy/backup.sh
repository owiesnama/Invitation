#!/usr/bin/env bash
# Copies the guest wishes (the database and every attachment, on the server and
# in the bucket) into a dated folder, and removes backups older than KEEP_DAYS.
# Run it from the site's `current` directory; it is safe to run while the app is
# serving guests.
set -euo pipefail

destination="${1:-$HOME/backups/invitation}"
keep_days="${KEEP_DAYS:-30}"
target="$destination/$(date -u +%Y-%m-%dT%H%M%SZ)"

command -v sqlite3 >/dev/null || { echo "The sqlite3 command is missing: sudo apt install sqlite3" >&2; exit 1; }
# sqlite3 would create an empty database and back that up instead.
[ -s storage/app/database.sqlite ] || { echo "No database at $PWD/storage/app/database.sqlite" >&2; exit 1; }
# With every file in the bucket the server's folder may never have been made; its archive is then empty.
mkdir -p storage/app/private

mkdir -p "$target"

# The database runs in WAL mode, so copying the file could miss the latest
# wishes; SQLite's own backup takes a consistent copy.
sqlite3 storage/app/database.sqlite ".backup '$target/database.sqlite'"
[ "$(sqlite3 "$target/database.sqlite" 'PRAGMA integrity_check')" = ok ]

tar -czf "$target/private.tar.gz" -C storage/app private

# Files in the bucket go into a copy kept beside the backups, refreshed each time, and into this backup's archive.
# A failure there still leaves the database and the server's files backed up; the script then exits with an error.
bucket_failed=0
./target/release/wedding-invitation storage:download "$destination/bucket" || bucket_failed=1
if [ -d "$destination/bucket" ]; then
    tar -czf "$target/bucket.tar.gz" -C "$destination" bucket
fi

find "$destination" -mindepth 1 -maxdepth 1 -type d -not -name bucket -mtime +"$keep_days" -exec rm -rf {} +

echo "$target"
[ "$bucket_failed" = 0 ] || { echo "The bucket's files could not all be downloaded; see the log." >&2; exit 1; }
