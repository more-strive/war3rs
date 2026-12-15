#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_stub3_ev.py — RENDER-STUB3-EV 桩三 caller 容器体级闭合（对账核转＋余项清账）零桥探针。

面（render 台账 w44 第 111 轮；对账核转 e0264 增补八续轮追记〔容器定位已闭〕＋增补九 A/B〔订单带体
业务名与隐桩①站语境已闭〕＋增补十〔FUN_6f57dac0＝死亡解绑业务名已闭〕；余项清账）：
  ① 两桩体全形：隐桩 FUN_6f5873c0（解绑薄壳 26B/10 条）与显桩 FUN_6f588f70（绑定薄壳 26B/10 条）
     逐条钉＝桩的装载语义第一层（host 取取→FUN_6f67c6a0(host, 0/1)）。
  ② 装载语义底层 FUN_6f67c6a0 全形复钉（85B/28 条·双 ret 4）：arg=0 有实例才解绑（FUN_6f3ad9e0）／
     arg≠0 等值门→惰建 COccupUI（FUN_6f3990c0）→FUN_6f3b37f0 绑定。
  ③ 隐桩 caller② 0x6f57deb2∈FUN_6f57dac0 体级＝五货运 slot195 共享卸载体（598B/327 条·ret 4）：
     分支A（arg1+0xc==host 全卸带·撤双计时器+清旗 ~0x300+'Achd' 查询+逐槽卸放+sub [+0x74]）／
     分支B（单载卸放+十计数紧缩链 10 对）；公共尾段转移门＝入带时非空∧卸后归零→隐桩。
  ④ 显桩 caller 0x6f5823d5∈FUN_6f582330 体级＝装载体（722B/255 条·ret 8）：早退面＋主路径
     （十槽找空槽→vt+0x32c 空桩钩→死亡位活旗→'Bmil' 查询→槽柄对写入→add [+0x74]→单例走查→
     0x400 门）→显支转移门＝入带时空∧装载后非零→显桩。两门对偶＝占用 UI 恰在载货计数非零区间绑定。
  ⑤ 勘误裁定字节复核（R109 增补十 勘误候选①②）：五货运表 +0x3c/+0x40/+0x308/+0x30c/+0x314
     逐表对合＋slot194 基体返 0／Devour·Meat 覆写返 1 字节；CargoDrop 对照（不在五表网络）。
  ⑥ 隐桩 caller① 0x6f570168∈FUN_6f56feb0 尾段门复钉（增补九 B 对合）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉）；不启动任何进程、不 attach、
零运行期探针、零视觉判读、零 crates 触碰。

运行：python -I evidence/parsers/probe_render_stub3_ev.py [--write|--check]
摘要：evidence/summaries/render-stub3-ev.txt（确定性双跑同哈希）。
反汇编全文：.local/render-stub3-ev/（留盘不入仓）。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-stub3-ev.txt')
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


def dw(va):
    return struct.unpack_from('<I', DATA, va2off(va))[0]


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = False


def disasm(entry, nbytes):
    off = va2off(entry)
    code = DATA[off:off + nbytes]
    ins = []
    for i in MD.disasm(code, entry):
        ins.append((i.address, i.size, i.mnemonic, i.op_str))
        if i.mnemonic == 'ret':
            nxt = code[i.address - entry + i.size:i.address - entry + i.size + 1]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
    return ins


# ---------------------------------------------------------------------------
# ① 两桩体全形＋'Achd'/'Bmil' 常量 getter
# ---------------------------------------------------------------------------
# FUN_6f5873c0 隐桩（解绑薄壳）逐条：10 条 26B extent [0x6f5873c0,0x6f5873da)
STUB_UNBIND_HEAD = '8b413085c07509e81417abff85c07409'      # head..call 6f038ae0..je
STUB_UNBIND_TAIL = '6a008bc8e8c7520f00c3'                  # push0;mov ecx,eax;call 6f67c6a0;ret
check('stub5873c0_head', rd(0x6f5873c0, 16).hex() == STUB_UNBIND_HEAD,
      rd(0x6f5873c0, 16).hex())
check('stub5873c0_tail', rd(0x6f5873d0, 10).hex() == STUB_UNBIND_TAIL,
      rd(0x6f5873d0, 10).hex())
check('stub5873c0_pad', rd(0x6f5873da, 7) == b'\xcc' * 6 + b'\x55',
      rd(0x6f5873da, 7).hex())

# FUN_6f588f70 显桩（绑定薄壳）逐条：同形 push 1
STUB_BIND_HEAD = '8b413085c07509e864fbaaff85c07409'        # head..call 6f038ae0..je
STUB_BIND_TAIL = '6a018bc8e817370f00c3'                    # push1;mov ecx,eax;call 6f67c6a0;ret
check('stub588f70_head', rd(0x6f588f70, 16).hex() == STUB_BIND_HEAD,
      rd(0x6f588f70, 16).hex())
check('stub588f70_tail', rd(0x6f588f80, 10).hex() == STUB_BIND_TAIL,
      rd(0x6f588f80, 10).hex())
check('stub588f70_pad', rd(0x6f588f8a, 7) == b'\xcc' * 6 + b'\x55',
      rd(0x6f588f8a, 7).hex())

# 两桩 capstone 全形
ins_u = disasm(0x6f5873c0, 64)
ins_b = disasm(0x6f588f70, 64)
check('stub5873c0_count', len(ins_u) == 10, len(ins_u))
check('stub588f70_count', len(ins_b) == 10, len(ins_b))
check('stub5873c0_calls', ins_u[3][3] == '0x6f038ae0' and ins_u[8][3] == '0x6f67c6a0',
      '%s %s' % (ins_u[3][3], ins_u[8][3]))
