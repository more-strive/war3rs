#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx6_ev.py — RENDER-MTX6-EV 窗零桥探针（worldrender 台账 w44 第 130 轮）。

任务面＝第 129 轮（前身 RENDER-MTX5-EV 续棒刀）沿留现读顺延（e0302 域件）：
  ④ 绑定链三体 {FUN_6f774ed0/FUN_6f776010/FUN_6f774e40} 体级（空洞·本刀主体）＋
  ③ FUN_6f774c20 八域偏移谱业务名（查库 join e0326 既档表＋byte 对合·零重证）＋
  ⑤ FUN_6f7855c0 全形核转（查库 join：e0303 L285/L445 工厂面＋R119 双产物＋
     e0302-sampler-emu 0x80 变体＝装配语义面在档已闭·本刀顺带登记勘误候选一件）。

关键定谳（登记面 docs/evidence/e0302.md 增补节·事实 59–63）：
  - 事实 59 九槽业务名 byte 对合＝FUN_6f774c20 {test bl,1@0x6f774c53→je→add ecx,
    [esi+0x5460]@0x6f774c58}＝e0326「BONE=2614（旗 bit0 加 5460）」逐字坐实；
    {test bl,2@0x6f774c67→je→xor eax,eax@0x6f774c6c}＝e0326「LITE=30e0（旗 bit1
    清时）」逐字坐实。九槽业务名（e0326 增补三 join）：0x2614=BONE/0x3264=HELP/
    0x30e0=LITE/0x33dc=ATCH/0x42d4=PREM/0x4c14=PRE2/0x55ec=RIBB/0x4628=EVTS/
    0x5460=BONE 附加域（bit0 门加算）。宿主对象正名＝模型文档 doc（e0326 分类器
    同域 0x2508＋0x6f775c90 第一参 e0303 L445）。
  - 事实 60 FUN_6f774ed0＝恒等映射数组构建/扩容体（109 条 [0x6f774ed0,0x6f774fe2)·
    ret 8）：(ecx=doc·edx=arg0 位旗·栈 arg1=&数组对象{+0 容量/+4 大小/+8 基/+0xc 步长}·
    arg2 未消费)——边界门 {cmp edi,[esi+4]／cmp edi,[esi] jbe}→扩容臂 {0x6f060210／
    0x6f060920·e0164 既档原语}→[esi+4]=edi→恒等填充循环→arg0 bit0 门（清时执行
    0x5460 段映射：[doc+0x5460] 计数/[doc+0x5464] 数组/[数组+0x50] 偏移→-1 占位段
    ＋递增回填段）→arg0 bit1 门（置位时执行 0x30e0 LITE 段映射：同型·但递增回填
    仅写当前值==-1 的槽＝不覆盖既有映射）。
  - 事实 61 FUN_6f776010＝动画源九段绑定遍历体（252 条 [0x6f776010,0x6f77630a)·
    ret 0x10）：(ecx=动画对象〔绑定器 this·保存恢复〕·edx 未消费·栈 arg1=doc·
    arg2=位旗·arg3=&数组·arg4=位旗)——序言步长门 {test byte [ebp+0xc],4→cmovne
    ebx,1/4}→九段遍历 {BONE[+0x2614]→0x6f7753f0｜0x5460 段（arg2 bit1 置位时·
    步 0xc0）→0x6f7754a0｜LITE[+0x30e0]（arg2 bit1 清时·步 0x178）→0x6f7755c0｜
    HELP[+0x3264]（步 0xa4）→0x6f775570｜ATCH[+0x33dc]→0x6f775310｜PREM[+0x42d4]
    （步 0x268）→0x6f775850｜PRE2[+0x4c14]（步 0x210＝e0326 装载记录步对合）→
    0x6f7756f0｜RIBB[+0x55ec]（步 0x168）→0x6f775990｜EVTS[+0x4628]（步 0xbc）→
    0x6f775500}——任一绑定器返 0→失败臂 xor eax,eax ret 0x10；全过→mov eax,1。
  - 事实 62 FUN_6f774e40＝绑定应用体（59 条 [0x6f774e40,0x6f774ecd)·ret 8）：
    (ecx=this=动画对象+0x44 绑定目标·edx=doc·栈 arg1=&数组对象·arg2=错误 sink)——
    遍历 [doc+0x2508]（HELP+BONE 总计数·e0326 分类器同域）×索引数组基 [arg1+8]：
    槽值==-1 跳过；否则 [doc+0x250c][i] 记录→[记录+0x54] 映射（==-1 保持）→
    [数组基+映射*4]→call 0x6f777080(this, 值)；返 0→失败臂＝错误 sink vt 槽3
    虚调（fmt 串 0x6fa5ceec='Object "%s" is parented '·level 3·5 栈参 20B）返 0；
    全过→mov eax,1。
  - 事实 63 编排体对绑定链三站全同构＝编排体一 {0x6f7749e8→0x6f7749fd→0x6f774a11}
    （R129 事实56 站址复钉＋实参形增量）＋编排体二 {0x6f774b9c→0x6f774bb0→
    0x6f774bc4}（R129「同一绑定链」未录站址·本刀补录）——两编排体 [ebp-0x10]=
    [动画对象+0x44]（一 0x6f77497f/98a·二 0x6f774ad7/aea＝绑定目标域同读）＋
    栈上索引数组对象四域清零形（一 &[ebp-0x24]·二 &[ebp-0x20]）＋三站实参形
    {0x6f774ed0(arg0=编排体 arg1 位旗·arg1=&数组·arg2=arg2 冗余)→0x6f776010
    (栈{doc,位旗,&数组,arg2}·edx=[动画对象+0x44])→0x6f774e40(this=[动画对象+0x44]·
    edx=doc)}。
  - caller 谱与归属闭：绑定链三体 E8 各恰 2 站＝编排体对专属（E9 全零）；绑定器族
    九体 E8 各恰 1 站全∈FUN_6f776010；FUN_6f777080 E8 恰 1 站∈FUN_6f774e40；
    0x6f7855c0 caller 复钉恰 1 {0x6f774cdc}。
  - e0303 勘误候选（登记不翻原文·归属 e0303 域窗）：L285「工厂实参 2＝总层数、
    实参 3＝KMTA 层数」vs L445「实参 2＝KMTA 层数、实参 3＝含 KMTF 旗≠0 ? 总层数 :
    0」两口径矛盾——byte 事实＝实参2=[ebp-0x38]（0x6f775c90 栈出参1）·实参3=
    KMTF 门（edx=[ebp-0x30]≠0）后 [ebp-0x34] 或 0；[-0x38]/[-0x34] 的业务名
    （总层数/KMTA 层数）归 0x6f775c90 出参体级＝沿留。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/E9/imm32 三通道引用
