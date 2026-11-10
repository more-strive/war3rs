#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0038 附件：Storm 注册表配置面（零桥，本地字节事实）。

只做长度精确的线性/CFG 解码与调用点扫描，不反编译、不推业务语义：
  * Storm.dll 导出对 303(读)/304(写) 的跳转表与 10 个 case
  * 四个内部助手 0x35b70 / 0x35cd0 / 0x35e20 / 0x35fd0 的完整指令面
  * 八个包装 421–426 / 428 / 584 的实参序与 flags 位置
  * Game.dll 内对上述包装的 FF25 thunk 与 E8 调用点普查（含 XOR/MOV 常量跟踪）
  * 负证据：InstallPath/GamePath 不在 Game.dll/Storm.dll；303/304 未被导入

MPQ 266/293 覆盖优先级不在此探针内（需共享 REA 桥，job-e38-mpq-priority.json），
仅登记为未闭合。

输出：evidence/summaries/e0038-storm-registry.txt（确定性，无时间戳）。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe                       # noqa: E402
from parse_e0034_war3load import decode_one, Undecodable  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0038-storm-registry.txt"

STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

EXPORTS = {
    303: 0x35860, 304: 0x359C0,
    421: 0x36480, 422: 0x364D0, 423: 0x36570, 424: 0x36640,
    425: 0x366A0, 426: 0x36700, 428: 0x36130, 584: 0x36100,
    465: 0x1D770, 501: 0x3A6C0, 503: 0x3AC60,
}

TABLE_304_VA = 0x15035B48
TABLE_303_VA = 0x15035998
TABLE_304 = [0x150359EA, 0x15035A0C, 0x15035A4B, 0x15035A6D, 0x15035A8F,
             0x15035AB1, 0x15035ADB, 0x15035B3F, 0x15035AF9, 0x15035B1C]
TABLE_303 = [0x1503589F, 0x150358AE, 0x150358BD, 0x150358CC, 0x150358DB,
             0x150358EA, 0x15035916, 0x15035926, 0x1503595D, 0x1503596D]

ROOT_BATTLE_NET = 0x15043E64
ROOT_BLIZZARD = 0x15043E7C
STR_BATTLE_NET = "Software\\Battle.net\\"
STR_BLIZZARD = "Software\\Blizzard Entertainment\\"
EMPTY_STR = 0x15041612

ARITY = {421: 6, 422: 5, 423: 4, 424: 5, 425: 4, 426: 4, 428: 3, 584: 2}
CALLEE = {421: 0x35E20, 422: 0x35E20, 423: 0x35E20, 424: 0x35FD0,
          425: 0x35FD0, 426: 0x35FD0, 428: 0x35B70, 584: 0x35CD0}
RET_IMM = {421: 0x18, 422: 0x14, 423: 0x10, 424: 0x14, 425: 0x10,
           426: 0x10, 428: 0xC, 584: 0x8}

THUNKS = {423: 0x12061C, 422: 0x120640, 425: 0x120646, 426: 0x12064C,
          421: 0x819100, 424: 0x819172, 428: 0x81919C, 584: 0x8191BA}

SITE_COUNT = {421: 3, 422: 13, 423: 13, 424: 2, 425: 12, 426: 4, 428: 1, 584: 1}

# (ordinal, call RVA, flags, key, valuename)；flags 为已解析常量
PINNED = [
    (423, 0x20E38, 0x0, "Warcraft III", "Allow Local Files"),
    (422, 0x7AE6CE, 0x2, "Download", "LastUpgradeFile"),
    (424, 0x7BC953, 0x82, "Patch", "Patches"),
    (584, 0x7BC934, 0x2, "Patch", "—"),
    (421, 0x155077, 0x0, "Internal", "CpuTicksPerSecond"),
]

CHECKS = []


def check(cond, msg):
    ok = bool(cond)
    CHECKS.append((ok, msg))
    return ok


def cstr(pe, va):
    try:
        o = pe.off(va - pe.image_base)
        e = pe.data.index(b"\0", o)
        s = pe.data[o:e]
    except (ValueError, TypeError):
        return None
    if len(s) > 70:
        return None
    try:
        return s.decode("ascii")
    except UnicodeDecodeError:
        return None


def slot_labels(pe):
    out = {}
    for dll, items in pe.imports():
        for kind, k, slot in items:
            out[slot] = "%s!%s" % (dll, k) if kind == "name" else "%s!#%d" % (dll, k)
    return out


