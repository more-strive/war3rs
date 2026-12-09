# probe_e0325f_chat_layout_ev2.py v1 -- 菜单线纯取证（CHAT-LAYOUT-EV2，E-0325 增补四，2026-12-09）：
#   清账 e0325.md 增补三（CHATROOM-TEXTAREA-EV，R150）沿留清单前四项：①行预算除数槽与行框尺寸字段归属
#   ②FUN_6f0a9390 位移对语义 ③setter 后 FUN_6f0bd630 重算链 ④接收追加（case 9）入参构造站。
#   通道：零桥 capstone 静态逐句钉（A/D/E/F/G/I 静态节）＋ Unicorn 真字节执行台（e0325f_chat_layout_sections.py
#   的 B–G 节与 I 节；装配见 e0325f_chat_layout_rig.py）＋ FDF 语料（War3xLocal.mpq 标准模板滚动条宽）。
#   顺带（G/G-static 节）：增补三未决 6 的 +0x21c 谓词、滚到底/填行体全支、环下标映射、清空体、行解析断行宽；
#   （I/I-static 节）屏 11 运行期滚动条宽＝标准模板 Width 0.0165 的施加链（FDF Width→定义→INHERITS→apply[24] 首站
#   绑定趟→走查器→apply[13] 族内基座→Width/Height 施加叶），运行期行宽＝0.428875。
#   零 REA job、零启动 War3.exe、零 attach、确定性输出（摘要不含地址）。
# 用法：
#   python -I evidence/parsers/probe_e0325f_chat_layout_ev2.py <Game.dll> [--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>] [--write|--check]
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
if HERE not in sys.path:
    sys.path.insert(0, HERE)

import probe_e0325e_chatroom_textarea as E25E  # noqa: E402  （PE/Dis/Report 与 E-0130 基线哈希）
from probe_e0325e_chatroom_textarea import Dis, PE, Report  # noqa: E402
import e0325f_chat_layout_rig as R  # noqa: E402
import e0325f_chat_layout_sections as S  # noqa: E402
from e0325f_chat_layout_rig import f32  # noqa: E402

GAME_DLL_SHA256 = E25E.GAME_DLL_SHA256
MPQ_PATCH_SHA256 = E25E.MPQ_PATCH_SHA256
MPQ_LOCAL_SHA256 = E25E.MPQ_LOCAL_SHA256
FDF_CHATROOM_SHA256 = E25E.FDF_CHATROOM_SHA256
STD_TEMPLATES_SHA256 = "5abcba7ab502e5bb5f703eb6e6428aa557f675a4e626049b56fbf256c0c3d73a"  # War3xLocal.mpq 档
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0325f-chat-layout-ev2.txt"))

VA_LAYOUT, VA_FRAME_UPDATE, VA_GETRECT = 0x6F0B5C90, 0x6F0B6120, 0x6F0BCE10
VA_SET_H = 0x6F0BD7C0
VA_SET_W, VA_RING, VA_EVAL, VA_SOLVE, VA_COMMIT, VA_SETSCALE = (0x6F0BD960, 0x6F0BD630, 0x6F0BD240,
                                                                          0x6F0BC910, 0x6F0BD920, 0x6F0BD7E0)
VA_SHADOW_SET, VA_SLOT66, VA_DISPATCH = 0x6F0A9390, 0x6F0AA2D0, 0x6F2D1B70
VA_CASE9, VA_CASE5 = 0x6F2C92E0, 0x6F2DC3E0
F_CHAT_FMT, F_UNKNOWN = 0x6F98281C, 0x6F982818
VA_TYPE_TABLE, VA_INHERITS_TABLE, VA_APPLY_TABLE = 0x6F956EE8, 0x6FB66028, 0x6F95A4A0


def hx(v):
    return "0x%08x" % v


def f32v(b):
    return struct.unpack("<f", struct.pack("<I", b))[0]


def pin(rep, dis, va, mn, sub, label):
    """单指令钉：va 处指令＝mnemonic 且 op_str 含 sub。"""
    try:
        i = dis.at(va)
        ok = i.mnemonic == mn and sub in i.op_str
        rep.check(ok, label, "got=%s %s" % (i.mnemonic, i.op_str))
    except Exception as exc:  # 不可解码即红
        rep.check(False, label, "EXC %s" % type(exc).__name__)


def seq(rep, dis, va, items, label):
    """自 va 起顺序步进逐指令钉（items＝(mnemonic, op_str 子串)）。"""
    try:
        cur, bad = va, []
        for mn, sub in items:
            i = dis.at(cur)
            if i.mnemonic != mn or sub not in i.op_str:
                bad.append("0x%08x=%s %s" % (cur, i.mnemonic, i.op_str))
            cur += i.size
        rep.check(not bad, label, bad[0] if bad else "")
    except Exception as exc:
        rep.check(False, label, "EXC %s" % type(exc).__name__)


def callers(pe, target):
    """.text 内 E8/E9 直达站（先验两通道之一；虚槽路径不在此列）。"""
    out = []
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name != ".text":
            continue
        data = pe.raw[rawptr:rawptr + min(vsize, rawsize)]
        base = pe.base + vaddr
        j = data.find(b"\xe8")
        while j >= 0:
            if j + 5 <= len(data):
                if data[j] in (0xE8, 0xE9):
                    rel = struct.unpack_from("<i", data, j + 1)[0]
                    if base + j + 5 + rel == target:
                        out.append(base + j)
            j = data.find(b"\xe8", j + 1)
        j = data.find(b"\xe9")
        while j >= 0:
            if j + 5 <= len(data) and data[j] == 0xE9:
                rel = struct.unpack_from("<i", data, j + 1)[0]
                if base + j + 5 + rel == target:
                    out.append(base + j)
            j = data.find(b"\xe9", j + 1)
    return sorted(set(out))


def section_a(rep, pe, dis):
    rep.head("\n## A. 目标身份＋行框几何体 FUN_6f0b5c90 逐句钉（除数槽＝e2−e0−2×内缩＝内高；首调＝滚动条高）")
    sha = hashlib.sha256(pe.raw).hexdigest()
    rep.check(sha == GAME_DLL_SHA256, "Game.dll sha256", sha)
    ins = dis.range(VA_LAYOUT, 0x6F0B5FF5)
    rep.check(len(ins) == 225 and ins[-1].address == 0x6F0B5FF4 and ins[-1].mnemonic == "ret" and pe.read(0x6F0B5FF5, 1) == b"\xcc",
              "行框几何体真体域 [0x6f0b5c90,0x6f0b5ff5)（225 条，ret 后 int3）", "n=%d last=0x%08x" % (len(ins), ins[-1].address))
    seq(rep, dis, 0x6F0B5CAF, [("mov", "eax, dword ptr [esi + 0xb4]"), ("lea", "ecx, [ebp - 0x2c]"), ("push", "edi"), ("lea", "edi, [esi + 0xb4]"), ("push", "ecx"), ("mov", "eax, dword ptr [eax + 0x10]"),
                               ("mov", "ecx, edi"), ("movups", "xmmword ptr [ebp - 0x2c], xmm0"), ("call", "eax"), ("test", "eax, eax"),
                               ("je", "0x6f0b5fec")], "①矩形 getter 虚调（布局表+0x10＝FUN_6f0bce10，出参 [ebp-0x2c] 16B）失败即返")
    seq(rep, dis, 0x6F0B5CD3, [("movups", "xmm1, xmmword ptr [ebp - 0x2c]"), ("mov", "ecx, dword ptr [esi + 0x20c]"),
                               ("movss", "xmm2, dword ptr [ebp - 0x24]"), ("add", "ecx, 0xb4"), ("movss", "xmm0, dword ptr [esi + 0x218]"),
                               ("subss", "xmm2, xmm1"), ("mulss", "xmm0, dword ptr [0x6f95ad98]"), ("mov", "dword ptr [esi + 0x224], 0"),
                               ("mov", "eax, dword ptr [ecx]"), ("subss", "xmm2, xmm0"), ("movaps", "xmm0, xmm1"),
                               ("shufps", "xmm0, xmm1, 0xff"), ("subss", "xmm0, dword ptr [ebp - 0x28]"),
                               ("mov", "eax, dword ptr [eax + 0x18]"), ("movss", "dword ptr [ebp - 8], xmm2"),
                               ("movaps", "xmmword ptr [ebp - 0x40], xmm0"), ("call", "eax")],
        "②xmm1＝{e0,e1,e2,e3}；xmm2＝e2−e0（xmm1 低道＝e0）−2×内缩→[ebp-8]（内高）；xmm0＝e3−e1（shufps 0xff 取 e3）→[ebp-0x40]；"
        "ecx＝[+0x20c]+0xb4（滚动条布局）虚调 +0x18（宽 getter）")
    seq(rep, dis, 0x6F0B5D26, [("movaps", "xmm1, xmmword ptr [ebp - 0x40]"), ("movss", "xmm0, dword ptr [esi + 0x218]"),
                               ("mulss", "xmm0, dword ptr [0x6f95ad98]"), ("push", "ecx"), ("mov", "ecx, dword ptr [esi + 0x20c]"),
                               ("fstp", "dword ptr [ebp - 4]"), ("subss", "xmm1, dword ptr [ebp - 4]"), ("add", "ecx, 0xb4"),
                               ("subss", "xmm1, xmm0"), ("movss", "xmm0, dword ptr [ebp - 8]"), ("movss", "dword ptr [esp], xmm0"),
                               ("subss", "xmm1, dword ptr [0x6f95c758]"), ("movaps", "xmmword ptr [ebp - 0x40], xmm1"),
                               ("call", "0x6f0bd7c0")],
        "③[ebp-0x40]＝(e3−e1)−滚动条宽−2×内缩−0.0165（行框宽）；call FUN_6f0bd7c0 的 ECX＝滚动条布局、栈参＝[ebp-8]＝e2−e0−2×内缩")
    seq(rep, dis, 0x6F0B5D6E, [("movss", "xmm0, dword ptr [esi + 0x218]"), ("xorps", "xmm0, xmmword ptr [0x6f95a590]"),
                               ("mov", "ecx, dword ptr [esi + 0x20c]"), ("push", "1"), ("sub", "esp, 8"), ("add", "ecx, 0xb4"),
                               ("movss", "dword ptr [esp + 4], xmm0"), ("movss", "dword ptr [esp], xmm0"), ("push", "2"), ("push", "edi"),
                               ("push", "2"), ("call", "0x6f0bd8a0"), ("movss", "xmm1, dword ptr [esi + 0x214]"),
                               ("addss", "xmm1, dword ptr [esi + 0x210]"), ("movss", "xmm2, dword ptr [ebp - 8]"), ("divss", "xmm2, xmm1"),
                               ("comiss", "xmm2, dword ptr [0x6f950d84]"), ("jbe", "0x6f0b5dd4"), ("movaps", "xmm0, xmm2"),
                               ("call", "0x6f7712e0"), ("mov", "ecx, eax"), ("mov", "dword ptr [ebp - 8], eax"), ("jmp", "0x6f0b5dec"),
                               ("movss", "xmm0, dword ptr [0x6f95c75c]"), ("subss", "xmm0, xmm2"), ("call", "0x6f7712e0"),
                               ("mov", "ecx, eax"), ("neg", "ecx"), ("mov", "dword ptr [ebp - 8], ecx")],
        "④滚动条施锚 (2,文本区,2,−内缩,−内缩,1)；步长＝行距+行高；行预算＝floor(内高÷步长)（正支 ftol 截断、非正支 0.99999−v 取负）")
    seq(rep, dis, 0x6F0B5EC7, [("mov", "dword ptr [ebp - 0x1c], 0x3a83126f"), ("mov", "dword ptr [ebp - 0x18], 0xba83126f"),
                               ("mov", "dword ptr [ecx + edx], eax"), ("mov", "eax, dword ptr [esi + 0x204]"), ("mov", "ecx, dword ptr [edx + eax]"),
                               ("mov", "eax, dword ptr [ecx + 0x10]"), ("or", "eax, 2"), ("or", "dword ptr [ecx + 0xc], eax"),
                               ("lea", "eax, [ebp - 0x1c]"), ("push", "eax"), ("push", "ecx"), ("mov", "eax, esp"),
                               ("mov", "dword ptr [eax], 0xff000000"), ("mov", "ecx, dword ptr [esi + 0x204]"), ("mov", "ecx, dword ptr [ecx + edx]"),
                               ("call", "0x6f0a9390")],
        "⑤新行框：位移对 {0x3a83126f=0.001, 0xba83126f=−0.001} 入栈、旗 [+0xc]|=[+0x10]|2、FUN_6f0a9390(行框, 0xff000000, &对)")
    seq(rep, dis, 0x6F0B5F08, [("mov", "eax, dword ptr [esi + 0x204]"), ("movss", "xmm0, dword ptr [ebp - 0x10]"), ("push", "ecx"),
                               ("mov", "ecx, dword ptr [ebp - 4]"), ("movss", "dword ptr [esp], xmm0"), ("mov", "ecx, dword ptr [eax + ecx*4]"),
                               ("add", "ecx, 0xb4"), ("call", "0x6f0bd7c0"), ("mov", "eax, dword ptr [esi + 0x204]"),
                               ("movaps", "xmm0, xmmword ptr [ebp - 0x40]"), ("push", "ecx"), ("mov", "ecx, dword ptr [ebp - 4]"),
                               ("movss", "dword ptr [esp], xmm0"), ("mov", "ecx, dword ptr [eax + ecx*4]"), ("add", "ecx, 0xb4"),
                               ("call", "0x6f0bd960")],
        "⑥行框高 setter FUN_6f0bd7c0(行布局, [ebp-0x10]＝行高 +0x210)；行框宽 setter FUN_6f0bd960(行布局, [ebp-0x40]＝行框宽)")
    seq(rep, dis, 0x6F0B5F87, [("movss", "xmm0, dword ptr [ebp - 0x14]"), ("addss", "xmm1, dword ptr [esi + 0x218]"),
                               ("xorps", "xmm1, xmmword ptr [0x6f95a590]"), ("movss", "dword ptr [esp + 4], xmm1"),
                               ("movss", "dword ptr [esp], xmm0"), ("push", "0"), ("push", "eax"), ("mov", "eax, dword ptr [esi + 0x204]"),
                               ("push", "0"), ("mov", "ecx, dword ptr [eax + ecx*4]"), ("add", "ecx, 0xb4"), ("call", "0x6f0bd8a0"),
                               ("mov", "eax, dword ptr [esi + 0x204]"), ("mov", "ecx, dword ptr [ebp - 4]"), ("mov", "ecx, dword ptr [eax + ecx*4]"),
                               ("mov", "eax, dword ptr [ecx]"), ("call", "dword ptr [eax + 0xd0]")],
        "⑦行框施锚 (0 TOPLEFT, 文本区布局, 0 TOPLEFT, x=+内缩, y=−(内缩+i×步长), 1) 后 vt+0xd0 隐藏")
    pin(rep, dis, 0x6F0B5FE2, "mov", "dword ptr [esi + 0x220], 1", "⑧尾置脏 +0x220=1")
    pin(rep, dis, 0x6F0B5CFC, "mov", "dword ptr [esi + 0x224], 0", "入口清 +0x224（「待重建行」标）")
    consts = [(0x6F95AD98, 2.0, "2.0f"), (0x6F95C758, 0.0165, "0.0165f"), (0x6F95C75C, 0.99999, "0.99999f"), (0x6F950D84, 0.0, "0.0f"),
              (0x6F95A590, struct.unpack("<f", struct.pack("<I", 0x80000000))[0], "−0.0 符号掩码")]
    for va, want, name in consts:
        got = pe.f32at(va)
        rep.check(got == f32(want), "常量 %s @0x%08x（f32 位型 %s）" % (name, va, hx(struct.unpack("<I", struct.pack("<f", got))[0])), repr(got))
    rep.check(pe.read(0x6F95A590, 16) == struct.pack("<4I", 0x80000000, 0x80000000, 0x80000000, 0x80000000), "0x6f95a590＝{0x80000000}×4（xorps 符号翻转）")
    rep.check(struct.unpack("<2d", pe.read(0x6F9517C0, 16)) == (0.0, 4294967296.0), "0x6f9517c0＝{0.0, 2^32}（无符号 int→double 转换对）")
    seq(rep, dis, 0x6F095A6F, [("lea", "ecx, [esi + 0x1c]"), ("call", "0x6f0516f0"), ("push", "dword ptr [ebp + 8]"), ("test", "eax, eax"),
                               ("mov", "ecx, 0x6f950d90"), ("cmovne", "ecx, eax"), ("push", "ecx"), ("mov", "ecx, dword ptr [ebp + 0xc]"),
                               ("call", "0x6f0a1380")],
        "走查器 FUN_6f095a50：取子定义名（缺省空串）→FUN_6f0a1380（CFrame::SetName）(内嵌滚动条帧对象＝[rt+0x20c], 名, apply 第 1 参)")
    seq(rep, dis, 0x6F095A8D, [("mov", "ecx, esi"), ("call", "0x6f094de0"), ("push", "dword ptr [ebp + 0x10]"), ("mov", "edx, dword ptr [ebp + 0xc]"),
                               ("push", "dword ptr [ebp + 8]"), ("push", "dword ptr [ebp - 4]"), ("call", "dword ptr [ebp - 8]"), ("pop", "esi"),
                               ("mov", "esp, ebp"), ("pop", "ebp"), ("ret", "0xc")],
        "尾：按子定义型 id 查 apply 表 0x6f95a4a0→apply[型](ECX=子定义, EDX=内嵌滚动条帧对象, 栈＝运行帧, 第 1 参, 第 3 参)——滚动条 FDF 属性落在内嵌帧")
    rep.check(pe.u32(0x6F95A4A0 + 4 * 2) == 0x6F092C50 and pe.u32(0x6F95A4A0 + 4 * 24) == 0x6F094840, "apply 表 0x6f95a4a0：[2]＝CONTROL apply FUN_6f092c50（apply[24] 首调的基座施加）、[24]＝TEXTAREA apply FUN_6f094840",
              "[2]=%s [24]=%s" % (hx(pe.u32(0x6F95A4A0 + 8)), hx(pe.u32(0x6F95A4A0 + 0x60))))
    seq(rep, dis, VA_GETRECT, [("push", "ebp"), ("mov", "ebp, esp"), ("cmp", "dword ptr [ecx + 0x54], 0"), ("jne", "0x6f0bce1f"),
                               ("xor", "eax, eax"), ("pop", "ebp"), ("ret", "4"), ("mov", "eax, dword ptr [ebp + 8]"),
                               ("movdqu", "xmm0, xmmword ptr [ecx + 0x44]"), ("movdqu", "xmmword ptr [eax], xmm0"), ("mov", "eax, 1"), ("pop", "ebp"), ("ret", "4")],
        "矩形 getter FUN_6f0bce10：+0x54==0 返 0；否则出参＝movdqu [+0x44..+0x53] 四浮点、返 1（不自求值）")
    seq(rep, dis, VA_SET_W + 3, [("movss", "xmm0, dword ptr [ebp + 8]"), ("movss", "dword ptr [ecx + 0x58], xmm0"), ("mov", "dword ptr [ebp + 8], 0"),
                             ("pop", "ebp"), ("jmp", "0x6f0bd630")], "FUN_6f0bd960＝宽因子 setter（写 +0x58，栈参改 0 后尾跳 FUN_6f0bd630(0)）")
    seq(rep, dis, VA_SET_H + 3, [("movss", "xmm0, dword ptr [ebp + 8]"), ("movss", "dword ptr [ecx + 0x5c], xmm0"), ("mov", "dword ptr [ebp + 8], 0"),
                                    ("pop", "ebp"), ("jmp", "0x6f0bd630")], "FUN_6f0bd7c0＝高因子 setter（写 +0x5c，同尾跳）")
    seq(rep, dis, 0x6F0B5846, [("mov", "ecx, dword ptr [esi + 0x20c]"), ("add", "ecx, 0xb4"), ("mov", "dword ptr [esp], 0x3cf5c28f"),
                               ("call", "0x6f0bd960")], "ctor：`FUN_6f0bd960(滚动条布局, 0.03f)`＝滚动条宽 0.03（增补三记「高 0.03f」勘正）")
    seq(rep, dis, VA_FRAME_UPDATE, [("push", "ebp"), ("mov", "ebp, esp"), ("push", "esi"), ("mov", "esi, ecx"), ("cmp", "dword ptr [esi + 0x224], 0"),
                                    ("je", "0x6f0b6134"), ("call", "0x6f0b5c90"), ("cmp", "dword ptr [esi + 0x228], 0"), ("je", "0x6f0b6144"),
                                    ("mov", "ecx, esi"), ("call", "0x6f0b6520"), ("cmp", "dword ptr [esi + 0x220], 0"), ("je", "0x6f0b6154"),
                                    ("mov", "ecx, esi"), ("call", "0x6f0b6180"), ("push", "dword ptr [ebp + 0x10]"), ("movss", "xmm0, dword ptr [ebp + 0xc]"),
                                    ("mov", "ecx, esi"), ("sub", "esp, 8"), ("movss", "dword ptr [esp + 4], xmm0"), ("movss", "xmm0, dword ptr [ebp + 8]"),
                                    ("movss", "dword ptr [esp], xmm0"), ("call", "0x6f0a3680"), ("pop", "esi"), ("pop", "ebp"), ("ret", "0xc")],
        "帧更新体 FUN_6f0b6120：+0x224≠0→行构建；+0x228≠0→行解析 FUN_6f0b6520；+0x220≠0→滚到底/填行 FUN_6f0b6180；尾基座更新 FUN_6f0a3680")
    c_layout = callers(pe, VA_LAYOUT)
    rep.check(c_layout == [0x6F0B612F] and callers(pe, 0x6F0B6520) == [0x6F0B613F] and callers(pe, 0x6F0B6180) == [0x6F0B614F],
              "三体直调站各恰 1（帧更新体内）；FUN_6f0b5c90 无其他直调入口", "5c90=%s" % (" ".join("0x%08x" % a for a in c_layout)))


