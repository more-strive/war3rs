# probe_e0325k_tabchain_popup_ev.py v1 -- 菜单线纯取证（MENU-EV15，E-0325 增补九，2026-12-11）：
#   清账 R177/R179 移交三面（零桥 capstone＋byte-scan＋数据表直读；零 REA job〔调度令〕；零 War3.exe；
#   零运行期探针；零视觉判读；零 crates/ 触碰）：
#   ①面一 A 节：TabFocusNext def 域存储 disp 定谳（R179 沿留3/增补八沿留3「串存储 handler 0x6f074130
#     落点域未展开」）——handler 0x6f074130 跳表分派（token−0x151∈[0,0x8b]→字节表 0x6f0741f0→跳表
#     0x6f0741d8 六臂）：token 0x151 CursorSprite→jmp[0]=0x6f07417d→STRSET 0x6f075c80＝add ecx,0x5c
#     尾调 RCString::assign FUN_6f051310；token 0x17e FrameStyle→jmp[1]→NAMEVAL 0x6f072a10（or [esi+0x90]）；
#     token 0x18d LayerStyle→jmp[2]→NAMEVAL 0x6f072b70（or [ecx+0x58]）；★token 0x1d6 TabFocusNext→
#     jmp[3]=0x6f074193→STRSET 0x6f075ea0＝add ecx,0xa8；token 0x1db ToolTip→jmp[4]→STRSET 0x6f075ee0＝
#     add ecx,0x68；其余 idx5=0x6f0741bc 默认汇合；字节表非零项恰 5＋零项恰 1（0x151）。⇒TabFocusNext
#     def 域存储 disp＝def+0xa8（RCString 槽，空串守卫形）。
#   ②面一 B 节：TabFocusNext 运行期消费站＝frame-apply 主体 FUN_6f092a90 尾段（TabFocusCurrent 臂
#     0x6f092b34 后）：0x6f092b39 lea ecx,[def+0xa8]→FUN_6f0516f0 读串→空串门（空串常量 0x6f950d90，
#     je 0x6f092c2c 跳过）→非空注册段：Storm alloc 0x14 节点（tag 0x6fb7c984）＋[ebx+8]=TabFocusNext
#     目标名（池 tag 0x23b）＋[ebx+0xc]=自身帧名（[帧+0x1c] 经 FUN_6f0516f0，池 tag 0x23c）＋
#     [ebx+0x10]=(def+0x4c≠0?[ebp+0xc]:0)→挂 [ebp+0x10] 链＝★延迟解析注册记录（目标帧名不即时查名）。
#     push 0x23b 全 .text 恰 1 站＝0x6f092bdb；push 0x23c 共 7 站（本站＋屏带 0x6f2a3004/0x6f2a3511/
#     0x6f2a3591/0x6f2a3ba1＋对局带 0x6f396b06/0x6f3c0998＝同池异域）。def 构造清零站 0x6f039e1f
#     （host 0x6f039d40）；导出体 FUN_6f06efe0 两 lea 读站＝FDF 文本回写非行为（增补八既档）。
#   ③面一 C 节：Tab 键 FDF 帧域运行期触发链全链定谳（R179 沿留3「键→环遍历→串解析→FUN_6f09cca0
#     触发点」）——主臂 0x6f09b5f0 的 0x203 分支（站 0x6f09b661 `cmp [事件+0x10],0x203`）＝
#     `xor ecx,ecx; call 0x6f0576f0`（模态窗查询(0)）→`push eax; mov ecx,edi; call 0x6f09bdb0`
#     （0x6f09b674）；FUN_6f09bdb0（★Tab 臂焦点步进体；callers 恰 1）：esi=[0x6fbb9d98] 焦点→零支
#     FUN_6f099a70 环首走查→cca0(查得,1,0,0)；非零→[ebp+8] 分流 FUN_6f099d50/9cb0（无参 thiscall
#     ecx=焦点）→查得→cca0(查得,1,[ebp+8],0)、查得零→cca0(焦点,0,0,0) 清焦→ret 1；体内零查名
#     FUN_6f09ef40/零串读＝环遍历纯链步进、串解析不在即时路（注册记录延迟形，②）。编辑框支：
#     CEditBox 族槽21 覆写 0x6f0af7b0（域A bit0 门→0x6f0b0260(1)）三域分流（<0x200 VK 域跳表
#     0x6f0af97c/0x6f0af96c；==0x200 臂 0x6f0af8b9；>0x200 引擎键码域 0x201..0x20b：idx=键码−0x201，
#     字节表 0x6f0afa08→跳表 0x6f0af9f4）：★键码 0x203（Tab，增补七 K11g）→bt[2]=4→jmp[4]=
#     0x6f0af963 尾段＝xor eax,eax; ret 4（返 0 不处理）；对照 0x201→idx0→0x6f0af946、0x202→idx1→
#     0x6f0af910、0x204/0x206→idx2→0x6f0af92e、0x20a/0x20b→idx3→0x6f0af8f8、0x205/0x207/0x208→idx4。
#     ⇒链闭合：编辑框聚焦按 Tab＝编辑框槽21 返 0→主臂槽50 门败→槽49/模态→0x203 分支→FUN_6f09bdb0
#     →焦点环步进→FUN_6f09cca0（E-0061 移交全模型）。勘正候选＝E-0244 31 行/E-0335 126 行/e0325i K3h
#     「0x203 双击（体 FUN_6f09bdb0）」措辞——0x203=Tab 键码（K11g 机械值）⇒FUN_6f09bdb0＝Tab 臂
#     焦点步进体，非双击（归属窗裁）。
#   ④面二 D 节：屏 3 下拉展开态菜单项点击焦点面定谳（R177 移交「CMenu 槽3 链 FUN_6f09c6f0 焦点效应
#     未取证」）——CGluePopupMenuWar3 槽3 0x6f0b3c40 全事件臂逐钉：0x40090065 选中臂＝内嵌 CMenu
#     [esi+0x1ec] (+0xb0)&3==0 门（展开态）→光标点 FUN_6f0bd460→GetHoverIndex 0x6f0b3240×2→
#     SelectIndex 0x6f0b36e0→CloseMenu 0x6f0b3f80→基类槽3 0x6f09b470＝[this+0x20] 父件 vt+0xc 尾跳
#     （向上转发非焦点站）；0x40090064 标题臂＝门 ==0→CloseMenu＋基类交付／非零（收起态）→OpenMenu
#     0x6f0b4020（GetWidth [内嵌+0xb4]→vt+0x18→[menu+0x20c]=宽→[menu vt+0xd4] 槽53 显）→
#     0x6f0b3dcf＝`push 1; call [vt+0x1c]`（槽7(1)）＋`call 0x6f09c6f0`＝★「激活路」真位（e0108 摘要
#     句精化：宿主＝0x40090064 展开支＋0x4009006a 支，非 0x40090065 选中臂）；FUN_6f09c6f0＝
#     `mov [0x6fbb9d7c],ecx; ret` 单指令路由捕获 setter（E-0244 既档 9d7c 域非焦点）；0x40130064
#     选择改变回环臂＝CloseMenu＋基类交付。槽14 0x6f0b3e60＝双重门（内嵌+0xb0&3）＋标题/箭头两子件
#     （[esi+0x1e4]/[esi+0x1e8] +0xb4 包含）→内嵌+0xb4 包含→GetHoverIndex→SelectIndex→尾 CloseMenu
#     ret 1。CloseMenu 尾段＝[menu vt+0xd0]（槽52 隐，E-0177 极性）＋[vt+0x1c](0)＋尾跳 FUN_6f09dd80
#     （捕获清除族，E-0244 既档）。★焦点站普查定谳：八体（槽3/基槽3/槽14/GetHoverIndex/SelectIndex/
#     CloseMenu/OpenMenu/FUN_6f09c6f0）内 FUN_6f09cca0/[0x6fbb9d98]/vt+0xac/vt+0xb0/FUN_6f099d50/
#     FUN_6f099cb0/FUN_6f09c9f0 站零命中⇒展开态菜单项点击/选中/收起零焦点写（9d98 焦点槽不动）。
#   ⑤面三 E 节：改派路查得帧身份定谳（R177 沿留「焦点落点未建模」）——9cb0/9d50 链循环逐指令钉：
#     9cb0 游标=+4 域直读（[entry+4]→[B+n+8]=帧→步进 n=[B+n+4]→≤0 转第二段 n=[edx+0x10] 绕回端→
#     cmp n,esi 回起点退）；9d50＝+0 域三重解引用视图（[[B+esi]]→+4→步进 [[B+n]]→+4）；9a70＝
#     [edx+0x10] 端起同循环；谓词四站同形 `test byte [帧+0xb0],3; je 即返`。槽43 0x6f0beed0 全体钉：
#     域A(1) 门→域B(0x80) 门→接受路 FUN_6f0be2d0(this,2) ret 1；改派路＝[ebp+8] 分流 9d50/9cb0
#     （无参 thiscall ecx=候选）→查得→`push [ebp+0xc]; push [ebp+8]; push 1; mov ecx,eax;
#     call 0x6f09cca0`（0x6f09bef26＝cca0(查得,1,[ebp+8],[ebp+0xc])）→自拒 ret 0。★定谳＝查得帧＝
#     焦点环链上从起点沿链步进的第一个 (+0xb0)&3==0 帧（Tab 序号环序，绕环一周回起点即弃），
#     非 TabFocusNext 串边即时解析；屏 3 Slider 改派场景（点击→槽43 试接→域B bit7→改派路→查得帧
#     →cca0）＝产品「编辑框失焦方向一致」焦点落点＝环上下一可激活帧。+0xb0&3 读方站普查＝全域 test
#     读形（28 站清单），低两位位级写方＝多域同偏移（沿留）。
# 用法：
#   python -I evidence/parsers/probe_e0325k_tabchain_popup_ev.py <Game.dll> [--write|--check]
#   缺省只打印 PASS/FAIL；--write 全 PASS 时写 evidence/summaries/e0325k-tabchain-popup-ev.txt；
#   --check 与既有摘要逐字节比对。确定性输出（无时间戳）。纯 Game.dll 零 MPQ 档。
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
if HERE not in sys.path:
    sys.path.insert(0, HERE)

