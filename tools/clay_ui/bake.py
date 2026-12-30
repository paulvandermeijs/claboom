"""Bakes the clay parts of the interface into `assets/ui`.

Run `python3 tools/clay_ui/bake.py` with NumPy, SciPy and Pillow installed.
Sizes and places are in units of a 1728 by 1084 screen; `src/hud` uses the
same numbers.
"""
from clay import *

OUT=Path(__file__).parents[2]/'assets/ui'
ON_CLAY=(2,3,2.2,.42)
WORDS=['You','Bluebell','Mustard','Grape','Minty','Player','Pellet','Big lump','Splitter','Roller','Digger','Mud pie','Claboom']

def sheet(name,frames,columns=1):
    w,h=frames[0].size; rows=-(-len(frames)//columns)
    im=Image.new('RGBA',(w*columns,h*rows))
    for i,f in enumerate(frames): im.paste(f,(i%columns*w,i//columns*h))
    save(name,im)

def save(name,im): im.save(OUT/f'{name}.png',optimize=True)

def console():
    s=Scene(1360,240,21)
    def body(d,z):
        d.rounded_rectangle([26*z,82*z,1334*z,208*z],44*z,fill=255)
        d.ellipse([38*z,40*z,262*z,264*z],fill=255); d.ellipse([1086*z,36*z,1326*z,216*z],fill=255)
        d.rectangle([0,208*z,1360*z,240*z],fill=0)
    a=s.mask(body,0); a=np.clip((nd.gaussian_filter(a,11*Z)-.5)*14+.5,0,1)
    y,x=np.mgrid[:s.sh[0],:s.sh[1]].astype(float)
    a=nd.map_coordinates(a,[y+s.n1*1.3*Z,x+s.n2*1.3*Z],order=1)
    s.add(a,'cream',R=24,H=17)
    broad=noise(s.sh,26*Z,s.rng); s.H+=np.where(a>.5,broad*1.5*Z*np.clip(s.H/(17*Z),0,1),0)
    for t in range(0,181,15):
        r=math.radians(t); s.ball(150+88*math.cos(r),154-88*math.sin(r),4.6 if t%45==0 else 3,'ink' if t%45==0 else 'trough',wob=.1)
    for x in(276,592): s.cap(x,104,x,188,2.6,None,sink=True,H=4,R=2.6,wob=.9)
    s.text('Power',300,112,20,anchor='lm')
    for i in range(10): s.ball(309+i*27,157,9.6+i*.36,None,H=6,R=5,sink=True,wob=.25)
    for i in range(7): s.ball(642+i*68,160,28,None,H=8,R=9,sink=True,wob=.5)
    s.el(1206,126,98,76,None,R=14,H=8,sink=True)
    save('console',s.render(None))

def fire():
    s=Scene(220,180,12)
    s.el(108,92,88,67,'#a02a1c',R=18,H=9); s.el(107,84,77,58,'red',R=30,H=20,smooth=8); s.text('Fire!',107,83,45,'white',H=5,R=5)
    save('fire',s.render(None,shadow=(4,5,4,.4)))

def plates():
    s=Scene(290,130,4)
    s.rr(24,32,232,76,28,'body',R=15,H=12); s.rr(98,73,142,24,12,None,R=7,H=6,sink=True)
    save('plate',s.render(None))
    s=Scene(310,130,5)
    s.rr(24,32,262,76,28,'cream',R=15,H=12); s.text('Round',42,55,19,anchor='lm')
    s.cap(120,46,120,94,2,None,H=3,R=2,sink=True); s.text('Wind',138,55,19,anchor='lm')
    save('info',s.render(None))
    out=[]
    for m in(1,-1):
        s=Scene(100,76,6); s.poly([(48+m*(x-48),y) for x,y in[(12,28),(44,28),(44,10),(84,37),(44,64),(44,46),(12,46)]],'orange',rnd=2.5,R=10,H=10)
        out.append(s.render(None,shadow=ON_CLAY))
    sheet('arrow',out)

def heads():
    bodies,faces=[],[]
    for mood in range(3):
        s=Scene(100,120,3); q=29; cx,cy=48,76
        s.cap(cx,cy-10,cx+(20 if mood<2 else 30),cy-(42 if mood<2 else 16),q*.2,'body')
        ex,ey=(22,45) if mood<2 else (33,17)
        s.cap(cx+ex*.97,cy-ey*.97,cx+ex*1.05,cy-ey*1.05,q*.27,'ink')
        s.el(cx,cy+q*.38,q*1.12,q*.6,'body',R=q*.5,H=q*.4); s.el(cx,cy,q*.82,q*.8,'body',R=q*.75,H=q*.55,smooth=q*.1)
        if mood<2: s.eyes(cx,cy-q*.12,q*.36,lid=mood,lidc='body',look=(.3,-.1) if mood==0 else(-.15,.15))
        else:
            for e in(-1,1):
                for k in(-1,1): s.cap(cx+e*9-5,cy-4-5*k,cx+e*9+5,cy-4+5*k,2,'ink',wob=.2,H=2)
        im=s.render(None,shadow=ON_CLAY); bodies.append(im); faces.append(s.face(im))
    sheet('heads',bodies); sheet('faces',faces)

def health():
    out=[]
    for i in range(1,21):
        s=Scene(150,30,7+i//4); s.cap(17,15,17+116*i/20,15,8.2,'body',wob=.7); out.append(s.render(None,shadow=ON_CLAY))
    sheet('health',out)

def needle():
    out=[]
    for i in range(37):
        t=math.radians(i*5); s=Scene(180,110,2); c,n=math.cos(t),math.sin(t)
        s.cap(90,86,90+58*c,86-58*n,9,'body',r2=7); s.cap(90+60*c,86-60*n,90+66*c,86-66*n,10,'ink'); s.ball(90,86,16,'body',H=12)
        out.append(s.render(None,shadow=ON_CLAY))
    sheet('needle',out,6)

def small():
    s=Scene(30,30,1); s.ball(14,14,10,'body',wob=.35); save('ball',s.render(None,shadow=ON_CLAY))
    s=Scene(90,90,1); ring=s.mask(lambda d,z:(d.ellipse([7*z,7*z,81*z,81*z],fill=255),d.ellipse([16*z,16*z,72*z,72*z],fill=0)),.6)
    s.add(ring,'body',R=5,H=6); im=np.asarray(s.render(None,shadow=ON_CLAY)); save('ring',Image.fromarray(im))
    s=Scene(100,100,9); s.ball(48,48,40,'body',R=10,H=7,wob=.9); save('disc',s.render(None,shadow=ON_CLAY))
    out=[]
    for k in SHELLS:
        s=Scene(72,80,len(k)); shell(s,k,35,42,{'claboom':25,'lump':23,'pellet':27}.get(k,21)); out.append(s.render(None,shadow=ON_CLAY))
    sheet('shells',out,7)
    out=[]
    for n in'123':
        s=Scene(32,32,3); s.ball(15,15,11,'ink',H=5,R=5); s.text(n,15,14,15,'white',H=2,R=2); out.append(s.render(None,shadow=ON_CLAY))
    sheet('badges',out,3)

def letters():
    out=[]
    for w in WORDS:
        s=Scene(150,44,len(w)); s.text(w,6,20,26,'body',anchor='lm'); out.append(s.render(None,shadow=ON_CLAY))
    sheet('words',out)
    out=[]
    for g in'0123456789°%':
        s=Scene(36,44,3); s.text(g,6,33,30,'body',anchor='ls'); out.append(s.render(None,shadow=ON_CLAY))
    sheet('digits',out,12)
    f=ImageFont.truetype(FONT,300); print('digit widths',[round(f.getlength(g)/10,1) for g in'0123456789°%'])

if __name__=='__main__':
    OUT.mkdir(exist_ok=True)
    for bake in(console,fire,plates,heads,health,needle,small,letters): bake()