def section_e_static(rep, pe, dis):
    rep.head("\n## E-static. 失效环与拉取式求值逐句钉（FUN_6f0bd630／bd240／bc910／bd920／bd7e0／环泵 bd6b0·bd280）")
    seq(rep, dis, VA_RING, [("push", "ebp"), ("mov", "ebp, esp"), ("cmp", "dword ptr [ebp + 8], 0"), ("push", "esi"), ("mov", "esi, ecx"),
                            ("je", "0x6f0bd645"), ("mov", "eax, dword ptr [esi]"), ("call", "dword ptr [eax + 4]"), ("test", "eax, eax"),
                            ("jne", "0x6f0bd6a0"), ("test", "esi, esi"), ("je", "0x6f0bd653"), ("mov", "edx, dword ptr [0x6fb66418]"),
                            ("add", "edx, esi"), ("jmp", "0x6f0bd658"), ("mov", "edx, 0x6fb6641c")],
        "FUN_6f0bd630(布局, param)：param≠0 先虚调槽1 试求值、成功即返（不重复入环）；否则取环节点＝DAT_6fb66418+布局")
    seq(rep, dis, 0x6F0BD658, [("push", "edi"), ("mov", "edi, dword ptr [edx]"), ("test", "edi, edi"), ("je", "0x6f0bd688"),
                               ("mov", "ecx, dword ptr [edx + 4]"), ("test", "ecx, ecx"), ("jg", "0x6f0bd66a"), ("not", "ecx"), ("jmp", "0x6f0bd671"),
                               ("mov", "eax, edx"), ("sub", "eax, dword ptr [edi + 4]"), ("add", "ecx, eax"),
                               ("mov", "dword ptr [ecx], edi"), ("mov", "ecx, dword ptr [edx]"), ("mov", "eax, dword ptr [edx + 4]"),
                               ("mov", "dword ptr [ecx + 4], eax"), ("mov", "dword ptr [edx], 0"), ("mov", "dword ptr [edx + 4], 0")],
        "环节点已在环内则先摘出（前驱/后继互指）")
    seq(rep, dis, 0x6F0BD688, [("mov", "ecx, dword ptr [0x6fb6641c]"), ("mov", "dword ptr [edx], ecx"), ("pop", "edi"), ("mov", "eax, dword ptr [ecx + 4]"),
                               ("mov", "dword ptr [edx + 4], eax"), ("mov", "dword ptr [ecx + 4], esi"), ("mov", "dword ptr [0x6fb6641c], edx"),
                               ("pop", "esi"), ("pop", "ebp"), ("ret", "4")],
        "尾段：头插环 0x6fb6641c（节点.next＝旧首、旧首.prev＝节点、环首＝节点）——待重算标记集合，非即时重算")
    seq(rep, dis, 0x6F002E00, [("mov", "eax, 0x6fb6641c"), ("not", "eax"), ("push", "0x6f943e70"), ("mov", "dword ptr [0x6fb66420], eax"),
                               ("call", "0x6f77121f"), ("pop", "ecx"), ("ret", "")],
        "0x6f002e00＝失效环静态初始化桩（环尾哨兵＝~环首＋atexit；E-0143 ②勘误复引）")
    seq(rep, dis, 0x6F0BD254, [("call", "0x6f0bc910"), ("test", "eax, eax"), ("jne", "0x6f0bd262"), ("pop", "esi"), ("mov", "esp, ebp"), ("pop", "ebp"),
                               ("ret", ""), ("mov", "eax, dword ptr [esi]"), ("lea", "ecx, [ebp - 0x10]"), ("push", "ecx"), ("mov", "ecx, esi"),
                               ("call", "dword ptr [eax + 0xc]")],
        "槽1 FUN_6f0bd240＝求值编排：FUN_6f0bc910 解四分量入 16B 栈缓冲，成功才虚调槽3（提交）")
    seq(rep, dis, 0x6F0BC918, [("call", "0x6f0bcef0"), ("mov", "edi, dword ptr [ebp + 8]"), ("fstp", "dword ptr [ebp - 4]"), ("movss", "xmm0, dword ptr [ebp - 4]"),
                               ("movss", "dword ptr [edi + 4], xmm0"), ("ucomiss", "xmm0, dword ptr [0x6fbba120]"), ("lahf", ""), ("test", "ah, 0x44"),
                               ("jnp", "0x6f0bc9a9"), ("mov", "ecx, esi"), ("call", "0x6f0bc840"), ("fstp", "dword ptr [ebp + 8]"),
                               ("movss", "xmm0, dword ptr [ebp + 8]"), ("movss", "dword ptr [edi], xmm0"), ("ucomiss", "xmm0, dword ptr [0x6fbba120]"),
                               ("lahf", ""), ("test", "ah, 0x44"), ("jnp", "0x6f0bc9a9")],
        "求解瀑布 FUN_6f0bc910：c1←FUN_6f0bcef0（左列边）、c0←FUN_6f0bc840（末行边）；逐分量比哨兵 DAT_6fbba120")
    seq(rep, dis, 0x6F0BC95A, [("mov", "ecx, esi"), ("call", "0x6f0bd6d0"), ("fstp", "dword ptr [ebp + 8]"), ("movss", "xmm0, dword ptr [ebp + 8]"),
                               ("movss", "dword ptr [edi + 0xc], xmm0"), ("ucomiss", "xmm0, dword ptr [0x6fbba120]"), ("lahf", ""), ("test", "ah, 0x44"),
                               ("jnp", "0x6f0bc9a9"), ("mov", "ecx, esi"), ("call", "0x6f0bdaa0"), ("fstp", "dword ptr [ebp + 8]"),
                               ("movss", "xmm0, dword ptr [ebp + 8]"), ("movss", "dword ptr [edi + 8], xmm0"), ("ucomiss", "xmm0, dword ptr [0x6fbba120]"),
                               ("lahf", ""), ("test", "ah, 0x44"), ("jnp", "0x6f0bc9a9"), ("pop", "edi"), ("mov", "eax, 1"), ("pop", "esi"),
                               ("mov", "esp, ebp"), ("pop", "ebp"), ("ret", "4")],
        "c3←FUN_6f0bd6d0（右列边）、c2←FUN_6f0bdaa0（首行边）；全成返 1（任一哨兵返 0）")
    seq(rep, dis, 0x6F0BD923, [("push", "esi"), ("mov", "esi, dword ptr [ebp + 8]"), ("push", "edi"), ("mov", "edi, ecx"), ("push", "esi"),
                               ("mov", "eax, dword ptr [edi]"), ("mov", "dword ptr [edi + 0x54], 1"), ("call", "dword ptr [eax]"), ("cmp", "dword ptr [edi + 0x64], 0"),
                               ("movdqu", "xmm0, xmmword ptr [esi]"), ("movdqu", "xmmword ptr [edi + 0x44], xmm0"), ("je", "0x6f0bd94e"),
                               ("push", "1"), ("mov", "ecx, edi"), ("call", "0x6f0bc8d0"), ("mov", "eax, dword ptr [edi + 0x54]"), ("pop", "edi"),
                               ("pop", "esi"), ("pop", "ebp"), ("ret", "4")],
        "槽3 FUN_6f0bd920＝提交：+0x54=1 → 槽0（位掩码失效分发）→存四分量 → +0x64≠0 时额外通知")
    seq(rep, dis, 0x6F0BD7E3, [("movss", "xmm2, dword ptr [ebp + 8]"), ("xorps", "xmm1, xmm1"), ("movaps", "xmm0, xmm2"), ("xor", "eax, eax"),
                               ("subss", "xmm0, dword ptr [ecx + 0x60]"), ("cvtss2sd", "xmm0, xmm0"), ("andpd", "xmm0, xmmword ptr [0x6f95a890]"),
                               ("cvtsd2ss", "xmm1, xmm0"), ("movss", "xmm0, dword ptr [0x6f95a884]"), ("comiss", "xmm0, xmm1"), ("seta", "al"),
                               ("test", "eax, eax"), ("jne", "0x6f0bd828"), ("mov", "dword ptr [ecx + 0x54], eax"), ("movss", "dword ptr [ecx + 0x60], xmm2"),
                               ("mov", "dword ptr [ebp + 8], eax"), ("pop", "ebp"), ("jmp", "0x6f0bd630")],
        "尺度 setter FUN_6f0bd7e0：|Δ|≥2.3841858e-07 才清 +0x54、写 +0x60、尾跳 FUN_6f0bd630(0)")
    seq(rep, dis, 0x6F0A43C0, [("push", "esi"), ("mov", "esi, ecx"), ("call", "0x6f0bd240"), ("test", "eax, eax"), ("jne", "0x6f0a43ce"),
                               ("pop", "esi"), ("ret", ""), ("mov", "eax, dword ptr [esi - 0xb4]"), ("lea", "ecx, [esi - 0xb4]"),
                               ("call", "dword ptr [eax + 0xe4]"), ("mov", "eax, 1"), ("pop", "esi"), ("ret", "")],
        "拉取触发例：布局槽 FUN_6f0a43c0＝先槽1 求值、成功再调帧 vt+0xe4（渲染通知）——消费点拉取；环的遍历方不在 0x6f002e00（E-0143 ③）")
    seq(rep, dis, 0x6F0BD6B0, [("mov", "ecx, dword ptr [0x6fb66420]"), ("test", "ecx, ecx"), ("jle", "0x6f0bd6c1"), ("call", "0x6f0bd280"),
                               ("jmp", "0x6f0bd6b0"), ("ret", "")],
        "环泵 FUN_6f0bd6b0：取环尾布局指针 [0x6fb66420]（空环＝按位取反哨兵→退出），非空则循环调 FUN_6f0bd280(该布局) 直至环空（E-0297：每帧回调 FUN_6f09be30 先泵环，复引）")
    seq(rep, dis, 0x6F0BD298, [("mov", "esi, dword ptr [edx]"), ("test", "esi, esi"), ("je", "0x6f0bd2c7"), ("mov", "ecx, dword ptr [edx + 4]"),
                               ("test", "ecx, ecx"), ("jg", "0x6f0bd2a9"), ("not", "ecx"), ("jmp", "0x6f0bd2b0")],
        "FUN_6f0bd280 首段：该布局的环节点（布局＋DAT_6fb66418；布局指针为 0 则取环头）后继非零（在环内）→按前驱字（正数原值／否则按位取反＋地址差）摘出、节点两字清零")
    seq(rep, dis, 0x6F0BD2C7, [("xor", "esi, esi"), ("lea", "edi, [ebx + 8]"), ("lea", "esp, [esp]"), ("mov", "ecx, dword ptr [edi]"), ("test", "ecx, ecx"),
                               ("je", "0x6f0bd2f0"), ("mov", "eax, dword ptr [ecx]"), ("call", "dword ptr [eax + 0xc]"), ("test", "eax, eax"),
                               ("je", "0x6f0bd2f0"), ("cmp", "dword ptr [eax + 0x34], 0"), ("je", "0x6f0bd2f0"), ("mov", "ecx, eax"),
                               ("call", "0x6f0bd280"), ("test", "eax, eax"), ("je", "0x6f0bd303"), ("inc", "esi"), ("add", "edi, 4"),
                               ("cmp", "esi, 9"), ("jb", "0x6f0bd2d0"), ("mov", "eax, dword ptr [ebx]"), ("mov", "ecx, ebx"), ("pop", "edi"),
                               ("pop", "esi"), ("pop", "ebx"), ("jmp", "dword ptr [eax + 4]")],
        "FUN_6f0bd280 主体：遍历 9 锚槽，所引相对帧布局（+0x34≠0）先递归求值（其返 0 即本节点返 0）；全过 → 尾跳本布局槽1（求值编排→提交）")
    # 对侧边推导算术（参考模型 model_rows 的依据）
    seq(rep, dis, 0x6F0BC859, [("push", "3"), ("or", "eax, 8"), ("push", "0x6f95cbb4"), ("mov", "dword ptr [esi + 0x2c], eax"), ("call", "0x6f0bcd80"),
                               ("fstp", "dword ptr [ebp - 4]"), ("movss", "xmm0, dword ptr [ebp - 4]"), ("ucomiss", "xmm0, dword ptr [0x6fbba120]"),
                               ("lahf", ""), ("test", "ah, 0x44"), ("jp", "0x6f0bc8bc"), ("mov", "eax, dword ptr [esi]"), ("mov", "ecx, esi"),
                               ("mov", "eax, dword ptr [eax + 0x1c]"), ("call", "eax"), ("fstp", "dword ptr [ebp - 4]"), ("movss", "xmm0, dword ptr [ebp - 4]"),
                               ("xorps", "xmm0, xmmword ptr [0x6f95a590]"), ("push", "ecx"), ("mov", "ecx, esi"), ("movss", "dword ptr [esp], xmm0"),
                               ("call", "0x6f0bdaa0"), ("push", "ecx"), ("fstp", "dword ptr [esp]"), ("mov", "ecx, esi"), ("call", "0x6f0bca40"),
                               ("push", "ecx"), ("fstp", "dword ptr [esp]"), ("call", "0x6f0bda10"), ("fstp", "dword ptr [ebp - 4]")],
        "末行边 c0 推导（无下行锚）：h←高 getter；c2←FUN_6f0bdaa0(−h)；中值←FUN_6f0bca40；c0←FUN_6f0bda10(中值, c2, −h)")
    seq(rep, dis, 0x6F0BCA80, [("mov", "eax, dword ptr [esi]"), ("mov", "ecx, esi"), ("mov", "eax, dword ptr [eax + 0x1c]"), ("call", "eax"), ("push", "ecx"),
                               ("fstp", "dword ptr [esp]"), ("mov", "ecx, esi"), ("call", "0x6f0bdaa0"), ("push", "ecx"), ("fstp", "dword ptr [esp]"),
                               ("mov", "ecx, esi"), ("call", "0x6f0bc840"), ("push", "ecx"), ("fstp", "dword ptr [esp]"), ("call", "0x6f0bd980"),
                               ("fstp", "dword ptr [ebp - 4]")],
        "中值推导 FUN_6f0bca40：FUN_6f0bd980(a＝对侧边〔重入守卫 bit3 返哨兵〕, b＝c2, s＝h)")
    seq(rep, dis, 0x6F0BD9D8, [("ucomiss", "xmm3, xmm1"), ("lahf", ""), ("test", "ah, 0x44"), ("jnp", "0x6f0bd9fa"), ("ucomiss", "xmm0, xmm2"),
                               ("lahf", ""), ("test", "ah, 0x44"), ("jnp", "0x6f0bd9fa"), ("fld", "dword ptr [ebp + 0x10]"), ("fmul", "dword ptr [0x6f950d88]"),
                               ("fsubr", "dword ptr [ebp + 0xc]"), ("pop", "ebp"), ("ret", "0xc")],
        "FUN_6f0bd980：a≠哨兵（此时 xmm0 已改载 s）、b≠哨兵、s≠0 → b−s×0.5（本配置：中值＝c2−h/2，x87 扩展精度算、压栈处舍入到 f32）")
    seq(rep, dis, 0x6F0BD9A6, [("ucomiss", "xmm3, xmm1"), ("lahf", ""), ("test", "ah, 0x44"), ("jnp", "0x6f0bd9bf"), ("fld", "dword ptr [ebp + 8]"),
                               ("fadd", "dword ptr [ebp + 0xc]"), ("fmul", "dword ptr [0x6f950d88]"), ("pop", "ebp"), ("ret", "0xc")],
        "FUN_6f0bd980(a, b, s)：a、b 皆有效→(a+b)×0.5")
    seq(rep, dis, 0x6F002F30, [("movss", "xmm0, dword ptr [0x6fb66530]"), ("movss", "dword ptr [0x6fbba120], xmm0"), ("ret", "")],
        "哨兵静态初始化桩 0x6f002f30：DAT_6fbba120←DAT_6fb66530（源在 .data 原始数据内＝+inf；目标在原始数据之外，装载清零后由此桩写入）")
    seq(rep, dis, 0x6F0BD9BF, [("ucomiss", "xmm0, xmm2"), ("lahf", ""), ("test", "ah, 0x44"), ("jnp", "0x6f0bd9d8"), ("fld", "dword ptr [ebp + 0x10]"),
                               ("fmul", "dword ptr [0x6f950d88]"), ("fadd", "dword ptr [ebp + 8]"), ("pop", "ebp"), ("ret", "0xc")],
        "FUN_6f0bd980：a＝哨兵且 a≠0.0 → a＋s×0.5（哨兵为 +inf 时结果仍为 +inf，非本配置路径）")
    seq(rep, dis, 0x6F0BDA3F, [("fld", "dword ptr [ebp + 8]"), ("fld", "dword ptr [ebp + 0xc]"), ("fsubr", "st(1)"), ("faddp", "st(1)"), ("pop", "ebp"), ("ret", "0xc")],
        "FUN_6f0bda10(m, o, s)：m、o 皆非哨兵→2·m−o（D8 E9＝FSUBR ST(0),ST(1)＋DE C1＝FADDP ST(1),ST(0)；执行台实测定式，与 E-0222「中值优先、2m−o 反射支」同值）；本配置 c0＝f32(2·f32(c2−h/2)−c2)")
    sec = [s for s in pe.secs if s[1] <= 0x6FBBA120 - pe.base < s[1] + s[2]][0]
    src_v = struct.unpack_from("<I", pe.raw, pe.off(0x6FB66530))[0]
    rep.check(src_v == 0x7F800000 and (0x6FBBA120 - pe.base - sec[1]) >= sec[4] and (0x6FB66530 - pe.base - sec[1]) < sec[4],
              "布局哨兵 DAT_6fbba120＝+inf：格位在 .data 节原始数据之外（装载清零），CRT 桩 0x6f002f30 自 DAT_6fb66530（原始数据内，文件值 0x7f800000）拷入；哨兵＝「分量值 +inf」",
              "src_file=%08x sent_off=%#x src_off=%#x rawsize=%#x" % (src_v, 0x6FBBA120 - pe.base - sec[1], 0x6FB66530 - pe.base - sec[1], sec[4]))
    rep.note("重算链定谳：宽/高 setter 只写因子并 FUN_6f0bd630(0) 入环——不重算、不清 +0x54（矩形留旧值、GetRect 照旧上报）；"
             "重算发生在消费点拉取（槽1→瀑布→槽3 提交）或环泵 FUN_6f0bd6b0（环尾待重算布局逐个求值，执行台 E 节读数）；"
             "CTextArea 的帧更新体 FUN_6f0b6120 按 +0x224/+0x228/+0x220 三标依次驱动行构建→行解析→滚到底/填行。")


