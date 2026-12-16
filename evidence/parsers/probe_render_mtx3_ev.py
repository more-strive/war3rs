#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx3_ev.py — RENDER-MTX3-EV render 线取证窗零桥探针（worldrender 台账 w44 第 122 轮）。

任务面＝第 119 轮沿留①⑤（顺带②）：
  ① 附件记录（0xdc·子类型 7）中间区 [+0x59,+0xa8) 写入体普查（R119「消费侧填充面·按需」）。
  ⑤ FUN_6f781dc0（0x7c 带元素构造体）与基类 FUN_6f781fb0 其余 7 子类 ctor 体级。
  ② +0x24/+0x40 未清域与相机记录 [+0x24..+0x6f) 同性质域的闭包内写方（通道一负结论）。

关键定谳（登记面 docs/evidence/e0302.md 增补节）：
  - 附件记录族中间区 [+0x59,+0xa8) 静态写方＝零（双通道）：通道一＝记录族闭包 24 体站级全零
    （唯基类构造清锚字节 [+0x58]=0 站 0x6f782012）；通道二＝带区间 [0x6f770000,0x6f790000)
    disp32+disp8 双形中段写站全扫＝真站全属他对象族（相机带构造体 FUN_6f7850b0 写相机记录
    {+0x70,+0x78,+0x7c}·工厂/拷贝体 +0x7c 计数·精灵域 0x6f78bxxx），记录族闭包内恰 1 假阳
    （0x6f77c2bf＝c280 尾 `4f 75 de` 的 jne 操作数字节 0x75 被 disp8 启发式误读）。
  - 对照面＝相机记录（独立基 FUN_6f781010）中段「有写」：ctor 十二站清 [+0x70..+0xa4]＋
    FUN_6f7850b0 填充三站；附件族中段恒 malloc 初值。
  - cdd0 分派 ECX=记录+0x58（站 0x6f77cef6 mov ecx,[ebp-0x10]／0x6f77cef9 add ecx,0x58）＝
    「内联事件名」读法失去写方支撑（勘误候选·登记不翻原文）。
  - FUN_6f789eb0（this=&rec+0xc4）对记录只读：门序 [edi+0x14] 哨兵/[edi+4]/[edi+0xc]，
    七站写全部经 esi=[ebp+8]＝cdd0 传入的 &骨矩阵行（ebx+0x28）＝写骨槽非写记录。
  - 子类族图谱：基类 FUN_6f781fb0 E8 恰 8 子类站全指基类；子类型码 {0=H 0x6f784cc0 纯 thunk,
    1=E 0x6f781c00, 2=F 0x6f781ee0, 3=A 0x6f780ff0, 4=C 0x6f781780, 5=B 0x6f781480,
    6=G 0x6f7820c0, 7=D 0x6f781a30 附件}；vt {base 6fa5cfb0, D cfb8, A cfc0, E cfc8,
    F cfd0, C cfd8, B cfe0, G cfe8, 相机 6fa5cff0}；子类自有域全 ≥+0xc4（B 最长至 +0x1a4
    周期 {清,清,-1,1}）＝八族中间区全零写。
  - FUN_6f781dc0（0x7c 带元素 ctor）＝33 条 bare ret、32 清站 [+0,+0x78]（word@+0x24 站
    0x6f781e00）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋双形 disp 扫描）；不启动任何进程、
不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx3_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx3-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx3-ev/（留盘不入仓）。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx3-ev.txt')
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
        ins.append((i.address, i.size, i.mnemonic, i.op_str))
        if i.mnemonic == 'ret':
            nxt = code[i.address - entry + i.size:i.address - entry + i.size + 3]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
    return ins


STORE_MN = {'mov', 'add', 'sub', 'or', 'and', 'xor', 'inc', 'dec',
            'movq', 'movd', 'movups', 'movss', 'movlps', 'movhps'}
