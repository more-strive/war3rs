#!/usr/bin/env python3
"""E-0171：F-SHELL-RES 壳行为面静态残项（零桥，只读 testdata 原版文件）。

刀面（matrix「进程启动（壳）」行未决的静态子集）：
  A1 0x4469 是否 WinMain 等价物——E-0049 已定界 CRT 启动体（e0046 摘要在库）；
     本探针补齐闭合所需的调用方枚举与体级复核（全部 War3.exe → 按 E-0049 配方零桥）：
     - 0x4469 全 .text E8/E9 rel32 调用方全集 + 全文件 dword 函数指针引用扫；
     - 0x4469 体（21B）/被调 0x43c0（onexit 注册）体级复核；
     - CRT 启动体（0x45ab）直接内部调用表 vs 0x4469（不在场）；
     - 0x46d5 主调用四实参 = WinMain 约定（hInstance/hPrevInstance/lpCmdLine/nCmdShow）；
     - _initterm 表（0x45c7fc..0x45c95c）含 0x404559（0x4469 唯一宿主=CRT init 回调）。
  A2 dz_w3_plugin/version.dll 无静态加载点：
     - War3.exe 导入表 14 描述符名单零命中（复证 E-0001）；
     - 全文件 ASCII/UTF-16LE 扫 dz_w3_plugin / version.dll / LdrLoadDll / LoadLibrary；
     - LoadLibraryA IAT 槽（0x45c260）全 .text 引用形态分类 + thunk 0x2402 调用方
       + 每调用点回扫 push imm32 串实参；
     - 同目录伴生原版模块 Game.dll/Storm.dll/mss32.dll/ijl15.dll 导入面零命中
       （Game.dll=E-0033 复核；Storm/mss32/ijl15 首登；第三方本体只记身份不分析）。

复用（零改动）：parse_e0033_imports.Pe、probe_e0046_boot_outer 的解码器并集
（decode_one46/decode_to_end/verify_covers，其自身又复用 E-0035/E-0034 解码器）。

输出：evidence/summaries/e0171-shell-res.txt（确定性，无时间戳；断言失败即非零退出）。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402
import probe_e0046_boot_outer as o46  # noqa: E402

CORPUS = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone"
EXE = CORPUS / "War3.exe"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0171-shell-res.txt"

# 基准身份（evidence/README.md 登记值）
WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
WAR3_LEN = 514536
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# E-0034/E-0049 已锚关键地址（VA = RVA + 0x400000）
ENTRY = 0x45ab
F4469 = 0x4469
F43C0 = 0x43c0
HOST_4559 = 0x4559
STUB_2280 = 0x2280
LLA_SLOT = 0x45c260           # KERNEL32!LoadLibraryA IAT 槽（e0046 摘要在档）
LLA_THUNK = 0x2402            # jmp [0x45c260] thunk
INITTERM_B, INITTERM_E = 0x45c7fc, 0x45c95c   # _initterm 表区间（0x4654/0x4659 两 push）
ENTRY_CALLS_E0049 = {0x4d74, 0x4b30, 0x4c08, 0x4eae, 0x4eb4, 0x4c70, 0x2280, 0x4bfc, 0x4b75}

CHECKS = [0]


def check(cond, msg):
    CHECKS[0] += 1
    if not cond:
        raise AssertionError("断言失败: " + msg)
    return True


LINES = []


def emit(s=""):
    LINES.append(s)
    print(s)


def va2idx(va, vaddr):
    """指令地址（RVA 域，与 e0046 解码器口径一致）→ blob 下标。"""
    return va - vaddr


def rel_census(blob, vaddr, targets):
    """E8/E9 rel32 全字节扫（真调用必含该字节形态；假阳性由逐点复核排除）。"""
    res = {t: [] for t in targets}
    for i in range(len(blob) - 4):
        op = blob[i]
        if op == 0xE8 or op == 0xE9:
            t = vaddr + i + 5 + struct.unpack_from("<i", blob, i + 1)[0]
            if t in res:
                res[t].append((vaddr + i, "call" if op == 0xE8 else "jmp"))
    return res


def dword_refs(pe, va):
    """全文件 dword 值==va 的出现（数据/函数指针引用扫），带节归类。"""
    pat = struct.pack("<I", va)
    hits, pos = [], 0
    while True:
        p = pe.data.find(pat, pos)
        if p < 0:
            return hits
        hits.append((p, sec_of(pe, p)))
        pos = p + 1


def sec_of(pe, off):
    for name, vaddr, span, raddr, rsize in pe.sections:
        if raddr <= off < raddr + rsize:
            return name
    return "(节外)"


def try_cstr(pe, va):
    rva = va - pe.image_base
    if not (0 < rva < len(pe.data)):
        return None
    try:
        o = pe.off(rva)
        e = pe.data.index(b"\0", o, o + 64)
    except Exception:
        return None
    s = pe.data[o:e]
    if 3 <= len(s) <= 60 and all(32 <= c < 127 for c in s):
        return s.decode("latin1")
    return None


def push_strings_near(pe, blob, vaddr, call_va, window=48):
    """调用点前 window 字节内的 push imm32（指向可读 ASCII 串者）。模式扫，逐点人工核。"""
    lo = max(0, va2idx(call_va, vaddr) - window)
    hi = va2idx(call_va, vaddr)
    out = []
    i = lo
    while i < hi - 4:
        if blob[i] == 0x68:
            imm = struct.unpack_from("<I", blob, i + 1)[0]
            s = try_cstr(pe, imm)
            if s:
                out.append((vaddr + i, imm, s))
        i += 1
    return out


def fmt_insts(insts, slot_names, image_base, note_vas=()):
    for va, hx, mnem, args in insts:
        ann = ""
        if args.startswith("[0x") and args.endswith("]"):
            t = int(args[3:-1], 16)
            if t in slot_names:
                ann = "  ; %s" % slot_names[t]
        elif args.startswith("0x"):
            head = args.split(",")[0]
            if head.startswith("0x"):
                t = int(head, 16)
                if t in slot_names:
                    ann = "  ; %s" % slot_names[t]
                else:
                    s = None
                    rva = t - image_base
                    if 0 < rva < IMAGE_LEN:
                        try:
                            s = GLOBAL_PE.cstr(rva)
                        except Exception:
                            s = None
                    if s and len(s) >= 3 and all(32 <= ord(c) < 127 for c in s):
                        ann = '  ; "%s"' % s
        mark = "   ; <<<<" if va in note_vas else ""
        emit("  %06x  %-26s %-8s %s%s%s" % (va, hx, mnem, args, ann, mark))


GLOBAL_PE = None
IMAGE_LEN = 0


def main():
    global GLOBAL_PE, IMAGE_LEN
    raw = EXE.read_bytes()
    pe = Pe(EXE)
    GLOBAL_PE = pe
    IMAGE_LEN = len(pe.data)
    vaddr, raddr, rsize = pe.text_span()
    blob = pe.data[raddr:raddr + rsize]
    ib = pe.image_base

    check(hashlib.sha256(raw).hexdigest() == WAR3_SHA, "War3.exe sha256 与基准不符")
    check(len(raw) == WAR3_LEN, "War3.exe 长度与基准不符")

    slot_names = {}
    for dll, items in pe.imports():
        for kind, k, slot in items:
            slot_names[slot] = ("%s!#%d" % (dll, k)) if kind == "ord" else ("%s!%s" % (dll, k))

    emit("# E-0171 F-SHELL-RES 壳行为面静态残项（probe_e0171_shell_res.py 确定性重生成）")
    emit("# 身份：War3.exe len=%d sha256=%s" % (len(raw), hashlib.sha256(raw).hexdigest()))
    emit()

    # ══ A1 ════════════════════════════════════════════════════
    emit("## ① A1：0x4469 非 WinMain 定案复核（E-0049 复读 + 调用方枚举补齐）")

    cen = rel_census(blob, vaddr, [F4469, F43C0, HOST_4559, LLA_THUNK])
    emit("### 0x4469/0x43c0/0x4559/thunk-0x2402 的 E8/E9 rel32 调用方全集（.text 全字节扫）")
    for t in (F43C0, HOST_4559, LLA_THUNK):
        emit("  目标 0x%x：%s" % (t, ", ".join("%s@0x%x" % (k, v) for v, k in cen[t]) or "（空）"))
    hits4469 = cen[F4469]
    in_region = [v for v, k in hits4469 if 0x1000 <= v <= 0x2110]
    other = [(v, k) for v, k in hits4469 if not (0x1000 <= v <= 0x2110)]
    emit("  目标 0x4469：共 %d 处 call——init 区 0x1035..0x2053 共 %d 处 + %s"
         % (len(hits4469), len(in_region), ", ".join("%s@0x%x" % (k, v) for v, k in other) or "（无）"))
    check(all(k == "call" for _v, k in hits4469), "0x4469 引用应全为 call")
    check(other == [(0x455e, "call")], "0x4469 init 区外调用方应唯一 call@0x455e")
    check(len(hits4469) == 92, "0x4469 调用方全集应 92 处")
    # 指令对齐验证：init 区线性解码（CC 填充跳过）收集边界，91 处应全在边界上
    i = 0x1000 - vaddr
    bounds = set()
    while i < 0x2110 - vaddr:
        if blob[i] == 0xCC:
            i += 1
            continue
        va = vaddr + i
        try:
            n, _m, _a = o46.decode_one46(blob, i, va)
        except Exception:
            i += 1
            continue
        bounds.add(va)
        i += n
    unaligned = [v for v in in_region if v not in bounds]
    check(not unaligned, "init 区 91 处应全部落在线性解码指令边界：%s" % unaligned)
    check(not any(0x45ab <= v <= 0x4768 for v, _k in hits4469),
          "0x4469 调用方不得落于 CRT 启动体 0x45ab..0x4768 内")
    check(cen[F43C0] == [(0x446f, "call")], "0x43c0 调用方全集应为唯一 call@0x446f（即 0x4469 体内）")
    check(cen[HOST_4559] == [], "0x4559 无直接 E8/E9 调用方（应仅经 _initterm 表）")
    check(cen[LLA_THUNK] == [], "LoadLibraryA thunk 0x2402 无 E8/E9 调用方")

    dword_hits = dword_refs(pe, 0x400000 + F4469)
    emit("### 0x404469 全文件 dword 引用（函数指针/数据表扫）")
    emit("  %s" % (", ".join("%s@0x%x" % (sec, off) for off, sec in dword_hits) or "（0 处——无任何数据引用）"))
    check(dword_hits == [], "0x404469 应无 dword 数据引用")

    emit("### 0x4469 体（RVA 0x4469 起，到首个 ret）")
    insts_4469, end_4469, _why = o46.decode_to_end(blob, vaddr, F4469, first_ret=True)
    fmt_insts(insts_4469, slot_names, ib)
    seq = [m for _v, _h, m, _a in insts_4469]
    check(seq == ["push", "mov", "push", "call", "neg", "pop", "sbb", "neg", "dec", "pop", "ret"],
          "0x4469 体指令序不符：%s" % seq)
    call4469 = [a for v, _h, m, a in insts_4469 if m == "call"]
    check(call4469 and call4469[0].endswith("43c0"), "0x4469 应调 0x43c0")
    emit("  语义：把 [ebp+8]（函数指针）交给 0x43c0 注册，结果布尔化（非零→0，零→-1）")
    emit("  ——**atexit 形适配器定名**（_onexit 族成功返回函数指针、失败 0；atexit 语义 0/-1），")
    emit("     非任何 main/WinMain 形态（单参/无消息循环/返回值非透传）")
    emit()

    emit("### init 区调用方样例（注册 thunk 形；各函数=CC 填充分隔，push 目标=被注销函数）")
    for t_start in (0x1030,):
        j = t_start - vaddr
        emit("  样例 @0x%x：" % t_start)
        k = 0
        while k < 6:
            va = vaddr + j
            try:
                n, mnem, args = o46.decode_one46(blob, j, va)
            except Exception as e:
                emit("    不可解码@0x%x：%s" % (va, e))
                break
            emit("    %06x  %-8s %s" % (va, mnem, args))
            if mnem == "ret":
                break
            j += n
            k += 1
    emit("  ——`push <函数指针>; call 0x4469; add esp,4; xor eax,eax; ret`：C++ 动态初始化/注销")
    emit("     注册 thunk 族（.text 0x1030..0x2053 与导入 jmp thunk 阵列交错排布）")
    emit()

    emit("### 0x43c0 体（RVA 0x43c0 起，到首个 ret；onexit 注册机制）")
    insts_43c0, end_43c0, _why = o46.decode_to_end(blob, vaddr, F43C0, first_ret=True)
    fmt_insts(insts_43c0, slot_names, ib)
    txt = " ".join("%s %s" % (m, a) for _v, _h, m, a in insts_43c0)
    check("0x45c2fc" in txt, "0x43c0 应含 call [0x45c2fc]（MSVCR120!_onexit）")
    check("0x45c16c" in txt and "0x45c168" in txt,
          "0x43c0 应含 DecodePointer/EncodePointer 槽装载（KERNEL32!0x45c16c/0x45c168）")
    check(slot_names.get(0x45c2fc) == "MSVCR120.dll!_onexit", "槽 0x45c2fc 应为 MSVCR120!_onexit")
    check(slot_names.get(0x45c168) == "KERNEL32.dll!EncodePointer", "槽 0x45c168 应为 EncodePointer")
    check(slot_names.get(0x45c16c) == "KERNEL32.dll!DecodePointer", "槽 0x45c16c 应为 DecodePointer")
    emit("  ——onexit 表注册（编码指针封装 + _onexit 兜底），纯 CRT 机制件")
    emit()

    emit("### 0x4469 的 CRT init 宿主 0x4559（表2 首项，init 区外唯一调用方；RVA 0x4559 起到首个 ret）")
    insts_4559, end_4559, _why = o46.decode_to_end(blob, vaddr, HOST_4559, first_ret=True)
    fmt_insts(insts_4559, slot_names, ib, note_vas=(0x455e,))
    txt = " ".join("%s %s" % (m, a) for _v, _h, m, a in insts_4559)
    check("0x404e3a" in txt, "0x4559 应 push 0x404e3a（onexit 注册目标）")
    check(any(m == "call" and a.endswith("4469") for _v, _h, m, a in insts_4559),
          "0x4559 应含 call 0x4469")
    check("0x45c30c" in txt and slot_names.get(0x45c30c) == "MSVCR120.dll!__getmainargs",
          "0x4559 应含 call [0x45c30c]=MSVCR120!__getmainargs")
    emit()

    emit("### _initterm 双表（.rdata dword 流；启动体 0x462a=_initterm_e / 0x465e=_initterm 间调）")
    tbl1 = []
    r = 0x45c960 - ib
    while r < 0x45c970 - ib:
        tbl1.append(pe.u32(r))
        r += 4
    emit("  表1 _initterm_e(0x45c960,0x45c970)：%s" % ", ".join(hex(v) for v in tbl1))
    tbl = []
    r = INITTERM_B - ib
    while r < INITTERM_E - ib:
        tbl.append(pe.u32(r))
        r += 4
    nz = [v for v in tbl if v]
    emit("  表2 _initterm(0x45c7fc,0x45c95c)：共 %d 槽，非零 %d 项（首项 %s）" % (len(tbl), len(nz), hex(nz[0])))
    emit("    " + ", ".join(hex(v) for v in nz))
    check(0x400000 + HOST_4559 in tbl, "_initterm 表2 应含 0x404559（首项，0x4469 的 CRT init 宿主）")
    check(nz[0] == 0x400000 + HOST_4559, "表2 首项应为 0x404559")
    # 表→体方向精确定类：逐项解码到首 ret，体内含 call 0x4469 = atexit 注册形初始化器
    thunk_cnt = 0
    for v in nz:
        rva = v - ib
        if not (vaddr <= rva < vaddr + rsize):
            continue
        try:
            ins, _e, _w = o46.decode_to_end(blob, vaddr, rva, limit=400, first_ret=True)
        except Exception:
            continue
        if any(m == "call" and a.endswith("4469") for _vv, _h, m, a in ins):
            thunk_cnt += 1
    emit("  表2 项中体内含 call 0x4469 的注册形初始化器：%d 项" % thunk_cnt)
    check(thunk_cnt >= 40, "表2 至少 40 项体内应含 call 0x4469（实测 %d）" % thunk_cnt)
    emit("  ——0x4469 的 91 处 init 区调用方即该族（C++ 动态初始化/注销注册），全部经启动体")
    emit("     0x465e _initterm(表2) 间调、先于 0x46d5 主调用执行；0x4469 本体不在启动体线性流内")
    emit()

    emit("### CRT 启动体（EntryPoint 0x45ab）直接内部调用表复核")
    entry_insts, _end, _w = o46.decode_to_end(blob, vaddr, ENTRY)
    targets = set()
    for va, _h, mnem, args in entry_insts:
        if mnem == "call" and args.startswith("0x"):
            t = int(args, 16)
            if vaddr <= t < vaddr + rsize:
                targets.add(t)
                emit("  call@0x%x → 0x%x" % (va, t))
    check(targets == ENTRY_CALLS_E0049,
          "入口直接调用表应恰为 E-0049 九项目标：%s" % (targets ^ ENTRY_CALLS_E0049))
    check(F4469 not in targets, "0x4469 不在启动体直接调用表")
    check(STUB_2280 in targets, "装载桩 0x2280 应在启动体直接调用表")
    ok, why = o46.verify_covers(blob, vaddr, F4469, 0x46d5)
    check(not ok, "0x4469 前向覆盖 0x46d5 应为 False（E-0049 勘误复现），理由=%s" % why)
    emit("  0x4469 前向覆盖 0x46d5？=False（%s）——E-0049 勘误复现" % why)
    emit()

    emit("### 0x46d5 主调用四实参 = WinMain 约定（0x467c 边界起线性解码）")
    win_insts, _e, _w = o46.decode_to_end(blob, vaddr, 0x467c, limit=64)
    fmt_insts(win_insts, slot_names, ib, note_vas=(0x46d0, 0x46d5))
    at = {va: (mnem, args) for va, _h, mnem, args in win_insts}
    at_entry = {va: (mnem, args) for va, _h, mnem, args in entry_insts}
    check(at_entry.get(0x45c9, ("", ""))[0] == "call" and "0x45c304" in at_entry[0x45c9][1],
          "0x45c9 应为 call [0x45c304]=__crtGetShowWindowMode")
    check(at_entry.get(0x45cf, ("", ""))[0] == "movzx" and "ebx" in at_entry[0x45cf][1],
          "0x45cf 应为 movzx ebx,eax（nCmdShow 源）")
    check(at.get(0x46a0, ("", ""))[0] == "mov" and "0x45c338" in at[0x46a0][1],
          "0x46a0 应为 mov eax,[0x45c338]")
    check(at.get(0x46a5, ("", ""))[0] == "mov" and "esi" in at[0x46a5][1],
          "0x46a5 应为 mov esi,[eax]（lpCmdLine 源）")
    check(at.get(0x46cc, ("", ""))[0] == "push" and at[0x46cc][1].endswith("ebx"),
          "0x46cc 应为 push ebx（nCmdShow）")
    check(at.get(0x46cd, ("", ""))[0] == "push" and at[0x46cd][1].endswith("esi"),
          "0x46cd 应为 push esi（lpCmdLine）")
    check(at.get(0x46ce, ("", ""))[0] == "push" and "0x0" in at[0x46ce][1],
          "0x46ce 应为 push 0（hPrevInstance=NULL）")
    check(at.get(0x46d0, ("", ""))[0] == "push" and "0x400000" in at[0x46d0][1],
          "0x46d0 应为 push 0x400000（hInstance=映像基址）")
    check(at.get(0x46d5, ("", ""))[0] == "call" and at[0x46d5][1].endswith("2280"),
          "0x46d5 应为 call 0x2280")
    check(at.get(0x46da, ("", ""))[0] == "mov" and "0x46c214" in at[0x46da][1],
          "0x46da 应为 mov [0x46c214],eax（E-0154 桩后写锚）")
    check(at.get(0x46df, ("", ""))[0] == "cmp" and "0x46c218" in at[0x46df][1],
          "0x46df 应为 cmp [0x46c218],0")
    check(at.get(0x46e9, ("", ""))[0] == "call" and "0x45c290" in at[0x46e9][1]
          and slot_names.get(0x45c290) == "MSVCR120.dll!exit",
          "0x46e9 应为 call [0x45c290]=MSVCR120!exit")
    # 槽 0x45c338/0x45c330/0x45c334 归属（IAT 区间内的非常规槽，按 ILT 预绑定值解名）
    emit("### 0x45c330/0x45c334/0x45c338 槽归属（IAT 区间内非 imports() 走查槽，按预绑定 ILT 值解名）")
    for s in (0x45c330, 0x45c334, 0x45c338):
        if s in slot_names:
            emit("  0x%x = %s（导入面直查）" % (s, slot_names[s]))
        else:
            v = pe.u32(s - ib)
            nm = None
            if 0 < v < len(pe.data):
                try:
                    nm = pe.cstr(v + 2)
                except Exception:
                    nm = None
            emit("  0x%x：imports() 未覆盖；静态值=0x%x → %s" % (s, v, ("名=%r" % nm) if nm else "（不可解名）"))
    emit()

    emit("### 桩 0x2280 尾锚复验（E-0034：ret 0x10 + 两装载目标串）")
    insts_2280, _e2, _w2 = o46.decode_to_end(blob, vaddr, STUB_2280, limit=400)
    txt = " ".join("%s %s" % (m, a) for _v, _h, m, a in insts_2280)
    tail = [(v, m, a) for v, _h, m, a in insts_2280 if m == "ret"]
    check(any(v == 0x23e7 and a == "0x10" for v, _m, a in tail),
          "桩尾应有 ret 0x10 @0x23e7")
    check("0x45c9f4" in txt and try_cstr(pe, 0x45c9f4) == "blizzard.ax",
          "桩内应 push 0x45c9f4=\"blizzard.ax\"")
    check("0x45ca20" in txt and try_cstr(pe, 0x45ca20) == "Game.dll",
          "桩内应 push 0x45ca20=\"Game.dll\"")
    emit("  ret 0x10 @0x23e7 在档；push \"blizzard.ax\"(0x45c9f4)/push \"Game.dll\"(0x45ca20) 在档")
    emit("  ——**定案：壳的 WinMain 等价物 = 装载桩 0x2280**（被 CRT 启动体以 WinMain 四参约定调用，")
    emit("     返回值即 exit 码路径 0x46C214→exit()）；0x4469 = atexit 形适配器，调用面全部是注册")
    emit("     thunk/init 回调，既非 WinMain 也不在启动体→入口链上")
    emit()

    # ══ A2 ════════════════════════════════════════════════════
    emit("## ② A2：dz_w3_plugin/version.dll 装载判定静态面（War3.exe 全静态面 + 伴生模块导入环）")

    imps = pe.imports()
    dll_names = [d for d, _ in imps]
    emit("### 导入表（%d 描述符，E-0001 复证）" % len(imps))
    emit("  " + ", ".join(dll_names))
    check(len(imps) == 14, "War3.exe 导入描述符应 14（E-0001）")
    low = [d.lower() for d in dll_names]
    check("version.dll" not in low, "version.dll 不得在导入表")
    check("dz_w3_plugin.dll" not in low, "dz_w3_plugin.dll 不得在导入表")

    all_names = [k for _d, items in imps for kind, k, _s in items if kind == "name"]
    check("LoadLibraryA" in all_names, "KERNEL32!LoadLibraryA 应在导入面")
    for banned in ("LoadLibraryW", "LoadLibraryExA", "LoadLibraryExW", "LdrLoadDll",
                   "GetModuleHandleW", "GetModuleHandleExA", "GetModuleHandleExW"):
        check(banned not in all_names, "装载原语 %s 不得在导入面" % banned)
    check(slot_names.get(LLA_SLOT) == "KERNEL32.dll!LoadLibraryA",
          "LoadLibraryA 槽应=0x45c260")
    emit("  装载原语导入恰一处：KERNEL32!LoadLibraryA（槽 0x45c260）；W/Ex/ExW/LdrLoadDll 零导入")
    emit("  （GetModuleHandleA 在导入面但为查询非装载原语；FreeLibrary 为卸载）")
    emit()

    emit("### 全文件字符串扫描（ASCII 与 UTF-16LE，大小写不敏感）")
    data_l = pe.data.lower()

    def hits(needle, wide):
        nd = needle.encode("utf-16-le") if wide else needle.encode("ascii")
        nd = nd.lower()
        out, pos = [], 0
        while True:
            p = data_l.find(nd, pos)
            if p < 0:
                return out
            out.append(p)
            pos = p + 1

    for needle in ("dz_w3_plugin", "version.dll", "LdrLoadDll"):
        for wide in (False, True):
            hs = hits(needle, wide)
            tag = "UTF-16LE" if wide else "ASCII"
            emit("  %-14s %-8s：%d 处 %s" % (needle, tag, len(hs),
                                             (" ".join("0x%x(%s)" % (h, sec_of(pe, h)) for h in hs) or "")))
            check(not hs, "%s(%s) 应零命中" % (needle, tag))
    lh = hits("LoadLibrary", False)
    emit("  LoadLibrary     ASCII    ：%d 处 %s" % (len(lh), " ".join("0x%x(%s)" % (h, sec_of(pe, h)) for h in lh)))
    # 该唯一命中必须是导入名项自身：直接对 IAT 槽 0x45c260 的 ILT/FRT 预绑定值解名对合
    lla_name_off = None
    r_, _ = pe.dir(1)
    i_ = 0
    while True:
        desc = r_ + 20 * i_
        olt, _ts, _fc, name_rva, ft = struct.unpack_from("<IIIII", pe.data, pe.off(desc))
        if name_rva == 0:
            break
        j = 0
        while True:
            v = pe.u32((olt or ft) + 4 * j)
            if v == 0:
                break
            if not (v & 0x80000000) and pe.cstr(v + 2) == "LoadLibraryA":
                lla_name_off = pe.off(v + 2)
            j += 1
        i_ += 1
    check(len(lh) == 1, "LoadLibrary ASCII 应恰 1 处（导入名项自身）")
    check(lh and lla_name_off is not None and lh[0] == lla_name_off,
          "LoadLibrary 命中应等于导入名项偏移 0x%x" % (lla_name_off or -1))
    emit("  ——唯一命中=KERNEL32 描述符 IMAGE_IMPORT_BY_NAME(hint+\"LoadLibraryA\") @0x%x（.rdata 导入名区），"
         " 无第二处（即不存在 GetProcAddress(\"LoadLibrary…\") 式动态取柄的字面串）" % (lh[0] if lh else -1))
    emit()

    emit("### LoadLibraryA 引用形态分类（.text 内槽 VA 0x45c260 四字节扫；报指令首 VA）")
    pat = struct.pack("<I", LLA_SLOT)
    pos, forms = 0, {"call": [], "jmp": [], "mov": [], "other": []}
    while True:
        p = blob.find(pat, pos)
        if p < 0:
            break
        pos = p + 1
        va = vaddr + p - 2          # disp32 前两字节即指令首
        if blob[p - 2:p] == b"\xff\x15":
            forms["call"].append(va)
        elif blob[p - 2:p] == b"\xff\x25":
            forms["jmp"].append(va)
        elif blob[p - 1] in (0x05, 0x0D, 0x15, 0x1D, 0x25, 0x2D, 0x35, 0x3D):
            forms["mov"].append(vaddr + p - 1)
        else:
            forms["other"].append(vaddr + p)
    emit("  call [slot]（FF15）：%s" % " ".join("0x%x" % v for v in forms["call"]))
    emit("  jmp  [slot]（FF25 thunk 定义）：%s" % " ".join("0x%x" % v for v in forms["jmp"]))
    emit("  mov reg,[slot]（寄存器间接）：%s" % (" ".join("0x%x" % v for v in forms["mov"]) or "无"))
    emit("  其他形态：%s" % (" ".join("0x%x" % v for v in forms["other"]) or "无"))
    EXPECT_FF15 = [0x2359, 0x2383, 0x31126, 0x3129a, 0x31416, 0x41897, 0x418d9, 0x53ce5, 0x53fae]
    check(forms["call"] == EXPECT_FF15, "FF15 调用点应恰 9 处 %s" % EXPECT_FF15)
    check(forms["jmp"] == [0x2402], "FF25 thunk 应恰 {0x2402}")
    check(not forms["mov"] and not forms["other"], "不应有寄存器间接/其他形态引用")
    for cva in EXPECT_FF15:
        ps = push_strings_near(pe, blob, vaddr, cva)
        emit("  0x%x 回扫 push imm32 串实参：%s" % (cva, "; ".join(
            "push 0x%x → \"%s\"" % (iv, s) for _pv, iv, s in ps) or "（窗口内无 imm32 串实参→运行期缓冲）"))
    check(any(s == "blizzard.ax" for _p, _i, s in push_strings_near(pe, blob, vaddr, 0x2359)),
          "0x2359 串实参应含 blizzard.ax")
    check(any(s == "Game.dll" for _p, _i, s in push_strings_near(pe, blob, vaddr, 0x2383)),
          "0x2383 串实参应含 Game.dll")
    imm_targets = set()
    for cva in EXPECT_FF15:
        for _p, _i, s in push_strings_near(pe, blob, vaddr, cva):
            imm_targets.add(s.lower())
    for banned in ("version.dll", "dz_w3_plugin.dll", "dz_w3_plugin"):
        check(banned not in imm_targets, "装载串实参不得含 %r" % banned)
    emit("  ——7 处 imm 串装载点目标集 = {blizzard.ax, Game.dll, kernel32.dll(×3), mswsock.dll, ws2_32.dll}")
    emit()

    emit("### 两处运行期名装载点（0x31126/0x3129a；名非静态串，逐体解码定性）")
    for base, gpcall, gpname in ((0x31107, 0x31137, "CheckRevision"), (0x3127f, 0x312ab, "ExtraWork")):
        j = base - vaddr
        emit("  0x%x 起窗口：" % base)
        k = 0
        seen = {}
        while k < 18:
            va2 = vaddr + j
            try:
                n, m, a = o46.decode_one46(blob, j, va2)
            except Exception as e:
                emit("    不可解码@0x%x：%s" % (va2, e))
                break
            emit("    %06x  %-8s %s" % (va2, m, a))
            seen[va2] = (m, a)
            j += n
            k += 1
        for va2, want in ((base, ("push", None)), (gpcall, ("push", None))):
            check(va2 in seen and seen[va2][0] == "push", "0x%x 应为 push" % va2)
        gp_s = try_cstr(pe, int(seen[gpcall][1].split(",")[0], 16))
        check(gp_s == gpname, "0x%x GetProc 名应=%r（实测 %r）" % (gpcall, gpname, gp_s))
        emit("    ——装载名=FUN_0x30a80 产出的 0x104 缓冲串；30a80 体=拷入基名→截'.'→拼\".dll\"(@0x45e448)")
        emit("      → LoadLibraryA(动态名) → GetProcAddress(%r)：BN CheckRevision/ExtraWork 版本检查 DLL 装载点" % gpname)
    emit("  ——运行期名两处的名来源=运行期对象数据（非静态串），静态面不以其为 version.dll/dz_w3_plugin")
    emit("     装载点；其名值域沿未决（运行期面）")
    emit()

    emit("### 同目录伴生原版模块导入面（app 目录静态解析面；第三方本体只记身份）")
    companions = [
        ("Game.dll", GAME_SHA, 19),
        ("Storm.dll", None, None),
        ("mss32.dll", None, None),
        ("ijl15.dll", None, None),
    ]
    third_party = ["dz_w3_plugin.dll", "version.dll"]
    for fn in third_party:
        p = CORPUS / fn
        if p.exists():
            emit("  [第三方] %-18s sha256=%s（不分析内容）" % (fn, hashlib.sha256(p.read_bytes()).hexdigest()))
        else:
            emit("  [第三方] %-18s 不在档" % fn)
    for fn, want_sha, want_n in companions:
        p = CORPUS / fn
        if not p.exists():
            emit("  %s 不在档" % fn)
            check(False, "%s 应在档" % fn)
            continue
        d = p.read_bytes()
        sha = hashlib.sha256(d).hexdigest()
        try:
            cpe = Pe(p)
            imps_c = cpe.imports()
            cnames = [dll for dll, _ in imps_c]
        except Exception as e:
            emit("  %-12s sha256=%s 解析失败：%s" % (fn, sha, e))
            check(False, "%s 导入面解析" % fn)
            continue
        emit("  %-12s sha256=%s 导入 %d 描述符：%s" % (fn, sha, len(cnames), ", ".join(cnames)))
        if want_sha:
            check(sha == want_sha, "%s sha256 与基准不符" % fn)
        if want_n:
            check(len(cnames) == want_n, "%s 导入描述符应 %d（E-0033）" % (fn, want_n))
        clow = [c.lower() for c in cnames]
        if fn == "Storm.dll":
            check(sha == "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb",
                  "Storm.dll sha256 应与 E-0006 基准一致")
            check("version.dll" in clow,
                  "Storm.dll 导入面应含 version.dll（静态装载路径正面定案）")
            ver_fns = sorted(k for dll, items in imps_c
                             if dll.lower() == "version.dll"
                             for kind, k, _s in items if kind == "name")
            emit("    Storm.dll→VERSION.dll 导入函数：%s" % ", ".join(ver_fns))
            check(ver_fns == ["GetFileVersionInfoA", "GetFileVersionInfoSizeA", "VerQueryValueA"],
                  "Storm.dll→VERSION.dll 函数集应为版本信息查询三函数")
            check("dz_w3_plugin.dll" not in clow, "Storm.dll 不得导入 dz_w3_plugin.dll")
        else:
            check("version.dll" not in clow and "dz_w3_plugin.dll" not in clow,
                  "%s 导入面不得含 version.dll/dz_w3_plugin.dll" % fn)
    emit()
    emit("  ——**version.dll 静态装载路径定案**：War3.exe 静态导入 Storm.dll（14 描述符之一）→")
    emit("     Storm.dll 导入 VERSION.dll（版本信息查询三函数）→ version.dll 在壳进程静态解析面上，")
    emit("     装载器搜索序（应用目录在前）下同目录第三方 version.dll 即取得装载——对战平台注入向量。")
    emit("     dz_w3_plugin.dll：原版五模块（War3.exe/Game/Storm/mss32/ijl15）导入面+War3.exe 全字符串")
    emit("     +全装载点三面零引用=无原版静态装载点；其装载主体不在原版代码域（负证据如实记，不猜）。")
    emit()
    emit("## 断言：%d/%d 全过" % (CHECKS[0], CHECKS[0]))
    emit()
    emit("## 结论与适用范围")
    emit("  A1（闭合）：0x4469 = atexit 形适配器（体 21B，包裹 onexit 编码注册体 0x43c0，指针/0→0/-1）；")
    emit("      调用方全集 92 处 call = init 区 0x1035..0x2053 的 91 处注册 thunk（C++ 动态初始化/注销，")
    emit("      多数在 _initterm 表2 内）+ 0x455e（CRT init 回调 0x4559，表2 首项）。启动体 0x45ab 直接")
    emit("      调用表九项目标不含 0x4469，其调用方零落于启动体区间。壳的 WinMain 等价物 = 装载桩 0x2280：")
    emit("      0x46cc..0x46d5 四实参 (hInstance=0x400000, hPrevInstance=0, lpCmdLine=*_acmdln 槽 0x45c338,")
    emit("      nCmdShow=__crtGetShowWindowMode) 恰为 WinMain 约定，返回值→0x46C214→exit()。")
    emit("  A2（静态面闭合）：War3.exe 本体三面（导入 14 描述符/全文件字符串/LoadLibraryA 全 9 调用点+")
    emit("      1 thunk）零命中 version.dll/dz_w3_plugin；但 **version.dll 有静态装载路径**——Storm.dll")
    emit("      （War3.exe 静态导入环）导入 VERSION.dll{GetFileVersionInfoA,GetFileVersionInfoSizeA,")
    emit("      VerQueryValueA}，装载搜索序下同目录第三方 version.dll 即被装载（E-0001 未决 version.dll")
    emit("      半边收口为该路径；哪份副本胜出=运行期）。dz_w3_plugin.dll 原版五模块零静态装载点（装载")
    emit("      主体不在原版代码域）。两处运行期名装载点（BN CheckRevision/ExtraWork，名=FUN_0x30a80 拼")
    emit("      \".dll\"）名值域沿留。")
    emit("  适用范围：静态结构（lpCmdLine 源槽 0x45c338=MSVCR120!_acmdln 数据导入已直查定名）。")
    emit("      不含：0x404e3a 注册目标体、Storm/mss32/ijl15 传递闭包以外模块、装载搜索序与运行期行为、")
    emit("      第三方两 DLL 的内容。")

    OUT.write_text("\n".join(LINES) + "\n", encoding="utf-8")
    print()
    print("已写: %s" % OUT)
    print("断言 %d 全过" % CHECKS[0])


if __name__ == "__main__":
    main()
