# dist/engine.js: shaders, tables and the names the page needs, as one script (so that the page also works without a server).
import base64, json, os
R = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
rd = lambda *p: open(os.path.join(R, *p), 'rb').read()
m = json.loads(rd('gen', 'manifest.json'))
for p in m['pipes']: p['code'] = rd('gen', p['name'] + '.wgsl').decode()
m['present'] = rd('page', 'present.wgsl').decode().replace('PRES+', '%d+' % m['const']['PRES'])
m['tables'] = base64.b64encode(rd('gen', 'tables.bin')).decode()
open(os.path.join(R, 'dist', 'engine.js'), 'w').write('const ENGINE=' + json.dumps(m, separators=(',', ':')) + ';\n')
