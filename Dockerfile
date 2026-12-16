# BIN=prebuilt takes a Linux x86_64 binary named replay-studio from the build context instead of compiling it.
# The releases repository builds the published image that way, from the release binary. See docs/release.md.
ARG BIN=builder

FROM node:22 AS ui
WORKDIR /ui
COPY ui/package.json ui/package-lock.json ./
RUN npm ci
COPY ui ./
RUN npm run build

FROM rust:1-bookworm AS builder
WORKDIR /src
COPY . .
COPY --from=ui /ui/dist ui/dist
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,id=target-rust-bookworm,target=/src/target \
    cargo build --release --locked -p replay-studio \
    && cp target/release/replay-studio /usr/local/bin/replay-studio \
    && mkdir /data

FROM scratch AS prebuilt
COPY replay-studio /usr/local/bin/replay-studio
WORKDIR /data

FROM ${BIN} AS bin

FROM mwader/static-ffmpeg:9.1-1 AS ffmpeg

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=ffmpeg /ffmpeg /ffprobe /usr/local/bin/
ENV REPLAY_STUDIO_FFMPEG=/usr/local/bin/ffmpeg
COPY --from=bin /usr/local/bin/replay-studio /usr/local/bin/replay-studio
COPY --from=bin --chown=nonroot:nonroot /data /data
VOLUME /data
EXPOSE 17420
ENTRYPOINT ["replay-studio", "serve", "--data-dir", "/data", "--listen", "0.0.0.0:17420"]
