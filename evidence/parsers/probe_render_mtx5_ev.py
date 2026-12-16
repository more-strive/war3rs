#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx5_ev.py — RENDER-MTX5-EV render 线取证窗零桥探针（worldrender 台账 w44 第 128 轮）。

任务面＝第 126 轮 RENDER-MTX4-EV 沿留①＋④（e0302 域件·接棒）：
  ① f0 降级 vt 0x6f964634 类型身份（TManaged 内部基 COL/CHD 判读·按需）。
  ④ FUN_6f783f00（12 条薄体）业务语境与 0x6f788210/0x6f788270 遍历体 caller 面（按需）。

关键定谳（登记面 docs/evidence/e0302.md 增补节）：
  - vt 0x6f964634 类型身份定谳＝CBaseManaged（COL 0x6fa74100·pTD 0x6fb81818·TD 名
    '.?AVCBaseManaged@@'；CHD 0x6fa74114 n=1·BCA[0] 指自身＝无基类＝独立根基类）。
    vt 函数槽界＝3：{f0 Detach 0x6f181d30（35 条·与 TManaged<X> f0 逐指令同构）,
    f1 0x6f1875a0 空桩 ret 4, f2 0x6f187760 空桩 ret 4}；0x6f964640 起已是次类型 COL
    （0x6fa741d0＝TManaged<M>）＝e0231 普查行 s17/s18/s19（vt+0x44/48/4c）对短 vt
    越尾错位读数辨析（非勘误·列设计如此）。
  - f0 降级写站族全谱＝管理支 7 体恰每体一站（字节 c7063446966f＝mov dword [esi],
    0x6f964634）：CBaseManaged 0x6f181d37／TManaged<M> 0x6f181b77／TManaged<H>
    0x6f181b17／CTime 0x6f181e87／TManaged<C3Vector> 0x6f181c37／TManaged<C33Matrix>
    0x6f181bd7／TManaged<CImVector> 0x6f181c97＝MSVC 基类析构序（base dtor 先写基 vt）。
    容器支（CDataMgr/CSpriteMini_/CSpriteUber_/TAlloc×2）0x40 窗内零检出（CSpriteUber_
    f0 的 0x6f181e87「命中」＝窗越界滑入 CTime f0 体＝假命中·真流验证先例再证）。
  - RTTI 层级全谱（CHD{sig@0,attrs@4,n@8,pBCA 指针数组@12}·BCA 24B{pTD@0,nb@4,...}）：
    管理支＝CBaseManaged（无基）→TManaged<M/H/C3Vector/C33Matrix/CImVector>（各 n=2）
    →CTime（n=3·: TManaged<M> : CBaseManaged·f3=0x6f184c00 与 TManaged<M> f3 共享
    float SetIfChanged 体）；容器支＝CHandleObject→CDataMgr（n=2）→CSprite（在档名）→
    CSpriteMini_/CSpriteUber_（各 n=4）→TAllocatedHandleObjectLeaf<CSpriteUber_,$0IA@>/
    <CSpriteMini_,$0BAA@@>（各 n=5）。两支正交：e0313 记录九槽身份全谱＝slot0=CTime/
    slot1,3=TManaged<C3Vector>/slot2,7=TManaged<M>/slot4=TManaged<C33Matrix>/
    slot5=TManaged<CImVector>/slot6,8=TManaged<H>；九槽挂 CSpriteUber_ 内嵌 CDataMgr
    槽表＝容器支承载、记录本体＝管理支 CBaseManaged 派生（+0 vt 降级序共用基）。
  - 件④ caller 面定谳：0x6f788210 E8 恰 2 站 {0x6f785bb0∈克隆工厂 FUN_6f785b30,
    0x6f785bf0∈新后继体 FUN_6f785be0}；0x6f788270 E8 恰 2 站 {0x6f785b70∈克隆工厂,
    0x6f785be9∈FUN_6f785be0}；两体 imm32 三节零。
    克隆工厂 11 call 站全表钉（R126 三站 0x6f785b67→拷贝体 0x6f784350／0x6f785b70→
    0x6f788270／0x6f785bd4→0x6f7781c0 Reset 复钉；extent 64 条 [0x6f785b30,0x6f785bdf)
    ＋int3 垫＝R126 原文对合）。
    新后继体 FUN_6f785be0＝49 条 [0x6f785be0,0x6f785c6b)：head f6415480＝test byte
    [ecx+0x54],0x80（与克隆工厂同款门旗·门清→call 0x6f788210 记录带遍历／门置→call
    0x6f788270 数据段遍历）＋[esi+0xac]计数/[esi+0xb0]带基址 循环 call 0x6f788da0(0)
    ＋call 0x6f778500（eax 非零跳过 or [esi+0xb8],4）＋call 0x6f779230（非零 or ,2）
    ＋[esi+0x34]步长 0x3c 循环查 [eax]==0（非零 or ,8）＋尾 or byte [esi+0xb8],1 ret
    ＝克隆后完整性检查/旗汇总体（[esi+0xb8] 旗字节 bit0..3·业务名沿留）；caller 恰 2
    {0x6f774a1e, 0x6f774bd1}（0x6f77 宿主域·查库零命中＝站址登记宿主名沿留）＋imm32 零。
    FUN_6f783f00＝12 条 [0x6f783f00,0x6f783f1a) 薄包装（head 558bec8b4508568bf1ff30ff7004
    ＝push [eax]/push [eax+4] 展开 {pBase,count} 二元组→call enc410 0x6f788410 站
    0x6f783f0e→mov eax,esi ret 4＝(ECX=dst 容器,栈=pair*)；零引用双通道（E8/E9 全 .text
    0 站＋imm32 三节 0）＝FUN_6f7841e0 同形无活调用保留体）；enc410 E8 恰 2 站复钉
    {0x6f783f0e∈FUN_6f783f00, 0x6f78436a∈FUN_6f784350}（R126 对合）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/E9/imm32 三通道引用扫描
