#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx17_ev.py — RENDER-MTX17-EV 零桥探针（worldrender 台账 w44 第 143 轮）。

任务面＝第 142 轮（RENDER-MTX16-EV）沿留③（e0302 域·按需件）＋第 140/141 轮沿留⑤余项
「追加体农场前邻 reserve 族（tag 0x6f950b70 一带）」：

关键定谳（登记面 docs/evidence/e0302.md 增补节·事实 90）：
  - 沿留③ caller 链全闭＝宿主装载体 [0x6f128270,0x6f128417) 124 条 423B ret 4 SEH（thunk
    0x6f8b91cb·大帧 0x5870·全局 {0x6fbc6af0,0x6fbc6ac8}）→ 两臂 {0x6f128331,0x6f128388} →
    描述子应用包装体 [0x6f12a370,0x6f12a3b3) 33 条 67B ret 4（池获取 0x6f1261d0·R141 既档
    引用；失败臂 vt+4 清理）→ 重定位应用分发体 [0x6f128190,0x6f12821d) 45 条 141B 尾跳
    0x6f04f1c0（edx='HMODEL'@0x6f9617dc·0x6f04f200 同族既档）＝宿主（edi·[+0x94] 旗域/
    [+0x98] 数据段/[+0x9c] 次段）按描述子（esi·byte0 位旗 {0x20/2/4}）驱动三通道重建。
  - 旗 2 通道＝FUN_6f778420 重建臂 own-body＝52 条 [0x6f778420,0x6f7784ba) 154B ret 4 SEH
    （thunk 0x6f934c68）：局部 shadow 对象 ctor 0x6f777290→填充 0x6f778d30→CVariations
    带重建 0x6f779990（既档站 0x6f778474）→[edi+0xc]=n→提交 0x6f779dd0→终结 0x6f778e10
    (arg0)→析构 0x6f777570。旗 4 通道＝孪生臂 0x6f7782e0＝58 条 174B ret 4 SEH（thunk
    0x6f934c38）：重建 [edi+0x10] 带 0x6f779b60＋memset 0xff（0x6f7716ba·[edi+0x14]<<2
    字节）→提交 0x6f779d80→终结/析构同款。
  - 四 callee 体级＝0x6f778d30（36 条 78B ret 4 填充臂·逐元素 0x6f120694+0x6f778f90 槽
    分配·{+0x18=下标,+0=包装指针,+0x14=源元素}）；0x6f779dd0（234 条 669B ret 8 SEH·
    thunk 0x6f934ccb 提交臂·源 SEQ 行 stride 0x8c·'delete[]'+'.E' 重配对·TSGrowableArray@E
    清理）；0x6f778e10（59 条 143B ret 4 终结臂·arg0=vt 分发/arg!=0 回补双模）；0x6f777570
    （68 条 196B 裸 ret SEH·thunk 0x6f934c06 析构臂·vt 0x6fa5cf38 降写·arg1 复调终结臂）
    ＋尾邻 0x6f777600 21 条 52B 摘链助体。局部对象 vt 0x6fa5cf38 四槽＝{0x6f778ea0,
    0x6f778ec0,0x6f7779e0→析构,0x6f778a70→终结 arg1}。
  - caller 谱＝0x6f778420 E8 恰 1；0x6f7782e0 E8 恰 1；0x6f779dd0 E8 恰 1（host 独占）；
    0x6f778d30 E8 恰 2 {host,孪生}；0x6f778e10 E8 恰 5；0x6f777570 E8 恰 3＋E9 两站
    （0x6f934c33/0x6f934c63）＝GS eh-handler thunk 区字节级伪影（双 thunk 全形
    jmp 0x6f771234·站址均非指令边界）＝剔除；八地址 imm32 全零。
  - 沿留⑤「追加体农场前邻 reserve 族」名实对勘＝追加体农场 [0x6f784e70,0x6f7850b0)（R137
    事实 78 既档）前邻带 [0x6f784680,0x6f784e70) 22 体＝**vector deleting dtor 同构族**
    （45/59 条形 ×12：arg&2→0x6f771b16 destroy loop〔计数 [esi-4] 头·逐体烘焙元素 dtor
    0x6f782xxx/0x6f783xxx＋stride〕＋'delete[]' 释放·arg&1→'delete' 信封放本体；59 条
    双带变体 ×2 含路径 tag 0x6fa5cf60『d:\buildserver\…』/0x102 旗）＋标量 deleting dtor
    微体 ×8（入口写基类 vt 0x6f95d6dc·flag&1 自释放·类 tag {'.PAUCAnimObj@@',
    '.PAUCAnimObjStatus@@','.?AUCAnimObjStatus@@'}）＋8B thunk→0x6f781fb0（21 条 107B）。
    族内零 #401 分配站＝释放侧模板族，与农场追加体（写侧）对偶；「reserve 族」沿留命名
    勘正候选成立。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/E9/imm32 引用扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx17_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx17-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx17-ev/（recon1–5）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx17-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []

HOST = 0x6f778420       # CVariations 带重建臂（旗 2 通道）
TWIN = 0x6f7782e0       # [ds+0x10] 带重建孪生臂（旗 4 通道）
DISPATCH = 0x6f128190   # 重定位应用分发体
WRAP = 0x6f12a370       # 描述子应用包装体
LOADHOST = 0x6f128270   # 宿主装载体（caller 链顶）
CHAN_A = 0x6f1284e0     # 旗 0x20 通道体
C_FILL = 0x6f778d30     # 填充臂
C_COMMIT = 0x6f779dd0   # 提交臂
C_FIN = 0x6f778e10      # 终结臂
C_DTOR = 0x6f777570     # 析构臂
UNLINK = 0x6f777600     # 摘链助体（尾邻）
CTOR_L = 0x6f777290     # 局部 shadow 对象 ctor
M2_DTOR = 0x6f777420    # 成员 2 dtor
REB_VAR = 0x6f779990    # CVariations 带重建体（R142 既档）
REB_TWIN = 0x6f779b60   # 孪生带重建体
COMMIT_T = 0x6f779d80   # 孪生提交体
DEST_LOOP = 0x6f771b16  # destroy loop（既档）
MEMSET = 0x6f7716ba     # memset（既档）
SEC_CHK = 0x6f771125    # security cookie check
COPYFN = 0x6f771a66     # 拷贝助体
GROW_A = 0x6f031430     # grow 助体 A
GROW_B = 0x6f0355e0     # grow 助体 B
SLOT_ALLOC = 0x6f778f90 # 槽分配体
LIST_INIT = 0x6f779be0  # 局部 list 构造体
LOOKUP = 0x6f779520     # 查找体
FIN_LIST = 0x6f77a0c0   # 成员 1 清理体
POOLGET = 0x6f1261d0    # 池获取体（R141 既档引用）
WRAP_FIN0 = 0x6f778860  # 终结臂 arg0 8B thunk
WRAP_FIN1 = 0x6f778a70  # 终结臂 arg1 包装体（vt slot3）
WRAP_DTOR = 0x6f7779e0  # 析构臂包装体（vt slot2）
VT_L0 = 0x6f778ea0      # vt slot0
VT_L1 = 0x6f778ec0      # vt slot1
THUNK_FIN = 0x6f781fb0  # 8B 家族 thunk 目标体
VT_LOCAL = 0x6fa5cf38   # 局部对象 vt
VT_MICRO = 0x6f95d6dc   # 标量微体降写基类 vt
TAG_DELETE = 0x6f950b70     # 'delete'
TAG_DELARR = 0x6f9565dc     # 'delete[]'
TAG_HMODEL = 0x6f9617dc     # 'HMODEL'
TAG_PATH = 0x6fa5cf60       # 'd:\buildserver\...'
TAG_ANIMOBJ = 0x6fbb4d64    # '.PAUCAnimObj@@'
TAG_ANIMSTAT_P = 0x6fbb4d7c # '.PAUCAnimObjStatus@@'
TAG_ANIMSTAT = 0x6fbb4d9c   # '.?AUCAnimObjStatus@@'
TAG_TSGROW = 0x6fbb4cbc     # '.?AV?$TSGrowableArray@E@'
TAG_E = 0x6fb7a8b4          # '.E'（R142 既档）
STORM_FREE = 0x6f1205ce     # Storm free 包装
STORM_ALLOC = 0x6f120628    # Storm #401 分配包装（既档）
STORM_W1 = 0x6f120694       # Storm 包装（R141 沿留②点名·装载域窗体）
STORM_W2 = 0x6f12068e       # Storm 包装
STORM_W3 = 0x6f1206e2       # Storm 包装
GLOB_A = 0x6fbc6b34         # DISPATCH 旗 0x20 后全局（BSS）
GLOB_L1 = 0x6fbc6af0        # 装载体全局 1
GLOB_L2 = 0x6fbc6ac8        # 装载体全局 2
TH_DTOR = 0x6f934c06        # 析构臂 GS eh-handler thunk
TH_HOST = 0x6f934c68        # 重建臂 thunk
TH_TWIN = 0x6f934c38        # 孪生臂 thunk
TH_COMMIT = 0x6f934ccb      # 提交臂 thunk
EH_COMMON = 0x6f771234      # __except_handler4 common（thunk 尾跳）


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


def cstrz(va, maxlen=64):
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
        k = i.address - entry + i.size
        if i.mnemonic == 'ret':
            nxt = code[k:k + 3]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
        if i.mnemonic == 'jmp':
            if code[k:k + 1] == b'\xcc':
                break  # tail-jmp body precedent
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


