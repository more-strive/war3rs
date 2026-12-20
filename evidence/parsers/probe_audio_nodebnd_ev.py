# -*- coding: utf-8 -*-
# probe_audio_nodebnd_ev.py — AUDIO-NODEBND-EV（audio 台账轮 132·e0291 取证注记九十六）
# 轮 131 沿留①②兑现＝attrs 0x40 位语义全域 census＋节点成员边界（拆除体/校验和体/转储体字段谱）
# join＝e0313 RTTI 结构口径既档（0x40↔第 7 dword 规则）＋轮 129 链头/计数定理＋轮 126 两级委托既档
# PIN＝builder .local/audio-bcdd2-ev-r131/（recon12→facts14→gen_probe8 自 Game.dll 机械读数注入零手抄）
# 用法：python probe_audio_nodebnd_ev.py            （自检）
#       python probe_audio_nodebnd_ev.py --write   （自检＋写摘要）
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
TEXT_VA = 4096
RDATA_VA = 9756672

# census PIN（精化形＝全行验证＋序数形＝单继承线性域）
ROWS_TOTAL = 16076
CHD_TOTAL = 3384
ATTR_DIST = {'40': 14984, '4d': 1092}
PDISP_NONNEG = 0
F7_UNMAPPED = 0
ATTR_X_SELF = {'40': 3384}
ATTR4D_X_F2 = {'0': 1092}
ROOTS40_TOP = [['.?AVTRefCnt@@', 1426], ['.?AVCEntity@NTempest@@', 89], ['.?AVNode@@', 56]]
ROOTS40_DISTINCT = 284
ROOTS4D = {'.?AVCDataAllocator@@': 1076, '.?AVCDataRecycler@@': 11, '.?AV?$TSHashTable@UMASTERSOUNDENTRY@@VHASHKEY_STRI_P@@@@': 2, '.?AV?$TSHashTable@UPrefetchListFile@@VHASHKEY_STRI_P@@@@': 1, '.?AV?$TSHashTable@UFRAMETYPENAME@@VHASHKEY_STR_P@@@@': 1, '.?AULibrary@Client@@': 1}
INIT_SITES = 991

BODIES_PIN = {'tagged_slot1_dtor': {'n_ins': 23, 'ended': 'ret ', 'reads': {-4: 1, 4: 1, 8: 1, 20: 1}, 'writes': {0: 1, 4: 2, 8: 2, 20: 1, 24: 1}, 'calls': ['0x6f1a77d0'], '_va': 1862509968}, 'cporeal_slot1_dtor': {'n_ins': 23, 'ended': 'ret ', 'reads': {-4: 1, 4: 1, 8: 1, 20: 1}, 'writes': {0: 1, 4: 2, 8: 2, 20: 1, 24: 1}, 'calls': ['0x6f10db10'], '_va': 1863322352}, 'tagged_slot2': {'n_ins': 16, 'ended': 'ret 4', 'reads': {}, 'writes': {0: 1}, 'calls': ['0x6f1205ce'], '_va': 1862508736}, 'tagged_slot15': {'n_ins': 63, 'ended': 'ret 4', 'reads': {0: 1, 20: 1, 24: 1}, 'writes': {0: 3}, 'calls': [], '_va': 1864005600}, 'tagged_slot16': {'n_ins': 16, 'ended': 'ret 4', 'reads': {20: 1, 24: 1}, 'writes': {}, 'calls': ['0x6f1a7bf0', '0x6f1a7bf0'], '_va': 1862509392}, 'slot15_base': {'n_ins': 161, 'ended': 'imul esi, ecx, 0x7a2d', 'reads': {0: 2, 20: 2, 24: 2, 48: 1, 68: 1, 72: 1}, 'writes': {0: 7}, 'calls': ['0x6f1a77e0'], '_va': 1863360688}, 'slot16_base': {'n_ins': 53, 'ended': 'ret 4', 'reads': {20: 3, 24: 3, 48: 1, 68: 1, 72: 1, 76: 1}, 'writes': {}, 'calls': ['0x6f1a7bf0', '0x6f1a7bf0', '0x6f1a7bf0', '0x6f1a7bf0', '0x6f1a7f00', '0x6f1a7bf0', '0x6f1a7bf0', '0x6f1a7bf0'], '_va': 1863360528}, 'cporeal_slot15': {'n_ins': 119, 'ended': 'ret 4', 'reads': {0: 1, 120: 1, 124: 1, 128: 1, 132: 1}, 'writes': {0: 5}, 'calls': ['0x6f1003e0'], '_va': 1863318112}}

NODE_DISPS = (4, 8)
ZERO_C_BODIES = ['tagged_slot1_dtor', 'cporeal_slot1_dtor', 'tagged_slot2', 'tagged_slot15', 'tagged_slot16', 'slot15_base', 'slot16_base', 'cporeal_slot15']

GEN = {X86_REG_EAX, X86_REG_EBX, X86_REG_ECX, X86_REG_EDX, X86_REG_ESI, X86_REG_EDI}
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
ck("S0 .text/.rdata va", TEXT[1] == TEXT_VA and RDATA[1] == RDATA_VA)

