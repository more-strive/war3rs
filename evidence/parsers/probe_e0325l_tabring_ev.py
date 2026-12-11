# probe_e0325l_tabring_ev.py v1 -- 菜单线纯取证（MENU-EV16，E-0325 增补十，2026-12-11）：
#   清账 R179/R180/R181 移交四面（零桥 capstone＋byte-scan＋capstone 全带线性；零 REA job；零 War3.exe；
#   零运行期探针；零视觉判读；零 crates/ 触碰）：
#   ①面一 A 节：TabFocusNext 注册记录链运行期解析站定谳（R180 沿留1/R179 沿留「arg4 消费者与名串→
#     环边/TABFOCUSNODE 解析站」）——FUN_6f091430 全体（[0x6f091430,0x6f091487)：esi=[ecx+8] 首端门
#     →逐记录四门（[n+8]/[n+0xc] 名指针非零∧首字节非零）→FUN_6f09ef40 双查名（edx=[n+0x10] scope
#     透传）→双非空→push 自身帧;mov ecx,目标帧;call FUN_6f09d040（0x6f091478）＝环边挂接→步进
#     [n+4] jg；宿主 FUN_6f090750（实例化尾，[0x6f090750,0x6f0907ef)，站 0x6f0907b4 mov ecx,
#     [ebp+0x14]=arg4）＝callers 恰 5（0x6f090a27∈FUN_6f0909c0 子屏递归工厂〔E-0013 工厂链在档〕/
#     0x6f094561+0x6f094586∈FUN_6f094510 DIALOG apply〔hudbd 表项 20〕/0x6f0957e1∈FUN_6f0957b0
#     FRAME apply 子帧实例化趟〔hudbd〕/0x6f095d4d∈FUN_6f095cb0）＝090750 尾序＝FUN_6f095a50 走查器
#     →FUN_6f091430→[eax+0xdc] 槽55→slot54([eax+0xd8]) 显；apply 侧链形＝arg3 尾插（0x6f092b73/75
#     node{+0=0,+4=0}＋0x6f092bbf-d3 双端 splice）＝arg3==arg4 同对象（095a50 arg3→apply arg3；
#     090750 arg4→1430 ecx）＝双端指针容器 {arg+4 一端, arg+8 消费首端, node+0 prev/+4 next}。
#   ②面二 B 节：环边插入原语＝FUN_6f09d040(A=this 目标帧, arg=B 自身帧) ret 4 三支（未入环 splice
#     0x6f09d0f4→c8c0 0x6f09d15b；半入环 0x6f09d1ac→c8c0 0x6f09d1d0；双入环 0x6f09d1de：B 未入环→
#     FUN_6f09ae00(,1,)→c8c0 0x6f09d1ef，B 已入环→[B+0xc] vs [A+0xc] Tab 序比较（0x6f09d1fd）→
#     序小 FUN_6f09ae00(,2,)→c8c0／序大 0x6f09d21e 起 FUN_6f09b330 后继环走查插入→c8c0 0x6f09d29a）
#     ＋FUN_6f09c8c0 重排＝[node+0xc]=1,2,3…（[esi+8] 头→[B+n+4] 步进 jg，0x6f09c8d3）；槽55 尾成对形
#     样例（0x6f2b8519/852a/853b＝push [esi+0x2ec];mov ecx,[esi+0x2e4] 链式接力＝ecx=前帧 arg=后帧）；
#     d040 callers 恰 35＝1 站 1430 体内（0x6f091478）＋34 站屏带/对局带 12 宿主成对链（在档 slot55 锚
#     区间归类＝LMCreate 0x6f2bda90 窻 2/Chatroom 0x6f2bcd60 窻 2/LMJoin 0x6f2bdd90 窻 2/LMLoad
#     0x6f2be0e0 窻 2＝四 LAN 屏 slot55 尾逐边建环）。
#   ③面三 C 节：TABFOCUSNODE 成员写入站全谱＋+0xb0 写站普查（R180 沿留2/4 静态部分）——FUN_6f09a670
#     callers 恰 4（0x6f09a4fd∈FUN_6f09a4f0 wrapper〔E8 零 caller＝登记面〕/0x6f09c00f∈FUN_6f09bf80
#     槽26 体/0x6f09c28f∈FUN_6f09c170 槽25 体/0x6f09c7b4∈FUN_6f09c760〔增补八勘正②复验〕）＝通用
#     哈希插入原语四表共用；FUN_6f098890＝TABFOCUSNODE free（tag 0x6fb7ccc0，0x6f0988ce）callers 恰 2；
#     FUN_6f09c170 callers 恰 2（0x6f0998eb∈98e0 尾〔TabFocusPush 通道〕/0x6f09bb11∈bb60 按下 helper）
#     ＋序列钉（8890→a670 循环→a5a0(0) 释放〔勘正①语义〕→c8c0(bx+8)→读 9d98→cca0 清理）；环构建
#     时机＝①slot55 尾成对 d040（B7）②apply 注册记录实例化尾解析（A 节）③TabFocusPush 装上下文
#     （c170/98e0/bb60）④槽26 拆除重建（bf80）⑤快捷键注册支（c760）；+0xb0 帧带写站恰 16（capstone
#     全带线性 [0x6f090000,0x6f0b0000)）＝位1（0x2）帧带专写站零（写方仅 d450 bit0 清 RMW＋xor 值变
#     形＋mov 全覆写形）＝位级归属沿留；全 .text +0xb0 写站 249（带外 233＝多域同偏移坐实）。
#   ④面四 D 节：按钮焦点态通知链与状态索引（R179「按钮焦点态视觉/激活面无在档取证」补证）——域A
#     setter FUN_6f0be2d0＝只-OR 合并 +0x1d4＋值变化尾跳 [vt+0xf0]（0x6f0be2f4）；槽44 defocus
#     FUN_6f0befa0＝push 2→FUN_6f0bf2f0 清位镜像→尾跳 [vt+0xf0]；vt+0xf0 基体 FUN_6f0befd0＝
#     「arg bit0 变 ∧ [0x6fbb9d98]==this ∧ FUN_6f0be360(this,1)==0→cca0(0,0,0) 自动失焦」＋恒
#     FUN_6f0be4f0（0x40090068 事件 fire：FUN_6f0566d0 查询→[0x6fb664c4] 门→[vt+0x10] 槽4 广播
#     0x6fb664bc）＋slot66；四类 vt+0xac/vt+0xb0 同值（0x6f0beed0/0x6f0befa0）/vt+0xf0 分派
#     {CButtonFrame/CTextArea=0x6f0befd0, CSlider=0x6f0ab310, CScrollBar=0x6f0abb70}/vt+0xf4 四类同
#     0x6f0bf010（=[vt+0x108] 槽66）；CButtonFrame vt+0x108=FUN_6f0aadd0＝按钮纹理状态索引选择器
#     （外态 [ebp-8]=0x67（域A bit2 置∨域B bit9 清）／0x66（bit2∧bit9）；内态 [ebp-4]=0x65（域A
#     bit0 清=禁用）／0x64（焦点 bit1∧bit4∧域B bit0）；取样 FUN_6f186590(ebx, &[ebp-8], 1|2, 0)；
#     取样源 FUN_6f0a3300）＝焦点位可见效应＝状态索引组合域（位语义名沿留不越证）。
#   ⑤面五 E 节：Shift 反向遍历（FDF 域）销案核（R179 沿留「不造」对合维持）——主臂带
#     [0x6f09b5f0,0x6f09b760) call 全清单 19 站＝零 FUN_6f14d8b0（E-0068④ win32 域修饰键探针）零
#     IAT 间接调用；Tab 臂/9d50/9cb0/9a70 四体零修饰键探针；FDF 焦点属性 token 派发恰 5 臂（def+0x80/
#     0xb4/0xa0/0xa4/0x54＝SetAllPoints/Push/Default/Current/DecorateFileNames，增补八 D1 复验）＝
#     属性域无 Shift/反向 token（E-0069 全集零 Shift 属性在档）；环步进无方向参（零 push thiscall
#     复验＋步进唯 +4 正向＝事实㉞既档）⇒ FDF 帧域静态无反向遍历支持＝销案；E-0094 win32 域
#     Shift=backward（sibling_walk 倒退选小，E-0094 写码收口在档）＝两域不混用维持。
# 用法：
#   python -I evidence/parsers/probe_e0325l_tabring_ev.py <Game.dll> [--write|--check]
#   缺省只打印 PASS/FAIL；--write 全 PASS 时写 evidence/summaries/e0325l-tabring-ev.txt；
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
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0325l-tabring-ev.txt"))