from probe_e0325e_chatroom_textarea import Dis, PE, Report  # noqa: E402
from probe_e0325j_refocus_defocus_ev import host_of as host_of_cov  # noqa: E402

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0325k-tabchain-popup-ev.txt"))

# ①handler/STRSET（面一 A）
VA_HANDLER = 0x6F074130
VA_BT = 0x6F0741F0          # token 字节表（0x8b 项，基 token 0x151）
VA_JMP = 0x6F0741D8         # 跳表（6 项）
VA_STRSET_CS = 0x6F075C80   # CursorSprite→def+0x5c
VA_STRSET_NEXT = 0x6F075EA0 # TabFocusNext→def+0xa8
VA_STRSET_TT = 0x6F075EE0   # ToolTip→def+0x68
VA_NAMEVAL_A = 0x6F072A10
VA_NAMEVAL_B = 0x6F072B70
VA_ASSIGN = 0x6F051310      # RCString::assign（E-0061 既档）
# ②apply 带消费（面一 B）
VA_APPLY = 0x6F092A90
VA_APPLY_END = 0x6F092C45
VA_APPLY_NEXT1 = 0x6F092B39
VA_APPLY_NEXT2 = 0x6F092BF5
VA_RCSTR_READ = 0x6F0516F0
VA_STORM_ALLOC = 0x6F120628
VA_STORM_POOL = 0x6F120688
VA_DEF_CLEAR = 0x6F039E1F
VA_DEF_CLEAR_HOST = 0x6F039D40
VA_EXPORT_RD = 0x6F06EFE0
# ③Tab 臂（面一 C）
VA_MAIN_ARM = 0x6F09B5F0
VA_TAB_CMP = 0x6F09B661
VA_TAB_CALL = 0x6F09B674
VA_TABBODY = 0x6F09BDB0
VA_TABBODY_END = 0x6F09BE2A
VA_MODALQ = 0x6F0576F0
VA_FOCUS_TX = 0x6F09CCA0
VA_RINGWALK = 0x6F099A70
VA_EB21 = 0x6F0AF7B0        # CEditBox 族槽21
VA_EB_BT = 0x6F0AFA08       # >0x200 键码字节表（0xb 项，基 0x201）
VA_EB_JMP = 0x6F0AF9F4      # >0x200 跳表
VA_EB_TAIL = 0x6F0AF963     # ret 0 尾段
# ④PopupMenu（面二 D）
VA_POP3 = 0x6F0B3C40
VA_POP3_END = 0x6F0B3DED
VA_POPBASE3 = 0x6F09B470
VA_POP14 = 0x6F0B3E60
VA_HOVER = 0x6F0B3240
VA_SELECT = 0x6F0B36E0
VA_CLOSE = 0x6F0B3F80
VA_OPEN = 0x6F0B4020
VA_CAPSET = 0x6F09C6F0
VA_CAPCLR = 0x6F09DD80
# ⑤改派路（面三 E）
VA_FIND_A = 0x6F099D50
VA_FIND_B = 0x6F099CB0
VA_S43 = 0x6F0BEED0
VA_S43_END = 0x6F0BEF32


