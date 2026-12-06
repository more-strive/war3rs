# -*- coding: utf-8 -*-
"""
probe_e0211_boolexpr_ev2_emu.py — E-0211 增补Z-2（BOOLEXPR-EV2）uc_emu32 真字节验收向量（2026-12-06）
对局线：让 unicorn 执行盘面 Game.dll 的真实指令流，对拍「由反汇编读出后独立写成」的模型（任务书 Q1–Q5）。
只读盘面文件；不启动、不 attach War3.exe；零 REA job。指令语义由 unicorn 提供，模型侧不含任何执行台状态。
  F0  模拟台标定（uc_emu32.selftest）＋导入键＋比较核跳表/双 ε/vt 槽 30·31/'tcnd' 常量 getter 钉值
  F1  Q1/U2 解析核 FUN_6f266f90：code==0 无特判（哈希键直查→照建非空 CFilterFunc＋'hdlr' J [+0x24]=0）；
      缓存命中恒等（不重借出、不重跑 slot31）；FUN_6f1f5650 直写 [J+0x24]；装码体 0x6f1e76a0 经
      FUN_6f269690 缓存命中后 is-a 'hdlr' 换手（旧引用减一不析构）
  F2  Q1 CFilterFunc::eval 0x6f1e04c0：code==0 ⇒ FUN_6f1da9a0 见 [J+0x24]==0 直返 1 不触出参 ⇒ EAX＝
      未初始化 [ebp-8] 栈残留（同帧先真叶后空叶＝继承上一叶出参值）；J 对失效门零 VM
  F3  Q1/U3 折算环 FUN_6f278bb0＝条件表活走查：臂内真字节 FUN_6f278820/0x6f27b890/0x6f278e90
      头插／删未访／删自身／整表清即时改走查序；头插经真借出链建 tcnd 包装；哨兵双链头槽由 unlink 正常维护
  F4  Q1/沿留③ 调码状态体 FUN_6f1bfac0：a2 出参先清零；retstr 惰建；状态 1/6 ⇒ 释放置空 retstr；
      状态 2 ⇒ FUN_6f18cb00(0x6f966000, 状态+1)；[host+0x10]≠0 时尾部 FUN_6f1cb7a0(域, 深度−1) 回拨
  F5  Q2/B-新①② 力核 0x6f211290＝活下标 0..11 走查＋逐迭代活读计数与过滤指针（臂内换过滤即时生效）；
      ForForce 0x6f2121a0＝活掩码位走查（臂内清位即时跳过）；组走查 0x6f2110e0＝0x6f275d90 调用时快照
      ＋逐项活句柄表门（表项清 0 即跳过）＋回调 0 断走；ForceEnumPlayers 0x6f1e0d90 门序＝
      力借用(0x6f1cf750)先于过滤借用(0x6f1cec10)，力不解析⇒过滤借用零触
  F6  Q3 分发站 0x6f27b0b0 压槽 2/4/5/6（不压 3）＋事件 0x80274 纯计数臂；激发核 0x6f245080 压槽 3(this)
      ＋MINT(a2) 铸句柄＋vt 槽4(record) 分发；PEVT 通知 0x6f25ef50 通用族压槽 3（CTX_P 对→+0x54）／
      特族(0x80212..33,0x80300..0b)先压槽 7 过滤门＋槽 0 单元上下文；GSVT 通知 0x6f25ed00（id==0x80268 门
      ＋槽31 值格＋槽30 比较包装→vt 槽4(route)）；GetTriggerPlayer 0x6f1e5df0＝槽 3 读顶；
      比较核 0x6f1e0540 六 op（跳表 0x80100..05＝LT/LE/EQ·ε2/GE/GT/NE·ε1）＋两槽 30 包装（裸值/int→float）
      ＋INT2F 0x6f053b90 转换站（0/负数/正数位型）
  F7  Q4/U-VE-1 安装体 0x6f7e38c0/e0 与 CTXSWAP 0x6f1c96b0（pair B=REFC_CB, cookie=holder+0x1c；
      pair A=NAME_CB）；回调B 0x6f2698b0（EDX 0/1→真 RETAIN/RELEASE 钩、其余零操作）；回调A 0x6f269860
      名查激发（键=EDX、hit→[gs+0x254]=EDX＋[gs+0x24c]=0x80268＋尾跳 vt[4]；出口失衡实况＝4 推 3 弹，
      两臂均以调用方保存 EBP 值为返回址消费；ECX 仅入 edi 丢弃＝U-VE-1 零差定谳）；解释器真字节四切片
      （0x12 前=EDX 1 释放旧值／后=EDX 0 持有新值／case 0x11 与 0x12 新键=pair A 名查激发）
  F8  Q5/沿留⑥ CTriggerWar3 槽8 0x6f279450→0x6f043dd0 上下文转调（ctx==0 早退双站零调；ctx≠0 按
      +0x48/+0x64 序各 REQAPP+REQFLUSH）
对象内存按静态布局自建（来源：.local/boolexpr-ev2-20261205 各 f_*/p_*/lib_* 反汇编与 e0211 增补Z）。
用法：
  python -I evidence/parsers/probe_e0211_boolexpr_ev2_emu.py            # 输出到 stdout
  python -I evidence/parsers/probe_e0211_boolexpr_ev2_emu.py --write    # 自检全过才写摘要，有败即拒写
  python -I evidence/parsers/probe_e0211_boolexpr_ev2_emu.py --check    # 与在档摘要逐字节对拍
"""
import argparse
import contextlib
import hashlib
import io
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import uc_emu32 as UC  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0211-boolexpr-ev2-emu.txt")
EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# fourCC（MSB-first 读法）
TAG_AGL, TAG_AGA = 0x2B61676C, 0x2B616761            # '+agl' '+aga'
TAG_BEXP, TAG_FLT, TAG_HDLR, TAG_TCND = 0x62457870, 0x2B666C74, 0x68646C72, 0x74636E64
TAG_W3U = 0x2B773375                                  # '+w3u'
TAG_WSCD = 0x77736364                                 # 'wscd'
# is-a 静态父 tag 树（六注册 thunk 父 tag 常量，E-0239 §1；与 e0211 探针一致）
PARENT = {TAG_FLT: TAG_BEXP, 0x624E6F74: TAG_BEXP, 0x62626F70: TAG_BEXP,
          0x62416E64: 0x62626F70, 0x2B624F72: 0x62626F70, TAG_BEXP: 0x2B773361,
          TAG_TCND: TAG_AGA, TAG_HDLR: TAG_AGA}
TAG2FLAVOR = {TAG_FLT: "flt", TAG_HDLR: "hdlr", TAG_TCND: "tcnd"}

VT_FILTER, VT_JASS, VT_TCND = 0x6F966D08, 0x6F966C7C, 0x6F9752A0
VT_INT = 0x6F96FD88                                    # Integer IntMini vt（真值，仅存不调）
PARSE, PARSE_J = 0x6F266F90, 0x6F269690               # 解析核 / 'hdlr' 解析核
SET_HDLR = 0x6F1E76A0                                 # CFilterFunc 槽31：is-a 'hdlr' → 换 [this+0x24]
WRITE_CODE = 0x6F1F5650                               # [J+0x24] = code
EVAL_F, CALL_CODE, VM_RUN = 0x6F1E04C0, 0x6F1DA9A0, 0x6F7E2FA0
VMRUN_HOST, VMRUN_STRNEW, VMRUN_STRFREE = 0x6F1BFAC0, 0x6F7E2F40, 0x6F7E3900
STAT2, DEPTHDEC, CTXFETCH = 0x6F18CB00, 0x6F1CB7A0, 0x6F1C6910
FOLD, AGG, FIRE = 0x6F278BB0, 0x6F279170, 0x6F27C020
ADDCOND, REMCOND, CLRCOND = 0x6F278820, 0x6F27B890, 0x6F278E90
BORROW_TRG, BORROW_COND = 0x6F1D1410, 0x6F1D1190      # 触发器/条件 AGILE 借用解析（替身）
BORROW_BE = 0x6F1CEC10                                # boolexpr AGILE 借用解析（替身）
VM_HOST_CELL, HANDLE_TBL_CELL = 0x6FBE4238, 0x6FBE40A8
ENGINE_ALLOC, ENGINE_FREE = 0x6F120628, 0x6F1205CE
STORM_HASH, STORM_CMP, STORM_REALLOC = 0x6F120694, 0x6F120682, 0x6F12062E
IS_A, TYPE_NODE, CTX_BUILD, LEND, REG_NOTIFY = 0x6F02FBF0, 0x6F0219F0, 0x6F038B20, 0x6F1012B0, 0x6F039050
MINT, RETAIN, RELEASE = 0x6F2651D0, 0x6F2684E0, 0x6F2662E0
MINT_RECALLOC, MINT_FIXUP = 0x6F269320, 0x6F0380B0
INT_CHANGED = 0x6F10D5D0                             # 整变更通知（0x6f039900 尾调；真体走全局列表，替身）
PUSH_H, PUSH_I, POP_H, TOP_H = 0x6F26B980, 0x6F26B920, 0x6F26B710, 0x6F26B670   # 槽栈真体
GET_VM = 0x6F1C3200                                   # [宿主+0x1c] 槽栈对象
DISPATCH, GETTP = 0x6F27B0B0, 0x6F1E5DF0              # 分发站 / GetTriggerPlayer
FIRE_CORE = 0x6F245080                                # 激发核（槽3 压入者）
PEVT_NOTIFY, GSVT_NOTIFY = 0x6F25EF50, 0x6F25ED00
CTX_P, CTX_U, HP_RESOLVE = 0x6F2483C0, 0x6F2486F0, 0x6F044150
CMP_CORE, INT2F = 0x6F1E0540, 0x6F053B90
CMP_RAW, CMP_INT = 0x6F25A100, 0x6F259E60             # 槽30 两包装：裸值 / int→float
TAGGET_FLT, TAGGET_HDLR, TAGGET_W3U = 0x6F1E7300, 0x6F1E7310, 0x6F667470
FORCE_CORE, FORFORCE, GROUP_WALK, SNAP = 0x6F211290, 0x6F2121A0, 0x6F2110E0, 0x6F275D90
FORCE_ADD = 0x6F209E10
PLAYER_GET, ALLI_CHK = 0x6F1C3330, 0x6F1C4FE0
FE_P, FE_RESOLVE = 0x6F1E0D90, 0x6F1CF750             # ForceEnumPlayers native / 力借用解析（替身）
SUB_WALK = 0x6F206680                                 # CEventRegWar3 订阅广播（替身记录）
INSTB0, INSTB1, CTXSWAP, VMGET = 0x6F7E38C0, 0x6F7E38E0, 0x6F1C96B0, 0x6F7E0400
REFC_CB, NAME_CB = 0x6F2698B0, 0x6F269860             # 回调B（引用计数）／回调A（名查激发）（真体）
NAME_LOOKUP, NAME_INS = 0x6F26B810, 0x6F269500        # 名查（真体，Storm #590/#509 替身）／名表插入（真体）
REC_VT = 0x6F9717E0                                   # 激发核记录类静态 vt
SLOT8 = 0x6F279450                                    # CTriggerWar3 槽8（真体）
REQAPP, REQFLUSH = 0x6F0F26E0, 0x6F0F25D0             # 请求域追加/刷出（替身记录）
SL_PRE_IN, SL_PRE_OUT = 0x6F7F1E79, 0x6F7F1ECF        # 解释器 0x12 臂切片（入口=自设帧，出口=站钩停机）
SL_POST_IN, SL_POST_OUT = 0x6F7F1EEA, 0x6F7F1F1C
SL_C11_IN, SL_C11_OUT = 0x6F7F1DA2, 0x6F7F1DCF
SL_NEWK_IN, SL_NEWK_OUT = 0x6F7F1F3E, 0x6F7F1F63
TRAMP = 0x05000100                                    # 蹦床返回站（真体嵌套执行后恢复 EIP/ESP/EAX）
STUB_PAGE = 0x05000000
RET_SENT = 0x05000200                                 # 出口落点哨兵（NAME_CB 失衡实证用）
VT_INT_TAG = 0x696E7401
EPS1_ADDR, EPS2_ADDR, JT_ADDR = 0x6FB59398, 0x6FB59468, 0x6F1E0618

BUF = io.StringIO()
STATE = {"pass": 0, "fail": 0}
_CUR = [None]                       # 当前 Rig（chk 失败时吐其事件流水）


def p(s=""):
    BUF.write(s + "\n")


def chk(tag, cond, msg, got=None):
    STATE["pass" if cond else "fail"] += 1
    if cond:
        p("  [PASS] %s %s" % (tag, msg))
    elif got is not None:
        p("  [FAIL] %s %s || 实测: %s" % (tag, msg, got))
    else:
        ev = _CUR[0]
        p("  [FAIL] %s %s" % (tag, msg))
        p("      trace=%r" % (getattr(ev, "trace", [])[-12:],))
        p("      events=%r" % (getattr(ev, "events", [])[-14:],))


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def u32(v):
    return v & 0xFFFFFFFF


