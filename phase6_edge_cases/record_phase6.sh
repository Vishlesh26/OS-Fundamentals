#!/usr/bin/env bash
# Records the phase 6 scenarios that normally need a second terminal
# (ps snapshots, kill -9, docker) and saves each transcript to outputs/.
#
# Usage (inside WSL, from the OS folder):
#   bash phase6_edge_cases/record_phase6.sh            # all scenarios (~2.5 minutes)
#   bash phase6_edge_cases/record_phase6.sh orphan     # just one: zombie | orphan | interrupted | oom
#
# Every line starting with "$" is a command the script ran, followed by its real output.

set -u
cd "$(dirname "$0")/.."

cargo build -q --release --bin p6-01-zombie --bin p6-02-orphan --bin p6-04-interrupted-write || exit 1
BIN="$(cd "${CARGO_TARGET_DIR:-target}/release" && pwd)"
mkdir -p outputs

header() { echo "# recorded $(date +%Y-%m-%d) | $(nproc) logical CPUs | kernel $(uname -r)"; echo; }
show()   { echo "\$ $*"; "$@"; echo; }                      # print a command, then run it
pid_of() { grep -m1 "$1" "$2" | grep -o '[0-9]\+$'; }       # read a PID the program printed
PS="ps -o pid,ppid,stat,cmd -p"

zombie() {
  header
  echo "## Scenario A: the parent does not call wait() for 60 seconds"
  echo "\$ cargo run --release --bin p6-01-zombie &"
  "$BIN/p6-01-zombie" > /tmp/zombie.out &
  local parent=$!
  sleep 3
  cat /tmp/zombie.out
  local child; child=$(pid_of "Child PID" /tmp/zombie.out)
  echo; echo "# t=3s: the child has exited, but the parent has not called wait() -> Z"
  show $PS "$parent,$child"
  echo "# kill -9 on a zombie does nothing: it is already dead"
  show kill -9 "$child"
  show $PS "$parent,$child"
  sleep 59
  echo "# t=62s: the parent called wait() and printed:"
  tail -n +4 /tmp/zombie.out
  echo
  show $PS "$parent,$child"
  echo "# -> the zombie is gone (only the parent is left)"
  kill "$parent"; wait "$parent" 2>/dev/null

  echo; echo "## Scenario B: kill the PARENT while its child is a zombie"
  "$BIN/p6-01-zombie" > /tmp/zombie.out &
  parent=$!
  sleep 3
  child=$(pid_of "Child PID" /tmp/zombie.out)
  show $PS "$parent,$child"
  show kill -9 "$parent"
  wait "$parent" 2>/dev/null
  sleep 1
  show $PS "$parent,$child"
  echo "# -> both gone: the orphaned zombie was adopted by an init process (PID 1, or a"
  echo "#    'subreaper' such as WSL's /init - see the orphan experiment), which reaped it at once"
}

orphan() {
  header
  echo "\$ cargo run --release --bin p6-02-orphan &"
  "$BIN/p6-02-orphan" > /tmp/orphan.out &
  local parent=$!
  sleep 2
  cat /tmp/orphan.out
  local child; child=$(pid_of "Child 1 PID" /tmp/orphan.out)
  echo; echo "# t=2s: parent alive, the child's PPID is the parent"
  show $PS "$parent,$child"
  wait "$parent"
  tail -n +3 /tmp/orphan.out
  sleep 1
  echo; echo "# t=21s: the parent has exited, the child is still running with a NEW parent"
  show $PS "$parent,$child"
  local adopter; adopter=$(ps -o ppid= -p "$child" | xargs)
  echo "# who adopted it?"
  show ps -o pid,cmd -p "$adopter"
  kill "$child"   # clean up the orphan
}

interrupted() {
  header
  local dir; dir=$(mktemp -d)
  cd "$dir" || return
  echo "\$ cargo run --release --bin p6-04-interrupted-write &"
  "$BIN/p6-04-interrupted-write" > out.txt &
  local pid=$!
  sleep 4.5
  cat out.txt
  echo
  show kill -9 "$pid"
  wait "$pid" 2>/dev/null
  echo "# the process is dead (SIGKILL, no clean-up). What reached the file?"
  show cat data.txt
  echo "# -> every record that write() returned for is in the file: it was in the kernel's page cache"
  cd - > /dev/null; rm -rf "$dir"
}

oom() {
  header
  # Use Docker inside WSL if available, otherwise Docker Desktop's Windows docker.exe.
  local docker=docker
  docker info > /dev/null 2>&1 || docker=docker.exe
  if ! $docker info > /dev/null 2>&1; then echo "Docker is not running - scenario skipped"; return; fi
  $docker build -q -f phase6_edge_cases/oom.Dockerfile -t oom-experiment . > /dev/null || return
  $docker rm -f oom-test > /dev/null 2>&1
  echo "\$ docker run --name oom-test --memory=200m --memory-swap=200m oom-experiment"
  $docker run --name oom-test --memory=200m --memory-swap=200m oom-experiment
  echo "exit code: $?"
  echo
  echo "\$ docker inspect oom-test --format 'OOMKilled={{.State.OOMKilled}} ExitCode={{.State.ExitCode}}'"
  $docker inspect oom-test --format 'OOMKilled={{.State.OOMKilled}} ExitCode={{.State.ExitCode}}'
  echo
  echo "# kernel log (read from inside the Docker VM):"
  $docker run --rm --privileged alpine dmesg | grep "Killed process" | tail -n 1 | sed 's/^\[[ 0-9.]*\] //'
  $docker rm oom-test > /dev/null
}

record() {   # record <scenario function> <output name>
  echo ">>> $2"
  "$1" > "outputs/$2.txt" 2>&1
  tail -n 3 "outputs/$2.txt" | sed 's/^/    /'
}

SCENARIOS=("${@:-zombie orphan interrupted oom}")
for s in ${SCENARIOS[*]}; do
  case "$s" in
    zombie)      record zombie      p6-01-zombie ;;
    orphan)      record orphan      p6-02-orphan ;;
    interrupted) record interrupted p6-04-interrupted-write ;;
    oom)         record oom         p6-03-oom ;;
    *) echo "unknown scenario: $s" ;;
  esac
done
