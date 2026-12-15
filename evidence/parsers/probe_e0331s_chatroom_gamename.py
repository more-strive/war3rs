# probe_e0331s_chatroom_gamename.py v1 -- 屏 11 GameChatroom 局名行取证（GAMENAME-EV，纯取证）：
#   CGameChatroom slot55（FUN_6f2bcd60）尾步 GameNameLabel/GameNameValue 截断写调用形 ＋
#   FUN_6f2a2540 退位环字节序 ＋ UTF-8 步进原语 FUN_6f050150/160/190 语义（勘正旧「先退一字节」读法）＋
#   创局名字节链（LMCreate/LMLoad case0、FUN_6f090b00、Storm 跳板/IAT）＋ 语料
#   （GameChatroom.fdf／StandardTemplates.fdf／GlobalStrings.fdf）。
#   静态字节校验＋语料解析（零桥 capstone、零启动/attach War3.exe、确定性输出）。
# 覆盖：
#   A: 目标身份＋slot55 尾步窗 0x6f2bd145..0x6f2bd218 指令钉（取宽/测宽/截断/写回）＋栈参序
#   B: FUN_6f2a2540 截断支与退位环 0x6f2a260c..0x6f2a266e 指令钉
#   C: FUN_6f050150/160/190 指令钉＋步进语义机械向量（前进/后退/退位环）
#   D: 创局名字节链指令钉（LMCreate case0／LMLoad case0／FUN_6f090b00／Storm 跳板 IAT→序号）
#   E: 语料（三档 FDF sha256＋GameChatroom 两帧字段＋两模板字段＋GlobalStrings 两键）
#   F: 机械向量（创局名字节链＋截断省略体对原始字节局名的适配读法）
# 依赖：capstone（系统 site-packages；缺失时自动加 <仓库>/.local/pylib）；
#       PE/Dis/Report 复用 probe_e0325e_chatroom_textarea；MPQ 走 probe_e0167_fdf_panels.Archive
#       ＋probe_e0334 的 explode 表区与 read_any。
# 用法：
#   python -I evidence/parsers/probe_e0331s_chatroom_gamename.py <Game.dll> [--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>] [--write|--check]
#   缺省只打印 PASS/FAIL/sha256；--write 全 PASS 时写 evidence/summaries/e0331s-chatroom-gamename.txt；
#   --check 与既有摘要逐字节比对。MPQ 缺席时语料节 SKIP。
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
if HERE not in sys.path:
    sys.path.insert(0, HERE)

try:
    import capstone  # noqa: F401
except ModuleNotFoundError:  # 与 e0334 同法：附加包目录
    sys.path.insert(0, os.path.normpath(os.path.join(HERE, "..", "..", ".local", "pylib")))
    import capstone  # noqa: F401

import probe_e0325e_chatroom_textarea as P  # noqa: E402  （PE / Dis / Report 复用）

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
MPQ_PATCH_SHA256 = "873825f51ea7213e6a62a40f52967036d6f980411d1f7d76172febe12723b53f"   # E-0130 有效源基线
MPQ_LOCAL_SHA256 = "973f32a69d4f4587eb386b85cf4a672be2e86e78e06307a4023b9d695094f86e"
FDF_CHATROOM_SHA256 = "7e804da84514766625f0f36898dedf21e30ed899a793907a208d3e465521a3fd"  # 3520 B（War3xLocal）
FDF_STD_SHA256 = "5abcba7ab502e5bb5f703eb6e6428aa557f675a4e626049b56fbf256c0c3d73a"    # 42243 B（War3xLocal）
FDF_GS_PATCH_SHA256 = "8f15e34c8b05a915daa4c3f55c5e00b5eaae6f5a792992a88056ab09bd9552d7"  # 69972 B（War3Patch）
FDF_GS_LOCAL_SHA256 = "02fe06be5ef5ea5f5f524988c0ecef5e223b837d01fbc5466f79db01acca2700"  # 66041 B（War3xLocal）
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0331s-chatroom-gamename.txt"))

# 地址锚
VA_SLOT55 = 0x6F2BCD60
VA_FIT = 0x6F2A2540
S_LABEL = 0x6F983260
S_VALUE = 0x6F983270
S_EMPTY = 0x6F950D90
S_GAMENAME = 0x6F984F94
S_ELLIPSIS = 0x6F974F6C
# Storm 跳板 → IAT 槽 → 序号（E-0331 增补 MENU-EV3 §R4 四钉同源；序号由本探针导入表复核）
THUNKS = [
    (0x6F120634, 0x6F94E680, 501, "#501"),
    (0x6F12063A, 0x6F94E684, 503, "#503"),
    (0x6F1205D4, 0x6F94E5C4, 578, "#578"),
    (0x6F1206E2, 0x6F94E750, 506, "#506"),
]
S_GNAME_TAB_A = 0x6FBB9CD4
S_GNAME_TAB_B = 0x6FBB9CAC