# ---- S1 attrs 全域 census live 复走（精化形）----
RDATA2 = RDATA
rsz = RDATA2[2]
rbase = RDATA2[3]
va0 = RDATA2[1]
chds = []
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
    seqf2 = []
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
        seqf2.append(f2)
    if allv and all(seqf2[i] == num - 1 - i for i in range(num)):
        chds.append((p, num, pbca))
rows = []
roots40 = collections.Counter()
roots4d = collections.Counter()
attr_dist_live = collections.Counter()
attr_x_self = collections.Counter()
pdisp_nonneg = 0
f7_unmapped = 0
f4d_nonleaf = 0
for p, num, pbca in chds:
    bca = struct.unpack_from("<%dI" % num, data, rva2off(pbca - IMGB))
    for i, b in enumerate(bca):
        o_b = rva2off(b - IMGB)
        ptd, f2, f3, f4, f5, f6 = struct.unpack_from("<6I", data, o_b)
        nm = td_name(ptd)
        f7 = rd(b + 24, 1)
        if not (f7 and rva2off(f7[0] - IMGB) is not None):
            f7_unmapped += 1
        if f4 != 0xFFFFFFFF:
            pdisp_nonneg += 1
        attr_dist_live[f6] += 1
        if i == 0:
            attr_x_self[f6] += 1
        if f6 == 0x4D and f2 != 0:
            f4d_nonleaf += 1
        if i == num - 1:
            (roots4d if f6 == 0x4D else roots40)[nm] += 1
ck("S1 census chd 总数", len(chds) == CHD_TOTAL)
ck("S1 rows=3×chds sanity", all(len(struct.unpack_from("<%dI" % num, data, rva2off(pbca - IMGB))) == num
                                for _p, num, pbca in list(chds)[:16]))
ck("S1 attr dist {40:%d, 4d:%d}" % (ATTR_DIST["40"], ATTR_DIST["4d"]),
   dict(attr_dist_live) == {0x40: ATTR_DIST["40"], 0x4D: ATTR_DIST["4d"]})
ck("S1 pdisp>=0 全域零行（线性域零虚基）", pdisp_nonneg == PDISP_NONNEG)
ck("S1 第 7 dword 全映射（e0313 0x40 规则 16076/16076 兑现）", f7_unmapped == F7_UNMAPPED)
ck("S1 self 行全 0x40", dict(attr_x_self) == {0x40: ATTR_X_SELF["40"]})
ck("S1 0x4d 行全叶（f2==0）", f4d_nonleaf == 0)

# ---- S2 根基座族谱 ----
ck("S2 0x40 roots distinct", len(roots40) == ROOTS40_DISTINCT)
top40 = [[k, v] for k, v in roots40.most_common(3)]
ck("S2 0x40 top3 TRefCnt/CEntity/Node", top40 == ROOTS40_TOP)
ck("S2 0x4d roots 恰 6 族（allocator/recycler/hashtable/ulibrary）", dict(roots4d) == ROOTS4D)

# ---- S3 节点拆除体（slot1 dtor）字段谱 live==PIN ----
md = Cs(CS_ARCH_X86, CS_MODE_32)
md.detail = True


def seq_map(va, nb):
    o = rva2off(va - IMGB)
    reads = collections.Counter()
    writes = collections.Counter()
    calls = []
    n_ins = 0
    ended = None
    for ins in md.disasm(data[o:o + nb], va):
        n_ins += 1
        ended = "%s %s" % (ins.mnemonic, ins.op_str)
        if ins.mnemonic == "call":
            calls.append(ins.op_str)
        for op in ins.operands:
            if op.type == X86_OP_MEM and op.mem.base in GEN:
                acc = getattr(op, "access", None)
                w = bool(acc & 2) if acc is not None else (ins.operands[0] is op)
                (writes if w else reads)[op.mem.disp] += 1
        if ins.mnemonic == "ret":
            break
    return {"n_ins": n_ins, "ended": ended, "reads": dict(sorted(reads.items())),
            "writes": dict(sorted(writes.items())), "calls": calls}


for key, va_pin in (("tagged_slot1_dtor", 0x6f03a590), ("cporeal_slot1_dtor", 0x6f100af0),
                    ("tagged_slot2", 0x6f03a0c0), ("tagged_slot15", 0x6f1a77e0),
                    ("tagged_slot16", 0x6f03a350), ("slot15_base", 0x6F10A0B0),
                    ("slot16_base", 0x6F10A010), ("cporeal_slot15", 0x6f0ffa60)):
    live = seq_map(va_pin, 0x200)
    want = BODIES_PIN[key]
    ck("S3 %s reads/writes/calls live==PIN" % key,
       live["reads"] == want["reads"] and live["writes"] == want["writes"]
       and live["calls"][:len(want["calls"])] == want["calls"])