扫描）；不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、
零 REA job。

运行：python -I evidence/parsers/probe_render_mtx6_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx6-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx6-ev/（recon1–10 侦察脚本）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx6-ev.txt')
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


SUM.append('RENDER-MTX6-EV render-mtx6-ev.txt（worldrender 台账 w44 第 130 轮·e0302 域件）')
SUM.append('S1 FUN_6f774ed0＝恒等映射数组构建/扩容体（沿留④体一）')

ins = expect_extent(0x6f774ed0, 0x6f774fe2, 109, 'S1_extent109')
expect_ins(ins, 0x6f774ed0, 'push ebp', 'S1_序言')
expect_ins(ins, 0x6f774ed3, 'sub esp, 8', 'S1_sub8')
expect_ins(ins, 0x6f774ed8, 'mov esi, dword ptr [ebp + 8]', 'S1_esi=arg1数组对象')
expect_ins(ins, 0x6f774edb, 'mov dword ptr [ebp - 4], edx', 'S1_arg0位旗栈存')
expect_ins(ins, 0x6f774ede, 'mov edx, ecx', 'S1_edx=ecx=doc')
expect_ins(ins, 0x6f774ee4, 'mov edi, dword ptr [edx + 0x2508]', 'S1_doc+0x2508目标总计数')
expect_ins(ins, 0x6f774eea, 'cmp edi, dword ptr [esi + 4]', 'S1_边界门1对大小')
expect_ins(ins, 0x6f774eef, 'cmp edi, dword ptr [esi]', 'S1_边界门2对容量')
expect_ins(ins, 0x6f774ef3, 'mov ebx, dword ptr [esi + 0xc]', 'S1_步长域')
expect_call(ins, 0x6f774efd, 0x6f060210, 'S1_扩容原语1_步长零臂')
expect_ins(ins, 0x6f774f08, 'div ebx', 'S1_div对齐计算')
expect_call(ins, 0x6f774f19, 0x6f060920, 'S1_扩容原语2_对齐扩容')
expect_ins(ins, 0x6f774f23, 'mov dword ptr [esi + 4], edi', 'S1_新大小落定')
expect_ins(ins, 0x6f774f33, 'mov dword ptr [eax + ecx*4], ecx', 'S1_恒等填充循环体')
expect_ins(ins, 0x6f774f3b, 'test byte ptr [ebp - 4], 1', 'S1_arg0bit0门')
expect_ins(ins, 0x6f774f3f, 'jne 0x6f774f83', 'S1_bit0置位跳过0x5460段')
expect_ins(ins, 0x6f774f41, 'mov ebx, dword ptr [edx + 0x5460]', 'S1_0x5460计数')
expect_ins(ins, 0x6f774f4b, 'mov eax, dword ptr [edx + 0x5464]', 'S1_0x5464数组基')
expect_ins(ins, 0x6f774f51, 'mov edx, dword ptr [eax + 0x50]', 'S1_数组+0x50偏移')
expect_ins(ins, 0x6f774f63, 'mov dword ptr [eax + edx*4], 0xffffffff', 'S1_0x5460段-1占位')
expect_ins(ins, 0x6f774f7a, 'mov dword ptr [eax + ecx*4], edx', 'S1_0x5460段递增回填')
expect_ins(ins, 0x6f774f83, 'test byte ptr [ebp - 4], 2', 'S1_arg0bit1门')
expect_ins(ins, 0x6f774f87, 'je 0x6f774fd9', 'S1_bit1清跳过0x30e0段')
expect_ins(ins, 0x6f774f8c, 'mov ebx, dword ptr [eax + 0x30e0]', 'S1_0x30e0LITE计数')
expect_ins(ins, 0x6f774f96, 'mov eax, dword ptr [eax + 0x30e4]', 'S1_0x30e4数组基')
expect_ins(ins, 0x6f774fca, 'cmp dword ptr [eax + ecx*4], -1', 'S1_LITE段不覆盖门')
expect_ins(ins, 0x6f774fd0, 'mov dword ptr [eax + ecx*4], edx', 'S1_LITE段条件回填')
expect_ins(ins, 0x6f774fdf, 'ret 8', 'S1_ret8')