# ①解析站（面一 A）
VA_RESOLVER = 0x6F091430
VA_RESOLVER_END = 0x6F091487
VA_RES_HOST = 0x6F090750
VA_RES_HOST_END = 0x6F0907EF
VA_LOOKUP = 0x6F09EF40
VA_APPLY = 0x6F092A90
VA_WALKER = 0x6F095A50
# ②环边原语（面二 B）
VA_D040 = 0x6F09D040
VA_D040_END = 0x6F09D2A8
VA_C8C0 = 0x6F09C8C0
VA_B330 = 0x6F09B330
VA_AE00 = 0x6F09AE00
# ③成员写入站（面三 C）
VA_A670 = 0x6F09A670
VA_A4F0 = 0x6F09A4F0
VA_A4F0_END = 0x6F09A50A
VA_8890 = 0x6F098890
VA_8890_END = 0x6F0988DE
VA_C170 = 0x6F09C170
VA_C170_END = 0x6F09C2D0
VA_CD80 = 0x6F09CD80
VA_CD80_END = 0x6F09CE28
VA_BF80 = 0x6F09BF80
VA_C760 = 0x6F09C760
VA_C760_END = 0x6F09C7BF
VA_CCA0 = 0x6F09CCA0
VA_A5A0 = 0x6F09A5A0
# ④按钮焦点面（面四 D）
VA_SET_A = 0x6F0BE2D0
VA_CLR_A = 0x6F0BF2F0
VA_CLR_B = 0x6F0BF320
VA_S44 = 0x6F0BEFA0
VA_NOTIFY_F0 = 0x6F0BEFD0
VA_NOTIFY_F4 = 0x6F0BF010
VA_REFRESH = 0x6F0BE4F0
VA_SLOT66 = 0x6F0AADD0
VA_SLOT66_END = 0x6F0AAE81
VT_BTN = 0x6F95B318
VT_SLIDER = 0x6F95B468
VT_SCROLLBAR = 0x6F95B5C8
VT_TEXTAREA = 0x6F95C610
# ⑤Shift 销案（面五 E）
VA_MAIN_ARM = 0x6F09B5F0
VA_MAIN_ARM_END = 0x6F09B760
VA_TABBODY = 0x6F09BDB0
VA_TABBODY_END = 0x6F09BE2A
VA_MODPROBE = 0x6F14D8B0


def seq(dis, lo, hi):
    return list(dis.md.disasm(dis.pe.read(lo, hi - lo), lo))


def ops_at(dis, va, n):
    return [(i.mnemonic, i.op_str) for i in seq(dis, va, va + n * 16)][:n]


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


def body_calls(pe, dis, lo, hi):
    """体 [lo,hi) 内全部 call 站 (site, target_str)。"""
    out = []
    for i in seq(dis, lo, hi):
        if i.mnemonic == "call":
            out.append((i.address, i.op_str))
    return out


def int3_end(pe, va):
    """[va, 第一段 int3) 的近似体界（0xCC 首字节地址）。"""
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name != ".text":
            continue
        lo_va = pe.base + vaddr
        blob = pe.raw[rawptr:rawptr + rawsize]
        if va < lo_va or va >= lo_va + len(blob):
            continue
        k = va - lo_va
        while k < len(blob):
            if blob[k] == 0xCC:
                return lo_va + k
            k += 1
    return None


def write_station_scan(pe, dis, lo, hi):
    """capstone 线性（skipdata）扫 [lo,hi) 内 +0xb0 写站（mov/or/and/xor，内存为目的）。"""
    from capstone import Cs, CS_ARCH_X86, CS_MODE_32
    md = Cs(CS_ARCH_X86, CS_MODE_32)
    md.skipdata = True
    WR = {"mov", "or", "and", "xor"}
    out = []
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name != ".text":
            continue
        lo_va = pe.base + vaddr
        blob = pe.raw[rawptr:rawptr + rawsize]
        a = max(lo, lo_va) - lo_va
        b = min(hi, lo_va + len(blob)) - lo_va
        if a >= b:
            continue
        for i in md.disasm(blob[a:b], lo_va + a):
            if i.mnemonic in WR and i.op_str.startswith(("dword ptr [", "byte ptr [", "word ptr [")) \
                    and "+ 0xb0]" in i.op_str:
                out.append((i.address, i.mnemonic, i.op_str))
    return out


