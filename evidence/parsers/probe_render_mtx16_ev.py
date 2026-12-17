#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx16_ev.py — RENDER-MTX16-EV 零桥探针（worldrender 台账 w44 第 142 轮）。

任务面＝第 141 轮（RENDER-MTX15-EV）沿留③＋第 140 轮沿留②③按需件（③⑤；①⑥运行期、
②模型装载域、④e0326/e0303 域件不取）：

关键定谳（登记面 docs/evidence/e0302.md 增补节·事实 89）：
  - 沿留③ 0x6f785b30＝查库命中即闭：克隆工厂 FUN_6f785b30 体级全表已在档（第 126 轮
    L835·extent [0x6f785b30,0x6f785bdf) 64 条＋11 call 站）；前置哨兵体 FUN_6f775c50
    `cmp eax,1` 计数>1 臂尾跳 0x6f785b30＝**计数>1 → 克隆 CAnim**（≤1 臂尾跳 0x6f04f200
    ＝TRef 引用获取）——本刀复钉零漂移＋语义登记。
  - 沿留⑤a 0x6f777d40＝CAnimData 旗 byte getter 微体：3 条 [0x6f777d40,0x6f777d4b)
    11B (ecx=CAnim 动画对象)→eax=byte [[ecx+0x44]+0xb8]＝读 CAnimData 数据段 +0xb8 旗；
    callers 恰 2（双 wrap·test al,4）；旗域写站恰 1＝CAnimData ctor 0x6f781300
    （RTTI .?AVCAnimData@@·vt 0x6fa5d008·无序言直起）清零站 0x6f78146d；读站恰 1。
  - 沿留⑤a 0x6f04f1a0＝查库命中即闭：通用引用计数释放成员已在档（e0017 事实B）。
  - 沿留⑤a 0x6f776890 系标签访问桩＝四微体 {0x6f776890→'.?AUCAnimObjBlendStatus@@'，
    0x6f7768a0→'.?AV?$TSExplicitList@UANIMHASH@@$0?CCCCCCCD@@@'，0x6f7768b0/0x6f7768c0
    →0xfffffffe} 各 2 条 6B mov eax,<imm>;ret·rel32+imm32 全段零引用＝死码候选。
  - 沿留⑤b 0x6f779990＝CVariations 带重建体：87 条 [0x6f779990,0x6f779a75) 229B ret 4
    SEH 体 (ecx=容器头·arg1=n)：旧带 0x6f771b16（dtor 0x6f777690·stride 0xc·基-4 计数
    头·'delete[]' tag）→n==0 [ecx]=0 出口→Storm #401 包装 0x6f120628 分配 0xc*n+4
    （标签 .?AUCVariations@@）→头计数 [eax]=n→逐元素 ctor 0x6f7773a0（0x6f771ab4·
    {+0=0,+4=0,+8=0xff}）→[ecx]=eax+4；caller 恰 3＝{0x6f785373∈SEQ 步〔ds+8 重建〕，
    0x6f778474∈FUN_6f778420〔SEH 体同形重建〕，0x6f779bcb∈FUN_6f779bc0〔Reserve 包装〕}；
    「双分配语义面」＝SEQ 步内两条带分配成对（0x6f788060 [esi+8] 16B 带＋本体 [ds+8]
    12B 带）＋体自身旧带释放/新带分配对偶。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/E9/imm32 引用扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx16_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx16-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx16-ev/（recon1–4）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx16-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []

FLAG4 = 0x6f777d40       # CAnimData 旗 byte getter（本刀新定谳）
PRECHK = 0x6f775c50      # 前置哨兵体（R141 既档·尾跳复钉）
CLONE = 0x6f785b30       # 克隆工厂（第 126 轮既档·沿留③查库命中）
REBUILD = 0x6f779990     # CVariations 带重建体（本刀新定谳）
SEQSTEP = 0x6f7852b0     # SEQ 装配步（own-body 本刀新转录·e0303 L286 调用形既档）
REBHOST = 0x6f778420     # 重建臂 SEH 宿主（caller 1）
RESWRAP = 0x6f779bc0     # Reserve 包装（caller 2）
CDTOR = 0x6f781300       # CAnimData ctor（无序言直起·RTTI 正名）
ELEM_CTOR = 0x6f7773a0   # CVariations 元素 ctor 回调
ELEM_DTOR = 0x6f777690   # CVariations 元素 dtor 回调
STUB1, STUB2, STUB3, STUB4 = 0x6f776890, 0x6f7768a0, 0x6f7768b0, 0x6f7768c0
SEQGET = 0x6f777d50      # 序列数 getter（旗检体姊妹）
SEQPRED = 0x6f777d60     # 有序列谓词（旗检体姊妹）
VT_CD = 0x6fa5d008       # CAnimData vtable
COL_CD = 0x6facc860      # CAnimData complete object locator
TAG_BLEND = 0x6fbb4b90   # '.?AUCAnimObjBlendStatus@@'
TAG_TSLIST = 0x6fbb4c14  # TSExplicitList<ANIMHASH> tag
TAG_VAR = 0x6fbb4ca0     # '.?AUCVariations@@'
TAG_I = 0x6fb7b868       # '.I'
TAG_E = 0x6fb7a8b4       # '.E'
TAG_AH = 0x6fbb4bfc      # '.?AUANIMHASH@@'
TAG_DEL = 0x6f9565dc     # 'delete[]'
STORM401 = 0x6f120628    # Storm #401 分配包装（e0053/AUDIO-TAIL75 在档语境）


def check(name, ok, detail=''):
    if ok:
        PASS.append(name)
    else:
        FAILS.append('%s %s' % (name, detail))


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, 'rb') as fh:
        h.update(fh.read())
    return h.hexdigest()


# ---- helpers begin ----
DATA = open(DLL, 'rb').read()


