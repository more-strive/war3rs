#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx5b_ev.py — RENDER-MTX5-EV 续棒刀零桥探针（worldrender 台账 w44 第 129 轮）。

任务面＝第 128 轮（本窗前刀）沿留③（e0302 域件·静态可闭第一件）：
  ③ FUN_6f785be0 业务名与 0x6f774a1e/0x6f774bd1 宿主体名（0x6f77 宿主域·按需）。
沿留①②＝运行期面（他机）·④＝容器域窗·⑤＝相机/附件带基址他读者通道（按需·在档读者
谱核转登记非负结论维持）＝不在本刀。

关键定谳（登记面 docs/evidence/e0302.md 增补节·事实 56–58）：
  - 宿主一定谳＝FUN_6f774930（106 条 [0x6f774930,0x6f774a5f)·SEH 0x6f934b38·cookie
    0x6fb6a774·ret 8）＝动画对象装载编排体一：(ECX=全局管理对象·EDX=edi 动画对象·
    栈 arg1/arg2)——edx 零门（test edi,edi→xor eax,eax ret 8）＋arg1 bit2 门
    （test bl,4→esi 4/1）＋装配骨架 {call 0x6f7852b0(push [ecx+0xc78]/[ecx+0x3ac])·
    call 0x6f775c00(push esi·push [esi+0x21f8])}＋绑定链 {0x6f774ed0→0x6f776010→
    0x6f774e40}→成功臂 call 0x6f785be0(ecx=edi·edx=ebx)→esi=1｜失败臂 edi→vt 槽1
    虚调＋esi=0｜释放信封 {push 0·push -2·push 0x6fb7b868·call 0x6f1205ce}。
  - 宿主二定谳＝FUN_6f774a60（146 条 [0x6f774a60,0x6f774c12)·SEH 0x6f934b68·ret 8）
    ＝装载编排体二（同构变体）：arg1&8 门→or dword [edi+0x54],0x10（写动画对象 0x54
    旗 bit4）＋两带清 {0x6f776ee0([edi+0x64])·0x6f776e80([edi+0x70])·memset 0x6f7716ba
    ([edi+0x70]·0·[edi+0x74]<<2)}＋[ebx+0x3a4]→[edi+0xe4] 搬运＋五资源装配
    {0x6f7852b0/0x6f775040([ebx+0x4544])/0x6f775c00([ebx+0x21f8])/0x6f785480
    ([ebx+0x1b58])/0x6f776790([ebx+0xdc0])}＋同一绑定链→成功臂 call 0x6f785be0
    （站 0x6f774bd1）→esi=1｜同一失败臂/释放信封。
  - 调度体定谳＝FUN_6f774c20（97 条 [0x6f774c20,0x6f774d40)·ret 4·无 SEH 帧〔cookie
    栈存 [ebp-4]·尾 call 0x6f771125 校验〕）＝动画对象获取调度体：(ECX=esi 全局管理
    对象·EDX=ebx 位旗·栈 arg1)——call 0x6f775c90 四出参查询＋[esi+大域] 八偏移谱
    {0x2614/0x5460/0x3264/0x30e0/0x33dc/0x42d4/0x4c14/0x55ec/0x4628} 参数块装配＋
    call 0x6f776660 检验→双路：命中路 call 0x6f7855c0（站 0x6f774cdc·恰 1 caller＝
    R126「工厂区段」宿主首次入谱）→call 0x6f774a60（站 0x6f774ceb）；miss 路
    call 0x6f785920（站 0x6f774cfc＝R126 唯一 caller 复钉）→call 0x6f774930
    （站 0x6f774d0b）→成功尾 call 0x6f04f1c0(edx=0x6fa5cf20＝CAnim 类型标签检验)→
    eax 非零返 edi·零→edi vt 槽1 销毁臂。
  - 业务语境定谳：FUN_6f785be0＝动画对象装载终检体（仅挂两编排体成功臂·[esi+0xb8]
    四旗置位＝装载完整性检查汇总）；FUN_6f774930/FUN_6f774a60＝动画对象装载编排体对
    （共享骨架 {0x6f7852b0 带拷贝→资源装配→绑定链 0x6f774ed0/0x6f776010/0x6f774e40→
    0x6f785be0 终检}·失败臂同形 edi vt 槽1）；FUN_6f774c20＝获取调度体（缓存命中→
    克隆路径/miss→实例工厂→编排装配→CAnim 标签校验）。族链＝调度体→{编排一|编排二}
    →终检体。0x6f774cfc∉FUN_6f774930/FUN_6f774a60（R126 实例工厂 caller 宿主＝
    FUN_6f774c20 不变·两编排体负断言）。
  - caller 谱：FUN_6f774930 E8 恰 1 站 {0x6f774d0b}／FUN_6f774a60 E8 恰 1 站
    {0x6f774ceb}·两体 imm32 三节零；FUN_6f7855c0 E8 恰 1 站 {0x6f774cdc}·
    FUN_6f785920 E8 恰 1 站 {0x6f774cfc}（R126 复钉）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/E9/imm32 三通道引用扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx5b_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx5b-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx5-ev/（recon6–8 侦察脚本）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx5b-ev.txt')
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
check('dll_sha256', hashlib.sha256(DATA).hexdigest() == DLL_SHA,
      hashlib.sha256(DATA).hexdigest())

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


