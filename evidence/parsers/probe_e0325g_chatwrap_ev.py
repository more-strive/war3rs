# probe_e0325g_chatwrap_ev.py v1 -- 菜单线纯取证（CHATWRAP-EV，E-0325 增补五，2026-12-09）：
#   清账 e0325.md 消费注记四（CHAT-HIST2-W，R157）文尾证据洞六件的可静态/执行台范围：
#   ①屏事件 9 订阅读方定位（泵记录 ctor 全转录＋调用方普查＋观察者机制全链＋case-9 注册全镜像普查）
#   ②断行引擎本体与行串成串体（FUN_6f17fc20/6f0cf0f0 转录＋FUN_6f0b6520 行环全转录＋FUN_6f0ceea0
#     ＝|C 色前缀格式化＋FUN_6f120634/63a cap 0x200＋FUN_6f0cef10 末色探针裁定＋CJK 引用普查）
#   ③ChatScrollBar 子帧施加与滑块定位绘制面（ctor 双注册站＋apply[13] 结构＋模板语料四子件协议）
#   ④窗口尺寸变化重断行面复核（+0x220/+0x224/+0x228 写站全镜像普查＋resize 链 FUN_6f0cf660 调用方）
#   ⑤SetPosition 的 vt+0x108／FUN_6f0ab060 通知绘制面（FUN_6f0ab060/ab340/bf290 转录＋CTextArea
#     全局事件槽 FUN_6f0b6000＝0x40100064→+0x220=1）
#   ⑥屏 11 slot55 建帧序／FDF 文本解析入口／INHERITS 分发入口（slot55 头逐站＋FUN_6f09ef40/6f09f000/
#     6f0a01d0/6f0909c0 链转录；执行台上机裁单沿留见摘要 F 节尾注）
#   通道：零桥 capstone 逐句钉＋全镜像字节扫描（disp32/disp8/imm32/E8）＋MPQ 语料直读。
#   零 REA job、零启动 War3.exe、零 attach、确定性输出（摘要不含时间戳）。
# 用法：
#   python -I evidence/parsers/probe_e0325g_chatwrap_ev.py <Game.dll> [--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>] [--write|--check]
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
if HERE not in sys.path:
    sys.path.insert(0, HERE)

import probe_e0325e_chatroom_textarea as E25E  # noqa: E402（PE/Dis/Report 与基线哈希）
from probe_e0325e_chatroom_textarea import Dis, PE, Report  # noqa: E402

GAME_DLL_SHA256 = E25E.GAME_DLL_SHA256
MPQ_PATCH_SHA256 = E25E.MPQ_PATCH_SHA256
MPQ_LOCAL_SHA256 = E25E.MPQ_LOCAL_SHA256
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0325g-chatwrap-ev.txt"))

VA_CTOR_FILL = 0x6F30C950      # 泵记录原位填 ctor
VA_CTOR_ALLOC = 0x6F30FBB0     # 泵记录池借 ctor
VA_POOL_ALLOC = 0x6F30C4A0     # [ctx+0x2290] 池借节点
VA_PUMP_ENQ = 0x6F30B940       # 泵入队包装（类字节分派）
VA_QUEUE_PUSH = 0x6F307980     # [ctx+0xf38] 队列推入
VA_PUMP_QUEUE_ST = (0x6F30B10C, 0x6F30B13D)  # 入队站（大泵体内两站）
VA_DISPATCH_FREE = 0x6F851150  # 单例 0xe 释放路径（勘误对象）
VA_OBS_WALK = 0x6F78A5C0       # 观察者/派发器接口调用原语
VA_DISP_FREE = 0x6F84F9B0      # 默认派发器 vt+0x10（=释放）
VA_SCHED_HDL = 0x6F83FF00      # ≥0x40 类分发臂（≥0x40 → 单例 0xe）
VA_ARM_TABLE = 0x6F30ACD0      # 事件臂跳表（索引=类字节−1）
VA_ARM_TAIL = 0x6F30AA8D       # 共享尾
VA_EVT_REG = 0x6F30EDA0        # 事件注册原语 (ecx=事件 id, edx=case, {观察者, 旗})
VA_EVT_UNREG = 0x6F30FA20      # 事件注销原语
VA_SUB_SWITCH = 0x6F2C0310     # LMJoin 屏族订阅开关 {0x40090069→7, 6a→8, 6b→9}
VA_CASE9_LMJOIN = 0x6F2C0368   # 0x4009006b→case 9 站
VA_CASE9_CLOSE = 0x6F3A0D8B    # 0x4009007d→case 9 站（FUN_6f3a0d10 事件路由）
VA_REG_BLOCK = 0x6F2C0220      # 聊天室离屏族注册 {0x40090069→0x10, 6b→0x11, 68→0x12}
VA_CHAT_SEND_WRAP = 0x6F2F73F0  # CNetEventGameListDelete ctor（arm[7] 唯一直调）
VA_CHAT_ARM25 = 0x6F2F6E70     # arm[25] ctor＝CNetEventGameClose（0x4009007d）
VA_SCREEN11_VT = 0x6F982F7C    # CGameChatroom vtable
VA_SCREEN_S3 = 0x6F2D1B70      # slot3 分发体
VA_SCREEN_S4 = 0x6F0991F0      # slot4（[事件+0xc]=观察者→尾跳）
VA_SCREEN_S5 = 0x6F056300      # slot5（→注册表走查）
VA_S4_TAIL = 0x6F0562E0        # slot4 尾跳目标（节点 vt+0x14）
VA_S5_WALK = 0x6F056340        # 桶式注册表走查
VA_WRAP_UI = 0x6F17FC20        # 断行 UI 域包装
VA_WRAP_PASS = 0x6F0CF0F0      # 转发（→断点引擎）
VA_BREAK_ENG = 0x6F0D6E10      # 断点引擎（在库 E-0111ri/E-0224④）
VA_ROWPARSE = 0x6F0B6520       # 行解析体
VA_CARRIED = 0x6F0CEEA0        # |C 色前缀格式化
VA_CARRIED_FMT = 0x6F95D510    # "|C%2.2x%2.2x%2.2x%2.2x"
VA_PROBE_C = 0x6F0CEF10        # |c 末色探针（E-0168②）
VA_PROBE_SITE = 0x6F0B66CD     # 行环内探针站
VA_SITE_WRAP = 0x6F0B6644      # 行环内断行站
VA_SITE_CARRIED = 0x6F0B6661   # 行环内色前缀站
VA_SITE_S501_1 = 0x6F0B66AD    # 首段 strncpy 站
VA_SITE_S501_2 = 0x6F0B6726    # ring 覆写原位站
VA_SITE_STRDUP_G = 0x6F0B6769  # 非环支 strdup（cap 0x186）
VA_SITE_STRDUP_O = 0x6F0B67F0  # 环支 strdup（cap 0x199）
VA_EVENT_HDL = 0x6F0B6000      # CTextArea 全局事件槽（0x40100064→+0x220=1）
VA_HDL_SITE = 0x6F0B6011       # 事件 id 比较站
VA_HDL_SET = 0x6F0B6017        # +0x220=1 站
VA_CTOR_TA = 0x6F0B56E0        # CTextArea ctor
VA_CTOR_BIND1 = 0x6F0B58C9     # ctor：FUN_6f0ab340(0x40100064, this, 1)
VA_CTOR_BIND2 = 0x6F0B58D9     # ctor：FUN_6f0bf290(0, this, 1)＝0x4009006b
VA_FIRE = 0x6F0AB060           # 滑条值发射（写 0x6fb66388/398 → vt+0x10 尾跳）
VA_FIRE_VAL = 0x6FB66388       # 全局事件对象
VA_BIND64 = 0x6F0AB340         # 0x40100064 注册/注销
VA_REG64 = 0x6F0BF290          # 0x4009006b 注册/注销（勘误对象）
VA_THUMB66 = 0x6F0AB550        # slot66 拇指重排
VA_THUMB_POS = 0x6F0AB140      # vt[69] 拇指位算体
VA_SETP = 0x6F0BD8A0           # SetPoint
VA_APPLY13 = 0x6F093CA0        # SCROLLBAR apply[13]
VA_SLIDER11 = 0x6F093A60       # SLIDER apply[11]
VA_DEL13 = 0x6F0863A0          # SCROLLBAR 定义拷贝（INHERITS 委派目标）
VA_ENV_SET = 0x6F0CF660        # 全局分辨率环境写（DAT_6fbbd354/358）
VA_SLOT55 = 0x6F2BCD60         # CGameChatroom::slot55
VA_PANE_CREATE = 0x6F0909C0    # 面板帧创建（名→定义查找 FUN_6f06aef0）
VA_BYNAME = 0x6F09EF40         # 按名建帧薄包装
VA_BYNAME_CACHE = 0x6F09F000   # 命名实例缓存（桶 0x6fbb9ea4/ac）
VA_INST_ENTRY = 0x6F0A01D0     # 定义树实例化入口（node+0x18）
N_TEAMSETUP = 0x6F97BA50       # "TeamSetup"（面板根名）
N_CONTAINER = 0x6F983218       # "TeamSetupContainer"
N_CHAT_TA = 0x6F97EF70         # "ChatTextArea"
N_CHAT_EB = 0x6F98322C         # "ChatEditBox"
N_GNL = 0x6F983260             # "GameNameLabel"
N_GN = 0x6F97EF70