def seq(dis, lo, hi):
    return list(dis.md.disasm(dis.pe.read(lo, hi - lo), lo))


def ops_at(dis, va, n):
    return [(i.mnemonic, i.op_str) for i in seq(dis, va, va + n * 16)][:n]


def body_str(dis, va, n):
    out = []
    for i in seq(dis, va, va + n):
        out.append("%08x %s %s" % (i.address, i.mnemonic, i.op_str))
        if i.mnemonic == "int3":
            break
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


def push_imm_stations(pe, imm):
    pat = b"\x68" + struct.pack("<I", imm)
    out = []
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name != ".text":
            continue
        blob = pe.raw[rawptr:rawptr + rawsize]
        k = blob.find(pat)
        while k != -1:
            out.append(pe.base + vaddr + k)
            k = blob.find(pat, k + 1)
    return out


def host_of(pe, dis, site):
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name != ".text":
            continue
        lo_va = pe.base + vaddr
        blob = pe.raw[rawptr:rawptr + rawsize]
        if site < lo_va or site >= lo_va + len(blob):
            continue
        k = site - lo_va
        while k > 0:
            k = blob.rfind(b"\x55\x8b\xec", 0, k)
            if k == -1:
                return None
            try:
                for i in dis.md.disasm(blob[k:k + (site - lo_va - k) + 16], lo_va + k):
                    if i.address > site:
                        return lo_va + k
                    if i.size == 0:
                        break
            except Exception:
                continue
            return None
        return None
    return None


def body_scan_sites(pe, dis, lo, hi, needles):
    """体 [lo,hi) 内命中 needles（函数 VA 集合）的 call 站清单。"""
    out = {}
    for i in seq(dis, lo, hi):
        if i.mnemonic == "call" and i.op_str.startswith("0x"):
            tgt = int(i.op_str, 16)
            if tgt in needles:
                out[i.address] = tgt
    return out


def global_scan_sites(pe, dis, lo, hi, gvars):
    out = []
    for i in seq(dis, lo, hi):
        if "0x6fbb9d98" in i.op_str:
            out.append((i.address, i.mnemonic + " " + i.op_str))
    return out


def section_handler(rep, pe, dis):
    rep.head("\n## A. TabFocusNext def 域存储 disp（handler 0x6f074130 跳表分派）")
    ins = ops_at(dis, VA_HANDLER, 5)
    rep.check(ins[0] == ("push", "ebp") and ins[3] == ("mov", "eax, dword ptr [ebp + 8]")
              and ops_at(dis, VA_HANDLER + 0x32, 3)[0][1] == "eax, [esi - 0x151]",
              "A1 handler 头＋分派基＝lea eax,[esi-0x151]（token 基 0x151）", str(ops_at(dis, VA_HANDLER + 0x32, 2)))
    rep.check(ops_at(dis, VA_HANDLER + 0x38, 3) == [("cmp", "eax, 0x8a"), ("ja", "0x6f0741bc"),
                                                    ("movzx", "eax, byte ptr [eax + 0x6f0741f0]")],
              "A2 范围检查 cmp eax,0x8a＋字节表 0x6f0741f0", "")
    rep.check(ops_at(dis, VA_HANDLER + 0x46, 1) == [("jmp", "dword ptr [eax*4 + 0x6f0741d8]")],
              "A3 跳表 0x6f0741d8（eax*4）", "")
    jmp = [pe.u32(VA_JMP + 4 * k) for k in range(6)]
    rep.check(jmp == [0x6F07417D, 0x6F07419E, 0x6F0741B1, 0x6F074193, 0x6F074188, 0x6F0741BC],
              "A4 跳表六项＝5c80 臂/72a10 臂/72b70 臂/5ea0 臂/5ee0 臂/默认汇合", str([hex(x) for x in jmp]))
    rep.check(ops_at(dis, 0x6F07417D, 2) == [("push", "ecx"), ("mov", "ecx, dword ptr [ebp + 0xc]")]
              and ops_at(dis, 0x6F074181, 1) == [("call", hex(VA_STRSET_CS))],
              "A5 jmp[0] 臂＝call 0x6f075c80（CursorSprite）", "")
    rep.check(ops_at(dis, 0x6F074193, 3)[2] == ("call", hex(VA_STRSET_NEXT)),
              "A6 ★jmp[3] 臂＝call 0x6f075ea0（TabFocusNext）", str(ops_at(dis, 0x6F074193, 3)))
    bt = pe.read(VA_BT, 0x8B)
    pairs = {}
    for k, b in enumerate(bt):
        pairs[0x151 + k] = b
    rep.check(pairs[0x151] == 0 and pairs[0x17E] == 1 and pairs[0x18D] == 2 and pairs[0x1D6] == 3
              and pairs[0x1DB] == 4,
              "A7 ★token→臂映射＝CursorSprite 0x151→0、FrameStyle 0x17e→1、LayerStyle 0x18d→2、"
              "TabFocusNext 0x1d6→3、ToolTip 0x1db→4", "")
    rep.check(sum(1 for v in pairs.values() if v == 5) == 0x8B - 5 and pairs[0x151] == 0,
              "A8 其余 token→idx5＝默认汇合（非零项恰 5＋0x151 零项）",
              "idx5=%d" % sum(1 for v in pairs.values() if v == 5))
    for va, disp, tag, exit_va in ((VA_STRSET_CS, 0x5C, "CursorSprite", 0x6F075C9B),
                                   (VA_STRSET_NEXT, 0xA8, "TabFocusNext", 0x6F075EBE),
                                   (VA_STRSET_TT, 0x68, "ToolTip", 0x6F075EFB)):
        ins3 = ops_at(dis, va + 0x12, 1)
        jmps = [i for i in seq(dis, va, va + 0x20) if i.mnemonic == "jmp"]
        rep.check(ops_at(dis, va, 1)[0][0] == "push" and ops_at(dis, va + 6, 3) == [
            ("test", "eax, eax"), ("je", hex(exit_va)), ("cmp", "byte ptr [eax], 0")]
            and ins3 == [("add", "ecx, 0x%x" % disp)]
            and len(jmps) == 1 and jmps[0].op_str == hex(VA_ASSIGN),
            "A9 STRSET %s＝空串守卫→add ecx,0x%x→尾调 RCString::assign FUN_6f051310（出口 %s）"
            % (hex(va), disp, hex(exit_va)), tag)
    rep.check(ops_at(dis, 0x6F075C70, 1) == [("mov", "dword ptr [ecx + 0xa4], 1")]
              and ops_at(dis, 0x6F075CA0, 1) == [("mov", "dword ptr [ecx + 0xa0], 1")],
              "A10 对照＝TabFocusCurrent/Default 旗写站 0x6f075c70/0x6f075ca0（增补八既档复验）", "")


