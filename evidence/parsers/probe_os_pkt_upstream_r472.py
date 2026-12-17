#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
OS-PKT-UPSTREAM-R472 探针（battle 台账 R472·纯取证零码）— 零桥 capstone 真字节直读。

消费面＝R469 沿留①（os_pkt 上游定义＝何量被 ×0.8＝INPUT-FHDRV-EV2 §H.3 在册沿留）：

  ①ctor FUN_6f058560 own-body 首录＝os_pkt 字段映射定谳：+0x14/+0x18 系 movss
    读的 f32（×0.8/×0.6 量域钉死＝包内浮点字段）＋7 dword 透传映射。
  ②六臂族（0x6f058d30+5）＝os_pkt(ecx)→ctor 建局所 CMouseEvent→event_id 覆写
    0x400500c8..cd→handler vt slot4 投递＝WndProc→UI 事件翻译臂全形。
  ③泵链五体首录：FUN_6f153650（环压栈·5 字段）／FUN_6f1535a0（真弹出体＝勘正
    候选两笔：在档「弹出侧 FUN_6f1535c0·四 dword 出参」记名与字段数双错——真入
    口 0x6f1535a0·出参 5 dword·0x6f1535c0＝体内读项站且全镜像零引用）／
    FUN_6f153620（环空谓词 3 条）／FUN_6f1532b0（os 事件读取体 468B/145 条·双源：
    0x6fbdaa1c 字对槽直读→out0=4／环弹→空则消息泵）／FUN_6f059b00（drain 环
    64 条）／FUN_6f05a310（15 码跳表）／FUN_6f05a270（type4 薄包装）。
  ④f32 产生域＝cvtdq2ps 站群（FUN_6f0598f0 光标钳制管线·窗矩形 .data 运行期槽
    0x6fbb8904..10）；负证＝全 .text cvtsi2si 零站（int→float 就地转换在引擎内
    不存在）＝os_pkt+0x14/+0x18 直接填装站仍未定位＝沿留收窄登记（不冒充闭合）。
  ⑤关联面：FUN_6f153550＝SetCursorPos 包装（import 槽 0x6f94e7dc/0x6f94e7f4）；
    FUN_6f153210＝GetCursorPos 包装（0x6fbdaa20 POINT 槽）；0x6fbdaa1c 字对槽
    4 站普查。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 REA job。
