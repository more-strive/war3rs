# probe_e0325j_refocus_defocus_ev.py v1 -- 菜单线纯取证（MENU-EV14，E-0325 增补八，2026-12-10）：
#   清账 E-0325 增补七沿留①②③④ 可静态面（零桥 capstone＋byte-scan＋FDF 语料普查；零 REA job；
#   零 War3.exe；零运行期探针；零视觉判读）：
#   ①改派查找对 FUN_6f099d50/FUN_6f099cb0 体级定谳（增补七沿留1——槽43 试接改派路「查得帧怎么来」）：
#     门 [0x6fb66344]（全局焦点环容器 atexit 标记，0x6f002bd0 初始化＝~&[0x6fb66340]＋_onexit(0x6f943aa0)）
#     →desc=[[0x6fb66340]][0]→S2=desc[+4]；slot 两臂（esi=ecx+0x3c 非零：[S2+8]+esi；零：edx+0xc）；
#     entry[+4]==0 即未入环返 0；走查主体=节点帧 [X+8]，谓词=（帧+0xb0 & 3)==0 首中即返（与命中测试
#     FUN_6f0996e0 站 0x6f099710、环首走查 FUN_6f099a70 站 0x6f099a95 同谓词）；终止=cmp esi 回起点
#     （9d50 第二臂 0x6f099dd0／9cb0 第二臂 0x6f099d20）或偏移≤0；9d50/9cb0=slot[+0] 三重解引用链与
#     slot[+4] 直读链两索引视图；callers 恰 2+2＝双击体 FUN_6f09bdb0（[ebp+8] 分流）＋槽43 改派路
#     （0x6f0bef0c/13，E-0325 增补七 K6d 既档）；查得→FUN_6f09cca0(查得,1,arg2,arg1)。
#     沿留1 原读法（+0x3c＝E-0061 FUN_6f0bd520 FRAMENODE 锚点聚合域）勘正候选：查找对体内零
#     FUN_6f0bd520/FRAMENODE（vt 0x6f95cb4c，RTTI .?AUFRAMENODE@CLayoutFrame@@）引用；walked 链为
#     全局焦点环容器侧表（环基值［S2+8］运行期实值沿留——a4c0 初始化 ~自指、a670 插入维护）。
#   ②CSlashChatBox 虚表位定谳（增补七沿留2）：五类编辑框虚表（槽14=0x6f0afa70，E-0325 增补七 K14a）
#     RTTI TypeDescriptor 全名定谳——CSlashChatBox=0x6f977278（三候选销案）；FRAMENODE＝
#     .?AUFRAMENODE@CLayoutFrame@@；全局环容器类=.?AV?$TSHashTable@USHORTCUTREGNODE@@VHASHKEY_NONE@@@@。
#   ③9d88/9d94 全局兜底站逐站定性（增补七沿留4）：12/8 站清单（E-0325 增补七事实㉕5）全站宿主归属
#     ＋读写定性——9d88=活动控件（setter FUN_6f09c9f0 旧 vt+0x74/新 vt+0x70 通知＋[0x6fbb9e18]=0；
#     wrapper FUN_6f09ca30；纯 getter FUN_6f099980；无哈希 getter 变体 FUN_6f099b00；键码查找
#     FUN_6f099b30；getter FUN_6f099b70；拆除体 FUN_6f098f50 vt+0x74 失通知＋清槽；泵体 FUN_6f09be30
#     读站×3＝FUN_6f098c20 位置查询＋槽9 渲染＋FUN_6f0996e0 接管者查询）；9d94=第二活动域（setter
#     FUN_6f09cee0 旧 vt+0xa0/新尾跳 vt+0x9c；wrapper FUN_6f09cf10；拆除体 vt+0xa0＋清槽；getter 三件）。
#     FUN_6f098f50＝CFrame 拆除体（另清 9d8c/9d90/9d98 条件清＋+0xb0 bit4 键盘焦点上下文拆除对）。
#   ④TabFocusDefault 初始激活写站逐屏核（增补七沿留3）——★定谳翻面（初版「死旗」读法被
#     byte-scan 修正流程推翻）：frame-apply 主体 FUN_6f092a90 [0x6f092a90,0x6f092c45)（callers 恰 7
#     ＝apply 派发族）真字节——头 def+0xb4（TabFocusPush）≠0→FUN_6f0998e0（装键盘焦点上下文，
#     E-0061 闭环）；走查器串后尾 def+0xa0（TabFocusDefault）≠0→FUN_6f09cd80(帧)＝焦点环环首搬移
#     （「默认」＝环序置顶，callers 恰 3＝0x6f092b1e＋屏带 0x6f2bfbea/0x6f38ced0）；def+0xa4
#     （TabFocusCurrent）≠0→FUN_6f09cca0(帧,1,0,0)＝实例化即焦点移交→★写站 0x6f09cce7＝真初始
#     激活写站。FDF 语料普查（两档有效源）：TabFocusDefault 34 处/25 档（全部走环首搬移通道）、
#     TabFocusCurrent 0 处（直取焦点通道语料恒闭）、TabFocusNext 145 处、TabFocusPush 16 处。
#     E-0315 屏 4「初始焦点非 FDF 通道」措辞勘正候选：通道存在（TabFocusCurrent→0x6f09cce7），
#     屏 4 语料未触发（NewProfileEditBox 无该属性）。apply[10] EDITBOX 尾段 def+0x1e8/0x1ec 门＝
#     恒闭维持（全域零置非零站；写零形 49/… 站系各域清零、拷贝带宿主 0x6f0816a0/0x6f082140/
#     0x6f084bc0＝INHERITS 拷贝集源同 ctor 清零域）。TabFocusNext＝串存储 handler 0x6f074130
#     （E-0069 #16，同 ToolTip 族）。快捷键注册链＝ControlShortcutKey def+0x188→apply 尾站
#     FUN_6f092c50@0x6f092e34→FUN_6f0bf1a0→注册 FUN_6f09c760（TSHashTable desc4+0x14；
#     KEY_ACCEPT/KEY_DECLINE 同站族 0x6f2e19bd）＋绑定/广播对 FUN_6f0bf160／FUN_6f0bf470；
#     激活接收＝编辑框槽3 激活臂 0x40090069（E-0325 增补七 K13a/b）→FUN_6f09cca0 写站 0x6f09cce7。
#   勘正候选登记：E-0061「FUN_6f09a5a0 双态遍历（激活/收回）」读法勘正——两态=拆链（mode≠0）/
#     逐桶调容器 vt[0]（=USHORTCUTREGNODE dtor，mode==0）；e0325i K15a「slot55 公共头 FUN_6f09c700
#     TABFOCUSNODE 插入」归属勘正候选——FUN_6f09c700 实为模态键码哈希登记头（表 [0x6fbb9dc0/dc8]，
#     节点 FUN_6f09a8f0@0x6fbb9da4），TABFOCUSNODE（TSHashTable 节点）插入站 0x6f09c7b4 属 FUN_6f09c760。
# 用法：
#   python -I evidence/parsers/probe_e0325j_refocus_defocus_ev.py <Game.dll> [--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>] [--write|--check]
#   缺省只打印 PASS/FAIL；--write 全 PASS 时写 evidence/summaries/e0325j-refocus-defocus-ev.txt；
#   --check 与既有摘要逐字节比对（须用与 --write 相同的 MPQ 实参）。确定性输出（无时间戳）。
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
if HERE not in sys.path:
    sys.path.insert(0, HERE)