＋RTTI COL/TD/CHD/BCA 静态解码）；不启动任何进程、不 attach、零运行期探针、零视觉判读、
零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx5_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx5-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx5-ev/（recon1–5 侦察脚本）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx5-ev.txt')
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


def read_cstr(va, maxlen=96):
    b = rd(va, maxlen)
    z = b.find(b'\0')
    return b[:z if z >= 0 else maxlen].decode('ascii', 'replace')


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


# ---------- S1 件① CBaseManaged 主件 ----------
SUM.append('RENDER-MTX5-EV render-mtx5-ev.txt（worldrender 台账 w44 第 128 轮·e0302 域件）')
SUM.append('S1 件① vt 0x6f964634 类型身份＝CBaseManaged（TManaged<X> 独立根基类·无基类）')
check('S1_vt前缀COL', u32(0x6f964630) == 0x6fa74100 and sec_of(0x6fa74100) == '.rdata',
      hex(u32(0x6f964630)))
col = struct.unpack_from('<5I', rd(0x6fa74100, 20))
check('S1_COL20B', col == (0, 0, 0, 0x6fb81818, 0x6fa74114), ' '.join('0x%08x' % w for w in col))
check('S1_TD名', read_cstr(0x6fb81818 + 8) == '.?AVCBaseManaged@@', read_cstr(0x6fb81818 + 8))
slots = [u32(0x6f964634 + 4 * k) for k in range(4)]
check('S1_vt槽界3', slots[:3] == [0x6f181d30, 0x6f1875a0, 0x6f187760]
      and all(sec_of(v) == '.text' for v in slots[:3])
      and slots[3] == 0x6fa741d0 and sec_of(slots[3]) == '.rdata',
      ' '.join('0x%08x' % v for v in slots))
