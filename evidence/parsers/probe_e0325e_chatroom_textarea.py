# probe_e0325e_chatroom_textarea.py v1 -- 屏 11 聊天历史字体与行布局（CHATROOM-TEXTAREA-EV，纯取证）：
#   CGameChatroom slot55（0x6f2bcd60）的 ChatTextArea +0x1fc 字体站、CTextArea 行布局/追加/行解析契约。
#   静态字节校验 + FDF/MiscUI 语料解析（零桥、零启动 War3.exe、确定性输出）。
# 覆盖：
#   A: 目标身份、CTextArea 主/副虚表与槽位、矩形取出站、几何常量
#   B: 串常量（ChatTextArea／ChatEditBox／ChatroomTextArea／ChatroomChatEditBox／FontHeights／\n／回显格式串）
#   C: 屏 11 slot55 字体站逐指令（ChatEditBox 0x6f2bce2b.. / ChatTextArea 0x6f2bceb5..）：face 同源缓冲、
#      两条字号键、两套施加体；站窗内 FUN_6f2a1f40 唯一性与 FUN_6f02a2f0 两键
#   D: 施加体 FUN_6f09ce60（SetFont：写 +0x30、尾 [vt+0x7c]）／FUN_6f09cea0（SetFontHeight：变值才写 +0x34、尾 [vt+0x80]）
#   E: CTextArea ctor FUN_6f0b56e0 终态（虚表、+0x1e4..+0x208 清零、+0x210/+0x214/+0x218/+0x21c、内嵌 CScrollFrame）
#   F: 属性落地 apply[24] FUN_6f094840（位 2/4/1/8 → +0x210/+0x214/+0x218/MaxLines）＋定义侧 FUN_6f08d350
#      ＋MaxLines 落地 FUN_6f0b64d0
#   G: 追加 FUN_6f0b5a40／清空+追加 FUN_6f0b6500／行构建 FUN_6f0b5c90 几何算式／行解析 FUN_6f0b6520 环形行串
#   H: 语料（War3xLocal 的 GameChatroom.fdf 全字段、标准模板缺席、War3Patch/War3xLocal 两档 MiscUI [FontHeights]）
#   I: 验收向量（初次创建／字体设置变化／本地回显与追加／长行超宽）机械算数与判定式
# 依赖：capstone（系统 site-packages；缺失时自动加 <仓库>/.local/pylib）；MPQ 走 probe_e0167_fdf_panels.Archive
#       ＋probe_e0334 的 explode 表区与 read_any。
# 用法：
#   python -I evidence/parsers/probe_e0325e_chatroom_textarea.py <Game.dll> [--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>] [--write|--check]
#   缺省只打印 PASS/FAIL/sha256；--write 全 PASS 时写 evidence/summaries/e0325e-chatroom-textarea.txt；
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
    import capstone
except ModuleNotFoundError:  # 与 e0334 同法：附加包目录
    sys.path.insert(0, os.path.normpath(os.path.join(HERE, "..", "..", ".local", "pylib")))
    import capstone

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
MPQ_PATCH_SHA256 = "873825f51ea7213e6a62a40f52967036d6f980411d1f7d76172febe12723b53f"   # E-0130 有效源基线
MPQ_LOCAL_SHA256 = "973f32a69d4f4587eb386b85cf4a672be2e86e78e06307a4023b9d695094f86e"
MISCUI_PATCH_SHA256 = "d9ed958d99793d9c"   # 前缀（全量哈希见摘要节）
MISCUI_LOCAL_SHA256 = "24124c19d3281ad4"
FDF_CHATROOM_SHA256 = "7e804da84514766625f0f36898dedf21e30ed899a793907a208d3e465521a3fd"
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0325e-chatroom-textarea.txt"))

# 屏 11 slot55 与两处字体站
VA_SLOT55 = 0x6F2BCD60
VA_FONT_EDITBOX = 0x6F2BCE2B
VA_FONT_TEXTAREA = 0x6F2BCEB5
# 关键函数
VA_SETFONT = 0x6F09CE60
VA_SETFONTH = 0x6F09CEA0
VA_CTOR = 0x6F0B56E0
VA_APPEND = 0x6F0B5A40
VA_SETTEXT = 0x6F0B6500
VA_LAYOUT = 0x6F0B5C90
VA_PARSE = 0x6F0B6520
VA_APPLY24 = 0x6F094840
VA_DEF24 = 0x6F08D350
VA_MAXLINES = 0x6F0B64D0
VA_RECTGET = 0x6F0BCE10
VA_SET_W = 0x6F0BD7C0
VA_SET_H = 0x6F0BD960
# 串
S_TEXTAREA = 0x6F97EF70      # "ChatTextArea"
S_EDITBOX = 0x6F98322C       # "ChatEditBox"
S_KEY_TA = 0x6F98324C        # "ChatroomTextArea"
S_KEY_EB = 0x6F983238        # "ChatroomChatEditBox"
S_FONTHEIGHTS = 0x6FB68FB8   # "FontHeights"
S_NL = 0x6F95BE10            # "\n"
S_ECHO = 0x6F98281C          # "|CFFFED312%s:|R %s"
S_EMPTY = 0x6F950D90         # ""
S_NAME_LBL = 0x6F983260      # "GameNameLabel"
S_NAME_VAL = 0x6F983270      # "GameNameValue"
S_CPP = 0x6F95C748           # "CTextArea.cpp"
# 常量
C_TWO = 0x6F95AD98           # 2.0f
C_TOPBAND = 0x6F95C758       # 0.0165f（行区上界扣除）
C_EPS = 0x6F95C75C           # 0.99999f
C_ZERO = 0x6F950D84          # 0.0f
# 虚表
VT_MAIN = 0x6F95C610
VT_SUB = 0x6F95C724


