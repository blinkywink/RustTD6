#!/bin/sh
# Run the recording regression (tools/rec/compare.sh) on the owner's Mac instead of this PC.
#   sh tools/rec/mac_regress.sh [compare.sh args...]     e.g. --brief $(cat sets.txt)
#   RRBTD6_BASELINE=<before file on this PC> sh tools/rec/mac_regress.sh --brief <sets>
# Syncs this checkout's tracked files (working-tree content, uncommitted edits included; REF=<commit> sends that commit instead) to ~/$MAC_DIR
# (default ~/rrbtd6-regress-tower, whose local_extracted and research link to ~/rrbtd6-regress) and the
# game data the sim reads (local_extracted/game/*.json, maps/*/map.json: only files that differ in
# size) to ~/rrbtd6-regress, then runs compare.sh there with RRBTD6_JOBS (default 8). Recordings are
# already on the Mac (tools/rec/sync_mac.sh). Output and website/regression_last.txt come back here.
{   # (In braces, so the shell has read all of it before it starts: an edit during a run broke that run, 2026-12-26.)
set -e
cd "$(dirname "$0")/../.."
[ "${HOST:-mac}" = minipc ] && exec sh tools/rec/remote_regress.sh "$@"   # second compare host: Linux mini PC (docker), same output
M="ssh -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"
D=${MAC_DIR:-rrbtd6-regress-tower}   # code folder; local_extracted + research are symlinks to ~/rrbtd6-regress
if [ -n "$REF" ]; then   # REF=<commit>: send that commit's files instead of the working tree (others' uncommitted edits left out)
  git archive -o /tmp/$$.mac_regress_ref.tar "$REF" && $M "cat > ~/$D/.ref.tar" < /tmp/$$.mac_regress_ref.tar
  $M "cat > ~/$D/.sync_unpack.py" < tools/rec/sync_unpack.py; $M "cd ~/$D && python3 .sync_unpack.py .ref.tar && rm .ref.tar"
else
  git ls-files -z | grep -zv '^research/' | tar --null -cf - -T - > /tmp/$$.mac_src.tar; $M "cat > ~/$D/.sync_unpack.py" < tools/rec/sync_unpack.py; $M "cd ~/$D && python3 .sync_unpack.py -" < /tmp/$$.mac_src.tar; rm -f /tmp/$$.mac_src.tar
fi
# Game data: send files whose size differs, always the main checkout's: a worktree with its own older copy sent that and
# replaced everyone's (2026-12-26: 263 files at each of one worktree's builds). MAC_OWN_DATA=1: this folder's.
X=$(git worktree list --porcelain | sed -n '1s/^worktree //p'); [ -z "${MAC_OWN_DATA:-}" ] && [ -d "$X/local_extracted/game" ] || X=.
# (find prints the sizes itself: a `wc` per file took minutes under Git Bash.)
(cd "$X" && find -L local_extracted/game -maxdepth 1 -name '*.json' -printf '%p %s\n'; find -L local_extracted/game/mk local_extracted/maps local_extracted/map_editor -name '*.json' -printf '%p %s\n') \
  | LC_ALL=C sort > /tmp/$$.mac_data_pc.txt
$M 'cd ~/rrbtd6-regress && (find local_extracted/game -maxdepth 1 -name "*.json" -exec stat -f "%N %z" {} +; find local_extracted/game/mk local_extracted/maps local_extracted/map_editor -name "*.json" -exec stat -f "%N %z" {} +) | LC_ALL=C sort' > /tmp/$$.mac_data_mac.txt
LC_ALL=C comm -23 /tmp/$$.mac_data_pc.txt /tmp/$$.mac_data_mac.txt | sed 's/ [0-9]*$//' > /tmp/$$.mac_data_send.txt
[ -s /tmp/$$.mac_data_send.txt ] && { echo "sending $(wc -l < /tmp/$$.mac_data_send.txt) data files"; tar -C "$X" -cf - -T /tmp/$$.mac_data_send.txt | $M 'cd ~/rrbtd6-regress && tar -xf -'; }
rm -f /tmp/$$.mac_*
[ -n "${SYNC_ONLY:-}" ] && exit 0   # SYNC_ONLY=1: just send the code and data
BASE=""
if [ -n "$RRBTD6_BASELINE" ]; then
  $M "cat > ~/$D/.baseline.txt" < "$RRBTD6_BASELINE"; BASE="RRBTD6_BASELINE=\$HOME/$D/.baseline.txt"
fi
# ~/mac_slot.sh: at most MAC_SLOTS (3) heavy jobs at once across all sessions (waits for a free slot).
$M "cd ~/$D && export PATH=\$HOME/.cargo/bin:\$PATH CARGO_BUILD_JOBS=5 && $BASE RRBTD6_JOBS=${RRBTD6_JOBS:-5} ~/mac_slot.sh sh tools/rec/compare.sh $*"
$M "cat ~/$D/website/regression_last.txt" > website/regression_last.txt 2>/dev/null || true
$M "cat ~/$D/website/regression_matched.txt" > website/regression_matched.txt 2>/dev/null || true
exit 0
}