def section_d_static(rep, pe, dis):
    rep.head("\n## D-static. 阴影对 setter 与消费链逐句钉（FUN_6f0a9390→槽66 尾→FUN_6f17f660→6f0cea80→6f0e06d0→6f0d6650）")
    seq(rep, dis, VA_SHADOW_SET, [("push", "ebp"), ("mov", "ebp, esp"), ("mov", "edx, dword ptr [ebp + 0xc]"), ("mov", "eax, dword ptr [ebp + 8]"),
                                  ("push", "esi"), ("mov", "esi, ecx"), ("push", "4"), ("mov", "dword ptr [esi + 0x200], eax"),
                                  ("mov", "eax, dword ptr [edx]"), ("mov", "dword ptr [esi + 0x210], eax"), ("mov", "eax, dword ptr [edx + 4]"),
                                  ("mov", "dword ptr [esi + 0x214], eax"), ("call", "0x6f0a93e0"), ("push", "1"), ("lea", "ecx, [esi + 0xb4]"),
                                  ("call", "0x6f0bd630"), ("mov", "dword ptr [esi + 0x23c], 1"), ("pop", "esi"), ("pop", "ebp"), ("ret", "8")],
        "FUN_6f0a9390(ECX=帧, [ebp+8]=影色, [ebp+0xc]=&{f32 x, f32 y}) ret 8：+0x200=影色、+0x210/+0x214=对、FUN_6f0a93e0(4) 置旗位4、"
        "FUN_6f0bd630(布局,1)、+0x23c=1——签名＝两栈参（位移对经指针传），非「第 3/4 浮点参」")
    ins66 = dis.range(VA_SLOT66, 0x6F0AA4C0)
    r210 = [(hex(i.address), "%s %s" % (i.mnemonic, i.op_str)) for i in ins66 if "+ 0x210]" in i.op_str or "+ 0x214]" in i.op_str]
    seq(rep, dis, 0x6F0AA482, [("push", "4"), ("mov", "ecx, esi"), ("mov", "dword ptr [esi + 0x204], eax"), ("call", "0x6f0a9490"),
                               ("test", "eax, eax"), ("je", "0x6f0aa4b1"), ("mov", "eax, dword ptr [esi + 0x200]"), ("lea", "edx, [esi + 0x210]"),
                               ("push", "ecx"), ("mov", "ecx, esp"), ("mov", "dword ptr [ecx], eax"), ("mov", "ecx, dword ptr [esi + 0x204]"),
                               ("call", "0x6f17f660")],
        "槽66 FUN_6f0aa2d0 尾：FUN_6f0a9490(4) 门→FUN_6f17f660(HTEXTBLOCK[+0x204], EDX=&帧+0x210, 栈=影色)")
    rep.check(len(r210) == 1 and r210[0][0] == "0x6f0aa49b", "槽66 体内 +0x210/+0x214 读站恰 1（尾段喂阴影拷贝）；+0x208/+0x20c 另读为原点位移、+0x218 为间距", "hits=%s" % (r210,))
    seq(rep, dis, 0x6F0AA3C2, [("movss", "xmm0, dword ptr [esi + 0x114]"), ("movss", "xmm1, dword ptr [esi + 0x20c]"),
                               ("movss", "xmm2, dword ptr [esi + 0x208]"), ("mulss", "xmm1, xmm0"), ("mov", "al, byte ptr [esi + 0xac]")],
        "槽66 首段读 +0x20c/+0x208（×帧尺度 +0x114＋帧原点）＝整段文本原点位移（E-0275 事实⑥「名效倒挂」复引）")
    seq(rep, dis, 0x6F17F663, [("mov", "ecx, dword ptr [ecx + 8]"), ("push", "edx"), ("lea", "edx, [ebp + 8]"), ("call", "0x6f0cea80"), ("pop", "ebp"), ("ret", "4")],
        "FUN_6f17f660：ECX=[柄+8]（TEXTBLOCK ctx）、EDX=&影色槽、栈=&位移对→FUN_6f0cea80")
    seq(rep, dis, 0x6F0CEA83, [("push", "esi"), ("mov", "esi, ecx"), ("test", "esi, esi"), ("je", "0x6f0cea9e"), ("or", "dword ptr [esi + 0x70], 1"), ("push", "edx"), ("push", "dword ptr [ebp + 8]"), ("call", "0x6f0e06d0"),
                               ("mov", "ecx, esi"), ("call", "0x6f0d6650"), ("pop", "esi"), ("pop", "ebp"), ("ret", "4")],
        "FUN_6f0cea80：ctx+0x70|=1（拷贝触发位）→FUN_6f0e06d0 装参数→FUN_6f0d6650 逐顶点拷贝")
    seq(rep, dis, 0x6F0E06D3, [("mov", "edx, dword ptr [ebp + 8]"), ("push", "ebx"), ("push", "esi"), ("mov", "esi, ecx"), ("mov", "eax, dword ptr [edx]"), ("mov", "dword ptr [esi + 0x34], eax"),
                               ("mov", "eax, dword ptr [edx + 4]"), ("mov", "dword ptr [esi + 0x38], eax"), ("mov", "eax, dword ptr [ebp + 0xc]"),
                               ("mov", "eax, dword ptr [eax]"), ("mov", "dword ptr [esi + 0x30], eax"), ("mov", "dl, byte ptr [esi + 0x2f]"),
                               ("cmp", "dl, byte ptr [esi + 0x33]"), ("movzx", "ebx, byte ptr [esi + 0x33]"), ("movzx", "eax, dl"), ("cmovb", "ebx, eax"),
                               ("mov", "byte ptr [esi + 0x33], bl"), ("pop", "esi"), ("pop", "ebx"), ("pop", "ebp"), ("ret", "8")],
        "FUN_6f0e06d0：ctx+0x34/+0x38=位移对、ctx+0x30=影色 dword；影 alpha＝ctx+0x33（即影色 A 字节）←min(影A, 基色 alpha ctx+0x2f)")
    seq(rep, dis, 0x6F0D6653, [("sub", "esp, 0x24"), ("push", "ebx"), ("mov", "eax, ecx"), ("push", "esi"), ("push", "edi"), ("push", "ecx"),
                               ("movss", "xmm0, dword ptr [eax + 0x34]"), ("xor", "ecx, ecx"), ("movss", "xmm1, dword ptr [eax + 0x38]"),
                               ("mov", "ebx, dword ptr [eax + 0x54]"), ("mov", "dword ptr [ebp - 0x18], eax"), ("mov", "dword ptr [ebp - 0x14], ebx"), ("movss", "dword ptr [ebp - 0xc], xmm1"),
                               ("movss", "dword ptr [esp], xmm0"), ("call", "0x6f0d0380"),
                               ("movss", "xmm0, dword ptr [ebp - 0xc]"), ("push", "ecx"), ("fstp", "dword ptr [ebp - 0x10]"), ("cvttss2si", "esi, dword ptr [ebp - 0x10]"), ("xor", "ecx, ecx"),
                               ("movss", "dword ptr [esp], xmm0"), ("call", "0x6f0d0310"), ("mov", "eax, dword ptr [ebp - 0x18]"), ("fstp", "dword ptr [ebp - 0x10]"),
                               ("cvttss2si", "edi, dword ptr [ebp - 0x10]"), ("test", "byte ptr [eax + 0x70], 0x80")],
        "FUN_6f0d6650：dx＝(int)FUN_6f0d0380(ctx+0x34)、dy＝(int)FUN_6f0d0310(ctx+0x38)——调用前 `xor ecx,ecx`＝走无上下文（视口缩放取整）支")
    seq(rep, dis, 0x6F0D66B5, [("xorps", "xmm0, xmm0"), ("xor", "edx, edx"), ("movss", "dword ptr [ebp - 8], xmm0")], "位 0x80 未置：dz=0.0")
    seq(rep, dis, 0x6F0D6702, [("mov", "eax, dword ptr [ebx + 0x10]"), ("mov", "ecx, dword ptr [ebx + 0x20]"), ("movd", "xmm0, esi"),
                               ("cvtdq2ps", "xmm0, xmm0"), ("movss", "xmm2, dword ptr [eax + edx]"), ("movss", "xmm1, dword ptr [eax + edx + 4]"),
                               ("addss", "xmm2, xmm0"), ("movd", "xmm0, edi"), ("cvtdq2ps", "xmm0, xmm0"), ("addss", "xmm1, xmm0"),
                               ("movss", "xmm0, dword ptr [eax + edx + 8]"), ("addss", "xmm0, xmm3")],
        "逐顶点：dst.x=src.x+dx、dst.y=src.y+dy、dst.z=src.z+dz（阴影＝发射顶点集整体位移副本，E-0224 消费注记复引）")
    for va, ax, nm in ((0x6F0D0380, 0x6FBBD354, "宽"), (0x6F0D0310, 0x6FBBD358, "高")):
        seq(rep, dis, va, [("push", "ebp"), ("mov", "ebp, esp"), ("test", "ecx, ecx"), ("je", "0x%x" % (va + 0xE)), ("fld", "dword ptr [ebp + 8]"),
                           ("pop", "ebp"), ("ret", "4")], "FUN_%08x：ECX≠0 恒等返（上下文态）" % va)
        seq(rep, dis, va + 0xE, [("mov", "eax, dword ptr [0x%x]" % ax), ("push", "ecx"), ("movd", "xmm0, eax"), ("cvtdq2pd", "xmm0, xmm0"),
                                 ("shr", "eax, 0x1f"), ("addsd", "xmm0, qword ptr [eax*8 + 0x6f9517c0]"), ("cvtpd2ps", "xmm0, xmm0"),
                                 ("mulss", "xmm0, dword ptr [ebp + 8]"), ("movss", "dword ptr [ebp + 8], xmm0"), ("movss", "dword ptr [esp], xmm0"),
                                 ("call", "0x6f0d0430"), ("fmul", "dword ptr [0x6f950d88]"), ("fadd", "dword ptr [ebp + 8]"), ("fstp", "dword ptr [ebp + 8]"),
                                 ("cvttss2si", "eax, dword ptr [ebp + 8]"), ("mov", "dword ptr [ebp + 8], eax"), ("fild", "dword ptr [ebp + 8]"),
                                 ("fstp", "dword ptr [ebp + 8]"), ("fld", "dword ptr [ebp + 8]"), ("pop", "ebp"), ("ret", "4")],
            "缩放支：v＝f32(x×DAT_%08x 视口%s)；v＋符号×0.5 后 cvttss2si 截断＝dx/dy" % (ax, nm))
    rep.check(pe.f32at(0x6F950D88) == 0.5 and struct.unpack("<f", pe.read(0x6F95D6D4, 4))[0] == -1.0, "常量 0x6f950d88=0.5f、0x6f95d6d4=−1.0f（位 0x80 的 z 位移）")
    seq(rep, dis, 0x6F0D7E51, [("movss", "xmm0, dword ptr [edi + 0x1c]"), ("xorps", "xmm0, xmmword ptr [0x6f95a590]"), ("push", "ecx"), ("mov", "ecx, dword ptr [edi + 0x70]"),
                               ("and", "ecx, 0x80"), ("movss", "dword ptr [esp], xmm0"), ("call", "0x6f0d0310")],
        "行执行器首行基线 y＝FUN_6f0d0310(−行高)（负 y＝向下）")
    seq(rep, dis, 0x6F0D803A, [("movss", "xmm0, dword ptr [ebp - 4]"), ("subss", "xmm0, dword ptr [ebp - 0x1c]"), ("mov", "eax, dword ptr [ebp - 0x14]"),
                                ("or", "dword ptr [edi + 0x7c], eax"), ("test", "byte ptr [edi + 0x70], 2")], "每行末 y−=行进（越下行 y 越小）→ 文本顶点系 −y＝屏幕向下")
    c9390 = callers(pe, VA_SHADOW_SET)
    rep.check(len(c9390) == 32 and 0x6F0B5F00 in c9390, "FUN_6f0a9390 直调站恰 32（E-0334 C 同数），行构建站 0x6f0b5f00 在列", "n=%d" % len(c9390))


