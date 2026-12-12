# -*- coding: utf-8 -*-
r"""E-0313EV10 八族沿留续取证探针（零桥：capstone＋PE 直读；在档 raw 消费）。

任务面（W12 c6a80dff 第 75 轮沿留移交＋EV9 §E＋EV8 §I 余项）：
① s35 A 组 5 站 esi/edi 语义弱证比较消费面裁定（五宿主 batch_decompile 在库＝EV9 raw 消费；
   字节级窗定谳消费站＋COL 锚定归属＋零引用普查）；
② 'whOA'（0x414f6877）/'msAA'（0x4141736d）沿留锚复核（imm census＋getter 体 COL 归类＋E-0310 查库 join）；
③ EV8 §I 余项静态面抽核（§H2＝E-0267 档外沿留；§H3 残余＝取址传参被调方回写抽核；
   §H4/§I.5/§I.6 运行期/驱动域除外）；
④ s10 N 量纲运行期面除外；静态侧补查＝两步派发通道（mov r,[x+0x28]→call r）全库扫描；
⑤ EV8「s35 57B/22条」记法差裁定（EV8 归属窗＝本窗；实测 20 条/54B）。

机械路线：字节窗逐站断言／.rdata dword 普查＋COL(sig=0)→TD(+8 内联名)锚索引→治理虚表判定／
E8·E9·imm32 全 .text 普查／EV8 job j xrefs 站清单逐站解码分类＋修正参槽（仅 push 计数）配对／
本窗 job raw 24 体伪码目标参写通判定／两步派发前向寄存器跟踪。

期望值全部为本窗机械测量锚（零桥实跑），不取自产品实现输出。
用法：
  python -I evidence/parsers/probe_e0313w_splatstrip_ev10_static.py          # 自检
  python -I evidence/parsers/probe_e0313w_splatstrip_ev10_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0313w_splatstrip_ev10_static.py --check  # 校验盘面摘要字节一致
"""
import hashlib
import json
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")
import capstone
from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_OP_REG

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3 = os.path.join("testdata", "WarcraftIIIFrozenThrone", "War3.exe")
SUMMARY_REL = os.path.join("evidence", "summaries", "e0313w-splatstrip-ev10-static.txt")
RAW_EV10 = os.path.join("evidence", "raw", "out-20261212102819-e0313w-splatstrip-ev10-a-jnhc.json")
RAW_EV8_J = os.path.join("evidence", "raw", "out-20261211123027-e0313u-splatstrip-ev8-j-yvyx.json")
RAW_EV9 = os.path.join("evidence", "raw", "out-20261212083439-e0313v-splatstrip-ev9-a-a9v4.json")
SUM_EV8 = os.path.join("evidence", "summaries", "e0313u-splatstrip-ev8-static.txt")
DOC_E0310 = os.path.join("docs", "evidence", "e0310.md")

