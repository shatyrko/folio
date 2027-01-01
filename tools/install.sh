#!/usr/bin/env bash
# Builds Folio and installs it for your user: ~/.local/bin/folio, an icon and a launcher entry.
# Needs: rust (cargo), node + npm, and the Tauri 2 system libraries (webkit2gtk-4.1, gtk3, libsoup3).
set -euo pipefail
cd "$(dirname "$0")/.."
[[ -d node_modules ]] || npm install --no-audit --no-fund
npm run build
cargo build --release -p folio --features custom-protocol
install -Dm755 target/release/folio "$HOME/.local/bin/folio"
# The window, the launcher entry and the icon have the same id, so that switchers, docks and the bar find the icon.
ID=dev.alecsh.Folio
ICONS="$HOME/.local/share/icons/hicolor"
install -Dm644 src-tauri/icons/icon.svg "$ICONS/scalable/apps/$ID.svg"
for s in 16 20 22 24 32 36; do install -Dm644 src-tauri/icons/small.svg "$ICONS/${s}x$s/apps/$ID.svg"; done
mkdir -p "$HOME/.local/share/applications"
cat > "$HOME/.local/share/applications/$ID.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Folio
GenericName=Contacts
Comment=A modern address book that syncs with Google Contacts
Exec=$HOME/.local/bin/folio %f
Icon=$ID
Categories=Office;ContactManagement;
StartupWMClass=$ID
Keywords=contacts;address book;people;vcard;google;
MimeType=text/vcard;text/x-vcard;
StartupNotify=true
DESKTOP
# Folio was called Kith until January 2027: what that version installed goes away (its data is taken over by the app).
rm -f "$HOME/.local/bin/kith" "$HOME/.local/share/applications/dev.alecsh.Kith.desktop" "$ICONS"/{128x128,256x256}/apps/kith.png
update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true
echo "Installed: $HOME/.local/bin/folio"