ins = expect_extent(0x6f181d30, 0x6f181d8d, 35, 'S1_f0_extent35')
expect_ins(ins, 0x6f181d30, 'push ebp', 'S1_f0_head0')
expect_ins(ins, 0x6f181d31, 'mov ebp, esp', 'S1_f0_head1')
expect_ins(ins, 0x6f181d33, 'push esi', 'S1_f0_head2')
expect_ins(ins, 0x6f181d34, 'mov esi, ecx', 'S1_f0_head3')
expect_bytes(ins, 0x6f181d37, 'c7063446966f', 'S1_f0_降级站')
expect_bytes(ins, 0x6f181d70, 'f6450801', 'S1_f0_arg&1门')
expect_ins(ins, 0x6f181d80, 'call 0x6f1205ce', 'S1_f0_释放信封')
expect_bytes(ins, 0x6f181d8a, 'c20400', 'S1_f0_ret4')
check('S1_f1空桩', rd(0x6f1875a0, 3) == b'\xc2\x04\x00', rd(0x6f1875a0, 3).hex())
check('S1_f2空桩', rd(0x6f187760, 3) == b'\xc2\x04\x00', rd(0x6f187760, 3).hex())
chd = struct.unpack_from('<4I', rd(0x6fa74114, 16))
check('S1_CHD_n1', chd == (0, 0, 1, 0x6fa74124), ' '.join('0x%08x' % w for w in chd))
check('S1_BCA0_自指无基', u32(0x6fa74124) == 0x6fa7412c
      and struct.unpack_from('<2I', rd(0x6fa7412c, 8)) == (0x6fb81818, 0),
      'pBCA0=0x%08x bca=(0x%08x,%d)' % (u32(0x6fa74124), u32(0x6fa7412c), u32(0x6fa7412c + 4)))
SUM.append('  COL 0x6fa74100 {0,0,0,pTD 0x6fb81818,pSub 0x6fa74114}·TD .?AVCBaseManaged@@·'
           'vt 槽界 3 {f0 Detach 35 条, f1/f2 空桩 ret 4}·CHD n=1 BCA[0] 指自身＝无基类；'
           'e0231 普查行 s17/s18/s19（+0x44/48/4c）对短 vt 越尾错位读数辨析（非勘误）')

# ---------- S2 件① 族层级谱＋记录九槽身份 ----------
SUM.append('')
SUM.append('S2 RTTI 层级全谱（CHD n@+8·pBCA 指针数组@+12·BCA{pTD@0,nb@4,mdisp@8,pdisp@c}）')


def col_td(vt):
    cp = u32(vt - 4)
    ptd = u32(cp + 12)
    return read_cstr(ptd + 8)


def bca_chain(vt):
    cp = u32(vt - 4)
    psub = u32(cp + 16)
    n = u32(psub + 8)
    pbca = u32(psub + 12)
    rows = []
    for i in range(min(n or 0, 8)):
        bca = u32(pbca + 4 * i)
        btd = u32(bca)
        rows.append((read_cstr(btd + 8), u32(bca + 4), u32(bca + 8), u32(bca + 12)))
    return rows


CLUSTER = [
    (0x6f964634, '.?AVCBaseManaged@@'),
    (0x6f964644, '.?AV?$TManaged@M@@'),
    (0x6f964658, '.?AVCTime@@'),
    (0x6f96466c, '.?AVCDataMgr@@'),
    (0x6f9646f4, '.?AVCSpriteMini_@@'),
    (0x6f96476c, '.?AV?$TManaged@VC3Vector@NTempest@@@@'),
    (0x6f964780, '.?AV?$TManaged@VC33Matrix@NTempest@@@@'),
    (0x6f964794, '.?AV?$TManaged@VCImVector@NTempest@@@@'),
    (0x6f9647a8, '.?AV?$TManaged@H@@'),
    (0x6f9647bc, '.?AVCSpriteUber_@@'),
    (0x6f96485c, '.?AV?$TAllocatedHandleObjectLeaf@VCSpriteUber_@@$0IA@@@'),
    (0x6f9648d4, '.?AV?$TAllocatedHandleObjectLeaf@VCSpriteMini_@@$0BAA@@@'),
]
for vt, want in CLUSTER:
    got = col_td(vt)
    check('S2_TD_vt0x%08x' % vt, got == want, got)