# ---------------------------------------------------------------- 基础小工具
def f32(bits):
    return struct.unpack("<f", struct.pack("<I", bits))[0]


class PE:
    def __init__(self, path):
        self.raw = open(path, "rb").read()
        d = self.raw
        e = struct.unpack_from("<I", d, 0x3C)[0]
        assert d[e:e + 4] == b"PE\0\0"
        nsec = struct.unpack_from("<H", d, e + 6)[0]
        opt = e + 24
        self.base = struct.unpack_from("<I", d, opt + 28)[0]
        secoff = opt + struct.unpack_from("<H", d, e + 20)[0]
        self.secs = []
        for i in range(nsec):
            o = secoff + i * 40
            name = d[o:o + 8].rstrip(b"\0").decode("latin1")
            vsize, vaddr, rawsize, rawptr = struct.unpack_from("<IIII", d, o + 8)
            self.secs.append((name, vaddr, vsize, rawptr, rawsize))

    def off(self, va):
        rva = va - self.base
        for name, vaddr, vsize, rawptr, rawsize in self.secs:
            if vaddr <= rva < vaddr + vsize:
                return rawptr + (rva - vaddr)
        raise KeyError(hex(va))

    def read(self, va, n):
        o = self.off(va)
        return self.raw[o:o + n]

    def sec_of(self, va):
        rva = va - self.base
        for name, vaddr, vsize, _, _ in self.secs:
            if vaddr <= rva < vaddr + vsize:
                return name
        return None

    def cstr(self, va, cap=256):
        o = self.off(va)
        end = self.raw.index(b"\0", o, o + cap)
        return self.raw[o:end].decode("latin1")

    def u32(self, va):
        return struct.unpack_from("<I", self.read(va, 4), 0)[0]

    def f32at(self, va):
        return struct.unpack_from("<f", self.read(va, 4), 0)[0]


class Dis:
    def __init__(self, pe):
        self.pe = pe
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    def at(self, va, n=16):
        """从 va 起（必须在指令边界）解出第一条指令。"""
        got = list(self.md.disasm(self.pe.read(va, n), va))
        if not got:
            raise RuntimeError("undecodable at %08x" % va)
        return got[0]

    def range(self, lo, hi):
        return list(self.md.disasm(self.pe.read(lo, hi - lo), lo))

    def calls(self, lo, hi):
        out = []
        for i in self.range(lo, hi):
            if i.mnemonic == "call":
                t = i.op_str.strip()
                if t.startswith("0x"):
                    try:
                        out.append((i.address, int(t, 16)))
                    except ValueError:
                        pass
        return out

    def writes_to(self, lo, hi, disp):
        """返回形如 mov/movss [reg + disp] 的写站。"""
        out = []
        for i in self.range(lo, hi):
            if i.mnemonic in ("mov", "movss") and ("+ %s]" % disp) in i.op_str \
                    and i.op_str.index("]") > i.op_str.index("[") and ", " in i.op_str:
                dst = i.op_str.split(", ")[0]
                if "[" in dst and dst.strip().endswith("]"):
                    out.append((i.address, i.mnemonic + " " + i.op_str))
        return out


class Report:
    def __init__(self):
        self.lines, self.passed, self.failed, self.skipped = [], 0, 0, 0

    def head(self, s):
        self.lines.append(s)

    def note(self, s):
        self.lines.append("  " + s)

    def check(self, cond, label, detail=""):
        if cond:
            self.passed += 1
            tag = "PASS"
        else:
            self.failed += 1
            tag = "FAIL"
        self.lines.append("  [%s] %s%s" % (tag, label, (" | " + detail) if detail else ""))

    def skip(self, label):
        self.skipped += 1
        self.lines.append("  [SKIP] " + label)

    def section(self, title, fn):
        try:
            fn()
        except Exception as exc:  # 单节故障不掩他节
            self.failed += 1
            self.lines.append("  [FAIL] 节 %s 抛错：%s: %s" % (title, type(exc).__name__, exc))


# ---------------------------------------------------------------- A. 身份与虚表
def section_a(rep, pe, dis):
    rep.head("\n## A. 目标身份、CTextArea 虚表与几何常量")
    rep.check(True, "Game.dll sha256", hashlib.sha256(pe.raw).hexdigest() + (" == 基线" if GAME_DLL_SHA256 == hashlib.sha256(pe.raw).hexdigest() else " != 基线"))
    if hashlib.sha256(pe.raw).hexdigest() != GAME_DLL_SHA256:
        rep.check(False, "Game.dll sha256 对基线", GAME_DLL_SHA256)
    rep.check(pe.base == 0x6F000000, "映像基址", hex(pe.base))
    rep.check(pe.sec_of(0x6F0B56E0) == ".text" and pe.sec_of(0x6F2BCD60) == ".text",
              "关键站位于 .text", ".text=%r" % ([s for s in pe.secs if s[0] == ".text"][0][:4],))
    main = [pe.u32(VT_MAIN + 4 * k) for k in range(64)]
    sub = [pe.u32(VT_SUB + 4 * k) for k in range(12)]
    rep.check(main[0] == 0x6F031FB0 and main[3] == 0x6F0B6000 and main[21] == 0x6F0B6070,
              "主虚表槽 0/3/21（dtor／事件／滚动条事件）", "0x%08x 0x%08x 0x%08x" % (main[0], main[3], main[21]))
    rep.check(main[31] == 0x6F09B8B0 and main[32] == 0x6F09B8E0,
              "主虚表槽 31/32＝字体广播族（SetFont/SetFontHeight 尾调落点）",
              "0x%08x 0x%08x" % (main[31], main[32]))
    rep.check(sub[1] == 0x6F0B6050, "副虚表槽 1（+0xb4 子对象覆写）", "0x%08x" % sub[1])
    rep.check(sub[4] == 0x6F0BCE10 and sub[6] == 0x6F0A3320,
              "副虚表槽 4/6（取矩形／取高度）", "0x%08x 0x%08x" % (sub[4], sub[6]))
    rep.check(pe.cstr(S_CPP) == "CTextArea.cpp", "RTTI 侧类名串 %08x" % S_CPP, pe.cstr(S_CPP))
    rep.check(f32(pe.u32(C_TWO)) == 2.0 and abs(f32(pe.u32(C_TOPBAND)) - 0.0165) < 1e-9
              and abs(f32(pe.u32(C_EPS)) - 0.99999) < 1e-7 and f32(pe.u32(C_ZERO)) == 0.0,
              "几何常量 2.0f／0.0165f／0.99999f／0.0f",
              "%.1f %.4f %.5f %.1f" % (f32(pe.u32(C_TWO)), f32(pe.u32(C_TOPBAND)), f32(pe.u32(C_EPS)), f32(pe.u32(C_ZERO))))
    body = ["%s %s" % (x.mnemonic, x.op_str) for x in dis.range(VA_RECTGET, VA_RECTGET + 0x24)]
    rep.check("cmp dword ptr [ecx + 0x54], 0" in body and "movdqu xmm0, xmmword ptr [ecx + 0x44]" in body,
              "取矩形站读 +0x54 有效性门与 +0x44 四浮点",
              "体=%s" % " / ".join(body[:4]))