SUM.append('')
SUM.append('S2 FUN_6f776010＝动画源九段绑定遍历体（沿留④体二·步长族）')

ins = expect_extent(0x6f776010, 0x6f77630a, 252, 'S2_extent252')
expect_ins(ins, 0x6f776016, 'test byte ptr [ebp + 0xc], 4', 'S2_序言步长门arg2bit2')
expect_ins(ins, 0x6f77602d, 'cmovne ebx, edi', 'S2_步长ebx=1/4')
expect_ins(ins, 0x6f776033, 'mov eax, dword ptr [esi + 0x2614]', 'S2_BONE计数')
expect_call(ins, 0x6f77604b, 0x6f7753f0, 'S2_BONE绑定器')
expect_ins(ins, 0x6f776064, 'test byte ptr [ebp + 0xc], 1', 'S2_0x5460段门arg2bit0')
expect_ins(ins, 0x6f776068, 'je 0x6f7760c5', 'S2_bit0清跳过0x5460段')
expect_ins(ins, 0x6f77606a, 'mov eax, dword ptr [esi + 0x5460]', 'S2_0x5460计数')
expect_ins(ins, 0x6f776090, 'mov eax, dword ptr [esi + 0x5464]', 'S2_0x5464数组基')
expect_call(ins, 0x6f77609f, 0x6f7754a0, 'S2_0x5460段绑定器')
expect_ins(ins, 0x6f7760af, 'add dword ptr [ebp + 8], 0xc0', 'S2_步0xc0')
expect_ins(ins, 0x6f7760c5, 'test byte ptr [ebp + 0xc], 2', 'S2_LITE段门arg2bit1')
expect_ins(ins, 0x6f7760cc, 'jne 0x6f776121', 'S2_bit1置位跳过LITE段')
expect_ins(ins, 0x6f7760ce, 'mov eax, dword ptr [esi + 0x30e0]', 'S2_LITE计数')
expect_ins(ins, 0x6f7760e7, 'mov eax, dword ptr [esi + 0x30e4]', 'S2_0x30e4数组基')
expect_call(ins, 0x6f7760fc, 0x6f7755c0, 'S2_LITE绑定器')
expect_ins(ins, 0x6f776110, 'add ecx, 0x178', 'S2_步0x178')
expect_ins(ins, 0x6f776121, 'mov eax, dword ptr [esi + 0x3264]', 'S2_HELP计数')
expect_ins(ins, 0x6f776140, 'mov eax, dword ptr [esi + 0x3268]', 'S2_0x3268数组基')
expect_call(ins, 0x6f776155, 0x6f775570, 'S2_HELP绑定器')
expect_ins(ins, 0x6f776169, 'add ecx, 0xa4', 'S2_步0xa4')
expect_ins(ins, 0x6f77617a, 'mov eax, dword ptr [esi + 0x33dc]', 'S2_ATCH计数')
expect_call(ins, 0x6f77619f, 0x6f775310, 'S2_ATCH绑定器')
expect_ins(ins, 0x6f7761b2, 'mov eax, dword ptr [esi + 0x42d4]', 'S2_PREM计数')
expect_ins(ins, 0x6f7761d0, 'mov eax, dword ptr [esi + 0x42d8]', 'S2_0x42d8数组基')
expect_call(ins, 0x6f7761e5, 0x6f775850, 'S2_PREM绑定器')
expect_ins(ins, 0x6f7761f9, 'add ecx, 0x268', 'S2_步0x268')
expect_ins(ins, 0x6f77620a, 'mov eax, dword ptr [esi + 0x4c14]', 'S2_PRE2计数')
expect_ins(ins, 0x6f776223, 'mov eax, dword ptr [esi + 0x4c18]', 'S2_0x4c18数组基')
expect_call(ins, 0x6f776238, 0x6f7756f0, 'S2_PRE2绑定器_e0326装载步0x210对合')
expect_ins(ins, 0x6f77624c, 'add ecx, 0x210', 'S2_步0x210')
expect_ins(ins, 0x6f77625d, 'mov eax, dword ptr [esi + 0x55ec]', 'S2_RIBB计数')
expect_ins(ins, 0x6f776276, 'mov eax, dword ptr [esi + 0x55f0]', 'S2_0x55f0数组基')
expect_call(ins, 0x6f77628b, 0x6f775990, 'S2_RIBB绑定器')
expect_ins(ins, 0x6f77629b, 'add ecx, 0x168', 'S2_步0x168')
expect_ins(ins, 0x6f7762ac, 'mov eax, dword ptr [esi + 0x4628]', 'S2_EVTS计数')
expect_ins(ins, 0x6f7762c0, 'mov eax, dword ptr [esi + 0x462c]', 'S2_0x462c数组基')
expect_call(ins, 0x6f7762d6, 0x6f775500, 'S2_EVTS绑定器')
expect_ins(ins, 0x6f7762e3, 'add ecx, 0xbc', 'S2_步0xbc')
expect_ins(ins, 0x6f7762f3, 'mov eax, 1', 'S2_成功臂')
expect_ins(ins, 0x6f7762fc, 'ret 0x10', 'S2_ret0x10成功')
expect_ins(ins, 0x6f776301, 'xor eax, eax', 'S2_失败臂')
expect_ins(ins, 0x6f776307, 'ret 0x10', 'S2_ret0x10失败')