def u32(va):
    return struct.unpack_from('<I', rd(va, 4))[0]


def sec_of(va):
    for _name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + vsize:
            return _name
    return '?'


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = False


def disasm(entry, nbytes=16384):
    off = va2off(entry)
    code = DATA[off:off + nbytes]
    ins = []
    for i in MD.disasm(code, entry):
        ins.append((i.address, i.size, i.mnemonic, i.op_str, i.bytes.hex()))
        if i.mnemonic == 'ret':
            nxt = code[i.address - entry + i.size:i.address - entry + i.size + 3]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
    return ins


def expect_extent(entry, end, n, name):
    ins = disasm(entry)
    ok = len(ins) == n and entry + sum(i[1] for i in ins) == end
    check(name, ok, 'ins=%d end=0x%x (want n=%d end=0x%x)' % (len(ins), entry + sum(i[1] for i in ins), n, end))
    return ins


def expect_bytes(ins, addr, hexstr, name):
    row = [i for i in ins if i[0] == addr]
    ok = len(row) == 1 and row[0][4] == hexstr
    check(name, ok, row[0][4] if row else 'addr 0x%x not decoded' % addr)
    return row


def expect_ins(ins, addr, text, name):
    row = [i for i in ins if i[0] == addr]
    ok = len(row) == 1 and '%s %s' % (row[0][2], row[0][3]) == text
    check(name, ok, row[0][2] + ' ' + row[0][3] if row else 'addr 0x%x not decoded' % addr)


def expect_call(ins, addr, target, name):
    row = [i for i in ins if i[0] == addr]
    ok = len(row) == 1 and row[0][2] == 'call' and row[0][3] == '0x%x' % target
    check(name, ok, row[0][2] + ' ' + row[0][3] if row else 'addr 0x%x not decoded' % addr)


TEXT_VA, TEXT_VSIZE, TEXT_RAW, TEXT_RS = SECS[0][1], SECS[0][2], SECS[0][3], SECS[0][4]
TEXT = DATA[TEXT_RAW:TEXT_RAW + min(TEXT_VSIZE, TEXT_RS)]
RDATA_VA, RDATA_VSIZE, RDATA_RAW, RDATA_RS = SECS[1][1], SECS[1][2], SECS[1][3], SECS[1][4]
RDATA = DATA[RDATA_RAW:RDATA_RAW + min(RDATA_VSIZE, RDATA_RS)]
DSEC_VA, DSEC_VSIZE, DSEC_RAW, DSEC_RS = SECS[2][1], SECS[2][2], SECS[2][3], SECS[2][4]
DSEC = DATA[DSEC_RAW:DSEC_RAW + min(DSEC_VSIZE, DSEC_RS)]


def scan_rel32(target):
    hits = []
    for op in (b'\xe8', b'\xe9'):
        i = 0
        while True:
            j = TEXT.find(op, i)
            if j < 0 or j + 5 > len(TEXT):
                break
            rel = struct.unpack_from('<i', TEXT, j + 1)[0]
            frm = TEXT_VA + j
            if frm + 5 + rel == target:
                hits.append((chr(op[0]), frm))
            i = j + 1
    return hits


def scan_imm32(target):
    out = []
    pat = struct.pack('<I', target)
    for buf, sva in ((TEXT, TEXT_VA), (RDATA, RDATA_VA), (DSEC, DSEC_VA)):
        j = buf.find(pat)
        while j >= 0:
            out.append(sva + j)
            j = buf.find(pat, j + 1)
    return out