def section_resolver(rep, pe, dis):
    rep.head("\n## A. TabFocusNext 注册记录链运行期解析站（FUN_6f091430＋宿主 FUN_6f090750）")
    ins = ops_at(dis, VA_RESOLVER, 4)
    rep.check(ins == [("push", "esi"), ("mov", "esi, dword ptr [ecx + 8]"), ("test", "esi, esi"),
                      ("jle", "0x6f091485")] and ops_at(dis, VA_RESOLVER_END, 1) == [("int3", "")],
              "A1 ★解析站体界 [0x6f091430,0x6f091487)＋头＝esi=[ecx+8] 首端门（jle 即退）", str(ins))
    rep.check(ops_at(dis, 0x6F091440, 3) == [("mov", "ecx, dword ptr [esi + 8]"), ("test", "ecx, ecx"),
                                             ("je", "0x6f09147d")],
              "A2 记录门1＝[n+8] 目标名指针非零（je 0x6f09147d 跳过）", "")
    rep.check(ops_at(dis, 0x6F091447, 2) == [("cmp", "byte ptr [ecx], 0"), ("je", "0x6f09147d")]
              and ops_at(dis, 0x6F09144C, 3) == [("mov", "eax, dword ptr [esi + 0xc]"),
                                                 ("test", "eax, eax"), ("je", "0x6f09147d")]
              and ops_at(dis, 0x6F091453, 2) == [("cmp", "byte ptr [eax], 0"), ("je", "0x6f09147d")],
              "A3 记录门2..4＝目标名/自身名首字节非零＋[n+0xc] 自身名指针非零（空名/缺名记录跳过）", "")
    rep.check(ops_at(dis, 0x6F091458, 5) == [("mov", "edx, dword ptr [esi + 0x10]"), ("call", hex(VA_LOOKUP)),
                                             ("mov", "edx, dword ptr [esi + 0x10]"), ("mov", "edi, eax"),
                                             ("mov", "ecx, dword ptr [esi + 0xc]")]
              and ops_at(dis, 0x6F091468, 1) == [("call", hex(VA_LOOKUP))],
              "A4 ★双查名＝FUN_6f09ef40×2（edx=[n+0x10] scope 透传；1=目标名→edi / 2=自身名→eax）",
              "")
    rep.check(ops_at(dis, 0x6F09146D, 5) == [("test", "edi, edi"), ("je", "0x6f09147d"), ("test", "eax, eax"),
                                             ("je", "0x6f09147d"), ("push", "eax")]
              and ops_at(dis, 0x6F091476, 2) == [("mov", "ecx, edi"), ("call", hex(VA_D040))],
              "A5 ★双非空→FUN_6f09d040(目标帧 edi, 自身帧 eax)（0x6f091478）＝环边挂接＋环重排", "")
    rep.check(ops_at(dis, 0x6F09147D, 3) == [("mov", "esi, dword ptr [esi + 4]"), ("test", "esi, esi"),
                                             ("jg", "0x6f091440")],
              "A6 步进＝esi=[n+4]（jg 续＝id 链正向遍历）", "")
    rep.check(ops_at(dis, 0x6F0907B4, 2) == [("mov", "ecx, esi"), ("call", hex(VA_RESOLVER))]
              and ops_at(dis, 0x6F09079E, 1) == [("mov", "esi, dword ptr [ebp + 0x14]")]
              and ops_at(dis, VA_RES_HOST_END, 1) == [("int3", "")],
              "A7 ★宿主 FUN_6f090750（实例化尾 [0x6f090750,0x6f0907ef)）＝esi=[ebp+0x14]=arg4→"
              "mov ecx,esi 传解析站（0x6f0907b6）", "")
    cl = e8_callers(pe, VA_RES_HOST)
    hosts = {hex(s): hex(host_of_cov(pe, dis, s) or 0) for s in cl}
    rep.check(cl == [0x6F090A27, 0x6F094561, 0x6F094586, 0x6F0957E1, 0x6F095D4D]
              and hosts["0x6f090a27"] == "0x6f0909c0" and hosts["0x6f094561"] == "0x6f094510"
              and hosts["0x6f094586"] == "0x6f094510" and hosts["0x6f0957e1"] == "0x6f0957b0"
              and hosts["0x6f095d4d"] == "0x6f095cb0",
              "A8 ★090750 callers 恰 5＝0x6f0909c0 子屏递归工厂（E-0013 工厂链在档）/0x6f094510 DIALOG "
              "apply×2（hudbd 表项 20）/0x6f0957b0 FRAME apply 子帧实例化趟/FUN_6f095cb0",
              str(hosts))
    rep.check(ops_at(dis, 0x6F0907AC, 4) == [("push", "esi"), ("push", "ebx"), ("push", "edi"),
                                             ("call", hex(VA_WALKER))]
              and ops_at(dis, 0x6F0907BB, 4) == [("push", "dword ptr [ebp - 4]"),
                                                 ("mov", "eax, dword ptr [ebx]"), ("mov", "ecx, ebx"),
                                                 ("push", "edi")]
              and ops_at(dis, 0x6F0907C3, 1) == [("call", "dword ptr [eax + 0xdc]")]
              and ops_at(dis, 0x6F0907C9, 2) == [("test", "eax, eax"), ("jne", "0x6f0907e4")]
              and ops_at(dis, 0x6F0907CD, 3) == [("mov", "eax, dword ptr [ebx]"), ("mov", "ecx, ebx"),
                                                 ("push", "1")]
              and ops_at(dis, 0x6F0907D3, 1) == [("call", "dword ptr [eax + 0xd8]")],
              "A9 ★090750 尾序＝FUN_6f095a50(走查器 arg3=[ebp+0x14])→FUN_6f091430→[eax+0xdc] 槽55"
              "→slot54([eax+0xd8]) push 1 显（slot55 返 0 支）", "")
    rep.check(ops_at(dis, 0x6F092B6D, 3) == [("mov", "dword ptr [ebx], 0"), ("mov", "edx, ebx"),
                                             ("mov", "dword ptr [ebx + 4], 0")]
              and ops_at(dis, 0x6F092B7E, 3) == [("mov", "edx, dword ptr [ebp + 0x10]"), ("xor", "ebx, ebx"),
                                                 ("add", "edx, 4")],
              "A10 apply 侧尾插＝新记录 {+0=0, +4=0}（edx=记录；分配失败支 edx=&[arg3+4]）"
              "（增补九 B5-B9 复验基点）", "")
    rep.check(ops_at(dis, 0x6F092BBF, 2) == [("mov", "ecx, dword ptr [eax + 4]"), ("mov", "dword ptr [edx], ecx")]
              and ops_at(dis, 0x6F092BC7, 4) == [("mov", "dword ptr [edx + 4], eax"),
                                                 ("mov", "eax, dword ptr [ebp + 0x10]"),
                                                 ("mov", "dword ptr [ecx + 4], ebx"),
                                                 ("lea", "ecx, [esi + 0x1c]")]
              and ops_at(dis, 0x6F092BD3, 1) == [("mov", "dword ptr [eax + 4], edx")],
              "A11 ★apply 链形＝[arg3+4] 端槽 splice（新记录+0=[arg3+4] 旧端值/[arg3+4]=新记录/"
              "[旧端+4]=新记录）＝arg3 端槽写站 0x6f092bd3；消费首端=[arg4+8]（A1）＝双端指针容器"
              "{arg+4 一端, arg+8 首端, node+0 prev/+4 next}（arg3==arg4 同对象＝A12/A13 plumb）", "")
    rep.check(ops_at(dis, 0x6F095A94, 4) == [("push", "dword ptr [ebp + 0x10]"),
                                             ("mov", "edx, dword ptr [ebp + 0xc]"),
                                             ("push", "dword ptr [ebp + 8]"),
                                             ("push", "dword ptr [ebp - 4]")]
              and ops_at(dis, 0x6F095AA0, 1) == [("call", "dword ptr [ebp - 8]")],
              "A12 ★走查器 FUN_6f095a50 尾派发＝arg3([ebp+0x10]) 原样透传型处理器（PTR_LAB 0x6f95a4a0）",
              "")
    rep.check(ops_at(dis, 0x6F09079E, 1) == [("mov", "esi, dword ptr [ebp + 0x14]")]
              and ops_at(dis, 0x6F0907AC, 1) == [("push", "esi")]
              and ops_at(dis, 0x6F0907B4, 1) == [("mov", "ecx, esi")],
              "A13 ★plumb 对合＝090750 esi=[ebp+0x14]→push esi（095a50 arg3→apply arg3）与 mov ecx,esi"
              "（1430 ecx）同源＝同对象 O（apply 尾插端 [O+4]／消费首端 [O+8]＝同链双端）", "")