# ---------------------------------------------------------------- 指令钉小工具
def pin(rep, dis, va, mn, ops, what):
    try:
        i = dis.at(va, 16)
        got = "%s %s" % (i.mnemonic, i.op_str.strip())
        ok = (i.address == va and i.mnemonic == mn and i.op_str.strip() == ops)
    except Exception as exc:  # noqa: BLE001
        got, ok = "EXC %r" % (exc,), False
    rep.check(ok, "%s @0x%08x" % (what, va), got if ok else "got=%r want=%r" % (got, "%s %s" % (mn, ops)))


def insns(dis, lo, hi):
    return [(i.address, i.mnemonic, i.op_str.strip()) for i in dis.range(lo, hi)]


def pe_import_ordinals(pe):
    """解析 PE 导入表 → {iat_va: (dll, ordinal_or_name)}。"""
    d = pe.raw
    e = struct.unpack_from("<I", d, 0x3C)[0]
    opt = e + 24
    dd = opt + 96
    imp_rva, _ = struct.unpack_from("<II", d, dd + 8)
    out = {}
    o = pe.off(pe.base + imp_rva)
    while True:
        ilt, _ts, _fc, name_rva, iat = struct.unpack_from("<IIIII", d, o)
        if ilt == 0 and iat == 0:
            break
        dll = d[pe.off(pe.base + name_rva):].split(b"\0", 1)[0].decode("latin1")
        k = 0
        while True:
            ent = struct.unpack_from("<I", d, pe.off(pe.base + ilt) + 4 * k)[0]
            if ent == 0:
                break
            if ent & 0x80000000:
                out[pe.base + iat + 4 * k] = (dll, ent & 0xFFFF)
            else:
                nm = d[pe.off(pe.base + ent) + 2:].split(b"\0", 1)[0].decode("latin1")
                out[pe.base + iat + 4 * k] = (dll, nm)
            k += 1
        o += 20
    return out


# ---------------------------------------------------------------- 机械模型
def step160(s, idx, step):
    """FUN_6f050160(str, idx, step)：idx<=0 原样返；str[idx]==0 或非续字节即停（返 idx）；
    续字节才 idx+=step，idx<=0 止。`s`＝含结尾 NUL 的缓冲（与真体字节序同）。"""
    if idx <= 0:
        return idx
    while True:
        if idx >= len(s) or s[idx] == 0:
            break
        if (s[idx] & 0xC0) != 0x80:
            break
        idx += step
        if idx <= 0:
            break
    return idx


def step150(s, idx):
    """FUN_6f050150(str, idx)＝`push 1; inc edx; call FUN_6f050160`：先 +1 再前跳续字节（下一码点首字节）。"""
    return step160(s, idx + 1, 1)


def retreat(prefix, rounds=3):
    """FUN_6f2a2540 截断支退位环（0x6f2a262d..0x6f2a264c）机械模型：至多 rounds 轮。"""
    buf = bytearray(prefix + b"\x00")
    esi = len(prefix) - 1
    if esi > 0:
        for _ in range(rounds):
            esi = step160(buf, esi, -1)
            buf[esi] = 0
            esi -= 1
            if esi <= 0:
                break
    return bytes(buf[:buf.index(0)])


def storm_501(src, cap):
    """Storm!#501（E-0331 增补 MENU-EV3：dst[0] 起覆写＋NUL 收尾＋cap−1 截断）。"""
    return src[:cap - 1] if len(src) >= cap else src


def storm_578(fmt, arg, cap):
    """Storm!#578 有界格式化（%s 展开属 CRT 公有行为；之后 cap−1）。"""
    return storm_501(fmt.replace(b"%s", arg), cap)


def frame_block(text, head):
    s = text.find(head)
    if s < 0:
        return ""
    depth = 0
    for off, ch in enumerate(text[s:]):
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return text[s:s + off + 1]
    return ""


