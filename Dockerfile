FROM node:22 AS ui
WORKDIR /ui
COPY ui/package.json ui/package-lock.json ./
RUN npm ci
COPY ui ./
RUN npm run build

FROM rust:1 AS builder
WORKDIR /src
COPY . .
COPY --from=ui /ui/dist ui/dist
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p replay-studio \
    && cp target/release/replay-studio /usr/local/bin/replay-studio \
    && mkdir /data

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=builder /usr/local/bin/replay-studio /usr/local/bin/replay-studio
COPY --from=builder --chown=nonroot:nonroot /data /data
VOLUME /data
EXPOSE 17420
ENTRYPOINT ["replay-studio", "serve", "--data-dir", "/data", "--listen", "0.0.0.0:17420"]