def thunk_slot(pe, target):
    try:
        o = pe.off(target)
    except ValueError:
        return None
    if pe.data[o:o + 2] != b"\xff\x25":
        return None
    return struct.unpack_from("<I", pe.data, o + 2)[0]


def decode_until_ret(blob, text_va, start, limit=400):
    out = []
    i = start - text_va
    while True:
        try:
            n, m, a = decode_one(blob, i, start)
        except Undecodable as e:
            return out, "解码失败:%s" % e
        out.append((start, blob[i:i + n].hex(" "), m, a))
        i += n
        start += n
        if m in ("ret", "jmp"):
            return out, None
        if len(out) > limit:
            return out, "超过 %d 条未遇 ret/jmp" % limit


def decode_entry(blob, text_va, start, stop_va, limit=80):
    out = []
    i = start - text_va
    while start != stop_va:
        try:
            n, m, a = decode_one(blob, i, start)
        except Undecodable as e:
            return out, "解码失败:%s" % e
        out.append((start, blob[i:i + n].hex(" "), m, a))
        i += n
        start += n
        if len(out) > limit:
            return out, "超过 %d 条未到停点" % limit
    return out, None


def cfg(blob, text_va, start, end, limit=600):
    """跟随条件跳转的块解码；返回 {va: (raw, mnem, args)}。"""
    seen = {}
    work = [start]
    while work:
        va = work.pop()
        while va not in seen:
            if not (start <= va < end) or len(seen) > limit:
                break
            i = va - text_va
            try:
                n, m, a = decode_one(blob, i, va)
            except Undecodable as e:
                seen[va] = (blob[i:i + 6].hex(" "), "??", "<%s>" % e)
                break
            seen[va] = (blob[i:i + n].hex(" "), m, a)
            nxt = va + n
            if m == "ret":
                break
            if m == "jmp":
                if a.startswith("0x"):
                    t = int(a, 16)
                    if start <= t < end:
                        work.append(t)
                break
            if m.startswith("j") and a.startswith("0x"):
                t = int(a, 16)
                if start <= t < end:
                    work.append(t)
            va = nxt
    return seen


def insts(seq):
    return [(va, m, a) for va, _r, m, a in seq]


def find(seq, mnem, arg):
    return [va for va, m, a in insts(seq) if m == mnem and a == arg]


def calls(seq):
    return [int(a, 16) for _va, m, a in insts(seq) if m == "call" and a.startswith("0x")]


def reg_consts(seq):
    """块内只跟踪 xor r,r 与 mov r,imm 的常量。"""
    out = {}
    for _va, m, a in insts(seq):
        if m == "xor" and ", " in a:
            x, y = a.split(", ")
            if x == y:
                out[x] = 0
        elif m == "mov" and ", " in a and a.split(", ")[1].startswith("0x"):
            x, y = a.split(", ")
            out[x] = int(y, 16)
    return out