check('stub588f70_calls', ins_b[3][3] == '0x6f038ae0' and ins_b[8][3] == '0x6f67c6a0',
      '%s %s' % (ins_b[3][3], ins_b[8][3]))
check('stub_push_arg', ins_u[6][2] == 'push' and ins_u[6][3] == '0'
      and ins_b[6][2] == 'push' and ins_b[6][3] == '1',
      '%s %s' % (ins_u[6][3], ins_b[6][3]))

# 'Achd'/'Bmil' 6B 常量 getter（mov eax,imm32; ret·裸 ret 栈参共享形调用方预推 4 dummy）
check('achd_getter', rd(0x6f53b570, 6).hex() == 'b864686341c3',
      rd(0x6f53b570, 6).hex())
check('bmil_getter', rd(0x6f61bd50, 6).hex() == 'b86c696d42c3',
      rd(0x6f61bd50, 6).hex())
check('achd_imm', dw(0x6f53b571) == 0x41636864, hex(dw(0x6f53b571)))
check('bmil_imm', dw(0x6f61bd51) == 0x426d696c, hex(dw(0x6f61bd51)))
check('achd_pad', rd(0x6f53b576, 2) == b'\xcc\xcc')
check('bmil_pad', rd(0x6f61bd56, 2) == b'\xcc\xcc')

# ---------------------------------------------------------------------------
# ② 装载语义底层 FUN_6f67c6a0 全形复钉（85B/28 条·双 ret 4）
# ---------------------------------------------------------------------------
check('c6a0_prologue', rd(0x6f67c6a0, 11).hex() == '558bec837d0800568bf174',
      rd(0x6f67c6a0, 11).hex())
check('c6a0_je_unbind', rd(0x6f67c6aa, 2).hex() == '7435', rd(0x6f67c6aa, 2).hex())
check('c6a0_call_8890', rd(0x6f67c6ac, 5).hex() == 'e8dfc1feff')
check('c6a0_call_9300', rd(0x6f67c6b3, 5).hex() == 'e848ccbcff')
check('c6a0_cmp_2c8', rd(0x6f67c6bc, 7).hex() == '83bec802000000')
check('c6a0_call_factory', rd(0x6f67c6c5, 5).hex() == 'e8f6c9d1ff')
check('c6a0_store_2c8', rd(0x6f67c6ca, 6).hex() == '8986c8020000')
check('c6a0_call_bind', rd(0x6f67c6d7, 5).hex() == 'e81471d3ff')
check('c6a0_ret_bind', rd(0x6f67c6de, 3).hex() == 'c20400')
check('c6a0_ld_2c8', rd(0x6f67c6e1, 6).hex() == '8b8ec8020000')
check('c6a0_call_unbind', rd(0x6f67c6eb, 5).hex() == 'e8f012d3ff')
check('c6a0_ret_unbind', rd(0x6f67c6f2, 3).hex() == 'c20400')
ins_c = disasm(0x6f67c6a0, 192)
check('c6a0_count', len(ins_c) == 28, len(ins_c))
check('c6a0_targets', ins_c[6][3] == '0x6f668890' and ins_c[8][3] == '0x6f249300'
      and ins_c[13][3] == '0x6f3990c0' and ins_c[17][3] == '0x6f3b37f0'
      and ins_c[24][3] == '0x6f3ad9e0',
      '%s|%s|%s|%s|%s' % (ins_c[6][3], ins_c[8][3], ins_c[13][3], ins_c[17][3], ins_c[24][3]))

# ---------------------------------------------------------------------------
# ③ 隐桩 caller② 0x6f57deb2∈FUN_6f57dac0（五货运 slot195 共享卸载体）
# ---------------------------------------------------------------------------
check('dac0_prologue', rd(0x6f57dac0, 8).hex() == '558bec83ec2c5356')
check('dac0_ld_host', rd(0x6f57dacb, 3).hex() == '8b7e30')
check('dac0_fallback', rd(0x6f57dad5, 1) == b'\xe8', '')
check('dac0_pos_call', rd(0x6f57dae7, 6).hex() == 'ff92b8000000')
check('dac0_pos_pair', rd(0x6f57daef, 1) == b'\xe8')
check('dac0_arg_c', rd(0x6f57daf7, 3).hex() == '8b580c')
check('dac0_early_arg', rd(0x6f57daff, 6).hex() == '0f84ca030000')      # je 0x6f57decf
check('dac0_snap_flag', rd(0x6f57db05, 5).hex() == '33c0394674', rd(0x6f57db05, 5).hex())
check('dac0_sete', rd(0x6f57db0a, 6).hex() == '0f94c08945ec')           # sete al; mov [ebp-0x14],eax
check('dac0_cmp_host', rd(0x6f57db1e, 2).hex() == '3bd8')
check('dac0_jmp_branchB', rd(0x6f57db20, 6).hex() == '0f85b1010000')    # jne 0x6f57dcd7
check('dac0_cancel_278', rd(0x6f57db2c, 1) == b'\xe8')
check('dac0_cancel_28c', rd(0x6f57db37, 1) == b'\xe8')
check('dac0_clr_flags', rd(0x6f57db3c, 7).hex() == '816620fffcffff')
check('dac0_push1100', rd(0x6f57db43, 9).hex() == '6a016a016a006a00e8')
check('dac0_call_46f440', rd(0x6f57db53, 5).hex() == 'e8e818efff')
check('dac0_ring_base', rd(0x6f57db5b, 6).hex() == '8d9e84000000')
check('dac0_ring_cnt', rd(0x6f57db61, 7).hex() == 'c745f00a000000')
check('dac0_slot_subA', rd(0x6f57dc65, 3).hex() == '294674')
check('dac0_slot_subB', rd(0x6f57dda2, 3).hex() == '294674')
check('dac0_compact1', rd(0x6f57ddcd, 7).hex() == '3986240200007e')
check('dac0_compact10', rd(0x6f57de4b, 7).hex() == '3986480200007e')    # +0x248 末对
check('dac0_cmp_7c', rd(0x6f57de59, 4).hex() == '837e7c00')
check('dac0_call_3780', rd(0x6f57de61, 5).hex() == 'e81a59ffff')
check('dac0_or_1000', rd(0x6f57de6d, 7).hex() == '814b5c00100000')
check('dac0_call_6600', rd(0x6f57de9f, 5).hex() == 'e85c870f00')
# 公共尾段转移门（隐桩触发门）＝入带非空([ebp-14]==0)∧现归零([esi+74]==0)→call 隐桩
check('dac0_gate_full', rd(0x6f57dea4, 19).hex() ==
      '837dec00750d837e740075078bcee809950000',
      rd(0x6f57dea4, 19).hex())
