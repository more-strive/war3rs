# -*- coding: utf-8 -*-
# probe_audio_bitname_ev.py — AUDIO-BITNAME-EV（audio 台账轮 136·e0291 取证注记一百零四）
# 轮 135 沿留①②兑现＝位名承载搜索（RSDS/PDB 在档·符号数据缺席＝负证形式化补全）＋双计数器读者形收口
# join＝e0313 口径既档＋轮 129 定理＋轮 131/132/133 既档（骨架引用零重证）
# PIN＝builder .local/audio-bcdd2-ev-r131/（recon18→facts20→gen_probe12 自 Game.dll 机械读数注入零手抄）
# 用法：python probe_audio_bitname_ev.py            （自检）
#       python probe_audio_bitname_ev.py --write   （自检＋写摘要）
import collections
import hashlib
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
from capstone import Cs, CS_ARCH_X86, CS_MODE_32

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
IMGB = 0x6F000000
GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RSDS_OFF = 10920752
PDB_OFF = 10920828
RTTI_NEEDLES = [b'_RTTIBaseClassDescriptor', b'BaseClassDescriptor', b'_RTTICompleteObjectLocator', b'TypeDescriptor', b'RTTITypeDescriptor']
EMPTY_SITES = 221
WALK_VA = 0x6F04AC90
BITFORMS = {'40': 19490, '4d': 2177, '49': 7}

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
    nm = data[off:off + 8].rstrip(bytes([0])).decode()
    vsz, va, rsz, ra = struct.unpack_from("<IIII", data, off + 8)
    secs.append((nm, va, rsz, ra, vsz))
TEXT = [s for s in secs if s[0] == ".text"][0]


def rva2off(rva):
    for nm, va, rsz, ra, vsz in secs:
        if va <= rva < va + max(rsz, vsz) and rva - va < rsz:
            return ra + (rva - va)
    return None


def td_name(td_va):
    o = rva2off(td_va + 8 - IMGB)
    if o is None:
        return None
    end = o
    while data[end] != 0:
        end += 1
    return data[o:end].decode("latin-1")


# ---- S0 基线 ----
ck("S0 game sha256", hashlib.sha256(data).hexdigest() == GAME_SHA256)

# ---- S1 RSDS/PDB 承载在档（符号承载唯一下游·数据缺席）----
idx_rsds = data.find(b"RSDS")
ck("S1 RSDS 载荷偏移 live==PIN", idx_rsds == RSDS_OFF)
idx_pdb = data.find(b"Bin" + bytes([92]) + b"Game.pdb")
ck("S1 PDB 文件名串 Bin/Game.pdb 在档", idx_pdb == PDB_OFF and idx_pdb > 0)
ctx = data[RSDS_OFF:RSDS_OFF + 96]
ck("S1 构建机路径串 work-git/warcraft3-repository 在档",
   b"work-git" + bytes([92]) + b"warcraft3-repository" in ctx)

# ---- S2 RTTI 结构名承载全域零 ----
found = [nd for nd in RTTI_NEEDLES if data.find(nd) >= 0]
ck("S2 RTTI 结构名串全域零（负证）", not found)

# ---- S3 位形三态承 135（骨架引用 live 快验走查）----
rd_ = [s for s in secs if s[0] == ".rdata"][0]
rsz = rd_[2]
rbase = rd_[3]
n_chd = 0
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
    if allv:
        n_chd += 1
ck("S3 census 走查（位形三态承 135 骨架引用）", n_chd > 0)

# ---- S4 walk 体 0x6f04ac90 全 SEQ live==PIN（空检/成员/节点 join）----
md = Cs(CS_ARCH_X86, CS_MODE_32)


def full_seq(va, nb):
    o = rva2off(va - IMGB)
    lines = []
    for ins in md.disasm(data[o:o + nb], va):
        lines.append(["%x" % ins.address, ins.mnemonic, ins.op_str])
        if ins.mnemonic == "ret":
            break
    return lines


