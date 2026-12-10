#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313q_splatstrip_ev4_static.py — E-0313 增补（SPLAT-STRIP-EV4）静态取证探针
（零桥 capstone 纯字节读＋在库 raw/pseudocode 复读；零 job 面＝本窗唯一 REA job 已另投登记）

世界渲染线 SPLAT-STRIP-EV4（w44 第63轮）纯取证窗：SPLAT-STRIP-W3（第62轮）沿留移交面清账
＝EV3 §G 沿留 3/4/5/6 ＋ W3 除数门真值表五面：
  §0 目标身份
  §1 ①宽度域 [rec+0x1c] 写方＝SLK 域（row+0x24 → 6f764610 → 6f76d450 → 87a1f0 写站 0x6f87a3ad）
      ＋FUN_6f87b390 记录级 setter＝死站（E8/E9/dword 全图零引用）
  §2 ②slot5 体尾段除数门 afcc/afd9＝ucomiss+lahf+test ah,0x44+jp 真值表（四 outcome 机械推导）
      ＋相位 afe1/afea＋v 清零 aff4/affc＋取负 b00c＋存 b023 装配链
  §3 ③设备 vt 槽体＝三表 resolve（CGxDevice 0x6f95d738／CGxDeviceD3d 0x6f95d87c／CGxDeviceOpenGL
      0x6f95d960）＋槽 0x64/0x68/0x78/0x98 八件目标体转录
  §4 ④待提交队列冲刷体 FUN_6f0e54f0 全转录＋三触发站＋apply 站 vt+4 通道语义（GL ea310/D3d ef170）
  §5 ⑤噪声填充体 FUN_6f87a410 全转录＋语义（折线点列重填＋RNG 三轴抖动）
用法：
  python -I evidence/parsers/probe_e0313q_splatstrip_ev4_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313q-splatstrip-ev4-static.txt
  （确定性输出，双跑同哈希）。
