FROM python:3.14.3-bookworm@sha256:084a6aca614be8c886f856f671010adeb3658b1bf64b76bbcb81eeca28bf46e0 AS python

FROM rust:1.99.1-bookworm@sha256:e12566d5abc17a0da741628782cdb504b68b8961f5bfcf677936bf3e8b32de29 AS builder

RUN cargo install just --version '=1.59.0' --locked -j1

FROM rust:1.99.1-bookworm@sha256:e12566d5abc17a0da741628782cdb504b68b8961f5bfcf677936bf3e8b32de29

ARG TARGETARCH
ENV RUSTUP_HOME=/usr/local/rustup \
    PATH=/usr/local/cargo/bin:/usr/local/bin:/usr/bin:/bin

RUN apt-get update && apt-get install -y --no-install-recommends \
    ffmpeg libgtk-3-dev libxkbcommon-dev xvfb xauth python3 pkg-config \
    fontconfig fonts-noto-cjk fonts-noto-color-emoji fonts-noto-core \
    && apt-get clean

RUN rustup component add rustfmt clippy --toolchain 1.99.1

COPY --from=builder /usr/local/cargo/bin/just /usr/local/bin/just

COPY --from=python /usr/local/bin/python3.14 /usr/local/bin/python3.14
COPY --from=python /usr/local/lib/libpython3.14.so.1.0 /usr/local/lib/libpython3.14.so.1.0
COPY --from=python /usr/local/lib/python3.14/ /usr/local/lib/python3.14/
RUN /sbin/ldconfig && ln -s python3.14 /usr/local/bin/python3 \
    && python3 -c 'import unittest; assert hasattr(unittest.TestResult, "addDuration")'

RUN set -eu; \
    case "$TARGETARCH" in \
        arm64) asset='Linux_arm64'; expected='34057cf1c8c6562633f76c6a2167ac3cfd005c8d80295498d37435809902a644' ;; \
        amd64) asset='Linux_x86_64'; expected='2d79cb77b79d46e9a3003c89da91be9de9aa918f33bbf1b1974f8ab045daaacb' ;; \
        *) printf 'unsupported Docker architecture: %s\n' "$TARGETARCH" >&2; exit 1 ;; \
    esac; \
    url="https://github.com/evilmartians/lefthook/releases/download/v2.2.0/lefthook_2.2.0_${asset}"; \
    curl --fail --location --silent --show-error "$url" -o /tmp/lefthook; \
    printf '%s  %s\n' "$expected" /tmp/lefthook | sha256sum --check -; \
    install -m 0755 /tmp/lefthook /usr/local/bin/lefthook


# 実行時に外部へ接続せず、配布側で公開されたアーキテクチャ別のハッシュを照合する。
RUN set -eu; \
    case "$(uname -m)" in \
        aarch64) sum=cacd62d3ca19167f6ab9a0aeb571bef7b1da368ef008817f3f40074ffa5aceb0 ;; \
        x86_64) sum=4b3f16ecc0fb2062961848ec79443fe1a925be80b9d1f9a6985a4fbd839e357c ;; \
        *) exit 0 ;; \
    esac; \
    asset="sccache-v0.22.0-$(uname -m)-unknown-linux-musl"; \
    curl -fsSL --retry 3 "https://github.com/mozilla/sccache/releases/download/v0.22.0/$asset.tar.gz" -o /tmp/cache.tgz; \
    echo "$sum  /tmp/cache.tgz" | sha256sum --check -; \
    tar -xzf /tmp/cache.tgz -C /usr/local/bin --strip-components=1 "$asset/sccache"; \
    rm /tmp/cache.tgz; \
    sccache --version

# 新規 volume の初期権限を用意し、実行コンテナは従来どおり非 root に保つ。
RUN install -d -m 1777 /var/cache/katana-rust
COPY --chmod=0755 entrypoint.sh /usr/local/bin/kle-isolated-entrypoint
WORKDIR /workspace
ENTRYPOINT ["/usr/local/bin/kle-isolated-entrypoint"]
