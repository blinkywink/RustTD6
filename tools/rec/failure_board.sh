#!/bin/sh
# Builds the failure board on the Mac (about 5 s, reads the kept compare results) and copies board.md / table.tsv to the shared path
#   C:/Users/Admin/Desktop/rrbtd6/research/dumps/wip/failure_board/   (read it from there; the Mac copy is ~/failure_board)
cd "$(dirname "$0")/../.."
M="ssh -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"
D=${FAILURE_BOARD_DIR:-C:/Users/Admin/Desktop/rrbtd6/research/dumps/wip/failure_board}
mkdir -p "$D"
# sh tools/rec/failure_board.sh --first <group / tower / name pattern>: replays that group's 10 shortest differing recordings on the
# newest pubsync build (Mac's short line) and prints each one's earliest difference with its roundTime
if [ "$1" = --first ]; then
  $M 'cat > ~/failure_board.py' < tools/rec/failure_board.py
  exec $M "python3 ~/failure_board.py --out ~/failure_board --first '$2'"
fi
$M 'cat > ~/failure_board.py' < tools/rec/failure_board.py
[ -f research/dumps/wip/rerecord_58_2.txt ] && $M 'cat > ~/rerecord_58_2.txt' < research/dumps/wip/rerecord_58_2.txt
$M 'python3 ~/failure_board.py --out ~/failure_board --rerecord ~/rerecord_58_2.txt' > "$D/board.stdout.txt" || exit 1
$M 'test -f ~/failure_board/firsts.tsv && python3 ~/failure_board.py --out ~/failure_board --lists' >> "$D/board.stdout.txt" 2>&1
$M 'cd ~/failure_board && tar -cf - owners 2>/dev/null' | tar -xf - -C "$D" 2>/dev/null
for f in board.md table.tsv firsts.tsv; do $M "cat ~/failure_board/$f" > "$D/$f"; done
head -6 "$D/board.md" | tail -3