# ---------------------------------------------------------------- A
def section_a(rep, pe, dis):
    rep.head("\n## A. 目标身份＋slot55 尾步窗（FUN_6f2bcd60）")
    rep.check(hashlib.sha256(pe.raw).hexdigest() == GAME_DLL_SHA256, "Game.dll sha256 对 E-0130 基线",
              GAME_DLL_SHA256[:16] + "…")
    for va, want in ((S_LABEL, "GameNameLabel"), (S_VALUE, "GameNameValue"), (S_EMPTY, ""),
                     (S_GAMENAME, "GAMENAME")):
        got = pe.cstr(va)
        rep.check(got == want, "串 0x%08x = %r" % (va, want), repr(got))
    pins = [
        (0x6F2BD145, "mov", "ecx, dword ptr [edi + 0x204]", "取 GameNameLabel(+0x204)"),
        (0x6F2BD153, "push", "0x80", "标签文本缓冲 cap 0x80"),
        (0x6F2BD159, "call", "0x6f0a99e0", "取标签运行期文本"),
        (0x6F2BD185, "call", "0x6f1206e2", "Storm!#506 strlen(标签文)"),
        (0x6F2BD19E, "call", "0x6f17fb90", "标签文本单行宽"),
        (0x6F2BD1A9, "add", "ecx, 0xb4", "标签帧对象 +0xb4"),
        (0x6F2BD1B1, "mov", "eax, dword ptr [eax + 0x18]", "标签帧 vt+0x18 宽 getter"),
        (0x6F2BD1B6, "fsub", "dword ptr [ebp - 0x3b0]", "max_w＝标签帧宽−标签文宽"),
        (0x6F2BD1BC, "mov", "ecx, dword ptr [edi + 0x208]", "取 GameNameValue(+0x208)"),
        (0x6F2BD1CD, "test", "ebx, ebx", "局名非空判"),
        (0x6F2BD1CF, "push", "0x20", "dst_cap 0x20"),
        (0x6F2BD1D1, "cmove", "esi, eax", "空支回落 \"\"@0x6f950d90"),
        (0x6F2BD204, "call", "0x6f2a2540", "截断省略体"),
        (0x6F2BD213, "call", "0x6f0aa130", "SetText(GameNameValue)"),
    ]
    for va, mn, ops, what in pins:
        pin(rep, dis, va, mn, ops, what)
    # 栈参序：FUN_6f2a2540(ecx=src, edx=font, ret 0x10: [ebp+8]=font_h, [+0xc]=max_w, [+0x10]=dst, [+0x14]=cap)
    seq = insns(dis, 0x6F2BD1CF, 0x6F2BD209)
    has = lambda a, m, o: (a, m, o) in seq
    rep.check(
        has(0x6F2BD1CF, "push", "0x20") and has(0x6F2BD1DD, "push", "eax")
        and has(0x6F2BD1EA, "fstp", "dword ptr [esp]") and has(0x6F2BD1FF, "movss", "dword ptr [esp], xmm0"),
        "栈参序 push cap(0x20)→push dst(ebp−0x24)→fstp font_h→movss max_w→call FUN_6f2a2540",
        "四站命中")
    seq0 = insns(dis, 0x6F2BD1C8, 0x6F2BD1D4)
    rep.check((0x6F2BD1C8, "mov", "eax, 0x6f950d90") in seq0 and has(0x6F2BD1D1, "cmove", "esi, eax"),
              "解码失败/空支：esi←空串 0x6f950d90（cmove）", "两站命中")


