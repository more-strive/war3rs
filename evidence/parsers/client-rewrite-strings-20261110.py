import re, struct, pathlib
p=pathlib.Path(r'D:/code/GameCode/war3rs/testdata/WarcraftIIIFrozenThrone/Game.dll')
b=p.read_bytes(); pe=struct.unpack_from('<I',b,0x3c)[0]; n=struct.unpack_from('<H',b,pe+6)[0]; opt=pe+24; base=struct.unpack_from('<I',b,opt+28)[0]; st=opt+struct.unpack_from('<H',b,pe+20)[0]; secs=[]
for i in range(n):
 o=st+i*40; vs,va,rs,ro=struct.unpack_from('<IIII',b,o+8); secs.append((ro,rs,base+va))
def addr(o):
 for ro,rs,va in secs:
  if ro<=o<ro+rs:return hex(va+o-ro)
 return hex(o)
pat=re.compile(rb'FilterMode|AddAlpha|Additive|Modulate|ReplaceableId|CTexture\.cpp|CLayer\.cpp|MainMenu|SinglePlayer|Campaign|TextureWrap|WrapWidth|WrapHeight',re.I)
for m in re.finditer(rb'[\x20-\x7e]{4,}\x00',b):
 s=m.group()[:-1]
 if len(s)<200 and pat.search(s): print(addr(m.start()),s.decode())