def section_f_static(rep, pe, dis):
    rep.head("\n## F-static. 接收追加 case 9 与上游逐句钉（分发器→处理器→追加器；W3GS 0x0F 客机收包链）")
    tbl = [pe.u32(0x6F2D1D2C + 4 * k) for k in range(19)]
    rep.check(tbl[9] == 0x6F2D1C89 and tbl[7] == 0x6F2D1C9B and tbl[5] == 0x6F2D1C77 and tbl[0xD] == 0x6F2D1D19 and tbl[0xE] == 0x6F2D1D07
              and tbl[0x10] == 0x6F2D1BD5 and tbl[0x12] == 0x6F2D1C01,
              "GameChatroom 槽3 分发器 FUN_6f2d1b70 跳表 0x6f2d1d2c（case 0..0x12）", "case9→0x%08x case7→0x%08x case5→0x%08x" % (tbl[9], tbl[7], tbl[5]))
    seq(rep, dis, VA_DISPATCH, [("push", "ebp"), ("mov", "ebp, esp"), ("mov", "eax, dword ptr [ebp + 8]"), ("push", "esi"), ("mov", "esi, ecx"),
                                ("mov", "ecx, dword ptr [eax + 8]"), ("cmp", "ecx, 0x12"), ("ja", "0x6f2d1d21"), ("jmp", "dword ptr [ecx*4 + 0x6f2d1d2c]")],
        "分发器：事件号＝[事件+8]（0..0x12）")
    seq(rep, dis, 0x6F2D1C89, [("push", "eax"), ("mov", "ecx, esi"), ("call", "0x6f2c92e0"), ("mov", "eax, 1")], "case 9 臂＝FUN_6f2c92e0(屏, 事件)")
    seq(rep, dis, VA_CASE9, [("push", "ebp"), ("mov", "ebp, esp"), ("sub", "esp, 0x254"), ("mov", "eax, dword ptr [0x6fb6a774]"), ("xor", "eax, ebp"),
                             ("mov", "dword ptr [ebp - 4], eax"), ("push", "ebx"), ("push", "esi"), ("push", "edi"), ("mov", "edi, dword ptr [ebp + 8]"),
                             ("lea", "eax, [ebp - 0x104]"), ("push", "0xff"), ("push", "eax"), ("mov", "ebx, ecx"), ("lea", "esi, [edi + 0x18]"),
                             ("push", "esi"), ("call", "0x6f1206e2"), ("mov", "edx, eax"), ("mov", "ecx, esi"), ("call", "0x6f2a2300"),
                             ("mov", "cl, byte ptr [edi + 0x15]"), ("mov", "edx, dword ptr [ebx + 0x168]"), ("call", "0x6f30e100"), ("test", "eax, eax"),
                             ("lea", "ecx, [ebp - 0x104]"), ("push", "ecx"), ("mov", "edx, 0x6f982818"), ("cmovne", "edx, eax"), ("lea", "eax, [ebp - 0x254]"),
                             ("push", "edx"), ("push", "0x6f98281c"), ("push", "0x14f"), ("push", "eax"), ("call", "0x6f1205d4"),
                             ("mov", "ecx, dword ptr [ebx + 0x1fc]"), ("lea", "eax, [ebp - 0x254]"), ("add", "esp, 0x14"), ("push", "eax"),
                             ("call", "0x6f0b5a40")],
        "case 9 体：消息＝事件+0x18 → strlen → 规整 FUN_6f2a2300(串, 长, 出[ebp-0x104], 0xff)；发送者 pid＝事件+0x15（字节）＋本地槽 [屏+0x168]→"
        "名 FUN_6f30e100；snprintf(行[ebp-0x254], 0x14f, \"|CFFFED312%s:|R %s\", 名或\"?\", 规整消息)；FUN_6f0b5a40([屏+0x1fc], 行)")
    seq(rep, dis, 0x6F2C9364, [("mov", "ecx, dword ptr [ebp - 4]"), ("pop", "edi"), ("pop", "esi"), ("xor", "ecx, ebp"), ("pop", "ebx"), ("call", "0x6f771125"),
                               ("mov", "esp, ebp"), ("pop", "ebp"), ("ret", "4")], "case 9 尾：栈 cookie 校验、ret 4")
    rep.check(pe.cstr(F_CHAT_FMT) == "|CFFFED312%s:|R %s" and pe.cstr(F_UNKNOWN) == "?", "串：0x6f98281c 格式、0x6f982818=\"?\"（查名失败的兜底）")
    seq(rep, dis, 0x6F2DC42D, [("push", "0xff"), ("lea", "eax, [ebp - 0x110]"), ("push", "eax"), ("push", "esi"), ("call", "0x6f1206e2"), ("mov", "edx, eax"),
                               ("mov", "ecx, esi"), ("call", "0x6f2a2300"), ("mov", "al, byte ptr [ebp - 0x110]"), ("test", "al, al"), ("je", "0x6f2dc536")],
        "case 5（发送回显）同规整体：FUN_6f2a2300(输入串, 长, 出, 0xff)（输入取自 [屏+0x200] 编辑框）")
    seq(rep, dis, 0x6F2DC4C0, [("mov", "esi, dword ptr [edi + 0x168]"), ("mov", "ecx, esi"), ("call", "0x6f30db40"), ("mov", "edx, esi"), ("mov", "cl, al"),
                               ("call", "0x6f30e100"), ("lea", "ecx, [ebp - 0x110]"), ("test", "eax, eax"), ("push", "ecx"), ("mov", "ecx, 0x6f982818"),
                               ("cmovne", "ecx, eax"), ("lea", "eax, [ebp - 0x260]"), ("push", "ecx"), ("push", "0x6f98281c"), ("push", "0x14f"),
                               ("push", "eax"), ("call", "0x6f1205d4"), ("mov", "ecx, dword ptr [edi + 0x1fc]"), ("lea", "eax, [ebp - 0x260]"),
                               ("add", "esp, 0x14"), ("push", "eax"), ("call", "0x6f0b5a40")],
        "case 5 回显：名＝FUN_6f30e100(本地 pid←FUN_6f30db40(本地槽), 本地槽)；同格式串、同上限 0x14f、同追加器 FUN_6f0b5a40([屏+0x1fc])")
    seq(rep, dis, 0x6F2A233D, [("push", "ebx"), ("lea", "eax, [ebp - 0x408]"), ("xor", "ebx, ebx"), ("push", "eax"), ("push", "edi"), ("push", "esi"), ("push", "0x600"),
                               ("mov", "dword ptr [ebp - 0x408], ebx"), ("call", "0x6f0cf4f0"), ("cmp", "dword ptr [ebp - 0x408], ebx"), ("je", "0x6f2a23b2")],
        "规整体 FUN_6f2a2300(ECX=串, EDX=长, 出, 上限)：FUN_6f0cf4f0(旗 0x600) 一遍，有剥除再循环至无")
    seq(rep, dis, 0x6F2A2370, [("push", "0x400"), ("push", "esi"), ("lea", "eax, [ebp - 0x404]"), ("push", "eax"), ("call", "0x6f120634"), ("lea", "eax, [ebp - 0x408]"),
                               ("push", "eax"), ("push", "edi"), ("push", "esi"), ("push", "0x600"), ("lea", "eax, [ebp - 0x404]"), ("push", "eax"),
                               ("call", "0x6f1206e2"), ("mov", "edx, eax"), ("lea", "ecx, [ebp - 0x404]"), ("call", "0x6f0cf4f0"), ("cmp", "dword ptr [ebp - 0x408], 0"),
                               ("jne", "0x6f2a2370")],
        "循环：临时拷贝（Ordinal_501）→再过 FUN_6f0cf4f0 写回出缓冲，直至剥除计数为 0")
    seq(rep, dis, 0x6F0CF4F6, [("push", "ebx"), ("mov", "dword ptr [ebp - 4], edx"), ("mov", "edx, dword ptr [ebp + 0x14]"), ("push", "edi"), ("mov", "edi, ecx"),
                               ("test", "edx, edx"), ("je", "0x6f0cf50a"), ("mov", "dword ptr [edx], 0"), ("mov", "ebx, dword ptr [ebp + 0xc]"),
                               ("mov", "byte ptr [ebx], 0"), ("test", "edi, edi"), ("je", "0x6f0cf63e"), ("cmp", "byte ptr [edi], 0"), ("je", "0x6f0cf63e"),
                               ("mov", "ecx, dword ptr [ebp - 4]"), ("test", "ecx, ecx"), ("je", "0x6f0cf63e"), ("test", "dword ptr [ebp + 8], 0x600"),
                               ("je", "0x6f0cf63e")],
        "FUN_6f0cf4f0(ECX=串, EDX=余长, 旗, 出, 出上限, &剥除计数)：旗不含 0x600 即原样返回")
    seq(rep, dis, 0x6F0CF540, [("test", "ecx, ecx"), ("je", "0x6f0cf62f"), ("push", "ecx"), ("lea", "eax, [ebp - 8]"), ("mov", "ecx, edi"), ("push", "eax"),
                               ("push", "0"), ("push", "0"), ("push", "0"), ("lea", "edx, [ebp + 0xc]"), ("call", "0x6f0d8780"), ("mov", "edx, dword ptr [ebp + 0xc]"),
                               ("cmp", "eax, 3"), ("ja", "0x6f0cf600"), ("jmp", "dword ptr [eax*4 + 0x6f0cf648]")],
        "逐码点 FUN_6f0d8780（E-0111 五返码）分派：码 >3（字形）走 0x6f0cf600 原样拷贝")
    jump = [pe.u32(0x6F0CF648 + 4 * k) for k in range(4)]
    rep.check(jump == [0x6F0CF570, 0x6F0CF570, 0x6F0CF5B2, 0x6F0CF5D2],
              "码点分派跳表 0x6f0cf648：{色设 0／复位 1→0x6f0cf570（旗 0x200）, 行断 2→0x6f0cf5b2（旗 0x400）, 转义 3→0x6f0cf5d2（旗 0x600）}",
              " ".join("0x%08x" % v for v in jump))
    for va, sub, name in ((0x6F0CF570, "dword ptr [ebp + 8], 0x200", "色设/复位支：旗 0x200 置→跳过该记号并剥除计数＋1，否则拷贝"),
                          (0x6F0CF5BB, "dword ptr [ebp + 8], 0x400", "行断支：旗 0x400 置→跳过该记号并剥除计数＋1"),
                          (0x6F0CF5D2, "dword ptr [ebp + 8], 0x600", "转义支：旗 0x600 有位→跳过该记号并计数，否则写出字面 '|'")):
        pin(rep, dis, va, "test", sub, name)
    seq(rep, dis, 0x6F0CF600, [("mov", "eax, dword ptr [ebp + 0x10]"), ("sub", "eax, edx"), ("cmp", "esi, eax"), ("jae", "0x6f0cf62f"), ("xor", "ecx, ecx"),
                               ("test", "edx, edx")], "字形拷贝受出上限约束（esi＝已写字节、edx＝本码点字节数）")
    seq(rep, dis, 0x6F30E100, [("push", "ebx"), ("push", "esi"), ("mov", "ebx, ecx"), ("mov", "ecx, 0xd"), ("push", "edi"), ("mov", "edi, edx"),
                               ("call", "0x6f04efb0"), ("mov", "eax, dword ptr [eax + 0x10]"), ("mov", "esi, dword ptr [eax + 8]"), ("test", "esi, esi"),
                               ("je", "0x6f30e13a"), ("imul", "ecx, edi, 0x304"), ("push", "ebx"), ("add", "ecx, 0x290"), ("add", "ecx, esi"),
                               ("call", "0x6f30c230"), ("test", "eax, eax"), ("je", "0x6f30e13a"), ("pop", "edi"), ("pop", "esi"), ("add", "eax, 0x19"), ("pop", "ebx"), ("ret", "")],
        "查名体 FUN_6f30e100(ECX 低字节＝pid 索引, EDX＝本地槽号)：单例 0xd→槽数组(步长 0x304)[本地槽]+0x290 子记录→FUN_6f30c230(子记录, pid)→名串＝元素+0x19")
    seq(rep, dis, 0x6F30C233, [("mov", "al, byte ptr [ebp + 8]"), ("test", "al, al"), ("jns", "0x6f30c24e"), ("and", "al, 0x7f"), ("movzx", "edx, al"),
                               ("cmp", "edx, dword ptr [ecx + 0x3c]"), ("jae", "0x6f30c260"), ("mov", "eax, dword ptr [ecx + 0x40]"), ("mov", "eax, dword ptr [eax + edx*4]")],
        "FUN_6f30c230(子记录, 索引)：索引位 7 选数组 [+0x40]（计数 +0x3c），否则数组 [+0x30]（计数 +0x2c）；越界返 0")
    seq(rep, dis, 0x6F2DA3D0, [("push", "ebp"), ("mov", "ebp, esp"), ("sub", "esp, 0x204"), ("mov", "eax, dword ptr [0x6fb6a774]"), ("xor", "eax, ebp"),
                               ("mov", "dword ptr [ebp - 4], eax"), ("push", "esi"), ("mov", "esi, dword ptr [ebp + 8]"), ("lea", "edx, [ebp - 0x104]"), ("push", "edi"),
                               ("mov", "edi, ecx"), ("mov", "ecx, 0x6f983200"), ("push", "0x100"), ("call", "0x6f090b00"), ("mov", "edx, dword ptr [esi + 0x10]"),
                               ("mov", "cl, byte ptr [esi + 0x18]"), ("call", "0x6f30e020"), ("xor", "edx, edx"), ("mov", "cl, al"), ("call", "0x6f30e100"),
                               ("push", "eax"), ("lea", "eax, [ebp - 0x104]"), ("push", "eax"), ("lea", "eax, [ebp - 0x204]"), ("push", "0x100"), ("push", "eax"),
                               ("call", "0x6f1205d4"), ("mov", "ecx, dword ptr [edi + 0x1fc]"), ("lea", "eax, [ebp - 0x204]"), ("add", "esp, 0x10"), ("push", "eax"),
                               ("call", "0x6f0b5a40")],
        "case 0xd FUN_6f2da3d0＝系统行：模板键 0x6f983200 经 FUN_6f090b00 取本地化串＋槽映射 FUN_6f30e020＋查名→同追加器")
    seq(rep, dis, 0x6F2DA360, [("mov", "ecx, 0x6f9831e8"), ("push", "0x100"), ("call", "0x6f090b00"), ("mov", "edx, dword ptr [esi + 0x10]"),
                               ("mov", "cl, byte ptr [esi + 0x14]"), ("call", "0x6f30e020"), ("xor", "edx, edx"), ("mov", "cl, al"), ("call", "0x6f30e100")],
        "case 0xe FUN_6f2da340＝孪生系统行（键 0x6f9831e8、槽字节取事件+0x14）")
    seq(rep, dis, 0x6F2C8235, [("mov", "esi, dword ptr [ebp + 8]"), ("push", "edi"), ("mov", "edi, ecx"), ("mov", "ebx, dword ptr [esi + 0x18]"), ("lea", "eax, [ebx - 4]"),
                               ("cmp", "eax, 0x13"), ("ja", "0x6f2c8290"), ("movzx", "eax, byte ptr [eax + 0x6f2c82b0]"), ("jmp", "dword ptr [eax*4 + 0x6f2c82a4]"),
                               ("mov", "ecx, dword ptr [edi + 0x200]"), ("lea", "eax, [esi + 0x24]"), ("push", "eax"), ("call", "0x6f29c860"),
                               ("push", "0"), ("push", "ebx"), ("lea", "eax, [esi + 0x54]"), ("mov", "edx, 0x200"), ("push", "eax"), ("lea", "eax, [esi + 0x24]"),
                               ("push", "eax"), ("lea", "ecx, [ebp - 0x204]"), ("call", "0x6f2a1ba0"), ("mov", "ecx, dword ptr [edi + 0x1fc]"), ("lea", "eax, [ebp - 0x204]"),
                               ("push", "eax"), ("call", "0x6f0b5a40")],
        "case 7 FUN_6f2c8220＝玩家槽变更系统行：码 [事件+0x18]（4..0x17）经索引表 0x6f2c82b0 分派；成文 FUN_6f2a1ba0(码, 事件+0x24, 事件+0x54, 0x200, 0) 后追加——非聊天")
    c7 = [pe.u32(0x6F2C82A4 + 4 * pe.read(0x6F2C82B0 + k, 1)[0]) for k in range(20)]
    rep.check(c7.count(0x6F2C8254) == 1 and c7[0] == 0x6F2C8254 and c7.count(0x6F2C8263) == 6 and c7.count(0x6F2C8290) == 13,
              "case 7 码表：码 4→先改写编辑框名（FUN_6f29c860[屏+0x200]）再成文；码 {5,6,9,13,18,19,23}→成文；余 13 码无动作", "a=%d b=%d none=%d" % (c7.count(0x6F2C8254), c7.count(0x6F2C8263), c7.count(0x6F2C8290)))
    c5a40 = callers(pe, 0x6F0B5A40)
    chat_band = [a for a in c5a40 if 0x6F2C8000 <= a < 0x6F2E0000]
    rep.check(len(c5a40) == 20 and chat_band == [0x6F2C828B, 0x6F2C92BF, 0x6F2C935F, 0x6F2C98EB, 0x6F2CA00D, 0x6F2CAB4D, 0x6F2DA3AC, 0x6F2DA43C, 0x6F2DC38B, 0x6F2DC50E, 0x6F2DCF60, 0x6F2DD4D8],
              "追加器 FUN_6f0b5a40 直调站 20，其中聊天室带（0x6f2c8..0x6f2dd）12 站", "n=%d band=%d" % (len(c5a40), len(chat_band)))
    # ---- 上游：W3GS 0x0F 客机收包链（E-0325 增补一「0x28→0x0F 转发」的下游）
    idx = pe.read(0x6F861408 + 0xE, 1)[0]
    stub = pe.u32(0x6F861370 + 4 * idx)
    rep.check(idx == 14 and stub == 0x6F8611E5, "客机收包回调 Client_cb2 0x6f860ff0：op 0x0F→索引表 0x6f861408[14]→跳板 0x6f8611e5", "idx=%d stub=0x%08x" % (idx, stub))
    seq(rep, dis, stub, [("push", "dword ptr [ebp + 0x14]"), ("mov", "eax, dword ptr [ebp + 8]"), ("push", "dword ptr [ebp + 0x10]"), ("push", "dword ptr [eax]"),
                         ("call", "0x6f860820")], "跳板→FUN_6f860820(ctx, 长, 数据)")
    seq(rep, dis, 0x6F860820, [("push", "ebp"), ("mov", "ebp, esp"), ("push", "0"), ("push", "dword ptr [ebp + 0x10]"), ("push", "dword ptr [ebp + 0xc]"),
                               ("push", "dword ptr [ebp + 8]"), ("call", "0x6f862570"), ("pop", "ebp"), ("ret", "0xc")],
        "FUN_6f860820→FUN_6f862570(0, 长, 数据)（限频标志 0）")
    seq(rep, dis, 0x6F8625B2, [("mov", "byte ptr [ebp - 0x28], 0"), ("mov", "dword ptr [ebp - 0x44], 0x6f95211c"), ("mov", "dword ptr [ebp - 0x40], esi"),
                               ("mov", "dword ptr [ebp - 0x3c], 0"), ("mov", "dword ptr [ebp - 0x38], 0xffffffff"), ("mov", "dword ptr [ebp - 0x34], edi"),
                               ("mov", "dword ptr [ebp - 0x30], 0"), ("lea", "edx, [ebp - 0x28]"), ("mov", "dword ptr [ebp - 4], 0"), ("lea", "ecx, [ebp - 0x44]"),
                               ("call", "0x6f865b10")],
        "FUN_6f862570：读聊天头（收件人数/列表/发送者 pid←E-0325 增补一 0x6f866690 的逆）")
    seq(rep, dis, 0x6F862625, [("sub", "edi, eax"), ("cmp", "dword ptr [ebp - 0x38], -1"), ("je", "0x6f862642"), ("lea", "eax, [ebp - 0x38]"), ("push", "eax"),
                               ("lea", "eax, [ebp - 0x3c]"), ("push", "eax"), ("lea", "eax, [ebp - 0x40]"), ("push", "eax"), ("lea", "ecx, [ebp - 0x44]"),
                               ("call", "dword ptr [0x6f952120]")], "读头后回收缓冲对象（余长＝总长−头长）")
    seq(rep, dis, 0x6F862642, [("cmp", "edi, 0x100"), ("ja", "0x6f86261b"), ("cmp", "dword ptr [ebp + 0x14], 0"), ("je", "0x6f862680")],
        "消息长 >0x100 即弃；限频标志非零先过计时器 FUN_6f845120")
    seq(rep, dis, 0x6F8626A4, [("mov", "ecx, dword ptr [edx + 0x11c]"), ("test", "ecx, ecx"), ("jle", "0x6f8626e9"), ("mov", "edi, edi"), ("mov", "al, byte ptr [ebp - 0x17]"),
                               ("cmp", "byte ptr [ecx + 0xb4], al"), ("je", "0x6f8626cb")],
        "按发送者 pid 在玩家链（[局+0x11c]）定位玩家记录")
    seq(rep, dis, 0x6F8626CB, [("cmp", "ebx, dword ptr [edx + 0x148]"), ("je", "0x6f8626d7"), ("cmp", "ebx, ecx"), ("jne", "0x6f8626e9"),
                               ("mov", "ecx, dword ptr [edx + 0x58]"), ("sub", "esi, edi"), ("add", "esi, dword ptr [ebp - 0x4c]"), ("push", "edi"),
                               ("push", "esi"), ("push", "dword ptr [ebp - 0x17]"), ("call", "0x6f850830")],
        "连接归属校验后：FUN_6f850830(ECX=[局+0x58], 发送者 pid, 消息指针, 消息长)")
    seq(rep, dis, 0x6F850843, [("mov", "eax, dword ptr [ebp + 8]"), ("mov", "edx, dword ptr [ebp + 0xc]"), ("mov", "byte ptr [ebp - 0x108], al"),
                               ("mov", "ax, word ptr [ebp + 0x10]"), ("push", "esi"), ("mov", "word ptr [ebp - 0x107], ax"), ("mov", "esi, ecx"),
                               ("movzx", "eax, ax"), ("push", "eax"), ("push", "edx"), ("lea", "eax, [ebp - 0x105]"), ("push", "eax"),
                               ("call", "0x6f771a66"), ("add", "esp, 0xc"), ("lea", "eax, [ebp - 0x108]"), ("mov", "ecx, esi"), ("push", "eax"),
                               ("push", "0x20"), ("call", "0x6f84cc40")],
        "FUN_6f850830：记录 {u8 pid, u16 长, 消息字节}→FUN_6f84cc40(事件类 0x20, 记录)")
    seq(rep, dis, 0x6F850AB6, [("push", "esi"), ("mov", "esi, ecx"), ("call", "0x6f154d30"), ("mov", "ecx, dword ptr [ebp + 0xc]"),
                               ("mov", "dword ptr [ebp - 0x14], eax"), ("mov", "eax, dword ptr [ebp + 8]"), ("mov", "dword ptr [ebp - 0x10], eax"), ("mov", "dword ptr [ebp - 8], 0"),
                               ("mov", "dword ptr [ebp - 0xc], 0"), ("test", "ecx, ecx"), ("je", "0x6f850aed")],
        "FUN_6f850ab0：取时间戳 FUN_6f154d30 与事件号入记录首两字")
    seq(rep, dis, 0x6F850AED, [("mov", "ecx, dword ptr [esi + 0x14]"), ("lea", "eax, [ebp - 0x14]"), ("push", "0x14"), ("push", "eax"), ("mov", "edx, 0x18"),
                               ("call", "0x6f0578d0"), ("test", "eax, eax"), ("jne", "0x6f850b11"), ("push", "dword ptr [ebp - 4]"), ("mov", "ecx, esi"),
                               ("push", "dword ptr [ebp - 0xc]"), ("call", "0x6f851150")],
        "FUN_6f850ab0：经调度器 FUN_6f0578d0(事件 0x18, 记录 0x14B)；排程不成则即时 FUN_6f851150")
    seq(rep, dis, 0x6F851150, [("push", "ebp"), ("mov", "ebp, esp"), ("push", "0"), ("push", "0"), ("push", "dword ptr [ebp + 0xc]"), ("add", "ecx, 0x664"),
                               ("push", "dword ptr [ebp + 8]"), ("call", "0x6f78a5c0"), ("pop", "ebp"), ("ret", "8")], "FUN_6f851150＝通知观察者集合（+0x664）")
    seq(rep, dis, 0x6F83FF00, [("push", "esi"), ("mov", "esi, ecx"), ("push", "edi"), ("mov", "edi, edx"), ("test", "esi, esi"), ("je", "0x6f83ff36"),
                               ("mov", "ecx, 0xe"), ("call", "0x6f04efb0"), ("test", "eax, eax"), ("je", "0x6f83ff24"), ("push", "edi"), ("push", "esi"),
                               ("mov", "ecx, eax"), ("call", "0x6f851150"), ("pop", "edi"), ("pop", "esi"), ("ret", "")],
        "调度处理器 FUN_6f83ff00：单例 0xe→FUN_6f851150")
    rstub = pe.u32(0x6F8722B0 + 4 * (0x28 - 0x1D))
    rep.check(rstub == 0x6F8720E0, "路由端 Router_cb 0x6f871f70：op 0x28→跳板 0x6f8720e0→FUN_6f873510（E-0325 增补一 转发体的分发入口）", "stub=0x%08x" % rstub)
    seq(rep, dis, 0x6F873618, [("mov", "al, byte ptr [ebp - 0x13]"), ("cmp", "al, byte ptr [ebx + 0xb4]"), ("jne", "0x6f8735b9"), ("mov", "al, byte ptr [ebp - 0x24]"),
                               ("test", "al, al"), ("je", "0x6f8735b9"), ("movzx", "edx, al"), ("lea", "ecx, [ecx]"), ("mov", "cl, byte ptr [ebp + edx - 0x24]"),
                               ("dec", "edx"), ("cmp", "cl, 0xff"), ("je", "0x6f873645"), ("lea", "eax, [ecx - 1]"), ("cmp", "al, 0xf"), ("ja", "0x6f8735b9")],
        "路由端校验：发送者 pid＝该连接 pid、收件人为 0xff 或 1..16（另有状态门与限频 FUN_6f845120）")
    seq(rep, dis, 0x6F8736C4, [("push", "0xf7"), ("lea", "ecx, [ebp - 0x6c]"), ("mov", "dword ptr [ebp - 4], 1"), ("call", "0x6f04dfa0"), ("push", "0xf"),
                               ("lea", "ecx, [ebp - 0x6c]"), ("call", "0x6f04dfa0"), ("push", "esi"), ("lea", "ecx, [ebp - 0x6c]"), ("call", "0x6f04e050")],
        "重封 0xF7/0x0F 帧（u8 0xF7、u8 0x0F、u16 总长）")
    seq(rep, dis, 0x6F873730, [("test", "eax, eax"), ("je", "0x6f873745"), ("mov", "edx, dword ptr [ebp - 0x48]"), ("push", "dword ptr [ebp - 0x2c]"),
                               ("mov", "ecx, dword ptr [eax + 0x3c]"), ("lea", "edx, [edx - 4]"), ("call", "0x6f1648e0")],
        "按收件人列表经玩家通道 [玩家+0x3c]→FUN_6f1648e0 转发")
    # 带界负结论（沿留项的检索面）：事件字节字段 +0x15 的写方
    bands = ((0x6F27E000, 0x6F290000), (0x6F2E0000, 0x6F320000), (0x6F83F000, 0x6F880000), (0x6F050000, 0x6F060000))
    sites = []
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name != ".text":
            continue
        data = pe.raw[rawptr:rawptr + min(vsize, rawsize)]
        base = pe.base + vaddr
        j = data.find(b"\x88")
        while j >= 0:
            if j + 3 <= len(data) and (data[j + 1] & 0xC0) == 0x40 and (data[j + 1] & 0x07) != 0x04 and data[j + 2] == 0x15:
                va = base + j
                if any(lo <= va < hi for lo, hi in bands):
                    i = dis.at(va)
                    if i.mnemonic == "mov" and i.op_str.startswith("byte ptr [") and "+ 0x15]" in i.op_str:
                        sites.append(va)
            j = data.find(b"\x88", j + 1)
    rep.check(sites == [0x6F30C98D, 0x6F30FBF1],
              "带界检索：胶合屏带 [0x6f27e000,0x6f290000)∪[0x6f2e0000,0x6f320000)、网络带 [0x6f83f000,0x6f880000)、调度带 [0x6f050000,0x6f060000) 内 "
              "`mov byte [reg+0x15], r8`（88 /r disp8 无 SIB）字节型站恰 2：0x6f30c98d／0x6f30fbf1", str([hx(s) for s in sites]))
    for lo, hi, n_call in ((0x6F30C950, 0x6F30C99D, 0), (0x6F30FBB0, 0x6F30FC0E, 1)):
        ins = dis.range(lo, hi)
        w = [(i.mnemonic, i.op_str) for i in ins if i.mnemonic == "mov" and i.op_str.startswith(("dword ptr [", "byte ptr ["))]
        dests = [op.split(",")[0] for _, op in w]
        rep.check(ins[0].mnemonic == "push" and ins[-1].mnemonic == "ret" and ins[-1].op_str == "0x14"
                  and sum(1 for d in dests if d.endswith("+ 8]")) == 1 and sum(1 for d in dests if d.endswith("+ 0x15]")) == 1
                  and not any(d.endswith("+ 0x18]") for d in dests) and len(callers(pe, lo)) == n_call,
              "事件线 ctor 对 FUN_%08x（ret 0x14 五实参：+8←实参 2、+0xc←实参 3、+0x10←实参 4、+0x14/+0x15←字节实参 1/5；直调站 %d）：体内零 +0x18 字段写——非屏 11 聊天事件 {+8=9, +0x15=pid, +0x18=消息} 的生产方" % (lo, n_call),
              "dests=%s" % sorted(set(d.replace("dword ptr ", "").replace("byte ptr ", "") for d in dests)))
    rep.note("上游链定谳（静态逐站）：客机 0x0F→FUN_6f860820→FUN_6f862570→FUN_6f850830→FUN_6f84cc40(0x20)→FUN_6f850ab0→"
             "（EvtSched 0x18：FUN_6f83ff00→单例 0xe）→FUN_6f851150→观察者集合 +0x664 的 vt+0x10(记录, 长)。"
             "未闭（沿留）：把记录 {pid, 长, 消息} 转成屏事件 {+8=9, +0x15=pid, +0x18=消息} 的订阅读方未定位"
             "（线索：LAN 胶合事件线形 ctor 族 FUN_6f30c950／FUN_6f30fbb0 写 +0x8/+0x14/+0x15，非该事件本体）。")


