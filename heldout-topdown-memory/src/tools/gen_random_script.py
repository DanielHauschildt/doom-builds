import random,sys
random.seed(int(sys.argv[1]))
keys=['w','a','s','d','up','down','left','right','ctrl','space','shift','comma','period','alt','2','3','4','5','6','7','1']
t=50
out=["# random play (seed %s): moving, aiming, firing, using, switching weapons, mouse"%sys.argv[1]]
held=set()
while t<int(sys.argv[2]):
    t+=random.randint(1,12)
    r=random.random()
    if r<0.15:
        out.append("%d mouse %d %d %d"%(t,random.randint(-40,40),random.randint(-30,30),random.choice([0,0,1])))
    else:
        k=random.choice(keys)
        if k in held: out.append("%d up %s"%(t,k)); held.discard(k)
        else: out.append("%d down %s"%(t,k)); held.add(k)
out.append("%d quit"%(t+10))
print("\n".join(out))
