#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx4_ev.py — RENDER-MTX4-EV render 线取证窗零桥探针（worldrender 台账 w44 第 126 轮）。

任务面＝第 123 轮沿留③④（e0302 域件·接棒 RENDER-MTX3-EV）：
  ③ slot1 子对象 vt 0x6f96476c「全 16 槽函数族」与 +0xc0 运行期间接写方（寄存器间接深链·按需）。
  ④ FUN_6f7841e0/FUN_6f785920 拷贝编排两体与 0x6f7884xx/0x6f7889xx dtor 侧对称四体（按需）。

关键定谳（登记面 docs/evidence/e0302.md 增补节）：
  - vt 0x6f96476c 布局定谳＝TManaged<C3Vector>（NTempest）vt·函数槽界 4（[0x6f96476c,0x6f96477c)）
    ＋COL 前缀 0x6f964768=0x6fa742c4 系（COL 0x6fa7427c·pTD='.?AV?$TManaged@VC3Vector@NTempest@@@@'）；
    「全 16 槽」预估不成立——0x6f96477c 起＝TManaged<C33Matrix> vt（COL 0x6fa742c8·4 函数·slot4
    uber+0xec 矩阵子对象），0x6f964790 起＝TManaged<CImVector> COL（slot5·0x6f964794 vt）。
    勘误候选＝第 119 轮「slot1 vt 前 6 槽 {…,0x6fa742c8,0x6f181bd0}」跨两类型并读
    （0x6fa742c8＝次 vt COL·0x6f181bd0＝TManaged<C33Matrix> f0·非 slot1 槽）。
  - TManaged<X> 模板四虚函数语义全图（两类型 8 体全转录）：
    f0 Detach（[esi]=vt 0x6f964634 降级＋链摘除 {+4,+8}＋arg&1 门＋0x6f950b70 标签释放）；
    f1 Notify+commit（快照压栈→call [esi+0x10] cbfn(ecx=[esi+0x14],edx=快照,栈=arg1)→
       call [eax+0xc]=f3 提交→and byte [esi+0xd],0xfb）；
    f2 Notify 不提交版（无 call [eax+0xc]）；f3 SetIfChanged（ucomiss 逐分量→不等→
       拷贝 [edx]→快照→or byte [ecx+0xd],8 脏旗）。
  - 快照区写方真身＝f3 族（勘误候选＝第 119 轮「slot1 vt 族抽查 0」检测漏 movq/movdqu 形；
    「+0x108 恒单位阵·覆写方字节级不存在」被 0x6f184c30 三站 movdqu/mov 推翻＝覆写通道
    字节级存在·语义 SetIfChanged·运行期是否触发归他机）：
    向量版 0x6f184ce0 两站 {0x6f184d16 movq [ecx+0x1c], 0x6f184d22 mov [ecx+0x24]}；
    矩阵版 0x6f184c30 三站 {0x6f184cc0 movdqu [ecx+0x1c], 0x6f184cca movdqu [ecx+0x2c],
    0x6f184cd6 mov [ecx+0x3c]}。
    域映射＝slot1 子对象(uber+0xa4)+0x1c＝uber+0xc0；slot4(uber+0xec)+0x1c＝uber+0x108。
  - FUN_6f7841e0＝拷贝体 FUN_6f784350 thiscall 薄包装（10 条·call 0x6f784350·返 esi(this)）
    ＝E8/E9＋imm32 双通道零引用；FUN_6f784350 拷贝体两 E8 caller 宿主＝FUN_6f7841e0（站
    0x6f7841e9）与 FUN_6f785b30 克隆工厂（站 0x6f785b67）＝第 119 轮「0x6f785b67∈FUN_6f785920」
    归属勘误候选成立（FUN_6f785920 端点 0x6f785b2f＜0x6f785b67）。
  - FUN_6f785920＝实例工厂 188 条 [0x6f785920,0x6f785b2f)：双池 0x6fbee600/0x6fbee628 分配
    （0x6f04d150·vt 0x6fa5d0b8/0x6fa5cf20）＋数据段 ctor FUN_6f781300＋九带计数求和（[ebx]
    九 dword）＋[edi+0x28] esi×4 带＋索引表 [i]=i 循环＋FUN_6f788b20 双容器拷贝＋FUN_6f780f50
    （CAnim ctor·vt 0x6fa5d018·+0x48=1.0f）；0x6f7781c0（CAnim::Reset）∉ callees＝在档第 28 行
    L28 语义段「+FUN_6f7781c0」归属精化＝Reset 调用站在克隆工厂 FUN_6f785b30。
  - 「dtor 侧对称四体」预估勘正＝带容器 {+0 基/+4 计数} resize/assign 封装两族 26 体：
    封装族 13 体（0x6f788410 44 条＋0x6f788480..0x6f7886d0 12 体 21-23 条＝旧基释放＋esi×4
    重分配＋FUN_6f771a66 填充；分配器序列与拷贝体九带段 12 分配器全对称）＋薄壳族 13 体
    （0x6f788920..0x6f788aa0 各 13 条＝call 单分配器＋mov [edi+4],esi）；enc410 E8 caller 恰 2
    站 {0x6f783f0e∈FUN_6f783f00(12 条), 0x6f78436a∈FUN_6f784350}；enc480/thin920/thin_a60
    零引用（E8/E9＋imm32 双通道）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/E9/imm32 三通道引用扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx4_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx4-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx4-ev/（留盘不入仓）。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx4-ev.txt')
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
        ins.append((i.address, i.size, i.mnemonic, i.op_str))
        if i.mnemonic == 'ret':
            nxt = code[i.address - entry + i.size:i.address - entry + i.size + 3]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
    return ins


