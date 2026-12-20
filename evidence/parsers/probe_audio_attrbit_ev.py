# -*- coding: utf-8 -*-
# probe_audio_attrbit_ev.py — AUDIO-ATTRBIT-EV（audio 台账轮 134·e0291 取证注记九十九）
# 轮 133 沿留①②兑现＝attrs 位名机读定谳（raw 三形根分区＋0x49＝TRefCnt MI 链形）＋双计数器业务区分
# join＝e0313 口径既档＋轮 132/133 census 既档（骨架引用零重证）
# PIN＝builder .local/audio-bcdd2-ev-r131/（recon15/16→facts17/18→gen_probe10 自 Game.dll 机械读数注入零手抄）
# 用法：python probe_audio_attrbit_ev.py            （自检）
#       python probe_audio_attrbit_ev.py --write   （自检＋写摘要）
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

RAW_ROOT_FORMS = {'40': 284, '49': 1, '4d': 6}
BITFORMS = {'40': 19490, '4d': 2177, '49': 7}
POLY_X_FORM = {'40': {'col1': 225, 'col0': 59}, '49': {'col1': 1}, '4d': {'col0': 1, 'col1': 5}}
ROOTS49 = 7
ROOTS4D_NAMES = ['.?AULibrary@Client@@', '.?AV?$TSHashTable@UFRAMETYPENAME@@VHASHKEY_STR_P@@@@', '.?AV?$TSHashTable@UMASTERSOUNDENTRY@@VHASHKEY_STRI_P@@@@', '.?AV?$TSHashTable@UPrefetchListFile@@VHASHKEY_STRI_P@@@@', '.?AVCDataAllocator@@', '.?AVCDataRecycler@@']
COL_CENSUS = {'.?AVCDataAllocator@@': 0, '.?AVCDataRecycler@@': 1, '.?AV?$TSHashTable@UMASTERSOUNDENTRY@@VHASHKEY_STRI_P@@@@': 1, '.?AV?$TSHashTable@UPrefetchListFile@@VHASHKEY_STRI_P@@@@': 1, '.?AV?$TSHashTable@UFRAMETYPENAME@@VHASHKEY_STR_P@@@@': 1, '.?AULibrary@Client@@': 1, '.?AVTRefCnt@@': 1, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@': 0, '.?AVCPresence@NTempest@@': 1}
READER_CLS = {'only1c_read': 1234, 'only1c_write': 11, 'only18_read': 11}
BOTH_SITES = 463
DELTA_TOTAL = 0
INC_DEC_PIN = {}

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


def rd(va, n=1):
    o = rva2off(va - IMGB)
    return list(struct.unpack_from("<%dI" % n, data, o)) if o is not None else None


def td_name(td_va):
    o = rva2off(td_va + 8 - IMGB)
    return data[o:data.index(b"\0", o)].decode("latin-1") if o is not None else None


# ---- S0 基线 ----
ck("S0 game sha256", hashlib.sha256(data).hexdigest() == GAME_SHA256)

# ---- S1 raw 全形根分区 live 复走（三形 284/1/6）----
rsz = RDATA[2]
rbase = RDATA[3]
va0 = RDATA[1]
root_forms_live = collections.defaultdict(set)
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
    lastnm = None
    lastf6 = None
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
        lastnm = nm
        lastf6 = f6
    if allv:
        root_forms_live[lastf6].add(lastnm)
forms_live = {hex(k): len(v) for k, v in root_forms_live.items()}
ck("S1 raw 三形根分区 40×284/49×1/4d×6", {int(k, 16): v for k, v in forms_live.items()} == {int(k, 16): v for k, v in RAW_ROOT_FORMS.items()})
ck("S1 0x49 唯一根＝TRefCnt", list(root_forms_live[0x49]) == [".?AVTRefCnt@@"])
r4d_live = sorted(root_forms_live[0x4D])
ck("S2 0x4d 六根族 live==PIN", r4d_live == ROOTS4D_NAMES)

# ---- S3 0x49 链＝TRefCnt 根 MI 形（CHD attr=1×7）----
n49 = 0
ca49 = set()
selfs49 = []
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
    first = None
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
        if first is None:
            first = nm
        lastf6 = f6
    if allv and lastf6 == 0x49:
        n49 += 1
        ca49.add(rd(va0 + (p - rbase) + IMGB + 4, 1)[0])
        selfs49.append(first)
ck("S3 0x49 链恰 7", n49 == ROOTS49)
ck("S3 0x49 链 CHD attr 全 1（MI 形）", ca49 == {1})
ck("S3 0x49 链 self 含 CSimpleFadeTimer/CUpperButtonBar/CHeroBar",
   {".?AVCSimpleFadeTimer@@", ".?AVCUpperButtonBar@@", ".?AVCHeroBar@@"} <= set(selfs49))

# ---- S4 COL 多态性交叉 live 复走 ----
td_found = collections.Counter()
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
    td_found[nm] += 1
bad = [k for k, v in COL_CENSUS.items() if td_found.get(k, 0) != v]
ck("S4 COL census 9 类 live==PIN（CDataAllocator 0／CLinkedNode 0）", not bad)

# ---- S5 双计数器读者分类 live 复扫（delta 全域零）----
GEN = {X86_REG_EAX, X86_REG_EBX, X86_REG_ECX, X86_REG_EDX, X86_REG_ESI, X86_REG_EDI}
md = Cs(CS_ARCH_X86, CS_MODE_32)
md.detail = True
tva, trsz, tra = TEXT[1], TEXT[2], TEXT[3]
tcode = data[tra:tra + trsz]
cls = collections.Counter()
both = 0
delta = 0
n = len(tcode)
i = 0
while i < n - 2:
    b = tcode[i]
    if b == 0x8B and 0x40 <= tcode[i + 1] <= 0x47 and tcode[i + 2] == 0x1C:
        site = i
        i += 3
    elif b == 0x8B and 0x80 <= tcode[i + 1] <= 0x87 and tcode[i + 2:i + 6] == b"\x1c\x00\x00\x00":
        site = i
        i += 6
    else:
        i += 1
        continue
    start = max(0, site - 0x40)
    r18 = r1c = w18 = w1c = 0
    has_sub = False
    for ins in md.disasm(tcode[start:site + 0x60], tva + start):
        if ins.mnemonic == "sub" and "0x1c" in ins.op_str and "0x18" in ins.op_str:
            has_sub = True
        for op in ins.operands:
            if op.type == X86_OP_MEM and op.mem.base in GEN:
                acc = getattr(op, "access", None)
                w = bool(acc & 2) if acc is not None else (ins.operands[0] is op)
                if op.mem.disp == 0x18:
                    w18 += 1 if w else 0
                    r18 += 0 if w else 1
                elif op.mem.disp == 0x1C:
                    w1c += 1 if w else 0
                    r1c += 0 if w else 1
    if r1c and r18:
        both += 1
        if has_sub:
            delta += 1
    if r1c and not r18 and not w1c:
        cls["only1c_read"] += 1
    if r18 and not r1c:
        cls["only18_read"] += 1
    if w1c and not r1c:
        cls["only1c_write"] += 1
ck("S5 读者分类 live==PIN（only1c_read/only18_read/only1c_write）",
   dict(cls) == {k: v for k, v in READER_CLS.items() if k in cls or v == cls.get(k, 0)} and
   cls.get("only1c_read") == READER_CLS.get("only1c_read") and
   cls.get("only18_read") == READER_CLS.get("only18_read") and
   cls.get("only1c_write") == READER_CLS.get("only1c_write"))
ck("S5 双读站 live==PIN", both == BOTH_SITES)
ck("S5 delta 计算（sub 0x1c/0x18 同体）全域零站", delta == DELTA_TOTAL == 0)

# ---- S6 双计数器对偶 join（push inc 双写／unlink dec 单写）----
md2 = Cs(CS_ARCH_X86, CS_MODE_32)


def body_has(va, preds):
    o = rva2off(va - IMGB)
    hits = {}
    for ins in md2.disasm(data[o:o + 0x80], va):
        for k, (m_, sub_) in preds.items():
            if ins.mnemonic == m_ and sub_ in ins.op_str:
                hits[k] = True
        if ins.mnemonic == "ret":
            break
    return hits


push = body_has(0x6F0FD690, {"inc18": ("inc", "+ 0x18]"), "inc1c": ("inc", "+ 0x1c]")})
ul = body_has(0x6F03A590, {"dec18": ("dec", "+ 0x18]"), "inc18": ("inc", "+ 0x18]"), "inc1c": ("inc", "+ 0x1c]")})
ck("S6 push 体 inc0x18+inc0x1c／unlink dec0x18 零 inc（join 轮 133）",
   push == {"inc18": True, "inc1c": True} and ul == {"dec18": True})

# ---- 汇总 ----
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
for nm, ok in CHECKS:
    print("%s  %s" % ("PASS" if ok else "FAIL", nm))
print("TOTAL %d  PASS %d  FAIL %d" % (len(CHECKS), npass, nfail))
print("[沿留] ①位名 0x1/0x4/0x8 官方语义＝不可机器判读（无字符串/符号承载·负证如实登记）＝域窗沿留 ②双计数器业务名（占用/累计）＝域窗沿留（机读形已定谳：0x18 inc/dec 对偶＝占用形・0x1c 仅 inc 无 dec 无 delta 消费＝单调形）③轮 133 余项承原样＝**轮 133 节沿留移交①②就此闭合（attrs 三形根分区＋0x49＝TRefCnt MI 链形＋0x04 位＝线性/MI 关联＋双计数器占用/单调形定谳·落档不落码）**")
if "--write" in sys.argv:
    import os
    body = [
        "# AUDIO-ATTRBIT-EV 摘要（audio 台账轮 134·e0291 取证注记九十九·2026-12-21）",
        "面A＝attrs raw 三形根分区＝0x40×284／0x49×1（TRefCnt 唯一根）／0x4d×6（allocator 族）",
        "面B＝0x49 链恰 7 全 CHD attr=1（MI 形）＝0x04 位与线性/MI 关联机读；self 含 CSimpleFadeTimer/CUpperButtonBar/CHeroBar",
        "面C＝COL 多态性交叉 live==PIN（CDataAllocator 0／CLinkedNode 0／其余 1）",
        "面D＝双计数器读者分类 live==PIN（only1c_read 1234/only18_read 11/only1c_write 11）＋双读站 463＋delta 全域零站",
        "面E＝双计数器对偶 join＝push inc0x18+inc0x1c／unlink dec0x18 零 inc（轮 133 既档）",
        "TOTAL {t} PASS {p} FAIL {f}".format(t=len(CHECKS), p=npass, f=nfail),
        "PIN=builder .local/audio-bcdd2-ev-r131/（recon15/16→facts17/18→gen_probe10 自 Game.dll 机械读数注入零手抄·Game.dll sha256 " + GAME_SHA256 + "）",
        "探针 sha256 " + hashlib.sha256(open(__file__, "rb").read()).hexdigest() + "（本文件）",
    ]
    outp = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "summaries", "audio-attrbit-ev.txt")
    open(outp, "w", encoding="utf-8", newline='\n').write('\n'.join(body) + '\n')
    print("summary written:", os.path.abspath(outp))
if nfail:
    sys.exit(1)