def section_apply(rep, pe, dis):
    rep.head("\n## B. TabFocusNext 运行期消费站＝frame-apply 尾段注册记录")
    rep.check(ops_at(dis, 0x6F092A9E, 2) == [("cmp", "dword ptr [esi + 0xb4], 0"), ("je", "0x6f092aae")]
              and ops_at(dis, 0x6F092AA9, 1) == [("call", hex(0x6F0998E0))],
              "B1 apply 头 def+0xb4→FUN_6f0998e0（增补八 D2e 复验，站 0x6f092aa9）", "")
    rep.check(ops_at(dis, 0x6F092B30, 3) == [("push", "1"), ("mov", "ecx, edi"), ("call", hex(VA_FOCUS_TX))],
              "B2 TabFocusCurrent 臂＝cca0(帧,1,0,0)（增补八 D2f 复验）", "")
    rep.check(ops_at(dis, VA_APPLY_NEXT1, 2) == [("lea", "ecx, [esi + 0xa8]"), ("call", hex(VA_RCSTR_READ))],
              "B3 ★TabFocusNext 消费入口＝lea ecx,[def+0xa8]→FUN_6f0516f0 读串（0x6f092b39）",
              str(ops_at(dis, VA_APPLY_NEXT1, 2)))
    rep.check(ops_at(dis, 0x6F092B44, 4) == [("test", "eax, eax"), ("mov", "ecx, 0x6f950d90"),
                                             ("cmovne", "ecx, eax"), ("cmp", "byte ptr [ecx], 0")]
              and ops_at(dis, 0x6F092B51, 1) == [("je", "0x6f092c2c")],
              "B4 空串门＝空串常量 0x6f950d90＋je 0x6f092c2c 跳过注册段", "")
    rep.check(ops_at(dis, 0x6F092B57, 3) == [("push", "8"), ("push", "-2"), ("push", "0x6fb7c984")]
              and ops_at(dis, 0x6F092B62, 1) == [("call", hex(VA_STORM_ALLOC))],
              "B5 注册节点＝Storm alloc 0x14（tag 0x6fb7c984）", "")
    rep.check(ops_at(dis, 0x6F092BD0, 3) == [("lea", "ecx, [esi + 0x1c]"),
                                             ("mov", "dword ptr [eax + 4], edx"),
                                             ("call", hex(VA_RCSTR_READ))],
              "B6 自身帧名＝[帧+0x1c] 经 FUN_6f0516f0（E-0083 帧名域，站 0x6f092bd6）", "")
    rep.check(ops_at(dis, 0x6F092BDB, 3) == [("push", "0x23b"), ("test", "eax, eax"),
                                             ("mov", "edx, 0x6f950d90")]
              and ops_at(dis, 0x6F092BF0, 1) == [("call", hex(VA_STORM_POOL))]
              and ops_at(dis, VA_APPLY_NEXT2, 2) == [("lea", "ecx, [esi + 0xa8]"),
                                                     ("mov", "dword ptr [ebx + 8], eax")],
              "B7 ★节点+8＝TabFocusNext 目标名（池 tag 0x23b；0x6f092bf5 二读 def+0xa8）", "")
    rep.check(ops_at(dis, 0x6F092BFE, 2) == [("call", hex(VA_RCSTR_READ)),
                                             ("push", "0x23c")]
              and ops_at(dis, 0x6F092C1D, 1) == [("mov", "dword ptr [ebx + 0xc], eax")],
              "B8 ★节点+0xc＝自身帧名拷贝（池 tag 0x23c）", "")
    rep.check(ops_at(dis, 0x6F092C20, 4) == [("xor", "eax, eax"), ("cmp", "dword ptr [esi + 0x4c], eax"),
                                             ("cmovne", "eax, dword ptr [ebp + 0xc]"),
                                             ("mov", "dword ptr [ebx + 0x10], eax")],
              "B9 ★节点+0x10＝(def+0x4c≠0?[ebp+0xc]:0)", "")
    t23b = push_imm_stations(pe, 0x23B)
    t23c = push_imm_stations(pe, 0x23C)
    rep.check(t23b == [0x6F092BDB], "B10 push 0x23b 全 .text 恰 1 站", str([hex(x) for x in t23b]))
    rep.check(t23c == [0x6F092C03, 0x6F2A3004, 0x6F2A3511, 0x6F2A3591, 0x6F2A3BA1, 0x6F396B06, 0x6F3C0998],
              "B11 push 0x23c 恰 7 站（本站＋屏带 4＋对局带 2＝同池异域）", str([hex(x) for x in t23c]))
    rep.check(ops_at(dis, VA_DEF_CLEAR, 1) == [("mov", "dword ptr [esi + 0xa8], 0")]
              and host_of_cov(pe, dis, VA_DEF_CLEAR) == VA_DEF_CLEAR_HOST,
              "B12 def 构造清零站 0x6f039e1f（host 0x6f039d40）", "")
    leas = [i.address for i in seq(dis, VA_EXPORT_RD, VA_EXPORT_RD + 0x2000)
            if i.mnemonic == "lea" and "+ 0xa8]" in i.op_str]
    rep.check(0x6F06F10E in leas and 0x6F06F125 in leas,
              "B13 导出体 FUN_6f06efe0 两 lea 读站（FDF 文本回写非行为，增补八既档）",
              str([hex(x) for x in leas]))


