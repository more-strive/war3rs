# -*- coding: utf-8 -*-
"""LOADCHAIN-EV5 装载会话执行链余项取证探针（2026-12-12；E-0338 增补 LOADCHAIN-EV5）。

用法：
  python -I evidence/parsers/probe_e0338ev5_loadchain_ev5.py          # 打印并自检（FAIL=0 才可 --write）
  python -I evidence/parsers/probe_e0338ev5_loadchain_ev5.py --write  # 落盘摘要（LF）
  python -I evidence/parsers/probe_e0338ev5_loadchain_ev5.py --check  # 校验盘面摘要字节一致

面（零桥 capstone＋在库 raw e109c 域写断言；零 REA job〔EV2/EV3 先例：空洞为字节级，capstone
覆盖；在库伪码/体全录即引零重证〕、零 crates/、零 War3.exe 启动/attach、零运行期探针、
零视觉判读）：
  S1 FUN_6f281770 体级（NetGlue 下载初始化核＝E-0338 G3-2 上游宿主；E-0109 e109c 伪码在档
     即引，本窗补汇编字节面）：extent/全调用站序/门拓扑（门1-5 败→0x6f2818d8 错误支，
     门6-7 败→0x6f2818e5 静默出）/错误支 FUN_6f30e9c0(ecx=7,edx=0,[this+0x2c])/旗标字
     rec+0x34 双位提取 neg-sbb 形→FUN_6f282b40(bool{bit4,18,22},0,bit18)/fire 事件栈
     {vt=0x6f9754bc(CNetGlueGameSetup::CEventChangeGameSetup),0,0,0}→[this vt+0x10](槽4)/
     this=ECX 入口继承面（caller FUN_6f284140 站前零 ECX 写）/E8 恰 1 站 0x6f284193。
  S2 FUN_6f1c2a90 字节面（对局结束 UI 入口；E-0177 体全录在档即引，补 FUN_6f1c2330 调用
     站与 +0x324 门站钉）：E8={0x6f2ee615∈FUN_6f2ee590}+E9 尾跳 {0x6f1c2a7f∈FUN_6f1c2a10}
     ＝双 caller 字节落位；+0x2fc thunk 门三站；+0x324 门 0x6f1c2b0a→FUN_6f1c2330 站
     0x6f1c2b15→尾 FUN_6f771125。
  S3 FUN_6f2c6d60 体级（SS case0xd 退场/再战；E-0126 case-d 流在档即引，补全体汇编＋勘补
     早退支）：extent/census E8={0x6f2d2a28∈DISPATCH_SCORE_SCREEN FUN_6f2d2950,
     0x6f2d79a0∈槽21 FUN_6f2d7970}；头序 FUN_6f30d630→FUN_6f7c0c20([esi+0x26c],0)→
     FUN_6f09dd80；DAT_6fbe4238 门；==0 支 FUN_6f33d270(1)→尾跳 FUN_6f2e2790；!=0 支
     旗 _DAT_6fb662e8 &=~1→FUN_6f1c2330→**返 0 裸 ret（E-0126 未录早退支，勘补）**→
     旗|=1→FUN_6f1c1cb0(ecx=1,{1,0})→FUN_6f2e2790→ecx=1 尾跳 FUN_6f33d270。
  S4 FUN_6f1c2330（开战提交，E-0231 事实B/C 在档）caller census＝E8 恰 3
     {0x6f1c2b15∈FUN_6f1c2a90, 0x6f284863∈FUN_6f2847f0, 0x6f2c6d9d∈FUN_6f2c6d60}
     ＝E-0338 G2 三 caller 字节落位。
  S5 引证对拍（零重证，仅基线一致性）：FUN_6f056e00 头 16 字节＝E-0141 指令级转录 join；
     FUN_6f2d8500 E8/E9 零＋dword 恰 1=0x6f9843d0＝MENU-EV21 A13/A14/A19 join。

输出确定性（capstone 线性解码、同字节同输出）；期望值全部来自本二进制字节与在库
raw/摘要，不取自产品实现输出。raw：
  evidence/raw/out-20261111065749-e109c-netcore-s6wt.json
  （sha256 6394b3ec0d9ef1bd1e4dee4795bf8bb661867daec9dca50133f04035fc65dae6）
"""
import hashlib
import importlib.util
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

