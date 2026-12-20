# -*- coding: utf-8 -*-
# probe_audio_bitform_ev.py — AUDIO-BITFORM-EV（audio 台账轮 135·e0291 取证注记一百零二）
# 轮 134 沿留①②兑现＝attrs 位形空间全域分解图（负证如实）＋双计数器 push/unlink 形全域站 census
# join＝e0313 口径既档＋轮 132/133/134 census 既档（骨架引用零重证）
# PIN＝builder .local/audio-bcdd2-ev-r131/（recon17→facts19→gen_probe11 自 Game.dll 机械读数注入零手抄）
# 用法：python probe_audio_bitform_ev.py            （自检）
#       python probe_audio_bitform_ev.py --write   （自检＋写摘要）
import collections
import hashlib
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
from capstone import Cs, CS_ARCH_X86, CS_MODE_32
from capstone.x86 import X86_OP_MEM, X86_REG_EAX, X86_REG_EBX, X86_REG_ECX, X86_REG_EDX, X86_REG_ESI, X86_REG_EDI

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
IMGB = 0x6F000000
GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

BITFORMS = {'40': 19490, '4d': 2177, '49': 7}
BITMAP = {'1': 2184, '4': 2177, '40': 21674, '8': 2184}
ROOTS_BY_FORM = {'40': 284, '49': 1, '4d': 6}
SELF49 = ".?AVTRefCnt@@"
SELF49_COLS = {'.?AVTRefCnt@@': 1}
INC1C_TOTAL = 40
DEC18_TOTAL = 121
PUSH_FORM = 24
UNLINK_FORM = 121
SELF_NAMES_49 = ['.?AVCBuffIndicator@@', '.?AVCHeroBar@@', '.?AVCHeroBarButton@@', '.?AVCInfoPanelGroup@@', '.?AVCPeonBar@@', '.?AVCSimpleFadeTimer@@', '.?AVCUpperButtonBar@@']

CHECKS = []


def ck(name, ok):
    CHECKS.append((name, bool(ok)))


data = open(DLL, "rb").read()
pe = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, pe + 6)[0]
opt = struct.unpack_from("<H", data, pe + 20)[0]
secs = []
for i in range(nsec):
    off = pe + 24 + opt + i * 40
    nm = data[off:off + 8].rstrip(b"\0").decode()
    vsz, va, rsz, ra = struct.unpack_from("<IIII", data, off + 8)
    secs.append((nm, va, rsz, ra, vsz))
RDATA = [s for s in secs if s[0] == ".rdata"][0]
TEXT = [s for s in secs if s[0] == ".text"][0]


def rva2off(rva):
    for nm, va, rsz, ra, vsz in secs:
        if va <= rva < va + max(rsz, vsz) and rva - va < rsz:
            return ra + (rva - va)
    return None


def td_name(td_va):
    o = rva2off(td_va + 8 - IMGB)
    return data[o:data.index(b"\0", o)].decode("latin-1") if o is not None else None


# ---- S0 基线 ----
ck("S0 game sha256", hashlib.sha256(data).hexdigest() == GAME_SHA256)

# ---- S1 位形全域分解图 live 复走（raw census）----
rsz = RDATA[2]
rbase = RDATA[3]
bitforms_live = collections.Counter()
roots_live = collections.defaultdict(set)
for off in range(0, rsz - 16, 4):
    p = rbase + off
    w0, w1, num, pbca = struct.unpack_from("<IIII", data, p)
    if w0 != 0 or w1 > 3:
        continue
    if not (1 <= num <= 400):
        continue
    o_bca = rva2off(pbca - IMGB)
    if o_bca is None:
        continue
    bca = struct.unpack_from("<%dI" % num, data, o_bca)
    allv = True
    lastf6 = None
    lastnm = None
    for b in bca:
        o_b = rva2off(b - IMGB)
        if o_b is None:
            allv = False
            break
        ptd, f2, f3, f4, f5, f6 = struct.unpack_from("<6I", data, o_b)
        nm = td_name(ptd)
        if not nm or not nm.startswith(".?A") or f5 != 0 or (f6 & 0x40) == 0:
            allv = False
            break
        bitforms_live["%x" % f6] += 1
        lastf6 = f6
        lastnm = nm
    if allv:
        roots_live[lastf6].add(lastnm)
