#!/usr/bin/env bash
# Copies the guest wishes (the database and every attachment) into a dated
# folder, and removes backups older than KEEP_DAYS. Run it from the site's
# `current` directory; it is safe to run while the app is serving guests.
set -euo pipefail

destination="${1:-$HOME/backups/invitation}"
keep_days="${KEEP_DAYS:-30}"
target="$destination/$(date -u +%Y-%m-%dT%H%M%SZ)"

mkdir -p "$target"

# The database runs in WAL mode, so copying the file could miss the latest
# wishes; SQLite's own backup takes a consistent copy.
sqlite3 storage/app/database.sqlite ".backup '$target/database.sqlite'"
[ "$(sqlite3 "$target/database.sqlite" 'PRAGMA integrity_check')" = ok ]

tar -czf "$target/private.tar.gz" -C storage/app private

find "$destination" -mindepth 1 -maxdepth 1 -type d -mtime +"$keep_days" -exec rm -rf {} +

echo "$target"