def scan_rel32(target, op=None):
    rows = sorted(RM.get(target, []))
    if op is not None:
        rows = [r for r in rows if r[1] == op]
    return rows


def scan_imm32(target):
    out = []
    pat = struct.pack('<I', target)
    for name, buf, sva in (('text', TEXT, TEXT_VA), ('rdata', RDATA, RDATA_VA), ('data', DSEC, DSEC_VA)):
        j = buf.find(pat)
        while j >= 0:
            out.append((name, sva + j))
            j = buf.find(pat, j + 1)
    return out


# ---- S0 sha 门 ----
check('S0_dll_sha', sha256_file(DLL) == DLL_SHA, sha256_file(DLL))
check('S0_exe_sha', sha256_file(EXE) == EXE_SHA, sha256_file(EXE))

# ---- S1 caller 全谱（八地址＋包装体＋通道）----
check('S1_host_e8_one', scan_rel32(HOST, 'e8') == [(0x6f1281f4, 'e8')], str(scan_rel32(HOST)))
check('S1_twin_e8_one', scan_rel32(TWIN, 'e8') == [(0x6f12820a, 'e8')], str(scan_rel32(TWIN)))
check('S1_dispatch_e8_one', scan_rel32(DISPATCH, 'e8') == [(0x6f12a399, 'e8')], str(scan_rel32(DISPATCH)))
check('S1_wrap_e8_two', scan_rel32(WRAP, 'e8') == [(0x6f128331, 'e8'), (0x6f128388, 'e8')],
      str(scan_rel32(WRAP)))
check('S1_chanA_e8_one', scan_rel32(CHAN_A, 'e8') == [(0x6f1281c0, 'e8')], str(scan_rel32(CHAN_A)))
check('S1_cfill_e8_two', scan_rel32(C_FILL, 'e8') == [(0x6f77832b, 'e8'), (0x6f77846b, 'e8')],
      str(scan_rel32(C_FILL)))
check('S1_ccommit_e8_one', scan_rel32(C_COMMIT, 'e8') == [(0x6f778488, 'e8')], str(scan_rel32(C_COMMIT)))
check('S1_cfin_e8_five', scan_rel32(C_FIN, 'e8') ==
      [(0x6f7775a8, 'e8'), (0x6f778366, 'e8'), (0x6f778492, 'e8'), (0x6f778862, 'e8'), (0x6f778a75, 'e8')],
      str(scan_rel32(C_FIN)))
check('S1_cdtor_e8_three', scan_rel32(C_DTOR, 'e8') ==
      [(0x6f7779e6, 'e8'), (0x6f778375, 'e8'), (0x6f7784a1, 'e8')], str(scan_rel32(C_DTOR, 'e8')))
check('S1_cdtor_e9_raw_two', scan_rel32(C_DTOR, 'e9') == [(0x6f934c33, 'e9'), (0x6f934c63, 'e9')],
      str(scan_rel32(C_DTOR, 'e9')))
for nm, t in (('host', HOST), ('twin', TWIN), ('dispatch', DISPATCH), ('wrap', WRAP),
              ('cfill', C_FILL), ('ccommit', C_COMMIT), ('cfin', C_FIN), ('cdtor', C_DTOR)):
    check('S1_%s_imm32_zero' % nm, scan_imm32(t) == [], str(scan_imm32(t)))

# ---- S2 重建臂 own-body 全形（52 条 154B ret 4 SEH）----
R = expect_pinned(HOST, 'S2_host_extent', 52, 0x6f7784ba)
expect_ins(R, 0x6f778425, 'push 0x6f934c68', 'S2_host_thunk')
expect_ins(R, 0x6f778448, 'mov esi, edx', 'S2_host_esi')
expect_ins(R, 0x6f77844a, 'mov ebx, dword ptr [ebp + 8]', 'S2_host_n')
expect_ins(R, 0x6f77844f, 'je 0x6f7784a6', 'S2_host_n0_gate')
expect_ins(R, 0x6f778451, 'mov edi, dword ptr [ecx + 0x44]', 'S2_host_ds')
expect_call(R, 0x6f778457, CTOR_L, 'S2_host_ctor')
expect_call(R, 0x6f77846b, C_FILL, 'S2_host_fill')
expect_ins(R, 0x6f778471, 'lea ecx, [edi + 8]', 'S2_host_band')
expect_call(R, 0x6f778474, REB_VAR, 'S2_host_rebvar')
expect_ins(R, 0x6f778479, 'mov dword ptr [edi + 0xc], ebx', 'S2_host_count')
expect_call(R, 0x6f778488, C_COMMIT, 'S2_host_commit')
expect_call(R, 0x6f778492, C_FIN, 'S2_host_fin')
expect_ins(R, 0x6f77849a, 'mov dword ptr [ebp - 4], 0xffffffff', 'S2_host_state')
expect_call(R, 0x6f7784a1, C_DTOR, 'S2_host_dtor')
expect_ins(R, 0x6f7784b7, 'ret 4', 'S2_host_ret')