check('dac0_call_35580', rd(0x6f57dec3, 5).hex() == 'e8b8760b00')
check('dac0_call_e750', rd(0x6f57deca, 5).hex() == 'e881080d00')
check('dac0_ret', rd(0x6f57ded5, 3).hex() == 'c20400')
check('dac0_pad', rd(0x6f57ded8, 4) == b'\xcc' * 4, rd(0x6f57ded8, 4).hex())
ins_d = disasm(0x6f57dac0, 2048)
check('dac0_count', len(ins_d) == 327, len(ins_d))
check('dac0_last_ret', ins_d[-1][0] == 0x6f57ded5 and ins_d[-1][2] == 'ret')
# 隐桩调用站解析
_check_site = [t for a, n, m, t in ins_d if a == 0x6f57deb2]
check('dac0_site_57deb2', _check_site == ['0x6f5873c0'], str(_check_site))

# ---------------------------------------------------------------------------
# ④ 显桩 caller 0x6f5823d5∈FUN_6f582330（装载体）
# ---------------------------------------------------------------------------
check('load_prologue', rd(0x6f582330, 8).hex() == '558bec83ec085356')
check('load_ld_host', rd(0x6f58233a, 3).hex() == '8b4630')
check('load_fallback', rd(0x6f582344, 1) == b'\xe8')
check('load_ret0_early', rd(0x6f582382, 3).hex() == 'c20800')
check('load_snap_flag', rd(0x6f582387, 3).hex() == '394674')
check('load_ring_base', rd(0x6f58238e, 6).hex() == '8dbe84000000')
check('load_loop_jb', rd(0x6f5823c2, 2).hex() == '72dc')
check('load_noempty_ld', rd(0x6f5823c4, 3).hex() == '8b7dfc')
# 显支转移门（显桩触发门）＝入带空([ebp-8]!=0)∧现非零([esi+74]!=0)→call 显桩
check('load_gate_full', rd(0x6f5823c7, 19).hex() ==
      '837df800740d837e740074078bcee8966b0000',
      rd(0x6f5823c7, 19).hex())