from probe_e0325e_chatroom_textarea import Dis, PE, Report  # noqa: E402

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0325j-refocus-defocus-ev.txt"))

# ①改派查找对
VA_FIND_A = 0x6F099D50   # [6f099d50,6f099df8)
VA_FIND_A_END = 0x6F099DF8
VA_FIND_B = 0x6F099CB0   # [6f099cb0,6f099d44)
VA_FIND_B_END = 0x6F099D44
VA_DBLCLK = 0x6F09BDB0   # 双击体（arg 分流 caller）
VA_S43 = 0x6F0BEED0      # 槽43 试接（改派路 caller，E-0325 增补七 K6）
VA_FOCUS_TX = 0x6F09CCA0
VA_RINGWALK = 0x6F099A70  # 环首走查（双击体 else 支）
VA_HITTEST = 0x6F0996E0   # 命中测试（同谓词）
VA_ATEXIT_INIT = 0x6F002BD0
VA_ATEXIT_FINI = 0x6F943AA0
VA_RING_LOOKUP = 0x6F09B330
VA_RING_NODE_INIT = 0x6F09A4C0
VA_REORDER = 0x6F09D040
VA_TSHT_VT = 0x6F95A5A4
VA_FRAMENODE_VT = 0x6F95CB4C
VA_BD520 = 0x6F0BD520

# ②RTTI
EB_VTS = {
    0x6F95BCBC: ".?AVCEditBox@@",
    0x6F9760F4: ".?AVCGlueEditBoxWar3@@",
    0x6F977278: ".?AVCSlashChatBox@@",
    0x6F97E1F4: ".?AVCBattleNetChatEditBox@@",
    0x6F98FB7C: ".?AVCChatEditBox@@",
}
RTTI_FRAMENODE = ".?AUFRAMENODE@CLayoutFrame@@"
RTTI_TSHT = ".?AV?$TSHashTable@USHORTCUTREGNODE@@VHASHKEY_NONE@@@@"


def seq(dis, lo, hi):
    return list(dis.md.disasm(dis.pe.read(lo, hi - lo), lo))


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


def disp32_stations(pe, dis, disp):
    """字节级 disp32 扫描（防线性失步漏站）：回解至多 8 字节，取「结束于 hit+4」且操作数含 [..+disp] 的指令。"""
    pat = struct.pack("<I", disp)
    seen = {}
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name != ".text":
            continue
        lo_va = pe.base + vaddr
        blob = pe.raw[rawptr:rawptr + rawsize]
        k = blob.find(pat)
        while k != -1:
            best = None
            for back in range(1, 9):
                st = k - back
                if st < 0:
                    continue
                try:
                    ins = next(dis.md.disasm(blob[st:st + back + 8], lo_va + st))
                except Exception:
                    continue
                if lo_va + st <= lo_va + k and ins.address + ins.size >= lo_va + k + 4 \
                        and ("+ 0x%x]" % disp) in ins.op_str:
                    best = ins
                    break
            if best:
                seen[best.address] = (best.mnemonic + " " + best.op_str)
            k = blob.find(pat, k + 1)
    return seen


def push_imm_stations(pe, imm):
    pat = b"\x68" + struct.pack("<I", imm)
    out = []
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name != ".text":
            continue
        lo_va = pe.base + vaddr
        blob = pe.raw[rawptr:rawptr + rawsize]
        k = blob.find(pat)
        while k != -1:
            out.append(lo_va + k)
            k = blob.find(pat, k + 1)
    return out


def host_of(pe, dis, site, bounds_cache={}):
    """最近 55 8B EC 序言＋线性解码覆盖（e0294⑧ 方法论）。"""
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
            ok = True
            try:
                for i in dis.md.disasm(blob[k:k + (site - lo_va - k) + 16], lo_va + k):
                    if i.address > site:
                        break
                    if i.size == 0:
                        ok = False
                        break
            except Exception:
                ok = False
            if ok:
                return lo_va + k
        return None
    return None


def rtti_name(pe, vt):
    col = pe.u32(vt - 4)
    if not col:
        return None
    sig, off, cd, td, cdr = struct.unpack("<IIIII", pe.read(col, 20))
    return pe.cstr(td + 8, 96)


def ops_at(dis, va, n):
    return [(i.mnemonic, i.op_str) for i in seq(dis, va, va + n * 16)][:n]


def section_refocus(rep, pe, dis):
    rep.section("A. 改派查找对体级定谳（沿留1——查得帧怎么来）", lambda: _a_body(rep, pe, dis))