def hx(v):
    return "0x%08x" % v


def pin(rep, dis, va, mn, sub, label):
    try:
        i = dis.at(va)
        ok = i.mnemonic == mn and sub in i.op_str
        rep.check(ok, label, "got=%s %s" % (i.mnemonic, i.op_str))
    except Exception as exc:
        rep.check(False, label, "EXC %s" % type(exc).__name__)


def seq(rep, dis, va, items, label):
    """子序列匹配：自 va 起线性解码窗口（3n+12 条），items 按序逐一消耗（允许未预测指令穿插）。"""
    try:
        cur, idx, end_ins = va, 0, []
        window = len(items) * 4 + 16
        for _ in range(window):
            i = dis.at(cur)
            end_ins.append(i)
            cur += i.size
        for i in end_ins:
            if idx < len(items):
                mn, sub = items[idx]
                if i.mnemonic == mn and (sub == "" or sub in i.op_str):
                    idx += 1
        miss = items[idx] if idx < len(items) else ("", "")
        rep.check(idx == len(items), label,
                  "未匹配至第 %d 项 (%s, %r)；窗尾=%s" % (idx + 1, miss[0], miss[1],
                                                        "%s %s" % (end_ins[-1].mnemonic, end_ins[-1].op_str[:40])))
    except Exception as exc:
        rep.check(False, label, "EXC %s" % type(exc).__name__)


def e8stations(pe, target, lo=None, hi=None):
    B = pe.base
    sec = [s for s in pe.secs if s[0] == ".text"][0]
    tlo, size, ptr = B + sec[1], sec[2], sec[3]
    raw = pe.raw[ptr:ptr + size]
    lo = tlo if lo is None else lo
    hi = tlo + size if hi is None else hi
    out = []
    for k in range(len(raw) - 5):
        if raw[k] in (0xE8, 0xE9):
            site = tlo + k
            if site < lo or site >= hi:
                continue
            if site + 5 + struct.unpack_from("<i", raw, k + 1)[0] == target:
                out.append(site)
    return out


def imm32_sites(pe, value, secname=None):
    B = pe.base
    out = []
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if secname and name != secname:
            continue
        raw = pe.raw[rawptr:rawptr + rawsize]
        tb = struct.pack("<I", value)
        k = 0
        while True:
            k = raw.find(tb, k)
            if k < 0:
                break
            out.append((name, B + vaddr + k))
            k += 1
    return out


def disp_write_sites(pe, dis, disp, mnems=("mov", "add", "or", "and", "xor", "sub")):
    """disp32 写站（含 imm 后随形）；返回 (va, mnemonic, op_str)。"""
    B = pe.base
    sec = [s for s in pe.secs if s[0] == ".text"][0]
    tlo, size, ptr = B + sec[1], sec[2], sec[3]
    raw = pe.raw[ptr:ptr + size]
    pat = struct.pack("<I", disp)
    out, seen = [], set()
    k = 0
    while True:
        k = raw.find(pat, k)
        if k < 0:
            break
        for back in (2, 3):
            st = tlo + k - back
            try:
                i = dis.at(st)
            except Exception:
                continue
            end = st + i.size
            if end in (tlo + k + 4, tlo + k + 5, tlo + k + 8) and i.op_str and ("+ 0x%x]" % disp in i.op_str):
                dst = i.op_str.split(",")[0]
                if "[" in dst and i.mnemonic in mnems:
                    if i.address not in seen:
                        seen.add(i.address)
                        out.append((i.address, i.mnemonic, i.op_str))
        k += 1
    out.sort()
    return out


def disp8_write_sites(pe, dis, disp):
    """disp8 写站（byte r8/imm8、word、dword 覆写全形）。"""
    B = pe.base
    sec = [s for s in pe.secs if s[0] == ".text"][0]
    tlo, size, ptr = B + sec[1], sec[2], sec[3]
    raw = pe.raw[ptr:ptr + size]
    forms = {}
    k = 0
    while k < len(raw) - 3:
        b = raw[k]
        if b in (0x88, 0x89, 0x66 and 0x89, 0xC6, 0xC7):
            modrm = raw[k + 1]
            mod, rm = modrm >> 6, modrm & 7
            if mod == 1 and rm != 4:
                d = struct.unpack_from("<b", raw, k + 2)[0]
                if d == disp:
                    try:
                        i = dis.at(tlo + k)
                    except Exception:
                        k += 1
                        continue
                    key = (i.mnemonic, i.op_str.split(",")[0][:14])
                    forms.setdefault(key, []).append(i.address)
        k += 1
    return forms


def body_refs(pe, lo, hi, value):
    B = pe.base
    sec = [s for s in pe.secs if s[0] == ".text"][0]
    tlo, ptr = B + sec[1], sec[3]
    raw = pe.raw[ptr:ptr + sec[2]]
    tb = struct.pack("<I", value)
    out, k = [], lo - tlo
    end = hi - tlo
    while True:
        k = raw.find(tb, k)
        if k < 0 or k >= end:
            break
        out.append(tlo + k)
        k += 1
    return out


