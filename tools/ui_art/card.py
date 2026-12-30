"""Cuts and prints corrugated cardboard, lit like the clay."""
from clay import *

KRAFT,FLOOR,PRINT='#c99c66','#a87c4a','#2b2624'
RED,DARK_RED,ORANGE,TEAL,PAPER='#d93a2b','#8f2417','#ee7a22','#2f9a86','#f3e8d4'
# Painted later, by the tint that the game gives a picture.
BODY='#e4e4e4'
FLUTE=9

class Card(Scene):
    def __init__(s,w,h,seed=1):
        super().__init__(w,h,seed); r=s.rng; y,x=np.mgrid[:s.sh[0],:s.sh[1]].astype(float); s.x,s.y=x/Z,y/Z
        def streaks(sy,sx): a=nd.gaussian_filter(r.standard_normal(s.sh),(sy,sx),mode='wrap'); return a/a.std()
        s.tone=.035*streaks(.5,5)+.03*streaks(9,30)+.022*np.cos(2*np.pi*s.x/FLUTE+.6*s.n1)+.02*r.standard_normal(s.sh)
        s.tone-=.16*(streaks(.7,2.4)>3.1)
        broad=.5*min(1,min(w,h)/100)**2  # a small piece is not wavy
        s.bump=.16*streaks(.6,6)+.22*np.cos(2*np.pi*s.x/FLUTE)+broad*streaks(24,24)
        s.dry=np.clip(streaks(1.0,9)*1.05-1.75,0,.8)*.6
    # shapes to cut out
    def cut(s,draw,wob=.3): return s.mask(draw,wob)
    def rect(s,x,y,w,h,r): return s.cut(lambda d,z:d.rounded_rectangle([x*z,y*z,(x+w)*z,(y+h)*z],r*z,fill=255))
    def oval(s,x,y,rx,ry): return s.cut(lambda d,z:d.ellipse([(x-rx)*z,(y-ry)*z,(x+rx)*z,(y+ry)*z],fill=255))
    def shape(s,points): return s.cut(lambda d,z:d.polygon([(x*z,y*z) for x,y in points],fill=255))
    def letters(s,t,x,y,size,anchor='mm'): return s.cut(lambda d,z:d.text((x*z,y*z),t,font=ImageFont.truetype(FONT,size*z),fill=255,anchor=anchor),0)
    def color(s,a,col):
        e=np.clip(a*1.6-.3,0,1)[...,None]; s.C=s.C*(1-e)+np.clip(lin(col)*(1+s.tone)[...,None],0,1.2)*e; s.A=np.maximum(s.A,e[...,0])
    def board(s,a,col=KRAFT,T=9,H=5):
        """Lays a piece on what is there already, with its front edge in sight."""
        inside=a>.5; level=np.max(np.where(inside,s.H,0)); edge=np.zeros(s.sh); seen=inside.copy()
        for k in range(1,int(T*Z)+1):
            low=np.zeros_like(seen); low[k:]=inside[:-k]; new=low&~seen; edge[new]=k/Z; seen|=low
        wave=T/2+(T/2-1.2)*np.sin(2*np.pi*s.x/FLUTE); light=(edge<1.3)|(edge>T-1.2)|(np.abs(edge-wave)<.85)
        paper,gap=('#b8b8b8','#6a6a6a') if col==BODY else('#c8a06c','#5d3f22')
        c=np.where(light[...,None],lin(paper),lin(gap)); on=edge>0
        s.C=np.where(on[...,None],c*(.92-.25*edge/max(T,1))[...,None],s.C); s.H=np.where(on,level+H*Z*.35,s.H); s.A=np.maximum(s.A,on)
        s.color(a,col)
        if col not in(KRAFT,BODY): e=(s.dry*inside)[...,None]; s.C=s.C*(1-e)+lin(KRAFT)*e
        d=nd.distance_transform_edt(np.pad(inside,1))[1:-1,1:-1]/Z; t=np.clip(d/.9,0,1)
        s.H=np.where(inside,level+np.sqrt(1-(1-t)**2)*H*Z+s.bump*(t>=1)*Z*.5,s.H)
        return a
    def hole(s,a,D=6):
        """Cuts through the top layer, down to the one below."""
        inside=a>.5; wall=np.zeros(s.sh); seen=~inside
        for k in range(1,int(4.5*Z)):
            low=np.zeros_like(seen); low[k:]=(~inside)[:-k]; new=low&~seen; wall[new]=k/Z; seen|=low
        s.color(a,FLOOR); wave=2.2+1.6*np.sin(2*np.pi*s.x/FLUTE)
        c=np.where((np.abs(wall-wave)<.6)[...,None],lin('#b98f5a'),lin('#4d331a')); s.C=np.where((wall>0)[...,None],c,s.C)
        s.H=np.where(inside,s.H-D*Z+s.bump*Z*.2,s.H)
        return a
    def worn(s): return np.clip(nd.gaussian_filter(s.rng.standard_normal(s.sh),1.1)*2.6+1.55,.55,1)*.97
    def stamp(s,a,col=PRINT): e=(a*s.worn())[...,None]; s.C=s.C*(1-e)+lin(col)*e
    def print(s,t,x,y,size,col=PRINT,anchor='lm'): s.stamp(s.letters(t,x,y,size,anchor),col)
    def ink(s,a):
        """Only a print, to be tinted and laid on any card."""
        v=np.full(s.sh,255.); return Image.fromarray(np.dstack([v,v,v,a*s.worn()*255]).round().astype(np.uint8),'RGBA')
    def paint(s,a,shadow):
        """Only a coat of paint for the piece `a`, to be tinted and laid over it."""
        kraft=s.C; s.C=np.clip(lin(BODY)*(1+.8*s.tone)[...,None],0,1.2); im=np.asarray(s.render(None,shadow)).copy(); s.C=kraft
        im[...,3]=(np.clip(a*1.6-.3,0,1)*(1-s.dry)*255).round(); return Image.fromarray(im)