def f32bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


class Rig:
    """真字节执行台。为真者：解析核双表／'hdlr' 写码体／CFilterFunc 求值与槽31／调码体／FUN_6f1bfac0 状态臂／
    折算环与增删清三体／三 native 尾跳／力核与 ForForce 与组走查与快照拷贝／分发站与激发核与两通知／
    GetTriggerPlayer／槽栈四体／比较核与两槽30包装／INT2F／安装体三体／回调B·回调A·名查·名表插入／
    解释器四切片真字节／CTriggerWar3 槽8。
    替身仅限外部世界：类型借出链四环、VM 调码（0x6f7e2fa0）、VM 实例访问器（0x6f7e0400）、句柄铸发/持有/释放、
    播放器表、订阅广播、请求域、Storm 名查散列与重分配、记录类析构（[0x6f9717e0] 槽0 真址）。"""

    def __init__(self, m):
        self.m = m
        self.events = []          # 统一事件流水 (kind, ...)
        self.trace = []
        self.next_handle = 1
        self.lend_flavor = "none"  # 'none'＝本回合预期零借出（违者 raise）
        self.ctx_tag = None        # 最近一次 CTX_BUILD 的 edx tag（_lend 按它分派实例 vt）
        self.vm_run = {"status": 1, "out": 0}
        self.vm_side = []          # [(第 n 次 vmrun, 侧效 callable)]
        self.vm_calls = 0
        self.mint_seq = 0
        self.players = {}
        self.group_cb = {"ret": 1}
        self.group_cb_side = None  # (第 n 次 gcb, callable)
        self.gcb_n = 0
        self.storm_hash_h = 3
        self.borrow_dispatch = None  # {标记: 返回值}；None＝统一 borrow_obj
        self.borrow_obj = 0
        self.cur_trig = 0
        self.swap_on_eval = None   # 叶地址——首评时写 [swap_force+0x38]=swap_target（活过滤指针演示）
        self.swap_force = 0
        self.swap_target = 0
        self.land_log = []
        self.pending = []          # 蹦床 LIFO (esp 恢复值, eax 恢复值, 记名)
        self.fold_mut = {}         # 叶 cond 地址 → (真体, 栈参, 记名)
        self.mut_of = {}           # 叶 cond 地址 → 名
        self.mut_val = {}
        host, vm = m.alloc(0x20), m.alloc(0x2A00)
        self.host, self.vm = host, vm
        m.w32(host + 0x1c, vm)                     # FUN_6f1c3200：[host+0x1c] 非零即原样返回
        m.w32(VM_HOST_CELL, host)
        self.tbl, self.arr = m.alloc(0x40), m.alloc(8 * 256)
        m.w32(self.tbl + 0xc, self.arr)
        m.w32(self.tbl + 0x1c, 256)
        m.w32(HANDLE_TBL_CELL, self.tbl)
        m.w(STUB_PAGE, b"\xc3" * 0x1000)
        self.node = m.alloc(0x80)                  # 类型节点（+0x70 生成器）
        m.w32(self.node + 0x70, 0x06F26AC0)
        self.dom = m.alloc(0x80)                   # '+agl' 域对象：+0x54 借出实例
        self.ctx_cell = m.alloc(0x40)              # FUN_6f1c6910 替身回填的过滤 ctx（FUN_6f1bfac0 换入槽）
        self.h_dom = self.register(self.dom, TAG_AGL)
        m.w32(self.dom + 0xc, TAG_AGL)
        m.w32(self.dom + 0x18, TAG_AGL)            # +0xc '+agl' / +0x18 解析 tag / +0x20 休眠旗（句柄对={+0xc,+0x10} 读法经 _lend 实例）
        # 真表构造器：'hdlr' vm+0x1cc、'flt' vm+0x1f4、名查 vm+0x21c
        m.call(0x6F262610, ecx=vm + 0x1CC)
        m.call(0x6F262590, ecx=vm + 0x1F4)
        m.call(0x6F262690, ecx=vm + 0x21C)
        # 名查预置记录（FUN_6f269860 尾跳用）：[vm+0x244]=记录 vt、[vm+0x248]=0
        m.w32(vm + 0x244, REC_VT, 0)
        # 槽栈预扩（真体压/弹不触发扩容路径）
        self.slots = []
        for i in range(16):
            base = m.alloc(64)
            m.w32(vm + 0x94 + i * 16, 16, 0, base, 16)
            self.slots.append(base)
        # mint 记录池（真 mint 写 [eax]=tag/+0x18 句柄/+0x1c tag；此处全程钩替）
        m.w32(vm + 0x188, 0)                       # 空闲表关闭
        m.w32(vm + 0x198, 0)                       # 句柄基址 0 → 0x100000,0x200000…
        for addr, fn in ((IS_A, self._is_a), (TYPE_NODE, self._type_node), (CTX_BUILD, self._ctx),
                         (LEND, self._lend), (REG_NOTIFY, self._reg), (MINT, self._mint),
                         (RETAIN, self._retain), (RELEASE, self._release),
                         (MINT_RECALLOC, self._minalloc), (MINT_FIXUP, self._nop0),
                         (VM_RUN, self._vmrun), (VMRUN_STRNEW, self._strnew),
                         (VMRUN_STRFREE, self._strfree), (STAT2, self._stat2), (DEPTHDEC, self._depth),
                         (CTXFETCH, self._ctxfetch), (PLAYER_GET, self._player), (ALLI_CHK, self._alli),
                         (BORROW_TRG, self._borrow), (BORROW_COND, self._borrow), (BORROW_BE, self._borrow),
                         (FE_RESOLVE, self._borrow), (SUB_WALK, self._subwalk), (VMGET, self._vmget),
                         (REQAPP, self._reqapp), (REQFLUSH, self._reqflush), (INT_CHANGED, self._intchg)):
            m.add_func_hook(addr, fn)
        rec_dtor = m.r32(REC_VT)                   # 记录类 vt 槽0（真址——替身登记，尾部 rc1→0 析构站）
        self.rec_dtor_addr = rec_dtor
        m.add_func_hook(rec_dtor, self._recdtor)
        self._storm(m)

    # ---------- Storm 导入替身 ----------
    def _storm(self, m):
        names = {slot: (dll, nm) for dll, nm, slot, _ in m.imports}

        def thunk_slot(va):
            if m.r(va, 2) != b"\xff\x25":
                raise UC.EmuError("0x%08x 不是导入转跳" % va)
            return m.r32(va + 2)

        alloc_key = names.get(thunk_slot(ENGINE_ALLOC))
        free_key = names.get(thunk_slot(ENGINE_FREE))
        m.install_engine_alloc(alloc_key, free_key)
        hash_key = names.get(thunk_slot(STORM_HASH))
        cmp_key = names.get(thunk_slot(STORM_CMP))
        realloc_key = names.get(thunk_slot(STORM_REALLOC))
        self.storm_keys = (hash_key[1], cmp_key[1])

        def s590(mm, ab):                          # 名散列：键原样记录（断言=cookie 地址），恒定散列
            self.events.append(("s590", mm.r32(ab)))
            return 0, self.storm_hash_h

        def s509(mm, ab):                          # 名比较：前 8 字节相等 ⇒ 0（命中）；真体清栈 0x10（3 参＋1 槽）
            a, b = mm.r32(ab, 2)
            ka, kb = mm.r(a, 8), mm.r(b, 8)
            self.events.append(("s509", a, b, ka, kb))
            return 4, 0 if ka == kb else 1

        def srealloc(mm, ab):                      # 重分配：弃旧新分配（5 实参 stdcall）
            return 5, mm.alloc(mm.r32(ab + 4))

        m.set_import(hash_key, s590)
        m.set_import(cmp_key, s509)
        m.set_import(realloc_key, srealloc)

    # ---------- 替身 ----------
    @staticmethod
    def _ecx(mach):
        return mach.mu.reg_read(xr.UC_X86_REG_ECX)

    @staticmethod
    def _edx(mach):
        return mach.mu.reg_read(xr.UC_X86_REG_EDX)

    def _nop0(self, mach, argbase):
        return 0, u32(self._ecx(mach))

    def _vmget(self, mach, argbase):               # 0x6f7e0400 真体=深层 VM 单例链；替身回执行台 VM
        return 0, self.vm

    def _is_a(self, mach, argbase):                # fastcall(ecx=tag, edx=want) 裸 ret：父链命中或 '+aga' 直通
        tag, want = self._ecx(mach), self._edx(mach)
        t = tag
        for _ in range(8):
            if t == want:
                return 0, 1
            t = PARENT.get(t)
            if t is None:
                break
        return 0, int(want == TAG_AGA)

    def _type_node(self, mach, argbase):           # FUN_6f0219f0(tag) → 类型节点（裸 ret）
        return 0, self.node

    def _ctx(self, mach, argbase):                 # FUN_6f038b20(&ctx, tag, gen) — tag 走 EDX
        self.ctx_tag = self._edx(mach)
        self.events.append(("ctxbuild", self.ctx_tag))
        return 1, 0

    def _lend(self, mach, argbase):                # FUN_6f1012b0(&ctx, 1, 1) → 域对象；[dom+0x54]=新实例
        flavor = TAG2FLAVOR.get(self.ctx_tag)
        if flavor is None:
            raise UC.EmuError("意外借出（ctx_tag=0x%08x）" % (self.ctx_tag or 0))
        w = self.m.alloc(0x28)
        vt = self.m.alloc(32 * 4)
        self.m.w(vt, self.m.r({"flt": VT_FILTER, "hdlr": VT_JASS, "tcnd": VT_TCND}[flavor], 32 * 4))
        self.m.w32(vt, STUB_PAGE + 0x40)           # 槽0 删除析构＝记录替身
        self.m.w32(vt + 0x5C, STUB_PAGE + 0x50)    # 槽23 拆接＝记录替身
        self.m.w32(w, vt, 1, 0, self.h_dom, TAG_AGL, 0, 0, 0, 0, 0)
        if flavor == "tcnd":
            self.m.w32(w + 0x24, 0)
        self.m.w32(self.dom + 0x54, w)
        self.events.append(("lend", flavor, w))
        return 1, self.dom

    def _reg(self, mach, argbase):                 # FUN_6f039050(obj, 0x80267, vm) 记录
        a = mach.r32(argbase, 2)
        self.events.append(("reg", self._ecx(mach), a[0], a[1]))
        return 2, 0

    def _mint(self, mach, argbase):                # FUN_6f2651d0(vm, value, flag)：值须带 {+0xc,+0x10} 对
        val, flag = mach.r32(argbase, 2)
        ok = 0
        if val:
            h, t = mach.r32(val + 0xC, 2)
            ok = int(1 <= h < 256 and self.m.r32(self.arr + h * 8) == 0xFFFFFFFE
                     and self.m.r32(self.m.r32(self.arr + h * 8 + 4) + 0x18) == t)
        self.mint_seq += 1
        hdl = 0x100000 * self.mint_seq
        self.events.append(("mint", val, flag, ok, hdl))
        return 2, hdl

    def _retain(self, mach, argbase):
        self.events.append(("retain", self._ecx(mach), mach.r32(argbase)))
        return 1, 0

    def _release(self, mach, argbase):
        self.events.append(("release", self._ecx(mach), mach.r32(argbase)))
        return 1, 0

    def _recdtor(self, mach, argbase):             # [0x6f9717e0] 槽0 记录析构（真址替身：rc 归零站）
        self.events.append(("recdtor", self._ecx(mach)))
        return 0, 0

    def _minalloc(self, mach, argbase):            # FUN_6f269320(tag,0,0) → 0x20 记录块
        rec = self.m.alloc(0x20)
        self.events.append(("mintrec", rec))
        return 3, rec

    def _vmrun(self, mach, argbase):               # FUN_6f7e2fa0(ecx=retstr, edx=code；栈 5 实参 ret 0x14)
        a = mach.r32(argbase, 5)
        if a[1]:
            mach.w32(a[1], self.vm_run["out"])
        self.vm_calls += 1
        self.events.append(("vmrun", self._ecx(mach), self._edx(mach), a[1], self.vm_run["out"]))
        for n, fn in list(self.vm_side):
            if n == self.vm_calls:
                fn(self)
        return 5, self.vm_run["status"]

    def _strnew(self, mach, argbase):
        self.events.append(("strnew", self._ecx(mach)))
        return 0, 0x2ABCDEF0

    def _strfree(self, mach, argbase):
        self.events.append(("strfree", self._ecx(mach)))
        return 0, 0

    def _stat2(self, mach, argbase):               # FUN_6f18cb00(0x6f966000, 状态+1) fastcall
        self.events.append(("stat2", self._ecx(mach), self._edx(mach)))
        return 0, 0

    def _depth(self, mach, argbase):               # FUN_6f1cb7a0(&域, 深度−1)
        self.events.append(("depthdec", self._ecx(mach), mach.r32(argbase)))
        return 1, 0

    def _ctxfetch(self, mach, argbase):            # FUN_6f1c6910(vm+0xc) → 固定 ctx
        self.events.append(("ctxfetch", self._ecx(mach)))
        return 0, self.ctx_cell

    def _player(self, mach, argbase):
        i = mach.r32(argbase)
        pl = self.players.get(i, 0)
        self.events.append(("playerget", i, pl))
        return 1, pl

    def _alli(self, mach, argbase):
        self.events.append(("alli", self._ecx(mach), mach.r32(argbase, 2)[1]))
        return 2, 0

    def _borrow(self, mach, argbase):              # AGILE 借用解析替身
        if self.borrow_dispatch is not None:
            v = self.borrow_dispatch.get(self._ecx(mach), 0)
        else:
            v = self.borrow_obj
        self.events.append(("borrow", self._ecx(mach), v))
        return 0, v

    def _subwalk(self, mach, argbase):
        self.events.append(("subwalk", self._ecx(mach), mach.r32(argbase)))
        return 1, 0

    def _reqapp(self, mach, argbase):              # FUN_6f0f26e0(ctx, out, idx)
        a = mach.r32(argbase, 2)
        self.events.append(("reqapp", self._ecx(mach), a[0], a[1]))
        return 2, 0

    def _reqflush(self, mach, argbase):            # FUN_6f0f25d0(ctx, a1, 1, [out+8])
        a = mach.r32(argbase, 3)
        self.events.append(("reqflush", self._ecx(mach), a[0], a[1], a[2]))
        return 3, 0

    def _intchg(self, mach, argbase):              # FUN_6f10d5d0(obj, 旧值, 0)——整变更通知（全局列表，替身）
        self.events.append(("intchg", self._ecx(mach), mach.r32(argbase, 2)[0]))
        return 2, 0

    # ---------- 事件过滤 ----------
    def ev(self, *kinds):
        return [e for e in self.events if e[0] in kinds]

    def slot_top(self, i):
        cnt = self.m.r32(self.vm + 0x94 + i * 16 + 4)
        if cnt == 0:
            return 0
        base = self.m.r32(self.vm + 0x94 + i * 16 + 8)
        return self.m.r32(base + 4 * cnt - 4)

    # ---------- 对象构造 ----------
    def register(self, obj, tag):
        h = self.next_handle
        self.next_handle += 1
        self.m.w32(self.arr + h * 8, 0xFFFFFFFE, obj)
        return h

    def set_int(self, cell, value, tag=VT_INT_TAG):
        """IntMini{vt, 0, 句柄, tag}；整数对象 +0x78=值（FUN_6f039860/0x6f039900 真体读/写）。"""
        obj = self.m.alloc(0x80)
        self.m.w32(obj + 0x18, tag)
        self.m.w32(obj + 0x78, value)
        self.m.w32(cell, VT_INT, 0, self.register(obj, tag), tag)
        return obj

    def make_player(self, idx):
        """自洽播放器对象：{+0xc 句柄,+0x10/+0x18 '+agl',+0x20 活}＋vt 槽7='wscd'＋[+0x270]=在场。"""
        m = self.m
        pl = m.alloc(0x280)
        h = self.register(pl, TAG_AGL)
        vt = m.alloc(32 * 4)
        m.w32(vt + 0x1C, TAGG_WSCD)                # 槽7 → 'wscd' getter 替身
        m.w32(pl, vt)
        m.w32(pl + 0xc, h, TAG_AGL)
        m.w32(pl + 0x18, TAG_AGL)
        m.w32(pl + 0x270, 1)
        self.players[idx] = pl
        return pl

    def loan_cell(self, loan):
        """专用域格：{+0xc '+agl', +0x18 tag, +0x20 活, +0x54 借出}——CTX_P/CTX_U/HP_RESOLVE 读 +0x54。"""
        c = self.m.alloc(0x80)
        h = self.register(c, TAG_AGL)
        self.m.w32(c + 0xc, TAG_AGL, 0, 0, TAG_AGL)
        self.m.w32(c + 0x54, loan)
        return h, c

    def pair_cell(self, loan):
        """外层 {+0x20/+0x24}={句柄,tag} 对→域格（CTX_P 形），自洽 {+0xc,+0x10} 对（MINT 形）。"""
        m = self.m
        h_dom, _ = self.loan_cell(loan)
        cell = m.alloc(0x40)
        h_s = self.register(cell, TAG_AGL)
        m.w32(cell, 0, 0, h_s, TAG_AGL, TAG_AGL, 0, 0, 0, h_dom, TAG_AGL)
        return cell

    def domain(self, tag):
        c = self.m.alloc(0x80)
        h = self.register(c, tag)
        self.m.w32(c + 0xc, TAG_AGL, 0, 0, tag)
        return c, h

    def trig(self, kind=0, gate=None):
        """CTriggerWar3 实例形：+0xc/+0x10 域对；+0x34/+0x38 条件表空头；+0x48 kind IntMini；
        +0x58/+0x5c/+0x60 计数；+0x64 门 IntMini。"""
        t = self.m.alloc(0x80)
        cell, h = self.domain(0x2B747267)          # '+trg'
        self.m.w32(t + 0xc, h, 0x2B747267)
        self.m.w32(t + 0x34, t + 0x34, u32(~(t + 0x34)))
        self.set_int(t + 0x48, kind)
        if gate is not None:
            self.set_int(t + 0x64, gate)
        else:
            self.m.w32(t + 0x64, 0xFFFFFFFF, 0xFFFFFFFF)
        return t

    def wrapper(self, cond):
        """tcnd 包装：私有 vt（真 VT_TCND 拷贝＋槽0/槽23 记录替身）；{+0xc,+0x10} 对；+0x24=条件。"""
        m = self.m
        vt = m.alloc(32 * 4)
        m.w(vt, m.r(VT_TCND, 32 * 4))
        m.w32(vt, STUB_PAGE + 0x40)
        m.w32(vt + 0x5C, STUB_PAGE + 0x50)     # 槽23 拆接＝记录替身（勿与上句连续打包）
        w = m.alloc(0x28)
        m.w32(w, vt, 2, 0, self.h_dom, TAG_AGL, 0, 0, 0, 0, cond)
        return w

    def mut_leaf(self, name):
        """叶条件：vt 槽7='+flt' getter 替身、槽30=MUT_EVAL 站（值查 mut_val、重定向查 fold_mut）。"""
        m = self.m
        vt = m.alloc(32 * 4)
        m.w(vt, m.r(VT_FILTER, 32 * 4))
        m.w32(vt + 0x1C, TAGG_FLT)                 # 槽7 → '+flt'
        m.w32(vt + 0x78, MUT_EVAL)                 # 槽30 → 叶求值站
        obj = m.alloc(0x28)
        m.w32(obj, vt, 99, 0, self.h_dom, TAG_AGL, 0, 0, 0, 0, 0)
        self.mut_of[obj] = name
        self.mut_val[name] = 1
        return obj

    def link_wraps(self, trig, wraps):
        """手工按 FUN_6f278820 布链：头 +0x34=最新、+0x38=最旧；节点 0xc {+0 旧, +4 新, +8 包装}。"""
        m, head, nodes = self.m, trig + 0x34, []
        for w in wraps:
            n = m.alloc(0xC)
            m.w32(n, 0, 0, w)
            nodes.append(n)
        for i, n in enumerate(nodes):
            m.w32(n, nodes[i - 1] if i else head)
            m.w32(n + 4, nodes[i + 1] if i + 1 < len(nodes) else u32(~head))
        if nodes:
            m.w32(head, nodes[-1], nodes[0])
        return nodes

    def unit_cell(self, tag=TAG_W3U):
        """组内引用：包装 {vt 槽7 '+w3u', +4 引用计数, +0xc/+0x10 对}＋域格 {+0x18 tag, +0x54 单元}。"""
        m = self.m
        cell = m.alloc(0x60)
        h = self.register(cell, tag)
        m.w32(cell + 0xc, TAG_AGL, 0, 0, tag, 0, 0, 0, 0)
        unit = m.alloc(0x40)
        m.w32(cell + 0x54, unit)
        vt = m.alloc(32 * 4)
        m.w32(vt + 0x1C, TAGG_W3U)                 # 槽7 → '+w3u'
        ref = m.alloc(0x18)
        m.w32(ref, vt, 5, 0, h, tag)
        return ref, cell, unit

    # ---------- 调用 ----------
    def run(self, entry, ecx=None, edx=None, args=()):
        self.events = []
        self.trace = []
        eax, esp = self.m.call(entry, args=args, ecx=ecx, edx=edx)
        if esp != UC.STACK_TOP - 0x100:
            raise UC.EmuError("栈未平衡：入口 0x%08x esp=0x%08x" % (entry, esp))
        return eax

    def run_slice(self, entry, ebx, esi, edi, ebp, frame_writes, eax=0, stack_pad=0x80):
        """解释器切片执行：自设 EBX/ESI/EDI/EBP/EAX（合成帧）与栈，真字节跑至出口站钩或落点哨兵停机。"""
        m = self.m
        mu = m.mu
        self.events = []
        self.trace = []
        esp = UC.STACK_TOP - stack_pad
        for addr, val in frame_writes:
            m.w32(addr, val)
        mu.reg_write(xr.UC_X86_REG_EBX, ebx)
        mu.reg_write(xr.UC_X86_REG_ESI, esi)
        mu.reg_write(xr.UC_X86_REG_EDI, edi)
        mu.reg_write(xr.UC_X86_REG_EBP, ebp)
        mu.reg_write(xr.UC_X86_REG_ESP, esp)
        mu.reg_write(xr.UC_X86_REG_EAX, eax)
        mu.reg_write(xr.UC_X86_REG_ECX, 0)
        mu.reg_write(xr.UC_X86_REG_EDX, 0)
        m.pending_error = None
        mu.emu_start(entry, UC.MAGIC, 0, 400000)
        if m.pending_error is not None:
            raise m.pending_error
        if mu.reg_read(xr.UC_X86_REG_EIP) != UC.MAGIC:
            raise UC.EmuError("切片未达停点（eip=0x%08x）" % mu.reg_read(xr.UC_X86_REG_EIP))

    def run_cb(self, entry, ecx=None, edx=None, ebp_val=None, args=()):
        """自定义帧调用：返回址=RET_SENT 哨兵站；调用方 EBP 值可指定（默认亦=RET_SENT）。
        用于 FUN_6f269860 出口失衡实证——真字节的 ret/尾跳以「调用方保存 EBP 值」为返回址消费。"""
        m = self.m
        mu = m.mu
        self.events = []
        self.trace = []
        esp = UC.STACK_TOP - 0x100
        for v in reversed(args):
            esp -= 4
            m.w32(esp, v)
        esp -= 4
        m.w32(esp, RET_SENT)                       # 返回址槽＝哨兵站
        mu.reg_write(xr.UC_X86_REG_ESP, esp)
        mu.reg_write(xr.UC_X86_REG_EBP, ebp_val if ebp_val is not None else RET_SENT)
        mu.reg_write(xr.UC_X86_REG_ECX, ecx if ecx is not None else 0)
        mu.reg_write(xr.UC_X86_REG_EDX, edx if edx is not None else 0)
        mu.reg_write(xr.UC_X86_REG_EAX, 0)
        mu.reg_write(xr.UC_X86_REG_EBX, 0)
        mu.reg_write(xr.UC_X86_REG_ESI, 0)
        mu.reg_write(xr.UC_X86_REG_EDI, 0)
        m.pending_error = None
        self.land_log = []
        mu.emu_start(entry, UC.MAGIC, 0, 400000)
        if m.pending_error is not None:
            raise m.pending_error
        eip = mu.reg_read(xr.UC_X86_REG_EIP)
        if eip != UC.MAGIC:
            raise UC.EmuError("自定义帧调用未落哨兵（eip=0x%08x）" % eip)
        return self.land_log