# ---- S3 孪生臂 own-body 全形（58 条 174B ret 4 SEH）----
R = expect_pinned(TWIN, 'S3_twin_extent', 58, 0x6f77838e)
expect_ins(R, 0x6f7782e5, 'push 0x6f934c38', 'S3_twin_thunk')
expect_ins(R, 0x6f778311, 'mov edi, dword ptr [ecx + 0x44]', 'S3_twin_ds')
expect_call(R, 0x6f778317, CTOR_L, 'S3_twin_ctor')
expect_call(R, 0x6f77832b, C_FILL, 'S3_twin_fill')
expect_ins(R, 0x6f778331, 'lea ecx, [edi + 0x10]', 'S3_twin_band')
expect_call(R, 0x6f778334, REB_TWIN, 'S3_twin_reb')
expect_ins(R, 0x6f778339, 'mov eax, dword ptr [edi + 0x14]', 'S3_twin_cnt')
expect_ins(R, 0x6f77833c, 'shl eax, 2', 'S3_twin_shl')
expect_ins(R, 0x6f778340, 'push 0xff', 'S3_twin_ff')
expect_call(R, 0x6f778348, MEMSET, 'S3_twin_memset')
expect_ins(R, 0x6f77834d, 'mov edx, dword ptr [edi + 0x10]', 'S3_twin_edx')
expect_call(R, 0x6f77835c, COMMIT_T, 'S3_twin_commit')
expect_call(R, 0x6f778366, C_FIN, 'S3_twin_fin')
expect_call(R, 0x6f778375, C_DTOR, 'S3_twin_dtor')
expect_ins(R, 0x6f77838b, 'ret 4', 'S3_twin_ret')

# ---- S4 重定位应用分发体（45 条 141B 尾跳）----
R = expect_pinned(DISPATCH, 'S4_dispatch_extent', 45, 0x6f12821d)
expect_ins(R, 0x6f128191, 'mov esi, edx', 'S4_desc')
expect_ins(R, 0x6f128194, 'mov edi, ecx', 'S4_owner')
expect_ins(R, 0x6f12819b, 'mov edx, 0x6f9617dc', 'S4_tag_hmodel')
expect_ins(R, 0x6f1281a1, 'jmp 0x6f04f1c0', 'S4_tail0')
expect_ins(R, 0x6f1281a6, 'test byte ptr [edi + 0x94], 0x10', 'S4_flag94')
expect_ins(R, 0x6f1281af, 'test byte ptr [esi], 0x20', 'S4_dflag20')
expect_call(R, 0x6f1281c0, CHAN_A, 'S4_chanA')
expect_ins(R, 0x6f1281c7, 'mov ecx, 0x6fbc6b34', 'S4_glob')
expect_call(R, 0x6f1281cc, 0x6f12d330, 'S4_changlob')
expect_ins(R, 0x6f1281d1, 'mov ecx, dword ptr [edi + 0x98]', 'S4_ds98')
expect_ins(R, 0x6f1281e9, 'test byte ptr [esi], 2', 'S4_dflag2')
expect_ins(R, 0x6f1281f1, 'mov edx, dword ptr [esi + 4]', 'S4_src')
expect_ins(R, 0x6f1281f4, 'call 0x6f778420', 'S4_call_host')
expect_ins(R, 0x6f1281f9, 'test byte ptr [esi], 4', 'S4_dflag4')
expect_call(R, 0x6f12820a, TWIN, 'S4_call_twin')
expect_ins(R, 0x6f128218, 'jmp 0x6f04f1c0', 'S4_tail1')

# ---- S5 描述子应用包装体（33 条 67B ret 4）＋宿主装载体容器 ----
R = expect_pinned(WRAP, 'S5_wrap_extent', 33, 0x6f12a3b3)
expect_call(R, 0x6f12a384, POOLGET, 'S5_poolget')
expect_ins(R, 0x6f12a392, 'ret 4', 'S5_ret0')
expect_ins(R, 0x6f12a399, 'call 0x6f128190', 'S5_call_dispatch')
expect_ins(R, 0x6f12a3a8, 'call dword ptr [edx + 4]', 'S5_fail_vt4')
LH = expect_pinned(LOADHOST, 'S5_loadhost_extent', 124, 0x6f128417)
expect_ins(LH, 0x6f128275, 'push 0x6f8b91cb', 'S5_lh_thunk')
expect_ins(LH, 0x6f128286, 'call 0x6f7712b0', 'S5_lh_chkstk')
expect_ins(LH, 0x6f128331, 'call 0x6f12a370', 'S5_lh_site1')
expect_ins(LH, 0x6f128388, 'call 0x6f12a370', 'S5_lh_site2')