def section_tabarm(rep, pe, dis):
    rep.head("\n## C. Tab 键运行期触发链（主臂 0x203 分支→FUN_6f09bdb0→cca0）")
    rep.check(ops_at(dis, VA_TAB_CMP, 2) == [("cmp", "dword ptr [esi + 0x10], 0x203"),
                                             ("jne", "0x6f09b67d")],
              "C1 ★主臂 0x203 分支＝cmp [事件+0x10],0x203（站 0x6f09b661；K3h 站址复验）", "")
    rep.check(ops_at(dis, 0x6F09B66A, 4) == [("xor", "ecx, ecx"), ("call", hex(VA_MODALQ)),
                                             ("push", "eax"), ("mov", "ecx, edi")]
              and ops_at(dis, VA_TAB_CALL, 1) == [("call", hex(VA_TABBODY))],
              "C2 ★0x203 支＝模态窗查询 FUN_6f0576f0(0)→push eax→call FUN_6f09bdb0（0x6f09b674）", "")
    ca = e8_callers(pe, VA_TABBODY)
    rep.check(ca == [VA_TAB_CALL, 0x6F09B737],
              "C3 FUN_6f09bdb0 callers 恰 2＝0x6f09b674（主臂 0x203 支）＋0x6f09b737（0x6f09b717 臂体同形 "
              "0x203 支＝模态查询(0)→push eax→call；增补七既档 0x6f09b6b6/e5/717 三臂域）",
              str([hex(x) for x in ca]))
    rep.check(ops_at(dis, 0x6F09B724, 4) == [("cmp", "dword ptr [esi + 0x10], 0x203"),
                                             ("jne", "0x6f09b744"), ("xor", "ecx, ecx"),
                                             ("call", hex(VA_MODALQ))]
              and ops_at(dis, 0x6F09B737, 1) == [("call", hex(VA_TABBODY))],
              "C3b 第二 caller 语境同形＝cmp [事件+0x10],0x203→模态(0)→push eax→call FUN_6f09bdb0", "")
    rep.check(ops_at(dis, VA_TABBODY + 4, 3) == [("mov", "esi, dword ptr [0x6fbb9d98]"),
                                                 ("test", "esi, esi"), ("je", "0x6f09be03")],
              "C4 Tab 臂头＝esi=[9d98] 焦点；零→0x6f09be03 环首走查支（增补八 A6a 复验）", "")
    rep.check(ops_at(dis, 0x6F09BDBE, 4) == [("cmp", "dword ptr [ebp + 8], 0"), ("mov", "ecx, esi"),
                                             ("je", "0x6f09bdcd"), ("call", hex(VA_FIND_A))]
              and ops_at(dis, 0x6F09BDCD, 1) == [("call", hex(VA_FIND_B))],
              "C5 ★[ebp+8] 分流 FUN_6f099d50/9cb0＝无参 thiscall（ecx=焦点，零 push）", "")
    rep.check(ops_at(dis, 0x6F09BDD2, 5) == [("push", "0"), ("test", "eax, eax"), ("je", "0x6f09bdee"),
                                             ("push", "dword ptr [ebp + 8]"), ("mov", "ecx, eax")],
              "C6 查得→cca0(查得,1,[ebp+8],0)（0x6f09bddf；增补八 A6c 复验）", "")
    rep.check(ops_at(dis, 0x6F09BDEE, 3) == [("push", "0"), ("push", "0"), ("mov", "ecx, esi")]
              and ops_at(dis, 0x6F09BDF4, 1) == [("call", hex(VA_FOCUS_TX))],
              "C7 查得零→cca0(焦点,0,0,0) 清焦（0x6f09bdf4）", "")
    rep.check(ops_at(dis, 0x6F09BE03, 1)[0][1] == hex(VA_RINGWALK)
              and ops_at(dis, 0x6F09BE0C, 3) == [("push", "0"), ("push", "0"), ("push", "1")],
              "C8 焦点零支＝FUN_6f099a70→cca0(查得,1,0,0)（0x6f09be14）", "")
    calls_in = body_scan_sites(pe, dis, VA_TABBODY, VA_TABBODY_END, {0x6F09EF40, VA_RCSTR_READ})
    rep.check(len(calls_in) == 0,
              "C9 ★Tab 臂体内零查名 FUN_6f09ef40/零串读 FUN_6f0516f0＝环遍历纯链步进、串解析不在即时路",
              str({hex(k): hex(v) for k, v in calls_in.items()}))
    ins = ops_at(dis, VA_EB21 + 0x2C, 4)
    rep.check(ops_at(dis, VA_EB21 + 0x24, 1) == [("mov", "edi, dword ptr [ebx + 0x10]")]
              and ins == [("cmp", "edi, 0x200"), ("ja", "0x6f0af8df"), ("je", "0x6f0af8b9"),
                          ("lea", "eax, [edi - 2]")],
              "C10 编辑框槽21＝键码 [事件+0x10] 三域分流（<0x200 VK 域/==0x200 臂 0x6f0af8b9/"
              ">0x200 臂 0x6f0af8df）", str(ins))
    rep.check(ops_at(dis, 0x6F0AF8DF, 4) == [("add", "edi, 0xfffffdff"), ("cmp", "edi, 0xa"),
                                             ("ja", "0x6f0af963"), ("movzx", "eax, byte ptr [edi + 0x6f0afa08]")]
              and ops_at(dis, 0x6F0AF8F1, 1) == [("jmp", "dword ptr [eax*4 + 0x6f0af9f4]")],
              "C11 >0x200 引擎键码域＝idx=键码−0x201（0x201..0x20b）→字节表 0x6f0afa08→跳表 0x6f0af9f4", "")
    ebt = list(pe.read(VA_EB_BT, 0xB))
    ejmp = [pe.u32(VA_EB_JMP + 4 * k) for k in range(5)]
    rep.check(ejmp == [0x6F0AF946, 0x6F0AF910, 0x6F0AF92E, 0x6F0AF8F8, 0x6F0AF963],
              "C12 >0x200 跳表五臂＝0x6f0af946/910/92e/8f8/963", str([hex(x) for x in ejmp]))
    rep.check(ebt == [0, 1, 4, 2, 4, 2, 4, 4, 1, 3, 3],
              "C13 ★键码→臂映射＝0x201→0(946)/0x202→1(910)/★0x203(Tab)→4(963 尾段)/0x204→2/"
              "0x205→4/0x206→2/0x207→4/0x208→4/0x209→1/0x20a→3/0x20b→3", str(ebt))
    rep.check(ops_at(dis, VA_EB_TAIL, 3) == [("pop", "edi"), ("pop", "ebx"), ("xor", "eax, eax")]
              and ops_at(dis, VA_EB_TAIL + 6, 1) == [("ret", "4")],
              "C14 ★Tab 臂＝0x6f0af963 尾段＝xor eax,eax; ret 4（返 0 不处理）", "")
    rep.check(ops_at(dis, VA_EB21 + 4, 2) == [("push", "1"), ("mov", "esi, ecx")]
              and ops_at(dis, VA_EB21 + 8, 1) == [("call", hex(0x6F0BE360))],
              "C15 编辑框槽21 头＝域A(1) 门 FUN_6f0be360（增补七 K14b 既档复验）", "")