"""
import sys, os, io, struct, hashlib
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
import capstone
GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'os-pkt-upstream-r472.txt')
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
def pin(va, n, expect, label):
    got = rd(va, n)
    check(got is not None and got.hex() == expect, f'{label} @0x{va:08x}')
TEXT_VA = 0x6F001000
TEXT_BLOB = None
for sva, vsz, raw, rsz in secs:
    if sva == TEXT_VA: TEXT_BLOB = data[raw:raw+rsz]
_md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
def disasm_count(start, end):
    off = None
    for sva, vsz, raw, rsz in secs:
        if sva <= start < sva + min(vsz, rsz):
            off = raw + (start - sva); break
    code = data[off:off + (end - start)]
    return sum(1 for _ in _md.disasm(code, start))
def rel_callers(t):
    out = []
    for i in range(len(TEXT_BLOB) - 5):
        if TEXT_BLOB[i] in (0xE8, 0xE9) and TEXT_VA+i+5+struct.unpack_from('<i', TEXT_BLOB, i+1)[0] == t:
            out.append(TEXT_VA + i)
    return out
def imm_text_refs(t):
    tb = struct.pack('<I', t); out = []; i = 0
    while True:
        i = TEXT_BLOB.find(tb, i)
        if i < 0: break
        out.append(TEXT_VA + i); i += 1
    return out
def image_refs(t):
    tb = struct.pack('<I', t); hits = []; pos = 0
    while True:
        pos = data.find(tb, pos)
        if pos < 0: break
        for sva, vsz, raw, rsz in secs:
            if raw <= pos < raw + rsz:
                hits.append(sva + (pos - raw)); break
        pos += 1
    return hits
def e8t(va):
    b = rd(va, 5)
    return va + 5 + struct.unpack_from('<i', b, 1)[0]

say('== S1 ctor FUN_6f058560＝os_pkt 字段映射定谳（×0.8 量域钉死）==')
pin(0x6F058560, 10, '558bec6aff68880e8b6f', '入口（SEH 帧 handler 0x6f8b0e88）')
pin(0x6F05860D, 3, 'c20400', '终端 ret 4')
check(disasm_count(0x6F058560, 0x6F058610) == 53, f'线性条数 53（实 {disasm_count(0x6F058560, 0x6F058610)}）')
pin(0x6F058585, 2, '8bf9', 'mov edi,ecx（this）')
pin(0x6F0585A5, 6, 'c7077465956f', 'vt 写 [edi]=0x6f956574')
pin(0x6F0585B8, 2, '8b06', '透传 os_pkt+0x00→this+0x10 读侧')
pin(0x6F0585BD, 3, '8b4604', '透传 +0x04→+0x14（btn_mask）读侧')
pin(0x6F0585C3, 3, '8b4608', '透传 +0x08→+0x18（btn_state）读侧')
pin(0x6F0585E1, 5, 'f30f104618', 'movss xmm0,[esi+0x18]（os_y·f32 载入）')
pin(0x6F0585EC, 5, 'f30f104614', 'movss xmm0,[esi+0x14]（os_x·f32 载入）')
pin(0x6F0585AB, 3, '8d4f24', 'lea ecx,[edi+0x24]（out_x 槽）')
pin(0x6F0585A2, 3, '8d5728', 'lea edx,[edi+0x28]（out_y 槽）')
check(e8t(0x6F0585F6) == 0x6F78A2D0, 'FUN_6f78a2d0（×0.8/×0.6·EV7/E-0313 join 复钉）')

say('== S2 六臂族（os_pkt→ctor→event_id 覆写→vt slot4 投递）==')
arm_ids = [0x400500c8, 0x400500cc, 0x400500ca, 0x400500cb, 0x400500c9, 0x400500cd]
for k, ae in enumerate((0x6F058D30, 0x6F058DA0, 0x6F058E10, 0x6F058E80, 0x6F058EF0, 0x6F058F60)):
    b = rd(ae, 12)
    check(b[:3].hex() == '558bec', f'臂{k} 入口 SEH 序言 @0x{ae:08x}')
    idva = ae + 0x46
    got = struct.unpack('<I', rd(idva, 4))[0]
    check(got == arm_ids[k], f'臂{k} event_id @0x{idva:08x} = 0x{got:08x}（期望 0x{arm_ids[k]:08x}）')
pin(0x6F058D59, 2, '8bf2', '臂0 mov esi,edx（handler）')
pin(0x6F058D5B, 1, '51', 'push ecx（os_pkt＝ctor 栈参）')
pin(0x6F058D5C, 3, '8d4dbc', 'lea ecx,[ebp-0x44]（局所事件）')
pin(0x6F058D64, 2, '8b06', 'mov eax,[esi]（handler vt）')
pin(0x6F058D7A, 3, 'ff5010', 'call [eax+0x10]（vt slot4 投递）')
check(e8t(0x6F058D5F) == 0x6F058560, '臂0 ctor call')

say('== S3 泵链（压栈/真弹出/环空谓词/os 事件读取体）==')
pin(0x6F153650, 3, '558bec', '压栈体入口')
pin(0x6F1536C3, 3, 'c20c00', '压栈体终端 ret 0xc')
pin(0x6F153690, 7, '891c8d38aabd6f', 'entry[0]=ecx（type）写站')
pin(0x6F1536B3, 7, '89148d3caabd6f', 'entry[1]=edx 写站')
pin(0x6F1535A0, 3, '558bec', '真弹出体入口（勘正：非 0x6f1535c0）')
pin(0x6F15361D, 3, 'c20c00', '弹出体终端 ret 0xc')
check(disasm_count(0x6F1535A0, 0x6F153620) == 42, f'弹出体条数 42（实 {disasm_count(0x6F1535A0, 0x6F153620)}）')
pin(0x6F153620, 6, '8b0d7cabbd6f', '环空谓词入口（读 [0x6fbdab7c]）')
pin(0x6F153631, 1, 'c3', '环空谓词 ret')
check(disasm_count(0x6F153620, 0x6F153632) == 5, '环空谓词 5 条')
pin(0x6F1532B0, 3, '558bec', 'os 事件读取体入口')
pin(0x6F15343E, 3, 'c20c00', '读取体终端 ret 0xc')
check(disasm_count(0x6F1532B0, 0x6F153441) == 122, f'读取体条数 122（实 {disasm_count(0x6F1532B0, 0x6F153441)}）')
pin(0x6F1532B6, 5, 'a11caabd6f', 'read [0x6fbdaa1c]（字对槽·立即路径门）')
pin(0x6F1532CC, 7, '0fbf151eaabd6f', 'movsx edx,word [0x6fbdaa1e]（y·高字）')
pin(0x6F1532D3, 2, '0fbf', 'movsx esi,ax（x·低字）')
pin(0x6F15331A, 6, 'c70704000000', '[edi]=4（out0 type=4）')
check(rel_callers(0x6F1532B0) == [0x6F059B48, 0x6F059B77], '读取体 E8 恰 2＝0x6f059b48/0x6f059b77')
for orphan in (0x6F1535C0, 0x6F0587A0):
    check(rel_callers(orphan) == [] and imm_text_refs(orphan) == [] and image_refs(orphan) == [],
          f'孤儿入口负证 0x{orphan:08x}（E8+E9/imm32/全镜像 dword 全零）')

say('== S4 分派链（drain 环/15 码跳表/type4 薄包装）==')
pin(0x6F059B00, 3, '558bec', 'drain 环入口')
pin(0x6F059B92, 1, 'c3', 'drain 环终端 ret')
check(disasm_count(0x6F059B00, 0x6F059B93) == 64, f'drain 环条数 64（实 {disasm_count(0x6F059B00, 0x6F059B93)}）')
check(e8t(0x6F059B48) == 0x6F1532B0 and e8t(0x6F059B77) == 0x6F1532B0, 'drain 双 call 读取体')
check(e8t(0x6F059B60) == 0x6F05A310, 'drain→15 码分派 FUN_6f05a310')
pin(0x6F05A322, 3, '83fa0e', 'cmp edx,0xe（码域 0..14）')
pin(0x6F05A32B, 7, 'ff249560a4056f', 'jmp [edx*4+0x6f05a460]')
tbl = rd(0x6F05A460, 15 * 4)
cases = [struct.unpack_from('<I', tbl, i * 4)[0] for i in range(15)]
check(cases[0] == 0x6F05A332 and cases[4] == 0x6F05A37A and cases[14] == 0x6F05A448,
      '跳表 15 项（type0=0x6f05a332·type4=0x6f05a37a·type14=0x6f05a448）')
pin(0x6F05A270, 3, '558bec', 'type4 薄包装入口')
pin(0x6F05A282, 5, 'ba1c000000', 'mov edx,0x1c（内队事件码）')
check(e8t(0x6F05A288) == 0x6F05AE90, '薄包装→内队入链 FUN_6f05ae90')

say('== S5 f32 产生域与负证（cvtdq2ps 站群/cvtsi2si 全域零）==')
pin(0x6F0598F0, 3, '558bec', '光标钳制管线入口')
pin(0x6F059900, 8, 'f30f102d1089bb6f', 'movss xmm5,[0x6fbb8910]（窗矩形右·.data 运行期槽）')
pin(0x6F05990B, 8, 'f30f101d0889bb6f', 'movss xmm3,[0x6fbb8908]（窗矩形左）')
pin(0x6F05991D, 8, 'f30f10358c0d956f', 'movss xmm6,[0x6f950d8c]（margin 1.0f .rdata 字面量）')
pin(0x6F059963, 4, '660f6ecf', 'movd xmm1,edi（int x 载入）')
pin(0x6F059967, 3, '0f5bc9', 'cvtdq2ps xmm1（x→f32）')
pin(0x6F05996A, 4, '660f6ec6', 'movd xmm0,esi（int y 载入）')
pin(0x6F059971, 3, '0f5bc0', 'cvtdq2ps xmm0（y→f32）')
check(e8t(0x6F0599DF) == 0x6F153550, '钳制后前送 FUN_6f153550')
pat = b'\xf3\x0f\x2a'
n = 0
i = 0
while True:
    i = TEXT_BLOB.find(pat, i)
    if i < 0: break
    n += 1; i += 1
check(n == 0, f'全 .text cvtsi2si 零站（实 {n}·int→float 就地转换不存在）')
n2 = 0
pat2 = b'\x0f\x5b'
i = 0
while True:
    i = TEXT_BLOB.find(pat2, i)
    if i < 0: break
    n2 += 1; i += 1
check(n2 > 0, f'cvtdq2ps 全域站数 {n2}（f32 产生域存在）')

say('== S6 关联面（SetCursorPos/GetCursorPos 包装与字对槽普查）==')
pin(0x6F153550, 3, '558bec', 'SetCursorPos 包装入口')
check(rd(0x6F153577, 2).hex() == 'ff15', 'import call① 间接形')
check(struct.unpack('<I', rd(0x6F153579, 4))[0] == 0x6F94E7DC, 'import 槽 [0x6f94e7dc]')
check(struct.unpack('<I', rd(0x6F153585, 4))[0] == 0x6F94E7F4, 'import 槽 [0x6f94e7f4]')
pin(0x6F153210, 3, '568bf1', 'GetCursorPos 包装入口（push esi; mov esi,ecx）')
check(struct.unpack('<I', rd(0x6F15323C, 4))[0] == 0x6FBDA_A20, 'GetCursorPos POINT 槽 [0x6fbdaa20]（push imm）')
check(len(imm_text_refs(0x6FBDA_A1C)) == 4, '[0x6fbdaa1c] .text 引用 4 站')
check(len(imm_text_refs(0x6FBDA_A1E)) == 1, '[0x6fbdaa1e] .text 引用恰 1（movsx 读站）')
say('')
say(f'SUMMARY PASS={PASS} FAIL={FAIL} TOTAL={PASS+FAIL}')
say('OS-PKT-UPSTREAM-R472 零桥 capstone 探针（R472·os_pkt 上游定义收窄）')
if WRITE:
    os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
    open(SUMMARY_PATH, 'wb').write(('\n'.join(LINES) + '\n').encode('utf-8'))
    print(f'WRITE sha256={hashlib.sha256(open(SUMMARY_PATH,"rb").read()).hexdigest()}')
elif CHECK:
    same = ('\n'.join(LINES) + '\n').encode('utf-8') == open(SUMMARY_PATH, 'rb').read()
    print(f'CHECK same={same}')
    sys.exit(0 if same else 1)