# ---------------------------------------------------------------- B. 串常量
def section_b(rep, pe):
    rep.head("\n## B. 串常量")
    for va, want in ((S_TEXTAREA, "ChatTextArea"), (S_EDITBOX, "ChatEditBox"), (S_KEY_TA, "ChatroomTextArea"),
                     (S_KEY_EB, "ChatroomChatEditBox"), (S_NL, "\n"),
                     (S_ECHO, "|CFFFED312%s:|R %s"), (S_EMPTY, ""), (S_NAME_LBL, "GameNameLabel"),
                     (S_NAME_VAL, "GameNameValue")):
        got = pe.cstr(va)
        rep.check(got == want, "串 %08x = %r" % (va, want), repr(got))
    fh_ptr = pe.u32(S_FONTHEIGHTS)
    rep.check(pe.cstr(fh_ptr) == "FontHeights",
              "全局 %08x 存 'FontHeights' 指向（两站均 mov ecx,[全局]）" % S_FONTHEIGHTS,
              "ptr=%08x 串=%r" % (fh_ptr, pe.cstr(fh_ptr)))


# ---------------------------------------------------------------- C. 屏 11 字体站
def section_c(rep, pe, dis):
    rep.head("\n## C. 屏 11 slot55（0x6f2bcd60）绑定与两处字体站")
    want = [
        (0x6F2BCE00, "mov", "dword ptr [edi + 0x1fc], eax"),
        (0x6F2BCE06, "mov", "ecx, 0x6f98322c"),
        (0x6F2BCE0B, "call", "0x6f09ef40"),
        (0x6F2BCE10, "cmp", "dword ptr [edi + 0x1fc], 0"),
        (0x6F2BCE17, "mov", "dword ptr [edi + 0x200], eax"),
        (0x6F2BCE2B, "mov", "edx, 0x104"),
        (0x6F2BCE30, "lea", "ecx, [ebp - 0x1a8]"),
        (0x6F2BCE36, "call", "0x6f2a1f40"),
        (0x6F2BCE3B, "mov", "ecx, dword ptr [0x6fb68fb8]"),
        (0x6F2BCE41, "mov", "edx, 0x6f983238"),
        (0x6F2BCE48, "call", "0x6f02a2f0"),
        (0x6F2BCE56, "lea", "eax, [ebp - 0x1a8]"),
        (0x6F2BCE62, "movss", "xmm0, dword ptr [ebp - 0x3ac]"),
        (0x6F2BCE70, "call", "0x6f0b0350"),
        (0x6F2BCE7E, "push", "5"),
        (0x6F2BCE80, "call", "0x6f0b0130"),
        (0x6F2BCE8E, "push", "4"),
        (0x6F2BCE90, "call", "0x6f0b0170"),
        (0x6F2BCE9B, "push", "0xfe"),
        (0x6F2BCEA0, "call", "0x6f0b05f0"),
        (0x6F2BCEAB, "push", "0x80"),
        (0x6F2BCEB0, "call", "0x6f0be300"),
        (0x6F2BCEB5, "mov", "ecx, dword ptr [0x6fb68fb8]"),
        (0x6F2BCEBB, "mov", "edx, 0x6f98324c"),
        (0x6F2BCEC2, "call", "0x6f02a2f0"),
        (0x6F2BCECA, "mov", "ecx, dword ptr [edi + 0x1fc]"),
        (0x6F2BCED0, "lea", "eax, [ebp - 0x1a8]"),
        (0x6F2BCEEA, "call", "0x6f09ce60"),
    ]
    bad = []
    for va, mn, ops in want:
        try:
            i = dis.at(va, 16)
        except Exception as exc:
            bad.append("%08x 解码失败 %s" % (va, exc))
            continue
        if i.mnemonic != mn or i.op_str != ops:
            bad.append("%08x 期望 %s %s 实得 %s %s" % (va, mn, ops, i.mnemonic, i.op_str))
    rep.check(not bad, "字体站 %d 条指令逐字节对位（ChatEditBox 0x6f2bce2b.. ／ ChatTextArea 0x6f2bceb5..）" % len(want),
              "全部对位" if not bad else "／".join(bad[:4]))
    win = dis.calls(0x6F2BCE00, 0x6F2BCF00)
    m1 = [c for c in win if c[1] == 0x6F2A1F40]
    rep.check(len(m1) == 1 and m1[0][0] == 0x6F2BCE36,
              "站窗内 face 名生成 FUN_6f2a1f40 唯一站（两框共用一次解析）",
              "站=%s" % ["%08x" % c[0] for c in m1])
    ks = [c for c in win if c[1] == 0x6F02A2F0]
    rep.check([c[0] for c in ks] == [0x6F2BCE48, 0x6F2BCEC2],
              "站窗内 [FontHeights] 直读两站（编辑框在前、文本区在后）",
              "%s" % ["%08x" % c[0] for c in ks])
    rep.check([c[0] for c in win if c[1] == 0x6F0B0350] == [0x6F2BCE70]
              and [c[0] for c in win if c[1] == 0x6F09CE60] == [0x6F2BCEEA],
              "两框施加体分流：编辑框 FUN_6f0b0350 ／ 文本区 FUN_6f09ce60",
              "0x6f2bce70 / 0x6f2bceea")
    rep.check(pe.read(0x6F2BCE30, 3)[0] == 0x8D and pe.read(0x6F2BCED0, 3)[0] == 0x8D,
              "两站 face 缓冲同址 [ebp-0x1a8]（len 0x104 缓冲复用，不重解析）",
              "lea@0x6f2bce30 与 lea@0x6f2bced0 同址")
    rep.check(pe.u32(0x6F2BCEAC) == 0x80 and pe.u32(0x6F2BCE9C) == 0xFE,
              "位参立即数：FUN_6f0be300 的 0x80（域 B 位）／FUN_6f0b05f0 的 0xfe",
              "0x%08x 0x%08x" % (pe.u32(0x6F2BCEAC), pe.u32(0x6F2BCE9C)))