TEXT_VA, TEXT_VSIZE, TEXT_RAW, TEXT_RS = SECS[0][1], SECS[0][2], SECS[0][3], SECS[0][4]
TEXT = DATA[TEXT_RAW:TEXT_RAW + min(TEXT_VSIZE, TEXT_RS)]
RDATA_VA, RDATA_VSIZE, RDATA_RAW, RDATA_RS = SECS[1][1], SECS[1][2], SECS[1][3], SECS[1][4]
RDATA = DATA[RDATA_RAW:RDATA_RAW + min(RDATA_VSIZE, RDATA_RS)]
DSEC_VA, DSEC_VSIZE, DSEC_RAW, DSEC_RS = SECS[2][1], SECS[2][2], SECS[2][3], SECS[2][4]
DSEC = DATA[DSEC_RAW:DSEC_RAW + min(DSEC_VSIZE, DSEC_RS)]


def scan_rel32(target):
    """全 .text E8 call / E9 jmp rel32 站普查。"""
    hits = []
    for op, sec, sva in ((b'\xe8', TEXT, TEXT_VA), (b'\xe9', TEXT, TEXT_VA)):
        i = 0
        while True:
            j = sec.find(op, i)
            if j < 0:
                break
            if j + 5 <= len(sec):
                rel = struct.unpack_from('<i', sec, j + 1)[0]
                src = sva + j
                if src + 5 + rel == target:
                    hits.append((op[0], src))
            i = j + 1
    return hits


def scan_imm32(target):
    """text/rdata/data 三节 imm32 dword 引用普查（虚表槽/mov reg,imm32/函数指针面）。"""
    pat = struct.pack('<I', target)
    hits = []
    for sec, sva, lab in ((TEXT, TEXT_VA, 'text'), (RDATA, RDATA_VA, 'rdata'),
                          (DSEC, DSEC_VA, 'data')):
        i = 0
        while True:
            j = sec.find(pat, i)
            if j < 0:
                break
            hits.append((lab, sva + j))
            i = j + 1
    return hits