def section_g_static(rep, pe, dis):
    rep.head("\n## G-static. 清空体／MaxLines 落地／行解析门序与断行宽／滚到底填行体逐句钉")
    seq(rep, dis, 0x6F0B5B13, [("mov", "eax, dword ptr [esi + 0x230]"), ("test", "eax, eax"), ("je", "0x6f0b5b2c"), ("push", "0"), ("push", "-1"),
                               ("push", "0x6f950b70"), ("push", "eax"), ("call", "0x6f1205ce")],
        "清空体 FUN_6f0b5b10 首段：缓存串 +0x230 非空则释放（Storm #403）")
    seq(rep, dis, 0x6F0B5B2C, [("push", "ebx"), ("mov", "ebx, dword ptr [esi + 0x1e8]"), ("push", "edi"), ("xor", "edi, edi"), ("mov", "dword ptr [esi + 0x230], 0"),
                               ("test", "ebx, ebx"), ("je", "0x6f0b5b72"), ("mov", "eax, dword ptr [esi + 0x1ec]"), ("mov", "eax, dword ptr [eax + edi*4]"),
                               ("test", "eax, eax"), ("je", "0x6f0b5b60"), ("push", "0"), ("push", "-1"), ("push", "0x6f950b70"), ("push", "eax"),
                               ("call", "0x6f1205ce"), ("mov", "eax, dword ptr [esi + 0x1ec]"), ("mov", "dword ptr [eax + edi*4], 0"), ("inc", "edi"),
                               ("cmp", "edi, ebx"), ("jb", "0x6f0b5b44")],
        "清空体中段：缓存指针清零；逐条释放行串环内 count 条串并清槽")
    seq(rep, dis, 0x6F0B5B72, [("mov", "eax, dword ptr [esi + 0x1ec]"), ("pop", "edi"), ("pop", "ebx"), ("test", "eax, eax"), ("je", "0x6f0b5b8d"),
                               ("push", "0"), ("push", "-2"), ("push", "0x6fb7c4c4"), ("push", "eax"), ("call", "0x6f1205ce"), ("mov", "dword ptr [esi + 0x1e4], 0"),
                               ("mov", "dword ptr [esi + 0x1e8], 0"), ("mov", "dword ptr [esi + 0x1ec], 0"), ("mov", "dword ptr [esi + 0x1f4], 0"), ("pop", "esi"), ("ret", "")],
        "清空体尾段：释放行串环数组、{容,数,据} 三槽与写位 +0x1f4 清零——纯清空（缓存串＋行串环），不触行框数组与 MaxLines")
    seq(rep, dis, 0x6F0B64D3, [("mov", "eax, dword ptr [ebp + 8]"), ("push", "esi"), ("mov", "esi, ecx"), ("mov", "dword ptr [esi + 0x1f8], eax"),
                               ("call", "0x6f0b5b10"), ("mov", "dword ptr [esi + 0x220], 1"), ("pop", "esi"), ("pop", "ebp"), ("ret", "4")],
        "MaxLines 落地 FUN_6f0b64d0(maxLines)：写 +0x1f8 → 清空体 → 置 +0x220=1（设 MaxLines 即清历史）")
    seq(rep, dis, 0x6F0B6503, [("push", "esi"), ("mov", "esi, ecx"), ("call", "0x6f0b5b10"), ("push", "dword ptr [ebp + 8]"), ("mov", "ecx, esi"),
                               ("call", "0x6f0b5a40"), ("pop", "esi"), ("pop", "ebp"), ("ret", "4")],
        "SetText 形 FUN_6f0b6500(s)：清空体 → 追加器 FUN_6f0b5a40(s)（增补三事实⑤复引）")
    seq(rep, dis, 0x6F0B6553, [("call", "dword ptr [eax + 0x10]"), ("test", "eax, eax"), ("je", "0x6f0b6846"), ("cmp", "dword ptr [ebx + 0x230], 0"),
                               ("je", "0x6f0b6846"), ("mov", "ecx, dword ptr [ebx + 0x20c]"), ("movss", "xmm0, dword ptr [ebp - 0x21c]"), ("add", "ecx, 0xb4"),
                               ("subss", "xmm0, dword ptr [ebp - 0x224]"), ("mov", "dword ptr [ebx + 0x228], 0")],
        "行解析 FUN_6f0b6520 门序：矩形可取 ∧ 缓存 +0x230 非空 → 过门即清 +0x228；断行宽起算＝c3−c1（出参基 [ebp-0x228]：+0xc＝c3、+4＝c1）")
    seq(rep, dis, 0x6F0B65A0, [("call", "eax"), ("movss", "xmm1, dword ptr [ebp - 0x210]"), ("xor", "edi, edi"), ("movss", "xmm0, dword ptr [ebx + 0x218]"),
                               ("mulss", "xmm0, dword ptr [0x6f95ad98]"), ("mov", "esi, dword ptr [ebx + 0x230]"), ("mov", "dword ptr [ebp - 0x214], edi"),
                               ("fstp", "dword ptr [ebp - 0x208]"), ("subss", "xmm1, dword ptr [ebp - 0x208]"), ("mov", "dword ptr [ebp - 0x208], edi"),
                               ("subss", "xmm1, xmm0"), ("subss", "xmm1, dword ptr [0x6f95c758]"), ("movss", "dword ptr [ebp - 0x210], xmm1")],
        "断行宽＝(c3−c1)−滚动条宽（滚动条布局 vt+0x18）−2×内缩−0.0165——与行框宽同式同常量")
    seq(rep, dis, 0x6F0B6630, [("call", "0x6f0999d0"), ("push", "ecx"), ("mov", "ecx, ebx"), ("fstp", "dword ptr [esp]"), ("call", "0x6f0999b0"),
                               ("mov", "edx, esi"), ("mov", "ecx, eax"), ("call", "0x6f17fc20")],
        "断行引擎调用 FUN_6f17fc20(柄←FUN_6f0999b0, 串, 高←FUN_6f0999d0, 断行宽, …)（E-0334 F 节同族复引；引擎本体本窗未上执行台）")
    seq(rep, dis, 0x6F0B6832, [("mov", "dword ptr [ebx + 0x230], 0"), ("mov", "dword ptr [ebx + 0x220], 1"), ("mov", "ecx, dword ptr [ebp - 4]"), ("xor", "ecx, ebp")],
        "行解析尾：缓存指针清零、置 +0x220=1（增补三事实⑦复引）")
    seq(rep, dis, 0x6F0B6189, [("mov", "edi, ecx"), ("mov", "ecx, dword ptr [edi + 0x20c]"), ("mov", "eax, dword ptr [edi + 0x1e8]"), ("mov", "ebx, dword ptr [edi + 0x200]"),
                               ("mov", "dword ptr [edi + 0x220], 0"), ("test", "byte ptr [ecx + 0xb0], 3"), ("mov", "dword ptr [ebp - 8], eax"), ("je", "0x6f0b6243")],
        "滚到底/填行体 FUN_6f0b6180 入口：清 +0x220；取行串数、行框数；滚动条旗 +0xb0 位0/1 全零（显示）→显示支 0x6f0b6243，否则隐藏支（非零＝隐藏，与行框同约定）")
    seq(rep, dis, 0x6F0B61BB, [("sub", "eax, ebx"), ("movd", "xmm0, eax"), ("cvtdq2pd", "xmm0, xmm0"), ("shr", "eax, 0x1f"), ("addsd", "xmm0, qword ptr [eax*8 + 0x6f9517c0]"),
                               ("mov", "eax, dword ptr [ecx]"), ("cvtpd2ps", "xmm0, xmm0"), ("movss", "dword ptr [ebp - 4], xmm0"), ("movss", "dword ptr [ecx + 0x1f0], xmm0"),
                               ("call", "dword ptr [eax + 0x108]"), ("cmp", "dword ptr [edi + 0x21c], 0"), ("je", "0x6f0b61f8"), ("xorps", "xmm0, xmm0"),
                               ("jmp", "0x6f0b61fd"), ("movss", "xmm0, dword ptr [ebp - 4]"), ("push", "0"), ("push", "ecx"), ("mov", "ecx, dword ptr [edi + 0x20c]"),
                               ("movss", "dword ptr [esp], xmm0"), ("call", "0x6f0ab3b0"), ("mov", "ecx, dword ptr [edi + 0x20c]"), ("mov", "eax, dword ptr [ecx]"),
                               ("call", "dword ptr [eax + 0xd4]"), ("mov", "ecx, dword ptr [edi + 0x20c]"), ("push", "1"), ("add", "ecx, 0xb4"), ("call", "0x6f0bd630"), ("jmp", "0x6f0b6328")],
        "隐藏且溢出（行串数＞行框数）＝溢出起步：上限 +0x1f0＝行串数−行框数；位＝(+0x21c≠0 ? 0.0 : 上限)（+0x21c＝自动跟随最新的开关）；SetPosition 后 vt+0xd4 显示")
    seq(rep, dis, 0x6F0B6236, [("test", "byte ptr [ecx + 0xb0], 3"), ("jne", "0x6f0b6328")], "隐藏且未溢出：直接填行（保持隐藏）")
    seq(rep, dis, 0x6F0B6243, [("cmp", "eax, ebx"), ("ja", "0x6f0b626f"), ("movss", "xmm0, dword ptr [ecx + 0x1f0]"), ("push", "0"), ("push", "ecx"),
                               ("movss", "dword ptr [esp], xmm0"), ("call", "0x6f0ab3b0"), ("mov", "ecx, dword ptr [edi + 0x20c]"), ("mov", "eax, dword ptr [ecx]"),
                               ("call", "dword ptr [eax + 0xd0]"), ("jmp", "0x6f0b6328")],
        "显示且不再溢出：位钳到上限后 vt+0xd0 隐藏（溢出收尾）")
    seq(rep, dis, 0x6F0B626F, [("test", "byte ptr [ecx + 0xb0], 3"), ("jne", "0x6f0b6328"), ("movss", "xmm1, dword ptr [ecx + 0x1f0]"), ("sub", "eax, ebx"),
                               ("movss", "dword ptr [ebp - 0xc], xmm1"), ("movd", "xmm0, eax"), ("cvtdq2pd", "xmm0, xmm0"), ("shr", "eax, 0x1f"),
                               ("addsd", "xmm0, qword ptr [eax*8 + 0x6f9517c0]"), ("cvtpd2ps", "xmm0, xmm0"), ("ucomiss", "xmm1, xmm0"), ("movss", "dword ptr [ebp - 4], xmm0"),
                               ("lahf", ""), ("test", "ah, 0x44"), ("jnp", "0x6f0b6328"), ("mov", "eax, dword ptr [ecx]"), ("movss", "dword ptr [ecx + 0x1f0], xmm0"),
                               ("call", "dword ptr [eax + 0x108]")],
        "显示且溢出：旧上限存 [ebp-0xc]、新上限＝行串数−行框数；相等即填行，否则写上限并进调整支")
    seq(rep, dis, 0x6F0B62C1, [("cmp", "dword ptr [edi + 0x21c], 0"), ("mov", "ecx, dword ptr [edi + 0x20c]"), ("movss", "xmm2, dword ptr [ecx + 0x1f4]"),
                               ("je", "0x6f0b62ef"), ("ucomiss", "xmm2, dword ptr [0x6f950d84]"), ("lahf", ""), ("test", "ah, 0x44"), ("jp", "0x6f0b62ef"),
                               ("mov", "dword ptr [edi + 0x22c], 0"), ("cmp", "dword ptr [edi + 0x22c], 0"), ("je", "0x6f0b6328"), ("movss", "xmm1, dword ptr [ebp - 4]"),
                               ("movaps", "xmm0, xmm1"), ("mov", "dword ptr [edi + 0x22c], 0"), ("subss", "xmm0, dword ptr [ebp - 0xc]"), ("addss", "xmm0, xmm2"),
                               ("comiss", "xmm0, xmm1"), ("ja", "0x6f0b631b"), ("movaps", "xmm1, xmm0"), ("push", "0"), ("push", "ecx"),
                               ("movss", "dword ptr [esp], xmm1"), ("call", "0x6f0ab3b0")],
        "调整支：+0x21c≠0 且位＝0（在底）→ 清 +0x22c（不调整＝跟随最新）；标仍在 → 清标、位＝min(位＋(新上限−旧上限), 新上限)（同一批行在视）；位 0＝底/最新、上限＝顶/最旧")
    seq(rep, dis, 0x6F0B6328, [("mov", "ecx, edi"), ("xor", "esi, esi"), ("call", "0x6f0b5c50"), ("mov", "dword ptr [ebp - 4], eax"), ("cmp", "eax, dword ptr [ebp - 8]"),
                               ("jae", "0x6f0b6384"), ("lea", "esp, [esp]"), ("cmp", "esi, ebx"), ("jae", "0x6f0b63a6"), ("mov", "eax, dword ptr [edi + 0x204]"),
                               ("mov", "ecx, dword ptr [eax + esi*4]"), ("mov", "eax, dword ptr [ecx]"), ("call", "dword ptr [eax + 0xd4]"), ("push", "dword ptr [ebp - 4]"),
                               ("mov", "ecx, edi"), ("call", "0x6f0b5c10"), ("mov", "ecx, dword ptr [edi + 0x1ec]"), ("mov", "eax, dword ptr [ecx + eax*4]"),
                               ("mov", "ecx, dword ptr [edi + 0x204]"), ("push", "eax"), ("mov", "ecx, dword ptr [ecx + esi*4]"), ("call", "0x6f0aa130"),
                               ("mov", "eax, dword ptr [ebp - 4]"), ("inc", "esi"), ("inc", "eax"), ("mov", "dword ptr [ebp - 4], eax")],
        "填行：首逻辑行＝FUN_6f0b5c50；行框 k：vt+0xd4 显示 → 取环下标 FUN_6f0b5c10(首＋k) → FUN_6f0aa130(行框, 行串)")
    seq(rep, dis, 0x6F0B5C50, [("mov", "eax, dword ptr [ecx + 0x20c]"), ("test", "byte ptr [eax + 0xb0], 3"), ("jne", "0x6f0b5c84"), ("movss", "xmm0, dword ptr [eax + 0x1f0]"),
                               ("xor", "edx, edx"), ("push", "esi"), ("cvttss2si", "esi, dword ptr [eax + 0x1f4]"), ("cmp", "esi, dword ptr [ecx + 0x1e8]"),
                               ("cmovge", "esi, edx"), ("call", "0x6f7712e0"), ("sub", "eax, esi"), ("pop", "esi"), ("ret", "")],
        "首逻辑行 FUN_6f0b5c50：隐藏→0；显示→(int)上限−(int)位（位≥行串数按 0）")
    seq(rep, dis, 0x6F0B5C10, [("push", "ebp"), ("mov", "ebp, esp"), ("mov", "eax, dword ptr [ecx + 0x1f8]"), ("mov", "edx, dword ptr [ecx + 0x1e8]"), ("test", "eax, eax"),
                               ("je", "0x6f0b5c3a"), ("cmp", "edx, eax"), ("jb", "0x6f0b5c3a"), ("mov", "eax, dword ptr [ecx + 0x1f4]"), ("add", "eax, dword ptr [ebp + 8]"),
                               ("cmp", "eax, edx"), ("jb", "0x6f0b5c3d"), ("sub", "eax, edx"), ("pop", "ebp"), ("ret", "4")],
        "环下标映射 FUN_6f0b5c10(逻辑行)：MaxLines≠0 ∧ 行串数≥MaxLines → 写位＋逻辑行（≥行串数减一次），否则即逻辑行")
    seq(rep, dis, 0x6F0AB3B3, [("movss", "xmm0, dword ptr [ebp + 8]"), ("push", "esi"), ("mov", "esi, ecx"), ("movss", "xmm1, dword ptr [esi + 0x1f0]"), ("comiss", "xmm1, xmm0"),
                               ("jbe", "0x6f0ab3cd"), ("movaps", "xmm2, xmm0"), ("jmp", "0x6f0ab3d0"), ("movaps", "xmm2, xmm1"), ("movss", "xmm3, dword ptr [esi + 0x1ec]"),
                               ("comiss", "xmm2, xmm3"), ("jbe", "0x6f0ab3e7"), ("comiss", "xmm1, xmm0"), ("ja", "0x6f0ab3ea"), ("movaps", "xmm0, xmm1"),
                               ("jmp", "0x6f0ab3ea"), ("movaps", "xmm0, xmm3"), ("mov", "eax, dword ptr [esi]"), ("movss", "dword ptr [esi + 0x1f4], xmm0"),
                               ("call", "dword ptr [eax + 0x108]"), ("cmp", "dword ptr [ebp + 0xc], 0"), ("je", "0x6f0ab415"), ("movss", "xmm0, dword ptr [esi + 0x1f4]"),
                               ("push", "ecx"), ("mov", "ecx, esi"), ("movss", "dword ptr [esp], xmm0"), ("call", "0x6f0ab060"), ("pop", "esi"), ("pop", "ebp"), ("ret", "8")],
        "SetPosition FUN_6f0ab3b0(滚动条, 值, 通知)：钳到 [下限 +0x1ec, 上限 +0x1f0] 写位 +0x1f4（增补三「写 +0x1f4」复引）→ vt+0x108 → 通知非零再 FUN_6f0ab060")
    for site, name in ((0x6F0B63EA, "FUN_6f0b63b0＝位−行框数"), (0x6F0B6426, "FUN_6f0b63f0＝位＋行框数"), (0x6F0B64A6, "FUN_6f0b6490＝位取下限")):
        i = dis.at(site)
        rep.check(i.mnemonic == "call" and i.op_str == "0x6f0ab3b0", "滚动交互小体 %s：尾调 SetPosition（通知＝1）" % name, "0x%08x %s %s" % (i.address, i.mnemonic, i.op_str))