def section_popup(rep, pe, dis):
    rep.head("\n## D. 屏 3 下拉展开态菜单项点击焦点面（PopupMenu 槽3/槽14 八体）")
    rep.check(ops_at(dis, VA_POP3 + 0x2A, 2) == [("cmp", "eax, 0x40090066"), ("ja", "0x6f0b3d9d")],
              "D1 槽3 事件分流首站＝cmp [事件+8],0x40090066", str(ops_at(dis, VA_POP3 + 0x2A, 2)))
    rep.check(ops_at(dis, 0x6F0B3C8D, 3) == [("mov", "ecx, dword ptr [esi + 0x1ec]"),
                                             ("test", "byte ptr [ecx + 0xb0], 3"), ("jne", "0x6f0b3ced")],
              "D2 ★0x40090065 选中臂门＝内嵌 CMenu [esi+0x1ec] (+0xb0)&3==0（展开态）", "")
    sel_seq = ops_at(dis, 0x6F0B3CAF, 6)
    rep.check(sel_seq == [("mov", "ecx, dword ptr [esi + 0x1ec]"), ("call", hex(VA_HOVER)),
                          ("cmp", "eax, -1"), ("je", "0x6f0b3ced"),
                          ("mov", "ecx, dword ptr [esi + 0x1ec]"), ("call", hex(VA_HOVER))]
              and ops_at(dis, 0x6F0B3CD1, 1) == [("call", hex(VA_SELECT))],
              "D3 选中臂＝GetHoverIndex 0x6f0b3240×2（−1 早退门）→SelectIndex 0x6f0b36e0（0x6f09b3cd1）",
              str(sel_seq))
    rep.check(ops_at(dis, 0x6F0B3CD6, 3) == [("mov", "ecx, esi"), ("call", hex(VA_CLOSE)),
                                             ("push", "edi")]
              and ops_at(dis, 0x6F0B3DE0, 1) == [("call", hex(VA_POPBASE3))],
              "D4 选中臂尾＝CloseMenu→基类槽3 0x6f09b470(事件) 交付", "")
    rep.check(ops_at(dis, VA_POPBASE3 + 3, 3) == [("mov", "ecx, dword ptr [ecx + 0x20]"),
                                                  ("test", "ecx, ecx"), ("je", "0x6f09b480")]
              and ops_at(dis, VA_POPBASE3 + 0xD, 1) == [("jmp", "dword ptr [eax + 0xc]")],
              "D5 ★基类槽3＝[this+0x20] 父件 vt+0xc 尾跳＝向上转发（非焦点站）", "")
    rep.check(ops_at(dis, 0x6F0B3D51, 3) == [("mov", "eax, dword ptr [esi + 0x1ec]"),
                                             ("test", "byte ptr [eax + 0xb0], 3"), ("je", "0x6f0b3d3c")]
              and ops_at(dis, 0x6F0B3D60, 1) == [("call", hex(VA_OPEN))],
              "D6 ★0x40090064 标题臂＝门 ==0→CloseMenu／非零（收起态）→OpenMenu 0x6f0b4020", "")
    rep.check(ops_at(dis, 0x6F0B3DCF, 3) == [("mov", "eax, dword ptr [esi]"), ("push", "1"),
                                             ("call", "dword ptr [eax + 0x1c]")]
              and ops_at(dis, 0x6F0B3DD8, 1) == [("call", hex(VA_CAPSET))],
              "D7 ★「激活路」真位＝0x6f0b3dcf：槽7(1) call [vt+0x1c]＋FUN_6f09c6f0"
              "（宿主＝0x40090064 展开支＋0x4009006a 支；e0108 摘要句精化）", "")
    rep.check(ops_at(dis, VA_CAPSET, 1) == [("mov", "dword ptr [0x6fbb9d7c], ecx")]
              and ops_at(dis, VA_CAPSET + 6, 1) == [("ret", "")],
              "D8 ★FUN_6f09c6f0＝mov [0x6fbb9d7c],ecx; ret＝路由捕获单写（9d7c 域非焦点，E-0244 既档）", "")
    rep.check(ops_at(dis, VA_OPEN + 0x13, 2) == [("mov", "eax, dword ptr [eax + 0x18]"), ("call", "eax")]
              and ops_at(dis, VA_OPEN + 0x26, 2) == [("mov", "eax, dword ptr [ecx]"),
                                                     ("movss", "dword ptr [ecx + 0x20c], xmm0")]
              and ops_at(dis, VA_OPEN + 0x30, 1) == [("call", "dword ptr [eax + 0xd4]")],
              "D9 OpenMenu＝GetWidth（[内嵌+0xb4]→vt+0x18）→[menu+0x20c]=宽→[menu vt+0xd4] 槽53 显"
              "（零焦点站；E-0177 极性）", "")
    rep.check(ops_at(dis, 0x6F0B3FF9, 4) == [("mov", "ecx, dword ptr [esi + 0x1ec]"),
                                             ("mov", "eax, dword ptr [ecx]"),
                                             ("call", "dword ptr [eax + 0xd0]"),
                                             ("mov", "eax, dword ptr [esi]")]
              and ops_at(dis, 0x6F0B4013, 1) == [("jmp", hex(VA_CAPCLR))],
              "D10 CloseMenu 尾＝[menu vt+0xd0] 槽52 隐＋[vt+0x1c](0)＋尾跳 FUN_6f09dd80 捕获清除"
              "（零焦点站）", "")
    rep.check(ops_at(dis, 0x6F0B3E89, 2) == [("test", "byte ptr [eax + 0xb0], 3"), ("jne", "0x6f0b3ec4")]
              and ops_at(dis, 0x6F0B3E92, 1) == [("mov", "ecx, dword ptr [esi + 0x1e4]")]
              and ops_at(dis, 0x6F0B3EAB, 1) == [("mov", "ecx, dword ptr [esi + 0x1e8]")],
              "D11 ★槽14＝双重门＋标题/箭头两子件 [esi+0x1e4]/[esi+0x1e8]", "")
    rep.check(ops_at(dis, 0x6F0B3EE6, 3)[1] == ("call", hex(VA_HOVER))
              and ops_at(dis, 0x6F0B3F07, 2) == [("push", "eax"), ("call", hex(VA_SELECT))]
              and ops_at(dis, 0x6F0B3F0D, 2) == [("mov", "ecx, esi"), ("call", hex(VA_CLOSE))],
              "D12 槽14＝GetHoverIndex→SelectIndex→尾 CloseMenu ret 1（命中即吃）", "")
    needle = {VA_FOCUS_TX, VA_FIND_A, VA_FIND_B, 0x6F09C9F0}
    scan = {}
    for lo, hi, tag in ((VA_POP3, VA_POP3_END, "slot3"), (VA_POPBASE3, VA_POPBASE3 + 0x1A, "base3"),
                        (VA_POP14, VA_POP14 + 0xC0, "slot14"), (VA_HOVER, VA_HOVER + 0x64, "hover"),
                        (VA_SELECT, VA_SELECT + 0x3D, "select"), (VA_CLOSE, VA_CLOSE + 0x98, "close"),
                        (VA_OPEN, VA_OPEN + 0x3B, "open"), (VA_CAPSET, VA_CAPSET + 7, "capset")):
        hit = body_scan_sites(pe, dis, lo, hi, needle)
        ghit = global_scan_sites(pe, dis, lo, hi, None)
        scan[tag] = (hit, ghit)
    clean = all(not h and not g for h, g in scan.values())
    rep.check(clean,
              "D13 ★焦点站普查＝八体内 FUN_6f09cca0/9d50/9cb0/FUN_6f09c9f0/[0x6fbb9d98] 零命中"
              "⇒展开态菜单项点击/选中/收起零焦点写", str({k: ([hex(a) for a in h], g) for k, (h, g) in scan.items()}))
    vts = []
    for i in seq(dis, VA_CLOSE, VA_CLOSE + 0x98):
        if i.mnemonic == "call" and "[eax + 0x" in i.op_str:
            vts.append((i.address, i.op_str))
    rep.check(not any("+ 0xac]" in o or "+ 0xb0]" in o for _, o in vts),
              "D14 CloseMenu 虚调清单零槽43/44（vt+0xac/0xb0）＝零试接零失焦", str([(hex(a), o) for a, o in vts]))