# ---- S6 四 callee own-body ----
R = expect_pinned(C_FILL, 'S6_cfill_extent', 36, 0x6f778d7e)
expect_ins(R, 0x6f778d39, 'mov dword ptr [ebp - 8], edx', 'S6_cfill_n')
expect_ins(R, 0x6f778d47, 'mov edi, dword ptr [eax]', 'S6_cfill_src')
expect_call(R, 0x6f778d4a, STORM_W1, 'S6_cfill_w1')
expect_ins(R, 0x6f778d54, 'push 0', 'S6_cfill_p0')
expect_call(R, 0x6f778d59, SLOT_ALLOC, 'S6_cfill_slot')
expect_ins(R, 0x6f778d5e, 'mov dword ptr [eax + 0x18], ebx', 'S6_cfill_idx')
expect_ins(R, 0x6f778d62, 'mov dword ptr [eax], esi', 'S6_cfill_ptr')
expect_ins(R, 0x6f778d64, 'mov dword ptr [eax + 0x14], edi', 'S6_cfill_srcelem')
expect_ins(R, 0x6f778d7b, 'ret 4', 'S6_cfill_ret')

R = expect_pinned(C_COMMIT, 'S6_ccommit_extent', 234, 0x6f77a06d)
expect_ins(R, 0x6f779dd5, 'push 0x6f934ccb', 'S6_ccommit_thunk')
expect_call(R, 0x6f779e37, LIST_INIT, 'S6_ccommit_listinit')
expect_ins(R, 0x6f779e3c, 'mov ax, word ptr [0x6fa5cf48]', 'S6_ccommit_word')
expect_ins(R, 0x6f779e4b, 'mov al, byte ptr [0x6fa5cf4a]', 'S6_ccommit_byte')
expect_call(R, 0x6f779e7a, STORM_W2, 'S6_ccommit_w2')
expect_call(R, 0x6f779e89, LOOKUP, 'S6_ccommit_lookup')
expect_ins(R, 0x6f779ebd, 'imul eax, eax, 0x8c', 'S6_ccommit_stride8c')
expect_call(R, 0x6f779ec8, STORM_W3, 'S6_ccommit_w3a')
expect_call(R, 0x6f779ed0, STORM_W3, 'S6_ccommit_w3b')
expect_call(R, 0x6f779ef7, GROW_A, 'S6_ccommit_growA1')
expect_call(R, 0x6f779f0f, GROW_B, 'S6_ccommit_growB1')
expect_call(R, 0x6f779f3c, GROW_A, 'S6_ccommit_growA2')
expect_call(R, 0x6f779f54, GROW_B, 'S6_ccommit_growB2')
expect_ins(R, 0x6f779fbc, 'push 0x6f9565dc', 'S6_ccommit_delarr')
expect_call(R, 0x6f779fc2, STORM_FREE, 'S6_ccommit_free1')
expect_ins(R, 0x6f779fd3, 'push 0x6fb7a8b4', 'S6_ccommit_tagE')
expect_call(R, 0x6f779fd9, STORM_ALLOC, 'S6_ccommit_alloc')
expect_call(R, 0x6f779fed, COPYFN, 'S6_ccommit_copy')
expect_ins(R, 0x6f77a044, 'push 0x6fbb4cbc', 'S6_ccommit_tsgrow')
expect_call(R, 0x6f77a04a, STORM_FREE, 'S6_ccommit_free2')
expect_call(R, 0x6f77a062, SEC_CHK, 'S6_ccommit_cookie')
expect_ins(R, 0x6f77a06a, 'ret 8', 'S6_ccommit_ret')

R = expect_pinned(C_FIN, 'S6_cfin_extent', 59, 0x6f778e9f)
expect_ins(R, 0x6f778e20, 'mov dword ptr [esi + 0x10], 0', 'S6_cfin_zero')
expect_ins(R, 0x6f778e1d, 'lea ecx, [esi + 4]', 'S6_cfin_m1')
expect_call(R, 0x6f778e27, FIN_LIST, 'S6_cfin_finlist')
expect_ins(R, 0x6f778e2e, 'cmp dword ptr [esi + 0x18], edi', 'S6_cfin_bound')
expect_ins(R, 0x6f778e36, 'mov eax, dword ptr [esi + 0x1c]', 'S6_cfin_arr')
expect_ins(R, 0x6f778e89, 'call dword ptr [eax]', 'S6_cfin_vtcall')
expect_ins(R, 0x6f778e9c, 'ret 4', 'S6_cfin_ret')