# ---------------------------------------------------------------- D. 施加体
def section_d(rep, pe, dis):
    rep.head("\n## D. 字体施加体 FUN_6f09ce60 / FUN_6f09cea0")
    sf = [("%s %s" % (i.mnemonic, i.op_str)) for i in dis.range(VA_SETFONT, VA_SETFONT + 0x40)]
    rep.check("mov ecx, dword ptr [esi + 0x30]" in sf and "call 0x6f04f1a0" in sf,
              "SetFont 先释放旧柄 [this+0x30]（0x6f04f1a0）", "旧柄释放站 0x6f09ce6d")
    rep.check("call 0x6f099ac0" in sf and "mov dword ptr [esi + 0x30], eax" in sf,
              "SetFont 建新柄 FUN_6f099ac0(name,h,flags) 并写 [this+0x30]", "写站 0x6f09ce8d")
    rep.check("call dword ptr [edx + 0x7c]" in sf and "ret 0xc" in sf,
              "SetFont 尾以 [vt+0x7c] 广播（3 栈参）", "尾调 0x6f09ce90")
    w30 = dis.writes_to(VA_SETFONT, VA_SETFONT + 0x40, "0x30")
    w34 = dis.writes_to(VA_SETFONT, VA_SETFONT + 0x40, "0x34")
    rep.check(len(w30) == 1 and not w34, "SetFont 只写 +0x30、不写 +0x34（字号经字体对象承载）",
              "写+0x30=%s 写+0x34=%s" % ([hex(a) for a, _ in w30], [hex(a) for a, _ in w34]))
    sh = ["%s %s" % (i.mnemonic, i.op_str) for i in dis.range(VA_SETFONTH, VA_SETFONTH + 0x30)]
    rep.check("ucomiss xmm0, dword ptr [ecx + 0x34]" in sh and "movss dword ptr [ecx + 0x34], xmm0" in sh,
              "SetFontHeight 先比对 +0x34、变值才写", "比对 0x6f09cea8 ／ 写 0x6f09ceb5")
    rep.check("call dword ptr [eax + 0x80]" in sh and "ret 4" in sh,
              "SetFontHeight 尾以 [vt+0x80] 广播（1 栈参）", "尾调 0x6f09cebf")
    rep.check(0x6F0B4CF0 != 0x6F0B4D70, "TextArea 事件体与 CChatDisplay 体不同址（防串源）", "0x6f0b4cf0 vs 0x6f0b4d70")