_spec_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py")
_spec = importlib.util.spec_from_file_location("cells", _spec_path)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW_109C = os.path.join("evidence", "raw", "out-20261111065749-e109c-netcore-s6wt.json")
RAW_109C_SHA = "6394b3ec0d9ef1bd1e4dee4795bf8bb661867daec9dca50133f04035fc65dae6"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0338ev5-loadchain-ev5.txt")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def js(x):
    return json.dumps(x, ensure_ascii=False)


img = C.Img(GAME)
md = img.md


def disasm(entry, end):
    pos = img.va2off(entry)
    va = entry
    out = []
    while pos < img.va2off(end):
        ins = next(iter(md.disasm(img.data[pos:pos + 16], va)), None)
        if ins is None:
            break
        out.append((va, ins.mnemonic, ins.op_str.strip(), ins.size, ins.bytes.hex()))
        pos += ins.size
        va += ins.size
    return out


def body_seq(entry):
    """函数体至终端 ret（后随 int3 填充）的线性指令序列。"""
    end_off, _ = img.func_range(entry)
    end = img.off2va(end_off) or entry
    seq = disasm(entry, end)
    term = None
    for i, (va, mn, ops, sz, by) in enumerate(seq):
        if mn == "ret" and i + 1 < len(seq) and seq[i + 1][1] == "int3":
            term = i
            break
    if term is None:
        term = len(seq) - 1
    return seq[:term + 1]


def call_sites_of(target):
    hits = []
    for name, vaddr, _vsize, rawptr, rawsize, _ch in img.secs:
        if name != ".text":
            continue
        blob = img.data[rawptr:rawptr + rawsize]
        pos = 0
        while True:
            k = blob.find(b"\xe8", pos)
            if k == -1:
                break
            va = vaddr + k
            b = blob[k:k + 5]
            if len(b) == 5 and va + 5 + int.from_bytes(b[1:5], "little", signed=True) == target:
                hits.append(va)
            pos = k + 1
    return hits


def jmp_sites_of(target):
    hits = []
    for name, vaddr, _vsize, rawptr, rawsize, _ch in img.secs:
        if name != ".text":
            continue
        blob = img.data[rawptr:rawptr + rawsize]
        pos = 0
        while True:
            k = blob.find(b"\xe9", pos)
            if k == -1:
                break
            va = vaddr + k
            b = blob[k:k + 5]
            if len(b) == 5 and va + 5 + int.from_bytes(b[1:5], "little", signed=True) == target:
                hits.append(va)
            pos = k + 1
    return hits


def dword_refs_of(target):
    pat = struct.pack("<I", target)
    hits = []
    for name, vaddr, _vsize, rawptr, rawsize, _ch in img.secs:
        blob = img.data[rawptr:rawptr + rawsize]
        pos = 0
        while True:
            k = blob.find(pat, pos)
            if k == -1:
                break
            hits.append((name, vaddr + k))
            pos = k + 1
    return hits


def bytes_at(va, n):
    o = img.va2off(va)
    return img.data[o:o + n]


def rd_bytes(pe, va, n):
    for _name, vaddr, _vsize, rawptr, rawsize, _ch in pe.secs:
        lo = vaddr
        if lo <= va and va + n <= lo + rawsize:
            k = va - lo
            return pe.data[rawptr + k:rawptr + k + n]
    return None


def rel_target(pe, va):
    b = rd_bytes(pe, va, 5)
    if b is None or b[0] not in (0xE8, 0xE9):
        return None
    return va + 5 + struct.unpack("<i", b[1:5])[0]


def census(pe, target):
    hits = []
    for name, vaddr, _vsize, rawptr, rawsize, _ch in pe.secs:
        if name != ".text":
            continue
        blob = pe.data[rawptr:rawptr + rawsize]
        pos = 0
        while True:
            k = blob.find(b"\xe8", pos)
            if k == -1:
                break
            va = vaddr + k
            if rel_target(pe, va) == target:
                hits.append(va)
            pos = k + 1
    return hits


emit("=" * 72)
emit("LOADCHAIN-EV5 装载会话执行链余项（E-0338 增补；菜单台账 R204）")
emit("=" * 72)

# ── G0 身份 ──────────────────────────────────────────────────────────────
game_sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
check("G0.game-sha256", game_sha == GAME_DLL_SHA256, game_sha)
raw_sha = hashlib.sha256(open(RAW_109C, "rb").read()).hexdigest()
check("G0.raw-e109c-sha256", raw_sha == RAW_109C_SHA, raw_sha)