R = expect_pinned(C_DTOR, 'S6_cdtor_extent', 68, 0x6f777634)
expect_ins(R, 0x6f777575, 'push 0x6f934c06', 'S6_cdtor_thunk')
expect_ins(R, 0x6f777599, 'mov dword ptr [esi], 0x6fa5cf38', 'S6_cdtor_vt')
expect_ins(R, 0x6f77759f, 'push 1', 'S6_cdtor_arg1')
expect_call(R, 0x6f7775a8, C_FIN, 'S6_cdtor_fin')
expect_call(R, 0x6f7775b0, M2_DTOR, 'S6_cdtor_m2')
expect_call(R, 0x6f7775b8, FIN_LIST, 'S6_cdtor_m1')
expect_ins(R, 0x6f7775ff, 'ret', 'S6_cdtor_ret')
RU = expect_pinned(UNLINK, 'S6_unlink_extent', 21, 0x6f777634)
expect_ins(RU, 0x6f777600, 'mov edx, ecx', 'S6_unlink_head')
expect_ins(RU, 0x6f777633, 'ret', 'S6_unlink_ret')

# ---- S7 局部对象 vt 槽四体＋终结臂包装 ----
slots = struct.unpack_from('<4I', DATA, va2off(VT_LOCAL))
check('S7_vt_slots', slots == (VT_L0, VT_L1, WRAP_DTOR, WRAP_FIN1), str([hex(x) for x in slots]))
R = expect_pinned(VT_L0, 'S7_l0_extent', 11, 0x6f778ec0)
expect_ins(R, 0x6f778ebd, 'ret 4', 'S7_l0_ret')
R = expect_pinned(VT_L1, 'S7_l1_extent', 76, 0x6f778f85)
expect_ins(R, 0x6f778f67, 'ret 0xc', 'S7_l1_ret')
R = expect_pinned(WRAP_DTOR, 'S7_wdtor_extent', 18, 0x6f777a0b)
expect_call(R, 0x6f7779e6, C_DTOR, 'S7_wdtor_call')
R = expect_pinned(WRAP_FIN1, 'S7_wfin1_extent', 13, 0x6f778aa7)
expect_call(R, 0x6f778a75, C_FIN, 'S7_wfin1_call')
expect_ins(R, 0x6f7775a0 if False else 0x6f778a75, 'call 0x6f778e10', 'S7_wfin1_target')
R = expect_pinned(WRAP_FIN0, 'S7_wfin0_extent', 3, 0x6f778868)
expect_call(R, 0x6f778862, C_FIN, 'S7_wfin0_call')
expect_ins(R, 0x6f778867, 'ret', 'S7_wfin0_ret')

# ---- S8 GS eh-handler thunk 全形＋E9 伪影证 ----
for tk, scope in ((TH_DTOR, 0x6fb48c8c), (TH_HOST, 0x6fb48c00)):
    T = disasm(tk, limit=64)
    ok = len(T) == 7 and T[-1][2] == 'jmp' and T[-1][3] == '0x%x' % EH_COMMON
    check('S8_thunk_%x_form' % tk, ok, str(T[-1:]))
    expect_call(T, tk + 12, SEC_CHK, 'S8_thunk_%x_cookie' % tk)
    expect_ins(T, tk + 17, 'mov eax, 0x%x' % scope, 'S8_thunk_%x_scope' % tk)
    spans = [(a, a + sz) for (a, sz, m, o, hx) in T]
    for probe in (0x6f934c33, 0x6f934c63):
        check('S8_artifact_%x_not_in_%x' % (probe, tk),
              not any(s <= probe < e for (s, e) in spans), '')

# ---- S9 前邻带 deleting dtor 族普查（22 体）----
FAM = [
    (0x6f784680, 45, 120, '0x6f782d00', '0xc8', 3),
    (0x6f784700, 45, 108, '0x6f782d30', '0xdc', 2),
    (0x6f784770, 45, 108, '0x6f783430', '0x1a8', 2),
    (0x6f7847e0, 45, 108, '0x6f783650', '0x188', 2),
    (0x6f784850, 45, 108, '0x6f783830', '0xdc', 2),
    (0x6f7848c0, 59, 149, '0x6f7838a0', '0x1c', 4),
    (0x6f784960, 45, 105, '0x6f7838e0', '0x3c', 2),
    (0x6f7849d0, 45, 108, '0x6f783950', '0x188', 2),
    (0x6f784a40, 59, 149, '0x6f783b30', '0x20', 4),
    (0x6f784ae0, 45, 108, '0x6f783b70', '0xe4', 2),
    (0x6f784b50, 54, 136, '0x6f783be0', '0xc4', 3),
    (0x6f784be0, 45, 108, '0x6f783c10', '0x16c', 2),
    (0x6f784c50, 45, 105, '0x6f783db0', '0x54', 2),
    (0x6f784cc0, 3, 8, None, None, 0),
    (0x6f784cd0, 16, 40, None, None, 1),
    (0x6f784d00, 18, 43, None, None, 1),
    (0x6f784d30, 18, 43, None, None, 1),
    (0x6f784d60, 23, 56, None, None, 2),
    (0x6f784da0, 23, 56, None, None, 2),
    (0x6f784de0, 18, 43, None, None, 1),
    (0x6f784e10, 18, 43, None, None, 1),
    (0x6f784e40, 18, 43, None, None, 1),
]
for (b0, n_ins, size_b, dtor, stride, frees) in FAM:
    bi = disasm(b0, limit=512)
    bend = extent(bi)
    got_frees = sum(1 for (a, sz, m, o, hx) in bi if m == 'call' and o == '0x%x' % STORM_FREE)
    got_dtor = got_stride = None
    for k, (a, sz, m, o, hx) in enumerate(bi):
        if m == 'call' and o == '0x%x' % DEST_LOOP:
            for (a2, s2, m2, o2, hx2) in bi[max(0, k - 5):k]:
                if m2 == 'push' and o2.startswith('0x'):
                    v = int(o2, 16)
                    if 0x6f700000 <= v < 0x6f800000:
                        got_dtor = o2
                    elif v <= 0x1000:
                        got_stride = o2
    ok = (len(bi) == n_ins and bend - b0 == size_b and got_frees == frees
          and got_dtor == dtor and got_stride == stride)
    check('S9_fam_%x' % b0, ok,
          'ins=%d size=%d frees=%d dtor=%s stride=%s' % (len(bi), bend - b0, got_frees, got_dtor, got_stride))

