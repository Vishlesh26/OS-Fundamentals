# OOM experiment in a memory-limited container.
#
# Build (from the OS folder, because the build needs OS/Cargo.toml):
#   docker build -f phase6_edge_cases/oom.Dockerfile -t oom-experiment .
#
# Run with a 200 MiB memory limit and no swap, so the kernel's OOM killer must act:
#   docker run --name oom-test --memory=200m --memory-swap=200m oom-experiment
#   echo "exit code: $?"                                         # 137 = killed by SIGKILL
#   docker inspect oom-test --format 'OOMKilled={{.State.OOMKilled}}'
#   docker rm oom-test

# ---------- stage 1: build ----------
FROM rust:latest AS builder

WORKDIR /app
COPY . .
# Build only the OOM program, not every experiment in the package.
RUN cargo build --release --bin p6-03-oom

# ---------- stage 2: small runtime image ----------
FROM debian:stable-slim

COPY --from=builder \
    /app/target/release/p6-03-oom \
    /usr/local/bin/oom_experiment

CMD ["/usr/local/bin/oom_experiment"]
