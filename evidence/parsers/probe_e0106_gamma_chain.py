#!/usr/bin/env python3
"""E-0106 gamma 换算链本地字节定案（零桥，全部由 Game.dll 文件字节复推）。

链路（每跳字节断言）：
  FUN_6f023310(状态,arg2) 状态机分派器（cmp 0x4f / +(-5) / cmp 0x3a / 跳表）
    └─ 状态 5 case@0x6f0234af：gamma_f = (float)(double)(100 - arg2) / 100.0f + 0.0f
         常量：divisor[0x6f9517b8]=100.0f、addend[0x6f9517bc]=0.0f、
               int→double 修正表[0x6f9517c0]={0.0, 2^32}（E-0018 已档同区）
       → call 0x6f0e3310（唯一 E8 调用点 0x6f0234e5）
    └─ FUN_6f0e3310 = 公开 thunk：call [单例 DAT_6fbc5420 的 vtable + 0x1c](arg,0)
       → 派生表 CGxDeviceOpenGl@0x6f95d960 槽7 = FUN_6f0e7750 gamma 应用（E-0022/E-0056）
附带定案：
  - DAT_6fbc5420 单例 thunk 带 .text 全量数据引用点数与逐点形态分类；
  - 82 点中虚分发槽集合（无 0x1c）→ gamma 不经单例 API 层直达；
  - 设备带全量 call/jmp [reg+0x1c] 候选 10 站点（e106f/e106g 桥侧宿主解体输入）；
  - CGxDevice 基类虚表@0x6f95d738（COL@0x6fa7081c td=.?AVCGxDevice@@）45 槽全 dump，
    槽7=FUN_6f0e50a0 存值 / 槽17=FUN_6f0e65a0 帧调度（E-0018 消费槽的接口定位）。

输出：evidence/summaries/e0106-gamma-chain.txt（确定性，无时间戳，双跑同哈希）。
"""

import hashlib
import struct
import sys
from pathlib import Path

CORPUS = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone"
DLL = CORPUS / "Game.dll"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0106-gamma-chain.txt"

EXPECT_SHA256 = ("e04d1716603c075eb0c8e1e21cf1093a"
                 "664adc5249efab396bfa08d7b09d0c3a")
IB = 0x6F000000

SINGLETON = 0x6FBC5420          # 设备单例指针全局（e106a 桥 xrefs 82 点）
VT_DERIVED = 0x6F95D960         # CGxDeviceOpenGl 主表（E-0056）
VT_BASE = 0x6F95D738            # CGxDevice 基表（本刀新证）
COL_BASE = 0x6FA7081C           # 基表 COL（vt-4 指针 @0x6f95d734）
DISP_ENTRY = 0x6F023310         # 状态机分派器
STATE5_CASE = 0x6F0234AF        # 状态 5 case 体
GAMMA_THUNK = 0x6F0E3310        # 公开 gamma thunk
CALLSITE = 0x6F0234E5           # case 体内唯一 E8 → thunk

LINES = []


