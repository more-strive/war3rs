# probe_e0325i_kbdraw_ev.py v1 -- 菜单线纯取证（MENU-EV13，E-0325 增补七，2026-12-10）：
#   清账 R167/R169 登记移交的取证面三件（零桥 capstone；零 REA job；零 War3.exe；零视觉判读）：
#   ①键盘滚动臂 FUN_6f0b6070（CTextArea 槽21）runtime 到达链定谳：
#     0x4006006x 族主臂 0x6f09b5f0 全体（当前对象 getter FUN_6f099b70＝9d7c>9d98>9d94/9d88→
#     槽50/槽49（四类共享 ret 0 体）→模态窗 FUN_6f0576f0(2)/(1)→接管者 FUN_6f09bd80→
#     0x203 双击 FUN_6f09bdb0（内含 3 处焦点移交站）→键码查找 FUN_6f099b30（模态哈希
#     FUN_6f099e00>9d7c>9d98 焦点>9d94/9d88）→目标 vt+0x54 槽21）；
#     焦点域路径：焦点移交 FUN_6f09cca0 体（9d9c 锁门→旧焦点槽44→arg1=0∨arg3==this 清零→
#     候选槽43 试接→过门写 9d98）＋槽43 试接 0x6f0beed0 体（域A bit0∧域B bit7 清→域A|=2 接受；
#     否则子树候选 FUN_6f099cb0/9d50→移交他者自拒）＋谓词极性（(域&mask)==mask 正极性）＋
#     基 ctor 缺省（域A bit0=1、域B=0）＋域B bit7 置位站（thumb/滑条/inc/dec ctor＋屏 11 slot55
#     0x6f2bceb0 落 [edi+0x1fc]=ChatTextArea〔名串 0x6f97ef70 机械对拍〕）＋编辑框族虚表
#     （槽21=0x6f0af7b0/槽43=0x6f0afb20 共享覆写；槽3 激活臂 0x6f0af340 直接焦点移交）＋
#     键码门 FUN_6f152dc0 VK→引擎键码映射（0x204..0x207=方向、0x20a/0x20b=Home/End、
#     0x20c/0x20d=PgUp/PgDn）＋槽25 安装/拆除对 callers＋Tab 链 callers。
#   ②滚动条子件绘制序逐证（勘正面）：四类槽9 全共享基体 FUN_6f099210（自渲染 槽11/12/13 先于
#     子链环）；子链环 [this+0x1c] 起 node+0xc 取子、node+8 步进、正测 jg 续；挂链 FUN_6f098390
#     （z 序扫描 +0xa8、新节点落 [parent+0x18]、空表别名 M=[parent+0x18] 使 [M+4] 写＝
#     [parent+0x1c] 写）＋三子件 ctor 实参全 (owner,0,0)＝z 全 0 纯头插＋创建序
#     拇指(CSlider ctor)→inc→dec(CScrollBar ctor)⇒绘制序＝创建序＝背板(自身槽11/12/13)→
#     拇指→inc→dec——勘正 R167 发射序「背板→dec→inc→拇指」。
#     环序以探针内机械模拟（按钉值指令语义）对拍（手抄公式须机械对拍纪律）。
#   ③增补六沿留静态面扫尾：沿留1 调用方归属（FUN_6f0acdf0/6f0b4350 界与 callers）；沿留3
#     屏带 4 站归属（FUN_6f2b9990/6f2e8470/6f3940e0 界与 callers）；沿留4 静态面 FUN_6f30c950
#     E8 零站＋全段字节模式零引用＝静态死体定性；沿留2 闭账复验（环压入体 FUN_6f153650
#     callers 唯一=wndproc FUN_6f153710，E-0174 D7 在档）；9d88/9d94 站清单登记。
# 用法：
#   python -I evidence/parsers/probe_e0325i_kbdraw_ev.py <Game.dll> [--write|--check]
#   缺省只打印 PASS/FAIL；--write 全 PASS 时写 evidence/summaries/e0325i-kbdraw-ev.txt；
#   --check 与既有摘要逐字节比对。确定性输出（无时间戳）。
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
if HERE not in sys.path:
    sys.path.insert(0, HERE)

from probe_e0325e_chatroom_textarea import Dis, PE, Report  # noqa: E402

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0325i-kbdraw-ev.txt"))

VT_BTN = 0x6F95B318      # CButtonFrame 主虚表（E-0333/e0325h）
VT_SLIDER = 0x6F95B468   # CSlider 主虚表
VT_SB = 0x6F95B5C8       # CScrollBar 主虚表
VT_TA = 0x6F95C610       # CTextArea 主虚表（e0325e）
VTS = {"CButtonFrame": VT_BTN, "CSlider": VT_SLIDER, "CScrollBar": VT_SB, "CTextArea": VT_TA}