check('load_call_4860', rd(0x6f5823da, 5).hex() == '8bcee87f24')        # mov ecx,esi; call 首 3 字节
check('load_call_6600', rd(0x6f5823e3, 5).hex() == 'e818420f00')
check('load_call_e480', rd(0x6f5823ec, 5).hex() == 'e88fc0ffff')
check('load_call_97c0', rd(0x6f5823fb, 5).hex() == 'e8c0730000')
check('load_ret1', rd(0x6f58240b, 3).hex() == 'c20800')
check('load_vt32c', rd(0x6f582413, 6).hex() == 'ff902c030000')
check('load_alive_calc', rd(0x6f582419, 14).hex() == '8b7b5c8bcbc1ef08f7d783e701e8')
check('load_push1100', rd(0x6f58242b, 12).hex() == '6a016a016a006a00e8189909')
check('load_call_46f440', rd(0x6f582438, 8).hex() == '508bcbe800d0eeff')
check('load_call_1160', rd(0x6f582447, 5).hex() == 'e814edeeff')
check('load_test_100', rd(0x6f582450, 7).hex() == 'f7435c00010000')
check('load_ret_abort', rd(0x6f582461, 3).hex() == 'c20800')
check('load_lea3i', rd(0x6f58246d, 3).hex() == '8d0440')
check('load_add21', rd(0x6f582470, 3).hex() == '8d4021')               # lea eax,[eax+0x21]
check('load_slot_ptr', rd(0x6f582473, 6).hex() == '8d0486894508')       # lea eax,[esi+eax*4]; mov [ebp+8],eax
check('load_tref_call', rd(0x6f582479, 5).hex() == 'e8d24eabff')
check('load_lga_cmp', rd(0x6f582484, 7).hex() == '81780c6c67612b')
check('load_slot_nil', rd(0x6f5824a2, 16).hex() == '8b4508c74004ffffffffc700ffffffff')
check('load_arg2_gate', rd(0x6f5824b2, 4).hex() == '837d0c00')
check('load_call_18c0', rd(0x6f5824d9, 5).hex() == 'e8e2f3eeff')
check('load_call_580', rd(0x6f5824e3, 5).hex() == 'e898300b00')
check('load_call_e750', rd(0x6f5824ea, 5).hex() == 'e861c20c00')
check('load_size_call', rd(0x6f5824f3, 5).hex() == 'e8f8d6eeff')
check('load_size_add', rd(0x6f5824f8, 3).hex() == '014674')
check('load_singleton', rd(0x6f5824fb, 6).hex() == '8b0d3842be6f')
check('load_call_3330', rd(0x6f582509, 5).hex() == 'e8220ec4ff')
check('load_call_2c50', rd(0x6f582517, 5).hex() == 'e83407cfff')
check('load_call_2610', rd(0x6f582523, 5).hex() == 'e8e800cfff')
check('load_vt84', rd(0x6f58253f, 6).hex() == 'ff9084000000')
check('load_call_ff80', rd(0x6f582568, 5).hex() == 'e813daceff')
check('load_call_35e0', rd(0x6f582572, 5).hex() == 'e86910cfff')
check('load_vt318', rd(0x6f582585, 6).hex() == 'ff9018030000')
check('load_400_gate', rd(0x6f5825b4, 7).hex() == 'f7462000040000')
check('load_400_jne', rd(0x6f5825bb, 6).hex() == '0f8506feffff')
check('load_call_a0a0', rd(0x6f5825c4, 5).hex() == 'e8d77ae8ff')
check('load_call_b390', rd(0x6f5825dc, 5).hex() == 'e8af8dffff')
check('load_call_fd0', rd(0x6f5825ef, 5).hex() == 'e8dce90000')
check('load_ret_final', rd(0x6f5825ff, 3).hex() == 'c20800')
check('load_pad', rd(0x6f582602, 4) == b'\xcc' * 4, rd(0x6f582602, 4).hex())
ins_l = disasm(0x6f582330, 2048)
check('load_count', len(ins_l) == 255, len(ins_l))
check('load_last_ret', ins_l[-1][0] == 0x6f5825ff and ins_l[-1][2] == 'ret')
_check_site2 = [t for a, n, m, t in ins_l if a == 0x6f5823d5]
check('load_site_5823d5', _check_site2 == ['0x6f588f70'], str(_check_site2))

# ---------------------------------------------------------------------------
# ⑥ 隐桩 caller① 0x6f570168∈FUN_6f56feb0 尾段门复钉（增补九 B 对合）
# ---------------------------------------------------------------------------
check('56feb0_gate', rd(0x6f570160, 13).hex() == '837f740075078bcfe853720100',
      rd(0x6f570160, 13).hex())
check('56feb0_mov_ebx', rd(0x6f57016d, 2).hex() == '8bcb')
check('56feb0_ret', rd(0x6f57018a, 3).hex() == 'c20c00')

# ---------------------------------------------------------------------------
# ⑤ 勘误裁定字节复核（R109 增补十 勘误候选①②）
# ---------------------------------------------------------------------------
VT5 = {
    'CargoHold': 0x6f9b5580,
    'Bunker': 0x6f9c74ac,
    'EntangleCargo': 0x6f9f7ea0,
    'DevourCargo': 0x6fa1bac4,
    'MeatCargo': 0x6fa40e70,
}
for _nm, _vt in VT5.items():
    check('vt_%s_3c' % _nm, dw(_vt + 0x3c) == 0x6f582020, hex(dw(_vt + 0x3c)))
    check('vt_%s_40' % _nm, dw(_vt + 0x40) == 0x6f5899f0, hex(dw(_vt + 0x40)))
    check('vt_%s_30c' % _nm, dw(_vt + 0x30c) == 0x6f57dac0, hex(dw(_vt + 0x30c)))
    check('vt_%s_314' % _nm, dw(_vt + 0x314) == 0x6f57e100, hex(dw(_vt + 0x314)))
for _nm in ('CargoHold', 'Bunker', 'EntangleCargo'):
    check('vt_%s_308' % _nm, dw(VT5[_nm] + 0x308) == 0x6f4bea70,
          hex(dw(VT5[_nm] + 0x308)))
check('vt_DevourCargo_308', dw(0x6fa1bac4 + 0x308) == 0x6f5cc8e0,
      hex(dw(0x6fa1bac4 + 0x308)))
check('vt_MeatCargo_308', dw(0x6fa40e70 + 0x308) == 0x6f620c70,
      hex(dw(0x6fa40e70 + 0x308)))
# slot194 基体与两覆写体字节
check('slot194_base_body', rd(0x6f4bea70, 4).hex() == '33c0c3cc')
check('slot194_devour_body', rd(0x6f5cc8e0, 7).hex() == 'b801000000c3cc')
check('slot194_meat_body', rd(0x6f620c70, 7).hex() == 'b801000000c3cc')
# CargoDrop 对照（不在五货运共享网络）
check('vt_CargoDrop_308', dw(0x6fa1365c + 0x308) == 0x6f589260, hex(dw(0x6fa1365c + 0x308)))
check('vt_CargoDrop_30c', dw(0x6fa1365c + 0x30c) == 0x6f5637a0, hex(dw(0x6fa1365c + 0x30c)))
check('vt_CargoDrop_314', dw(0x6fa1365c + 0x314) == 0x6f3ffb60, hex(dw(0x6fa1365c + 0x314)))
check('vt_CargoDrop_3c', dw(0x6fa1365c + 0x3c) == 0x6f581f60, hex(dw(0x6fa1365c + 0x3c)))
check('vt_CargoDrop_40', dw(0x6fa1365c + 0x40) == 0x6f40a4c0, hex(dw(0x6fa1365c + 0x40)))

