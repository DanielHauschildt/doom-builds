import socket,sys,time
s=socket.socket(socket.AF_UNIX); s.connect('/tmp/qmon.sock')
for a in sys.argv[1:]:
    if a.startswith('sleep '): time.sleep(float(a[6:])); continue
    s.send((a+'\n').encode()); time.sleep(0.3)
time.sleep(0.5)