# ---------- S1 复钉＋宿主边界 ----------
SUM.append('RENDER-MTX5-EV 续棒 render-mtx5b-ev.txt（worldrender 台账 w44 第 129 轮·e0302 域件）')
SUM.append('S1 FUN_6f785be0 caller 复钉＋两宿主边界（沿留③宿主体名定谳）')
cb = scan_rel32(0x6f785be0)
check('S1_785be0caller恰2复钉', sorted(a for k, a in cb) == [0x6f774a1e, 0x6f774bd1]
      and scan_imm32(0x6f785be0) == [], '%s imm=%s' % (cb, scan_imm32(0x6f785be0)))
ins = expect_extent(0x6f774930, 0x6f774a5f, 106, 'S1_930extent106')
expect_ins(ins, 0x6f774935, 'push 0x6f934b38', 'S1_930_SEH')
expect_ins(ins, 0x6f774947, 'mov eax, dword ptr [0x6fb6a774]', 'S1_930_cookie')
ins = expect_extent(0x6f774a60, 0x6f774c12, 146, 'S1_a60extent146')
expect_ins(ins, 0x6f774a65, 'push 0x6f934b68', 'S1_a60_SEH')
check('S1_cfc负断言', not (0x6f774930 <= 0x6f774cfc < 0x6f774a5f)
      and not (0x6f774a60 <= 0x6f774cfc < 0x6f774c12), '0x6f774cfc 宿主＝FUN_6f774c20 不在两编排体')

# ---------- S2 FUN_6f774930 全形站级 ----------
SUM.append('')
SUM.append('S2 FUN_6f774930＝动画对象装载编排体一（106 条·SEH·ret 8）')
ins = disasm(0x6f774930)
expect_ins(ins, 0x6f774930, 'push ebp', 'S2_head0')
expect_ins(ins, 0x6f774958, 'mov edi, edx', 'S2_edx入edi')
expect_ins(ins, 0x6f77495d, 'test edi, edi', 'S2_edx零门')
expect_ins(ins, 0x6f774974, 'ret 8', 'S2_零退ret8')
expect_ins(ins, 0x6f774982, 'test bl, 4', 'S2_arg1bit2门')
expect_ins(ins, 0x6f77498d, 'cmovne esi, eax', 'S2_esi旗4/1')
expect_ins(ins, 0x6f774990, 'lea eax, [ecx + 0xc78]', 'S2_全局域0xc78')
expect_ins(ins, 0x6f774997, 'lea eax, [ecx + 0x3ac]', 'S2_全局域0x3ac')
expect_call(ins, 0x6f7749a0, 0x6f7852b0, 'S2_带拷贝7852b0')
expect_call(ins, 0x6f7749b5, 0x6f775c00, 'S2_装配775c00')
expect_call(ins, 0x6f7749e8, 0x6f774ed0, 'S2_绑定链1_774ed0')
expect_call(ins, 0x6f7749fd, 0x6f776010, 'S2_绑定链2_776010')
expect_call(ins, 0x6f774a11, 0x6f774e40, 'S2_绑定链3_774e40')
expect_call(ins, 0x6f774a1e, 0x6f785be0, 'S2_成功臂终检785be0')
expect_ins(ins, 0x6f774a23, 'mov esi, 1', 'S2_成功esi=1')
expect_ins(ins, 0x6f774a2e, 'call dword ptr [eax + 4]', 'S2_失败臂vt槽1')
expect_ins(ins, 0x6f774a31, 'xor esi, esi', 'S2_失败esi=0')
expect_ins(ins, 0x6f774a3e, 'push 0x6fb7b868', 'S2_释放标签')
expect_call(ins, 0x6f774a44, 0x6f1205ce, 'S2_释放1205ce')
calls930 = [(i[0], i[3]) for i in ins if i[2] == 'call' and i[3].startswith('0x')]
check('S2_930call谱恰7', len(calls930) == 7 and sorted(int(t, 16) for _, t in calls930)
      == sorted([0x6f7852b0, 0x6f775c00, 0x6f774ed0, 0x6f776010, 0x6f774e40, 0x6f785be0, 0x6f1205ce]),
      '%s' % (calls930,))