# ---------------------------------------------------------------- B
def section_b(rep, pe, dis):
    rep.head("\n## B. FUN_6f2a2540 截断支与退位环")
    pins = [
        (0x6F2A25C0, "mov", "edx, ebx", "测宽迭代起始 edx=src"),
        (0x6F2A25D8, "call", "0x6f17fa90", "整串测宽（得 fit_chars）"),
        (0x6F2A25F0, "mov", "edx, esi", "测宽环 edx=当前下标"),
        (0x6F2A25F2, "mov", "ecx, ebx", "测宽环 ecx=src"),
        (0x6F2A25F4, "call", "0x6f050150", "前进一码点"),
        (0x6F2A25F9, "mov", "esi, eax", "esi=新下标"),
        (0x6F2A25FB, "dec", "edi", "计数递减"),
        (0x6F2A25FC, "jne", "0x6f2a25f0", "循环 fit_chars 次"),
        (0x6F2A260C, "cmp", "dword ptr [ebp - 0x208], esi", "stripped_len 对 fit_bytes"),
        (0x6F2A2612, "jle", "0x6f2a2671", "放得下→原样拷贝支（不拼省略号）"),
        (0x6F2A2614, "mov", "eax, dword ptr [ebp + 0x14]", "取 dst_cap"),
        (0x6F2A2617, "cmp", "esi, eax", "fit_bytes 对 dst_cap"),
        (0x6F2A261B, "lea", "esi, [eax - 1]", "钳 dst_cap−1"),
        (0x6F2A2621, "call", "0x6f771a66", "memcpy(dst, src, esi)"),
        (0x6F2A2626, "mov", "byte ptr [edi + esi], 0", "memcpy 后 NUL"),
        (0x6F2A262D, "dec", "esi", "退位环前 dec esi"),
        (0x6F2A262E, "test", "esi, esi", "esi<=0 早停"),
        (0x6F2A2630, "jle", "0x6f2a264e", "早停支"),
        (0x6F2A2634, "mov", "edx, esi", "FUN_6f050190 实参 idx=esi"),
        (0x6F2A2636, "mov", "ecx, edi", "FUN_6f050190 实参 str=dst"),
        (0x6F2A2638, "call", "0x6f050190", "后退到码点首字节"),
        (0x6F2A263D, "mov", "esi, eax", "esi=返回下标"),
        (0x6F2A263F, "mov", "byte ptr [edi + esi], 0", "dst[esi]=0"),
        (0x6F2A2643, "dec", "esi", "轮尾 dec esi"),
        (0x6F2A2644, "test", "esi, esi", "esi<=0 早停"),
        (0x6F2A2646, "jle", "0x6f2a264e", "早停支"),
        (0x6F2A2648, "inc", "ebx", "轮计数+1"),
        (0x6F2A2649, "cmp", "ebx, 3", "轮数上限 3"),
        (0x6F2A264C, "jl", "0x6f2a2634", "环回"),
        (0x6F2A264E, "push", "0x7fffffff", "strcat 第三参 −1 长"),
        (0x6F2A2653, "push", "0x6f974f6c", "\"...\" 像素串"),
        (0x6F2A2658, "push", "edi", "dst"),
        (0x6F2A2659, "call", "0x6f12063a", "Ordinal_503 追加 \"...\""),
        (0x6F2A266E, "ret", "0x10", "四栈参弹出"),
    ]
    for va, mn, ops, what in pins:
        pin(rep, dis, va, mn, ops, what)
    rep.check(pe.read(S_ELLIPSIS, 4) == b"...\x00", "省略号串 DAT_6f974f6c = \"...\"", repr(pe.read(S_ELLIPSIS, 4)))


# ---------------------------------------------------------------- C
def section_c(rep, pe, dis):
    rep.head("\n## C. UTF-8 步进原语 FUN_6f050150/160/190")
    pins = [
        (0x6F050150, "push", "1", "FUN_6f050150 push 1"),
        (0x6F050152, "inc", "edx", "FUN_6f050150 inc edx"),
        (0x6F050153, "call", "0x6f050160", "FUN_6f050150 调 160"),
        (0x6F050158, "ret", "", "FUN_6f050150 ret"),
        (0x6F050160, "push", "ebp", "FUN_6f050160 体首"),
        (0x6F050163, "test", "edx, edx", "idx<=0 支"),
        (0x6F050168, "mov", "esi, dword ptr [ebp + 8]", "step 实参"),
        (0x6F050170, "mov", "al, byte ptr [ecx + edx]", "首查 str[idx]"),
        (0x6F050173, "test", "al, al", "NUL 判"),
        (0x6F050175, "je", "0x6f050183", "NUL 即停"),
        (0x6F050177, "and", "al, 0xc0", "续字节判 and"),
        (0x6F050179, "cmp", "al, 0x80", "续字节判 cmp"),
        (0x6F05017B, "jne", "0x6f050183", "非续字节即停"),
        (0x6F05017D, "add", "edx, esi", "idx+=step"),
        (0x6F05017F, "test", "edx, edx", "idx>0 才续"),
        (0x6F050181, "jg", "0x6f050170", "环回"),
        (0x6F050183, "mov", "eax, edx", "返回 idx"),
        (0x6F050187, "ret", "4", "ret 4（弹 step 实参）"),
        (0x6F050190, "push", "-1", "FUN_6f050190 push −1"),
        (0x6F050192, "call", "0x6f050160", "FUN_6f050190 调 160"),
        (0x6F050197, "ret", "", "FUN_6f050190 ret"),
    ]
    for va, mn, ops, what in pins:
        pin(rep, dis, va, mn, ops, what)
    s = "中文abc".encode("utf-8") + b"\x00"  # 中(0..3) 文(3..6) a(6) b(7) c(8) NUL(9)
    # FUN_6f050150 = inc edx 后调 FUN_6f050160（step=+1）；真体 0x6f050163 先判 edx<=0 ⇒ 首调自 idx=0 得 1
    rep.check(step150(s, 0) == 3 and step150(s, 3) == 6 and step150(s, 6) == 7
              and step150(s, 7) == 8 and step150(s, 8) == 9 and step160(s, 8, -1) == 8,
              "前进（FUN_6f050150＝inc edx 后 step160(+1)）自 0→3→6→7→8→9(NUL) 每步一码点",
              "step150/160 模型")
    rep.check(step160(s, 2, -1) == 0 and step160(s, 5, -1) == 3 and step160(s, 1, -1) == 0,
              "后退：自 2→0／5→3／1→0（续字节退到码点首字节）", "step160 模型")
    rep.check(step160(s, 8, -1) == 8 and step160(s, 9, -1) == 9 and step160(s, 0, -1) == 0
              and step160(s, -1, -1) == -1,
              "后退：ASCII/NUL/0/负下标 原样返回（非续字节即停）", "step160 模型")
    rep.check(retreat(b"abcdefghijklmno") == b"abcdefghijkl",
              "退位环 ASCII：15 字节三轮各裁 1 码点 → 12", repr(retreat(b"abcdefghijklmno")))
    rep.check(retreat("中文测试".encode("utf-8")) == "中".encode("utf-8"),
              "退位环 3 字节字：中文测试 → 中", repr(retreat("中文测试".encode("utf-8"))))
    rep.check(retreat("当地局域网内的游戏 (".encode("utf-8")) == "当地局域网内的游".encode("utf-8"),
              "退位环 混排：「当地局域网内的游戏 (」(29B) 三轮 → 「当地局域网内的游」(24B)",
              repr(retreat("当地局域网内的游戏 (".encode("utf-8")).decode("utf-8")))


