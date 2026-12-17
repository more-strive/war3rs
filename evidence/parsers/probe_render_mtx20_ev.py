#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx20_ev.py — RENDER-MTX17-EV 续棒三（worldrender 台账 w44 第 146 轮）零桥探针。

任务面＝第 145 轮沿留②③④（e0302 域件·按需件）：
  - 键哈希函数解名＝0x6f120694＝FF25 直槽桩 `jmp dword ptr [0x6f94e6c0]`（e0053 事实⑧读法）
    ＝导入表机器解析 **Storm.dll!Ordinal_590**（单参条目指针→dword 键·音频线既档 Storm!590
    名字 normalize join〔AUDIO-TAIL73/75〕）；0x6f120682＝`jmp [0x6f94e6b4]`＝
    **Storm.dll!Ordinal_509**（＝MSVCR120!_strnicmp 折叠既档＝大小写无关串比较）。既档三桩
    IAT 0x6f94e5c8=#403／0x6f94e678=#401／0x6f94e67c=#405 复钉对拍＝解析器零漂移；
    邻桩 0x6f94e6e4=Ordinal_543。
  - shadow 键查 0x6f12b6a0 全形＝62 条 [0x6f12b6a0,0x6f12b72a) 138B ret 4＝(ecx=&shadow·
    arg=条目指针 edi)：[+0x24]==-1 未初始化门→Ordinal_590(edi)→ebx=键→桶址=(键&[+0x24])
    *12→[+0x1c] 桶表三 dword 桶框 {+0 链头·+8 计数}→走链双门＝**[节点]==键等 ∧
    [节点+0x14]==arg 条目指针直等（快道）→否则 Ordinal_509([节点+0x14],arg,0x7fffffff)
    串等**→命中 eax=节点/未中 0；链 next=[桶基+esi+4]。条目读面＝[条目+0x14]＝名串载体。
  - 桶框布局全图＝shadow [+0x1c]=桶表基·[+0x24]=掩码（==-1 未初始化）·桶框三 dword
    {+0 链头·+4 邻域·+8 计数}·节点 {+0 键·+4 next·+0x14 名串·+0x18 主对象句柄}＝e0326
    L331 布局 join（键域 +0 对合）。业务链＝条目名 Storm!590 规整→桶址→键等＋Ordinal_509
    串等＝**大小写无关模型名哈希**（CModelNameHash＝MPQ 模型名规整语义对合）。
  - 沿留④闭＝0x6f13f1bf 容器＝[0x6f13f1b0,0x6f13f231) 129B 47 ins＝**全局条目数组装载体**
    （0x6f13xxxx 模型装载带·全量编排体 0x6f1260c0〔R141/e0326 L212 既档·272B 98 条 ret 8
    本刀零重证复钉〕链尾站 0x6f1261ab `mov edx,0x6fbc6b34`→0x6f1261b2 `call 0x6f13f1b0`·
    体内 0x6f13f1bf `call 0x6f12d330` resize＝写方链）＝**模型装载域窗体级**（容器归属
    登记·勿取清单）；0x6f12d53f 容器＝[0x6f12d4a0,0x6f12d595) 245B 97 ins（0x6f12xxxx
    带·e0302 域件·extent 站级登记）。stride 0x50 条目布局＝读面仅 [条目]→Ordinal_590
    （首域＝名字载体）·写方＝0x6f13f1b0（模型装载域窗）＝沿留维持＋读面登记。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋导入表解析＋E8/imm32 扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx20_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx20-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx17-ev/（recon9–10）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx20-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []

SHADOW_LOOKUP = 0x6f12b6a0
WRAP694 = 0x6f120694        # Storm.dll!Ordinal_590 直槽
CMP682 = 0x6f120682         # Storm.dll!Ordinal_509 直槽
CMP_WRAP = 0x6f120682
LOADHOST = 0x6f1260c0       # 全量编排体（R141/e0326 既档·extent 复钉）
LOADER13 = 0x6f13f1b0       # 全局条目数组装载体（模型装载域窗·容器归属登记）
TAILBODY = 0x6f12d4a0       # 0x6f12d53f 容器（e0302 域件·extent 站级）
LOOKUP1 = 0x6f12b630
LOOKUP3 = 0x6f12b740
IAT590 = 0x6f94e6c0
IAT509 = 0x6f94e6b4
IAT543 = 0x6f94e6e4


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
_e = struct.unpack_from('<I', DATA, 0x3C)[0]
IMAGE_BASE = struct.unpack_from('<I', DATA, _e + 24 + 28)[0]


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
                break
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


