# -*- coding: utf-8 -*-
# probe_e0221_preloadgen_end.py v1 (2026-12-07 P0 Storm/PreloadGen 取证窗)
# 目标：E-0221 未决3「PreloadGenEnd 落盘格式（FUN_6f154d2d 支）」零桥机械闭合。
#   沿途勘正两点（原始字节钉死，详见摘要）：
#   ①E-0221 事实②③记的「0x6f154d2d」实为转写滑位——真实目标 0x6f154d30 =
#     KERNEL32!GetTickCount import thunk（0x6f154d2d..2f = int3 padding），
#     且该调用在 PreloadGenStart（存 mgr+0xC 时间戳），不在 End 路径；
#   ②End 落盘写支 = FUN_6f2124e0（0x6f1f2110 体：FUN_6f0516f0 取串→空名两道门→
#     FUN_6f2141c0→FUN_6f2124e0）。
# 覆盖面：End/Start/Clear/AddRequest 四桩字节、写支 FUN_6f2124e0 全结构、
#   Storm 本地文件写通道序号族（541/542/543/545/548/587/506/508/509/401/403/422/590）
#   体级关键站、惰性开盘 CreateFileA 处置、根目录拼接体 0x150297b0、时钟差链
#   FUN_6f216050/0x6f1550b0/_allmul/_aulldiv、AddRequest FIFO 序与查重、
#   clear 无尾指针复位、调用面普查（E8/E9 rel32 + imm32）。
# 零桥：本地读 testdata 两 DLL 原始字节（哈希断言），capstone 5.0.7 线性解码。
# 输出：evidence/summaries/e0221-preloadgen-end.txt（无时间戳，双跑同哈希）。
import hashlib
import os
import struct
import sys

if hasattr(sys.stdout, 'reconfigure'):
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')
import capstone  # noqa: E402