def section_d040(rep, pe, dis):
    rep.head("\n## B. 环边插入原语（FUN_6f09d040 三支＋FUN_6f09c8c0 重排＋槽55 成对形）")
    rep.check(ops_at(dis, VA_D040_END, 1) == [("int3", "")],
              "B1 FUN_6f09d040 体界 [0x6f09d040,0x6f09d2a8)（int3 收尾）", "")
    rep.check(ops_at(dis, 0x6F09D044, 3) == [("mov", "eax, dword ptr [0x6fb66344]"),
                                             ("mov", "dword ptr [ebp - 4], ecx"), ("test", "eax, eax")]
              and ops_at(dis, 0x6F09D054, 4) == [("mov", "eax, dword ptr [0x6fb66340]"), ("xor", "edx, edx"),
                                                 ("push", "ebx"), ("mov", "ebx, dword ptr [ebp + 8]")]
              and ops_at(dis, 0x6F09D060, 6) == [("mov", "eax, dword ptr [eax]"), ("push", "edi"),
                                                 ("lea", "edi, [ecx + 0x3c]"),
                                                 ("mov", "eax, dword ptr [eax + 4]"), ("test", "eax, eax"),
                                                 ("cmovle", "eax, edx")]
              and ops_at(dis, 0x6F09D06E, 3) == [("add", "ebx, 0x3c"), ("mov", "dword ptr [ebp + 8], ebx"),
                                                 ("lea", "esi, [eax + 8]")],
              "B2 门＝[0x6fb66344]>0/desc=[[0x6fb66340]][0]/S2=desc[+4] cmovle（增补八 A2 同构）＋"
              "edi=this+0x3c/ebx=arg+0x3c（arg 零容错存 [ebp+8]）", "")
    rep.check(ops_at(dis, 0x6F09D156, 3) == [("mov", "ecx, esi"), ("mov", "dword ptr [esi + 4], edx"),
                                             ("call", hex(VA_C8C0))]
              and ops_at(dis, 0x6F09D1CC, 3) == [("mov", "ecx, esi"), ("mov", "dword ptr [eax], edx"),
                                                 ("call", hex(VA_C8C0))],
              "B3 支1/2＝splice 尾 call FUN_6f09c8c0（0x6f09d15b/0x6f09d1d0）＝未入环/半入环两支全重排",
              "")
    rep.check(ops_at(dis, 0x6F09D1DE, 4) == [("mov", "ecx, esi"), ("test", "eax, eax"),
                                             ("jne", "0x6f09d1fd"), ("push", "edi")]
              and ops_at(dis, 0x6F09D1E5, 4) == [("push", "1"), ("push", "ebx"), ("call", hex(VA_AE00)),
                                                 ("mov", "ecx, esi")]
              and ops_at(dis, 0x6F09D1EF, 1) == [("call", hex(VA_C8C0))],
              "B4 支3a＝B 未入环→FUN_6f09ae00(edi,1,ebx)→c8c0（0x6f09d1ef）", "")
    rep.check(ops_at(dis, 0x6F09D1FD, 3) == [("mov", "eax, dword ptr [ebx + 0xc]"),
                                             ("cmp", "eax, dword ptr [edi + 0xc]"), ("jae", "0x6f09d21e")]
              and ops_at(dis, 0x6F09D205, 4) == [("push", "ebx"), ("push", "2"), ("push", "edi"),
                                                 ("call", hex(VA_AE00))],
              "B5 ★支3b 序门＝[B+0xc] vs [A+0xc]（Tab 序号域比较，0x6f09d1fd）：B 序<A 序→FUN_6f09ae00"
              "(A,2,B)→c8c0", "")
    rep.check(ops_at(dis, 0x6F09D21E, 2) == [("push", "edi"), ("call", hex(VA_B330))]
              and ops_at(dis, 0x6F09D284, 4) == [("push", "eax"), ("mov", "ecx, esi"),
                                                 ("mov", "dword ptr [esi + 4], edx"),
                                                 ("call", hex(VA_B330))]
              and ops_at(dis, 0x6F09D298, 2) == [("mov", "ecx, esi"), ("call", hex(VA_C8C0))],
              "B6 支3c＝B 序≥A 序→FUN_6f09b330 后继环走查插入（0x6f09d21e/0x6f09d28a 两查）→c8c0"
              "（0x6f09d29a）", "")
    rep.check(ops_at(dis, 0x6F09C8C7, 6) == [("mov", "eax, dword ptr [esi + 8]"), ("mov", "edx, 1"),
                                             ("test", "eax, eax"), ("jle", "0x6f09c8e1"),
                                             ("mov", "dword ptr [eax + 0xc], edx"), ("inc", "edx")]
              and ops_at(dis, 0x6F09C8D7, 3) == [("mov", "ecx, dword ptr [esi]"),
                                                 ("mov", "eax, dword ptr [ecx + eax + 4]"),
                                                 ("test", "eax, eax")],
              "B7 ★FUN_6f09c8c0 重排＝node+0xc＝1,2,3…（[esi+8] 头起→步进 [B+n+4] jg；E-0061 机制面"
              "逐指令坐实）", "")
    rep.check(ops_at(dis, 0x6F2B850D, 4) == [("push", "dword ptr [esi + 0x2ec]"),
                                             ("mov", "ecx, dword ptr [esi + 0x2e4]"),
                                             ("call", hex(VA_D040)), ("push", "dword ptr [esi + 0x348]")]
              and ops_at(dis, 0x6F2B8524, 3) == [("mov", "ecx, dword ptr [esi + 0x2ec]"),
                                                 ("call", hex(VA_D040)),
                                                 ("push", "dword ptr [esi + 0x34c]")]
              and ops_at(dis, 0x6F2B8535, 2) == [("mov", "ecx, dword ptr [esi + 0x348]"),
                                                 ("call", hex(VA_D040))],
              "B8 ★槽55 尾成对形样例（0x6f2b8519/852a/853b）＝push [esi+off]; mov ecx,[esi+prev]; "
              "call d040 链式接力＝ecx=前帧/arg=后帧 逐边建环", "")
    ca = e8_callers(pe, VA_D040)
    in_resolver = 0x6F091478 in ca
    lan = {"0x6f2bda90": [0x6F2BDD26, 0x6F2BDD37], "0x6f2bcd60": [0x6F2BD404, 0x6F2BD415],
           "0x6f2bdd90": [0x6F2BE08B, 0x6F2BE09C], "0x6f2be0e0": [0x6F2BE23D, 0x6F2BE24E]}
    ok = len(ca) == 35 and in_resolver and all(all(x in ca for x in v) for v in lan.values())
    rep.check(ok,
              "B9 ★d040 callers 恰 35＝0x6f091478（解析站体内）＋34 站屏带/对局带成对链（在档 slot55 锚"
              "区间归类＝LMCreate 0x6f2bda90 窻 2/Chatroom 0x6f2bcd60 窻 2/LMJoin 0x6f2bdd90 窻 2/"
              "LMLoad 0x6f2be0e0 窻 2＝四 LAN 屏 slot55 尾逐边建环）", str(len(ca)))
    rep.check(ops_at(dis, VA_B330 + 6, 4) == [("test", "edx, edx"), ("je", "0x6f09b34c"),
                                              ("mov", "eax, dword ptr [ecx]"), ("xor", "ecx, ecx")]
              and ops_at(dis, 0x6F09B33E, 3) == [("add", "eax, edx"),
                                                 ("mov", "eax, dword ptr [eax + 4]"),
                                                 ("test", "eax, eax")],
              "B10 FUN_6f09b330 环侧表查找＝[ecx]+arg→+4 cmovle→0（增补八 A8e 复验；arg 零支 lea "
              "[ecx+4]）", "")
