FROM ubuntu:24.04

ARG RUST_VERSION=1.97.1
ARG NEXTEST_VERSION=0.9.150
ARG DOTNET_VERSION=10.0.402

ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      ca-certificates curl build-essential pkg-config dbus dbus-x11 \
      libicu74 libfontconfig1 libx11-6 libice6 libsm6 \
 && rm -rf /var/lib/apt/lists/*

RUN useradd --create-home ci
USER ci
ENV PATH=/home/ci/.cargo/bin:/home/ci/.dotnet:$PATH \
    DOTNET_ROOT=/home/ci/.dotnet DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
RUN curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal \
      --default-toolchain $RUST_VERSION --component clippy,rustfmt \
 && curl -fsSL https://get.nexte.st/$NEXTEST_VERSION/linux-arm | tar xzf - -C /home/ci/.cargo/bin \
 && curl -fsSL https://dot.net/v1/dotnet-install.sh -o /tmp/dotnet-install.sh \
 && bash /tmp/dotnet-install.sh --version $DOTNET_VERSION --install-dir /home/ci/.dotnet \
 && rm /tmp/dotnet-install.sh
WORKDIR /home/ci
