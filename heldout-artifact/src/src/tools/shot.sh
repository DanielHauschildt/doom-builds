#!/bin/sh
# Headless Chrome screenshot of the page.
# usage: tools/shot.sh PORT|file OUT.png [WIDTH HEIGHT] [QUERY] [BUDGET_MS]
#   tools/shot.sh 8123 /tmp/desk.png 1280 800             (needs: node tools/serve.mjs 8123)
#   tools/shot.sh 8123 /tmp/phone.png 390 844 touch=1     (touch=1 forces the touch overlay)
#   tools/shot.sh file /tmp/phone.png 390 844 touch=1     (no server: copies dist/ to a temp dir and serves
#                                                          game.wasm to fetch() from an inlined copy)
PORT=${1:-8123}; OUT=${2:-/tmp/shot.png}; W=${3:-1280}; H=${4:-800}; Q=${5:-}; BUDGET=${6:-4000}
DIST="$(cd "$(dirname "$0")/../../dist" && pwd)"
if [ "$PORT" = file ]; then
  D=$(mktemp -d)
  cp "$DIST/main.js" "$D/"
  { printf 'window.__wasm="'; base64 -w0 "$DIST/game.wasm"; printf '";\n'
    echo 'const __b=Uint8Array.from(atob(window.__wasm),c=>c.charCodeAt(0)),__f=window.fetch;'
    echo 'window.fetch=(u,o)=>String(u).endsWith("game.wasm")?Promise.resolve(new Response(__b,{headers:{"Content-Type":"application/wasm"}})):__f(u,o);'
  } > "$D/shim.js"
  # optional SHOT_TEST=file.js runs after main.js (input tests; it can read window.__keys, logged key_event calls)
  echo 'window.__keys=[];const __i=WebAssembly.instantiate;WebAssembly.instantiate=async(b,i)=>{const r=await __i(b,i);const e=r.instance.exports;r.instance={exports:Object.assign({},e,{key_event:(d,c)=>{window.__keys.push((d?"+":"-")+c);e.key_event(d,c)},mouse_move:(x)=>{window.__keys.push("m"+x);e.mouse_move(x)}})};return r};' >> "$D/shim.js"
  T=""; [ -n "$SHOT_TEST" ] && cp "$SHOT_TEST" "$D/test.js" && T='<script src="test.js"></script>'
  sed "s|<script src=\"main.js\"></script>|<script src=\"shim.js\"></script><script src=\"main.js\"></script>$T|" "$DIST/index.html" > "$D/index.html"
  URL="file://$D/index.html"
else
  URL="http://localhost:$PORT/index.html"
fi
[ -n "$Q" ] && URL="$URL?$Q"
CHROME=$(command -v google-chrome || command -v chromium || command -v chromium-browser)
"$CHROME" --headless=new --disable-gpu --no-sandbox --hide-scrollbars --mute-audio --no-proxy-server --enable-logging=stderr --v=0 \
  --user-data-dir="$(mktemp -d)" --window-size="$W,$H" --virtual-time-budget="$BUDGET" \
  --screenshot="$OUT" "$URL" 2>"${SHOT_LOG:-/dev/null}"
echo "$OUT ($W x $H) <- $URL"