# ---------------------------------------------------------------- D
def section_d(rep, pe, dis):
    rep.head("\n## D. 创局名字节链（LMCreate/LMLoad case0＋FUN_6f090b00＋Storm 跳板）")
    # LMCreate Play 主路 FUN_6f2cd000（e0287:815 / e0325:25）与 LMLoad FUN_6f2cd2e0（e0287:815）
    for base, tag, edx_ops, dst_ops, add_off in (
            (0x6F2CD10C, "LMCreate case0", "edx, [ebp - 0x60]", "dst=ebp-0x40／arg=ebp-0x1280（玩家名）", 0x25),
            (0x6F2CD35C, "LMLoad case0", "edx, [ebp - 0x44]", "dst=ebp-0x24／arg=ebp-0x1244（玩家名）", 0x2B)):
        pin(rep, dis, base, "push", "0x20", "%s 模板查取 cap 0x20" % tag)
        pin(rep, dis, base + 2, "lea", edx_ops, "%s 查串 dst（%s）" % (tag, dst_ops))
        pin(rep, dis, base + 5, "mov", "ecx, 0x6f984f94", "%s 键 GAMENAME" % tag)
        pin(rep, dis, base + 10, "call", "0x6f090b00", "%s 按名取串（ecx=key, edx=dst, 栈=cap）" % tag)
        pin(rep, dis, base + 0x1D, "push", "0x20", "%s #578 size 0x20" % tag)
        pin(rep, dis, base + 0x20, "call", "0x6f1205d4", "%s Ordinal_578（模板格式化）" % tag)
        pin(rep, dis, base + add_off, "add", "esp, 0x10", "%s 调用方清栈 16B" % tag)
        seq = insns(dis, base, base + 0x2C)
        rep.check((base + 0x15, "push", "eax") in seq and (base + 0x19, "push", "eax") in seq
                  and (base + 0x1D, "push", "0x20") in seq and (base + 0x1F, "push", "eax") in seq,
                  "%s #578 栈参四连：push arg→push fmt→push 0x20→push dst" % tag, "四站命中")
    pins = [
        (0x6F090B00, "push", "ebp", "FUN_6f090b00 体首"),
        (0x6F090B04, "mov", "esi, ecx", "ecx=key"),
        (0x6F090B07, "mov", "edi, edx", "edx=dest"),
        (0x6F090B16, "cmp", "dword ptr [ebp + 8], 0", "cap==0 支"),
        (0x6F090B1C, "push", "esi", "A 表查 key"),
        (0x6F090B1D, "mov", "ecx, 0x6fbb9cd4", "A 表 0x6fbb9cd4"),
        (0x6F090B22, "mov", "byte ptr [edi], 0", "dest 先置空"),
        (0x6F090B25, "call", "0x6f06b030", "表 A 查找"),
        (0x6F090B2E, "cmp", "dword ptr [eax + 0x1c], 0", "entry+0x1c 串非空判"),
        (0x6F090B32, "jne", "0x6f090b3f", "命中→取串"),
        (0x6F090B34, "push", "esi", "B 表查 key"),
        (0x6F090B35, "mov", "ecx, 0x6fbb9cac", "B 表 0x6fbb9cac"),
        (0x6F090B3A, "call", "0x6f06b030", "表 B 查找"),
        (0x6F090B43, "mov", "eax, dword ptr [eax + 0x1c]", "取 entry+0x1c 串首址"),
        (0x6F090B4A, "push", "dword ptr [ebp + 8]", "cap 入栈（第三实参）"),
        (0x6F090B4D, "push", "eax", "str 入栈"),
        (0x6F090B4E, "push", "edi", "dest 入栈"),
        (0x6F090B4F, "call", "0x6f120634", "Ordinal_501(dest, str, cap)"),
        (0x6F090B5C, "ret", "4", "ret 4（弹 cap 实参）"),
    ]
    for va, mn, ops, what in pins:
        pin(rep, dis, va, mn, ops, what)
    rep.check(pe.cstr(S_GAMENAME) == "GAMENAME", "串 0x6f984f94 = 'GAMENAME'", repr(pe.cstr(S_GAMENAME)))
    # Storm 跳板 → IAT 槽 → 导入序号
    ords = pe_import_ordinals(pe)
    for thunk, iat, want, tag in THUNKS:
        try:
            i = dis.at(thunk, 16)
            got = "%s %s" % (i.mnemonic, i.op_str.strip())
            ok = i.mnemonic == "jmp" and i.op_str.strip() == "dword ptr [0x%x]" % iat
        except Exception as exc:  # noqa: BLE001
            got, ok = "EXC %r" % (exc,), False
        rep.check(ok, "跳板 0x%08x → IAT 0x%08x（%s）" % (thunk, iat, tag), got)
        dll, val = ords.get(iat, ("?", None))
        rep.check(dll.lower() == "storm.dll" and val == want,
                  "IAT 0x%08x → %s Ordinal %s" % (iat, dll, want), "%s:%r" % (dll, val))