def section_a(rep, pe, dis):
    rep.head("\n## A. 洞①：泵记录 ctor 与事件线全链（静态逐句）")
    seq(rep, dis, 0x6F30C950, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("mov", "al, byte ptr [ebp + 8]"),
        ("cmp", "al, 0xff"), ("jae", ""),
        ("mov", "edx, dword ptr [ebp + 0x10]"), ("cmp", "edx, 0xfffff"), ("jb", ""),
        ("xor", "eax, eax"), ("pop", "ebp"), ("ret", "0x14"),
    ], "FUN_6f30c950 前段守卫（arg1 字节 <0xff、arg3 <0xfffff 否则返 0）")
    seq(rep, dis, 0x6F30C96B, [
        ("push", "esi"), ("mov", "esi, dword ptr [ebp + 0x14]"), ("cmp", "esi, 0xfffff"),
        ("jb", ""), ("xor", "eax, eax"), ("ret", "0x14"),
    ], "FUN_6f30c950 第二出口守卫（arg4 <0xfffff；多出口同帧体）")
    seq(rep, dis, 0x6F30C97E, [
        ("mov", "byte ptr [ecx + 0x14], al"), ("mov", "eax, dword ptr [ebp + 0xc]"),
        ("mov", "dword ptr [ecx + 8], eax"), ("mov", "al, byte ptr [ebp + 0x18]"),
        ("mov", "dword ptr [ecx + 0x10], esi"), ("mov", "byte ptr [ecx + 0x15], al"),
        ("mov", "eax, 1"), ("mov", "dword ptr [ecx + 0xc], edx"), ("ret", "0x14"),
    ], "FUN_6f30c950 写支：ecx 原位记录 {+14<-arg1字节, +8<-arg2, +10<-arg4, +15<-arg5字节, +0c<-arg3} 返 1")
    seq(rep, dis, 0x6F30FBB0, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("push", "esi"), ("push", "edi"),
        ("mov", "edi, ecx"), ("lea", "ecx, [edi + 0x2290]"), ("call", ""),
        ("mov", "edx, eax"), ("mov", "al, byte ptr [ebp + 8]"), ("cmp", "al, 0xff"),
    ], "FUN_6f30fbb0 头：edi=this、节点从 [this+0x2290] 池借（FUN_6f30c4a0）")
    seq(rep, dis, 0x6F30FBE1, [
        ("mov", "byte ptr [edx + 0x14], al"), ("mov", "eax, dword ptr [ebp + 0xc]"),
        ("mov", "dword ptr [edx + 8], eax"), ("mov", "al, byte ptr [ebp + 0x18]"),
        ("mov", "dword ptr [edx + 0x10], esi"), ("mov", "byte ptr [edx + 0x15], al"),
        ("mov", "eax, edx"), ("mov", "dword ptr [edx + 0xc], ecx"), ("ret", "0x14"),
    ], "FUN_6f30fbb0 写支同域序返节点（E-0219 {+8 数据,+0xc 长,+0x10 分配量,+0x14 slot,+0x15 旗} 对合；体零 +0x18 写）")
    got = e8stations(pe, VA_POOL_ALLOC)
    rep.check(got == [0x6F30FBBD], "FUN_6f30c4a0（池借）全 .text 直调恰 1＝FUN_6f30fbb0@0x6f30fbbd", str([hx(s) for s in got]))
    got = e8stations(pe, VA_CTOR_FILL)
    imm = [s for n, s in imm32_sites(pe, VA_CTOR_FILL)]
    rep.check(got == [] and imm == [], "FUN_6f30c950 全 .text E8/E9＝0 且 imm32 全镜像＝0（静态死体候选；带界沿留）",
              str([hx(s) for s in got + imm]))
    got = e8stations(pe, VA_CTOR_ALLOC)
    rep.check(got == [0x6F30B97B], "FUN_6f30fbb0 全 .text 直调恰 1＝FUN_6f30b940@0x6f30b97b（五参直通）", str([hx(s) for s in got]))
    seq(rep, dis, 0x6F30B968, [
        ("mov", "esi, ecx"), ("push", "dword ptr [ebp + 0x18]"), ("mov", "edi, dword ptr [ebp + 0xc]"),
        ("push", "dword ptr [ebp + 0x14]"), ("mov", "ebx, dword ptr [ebp + 8]"),
        ("push", "dword ptr [ebp + 0x10]"), ("push", "edi"), ("push", "ebx"), ("call", ""),
    ], "FUN_6f30b940：五参直通 FUN_6f30fbb0（类字节 arg1、数据 arg2、长 arg3、分配 arg4、旗 arg5）")
    seq(rep, dis, 0x6F30B98B, [
        ("push", "eax"), ("lea", "ecx, [esi + 0xf38]"), ("call", ""),
        ("cmp", "bl, 0x1e"), ("je", ""), ("cmp", "bl, 0x1f"),
    ], "返回节点入 [this+0xf38] 泵队（FUN_6f307980）；类字节 0x1e/0x1f → 统计对象支")
    seq(rep, dis, 0x6F30BA19, [
        ("cmp", "bl, 0x40"), ("jae", ""), ("mov", "edx, dword ptr [ebp + 0x14]"),
        ("mov", "ecx, edi"), ("call", ""),
    ], "类字节 <0x40 外：≥0x40 → FUN_6f83ff00（ecx=arg2, edx=arg4）")
    got = e8stations(pe, VA_PUMP_ENQ)
    rep.check(len(got) == 4, "FUN_6f30b940 直调恰 4 生产者站", str([hx(s) for s in got]))
    got = e8stations(pe, VA_QUEUE_PUSH)
    rep.check(sorted(got) == [0x6F30738C, 0x6F3073A5, 0x6F30B112, 0x6F30B143],
              "FUN_6f307980（队推）直调恰 4＝0x6f30738c/0x6f3073a5/0x6f30b112/0x6f30b143（大泵体两站 0x6f30b10c/0x6f30b13d 为其 lea 前置）",
              str([hx(s) for s in got]))
    seq(rep, dis, 0x6F851150, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("push", "0"), ("push", "0"),
        ("push", "dword ptr [ebp + 0xc]"), ("add", "ecx, 0x664"), ("push", "dword ptr [ebp + 8]"),
        ("call", ""), ("pop", "ebp"), ("ret", "8"),
    ], "FUN_6f851150：this+0x664 派发器接口调用 vt+0x10(记录, 长, 0, 0)")
    seq(rep, dis, 0x6F78A5C0, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("push", "esi"), ("mov", "esi, ecx"),
        ("lea", "ecx, [esi + 4]"), ("call", ""), ("test", "eax, eax"), ("jns", ""),
        ("lea", "ecx, [esi + 4]"), ("call", ""),
    ], "FUN_6f78a5c0：容器锁（+4）两原语后 mov eax,[esi] → call [eax+0x10]")
    seq(rep, dis, 0x6F84F9B0, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("mov", "edx, dword ptr [ebp + 8]"),
        ("test", "edx, edx"), ("je", ""),
        ("mov", "eax, 0x10a"), ("push", "0"), ("cmovne", "eax, dword ptr [ebp + 0x10]"),
        ("push", "eax"), ("mov", "eax, 0x6f952c38"), ("cmovne", "eax, ecx"), ("push", "eax"),
        ("push", "edx"), ("call", ""),
    ], "默认派发器 vt+0x10＝0x6f84f9b0：Storm!#403 free(记录, 0x6f952c38, 0x10a, 0)＝释放非通知（增补四读法勘误）")
    imm = sorted(s for n, s in imm32_sites(pe, 0x6FA67730, ".text"))
    rep.check(imm == [0x6F84E1B3, 0x6F84E420] and 0x6F84E41A + 6 == 0x6F84E420,
              "vt 常量 0x6fa67730 的 .text 字节模式恰 2 处＝0x6f84e420（=写站 0x6f84e41a 的 imm 操作数本体）与 0x6f84e1b3"
              "（数据字节模式，非指令站）；指令级 [obj+0x664] 写站唯一＝0x6f84e41a（disp32 普查）", str([hx(s) for s in imm]))
    got = e8stations(pe, VA_DISPATCH_FREE)
    rep.check(sorted(got) == [0x6F83FF1C, 0x6F850B0C], "FUN_6f851150 直调恰 2＝0x6f83ff1c（≥0x40 类臂）＋0x6f850b0c（排程失败回退）",
              str([hx(s) for s in got]))
    got = e8stations(pe, VA_SCHED_HDL)
    rep.check(sorted(got) == [0x6F303A2D, 0x6F30B8E5, 0x6F30BA23, 0x6F30C27F], "FUN_6f83ff00（≥0x40 类臂）直调恰 4（泵带内）",
              str([hx(s) for s in got]))
    rep.check(pe.u32(VA_ARM_TABLE + 4 * 32) == 0x6F30A7C8 and pe.u32(VA_ARM_TABLE + 4 * 31) == 0x6F30A883,
              "臂表 0x6f30acd0：[32]=0x6f30a7c8（SetTurnsLatency ctor）、[31]=0x6f30a883（聊天命令文本臂 FUN_6f30b1a0）", "")
    seq(rep, dis, 0x6F309CA1, [
        ("lea", "ecx, [ebx - 1]"), ("cmp", "ecx, 0x30"), ("ja", ""),
    ], "臂索引＝类字节−1（jmp [ecx*4+0x6f30acd0]）；守卫类 {0x17,0x1f,0x21,0x2f}→eax=1")
    seq(rep, dis, VA_CHAT_SEND_WRAP, [
        ("push", "ebp"), ("mov", "ebp, esp"),
        ("mov", "dword ptr [ebp - 0x20], 0"), ("mov", "dword ptr [ebp - 0x1c], 0x4009006b"),
        ("mov", "dword ptr [ebp - 0x18], 0"), ("mov", "dword ptr [ebp - 0x24], 0x6f9868cc"),
        ("mov", "esi, dword ptr [ebp + 8]"), ("mov", "ecx, esi"), ("mov", "dword ptr [ebp - 0x14], edx"),
        ("lea", "edx, [ebp - 0x10]"), ("call", ""), ("mov", "eax, dword ptr [esi]"),
        ("mov", "ecx, esi"), ("call", "dword ptr [eax + 0x18]"), ("test", "eax, eax"),
    ], "arm[7] ctor FUN_6f2f73f0：栈构事件 {vt 0x6f9868cc=CNetEventGameListDelete, +8=0x4009006b, +0x10=edx}＋wire 游标提取器＋游标 vt+0x18 门")
    seq(rep, dis, 0x6F2F7499, [
        ("lea", "eax, [ebp - 0x24]"), ("mov", "ecx, edi"), ("push", "eax"), ("call", ""),
    ], "ctor 尾：FUN_6f30ada0(分发器, &事件)＝观察者分发（E-0104 写回事件+8=case 前置）")
    got = e8stations(pe, VA_CHAT_SEND_WRAP)
    rep.check(got == [0x6F309EDA], "FUN_6f2f73f0 直调恰 1＝arm[7] 桩内 0x6f309eda（泵类字节 8）", str([hx(s) for s in got]))
    seq(rep, dis, VA_CHAT_ARM25, [
        ("mov", "dword ptr [ebp - 0x1c], 0x4009007d"), ("mov", "dword ptr [ebp - 0x24], 0x6f9869a4"),
        ("lea", "edx, [ebp - 0x10]"), ("call", ""),
    ], "arm[25] ctor FUN_6f2f6e70：{vt 0x6f9869a4=CNetEventGameClose, +8=0x4009007d}（泵类字节 0x1a）")
    B = pe.base
    sec = [s for s in pe.secs if s[0] == ".text"][0]
    tlo, size, ptr = B + sec[1], sec[2], sec[3]
    raws = pe.raw[ptr:ptr + size]
    starts, va = [], tlo + 1
    while va < tlo + size:
        if raws[va - tlo] != 0xCC and raws[va - 1 - tlo] == 0xCC:
            starts.append(va)
        va += 1
    starts.append(tlo + size)
    reg_hits = []
    for i in range(len(starts) - 1):
        s, e = starts[i], starts[i + 1]
        cur, ev, cs = s, None, None
        while cur < e:
            try:
                insn = dis.at(cur)
            except Exception:
                break
            if insn.mnemonic == "mov" and insn.op_str.startswith("ecx, 0x4009"):
                ev = insn.op_str.split(", ")[1]
            elif insn.mnemonic == "mov" and insn.op_str.startswith("edx, "):
                v = insn.op_str.split(", ")[1]
                if v.isdigit() or v.startswith("0x"):
                    cs = v
            elif insn.mnemonic == "call" and "0x6f30eda0" in insn.op_str:
                if ev and cs in ("9", "0x9"):
                    reg_hits.append((cur, s, ev))
                ev = None
            cur += insn.size
    rep.check(len(reg_hits) == 2 and reg_hits[0][0] == 0x6F2C0368 and reg_hits[1][0] == 0x6F3A0D8B
              and reg_hits[0][2] == "0x4009006b" and reg_hits[1][2] == "0x4009007d",
              "case-9 注册全镜像恰 2：0x6f2c0368(0x4009006b=GameListDelete)／0x6f3a0d8b(0x4009007d=GameClose)",
              str([(hx(a), hx(f), ev) for a, f, ev in reg_hits]))
    seq(rep, dis, 0x6F2C0310, [
        ("mov", "edi, dword ptr [ebp + 8]"), ("cmp", "dword ptr [esi + 0x168], edi"), ("je", ""),
        ("mov", "ecx, 0x40090069"), ("push", "0"), ("test", "edi, edi"), ("je", ""),
        ("push", "esi"), ("mov", "edx, 7"), ("call", ""),
        ("mov", "edx, 8"), ("mov", "ecx, 0x4009006a"), ("call", ""),
        ("mov", "edx, 9"), ("mov", "ecx, 0x4009006b"), ("call", ""),
    ], "FUN_6f2c0310(this, attach)：LMJoin 屏族订阅开关 {0x40090069->7, 6a->8, 6b->9}；[this+0x168]=attach 幂等旗")
    seq(rep, dis, 0x6F3A0D27, [
        ("mov", "ecx, 0x40090073"), ("push", "0"), ("mov", "edx, dword ptr [esi]"), ("call", ""),
        ("mov", "edx, dword ptr [esi]"), ("mov", "ecx, 0x40090073"), ("push", "1"), ("call", ""),
        ("mov", "ebx, dword ptr [edi + 0x14]"),
    ], "FUN_6f3a0d10：先注销 {0x40090073}（0/1 两旗形），按 lobby 事件 [arg+0x14] 分派")
    seq(rep, dis, 0x6F3A0D7C, [
        ("push", "dword ptr [edi + 0x10]"), ("mov", "edx, 9"), ("mov", "ecx, 0x4009007d"),
        ("push", "dword ptr [esi]"), ("call", ""),
    ], "FUN_6f3a0d10 type==0 臂：注册 {0x4009007d->case 9, 观察者=[esi]}＋FUN_6f30f960")
    seq(rep, dis, 0x6F2C0243, [
        ("mov", "edx, 0x10"), ("call", ""), ("mov", "edx, 0x11"), ("call", ""),
        ("mov", "edx, 0x12"), ("call", ""),
    ], "FUN_6f2c0220（聊天室离屏族注册）：{0x40090069->0x10 离屏动画, 0x4009006b->0x11, 0x40090068->0x12 退房}")
    rep.check(pe.u32(VA_SCREEN11_VT + 0xC) == VA_SCREEN_S3 and pe.u32(VA_SCREEN11_VT + 0x10) == VA_SCREEN_S4
              and pe.u32(VA_SCREEN11_VT + 0x14) == VA_SCREEN_S5,
              "屏 11 vtable 0x6f982f7c：slot3=0x6f2d1b70、slot4=0x6f0991f0、slot5=0x6f056300", "")
    seq(rep, dis, VA_SCREEN_S4, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("mov", "eax, dword ptr [ebp + 8]"),
        ("mov", "dword ptr [eax + 0xc], ecx"), ("mov", "dword ptr [ebp + 8], eax"), ("jmp", ""),
    ], "slot4：[事件+0xc]=观察者值 → 尾跳 0x6f0562e0")
    seq(rep, dis, VA_S4_TAIL, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("mov", "eax, dword ptr [ebp + 8]"),
        ("mov", "edx, dword ptr [ecx]"), ("push", "eax"), ("push", "dword ptr [eax + 8]"),
        ("call", "dword ptr [edx + 0x14]"), ("ret", "4"),
    ], "slot4 尾：节点 vt+0x14(事件, [事件+8])——E-0104 case 写回机制的派发落点")
    seq(rep, dis, VA_SCREEN_S5, [
        ("mov", "ecx, dword ptr [esi + 8]"), ("test", "ecx, ecx"), ("je", ""),
        ("inc", "dword ptr [esi + 4]"), ("push", "dword ptr [ebp + 0xc]"), ("push", "dword ptr [ebp + 8]"),
        ("call", ""),
    ], "slot5：[this+8] 注册表 → FUN_6f056340 桶式走查（桶字节 [+1]、掩码字 [+2]、桶表 [+4]）")
    rep.note("沿留（带界）：屏 11 聊天屏事件 {+8=9,+0x15=pid,+0x18=消息} 的生产方未定位——负结论四通道："
             "(a) 全镜像 mov [reg+8],9 恰 1 站=0x6f27eb88（CEventChangeTeam@CNetGlueGameSetup，非聊天）；"
             "(b) 字节写 +0x15 全镜像（disp8 全形）＝两泵 ctor（arg5->+0x15）＋65 站事件帧 init 族（C6 41 15 00 形，+0x15=0）"
             "＋4 无关像素/RGB 站；dword/word 覆写 +0x15＝零站；"
             "(c) 0x4009 族 case-9 注册恰两站（GameListDelete/GameClose，均非聊天）；"
             "(d) 泵记录 +0x18 无 ctor 写方（增补四既记）。剩余通道＝FUN_6f30b940 四生产者站类字节（计算形）"
             "与调度 kind-0x18 处理器的泵侧入队路径，留待泵体全转录窗。")