def expect_extent(entry, end, nins, tag):
    ins = disasm(entry)
    got_end = ins[-1][0] + ins[-1][1]
    check(tag, got_end == end and len(ins) == nins,
          'want[%s %d] got[0x%x %d]' % (hex(end), nins, got_end, len(ins)))
    return ins


def expect_ins(ins, addr, mn_ops, tag):
    d = {a: (m, o) for a, s, m, o in ins}
    got = d.get(addr)
    mn, ops = mn_ops.split(' ', 1) if ' ' in mn_ops else (mn_ops, '')
    ok = got is not None and got[0] == mn and got[1].replace(' ', '') == ops.replace(' ', '')
    check(tag, ok, 'want[%s %s] got[%s]' % (
        mn, ops, ('%s %s' % got) if got else 'missing@0x%x' % addr))


def td_name(ptd):
    o = va2off(ptd)
    name = DATA[o + 8:o + 8 + 128]
    z = name.find(b'\x00')
    return name[:z].decode('ascii', 'replace')


def col_read(col, tag, want_td):
    b = rd(col, 20)
    sig, off, cdoff, ptd, pcd = struct.unpack('<IIIII', b)
    name = td_name(ptd)
    check(tag, sig == 0 and name == want_td,
          'sig=%d name=%r' % (sig, name))
    return name


SUM.append('S1 vt 0x6f96476c 邻域布局定谳（任务③·勘误候选证据面）')
check('S1_col1_ptr', struct.unpack_from('<I', rd(0x6f964768, 4), 0)[0] == 0x6fa7427c,
      hex(struct.unpack_from('<I', rd(0x6f964768, 4), 0)[0]))
check('S1_col2_ptr', struct.unpack_from('<I', rd(0x6f96477c, 4), 0)[0] == 0x6fa742c8,
      hex(struct.unpack_from('<I', rd(0x6f96477c, 4), 0)[0]))
check('S1_col3_ptr', struct.unpack_from('<I', rd(0x6f964790, 4), 0)[0] == 0x6fa74230,
      hex(struct.unpack_from('<I', rd(0x6f964790, 4), 0)[0]))
TD_VEC = '.?AV?$TManaged@VC3Vector@NTempest@@@@'
TD_MTX = '.?AV?$TManaged@VC33Matrix@NTempest@@@@'
TD_IMV = '.?AV?$TManaged@VCImVector@NTempest@@@@'
col_read(0x6fa7427c, 'S1_col1_td', TD_VEC)
col_read(0x6fa742c8, 'S1_col2_td', TD_MTX)
col_read(0x6fa74230, 'S1_col3_td', TD_IMV)
SLOTS = [(0x6f96476c, 0x6f181c30), (0x6f964770, 0x6f187510), (0x6f964774, 0x6f1876e0),
         (0x6f964778, 0x6f184ce0), (0x6f96477c, 0x6fa742c8), (0x6f964780, 0x6f181bd0),
         (0x6f964784, 0x6f1874b0), (0x6f964788, 0x6f187690), (0x6f96478c, 0x6f184c30)]
for va, want in SLOTS:
    got = struct.unpack_from('<I', rd(va, 4), 0)[0]
    check('S1_slot_0x%x' % va, got == want and sec_of(want) == ('.text' if want != 0x6fa742c8 else '.rdata'),
          'got 0x%x sec=%s' % (got, sec_of(want)))
check('S1_slot1_vt界4函数', all(sec_of(v) == '.text' for _, v in SLOTS[:4])
      and sec_of(SLOTS[4][1]) == '.rdata' and all(sec_of(v) == '.text' for _, v in SLOTS[5:]),
      '布局={vec4函数, COL2, mtx4函数}')
SUM.append('  vt 0x6f96476c＝TManaged<C3Vector>（COL 0x6fa7427c）函数槽界 4；'
           '0x6f96477c 起＝TManaged<C33Matrix> vt（COL 0x6fa742c8·slot4 uber+0xec）；'
           '0x6f964790＝TManaged<CImVector> COL（slot5）')
