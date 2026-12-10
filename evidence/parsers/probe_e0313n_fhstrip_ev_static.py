#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313n_fhstrip_ev_static.py — E-0313 增补（FHSTRIP-EV）静态取证探针（零桥 capstone 纯字节读）

FHRES-W R216 移交面清账（任务三件；查库命中即引不重复取证）：
  §0 目标身份（Game.dll sha256＋E-0011 导入面对拍）
  §1 ①FUN_6f87b100 驱动宿主静态定谳：
     1.1 相对转移面全 .text 复核（E8+E9 双码——R215「E8 caller=0」普查盲区勘正锚）
     1.2 全镜像 dword 绝对引用扫描（表/虚候选收束；方法验证锚两件）
     1.3 尾跳链：0x6f766817→FUN_6f87b100；薄包装 FUN_6f766810/FUN_6f766820；getter FUN_6f766760 惰建全体
     1.4 内层动作开关 FUN_6f76f060（17 case 表＋逐 case 体；case15=条带通道）
     1.5 外层动作开关 FUN_6f363020（21 case 表＋逐 case 体；case20→内 15）
     1.6 环境臂 FUN_6f3681c0（bounds/日夜模型站/21 op 序列机械提取/op20 断言）
     1.7 走查体派发站 re-pin（EV6 在档 0x6f099446/49/4d/54）＋wf vt 槽位对拍
  §2 ②FUN_6f87a9d0 条带体绘制 callee 静态面（有序 call 序列＋一跳分类＋GL/顶点提交面 IAT pin；
     产品消费边界＝世界渲染窗，本窗只登记不定谳）
用法：
  python -I evidence/parsers/probe_e0313n_fhstrip_ev_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313n-fhstrip-ev-static.txt（确定性输出，双跑同哈希）。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa: E402

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313n-fhstrip-ev-static.txt")

# —— 已在库事实（引用不改）：E-0313 增补（FHRES-EV）§B 定谳（条带体/管理器壳归属、E8 caller=0 沿留）、
#    E-0313 增补（FHDRV-EV6）§A 行 509/568/569（wf vt 表首 0x6f98dcd0、走查体 FUN_6f099210 自派发序
#    槽 11→12→13、槽 12=CGameUI 独占覆写恰 1）、E-0313 EV3 A/FXENV-EV2（壳 FUN_6f766820=环境总推进
#    FUN_6f770670 尾段 0x6f770705；管理器 [FUN_6f770f50()+0x34] 0x30B ctor FUN_6f879fa0）、
#    E-0313 摘要 e0313m §2.7 callee 全谱、E-0295/E-0254（基 A/B 恒等站与槽 21 wrapper）、E-0011
#    （OPENGL32.dll 50 函数：gl{Vertex,TexCoord,Normal,Color}Pointer+glDrawElements，无 glBegin/glEnd）。

FUN_SHELL = 0x6F87B100      # 条带绘制壳（本窗定谳对象）
FUN_BODY = 0x6F87A9D0       # 条带体
FUN_PFSHELL = 0x6F87B640    # 每帧壳（对拍锚）
FUN_PFBODY = 0x6F87B3B0     # 每帧体
FUN_MGR_CTOR = 0x6F879FA0   # 管理器 ctor
FUN_REC_CTOR = 0x6F879ED0   # 记录 ctor
FUN_CREATE = 0x6F87A1F0     # 创建/装填体
FUN_INSTALL_I = 0x6F87B200  # 装配体·索引式
FUN_INSTALL_R = 0x6F87B230  # 装配体·记录级
FUN_MGR_ADD = 0x6F87B130    # 管理器 add
FUN_ASL_SET = 0x6F87B1B0    # AvgSegLen setter
FUN_MOVE = 0x6F87A7F0       # Move
FUN_WRAP_DRAW = 0x6F766810  # 条带薄包装（本窗新证）
FUN_WRAP_ADV = 0x6F766820   # 每帧薄包装（对合在档）
FUN_MGR_GET = 0x6F766760    # 闪电管理器 getter（惰建）
FUN_ENV_GET = 0x6F770F50    # 环境结构地址 getter
FUN_ENVADV = 0x6F770670     # 环境总推进（在档宿主）
FUN_INNER = 0x6F76F060      # 内层动作开关
INNER_TBL = 0x6F76F148
FUN_OUTER = 0x6F363020      # 外层动作开关
OUTER_TBL = 0x6F3632D0
FUN_ARM = 0x6F3681C0        # 环境臂（wf vt 槽 12 覆写）
ARM_END = 0x6F3683F0        # 后继（wf vt 槽 10 覆写体）
FUN_MDL_GUARD = 0x6F185450  # 模型推进守卫转发
FUN_MDL_CORE = 0x6F1331D0   # 守卫内核
FUN_RECVDMG = 0x6F67DC40    # 方法验证锚（CUnit vt+0x120）
VT_PRIMARY = 0x6F98DCD0     # wf/CGameUI 主 vt（EV6 在档）
WALK = 0x6F099210           # 走查体（EV6 在档派发容器）