# 代表体站钉
R = expect_pinned(0x6f784700, 'S9_res45_extent', 45, 0x6f78476c)
expect_ins(R, 0x6f78470a, 'test bl, 2', 'S9_res45_flag2')
expect_ins(R, 0x6f784710, 'push 0x6f782d30', 'S9_res45_dtor')
expect_ins(R, 0x6f784715, 'push dword ptr [esi - 4]', 'S9_res45_count')
expect_ins(R, 0x6f78471b, 'push 0xdc', 'S9_res45_stride')
expect_call(R, 0x6f784721, DEST_LOOP, 'S9_res45_loop')
expect_ins(R, 0x6f784733, 'push 0x6f9565dc', 'S9_res45_delarr')
expect_call(R, 0x6f784739, STORM_FREE, 'S9_res45_free1')
expect_call(R, 0x6f784747, 0x6f782d30, 'S9_res45_scalardtor')
expect_ins(R, 0x6f784759, 'push 0x6f950b70', 'S9_res45_del')
expect_call(R, 0x6f78475f, STORM_FREE, 'S9_res45_free2')
R = expect_pinned(0x6f7848c0, 'S9_res59_extent', 59, 0x6f784955)
expect_ins(R, 0x6f7848d0, 'push 0x6f7838a0', 'S9_res59_dtor')
expect_ins(R, 0x6f7848db, 'push 0x1c', 'S9_res59_stride')
expect_ins(R, 0x6f78490c, 'push 0x102', 'S9_res59_flag102')
expect_ins(R, 0x6f784911, 'push 0x6fa5cf60', 'S9_res59_pathtag')
expect_ins(R, 0x6f784932, 'mov dword ptr [esi + 0xc], 0', 'S9_res59_zero')
expect_ins(R, 0x6f784942, 'push 0x6f950b70', 'S9_res59_del')
R = expect_pinned(0x6f784cd0, 'S9_micro_extent', 16, 0x6f784cf8)
expect_ins(R, 0x6f784cda, 'mov dword ptr [esi], 0x6f95d6dc', 'S9_micro_vt')
expect_ins(R, 0x6f784ce6, 'push 0x6f950b70', 'S9_micro_del')
R = expect_pinned(0x6f784cc0, 'S9_thunk8_extent', 3, 0x6f784cc8)
expect_call(R, 0x6f784cc2, THUNK_FIN, 'S9_thunk8_call')
R = expect_pinned(THUNK_FIN, 'S9_thunkfin_extent', 21, 0x6f78201b)
expect_ins(R, 0x6f782018, 'ret 4', 'S9_thunkfin_ret')
# 附加类 tag 站钉
for b0, site, tag in ((0x6f784b50, 0x6f784ba5, TAG_ANIMOBJ),
                      (0x6f784d60, 0x6f784d71, TAG_ANIMSTAT_P),
                      (0x6f784da0, 0x6f784db1, TAG_ANIMSTAT),
                      (0x6f7848c0, 0x6f784911, TAG_PATH),
                      (0x6f784a40, 0x6f784a91, TAG_PATH)):
    bi = disasm(b0, limit=512)
    expect_ins(bi, site, 'push 0x%x' % tag, 'S9_extratag_%x_%x' % (b0, site))