def section_b(rep, pe, dis):
    rep.head("\n## B. 洞②：断行引擎包装与行串成串体（静态逐句）")
    seq(rep, dis, VA_WRAP_UI, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("movss", "xmm0, dword ptr [ebp + 8]"),
        ("push", "ebx"), ("push", "esi"), ("push", "edi"), ("sub", "esp, 8"),
        ("mov", "edi, edx"), ("mov", "ebx, ecx"), ("lea", "edx, [ebp + 8]"), ("xor", "ecx, ecx"), ("call", ""),
        ("movss", "xmm0, dword ptr [ebp + 0xc]"), ("lea", "ecx, [ebp + 0xc]"), ("call", ""),
        ("mov", "edx, edi"), ("mov", "esi, dword ptr [ebp + 0x14]"),
        ("mov", "ecx, dword ptr [ebx + 0x20]"), ("call", ""),
        ("mov", "ecx, esi"), ("call", ""), ("ret", "0x1c"),
    ], "FUN_6f17fc20（ret 0x1c，7 栈参）：arg1/arg2 经 FUN_6f78a220 入引擎域 → FUN_6f0cf0f0(字体=[柄+0x20], edx=串, …) → 出参经 FUN_6f78a2d0 回 UI 域"
       "（E-0334 事实⑦ FUN_6f17fa90/fb90 同族第三包装；arg4=[ebp+0x14] 为出参指针〔x0.8 尾段读之〕）")
    seq(rep, dis, VA_WRAP_PASS, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("movss", "xmm0, dword ptr [ebp + 0x1c]"),
        ("push", "dword ptr [ebp + 0x20]"), ("push", "dword ptr [ebp + 0x18]"),
        ("push", "dword ptr [ebp + 0x14]"), ("push", "dword ptr [ebp + 0x10]"), ("call", ""), ("ret", "0x1c"),
    ], "FUN_6f0cf0f0＝纯转发 → FUN_6f0d6e10 断点引擎（在库 E-0111ri/E-0224④：db5c0 测宽→d8e40 词首站＋d8d80 尾裁→db920 复测）")
    # CJK 引用普查
    for nm, lo, hi in (("FUN_6f0d8e40", 0x6F0D8E40, 0x6F0D96D3), ("FUN_6f0d6e10", 0x6F0D6E10, 0x6F0D7100),
                       ("FUN_6f0db5c0", 0x6F0DB5C0, 0x6F0DC300), ("FUN_6f17fc20", 0x6F17FC20, 0x6F17FC46)):
        r = body_refs(pe, lo, hi, 0x6FBBD35C)
        exp = [0x6F0DB702, 0x6F0DB77E, 0x6F0DB814, 0x6F0DBA6F] if nm == "FUN_6f0db5c0" else []
        rep.check(r == exp, "DAT_6fbbd35c 引用＝%s：%s（CJK 硬切无专码——d8e40 无 cjk 分支，"
                            "CJK 无空格→词首站恒缺→现站硬切＋db5c0 CJK 宽/溢出分支〔E-0334 事实⑦ 既档〕）" % (nm, "恰 4 站" if exp else "零"),
                  str([hx(a) for a in r]))
    # 行环站
    for t, site, nm in ((0x6F17FC20, VA_SITE_WRAP, "断行"), (0x6F0CEEA0, VA_SITE_CARRIED, "色前缀"),
                        (0x6F120634, VA_SITE_S501_1, "Storm!#501 首段"), (0x6F0CEF10, VA_PROBE_SITE, "末色探针"),
                        (0x6F120634, VA_SITE_S501_2, "Storm!#501 ring 覆写"), (0x6F120688, VA_SITE_STRDUP_G, "strdup 非环支"),
                        (0x6F120688, VA_SITE_STRDUP_O, "strdup 环支")):
        band = e8stations(pe, t, 0x6F0B6000, 0x6F0B7000)
        rep.check(site in band, "行解析体 FUN_6f0b6520 带 [0x6f0b6000,0x6f0b7000) 内 %s 站 0x%08x 在列" % (nm, site),
                  str([hex(s) for s in band]))
    # 行环主体逐段
    seq(rep, dis, 0x6F0B6600, [
        ("cmp", "byte ptr [esi], 0"), ("je", ""),
        ("push", "0"), ("push", "ecx"), ("mov", "dword ptr [esp], 0"),
        ("lea", "eax, [ebp - 0x208]"), ("push", "eax"), ("lea", "eax, [ebp - 0x22c]"), ("push", "eax"),
        ("lea", "eax, [ebp - 0x20c]"), ("push", "eax"), ("push", "ecx"), ("mov", "ecx, ebx"),
        ("movss", "dword ptr [esp], xmm1"), ("call", ""), ("push", "ecx"), ("mov", "ecx, ebx"),
        ("fstp", "dword ptr [esp]"), ("call", ""),
        ("mov", "edx, esi"), ("mov", "ecx, eax"), ("call", ""),
    ], "行环头：FUN_6f0999d0（高链；cdecl 出参槽 &[-0x208] 下行起点／&[-0x22c] 行宽域／&[-0x20c] 消费字节）→"
       "FUN_6f0999b0（柄）→ FUN_6f17fc20(柄, edx=esi 当前行首, 高〔fstp 槽〕, 断行宽〔xmm1 槽〕, …)")
    seq(rep, dis, 0x6F0B6649, [
        ("test", "edi, edi"), ("je", ""),
        ("lea", "eax, [ebp - 0x214]"), ("mov", "edi, 0x200"), ("push", "eax"), ("mov", "edx, edi"),
        ("lea", "ecx, [ebp - 0x204]"), ("call", ""),
        ("lea", "eax, [ebp - 0x204]"), ("push", "eax"), ("call", ""),
        ("mov", "ecx, dword ptr [ebp - 0x20c]"), ("inc", "ecx"), ("add", "eax, ecx"),
        ("cmp", "eax, edi"), ("cmova", "eax, edi"), ("push", "eax"), ("push", "esi"),
        ("lea", "eax, [ebp - 0x204]"), ("push", "eax"), ("call", ""), ("jmp", ""),
    ], "续行支（edi≠0＝上轮末色探针非零）：FUN_6f0ceea0(行缓冲, 0x200, &[-0x214] 末色字节) 写 |C 前缀 →"
       "strlen → FUN_6f12063a（Storm!#503 strncat，cap=min(strlen+len+1, 0x200)）")
    seq(rep, dis, 0x6F0B6690, [
        ("mov", "eax, dword ptr [ebp - 0x20c]"), ("mov", "ecx, 0x200"), ("inc", "eax"),
        ("cmp", "eax, 0x200"), ("cmova", "eax, ecx"), ("push", "eax"), ("push", "esi"),
        ("lea", "eax, [ebp - 0x204]"), ("push", "eax"), ("call", ""),
    ], "首段支：FUN_6f120634（Storm!#501 strncpy，cap=min(消费字节+1, 0x200)）——单行暂存 0x200 字节硬帽（截断语义）")
    seq(rep, dis, 0x6F0B66B2, [
        ("lea", "eax, [ebp - 0x214]"), ("push", "eax"), ("lea", "eax, [ebp - 0x204]"), ("push", "eax"),
        ("call", ""), ("mov", "edx, eax"), ("lea", "ecx, [ebp - 0x204]"), ("call", ""),
        ("mov", "ecx, dword ptr [ebx + 0x1f8]"), ("mov", "dword ptr [ebp - 0x218], eax"),
    ], "FUN_6f0cef10(行缓冲, strlen)＝|c 末色探针（E-0168② 读法）；返回末色 dword 存 [-0x218] → 环尾载入 edi（续行携色旗）")
    seq(rep, dis, 0x6F0B67F8, [
        ("mov", "esi, dword ptr [ebp - 0x208]"), ("movss", "xmm1, dword ptr [ebp - 0x210]"),
        ("mov", "edi, dword ptr [ebp - 0x218]"), ("test", "esi, esi"), ("jne", ""),
    ], "环尾：esi=[-0x208]=FUN_6f17fc20 下行起点出参；edi=[-0x218]=末色→循环条件（*esi==0 止）")
    seq(rep, dis, 0x6F0B67D3, [
        ("mov", "edi, dword ptr [edx + 4]"), ("mov", "esi, dword ptr [edx + 8]"),
        ("push", "0x186"), ("push", "0x6f95c748"), ("lea", "eax, [edi + 1]"),
        ("mov", "dword ptr [edx + 4], eax"), ("lea", "eax, [ebp - 0x204]"), ("push", "eax"), ("call", ""),
        ("mov", "dword ptr [esi + edi*4], eax"),
    ], "非环支扩容追加：strdup(行缓冲, tag 0x6f95c748, cap 0x186=390) → 环[count]，count++（[+0x1e4]+4）")
    seq(rep, dis, 0x6F0B674C, [
        ("mov", "edi, dword ptr [ebx + 0x1f4]"), ("mov", "esi, dword ptr [ebx + 0x1ec]"),
        ("push", "0x199"), ("push", "0x6f95c748"), ("push", "eax"), ("call", ""),
        ("mov", "dword ptr [esi + edi*4], eax"),
    ], "ring 覆写支重分配：strdup(cap 0x199=409)；原位支 FUN_6f120634(ring[写位], 行, 旧strlen+1)（0x6f0b6726）")
    seq(rep, dis, 0x6F0B6771, [
        ("inc", "dword ptr [ebx + 0x1f4]"), ("mov", "eax, dword ptr [ebx + 0x1f4]"),
        ("cmp", "eax, dword ptr [ebx + 0x1f8]"), ("jb", ""),
        ("mov", "dword ptr [ebx + 0x1f4], 0"),
    ], "写位自增，≥MaxLines 回绕 0（与消费注记三 ring 语义对合）")
    seq(rep, dis, 0x6F0B6814, [
        ("mov", "eax, dword ptr [ebx + 0x230]"), ("pop", "edi"), ("pop", "esi"), ("test", "eax, eax"),
        ("push", "0"), ("push", "0x1a5"), ("push", "0x6f95c748"), ("push", "eax"), ("call", ""),
        ("mov", "dword ptr [ebx + 0x230], 0"), ("mov", "dword ptr [ebx + 0x220], 1"),
    ], "环尾收口：free([+0x230])（行 0x1a5）置 0、[+0x220]=1（增补三既记复核）")
    # FUN_6f0ceea0 体
    seq(rep, dis, VA_CARRIED, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("test", "ecx, ecx"), ("je", ""),
        ("cmp", "edx, 0xb"), ("jb", ""),
        ("mov", "esi, dword ptr [ebp + 8]"), ("movzx", "eax, byte ptr [esi]"), ("push", "eax"),
        ("movzx", "eax, byte ptr [esi + 1]"), ("push", "eax"),
        ("movzx", "eax, byte ptr [esi + 2]"), ("push", "eax"),
        ("movzx", "eax, byte ptr [esi + 3]"), ("push", "eax"),
        ("push", "0x6f95d510"), ("push", "edx"), ("push", "ecx"), ("call", ""), ("mov", "eax, 1"), ("ret", "4"),
    ], "FUN_6f0ceea0(行缓冲 ecx, cap edx, &末色字节)：sprintf 行缓冲「|C%2.2x%2.2x%2.2x%2.2x」（fmt 0x6f95d510，"
       "FUN_6f1205d4 snprintf 族）＝续行携色前缀；守卫 cap≥0xb")
    rep.check(pe.cstr(VA_CARRIED_FMT, 32) == "|C%2.2x%2.2x%2.2x%2.2x", "fmt 0x6f95d510 = \"|C%2.2x%2.2x%2.2x%2.2x\"（大写 |C 形）",
              pe.cstr(VA_CARRIED_FMT, 32))
    rep.note("勘误候选①裁定（消费注记三所登记）：FUN_6f0cef10＝|c 末色探针（E-0168②/E-0188③ 读法成立），"
             "非「测宽」——行环内其返回值存 [-0x218] 并作为续行携色旗（edi）与 FUN_6f0ceea0 的色源；"
             "测宽发生在 FUN_6f17fc20→FUN_6f0d6e10→FUN_6f0db5c0（E-0334 F 节向量既档）。"
             "连带：增补三事实⑦「逐段剥色」读法勘正＝行缓冲拼段（首段 strncpy／续段 |C 前缀＋strncat，cap 0x200）；"
             "增补四沿留 2 之「行串成串体」自此闭合。")