CALLEE_ARCHIVE = [0x6F0E3AD0, 0x6F0E3A00, 0x6F0E39F0, 0x6F0E39E0, 0x6F0E3970,
                  0x6F1AA530, 0x6F771F7A, 0x6F1AB2D0, 0x6F0E3950, 0x6F0E36D0,
                  0x6F0E3710, 0x6F0E34B0, 0x6F0E38D0, 0x6F0E38E0, 0x6F0E35B0]


def main():
    img = PeImage(GAME)
    checks = []
    lines = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    def note(s):
        lines.append(s)

    def rd(va, n):
        off = img.va2off(va)
        assert off is not None, "unmapped 0x%08x" % va
        return img.data[off:off + n]

    def u32(va):
        return struct.unpack_from("<I", rd(va, 4))[0]

    def pin(va, expect, note_):
        va = int(va, 16) if isinstance(va, str) else va
        b = rd(va, len(expect) // 2).hex()
        note("  [pin] 0x%08x = %s  # %s" % (va, b, note_))
        chk("pin.%08x" % va, b == expect, "%s != %s" % (b, expect))

    def rel_call(va):
        assert rd(va, 1) == b"\xe8", "not E8 @0x%08x" % va
        return (va + 5 + struct.unpack_from("<i", rd(va + 1, 4))[0]) & 0xFFFFFFFF

    def rel_jmp(va):
        assert rd(va, 1) == b"\xe9", "not E9 @0x%08x" % va
        return (va + 5 + struct.unpack_from("<i", rd(va + 1, 4))[0]) & 0xFFFFFFFF

    _, tva, tvsz, traw, trsz = img.secs[0]
    td = img.data[traw:traw + trsz]

    def rel_sites(target, codes=(0xE8, 0xE9)):
        out = []
        n = len(td) - 5
        for i in range(n):
            if td[i] in codes:
                r = struct.unpack_from("<i", td, i + 1)[0]
                if (tva + i + 5 + r) & 0xFFFFFFFF == target:
                    out.append((tva + i, "E8" if td[i] == 0xE8 else "E9"))
        return out

    def host_of(station):
        v = station - 1
        while v > tva:
            if img.data[img.va2off(v)] == 0xCC:
                return v + 1
            v -= 1
        return None

    def abs_refs(val):
        pat = struct.pack("<I", val)
        out = []
        for name, base, vsize, raw, rsize in img.secs:
            blob = img.data[raw:raw + min(vsize, rsize)]
            i = 0
            while True:
                j = blob.find(pat, i)
                if j < 0:
                    break
                out.append((name, base + j))
                i = j + 1
        return out

    def dis_to(va, maxb, stop_at):
        off = img.va2off(va)
        out = []
        for ins in img.md.disasm(img.data[off:off + maxb], va):
            out.append((ins.address, ins.size, ins.mnemonic, ins.op_str))
            if ins.address + ins.size > stop_at:
                break
        return out

    # —— 导入表解析（E-0011 对拍用）——
    def parse_imports():
        e = struct.unpack_from("<I", img.data, 0x3C)[0]
        opt = e + 24
        dd = opt + 0x60
        imp_rva, imp_sz = struct.unpack_from("<II", img.data, dd + 8)
        res = {}
        i = 0
        while True:
            oft, ts, fc, nva, fva = struct.unpack_from("<IIIII", img.data, img.va2off(img.base + imp_rva) + 20 * i)
            if oft == 0 and nva == 0:
                break
            dll = img.cstr(img.base + nva, 64)
            entries = []
            walk = oft if oft else fva
            k = 0
            while True:
                th = u32(img.base + walk + 4 * k)
                if th == 0:
                    break
                if th & 0x80000000:
                    entries.append(("#%d" % (th & 0x7FFFFFFF), img.base + fva + 4 * k))
                else:
                    entries.append((img.cstr(img.base + th + 2, 64), img.base + fva + 4 * k))
                k += 1
            res[dll] = entries
            i += 1
        return res

    imports = parse_imports()
    gl = None
    for dll, ents in imports.items():
        if dll.lower().replace(".dll", "") == "opengl32":
            gl = (dll, ents)
    chk("imports.opengl32.count", gl is not None and len(gl[1]) == 50,
        "%s 导入 %d 项（E-0011=50）" % (gl[0] if gl else "?", len(gl[1]) if gl else -1))
    gl_names = dict(gl[1]) if gl else {}
    chk("imports.opengl32.drawelements", "glDrawElements" in gl_names, "顶点数组路径名在面（E-0011）")
    iat_by_va = {}
    for dll, ents in imports.items():
        for nm, va in ents:
            iat_by_va[va] = "%s!%s" % (dll, nm)

    # ============================== §0 ==============================
    note("== §0 目标身份 ==")
    chk("game_sha256", img.sha256 == EXPECTED_GAME_SHA256, img.sha256)
    note("  Game.dll sha256 = %s %s" % (img.sha256, "OK" if img.sha256 == EXPECTED_GAME_SHA256 else "MISMATCH"))
    note("  导入 DLL %d 个（含 OPENGL32.glDrawElements＝E-0011 顶点数组路径对拍）" % len(imports))

    # ============================== §1.1 相对转移面 ==============================
    note("")
    note("== §1.1 相对转移面全 .text 复核（E8+E9 双码；R215 普查=E8-only 盲区勘正锚） ==")
    anchors = ((FUN_SHELL, "条带壳"), (FUN_BODY, "条带体"), (FUN_PFSHELL, "每帧壳"), (FUN_PFBODY, "每帧体"),
               (FUN_MGR_CTOR, "mgr ctor"), (FUN_REC_CTOR, "rec ctor"), (FUN_CREATE, "创建装填"),
               (FUN_INSTALL_I, "装配索引"), (FUN_INSTALL_R, "装配记录级"), (FUN_MGR_ADD, "mgr add"),
               (FUN_ASL_SET, "ASL setter"), (FUN_MOVE, "Move"))
    relmap = {}
    for t, lab in anchors:
        relmap[t] = rel_sites(t)
        note("  0x%08x %s: %s" % (t, lab, ", ".join("0x%08x/%s" % s for s in relmap[t]) or "0 站"))
    chk("rel.shell.exact", relmap[FUN_SHELL] == [(0x6F766817, "E9")],
        "条带壳恰 1 站＝0x6f766817/E9（尾跳）")
    chk("rel.body.exact", relmap[FUN_BODY] == [(0x6F87B120, "E8")], "条带体恰 1 站（在档对合）")
    chk("rel.pfshell.exact", relmap[FUN_PFSHELL] == [(0x6F766835, "E8")], "每帧壳恰 1 站")
    chk("rel.wrapadv.exact", rel_sites(FUN_WRAP_ADV) == [(0x6F770705, "E8")],
        "每帧薄包装恰 1 站＝0x6f770705（EV3 A/FXENV-EV2 在档：环境总推进尾段）")
    chk("rel.wrapadv.host", host_of(0x6F770705) == FUN_ENVADV,
        "站 0x6f770705 宿主＝0x%08x＝FUN_6f770670 环境总推进（在档）" % host_of(0x6F770705))
    chk("rel.installi.exact", relmap[FUN_INSTALL_I] == [(0x6F76F5AF, "E8")], "装配·索引式恰 1 站（在档）")
    chk("rel.zeros.b230.add.asl", relmap[FUN_INSTALL_R] == [] and relmap[FUN_MGR_ADD] == [] and relmap[FUN_ASL_SET] == [],
        "装配·记录级/mgr add/ASL setter 全 0 站（表/虚候选维持在档）")
    h817 = host_of(0x6F766817)
    note("  站 0x6f766817 宿主回溯＝0x%08x（头 %s）" % (h817, rd(h817, 8).hex()))
    chk("rel.e9host.isthewrapper", h817 == FUN_WRAP_DRAW, "E9 站宿主＝薄包装 FUN_6f766810 本体")

    # ============================== §1.2 全镜像绝对引用 ==============================
    note("")
    note("== §1.2 全镜像 dword 绝对引用扫描（表/虚候选收束） ==")
    note("  方法验证锚：FUN_6f67dc40（CUnit vt+0x120，E-0240 在档）")
    r1 = abs_refs(FUN_RECVDMG)
    note("    命中 %s" % ("; ".join("%s@0x%08x" % r for r in r1)))
    chk("abs.methodvalidate", r1 == [(".rdata", 0x6FA4A824)], "恰 1 命中＝0x6fa4a824＝0x6fa4a704+0x120")
    for t, lab in ((FUN_SHELL, "条带壳"), (FUN_BODY, "条带体"), (FUN_PFSHELL, "每帧壳"),
                   (FUN_PFBODY, "每帧体"), (FUN_INSTALL_I, "装配索引"), (FUN_INSTALL_R, "装配记录级")):
        r = abs_refs(t)
        note("  0x%08x %s: %s" % (t, lab, "; ".join("%s@0x%08x" % x for x in r) or "0 站（全六段）"))
        chk("abs.zero.%08x" % t, r == [], "无任何绝对引用＝非 vtable/函数表成员")
    r2 = abs_refs(FUN_ARM)
    note("  0x%08x 环境臂: %s" % (FUN_ARM, "; ".join("%s@0x%08x" % x for x in r2)))
    chk("abs.arm.slot12", r2 == [(".rdata", VT_PRIMARY + 0x30)],
        "恰 1 命中＝0x%08x＝wf vt 槽 12 地址（EV6 在档对合）" % (VT_PRIMARY + 0x30))
    note("  vt 槽位对拍：u32(0x6f98dcfc)=0x%08x（槽 11=帧宿主）/u32(0x6f98dd00)=0x%08x（槽 12=环境臂）"
         "/u32(0x6f98dd04)=0x%08x（槽 13，EV6 在档）" % (u32(VT_PRIMARY + 0x2C), u32(VT_PRIMARY + 0x30), u32(VT_PRIMARY + 0x34)))
    chk("vt.slot11", u32(VT_PRIMARY + 0x2C) == 0x6F368480, "槽 11＝FUN_6f368480（EV6 在档）")
    chk("vt.slot12", u32(VT_PRIMARY + 0x30) == FUN_ARM, "槽 12＝FUN_6f3681c0（EV6 在档）")
    chk("vt.slot13", u32(VT_PRIMARY + 0x34) == 0x6F0A2270, "槽 13＝FUN_6f0a2270（EV6 在档）")
    chk("vt.col", u32(VT_PRIMARY - 4) == 0x6FA86BD8, "vt-4 COL=0x6fa86bd8（EV6 行 509 在档）")

    # ============================== §1.3 尾跳链 ==============================
    note("")
    note("== §1.3 尾跳链与薄包装（FUN_6f87b100 的直接驱动） ==")
    tgt_e9 = rel_jmp(0x6F766817)
    pin("6f766817", "e9e4481100", "jmp rel32→0x%08x＝FUN_6f87b100（尾跳＝E8-only 普查盲区勘正）" % tgt_e9)
    chk("e9.target", tgt_e9 == FUN_SHELL, "E9 目标＝条带壳")
    note("  1.3a 条带薄包装 FUN_6f766810 全体（12 B）：")
    for a, sz, m, o in dis_to(FUN_WRAP_DRAW, 0x40, FUN_WRAP_DRAW + 12):
        note("    0x%08x  %s %s" % (a, m, o))
    pin("6f766810", "e84bffffff8bc8e9e4481100", "call FUN_6f766760; mov ecx,eax; jmp FUN_6f87b100")
    chk("wrapdraw.call", rel_call(FUN_WRAP_DRAW) == FUN_MGR_GET, "call 目标＝getter FUN_6f766760")
    note("  1.3b 每帧薄包装 FUN_6f766820 全体（对合在档 EV3 A/FXENV-EV2）：")
    for a, sz, m, o in dis_to(FUN_WRAP_ADV, 0x40, FUN_WRAP_ADV + 0x1E):
        note("    0x%08x  %s %s" % (a, m, o))
    pin("6f766820", "558becf30f10450851f30f110424", "push ebp; mov ebp,esp; movss xmm0,[ebp+8]; push ecx; movss [esp],xmm0")
    chk("wrapadv.calls", rel_call(0x6F76682E) == FUN_MGR_GET and rel_call(0x6F766835) == FUN_PFSHELL,
        "call getter→ecx；call FUN_6f87b640(dt 值传参)")
    note("  1.3c 闪电管理器 getter FUN_6f766760 惰建全体（对合 E-0313 行 69 在档）：")
    for a, sz, m, o in dis_to(FUN_MGR_GET, 0x80, FUN_MGR_GET + 0x70):
        note("    0x%08x  %s %s" % (a, m, o))
    chk("mgrget.envget", rel_call(0x6F766784) == FUN_ENV_GET, "0x6f766784 call FUN_6f770f50")
    chk("mgrget.gate", rd(0x6F76678B, 5) == bytes.fromhex("837e340075"), "cmp [esi+0x34],0; jne 惰建门")
    chk("mgrget.alloc", rd(0x6F766791, 11) == bytes.fromhex("6a006aff689420956f6a30"),
        "push 0; push -1; push 0x6f952094; push 0x30（alloc(0x30, tag 0x6f952094, -1, 0)）")
    chk("mgrget.ctor", rel_call(0x6F7667B1) == FUN_MGR_CTOR, "0x6f7667b1 call FUN_6f879fa0（ctor）")
    chk("mgrget.store", rd(0x6F7667BA, 3) == bytes.fromhex("894634"), "mov [esi+0x34],eax（存管理器）")
    pin("6f770f50", "b850e1be6fc3", "mov eax,0x6fbee150; ret（环境结构地址 getter）")
    note("  getter E8 caller 全谱（9 站）＝闪电柄壳族共享惰建口：")
    for s, k in rel_sites(FUN_MGR_GET):
        note("    0x%08x/%s ∈ 0x%08x" % (s, k, host_of(s)))

    # ============================== §1.4 内层动作开关 ==============================
    note("")
    note("== §1.4 内层动作开关 FUN_6f76f060（17 case；jmp [ecx*4+0x6f76f148]） ==")
    pin("6f76f060", "83f91077 25ff248d48f176 6f".replace(" ", ""), "cmp ecx,0x10; ja; jmp [ecx*4+0x6f76f148]")
    inner_tbl = [u32(INNER_TBL + 4 * i) for i in range(17)]
    for i, t in enumerate(inner_tbl):
        note("  case %2d -> 0x%08x" % (i, t))
    strip_case15 = inner_tbl[15]
    chk("inner.case15.station", strip_case15 == 0x6F76F143, "case15 体＝0x6f76f143")
    tgt15 = rel_jmp(0x6F76F143)
    pin("6f76f143", "e9c876ffff", "case15 尾跳→0x%08x＝FUN_6f766810（条带薄包装）" % tgt15)
    chk("inner.case15.target", tgt15 == FUN_WRAP_DRAW, "内层条带通道＝case15→薄包装")
    note("  逐 case 体转录（首 4 指令）：")
    inner_fwd = {}
    for i, t in enumerate(inner_tbl):
        ins = dis_to(t, 24, t + 24)[:4]
        txt = " | ".join("%s %s" % (m, o) for _, _, m, o in ins)
        note("    case %2d @0x%08x: %s" % (i, t, txt))
        if ins and ins[0][2] == "jmp":
            inner_fwd[i] = int(ins[0][3], 16)
        elif len(ins) >= 2 and ins[1][2] == "jmp":
            inner_fwd[i] = int(ins[1][3], 16)
    chk("inner.uniquewrap", sum(1 for v in inner_fwd.values() if v == FUN_WRAP_DRAW) == 1,
        "全表恰 1 case 直达薄包装＝case15（条带通道唯一性）")

    # ============================== §1.5 外层动作开关 ==============================
    note("")
    note("== §1.5 外层动作开关 FUN_6f363020（21 case；jmp [eax*4+0x6f3632d0]） ==")
    pin("6f363092", "8b450883f815", "mov eax,[ebp+8]; cmp eax,0x15（p1=op code）")
    pin("6f363098", "0f8728020000", "ja default")
    pin("6f36309e", "ff2485d032366f", "jmp [eax*4+0x6f3632d0]")
    outer_tbl = [u32(OUTER_TBL + 4 * i) for i in range(21)]
    note("  外→内映射（case 体：mov ecx,K; call FUN_6f76f060 ＝转发；特形体全转录）：")
    outer_map = {}
    for i, t in enumerate(outer_tbl):
        ins = dis_to(t, 60, t + 60)
        kv = None
        callt = None
        body = []
        for a, sz, m, o in ins:
            body.append("0x%08x %s %s" % (a, m, o))
            if m == "mov" and o.startswith("ecx,") and kv is None:
                try:
                    kv = int(o.split(",")[1], 16)
                except ValueError:
                    kv = None
            if m == "call" and callt is None:
                callt = int(o, 16)
            if m == "ret":
                break
        outer_map[i] = (kv, callt)
        note("    case %2d @0x%08x K=%s call=0x%08x" % (i, t, "0x%x" % kv if kv is not None else "-", callt or 0))
        if callt != FUN_INNER:
            note("      特形体：" + " | ".join(body))
    fwd20 = [i for i, (kv, ct) in outer_map.items() if ct == FUN_INNER and kv == 0xF]
    chk("outer.case20.strip", fwd20 == [20], "外层 case20 → 内层 K=0xf（条带通道）唯一")
    chk("outer.fwd.count", sum(1 for kv, ct in outer_map.values() if ct == FUN_INNER) == 15,
        "恰 15 case 为直转发体＋6 特形体（case0/12/13/15/16/18）")
    chk("outer.case20.body", rd(0x6F36316F, 17) == bytes.fromhex("b90f0000 00e8e7be40005f5e5b5dc21000".replace(" ", "")),
        "case20 体＝mov ecx,0xf; call FUN_6f76f060; pop×4; ret 0x10")
    chk("outer.tblunref.bodies", 0x6F363289 not in outer_tbl and 0x6F36329B not in outer_tbl,
        "外层尾域体 0x6f363289（mov ecx,0xd 转发形，站 0x6f36328e）/0x6f36329b（条件 extras 形）不由 21 表项引用＝表外遗留，可达性沿留")
    note("  外层尾域补录（0x6f363289..0x6f3632c6，表外体转录）：")
    for a, sz, m, o in dis_to(0x6F363289, 0x3C, 0x6F3632C6):
        note("    0x%08x  %s %s" % (a, m, o))

    # ============================== §1.6 环境臂 ==============================
    note("")
    note("== §1.6 环境臂 FUN_6f3681c0（wf vt 槽 12 覆写；21 op 序列） ==")
    chk("arm.bounds", rd(ARM_END - 2, 2) == b"\xcc\xcc" and rd(ARM_END, 1) != b"\xcc",
        "体界＝[0x6f3681c0,0x6f3683f0)；后继 0x6f3683f0＝wf vt 槽 10 覆写体")
    pin("6f3681c0", "568bf133d28b8e38030000", "push esi; mov esi,ecx; xor edx,edx; mov ecx,[esi+0x338]")
    chk("arm.mdl1", rel_call(0x6F3681CB) == FUN_MDL_GUARD, "0x6f3681cb call FUN_6f185450（[esi+0x338] 日夜模型推进守卫）")
    chk("arm.mdl2", rel_call(0x6F3681D8) == FUN_MDL_GUARD, "0x6f3681d8 call FUN_6f185450（[esi+0x33c]）")
    chk("arm.mdl3", rel_call(0x6F3681E9) == FUN_MDL_GUARD, "0x6f3681e9 call FUN_6f185450（[esi+0x354] 非零门控）")
    pin("6f185450", "8b492085c9", "mov ecx,[ecx+0x20]; test ecx,ecx（守卫；非零→FUN_6f1331d0）")
    _jne_tgt = (0x6F18545B + struct.unpack_from("<i", rd(0x6F185457, 4))[0]) & 0xFFFFFFFF
    chk("arm.mdlcore", rd(0x6F185455, 2) == b"\x0f\x85" and _jne_tgt == FUN_MDL_CORE,
        "jne rel32→0x%08x＝FUN_6f1331d0（0x6f133 模型带）" % _jne_tgt)
    note("  21 op 调用站机械提取（p1=op code＝末位 push；p2..p4＝先位 push）：")
    ops = []
    cur_pushes = []
    for a, sz, m, o in dis_to(FUN_ARM, ARM_END - FUN_ARM, ARM_END):
        if m == "push":
            cur_pushes.append((a, o))
        elif m == "call" and o == "0x%x" % FUN_OUTER:
            if len(cur_pushes) >= 4:
                p1, p2, p3, p4 = (cur_pushes[-1][1], cur_pushes[-2][1], cur_pushes[-3][1], cur_pushes[-4][1])
                ops.append((a, p1, p2, p3, p4))
            else:
                ops.append((a, "?", "?", "?", "?"))
            cur_pushes = []
        elif m in ("ret", "jmp"):
            cur_pushes = []
    for a, p1, p2, p3, p4 in ops:
        note("    站 0x%08x  op=%s p2=%s p3=%s p4=%s" % (a, p1, p2, p3, p4))
    chk("arm.opcount", len(ops) == 21, "恰 21 op（外层 21 case 全枚举）")
    strip_op = [op for op in ops if op[1] == "0x14"]
    chk("arm.op14", len(strip_op) == 1 and strip_op[0][0] == 0x6F368368 and strip_op[0][2] == "2",
        "op=0x14（条带通道，外层 case20）恰 1 站＝0x6f368368（p2=2, p3=4, p4=edi）")
    chk("arm.opf.once", sum(1 for op in ops if op[1] == "0xf") == 1,
        "op=0xf（外层 case15 特形体→FUN_6f367980）恰 1 站＝0x6f36837c（与内层 K=0xf 编号偶合，业务沿留）")
    chk("arm.callers.zero", rel_sites(FUN_ARM) == [], "E8/E9 caller＝0（仅虚表槽可达）")
    note("  绝对引用恰 1＝wf vt 槽 12（§1.2 对拍）；走查体自派发序（EV6 行 568 在档）re-pin：")
    pin("6f099446", "ff522c", "走查体对自身派槽 11（call [edx+0x2c]）")
    pin("6f099449", "8b07", "mov eax,[edi]（取自身 vt）")
    pin("6f09944d", "ff5030", "走查体对自身派槽 12＝环境臂（call [eax+0x30]）")
    pin("6f099454", "ff5034", "走查体对自身派槽 13（call [eax+0x34]）")
    note("  槽 12 覆写独占性（EV6 行 569 在档）：FUN_6f3681c0 全镜像 dword 引用恰 1（§1.2 复核同值）"
         "＝仅 CGameUI 类 vt 0x6f98dcd0 安装；实例＝单例 DAT_6fbe6350（0x454B，EV6 行 509 在档）。")

    # ============================== §2 条带体绘制 callee 面 ==============================
    note("")
    note("== §2 ②FUN_6f87a9d0 条带体绘制 callee 静态面（世界渲染窗消费面＝只登记） ==")
    body_ins = dis_to(FUN_BODY, FUN_SHELL - FUN_BODY, FUN_SHELL)
    seq = []
    indirect = []
    for a, sz, m, o in body_ins:
        if m == "call":
            if o.startswith("0x"):
                seq.append((a, int(o, 16), "direct"))
            else:
                indirect.append((a, m, o))
    note("  2.1 有序直接 call 序列（%d 站）：" % len(seq))
    for a, t, k in seq:
        h, _ = None, None
        note("    0x%08x call 0x%08x" % (a, t))
    note("  体内外转 call census（%d 站）：" % len(indirect))
    for a, m, o in indirect:
        note("    0x%08x %s %s" % (a, m, o))
    dedup = []
    for _, t, _k in seq:
        if t not in dedup:
            dedup.append(t)
    chk("body.callees.archive15", dedup[:15] == CALLEE_ARCHIVE,
        "去重序前 15 项与在档 e0313m §2.7 全谱逐项对合")
    chk("body.callees.tail3", dedup[15:] == [0x6F0E3520, 0x6F0E3670, 0x6F0E36C0],
        "尾段三 callee＝0x6f0e3520/0x6f0e3670/0x6f0e36c0（在档 §2.7 缺登＝本窗勘正，共 18 unique）")
    note("  2.1b 尾段三站字节 pin（勘正锚）：")
    for st, tt in ((0x6F87B0C5, 0x6F0E3520), (0x6F87B0CA, 0x6F0E3670), (0x6F87B0CF, 0x6F0E36C0)):
        chk("tail3.%08x" % st, rel_call(st) == tt,
            "0x%08x call 0x%08x（e8 %s）" % (st, rel_call(st), rd(st + 1, 4).hex()))
        note("    [pin] 0x%08x = e8%s  # call 0x%08x" % (st, rd(st + 1, 4).hex(), tt))
    note("  2.2 在档恒等站对合（E-0295/E-0254/EV6）：")
    note("    恒等基装卸五站：0x6f87abb7/0x6f87b0d9→FUN_6f0e39e0（槽 21 wrapper）、0x6f87abc1/0x6f87b0e3→"
         "FUN_6f0e3970（基 A thunk）、0x6f87b0ef→FUN_6f0e3950（第三恒等站，edx=0x6fbf177c, ecx=0）")
    note("    回调分派：0x6f87aa1d call esi（在档 §2.4；体内外转唯一站）")
    chk("seq.identity", (0x6F87ABB7, 0x6F0E39E0) in [(a, t) for a, t, _ in seq]
        and (0x6F87ABC1, 0x6F0E3970) in [(a, t) for a, t, _ in seq]
        and (0x6F87B0D9, 0x6F0E39E0) in [(a, t) for a, t, _ in seq]
        and (0x6F87B0E3, 0x6F0E3970) in [(a, t) for a, t, _ in seq]
        and (0x6F87B0EF, 0x6F0E3950) in [(a, t) for a, t, _ in seq],
        "恒等基装卸五站全在序（槽 21 wrapper/基 A thunk/第三恒等站）")
    chk("seq.callback", rd(0x6F87AA1D, 2) == bytes.fromhex("ffd6"), "回调分派 call esi（在档 §2.4）")

    note("  2.3 callee 一跳分类与绘制带纵深（递归 ≤3 仅限 0x6f1a 绘制带；IAT/thunk pin）：")
    def body_bounds(fn):
        v = fn
        end = None
        for k in range(0x8000):
            w = v + k
            if img.data[img.va2off(w)] == 0xCC and img.data[img.va2off(w + 1)] == 0xCC:
                end = w
                break
        return end

    def iat_hits(lo, hi):
        blob = rd(lo, hi - lo)
        hits = []
        for va, nm in sorted(iat_by_va.items()):
            j = blob.find(struct.pack("<I", va))
            if j >= 0:
                hits.append(nm)
        return hits

    def is_thunk(fn):
        return rd(fn, 2) == b"\xff\x25"

    draw_band = (0x6F1AA000, 0x6F1B0000)
    visited = set()
    iat_paths = []
    queue = [(c, 1, "FUN_%08x" % FUN_BODY) for c in dedup]
    db_desc = 0
    note("  一跳分类（全 %d unique callee）：" % len(dedup))
    while queue:
        fn, depth, path = queue.pop(0)
        if fn in visited:
            continue
        visited.add(fn)
        if is_thunk(fn):
            nm = iat_by_va.get(u32(fn + 2), "?")
            note("    FUN_%08x [thunk 6B] → %s（path=%s）" % (fn, nm, path))
            iat_paths.append((path + "->FUN_%08x" % fn, nm))
            continue
        end = body_bounds(fn)
        if end is None:
            note("    FUN_%08x 体界未定（loose）path=%s" % (fn, path))
            continue
        hits = iat_hits(fn, end)
        callees = []
        for i in range(fn - tva, end - tva - 5):
            if td[i] == 0xE8:
                tt = (tva + i + 5 + struct.unpack_from("<i", td, i + 1)[0]) & 0xFFFFFFFF
                callees.append(tt)
        tag = "drawband" if draw_band[0] <= fn < draw_band[1] else ("xform" if 0x6F0E3400 <= fn < 0x6F0E4000 else "aux")
        if tag == "drawband":
            db_desc += 1
        note("    FUN_%08x [0x%08x) %dB %s callees=%s IAT=%s" %
             (fn, end, end - fn, tag,
              ",".join("FUN_%08x" % c for c in sorted(set(callees))) if callees else "0",
              ",".join(hits) if hits else "-"))
        for hn in hits:
            iat_paths.append((path + "->FUN_%08x" % fn, hn))
        if tag == "drawband" and depth < 3:
            for c in sorted(set(callees)):
                if c not in visited:
                    queue.append((c, depth + 1, path + "->FUN_%08x" % fn))
    chk("body.thunk.import", rd(0x6F771F7A, 6) == bytes.fromhex("ff2524e4946f"),
        "0x6f771f7a＝IAT thunk jmp [0x6f94e424]＝%s" % iat_by_va.get(0x6F94E424, "?"))
    note("  IAT/thunk pin（世界渲染窗消费锚；本窗不定谳产品面）：")
    for p, hn in iat_paths:
        note("    %s ⇒ %s" % (p, hn))
    glset = set(hn for _, hn in iat_paths if hn.lower().startswith("opengl32"))
    chk("gl.face.bounded", len(glset) == 0 and db_desc >= 2,
        "负结论带界：GL IAT 名零命中（%d 个绘制带宿主纵深查尽，闭包 %d 节点）＝条带体直呼闭包内无 GL 提交面，"
        "GL/顶点数组词汇（E-0011）归设备带（E-0254 FUN_6f0f0f30 GL_MODELVIEW 面）＝世界渲染窗沿留" % (db_desc, len(visited)))

    # ---------- 汇总 ----------
    npass = sum(1 for _, ok2, _ in checks if ok2)
    note("")
    note("== 汇总 ==")
    note("PASS %d/%d" % (npass, len(checks)))
    for n2, ok2, d2 in checks:
        if not ok2:
            note("[FAIL] %s %s" % (n2, d2))
    head = "E-0313 增补（FHSTRIP-EV）静态探针 evidence/parsers/probe_e0313n_fhstrip_ev_static.py\n"
    head += "探针 sha256 %s\n目标 Game.dll sha256 %s\n\n" % (
        hashlib.sha256(open(os.path.abspath(__file__), "rb").read()).hexdigest(), img.sha256)
    out = head + "\n".join(lines) + "\n"
    if "--write" in sys.argv:
        if npass != len(checks):
            print("SELF-CHECK FAILED (%d/%d) — 不写入" % (npass, len(checks)))
            for n2, ok2, d2 in checks:
                if not ok2:
                    print("  [FAIL] %s %s" % (n2, d2))
            sys.exit(1)
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(out)
        print("WROTE %s (%d B) PASS %d/%d" % (SUMMARY_OUT, len(out.encode("utf-8")), npass, len(checks)))
    else:
        print(out)
        print("PASS %d/%d" % (npass, len(checks)))


if __name__ == "__main__":
    main()
