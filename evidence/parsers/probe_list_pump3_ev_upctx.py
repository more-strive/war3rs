# -*- coding: utf-8 -*-
"""LIST-PUMP3-EV 探针：转发对簇上游触发面＋置旗族 b7xx 真站谱＋slot14-24 安装面＋两间接面定谳
＋0x6f0a9390 全形与 32 站语境（R405 沿留①②③④）。

用法：
  python -I evidence/parsers/probe_list_pump3_ev_upctx.py          # 打印并自检
  python -I evidence/parsers/probe_list_pump3_ev_upctx.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_list_pump3_ev_upctx.py --check  # 校验盘面摘要字节一致

面（任务记录 .zcode/plans/list-pump3-ev-20261215.md；menu 台账 R405 沿留①②③④）：
  Q1 转发对簇上游＝.text 六路跳转表 0x6f296b34＋六转发器（9B e8+5d+c20400 簇）＋分发体
     0x6f296adc（栈参模式号 cmp 5/ja→jmp [模式*4+表]）＋分发目标族身份（0x6f298560/0x6f296d40
     双 Dispatcher 同形 cmp/ja/jmp 表＋S6 门 0x6f30e890 join）。
  Q2 置旗族 b7xx 真站谱（R405 六臂复验＋0x6f28c085∈FUN_6f28be80 bodies 权威＋0x6f297bb4∈fn
     0x6f297b80 packed claim）＋R405 slot21 extent 界勘正候选（fn 0x6f297830 packed 起点）
     ＋slot14-24 十一值全表（slot19 滚动条守卫臂/slot22 尾跳 slot21 同形）＋0x6f0ab3b0
     f32 比较原语＋0x6f297b70=COptionsMenu slot30 jmp-thunk。
  Q3 两间接面：0x6f56b6f0 真起点勘正（R405 0x6f56b6fc 为体内站址）＋'BuildingAngle' 归属
     撤回（imm 站全在界外）＋0x6f573b10←0x6f573c02 微壳（自递归措辞精化）。
  Q4 0x6f0a9390 全形 70B（[+0x200]/[+0x210]/[+0x214]/[+0x23c]=1 重建旗＋0x6f0bd630 通知）
     ＋32 站容器 claim/照录（HUD 带对合 e0223）。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll。
容器纪律：extent() 在 ret 后随 CC/序言收口；packed 区（无 CC 填充）容器仅以
「sane 序言＋线性可达」弱 claim 并显式标注；bodies 名册 fn= 为权威容器源。
"""
import hashlib
import os
import re
import struct
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    va2off as _va2off_secs,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "list-pump3-ev-upctx.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
BODIES = os.path.join("evidence", "parsers", "probe_e0250e_bodies.py")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

data, base, secs = load_pe(GAME)


def va2off(va):
    return _va2off_secs(secs, va)


def rd(va):
    return struct.unpack_from("<I", data, va2off(va))[0]


def rstr(va, n=160):
    o = va2off(va)
    if o is None:
        return None
    return data[o:o + n].split(b"\0", 1)[0].decode("ascii", "replace")


tsec = [(sva, raw, min(v, r)) for name, sva, v, raw, r in secs if name == ".text"][0]
sva, raw, sz = tsec
c = data[raw:raw + sz]


def disasm(entry, maxb):
    off = va2off(entry)
    return list(md.disasm(data[off:off + maxb], entry))


def extent_end(entry, maxb=0x8000):
    end = None
    for x in disasm(entry, maxb):
        if x.mnemonic.startswith("ret"):
            nxt = x.address + x.size
            b = data[va2off(nxt):va2off(nxt) + 1]
            if b == b"\xcc" or data[va2off(nxt):va2off(nxt) + 2] == b"\x55\x8b":
                end = nxt
                break
    return end


def raw_e8_sites(target):
    return [sva + i for i in range(len(c) - 5)
            if c[i] == 0xE8 and
            (sva + i + 5 + struct.unpack_from("<i", c, i + 1)[0]) & 0xFFFFFFFF == target]