def _a_body(rep, pe, dis):
    fe_a = func_end(dis, VA_FIND_A)
    rep.check(fe_a == VA_FIND_A_END, "A1 FUN_6f099d50 体界=int3 串 0x6f099df8", hex(fe_a or 0))
    fe_b = func_end(dis, VA_FIND_B)
    rep.check(fe_b == VA_FIND_B_END, "A1 FUN_6f099cb0 体界=int3 串 0x6f099d44", hex(fe_b or 0))
    # 门与 desc 链
    rep.check(ops_at(dis, VA_FIND_A, 3) == [("mov", "eax, dword ptr [0x6fb66344]"),
                                            ("test", "eax, eax"), ("jle", "0x6f099df5")],
              "A2a 9d50 门=[0x6fb66344] 非正即退（atexit 容器标记）", str(ops_at(dis, VA_FIND_A, 3)))
    rep.check(ops_at(dis, VA_FIND_B, 3) == [("mov", "eax, dword ptr [0x6fb66344]"),
                                            ("test", "eax, eax"), ("jle", "0x6f099d41")],
              "A2b 9cb0 同门", "")
    rep.check(ops_at(dis, 0x6F099D5D, 3) == [("mov", "eax, dword ptr [0x6fb66340]"),
                                             ("push", "esi"), ("lea", "esi, [ecx + 0x3c]")],
              "A2c 9d50 desc=[[0x6fb66340]][0]；esi=&候选帧+0x3c", str(ops_at(dis, 0x6F099D5D, 3)))
    rep.check(ops_at(dis, 0x6F099D66, 3) == [("mov", "eax, dword ptr [eax]"),
                                             ("mov", "edx, dword ptr [eax + 4]"), ("xor", "eax, eax")],
              "A2d S2=desc[+4]（cmovle ≤0 取 0）", "")
    rep.check(ops_at(dis, 0x6F099CD2, 3) == [("test", "esi, esi"), ("je", "0x6f099cdd"),
                                             ("mov", "eax, dword ptr [edx + 8]")],
              "A2e slot 两臂：esi≠0→[S2+8]+esi", "")
    rep.check(ops_at(dis, 0x6F099CDD, 1) == [("lea", "eax, [edx + 0xc]")],
              "A2f esi==0→槽 edx+0xc（9d50 同构 0x6f099d7d→edx+0xc）", "")
    rep.check(ops_at(dis, 0x6F099CE0, 2) == [("cmp", "dword ptr [eax + 4], 0"), ("je", "0x6f099d3d")],
              "A3a entry[+4]==0→未入环 ret 0（9cb0；9d50 同构 0x6f099d80/84）", "")
    # 走查主体与谓词
    rep.check(ops_at(dis, 0x6F099D00, 3) == [("mov", "eax, dword ptr [ecx + 8]"),
                                             ("test", "byte ptr [eax + 0xb0], 3"), ("je", "0x6f099d3f")],
              "A4a 9cb0 主体=[X+8] 帧，谓词=（帧+0xb0&3)==0→je 即返该帧（0x6f099d3f pop/ret）",
              str(ops_at(dis, 0x6F099D00, 3)))
    rep.check(ops_at(dis, 0x6F099DA0, 3) == [("mov", "eax, dword ptr [ecx + 8]"),
                                             ("test", "byte ptr [eax + 0xb0], 3"), ("je", "0x6f099df3")],
              "A4b 9d50 首臂同构（0x6f099df3 pop/ret）", "")
    rep.check(ops_at(dis, 0x6F099D19, 3) == [("mov", "ecx, dword ptr [edx + 0x10]"),
                                             ("test", "ecx, ecx"), ("jle", "0x6f099d3d")],
              "A4c 9cb0 第二臂头=[S2+0x10]（≤0 ret 0）", "")
    rep.check(ops_at(dis, 0x6F099D20, 2) == [("cmp", "ecx, esi"), ("je", "0x6f099d3d")],
              "A4d 9cb0 终止=回起点（cmp ecx,esi→ret 0）", "")
    rep.check(ops_at(dis, 0x6F099DD0, 2) == [("cmp", "ecx, esi"), ("je", "0x6f099df1")],
              "A4e 9d50 第二臂同构（0x6f099dd0）", "")
    rep.check(ops_at(dis, 0x6F099DF1, 2) == [("xor", "eax, eax"), ("pop", "esi")],
              "A4f 双体尾=ret 0 支 0x6f099df1/0x6f099d3d", "")
    # callers
    ca = e8_callers(pe, VA_FIND_A)
    cb = e8_callers(pe, VA_FIND_B)
    rep.check(ca == [0x6F09BDC6, 0x6F0BEF0C], "A5a FUN_6f099d50 callers 恰 2（双击体＋槽43）", str([hex(x) for x in ca]))
    rep.check(cb == [0x6F09BDCD, 0x6F0BEF13], "A5b FUN_6f099cb0 callers 恰 2", str([hex(x) for x in cb]))
    # 双击体 arg 分流与查得移交
    rep.check(ops_at(dis, 0x6F09BDB4, 4) == [("mov", "esi, dword ptr [0x6fbb9d98]"),
                                             ("test", "esi, esi"), ("je", "0x6f09be03"),
                                             ("cmp", "dword ptr [ebp + 8], 0")],
              "A6a 双击体头：esi=[9d98] 焦点；零→FUN_6f099a70 环首走查支", "")
    rep.check(ops_at(dis, 0x6F09BDC2, 4) == [("mov", "ecx, esi"), ("je", "0x6f09bdcd"),
                                             ("call", hex(VA_FIND_A)), ("jmp", "0x6f09bdd2")],
              "A6b [ebp+8]≠0→9d50／==0→9cb0（0x6f09bdcd）", str(ops_at(dis, 0x6F09BDC2, 4)))
    rep.check(ops_at(dis, 0x6F09BDD2, 5) == [("push", "0"), ("test", "eax, eax"), ("je", "0x6f09bdee"),
                                             ("push", "dword ptr [ebp + 8]"), ("mov", "ecx, eax")],
              "A6c 查得非零→FUN_6f09cca0(查得,1,[ebp+8],0)（0x6f09bddf）", "")
    rep.check(ops_at(dis, 0x6F09BDEE, 5) == [("push", "0"), ("push", "0"), ("mov", "ecx, esi"),
                                             ("call", hex(VA_FOCUS_TX)), ("mov", "eax, 1")],
              "A6d 查得零→FUN_6f09cca0(焦点,0,0,0) 清焦（0x6f09bdf4）", "")
    rep.check(ops_at(dis, 0x6F09BE03, 3) == [("call", hex(VA_RINGWALK)), ("test", "eax, eax"),
                                             ("je", "0x6f09be23")],
              "A6e 焦点零支=FUN_6f099a70 环首走查（同谓词）→cca0(查得,1,0,0)（0x6f09be14）", "")
    rep.check(ops_at(dis, VA_RINGWALK + 0x22, 3) == [("mov", "eax, dword ptr [ecx + 8]"),
                                                     ("test", "byte ptr [eax + 0xb0], 3"),
                                                     ("je", "0x6f099ab5")],
              "A7a FUN_6f099a70 同谓词站 0x6f099a95（desc[+0x10]≤0 即退）", "")
    rep.check(ops_at(dis, 0x6F099710, 3) == [("test", "byte ptr [edi + 0xb0], 3"),
                                             ("mov", "esi, dword ptr [ebp + 8]"),
                                             ("mov", "dword ptr [ebp - 0x50], esi")],
              "A7b 命中测试 FUN_6f0996e0 同谓词站 0x6f099710（≠0 跳出 0x6f09985a）", "")
    # 容器生命周期与结构负结论
    rep.check(ops_at(dis, VA_ATEXIT_INIT, 4) == [("mov", "eax, 0x6fb66340"), ("not", "eax"),
                                                 ("push", hex(VA_ATEXIT_FINI)),
                                                 ("mov", "dword ptr [0x6fb66344], eax")],
              "A8a 动态初始化 0x6f002bd0：[0x6fb66344]=~&[0x6fb66340]＋_onexit(0x6f943aa0)（0x6f77121f）",
              str(ops_at(dis, VA_ATEXIT_INIT, 5)))
    rep.check(ops_at(dis, VA_ATEXIT_FINI, 2) == [("mov", "ecx, 0x6fb6633c"), ("call", "0x6f09da10")],
              "A8b 析构 0x6f943aa0 头＝FUN_6f09da10(0x6fb6633c) 自链摘除", "")
    rep.check(ops_at(dis, 0x6F943ADC, 1) == [("mov", "dword ptr [0x6fb66340], 0")]
              and ops_at(dis, 0x6F943AE6, 1) == [("mov", "dword ptr [0x6fb66344], 0")],
              "A8b' 析构尾＝[0x6fb66340]/[0x6fb66344] 清零（0x6f943adc/0x6f943ae6）", "")
    rep.check(rtti_name(pe, VA_TSHT_VT) == RTTI_TSHT,
              "A8c 全局环容器类 RTTI＝TSHashTable<USHORTCUTREGNODE,HASHKEY_NONE>（vt 0x6f95a5a4）",
              str(rtti_name(pe, VA_TSHT_VT)))
    rep.check(ops_at(dis, VA_RING_NODE_INIT, 3) == [("lea", "eax, [ecx + 4]"),
                                                    ("mov", "dword ptr [eax], eax"), ("not", "eax")],
              "A8d 节点/槽初始化 FUN_6f09a4c0：[+4]=自指、[+8]=~自指（空表标记）", "")
    rep.check(ops_at(dis, VA_RING_LOOKUP, 3) == [("push", "ebp"), ("mov", "ebp, esp"),
                                                 ("mov", "edx, dword ptr [ebp + 8]")],
              "A8e FUN_6f09b330＝环侧表查找（arg=id 槽；[base+id+4] cmovle→0）", "")
    # 勘正候选：查找对零 FRAMENODE/bd520 引用
    fa = seq(dis, VA_FIND_A, VA_FIND_A_END)
    fb = seq(dis, VA_FIND_B, VA_FIND_B_END)
    bd = [(i.mnemonic, i.op_str) for i in fa + fb if i.mnemonic == "call" and i.op_str.startswith("0x")]
    rep.check(all(int(t.split()[1], 16) not in (VA_BD520, 0x6F0BD750, 0x6F0BD8A0) for t in bd),
              "A9a 勘正候选：查找对体内零 FUN_6f0bd520/锚点装配引用（沿留1 原 FRAMENODE 聚合域读法不获支持）", "")
    rep.check(rtti_name(pe, VA_FRAMENODE_VT) == RTTI_FRAMENODE,
              "A9b FRAMENODE RTTI＝.?AUFRAMENODE@CLayoutFrame@@（vt 0x6f95cb4c，E-0061 命名对合）",
              str(rtti_name(pe, VA_FRAMENODE_VT)))
    rep.note("沿留（运行期域）：环基值 [S2+8] 实值与槽表展布、FUN_6f09d040 reorder（node[+0xc]=Tab 序号、"
             "尾 FUN_6f09c8c0 重排）、FUN_6f09cd80 环首搬移、bf80 上下文拆除环重建——机制面已转录，"
             "运行期形态沿留不领。")