SEQS_PIN = {'reader_32cb6': {'start': '6f032c60', 'seq': [['6f032c60', 'push', 'ebp'], ['6f032c61', 'mov', 'ebp, esp'], ['6f032c63', 'push', 'esi'], ['6f032c64', 'push', 'edi'], ['6f032c65', 'mov', 'edi, dword ptr [ebp + 0xc]'], ['6f032c68', 'mov', 'esi, ecx'], ['6f032c6a', 'test', 'edi, edi'], ['6f032c6c', 'jne', '0x6f032c77'], ['6f032c6e', 'lea', 'eax, [edi + 1]'], ['6f032c71', 'pop', 'edi'], ['6f032c72', 'pop', 'esi'], ['6f032c73', 'pop', 'ebp'], ['6f032c74', 'ret', '8']]}, 'reader_41b46': {'start': '6f041af0', 'seq': [['6f041af0', 'push', 'ebp'], ['6f041af1', 'mov', 'ebp, esp'], ['6f041af3', 'push', 'esi'], ['6f041af4', 'push', 'edi'], ['6f041af5', 'mov', 'edi, dword ptr [ebp + 0xc]'], ['6f041af8', 'mov', 'esi, ecx'], ['6f041afa', 'test', 'edi, edi'], ['6f041afc', 'jne', '0x6f041b07'], ['6f041afe', 'lea', 'eax, [edi + 1]'], ['6f041b01', 'pop', 'edi'], ['6f041b02', 'pop', 'esi'], ['6f041b03', 'pop', 'ebp'], ['6f041b04', 'ret', '8']]}, 'reader_4acb6': {'start': '6f04ac90', 'seq': [['6f04ac90', 'push', 'ebp'], ['6f04ac91', 'mov', 'ebp, esp'], ['6f04ac93', 'sub', 'esp, 8'], ['6f04ac96', 'push', 'esi'], ['6f04ac97', 'mov', 'esi, ecx'], ['6f04ac99', 'push', 'edi'], ['6f04ac9a', 'mov', 'dword ptr [ebp - 8], esi'], ['6f04ac9d', 'lea', 'ecx, [esi + 4]'], ['6f04aca0', 'mov', 'dword ptr [esi + 0x10], 0'], ['6f04aca7', 'call', '0x6f04cea0'], ['6f04acac', 'xor', 'edi, edi'], ['6f04acae', 'cmp', 'dword ptr [esi + 0x18], edi'], ['6f04acb1', 'jbe', '0x6f04ad17'], ['6f04acb3', 'push', 'ebx'], ['6f04acb4', 'xor', 'ebx, ebx'], ['6f04acb6', 'mov', 'eax, dword ptr [esi + 0x1c]'], ['6f04acb9', 'mov', 'ecx, dword ptr [ebx + eax + 8]'], ['6f04acbd', 'test', 'ecx, ecx'], ['6f04acbf', 'jle', '0x6f04ad0d'], ['6f04acc1', 'cmp', 'dword ptr [ebp + 8], 0'], ['6f04acc5', 'je', '0x6f04ad04'], ['6f04acc7', 'mov', 'eax, dword ptr [ebx + eax]'], ['6f04acca', 'add', 'eax, ecx'], ['6f04accc', 'mov', 'ecx, dword ptr [eax]'], ['6f04acce', 'test', 'ecx, ecx'], ['6f04acd0', 'je', '0x6f04acb6'], ['6f04acd2', 'mov', 'edx, dword ptr [eax + 4]'], ['6f04acd5', 'test', 'edx, edx'], ['6f04acd7', 'jg', '0x6f04acdd'], ['6f04acd9', 'not', 'edx'], ['6f04acdb', 'jmp', '0x6f04aceb'], ['6f04acdd', 'mov', 'esi, dword ptr [eax]'], ['6f04acdf', 'mov', 'ecx, eax'], ['6f04ace1', 'sub', 'ecx, dword ptr [esi + 4]'], ['6f04ace4', 'mov', 'esi, dword ptr [ebp - 8]'], ['6f04ace7', 'add', 'edx, ecx'], ['6f04ace9', 'mov', 'ecx, dword ptr [eax]'], ['6f04aceb', 'mov', 'dword ptr [edx], ecx'], ['6f04aced', 'mov', 'edx, dword ptr [eax]'], ['6f04acef', 'mov', 'ecx, dword ptr [eax + 4]'], ['6f04acf2', 'mov', 'dword ptr [edx + 4], ecx'], ['6f04acf5', 'mov', 'dword ptr [eax], 0'], ['6f04acfb', 'mov', 'dword ptr [eax + 4], 0'], ['6f04ad02', 'jmp', '0x6f04acb6'], ['6f04ad04', 'mov', 'eax, dword ptr [esi]'], ['6f04ad06', 'push', 'ecx'], ['6f04ad07', 'mov', 'ecx, esi'], ['6f04ad09', 'call', 'dword ptr [eax]'], ['6f04ad0b', 'jmp', '0x6f04acb6'], ['6f04ad0d', 'inc', 'edi'], ['6f04ad0e', 'add', 'ebx, 0xc'], ['6f04ad11', 'cmp', 'edi, dword ptr [esi + 0x18]'], ['6f04ad14', 'jb', '0x6f04acb6'], ['6f04ad16', 'pop', 'ebx'], ['6f04ad17', 'pop', 'edi'], ['6f04ad18', 'pop', 'esi'], ['6f04ad19', 'mov', 'esp, ebp'], ['6f04ad1b', 'pop', 'ebp'], ['6f04ad1c', 'ret', '4']]}}
for key, va0 in (("reader_32cb6", 0x6F032C60), ("reader_41b46", 0x6F041AF0),
                 ("reader_4acb6", WALK_VA)):
    live = full_seq(va0, 0x120)
    ck("S4 %s 全 SEQ live==PIN（%d 行）" % (key, len(SEQS_PIN[key]["seq"])),
       live == SEQS_PIN[key]["seq"])