SUM.append('  勘误候选＝第 119 轮「slot1 前 6 槽 {…,0x6fa742c8,0x6f181bd0}」跨两类型并读'
           '（0x6fa742c8＝次 vt COL·0x6f181bd0＝C33Matrix f0）')

SUM.append('')
SUM.append('S2 TManaged 两族 8 函数体级（任务③·全转录钉值）')
FNS = [
    (0x6f181c30, 0x6f181c8d, 35, 'vec-f0'),
    (0x6f187510, 0x6f18755b, 30, 'vec-f1'),
    (0x6f1876e0, 0x6f187720, 25, 'vec-f2'),
    (0x6f184ce0, 0x6f184d29, 25, 'vec-f3'),
    (0x6f181bd0, 0x6f181c2d, 35, 'mtx-f0'),
    (0x6f1874b0, 0x6f187505, 32, 'mtx-f1'),
    (0x6f187690, 0x6f1876da, 27, 'mtx-f2'),
    (0x6f184c30, 0x6f184cdd, 57, 'mtx-f3'),
]
for entry, end, nins, lab in FNS:
    ins = expect_extent(entry, end, nins, 'S2_extent_%s' % lab)
    d = {a: (s, m, o) for a, s, m, o in ins}
    uc = [a for a, (s, m, o) in d.items() if m == 'ucomiss']
    if 'f3' in lab:
        check('S2_f3_ucomiss_%s' % lab, len(uc) == (3 if lab == 'vec-f3' else 9), len(uc))
        ob = [a for a, (s, m, o) in d.items() if m == 'or' and o == 'byte ptr [ecx + 0xd], 8']
        check('S2_f3脏旗_%s' % lab, len(ob) == 1, ob)
    else:
        check('S2_f3_ucomiss_%s_无' % lab, len(uc) == 0, len(uc))
for entry, sta in ((0x6f181c30, 0x6f181c37), (0x6f181bd0, 0x6f181bd7)):
    ins = disasm(entry)
    expect_ins(ins, sta, 'mov dword ptr [esi], 0x6f964634', 'S2_f0降级vt_0x%x' % entry)
    gate = [a for a, s, m, o in ins if m == 'test' and o == 'byte ptr [ebp + 8], 1']
    rel = [a for a, s, m, o in ins if m == 'call' and o == '0x6f1205ce']
    tagp = [a for a, s, m, o in ins if m == 'push' and o == '0x6f950b70']
    check('S2_f0三件_0x%x' % entry, len(gate) == 1 and len(rel) == 1 and len(tagp) == 1,
          'gate=%d rel=%d tag=%d' % (len(gate), len(rel), len(tagp)))
for entry, cb, commit, clr in ((0x6f187510, 0x6f187542, 0x6f18754c, 0x6f18754f),
                               (0x6f1874b0, 0x6f1874ec, 0x6f1874f6, 0x6f1874f9)):
    ins = disasm(entry)
    expect_ins(ins, cb, 'call edi', 'S2_f1回调_0x%x' % entry)
    expect_ins(ins, commit, 'call dword ptr [eax + 0xc]', 'S2_f1提交_0x%x' % entry)
    expect_ins(ins, clr, 'and byte ptr [esi + 0xd], 0xfb', 'S2_f1门清_0x%x' % entry)
for entry, cb, clr in ((0x6f1876e0, 0x6f187712, 0x6f187714), (0x6f187690, 0x6f1876cc, 0x6f1876ce)):
    ins = disasm(entry)
    expect_ins(ins, cb, 'call edi', 'S2_f2回调_0x%x' % entry)
    expect_ins(ins, clr, 'and byte ptr [esi + 0xd], 0xfb', 'S2_f2门清_0x%x' % entry)
    noc = [a for a, s, m, o in ins if m == 'call' and '[eax + 0xc]' in o]
    check('S2_f2无提交_0x%x' % entry, len(noc) == 0, noc)
