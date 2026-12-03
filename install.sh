#!/bin/bash
set -e

REPO="karlmoriaty/office-command-operate"
BINARY_NAME="cmd_op"

# GitHub Releases is the only download source. There is no project mirror:
# a second host doubled the number of places a release could silently rot,
# and every failure mode it covered is already covered by the release assets
# themselves (checksummed, immutable versioned paths).
GITHUB_RELEASE_BASE="https://github.com/$REPO/releases/latest/download"
GITHUB_RAW_BASE="https://raw.githubusercontent.com/$REPO/main"

# fetch <url> <output_path>
# Returns 0 if the source delivered the file.
fetch() {
    curl -fsSL --max-time 300 "$1" -o "$2" 2>/dev/null
}

# resolve_version
# Discover the latest release tag (vX.Y.Z) by following the /releases/latest
# redirect and reading the final tag URL.
# Prints the tag on success, empty on failure.
# This lets us download from the IMMUTABLE versioned path instead of the
# mutable /releases/latest/download/ path — see download section below.
resolve_version() {
    local url
    url=$(curl -fsSL --max-time 30 -o /dev/null -w '%{url_effective}' \
            "https://github.com/$REPO/releases/latest" 2>/dev/null)
    case "$url" in
        */releases/tag/v*) echo "${url##*/tag/}"; return 0 ;;
    esac
    return 1
}

# Detect platform
OS=$(uname -s | tr '[:upper:]' '[:lower:]')
ARCH=$(uname -m)

case "$OS" in
    linux)
        # Detect musl libc (Alpine, etc.)
        LIBC="gnu"
        if command -v ldd >/dev/null 2>&1 && ldd --version 2>&1 | grep -qi musl; then
            LIBC="musl"
        elif [ -f /etc/alpine-release ]; then
            LIBC="musl"
        fi
        case "$ARCH" in
            x86_64)
                if [ "$LIBC" = "musl" ]; then
                    ASSET="cmd_op-linux-alpine-x64"
                else
                    ASSET="cmd_op-linux-x64"
                fi
                ;;
            aarch64|arm64)
                if [ "$LIBC" = "musl" ]; then
                    ASSET="cmd_op-linux-alpine-arm64"
                else
                    ASSET="cmd_op-linux-arm64"
                fi
                ;;
            *) echo "Unsupported architecture: $ARCH"; exit 1 ;;
        esac
        ;;
    *)
        echo "Unsupported OS: $OS (Linux only; Windows uses install.ps1)"
        echo "Download manually from: https://github.com/$REPO/releases"
        exit 1
        ;;
esac

SOURCE=""

# Resolve the latest tag up-front so we download from the IMMUTABLE versioned
# path (/releases/download/vX.Y.Z/asset) instead of the mutable
# /releases/latest/download/ path. The latter is CDN-cached for up to 4h, so
# right after a release it can serve the PREVIOUS binary together with a
# self-consistent stale SHA256SUMS — which passes checksum and installs an old
# version despite printing success. The versioned URL is pinned + immutable,
# so it never mismatches the freshly-published release.
VERSION=$(resolve_version || true)
if [ -n "$VERSION" ]; then
    echo "Latest version: $VERSION"
    ASSET_BASE="https://github.com/$REPO/releases/download/$VERSION"
else
    echo "Could not resolve latest version; falling back to 'latest' path."
    ASSET_BASE="$GITHUB_RELEASE_BASE"
fi

# Step 1: Download the release asset + its checksum
echo "Downloading cmd_op ($ASSET)..."
if ! fetch "$ASSET_BASE/$ASSET" "/tmp/$BINARY_NAME"; then
    # Transition: releases published before the rename carry officectrl-*
    # asset names. Try the legacy name once so installs keep working.
    LEGACY_ASSET="${ASSET/cmd_op-/officectrl-}"
    echo "Asset $ASSET not found; trying legacy asset $LEGACY_ASSET..."
    ASSET="$LEGACY_ASSET"
    fetch "$ASSET_BASE/$ASSET" "/tmp/$BINARY_NAME" || true
fi
if [ -s "/tmp/$BINARY_NAME" ]; then
    # Verify checksum if available
    CHECKSUM_OK=false
    if fetch "$ASSET_BASE/SHA256SUMS" "/tmp/cmd_op-SHA256SUMS"; then
        # Match the filename column EXACTLY (field 2), not a substring: a
        # `grep "$ASSET"` could match several lines if one asset name is a
        # substring of another, yielding a multi-line EXPECTED that can never
        # equal ACTUAL — failing an otherwise-valid update. Mirrors the C#
        # self-updater's MatchChecksumManifest (exact filename column).
        EXPECTED=$(awk -v a="$ASSET" '$2 == a { print $1; exit }' "/tmp/cmd_op-SHA256SUMS")
        if [ -n "$EXPECTED" ]; then
            if command -v sha256sum >/dev/null 2>&1; then
                ACTUAL=$(sha256sum "/tmp/$BINARY_NAME" | awk '{print $1}')
            else
                ACTUAL=$(shasum -a 256 "/tmp/$BINARY_NAME" | awk '{print $1}')
            fi
            if [ "$EXPECTED" = "$ACTUAL" ]; then
                CHECKSUM_OK=true
                echo "Checksum verified."
            else
                echo "Checksum mismatch! Expected: $EXPECTED, Got: $ACTUAL"
                rm -f "/tmp/$BINARY_NAME" "/tmp/cmd_op-SHA256SUMS"
                exit 1
            fi
        fi
        rm -f "/tmp/cmd_op-SHA256SUMS"
    fi
    if [ "$CHECKSUM_OK" = false ]; then
        echo "Checksum file not available, skipping verification."
    fi
    chmod +x "/tmp/$BINARY_NAME"
    SOURCE="/tmp/$BINARY_NAME"