def section_c(rep, pe, dis):
    rep.head("\n## C. 洞③：ChatScrollBar 子帧施加与滑块定位绘制面")
    seq(rep, dis, VA_CTOR_BIND1 - 12, [
        ("mov", "ecx, dword ptr [esi + 0x20c]"), ("push", "esi"), ("push", "0x40100064"), ("call", ""),
        ("mov", "ecx, dword ptr [esi + 0x20c]"), ("push", "1"), ("push", "esi"), ("push", "0"), ("call", ""),
    ], "CTextArea ctor 尾双注册站：FUN_6f0ab340(0x40100064, this, 1)〔值事件〕＋FUN_6f0bf290(0, this, 1)〔0x4009006b〕"
       "——增补三事实③括注「0x40100064→FUN_6f0bf290」勘误＝两站两原语两事件")
    seq(rep, dis, VA_BIND64, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("mov", "edx, dword ptr [ebp + 0xc]"), ("test", "edx, edx"),
        ("push", "edx"), ("push", "dword ptr [ebp + 8]"), ("push", "0x40100064"), ("call", "dword ptr [eax + 8]"),
    ], "FUN_6f0ab340(观察者, a2, 旗)：旗≠0 → 观察者 vt+8(0x40100064, a1, a2)＝注册")
    seq(rep, dis, VA_REG64, [
        ("push", "edx"), ("push", "0x4009006b"), ("call", ""),
    ], "FUN_6f0bf290(a1, obj, 旗)：旗≠0 → vt+8(0x4009006b, obj, a1)；旗==0 → FUN_6f056e00 注销路径——"
       "增补三事实③括注勘误（原语绑的是 0x4009006b 非 0x40100064）")
    seq(rep, dis, VA_FIRE, [
        ("movss", "dword ptr [0x6fb66398], xmm0"), ("mov", "dword ptr [0x6fb66390], 0x40100064"),
        ("mov", "eax, dword ptr [ecx]"), ("mov", "dword ptr [ebp + 8], 0x6fb66388"), ("jmp", "dword ptr [eax + 0x10]"),
    ], "FUN_6f0ab060(滑条, 值)：全局事件对象 0x6fb66388 {+8=0x40100064, +0x10=值 f32@0x6fb66398} → 尾跳滑条 vt+0x10 发射"
       "（E-0315③ 复引）")
    seq(rep, dis, VA_THUMB66, [
        ("mov", "eax, dword ptr [esi]"), ("mov", "eax, dword ptr [eax + 0x114]"), ("call", "eax"),
        ("mov", "ecx, dword ptr [esi + 0x1e8]"), ("push", "1"), ("add", "ecx, 0xb4"), ("call", ""),
        ("cmp", "dword ptr [esi + 0x1e4], 0"), ("jne", ""),
        ("mov", "dword ptr [esp + 4], 0"), ("movss", "dword ptr [esp], xmm0"), ("push", "3"), ("push", "eax"),
        ("push", "3"), ("call", ""), ("mov", "ecx, esi"), ("call", ""), ("ret", ""),
    ], "slot66 FUN_6f0ab550：vt+0x114（slot69 FUN_6f0ab140 位算体）→ 拇指清锚 FUN_6f0bcb50 →"
       "SetPoint：水平 (3 LEFT←滑条 3 LEFT, x=位, 0)／垂直 (7 BOTTOM←滑条 7 BOTTOM, 0, y=位)（[+0x1e4] 轴门）→ 基座 FUN_6f0bf4f0"
       "——绘制面＝拇指 CButtonFrame 背板渲染（E-0223 帧纹理管线既档）")
    rep.check(pe.u32(VA_THUMB_POS) != 0, "vt[69] 拇指位算体 FUN_6f0ab140 在档（E-0315③ 公式：t=(值−min)/span、位=(滑条长−拇指长)×t）", "")
    seq(rep, dis, VA_APPLY13, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("sub", "esp, 0x110"), ("mov", "esi, dword ptr [ebp + 8]"),
        ("mov", "ebx, ecx"), ("mov", "edi, edx"), ("call", ""), ("push", "dword ptr [ebp - 0x110]"),
        ("mov", "edx, edi"), ("mov", "ecx, ebx"), ("push", "dword ptr [ebp + 0xc]"), ("push", "esi"), ("call", ""),
        ("lea", "ecx, [ebx + 0x1c8]"), ("call", ""),
    ], "apply[13] FUN_6f093ca0：FUN_6f0863a0（SCROLLBAR 定义拷贝，INHERITS 委派目标）→ apply[11] FUN_6f093a60 同参 →"
       "FUN_6f0516f0([def+0x1c8]) 名串（子件绑定臂源）")
    seq(rep, dis, 0x6F093D0C, [
        ("cmp", "dword ptr [ebx + 0x54], 0"), ("mov", "dword ptr [ebp - 0x10c], ecx"), ("je", ""),
        ("cmp", "dword ptr [0x6fbb9ca8], 0"), ("je", ""), ("lea", "ecx, [ebx + 0x1c]"),
    ], "apply[13] 子件臂：名串非空∧布局已求值∧全局门 [0x6fbb9ca8]≠0 → 子件创建带（0x6f093d21..）")
    rep.note("模板语料（War3xLocal StandardTemplates.fdf，explode，sha256 5abcba7a…）："
             "StandardScrollBarTemplate = Width 0.0165＋SliderLayoutVertical＋"
             "ControlBackdrop \"StandardScrollBarBackdrop\"（BACKDROP 子件：BackdropTileBackground／"
             "BackdropBackground GlueScreen-Scrollbar-BackdropBackground.blp／CornerFlags UL|UR|BL|BR|T|L|B|R／"
             "CornerSize 0.008／Insets 0.004×4／EdgeFile GlueScreen-Scrollbar-BackdropBorder.blp／BackdropBlendAll）＋"
             "ScrollBarIncButtonFrame \"StandardScrollBarIncButton\"（BUTTON 0.015×0.015，UpArrow.blp 背板）＋"
             "ScrollBarDecButtonFrame \"StandardScrollBarDecButton\"（BUTTON 0.015×0.015，DownArrow.blp）＋"
             "SliderThumbButtonFrame \"StandardThumbButton\"（BUTTON 0.01×0.01，SinglePlayerSkirmish-ScrollBarKnob.blp 背板）。"
             "子件施加协议＝具名槽属性＋同名子定义（绑定趟同名型门族，增补四事实⑥既档）；"
             "拇指绘制＝CButtonFrame 背板（ControlBackdrop→BACKDROP 子件，E-0223 管线）；"
             "屏 11 空体 ChatScrollBar 只承模板 Width 0.0165（增补四 I 节既档），模板四子件亦随 WITHCHILDREN 克隆（E-0053 事实⑥）。")


