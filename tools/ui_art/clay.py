"""Draws pieces of clay as height fields and lights them like the set of the game."""
import numpy as np, math
from scipy import ndimage as nd
from PIL import Image, ImageDraw, ImageFont
Z=2
from pathlib import Path
FONT=str(Path(__file__).parents[2]/'assets/fonts/BagelFatOne-Regular.ttf')
C=dict(cream='#efe2cb',ink='#2b2320',red='#cf3a28',blue='#2f6fc4',yellow='#ecb535',teal='#2f9a86',plum='#6b2c4c',orange='#dd7430',body='#dedede',slate='#5d6b78',terra='#b5583a',white='#f6efe2',trough='#cdbb9d',pink='#e58f86')
def lin(h):
    c=np.array([int(h[i:i+2],16)/255 for i in(1,3,5)]); return c**2.2
def noise(shape,s,rng):
    a=nd.gaussian_filter(rng.standard_normal(shape),s,mode='wrap'); return a/(a.std()+1e-9)
class Scene:
    def __init__(s,w,h,seed=0):
        s.w,s.h=w,h; s.sh=(int(h*Z),int(w*Z)); s.rng=np.random.default_rng(seed)
        s.H=np.zeros(s.sh); s.C=np.ones(s.sh+(3,))*lin(C['cream']); s.A=np.zeros(s.sh); s.G=np.zeros(s.sh)
        s.n1=noise(s.sh,9*Z,s.rng); s.n2=noise(s.sh,9*Z,s.rng); s.f=noise(s.sh,1.1*Z,s.rng); s.m=noise(s.sh,4*Z,s.rng); s.fixed=np.zeros(s.sh)
    def mask(s,draw,wob=1.0):
        k=2; im=Image.new('L',(s.sh[1]*k,s.sh[0]*k),0); d=ImageDraw.Draw(im); draw(d,Z*k)
        a=np.asarray(im.resize((s.sh[1],s.sh[0]),Image.LANCZOS))/255.
        if wob:
            y,x=np.mgrid[:s.sh[0],:s.sh[1]].astype(float)
            a=nd.map_coordinates(a,[y+s.n1*wob*Z,x+s.n2*wob*Z],order=1)
        return a
    def add(s,a,color,R=10,H=8,flat=0,smooth=0,mark=1,gloss=0,sink=False):
        """a mask, R edge radius, H height (design px)"""
        d=nd.distance_transform_edt(np.pad(a>.5,1))[1:-1,1:-1]; d=np.where(a>.5,nd.gaussian_filter(d,min(R*.22,3)*Z),0)
        t=np.clip(d/(R*Z),0,1); prof=np.sqrt(np.clip(1-(1-t)**2,0,1))
        base=s.H
        if smooth: base=np.where(a>.5,nd.gaussian_filter(s.H,smooth*Z),s.H)
        bump=mark*(.7*s.m+.3*s.f)*Z*.34
        if sink: new=base-prof*H*Z+bump*.5*prof
        else: new=base+prof*(H*Z)+bump*np.minimum(1,t*2)
        e=np.clip(a*3-1,0,1)
        s.H=np.where(a>.5,new,s.H)
        col=lin(C.get(color,color)) if color else None
        if col is not None:
            v=1+.035*s.n1+.02*s.m
            s.C=s.C*(1-e[...,None])+col*v[...,None]*e[...,None]
        s.A=np.maximum(s.A,e); s.fixed=np.where(e>0,s.fixed*(1-e)+e*(color not in(None,'body')),s.fixed); s.G=np.where(a>.5,gloss,s.G)
        return a
    # shapes
    def rr(s,x,y,w,h,r,color,wob=1.2,**k): return s.add(s.mask(lambda d,z:d.rounded_rectangle([x*z,y*z,(x+w)*z,(y+h)*z],r*z,fill=255),wob),color,**k)
    def el(s,cx,cy,rx,ry,color,wob=.8,**k): return s.add(s.mask(lambda d,z:d.ellipse([(cx-rx)*z,(cy-ry)*z,(cx+rx)*z,(cy+ry)*z],fill=255),wob),color,**k)
    def ball(s,cx,cy,r,color,wob=.5,**k):
        k.setdefault('R',r);k.setdefault('H',r); return s.el(cx,cy,r,r,color,wob,**k)
    def poly(s,p,color,rnd=0,wob=1,**k):
        a=s.mask(lambda d,z:d.polygon([(x*z,y*z) for x,y in p],fill=255),wob)
        if rnd: a=np.clip((nd.gaussian_filter(a,rnd*Z)-.5)*rnd*2+.5,0,1)
        return s.add(a,color,**k)
    def cap(s,x0,y0,x1,y1,r,color,wob=.8,r2=None,**k):
        r2=r2 or r
        def f(d,z):
            n=60
            for i in range(n+1):
                t=i/n;x=x0+(x1-x0)*t;y=y0+(y1-y0)*t;q=r+(r2-r)*t
                d.ellipse([(x-q)*z,(y-q)*z,(x+q)*z,(y+q)*z],fill=255)
        k.setdefault('R',r);k.setdefault('H',r); return s.add(s.mask(f,wob),color,**k)
    def text(s,t,x,y,size,color='ink',anchor='mm',wob=.5,R=3,H=3.2,**k):
        return s.add(s.mask(lambda d,z:d.text((x*z,y*z),t,font=ImageFont.truetype(FONT,size*z),fill=255,anchor=anchor),wob),color,R=R,H=H,mark=k.pop('mark',.45),**k)
    def eyes(s,cx,cy,r,look=(.25,.1),gap=1.75,lid=0,lidc='red'):
        for i in(-1,1):
            x=cx+i*r*gap/2; s.ball(x,cy,r,'white',wob=.2,mark=.25,H=r*.7,gloss=.4,smooth=r*.4)
        for i in(-1,1):
            x=cx+i*r*gap/2; s.ball(x+look[0]*r,cy+look[1]*r,r*.46,'ink',wob=.1,mark=.1,H=r*.12,R=r*.2,gloss=1)
        if lid:
            for i in(-1,1):
                x=cx+i*r*gap/2
                s.add(s.mask(lambda d,z:d.chord([(x-r*1.12)*z,(cy-r*1.12)*z,(x+r*1.12)*z,(cy+r*1.12)*z],180-i*12,360-i*12,fill=255),.2),lidc,R=r*.35,H=r*.35,mark=.4)
    def head(s,cx,cy,q,color,aim=40,**k):
        a=math.radians(aim); s.cap(cx,cy-q*.35,cx+math.cos(a)*q*1.35,cy-q*.35-math.sin(a)*q*1.35,q*.2,color)
        s.cap(cx+math.cos(a)*q*1.3,cy-q*.35-math.sin(a)*q*1.3,cx+math.cos(a)*q*1.48,cy-q*.35-math.sin(a)*q*1.48,q*.27,'ink')
        s.el(cx,cy+q*.38,q*1.12,q*.6,color,R=q*.5,H=q*.4); s.el(cx,cy,q*.82,q*.8,color,R=q*.75,H=q*.55,smooth=q*.1)
        s.eyes(cx,cy-q*.12,q*.36,lidc=color,**k)
    def render(s,path,shadow=(6,7,6.5,.36),light=(-.5,-.62,.72)):
        H=nd.gaussian_filter(s.H,.55*Z*.6); gy,gx=np.gradient(H)
        n=np.dstack([-gx,-gy,np.ones_like(H)]); n/=np.linalg.norm(n,axis=2,keepdims=True)
        L=np.array(light);L=L/np.linalg.norm(L)
        # self shadow march
        sh=np.zeros(s.sh); st=1.5
        for i in range(1,int(26*Z/st)):
            dx,dy=L[0]*i*st,L[1]*i*st
            q=nd.shift(H,(-dy,-dx),order=1)
            sh=np.maximum(sh,np.clip((q-(H+L[2]*i*st))/(1.2*Z+i*.12),0,1))
        ao=np.clip((nd.gaussian_filter(H,7*Z)-H)/(9*Z),0,1)*.75+np.clip((nd.gaussian_filter(H,2.2*Z)-H)/(3*Z),0,1)*.6
        ao=1-np.clip(ao,0,.72)
        nl=np.clip(n@L,0,1); wrap=np.clip((n@L+.35)/1.35,0,1)
        dif=(nl*.55+wrap*.45)*(1-.78*sh)
        up=.5-.5*n[...,1]
        key=np.array([1.0,.93,.82])*1.12; amb=np.array([.40,.40,.45])
        hv=L+np.array([0,0,1]);hv/=np.linalg.norm(hv)
        nh=np.clip(n@hv,0,1); sp=(nh**18*.055+nh**90*s.G*.55)*(1-sh)
        rim=(1-n[...,2])**3*.10*np.clip(n[...,0]*.7+.3,0,1)
        c=s.C*(dif[...,None]*key+(ao*(.65+.5*up))[...,None]*amb*1.0)*(.55+.45*ao[...,None])+sp[...,None]+rim[...,None]*s.C*2
        c=np.clip(c,0,None); c=c/(1+.08*c); c=np.clip(c,0,1)**(1/2.2)
        a=s.A
        ox,oy,b,o=shadow
        g=nd.gaussian_filter(nd.shift(a,(oy*Z,ox*Z),order=1),b*Z)*o
        g=np.maximum(g,nd.gaussian_filter(nd.shift(a,(3*Z,2*Z),order=1),2.2*Z)*o*1.15)
        al=a+(1-a)*g
        sc=np.array([.22,.13,.09])
        rgb=(c*a[...,None]+sc*(g*(1-a))[...,None])/np.maximum(al,1e-4)[...,None]
        im=Image.fromarray((np.dstack([rgb,al]).clip(0,1)*255).round().astype(np.uint8),'RGBA')
        if path: im.save(path,optimize=True)
        return im
    def face(s,im):
        """Only the parts that keep their own colour when the piece is tinted."""
        a=np.asarray(im).copy(); a[...,3]=(a[...,3]*np.clip(s.fixed,0,1)).astype(np.uint8); return Image.fromarray(a)