# ---------------------------------------------------------------------------
# 三调用站原始字节（E8 rel32 全字节钉）
# ---------------------------------------------------------------------------
check('site_570168_raw', rd(0x6f570168, 5).hex() == 'e853720100', rd(0x6f570168, 5).hex())
check('site_57deb2_raw', rd(0x6f57deb2, 5).hex() == 'e809950000', rd(0x6f57deb2, 5).hex())
check('site_5823d5_raw', rd(0x6f5823d5, 5).hex() == 'e8966b0000', rd(0x6f5823d5, 5).hex())

# ---------------------------------------------------------------------------
# 摘要
# ---------------------------------------------------------------------------
PIN_GROUPS = [
    ('两桩体 FUN_6f5873c0（隐桩·解绑薄壳 26B/10 条）／FUN_6f588f70（显桩·绑定薄壳 26B/10 条）', [
        '0x6f5873c0/0x6f588f70: mov eax,[ecx+0x30]; test; jne +9（host 取取·空则 FUN_6f038ae0 兜底·仍空直 ret）',
        '隐桩 0x6f5873d0: push 0; mov ecx,eax; call FUN_6f67c6a0; ret（arg=0＝解绑）',
        '显桩 0x6f588f80: push 1; mov ecx,eax; call FUN_6f67c6a0; ret（arg=1＝绑定）',
        'extent：[0x6f5873c0,0x6f5873da)／[0x6f588f70,0x6f588f8a)；尾 6×int3＋邻函数 55 序言（真入口验证）',
    ]),
    ('装载语义底层 FUN_6f67c6a0（85B/28 条·双 ret 4·[0x6f67c6a0,0x6f67c6f5)）', [
        'arg=[ebp+8]：==0→0x6f67c6e1（[esi+0x2c8] 有实例才 FUN_6f3ad9e0 解绑）',
        'arg!=0→FUN_6f668890(esi)→FUN_6f249300 等值门（零→0x6f67c6f0 不绑退）→[esi+0x2c8] 惰建'
        '（工厂 FUN_6f3990c0·站 0x6f67c6c5 增补八 C 对合）→FUN_6f3b37f0(instance,esi=host) 绑定',
    ]),
    ('隐桩 caller② FUN_6f57dac0（五货运 slot195 共享卸载体·598B/327 条·ret 4·[0x6f57dac0,0x6f57ded8)）', [
        '头段：edi=[esi+0x30] host（FUN_6f038ae0 兜底）→host vt+0xb8(&out)→FUN_6f03b720 位置对；'
        'ebx=[arg1+0xc]（卸载单位承载·零→直退）；入口快照 [ebp-0x14]=sete([esi+0x74]==0)',
        '分派：cmp ebx,host（0x6f57db1e）→等＝分支A（0x6f57db26 全卸带）／不等＝分支B（0x6f57dcd7 单载卸放）',
        '分支A：FUN_6f0434f0(this+0x278)＋(this+0x28c) 撤双计时器→and [esi+0x20],0xfffffcff（清位 8/9）→'
        "FUN_6f53b570(裸 ret 形·四 dummy 0,0,1,1)＝'Achd'→FUN_6f46f440(host,'Achd') 存 [ebp-0xc]→"
        '十槽环（+0x84 步 0xc·计数 0xa）逐载：FUN_6f044150 解析→[host+0x5c]&0x10 臂 FUN_6f46ffc0 环→'
        'rec vt+0xb8+FUN_6f03b720 取自身位→FUN_6f570190(rec,&位,&?,0,0) 卸放→vt+0x334(rec,0)→'
        'rec vt+0x180(10 参·旗=[ebp+8]=FUN_6f570190 返 0 与否)→FUN_6f635580(rec,esi,0)→'
        'FUN_6f46f180(rec,1,0,0,0)→vt+0x318(rec,0)→旗=0 支 FUN_6f667900/FUN_6f67b290/FUN_6f65c480/'
        '[host+0x5c]|=0x1000→FUN_6f46fbf0(rec,1) 尺寸 sub [esi+0x74]（0x6f57dc65·R109 已记）→'
        'FUN_6f46e570→旗!=0 支 rec vt+0x80→槽柄对 {-1,-1}→[ebp-0xc]!=0∧[host+0x5c]&0x100==0∧'
        'host vt+0x114()&4→[ebp-0xc] vt+0x42c(host)→vt+0x338(rec,0)',
        '分支B：十槽扫 rec==ebx 命中 i（未命中→FUN_6f676600(host) 后落尾段）→vt+0x334(ebx,0)→'
        '[host+0x5c]&0x10 臂 FUN_6f46ffc0 环→host 位（vt+0xb8+FUN_6f03b720）→ebx vt+0x180(10 参·第三参 0)→'
        'FUN_6f46f180(ebx,1,0,0,0)→vt+0x318(ebx,0)→FUN_6f46fbf0(ebx,1) sub [esi+0x74]（0x6f57dda2·R109 已记）→'
        '[esi+i*4+0x250]=0／+0x224=0→dec [esi+0x7c]→十计数紧缩链 10 对（+0x224..+0x248 逐对 cmp/jle 跳过/'
        'else dec·0x6f57ddcd..0x6f57de59）→[esi+0x7c]==0→FUN_6f573780→FUN_6f46e570(ebx)→'
        '[ebx+0x5c]|=0x1000→槽柄对 {-1,-1}（0x84+12i）→vt+0x338(ebx,2)',
        '公共尾段转移门（0x6f57dea4..0x6f57deb2）：cmp [ebp-0x14],0; jne +0xd（入带已空→跳）／'
        'cmp [esi+0x74],0; jne +7（现非零→跳）／mov ecx,esi; call FUN_6f5873c0＝隐桩（COccupUI 解绑）'
        '＝「入带时非空∧卸后归零」转移触发',
        '尾段：arg1+0xc!=host→FUN_6f635580([ebp-8],esi,0)（ecx=arg1+0xc）→FUN_6f64e750(host)→ret 4',
    ]),
    ('显桩 caller FUN_6f582330（装载体·722B/255 条·ret 8·[0x6f582330,0x6f582602)·thiscall(arg1,arg2)）', [
        '早退面：arg1==0→返 0（0x6f582382）；FUN_6f583230(this,arg1)!=0→FUN_6f57e480(this,1)==0→返 0／'
        '否则 FUN_6f5897c0(this) 后返 0（0x6f58237b）',
        '主路径：入口快照 [ebp-8]=sete([esi+0x74]==0)（0x6f582387..0x6f582394）→十槽扫（+0x84 步 0xc）：'
        '第一个空槽（[slot]&[slot+4]==-1）或 FUN_6f044150==0→出环进装载（0x6f58240e）；'
        '十槽全占且全可解析→0x6f5823c4（edi=[ebp-4] 后落转移门·不装载）',
        '装载段：this vt+0x32c(arg1)（五货运=空桩 0x6f4c6500 钩·R109 已记）→活旗 edi=~([arg1+0x5c]>>8&1)'
        '（死亡位取反·0x6f582419..0x6f582423）→FUN_6f5dc610(arg1)→FUN_6f61bd50(裸 ret 形·四 dummy 0,0,1,1)'
        "＝'Bmil'→FUN_6f46f440(arg1,'Bmil')→非零 FUN_6f471160(arg1,·)→活∧[arg1+0x5c]&0x100→abort 返 0"
        '（0x6f582461）→i=[ebp+8]（环计数复用）→slot=&this[0x84+12i]（存回 [ebp+8]）→'
        "FUN_6f037350(arg1 句柄对 cx=[arg1+0xc]/dx=[arg1+0x10])→'[lga+' Agile tag（[o+0xc]==0x2b61676c）对合→"
        '[rec+0x14/0x18] 写入槽柄对／否则 {-1,-1}→arg2 分派（==0：活 FUN_6f662cc0(arg1,1)／亡 FUN_6f6568b0；'
        '!=0：FUN_6f656750）→FUN_6f4718c0(arg1,host)→FUN_6f635580(arg1,this,1)→FUN_6f64e750(host)→'
        'FUN_6f46fbf0(arg1,1) 尺寸 add [esi+0x74]（0x6f5824f8·R109 已记）→'
        '单例走查 [0x6fbe4238]（[ebp-4] 改写）→word[+0x28]→FUN_6f1c3330→[·+0x34]→FUN_6f272c50(arg1)/'
        'FUN_6f272610→arg1 vt+0x84→==1 臂 FUN_6f66e700(host)→FUN_6f26ff80(host,word,0,0,1)→'
        'FUN_6f2735e0(slotptr,0)→FUN_6f3599f0(0)→vt+0x318(arg1,1)→FUN_6f46f180(arg1,1,1,0,0)→'
        'FUN_6f6715a0(arg1)→FUN_6f65d220(arg1,host)→vt+0x330(arg1)→[esi+0x20]&0x400 门'
        '（置位跳过 FUN_6f40a0a0(esi,host)）',
        '显支转移门（0x6f5823c7..0x6f5823d5）：cmp [ebp-8],0; je +0xd（入带非空→跳）／'
        'cmp [esi+0x74],0; je +7（现零→跳）／mov ecx,esi; call FUN_6f588f70＝显桩（COccupUI 绑定）'
        '＝「入带时空∧装载后非零」转移触发',
        '尾段：FUN_6f3e4860(this)→FUN_6f676600(host)→FUN_6f57e480(this,1)：非零→FUN_6f5897c0→返 1／'
        '零→[host+0x5c]&4 置位→FUN_6f57b390（裸 ret 形）＝\'Adro\'→FUN_6f46f440(host,\'Adro\')→'
        '非零 FUN_6f590fd0(adro)→返 1',
        '槽复用观察：[ebp-4] 装载段中被改写为单例（0x6f582501）、[ebp+8]/[ebp+0xc] 复用作槽指针/局部'
        '（0x6f582476/0x6f582528）——「无空槽」路径（0x6f5823c4 edi=[ebp-4] reload）不经过改写站＝'
        '两路 0x6f5823e1 FUN_6f676600 的 edi 均为宿主；Ghidra 伪码消费时勿把 [ebp-4] 读成常驻 host',
    ]),
    ('勘误裁定字节复核（R109 增补十 勘误候选①②·成立·登记不翻原文）', [
        '① FUN_6f5899f0＝slot16（vt+0x40）：五表 vt+0x3c 全＝FUN_6f582020（流装载体）／+0x40 全＝FUN_6f5899f0',
        '② FUN_6f57dac0＝slot195（vt+0x30c）：五表 +0x30c 全＝0x6f57dac0；+0x308＝slot194'
        '（基体 0x6f4bea70=33 c0 c3 返 0·DevourCargo 0x6f5cc8e0／MeatCargo 0x6f620c70=b8 01 00 00 00 c3 返 1 覆写）',
        '对照：CargoDrop vt 0x6fa1365c +0x308=0x6f589260（订单 id getter·R110 在档）／+0x30c=0x6f5637a0／'
        '+0x314=0x6f3ffb60／+0x3c=0x6f581f60／+0x40=0x6f40a4c0＝不在五货运共享网络',
    ]),
    ('隐桩 caller① FUN_6f56feb0 尾段门复钉（增补九 B 对合）', [
        '0x6f570160: cmp [edi+0x74],0; jne +7; mov ecx,edi; call FUN_6f5873c0（0x6f570168·e8 53 72 01 00）'
        '→mov ecx,ebx（FUN_6f64e750）→ret 0xc（0x6f57018a）——arg2==0 链前置（增补九 B 在档）∧计数零门字节对合',
    ]),
]

