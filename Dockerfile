# syntax=docker/dockerfile:1.7

ARG RUST_VERSION=1.97.1
ARG DEBIAN_RELEASE=trixie

FROM rust:${RUST_VERSION}-${DEBIAN_RELEASE} AS build
WORKDIR /source
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/source/target \
    cargo build --release --locked -p sluice-server \
 && install -m 0755 target/release/sluice-server /usr/local/bin/sluice-server

FROM debian:${DEBIAN_RELEASE}-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --user-group --create-home --home-dir /home/sluice sluice \
 && install -d -o sluice -g sluice -m 0750 /config
COPY --from=build /usr/local/bin/sluice-server /usr/local/bin/sluice-server
COPY web/dist/web /usr/share/sluice/web
ENV SLUICE_IN_CONTAINER=1
USER sluice
WORKDIR /home/sluice
VOLUME ["/config"]
EXPOSE 8080 9000
ENTRYPOINT ["/usr/local/bin/sluice-server", "--web", "/usr/share/sluice/web", "--config", "/config/server.json", "--listen", "0.0.0.0:8080", "--s3-listen", "0.0.0.0:9000"]