SUM.append('')
SUM.append('S3 FUN_6f774e40＝绑定应用体（沿留④体三·失败臂错误报告）')

ins = expect_extent(0x6f774e40, 0x6f774ecd, 59, 'S3_extent59')
expect_ins(ins, 0x6f774e43, 'push ecx', 'S3_序言push ecx')
expect_ins(ins, 0x6f774e45, 'mov ebx, edx', 'S3_ebx=edx=doc')
expect_ins(ins, 0x6f774e47, 'mov dword ptr [ebp - 4], ecx', 'S3_this=[动画对象+0x44]栈存')
expect_ins(ins, 0x6f774e4e, 'mov edi, dword ptr [ebx + 0x2508]', 'S3_doc+0x2508总计数')
expect_ins(ins, 0x6f774e60, 'mov ecx, dword ptr [eax + 8]', 'S3_索引数组基')
expect_ins(ins, 0x6f774e63, 'mov edx, dword ptr [ecx + esi*4]', 'S3_槽值读')
expect_ins(ins, 0x6f774e66, 'cmp edx, -1', 'S3_-1跳过门')
expect_ins(ins, 0x6f774e6b, 'mov eax, dword ptr [ebx + 0x250c]', 'S3_doc+0x250c记录数组')
expect_ins(ins, 0x6f774e74, 'mov eax, dword ptr [eax + 0x54]', 'S3_记录+0x54映射域')
expect_ins(ins, 0x6f774e7c, 'mov eax, dword ptr [ecx + eax*4]', 'S3_二次索引')
expect_call(ins, 0x6f774e83, 0x6f777080, 'S3_绑定调用体')
expect_ins(ins, 0x6f774e96, 'mov eax, 1', 'S3_成功臂')
expect_ins(ins, 0x6f774e9f, 'ret 8', 'S3_ret8成功')
expect_ins(ins, 0x6f774ea2, 'mov eax, dword ptr [ebx + 0x250c]', 'S3_失败臂记录数组')
expect_ins(ins, 0x6f774eb0, 'push dword ptr [eax + 0x54]', 'S3_失败臂映射值实参')
expect_ins(ins, 0x6f774eb4, 'push 0x6fa5ceec', 'S3_失败臂fmt串')
expect_ins(ins, 0x6f774eb9, 'push 3', 'S3_失败臂level3')
expect_ins(ins, 0x6f774ebc, 'call dword ptr [edx + 0xc]', 'S3_错误sink vt槽3虚调')
expect_ins(ins, 0x6f774ebf, 'add esp, 0x14', 'S3_5栈参20B清理')
expect_ins(ins, 0x6f774ec2, 'xor eax, eax', 'S3_失败返0')
expect_ins(ins, 0x6f774eca, 'ret 8', 'S3_ret8失败')

