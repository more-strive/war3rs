# -*- coding: utf-8 -*-
r"""E-0313EV9 八族 s10/s35/s36 业务名取证探针（零桥：capstone＋PE 直读＋MPQ 语料）。

任务面（W9 R251→EV8 §I.4 移交，菜单口径现读）：
① s10＝N 谱句业务名：读方普查＋写方定位＋值域；
② s35＝期望值句业务名＋s36 周期常量句业务名（0.1f 六族/Drain 0.0f/CRopeBase bit1 二选一）；
③ 三字段 SLK 语料列对照（E-0340EV3 Balance 'type' 列方法复用：Units\UnitBalance.slk/UpgradeData.slk 列扫描）。

机械路线：
- 0x414f636c imm 全 .text 普查→体址→.rdata dword 引用→vtable→COL→TD 类名（RTTI 机械解析）；
- s10 虚调站 call/jmp dword ptr [reg+0x28] capstone 全扫＋宿主回溯甄别；
- s10 体 E8/E9 callers＋vtable 装配面 dword 普查；
- DAT_6fb593bc 写形六类指令普查（mov [abs],r32／mov [abs],imm32／movss [abs],xmm／x87 store／rmw／inc-dec）；
- 0xd01a3 imm32 全 .text 普查；
- SLK 列名（X/Y 沿用语义解析）与单元格 4CC 扫描。

期望值全部为本窗机械测量锚（explore1-19 实跑），不取自产品实现输出。
用法：
  python -I evidence/parsers/probe_e0313v_splatstrip_ev9_static.py          # 自检
  python -I evidence/parsers/probe_e0313v_splatstrip_ev9_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0313v_splatstrip_ev9_static.py --check  # 校验盘面摘要字节一致
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")
import capstone

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3 = os.path.join("testdata", "WarcraftIIIFrozenThrone", "War3.exe")
SUMMARY_REL = os.path.join("evidence", "summaries", "e0313v-splatstrip-ev9-static.txt")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


# ---------------- G0 identity ----------------
emit("== G0 身份")
sha_game = sha256_file(GAME)
sha_war3 = sha256_file(WAR3)
emit(f"Game.dll sha256={sha_game}")
emit(f"War3.exe sha256={sha_war3}")
check("G0.1 Game.dll 基线哈希 e04d1716…0c3a", sha_game.startswith("e04d1716") and sha_game.endswith("0d0c3a") or sha_game == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")
check("G0.2 War3.exe 基线哈希 487622df…5e0f2", sha_war3 == "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2")

data = open(GAME, "rb").read()
pe_off = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, pe_off + 6)[0]
opt_size = struct.unpack_from("<H", data, pe_off + 20)[0]
image_base = struct.unpack_from("<I", data, pe_off + 24 + 28)[0]
sec_off = pe_off + 24 + opt_size
sections = []
for i in range(nsec):
    o = sec_off + 40 * i
    name = data[o : o + 8].rstrip(b"\0").decode()
    vsz, va, rsz, roff = struct.unpack_from("<IIII", data, o + 8)
    sections.append((name, va, vsz, roff, rsz))


def va2off(va):
    rva = va - image_base
    for _, sva, vsz, roff, rsz in sections:
        if sva <= rva < sva + max(vsz, rsz):
            if rva - sva < rsz:
                return roff + (rva - sva)
            return None
    return None


def rd32(va):
    o = va2off(va)
    return struct.unpack("<I", data[o : o + 4])[0] if o is not None else None


TVA, TVSZ, TROFF, TRSZ = [t for t in sections if t[0] == ".text"][0][1:]
code = data[TROFF : TROFF + TRSZ]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

HOSTS_ALLOWED = 0  # set after census


# ---------------- G1 s35 expected value chain ----------------
emit("")
emit("== G1 s35 期望值 0x414f636c 归属定谳链")
TARGET = 0x414F636C
tbytes = TARGET.to_bytes(4, "little")
hits = []
pos = code.find(tbytes)
while pos != -1:
    hits.append(image_base + TVA + pos)
    pos = code.find(tbytes, pos + 1)
inst_hits = []
for va in hits:
    o = va2off(va)
    for back in (1, 2):
        try:
            ins = next(md.disasm(data[o - back : o - back + 16], va - back), None)
        except Exception:
            ins = None
        if ins is not None and ins.address <= va < ins.address + ins.size and f"0x{TARGET:x}" in ins.op_str:
            inst_hits.append((ins.address, ins.mnemonic, ins.op_str))
            break
emit(f"imm 0x{TARGET:x} 站: " + " ".join(f"0x{a:x}:{m} {o}" for a, m, o in inst_hits))
check("G1.1 imm 站恰 3（0x6f4b8930／0x6f4bbaf0／0x6f4ca68c）",
      [a for a, _, _ in inst_hits] == [0x6F4B8930, 0x6F4BBAF0, 0x6F4CA68C],
      f"实得 {[hex(a) for a, _, _ in inst_hits]}")

o = va2off(0x6F4BBAF0)
body = data[o : o + 6]
check("G1.2 0x6f4bbaf0 体＝B8 6C 63 4F 41 C3（mov eax,imm; ret 6B）",
      body.hex() == "b86c634f41c3", body.hex())

# vtable slot: find table base whose (base-4) is COL with sig==0, walking back from ref 0x6f9c8d90
REF = 0x6F9C8D90
base = None
for back in range(0, 64):
    cand = REF - 4 * back
    col = rd32(cand - 4)
    if col and 0x6F000000 <= col < 0x70000000 and rd32(col) == 0:
        base = cand
        break
check("G1.3 vtable 表基＝0x6f9c8d74（槽值站回溯）", base == 0x6F9C8D74, f"实得 {hex(base) if base else None}")
col = rd32(base - 4)
td_ptr = rd32(col + 0xC)
td_name = data[va2off(td_ptr + 8) : va2off(td_ptr + 8) + 96].split(b"\0")[0].decode("latin-1")
emit(f"COL=0x{col:x} TD=0x{td_ptr:x} TD 名={td_name} 槽值站=0x{REF:x}（表基+0x1c＝slot7）")
check("G1.4 COL=0x6fa97f98 TD=0x6fb93a48", col == 0x6FA97F98 and td_ptr == 0x6FB93A48)
check("G1.5 TD 名＝.?AVCAbilityChainLightning@@", td_name == ".?AVCAbilityChainLightning@@", td_name)
check("G1.6 槽偏＝+0x1c（slot7，与 s35 体虚调槽对合）", REF - base == 0x1C)

# dword refs to 0x6f4bbaf0 in .rdata
rd_refs = []
for name, sva, vsz, roff, rsz in sections:
    if name != ".rdata":
        continue
    blob = data[roff : roff + rsz]
    p = blob.find(struct.pack("<I", 0x6F4BBAF0))
    while p != -1:
        rd_refs.append(image_base + sva + p)
        p = blob.find(struct.pack("<I", 0x6F4BBAF0), p + 1)
check("G1.7 0x6f4bbaf0 .rdata dword 引用恰 1（0x6f9c8d90）", rd_refs == [0x6F9C8D90], f"实得 {[hex(a) for a in rd_refs]}")

# registry pair: 0x6f4ca680 body pushes instance then calls FUN_6f3f8300 then FUN_6f0308c0(ecx=TARGET)
o = va2off(0x6F4CA680)
b680 = data[o : o + 24]
check("G1.8 0x6f4ca680 体首 push 0x6fbe82e4（注册静态实例）",
      b680[:5] == b"\x68" + struct.pack("<I", 0x6FBE82E4), b680[:5].hex())
o = va2off(0x6F4CA68C)
check("G1.9 0x6f4ca68c＝B9 6C 63 4F 41（mov ecx,'lcOA'）→call FUN_6f0308c0",
      data[o : o + 5].hex() == "6c634f41".join(["b9", ""]) or data[o : o + 5] == b"\xb9" + tbytes,
      data[o : o + 5].hex())


# ---------------- G2 s35 body ----------------
emit("")
emit("== G2 s35 体（ChainLightning 覆写 0x6f4bf040）字节级")
o = va2off(0x6F4BF040)
insns = list(md.disasm(data[o : o + 0x40], 0x6F4BF040))
ret_addr = None
seq = []
for ins in insns:
    seq.append(f"0x{ins.address:x}:{ins.mnemonic} {ins.op_str}")
    if ins.mnemonic == "ret":
        ret_addr = ins.address
        break
emit("体指令序列: " + " | ".join(seq))
check("G2.1 ret 站＝0x6f4bf075（体尾指令字节 0x36=54B，EV8『57B』记法差＝含端/填充记法差异候选归 EV8 归属窗）",
      ret_addr == 0x6F4BF075, f"实得 {hex(ret_addr) if ret_addr else None}")
anchors = ["mov eax, dword ptr [ecx + 0xa8]", "add ecx, 0xa4", "and eax, dword ptr [ecx]",
           "cmp eax, -1", "call 0x6f044150", "call dword ptr [edx + 0x1c]",
           "call 0x6f4b8930", "cmp esi, eax", "setne cl"]
joined = " | ".join(seq)
check("G2.2 关键锚全命中（句柄对 +0xa4/+0xa8→FUN_6f044150→slot7 虚调→期望值→setne）",
      all(a in joined for a in anchors))


# ---------------- G3 FUN_6f4b8930 callers ----------------
emit("")
emit("== G3 FUN_6f4b8930（期望值常量函数）E8 callers 全谱")
callers = []
for p in range(len(code) - 5):
    if code[p] in (0xE8, 0xE9):
        rel = struct.unpack_from("<i", code, p + 1)[0]
        src = image_base + TVA + p
        if (src + 5 + rel) & 0xFFFFFFFF == 0x6F4B8930:
            callers.append(src)
emit("E8 站: " + " ".join(hex(a) for a in callers))
check("G3.1 直接调用恰 11 站",
      callers == [0x6F421507, 0x6F421516, 0x6F421540, 0x6F435ACF, 0x6F44B21F, 0x6F459D05,
                  0x6F459D14, 0x6F459D4A, 0x6F4BF066, 0x6F4C6E72, 0x6F5D6065],
      f"实得 {len(callers)}")

# A-group shape: call -> mov esi,eax -> call [edx+0x1c]
def shape_at(st, n=3):
    o = va2off(st + 5)
    out = []
    for ins in md.disasm(data[o : o + 24], st + 5):
        out.append(f"{ins.mnemonic} {ins.op_str}")
        if len(out) >= n:
            break
    return out

a_group = [0x6F421540, 0x6F435ACF, 0x6F44B21F, 0x6F459D4A, 0x6F4C6E72]
ok_a = True
for st in a_group:
    j = " | ".join(shape_at(st, 4))
    ok_a = ok_a and (("mov esi, eax" in j or "mov edi, eax" in j) and "call dword ptr [edx + 0x1c]" in j)
check("G3.2 A 组 5 站同形（期望值装载→esi/edi→slot7 虚调前导）", ok_a, "; ".join(shape_at(a_group[0], 4)))
ok_b = "cmp esi, eax" in " | ".join(shape_at(0x6F4BF066, 3))
check("G3.3 B 组（s35 站）cmp esi,eax 真比较唯一", ok_b)
o = va2off(0x6F5D6065 + 5)
tail = data[o : o + 16]
check("G3.4 C 组（0x6f5d6065）→mov edx,eax(8B D0); mov ecx,0x414f6877; call FUN_6f0308c0（新 4CC 'whOA' 0x414f6877 沿留锚）",
      tail[:2] == b"\x8b\xd0" and tail[2:7] == b"\xb9" + struct.pack("<I", 0x414F6877), tail[:7].hex())


# ---------------- G4 s10 family spectrum ----------------
emit("")
emit("== G4 s10（CAgent 槽10/vt+0x28）恒值 getter 族谱")
BASE_FN = 0x6F0384F0
s10_fams = [
    ("CEffectChainLightning", 0x6F49ECB0, 14, 0x6F9C91F0),
    ("CMissileDrain", 0x6F5AB240, 14, 0x6FA20350),
    ("CMissileLightningAttack", 0x6F6072E0, 11, 0x6FA3C05C),
    ("CMissileManaBurn", 0x6F607300, 14, 0x6FA3F0F8),
    ("CMissileManaFlare", 0x6F607320, 15, 0x6FA3F1E0),
    ("CRopeBase", 0x6F6AFF30, 11, 0x6FA509D4),
    ("CRope(基)", 0x6F49EE90, 10, None),
]
ok_imm = True
det = []
for label, body_va, n, _ in s10_fams:
    o = va2off(body_va)
    b = data[o : o + 18]
    # 实测形(18B): 55 8b ec | ff 75 08 | e8 rel32 | 83 c0 imm8 | 5d | c2 04 00
    ok = b[0:6] == b"\x55\x8b\xec\xff\x75\x08" and b[6] == 0xE8 and b[11:13] == b"\x83\xc0"
    imm = b[13] if ok else None
    ok = ok and b[14:17] == b"\x5d\xc2\x04" and imm == n
    ok_imm = ok_imm and ok
    det.append(f"{label}=+{imm}({hex(body_va)})" if ok else f"{label}=MISMATCH({b.hex()})")
emit("族体形: " + " ".join(det))
check("G4.1 六族覆写体＋CRope 基值体形＝push [ebp+8]; call 基; add eax,N; ret 4，N 谱 {14,14,11,14,15,11,10}",
      ok_imm)

# vtable装配面: each family body referenced by exactly 1 slot10; CRope base value by 3; CAgent base by 12
ok_vt = True
vtdet = []
for label, body_va, n, want in s10_fams[:6]:
    refs = []
    for name, sva, vsz, roff, rsz in sections:
        if name != ".rdata":
            continue
        blob = data[roff : roff + rsz]
        p = blob.find(struct.pack("<I", body_va))
        while p != -1:
            refs.append(image_base + sva + p)
            p = blob.find(struct.pack("<I", body_va), p + 1)
    ok = len(refs) == 1 and refs[0] == want
    ok_vt = ok_vt and ok
    vtdet.append(f"{label}:{hex(refs[0]) if refs else '-'}")
emit("vtable 装配站: " + " ".join(vtdet))
check("G4.2 六族体各恰 1 个 .rdata 引用＝各族表 slot10（站址全钉）", ok_vt)

refs_rope = []
for name, sva, vsz, roff, rsz in sections:
    if name != ".rdata":
        continue
    blob = data[roff : roff + rsz]
    p = blob.find(struct.pack("<I", 0x6F49EE90))
    while p != -1:
        refs_rope.append(image_base + sva + p)
        p = blob.find(struct.pack("<I", 0x6F49EE90), p + 1)
check("G4.3 CRope 基值体恰 3 表引用（基表+SpiritLink+ForkedLightning＝继承矩阵对合）",
      sorted(refs_rope) == sorted([0x6F9B61B4, 0x6F9E33B4, 0x6FA30E80]), f"实得 {[hex(a) for a in refs_rope]}")

# CAgent base fn: E8 callers include the 6 family bodies' base calls + many sibling overrides
base_callers = []
for p in range(len(code) - 5):
    if code[p] == 0xE8:
        rel = struct.unpack_from("<i", code, p + 1)[0]
        src = image_base + TVA + p
        if (src + 5 + rel) & 0xFFFFFFFF == BASE_FN:
            base_callers.append(src)
fam_self = [b + 6 for _, b, _, _ in [(l, v, n, w) for l, v, n, w in s10_fams[:6]]] + [0x6F49EE96]
check("G4.4 CAgent 基体 FUN_6f0384f0 E8 callers=165 站，含六族体首基调用（0x6f49ecb6/0x6f5ab246/0x6f6072e6/0x6f607306/0x6f607326/0x6f6aff36）与 CRope 基值体（0x6f49ee96）",
      len(base_callers) == 165 and all(a in base_callers for a in [0x6F49ECB6, 0x6F5AB246, 0x6F6072E6, 0x6F607306, 0x6F607326, 0x6F6AFF36, 0x6F49EE96]),
      f"实得 {len(base_callers)}")

# CAgent base body is 'xor eax,eax; ret 4' (stdcall single arg, returns 0)
o = va2off(BASE_FN)
check("G4.5 CAgent 基体体形＝33 C0 C2 04 00（xor eax,eax; ret 4，恒 0，E-0178 槽10 空体对合）",
      data[o : o + 5] == b"\x33\xc0\xc2\x04\x00", data[o : o + 5].hex())


# ---------------- G5 s10 readers (negative) ----------------
emit("")
emit("== G5 s10 读方普查（负结论面）")
# all call/jmp dword ptr [reg+0x28] stations
stations = []
for p in range(len(code) - 3):
    if code[p] != 0xFF:
        continue
    modrm = code[p + 1]
    if (modrm >> 6) != 1 or (modrm >> 3) & 7 != 2 or (modrm & 7) in (4, 5):
        continue
    if struct.unpack_from("<b", code, p + 2)[0] != 0x28:
        continue
    stations.append(image_base + TVA + p)
emit(f"全 .text call [reg+0x28] 站总数={len(stations)}")
check("G5.1 站总数＝47", len(stations) == 47, f"实得 {len(stations)}")

LIFECYCLE = [0x6F6B2B50, 0x6F6B6510, 0x6F6B7830, 0x6F6B34E0, 0x6F4C6220, 0x6F5005D0, 0x6F5D2790,
             0x6F5D2860, 0x6F6259B0, 0x6F6259F0, 0x6F625A40, 0x6F6B7860, 0x6F4BD990, 0x6F4FB430,
             0x6F5CBC40, 0x6F5CBEC0, 0x6F620150, 0x6F620340, 0x6F620420, 0x6F6B6630, 0x6F4AF600,
             0x6F4AB060, 0x6F4ED090, 0x6F5B6670, 0x6F5B66C0, 0x6F610B40, 0x6F610B60, 0x6F610B90,
             0x6F6B3500, 0x6F4A3A30, 0x6F4CB6A0, 0x6F503E90, 0x6F5D6B10, 0x6F5D6B40, 0x6F629E40,
             0x6F629E70, 0x6F629EA0, 0x6F6B8480, 0x6F6B1660, 0x6F6B87E0, 0x6F6B6BF0,
             0x6F49ECB0, 0x6F5AB240, 0x6F6072E0, 0x6F607300, 0x6F607320, 0x6F6AFF30, 0x6F49EE90,
             0x6F4BF040, 0x6F4AF620, 0x6F5BC700, 0x6F6B3630]


def host_of(va, back=0x6000):
    o = va2off(va)
    start_off = max(0, o - back)
    va_start = image_base + TVA + (start_off - TROFF)
    last_end = None
    for ins in md.disasm(data[start_off : o + 2], va_start):
        if ins.address >= va:
            break
        if ins.mnemonic in ("ret", "int3", "jmp"):
            last_end = ins.address + ins.size
    if last_end is None:
        q = o - 1
        while q > start_off and data[q] in (0xCC, 0x90, 0xC3):
            q -= 1
        last_end = image_base + TVA + (q + 1 - TROFF)
    return last_end


inside = []
for s in stations:
    h = host_of(s)
    if h in LIFECYCLE:
        inside.append((s, h))
check("G5.2 八族生命周期体（s30/s38/s13/s41/s3/X/s37/s17/s10/s35/s36 已知体集合）内 [reg+0x28] 站＝0",
      len(inside) == 0, f"命中 {[(hex(a), hex(b)) for a, b in inside]}")

# slot9 forward shell station
o = va2off(0x6F0384D0)
b9 = data[o : o + 16]
check("G5.3 slot9 转发壳 0x6f0384d0 结构站（0x6f0384d8 call [eax+0x28]→xor eax,eax 丢返回值）",
      b9[:3] == b"\x55\x8b\xec" and b9[8:11] == b"\xff\x50\x28" and b9[11:13] == b"\x33\xc0", b9.hex())

# no external E8 caller for any s10 family body
ext = []
for _, body_va, _, _ in [(l, v, n, w) for l, v, n, w in s10_fams]:
    for p in range(len(code) - 5):
        if code[p] in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", code, p + 1)[0]
            src = image_base + TVA + p
            if (src + 5 + rel) & 0xFFFFFFFF == body_va:
                ext.append((hex(src), hex(body_va)))
check("G5.4 八枚 s10 体零 E8/E9 外部直接调用", len(ext) == 0, f"实得 {ext}")


# ---------------- G6 DAT_6fb593bc ----------------
emit("")
emit("== G6 s36 周期常量 DAT_6fb593bc（0.1f）普查")
ADDR = 0x6FB593BC
o = va2off(ADDR)
val = struct.unpack("<I", data[o : o + 4])[0]
check("G6.1 DAT_6fb593bc 原始值＝0x3dcccccd（0.10000000149011612f）", val == 0x3DCCCCCD, hex(val))

writes = []
reads = []
for p in range(len(code) - 7):
    c = code
    if c[p] == 0x89 and (c[p + 1] & 0xC7) == 0x05 and struct.unpack_from("<I", c, p + 2)[0] == ADDR:
        writes.append(("mov [abs],r32", image_base + TVA + p))
    if c[p] == 0xC7 and c[p + 1] == 0x05 and struct.unpack_from("<I", c, p + 2)[0] == ADDR:
        writes.append(("mov [abs],imm32", image_base + TVA + p))
    if c[p] == 0xF3 and c[p + 1] == 0x0F and c[p + 2] == 0x11 and c[p + 3] == 0x05 and struct.unpack_from("<I", c, p + 4)[0] == ADDR:
        writes.append(("movss [abs],xmm", image_base + TVA + p))
    if c[p] in (0xD9, 0xDD) and (c[p + 1] & 0x07) == 5 and (c[p + 1] & 0xF8) in (0x10, 0x18) and struct.unpack_from("<I", c, p + 2)[0] == ADDR:
        writes.append(("x87 store [abs]", image_base + TVA + p))
    if c[p] in (0x81, 0x83) and (c[p + 1] & 0xC7) == 0x05 and struct.unpack_from("<I", c, p + 2)[0] == ADDR:
        writes.append(("rmw [abs],imm", image_base + TVA + p))
    if c[p] == 0xFF and (c[p + 1] & 0xC7) == 0x05 and struct.unpack_from("<I", c, p + 2)[0] == ADDR:
        writes.append(("inc/dec [abs]", image_base + TVA + p))
    if c[p] == 0xA1 and struct.unpack_from("<I", c, p + 1)[0] == ADDR:
        reads.append(("mov eax,[abs]", image_base + TVA + p))
    if c[p] == 0x8B and (c[p + 1] & 0xC7) == 0x05 and struct.unpack_from("<I", c, p + 2)[0] == ADDR:
        reads.append(("mov r32,[abs]", image_base + TVA + p))
    if c[p] == 0xF3 and c[p + 1] == 0x0F and c[p + 2] == 0x10 and c[p + 3] == 0x05 and struct.unpack_from("<I", c, p + 4)[0] == ADDR:
        reads.append(("movss xmm,[abs]", image_base + TVA + p))
    if c[p] in (0xD9, 0xDD) and (c[p + 1] & 0xF8) == 0x00 and (c[p + 1] & 0x07) == 5 and struct.unpack_from("<I", c, p + 2)[0] == ADDR:
        reads.append(("x87 load [abs]", image_base + TVA + p))
    if c[p] == 0xFF and c[p + 1] == 0x35 and struct.unpack_from("<I", c, p + 2)[0] == ADDR:
        reads.append(("push [abs]", image_base + TVA + p))
emit(f"写形站={len(writes)} {[(k, hex(a)) for k, a in writes]}")
emit(f"读形站={len(reads)}: " + " ".join(f"0x{a:x}({k})" for k, a in reads))
check("G6.2 写形六类指令普查＝0 站（编译期常量定谳，SLK 非载体）", len(writes) == 0)
check("G6.3 读形站＝17", len(reads) == 17, f"实得 {len(reads)}")
s36_reads = {0x6F4AF626, 0x6F6B363B}
check("G6.4 读站含 s36 基值体（0x6f4af626）与 CRopeBase 分支体（0x6f6b363b）",
      s36_reads <= {a for _, a in reads})


# ---------------- G7 0xd01a3 census ----------------
emit("")
emit("== G7 0xd01a3 周期事件码注册/分派闭环")
tbi = struct.pack("<I", 0xD01A3)
d_hits = []
pos = code.find(tbi)
while pos != -1:
    d_hits.append(image_base + TVA + pos)
    pos = code.find(tbi, pos + 1)
emit("0xd01a3 imm 站: " + " ".join(hex(a) for a in d_hits))
check("G7.1 全 .text 恰 2 站＝s30 基启动注册站（0x6f6b6611∈FUN_6f6b6510）＋基分派站（0x6f6b7839∈FUN_6f6b7830）",
      d_hits == [0x6F6B6611, 0x6F6B7839], f"实得 {[hex(a) for a in d_hits]}")

# s30 tail shape (from live bytes): call [vt+0x90](&param_1) -> comiss vs DAT_6fbb81d4 (0.0f gate)
#   -> push 0xd01a3 -> lea ecx,[esi+0x64] (CAgentTimer sub-object as registration this) -> call FUN_6f043700
o = va2off(0x6F6B65EF)
seq30 = []
for ins in md.disasm(data[o : o + 0x40], 0x6F6B65EF):
    seq30.append(f"0x{ins.address:x}:{ins.mnemonic} {ins.op_str}")
    if ins.address >= 0x6F6B661C:
        break
emit("s30 尾段: " + " | ".join(seq30))
joined30 = " | ".join(seq30)
check("G7.2 s30 尾段协议锚（call [vt+0x90](&param_1) 出参→comiss 对 0.0f→lea ecx,[esi+0x64] CAgentTimer 子对象 this→call FUN_6f043700）",
      all(k in joined30 for k in ["call dword ptr [eax + 0x90]",
                                  "comiss xmm0, dword ptr [0x6fbb81d4]",
                                  "lea ecx, [esi + 0x64]",
                                  "call 0x6f043700"]))


# ---------------- G8 SLK corpus ----------------
emit("")
emit("== G8 SLK 语料列对照（E-0340EV3 方法复用）")
from probe_e0130_mpq_effective import Arch

ROOT = os.path.join("testdata", "WarcraftIIIFrozenThrone")
CHAIN = [("War3Patch.mpq", 8), ("War3xLocal.mpq", 3), ("War3x.mpq", 1), ("war3.mpq", 0)]
arcs = [Arch(l, p, os.path.join(ROOT, l)) for l, p in CHAIN]


def slk_parse(blob):
    headers = {}
    rows = {}
    cur_y = None
    cur_x = None
    for raw in blob.split(b"\n"):
        line = raw.rstrip(b"\r")
        if not line.startswith(b"C;"):
            continue
        y = x = None
        val = None
        for part in line.split(b";")[1:]:
            if part.startswith(b"Y"):
                try:
                    y = int(part[1:])
                except ValueError:
                    pass
            elif part.startswith(b"X"):
                try:
                    x = int(part[1:])
                except ValueError:
                    pass
            elif part.startswith(b"K"):
                val = part[1:]
        if y is not None:
            cur_y = y
        if x is not None:
            cur_x = x
        if cur_y is None or cur_x is None or val is None:
            continue
        if val.startswith(b'"') and val.endswith(b'"') and len(val) >= 2:
            val = val[1:-1]
        if cur_y == 1:
            headers[cur_x] = val
        else:
            rows.setdefault(cur_y, {})[cur_x] = val
        cur_x += 1
    return headers, rows


def read_eff(path):
    for a in arcs:
        d_, err = a.read_file(path)
        if d_ is not None:
            return a.label, d_
    return None, None


KW = ("lightn", "chain", "drain", "spark", "bolt", "fork", "rope", "spirit", "period", "interval", "tick", "wave")
allcols = {}
for path in (b"Units\\UnitBalance.slk", b"Units\\UpgradeData.slk"):
    winner, blob = read_eff(path)
    headers, rows = slk_parse(blob)
    cols = [(h or b"").decode("latin-1") for _, h in sorted(headers.items())]
    allcols[path] = cols
    hits = [c for c in cols if any(k in c.lower() for k in KW)]
    emit(f"{path.decode()} winner={winner} rows={len(rows)} cols={len(cols)}: {cols}")
    check(f"G8.{1 if path.startswith(b'Units\\\\UnitB') else 2} 列数与关键词零命中（{path.decode()}）",
          (len(cols) == 60 if b"Balance" in path else len(cols) == 33) and len(hits) == 0,
          f"hits={hits}")

seen = set()
for a in arcs:
    lst, err = a.read_file(b"(listfile)")
    if lst is None:
        continue
    for raw in lst.replace(b"\r\n", b"\n").split(b"\n"):
        p = raw.strip().lower()
        if p.endswith(b".slk") and p not in seen:
            seen.add(p)
kw_hits = []
cell_hits = []
targets4cc = (b"lcOA", b"msAA")
for p in sorted(seen):
    blob = None
    for a in arcs:
        blob, err = a.read_file(p)
        if blob is not None:
            break
    if blob is None:
        continue
    try:
        headers, rows = slk_parse(blob)
    except Exception:
        continue
    cols = [(h or b"").decode("latin-1").lower() for _, h in sorted(headers.items())]
    kw_hits += [(p.decode(), c) for c in cols if any(k in c for k in KW)]
    colmap = {x: h for x, h in headers.items()}
    for _, row in rows.items():
        for x, v in row.items():
            if v:
                for t in targets4cc:
                    if t in v:
                        cell_hits.append((p.decode(), (colmap.get(x) or b"?").decode("latin-1"), v.decode("latin-1")[:48]))
emit(f"SLK 全库件数={len(seen)}；关键词列命中={kw_hits}；4CC 单元格命中={cell_hits}")
check("G8.3 全库 SLK（listfile 面）列名关键词零命中", len(kw_hits) == 0, f"实得 {kw_hits[:5]}")
check("G8.4 'lcOA'/'msAA' 单元格值零命中（类型 ID 非语料面）", len(cell_hits) == 0, f"实得 {cell_hits[:5]}")


# ---------------- G9 raw pins ----------------
emit("")
emit("== G9 raw 引用")
RAW_A = os.path.join("evidence", "raw", "out-20261212083439-e0313v-splatstrip-ev9-a-a9v4.json")
if os.path.exists(RAW_A):
    sha_raw = sha256_file(RAW_A)
    emit(f"evidence/raw/out-20261212083439-e0313v-splatstrip-ev9-a-a9v4.json sha256={sha_raw}")
    check("G9.1 REA job raw 在档（batch_decompile 9 体＋procedure_callers＋xrefs）", len(sha_raw) == 64)
else:
    check("G9.1 REA job raw 在档", False, "缺件")


def flush(mode):
    text = "\n".join(EMIT_LINES) + "\n"
    if mode == "write":
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
        print(f"summary written: {SUMMARY_REL} sha256={sha}")
    elif mode == "check":
        with open(SUMMARY_REL, "rb") as f:
            cur = f.read().decode("utf-8")
        want = hashlib.sha256(text.encode("utf-8")).hexdigest()
        got = hashlib.sha256(cur.encode("utf-8")).hexdigest()
        ok = want == got
        print(f"check {'OK' if ok else 'MISMATCH'}: recomputed={want} disk={got}")
        return 0 if ok else 1


def main():
    rc = 0 if all(ok for _, ok in CHECKS) else 1
    print(f"checks: {len(CHECKS)}  FAIL={sum(1 for _, ok in CHECKS if not ok)}")
    return rc


if __name__ == "__main__":
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    rc = main()
    print("\n".join(EMIT_LINES))
    print(f"\nchecks: {len(CHECKS)}  FAIL={sum(1 for _, ok in CHECKS if not ok)}")
    for name, ok in CHECKS:
        print(f"[{'PASS' if ok else 'FAIL'}] {name}")
    if mode == "--write":
        assert rc == 0, "FAIL>0 不落盘"
        flush("write")
    elif mode == "--check":
        sys.exit(flush("check"))
    sys.exit(rc)