def emit(s=""):
    LINES.append(s)


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    raw = DLL.read_bytes()
    sha = hashlib.sha256(raw).hexdigest()
    assert sha == EXPECT_SHA256, "Game.dll sha256 不符: " + sha

    dos = struct.unpack_from("<I", raw, 0x3C)[0]
    nsec = struct.unpack_from("<H", raw, dos + 6)[0]
    optsz = struct.unpack_from("<H", raw, dos + 0x14)[0]
    sec0 = dos + 0x18 + optsz
    text = None
    secs = []
    for i in range(nsec):
        b = sec0 + 40 * i
        vsz, va, rsz, roff = struct.unpack_from("<4I", raw, b + 8)
        nm = raw[b:b + 8].rstrip(b"\x00").decode("latin1")
        secs.append((nm, va, roff, min(rsz, vsz) if rsz else vsz))
        if nm == ".text":
            text = (va, roff, min(rsz, vsz) if rsz else vsz)
    assert text, ".text 未找到"
    tva, troff, tsz = text

    def va2off(va):
        """全节表映射（.rdata/.data 与 .text raw 对齐不同，逐节查）。"""
        rva = va - IB
        for _nm, sva, sroff, ssz in secs:
            if sva <= rva < sva + ssz:
                return sroff + (rva - sva)
        raise ValueError("VA 0x%x 不在任何节内" % va)

    def u32(va):
        return struct.unpack_from("<I", raw, va2off(va))[0]

    def u8(va):
        return raw[va2off(va)]

    def cstr(va):
        o = va2off(va)
        e = raw.index(b"\0", o)
        return raw[o:e].decode("latin1")

    def in_text(v):
        return IB + tva <= v < IB + tva + tsz

    emit("# E-0106 gamma 换算链字节定案（零桥；Game.dll sha256=%s）" % sha)
    emit("# .text VA=[0x%08x,0x%08x)" % (IB + tva, IB + tva + tsz))
    emit()

    # ── 1. 换算常量 ──
    f_div = struct.unpack("<f", struct.pack("<I", u32(0x6F9517B8)))[0]
    f_add = struct.unpack("<f", struct.pack("<I", u32(0x6F9517BC)))[0]
    d0 = struct.unpack("<d", struct.pack("<II", u32(0x6F9517C0), u32(0x6F9517C4)))[0]
    d1 = struct.unpack("<d", struct.pack("<II", u32(0x6F9517C8), u32(0x6F9517CC)))[0]
    emit("== 1. 状态5 换算常量 ==")
    emit("  divss 操作数 [0x6f9517b8] = %.1f (raw 0x%08x)  ← 断言 =100.0f" % (f_div, u32(0x6F9517B8)))
    emit("  addss 操作数 [0x6f9517bc] = %.1f (raw 0x%08x)  ← 断言 =0.0f" % (f_add, u32(0x6F9517BC)))
    emit("  int→double 修正表 [0x6f9517c0] = {%r, %r}（E-0018 已档同区，+0xc 位型警示沿用）"
         % (d0, d1))
    assert u32(0x6F9517B8) == 0x42C80000 and u32(0x6F9517BC) == 0
    assert d0 == 0.0 and d1 == 4294967296.0
    emit("  PASS：四常量与记载一致。")
    emit("  公式：gamma_f = (float)((double)(int)(100 - arg2) + tbl[sign]) / 100.0f + 0.0f")
    emit("        偏好 gamma=30（E-0005 原值域 0..100）→ gamma_f = 70/100 = 0.7")
    emit()

    # ── 2. 状态 5 case 体字节级转录 ──
    emit("== 2. 状态5 case@0x6f0234af 逐字节（E-0049/E-0056 解码器口径手转录）==")
    seq = [
        (0x6F0234AF, "b8 64 00 00 00", "mov eax, 0x64"),
        (0x6F0234B4, "2b 45 0c", "sub eax, [ebp+0xc]           ; 100 - arg2"),
        (0x6F0234B7, "51", "push ecx                        ; 栈上开 4B 实参槽"),
        (0x6F0234B8, "66 0f 6e c0", "movd xmm0, eax"),
        (0x6F0234BC, "f3 0f e6 c0", "cvtdq2pd xmm0, xmm0"),
        (0x6F0234C0, "c1 e8 1f", "shr eax, 31                    ; 符号位→修正表选择"),
        (0x6F0234C3, "f2 0f 58 04 c5 c0 17 95 6f",
         "addsd xmm0, [eax*8 + 0x6f9517c0]"),
        (0x6F0234CC, "66 0f 5a c0", "cvtpd2ps xmm0, xmm0"),
        (0x6F0234D0, "f3 0f 5e 05 b8 17 95 6f", "divss xmm0, [0x6f9517b8]  ; ÷100.0f"),
        (0x6F0234D8, "f3 0f 58 05 9c 17 95 6f", "addss xmm0, [0x6f9517bc]  ; +0.0f"),
        (0x6F0234E0, "f3 0f 11 04 24", "movss [esp], xmm0          ; 实参落栈"),
        (0x6F0234E5, "e8 26 fe 0b 00", "call 0x6f0e3310            ; gamma 公开 thunk"),
    ]
    for va, hexs, note in seq:
        got = raw[va2off(va):va2off(va) + len(hexs.split())].hex(" ")
        assert got == hexs, "0x%08x 字节不符: %s != %s" % (va, got, hexs)
        emit("  0x%08x  %-30s %s" % (va, hexs, note))
    # call 相对目标复核
    rel = struct.unpack("<i", raw[va2off(CALLSITE) + 1:va2off(CALLSITE) + 5])[0]
    tgt = CALLSITE + 5 + rel
    assert tgt == GAMMA_THUNK
    emit("  call 目标复核：0x%08x + 5 + %d = 0x%08x = FUN_6f0e3310 ✓" % (CALLSITE, rel, tgt))
    emit()

    # ── 3. 分派器与跳表 ──
    emit("== 3. FUN_6f023310 分派器（唯一调 thunk 的引擎侧函数）==")
    pro = raw[va2off(DISP_ENTRY):va2off(DISP_ENTRY) + 9]
    assert pro == bytes.fromhex("558bec8b450883f84f"), pro.hex()
    emit("  入口字节: %s = push ebp; mov ebp,esp; mov eax,[ebp+8]; cmp eax,0x4f" % pro.hex(" "))
    emit("  主体（在库解码器转录）：>=0x4f 直接 ret 0/返回；否则 eax+=0xfb(-5)；")
    emit("  (unsigned)>0x3a → ret 0；movzx eax,byte[eax+0x6f0238bc]；jmp [eax*4+0x6f023844]")
    sel5 = u8(0x6F0238BC + (5 - 5))
    case5 = u32(0x6F023844 + sel5 * 4)
    emit("  跳表复核：状态5 → 选择子 byte[0x6f0238bc]=%d → case=0x%08x（断言 =0x6f0234af）"
         % (sel5, case5))
    assert case5 == STATE5_CASE
    n_states = 0x40 - 5
    bad = [st for st in range(5, 0x40)
           if not (IB + tva <= u32(0x6F023844 + u8(0x6F0238BC + (st - 5)) * 4)
                   < IB + tva + tsz)]
    emit("  跳表 %d 项（状态 5..0x3f），越界项 %d" % (n_states, len(bad)))
    assert not bad
    # thunk 在整个 case span 的调用点唯一性（0x6f023344..0x6f02383a 全扫）
    sites = []
    va = 0x6F023344
    while va < 0x6F02383A:
        if u8(va) == 0xE8:
            rel = struct.unpack("<i", raw[va2off(va) + 1:va2off(va) + 5])[0]
            if va + 5 + rel == GAMMA_THUNK:
                sites.append(va)
        va += 1
    assert sites == [CALLSITE], sites
    emit("  case span 全扫：call FUN_6f0e3310 仅 1 处 = 0x%08x（状态5 专属）" % CALLSITE)
    emit("  （E-0058/E-0026 惯例：桥侧 procedure_callers 亦只回 FUN_6f023310 一处）")
    emit()

    # ── 4. 单例 thunk 带（DAT_6fbc5420）─────────────────────────
    emit("== 4. DAT_6fbc5420 单例 thunk 带 .text 数据引用全扫 ==")
    needle = struct.pack("<I", SINGLETON)
    refs = []
    off = troff
    end = troff + tsz
    while True:
        i = raw.find(needle, off, end)
        if i < 0:
            break
        refs.append(IB + tva + (i - troff))
        off = i + 1
    emit("  .text 内 4 字节编码引用点：%d 处（e106a 桥 xrefs = 82，两者口径：字节出现 vs 指令引用）"
         % len(refs))
    assert len(refs) >= 80
    shapes = {}
    vslots = {}
    for va in refs:
        o = va2off(va)
        pre2 = raw[o - 2:o]
        pre1 = raw[o - 1:o]
        if pre2 == b"\x8b\x0d":
            head = "mov ecx,[单例]"
        elif pre2 == b"\x8b\x3d":
            head = "mov edi,[单例]"
        elif pre2 == b"\x8b\x15":
            head = "mov edx,[单例]"
        elif pre1 == b"\xa1":
            head = "mov eax,[单例]"
        elif pre2 == b"\x83\x3d":
            head = "cmp [单例],imm8"
        elif pre2 == b"\xc7\x05":
            head = "mov [单例],imm32（置空/置值）"
        elif pre2 == b"\x89\x0d":
            head = "mov [单例],ecx（存指针）"
        elif pre2 == b"\xff\x0d":
            head = "dec [单例]"
        elif pre2 == b"\xa3":
            head = "mov [单例],eax"
        else:
            head = "其他/字节级伪点"
        # 载入类：继续判读其后的虚分发（操作数后即下一条指令）
        t = raw[o + 4:o + 14]
        if head.startswith("mov") and "[单例]" in head and not head.startswith("mov ["):
            if t[0:2] == b"\x8b\x01" and t[2] == 0xFF and (t[3] & 0xF8) == 0x50:
                vslots.setdefault("call [eax+0x%02x] 槽%d" % (t[4], t[4] // 4), []).append(va)
            elif t[0:2] == b"\x8b\x01" and t[2] == 0xFF and (t[3] & 0xF8) == 0x60:
                vslots.setdefault("jmp [eax+0x%02x] 槽%d" % (t[4], t[4] // 4), []).append(va)
            elif t[0] == 0xFF and (t[1] & 0xF8) in (0x90, 0xA0):
                d = struct.unpack_from("<I", t, 2)[0]
                vslots.setdefault("call/jmp [eax+0x%02x] 槽%d" % (d, d // 4), []).append(va)
            elif t[0] == 0xE9:
                rel = struct.unpack("<i", t[1:5])[0]
                vslots.setdefault("jmp rel32→0x%08x" % (va + 10 + rel), []).append(va)
            elif t[0] == 0xE8:
                rel = struct.unpack("<i", t[1:5])[0]
                vslots.setdefault("call rel32→0x%08x" % (va + 10 + rel), []).append(va)
            else:
                shapes.setdefault(head + " + 非虚分发尾随", []).append(va)
        else:
            shapes.setdefault(head, []).append(va)
    emit("  形态分类（引用点=指令操作数地址，头 2B 判指令）：")
    for k in sorted(vslots, key=lambda x: vslots[x][0]):
        emit("    %-40s %d 处，首址 0x%08x" % (k, len(vslots[k]), vslots[k][0]))
    for k, v in shapes.items():
        emit("    %-40s %d 处（首址 0x%08x）" % (k, len(v), v[0]))
    slots_hit = sorted(set(int(x.split("槽")[1]) for x in vslots if "槽" in x))
    emit("  虚分发槽集合：%s" % slots_hit)
    assert 7 not in slots_hit, "出现槽7 与桥侧分析矛盾"
    emit("  断言 PASS：单例 API 层无槽7（vt+0x1c）直达点 → gamma 不经单例 thunk 家族。")
    emit()

    # ── 5. 设备带 vt+0x1c 候选全扫 ──
    emit("== 5. 设备带全量 call/jmp [reg+0x1c] 候选 ==")
    cand = []
    for lo, hi in ((0x6F0E2D00, 0x6F0E3D00), (0x6F0E7400, 0x6F0F1000)):
        i = va2off(lo)
        stop = va2off(hi)
        while i < stop - 2:
            if raw[i] == 0xFF and (raw[i + 1] & 0xF8) in (0x50, 0x60) and raw[i + 2] == 0x1C:
                reg = ("eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi")[raw[i + 1] & 7]
                kind = "call" if (raw[i + 1] & 0xF8) == 0x50 else "jmp"
                cand.append((IB + tva + (i - troff), kind, reg))
            i += 1
    expect = [0x6F0E3328, 0x6F0E772C, 0x6F0E7FA6, 0x6F0E8478, 0x6F0E856E,
              0x6F0E9B20, 0x6F0E9B5A, 0x6F0EC728, 0x6F0EC991, 0x6F0EF8E7]
    got = [c[0] for c in cand]
    assert got == expect, got
    for va, kind, reg in cand:
        emit("  0x%08x %s [%s+0x1c]" % (va, kind, reg))
    emit("  10 站点与 e106f resolve 宿主：0x6f0e3310(单例thunk→派生槽7 gamma)/0x6f0e7670(模式")
    emit("  切换重应用)/0x6f0e7e50(主窗 wndproc WM_SETFOCUS)/0x6f0e8400(显示模式枚举,DirectShow")
    emit("  除外后为模式面)/0x6f0e9940(DirectShow 视频播放,非 gamma 排除)/0x6f0ec6b0(模式面")
    emit("  this+0x580 对象)/0x6f0ec940(BlizPlay TAB→(1.0f,force=1))/0x6f0ef590(8灯场景装配)")
    emit()

    # ── 6. CGxDevice 基表 + 派生表槽对合 ──
    emit("== 6. 双虚表槽对合 ==")
    colp = u32(VT_BASE - 4)
    assert colp == COL_BASE
    o = va2off(COL_BASE)
    sig, offv, cd, td, chd = struct.unpack("<5I", raw[o:o + 20])
    nm = cstr(td + 8)
    emit("  CGxDevice 基表@0x%08x：vt-4 COL=0x%08x {sig=%d off=0x%x td=0x%08x(%s) chd=0x%08x}"
         % (VT_BASE, colp, sig, offv, td, nm, chd))
    assert nm == ".?AVCGxDevice@@"
    base_rows = []
    for i in range(45):
        v = u32(VT_BASE + 4 * i)
        mark = ""
        if not in_text(v):
            break
        if v == 0x6F0E50A0:
            mark = "  <== FUN_6f0e50a0 gamma 存值（槽7, vt+0x1c）"
        if v == 0x6F0E65A0:
            mark = "  <== FUN_6f0e65a0 帧调度（槽17, vt+0x44；E-0018 消费槽接口定位）"
        if v == 0x6F0E4F10:
            mark = "  <== FUN_6f0e4f10（E-0018 总装前置）"
        base_rows.append((i, v, mark))
        emit("  槽%-3d (vt+0x%03x) = 0x%08x%s" % (i, i * 4, v, mark))
    assert u32(VT_BASE + 4 * 7) == 0x6F0E50A0
    assert u32(VT_BASE + 4 * 17) == 0x6F0E65A0
    emit("  基表槽后 0x6f95d7ec = %r（内嵌源路径，非 COL）" % cstr(VT_BASE + 4 * 45)[:32])
    emit("  派生表对合：槽1=0x%08x(EF 渲染状态 apply)、槽3=0x%08x(总装)、槽7=0x%08x(gamma 应用)"
         % (u32(VT_DERIVED + 4), u32(VT_DERIVED + 12), u32(VT_DERIVED + 28)))
    assert u32(VT_DERIVED + 4) == 0x6F0EA310
    assert u32(VT_DERIVED + 12) == 0x6F0E74E0
    assert u32(VT_DERIVED + 28) == 0x6F0E7750
    emit("  PASS：三槽与 e106b/e106c 桥侧反编译互证。")
    emit()
    emit("== 结论 ==")
    emit("1) 偏好 gamma(0..100 整数,E-0005)→float 换算式字节定案：")
    emit("   gamma_f = (float)(100 - pref) / 100.0；pref=30 → 0.7（E-0005 默认）。")
    emit("   换算点=FUN_6f023310 状态机状态5 case@0x6f0234af（唯一调 gamma thunk 处）。")
    emit("2) 公开链：FUN_6f023310(5,pref) → FUN_6f0e3310(gamma_f) →")
    emit("   call [DAT_6fbc5420→*→+0x1c] = CGxDeviceOpenGl 槽7 FUN_6f0e7750(gamma_f,0)。")
    emit("3) 运行期重应用（读 FUN_6f0e5000=this+0xd8 缓存 → 再调槽7）：")
    emit("   WM_SETFOCUS(0x6f0e7e50)/模式切换(0x6f0e7670)/8灯场景装配(0x6f0ef590)/")
    emit("   BlizPlay TAB(0x6f0ec940, 强制 1.0f+force=1)。")
    emit("   E-0018『vt+0x1c 渲染回调（FUN_6f0e5000(1) 时间源）』标签订正：")
    emit("   FUN_6f0e5000=gamma 缓存 getter（body: return *(float*)(this+0xd8)），")
    emit("   该 vt+0x1c 调用=gamma 重应用非渲染回调非时间源。")
    emit()
    emit("== 适用范围 ==")
    emit("静态字节/桥侧伪码面；运行时时序未证。状态机 FUN_6f023310 的 50 调用方归属、")
    emit("arg2=偏好原值的装载点（偏好读侧 E-0005/E-0032 已档）留下一刀。")
    emit()
    emit("== 未决 ==")
    emit("状态5 的 arg2 传参宿主（50 调用方逐一定位）；FUN_6f0e7750 ramp 指数 exp 实参")
    emit("（反编译器吞参，与 E-0018 BlizPlay 公式同构推定）；this+0x57c/0x580/0x584")
    emit("对象化复核（E-0022 HDC/HGLRC/缓冲 标签与 0x6f0ec0d0/0x6f0ec6b0 对象用法冲突）。")

    OUT.write_text("\n".join(LINES) + "\n", encoding="utf-8", newline="\n")
    print("sha256:", hashlib.sha256(OUT.read_bytes()).hexdigest())


if __name__ == "__main__":
    main()
