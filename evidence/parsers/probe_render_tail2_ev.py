#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_tail2_ev.py — RENDER-TAIL2-EV 精灵路宿主矩阵生产体执行闭合＋精灵四体族面
（e0302 未决 14）零桥探针。

面（render·worldrender 台账 w44 第 113 轮；任务书面 e0302 未决 14；查库先行＝第 62 轮
事实㉙「生产体（钉值级，未执行）」与第 112 轮未决增量「14 维持」在档命中即引，空洞补钉）：
  ① 调用站全谱（E8，全 .text 扫描）：
     FUN_6f12f3b0（精灵路相机宿主）←{0x6f12f467∈FUN_6f12f410〔第 62 轮已判不可达〕,
     0x6f182199∈FUN_6f1820c0, 0x6f18242b∈FUN_6f182300}＝事实㉙ 独立复证；
     FUN_6f12f7e0（带渲染路相机宿主）←{0x6f1822e8, 0x6f1825bd, 0x6f1826b0, 0x6f1827e6,
     0x6f76385a∈FUN_6f7637e0}＝事实㉚ caller 清单精化（精灵家族四站语义本窗新钉）；
     FUN_6f137170（3×3 拷贝/清平移）←5 站（含两轻量体）；FUN_6f1ab240（行×s 平移不动）全谱。
  ② 精灵四体族＝CSpriteMini_/CSpriteUber_ × 全量/轻量（RTTI 定谳）：
     CSpriteMini_（vt 基 0x6f9646f4·COL 0x6fa743b0）slot3=FUN_6f1820c0（全量）、
     slot4=FUN_6f1825e0（轻量）；CSpriteUber_（vt 基 0x6f9647bc·COL 0x6fa7445c·
     ＝第 62 轮事实㉙「0x6f9647bc 槽 3」对合）slot3=FUN_6f182300（全量）、
     slot4=FUN_6f1826c0（轻量）；每体恰 2 dword 引用（主虚表＋副虚表成对）。
  ③ 生产段站级钉：两全量体 FUN_6f137170(&栈矩阵, &精灵+0x64/+0x108)（拷 3×3 清平移）→
     movq/mov 平移行←精灵位置（Mini +0x88/+0x90、Uber +0xc0/+0xc8）→FUN_6f12f3b0(ECX=[精灵+0x20],
     EDX=&栈矩阵)；尾段 movdqu×3 拷 [ebp-0x58]→[ebp-0x88]→FUN_6f1ab240（行×[精灵+0x94]³ Mini /
     +0xe8³ Uber·平移不动）→FUN_6f12f0a0(ECX=owner, EDX=&带基, (尺度, &eye, &target))；
     FUN_6f12f7e0 门＝|栈 arg|≥2^-22（0x6f95a884=2.3841858e-07；0x6f950d84=0.0f——四体门语义同一；
     0x6f95668c=1000.0f）→FUN_6f12f7e0(ECX=owner, EDX=&裸生产矩阵)。轻量体＝无 FUN_6f12f3b0/
     FUN_6f12f0a0/FUN_6f139ae0，仅生产＋FUN_6f12f7e0 直达。FUN_6f139ae0 替身合法性钉＝push-0
     路径对矩阵只读（体级无 [edi] 目的存储）。
  ④ 执行对拍（uc_emu32/unicorn 真字节；替身只落在与本面无关的旁支——62 轮同款清单）：
     两全量体入口→FUN_6f12f3b0→FUN_6f12f0a0→FUN_6f12f7e0 三拦截：
       FUN_6f12f3b0 实收 (ECX=owner, EDX 12 浮点＝{9×3×3 拷贝, 3×精灵位置} 位级)；
       FUN_6f12f0a0 实收带基＝行×scale 平移不动（真 FUN_6f1ab240 字节跑出）、栈参 (scale,
       &eye, &target) 且 eye/target 内容＝相机读取体替身所写（轨 #7→eye/#8→target 链闭合）；
       FUN_6f12f7e0 实收 (ECX=owner, EDX＝裸生产矩阵——与带基不同位级)；arg=0.0 反例＝门闭
       （FUN_6f12f7e0 零调用、FUN_6f12f3b0/FUN_6f12f0a0 照常）；体副作用 [精灵+0x28]|=0x200000、
       返回 eax=FUN_6f139ae0 替身值（Mini 经 [ebp-0x1c]/Uber 经 [ebp-4] 回读）。
     两轻量体：FUN_6f12f7e0 实收 (ECX=owner, EDX＝{3×3, 位置})、全量宿主/提交拦截零命中；
     FUN_6f18f030（子精灵更新遍历·真字节空子表空跑）与 FUN_6f137170 每跑恰 1 次真执行。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋uc_emu32 执行台）；不启动任何进程、不 attach、
零运行期探针、零视觉判读、零 crates 触碰。内存护栏：单进程五次 Machine 顺序跑（每跑独立映像），
无未知循环界链（FUN_6f18f030 空子表即返）；跑前外部校验 commit 余量≥10GB。