# ── S1 FUN_6f281770 体级 ────────────────────────────────────────────────
NETGLUE = 0x6F281770
seq = body_seq(NETGLUE)
emit("")
emit("── S1 FUN_6f281770 NetGlue 下载初始化核（G3-2 上游宿主）体级 ──")
check("S1.extent-head", seq[0][0] == NETGLUE and seq[0][4] == "55",
      f"{hex(seq[0][0])} {seq[0][4]}")
check("S1.extent-tail-ret4", seq[-1][0] == 0x6F2818FF and seq[-1][2] == "4" and seq[-1][1] == "ret",
      f"{hex(seq[-1][0])} ret {seq[-1][2]}")
check("S1.insn-count", len(seq) == 105, f"{len(seq)} 条")

DIRECT_CALLS = [
    (0x6F2817B8, 0x6F287020), (0x6F2817DA, 0x6F30F560), (0x6F2817E7, 0x6F30DA70),
    (0x6F281800, 0x6F283400), (0x6F281813, 0x6F282FC0), (0x6F281826, 0x6F282140),
    (0x6F281836, 0x6F30E890), (0x6F281845, 0x6F282B20), (0x6F28186F, 0x6F282B40),
    (0x6F2818B6, 0x6F30DB40), (0x6F2818BF, 0x6F30DE80), (0x6F2818CA, 0x6F2800F0),
    (0x6F2818D1, 0x6F286A90), (0x6F2818E0, 0x6F30E9C0), (0x6F2818F7, 0x6F771125),
]
got_calls = [(va, int(ops, 16)) for va, mn, ops, sz, by in seq
             if mn == "call" and ops.startswith("0x6f")]
check("S1.call-stations", got_calls == DIRECT_CALLS,
      js([(hex(a), hex(b)) for a, b in got_calls]))
indirect = [(hex(va), by) for va, mn, ops, sz, by in seq if mn == "call" and not ops.startswith("0x6f")]
check("S1.indirect-fire-station", indirect == [("0x6f2818ae", "ff5010")],
      js(indirect) + " [vt+0x10] 槽4 fire")

# 门拓扑：门1-5 je → 0x6f2818d8（错误支）；门6 je / 门7 jne → 0x6f2818e5（静默出）
expect_gates = [
    (0x6F2817BF, "je", 0x6F2818D8), (0x6F2817EE, "je", 0x6F2818D8),
    (0x6F281807, "je", 0x6F2818D8), (0x6F28181A, "je", 0x6F2818D8),
    (0x6F28182D, "je", 0x6F2818D8),
    (0x6F28183D, "je", 0x6F2818E5), (0x6F28184C, "jne", 0x6F2818E5),
]
got_gates = [(va, mn, int(ops, 16))
             for va, mn, ops, sz_, by in seq if mn in ("je", "jne") and ops.startswith("0x6f")]
check("S1.gate-topology", got_gates == expect_gates,
      js([(hex(a), m, hex(t)) for a, m, t in got_gates])
      + " 门1-5→0x6f2818d8 错误支／门6-7→0x6f2818e5 静默出")

# 错误支：push [edi+0x2c]; xor edx,edx; lea ecx,[edx+7]; call FUN_6f30e9c0（ecx=7）
err_bytes = bytes_at(0x6F2818D8, 8)
check("S1.error-arm-ecx7", err_bytes.hex() == "ff772c33d28d4a07",
      err_bytes.hex() + " ＝push[this+0x2c];xor edx;lea ecx,[edx+7]→FUN_6f30e9c0(7,0,[this+0x2c])")

# 旗标字 rec+0x34（=[ebp-0x80]）双位提取 → FUN_6f282b40
flag_win = [(hex(va), mn, ops) for va, mn, ops, sz, by in seq
            if 0x6F281852 <= va <= 0x6F28186F]
