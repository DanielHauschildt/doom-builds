# Drives headless Chrome over the DevTools pipe (fds 3 and 4).
# python3 drive.py <url> "<steps separated by ;;>"
# steps: wait S | until JS | js JS | save FILE JS | shot FILE.png | key CODE KEY MS | down CODE KEY | up CODE KEY | mouse DX DY | press BUTTON MS
import os, sys, json, subprocess, tempfile, time, base64, select
url, script = sys.argv[1:3]
a, b = os.pipe(); c, d = os.pipe()
def pre():
    x = os.dup(a); y = os.dup(d); os.dup2(x, 3); os.dup2(y, 4)
prof = tempfile.mkdtemp(prefix='chr')
gpu = [] if os.environ.get('NOGPU') else ['--enable-unsafe-webgpu', '--enable-unsafe-swiftshader', '--use-webgpu-adapter=swiftshader']
p = subprocess.Popen(['google-chrome', '--headless=new', '--no-sandbox', *gpu, '--disable-features=WebGPU' if os.environ.get('NOGPU') else '--no-first-run',
    '--allow-file-access-from-files', '--autoplay-policy=no-user-gesture-required', '--window-size=1000,760', '--user-data-dir=' + prof, '--remote-debugging-pipe', 'about:blank'],
    preexec_fn=pre, close_fds=False, stdout=subprocess.DEVNULL, stderr=open(os.environ.get('ERR', '/dev/null'), 'w'))
n = 0; buf = b''; sess = None
def recv(t):
    global buf
    end = time.time() + t
    while True:
        i = buf.find(b'\0')
        if i >= 0: m = json.loads(buf[:i]); buf = buf[i + 1:]; return m
        r, _, _ = select.select([c], [], [], max(0, end - time.time()))
        if not r: return None
        buf += os.read(c, 1 << 20)
def note(m):
    if m.get('method') == 'Runtime.consoleAPICalled': print('console:', ' '.join(str(x.get('value', x.get('description', '')))[:600] for x in m['params']['args']), flush=True)
    if m.get('method') == 'Runtime.exceptionThrown': print('exception:', json.dumps(m['params'])[:600], flush=True)
def call(me, pa={}, s=True, t=600):
    global n; n += 1; m = {'id': n, 'method': me, 'params': pa}
    if s and sess: m['sessionId'] = sess
    os.write(b, json.dumps(m).encode() + b'\0'); k = n; end = time.time() + t
    while time.time() < end:
        r = recv(end - time.time())
        if r is None: break
        if r.get('id') == k:
            if 'error' in r: print('cdp error', me, r['error'])
            return r.get('result', {})
        note(r)
    print('timeout', me); return {}
def js(e):
    r = call('Runtime.evaluate', {'expression': e, 'returnByValue': True, 'awaitPromise': True, 'userGesture': True})
    if 'exceptionDetails' in r: return None
    return r.get('result', {}).get('value')
tid = call('Target.createTarget', {'url': 'about:blank'}, False)['targetId']
sess = call('Target.attachToTarget', {'targetId': tid, 'flatten': True}, False)['sessionId']
call('Runtime.enable'); call('Page.enable'); call('Page.navigate', {'url': url}); px, py = 500, 300; t0 = time.time()
def keyev(kind, code, key):
    key = {'Space': ' '}.get(key, key); q = {'type': kind, 'code': code, 'key': key}
    vk = {'Escape': 27, 'Enter': 13, 'Backspace': 8, 'Tab': 9, 'Space': 32}.get(code)
    if vk: q['windowsVirtualKeyCode'] = vk
    call('Input.dispatchKeyEvent', q)
for st in script.split(';;'):
    st = st.strip()
    if not st: continue
    op, _, ar = st.partition(' ')
    if op == 'wait':
        e = time.time() + float(ar)
        while time.time() < e:
            r = recv(e - time.time())
            if r: note(r)
    elif op == 'until':
        e = time.time() + float(os.environ.get('T', '300')); ok = False
        while time.time() < e:
            if js(ar): ok = True; break
            r = recv(0.3)
            if r: note(r)
        print('until', ar[:60], ok, '%.1f s' % (time.time() - t0), flush=True)
    elif op == 'js': print(ar[:60], '=>', js(ar), flush=True)
    elif op == 'save': f, _, e = ar.partition(' '); open(f, 'w').write(js(e) or '')
    elif op == 'shot': open(ar, 'wb').write(base64.b64decode(call('Page.captureScreenshot', {'format': 'png'}).get('data', '')))
    elif op == 'key': code, key, ms = ar.split(' '); keyev('rawKeyDown', code, key); time.sleep(int(ms) / 1000); keyev('keyUp', code, key)
    elif op == 'down': code, key = ar.split(' '); keyev('rawKeyDown', code, key)
    elif op == 'up': code, key = ar.split(' '); keyev('keyUp', code, key)
    elif op == 'mouse': dx, dy = ar.split(' '); px += int(dx); py += int(dy); call('Input.dispatchMouseEvent', {'type': 'mouseMoved', 'x': px, 'y': py})
    elif op == 'press':
        bt, ms = ar.split(); bn = {'0': 'left', '1': 'middle', '2': 'right'}[bt]
        call('Input.dispatchMouseEvent', {'type': 'mousePressed', 'x': px, 'y': py, 'button': bn, 'clickCount': 1}); time.sleep(float(ms) / 1000)
        call('Input.dispatchMouseEvent', {'type': 'mouseReleased', 'x': px, 'y': py, 'button': bn, 'clickCount': 1})
p.kill()
print('finished', flush=True)
