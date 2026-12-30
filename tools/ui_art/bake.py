"""Bakes the parts of the interface into `assets/ui`: cardboard controls, and
the heads and shells of clay that lie on them.

Run `python3 tools/ui_art/bake.py` with NumPy, SciPy and Pillow installed.
Sizes and places are in units of a 1728 by 1084 screen; the code in `src` uses the
same numbers.
"""
from concurrent.futures import ProcessPoolExecutor
from card import *

OUT=Path(__file__).parents[2]/'assets/ui'
ON_CARD=(2,3,2.2,.42)
ON_SET=(6,8,7,.4)
WORDS=['You','Bluebell','Mustard','Grape','Minty','Player','Pellet','Big lump','Splitter','Roller','Digger','Mud pie','Claboom']

def sheet(name,frames,columns=1):
    w,h=frames[0].size; rows=-(-len(frames)//columns)
    im=Image.new('RGBA',(w*columns,h*rows))
    for i,f in enumerate(frames): im.paste(f,(i%columns*w,i//columns*h))
    save(name,im)

def save(name,im): im.save(OUT/f'{name}.png',optimize=True)

def slab(s,body):
    """The board that everything else lies on."""
    a=s.mask(body,0); a=np.clip((nd.gaussian_filter(a,4*Z)-.5)*14+.5,0,1)
    y,x=np.mgrid[:s.sh[0],:s.sh[1]].astype(float)
    s.board(nd.map_coordinates(a,[y+s.n1*.45*Z,x+s.n2*.45*Z],order=1))

def groove(s,x,y0,y1): s.hole(s.rect(x-1.6,y0,3.2,y1-y0,1.6),3)

def console():
    s=Card(1360,240,21)
    def body(d,z):
        d.rounded_rectangle([26*z,82*z,1334*z,208*z],20*z,fill=255)
        d.ellipse([38*z,40*z,262*z,264*z],fill=255); d.ellipse([1086*z,36*z,1326*z,216*z],fill=255)
        d.rectangle([0,208*z,1360*z,240*z],fill=0)
    slab(s,body)
    for t in range(0,181,15):
        r=math.radians(t); big=t%45==0; p=[(150+k*math.cos(r),154-k*math.sin(r)) for k in(94,80 if big else 86)]
        s.stamp(s.cut(lambda d,z:d.line([(x*z,y*z) for x,y in p],fill=255,width=int((4 if big else 2.4)*z)),0))
    for x in(276,592): groove(s,x,104,188)
    s.print('Power',300,112,20)
    for i in range(10): r=11+i*.36; s.hole(s.oval(309+i*27,157,r,r),4)
    for i in range(7): s.hole(s.oval(642+i*68,160,28,28))
    save('console',s.render(None,shadow=ON_SET))

def round_button(name,t,w,h,size):
    """Two discs on top of each other, with letters cut from paper."""
    s=Card(w,h,12); x,y=w/2-2,h/2
    s.board(s.oval(x,y,w/2-16,h/2-18),DARK_RED,T=8); s.board(s.oval(x,y-10,w/2-28,h/2-29),RED,T=8)
    s.board(s.letters(t,x,y-11,size),PAPER,T=2.5,H=4); save(name,s.render(None,shadow=(4,5,4,.4)))

def plates():
    s=Card(290,136,8); a=s.board(s.rect(24,32,232,76,12)); h=s.hole(s.rect(98,73,142,24,4),4)
    sheet('plate',[s.render(None,shadow=ON_SET),s.paint(a*(1-h),ON_SET)])
    s=Card(470,128,34); a=s.board(s.rect(24,28,416,70,12)); sheet('score',[s.render(None,shadow=ON_SET),s.paint(a,ON_SET)])
    s=Card(310,136,5); s.board(s.rect(24,32,262,76,12)); s.print('Round',42,55,19); s.print('Wind',138,55,19); groove(s,120,46,94)
    save('info',s.render(None,shadow=ON_SET))
    out=[]
    for m in(1,-1):
        s=Card(100,76,6); s.board(s.shape([(48+m*(x-48),y) for x,y in[(14,28),(44,28),(44,12),(82,37),(44,62),(44,46),(14,46)]]),ORANGE,T=4)
        out.append(s.render(None,shadow=ON_CARD))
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
        im=s.render(None,shadow=ON_CARD); bodies.append(im); faces.append(s.face(im))
    sheet('heads',bodies); sheet('faces',faces)

def health():
    out=[]
    for i in range(1,21):
        s=Card(150,30,7); s.board(s.rect(10,7.5,132*max(i/20,.06),14,2),BODY,T=2,H=4); out.append(s.render(None,shadow=ON_CARD))
    sheet('health',out)

def needle():
    out=[]
    for i in range(37):
        t=math.radians(i*5); s=Card(180,110,2); c,n=math.cos(t),math.sin(t); at=lambda along,side:(90+along*c-side*n,86-along*n-side*c)
        a=np.maximum(s.shape([at(0,7),at(0,-7),at(58,-5),at(74,0),at(58,5)]),s.oval(90,86,13,13))
        s.board(a,BODY,T=3); out.append(s.render(None,shadow=ON_CARD))
    sheet('needle',out,6)
    s=Scene(24,24,1); s.ball(11,11,6,'#d9a83a',wob=0,mark=0,gloss=1,H=3.5); save('pin',s.render(None,shadow=(1,1.5,1,.4)))

def small():
    s=Card(30,30,1); s.board(s.oval(14,13,9.4,9.4),BODY,T=3,H=4); save('ball',s.render(None,shadow=ON_CARD))
    s=Card(90,90,1); ring=s.cut(lambda d,z:(d.ellipse([7*z,7*z,81*z,81*z],fill=255),d.ellipse([15.5*z,15.5*z,72.5*z,72.5*z],fill=0)))
    s.board(ring,BODY,T=3); save('ring',s.render(None,shadow=ON_CARD))
    s=Card(100,100,9); s.board(s.oval(48,48,40,40),PAPER,T=3,H=4); save('disc',s.render(None,shadow=ON_CARD))
    out=[]
    for k in SHELLS:
        s=Scene(72,80,len(k)); shell(s,k,35,42,{'claboom':25,'lump':23,'pellet':27}.get(k,21)); out.append(s.render(None,shadow=ON_CARD))
    sheet('shells',out,7)
    out=[]
    for n in'123':
        s=Scene(32,32,3); s.ball(15,15,11,'ink',H=5,R=5); s.text(n,15,14,15,'white',H=2,R=2); out.append(s.render(None,shadow=ON_CARD))
    sheet('badges',out,3)

def letters():
    out=[]
    for w in WORDS: s=Card(150,44,len(w)); out.append(s.ink(s.letters(w,6,20,26,'lm')))
    sheet('words',out)
    out=[]
    for i,g in enumerate('0123456789°%'): s=Card(36,44,i); out.append(s.ink(s.letters(g,6,33,30,'ls')))
    sheet('digits',out,12)
    f=ImageFont.truetype(FONT,300); print('digit widths',[round(f.getlength(g)/10,1) for g in'0123456789°%'])

def menu():
    s=Card(1080,240,31)
    def body(d,z):
        d.rounded_rectangle([26*z,82*z,1050*z,208*z],20*z,fill=255); d.ellipse([786*z,30*z,1036*z,222*z],fill=255); d.rectangle([0,208*z,1080*z,240*z],fill=0)
    slab(s,body); s.print('Players',66,145,27); s.print('Computers',393,145,27); groove(s,361,106,186)
    save('menu',s.render(None,shadow=ON_SET))

def headlines():
    s=Card(800,144,33); s.board(s.rect(26,28,746,84,14)); save('banner',s.render(None,shadow=ON_SET))
    names=['You win']+[f'{n} wins' for n in['Bluebell','Mustard','Grape','Minty']+[f'Player {i}' for i in range(1,6)]]
    out=[]
    for t in ['Nobody is left!']+[f'{n} the round!' for n in names]: s=Card(640,72,len(t)); out.append(s.ink(s.letters(t,320,34,43)))
    sheet('headlines',out)

def buttons():
    s=Card(360,150,10); s.board(s.rect(30,24,300,92,14),RED); s.board(s.letters('Next round',179,68,42),PAPER,T=2.5,H=4); save('next',s.render(None,shadow=ON_SET))
    s=Card(250,150,4); s.board(s.rect(30,24,190,92,14)); s.print('Menu',125,69,42,anchor='mm'); save('back',s.render(None,shadow=ON_SET))
    round_button('fire','Fire!',220,180,48); round_button('play','Play',230,190,52)
    out=[]
    for plus in(0,1):
        s=Card(64,64,5+plus); s.board(s.oval(31,29,23,23),TEAL if plus else ORANGE,T=5)
        sign=s.rect(20,25.5,22,7,2)
        if plus: sign=np.maximum(sign,s.rect(27.5,18,7,22,2))
        s.board(sign,PAPER,T=2,H=3); out.append(s.render(None,shadow=ON_CARD))
    sheet('steps',out,2)

BAKES=(console,plates,heads,health,needle,small,letters,menu,headlines,buttons)

if __name__=='__main__':
    OUT.mkdir(exist_ok=True)
    with ProcessPoolExecutor() as pool:
        for bake in[pool.submit(bake) for bake in BAKES]: bake.result()
