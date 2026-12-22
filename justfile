default:
    @{{just_executable()}} --list

# Fetch gpui and apply the patches in gpui/patches
gpui:
    ./scripts/gpui.sh

# Save .gpui commits to gpui/patches, one patch per commit
gpui-save:
    ./scripts/gpui.sh save

# Print the tag the current patches publish as
gpui-tag:
    ./scripts/gpui-tag.sh --dry-run

test: gpui
    cargo test -p innui -p innui-icons
    cargo check -p innui --target wasm32-unknown-unknown
    bun run types
