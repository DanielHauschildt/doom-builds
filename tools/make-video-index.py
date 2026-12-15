#!/usr/bin/env python3
"""Write videos/index.html: one player, a list of all videos grouped by folder."""
import json, os, sys

root = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), "..", "videos")
GROUPS = [("compare-heldout-superhot", "Override SUPERHOT, side by side: reference · Rust · differences"),
          ("compare-heldout-necromancer", "Override NECROMANCER, side by side: reference · Rust · differences"),
          ("heldout-superhot", "Override SUPERHOT (zero-shot Rust build)"),
          ("heldout-necromancer", "Override NECROMANCER (zero-shot Rust build)"),
          ("compare-heldout-noir", "Override NOIR, side by side: reference · Rust · differences"),
          ("heldout-noir", "Override NOIR (zero-shot Rust build)"),
          ("compare-heldout-wgsl", "Zero-shot WGSL shaders, side by side: reference · WGSL · differences"),
          ("heldout-wgsl", "Zero-shot WGSL shader build"),
          ("compare-heldout-forth", "Zero-shot Forth, side by side: reference · Forth · differences"),
          ("compare-heldout-wat", "Zero-shot WebAssembly, side by side: reference · WebAssembly · differences"),
          ("heldout-forth", "Zero-shot Forth build"),
          ("heldout-wat", "Zero-shot WebAssembly build"),
          ("compare-heldout-rust", "Zero-shot Rust, side by side: reference · Rust · differences"),
          ("heldout-rust", "Zero-shot Rust build (sandbox, spec only)"),
          ("compare", "Side by side: reference · Rust · differences"),
          ("rust", "Rust development build (tuned against the reference)"),
          ("reference", "Reference (Chocolate Doom)")]
groups = []
for folder, label in GROUPS:
    d = os.path.join(root, folder)
    if os.path.isdir(d):
        files = sorted(f for f in os.listdir(d) if f.endswith(".mp4"))
        if files:
            groups.append({"label": label, "items": [f"{folder}/{f}" for f in files]})

html = """<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>DOOM spec — gameplay videos</title>
<meta name="viewport" content="width=device-width,initial-scale=1">
<style>
body{font:16px/1.5 system-ui,sans-serif;margin:0;padding:24px;background:#111;color:#eee;display:grid;grid-template-columns:260px 1fr;gap:24px}
h1{font-size:22px;margin:0 0 4px;grid-column:1/-1} p.note{color:#aaa;margin:0;grid-column:1/-1;max-width:900px}
nav h2{font-size:13px;text-transform:uppercase;letter-spacing:.04em;color:#aaa;margin:16px 0 6px}
nav button{display:block;width:100%;text-align:left;font:inherit;color:#eee;background:#222;border:1px solid #333;padding:6px 12px;margin-bottom:4px;border-radius:6px;cursor:pointer}
nav button[aria-current=true]{background:#7a1f1f;border-color:#c33}
video{width:100%;background:#000}
#name{font-weight:600;margin-bottom:6px}
@media (max-width:760px){body{grid-template-columns:1fr}}
</style></head><body>
<h1>DOOM spec — gameplay videos</h1>
<p class="note">Built-in demos of Freedoom 0.13 at 35 fps, no audio yet. The reference is Chocolate Doom. The Rust build was written by an agent from the spec alone. In the side-by-side view, red pixels differ from the reference. Only the selected video is loaded.</p>
<nav id="list"></nav>
<section><div id="name"></div><video id="v" controls playsinline preload="auto"></video></section>
<script>
const groups=""" + json.dumps(groups) + """;
const list=document.getElementById('list'), v=document.getElementById('v'), name=document.getElementById('name');
const buttons=[];
function show(path,btn){
  v.pause(); v.src=path; v.load(); v.play().catch(()=>{});
  name.textContent=path.replace('.mp4','').replace('/',' — ');
  buttons.forEach(b=>b.setAttribute('aria-current', b===btn));
}
groups.forEach(g=>{
  const h=document.createElement('h2'); h.textContent=g.label; list.appendChild(h);
  g.items.forEach(p=>{const b=document.createElement('button'); b.textContent=p.split('/').pop().replace('.mp4','');
    b.onclick=()=>show(p,b); list.appendChild(b); buttons.push(b);});
});
if(buttons.length) buttons[0].click();
</script></body></html>"""
open(os.path.join(root, "index.html"), "w").write(html)
print("groups:", [(g["label"], len(g["items"])) for g in groups])