def section_i_static(rep, pe, dis):
    rep.head("\n## I-static. 滚动条宽施加链逐句钉（FDF Width→定义→INHERITS→绑定趟→走查器→apply[13] 族内基座→Width/Height 施加叶）")
    seq(rep, dis, 0x6F074051, [("sub", "esi, 0x180"), ("je", "0x6f074080"), ("sub", "esi, 0x60"), ("jne", "0x6f074093"), ("movss", "xmm0, dword ptr [ebp + 8]"),
                               ("push", "ecx"), ("mov", "ecx, dword ptr [ebp + 0xc]"), ("movss", "dword ptr [esp], xmm0"), ("call", "0x6f075f00")],
        "FDF Width/Height 处理器 FUN_6f074010：token−0x180（Height）命中→跳 0x6f074080 调 FUN_6f075d00；再 −0x60（即 token 0x1e0＝Width）→调 FUN_6f075f00(定义, 值)（E-0069 token 复引）")
    seq(rep, dis, 0x6F074080, [("movss", "xmm0, dword ptr [ebp + 8]"), ("push", "ecx"), ("mov", "ecx, dword ptr [ebp + 0xc]"), ("movss", "dword ptr [esp], xmm0"), ("call", "0x6f075d00")],
        "Height 支调 FUN_6f075d00(定义, 值)")
    seq(rep, dis, 0x6F075F00, [("push", "ebp"), ("mov", "ebp, esp"), ("movss", "xmm0, dword ptr [ebp + 8]"), ("or", "dword ptr [ecx + 0x50], 1"),
                               ("movss", "dword ptr [ecx + 0x84], xmm0"), ("pop", "ebp"), ("ret", "4")],
        "Width 定义叶 FUN_6f075f00：旗字 +0x50|=1、值 +0x84")
    seq(rep, dis, 0x6F075D00, [("push", "ebp"), ("mov", "ebp, esp"), ("movss", "xmm0, dword ptr [ebp + 8]"), ("or", "dword ptr [ecx + 0x50], 2"),
                               ("movss", "dword ptr [ecx + 0x88], xmm0"), ("pop", "ebp"), ("ret", "4")],
        "Height 定义叶 FUN_6f075d00：旗字 +0x50|=2、值 +0x88")
    seq(rep, dis, 0x6F08D19A, [("cmp", "esi, 0x1cc"), ("jne", "0x6f08d1ab"), ("mov", "ecx, dword ptr [ebp + 0xc]"), ("push", "eax"), ("call", "0x6f08d2b0")],
        "TextAreaScrollBar 处理器 FUN_6f08d170：属性串非空且 token 0x1cc→FUN_6f08d2b0(定义, 名)")
    seq(rep, dis, 0x6F08D2BF, [("mov", "dword ptr [ebp + 8], eax"), ("add", "ecx, 0x190"), ("pop", "ebp"), ("jmp", "0x6f051310")],
        "FUN_6f08d2b0：名非空→定义 +0x190 串槽经 FUN_6f051310 赋值——属性只落「名」，不落子定义指针")
    seq(rep, dis, 0x6F08CFFC, [("lea", "eax, [ebx + 0x190]"), ("mov", "dword ptr [ebx + 0x19c], 0"), ("mov", "ecx, eax"), ("mov", "dword ptr [ebp - 8], eax"),
                               ("call", "0x6f0516f0"), ("test", "eax, eax"), ("mov", "edx, 0x6f950d90"), ("cmovne", "edx, eax"), ("cmp", "byte ptr [edx], 0"),
                               ("je", "0x6f08d0ad"), ("push", "esi"), ("mov", "esi, dword ptr [ebx + 0x44]"), ("test", "esi, esi"), ("jle", "0x6f08d0ac")],
        "apply[24] 首站＝滚动条子定义绑定趟 FUN_6f08cff0(文本区定义)：先清 +0x19c；属性串（+0x190）非空→走 +0x44 子链")
    seq(rep, dis, 0x6F08D032, [("mov", "ebx, dword ptr [esi + 0xc]"), ("lea", "ecx, [ebx + 0x1c]"), ("call", "0x6f0516f0"), ("mov", "ecx, dword ptr [ebp - 8]"),
                               ("mov", "edi, eax"), ("call", "0x6f0516f0"), ("test", "edi, edi"), ("mov", "ecx, 0x6f950d90"), ("push", "0x7fffffff"),
                               ("cmovne", "ecx, edi"), ("test", "eax, eax"), ("push", "ecx"), ("mov", "ecx, 0x6f950d90"), ("cmovne", "ecx, eax"),
                               ("push", "ecx"), ("call", "0x6f12070c")],
        "逐节点：子定义名（[节点+0xc]+0x1c）与属性串经 Storm #508 比较（上限 0x7fffffff）")
    seq(rep, dis, 0x6F08D067, [("mov", "edi, dword ptr [ebp - 4]"), ("test", "eax, eax"), ("jne", "0x6f08d081"), ("cmp", "dword ptr [ebx + 0x2c], 0xd"),
                               ("jne", "0x6f08d081"), ("mov", "dword ptr [edi + 0x19c], ebx"), ("mov", "dword ptr [esi + 8], 1")],
        "同名且子定义型 id（+0x2c）＝13（SCROLLBAR）→`+0x19c`＝该子定义指针、节点 consumed（节点+8=1）")
    rep.check(pe.cstr(pe.u32(VA_TYPE_TABLE + 8 * 13)) == "SCROLLBAR" and pe.cstr(pe.u32(VA_TYPE_TABLE + 8 * 11)) == "SLIDER" and pe.cstr(pe.u32(VA_TYPE_TABLE + 8 * 24)) == "TEXTAREA",
              "帧型注册表 0x6f956ee8：[13]＝SCROLLBAR、[11]＝SLIDER、[24]＝TEXTAREA（E-0016/E-0052 复引）",
              "%s/%s/%s" % (pe.cstr(pe.u32(VA_TYPE_TABLE + 8 * 13)), pe.cstr(pe.u32(VA_TYPE_TABLE + 8 * 11)), pe.cstr(pe.u32(VA_TYPE_TABLE + 8 * 24))))
    rep.check([pe.u32(VA_INHERITS_TABLE + 4 * k) for k in (13, 11, 2, 4, 1)] == [0x6F086550, 0x6F085B00, 0x6F080100, 0x6F0810C0, 0x6F06EA10],
              "INHERITS 分发表 0x6fb66028：槽 13＝SCROLLBAR FUN_6f086550、槽 11＝SLIDER FUN_6f085b00、槽 2＝CONTROL FUN_6f080100、槽 4＝SPRITE FUN_6f0810c0、槽 1＝FRAME FUN_6f06ea10（E-0054 复引）",
              str([hx(pe.u32(VA_INHERITS_TABLE + 4 * k)) for k in (13, 11, 2, 4, 1)]))
    got = []
    for va, target in ((0x6F08655E, "0x6f085b00"), (0x6F085B12, "0x6f080100"), (0x6F080117, "0x6f0810c0"), (0x6F0810CF, "0x6f06ea10"), (0x6F06EA26, "0x6f06e990")):
        i = dis.at(va)
        got.append(i.mnemonic == "call" and i.op_str == target)
    rep.check(got == [True] * 5, "INHERITS 委派链（各槽守卫＝父指针非零且子≠父，寄存器面随槽而异；守卫后首调）：SCROLLBAR→SLIDER→CONTROL→SPRITE→FRAME→BASE")
    seq(rep, dis, 0x6F06EA46, [("mov", "eax, dword ptr [esi + 0x84]"), ("mov", "dword ptr [edi + 0x84], eax"), ("mov", "eax, dword ptr [esi + 0x88]"),
                               ("mov", "dword ptr [edi + 0x88], eax"), ("mov", "eax, dword ptr [esi + 0x50]"), ("mov", "dword ptr [edi + 0x50], eax")],
        "FRAME 槽 FUN_6f06ea10（ECX=子定义、EDX=父定义）标量拷贝对：+0x84（Width）、+0x88（Height）、+0x50（旗字）父→子（E-0054 拷贝集复引）")
    rep.check([pe.u32(VA_APPLY_TABLE + 4 * k) for k in (13, 11, 2, 4, 1, 24)] == [0x6F093CA0, 0x6F093A60, 0x6F092C50, 0x6F092E70, 0x6F092A90, 0x6F094840],
              "apply 表 0x6f95a4a0：[13]＝SCROLLBAR FUN_6f093ca0、[11]＝SLIDER FUN_6f093a60、[2]＝CONTROL FUN_6f092c50、[4]＝SPRITE FUN_6f092e70、[1]＝FRAME FUN_6f092a90、[24]＝TEXTAREA FUN_6f094840（E-0315 apply[13]、E-0168/E-0209 复引）",
              str([hx(pe.u32(VA_APPLY_TABLE + 4 * k)) for k in (13, 11, 2, 4, 1, 24)]))
    got = []
    for va, target in ((0x6F093CD9, "0x6f093a60"), (0x6F093AA2, "0x6f092c50"), (0x6F092C89, "0x6f092e70"), (0x6F092E96, "0x6f092a90")):
        i = dis.at(va)
        got.append(i.mnemonic == "call" and i.op_str == target)
    rep.check(got == [True] * 4, "apply 族内基座链：SCROLLBAR apply[13]→SLIDER apply[11]→CONTROL apply[2]→SPRITE apply[4]→FRAME apply[1]（各体首段同实参透传）")
    seq(rep, dis, 0x6F092AC7, [("mov", "edx, edi"), ("mov", "ecx, esi"), ("call", "0x6f096a70")], "FRAME apply[1] 调施加叶：ECX=定义（esi）、EDX=运行帧（edi）")
    seq(rep, dis, 0x6F096A70, [("push", "esi"), ("mov", "esi, ecx"), ("push", "edi"), ("mov", "edi, edx"), ("test", "byte ptr [esi + 0x50], 1"), ("je", "0x6f096a95"),
                               ("movss", "xmm0, dword ptr [esi + 0x84]"), ("push", "ecx"), ("lea", "ecx, [edi + 0xb4]"), ("movss", "dword ptr [esp], xmm0"),
                               ("call", "0x6f0bd960"), ("test", "byte ptr [esi + 0x50], 2"), ("je", "0x6f096ab4"), ("movss", "xmm0, dword ptr [esi + 0x88]"),
                               ("push", "ecx"), ("lea", "ecx, [edi + 0xb4]"), ("movss", "dword ptr [esp], xmm0"), ("call", "0x6f0bd7c0"), ("pop", "edi"), ("pop", "esi"), ("ret", "")],
        "Width/Height 施加叶 FUN_6f096a70(定义, 运行帧)：旗字 +0x50 位0→SetWidth(帧布局+0xb4, 定义+0x84)、位1→SetHeight(帧布局+0xb4, 定义+0x88)（E-0209 复引）")
    seq(rep, dis, 0x6F095A5C, [("cmp", "dword ptr [esi + 0x38], 0"), ("mov", "eax, dword ptr [esi + 0x2c]"), ("mov", "eax, dword ptr [eax*4 + 0x6f95a4a0]"),
                               ("mov", "dword ptr [ebp - 8], eax"), ("jne", "0x6f095a8d")],
        "走查器 FUN_6f095a50：按子定义型 id（+0x2c）查 apply 表取施加函数；+0x38＝0 时先给内嵌帧设名")
    seq(rep, dis, 0x6F0A1393, [("mov", "edx, dword ptr [edi + 0x164]"), ("mov", "ecx, dword ptr [edi + 0x160]"), ("call", "0x6f09ef60"), ("mov", "eax, dword ptr [edi + 0x160]"),
                               ("test", "eax, eax"), ("je", "0x6f0a13c0"), ("push", "0"), ("push", "0x264"), ("push", "0x6f95a878"), ("push", "eax"), ("call", "0x6f1205ce"),
                               ("push", "esi"), ("push", "0x265"), ("push", "0x6f95a878"), ("push", "ebx"), ("call", "0x6f120688"), ("mov", "esi, dword ptr [ebp + 0xc]"),
                               ("mov", "edx, edi"), ("push", "esi"), ("mov", "ecx, ebx"), ("mov", "dword ptr [edi + 0x160], eax"), ("call", "0x6f09ee70"),
                               ("mov", "dword ptr [edi + 0x164], esi")],
        "设名站 FUN_6f0a1380＝CFrame::SetName（E-0173 复引）：帧 +0x160 释放旧名、Storm #507 复制新名、FUN_6f09ee70 注册——与几何无关（执行台以记录实参的替身代行）")
    seq(rep, dis, 0x6F095A8D, [("mov", "ecx, esi"), ("call", "0x6f094de0"), ("push", "dword ptr [ebp + 0x10]"), ("mov", "edx, dword ptr [ebp + 0xc]"),
                               ("push", "dword ptr [ebp + 8]"), ("push", "dword ptr [ebp - 4]"), ("call", "dword ptr [ebp - 8]")],
        "走查器尾：FUN_6f094de0（清子定义自身子链的 consumed 标）后 apply[型](ECX=子定义, EDX=内嵌滚动条帧对象, 栈＝运行帧, apply 第 1 参, 第 3 参)")
    seq(rep, dis, 0x6F094DE0, [("mov", "eax, dword ptr [ecx + 0x44]"), ("test", "eax, eax"), ("jle", "0x6f094dfe"), ("jmp", "0x6f094df0"), ("lea", "esp, [esp]"),
                               ("mov", "dword ptr [eax + 8], 0"), ("mov", "eax, dword ptr [eax + 4]"), ("test", "eax, eax"), ("jg", "0x6f094df0"), ("ret", "")],
        "FUN_6f094de0：沿 +0x44 子链逐节点清 consumed（节点+8=0）")
    rep.note("定谳：`TextAreaScrollBar \"ChatScrollBar\"` 只把名落定义 +0x190；滚动条子定义指针 +0x19c 由 apply[24] 首站绑定趟在子链上按「同名＋型 13」绑定。"
             "屏 11 `ChatScrollBar` 为继承标准模板的空体：模板 Width 0.0165 经 INHERITS 拷入，运行期经走查器→apply[13] 族内基座→施加叶 SetWidth 落在内嵌滚动条帧。")