SUM.append('RENDER-STUB3-EV 摘要（render 台账 w44 第 111 轮·纯取证零码·零桥 capstone·零 REA job〔桥冷〕）')
SUM.append('')
SUM.append('== 对账裁定 ==')
SUM.append('A. 任务书面「桩三 caller 容器体级闭合」三面在库消费状态：容器定位＝e0264 增补八 续轮追记'
           '（隐桩 caller 0x6f570168∈FUN_6f56feb0／0x6f57deb2∈FUN_6f57dac0／显桩 caller 0x6f5823d5∈'
           'FUN_6f582330·五入口 int3/前函数尾验证）已闭；容器业务名＝增补九 A（FUN_6f56fba0/FUN_6f570480'
           '＝CAbility 载货实例域）＋增补九 B（FUN_6f56feb0＝订单带体·this=载货实例）＋增补十（FUN_6f57dac0'
           '＝死亡解绑/slot195）＋R103（FUN_6f582330＝载货环扫描体）已闭；桩的装载语义＝增补八 C'
           '（隐桩 push 0/显桩 push 1·FUN_6f67c6a0 arg 分派）已闭；隐桩 caller① 站语境＝增补九 B 尾段已闭。')
SUM.append('B. 本窗余项清账＝隐桩 caller②（0x6f57deb2）站语境体级＋显桩 caller（0x6f5823d5）站语境体级'
           '＋两桩体全形字节级＋装载语义底层 FUN_6f67c6a0 全形＋R109 增补十 勘误候选①②字节裁定；'
           'R110 消费候选（timer_start_e0231 两级钳）已由 battle 台账 R397（TIMER-CLAMP-W·d53d6c90·'
           '本档增补十二）消费＝不重证。')