# ---------------------------------------------------------------- E
def section_e(rep, opts):
    rep.head("\n## E. 语料（三档 FDF：GameChatroom／StandardTemplates／GlobalStrings）")
    if not opts.get("mpq") or not opts.get("mpq2"):
        rep.skip("MPQ 实参缺席（--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>），语料节整节跳过")
        return
    import probe_e0334_menu_text_fonts_emu as E
    from probe_e0167_fdf_panels import Archive
    tb = E.load_explode_tables()
    patch, local = opts["mpq"], opts["mpq2"]
    rep.check(hashlib.sha256(open(patch, "rb").read()).hexdigest() == MPQ_PATCH_SHA256,
              "War3Patch.mpq sha256 对 E-0130 基线", MPQ_PATCH_SHA256[:16] + "…")
    rep.check(hashlib.sha256(open(local, "rb").read()).hexdigest() == MPQ_LOCAL_SHA256,
              "War3xLocal.mpq sha256 对 E-0130 基线", MPQ_LOCAL_SHA256[:16] + "…")
    aP, aL = Archive(patch), Archive(local)
    chat, st_c = E.read_any(aL, r"UI\FrameDef\Glue\GameChatroom.fdf", tb)
    rep.check(chat is not None and st_c == "explode" and len(chat) == 3520
              and hashlib.sha256(chat).hexdigest() == FDF_CHATROOM_SHA256,
              "GameChatroom.fdf：War3xLocal explode 3520 B sha 7e804d…1a3fd",
              "%s %dB %s" % (st_c, len(chat or b""), hashlib.sha256(chat or b"").hexdigest()[:16]))
    rep.check(E.read_any(aP, r"UI\FrameDef\Glue\GameChatroom.fdf", tb)[1] == "absent",
              "War3Patch 无 GameChatroom.fdf（生效档唯一）", "absent")
    std, st_s = E.read_any(aL, r"UI\FrameDef\Glue\StandardTemplates.fdf", tb)
    rep.check(std is not None and st_s == "explode" and len(std) == 42243
              and hashlib.sha256(std).hexdigest() == FDF_STD_SHA256,
              "StandardTemplates.fdf：War3xLocal explode 42243 B sha 5abcba…3d73a",
              "%s %dB" % (st_s, len(std or b"")))
    gsP, st_gp = E.read_any(aP, r"UI\FrameDef\GlobalStrings.fdf", tb)
    gsL, st_gl = E.read_any(aL, r"UI\FrameDef\GlobalStrings.fdf", tb)
    rep.check(gsP is not None and st_gp == "zlib" and len(gsP) == 69972
              and hashlib.sha256(gsP).hexdigest() == FDF_GS_PATCH_SHA256,
              "GlobalStrings.fdf：War3Patch zlib 69972 B sha 8f15e3…9552d7（生效档，后档胜）",
              "%s %dB" % (st_gp, len(gsP or b"")))
    rep.check(gsL is not None and st_gl == "explode" and len(gsL) == 66041
              and hashlib.sha256(gsL).hexdigest() == FDF_GS_LOCAL_SHA256,
              "GlobalStrings.fdf：War3xLocal explode 66041 B sha 02fe06…a2700（被后档覆盖）",
              "%s %dB" % (st_gl, len(gsL or b"")))
    txt = (chat or b"").decode("utf-8")
    rep.check("\r\n" in txt, "GameChatroom.fdf 行尾 CRLF", "CRLF")
    lab = frame_block(txt, 'Frame "TEXT" "GameNameLabel"')
    val = frame_block(txt, 'Frame "TEXT" "GameNameValue"')
    pane = frame_block(txt, 'Frame "FRAME" "MapInfoPaneContainer"')
    rep.check('INHERITS "StandardLabelTextTemplate"' in lab and "Width 0.234375" in lab
              and 'SetPoint BOTTOM, "MapInfoPaneContainer", TOP, 0.0, 0.008' in lab
              and 'Text "COLON_GAME_NAME"' in lab,
              "GameNameLabel：INHERITS StandardLabelTextTemplate／宽 0.234375／BOTTOM←MapInfoPaneContainer TOP (0,0.008)／Text COLON_GAME_NAME",
              "四字段命中")
    rep.check('INHERITS "StandardValueTextTemplate"' in val and "Width 0.234375" in val
              and 'SetPoint TOPLEFT, "GameNameLabel", TOPLEFT, 0.0, 0.0' in val
              and "FontJustificationH JUSTIFYRIGHT" in val,
              "GameNameValue：INHERITS StandardValueTextTemplate／宽 0.234375／TOPLEFT←GameNameLabel TOPLEFT (0,0)／JUSTIFYRIGHT",
              "四字段命中")
    rep.check("Width 0.234375" in pane and "Height 0.225" in pane
              and 'SetPoint TOPRIGHT, "GameChatroom", TOPRIGHT, -0.025625, -0.05625' in pane,
              "MapInfoPaneContainer：宽 0.234375／高 0.225／TOPRIGHT←GameChatroom TOPRIGHT (−0.025625,−0.05625)",
              "三字段命中")
    stxt = (std or b"").decode("utf-8")
    lt = frame_block(stxt, 'Frame "TEXT" "StandardLabelTextTemplate"')
    vt = frame_block(stxt, 'Frame "TEXT" "StandardValueTextTemplate"')
    common_ok = lambda b: ('FrameFont "MasterFont", 0.013' in b and "FontJustificationH JUSTIFYLEFT" in b
                           and "FontJustificationV JUSTIFYMIDDLE" in b and 'FontFlags "FIXEDSIZE"' in b
                           and "FontShadowColor 0.0 0.0 0.0 0.9" in b and "FontShadowOffset 0.001 -0.001" in b)
    rep.check(common_ok(lt) and "FontColor 0.99 0.827 0.0705 1.0" in lt,
              "StandardLabelTextTemplate：MasterFont 0.013／LEFT／MIDDLE／FIXEDSIZE／金 0.99 0.827 0.0705／影 0.9 (0.001,−0.001)",
              "六字段命中")
    rep.check(common_ok(vt) and "FontColor 1.0 1.0 1.0 1.0" in vt,
              "StandardValueTextTemplate：MasterFont 0.013／LEFT／MIDDLE／FIXEDSIZE／白 1 1 1 1／影 0.9 (0.001,−0.001)",
              "六字段命中")
    gs = (gsP or b"").decode("utf-8-sig")
    gname = [ln for ln in gs.splitlines() if re.match(r"\s*GAMENAME\s+", ln)]
    cname = [ln for ln in gs.splitlines() if re.match(r"\s*COLON_GAME_NAME\s+", ln)]
    g_val = re.search(r'"([^"]*)"', gname[0]).group(1) if gname else None
    c_val = re.search(r'"([^"]*)"', cname[0]).group(1) if cname else None
    rep.check(len(gname) == 1 and g_val == "当地局域网内的游戏 (%s)" and len(g_val.encode("utf-8")) == 32,
              "GlobalStrings[生效=War3Patch] GAMENAME = \"当地局域网内的游戏 (%s)\"（32 UTF-8 B，恰 1 条）",
              repr(g_val))
    rep.check(len(cname) == 1 and c_val == "游戏名字：" and len(c_val.encode("utf-8")) == 15,
              "GlobalStrings[生效=War3Patch] COLON_GAME_NAME = \"游戏名字：\"（15 UTF-8 B，恰 1 条）",
              repr(c_val))


