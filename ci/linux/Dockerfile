FROM ubuntu:24.04

ARG RUST_VERSION=1.97.1
ARG NEXTEST_VERSION=0.9.150

ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      ca-certificates curl build-essential pkg-config libgtk-4-dev \
      xvfb xauth dbus dbus-x11 imagemagick adwaita-icon-theme \
 && rm -rf /var/lib/apt/lists/*

RUN useradd --create-home ci
USER ci
ENV PATH=/home/ci/.cargo/bin:$PATH
RUN curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal \
      --default-toolchain $RUST_VERSION --component clippy,rustfmt \
 && curl -fsSL https://get.nexte.st/$NEXTEST_VERSION/linux-arm | tar xzf - -C /home/ci/.cargo/bin
WORKDIR /home/ci
