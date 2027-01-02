#!/usr/bin/env bash
# Runs the app's scheduler once; a Forge scheduled job runs it every minute. Forge sends a job's output to a log of
# its own that each run replaces, so the scheduler's output is appended to a file here instead. It runs the site it
# is called from (`/home/forge/<site>/current/deploy/schedule.sh`), so each installation's job names its own.
set -e

log_dir=/home/forge/logs
mkdir -p "$log_dir"
cd "$(dirname "$0")/.."
./target/release/wedding-invitation schedule:run --quiet >> "$log_dir/schedule.log" 2>&1
