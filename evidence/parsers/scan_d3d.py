"""本地扫 Game.dll 机器码，定位 D3D9 设备 vtable 调用点。

IDirect3DDevice9 x86 vtable 槽位（4 字节一步）：
  SetRenderState         = 56 -> 0x0E0
  SetTexture             = 64 -> 0x100
  SetTextureStageState   = 66 -> 0x108
  DrawIndexedPrimitive   = 81 -> 0x144
  SetTransform           = 44 -> 0x0B0
  SetVertexShaderConst   = 94 -> 0x178 (n/a, 固定管线)
调用编码：FF /2 modrm disp32，modrm 形如 90/91/92/93/96/97 (reg=2 -> FF 92)，即 FF 9x。

用法：python scan_d3d.py <dll> [--off 0xE0 ...]
"""
import struct
import sys
from collections import defaultdict

PATH = sys.argv[1] if len(sys.argv) > 1 else r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"

blob = open(PATH, "rb").read()

# --- PE 解析 ---
pe = struct.unpack_from("<I", blob, 0x3C)[0]
assert blob[pe:pe + 4] == b"PE\0\0"
nsec = struct.unpack_from("<H", blob, pe + 6)[0]
opt = pe + 24
magic = struct.unpack_from("<H", blob, opt)[0]
image_base = struct.unpack_from("<I", blob, opt + 28)[0]
sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]

secs = []
for i in range(nsec):
    off = sec_tab + i * 40
    name = blob[off:off + 8].rstrip(b"\0").decode("latin1")
    vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", blob, off + 8)
    secs.append((name, vaddr, vsize, raddr, rsize))
    print("%-8s va=%08x vsz=%07x ra=%08x rsz=%07x" % (name, image_base + vaddr, vsize, raddr, rsize))

# 只扫可执行段
text = [s for s in secs if s[0] == ".text"][0]
print("\n.text: %08x .. %08x (file %08x)" % (image_base + text[1], image_base + text[1] + text[2], text[3]))

SLOTS = {
    "SetRenderState": 0x0E0,
    "SetTexture": 0x100,
    "SetTextureStageState": 0x108,
    "DrawIndexedPrimitive": 0x144,
    "SetTransform": 0x0B0,
    "SetStreamSource": 0x154,
    "DrawPrimitive": 0x140,
}
want = SLOTS
if "--only" in sys.argv:
    want = {k: v for k, v in SLOTS.items() if k == sys.argv[sys.argv.index("--only") + 1]}

va0 = image_base + text[1]
ra0 = text[3]
size = text[4]
data = blob[ra0:ra0 + size]

hits = defaultdict(list)
for name, disp in want.items():
    # FF 90/91/92/93/96/97 <disp32>
    for modrm in (0x90, 0x91, 0x92, 0x93, 0x96, 0x97):
        pat = bytes([0xFF, modrm]) + struct.pack("<I", disp)
        start = 0
        while True:
            i = data.find(pat, start)
            if i < 0:
                break
            hits[name].append((va0 + i, modrm))
            start = i + 1

for name in want:
    lst = hits.get(name, [])
    print("\n=== %s (%d 处) ===" % (name, len(lst)))
    for a, m in lst[:200]:
        print("  %08x modrm=%02x" % (a, m))
