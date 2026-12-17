#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-CMDBAR-CONSUMER-R470 探针（battle 台账 R470·纯取证零码）— 零桥 capstone 真字节直读。

消费面＝EV7 沿留①（四帧侧消费体体级＝按钮内容写边·消费侧转录批）：

  ①查库先行命中＝四体中两体全形已在档零重证：
    FUN_6f570190＝e0264 增补十四（SPRITE-UNLOAD-EV·render R113）
      [0x6f570190,0x6f570337) 423B/159 条·thiscall 5 栈参 ret 0x14＝每载卸放发射体；
    FUN_6f4af640＝e0264 增补十六②(b) [0x6f4af640,0x6f4af922) 738B/246 条·ret 8·
      范围钳制点序执行体（站 0x6f4af77b＝FUN_6f359ff0「谓词」＝EV7 is_dirty 身份 join）。
    本窗只核转（EV7 沿留①闭合），不重转录。
  ②真空洞两体 own-body 首录（零桥 capstone 线性转录）：
    FUN_6f4a12b0＝[0x6f4a12b0,0x6f4a13e5) 309B/115 条·thiscall ret 4＝能力 Update
      发射臂（选点/候选 pairing→is_dirty 轮询（站 0x6f4a1380）→面积 int 化→
      13 push 信封→FUN_6f41bd50 施加→返零→0x4c／非零→0）；E8+E9+imm32(.text)
      全零进入＝.rdata dword 恰 1（0x6f9cf868·vt-only）。
    FUN_6f528cb0＝[0x6f528cb0,0x6f528dc4) 276B/104 条·thiscall ret 4＝同族 Update
      发射臂（arg1==vt+0x438 槽值门→[host+0x200]≤0 门→FUN_6f02a380 门→is_dirty
      轮询（站 0x6f528d6a）→FUN_6f545390 预备→FUN_6f41bd50 施加（信封复用）→
      同双出口）；E8 恰 1＝0x6f4a15fc∈FUN_6f4a15f0＋.rdata 8 表位。
  ③包装体首录：FUN_6f4a15f0＝[0x6f4a15f0,0x6f4a1652) 98B/37 条·ret 4＝Update 槽
      分派包装（FUN_6f528cb0 先行·返零→vt+0xb8 取点→FUN_6f631570 校验→败返
      0xcf）；E8+E9+imm32 零进入＝.rdata dword 恰 1（0x6f9c8780·vt-only）。
  ④家族语义精化（不翻 EV7 原文）：四体的 is_dirty 轮询结果＝发射信封 !dirty 参
    （sete）——按钮内容重算在施加链下游（FUN_6f41bd50/FUN_6f545390＝沿留 callee）；
    返码家族 0x4c join＝e0264 增补十六⑧(b)「发射核返 0 双义」＋0x41/0xdd 族同域，
    本窗新见 0xcf。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 REA job。
