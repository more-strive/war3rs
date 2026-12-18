#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-DEFSUP-R527 探针（battle 台账 R526 后·纯取证零码）— 零桥 capstone 真字节直读。

消费面＝R526 沿留移交①②（EV13 未决①②·EV13 原文不回改·读法精化随注）：
  ①FUN_6f696560 own-body 全转录＝查/建容器桶查找体〔0x6f696560,0x6f6965b5) 85B/41 条·首 ret 假界
    第三形态（命中支 0x6f6965ad 在 ret@0x6f6965aa 之后·真界 0x6f6965b5·cc×11 垫）＝[esi+0x24] 掩码
    -1 空容器门→idx=hash&mask→桶 stride 12B（idx*3*4·[esi+0x1c] 桶基）→[edi+8] 链头→节点链
    {[+0]=hash/[+4]=next/[+0x14]=键} 匹配 (hash, *arg2)→命中返节点／未中返 0。
  ②0x6f68ee20 own-body 全转录＝查表布尔查询体〔0x6f68ee20,0x6f68ee68) 72B/31 条·双出口 ret 4
    （R524 EV13 首录壳→本刀 31 条全谱·读法精化两笔＝序言实 5B 补钉 push esi 站 0x6f68ee24＋
    FUN_6f68fe20 站实参形 (this=[eax+0x18], arg1=&[ebp-4], arg2=esi 键源)——FUN_6f689d70 loop
    同形互证 arg1=out/arg2=键·callee ret 8·pop esi=序言保存恢复）。
  ③FUN_6f689d70 own-body 段拆＝extent〔0x6f689d70,0x6f68a42d) 0x6BD=1725B/578 条·>1KB 拆段刀
    （零桥教训 140·段界取 call 站相界）＝段一〔d70,e08) 152B/55 条（哈希/插入/建档门/早退）＋
    段二〔e08,e9a) 146B/38 条（字段装载/循环门前）＋真尾出口〔a41a,a42d) 19B/10 条 全转录；
    loop 域〔e9a,a41a) 结构 census 机械枚举（逐站转录留沿留另批成段）。
