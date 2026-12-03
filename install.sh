#!/usr/bin/env bash
# RomaCode clean installer
#
#   ./install.sh                  clean build (release) + install to ~/.local/bin/romacode
#   ./install.sh --prefix /usr/local
#   ./install.sh --no-clean       reuse existing target/ cache (faster rebuild)
#   ./install.sh --debug          debug build instead of release
#   ./install.sh --check          only run the pre-flight checks, build nothing
#   ./install.sh --uninstall      remove the installed binary
#   ./install.sh --skip-checks    skip the source-integrity pre-flight (not recommended)
#
# "Clean" means: stale cargo output (target/) and any previously installed romacode
# binary are removed first, so the result never mixes old and new artifacts.

set -Eeuo pipefail

# ---------------------------------------------------------------- config ----
APP_NAME="romacode"             # name of the installed command
BIN_NAME="romacode-native"      # binary produced by crates/cli (see crates/cli/Cargo.toml)
PKG_NAME="romacode-cli"         # cargo package that owns that binary
SERVER_BIN="romacode-server"    # the native server (crates/server), installed beside the client
SERVER_PKG="romacode-server"    # cargo package that owns the server binary
MIN_RUSTC="1.99"                # psychoscript 0.1.3 needs rustc 1.99.1 (script feature is on by default)

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$SCRIPT_DIR"
[[ -d "$ROOT/packages/cli-rs" ]] || ROOT="$SCRIPT_DIR/romacode-main"   # when run next to the zip's folder
WORKSPACE="$ROOT/packages/cli-rs"

PREFIX="${PREFIX:-$HOME/.local}"
PROFILE="release"
DO_CLEAN=1
CHECK_ONLY=0
UNINSTALL=0
SKIP_CHECKS=0

# --------------------------------------------------------------- logging ----
if [[ -t 1 ]]; then
  C_RED=$'\033[31m'; C_GRN=$'\033[32m'; C_YEL=$'\033[33m'; C_BLU=$'\033[34m'; C_DIM=$'\033[2m'; C_OFF=$'\033[0m'
else
  C_RED=""; C_GRN=""; C_YEL=""; C_BLU=""; C_DIM=""; C_OFF=""
fi
info() { printf '%s==>%s %s\n' "$C_BLU" "$C_OFF" "$*"; }
ok()   { printf '%s ok%s  %s\n' "$C_GRN" "$C_OFF" "$*"; }
warn() { printf '%swarn%s %s\n' "$C_YEL" "$C_OFF" "$*" >&2; }
die()  { printf '%serror%s %s\n' "$C_RED" "$C_OFF" "$*" >&2; exit 1; }
trap 'die "failed at line $LINENO (exit $?)"' ERR

usage() { awk 'NR>1 && /^#/ {sub(/^# ?/,""); print; next} NR>1 {exit}' "${BASH_SOURCE[0]}"; }

# ------------------------------------------------------------------ args ----
while [[ $# -gt 0 ]]; do
  case "$1" in
    --prefix)       [[ $# -ge 2 ]] || die "--prefix needs a directory"; PREFIX="$2"; shift 2 ;;
    --prefix=*)     PREFIX="${1#*=}"; shift ;;
    --debug)        PROFILE="debug"; shift ;;
    --release)      PROFILE="release"; shift ;;
    --no-clean)     DO_CLEAN=0; shift ;;
    --check)        CHECK_ONLY=1; shift ;;
    --uninstall)    UNINSTALL=1; shift ;;
    --skip-checks)  SKIP_CHECKS=1; shift ;;
    -h|--help)      usage; exit 0 ;;
    *)              usage; die "unknown option: $1" ;;
  esac
done

BIN_DIR="$PREFIX/bin"
TARGET_BIN="$BIN_DIR/$APP_NAME"

# ------------------------------------------------------------- uninstall ----
if [[ $UNINSTALL -eq 1 ]]; then
  for bin in "$TARGET_BIN" "$BIN_DIR/$SERVER_BIN"; do
    if [[ -e "$bin" || -L "$bin" ]]; then
      rm -f -- "$bin"
      ok "removed $bin"
    fi
  done
  [[ -e "$TARGET_BIN" ]] || warn "nothing to remove at $TARGET_BIN"
  exit 0
fi