SUM.append('')
SUM.append('== 定谳 ==')
SUM.append('C. 两桩体全形：FUN_6f5873c0＝隐桩＝COccupUI 解绑薄壳（26B/10 条·thiscall 零栈参）／'
           'FUN_6f588f70＝显桩＝绑定薄壳（同形 push 1）——eax=[this+0x30] host（空→FUN_6f038ae0 兜底·'
           '仍空直 ret）→push 0/1; mov ecx,eax; call FUN_6f67c6a0→ret；两桩零 vtable 槽位＝纯直调'
           '（增补八 C 在档）。装载语义底层 FUN_6f67c6a0（85B/28 条·双 ret 4）：arg==0→[host+0x2c8]'
           ' 有实例才 FUN_6f3ad9e0 解绑；arg!=0→FUN_6f668890→FUN_6f249300 等值门→[host+0x2c8] 惰建'
           ' COccupUI（FUN_6f3990c0）→FUN_6f3b37f0 绑定。')
SUM.append('D. FUN_6f57dac0 体级＝五货运 slot195（vt+0x30c）共享卸载体（598B/327 条·ret 4·thiscall(arg1)）：'
           'arg1+0xc＝卸载单位承载；＝host（分支A 全卸带：FUN_6f0434f0 撤双计时器 [this+0x278]/[+0x28c]'
           '→and [esi+0x20],0xfffffcff 清位 8/9→FUN_6f53b570（6B 常量 getter·裸 ret 栈参共享形·四 dummy '
           "0,0,1,1）＝'Achd'→FUN_6f46f440(host,'Achd') 查询→十槽环逐载 FUN_6f570190(rec,&位,·,0,0) 卸放"
           '（位=rec 自身 vt+0xb8→FUN_6f03b720）＋vt+0x334/vt+0x180(10 参)/FUN_6f635580/FUN_6f46f180/'
           'vt+0x318 通知族→FUN_6f46fbf0(rec,1) 尺寸 sub [esi+0x74]（0x6f57dc65·R109 已记）→槽柄清）；'
           '≠host（分支B 单载卸放：十槽找 rec==arg1+0xc→宿主位卸放（ebx vt+0x180 第三参 0）→'
           'sub [esi+0x74]（0x6f57dda2·R109 已记）→计数槽清＋dec [esi+0x7c]＋十计数紧缩链 10 对'
           '（+0x224..+0x248 逐对 jle 跳过/else dec）→[esi+0x7c]==0→FUN_6f573780→槽柄清）。')