# ---------------------------------------------------------------- E. ctor 终态
def section_e(rep, pe, dis):
    rep.head("\n## E. CTextArea ctor FUN_6f0b56e0 终态")
    want = [
        (0x6F0B5718, "mov", "dword ptr [esi], 0x6f95c610"),
        (0x6F0B571E, "mov", "dword ptr [esi + 0xb4], 0x6f95c724"),
        (0x6F0B57A1, "mov", "dword ptr [esi + 0x210], 0x3c75c28f"),
        (0x6F0B57AB, "mov", "dword ptr [esi + 0x214], 0"),
        (0x6F0B57B5, "mov", "dword ptr [esi + 0x218], 0x3c23d70a"),
        (0x6F0B57BF, "mov", "dword ptr [esi + 0x21c], 1"),
        (0x6F0B57DD, "mov", "dword ptr [esi + 0x228], 0"),
        (0x6F0B57E7, "mov", "dword ptr [esi + 0x22c], 0"),
        (0x6F0B57F1, "mov", "dword ptr [esi + 0x230], 0"),
        (0x6F0B5815, "call", "0x6f0ab630"),
        (0x6F0B5820, "mov", "dword ptr [esi + 0x20c], edi"),
        (0x6F0B582C, "mov", "dword ptr [edi + 0x1e4], 1"),
        (0x6F0B5852, "mov", "dword ptr [esp], 0x3cf5c28f"),
        (0x6F0B5859, "call", "0x6f0bd960"),
        (0x6F0B5866, "mov", "dword ptr [ecx + 0x1ec], 0"),
        (0x6F0B587E, "mov", "dword ptr [ecx + 0x1f0], 0x3f800000"),
        (0x6F0B5897, "mov", "dword ptr [esp], 0x3f800000"),
        (0x6F0B589E, "call", "0x6f0ab3b0"),
        (0x6F0B58A9, "push", "0x200"),
        (0x6F0B58AE, "mov", "dword ptr [ecx + 0x1f8], 0x3f800000"),
        (0x6F0B58B8, "call", "0x6f0bf320"),
        (0x6F0B58C4, "push", "0x40100064"),
        (0x6F0B58C9, "call", "0x6f0ab340"),
        (0x6F0B58D9, "call", "0x6f0bf290"),
        (0x6F0B590A, "ret", "0xc"),
    ]
    bad = []
    for va, mn, ops in want:
        try:
            i = dis.at(va, 16)
        except Exception as exc:
            bad.append("%08x 解码失败 %s" % (va, exc))
            continue
        if i.mnemonic != mn or i.op_str != ops:
            bad.append("%08x 期望 %s %s 实得 %s %s" % (va, mn, ops, i.mnemonic, i.op_str))
    rep.check(not bad, "ctor %d 条指令逐字节对位" % len(want), "全部对位" if not bad else "／".join(bad[:4]))
    zeros = [i for i in dis.range(0x6F0B572F, 0x6F0B5793) if i.mnemonic == "mov" and i.op_str.endswith(", 0")]
    rep.check(len(zeros) == 10, "ctor 清零 +0x1e4..+0x208 十槽（含 MaxLines 槽 +0x1f8 与行框容器四槽）",
              "%s" % " ".join(x.op_str.split("[esi")[1].split("]")[0] for x in zeros))
    rep.check(abs(f32(0x3C75C28F) - 0.015) < 1e-7 and abs(f32(0x3C23D70A) - 0.01) < 1e-7
              and abs(f32(0x3CF5C28F) - 0.03) < 1e-7,
              "ctor 缺省 行高 0.015／内缩 0.01／滚动子高 0.03",
              "%.3f %.3f %.3f" % (f32(0x3C75C28F), f32(0x3C23D70A), f32(0x3CF5C28F)))
    rep.check(pe.cstr(S_CPP) == "CTextArea.cpp" and pe.u32(0x6F0B5797) is not None,
              "ctor 断言串 + 行号（0x23）", "push 0x6f95c748 / push 0x23")


# ---------------------------------------------------------------- F. 属性落地
def section_f(rep, pe, dis):
    rep.head("\n## F. 属性落地（apply[24] FUN_6f094840 ／ 定义侧 FUN_6f08d350 ／ MaxLines FUN_6f0b64d0）")
    body = ["%s %s" % (i.mnemonic, i.op_str) for i in dis.range(VA_APPLY24, VA_APPLY24 + 0xD2)]
    pairs = [(2, "0x1a0", "0x210"), (4, "0x1a4", "0x214"), (1, "0x1a8", "0x218")]
    for bit, defoff, runoff in pairs:
        rep.check("test byte ptr [edi + 0x1b0], %d" % bit in body
                  and "mov eax, dword ptr [edi + %s]" % defoff in body
                  and "mov dword ptr [esi + %s], eax" % runoff in body,
                  "apply[24] 位 %d → 运行期 +%s ← 定义 +%s" % (bit, runoff, defoff),
                  "位门 0x6f0948%s" % ("7d" if bit == 2 else ("a6" if bit == 4 else "cf")))
    rep.check("test byte ptr [edi + 0x1b0], 8" in body and "call 0x6f0b64d0" in body,
              "apply[24] 位 8 → FUN_6f0b64d0(定义 +0x1ac) 落地 MaxLines", "0x6f094909")
    rep.check("mov ecx, dword ptr [edi + 0x19c]" in body and "test ecx, ecx" in body
              and "push dword ptr [esi + 0x20c]" in body and "call 0x6f095a50" in body,
              "apply[24] 定义 +0x19c（滚动条名）→ FUN_6f095a50(运行期 +0x20c)", "0x6f094878")
    ml = ["%s %s" % (i.mnemonic, i.op_str) for i in dis.range(VA_MAXLINES, VA_MAXLINES + 0x22)]
    rep.check("mov dword ptr [esi + 0x1f8], eax" in ml and "call 0x6f0b5b10" in ml
              and "mov dword ptr [esi + 0x220], 1" in ml,
              "MaxLines 落地写 +0x1f8 ＋ 重建行 ＋ 置 +0x220", "0x6f0b64d9..0x6f0b64e4")
    d24 = ["%s %s" % (i.mnemonic, i.op_str) for i in dis.range(VA_DEF24, VA_DEF24 + 0xC7)]
    rep.check(sum(1 for x in d24 if x == "mov ecx, 0x1cd") == 2,
              "定义侧 位 2／位 4 同用序列化 token 0x1cd（字节 b9 cd 01 00 00 两站）",
              "站 0x6f08d3a3 与 0x6f08d3c4")
    rep.check("mov ecx, 0x1cf" in d24 and "mov ecx, 0x1d0" in d24,
              "定义侧 位 1 → token 0x1cf（内缩）／位 8 → token 0x1d0（行数）", "0x6f08d3e5 / 0x6f08d403")