# ---------- 记录型桩页（真 vt 槽位替换用，机器码为一 ret；行为由钩子记录） ----------
REC_DTOR, REC_DETACH, TAGG_FLT, TAGG_W3U, TAGG_WSCD = (STUB_PAGE + 0x40, STUB_PAGE + 0x50,
                                                       STUB_PAGE + 0x60, STUB_PAGE + 0x80, STUB_PAGE + 0xA0)
MUT_EVAL, ROUTE_REC, GROUPCB = STUB_PAGE + 0x70, STUB_PAGE + 0x90, STUB_PAGE + 0xB0


def wire_record_stubs(r):
    """桩页一 ret 指令＋各钩子（走真字节前被钩子短路，行为由 Python 记录）。MUT_EVAL 为站点钩（支持重定向）。"""
    m = r.m
    m.w(STUB_PAGE, b"\xc3" * 0x1000)               # 全页 ret（裸 ret＝本面只当占位）
    m.add_func_hook(REC_DTOR, lambda mm, ab: (r.events.append(("dtor", r._ecx(mm))), (0, 0))[1])
    m.add_func_hook(REC_DETACH, lambda mm, ab: (r.events.append(("detach", r._ecx(mm))), (0, 0))[1])
    m.add_func_hook(TAGG_FLT, lambda mm, ab: (0, TAG_FLT))
    m.add_func_hook(TAGG_W3U, lambda mm, ab: (0, TAG_W3U))
    m.add_func_hook(TAGG_WSCD, lambda mm, ab: (0, TAG_WSCD))
    m.add_func_hook(GROUPCB, lambda mm, ab: _group_cb(r, mm, ab))
    m.add_func_hook(ROUTE_REC, lambda mm, ab: _route_rec(r, mm, ab))
    m.add_site_hook(MUT_EVAL, lambda mm: _mut_eval(r, mm))
    m.add_site_hook(RET_SENT, lambda mm: _ret_sent(r, mm))