MID_LO, MID_HI = 0x59, 0xa8
CAM_MID = (0x70, 0x74, 0x78, 0x7c, 0x80, 0x88, 0x8c, 0x90, 0x94, 0x98, 0x9c, 0xa4)


def parse_disp(dst):
    i = dst.find('[')
    if i < 0:
        return None
    seg = dst[i:]
    for part in (' + 0x', ' - 0x'):
        k = seg.find(part)
        if k >= 0:
            try:
                v = int(seg[k + len(part):].rstrip(']'), 16)
                return -v if part == ' - 0x' else v
            except ValueError:
                pass
    for part in (' + ', ' - '):
        k = seg.find(part)
        if k >= 0:
            try:
                v = int(seg[k + len(part):].rstrip(']'), 10)
                return -v if part == ' - ' else v
            except ValueError:
                pass
    return None


def mid_stores(entry):
    """体中段 disp∈[0x59,0xa8) 的内存写站清单。"""
    out = []
    for a, s, m, o in disasm(entry):
        if m in STORE_MN:
            dst = o.split(',')[0].strip()
            d = parse_disp(dst)
            if d is not None and MID_LO <= d < MID_HI:
                out.append((a, m, o))
    return out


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


SUM.append('S1 八子类族图谱（⑤）')
FAM = [
    (0x6f784cc0, 0x6f784cc8, 3, 0, None, 'H'),
    (0x6f780ff0, 0x6f78100b, 9, 3, 0x6fa5cfc0, 'A'),
    (0x6f781480, 0x6f78167e, 57, 5, 0x6fa5cfe0, 'B'),
    (0x6f781780, 0x6f781938, 50, 4, 0x6fa5cfd8, 'C'),
    (0x6f781a30, 0x6f781a76, 13, 7, 0x6fa5cfb8, 'D-attach'),
    (0x6f781c00, 0x6f781db8, 50, 1, 0x6fa5cfc8, 'E'),
    (0x6f781ee0, 0x6f781f37, 15, 2, 0x6fa5cfd0, 'F'),
    (0x6f7820c0, 0x6f78223c, 44, 6, 0x6fa5cfe8, 'G'),
]
for entry, end, nins, code, vt, lab in FAM:
    ins = disasm(entry)
    got_end = ins[-1][0] + ins[-1][1]
    check('S1_extent_%s' % lab, got_end == end and len(ins) == nins,
          'want[0x%x %d] got[0x%x %d]' % (end, nins, got_end, len(ins)))
    d = {a: (s, m, o) for a, s, m, o in ins}
    e8 = [a for a, (s, m, o) in d.items() if m == 'call' and '0x6f781fb0' in o]
    check('S1_basecall_%s' % lab, len(e8) == 1, e8)
    pc = d.get(entry + 1) if lab != 'H' else d.get(entry)
    check('H' if False else 'S1_subtype_%s' % lab,
          pc is not None and pc[1] == 'push' and pc[2] == str(code),
          '%s' % (pc,) if pc else 'missing')
    if vt is not None:
        vs = [a for a, (s, m, o) in d.items()
              if m == 'mov' and o.replace(' ', '') == 'dwordptr[esi],0x%x' % vt]
        check('S1_vt_%s' % lab, len(vs) == 1, vs)
    else:
        vs = [a for a, (s, m, o) in d.items() if m == 'mov' and o.startswith('dword ptr [esi],')]
        check('S1_vt_%s_无自写' % lab, len(vs) == 0, vs)
    mw = mid_stores(entry)
    check('S1_midzero_%s' % lab, len(mw) == 0,
          [('%s %s' % (hex(a), m + ' ' + o)) for a, m, o in mw][:4])
    SUM.append('  %s 0x%x push %d vt %s mid-W=0' % (lab, entry, code, hex(vt) if vt else '(承基 0x6fa5cfb0)'))
ins = disasm(0x6f781010)
cam_mid = sorted(set(parse_disp(o.split(',')[0].strip()) for a, s, m, o in ins
                     if m in STORE_MN and parse_disp(o.split(',')[0].strip()) is not None
                     and MID_LO <= parse_disp(o.split(',')[0].strip()) < MID_HI))