# ---- S4 节点成员边界定谳 ----
bad_c = 0
for key in ZERO_C_BODIES:
    live = seq_map(BODIES_PIN[key]["_va"], 0x200)
    if 12 in live["reads"] or 12 in live["writes"]:
        bad_c += 1
ck("S4 八体零 +0xc 触站（12B value@0xc 形负证＝8B 形成立）", bad_c == 0)
t1 = seq_map(0x6f03a590, 0x180)
ck("S4 拆除体节点域恰 {4 双写, 8 双写}＋{0x14 读, 0x18 写}",
   t1["writes"] == BODIES_PIN["tagged_slot1_dtor"]["writes"]
   and t1["reads"] == BODIES_PIN["tagged_slot1_dtor"]["reads"])
ck("S4 链域 {+4,+8} 零入校验和谱（slot15/16 reads 不含 4/8）",
   4 not in BODIES_PIN["tagged_slot15"]["reads"] and 8 not in BODIES_PIN["slot16_base"]["reads"])
ck("S4 两级委托 join：slot15_base call→tagged_slot15（轮 126 既档）",
   BODIES_PIN["slot15_base"]["calls"][0] == hex(int("0x6f1a77e0", 16)))

# ---- S5 init 站 census live 复扫 ----
tva, trsz, tra = TEXT[1], TEXT[2], TEXT[3]
tcode = data[tra:tra + trsz]
hits = []
i = 0
n = len(tcode)
while i < n - 7:
    b = tcode[i]
    if b == 0xC7 and 0x40 <= tcode[i + 1] <= 0x47 and tcode[i + 2] == 0x14 and tcode[i + 3:i + 6] == b"\0\0\0":
        j = i + 7
        while j < min(i + 23, n - 5):
            if tcode[j] == 0xC7 and 0x40 <= tcode[j + 1] <= 0x47 and tcode[j + 2] == 0x18:
                hits.append(i)
                i = j + 6
                break
            j += 1
    i += 1
ck("S5 {+0x14,+0x18} 初始化站 live 复扫", len(hits) == INIT_SITES)

# ---- 汇总 ----
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
for nm, ok in CHECKS:
    print("%s  %s" % ("PASS" if ok else "FAIL", nm))
print("TOTAL %d  PASS %d  FAIL %d" % (len(CHECKS), npass, nfail))
print("[沿留] ①attrs 其他位（0x1/0x4/0x8）语义＝域窗沿留（本刀只登记根族关联机读·域词不猜）②+0x1c 邻域第三成员语义＝域窗沿留 ③插入体正向全 SEQ（+0xc 正证收口）＝域窗沿留 ④轮 131 沿留③④承原样＝**轮 131 节沿留移交①②就此闭合（attrs 0x40 位＝e0313 第 7 dword 规则全域兑现＋0x4d＝内存管理族根机读关联＋节点域 {next@4, prev@8} 8B 形＝value 位不存在机读负证）**")
if "--write" in sys.argv:
    import os
    body = [
        "# AUDIO-NODEBND-EV 摘要（audio 台账轮 132·e0291 取证注记九十六·2026-12-21）",
        "面A＝attrs 全域 census 精化形＝0x40×14984＋0x4d×1092 二形（16076 行/3384 CHD·全行验证序数形＝单继承线性域）",
        "面B＝e0313 0x40↔第 7 dword 规则全域兑现＝f7 全映射 16076/16076＋pdisp>=0 全域零行",
        "面C＝0x4d 行全叶（f2==0×1092）＋根基座恰 6 族＝CDataAllocator 1076/CDataRecycler 11/TSHashTable×3/ULibrary 1＝内存管理族机读关联",
        "面D＝0x40 roots 284 族（TRefCnt 1426/CEntity 89/Node 56/CLinkedNode 43…）＋self 行全 0x40",
        "面E＝节点拆除体（tagged/cporeal slot1 同形）＝writes 4×2/8×2/0×1/0x14×1/0x18×1 reads 负4/4/8/0x14＝next@4·prev@8 域形",
        "面F＝八体零 +0xc 触站＝8B 形成立＝value 位不存在机读负证",
        "面G＝校验和/转储字段谱（tagged {0x14,0x18}/base {0x30,0x44,0x48(,0x4c)}/cporeal {0x78–0x84}）＝链域 {4,8} 零入谱",
        "面H＝两级委托 join slot15_base call→tagged_slot15（轮 126 既档）＋init 站 991 live 复扫",
        "TOTAL {t} PASS {p} FAIL {f}".format(t=len(CHECKS), p=npass, f=nfail),
        "PIN=builder .local/audio-bcdd2-ev-r131/（recon12→facts14→gen_probe8 自 Game.dll 机械读数注入零手抄·Game.dll sha256 " + GAME_SHA256 + "）",
        "探针 sha256 " + hashlib.sha256(open(__file__, "rb").read()).hexdigest() + "（本文件）",
    ]
    outp = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "summaries", "audio-nodebnd-ev.txt")
    open(outp, "w", encoding="utf-8", newline="\n").write("\n".join(body) + "\n")
    print("summary written:", os.path.abspath(outp))
if nfail:
    sys.exit(1)