运行：python -I evidence/parsers/probe_render_tail2_ev.py [--write|--check]
摘要：evidence/summaries/render-tail2-ev.txt（确定性双跑同哈希）。
反汇编全文：.local/render-tail2-ev/（留盘不入仓）。
"""
import hashlib
import importlib.util
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-tail2-ev.txt')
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


def _load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + '.py'))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


fb = _load('probe_e0303_flipbook_emu')
uc = fb.uc
xr = uc.xr

DATA = open(DLL, 'rb').read()
check('dll_sha256', hashlib.sha256(DATA).hexdigest() == DLL_SHA)

_e_lfanew = struct.unpack_from('<I', DATA, 0x3C)[0]
_nsec = struct.unpack_from('<H', DATA, _e_lfanew + 6)[0]
_optsz = struct.unpack_from('<H', DATA, _e_lfanew + 20)[0]
_base = struct.unpack_from('<I', DATA, _e_lfanew + 24 + 28)[0]
_tbl = _e_lfanew + 24 + _optsz
SECS = []
for _i in range(_nsec):
    _s = DATA[_tbl + 40 * _i:_tbl + 40 * (_i + 1)]
    _name = _s[0:8].rstrip(b'\0').decode('ascii', 'replace')
    _vsize, _va, _rsize, _raw = struct.unpack_from('<IIII', _s, 8)
    SECS.append((_name, _base + _va, _vsize, _raw, _rsize))


def va2off(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit('VA 0x%x 不在任何节内' % va)


def off2va(off):
    for name, sva, vsize, raw, rsize in SECS:
        if raw <= off < raw + min(vsize, rsize):
            return sva + (off - raw)
    return None


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def ins_at(va):
    """va 处恰一条指令（地址, 规整文本, 原始字节）。"""
    off = va2off(va)
    for i in MD.disasm(DATA[off:off + 16], va):
        return i.address, (i.mnemonic + ' ' + i.op_str).replace(' ', ''), i.bytes
    raise SystemExit('VA 0x%x 反汇编失败' % va)


def walk(entry, maxn=4096):
    """自入口线性反汇编至「ret 后紧跟 int3 填充/55 8B EC 序言」为止（跨体内早退 ret）。"""
    out = []
    off = va2off(entry)
    stop = False
    for i in MD.disasm(DATA[off:off + 8192], entry):
        out.append((i.address, (i.mnemonic + ' ' + i.op_str).replace(' ', ''), i.bytes))
        if stop:
            break
        if i.mnemonic in ('ret', 'retf'):
            nxt = DATA[va2off(i.address + i.size):va2off(i.address + i.size) + 3]
            if nxt[:1] == b'\xcc' or nxt[:1] == b'\x90' or nxt == b'\x55\x8b\xec':
                break
            stop = False
        if len(out) >= maxn:
            break
    return out


def scan_e8(target):
    """全 .text E8 rel32 调用站。"""
    hits = []
    for name, sva, vsize, raw, rsize in SECS:
        if name != '.text':
            continue
        n = min(vsize, rsize)
        buf = DATA[raw:raw + n]
        i = 0
        while True:
            i = buf.find(b'\xe8', i)
            if i < 0 or i + 5 > n:
                break
            tgt = (sva + i + 5 + struct.unpack_from('<i', buf, i + 1)[0]) & 0xFFFFFFFF
            if tgt == target:
                hits.append(sva + i)
            i += 1
    return sorted(hits)


def dword_refs(target):
    """全文件等于 target 的 dword 引用（虚表槽）。"""
    pat = struct.pack('<I', target)
    out = []
    for name, sva, vsize, raw, rsize in SECS:
        blob = DATA[raw:raw + min(vsize, rsize)]
        j = 0
        while True:
            j = blob.find(pat, j)
            if j < 0:
                break
            va = off2va(raw + j)
            if va is not None:
                out.append(va)
            j += 1
    return sorted(out)


def f32(va):
    return struct.unpack_from('<f', DATA, va2off(va))[0]


def rtti_name(vt_base):
    col = struct.unpack_from('<I', DATA, va2off(vt_base - 4))[0]
    td = struct.unpack_from('<I', DATA, va2off(col + 12))[0]
    off = va2off(td + 8)
    return DATA[off:off + 140].split(b'\0')[0].decode('ascii', 'replace')


def pin(va, expect):
    got_addr, got_text, got_bytes = ins_at(va)
    check('pin_%08x' % va, got_text == expect.replace(' ', ''),
          'got %r want %r' % (got_text, expect.replace(' ', '')))
    return got_text


def hx(vs):
    return '{' + ', '.join('0x%08x' % (v & 0xFFFFFFFF) for v in vs) + '}'


def fbits(x):
    return struct.unpack('<I', struct.pack('<f', x))[0]


def same_bits(a, b):
    return [fbits(x) for x in a] == [fbits(y) for y in b]


HOST = 0x6F12F3B0          # 精灵路相机宿主
F0A0 = 0x6F12F0A0          # 带基提交（帧渲染原语）
F7E0 = 0x6F12F7E0          # 带渲染路相机宿主（事件带链头）
COPY33 = 0x6F137170        # 3×3 拷贝/清平移
ROWSCALE = 0x6F1AB240      # 行×s 平移不动
UPDATE = 0x6F18F030        # 子精灵更新遍历
SUBMIT0 = 0x6F139AE0       # 精灵子树提交/剔除（push-0 对矩阵只读）
MINI = 0x6F1820C0          # CSpriteMini_ 全量绘制
UBER = 0x6F182300          # CSpriteUber_ 全量绘制
LMINI = 0x6F1825E0         # CSpriteMini_ 轻量绘制
LUBER = 0x6F1826C0         # CSpriteUber_ 轻量绘制
VIS1, VIS2, VIS3 = 0x6F12EE90, 0x6F12FAA0, 0x6F12EF70
UB_A, UB_B, SND = 0x6F12FB80, 0x6F12F500, 0x6F12F4C0
CAMGET = 0x6F18EA90
CAMLUP_A, CAMLUP_B, REL = 0x6F133600, 0x6F133540, 0x6F04F1A0
VT_MINI, VT_UBER = 0x6F9646F4, 0x6F9647BC

SUM.append('# render-tail2-ev — E-0302 未决 14 精灵路宿主矩阵生产体执行闭合＋精灵四体族面')
SUM.append('#   （render·worldrender 台账 w44 第 113 轮 RENDER-TAIL2-EV；零桥零码零进程；')
SUM.append('#    capstone %s ＋ uc_emu32/unicorn %s）' % (capstone.__version__, uc.unicorn.__version__))
SUM.append('')

# ---------------- 0 身份 ----------------
SUM.append('0. 身份')
SUM.append('   Game.dll sha256 = %s（探针逐跑断言同值）' % DLL_SHA)

# ---------------- 1 静态面 ----------------
SUM.append('')
SUM.append('1. 静态面')

e8_host = scan_e8(HOST)
check('e8_host', e8_host == [0x6F12F467, 0x6F182199, 0x6F18242B], 'got %s' % hx(e8_host))
SUM.append('① FUN_6f12f3b0（精灵路相机宿主）E8 全谱恰 3 站＝%s' % hx(e8_host))
SUM.append('   （0x6f12f467∈FUN_6f12f410＝第 62 轮已判不可达体〔两角度成基调〕；两精灵全量体站为在用站）')

e8_f7e0 = scan_e8(F7E0)
check('e8_f7e0', e8_f7e0 == [0x6F1822E8, 0x6F1825BD, 0x6F1826B0, 0x6F1827E6, 0x6F76385A], 'got %s' % hx(e8_f7e0))
SUM.append('② FUN_6f12f7e0（带渲染路相机宿主＝事件带链头）E8 全谱恰 5 站＝%s' % hx(e8_f7e0))
SUM.append('   精灵家族四站 0x6f1822e8/0x6f1825bd∈全量体、0x6f1826b0/0x6f1827e6∈轻量体＋带渲染已知站')
SUM.append('   0x6f76385a∈FUN_6f7637e0＝第 62 轮事实㉚「带渲染每条目」caller 清单精化（四站语义本窗新钉）')

e8_copy = scan_e8(COPY33)
check('e8_copy33', e8_copy == [0x6F182102, 0x6F182345, 0x6F18265F, 0x6F182795, 0x6F76C877], 'got %s' % hx(e8_copy))
e8_scale = scan_e8(ROWSCALE)
check('e8_rowscale_has_two_draw_sites', 0x6F182287 in e8_scale and 0x6F182519 in e8_scale,
      'got %s' % hx(e8_scale))
SUM.append('③ FUN_6f137170（3×3 拷贝/清平移）E8 全谱恰 5 站＝%s（含两轻量体站 0x6f18265f/0x6f182795）' % hx(e8_copy))
SUM.append('   FUN_6f1ab240（行×s 平移不动）E8 含两全量体站 0x6f182287/0x6f182519（全谱 %d 站）' % len(e8_scale))

for body in (MINI, UBER, LMINI, LUBER):
    refs = dword_refs(body)
    check('vt_refs_%08x' % body, len(refs) == 2, 'got %s' % hx(refs))
check('vt_slots', dword_refs(MINI) == [0x6F964700, 0x6F9648E0] and dword_refs(UBER) == [0x6F9647C8, 0x6F964868]
      and dword_refs(LMINI) == [0x6F964704, 0x6F9648E4] and dword_refs(LUBER) == [0x6F9647CC, 0x6F96486C],
      'Mini %s Uber %s LMini %s LUber %s' % (hx(dword_refs(MINI)), hx(dword_refs(UBER)),
                                             hx(dword_refs(LMINI)), hx(dword_refs(LUBER))))
nm_mini, nm_uber = rtti_name(VT_MINI), rtti_name(VT_UBER)
check('rtti_mini', nm_mini == '.?AVCSpriteMini_@@', 'got %r' % nm_mini)
check('rtti_uber', nm_uber == '.?AVCSpriteUber_@@', 'got %r' % nm_uber)


def vt_dwords(vt_base, n=8):
    off = va2off(vt_base)
    return list(struct.unpack_from('<%dI' % n, DATA, off))


vt_mini, vt_uber = vt_dwords(VT_MINI, 6), vt_dwords(VT_UBER, 6)
check('vt_mini_slots', vt_mini[3] == MINI and vt_mini[4] == LMINI, 'got %s' % hx(vt_mini))
check('vt_uber_slots', vt_uber[3] == UBER and vt_uber[4] == LUBER, 'got %s' % hx(vt_uber))
SUM.append('④ 精灵四体族（RTTI 定谳）＝CSpriteMini_/CSpriteUber_ × 全量/轻量：')
SUM.append('   CSpriteMini_（vt 基 0x6f9646f4·COL 0x6fa743b0）slot3=FUN_6f1820c0（全量）slot4=FUN_6f1825e0（轻量）')
SUM.append('   CSpriteUber_（vt 基 0x6f9647bc·COL 0x6fa7445c＝事实㉙「0x6f9647bc 槽 3」对合）slot3=FUN_6f182300')
SUM.append('   （全量）slot4=FUN_6f1826c0（轻量）；每体恰 2 dword 引用＝主虚表＋副虚表成对')
SUM.append('   （Mini {0x6f964700,0x6f9648e0}／Uber {0x6f9647c8,0x6f964868}／轻 Mini {0x6f964704,0x6f9648e4}／')
SUM.append('    轻 Uber {0x6f9647cc,0x6f96486c}——副表对内亦为 全量@N·轻量@N+4 相邻形）')

p_mini = [0x6F1820FB, 0x6F182102, 0x6F182107, 0x6F182112, 0x6F18211C, 0x6F182121, 0x6F182199]
pin(p_mini[0], 'lea eax, [edi + 0x64]')
pin(p_mini[1], 'call 0x6f137170')
pin(p_mini[2], 'movq xmm0, qword ptr [edi + 0x88]')
pin(p_mini[3], 'mov eax, dword ptr [edi + 0x90]')
pin(p_mini[4], 'movq qword ptr [ebp - 0x34], xmm0')
pin(p_mini[5], 'mov dword ptr [ebp - 0x2c], eax')
pin(p_mini[6], 'call 0x6f12f3b0')
p_uber = [0x6F18233B, 0x6F182345, 0x6F18234A, 0x6F182355, 0x6F18235F, 0x6F182364, 0x6F18242B]
pin(p_uber[0], 'lea eax, [edi + 0x108]')
pin(p_uber[1], 'call 0x6f137170')
pin(p_uber[2], 'movq xmm0, qword ptr [edi + 0xc0]')
pin(p_uber[3], 'mov eax, dword ptr [edi + 0xc8]')
pin(p_uber[4], 'movq qword ptr [ebp - 0x34], xmm0')
pin(p_uber[5], 'mov dword ptr [ebp - 0x2c], eax')
pin(p_uber[6], 'call 0x6f12f3b0')
SUM.append('⑤ 生产段站级钉（全量两体）：FUN_6f137170(&栈矩阵[ebp-0x58], &精灵+0x64/+0x108)→movq 平移双浮点')
SUM.append('   [ebp-0x34]←[精灵+0x88/+0xc0]＋[ebp-0x2c]←[精灵+0x90/+0xc8]（矩阵 12 浮点＝{9×3×3, 3×位置}）')
SUM.append('   →FUN_6f12f3b0(ECX=[精灵+0x20] owner, EDX=&栈矩阵) 站 0x6f182199/0x6f18242b')

t_mini = walk(MINI)
pin(0x6F182245, 'movdqu xmm0, xmmword ptr [ebp - 0x58]')
pin(0x6F18224E, 'movdqu xmmword ptr [ebp - 0x88], xmm0')
pin(0x6F182270, 'movss xmm0, dword ptr [edi + 0x94]')
pin(0x6F182287, 'call 0x6f1ab240')
pin(0x6F1822AB, 'call 0x6f12f0a0')
pin(0x6F1822E8, 'call 0x6f12f7e0')
check('mini_ret16', any(a >= 0x6F1822ED and t.startswith('ret0x10') for a, t, _ in t_mini), '')
pin(0x6F1824D7, 'movdqu xmm0, xmmword ptr [ebp - 0x58]')
pin(0x6F182502, 'movss xmm0, dword ptr [edi + 0xe8]')
pin(0x6F182519, 'call 0x6f1ab240')
pin(0x6F18253D, 'call 0x6f12f0a0')
pin(0x6F1825BD, 'call 0x6f12f7e0')
t_uber = walk(UBER)
check('uber_ret16', any(a >= 0x6F1825C2 and t.startswith('ret0x10') for a, t, _ in t_uber), '')
SUM.append('⑥ 尾段站级钉（全量两体）：movdqu×3 拷 [ebp-0x58]→[ebp-0x88]→FUN_6f1ab240（行×[精灵+0x94]³ Mini')
SUM.append('   ／[精灵+0xe8]³ Uber·平移行不动）→FUN_6f12f0a0(ECX=owner, EDX=&带基, 栈=(尺度,&eye,&target))')
SUM.append('   站 0x6f1822ab/0x6f18253d→门 |栈arg|≥2^-22→FUN_6f12f7e0(ECX=owner, EDX=&裸栈矩阵) 站')
SUM.append('   0x6f1822e8/0x6f1825bd；两体尾 ret 0x10；Uber 尾另有 [edi+0x74]≥0 支 FUN_6f12f4c0 站 0x6f182580')

th_c = walk(COPY33, 64)
E = lambda s: s.replace(' ', '')
dtxt = lambda v: ('%d' % v) if v < 10 else ('0x%x' % v)
check('copy33_form', len(th_c) == 27 and th_c[-1][1] == 'ret4'
      and th_c[0][1] == 'pushebp', 'len %d tail %r head %r' % (len(th_c), th_c[-1][1], th_c[0][1]))
copy_ok = True
for k in range(9):
    src = '[edx]' if k == 0 else '[edx+%s]' % dtxt(4 * k)
    dst = '[ecx]' if k == 0 else '[ecx+%s]' % dtxt(4 * k)
    copy_ok = copy_ok and th_c[3 + 2 * k][1] == E('mov eax, dword ptr %s' % src) \
        and th_c[4 + 2 * k][1] == E('mov dword ptr %s, eax' % dst)
copy_ok = copy_ok and th_c[21][1] == E('mov eax, ecx') \
    and th_c[22][1] == E('mov dword ptr [ecx + 0x24], 0') \
    and th_c[23][1] == E('mov dword ptr [ecx + 0x28], 0') and th_c[24][1] == E('mov dword ptr [ecx + 0x2c], 0')
check('copy33_seq', copy_ok, '')
ts_c = walk(ROWSCALE, 64)
check('rowscale_form', len(ts_c) == 34 and ts_c[-1][1] == 'ret4', 'len %d tail %r' % (len(ts_c), ts_c[-1][1]))
rs_ok = all(any(t.startswith('movss') and t.split(',', 1)[0].endswith(
                E('dword ptr [ecx]' if off == 0 else 'dword ptr [ecx + %s]' % dtxt(off)))
                for _, t, _ in ts_c)
            for off in (0x0, 0x4, 0x8, 0xc, 0x10, 0x14, 0x18, 0x1c, 0x20))
rs_ok = rs_ok and all(any(('[eax]' if s_off == 0 else '[eax+%s]' % dtxt(s_off)) in t
                          for _, t, _ in ts_c) for s_off in (0x0, 0x4, 0x8))
rs_ok = rs_ok and not any('[ecx+0x24]' in t or '[ecx+0x28]' in t or '[ecx+0x2c]' in t
                          for _, t, _ in ts_c)
check('rowscale_seq', rs_ok, '')
SUM.append('⑦ 辅助体全形钉：FUN_6f137170 27 条 ret 4＝[edx+k×4]→[ecx+k×4] k=0..8（3×3 拷贝）＋[ecx+0x24/28/2c]')
SUM.append('   三清（平移）＝矩阵 12 浮点布局定谳；FUN_6f1ab240 34 条 ret 4＝{f0-2}×s0/{f3-5}×s1/{f6-8}×s2、')
SUM.append('   平移三浮点零触碰（ECX=矩阵, 栈=&s）')

check('gate_eps', abs(f32(0x6F95A884) - 2.0 ** -22) < 1e-15, 'got %r' % f32(0x6F95A884))
check('gate_zero', f32(0x6F950D84) == 0.0, 'got %r' % f32(0x6F950D84))
check('gate_k', f32(0x6F95668C) == 1000.0, 'got %r' % f32(0x6F95668C))
check('abs_mask', DATA[va2off(0x6F95A890):va2off(0x6F95A890) + 16]
      == bytes.fromhex('ffffffffffffff7fffffffffffffff7f'), '')
SUM.append('⑧ 门常数：0x6f95a884=2.3841858e-07（=2^-22，与契约 9 |v|²<2⁻²² 同族）、0x6f950d84=0.0f')
SUM.append('   （四体门语义同一＝|栈arg|≥2^-22）、0x6f95668c=1000.0f（可见度索引乘子）、0x6f95a890=abs 掩码')

for body, name in ((LMINI, 'lmini'), (LUBER, 'luber')):
    body_ins = walk(body, 256)
    tgts = set()
    for a, t, _ in body_ins:
        if t.startswith('call 0x'):
            tgts.add(int(t.split()[1], 16))
    bad = tgts & {HOST, F0A0, SUBMIT0}
    check('%s_no_full_calls' % name, not bad, 'got %s' % hx(sorted(bad)))
pin(0x6F182658, 'lea eax, [esi + 0x64]')
pin(0x6F18265F, 'call 0x6f137170')
pin(0x6F182672, 'movq qword ptr [ebp - 0xc], xmm0')
pin(0x6F182684, 'mov dword ptr [ebp - 4], eax')
pin(0x6F1826B0, 'call 0x6f12f7e0')
pin(0x6F18278B, 'lea eax, [esi + 0x108]')
pin(0x6F182795, 'call 0x6f137170')
pin(0x6F1827A8, 'movq qword ptr [ebp - 0xc], xmm0')
pin(0x6F1827BA, 'mov dword ptr [ebp - 4], eax')
pin(0x6F1827E6, 'call 0x6f12f7e0')
SUM.append('⑨ 轻量两体（FUN_6f1825e0/FUN_6f1826c0）＝生产（+0x64/+0x108 与 +0x88·+0x90/+0xc0·+0xc8→')
SUM.append('   [ebp-0x30]/[ebp-0xc]/[ebp-4]）＋FUN_6f12f7e0 直达（ret 4）；体级零 FUN_6f12f3b0/FUN_6f12f0a0/')
SUM.append('   FUN_6f139ae0 调用（负钉）；Uber 轻量体同有 [esi+0x94] 分支 FUN_6f12fb80/FUN_6f12f500')

sub_ins = walk(SUBMIT0, 256)
store_edi = [a for a, t, _ in sub_ins
             if t.split(' ', 1)[0] in ('mov', 'movss', 'movq', 'movups', 'movdqu', 'add', 'sub', 'and', 'or', 'xor')
             and '[edi' in t.split(' ', 1)[1].split(',', 1)[0]]
check('submit0_matrix_readonly', not store_edi, 'store-through-edi at %s' % hx(store_edi))
pin(0x6F139B53, 'cmp dword ptr [ebp + 8], 0')
pin(0x6F139B57, 'je 0x6f139c08')
pin(0x6F139C08, 'pop edi')
pin(0x6F139C09, 'xor eax, eax')
pin(0x6F139C0F, 'ret 4')
SUM.append('⑩ FUN_6f139ae0 替身合法性钉：push-0 路径 0x6f139b53 cmp [ebp+8],0→je 0x6f139c08→xor eax,eax')
SUM.append('   ret 4（返 0）；体级零 [edi] 目的存储＝对宿主矩阵只读（读侧 movdqu 仅 0x6f139b90-ba8 非零支）')

# ---------------- 2 执行面 ----------------
SUM.append('')
SUM.append('2. 执行面（uc_emu32 真字节；替身＝62 轮同款旁支清单）')

EYE, TGT = (100.0, 200.0, 300.0), (30.0, 40.0, 50.0)
M33_MINI = [1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 8.5, 9.5]
M33_UBER = [11.5, 12.5, 13.5, 14.5, 15.5, 16.5, 17.5, 18.5, 19.5]
POS_MINI = (10.25, -11.5, 12.75)
POS_UBER = (20.5, -21.25, 22.125)
SC_MINI, SC_UBER = 2.0, 3.5
LPOS_MINI = (31.25, -32.5, 33.75)
LPOS_UBER = (41.5, -42.25, 43.125)


def scaled(m33, s):
    return [v * s for v in m33]


def new_machine():
    m = uc.Machine(DLL)
    m.mu.mem_map(0, 0x1000)          # SEH 序言 fs:[0] 0 页承接
    rec = {'host': [], 'f0a0': [], 'f7e0': [], 'ub_a': 0, 'ub_b': 0, 'snd': 0, 'update': 0,
           'copy33': 0, 'lup': 0, 'rel': 0}

    def h_host(mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        rec['host'].append((ecx, edx, mm.rf(edx, 12)))
        return 0, 0

    def h_f0a0(mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        eye_p, tgt_p = mm.r32(ab + 4), mm.r32(ab + 8)
        rec['f0a0'].append((ecx, edx, mm.rf(edx, 12), mm.rf(ab, 1)[0], eye_p, tgt_p,
                            mm.rf(eye_p, 3), mm.rf(tgt_p, 3)))
        return 3, 0

    def h_f7e0(mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        rec['f7e0'].append((ecx, edx, mm.rf(edx, 12)))
        return 0, 0

    def h_camget(mm, ab):
        tr = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        mm.wf(mm.r32(ab), *(EYE if tr == 7 else TGT))
        return 1, 0

    def bump(key):
        def h(mm, ab):
            rec[key] = rec[key] + 1
            return 0, 0
        return h

    m.add_func_hook(HOST, h_host)
    m.add_func_hook(F0A0, h_f0a0)
    m.add_func_hook(F7E0, h_f7e0)
    m.add_func_hook(CAMGET, h_camget)
    m.add_func_hook(SUBMIT0, lambda mm, ab: (1, 1))
    for a in (VIS1, VIS2, VIS3):
        m.add_func_hook(a, lambda mm, ab: (0, 1))
    m.add_func_hook(UB_A, lambda mm, ab: (rec.__setitem__('ub_a', rec['ub_a'] + 1), (1, 0))[1])
    m.add_func_hook(UB_B, lambda mm, ab: (rec.__setitem__('ub_b', rec['ub_b'] + 1), (1, 0))[1])
    m.add_func_hook(SND, lambda mm, ab: (rec.__setitem__('snd', rec['snd'] + 1), (2, 0))[1])
    m.add_func_hook(CAMLUP_A, bump('lup'))
    m.add_func_hook(CAMLUP_B, bump('lup'))
    m.add_func_hook(REL, bump('rel'))
    m.add_site_hook(UPDATE, lambda mm: rec.__setitem__('update', rec['update'] + 1))
    m.add_site_hook(COPY33, lambda mm: rec.__setitem__('copy33', rec['copy33'] + 1))
    return m, rec


def make_sprite(m, owner, variant, m33, pos, scale_f, word2c):
    sp = m.alloc(0x200)              # alloc 清零
    m.w32(sp + 0x20, owner)          # [精灵+0x20]=owner（ esi 来源）
    m.w32(sp + 0x1c, 0)              # 子精灵表空→FUN_6f18f030 真字节空跑
    m.w32(sp + 0x28, 0)              # 无 0x10000/0x20000/0x40000 旗→FUN_6f12ef70 门支
    m.w32(sp + 0x2c, word2c)         # word 0x2c（≠-2 不走 FUN_6f183a30；Uber 支符号取值）
    m.w32(sp + 0x94, fbits(scale_f))  # Mini 尺度；Uber 体兼 [edi+0x94]≠0 分支选择
    if variant == 'mini':
        m.wf(sp + 0x64, *m33)        # Mini 面 3×3（+0x64..+0x87——与 Uber 面 [+0x74] 门互斥）
        m.wf(sp + 0x88, *pos)
    else:
        m.w32(sp + 0x74, 0xFFFFFFFF)  # Uber 尾 [edi+0x74]≥0 支关闭（FUN_6f12f4c0 不触）
        m.wf(sp + 0xa0, 0.4)
        m.wf(sp + 0x190, 0.8)
        m.wf(sp + 0xc0, *pos)         # Uber 平移位
        m.wf(sp + 0xe8, scale_f)
        m.wf(sp + 0x108, *m33)
    return sp


def run(body, variant, m33, pos, scale_f, word2c, arg, argc):
    m, rec = new_machine()
    owner = m.alloc(0x100)
    m.w32(owner + 0x9c, m.alloc(0x40))
    sp = make_sprite(m, owner, variant, m33, pos, scale_f, word2c)
    args = [arg] + [owner] * (argc - 1)
    eax, _ = m.call(body, args=tuple(fbits(a) if isinstance(a, float) else a for a in args),
                    ecx=sp, edx=owner)
    return m, rec, sp, owner, eax


# ---- Mini 全量（arg=0.5：门开） ----
m1, rec1, sp1, owner1, eax1 = run(MINI, 'mini', M33_MINI, POS_MINI, SC_MINI, 3, 0.5, 4)
planted_mini = list(M33_MINI) + list(POS_MINI)
check('x_mini_host_ecx', rec1['host'] and rec1['host'][0][0] == owner1, '')
check('x_mini_host_mat', rec1['host'] and same_bits(rec1['host'][0][2], planted_mini),
      'got %r' % (rec1['host'][0][2] if rec1['host'] else None))
check('x_mini_f0a0_mat', rec1['f0a0'] and same_bits(rec1['f0a0'][0][2], scaled(M33_MINI, SC_MINI) + list(POS_MINI)),
      'got %r' % (rec1['f0a0'][0][2] if rec1['f0a0'] else None))
check('x_mini_f0a0_args', rec1['f0a0'] and abs(rec1['f0a0'][0][3] - SC_MINI) < 1e-6
      and same_bits(rec1['f0a0'][0][6], EYE) and same_bits(rec1['f0a0'][0][7], TGT), '')
check('x_mini_f7e0_mat', rec1['f7e0'] and same_bits(rec1['f7e0'][0][2], planted_mini),
      'got %r' % (rec1['f7e0'][0][2] if rec1['f7e0'] else None))
check('x_mini_f7e0_ecx', rec1['f7e0'] and rec1['f7e0'][0][0] == owner1, '')
check('x_mini_eax', eax1 == 1, 'got %r' % eax1)
check('x_mini_flags', m1.r32(sp1 + 0x28) == 0x200000, 'got 0x%08x' % m1.r32(sp1 + 0x28))
check('x_mini_real_bodies', rec1['update'] == 1 and rec1['copy33'] == 1,
      'update %d copy33 %d' % (rec1['update'], rec1['copy33']))
check('x_mini_lup_zero', rec1['lup'] == 0 and rec1['rel'] == 0 and rec1['snd'] == 0, '')
SUM.append('① CSpriteMini_ 全量体 FUN_6f1820c0（arg=0.5·真字节跑）：FUN_6f12f3b0 实收 (ECX=owner,')
SUM.append('   EDX 12 浮点＝{9×3×3, 3×位置} 位级)；FUN_6f12f0a0 实收带基＝行×2.0/平移不动（真 FUN_6f1ab240')
SUM.append('   跑出）＋栈参 (尺度=2.0, &eye, &target) 且 eye/target 内容＝CAMGET 替身所写（轨 #7/#8 链闭）；')
SUM.append('   FUN_6f12f7e0 实收 (ECX=owner, EDX＝裸矩阵·与带基不同位级)；副作用 [精灵+0x28]|=0x200000、')
SUM.append('   返 eax=FUN_6f139ae0 替身值（经 [ebp-0x1c] 回读）；FUN_6f18f030/FUN_6f137170 真跑恰 1')

# ---- Mini 全量（arg=0.0：门闭反例） ----
m2, rec2, sp2, owner2, eax2 = run(MINI, 'mini', M33_MINI, POS_MINI, SC_MINI, 3, 0.0, 4)
check('x_gate_zero_f7e0', len(rec2['f7e0']) == 0, 'got %d' % len(rec2['f7e0']))
check('x_gate_zero_host_f0a0', len(rec2['host']) == 1 and len(rec2['f0a0']) == 1,
      'host %d f0a0 %d' % (len(rec2['host']), len(rec2['f0a0'])))
SUM.append('② 门反例（同体 arg=0.0）：FUN_6f12f7e0 零调用、FUN_6f12f3b0/FUN_6f12f0a0 照常各 1')
SUM.append('   ＝|栈arg|≥2^-22 门语义执行级定谳（宿主矩阵生产/提交不受 arg 门控）')

# ---- Uber 全量 ----
m3, rec3, sp3, owner3, eax3 = run(UBER, 'uber', M33_UBER, POS_UBER, SC_UBER, 5, 0.5, 4)
planted_uber = list(M33_UBER) + list(POS_UBER)
check('x_uber_host_ecx', rec3['host'] and rec3['host'][0][0] == owner3, '')
check('x_uber_host_mat', rec3['host'] and same_bits(rec3['host'][0][2], planted_uber),
      'got %r' % (rec3['host'][0][2] if rec3['host'] else None))
check('x_uber_f0a0_mat', rec3['f0a0'] and same_bits(rec3['f0a0'][0][2], scaled(M33_UBER, SC_UBER) + list(POS_UBER)),
      'got %r' % (rec3['f0a0'][0][2] if rec3['f0a0'] else None))
check('x_uber_f0a0_args', rec3['f0a0'] and abs(rec3['f0a0'][0][3] - SC_UBER) < 1e-6
      and same_bits(rec3['f0a0'][0][6], EYE) and same_bits(rec3['f0a0'][0][7], TGT), '')
check('x_uber_f7e0_mat', rec3['f7e0'] and same_bits(rec3['f7e0'][0][2], planted_uber),
      'got %r' % (rec3['f7e0'][0][2] if rec3['f7e0'] else None))
check('x_uber_branch', rec3['ub_b'] == 1 and rec3['ub_a'] == 0 and rec3['snd'] == 0,
      'ub_b %d ub_a %d snd %d' % (rec3['ub_b'], rec3['ub_a'], rec3['snd']))
check('x_uber_eax', eax3 == 1, 'got %r' % eax3)
check('x_uber_real_bodies', rec3['update'] == 1 and rec3['copy33'] == 1, '')
SUM.append('③ CSpriteUber_ 全量体 FUN_6f182300（arg=0.5·真字节跑）：生产源 +0x108/平移 +0xc0·+0xc8 实收同构')
SUM.append('   （FUN_6f12f3b0 位级 {9×3×3, 3×位置}；FUN_6f12f0a0 带基＝行×3.5；FUN_6f12f7e0＝裸矩阵）；')
SUM.append('   [edi+0x94]≠0 支取 FUN_6f12f500（替身 1 次）/FUN_6f12fb80 与 FUN_6f12f4c0 零触；返 eax=1')

# ---- 轻量两体 ----
m4, rec4, sp4, owner4, eax4 = run(LMINI, 'mini', M33_MINI, LPOS_MINI, SC_MINI, 3, 0.5, 1)
m5, rec5, sp5, owner5, eax5 = run(LUBER, 'uber', M33_UBER, LPOS_UBER, SC_UBER, 5, 0.5, 1)
check('x_lmini_f7e0', rec4['f7e0'] and rec4['f7e0'][0][0] == owner4
      and same_bits(rec4['f7e0'][0][2], list(M33_MINI) + list(LPOS_MINI)),
      'got %r' % (rec4['f7e0'][0][2] if rec4['f7e0'] else None))
check('x_lmini_no_host', len(rec4['host']) == 0 and len(rec4['f0a0']) == 0 and rec4['copy33'] == 1,
      'host %d f0a0 %d copy33 %d' % (len(rec4['host']), len(rec4['f0a0']), rec4['copy33']))
check('x_luber_f7e0', rec5['f7e0'] and rec5['f7e0'][0][0] == owner5
      and same_bits(rec5['f7e0'][0][2], list(M33_UBER) + list(LPOS_UBER)),
      'got %r' % (rec5['f7e0'][0][2] if rec5['f7e0'] else None))
check('x_luber_no_host', len(rec5['host']) == 0 and len(rec5['f0a0']) == 0 and rec5['copy33'] == 1
      and rec5['ub_b'] == 1, 'host %d f0a0 %d copy33 %d ub_b %d'
      % (len(rec5['host']), len(rec5['f0a0']), rec5['copy33'], rec5['ub_b']))
SUM.append('④ 轻量两体（FUN_6f1825e0/FUN_6f1826c0·真字节跑）：FUN_6f12f7e0 实收 (ECX=owner, EDX＝')
SUM.append('   {3×3, 位置} 位级)；FUN_6f12f3b0/FUN_6f12f0a0 零命中（执行级证实负钉）；FUN_6f137170 真跑恰 1；')
SUM.append('   Uber 轻量体 [esi+0x94]≠0 支 FUN_6f12f500 替身 1 次')
SUM.append('')
SUM.append('⑤ 替身清单（只落旁支）：FUN_6f139ae0→(argc1,eax1)〔第 62 轮同款·push-0 只读已钉〕、')
SUM.append('   FUN_6f12ee90/faa0/ef70→可见度门放行(eax=1)、FUN_6f18ea90→轨 #7/#8 写已知向量、')
SUM.append('   FUN_6f12fb80/f500/f4c0→Uber 分支替身、FUN_6f133600/353540·FUN_6f04f1a0→arg2≠0 路径零触。')
SUM.append('   真字节跑＝体入口至尾 ret 全程（生产段/拷贝段/FUN_6f137170/FUN_6f1ab240/FUN_6f18f030 无替身）。')
SUM.append('')
SUM.append('裁定（登记面见 docs/evidence/e0302.md 增补）：未决 14 闭合＝两全量体生产栈矩阵执行级')
SUM.append('   {9×3×3 拷贝, 3×精灵位置} 与 FUN_6f12f3b0(ECX=[精灵+0x20], EDX=&栈矩阵) 实参证毕；')
SUM.append('   勘误候选＝第 62 轮事实㉚ FUN_6f12f7e0 caller 清单（带渲染每条目）精化为 全谱 5 站')
SUM.append('   ＝带渲染 1＋精灵家族 4（宿主矩阵＝裸生产矩阵·非带基·门 |arg|≥2^-22）——登记不翻原文。')
SUM.append('')
SUM.append('FAILS: %s' % ('; '.join(FAILS) if FAILS else '(none)'))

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