def section_corpus(rep, opts):
    rep.head("\n## H. 语料（屏 11 面板 FDF＋标准模板滚动条宽；War3xLocal.mpq 生效档）")
    if not opts.get("mpq") or not opts.get("mpq2"):
        rep.skip("MPQ 实参缺席（--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>），语料节整节跳过")
        return
    import probe_e0334_menu_text_fonts_emu as E
    from probe_e0167_fdf_panels import Archive
    import re
    tb = E.load_explode_tables()
    patch, local = opts["mpq"], opts["mpq2"]
    rep.check(hashlib.sha256(open(patch, "rb").read()).hexdigest() == MPQ_PATCH_SHA256, "War3Patch.mpq sha256 对 E-0130 基线", MPQ_PATCH_SHA256[:16] + "…")
    rep.check(hashlib.sha256(open(local, "rb").read()).hexdigest() == MPQ_LOCAL_SHA256, "War3xLocal.mpq sha256 对 E-0130 基线", MPQ_LOCAL_SHA256[:16] + "…")
    aP, aL = Archive(patch), Archive(local)
    fdf, st = E.read_any(aL, r"UI\FrameDef\Glue\GameChatroom.fdf", tb)
    rep.check(fdf is not None and st == "explode" and hashlib.sha256(fdf).hexdigest() == FDF_CHATROOM_SHA256, "GameChatroom.fdf 有效源＝War3xLocal.mpq（explode，%d B）" % len(fdf or b""))
    txt = (fdf or b"").decode("latin1")
    blk = re.search(r'Frame "TEXTAREA" "ChatTextArea" \{(.*?)\n    \}', txt, re.S)
    body = blk.group(1) if blk else ""
    vals = dict(LH=re.search(r"TextAreaLineHeight\s+([0-9.]+)", body), LG=re.search(r"TextAreaLineGap\s+([0-9.]+)", body), INS=re.search(r"TextAreaInset\s+([0-9.]+)", body),
                MAXL=re.search(r"TextAreaMaxLines\s+(\d+)", body), W=re.search(r"\n        Width\s+([0-9.]+)", body), H=re.search(r"\n        Height\s+([0-9.]+)", body))
    got = {k: (v.group(1) if v else None) for k, v in vals.items()}
    rep.check(got == dict(LH="0.01", LG="0.0015", INS="0.0", MAXL="128", W="0.461875", H="0.094375"), "ChatTextArea 块六值（增补三事实⑧复引；执行台 B/C 节输入）", str(got))
    rep.check(re.search(r'SetPoint TOPLEFT, "GameChatroom", TOPLEFT, 0\.014375, -0\.453125', body) is not None, "ChatTextArea 锚 TOPLEFT(GameChatroom) (0.014375, −0.453125)")
    std, st2 = E.read_any(aL, r"UI\FrameDef\Glue\StandardTemplates.fdf", tb)
    rep.check(std is not None and st2 == "explode" and hashlib.sha256(std).hexdigest() == STD_TEMPLATES_SHA256 and len(std) == 42243,
              "StandardTemplates.fdf 生效档＝War3xLocal.mpq（explode，42,243 B）", "%s len=%d" % (st2, len(std or b"")))
    rep.check(E.read_any(aP, r"UI\FrameDef\Glue\StandardTemplates.fdf", tb)[1] == "absent", "War3Patch.mpq 无 StandardTemplates.fdf（不参与覆盖）")
    aX = Archive(os.path.join(os.path.dirname(local), "War3x.mpq"))
    rep.check(aX.find(b"UI\\FrameDef\\Glue\\StandardTemplates.fdf") is None, "War3x.mpq 无 StandardTemplates.fdf")
    stxt = (std or b"").decode("latin1")
    sb = re.search(r'Frame "SCROLLBAR" "StandardScrollBarTemplate" \{(.*?)\n\}', stxt, re.S)
    sb_body = sb.group(1) if sb else ""
    rep.check(re.search(r"Width 0\.0165", sb_body) is not None and "SliderLayoutVertical" in sb_body, "StandardScrollBarTemplate：Width 0.0165、SliderLayoutVertical（ChatScrollBar 空体继承）",
              "width=%s" % ((re.search(r"Width ([0-9.]+)", sb_body) or [None, None])[1] if sb_body else None))
    rep.check('TextAreaScrollBar "ChatScrollBar"' in body and re.search(r'Frame "SCROLLBAR" "ChatScrollBar" INHERITS WITHCHILDREN "StandardScrollBarTemplate" \{\s*\}', body) is not None,
              "ChatTextArea 块内：属性 `TextAreaScrollBar \"ChatScrollBar\"`＋同名空体 `Frame \"SCROLLBAR\" \"ChatScrollBar\" INHERITS WITHCHILDREN \"StandardScrollBarTemplate\"`（绑定趟所需形；运行期宽见 I 节）")