def _mut_eval(r, m):
    """叶求值站（站点形）：对拍 func-hook 语义手工完成；fold_mut 命中即真体重定向（同上下文嵌套）。"""
    mu = m.mu
    esp = mu.reg_read(xr.UC_X86_REG_ESP)           # ＝调用帧：[esp]＝返回址
    ecx = mu.reg_read(xr.UC_X86_REG_ECX)
    name = r.mut_of.get(ecx)
    if name is None:
        raise UC.EmuError("MUT_EVAL 未登记叶 ECX=0x%08x" % ecx)
    r.trace.append(name)
    v = r.mut_val[name]
    if isinstance(v, list):                        # 脚本序值（逐次弹出）
        v = v.pop(0) if v else 1
    if r.swap_on_eval is not None and r.swap_on_eval == ecx:
        r.m.w32(r.swap_force + 0x38, r.swap_target)  # 臂内换过滤（力核逐迭代活读 [force+0x38]）
        r.swap_on_eval = None
    spec = r.fold_mut.get(ecx)                     # 臂内真体：[esp-8]=TRAMP,[esp-4]=栈参 → 体 → TRAMP 回站
    if spec is not None and spec[0]:
        body, arg, note = spec
        m.w32(esp - 8, TRAMP, arg if arg is not None else 0)
        mu.reg_write(xr.UC_X86_REG_ESP, esp - 8)
        mu.reg_write(xr.UC_X86_REG_ECX, r.cur_trig)
        r.pending.append((esp, v, note))
        mu.reg_write(xr.UC_X86_REG_EIP, body)
        return
    mu.reg_write(xr.UC_X86_REG_EAX, v)             # 平凡返回：EAX=v、弹返回址
    mu.reg_write(xr.UC_X86_REG_ESP, esp + 4)
    mu.reg_write(xr.UC_X86_REG_EIP, m.r32(esp))


def _group_cb(r, mm, ab):
    ref, ctx = mm.r32(ab, 2)
    r.events.append(("gcb", ref, ctx))
    r.gcb_n += 1
    if r.group_cb_side is not None and r.group_cb_side[0] == r.gcb_n:
        r.group_cb_side[1](r)
    return 2, r.group_cb["ret"]


def _route_rec(r, mm, ab):
    evt = mm.r32(ab)
    r.events.append(("route", r._ecx(mm), evt, mm.r32(evt + 8) if evt else 0))
    return 1, 1


def _ret_sent(r, m):
    """出口落点哨兵：记录落点（来自调用方保存 EBP 值或普通返回址）；随后停机。"""
    mu = m.mu
    esp = mu.reg_read(xr.UC_X86_REG_ESP)
    r.land_log.append((mu.reg_read(xr.UC_X86_REG_EIP), esp, mu.reg_read(xr.UC_X86_REG_EAX)))
    mu.reg_write(xr.UC_X86_REG_EIP, UC.MAGIC)


def _tramp(m, r):
    """真体嵌套执行后的回站：恢复 EAX＝叶值、EIP＝返回址、ESP＝重定向前帧。"""
    mu = m.mu
    esp0, v, note = r.pending.pop()
    eax = mu.reg_read(xr.UC_X86_REG_EAX)
    r.events.append(("tramp", note, eax))
    mu.reg_write(xr.UC_X86_REG_EAX, v)
    mu.reg_write(xr.UC_X86_REG_ESP, esp0 + 4)   # esp0＝调用后帧（含已推返回址）；+4＝桩 ret 弹回调用前
    mu.reg_write(xr.UC_X86_REG_EIP, m.r32(esp0))


def f0():
    p("\n§F0 模拟台标定")
    sha = sha256_file(GAME_DLL)
    p("目标: Game.dll sha256 %s" % sha)
    chk("F0.sha", sha == EXPECTED_GAME_SHA256, "Game.dll sha256 与在档一致")
    m = UC.Machine(GAME_DLL)
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        ok = UC.selftest(m)
    chk("F0.selftest", ok, "uc_emu32 标定自检：%s" % buf.getvalue().strip().split("\n")[-1])
    m.mu.mem_map(0, 0x1000)                    # SEH 序言读写 fs:[0]
    m.mu.mem_map(STUB_PAGE, 0x1000)
    names = {slot: (dll, nm) for dll, nm, slot, _ in m.imports}

    def thunk_slot(va):
        if m.r(va, 2) != b"\xff\x25":
            raise UC.EmuError("0x%08x 不是导入转跳" % va)
        return m.r32(va + 2)

    ok_alloc = names.get(thunk_slot(ENGINE_ALLOC)) and names.get(thunk_slot(ENGINE_FREE))
    storm_names = [names.get(thunk_slot(v)) for v in (STORM_HASH, STORM_CMP)]
    chk("F0.keys", ok_alloc and all(storm_names),
        "导入键齐：分配/释放＋Storm 名查两桩＝%s/%s" % (storm_names[0][1], storm_names[1][1]))
    # 字节钉值：比较核跳表＋双 ε＋三类 vt 槽30/31＋'tcnd' 常量 getter
    jt = m.r32(JT_ADDR, 6)
    want_jt = (0x6F1E0591, 0x6F1E05A6, 0x6F1E05BB, 0x6F1E05EA, 0x6F1E05FF, 0x6F1E055E)
    eps1, eps2 = m.rf(EPS1_ADDR), m.rf(EPS2_ADDR)
    chk("F0.jt", jt == list(want_jt),
        "比较核跳表 0x6f1e0618＝{0x80101→0x6f1e0591(LT),0x80102→05a6(LE),0x80103→05bb(EQ·ε2),"
        "0x80104→05ea(GE),0x80105→05ff(GT),0x80106→055e(NE·ε1)}（索引＝op−0x80101；0x80100 越界 ja→0）")
    chk("F0.eps", f32bits(eps1) == 0x3A83126F and f32bits(eps2) == 0x3456BF95,
        "双 ε 位型：NE·ε1 [0x6fb59398]=0x3A83126F（0.001）、EQ·ε2 [0x6fb59468]=0x3456BF95"
        "（2.0000000233721948e-07）——与 E-0242 登记 ε=2e-7/0.001 同值")
    sl = {n: (m.r32(vt + 0x78), m.r32(vt + 0x7c)) for n, vt in
          (("FILTER", VT_FILTER), ("TCND", VT_TCND), ("JASS", VT_JASS))}
    chk("F0.vt", sl["FILTER"] == (EVAL_F, SET_HDLR) and sl["TCND"] == (0x69725443, 0x72656767)
        and sl["JASS"][0] == 0x6FA75944,
        "vt 槽30/31 钉值：CFilterFunc=(0x6f1e04c0,0x6f1e76a0)；CTriggerCondition=(0x69725443,'regg')＝类名池"
        "（非求值接收者）；CJassFunc 槽30=0x6fa75944（类名池）")
    chk("F0.tcndtag", m.r(0x6F27A1A0, 5) == b"\xb8\x64\x6e\x63\x74",
        "0x6f27a1a0＝mov eax,0x74636e64（'tcnd' 常量 getter 真体，TriggerAddCondition 借出链 tag 源）")
    return m


def f1(r):
    p("\n§F1 Q1/U2 解析核 FUN_6f266f90（ECX=vm, 栈参=code；ret 4）：code==0 无特判")
    m = r.m
    # code=0：借出 '+flt' 实例（真 CFilterFunc vt）→ 挂 code=0 的 CJassFunc
    f0_ = r.run(PARSE, ecx=r.vm, args=(0,))
    lends = r.ev("lend")
    ok = f0_ != 0 and [e[1] for e in lends] == ["flt", "hdlr"]
    j = m.r32(f0_ + 0x24)
    chk("F1.null", ok and j != 0 and m.r32(f0_ + 4) == 2 and m.r32(j + 0x24) == 0
        and m.r32(m.r32(j) + 0x1c) == TAGGET_HDLR and m.r32(m.r32(f0_) + 0x1c) == TAGGET_FLT
        and m.r32(m.r32(f0_) + 0x78) == EVAL_F and m.r32(m.r32(f0_) + 0x7c) == SET_HDLR,
        "code==0 ⇒ 照常建非空 CFilterFunc（vt=真 0x6f966d08、[F+4]=2 两手换入）并挂 'hdlr' J（[J+0x24]=code=0、"
        "vt=真 0x6f966c7c）——哈希键=code 直查无零特判；借出序 '+flt'→'hdlr'（得 F=0x%08x J=0x%08x）" % (f0_, j),
        got="[F+4]=%d [J+0x24]=%x vtF=%s vtJ=%s" % (m.r32(f0_ + 4), m.r32(j + 0x24) if j else -1,
            m.r(m.r32(f0_), 4).hex() if f0_ else chr(45), m.r(m.r32(j), 4).hex() if j else chr(45)))
    regs = [e for e in r.ev("reg")]
    chk("F1.reg", len(regs) == 2 and all(e[2] == 0x80267 for e in regs),
        "两实例各 FUN_6f039050(·, 0x80267, vm) 登记 1 次（F 与 J 各一）")
    # 同 code 二次：缓存命中恒等（不再借出、不重跑 slot31）
    r.events = []
    r.lend_flavor = "none"
    f0b = r.run(PARSE, ecx=r.vm, args=(0,))
    chk("F1.cache", f0b == f0_ and r.ev("lend") == [] and r.ev("ctxbuild") == [],
        "二次同 code ⇒ 缓存命中恒等返回 F，零借出零上下文（对 {F+0xc,+0x10}→'+agl' 格＋[格+0x20]==0 验旧缓存）")
    # 非 0 code：真体 FUN_6f1f5650 写 [J+0x24]=code
    f1_ = r.run(PARSE, ecx=r.vm, args=(1234,))
    j1 = m.r32(f1_ + 0x24)
    chk("F1.code1234", f1_ != f0_ and j1 != 0 and m.r32(j1 + 0x24) == 1234,
        "code=1234 ⇒ 新缓存节点，J'[+0x24]=1234（真体 FUN_6f1f5650 直写）")
    # 槽31 直调：实参＝裸码（体内 FUN_6f269690(vm, 77) 解析/建 'hdlr' J）——用一次性 F888 防污染 F0
    f_t = r.run(PARSE, ecx=r.vm, args=(888,))
    j2 = r.run(PARSE_J, ecx=r.vm, args=(77,))
    r.events = []
    old = m.r32(f_t + 0x24)
    rc0 = m.r32(j2 + 4)
    rc_o0 = m.r32(old + 4)
    r.run(SET_HDLR, ecx=f_t, args=(77,))
    chk("F1.seth", r.ev("lend") == [] and m.r32(f_t + 0x24) == j2 and m.r32(j2 + 4) == rc0 + 1,
        "FUN_6f1e76a0(F888, 77)：体内 FUN_6f269690(vm,77) 缓存命中恒等（零借出）→ is-a 'hdlr' 过 ⇒ "
        "[F888+0x24]=J77、[J77+4]+1；旧 J888 引用减一未析构（缓存节点仍持有，rc 3→2）")
    chk("F1.oldkeep", old != 0 and m.r32(old + 4) == rc_o0 - 1 and m.r32(old + 0x24) == 888
        and m.r32(f_t + 0x24) == j2,
        "换手旧引用只减一（J888 rc %d→%d；缓存节点仍持有、[J888+0x24]=888 保持；F888 换持 J77）"
        "——换码不自减到位" % (rc_o0, rc_o0 - 1),
        got='old=%08x rc=%d->%d code=%x j2rc=%d->%d' % (old, rc_o0, m.r32(old + 4), m.r32(old + 0x24), rc0, m.r32(j2 + 4)))