ck("S1 bitforms live==PIN（40×19490/4d×2177/49×7）", dict(bitforms_live) == BITFORMS)
bitmap_live = collections.Counter()
for k, v in bitforms_live.items():
    val = int(k, 16)
    for bit in (0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80):
        if val & bit:
            bitmap_live["%x" % bit] += v
ck("S2 位级分解图 live==PIN（0x1×2184＝0x8×2184 恒对·0x4×2177⊂组·0x40×21674）",
   dict(bitmap_live) == BITMAP)
ck("S2 零位断言（0x2/0x10/0x20/0x80 全域零行）",
   all(bitmap_live.get("%x" % b, 0) == 0 for b in (0x02, 0x10, 0x20, 0x80)))
roots_live_n = {("%x" % k): len(v) for k, v in roots_live.items()}
ck("S3 roots_by_form live==PIN（40×284/49×1/4d×6）", roots_live_n == ROOTS_BY_FORM)
ck("S3 0x49 唯一根＝TRefCnt", roots_live.get(0x49) == {SELF49})

# ---- S4 0x49 selfs COL 多态性 live==PIN ----
td_cols = collections.Counter()
for off in range(0, rsz - 20, 4):
    p = rbase + off
    sig, coloff, cdoff, ptd, pchd = struct.unpack_from("<5I", data, p)
    if sig != 0:
        continue
    nm = td_name(ptd)
    if not nm or not nm.startswith(".?A"):
        continue
    o_chd = rva2off(pchd - IMGB)
    if o_chd is None:
        continue
    w0, w1, num2, pbca2 = struct.unpack_from("<4I", data, o_chd)
    if w0 != 0 or not (1 <= num2 <= 400):
        continue
    td_cols[nm] += 1
ck("S4 TRefCnt COL 1（多态根）", td_cols.get(SELF49, 0) == SELF49_COLS[SELF49])

# ---- S5 push/unlink 形全域站 census live 复扫 ----
GEN = {X86_REG_EAX, X86_REG_EBX, X86_REG_ECX, X86_REG_EDX, X86_REG_ESI, X86_REG_EDI}
md = Cs(CS_ARCH_X86, CS_MODE_32)
md.detail = True
tva, trsz, tra = TEXT[1], TEXT[2], TEXT[3]
tcode = data[tra:tra + trsz]
n = len(tcode)
inc1c = []
dec18 = []
i = 0
while i < n - 2:
    b = tcode[i]
    if b == 0xFF and 0x40 <= tcode[i + 1] <= 0x47 and tcode[i + 2] == 0x1C:
        inc1c.append(i)
        i += 3
        continue
    if b == 0xFF and 0x48 <= tcode[i + 1] <= 0x4F and tcode[i + 2] == 0x18:
        dec18.append(i)
        i += 3
        continue
    i += 1


def win_counts(site, back=0x40, fwd=0x40):
    start = max(0, site - back)
    chunk = tcode[start:site + fwd]
    inc18 = 0
    inc1c = 0
    dec18 = 0
    for ins in md.disasm(chunk, tva + start):
        if ins.mnemonic == "inc":
            for op in ins.operands:
                if op.type == X86_OP_MEM and op.mem.base in GEN:
                    if op.mem.disp == 0x18:
                        inc18 += 1
                    elif op.mem.disp == 0x1C:
                        inc1c += 1
        elif ins.mnemonic == "dec":
            for op in ins.operands:
                if op.type == X86_OP_MEM and op.mem.base in GEN:
                    if op.mem.disp == 0x18:
                        dec18 += 1
    return inc18, inc1c, dec18


push_form_live = []
unlink_form_live = []
for s in inc1c:
    i18, i1c, d18 = win_counts(s)
    if i18:
        push_form_live.append(s)