# ---------------------------------------------------------------- F
def section_f(rep):
    rep.head("\n## F. 机械向量（创局名字节链＋截断省略体）")
    fmt = "当地局域网内的游戏 (%s)".encode("utf-8")
    player = "愤怒小仙儿".encode("utf-8")
    raw = storm_578(fmt, player, 0x20)
    rep.check(len(raw) == 31 and raw[:29] == "当地局域网内的游戏 (".encode("utf-8")
              and raw[29:] == bytes.fromhex("e684"),
              "创局名字节链：#578(template, player, cap 0x20) → 31 B（前缀 29 B「当地局域网内的游戏 (」＋残尾 E6 84）",
              "%d B %s" % (len(raw), raw[29:].hex()))
    prefix = raw[:29]
    trunc = len(raw) > len(prefix)
    out = retreat(prefix) + b"..."
    rep.check(trunc and out == "当地局域网内的游...".encode("utf-8"),
              "显示：31 B > fit 29 B（残尾不计入 fit，假设）→ 截断支 → 退位三轮裁 '('\\' '\\'戏' → 「当地局域网内的游...」",
              out.decode("utf-8"))
    s29 = "当地局域网内的游戏 (".encode("utf-8")
    rep.check(len(s29) == 29 and storm_501(s29, 0x20) == s29,
              "对照：29 B 合法串 → stripped_len(29) <= fit_bytes(29) → 原样拷贝不拼省略号",
              "%d B" % len(s29))
    long_name = "当地局域网内的游戏非常长的测试名字名字名字名字".encode("utf-8")
    fit12 = len("当地局域网内的游戏非常长".encode("utf-8"))   # 12 码点 × 3 B = 36 B（宽 1.0×12 ≤ max_w 15.0）
    clamped = min(fit12, 0x20 - 1)
    out2 = retreat(long_name[:clamped]) + b"..."
    rep.check(len(long_name) == 69 and fit12 == 36 and clamped == 31
              and out2 == "当地局域网内的游...".encode("utf-8"),
              "截断支 cap 钳：fit 36 B ≥ cap 0x20 → 钳 31 B（10 码点＋常首字节）→ 退位三轮 → 「当地局域网内的游...」",
              "%d B fit=%d clamp=%d out=%s" % (len(long_name), fit12, clamped, out2.decode("utf-8")))


