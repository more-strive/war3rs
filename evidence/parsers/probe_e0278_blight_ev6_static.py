# -*- coding: utf-8 -*-
"""BLIGHT-EV6 静态取证探针：E-0278 消费注记七（BLIGHT-W5，R184，666dcaab）六项沿留零桥定谳。

用法：
  python -I evidence/parsers/probe_e0278_blight_ev6_static.py          # 打印并自检
  python -I evidence/parsers/probe_e0278_blight_ev6_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0278_blight_ev6_static.py --check  # 校验盘面摘要字节一致

面（消费注记七 沿留清单〔e0278.md L1248-1252〕）：
  G1 FUN_6f0f2e50 事件表遍历深体（六路跳表 0x6f0f2ee8 各臂＋下层子体＋版本过滤孪生体 0x6f0f3220）。
  G2 FUN_6f02f0e0 kind1 回收臂深体（CAgentDestroyEvent 静态对象 0x6fb59734＋九步拆除链＋CEffectBlight 槽13）。
  G3 T 原语常量 cell 0x6fbede8c（e0250 L660 库引复钉）＋软加核 0x6f0529d0（e0231 ⑧/⑥ 库引复钉）。
  G4 FUN_6f1c3330 归并 switch 体归属裁决（定位 FUN_6f2bd430 内 exact 站，澄清 EV5 误判＋e0165 L41 实勘误候选）。
  G5 共用句柄层（引用 R191 TIMER-EV4 ④）＋Ipse 十六分支 16 目标体模板与 16/16 MSVC RTTI＋FUN_6f0f3470。
  G6 'Ablr'/'Acrg'/'Babr' 引擎侧语义名（Agile 注册桩→工厂单例→MSVC RTTI＋bit4 调用方类 RTTI）。

零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针；只读盘面 Game.dll。
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, r32, va2off

SUMMARY_REL = os.path.join("evidence", "summaries", "blight-ev6-static.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False
DATA = SECS = CODE = None
SVA = RAW = TEND = 0


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def func_body(entry_va, cap=0x2000):
    off = va2off(SECS, entry_va)
    pos, limit, bmax, out = off, min(off + cap, TEND), -1, []
    while pos < limit:
        if DATA[pos] == 0xCC:
            break
        ins = next(iter(md.disasm(DATA[pos : pos + 16], SVA + pos - RAW)), None)
        if ins is None:
            break
        tgt = None
        if ins.op_str.startswith("0x"):
            try:
                tgt = int(ins.op_str, 16)
            except ValueError:
                pass
        nxt = ins.address + ins.size
        pos += ins.size
        out.append((ins.address, ins.size, ins.mnemonic, ins.op_str))
        if (ins.mnemonic in ("ret", "jmp")) and bmax < nxt and not ins.op_str.startswith("dword"):
            break
        if tgt is not None and ins.mnemonic.startswith("j") and tgt > bmax and tgt < entry_va + cap:
            bmax = tgt
    return out


def dis_range(va0, va1):
    o0, o1 = va2off(SECS, va0), va2off(SECS, va1)
    return [(i.address, i.size, i.mnemonic, i.op_str) for i in md.disasm(DATA[o0:o1], va0)]


def dump_insns(tag, insns, show_all=True):
    end = insns[-1][0] + insns[-1][1]
    emit(f"  [{tag}] 体=[0x{insns[0][0]:x},0x{end:x}) {len(insns)} 条 末=[{insns[-2][2]} {insns[-2][3]}；{insns[-1][2]} {insns[-1][3]}]"
         if len(insns) >= 2 else f"  [{tag}] 体=[0x{insns[0][0]:x},0x{end:x}) {len(insns)} 条")
    if show_all:
        for a, sz, m, o in insns:
            emit(f"    0x{a:x}: {m} {o}")
    return insns


def e8_callers(target):
    return [SVA + o for o in range(len(CODE) - 5)
            if CODE[o] == 0xE8 and struct.unpack_from("<i", CODE, o + 1)[0] + SVA + o + 5 == target]


def e9_jumpers(target):
    return [SVA + o for o in range(len(CODE) - 5)
            if CODE[o] == 0xE9 and struct.unpack_from("<i", CODE, o + 1)[0] + SVA + o + 5 == target]


def find_imm32(val):
    pat, hits = struct.pack("<I", val), []
    for name, s_va, s_vs, s_raw, s_rs in SECS:
        chunk, idx = DATA[s_raw : s_raw + min(s_vs, s_rs)], 0
        while True:
            p = chunk.find(pat, idx)
            if p < 0:
                break
            hits.append((name, s_va + p))
            idx = p + 1
    return hits


def read_rtti(vt_va):
    try:
        col = r32(DATA, SECS, vt_va - 4)
        td = r32(DATA, SECS, col + 12)
        off = va2off(SECS, td + 8)
        nul = DATA.find(b"\x00", off, off + 200)
        return DATA[off:nul].decode("latin-1")
    except Exception:
        return ""


def read_cstr(va):
    off = va2off(SECS, va)
    nul = DATA.find(b"\x00", off, off + 200)
    return DATA[off:nul].decode("latin-1", errors="replace")


def pin(insns, addr, text):
    want = " ".join(text.split())
    for a, sz, m, o in insns:
        if a == addr:
            got = " ".join(f"{m} {o}".split())
            return got == want, got
    return False, "<miss>"


def pins(tag, insns, expects):
    bad = [f"0x{a:x}:{g!r}!={t!r}" for a, t in expects for ok, g in [pin(insns, a, t)] if not ok]
    check(tag, not bad, "；".join(bad) if bad else "全钉命中")


def run():
    global DATA, SECS, CODE, SVA, RAW, TEND
    DATA, _, SECS = load_pe(GAME)
    tsec = [s for s in SECS if s[0] == ".text"][0]
    _, SVA, vsize, RAW, rsize = tsec
    TEND = RAW + min(vsize, rsize)
    CODE = DATA[RAW:TEND]
    sha = hashlib.sha256(DATA).hexdigest()
    emit("== BLIGHT-EV6 静态取证探针（零桥 capstone；Game.dll 1.27a）==")
    emit(f"Game.dll sha256 = {sha}")
    check("S0.Game.dll sha256", sha == GAME_DLL_SHA256)

    # ---- G1: FUN_6f0f2e50 六路事件遍历深体 ----
    emit("-- G1 FUN_6f0f2e50（CRlAgent/CAgentBaseAbs 六路事件遍历深体＋六臂＋孪生更新体） --")
    b2e50 = dump_insns("FUN_6f0f2e50", dis_range(0x6F0F2E50, 0x6F0F2EE8))
    jtab = [r32(DATA, SECS, 0x6F0F2EE8 + i * 4) for i in range(6)]
    emit(f"  跳表 0x6f0f2ee8（6 项）= {[hex(x) for x in jtab]}")
    c8_2e50, j9_2e50 = e8_callers(0x6F0F2E50), e9_jumpers(0x6F0F2E50)
    emit(f"  0x6f0f2e50 调用者：E8={[hex(x) for x in c8_2e50]} E9={[hex(x) for x in j9_2e50]}")
    check("G1.a FUN_6f0f2e50 60 条（59 指令＋0x6f0f2ee7 nop）、E8=0、E9 唯一 0x6f0f2f13",
          len(b2e50) == 60 and not c8_2e50 and j9_2e50 == [0x6F0F2F13])
    check("G1.b 六路跳表 0x6f0f2ee8 6 项全钉",
          jtab == [0x6F0F2E7C, 0x6F0F2E89, 0x6F0F2E98, 0x6F0F2EA7, 0x6F0F2EB9, 0x6F0F2EC5])
    pins("G1.c 遍历核关键站（stride 0x2c／kind 门 cmp 5／6 臂 call）", b2e50, [
        (0x6F0F2E60, "cmp dword ptr [ebx + 0x1c], esi"),
        (0x6F0F2E6D, "mov ecx, dword ptr [eax + 8]"),
        (0x6F0F2E70, "cmp ecx, 5"),
        (0x6F0F2E75, "jmp dword ptr [ecx*4 + 0x6f0f2ee8]"),
        (0x6F0F2E82, "call 0x6f0f2630"),
        (0x6F0F2E91, "call 0x6f0f2500"),
        (0x6F0F2EA0, "call 0x6f0f2740"),
        (0x6F0F2EB2, "call 0x6f0f27d0"),
        (0x6F0F2EBE, "call 0x6f0f2900"),
        (0x6F0F2ECD, "call 0x6f0f2880"),
        (0x6F0F2ED6, "add edi, 0x2c"),
        (0x6F0F2EE4, "ret 8"),
    ])
    c0 = dump_insns("G1.case0 FUN_6f0f2630", func_body(0x6F0F2630))
    c1 = dump_insns("G1.case1 FUN_6f0f2500", func_body(0x6F0F2500))
    jtab_c1 = [r32(DATA, SECS, 0x6F0F25B8 + i * 4) for i in range(4)]
    emit(f"  case1 四路跳表 0x6f0f25b8 = {[hex(x) for x in jtab_c1]}")
    c2 = dump_insns("G1.case2 FUN_6f0f2740", func_body(0x6F0F2740))
    c3 = dump_insns("G1.case3 FUN_6f0f27d0", func_body(0x6F0F27D0))
    c4 = dump_insns("G1.case4 FUN_6f0f2900", func_body(0x6F0F2900))
    c5 = dump_insns("G1.case5 FUN_6f0f2880", func_body(0x6F0F2880))
    check("G1.d 六臂体长全钉（53/60/14/24/14/13）＋case1 四路跳表",
          (len(c0), len(c1), len(c2), len(c3), len(c4), len(c5)) == (53, 60, 14, 24, 14, 13)
          and jtab_c1 == [0x6F0F2516, 0x6F0F2541, 0x6F0F2567, 0x6F0F258D])
    pins("G1.e case0 关键站（0x6f1012b0 子借出＋bit31 标旗＋0x6f0f2f90 追加）", c0, [
        (0x6F0F26A8, "call 0x6f1012b0"),
        (0x6F0F26B2, "or dword ptr [eax + 0x4c], 0x80000000"),
        (0x6F0F26BC, "mov dword ptr [eax + 0x48], ecx"),
        (0x6F0F26C3, "lea ecx, [esi + 0x58]"),
        (0x6F0F26C6, "call 0x6f0f2f90"),
    ])
    pins("G1.f case1 关键站（四槽 +0x78/+0x88/+0x98/+0xa8 → jmp 0x6f10a8d0）", c1, [
        (0x6F0F2530, "lea eax, [ecx + 0x78]"), (0x6F0F253C, "jmp 0x6f10a8d0"),
        (0x6F0F2553, "lea eax, [ecx + 0x88]"), (0x6F0F2562, "jmp 0x6f10a8d0"),
        (0x6F0F2579, "lea eax, [ecx + 0x98]"), (0x6F0F2588, "jmp 0x6f10a8d0"),
        (0x6F0F259F, "lea eax, [ecx + 0xa8]"), (0x6F0F25AE, "jmp 0x6f10a8d0"),
    ])
    pins("G1.g case2..5 关键站", c2 + c3 + c4 + c5, [
        (0x6F0F2759, "jmp 0x6f0f2d90"),
        (0x6F0F27F4, "call 0x6f0f31b0"),
        (0x6F0F2801, "call 0x6f0f31e0"),
        (0x6F0F2919, "jmp 0x6f0f3a50"),
        (0x6F0F2898, "mov dword ptr [ecx + 0x48], eax"),
    ])
    # Sub-callees compact pins + twin version-filtered walker
    s_a8d0 = dump_insns("G1.sub FUN_6f10a8d0（list1 挂链）", func_body(0x6F10A8D0), False)
    s_2d90 = dump_insns("G1.sub FUN_6f0f2d90（双链摘除）", func_body(0x6F0F2D90), False)
    s_31b0 = dump_insns("G1.sub FUN_6f0f31b0（op3→+0x60）", func_body(0x6F0F31B0), False)
    s_31e0 = dump_insns("G1.sub FUN_6f0f31e0（op2→+0x50）", func_body(0x6F0F31E0), False)
    s_a920 = dump_insns("G1.sub FUN_6f10a920（list2 挂链）", func_body(0x6F10A920), False)
    s_3a50 = dump_insns("G1.sub FUN_6f0f3a50（list2 摘除）", func_body(0x6F0F3A50), False)
    s_2f90 = dump_insns("G1.sub FUN_6f0f2f90（CDynTable::push_back）", func_body(0x6F0F2F90), False)
    check("G1.h 下层七子体长全钉＋双挂链对称站",
          (len(s_a8d0), len(s_2d90), len(s_31b0), len(s_31e0), len(s_a920), len(s_3a50), len(s_2f90))
          == (26, 21, 17, 17, 26, 10, 64)
          and pin(s_a8d0, 0x6F10A8E0, "mov dword ptr [esi + 0x30], eax")[0]
          and pin(s_a920, 0x6F10A930, "mov dword ptr [esi + 0x40], eax")[0]
          and pin(s_31b0, 0x6F0F31C8, "lea eax, [edx + 0x60]")[0]
          and pin(s_31e0, 0x6F0F31F8, "lea eax, [edx + 0x50]")[0]
          and pin(s_2d90, 0x6F0F2DAB, "call 0x6f10afe0")[0]
          and pin(s_2d90, 0x6F0F2DBE, "call 0x6f10af80")[0]
          and pin(s_3a50, 0x6F0F3A62, "call 0x6f10afe0")[0])
    b3220 = dump_insns("G1.twin FUN_6f0f3220（版本过滤增量遍历体）", dis_range(0x6F0F3220, 0x6F0F32E0), False)
    jtab_3220 = [r32(DATA, SECS, 0x6F0F32E0 + i * 4) for i in range(6)]
    emit(f"  孪生体 0x6f0f3220 跳表 0x6f0f32e0 = {[hex(x) for x in jtab_3220]}（case2=0x6f0f32c1 跳过）")
    check("G1.i 孪生体 0x6f0f3220（shell 0x6f0f3300→0x6f0f3320 链表推进）跳表＋尾 0x6f0f3510",
          jtab_3220[2] == 0x6F0F32C1 and e9_jumpers(0x6F0F3220) == [0x6F0F3313]
          and pin(b3220, 0x6F0F32D3, "call 0x6f0f3510")[0])

    # ---- G2: FUN_6f02f0e0 kind1 回收臂深体 ----
    emit("-- G2 FUN_6f02f0e0（kind1 实例回收臂深体全录＋CAgentDestroyEvent 静态对象） --")
    g2 = dump_insns("FUN_6f02f0e0", func_body(0x6F02F0E0))
    c8_g2, j9_g2 = e8_callers(0x6F02F0E0), e9_jumpers(0x6F02F0E0)
    emit(f"  0x6f02f0e0 调用者：E8={[hex(x) for x in c8_g2]} E9={[hex(x) for x in j9_g2]}")
    evt_vt = r32(DATA, SECS, 0x6FB59734)
    evt_rtti = read_rtti(evt_vt)
    refs_73c = find_imm32(0x6FB5973C)
    refs_744 = find_imm32(0x6FB59744)
    emit(f"  静态事件对象 0x6fb59734: vt=0x{evt_vt:x} RTTI={evt_rtti} [id@+8]=0x{r32(DATA,SECS,0x6FB5973C):x}")
    emit(f"  0x6fb5973c imm32={[(n,hex(v)) for n,v in refs_73c]}；0x6fb59744 imm32={[(n,hex(v)) for n,v in refs_744]}")
    check("G2.a FUN_6f02f0e0 38 条、体=[0x6f02f0e0,0x6f02f14a)、E8 唯一 0x6f030836（kind1 臂）、E9=0",
          len(g2) == 38 and c8_g2 == [0x6F030836] and not j9_g2)
    check("G2.b 静态对象 0x6fb59734 RTTI=.?AVCAgentDestroyEvent@@ 且 0x6fb5973c/744 唯一写站属本体",
          evt_vt == 0x6F952270 and evt_rtti == ".?AVCAgentDestroyEvent@@"
          and refs_73c == [(".text", 0x6F02F0FB)] and refs_744 == [(".text", 0x6F02F107)])
    pins("G2.c 九步拆除链全站钉", g2, [
        (0x6F02F0E6, "call 0x6f037350"),
        (0x6F02F0F2, "mov esi, dword ptr [edi + 0x54]"),
        (0x6F02F0F9, "mov dword ptr [0x6fb5973c], 0x40190064"),
        (0x6F02F105, "mov dword ptr [0x6fb59744], esi"),
        (0x6F02F10D, "push 0x6fb59734"),
        (0x6F02F112, "call dword ptr [eax + 0x10]"),
        (0x6F02F119, "call dword ptr [eax + 0x34]"),
        (0x6F02F11E, "call 0x6f038510"),
        (0x6F02F125, "call 0x6f056240"),
        (0x6F02F12E, "call 0x6f038110"),
        (0x6F02F133, "dec dword ptr [esi + 4]"),
        (0x6F02F13C, "call dword ptr [eax]"),
        (0x6F02F142, "call 0x6f03aa50"),
    ])
    b8510 = dump_insns("G2.callee FUN_6f038510", func_body(0x6F038510))
    b6240 = dump_insns("G2.callee FUN_6f056240", func_body(0x6F056240))
    b8110 = dump_insns("G2.callee FUN_6f038110", func_body(0x6F038110))
    baa50 = dump_insns("G2.callee FUN_6f03aa50", func_body(0x6F03AA50))
    bl_s4 = r32(DATA, SECS, 0x6F9ADCA8 + 0x10)
    bl_s13 = r32(DATA, SECS, 0x6F9ADCA8 + 0x34)
    b62e0 = dump_insns("G2.CEffectBlight::slot4 FUN_6f0562e0", func_body(bl_s4))
    b2bb0 = dump_insns("G2.CEffectBlight::slot13 FUN_6f472bb0", func_body(bl_s13))
    vt254c_rtti = read_rtti(0x6F95254C)
    emit(f"  CEffectBlight+0x24 内嵌对象 vt 0x6f95254c RTTI = {vt254c_rtti}（勘正 EV2 L491 'CAgent 基 vt' 标注）")
    check("G2.d 下游五体＋CEffectBlight 槽4(0x6f0562e0)/槽13(0x6f472bb0→0x6f0434f0)＋vt 0x6f95254c=CAgentTimer",
          len(b8510) == 2 and len(b6240) == 21 and len(b8110) == 23 and len(baa50) == 12
          and bl_s4 == 0x6F0562E0 and bl_s13 == 0x6F472BB0
          and pin(b8510, 0x6F038513, "jmp 0x6f056240")[0]
          and pin(b6240, 0x6F056268, "call 0x6f04d1f0")[0]
          and pin(b2bb0, 0x6F472BBC, "jmp 0x6f0434f0")[0]
          and vt254c_rtti == ".?AVCAgentTimer@@")

    # ---- G3: 0x6fbede8c & FUN_6f0529d0 库引复钉 ----
    emit("-- G3 T 原语常量 cell 0x6fbede8c（e0250 L660）与软加核 0x6f0529d0（e0231 ⑧/⑥）库引复钉 --")
    b_th = dump_insns("G3.thunk FUN_6f017d60", func_body(0x6F017D60))
    init_slot = r32(DATA, SECS, 0x6F95086C)
    refs_e8c = find_imm32(0x6FBEDE8C)
    b_add = func_body(0x6F0529D0, cap=0x200)
    emit(f"  _initterm 槽 [0x6f95086c] = 0x{init_slot:x}；0x6fbede8c 全镜像 imm32 = {[(n,hex(v)) for n,v in refs_e8c]}")
    emit(f"  FUN_6f0529d0 体=[0x6f0529d0,0x{b_add[-1][0]+b_add[-1][1]:x}) {len(b_add)} 条（详见 e0231 ⑧＋TIMER-EV4 ⑥）")
    check("G3.a 0x6fbede8c 写站 thunk 0x6f017d60（Float(-98304)=0xc7c00000）＋_initterm 0x6f95086c＋全镜像 2 站",
          len(b_th) == 3 and init_slot == 0x6F017D60
          and pin(b_th, 0x6F017D60, "mov edx, 0xfffe8000")[0]
          and pin(b_th, 0x6F017D65, "mov ecx, 0x6fbede8c")[0]
          and pin(b_th, 0x6F017D6A, "jmp 0x6f053b90")[0]
          and refs_e8c == [(".text", 0x6F017D66), (".text", 0x6F7203F4)])
    check("G3.b 软加核 FUN_6f0529d0 库引复钉（非空体＋ret 4 尾）",
          len(b_add) >= 60 and b_add[-1][2] == "ret" and b_add[-1][3] == "4")

    # ---- G4: FUN_6f1c3330 归并 switch 体归属裁决 ----
    emit("-- G4 FUN_6f1c3330 归并 switch 体归属裁决（定位 FUN_6f2bd430 CLoading::slot55） --")
    b3330 = dump_insns("G4.FUN_6f1c3330", func_body(0x6F1C3330))
    b3340 = dump_insns("G4.FUN_6f1c3340", func_body(0x6F1C3340))
    c8_3340 = e8_callers(0x6F1C3340)
    emit(f"  0x6f1c333e..3f 填充 = {DATA[va2off(SECS,0x6F1C333E):va2off(SECS,0x6F1C3340)].hex()}；0x6f1c3340 E8={[hex(x) for x in c8_3340]}")
    bd_slice = dump_insns("G4.FUN_6f2bd430 switch 窗", dis_range(0x6F2BD898, 0x6F2BD8FE))
    jtab_bd = [r32(DATA, SECS, 0x6F2BD9D8 + i * 4) for i in range(8)]
    race_strs = {va: read_cstr(va) for va in (0x6F965E98, 0x6F965EA0, 0x6F965EA4, 0x6F965EB0, 0x6F951C84, 0x6F984E98)}
    emit(f"  FUN_6f2bd430 跳表 0x6f2bd9d8 = {[hex(x) for x in jtab_bd]}")
    emit(f"  串表 = { {hex(k): v for k, v in race_strs.items()} }")
    check("G4.a FUN_6f1c3330 6 条＋CC CC＋独立体 FUN_6f1c3340 7 条（E8=5 站）",
          len(b3330) == 6 and DATA[va2off(SECS, 0x6F1C333E):va2off(SECS, 0x6F1C3340)] == b"\xcc\xcc"
          and len(b3340) == 7 and len(c8_3340) == 5)
    pins("G4.b switch(*(槽+0x25c)&0xffffffbf) 实属 FUN_6f2bd430（0x6f2bd89f..0x6f2bd8ec）", bd_slice, [
        (0x6F2BD89F, "call 0x6f1c3330"),
        (0x6F2BD8A4, "mov eax, dword ptr [eax + 0x25c]"),
        (0x6F2BD8AA, "and eax, 0xffffffbf"),
        (0x6F2BD8B3, "jmp dword ptr [eax*4 + 0x6f2bd9d8]"),
        (0x6F2BD8BA, "mov edx, 0x6f965e98"),
        (0x6F2BD8C1, "mov edx, 0x6f965ea0"),
        (0x6F2BD8C8, "mov edx, 0x6f965eb0"),
        (0x6F2BD8CF, "mov edx, 0x6f965ea4"),
        (0x6F2BD8D6, "mov edx, 0x6f951c84"),
        (0x6F2BD8E1, "mov ecx, 0x6f984e98"),
        (0x6F2BD8EC, "call 0x6f324ad0"),
    ])
    check("G4.c 五种族串＋LoadingMeleeBackground 实钉（e0165 L41 非全空块实勘误候选＋EV5 归并误判澄清）",
          race_strs == {
              0x6F965E98: "Human", 0x6F965EA0: "Orc", 0x6F965EA4: "NightElf",
              0x6F965EB0: "Undead", 0x6F951C84: "Default", 0x6F984E98: "LoadingMeleeBackground",
          } and jtab_bd == [0x6F2BD8BA, 0x6F2BD8C1, 0x6F2BD8D6, 0x6F2BD8CF,
                            0x6F2BD8D6, 0x6F2BD8D6, 0x6F2BD8D6, 0x6F2BD8C8])

    # ---- G5: Ipse 16 分支下游＋FUN_6f0f3470＋共用句柄层引用 ----
    emit("-- G5 Ipse 十六分支 16 模板与 16/16 MSVC RTTI＋FUN_6f0f3470（共用句柄层引 R191 TIMER-EV4 ④） --")
    ipse16 = [
        ("fda^/fda^", 0x6F0FB7A0, 0x6F0F24E0, 0x6F0FDE10, 0x6F960E34, ".?AVCRlAgentDef@NIpse@@"),
        ("nga^/nga^", 0x6F0FB770, 0x6F0F24D0, 0x6F0FDD70, 0x6F952834, ".?AVCRlAgent@NIpse@@"),
        ("orp^/ler`", 0x6F0FB6B0, 0x6F10DB10, 0x6F0FDBA0, 0x6F960580, ".?AVCPoReal@NIpse@@"),
        ("dom^/mcr`", 0x6F0FB620, 0x6F10DAE0, 0x6F0FDA70, 0x6F960608, ".?AVCPoReContinuousMod@NIpse@@"),
        ("dom^/mpr`", 0x6F0FB650, 0x6F10DAF0, 0x6F0FDAF0, 0x6F96068C, ".?AVCPoRePulseMod@NIpse@@"),
        ("sil^/ltr`", 0x6F0FB680, 0x6F10DB00, 0x6F0FDB20, 0x6F960724, ".?AVCPoReThresholdLis@NIpse@@"),
        ("orp^/sop`", 0x6F0FB590, 0x6F10B620, 0x6F0FD910, 0x6F9607A8, ".?AVCPoPos@NIpse@@"),
        ("dom^/mvp`", 0x6F0FB560, 0x6F10B610, 0x6F0FD8E0, 0x6F960858, ".?AVCPoPoVelocityMod@NIpse@@"),
        ("sil^/lip`", 0x6F0FB530, 0x6F10B600, 0x6F0FD840, 0x6F9608E0, ".?AVCPoPoInterfLis@NIpse@@"),
        ("orp^/hbp`", 0x6F0FB5C0, 0x6F11EA90, 0x6F0FD970, 0x6F9609D4, ".?AVCPoPosBh@NIpse@@"),
        ("orp^/ucp`", 0x6F0FB5F0, 0x6F11B330, 0x6F0FDA10, 0x6F96095C, ".?AVCPoPosCl@NIpse@@"),
        ("orp^/glf`", 0x6F0FB4A0, 0x6F10D190, 0x6F0FD730, 0x6F960BAC, ".?AVCPoFlag@NIpse@@"),
        ("dom^/mpf`", 0x6F0FB470, 0x6F10D180, 0x6F0FD700, 0x6F960C18, ".?AVCPoFgPulseMod@NIpse@@"),
        ("sil^/lcf`", 0x6F0FB440, 0x6F10D170, 0x6F0FD690, 0x6F960CBC, ".?AVCPoFgLis@NIpse@@"),
        ("orp^/knl`", 0x6F0FB4D0, 0x6F11DCE0, 0x6F0FD7A0, 0x6F960D1C, ".?AVCPoLink@NIpse@@"),
        ("sil^/lkl`", 0x6F0FB500, 0x6F11DCF0, 0x6F0FD7D0, 0x6F960D7C, ".?AVCPoLkLis@NIpse@@"),
    ]
    bad16 = []
    for lbl, wrap, sget, pop, vt, want_rtti in ipse16:
        wb = func_body(wrap, 0x60)
        got_rtti = read_rtti(vt)
        calls = [int(o, 16) for _, _, m, o in wb if m == "call" and o.startswith("0x")]
        ok_w = (len(wb) == 22 and calls == [sget, pop]
                and wb[-1][2] == "ret" and wb[-1][3] == "4" and got_rtti == want_rtti)
        emit(f"  {lbl} wrap=0x{wrap:x} sget=0x{sget:x} pop=0x{pop:x} vt=0x{vt:x} RTTI={got_rtti}")
        if not ok_w:
            bad16.append(lbl)
    check("G5.a Ipse 16 目标全部 22 条同构模板（call sget→call pop→可选 vt+0xc）＋16/16 RTTI 全钉",
          not bad16, ",".join(bad16) if bad16 else "16/16 OK")
    b3470 = dump_insns("G5.FUN_6f0f3470（slot17 尾委托发事件核）", func_body(0x6F0F3470))
    check("G5.b FUN_6f0f3470 22 条 ret 4、E8 唯一 0x6f0f337a、push 2→call 0x6f107f80([0x6fbc5fb0])",
          len(b3470) == 22 and e8_callers(0x6F0F3470) == [0x6F0F337A]
          and pin(b3470, 0x6F0F3499, "mov ecx, dword ptr [0x6fbc5fb0]")[0]
          and pin(b3470, 0x6F0F34A3, "push 2")[0]
          and pin(b3470, 0x6F0F34AC, "call 0x6f107f80")[0])

    # ---- G6: 引擎侧 'Ablr'/'Acrg'/'Babr' 语义名定谳 ----
    emit("-- G6 'Ablr'/'Acrg'/'Babr' 引擎侧语义名定谳（Agile 注册桩→工厂单例→MSVC RTTI＋bit4 调用类） --")
    keys_spec = [
        ("Ablr", 0x41626C72, 0x6F40D560, 0x6FBE705C, 0x6F3F7ED0, 0x6162696C, 0x6F009CB6,
         0x6F99BC40, ".?AV?$InstanceGenerator@VCAbilityBlightRegen@@@@",
         0x6F99BC50, 0x6F3FCDB0, ".?AVCAbilityBlightRegen@@"),
        ("Acrg", 0x41637267, 0x6F58BD10, 0x6FBEA814, 0x6F3F7ED0, 0x6162696C, 0x6F010256,
         0x6FA13324, ".?AV?$InstanceGenerator@VCAbilityCargo@@@@",
         0x6FA13334, 0x6F57E570, ".?AVCAbilityCargo@@"),
        ("Babr", 0x42616272, 0x6F40DCC0, 0x6FBE6F50, 0x6F511EC0, 0x42415552, 0x6F00A7F6,
         0x6F999D8C, ".?AV?$InstanceGenerator@VCBuffAuraBlightRegen@@@@",
         0x6F999D9C, 0x6F3FD160, ".?AVCBuffAuraBlightRegen@@"),
    ]
    for tag, code, stub, sing, pfn, pcode, init_va, gvt, grtti, ivt, vget, irtti in keys_spec:
        sb = func_body(stub, 0x20)
        pb = func_body(pfn, 0x10)
        ib = dis_range(init_va, init_va + 10)
        slot7 = r32(DATA, SECS, ivt + 0x1C)
        g_got, i_got = read_rtti(gvt), read_rtti(ivt)
        emit(f"  '{tag}' (0x{code:08x}): stub=0x{stub:x} singleton=0x{sing:x} parent=0x{pcode:08x}({struct.pack('>I',pcode).decode()})")
        emit(f"    init@0x{init_va:x}: {ib[0][2]} {ib[0][3]} -> gen_vt=0x{gvt:x} RTTI={g_got}")
        emit(f"    inst_vt=0x{ivt:x} slot7=0x{slot7:x} RTTI={i_got}")
        check(f"G6.{tag} 注册桩＋父 tag＋工厂 RTTI＋实例 vt 槽7 RTTI 全钉",
              pin(sb, stub, f"push 0x{sing:x}")[0]
              and pin(sb, stub + 5, f"call 0x{pfn:x}")[0]
              and pin(sb, stub + 12, f"mov ecx, 0x{code:x}")[0]
              and pin(sb, stub + 17, "call 0x6f0308c0")[0]
              and pin(pb, pfn, f"mov eax, 0x{pcode:x}")[0]
              and ib[0][2] == "mov" and f"0x{gvt:x}" in ib[0][3]
              and g_got == grtti and slot7 == vget and i_got == irtti)
    # Verify bit4 / Ablr consumer classes via exact vtable slots
    vt_checks = [
        ("CAbilitySoulTrapped::slot189 (set bit4)", 0x6F9DF0F0, 189, 0x6F4FA550, ".?AVCAbilitySoulTrapped@@"),
        ("CAbilitySoulTrapped::slot41 (clear bit4)", 0x6F9DF0F0, 41, 0x6F4E2900, ".?AVCAbilitySoulTrapped@@"),
        ("CAbilityCargoHold::slot195 (clear bit4)", 0x6F9B5580, 195, 0x6F57DAC0, ".?AVCAbilityCargoHold@@"),
        ("CAbilityBunker::slot195 (clear bit4)", 0x6F9C74AC, 195, 0x6F57DAC0, ".?AVCAbilityBunker@@"),
        ("CAbilityEntangleCargo::slot195 (clear bit4)", 0x6F9F7EA0, 195, 0x6F57DAC0, ".?AVCAbilityEntangleCargo@@"),
        ("CAbilityDevourCargo::slot195 (clear bit4)", 0x6FA1BAC4, 195, 0x6F57DAC0, ".?AVCAbilityDevourCargo@@"),
        ("CAbilityMeatCargo::slot195 (clear bit4)", 0x6FA40E70, 195, 0x6F57DAC0, ".?AVCAbilityMeatCargo@@"),
        ("CAbilityCargoLoad::slot265 (->0x6f582330->set)", 0x6FA13A9C, 265, 0x6F56D8D0, ".?AVCAbilityCargoLoad@@"),
        ("CAbilityExhume::slot266 (->0x6f582330->set)", 0x6FA27F28, 266, 0x6F5B94B0, ".?AVCAbilityExhume@@"),
        ("CAbilityMeatLoad::slot265 (->0x6f582330->set)", 0x6FA415B8, 265, 0x6F6129E0, ".?AVCAbilityMeatLoad@@"),
        ("CAbilityAuraBlightRegen::slot208 (Ablr)", 0x6F99A7F4, 208, 0x6F3E1690, ".?AVCAbilityAuraBlightRegen@@"),
        ("CBuffUnsummon::slot207 (Ablr imm)", 0x6FA0C470, 207, 0x6F5708F0, ".?AVCBuffUnsummon@@"),
        ("CBuffUnsummon::slot213 (Ablr imm)", 0x6FA0C470, 213, 0x6F580260, ".?AVCBuffUnsummon@@"),
    ]
    bad_vt = []
    for desc, vt, slot, fn, want_r in vt_checks:
        got_fn, got_r = r32(DATA, SECS, vt + slot * 4), read_rtti(vt)
        emit(f"  消费类 {desc}: vt=0x{vt:x}[{slot}]=0x{got_fn:x} RTTI={got_r}")
        if got_fn != fn or got_r != want_r:
            bad_vt.append(desc)
    check("G6.consumers bit4('Acrg' 载具内标志) 与 'Ablr'(荒地回血) 13 项宿主类虚槽 RTTI 全钉",
          not bad_vt, "；".join(bad_vt) if bad_vt else "13/13 OK")

    emit(f"\n-- 断言 {len(CHECKS)} 项：PASS={sum(1 for _, ok in CHECKS if ok)} FAIL={sum(1 for _, ok in CHECKS if not ok)} --")
    return 0 if all(ok for _, ok in CHECKS) else 1


if __name__ == "__main__":
    root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    os.chdir(root)
    rc = run()
    text = "\n".join(EMIT_LINES) + "\n"
    if "--write" in sys.argv:
        assert rc == 0, f"FAIL>0，拒绝落盘（rc={rc}）"
        out = os.path.join(root, SUMMARY_REL)
        with open(out, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
        print(f"written: {out} ({len(text.encode('utf-8'))} B) sha256={hashlib.sha256(text.encode('utf-8')).hexdigest()}")
    elif "--check" in sys.argv:
        out = os.path.join(root, SUMMARY_REL)
        disk = open(out, "r", encoding="utf-8", newline="\n").read()
        same = disk == text
        print(f"check: {'SAME' if same else 'MISMATCH'} ({len(disk.encode('utf-8'))} B) sha256={hashlib.sha256(disk.encode('utf-8')).hexdigest()}")
        sys.exit(0 if same else 2)
    else:
        print(f"dry-run rc={rc} checks={len(CHECKS)} pass={sum(1 for _, ok in CHECKS if ok)} fail={sum(1 for _, ok in CHECKS if not ok)}")
        for n, ok in CHECKS:
            if not ok:
                print("  FAIL:", n)
    sys.exit(rc)