for s in dec18:
    i18, i1c, d18 = win_counts(s)
    if not i1c:
        unlink_form_live.append(s)
ck("S5 inc[+0x1c] 站 live==PIN", len(inc1c) == INC1C_TOTAL)
ck("S5 dec[+0x18] 站 live==PIN", len(dec18) == DEC18_TOTAL)
ck("S5 push 形（inc1c∧inc18）live==PIN", len(push_form_live) == PUSH_FORM)
ck("S5 unlink 形（dec18∧零 1c）live==PIN", len(unlink_form_live) == UNLINK_FORM)

# ---- S6 对偶样本 join（轮 133 既档体 inc/dec 助记符）----
def body_flags(va):
    o = rva2off(va - IMGB)
    f = set()
    for ins in md.disasm(data[o:o + 0x80], va):
        if ins.mnemonic in ("inc", "dec"):
            for op in ins.operands:
                if op.type == X86_OP_MEM and op.mem.base in GEN:
                    f.add((ins.mnemonic, op.mem.disp))
        if ins.mnemonic == "ret":
            break
    return f


pflags = body_flags(0x6F0FD690)
uflags = body_flags(0x6F03A590)
ck("S6 push 样本 0x6f0fd690＝inc0x18＋inc0x1c", ("inc", 0x18) in pflags and ("inc", 0x1C) in pflags)
ck("S6 unlink 样本 0x6f03a590＝dec0x18 零 inc", ("dec", 0x18) in uflags and ("inc", 0x1C) not in uflags)

# ---- 汇总 ----
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
for nm, ok in CHECKS:
    print("%s  %s" % ("PASS" if ok else "FAIL", nm))
print("TOTAL %d  PASS %d  FAIL %d" % (len(CHECKS), npass, nfail))
print("[沿留] ①位名官方语义＝域窗沿留（位形空间全域分解图已实锤：0x1+0x8 恒对×2184＋0x4 组内×2177＋零位 0x2/0x10/0x20/0x80＝负证形式化收口）②双计数器业务名＝域窗沿留（push 形 24 站/unlink 形 121 站全域 census 实锤）③轮 134 余项承原样＝**轮 134 节沿留移交①②就此闭合（attrs 位形空间全域分解图＋push/unlink 形全域站 census＝机制规模机读·落档不落码）**")
if "--write" in sys.argv:
    import os
    body = [
        "# AUDIO-BITFORM-EV 摘要（audio 台账轮 135·e0291 取证注记一百零二·2026-12-21）",
        "面A＝位形全域分解图＝0x40×19490／0x4d×2177／0x49×7＝位级 0x1×2184＝0x8×2184 恒对＋0x4×2177⊂组＋零位 0x2/0x10/0x20/0x80",
        "面B＝roots_by_form live==PIN（40×284/49×1＝TRefCnt/4d×6）＋TRefCnt COL 1 多态根",
        "面C＝push/unlink 形全域站 census＝inc1c 40/dec18 121/push 形 24/unlink 形 121 live==PIN",
        "面D＝对偶样本 join＝push 0x6f0fd690 inc0x18+inc0x1c／unlink 0x6f03a590 dec0x18 零 inc（轮 133 既档）",
        "TOTAL {t} PASS {p} FAIL {f}".format(t=len(CHECKS), p=npass, f=nfail),
        "PIN=builder .local/audio-bcdd2-ev-r131/（recon17→facts19→gen_probe11 自 Game.dll 机械读数注入零手抄·Game.dll sha256 " + GAME_SHA256 + "）",
        "探针 sha256 " + hashlib.sha256(open(__file__, "rb").read()).hexdigest() + "（本文件）",
    ]
    outp = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "summaries", "audio-bitform-ev.txt")
    open(outp, "w", encoding="utf-8", newline='\n').write('\n'.join(body) + '\n')
    print("summary written:", os.path.abspath(outp))
if nfail:
    sys.exit(1)