def shell(s,k,x,y,r):
    if k=='pellet': s.ball(x,y,r*.72,'ink')
    if k=='lump': s.ball(x,y,r,'plum',wob=1.4); s.ball(x-r*.35,y-r*.3,r*.42,'plum',H=r*.2,smooth=2); s.ball(x+r*.4,y+r*.25,r*.36,'plum',H=r*.2,smooth=2)
    if k=='splitter':
        for dx,dy,q,c in((-.5,.42,.46,'yellow'),(.5,.48,.44,'orange'),(-.42,-.42,.42,'orange'),(.46,-.4,.47,'yellow'),(.02,.04,.5,'yellow')): s.ball(x+dx*r,y+dy*r,q*r,c)
    if k=='roller':
        s.ball(x,y,r*.95,'teal')
        for o in(-.38,.38): s.cap(x+r*o,y-r*.62,x+r*o,y+r*.62,r*.12,'cream',H=r*.1)
    if k=='digger':
        s.poly([(x-r*.7,y-r*.75),(x+r*.7,y-r*.75),(x+r*.12,y+r),(x-r*.12,y+r)],'slate',rnd=2,R=r*.6,H=r*.6)
        for i,o in enumerate((-.35,.08,.5)):
            w=r*(.62-.17*i); s.cap(x-w,y+r*(o-.1),x+w,y+r*(o+.08),r*.1,'cream',H=r*.12)
    if k=='mudpie':
        s.el(x,y+r*.42,r*1.1,r*.46,'cream',R=r*.3,H=r*.25); s.el(x,y+r*.12,r*.9,r*.62,'terra',R=r*.6,H=r*.5,smooth=3)
        for dx,dy in((-.35,-.05),(.15,-.22),(.4,.15),(-.05,.25)): s.ball(x+dx*r,y+dy*r,r*.11,'#7c3823',H=r*.08)
    if k=='claboom':
        s.cap(x+r*.45,y-r*.7,x+r*.75,y-r*1.12,r*.11,'cream'); s.ball(x+r*.8,y-r*1.2,r*.2,'yellow'); s.ball(x,y+r*.05,r,'red')
        s.eyes(x,y-r*.1,r*.3)
SHELLS=['pellet','lump','splitter','roller','digger','mudpie','claboom']