SUM.append('')
SUM.append('S4 编排体一绑定链三站实参形（R129 事实56 站址复钉＋增量）')

ins = expect_extent(0x6f774930, 0x6f774a5f, 106, 'S4_编排体一extent106复钉')
expect_ins(ins, 0x6f77497f, 'mov edx, dword ptr [edi + 0x44]', 'S4_[动画对象+0x44]装载')
expect_ins(ins, 0x6f77498a, 'mov dword ptr [ebp - 0x10], edx', 'S4_[ebp-0x10]绑定目标')
expect_ins(ins, 0x6f7749ba, 'mov dword ptr [ebp - 0x24], 0', 'S4_栈数组cap清零')
expect_ins(ins, 0x6f7749c1, 'mov dword ptr [ebp - 0x20], 0', 'S4_栈数组size清零')
expect_ins(ins, 0x6f7749c8, 'mov dword ptr [ebp - 0x1c], 0', 'S4_栈数组base清零')
expect_ins(ins, 0x6f7749cf, 'mov dword ptr [ebp - 0x18], 0', 'S4_栈数组step清零')
expect_ins(ins, 0x6f7749d6, 'push dword ptr [ebp + 0xc]', 'S4_站1_arg2先push')
expect_ins(ins, 0x6f7749e3, 'push eax', 'S4_站1_&[ebp-0x24]后push')
expect_ins(ins, 0x6f7749e4, 'mov edx, ebx', 'S4_站1_arg0=ebx=arg1位旗')
expect_ins(ins, 0x6f7749e6, 'mov ecx, esi', 'S4_站1_ecx=doc')
expect_call(ins, 0x6f7749e8, 0x6f774ed0, 'S4_站1_6f774ed0复钉')
expect_ins(ins, 0x6f7749f3, 'mov ecx, edi', 'S4_站2_ecx=动画对象')
expect_ins(ins, 0x6f7749f5, 'push eax', 'S4_站2_&数组')
expect_ins(ins, 0x6f7749f6, 'push ebx', 'S4_站2_arg1位旗（覆盖前）')
expect_ins(ins, 0x6f7749f7, 'mov ebx, dword ptr [ebp - 0x10]', 'S4_站2_ebx←[ebp-0x10]')
expect_ins(ins, 0x6f7749fa, 'mov edx, ebx', 'S4_站2_edx=[动画对象+0x44]')
expect_ins(ins, 0x6f7749fc, 'push esi', 'S4_站2_doc顶栈')
expect_call(ins, 0x6f7749fd, 0x6f776010, 'S4_站2_6f776010复钉')
expect_ins(ins, 0x6f774a02, 'test eax, eax', 'S4_站2失败门')
expect_ins(ins, 0x6f774a06, 'push dword ptr [ebp + 0xc]', 'S4_站3_arg2先push')
expect_ins(ins, 0x6f774a0e, 'push eax', 'S4_站3_&数组')
expect_ins(ins, 0x6f774a0c, 'mov edx, esi', 'S4_站3_edx=doc')
expect_ins(ins, 0x6f774a0f, 'mov ecx, ebx', 'S4_站3_ecx=[动画对象+0x44]')
expect_call(ins, 0x6f774a11, 0x6f774e40, 'S4_站3_6f774e40复钉')