expect_flag = [(hex(0x6F281852), "mov", "ecx, dword ptr [ebp - 0x80]"),
               (hex(0x6F281855), "mov", "eax, ecx"),
               (hex(0x6F281857), "and", "ecx, 0x400010"),
               (hex(0x6F28185D), "shr", "eax, 0x12"),
               (hex(0x6F281860), "and", "eax, 1"),
               (hex(0x6F281863), "neg", "ecx"),
               (hex(0x6F281865), "push", "eax"),
               (hex(0x6F281866), "sbb", "ecx, ecx"),
               (hex(0x6F281868), "neg", "ecx"),
               (hex(0x6F28186A), "push", "0"),
               (hex(0x6F28186C), "push", "ecx"),
               (hex(0x6F28186D), "mov", "ecx, edi"),
               (hex(0x6F28186F), "call", hex(0x6F282B40))]
check("S1.flag-extract-282b40", flag_win == expect_flag,
      js(flag_win) + " ＝rec+0x34→bool{bit4,18,22}/0/bit18")

# fire 事件栈：[-0x17c]=0x6f9754bc + 三零 dword
fire_win = [(hex(va), mn, ops) for va, mn, ops, sz, by in seq
            if 0x6F281874 <= va <= 0x6F2818AE]
expect_fire = [(hex(0x6F281874), "mov", "dword ptr [ebp - 0x178], 0"),
               (hex(0x6F28187E), "mov", "dword ptr [ebp - 0x174], 0"),
               (hex(0x6F281888), "mov", "dword ptr [ebp - 0x170], 0"),
               (hex(0x6F281892), "mov", "dword ptr [ebp - 0x17c], 0x6f9754bc"),
               (hex(0x6F28189C), "mov", "eax, dword ptr [edi]"),
               (hex(0x6F28189E), "lea", "ecx, [ebp - 0x17c]"),
               (hex(0x6F2818A4), "push", "ecx"),
               (hex(0x6F2818A5), "mov", "ecx, edi"),
               (hex(0x6F2818A7), "mov", "dword ptr [ebp - 4], 0"),
               (hex(0x6F2818AE), "call", "dword ptr [eax + 0x10]")]
check("S1.fire-event-stack", fire_win == expect_fire,
      js(fire_win) + " ＝事件{vt=0x6f9754bc,0,0,0}→[this vt+0x10] 槽4 fire（ecx=this）")

# post-fire 序：30db40→30de80→2800f0(玩家数)→286a90（ecx=[edi+0x2c]/edi）
post_win = [(hex(va), mn, ops) for va, mn, ops, sz, by in seq
            if 0x6F2818B1 <= va <= 0x6F2818D6]
expect_post = [(hex(0x6F2818B1), "mov", "esi, dword ptr [edi + 0x2c]"),
               (hex(0x6F2818B4), "mov", "ecx, esi"),
               (hex(0x6F2818B6), "call", hex(0x6F30DB40)),
               (hex(0x6F2818BB), "mov", "edx, esi"),
               (hex(0x6F2818BD), "mov", "cl, al"),
               (hex(0x6F2818BF), "call", hex(0x6F30DE80)),
               (hex(0x6F2818C4), "movzx", "eax, al"),
               (hex(0x6F2818C7), "mov", "ecx, edi"),
               (hex(0x6F2818C9), "push", "eax"),
               (hex(0x6F2818CA), "call", hex(0x6F2800F0)),
               (hex(0x6F2818CF), "mov", "ecx, edi"),
               (hex(0x6F2818D1), "call", hex(0x6F286A90)),
               (hex(0x6F2818D6), "jmp", hex(0x6F2818E5))]
check("S1.post-fire-chain", post_win == expect_post, js(post_win))

# this/arg 面：入口 mov edi,ecx + mov ecx,[ebp+8]；caller ECX 继承窗
entry_win = [(hex(va), mn, ops) for va, mn, ops, sz, by in seq
             if 0x6F28179D <= va <= 0x6F2817A2]
check("S1.this-arg-form", entry_win == [(hex(0x6F28179D), "mov", "edi, ecx"),
                                        (hex(0x6F28179F), "mov", "ecx, dword ptr [ebp + 8]"),
                                        (hex(0x6F2817A2), "mov", "byte ptr [ebp - 0xb4], 0")],
      js(entry_win) + " ＝this=ECX 入口；栈参 [ebp+8]→FUN_6f287020 的 ECX")