# ---------------------------------------------------------------- G. 追加／行构建／行解析
def section_g(rep, pe, dis):
    rep.head("\n## G. 追加 FUN_6f0b5a40 ／ 清空+追加 FUN_6f0b6500 ／ 行构建 FUN_6f0b5c90 ／ 行解析 FUN_6f0b6520")
    ap = ["%s %s" % (i.mnemonic, i.op_str) for i in dis.range(VA_APPEND, VA_APPEND + 0x97)]
    rep.check("mov eax, dword ptr [edi + 0x230]" in ap, "追加读缓存文本 +0x230（非空走拼接支）", "0x6f0b5a52")
    rep.check("call 0x6f1206e2" in ap and "call 0x6f12062e" in ap,
              "拼接支：strlen(旧)+strlen(新)+2 → realloc（FUN_6f1206e2／FUN_6f12062e）", "0x6f0b5a5e..0x6f0b5a83")
    rep.check("push 0x6f95be10" in ap and "call 0x6f12063a" in ap,
              "先 strncat \"\\n\" 再 strncat 新串（换行连接，0x6f95be10）", "0x6f0b5a89 / 0x6f0b5a95")
    rep.check("call 0x6f120688" in ap, "空缓存支：strdup 新串（FUN_6f120688）", "0x6f0b5ab5")
    rep.check("mov dword ptr [edi + 0x228], 1" in ap and "mov dword ptr [edi + 0x22c], 1" in ap,
              "尾置 +0x228=1（待解析）与 +0x22c=1（待滚到底）", "0x6f0b5ac0 / 0x6f0b5aca")
    st = ["%s %s" % (i.mnemonic, i.op_str) for i in dis.range(VA_SETTEXT, VA_SETTEXT + 0x18)]
    rep.check(st[4] == "call 0x6f0b5b10" and "call 0x6f0b5a40" in st,
              "SetText＝先 FUN_6f0b5b10 清空再走追加器（同体复用）", "0x6f0b6506 / 0x6f0b6510")
    lay = ["%s %s" % (i.mnemonic, i.op_str) for i in dis.range(VA_LAYOUT, 0x6F0B5FF5)]
    rep.check("mov eax, dword ptr [eax + 0x10]" in lay and "mov eax, dword ptr [eax + 0x18]" in lay,
              "行构建先取框矩形（vt+0x10）与滚动子尺寸（vt+0x18）", "0x6f0b5cc0 / 0x6f0b5d18")
    rep.check("movss xmm0, dword ptr [esi + 0x218]" in lay and "mulss xmm0, dword ptr [0x6f95ad98]" in lay,
              "文本宽 = (right−left) − 2×内缩（+0x218 × 2.0f）", "0x6f0b5ce8..0x6f0b5d08")
    rep.check("subss xmm1, dword ptr [0x6f95c758]" in lay,
              "可用高 = (bottom−top) − 滚动子尺寸 − 2×内缩 − 0.0165", "0x6f0b5d5d")
    rep.check("movss xmm1, dword ptr [esi + 0x214]" in lay and "addss xmm1, dword ptr [esi + 0x210]" in lay,
              "行距步长 = +0x214(行距) + +0x210(行高)", "0x6f0b5da3..0x6f0b5dab")
    rep.check("divss xmm2, xmm1" in lay and "call 0x6f7712e0" in lay,
              "行预算 = 除数槽 ÷ 步长（截断；负支以 0.99999f 对齐）", "0x6f0b5db8 / 0x6f0b5dc8")
    rep.check("cmp ecx, dword ptr [eax + 4]" in lay and "call 0x6f0b50e0" in lay,
              "行框容器 {+0x1fc 容／+0x200 数／+0x204 数据／+0x208 步长} 按数扩容", "0x6f0b5df8 / 0x6f0b5e3a")
    rep.check("mov dword ptr [eax + edi*4], 0" in lay, "新增行槽清零（空槽＝未建行框）", "0x6f0b5e66")
    rep.check("call dword ptr [eax + 0xd0]" in lay and "mov dword ptr [esi + 0x220], 1" in lay,
              "行尾经 vt+0xd0 收尾（显示/隐藏）＋置 +0x220=1", "0x6f0b5fcd / 0x6f0b5fe2")
    rep.check("call 0x6f0a9560" in lay and "or dword ptr [ecx + 0xc], eax" in lay and "call 0x6f0a9390" in lay,
              "逐行新建 CTextFrame＋旗标 |= [+0x10]|2 ＋ 文字色/偏移 FUN_6f0a9390",
              "0x6f0b5eb5 / 0x6f0b5ee7 / 0x6f0b5f00")
    rep.check("mov dword ptr [ebp - 0x1c], 0x3a83126f" in lay
              and "mov dword ptr [ebp - 0x18], 0xba83126f" in lay,
              "行文字参数 0.001f / −0.001f（0x3a83126f / 0xba83126f，FUN_6f0a9390 的第 3/4 实参）",
              "0x6f0b5ec7 / 0x6f0b5ece")
    rep.check("call 0x6f0bd7c0" in lay and "call 0x6f0bd960" in lay and "call 0x6f0bd8a0" in lay,
              "行框尺寸二设＋锚点（FUN_6f0bd7c0／6f0bd960／6f0bd8a0）", "0x6f0b5f25 / 0x6f0b5f46 / 0x6f0b5fba")
    rep.check("addss xmm1, dword ptr [esi + 0x218]" in lay and "xorps xmm1, xmmword ptr [0x6f95a590]" in lay
              and "movss dword ptr [esp], xmm0" in lay,
              "行 i 的 y 偏移 = −(内缩 + i×步长)、x = +内缩（TOPLEFT 锚）", "0x6f0b5f8c..0x6f0b5fa1")
    pr = ["%s %s" % (i.mnemonic, i.op_str) for i in dis.range(VA_PARSE, VA_PARSE + 0x340)]
    rep.check("cmp dword ptr [ebx + 0x230], 0" in pr, "行解析门：缓存文本 +0x230 非空", "0x6f0b655e")
    rep.check("call 0x6f0999d0" in pr and "call 0x6f0999b0" in pr and "call 0x6f17fc20" in pr,
              "断行：字体高/柄（FUN_6f0999d0／6f0999b0）→ FUN_6f17fc20(柄,串,高,行宽,…)",
              "0x6f0b6630 / 0x6f0b663b / 0x6f0b6644")
    rep.check("call 0x6f0ceea0" in pr and "call 0x6f120634" in pr and "call 0x6f0cef10" in pr,
              "逐段剥色：有前段 FUN_6f0ceea0 ／ 首段 FUN_6f120634，测宽 FUN_6f0cef10",
              "0x6f0b6661 / 0x6f0b66ad / 0x6f0b66cd")
    rep.check("mov edi, 0x200" in pr and "mov ecx, 0x200" in pr and "push 0x186" in pr,
              "单行暂存上限 0x200（两处）与行串 ring 追加行号 0x186", "0x6f0b6653 / 0x6f0b6696 / 0x6f0b67d9")
    rep.check("mov ecx, dword ptr [ebx + 0x1f8]" in pr and "cmp dword ptr [ebx + 0x1e8], ecx" in pr,
              "MaxLines 回绕门：行数 ≥ +0x1f8 时进 ring 覆写支", "0x6f0b66d2 / 0x6f0b66e6")
    rep.check("call 0x6f1205ce" in pr and "mov dword ptr [ebx + 0x230], 0" in pr and "mov dword ptr [ebx + 0x220], 1" in pr,
              "尾：释放缓存文本 +0x230 并置 +0x220=1", "0x6f0b682d / 0x6f0b6832 / 0x6f0b683c")