def resolve_imports():
    e = struct.unpack_from('<I', DATA, 0x3C)[0]
    optsz = struct.unpack_from('<H', DATA, e + 20)[0]
    opt = e + 24
    imp_rva = struct.unpack_from('<I', DATA, opt + 96 + 8)[0]
    d = va2off(IMAGE_BASE + imp_rva)
    out = {}
    while True:
        ilt, ts, fc, name_rva, ft = struct.unpack_from('<IIIII', DATA, d)
        if ilt == 0 and ft == 0:
            break
        dllname = cstrz(IMAGE_BASE + name_rva).decode('ascii', 'replace')
        i = 0
        while True:
            intv = struct.unpack_from('<I', DATA, va2off(IMAGE_BASE + ilt) + 4 * i)[0]
            iatv = struct.unpack_from('<I', DATA, va2off(IMAGE_BASE + ft) + 4 * i)[0]
            if intv == 0 and iatv == 0:
                break
            iat_va = IMAGE_BASE + ft + 4 * i
            if intv & 0x80000000:
                out[iat_va] = (dllname, intv & 0x7fffffff)
            i += 1
        d += 20
    return out


# ---- S0 sha 门 ----
check('S0_dll_sha', sha256_file(DLL) == DLL_SHA, sha256_file(DLL))
check('S0_exe_sha', sha256_file(EXE) == EXE_SHA, sha256_file(EXE))

# ---- S1 FF25 直槽字节钉＋IAT ordinal 解析自证 ----
check('S1_wrap694_bytes', cbytes(WRAP694, 6).hex() == 'ff25c0e6946f', cbytes(WRAP694, 6).hex())
check('S1_cmp682_bytes', cbytes(CMP682, 6).hex() == 'ff25b4e6946f', cbytes(CMP682, 6).hex())
imps = resolve_imports()
EXPECT = {
    IAT590: ('Storm.dll', 590),
    IAT509: ('Storm.dll', 509),
    IAT543: ('Storm.dll', 543),
    0x6f94e5c8: ('Storm.dll', 403),
    0x6f94e678: ('Storm.dll', 401),
    0x6f94e67c: ('Storm.dll', 405),
}
for iat, want in sorted(EXPECT.items()):
    got = imps.get(iat)
    check('S1_iat_%x' % iat, got == want, 'got %s want %s' % (got, want))

# ---- S2 shadow 键查全形站钉（62 条 138B ret 4）----
R = expect_pinned(SHADOW_LOOKUP, 'S2_lookup_extent', 62, 0x6f12b72a)
expect_ins(R, 0x6f12b6aa, 'cmp dword ptr [esi + 0x24], -1', 'S2_initgate')
expect_ins(R, 0x6f12b6bb, 'mov edi, dword ptr [ebp + 8]', 'S2_entry')
expect_ins(R, 0x6f12b6be, 'push edi', 'S2_push_entry')
expect_call(R, 0x6f12b6bf, WRAP694, 'S2_ord590')
expect_ins(R, 0x6f12b6c4, 'mov ebx, eax', 'S2_key')
expect_ins(R, 0x6f12b6c8, 'and ecx, dword ptr [esi + 0x24]', 'S2_mask')
expect_ins(R, 0x6f12b6cb, 'lea edx, [ecx + ecx*2]', 'S2_bucket_idx')
expect_ins(R, 0x6f12b6ce, 'mov ecx, dword ptr [esi + 0x1c]', 'S2_buckets')
expect_ins(R, 0x6f12b6d1, 'mov esi, dword ptr [ecx + edx*4 + 8]', 'S3_count')
expect_ins(R, 0x6f12b6e0, 'cmp dword ptr [esi], ebx', 'S2_keycmp')
expect_ins(R, 0x6f12b6e4, 'mov eax, dword ptr [esi + 0x14]', 'S2_node_name')
expect_ins(R, 0x6f12b6e7, 'cmp eax, edi', 'S2_ptr_fast')
expect_ins(R, 0x6f12b6eb, 'push 0x7fffffff', 'S2_len_cap')
expect_ins(R, 0x6f12b6f0, 'push edi', 'S2_push_arg')
expect_ins(R, 0x6f12b6f1, 'push eax', 'S2_push_node_name')
expect_call(R, 0x6f12b6f2, CMP_WRAP, 'S2_ord509')
expect_ins(R, 0x6f12b70c, 'mov esi, dword ptr [eax + esi + 4]', 'S2_next')
expect_ins(R, 0x6f12b71c, 'ret 4', 'S2_ret_miss')
expect_ins(R, 0x6f12b727, 'ret 4', 'S2_ret_hit')