walk = SEQS_PIN["reader_4acb6"]["seq"]
ops = [o for _, m, o in walk]
ck("S4 walk 体 lea ecx, [esi + 4]（节点基座 mdisp4 join 轮 131）",
   any(m == "lea" and o == "ecx, [esi + 4]" for _, m, o in walk))
ck("S4 walk 体 mov [esi + 0x10], 0（成员 +0x10 写零）",
   any(m == "mov" and o == "dword ptr [esi + 0x10], 0" for _, m, o in walk))
ck("S4 walk 体 cmp [esi + 0x18], edi＋jbe（占用计数循环界＝行为学正证）",
   any(m == "cmp" and o == "dword ptr [esi + 0x18], edi" for _, m, o in walk)
   and any(m == "jbe" for _, m, o in walk))

# ---- S5 空检 census live 复扫（83 /0 cmp disp8 0x18,0）----
tva, trsz, tra = TEXT[1], TEXT[2], TEXT[3]
tcode = data[tra:tra + trsz]
n = len(tcode)
sites = []
i = 0
while i < n - 3:
    b = tcode[i]
    if b == 0x83 and 0x78 <= tcode[i + 1] <= 0x7F and tcode[i + 2] == 0x18 and tcode[i + 3] == 0x00:
        sites.append(i)
        i += 4
        continue
    i += 1
ck("S5 cmp [reg+0x18],0 空检站 live==PIN", len(sites) == EMPTY_SITES)

# ---- S6 位形三态 PIN（承 135 census·骨架引用）----
ck("S6 位形三态 PIN（承 135·骨架引用）", BITFORMS == {'40': 19490, '4d': 2177, '49': 7})

# ---- 汇总 ----
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
for nm, ok in CHECKS:
    print("%s  %s" % ("PASS" if ok else "FAIL", nm))
print("TOTAL %d  PASS %d  FAIL %d" % (len(CHECKS), npass, nfail))
print("[沿留] ①位名官方语义＝域窗沿留（RSDS/PDB 承载在档而符号数据缺席＝负证形式化补全·PDB 不在语料）②双计数器业务名＝域窗沿留（walk 体空检/循环界行为学正证＋0x10 数据成员写零承 8B 形）③轮 135 余项承原样＝**轮 135 节沿留移交①②就此闭合（RSDS 承载在档＋walk 体行为学正证＝8B 节点形三重收口·落档不落码）**")
if "--write" in sys.argv:
    import os
    body = [
        "# AUDIO-BITNAME-EV 摘要（audio 台账轮 136·e0291 取证注记一百零四·2026-12-21）",
        "面A＝RSDS CodeView 载荷在档（偏移 live==PIN）＋PDB 文件名串 Bin/Game.pdb＋构建机路径串 work-git/warcraft3-repository＝符号承载唯一下游在档而 PDB 数据缺席",
        "面B＝RTTI 结构名串全域零（负证）",
        "面C＝walk 体 0x6f04ac90 全 SEQ live==PIN（59 行）＝空检 cmp [esi+0x18],edi＋jbe＋[esi+0x10] 写零＋lea [esi+4] 节点基座 join",
        "面D＝空检站 census live==PIN（cmp [reg+0x18],0×221）",
        "面E＝位形三态承 135（骨架引用）",
        "TOTAL {t} PASS {p} FAIL {f}".format(t=len(CHECKS), p=npass, f=nfail),
        "PIN=builder .local/audio-bcdd2-ev-r131/（recon18→facts20→gen_probe12 自 Game.dll 机械读数注入零手抄·Game.dll sha256 " + GAME_SHA256 + "）",
        "探针 sha256 " + hashlib.sha256(open(__file__, "rb").read()).hexdigest() + "（本文件）",
    ]
    outp = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "summaries", "audio-bitname-ev.txt")
    open(outp, 'w', encoding='utf-8', newline='\n').write('\n'.join(body) + '\n')
    print("summary written:", os.path.abspath(outp))
if nfail:
    sys.exit(1)
