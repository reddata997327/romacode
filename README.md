# romacode

Romacode command line interface and background server (Rust).

## Direct install

Linux x86_64, one command:

```sh
curl -fsSL https://raw.githubusercontent.com/reddata997327/romacode/main/install.sh | sh
```

This downloads the latest GitHub release archive and installs `romacode` and `romacode-server` into `$HOME/.local/bin` (override with `ROMACODE_INSTALL_DIR`). Pin a version with `ROMACODE_VERSION`, for example:

```sh
curl -fsSL https://raw.githubusercontent.com/reddata997327/romacode/main/install.sh | ROMACODE_VERSION=v0.1.0 sh
```

Release assets: `romacode-linux-x86_64.tar.gz` and `SHA256SUMS` on the [releases page](https://github.com/reddata997327/romacode/releases).

## npm

The package is published to GitHub Packages as `@reddata997327/romacode`. GitHub Packages npm requires a GitHub token with `read:packages`:

```sh
npm config set @reddata997327:registry https://npm.pkg.github.com
npm config set //npm.pkg.github.com/:_authToken "$GITHUB_TOKEN"
npm install -g @reddata997327/romacode
```

Or install straight from GitHub without a registry token:

```sh
npm install -g github:reddata997327/romacode
```

npm 12+ requires allowing git dependencies explicitly:

```sh
npm install -g --allow-git=all github:reddata997327/romacode
```

The npm entry point downloads the matching release binary on first run and caches it under `~/.cache/romacode/bin/<version>/`.

## Build from source

```sh
cargo build --release -p romacode-server -p romacode-cli
```

Binaries are written to `target/release/romacode-native` and `target/release/romacode-server`.