SUM.append('  f0 Detach（[esi]=0x6f964634 降级＋链摘除＋arg&1 门＋0x6f950b70 释放）｜'
           'f1 Notify+commit（call edi＋call [eax+0xc]＋and 0xfb）｜'
           'f2 Notify 无提交｜f3 SetIfChanged（ucomiss 3/9 分量＋or 8 脏旗）')

SUM.append('')
SUM.append('S3 快照区写方真身＝f3 族（+0xc0/+0x108 运行期写方通道定谳·勘误候选证据面）')
ins = disasm(0x6f184ce0)
expect_ins(ins, 0x6f184d12, 'movq xmm0, qword ptr [edx]', 'S3_vec载入')
expect_ins(ins, 0x6f184d16, 'movq qword ptr [ecx + 0x1c], xmm0', 'S3_vec快照写站1')
expect_ins(ins, 0x6f184d1b, 'mov eax, dword ptr [edx + 8]', 'S3_vec载入2')
expect_ins(ins, 0x6f184d22, 'mov dword ptr [ecx + 0x24], eax', 'S3_vec快照写站2')
ins = disasm(0x6f184c30)
expect_ins(ins, 0x6f184cbc, 'movdqu xmm0, xmmword ptr [edx]', 'S3_mtx载入')
expect_ins(ins, 0x6f184cc0, 'movdqu xmmword ptr [ecx + 0x1c], xmm0', 'S3_mtx快照写站1')
expect_ins(ins, 0x6f184cc5, 'movdqu xmm0, xmmword ptr [edx + 0x10]', 'S3_mtx载入2')
expect_ins(ins, 0x6f184cca, 'movdqu xmmword ptr [ecx + 0x2c], xmm0', 'S3_mtx快照写站2')
expect_ins(ins, 0x6f184ccf, 'mov eax, dword ptr [edx + 0x20]', 'S3_mtx载入3')
expect_ins(ins, 0x6f184cd6, 'mov dword ptr [ecx + 0x3c], eax', 'S3_mtx快照写站3')
check('S3_vt提交槽_vec', struct.unpack_from('<I', rd(0x6f96476c + 0xc, 4), 0)[0] == 0x6f184ce0,
      hex(struct.unpack_from('<I', rd(0x6f96476c + 0xc, 4), 0)[0]))
check('S3_vt提交槽_mtx', struct.unpack_from('<I', rd(0x6f964780 + 0xc, 4), 0)[0] == 0x6f184c30,
      hex(struct.unpack_from('<I', rd(0x6f964780 + 0xc, 4), 0)[0]))
check('S3_域映射', 0xa4 + 0x1c == 0xc0 and 0xec + 0x1c == 0x108, 'slot1+0x1c=uber+0xc0·slot4+0x1c=uber+0x108')
SUM.append('  向量版两站 {0x6f184d16 movq [ecx+0x1c], 0x6f184d22 mov [ecx+0x24]}｜'
           '矩阵版三站 {0x6f184cc0 movdqu [ecx+0x1c], 0x6f184cca movdqu [ecx+0x2c], '
           '0x6f184cd6 mov [ecx+0x3c]}')
SUM.append('  勘误候选＝第 119 轮「slot1 vt 族抽查 0」漏 movq/movdqu 形；'
           '「+0x108 恒单位阵·覆写方字节级不存在」被三站推翻＝通道存在（SetIfChanged·运行期触发归他机）')

SUM.append('')
SUM.append('S4 FUN_6f7841e0＝拷贝体 thiscall 薄包装（任务④）')
ins = expect_extent(0x6f7841e0, 0x6f7841f5, 10, 'S4_extent')
expect_ins(ins, 0x6f7841e4, 'push dword ptr [ebp + 8]', 'S4_压参')
expect_ins(ins, 0x6f7841e7, 'mov esi, ecx', 'S4_this载入')
expect_ins(ins, 0x6f7841e9, 'call 0x6f784350', 'S4_调拷贝体')
expect_ins(ins, 0x6f7841ee, 'mov eax, esi', 'S4_返this')
c = scan_rel32(0x6f7841e0)
w = scan_imm32(0x6f7841e0)
check('S4_零引用双通道', len(c) == 0 and len(w) == 0, 'E8/E9=%s imm32=%s' % (c, w))
c350 = scan_rel32(0x6f784350)
check('S4_拷贝体caller恰2', sorted(a for k, a in c350) == [0x6f7841e9, 0x6f785b67],
      [(k, hex(a)) for k, a in c350])