SUM.append('')
SUM.append('S5 编排体二绑定链三站（R129「同一绑定链」站址补录·0x6f774b9c/bb0/bc4）')

ins = expect_extent(0x6f774a60, 0x6f774c12, 146, 'S5_编排体二extent146复钉')
expect_ins(ins, 0x6f774a8a, 'mov ebx, ecx', 'S5_ebx=doc')
expect_ins(ins, 0x6f774ad7, 'mov ecx, dword ptr [edi + 0x44]', 'S5_[动画对象+0x44]装载')
expect_ins(ins, 0x6f774aea, 'mov dword ptr [ebp - 0x10], ecx', 'S5_[ebp-0x10]绑定目标')
expect_ins(ins, 0x6f774b6d, 'mov dword ptr [ebp - 0x20], 0', 'S5_栈数组cap清零')
expect_ins(ins, 0x6f774b74, 'mov dword ptr [ebp - 0x1c], 0', 'S5_栈数组size清零')
expect_ins(ins, 0x6f774b7b, 'mov dword ptr [ebp - 0x18], 0', 'S5_栈数组base清零')
expect_ins(ins, 0x6f774b82, 'mov dword ptr [ebp - 0x14], 0', 'S5_栈数组step清零')
expect_ins(ins, 0x6f774b89, 'push dword ptr [ebp + 0xc]', 'S5_站1_arg2先push')
expect_ins(ins, 0x6f774b8c, 'mov edx, dword ptr [ebp + 8]', 'S5_站1_arg0=arg1位旗')
expect_ins(ins, 0x6f774b8f, 'lea eax, [ebp - 0x20]', 'S5_站1_&[ebp-0x20]')
expect_ins(ins, 0x6f774b93, 'mov ecx, ebx', 'S5_站1_ecx=doc')
expect_call(ins, 0x6f774b9c, 0x6f774ed0, 'S5_站1_6f774ed0')
expect_ins(ins, 0x6f774ba1, 'push dword ptr [ebp + 0xc]', 'S5_站2_arg2先push')
expect_ins(ins, 0x6f774ba7, 'mov edx, esi', 'S5_站2_edx=[动画对象+0x44]')
expect_ins(ins, 0x6f774baa, 'push dword ptr [ebp + 8]', 'S5_站2_arg1位旗')
expect_ins(ins, 0x6f774bad, 'mov ecx, edi', 'S5_站2_ecx=动画对象')
expect_ins(ins, 0x6f774baf, 'push ebx', 'S5_站2_doc顶栈')
expect_call(ins, 0x6f774bb0, 0x6f776010, 'S5_站2_6f776010')
expect_ins(ins, 0x6f774bb5, 'test eax, eax', 'S5_站2失败门')
expect_ins(ins, 0x6f774bbf, 'mov edx, ebx', 'S5_站3_edx=doc')
expect_ins(ins, 0x6f774bc2, 'mov ecx, esi', 'S5_站3_ecx=[动画对象+0x44]')
expect_call(ins, 0x6f774bc4, 0x6f774e40, 'S5_站3_6f774e40')
expect_ins(ins, 0x6f774bc9, 'test eax, eax', 'S5_站3失败门')