def section_d(rep, pe, dis):
    rep.head("\n## D. 洞④：窗口尺寸变化重断行面复核（三标写方全镜像普查）")
    for d in (0x220, 0x224, 0x228):
        r = disp_write_sites(pe, dis, d)
        ta = [a for a, m, o in r if 0x6F0B56E0 <= a < 0x6F0B7000]
        rep.check(len(r) >= 40, "disp 0x%x 写站全镜像＝%d 站（跨类同位移域，含 CTextFrame JustH [+0x220] 等）" % (d, len(r)),
                  str([hx(a) for a, _, _ in r[:8]]))
        rep.note("disp 0x%x 的 CTextArea 带内站（[0x6f0b56e0,0x6f0b7000)）＝%s" % (d, str([hx(a) for a in ta])))
    got = e8stations(pe, VA_ENV_SET)
    rep.check(sorted(got) == [0x6F09B4D9, 0x6F0CF23A], "resize 环境写 FUN_6f0cf660（DAT_6fbbd354/358）直调恰 2＝0x6f09b4d9／0x6f0cf23a"
              "（均不在 CTextArea 带内；E-0334 事实⑦ 环境域复引）", str([hx(s) for s in got]))
    seq(rep, dis, 0x6F0B6000, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("mov", "eax, dword ptr [ebp + 8]"),
        ("mov", "edx, dword ptr [eax + 8]"), ("test", "edx, edx"), ("je", ""),
        ("xor", "eax, eax"), ("cmp", "edx, 0x40100064"), ("jne", ""),
        ("mov", "dword ptr [ecx + 0x220], 1"), ("pop", "ebp"), ("ret", "4"),
    ], "CTextArea 全局事件槽 FUN_6f0b6000：事件 id==0x40100064 → [+0x220]=1（重填行）")
    rep.note("裁定复核（消费注记四洞④沿留口径维持）：尺度 setter FUN_6f0bd7e0 只清 [+0x54] 不置三标（增补四 E-static 既档）；"
             "三标写方全镜像普查中 CTextArea 带内站仅行构建尾/行解析尾/滚到底入口与 MaxLines 落地族（与增补四六站清单对合），"
             "resize 环境（FUN_6f0cf660 及其两调用方）不触及任何三标 ⇒ 窗口尺寸变化不触发重断行定谳维持；"
             "矩形重算走 LazyRect 拉取（+0x54 门），行串不重解析。")
