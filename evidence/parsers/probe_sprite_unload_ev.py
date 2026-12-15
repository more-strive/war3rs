#!/usr/bin/env python3
# -*- coding: utf-8 -*-
r"""
probe_sprite_unload_ev.py — SPRITE-UNLOAD-EV 每载卸放体 FUN_6f570190 全形与业务名零桥探针。

面（render/worldrender 台账 w44 第 113 轮；消费 R112 沿留①＝R111 沿留① 现态维持待领件；
增补十三 只转录 256B 头段，全形与业务名为空洞）：
  ① FUN_6f570190 全形：extent [0x6f570190,0x6f570337) 423B/159 条·thiscall 5 栈参（ret 0x14）·
     序言/尾垫/邻函数真入口·逐站字节钉（host 取取与兜底·0x100 双门·'Adro'/'Amed' 能力查询与
     +0x3c/vt+0x268 双门·主路径三静默门·位源解引·定位对象·12 参发射·0x4c 失败码·范围门·写回）。
  ② 返回语义：0＝发射成功（含 *arg2/*arg3 写回）；0x4c＝被拒；静默返 0 与成功同码。
  ③ 'Amed'（0x416d6564）新 4CC：FUN_6f61ba60 6B 常量 getter 字节钉（b8 64 65 6d 41 c3）。
  ④ 被调面 11 体尾 ret 形（栈参清算形）：FUN_6f46f440 ret 0x14／FUN_6f3dc6a0 ret 0x30／
     FUN_6f3f6920 ret 8／FUN_6f053660·FUN_6f0527e0 ret 4／FUN_6f634b40·FUN_6f359ff0·
     FUN_6f030840·FUN_6f57b390·FUN_6f038ae0·FUN_6f61ba60 裸 ret。
  ⑤ caller 全谱：全图 E8 恰 15 站；11 宿主容器候选（cc 垫＋558bec 序言验证）；两在档 caller
     （FUN_6f57dac0 分支A 站 0x6f57dbd5／FUN_6f56feb0 订单带体站 0x6f56fffc）实参装配与
     返回消费面字节钉（neg/sbb/inc 归一 flag＝1 iff 返 0；test/jne 非零跳过）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉）；不启动任何进程、不 attach、
零运行期探针、零视觉判读、零 crates 触碰。

运行：python -I evidence/parsers/probe_sprite_unload_ev.py [--write|--check]
摘要：evidence/summaries/sprite-unload-ev.txt（确定性双跑同哈希）。
反汇编全文：.local/sprite-unload-ev/（留盘不入仓）。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'sprite-unload-ev.txt')
DLL = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

PASS = []
FAILS = []
SUM = []


def check(name, ok, detail=''):
    if ok:
        PASS.append(name)
    else:
        FAILS.append('%s %s' % (name, detail))


DATA = open(DLL, 'rb').read()
check('dll_sha256', hashlib.sha256(DATA).hexdigest() == DLL_SHA)

_e_lfanew = struct.unpack_from('<I', DATA, 0x3C)[0]
_nsec = struct.unpack_from('<H', DATA, _e_lfanew + 6)[0]
_optsz = struct.unpack_from('<H', DATA, _e_lfanew + 20)[0]
BASE = struct.unpack_from('<I', DATA, _e_lfanew + 24 + 28)[0]
_tbl = _e_lfanew + 24 + _optsz
SECS = []
for _i in range(_nsec):
    _s = DATA[_tbl + 40 * _i:_tbl + 40 * (_i + 1)]
    _name = _s[0:8].rstrip(b'\0').decode('ascii', 'replace')
    _vsize, _va, _rsize, _raw = struct.unpack_from('<IIII', _s, 8)
    SECS.append((_name, BASE + _va, _vsize, _raw, _rsize))


def va2off(va):
    for _name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit('VA 0x%x not mapped' % va)


def rd(va, n):
    o = va2off(va)
    return DATA[o:o + n]


def call_target(site):
    rel = struct.unpack_from('<i', DATA, va2off(site) + 1)[0]
    return site + 5 + rel


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = False


def body_walk(entry, cap=4096):
    off = va2off(entry)
    code = DATA[off:off + cap]
    ins = []
    for i in MD.disasm(code, entry):
        ins.append((i.address, i.size, i.mnemonic, i.op_str))
        if i.mnemonic == 'ret':
            k = i.address - entry + i.size
            nxt = code[k:k + 4]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
    return ins


ENTRY = 0x6f570190
INS = body_walk(ENTRY)
EXT_END = INS[-1][0] + INS[-1][1]

# ---------------------------------------------------------------------------
# ① FUN_6f570190 全形：extent／序言／尾垫／邻函数真入口
# ---------------------------------------------------------------------------
check('b570190_extent_end', EXT_END == 0x6f570337, hex(EXT_END))
check('b570190_count', len(INS) == 159, len(INS))
check('b570190_size', EXT_END - ENTRY == 423, EXT_END - ENTRY)
check('b570190_prologue11', rd(0x6f570190, 11).hex() == '558bec83ec1c538bd95657',
      rd(0x6f570190, 11).hex())
check('b570190_pad9', rd(0x6f570337, 9) == b'\xcc' * 9, rd(0x6f570337, 9).hex())
check('b570190_nextfunc', rd(0x6f570340, 8).hex() == '558bec83ec08837d',
      rd(0x6f570340, 8).hex())

# this 保存与 host 取取（+0x30）＋FUN_6f038ae0 兜底
check('b_this_host', rd(0x6f57019b, 10).hex() == '895dfc8b733085f67507',
      rd(0x6f57019b, 10).hex())
check('b_fallback', rd(0x6f5701a5, 7).hex() == 'e83689acff8bf0',
      rd(0x6f5701a5, 7).hex())
check('b_fallback_tgt', call_target(0x6f5701a5) == 0x6f038ae0,
      hex(call_target(0x6f5701a5)))

# 门A：[host+0x5c] bit8（0x100）→跳过能力查询直落主路径 0x6f570228
check('b_gateA', rd(0x6f5701ac, 9).hex() == 'f7465c000100007573',
      rd(0x6f5701ac, 9).hex())
INS_D = dict((i[0], i) for i in INS)
check('b_gateA_jne', INS_D[0x6f5701b3][3] == '0x6f570228', INS_D[0x6f5701b3][3])

# 'Adro' 查询：四 dummy push 1,1,0,0＋FUN_6f57b390（'Adro' 6B 常量 getter·R111 在档）
check('b_adro_query', rd(0x6f5701b5, 13).hex() == '6a016a016a006a00e8ceb10000',
      rd(0x6f5701b5, 13).hex())
check('b_adro_getter_tgt', call_target(0x6f5701bd) == 0x6f57b390,
      hex(call_target(0x6f5701bd)))
check('b_adro_find', rd(0x6f5701c5, 5).hex() == 'e876f2efff', rd(0x6f5701c5, 5).hex())
check('b_adro_find_tgt', call_target(0x6f5701c5) == 0x6f46f440,
      hex(call_target(0x6f5701c5)))

# 'Amed' 查询：FUN_6f61ba60 6B 常量 getter（新 4CC 0x416d6564）＋FUN_6f46f440 → edi
check('b_amed_getter', rd(0x6f61ba60, 6).hex() == 'b864656d41c3',
      rd(0x6f61ba60, 6).hex())
check('b_amed_imm', struct.unpack_from('<I', DATA, va2off(0x6f61ba61))[0] == 0x416d6564,
      hex(struct.unpack_from('<I', DATA, va2off(0x6f61ba61))[0]))
check('b_amed_pad', rd(0x6f61ba66, 6) == b'\xcc' * 6, rd(0x6f61ba66, 6).hex())
check('b_amed_query', rd(0x6f5701ca, 25).hex() ==
      '6a016a016a006a008bd8e887b80a00508bcee85ff2efff8bf8', rd(0x6f5701ca, 25).hex())
check('b_amed_getter_tgt', call_target(0x6f5701d4) == 0x6f61ba60,
      hex(call_target(0x6f5701d4)))
check('b_amed_find_tgt', call_target(0x6f5701dc) == 0x6f46f440,
      hex(call_target(0x6f5701dc)))

# 'Adro'/'Amed' 双门：[ability+0x3c]>0 直拒／vt+0x268(ability,0)==0 拒（存在才检）
check('b_adro_gate', rd(0x6f5701e3, 10).hex() == '85db7424837b3c007f10',
      rd(0x6f5701e3, 10).hex())
check('b_vt268_ebx', rd(0x6f5701ed, 12).hex() == '8b138bcb6a00ff9268020000',
      rd(0x6f5701ed, 12).hex())
check('b_gate_fail_ret', rd(0x6f5701fd, 14).hex() == '5f5eb84c0000005b8be55dc21400',
      rd(0x6f5701fd, 14).hex())
check('b_amed_gate', rd(0x6f57020b, 10).hex() == '85ff7416837f3c007fe8',
      rd(0x6f57020b, 10).hex())
check('b_vt268_edi', rd(0x6f570215, 16).hex() == '8b078bcf6a00ff906802000085c074d8',
      rd(0x6f570215, 16).hex())

# 主路径三静默门：[host+0x1ec]==0／arg1=0／[arg1+0x5c]&0x100 → 0x6f57032c 静默返 0
check('b_main_gate1', rd(0x6f570228, 13).hex() == '83beec010000000f84f7000000',
      rd(0x6f570228, 13).hex())
check('b_main_gate23', rd(0x6f570235, 24).hex() ==
      '8b750885f60f84ec000000f7465c000100000f85df000000', rd(0x6f570235, 24).hex())
check('b_main_gate1_jmp', INS_D[0x6f57022f][3] == '0x6f57032c', INS_D[0x6f57022f][3])
check('b_main_gate2_jmp', INS_D[0x6f57023a][3] == '0x6f57032c', INS_D[0x6f57023a][3])
check('b_main_gate3_jmp', INS_D[0x6f570247][3] == '0x6f57032c', INS_D[0x6f570247][3])

# 位源解引：*arg2 → [ebp-0x14]／*arg3 → [ebp-0x10]（分立单 dword）
check('b_deref_args', rd(0x6f57024d, 16).hex() == '8b450c8b008945ec8b45108b008945f0',
      rd(0x6f57024d, 16).hex())

# FUN_6f359ff0() → [ebp+8]（arg1 槽复用为局部）
check('b_time_call', rd(0x6f57025d, 5).hex() == 'e88e9ddeff', rd(0x6f57025d, 5).hex())
check('b_time_tgt', call_target(0x6f57025d) == 0x6f359ff0, hex(call_target(0x6f57025d)))
check('b_slot_reuse', rd(0x6f570262, 9).hex() == '8d55f08945088d4dec',
      rd(0x6f570262, 9).hex())

# FUN_6f634b40(ecx=&[ebp-0x14], edx=&[ebp-0x10]) → 定位对象（[ebp-4] 复写）
check('b_locator_call', rd(0x6f57026b, 5).hex() == 'e8d0480c00', rd(0x6f57026b, 5).hex())
check('b_locator_tgt', call_target(0x6f57026b) == 0x6f634b40, hex(call_target(0x6f57026b)))
check('b_retain', rd(0x6f570270, 15).hex() == '33ff8bc8894dfc397d08740b8d4f01',
      rd(0x6f570270, 15).hex())
check('b_retain_call', rd(0x6f57027f, 5).hex() == 'e8bc05acff', rd(0x6f57027f, 5).hex())
check('b_retain_tgt', call_target(0x6f57027f) == 0x6f030840, hex(call_target(0x6f57027f)))

# 12 参发射 FUN_6f3dc6a0(ecx=arg1 单位, edx=[arg1+0x30] 宿主, 栈 12 参·ret 0x30 自清)
check('b_emit_12arg', rd(0x6f570284, 41).hex() ==
      '8b4dfc6aff8b563033c03945086aff0f94c050506a016a0151516a008d45ec8bce505050e8f3c3e6ff',
      rd(0x6f570284, 41).hex())
check('b_emit_tgt', call_target(0x6f5702a8) == 0x6f3dc6a0, hex(call_target(0x6f5702a8)))
check('b_edi_4c', rd(0x6f5702ad, 10).hex() == '85c0b94c0000000f44f9',
      rd(0x6f5702ad, 10).hex())
check('b_release', rd(0x6f5702b7, 13).hex() == '837d0800740733c9e87c05acff',
      rd(0x6f5702b7, 13).hex())
check('b_release_tgt', call_target(0x6f5702bf) == 0x6f030840, hex(call_target(0x6f5702bf)))
check('b_edi_ret4c', rd(0x6f5702c4, 15).hex() == '85ff740b8bc75f5e5b8be55dc21400',
      rd(0x6f5702c4, 15).hex())

# 后半面：FUN_6f053660(ecx=&[ebp-0xc], edx=&[ebp-0x14], arg1=&{*arg2,*arg3})／
# FUN_6f3f6920(ecx=this, &[ebp-8], [this+0x50])／arg4 门／FUN_6f0527e0→comiss/ja→0x4c
check('b_post_head', rd(0x6f5702d3, 12).hex() == '8b750c8d55ec8b7d108d4df4',
      rd(0x6f5702d3, 12).hex())
check('b_53660_call', rd(0x6f5702df, 19).hex() ==
      '8b068945e48b078945e88d45e450e86e33aeff', rd(0x6f5702df, 19).hex())
check('b_53660_tgt', call_target(0x6f5702ed) == 0x6f053660, hex(call_target(0x6f5702ed)))
check('b_50_field', rd(0x6f5702f2, 14).hex() == 'ff73508d45f88bcb50e82066e8ff',
      rd(0x6f5702f2, 14).hex())
check('b_3920_tgt', call_target(0x6f5702fb) == 0x6f3f6920, hex(call_target(0x6f5702fb)))
check('b_arg4_gate', rd(0x6f570300, 6).hex() == '837d1400751c', rd(0x6f570300, 6).hex())
check('b_527e0_call', rd(0x6f570306, 14).hex() == '8d4df8518bd18d4d0ce8cc24aeff',
      rd(0x6f570306, 14).hex())
check('b_527e0_tgt', call_target(0x6f57030f) == 0x6f0527e0, hex(call_target(0x6f57030f)))
check('b_range_check', rd(0x6f570314, 14).hex() == 'f30f1045f40f2f000f87dbfeffff',
      rd(0x6f570314, 14).hex())
check('b_range_ja', INS_D[0x6f57031c][3] == '0x6f5701fd', INS_D[0x6f57031c][3])

# 写回尾段与成功返回：*arg2=[ebp-0x14]／*arg3=[ebp-0x10] → ret 0
check('b_writeback', rd(0x6f570322, 10).hex() == '8b45ec89068b45f08907',
      rd(0x6f570322, 10).hex())
check('b_success_ret', rd(0x6f57032c, 11).hex() == '5f5e33c05b8be55dc21400',
      rd(0x6f57032c, 11).hex())

# ---------------------------------------------------------------------------
# ④ 被调面 11 体尾 ret 形（栈参清算形）
# ---------------------------------------------------------------------------
CALLEE_TAIL = [
    (0x6f46f440, '0x14', 'ret 0x14（5 栈参自清＝id＋四 dummy 共享形闭合）'),
    (0x6f3dc6a0, '0x30', 'ret 0x30（12 栈参自清）'),
    (0x6f3f6920, '8', 'ret 8'),
    (0x6f053660, '4', 'ret 4'),
    (0x6f0527e0, '4', 'ret 4'),
    (0x6f634b40, '', '裸 ret（零栈参）'),
    (0x6f359ff0, '', '裸 ret（零栈参）'),
    (0x6f030840, '', '裸 ret（零栈参）'),
    (0x6f57b390, '', '裸 ret（零栈参·6B 常量 getter）'),
    (0x6f038ae0, '', '裸 ret（零栈参）'),
    (0x6f61ba60, '', '裸 ret（零栈参·6B 常量 getter）'),
]
for _fn, _ret, _lbl in CALLEE_TAIL:
    _ins = body_walk(_fn)
    _tail = _ins[-1]
    check('callee_%x_tail' % _fn, _tail[2] == 'ret' and _tail[3] == _ret,
          '%s %s' % (_tail[2], _tail[3]))

# ---------------------------------------------------------------------------
# ⑤ caller 全谱：E8 恰 15 站＋11 宿主容器候选＋两在档 caller 站级装配与返回消费
# ---------------------------------------------------------------------------
EXPECT_SITES = [0x6f49db2d, 0x6f4af3f7, 0x6f532247, 0x6f564ade, 0x6f564b16,
                0x6f564c2f, 0x6f564c63, 0x6f564d50, 0x6f56d7ba, 0x6f56fe25,
                0x6f56fffc, 0x6f571417, 0x6f5714c9, 0x6f57dbd5, 0x6f5c8bfe]
HITS = []
for _name, sva, vsize, raw, rsize in SECS:
    _lo, _hi = raw, raw + min(vsize, rsize)
    _chunk = DATA[_lo:_hi]
    for _k in range(len(_chunk) - 5):
        _b = _chunk[_k]
        if _b != 0xE8:
            continue
        _rel = struct.unpack_from('<i', _chunk, _k + 1)[0]
        _site = sva + _k
        if _site + 5 + _rel == ENTRY:
            HITS.append(_site)
HITS.sort()
check('caller_census_15', HITS == EXPECT_SITES,
      '%d sites %s' % (len(HITS), ['%x' % s for s in HITS]))

CONTAINERS = [
    (0x6f49db10, 6, '558bec53568b750c', '全库零在档'),
    (0x6f4aee40, 15, '558bec83ec185356', '全库零在档'),
    (0x6f532140, 13, '558bec5657ff750c', 'resolve 家族成员·E-0255 在档'),
    (0x6f564a40, 7, '558bec83ec0857ff', '全库零在档'),
    (0x6f564b80, 2, '558bec83ec145657', '全库零在档'),
    (0x6f564c90, 6, '558bec6aff68a005', 'harvest 类 vt+0x2fc 槽·E-0258 RTTI 在档'),
    (0x6f56d4f0, 13, '558bec83ec545356', 'CAbilityCargoDrop vt+0x418 体·e0264 增补九 A 在档'),
    (0x6f56fd80, 13, '558bec83ec205356', 'BerserkerRage/CargoDrop/CargoDropInstant 三 slot 共享下游·e0264 增补九 A 在档'),
    (0x6f571400, 12, '558bec538b5d1056', '全库零在档'),
    (0x6f5c8b30, 6, '558bec83ec28538b', 'CAbilityDevourCargo slot196 vt+0x310·R107 RTTI 表在档'),
]
for _va, _pad, _pro, _lbl in CONTAINERS:
    check('cont_%x_prologue' % _va, rd(_va, 8).hex().startswith(_pro), rd(_va, 8).hex())
    check('cont_%x_pad' % _va, rd(_va - _pad, _pad) == b'\xcc' * _pad,
          rd(_va - _pad, _pad).hex())

# caller① FUN_6f57dac0 分支A 站 0x6f57dbd5：this=ecx=esi（FUN_6f57dac0 this＝载货能力实例）、
# arg1=edi（十槽解析 rec）、arg2=&[ebp-0x20]（x）、arg3=&[ebp-0x1c]（y）、arg4=0、arg5=0
check('c_branchA_win', rd(0x6f57dbb4, 38).hex() ==
      '8b45d48bce8945e08b45d88945e48b45dc6a008945e88d45e46a00508d45e05057e8b625ffff',
      rd(0x6f57dbb4, 38).hex())
check('c_branchA_tgt', call_target(0x6f57dbd5) == ENTRY, hex(call_target(0x6f57dbd5)))
# 返回消费：neg/sbb/inc 归一 flag＝1 iff 返 0 → rec vt+0x180 第三参
check('c_branchA_flag', rd(0x6f57dbda, 15).hex() == '8b16f7d86a001bc08bce4057894508',
      rd(0x6f57dbda, 15).hex())
check('c_branchA_vt180_arg3', rd(0x6f57dc02, 3).hex() == 'ff7508',
      rd(0x6f57dc02, 3).hex())

# caller② FUN_6f56feb0 订单带体站 0x6f56fffc：this=ecx=edi（载货能力实例）、arg1=esi（解析 rec）、
# arg2=&[ebp-0x14]、arg3=&[ebp-0x10]、arg4=sete([ebx+0x1fc]==0x10)、arg5=0；rec 位 0x100 支
# 先 FUN_6f5712c0(edi,&[ebp-0x14],&[ebp-0x10]) 预填位源
check('c_belt_prefill', rd(0x6f56ffca, 24).hex() ==
      'f7465c00010000740f8d45f08bcf508d45ec50e8de120000', rd(0x6f56ffca, 24).hex())
check('c_belt_prefill_tgt', call_target(0x6f56ffdd) == 0x6f5712c0,
      hex(call_target(0x6f56ffdd)))
check('c_belt_win', rd(0x6f56ffe2, 31).hex() ==
      '33c08bcf83bbfc010000106a000f94c0508d45f0508d45ec5056e88f010000',
      rd(0x6f56ffe2, 31).hex())
check('c_belt_tgt', call_target(0x6f56fffc) == ENTRY, hex(call_target(0x6f56fffc)))
check('c_belt_flagcheck', rd(0x6f570001, 8).hex() == '85c00f854f010000',
      rd(0x6f570001, 8).hex())
check('c_belt_jne', body_walk(0x6f570001, 64)[1][3] == '0x6f570158',
      body_walk(0x6f570001, 64)[1][3])

# ---------------------------------------------------------------------------
# 摘要
# ---------------------------------------------------------------------------
SUM.append('SPRITE-UNLOAD-EV 摘要（render/worldrender 台账 w44 第 113 轮·纯取证零码·'
           '零桥 capstone＋PE 直读·零 REA job〔桥冷〕）')
SUM.append('')
SUM.append('== 对账与取号 ==')
SUM.append('A. 任务面＝worldrender 台账 R112 沿留移交①（R111 沿留① 现态维持待领件）＝'
           'FUN_6f570190（FUN_6f57dac0 分支A 每载卸放体·增补十三 只转录 256B 头段）全形与业务名；'
           '开工 fetch HEAD 5582c23e＝调度基点同点；台账末节现读＝R112（ANIMA-MATRIX-EV bf39126b '
           '已在库）＝顺延取号 R113；R112 沿留③（FUN_6f766ad0 归型句·归 e0313 域）与④（e0302 '
           '未决 12/14＋第 61 轮 9–11）不取原样接转；沿留②（FUN_6f76ef80/FUN_6f343150/'
           'FUN_6f3431c0 三体语义·按需）额度节约令移交沿留。')
SUM.append('')
SUM.append('== 定谳 ==')
SUM.append('B. FUN_6f570190 全形＝[0x6f570190,0x6f570337) 423B/159 条·thiscall（ecx=this＝载货'
           '能力实例·ret 0x14＝5 栈参：arg1=被卸载单位记录 rec·arg2=&x·arg3=&y（分立单 dword '
           '指针）·arg4=范围门跳过旗·arg5=[ebp+0x18] 全体零读＝死参）·尾垫 cc×9＋邻函数 '
           'FUN_6f570340 真入口（558bec 序言）。站级链＝esi=[this+0x30] 宿主（零→FUN_6f038ae0 '
           '兜底·站 0x6f5701a5）→[host+0x5c]&0x100 门（站 0x6f5701ac·置位跳过能力查询）→'
           "'Adro' 查询（四 dummy push 1,1,0,0＋FUN_6f57b390 常量 getter 站 0x6f5701bd＋"
           'FUN_6f46f440 站 0x6f5701c5→ebx）＋Amed 查询（FUN_6f61ba60 常量 getter 站 '
           '0x6f5701d4＋FUN_6f46f440 站 0x6f5701dc→edi）→双能力门（存在才检：[ability+0x3c]>0 '
           '直拒站 0x6f5701e7/0x6f57020f；vt+0x268(ability,0)==0 拒站 0x6f5701f3/0x6f57021b）→'
           '主路径三静默门（[host+0x1ec]==0 站 0x6f570228／arg1=0 站 0x6f570238／'
           '[arg1+0x5c]&0x100 站 0x6f570240 → 0x6f57032c 静默返 0）→*arg2/*arg3 解引 '
           '（0x6f57024d/0x6f570255）→FUN_6f359ff0() 返回复用 [ebp+8] 槽（0x6f57025d）→'
           'FUN_6f634b40(ecx=&x, edx=&y) 定位对象（0x6f57026b·[ebp-4] 复写）→非零 '
           'FUN_6f030840(ecx=1)（0x6f57027f）→FUN_6f3dc6a0(ecx=arg1 单位, edx=[arg1+0x30] '
           '宿主, 栈 12 参：&x×3, 0, 定位对象×2, 1, 1, sete([ebp+8]==0)×2, -1×2)（0x6f5702a8·'
           'ret 0x30 自清）→返 0 时 edi=0x4c（cmove 0x6f5702b4）→非零 FUN_6f030840(ecx=0) '
           '（0x6f5702bf）→edi!=0 返 0x4c（0x6f5702c8）→FUN_6f053660(ecx=&[ebp-0xc] 浮点出参, '
           'edx=&[ebp-0x14], arg1=&{*arg2,*arg3} 二原值栈构)（0x6f5702ed）→FUN_6f3f6920(ecx=this, '
           '&[ebp-8], [this+0x50])（0x6f5702fb·+0x50 读站＝AbilityDataLevel Area 取值·E-0310 Q2 '
           'join）→arg4==0 才做比较门（0x6f570300）→FUN_6f0527e0(ecx=&[ebp+0xc] 死参槽复用, '
           'edx=&[ebp-8], arg1=&[ebp-8])＝Area²（软浮点乘·E-0250 签名 join·eax 返 dst 指针形'
           '〔[eax] 复解引消费〕）→comiss [ebp-0xc],[eax] ja→0x4c（0x6f570314..0x6f57031c）＝'
           '距离量 > Area² 拒（范围域闭合读法·FUN_6f053660 距离量体级沿留）→写回 '
           '*arg2=[ebp-0x14]／*arg3=[ebp-0x10]（0x6f570322..0x6f57032a）→ret 0。')
SUM.append('C. 返回语义：0＝发射成功（含 *arg2/*arg3 写回＝调位点回传）；0x4c＝被拒'
           "（'Adro'/'Amed' 门不过〔+0x3c>0 或 vt+0x268==0〕或 arg4 范围门〔out>limit〕）；"
           '静默返 0＝[host+0x1ec]==0／arg1=0／[arg1+0x5c]&0x100——与成功同码，caller 归一后'
           '同作「已执行」消费（caller② 死载支 FUN_6f5712c0 预填位仍进后续 vt+0x180＝同构实证）。')
SUM.append("D. 'Amed'（0x416d6564）＝新 4CC：FUN_6f61ba60 6B 常量 getter（b8 64 65 6d 41 c3＝"
           'mov eax,0x416d6564; ret·裸 ret 栈参共享形·尾垫 cc×6）——键业务名归能力数据域'
           "（R111 沿留③ 'Achd'/'Bmil' 同族）。裸 ret 栈参共享形闭环补证：本站四 dummy "
           'push 1,1,0,0＋getter 返回值 push 恰为 FUN_6f46f440 的 5 栈参（尾 ret 0x14 自清）＝'
           'e0264 续轮追记①「四 dummy 由外层 FUN_6f46f440 ret 0x14 一并回收」字节级复证'
           '（getter 互插仅为 imm 直推栈参）。')
SUM.append('E. 被调面 11 体尾 ret 形全钉＋在档身份 join：FUN_6f46f440 ret 0x14（＝4CC 分派单元'
           '字段 getter·e0264 在档〔937 E8 callers 通用族〕）／FUN_6f3dc6a0 ret 0x30（12 栈参自清＝'
           '发射被调·全库零在档＝真新体）／'
           'FUN_6f3f6920 ret 8（＝AbilityDataLevel Area 取值体·E-0310 Q2 在档 extent '
           '[0x6f3f6920,0x6f3f6979) 89B·e0264 安装体 [ebx+0x50] 三读同族 join）／FUN_6f053660 '
           'ret 4（call 形态多域在档〔E-0250h walk×2／E-0250g ×5〕·e0264 订单带中段阈 '
           '[0x6fbea88c] 比较语境·体级空洞）／FUN_6f0527e0 ret 4（＝软浮点乘·E-0250 在档签名 '
           'ECX=dst,EDX=a,栈=b）／FUN_6f634b40 裸 ret（＝计算合法落点·E-0310 AEbl CAbilityBlink '
           '行 join·e0250g [0x6fbb82bc] 读者）／FUN_6f359ff0 裸 ret（全库零在档＝真新体）／'
           'FUN_6f030840 裸 ret（首指令 mov eax,[0x6fbb82bc]·e0231-timerev2／e0250g 在档·'
           '与 634b40 同全局·业务名沿留）／FUN_6f57b390 裸 ret（Adro 6B 常量 getter·R111 在档）／'
           'FUN_6f038ae0 裸 ret（host-fallback·R106 在档）／FUN_6f61ba60 裸 ret（Amed 新 getter'
           '·本窗新钉）。')
SUM.append('F. caller 全谱＝全图 E8 恰 15 站（E9/imm32 双零）／11 宿主容器候选（cc 垫＋558bec '
           '序言验证）＋在档身份 join：FUN_6f49db10（0x6f49db2d·全库零在档）／FUN_6f4aee40'
           '（0x6f4af3f7·全库零在档）／FUN_6f532140（0x6f532247·resolve 家族成员·E-0255 在档）／'
           'FUN_6f564a40（0x6f564ade·0x6f564b16·全库零在档）／FUN_6f564b80（0x6f564c2f·'
           '0x6f564c63·全库零在档）／FUN_6f564c90（0x6f564d50·harvest 类 vt+0x2fc 槽·E-0258 '
           'RTTI 在档）／FUN_6f56d4f0（0x6f56d7ba·＝CAbilityCargoDrop vt+0x418 体·e0264 增补九 A '
           '在档＝Adro 专用槽体也走本发射体）／FUN_6f56fd80（0x6f56fe25·BerserkerRage vt+0x3c0／'
           'CargoDrop vt+0x418／CargoDropInstant vt+0x3c0 三 slot 共享下游·e0264 增补九 A 在档）／'
           'FUN_6f571400（0x6f571417·0x6f5714c9·全库零在档）／FUN_6f5c8b30（0x6f5c8bfe·＝'
           'CAbilityDevourCargo slot196 vt+0x310·R107 RTTI 表在档＝DevourCargo 卸载槽体）＋'
           '在档两体 FUN_6f56feb0（0x6f56fffc·订单带体·增补九 B）／FUN_6f57dac0（0x6f57dbd5·'
           'slot195 共享卸载体·增补十/十三）。')
SUM.append('G. 两在档 caller 站级装配与返回消费：caller① FUN_6f57dac0 分支A＝this=ecx=esi'
           '（FUN_6f57dac0 this＝载货能力实例·[esi+0x74] 计数域对合）·arg1=edi（十槽 '
           'FUN_6f044150 解析 rec）·arg2=&[ebp-0x20]（x）·arg3=&[ebp-0x1c]（y·z 在 '
           '[ebp-0x18] 不传）·arg4=0·arg5=0（站窗 0x6f57dbb4..0x6f57dbda 34 字节钉）；返回 '
           'neg/sbb/inc 归一 flag＝1 iff 返 0（0x6f57dbda..0x6f57dbe6）→rec vt+0x180 十参'
           '第三参（0x6f57dc02 ff7508）。caller② FUN_6f56feb0＝this=ecx=edi（载货能力实例）·'
           'arg1=esi（解析 rec）·arg2=&[ebp-0x14]·arg3=&[ebp-0x10]·arg4=sete([ebx+0x1fc]==0x10)·'
           'arg5=0；rec [esi+0x5c]&0x100 支先 FUN_6f5712c0(edi,&x,&y) 预填位源'
           '（0x6f56ffca..0x6f56ffe2）→返非零 jne 0x6f570158 跳过（0x6f570001）＝返零才走 '
           'vt+0x180(rec,&x,&y,1,...) 后续族——增补十三括记「FUN_6f570190(rec,&位,&?,0,0)」'
           '之 rec＝栈参 arg1＝edi 对合无冲突·this 面与 arg2/arg3 分立单 dword 形为本窗补钉。')
SUM.append('H. 业务名裁定：FUN_6f570190＝每载卸放发射体（维持 R111「每载卸放体」名·范围精化＝'
           '非 FUN_6f57dac0 分支A 专属：FUN_6f56feb0 订单带体／FUN_6f56d4f0 CargoDrop vt+0x418 体／'
           'FUN_6f5c8b30 DevourCargo slot196 同形消费·15 站全谱）；字面依据＝逐载调用（十槽环）＋'
           '12 参发射体 FUN_6f3dc6a0(ecx=单位, edx=宿主)＋FUN_6f634b40 合法落点计算器（E-0310 '
           'AEbl Blink 同构 join：合法落点→unit vt+0x180＝本体落点写回→caller vt+0x180 同构）＋'
           '范围域 Area² 门闭合＋0/0x4c 双码。0x4c 失败码业务义与 FUN_6f3dc6a0 12 参语义＝'
           '体级/运行期沿留，本窗不猜。')
SUM.append('')
SUM.append('== OPEN（不在本刀·移交后续窗）==')
SUM.append('I. 被调面余留体级（本窗站级已钉·在档状态各注）：FUN_6f3dc6a0（12 栈参 ret 0x30·'
           'ecx=单位·edx=[单位+0x30]·卸放发射候选·12 参形 {&x×3, 0, 定位对象×2, 1, 1, '
           'sete 旗×2, -1×2}·全库零在档＝真新体）／FUN_6f359ff0（无参·返回复用 [ebp+8]·'
           '全库零在档＝真新体）／FUN_6f053660（ecx=&[ebp-0xc] 出参, edx=&[ebp-0x14], '
           'arg1=&{*arg2,*arg3}·距离量候选·call 形态在档体级空洞）／FUN_6f030840（ecx=1/0 对＝'
           '计数/锁形候选·[0x6fbb82bc] 全局读者·业务名沿留）／FUN_6f5712c0（ecx=能力实例, &x, '
           '&y·死载位源·call 形态 R107 呼叫清单在档·体级空洞）／FUN_6f634b40 是否就地改写 '
           '*arg2/*arg3（合法落点钳制形·体级按需）。')
SUM.append('J. caller 宿主容器体级待领五件（全库零在档）：FUN_6f49db10／FUN_6f4aee40／'
           'FUN_6f564a40／FUN_6f564b80／FUN_6f571400；在档容器体级按需（F 节 join 五件）；'
           '0x4c 失败码业务义（运行期/对局域）；字段域沿留：[host+0x1ec] 门字段／'
           '[ability+0x3c] 门字段／[ability+0x50]（R110 沿留④ 原样＋本窗新增读站 0x6f5702f2＋'
           'AbilityDataLevel 域 join）／[host+0x5c] bit8(0x100) 与 [rec+0x5c] bit12(0x1000) '
           '旗语义；vt+0x268（能力对象·push 0 门）与 rec vt+0x180 十参体语义。Amed 键业务名'
           '（能力数据域·0x6fbe7exx 串址面归 e0169 沿留）。')
SUM.append('K. R112 沿留②③④⑤原样接转：②FUN_6f76ef80/FUN_6f343150/FUN_6f3431c0 三体'
           '（FUN_6f368480 容器内 eye/target 生产与轮前站）语义按需③FUN_6f766ad0 归型句'
           '（归 e0313 域）④e0302 未决 12/14＋第 61 轮 9–11（12 运行期他机、9 归对局线）'
           '⑤R110/R109 沿留其余项原样。')
SUM.append('')
SUM.append('== 附录：站级钉值全文（按面分组；结论所依赖的可核摘录）==')
SUM.append('## FUN_6f570190 全形（[0x6f570190,0x6f570337) 423B/159 条·ret 0x14）')
SUM.append('   序言 0x6f570190: push ebp; mov ebp,esp; sub esp,0x1c; push ebx; mov ebx,ecx; '
           'push esi; push edi; mov [ebp-4],ebx')
SUM.append('   host 取取 0x6f57019e: mov esi,[ebx+0x30]; test; jne +7; call FUN_6f038ae0 '
           '(0x6f5701a5); mov esi,eax')
SUM.append("   'Adro' 0x6f5701b5: push 1,1,0,0; call FUN_6f57b390 (0x6f5701bd); push eax; "
           'mov ecx,esi; call FUN_6f46f440 (0x6f5701c5) → ebx')
SUM.append("   'Amed' 0x6f5701ca: push 1,1,0,0; mov ebx,eax; call FUN_6f61ba60 (0x6f5701d4·"
           "b8 64 65 6d 41 c3＝0x416d6564); push eax; mov ecx,esi; call FUN_6f46f440 "
           '(0x6f5701dc) → edi')
SUM.append('   双门 0x6f5701e7/0x6f57020f: cmp [ability+0x3c],0 jg→0x6f5701fd；'
           'vt+0x268(ability,0) test→jne/je 0x6f5701fd；0x6f5701fd 早退块 '
           '5f 5e b8 4c000000 5b 8be5 5d c21400（返 0x4c）')
SUM.append('   主路径 0x6f570228: cmp [esi+0x1ec],0 je→0x6f57032c；0x6f570235: esi=[ebp+8] '
           'test je；0x6f570240: test [esi+0x5c],0x100 jne→0x6f57032c（三静默门＝返 0）')
SUM.append('   12 参发射 0x6f570284..0x6f5702a8: mov ecx,[ebp-4](定位对象); push -1; '
           'mov edx,[esi+0x30]; xor eax; cmp [ebp+8],eax; push -1; sete al; push eax×2; '
           'push 1×2; push ecx×2; push 0; lea eax,[ebp-0x14]; mov ecx,esi; push eax×3; '
           'call FUN_6f3dc6a0 (0x6f5702a8)')
SUM.append('   0x4c 装载 0x6f5702ad: test eax; mov ecx,0x4c; cmove edi,ecx；'
           '0x6f5702b7: cmp [ebp+8],0 je+7; xor ecx,ecx; call FUN_6f030840；'
           '0x6f5702c4: test edi; je+0xb; mov eax,edi; pop×3; leave; ret 0x14')
SUM.append('   后半 0x6f5702d3: esi=[ebp+0xc]; lea edx,[ebp-0x14]; edi=[ebp+0x10]; '
           'lea ecx,[ebp-0xc]; [ebp-0x1c]=*arg2; [ebp-0x18]=*arg3; lea eax,[ebp-0x1c]; push; '
           'call FUN_6f053660 (0x6f5702ed); push [ebx+0x50]; lea eax,[ebp-8]; mov ecx,ebx; '
           'push; call FUN_6f3f6920 (0x6f5702fb)')
SUM.append('   范围门 0x6f570300: cmp [ebp+0x14],0 jne→0x6f570322（arg4 跳过）；'
           '0x6f570306: lea ecx,[ebp-8]; push; mov edx,ecx; lea ecx,[ebp+0xc]; '
           'call FUN_6f0527e0 (0x6f57030f); movss xmm0,[ebp-0xc]; comiss xmm0,[eax]; '
           'ja→0x6f5701fd')
SUM.append('   写回 0x6f570322: mov eax,[ebp-0x14]; mov [esi],eax; mov eax,[ebp-0x10]; '
           'mov [edi],eax；0x6f57032c: pop edi; pop esi; xor eax,eax; pop ebx; leave; ret 0x14')
SUM.append('## caller 站级装配')
SUM.append('   分支A 0x6f57dbb4..0x6f57dbda: mov eax,[ebp-0x2c](x); mov ecx,esi; '
           'mov [ebp-0x20],eax; mov eax,[ebp-0x28](y); mov [ebp-0x1c],eax; '
           'mov eax,[ebp-0x24](z); push 0; mov [ebp-0x18],eax; lea eax,[ebp-0x1c]; push 0; '
           'push eax; lea eax,[ebp-0x20]; push eax; push edi; call FUN_6f570190 (0x6f57dbd5)')
SUM.append('   分支A 消费 0x6f57dbda..0x6f57dbe9: mov edx,[esi]; neg eax; push 0; '
           'sbb eax,eax; mov ecx,esi; inc eax; push edi; mov [ebp+8],eax（flag＝1 iff 返 0）'
           '→rec vt+0x180(rec,&x,&y,flag,1,-1,0,0,0,-1,0) 第三参 0x6f57dc02 ff7508')
SUM.append('   订单带体 0x6f56ffca..0x6f570001: test [esi+0x5c],0x100; je+0xf; '
           'lea eax,[ebp-0x10]; mov ecx,edi; push eax; lea eax,[ebp-0x14]; push eax; '
           'call FUN_6f5712c0 (0x6f56ffdd)（位 0x100 支预填）；0x6f56ffe2: xor eax; mov ecx,edi; '
           'cmp [ebx+0x1fc],0x10; push 0; sete al; push eax; lea/push &[ebp-0x10]; '
           'lea/push &[ebp-0x14]; push esi; call FUN_6f570190 (0x6f56fffc)')
SUM.append('   订单带体消费 0x6f570001: test eax,eax; jne 0x6f570158（非零跳过后续族）'
           '＝返零才走 vt+0x180(rec,&x,&y,1,1,-1,0,0,0,-1,0)——arg3 硬编 1 与分支A 归一 '
           'flag 同义')
SUM.append('## 宿主容器候选（cc 垫＋558bec 序言·体级待领）')
for _va, _pad, _pro, _lbl in CONTAINERS:
    SUM.append('   0x%x（垫 cc×%d·序言 %s·%s）' % (_va, _pad, _pro, _lbl))
SUM.append('## 被调面尾 ret 形')
for _fn, _ret, _lbl in CALLEE_TAIL:
    SUM.append('   FUN_%x：%s' % (_fn, _lbl))
SUM.append('')
SUM.append('PASS %d FAIL %d' % (len(PASS), len(FAILS)))
if FAILS:
    SUM.append('FAILS:')
    for f in FAILS:
        SUM.append('  ' + f)

text = '\n'.join(SUM) + '\n'

if '--write' in sys.argv:
    with open(SUMMARY, 'w', encoding='utf-8', newline='\n') as f:
        f.write(text)
    print('WROTE', SUMMARY)
elif '--check' in sys.argv:
    old = open(SUMMARY, 'r', encoding='utf-8', newline='').read()
    print('CHECK', 'SAME-HASH' if old == text else 'MISMATCH')
    if old != text:
        sys.exit(1)
else:
    print(text)
print('PASS %d FAIL %d' % (len(PASS), len(FAILS)))
for f in FAILS:
    print('  FAIL:', f)
