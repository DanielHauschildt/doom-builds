# Writes dist/engine.js: the shaders, the tables and the places of the state buffer, as data for the page
import json, base64, os
names = [l.split(':')[0] for l in open('tools/pipelines.txt') if ':' in l]
wgsl = {n: open(f'gen/{n}.wgsl').read() for n in names}
tables = base64.b64encode(open('gen/tables.bin', 'rb').read()).decode()
layout = json.load(open('gen/layout.json'))
open('dist/engine.js', 'w').write('// written by make-page.sh from wgsl/ and data/\nconst WGSL = ' + json.dumps(wgsl) + ';\nconst TABLES64 = "' + tables + '";\nconst L = ' + json.dumps(layout) + ';\n')