def f2(r):
    p("\n§F2 Q1 CFilterFunc::eval 0x6f1e04c0：code==0 ⇒ FUN_6f1da9a0 返 1 不写出参 ⇒ 读未初始化 [ebp-8]")
    m = r.m
    fnul = r.run(PARSE, ecx=r.vm, args=(0,))
    freal = r.run(PARSE, ecx=r.vm, args=(4321,))
    seed = UC.STACK_TOP - 0x110                 # eval 入口帧 [ebp-8]＝栈顶−0x110（本台顶层帧形）
    m.w32(seed, 0x5A5A1234)
    got = r.run(EVAL_F, ecx=fnul)
    chk("F2.residue", got == 0x5A5A1234,
        "空码叶 eval → 0x5a5a1234（恰为种入 [ebp-8] 的栈残留字；FUN_6f1da9a0 见 [J+0x24]==0 直返 1 不触出参）",
        got=hex(got) + " seed-cell=%x" % m.r32(UC.STACK_TOP - 0x110))
    # 同帧先真叶（VM 出参 0x22222222、状态 1）后空叶：空叶继承上一叶出参
    r.vm_run = {"status": 1, "out": 0x22222222}
    got_real = r.run(EVAL_F, ecx=freal)
    vmcalls = [e for e in r.ev("vmrun")]
    got_null2 = r.run(EVAL_F, ecx=fnul)
    chk("F2.carry", got_real == 0x22222222 and got_null2 == 0x22222222 and len(vmcalls) == 1,
        "真叶（code=4321）→ 0x22222222（VM 出参透传）；随后空叶同帧 → 仍 0x22222222（继承上一叶出参，"
        "非恒真/恒假）——Condition(null)/Filter(null) 原版行为＝未定义残留（U2 定谳：建非空叶，非空句柄）",
        got='real=%x null2=%x vm=%d' % (got_real, got_null2, len(vmcalls)))
    # 门序：J 对无效（[F+0x24]=0）→ 返 1 且不调 VM
    m.w32(freal + 0x24, 0)
    r.vm_run = {"status": 1, "out": 7}
    got = r.run(EVAL_F, ecx=freal)
    chk("F2.gate", got == 1 and r.ev("vmrun") == [],
        "子码持有对失效 ⇒ 返 1、VM 零调（门序：J 空→对解析→'+agl' 格→休眠旗）")


def f3(r):
    p("\n§F3 Q1/U3 折算环 FUN_6f278bb0＝条件表活走查（臂内真字节增删清即时生效）")
    m = r.m
    r.ctx_cell = m.alloc(0x40)
    m.w32(r.ctx_cell, 0)
    m.w32(r.host + 0x10, 0)                     # 深度计数归零免噪声
    trig = r.trig(0)
    a, b, c, d = (r.mut_leaf(x) for x in "abcd")
    wa, wb, wc, wd = (r.wrapper(x) for x in (a, b, c, d))
    nodes = r.link_wraps(trig, [wa, wb, wc])
    n_a = nodes[0]
    # V1 走查中头插 d（真体 FUN_6f278820）：a 叶触发 → 表变 a,b,c,d → 全走
    r.cur_trig = trig
    r.fold_mut[a] = (ADDCOND, d, "add_d")     # 臂内 AddCondition(d)——JASS 层收叶 boolexpr（收包装会被拒，E4b.reject）
    r.mut_val.update(a=1, b=1, c=1, d=1)
    got = r.run(FOLD, ecx=trig)
    tr = r.trace
    chk("F3.add", tr == ["a", "b", "c", "d"] and got == 1 and m.r32(trig + 0x34) != n_a,
        "叶 a 臂内真体头插 d（借出链建 tcnd 包装 w'，[w'+0x24]=wd，节点挂新端）⇒ 走查序 a,b,c,d"
        "（旧新端节点 +4 被真体回链到新节点）；OR 折全真＝1",
        got='got=%d head=%08x b38=%08x' % (got, m.r32(trig + 0x34), m.r32(trig + 0x38)))
    # V2 叶 b 删未访 c（真体 FUN_6f27b890）：走查 a,b 后终止，c 不调
    trig2 = r.trig(0)
    a2, b2, c2 = (r.mut_leaf(x) for x in ("a2", "b2", "c2"))
    wa2, wb2, wc2 = (r.wrapper(x) for x in (a2, b2, c2))
    n2 = r.link_wraps(trig2, [wa2, wb2, wc2])
    r.cur_trig = trig2
    r.fold_mut[b2] = (REMCOND, wc2, "rem_c")
    r.mut_val.update(a2=1, b2=1, c2=1)
    got = r.run(FOLD, ecx=trig2)
    chk("F3.rem", r.trace == ["a2", "b2"] and m.r32(n2[2] + 8) == 0 and m.r32(n2[2]) == 0
        and m.r32(n2[2] + 4) == 0 and m.r32(trig2 + 0x34) == n2[1],
        "叶 b 臂内真体删 c（未访）⇒ 走查 a2,b2 即止、c 零调；c 节点 {+0,+4,+8} 三清＋Storm 释放；"
        "包装先 vt 槽23 拆接再释放（rc 2→1 不析构）；哨兵链头槽 [+0x34] 正常回写新末端 n_b2")
    # V3 叶 b 删自身：自身节点释放后走查终止
    trig3 = r.trig(0)
    a3, b3 = r.mut_leaf("a3"), r.mut_leaf("b3")
    wa3, wb3 = r.wrapper(a3), r.wrapper(b3)
    n3 = r.link_wraps(trig3, [wa3, wb3])
    r.cur_trig = trig3
    r.fold_mut[b3] = (REMCOND, wb3, "rem_self")
    r.mut_val.update(a3=1, b3=1)
    got = r.run(FOLD, ecx=trig3)
    chk("F3.remself", r.trace == ["a3", "b3"] and m.r32(n3[1] + 8) == 0
        and m.r32(trig3 + 0x34) == n3[0] and m.r32(trig3 + 0x38) == n3[0],
        "叶 b 删自身（走查指针正踏其节点）⇒ 求值返回后节点已三清，沿 +4 读空终止；删末端节点后"
        "头双槽 [+0x34]/[+0x38] 均回写剩余末端 n_a3（哨兵双链正常维护，无滞留）")
    # V4 叶 a 整表清（真体 FUN_6f278e90）：仅 a 调一次；andMode 折空表＝剩余累计值
    trig4 = r.trig(2)                           # andMode
    a4, b4 = r.mut_leaf("a4"), r.mut_leaf("b4")
    wa4, wb4 = r.wrapper(a4), r.wrapper(b4)
    r.link_wraps(trig4, [wa4, wb4])
    r.cur_trig = trig4
    r.fold_mut[a4] = (CLRCOND, None, "clear")
    r.mut_val.update(a4=1, b4=1)
    got = r.run(FOLD, ecx=trig4)
    detaches = r.ev("detach")
    chk("F3.clear", r.trace == ["a4"] and m.r32(trig4 + 0x38) == u32(~(trig4 + 0x34)) and got == 1
        and len(detaches) == 2,
        "叶 a 臂内整表清 ⇒ 只走 a4（b4 零调）；两包装各 vt 槽23 拆接一次；链头复原空表自环"
        "（[+0x34]=头、[+0x38]=~头）；andMode 折空表＝剩余累计 1（真）")
    # 对照：不改表 ⇒ 旧→新全走（与 Z8 跨条件全量一致）
    trig5 = r.trig(0)
    x1, x2 = r.mut_leaf("x1"), r.mut_leaf("x2")
    r.cur_trig = trig5
    r.mut_val.update(x1=1, x2=0)
    r.link_wraps(trig5, [r.wrapper(x1), r.wrapper(x2)])
    got = r.run(FOLD, ecx=trig5)
    chk("F3.stable", r.trace == ["x1", "x2"] and got == 1,
        "无臂内改表 ⇒ 旧→新全走无短路（x1=1,x2=0 ⇒ OR 折 1）——活走查非快照的对照面")


def f4(r):
    p("\n§F4 Q1/沿留③ 调码状态体 FUN_6f1bfac0：a2 出参先清零／retstr 惰建／状态 1·6·2 三臂／深度回拨")
    m = r.m
    r.ctx_cell = m.alloc(0x40)
    m.w32(r.ctx_cell, 0)                       # [ctx]=旧借出（空）
    host = m.r32(VM_HOST_CELL)
    out = m.alloc(4)
    strp = m.alloc(4)
    m.w32(host + 0x10, 3)                      # 深度计数（真体 −1 后经 FUN_6f1cb7a0 回拨）
    code = r.run(PARSE_J, ecx=r.vm, args=(9,))
    for st, want_stat2, want_free in ((1, 0, 1), (6, 0, 1), (2, 1, 1), (0, 0, 0)):
        r.vm_run = {"status": st, "out": 0x1111}
        r.events = []
        m.w32(out, 0x7B7B7B7B, strp, 0)
        m.w32(host + 0x10, 3)
        got = r.run(VMRUN_HOST, ecx=host, args=(code, out, strp, 0, 0, 0))
        s2 = [e for e in r.ev("stat2")]
        frees = r.ev("strfree")
        news = r.ev("strnew")
        decs = r.ev("depthdec")
        chk("F4.st%d" % st, got == st and m.r32(out) == 0x1111 and len(news) == 1
            and len(s2) == want_stat2 and len(frees) == want_free
            and (not decs or decs[0] == ("depthdec", m.r32(VM_HOST_CELL) + 0xc, 2))
            and m.r32(host + 0x10) == 3,
            "状态 %d ⇒ EAX=%d、出参 a2 先清后写 VM 值 0x1111、retstr 惰建 1 次%s、深度回拨 "
            "FUN_6f1cb7a0(host+0xc, 2)（[host+0x10]=3 保持）"
            % (st, st, ("＋FUN_6f18cb00(0x6f966000, 3) 1 次〔真体 lea edx,[eax+1]＝状态+1〕" if want_stat2 else
                        ("＋串释放置空 1 次" if want_free else "、串不释放"))))
    chk("F4.freez", all(f[1] == 0x2ABCDEF0 for f in r.ev("strfree")),
        "释放目标＝FUN_6f7e2f40 惰建串（0x6f7e3900 真体 thiscall）")