check('S1_camera_ctor_mid12', cam_mid == list(CAM_MID), [hex(x) for x in cam_mid])
SUM.append('  相机对照：FUN_6f781010（独立基）ctor 中段十二站清 %s' % [hex(x) for x in CAM_MID])

SUM.append('')
SUM.append('S2 中间区零写方·通道一（闭包 24 体站级）')
CLOSURE = [
    (0x6f781fb0, 'base-ctor'), (0x6f782310, 'subbase'), (0x6f783830, 'attach-dtor'),
    (0x6f783db0, 'base-dtor'), (0x6f782d30, 'camera-dtor'),
    (0x6f77c280, 'c280'), (0x6f77cdd0, 'cdd0'), (0x6f77c2f0, 'c2f0'),
    (0x6f77c560, 'c560'), (0x6f77cf40, 'cf40'), (0x6f77bfe0, 'bfe0'),
    (0x6f7782c0, 'install7782c0'), (0x6f789eb0, 'locblk'), (0x6f789c60, 'apply'),
    (0x6f787300, 'attach-alloc'), (0x6f786e30, 'camera-alloc'), (0x6f771ab0, 'fill-prim'),
    (0x6f785920, 'inst-factory'),
    (0x6f774c20, 'instant'), (0x6f774cfc, 'instant-caller'),
    (0x6f12f960, 'install12f960'), (0x6f186d30, 'param-install'),
]
OTHER_OBJ = [(0x6f781300, 'dataseg-ctor', 19), (0x6f7811a0, 'animobj-ctor', 19),
             (0x6f781dc0, 'elem0x7c-ctor', 8), (0x6f7855c0, 'factory', 4)]
cam_mid_ok = {'c2f0': 0, 'c560': 0, 'camera-dtor': 2}
for entry, lab in CLOSURE:
    mw = mid_stores(entry)
    if lab in cam_mid_ok:
        check('S2_midzero_%s' % lab, len(mw) == cam_mid_ok[lab],
              [('%s %s' % (hex(a), m + ' ' + o)) for a, m, o in mw][:4])
    else:
        check('S2_midzero_%s' % lab, len(mw) == 0,
              [('%s %s' % (hex(a), m + ' ' + o)) for a, m, o in mw][:4])
for entry, lab, cnt in OTHER_OBJ:
    mw = mid_stores(entry)
    check('S2_otherobj_%s' % lab, len(mw) == cnt,
          'want %d got %d' % (cnt, len(mw)))
ins = disasm(0x6f781fb0)
expect_ins(ins, 0x6f782012, 'mov byte ptr [esi + 0x58], 0', 'S2_anchor58_clear')
mw_cam_dtor = mid_stores(0x6f782d30)
check('S2_camera_dtor_mid2', sorted(parse_disp(o.split(',')[0].strip()) for a, m, o in mw_cam_dtor)
      == [0x88, 0xa4], mw_cam_dtor)
SUM.append('  闭包 24 体中段写站＝零（相机族对照三体按钉）；锚字节唯写＝基类 0x6f782012 '
           'mov byte [esi+0x58],0')
SUM.append('  相机 dtor 中段两站 {+0x88,+0xa4}（0x6f782de3/0x6f782da7）')

SUM.append('')
SUM.append('S3 FUN_6f789eb0＝定位槽只读体（this=&rec+0xc4·写面全部经 esi=[ebp+8] 骨槽）')
ins = expect_extent(0x6f789eb0, 0x6f789ff9, 135, 'S3_extent')
edi_writes = [a for a, s, m, o in ins
              if m in STORE_MN and o.split(',')[0].strip().find('[edi') == 0]