chains = {vt: bca_chain(vt) for vt, _ in CLUSTER}
for vt in (0x6f96476c, 0x6f964780, 0x6f964794, 0x6f964644, 0x6f9647a8):
    ch = chains[vt]
    check('S2_链_TManagedvt0x%08x' % vt, len(ch) == 2
          and ch[0][0].startswith('.?AV?$TManaged@') and ch[1][0] == '.?AVCBaseManaged@@'
          and ch[0][1] == 1 and ch[1][1] == 0,
          '%s' % (ch,))
ct = chains[0x6f964658]
check('S2_链_CTime三层', len(ct) == 3 and ct[0][0] == '.?AVCTime@@'
      and ct[1][0] == '.?AV?$TManaged@M@@' and ct[2][0] == '.?AVCBaseManaged@@'
      and (ct[0][1], ct[1][1], ct[2][1]) == (2, 1, 0), '%s' % (ct,))
dm = chains[0x6f96466c]
check('S2_链_CDataMgr支', len(dm) == 2 and dm[1][0] == '.?AVCHandleObject@@', '%s' % (dm,))
for vt in (0x6f9646f4, 0x6f9647bc):
    sp = chains[vt]
    check('S2_链_CSpritevt0x%08x' % vt, len(sp) == 4
          and [r[0] for r in sp] == ['.?AVCSpriteMini_@@' if vt == 0x6f9646f4 else '.?AVCSpriteUber_@@',
                                      '.?AVCSprite@@', '.?AVCDataMgr@@', '.?AVCHandleObject@@'],
          '%s' % (sp,))
for vt in (0x6f96485c, 0x6f9648d4):
    ta = chains[vt]
    check('S2_链_TAllocvt0x%08x' % vt, len(ta) == 5 and ta[4][0] == '.?AVCHandleObject@@'
          and ta[3][0] == '.?AVCDataMgr@@', '%s' % (ta,))
check('S2_CTime_f3共享体', u32(0x6f964658 + 0xc) == 0x6f184c00
      and u32(0x6f964644 + 0xc) == 0x6f184c00, 'CTime f3=0x%08x TM_M f3=0x%08x' % (
          u32(0x6f964658 + 0xc), u32(0x6f964644 + 0xc)))
RECORD9 = {0: 'CTime', 1: 'TManaged<C3Vector>', 3: 'TManaged<C3Vector>', 2: 'TManaged<M>',
           7: 'TManaged<M>', 4: 'TManaged<C33Matrix>', 5: 'TManaged<CImVector>',
           6: 'TManaged<H>', 8: 'TManaged<H>'}
VTBY = {0: 0x6f964658, 1: 0x6f96476c, 3: 0x6f96476c, 2: 0x6f964644, 7: 0x6f964644,
        4: 0x6f964780, 5: 0x6f964794, 6: 0x6f9647a8, 8: 0x6f9647a8}
SUM.append('  管理支＝CBaseManaged（无基）→TManaged<M/H/C3Vector/C33Matrix/CImVector>（各 n=2）'
           '→CTime（n=3 : TManaged<M> : CBaseManaged·f3=0x6f184c00 与 TManaged<M> 共享）｜'
           '容器支＝CHandleObject→CDataMgr（n=2）→CSprite→CSpriteMini_/CSpriteUber_（各 n=4）'
           '→TAllocatedHandleObjectLeaf<CSpriteUber_,$0IA@>/<CSpriteMini_,$0BAA@@>（各 n=5）｜'
           'e0313 记录九槽身份全谱＝' + ' '.join('slot%d=%s' % (k, RECORD9[k]) for k in sorted(RECORD9)))