def section_membership(rep, pe, dis):
    rep.head("\n## C. TABFOCUSNODE 成员写入站全谱＋+0xb0 写站普查（环构建时机五路）")
    ca = e8_callers(pe, VA_A670)
    rep.check(ca == [0x6F09A4FD, 0x6F09C00F, 0x6F09C28F, 0x6F09C7B4],
              "C1 ★FUN_6f09a670（通用哈希插入原语）callers 恰 4（增补七既档站址复验）",
              str([hex(x) for x in ca]))
    rep.check(0x6F09A4FD - VA_A4F0 < VA_A4F0_END - VA_A4F0
              and VA_A4F0 <= 0x6F09C00F < int3_end(pe, VA_BF80)
              and VA_C170 <= 0x6F09C28F < VA_C170 + 2547
              and VA_C760 <= 0x6F09C7B4 < VA_C760_END,
              "C2 ★四站宿主＝FUN_6f09a4f0 wrapper [0x6f09a4f0,0x6f09a50a)／FUN_6f09bf80 槽26 体／"
              "FUN_6f09c170 槽25 体（E-0055 extent 2547B）／FUN_6f09c760〔增补八勘正②复验〕", "")
    rep.check(e8_callers(pe, VA_A4F0) == [],
              "C3 FUN_6f09a4f0 wrapper E8 callers 零＝vtable/间接候选（登记面，非行为站）", "")
    rep.check(ops_at(dis, 0x6F0988CA, 5) == [("push", "0"), ("push", "-2"), ("push", "0x6fb7ccc0"),
                                             ("push", "eax"), ("call", "0x6f1205ce")]
              and ops_at(dis, VA_8890_END, 1) == [("int3", "")],
              "C4 ★FUN_6f098890＝TABFOCUSNODE free（池 tag 0x6fb7ccc0 站 0x6f0988ce→Storm free "
              "0x6f1205ce；体界 [0x6f098890,0x6f0988de)；E-0061 逐指令坐实）", "")
    rep.check(e8_callers(pe, VA_8890) == [0x6F09BFA0, 0x6F09C272],
              "C5 8890 callers 恰 2＝0x6f09bfa0∈FUN_6f09bf80（槽26 拆除重建）＋0x6f09c272∈FUN_6f09c170"
              "（槽25 装上下文）", str([hex(x) for x in e8_callers(pe, VA_8890)]))
    rep.check(e8_callers(pe, VA_C170) == [0x6F0998EB, 0x6F09BB11],
              "C6 ★FUN_6f09c170 callers 恰 2＝0x6f0998eb∈FUN_6f0998e0 尾（TabFocusPush 通道，E-0055）"
              "＋0x6f09bb11∈FUN_6f09bb60（按下 helper，增补七 K15c）",
              str([hex(x) for x in e8_callers(pe, VA_C170)]))
    rep.check(ops_at(dis, 0x6F09C270, 2) == [("mov", "ecx, edx"), ("call", hex(VA_8890))]
              and ops_at(dis, 0x6F09C28D, 3) == [("push", "esi"), ("push", "edi"),
                                                 ("call", hex(VA_A670))]
              and ops_at(dis, 0x6F09C29B, 4) == [("push", "0"), ("mov", "ecx, eax"),
                                                 ("call", hex(VA_A5A0)), ("lea", "ecx, [ebx + 8]")]
              and ops_at(dis, 0x6F09C2A7, 1) == [("call", hex(VA_C8C0))]
              and ops_at(dis, 0x6F09C2AC, 1) == [("mov", "ecx, dword ptr [0x6fbb9d98]")]
              and ops_at(dis, 0x6F09C2BF, 1) == [("call", hex(VA_CCA0))],
              "C7 ★槽25 装上下文序列＝FUN_6f098890（清 TABFOCUSNODE 链，ecx=edx）→FUN_6f09a670 循环"
              "（ecx=[ebx+0x14] 容器）→FUN_6f09a5a0(0)（释放＝增补八勘正①语义）→FUN_6f09c8c0"
              "（ecx=[ebx+8] 重排）→读 [0x6fbb9d98]→FUN_6f09cca0 清焦（0x6f09c2bf）", "")
    rep.check(ops_at(dis, 0x6F09BF9E, 2) == [("mov", "ecx, esi"), ("call", hex(VA_8890))]
              and ops_at(dis, 0x6F09CE14, 3) == [("add", "eax, 0x3c"), ("mov", "ecx, ebx"),
                                                 ("mov", "dword ptr [esi + 4], eax")]
              and ops_at(dis, 0x6F09CE1C, 1) == [("call", hex(VA_C8C0))],
              "C8 ★环首搬移 FUN_6f09cd80 尾＝[esi+4]=this+0x3c→FUN_6f09c8c0（ecx=ebx=[S2+8] 头槽）"
              "（0x6f09ce1c）＝搬移后全环重排；FUN_6f09bf80 头＝FUN_6f098890（0x6f09bfa0）拆除重建",
              "")
    rep.check(e8_callers(pe, VA_CD80) == [0x6F092B1E, 0x6F2BFBEA, 0x6F38CED0],
              "C9 FUN_6f09cd80 callers 恰 3 复验（增补八 D2h：apply TabFocusDefault 臂＋屏带 2）",
              str([hex(x) for x in e8_callers(pe, VA_CD80)]))
    rep.check(ops_at(dis, 0x6F09C7AA, 3) == [("mov", "dword ptr [esi + 0x64], edi"),
                                             ("mov", "ecx, ebx"), ("add", "esi, 0x4c")]
              and ops_at(dis, 0x6F09C7B2, 3) == [("push", "edi"), ("push", "esi"),
                                                 ("call", hex(VA_A670))]
              and ops_at(dis, 0x6F09C76E, 1) == [("call", "0x6f09de10")],
              "C10 FUN_6f09c760（快捷键注册支）序＝FUN_6f09de10 注销→[esi+0x64]=edi→FUN_6f09a670"
              "（ecx=ebx=容器+0x14 表，arg=this+0x4c, edi）（增补八 D5b/勘正②复验）", "")
    stations = write_station_scan(pe, dis, 0x6F090000, 0x6F0B0000)
    addrs = [a for a, _, _ in stations]
    expect = [0x6F0971B9, 0x6F09912D, 0x6F0995E8, 0x6F099637, 0x6F0998E0, 0x6F099900,
              0x6F09A330, 0x6F09B991, 0x6F09BB16, 0x6F09D331, 0x6F09D3B1, 0x6F09D460,
              0x6F0A1FF2, 0x6F0A202F, 0x6F0A21C2, 0x6F0A222C]
    rep.check(addrs == expect,
              "C11 ★帧带 [0x6f090000,0x6f0b0000) +0xb0 写站恰 16（capstone 全带线性）＝0x6f0971b9"
              "(∈FUN_6f097050)/0x6f09912d(拆除体 and 0xffffffef 在档站复验)/0x6f0995e8(槽9 渲染域 "
              "bit5 RMW)/0x6f099637(∈FUN_6f099610)/0x6f0998e0(or 0x10)/0x6f099900(and 0xffffffef "
              "∈FUN_6f0996e0)/0x6f09a330(∈FUN_6f09a080)/0x6f09b991(and ∈FUN_6f09b960 拆除助手)/"
              "0x6f09bb16(or 0x10 ∈FUN_6f09bb60)/0x6f09d331+0x6f09d3b1(xor ∈FUN_6f09d2b0/6f09d3a0)"
              "/0x6f09d460(mov RMW＝FUN_6f09d450 bit0 清级联)/0x6f0a1ff2(or 8 ∈FUN_6f0a1f80)/"
              "0x6f0a202f(mov)/0x6f0a21c2+0x6f0a222c(xor/mov ∈FUN_6f0a20f0)",
              str([(hex(a), m) for a, m, _ in stations]))
    imm_set = sorted({s for _, m, o in stations if m in ("or", "and")
                      for s in [int(o.rsplit(", ", 1)[1], 0)]})
    rep.check(imm_set == [0x8, 0x10, 0xFFFFFFEF],
              "C12 ★位1（0x2）帧带专写站零＝imm 形写方仅 {or 0x10 bit4×2, or 8 bit3, and "
              "0xffffffef bit4 清×3}；低两位写方仅 0x6f09d460（bit0 清 RMW）＋xor 值变形＋mov 全覆写"
              "＝位级归属沿留（R180 沿留2 收窄）", str([hex(x) for x in imm_set]))
    allst = write_station_scan(pe, dis, 0x6F000000, 0x6FBA0000)
    rep.check(len(allst) == 249 and len(allst) - len(stations) == 233,
              "C13 全 .text +0xb0 写站 249（帧带 16＋带外 233）＝多域同偏移坐实（增补九沿留2 普查化）",
              "%d/%d" % (len(allst), len(allst) - len(stations)))


