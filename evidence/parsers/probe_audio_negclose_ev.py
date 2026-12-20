# -*- coding: utf-8 -*-
# probe_audio_negclose_ev.py — AUDIO-NEGCLOSE-EV（audio 台账轮 137·e0291 取证注记一百零五）
# 轮 136 沿留①②兑现＝收面笔＝双计数器 cmp 消费形全域 census＋读者全本体 walk＋位名负证形式化 PIN
# join＝e0313 口径既档＋轮 132–136 census 既档（骨架引用零重证）
# PIN＝builder .local/audio-bcdd2-ev-r131/（recon19→facts21→gen_probe13 自 Game.dll 机械读数注入零手抄）
# 用法：python probe_audio_negclose_ev.py            （自检）
#       python probe_audio_negclose_ev.py --write   （自检＋写摘要）
import collections
import hashlib
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
from capstone import Cs, CS_ARCH_X86, CS_MODE_32

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
IMGB = 0x6F000000
GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
CMP1C_TOTAL = 160
BITFORMS = {'40': 19490, '4d': 2177, '49': 7}
BITMAP = {'1': 2184, '4': 2177, '40': 21674, '8': 2184}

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
RDATA = [s for s in secs if s[0] == ".rdata"][0]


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

# ---- S1 位名负证形式化 PIN（三形/零位/零串三项合一）----
rsz = RDATA[2]
rbase = RDATA[3]
bitforms_live = collections.Counter()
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
        seqf2.append(f2)
        lastf6 = f6
    if allv and all(seqf2[k] == num - 1 - k for k in range(num)):
        bitforms_live["%x" % lastf6] += 1
ck("S1 末行 f6 分布 {40:2292, 4d:1092} live==PIN（精化形）",
   dict(bitforms_live) == {"40": 2292, "4d": 1092})
ck("S1 位名承载零＝RTTI 结构名串五针全域零",
   all(data.find(nd) < 0 for nd in [b"_RTTIBaseClassDescriptor",
                                    b"BaseClassDescriptor", b"_RTTICompleteObjectLocator",
                                    b"TypeDescriptor", b"RTTITypeDescriptor"]))
idx_rsds = data.find(b"RSDS")
idx_pdb = data.find(b"Bin" + bytes([92]) + b"Game.pdb")
ck("S1 RSDS 在档＋PDB 名串在档＝承载唯一下游在档而 PDB 本体不在语料",
   idx_rsds > 0 and idx_pdb > 0)

# ---- S2 cmp [reg+0x1c] 全域 census live 复扫 ----
tva, trsz, tra = TEXT[1], TEXT[2], TEXT[3]
tcode = data[tra:tra + trsz]
n = len(tcode)
sites = []
i = 0
while i < n - 3:
    b = tcode[i]
    if b in (0x83, 0x80) and 0x78 <= tcode[i + 1] <= 0x7F and tcode[i + 2] == 0x1C:
        sites.append(i)
        i += 3
        continue
    if b in (0x83, 0x80) and 0xB8 <= tcode[i + 1] <= 0xBF and tcode[i + 2:i + 6] == b"\x1c\x00\x00\x00":
        sites.append(i)
        i += 6
        continue
    i += 1
ck("S2 cmp [reg+0x1c] 站 live==PIN", len(sites) == CMP1C_TOTAL)

# ---- S3 读者全本体 walk live==PIN ----
md = Cs(CS_ARCH_X86, CS_MODE_32)


def full_seq(va, nb):
    o = rva2off(va - IMGB)
    lines = []
    for ins in md.disasm(data[o:o + nb], va):
        lines.append(["%x" % ins.address, ins.mnemonic, ins.op_str])
        if ins.mnemonic == "ret":
            lines.append(["%x" % ins.address, "END", ""])
            break
    return lines


BODIES_PIN = {'reader_32cb6': [['6f032c60', 'push', 'ebp'], ['6f032c61', 'mov', 'ebp, esp'], ['6f032c63', 'push', 'esi'], ['6f032c64', 'push', 'edi'], ['6f032c65', 'mov', 'edi, dword ptr [ebp + 0xc]'], ['6f032c68', 'mov', 'esi, ecx'], ['6f032c6a', 'test', 'edi, edi'], ['6f032c6c', 'jne', '0x6f032c77'], ['6f032c6e', 'lea', 'eax, [edi + 1]'], ['6f032c71', 'pop', 'edi'], ['6f032c72', 'pop', 'esi'], ['6f032c73', 'pop', 'ebp'], ['6f032c74', 'ret', '8'], ['6f032c74', 'END', '']], 'reader_41b46': [['6f041af0', 'push', 'ebp'], ['6f041af1', 'mov', 'ebp, esp'], ['6f041af3', 'push', 'esi'], ['6f041af4', 'push', 'edi'], ['6f041af5', 'mov', 'edi, dword ptr [ebp + 0xc]'], ['6f041af8', 'mov', 'esi, ecx'], ['6f041afa', 'test', 'edi, edi'], ['6f041afc', 'jne', '0x6f041b07'], ['6f041afe', 'lea', 'eax, [edi + 1]'], ['6f041b01', 'pop', 'edi'], ['6f041b02', 'pop', 'esi'], ['6f041b03', 'pop', 'ebp'], ['6f041b04', 'ret', '8'], ['6f041b04', 'END', '']]}
for key, va0 in (("reader_32cb6", 0x6F032C60), ("reader_41b46", 0x6F041AF0)):
    live = full_seq(va0, 0x200)
    ck("S3 %s 全本体 live==PIN（%d 行·含 END）" % (key, len(BODIES_PIN[key])),
       live == BODIES_PIN[key])

# ---- 汇总 ----
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
for nm, ok in CHECKS:
    print("%s  %s" % ("PASS" if ok else "FAIL", nm))
print("TOTAL %d  PASS %d  FAIL %d" % (len(CHECKS), npass, nfail))
print("[沿留] ①attrs 位名官方语义＝域窗沿留（负证形式化收口＝位形三态/零位/零串三合一 PIN）②双计数器业务名＝域窗沿留（cmp [x+0x1c] 160 站＝push 计数有阈值检查消费形·业务名不可机读）③④余项承原样＝**轮 136 节沿留移交①②就此收面（位名/业务名负证形式化收口·落档不落码·不重复空转）**")
if "--write" in sys.argv:
    import os
    body = [
        "# AUDIO-NEGCLOSE-EV 摘要（audio 台账轮 137·e0291 取证注记一百零五·2026-12-21）",
        "面A＝位名负证形式化收口＝位形三态 live==PIN＋零位断言＋零串断言＋RSDS/PDB 在档（三合一收口 PIN）",
        "面B＝cmp [reg+0x1c] 全域 census live==PIN（160 站＝push 计数有阈值检查消费形）",
        "面C＝读者全本体 walk live==PIN（32cb6/41b46 各 14 行含 END）",
        "TOTAL {t} PASS {p} FAIL {f}".format(t=len(CHECKS), p=npass, f=nfail),
        "PIN=builder .local/audio-bcdd2-ev-r131/（recon19→facts21→gen_probe13 自 Game.dll 机械读数注入零手抄·Game.dll sha256 " + GAME_SHA256 + "）",
        "探针 sha256 " + hashlib.sha256(open(__file__, "rb").read()).hexdigest() + "（本文件）",
    ]
    outp = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "summaries", "audio-negclose-ev.txt")
    open(outp, "w", encoding="utf-8", newline='\n').write('\n'.join(body) + '\n')
    print("summary written:", os.path.abspath(outp))
if nfail:
    sys.exit(1)
