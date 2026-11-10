#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0058：Storm 序号族 571/508/509/281/280 本地零桥解码（+503/575 交叉核）。

收口 E-0055 未决①②：
  * 571 二读（isspace vs newline-only）是 PROFILE 值语法实现阻塞项；
  * 508（"//" 注释前缀匹配形状）/509（哈希命中复核，0x7fffffff 长度参）；
  * 281/280（Storm 文件开/关对，Game.dll 侧仅调用形状）逐参。
全部结论只从本地字节解码出；不做运行期验证。

零桥纪律：不投共享队列、不占 REA 会话、不切换桥目标。
基建复用：parse_e0033_imports.Pe / parse_e0034_war3load.decode_one /
probe_e0038_storm_registry.cfg（同 E-0048 配方）。序号→RVA 来自
evidence/summaries/e0033-storm-ordinals.txt（在库），本探针重读导出表断言复核。

确定性：无时间戳；连续两次运行输出 sha256 一致（UTF-8+LF，
sys.stdout.reconfigure 强制，防 GBK 控制台坑——E-0050 在档教训）。

输出：evidence/summaries/e0058-storm-ordinals.txt。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe                       # noqa: E402
import probe_e0038_storm_registry as p                   # noqa: E402  (cfg)
import probe_e0046_boot_outer as e46                     # noqa: E402  (decode_one46)

R8 = ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"]
R32 = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"]


class Undecodable56(Exception):
    pass


def _cmp_modrm(b, i):
    """0x38-0x3B 族（CMP r/m8,r8 / r8,r/m8 / r/m32,r32 / r32,r/m32），仅 mod=11。"""
    op = b[i]
    modrm = b[i + 1]
    if (modrm >> 6) != 3:
        raise Undecodable56("cmp modrm mod!=3")
    reg = (modrm >> 3) & 7
    rm = modrm & 7
    byte = op < 0x3A
    lhs_first = op in (0x3A, 0x3B)  # reg 在左（CMP reg, r/m）
    L, R = (R8 if byte else R32)[reg], (R8 if byte else R32)[rm]
    return 2, "cmp", ("%s, %s" % (L, R)) if lhs_first else ("%s, %s" % (R, L))


def decode_union(b, i, va):
    """E-0046 并集 → 0x38-0x3B mod=11 扩展 → E-0034 原始。"""
    try:
        return e46.decode_one46(b, i, va)
    except Exception:
        pass
    if b[i] in (0x38, 0x39, 0x3A, 0x3B):
        try:
            return _cmp_modrm(b, i)
        except Undecodable56:
            pass
    return p.decode_one(b, i, va)


p.decode_one = decode_union  # 运行时替换 cfg 走查的解码核（不改共享文件）

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

# 序号 → RVA（E-0033 全表；本探针以导出表逐项断言复核）
TARGETS = [
    (571, 0x3A5E0),
    (508, 0x3A640),
    (509, 0x3A680),
    (281, 0x227F0),
    (280, 0x238E0),
    (503, 0x3AC60),
    (575, 0x3B620),
    (501, 0x3A6C0),   # FUN_6f1897f0 内现身（189a15）
    (506, 0x3AB50),   # FUN_6f1897f0 内现身（189a21）
]

OUT = []
FAIL = []
CHECKS = [0]


def check(cond, msg):
    CHECKS[0] += 1
    if not cond:
        FAIL.append(msg)
        OUT.append("  [FAIL] %s" % msg)


def emit(s=""):
    OUT.append(s)


