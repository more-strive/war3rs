# -*- coding: utf-8 -*-
# probe_audio_nodelst_ev.py — AUDIO-NODELST-EV（audio 台账轮 133·e0291 取证注记九十八）
# 轮 132 沿留①②③兑现＝attrs 其他位关联增补＋0x1c 双计数器定谳＋插入体/拆除体正向全 SEQ
# join＝e0313 口径既档＋轮 129 链头/计数定理＋轮 132 拆除体谱＋e0017/e0055 CDataAllocator 既档
# PIN＝builder .local/audio-bcdd2-ev-r131/（recon13/14→facts15/16→gen_probe9 自 Game.dll 机械读数注入零手抄）
# 用法：python probe_audio_nodelst_ev.py            （自检）
#       python probe_audio_nodelst_ev.py --write   （自检＋写摘要）
import collections
import hashlib
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
from capstone import Cs, CS_ARCH_X86, CS_MODE_32

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
IMGB = 0x6F000000
GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

F3_BY_ATTR = {'40': {'0': 2149, '4': 143}, '4d': {'0': 1092}}
COL_CENSUS = {'.?AVCDataAllocator@@': 0, '.?AVCDataRecycler@@': 1, '.?AV?$TSHashTable@UMASTERSOUNDENTRY@@VHASHKEY_STRI_P@@@@': 1, '.?AV?$TSHashTable@UPrefetchListFile@@VHASHKEY_STRI_P@@@@': 1, '.?AV?$TSHashTable@UFRAMETYPENAME@@VHASHKEY_STR_P@@@@': 1, '.?AULibrary@Client@@': 1, '.?AVTRefCnt@@': 1, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@': 0, '.?AVCPresence@NTempest@@': 1}
SEQS_PIN = {'push_6f0fd690': [['6f0fd690', 'push', 'ebp'], ['6f0fd691', 'mov', 'ebp, esp'], ['6f0fd693', 'push', 'ebx'], ['6f0fd694', 'push', 'esi'], ['6f0fd695', 'mov', 'esi, ecx'], ['6f0fd697', 'push', 'edi'], ['6f0fd698', 'mov', 'edi, dword ptr [esi + 0x14]'], ['6f0fd69b', 'test', 'edi, edi'], ['6f0fd69d', 'jne', '0x6f0fd6cb'], ['6f0fd69f', 'push', '-2'], ['6f0fd6a1', 'push', '0x6fb7ebcc'], ['6f0fd6a6', 'push', 'edi'], ['6f0fd6a7', 'call', '0x6f04d150'], ['6f0fd6ac', 'mov', 'edi, eax'], ['6f0fd6ae', 'lea', 'ebx, [edi + 4]'], ['6f0fd6b1', 'test', 'ebx, ebx'], ['6f0fd6b3', 'je', '0x6f0fd6d0'], ['6f0fd6b5', 'mov', 'ecx, ebx'], ['6f0fd6b7', 'call', '0x6f039c00'], ['6f0fd6bc', 'mov', 'dword ptr [ebx], 0x6f960cbc'], ['6f0fd6c2', 'mov', 'dword ptr [ebx + 0x50], 0'], ['6f0fd6c9', 'jmp', '0x6f0fd6d0'], ['6f0fd6cb', 'mov', 'eax, dword ptr [edi]'], ['6f0fd6cd', 'mov', 'dword ptr [esi + 0x14], eax'], ['6f0fd6d0', 'inc', 'dword ptr [esi + 0x18]'], ['6f0fd6d3', 'lea', 'eax, [edi + 4]'], ['6f0fd6d6', 'mov', 'ecx, dword ptr [ebp + 8]'], ['6f0fd6d9', 'mov', 'dword ptr [eax + 4], ecx'], ['6f0fd6dc', 'mov', 'ecx, dword ptr [ebp + 0xc]'], ['6f0fd6df', 'pop', 'edi'], ['6f0fd6e0', 'mov', 'dword ptr [eax + 0xc], 0x5e6c6973'], ['6f0fd6e7', 'mov', 'dword ptr [eax + 0x10], 0x6066636c'], ['6f0fd6ee', 'mov', 'dword ptr [eax + 8], ecx'], ['6f0fd6f1', 'inc', 'dword ptr [esi + 0x1c]'], ['6f0fd6f4', 'pop', 'esi'], ['6f0fd6f5', 'pop', 'ebx'], ['6f0fd6f6', 'pop', 'ebp'], ['6f0fd6f7', 'ret', '8']], 'push_6f0fd730': [['6f0fd730', 'push', 'ebp'], ['6f0fd731', 'mov', 'ebp, esp'], ['6f0fd733', 'push', 'ebx'], ['6f0fd734', 'push', 'esi'], ['6f0fd735', 'mov', 'esi, ecx'], ['6f0fd737', 'push', 'edi'], ['6f0fd738', 'mov', 'edi, dword ptr [esi + 0x14]'], ['6f0fd73b', 'test', 'edi, edi'], ['6f0fd73d', 'jne', '0x6f0fd76b'], ['6f0fd73f', 'push', '-2'], ['6f0fd741', 'push', '0x6fb7eb8c'], ['6f0fd746', 'push', 'edi'], ['6f0fd747', 'call', '0x6f04d150'], ['6f0fd74c', 'mov', 'edi, eax'], ['6f0fd74e', 'lea', 'ebx, [edi + 4]'], ['6f0fd751', 'test', 'ebx, ebx'], ['6f0fd753', 'je', '0x6f0fd770'], ['6f0fd755', 'mov', 'ecx, ebx'], ['6f0fd757', 'call', '0x6f0fc5c0'], ['6f0fd75c', 'mov', 'dword ptr [ebx], 0x6f960bac'], ['6f0fd762', 'mov', 'dword ptr [ebx + 0x78], 0'], ['6f0fd769', 'jmp', '0x6f0fd770'], ['6f0fd76b', 'mov', 'eax, dword ptr [edi]'], ['6f0fd76d', 'mov', 'dword ptr [esi + 0x14], eax'], ['6f0fd770', 'inc', 'dword ptr [esi + 0x18]'], ['6f0fd773', 'lea', 'eax, [edi + 4]'], ['6f0fd776', 'mov', 'ecx, dword ptr [ebp + 8]'], ['6f0fd779', 'mov', 'dword ptr [eax + 4], ecx'], ['6f0fd77c', 'mov', 'ecx, dword ptr [ebp + 0xc]'], ['6f0fd77f', 'pop', 'edi'], ['6f0fd780', 'mov', 'dword ptr [eax + 0xc], 0x5e70726f'], ['6f0fd787', 'mov', 'dword ptr [eax + 0x10], 0x60666c67'], ['6f0fd78e', 'mov', 'dword ptr [eax + 8], ecx'], ['6f0fd791', 'inc', 'dword ptr [esi + 0x1c]'], ['6f0fd794', 'pop', 'esi'], ['6f0fd795', 'pop', 'ebx'], ['6f0fd796', 'pop', 'ebp'], ['6f0fd797', 'ret', '8']], 'push_6f0fd700': [['6f0fd700', 'push', 'ebp'], ['6f0fd701', 'mov', 'ebp, esp'], ['6f0fd703', 'push', 'esi'], ['6f0fd704', 'push', '0'], ['6f0fd706', 'mov', 'esi, ecx'], ['6f0fd708', 'call', '0x6f1015b0'], ['6f0fd70d', 'mov', 'edx, dword ptr [ebp + 8]'], ['6f0fd710', 'mov', 'ecx, dword ptr [ebp + 0xc]'], ['6f0fd713', 'mov', 'dword ptr [eax + 0xc], 0x5e6d6f64'], ['6f0fd71a', 'mov', 'dword ptr [eax + 0x10], 0x6066706d'], ['6f0fd721', 'mov', 'dword ptr [eax + 4], edx'], ['6f0fd724', 'mov', 'dword ptr [eax + 8], ecx'], ['6f0fd727', 'inc', 'dword ptr [esi + 0x1c]'], ['6f0fd72a', 'pop', 'esi'], ['6f0fd72b', 'pop', 'ebp'], ['6f0fd72c', 'ret', '8']], 'push_6f0fd7a0': [['6f0fd7a0', 'push', 'ebp'], ['6f0fd7a1', 'mov', 'ebp, esp'], ['6f0fd7a3', 'push', 'esi'], ['6f0fd7a4', 'push', '0'], ['6f0fd7a6', 'mov', 'esi, ecx'], ['6f0fd7a8', 'call', '0x6f101690'], ['6f0fd7ad', 'mov', 'edx, dword ptr [ebp + 8]'], ['6f0fd7b0', 'mov', 'ecx, dword ptr [ebp + 0xc]'], ['6f0fd7b3', 'mov', 'dword ptr [eax + 0xc], 0x5e70726f'], ['6f0fd7ba', 'mov', 'dword ptr [eax + 0x10], 0x606c6e6b'], ['6f0fd7c1', 'mov', 'dword ptr [eax + 4], edx'], ['6f0fd7c4', 'mov', 'dword ptr [eax + 8], ecx'], ['6f0fd7c7', 'inc', 'dword ptr [esi + 0x1c]'], ['6f0fd7ca', 'pop', 'esi'], ['6f0fd7cb', 'pop', 'ebp'], ['6f0fd7cc', 'ret', '8']], 'twin_6f0fd64a': [['6f0fd64a', 'mov', 'eax, dword ptr [esi]'], ['6f0fd64c', 'mov', 'dword ptr [edi + 0x14], eax'], ['6f0fd64f', 'inc', 'dword ptr [edi + 0x18]'], ['6f0fd652', 'lea', 'eax, [esi + 4]'], ['6f0fd655', 'mov', 'ecx, dword ptr [ebp + 8]'], ['6f0fd658', 'mov', 'dword ptr [eax + 4], ecx'], ['6f0fd65b', 'mov', 'ecx, dword ptr [ebp + 0xc]'], ['6f0fd65e', 'mov', 'dword ptr [eax + 0xc], 0x6c5e7379'], ['6f0fd665', 'mov', 'dword ptr [eax + 0x10], 0x6c5e7379'], ['6f0fd66c', 'mov', 'dword ptr [eax + 8], ecx'], ['6f0fd66f', 'inc', 'dword ptr [edi + 0x1c]'], ['6f0fd672', 'mov', 'ecx, dword ptr [ebp - 0xc]'], ['6f0fd675', 'mov', 'dword ptr fs:[0], ecx'], ['6f0fd67c', 'pop', 'ecx'], ['6f0fd67d', 'pop', 'edi'], ['6f0fd67e', 'pop', 'esi'], ['6f0fd67f', 'mov', 'esp, ebp'], ['6f0fd681', 'pop', 'ebp'], ['6f0fd682', 'ret', '8']], 'unlink_6f03a590': [['6f03a590', 'push', 'esi'], ['6f03a591', 'push', 'edi'], ['6f03a592', 'mov', 'esi, ecx'], ['6f03a594', 'call', '0x6f1a77d0'], ['6f03a599', 'mov', 'ecx, dword ptr [esi + 4]'], ['6f03a59c', 'mov', 'edi, eax'], ['6f03a59e', 'mov', 'edx, dword ptr [esi + 8]'], ['6f03a5a1', 'test', 'ecx, ecx'], ['6f03a5a3', 'je', '0x6f03a5a8'], ['6f03a5a5', 'mov', 'dword ptr [ecx + 8], edx'], ['6f03a5a8', 'test', 'edx, edx'], ['6f03a5aa', 'je', '0x6f03a5af'], ['6f03a5ac', 'mov', 'dword ptr [edx + 4], ecx'], ['6f03a5af', 'mov', 'dword ptr [esi + 4], 0'], ['6f03a5b6', 'lea', 'ecx, [esi - 4]'], ['6f03a5b9', 'mov', 'dword ptr [esi + 8], 0'], ['6f03a5c0', 'mov', 'eax, dword ptr [edi + 0x14]'], ['6f03a5c3', 'mov', 'dword ptr [ecx], eax'], ['6f03a5c5', 'dec', 'dword ptr [edi + 0x18]'], ['6f03a5c8', 'mov', 'dword ptr [edi + 0x14], ecx'], ['6f03a5cb', 'pop', 'edi'], ['6f03a5cc', 'pop', 'esi'], ['6f03a5cd', 'ret', '']]}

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


def rva2off(rva):
    for nm, va, rsz, ra, vsz in secs:
        if va <= rva < va + max(rsz, vsz) and rva - va < rsz:
            return ra + (rva - va)
    return None


def td_name(td_va):
    o = rva2off(td_va + 8 - IMGB)
    return data[o:data.index(b"\0", o)].decode("latin-1") if o is not None else None


md = Cs(CS_ARCH_X86, CS_MODE_32)


def full_seq(va, nb):
    o = rva2off(va - IMGB)
    lines = []
    for ins in md.disasm(data[o:o + nb], va):
        lines.append(["%x" % ins.address, ins.mnemonic, ins.op_str])
        if ins.mnemonic == "ret":
            break
    return lines


# ---- S0 基线 ----
ck("S0 game sha256", hashlib.sha256(data).hexdigest() == GAME_SHA256)

# ---- S1 attrs 末行 f3 交叉 live 复走（census 精化形·只算末行）----
rsz = RDATA[2]
rbase = RDATA[3]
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
f3live = collections.defaultdict(collections.Counter)
for p, num, pbca in chds:
    bca = struct.unpack_from("<%dI" % num, data, rva2off(pbca - IMGB))
    b = bca[-1]
    o_b = rva2off(b - IMGB)
    ptd, f2, f3, f4, f5, f6 = struct.unpack_from("<6I", data, o_b)
    f3live[f6][f3] += 1
f3want = {int(k, 16): {int(f): c for f, c in v.items()} for k, v in F3_BY_ATTR.items()}
ck("S1 attrs 末行 f3 交叉 {40:0×2149+4×143, 4d:0×1092} live==PIN",
   {k: dict(v) for k, v in f3live.items()} == f3want)

# ---- S2 root 多态性 COL census live 复走 ----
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
ck("S2 root COL census 9 类 live==PIN（CDataAllocator 0＝非多态根）", not bad)

# ---- S3 插入体/拆除体正向全 SEQ live==PIN ----
badseq = []
WINS = {"push_6f0fd690": 0x70, "push_6f0fd730": 0x70, "push_6f0fd700": 0x30,
        "push_6f0fd7a0": 0x30, "twin_6f0fd64a": 0x40, "unlink_6f03a590": 0x40}
for key, va0 in (("push_6f0fd690", 0x6F0FD690), ("push_6f0fd730", 0x6F0FD730),
                 ("push_6f0fd700", 0x6F0FD700), ("push_6f0fd7a0", 0x6F0FD7A0),
                 ("twin_6f0fd64a", 0x6F0FD64A), ("unlink_6f03a590", 0x6F03A590)):
    live = full_seq(va0, WINS[key])
    if live != SEQS_PIN[key]:
        badseq.append(key)
ck("S3 六体全 SEQ 逐行 live==PIN（38/38/16/16/19/23 行）", not badseq)

# ---- S4 双计数器定谳（push inc 0x18+0x1c／unlink dec 0x18 零 0x1c）----
push = SEQS_PIN["push_6f0fd690"]
ul = SEQS_PIN["unlink_6f03a590"]
ck("S4 push 体 inc [x+0x18]＋inc [x+0x1c] 同步双计",
   any(m == "inc" and "+ 0x18]" in o for _, m, o in push)
   and any(m == "inc" and "+ 0x1c]" in o for _, m, o in push))
ck("S4 unlink 体 dec [x+0x18]＋零 0x1c 触站",
   any(m == "dec" and "+ 0x18]" in o for _, m, o in ul)
   and not any("0x1c" in o for _, m, o in ul))
ck("S4 push 体零 dec／unlink 体零 inc", not any(m == "dec" for _, m, o in push)
   and not any(m == "inc" for _, m, o in ul))

# ---- S5 freelist 头形式（拆除体 lea ecx,[esi-4]＋[ecx]=head＋head=ecx）----
ck("S5 拆除体 lea ecx, [esi - 4]（block 头指针）",
   any(m == "lea" and o == "ecx, [esi - 4]" for _, m, o in ul))
ck("S5 拆除体 [ecx]=旧头＋[edi+0x14]=block 头（freelist push）",
   any(m == "mov" and o == "dword ptr [ecx], eax" for _, m, o in ul)
   and any(m == "mov" and o == "dword ptr [edi + 0x14], ecx" for _, m, o in ul))
ck("S5 push 体 [edi] pop 头（freelist pop）",
   any(m == "mov" and o == "eax, dword ptr [edi]" for _, m, o in push))

# ---- S6 +0xc/+0x10 magic tag 正向写形（8B 节点形正向收口）----
ck("S6 push 体 payload +0xc/+0x10 tag 双写",
   any(m == "mov" and "+ 0xc], 0x" in o for _, m, o in push)
   and any(m == "mov" and "+ 0x10], 0x" in o for _, m, o in push))
ck("S6 拆除体节点链摘除 next.prev/prev.next 双修",
   any(m == "mov" and o == "dword ptr [ecx + 8], edx" for _, m, o in ul)
   and any(m == "mov" and o == "dword ptr [edx + 4], ecx" for _, m, o in ul))
ck("S6 拆除体节点清零 [esi+4]/[esi+8]＝0",
   any(m == "mov" and o == "dword ptr [esi + 4], 0" for _, m, o in ul)
   and any(m == "mov" and o == "dword ptr [esi + 8], 0" for _, m, o in ul))

# ---- 汇总 ----
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
for nm, ok in CHECKS:
    print("%s  %s" % ("PASS" if ok else "FAIL", nm))
print("TOTAL %d  PASS %d  FAIL %d" % (len(CHECKS), npass, nfail))
print("[沿留] ①attrs 位名（0x1/0x4/0x8）＝域窗沿留（族关联/f3 交叉/COL 多态性三关联机读已登记·域词不猜）②双计数器业务区分（live/push 总计）＝域窗沿留 ③轮 132 沿留余项承原样＝**轮 132 节沿留移交①②③就此闭合（attrs 根族＋多态性/f3 关联增补＋0x1c＝单调 push 计数器机读定谳＋插入体/拆除体正向全 SEQ＝+0xc 数据 tag 正证＝8B 节点形正负双闭）**")
if "--write" in sys.argv:
    import os
    body = [
        "# AUDIO-NODELST-EV 摘要（audio 台账轮 133·e0291 取证注记九十八·2026-12-21）",
        "面A＝attrs 末行 f3 交叉＝0x40 根 0×2149＋4×143／0x4d 根 0×1092（全 mdisp0 多态根形）",
        "面B＝root COL census＝CDataAllocator 0（非多态根）／CDataRecycler+TSHashTable×3+ULibrary+TRefCnt+CPresence 各 1／CLinkedNode 0（非多态基座）",
        "面C＝插入体族全 SEQ（0x6f0fd690/730/700/7a0＋孪生 64a）live==PIN＝freelist pop/push＋payload vptr＋+0xc/+0x10 tag 双写",
        "面D＝拆除体全 SEQ（0x6f03a590）＝链摘除 next.prev/prev.next 双修＋节点清零＋freelist push（lea ecx,[esi-4]）＋dec [0x18]",
        "面E＝双计数器定谳＝push inc 0x18+0x1c 同步／unlink dec 0x18 零 0x1c＝+0x18 live 计数·+0x1c 单调 push 计数器（tail 形排除）",
        "面F＝+0xc 数据 tag 正向写形＝8B 节点形正负双闭",
        "TOTAL {t} PASS {p} FAIL {f}".format(t=len(CHECKS), p=npass, f=nfail),
        "PIN=builder .local/audio-bcdd2-ev-r131/（recon13/14→facts15/16→gen_probe9 自 Game.dll 机械读数注入零手抄·Game.dll sha256 " + GAME_SHA256 + "）",
        "探针 sha256 " + hashlib.sha256(open(__file__, "rb").read()).hexdigest() + "（本文件）",
    ]
    outp = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "summaries", "audio-nodelst-ev.txt")
    open(outp, "w", encoding="utf-8", newline="\n").write("\n".join(body) + "\n")
    print("summary written:", os.path.abspath(outp))
if nfail:
    sys.exit(1)
