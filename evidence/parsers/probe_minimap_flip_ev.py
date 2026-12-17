# -*- coding: utf-8 -*-
"""probe_minimap_flip_ev.py -- E-0333 R480 取证窗（MINIMAP-FLIP-EV）：
R469 沿留②「CMinimap 祖先链翻转位（+0xc bit3）状态与走查翻译域」余面闭合：
E1 写方归属张力解（FUN_6f0a3c20 ctor 体界裁定＝0x6f0a3c90 体内站·EV64/EV65
   「独立微体/静态孤儿」＝体中点伪函数勘正候选）；
E2 走查读侧 FUN_6f0996e0 bit3 门全支复钉（e0313 §D 既档 join）；
E3 vt 槽定谳与 slot48 getter（vt-only 承载：E8/E9 零·dword 唯一=vt 槽）；
E4 写方全编码形普查（EV56 只查 83/81 dword 形的盲区补全：80 byte/66 word/
   xor/and 清/C7/C6 mov imm 形＋reg 形复数＋caller 三通道矩阵）；
E5 习语族语境钉（or [+0xc],([+0x10]|param) 传播形 16 站帧带逐站语境）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/minimap-flip-ev.txt。
普查口径：对象域＝disp==0x0c 且基寄存器非 ESP/EBP（栈槽排除·EV57④ 同口径）；
reg 中转 mov [x+0xc],reg 与 and-reg-mov-back 中转形不在 imm 直写普查域（EV56 同口径沿守）。
"""
import hashlib
import struct
import sys

import capstone
from capstone.x86 import X86_OP_MEM, X86_OP_IMM, X86_OP_REG

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/minimap-flip-ev.txt"
EXPECT_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

PASS = 0
FAIL = 0


def check(name, ok):
    global PASS, FAIL
    if ok:
        PASS += 1
        print(f"[PASS] {name}")
    else:
        FAIL += 1
        print(f"[FAIL] {name}")


def eq(name, got, want):
    check(f"{name} = {got!r} (want {want!r})", got == want)


# ── S0 ──
data = open(GAME, "rb").read()
sha = hashlib.sha256(data).hexdigest()
eq("S0 Game.dll sha256", sha, EXPECT_GAME_SHA)

e_lfanew = int.from_bytes(data[0x3C:0x40], "little")
nsec = int.from_bytes(data[e_lfanew + 6 : e_lfanew + 8], "little")
optsz = int.from_bytes(data[e_lfanew + 20 : e_lfanew + 22], "little")
base = int.from_bytes(data[e_lfanew + 24 + 28 : e_lfanew + 24 + 32], "little")
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i : tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode()
    vsize, va, rsize, raw = (int.from_bytes(s[k : k + 4], "little") for k in (8, 12, 16, 20))
    secs.append((name, base + va, vsize, raw, rsize))

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def va2off(va):
    for _, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} 不在节内")