check('S3_this只读', len(edi_writes) == 0, [hex(x) for x in edi_writes])
expect_ins(ins, 0x6f789eb7, 'mov edi, ecx', 'S3_this载入')
expect_ins(ins, 0x6f789eb9, 'mov edx, dword ptr [edi + 0x14]', 'S3_哨兵读(rec+0xd8)')
expect_ins(ins, 0x6f789ebc, 'cmp edx, -1', 'S3_哨兵cmp')
expect_ins(ins, 0x6f789f02, 'movzx ebx, byte ptr [esi + 0x58]', 'S3_序号读(动画对象+0x58)')
expect_ins(ins, 0x6f789f4c, 'mov esi, dword ptr [ebp + 8]', 'S3_写指针载入(骨槽)')
for a, mnops in [(0x6f789f5a, 'mov dword ptr [esi], edx'),
                 (0x6f789f70, 'mov dword ptr [esi + 4], ecx'),
                 (0x6f789f83, 'mov dword ptr [esi], eax'),
                 (0x6f789f95, 'mov dword ptr [esi + 8], ecx'),
                 (0x6f789f9f, 'mov dword ptr [esi + 4], eax'),
                 (0x6f789fd3, 'mov dword ptr [esi], eax'),
                 (0x6f789feb, 'mov dword ptr [esi + 4], ecx')]:
    expect_ins(ins, a, mnops, 'S3_arg1写站_0x%x' % a)
calls = sorted(o for a, s, m, o in ins if m == 'call')
check('S3_callees', calls == ['0x6f789830', '0x6f789830', '0x6f789940', '0x6f789960'], calls)
SUM.append('  this=edi 全程只读（哨兵 rec+0xd8/节点 rec+0xc8/数组 rec+0xd0）；'
           '七站写经 esi=[ebp+8]＝cdd0 ebx+0x28 骨槽（序号时窗值）；callees {6f789830,6f789940,6f789960}')

SUM.append('')
SUM.append('S4 cdd0 分派尾＝ECX=记录+0x58 定谳（勘误候选证据面）')
ins = disasm(0x6f77cdd0)
expect_ins(ins, 0x6f77cef6, 'mov ecx, dword ptr [ebp - 0x10]', 'S4_ecx载入(原记录)')
expect_ins(ins, 0x6f77cef9, 'add ecx, 0x58', 'S4_ecx加锚')
expect_ins(ins, 0x6f77cf1f, 'push dword ptr [edi + 0xd0]', 'S4_压参')
expect_ins(ins, 0x6f77cf25, 'mov eax, dword ptr [edi + 0xcc]', 'S4_回调载入')
expect_ins(ins, 0x6f77cf2b, 'call eax', 'S4_分派')
expect_ins(ins, 0x6f77ce26, 'mov cl, byte ptr [edi + 0x58]', 'S4_门3序号读(动画对象)')
expect_ins(ins, 0x6f77ce48, 'cmp dword ptr [esi + 0xd8], -1', 'S4_门4哨兵')
expect_ins(ins, 0x6f77cdfc, 'mov ebx, dword ptr [esi + 0xac]', 'S4_骨槽索引读')
SUM.append('  [ebp-0x10]＝入口 EDX＝记录（0x6f77cdda mov esi,edx→0x6f77cde1 保存）；'
           'ECX=rec+0x58 传回调＝中段零写方下「内联事件名」读法失支撑')

SUM.append('')
SUM.append('S5 FUN_6f781dc0＝0x7c 带元素 ctor（⑤）')
ins = expect_extent(0x6f781dc0, 0x6f781e9a, 33, 'S5_extent')
clears = [a for a, s, m, o in ins if m == 'mov' and o.endswith(', 0')]
check('S5_清站31', len(clears) == 31 and clears[0] == 0x6f781dc0
      and clears[-1] == 0x6f781e92, [hex(x) for x in clears[:2] + clears[-2:]])
w24 = [a for a, sz, m, o in ins if sz == 6 and m == 'mov' and o.startswith('word ptr')]
check('S5_word24', len(w24) == 1 and w24[0] == 0x6f781e00, [hex(x) for x in w24])
SUM.append('  33 条 bare ret·31 清站 [+0,+0x78]（30 dword＋1 word@+0x24 站 0x6f781e00）')