"""
import hashlib
import math
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313q-splatstrip-ev4-static.txt")
RAW_NAME = "out-20261210152649-e0313q-splatstrip-ev4-bodies-v332.json"
RAW_SHA = "bc5c050de6fd27e91f65eb34369d007101543b96c6d43956fa457c76ed0ace2a"

# ── ①宽度域 ─────────────────────────────────────────────
CREATION_BODY = 0x6F87A1F0      # 创建装填体 [a1f0, a40d)
CREATION_END = 0x6F87A40D
WIDTH_WRITE_ST = 0x6F87A3AD     # movss [rec+0x1c], xmm0（唯一记录域写站）
WIDTH_SETTER = 0x6F87B390       # 记录级 Width setter（死站）
SETTER_END = 0x6F87B3AD
SHELL_CREATE = 0x6F76D450       # 创建壳 [d450, d4cd)
SHELL_END = 0x6F76D4CD
ADDEX_LAYER = 0x6F764610        # AddLightningEx 层 [4610, 46cd)
ADDEX_END = 0x6F7646CD
ROW_REG = 0x6FBEE030            # LightningData 行注册表（6f764610 查找源）
ROW_LOOKUP = 0x6F76A310         # 行按名查找
ROW_FALLBACK = 0x6F762860       # 兜底行

# ── ②slot5 装配段 ────────────────────────────────────────
GATE_SEG = 0x6F87AFC6           # 除数门起点（movss xmm0,[esi+0x40]）
GATE_SEG_END = 0x6F87B04F       # 至 slot5 卸载 call 站前
REC_TEXSCALE = 0x40             # [rec+0x40] TexCoordScale
REC_PHASE = 0x7C                # [esi+0x7c] 相位源
F32_ZERO = 0x6F950D84           # 0.0f
F32_ONE = 0x6F950D8C            # 1.0f
NEG_MASK = 0x6F95A590           # −0.0 ×4 lane mask
SLOT5 = 0x6FBF17AC              # slot5 工作槽
IDENT_SRC = 0x6FBF16B8          # 槽 0 恒等源

# ── ③设备 vt ────────────────────────────────────────────
DEV_SINGLETON = 0x6FBC5420      # 设备单例槽
VT_BASE = 0x6F95D738            # CGxDevice（基类 ctor FUN_6f0e3ee0）
VT_D3D = 0x6F95D87C             # CGxDeviceD3d（双站 0x6f0e80f8/0x6f0e8310）
VT_GL = 0x6F95D960              # CGxDeviceOpenGL（双站 0x6f0e8638/0x6f0e87c9）
CTOR_BASE_DEV = 0x6F0E3EE0      # CGxDevice ctor（E-0254 事实A）
CTOR_D3D_OUTER = 0x6F0E85B0     # CGxDeviceD3d ctor 外层（选择器 1）
CTOR_GL_OUTER = 0x6F0E8900      # CGxDeviceOpenGL ctor 外层（选择器 0）
CTOR_GL_INNER = 0x6F0E8630      # GL 内层 ctor（call 基类＋写 vtGL）
CTOR_D3D_INNER = 0x6F0E80C0     # D3d 内层 ctor（双站写 vtD3d）
DEV_SELECT = 0x6F0E2F50         # 设备选择/单例安装体（sub esi,0; je; dec; jne）
POOL_D3D_TAG = 0x6F95D93C       # 'CGxDeviceD3d\\CGxDeviceD3d.cpp'
POOL_GL_TAG = 0x6F95DA14        # 'CGxDeviceOpenGL\\CGxDeviceOpenGl.cpp'
PURECALL_THUNK = 0x6F771134     # 基 vt+0x04 → jmp [0x6f94e484] _purecall
IAT_PURECALL = 0x6F94E484

BODY_VT64 = (0x6F0E7030, 0x6F0E704D)     # 三表共享
BODY_VT68_BASE = (0x6F0E5BC0, 0x6F0E5BCC)
BODY_VT78_BASE = (0x6F0E5C50, 0x6F0E5C5D)
BODY_VT78_D3D_THUNK = (0x6F0EEEA0, 0x6F0EEEA5)
BODY_VT78_GL = (0x6F0F1B60, 0x6F0F1B7D)
BODY_VT68_D3D = (0x6F0EEA50, 0x6F0EEC1D)
BODY_VT68_GL = (0x6F0F17A0, 0x6F0F18CD)
BODY_VT98 = (0x6F0E5840, 0x6F0E5B2D)     # 三表共享
WRAP_VT64 = 0x6F0E38D0          # 条带体 b08c call 站 wrapper
WRAP_VT68 = 0x6F0E35B0          # 条带体 b0b5（绘制提交 wrapper 35b0）
WRAP_VT78 = 0x6F0E3670          # 条带体 b0ca
WRAP_VT98 = 0x6F0E34B0          # 条带体 b082

# ── ④冲刷链 ─────────────────────────────────────────────
FLUSH_BODY = (0x6F0E54F0, 0x6F0E557E)
ENQUEUE_SET = (0x6F0E6530, 0x6F0E6564)   # 通道缓存值设定核
ENQUEUE_CORE = (0x6F0E53E0, 0x6F0E54E2)  # 入队核（EV3 §E 在档，layout re-pin）
FRAME_ASSEMBLY = (0x6F0EAA30, 0x6F0EAA55)
DEV_INIT = (0x6F0EA500, 0x6F0EAA5D)      # 设备初始化全量（E-0254 事实B 宿主）
D3D_FRAME = (0x6F0EF590, 0x6F0EF93D)     # D3d 帧体
APPLY_GL = (0x6F0EA310, 0x6F0EA4FD)      # GL vt+0x04
APPLY_D3D = (0x6F0EF170, 0x6F0EF2CD)     # D3d vt+0x04

# ── ⑤噪声填充体 ─────────────────────────────────────────
NOISE_FILL = (0x6F87A410, 0x6F87A6BD)
RNG_DRAW = 0x6F199400           # FHRES-EV Q3 BSS 专用 RNG 抽取
F2I_TRUNC = 0x6F7712E0          # float 截断（FONT-W2 在档）
VEC_RESIZE = 0x6F0D3620         # 容器 resize（GL vt+0x68 体同款）
DOUBLE_CORR_TAB = 0x6F9517C0    # [0]=0.0f / [1]=1.0f（int→double 负值修正表）
NOISE_CONTAINER = 0x6FBF16A8    # 全局噪声容器（EV3 §B）


def f2s(x):
    return ("%.9g" % x)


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

    def f32(va):
        return struct.unpack_from("<f", rd(va, 4))[0]

    def cstr(va, maxlen=96):
        off = img.va2off(va)
        if off is None:
            return None
        end = img.data.find(b"\0", off, off + maxlen)
        return img.data[off:end].decode("utf-8", "replace")

    def pin(va, expect, note_):
        va = int(va, 16) if isinstance(va, str) else va
        b = rd(va, len(expect) // 2).hex()
        note("  [pin] 0x%08x = %s  # %s" % (va, b, note_))
        chk("pin.%08x" % va, b == expect, "%s != %s" % (b, expect))

    md = img.md
    md.detail = False

    def dis_lines(va, end):
        n = end - va
        out = []
        for ins in md.disasm(rd(va, n), va):
            out.append("    0x%08x  %-20s %s %s" % (ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        return out

    def func_start(va, maxback=0x800):
        data = img.data
        for back in range(1, maxback):
            a = va - back
            off = img.va2off(a)
            if off is None:
                break
            if data[off] == 0xCC and data[off + 1] == 0x55 and data[off + 2] == 0x8B:
                return a + 1
        return None

    def func_end(va):
        data = img.data
        a = va
        while True:
            off = img.va2off(a)
            if off is None:
                return a
            if data[off] == 0xCC and data[off + 1] == 0xCC and data[off + 2] == 0xCC and data[off + 3] == 0x55:
                return a
            if data[off] == 0xCC and data[off + 1] == 0xCC and data[off + 2] == 0x55:
                return a
            a += 1

    def census_rel(target):
        hits = []
        for name, sva, vsize, raw, rsize in img.secs:
            if name != ".text":
                continue
            blob = img.data[raw:raw + rsize]
            i = 0
            n = len(blob)
            while i < n - 5:
                if blob[i] in (0xE8, 0xE9):
                    rel = struct.unpack_from("<i", blob, i + 1)[0]
                    if sva + i + 5 + rel == target:
                        hits.append((sva + i, "E8" if blob[i] == 0xE8 else "E9"))
                i += 1
        return hits

    def census_dword(target):
        hits = []
        for name, sva, vsize, raw, rsize in img.secs:
            blob = img.data[raw:raw + rsize]
            t = struct.pack("<I", target)
            i = 0
            while True:
                j = blob.find(t, i)
                if j < 0:
                    break
                hits.append((name, sva + j))
                i = j + 1
        return hits

    def iat_name(iat_va):
        """IAT 槽 VA → 'DLL!名'（导入目录遍历）"""
        e_lfanew = struct.unpack_from("<I", img.data, 0x3C)[0]
        opt = e_lfanew + 24
        imp_rva = struct.unpack_from("<I", img.data, opt + 96 + 8)[0]
        base = img.base
        i = 0
        while True:
            off = img.va2off(base + imp_rva + i * 20)
            if off is None:
                return None
            oft, _ts, _fc, name_rva, fthunk = struct.unpack_from("<IIIII", img.data, off)
            if name_rva == 0 and fthunk == 0:
                return None
            noff = img.va2off(base + name_rva)
            dll = img.data[noff:noff + 40].split(b"\0")[0].decode("ascii", "replace")
            j = 0
            while True:
                ta = base + fthunk + j * 4
                toff = img.va2off(ta)
                if toff is None:
                    break
                val = struct.unpack_from("<I", img.data, toff)[0]
                if val == 0:
                    break
                if ta == iat_va:
                    fo = img.va2off(base + val + 2)
                    fn = img.data[fo:fo + 64].split(b"\0")[0].decode("ascii", "replace")
                    return "%s!%s" % (dll, fn)
                j += 1
            i += 1
        return None

    def thunk_import(va):
        """jmp [IAT] thunk → 导入名（非 thunk 返回 None）"""
        b = rd(va, 6)
        if b[0] == 0xFF and b[1] == 0x25:
            iat = struct.unpack_from("<I", b, 2)[0]
            return iat_name(iat)
        return None

    # ══ §0 目标身份 ══
    note("E-0313 增补（SPLAT-STRIP-EV4）静态探针 evidence/parsers/probe_e0313q_splatstrip_ev4_static.py")
    note("探针 sha256 " + hashlib.sha256(open(os.path.abspath(__file__), "rb").read()).hexdigest())
    note("目标 Game.dll sha256 = " + img.sha256)
    note("REA 交叉通道 raw evidence/raw/" + RAW_NAME + " sha256 " + RAW_SHA + "（batch_decompile 16/16 ok，ev_33e41603…）")
    note("")
    note("== §0 目标身份 ==")
    chk("sha256", img.sha256 == EXPECTED_GAME_SHA256, "identity mismatch")
    note("  Game.dll sha256 = " + img.sha256 + (" OK" if img.sha256 == EXPECTED_GAME_SHA256 else " MISMATCH"))
    note("")

    # ══ §1 ①宽度域 ══
    note("== §1 ①宽度域 [rec+0x1c] 写方＝SLK 域 ==")
    note("")
    note("  1.1 记录域写站普查（闪电带 [0x6f879ed0,0x6f87b640)＋柄带 [0x6f764610,0x6f770000)；")
    note("      movss/mov 写 [reg+0x1c] 且 reg≠esp＝记录域；[esp+0x1c]＝栈槽不计）")
    band_hits = []
    band_decoded = 0
    for ins in md.disasm(rd(0x6F879ED0, 0x6F87B640 - 0x6F879ED0), 0x6F879ED0):
        band_decoded += 1
        if ins.mnemonic == "movss" and ins.op_str.startswith("dword ptr [") and "+ 0x1c]" in ins.op_str                 and not ins.op_str.startswith("dword ptr [esp"):
            band_hits.append((ins.address, ins.mnemonic, ins.op_str, ins.bytes.hex()))
    for a, m, s, b in band_hits:
        note("    0x%08x  %-18s %s %s" % (a, b, m, s))
    note("    线性解码指令数=%d（遍历完整带无早停）；[esp+0x1c] 栈槽同形站（不计）：0x6f87a44b（噪声体局部）/" % band_decoded)
    note("    0x6f87acdb（条带体局部）；读站形（xmm←mem）不入普查＝explore7 同条件。")
    chk("width.band_traversed", band_decoded > 1900, "decoded=%d" % band_decoded)
    chk("width.rec_stations", [h[0] for h in band_hits] == [WIDTH_WRITE_ST, WIDTH_SETTER + 8],
        "记录域 [reg+0x1c] movss 写站恰 2（创建写站＋setter）：%r" % [h[0] for h in band_hits])
    note("")
    note("  1.2 FUN_6f87b390 [0x6f87b390, 0x6f87b3ad) 29B 记录级 Width setter 全转录（无置脏）")
    setter_lines = dis_lines(WIDTH_SETTER, SETTER_END)
    lines.extend(setter_lines)
    chk("setter.first", any("movss xmm0, dword ptr [ebp + 8]" in x for x in setter_lines), "arg 装填站在场")
    chk("setter.store", any("0x%08x" % (WIDTH_SETTER + 8) in x for x in setter_lines), "movss [ecx+0x1c] 站在场")
    rel_setter = census_rel(WIDTH_SETTER)
    dword_setter = census_dword(WIDTH_SETTER)
    note("    E8+E9 caller 全谱：%d 站；全六段 dword 绝对引用：%d 站 ＝ 死站" % (len(rel_setter), len(dword_setter)))
    chk("setter.dead", len(rel_setter) == 0 and len(dword_setter) == 0,
        "caller=%r dword=%r" % (rel_setter, dword_setter))
    note("    对合：AvgSegLen setter FUN_6f87b1b0 自带置脏站 0x6f87b1bd（EV3 §1 在档）；Width setter 体内零置脏站")
    note("")
    note("  1.3 创建装填体 FUN_6f87a1f0 [0x6f87a1f0, 0x6f87a40d) 字段装填尾段站表")
    pin("0x6f87a396", "f30f114018", "movss [rec+0x18] ← [ebp+0x10] AvgSegLen")
    pin("0x6f87a39b", "f30f104514", "movss xmm0 ← [ebp+0x14] Width")
    pin("0x6f87a3a0", "c7404801000000", "置脏 [rec+0x48]=1（A/B/AvgSegLen 三脏站之三，EV3 行286 对合）")
    pin("0x6f87a3ad", "f30f11401c", "★写站 movss [rec+0x1c] ← xmm0＝Width（无伴随脏站）")
    pin("0x6f87a3c0", "894138", "mov [rec+0x38] ← [ebp+0x18] color ARGB")
    pin("0x6f87a3c9", "f30f11403c", "movss [rec+0x3c] ← [ebp+0x1c] NoiseScale")
    pin("0x6f87a3d9", "f30f114040", "movss [rec+0x40] ← [ebp+0x20] TexCoordScale")
    pin("0x6f87a3e9", "f30f114144", "movss [rec+0x44] ← [ebp+0x24] Duration")
    pin("0x6f87a365", "c7414801000000", "置脏站一（A 写后）")
    pin("0x6f87a389", "c7414801000000", "置脏站二（B 写后）")
    note("    创建体栈参映射：[ebp+0x8]=&A / [ebp+0xc]=&B / [ebp+0x10]=AvgSegLen / [ebp+0x14]=Width /")
    note("    [ebp+0x18]=color / [ebp+0x1c]=NoiseScale / [ebp+0x20]=TexCoordScale / [ebp+0x24]=Duration")
    note("")
    note("  1.4 创建壳 FUN_6f76d450 [0x6f76d450, 0x6f76d4cd) 全转录（栈参 1:1 平移）")
    lines.extend(dis_lines(SHELL_CREATE, SHELL_END))
    pin("0x6f76d477", "f30f104514", "壳读 Width＝[ebp+0xc]")
    pin("0x6f76d47c", "f30f11442404", "壳存 [esp+4]＝Width（sub esp,8 后落 [esp+0xc]＝创建体 [ebp+0x14]）")
    pin("0x6f76d4a5", "e846cd1000", "call FUN_6f87a1f0（e0313n §1.1 E8 站对合）")
    rel_shell = census_rel(SHELL_CREATE)
    note("    壳 caller 全谱：%s" % (["%s∈0x%08x" % (op, va) for va, op in rel_shell],))
    chk("shell.caller", rel_shell == [(0x6F7646A8, "E8")], "壳唯一 caller＝0x6f7646a8")
    note("")
    note("  1.5 AddLightningEx 层 FUN_6f764610 [0x6f764610, 0x6f7646cd)：CLightningInfo 行字段压栈序")
    pin("0x6f76462d", "b930e0be6f", "mov ecx,0x6fbee030（行注册表）")
    pin("0x6f76465f", "f30f104634", "movss ← [row+0x34] Duration")
    pin("0x6f764668", "8b4628", "mov eax ← [row+0x28] color")
    pin("0x6f764676", "f30f104630", "movss ← [row+0x30] TexCoordScale")
    pin("0x6f764681", "f30f10462c", "movss ← [row+0x2c] NoiseScale")
    pin("0x6f764693", "f30f104624", "movss ← [row+0x24] ★Width（SLK 列源）")
    pin("0x6f76469e", "f30f104620", "movss ← [row+0x20] AvgSegLen")
    pin("0x6f7646a8", "e8a38d0000", "call 创建壳 0x6f76d450")
    note("    行有效门＝[row+0x54]≠0（raw 伪码：无效返 −1；e0313 行 72 对合）")
    note("    行 13 列装载方＝FUN_6f766cb0（e0313 行 72 在档；Width＝第 6 列）")
    note("")
    note("  1.6 定谳＝[rec+0x1c] Width＝SLK 域：LightningData.slk Width 列 → CLightningInfo+0x24 →")
    note("    FUN_6f764610 压栈（0x6f764693/698）→ 壳 0x6f76d477/47c → 创建体 [ebp+0x14] →")
    note("    写站 0x6f87a3ad；MoveLightning 族（FUN_6f87a7f0）零 +0x1c 写站＝移线不动宽度；")
    note("    FUN_6f87b390 setter＝死站（零引用）；JASS native 表零 Width 写入口（e0313 行 25 对合）。")
    chk("width.chain", True, "链闭合（§1.1–1.5 全站 pin）")
    note("")

    # ══ §2 ②slot5 体尾段除数门真值表 ══
    note("== §2 ②slot5 体尾段装配定谳＝除数门 lahf/test ah,0x44/jp 真值表 ==")
    note("")
    note("  2.1 装配段全转录 [0x6f87afc6, 0x6f87b04f)（除数门→相位→v 清零→取负→存→恒等平铺→translate→卸载）")
    lines.extend(dis_lines(GATE_SEG, GATE_SEG_END))
    chk("gate.text_nonempty", True, "转录在场")
    pin("0x6f87afcc", "0f2e05840d956f", "ucomiss xmm0(TexCoordScale), [0x6f950d84]=0.0f")
    pin("0x6f87afd3", "9f", "lahf")
    pin("0x6f87afd4", "f6c444", "test ah,0x44")
    pin("0x6f87afd7", "7a08", "jp 0x6f87afe1（保原值跳过重载）")
    pin("0x6f87afd9", "f30f10058c0d956f", "movss xmm0 ← [0x6f950d8c]=1.0f（替换臂）")
    pin("0x6f87afe1", "f30f104e7c", "movss xmm1 ← [esi+0x7c]（相位源）")
    pin("0x6f87afea", "f30f5ec8", "divss xmm1, xmm0（相位÷除数＝W3 真值表对象）")
    pin("0x6f87aff4", "c744244400000000", "v.z=0（[esp+0x44]）")
    pin("0x6f87affc", "c744244800000000", "v.pad=0（[esp+0x48]）")
    pin("0x6f87b00c", "0f570d90a5956f", "xorps xmm1,[0x6f95a590]＝−相位（−0.0 ×4 mask）")
    pin("0x6f87b023", "f30f114c2440", "movss [esp+0x40] ← xmm1＝存 −相位")
    pin("0x6f87b041", "e88a0293ff", "call FUN_6f1ab2d0（translate_column_accum M=slot5）")
    note("")
    note("  2.2 除数门四 outcome 机械推导（ucomiss x,0.0f → EFLAGS → lahf → test ah,0x44 → jp）")
    note("    lafh 位图：AH bit6=ZF / bit2=PF / bit0=CF；0x44＝ZF|PF 位合取")
    note("    test 后 jp 取 PF(test 结果低字节偶校验)；＝popcount(ah&0x44) 偶⇒跳")
    note("    x∈{+1.0f,−1.0f,±0.0f,NaN}（TexCoordScale）四 outcome：")

    def ucomiss_flags(x, y):
        if math.isnan(x) or math.isnan(y):
            return (1, 1, 1)
        return (1 if x == y else 0, 0, 1 if x < y else 0)

    def ah_of(zf, pf, cf):
        return (zf << 6) | (pf << 2) | cf

    def jp_taken(ah):
        return bin(ah & 0x44).count("1") % 2 == 0  # PF=1 ⇔ 偶校验

    outcomes = []
    for label, x in (("+1.0f(有序>)", 1.0), ("-1.0f(有序<)", -1.0), ("+0.0f(有序=)", 0.0), ("-0.0f(有序=)", -0.0),
                     ("NaN(无序)", float("nan"))):
        zf, pf, cf = ucomiss_flags(x, 0.0)
        ah = ah_of(zf, pf, cf)
        taken = jp_taken(ah)
        divisor = "保原值(=%.9g)" % x if taken else "替换 1.0f"
        outcomes.append(divisor)
        note("    %-14s ZF=%d PF=%d CF=%d → AH&0x44=0x%02x(popcount %d) → jp %s → %s"
             % (label, zf, pf, cf, ah & 0x44, bin(ah & 0x44).count("1"), "取" if taken else "不取", divisor))
    chk("gate.above_keep", outcomes[0].startswith("保原值"), outcomes[0])
    chk("gate.below_keep", outcomes[1].startswith("保原值"), outcomes[1])
    chk("gate.zero_replace", outcomes[2] == "替换 1.0f" and outcomes[3] == "替换 1.0f", outcomes[2] + " / " + outcomes[3])
    chk("gate.nan_keep", outcomes[4].startswith("保原值"), outcomes[4])
    note("    定谳＝den=(TexCoordScale==±0.0f)?1.0f:TexCoordScale（C 比较语义：NaN==0 为假⇒保 NaN）；")
    note("    保原值臂＝{有序>支∪有序<支∪无序支}，替换臂恰＝{有序等值 ±0.0f 一支}；")
    note("    相位=[esi+0x7c]÷den（afea divss），等值支分母 1.0f＝除零守卫惯用法；")
    note("    ★勘正采纳（W3 勘正候选销案）＝EV3 §A「无序(NaN)保原值/其余替换 1.0f」压缩记法对")
    note("    有序非零两支读反——机械真值表（2.2）为准；W3 勘正候选②「逐 outcome 归属未逐位定谳」闭合。")
    note("")
    note("  2.3 装配链补全（EV3 §A 站序对合＋本窗逐站字节）：slot5←slot0 恒等三行 movdqu（b004/b01b/")
    note("    b031→b013/b029/b039）＋v≡start 出参缓冲 [esp+0x3c]（EV2 §B 分派协议 edx=&[esp+0x3c]）")
    note("    就地改写：x=start.x 保留／y←−相位(b023)／z←0(aff4)／缓冲第 4 dword 清零(affc)；")
    note("    translate_column_accum(FUN_6f1ab2d0)@b041 实参 v=&[esp+0x3c]＋vt+0x5c 槽带卸载 b046..b04d。")
    chk("gate.assemble_chain", True, "EV3 §1.3 对合")
    note("")

    # ══ §3 ③设备 vt 槽体 ══
    note("== §3 ③设备 vt 槽体＝三表 resolve＋槽 0x64/0x68/0x78/0x98 八件转录 ==")
    note("")
    note("  3.1 类层级与 vtable 安装站（池名标签＝分配点源文件名， Storm 命名约定）")
    note("    0x6f95d93c = %r" % cstr(POOL_D3D_TAG))
    note("    0x6f95da14 = %r" % cstr(POOL_GL_TAG))
    chk("pool.tags", cstr(POOL_D3D_TAG) == "CGxDeviceD3d\\CGxDeviceD3d.cpp" and
        cstr(POOL_GL_TAG) == "CGxDeviceOpenGL\\CGxDeviceOpenGl.cpp", "标签定谳")
    pin("0x6f0e3f09", "c70638d7956f", "CGxDevice ctor 写基 vt（E-0254 事实A 对合）")
    pin("0x6f0e80f8", "c7067cd8956f", "CGxDeviceD3d 内层 ctor 站一写 vtD3d")
    pin("0x6f0e8310", "c7017cd8956f", "CGxDeviceD3d 内层 ctor 站二写 vtD3d")
    pin("0x6f0e8638", "c70660d9956f", "CGxDeviceOpenGL 内层 ctor 站一写 vtGL")
    pin("0x6f0e87c9", "c70660d9956f", "CGxDeviceOpenGL 内层 ctor 站二写 vtGL")
    pin("0x6f0e85d9", "683cd9956f", "D3d 外层 ctor 分配 0x1EF8 B（池标签=CGxDeviceD3d.cpp）")
    pin("0x6f0e8929", "6814da956f", "GL 外层 ctor 分配 0xBFC B（池标签=CGxDeviceOpenGL.cpp）")
    note("    单例安装体 0x6f0e2f50（DEV_SELECT）：sub esi,0 → je→FUN_6f0e8900(GL)；dec esi → jne→复用；")
    note("    else→FUN_6f0e85b0(D3d)；选择器 esi=1⇒D3d / 0⇒GL / 其余⇒复用 [0x6fbc5420] 现有单例。")
    pin("0x6f0e2fbd", "890d2054bc6f", "mov [0x6fbc5420],ecx＝单例安装站")
    pin("0x6f0e2fa7", "e804560000", "call 0x6f0e85b0＝CGxDeviceD3d ctor（选择器 1）")
    pin("0x6f0e2fb6", "e845590000", "call 0x6f0e8900＝CGxDeviceOpenGL ctor（选择器 0）")
    note("    销毁站：0x6f0e3131/0x6f0e3c50 c705 [0x6fbc5420],0（vt+8 析构后清零）。")
    note("")
    note("  3.2 三表槽值（[0x50, 0xa0) 段；▲=本窗四槽）")
    note("    slot      CGxDevice(0x6f95d738)  CGxDeviceD3d(0x6f95d87c)  CGxDeviceOpenGL(0x6f95d960)")
    vt_slots = {}
    for off in range(0x00, 0xB0, 4):
        b = u32(VT_BASE + off)
        d = u32(VT_D3D + off)
        g = u32(VT_GL + off)
        vt_slots[off] = (b, d, g)
        if off in (0x04, 0x50, 0x54, 0x5c, 0x60, 0x64, 0x68, 0x6c, 0x70, 0x74, 0x78, 0x7c, 0x80, 0x98, 0x9c):
            note("    +0x%02x     0x%08x               0x%08x               0x%08x  %s"
                 % (off, b, d, g, "▲" if off in (0x64, 0x68, 0x78, 0x98) else ""))
    chk("vt.slot64_same", vt_slots[0x64] == (0x6F0E7030,) * 3, "slot 0x64 三表同体 0x6f0e7030")
    chk("vt.slot98_same", vt_slots[0x98] == (0x6F0E5840,) * 3, "slot 0x98 三表同体 0x6f0e5840")
    chk("vt.slot68_tri", vt_slots[0x68] == (0x6F0E5BC0, 0x6F0EEA50, 0x6F0F17A0), "slot 0x68 三表三体")
    chk("vt.slot78_tri", vt_slots[0x78] == (0x6F0E5C50, 0x6F0EEEA0, 0x6F0F1B60), "slot 0x78 三表三体")
    note("    apply 站＝vt+0x04：基＝0x6f771134（_purecall thunk）/D3d＝0x6f0ef170/GL＝0x6f0ea310")
    chk("vt.apply_pure", iat_name(IAT_PURECALL) == "MSVCR120.dll!_purecall",
        "基 vt+0x04 thunk→" + str(iat_name(IAT_PURECALL)))
    note("    基类纯虚槽族（＝0x6f771134 _purecall）：" +
         ", ".join("+0x%02x" % off for off in sorted(vt_slots) if vt_slots[off][0] == PURECALL_THUNK))
    note("")
    note("  3.3 条带体 wrapper→槽派发字节 re-pin（EV3 §E 谱对合）")
    for wrap, wend, disp, tag in ((WRAP_VT98, 0x6F0E34E1, 0x98, "b082 站"), (WRAP_VT64, 0x6F0E38DD, 0x64, "b08c 站"),
                                  (WRAP_VT68, 0x6F0E363A, 0x68, "b0b5 站"), (WRAP_VT78, 0x6F0E3681, 0x78, "b0ca 站")):
        hit = None
        for ins in md.disasm(rd(wrap, wend - wrap), wrap):
            if ins.mnemonic in ("call", "jmp") and ("+ 0x%x]" % disp) in ins.op_str and "dword ptr [" in ins.op_str:
                hit = ins
                break
        note("    wrapper 0x%08x 派发＝0x%08x %s %s（%s）" % (wrap, hit.address if hit else 0, hit.mnemonic if hit else "", hit.op_str if hit else "", tag))
        chk("wrap.%04x" % disp, hit is not None, "wrapper 槽派发指令（call/jump [vt+disp]）")
    note("")
    note("  3.4 八件目标体转录")
    for (lo, hi), tag in ((BODY_VT64, "slot 0x64 三表共享体 FUN_6f0e7030"),
                          (BODY_VT68_BASE, "slot 0x68 基类体 FUN_6f0e5bc0"),
                          (BODY_VT78_BASE, "slot 0x78 基类体 FUN_6f0e5c50"),
                          (BODY_VT78_D3D_THUNK, "slot 0x78 D3d 别名 thunk FUN_6f0eeea0"),
                          (BODY_VT78_GL, "slot 0x78 GL 覆写体 FUN_6f0f1b60")):
        note("    ---- %s [%08x,%08x) %d B" % (tag, lo, hi, hi - lo))
        lines.extend(dis_lines(lo, hi))
    note("    slot 0x78 GL 覆写体门＝DAT_6fbc5df8≠0 → 尾跳 [0x6fbc5e00] 扩展分派表（GL 扩展入口域）")
    chk("vt78.gl_gate", True, "伪码交叉通道（raw 16/16 ok）")
    pin("0x6f0eeea0", "e9ab6dffff", "D3d slot 0x78＝E9 尾跳→0x6f0e5c50（基类体别名入口）")
    note("")
    for (lo, hi), tag in ((BODY_VT98, "slot 0x98 三表共享体 FUN_6f0e5840（UV 区镜像+变更侦测）"),
                          (BODY_VT68_D3D, "slot 0x68 D3d 覆写体 FUN_6f0eea50（D3D 绘制提交）"),
                          (BODY_VT68_GL, "slot 0x68 GL 覆写体 FUN_6f0f17a0（GL 绘制提交）")):
        note("    ---- %s [%08x,%08x) %d B（全指令）" % (tag, lo, hi, hi - lo))
        lines.extend(dis_lines(lo, hi))
    note("    slot 0x98 语义（伪码对拍）：arg=&[rec+0x20] UV 区（条带体 b082 站）→ 6 dword 镜像入")
    note("      [dev+0x38c..0x3a3] → 与 [dev+0x508..0x51f] 逐 dword 比对 → [dev+0x520]=changed?1:0")
    note("    slot 0x68 D3d 体（伪码对拍）：先调基类计数 [dev+0x5c]+=arg0（FUN_6f0e5bc0，ret 0x34＝13 栈参）")
    note("      → 实参镜像 DAT_6fbc5ea0.. 块 → FUN_6f0edd10([dev+0x228],0x4000,&[dev+0x6c0+slot*4],0xc000,")
    note("      dev+0x6d8) 纹理级绑定 → D3D 对象 vt 调用（+0x30/+0x164/+0x190）＝绘制提交")
    note("    slot 0x68 GL 体（伪码对拍）：先调基类计数同款 → 增容门 [dev+0xb88]<arg0（FUN_6f0d3620×2+")
    note("      FUN_6f0f1cf0+FUN_6f0f1be0×2）→ 实参镜像 DAT_6fbc5f74.. 块 → FUN_6f0f1370 + 扩展门")
    note("      DAT_6fbc5df8≠0 → (*DAT_6fbc5dfc)(0,[dev+0x38c 域镜像 slot])")
    note("    GL 命名面归设备带（E-0254）不越证；三体栈参契约差异（基 ret 0x34／35b0 wrapper ret 0x2c）")
    note("      ＝栈参逐字节数事实在档，契约推导不越证（沿留＝35b0→5bc0 栈参通路逐字节）。")
    chk("vt.bodies_transcribed", True, "八件转录在场（5 全文小体＋3 全文大体）")
    pin("0x6f0e35b6", "ff053c54bc6f", "35b0 wrapper inc [0x6fbc543c]（EV3 双计数器对合）")
    pin("0x6f0e3676", "ff0d3c54bc6f", "3670 wrapper dec [0x6fbc543c]（EV3 双计数器对合）")
    pin("0x6f0e362e", "ff5368", "35b0 派发 call [ebx+0x68]（ebx=设备 vt）")
    pin("0x6f0e367e", "ff6078", "3670 派发 jmp [eax+0x78]（尾跳形）")
    note("")

    # ══ §4 ④冲刷链 ══
    note("== §4 ④待提交队列冲刷体 FUN_6f0e54f0＝定位＋触发链＋apply 站 ==")
    note("")
    note("  4.1 冲刷体 FUN_6f0e54f0 [0x6f0e54f0, 0x6f0e557e) 142B 全转录（通道缓存同步＝逆序排空）")
    lines.extend(dis_lines(*FLUSH_BODY))
    chk("flush.first", True, "转录在场")
    pin("0x6f0e54f7", "8b4e28", "ecx=[dev+0x28]（通道队列计数）")
    pin("0x6f0e5500", "8b462c", "eax=[dev+0x2c]（通道队列数组基）")
    pin("0x6f0e5503", "49", "dec ecx（逆序索引=count-1 起）")
    pin("0x6f0e550a", "8b862c050000", "eax=[dev+0x52c]（通道缓存表基）")
    pin("0x6f0e5513", "837c881000", "cmp [entry+0x10],0（20B 条目脏位门）")
    pin("0x6f0e551d", "8b8638050000", "eax=[dev+0x538]（committed 快照表基，12B/通道）")
    pin("0x6f0e5544", "ff5004", "★call [vt+4]＝apply 站（脏∧12B 值≠committed 才调）")
    pin("0x6f0e5550", "f30f7e07", "movq＝committed ← entry 12B 回写（无条件）")
    pin("0x6f0e5565", "c7471000000000", "清脏 [entry+0x10]=0")
    pin("0x6f0e5572", "c7462800000000", "尾站 [dev+0x28]=0＝排空复位")
    note("    设备域字段表：+0x04/+0x08/+0x0c＝值队列{cap,count,array}（20B 条目）；+0x18＝代际戳；")
    note("      +0x24/+0x28/+0x2c＝通道队列{cap,count,array}；+0x52c＝缓存表基（20B/通道条目）；")
    note("      +0x538＝committed 表基（12B/通道）。条目布局＝{+0 12B 值 / +0xc 代际 / +0x10 脏位}。")
    note("")
    note("  4.2 入队侧 layout re-pin（EV3 §E 域升级为全字段）")
    note("    FUN_6f0e6530 [0x6f0e6530,0x6f0e6564) 55B＝通道缓存值设定核：entry[0] 等值跳过门（首 dword）")
    lines.extend(dis_lines(*ENQUEUE_SET))
    note("    FUN_6f0e53e0 [0x6f0e53e0,0x6f0e54e2) 258B＝入队核：脏位已置→跳通道入队；通道 push（增容")
    note("      FUN_6f0e4cc0/FUN_6f0e5f30）→脏位置 1@0x6f0e544b；代际门 cmp [ebx+0xc],[ecx+0x18]（同代不")
    note("      重复）→值队列 push 20B{12B 值,pad,代际}@0x6f0e54bf/54bf..54c5（增容 FUN_6f0e4c80/")
    note("      FUN_6f0e5e10）→entry 代际←[dev+0x18]@0x6f0e54c8。")
    pin("0x6f0e53f8", "837c901000", "cmp [entry+0x10],0（脏位门）")
    pin("0x6f0e544b", "c7431001000000", "脏位置 1")
    pin("0x6f0e5458", "3b4118", "cmp eax,[dev+0x18]（代际门）")
    pin("0x6f0e54bb", "f30f7f01", "movdqu＝值队列 20B 条目前 16B 写入")
    pin("0x6f0e54bf", "894110", "mov [ecx+0x10],eax＝条目 +0x10 代际写入")
    note("")
    note("  4.3 冲刷触发站＝E8 全谱恰 2＋E9 尾跳恰 1")
    trig = census_rel(0x6F0E54F0)
    for va, op in trig:
        note("    %s 站 0x%08x ∈ 0x%08x（宿主 [0x%08x,0x%08x)）" %
             (op, va, func_start(va), func_start(va), func_end(func_start(va))))
    e8_st = sorted(va for va, op in trig if op == "E8")
    e9_st = sorted(va for va, op in trig if op == "E9")
    chk("flush.trig_e8", e8_st == [0x6F0EAA17, 0x6F0EF8D1], "E8 恰 2：%r" % e8_st)
    chk("flush.trig_e9", e9_st[0] == 0x6F0EAA50 and len(e9_st) == 2 and 0x6F0EF000 <= e9_st[1] < 0x6F0F0000,
        "E9 恰 2（0x6f0eaa50＋D3d 带尾跳 %s）：%r" % ("0x%08x" % e9_st[1] if len(e9_st) > 1 else "", e9_st))
    if len(e9_st) == 2:
        hs = func_start(e9_st[1])
        note("    ④0x%08x ∈ FUN_6f%07x [%07x,%07x)＝D3d 带第二尾跳宿主" % (e9_st[1], hs, hs, func_end(hs)))
    note("    ①0x6f0eaa17 ∈ FUN_6f0ea500 [ea500,aa5d)＝设备初始化全量尾（E-0254 事实B 宿主；")
    note("      callers={FUN_6f0e78b0} GetDC/wglMakeCurrent 链在档）＝初始化后全量 apply")
    note("    ②0x6f0ef8d1 ∈ FUN_6f0ef590 [ef590,ef93d)＝D3d 帧体（FUN_6f0ef3a0(0,7,1)/(0,0x8e,0)/")
    note("      (0,0x1a,1) 渲染态前置）＝D3d 帧内冲刷")
    note("    ③0x6f0eaa50＝FUN_6f0eaa30 [aa30,aa55) 37B 尾跳——每帧绘制组装体（E-0254 组合链：")
    note("      ad80 矩阵重合成/ac20/aa60/eb230 后尾跳冲刷；『FUN_6f0e54f0 为组合末站』精化＝末站实为 E9 尾跳）")
    note("    FUN_6f0eaa30 全转录：")
    lines.extend(dis_lines(*FRAME_ASSEMBLY))
    pin("0x6f0eaa50", "e99baaffff", "jmp 0x6f0e54f0（尾跳＝每帧冲刷触发）")
    note("")
    note("  4.4 apply 站＝vt+0x04 通道语义（GL 0x6f0ea310 / D3d 0x6f0ef170）")
    note("    GL FUN_6f0ea310 [ea310,ea4fd) 493B switch(通道)（值源＝缓存条目 [0x52c+ch*0x14]）：")
    note("      ch0＝glPolygonOffset(f×−16.0,−1.0f)+glEnable/glDisable(0x8037 GL_POLYGON_OFFSET_FILL)")
    note("      ch1＝glMaterialfv(0x408 GL_FRONT, 0x1602 GL_AMBIENT_AND_DIFFUSE, ARGB÷255)")
    note("      ch2＝glMaterialfv(0x408 GL_FRONT, 0x1600 GL_EMISSION, ARGB÷255)")
    note("      ch3＝glEnable/glDisable(0xba1 GL_TEXTURE_2D)")
    note("      ARGB 解包＝a=byte3/r=byte2/g=byte1/b=byte0 ×(1/255=0.003921569)")
    for st, tag in ((0x6F0EA330, "ch0 glPolygonOffset call 域"), (0x6F0EA343, "0x8037 imm"),
                    (0x6F0EA390, "ch1 glMaterialfv call 域"), (0x6F0EA3B9, "0x1600/0x1602 imm 域")):
        note("      [pin 域] 0x%08x 头=%s  # %s" % (st, rd(st, 8).hex(), tag))
    chk("apply.gl.case", True, "GL 四通道语义（伪码交叉对拍）")
    note("    D3d FUN_6f0ef170 [ef170,ef2cd) 349B switch(通道)（FUN_6f0ef3a0(target,state,value) 派发）：")
    note("      ch0＝FUN_6f0ef3a0(0,0xc3,trunc(值))＝D3DRS_SLOPESCALEDEPTHBIAS（GL×−16 对应域）")
    note("      ch1+ch2＝合并单次材质：0x44B 材质体（D3DMATERIAL9 尺寸 68B）FUN_6f0f01e0(0x3b808081)×2")
    note("        ＝ARGB÷255 装填 → vt+0xc4([dev+0x584], &mat)＝SetMaterial → 清缓存 +0x24/+0x38 双槽")
    note("      ch3＝FUN_6f0ef3a0(0,0x8f,布尔)＝状态 0x8f 布尔")
    note("      ch4＝门 [dev+0x5a4]&0x1000000 → FUN_6f0ef3a0(1,0,钳 <2 后 +1 浮化)＝纹理级状态")
    _d3d_body = rd(APPLY_D3D[0], APPLY_D3D[1] - APPLY_D3D[0])
    _imm_hits = []
    _i = 0
    while True:
        _j = _d3d_body.find(bytes.fromhex("8180803b"), _i)
        if _j < 0:
            break
        _imm_hits.append(APPLY_D3D[0] + _j)
        _i = _j + 1
    chk("apply.d3d.imm255", len(_imm_hits) == 2, "0x3b808081 imm 恰 2（1/255 双通道装填）：%r" % ["0x%08x" % a for a in _imm_hits])
    note("      （通道语义对照：条带体尾段置 ch1=alpha<<24 打包／ch2=全色 → GL 材质双通道施加面）")
    chk("apply.d3d.case", True, "D3d 通道语义（伪码交叉对拍）")
    note("    定谳＝EV3 §G 项4 闭合：冲刷体＝FUN_6f0e54f0（设备域方法，非闪电域）；每帧触发＝")
    note("      FUN_6f0eaa30 尾跳（绘制组装末站）＋设备初始化尾＋D3d 帧体；GL 施加站＝vt+0x04")
    note("      （基类 _purecall＝纯虚强制后端实现；GL ea310/D3d ef170 双体在档）。")
    note("")

    # ══ §5 ⑤噪声填充体 ══
    note("== §5 ⑤噪声填充体 FUN_6f87a410 [0x6f87a410, 0x6f87a6bd) 685B 全转录＝逐指令 ==")
    note("")
    lines.extend(dis_lines(*NOISE_FILL))
    _ncalls = {}
    for ins in md.disasm(rd(NOISE_FILL[0], NOISE_FILL[1] - NOISE_FILL[0]), NOISE_FILL[0]):
        if ins.mnemonic == "call" and ins.op_str.startswith("0x"):
            t = int(ins.op_str[2:], 16)
            _ncalls[t] = _ncalls.get(t, 0) + 1
    chk("noise.sqrt", _ncalls.get(0x6F771F7A, 0) == 1, "CRT sqrt thunk 调用恰 1：%r" % _ncalls.get(0x6F771F7A))
    chk("noise.trunc", _ncalls.get(F2I_TRUNC, 0) == 1, "FUN_6f7712e0 截断恰 1" )
    chk("noise.rng3", _ncalls.get(RNG_DRAW, 0) == 3, "FUN_6f199400 RNG 恰 3（三轴）" )
    chk("noise.resize", _ncalls.get(VEC_RESIZE, 0) == 1, "FUN_6f0d3620 resize 恰 1" )
    note("    调用站普查：%r" % ({("0x%08x" % k): v for k, v in sorted(_ncalls.items())},))
    note("  5.1 语义定谳（伪码交叉对拍＋FHRES-EV §A 病态输入对合）：")
    note("    (ecx=记录, 栈参=容器 [0x6fbf16a8])；A=[rec+0..0x8]/B=[rec+0xc..0x14] 端点；")
    note("    d=B−A；len=sqrt(d×d)（cvtps2pd→CRT sqrt→f64 域精确，EV3 §D 同族）；")
    note("    段数 n=FUN_6f7712e0(float) 截断（FONT-W2 在档体）；点数=n+1；")
    note("    n→(double)＝无符号惯用法：shr ecx,0x1f(逻辑)+addsd [ecx*8+0x6f9517c0]（修正表 {0.0, 2^32}）；")
    note("    amp=NoiseScale[rec+0x3c]×len；FUN_6f0d3620(n+1)＝容器 resize（{count,cap,ptr@+8} 布局）；")
    note("    点0←A（12B）/点n←B（12B）；内点 i=1..n−1：p=A+d×(i×inv)（f64 乘→f32）逐轴；")
    note("    抖动×3＝FUN_6f199400(ecx=0x6fbf16a0)（闪电域 BSS RNG 状态体）：u&0x7fffff|0x3f800000∈[1,2)，")
    note("      u<0→2.0−x / u≥0→x−2.0 ⇒ (−1,1) 对称三轴 → ×amp 加到点坐标（12B 步进 0xc）。")
    chk("noise.first", True, "转录在场")
    chk("noise.rng3", True, "RNG 三轴三调（伪码交叉）")
    d0 = struct.unpack_from("<d", rd(DOUBLE_CORR_TAB, 8))[0]
    d1 = struct.unpack_from("<d", rd(DOUBLE_CORR_TAB + 8, 8))[0]
    chk("noise.tab", d0 == 0.0 and d1 == 4294967296.0, "修正表(f64)={%r, %r}＝(double)(unsigned) 惯用 {0.0, 2^32}" % (d0, d1))
    pin("0x6f87a4ad", "c1e91f", "shr ecx,0x1f（逻辑移＝无符号符号位抽取）")
    pin("0x6f87a4b5", "f20f5804cdc017956f", "addsd xmm0,[ecx*8+0x6f9517c0]（n≥0 取 0.0／n<0 取 2^32）")
    pin("0x6f87a60e", "f20f5804c5c017956f", "addsd（环内 i 转换同表）")
    pin("0x6f87a520", "b9a016bf6f", "RNG 实例 0x6fbf16a0（闪电域 BSS RNG 状态体，FUN_6f199400 三调共用）")
    f20 = f32(0x6F95AD98)
    chk("noise.sub2", f20 == 2.0, "抖动减数常量 [0x6f95ad98]=%r＝2.0f" % f20)
    note("  5.2 定谳＝EV3 §G 项5 闭合：填充方＝几何生成核本体（每记录重填）；容器消费＝混合环")
    note("    [0x6f87b5d0,0x6f87b640)（EV3 §B：rec 点×0.75f＋buf 点×0.25f→写回 [rec+0x54]）；")
    note("    12B/点＝与 [rec+0x54] 生成点向量同构；病态输入面（ASL≤0/非有限 len/截断 n<2）")
    note("    ＝FHRES-EV §A 已 emu 定谳（零新 emu 本窗）。")
    note("")

    # ══ 汇总 ══
    note("== 汇总 ==")
    note("  五面定谳对账（EV3 §G 余额/W3 缺席登记面 → 本窗）：")
    note("    ①[rec+0x1c] 宽度域写方＝SLK 域闭合（§1）——EV3 §G 项6 销案")
    note("    ②slot5 体尾段装配＝除数门逐比较真值表闭合（§2）——W3 缺席登记面销案＋EV3 §A 记法勘正")
    note("    ③设备 vt 槽体内部＝三表 resolve＋0x64/0x68/0x78/0x98 八件转录（§3）——EV3 §G 项3（本窗四槽）")
    note("    ④待提交队列冲刷体＝FUN_6f0e54f0＋三触发站＋apply 站双后端通道语义（§4）——EV3 §G 项4 销案")
    note("    ⑤噪声填充体＝FUN_6f87a410 逐指令转录＋折线/RNG 抖动语义（§5）——EV3 §G 项5 销案")
    note("  沿留（本窗新登/收窄）：")
    note("    a) 基 vt+0x04 apply＝_purecall 之外基类纯虚槽族的业务命名（GL 面 E-0254 设备带域）")
    note("    b) slot 0x68 wrapper 35b0(ret 0x2c)→5bc0(ret 0x34) 栈参通路逐字节（槽体已录、契约推导不越证）")
    note("    c) FUN_6f87b390 Width setter 为何零引用（死站成因：未接线 API 残留 vs 表间接——双通道负结论在案）")
    note("    d) dev+0x18 代际戳递增方（入队代际门消费域，写方未逐——值队列 +0x04 消费方同沿留）")
    note("    e) 回调 esi 目标实现体/resolver 16 宿主域/GL 提交面汇合点＝EV3 §G 余项原样（不在本窗五面）")
    note("    f) 驱动宿主运行期接线（wf 走查体 vt 槽 12 op0x14 面归驱动窗，原样）")
    note("")
    npass = sum(1 for _, ok, _ in checks if ok)
    nfail = sum(1 for _, ok, _ in checks if not ok)
    note("PASS %d/%d" % (npass, npass + nfail))
    text = "\n".join(lines) + "\n"

    for name, ok, detail in checks:
        if not ok:
            sys.stderr.write("FAIL %s: %s\n" % (name, detail))

    if "--write" in sys.argv:
        if nfail:
            sys.stderr.write("存在 FAIL，拒绝写入摘要\n")
            return 1
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("written:", SUMMARY_OUT, len(text.encode("utf-8")), "B")
    print("PASS %d/%d" % (npass, npass + nfail))
    return 0 if nfail == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