else
    echo "Download failed."
fi

# Step 2: Fallback to local files
if [ -z "$SOURCE" ]; then
    echo "Looking for local binary..."
    for candidate in "./$ASSET" "./$BINARY_NAME" "./bin/$ASSET" "./bin/$BINARY_NAME" "./bin/release/$ASSET" "./bin/release/$BINARY_NAME"; do
        if [ -f "$candidate" ]; then
            if [ ! -x "$candidate" ]; then
                chmod +x "$candidate"
            fi
            if "$candidate" --version >/dev/null 2>&1; then
                SOURCE="$candidate"
                echo "Found valid binary at $candidate"
                break
            fi
        fi
    done
fi

if [ -z "$SOURCE" ]; then
    echo "Error: Could not find a valid cmd_op binary."
    echo "Download manually from: https://github.com/$REPO/releases"
    exit 1
fi

# Step 3: Install
EXISTING=$(command -v "$BINARY_NAME" 2>/dev/null || true)
if [ -n "$EXISTING" ]; then
    INSTALL_DIR=$(dirname "$EXISTING")
    echo "Found existing installation at $EXISTING, upgrading..."
else
    INSTALL_DIR="$HOME/.local/bin"
fi

mkdir -p "$INSTALL_DIR"
# Atomic replace: stage as .new alongside the target, then rename.
# Overwriting the binary in place fails with ETXTBSY while an cmd_op
# process is running; rename swaps the inode instead.
cp "$SOURCE" "$INSTALL_DIR/$BINARY_NAME.new"
chmod +x "$INSTALL_DIR/$BINARY_NAME.new"

mv -f "$INSTALL_DIR/$BINARY_NAME.new" "$INSTALL_DIR/$BINARY_NAME"

# Auto-add to PATH if needed
case ":$PATH:" in
    *":$INSTALL_DIR:"*) ;;
    *)
        PATH_LINE="export PATH=\"$INSTALL_DIR:\$PATH\""
        if [ -n "$ZSH_VERSION" ]; then
            SHELL_RC="$HOME/.zshrc"
        else
            SHELL_RC="$HOME/.bashrc"
        fi
        if ! grep -qF "$INSTALL_DIR" "$SHELL_RC" 2>/dev/null; then
            echo "" >> "$SHELL_RC"
            echo "$PATH_LINE" >> "$SHELL_RC"
            echo "Added $INSTALL_DIR to PATH in $SHELL_RC"
            echo "Run 'source $SHELL_RC' or restart your terminal to apply."
        fi
        ;;
esac

rm -f "/tmp/$BINARY_NAME"

# Step 4: Install AI agent skills (first install only)
SKILL_MARKER="$INSTALL_DIR/.cmd_op-skills-installed"
if [ ! -f "$SKILL_MARKER" ]; then
    SKILL_TARGETS=""
    for tool_dir in "$HOME/.claude:Claude Code" "$HOME/.copilot:GitHub Copilot" "$HOME/.agents:Codex CLI" "$HOME/.cursor:Cursor" "$HOME/.windsurf:Windsurf" "$HOME/.minimax:MiniMax CLI" "$HOME/.openclaw:OpenClaw" "$HOME/.nanobot/workspace:NanoBot" "$HOME/.zeroclaw/workspace:ZeroClaw" "$HOME/.hermes:Hermes Agent"; do
        dir="${tool_dir%%:*}"
        name="${tool_dir##*:}"
        if [ -d "$dir" ]; then
            SKILL_TARGETS="$SKILL_TARGETS $dir/skills/cmd_op"
            echo "$name detected."
        fi
    done

    if [ -n "$SKILL_TARGETS" ]; then
        echo "Downloading cmd_op skill..."
        if fetch "$GITHUB_RAW_BASE/SKILL.md" "/tmp/cmd_op-skill.md"; then
            for target in $SKILL_TARGETS; do
                mkdir -p "$target"
                cp "/tmp/cmd_op-skill.md" "$target/SKILL.md"
                echo "  Installed: $target/SKILL.md"
            done
            rm -f "/tmp/cmd_op-skill.md"
        fi
    fi
    touch "$SKILL_MARKER"
fi

echo "cmd_op installed successfully!"
echo "Run 'cmd_op --help' to get started."