SUM.append('')
SUM.append('S6 FUN_6f774c20 九槽装配门 byte 对合（沿留③闭账·e0326 join）')

ins = expect_extent(0x6f774c20, 0x6f774d40, 97, 'S6_c20extent97复钉')
expect_ins(ins, 0x6f774c4d, 'mov ecx, dword ptr [esi + 0x2614]', 'S6_BONE槽基值')
expect_ins(ins, 0x6f774c53, 'test bl, 1', 'S6_bit0门')
expect_ins(ins, 0x6f774c56, 'je 0x6f774c5e', 'S6_bit0清跳过加算')
expect_ins(ins, 0x6f774c58, 'add ecx, dword ptr [esi + 0x5460]', 'S6_旗bit0加5460_e0326坐实')
expect_ins(ins, 0x6f774c5e, 'mov eax, dword ptr [esi + 0x3264]', 'S6_HELP槽')
expect_ins(ins, 0x6f774c67, 'test bl, 2', 'S6_bit1门')
expect_ins(ins, 0x6f774c6a, 'je 0x6f774c70', 'S6_bit1清读LITE')
expect_ins(ins, 0x6f774c6c, 'xor eax, eax', 'S6_bit1置位LITE槽=0_e0326坐实')
expect_ins(ins, 0x6f774c70, 'mov eax, dword ptr [esi + 0x30e0]', 'S6_LITE槽')
expect_ins(ins, 0x6f774c7f, 'mov eax, dword ptr [esi + 0x33dc]', 'S6_ATCH槽')
expect_ins(ins, 0x6f774c88, 'mov eax, dword ptr [esi + 0x42d4]', 'S6_PREM槽')
expect_ins(ins, 0x6f774c91, 'mov eax, dword ptr [esi + 0x4c14]', 'S6_PRE2槽')
expect_ins(ins, 0x6f774c9a, 'mov eax, dword ptr [esi + 0x55ec]', 'S6_RIBB槽')
expect_ins(ins, 0x6f774ca4, 'mov eax, dword ptr [esi + 0x4628]', 'S6_EVTS槽')
expect_ins(ins, 0x6f774caa, 'mov dword ptr [ebp - 0x1c], ecx', 'S6_BONE槽落位[-0x1c]')
expect_ins(ins, 0x6f774cb0, 'mov dword ptr [ebp - 0xc], eax', 'S6_EVTS槽落位[-0xc]')
expect_ins(ins, 0x6f774cb3, 'mov dword ptr [ebp - 8], 0', 'S6_尾槽[-8]=0')
expect_ins(ins, 0x6f774cbf, 'lea ecx, [ebp - 0x28]', 'S6_九槽基[-0x28]')
expect_call(ins, 0x6f774cba, 0x6f776660, 'S6_检验体复钉')