def section_f(rep, pe, dis):
    rep.head("\n## F. 洞⑥：屏 11 slot55 建帧序与按名建帧链（静态逐句）")
    seq(rep, dis, VA_SLOT55, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("sub", "esp, 0x3b0"),
        ("mov", "edx, 0x200"), ("mov", "edi, ecx"), ("call", ""),
        ("call", ""), ("mov", "dword ptr [edi + 0x168], eax"), ("call", ""),
        ("mov", "ecx, dword ptr [edi + 0x168]"), ("call", ""),
        ("or", "dword ptr [edi + 0x10], 2"), ("mov", "edx, edi"), ("or", "dword ptr [edi + 0xc], 2"),
    ], "slot55 序①：FUN_6f09c700(this, 0x200) → FUN_6f30f560()=[+0x168] 本地槽 → FUN_6f30ecd0/FUN_6f30d770(槽) →"
       "屏旗 [+0x10]/[+0xc] |=2")
    seq(rep, dis, 0x6F2BCDA7, [
        ("mov", "ecx, 0x6f97ba50"), ("push", "0"), ("push", "0"), ("push", "0"), ("call", ""),
        ("mov", "dword ptr [edi + 0x1f8], eax"), ("test", "eax, eax"), ("je", ""),
        ("xor", "edx, edx"), ("mov", "ecx, 0x6f983218"), ("call", ""),
        ("test", "eax, eax"), ("add", "eax, 0xb4"), ("mov", "ecx, dword ptr [edi + 0x1f8]"),
        ("push", "1"), ("push", "eax"), ("add", "ecx, 0xb4"), ("call", ""),
    ], "slot55 序②：FUN_6f0909c0(\"TeamSetup\", 0,0,0)=[+0x1f8] 面板根帧（名 0x6f97ba50 实证）→"
       "FUN_6f09ef40(\"TeamSetupContainer\") → SetAllPoints(FUN_6f0bd750)（名 0x6f983218 实证）")
    seq(rep, dis, 0x6F2BCDF2, [
        ("xor", "edx, edx"), ("mov", "ecx, 0x6f97ef70"), ("call", ""),
        ("xor", "edx, edx"), ("mov", "dword ptr [edi + 0x1fc], eax"),
        ("mov", "ecx, 0x6f98322c"), ("call", ""),
        ("cmp", "dword ptr [edi + 0x1fc], 0"), ("mov", "dword ptr [edi + 0x200], eax"),
    ], "slot55 序③：FUN_6f09ef40(\"ChatTextArea\")=[+0x1fc]（名 0x6f97ef70 实证）→ FUN_6f09ef40(\"ChatEditBox\")=[+0x200]"
       "（名 0x6f98322c 实证）；两帧任一空 → 0x6f2bd277 早退（增补三事实① 复核）")
    seq(rep, dis, VA_BYNAME, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("push", "ecx"), ("lea", "eax, [ebp - 4]"), ("push", "eax"),
        ("push", "0"), ("call", ""), ("test", "eax, eax"), ("je", ""),
        ("mov", "eax, dword ptr [eax + 0x18]"), ("ret", ""),
    ], "FUN_6f09ef40＝薄包装 → FUN_6f09f000(名, 0, &out) → [节点+0x18]＝帧")
    seq(rep, dis, VA_BYNAME_CACHE, [
        ("mov", "edi, dword ptr [ebp + 0xc]"), ("mov", "esi, edx"), ("mov", "dword ptr [ebp - 4], ecx"),
        ("mov", "dword ptr [edi], 1"), ("mov", "eax, dword ptr [0x6fbb9eac]"), ("cmp", "eax, -1"), ("je", ""),
        ("and", "eax, esi"), ("lea", "ecx, [eax + eax*2]"), ("mov", "eax, dword ptr [0x6fbb9ea4]"),
        ("lea", "edx, [eax + ecx*4]"), ("mov", "ecx, dword ptr [edx + 8]"),
    ], "FUN_6f09f000＝命名帧实例缓存：桶表 0x6fbb9ea4／掩码 0x6fbb9eac（名 id & 掩码 ×12B 桶）→ 命中 [节点]=名 id →"
       "[节点+0x18]；miss → FUN_6f09fa70（表 0x6fbb9e88）插节点 → FUN_6f0a01d0(节点+0x18, 名)＝实例化")
    seq(rep, dis, VA_INST_ENTRY, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("push", "ebx"), ("mov", "ebx, ecx"),
        ("cmp", "dword ptr [ebx + 0x24], -1"), ("jne", ""), ("xor", "eax, eax"), ("ret", "4"),
    ], "FUN_6f0a01d0＝定义树实例化入口：[节点+0x24]==-1（未绑定义）→ 0；其体续接 INHERITS 施加/工厂派发链"
       "（E-0053 事实⑥ 克隆链／E-0065 APPLY 表既档）")
    seq(rep, dis, VA_PANE_CREATE, [
        ("push", "ebp"), ("mov", "ebp, esp"), ("mov", "esi, edx"), ("push", "ecx"),
        ("mov", "ecx, 0x6fbb9cfc"), ("call", ""), ("mov", "ecx, eax"),
    ], "FUN_6f0909c0（面板根帧创建）：名表 0x6fbb9cfc → FUN_6f06aef0 定义查找 → 实例化续接")
    rep.note("FDF 文本解析入口静态面（查库复引，不重证）：词法 DFA（E-0086）→ 语句/属性 token（E-0069 带名属性注册全表"
             "170 条：Width 0x1e0/Height 0x180→处理器 0x6f074010、TextAreaScrollBar 0x1cc→0x6f08d170、INHERITS 0x18a）→"
             "读侧分发器 FUN_6f0655a0（表 0x6fbb8a98，E-0053 事实⑨）→ 定义叶写站（TEXTAREA 族 FUN_6f08d0xx，"
             "e0325 增补三事实④ 位表）。执行台上机裁单沿留：FUN_6f0a01d0 全实例化链（FDF 文本→定义→INHERITS 分发入口"
             "FUN_6f07aae0→工厂→帧名注册表单例）需全套装载机器上机，本窗以静态全链转录交付；"
             "apply[24]/绑定趟/走查器/apply[13] 的执行台真字节已在增补四 I 节在档（三者全真＋Width 施加叶），"
             "INHERITS 委派链真字节同档（SCROLLBAR→SLIDER→CONTROL→SPRITE→FRAME→BASE 33 槽，E-0053/E-0054/E-0065）。")