SUM.append('E. FUN_6f582330 体级＝装载体（722B/255 条·ret 8·thiscall(arg1=待载单位,arg2)）：'
           '早退面（arg1=0 返 0；FUN_6f583230!=0→FUN_6f57e480(this,1)==0 返 0/否则 FUN_6f5897c0 后返 0）；'
           '主路径＝入口快照 [ebp-8]=sete([+0x74]==0)→十槽扫第一个空/不可解析槽→vt+0x32c(arg1)'
           '（五货运＝空桩 0x4c6500 钩·R109 在档）→活旗=~死亡位（[arg1+0x5c]>>8&1 取反）→'
           "FUN_6f61bd50（6B 常量 getter·同裸 ret 形）＝'Bmil'→FUN_6f46f440(arg1,'Bmil')→非零 "
           'FUN_6f471160→活∧[arg1+0x5c]&0x100→abort 返 0→槽柄对经 FUN_6f037350 TRef 门＋'
           "'lga+' Agile tag 对合自 [rec+0x14/0x18] 写入（否则 {-1,-1}）→arg2 分派三体→"
           'FUN_6f4718c0/FUN_6f635580/FUN_6f64e750→FUN_6f46fbf0(arg1,1) 尺寸 add [esi+0x74]'
           '（0x6f5824f8·R109 已记）→单例走查（[0x6fbe4238]→word+0x28→FUN_6f1c3330→[·+0x34]→'
           'FUN_6f272c50/FUN_6f272610→arg1 vt+0x84→==1 臂 FUN_6f66e700/FUN_6f26ff80/FUN_6f2735e0/'
           'FUN_6f3599f0）→vt+0x318/FUN_6f46f180(arg1,1,1,0,0)/FUN_6f6715a0/FUN_6f65d220/vt+0x330→'
           '[esi+0x20]&0x400 门（置位跳过 FUN_6f40a0a0）。')
SUM.append('F. 两转移门对偶定谳＝占用 UI 恰在载货计数非零区间绑定：显桩门（FUN_6f582330 0x6f5823c7..0x6f5823d5）'
           '＝「入带时空（[ebp-8]!=0）∧装载后非零（[esi+0x74]!=0）」→FUN_6f588f70（绑定）；'
           '隐桩门（FUN_6f57dac0 公共尾段 0x6f57dea4..0x6f57deb2）＝「入带时非空（[ebp-0x14]==0）∧'
           '卸后归零」→FUN_6f5873c0（解绑）；两入口快照同为 sete([esi+0x74]==0) 前置（0x6f57db05..0x6f57db0d／'
           '0x6f582385..0x6f582394）。隐桩 caller①（FUN_6f56feb0 0x6f570160 门＝arg2==0 链后置 [edi+0x74]==0）'
           '与隐桩 caller② 门同语义（增补九 B 对合）。')
SUM.append('G. 勘误裁定（R109 增补十 勘误候选①②·字节复核成立·登记不翻原文）：①FUN_6f5899f0＝slot16'
           '（vt+0x40·五表 +0x3c 全=FUN_6f582020／+0x40 全=FUN_6f5899f0）；②FUN_6f57dac0＝slot195'
           '（vt+0x30c·五表全同；slot194 基体 0x6f4bea70 返 0／DevourCargo·MeatCargo 覆写返 1）。'
           '对照 CargoDrop 不在五货运共享网络（+0x308=0x6f589260 订单 id getter·R110 在档）。')
SUM.append('H. R106 措辞张力观察（勘误候选登记归其窗）：增补九 A「FUN_6f570480 九计数紧缩'
           '（+0x224..+0x248 其余八计数…）」——区间 +0x224..+0x248 自身跨 10 dword；本窗在 FUN_6f57dac0 '
           '分支B 字节实见 10 对紧缩链；FUN_6f570480 本体面归其窗复核。')
SUM.append('')
SUM.append('== OPEN（不在本刀·移交后续窗）==')
SUM.append('I. FUN_6f570190（FUN_6f57dac0 分支A 每载卸放体·本窗转录 256B 头段）全形与业务名；'
           '合作体业务名批（call 形态已在档·语义归能力域窗）：FUN_6f585f20/FUN_6f583230/FUN_6f57e480/'
           'FUN_6f5897c0/FUN_6f590fd0/FUN_6f3e4860/FUN_6f676600/FUN_6f64e750/FUN_6f40a0a0/FUN_6f46e570/'
           'FUN_6f573780/FUN_6f635580/FUN_6f667900/FUN_6f67b290/FUN_6f65c480/FUN_6f46ffc0/FUN_6f5dc610/'
           'FUN_6f471160/FUN_6f4718c0/FUN_6f662cc0/FUN_6f6568b0/FUN_6f656750/FUN_6f66e700/FUN_6f26ff80/'
           'FUN_6f3599f0/FUN_6f65d220/FUN_6f6715a0/FUN_6f46f180。')
SUM.append("J. 'Achd'（0x41636864·FUN_6f53b570）/'Bmil'（0x426d696c·FUN_6f61bd50）两键业务名"
           '（能力数据域；e0169 R417 伴随键族 0x42xxxxxx 批量业务名沿留在先——Bmil 常量体本窗已钉，'
           '0x6fbe7exx 串址面仍归 e0169 沿留）；arg1 记录 +0xc 承载来源（事件对象布局·运行期他机）；'
           'CargoDrop slot195 0x6f5637a0／slot15 0x6f581f60／slot16 0x6f40a4c0 业务面（Adro 域窗）；'
           'FUN_6f582020（slot15 流装载体·776B·R109 在档）细面。')
SUM.append('K. R110 沿留①③④（FUN_6f6c5a20 宿主巨体／[Q+0x4c] bit12／FUN_6f031ce0 第二 caller 语境）'
           '与 R109 沿留③⑤（g1 两旗运行期／vt+0xb8→FUN_6f03b720 惯用对细面）原样接转（本窗不取）。')
SUM.append('')
SUM.append('== 附录：站级钉值全文（按体分组；结论所依赖的可核摘录）==')
for _lbl, _rows in PIN_GROUPS:
    SUM.append('## ' + _lbl)
    for _row in _rows:
        SUM.append('   ' + _row)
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