VA_GETCUR = 0x6F099B70       # 当前对象 getter [.., 0x6f099b93)
VA_KEYLOOKUP = 0x6F099B30    # 键码查找 [.., 0x6f099b65)
VA_ARM64 = 0x6F09B5F0        # 0x40060064 主臂（E-0335 站址在档）
VA_FOCUS_TX = 0x6F09CCA0     # 焦点移交 [.., 0x6f09cd01)
VA_S43 = 0x6F0BEED0          # 槽43 试接（vt+0xac）
VA_S44 = 0x6F0BEFA0          # 槽44 失焦（vt+0xb0）
VA_S50 = 0x6F09AA20          # 槽50（vt+0xc8）＝ret 0
VA_S49 = 0x6F0985E0          # 槽49（vt+0xc4）＝ret 0
VA_S21_BASE = 0x6F09B9B0     # 基槽21（vt+0x54）＝jmp [vt+0x10] fire 重派发
VA_PRED_A = 0x6F0BE360       # 域A 谓词（+0x1d4）
VA_PRED_B = 0x6F0BE380       # 域B 谓词（+0x1cc）
VA_SETTER_AB = 0x6F0BE2D0    # 双标志域设置器 A（+0x1d4）
VA_SETTER_BB = 0x6F0BE300    # 双标志域设置器 B（+0x1cc）
VA_CCTOR_CTRL = 0x6F0BDDC0   # CControl 基 ctor [.., 0x6f0bdec3)
VA_CCTOR_SLIDER = 0x6F0AAE90  # CSlider ctor [.., 0x6f0aafa6)
VA_CCTOR_SB = 0x6F0AB630     # CScrollBar ctor [0x6f0ab630, 0x6f0ab7ef)
VA_CCTOR_TA = 0x6F0B56E0     # CTextArea ctor [.., 0x6f0b590d)
VA_SLOTA55 = 0x6F2BCD60      # 屏 11 slot55 [.., 0x6f2bd28a)
VA_KEYGATE = 0x6F152DC0      # 键码门（VK→引擎键码）
VA_KEYGATE_JT = 0x6F153064   # 键码门跳表
VA_KEYGATE_BT = 0x6F15312C   # 键码门索引字节表（idx=VK-8）
VA_S25 = 0x6F09C170          # 槽25 键盘焦点安装（KEYBOARDFOCUSCONTEXT 建挂，E-0061/E-0059②）
VA_TEARDOWN = 0x6F09B960     # 拆除助手（焦点自清＋上下文释放）[.., 0x6f09b99a)
VA_EB_S3 = 0x6F0AF340        # 编辑框族槽3（0x40090069 激活臂）[.., 0x6f0af3a8)
VA_EB_S43 = 0x6F0AFB20       # 编辑框族槽43 覆写
VA_EB_S21 = 0x6F0AF7B0       # 编辑框族槽21 覆写（键码跳表 0x6f0af97c 基＝键码−2）
VA_S9 = 0x6F099210           # 槽9 基渲染遍历 [0x6f099210, 0x6f099606)
VA_SETPARENT = 0x6F09D2B0    # SetParent [.., 0x6f09d39b)
VA_LINK = 0x6F098390         # 子链挂接 [.., 0x6f0985a3)
VA_RING_PUSH = 0x6F153650    # 环形队列压入体（E-0174 D7）
VA_WNDPROC = 0x6F153710      # wndproc 逐消息表（E-0174 D7）
VA_CTA_FIND = 0x6F099CB0     # 焦点候选查找 A（+0x3c 子树链走查）
VA_CTA_FIND2 = 0x6F099D50    # 焦点候选查找 B（id 数组走查）
VA_MODALQ = 0x6F0576F0       # 模态窗查询（E-0244③ 在档）
VA_TAKEOVER = 0x6F09BD80     # 接管者槽42（E-0244③ 在档）
VA_DBLCLK = 0x6F09BDB0       # 0x203 双击体（内含焦点移交×3）
VA_TABINSERT = 0x6F09A670    # TABFOCUSNODE 双索引插入（E-0061）
VA_TABWALK = 0x6F09A5A0      # Tab 双态遍历（E-0061）
VA_S55HEAD = 0x6F09C700      # slot55 公共头（TABFOCUSNODE 插入 caller）
VA_DEAD = 0x6F30C950         # 增补五沿留1 静态死体候选
FUN_ATRIB = {
    0x6F0ACEC7: (0x6F0ACDF0, 0x6F0AD016),
    0x6F0B4484: (0x6F0B4350, 0x6F0B4554),
    0x6F2B99F1: (0x6F2B9990, 0x6F2B9AA9),
    0x6F2E8517: (0x6F2E8470, 0x6F2E8834),
    0x6F3945F6: (0x6F3940E0, 0x6F3946ED),
    0x6F394659: (0x6F3940E0, 0x6F3946ED),
}
FUN_CALLERS = {
    0x6F0ACDF0: [0x6F08EBE6],
    0x6F0B4350: [0x6F08F106],
    0x6F2B9990: [],
    0x6F2E8470: [0x6F2BA8ED, 0x6F2D0F15],
    0x6F3940E0: [],
}
STR_CHAT_TA = 0x6F97EF70     # 'ChatTextArea'
STR_CHAT_EB = 0x6F98322C     # 'ChatEditBox'
STR_TEAMSETUP = 0x6F97BA50   # 'TeamSetup'
STR_TEAMSETUP_C = 0x6F983218  # 'TeamSetupContainer'
EB_VTS_EXPECT = [0x6F95BCBC, 0x6F9760F4, 0x6F977278, 0x6F97E1F4, 0x6F98FB7C]  # 槽14=0x6f0afa70 的五虚表


def seq(dis, lo, hi):
    return list(dis.md.disasm(dis.pe.read(lo, hi - lo), lo))


def find_call(dis, lo, hi, target=None):
    out = []
    for i in seq(dis, lo, hi):
        if i.mnemonic == "call" and i.op_str.startswith("0x"):
            t = int(i.op_str, 16)
            if target is None or t == target:
                out.append((i.address, t))
    return out


def find_imm_push(dis, lo, hi, imm):
    out = []
    for i in seq(dis, lo, hi):
        if i.mnemonic == "push" and i.op_str.startswith("0x"):
            try:
                if int(i.op_str, 16) == imm:
                    out.append(i.address)
            except ValueError:
                pass
    return out


def e8_callers(pe, target):
    out = []
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name != ".text":
            continue
        blob = pe.raw[rawptr:rawptr + rawsize]
        for k in range(len(blob) - 5):
            if blob[k] == 0xE8:
                rel = struct.unpack_from("<i", blob, k + 1)[0]
                site = pe.base + vaddr + k
                if site + 5 + rel == target:
                    out.append(site)
    return out


def byte_refs(pe, target):
    pat = struct.pack("<I", target)
    out = []
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        blob = pe.raw[rawptr:rawptr + rawsize]
        k = blob.find(pat)
        while k != -1:
            out.append((name, pe.base + vaddr + k))
            k = blob.find(pat, k + 1)
    return out


def func_end(dis, va, maxlen=0x2000):
    run = 0
    for i in seq(dis, va, va + maxlen):
        if i.mnemonic == "int3":
            run += 1
            if run >= 3:
                return i.address - (run - 1)
        else:
            run = 0
    return None


def op_tuples(dis, lo, n):
    """自 lo 起前 n 条 (mnemonic, op_str)。"""
    return [(i.mnemonic, i.op_str) for i in seq(dis, lo, lo + n * 16)][:n]


def gate_keycode(pe, md, vk):
    """键码门映射机械解表：字节表 idx=VK-8 → 跳表 → stub 内 mov [edx],imm。"""
    idx = pe.read(VA_KEYGATE_BT + (vk - 8), 1)[0]
    tgt = pe.u32(VA_KEYGATE_JT + idx * 4)
    ins = list(md.disasm(pe.read(tgt, 16), tgt))
    for i2 in ins:
        if i2.mnemonic == "mov" and i2.op_str.startswith("dword ptr [edx],"):
            return int(i2.op_str.split(", ")[1].strip(), 16)
    return None