# ---------- S3 件① 降级站族全谱 ----------
SUM.append('')
SUM.append('S3 f0 降级写站族全谱（mov dword ptr [esi], 0x6f964634＝字节 c7063446966f）')
PAT = bytes.fromhex('c7063446966f')
BODIES = [
    ('CBaseManaged', 0x6f181d30, 0x6f181d37),
    ('TManaged<M>', 0x6f181b70, 0x6f181b77),
    ('TManaged<H>', 0x6f181b10, 0x6f181b17),
    ('CTime', 0x6f181e80, 0x6f181e87),
    ('TManaged<C3Vector>', 0x6f181c30, 0x6f181c37),
    ('TManaged<C33Matrix>', 0x6f181bd0, 0x6f181bd7),
    ('TManaged<CImVector>', 0x6f181c90, 0x6f181c97),
]
for nm, va, site in BODIES:
    b = rd(va, 0x30)
    j = b.find(PAT)
    check('S3_降级站_%s' % nm, j >= 0 and va + j == site,
          'first=0x%x want=0x%x' % (va + j if j >= 0 else -1, site))
CONTAINER = [('CDataMgr', 0x6f181d90), ('CSpriteMini_', 0x6f181e20), ('TAlloc<Uber>', 0x6f1836d0),
             ('TAlloc<Mini>', 0x6f1836b0)]
for nm, va in CONTAINER:
    b = rd(va, 0x30)
    j = b.find(PAT)
    check('S3_容器支零检出_%s' % nm, j < 0, 'hit=0x%x' % (va + j) if j >= 0 else 'clean')
check('S3_CSpriteUber窗越界假命中', rd(0x6f181e50, 0x30).find(PAT) < 0
      and rd(0x6f181e50, 0x40).find(PAT) == 0x37,
      '0x30窗=%s 0x40窗滑入CTime体@0x%x' % (
          rd(0x6f181e50, 0x30).find(PAT), 0x6f181e50 + rd(0x6f181e50, 0x40).find(PAT)))
SUM.append('  管理支 7 体恰每体一站 {0x6f181d37/0x6f181b77/0x6f181b17/0x6f181e87/0x6f181c37/'
           '0x6f181bd7/0x6f181c97}＝MSVC 基类析构序（base dtor 先写基 vt）；容器支 '
           'CDataMgr/CSpriteMini_/TAlloc×2 0x30 窗零检出（CSpriteUber_ f0 0x40 窗命中 '
           '0x6f181e87＝窗越界滑入 CTime f0 体＝假命中·真流验证先例再证）')

# ---------- S4 件④ 克隆工厂＋后继体＋caller 面＋FUN_6f783f00 ----------
SUM.append('')
SUM.append('S4 件④ caller 面＝克隆工厂 11 call 站＋新后继体 FUN_6f785be0＋FUN_6f783f00 零引用薄包装')
cf_calls = [(i[0], i[3]) for i in disasm(0x6f785b30) if i[2] == 'call' and i[0] < 0x6f785be0]
want_calls = [(0x6f785b4c, '0x6f04d150'), (0x6f785b59, '0x6f7811a0'), (0x6f785b67, '0x6f784350'),
              (0x6f785b70, '0x6f788270'), (0x6f785b82, '0x6f04d150'), (0x6f785b91, '0x6f780f50'),
              (0x6f785ba7, '0x6f784260'), (0x6f785bb0, '0x6f788210'), (0x6f785bbc, '0x6f04f1c0'),
              (0x6f785bcb, '0x6f04f1c0'), (0x6f785bd4, '0x6f7781c0')]