caller = body_seq(0x6F284140)
st_idx = [i for i, (va, mn, ops, sz, by) in enumerate(caller) if va == 0x6F284193][0]
pre = [(mn, ops) for va, mn, ops, sz, by in caller[:st_idx]]
check("S1.caller-ecx-inherit", ("call", hex(NETGLUE)) == (caller[st_idx][1], caller[st_idx][2])
      and not any(m == "call" for m, _o in pre)
      and not any(o.startswith("ecx") or o == "ecx, ecx" for _m, o in pre),
      "FUN_6f284140 站 0x6f284193 前零 call 零 ECX 写 ＝this=GS ECX 继承")
caller_win = [(hex(va), mn, ops) for va, mn, ops, sz, by in caller
              if 0x6F28417A <= va <= 0x6F284193]
expect_cw = [(hex(0x6F28417A), "mov", "eax, dword ptr [esi + 0x14]"),
             (hex(0x6F28417D), "mov", "dword ptr [edi + 0xa4], eax"),
             (hex(0x6F284183), "cmp", "eax, 1"),
             (hex(0x6F284186), "jne", hex(0x6F284221)),
             (hex(0x6F28418C), "add", "esi, 0x120"),
             (hex(0x6F284192), "push", "esi"),
             (hex(0x6F284193), "call", hex(NETGLUE))]
check("S1.caller-window", caller_win == expect_cw,
      js(caller_win) + " ＝[GS+0xa4]=[evt+0x14] 写＋kind==1 门＋栈参=param_1+0x120")

# 普查
e8 = census(img, NETGLUE)
e9 = jmp_sites_of(NETGLUE)
dw = dword_refs_of(NETGLUE)
check("S1.census", e8 == [0x6F284193] and e9 == [] and dw == [],
      f"E8={[hex(x) for x in e8]} E9={[hex(x) for x in e9]} DW={[(n, hex(a)) for n, a in dw]}"
      " ＝E8 恰 1 站∈FUN_6f284140（E-0109 GS 槽+0x2c 对合）")

# raw e109c 伪码域写断言（E-0109 伪码在档即引）
raw_txt = json.dumps(json.load(open(RAW_109C, encoding="utf-8")), ensure_ascii=False)
for marker in ["FUN_6f287020", "FUN_6f30da70", "FUN_6f283400", "FUN_6f282fc0",
               "FUN_6f282140", "FUN_6f30e890", "FUN_6f282b20", "FUN_6f282b40",
               "CNetGlueGameSetup::CEventChangeGameSetup::vftable",
               "FUN_6f30e9c0(in_ECX[0xb])", "FUN_6f771125"]:
    check("S1.raw109c." + marker, marker in raw_txt, "OK" if marker in raw_txt else "MISS")

# ── S2 FUN_6f1c2a90 字节面 ──────────────────────────────────────────────
GOMENTRY = 0x6F1C2A90
seq = body_seq(GOMENTRY)
emit("")
emit("── S2 FUN_6f1c2a90 对局结束 UI 入口（E-0177 体全录 join＋字节钉）──")
check("S2.extent", seq[0][0] == GOMENTRY and len(seq) >= 90 and seq[-1][1] == "ret",
      f"{hex(seq[0][0])}..{hex(seq[-1][0])} {len(seq)} 条")
e8 = census(img, GOMENTRY)
e9 = jmp_sites_of(GOMENTRY)
dw = dword_refs_of(GOMENTRY)
check("S2.census", e8 == [0x6F2EE615] and e9 == [0x6F1C2A7F] and dw == [],
      f"E8={[hex(x) for x in e8]} E9={[hex(x) for x in e9]} DW={len(dw)}"
      " ＝双 caller 字节落位（E8∈FUN_6f2ee590＝E-0177 caller②；E9∈FUN_6f1c2a10 尾跳＝caller①）")
thunk_sts = [hex(va) for va, mn, ops, sz, by in seq
             if mn == "call" and ops == hex(0x6F050D00)]
check("S2.thunk-6f050d00-stations", thunk_sts == ["0x6f1c2aad", "0x6f1c2ac1", "0x6f1c2ade"],
      js(thunk_sts) + " ＝+0x2fc thunk 门三站（FUN_6f050d00=jmp FUN_6f0516f0）")
gate_win = [(hex(va), mn, ops) for va, mn, ops, sz, by in seq
            if 0x6F1C2B0A <= va <= 0x6F1C2B29]