def section_rtti(rep, pe, dis):
    rep.section("B. CSlashChatBox 虚表位定谳（沿留2——三候选销案）", lambda: _b_body(rep, pe, dis))


def _b_body(rep, pe, dis):
    got = {}
    for vt, want in sorted(EB_VTS.items()):
        name = rtti_name(pe, vt)
        got[vt] = name
        rep.check(name == want, "B1 虚表 %x RTTI＝%s" % (vt, want), str(name))
    rep.check(got[0x6F977278] == ".?AVCSlashChatBox@@",
              "B2 ★CSlashChatBox 虚表＝0x6f977278（增补七三候选 0x6f977278/0x6f97e1f4/0x6f98fb7c 销案："
              "后两者＝CBattleNetChatEditBox/CChatEditBox）", "")
    rep.check(pe.u32(0x6F977278 + 0x38) == 0x6F0AFA70 and pe.u32(0x6F977278 + 0xac) == 0x6F0AFB20
              and pe.u32(0x6F977278 + 0x54) == 0x6F0AF7B0,
              "B3 CSlashChatBox 槽14/43/21＝编辑框族共享覆写 0x6f0afa70/0x6f0afb20/0x6f0af7b0（K14b/c 同形）",
              hex(pe.u32(0x6F977278 + 0x38)))
# -*- coding: utf-8 -*-
# （part2：§C 9d88/9d94 逐站定性＋§D TabFocusDefault 死旗定谳＋语料普查＋main——由 build 拼接到 part1 后）


def section_stations(rep, pe, dis):
    rep.section("C. 9d88/9d94 全局兜底站逐站定性（沿留4）", lambda: _c_body(rep, pe, dis))


HOSTS = {
    # 站 → (宿主体界, 读写, 角色)
    0x6F09904E: ((0x6F098F50, 0x6F099141), "R", "拆除体 cmp esi,[9d88]（vt+0x74 失通知前置）"),
    0x6F09905D: ((0x6F098F50, 0x6F099141), "W", "拆除体 mov [9d88],0（站 0x6f09905b）"),
    0x6F099981: ((0x6F099980, 0x6F099986), "R", "纯 getter FUN_6f099980=mov eax,[9d88];ret（E-0244 鼠标链）"),
    0x6F099B20: ((0x6F099B00, 0x6F099B28), "R", "getter 变体 FUN_6f099b00（9d7c>9d98>cmovne 9d94/9d88，无模态哈希）"),
    0x6F099B5A: ((0x6F099B30, 0x6F099B65), "R", "键码查找 FUN_6f099b30 兜底（E-0325 增补七 K2）"),
    0x6F099B8B: ((0x6F099B70, 0x6F099B93), "R", "当前对象 getter FUN_6f099b70 兜底（K1）"),
    0x6F09BE96: ((0x6F09BE30, 0x6F09BF7B), "R", "泵体读1：FUN_6f098c20(9d88,&out) 位置查询（站 0x6f09beb5）"),
    0x6F09BF1A: ((0x6F09BE30, 0x6F09BF7B), "R", "泵体读2：槽9 渲染 call [vt+0x24]（站 0x6f09bf29）"),
    0x6F09BF2E: ((0x6F09BE30, 0x6F09BF7B), "R", "泵体读3：FUN_6f0996e0(0x6fb66308) 接管者查询（站 0x6f09bf3b）"),
    0x6F09C9F5: ((0x6F09C9F0, 0x6F09CA23), "R", "setter FUN_6f09c9f0 cmp [9d88],esi（同件即退）"),
    0x6F09CA08: ((0x6F09C9F0, 0x6F09CA23), "W", "setter 写站 mov [9d88],esi（站 0x6f09ca06；旧 vt+0x74@0x6f09ca03/新 vt+0x70@0x6f09ca14；尾 [0x6fbb9e18]=0@0x6f09ca17）"),
    0x6F09CA3A: ((0x6F09CA30, 0x6F09CA4D), "R", "wrapper FUN_6f09ca30：arg1==0→旧值自清（cmove）→FUN_6f09c9f0"),
    0x6F09909F: ((0x6F098F50, 0x6F099141), "R", "拆除体 cmp esi,[9d94]（vt+0xa0 失通知前置）"),
    0x6F0990B1: ((0x6F098F50, 0x6F099141), "W", "拆除体 mov [9d94],0（站 0x6f0990af）"),
    0x6F099B19: ((0x6F099B00, 0x6F099B28), "R", "getter 变体 9d94 支（cmovne 取 9d94）"),
    0x6F099B53: ((0x6F099B30, 0x6F099B65), "R", "键码查找 9d94 支"),
    0x6F099B84: ((0x6F099B70, 0x6F099B93), "R", "getter 9d94 支"),
    0x6F09CEE5: ((0x6F09CEE0, 0x6F09CF10), "R", "setter FUN_6f09cee0 cmp [9d94],esi"),
    0x6F09CEFB: ((0x6F09CEE0, 0x6F09CF10), "W", "setter 写站 mov [9d94],esi（站 0x6f09cef9；旧 vt+0xa0@0x6f09cef3/新尾跳 vt+0x9c@0x6f09cf08）"),
    0x6F09CF1A: ((0x6F09CF10, 0x6F09CF2D), "R", "wrapper FUN_6f09cf10：arg1==0→旧值自清→FUN_6f09cee0"),
}