# tag 字节读证
check('S9_tag_delete', cstrz(TAG_DELETE) == b'delete', repr(cstrz(TAG_DELETE)))
check('S9_tag_deletearr', cstrz(TAG_DELARR) == b'delete[]', repr(cstrz(TAG_DELARR)))
check('S9_tag_hmodel', cstrz(TAG_HMODEL) == b'HMODEL', repr(cstrz(TAG_HMODEL)))
check('S9_tag_animobj', cstrz(TAG_ANIMOBJ) == b'.PAUCAnimObj@@', repr(cstrz(TAG_ANIMOBJ)))
check('S9_tag_animstat_p', cstrz(TAG_ANIMSTAT_P) == b'.PAUCAnimObjStatus@@', repr(cstrz(TAG_ANIMSTAT_P)))
check('S9_tag_animstat', cstrz(TAG_ANIMSTAT) == b'.?AUCAnimObjStatus@@', repr(cstrz(TAG_ANIMSTAT)))
check('S9_tag_tsgrow', cstrz(TAG_TSGROW) == b'.?AV?$TSGrowableArray@E@@', repr(cstrz(TAG_TSGROW)))
check('S9_tag_E', cstrz(TAG_E) == b'.E', repr(cstrz(TAG_E)))
check('S9_tag_path', cstrz(TAG_PATH, 32).startswith(b'd:\\buildserver\\3\\work-git\\warcra'),
      repr(cstrz(TAG_PATH, 32)))
check('S9_vt_micro_slots', struct.unpack_from('<4I', DATA, va2off(VT_MICRO)) ==
      (0x6f0e1970, 0x6f0e2170, 0x6f0e1cf0, 0x6fa70734),
      str([hex(x) for x in struct.unpack_from('<4I', DATA, va2off(VT_MICRO))]))

# ---- S10 上下文站（池 B·非覆盖证明）----
R = expect_pinned(0x6f128220, 'S10_poolb_extent', 33, 0x6f12826e)
expect_ins(R, 0x6f128224, 'push 0x6f9617dc', 'S10_poolb_tag')
expect_ins(R, 0x6f12822b, 'mov ecx, 0x6fbc6b44', 'S10_poolb_glob')
check('S10_wrap_sites_outside_poolb', 0x6f128331 >= 0x6f12826e and 0x6f128388 >= 0x6f12826e, '')

# ---- 摘要 ----
SUM.append('RENDER-MTX17-EV zero-bridge probe (worldrender ledger w44 round 143)')
SUM.append('S0 sha gates: DLL/EXE ok')
SUM.append('S1 caller census: host E8x1@6f1281f4 / twin E8x1@6f12820a / dispatch E8x1@6f12a399 / '
          'wrap E8x2@{6f128331,6f128388} / chanA E8x1@6f1281c0 / fill E8x2 / commit E8x1 / '
          'fin E8x5 / dtor E8x3+E9x2(artifact) / imm32 all zero')
SUM.append('S2 host body: 52 ins [0x6f778420,0x6f7784ba) ret4 SEH thunk 6f934c68')
SUM.append('S3 twin body: 58 ins [0x6f7782e0,0x6f77838e) ret4 SEH thunk 6f934c38')
SUM.append('S4 dispatch body: 45 ins [0x6f128190,0x6f12821d) tail jmp 6f04f1c0 (HMODEL)')
SUM.append('S5 wrap 33 ins [0x6f12a370,0x6f12a3b3) + loadhost 124 ins [0x6f128270,0x6f128417)')
SUM.append('S6 callees: fill 36/78B ret4, commit 234/669B ret8 SEH 6f934ccb, fin 59/143B ret4, '
          'dtor 68/196B bare-ret SEH 6f934c06 + unlink 21/52B')
SUM.append('S7 local vt 6fa5cf38 slots {6f778ea0,6f778ec0,6f7779e0,6f778a70}')
SUM.append('S8 GS eh thunks 6f934c06/6f934c68 -> jmp 6f771234; e9 census sites mid-instruction artifacts')
SUM.append('S9 pre-farm band [0x6f784680,0x6f784e70) 22 bodies = vector/scalar deleting-dtor family')
SUM.append('checks passed: %d / failed: %d' % (len(PASS), len(FAILS)))

WRITE_MODE = '--write' in sys.argv
CHECK_MODE = '--check' in sys.argv

total = len(PASS) + len(FAILS)
print('PASS %d / FAIL %d / total %d' % (len(PASS), len(FAILS), total))
for f in FAILS:
    print('FAIL:', f)

text = ('\n'.join(SUM) + '\n').encode('utf-8')
if WRITE_MODE:
    os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
    with open(SUMMARY, 'wb') as fh:
        fh.write(text)
    print('summary written:', SUMMARY, len(text), 'bytes, sha256',
          hashlib.sha256(text).hexdigest())
elif CHECK_MODE:
    disk = open(SUMMARY, 'rb').read()
    same = disk == text
    print('summary_hash_check:', 'PASS' if same else 'FAIL',
          hashlib.sha256(disk).hexdigest())
    if not same:
        sys.exit(1)

if FAILS:
    sys.exit(1)
