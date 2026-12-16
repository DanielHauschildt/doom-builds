#!/usr/bin/env python3
"""Pack the published browser version into one HTML file that runs by double-click: videos/play/doom-webgpu.zip"""
import base64, gzip, os, pathlib, zipfile
P = pathlib.Path(os.environ.get("DOOM_SPEC") or pathlib.Path(__file__).resolve().parents[3] / "doom-spec") / "videos/play"
data = "".join(f'<script type="text/plain" id="{f.relative_to(P)}">{base64.b64encode(gzip.compress(f.read_bytes(), 9)).decode()}</script>\n'
               for g in ("freedoom1", "freedoom2") for f in sorted((P / g).iterdir()))
shim = """<script>
// Serve the embedded files to play.js, so no web server is needed.
window.fetch = async u => { const e = document.getElementById(u); if (!e) return new Response(null, { status: 404 });
  const b = Uint8Array.from(atob(e.textContent), c => c.charCodeAt(0));
  return new Response(new Blob([b]).stream().pipeThrough(new DecompressionStream("gzip"))); };
</script>
"""
tag = '<script type="module" src="play.js"></script>'
html, js = (P / "index.html").read_text(), (P / "play.js").read_text()
assert html.count(tag) == 1 and "</script" not in js
html = html.replace(tag, data + shim + '<script type="module">\n' + js + "</script>")
readme = """DOOM in WebGPU

Unzip, then double-click doom-webgpu.html. Use a recent Chrome or Edge on a computer with a graphics card.
Pick a map and press Play. The first start can take a minute.

Move: WASD. Turn: mouse. Fire: click. Open doors: E. Run: Shift. Weapons: 1-7. Pause: P or Esc.

The game logic, graphics and sound mixing run in GPU shaders. There is no music, automap or saving yet.
Game data: Freedoom, see COPYING.txt.
"""
out = P / "doom-webgpu.zip"
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
    z.writestr("doom-webgpu/doom-webgpu.html", html); z.writestr("doom-webgpu/README.txt", readme); z.write(P / "COPYING.txt", "doom-webgpu/COPYING.txt")
print(out.resolve(), round(out.stat().st_size / 1e6, 1), "MB")