"""
import sys, os, io, struct, hashlib
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
import capstone
GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'e0333-cmdbar-consumers-r470.txt')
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
    """线性反汇编 [start,end) 并返回条数（体转录计数口径）。"""
    off = None
    for sva, vsz, raw, rsz in secs:
        if sva <= start < sva + min(vsz, rsz):
            off = raw + (start - sva); break
    code = data[off:off + (end - start)]
    return sum(1 for _ in _md.disasm(code, start))
def rel_callers(t, op):
    out = []
    for i in range(len(TEXT_BLOB) - 5):
        if TEXT_BLOB[i] == op and TEXT_VA+i+5+struct.unpack_from('<i', TEXT_BLOB, i+1)[0] == t:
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

say('== S1 FUN_6f4a12b0 own-body 首录 ==')
pin(0x6F4A12B0, 7, '558bec83ec1c53', '入口（push ebp; mov ebp,esp; sub esp,0x1c; push ebx）')
pin(0x6F4A13E2, 3, 'c20400', '终端 ret 4')
check(disasm_count(0x6F4A12B0, 0x6F4A13E5) == 115, f'线性条数 115（实 {disasm_count(0x6F4A12B0, 0x6F4A13E5)}）')
pin(0x6F4A12BC, 1, 'e8', '入闸 call')
check(e8t(0x6F4A12BC) == 0x6F3E0B60, '入闸目标 FUN_6f3e0b60（返非零→0x6f4a13de 直退返 0）')
pin(0x6F4A12D5, 1, 'e8', '[this+0x30] 惰取 call')
check(e8t(0x6F4A12D5) == 0x6F038AE0, '惰取 fallback FUN_6f038ae0')
pin(0x6F4A12E7, 6, 'ff92b8000000', 'vt+0xb8 槽调（&out=[ebp-0x1c]·disp32 形）')
pin(0x6F4A12EF, 1, 'e8', 'vt 产物处理 call')
check(e8t(0x6F4A12EF) == 0x6F03B720, 'FUN_6f03b720（registry 惰建域·在档）')
check(e8t(0x6F4A1302) == 0x6F4B9C90, 'getter① FUN_6f4b9c90（零在档·沿留）')
check(e8t(0x6F4A130B) == 0x6F4B9D00, 'getter② FUN_6f4b9d00（零在档·沿留）')
check(e8t(0x6F4A1314) == 0x6F65B3C0 and e8t(0x6F4A1329) == 0x6F65B3C0 and e8t(0x6F4A1340) == 0x6F65B3C0,
      '类型谓词 FUN_6f65b3c0 三站（esi/edi/[edi+0x30]·==2 门·cmovne pairing 两站）')
pin(0x6F4A1323, 3, '0f45c6', 'cmovne eax,esi')
pin(0x6F4A1334, 3, '0f45f7', 'cmovne esi,edi')
pin(0x6F4A135C, 1, 'e8', '高度采样 call')
check(e8t(0x6F4A135C) == 0x6F634B40, 'FUN_6f634b40（E-0310 合法落点计算器·e0264 join）')
pin(0x6F4A1366, 2, '6a00', 'push 0（FUN_6f668700 is_occupy=0）')
pin(0x6F4A1368, 3, '8d4a01', 'lea ecx,[edx+1]（enum=1）')
check(e8t(0x6F4A136B) == 0x6F668700, 'FUN_6f668700(1,0)（占格掩码查表·e0264 join）')
check(e8t(0x6F4A1377) == 0x6F030E80, 'FUN_6f030e80（E-0327 读原语 join·返零拒）')
pin(0x6F4A1380, 1, 'e8', 'is_dirty 轮询站')
check(e8t(0x6F4A1380) == 0x6F359FF0, '站 0x6f4a1380→FUN_6f359ff0（EV7 S2 既钉复钉）')
pin(0x6F4A1385, 2, '6a04', 'push 4（FUN_6f3f6920 第四参）')
check(e8t(0x6F4A1392) == 0x6F3F6920 and e8t(0x6F4A1399) == 0x6F052F30,
      '面积链 FUN_6f3f6920→FUN_6f052f30 朝零截断（e0264 join）')
pin(0x6F4A13A6, 2, '85f6', 'test esi,esi（!dirty 源）')
pin(0x6F4A13AA, 3, '0f94c0', 'sete al（信封 !dirty 参）')
pin(0x6F4A13C3, 1, 'e8', '施加 call')
check(e8t(0x6F4A13C3) == 0x6F41BD50, 'FUN_6f41bd50 施加站（零在档·沿留；ecx=edi host·edx=[ebp+8] 候选·13 push 信封）')
pin(0x6F4A13CE, 5, 'b84c000000', '返零支 mov eax,0x4c（0x4c 失败码·e0264 ⑧(b) join）')
pin(0x6F4A13C8, 2, '85c0', 'test eax,eax（施加返非零→jne 0 返 0 路径）')

say('== S2 FUN_6f528cb0 own-body 首录 ==')
pin(0x6F528CB0, 8, '558bec83ec185657', '入口（sub esp,0x18; push esi; push edi）')
pin(0x6F528DC1, 3, 'c20400', '终端 ret 4')
check(disasm_count(0x6F528CB0, 0x6F528DC4) == 104, f'线性条数 104（实 {disasm_count(0x6F528CB0, 0x6F528DC4)}）')
pin(0x6F528CBD, 2, '6a01', 'push 1')
check(e8t(0x6F528CC0) == 0x6F3E0E30, '入闸 FUN_6f3e0e30(arg1,1)（返非零→直退返 0）')
pin(0x6F528CD1, 6, 'ff9038040000', 'vt+0x438 槽调（slot 0x110）')
pin(0x6F528CD9, 6, '0f85db000000', 'arg1≠槽值→jne rel32 直退（id 门·→0x6f528dba）')
pin(0x6F528CE8, 1, 'e8', '[esi+0x30] 惰取 call')
check(e8t(0x6F528CE8) == 0x6F038AE0, '惰取 fallback FUN_6f038ae0（与 6f4a12b0 同族）')
pin(0x6F528CEF, 7, '83bf0002000000', 'cmp dword [edi+0x200],0 门（imm8 形 7B）')
pin(0x6F528CF6, 6, '0f8fbe000000', 'jg rel32→拒（→0x6f528dba）')
pin(0x6F528D04, 6, 'ff90b8000000', 'vt+0xb8 槽调（&out=[ebp-0x18]·disp32 形）')
pin(0x6F528D0C, 1, 'e8', 'vt 产物处理 call')
check(e8t(0x6F528D0C) == 0x6F03B720, 'FUN_6f03b720（同族复用）')
check(e8t(0x6F528D23) == 0x6F634B40, 'FUN_6f634b40 高度采样（同族复用）')
check(e8t(0x6F528D32) == 0x6F668700 and e8t(0x6F528D3E) == 0x6F030E80,
      '占格查表+读原语门（同族复用·返零拒）')
pin(0x6F528D49, 5, 'ba78ed9e6f', 'mov edx,0x6f9eed78')
pin(0x6F528D4E, 5, 'b9141b956f', 'mov ecx,0x6f951b14')
check(e8t(0x6F528D53) == 0x6F02A380, 'FUN_6f02a380 门（启动带既档宿主·返零→0x4c 支 0x6f528d5c）')
pin(0x6F528D5D, 5, 'b84c000000', '返零支 mov eax,0x4c')
pin(0x6F528D6A, 1, 'e8', 'is_dirty 轮询站')
check(e8t(0x6F528D6A) == 0x6F359FF0, '站 0x6f528d6a→FUN_6f359ff0（EV7 S2 既钉复钉）')
pin(0x6F528D6F, 2, '6aff', 'push -1（FUN_6f3f6920 第四参·对 6f4a12b0 push 4）')
pin(0x6F528D7E, 3, '0f94c3', 'sete bl（信封 !dirty 参·双槽复用）')
check(e8t(0x6F528D81) == 0x6F3F6920 and e8t(0x6F528D88) == 0x6F052F30,
      '面积链同族复用')
check(e8t(0x6F528DA7) == 0x6F545390, 'FUN_6f545390 预备站（零在档·沿留；ecx=this·13 push 信封·ebx=!dirty×2）')
check(e8t(0x6F528DB0) == 0x6F41BD50, 'FUN_6f41bd50 施加站（edx=545390 结果·ecx=edi host·信封栈复用）')
pin(0x6F528DB8, 2, '74a2', '施加返零→je 0x4c 支（双出口对合）')

say('== S3 包装体 FUN_6f4a15f0 首录 ==')
pin(0x6F4A15F0, 7, '558bec83ec0c56', '入口（sub esp,0xc; push esi）')
pin(0x6F4A164F, 3, 'c20400', '终端 ret 4')
check(disasm_count(0x6F4A15F0, 0x6F4A1652) == 37, f'线性条数 37（实 {disasm_count(0x6F4A15F0, 0x6F4A1652)}）')
check(e8t(0x6F4A15FC) == 0x6F528CB0, '首站→FUN_6f528cb0（其唯一 E8 caller·返非零即透传）')
check(e8t(0x6F4A160E) == 0x6F038AE0, '[esi+0x30] 惰取 fallback（同族第三例）')
pin(0x6F4A161B, 6, 'ff92b8000000', 'vt+0xb8 槽调（&out=[ebp-0xc]·disp32 形）')
pin(0x6F4A1623, 1, 'e8', 'vt 产物处理 call')
check(e8t(0x6F4A1623) == 0x6F03B720, 'FUN_6f03b720（同族复用）')
pin(0x6F4A162B, 6, '83ec088bcc89', 'sub esp,8 栈上 8B 点值拷贝域')
check(e8t(0x6F4A1638) == 0x6F631570, 'FUN_6f631570 点校验（零在档·沿留）')
pin(0x6F4A163F, 5, 'bacf000000', 'mov edx,0xcf（返 0→0xcf 失败码·本窗新见）')
pin(0x6F4A1646, 3, '0f44ca', 'cmove ecx,edx')

say('== S4 caller/表位三通道（E8+E9 双码＋imm32 .text＋全镜像 dword）==')
check(rel_callers(0x6F4A12B0, 0xE8) == [] and rel_callers(0x6F4A12B0, 0xE9) == [],
      'FUN_6f4a12b0 E8+E9 零站')
check(imm_text_refs(0x6F4A12B0) == [], 'FUN_6f4a12b0 imm32(.text) 零站')
r1 = image_refs(0x6F4A12B0)
check(r1 == [0x6F9CF868], f'.rdata dword 恰 1（实 {[hex(v) for v in r1]}）')
c8 = rel_callers(0x6F528CB0, 0xE8)
check(len(c8) == 1 and c8[0] == 0x6F4A15FC, f'FUN_6f528cb0 E8 恰 1＝0x6f4a15fc（实 {[hex(v) for v in c8]}）')
r2 = image_refs(0x6F528CB0)
check(len(r2) == 13 and 0x6F9AE494 in r2 and 0x6F9FB1F8 in r2 and 0x6FA48AA8 in r2,
      f'.rdata 13 表位（实 {[hex(v) for v in r2]}）')
check(rel_callers(0x6F4A15F0, 0xE8) == [] and rel_callers(0x6F4A15F0, 0xE9) == []
      and imm_text_refs(0x6F4A15F0) == [], 'FUN_6f4a15f0 E8+E9+imm32(.text) 零站')
r3 = image_refs(0x6F4A15F0)
check(r3 == [0x6F9C8780], f'.rdata dword 恰 1（实 {[hex(v) for v in r3]}）')
pin(0x6F9CF868, 4, 'b0124a6f', '表位 0x6f9cf868←FUN_6f4a12b0')
pin(0x6F9C8780, 4, 'f0154a6f', '表位 0x6f9c8780←FUN_6f4a15f0')

say('== S5 既档 join（e0264 增补十四/十六 extent 对合·EV7 沿留①核转）==')
pin(0x6F570190, 3, '558bec', 'FUN_6f570190 入口（e0264 增补十四 extent 起点字节验）')
pin(0x6F570334, 3, 'c2140000'[:6], 'FUN_6f570190 终端 ret 0x14（extent 端字节验）')
check(0x6F57025D >= 0x6F570190 and 0x6F57025D < 0x6F570337,
      'EV7 站 0x6f57025d ∈ e0264 增补十四 extent [0x6f570190,0x6f570337)')
pin(0x6F4AF640, 3, '558bec', 'FUN_6f4af640 入口（e0264 增补十六②(b) extent 起点字节验）')
check(0x6F4AF77B >= 0x6F4AF640 and 0x6F4AF77B < 0x6F4AF922,
      'EV7 站 0x6f4af77b ∈ e0264 增补十六②(b) extent [0x6f4af640,0x6f4af922)')
cs = rel_callers(0x6F359FF0, 0xE8)
check(len(cs) == 4, f'FUN_6f359ff0 E8 callers 仍恰 4（EV7 S2 复钉·实 {len(cs)}）')

say('')
say(f'SUMMARY PASS={PASS} FAIL={FAIL} TOTAL={PASS+FAIL}')
say('BATTLE-CMDBAR-CONSUMER-R470 零桥 capstone 探针（R470·消费侧转录批）')
if WRITE:
    os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
    open(SUMMARY_PATH, 'wb').write(('\n'.join(LINES) + '\n').encode('utf-8'))
    print(f'WRITE sha256={hashlib.sha256(open(SUMMARY_PATH,"rb").read()).hexdigest()}')
elif CHECK:
    same = ('\n'.join(LINES) + '\n').encode('utf-8') == open(SUMMARY_PATH, 'rb').read()
    print(f'CHECK same={same}')
    sys.exit(0 if same else 1)