def f5(r):
    p("\n§F5 Q2/B-新①② 走查形：力核活下标＋活过滤指针／ForForce 活掩码／组走查快照＋活门＋回调 0 断走"
      "／ForceEnumPlayers 门序")
    m = r.m
    r.ctx_cell = m.alloc(0x40)
    m.w32(r.ctx_cell, 0)
    m.w32(r.host + 0x10, 0)
    # —— V1 力核：活下标走查，{1,3,5} 入集 ——
    force = m.alloc(0x60)
    r.set_int(force + 0x24, 0)                  # 掩码 IntMini
    r.set_int(force + 0x40, 0)                  # 计数 IntMini
    for i in (1, 3, 5):
        r.make_player(i)
    filt = r.mut_leaf("pf")
    r.mut_val["pf"] = 1
    got = r.run(FORCE_CORE, ecx=force, args=(filt, -1, 0))
    mask_obj = m.r32(r.arr + m.r32(force + 0x2c) * 8 + 4)   # cell {+8 句柄} 经表解析
    cnt_obj = m.r32(r.arr + m.r32(force + 0x48) * 8 + 4)
    mints = [e for e in r.ev("mint") if e[3] == 1]
    allis = r.ev("alli")
    chk("F5.force", got == 0 and m.r32(mask_obj + 0x78) == 0x2A and m.r32(cnt_obj + 0x78) == 3
        and len(mints) == 3 and allis == [],
        "力核（filter,-1,0）⇒ 活下标 0..11 逐位：PLAYER_GET 12 次、{1,3,5} 过滤全收 ⇒ 掩码=0x2A"
        "（FORCE_ADD or 1<<i）、计数 IntMini=3、槽 8 压弹各 3 次（MINT ok=3）、联盟门零触（mode 0）",
        got='mask=%x cnt=%d mints=%r' % (m.r32(mask_obj + 0x78), m.r32(cnt_obj + 0x78), mints))
    # —— V2 计数活门：cap=2 → 只收 2 ——
    r.mut_val["pf"] = 1
    got = r.run(FORCE_CORE, ecx=force, args=(filt, 2, 0))
    pg = [e[1] for e in r.ev("playerget")]
    chk("F5.cap", m.r32(mask_obj + 0x78) == 0x0A and m.r32(cnt_obj + 0x78) == 2 and max(pg) == 3,
        "cap=2 ⇒ 逐迭代活读计数（FUN_6f039860），收满 2 即断（下标只探到 3；掩码=0x0A、计数=2）")
    # —— V3 过滤式活指针：臂内换 [force+0x38] 即时生效 ——
    pf1, pf2 = r.mut_leaf("p1"), r.mut_leaf("p2")
    r.set_int(force + 0x24, 0)
    r.set_int(force + 0x40, 0)
    mask_obj = m.r32(r.arr + m.r32(force + 0x2c) * 8 + 4)   # set_int 换挂新 IntMini——按 cell 现挂句柄重解
    r.swap_on_eval = pf1
    r.swap_force = force
    r.swap_target = pf2
    r.mut_val.update(p1=1, p2=0)
    got = r.run(FORCE_CORE, ecx=force, args=(pf1, -1, 0))
    chk("F5.livefilter", r.trace == ["p1", "p2", "p2"] and m.r32(mask_obj + 0x78) == 0x02,
        "过滤指针逐迭代活读：p1 首评（玩家 1 过）即写 [force+0x38]=p2 ⇒ 玩家 3/5 用 p2（=0 拒）——"
        "走查序 p1,p2,p2、掩码=0x02；过滤式为活指针非快照")
    # —— V4 ForForce：活掩码位走查（臂内清位即时跳过） ——
    j55 = r.run(PARSE_J, ecx=r.vm, args=(55,))
    force2 = m.alloc(0x60)
    mask2 = r.set_int(force2 + 0x24, 0x2A)      # 位 {1,3,5}
    r.set_int(force2 + 0x40, 0)

    def clear_bit5(rig):
        rig.m.w32(mask2 + 0x78, 0x2A & ~0x20)

    r.vm_side = [(1, clear_bit5)]
    r.vm_calls = 0                              # vm_side 按本次相对序号
    r.vm_run = {"status": 1, "out": 0}
    got = r.run(FORFORCE, ecx=force2, args=(55,))
    ps = [e for e in r.ev("mint") if e[3] == 1]
    chk("F5.forforce", m.r32(mask2 + 0x78) == 0x0A and len(ps) == 2 and r.ev("vmrun") != []
        and len(r.ev("strfree")) == len(r.ev("strnew")) == 2,
        "ForForce(55) ⇒ 掩码逐位活读：玩家 1 调码（vmrun#1）臂内清位 5 ⇒ 位 3 仍走、位 5 跳过——"
        "槽 0xb 压弹 2 次、掩码终值 0x0A；状态 1 ⇒ retstr 建/释配对（每玩家各一）",
        got='mask=%x ps=%d vm=%d sn=%d sf=%d' % (m.r32(mask2 + 0x78), len(ps), len(r.ev("vmrun")),
                                                 len(r.ev("strnew")), len(r.ev("strfree"))))
    # —— V5 组走查：调用时快照＋逐项活门＋回调 0 断走 ——
    def build_group(n=3):
        g = m.alloc(0x60)
        head = m.alloc(0x10)
        m.w32(g + 0x30, head, n)                # 列表 {+0xc 头, +0x10 提示=n（0＝空表，快照整份跳过）}
        prev = head
        refs = []
        for _ in range(n):
            ref, cell, unit = r.unit_cell()
            node = m.alloc(0x10)
            m.w32(prev + 4, node)
            m.w32(node, 0, 0, ref)
            prev = node
            refs.append((ref, cell))
        return g, refs, prev
    # V5a 快照隔离：走查中向活链追加 D ⇒ D 不访
    g, refs, tail = build_group(3)
    extra = []

    def add_d(rig):
        refd, celld, _ = rig.unit_cell()
        node = rig.m.alloc(0x10)
        rig.m.w32(node, 0, 0, refd)
        rig.m.w32(tail + 4, node)               # 追加到活链尾（快照已定型）
        extra.append(refd)

    r.group_cb_side = (1, add_d)
    r.group_cb["ret"] = 1
    got = r.run(GROUP_WALK, ecx=g, args=(GROUPCB, -1, 0))
    gcbs = [e[1] for e in r.ev("gcb")]
    chk("F5.snap", gcbs == [refs[0][0], refs[1][0], refs[2][0]] and extra and extra[0] not in gcbs,
        "组走查 ⇒ FUN_6f275d90 调用时快照（新数组＋逐项引用计数+1）：回调在首项臂内向活链追加 D，"
        "走查仍按快照 A,B,C 三项（D 不访）；cap=-1 ⇒ min(-1,计数)=计数",
        got='gcbs=%r want0=%08x' % (gcbs, refs[0][0]))
    # V5b 逐项活门：走查中清 B 的句柄表项 ⇒ B 跳过
    g2, refs2, _ = build_group(3)
    hb = None
    for h in range(1, 256):
        if m.r32(r.arr + h * 8 + 4) == refs2[1][1]:
            hb = h
    r.gcb_n = 0                                 # V5a 已耗 side 序号——臂内副效按本次相对序号重计

    def kill_b(rig):
        rig.m.w32(rig.arr + hb * 8, 0)          # 表项清 0（≠0xFFFFFFFE ⇒ 活门拒）

    r.group_cb_side = (1, kill_b)
    got = r.run(GROUP_WALK, ecx=g2, args=(GROUPCB, -1, 0))
    gcbs = [e[1] for e in r.ev("gcb")]
    chk("F5.livegate", gcbs == [refs2[0][0], refs2[2][0]],
        "回调 A 臂内清 B 表项 ⇒ B 的逐项活门（表项 −2 校验）拒之——走查 A,C；快照不保护已销句柄")
    # V5c 回调 0 断走
    g3, refs3, _ = build_group(3)
    r.group_cb_side = None
    r.group_cb["ret"] = 0
    got = r.run(GROUP_WALK, ecx=g3, args=(GROUPCB, -1, 0))
    gcbs = [e[1] for e in r.ev("gcb")]
    chk("F5.break0", gcbs == [refs3[0][0]],
        "回调首项返 0 ⇒ 走查即断（后续项零调）；快照条目仍逐项释放（引用计数回 5）")
    # V5d cap 钳 min
    g4, refs4, _ = build_group(3)
    r.group_cb["ret"] = 1
    got = r.run(GROUP_WALK, ecx=g4, args=(GROUPCB, 2, 0))
    gcbs = [e[1] for e in r.ev("gcb")]
    chk("F5.cap2", gcbs == [refs4[0][0], refs4[1][0]],
        "cap=2 ⇒ 走查数=min(2, 快照计数)——只访 A,B")
    # —— V6 ForceEnumPlayers 门序：力借用先于过滤借用（native 体 ret 0＝调用方清栈，走 m.call） ——
    force3 = m.alloc(0x60)
    mask3 = r.set_int(force3 + 0x24, 0)
    r.set_int(force3 + 0x40, 0)
    r.borrow_dispatch = None
    r.borrow_obj = 0

    def fe_run():
        r.events = []
        r.trace = []
        eax, esp = m.call(FE_P, args=(0x11110001, 0x22220002), ecx=0x11110001)
        if esp != UC.STACK_TOP - 0x100 - 8:
            raise UC.EmuError("FE_P esp 未按调用方清栈形：0x%08x" % esp)
        return eax

    got = fe_run()
    chk("F5.fe1", len(r.ev("borrow")) == 1 and r.ev("borrow")[0][2] == 0
        and m.r32(mask3 + 0x78) == 0,
        "力借用(0x6f1cf750 替身)返 0 ⇒ 整体不枚举：借用事件恰 1 次（过滤借用零触）、掩码 0"
        "——力句柄门先于过滤门（B-新② 字节定谳）")
    r.borrow_dispatch = {0x11110001: force3, 0x22220002: 0}
    got = fe_run()
    chk("F5.fe2", m.r32(mask3 + 0x78) == 0x2A
        and [e[1] for e in r.ev("borrow")] == [0x11110001, 0x22220002],
        "力解析过、过滤借用返 0 ⇒ 过滤置空全过：{1,3,5} 全入（掩码 0x2A）——借用序＝力→过滤（两替身按 ECX 分派）")
    r.borrow_dispatch = None
    r.borrow_obj = filt
    r.mut_val["pf"] = 1
    got = fe_run()
    chk("F5.fe3", m.r32(mask3 + 0x78) == 0x2A and r.trace == ["pf", "pf", "pf"],
        "两借用均过 ⇒ 走查同力核（过滤 pf 逐玩家三评，全 1 收）——0x6f1e0d90 尾经 0x6f211270(force,filter,-1)"
        "→0x6f211290(force,filter,-1,0)")