def section_button(rep, pe, dis):
    rep.head("\n## D. 按钮焦点态通知链与状态索引（CButtonFrame 焦点面）")
    rep.check(ops_at(dis, VA_SET_A + 3, 8) == [("mov", "eax, dword ptr [ecx + 0x1d4]"),
                                               ("mov", "edx, dword ptr [ecx + 0x1d8]"),
                                               ("or", "edx, eax"),
                                               ("or", "edx, dword ptr [ebp + 8]"),
                                               ("mov", "dword ptr [ecx + 0x1d4], edx"),
                                               ("xor", "edx, eax"), ("je", "0x6f0be2fa"),
                                               ("mov", "eax, dword ptr [ecx]")]
              and ops_at(dis, 0x6F0BE2F4, 1) == [("jmp", "dword ptr [eax + 0xf0]")],
              "D1 ★域A setter FUN_6f0be2d0＝只-OR 合并 +0x1d4（通知屏蔽域 +0x1d8 or 入）＋值变化尾跳 "
              "[vt+0xf0]（edx=变化位）（E-0061 通知槽逐指令坐实）", "")
    rep.check(ops_at(dis, VA_CLR_A + 3, 8) == [("mov", "edx, dword ptr [ebp + 8]"),
                                               ("mov", "eax, dword ptr [ecx + 0x1d4]"), ("not", "edx"),
                                               ("and", "edx, eax"),
                                               ("or", "edx, dword ptr [ecx + 0x1d8]"),
                                               ("mov", "dword ptr [ecx + 0x1d4], edx"),
                                               ("xor", "edx, eax"), ("je", "0x6f0bf31c")]
              and ops_at(dis, 0x6F0BF316, 1) == [("jmp", "dword ptr [eax + 0xf0]")]
              and ops_at(dis, 0x6F0BF346, 1) == [("jmp", "dword ptr [eax + 0xf4]")],
              "D2 ★清位镜像 FUN_6f0bf2f0＝not/and +0x1d4＋值变化尾跳 [vt+0xf0]；FUN_6f0bf320＝域B "
              "(+0x1cc) 镜像→[vt+0xf4]", "")
    rep.check(ops_at(dis, VA_S44, 2) == [("push", "2"), ("call", hex(VA_CLR_A))]
              and ops_at(dis, VA_S44 + 7, 1) == [("ret", "")],
              "D3 ★槽44 FUN_6f0befa0＝push 2→FUN_6f0bf2f0（清域A bit1）→ret＝defocus＝清位＋通知",
              "")
    vt = {n: (pe.u32(v + 0xAC), pe.u32(v + 0xB0), pe.u32(v + 0xF0), pe.u32(v + 0xF4), pe.u32(v + 0x108))
          for n, v in (("CButtonFrame", VT_BTN), ("CSlider", VT_SLIDER),
                       ("CScrollBar", VT_SCROLLBAR), ("CTextArea", VT_TEXTAREA))}
    rep.check(all(v[0] == 0x6F0BEED0 and v[1] == 0x6F0BEFA0 and v[3] == 0x6F0BF010 for v in vt.values())
              and vt["CButtonFrame"][2] == 0x6F0BEFD0 and vt["CTextArea"][2] == 0x6F0BEFD0
              and vt["CSlider"][2] == 0x6F0AB310 and vt["CScrollBar"][2] == 0x6F0ABB70,
              "D4 ★四类 vt+0xac/vt+0xb0/vt+0xf4 同值（0x6f0beed0/0x6f0befa0/0x6f0bf010）＋vt+0xf0 "
              "分派 {CButtonFrame/CTextArea=0x6f0befd0, CSlider=0x6f0ab310, CScrollBar=0x6f0abb70}"
              "＝槽43/44 基座同源（R177 普查对合）＋域通知分派表", str({k: [hex(x) for x in v] for k, v in vt.items()}))
    rep.check(ops_at(dis, VA_NOTIFY_F0 + 3, 6) == [("test", "byte ptr [ebp + 8], 1"), ("push", "esi"),
                                                   ("mov", "esi, ecx"), ("je", "0x6f0beff9"),
                                                   ("cmp", "dword ptr [0x6fbb9d98], esi"),
                                                   ("jne", "0x6f0beff9")]
              and ops_at(dis, 0x6F0BEFE4, 3) == [("push", "1"), ("call", hex(0x6F0BE360)),
                                                 ("test", "eax, eax")]
              and ops_at(dis, 0x6F0BEFEF, 4) == [("push", "eax"), ("push", "eax"), ("push", "eax"),
                                                 ("mov", "ecx, esi")]
              and ops_at(dis, 0x6F0BEFF4, 1) == [("call", hex(VA_CCA0))]
              and ops_at(dis, 0x6F0BEFF9, 4) == [("mov", "ecx, esi"), ("call", hex(VA_REFRESH)),
                                                 ("mov", "eax, dword ptr [esi]"), ("mov", "ecx, esi")]
              and ops_at(dis, 0x6F0BF004, 1) == [("call", "dword ptr [eax + 0x108]")],
              "D5 ★vt+0xf0 基体 FUN_6f0befd0＝arg bit0 变 ∧ [0x6fbb9d98]==this ∧ FUN_6f0be360(this,1)"
              "==0→FUN_6f09cca0(0,0,0) 自动失焦（0x6f0beff4）＋恒 FUN_6f0be4f0＋slot66 [vt+0x108]",
              "")
    rep.check(ops_at(dis, VA_REFRESH + 1, 4) == [("push", "0x40090068"), ("mov", "esi, ecx"),
                                                 ("call", "0x6f0566d0"),
                                                 ("mov", "edx, dword ptr [0x6fb664c4]")]
              and ops_at(dis, 0x6F0BE503, 4) == [("test", "eax, eax"), ("mov", "ecx, 0x40090068"),
                                                 ("cmovne", "edx, ecx"), ("mov", "ecx, esi")]
              and ops_at(dis, 0x6F0BE515, 3) == [("mov", "eax, dword ptr [esi]"),
                                                 ("push", "0x6fb664bc"),
                                                 ("call", "dword ptr [eax + 0x10]")],
              "D6 ★FUN_6f0be4f0＝0x40090068 事件 fire＝FUN_6f0566d0 查询→[0x6fb664c4] 事件门→"
              "[vt+0x10] 槽4 广播 0x6fb664bc＝域A 变化的状态通知站", "")
    rep.check(ops_at(dis, VA_SLOT66 + 0xA, 3) == [("call", "0x6f0bf4f0"), ("mov", "ecx, edi"),
                                                  ("call", "0x6f0a3300")]
              and ops_at(dis, VA_SLOT66_END, 1) == [("int3", "")],
              "D7 slot66 体界 [0x6f0aadd0,0x6f0aae81)＋头＝FUN_6f0bf4f0＋FUN_6f0a3300（取样源，零→跳过）",
              "")
    rep.check(ops_at(dis, 0x6F0AADF1, 5) == [("push", "4"), ("mov", "ecx, edi"),
                                             ("call", hex(0x6F0BE360)), ("push", "0x200"),
                                             ("mov", "ecx, edi")]
              and ops_at(dis, 0x6F0AAE0C, 3) == [("mov", "dword ptr [ebp - 8], 0x67"),
                                                 ("test", "eax, eax"), ("je", "0x6f0aae1e")]
              and ops_at(dis, 0x6F0AAE17, 1) == [("mov", "dword ptr [ebp - 8], 0x66")],
              "D8 ★slot66 外态＝域A bit2（be360,4）∧域B bit9（be380,0x200）：bit2 置∨bit9 清→[ebp-8]"
              "=0x67；bit2∧bit9→0x66", "")
    rep.check(ops_at(dis, 0x6F0AAE1E, 3) == [("mov", "esi, 1"), ("mov", "ecx, edi"), ("push", "esi")]
              and ops_at(dis, 0x6F0AAE2F, 2) == [("mov", "dword ptr [ebp - 4], 0x65"),
                                                 ("jmp", "0x6f0aae66")]
              and ops_at(dis, 0x6F0AAE38, 4) == [("push", "2"), ("mov", "ecx, edi"),
                                                 ("call", hex(0x6F0BE360)), ("test", "eax, eax")]
              and ops_at(dis, 0x6F0AAE45, 6) == [("push", "0x10"), ("mov", "ecx, edi"),
                                                 ("call", hex(0x6F0BE360)), ("test", "eax, eax"),
                                                 ("je", "0x6f0aae6b"), ("push", "1")]
              and ops_at(dis, 0x6F0AAE5F, 2) == [("mov", "dword ptr [ebp - 4], 0x64"),
                                                 ("mov", "esi, 2")]
              and ops_at(dis, 0x6F0AAE6B, 5) == [("push", "0"), ("push", "esi"),
                                                 ("lea", "edx, [ebp - 8]"), ("mov", "ecx, ebx"),
                                                 ("call", "0x6f186590")],
              "D9 ★slot66 内态＝域A bit0 清→0x65（禁用）；bit0 置∧焦点 bit1（be360,2）∧bit4（be360,"
              "0x10）∧域B bit0（be380,1）→0x64；取样 FUN_6f186590(ebx,&[ebp-8],1|2,0)＝焦点位可见效应"
              "＝状态索引组合域（位语义名沿留不越证）", "")
    rep.check(pe.u32(VT_BTN + 0x108) == VA_SLOT66,
              "D10 CButtonFrame vt+0x108（槽66）＝FUN_6f0aadd0（vt+0xf0 通知尾恒达＝焦点变化→状态索引"
              "重选→纹理取样）", hex(pe.u32(VT_BTN + 0x108)))


