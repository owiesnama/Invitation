#!/usr/bin/env bash
# Runs the app's scheduler once; a Forge scheduled job runs it every minute. Forge sends a job's output to a log of
# its own that each run replaces, so the scheduler's output is appended to a file here instead.
set -e

log_dir=/home/forge/logs
mkdir -p "$log_dir"
cd /home/forge/owiesandisraa.space/current
./target/release/wedding-invitation schedule:run --quiet >> "$log_dir/schedule.log" 2>&1