def f6(r):
    p("\n§F6 Q3 分发站四压／激发核槽3／PEVT 通知／GSVT 通知／GetTriggerPlayer／比较核与两槽30包装／INT2F")
    m = r.m
    r.ctx_cell = m.alloc(0x40)
    m.w32(r.ctx_cell, 0)
    m.w32(r.host + 0x10, 0)
    # —— V1 分发站：压 2/4/5/6 不压 3 ——
    trig = r.trig(0, gate=0)                    # 折算 kind=0（OR）、fire 门 kind=0（evalCount++ 即返）
    player = r.make_player(2)
    src = r.pair_cell(player)
    evt = m.alloc(0x20)
    m.w32(evt + 8, 0x80210, src)
    got = r.run(DISPATCH, ecx=trig, args=(evt,))
    retains = [e[1] for e in r.ev("retain")]
    releases = [e[1] for e in r.ev("release")]
    chk("F6.disp", got == 1 and len(retains) == 3 and releases == retains
        and r.slot_top(2) == 0 and r.slot_top(3) == 0 and r.slot_top(4) == 0
        and r.slot_top(5) == 0 and r.slot_top(6) == 0
        and m.r32(trig + 0x58) == 1 and m.r32(trig + 0x5c) == 0 and m.r32(trig + 0x74) == 0,
        "分发站(0x80210) ⇒ EAX=1；压序 2=触发器/4=源格/5=源借出（各 MINT+RETAIN；MINT 句柄序＝弹出序＝压序"
        " 2,4,5）、6=id−0x80200（PUSH_I 裸值无 MINT）；弹 2,4,5（release）、6 裸弹；**槽 3 全程零压**"
        "（激发核专职）；fire 门 kind=0 ⇒ evalCount=1 即返（execCount/聚合零触）")
    chk("F6.disp2", m.r32(evt + 0xc) == src,
        "源借出经 HP_RESOLVE＝[{格+0x24,+0x28}→句柄表→休眠门→[obj+0x54]]；[事件+0xc]＝源格不回写")
    # —— V2 分发站 0x80274 纯计数臂 ——
    trig2 = r.trig(0, gate=0)
    m.w32(trig2 + 0x60, 3)
    evt2 = m.alloc(0x20)
    m.w32(evt2 + 8, 0x80274, 0)
    got = r.run(DISPATCH, ecx=trig2, args=(evt2,))
    chk("F6.80274", got == 1 and m.r32(trig2 + 0x60) == 2 and r.slot_top(2) == 0,
        "事件 0x80274 ⇒ 不压槽不 fire：[trig+0x60] 地板递减 3→2；EAX=1")
    m.w32(trig2 + 0x60, 0)
    got = r.run(DISPATCH, ecx=trig2, args=(evt2,))
    chk("F6.80274b", got == 1 and m.r32(trig2 + 0x60) == 0,
        "0→0 钳制（cmovg 取 max(0, 值)）")
    # —— V3 激发核：压槽 3=this、MINT(a2) 铸句柄、vt 槽4(record) 分发 ——
    owner = m.alloc(0x40)
    h_o = r.register(owner, TAG_AGL)
    vto = m.alloc(64 * 4)
    m.w32(vto + 0x10, ROUTE_REC)                # vt 槽4
    m.w32(owner, vto, 0, 0, h_o, TAG_AGL, 0, TAG_AGL, 0)
    evt3 = m.alloc(0x20)
    m.w32(evt3 + 8, 0x80212)
    got = r.run(FIRE_CORE, ecx=owner, args=(evt3, player))
    routes = r.ev("route")
    rec = routes[0][2] if routes else 0
    mints = [e for e in r.ev("mint") if e[3] == 1]
    chk("F6.firecore", len(routes) == 1 and rec != 0 and m.r32(rec) == REC_VT
        and m.r32(rec + 8) == evt3 and m.r32(rec + 0x10) == player and len(mints) == 2
        and r.ev("release") != [] and r.ev("recdtor") != [],
        "激发核 ⇒ 分配 0x14 记录{vt=0x6f9717e0, +8=事件, +0x10=MINT(a2) 铸柄〔'wscd' is-a 门〕}；"
        "压槽 3=this（MINT this）；this->vt 槽4(record) 分发（route 事件）；释放句柄、弹槽 3、"
        "rc 1→0 析构（recdtor 钩）；两铸柄＝this 与 a2")
    # —— V4 PEVT 通知：通用族压槽 3；特族压 7→0→3 ——
    reg = m.alloc(0x80)
    h_r = r.register(reg, TAG_AGL)
    vtr = m.alloc(64 * 4)
    m.w32(vtr + 0x10, ROUTE_REC)
    m.w32(reg, vtr, 0, 0, h_r, TAG_AGL, TAG_AGL, 0)
    m.w32(reg + 0x34, 0x80400)                  # 订阅 id
    m.w32(reg + 0x48, 0)                        # 过滤式空
    h_pd, _ = r.loan_cell(player)
    pcell = m.alloc(0x40)
    h_pc = r.register(pcell, TAG_AGL)
    m.w32(pcell, 0, 0, 0, h_pc, TAG_AGL, TAG_AGL, 0, 0, h_pd, TAG_AGL)
    unit_ref, unit_cell_o, unit = r.unit_cell()
    h_ud, _ = r.loan_cell(unit)
    m.w32(reg + 0x2c, h_ud, TAG_AGL)            # CTX_U 对 {+0x2c,+0x30}
    evt4 = m.alloc(0x20)
    m.w32(evt4 + 8, 0x80400, 0, pcell)          # 通知形：{+8 id, +0x10 param}（+0xc 由通知体回写 reg）
    got = r.run(PEVT_NOTIFY, ecx=reg, args=(evt4,))
    chk("F6.pevt", got == 1 and m.r32(evt4 + 0xc) == reg
        and r.ev("subwalk") == [("subwalk", reg + 0x24, pcell)]
        and any(e[0] == "route" and e[1] == reg and e[3] == 0x80400 for e in r.ev("route")),
        "通用族(0x80400) ⇒ CTX_P({param+0x20,+0x24}→HP_RESOLVE→[域+0x54]=播放器) 压槽 3；"
        "订阅广播 FUN_6f206680(reg+0x24, param)；[事件+0xc]=reg 回写；reg vt 槽4(事件) 分发；弹槽 3")
    # 特族：id 0x80212（0x80212..0x80233 窗）
    pvto = m.alloc(64 * 4)
    m.w32(pvto + 0x64, STUB_PAGE + 0xC0)        # param vt 槽25 → 单元替身（钩表记录）
    m.add_func_hook(STUB_PAGE + 0xC0, lambda mm, ab: (0, unit))
    m.w32(pcell, pvto)
    pf = r.mut_leaf("epf")
    r.mut_val["epf"] = 1
    m.w32(reg + 0x34, 0x80212)
    m.w32(reg + 0x48, pf)
    m.w32(evt4 + 8, 0x80212)
    got = r.run(PEVT_NOTIFY, ecx=reg, args=(evt4,))
    chk("F6.pevt2", got == 1 and r.trace == ["epf"],
        "特族(0x80212) ⇒ param vt 槽25 取单元→压槽 7；[reg+0x48] 过滤式求值（epf=1 过）；弹槽 7；"
        "CTX_U({reg+0x2c,+0x30}) 压槽 0；再通用段压槽 3——三槽序 7→0→3，各槽一压一弹")
    r.mut_val["epf"] = 0
    got = r.run(PEVT_NOTIFY, ecx=reg, args=(evt4,))
    chk("F6.pevt3", got == 0 and r.trace == ["epf"],
        "过滤式=0 ⇒ 弹槽 7 后整体返 0（槽 0/3 不压、广播与分发零触）")
    # —— V5 GSVT 通知：id 门＋槽31 值格＋槽30 比较包装 → vt 槽4 ——
    reg2 = m.alloc(0x80)
    h_r2 = r.register(reg2, TAG_AGL)
    vtr2 = m.alloc(64 * 4)
    m.w32(vtr2 + 0x10, ROUTE_REC)               # 槽4
    m.w32(vtr2 + 0x78, CMP_RAW)                 # 槽30＝裸值包装（真体）
    m.w32(vtr2 + 0x7c, 0x6F25BD40)              # 槽31＝真体（vm+0x3c+[this+0x40]*16）
    m.w32(reg2, vtr2, 0, 0, h_r2, TAG_AGL, TAG_AGL, 0)
    m.w32(reg2 + 0x40, 0)                       # 值格槽号 0 → vm+0x3c
    cell5 = r.vm + 0x3c
    r.set_int(cell5, f32bits(6.0))              # 现值 6.0f（值格位型直写）
    m.w32(reg2 + 0x34, 0x80104)                 # op=GT
    m.w32(reg2 + 0x3c, f32bits(5.0))            # 阈值 5.0
    evt5 = m.alloc(0x20)
    m.w32(evt5 + 8, 0x80268)
    got = r.run(GSVT_NOTIFY, ecx=reg2, args=(evt5,))
    routes = r.ev("route")
    chk("F6.gsvt", got == 1 and len(routes) == 1 and routes[0][1] == reg2 and routes[0][3] == 0x80104,
        "GSVT 通知 ⇒ id==0x80268 门过；槽31 真体取 vm+0x3c+[+0x40]*16 值格；FUN_6f039860 读现值 6；"
        "槽30 包装 CMP_RAW(6)：{值, 阈值 5.0, op=0x80104(GE)} → 1 ⇒ 栈记录{vt, 0, op, reg2, 0} 经 vt 槽4 分发",
        got=hex(got) + ' routes=%r' % routes)
    m.w32(reg2 + 0x34, 0x80101)                 # LT：6<5 假
    got = r.run(GSVT_NOTIFY, ecx=reg2, args=(evt5,))
    chk("F6.gsvt2", got == 1 and r.ev("route") == [],
        "比较=0（op=0x80101 LT：b>f 假）⇒ 不分发仍返 1（fire 门在包装返回值）")
    # —— V6 比较核六 op 直驱 ——
    a6 = m.alloc(8)
    b6 = m.alloc(8)
    m.wf(a6, 6.0)
    m.wf(b6, 5.0)
    vec = []
    for op in range(0x80101, 0x80107):
        vec.append(r.run(CMP_CORE, ecx=a6, edx=b6, args=(op,)))
    oob = r.run(CMP_CORE, ecx=a6, edx=b6, args=(0x80100,))
    chk("F6.cmpops", vec == [0, 0, 0, 1, 1, 1] and oob == 0,
        "CMP_CORE(f=6.0, b=5.0) 六 op 0x80101..06＝[LT,LE,EQ·ε2,GE,GT,NE·ε1]→[0,0,0,1,1,1]；"
        "0x80100 越界（索引 −1 ja）→ 0", got=str(vec) + " oob=%d" % oob)
    m.wf(a6, 1.0e-5)
    m.wf(b6, 1.0e-5 + 1.0e-9)                   # diff=1e-9 < ε2（2.0000000234e-07，F0 钉值）
    eq = r.run(CMP_CORE, ecx=a6, edx=b6, args=(0x80103,))
    m.wf(b6, 1.0e-5 + 2.5e-7)                   # diff=2.5e-7 ≥ ε2 ⇒ EQ=0（严格小于才真）
    eq2 = r.run(CMP_CORE, ecx=a6, edx=b6, args=(0x80103,))
    m.wf(a6, 2.0e-3)
    m.wf(b6, 1.0e-3)                            # 软浮点减精确 ⇒ |diff|==ε1=0.001（0x3A83126F）
    ne = r.run(CMP_CORE, ecx=a6, edx=b6, args=(0x80106,))
    m.wf(a6, 1.0e-5)
    m.wf(b6, 1.0e-5 + 1.0e-7)                   # diff=1e-7 < ε1
    ne2 = r.run(CMP_CORE, ecx=a6, edx=b6, args=(0x80106,))
    chk("F6.cmpfloat", eq == 1 and eq2 == 0 and ne == 1 and ne2 == 0,
        "浮点边界（双 ε 已 F0 钉值：ε1=0.001=NE、ε2=2.0000000234e-07=EQ）：diff=1e-9<ε2 ⇒ EQ=1；"
        "diff=2.5e-7≥ε2 ⇒ EQ=0；软浮点减 0.002−0.001 精确＝ε1 ⇒ NE=1（comiss ja＝ε1>|diff| 才拒＝"
        "≥ 含等）；diff=1e-7<ε1 ⇒ NE=0——EQ=1 ⟺ |a−b|<2.0000000234e-07、NE=1 ⟺ |a−b|≥0.001",
        got='eq=%d eq2=%d ne=%d ne2=%d' % (eq, eq2, ne, ne2))
    # CMP_INT：int→float 后同核；0x80106 特例恒真
    reg3 = m.alloc(0x40)
    m.w32(reg3 + 0x34, 0x80104)
    m.w32(reg3 + 0x3c, f32bits(5.0))
    got = r.run(CMP_INT, ecx=reg3, args=(6,))
    chk("F6.cmpint", got == 1,
        "CMP_INT(reg{op=GT, 阈值 5.0}, 值 6) ⇒ INT2F(6)=6.0f 后同核＝1（int→float 转换站在包装内）")
    m.w32(reg3 + 0x34, 0x80106)
    got = r.run(CMP_INT, ecx=reg3, args=(0,))
    chk("F6.cmpint2", got == 1,
        "op=0x80106 ⇒ 不转换不比较恒返 1（真体 [esi+0x34]==0x80106 早退）")
    # INT2F 转换站位型
    out = m.alloc(8)
    r.run(INT2F, ecx=out, edx=6)
    b_pos = m.r32(out)
    r.run(INT2F, ecx=out, edx=0)
    b_zero = m.r32(out)
    r.run(INT2F, ecx=out, edx=-3)
    b_neg = m.r32(out)
    chk("F6.int2f", b_pos == f32bits(6.0) and b_zero == 0 and b_neg == f32bits(-3.0),
        "INT2F(&out, n)：0→0x00000000；6→0x40C00000；−3→0xC0400000（符号位取自原值，量级经 "
        "FUN_6f052b50 归一）——U-VE-2 转换站位型定谳")
    # —— V7 GetTriggerPlayer＝槽 3 读顶 ——
    r.run(PUSH_H, ecx=r.vm, args=(3, player, 0))
    hdl = [e[4] for e in r.ev("mint")][-1]
    got = r.run(GETTP)
    chk("F6.gettp", got == hdl,
        "GetTriggerPlayer ⇒ FUN_6f26b670(vm,3) 槽 3 读顶＝入栈铸柄（PUSH_H 先 FUN_6f2651d0 派生句柄再入栈）",
        got=hex(got) + " want=" + hex(hdl))
    r.run(POP_H, ecx=r.vm, args=(3, 1))
    got = r.run(GETTP)
    chk("F6.gettp2", got == 0,
        "空槽 ⇒ 读顶返 0（FUN_6f26b670 计数 0 分支）")