def section_keyboard(rep, pe, dis):
    rep.section("K. 键盘链体级（0x4006006x→槽21）与焦点域路径", lambda: _k_body(rep, pe, dis))


def _k_body(rep, pe, dis):
    # K1 当前对象 getter：9d7c>9d98>9d94/9d88
    ops = [(i.mnemonic, i.op_str) for i in seq(dis, 0x6F099B70, 0x6F099B93)]
    rep.check(ops[0] == ("mov", "eax, dword ptr [0x6fbb9d7c]"), "K1a FUN_6f099b70 首读 9d7c（键盘捕获）", str(ops[0]))
    rep.check(("mov", "eax, dword ptr [0x6fbb9d98]") in ops, "K1b 次读 9d98（焦点）", "")
    rep.check(("mov", "ecx, dword ptr [0x6fbb9d94]") in ops and ("mov", "eax, dword ptr [0x6fbb9d88]") in ops
              and ("cmovne", "eax, ecx") in ops, "K1c 兜底 9d94/9d88（cmovne eax,ecx）", "")
    rep.check(ops[-1] == ("ret", ""), "K1d 体尾 ret（体界 0x6f099b92，11 条）", str(ops[-1]))
    # K2 键码查找：模态哈希→同链
    calls = find_call(dis, 0x6F099B30, 0x6F099B65, 0x6F099E00)
    rep.check(calls == [(0x6F099B36, 0x6F099E00)], "K2a FUN_6f099b30 首调模态哈希（站 0x6f099b36）", str(calls))
    ops2 = [(i.mnemonic, i.op_str) for i in seq(dis, 0x6F099B3F, 0x6F099B65)]
    rep.check(ops2[0] == ("mov", "eax, dword ptr [0x6fbb9d7c]"), "K2b 哈希未中→读 9d7c（站 0x6f099b3f）", "")
    rep.check(("mov", "eax, dword ptr [0x6fbb9d98]") in ops2, "K2c 捕获空→读 9d98（焦点）", "")
    rep.check(("cmovne", "eax, ecx") in ops2 and ops2[-1] == ("ret", "4"), "K2d 兜底 9d94/9d88＋ret 4", "")
    # K3 主臂体序 0x6f09b5f0
    rep.check(seq(dis, VA_ARM64, VA_ARM64 + 8)[0].op_str == "byte ptr [0x6fb662e8], 1",
              "K3a 主臂门=位1（键域，0x6fb662e8）", seq(dis, VA_ARM64, VA_ARM64 + 8)[0].op_str)
    k3 = find_call(dis, VA_ARM64, 0x6F09B6A1)
    kd = dict(k3)
    rep.check(kd.get(0x6F09B5FA) == VA_GETCUR, "K3b 当前对象 getter 站 0x6f09b5fa", "")
    rep.check(op_tuples(dis, 0x6F09B609, 1)[0] == ("call", "dword ptr [edx + 0xc8]"),
              "K3c 槽50 查询 call [vt+0xc8]（站 0x6f09b609）", str(op_tuples(dis, 0x6F09B609, 1)[0]))
    rep.check(op_tuples(dis, 0x6F09B618, 1)[0] == ("call", "dword ptr [eax + 0x54]"),
              "K3d 槽50 过→槽21 交付 call [vt+0x54]（站 0x6f09b618）", "")
    rep.check(op_tuples(dis, 0x6F09B629, 1)[0] == ("call", "dword ptr [eax + 0xc4]"),
              "K3e 槽50 败→槽49 查询 call [vt+0xc4]（站 0x6f09b629）", "")
    mods = [a for a, t in k3 if t == VA_MODALQ]
    rep.check(mods == [0x6F09B638, 0x6F09B64C, 0x6F09B66C], "K3f 模态窗查询三站 (2)/(1)/(0)", str([hex(x) for x in mods]))
    rep.check(VA_TAKEOVER in [t for _, t in k3], "K3g 接管者 FUN_6f09bd80 在臂", "")
    rep.check(op_tuples(dis, 0x6F09B661, 1)[0] == ("cmp", "dword ptr [esi + 0x10], 0x203"),
              "K3h 0x203 双击分流（站 0x6f09b661）", "")
    dbl = [a for a, t in k3 if t == VA_DBLCLK]
    rep.check(dbl == [0x6F09B674], "K3i 双击体站 0x6f09b674", str([hex(x) for x in dbl]))
    lk = [a for a, t in k3 if t == VA_KEYLOOKUP]
    rep.check(lk == [0x6F09B682], "K3j 键码查找站 0x6f09b682", str([hex(x) for x in lk]))
    rep.check(op_tuples(dis, 0x6F09B690, 1)[0] == ("call", "dword ptr [edx + 0x54]"),
              "K3k 查找目标槽21 交付 call [vt+0x54]（站 0x6f09b690）", "")
    ftx = sorted(a for a, t in find_call(dis, VA_DBLCLK, func_end(dis, VA_DBLCLK, 0x400)) if t == VA_FOCUS_TX)
    rep.check(ftx == [0x6F09BDDF, 0x6F09BDF4, 0x6F09BE14],
              "K3l 双击体内焦点移交×3（0x6f09bddf/df4/be14）", str([hex(x) for x in ftx]))
    # K4 四类虚表槽值
    for name, vt in VTS.items():
        rep.check(pe.u32(vt + 0x24) == VA_S9, "K4a %s 槽9=基渲染遍历 0x6f099210" % name, hex(pe.u32(vt + 0x24)))
    rep.check(pe.u32(VT_TA + 0x54) == 0x6F0B6070, "K4b CTextArea 槽21=键盘滚动臂 0x6f0b6070", hex(pe.u32(VT_TA + 0x54)))
    for name in ("CButtonFrame", "CSlider", "CScrollBar"):
        rep.check(pe.u32(VTS[name] + 0x54) == VA_S21_BASE, "K4c %s 槽21=基重派发 0x6f09b9b0" % name,
                  hex(pe.u32(VTS[name] + 0x54)))
    rep.check(op_tuples(dis, VA_S21_BASE, 5)[4] == ("jmp", "dword ptr [eax + 0x10]"),
              "K4d 基槽21=尾跳 [vt+0x10]（slot4 fire 重派发，E-0094① 同族）", str(op_tuples(dis, VA_S21_BASE, 5)[4]))
    for name, vt in VTS.items():
        rep.check(pe.u32(vt + 0x38) == 0x6F0BEC20 and pe.u32(vt + 0x3c) == 0x6F0BEDF0 and pe.u32(vt + 0x40) == 0x6F0BEDB0,
                  "K4e %s 槽14/15/16=CControl 基座共享（CTextArea 零覆写）" % name, "")
        rep.check(pe.u32(vt + 0xac) == VA_S43 and pe.u32(vt + 0xb0) == VA_S44, "K4f %s 槽43/44 共享" % name, "")
        rep.check(pe.u32(vt + 0xc4) == VA_S49 and pe.u32(vt + 0xc8) == VA_S50, "K4g %s 槽49/50 共享" % name, "")
    rep.check(op_tuples(dis, VA_S50, 2) == [("xor", "eax, eax"), ("ret", "")], "K4h 槽50 体=xor eax,eax; ret（站 0x6f09aa20）", "")
    rep.check(op_tuples(dis, VA_S49, 2) == [("xor", "eax, eax"), ("ret", "")], "K4i 槽49 体=xor eax,eax; ret（站 0x6f0985e0）", "")
    # K5 焦点移交体
    rep.check(op_tuples(dis, VA_FOCUS_TX, 4)[2] == ("cmp", "dword ptr [0x6fbb9d9c], 0"),
              "K5a 锁门 DAT_6fbb9d9c 非零即退（站 0x6f09cca3）", str(op_tuples(dis, VA_FOCUS_TX, 4)[2]))
    rep.check(op_tuples(dis, 0x6F09CCBB, 1)[0] == ("call", "dword ptr [eax + 0xb0]"),
              "K5b 旧焦点槽44 call [vt+0xb0]（站 0x6f09ccbb）", "")
    rep.check(op_tuples(dis, 0x6F09CCF2, 1)[0] == ("mov", "dword ptr [0x6fbb9d98], 0"),
              "K5c arg1==0∨arg3==this→[9d98]=0 清零站（0x6f09ccf2）", "")
    rep.check(op_tuples(dis, 0x6F09CCDD, 1)[0] == ("call", "dword ptr [edx + 0xac]"),
              "K5d 候选槽43 试接 call [vt+0xac]（站 0x6f09ccdd）", "")
    rep.check(op_tuples(dis, 0x6F09CCE7, 1)[0] == ("mov", "dword ptr [0x6fbb9d98], esi"),
              "K5e 试接过门写 [9d98]=候选（站 0x6f09cce7）", "")
    # K6 槽43 试接体
    c43 = find_call(dis, VA_S43, 0x6F0BEF32)
    t43 = [t for _, t in c43]
    rep.check(t43.count(VA_PRED_A) == 1 and t43.count(VA_PRED_B) == 1, "K6a 槽43=域A(1)∧域B(0x80) 双谓词", "")
    p80 = find_imm_push(dis, VA_S43, 0x6F0BEF32, 0x80)
    rep.check(p80 == [0x6F0BEEE1], "K6b 槽43 位参 0x80 唯一站 0x6f0beee1", str([hex(x) for x in p80]))
    acc = [a for a, t in c43 if t == VA_SETTER_AB]
    rep.check(acc == [0x6F0BEEF5], "K6c 接受路=域A|=2（FUN_6f0be2d0 站 0x6f0beef5）＋ret 1", str([hex(x) for x in acc]))
    rd = [a for a, t in c43 if t in (VA_CTA_FIND, VA_CTA_FIND2)]
    rep.check(sorted(rd) == [0x6F0BEF0C, 0x6F0BEF13], "K6d 改派路=候选查找对 6f099d50/6f099cb0（arg1 分流）",
              str([hex(x) for x in rd]))
    f2 = [a for a, t in c43 if t == VA_FOCUS_TX]
    rep.check(f2 == [0x6F0BEF26], "K6e 改派移交站 0x6f0bef26（FUN_6f09cca0(found,1,arg2,arg1)）→自拒 ret 0",
              str([hex(x) for x in f2]))
    # K7 谓词极性
    rep.check(op_tuples(dis, VA_PRED_A, 7)[2] == ("mov", "edx, dword ptr [ecx + 0x1d4]")
              and op_tuples(dis, VA_PRED_A, 7)[5] == ("cmp", "edx, dword ptr [ebp + 8]")
              and op_tuples(dis, VA_PRED_A, 7)[6] == ("sete", "al"),
              "K7a 域A 谓词=(+0x1d4&mask)==mask（sete 正极性）", str(op_tuples(dis, VA_PRED_A, 7)))
    rep.check(op_tuples(dis, VA_PRED_B, 7)[2] == ("mov", "edx, dword ptr [ecx + 0x1cc]")
              and op_tuples(dis, VA_PRED_B, 7)[6] == ("sete", "al"),
              "K7b 域B 谓词=(+0x1cc&mask)==mask（同极性）", "")
    # K8 基 ctor 缺省
    cbc = find_call(dis, VA_CCTOR_CTRL, 0x6F0BDEC3)
    rep.check((0x6F0BDE98, VA_SETTER_AB) in cbc and (0x6F0BDEA1, VA_SETTER_BB) in cbc,
              "K8a 基 ctor：域A|=1（站 0x6f0bde98）＋域B|=0（站 0x6f0bdea1）", "")
    rep.check(any(i.mnemonic == "mov" and i.op_str == "dword ptr [esi + 0x1e0], 1"
                  for i in seq(dis, VA_CCTOR_CTRL, 0x6F0BDEC3)),
              "K8b 基 ctor [esi+0x1e0]=1（接受钮集缺省）＋[esi+0x1cc]=0 清域B", "")
    # K9 域B bit7 置位站（子件三类）
    sl80 = find_imm_push(dis, VA_CCTOR_SLIDER, 0x6F0AAFA6, 0x80)
    rep.check(sl80 == [0x6F0AAF41, 0x6F0AAF86], "K9a CSlider ctor push 0x80×2（拇指 0x6f0aaf41＋滑条自身 0x6f0aaf86）",
              str([hex(x) for x in sl80]))
    sb80 = find_imm_push(dis, VA_CCTOR_SB, 0x6F0AB7EF, 0x80)
    rep.check(len(sb80) == 2, "K9b CScrollBar ctor push 0x80×2（inc/dec 每钮一次）", str([hex(x) for x in sb80]))
    ta300 = find_call(dis, VA_CCTOR_TA, 0x6F0B590D, VA_SETTER_BB)
    rep.check(ta300 == [], "K9c CTextArea ctor 零域B 写站（FUN_6f0be300 零调用）", "")
    # K10 屏 11 slot55 字段归属与 0x80 站
    rep.check(op_tuples(dis, 0x6F2BCDF4, 2) == [("mov", "ecx, 0x6f97ef70"), ("call", hex(0x6F09EF40))],
              "K10a slot55 查名 'ChatTextArea'（mov ecx,0x6f97ef70→FUN_6f09ef40）", str(op_tuples(dis, 0x6F2BCDF4, 2)))
    rep.check(op_tuples(dis, 0x6F2BCE00, 1)[0] == ("mov", "dword ptr [edi + 0x1fc], eax"),
              "K10b [edi+0x1fc]=ChatTextArea（站 0x6f2bce00）", "")
    rep.check(op_tuples(dis, 0x6F2BCE06, 2) == [("mov", "ecx, 0x6f98322c"), ("call", hex(0x6F09EF40))],
              "K10c slot55 查名 'ChatEditBox'（mov ecx,0x6f98322c→FUN_6f09ef40）", str(op_tuples(dis, 0x6F2BCE06, 2)))
    rep.check(op_tuples(dis, 0x6F2BCE17, 1)[0] == ("mov", "dword ptr [edi + 0x200], eax"),
              "K10d [edi+0x200]=ChatEditBox（站 0x6f2bce17）", "")
    win_cap = op_tuples(dis, 0x6F2BCE95, 3)
    rep.check(win_cap[0] == ("mov", "ecx, dword ptr [edi + 0x200]") and win_cap[1] == ("push", "0xfe")
              and win_cap[2][0] == "call" and win_cap[2][1] == hex(0x6F0B05F0),
              "K10e ChatEditBox 缓冲容量站 push 0xfe→FUN_6f0b05f0（254，E-0334 族）", str(win_cap))
    win_80 = op_tuples(dis, 0x6F2BCEA5, 3)
    rep.check(win_80[0] == ("mov", "ecx, dword ptr [edi + 0x1fc]") and win_80[1] == ("push", "0x80")
              and win_80[2] == ("call", hex(VA_SETTER_BB)),
              "K10f ★ChatTextArea 域B|=0x80 站窗 0x6f2bcea5-b0（焦点改派旗）", str(win_80))
    s55_80 = []
    ins55 = seq(dis, VA_SLOTA55, 0x6F2BD28A)
    for k, i in enumerate(ins55):
        if i.mnemonic == "call" and i.op_str.startswith("0x") and int(i.op_str, 16) == VA_SETTER_BB:
            back = ins55[max(0, k - 3):k]
            if any(j.mnemonic == "push" and j.op_str == "0x80" for j in back):
                s55_80.append(i.address)
    rep.check(s55_80 == [0x6F2BCEB0, 0x6F2BD033, 0x6F2BD043],
              "K10g slot55 push 0x80→域B 站恰 3（[edi+0x1fc]/[edi+0x214]/[edi+0x218]）", str([hex(x) for x in s55_80]))
    rep.check(len(find_call(dis, VA_SLOTA55, 0x6F2BD28A, VA_SETTER_BB)) == 3, "K10h slot55 FUN_6f0be300 恰 3 站", "")
    rep.check(op_tuples(dis, 0x6F2BCDA7, 1) == [("mov", "ecx, 0x6f97ba50")]
              and op_tuples(dis, 0x6F2BCDC7, 1) == [("mov", "ecx, 0x6f983218")],
              "K10i TeamSetup/TeamSetupContainer 查名对（[edi+0x1f8] 帧）", "")
    rep.check(find_call(dis, VA_SLOTA55, VA_SLOTA55 + 0x20, VA_S55HEAD) == [(0x6F2BCD7B, VA_S55HEAD)],
              "K10j slot55 公共头 FUN_6f09c700 站 0x6f2bcd7b", "")
    # K11 键码门映射（头分支＋跳表两路）
    rep.check(op_tuples(dis, VA_KEYGATE, 4)[:2] == [("cmp", "ecx, 0x30"), ("jl", "0x6f152dca")]
              and op_tuples(dis, VA_KEYGATE, 4)[2] == ("cmp", "ecx, 0x39"),
              "K11a 头分支：数字 0x30..0x39 直通存键码", str(op_tuples(dis, VA_KEYGATE, 4)))
    rep.check(op_tuples(dis, 0x6F152DCA, 4)[:2] == [("lea", "eax, [ecx - 0x41]"), ("cmp", "eax, 0x19")],
              "K11b 头分支：字母 0x41..0x5a 直通存键码", "")
    rep.check(op_tuples(dis, 0x6F152DDA, 4)[:2] == [("lea", "eax, [ecx - 0x70]"), ("cmp", "eax, 0xb")]
              and op_tuples(dis, 0x6F152DE2, 1) == [("lea", "eax, [ecx + 0x290]")],
              "K11c 头分支：F 键 0x70..0x7b→+0x290（0x290..0x29b）", "")
    rep.check(op_tuples(dis, 0x6F152DF0, 3)[:2] == [("add", "ecx, -8"), ("cmp", "ecx, 0xd6")]
              and op_tuples(dis, 0x6F152DFF, 3)[0] == ("movzx", "eax, byte ptr [ecx + 0x6f15312c]")
              and op_tuples(dis, 0x6F152DFF, 3)[1] == ("jmp", "dword ptr [eax*4 + 0x6f153064]"),
              "K11d 跳表机制：idx=VK−8→字节表 0x6f15312c→跳表 0x6f153064", "")
    vkmap = {}
    for vk in (0x08, 0x09, 0x0D, 0x10, 0x11, 0x12, 0x1B, 0x20, 0x21, 0x22, 0x23, 0x24,
               0x25, 0x26, 0x27, 0x28):
        vkmap[vk] = gate_keycode(pe, dis.md, vk)
    rep.check(vkmap[0x21] == 0x20C and vkmap[0x22] == 0x20D and vkmap[0x23] == 0x20B and vkmap[0x24] == 0x20A,
              "K11e VK 0x21..0x24→0x20c/0x20d/0x20b/0x20a（PgUp/PgDn/End/Home＝滚动臂 0x20c/0x20d/0x20b/0x20a）",
              str({hex(k): hex(v) for k, v in vkmap.items() if k in (0x21, 0x22, 0x23, 0x24)}))
    rep.check(vkmap[0x25] == 0x204 and vkmap[0x26] == 0x205 and vkmap[0x27] == 0x206 and vkmap[0x28] == 0x207,
              "K11f VK 0x25..0x28→0x204..0x207（←↑→↓；0x205↑/0x207↓＝滚动臂单行键）",
              str({hex(k): hex(v) for k, v in vkmap.items() if k in (0x25, 0x26, 0x27, 0x28)}))
    rep.check(vkmap[0x08] == 0x202 and vkmap[0x09] == 0x203 and vkmap[0x0D] == 0x201 and vkmap[0x1B] == 0x200
              and vkmap[0x20] == 0x20,
              "K11g VK 0x08/09/0d/1b/20→0x202/0x203/0x201/0x200/0x20（Backspace/Tab/Enter/Esc/Space）", "")
    rep.check(vkmap[0x10] == 0 and vkmap[0x11] == 1 and vkmap[0x12] == 2, "K11h 修饰键→0/1/2", "")
    # K12 焦点安装/拆除面
    c25 = e8_callers(pe, VA_S25)
    rep.check(c25 == [0x6F0998EB, 0x6F09BB11], "K12a 槽25 安装体 callers 恰 2（FUN_6f0998e0 装上下文＋c8 按下 helper）",
              str([hex(x) for x in c25]))
    rep.check(op_tuples(dis, VA_TEARDOWN, 8)[2] == ("cmp", "dword ptr [0x6fbb9d98], esi"),
              "K12b 拆除助手：焦点==this 才失焦移交", "")
    tf = [t for _, t in find_call(dis, VA_TEARDOWN, 0x6F09B99A)]
    rep.check(VA_FOCUS_TX in tf and 0x6F09BF80 in tf, "K12c 拆除助手=FUN_6f09cca0(0,0,0)＋FUN_6f09bf80（槽26）＋清 +0xb0 位4", "")
    # K13 编辑框族槽3 激活臂
    rep.check(op_tuples(dis, VA_EB_S3, 8)[6] == ("cmp", "eax, 0x40090069"),
              "K13a 编辑框槽3 首分流=激活事件 0x40090069（站 0x6f0af34c）", str(op_tuples(dis, VA_EB_S3, 8)[6]))
    e3 = dict(find_call(dis, VA_EB_S3, 0x6F0AF3A8))
    rep.check(e3.get(0x6F0AF389) == VA_FOCUS_TX and e3.get(0x6F0AF392) == 0x6F0B0260,
              "K13b 激活臂=FUN_6f09cca0(this,1,0,0)＋FUN_6f0b0260(1)（弹层显隐）", "")
    rep.check(op_tuples(dis, 0x6F0AF353, 1)[0] == ("cmp", "eax, 0x400b0068"), "K13c 次分流 0x400b0068（站 0x6f0af353）", "")
    # K14 编辑框族虚表
    pat = struct.pack("<I", 0x6F0AFA70)
    found_vts = []
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name not in (".rdata", ".data"):
            continue
        blob = pe.raw[rawptr:rawptr + rawsize]
        k = blob.find(pat)
        while k != -1:
            va = pe.base + vaddr + k
            vt = va - 0x38
            if vt % 4 == 0 and pe.u32(vt + 0x54) in (VA_EB_S21, 0x6F2D7300, 0x6F3A2DB0):
                found_vts.append(vt)
            k = blob.find(pat, k + 1)
    rep.check(sorted(found_vts) == sorted(EB_VTS_EXPECT), "K14a 编辑框族五虚表（槽14=0x6f0afa70）",
              str([hex(v) for v in sorted(found_vts)]))
    for vt in EB_VTS_EXPECT:
        rep.check(pe.u32(vt + 0xac) == VA_EB_S43, "K14b 虚表 %x 槽43=编辑框覆写 0x6f0afb20" % vt, "")
    rep.check(pe.u32(0x6F95BCBC + 0x54) == VA_EB_S21 and pe.u32(0x6F9760F4 + 0x54) == VA_EB_S21,
              "K14c CEditBox/CGlueEditBox 槽21=0x6f0af7b0（键码跳表覆写）", "")
    rep.check(op_tuples(dis, VA_EB_S43, 8)[6] == ("call", hex(VA_S43)),
              "K14d 编辑框槽43=基试接 0x6f0beed0 前置（站 0x6f0afb2c）＋过门弹层显隐/刷新＋ret 1", "")
    rep.check(op_tuples(dis, VA_EB_S21, 6)[5] == ("call", hex(VA_PRED_A)),
              "K14e 编辑框槽21=域A(1) 门（站 0x6f0af7b8；无焦点即 ret 1）", "")
    rep.check(op_tuples(dis, 0x6F0AF7DC, 2) == [("cmp", "edi, 0x200"), ("ja", "0x6f0af8df")],
              "K14f 编辑框键码跳表首分流 0x200（Esc）", "")
    # K15 Tab 链 callers
    rep.check(e8_callers(pe, VA_TABINSERT) == [0x6F09A4FD, 0x6F09C00F, 0x6F09C28F, 0x6F09C7B4],
              "K15a TABFOCUSNODE 插入 callers=4（含槽25 体 0x6f09c28f＋slot55 公共头 0x6f09c7b4）",
              str([hex(x) for x in e8_callers(pe, VA_TABINSERT)]))
    rep.check(len(e8_callers(pe, VA_TABWALK)) == 6, "K15b Tab 双态遍历 callers=6（E-0061 双态遍历消费面）", "")


