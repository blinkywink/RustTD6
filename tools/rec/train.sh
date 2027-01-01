#!/bin/bash
# One shared test build for several sessions' fixes (each behind its own RRBTD6_NO_<NAME> switch), so
# they don't each build the game. The build lives on the Mac in ~/rrbtd6-train.
#   sh tools/rec/train.sh build <branch>...        pubsync + these branches (a branch that conflicts
#                                                  is left out and named), built on the Mac
#                                                  (wt:<worktree folder name> = that session's files as
#                                                  they are now, uncommitted edits included)
#   sh tools/rec/train.sh ab NAME=1 [NAME=1...] -- <sets>     the sets with those switches set
#                                                  ("before"), then without: newly differ / newly match
#                                                  (TRAIN_BOTH="NAME=1 ..." in front: set in both halves)
#   sh tools/rec/train.sh run [NAME=1...] -- <compare.sh args>    one run (--brief <sets>, --one <rec>)
#   sh tools/rec/train.sh info                     which commit and branches the current build has
# At most 3 runs at a time on the Mac, 5 recordings each; more wait their turn.
set -eu
# Runs from a copy of itself: Windows can't replace a script that a waiting build has open.
if [ -z "${TRAIN_ROOT:-}" ]; then
  TRAIN_ROOT=$(cd "$(dirname "$0")/../.." && pwd); export TRAIN_ROOT
  t=$(mktemp -d)/train.sh; cp "$0" "$t"; exec bash "$t" "$@"