# 9d88 站清单（E-0325 增补七事实㉕5）
S88 = [0x6F09904E, 0x6F09905D, 0x6F099981, 0x6F099B20, 0x6F099B5A, 0x6F099B8B,
       0x6F09BE96, 0x6F09BF1A, 0x6F09BF2E, 0x6F09C9F5, 0x6F09CA08, 0x6F09CA3A]
S94 = [0x6F09909F, 0x6F0990B1, 0x6F099B19, 0x6F099B53, 0x6F099B84, 0x6F09CEE5, 0x6F09CEFB, 0x6F09CF1A]


def _c_body(rep, pe, dis):
    def byte_sites(g):
        import struct as _s
        pat = _s.pack("<I", g)
        out = []
        for name, vaddr, vsize, rawptr, rawsize in pe.secs:
            if name != ".text":
                continue
            blob = pe.raw[rawptr:rawptr + rawsize]
            k = blob.find(pat)
            while k != -1:
                out.append(pe.base + vaddr + k)
                k = blob.find(pat, k + 1)
        return sorted(out)

    g88 = byte_sites(0x6FBB9D88)
    g94 = byte_sites(0x6FBB9D94)
    rep.check(g88 == S88, "C1 9d88 .text 站清单 12 站复验（事实㉕5 同值）", str([hex(x) for x in g88]))
    rep.check(g94 == S94, "C2 9d94 .text 站清单 8 站复验", str([hex(x) for x in g94]))
    for site in sorted(HOSTS):
        (lo, hi), rw, role = HOSTS[site]
        ok = lo <= site < hi
        rep.check(ok, "C3 站 %x ∈ [%x,%x) %s＝%s" % (site, lo, hi, rw, role), "" if ok else "%x" % site)
    # 拆除体清除族（连同 9d8c/9d90/9d98）
    rep.check(ops_at(dis, 0x6F09904C, 3) == [("cmp", "esi, dword ptr [0x6fbb9d88]"),
                                             ("jne", "0x6f099065"), ("mov", "eax, dword ptr [esi]")],
              "C4a 拆除体：==[9d88] 才 vt+0x74（站 0x6f099058）＋mov [9d88],0", "")
    rep.check(ops_at(dis, 0x6F099065, 3) == [("cmp", "esi, dword ptr [0x6fbb9d8c]"),
                                             ("jne", "0x6f099081"), ("mov", "eax, dword ptr [esi]")],
              "C4b 拆除体 9d8c 接管者清除对（vt+0x8c，站 0x6f099071）", "")
    rep.check(ops_at(dis, 0x6F099081, 3) == [("cmp", "esi, dword ptr [0x6fbb9d90]"),
                                             ("jne", "0x6f09909d"), ("mov", "eax, dword ptr [esi]")],
              "C4c 拆除体 9d90 活动控件清除对（vt+0x94，站 0x6f09908d）", "")
    rep.check(ops_at(dis, 0x6F0990A9, 1) == [("call", "dword ptr [eax + 0xa0]")],
              "C4d 拆除体 9d94 失通知 vt+0xa0（站 0x6f0990a9）", "")
    rep.check(ops_at(dis, 0x6F09910A, 4) == [("mov", "eax, dword ptr [0x6fbb9d98]"),
                                             ("xor", "ecx, ecx"), ("cmp", "eax, esi"),
                                             ("cmove", "eax, ecx")],
              "C4e 拆除体焦点槽条件清：[9d98]==esi→0（站 0x6f099116 mov [9d98],eax）", "")
    rep.check(ops_at(dis, 0x6F09911B, 3) == [("test", "byte ptr [esi + 0xb0], 0x10"),
                                             ("je", "0x6f09912d"), ("push", "ecx")],
              "C4f 拆除体 +0xb0 bit4→FUN_6f09bf80 上下文拆除（站 0x6f099128）＋and 清 bit4（0x6f09912d）", "")
    # setter 尾与泵体
    rep.check(ops_at(dis, 0x6F09CA12, 3) == [("mov", "ecx, esi"), ("call", "dword ptr [eax + 0x70]"),
                                             ("mov", "dword ptr [0x6fbb9e18], 0")],
              "C5a 9d88 setter 新件 vt+0x70 得通知＋[0x6fbb9e18]=0", "")
    rep.check(ops_at(dis, 0x6F09CF07, 2) == [("pop", "esi"), ("jmp", "dword ptr [eax + 0x9c]")],
              "C5b 9d94 setter 新件尾跳 vt+0x9c", "")
    rep.check(ops_at(dis, 0x6F09BE94, 2) == [("mov", "ecx, dword ptr [0x6fbb9d88]"),
                                             ("test", "ecx, ecx")],
              "C5c 泵体 FUN_6f09be30 头门 [0x6fb662e4]==0 即退（0x6f09be34）", "")
    rep.note("语义定谳：9d88=活动控件（鼠标链当前对象；vt+0x70/0x74 活动通知对；E-0244 鼠标三级优先"
             "9d80>9d8c>9d90 之外的键盘链兜底段 9d7c>9d98>9d94>9d88 中 9d88 居末）；9d94=第二活动域"
             "（vt+0x9c/0xa0 通知对）。两者均被 FUN_6f098f50 拆除体清零、被 FUN_6f09c9f0/6f09cee0 "
             "setter 维护、被键盘兜底链读取（E-0325 增补七 K1/K2、E-0315 收口注记五）。")