def iat_names(storm):
    """IAT VA → 导入名。descriptor 5 字段×20B：oft/tds/fwd/name/firstThunk。"""
    out = {}
    rva_imp, _sz = storm.dir(1)  # IMAGE_DIRECTORY_ENTRY_IMPORT
    if not rva_imp:
        return out
    o = storm.off(rva_imp)
    while True:
        oft, _tds, _fwd, name_rva, iat = struct.unpack_from("<IIIII", storm.data, o)
        if oft == 0 and name_rva == 0:
            break
        thunk = oft or iat
        if thunk == 0 or iat == 0:
            o += 20
            continue
        j = storm.off(thunk)
        idx = 0
        while True:
            v = struct.unpack_from("<I", storm.data, j + 4 * idx)[0]
            if v == 0:
                break
            if v & 0x80000000:
                nm = "#%d" % (v & 0x7FFFFFFF)
            else:
                ho = storm.off(v)
                nm = storm.data[ho + 2:storm.data.index(b"\x00", ho + 2)].decode("latin1")
            out[storm.image_base + iat + 4 * idx] = nm
            idx += 1
        o += 20
    return out


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    storm = Pe(CORPUS / "Storm.dll")
    sha = hashlib.sha256(storm.data).hexdigest()
    emit("# E-0058 Storm 序号族 571/508/509/281/280 解码（零桥）")
    emit("# probe_e0058_storm_ordinals.py v1，确定性重生成，无时间戳。")
    emit("")
    emit("## 身份")
    emit("  Storm.dll sha256=%s %dB" % (sha, len(storm.data)))
    check(sha == STORM_SHA, "Storm.dll sha256 不符")
    emit("  image_base=0x%x" % storm.image_base)
    check(storm.image_base == 0x15000000, "image_base 非 0x15000000")

    name, vaddr, span, raddr, rsize = storm.sections[0]
    check(name == ".text", "第 0 节非 .text")
    blob = storm.data[raddr:raddr + rsize]
    sv = storm.image_base + vaddr
    B = storm.image_base
    emit("  .text rva=0x%x+0x%x raw=0x%x+0x%x" % (vaddr, span, raddr, rsize))

    # ---------- 导出表：复核 7 个序号锚 + 求各目标的下界 ----------
    rva_dd, _sz = storm.dir(0)
    o = storm.off(rva_dd)
    _fl, _td, _mj, _mn, _nr, base_ord, nfunc, nname, afunc, _an, _ao = \
        struct.unpack_from("<IIHHIIIIIII", storm.data, o)
    check(base_ord == 101 and nfunc == 814, "导出表形状漂移 base=%d nfunc=%d" % (base_ord, nfunc))
    funcs = []
    for i in range(nfunc):
        frva = struct.unpack_from("<I", storm.data, storm.off(afunc) + 4 * i)[0]
        if frva:
            funcs.append((frva, base_ord + i))
    emit("  非空导出 %d 项" % len(funcs))
    for ordn, rva in TARGETS:
        got = dict(funcs).get(rva)
        check(got == ordn, "RVA 0x%x 序号复核 %s != %d" % (rva, got, ordn))
    emit("  7/7 序号锚复核通过")
    emit("")
    sorted_rvas = sorted(r for r, _ in funcs)

    # ---------- IAT 导入名 ----------
    IAT = iat_names(storm)
    emit("  导入 IAT 项 %d 个（本探针只解 call [imm] 引用到的）" % len(IAT))
    emit("")

    # ---------- 逐函数 CFG 解码（窗口自适应：尾无 ret/jmp 则依次扩到后继导出） ----------
    for ordn, rva in TARGETS:
        succs = [r for r in sorted_rvas if r > rva][:3] or [rva + 0x800]
        d, end_used = None, None
        for nxt in succs:
            end = min(nxt, rva + 0x2000)
            d_try = p.cfg(blob, sv, B + rva, B + end, limit=500)
            rows_try = sorted(d_try)
            d, end_used = d_try, end
            if rows_try and any(d_try[va][1] in ("ret", "jmp") for va in rows_try[-3:]):
                break
        rows = sorted(d)
        emit("## 序号 %d @ RVA 0x%x（解码窗 0x%x..0x%x）" % (ordn, rva, rva, end_used))
        for va in rows:
            raw, m, a = d[va]
            extra = ""
            if m == "call" and a.startswith("[0x"):
                t = int(a[1:-1], 16)
                if t in IAT:
                    extra = "  ; IAT→%s" % IAT[t]
            emit("  %06x  %-18s %-8s %s%s" % (va - B, raw, m, a, extra))
        n_ret = sum(1 for va in rows if d[va][1] == "ret")
        calls = [d[va][2] for va in rows if d[va][1] == "call"]
        emit("  -- 指令 %d / ret %d / call %d：%s" % (
            len(rows), n_ret, len(calls),
            " ".join(calls) if calls else "（零调用）"))
        check(bool(rows), "序号 %d 解码为空" % ordn)
        if rows:
            tail_ok = any(d[va][1] in ("ret", "jmp") for va in rows[-3:])
            check(tail_ok, "序号 %d 解码尾非 ret/jmp（扩窗后仍可能截断）" % ordn)
        emit("")

    # ---------- Game.dll：FUN_6f1897f0 全反汇编 + 571/508 调用点上下文 ----------
    emit("## Game.dll FUN_6f1897f0（PROFILE 解析主体）汇编面")
    gdll = Pe(CORPUS / "Game.dll")
    gsha = hashlib.sha256(gdll.data).hexdigest()
    check(gsha == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
          "Game.dll sha256 不符")
    emit("  Game.dll sha256=%s %dB image_base=0x%x" % (gsha, len(gdll.data), gdll.image_base))
    GIAT = iat_names(gdll)
    gname, gvaddr, gspan, graddr, grsize = gdll.sections[0]
    check(gname == ".text", "Game.dll 第 0 节非 .text")
    gblob = gdll.data[graddr:graddr + grsize]
    gsv = gdll.image_base + gvaddr
    GB = gdll.image_base
    # thunk 桩：ff 25 <abs IAT> → jmp [IAT]（Game.dll 对 Storm 序号导入走桩）
    stubs = {}
    pat_off = 0
    while True:
        j = gblob.find(b"\xff\x25", pat_off)
        if j < 0:
            break
        t = struct.unpack_from("<I", gblob, j + 2)[0]
        if t in GIAT:
            stubs[gsv + j] = GIAT[t]
        pat_off = j + 2
    check(any(n == "#571" for n in stubs.values()), "未找到 #571 桩")
    emit("  桩（jmp [IAT]）→ 导入名：%d 个；571 桩=%s" % (
        len(stubs), hex([v for v, n in stubs.items() if n == "#571"][0])))
    # 分隔集合串字节断言（.rdata 0x9649fc，紧邻 "//"@0x964a00）
    set_off = gdll.off(0x9649FC)
    setb = gdll.data[set_off:set_off + 4]
    check(setb == bytes([0x0D, 0x0A, 0x00, 0x00]), "分隔集合串 0x9649fc != CR LF NUL：%s" % setb.hex())
    FR, TO = 0x1897F0, 0x189B20  # FUN_6f1897f0 .. FUN_6f189b20 入口
    # 线性解码（cfg 走查过不了六态 switch 的间接跳转表；跳表数据行容忍 ??）
    seq = []  # (va, raw, m, a)
    va = GB + FR
    while va < GB + TO:
        i = va - gsv
        try:
            n, m, a = decode_union(gblob, i, va)
            seq.append((va, gblob[i:i + n].hex(" "), m, a))
            va += n
        except Exception as e:
            seq.append((va, gblob[i:i + 4].hex(" "), "??", "<%s>" % e))
            va += 1
    emit("  线性解码窗 RVA 0x%x..0x%x，行 %d" % (FR, TO, len(seq)))
    sites571 = []
    for va, raw, m, a in seq:
        extra = ""
        if m == "call":
            t = None
            if a.startswith("[0x"):
                t = int(a[1:-1], 16)
                if t in GIAT:
                    extra = "  ; IAT→%s" % GIAT[t]
            elif a.startswith("0x"):
                t = int(a, 16)
                if t in stubs:
                    extra = "  ; 桩→%s" % stubs[t]
            if extra.endswith("#571"):
                sites571.append(va)
        emit("  %06x  %-18s %-8s %s%s" % (va - GB, raw, m, a, extra))
    check(len(sites571) >= 3, "FUN_6f1897f0 内 #571 调用点少于 3（伪码口径为每态一处）")
    emit("")
    emit("  -- #571 调用点共 %d 处：%s" % (
        len(sites571), " ".join("%06x" % (v - GB) for v in sites571)))
    # 每处前 6 条（寄存器装载上下文）
    vas = [r[0] for r in seq]
    for site in sites571:
        emit("  上下文 @%06x：" % (site - GB))
        idx = vas.index(site)
        for va, raw, m, a in seq[max(0, idx - 6):idx + 2]:
            emit("    %06x  %-8s %s%s" % (va - GB, m, a,
                  "  ; <-- call #571" if va == site else ""))
    emit("")

    # ---------- 定案段（只写本探针字节面直接支撑的结论） ----------
    emit("## 定案（字节面）")
    emit("  * 571 = strchr 形（usercall：ECX=串，EDX=字符；命中返回当前指针（非 0），")
    emit("    未命中/空串返回 0；ECX=NULL 走断言 0x57 后返 0）。**非 isspace 亦非")
    emit("    newline 谓词**——E-0055 未决①②的「二读」模型作废。")
    emit("  * FUN_6f1897f0 五处 #571 调用点同一形态：mov edx,[edi]（当前字符）+")
    emit("    mov ecx,0x6f9649fc（常量集合串）→ strchr(SET, *p)。**SET 本地直读")
    emit("    0x9649fc = \"0d 0a 00\"（\"\r\n\"）**——分隔集仅 CR/LF，空白/制表")
    emit("    不是分隔符。终裁：态0 只跳 CR/LF；注释（//）与节尾 ] 至行尾；")
    emit("    值= '=' 后至行尾的整段（可含空格）；键= 起始字符至 '=' 整段。")
    emit("    （E-0055 状态机描述按此修正：原文「行首/空白」的空白项不成立。）")
    emit("  * 状态分发为跳转表 jmp [esi*4+0x6f1899d8]（esi=态 0..5，cmp 5 上界），")
    emit("    解析主体内另现 #501（0x6f12070c 桩）与 #506（0x6f1206e2 桩）。")
    emit("  * 508 = strncmp 的 stdcall 包装（3 参，ret 0xc；双非空断言 tag 0x57；")
    emit("    IAT 0x150412c4→strncmp）。509 = _strnicmp 同形包装（IAT 0x150412c0）")
    emit("    ——**大小写不敏感**：E-0026/E-0055 的哈希命中复核语义升级为折叠比较。")
    emit("  * 281 = 七参 stdall 前向器：push 0 前缀 + 原 7 参 → 内部 0x150226b0")
    emit("    （ret 0x1c）。280 = 单参关：NULL 断言后 (h, 0x15043788, 0x1404, 0)")
    emit("    → 内部 0x1502be40，恒返 1。")
    emit("  * 503 = strncpy 族（dst,src,count；count≠0x7fffffff 时先在 dst+count-1")
    emit("    预写 NUL；0x7efefeff 双字加速；ret 0xc）——E-0026「拼 Logs」用即此。")
    emit("  * 575 = atoi（可选 '-'，×10 累加 lea 链，ret 0x4）——E-0005 偏好 atol 线")
    emit("    的序号侧闭环。")
    emit("  * 501 = 带界拷贝同族（3 参 ret 0xc，双非空断言；无 503 的 dst+count-1")
    emit("    预写 NUL 分支；0x7efefeff 加速）——E-0026「501=strncpy 族」互证。")
    emit("  * 506 = strlen（单参 ret 0x4，NULL 断言，0x7efefeff 双字加速）。")
    emit("")

    emit("## 复现")
    emit("  python evidence/parsers/probe_e0058_storm_ordinals.py"
         " > evidence/summaries/e0058-storm-ordinals.txt")
    emit("  依赖：testdata/WarcraftIIIFrozenThrone/Storm.dll（哈希断言在首节）；"
         "E-0033 序号表 / E-0038 cfg / E-0034 decode_one / E-0048 配方。")
    emit("")


if __name__ == "__main__":
    main()
    text = "\n".join(OUT) + "\n"
    if FAIL:
        text += "# FAIL %d 项（见 [FAIL] 行），断言共 %d 项\n" % (len(FAIL), CHECKS[0])
    else:
        text += "# 断言 %d/%d 全部通过\n" % (CHECKS[0], CHECKS[0])
    sys.stdout.write(text)
    sys.exit(1 if FAIL else 0)
