# Releasing

A tag `v<version>` runs `.github/workflows/release.yml`. It builds `replay-studio` with the UI for Windows (`x86_64-pc-windows-msvc`, zip), Linux (`x86_64-unknown-linux-gnu`, tar.gz) and macOS (`aarch64-apple-darwin`, tar.gz), signs each archive, publishes a GitHub Release with the archives, a `SHA256SUMS` file and the CHANGELOG section, then pushes the Docker image `ghcr.io/lordd9/replay-studio:<version>` and `:latest`.

The binaries update themselves from these releases. The Docker server is updated by Watchtower, see the README.

## Signing key

Archives are signed with [zipsign](https://github.com/Kijewski/zipsign) (ed25519), the format `self_update` verifies. The public key is `crates/replay-studio/release-key.pub` (32 raw bytes) and is compiled into the binary. A binary only installs an archive signed by the private half of the key it was built with.

The private key never goes into the repository. It lives in the repository secret `RELEASE_SIGNING_KEY`, base64 encoded. Without it the release workflow stops at its first step.

Create a key pair and the secret once:

```sh
cargo install zipsign --version 0.3.0 --locked
zipsign gen-key release-signing.key crates/replay-studio/release-key.pub
base64 -w0 release-signing.key | gh secret set RELEASE_SIGNING_KEY --repo LordD9/replay-studio
```

Keep `release-signing.key` in a password manager, then delete the file. Commit the new `release-key.pub` before the next tag.

A binary already installed only trusts the key it was built with. After a key change, older binaries refuse the new archives, so their players download the next release once from the release page.

## Cutting a release

1. Set `version` in the root `Cargo.toml` and run `cargo build` so `Cargo.lock` follows.
2. In `CHANGELOG.md`, rename `## [Unreleased] - <version> (beta)` to `## [<version>] - <date>`. The release notes are that section. The workflow stops if it is missing.
3. Merge to `main`, then tag that commit and push the tag:

   ```sh
   git tag v0.3.0 && git push origin v0.3.0
   ```

The tag must match the Cargo version, or the workflow stops. Do not mark the release as a pre-release: the updater only looks at the latest full release.

## Private repository

GitHub only serves releases of a private repository with a token. The binary embeds none. A player who can read the repository sets `GH_TOKEN` (or `GITHUB_TOKEN`) to a token with read access to its contents. Without one, the binary logs once that no update is reachable and carries on.

The GHCR image of a private repository is private too. Watchtower then needs `docker login ghcr.io` with a token that has `read:packages`, on the home server.