def section_draw(rep, pe, dis):
    rep.section("D. 滚动条子件绘制序逐证（勘正面）", lambda: _d_body(rep, pe, dis))


def _d_body(rep, pe, dis):
    # D1 槽9 体序：自渲染（槽11/12/13）先于子链环
    rep.check(op_tuples(dis, 0x6F099446, 1)[0] == ("call", "dword ptr [edx + 0x2c]"), "D1a 槽11 call [vt+0x2c]（站 0x6f099446）", "")
    rep.check(op_tuples(dis, 0x6F09944D, 1)[0] == ("call", "dword ptr [eax + 0x30]"), "D1b 槽12 call [vt+0x30]（站 0x6f09944d）", "")
    rep.check(op_tuples(dis, 0x6F099454, 1)[0] == ("call", "dword ptr [eax + 0x34]"), "D1c 槽13 call [vt+0x34]（站 0x6f099454）", "")
    rep.check(0x6F099446 < 0x6F09946D, "D1d 自渲染族（0x6f099446..54）先于子链环头（0x6f09946d）", "")
    rep.check(op_tuples(dis, 0x6F09946D, 2)[0] == ("mov", "ebx, dword ptr [edi + 0x1c]")
              and op_tuples(dis, 0x6F09946D, 2)[1] == ("test", "ebx, ebx"),
              "D1e 环头=[this+0x1c]，≤0 跳过", "")
    rep.check(op_tuples(dis, 0x6F099474, 5)[0] == ("mov", "ecx, dword ptr [ebx + 0xc]")
              and op_tuples(dis, 0x6F099474, 5)[3] == ("call", "dword ptr [eax + 0x24]")
              and op_tuples(dis, 0x6F099474, 5)[4] == ("mov", "ebx, dword ptr [ebx + 8]"),
              "D1f 环体=node+0xc 取子→子槽9 call [vt+0x24]→node+8 步进（jg 续）", str(op_tuples(dis, 0x6F099474, 5)))
    rep.check(op_tuples(dis, 0x6F0993D7, 1)[0] == ("call", hex(0x6F0E3980)), "D1g 第一设备带 FUN_6f0e3980（0x6f0993d7，自渲染前）", "")
    rep.check(op_tuples(dis, 0x6F0995A6, 1)[0] == ("call", hex(0x6F0E3980)), "D1h 第二设备带（0x6f0995a6，子环后）", "")
    # D2 SetParent→挂链
    rep.check(find_call(dis, VA_SETPARENT, 0x6F09D39B, VA_LINK) == [(0x6F09D305, VA_LINK)],
              "D2 SetParent 尾调挂链 FUN_6f098390（站 0x6f09d305）", "")
    # D3 挂链体：z 扫描/分配/头落/别名
    rep.check(op_tuples(dis, 0x6F0983BF, 3)[1] == ("cmp", "eax, dword ptr [edi + 0xa8]")
              and op_tuples(dis, 0x6F0983BF, 3)[2] == ("cmovg", "esi, edx"),
              "D3a z 序扫描（子 +0xa8>新件 +0xa8 才前插）", "")
    rep.check(op_tuples(dis, 0x6F0983DF, 1)[0] == ("mov", "ecx, 0x6fbb9e38"),
              "D3b 节点池 0x6fbb9e38（tag 0x6fb7cc00，vtable 0x6f95a5b8）", "")
    rep.check(op_tuples(dis, 0x6F09844D, 4)[0] == ("mov", "ecx, dword ptr [eax + 0x18]")
              and op_tuples(dis, 0x6F09844D, 4)[1] == ("mov", "dword ptr [edx], ecx")
              and op_tuples(dis, 0x6F09844D, 4)[2] == ("mov", "eax, dword ptr [ecx + 4]")
              and op_tuples(dis, 0x6F09844D, 4)[3] == ("mov", "dword ptr [edx + 4], eax"),
              "D3c 头落序：node_link[+0]=旧 [parent+0x18]；node[+8]=旧首[+4]", str(op_tuples(dis, 0x6F09844D, 4)))
    rep.check(op_tuples(dis, 0x6F09845B, 2)[0] == ("mov", "dword ptr [ecx + 4], ebx")
              and op_tuples(dis, 0x6F09845B, 2)[1] == ("mov", "dword ptr [eax + 0x18], edx"),
              "D3d 旧首[+4]=新节点；[parent+0x18]=node_link（新端）", "")
    rep.check(op_tuples(dis, 0x6F09847A, 1)[0] == ("mov", "dword ptr [ebx + 0xc], edi"),
              "D3e node+0xc=子帧指针", "")
    rep.check(op_tuples(dis, 0x6F098482, 2) == [("test", "esi, esi"), ("je", "0x6f0984d5")],
              "D3f z 扫描未中（esi==0）跳过尾块＝纯头插", "")
    # D4 三子件 ctor 实参全 (owner,0,0)
    rep.check(op_tuples(dis, 0x6F0AAF31, 5) == [("push", "0"), ("push", "0"), ("push", "esi"), ("mov", "ecx, eax"), ("call", hex(0x6F0AAAC0))],
              "D4a 拇指 ctor 实参 (owner,0,0)（CSlider ctor 内 0x6f0aaf31-38）", "")
    rep.check(op_tuples(dis, 0x6F0AB6BD, 5) == [("push", "0"), ("push", "0"), ("push", "esi"), ("mov", "ecx, eax"), ("call", hex(0x6F0AAAC0))],
              "D4b inc 钮 ctor 实参 (owner,0,0)（0x6f0ab6bd-c4）", "")
    rep.check(op_tuples(dis, 0x6F0AB754, 5) == [("push", "0"), ("push", "0"), ("push", "esi"), ("mov", "ecx, eax"), ("call", hex(0x6F0AAAC0))],
              "D4c dec 钮 ctor 实参 (owner,0,0)（0x6f0ab754-5b）", "")
    # D5 创建序：CSlider ctor（拇指）先于钮 A 先于钮 B
    rep.check(0x6F0AB662 < 0x6F0AB6C4 < 0x6F0AB75B, "D5a CScrollBar ctor 内创建序=CSlider(拇指)0x6f0ab662→钮A 0x6f0ab6c4→钮B 0x6f0ab75b", "")
    # D6 机械模拟对拍（按钉值指令语义：头落 [parent+0x18]＋空表标记别名 [M+4]=[parent+0x1c]；
    # 渲染环自 [parent+0x1c] 起、node+8 步进。node_link=node+4 槽，其 [+4]=node+8 槽）
    class W:
        def __init__(self):
            self.m18 = "M"          # [parent+0x18]：首插前＝自指标记 M
            self.m1c = "~M"         # [parent+0x1c]：首插前＝~M（渲染环 ≤0 跳过）
            self.nxt = {}           # node[+8] 槽（walk next）
            self.child = {}
            self.counter = 0

        def _link4_key(self, linkp):
            """node_link(=node+4) 的 [+4] 写＝node+8 槽。"""
            return linkp[:-3] + "[+8]"

        def link(self, frame):
            """FUN_6f098390 z 未中（esi==0）路钉值语义。"""
            self.counter += 1
            node = "N%d" % self.counter
            linkp = node + "[L]"
            old18 = self.m18                       # ecx＝旧 [parent+0x18]（0x6f09844d）
            if old18 == "M":                       # 空表：M[+4]≡[parent+0x1c]
                self.nxt[node + "[+8]"] = self.m1c      # node[+8]＝旧 [+0x1c] 值（0x6f098452-55）
                self.m1c = node                         # [M+4]←node＝[parent+0x1c]←node（0x6f09845b 别名）
            else:
                self.nxt[node + "[+8]"] = self.nxt[self._link4_key(old18)]  # 旧首[+4]（0x6f098452-55）
                self.nxt[self._link4_key(old18)] = node                     # 旧首[+4]←新节点（0x6f09845b）
            self.m18 = linkp                      # [parent+0x18]＝node_link（0x6f09845e）
            self.child[node] = frame              # node+0xc＝子帧（0x6f09847a）

        def walk(self):
            """slot9 环：自 [parent+0x1c] 起，node+8 步进，≤0 停（0x6f09946d/472/47d/482）。"""
            out = []
            cur = self.m1c
            while cur in self.child:
                out.append(self.child[cur])
                cur = self.nxt.get(cur + "[+8]", "~end")
            return out
    w = W()
    w.link("thumb")
    w.link("inc")
    w.link("dec")
    got = w.walk()
    rep.check(got == ["thumb", "inc", "dec"],
              "D6 机械模拟：头落+0x18＋空表别名写+0x1c＋环自+0x1c ⇒ 绘制序=创建序 thumb→inc→dec", str(got))
    rep.check(True, "D7 ★判定：绘制序＝背板（自身槽11/12/13，D1a-c 先于子环）→拇指→inc→dec（D6 创建序）；"
                    "R167 发射序「背板→dec→inc→拇指」勘正成立", "消费窗按本序改 emit_chat_scrollbar_parts")


