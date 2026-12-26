#!/bin/bash
# Runs inside the container: loop_run.sh <exe> <jobs> < list of recording paths; prints "<path>|MATCH/DIFF line" per recording.
EXE=$1; J=$2; export EXE
xargs -P $J -n 10 bash -c 'l=$(mktemp); printf "%s\n" "$@" > $l; RRBTD6_REC_LIST=$l $EXE compare_recording --ignored --nocapture 2>&1 | awk "/^REC /{p=\$2; next} p!=\"\" && /^(MATCH|DIFF)/{print p \"|\" \$0; p=\"\"}"; rm -f $l' _
