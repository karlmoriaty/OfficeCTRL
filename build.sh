#!/bin/bash
set -e

PROJECT="src/officectrl/officectrl.csproj"
ALL_TARGETS="osx-arm64:officectrl-mac-arm64 osx-x64:officectrl-mac-x64 linux-x64:officectrl-linux-x64 linux-arm64:officectrl-linux-arm64 linux-musl-x64:officectrl-linux-alpine-x64 linux-musl-arm64:officectrl-linux-alpine-arm64 win-x64:officectrl-win-x64.exe win-arm64:officectrl-win-arm64.exe"

# Detect current platform RID
detect_local_rid() {
    local OS=$(uname -s | tr '[:upper:]' '[:lower:]')
    local ARCH=$(uname -m)
    local LIBC="gnu"
    if [ "$OS" = "linux" ]; then
        if command -v ldd >/dev/null 2>&1 && ldd --version 2>&1 | grep -qi musl; then
            LIBC="musl"
        elif [ -f /etc/alpine-release ]; then
            LIBC="musl"
        fi
    fi
    case "$OS" in
        darwin)
            case "$ARCH" in
                arm64) echo "osx-arm64" ;;
                x86_64) echo "osx-x64" ;;
            esac ;;
        linux)
            case "$ARCH" in
                x86_64)
                    if [ "$LIBC" = "musl" ]; then echo "linux-musl-x64"; else echo "linux-x64"; fi ;;
                aarch64|arm64)
                    if [ "$LIBC" = "musl" ]; then echo "linux-musl-arm64"; else echo "linux-arm64"; fi ;;
            esac ;;
    esac
}

# Find target entry by RID
find_target() {
    local RID="$1"
    for target in $ALL_TARGETS; do
        if [ "${target%%:*}" = "$RID" ]; then
            echo "$target"
            return
        fi
    done
}

build_config() {
    local CONFIG="$1"
    local TARGETS="$2"
    local OUTPUT="bin/$(echo "$CONFIG" | tr '[:upper:]' '[:lower:]')"

    rm -rf "$OUTPUT"
    mkdir -p "$OUTPUT"

    for target in $TARGETS; do
        RID="${target%%:*}"
        NAME="${target##*:}"
        TMPDIR=$(mktemp -d)

        echo "[$CONFIG] Building $RID -> $NAME"
        dotnet publish "$PROJECT" -c "$CONFIG" -r "$RID" -o "$TMPDIR" --nologo -v quiet

        # Atomic replace: stage as .new alongside the target, sign there, then rename.
        # Overwriting the binary in place would trash the text segment of any
        # running officectrl process that happens to be mmap'd on this path
        # (macOS does not block ETXTBSY), leaving it stuck in uninterruptible
        # `UE` state on the next code page fault.
        if [ -f "$TMPDIR/officectrl.exe" ]; then
            cp "$TMPDIR/officectrl.exe" "$OUTPUT/$NAME.new"
        else
            cp "$TMPDIR/officectrl" "$OUTPUT/$NAME.new"
        fi

        # Ad-hoc codesign on macOS (required by AppleSystemPolicy).
        # Done on the staged .new copy so the live binary is never mutated in place.
        if [ "$(uname -s)" = "Darwin" ] && [[ "$RID" == osx-* ]]; then
            codesign -s - -f "$OUTPUT/$NAME.new" 2>/dev/null || true
        fi

        mv -f "$OUTPUT/$NAME.new" "$OUTPUT/$NAME"
        cp "$TMPDIR/officectrl.pdb" "$OUTPUT/${NAME%.*}.pdb"

        rm -rf "$TMPDIR"
    done

    rm -rf src/officectrl/bin src/officectrl/obj

    echo ""
    echo "$CONFIG build complete:"
    ls -lh "$OUTPUT"
}

CONFIG="${1:-release}"

case "$CONFIG" in
    release|Release)
        LOCAL_RID=$(detect_local_rid)
        TARGET=$(find_target "$LOCAL_RID")
        if [ -z "$TARGET" ]; then
            echo "Unsupported platform: $(uname -s) $(uname -m)"
            exit 1
        fi
        build_config "Release" "$TARGET"
        ;;
    debug|Debug)
        LOCAL_RID=$(detect_local_rid)
        TARGET=$(find_target "$LOCAL_RID")
        if [ -z "$TARGET" ]; then
            echo "Unsupported platform: $(uname -s) $(uname -m)"
            exit 1
        fi
        build_config "Debug" "$TARGET"
        ;;
    all)
        build_config "Release" "$ALL_TARGETS"
        ;;
    *)
        echo "Usage: ./build.sh [release|debug|all]"
        echo "  release  - Build Release for current platform (default)"
        echo "  debug    - Build Debug for current platform"
        echo "  all      - Build Release for all platforms"
        exit 1
        ;;
esac