零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台。
"""
import sys, os, io, struct, hashlib
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
import capstone

GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'defsup-r527.txt')
WRITE, CHECK = '--write' in sys.argv, '--check' in sys.argv
PASS = FAIL = 0
LINES = []
def say(m): LINES.append(m); print(m)
def check(c, m):
    global PASS, FAIL
    if c: PASS += 1; say(f'[PASS] {m}')
    else: FAIL += 1; say(f'[FAIL] {m}')
data = open(GAME_DLL, 'rb').read()
sha = hashlib.sha256(data).hexdigest()
check(sha == 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a', f'S0 sha 门 {sha[:16]}')
pe_off = struct.unpack_from('<I', data, 0x3C)[0]
nsec = struct.unpack_from('<H', data, pe_off + 6)[0]
opt_sz = struct.unpack_from('<H', data, pe_off + 20)[0]
img_base = struct.unpack_from('<I', data, pe_off + 24 + 28)[0]
secs = []
for i in range(nsec):
    o = pe_off + 24 + opt_sz + i * 40
    vsz, rva, rsz, raw = struct.unpack_from('<IIII', data, o + 8)
    secs.append((img_base + rva, vsz, raw, rsz))
def rd(va, n):
    for sva, vsz, raw, rsz in secs:
        if sva <= va < sva + max(vsz, rsz):
            off = va - sva
            if off >= rsz: return b'\x00' * n
            return data[raw + off:raw + off + n]
    return None
TEXT_VA = 0x6F001000
for sva, vsz, raw, rsz in secs:
    if sva == TEXT_VA: TEXT_BLOB = data[raw:raw + rsz]
_md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
def disasm_rows(start, end):
    return [(i.address, i.bytes.hex(), i.mnemonic, i.op_str) for i in _md.disasm(rd(start, end - start), start)]
def rel_callers(t):
    out = []
    for i in range(len(TEXT_BLOB) - 5):
        if TEXT_BLOB[i] in (0xE8, 0xE9) and TEXT_VA + i + 5 + struct.unpack_from('<i', TEXT_BLOB, i + 1)[0] == t:
            out.append(TEXT_VA + i)
    return out
def pin(va, n, expect, label):
    got = rd(va, n)
    check(got is not None and got.hex() == expect, f'{label} @0x{va:08x}')
def cstr(va, maxlen=32):
    b = rd(va, maxlen); i = b.find(b'\x00')
    return b[:i if i >= 0 else maxlen].decode('ascii', errors='replace')
def seq_check(start, end, table, label):
    rows = disasm_rows(start, end)
    ok = len(rows) == len(table) and all(
        a == t[0] and b == t[1] and m == t[2] and o == t[3] for (a, b, m, o), t in zip(rows, table))
    check(ok, f'{label}＝SEQ 四元组全谱恒等 {len(rows)}/{len(table)} 条')
    if ok:
        for a, b, m, o in rows:
            say(f'  SEQ {a:08x}  {b:<16} {m} {o}')
    return rows

T_L = [
    (0x6F696560, '55', 'push', 'ebp'),
    (0x6F696561, '8bec', 'mov', 'ebp, esp'),
    (0x6F696563, '56', 'push', 'esi'),
    (0x6F696564, '8bf1', 'mov', 'esi, ecx'),
    (0x6F696566, '8b4624', 'mov', 'eax, dword ptr [esi + 0x24]'),
    (0x6F696569, '83f8ff', 'cmp', 'eax, -1'),
    (0x6F69656C, '7507', 'jne', '0x6f696575'),
    (0x6F69656E, '33c0', 'xor', 'eax, eax'),
    (0x6F696570, '5e', 'pop', 'esi'),
    (0x6F696571, '5d', 'pop', 'ebp'),
    (0x6F696572, 'c20800', 'ret', '8'),
    (0x6F696575, '8b5508', 'mov', 'edx, dword ptr [ebp + 8]'),
    (0x6F696578, '23c2', 'and', 'eax, edx'),
    (0x6F69657A, '57', 'push', 'edi'),
    (0x6F69657B, '8d0c40', 'lea', 'ecx, [eax + eax*2]'),
    (0x6F69657E, '8b461c', 'mov', 'eax, dword ptr [esi + 0x1c]'),
    (0x6F696581, '8d3c88', 'lea', 'edi, [eax + ecx*4]'),
    (0x6F696584, '8b4f08', 'mov', 'ecx, dword ptr [edi + 8]'),
    (0x6F696587, '85c9', 'test', 'ecx, ecx'),
    (0x6F696589, '7e1a', 'jle', '0x6f6965a5'),
    (0x6F69658B, '8b750c', 'mov', 'esi, dword ptr [ebp + 0xc]'),
    (0x6F69658E, '8bff', 'mov', 'edi, edi'),
    (0x6F696590, '3911', 'cmp', 'dword ptr [ecx], edx'),
    (0x6F696592, '7507', 'jne', '0x6f69659b'),
    (0x6F696594, '8b4114', 'mov', 'eax, dword ptr [ecx + 0x14]'),
    (0x6F696597, '3b06', 'cmp', 'eax, dword ptr [esi]'),
    (0x6F696599, '7412', 'je', '0x6f6965ad'),
    (0x6F69659B, '8b07', 'mov', 'eax, dword ptr [edi]'),
    (0x6F69659D, '8b4c0804', 'mov', 'ecx, dword ptr [eax + ecx + 4]'),
    (0x6F6965A1, '85c9', 'test', 'ecx, ecx'),
    (0x6F6965A3, '7feb', 'jg', '0x6f696590'),
    (0x6F6965A5, '5f', 'pop', 'edi'),
    (0x6F6965A6, '33c0', 'xor', 'eax, eax'),
    (0x6F6965A8, '5e', 'pop', 'esi'),
    (0x6F6965A9, '5d', 'pop', 'ebp'),
    (0x6F6965AA, 'c20800', 'ret', '8'),
    (0x6F6965AD, '5f', 'pop', 'edi'),
    (0x6F6965AE, '8bc1', 'mov', 'eax, ecx'),
    (0x6F6965B0, '5e', 'pop', 'esi'),
    (0x6F6965B1, '5d', 'pop', 'ebp'),
    (0x6F6965B2, 'c20800', 'ret', '8'),
]

T_N = [
    (0x6F68EE20, '55', 'push', 'ebp'),
    (0x6F68EE21, '8bec', 'mov', 'ebp, esp'),
    (0x6F68EE23, '51', 'push', 'ecx'),
    (0x6F68EE24, '56', 'push', 'esi'),
    (0x6F68EE25, '8bf2', 'mov', 'esi, edx'),
    (0x6F68EE27, 'e834039cff', 'call', '0x6f04f160'),
    (0x6F68EE2C, '33d2', 'xor', 'edx, edx'),
    (0x6F68EE2E, '8bc8', 'mov', 'ecx, eax'),
    (0x6F68EE30, 'e8bbffffff', 'call', '0x6f68edf0'),
    (0x6F68EE35, '85c0', 'test', 'eax, eax'),
    (0x6F68EE37, '7509', 'jne', '0x6f68ee42'),
    (0x6F68EE39, '33c0', 'xor', 'eax, eax'),
    (0x6F68EE3B, '5e', 'pop', 'esi'),
    (0x6F68EE3C, '8be5', 'mov', 'esp, ebp'),
    (0x6F68EE3E, '5d', 'pop', 'ebp'),
    (0x6F68EE3F, 'c20400', 'ret', '4'),
    (0x6F68EE42, '83782c00', 'cmp', 'dword ptr [eax + 0x2c], 0'),
    (0x6F68EE46, '74f1', 'je', '0x6f68ee39'),
    (0x6F68EE48, '56', 'push', 'esi'),
    (0x6F68EE49, '8d4dfc', 'lea', 'ecx, [ebp - 4]'),
    (0x6F68EE4C, '51', 'push', 'ecx'),
    (0x6F68EE4D, '8d4818', 'lea', 'ecx, [eax + 0x18]'),
    (0x6F68EE50, 'e8cb0f0000', 'call', '0x6f68fe20'),
    (0x6F68EE55, '5e', 'pop', 'esi'),
    (0x6F68EE56, '8b08', 'mov', 'ecx, dword ptr [eax]'),
    (0x6F68EE58, '8b4508', 'mov', 'eax, dword ptr [ebp + 8]'),
    (0x6F68EE5B, '8908', 'mov', 'dword ptr [eax], ecx'),
    (0x6F68EE5D, 'b801000000', 'mov', 'eax, 1'),
    (0x6F68EE62, '8be5', 'mov', 'esp, ebp'),
    (0x6F68EE64, '5d', 'pop', 'ebp'),
    (0x6F68EE65, 'c20400', 'ret', '4'),
]

T_BH = [
    (0x6F689D70, '55', 'push', 'ebp'),
    (0x6F689D71, '8bec', 'mov', 'ebp, esp'),
    (0x6F689D73, '81ec94000000', 'sub', 'esp, 0x94'),
    (0x6F689D79, 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'),
    (0x6F689D7E, '33c5', 'xor', 'eax, ebp'),
    (0x6F689D80, '8945fc', 'mov', 'dword ptr [ebp - 4], eax'),
    (0x6F689D83, '53', 'push', 'ebx'),
    (0x6F689D84, '56', 'push', 'esi'),
    (0x6F689D85, '57', 'push', 'edi'),
    (0x6F689D86, '8bf9', 'mov', 'edi, ecx'),
    (0x6F689D88, '8d4db0', 'lea', 'ecx, [ebp - 0x50]'),
    (0x6F689D8B, '897db0', 'mov', 'dword ptr [ebp - 0x50], edi'),
    (0x6F689D8E, 'e87d09afff', 'call', '0x6f17a710'),
    (0x6F689D93, '6a00', 'push', '0'),
    (0x6F689D95, '8bf0', 'mov', 'esi, eax'),
    (0x6F689D97, 'b928cdbe6f', 'mov', 'ecx, 0x6fbecd28'),
    (0x6F689D9C, '6a00', 'push', '0'),
    (0x6F689D9E, '56', 'push', 'esi'),
    (0x6F689D9F, 'e8dcb30000', 'call', '0x6f695180'),
    (0x6F689DA4, '8bd8', 'mov', 'ebx, eax'),
    (0x6F689DA6, '57', 'push', 'edi'),
    (0x6F689DA7, '895d84', 'mov', 'dword ptr [ebp - 0x7c], ebx'),
    (0x6F689DAA, '8933', 'mov', 'dword ptr [ebx], esi'),
    (0x6F689DAC, '8d7318', 'lea', 'esi, [ebx + 0x18]'),
    (0x6F689DAF, '8b4db0', 'mov', 'ecx, dword ptr [ebp - 0x50]'),
    (0x6F689DB2, '894b14', 'mov', 'dword ptr [ebx + 0x14], ecx'),
    (0x6F689DB5, '8bce', 'mov', 'ecx, esi'),
    (0x6F689DB7, '89b578ffffff', 'mov', 'dword ptr [ebp - 0x88], esi'),
    (0x6F689DBD, 'e86ec50000', 'call', '0x6f696330'),
    (0x6F689DC2, '837e0400', 'cmp', 'dword ptr [esi + 4], 0'),
    (0x6F689DC6, '7406', 'je', '0x6f689dce'),
    (0x6F689DC8, '837e0800', 'cmp', 'dword ptr [esi + 8], 0'),
    (0x6F689DCC, '750a', 'jne', '0x6f689dd8'),
    (0x6F689DCE, '837e0c00', 'cmp', 'dword ptr [esi + 0xc], 0'),
    (0x6F689DD2, '7504', 'jne', '0x6f689dd8'),
    (0x6F689DD4, '33c0', 'xor', 'eax, eax'),
    (0x6F689DD6, 'eb05', 'jmp', '0x6f689ddd'),
    (0x6F689DD8, 'b801000000', 'mov', 'eax, 1'),
    (0x6F689DDD, 'bad4dda46f', 'mov', 'edx, 0x6fa4ddd4'),
    (0x6F689DE2, '89432c', 'mov', 'dword ptr [ebx + 0x2c], eax'),
    (0x6F689DE5, '8bcf', 'mov', 'ecx, edi'),
    (0x6F689DE7, 'e8448ec9ff', 'call', '0x6f322c30'),
    (0x6F689DEC, '837b2c00', 'cmp', 'dword ptr [ebx + 0x2c], 0'),
    (0x6F689DF0, '894328', 'mov', 'dword ptr [ebx + 0x28], eax'),
    (0x6F689DF3, '7513', 'jne', '0x6f689e08'),
    (0x6F689DF5, '5f', 'pop', 'edi'),
    (0x6F689DF6, '5e', 'pop', 'esi'),
    (0x6F689DF7, '33c0', 'xor', 'eax, eax'),
    (0x6F689DF9, '5b', 'pop', 'ebx'),
    (0x6F689DFA, '8b4dfc', 'mov', 'ecx, dword ptr [ebp - 4]'),
    (0x6F689DFD, '33cd', 'xor', 'ecx, ebp'),
    (0x6F689DFF, 'e821730e00', 'call', '0x6f771125'),
    (0x6F689E04, '8be5', 'mov', 'esp, ebp'),
    (0x6F689E06, '5d', 'pop', 'ebp'),
    (0x6F689E07, 'c3', 'ret', ''),
]

T_BM = [
    (0x6F689E08, 'ff3544a0b66f', 'push', 'dword ptr [0x6fb6a044]'),
    (0x6F689E0E, '8bce', 'mov', 'ecx, esi'),
    (0x6F689E10, 'e87b640000', 'call', '0x6f690290'),
    (0x6F689E15, '8bce', 'mov', 'ecx, esi'),
    (0x6F689E17, '8983f8010000', 'mov', 'dword ptr [ebx + 0x1f8], eax'),
    (0x6F689E1D, 'e8ae530000', 'call', '0x6f68f1d0'),
    (0x6F689E22, '8bce', 'mov', 'ecx, esi'),
    (0x6F689E24, '894330', 'mov', 'dword ptr [ebx + 0x30], eax'),
    (0x6F689E27, 'e844500000', 'call', '0x6f68ee70'),
    (0x6F689E2C, '894334', 'mov', 'dword ptr [ebx + 0x34], eax'),
    (0x6F689E2F, '8bce', 'mov', 'ecx, esi'),
    (0x6F689E31, 'ff355ca0b66f', 'push', 'dword ptr [0x6fb6a05c]'),
    (0x6F689E37, 'e854640000', 'call', '0x6f690290'),
    (0x6F689E3C, 'f7d8', 'neg', 'eax'),
    (0x6F689E3E, '8bce', 'mov', 'ecx, esi'),
    (0x6F689E40, '1bc0', 'sbb', 'eax, eax'),
    (0x6F689E42, 'f7d8', 'neg', 'eax'),
    (0x6F689E44, '894338', 'mov', 'dword ptr [ebx + 0x38], eax'),
    (0x6F689E47, 'ff3560a0b66f', 'push', 'dword ptr [0x6fb6a060]'),
    (0x6F689E4D, 'e83e640000', 'call', '0x6f690290'),
    (0x6F689E52, '89433c', 'mov', 'dword ptr [ebx + 0x3c], eax'),
    (0x6F689E55, '8bce', 'mov', 'ecx, esi'),
    (0x6F689E57, 'ff3564a0b66f', 'push', 'dword ptr [0x6fb6a064]'),
    (0x6F689E5D, 'e82e640000', 'call', '0x6f690290'),
    (0x6F689E62, '894340', 'mov', 'dword ptr [ebx + 0x40], eax'),
    (0x6F689E65, '8bce', 'mov', 'ecx, esi'),
    (0x6F689E67, 'ff3568a0b66f', 'push', 'dword ptr [0x6fb6a068]'),
    (0x6F689E6D, 'e81e640000', 'call', '0x6f690290'),
    (0x6F689E72, '894344', 'mov', 'dword ptr [ebx + 0x44], eax'),
    (0x6F689E75, '8bce', 'mov', 'ecx, esi'),
    (0x6F689E77, 'ff356ca0b66f', 'push', 'dword ptr [0x6fb6a06c]'),
    (0x6F689E7D, 'e80e640000', 'call', '0x6f690290'),
    (0x6F689E82, 'ff733c', 'push', 'dword ptr [ebx + 0x3c]'),
    (0x6F689E85, '8d4b4c', 'lea', 'ecx, [ebx + 0x4c]'),
    (0x6F689E88, '894348', 'mov', 'dword ptr [ebx + 0x48], eax'),
    (0x6F689E8B, 'e8d0de0000', 'call', '0x6f697d60'),
    (0x6F689E90, '837b3c00', 'cmp', 'dword ptr [ebx + 0x3c], 0'),
    (0x6F689E94, '0f8680050000', 'jbe', '0x6f68a41a'),
]

T_BT = [
    (0x6F68A41A, '8b4dfc', 'mov', 'ecx, dword ptr [ebp - 4]'),
    (0x6F68A41D, '8bc3', 'mov', 'eax, ebx'),
    (0x6F68A41F, '5f', 'pop', 'edi'),
    (0x6F68A420, '5e', 'pop', 'esi'),
    (0x6F68A421, '33cd', 'xor', 'ecx, ebp'),
    (0x6F68A423, '5b', 'pop', 'ebx'),
    (0x6F68A424, 'e8fc6c0e00', 'call', '0x6f771125'),
    (0x6F68A429, '8be5', 'mov', 'esp, ebp'),
    (0x6F68A42B, '5d', 'pop', 'ebp'),
    (0x6F68A42C, 'c3', 'ret', ''),
]

X_PADL = 'cccccccccccccccccccccc'
X_NBRL = '558bec6aff6888d092'
X_NBRN = '83790c'
X_HOSTPRE = 'cccccccc'
X_HOSTPRO = '558bec'
X_NEXTCC = 'cccccccc'
X_NEXTPRO = '558bec'
X_CHAIN1 = '8b55fc8d45f8508bcbe80b76030085c075388b55'
X_CHAIN2 = '8b55fc8d45f8508bcbe809cb0500'
X_CHAIN3 = '8b55fc8d45f8508bcbe887860000'
X_R180 = 'c20c00'
X_PADB = 'cccccc'
X_NBRB = '558bec'
X_BACKEDGE = '0f8296faffff'
X_STRIDE = '8345bc68'
X_CAD = '43616368654162696c6974794461746100'
X_LOOPN = 475
X_DEDUP = 19
X_SSTR = [
    (0x6F689EC2, 0x6FB6A088),
    (0x6F689EEB, 0x6FB6A038),
    (0x6F689F13, 0x6FB6A03C),
    (0x6F689F3B, 0x6FB6A040),
    (0x6F689F69, 0x6FB6A070),
    (0x6F689F9D, 0x6FB6A078),
    (0x6F689FD2, 0x6FB6A080),
    (0x6F68A007, 0x6FB6A084),
    (0x6F68A03C, 0x6FB6A07C),
    (0x6F68A080, 0x6FB6A074),
    (0x6F68A0AF, 0x6FB6A08C),
    (0x6F68A0DE, 0x6FB6A090),
    (0x6F68A10D, 0x6FB6A094),
    (0x6F68A13C, 0x6FB6A01C),
    (0x6F68A16B, 0x6FB6A020),
    (0x6F68A1A0, 0x6FB6A024),
    (0x6F68A1CF, 0x6FB6A028),
    (0x6F68A1FE, 0x6FB6A02C),
    (0x6F68A22D, 0x6FB6A030),
    (0x6F68A25C, 0x6FB6A034),
]
X_FE20 = [
    (0x6F689ED4, 2, 'N'),
    (0x6F689FB2, 2, 4),
    (0x6F689FE7, 2, 8),
    (0x6F68A01C, 2, 12),
    (0x6F68A092, 2, 24),
    (0x6F68A0C1, 2, 28),
    (0x6F68A0F0, 2, 32),
    (0x6F68A11F, 2, 36),
    (0x6F68A14E, 2, 40),
    (0x6F68A180, 2, 44),
    (0x6F68A1B2, 2, 48),
    (0x6F68A1E1, 2, 52),
    (0x6F68A210, 2, 56),
    (0x6F68A23F, 2, 60),
    (0x6F68A26E, 2, 64),
]
X_TAILMULTI = [
    (0x6F04F160, 3),
    (0x6F12068E, 2),
    (0x6F1206E2, 2),
    (0x6F68A470, 2),
    (0x6F696F10, 2),
    (0x6F7716BA, 2),
]
X_B90 = [
    (0x6F689EF9,),
    (0x6F689F21,),
    (0x6F689F49,),
    (0x6F689F7D,),
]
X_B290 = [
    (0x6F68A04A,),
]
X_CLAMP = [
    (0x6F68A062,),
]

say('== S1 FUN_6f696560 own-body 全转录＝查/建容器桶查找体 ==')
seq_check(0x6F696560, 0x6F6965B5, T_L, 'FUN_6f696560〔0x6f696560,0x6f6965b5) 85B/41 条')
pin(0x6F6965B5, 11, X_PADL, '尾垫 cc×11（0x6f6965b5..bf·首 ret 假界第三形态→真界 0x6f6965b5）')
pin(0x6F6965C0, 9, X_NBRL, '邻体 0x6f6965c0 SEH 序言（extent 真界互证）')
check(rel_callers(0x6F696560) == [0x6F68EE0B], f'FUN_6f696560 caller 谱恰 1 站 0x6f68ee0b（FUN_6f68edf0 私有查·实 {[hex(x) for x in rel_callers(0x6F696560)]}）')
check(struct.unpack('<I', rd(0x6FBECD28, 4))[0] == 0, '[0x6fbecd28]=0x0 复验（.data 惰建容器槽·EV13 既钉）')

say('== S2 0x6f68ee20 own-body 全转录＝查表布尔查询体（EV13 壳→31 条全谱·读法精化两笔） ==')
seq_check(0x6F68EE20, 0x6F68EE68, T_N, '0x6f68ee20〔0x6f68ee20,0x6f68ee68) 72B/31 条')
pin(0x6F68EE68, 8, 'cccccccccccccccc', '尾垫 cc×8 复验（0x6f68ee68..6f·EV13 既钉）')
pin(0x6F68EE70, 3, X_NBRN, '邻体 0x6f68ee70 序言（FUN_6f689d70 段二站 0x6f689e27 调用之·零既档 own-body）')
check(rel_callers(0x6F68EE20) == [0x6F632312], f'0x6f68ee20 caller 谱恰 1 站 0x6f632312（实 {[hex(x) for x in rel_callers(0x6F68EE20)]}）')
pin(0x6F63227C, 4, X_HOSTPRE, '宿主 0x6f632280 前垫 cc（宿主候选体界左沿）')
pin(0x6F632280, 3, X_HOSTPRO, '宿主候选体序言 55 8b ec @0x6f632280（站 0x6f632312 回溯最近序言·教训 155）')
pin(0x6F6323AC, 4, X_NEXTCC, '宿主候选右沿前垫 cc（次体序言 0x6f6323b0）')
pin(0x6F6323B0, 3, X_NEXTPRO, '次体序言 55 8b ec @0x6f6323b0＝宿主候选 extent 线性域右界（站∈[0x6f632280,0x6f6323b0)）')
pin(0x6F6322F7, 20, X_CHAIN1, '三探针回退链环一＝mov edx,[ebp-4]/lea eax,[ebp-8]/push/mov ecx,ebx/call 0x6f669910（零既档）')
pin(0x6F632309, 14, X_CHAIN2, '链环二＝同形四站→call 0x6f68ee20（本刀②体·中环）')
pin(0x6F63231B, 14, X_CHAIN3, '链环三＝同形四站→call 0x6f63a9b0（零既档·首中即停 test/jne 0x6f632341）')
_t312 = 0x6F632312 + 5 + struct.unpack('<i', rd(0x6F632312 + 1, 4))[0]
check(_t312 == 0x6F68EE20, f'站 0x6f632312 rel32 目标恒等 0x6f68ee20（实 0x{_t312:08x}）')

say('== S3 FUN_6f689d70 own-body 段拆＝建档体 1725B/578 条（>1KB 拆段刀·零桥教训 140） ==')
_rows_all = disasm_rows(0x6F689D70, 0x6F68A42D)
check(len(_rows_all) == 578 and 0x6F68A42D - 0x6F689D70 == 0x6BD,
      f'FUN_6f689d70 extent〔0x6f689d70,0x6f68a42d) 0x6BD=1725B/578 条（实 {len(_rows_all)}·{0x6F68A42D-0x6F689D70}B）')
seq_check(0x6F689D70, 0x6F689E08, T_BH, '段一〔0x6f689d70,0x6f689e08) 152B/55 条（哈希/插入/建档门/早退出口）')
seq_check(0x6F689E08, 0x6F689E9A, T_BM, '段二〔0x6f689e08,0x6f689e9a) 146B/38 条（字段装载/循环门前）')
seq_check(0x6F68A41A, 0x6F68A42D, T_BT, '真尾出口〔0x6f68a41a,0x6f68a42d) 19B/10 条（cookie 核/bare ret eax=ebx）')
pin(0x6F68A42D, 3, X_PADB, '尾垫 cc×3（0x6f68a42d..2f·尾桩 cc 数不定形）')
pin(0x6F68A430, 3, X_NBRB, '邻体 0x6f68a430 序言（extent 真界）')
pin(0x6F17A75C, 1, 'c3', 'FUN_6f17a710 尾 bare ret（cdecl 不清栈→&键槽 leftover 留至 FUN_6f696560 ret 8 清＝EV13 调用序栈账闭环）')
pin(0x6F695219, 3, X_R180, 'FUN_6f695180 尾 ret 0xc（清 3 栈参＝插入/分配体·零既档 own-body）')
check(rel_callers(0x6F689D70) == [0x6F68EE16], f'FUN_6f689d70 caller 谱恰 1 站 0x6f68ee16（FUN_6f68edf0 私有建档·实 {[hex(x) for x in rel_callers(0x6F689D70)]}）')
check(rel_callers(0x6F695180) == [0x6F689D9F, 0x6F695F4E], f'FUN_6f695180 caller 谱恰 2 站 0x6f689d9f/0x6f695f4e（实 {[hex(x) for x in rel_callers(0x6F695180)]}）')
check(len(rel_callers(0x6F696330)) == 10, f'FUN_6f696330 caller 谱恰 10 站（0x6f689dbd∈建档体·实 {len(rel_callers(0x6F696330))}）')

say('-- S3b loop 域〔0x6f689e9a,0x6f68a41a) 结构 census（机械枚举·逐站转录留沿留另批成段） --')
LOOPINS = disasm_rows(0x6F689E9A, 0x6F68A41A)
check(len(LOOPINS) == X_LOOPN, f'loop 域条数 {X_LOOPN}（实 {len(LOOPINS)}）')
pin(0x6F68A414, 6, X_BACKEDGE, '回边站 0x6f68a414＝jbe 0x6f689eb0（levels 计数循环）')
pin(0x6F68A404, 4, X_STRIDE, 'stride 站 0x6f68a404＝add [ebp-0x44],0x68（元素 stride 0x68）')
pin(0x6F689F4E, 3, '8b7354', '元素基址装载 0x6f689f4e＝mov esi,[ebx+0x54]（[ebx+0x54]=元素数组域）')
pin(0x6F68A411, 3, '3b433c', '循环界站 0x6f68a411＝cmp eax,[ebx+0x3c]（levels 计数·段二站 0x6f689e52 写）')
def _slot_of(rows, idx):
    slot = None
    for j in range(idx - 1, max(0, idx - 9), -1):
        p = rows[j]
        if p[2] == 'push' and 'dword ptr [0x6' in p[3]:
            try:
                v = int(p[3].split('[', 1)[1].split(']', 1)[0], 16)
            except ValueError:
                continue
            if 0x6FB6A000 <= v < 0x6FB6B000:
                slot = v; break
    return slot
sstr = []
for idx, r in enumerate(LOOPINS):
    if r[2] == 'call' and r[3] == '0x6f1205d4':
        sstr.append((r[0], _slot_of(LOOPINS, idx)))
check(sstr == X_SSTR, f'SStrPrintf 站序×键槽 {len(X_SSTR)} 站全表（实 {len(sstr)}）')
fe20 = []
def _esi_store_off(op):
    # 'dword ptr [esi + 0x4], eax' → 4 ；'dword ptr [esi], eax' → 0 ；非 esi 存储返回 None
    if not op.startswith('dword ptr [esi'):
        return None
    inner = op.split('[', 1)[1].split(']', 1)[0]
    inner = inner.replace('esi', '').replace('+', '').strip()
    return int(inner, 16) if inner else 0
for idx, r in enumerate(LOOPINS):
    if r[2] == 'call' and r[3] == '0x6f68fe20':
        pc = sum(1 for j in range(idx - 1, max(0, idx - 8), -1) if LOOPINS[j][2] == 'push')
        off = 'N'   # N＝后向窗内无 [esi+off] 直存（Cool 走钳形支 [e+0x14]）
        for j in range(idx + 1, min(len(LOOPINS), idx + 12)):
            o = _esi_store_off(LOOPINS[j][3])
            if o is not None:
                off = o; break
        fe20.append((r[0], pc, off))
check(fe20 == X_FE20, f'FUN_6f68fe20 loop 站谱×前置 push 数×存储偏移 {len(X_FE20)} 站全表（实 {len(fe20)}）')
b90 = tuple(r[0] for r in LOOPINS if r[2] == 'call' and r[3] == '0x6f690b90')
check(b90 == tuple(t[0] for t in X_B90), f'FUN_6f690b90 loop 站谱恰 {len(X_B90)} 站（实 {[hex(x) for x in b90]}）')
b290 = tuple(r[0] for r in LOOPINS if r[2] == 'call' and r[3] == '0x6f690290')
check(b290 == tuple(t[0] for t in X_B290), f'FUN_6f690290 loop 站谱恰 {len(X_B290)} 站（实 {[hex(x) for x in b290]}）')
clamp = tuple(r[0] for r in LOOPINS if r[2] == 'comiss')
check(clamp == tuple(t[0] for t in X_CLAMP), f'comiss 钳形站恰 {len(X_CLAMP)} 站＝[e+0x14]=max(Cool,0.0f) 钳形（0x6fbb81d4=0.0f）')
pin(0x6F68A055, 8, 'f30f1005d481bb6f', '钳形比较子 movss xmm0,[0x6fbb81d4]')
pin(0x6F68A067, 3, '0f46c1', '钳形选择 cmovbe eax,ecx（CF|ZF→取 [ebp-0x4c]·否则 [0x6fbb81d4]=0.0f）')
pin(0x6F68A06C, 3, '894614', '钳形存储站 0x6f68a06c＝mov [esi+0x14],eax（Cool<i>→元素域 +0x14·钳形支终点）')
pin(0x6F689F8A, 2, '8906', '首元素存储站 0x6f689f8a＝mov [esi],eax（targs<i>→FUN_6f68bc10 解析→元素域 +0x00）')
from collections import Counter
_tail = disasm_rows(0x6F68A279, 0x6F68A41A)
_tailc = sorted(Counter(int(r[3], 16) for r in _tail if r[2] == 'call' and r[3].startswith('0x')).items())
check(_tailc == [(t, n) for t, n in X_TAILMULTI], f'loop 尾段〔0x6f68a279,0x6f68a41a) callee 多重集 {len(X_TAILMULTI)} 目标（实 {[(hex(t),n) for t,n in _tailc]}）')
_calls_all = [int(r[3], 16) for r in _rows_all if r[2] == 'call' and r[3].startswith('0x')]
check(len(_calls_all) == 69 and len(set(_calls_all)) == X_DEDUP,
      f'FUN_6f689d70 callee 谱 69 站→{X_DEDUP} 目标去重（实 {len(_calls_all)} 站/{len(set(_calls_all))} 目标）')

say('== S4 键名槽表数据面＋约定互证 ==')
KEYSLOTS = [
    (0x6FB6A01C, 'DataC'), (0x6FB6A020, 'DataD'), (0x6FB6A024, 'DataE'), (0x6FB6A028, 'DataF'),
    (0x6FB6A02C, 'DataG'), (0x6FB6A030, 'DataH'), (0x6FB6A034, 'DataI'), (0x6FB6A038, 'UnitID'),
    (0x6FB6A03C, 'BuffID'), (0x6FB6A040, 'EfctID'), (0x6FB6A044, 'version'), (0x6FB6A05C, 'checkDep'),
    (0x6FB6A060, 'levels'), (0x6FB6A064, 'reqLevel'), (0x6FB6A068, 'levelSkip'), (0x6FB6A06C, 'priority'),
    (0x6FB6A070, 'targs'), (0x6FB6A074, 'Area'), (0x6FB6A078, 'Cast'), (0x6FB6A07C, 'Cost'),
    (0x6FB6A080, 'Dur'), (0x6FB6A084, 'HeroDur'), (0x6FB6A088, 'Cool'), (0x6FB6A08C, 'Rng'),
    (0x6FB6A090, 'DataA'), (0x6FB6A094, 'DataB'),
]
_ok = True
for slot, name in KEYSLOTS:
    v = struct.unpack('<I', rd(slot, 4))[0]
    s = cstr(v) if 0x6F900000 <= v < 0x6FC00000 else None
    if s != name:
        _ok = False; say(f'  slot [0x{slot:08x}] = 0x{v:08x} -> {s!r}（期望 {name!r}）')
    else:
        say(f'  slot [0x{slot:08x}] -> {s}')
check(_ok, '键名槽表 26 槽值→串全表恒等（DataA..DataI 九族＋UnitID/BuffID/EfctID/version/checkDep/levels/reqLevel/levelSkip/priority/targs/Area/Cast/Cost/Dur/HeroDur/Cool/Rng）')
check(cstr(0x6F986290) == '%s%d', 'fmt 0x6f986290＝%s%d（e0309 SStrPrintf 形机器坐实·FUN_6f1205d4 cdecl 清 0x14=5 参）')
pin(0x6FA4DDD4, 17, X_CAD, '0x6fa4ddd4＝CacheAbilityData 串（e0229 代码引用站 0x6f689ddd 恒等 join＝段一 0x6f689ddd mov edx 立即数）')
pin(0x6FBB81D4, 4, '00000000', '0x6fbb81d4＝0.0f（钳形下界·机器读数）')

say('')
say(f'SUMMARY PASS={PASS} FAIL={FAIL} TOTAL={PASS+FAIL}')
say('BATTLE-DEFSUP-R527 零桥 capstone 探针（R526 沿留①②＋FUN_6f689d70 段拆/loop census/键名槽表）')
if WRITE:
    os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
    open(SUMMARY_PATH, 'wb').write(('\n'.join(LINES) + '\n').encode('utf-8'))
    print(f'WRITE sha256={hashlib.sha256(open(SUMMARY_PATH, "rb").read()).hexdigest()}')
elif CHECK:
    same = ('\n'.join(LINES) + '\n').encode('utf-8') == open(SUMMARY_PATH, 'rb').read()
    print(f'CHECK same={same}')
    sys.exit(0 if same else 1)