SUM.append('')
SUM.append('S6 通道二＝带区间真流扫描 [0x6f76f000,0x6f790000)（边界走查函数枚举·真指令边界验证）')
RLO, RHI = 0x6f76f000, 0x6f790000
stations = {}
_p = RLO
while _p < RHI:
    _off = va2off(_p)
    _b = DATA[_off]
    if _b in (0xcc, 0xc3):
        _p += 1
        continue
    _ins = disasm(_p, RHI - _p)
    if not _ins:
        _p += 1
        continue
    for _a, _sz, _m, _o in _ins:
        if _m in STORE_MN:
            _dst = _o.split(',')[0].strip()
            _d = parse_disp(_dst)
            if _d is not None and MID_LO <= _d < MID_HI:
                stations[_a] = (_p, _m, _o, _d)
    _p = _ins[-1][0] + _ins[-1][1]
REC_EXTS = [(0x6f781a30, 0x6f781a76), (0x6f781fb0, 0x6f78201b), (0x6f782310, 0x6f7823bc),
            (0x6f783830, 0x6f7838da), (0x6f783db0, 0x6f783e56), (0x6f77c280, 0x6f77c2d1),
            (0x6f77cdd0, 0x6f77cf34), (0x6f787300, 0x6f7873eb),
            (0x6f780ff0, 0x6f78100b), (0x6f781480, 0x6f78167e), (0x6f781780, 0x6f781938),
            (0x6f781c00, 0x6f781db8), (0x6f781ee0, 0x6f781f37), (0x6f7820c0, 0x6f78223c),
            (0x6f784cc0, 0x6f784cc8), (0x6f789eb0, 0x6f789ff9), (0x6f789c60, 0x6f789cb3)]
rec_hits = sorted(st for st in stations
                  if any(lo <= st < hi for lo, hi in REC_EXTS))
check('S6_closure_zero', rec_hits == [], [hex(x) for x in rec_hits])
for _st in (0x6f781042, 0x6f7850cc, 0x6f785108, 0x6f785110, 0x6f7843a4, 0x6f78587e, 0x6f7857b3):
    check('S6_ctrl_0x%x' % _st, _st in stations, sorted(hex(x) for x in stations)[:6])
cam_st = sorted(st for st in stations if 0x6f781010 <= st < 0x6f78112b)
check('S6_cam_ctor_12', len(cam_st) == 12, [hex(x) for x in cam_st])
check('S6_deleter_cam', rd(0x6f78255a, 5) == bytes([0x68, 0x30, 0x2d, 0x78, 0x6f])
      and rd(0x6f782565, 5) == bytes([0x68, 0xdc, 0x00, 0x00, 0x00]),
      rd(0x6f78255a, 5).hex())
check('S6_deleter_att', rd(0x6f78267a, 5) == bytes([0x68, 0x30, 0x38, 0x78, 0x6f])
      and rd(0x6f782685, 5) == bytes([0x68, 0xdc, 0x00, 0x00, 0x00]),
      rd(0x6f78267a, 5).hex())
SUM.append('真流枚举＝%d 站＝记录族闭包容器（%d 区段）内零真站；对照＝相机 ctor 十二站·'
           '相机带构造体 FUN_6f7850b0 三站·工厂/拷贝体计数站；删器农场旁证＝FUN_6f782550'
           ' {push 0x6f782d30, push 0xdc}·FUN_6f782670 {push 0x6f783830, push 0xdc}'
           % (len(stations), len(REC_EXTS)))
SUM.append('字节模式启发式假阳实录（本窗侦察·不入钉）＝c280 尾 jne 操作数字节 0x75 与删器农场'
           ' push 序错位解码＝真流验证为必要精筛；S5 清站实数 31（30 dword＋1 word@+0x24）')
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