expect_gate = [(hex(0x6F1C2B0A), "cmp", "dword ptr [esi + 0x324], 0"),
               (hex(0x6F1C2B11), "jne", hex(0x6F1C2B2A)),
               (hex(0x6F1C2B13), "mov", "ecx, esi"),
               (hex(0x6F1C2B15), "call", hex(0x6F1C2330)),
               (hex(0x6F1C2B1A), "pop", "edi"),
               (hex(0x6F1C2B1B), "pop", "esi"),
               (hex(0x6F1C2B1C), "mov", "ecx, dword ptr [ebp - 4]"),
               (hex(0x6F1C2B1F), "xor", "ecx, ebp"),
               (hex(0x6F1C2B21), "call", hex(0x6F771125)),
               (hex(0x6F1C2B26), "mov", "esp, ebp"),
               (hex(0x6F1C2B28), "pop", "ebp"),
               (hex(0x6F1C2B29), "ret", "")]
check("S2.gate324-call-2330", gate_win == expect_gate,
      js(gate_win) + " ＝+0x324==0（未结束）→FUN_6f1c2330 直返（E-0177 读法字节钉）")

# ── S3 FUN_6f2c6d60 体级 ────────────────────────────────────────────────
SSEXP = 0x6F2C6D60
seq = body_seq(SSEXP)
emit("")
emit("── S3 FUN_6f2c6d60 SS case0xd 退场/再战（E-0126 case-d 流 join＋全体汇编＋勘补）──")
check("S3.extent", seq[0][0] == SSEXP and seq[0][4] == "56" and seq[-1][0] == 0x6F2C6DCC,
      f"{hex(seq[0][0])}..{hex(seq[-1][0])} {len(seq)} 条（push esi 入／尾 ret）")
e8 = census(img, SSEXP)
e9 = jmp_sites_of(SSEXP)
dw = dword_refs_of(SSEXP)
check("S3.census", e8 == [0x6F2D2A28, 0x6F2D79A0] and e9 == [] and dw == [],
      f"E8={[hex(x) for x in e8]} E9={[hex(x) for x in e9]} DW={len(dw)}"
      " ＝恰两站：0x6f2d2a28∈FUN_6f2d2950(DISPATCH_SCORE_SCREEN，E-0126 收口注记锚)"
      "／0x6f2d79a0∈FUN_6f2d7970(槽21 旁证，E-0126 事实⑨)")
head_win = [(hex(va), mn, ops) for va, mn, ops, sz, by in seq[:6]]
expect_head = [(hex(0x6F2C6D60), "push", "esi"),
               (hex(0x6F2C6D61), "mov", "esi, ecx"),
               (hex(0x6F2C6D63), "call", hex(0x6F30D630)),
               (hex(0x6F2C6D68), "push", "0"),
               (hex(0x6F2C6D6A), "lea", "ecx, [esi + 0x26c]"),
               (hex(0x6F2C6D70), "call", hex(0x6F7C0C20))]
check("S3.head-seq", head_win == expect_head, js(head_win)
      + " ＋FUN_6f09dd80@0x6f2c6d77（E-0126 头序字节钉）")
gate_b = bytes_at(0x6F2C6D7C, 6)
check("S3.gate-6fbe4238", gate_b.hex() == "8b0d3842be6f",
      gate_b.hex() + " ＝mov ecx,[0x6fbe4238]；test;jne 0x6f2c6d96")
arm0_win = [(hex(va), mn, ops) for va, mn, ops, sz, by in seq
            if 0x6F2C6D87 <= va <= 0x6F2C6D91]
expect_arm0 = [(hex(0x6F2C6D87), "mov", "ecx, 1"),
               (hex(0x6F2C6D8C), "call", hex(0x6F33D270)),
               (hex(0x6F2C6D91), "jmp", hex(0x6F2E2790))]
check("S3.arm-eq0", arm0_win == expect_arm0,
      js(arm0_win) + " ＝门==0 支 FUN_6f33d270(1)→尾跳 FUN_6f2e2790")
arm1_win = [(hex(va), mn, ops) for va, mn, ops, sz, by in seq
            if 0x6F2C6D96 <= va <= 0x6F2C6DCC]