def section_shift(rep, pe, dis):
    rep.head("\n## E. Shift 反向遍历（FDF 域）销案核")
    calls = body_calls(pe, dis, VA_MAIN_ARM, VA_MAIN_ARM_END)
    direct = [(hex(a), o) for a, o in calls if o.startswith("0x")]
    expect_direct = ["0x6f099b70", "0x6f0576f0", "0x6f0576f0", "0x6f09bd80", "0x6f0576f0",
                     "0x6f09bdb0", "0x6f099b30", "0x6f099b70", "0x6f099b30", "0x6f0576f0",
                     "0x6f09bdb0", "0x6f099b30"]
    got_direct = [o for _, o in direct]
    rep.check(len(calls) == 19 and got_direct == expect_direct
              and not any("dword ptr [0x" in o for _, o in calls),
              "E1 ★主臂带 [0x6f09b5f0,0x6f09b760) call 恰 19（直接目标全列＝getter/模态查询/接管者/"
              "Tab 臂/键码查找/vtable 虚调）＝零 FUN_6f14d8b0（win32 域修饰键探针 E-0068④）零 IAT "
              "间接调用", str([(hex(a), o) for a, o in calls]))
    hits = {}
    for lo, hi, tag in ((VA_TABBODY, VA_TABBODY_END, "tabbody"), (0x6F099D50, 0x6F099DF8, "9d50"),
                        (0x6F099CB0, 0x6F099D44, "9cb0"), (0x6F099A70, 0x6F099AC0, "9a70")):
        cs = body_calls(pe, dis, lo, hi)
        bad = [(hex(a), o) for a, o in cs if o.startswith("0x") and int(o, 16) == VA_MODPROBE]
        hits[tag] = bad
    rep.check(all(not v for v in hits.values()),
              "E2 ★Tab 臂/9d50/9cb0/9a70 四体零修饰键探针（FUN_6f14d8b0 零命中）＝FDF 帧域 Tab 链无 "
              "Shift 判定站", str({k: v for k, v in hits.items() if v}))
    arm5 = [(0x6F073F12, 0x80), (0x6F073F21, 0xB4), (0x6F073F30, 0xA0), (0x6F073F3F, 0xA4),
            (0x6F073F4E, 0x54)]
    oks = []
    for a, off in arm5:
        m, o = ops_at(dis, a + 3, 1)[0]
        oks.append(m == "mov" and o == "dword ptr [eax + 0x%x], 1" % off)
    rep.check(all(oks),
              "E3 ★FDF 焦点属性 token 派发恰 5 臂（臂头 0x6f073f12/0x6f073f21/0x6f073f30/0x6f073f3f/"
              "0x6f073f4e＝mov eax,[ebp+0xc] 前奏；写站臂头+3＝mov [eax+0x80/0xb4/0xa0/0xa4/0x54],1＝"
              "SetAllPoints/Push/Default/Current/DecorateFileNames，增补八 D1 复验）＝属性域无 Shift/"
              "反向 token（E-0069 全集零 Shift 属性在档）", str(oks))
    rep.check(ops_at(dis, 0x6F09BDBE, 4) == [("cmp", "dword ptr [ebp + 8], 0"), ("mov", "ecx, esi"),
                                             ("je", "0x6f09bdcd"), ("call", "0x6f099d50")],
              "E4 ★环步进无方向参＝9d50/9cb0 调用站零 push thiscall 复验（增补九 C5 既档）＝步进唯 +4 "
              "正向（事实㉞既档）", "")
    rep.note("定谳（面五）：FDF 帧域 Tab 链无 Shift 判定站（E1/E2 零命中）＋属性域无反向 token（E3）"
             "＋环步进无方向参（E4）＋键码门既档（增补七 K11g：修饰键 VK 0x10/0x11/0x12→键码 0/1/2，"
             "Tab 恒 0x203 无修饰位）⇒ Shift+Tab ≡ Tab（FDF 帧域）＝反向遍历静态无支持＝R179「不造」"
             "对合维持＝销案。E-0094 win32 域 Shift=backward（sibling_walk FUN_6f14d190 倒退选小，"
             "E-0094 写码收口在档）＝两域不混用维持。")


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not args:
        print("usage: probe_e0325l_tabring_ev.py <Game.dll> [--write|--check]")
        return 2
    path = args[0]
    rep = Report()
    rep.head("# e0325l-tabring-ev.txt -- MENU-EV16 Tab 环构建全链＋注册记录解析站＋按钮焦点面＋Shift "
             "销案核（E-0325 增补十）")
    rep.note("# 生成：evidence/parsers/probe_e0325l_tabring_ev.py（确定性输出，零时间戳；"
             "纯 Game.dll 零 MPQ 档）")
    sha = hashlib.sha256(open(path, "rb").read()).hexdigest()
    rep.check(sha == GAME_DLL_SHA256, "Game.dll sha256 基线", sha)
    pe = PE(path)
    dis = Dis(pe)
    rep.check(pe.base == 0x6F000000, "映像基址", hex(pe.base))
    rep.section("A. TabFocusNext 注册记录链运行期解析站", lambda: section_resolver(rep, pe, dis))
    rep.section("B. 环边插入原语", lambda: section_d040(rep, pe, dis))
    rep.section("C. TABFOCUSNODE 成员写入站全谱", lambda: section_membership(rep, pe, dis))
    rep.section("D. 按钮焦点态通知链与状态索引", lambda: section_button(rep, pe, dis))
    rep.section("E. Shift 反向遍历销案核", lambda: section_shift(rep, pe, dis))
    rep.note("定谳（面一）：TabFocusNext 注册记录链消费者＝FUN_6f091430（解析站 [0x6f091430,0x6f091487)；"
             "唯一 caller 宿主＝FUN_6f090750 实例化尾 0x6f0907b6，callers 恰 5＝子屏递归工厂 0x6f0909c0/"
             "DIALOG apply 0x6f094510×2/FRAME apply 子帧趟 0x6f0957b0/FUN_6f095cb0）：逐记录四门"
             "（双名指针与首字节非零）→FUN_6f09ef40 双查名（edx=[n+0x10] scope 透传）→双非空→"
             "FUN_6f09d040(目标帧, 自身帧)＝环边挂接；空名/查名失败记录跳过（环边不建）。链形＝apply "
             "arg3 端槽尾插（0x6f092bd3）→消费首端 [arg+8]（0x6f091431）＝双端指针容器（arg3==arg4 "
             "同对象 plumb 在案）；node {+0 prev/+4 next/+8 目标名/+0xc 自身名/+0x10 scope}。时机＝帧"
             "实例化尾（090750：走查器→解析→槽55→slot54 显），非屏进入期。")
    rep.note("定谳（面二）：环边原语 FUN_6f09d040(A,B)＝A→B Tab 边插入三支（未入环 splice/半入环 splice/"
             "双入环序门：B 未入环 ae00(1)/[B+0xc]<[A+0xc] ae00(2)/B 序≥A 序 b330 后继走查插入）＋"
             "FUN_6f09c8c0 全环重排 node+0xc=1,2,3…；slot55 尾成对链式（ecx=前帧/arg=后帧）逐边建环＝"
             "d040 callers 恰 35（解析站 1＋屏带/对局带 34，四 LAN 屏 slot55 窻各 2 在档锚归类）。环构建"
             "时机五路＝slot55 尾步（B8/B9）/apply 注册记录实例化尾解析（A）/TabFocusPush 装上下文"
             "（c170＝8890 清+a670 环+re+重排+清焦）/槽26 拆除重建（bf80）/快捷键注册支（c760）。")
    rep.note("定谳（面三）：成员写入站全谱＝a670 4 站（a4f0 wrapper〔E8 零＝登记面〕/bf80/c170/c760）＋"
             "8890 free 2 站＋d040 35 站＋cd80 3 站；+0xb0 帧带写站恰 16（位1 专写站零＝位级归属沿留；"
             "全 .text 249＝带外 233 多域同偏移坐实）。按钮焦点面（R179 登记不造面补证）＝槽43 接受"
             "（域A|=2）→vt+0xf0 基体 befd0（自动失焦门＋be4f0 0x40090068 fire＋slot66）→槽44 失焦"
             "（bf2f0 清位＋同通知）；CButtonFrame 槽66 0x6f0aadd0＝纹理状态索引选择器（外态 0x66/0x67="
             "域A bit2∧域B bit9；内态 0x65 禁用/0x64=焦点 bit1∧bit4∧域B bit0）＝焦点可见效应在状态索引"
             "组合域（位语义名沿留）。")
    rep.note("定谳（面五）：Shift 反向遍历（FDF 域）销案＝主臂带 19 站/Tab 臂/三走查体零修饰键探针＋"
             "属性 token 恰 5 臂无 Shift＋步进无方向参；E-0094 win32 域 Shift=backward 两域不混用维持"
             "（R179 不造对合成立）。沿留移交＝+0xb0 低两位位级语义名（写站全谱已普查）；端点哨兵形态"
             "（双端容器空链形）；slot66 状态索引位语义名（bit2/bit4/域B bit9/bit0）；屏带 d040 其余 "
             "8 宿主逐屏 slot55 名（0x6f2b7560/0x6f2b8690/0x6f2b92c0/0x6f2bb770/0x6f2bc760/0x6f2bda00/"
             "0x6f2bf6c0/0x6f2e60d0/0x6f38cd80 域）；FUN_6f09ae00/6f09c130/6f09d7d0 体（环插入助手）；"
             "FUN_6f095cb0 体（090750 第四 caller）。")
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