def section_deadflags(rep, pe, dis):
    rep.section("D. TabFocusDefault 初始激活写站逐屏核（沿留3）", lambda: _d_body(rep, pe, dis))


def _d_body(rep, pe, dis):
    # D1 token 派发写站（FUN_6f073ee0 五臂）
    rep.check(ops_at(dis, 0x6F073F12, 2) == [("mov", "eax, dword ptr [ebp + 0xc]"),
                                             ("mov", "dword ptr [eax + 0x80], 1")],
              "D1a SetAllPoints→def+0x80=1（臂头 0x6f073f12）", "")
    rep.check(ops_at(dis, 0x6F073F21, 2)[1] == ("mov", "dword ptr [eax + 0xb4], 1"),
              "D1b TabFocusPush→def+0xb4=1（臂头 0x6f073f21）", "")
    rep.check(ops_at(dis, 0x6F073F30, 2)[1] == ("mov", "dword ptr [eax + 0xa0], 1"),
              "D1c TabFocusDefault→def+0xa0=1（臂头 0x6f073f30）", "")
    rep.check(ops_at(dis, 0x6F073F3F, 2)[1] == ("mov", "dword ptr [eax + 0xa4], 1"),
              "D1d TabFocusCurrent→def+0xa4=1（臂头 0x6f073f3f）", "")
    rep.check(ops_at(dis, 0x6F073F4E, 2)[1] == ("mov", "dword ptr [eax + 0x54], 1"),
              "D1e DecorateFileNames→def+0x54=1（臂头 0x6f073f4e）", "")
    # D2 def+0xa0/0xa4 施加/解析带站全枚举（byte-scan，长指令切片修正后）＋消费真通道
    st_a0 = disp32_stations(pe, dis, 0xA0)
    st_a4 = disp32_stations(pe, dis, 0xA4)
    BAND = (0x6F039000, 0x6F0A0000)
    inb_a0 = sorted((a, t) for a, t in st_a0.items() if BAND[0] <= a < BAND[1])
    inb_a4 = sorted((a, t) for a, t in st_a4.items() if BAND[0] <= a < BAND[1])
    rep.check(inb_a0 == [(0x6F039E0B, "mov dword ptr [esi + 0xa0], 0"),
                         (0x6F06F141, "cmp dword ptr [edi + 0xa0], 0"),
                         (0x6F06F87E, "mov dword ptr [edi + 0xa0], 0"),
                         (0x6F073F33, "mov dword ptr [eax + 0xa0], 1"),
                         (0x6F075CA0, "mov dword ptr [ecx + 0xa0], 1"),
                         (0x6F092B13, "cmp dword ptr [esi + 0xa0], 0"),
                         (0x6F0990A9, "call dword ptr [eax + 0xa0]"),
                         (0x6F09CEF3, "call dword ptr [eax + 0xa0]")],
              "D2a def+0xa0 施加/解析带站全枚举恰 8（写1=0x6f073f33/0x6f075ca0；写0=0x6f039e0b/0x6f06f87e；"
              "读=导出体 0x6f06f141〔FUN_6f06efe0 FDF 文本回写〕＋★apply 尾 0x6f092b13；vt 调用 2）",
              str(inb_a0))
    rep.check(inb_a4 == [(0x6F039E15, "mov dword ptr [esi + 0xa4], 0"),
                         (0x6F06F162, "cmp dword ptr [edi + 0xa4], 0"),
                         (0x6F06F888, "mov dword ptr [edi + 0xa4], 0"),
                         (0x6F073F42, "mov dword ptr [eax + 0xa4], 1"),
                         (0x6F075C70, "mov dword ptr [ecx + 0xa4], 1"),
                         (0x6F092B23, "cmp dword ptr [esi + 0xa4], 0"),
                         (0x6F09CA72, "call dword ptr [eax + 0xa4]")],
              "D2b def+0xa4 施加/解析带站全枚举恰 7（同构）", str(inb_a4))
    fe_ma = func_end(dis, 0x6F092A90)
    rep.check(fe_ma == 0x6F092C45, "D2c frame-apply 主体 FUN_6f092a90 体界 [0x6f092a90,0x6f092c45)", hex(fe_ma or 0))
    rep.check(e8_callers(pe, 0x6F092A90) == [0x6F092E96, 0x6F092F82, 0x6F093C25, 0x6F094237,
                                             0x6F094415, 0x6F09452D, 0x6F094971],
              "D2d FUN_6f092a90 callers 恰 7（apply 派发族）", str([hex(x) for x in e8_callers(pe, 0x6F092A90)]))
    rep.check(ops_at(dis, 0x6F092A9E, 4) == [("cmp", "dword ptr [esi + 0xb4], 0"),
                                             ("je", "0x6f092aae"), ("mov", "ecx, edi"),
                                             ("call", hex(0x6F0998E0))],
              "D2e ★TabFocusPush（def+0xb4）→apply 头 FUN_6f0998e0＝装键盘焦点上下文（E-0061 闭环；站 0x6f092aa9）", "")
    rep.check(ops_at(dis, 0x6F092B13, 7) == [("cmp", "dword ptr [esi + 0xa0], 0"),
                                             ("je", "0x6f092b23"), ("mov", "ecx, edi"),
                                             ("call", hex(0x6F09CD80)),
                                             ("cmp", "dword ptr [esi + 0xa4], 0"),
                                             ("je", "0x6f092b39"), ("push", "0")],
              "D2f ★apply 尾：TabFocusDefault≠0→FUN_6f09cd80(帧)＝焦点环环首搬移（0x6f092b1e）；"
              "TabFocusCurrent≠0→FUN_6f09cca0(帧,1,0,0)（0x6f092b34）＝实例化即焦点",
              str(ops_at(dis, 0x6F092B13, 7)))
    rep.check(ops_at(dis, 0x6F092B30, 3) == [("push", "1"), ("mov", "ecx, edi"),
                                             ("call", hex(VA_FOCUS_TX))],
              "D2g ★真初始激活写站链＝FUN_6f09cca0 试接过门写 [9d98]（0x6f09cce7）——FDF TabFocusCurrent 通道", "")
    rep.check(e8_callers(pe, 0x6F09CD80) == [0x6F092B1E, 0x6F2BFBEA, 0x6F38CED0],
              "D2h FUN_6f09cd80（环首搬移）callers 恰 3（apply TabFocusDefault 臂＋屏带 2）",
              str([hex(x) for x in e8_callers(pe, 0x6F09CD80)]))
    # D3 def+0x1e8/0x1ec 恒闭维持（零置非零站；写零形不唯一＝各域清零）
    st_e8 = disp32_stations(pe, dis, 0x1E8)
    st_ec = disp32_stations(pe, dis, 0x1EC)
    def imm_tail(t):
        return t.rsplit(", ", 1)[1] if ", " in t else ""

    def imm_nonzero(t):
        if not t.startswith("mov dword ptr"):
            return False
        tail = imm_tail(t)
        if tail.startswith("0x") or tail.isdigit():
            v = int(tail, 16) if tail.startswith("0x") else int(tail)
            return v != 0
        return False
    nz8 = sorted(a for a, t in st_e8.items() if imm_nonzero(t))
    nzec = sorted(a for a, t in st_ec.items() if imm_nonzero(t))
    rep.check(nz8 == [0x6F084F95, 0x6F26EEAA, 0x6F28BE44, 0x6F28CFB6, 0x6F28D04B, 0x6F2987A6,
                      0x6F29B9FD, 0x6F2D91B5, 0x6F8580AC, 0x6F86C7E8]
              and nzec == [0x6F084F8B, 0x6F29F43A, 0x6F474C8B],
              "D3a [..+0x1e8]/[..+0x1ec] 置非零 imm 写站全枚举（13 站）；def 机器带内仅 FUN_6f084f50 对"
              "（其余 9+2 站宿主全在屏类 0x6f26..0x6f2d 与网络带 0x6f85/0x6f86/0x6f47＝他类对象域）；"
              "def+0x1e8/0x1ec（FDF def 域）零置非零站⇒apply[10] 尾段门恒闭",
              "nz1e8=%s nz1ec=%s" % ([hex(x) for x in nz8], [hex(x) for x in nzec]))
    rep.check(ops_at(dis, 0x6F084F7D, 6) == [("mov", "ecx, dword ptr [ebp + 0xc]"),
                                             ("sub", "esi, 0x160"), ("je", "0x6f084f95"),
                                             ("dec", "esi"), ("jne", "0x6f084f9f"),
                                             ("mov", "dword ptr [ecx + 0x1ec], 1")],
              "D3a' FUN_6f084f50＝帧字段施加体：this=帧型码，0x160→[第二实参帧+0x1e8]=1（0x6f084f95）、"
              "0x161→[帧+0x1ec]=1＋[帧+0x1e8]=1——目标＝帧对象（ecx=[ebp+0xc]）非 def；EXPECT 消费体 "
              "0x6f07f860（E-0085）；不触 apply[10] 所读 def+0x1e8（对象域相异，字节钉）",
              str(ops_at(dis, 0x6F084F7D, 6)))
    rep.check(0x6F05C620 <= 0x6F05C72A < 0x6F05C950 and ops_at(dis, 0x6F05C72A, 2) == [
        ("mov", "dword ptr [esi + 0x1e8], 0"), ("mov", "dword ptr [esi + 0x1ec], 0")],
        "D3b def ctor FUN_6f05c620 清零站对（0x6f05c72a/0x6f05c734 相邻）", "")
    st_b4 = disp32_stations(pe, dis, 0xB4)
    rep.check(ops_at(dis, 0x6F093980, 6) == [("cmp", "dword ptr [esi + 0x1e8], 0"),
                                             ("je", "0x6f093992"), ("push", "1"), ("mov", "ecx, edi"),
                                             ("call", hex(0x6F0B0260)),
                                             ("cmp", "dword ptr [esi + 0x1ec], 0")],
              "D3c apply[10] EDITBOX 尾段真字节（FUN_6f0937d0@0x6f093980：def+0x1e8≠0→FUN_6f0b0260(编辑框,1)；"
              "def+0x1ec≠0→FUN_6f0af1e0@0x6f09399d）＝恒闭门（E-0334 事实②尾段）",
              str(ops_at(dis, 0x6F093980, 6)))
    # D4 TabFocusPush 施加带 lea 站族（旗组施加器实参）
    leas = sorted(a for a, t in st_b4.items() if t.startswith("lea ")
                  and BAND[0] <= a < BAND[1])
    hosts = sorted(set(filter(None, (host_of(pe, dis, a) for a in leas))))
    rep.check(hosts == [0x6F094010, 0x6F0946D0, 0x6F095300, 0x6F095B20, 0x6F096610],
              "D4 TabFocusPush 施加带 lea 站族宿主恰 5（0x6f094010/0x6f0946d0/0x6f095300/0x6f095b20/"
              "0x6f096610＝旗组施加器）；语义消费＝D2e apply 头 FUN_6f0998e0", str([hex(x) for x in hosts]))
    # D5 ControlShortcutKey→注册链
    rep.check(ops_at(dis, 0x6F092E31, 5) == [("push", "1"), ("push", "edi"),
                                             ("push", "0x40090069"), ("push", "eax"),
                                             ("mov", "ecx, edi")],
              "D5a apply 尾站 FUN_6f092c50@0x6f092e31：def+0x188≠0→FUN_6f0bf1a0(帧,0x40090069,def+0x188,1)"
              "（def+0x188=ControlShortcutKey 落点，E-0069 #47 handler 0x6f080bb0）", "")
    rep.check(ops_at(dis, 0x6F0BF1A3, 4) == [("cmp", "dword ptr [ebp + 0x14], 0"), ("push", "esi"),
                                             ("mov", "esi, ecx"), ("je", "0x6f0bf1b6")]
              and ops_at(dis, 0x6F0BF1AC, 2) == [("mov", "edx, dword ptr [ebp + 8]"),
                                                 ("call", hex(0x6F09C760))],
              "D5b FUN_6f0bf1a0 注册支＝FUN_6f09c760（this=帧，edx=def+0x188 值）", "")
    rep.check(ops_at(dis, 0x6F0BF170, 4) == [("mov", "eax, dword ptr [ecx]"), ("push", "edx"),
                                             ("push", "dword ptr [ebp + 8]"), ("push", "0x40090069")]
              and ops_at(dis, 0x6F0BF17B, 1) == [("call", "dword ptr [eax + 8]")],
              "D5c FUN_6f0bf160 绑定支＝帧 vt+8(0x40090069, handler)；else 全局广播 FUN_6f056e00"
              "（0x6f0bf182 支）＝激活事件投递双态", "")
    rep.check(ops_at(dis, 0x6F0BF476, 3) == [("call", hex(0x6F09DE10)), ("push", "dword ptr [ebp + 8]"),
                                             ("mov", "ecx, esi")]
              and ops_at(dis, 0x6F0BF480, 1) == [("push", "0x40090069")],
              "D5d FUN_6f0bf470＝注销（FUN_6f09de10）＋FUN_6f056e00(0x40090069,arg) 再注册对", "")
    # D6 激活接收与写站
    rep.check(ops_at(dis, 0x6F0AF34C, 1) == [("cmp", "eax, 0x40090069")],
              "D6a 激活接收＝编辑框族槽3 FUN_6f0af340 首分流 0x40090069（E-0325 增补七 K13a）", "")
    rep.check(ops_at(dis, 0x6F09CCE7, 1) == [("mov", "dword ptr [0x6fbb9d98], esi")],
              "D6b ★初始焦点写站＝FUN_6f09cca0 试接过门写 [9d98]=候选（0x6f09cce7，K5e 既档）"
              "——屏侧初始焦点链＝装配体/广播→槽3 激活臂→本站", "")
    pushes = push_imm_stations(pe, 0x40090069)
    rep.check(len(pushes) == 5,
              "D6c push 0x40090069 站恰 5（立即数形）＝0x6f092e34/0x6f0aac9b-1/0x6f0ac538-1/0x6f0bf176/0x6f0bf480 系"
              "（屏带零站＝屏侧不直推激活事件）", str([hex(x) for x in pushes]))
    # D7 a5a0 双态勘正候选
    rep.check(ops_at(dis, 0x6F09A614, 3) == [("mov", "eax, dword ptr [esi]"), ("push", "ecx"),
                                             ("mov", "ecx, esi")]
              and ops_at(dis, 0x6F09A619, 1) == [("call", "dword ptr [eax]")],
              "D7a a5a0 mode==0＝逐桶调容器 vt[0]（=0x6f09a650 节点 dtor：FUN_6f0976a0＋Storm free 0x6f1205ce）",
              "")
    rep.check(ops_at(dis, 0x6F09A653, 2) == [("mov", "ecx, dword ptr [ebp + 8]"),
                                             ("call", hex(0x6F0976A0))],
              "D7b 容器 vt[0] 体＝节点 dtor（释放），非激活投递——E-0061「激活/收回」读法勘正候选", "")
    rep.check(ops_at(dis, 0x6F09C70A, 4) == [("mov", "eax, dword ptr [0x6fbb9dc8]"),
                                             ("cmp", "eax, -1"), ("je", "0x6f09c736"),
                                             ("and", "eax, esi")],
              "D7c FUN_6f09c700＝模态键码哈希登记头（表 [0x6fbb9dc0/0x6fbb9dc8]，节点 FUN_6f09a8f0@0x6fbb9da4）"
              "——e0325i K15a「TABFOCUSNODE 插入」归属勘正候选（TSHashTable 插入站 0x6f09c7b4 属 FUN_6f09c760）",
              "")


