"""在 .text 里按 D3D9 渲染状态立即数指纹定位混合/深度状态设置点。

D3DRS:
  ZENABLE=7  ZWRITEENABLE=14  ALPHATESTENABLE=15  SRCBLEND=19  DESTBLEND=20
  CULLMODE=22  ZFUNC=23  ALPHAREF=24  ALPHAFUNC=25  ALPHABLENDENABLE=27
  LIGHTING=137  COLORVERTEX=68  TEXTUREFACTOR=60  FOGENABLE=28
push imm8 = 6A xx

用法：python scan_blend.py [窗口字节数]
"""
import struct
import sys

PATH = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
blob = open(PATH, "rb").read()
pe = struct.unpack_from("<I", blob, 0x3C)[0]
nsec = struct.unpack_from("<H", blob, pe + 6)[0]
opt = pe + 24
image_base = struct.unpack_from("<I", blob, opt + 28)[0]
sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]
secs = []
for i in range(nsec):
    off = sec_tab + i * 40
    name = blob[off:off + 8].rstrip(b"\0").decode("latin1")
    vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", blob, off + 8)
    secs.append((name, image_base + vaddr, vsize, raddr, rsize))

text = [s for s in secs if s[0] == ".text"][0]
va0, ra0, size = text[1], text[3], text[4]
data = blob[ra0:ra0 + size]

WIN = int(sys.argv[1]) if len(sys.argv) > 1 else 96

STATE = {
    0x07: "ZENABLE", 0x0E: "ZWRITEENABLE", 0x0F: "ALPHATESTENABLE",
    0x13: "SRCBLEND", 0x14: "DESTBLEND", 0x16: "CULLMODE", 0x17: "ZFUNC",
    0x18: "ALPHAREF", 0x19: "ALPHAFUNC", 0x1B: "ALPHABLENDENABLE",
    0x1C: "FOGENABLE", 0x1D: "SPECULARENABLE", 0x44: "COLORVERTEX",
    0x3C: "TEXTUREFACTOR", 0x89: "LIGHTING", 0x8B: "AMBIENT",
}


def pushes(lo, hi):
    """返回窗口内所有 push imm8 的 (偏移, 值)"""
    out = []
    for i in range(lo, hi):
        if data[i] == 0x6A and i + 1 < len(data):
            out.append((i, data[i + 1]))
    return out


# 先找 ALPHABLENDENABLE 的 push
cands = [i for i in range(len(data)) if data[i] == 0x6A and i + 1 < len(data) and data[i + 1] == 0x1B]
print("push 0x1B (ALPHABLENDENABLE) 命中 %d 处\n" % len(cands))

rows = []
for c in cands:
    lo, hi = max(0, c - WIN), min(len(data), c + WIN)
    ps = pushes(lo, hi)
    names = [(STATE[v] if v in STATE else hex(v)) for _, v in ps]
    score = sum(1 for _, v in ps if v in (0x13, 0x14))
    rows.append((score, va0 + c, names))

rows.sort(reverse=True)
for score, va, names in rows[:25]:
    print("%08x  blendpair=%d  %s" % (va, score, names))