SUM.append('  10 条 (ECX=dst,栈=src)→call FUN_6f784350→返 esi(this)；'
           '本机零引用（E8/E9＋imm32 双通道）')

SUM.append('')
SUM.append('S5 FUN_6f785920＝实例工厂 188 条全形（任务④·勘误候选配套）')
ins = expect_extent(0x6f785920, 0x6f785b2f, 188, 'S5_extent')
expect_ins(ins, 0x6f785936, 'mov ecx, 0x6fbee600', 'S5_池1')
expect_ins(ins, 0x6f785a69, 'mov ecx, 0x6fbee628', 'S5_池2')
expect_ins(ins, 0x6f785a58, 'mov dword ptr [eax + ecx*4], ecx', 'S5_索引表[i]=i')
expect_ins(ins, 0x6f785a4e, 'mov dword ptr [edi + 0x14], esi', 'S5_计数写')
expect_ins(ins, 0x6f785a8f, 'mov dword ptr [ebx], 0x6fa5d0c8', 'S5_子对象vt')
d = {a: (s, m, o) for a, s, m, o in ins}
calls = [o for a, (s, m, o) in d.items() if m == 'call']
want_calls = sorted(set(o for o in calls))
WANT = ['0x6f04d150', '0x6f04f1c0', '0x6f060920', '0x6f1205ce', '0x6f120628',
        '0x6f7716ba', '0x6f780f50', '0x6f781300', '0x6f786b30',
        '0x6f786d40', '0x6f787680', '0x6f787770', '0x6f787d00', '0x6f788b20']
for wv in WANT:
    check('S5_callee_%s' % wv, wv in want_calls, 'not in %s' % want_calls)
check('S5_reset不在callees', '0x6f7781c0' not in want_calls, want_calls)
SUM.append('  双池 0x6fbee600/0x6fbee628（0x6f04d150·vt 0x6fa5d0b8/0x6fa5cf20）＋'
           '数据段 ctor FUN_6f781300＋九带计数求和＋[edi+0x28] esi×4 带＋索引表 [i]=i＋'
           'FUN_6f788b20 双容器拷贝＋FUN_6f780f50（CAnim ctor·vt 0x6fa5d018）')
SUM.append('  0x6f7781c0（CAnim::Reset）∉ callees＝在档 L28 语义段归属精化＝Reset 调用站'
           '在克隆工厂 FUN_6f785b30（勘误候选配套）')

SUM.append('')
SUM.append('S6 站 0x6f785b67 宿主＝FUN_6f785b30 克隆工厂（第 119 轮归属勘误候选成立）')
ins = expect_extent(0x6f785b30, 0x6f785bdf, 64, 'S6_extent')
expect_ins(ins, 0x6f785b3e, 'test byte ptr [edi + 0x54], 0x80', 'S6_门')
expect_ins(ins, 0x6f785b61, 'mov dword ptr [esi], 0x6fa5d038', 'S6_vt')
expect_ins(ins, 0x6f785b67, 'call 0x6f784350', 'S6_调拷贝体')
d = {a: (s, m, o) for a, s, m, o in ins}
calls = sorted(set(o for a, (s, m, o) in d.items() if m == 'call'))
for wv in ['0x6f04d150', '0x6f04f1c0', '0x6f7811a0', '0x6f784260', '0x6f784350',
           '0x6f780f50', '0x6f788210', '0x6f788270', '0x6f7781c0']:
    check('S6_callee_%s' % wv, wv in calls, calls)