def all_refs(val):
    hits = []
    for name, sva2, v, raw2, r in secs:
        if name not in (".text", ".rdata", ".data"):
            continue
        seg = data[raw2:raw2 + min(v, r)]
        idx = 0
        while True:
            j = seg.find(struct.pack("<I", val), idx)
            if j < 0:
                break
            hits.append((name, sva2 + j))
            idx = j + 1
    return hits


def aligned_rdata_refs(val):
    return [a for n, a in all_refs(val) if n == ".rdata" and (a & 3) == 0]


def rtti_name(vft):
    if va2off(vft - 4) is None:
        return None
    prev = rd(vft - 4)
    if va2off(prev) is None:
        return None
    sig, _o, _cd, ptd, _pcd = struct.unpack_from("<5I", data, va2off(prev))
    if sig != 0 or va2off(ptd + 8) is None:
        return None
    o = va2off(ptd + 8)
    name = data[o:o + 300].split(b"\0", 1)[0].decode("ascii", "replace")
    return name if name.startswith(".?A") else None


def sane_prologue(st):
    ins = disasm(st, 0x10)
    if not ins:
        return False
    m0, o0 = ins[0].mnemonic, ins[0].op_str
    return ((m0 == "push" and o0 == "ebp") or
            (m0 == "mov" and o0.startswith("dword ptr [ecx]")) or
            (m0 == "mov" and o0.startswith("eax, dword ptr [ecx]")) or
            m0 == "jmp" or (m0 == "push" and o0 in ("ebx", "esi", "edi")))


def reach(start, site, maxb=0x900):
    return site in {x.address for x in disasm(start, maxb)}


def bodies_fieldscan(disp):
    p = subprocess.run(
        [sys.executable, "-I", BODIES, GAME, "--fieldscan", "0x6f001000", "0x6fa00000", disp],
        capture_output=True, encoding="utf-8", errors="replace",
    )
    rows = []
    for ln in p.stdout.splitlines():
        m = re.match(r"  fn=0x([0-9a-f]{8})  0x([0-9a-f]{8}): (.+?)\s+\[W\]", ln)
        if m:
            rows.append((int(m.group(2), 16), int(m.group(1), 16), m.group(3)))
    return rows


# ---------------------------------------------------------------- fixed tables
FWD6 = [
    (0x6F296AF5, 0x6F298E30),
    (0x6F296AFE, 0x6F298F50),
    (0x6F296B07, 0x6F298560),
    (0x6F296B10, 0x6F296D40),
    (0x6F296B19, 0x6F298EC0),
    (0x6F296B22, 0x6F296060),
]
FWD_TABLE = [0x6F296B34, 0x6F296B38, 0x6F296B3C, 0x6F296B40, 0x6F296B44, 0x6F296B48]
FWD_TABLE_VALS = [0x6F296AF5, 0x6F296B07, 0x6F296AFE, 0x6F296B10, 0x6F296B19, 0x6F296B22]
SLOT14_24 = {14: 0x6F0BEC20, 15: 0x6F0BEDF0, 16: 0x6F0BEDB0, 17: 0x6F09BA50, 18: 0x6F09BA30,
             19: 0x6F297B00, 20: 0x6F09B7E0, 21: 0x6F297690, 22: 0x6F297940, 23: 0x6F09B9D0,
             24: 0x6F09B9A0}
SLOT19_VTS = [(0x6F9763DC, ".?AVCListBoxWar3@@"), (0x6F9766EC, ".?AVCBattleNetUserListBox@@"),
              (0x6F9769F0, ".?AVCBattleNetNewsBox@@"), (0x6F976CF4, ".?AVCBattleNetFriendsListBox@@")]
B7_SITES = {
    0x6F29B7A0: [(0x6F297731, "slot21_arms")],
    0x6F29B880: [(0x6F28C085, "FUN_6f28be80"), (0x6F297720, "slot21_arms"), (0x6F297BB4, "fn_0x6f297b80")],
    0x6F29BB80: [(0x6F29770F, "slot21_arms")],
    0x6F29BC00: [(0x6F2976ED, "slot21_arms")],
    0x6F29BC80: [(0x6F297753, "slot21_arms")],
    0x6F29BD30: [(0x6F297742, "slot21_arms")],
}
PRIM_CALLERS_CLAIMED = ["0x6f0b4f0b", "0x6f0b5d1e", "0x6f292acc", "0x6f293484", "0x6f294ac0",
                        "0x6f299b76", "0x6f37f384", "0x6f39cbfd"]