def main():
    argv = sys.argv[1:]
    opts = {"write": "--write" in argv, "check": "--check" in argv, "mpq": None, "mpq2": None, "dll": None}
    for i, a in enumerate(argv):
        if a == "--mpq" and i + 1 < len(argv) and os.path.exists(argv[i + 1]):
            opts["mpq"] = argv[i + 1]
        if a == "--mpq2" and i + 1 < len(argv) and os.path.exists(argv[i + 1]):
            opts["mpq2"] = argv[i + 1]
    args = [a for k, a in enumerate(argv) if not a.startswith("--") and (k == 0 or argv[k - 1] not in ("--mpq", "--mpq2"))]
    if not args:
        print("usage: probe_e0325f_chat_layout_ev2.py <Game.dll> [--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>] [--write|--check]")
        sys.exit(2)
    dll = args[0]
    opts["dll"] = dll
    pe = PE(dll)
    dis = Dis(pe)
    rep = Report()
    rep.head("# 屏 11 ChatTextArea 行布局沿留定谳摘要（静态字节＋执行台真字节＋语料；CHAT-LAYOUT-EV2，2026-12-09）")
    rep.note("Game.dll sha256=%s" % hashlib.sha256(pe.raw).hexdigest())
    rep.note("执行台：uc_emu32 真字节；CScreenFrame/CTextArea/CTextFrame 真 ctor、真 apply[24]、真 setter/施锚/拉取求值/行构建；"
             "B–G 节：绑定趟 FUN_6f08cff0、基座 CONTROL apply FUN_6f092c50 与走查器 FUN_6f095a50 以替身代行（走查器记录实参）；"
             "I 节：三者全真（绑定趟→走查器→apply[13] 族内基座→Width/Height 施加叶），仅 CFrame::SetName FUN_6f0a1380 以记录实参的替身代行（帧名注册表单例未建模）；"
             "聊天路径 Storm 导入替身 #401/#403/#405/#501/#503/#506/#507/#578（基座 install_storm 另含 #508 名比较等）；查名 FUN_6f30e100 替身（名表注入）；无 War3.exe")
    rep.section("A", lambda: section_a(rep, pe, dis))
    rep.section("B", lambda: S.section_b(dll, rep))
    rep.section("C", lambda: S.section_c(dll, rep))
    rep.section("D-static", lambda: section_d_static(rep, pe, dis))
    rep.section("D", lambda: S.section_d(dll, rep))
    rep.section("E-static", lambda: section_e_static(rep, pe, dis))
    rep.section("E", lambda: S.section_e(dll, rep))
    rep.section("F-static", lambda: section_f_static(rep, pe, dis))
    rep.section("F", lambda: S.section_f(dll, rep))
    rep.section("G-static", lambda: section_g_static(rep, pe, dis))
    rep.section("G", lambda: S.section_g(dll, rep))
    rep.section("H", lambda: section_corpus(rep, opts))
    rep.section("I-static", lambda: section_i_static(rep, pe, dis))
    rep.section("I", lambda: S.section_i(dll, rep))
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