# ------------------------------------------------------------ pre-flight ----
ver_ge() { [[ "$(printf '%s\n%s\n' "$2" "$1" | sort -V | head -n1)" == "$2" ]]; }  # ver_ge have need

check_tools() {
  info "Checking toolchain"
  local missing=()
  for t in cargo rustc cc pkg-config git curl unzip sha256sum; do
    command -v "$t" >/dev/null 2>&1 || missing+=("$t")
  done
  if (( ${#missing[@]} )); then
    warn "missing tools: ${missing[*]}"
    warn "Rust: https://rustup.rs   |   Debian/Kali build deps: build-essential pkg-config libssl-dev git curl unzip"
    die "install the tools above and re-run"
  fi
  local have
  have="$(rustc --version | awk '{print $2}')"
  ver_ge "$have" "$MIN_RUSTC" || die "rustc $have is too old, need >= $MIN_RUSTC (try: rustup update stable)"
  ok "rustc $have, $(cargo --version | awk '{print $2}')"
}

# Source-integrity check: every crate has an entry file, every `mod x;` resolves to a file,
# and every non-test include_str!/include_bytes! target exists. Catches an incomplete
# checkout/zip before cargo spends minutes failing on it.
check_source() {
  info "Checking source integrity"
  [[ -f "$WORKSPACE/Cargo.toml" ]] || die "workspace manifest not found: $WORKSPACE/Cargo.toml"
  if ! command -v python3 >/dev/null 2>&1; then
    warn "python3 not found, skipping source-integrity check"
    return 0
  fi
  local out rc=0
  out="$(python3 - "$WORKSPACE" <<'PY'
import os, re, sys
ws = sys.argv[1]
crates = os.path.join(ws, "crates")
problems = []

SKIP_ATTR = re.compile(r'cfg\s*\(\s*(test|windows|target_os\s*=\s*"windows"|not\s*\(\s*unix\s*\))')
MOD = re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_]\w*)\s*;')
PATH_ATTR = re.compile(r'#\[\s*path\s*=\s*"([^"]+)"\s*\]')
INC = re.compile(r'include_(?:str|bytes)!\(\s*"([^"]+)"\s*\)')

def is_test_path(p):
    parts = p.replace("\\", "/").split("/")
    base = parts[-1]
    return ("tests" in parts or "examples" in parts or "parity" in parts
            or base in ("tests.rs", "test.rs") or base.endswith("_tests.rs"))

for crate in sorted(os.listdir(crates)):
    cdir = os.path.join(crates, crate)
    if not os.path.isdir(cdir):
        continue
    src = os.path.join(cdir, "src")
    manifest = open(os.path.join(cdir, "Cargo.toml"), errors="ignore").read()
    has_entry = (os.path.isfile(os.path.join(src, "lib.rs")) or os.path.isfile(os.path.join(src, "main.rs"))
                 or re.search(r'^\s*(path)\s*=\s*"', manifest, re.M))
    if not has_entry:
        problems.append(f"crate '{crate}': no src/lib.rs or src/main.rs")
    for dp, dn, fn in os.walk(src):
        for f in fn:
            if not f.endswith(".rs"):
                continue
            p = os.path.join(dp, f)
            rel = os.path.relpath(p, ws)
            if is_test_path(p):
                continue
            base = os.path.dirname(p)
            mdir = base if f in ("lib.rs", "main.rs", "mod.rs") else os.path.join(base, f[:-3])
            attrs = []
            try:
                text = open(p, errors="ignore").read()
                lines = text.splitlines()
            except OSError:
                continue
            for raw in lines:
                line = re.sub(r'//.*', '', raw).strip()
                if not line:
                    continue
                if line.startswith("#["):
                    attrs.append(line)
                    continue
                m = MOD.match(line)
                if m and not any(SKIP_ATTR.search(a) for a in attrs):
                    pa = next((PATH_ATTR.search(a) for a in attrs if PATH_ATTR.search(a)), None)
                    if pa:
                        ok = os.path.exists(os.path.join(base, pa.group(1)))
                    else:
                        n = m.group(1)
                        ok = (os.path.exists(os.path.join(mdir, n + ".rs"))
                              or os.path.exists(os.path.join(mdir, n, "mod.rs")))
                        if not ok:  # `mod x;` nested in an inline `mod y { }` resolves to mdir/y/x.rs
                            for inl in re.findall(r'\bmod\s+(\w+)\s*\{', text):
                                if (os.path.exists(os.path.join(mdir, inl, n + ".rs"))
                                        or os.path.exists(os.path.join(mdir, inl, n, "mod.rs"))):
                                    ok = True
                                    break
                    if not ok:
                        problems.append(f"{rel}: missing module '{m.group(1)}'")
                attrs = []
                for im in INC.finditer(line):
                    t = im.group(1)
                    if "fixtures" in t:
                        continue
                    if not os.path.exists(os.path.join(base, t)):
                        problems.append(f"{rel}: missing include '{t}'")

# Non-cargo requirements the workspace expects next to it
for needed in ("Cargo.toml",):
    if not os.path.isfile(os.path.join(ws, needed)):
        problems.append(f"missing {needed}")

if problems:
    print(f"{len(problems)} problem(s):")
    for x in problems[:500]:
        print("  - " + x)
    if len(problems) > 500:
        print(f"  ... and {len(problems) - 500} more")
    sys.exit(2)
print("clean")
PY
)" || rc=$?
  if [[ $rc -ne 0 ]]; then
    printf '%s\n' "$out" >&2
    die "source tree is incomplete, so it cannot compile. Restore the missing files (or re-export the full project) and re-run, or use --skip-checks to try anyway."
  fi
  ok "all crate entry files, modules and includes present"
}

