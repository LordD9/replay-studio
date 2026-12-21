# Releasing

This repository is private. Players download from, and binaries update from, the public repository [LordD9/replay-studio-releases](https://github.com/LordD9/replay-studio-releases), called the feed below. No personal token is used anywhere: this repository pushes to the feed with a deploy key, and the feed publishes with its own `GITHUB_TOKEN`.

## Flow

1. A tag `v<version>` here runs `.github/workflows/release.yml`. It builds:
   - `replay-studio`, the CLI for the server and the headless agent, with the UI for Windows (`x86_64-pc-windows-msvc`, zip), Linux (`x86_64-unknown-linux-gnu`, tar.gz, built on Ubuntu 22.04 so the Debian 12 Docker image can run it) and macOS (`aarch64-apple-darwin`, tar.gz);
   - the Windows app, with `tauri build`: its NSIS installer `replay-studio-setup-<version>-x64.exe` for a first install, and `replay-studio-desktop-<version>-x86_64-pc-windows-msvc.zip` holding `replay-studio-desktop.exe`, which installed apps update from. There is no desktop build for Linux or macOS.

   It signs each archive with zipsign and the installer with a detached signature, checks them all against `crates/replay-studio/release-key.pub` and writes `SHA256SUMS`.
2. With the deploy key, it pushes to the feed:
   - on `main`: `CHANGELOG.md` and the feed's workflows from `feed/.github/`. The feed README is never touched;
   - an orphan commit tagged `incoming-v<version>`, holding `dist/` (the signed archives and `SHA256SUMS`), `image/` (the Linux binary and this `Dockerfile`), `notes.md` (the CHANGELOG section of the version and the checksums) and `publish.yml`.
3. A push made with a deploy key triggers workflows, and a tag runs the workflows of its own commit. So the tag runs `feed/.github/workflows/publish.yml` in the feed, with only `GITHUB_TOKEN`:
   - it builds the image from `image/` with `BIN=prebuilt`, starts it and calls `/healthz`;
   - it pushes `ghcr.io/lordd9/replay-studio:<version>` and `:latest`, labelled with the feed as source. A package created by a workflow with `GITHUB_TOKEN` takes the visibility of its repository, so the image is public and Watchtower pulls it without `docker login`;
   - it creates the GitHub Release `v<version>` on the feed's `main`, with the files of `dist/` and `notes.md` as notes;
   - it deletes the `incoming-v<version>` tag. The commit is then unreferenced and leaves the clones; GitHub may still serve it by its hash until it collects it.
4. Back here, once the feed push is done, `release.yml` creates the GitHub Release `v<version>` on this repository with the same notes and a link to the feed's downloads. It attaches no file: binaries are only published on the feed.

A version with a hyphen (`0.4.0-rc.1`) becomes a GitHub pre-release and gets no `:latest`. The updater installs only the release GitHub marks as latest, which is never a pre-release, so no installed binary picks it up.

The Windows app updates the same way as the CLI: it downloads its own zip, checks the zipsign signature and replaces its `.exe` in place. The installer puts it in `%LOCALAPPDATA%\Replay Studio` for the current user, a folder the user can write, so the update needs no admin rights and never runs the installer again. If the user picked a folder they cannot write, such as `Program Files`, the check fails before the download and the log says which folder. The *Apps* list of Windows keeps showing the version first installed.

`BIN=prebuilt` is the only difference between the published image and `docker build .`: the same `Dockerfile` takes the binary from the build context instead of compiling it.

### When a step fails

- `release.yml` fails before the feed step: fix, delete the tag here, tag again.
- `publish.yml` fails: the `incoming` tag stays, so re-run the job from the feed's Actions tab once the cause is fixed.
- To remove a published version, run the feed's `Withdraw` workflow by hand with the version. It deletes the release, its tag, its image version (the whole package if it was the only version) and its CHANGELOG section on the feed.

## Cutting a release

1. Set `version` in the root `Cargo.toml` and run `cargo build` so `Cargo.lock` follows.
2. In `CHANGELOG.md`, rename `## [Unreleased] - <version> (beta)` to `## [<version>] - <date>`. The release notes are that section. The workflow stops if it is missing.
3. Merge to `main`, wait for its CI, then tag that commit and push the tag. Pull requests build the desktop installer in debug. Only `main` builds it in release, as the release does:

   ```sh
   git tag v0.3.0 && git push origin v0.3.0
   ```

The tag must match the Cargo version, or the workflow stops.

## Keys

| Secret here | What it is | Used by |
|-------------|------------|---------|
| `RELEASE_SIGNING_KEY` | zipsign ed25519 private key, raw 64 bytes, base64 | `release.yml`, to sign the archives and the installer |
| `RELEASES_DEPLOY_KEY` | SSH private key of a write deploy key on the feed | `release.yml`, to push to the feed |

Without either, `release.yml` stops at its first step. The feed needs no secret.

### Signing key

Archives are signed with [zipsign](https://github.com/Kijewski/zipsign) (ed25519), the format `self_update` verifies. The public key is `crates/replay-studio/release-key.pub` (32 raw bytes, base64 `A2AS8XXYv3cOyKb6syZBXDZ+cydDtRjwdaVqvRjBT4U=`) and is compiled into the binary. A binary only installs an archive signed by the private half of the key it was built with. The owner keeps a backup of the private key outside GitHub.

zipsign signs only archives, so the installer gets a detached ed25519 signature from the same key, `replay-studio-setup-<version>-x64.exe.sig`. To check one by hand with OpenSSL 3:

```sh
{ printf '\x30\x2a\x30\x05\x06\x03\x2b\x65\x70\x03\x21\x00'; cat crates/replay-studio/release-key.pub; } > release-key.der
openssl pkeyutl -verify -pubin -keyform DER -inkey release-key.der -rawin \
  -in replay-studio-setup-0.4.0-x64.exe -sigfile replay-studio-setup-0.4.0-x64.exe.sig
```

On Windows, `Get-FileHash replay-studio-setup-<version>-x64.exe` must match its line in `SHA256SUMS`.

To rotate it while the old key is still safe, ship one bridge release:

1. Create the new pair: `cargo install zipsign --version 0.3.0 --locked`, then `zipsign gen-key new.key new.pub` in a directory only you can read.
2. Commit `new.pub` as `crates/replay-studio/release-key.pub`, and cut a release still signed with the old key. Installed binaries accept it, since the old key signed it, and from then on they trust the new key.
3. `base64 -w0 new.key | gh secret set RELEASE_SIGNING_KEY --repo LordD9/replay-studio`, keep `new.key` in the backup, then delete the local copies. Every later release is signed with the new key.

If the old key leaked, skip the bridge: set the new secret and public key at once, and tell players to download the next release by hand, since their binaries refuse it.

### Deploy key

To rotate it:

```sh
ssh-keygen -t ed25519 -N "" -C "replay-studio CI" -f deploy
gh repo deploy-key add deploy.pub --repo LordD9/replay-studio-releases --allow-write --title "replay-studio CI"
gh secret set RELEASES_DEPLOY_KEY --repo LordD9/replay-studio < deploy
shred -u deploy deploy.pub
gh repo deploy-key list --repo LordD9/replay-studio-releases
gh repo deploy-key delete <old id> --repo LordD9/replay-studio-releases
```

`.github/github-known-hosts` pins GitHub's SSH host key. If GitHub changes it, update the file from `https://api.github.com/meta`.

## Moving the feed into this repository

The feed address is built into every released binary (`updater::Repo::default`). Old binaries cannot be redirected, so a move needs one bridge release, once this repository is public:

1. Bridge release N: set `Repo::default` to `LordD9/replay-studio` and publish N through the feed as usual. Every binary that installs N now looks here.
2. In the package settings of `ghcr.io/lordd9/replay-studio`, give this repository write access, and point the image label to this repository. The image name does not change, so Watchtower needs nothing.
3. From N+1, `release.yml` creates the release and pushes the image here, and stops pushing to the feed. Remove the deploy key and its secret.
4. Leave release N as the latest one on the feed, and archive the feed. A player who skipped N still installs N from the feed first, then N+1 from here.
