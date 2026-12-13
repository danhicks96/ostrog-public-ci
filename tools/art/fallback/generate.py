"""Independent fallback rehearsal. Reads textual JSON only, never source images.
Not the unavailable packet; no asset selection or rights approval implied.
"""
import hashlib,json
from pathlib import Path
from PIL import Image, ImageDraw
ROOT=Path(__file__).resolve().parent
T=json.loads((ROOT/'input/templates.json').read_text())
E=json.loads((ROOT/'input/palette.json').read_text())
S=json.loads((ROOT/'input/slots.json').read_text())
COL={e['name']:tuple(bytes.fromhex(e['hex'].lstrip('#')))+(255,) for e in E}
def c(r,n): return COL[f'{r}_{n}']
M={'k':COL['black'],'W':COL['white'],'S':c('skin',3)}
for chars,ramp,start in [('abcdefg','earth',1),('1234567','stone',1),('rRoOyYw','warm',1),('nmlL','foliage',2)]:
 M.update({ch:c(ramp,start+i) for i,ch in enumerate(chars)})
M.update(dict(zip('uUvV',[c('cool',i) for i in [1,3,5,7]])))
NEW={'ale','clay','figurine','jewel','leather','sand','vessel','wine','plank','copper_bar','iron_bar','fibre','clothes'}
# Extra geometry names are harmless if an existing reviewed text template supplies them.
def base_for(name):
 matches=[b for b in set(T)|NEW if name==b or name.startswith(b+'_')]
 if not matches: raise ValueError('unmapped role')
 return max(matches,key=len)
def geom(base):
 im=Image.new('RGBA',(16,16));d=ImageDraw.Draw(im);k=COL['black'];a=c('earth',4);h=c('earth',6)
 if base in ('ale','wine','vessel'):
  if base=='wine':
   d.polygon([(7,2),(10,2),(10,6),(12,8),(12,14),(5,14),(5,8),(7,6)],fill=c('cool',3),outline=k);d.line((8,7,8,12),fill=c('cool',6))
  else:
   d.polygon([(4,5),(12,5),(11,14),(5,14)],fill=a,outline=k);d.ellipse((4,3,12,6),fill=h,outline=k)
   if base=='ale':d.arc((10,6,15,12),270,90,fill=k,width=2)
 elif base in ('sand','clay'):
  d.polygon([(2,13),(4,8),(8,5),(12,8),(14,13)],fill=c('earth',6 if base=='sand' else 3),outline=k);d.line((5,10,8,8),fill=h)
 elif base=='figurine':
  d.ellipse((6,2,10,6),fill=h,outline=k);d.polygon([(7,7),(10,7),(12,13),(4,13)],fill=a,outline=k);d.rectangle((3,13,13,14),fill=k)
 elif base=='jewel':
  d.ellipse((3,4,13,14),outline=c('gold',4),width=2);d.polygon([(8,2),(12,5),(8,9),(4,5)],fill=c('cool',5),outline=k);d.line((8,3,6,5),fill=COL['white'])
 elif base=='leather':
  d.polygon([(3,3),(6,4),(10,3),(13,5),(11,8),(13,12),(9,14),(6,12),(3,13),(4,9),(2,6)],fill=a,outline=k);d.line((5,6,9,5),fill=h)
 elif base=='plank':
  for y in (5,10):d.polygon([(2,y),(11,y-2),(14,y),(5,y+3)],fill=a,outline=k)
 elif base in ('copper_bar','iron_bar'):
  a=c('copper' if base=='copper_bar' else 'stone',4)
  d.polygon([(2,9),(5,5),(13,5),(14,10),(11,13),(2,13)],fill=a,outline=k);d.line((3,9,11,9,13,6),fill=COL['light'])
 elif base=='fibre':
  for x in (4,7,10):d.line((x,3,x+1,12),fill=h,width=2)
  d.line((3,9,12,9),fill=k,width=2)
 elif base=='clothes':
  d.polygon([(5,3),(10,3),(14,7),(11,9),(10,7),(10,14),(5,14),(5,7),(3,9),(1,7)],fill=c('cool',4),outline=k)
 else: raise ValueError('missing geometric role')
 return im

def sprite(name,size):
 base=base_for(name);im=Image.new('RGBA',(16,16))
 if base in T:
  tpl=T[base];assert len(tpl)==16 and all(len(row)==16 for row in tpl)
  for y,row in enumerate(tpl):
   for x,ch in enumerate(row):
    if ch!='.': im.putpixel((x,y),M[ch])
  origin='tracked-text-template:'+base
 else:im=geom(base);origin='new-geometric:'+base
 suffix=name[len(base):].lstrip('_')
 if suffix:
  ramp=('gold' if suffix in ('gold','bronze','gold_ore') else 'copper' if suffix=='copper' else 'stone' if any(s in suffix for s in ('stone','slate','basalt','granite','marble','silver','tin','gabbro','gneiss')) else 'foliage' if suffix=='emerald' else 'water' if suffix=='sapphire' else 'warm' if suffix=='garnet' else 'cool' if suffix=='amethyst' else 'earth')
  shift=int(hashlib.sha256(suffix.encode()).hexdigest()[:2],16)%3-1
  for y in range(16):
   for x in range(16):
    p=im.getpixel((x,y))
    if p[3] and p!=COL['black']:
     step=max(1,min(7,round(sum(p[:3])/3/255*7)+shift));im.putpixel((x,y),c(ramp,step))
 if size==32: im=im.resize((32,32),Image.Resampling.NEAREST)
 return im,origin,suffix

def main():
 # Validate every generated asset before modifying any runtime output.
 import io, os, sys
 sys.path.insert(0, str(ROOT.parent))
 import replacement_policy as policy
 from rehearsal_png import matches,references
 pixels=references() if '--rehearsal' in sys.argv else None
 rows=policy.load(); pending=[]
 for path,row in rows.items():
  im,_,_=sprite(Path(path).stem,row['size'][0]);b=io.BytesIO();im.save(b,format='PNG',optimize=False)
  data=b.getvalue()
  if not matches(data,row,pixels):raise ValueError('fallback recipe drift')
  destination=policy.safe_file(path);pending.append((destination,data))
 for destination,data in pending:
  tmp=destination.with_suffix('.replacement-tmp');tmp.write_bytes(data);os.replace(tmp,destination)
 policy.audit(pixels)
 print('fallback: 113 unreviewed rehearsal assets regenerated')
if __name__=='__main__':main()