reset_sta = [a for a, (s, m, o) in d.items() if m == 'call' and o == '0x6f7781c0']
check('S6_reset站', len(reset_sta) == 1, [hex(x) for x in reset_sta])
check('S6_端点界', 0x6f785b2f < 0x6f785b67 < 0x6f785bdf, 'FUN_6f785920 端点 0x6f785b2f')
SUM.append('  64 条·门 test byte [edi+0x54],0x80＋vt 0x6fa5d038＋站 0x6f785b67 call 拷贝体＋'
           '0x6f7781c0（CAnim::Reset）站 0x%x' % reset_sta[0])
SUM.append('  勘误候选＝第 119 轮「0x6f785b67∈FUN_6f785920」归属勘误成立（端点 0x6f785b2f）')

SUM.append('')
SUM.append('S7 带容器 resize/assign 封装两族 26 体全图（任务④·「四体」预估勘正）')
ENC = [
    (0x6f788410, 0x6f78847c, 44, 'enc410', None),
    (0x6f788480, 0x6f7884b7, 23, 'enc480', '0x6f786f20'),
    (0x6f7884c0, 0x6f7884f1, 21, 'enc4c0', '0x6f7870f0'),
    (0x6f788500, 0x6f78852e, 21, 'enc500', '0x6f787270'),
    (0x6f788530, 0x6f78855e, 21, 'enc530', '0x6f7873f0'),
    (0x6f788560, 0x6f78858e, 21, 'enc560', '0x6f7875e0'),
    (0x6f788590, 0x6f7885c7, 23, 'enc590', '0x6f787770'),
    (0x6f7885d0, 0x6f7885fe, 21, 'enc5d0', '0x6f787820'),
    (0x6f788600, 0x6f78862e, 21, 'enc600', '0x6f7879b0'),
    (0x6f788630, 0x6f788667, 23, 'enc630', '0x6f787c20'),
    (0x6f788670, 0x6f78869e, 21, 'enc670', '0x6f787ee0'),
    (0x6f7886a0, 0x6f7886ce, 21, 'enc6a0', '0x6f788060'),
    (0x6f7886d0, 0x6f788701, 21, 'enc6d0', '0x6f7880f0'),
]
THIN = [
    (0x6f788920, 0x6f788939, 13, 'thin920', '0x6f786f20'),
    (0x6f788940, 0x6f788959, 13, 'thin940', '0x6f7870f0'),
    (0x6f788960, 0x6f788979, 13, 'thin960', '0x6f787270'),
    (0x6f788980, 0x6f788999, 13, 'thin980', '0x6f7873f0'),
    (0x6f7889a0, 0x6f7889b9, 13, 'thin9a0', '0x6f7875e0'),
    (0x6f7889c0, 0x6f7889d9, 13, 'thin9c0', '0x6f787770'),
    (0x6f7889e0, 0x6f7889f9, 13, 'thin9e0', '0x6f787820'),
    (0x6f788a00, 0x6f788a19, 13, 'thina00', '0x6f7879b0'),
    (0x6f788a20, 0x6f788a39, 13, 'thina20', '0x6f787c20'),
    (0x6f788a40, 0x6f788a59, 13, 'thina40', '0x6f787ee0'),
    (0x6f788a60, 0x6f788a79, 13, 'thina60', '0x6f787f70'),
    (0x6f788a80, 0x6f788a99, 13, 'thina80', '0x6f788060'),
    (0x6f788aa0, 0x6f788ab9, 13, 'thinaa0', '0x6f7880f0'),
]
for entry, end, nins, lab, alloc in ENC + THIN:
    ins = expect_extent(entry, end, nins, 'S7_extent_%s' % lab)
    d = {a: (s, m, o) for a, s, m, o in ins}
    if alloc is not None:
        cs = [a for a, (s, m, o) in d.items() if m == 'call' and o == alloc]
        check('S7_alloc_%s' % lab, len(cs) == 1, cs)
    else:
        cs = [o for a, (s, m, o) in d.items() if m == 'call']
        check('S7_enc410_calls', sorted(cs) == ['0x6f1205ce', '0x6f120628', '0x6f771a66'], cs)