def section_find(rep, pe, dis):
    rep.head("\n## E. 改派路查得帧身份（9cb0/9d50 链循环＋槽43 全体）")
    rep.check(ops_at(dis, VA_FIND_B + 0x44, 3) == [("mov", "ecx, dword ptr [ecx + 4]"),
                                                   ("test", "ecx, ecx"), ("jle", "0x6f099d19")],
              "E1 ★9cb0 游标起步＝[entry+4]（+4 域直读视图；≤0→第二段）", "")
    rep.check(ops_at(dis, 0x6F099D00, 3) == [("mov", "eax, dword ptr [ecx + 8]"),
                                             ("test", "byte ptr [eax + 0xb0], 3"), ("je", "0x6f099d3f")],
              "E2 9cb0 循环体＝帧=[游标+8]→谓词 (+0xb0)&3==0 首中即返（增补八 A4a 复验）", "")
    rep.check(ops_at(dis, 0x6F099D0C, 3) == [("mov", "eax, dword ptr [edx + 8]"),
                                             ("mov", "ecx, dword ptr [eax + ecx + 4]"),
                                             ("test", "ecx, ecx")],
              "E3 9cb0 步进＝n=[B+n+4]（B=[edx+8] 槽基；≤0→第二段）", "")
    rep.check(ops_at(dis, 0x6F099D19, 3) == [("mov", "ecx, dword ptr [edx + 0x10]"),
                                             ("test", "ecx, ecx"), ("jle", "0x6f099d3d")]
              and ops_at(dis, 0x6F099D20, 2) == [("cmp", "ecx, esi"), ("je", "0x6f099d3d")],
              "E4 ★9cb0 第二段＝n=[edx+0x10] 绕回端；终止 cmp n,esi 回起点退（增补八 A4c/d 复验）", "")
    rep.check(ops_at(dis, 0x6F099D94, 3) == [("mov", "eax, dword ptr [eax]"),
                                             ("mov", "eax, dword ptr [eax]"),
                                             ("mov", "ecx, dword ptr [eax + 4]")],
              "E5 ★9d50 链视图＝+0 域三重解引用（[[B+esi]]→+4）≠9cb0 直读＝两索引视图", "")
    rep.check(ops_at(dis, 0x6F099DAC, 4) == [("mov", "eax, dword ptr [edx + 8]"),
                                             ("mov", "eax, dword ptr [eax + ecx]"),
                                             ("mov", "eax, dword ptr [eax]"),
                                             ("mov", "ecx, dword ptr [eax + 4]")],
              "E6 9d50 步进＝[[B+n]]→+4（解引链）", "")
    rep.check(ops_at(dis, 0x6F099A8B, 3) == [("mov", "ecx, dword ptr [eax + 0x10]"),
                                             ("test", "ecx, ecx"), ("jle", "0x6f099ab3")],
              "E7 ★9a70 环首走查＝从 [edx+0x10] 端起同循环（增补八 A7a 复验）", "")
    rep.check(ops_at(dis, 0x6F0BEED4, 3) == [("push", "1"), ("mov", "esi, ecx"), ("call", hex(0x6F0BE360))]
              and ops_at(dis, 0x6F0BEEE1, 3) == [("push", "0x80"), ("mov", "ecx, esi"),
                                                 ("call", hex(0x6F0BE380))]
              and ops_at(dis, 0x6F0BEEF1, 2) == [("push", "2"), ("mov", "ecx, esi")]
              and ops_at(dis, 0x6F0BEEF5, 1) == [("call", hex(0x6F0BE2D0))],
              "E8 ★槽43 门序＝域A(1)→域B(0x80)→接受路 FUN_6f0be2d0(this,2)（K6d 复验）", "")
    rep.check(ops_at(dis, 0x6F0BEF04, 4) == [("cmp", "dword ptr [ebp + 8], 0"), ("mov", "ecx, esi"),
                                             ("je", "0x6f0bef13"), ("call", hex(VA_FIND_A))]
              and ops_at(dis, 0x6F0BEF13, 1) == [("call", hex(VA_FIND_B))],
              "E9 ★槽43 改派路＝[ebp+8] 分流 9d50/9cb0（无参 thiscall ecx=候选）", "")
    rep.check(ops_at(dis, 0x6F0BEF1C, 3) == [("push", "dword ptr [ebp + 0xc]"), ("mov", "ecx, eax"),
                                             ("push", "dword ptr [ebp + 8]")]
              and ops_at(dis, 0x6F0BEF24, 2) == [("push", "1"), ("call", hex(VA_FOCUS_TX))]
              and ops_at(dis, 0x6F0BEF2B, 1) == [("xor", "eax, eax")]
              and ops_at(dis, 0x6F0BEF2F, 1) == [("ret", "8")],
              "E10 ★槽43 查得→cca0(查得,1,[ebp+8],[ebp+0xc])（0x6f0bef26）→自拒 ret 0（ret 8 双栈参）", "")
    rep.check(body_scan_sites(pe, dis, VA_S43, VA_S43_END, {0x6F09EF40, VA_RCSTR_READ}) == {},
              "E11 槽43 体内零查名零串读＝改派路亦纯链步进", "")


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not args:
        print("usage: probe_e0325k_tabchain_popup_ev.py <Game.dll> [--write|--check]")
        return 2
    path = args[0]
    rep = Report()
    rep.head("# e0325k-tabchain-popup-ev.txt -- MENU-EV15 Tab 键 FDF 域触发链＋屏 3 下拉点击焦点面＋"
             "改派路查得帧身份（E-0325 增补九）")
    rep.note("# 生成：evidence/parsers/probe_e0325k_tabchain_popup_ev.py（确定性输出，零时间戳；"
             "纯 Game.dll 零 MPQ 档）")
    sha = hashlib.sha256(open(path, "rb").read()).hexdigest()
    rep.check(sha == GAME_DLL_SHA256, "Game.dll sha256 基线", sha)
    pe = PE(path)
    dis = Dis(pe)
    rep.check(pe.base == 0x6F000000, "映像基址", hex(pe.base))
    rep.section("A. TabFocusNext def 域存储 disp", lambda: section_handler(rep, pe, dis))
    rep.section("B. TabFocusNext 运行期消费站", lambda: section_apply(rep, pe, dis))
    rep.section("C. Tab 键运行期触发链", lambda: section_tabarm(rep, pe, dis))
    rep.section("D. PopupMenu 展开态点击焦点面", lambda: section_popup(rep, pe, dis))
    rep.section("E. 改派路查得帧身份", lambda: section_find(rep, pe, dis))
    rep.note("定谳（面一）：TabFocusNext def 域存储 disp＝def+0xa8（RCString 槽；STRSET 0x6f075ea0="
             "add ecx,0xa8 尾调 FUN_6f051310；token 跳表 0x6f0741d8[3] 臂 0x6f074193；同 handler 族="
             "CursorSprite def+0x5c/ToolTip def+0x68）。运行期消费＝frame-apply 尾段注册记录"
             "（FUN_6f092a90@0x6f092b39：0x14B 节点{+8=TabFocusNext 目标名 tag 0x23b, +0xc=自身帧名"
             " [帧+0x1c] tag 0x23c, +0x10=def+0x4c≠0?arg3:0}→挂 [ebp+0x10] 链＝延迟解析形）。"
             "Tab 键触发链闭合＝VK_TAB→键码门 0x203（K11g）→主臂 0x203 分支（0x6f09b661）→模态窗查询(0)"
             "→FUN_6f09bdb0（Tab 臂焦点步进体，callers 恰 2＝主臂 0x6f09b674＋0x6f09b717 臂体同形 0x203 支 0x6f09b737）→焦点环步进（9d50/9cb0/9a70）→FUN_6f09cca0；"
             "编辑框支＝槽21 0x6f0af7b0 对键码 0x203 走尾段 ret 0（不处理）→落主臂；即时路零串读"
             "（C9）＝串解析不在 Tab 即时路。勘正候选＝E-0244/E-0335/e0325i K3h「0x203 双击（体 "
             "FUN_6f09bdb0）」措辞——0x203=Tab 键码⇒FUN_6f09bdb0＝Tab 臂（归属窗裁）。")
    rep.note("定谳（面二）：CGluePopupMenuWar3 槽3 全臂零焦点站（D13 八体普查零命中）——展开态菜单项"
             "点击/选中/收起零焦点写（9d98 焦点槽不动）；「激活路」槽7(1)＋FUN_6f09c6f0＝路由捕获"
             "（9d7c 单写）非焦点域；基类槽3＝父件转发；展开/收起＝OpenMenu 槽53 显/CloseMenu 槽52 隐"
             "＋FUN_6f09dd80 捕获清除。R177 移交「CMenu 槽3 链 FUN_6f09c6f0 焦点效应」定谳＝零焦点效应；"
             "产品承载＝展开态点击零焦点写＋捕获/激活通知非焦点域对合。")
    rep.note("定谳（面三）：查得帧＝焦点环链上从起点沿链步进的第一个 (+0xb0)&3==0 帧（Tab 序号环序；"
             "9cb0=+4 域直读视图/9d50=+0 域三重解引用视图/9a70=[edx+0x10] 绕回端起；绕环一周回起点即弃"
             " ret 0），非 TabFocusNext 串边即时解析。槽43 改派路查得→cca0(查得,1,[ebp+8],[ebp+0xc])；"
             "屏 3 Slider 场景（点击→槽43 试接→域B bit7→改派路→查得帧→cca0）＝产品「编辑框失焦方向一致」"
             "的焦点落点＝环上下一可激活帧。+0xb0&3 读方站全域 test 读形；低两位位级写方＝多域同偏移"
             "（菜单帧域写方=渲染/装配域 0x6f099210/0x6f09d3d0 系；位级归属沿留）。")
    rep.note("沿留：TabFocusNext 注册记录链（arg4）的消费者与「名串→环边/TABFOCUSNODE」运行期解析站"
             "（屏带/装配带域）；+0xb0 低两位位级写方归属；0x23c 同池屏带/对局带 6 站域归属。")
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