def f7(r):
    p("\n§F7 Q4/U-VE-1 安装体与 CTXSWAP／回调B 引用计数臂／回调A 名查激发（出口失衡实证）／解释器四切片")
    m = r.m
    r.ctx_cell = m.alloc(0x40)
    m.w32(r.ctx_cell, 0)
    # —— V1 安装体：CTXSWAP 装 pair B=REFC_CB（cookie=holder+0x1c）、INSTB0 装 pair A=NAME_CB ——
    holder = m.alloc(0x40)
    m.w32(holder + 0x1c, r.vm)
    got = r.run(CTXSWAP, ecx=holder, args=(r.vm,))
    chk("F7.ctxswap", m.r32(r.vm + 0x28a0) == REFC_CB and m.r32(r.vm + 0x28a4) == holder + 0x1c,
        "FUN_6f1c96b0(holder, vm) ⇒ FUN_6f7e38e0 装 pair B：[vm+0x28a0]=0x6f2698b0（真体 edx 立数）、"
        "[vm+0x28a4]=holder+0x1c（lea eax,[ecx+0x1c]）——引擎唯一 E8 站 0x6f1c96bf")
    got = r.run(INSTB0, edx=NAME_CB, args=(holder + 0x1c,))
    chk("F7.instb0", m.r32(r.vm + 0x2898) == NAME_CB and m.r32(r.vm + 0x289c) == holder + 0x1c,
        "FUN_6f7e38c0(edx=0x6f269860, cookie) ⇒ pair A：[vm+0x2898]=回调A、[vm+0x289c]=cookie"
        "——引擎站 0x6f1c829b/0x6f1cd317 同形（mov edx,0x6f269860 直装；会话级联合安装=FUN_6f7e3200，"
        "站 0x6f1c5e7e/79 双回调字面压栈）")
    # —— V2 回调B：EDX 0/1→真 RETAIN/RELEASE 钩；其余零操作 ——
    holder2 = m.alloc(0x40)
    m.w32(holder2, r.vm)
    hdl = 0x123400
    r.run_cb(REFC_CB, ecx=hdl, edx=0, args=(holder2,))
    ev0 = [e for e in r.ev("retain")]
    r.run_cb(REFC_CB, ecx=hdl, edx=1, args=(holder2,))
    ev1 = [e for e in r.ev("release")]
    land = r.run_cb(REFC_CB, ecx=hdl, edx=5, args=(holder2,))
    chk("F7.refcb", ev0 == [("retain", r.vm, hdl)] and ev1 == [("release", r.vm, hdl)]
        and r.ev("retain") == [] and r.ev("release") == []
        and land == [(RET_SENT, UC.STACK_TOP - 0x100, r.vm)],
        "回调B(a1=holder{[a1]=vm}, edx=δ, ecx=句柄)：δ=0 → 尾跳真 RETAIN(vm, 句柄)；δ=1 → RELEASE；"
        "其余 δ → ret 4 零操作；出口落哨兵（EAX=0、ESP 回 S+4）")
    r.run_cb(REFC_CB, ecx=0, edx=1, args=(holder2,))
    chk("F7.refnull", r.ev("release") == [("release", r.vm, 0)],
        "U-VE-1（前置站半边）：null 旧值 ⇒ 回调B 无零分支，RELEASE(vm, 0) 直传——真释放体对 0 的处置属"
        "运行期（本台替身只记录，沿守）")
    # —— V3 回调A 名查：真插入（FUN_6f269500）→ 名查 hit → 路由；键=ECX（隐式栈参）、值=EDX ——
    vtr3 = m.alloc(64 * 4)
    m.w32(vtr3 + 0x10, ROUTE_REC)
    reg3 = m.alloc(0x40)
    h_r3 = r.register(reg3, TAG_AGL)
    m.w32(reg3, vtr3, 0, 0, h_r3, TAG_AGL, TAG_AGL, 0)
    tbl3 = r.vm + 0x21c
    key = m.alloc(16)
    m.w(key, b"hp_rate\0\0\0\0\0\0\0\0")
    node = r.run(NAME_INS, ecx=tbl3, args=(r.storm_hash_h, 0, 0))
    m.w32(node, r.storm_hash_h)                 # [节点]=钩散列（NAME_LOOKUP 桶首 [esi] 对拍位）
    m.w32(node + 0x14, key)                     # [节点+0x14]=键（Storm #509 比较位）
    m.w32(node + 0x18, reg3)                    # [节点+0x18]=订阅者（vt 槽4=ROUTE_REC）
    m.w32(r.vm + 0x254, 0xDEAD)
    m.w32(r.vm + 0x24c, 0)
    val = 0x3212000
    land = r.run_cb(NAME_CB, ecx=key, edx=val, ebp_val=RET_SENT, args=(holder2,))
    routes = r.ev("route")
    chk("F7.namecb", len(routes) == 1 and routes[0][1] == reg3 and routes[0][2] == r.vm + 0x244
        and routes[0][3] == 0x80268 and m.r32(r.vm + 0x254) == val and m.r32(r.vm + 0x24c) == 0x80268,
        "回调A(a1=holder, **ECX=键、EDX=新值**)：prologue push ecx＝FUN_6f26b810 的隐式栈参（其 [ebp+8] 正落"
        "此槽）→ Storm #590 散列→桶链→#509 8 字节等 命中 ⇒ [gs+0x254]=EDX（值）、[gs+0x24c]=0x80268、"
        "[节点+0x18] vt 槽4(gs+0x244) 尾跳（route 三参齐）")
    chk("F7.namecb_exit", land == [(RET_SENT, UC.STACK_TOP - 0x100, 1)],
        "回调A 出口实测（两臂同形）：prologue 4 推（ebp/esi/edi/**ecx=键**——末推即 FUN_6f26b810 的隐式栈参）"
        "＋epilogue 3 弹＋ret 4 的**净效果＝ret 8 等价**：hit 落调用方返回址、EAX=1（路由体返回值）、ESP=入口+8"
        "（cookie 已清）——调用点干净，无失衡")
    key2 = m.alloc(16)
    m.w(key2, b"mp_rate\0\0\0\0\0\0\0\0")
    r.events = []
    land = r.run_cb(NAME_CB, ecx=key2, edx=val, ebp_val=RET_SENT, args=(holder2,))
    chk("F7.namemiss", land == [(RET_SENT, UC.STACK_TOP - 0x100, 0)]
        and r.ev("route") == [] and m.r32(r.vm + 0x254) == val and m.r32(r.vm + 0x24c) == 0x80268,
        "未登记键（散列同桶、#509 不等）⇒ 链走邻节点后 miss：零路由、[+0x254]/[+0x24c] 原值；"
        "miss 臂同形落返回址、EAX=0、ESP=入口+8")
    r.events = []
    land = r.run_cb(NAME_CB, ecx=0, edx=val, ebp_val=RET_SENT, args=(holder2,))
    s590s = [e[1] for e in r.ev("s590")]
    chk("F7.uve1", land == [(RET_SENT, UC.STACK_TOP - 0x100, 0)] and r.ev("route") == []
        and s590s == [0],
        "U-VE-1（名查半边）定谳：**ECX＝名查键指针**（隐式栈参）；ECX=0（null 键，数组首写前置站形）⇒ "
        "Storm #590 以 0 为键串（真 Storm 读零页——本台替身恒散列）、桶内 #509 对 [0..8] 比较＝miss、"
        "零路由零写、出口同形落返回址 EAX=0——null 键名查读零页＝登记事实，运行期沿守")
    # —— V4 解释器真字节切片：0x12 前=EDX1 释放旧值／后=EDX0 持有新值；case 0x11/0x12 新键=pair A 名查 ——
    varobj = m.alloc(0x40)
    frame = m.alloc(0x100)
    ebp = frame + 0x60
    old_h, new_h = 0x3210000, 0x3211000
    # PRE：pair B=REFC_CB、[esi+0x18]=0xc（元素型）、[ebp-0x24]=旧值
    m.w32(varobj + 0x18, 0xC)
    r.run_slice(SL_PRE_IN, ebx=r.vm, esi=varobj, edi=0, ebp=ebp,
                frame_writes=[(ebp - 0x24, old_h)])
    rel = [e for e in r.ev("release")]
    chk("F7.pre", rel == [("release", r.vm, old_h)] and r.ev("retain") == [],
        "0x12 前置切片（0x6f7f1e79→0x6f7f1ecf）：pair B 在∧[esi+0x18]−5==7 ⇒ push cookie、ecx=旧值、"
        "EDX=1 → 回调B RELEASE(vm, 旧值)——「前=释放旧值」真字节")
    # PRE 负例：型 9（<9 跳）
    m.w32(varobj + 0x18, 9)
    r.run_slice(SL_PRE_IN, ebx=r.vm, esi=varobj, edi=0, ebp=ebp,
                frame_writes=[(ebp - 0x24, old_h)])
    chk("F7.pre9", r.ev("release") == [] and r.ev("retain") == [],
        "型 9（−5=4≠7/6）⇒ 两臂皆跳、零回调（jl 门）")
    # POST：[ebp+0x10]=新值
    m.w32(varobj + 0x18, 0xC)
    r.run_slice(SL_POST_IN, ebx=r.vm, esi=varobj, edi=0, ebp=ebp,
                frame_writes=[(ebp + 0x10, new_h)])
    ret_ = [e for e in r.ev("retain")]
    chk("F7.post", ret_ == [("retain", r.vm, new_h)] and r.ev("release") == [],
        "0x12 后置切片（0x6f7f1eea→0x6f7f1f1c）：同门 ⇒ ecx=新值、EDX=0 → RETAIN(vm, 新值)——「后=持有新值」")
    # case 0x11：pair A=NAME_CB、[ebp-0x14]=0 门；键=[ebp+0x10]（ECX）、值=edi（EDX）
    # （切片内 NAME_CB 出口＝ret 8 等价——正常返回调用方返回址 0x6f7f1dcf＝SL_C11_OUT 站钩收口）
    key3 = m.alloc(16)
    m.w(key3, b"gold\0\0\0\0\0\0\0\0\0\0\0\0")
    node3 = r.run(NAME_INS, ecx=tbl3, args=(r.storm_hash_h, 0, 0))
    m.w32(node3, r.storm_hash_h)
    m.w32(node3 + 0x14, key3)
    m.w32(node3 + 0x18, reg3)
    r.run_slice(SL_C11_IN, ebx=r.vm, esi=varobj, edi=new_h, ebp=ebp, eax=1,
                frame_writes=[(ebp - 0x14, 0), (ebp + 0x10, key3)])
    routes = [e for e in r.ev("route")]
    chk("F7.c11", len(routes) == 1 and routes[0][3] == 0x80268 and m.r32(r.vm + 0x254) == new_h,
        "case 0x11 切片（0x6f7f1da2→…）：三重门〔pair A 在∧入口 EAX 非零∧[ebp-0x14]==0（新键）〕⇒ "
        "pair A 名查（ECX=[ebp+0x10]=键、EDX=edi=新值）→ [gs+0x254]=新值——「全局变量新键=名查激发」真字节"
        "（回调A 出口 ret 8 等价落 0x6f7f1dcf＝SL_C11_OUT 站钩收口；入口 EAX＝解释器现场非零旗，本台以 1 过门）")
    # NEWK：[ebp-0x18]==0 门（首键路径）——键=[ebp-0x14]（ECX）、值=esi（EDX）
    r.events = []
    r.run_slice(SL_NEWK_IN, ebx=r.vm, esi=new_h, edi=0, ebp=ebp,
                frame_writes=[(ebp - 0x18, 0), (ebp - 0x14, key3)])
    routes = [e for e in r.ev("route")]
    chk("F7.newk", len(routes) == 1 and routes[0][3] == 0x80268 and m.r32(r.vm + 0x254) == new_h,
        "0x12 新键切片（0x6f7f1f3e→…）：[ebp-0x18]==0 门 ⇒ pair A 名查（ECX=[ebp-0x14]=键、EDX=esi=新值）"
        "——数组写序列的「新键=名查激发」与 case 0x11 同通道")


def f8(r):
    p("\n§F8 Q5/沿留⑥ CTriggerWar3 槽8 FUN_6f279450 → FUN_6f043dd0 上下文转调")
    m = r.m
    t = r.trig(0)
    out = m.alloc(0x20)
    got = r.run(SLOT8, ecx=t, args=(0,))
    chk("F8.ctx0", got == 2 and r.ev("reqapp") == [] and r.ev("reqflush") == [],
        "out=0 ⇒ FUN_6f279450 双站 test edi/je 全跳（FUN_6f043dd0 零调）；FUN_6f0385c0(0)→0、esi 单增"
        "（0x6f2794ae）⇒ EAX=esi+1=2")
    ctx = m.alloc(0x140)
    m.w32(ctx + 8, 0xCAFEBABE)
    stations = []

    def s8_station(mach):                       # call 站点只读观察：ECX＝cell、栈参 (seq, out, &local, 0)
        mu = mach.mu
        esp = mu.reg_read(xr.UC_X86_REG_ESP)
        stations.append((mu.reg_read(xr.UC_X86_REG_ECX), mach.r32(esp, 4)))

    m.add_site_hook(0x6F2794A9, s8_station)     # 站 1 call FUN_6f043dd0
    m.add_site_hook(0x6F2794E8, s8_station)     # 站 2 call FUN_6f043dd0
    got = r.run(SLOT8, ecx=t, args=(ctx,))
    apps = r.ev("reqapp")
    flush = r.ev("reqflush")
    ok = (got == 2 and len(stations) == 2
          and stations[0][0] == t + 0x48 and stations[1][0] == t + 0x64
          and stations[0][1][0] == 0 and stations[1][1][0] == 1
          and stations[0][1][1] == ctx and stations[1][1][1] == ctx
          and stations[0][1][2] == stations[1][1][2]
          and stations[0][1][3] == 0 and stations[1][1][3] == 0
          and len(apps) == 2 and len(flush) == 2
          and apps[0][1] == ctx and apps[1][1] == ctx
          and apps[0][2] == stations[0][1][2] and apps[0][3] == 0 and apps[1][3] == 0
          and flush[0][1] == ctx and flush[1][1] == ctx
          and flush[0][2] == 0 and flush[1][2] == 1
          and flush[0][3] == 1 and flush[1][3] == 1
          and flush[0][4] == 4448 and flush[1][4] == 4448
          and flush[0][4] == m.r32(0x6f975400 + 8))
    chk("F8.ctx", ok,
        "out≠0 ⇒ 双站 FUN_6f043dd0(thiscall ECX＝cell)：站1=t+0x48、站2=t+0x64（站间 inc esi），栈参 "
        "(seq, out, &local 32B, 0)、seq＝FUN_6f0385c0(out) 基值逐站 +1（本台基 0）；体内 "
        "FUN_6f0f26e0(ecx=out, blob, 0)＋FUN_6f0f25d0(ecx=out, seq, 1, [blob+8])——内层 ECX＝out 参数"
        "（cell 只进 FUN_6f043dd0 且体未读）；blob 16B 模板＝movdqu [0x6f975400]/[0x6f9753f0]（+0xc=2/1 "
        "两站异、[+8]=4448），随附 16B 零＋0/-1/-1；EAX＝基+2",
        got='apps=%r flush=%r stations=%r t=%08x ctx=%08x' % (apps, flush, stations, t, ctx))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    m = f0()
    r = Rig(m)
    _CUR[0] = r
    wire_record_stubs(r)

    def tramp(_machine):
        _tramp(m, r)
    m.add_site_hook(TRAMP, tramp)
    for out_addr in (SL_PRE_OUT, SL_POST_OUT, SL_C11_OUT, SL_NEWK_OUT):
        m.add_site_hook(out_addr, lambda mm: mm.mu.reg_write(xr.UC_X86_REG_EIP, UC.MAGIC))
    f1(r)
    f2(r)
    f3(r)
    f4(r)
    f5(r)
    f6(r)
    f7(r)
    f8(r)
    text = "\n".join(["# E-0211 增补Z-2（BOOLEXPR-EV2）真字节验收向量（emu）", BUF.getvalue(),
                      "-- 自检 %d/%d PASS" % (STATE["pass"], STATE["pass"] + STATE["fail"])])
    print(text, end="")
    print("\n-- 探针 %d/%d PASS" % (STATE["pass"], STATE["pass"] + STATE["fail"]))
    if args.write:
        if STATE["fail"]:
            print("-- 有败，拒写摘要", file=sys.stderr)
            return 1
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("-- 摘要已写 %s" % SUMMARY_OUT)
    if args.check:
        want = open(SUMMARY_OUT, "rb").read()
        got = text.encode("utf-8")
        if want != got:
            print("-- --check 不一致（在档 %d 字节 vs 本次 %d 字节）" % (len(want), len(got)), file=sys.stderr)
            return 1
        print("-- --check 逐字节一致")
    return 0 if STATE["fail"] == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