ins = disasm(0x6f788920)
expect_ins(ins, 0x6f788930, 'mov dword ptr [edi + 4], esi', 'S7_thin样体设值')
ins = disasm(0x6f788410)
expect_ins(ins, 0x6f78844b, 'push 0x6fb7b868', 'S7_enc样体标签')
expect_ins(ins, 0x6f78846e, 'call 0x6f771a66', 'S7_enc样体填充')
c = scan_rel32(0x6f788410)
check('S7_enc410_caller恰2', sorted(a for k, a in c) == [0x6f783f0e, 0x6f78436a],
      [(k, hex(a)) for k, a in c])
ins = expect_extent(0x6f783f00, 0x6f783f1a, 12, 'S7_host3f00_extent')
expect_ins(ins, 0x6f783f0e, 'call 0x6f788410', 'S7_host3f00_调enc410')
for t, lab in ((0x6f788480, 'enc480'), (0x6f788920, 'thin920'), (0x6f788a60, 'thina60')):
    cr = scan_rel32(t)
    wi = scan_imm32(t)
    check('S7_零引用_%s' % lab, len(cr) == 0 and len(wi) == 0,
          'rel=%s imm=%s' % (cr, wi))
SUM.append('  封装族 13 体（enc410 44 条＋12 体 21-23 条＝旧基释放＋esi×4 重分配＋'
           'FUN_6f771a66 填充·分配器序列与拷贝体九带段 12 分配器全对称）＋'
           '薄壳族 13 体（各 13 条＝call 单分配器＋[edi+4]=esi）')
SUM.append('  enc410 E8 caller 恰 2 站 {0x6f783f0e∈FUN_6f783f00(12 条), 0x6f78436a∈'
           'FUN_6f784350}；enc480/thin920/thina60 零引用（双通道）＝「四体」预估勘正 26 体')

SUM.append('')
SUM.append('S8 邻域在档面对合（FUN_6f788b20/0x6f780f50/0x6f788210/0x6f788270）')
expect_extent(0x6f788b20, 0x6f788bda, 56, 'S8_b20_extent')
expect_extent(0x6f780f50, 0x6f780fee, 28, 'S8_f50_extent')
expect_extent(0x6f788210, 0x6f788261, 33, 'S8_walk210_extent')
expect_extent(0x6f788270, 0x6f788395, 97, 'S8_walk270_extent')
ins = disasm(0x6f780f50)
expect_ins(ins, 0x6f780f5d, 'mov dword ptr [ecx], 0x6fa5d018', 'S8_f50vt')
expect_ins(ins, 0x6f780fd8, 'mov dword ptr [ecx + 0x48], 0x3f800000', 'S8_f50_1.0f')
cb20 = scan_rel32(0x6f788b20)
check('S8_b20_caller4', sorted(a for k, a in cb20) == [0x6f78585f, 0x6f78586a, 0x6f785a97, 0x6f785aa5],
      [(k, hex(a)) for k, a in cb20])
cf50 = scan_rel32(0x6f780f50)
check('S8_f50_caller4', sorted(a for k, a in cf50) == [0x6f780e75, 0x6f7811a8, 0x6f785a84, 0x6f785b91],
      [(k, hex(a)) for k, a in cf50])
SUM.append('  FUN_6f788b20（容器拷贝·4 站 {工厂 0x6f78585f/0x6f78586a＋实例工厂 0x6f785a97/'
           '0x6f785aa5}）｜FUN_6f780f50（CAnim ctor·vt 0x6fa5d018·+0x48=1.0f·4 站）｜'
           '0x6f788210（33 条记录带遍历 [rec+0xb0] 门）｜0x6f788270（97 条数据段遍历·克隆编排）')

text = '\n'.join(SUM) + '\n'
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
