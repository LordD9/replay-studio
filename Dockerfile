FROM rust:1 AS builder
WORKDIR /src

# Manifests first, with empty sources, so the dependency layer is cached until a manifest changes.
COPY Cargo.toml Cargo.lock ./
COPY crates/conventions/Cargo.toml crates/conventions/Cargo.toml
COPY crates/dow4/Cargo.toml crates/dow4/Cargo.toml
COPY crates/replay-studio/Cargo.toml crates/replay-studio/Cargo.toml
COPY crates/server/Cargo.toml crates/server/Cargo.toml
COPY crates/store/Cargo.toml crates/store/Cargo.toml
COPY crates/studio/Cargo.toml crates/studio/Cargo.toml
RUN for c in conventions dow4 server store studio; do mkdir -p crates/$c/src && touch crates/$c/src/lib.rs; done \
    && mkdir -p crates/replay-studio/src && echo 'fn main() {}' > crates/replay-studio/src/main.rs \
    && cargo build --release --locked -p replay-studio

COPY crates crates
COPY knowledge knowledge
RUN find crates -name '*.rs' -exec touch {} + \
    && cargo build --release --locked -p replay-studio \
    && mkdir /data

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=builder /src/target/release/replay-studio /usr/local/bin/replay-studio
COPY --from=builder --chown=nonroot:nonroot /data /data
VOLUME /data
EXPOSE 17420
ENTRYPOINT ["replay-studio", "serve", "--data-dir", "/data", "--listen", "0.0.0.0:17420"]
