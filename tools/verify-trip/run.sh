#!/usr/bin/env bash
# Optional offline check. Use an isolated Linux environment with a warm Cargo cache.
set -euo pipefail
umask 077
export LC_ALL=C
here=$(cd -- "$(dirname -- "$0")" && pwd -P)
repo=$(git -C "$here" rev-parse --show-toplevel)
pin=$(git -C "$repo" rev-parse HEAD)
echo "engine $pin"
: "${BLOOD_SRC:?Set BLOOD_SRC to the v0.0.25 source tree}"
compiler=$(realpath "$(command -v blood)")
work=$(mktemp -d -- "${TMPDIR:-/tmp}/verify-trip.XXXXXXXX")
work=$(realpath "$work")
trap 'rm -rf -- "$work"' EXIT
mkdir "$work/model-src"
cd "$work/model-src"
mkdir -p pkg/verify proof engine "$work"/{cache,tmp,home}
export TMPDIR="$work/tmp"
cp "$BLOOD_SRC"/pkg/verify/*.blood pkg/verify/
cp "$BLOOD_SRC/LICENSE" .
cp "$here"/{package,main}.blood proof/
cp "$here/workspace.blood" .
verify_hash() {
    [[ $(sha256sum < "$1") == "$2  -" ]] || { echo "Unexpected content in $1" >&2; exit 1; }
}
verify_hash "$compiler" 1b4f8035447afe307ce1c48239579948ddab8b0014e09f44661e7eafd63192de
verify_hash LICENSE b1fe69afe2f6fe0884efc8936dab69bbdf3a319b3828a965ee1304fbd6a60021
sha256sum pkg/verify/*.blood > inputs
verify_hash inputs 3a640a57e5bccc48760dd27889c74d1449f1575ae35acbae5129d230d49b8cdb

(
    cd proof
    export HOME="$work/home" XDG_CACHE_HOME="$work/cache"
    "$compiler" --version
    "$compiler" check
    "$compiler" build -o "$work/model"
    "$work/model" > ../output
)
head -n 7 output
[[ $(grep -c '^caught ' output) == 6 ]]
grep -Fxq 'bounded at 4' output
rustc --edition 2021 -D warnings "$here/oracle.rs" -o oracle
./oracle | sort > expected
tail -n +8 output | sort > actual
diff -u expected actual
grep '^GRAPH ' actual

# Run only the staged journey fixture in a throwaway copy of the committed engine.
git -C "$repo" archive "$pin" | tar -x -C engine
cd engine
cp "$here/journeys.rs" crates/hf-sim/tests/verify_trip.rs
export CARGO_TARGET_DIR="$work/target" CARGO_INCREMENTAL=0
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_TEST_OPT_LEVEL=0
cargo test --offline --locked --config 'profile.test.package."*".opt-level=0' \
    -p hf-sim --test verify_trip -- --nocapture | tee "$work/result"
grep -Fq 'test result: ok. 1 passed; 0 failed' "$work/result"
echo "Journey verification passed"