def section_g(rep, pe, dis, opts):
    rep.head("\n## G. 语料（模板滚动条原文摘录）")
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
    aL = Archive(local)
    body, st = E.read_any(aL, r"UI\FrameDef\Glue\StandardTemplates.fdf", tb)
    rep.check(body is not None and st == "explode", "StandardTemplates.fdf＝War3xLocal.mpq explode 扇区", st or "")
    txt = body.decode("utf-8", "replace")
    i = txt.find('Frame "SCROLLBAR" "StandardScrollBarTemplate"')
    rep.check(i >= 0, "StandardScrollBarTemplate 块在档", "")
    seg = txt[i:] if i >= 0 else ""
    for tok in ('Width 0.0165,', 'SliderLayoutVertical,',
                'ControlBackdrop "StandardScrollBarBackdrop"',
                'ScrollBarIncButtonFrame "StandardScrollBarIncButton"',
                'ScrollBarDecButtonFrame "StandardScrollBarDecButton"',
                'SliderThumbButtonFrame "StandardThumbButton"',
                'GlueScreen-Scrollbar-BackdropBackground.blp',
                'GlueScreen-Scrollbar-BackdropBorder.blp',
                'GlueScreen-Scrollbar-UpArrow.blp',
                'GlueScreen-Scrollbar-DownArrow.blp',
                'SinglePlayerSkirmish-ScrollBarKnob.blp',
                'Width 0.015,', 'Width 0.01,'):
        rep.check(tok in seg, "模板原文含 %s" % tok, "")
    j = seg.find("}")
    rep.check(j > 0 and "INHERITS" not in seg[:j], "模板块本体无 INHERITS（被继承方；ChatScrollBar 空体继承之，e0325 事实⑥ 既档）", "")


def main():
    dll = None
    opts = {}
    mode = None
    args = sys.argv[1:]
    i = 0
    while i < len(args):
        a = args[i]
        if a == "--write":
            mode = "write"
        elif a == "--check":
            mode = "check"
        elif a == "--mpq":
            i += 1
            opts["mpq"] = args[i]
        elif a == "--mpq2":
            i += 1
            opts["mpq2"] = args[i]
        elif dll is None:
            dll = a
        i += 1
    if dll is None:
        print("usage: probe_e0325g_chatwrap_ev.py <Game.dll> [--mpq P --mpq2 L] [--write|--check]")
        return 2
    sha = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    rep = Report()
    rep.head("# 屏 11 聊天域证据洞六件清账摘要（静态字节＋语料；CHATWRAP-EV，E-0325 增补五，2026-12-09）")
    rep.note("通道：零桥 capstone 逐句钉＋全镜像字节扫描（E8/E9、imm32、disp32/disp8 写形）＋MPQ 语料直读；"
             "零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。执行台上机裁单沿留见 F 节尾注。")
    rep.check(sha == GAME_DLL_SHA256, "Game.dll sha256 对 E-0130 基线", sha[:16] + "…")
    pe = PE(dll)
    dis = Dis(pe)
    for title, fn in (("节 A（洞①事件线）", section_a), ("节 B（洞②断行与行串）", section_b),
                      ("节 C（洞③滚动条）", section_c), ("节 D（洞④三标复核）", section_d),
                      ("节 F（洞⑥建帧序）", section_f), ("节 G（语料）", lambda r, p, d: section_g(r, p, d, opts))):
        try:
            fn(rep, pe, dis)
        except Exception as exc:
            rep.failed += 1
            rep.lines.append("  [FAIL] 节 %s 抛错：%s: %s" % (title, type(exc).__name__, exc))
    lines = "\n".join(rep.lines) + "\n"
    if mode == "write":
        open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n").write(lines)
        print("WROTE %s (%d B)" % (SUMMARY_OUT, len(lines.encode("utf-8"))))
    elif mode == "check":
        prev = open(SUMMARY_OUT, "rb").read()
        got = lines.encode("utf-8")
        print("CHECK %s" % ("OK" if prev == got else "MISMATCH"))
        return 0 if prev == got else 1
    else:
        print(lines)
    print("PASS=%d FAIL=%d SKIP=%d" % (rep.passed, rep.failed, rep.skipped))
    return 1 if rep.failed else 0


if __name__ == "__main__":
    sys.exit(main())
