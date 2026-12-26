#!/bin/sh
# Sends this checkout's tracked files (as they are on disk) to the Mac's and the Linux box's
# ~/rrbtd6-coop/code and starts the soak client's build there (logs: ~/rrbtd6-coop/build.log).
# Linux builds in the rrbtd6-soak docker image (rust:1-trixie + the game's -dev packages + iproute2).
set -e
cd "$(dirname "$0")/../.."
TAR=${TMPDIR:-/tmp}/coop_soak_code.tar
git ls-files | grep -v '^research/\|^website/\|^local_extracted' | tr '\n' '\0' | tar --null -cf "$TAR" -T -
MAC="ssh -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"
LNX="ssh -o BatchMode=yes umbrel@10.1.10.222"
$MAC 'mkdir -p ~/rrbtd6-coop/code && cd ~/rrbtd6-coop/code && tar -xmf -' < "$TAR"
$LNX 'mkdir -p ~/rrbtd6-coop/code && cd ~/rrbtd6-coop/code && tar -xmf -' < "$TAR"
[ "${1:-}" = "--no-build" ] && exit 0
$MAC 'cd ~/rrbtd6-coop/code && (PATH=$HOME/.cargo/bin:$PATH CARGO_INCREMENTAL=1 nohup ~/mac_build.sh cargo test --profile game -j 10 -p btd6-game --bin btd6-game --no-run > $HOME/rrbtd6-coop/build.log 2>&1 < /dev/null &)'
$LNX 'docker rm -f soak-build >/dev/null 2>&1; cd ~/rrbtd6-coop && (docker run --rm --name soak-build -v $HOME/rrbtd6-coop/code:/code -v rrbtd6-cargo:/usr/local/cargo/registry -w /code rrbtd6-soak sh -c "CARGO_INCREMENTAL=1 cargo test --profile game -j 3 -p btd6-game --bin btd6-game --no-run" > build.log 2>&1 < /dev/null &)'
echo "sent; building"