def main():
    storm = Pe(CORPUS / "Storm.dll")
    game = Pe(CORPUS / "Game.dll")
    war3 = Pe(CORPUS / "War3.exe")
    sv, sraddr, srsize = storm.text_span()
    sblob = storm.data[sraddr:sraddr + srsize]
    gv, graddr, grsize = game.text_span()
    gblob = game.data[graddr:graddr + grsize]

    lines = []

    def emit(s=""):
        lines.append(s)
        print(s)

    emit("# E-0038 附件：Storm 注册表配置面本地字节事实（probe_e0038_storm_registry.py）")
    emit("# Storm.dll sha256=%s（%dB）image_base=0x%08x"
         % (hashlib.sha256(storm.data).hexdigest(), len(storm.data), storm.image_base))
    emit("# Game.dll  sha256=%s（%dB）image_base=0x%08x"
         % (hashlib.sha256(game.data).hexdigest(), len(game.data), game.image_base))
    emit("# 口径：线性/CFG 解码 + 跳转表 + E8/FF25 扫描；不是反编译，不含业务语义推断。")
    emit()
    check(hashlib.sha256(storm.data).hexdigest() == STORM_SHA, "Storm.dll sha256 匹配基准")
    check(hashlib.sha256(game.data).hexdigest() == GAME_SHA, "Game.dll sha256 匹配基准")

    # ---------- 导出与 IAT ----------
    emit("## Storm.dll 目标导出")
    sex = storm.exports()
    by_rva = {}
    for o, (r, nm) in sex["table"].items():
        by_rva[r] = o
    for o in sorted(EXPORTS):
        rva = sex["table"][o][0]
        check(rva == EXPORTS[o], "Storm#%d 入口 RVA=0x%x" % (o, EXPORTS[o]))
        emit("  #%-4d RVA=0x%06x VA=0x%08x" % (o, rva, rva + storm.image_base))
    emit()

    sslots = slot_labels(storm)
    emit("## Storm.dll 的 ADVAPI32 Reg*/MSVC 槽（按 IAT 地址）")
    reg_slots = {}
    for slot, lab in sorted(sslots.items()):
        name = lab.split("!")[-1]
        if name.startswith("Reg") or name in ("strtoul",):
            reg_slots[slot] = lab
            emit("  0x%08x %s" % (slot, lab))
    emit()

    for slot, name in ((0x15041004, "RegQueryValueExA"), (0x15041008, "RegSetValueExA"),
                       (0x1504100C, "RegOpenKeyExA"), (0x15041010, "RegFlushKey"),
                       (0x15041018, "RegDeleteValueA"), (0x1504101C, "RegDeleteKeyA"),
                       (0x15041020, "RegCreateKeyExA"), (0x15041024, "RegCloseKey"),
                       (0x150412B4, "strtoul")):
        check(sslots.get(slot, "").endswith("!" + name),
              "IAT 0x%x = %s" % (slot, name))

    emit("## Storm.dll 根前缀字符串")
    for va in (ROOT_BATTLE_NET, ROOT_BLIZZARD, EMPTY_STR):
        s = cstr(storm, va)
        emit("  0x%08x %r" % (va, s))
    check(cstr(storm, ROOT_BATTLE_NET) == STR_BATTLE_NET, "根前缀 Battle.net 字符串")
    check(cstr(storm, ROOT_BLIZZARD) == STR_BLIZZARD, "根前缀 Blizzard 字符串")
    check(cstr(storm, EMPTY_STR) == "", "空串常量 0x%x" % EMPTY_STR)
    emit()

    def ann(m, a):
        n = ""
        if m in ("call", "jmp") and a.startswith("0x"):
            t = int(a, 16)
            if t in by_rva:
                n = "→ Storm#%d" % by_rva[t]
            else:
                slot = thunk_slot(storm, t)
                if slot is not None:
                    n = "thunk→" + sslots.get(slot, "IAT 0x%x" % slot)
                elif sv <= t < sv + srsize:
                    n = "local 0x%x" % t
        elif m == "push" and a.startswith("0x"):
            s = cstr(storm, int(a, 16))
            if s is not None:
                n = repr(s)
        elif a.startswith("[0x") and a.endswith("]"):
            n = sslots.get(int(a[3:-1], 16), "")
        return n

    def emit_cfg(title, start, end):
        emit("### %s（RVA 0x%x..0x%x）" % (title, start, end))
        seqmap = cfg(sblob, sv, start, end)
        for va in sorted(seqmap):
            raw, m, a = seqmap[va]
            emit("  %06x  %-24s %-30s %s"
                 % (va, raw, (m + " " + a).strip(), ann(m, a)))
        n = sum(1 for m, _a in [(x[1], x[2]) for x in seqmap.values()] if m != "??")
        emit("  # %d 条指令，%d 个入口块" % (n, 1))
        emit()
        return seqmap

    # ---------- 304 ----------
    emit("## Storm#304（setter）分发与 case")
    entry304, err304 = decode_entry(sblob, sv, EXPORTS[304], TABLE_304[0] - storm.image_base)
    emit("### 入口（止于跳转表间接 jmp）")
    for va, raw, m, a in entry304:
        emit("  %06x  %-24s %s" % (va, raw, (m + " " + a).strip()))
    emit()
    check(err304 is None, "304 入口线性解码闭合")
    d304 = {va: (m, a) for va, _r, m, a in entry304}
    check(d304.get(0x359C4) == ("mov", "esi, [ebp+0xc]"), "304 入口 arg2=esi")
    check(d304.get(0x359C7) == ("push", "0x57"), "304 入口先 push 0x57")
    check(d304.get(0x359C9) == ("call", "0x1d770"), "304 入口错误码记录器 0x1d770")
    check(d304.get(0x359D6) == ("mov", "eax, [ebp+0x8]"), "304 入口 arg1 取选项号")
    check(d304.get(0x359D9) == ("dec", "eax"), "304 入口 dec 选项号")
    check(d304.get(0x359DA) == ("cmp", "eax, 0x9"), "304 入口 cmp 9")
    check(d304.get(0x359DD) == ("jcc32", "0x35b3f"), "304 越界跳失败")
    check(d304.get(0x359E3) == ("jmp", "[eax*4+0x15035b48]"), "304 入口间接 jmp 表")

    tab = [struct.unpack_from("<I", sblob,
                              TABLE_304_VA - storm.image_base - sv + 4 * i)[0]
           for i in range(10)]
    emit("### 跳转表 VA 0x%x → %s" % (TABLE_304_VA, ", ".join("0x%x" % t for t in tab)))
    check(tab == TABLE_304, "304 跳转表 10 项完全一致")
    emit()

    expected304 = {
        1: (4, [0x15057708], []), 2: (4, [0x1505770C], []),
        3: (4, [0x15057704], []), 4: (4, [0x15057710], []),
        5: (4, [0x15057714], []), 6: (8, [0x15057724, 0x15057728], []),
        7: (4, [0x15057718], []), 9: (4, [0x1505771C], ["setne"]),
        10: (4, [0x15057720], ["setne"]),
    }
    for idx, tva in enumerate(TABLE_304, 1):
        seq, err = decode_until_ret(sblob, sv, tva - storm.image_base)
        emit("### 304 case %d（RVA 0x%x）" % (idx, tva - storm.image_base))
        for va, raw, m, a in seq:
            emit("  %06x  %-24s %s" % (va, raw, (m + " " + a).strip()))
        emit()
        check(err is None, "304 case %d 解码闭合" % idx)
        cmps = [a for _v, m, a in insts(seq) if m == "cmp" and a.startswith("[ebp+0x10]")]
        globals_ = []
        for _v, m, a in insts(seq):
            if m == "mov" and a.startswith("[0x1505") and "]" in a:
                globals_.append(int(a[1:a.index("]")], 16))
        mnems = [m for _v, m, _a in insts(seq)]
        if idx == 8:
            check(not globals_, "304 case 8 无全局写入（失败路径）")
            check("xor" in mnems, "304 case 8 走 xor eax,eax")
        else:
            typ, gl, extra = expected304[idx]
            check(cmps == ["[ebp+0x10], 0x%x" % typ],
                  "304 case %d 类型检查=0x%x" % (idx, typ))
            check(globals_ == gl, "304 case %d 全局=%s" % (idx, ",".join("0x%x" % g for g in gl)))
            check(all(e in mnems for e in extra), "304 case %d 特征指令 %s" % (idx, extra))
            check(("mov", "eax, 0x1") in [(m, a) for _v, m, a in insts(seq)]
                  and mnems[-1] == "ret" and insts(seq)[-1][2] == "0xc",
                  "304 case %d 成功返回 1 / ret 0xc" % idx)
    emit()

    # ---------- 303 ----------
    emit("## Storm#303（getter）分发与 case")
    entry303, err303 = decode_entry(sblob, sv, EXPORTS[303], TABLE_303[0] - storm.image_base)
    emit("### 入口（止于跳转表间接 jmp）")
    for va, raw, m, a in entry303:
        emit("  %06x  %-24s %s" % (va, raw, (m + " " + a).strip()))
    emit()
    check(err303 is None, "303 入口线性解码闭合")
    d303 = {va: (m, a) for va, _r, m, a in entry303}
    check(d303.get(0x35864) == ("mov", "esi, [ebp+0x10]"), "303 arg3=esi（size 槽）")
    check(d303.get(0x3586A) == ("mov", "edi, [ebp+0xc]"), "303 arg2=edi（数据缓冲）")
    check(d303.get(0x35892) == ("dec", "eax"), "303 dec 选项号")
    check(d303.get(0x35893) == ("cmp", "eax, 0x9"), "303 cmp 9")
    check(d303.get(0x35898) == ("jmp", "[eax*4+0x15035998]"), "303 入口间接 jmp 表")

    tab3 = [struct.unpack_from("<I", sblob,
                               TABLE_303_VA - storm.image_base - sv + 4 * i)[0]
            for i in range(10)]
    emit("### 跳转表 VA 0x%x → %s" % (TABLE_303_VA, ", ".join("0x%x" % t for t in tab3)))
    check(tab3 == TABLE_303, "303 跳转表 10 项完全一致")
    emit()

    expected303 = {
        1: (4, [0x15057708]), 2: (4, [0x1505770C]),
        3: (4, [0x15057704]), 4: (4, [0x15057710]),
        5: (4, [0x15057714]), 6: (8, [0x15057724, 0x15057728]),
        7: (4, [0x15057718]), 9: (4, [0x1505771C]),
        10: (4, [0x15057720]),
    }
    for idx, tva in enumerate(TABLE_303, 1):
        seq, err = decode_until_ret(sblob, sv, tva - storm.image_base)
        emit("### 303 case %d（RVA 0x%x）" % (idx, tva - storm.image_base))
        for va, raw, m, a in seq:
            emit("  %06x  %-24s %s" % (va, raw, (m + " " + a).strip()))
        emit()
        check(err is None, "303 case %d 解码闭合" % idx)
        cmps = [a for _v, m, a in insts(seq) if m == "cmp" and a.startswith("[esi]")]
        globals_ = []
        for _v, m, a in insts(seq):
            if m == "mov" and a.startswith("eax, [0x1505"):
                globals_.append(int(a.split("[")[1][:-1], 16))
        sizes = [a for _v, m, a in insts(seq) if m == "mov" and a.startswith("[esi], ")]
        rets = [a for _v, m, a in insts(seq) if m == "ret"]
        jmps = [a for _v, m, a in insts(seq) if m == "jmp"]
        if idx == 8:
            check(0x20A20 in calls(seq), "303 case 8 调 0x20a20")
            check(sizes == ["[esi], 0x8"], "303 case 8 写 size=8")
            check(rets == ["0xc"], "303 case 8 ret 0xc")
        else:
            typ, gl = expected303[idx]
            check(cmps == ["[esi], 0x%x" % typ], "303 case %d 缓冲下限=0x%x" % (idx, typ))
            check(globals_ == gl, "303 case %d 全局=%s" % (idx, ",".join("0x%x" % g for g in gl)))
            if idx in (6, 10):
                check(sizes == ["[esi], 0x%x" % (8 if idx == 6 else 4)],
                      "303 case %d 写 size" % idx)
                check(rets == ["0xc"], "303 case %d ret 0xc" % idx)
            else:
                check(jmps == ["0x3597b"], "303 case %d 跳共享尾 0x3597b" % idx)
    emit("### 303 共享尾（RVA 0x3597b，case 1–5/7/9 落点）")
    tail, err = decode_until_ret(sblob, sv, 0x3597B)
    for va, raw, m, a in tail:
        emit("  %06x  %-24s %s" % (va, raw, (m + " " + a).strip()))
    emit()
    tl = insts(tail)
    check(err is None, "303 共享尾解码闭合")
    check(("mov", "[edi], eax") in [(m, a) for _v, m, a in tl], "303 尾部写数据")
    check(("mov", "[esi], 0x4") in [(m, a) for _v, m, a in tl], "303 尾部写 size=4")
    check(("call", "0x1d770") in [(m, a) for _v, m, a in tl], "303 尾部记录错误码 0")
    check([a for _v, m, a in tl if m == "ret"] == ["0xc"], "303 尾部 ret 0xc")
    emit()

    # ---------- helpers ----------
    emit("## 内部助手")
    h = {}
    h[0x35B70] = emit_cfg("0x35b70 删除值（ecx=key, edx=value, stack=flags）", 0x35B70, 0x35CD0)
    h[0x35CD0] = emit_cfg("0x35cd0 删除键（ecx=key, edx=flags）", 0x35CD0, 0x35E20)
    h[0x35E20] = emit_cfg("0x35e20 读（ecx=key, edx=value, flags, lpType, lpData, cbData, lpcbData）",
                          0x35E20, 0x35FD0)
    h[0x35FD0] = emit_cfg("0x35fd0 写（ecx=key, edx=value, flags, type, data, size）",
                          0x35FD0, 0x36100)

    def has(seqmap, m, a):
        return any(x[1] == m and x[2] == a for x in seqmap.values())

    def labels(seqmap):
        return set(a for _r, m, a in seqmap.values() if m == "test")

    for name, rva, bits in (("0x35b70", 0x35B70, (0x1, 0x2, 0x4, 0x10)),
                            ("0x35cd0", 0x35CD0, (0x1, 0x2, 0x4, 0x10)),
                            ("0x35e20", 0x35E20, (0x1, 0x2, 0x4, 0x10)),
                            ("0x35fd0", 0x35FD0, (0x2, 0x4, 0x8, 0x10))):
        labs = labels(h[rva])
        for bit in bits:
            check("bl, 0x%x" % bit in labs, "%s 含 test bl,0x%x" % (name, bit))
        check(("bl, 0x8" in labs) == (rva == 0x35FD0),
              "test bl,0x8 只在写助手出现")
        check(("bl, 0x1" in labs) == (rva != 0x35FD0),
              "test bl,0x1 不在写助手出现")
    check(has(h[0x35B70], "push", "0x15043e64") and has(h[0x35B70], "push", "0x15043e7c"),
          "0x35b70 两支根前缀")
    check(has(h[0x35CD0], "push", "0x15043e64") and has(h[0x35CD0], "push", "0x15043e7c"),
          "0x35cd0 两支根前缀")
    check(has(h[0x35E20], "mov", "esi, 0x3f3"), "0x35e20 默认错误 0x3f3")
    check(has(h[0x35E20], "push", "0x80000001") and has(h[0x35E20], "push", "0x80000002"),
          "0x35e20 HKCU→HKLM 回退")
    check(has(h[0x35FD0], "setne", "eax") and has(h[0x35FD0], "add", "eax, 0x80000001"),
          "0x35fd0 hive=0x80000001+setne(flags&4)")
    check(has(h[0x35FD0], "push", "0x20006"), "0x35fd0 RegCreateKeyExA samDesired=0x20006")
    check(has(h[0x35FD0], "mov", "edi, [0x15041024]"), "0x35fd0 复用 RegCloseKey 槽")
    check(0x3EEE8 in calls([(v, r, m, a) for v, (r, m, a) in h[0x35FD0].items()]),
          "0x35fd0 栈检查 0x3eee8")
    emit()

    # ---------- wrappers ----------
    emit("## 包装 421–426 / 428 / 584")
    for o in (421, 422, 423, 424, 425, 426, 428, 584):
        rva = EXPORTS[o]
        ends = {421: 0x364D0, 422: 0x36570, 423: 0x36640, 424: 0x366A0,
                425: 0x36700, 426: 0x36760, 428: 0x36190, 584: 0x36130}
        seqmap = emit_cfg("Storm#%d（ret 0x%x，%d 实参）" % (o, RET_IMM[o], ARITY[o]),
                          rva, ends[o])
        cs = calls([(v, r, m, a) for v, (r, m, a) in seqmap.items()])
        check(CALLEE[o] in cs, "Storm#%d 调助手 0x%x" % (o, CALLEE[o]))
        rets = [a for _r, m, a in seqmap.values() if m == "ret"]
        check(rets and all(x == "0x%x" % RET_IMM[o] for x in rets),
              "Storm#%d 所有出口 ret 0x%x" % (o, RET_IMM[o]))
        if o == 421:
            check(has(seqmap, "cmovne", "ecx, eax"), "421 lpcbData 可空（cmovne）")
            check(has(seqmap, "lea", "ecx, [ebp+0x8]"), "421 缺省回填 &key")
        if o == 422:
            check(has(seqmap, "lea", "eax, [ebp+0xc]") and has(seqmap, "lea", "eax, [ebp+0x8]"),
                  "422 本地 lpType/lpcbData 槽")
        if o == 423:
            check(0x150412B4 in [int(a[1:-1], 16) for _v, m, a in insts([(v, r, m, a)
                                                                          for v, (r, m, a) in seqmap.items()])
                                 if m == "call" and a.startswith("[0x")],
                  "423 REG_SZ 走 strtoul")
            check(has(seqmap, "sub", "eax, 0x3"), "423 REG_DWORD 分支")
        if o == 424:
            check(has(seqmap, "and", "eax, 0x80") and has(seqmap, "or", "eax, 0x60")
                  and has(seqmap, "shr", "eax, 0x5"), "424 type=((flags&0x80)|0x60)>>5")
            check(has(seqmap, "mov", "esi, 0x15041612"), "424 NULL 数据用空串")
        if o == 425:
            check(0x3AB50 in [int(a, 16) for _v, m, a in insts([(v, r, m, a)
                                                                for v, (r, m, a) in seqmap.items()])
                              if m == "call" and a.startswith("0x")],
                  "425 strlen 助手 0x3ab50")
            check(has(seqmap, "inc", "eax"), "425 size=strlen+1")
        if o == 426:
            ps = [a for _r, m, a in seqmap.values() if m == "push"]
            check(ps[-4:] == ["0x4", "eax", "0x4", "[ebp+0x10]"],
                  "426 type=4 size=4")
        if o == 428:
            check(has(seqmap, "push", "[ebp+0x10]"), "428 只转发 flags")
        if o == 584:
            check(has(seqmap, "cmp", "byte [ecx], 0x0"), "584 空键拒绝")
    emit()

    emit("## 错误码记录器 0x1d770 与字符串助手")
    for rva, end, title in ((0x1D770, 0x1D780, "0x1d770 记录错误码"),
                            (0x3A6C0, 0x3A6E8, "0x3a6c0 字符串复制"),
                            (0x3AC60, 0x3AC88, "0x3ac60 字符串追加")):
        seqmap = emit_cfg(title, rva, end)
        if rva == 0x1D770:
            check(has(seqmap, "mov", "[0x1504bfdc], eax"), "0x1d770 写全局 0x1504bfdc")
            check(has(seqmap, "jmp", "[0x150411b0]"), "0x1d770 尾跳 SetLastError")
        else:
            check([a for _r, m, a in seqmap.values() if m == "ret"] == ["0xc"],
                  "%s ret 0xc" % title)
    emit()

    # ---------- Game census ----------
    emit("## Game.dll 调用点普查（FF25 thunk + E8 调用 + 常量跟踪）")
    gslots = slot_labels(game)
    thunks = {}
    for i in range(len(gblob) - 6):
        if gblob[i] == 0xFF and gblob[i + 1] == 0x25:
            slot = struct.unpack_from("<I", gblob, i + 2)[0]
            lab = gslots.get(slot, "")
            if lab.startswith("Storm.dll!#"):
                o = int(lab.split("#")[1])
                if o in THUNKS:
                    thunks.setdefault(o, []).append(gv + i)
    for o in sorted(THUNKS):
        check(thunks.get(o) == [THUNKS[o]], "Storm#%d thunk=0x%x" % (o, THUNKS[o]))
        emit("  Storm#%-3d thunk RVA=0x%x" % (o, THUNKS[o]))
    emit()

    def decoded_seq(p, va):
        out = []
        cur = p
        while cur < va:
            try:
                n, m, a = decode_one(gblob, cur - gv, cur)
            except Undecodable:
                return None
            if cur + n > va:
                return None
            out.append((cur, m, a))
            cur += n
        return out if cur == va else None

    def describe(op):
        if op.startswith("0x"):
            v = int(op, 16)
            s = cstr(game, v) if v >= game.image_base else None
            return s if s is not None else op
        return op

    sites = []
    for o, tl in thunks.items():
        for t in tl:
            for i in range(len(gblob) - 5):
                if gblob[i] == 0xE8:
                    rel = struct.unpack_from("<i", gblob, i + 1)[0]
                    if gv + i + 5 + rel == t:
                        sites.append((o, gv + i, t))
    sites.sort()

    census = []
    for o, va, _t in sites:
        best = None
        for p in range(va - 120, va):
            seq = decoded_seq(p, va)
            if seq is not None and (best is None or p < best[0]):
                best = (p, seq)
        seq = best[1]
        # 只保留 call 之后、最后一个控制转移之后的直路段，避免跨越 ret/branch 跟踪常量
        seg = 0
        for k, (_c, m, _a) in enumerate(seq):
            if m in ("call", "ret", "jmp") or (m.startswith("j") and m != "jmp"):
                seg = k + 1
        seq = seq[seg:]
        consts = {}
        for _c, m, a in seq:
            if m == "xor" and ", " in a and a.split(", ")[0] == a.split(", ")[1]:
                consts[a.split(", ")[0]] = 0
            elif m == "mov" and ", " in a and a.split(", ")[1].startswith("0x"):
                consts[a.split(", ")[0]] = int(a.split(", ")[1], 16)
        pushes = []
        for cur, m, a in reversed(seq):
            if m == "push":
                pushes.append(a)
            elif m in ("call", "ret", "jmp") or (m.startswith("j") and m != "jmp"):
                break
        pushes.reverse()
        n = ARITY[o]
        check(len(pushes) >= n, "0x%x push 数 ≥ %d" % (va, n))
        args = pushes[-n:]
        flags_op = args[n - 3] if o != 584 else args[0]
        if flags_op.startswith("0x"):
            flags = int(flags_op, 16)
        else:
            flags = consts.get(flags_op, flags_op)
        key = describe(args[-1])
        name = describe(args[-2]) if n >= 3 else "—"
        census.append((o, va, flags, key, name))
        emit("  #%-3d call RVA=0x%-7x flags=%-9s key=%-32r name=%r"
             % (o, va, ("0x%x" % flags) if isinstance(flags, int) else flags + "(未定)",
                key, name))
    emit()

    for o in sorted(SITE_COUNT):
        cnt = sum(1 for c in census if c[0] == o)
        check(cnt == SITE_COUNT[o], "Storm#%d 调用点 %d 处" % (o, SITE_COUNT[o]))
    emit()

    const_flags = set(c[2] for c in census if isinstance(c[2], int))
    emit("## 常量 flags 集合（符号位跳过）")
    emit("  %s" % ", ".join("0x%x" % f for f in sorted(const_flags)))
    check(const_flags <= {0, 2, 0x80, 0x82}, "常量 flags ⊆ {0,2,0x80,0x82}")
    check(not any(f & 0x8 for f in const_flags), "无常量含 bit3(0x8)")
    check(not any(f & 0x10 for f in const_flags), "无常量含 bit4(0x10)")
    prefs = [c for c in census if c[0] == 423]
    check(all(c[2] == 0 for c in prefs), "所有 #423 常量 flags=0（含 Prefs）")
    emit()

    emit("## 钉死调用点")
    for o, va, flags, key, name in PINNED:
        hit = [c for c in census if c[0] == o and c[1] == va]
        ok = bool(hit) and hit[0][2] == flags and hit[0][3] == key and hit[0][4] == name
        check(ok, "0x%x ord=%d flags=0x%x key=%r name=%r" % (va, o, flags, key, name))
        emit("  0x%-7x #%-3d flags=0x%-3x key=%-12r name=%r"
             % (va, o, flags, key, name))
    emit()

    # ---------- 负证据 ----------
    emit("## 负证据：安装根字符串与 303/304 导入面")
    for name, pe in (("Game.dll", game), ("Storm.dll", storm), ("War3.exe", war3)):
        emit("  %-9s InstallPath=%d GamePath=%d Warcraft III=%d"
             % (name, pe.data.count(b"InstallPath"), pe.data.count(b"GamePath"),
                pe.data.count(b"Warcraft III")))
    check(game.data.count(b"InstallPath") == 0 and game.data.count(b"GamePath") == 0,
          "Game.dll 不含 InstallPath/GamePath")
    check(storm.data.count(b"InstallPath") == 0 and storm.data.count(b"GamePath") == 0,
          "Storm.dll 不含 InstallPath/GamePath")
    check(war3.data.count(b"InstallPath") >= 1 and war3.data.count(b"GamePath") >= 1,
          "War3.exe 含 InstallPath/GamePath")

    def import_ords(pe):
        out = set()
        for dll, items in pe.imports():
            if dll == "Storm.dll":
                out |= set(k for kind, k, _ in items if kind == "ord")
        return out

    gords, words = import_ords(game), import_ords(war3)
    check(303 not in gords and 304 not in gords, "Game.dll 不按序号导入 303/304")
    check(303 not in words and 304 not in words, "War3.exe 不按序号导入 303/304")
    check({421, 422, 423, 424, 425, 426, 428, 584} <= gords, "Game.dll 导入全部八个包装")
    check({421, 425} <= words, "War3.exe 导入 421/425")
    emit()

    emit("## 未闭合：MPQ 266/293 覆盖优先级")
    emit("  * 需共享 REA 桥（job-e38-mpq-priority.json）；本窗口桥冷，未提交、未冷启动。")
    emit("  * 本附件不含 MPQ 优先级任何结论。")
    emit()

    failed = [m for ok, m in CHECKS if not ok]
    emit("## 断言汇总：%d 项，失败 %d 项" % (len(CHECKS), len(failed)))
    for m in failed:
        emit("  [FAIL] %s" % m)

    text = "\n".join(lines) + "\n"
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text, encoding="utf-8")
    print("已写: %s" % OUT)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