if [[ $SKIP_CHECKS -eq 0 ]]; then
  check_tools
  check_source
else
  warn "skipping pre-flight checks"
  check_tools
fi

if [[ $CHECK_ONLY -eq 1 ]]; then
  ok "pre-flight passed"
  exit 0
fi

# ----------------------------------------------------------------- clean ----
if [[ $DO_CLEAN -eq 1 ]]; then
  info "Cleaning previous build and install"
  if [[ -d "$WORKSPACE/target" ]]; then
    rm -rf -- "$WORKSPACE/target"
    ok "removed $WORKSPACE/target"
  fi
  if [[ -e "$TARGET_BIN" || -L "$TARGET_BIN" ]]; then
    rm -f -- "$TARGET_BIN"
    ok "removed old $TARGET_BIN"
  fi
  if [[ -e "$BIN_DIR/$SERVER_BIN" || -L "$BIN_DIR/$SERVER_BIN" ]]; then
    rm -f -- "$BIN_DIR/$SERVER_BIN"
    ok "removed old $BIN_DIR/$SERVER_BIN"
  fi
else
  info "Skipping clean (--no-clean)"
fi

# ----------------------------------------------- romatui native library ----
# romatui-sys links RomaTui's prebuilt static library and needs ROMATUI_LIB_DIR to point at it.
# Fetched from the RomaTui release zip and checked against a pinned sha256 (same table as
# script/romatui-native.ts), so neither bun nor the .ts script is required.
setup_romatui() {
  if [[ -n "${ROMATUI_LIB_DIR:-}" ]]; then
    ok "using ROMATUI_LIB_DIR=$ROMATUI_LIB_DIR"
    return 0
  fi
  local ver platform sha dest cache zip url
  ver="$(sed -n 's/^romatui = .*version = "=\([^"]*\)".*/\1/p' "$WORKSPACE/Cargo.toml" | head -n1)"
  if [[ -z "$ver" ]]; then
    # A git or path pin of romatui brings its own native library: the pinned branch vendors
    # packages/native/lib/<platform> and romatui-sys's build script falls back to it, so no
    # release zip is needed.
    ok "romatui pin is a git/path spec; its vendored native library is used"
    return 0
  fi
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64)          platform="linux-x64" ;;
    Linux-aarch64|Linux-arm64) platform="linux-arm64" ;;
    *) die "no RomaTui native build for $(uname -s)-$(uname -m); set ROMATUI_LIB_DIR yourself" ;;
  esac
  case "$ver:$platform" in
    0.9.12:linux-x64)   sha="30758b5c7e99a2c3ba8d2f2fb5f83887bc367970e0cf1266cc1def28b523b5f7" ;;
    0.9.12:linux-arm64) sha="a2765ad86d2b156b83a3aed2bce50efb1a6900684db458be94e4f22b0eb4ab3e" ;;
    *) die "no pinned checksum for romatui $ver ($platform); add it to this script or set ROMATUI_LIB_DIR" ;;
  esac
  dest="$WORKSPACE/.romatui/v$ver/host"
  if [[ -f "$dest/romatui.h" && -f "$dest/libromatui.a" && "$(cat "$dest/.sha256" 2>/dev/null)" == "$sha" ]]; then
    export ROMATUI_LIB_DIR="$dest"
    ok "RomaTui native library v$ver already installed"
    return 0
  fi
  info "Fetching RomaTui native library v$ver ($platform)"
  zip="romatui-native-v$ver-$platform.zip"
  cache="${XDG_CACHE_HOME:-$HOME/.cache}/romacode/romatui-native"
  url="https://github.com/reddata997327/romatui/releases/download/v$ver/$zip"
  mkdir -p -- "$cache"
  if [[ ! -f "$cache/$zip" ]] || [[ "$(sha256sum "$cache/$zip" | awk '{print $1}')" != "$sha" ]]; then
    curl -fL --retry 3 -o "$cache/$zip.part" "$url" || die "download failed: $url"
    mv -f -- "$cache/$zip.part" "$cache/$zip"
  fi
  [[ "$(sha256sum "$cache/$zip" | awk '{print $1}')" == "$sha" ]] || { rm -f -- "$cache/$zip"; die "checksum mismatch for $zip, refusing to use it"; }
  rm -rf -- "$dest"; mkdir -p -- "$dest/licenses"
  unzip -qo -j "$cache/$zip" romatui.h libromatui.a -d "$dest"
  unzip -qo -j "$cache/$zip" 'LICENSE*' 'AUTHORS*' 'PATENTS*' '*-SOURCE.md' -d "$dest/licenses" 2>/dev/null || true
  printf '%s' "$sha" > "$dest/.sha256"
  export ROMATUI_LIB_DIR="$dest"
  ok "RomaTui native library ready in $dest"
}
setup_romatui