def pe_sections(buf):
    e = struct.unpack_from('<I', buf, 0x3C)[0]
    nsec = struct.unpack_from('<H', buf, e + 6)[0]
    optsz = struct.unpack_from('<H', buf, e + 20)[0]
    base = struct.unpack_from('<I', buf, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = buf[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b'\0').decode('ascii', 'replace')
        vsize, va, rsize, raw = struct.unpack_from('<IIII', s, 8)
        secs.append((name, base + va, vsize, raw, rsize))
    return secs


SECS = pe_sections(DATA)
TEXT_VA, TEXT_VSIZE, TEXT_RAW, TEXT_RS = SECS[0][1], SECS[0][2], SECS[0][3], SECS[0][4]
TEXT = DATA[TEXT_RAW:TEXT_RAW + min(TEXT_VSIZE, TEXT_RS)]
RDATA_VA, RDATA_VSIZE, RDATA_RAW, RDATA_RS = SECS[1][1], SECS[1][2], SECS[1][3], SECS[1][4]
RDATA = DATA[RDATA_RAW:RDATA_RAW + min(RDATA_VSIZE, RDATA_RS)]
DSEC_VA, DSEC_VSIZE, DSEC_RAW, DSEC_RS = SECS[2][1], SECS[2][2], SECS[2][3], SECS[2][4]
DSEC = DATA[DSEC_RAW:DSEC_RAW + min(DSEC_VSIZE, DSEC_RS)]


def va2off(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit('VA 0x%x not mapped' % va)


def cbytes(va, n):
    o = va2off(va)
    return DATA[o:o + n]


def cstrz(va, maxlen=80):
    o = va2off(va)
    e = DATA.index(b'\0', o)
    return DATA[o:min(e, o + maxlen)]


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def disasm(entry, limit=8192):
    off = va2off(entry)
    code = DATA[off:off + limit]
    ins = []
    for i in MD.disasm(code, entry):
        ins.append((i.address, i.size, i.mnemonic, i.op_str, i.bytes.hex()))
        if i.mnemonic == 'ret':
            k = i.address - entry + i.size
            nxt = code[k:k + 3]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
        if i.mnemonic == 'jmp':
            k = i.address - entry + i.size
            if code[k:k + 1] == b'\xcc':
                break  # tail-jmp body (R141 prechk / audio-tail74 4360 precedent)
    return ins


def extent(ins):
    return ins[-1][0] + ins[-1][1]


def expect_ins(ins, addr, want, name):
    got = None
    for (a, sz, m, o, hx) in ins:
        if a == addr:
            got = ('%s %s' % (m, o)).rstrip()
            break
    check(name, got == want, 'at 0x%x got %r want %r' % (addr, got, want))


def expect_call(ins, addr, want, name):
    got = None
    for (a, sz, m, o, hx) in ins:
        if a == addr:
            got = o
            break
    check(name, got == '0x%x' % want, 'at 0x%x got %r want 0x%x' % (addr, got, want))


def expect_pinned(entry, name, n_ins, end_addr):
    ins = disasm(entry)
    ok = len(ins) == n_ins and extent(ins) == end_addr
    check(name, ok, 'ins=%d end=0x%x' % (len(ins), extent(ins)))
    return ins


def rel32_map():
    m = {}
    for op in (b'\xe8', b'\xe9'):
        i = 0
        while True:
            j = TEXT.find(op, i)
            if j < 0 or j + 5 > len(TEXT):
                break
            rel = struct.unpack_from('<i', TEXT, j + 1)[0]
            m.setdefault(TEXT_VA + j + 5 + rel, []).append((TEXT_VA + j, op[:1].hex()))
            i = j + 1
    return m


RM = rel32_map()


def scan_rel32(target):
    return sorted(RM.get(target, []))


def scan_imm32(target):
    out = []
    pat = struct.pack('<I', target)
    for name, buf, sva in (('text', TEXT, TEXT_VA), ('rdata', RDATA, RDATA_VA), ('data', DSEC, DSEC_VA)):
        j = buf.find(pat)
        while j >= 0:
            out.append((name, sva + j))
            j = buf.find(pat, j + 1)
    return out


def band_byte_scan(lo, hi, disp, want_c6_imm=None):
    """动画带内 [reg+disp] byte 形扫描：C6 80..87+disp32+imm8 与 88 80..87+disp32。"""
    hits = []
    for i in range(len(TEXT) - 9):
        va = TEXT_VA + i
        if not (lo <= va < hi):
            continue
        b = TEXT[i:i + 9]
        if b[0] == 0xC6 and 0x80 <= b[1] <= 0x87:
            if struct.unpack_from('<i', b, 2)[0] == disp:
                imm = b[6]
                if want_c6_imm is None or imm == want_c6_imm:
                    hits.append((va, b[:7].hex()))
        if b[0] == 0x88 and 0x80 <= b[1] <= 0x87:
            if struct.unpack_from('<i', b, 2)[0] == disp:
                hits.append((va, b[:6].hex()))
    return hits


def band_movzx_scan(lo, hi, disp):
    hits = []
    for i in range(len(TEXT) - 9):
        va = TEXT_VA + i
        if not (lo <= va < hi):
            continue
        b = TEXT[i:i + 9]
        if b[0] == 0x0F and b[1] == 0xB6 and 0x80 <= b[2] <= 0x87:
            if struct.unpack_from('<i', b, 3)[0] == disp:
                hits.append((va, b[:7].hex()))
    return hits


# ---- S0 sha 门 ----
check('S0_dll_sha', sha256_file(DLL) == DLL_SHA, sha256_file(DLL))
check('S0_exe_sha', sha256_file(EXE) == EXE_SHA, sha256_file(EXE))

# ---- S1 引用普查（caller 全谱＋死码候选带）----
check('S1_flag4_callers_two', scan_rel32(FLAG4) == [(0x6f129724, 'e8'), (0x6f77632c, 'e8')],
      str(scan_rel32(FLAG4)))
check('S1_rebuild_callers_three', scan_rel32(REBUILD) ==
      [(0x6f778474, 'e8'), (0x6f779bcb, 'e8'), (0x6f785373, 'e8')], str(scan_rel32(REBUILD)))
check('S1_cdctor_callers_two', scan_rel32(CDTOR) ==
      [(0x6f7855ed, 'e8'), (0x6f78594d, 'e8')], str(scan_rel32(CDTOR)))
check('S1_cdctor_imm32_zero', scan_imm32(CDTOR) == [], str(scan_imm32(CDTOR)))
for nm, st in (('stub1', STUB1), ('stub2', STUB2), ('stub3', STUB3), ('stub4', STUB4)):
    check('S1_%s_rel32_zero' % nm, scan_rel32(st) == [], str(scan_rel32(st)))
    check('S1_%s_imm32_zero' % nm, scan_imm32(st) == [], str(scan_imm32(st)))
check('S1_seqget_callers_zero', scan_rel32(SEQGET) == [] and scan_imm32(SEQGET) == [],
      str(scan_rel32(SEQGET)))
check('S1_seqpred_callers_three', scan_rel32(SEQPRED) ==
      [(0x6f13367e, 'e8'), (0x6f137f1c, 'e8'), (0x6f13802c, 'e8')], str(scan_rel32(SEQPRED)))

# ---- S2 旗检体全形（3 条 11B）----
R = expect_pinned(FLAG4, 'S2_flag4_extent', 3, 0x6f777d4b)
expect_ins(R, 0x6f777d40, 'mov eax, dword ptr [ecx + 0x44]', 'S2_flag4_ins0')
expect_ins(R, 0x6f777d43, 'movzx eax, byte ptr [eax + 0xb8]', 'S2_flag4_ins1')
expect_ins(R, 0x6f777d4a, 'ret', 'S2_flag4_ret')
check('S2_flag4_bytes', cbytes(FLAG4, 11).hex() == '8b41440fb680b8000000c3', cbytes(FLAG4, 11).hex())

# ---- S3 CAnimData ctor＋旗域写读恰 1----
R = expect_pinned(CDTOR, 'S3_cdctor_extent', 49, 0x6f781475)
expect_ins(R, 0x6f781300, 'mov dword ptr [ecx + 4], 0', 'S3_cdctor_head')
expect_ins(R, 0x6f781309, 'mov dword ptr [ecx], 0x6fa5d008', 'S3_cdctor_vt')
expect_ins(R, 0x6f78146d, 'mov byte ptr [ecx + 0xb8], 0', 'S3_cdctor_flag')
expect_ins(R, 0x6f781474, 'ret', 'S3_cdctor_ret')
wr = band_byte_scan(0x6f770000, 0x6f78b000, 0xb8)
check('S3_b8_write_one', wr == [(0x6f78146d, 'c681b800000000')], str(wr))
rd = band_movzx_scan(0x6f770000, 0x6f78b000, 0xb8)
check('S3_b8_read_one', rd == [(0x6f777d43, '0fb680b8000000')], str(rd))
o = va2off(COL_CD)
sig, _x, _y, ptd = struct.unpack_from('<IIII', DATA, o)
check('S3_col_sig', sig == 0, str(sig))
otd = va2off(ptd)
sp = struct.unpack_from('<H', DATA, otd + 4)[0]
nm = DATA[otd + 8 + sp:otd + 8 + sp + 32].split(b'\x00')[0]
check('S3_td_name', nm == b'.?AVCAnimData@@', repr(nm))
check('S3_vt_imm32_unique', scan_imm32(VT_CD) == [('text', 0x6f78130b)], str(scan_imm32(VT_CD)))

# ---- S4 CVariations 带重建体全形（87 条 229B ret 4 SEH）----
R = expect_pinned(REBUILD, 'S4_rebuild_extent', 87, 0x6f779a75)
expect_ins(R, 0x6f779995, 'push 0x6f934ca3', 'S4_seh_scope')
expect_ins(R, 0x6f7799b6, 'mov edi, ecx', 'S4_bind_this')
expect_ins(R, 0x6f7799be, 'push 0x6f777690', 'S4_push_dtor')
expect_ins(R, 0x6f7799c3, 'push dword ptr [eax - 4]', 'S4_push_count')
expect_ins(R, 0x6f7799c9, 'push 0xc', 'S4_push_stride')
expect_call(R, 0x6f7799cc, 0x6f771b16, 'S4_destroy_loop')
expect_ins(R, 0x6f7799d9, 'push 0x6f9565dc', 'S4_push_delete_tag')
expect_call(R, 0x6f7799df, 0x6f1205ce, 'S4_release_call')
expect_ins(R, 0x6f7799e4, 'mov esi, dword ptr [ebp + 8]', 'S4_arg_n')
expect_ins(R, 0x6f7799eb, 'mov dword ptr [edi], esi', 'S4_zero_out')
expect_ins(R, 0x6f7799fe, 'ret 4', 'S4_exit1')
expect_ins(R, 0x6f779a03, 'mov dword ptr [ebp + 8], 0x6fbb4ca0', 'S4_tag_slot')
expect_ins(R, 0x6f779a0c, 'mov edx, 0xc', 'S4_stride_reg')
expect_ins(R, 0x6f779a17, 'seto cl', 'S4_ofl1')
expect_ins(R, 0x6f779a20, 'add ecx, 4', 'S4_plus4')
expect_ins(R, 0x6f779a23, 'push 0x6fbb4ca0', 'S4_push_tag')
expect_call(R, 0x6f779a30, STORM401, 'S4_alloc_call')
expect_ins(R, 0x6f779a43, 'push 0x6f777690', 'S4_ctor_win_dtor')
expect_ins(R, 0x6f779a48, 'push 0x6f7773a0', 'S4_ctor_win_ctor')
expect_ins(R, 0x6f779a4e, 'lea ebx, [eax + 4]', 'S4_arr_base')
expect_ins(R, 0x6f779a51, 'mov dword ptr [eax], esi', 'S4_head_count')
expect_ins(R, 0x6f779a53, 'push 0xc', 'S4_push_stride2')
expect_call(R, 0x6f779a56, 0x6f771ab4, 'S4_construct_loop')
expect_ins(R, 0x6f779a5f, 'mov dword ptr [edi], ebx', 'S4_store_base')
expect_ins(R, 0x6f779a72, 'ret 4', 'S4_exit2')

# ---- S5 元素 ctor/dtor 回调体----
R = expect_pinned(ELEM_CTOR, 'S5_elem_ctor_extent', 5, 0x6f7773b4)
expect_ins(R, 0x6f7773a0, 'mov dword ptr [ecx], 0', 'S5_ctor_f0')
expect_ins(R, 0x6f7773a8, 'mov dword ptr [ecx + 4], 0', 'S5_ctor_f4')
expect_ins(R, 0x6f7773af, 'mov byte ptr [ecx + 8], 0xff', 'S5_ctor_f8')
R = expect_pinned(ELEM_DTOR, 'S5_elem_dtor_extent', 13, 0x6f7776b0)
expect_call(R, 0x6f7776a3, 0x6f1205ce, 'S5_dtor_release')
expect_ins(R, 0x6f77769d, 'push 0x6f9565dc', 'S5_dtor_tag')

# ---- S6 caller 宿主三体----
R = expect_pinned(SEQSTEP, 'S6_seqstep_extent', 163, 0x6f785480)
expect_ins(R, 0x6f7852c0, 'mov cl, byte ptr [eax + 4]', 'S6_seq_count')
expect_ins(R, 0x6f7852c3, 'mov eax, dword ptr [eax + 8]', 'S6_seq_src')
expect_call(R, 0x6f7852e1, 0x6f7880f0, 'S6_band1_reserve')
expect_ins(R, 0x6f7852e6, 'mov dword ptr [edi + 0x1c], ebx', 'S6_seqnum_store')
expect_call(R, 0x6f7852fa, 0x6f771a66, 'S6_memcpy_8c')
expect_call(R, 0x6f785306, 0x6f788060, 'S6_band2_reserve_16b')
expect_ins(R, 0x6f78530d, 'mov dword ptr [esi + 0xc], ebx', 'S6_band2_count')
expect_call(R, 0x6f785319, 0x6f7716ba, 'S6_memset_16b')
expect_call(R, 0x6f785343, 0x6f771f98, 'S6_pow_call')
expect_ins(R, 0x6f785367, 'jne 0x6f785330', 'S6_weight_loop')
expect_ins(R, 0x6f785370, 'lea ecx, [edi + 8]', 'S6_ds8_bind')
expect_call(R, 0x6f785373, REBUILD, 'S6_rebuild_station')
expect_ins(R, 0x6f785378, 'mov dword ptr [edi + 0xc], ebx', 'S6_ds_c_store')
expect_ins(R, 0x6f785389, 'lea edx, [edx + 0xc]', 'S6_idx_stride')
expect_ins(R, 0x6f78538c, 'mov byte ptr [eax + edx - 4], cl', 'S6_idx_store')
expect_ins(R, 0x6f785394, 'jb 0x6f785386', 'S6_idx_loop')
expect_call(R, 0x6f78539f, 0x6f154930, 'S6_clock_call')
expect_ins(R, 0x6f7853a7, 'test byte ptr [ebx + 0x54], 0x80', 'S6_clone_gate')
expect_ins(R, 0x6f7853ab, 'mov dword ptr [ebx + 0x4c], eax', 'S6_clock_store')
expect_ins(R, 0x6f7853eb, 'push 0x6fb7b868', 'S6_push_tag_I')
expect_ins(R, 0x6f785451, 'mov dword ptr [edi + 0x20], eax', 'S6_ds20_store')
expect_ins(R, 0x6f785470, 'mov dword ptr [edx + ecx - 4], eax', 'S6_ds20_copy')
expect_ins(R, 0x6f78547d, 'ret 8', 'S6_seqstep_ret')
R = expect_pinned(REBHOST, 'S6_rebhost_extent', 52, 0x6f7784ba)
expect_ins(R, 0x6f778425, 'push 0x6f934c68', 'S6_rebhost_seh')
expect_ins(R, 0x6f778451, 'mov edi, dword ptr [ecx + 0x44]', 'S6_rebhost_ds')
expect_call(R, 0x6f778474, REBUILD, 'S6_rebhost_station')
expect_ins(R, 0x6f778479, 'mov dword ptr [edi + 0xc], ebx', 'S6_rebhost_count')
expect_ins(R, 0x6f7784b7, 'ret 4', 'S6_rebhost_ret')
R = expect_pinned(RESWRAP, 'S6_reswrap_extent', 13, 0x6f779bd9)
expect_call(R, 0x6f779bcb, REBUILD, 'S6_reswrap_station')
expect_ins(R, 0x6f779bd0, 'mov dword ptr [edi + 4], esi', 'S6_reswrap_count')
expect_ins(R, 0x6f779bd6, 'ret 4', 'S6_reswrap_ret')

# ---- S7 标签访问桩带（四桩＋垫＋标签字节）----
R = expect_pinned(STUB1, 'S7_stub1_extent', 2, 0x6f776896)
expect_ins(R, 0x6f776890, 'mov eax, 0x6fbb4b90', 'S7_stub1_ins')
R = expect_pinned(STUB2, 'S7_stub2_extent', 2, 0x6f7768a6)
expect_ins(R, 0x6f7768a0, 'mov eax, 0x6fbb4c14', 'S7_stub2_ins')
R = expect_pinned(STUB3, 'S7_stub3_extent', 2, 0x6f7768b6)
expect_ins(R, 0x6f7768b0, 'mov eax, 0xfffffffe', 'S7_stub3_ins')
R = expect_pinned(STUB4, 'S7_stub4_extent', 2, 0x6f7768c6)
expect_ins(R, 0x6f7768c0, 'mov eax, 0xfffffffe', 'S7_stub4_ins')
check('S7_gap_pad', cbytes(0x6f776896, 10) == b'\xcc' * 10, cbytes(0x6f776896, 10).hex())
check('S7_tag_blend', cstrz(TAG_BLEND) == b'.?AUCAnimObjBlendStatus@@', repr(cstrz(TAG_BLEND)))
check('S7_tag_tslist', cstrz(TAG_TSLIST) ==
      b'.?AV?$TSExplicitList@UANIMHASH@@$0?CCCCCCCD@@@', repr(cstrz(TAG_TSLIST)))
check('S7_tag_var', cstrz(TAG_VAR) == b'.?AUCVariations@@', repr(cstrz(TAG_VAR)))
check('S7_tag_ah', cstrz(TAG_AH) == b'.?AUANIMHASH@@', repr(cstrz(TAG_AH)))
check('S7_tag_delete', cstrz(TAG_DEL) == b'delete[]', repr(cstrz(TAG_DEL)))
check('S7_tag_i', cstrz(TAG_I) == b'.I', repr(cstrz(TAG_I)))
check('S7_tag_e', cstrz(TAG_E) == b'.E', repr(cstrz(TAG_E)))

# ---- S8 旗检体姊妹 getter 族----
R = expect_pinned(SEQGET, 'S8_seqget_extent', 3, 0x6f777d57)
expect_ins(R, 0x6f777d50, 'mov eax, dword ptr [ecx + 0x44]', 'S8_seqget_ds')
expect_ins(R, 0x6f777d53, 'mov eax, dword ptr [eax + 0x1c]', 'S8_seqget_num')
R = expect_pinned(SEQPRED, 'S8_seqpred_extent', 9, 0x6f777d78)
expect_ins(R, 0x6f777d60, 'mov eax, dword ptr [ecx + 0x44]', 'S8_pred_ds')
expect_ins(R, 0x6f777d63, 'cmp dword ptr [eax + 0x1c], 0', 'S8_pred_gate')
expect_ins(R, 0x6f777d6c, 'movzx eax, byte ptr [ecx + 0x58]', 'S8_pred_state')
expect_ins(R, 0x6f777d70, 'mov dword ptr [edx], eax', 'S8_pred_out')

# ---- S9 沿留③复钉（前置哨兵体级勘正＋克隆工厂 extent 既档零漂移）----
R = expect_pinned(PRECHK, 'S9_prechk_extent', 11, 0x6f775c76)
expect_ins(R, 0x6f775c50, 'push ecx', 'S9_prechk_head')
expect_ins(R, 0x6f775c51, 'mov ecx, 0x6fbee5d8', 'S9_global_b')
expect_call(R, 0x6f775c56, 0x6f776b10, 'S9_probe_call')
expect_ins(R, 0x6f775c5d, 'jne 0x6f775c60', 'S9_probe_branch')
expect_ins(R, 0x6f775c5f, 'ret', 'S9_zero_ret')
expect_ins(R, 0x6f775c60, 'mov ecx, dword ptr [eax + 0x18]', 'S9_bind_cnt')
expect_call(R, 0x6f775c63, 0x6f774e20, 'S9_count_call')
expect_ins(R, 0x6f775c68, 'cmp eax, 1', 'S9_cmp1')
expect_ins(R, 0x6f775c6b, 'jle 0x6f04f200', 'S9_tail_tref')
expect_ins(R, 0x6f775c71, 'jmp 0x6f785b30', 'S9_tail_clone')
check('S9_gap_pad', cbytes(0x6f775c76, 10) == b'\xcc' * 10, cbytes(0x6f775c76, 10).hex())
R = expect_pinned(0x6f775c80, 'S9_standalone_extent', 2, 0x6f775c86)
expect_ins(R, 0x6f775c80, 'mov eax, 4', 'S9_standalone_ins')
R = expect_pinned(CLONE, 'S9_clone_extent', 64, 0x6f785bdf)

# ---- 摘要 ----
SUM.append('S0 sha gates: dll+exe verified')
SUM.append('S1 flag4 0x6f777d40 callers exactly 2 (dual wrap); rebuild 0x6f779990 callers '
           'exactly 3 {6f778474, 6f779bcb, 6f785373}; CAnimData ctor 0x6f781300 callers exactly 2 '
           '{6f7855ed, 6f78594d}; four tag stubs 6f776890/8a0/8b0/8c0 rel32+imm32 ALL ZERO '
           '(dead-code candidate)')
SUM.append('S2 flag4 = 3-insn 11B getter (ecx=CAnim)->byte [[ecx+0x44]+0xb8]')
SUM.append('S3 CAnimData ctor 0x6f781300 49-insn [0x6f781300,0x6f781475) no-prologue vt '
           '0x6fa5d008 RTTI .?AVCAnimData@@ (COL 0x6facc860 TD 0x6fbb4bc0); ds+0xb8 flag byte: '
           'exactly 1 write (ctor clear 0x6f78146d) + 1 read (flag4 getter 0x6f777d43)')
SUM.append('S4 0x6f779990 = CVariations band rebuild 87-insn 229B ret 4 SEH: destroy loop '
           '0x6f771b16 (dtor 0x6f777690, stride 0xc, count at base-4, tag delete[]) -> n==0 '
           '[ecx]=0 -> Storm #401 wrap 0x6f120628 alloc 0xc*n+4 tag .?AUCVariations@@ -> head '
           'count [eax]=n -> element ctor loop 0x6f771ab4 (ctor 0x6f7773a0 {0,0,0xff}) -> '
           '[ecx]=eax+4; dual-exit ret 4')
SUM.append('S6 SEQ step 0x6f7852b0 163-insn 464B ret 8 own-body: two band allocations paired '
           '(0x6f788060 [esi+8] 16B + 0x6f779990 [ds+8] 12B) + seq-index byte ring stride 0xc '
           '+ clock store + clone gate [ebx+0x54]&0x80 + ds+0x20 4B band copy; rebuild host '
           '6f778420 52-insn SEH same-shape ds+8 rebuild; reserve wrap 6f779bc0 13-insn [cont+4]=n')
SUM.append('S7 tag stubs: {6f776890->.?AUCAnimObjBlendStatus@@, 6f7768a0->'
           'TSExplicitList<ANIMHASH> tag, 6f7768b0/6f7768c0->-2} 2-insn 6B each, 10B cc gap')
SUM.append('S9 prechk FUN_6f775c50 true body = 11-insn 38B [0x6f775c50,0x6f775c76) tail-jmp '
           '(errata candidate: R141 "23 insns 54B" count/bytes both off, extent/dual-tail '
           'stations correct); jle 0x6f04f200 (<=1 TRef acquire) / jmp 0x6f785b30 (>1 clone '
           'factory); standalone 0x6f775c80 mov eax,4;ret; clone extent 64-insn zero-drift re-pin')


def summary_text():
    lines = ['probe_render_mtx16_ev.py — RENDER-MTX16-EV (worldrender ledger w44 round 142)',
             'checks: %d passed, %d failed' % (len(PASS), len(FAILS))]
    if FAILS:
        lines += ['FAILS:'] + ['  ' + f for f in FAILS]
    lines += SUM
    return '\n'.join(lines) + '\n'


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else '--check'
    text = summary_text()
    if mode == '--write':
        with open(SUMMARY, 'wb') as fh:
            fh.write(text.encode('utf-8'))
        print('summary written %d bytes' % len(text.encode('utf-8')))
    h = hashlib.sha256(open(SUMMARY, 'rb').read()).hexdigest() if os.path.exists(SUMMARY) else '-'
    print('PASS %d / FAIL %d' % (len(PASS), len(FAILS)))
    for f in FAILS:
        print('  FAIL', f)
    print('summary sha256', h)
    if FAILS:
        sys.exit(1)


if __name__ == '__main__':
    main()