fi
cd "$TRAIN_ROOT"
M="ssh -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"
W="${TRAIN_DIR:-C:/Users/Admin/Desktop/rrbtd6-train}"
cmd="${1:-}"; [ $# -gt 0 ] && shift
switches() {   # leading NAME=VALUE words into SW, the rest after -- into REST
  SW=""; while [ $# -gt 0 ] && [ "$1" != "--" ]; do
    case "$1" in RRBTD6_[A-Z0-9_]*=[A-Za-z0-9_.,-]*|DBG[A-Z0-9_]*=[A-Za-z0-9_.,-]*) SW="$SW $1";; *) echo "not a switch: $1"; exit 2;; esac; shift
  done
  [ $# -gt 0 ] && shift; REST="$*"
  [ -n "$REST" ] || { echo "no sets given (after --)"; exit 2; }
}
# Game data: ~/rrbtd6-data/<game_data step>, never changed once made; `current` is the newest. A run keeps the
# one it started with. TRAIN_DATA=<step>: that one.
# TRAIN_EXE=<commit in bin/>: that build, not the newest (another session's may replace it meanwhile).
RUN='cd ~/rrbtd6-train && E='"${TRAIN_EXE:-\$(readlink bin/current)}"' && echo "build $E" && { [ -x bin/$E ] || { echo "no build $E on the Mac: train.sh build it first, or pick one of ~/rrbtd6-train/bin"; exit 1; }; } && export RRBTD6_REC_DATA=$(readlink ~/rrbtd6-data/'"${TRAIN_DATA:-current}"' || echo ~/rrbtd6-data/'"${TRAIN_DATA:-current}"') && echo "data $RRBTD6_REC_DATA" && bash ~/data_check.sh "$E" "$RRBTD6_REC_DATA" && export RRBTD6_TEST_EXE=$HOME/rrbtd6-train/bin/$E MAC_SLOT_DIR=$HOME/.mac_runs MAC_SLOTS=3 RRBTD6_JOBS=5'
# Where a build is made: on the Mac (about 75 s and its line), or here (tools/rec/mac_xbuild.sh, 3 to 6 minutes) when two or
# more others run or wait on the Mac or in this script's line, this PC's line is empty and 9 GB of memory are free. The same results:
# b06c1ab85 built both ways, mix + wide, every frame's checksum of 1394 recordings (2026-12-25). TRAIN_WHERE=mac / pc: by hand.
on_pc() {
  macn=? pcn=?
  case "${TRAIN_WHERE:-}" in mac) return 1;; pc) return 0;; esac
  [ -x C:/Users/Admin/Desktop/rrbtd6-mac-xbuild/rustc_wrap.exe ] || return 1
  macn=$($M 'n=0; for t in ~/.mac_builds.q/*; do kill -0 ${t##*-} 2>/dev/null || continue; case "$(cat $t)$(ps -o command= -p ${t##*-})" in [wr]*mac_*|[wr]*_slot*) n=$((n+1));; esac; done; echo $n')
  pcn=0; for f in $(ls "$HOME/.pc_slot_queue" 2>/dev/null); do [ -d "/proc/${f##*-}" ] && grep -qaE "pc_slot|pc_match|pc_check2?_run" "/proc/${f##*-}/cmdline" 2>/dev/null && pcn=$((pcn + 1)); done
  # (train.sh's own line stands before the Mac's: the builds in it that this one doesn't hold.)
  for f in $(ls "$HOME/.train_queue" 2>/dev/null); do
    [ "${f##*-}" != $$ ] && [ -d "/proc/${f##*-}" ] && grep -qa train.sh "/proc/${f##*-}/cmdline" 2>/dev/null || continue
    for b in $(cat "$HOME/.train_queue/$f"); do case " $* " in *" $b "*) ;; *) macn=$((macn + 1)); break;; esac; done
  done
  mem=$(awk '/MemFree/{print int($2/1048576)}' /proc/meminfo)
  [ "$macn" -ge 2 ] && [ "$pcn" -eq 0 ] && [ "$mem" -ge 9 ]
}
# Is the train.sh with this pid still running? On a very busy PC /proc/<pid>/cmdline can come back empty for a while: that is
# not a dead one (2026-12-25: two builds got into the shared folder, and f306dc2f0 held the other one's code).
alive() {
  local i x
  for i in 1 2 3 4 5; do
    [ -n "$1" ] && [ -d "/proc/$1" ] || return 1
    x=$(tr '\0' ' ' < "/proc/$1/cmdline" 2>/dev/null || true)
    case "$x" in *train.sh*) return 0;; ''|'<'*) sleep 1;; *) return 1;; esac
  done
  return 0
}
case "$cmd" in
  build)
    PCB="$HOME/.train_pc"; mkdir -p "$PCB"   # builds under way on this PC: <commit>.src, <commit>.pid
    pc_alive() { [ -f "$1" ] && grep -qa train.sh "/proc/$(cat "${1%.src}.pid" 2>/dev/null)/cmdline" 2>/dev/null; }
    # One build at a time, first come, first served: they share the folder, and a second one copying its
    # files in would end up under the first one's name. A ticket whose process has ended doesn't count.
    Q="$HOME/.train_queue"; mkdir -p "$Q"; now=${TRAIN_NOW:-$(date +%s)}
    # (TRAIN_NOW=1 stands ahead of whatever has waited less than 40 minutes, not of everything: urgent builds one after another
    # held a normal one for three hours, 2026-12-30.)
    [ "$now" = 1 ] && now=$(($(date +%s) - 2400)); echo "$*" > "$Q/$now-$$"
    older() {
      for f in $(ls "$Q" | sort -t- -k1,1n -k2,2n); do
        [ "$f" = "$now-$$" ] && return 1
        alive "${f##*-}" && { echo "$f"; return 0; }
      done; return 1
    }
    while o=$(older); do [ "$o" = "${said:-}" ] || echo "waiting for build $o: $(cat "$Q/$o")"; said=$o; sleep 5; done
    # The line's head takes the lock too: a priority ticket (TRAIN_NOW=1) stands before the build that is already
    # merging in the shared folder, and reset it under it (5be43916f lacked two of its branches, 2026-12-23).
    L="$HOME/.train_running"
    until [ "$(cat "$L/pid" 2>/dev/null)" = $$ ]; do
      if mkdir "$L" 2>/dev/null; then echo $$ > "$L/pid"; continue; fi
      h=$(cat "$L/pid" 2>/dev/null)
      if [ -n "$h" ] && ! alive "$h" && [ "$(cat "$L/pid" 2>/dev/null)" = "$h" ]; then mv "$L" "$L.$$" 2>/dev/null && rm -f "$L.$$/pid" && rmdir "$L.$$"; continue; fi
      sleep 3
    done
    while $M 'pgrep -f "[t]arget-dir ../target/train" >/dev/null'; do sleep 5; done
    # The builds waiting behind this one go in with it (their rules have switches), and a request that an
    # earlier build already holds, at the same commits, is done. `build pubsync` stays pubsync alone, for
    # checking merges; TRAIN_ALONE=1: only the named branches.
    base=$(git rev-parse pubsync)
    if [ "$*" = pubsync ]; then
      s=$(git rev-parse --short pubsync)
      $M "[ -x ~/rrbtd6-train/bin/$s ]" && { echo "already built: $s = pubsync"; exit 0; }
    else
      need="$base"; for b in "$@"; do case "$b" in wt:*) need=""; break;; esac; need="$need $(git rev-parse "$b^{commit}")"; done
      if [ -n "$need" ] && [ -z "${TRAIN_ALONE:-}" ]; then
        have=$($M "cd ~/rrbtd6-train/bin 2>/dev/null && for f in \$(ls -t *.src 2>/dev/null); do ok=1; for h in $need; do grep -q \$h \$f || ok=; done; [ -n \"\$ok\" ] && [ -x \${f%.src} ] && { cat \$f; break; }; done; true")
        [ -n "$have" ] && { echo "already built (use TRAIN_EXE=<its commit>): $have"; exit 0; }
        for f in $(ls "$PCB"/*.src 2>/dev/null); do   # one that this PC is building right now holds them all: wait for it, then look again
          ok=1; for h in $need; do grep -q "$h" "$f" || ok=; done
          [ -n "$ok" ] && pc_alive "$f" || continue
          rm -rf "$L"; echo "already being built on this PC: $(cat "$f")"; while pc_alive "$f"; do sleep 5; done
          TRAIN_NOW=$now exec bash "$0" build "$@"
        done
      fi
      own=" $* "
      [ -n "${TRAIN_ALONE:-}" ] || for f in $(ls "$Q" | sort -t- -k1,1n -k2,2n); do
        # (The folder test first: it starts no program. With 1,270 old tickets the greps alone took 12 minutes a build, 2026-12-26.)
        [ "$f" != "$now-$$" ] && [ -d "/proc/${f##*-}" ] && grep -qa train.sh "/proc/${f##*-}/cmdline" 2>/dev/null || continue
        for b in $(cat "$Q/$f"); do
          case "$b" in pubsync|wt:*) continue;; esac
          case " $* " in *" $b "*) continue;; esac
          git rev-parse -q --verify "$b^{commit}" >/dev/null && set -- "$@" "$b"
        done
      done
      [ " $* " = "$own" ] || echo "building the waiting ones too: $*"
    fi
    src="$base"
    [ -d "$W" ] || git worktree add --detach "$W" pubsync >/dev/null
    # (The folder is this script's alone, and the lock is held: a merge that an earlier build left half done is thrown
    # away. `merge --abort` refuses when a file differs from the index, and every later build failed, 2026-12-25.)
    git -C "$W" reset -q --hard
    git -C "$W" checkout -q --detach "$base"
    in=""
    for b in "$@"; do
      case "$b" in wt:*)   # a session worktree with its uncommitted edits (a snapshot commit; the worktree isn't touched)
        n=${b#wt:}; d=C:/Users/Admin/Desktop/rrbtd6/.claude/worktrees/$n; h=$(git -C "$d" rev-parse HEAD)
        c=$(git -C "$d" stash create "train: $n" 2>/dev/null || true); b=${c:-$h}
        echo "$n: $(git -C "$d" rev-parse --short "$b")";;
      esac
      # (Its commit now, for the merge and the label alike: one made during this loop is not in the build, 2026-12-22.)
      h=$(git rev-parse "$b^{commit}"); prev=$(git -C "$W" rev-parse HEAD); was="$in"
      if git -C "$W" merge -q --no-edit "$h" >/dev/null 2>&1; then in="$in $b"
      # Conflicts only in files the program isn't built from (notes, scripts): keep this side's, go on.
      elif ! git -C "$W" diff --name-only --diff-filter=U | grep -qE '^(renderer|coop|vendor|launcher|specs|Cargo)' && \
           git -C "$W" diff --name-only --diff-filter=U | grep -q . && \
           git -C "$W" diff --name-only --diff-filter=U | (cd "$W" && xargs git checkout -q --ours --) && \
           git -C "$W" add -u && git -C "$W" commit -q --no-edit; then in="$in $b"; echo "  (took it, without its clashing notes / scripts)"
      else echo "LEFT OUT (conflicts): $b: $(git -C "$W" diff --name-only --diff-filter=U | tr '\n' ' ')"; git -C "$W" reset -q --hard "$prev"; fi
      # Files that don't even parse (a bracket lost in a merge) would fail everyone's build.
      # (All files in one rustfmt call, and only what this branch brought: one call a file took 11 minutes a branch, 2026-12-30.)
      bad=$(cd "$W" && git diff --name-only --diff-filter=d "$prev" HEAD -- 'renderer/src/*.rs' 'coop/src/*.rs' | xargs -r -n 60 rustfmt --edition 2024 --config skip_children=true --emit stdout 2>&1 >/dev/null | grep -A3 '^error' | head -4 | tr '\n' ' ' || true)
      case "$in" in "$was") ;; *) [ -n "$bad" ] || src="$src $h";; esac
      if [ -n "$bad" ]; then echo "LEFT OUT (doesn't parse): $b: $bad"; git -C "$W" checkout -q --detach "$prev"; in="$was"; fi
    done
    c=$(git -C "$W" rev-parse --short HEAD)
    gd=$(sed -nE 's/^STEP_VERSIONS\["game_data"\] = (max\(STEP_VERSIONS\["game_data"\], )?([0-9]+).*/\2/p' "$W/tools/extract_all.py" | sort -n | tail -1)   # the highest: most lines are max(..., n)
    # What a finished build leaves in bin/, wherever it was made ($t = its start on the Mac's clock: one that started later stays current).
    done_="{ [ \"\$(cat ../bin/.start 2>/dev/null || echo 0)\" -gt \$t ] || { echo \$t > ../bin/.start; ln -sfn $c ../bin/current && echo '$c = pubsync +$in' > ../bin/info.txt; }; } && echo '$c = pubsync +$in ($src) game_data=$gd' > ../bin/$c.src && ls -t ../bin | grep -vE 'current|info|src' | tail -n +61 | while read o; do rm -f \"../bin/\$o\" \"../bin/\$o.src\"; done; echo \"built in \$((\$(date +%s)-t)) s: \$(cat ../bin/$c.src)\""
    if on_pc "$@"; then
      echo "$c = pubsync +$in ($src)" > "$PCB/$c.src"; echo $$ > "$PCB/$c.pid"; O="C:/Users/Admin/Desktop/rrbtd6-mac-xbuild/bin/$c"
      t=$($M 'date +%s'); rm -f "$Q/$now-$$"; rm -rf "$L"   # its files are its own: the next one may build on the Mac meanwhile
      echo "building $c on this PC (ahead or waiting for the Mac: $macn, this PC: $pcn)"
      cp tools/rec/mac_xbuild.sh tools/rec/sync_unpack.py "$(dirname "$0")/"
      if MACX_REPO="$TRAIN_ROOT" sh C:/Users/Admin/pc_slot.sh bash "$(dirname "$0")/mac_xbuild.sh" "$c" "$O" && \
         $M "cat > ~/rrbtd6-train/bin/.$c.$$" < "$O" && $M "t=$t; cd ~/rrbtd6-train/renderer && chmod +x ../bin/.$c.$$ && mv -f ../bin/.$c.$$ ../bin/$c && ../bin/$c --list >/dev/null && $done_"; then
        rm -f "$O" "$PCB/$c.src" "$PCB/$c.pid"; exit 0
      fi
      rm -f "$O" "$PCB/$c.src" "$PCB/$c.pid"; $M "rm -f ~/rrbtd6-train/bin/.$c.$$"
      echo "that failed on this PC: building it on the Mac"; TRAIN_NOW=$now TRAIN_WHERE=mac exec bash "$0" build ${own:-$*}
    fi
    $M 'mkdir -p ~/rrbtd6-train/bin && cd ~/rrbtd6-train && for l in research local_extracted; do [ -e $l ] || ln -s ~/rrbtd6-regress/$l $l; done'
    # (The folder says whose code it holds, from before the files go in: checked again when the build is done.)
    $M "echo $c > ~/rrbtd6-train/.holds"
    REF=$(git -C "$W" rev-parse HEAD) MAC_DIR=rrbtd6-train SYNC_ONLY=1 sh tools/rec/mac_regress.sh
    # --target-dir target/train marks it for ~/mac_gate.sh, which lets this build go first.
    if $M "cd ~/rrbtd6-train/renderer && export PATH=\$HOME/.cargo/bin:\$PATH && . ../tools/rec/fast_test_build.sh && t=\$(date +%s) && \
      CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 RUST_MIN_STACK=268435456 \
      ~/mac_build.sh cargo test -j 10 -p btd6-game --bin btd6-game --release --no-run --target-dir ../target/train --message-format=json 2>../build.log | python3 ../tools/rec/pick_test_exe.py > ../exe.txt; \
      E=\$(cat ../exe.txt); if [ -z \"\$E\" ]; then echo BUILD FAILED; grep -A6 '^error' ../build.log | head -40; exit 1; fi; \
      [ \"\$(cat ../.holds 2>/dev/null)\" = $c ] || { echo \"WRONG CODE: another build put \$(cat ../.holds) in the folder meanwhile; $c is thrown away, build it again\"; exit 1; }; \
      cp \"\$E\" ../bin/.$c.\$\$ && mv -f ../bin/.$c.\$\$ ../bin/$c && $done_"; then :
    elif [ -n "${own:-}" ] && [ " $* " != "$own" ]; then
      echo "that failed with the others in it: building$own alone"
      rm -rf "$L"   # (it waits its turn again: with the lock kept, it and an older ticket waited for each other, 2026-12-25)
      TRAIN_ALONE=1 TRAIN_NOW=$now exec bash "$0" build $own
    else exit 1; fi;;
  ab)
    [ "${TRAIN_HOST:-}" = mini ] && exec sh tools/rec/minipc_train.sh ab "$@"
    switches "$@"
    BOTH=""; [ -n "${TRAIN_BOTH:-}" ] && BOTH="export $TRAIN_BOTH;"   # TRAIN_BOTH="NAME=1 ...": set in both halves
    $M "$RUN || exit 1; for kv in$SW; do n=\${kv%%=*}; case \$n in RRBTD6_NO_*) grep -aq \$n bin/\$E || { echo no switch \$n in build \$E; exit 1; };; esac; done; cat bin/\$E.src 2>/dev/null || cat bin/info.txt; ~/mac_slot.sh bash -c 'B=\$(mktemp); $BOTH env$SW bash tools/rec/compare.sh --brief $REST > \$B; echo before:; grep ^== \$B; echo after:; RRBTD6_BASELINE=\$B bash tools/rec/compare.sh --brief $REST | grep -v ^DIFF; rm -f \$B'";;
  run)
    [ "${TRAIN_HOST:-}" = mini ] && exec sh tools/rec/minipc_train.sh run "$@"
    switches "$@"
    $M "$RUN || exit 1; for kv in$SW; do n=\${kv%%=*}; case \$n in RRBTD6_NO_*) grep -aq \$n bin/\$E || { echo no switch \$n in build \$E; exit 1; };; esac; done; cat bin/\$E.src 2>/dev/null || cat bin/info.txt; env$SW ~/mac_slot.sh bash tools/rec/compare.sh $REST";;
  info) $M 'cat ~/rrbtd6-train/bin/info.txt';;
  *) sed -n '2,15p' "$0"; exit 2;;
esac