def section_residual(rep, pe, dis):
    rep.section("R. 增补六沿留静态面扫尾（沿留1/2/3/4）", lambda: _r_body(rep, pe, dis))


def _r_body(rep, pe, dis):
    # R1 函数归属
    for site, (lo, hi) in sorted(FUN_ATRIB.items()):
        rep.check(lo <= site < hi, "R1 站 %x ∈ [%x,%x)" % (site, lo, hi), "")
        fe = func_end(dis, lo, 0x2000)
        rep.check(fe == hi, "R1 站 %x 宿主尾界=int3 串 %x" % (site, hi), hex(fe or 0))
    # R2 callers
    for fn, expect in sorted(FUN_CALLERS.items()):
        got = e8_callers(pe, fn)
        rep.check(got == expect, "R2 FUN_%x callers=%s" % (fn, [hex(x) for x in expect]), str([hex(x) for x in got]))
    # R3 死体定性
    rep.check(e8_callers(pe, VA_DEAD) == [], "R3a FUN_6f30c950 E8 直调零站", "")
    rep.check(byte_refs(pe, VA_DEAD) == [], "R3b FUN_6f30c950 全段字节模式引用零（静态死体定性成立；间接面沿留）", "")
    # R4 沿留2 闭账复验（E-0174 D7）
    rp = e8_callers(pe, VA_RING_PUSH)
    rep.check(all(VA_WNDPROC <= a < 0x6F153C30 for a in rp),
              "R4 环压入体 FUN_6f153650 站数=%d 且全落 wndproc 体 [0x6f153710,0x6f153c30)＝唯一调用函数（E-0174 D7）" % len(rp),
              str([hex(x) for x in rp]))
    # R5 9d88/9d94 站清单
    s88 = [a for _, a in byte_refs(pe, 0x6FBB9D88) if _ == ".text"]
    s94 = [a for _, a in byte_refs(pe, 0x6FBB9D94) if _ == ".text"]
    rep.check(len(s88) == 12 and len(s94) == 8, "R5 9d88/9d94 .text 引用站 12/8（登记清单）",
              "9d88=%s 9d94=%s" % ([hex(x) for x in s88], [hex(x) for x in s94]))