# ---------- S3 FUN_6f774a60 全形站级 ----------
SUM.append('')
SUM.append('S3 FUN_6f774a60＝动画对象装载编排体二（146 条·同构变体·arg1&8 门写 0x54 旗 bit4）')
ins = disasm(0x6f774a60)
expect_ins(ins, 0x6f774a88, 'mov edi, edx', 'S3_edx入edi')
expect_ins(ins, 0x6f774a8c, 'test edi, edi', 'S3_edx零门')
expect_ins(ins, 0x6f774a94, 'test byte ptr [ebp + 8], 8', 'S3_arg1bit3门')
expect_ins(ins, 0x6f774a9d, 'or dword ptr [edi + 0x54], 0x10', 'S3_写0x54旗bit4')
expect_ins(ins, 0x6f774aa1, 'lea ecx, [edi + 0x64]', 'S3_带1域0x64')
expect_call(ins, 0x6f774aa4, 0x6f776ee0, 'S3_带清776ee0')
expect_call(ins, 0x6f774aaf, 0x6f776e80, 'S3_带清776e80')
expect_call(ins, 0x6f774ac0, 0x6f7716ba, 'S3_memset7716ba')
expect_ins(ins, 0x6f774ac8, 'mov eax, dword ptr [ebx + 0x3a4]', 'S3_全局域0x3a4')
expect_ins(ins, 0x6f774adc, 'mov dword ptr [edi + 0xe4], eax', 'S3_搬运动画对象0xe4')
expect_ins(ins, 0x6f774aed, 'lea eax, [ebx + 0xc78]', 'S3_域0xc78')
expect_call(ins, 0x6f774afd, 0x6f7852b0, 'S3_带拷贝7852b0')
expect_ins(ins, 0x6f774b05, 'lea eax, [ebx + 0x4544]', 'S3_域0x4544')
expect_call(ins, 0x6f774b0f, 0x6f775040, 'S3_装配775040')
expect_ins(ins, 0x6f774b17, 'lea eax, [ebx + 0x21f8]', 'S3_域0x21f8')
expect_call(ins, 0x6f774b21, 0x6f775c00, 'S3_装配775c00')
expect_ins(ins, 0x6f774b29, 'lea eax, [ebx + 0x1b58]', 'S3_域0x1b58')
expect_call(ins, 0x6f774b33, 0x6f785480, 'S3_装配785480')
expect_ins(ins, 0x6f774b3c, 'lea eax, [ebx + 0xdc0]', 'S3_域0xdc0')
expect_call(ins, 0x6f774b47, 0x6f776790, 'S3_装配776790')
expect_call(ins, 0x6f774b9c, 0x6f774ed0, 'S3_绑定链1_774ed0')
expect_call(ins, 0x6f774bb0, 0x6f776010, 'S3_绑定链2_776010')
expect_call(ins, 0x6f774bc4, 0x6f774e40, 'S3_绑定链3_774e40')
expect_call(ins, 0x6f774bd1, 0x6f785be0, 'S3_成功臂终检785be0')
expect_ins(ins, 0x6f774be1, 'call dword ptr [eax + 4]', 'S3_失败臂vt槽1')
expect_ins(ins, 0x6f774bf1, 'push 0x6fb7b868', 'S3_释放标签')
expect_call(ins, 0x6f774bf7, 0x6f1205ce, 'S3_释放1205ce')
callsa60 = [(i[0], i[3]) for i in ins if i[2] == 'call' and i[3].startswith('0x')]
check('S3_a60call谱恰13', len(callsa60) == 13, '%d' % len(callsa60))

