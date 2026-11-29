# One image for every ReleaseMind backend service. The workspace is compiled once; each Render
# service picks its binary with its start command (see render.yaml):
#   control-plane | release-orchestrator | telemetry-engine | maintenance-worker | migrate
# Configuration comes only from the environment; the image contains no secrets.

FROM rust:1-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked \
      -p control-plane -p release-orchestrator -p telemetry-engine -p maintenance-worker \
      -p releasemind-persistence --bins \
 && mkdir /out \
 && cp target/release/control-plane target/release/release-orchestrator \
       target/release/telemetry-engine target/release/maintenance-worker \
       target/release/migrate /out/

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --no-create-home releasemind
COPY --from=build /out/ /usr/local/bin/
USER releasemind
ENV RUST_LOG=info
EXPOSE 8080
CMD ["control-plane"]
