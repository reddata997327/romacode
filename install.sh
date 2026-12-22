#!/bin/sh
# Direct installer for romacode (Linux x86_64).
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/reddata997327/romacode/main/install.sh | sh
#
# Environment:
#   ROMACODE_VERSION      release tag or version (default: latest, e.g. v0.1.0)
#   ROMACODE_INSTALL_DIR  destination directory (default: $HOME/.local/bin)

set -eu

REPO="reddata997327/romacode"
ASSET="romacode-linux-x86_64.tar.gz"
VERSION="${ROMACODE_VERSION:-latest}"
INSTALL_DIR="${ROMACODE_INSTALL_DIR:-${HOME}/.local/bin}"

err() {
    printf 'install.sh: %s\n' "$*" >&2
    exit 1
}

os="$(uname -s 2>/dev/null || echo unknown)"
arch="$(uname -m 2>/dev/null || echo unknown)"

[ "$os" = "Linux" ] || err "unsupported OS: $os (prebuilt binary is Linux x86_64; use npm install -g github:${REPO} or build from source)"
case "$arch" in
    x86_64|amd64) ;;
    *) err "unsupported architecture: $arch (prebuilt binary is x86_64)" ;;
esac

if [ "$VERSION" = "latest" ]; then
    url="https://github.com/${REPO}/releases/latest/download/${ASSET}"
else
    tag="$VERSION"
    case "$tag" in
        v*) ;;
        *) tag="v${tag}" ;;
    esac
    url="https://github.com/${REPO}/releases/download/${tag}/${ASSET}"
fi

tmpdir="$(mktemp -d 2>/dev/null || mktemp -d -t romacode-install)"
trap 'rm -rf "$tmpdir"' EXIT HUP INT TERM
archive="${tmpdir}/${ASSET}"

if command -v curl >/dev/null 2>&1; then
    curl -fsSL "$url" -o "$archive" || err "download failed: $url"
elif command -v wget >/dev/null 2>&1; then
    wget -qO "$archive" "$url" || err "download failed: $url"
else
    err "curl or wget is required to install"
fi

tar -xzf "$archive" -C "$tmpdir" || err "could not extract ${ASSET}"
[ -f "${tmpdir}/romacode" ] || err "archive is missing romacode"
[ -f "${tmpdir}/romacode-server" ] || err "archive is missing romacode-server"

mkdir -p "$INSTALL_DIR"
for binary in romacode romacode-server; do
    if command -v install >/dev/null 2>&1; then
        install -m 0755 "${tmpdir}/${binary}" "${INSTALL_DIR}/${binary}"
    else
        cp "${tmpdir}/${binary}" "${INSTALL_DIR}/${binary}"
        chmod 0755 "${INSTALL_DIR}/${binary}"
    fi
done

printf 'installed %s and %s to %s\n' \
    "${INSTALL_DIR}/romacode" "${INSTALL_DIR}/romacode-server" "$INSTALL_DIR"

case ":${PATH}:" in
    *":${INSTALL_DIR}:"*) ;;
    *) printf 'note: add %s to PATH\n' "$INSTALL_DIR" ;;
esac