expect_arm1 = [(hex(0x6F2C6D96), "and", "dword ptr [0x6fb662e8], 0xfffffffe"),
               (hex(0x6F2C6D9D), "call", hex(0x6F1C2330)),
               (hex(0x6F2C6DA2), "test", "eax, eax"),
               (hex(0x6F2C6DA4), "je", hex(0x6F2C6DCC)),
               (hex(0x6F2C6DA6), "or", "dword ptr [0x6fb662e8], 1"),
               (hex(0x6F2C6DAD), "mov", "edx, 1"),
               (hex(0x6F2C6DB2), "push", "0"),
               (hex(0x6F2C6DB4), "push", "1"),
               (hex(0x6F2C6DB6), "mov", "ecx, edx"),
               (hex(0x6F2C6DB8), "call", hex(0x6F1C1CB0)),
               (hex(0x6F2C6DBD), "call", hex(0x6F2E2790)),
               (hex(0x6F2C6DC2), "mov", "ecx, 1"),
               (hex(0x6F2C6DC7), "jmp", hex(0x6F33D270)),
               (hex(0x6F2C6DCC), "ret", "")]
check("S3.arm-ne0", arm1_win == expect_arm1,
      js(arm1_win)
      + " ＝旗&=~1→FUN_6f1c2330→返 0 裸 ret（E-0126 未录早退支＝勘补）→旗|=1→"
        "FUN_6f1c1cb0(ecx=1,{1,0})→FUN_6f2e2790→ecx=1 尾跳 FUN_6f33d270")
flag_bytes = bytes_at(0x6F2C6D96, 7)
check("S3.flag-and-bytes", flag_bytes.hex() == "8325e862b66ffe",
      flag_bytes.hex() + " ＝and dword [0x6fb662e8],0xfffffffe（离场旗清 bit0）")

# ── S4 FUN_6f1c2330 caller census ───────────────────────────────────────
BATTLE = 0x6F1C2330
emit("")
emit("── S4 FUN_6f1c2330 开战提交（E-0231 事实B/C 在档）caller census ──")
e8 = census(img, BATTLE)
e9 = jmp_sites_of(BATTLE)
check("S4.census", e8 == [0x6F1C2B15, 0x6F284863, 0x6F2C6D9D] and e9 == [],
      f"E8={[hex(x) for x in e8]} E9={[hex(x) for x in e9]}"
      " ＝恰三 caller 字节落位 {FUN_6f1c2a90, FUN_6f2847f0(就绪门，E-0231 事实B), FUN_6f2c6d60}"
      "＝E-0338 G2 三 caller 面闭")

# ── S5 引证对拍（零重证，仅基线一致性） ─────────────────────────────────
emit("")
emit("── S5 引证对拍（零重证；E-0141／MENU-EV21 join）──")
head = bytes_at(0x6F056E00, 16)
check("S5.6f056e00-head16", head.hex() == "558bec8b490885c974065de910000000",
      head.hex(" ") + " ＝E-0141 指令级转录 join（je 0x6f056e10→pop ebp;ret 8 空表直返／非空 jmp 6e20 续段）")
e8 = census(img, 0x6F2D8500)
e9 = jmp_sites_of(0x6F2D8500)
dw = dword_refs_of(0x6F2D8500)
check("S5.6f2d8500-join", e8 == [] and e9 == [] and dw == [(".rdata", 0x6F9843D0)],
      f"E8={len(e8)} E9={len(e9)} DW={[(n, hex(a)) for n, a in dw]}"
      " ＝MENU-EV21 A13/A14/A19 join（CSkirmish 主虚表 0x6f9843a4+0x2c=槽11）")

# ── 汇总 ────────────────────────────────────────────────────────────────
n_fail = sum(1 for _n, ok, _d in CHECKS if not ok)
emit("")
emit(f"TOTAL {len(CHECKS)} checks, {n_fail} FAIL")

print("\n".join(EMIT_LINES))

if mode := ("check" if "--check" in sys.argv else ("write" if "--write" in sys.argv else "run")):
    if mode == "write":
        if n_fail:
            print(f"REFUSE --write: {n_fail} FAIL")
            sys.exit(1)
        text = "\n".join(EMIT_LINES) + "\n"
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE", SUMMARY_REL, hashlib.sha256(text.encode("utf-8")).hexdigest())
    elif mode == "check":
        text = "\n".join(EMIT_LINES) + "\n"
        disk = open(SUMMARY_REL, "rb").read().decode("utf-8")
        same = disk == text
        print("CHECK", "SAME" if same else "DIFF",
              hashlib.sha256(text.encode("utf-8")).hexdigest())
        if not same:
            sys.exit(1)

if n_fail:
    sys.exit(1)
