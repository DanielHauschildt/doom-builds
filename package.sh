#!/bin/bash
# Pack a Rust build to play on another computer: package.sh <build> <file.zip>      Example: package.sh colorwar ~/work/colorwar-doom.zip
# Contains its src/, the Freedoom IWADs and play.sh, which builds and starts the game there.
set -euo pipefail
cd "$(dirname "$0")"; N=$1-doom; O=$(realpath -m "$2"); I=${DOOM_SPEC:-../doom-spec}/iwads; X=$(mktemp -d); P=$X/$N; mkdir "$P"
git archive "HEAD:heldout-$1/src" | tar -xf - -C "$P"
cp "$I"/freedoom[12].wad "$I/COPYING.txt" "$P/"
cat > "$P/play.sh" <<'P'
#!/bin/bash
# Start the game: ./play.sh [level] [skill 1-5] [view 0-3, only for builds with views]      Needs Rust (https://rustup.rs) and SDL2.
#   Mac: brew install sdl2      Debian/Ubuntu: sudo apt install libsdl2-dev      Fedora: sudo dnf install SDL2-devel
cd "$(dirname "$0")" || exit 1
command -v cargo >/dev/null || { echo "Install Rust first: https://rustup.rs"; exit 1; }
command -v brew >/dev/null && export LIBRARY_PATH="$(brew --prefix)/lib:$LIBRARY_PATH"
cargo build --release || exit 1
exec target/release/doom-rs -iwad freedoom2.wad -warp "${1:-1}" -skill "${2:-3}" ${3:+-view "$3"}
P
chmod +x "$P/play.sh"
python3 - "$X" "$N" "$O" <<'P'
import os, sys, zipfile
os.chdir(sys.argv[1])
with zipfile.ZipFile(sys.argv[3], "w", zipfile.ZIP_DEFLATED) as z:
    for d, _, files in os.walk(sys.argv[2]):
        for f in files: z.write(os.path.join(d, f))
P
ls -l "$O"