def disasm_func(va, maxb=1024):
    off = va2off(va)
    ins = []
    for it in md.disasm(data[off : off + maxb], va):
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[off + it.address - va + it.size : off + it.address - va + it.size + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def extent_of(va, maxb=1024):
    ins = disasm_func(va, maxb)
    last = ins[-1]
    return ins, (va, last[0] + last[1])


def contains(ins, station):
    if ins and isinstance(ins[0], str):
        return any(t.startswith(station) for t in ins)
    return any(f"{a:#x}: {t}".startswith(station) for a, sz, t in ins)


def window(va, nbytes):
    off = va2off(va)
    return [(it.address, it.size, f"{it.mnemonic} {it.op_str}") for it in md.disasm(data[off : off + nbytes], va)]


def bytes_at(va, n):
    off = va2off(va)
    return data[off : off + n].hex()


def e8_callers(target):
    for nm, sva, vsize, raw, rsize in secs:
        if nm == ".text":
            traw, trsize, tva = data[raw : raw + min(vsize, rsize)], min(vsize, rsize), sva
            break
    hits, off = [], 0
    while True:
        k = traw.find(b"\xe8", off)
        if k < 0 or k >= trsize - 5:
            break
        rel = struct.unpack_from("<i", traw, k + 1)[0]
        if tva + k + 5 + rel == target:
            hits.append(tva + k)
        off = k + 1
    return hits


def e9_callers(target):
    for nm, sva, vsize, raw, rsize in secs:
        if nm == ".text":
            traw, trsize, tva = data[raw : raw + min(vsize, rsize)], min(vsize, rsize), sva
            break
    hits, off = [], 0
    while True:
        k = traw.find(b"\xe9", off)
        if k < 0 or k >= trsize - 5:
            break
        rel = struct.unpack_from("<i", traw, k + 1)[0]
        if tva + k + 5 + rel == target:
            hits.append(tva + k)
        off = k + 1
    return hits


def dword_refs(target):
    pat = struct.pack("<I", target)
    hits, pos = [], 0
    while True:
        pos = data.find(pat, pos)
        if pos < 0:
            break
        va = None
        for _, sva, vsize, raw, rsize in secs:
            if raw <= pos < raw + min(vsize, rsize):
                va = sva + (pos - raw)
                break
        hits.append(va)
        pos += 1
    return hits


def words(va, n):
    off = va2off(va)
    return [int.from_bytes(data[off + 4 * k : off + 4 * k + 4], "little") for k in range(n)]


# ── E1 写方归属张力解：FUN_6f0a3c20（CScrollFrame ctor）体界裁定 ──
ins1, (lo1, hi1) = extent_of(0x6F0A3C20)
eq("E1 ctor extent", (lo1, hi1), (0x6F0A3C20, 0x6F0A3C99))
eq("E1 ctor insns", len(ins1), 25)
txt1 = [f"{a:#x}: {t}" for a, sz, t in ins1]
check("E1 基链 call 6f0a0b80", contains(txt1, "0x6f0a3c2f: call 0x6f0a0b80"))
check("E1 vt 0x6f95a9d4", contains(txt1, "0x6f0a3c3e: mov dword ptr [esi], 0x6f95a9d4"))
check("E1 布局 vt 0x6f95aabc", contains(txt1, "0x6f0a3c4e: mov dword ptr [esi + 0xb4], 0x6f95aabc"))
check("E1 [+0x168]=0", contains(txt1, "0x6f0a3c58: mov dword ptr [esi + 0x168], 0"))
check("E1 [+0x16c]=0", contains(txt1, "0x6f0a3c62: mov dword ptr [esi + 0x16c], 0"))
check("E1 +0x10 bit3 站 0x6f0a3c8c", contains(txt1, "0x6f0a3c8c: or dword ptr [esi + 0x10], 8"))
check("E1 +0xc bit3 站 0x6f0a3c90", contains(txt1, "0x6f0a3c90: or dword ptr [esi + 0xc], 8"))
eq("E1 0x6f0a3c90∈ctor 体界", lo1 <= 0x6F0A3C90 < hi1, True)
eq("E1 尾字节 5e5dc20c00", bytes_at(0x6F0A3C94, 5), "5e5dc20c00")
eq("E1 or 双站字节 834e1008/834e0c08", bytes_at(0x6F0A3C8C, 8), "834e1008834e0c08")

# ── E2 走查读侧 FUN_6f0996e0 bit3 门全支（e0313 §D 既档 join 复钉）──
ins2, (lo2, hi2) = extent_of(0x6F0996E0, 1024)
eq("E2 walk extent", (lo2, hi2), (0x6F0996E0, 0x6F09987A))
txt2 = [f"{a:#x}: {t}" for a, sz, t in ins2]
check("E2 走查旗门 test [edi+0xb0],3", contains(txt2, "0x6f099710: test byte ptr [edi + 0xb0], 3"))
check("E2 bit3 读 mov ebx,[edi+0xc]", contains(txt2, "0x6f099723: mov ebx, dword ptr [edi + 0xc]"))
check("E2 bit3 提取 shr 3", contains(txt2, "0x6f099726: shr ebx, 3"))
check("E2 bit3 提取 and 1", contains(txt2, "0x6f099729: and ebx, 1"))
check("E2 变换事件 vt 0x6f956574", contains(txt2, "0x6f099741: mov dword ptr [ebp - 0x44], 0x6f956574"))
check("E2 0.5f 双写（e0335 勘正既档）", contains(txt2, "0x6f099748: mov dword ptr [ebp - 0x1c], 0x3f000000") and contains(txt2, "0x6f09974f: mov dword ptr [ebp - 0x20], 0x3f000000"))
check("E2 翻转门 je 6f099802", contains(txt2, "0x6f099764: je 0x6f099802"))
check("E2 slot48 站 call [eax+0xc0]", contains(txt2, "0x6f099780: call dword ptr [eax + 0xc0]"))
check("E2 slot10 站① call [eax+0x28]", contains(txt2, "0x6f09978b: call dword ptr [eax + 0x28]"))
check("E2 拷贝构造 6f097310", contains(txt2, "0x6f09979c: call 0x6f097310"))
check("E2 slot46 站 call [eax+0xb8]", contains(txt2, "0x6f0997b0: call dword ptr [eax + 0xb8]"))
check("E2 变换施加 6f097f10", contains(txt2, "0x6f0997c2: call 0x6f097f10"))
check("E2 x' 源 [esi+0x24]−out[1](ebp-0x5c)", contains(txt2, "0x6f0997c7: movss xmm0, dword ptr [esi + 0x24]") and contains(txt2, "0x6f0997cf: subss xmm0, dword ptr [ebp - 0x5c]"))
check("E2 x' −scroll[0](ebp-0x4c) 钳 0", contains(txt2, "0x6f0997d4: comiss xmm0, xmm1") and contains(txt2, "0x6f0997dc: subss xmm0, dword ptr [ebp - 0x4c]"))
check("E2 y' 源 [esi+0x28]−out[0](ebp-0x60)", contains(txt2, "0x6f0997e6: movss xmm0, dword ptr [esi + 0x28]") and contains(txt2, "0x6f0997eb: subss xmm0, dword ptr [ebp - 0x60]"))
check("E2 y' −scroll[1](ebp-0x48) 钳 0", contains(txt2, "0x6f0997f8: subss xmm0, dword ptr [ebp - 0x48]"))
check("E2 子链 cmove eax,[ebp-0x50]", contains(txt2, "0x6f099813: cmove eax, dword ptr [ebp - 0x50]"))
check("E2 自递归站 6f099824", contains(txt2, "0x6f099824: call 0x6f0996e0"))
check("E2 尾自测 bit1 test [edi+0xc],2", contains(txt2, "0x6f09983e: test byte ptr [edi + 0xc], 2"))
check("E2 bit3 帧不自测 test ebx,ebx→jne 返 0", contains(txt2, "0x6f099844: test ebx, ebx"))
check("E2 尾自测站② call [eax+0x28]", contains(txt2, "0x6f09984f: call dword ptr [eax + 0x28]"))
eq("E2 门字节 f687b000000003（disp32 形 7 字节）", bytes_at(0x6F099710, 7), "f687b000000003")
eq("E2 bit1 字节 f6470c02", bytes_at(0x6F09983E, 4), "f6470c02")
eq("E2 cmove 字节 0f4445b0", bytes_at(0x6F099813, 4), "0f4445b0")

# ── E3 vt 槽定谳与 slot48 getter ──
vt = words(0x6F95A9D4, 49)
eq("E3 vt slot10 = 0x6f0a3d20", vt[10], 0x6F0A3D20)
eq("E3 vt slot46 = 0x6f0a20f0（e0313:1051 既档 374B 三支）", vt[46], 0x6F0A20F0)
eq("E3 vt slot47 = 0x6f0a1f80（e0313:1052 既档 192B）", vt[47], 0x6F0A1F80)
eq("E3 vt slot48 = 0x6f0a3d00", vt[48], 0x6F0A3D00)
ins3, (lo3, hi3) = extent_of(0x6F0A3D00)
eq("E3 slot48 extent", (lo3, hi3), (0x6F0A3D00, 0x6F0A3D20))
eq("E3 slot48 insns", len(ins3), 10)
txt3 = [f"{a:#x}: {t}" for a, sz, t in ins3]
check("E3 slot48 [+0x168]→out[0]", contains(txt3, "0x6f0a3d06: mov eax, dword ptr [ecx + 0x168]") and contains(txt3, "0x6f0a3d0c: mov dword ptr [edx], eax"))
check("E3 slot48 [+0x16c]→out[1]", contains(txt3, "0x6f0a3d0e: mov eax, dword ptr [ecx + 0x16c]") and contains(txt3, "0x6f0a3d14: mov dword ptr [edx + 4], eax"))
check("E3 slot48 返 1", contains(txt3, "0x6f0a3d17: mov eax, 1"))
eq("E3 slot48 E8/E9 零（vt-only）", (len(e8_callers(0x6F0A3D00)), len(e9_callers(0x6F0A3D00))), (0, 0))
eq("E3 slot48 dword 唯一引用=vt 槽", [v for v in dword_refs(0x6F0A3D00) if v], [0x6F95AA94])
eq("E3 slot10 dword 唯一引用=vt 槽", [v for v in dword_refs(0x6F0A3D20) if v], [0x6F95A9FC])

# ── E4 写方全编码形普查（EV56 83/81 双形盲区补全）──
tsec = next(s for s in secs if s[0] == ".text")
_, tva, tvsize, traw0, trsize = tsec
code = data[traw0 : traw0 + min(tvsize, trsize)]
mdc = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
mdc.detail = True
hits = {"or8_dword": [], "or8_byte": [], "or8_word": [], "xor8": [], "and_clr": [],
        "mov8_dword": [], "mov8_byte": [], "mov8_word": [], "or_other_imm": [], "or_reg": []}
off = 0
total = 0
while off < len(code):
    if code[off] == 0xCC:
        off += 1
        total += 1
        continue
    try:
        it = next(mdc.disasm(code[off : off + 16], tva + off))
    except StopIteration:
        off += 1
        total += 1
        continue
    total += 1
    ops = it.operands
    if len(ops) >= 2 and ops[0].type == X86_OP_MEM:
        m = ops[0].mem
        if m.base not in (capstone.x86.X86_REG_ESP, capstone.x86.X86_REG_EBP) and m.disp == 0x0C:
            op1 = ops[1]
            if it.mnemonic == "or":
                if op1.type == X86_OP_IMM and (op1.imm & 8) != 0:
                    if it.bytes[0] == 0x66:
                        hits["or8_word"].append(it.address)
                    elif it.opcode[0] == 0x80:
                        hits["or8_byte"].append(it.address)
                    elif op1.imm == 8 and it.opcode[0] in (0x83, 0x81):
                        hits["or8_dword"].append(it.address)
                    else:
                        hits["or_other_imm"].append(it.address)
                elif op1.type == X86_OP_REG:
                    hits["or_reg"].append(it.address)
            elif it.mnemonic == "xor" and op1.type == X86_OP_IMM and op1.imm == 8:
                hits["xor8"].append(it.address)
            elif it.mnemonic == "and" and op1.type == X86_OP_IMM and (op1.imm & 8) == 0:
                hits["and_clr"].append(it.address)
            elif it.mnemonic == "mov" and op1.type == X86_OP_IMM and (op1.imm & 8) != 0:
                if it.bytes[0] == 0xC7:
                    hits["mov8_dword"].append(it.address)
                elif it.bytes[0] == 0xC6:
                    hits["mov8_byte"].append(it.address)
                elif it.bytes[0] == 0x66:
                    hits["mov8_word"].append(it.address)
    off += it.size

eq("E4 or8_dword 恰 {0x6f0a3c90}", hits["or8_dword"], [0x6F0A3C90])
eq("E4 or8_byte 全零", hits["or8_byte"], [])
eq("E4 or8_word 唯一=0x6f73f3f2（SIB 4 步进数组·terrain 带非帧域）", hits["or8_word"], [0x6F73F3F2])
eq("E4 xor8 全零", hits["xor8"], [])
eq("E4 and_clr（imm bit3==0 清形）全零", hits["and_clr"], [])
eq("E4 mov8_byte 全零", hits["mov8_byte"], [])
eq("E4 mov8_word 全零", hits["mov8_word"], [])
eq("E4 or_other_imm（imm≠8 带 bit3 or 形）全零", hits["or_other_imm"], [])
eq("E4 mov8_dword 计数", len(hits["mov8_dword"]), 410)
eq("E4 mov8_dword 帧带（0x6f09..0x6f0b）零站",
   [v for v in hits["mov8_dword"] if 0x6F090000 <= v < 0x6F0B0000], [])
eq("E4 or_reg 总数", len(hits["or_reg"]), 89)
REG16 = [0x6F094DD9, 0x6F095798, 0x6F095ABC, 0x6F09D35C, 0x6F09D41B, 0x6F0A3CE9,
         0x6F0A675D, 0x6F0A730D, 0x6F0AA9AD, 0x6F0AE415, 0x6F0AE44D, 0x6F0AE4D2,
         0x6F0AE59B, 0x6F0AE5F3, 0x6F0AE6B8, 0x6F0AE747]
eq("E4 or_reg 帧带恰 16 站表", [v for v in hits["or_reg"] if 0x6F090000 <= v < 0x6F0B0000], REG16)
print(f"[INFO] E4 .text {total} insns 普查")

# caller 三通道矩阵
eq("E4 FUN_6f0a3ce0 E8/E9/dword 全零＝真静态孤儿", (len(e8_callers(0x6F0A3CE0)), len(e9_callers(0x6F0A3CE0)), len([v for v in dword_refs(0x6F0A3CE0) if v])), (0, 0, 0))
eq("E4 FUN_6f094dd0 E8/E9/dword 全零＝真静态孤儿（e0313:602 既档本体·零直呼）", (len(e8_callers(0x6F094DD0)), len(e9_callers(0x6F094DD0)), len([v for v in dword_refs(0x6F094DD0) if v])), (0, 0, 0))
eq("E4 ctor E8 恰 3", e8_callers(0x6F0A3C20), [0x6F08E9A6, 0x6F0ACFE9, 0x6F0AE3E6])
eq("E4 ctor E9 零", e9_callers(0x6F0A3C20), [])
eq("E4 ctor dword 零（仅经 wrapper 链构造）", [v for v in dword_refs(0x6F0A3C20) if v], [])
eq("E4 FUN_6f09d3d0 E8 恰 3", e8_callers(0x6F09D3D0), [0x6F09582A, 0x6F0AA915, 0x6F0AA9C1])

# ── E5 习语族语境钉（or [+0xc],([+0x10]|param) 传播形）──
w5a = window(0x6F09D34C, 20)
t5a = [f"{a:#x}: {t}" for a, sz, t in w5a]
check("E5 0x6f09d35c 语境 +0x10|0x40", any(x.startswith("0x6f09d34c: mov eax, dword ptr [esi + 0x10]") for x in t5a) and any(x.startswith("0x6f09d34f: or eax, 0x40") for x in t5a) and any(x.startswith("0x6f09d35c: or dword ptr [esi + 0xc], eax") for x in t5a))
w5b = window(0x6F09D415, 12)
t5b = [f"{a:#x}: {t}" for a, sz, t in w5b]
check("E5 0x6f09d41b 语境 +0x10|2", any(x.startswith("0x6f09d415: mov eax, dword ptr [ecx + 0x10]") for x in t5b) and any(x.startswith("0x6f09d418: or eax, 2") for x in t5b) and any(x.startswith("0x6f09d41b: or dword ptr [ecx + 0xc], eax") for x in t5b))
ins5b, (lo5b, hi5b) = extent_of(0x6F0A3CE0)
eq("E5 FUN_6f0a3ce0 extent（11B 使能原语＋尾跳 0x6f0a3cf0→0x6f0bd240）", (lo5b, hi5b), (0x6F0A3CE0, 0x6F0A3CF5))
eq("E5 FUN_6f0a3ce0 insns", len(ins5b), 8)
txt5b = [f"{a:#x}: {t}" for a, sz, t in ins5b]
check("E5 使能原语 or [+0x10],param", contains(txt5b, "0x6f0a3ce6: or dword ptr [ecx + 0x10], eax"))
check("E5 使能原语 or [+0xc],param", contains(txt5b, "0x6f0a3ce9: or dword ptr [ecx + 0xc], eax"))
check("E5 使能原语尾 ret 4", contains(txt5b, "0x6f0a3ced: ret 4"))
check("E5 使能原语尾跳 jmp 0x6f0bd240", contains(txt5b, "0x6f0a3cf0: jmp 0x6f0bd240"))
w5f = window(0x6F0A6757, 12)
t5f = [f"{a:#x}: {t}" for a, sz, t in w5f]
check("E5 0x6f0a675d 语境 +0x10|2", any(x.startswith("0x6f0a6757: mov eax, dword ptr [esi + 0x10]") for x in t5f) and any(x.startswith("0x6f0a675a: or eax, 2") for x in t5f) and any(x.startswith("0x6f0a675d: or dword ptr [esi + 0xc], eax") for x in t5f))
w5c = window(0x6F0A7307, 12)
t5c = [f"{a:#x}: {t}" for a, sz, t in w5c]
check("E5 0x6f0a730d 语境（FUN_6f0a71b0 第二滚动族 ctor 尾·+0x10|2）", any(x.startswith("0x6f0a7307: mov eax, dword ptr [esi + 0x10]") for x in t5c) and any(x.startswith("0x6f0a730a: or eax, 2") for x in t5c) and any(x.startswith("0x6f0a730d: or dword ptr [esi + 0xc], eax") for x in t5c))
w5d = window(0x6F0AA9A1, 16)
t5d = [f"{a:#x}: {t}" for a, sz, t in w5d]
check("E5 0x6f0aa9ad 语境（子帧 [esi+0x1b0] 的 +0x10|2 传播）", any(x.startswith("0x6f0aa9a1: mov ecx, dword ptr [esi + 0x1b0]") for x in t5d) and any(x.startswith("0x6f0aa9a7: mov eax, dword ptr [ecx + 0x10]") for x in t5d) and any(x.startswith("0x6f0aa9ad: or dword ptr [ecx + 0xc], eax") for x in t5d))
w5g = window(0x6F095790, 12)
t5g = [f"{a:#x}: {t}" for a, sz, t in w5g]
check("E5 0x6f095798 语境（无序言区·+0x10|1）", any(x.startswith("0x6f095790: mov eax, dword ptr [ebx + 0x10]") for x in t5g) and any(x.startswith("0x6f095795: or eax, 1") for x in t5g) and any(x.startswith("0x6f095798: or dword ptr [ebx + 0xc], eax") for x in t5g))
w5h = window(0x6F095AB7, 8)
t5h = [f"{a:#x}: {t}" for a, sz, t in w5h]
check("E5 0x6f095abc 语境（习语变体 +0x10|[ecx+0x58]）", any(x.startswith("0x6f095ab7: mov eax, dword ptr [edx + 0x10]") for x in t5h) and any(x.startswith("0x6f095aba: or eax, ecx") for x in t5h) and any(x.startswith("0x6f095abc: or dword ptr [edx + 0xc], eax") for x in t5h))
w5e = window(0x6F0AE3E6, 64)
t5e = [f"{a:#x}: {t}" for a, sz, t in w5e]
check("E5 编辑框族 ctor 内 CScrollFrame 构造站 0x6f0ae3e6", any(x.startswith("0x6f0ae3e6: call 0x6f0a3c20") for x in t5e))
check("E5 编辑框族子帧习语 0x6f0ae415（+0x10|2）", any(x.startswith("0x6f0ae40f: mov ecx, dword ptr [eax + 0x10]") for x in t5e) and any(x.startswith("0x6f0ae412: or ecx, 2") for x in t5e) and any(x.startswith("0x6f0ae415: or dword ptr [eax + 0xc], ecx") for x in t5e))

# ── 摘要 ──
lines = [
    "E-0333 R480 MINIMAP-FLIP-EV（R469 沿留②余面闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f0a3c20（CScrollFrame ctor）[0x6f0a3c20,0x6f0a3c99) 25 条＝基链 6f0a0b80/vt 0x6f95a9d4/布局 vt 0x6f95aabc/[+0x168,+0x16c]=0/尾双 or 站 0x6f0a3c8c(or [+0x10],8)+0x6f0a3c90(or [+0xc],8)→0x6f0a3c90∈体界＝EV64/EV65「独立微体/静态孤儿」＝体中点伪函数勘正候选（EV56「体内」原判维持）",
    "E2 走查体 FUN_6f0996e0 [0x6f0996e0,0x6f09987a) bit3 门全支复钉（e0313 §D join）＝旗门 0x6f099710/bit3 读 0x6f099723-29/翻转门 je 0x6f099802/slot48@0x6f099780→slot10①@0x6f09978b→slot46@0x6f0997b0→钳 0 平移 0x6f0997c7..7fd（x'=[esi+0x24]−out[1]−scroll[0]、y'=[esi+0x28]−out[0]−scroll[1]）/子链 cmove 0x6f099813/自递归 0x6f099824/尾 bit1 自测 0x6f09983e＋bit3 帧不自测 0x6f099844",
    "E3 vt 0x6f95a9d4 slot10=0x6f0a3d20/slot46=0x6f0a20f0/slot47=0x6f0a1f80/slot48=0x6f0a3d00；slot48 getter [0x6f0a3d00,0x6f0a3d20) 32B＝[+0x168]→out[0]/[+0x16c]→out[1]/返 1；slot48/slot10 E8/E9 零·dword 唯一引用=vt 槽＝纯 vt 承载",
    "E4 写方全编码形普查（.text 388 万指令单遍）＝or8_dword 恰 {0x6f0a3c90}/or8_byte 全零/or8_word 唯一 0x6f73f3f2（SIB terrain 带非帧域）/xor8·and_clr·mov8_byte·mov8_word·or_other_imm 全零/mov8_dword 410 站帧带零/or_reg 89 站帧带恰 16（站表钉）＝EV56 83/81 双形结论盲区补全后维持；caller 矩阵＝FUN_6f0a3ce0（11B 使能原语）与 FUN_6f094dd0（习语助手·e0313:602 既档）E8/E9/dword 三通道全零＝真静态孤儿；ctor E8 恰 3＝{0x6f08e9a6∈FUN_6f08e950 SCROLL wrapper（EV57① 既档）/0x6f0acfe9∈FUN_6f0acdf0/0x6f0ae3e6∈FUN_6f0ae290 编辑框族 ctor}",
    "E5 习语族 16 站帧带语境＝or [+0xc],([+0x10]|param) 传播形（param 0x40/2/1/变体 [ecx+0x58]）＝bit3 只经 [+0x10] 传播到达（仅 CScrollFrame 系 +0x10 带 bit3）＝运行期 bit3 入口收窄＝CScrollFrame ctor 直写＋习语幂等重申",
    f"PASS {PASS} FAIL {FAIL}",
]
summary = "\n".join(lines) + "\n"

mode = sys.argv[1] if len(sys.argv) > 1 else ""
if mode == "--write":
    open(SUMMARY, "wb").write(summary.encode("utf-8"))
    print(f"--write: {SUMMARY} ({len(summary.encode('utf-8'))}B)")
    print(f"summary sha256 {hashlib.sha256(summary.encode()).hexdigest()}")
print(summary)
print(f"TOTAL {PASS} PASS / {FAIL} FAIL")
sys.exit(1 if FAIL else 0)