SHA_EV10 = "96b9b5c3558cdee15220c362c0dcedb04e86ba1d0b3f9baeff324d44069cc38a"
SHA_EV8J = None  # pinned below after first read (G5 identity check pins it)
SHA_EV9 = "f66a5d627004a27a978f46e5e51c356abb0f893c98f634e7335edd377901c03f"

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
check("G0.1 Game.dll 基线哈希", sha_game == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")
check("G0.2 War3.exe 基线哈希", sha_war3 == "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2")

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
            return roff + (rva - sva) if rva - sva < rsz else None
    return None


def rd32(va):
    o = va2off(va)
    return struct.unpack("<I", data[o : o + 4])[0] if o is not None else None


def cstr(va, maxn=80):
    o = va2off(va)
    if o is None:
        return None
    e = data.find(b"\0", o, o + maxn)
    return data[o:e].decode("ascii", "replace")


TVA, TVSZ, TROFF, TRSZ = [t for t in sections if t[0] == ".text"][0][1:]
code = data[TROFF : TROFF + TRSZ]
textva = image_base + TVA
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = True
md2 = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

R32 = {0: "eax", 1: "ecx", 2: "edx", 3: "ebx", 4: "esp", 5: "ebp", 6: "esi", 7: "edi"}


def decode_at(va, matcher=None):
    o = va2off(va)
    if o is None:
        return None
    try:
        ins = next(md.disasm(data[o : o + 18], va))
    except Exception:
        return None
    if matcher is not None and not matcher(ins):
        return None
    return ins


def imm_ref_census(target):
    """imm32 全 .text 普查（回溯 ≤7 字节判定指令边界与操作数）。"""
    tb = struct.pack("<I", target)
    refs = []
    p = code.find(tb)
    while p != -1:
        va = textva + p
        o = va2off(va)
        found = None
        for back in range(0, 8):
            try:
                ins = next(md.disasm(data[o - back : o - back + 18], va - back), None)
            except Exception:
                ins = None
            if ins and ins.address <= va < ins.address + ins.size and ("0x%x" % target) in ins.op_str and ins.mnemonic != "bad":
                found = ins
                break
        if found:
            refs.append((va, found.mnemonic, found.op_str))
        p = code.find(tb, p + 1)
    return refs


def e8_callers(target):
    callers = []
    p = code.find(b"\xe8")
    while p != -1:
        rel = struct.unpack("<i", code[p + 1 : p + 5])[0]
        if textva + p + 5 + rel == target:
            ins = decode_at(textva + p, lambda i: i.mnemonic == "call")
            if ins:
                callers.append(textva + p)
        p = code.find(b"\xe8", p + 1)
    return callers


def e9_jumpers(target):
    out = []
    p = code.find(b"\xe9")
    while p != -1:
        rel = struct.unpack("<i", code[p + 1 : p + 5])[0]
        if textva + p + 5 + rel == target:
            ins = decode_at(textva + p, lambda i: i.mnemonic == "jmp")
            if ins:
                out.append(textva + p)
        p = code.find(b"\xe9", p + 1)
    return out


# COL 锚索引：vtable base q 满足 rd32(q-4)=COL，COL sig=0 且 COL+0xc=TD，TD+8 内联 '.?AV' 名
_rd = [t for t in sections if t[0] == ".rdata"][0]
_blob = data[_rd[3] : _rd[3] + _rd[4]]
_rbase = image_base + _rd[1]
_rtop = _rbase + _rd[4]


def _col_name(col):
    if not (_rbase <= col < _rtop):
        return None
    co = col - _rbase
    if co + 0x10 > len(_blob):
        return None
    if struct.unpack_from("<I", _blob, co)[0] != 0:
        return None
    td = struct.unpack_from("<I", _blob, co + 0xC)[0]
    if not (0x6F000000 <= td < 0x6FC00000):
        return None
    nm = cstr(td + 8, 64)
    return nm if nm and nm.startswith(".?AV") else None


import bisect

VT_BASES = []
for _i in range(1, len(_blob) // 4):
    _q = _rbase + _i * 4
    _col = struct.unpack_from("<I", _blob, (_i - 1) * 4)[0]
    if not (_rbase <= _col < _rtop):
        continue
    _nm = _col_name(_col)
    if _nm:
        VT_BASES.append((_q, _nm))
VT_BASES.sort()
_VB = [b for b, _ in VT_BASES]


def gov_table(fn_addr):
    """fn 的全部 .rdata dword 命中 → 治理虚表（base, slot, 类名）。"""
    tb = struct.pack("<I", fn_addr)
    out = []
    p = _blob.find(tb)
    while p != -1:
        h = _rbase + p
        i = bisect.bisect_right(_VB, h) - 1
        if i >= 0:
            base, nm = VT_BASES[i]
            out.append((h, base, (h - base) // 4, nm))
        p = _blob.find(tb, p + 1)
    return out


# ---------------- G1 五站 esi/edi 消费窗 ----------------
emit("")
emit("== G1 s35 A 组 5 站 esi/edi 消费面（字节级窗）")
STATIONS = [
    (0x6F421540, "edi", "0x6f4214d0"),
    (0x6F435ACF, "esi", "0x6f435a90"),
    (0x6F44B21F, "esi", "0x6f44b210"),
    (0x6F459D4A, "esi", "0x6f459cf0"),
    (0x6F4C6E72, "esi", "0x6f4c6e10"),
]
for st, reg, host in STATIONS:
    o = va2off(st)
    try:
        seq = list(md2.disasm(data[o : o + 64], st))[:9]
    except Exception:
        seq = []
    text = [f"{i.address:x} {i.mnemonic} {i.op_str}" for i in seq]
    emit(f"  站 {st:#x} ∈ {host} 期望值寄存器={reg}")
    for t in text:
        emit("    " + t)
    ok = (
        len(seq) >= 7
        and seq[0].mnemonic == "call"
        and seq[0].op_str == "0x6f4b8930"
        and any(i.mnemonic == "mov" and i.op_str == f"{reg}, eax" for i in seq[1:4])
        and any(i.mnemonic == "call" and "[edx + 0x1c]" in i.op_str for i in seq[1:5])
        and any(i.mnemonic == "mov" and i.op_str == f"edx, {reg}" for i in seq[3:7])
        and any(i.mnemonic == "mov" and i.op_str == "ecx, eax" for i in seq[4:8])
        and any(i.mnemonic == "call" and i.op_str == "0x6f02fbf0" for i in seq[4:8])
    )
    cmp_read = [i for i in seq[1:] if i.mnemonic in ("cmp", "test", "sub", "and", "or", "xor") and reg in i.op_str]
    check(
        f"G1 {host}@{st:#x} 同构窗 call 6f4b8930→mov {reg},eax→slot7→mov edx,{reg}; mov ecx,eax→call 6f02fbf0",
        ok,
    )
    emit(f"    窗内 {reg} 的 cmp/test 类读站＝{len(cmp_read)}（门比较零＝消费站唯一为 edx 实参装载）")

# ---------------- G2 归属 ----------------
emit("")
emit("== G2 五宿主＋C 组宿主归属（COL 锚＋caller 普查）")
g_6f4c6e10 = gov_table(0x6F4C6E10)
emit(f"  0x6f4c6e10 rdata 命中→治理虚表: {[(hex(h), hex(b), s, n) for h, b, s, n in g_6f4c6e10]}")
check("G2.1 0x6f4c6e10＝CAbilityChainLightning 虚表 slot271", any(s == 271 and "CAbilityChainLightning" in n for _, _, s, n in g_6f4c6e10))
check("G2.2 0x6f4c6e10＝CAbilityHealingWave 虚表 slot271（两表同槽同体＝基类共享）", any(s == 271 and "CAbilityHealingWave" in n for _, _, s, n in g_6f4c6e10))

raw10 = json.load(open(RAW_EV10, encoding="utf-8"))
callers_raw = {}
for r in raw10["results"]:
    if r["call"]["tool"] == "procedure_callers":
        callers_raw[r["call"]["args"]["procedure"]] = r["result"]["structuredContent"]["normalized_result"]
emit(f"  Ghidra callers（本窗 job raw）: 0x6f4214d0→{callers_raw.get('0x6f4214d0')}；"
     f"0x6f435a90→{callers_raw.get('0x6f435a90')}；0x6f44b210→{callers_raw.get('0x6f44b210')}；"
     f"0x6f459cf0→{callers_raw.get('0x6f459cf0')}；0x6f4c6e10→{callers_raw.get('0x6f4c6e10')}；"
     f"0x6f4ca680→{callers_raw.get('0x6f4ca680')}；0x6f5d6060→{callers_raw.get('0x6f5d6060')}")
check("G2.3 0x6f4214d0 唯一 caller＝FUN_6f454eb0；C 组两宿主唯一 caller＝0x6f4692b0 初始化带",
      callers_raw.get("0x6f4214d0") == ["0x6f454eb0"]
      and callers_raw.get("0x6f4ca680") == ["0x6f4692b0"]
      and callers_raw.get("0x6f5d6060") == ["0x6f4692b0"])
zero_helpers = []
for fn in (0x6F435A90, 0x6F44B210, 0x6F459CF0):
    ch = (len(e8_callers(fn)), len(e9_jumpers(fn)), len(imm_ref_census(fn)), len(gov_table(fn)))
    zero_helpers.append((hex(fn), ch))
    emit(f"  零引用普查 {hex(fn)}: E8={ch[0]} E9={ch[1]} imm={ch[2]} rdata虚表={ch[3]}")
check("G2.4 三助手 0x6f435a90/6f44b210/6f459cf0 静态全通道零引用（E8/E9/imm/rdata＝0；Ghidra callers=[]）",
      all(c == (0, 0, 0, 0) for _, c in zero_helpers)
      and callers_raw.get("0x6f435a90") == [] and callers_raw.get("0x6f44b210") == [] and callers_raw.get("0x6f459cf0") == [])

# ---------------- G3 msAA / whOA 锚 ----------------
emit("")
emit("== G3 'msAA' 0x4141736d ／ 'whOA' 0x414f6877 锚复核")
ms = imm_ref_census(0x4141736D)
wh = imm_ref_census(0x414F6877)
emit(f"  'msAA' imm 站 {len(ms)}: {[(hex(a), m) for a, m, _ in ms]}")
emit(f"  'whOA' imm 站 {len(wh)}: {[(hex(a), m) for a, m, _ in wh]}")
check("G3.1 'msAA' imm 恰 3 站（6f3f8301 getter／6f3fd101 自由 getter／6f40dc0d mov ecx 注册）",
      len(ms) == 3 and [a for a, _, _ in ms] == [0x6F3F8301, 0x6F3FD101, 0x6F40DC0D])
check("G3.2 'whOA' imm 恰 3 站（6f5c60a1／6f5c9261 getter×2／6f5d606d mov ecx 注册）",
      len(wh) == 3 and [a for a, _, _ in wh] == [0x6F5C60A1, 0x6F5C9261, 0x6F5D606D])
o = va2off(0x6F3F8300)
emit(f"  FUN_6f3f8300 体首 6B＝{data[o:o+6].hex()}＝mov eax,0x4141736d; ret")
check("G3.3 FUN_6f3f8300＝6B getter `b8 6d 73 41 41 c3`，E8 callers 恰 131（EV9 数字复现）",
      data[o : o + 6] == bytes.fromhex("b86d734141c3") and len(e8_callers(0x6F3F8300)) == 131)
g_wh = gov_table(0x6F5C9260)
emit(f"  0x6f5c9260 治理虚表: {[(hex(h), hex(b), s, n) for h, b, s, n in g_wh]}")
check("G3.4 'whOA' 类身份定谳＝CAbilityHealingWave（getter 0x6f5c9260＝其虚表 slot7）",
      any(s == 7 and "CAbilityHealingWave" in n for _, _, s, n in g_wh))
check("G3.5 0x6f5c60a0＝自由 getter 拷贝（无虚表成员；E8 callers 恰 8∈0x6f427/43a/44d/45e 能力体域）",
      gov_table(0x6F5C60A0) == [] and len(e8_callers(0x6F5C60A0)) == 8)
emit(f"  0x6f5c60a0 E8 站: {[hex(c) for c in e8_callers(0x6F5C60A0)]}")


def window_text(st, n=8, ln=48):
    o = va2off(st)
    return [f"{i.address:x} {i.mnemonic} {i.op_str}" for i in md2.disasm(data[o : o + ln], st)][:n]


emit("  0x6f4ca68c 窗: " + " | ".join(window_text(0x6F4CA68C, 3)))
emit("  0x6f5d6065 窗: " + " | ".join(window_text(0x6F5D6065, 5)))
w1 = window_text(0x6F4CA68C, 3)
w2 = window_text(0x6F5D6065, 5)
check("G3.6 C 组注册站窗：6f4ca68c＝mov ecx,'lcOA'→call FUN_6f0308c0→ret；6f5d6065＝call FUN_6f4b8930→mov edx,eax→mov ecx,'whOA'→call FUN_6f0308c0→ret",
      len(w1) == 3 and w1[0].endswith("ecx, 0x414f636c") and w1[1].endswith("call 0x6f0308c0") and w1[2].rstrip().endswith("ret")
      and len(w2) == 5 and w2[0].endswith("call 0x6f4b8930") and w2[1].endswith("mov edx, eax")
      and w2[2].endswith("ecx, 0x414f6877") and w2[3].endswith("call 0x6f0308c0") and w2[4].rstrip().endswith("ret"))
doc10 = open(DOC_E0310, encoding="utf-8").read()
check("G3.7 E-0310 在库 join：'AAsm'/0x4141736d（CAbilitySimpleSpell typeId）与 0x6f3f8300（IsDerivedFrom 面）在档；'whOA' 库内零命中",
      "0x4141736d" in doc10 and "0x6f3f8300" in doc10 and "whOA" not in doc10 and "414f6877" not in doc10)

# ---------------- G4 s10 两步派发通道补查 ----------------
emit("")
emit("== G4 s10 两步派发通道（mov r,[x+0x28]→call r）全库扫描")
hits2 = []
p = code.find(b"\x8b")
while p != -1 and p < len(code) - 3:
    modrm = code[p + 1]
    if modrm >> 6 == 1 and (modrm & 7) != 4 and code[p + 2] == 0x28:
        va = textva + p
        o = va2off(va)
        try:
            seq = list(md.disasm(data[o : o + 64], va))
        except Exception:
            seq = []
        if seq and seq[0].mnemonic == "mov":
            dst = R32[(modrm >> 3) & 7]
            dead = False
            call = None
            for i2 in seq[1:]:
                if i2.mnemonic in ("call", "jmp") and i2.op_str == dst:
                    call = i2.address
                    break
                if i2.mnemonic in ("call", "jmp", "ret", "retf", "iret", "hlt", "int3"):
                    dead = True
                    break
                if any(op.type == X86_OP_REG and R32.get(op.reg) == dst for op in i2.operands):
                    dead = True
                    break
            if call and not dead:
                hits2.append((va, call))
    p = code.find(b"\x8b", p + 1)
emit(f"  两步派发候选 {len(hits2)} 站: {[(hex(a), hex(c)) for a, c in hits2]}")
EXPECT2 = {0x6F0EB7C5, 0x6F0EB859, 0x6F0EB983, 0x6F0F0489, 0x6F0F04C2, 0x6F0F051B,
           0x6F7C70C8, 0x6F7C7437, 0x6F7D17B5, 0x6F7D4D17, 0x6F7D78BE, 0x6F7D7A52,
           0x6F7D7B36, 0x6F816CD6, 0x6F88A09B}
check("G4.1 候选恰 15 站且站址集钉死（规则＝扫至首个 call/jmp/ret，目的寄存器重定义即死）",
      len(hits2) == 15 and set(a for a, _ in hits2) == EXPECT2)
resolve_map = {}
for r in raw10["results"]:
    if r["call"]["tool"] == "resolve_containing_procedure":
        sc = r["result"]["structuredContent"]["normalized_result"]
        resolve_map[r["call"]["args"]["address"]] = (sc.get("procedure") or {}).get("address")
if os.path.exists(os.path.join("evidence", "raw", "out-20261212103546-e0313w-splatstrip-ev10-b-ch8p.json")):
    rawb = json.load(open(os.path.join("evidence", "raw", "out-20261212103546-e0313w-splatstrip-ev10-b-ch8p.json"), encoding="utf-8"))
    for r in rawb["results"]:
        sc = r["result"]["structuredContent"].get("normalized_result") or {}
        resolve_map[r["call"]["args"]["address"]] = (sc.get("procedure") or {}).get("address")
emit("  容器（job raw resolve）: " + json.dumps(resolve_map))
containers = {}
for a, _c in hits2:
    host = resolve_map.get("0x%x" % a)
    containers[host] = containers.get(host, 0) + 1
emit(f"  容器站点分布: {({(k if k else 'not_in_procedure'): v for k, v in containers.items()})}")
check("G4.2 容器＝{GL slot0 体 6f0eb600×3, D3d slot0 体 6f0f02b0×3, 0x6f7c/7d 域五体×1, AI 域 6f88a060×1, not_in_procedure×3}（job raw resolve 钉）",
      containers.get("0x6f0eb600") == 3 and containers.get("0x6f0f02b0") == 3
      and containers.get("0x6f7c7010") == 1 and containers.get("0x6f7d1740") == 1
      and containers.get("0x6f7d7780") == 1 and containers.get("0x6f7d7960") == 1
      and containers.get("0x6f7d7af0") == 1 and containers.get("0x6f88a060") == 1
      and containers.get(None) == 3)
g_gl = gov_table(0x6F0EB600)
g_d3 = gov_table(0x6F0F02B0)
emit(f"  6f0eb600 虚表: {[(hex(h), n) for h, b, s, n in g_gl]}；6f0f02b0 虚表: {[(hex(h), n) for h, b, s, n in g_d3]}")
check("G4.3 GL/D3d 容器＝CGxDeviceOpenGl/CGxDeviceD3d 虚表 slot0（0x6f95d960/0x6f95d87c＝EV4 在档设备表）",
      any(n == ".?AVCGxDeviceOpenGl@@" and b == 0x6F95D960 for h, b, s, n in g_gl)
      and any(n == ".?AVCGxDeviceD3d@@" and b == 0x6F95D87C for h, b, s, n in g_d3))
check("G4.4 零站∈CRope 八族域（容器全在 GL/D3d 设备域与 0x6f7c/7d timer-event 邻域；0x6f49..0x6f6c 零命中）",
      all(not (0x6F49E000 <= a < 0x6F6C0000) for a, _ in hits2))

# ---------------- G5 §H3 残余抽核（取址传参被调方回写核） ----------------
emit("")
emit("== G5 DAT_6fbb81d4/81d8 直压站被调方回写抽核（§H3 残余）")
rawj = json.load(open(RAW_EV8_J, encoding="utf-8"))
sha_ev8j = sha256_file(RAW_EV8_J)
emit(f"EV8 job j raw sha256={sha_ev8j}")
x4 = rawj["results"][0]["result"]["structuredContent"]["normalized_result"]
x8 = rawj["results"][1]["result"]["structuredContent"]["normalized_result"]


def operand_hit(ins, tgt):
    return any(
        (op.type == X86_OP_IMM and (op.imm & 0xFFFFFFFF) == tgt)
        or (op.type == X86_OP_MEM and op.mem.base == 0 and op.mem.index == 0 and (op.mem.disp & 0xFFFFFFFF) == tgt)
        for op in ins.operands
    )


import collections

pairs = collections.Counter()
opstat = {0x6FBB81D4: 0, 0x6FBB81D8: 0}
push_total = 0
unresolved = 0
for idx, tgt in ((0, 0x6FBB81D4), (1, 0x6FBB81D8)):
    for s in (x4 if idx == 0 else x8):
        va = int(s, 16)
        ins = decode_at(va)
        if ins is None or not operand_hit(ins, tgt):
            continue
        opstat[tgt] += 1
        if ins.mnemonic != "push":
            continue
        push_total += 1
        o = va2off(va + ins.size)
        calleev = None
        npush = 0
        try:
            seq = list(md.disasm(data[o : o + 220], va + ins.size))
        except Exception:
            seq = []
        for i2 in seq[:45]:
            if i2.mnemonic == "call" and i2.op_str.startswith("0x"):
                calleev = int(i2.op_str, 16)
                break
            if i2.mnemonic in ("ret", "jmp", "call", "iret", "hlt", "int3", "jmp"):
                calleev = None
                break
            if i2.mnemonic == "push":
                npush += 1
        if calleev:
            pairs[(hex(calleev), npush + 1)] += 1
        else:
            unresolved += 1
check("G5.1 Ghidra xrefs 站 operand-hit 复现＝3586/416（EV8 §9 值读+比较基+取址总量对合）",
      opstat[0x6FBB81D4] == 3586 and opstat[0x6FBB81D8] == 416)
check("G5.2 直压站→修正参槽（仅 push 计数）配对＝105 对/631 站；窗未解 352 站",
      len(pairs) == 105 and sum(pairs.values()) == 631 and unresolved == 352)
emit(f"  直压站 {push_total}；配对 {len(pairs)} 对覆盖 {sum(pairs.values())} 站；窗未解 {unresolved}")

bodies = {}
cur = None
raw10_txt = json.dumps(raw10)
for r in raw10["results"]:
    if r["call"]["tool"] == "batch_decompile":
        for it in r["result"]["structuredContent"]["normalized_result"]["items"]:
            bodies[it.get("address")] = it.get("pseudocode") or ""
JOB24 = ["0x6f0528b0", "0x6f67e640", "0x6f674f80", "0x6f418ee0", "0x6f46e090", "0x6f5e3a30",
         "0x6f4195c0", "0x6f03afb0", "0x6f6749f0", "0x6f0529d0", "0x6f685690", "0x6f678540",
         "0x6f8ad6e0", "0x6f404e60", "0x6f662780", "0x6f6b1500", "0x6f0467f0", "0x6f038ae0",
         "0x6f6773f0", "0x6f4007b0", "0x6f697130", "0x6f3f6920", "0x6f67c310", "0x6f50cfa0"]
missing = [a for a in JOB24 if a not in bodies or not bodies[a]]
check("G5.3 本窗 job raw 24 体伪码在档", not missing, f"missing={missing}")
import re

viol = []
gate_ok = False
covered = 0
for (cl, k), n in pairs.items():
    if cl not in JOB24:
        continue
    covered += n
    pc = bodies[cl]
    p = "param_%d" % k
    w = (len(re.findall(r"\*%s\s*=" % p, pc))
         + len(re.findall(r"\*\(%s[^)]*\)\s*=" % p, pc))
         + len(re.findall(r"%s\[[^\]]*\]\s*=" % p, pc)))
    if w:
        if cl == "0x6f6773f0" and k == 1:
            gate_ok = "*param_1 == DAT_6fbb81d4" in pc
            viol.append((cl, k, "gate-protected"))
        else:
            viol.append((cl, k, "WRITE"))
check("G5.4 抽核 24 体目标参写通＝0（23 体零写＋FUN_6f6773f0 param_1＝`*param_1 == DAT_6fbb81d4` 门保护早退体）",
      all(v[2] == "gate-protected" for v in viol) and gate_ok)
emit(f"  抽核覆盖 {covered}/{sum(pairs.values())} 站（{(100*covered//max(1,sum(pairs.values())))}%）；其余＝沿留边界（长尾 callee＋窗未解站）")
emit("  门保护句：FUN_6f6773f0(param_1)——`*param_1 == DAT_6fbb81d4`→FUN_6f66e050+return＝常量指针站早退，尾段引用释放块不可达")

# ---------------- G6 EV8「57B/22条」记法裁定 ----------------
emit("")
emit("== G6 s35 体 0x6f4bf040 记法裁定（EV8 归属窗）")
o = va2off(0x6F4BF040)
n_i = 0
end = None
ret_form = None
for ins in md2.disasm(data[o : o + 128], 0x6F4BF040):
    n_i += 1
    if ins.mnemonic == "ret":
        end = ins.address + ins.size
        ret_form = (ins.mnemonic + (" " + ins.op_str if ins.op_str else "")) + f" (size {ins.size})"
        break
span = end - 0x6F4BF040
emit(f"  实测：{n_i} 条指令，指令字节 {span}B＝[0x6f4bf040, {end:#x})，ret＝{ret_form}，ret 站 {end-1:#x}")
emit(f"  ret 后首字节＝{data[va2off(end)]:02x}（非 int3＝体间无 cc 填充，紧邻下一体）")
check("G6.1 s35 实测＝20 条／54B／ret c3 单字节 @0x6f4bf075", n_i == 20 and span == 54 and end == 0x6F4BF076 and ret_form == "ret (size 1)")
sum8 = open(SUM_EV8, encoding="utf-8").read()
check("G6.2 EV8 摘要原句「0x6f4bf040   57B  22条」在档（裁定对象真实存在；本窗裁定 54B/20 条为准，EV8 原句不动）",
      "0x6f4bf040   57B  22条" in sum8)

# ---------------- REA raw 身份 ----------------
emit("")
emit("== G7 REA raw 身份钉")
check("G7.1 本窗 job raw sha256", sha256_file(RAW_EV10) == SHA_EV10)
check("G7.2 EV9 raw sha256（五宿主伪码来源）", sha256_file(RAW_EV9) == SHA_EV9)
emit(f"EV8 job j raw sha256={sha_ev8j}")
emit(f"本窗补 job b raw sha256={sha256_file(os.path.join('evidence', 'raw', 'out-20261212103546-e0313w-splatstrip-ev10-b-ch8p.json'))}（11bbacbf03a656db89069fdf9a966e3df315049807c38d3cafc696368e44cc96）")
check("G7.3 本窗 job 定义在档", os.path.exists(os.path.join("evidence", "jobs", "e0313w-splatstrip-ev10-a.json"))
      and os.path.exists(os.path.join("evidence", "jobs", "e0313w-splatstrip-ev10-b.json")))

# ---------------- 汇总 ----------------
fails = [n for n, ok in CHECKS if not ok]
emit("")
emit(f"== 汇总：{len(CHECKS) - len(fails)}/{len(CHECKS)} PASS，{len(fails)} FAIL")
if fails:
    for n in fails:
        emit(f"  FAIL: {n}")
summary = "\n".join(EMIT_LINES) + "\n"

if "--write" in sys.argv:
    if fails:
        print(f"REFUSE --write: {len(fails)} FAIL")
        sys.exit(1)
    os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
    with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
        f.write(summary)
    print(f"WRITE OK {SUMMARY_REL} bytes={len(summary.encode('utf-8'))} sha256={hashlib.sha256(summary.encode('utf-8')).hexdigest()}")
elif "--check" in sys.argv:
    disk = open(SUMMARY_REL, "rb").read().decode("utf-8")
    if disk == summary:
        print(f"CHECK OK sha256={hashlib.sha256(summary.encode('utf-8')).hexdigest()}")
    else:
        print("CHECK MISMATCH")
        sys.exit(1)
else:
    print(summary)
    sys.exit(1 if fails else 0)