def section_corpus(rep, pe, dis, opts):
    rep.section("E. FDF 语料普查（两档有效源；--mpq/--mpq2）", lambda: _e_body(rep, pe, dis, opts))


TOK_EXPECT = {
    "TabFocusDefault": (34, 24),
    "TabFocusCurrent": (0, 0),
    "TabFocusNext": (145, 25),
    "TabFocusPush": (16, 11),
}


def _e_body(rep, pe, dis, opts):
    if not opts.get("mpq") or not opts.get("mpq2"):
        rep.skip("语料节：未给 --mpq/--mpq2（或本机缺席）")
        return
    try:
        from probe_e0167_fdf_panels import Archive
        from probe_e0334_menu_text_fonts_emu import read_any, load_explode_tables
    except Exception as ex:
        rep.skip("语料节：Archive/read_any 不可用（%s）" % ex)
        return
    arcs = {"War3Patch.mpq": Archive(opts["mpq"]), "War3xLocal.mpq": Archive(opts["mpq2"])}
    files = {}
    for tag, arc in arcs.items():
        lf, st = read_any(arc, "(listfile)", tables=load_explode_tables())
        for name in [n for n in lf.decode("latin-1").split("\r\n") if n.lower().endswith(".fdf")]:
            body, st = read_any(arc, name, load_explode_tables())
            if body is not None:
                files.setdefault(name, []).append((tag, body))
    rep.check(len(files) == 88, "两档全 FDF 读取闭合（唯一名 88＝War3Patch 60＋War3xLocal 37 去重）", str(len(files)))
    agg = {t: [] for t in TOK_EXPECT}
    for name, copies in sorted(files.items()):
        txt = copies[0][1].decode("utf-8", "replace")
        for t in TOK_EXPECT:
            n = len(re.findall(r"\b%s\b" % t, txt))
            if n:
                agg[t].append((name.replace("\\", "/"), copies[0][0], n))
    for t, (want_n, want_f) in sorted(TOK_EXPECT.items()):
        total = sum(x[2] for x in agg[t])
        nfiles = len(agg[t])
        rep.check(total == want_n and nfiles == want_f,
                  "E1 %s 有效源 %d 处/%d 档" % (t, want_n, want_f),
                  "got %d/%d" % (total, nfiles))
        for f, tag, n in agg[t]:
            rep.note("   %s x%d [%s]" % (f, n, tag))
    rep.note("定谳：TabFocusDefault 34 处（25 档：本地屏 MainMenu/SinglePlayerMenu/Skirmish/"
             "LoadSavedGameScreen/ViewReplayScreen/CustomCampaignMenu/LocalMultiplayer{Create,Join,Load}/"
             "GameChatroom/OptionsMenu/ScoreScreen/EscMenu 三件＋BN 族）→apply 尾 FUN_6f09cd80 环首搬移"
             "（D2f）；TabFocusCurrent 语料 0 处⇒直取焦点通道（→FUN_6f09cca0 写站 0x6f09cce7，D2g）恒闭。"
             "E-0315 屏 4「初始焦点非 FDF 通道」措辞按通道存在性勘正候选（屏 4 语料未触发）；消费窗按"
             "TabFocusDefault=环序置顶、TabFocusCurrent=实例化即焦点接线。")


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not args:
        print("usage: probe_e0325j_refocus_defocus_ev.py <Game.dll> [--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>] [--write|--check]")
        return 2
    path = args[0]
    opts = {}
    argv = sys.argv[1:]
    for flag, key in (("--mpq", "mpq"), ("--mpq2", "mpq2")):
        if flag in argv:
            opts[key] = argv[argv.index(flag) + 1]
    rep = Report()
    rep.head("# e0325j-refocus-defocus-ev.txt -- MENU-EV14 改派查找对＋CSlashChatBox 虚表＋9d88/9d94 站定性＋TabFocusDefault 死旗定谳（E-0325 增补八）")
    rep.note("# 生成：evidence/parsers/probe_e0325j_refocus_defocus_ev.py（确定性输出，零时间戳）")
    sha = hashlib.sha256(open(path, "rb").read()).hexdigest()
    rep.check(sha == GAME_DLL_SHA256, "Game.dll sha256 基线", sha)
    pe = PE(path)
    dis = Dis(pe)
    rep.check(pe.base == 0x6F000000, "映像基址", hex(pe.base))
    section_refocus(rep, pe, dis)
    section_rtti(rep, pe, dis)
    section_stations(rep, pe, dis)
    section_deadflags(rep, pe, dis)
    section_corpus(rep, pe, dis, opts)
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
