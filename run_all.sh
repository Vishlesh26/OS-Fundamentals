#!/usr/bin/env bash
# Runs the OS experiments and saves what each one prints to outputs/<name>.txt
#
# Usage (inside WSL, from the OS folder):
#   bash run_all.sh                       # build, then run all experiments
#   bash run_all.sh p2-02-deadlock        # run only the ones you name
#
# Each output file starts with a short header (date, CPU, kernel) because timings
# depend on the machine. Commit the outputs/ folder so GitHub readers can see real results.

set -u
cd "$(dirname "$0")"

EXPERIMENTS=(
  p1-01-isolation p1-02-shared-thread p1-03-creation-time p1-04-one-vs-many-cores p1-05-cpu-contention
  p2-01-race-condition p2-02-deadlock p2-03-producer-consumer
  p3-01-stack-heap p3-02-demand-paging p3-03-copy-on-write
  p4-01-pipe p4-02-shared-memory
  p5-01-threads-1000 p5-02-tokio-1000 p5-03-file-io
  p6-05-broken-pipe
)
[ $# -gt 0 ] && EXPERIMENTS=("$@")

# BIN_DIR can point to already-built binaries; otherwise build them now.
if [ -z "${BIN_DIR:-}" ]; then
  BUILD_ARGS=()
  for bin in "${EXPERIMENTS[@]}"; do BUILD_ARGS+=(--bin "$bin"); done
  cargo build --release "${BUILD_ARGS[@]}" || exit 1
  BIN_DIR="${CARGO_TARGET_DIR:-target}/release"
fi

mkdir -p outputs
CPU="$(grep -m1 'model name' /proc/cpuinfo | cut -d: -f2 | xargs)"

for bin in "${EXPERIMENTS[@]}"; do
  echo ">>> $bin"
  {
    echo "\$ cargo run --release --bin $bin"
    echo "# recorded $(date +%Y-%m-%d) | $CPU | $(nproc) logical CPUs | WSL2 kernel $(uname -r)"
    echo
    timeout 120 "$BIN_DIR/$bin" 2>&1
  } > "outputs/$bin.txt"
  tail -n 4 "outputs/$bin.txt" | sed 's/^/    /'
done

echo
echo "Saved to outputs/. Phase 6 scenarios (zombie, orphan, oom, interrupted write): bash phase6_edge_cases/record_phase6.sh"
echo "Not recorded: the strace and htop parts (run those by hand)."
