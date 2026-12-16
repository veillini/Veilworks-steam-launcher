#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --release
mkdir -p "$HOME/.local/bin" "$HOME/.local/share/applications" "$HOME/.local/share/icons/hicolor/256x256/apps"
cp target/release/veilworks-steam "$HOME/.local/bin/veilworks-steam"
cp assets/veilworks-cat.png "$HOME/.local/share/icons/hicolor/256x256/apps/veilworks-steam.png"
cat > "$HOME/.local/share/applications/veilworks-steam.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=Veilworks Steam
Comment=lubie femboyow
Exec=veilworks-steam
Icon=veilworks-steam
Terminal=false
Categories=Game;
DESKTOP
# Use an absolute executable path in case ~/.local/bin is not on PATH.
python3 - "$HOME/.local/share/applications/veilworks-steam.desktop" "$HOME/.local/bin/veilworks-steam" <<'PY2'
import sys
p,exe=sys.argv[1:]
s=open(p).read().replace('Exec=veilworks-steam','Exec='+exe)
open(p,'w').write(s)
PY2
printf 'Installed. Find Veilworks Steam in your applications menu.\n'