check('S4_克隆工厂11call', cf_calls == want_calls, '%s' % (cf_calls,))
expect_extent(0x6f785b30, 0x6f785bdf, 64, 'S4_克隆工厂extent64')
ins = expect_extent(0x6f785be0, 0x6f785c6b, 48, 'S4_后继体extent48')
expect_bytes(ins, 0x6f785be0, 'f6415480', 'S4_后继体head_门旗0x54/0x80')
expect_ins(ins, 0x6f785be9, 'call 0x6f788270', 'S4_后继体站1_88270')
expect_ins(ins, 0x6f785bf0, 'call 0x6f788210', 'S4_后继体站2_88210')
expect_ins(ins, 0x6f785c0d, 'call 0x6f788da0', 'S4_后继体_callee_da0')
expect_ins(ins, 0x6f785c1a, 'call 0x6f778500', 'S4_后继体_callee_8500')
expect_ins(ins, 0x6f785c2e, 'call 0x6f779230', 'S4_后继体_callee_9230')
for addr, imm in ((0x6f785c25, '4'), (0x6f785c37, '2'), (0x6f785c55, '8'), (0x6f785c62, '1')):
    expect_ins(ins, addr, 'or byte ptr [esi + 0xb8], %s' % imm, 'S4_旗链_bit%s' % imm)
c8210 = scan_rel32(0x6f788210)
check('S4_88210_caller恰2', sorted(a for k, a in c8210) == [0x6f785bb0, 0x6f785bf0]
      and scan_imm32(0x6f788210) == [], '%s imm=%s' % (c8210, scan_imm32(0x6f788210)))
c8270 = scan_rel32(0x6f788270)
check('S4_88270_caller恰2', sorted(a for k, a in c8270) == [0x6f785b70, 0x6f785be9]
      and scan_imm32(0x6f788270) == [], '%s imm=%s' % (c8270, scan_imm32(0x6f788270)))
cbe0 = scan_rel32(0x6f785be0)
check('S4_后继体caller恰2', sorted(a for k, a in cbe0) == [0x6f774a1e, 0x6f774bd1]
      and scan_imm32(0x6f785be0) == [], '%s imm=%s' % (cbe0, scan_imm32(0x6f785be0)))
ins = expect_extent(0x6f783f00, 0x6f783f1a, 12, 'S4_host3f00_extent12')
expect_ins(ins, 0x6f783f00, 'push ebp', 'S4_host3f00_head0')
expect_ins(ins, 0x6f783f03, 'mov eax, dword ptr [ebp + 8]', 'S4_host3f00_head1')
expect_ins(ins, 0x6f783f07, 'mov esi, ecx', 'S4_host3f00_head2')
expect_ins(ins, 0x6f783f09, 'push dword ptr [eax]', 'S4_host3f00_pair基')
expect_ins(ins, 0x6f783f0b, 'push dword ptr [eax + 4]', 'S4_host3f00_pair计数')
expect_ins(ins, 0x6f783f0e, 'call 0x6f788410', 'S4_host3f00_call_enc410')
check('S4_host3f00_零引用', scan_rel32(0x6f783f00) == [] and scan_imm32(0x6f783f00) == [],
      'rel=%s imm=%s' % (scan_rel32(0x6f783f00), scan_imm32(0x6f783f00)))
c410 = scan_rel32(0x6f788410)
check('S4_enc410复钉恰2', sorted(a for k, a in c410) == [0x6f783f0e, 0x6f78436a],
      '%s' % (c410,))
SUM.append('  克隆工厂 FUN_6f785b30 11 call 站全表（R126 三站 0x6f785b67/0x6f785b70/0x6f785bd4 '
           '复钉·extent 64 条 [..0x6f785bdf)＋int3 垫＝R126 对合）｜'
           '新后继体 FUN_6f785be0 49 条＝同款门旗 [ecx+0x54]&0x80 选择遍历源＋[esi+0xb8] 旗链 '
           '{4,2,8,1} 完整性检查/旗汇总体（业务名沿留）·caller 恰 2 {0x6f774a1e,0x6f774bd1} '
           '（0x6f77 宿主域·查库零命中＝宿主名沿留）｜0x6f788210/0x6f788270 caller 面各恰 2 站'
           ' {克隆工厂, 后继体}·imm32 三节零｜FUN_6f783f00 零引用双通道＝FUN_6f7841e0 同形'
           '无活调用保留体（{pBase,count} 二元组展开→enc410）')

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