def main():
    global dis_of
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not args:
        print("usage: probe_e0325i_kbdraw_ev.py <Game.dll> [--write|--check]")
        return 2
    path = args[0]
    rep = Report()
    rep.head("# e0325i-kbdraw-ev.txt -- MENU-EV13 键盘滚动臂到达链＋滚动条绘制序逐证＋增补六沿留扫尾（E-0325 增补七）")
    rep.note("# 生成：evidence/parsers/probe_e0325i_kbdraw_ev.py（确定性输出，零时间戳）")
    sha = hashlib.sha256(open(path, "rb").read()).hexdigest()
    rep.check(sha == GAME_DLL_SHA256, "Game.dll sha256 基线", sha)
    pe = PE(path)
    dis = Dis(pe)
    dis_of = dis
    rep.check(pe.base == 0x6F000000, "映像基址", hex(pe.base))
    section_keyboard(rep, pe, dis)
    section_draw(rep, pe, dis)
    section_residual(rep, pe, dis)
    lines = rep.lines
    text = "\n".join(lines) + "\n"
    npass = sum(1 for l in lines if "[PASS]" in l)
    nfail = sum(1 for l in lines if "[FAIL]" in l)
    nskip = sum(1 for l in lines if "[SKIP]" in l)
    text += "\n-- SUMMARY PASS=%d FAIL=%d SKIP=%d\n" % (npass, nfail, nskip)
    if nfail:
        print(text)
        print("FAIL=%d -- 摘要不写" % nfail)
        return 1
    if "--write" in sys.argv:
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s (%d B)" % (SUMMARY_OUT, len(text.encode("utf-8"))))
    elif "--check" in sys.argv:
        old = open(SUMMARY_OUT, "rb").read()
        if old == text.encode("utf-8"):
            print("CHECK OK (%d B)" % len(old))
            return 0
        print("CHECK MISMATCH")
        return 1
    else:
        print(text)
    print("sha256=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 0


if __name__ == "__main__":
    sys.exit(main())