# ----------------------------------------------------------------- build ----
info "Building $BIN_NAME and $SERVER_BIN ($PROFILE), this can take a while"
BUILD_FLAGS=(-p "$PKG_NAME" --bin "$BIN_NAME" -p "$SERVER_PKG" --bin "$SERVER_BIN")
[[ "$PROFILE" == "release" ]] && BUILD_FLAGS+=(--release)
[[ -f "$WORKSPACE/Cargo.lock" ]] && BUILD_FLAGS+=(--locked)
(cd "$WORKSPACE" && cargo build "${BUILD_FLAGS[@]}")

BUILT="$WORKSPACE/target/$PROFILE/$BIN_NAME"
[[ -x "$BUILT" ]] || die "build finished but $BUILT was not produced"
ok "built $BUILT"
BUILT_SERVER="$WORKSPACE/target/$PROFILE/$SERVER_BIN"
[[ -x "$BUILT_SERVER" ]] || die "build finished but $BUILT_SERVER was not produced"
ok "built $BUILT_SERVER"

# --------------------------------------------------------------- install ----
info "Installing to $TARGET_BIN (and $SERVER_BIN beside it, so the client finds its server)"
mkdir -p -- "$BIN_DIR"
install -m 0755 "$BUILT" "$TARGET_BIN"
ok "installed $TARGET_BIN"
install -m 0755 "$BUILT_SERVER" "$BIN_DIR/$SERVER_BIN"
ok "installed $BIN_DIR/$SERVER_BIN"

# ---------------------------------------------------------------- verify ----
if "$TARGET_BIN" --version >/dev/null 2>&1; then
  ok "$("$TARGET_BIN" --version 2>&1 | head -n1)"
else
  warn "installed, but '$APP_NAME --version' did not run cleanly"
fi
if "$BIN_DIR/$SERVER_BIN" --version >/dev/null 2>&1; then
  ok "$("$BIN_DIR/$SERVER_BIN" --version 2>&1 | head -n1)"
else
  warn "installed, but '$SERVER_BIN --version' did not run cleanly"
fi

case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *)
    warn "$BIN_DIR is not on your PATH. Add it:"
    printf '       echo '\''export PATH="%s:$PATH"'\'' >> ~/.zshrc && source ~/.zshrc\n' "$BIN_DIR"
    ;;
esac

printf '\n%sDone.%s Run: %s\n' "$C_GRN" "$C_OFF" "$APP_NAME"