SUM.append('')
SUM.append('S7 caller 谱与归属闭（三体各恰 2＝编排体对专属·绑定器族九体各恰 1）')

c_ed0 = scan_rel32(0x6f774ed0)
check('S7_6f774ed0caller恰2', sorted(a for _, a in c_ed0) == [0x6f7749e8, 0x6f774b9c],
      '%s' % (c_ed0,))
c_6010 = scan_rel32(0x6f776010)
check('S7_6f776010caller恰2', sorted(a for _, a in c_6010) == [0x6f7749fd, 0x6f774bb0],
      '%s' % (c_6010,))
c_e40 = scan_rel32(0x6f774e40)
check('S7_6f774e40caller恰2', sorted(a for _, a in c_e40) == [0x6f774a11, 0x6f774bc4],
      '%s' % (c_e40,))
BINDERS = [
    (0x6f7753f0, 0x6f77604b, 'BONE'), (0x6f7754a0, 0x6f77609f, '0x5460段'),
    (0x6f7755c0, 0x6f7760fc, 'LITE'), (0x6f775570, 0x6f776155, 'HELP'),
    (0x6f775310, 0x6f77619f, 'ATCH'), (0x6f775850, 0x6f7761e5, 'PREM'),
    (0x6f7756f0, 0x6f776238, 'PRE2'), (0x6f775990, 0x6f77628b, 'RIBB'),
    (0x6f775500, 0x6f7762d6, 'EVTS'),
]
for tgt, site, nm in BINDERS:
    hits = scan_rel32(tgt)
    check('S7_绑定器%s恰1' % nm, [a for _, a in hits] == [site],
          '%s' % (hits,))
c_7080 = scan_rel32(0x6f777080)
check('S7_6f777080caller恰1', [a for _, a in c_7080] == [0x6f774e83],
      '%s' % (c_7080,))
c_55c0 = scan_rel32(0x6f7855c0)
check('S7_7855c0caller复钉恰1', [a for _, a in c_55c0] == [0x6f774cdc],
      '%s' % (c_55c0,))

SUM.append('')
SUM.append('S8 标签串字节与边界真身（fmt 串＝错误消息·HANIM 复钉·体末 cc）')

b = rd(0x6fa5ceec, 52)
check('S8_fmt串字节', b == b'Object "%s" is parented to invalid object index %d\n' + b'\x00', b[:16].hex())
b = rd(0x6fa5cf20, 19)
check('S8_HANIM复钉', b[:5] == b'HANIM' and b[5] == 0 and b[6] == 0, b.hex())
check('S8_MdlAnim源文件名串', rd(0x6fa5cf28, 12) == b'MdlAnim.cpp\x00', rd(0x6fa5cf28, 12).hex())
tail = rd(0x6f774fe2, 6)
check('S1_体末cc', tail == b'\xcc' * 6, tail.hex())
tail = rd(0x6f77630a, 6)
check('S2_体末cc', tail == b'\xcc' * 6, tail.hex())
tail = rd(0x6f774ecd, 6)
check('S3_体末cc', tail[:3] == b'\xcc' * 3 and tail[3:6] == b'\x55\x8b\xec', tail.hex())
check('S3_邻接下一函数=6f774ed0', rd(0x6f774ed0, 3) == b'\x55\x8b\xec', rd(0x6f774ed0, 3).hex())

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