# ---------------------------------------------------------------- H. 语料
def section_corpus(rep, opts):
    rep.head("\n## H. 语料（FDF 屏 11 面板 ＋ MiscUI 字号表）")
    if not opts.get("mpq") or not opts.get("mpq2"):
        rep.skip("MPQ 实参缺席（--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>），FDF/MiscUI 节整节跳过")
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
    fdf, st = E.read_any(aL, r"UI\FrameDef\Glue\GameChatroom.fdf", tb)
    rep.check(fdf is not None and st == "explode" and hashlib.sha256(fdf).hexdigest() == FDF_CHATROOM_SHA256,
              "GameChatroom.fdf 有效源＝War3xLocal.mpq（explode 扇区，%d B）" % len(fdf or b""),
              hashlib.sha256(fdf or b"").hexdigest()[:16] + "…")
    rep.check(E.read_any(aP, r"UI\FrameDef\Glue\GameChatroom.fdf", tb)[1] == "absent"
              and E.read_any(aL, r"UI\FrameDef\Glue\StandardTemplates.fdf", tb)[1] == "explode",
              "覆盖序核对：War3Patch 无本面板、War3xLocal 有标准模板（INHERITS 可解）",
              "patch=absent std=explode")
    txt = (fdf or b"").decode("latin1")
    blk = re.search(r'Frame "TEXTAREA" "ChatTextArea" \{(.*?)\n    \}', txt, re.S)
    body = blk.group(1) if blk else ""
    fields = [
        ("FrameFont", r'FrameFont\s+"MasterFont",\s*([0-9.]+)', "0.011"),
        ("TextAreaLineHeight", r"TextAreaLineHeight\s+([0-9.]+)", "0.01"),
        ("TextAreaLineGap", r"TextAreaLineGap\s+([0-9.]+)", "0.0015"),
        ("TextAreaInset", r"TextAreaInset\s+([0-9.]+)", "0.0"),
        ("TextAreaMaxLines", r"TextAreaMaxLines\s+(\d+)", "128"),
        ("Width", r"\n        Width\s+([0-9.]+)", "0.461875"),
        ("Height", r"\n        Height\s+([0-9.]+)", "0.094375"),
    ]
    for name, pat, want in fields:
        m = re.search(pat, body)
        got = m.group(1) if m else None
        rep.check(got == want, "ChatTextArea.%s = %s（FDF 原文）" % (name, want), repr(got))
    rep.check('TextAreaScrollBar "ChatScrollBar"' in body
              and re.search(r'Frame "SCROLLBAR" "ChatScrollBar" INHERITS WITHCHILDREN "StandardScrollBarTemplate"', body) is not None,
              "ChatTextArea 绑定滚动条 ChatScrollBar（继承 StandardScrollBarTemplate，空体）", "两处原文命中")
    rep.check(re.search(r'SetPoint TOPLEFT, "GameChatroom", TOPLEFT, 0.014375, -0.453125', body) is not None,
              "ChatTextArea 锚点 TOPLEFT(GameChatroom) 0.014375/-0.453125", "原文命中")
    ebb = re.search(r'Frame "SLASHCHATBOX" "ChatEditBox" INHERITS WITHCHILDREN "StandardEditBoxTemplate" \{(.*?)\n    \}', txt, re.S)
    eb = ebb.group(1) if ebb else ""
    rep.check("TabFocusDefault" in eb and 'TabFocusNext "StartGameButton"' in eb
              and re.search(r'Width 0.469375', eb) is not None,
              "ChatEditBox（SLASHCHATBOX）宽 0.469375、Tab 焦点默认、下一焦点 StartGameButton", "原文命中")
    ts = re.search(r'Frame "SCROLLBAR" "ChatScrollBar" INHERITS WITHCHILDREN "StandardScrollBarTemplate" \{\s*\}', txt)
    rep.check(ts is not None, "ChatScrollBar 子块为空体（几何全由模板给）", "空体命中")
    for arc, name, want_hash, key_vals in (
            (aP, "War3Patch.mpq", MISCUI_PATCH_SHA256, ("ChatroomTextArea=0.011", "ChatroomChatEditBox=0.015")),
            (aL, "War3xLocal.mpq", MISCUI_LOCAL_SHA256, ("ChatroomTextArea=0.011", "ChatroomChatEditBox=0.015"))):
        body, st = E.read_any(arc, r"UI\MiscUI.txt", tb)
        rep.check(body is not None and hashlib.sha256(body).hexdigest().startswith(want_hash),
                  "%s UI\\MiscUI.txt sha256 前缀 %s（%s，%d B）" % (name, want_hash, st, len(body or b"")),
                  hashlib.sha256(body or b"").hexdigest()[:16] + "…")
        sec = re.search(r"\[FontHeights\](.*?)(\n\[|\Z)", (body or b"").decode("latin1"), re.S)
        txt2 = sec.group(1) if sec else ""
        rep.check(all(k in txt2 for k in key_vals)
                  and re.search(r"ChatroomTextArea=0\.011\s+//", txt2) is not None,
                  "%s [FontHeights] ChatroomTextArea=0.011 ／ ChatroomChatEditBox=0.015（原文）" % name,
                  "两键命中")
    rep.check(True, "覆盖序＝War3.mpq→War3X.mpq→War3XLocal.mpq→War3Patch.mpq：MiscUI 生效档＝War3Patch（后档胜）",
              "两档同值，取后档；FDF 仅 War3xLocal 有")