# ---- S3 两容器 extent＋站钉 ----
R = expect_pinned(LOADER13, 'S3_loader13_extent', 47, 0x6f13f231)
expect_call(R, 0x6f13f1bf, 0x6f12d330, 'S3_loader13_resize')
R = expect_pinned(TAILBODY, 'S3_tailbody_extent', 97, 0x6f12d595)
expect_call(R, 0x6f12d53f, 0x6f12db20, 'S3_tailbody_unlink')

# ---- S4 全量编排体 extent 复钉（R141/e0326 既档引用零重证）----
R = expect_pinned(LOADHOST, 'S4_orch_extent', 98, 0x6f1261d0)
expect_call(R, 0x6f1260d1, 0x6f13c3e0, 'S4_orch_c1')
expect_ins(R, 0x6f1261ab, 'mov edx, 0x6fbc6b34', 'S4_orch_mgr')
expect_call(R, 0x6f1261b2, LOADER13, 'S4_orch_loader')
expect_ins(R, 0x6f1261c4, 'ret 8', 'S4_orch_ret')

# ---- S5 桶查族三尺寸复钉＋Ordinal_509 长帽站 ----
R = expect_pinned(LOOKUP1, 'S5_lookup1_extent', 49, 0x6f12b6a0)
expect_ins(R, 0x6f12b664, 'push 0x7fffffff', 'S5_lookup1_cap')
R = expect_pinned(SHADOW_LOOKUP, 'S5_lookup2_extent', 62, 0x6f12b72a)
R = expect_pinned(LOOKUP3, 'S5_lookup3_extent', 61, 0x6f12b7dc)
expect_ins(R, 0x6f12b786, 'push 0x7fffffff', 'S5_lookup3_cap')

# ---- 摘要 ----
SUM.append('RENDER-MTX20-EV zero-bridge probe (worldrender ledger w44 round 146, MTX17 relay-3)')
SUM.append('S0 sha gates: DLL/EXE ok')
SUM.append('S1 FF25 stubs + import resolution: 6f120694->IAT 6f94e6c0 = Storm.dll!Ordinal_590 / '
           '6f120682->IAT 6f94e6b4 = Storm.dll!Ordinal_509 / 543 + 403/401/405 re-pin')
SUM.append('S2 shadow lookup full form: 62 ins 138B ret4 = Ordinal_590 key + ptr-fast-path + Ordinal_509 cmp')
SUM.append('S3 containers: loader13 [0x6f13f1b0,0x6f13f231) 47/129B (model-load domain) / '
           'tailbody [0x6f12d4a0,0x6f12d595) 97/245B')
SUM.append('S4 orchestrator 0x6f1260c0 98/272B ret8 re-pin (R141/e0326 archived, mgr->loader tail)')
SUM.append('S5 bucket-lookup family sizes 112/138/156B re-pin')
SUM.append('checks passed: %d / failed: %d' % (len(PASS), len(FAILS)))

WRITE_MODE = '--write' in sys.argv
CHECK_MODE = '--check' in sys.argv

print('PASS %d / FAIL %d / total %d' % (len(PASS), len(FAILS), len(PASS) + len(FAILS)))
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