# ---------- S4 FUN_6f774c20 调度体 ----------
SUM.append('')
SUM.append('S4 FUN_6f774c20＝动画对象获取调度体（97 条·ret 4·命中克隆路/miss 实例工厂路）')
ins = expect_extent(0x6f774c20, 0x6f774d40, 97, 'S4_c20extent97')
expect_ins(ins, 0x6f774c26, 'mov eax, dword ptr [0x6fb6a774]', 'S4_cookie')
expect_call(ins, 0x6f774c48, 0x6f775c90, 'S4_查询775c90')
expect_ins(ins, 0x6f774c4d, 'mov ecx, dword ptr [esi + 0x2614]', 'S4_域0x2614')
expect_ins(ins, 0x6f774c58, 'add ecx, dword ptr [esi + 0x5460]', 'S4_域0x5460')
expect_ins(ins, 0x6f774c5e, 'mov eax, dword ptr [esi + 0x3264]', 'S4_域0x3264')
expect_ins(ins, 0x6f774c67, 'test bl, 2', 'S4_arg1bit1门')
expect_ins(ins, 0x6f774c70, 'mov eax, dword ptr [esi + 0x30e0]', 'S4_域0x30e0')
expect_ins(ins, 0x6f774c7f, 'mov eax, dword ptr [esi + 0x33dc]', 'S4_域0x33dc')
expect_ins(ins, 0x6f774c88, 'mov eax, dword ptr [esi + 0x42d4]', 'S4_域0x42d4')
expect_ins(ins, 0x6f774c91, 'mov eax, dword ptr [esi + 0x4c14]', 'S4_域0x4c14')
expect_ins(ins, 0x6f774c9a, 'mov eax, dword ptr [esi + 0x55ec]', 'S4_域0x55ec')
expect_ins(ins, 0x6f774ca4, 'mov eax, dword ptr [esi + 0x4628]', 'S4_域0x4628')
expect_call(ins, 0x6f774cba, 0x6f776660, 'S4_检验776660')
expect_ins(ins, 0x6f774cca, 'mov edx, dword ptr [esi + 0x21fc]', 'S4_域0x21fc')
expect_call(ins, 0x6f774cdc, 0x6f7855c0, 'S4_命中路克隆区段7855c0')
expect_call(ins, 0x6f774ceb, 0x6f774a60, 'S4_命中路编排二')
expect_call(ins, 0x6f774cfc, 0x6f785920, 'S4_miss路实例工厂785920_R126复钉')
expect_call(ins, 0x6f774d0b, 0x6f774930, 'S4_miss路编排一')
expect_ins(ins, 0x6f774d14, 'mov edx, 0x6fa5cf20', 'S4_CAnim标签')
expect_call(ins, 0x6f774d1b, 0x6f04f1c0, 'S4_类型标签校验')
expect_ins(ins, 0x6f774d28, 'call dword ptr [eax + 4]', 'S4_销毁臂vt槽1')
expect_call(ins, 0x6f774d35, 0x6f771125, 'S4_cookie校验')
expect_ins(ins, 0x6f774d3d, 'ret 4', 'S4_ret4')

# ---------- S5 caller 谱 ----------
SUM.append('')
SUM.append('S5 caller 谱（编排体各恰 1·工厂两体恰 1 复钉）')
c930 = scan_rel32(0x6f774930)
check('S5_930caller恰1', [a for k, a in c930] == [0x6f774d0b] and scan_imm32(0x6f774930) == [],
      '%s imm=%s' % (c930, scan_imm32(0x6f774930)))
ca60 = scan_rel32(0x6f774a60)
check('S5_a60caller恰1', [a for k, a in ca60] == [0x6f774ceb] and scan_imm32(0x6f774a60) == [],
      '%s imm=%s' % (ca60, scan_imm32(0x6f774a60)))
c55c0 = scan_rel32(0x6f7855c0)
check('S5_7855c0caller恰1', [a for k, a in c55c0] == [0x6f774cdc],
      '%s' % (c55c0,))
c5920 = scan_rel32(0x6f785920)
check('S5_785920caller恰1_R126复钉', [a for k, a in c5920] == [0x6f774cfc],
      '%s' % (c5920,))

SUM.append('')
SUM.append('PASS %d/%d' % (len(PASS), len(PASS) + len(FAILS)))
text = '\n'.join(SUM) + '\n'
digest = hashlib.sha256(text.encode('utf-8')).hexdigest()

if '--write' in sys.argv:
    os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
    with open(SUMMARY, 'w', encoding='utf-8', newline='\n') as f:
        f.write(text)
    print('WROTE %s' % SUMMARY)
elif '--check' in sys.argv:
    with open(SUMMARY, 'r', encoding='utf-8', newline='') as f:
        cur = f.read()
    d2 = hashlib.sha256(cur.encode('utf-8')).hexdigest()
    check('summary_hash', d2 == digest, 'cur %s want %s' % (d2, digest))
else:
    print(text)

print('PASS %d/%d' % (len(PASS), len(PASS) + len(FAILS)))
for f_ in FAILS:
    print('FAIL: %s' % f_)
print('summary sha256 %s' % digest)
sys.exit(0 if not FAILS else 1)