def run():
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    check("p0_game_dll_sha256", sha == GAME_DLL_SHA256, sha[:16])
    emit("")

    emit("## Q1 转发对簇上游触发面（R405 沿留①）")
    ok1 = True
    for fwd, tgt in FWD6:
        b = data[va2off(fwd):va2off(fwd) + 9]
        if not (b[0] == 0xE8 and b[5] == 0x5D and b[6] == 0xC2 and b[7] == 0x04 and b[8] == 0x00):
            ok1 = False
            emit(f"    !! 0x{fwd:x} shape mismatch")
        rel = struct.unpack_from("<i", b, 1)[0]
        if (fwd + 5 + rel) & 0xFFFFFFFF != tgt:
            ok1 = False
            emit(f"    !! 0x{fwd:x} target mismatch")
    check("q1_fwd6_shape", ok1,
          "六转发器（0x6f296af5/afe/b07/b10/b19/b22·各 9B `e8 rel32; 5d; c2 04 00`）→{0x6f298e30/0x6f298f50/0x6f298560/0x6f296d40/0x6f298ec0/0x6f296060} 全对")
    tbl_ok = [rd(a) for a in FWD_TABLE] == FWD_TABLE_VALS
    check("q1_fwd_text_table", tbl_ok,
          ".text 函数指针表 [0x6f296b34..0x6f296b4c) 六值＝{af5,b07,afe,b10,b19,b22}（表基=首条目址·零直接 dword 引用＝经 jmp disp32 间接消费）")
    b = disasm(0x6F296AE0, 0x20)
    refs_ae0 = all_refs(0x6F296AE0)
    ok2 = (data[va2off(0x6F296AD4):va2off(0x6F296AE0)] == b"\xcc" * 12
           and b[0].mnemonic == "push" and b[0].op_str == "ebp"
           and any(x.address == 0x6F296AE9 and x.mnemonic == "cmp" and x.op_str == "eax, 5" for x in b)
           and any(x.address == 0x6F296AEE and x.mnemonic == "jmp" and x.op_str == "dword ptr [eax*4 + 0x6f296b34]" for x in b)
           and any(x.address == 0x6F296AE6 and x.mnemonic == "mov" and x.op_str == "eax, dword ptr [edx + 8]" for x in b)
           and raw_e8_sites(0x6F296AE0) == []
           and refs_ae0 == [(".rdata", 0x6F979BA0)]
           and rtti_name(0x6F979BA0 - 0x0C) == ".?AVCPlayerSlot@@"
           and rd(0x6F979BA0) == 0x6F296AE0)
    check("q1_dispatch6_body", ok2,
          "六路分发体 0x6f296ae0（CC run [0x6f296ad4..e0) 12B 前置·head push ebp@ae0/mov edx,[ebp+8]@ae3/mov eax,[edx+8]@ae6/cmp eax,5@ae9/ja@aec/jmp [eax*4+0x6f296b34]@aee）"
          "＝栈参 [arg+8] 模式号 0..5 六路分发＝**CPlayerSlot vt 0x6f979b94 slot3 事件分发体**（唯一 .rdata 安装 0x6f979ba0＝vt+0x0c·COL RTTI 解码"
          "·邻条 0x6f056af0/0x6f0991f0 佐证主表）；零 E8 caller＝纯虚槽面·上游＝槽对象 slot3 虚调用者（走查/泵域沿留）＝face① 闭合到虚槽安装面")
    ok3 = (disasm(0x6F298560, 0x20)[3].op_str == "eax, dword ptr [edi + 0x1a4]"
           and any(x.mnemonic == "cmp" and x.op_str == "eax, 4" for x in disasm(0x6F298560, 0x20))
           and any(x.mnemonic == "jmp" and x.op_str == "dword ptr [eax*4 + 0x6f2985f0]" for x in disasm(0x6F298560, 0x20))
           and disasm(0x6F296D40, 0x20)[3].op_str == "eax, dword ptr [edi + 0x1c0]"
           and any(x.mnemonic == "cmp" and x.op_str == "eax, 5" for x in disasm(0x6F296D40, 0x20))
           and any(x.mnemonic == "jmp" and x.op_str == "dword ptr [eax*4 + 0x6f296dd8]" for x in disasm(0x6F296D40, 0x20)))
    cal560 = [x.op_str for x in disasm(0x6F298560, 0x6F298622 - 0x6F298560) if x.mnemonic == "call"]
    cald40 = [x.op_str for x in disasm(0x6F296D40, 0x6F296E35 - 0x6F296D40) if x.mnemonic == "call"]
    ok3 = ok3 and "0x6f30e890" in cal560 and "0x6f30e890" in cald40
    check("q1_sub_dispatchers", ok3,
          "分发目标族＝双 Dispatcher 同形：0x6f298560（[[this+0x1a4]+0x1f0] 模式 0..4→jmp [0x6f2985f0]·界内 7 call 含 S6 门 0x6f30e890 join）／"
          "0x6f296d40（[[this+0x1c0]+0x1f0] 模式 0..5→jmp [0x6f296dd8]·界内 8 call 含 S6 门）＝页模式分发族（0x6f298e30 界内 call 0x6f29cfe0 行名显隐门体 join·"
          "0x6f298f50 界内 vt [eax+0x148]×2＋0x6f30e890）")
    emit("")

    emit("## Q2 置旗族 b7xx 真站谱＋slot14-24 安装面（R405 沿留②）")
    ok4 = True
    for tgt, sites in B7_SITES.items():
        got = raw_e8_sites(tgt)
        if sorted(got) != sorted(s for s, _ in sites):
            ok4 = False
            emit(f"    !! 0x{tgt:x} sites mismatch: {[hex(s) for s in got]}")
    check("q2_b7xx_true_sites", ok4,
          "b7xx 置旗族六体全 .text E8 站谱＝R405 六臂（0x6f2976ed/70f/720/731/742/753·slot21 本体区）＋新两站（0x6f28c085∈FUN_6f28be80 bodies 权威·"
          "E-0169 slot87 在档 R400 已钉／0x6f297bb4∈fn 0x6f297b80 packed claim）＝恰 8 站")
    ok5 = (data[va2off(0x6F29782F)] == 0xCC
           and disasm(0x6F297830, 0x10)[0].mnemonic == "push" and disasm(0x6F297830, 0x10)[0].op_str == "ebp")
    roster210 = bodies_fieldscan("0x210")
    hit830 = [(hex(st), hex(fn)) for st, fn, _ in roster210 if fn == 0x6F297830]
    check("q2_slot21_extent_correction", ok5 and hit830 == [("0x6f297889", "0x6f297830")],
          "R405 勘正候选＝基 slot21 0x6f297690 extent [..0x6f2978a1) 线性越界（0x6f29782f=0xCC·fn 0x6f297830 独立体·bodies 名册自有 [+0x210]=1@0x6f297889 在案）"
          "＝slot21 真尾 ≤0x6f29782f 不定谳沿留（slot21 ret 尾非 CC 或线性失步＝extent 法在该区失效）；六臂站 0x6f2976ed..0x6f297753 <0x6f29782f＝slot21 本体判断维持（cmp 0x205 键码链 ja 0x6f2976fc 后臂区）")
    slots_ok = all(rd(0x6F976390 + 4 * s) == v for s, v in SLOT14_24.items())
    check("q2_slot14_24_values", slots_ok,
          "基类 CListBoxWar3 vt slot14-24 十一值全表（0x6f0bec20/0x6f0bedf0/0x6f0bedb0/0x6f09ba50/0x6f09ba30/0x6f297b00/0x6f09b7e0/0x6f297690/0x6f297940/0x6f09b9d0/0x6f09b9a0·"
          "六直装类全表 diff 零覆写＝同值沿承）")
    body19 = disasm(0x6F297B00, 0x6F297B6E - 0x6F297B00)
    ok6 = (any(x.address == 0x6F297B03 and x.op_str == "ecx, dword ptr [ecx + 0x238]" for x in body19)
           and any(x.mnemonic == "test" and x.op_str == "byte ptr [ecx + 0xb0], 3" for x in body19)
           and [x.op_str for x in body19 if x.mnemonic == "call"] == ["0x6f0ab3b0", "0x6f0ab3b0"]
           and all(rtti_name(a - 0x4C) == nm for a, nm in SLOT19_VTS))
    check("q2_slot19_body", ok6,
          "slot19＝0x6f297b00＝滚动条守卫臂（[this+0x238] 滚动条槽读＋[sb+0xb0]&3 域A 位守卫·e0169 增补二 门序 join）＋call 0x6f0ab3b0×2；"
          "四表安装（slot19 +0x4c＝CListBoxWar3/CBattleNetUserListBox/CBattleNetNewsBox/CBattleNetFriendsListBox·COL RTTI 解码）")
    body22 = disasm(0x6F297940, 0x6F297958 - 0x6F297940)
    ok7 = (body22[0].mnemonic == "push" and body22[0].op_str == "ebp"
           and body22[1].op_str == "ebp, esp"
           and any(x.mnemonic == "jmp" and x.op_str == "dword ptr [eax + 0x54]" for x in body22)
           and rd(0x6F976390 + 0x58) == 0x6F297940)
    check("q2_slot22_tailjump", ok7,
          "slot22＝0x6f297940＝`mov eax,[this]; pop ebp; jmp [eax+0x54]` 尾跳 slot21 同体（e0059『slot14-24 同形纯尾跳族』列表族对应面）·四表安装同 slot19 族")
    body_ab = disasm(0x6F0AB3B0, 0x6F0AB41A - 0x6F0AB3B0)
    ok8 = (body_ab[0].mnemonic == "push" and body_ab[0].op_str == "ebp"
           and any(x.mnemonic == "movss" and x.op_str == "xmm1, dword ptr [esi + 0x1f0]" for x in body_ab)
           and any(x.mnemonic == "comiss" for x in body_ab)
           and aligned_rdata_refs(0x6F0AB3B0) == [] and len(raw_e8_sites(0x6F0AB3B0)) == 72)
    check("q2_0x6f0ab3b0", ok8,
          "0x6f0ab3b0＝[this+0x1f0] f32 比较原语（movss/comiss 形·extent [..0x6f0ab41a) 106B·零 .rdata 引用·全 .text E8 恰 72 站全域共用"
          "＝含 slot-71 布流段 0x6f28e5ad/0x6f28e76d/0x6f28e863 等六站＋set 族带＋HUD 带＋slot19 双站 0x6f297b37/0x6f297b5a）")
    ok9 = (rd(0x6F9792AC + 0x78) == 0x6F297B70
           and disasm(0x6F297B70, 5)[0].mnemonic == "jmp" and disasm(0x6F297B70, 5)[0].op_str == "0x6f29b650"
           and data[va2off(0x6F297B75):va2off(0x6F297B80)] == b"\xcc" * 11
           and disasm(0x6F29B650, 0x10)[0].mnemonic == "push" and disasm(0x6F29B650, 0x10)[0].op_str == "ebp"
           and aligned_rdata_refs(0x6F29B650) == [] and raw_e8_sites(0x6F29B650) == [])
    check("q2_slot30_thunk", ok9,
          "0x6f297b70＝COptionsMenu vt 0x6f9792ac+0x78（slot30）jmp-thunk→0x6f29b650（83B·CC run [0x6f297b75..7f)·零 E8 零 ref＝slot30 纯虚槽面·"
          "push 0x15/0/2 构造形）；后邻体 fn 0x6f297b80（packed 无 CC 前缀·sane 序言）＝0x6f297bb4 站容器")
    emit("")

    emit("## Q3 两间接寻址面（R405 沿留③）")
    ins0 = disasm(0x6F56B6F0, 0x18)
    e = extent_end(0x6F56B6F0)
    bodyf = disasm(0x6F56B6F0, (e - 0x6F56B6F0) if e else 0x200)
    ok10 = (ins0[0].mnemonic == "jmp" and ins0[0].op_str == "0x6f56b6f7"
            and e == 0x6F56B7C3
            and any(x.mnemonic == "call" and x.op_str == "dword ptr [eax + 0x11c]" for x in bodyf)
            and any(x.mnemonic == "call" and x.op_str == "dword ptr [eax + 0x114]" for x in bodyf)
            and aligned_rdata_refs(0x6F56B6F0) == [] and raw_e8_sites(0x6F56B6F0) == [])
    pat = struct.pack("<I", 0x6F970BC0)
    ba_sites, idx = [], 0
    while True:
        j = c.find(pat, idx)
        if j < 0:
            break
        ba_sites.append(sva + j)
        idx = j + 1
    ok10 = ok10 and ba_sites == [0x6F20A72F, 0x6F22F390, 0x6F56E944, 0x6F5B9B7F]
    check("q3_0x6f56b6f0", ok10,
          "0x6f56b6f0＝真起点勘正（R405 0x6f56b6fc 为体内站址非起点·head `jmp 0x6f56b6f7` 条件跳过＋call 0x6f044150）·extent [..0x6f56b7c3)·"
          "界内 vt 混调（[eax+0x114] slot69/[eax+0x11c] slot71＝World-27 站 0x6f56b73e 宿主/[eax+0x360]/[edx+0x358]＋call 0x6f044150/0x6f667a80/0x6f511f10/"
          "0x6f46f440/0x6f3cdc00/0x6f483a10/0x6f46e090＝unit/ability 带）＝unit/ability 域宿主·间接寻址面维持；"
          "**R405 'BuildingAngle' 归属撤回**（rdata 0x6f970bc0 imm 站 {0x6f20a72f,0x6f22f390,0x6f56e944,0x6f5b9b7f} 全在界外）")
    ok11 = (extent_end(0x6F573C02) == 0x6F573C1F
            and [x.op_str for x in disasm(0x6F573C02, 0x1D) if x.mnemonic == "call"] == ["0x6f573b10"]
            and raw_e8_sites(0x6F573C02) == [] and aligned_rdata_refs(0x6F573C02) == []
            and extent_end(0x6F573B10) == 0x6F573C02)
    ok11 = ok11 and raw_e8_sites(0x6F573B10) == [0x6F573C14]
    check("q3_0x6f573b10", ok11,
          "0x6f573b10（extent [..0x6f573c02)·界内 call 0x6f3cac90/0x6f3cb090/0x6f3cc380/0x6f3cc960/0x6f3cca20/0x6f3ccd30＝0x6f3c HUD 带＋0x6f48a960/0x6f48ae60/"
          "0x6f48c9d0/0x6f48cbe0/0x6f48cde0＝0x6f48 带＋0x6f3f7410/0x6f04d150）←0x6f573c02 微壳（29B 单 call·零 ref 零 E8）＝间接链双层；"
          "R405『自递归』措辞精化＝站 0x6f573c14∈0x6f573c02 壳体内（非本体自递归·壳对本体单 call）＝间接寻址面维持·业务名不可定谳沿留")
    emit("")

    emit("## Q4 0x6f0a9390 全形＋32 站语境（R405 沿留④）")
    e = extent_end(0x6F0A9390)
    body = disasm(0x6F0A9390, e - 0x6F0A9390)
    ops = [(x.address, x.mnemonic, x.op_str) for x in body]
    ok12 = (e == 0x6F0A93D6
            and (0x6F0A939E, "mov", "dword ptr [esi + 0x200], eax") in ops
            and (0x6F0A93A6, "mov", "dword ptr [esi + 0x210], eax") in ops
            and (0x6F0A93AF, "mov", "dword ptr [esi + 0x214], eax") in ops
            and any(x.mnemonic == "call" and x.op_str == "0x6f0a93e0" for x in body)
            and any(x.mnemonic == "call" and x.op_str == "0x6f0bd630" for x in body)
            and (0x6F0A93C7, "mov", "dword ptr [esi + 0x23c], 1") in ops
            and body[-1].mnemonic.startswith("ret") and body[-1].op_str == "8")
    check("q4_primitive_fullform", ok12,
          "0x6f0a9390 全形（70B·extent [..0x6f0a93d6)）＝[this+0x200]=arg0／[this+0x210]=[arg1]／[this+0x214]=[arg1+4]（计数+双旗自出参块 deref）"
          "＋call 0x6f0a93e0 尾处理＋push 1; lea ecx,[this+0xb4]; call 0x6f0bd630（+0xb4 域通知）＋**[this+0x23c]=1 重建旗**（CMapList slot11 门读同域·e0169 增补三 join）"
          "＋ret 8＝**计数+双旗+重建旗批量装载原语**")
    sites = raw_e8_sites(0x6F0A9390)
    claimed = {t for s in sites for t in [None] if False}
    cont_ok = True
    seen_claims = []
    for s in sites:
        fn = None
        for d in range(0, 0x6000):
            a = s - d
            o = va2off(a)
            if o is None:
                break
            if c[o - 1] == 0xCC and sane_prologue(a):
                e2 = extent_end(a)
                if e2 and e2 > s and reach(a, s, 0x9000):
                    fn = a
                    break
        if fn:
            seen_claims.append((hex(s), hex(fn)))
    got_claims = sorted(set(f for _, f in seen_claims))
    want_claims = sorted(set(PRIM_CALLERS_CLAIMED))
    check("q4_primitive_callers", len(sites) == 32 and got_claims == want_claims,
          f"32 站复验·CC-claim 容器 {len(got_claims)} 个＝{want_claims}（0x6f293484×3 站/0x6f294ac0×2/0x6f37f384×2/0x6f39cbfd×2 重复宿主）；"
          "余站 packed 照录（真起点无 CC 前缀·弱 claim 不登记）")
    emit("    域分布小结＝引擎带（0x6f0b4f0b/0x6f0b5d1e）＋set 族带（0x6f292acc/0x6f293484/0x6f294ac0/0x6f299b76）＋HUD 带（0x6f37f384/0x6f39cbfd·"
         "邻 CLeaderboardListBoxItem slot69 0x6f39ca70·e0223 join／0x6f3bf707 邻 CMultiboardListBoxElement ctor 0x6f3bf490·e0223 join）＝"
         "计数+双旗+重建旗原语为 set 族与 HUD 行项族共尾。")
    emit("")

    emit("## Q5 照录（R405 沿留⑤＋SLOT-LOAD-EV2 R404 沿留①-④）")
    emit("    ⑤World 带宿主体级转录＝对局线域所有权·按需未启动（27 站业务名表已 R405 全表在档）。")
    emit("    R404 沿留①-④（FUN_6f284120/FUN_6f2cc9f0/6f2d0aa0/6f2dd550 业务名／FUN_6f280690 栈参逐槽数组）＝slotload 域所有权·原样照录本窗不深取。")
    emit("")

    n_pass = sum(1 for _, ok in CHECKS if ok)
    emit(f"总计 {len(CHECKS)} 检查，FAIL={len(CHECKS) - n_pass}")
    return len(CHECKS) - n_pass


def main():
    fails = run()
    text = "\n".join(EMIT_LINES) + "\n"
    if "--write" in sys.argv:
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(f"[write] {SUMMARY_REL} ({len(text.encode('utf-8'))} bytes)")
    elif "--check" in sys.argv:
        want = open(SUMMARY_REL, "rb").read().decode("utf-8")
        print("[check]", "IDENTICAL" if want == text else "MISMATCH")
        if want != text:
            fails = fails or 1
    else:
        print(text)
    if "--write" in sys.argv and fails:
        os.remove(SUMMARY_REL)
        print("[write] FAIL>0 -> summary removed")
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
