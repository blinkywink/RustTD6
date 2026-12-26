#!/bin/sh
# Starts tools/rec/minipc_loop.sh in the background unless it already runs (safe to call any time, e.g. from a scheduled task at logon):
#   sh tools/rec/minipc_loop_start.sh        log: ~/minipc_loop.log     stop it: kill the `bash tools/rec/minipc_loop.sh` process
cd "$(dirname "$0")/../.."
ps -ef | grep -a "minipc_loop.sh" | grep -av grep | grep -qa bash && { echo "minipc_loop already running"; exit 0; }
nohup bash tools/rec/minipc_loop.sh >> "$HOME/minipc_loop.log" 2>&1 &
echo "minipc_loop started"
