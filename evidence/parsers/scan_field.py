"""扫 .text 中写 [reg+disp32]=0xE8 的指令（即对象字段 +0xE8 的写入点）。

  mov  r/m32, r32   -> 89 <modrm> disp32      modrm 的 mod=10 且 rm 任意, reg=源
  mov  r/m32, imm32 -> C7 <modrm> disp32 imm32
用法：python scan_field.py [disp_hex]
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
    secs.append((name, vaddr, vsize, raddr, rsize))

text = secs[0]
sva, va0, ra0, size = text[1], text[1], text[3], text[4]
data = blob[ra0:ra0 + size]

DISP = int(sys.argv[1], 16) if len(sys.argv) > 1 else 0xE8
disp = struct.pack("<I", DISP)

hits = []
for i in range(len(data) - 6):
    op = data[i]
    if op not in (0x89, 0xC7):
        continue
    m = data[i + 1]
    if (m & 0xC0) != 0x80:          # mod=10 -> disp32
        continue
    if data[i + 2:i + 6] != disp:
        continue
    hits.append((image_base + sva + i, op, m, len(hits)))

print("字段 +0x%X 的写入点：%d 处" % (DISP, len(hits)))
for va, op, m, _ in hits:
    kind = "mov [r], reg" if op == 0x89 else "mov [r], imm32"
    src = (m >> 3) & 7
    rm = m & 7
    extra = ""
    if op == 0xC7 and va + 6 + 4 <= image_base + sva + size:
        o = ra0 + (va - image_base - sva) + 6
        extra = "  imm=%d" % struct.unpack_from("<I", blob, o)[0]
    print("  %08x  %-14s reg=%d base=r%d%s" % (va, kind, src, rm, extra))