# ---------------------------------------------------------------- main
def main():
    argv = sys.argv[1:]
    opts = {"write": "--write" in argv, "check": "--check" in argv, "mpq": None, "mpq2": None}
    for i, a in enumerate(argv):
        if a == "--mpq" and i + 1 < len(argv) and os.path.exists(argv[i + 1]):
            opts["mpq"] = argv[i + 1]
        if a == "--mpq2" and i + 1 < len(argv) and os.path.exists(argv[i + 1]):
            opts["mpq2"] = argv[i + 1]
    args = [a for k, a in enumerate(argv) if not a.startswith("--") and (k == 0 or argv[k - 1] not in ("--mpq", "--mpq2"))]
    if not args:
        print("usage: probe_e0331s_chatroom_gamename.py <Game.dll> [--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>] [--write|--check]")
        sys.exit(2)
    pe = P.PE(args[0])
    dis = P.Dis(pe)
    rep = P.Report()
    rep.head("# 屏 11 GameChatroom 局名行取证摘要（静态字节＋语料；GAMENAME-EV，2026-12-15）")
    rep.note("Game.dll sha256=%s" % hashlib.sha256(pe.raw).hexdigest())
    rep.note("覆盖序 War3.mpq→War3X.mpq→War3XLocal.mpq→War3Patch.mpq；语言基线 zh-CN")
    rep.section("A", lambda: section_a(rep, pe, dis))
    rep.section("B", lambda: section_b(rep, pe, dis))
    rep.section("C", lambda: section_c(rep, pe, dis))
    rep.section("D", lambda: section_d(rep, pe, dis))
    rep.section("E", lambda: section_e(rep, opts))
    rep.section("F", lambda: section_f(rep))
    rep.head("\n-- SUMMARY PASS=%d FAIL=%d SKIP=%d" % (rep.passed, rep.failed, rep.skipped))
    text = "\n".join(rep.lines) + "\n"
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print("PASS=%d FAIL=%d SKIP=%d sha256=%s" % (rep.passed, rep.failed, rep.skipped, digest))
    if rep.failed:
        for ln in rep.lines:
            if "[FAIL]" in ln:
                print(ln)
    if opts["write"] and not rep.failed:
        os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s (%dB, sha256=%s)" % (SUMMARY_OUT, len(text.encode("utf-8")), digest))
    if opts["check"]:
        with open(SUMMARY_OUT, "rb") as f:
            same = f.read() == text.encode("utf-8")
        print("CHECK %s" % ("OK" if same else "MISMATCH"))
        sys.exit(0 if same else 1)
    sys.exit(1 if rep.failed else 0)


if __name__ == "__main__":
    main()