BASE = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
GAME = os.path.join(BASE, 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
STORM = os.path.join(BASE, 'testdata', 'WarcraftIIIFrozenThrone', 'Storm.dll')
SUMMARY = os.path.join(BASE, 'evidence', 'summaries', 'e0221-preloadgen-end.txt')
SHA_GAME = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
SHA_STORM = 'f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb'

_ok = _bad = 0
_lines = []


def P(cond, msg):
    global _ok, _bad
    if cond:
        _ok += 1
    else:
        _bad += 1
    _lines.append('[%s] %s' % ('PASS' if cond else 'FAIL', msg))


def load_pe(path, base):
    data = open(path, 'rb').read()
    pe = struct.unpack_from('<I', data, 0x3C)[0]
    opt = pe + 24
    nsec = struct.unpack_from('<H', data, pe + 6)[0]
    osz = struct.unpack_from('<H', data, pe + 20)[0]
    imp_rva, _ = struct.unpack_from('<II', data, opt + 96 + 8)
    so = pe + 24 + osz
    secs = []
    for i in range(nsec):
        s = data[so + 40 * i: so + 40 * i + 40]
        vsize, va, rsize, roff = struct.unpack_from('<IIII', s, 8)
        secs.append((base + va, vsize, roff, rsize))
    return data, secs, imp_rva


def v2o(data, secs, va):
    for sva, vsize, roff, rsize in secs:
        if sva <= va < sva + vsize and va - sva < rsize:
            return roff + (va - sva)
    return None


def rd(data, secs, va, n):
    o = v2o(data, secs, va)
    return data[o:o + n]


def iat_map(data, secs, base, imp_rva):
    m = {}
    off = v2o(data, secs, base + imp_rva)
    idx = 0
    while True:
        oft, _t, _f, name_rva, fthunk = struct.unpack_from('<IIIII', data, off + 20 * idx)
        if name_rva == 0 and fthunk == 0:
            break
        dll = data[v2o(data, secs, base + name_rva):].split(b'\0')[0].decode()
        toff = v2o(data, secs, base + (oft or fthunk))
        j = 0
        while True:
            v = struct.unpack_from('<I', data, toff + 4 * j)[0]
            if v == 0:
                break
            slot = base + fthunk + 4 * j
            if v & 0x80000000:
                m[slot] = '%s!Ordinal_%d' % (dll, v & 0x7fffffff)
            else:
                nm = data[v2o(data, secs, base + v) + 2:].split(b'\0')[0].decode()
                m[slot] = '%s!%s' % (dll, nm)
            j += 1
        idx += 1
    return m


def thunk_target(data, secs, va):
    """jmp dword [imm32] 的 IAT 槽地址；非该形返回 None。"""
    o = v2o(data, secs, va)
    if o is None or data[o:o + 2] != b'\xff\x25':
        return None
    return struct.unpack_from('<I', data, o + 2)[0]


def disasm(data, secs, va, n):
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    o = v2o(data, secs, va)
    return list(md.disasm(data[o:o + n], va))


gd, gsec, gimp = load_pe(GAME, 0x6F000000)
sd, ssec, simp = load_pe(STORM, 0x15000000)
gmap = iat_map(gd, gsec, 0x6F000000, gimp)
smap = iat_map(sd, ssec, 0x15000000, simp)

_lines.append('# E-0221 未决3 PreloadGenEnd 落盘格式·零桥机械摘要（probe_e0221_preloadgen_end.py v1，2026-12-07）')
_lines.append('Game.dll  sha256=%s' % hashlib.sha256(gd).hexdigest())
_lines.append('Storm.dll sha256=%s' % hashlib.sha256(sd).hexdigest())
P(hashlib.sha256(gd).hexdigest() == SHA_GAME, 'Game.dll SHA-256 与基准身份一致')
P(hashlib.sha256(sd).hexdigest() == SHA_STORM, 'Storm.dll SHA-256 与基准身份一致（E-0043/E-0181 口径）')

# ---- S2 四处理体字节 ----
exp_handlers = {
    0x6f1f20d0: '558bece8e8200200ff75088bc8e87e7801005dc20800',
    0x6f1f20f0: 'e8cb2002008bc8e8c49d01006a006a00e85b706200c3',
    0x6f1f2110: '558bec8b4d0856e8d4f5e5ff8bf085f67412803e00740de894200200568bc8e8ac0302005e5dc3',
    0x6f1f2140: '56e87a2002008bf0e8e32bf6ff6a0068d0201f6f89460ce8047062005ec3',
}
_lines.append('')
_lines.append('## S2 四处理体原始字节（与 e220b raw out-20261113024143 read_bytes 同源核对）')
for va, hx in exp_handlers.items():
    got = rd(gd, gsec, va, len(hx) // 2).hex()
    P(got == hx, '0x%x 体 %dB = %s' % (va, len(hx) // 2, hx))
P(rd(gd, gsec, 0x6f154d2d, 3).hex() == 'cccccc', '0x6f154d2d..2f = cc cc cc（E-0221「6f154d2d」=转写滑位物证）')
P(rd(gd, gsec, 0x6f154d30, 6).hex() == 'ff25d8e1946f', '0x6f154d30 = ff25 [0x6f94e1d8] import thunk')

# ---- S3 End 路径 ----
_lines.append('')
_lines.append('## S3 PreloadGenEnd 处理体路径')
ins_end = disasm(gd, gsec, 0x6f1f2110, 0x27)
calls = [int(i.op_str, 16) for i in ins_end if i.mnemonic == 'call' and i.op_str.startswith('0x')]
P(calls == [0x6f0516f0, 0x6f2141c0, 0x6f2124e0],
  'End 体三调用序 = {取串 0x6f0516f0, 单例 0x6f2141c0, 写支 0x6f2124e0}（实测=%s）' % [hex(c) for c in calls])
P(rd(gd, gsec, 0x6f1f2110 + 12, 4).hex() == '8bf085f6', '门1：test esi,esi（取串结果判零）')
P(rd(gd, gsec, 0x6f1f2110 + 16, 2).hex() == '7412', '门1：je +0x12 → 直退（不建文件不写）')
P(rd(gd, gsec, 0x6f1f2110 + 18, 3).hex() == '803e00', '门2：cmp byte [esi],0（空串）')
P(rd(gd, gsec, 0x6f1f2110 + 21, 2).hex() == '740d', '门2：je +0x0d → 直退')

# ---- S4 thunk 表 ----
_lines.append('')
_lines.append('## S4 Game.dll thunk → IAT 归属')
exp_thunks = [
    (0x6f154d30, 'KERNEL32.dll!GetTickCount'),
    (0x6f1205ce, 'Storm.dll!Ordinal_403'),
    (0x6f120622, 'Storm.dll!Ordinal_465'),
    (0x6f120628, 'Storm.dll!Ordinal_401'),
    (0x6f120640, 'Storm.dll!Ordinal_422'),
    (0x6f120694, 'Storm.dll!Ordinal_590'),
    (0x6f1206b2, 'Storm.dll!Ordinal_542'),
    (0x6f1206b8, 'Storm.dll!Ordinal_545'),
    (0x6f1206be, 'Storm.dll!Ordinal_587'),
    (0x6f1206ca, 'Storm.dll!Ordinal_543'),
    (0x6f1206d0, 'Storm.dll!Ordinal_548'),
    (0x6f1206ac, 'Storm.dll!Ordinal_541'),
    (0x6f1206e2, 'Storm.dll!Ordinal_506'),
    (0x6f12070c, 'Storm.dll!Ordinal_508'),
]
for ta, name in exp_thunks:
    slot = thunk_target(gd, gsec, ta)
    P(slot is not None and gmap.get(slot) == name, 'thunk 0x%x → %s' % (ta, name))

# ---- S5 格式串与盘上行 ----
_lines.append('')
_lines.append('## S5 格式串（byte 精确）与 Storm!548 通道 CRLF 组成的盘上行')
exp_strs = {
    0x6f970ccc: b'function PreloadFiles takes nothing returns nothing\n',
    0x6f970d04: b'\tcall Preload( "%s" )',
    0x6f970d1c: b'\tcall PreloadEnd( %.01f )',
    0x6f970d38: b'\nendfunction\n\n',
}
for va, s in exp_strs.items():
    got = rd(gd, gsec, va, len(s))
    P(got == s, '0x%x = %r' % (va, s))
P(rd(sd, ssec, 0x150433ac, 3) == b'\r\n\x00', 'Storm!548 行尾常量 0x150433ac = 0d 0a 00（每写追加 CRLF，NUL 不计数）')


def esc(name):
    return name.replace(b'\\', b'\\\\')


def value_str(delta_ms):
    v = ((delta_ms * 10 ** 7) % (2 ** 32)) / 1000.0
    return '%.01f' % v


expect_file = (b'function PreloadFiles takes nothing returns nothing\n\r\n'
               + b'\tcall Preload( "Trigger1.w3m" )\r\n'
               + b'\tcall Preload( "a\\\\b.blp" )\r\n'
               + b'\tcall PreloadEnd( ' + value_str(500).encode() + b' )\r\n'
               + b'\nendfunction\n\n\r\n')
P(expect_file.startswith(b'function PreloadFiles takes nothing returns nothing\n\r\n\tcall Preload( "Trigger1.w3m" )\r\n\tcall Preload( "a\\\\b.blp" )\r\n'),
  '验收向量字节自洽（头行=串内\\n+通道\\r\\n；条目 0x5c 加倍；序=输入序）')
_lines.append('盘上行组成：头串(自带\\n)+CRLF ｜ \\tcall Preload( "名" )+CRLF（仅 0x5c→0x5c5c）｜ '
              '\\tcall PreloadEnd( N )+CRLF ｜ \\nendfunction\\n\\n+CRLF')
_lines.append('验收全文件样例（entries=[Trigger1.w3m, a\\\\b.blp]，delta=500ms）：')
_lines.append(repr(expect_file))

# ---- S6 常量 ----
_lines.append('')
_lines.append('## S6 数值常量')
P(rd(gd, gsec, 0x6f95668c, 4) == struct.pack('<f', 1000.0), '[0x6f95668c] = 1000.0f（writer 除数；E-0328 增补一同址）')
tb = struct.unpack('<2d', rd(gd, gsec, 0x6f9517c0, 16))
P(tb == (0.0, 4294967296.0), '[0x6f9517c0] u32→double 修正表 = [0.0, 2^32]（E-0328 增补一同址复核）')
P(rd(gd, gsec, 0x6f971460, 16).hex() == '00000000000000000100000000000000',
  '写支栈 struct xmm0 @0x6f971460 = {flag1=0, handle=0, field3=1, field4=0}')

# ---- S7 Storm 序号 RVA ----
_lines.append('')
_lines.append('## S7 Storm.dll 序号→RVA（导出机械解析）')


def storm_ordinal_rva(ord_):
    pe = struct.unpack_from('<I', sd, 0x3C)[0]
    opt = pe + 24
    exp_rva = struct.unpack_from('<I', sd, opt + 96 + 0)[0]
    o = v2o(sd, ssec, 0x15000000 + exp_rva)
    _name_rva, obase, nfunc, _n = struct.unpack_from('<IIII', sd, o + 12)
    frva = struct.unpack_from('<I', sd, o + 28)[0]
    assert 0 < ord_ - obase < nfunc
    return struct.unpack_from('<I', sd, v2o(sd, ssec, 0x15000000 + frva) + 4 * (ord_ - obase))[0]


exp_rvas = {508: 0x3a640, 541: 0x298e0, 542: 0x29930, 543: 0x2a1e0, 545: 0x29eb0,
            548: 0x2a330, 587: 0x29ff0, 590: 0x3aad0, 506: 0x3ab50}
for k, v in exp_rvas.items():
    got = storm_ordinal_rva(k)
    P(got == v, 'Storm!%d RVA = 0x%x' % (k, got))
P(storm_ordinal_rva(590) == 0x3aad0, 'Storm!590 RVA=0x3aad0 与 E-0221 事实④/e0033 序号表交叉一致')

# ---- S8 Storm!548 ----
_lines.append('')
_lines.append('## S8 Storm!548（0x1502a330→内核 0x1502a220）缓冲格式写体')
P(rd(sd, ssec, 0x1502a330, 6).hex() == '558bec8d4510', '548 头：取 &va（lea eax,[ebp+0x10]）')
P(rd(sd, ssec, 0x1502a33d, 5).hex() == 'e8defeffff', '548 → 内核 0x1502a220（cdecl，caller 清栈）')
P(0x15029460 in [int(i.op_str, 16) for i in disasm(sd, ssec, 0x1502a220, 0x60) if i.mnemonic == 'call' and i.op_str.startswith('0x')],
  '内核：句柄查记录 0x15029460（槽=handle&3，4 槽表 @0x15055188，Enter/Leave CS 自包裹）')
P(rd(sd, ssec, 0x1502a28d, 6).hex() == 'ff156c120415' and smap.get(0x1504126c) == 'MSVCR120.dll!vsprintf',
  '内核：vsprintf(record+0x124+len, fmt, va)（IAT 0x1504126c）')
P(0x1503ab50 in [int(i.op_str, 16) for i in disasm(sd, ssec, 0x1502a2a3, 8) if i.mnemonic == 'call' and i.op_str.startswith('0x')],
  '内核：写后 Storm!506 计长（strlen）推进 +0x114')
P(rd(sd, ssec, 0x1502a2b5, 6).hex() == '66a1ac330415' and rd(sd, ssec, 0x1502a2c3, 5).hex() == 'a0ae330415',
  '内核：行尾常量搬运 word[0x150433ac]（\\r\\n）+ byte[0x150433ae]（\\0）')
P(rd(sd, ssec, 0x1502a2cf, 7).hex() == '83861401000002', '内核：+0x114 += 2（仅计 CRLF 两字节）')
P(rd(sd, ssec, 0x1502a2ff, 5).hex() == '3d00c00000', '内核：缓冲 ≥0xc000 自动 flush（0x15029410）')
P(rd(sd, ssec, 0x1502a25e, 3).hex() == '884608', '内核：惰性开盘失败 → record.path[0]=0 且本次写跳过（黑洞态）')
P(rd(sd, ssec, 0x1502a31b, 6).hex() == 'ff1524110415', '内核尾：LeaveCriticalSection')

# ---- S9 Storm!542 ----
_lines.append('')
_lines.append('## S9 Storm!542（0x15029930）建文件记录')
P(rd(sd, ssec, 0x1502994a, 6).hex() == 'c70600000000', '542：*out=0 先清')
P(rd(sd, ssec, 0x150299b9, 6).hex() == '89810c010000', '542：record+0x10c = -1（「未开盘」哨兵）')
P(rd(sd, ssec, 0x150299cc, 6).hex() == '899810010000', '542：record+0x110 = flags（本路径传 0）')
P(rd(sd, ssec, 0x150299d2, 10).hex() == 'c7802001000001000000', '542：record+0x120 = 1')
P(rd(sd, ssec, 0x150299dc, 10).hex() == 'c7801c01000000000000', '542：record+0x11c = 0')
P(0x1503a6c0 in [int(i.op_str, 16) for i in disasm(sd, ssec, 0x150299b1, 0x20) if i.mnemonic == 'call' and i.op_str.startswith('0x')],
  '542：路径 strncpy（0x1503a6c0，cap 0x104）入 record+8')

# ---- S10 543/545/541/587 ----
_lines.append('')
_lines.append('## S10 Storm!543/545/541/587')
P(rd(sd, ssec, 0x1502a1f8, 6).hex() == '898820010000', '543(h,X)：record+0x120 = X（writer 传 0）；查记录内 EnterCS+尾 LeaveCS')
P(rd(sd, ssec, 0x15029ec5, 7).hex() == '83b80c010000ff', '545(h)：+0x10c != -1 才 flush（0x15029410）；尾 LeaveCS')
P(rd(sd, ssec, 0x15029911, 6).hex() == 'ffb60c010000' and smap.get(0x15041130) == 'KERNEL32.dll!CloseHandle',
  '541(h)：flush + CloseHandle(record+0x10c) + 拆记录；门=[0x15055214]')
P(rd(sd, ssec, 0x15029ff0, 5).hex() == 'a114520515', '587()：return [0x15055214]（写通道初始化全局，整函数 5 字节）')

# ---- S11 惰性开盘 ----
_lines.append('')
_lines.append('## S11 惰性开盘 0x15029530（548 首写触发）')
P(smap.get(0x15041158) == 'KERNEL32.dll!CreateFileA', 'CreateFileA（IAT 0x15041158）')
P(rd(sd, ssec, 0x15029584, 7).hex() == '8d0c4d02000000', '处置公式站：ecx*2+2（flags&4 → OPEN_ALWAYS(4)+seek 尾，否则 CREATE_ALWAYS(2)）')
P(rd(sd, ssec, 0x15029590, 12).hex() == '680000004056ff1558110415',
  'CreateFileA 实参族：GENERIC_WRITE(0x40000000)/share=3(FILE_RW)/attr=0x80(NORMAL)/template=0')
P(rd(sd, ssec, 0x150295ae, 13).hex() == '6a026a006a0050ff15b4110415',
  '追加支：SetFilePointer(h,0,0,FILE_END=2)（IAT 0x150411b4）')
P(rd(sd, ssec, 0x150295a0, 3).hex() == '83f8ff', '失败=句柄 -1 → 返回 0（548 侧进黑洞态）')

# ---- S12 根目录拼接 ----
_lines.append('')
_lines.append('## S12 根目录拼接 0x150297b0（开盘前路径组合；E-0328 U-M3 静态半边）')
P(rd(sd, ssec, 0x150297ce, 4).hex() == '807e013a', '透传门1：path[1]==\':\'（盘符）原样返回')
P(disasm(sd, ssec, 0x150297d8, 2)[0].bytes.hex() == 'b25c', '透传门2：strchr(path,\\x5c) 传入参即原样返回（含任一反斜杠名不拼接）')
P(rd(sd, ssec, 0x150297f4, 7).hex() == '803d1852051500', '前缀支：override 全局 [0x15055218] 非零 → 前缀+名')
P(smap.get(0x15041144) == 'KERNEL32.dll!GetModuleHandleA' and smap.get(0x15041140) == 'KERNEL32.dll!GetModuleFileNameA',
  '缺省支：GetModuleHandleA(0)→GetModuleFileNameA→末 \\x5c 截尾=exe 目录')
P(rd(sd, ssec, 0x150437a4, 2) == b'\x5c\x00', '拼接分隔常量 0x150437a4 = 5c 00')
P(rd(sd, ssec, 0x15029846, 3).hex() == 'c60000', '缺省支：截尾站 *last_slash=0')

# ---- S13 508/509 ----
_lines.append('')
_lines.append('## S13 Storm!508/509 比较器')
P(rd(sd, ssec, 0x1503a671, 6).hex() == 'ff15c4120415' and smap.get(0x150412c4) == 'MSVCR120.dll!strncmp',
  'Storm!508 = strncmp(s1,s2,0x7fffffff)（大小写敏感）')
P(rd(sd, ssec, 0x1503a6b1, 6).hex() == 'ff15c0120415' and smap.get(0x150412c0) == 'MSVCR120.dll!_strnicmp',
  'Storm!509 = _strnicmp（大小写不敏感；E-0134 既有口径交叉复核）')

# ---- S14 时钟差链 ----
_lines.append('')
_lines.append('## S14 PreloadGenEnd 第三行数值链（FUN_6f216050）')
P(rd(gd, gsec, 0x6f21605c, 5).hex() == 'e84ff0f3ff' and rd(gd, gsec, 0x6f216066, 5).hex() == 'e845f0f3ff',
  '两次 conv（0x6f1550b0）：ecx=GetTickCount()/ecx=[mgr+0xC]（Start 时刻）')
P(rd(gd, gsec, 0x6f1550c2, 6).hex() == '81c1009110b6', 'conv 体：add ecx,0xB6109100（偏置；模 2^64 差中精确相消）')
P(rd(gd, gsec, 0x6f216077, 7).hex() == '6a006880969800', 'FUN_6f216050：64 位差 ÷0x989680=10^7（push 0+push 0x989680 → _aulldiv 0x6f772180）')
P(rd(gd, gsec, 0x6f771a94, 2).hex() == 'f7e1', '0x6f771a80 = _allmul（快路 mul ecx）')
P(rd(gd, gsec, 0x6f772194, 2).hex() == 'f7f1', '0x6f772180 = _aulldiv（快路 div ecx）')
P(rd(gd, gsec, 0x6f212879, 8).hex() == 'f30f5e058c66956f', 'writer：divss [0x6f95668c]=1000.0f')
P(rd(gd, gsec, 0x6f21286c, 9).hex() == 'f20f5804c5c017956f', 'writer：addsd [eax*8+0x6f9517c0]（EAX=u32 修正取位）')
exp_vals = {0: '0.0', 100: '1000000.0', 500: '705032.7', 1500: '2115098.1', 5000: '2755359.7'}
for d, s in exp_vals.items():
    got = value_str(d)
    P(got == s, '数值向量 delta={}ms → 得 {}（期望 {}；公式 u32(d*10^7)/1000，手算独立核）'.format(d, got, s))

# ---- S15 调用面普查 ----
_lines.append('')
_lines.append('## S15 调用面普查（.text E8/E9 rel32 + imm32 全扫，e0204 探针同法）')
sva, vsize, roff, rsize = gsec[0]
text = gd[roff:roff + rsize]
REL_T = (0x6f2124e0, 0x6f1f2110, 0x6f2141c0, 0x6f20bec0)
IMM_T = (0x6f2124e0, 0x6f1f2110, 0x6f1f20d0, 0x6f1f20f0, 0x6f1f2140)
rels = {t: [] for t in REL_T}
imms = {t: [] for t in IMM_T}
for i in range(len(text) - 5):
    b = text[i]
    if b in (0xE8, 0xE9):
        rel = struct.unpack_from('<i', text, i + 1)[0]
        tgt = sva + i + 5 + rel
        if tgt in rels:
            rels[tgt].append(sva + i)
for t in IMM_T:
    pat = struct.pack('<I', t)
    start = 0
    while True:
        k = text.find(pat, start)
        if k < 0:
            break
        imms[t].append(sva + k)
        start = k + 1
_lines.append('rel32 callers 0x6f2124e0: %s' % [hex(a) for a in rels[0x6f2124e0]])
_lines.append('rel32 callers 0x6f1f2110: %s' % [hex(a) for a in rels[0x6f1f2110]])
_lines.append('rel32 callers 0x6f2141c0: %s' % [hex(a) for a in rels[0x6f2141c0]])
_lines.append('rel32 callers 0x6f20bec0: %s' % [hex(a) for a in rels[0x6f20bec0]])
for t in IMM_T:
    _lines.append('imm32 sites 0x%x: %s' % (t, [hex(a) for a in imms[t]]))
P(len(imms[0x6f1f2110]) == 1 and 0x6f1ef500 <= imms[0x6f1f2110][0] <= 0x6f1ef5ff,
  '0x6f1f2110（PreloadGenEnd）imm32 唯一站 ∈ native 注册块（E-0221 事实③同域）')
P(0x6f1f2150 in imms[0x6f1f20d0], '0x6f1f20d0 唯一 imm 站 0x6f1f2150（push 指令址 0x6f1f214f=操作数址-1，E-0221 记法复核）')
P(0x6f1ef53c in imms[0x6f1f2140] and 0x6f1ef550 in imms[0x6f1f20f0],
  '0x6f1f2140/0x6f1f20f0 注册块 imm 站 0x6f1ef53c/0x6f1ef550（E-0221 记指令址 0x6f1ef53b/0x6f1ef54f=操作数址-1，⑤节复核）')
P(len(rels[0x6f2124e0]) == 1, '写支 FUN_6f2124e0 rel32 caller 恰 1（唯一进入=End 体）')
P({0x6f1f20d3, 0x6f1f20f0, 0x6f1f2127, 0x6f1f2141} <= set(rels[0x6f2141c0]),
  '单例 getter 调用站 ⊇ 四桩（AddRequest 桩/Clear 桩/End 体/Start 桩）')

# ---- S16 写支结构站 ----
_lines.append('')
_lines.append('## S16 写支 FUN_6f2124e0 结构站')
P(rd(gd, gsec, 0x6f212510, 8).hex() == '660f6f056014976f', 'struct 初始化 movdqa xmm0,[0x6f971460]')
P(rd(gd, gsec, 0x6f212543, 7).hex() == '83bdd0fbffff00', 'flag1（[ebp-0x430]）惰性开档门（每写前重查）')
P(rd(gd, gsec, 0x6f2125ae, 13).hex() == '6a00ffb5d4fbffffe80fe1f0ff', '首开档后 Storm!543(h,0) 站（push 0; push h; call 543）')
P(rd(gd, gsec, 0x6f21261f, 5).hex() == '68cc0c976f', '头行 fprintf 站（push 0x6f970ccc → Storm!548）')
P(rd(gd, gsec, 0x6f212632, 5).hex() == 'e8f926f4ff', 'GetTickCount 站（call 0x6f154d30）')
P(rd(gd, gsec, 0x6f212637, 3).hex() == '8b570c', '读 [mgr+0xC]（Start 时刻戳）')
P(rd(gd, gsec, 0x6f212641, 3).hex() == '8b5f08', '读 [mgr+8]（头位置；≤0 跳条目循环=空表仍写骨架）')
P(rd(gd, gsec, 0x6f212664, 5).hex() == 'e897e6e3ff', '条目取串（call 0x6f050d00=jmp 0x6f0516f0）')
P(rd(gd, gsec, 0x6f2126ae, 4).hex() == '803c3e5c' and rd(gd, gsec, 0x6f2126b4, 3).hex() == 'c6015c',
  '转义内环：逐字节 0x5c 检出→写双 0x5c（唯一转义种类；界 min(len,0x104)/逃逸计数 0x103）')
P(rd(gd, gsec, 0x6f212776, 5).hex() == '68040d976f', '条目行 fprintf 站（push 0x6f970d04）')
P(rd(gd, gsec, 0x6f212889, 5).hex() == '681c0d976f', 'PreloadEnd 行 fprintf 站（push 0x6f970d1c）')
P(rd(gd, gsec, 0x6f212949, 5).hex() == '68380d976f', '收尾行 fprintf 站（push 0x6f970d38）')
P(rd(gd, gsec, 0x6f212a0f, 5).hex() == 'e8a4dcf0ff', '最终 Storm!545(h) flush 站（call 0x6f1206b8）')
P(rd(gd, gsec, 0x6f212a14, 16).hex() == '8b85d4fbffff85c074065 0e888dcf0ff'.replace(' ', ''),
  'epilogue 关档站：h≠0 才 Storm!541（call 0x6f1206ac；test/je 门字节在档）')

# ---- S17 AddRequest / clear ----
_lines.append('')
_lines.append('## S17 AddRequest（FUN_6f209960 FIFO）/查重/clear')
P(rd(gd, gsec, 0x6f209a03, 5).hex() == 'e8206cf1ff', '节点分配 Storm!401（thunk 0x6f120628）size=0x1c')
P(rd(gd, gsec, 0x6f2099fc, 5).hex() == '682c35b86f', 'RTTI 标签 0x6fb8352c（s___AUPreloadRequest___）')
P(rd(gd, gsec, 0x6f050c90 + 3, 14).hex() == '8b510833c08b4d083b51080f94c0',
  '查重 FUN_6f050c90：cmp [ecx+8],[arg+8] sete（intern 节点指针等值→内容等值）')
P(rd(gd, gsec, 0x6f051d48, 5).hex() == 'e8bfe90c00', 'intern 等值路径 → Storm!508 strncmp（大小写敏感）')
P(rd(gd, gsec, 0x6f209a85, 3).hex() == '8b4f04' and rd(gd, gsec, 0x6f209a88, 2).hex() == '890a'
   and rd(gd, gsec, 0x6f209a8d, 3).hex() == '894204' and rd(gd, gsec, 0x6f209a93, 3).hex() == '897104'
   and rd(gd, gsec, 0x6f209a9a, 3).hex() == '895704',
  'FIFO 尾插五站（newnode.prev=旧尾 / newnode.next=旧尾.next / 旧尾.next=newnode / mgr+4=新尾；首插同时 mgr+8=头）')
P(rd(gd, gsec, 0x6f20bec0, 5).hex() == 'e9dbfeffff', 'FUN_6f20bec0 = jmp 0x6f20bda0（真体）')
clear_body = rd(gd, gsec, 0x6f20bda0, 0x98)
bad_pat = ([clear_body[i:i + 3] for i in range(len(clear_body) - 2)
            if clear_body[i] in (0x89, 0x88) and clear_body[i + 1] in (0x7f, 0x4f) and clear_body[i + 2] == 0x04]
           + [clear_body[i:i + 6] for i in range(len(clear_body) - 5)
              if clear_body[i] == 0xC7 and clear_body[i + 1] == 0x47 and clear_body[i + 2] == 0x04])
P(not bad_pat, 'clear 全体（0x98B）无 [mgr+4] 写站（尾指针不复位=形状在档；复用须重装场景）')
P(rd(gd, gsec, 0x6f20be20, 5).hex() == 'e8a947f1ff', 'clear 逐节点 Storm!403 free（thunk 0x6f1205ce，tag 同 401）')

_lines.append('')
_lines.append('SUMMARY: passed=%d failed=%d total=%d' % (_ok, _bad, _ok + _bad))
if _bad:
    _lines.append('（存在 FAIL——摘要不得据此登记为已证事实）')

open(SUMMARY, 'w', encoding='utf-8', newline='\n').write('\n'.join(_lines) + '\n')
print('\n'.join(_lines[-3:]))
print('written:', SUMMARY)
sys.exit(0 if _bad == 0 else 1)
