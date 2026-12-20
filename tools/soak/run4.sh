#!/bin/bash
# Opening soaks at once, seeds 1 to 4 (or SEEDS), from a worktree's release build: how every review's
# soak table was made. Outputs go to OUT/s<N>.txt (the summary lines, including "SOAK events")
# and OUT/s<N>.csv (per game-day); save rings beside them. Then each seed's oldest ring save
# is resumed to the newest's tick and the digests compared ("RESUME seed N: same").
# With `--alive` among the extra args, every seed'"'"'s "ALIVE key value" lines are kept in OUT/alive.txt
# ("<key> s<seed> <value>", sorted by key) and printed one key to a line, the seeds side by side.
# usage: [SEEDS="1 2 3 4"] tools/soak/run4.sh <worktree> <days> <out dir> [extra soak args, e.g. --peoples 16]
# (the script keeps its name; SEEDS is the list of seeds, default "1 2 3 4")
# The exit status is non-zero when any seed's soak fails, when a seed's resume comparison fails or
# differs, or when a seed ends with fewer than two ring saves (OST-1505). A failed seed does not stop
# the others: every seed finishes and prints before the script exits. Files an earlier run left in OUT
# under the names this script writes (s<N>.txt, s<N>.csv, ring_s<N>.*.hfsave, alive.txt) are removed
# first, so a seed this run does not cover is never summarised as if it were current.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
wt=$1; days=$2; out=$3; shift 3
seeds=${SEEDS:-"1 2 3 4"}
(cd "$wt" && cargo build --release -q -p hf-cli)
mkdir -p "$out" && cp "$wt/target/release/ostrog" "$out/ostrog"
cd "$out"
rm -f s[0-9]*.txt s[0-9]*.csv ring_s[0-9]*.hfsave alive.txt
failed=0
pids=()
for s in $seeds; do
  ./ostrog soak --opening --seed "$s" --days "$days" --csv "s$s.csv" --ring "ring_s$s" "$@" > "s$s.txt" 2>&1 &
  pids+=("$!")
done
soak_failed=" "
i=0
for s in $seeds; do
  status=0
  wait "${pids[$i]}" || status=$?
  if [ "$status" -ne 0 ]; then
    echo "SOAK seed $s: FAILED (exit $status, see $out/s$s.txt)" >&2
    soak_failed="$soak_failed$s "
    failed=1
  fi
  i=$((i + 1))
done
grep -h "SOAK" s[0-9]*.txt || true
# The alive report of every seed (only when the soak ran with --alive), key by key.
if grep -q "^ALIVE " s[0-9]*.txt 2>/dev/null; then
  for f in s[0-9]*.txt; do
    awk -v seed="${f%.txt}" '$1 == "ALIVE" { print $2, seed, $3 }' "$f"
  done | sort -k1,1 -s > alive.txt
  awk '{ v[$1] = v[$1] " " $2 "=" $3; if (!($1 in o)) { o[$1] = ++n; k[n] = $1 } }
       END { for (i = 1; i <= n; i++) print k[i] ":" v[k[i]] }' alive.txt
fi
# A resumed game must go on as the continuous one did (#557): each seed's oldest ring save,
# resumed to the newest save's tick, has the newest save's digest. Returns non-zero when the
# comparison cannot be made or the digests differ.
resume_check() {
  local s=$1 d line rows="" old new ticks got
  for d in ring_s$s.*.hfsave; do
    [ -e "$d" ] || continue
    line=$(./ostrog resume "$d" --ticks 0) || { echo "RESUME seed $s: FAILED to read $d"; return 1; }
    rows="$rows$d $line"$'\n'
  done
  rows=$(printf '%s' "$rows" | sort -k3 -n)
  [ "$(echo "$rows" | wc -l)" -ge 2 ] || { echo "RESUME seed $s: fewer than two saves, FAILED"; return 1; }
  old=$(echo "$rows" | head -1); new=$(echo "$rows" | tail -1)
  ticks=$(( $(echo "$new" | cut -d' ' -f3) - $(echo "$old" | cut -d' ' -f3) ))
  got=$(./ostrog resume "$(echo "$old" | cut -d' ' -f1)" --ticks "$ticks") ||
    { echo "RESUME seed $s: FAILED to resume $(echo "$old" | cut -d' ' -f1)"; return 1; }
  got=$(echo "$got" | cut -d' ' -f4)
  if [ "$got" = "$(echo "$new" | cut -d' ' -f5)" ]; then
    echo "RESUME seed $s: same ($ticks ticks from $(echo "$old" | cut -d' ' -f1))"
  else
    echo "RESUME seed $s: DIFFERS ($ticks ticks from $(echo "$old" | cut -d' ' -f1))"
    return 1
  fi
}
pids=()
checked=""
for s in $seeds; do
  case "$soak_failed" in
    *" $s "*) echo "RESUME seed $s: not checked, its soak failed" ;;
    *) resume_check "$s" & pids+=("$!"); checked="$checked $s" ;;
  esac
done
i=0
for s in $checked; do
  wait "${pids[$i]}" || failed=1
  i=$((i + 1))
done
if [ "$failed" -ne 0 ]; then echo "run4.sh: at least one seed failed" >&2; fi
exit "$failed"