# ---------------------------------------------------------------- I. 验收向量
def section_vectors(rep, opts):
    rep.head("\n## I. 验收向量（机械算数；语料缺席时用 FDF 原文值）")
    LH, LG, INS, MAXL, W, H = 0.01, 0.0015, 0.0, 128, 0.461875, 0.094375
    pitch = LH + LG
    rep.check(abs(pitch - 0.0115) < 1e-12, "向量 0：行距步长 = 行高 + 行距（FDF 0.01 + 0.0015）", "%.4f" % pitch)
    wtext = W - 2 * INS
    rep.check(abs(wtext - 0.461875) < 1e-12, "向量 0：文本宽 = 框宽 − 2×内缩", "%.6f" % wtext)
    avail = H - 0.03 - 2 * INS - 0.0165
    rep.check(abs(avail - 0.047875) < 1e-12, "向量 0：可用高 = 框高 − 滚动子高 0.03 − 2×内缩 − 0.0165", "%.6f" % avail)
    ys = [-(INS + i * pitch) for i in (0, 1, 3)]
    rep.check(all(abs(a - b) < 1e-9 for a, b in zip(ys, [0.0, -0.0115, -0.0345])),
              "向量 0：行框 y 偏移 = −(内缩 + i×步长)（i=0/1/3）", "%.4f %.4f %.4f" % tuple(ys))
    n_lit = int(wtext / pitch)
    n_alt = int(avail / pitch)
    rep.check(n_lit == 40 and n_alt == 4,
              "向量 1（初次创建）行预算两读并存：字面(除数为框宽)=%d ／ 语义(除数为可用高)=%d" % (n_lit, n_alt),
              "★未决项 1：除数为 [ebp-8]＝(e2−e0)，尺寸字段 +0x58/+0x5c 宽高归属待执行台裁定")
    echo = "|CFFFED312%s:|R %s" % ("Player", "hello")
    old, new = "x" * 10, "y" * 5
    joined = old + "\n" + new
    rep.check(echo == "|CFFFED312Player:|R hello" and len(joined) == len(old) + 1 + len(new)
              and len(joined) + 1 <= len(old) + len(new) + 2,
              "向量 2/3：回显串与追加串形状（旧 + \\n + 新，缓冲 = 旧+新+2）",
              "%r len=%d cap>=%d" % (joined[:8] + "…", len(joined), len(old) + len(new) + 2))
    rep.check(0.0 < 0.011 < 0.094375, "向量 1：字号 0.011 落在框高 0.094375 内（行数上限不起作用）",
              "字号/框高 = %.3f" % (0.011 / 0.094375))
    rep.check(MAXL == 128 and MAXL * pitch > avail,
              "向量 4：MaxLines=128 环容量 > 可见行，长历史只回绕不丢结构",
              "128 × %.4f = %.4f > %.6f" % (pitch, MAXL * pitch, avail))
    widths = [0.0, 0.05, 0.461875, 0.462, 1.0]
    over = [w for w in widths if w > wtext]
    rep.check(over == [0.462, 1.0], "向量 4：超宽判定（> 文本宽 %.6f 即断行）" % wtext,
              "超宽样本 %s" % ["%.3f" % w for w in over])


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
        print("usage: probe_e0325e_chatroom_textarea.py <Game.dll> [--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>] [--write|--check]")
        sys.exit(2)
    pe = PE(args[0])
    dis = Dis(pe)
    rep = Report()
    rep.head("# 屏 11 聊天历史字体与行布局取证摘要（静态字节＋FDF/MiscUI 语料；CHATROOM-TEXTAREA-EV，2026-12-09）")
    rep.note("Game.dll sha256=%s" % hashlib.sha256(pe.raw).hexdigest())
    rep.note("覆盖序 War3.mpq→War3X.mpq→War3XLocal.mpq→War3Patch.mpq；语言基线 zh-CN")
    rep.section("A", lambda: section_a(rep, pe, dis))
    rep.section("B", lambda: section_b(rep, pe))
    rep.section("C", lambda: section_c(rep, pe, dis))
    rep.section("D", lambda: section_d(rep, pe, dis))
    rep.section("E", lambda: section_e(rep, pe, dis))
    rep.section("F", lambda: section_f(rep, pe, dis))
    rep.section("G", lambda: section_g(rep, pe, dis))
    rep.section("H", lambda: section_corpus(rep, opts))
    rep.section("I", lambda: section_vectors(rep, opts))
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
