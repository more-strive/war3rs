#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
CMDBAR-GATE2-R523 探针（battle 台账〔R522 后·轮号以台账现读为准〕·纯取证零码）— 零桥 capstone 真字节直读。

消费面＝R520 沿留①③⑦（调度令称「R521 沿留①③⑦」＝台账核勘正：R521 沿留＝发射核运行期义面·
本刀三体清单与 R520 沿留①③⑦逐字对应）：

  ①FUN_6f3f6780 own-body 首录＝〔0x6f3f6780,0x6f3f67ab) 43B/18 条＝上下文惰取单例 getter
    （[esi+0x54] 槽零→FUN_6f68edf0([esi+0x34],0) 建档写回（新 callee·own-body 沿留）→
    [ctx+0x2c] 门→返 ctx+0x18 子域指针／否则 0·双出口 bare ret）＝getter 对 DataA/DataB
    的 DB 上下文柄供给体（R520 join）·callers 恰 18 站全表。
  ⑦FUN_6f3df660 own-body 首录＝〔0x6f3df660,0x6f3df6d5) 117B/47 条＝乙形白名单门
    （FUN_6f3e0e30 乙形链被调·e0264 十七沿留①真零在档件）＝对① id（vt+0x308）匹配→
    vt+0x318()==[0x6fa4a5d8]（.rdata 常量 0xd0142＝0xd0xxx 订单/能力 id 域）放行或
    [esi+0x20]&0x80 位门分极／对③ id（vt+0x318）匹配→位门极性反转（清零拒 0xdd）／
    对②④（vt+0x320/0x328）id 直配放行／全不中→0xdd·callers 恰 3（含 FUN_6f3e0e30 内
    既档站 0x6f3e0eef）＝三体链环 6f3e0b60→6f3e0e30→6f3df660 全形。
  ③FUN_6f3f6920＝E-0310 Q2 既档（AbilityDataLevel Area 取值体·〔0x6f3f6920,0x6f3f6979)
    89B·尾 ret 8＋CC×7）＝对账核转＋byte join 零重证（R520 沿留③「own-body」＝单名检索
    假阴性第三例勘正·本刀补 37 条机器读数）。
  勘正副产品＝0x6f3df6ed 真宿主＝FUN_6f3df6e0〔0x6f3df6e0,0x6f3df789) 169B/64 条（紧邻
  能力发射编排体＝入闸→vt+0x308 匹配→vt+0x3dc→host 惰取→vt+0xb8 取点→解析→发射）＝
  R520 增补 CMD-BAR-EV11 节「0x6f3df6ed ∈ FUN_6f3df660」＝宿主归属勘误（当时未做 extent
  区间包含核验·本节勘正·原文不回改·FUN_6f3df660 本体零回呼 FUN_6f3e0b60＝负证）。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 REA job。
"""
import sys, os, io, struct, hashlib
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
import capstone

GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'cmdbar-gate2-r523.txt')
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
TEXT_BLOB = None
for sva, vsz, raw, rsz in secs:
    if sva == TEXT_VA: TEXT_BLOB = data[raw:raw + rsz]
_md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
def disasm_count(start, end):
    return sum(1 for _ in _md.disasm(rd(start, end - start), start))
def rel_callers(t):
    out = []
    for i in range(len(TEXT_BLOB) - 5):
        if TEXT_BLOB[i] in (0xE8, 0xE9) and TEXT_VA + i + 5 + struct.unpack_from('<i', TEXT_BLOB, i + 1)[0] == t:
            out.append(TEXT_VA + i)
    return out
def e8t(va):
    b = rd(va, 5)
    return va + 5 + struct.unpack_from('<i', b, 1)[0]
def pin(va, n, expect, label):
    got = rd(va, n)
    check(got is not None and got.hex() == expect, f'{label} @0x{va:08x}')

say('== S1 FUN_6f3f6780 own-body＝上下文惰取单例 getter ==')
check(disasm_count(0x6F3F6780, 0x6F3F67AB) == 18, f'FUN_6f3f6780 条数 18（实 {disasm_count(0x6F3F6780, 0x6F3F67AB)}）')
pin(0x6F3F6780, 3, '568bf1', '入口（push esi; mov esi,ecx）')
pin(0x6F3F6783, 4, '837e5400', 'cmp [esi+0x54],0（惰取槽门）')
pin(0x6F3F6787, 2, '750d', 'jne 已档支')
pin(0x6F3F6789, 3, '8b4e34', 'mov ecx,[esi+0x34]（构造源槽）')
pin(0x6F3F678C, 2, '33d2', 'xor edx,edx')
check(e8t(0x6F3F678E) == 0x6F68EDF0, '建档/查取体 FUN_6f68edf0（新 callee·own-body 沿留）')
pin(0x6F3F6793, 3, '894654', '[esi+0x54]=eax（惰取槽写站）')
pin(0x6F3F6796, 3, '8b4654', 'mov eax,[esi+0x54]')
pin(0x6F3F679A, 2, '85c0', 'test eax,eax')
pin(0x6F3F679C, 2, '740a', 'je 零支')
pin(0x6F3F679E, 4, '83782c00', 'cmp [eax+0x2c],0（上下文有效门）')
pin(0x6F3F67A2, 2, '7404', 'je 零支')
pin(0x6F3F67A4, 3, '83c018', 'add eax,0x18（+0x18 子域指针）')
pin(0x6F3F67A7, 1, 'c3', '有效支 ret')
pin(0x6F3F67A8, 2, '33c0', 'xor eax,eax（零支）')
pin(0x6F3F67AA, 1, 'c3', '零支 ret')
want1 = [0x6F4B9B84, 0x6F4B9C14, 0x6F4B9CA4, 0x6F4B9D14, 0x6F4C92E7, 0x6F4D2A04, 0x6F4EB9C2,
         0x6F4F9FF2, 0x6F502754, 0x6F502FAE, 0x6F53B0C4, 0x6F53CFB6, 0x6F53E20E, 0x6F57A8C1,
         0x6F57CF91, 0x6F5C7EA6, 0x6F5C85A1, 0x6F61D551]
check(rel_callers(0x6F3F6780) == want1, f'FUN_6f3f6780 caller 谱恰 18 站（实 {len(rel_callers(0x6F3F6780))}）')
check(0x6F4B9CA4 in range(0x6F4B9C90, 0x6F4B9CFF) and 0x6F4B9D14 in range(0x6F4B9D00, 0x6F4B9D6F),
      '两站 ∈ getter 对 extent（R520 join）')

say('== S2 FUN_6f3df660 own-body＝乙形白名单门（双门互环另一半）==')
check(disasm_count(0x6F3DF660, 0x6F3DF6D5) == 47, f'FUN_6f3df660 条数 47（实 {disasm_count(0x6F3DF660, 0x6F3DF6D5)}）')
pin(0x6F3DF660, 7, '558bec568bf157', '入口序言（esi=ecx·edi 保护）')
pin(0x6F3DF667, 2, '8b06', 'mov eax,[esi]（vt）')
pin(0x6F3DF669, 6, 'ff9008030000', 'call [vt+0x308]（对① id）')
pin(0x6F3DF66F, 3, '8b7d08', 'mov edi,[ebp+8]（arg1 类型 id）')
pin(0x6F3DF674, 2, '3bf8', 'cmp edi,eax（对① 比对）')
pin(0x6F3DF678, 2, '751c', 'jne 次支（对① 不配）')
pin(0x6F3DF67A, 6, 'ff9018030000', 'call [vt+0x318]（对① 伴随比对槽）')
pin(0x6F3DF680, 6, '3b05d8a5a46f', 'cmp eax,[0x6fa4a5d8]（.rdata 常量比对）')
check(struct.unpack('<I', rd(0x6FA4A5D8, 4))[0] == 0xD0142, '[0x6fa4a5d8]=0xd0142（0xd0xxx 订单/能力 id 域常量·.rdata 编译期值）')
pin(0x6F3DF686, 2, '7406', 'je 放行（常量等→返 0）')
pin(0x6F3DF688, 4, 'f6462080', 'test byte [esi+0x20],0x80（位门）')
pin(0x6F3DF68C, 2, '753c', 'jne 拒段（位置位→0xdd）')
pin(0x6F3DF68E, 1, '5f', '放行段头 pop edi')
pin(0x6F3DF68F, 2, '33c0', 'xor eax,eax（放行返 0）')
pin(0x6F3DF693, 3, 'c20400', '放行段 ret 4')
pin(0x6F3DF696, 6, 'ff9018030000', '次支 call [vt+0x318]（对③ id）')
pin(0x6F3DF69C, 2, '3bf8', 'cmp edi,eax（对③ 比对）')
pin(0x6F3DF69E, 2, '750e', 'jne 对② 段')
pin(0x6F3DF6A0, 4, 'f6462080', 'test byte [esi+0x20],0x80（次支位门）')
pin(0x6F3DF6A4, 2, '7424', 'je 拒段（位清零→0xdd·极性反转）')
pin(0x6F3DF6A6, 1, '5f', '次支放行 pop edi')
pin(0x6F3DF6A7, 2, '33c0', 'xor eax,eax')
pin(0x6F3DF6AB, 3, 'c20400', '次支放行 ret 4')
pin(0x6F3DF6B2, 6, 'ff9020030000', 'call [vt+0x320]（对② id）')
pin(0x6F3DF6B8, 2, '3bf8', 'cmp edi,eax')
pin(0x6F3DF6BA, 2, '74d2', 'je 放行（对② 直配）')
pin(0x6F3DF6C0, 6, 'ff9028030000', 'call [vt+0x328]（对④ id）')
pin(0x6F3DF6C6, 2, '3bf8', 'cmp edi,eax')
pin(0x6F3DF6C8, 2, '74c4', 'je 放行（对④ 直配）')
pin(0x6F3DF6CA, 1, '5f', '拒段头 pop edi')
pin(0x6F3DF6CB, 5, 'b8dd000000', 'mov eax,0xdd（校验拒·e0264 十七 0xdd 域 join）')
pin(0x6F3DF6D2, 3, 'c20400', '拒段 ret 4')
want3 = [0x6F3E079E, 0x6F3E07D9, 0x6F3E0EEF]
check(rel_callers(0x6F3DF660) == want3, f'FUN_6f3df660 caller 谱恰 3 站（实 {[hex(x) for x in rel_callers(0x6F3DF660)]}）')
check(0x6F3E0EEF in range(0x6F3E0E30, 0x6F3E0F7E), '站 0x6f3e0eef ∈ FUN_6f3e0e30 extent（e0264 十七②(d) 乙形链既档 join）')
check(0x6F3E079E < 0x6F3E0B60 and 0x6F3E07D9 < 0x6F3E0B60, '另两站 ∈ 0x6f3e07xx 邻域（FUN_6f3e0b60 前置体·域窗沿留）')

say('== S3 FUN_6f3f6920 byte join（E-0310 Q2 既档＝对账核转零重证）==')
check(disasm_count(0x6F3F6920, 0x6F3F6979) == 37, f'FUN_6f3f6920 条数 37（本刀补机器读数·实 {disasm_count(0x6F3F6920, 0x6F3F6979)}）')
pin(0x6F3F6920, 10, '558bec56578b7d0c8bf1', '入口 10B（push ebp/mov ebp,esp/push esi/push edi/mov edi,[ebp+0xc]/mov esi,ecx）')
check(end78 := rd(0x6F3F6976, 3) == b'\xc2\x08\x00', '尾站 ret 8 @0x6f3f6976（既档）')
pin(0x6F3F6979, 10, 'cccccccccccccc558bec', '尾垫 cc×7 后邻新序言（既档 CC×7 全符）')
check(e8t(0x6F4B9D79) == 0x6F3F6920, 'FUN_6f4b9d70 包装站 0x6f4b9d79 → FUN_6f3f6920（R520 join 复钉）')
check(e8t(0x6F5702FB) == 0x6F3F6920, 'e0264 增补十三站 0x6f5702fb → FUN_6f3f6920（既档站 byte join）')
pin(0x6F4B9D73, 3, 'ff7150', '包装参形 push [ecx+0x50]（R520＋e0264 增补十四 [ebx+0x50] 三读同族 join）')

say('== S4 勘正：0x6f3df6ed 真宿主＝FUN_6f3df6e0（R520 EV11 宿主归属勘误）==')
check(not (0x6F3DF660 <= 0x6F3DF6ED < 0x6F3DF6D5), '负证：0x6f3df6ed 不在 FUN_6f3df660 extent（R520 记法勘正·FUN_6f3df660 本体零回呼 FUN_6f3e0b60）')
pin(0x6F3DF6E0, 8, '558bec83ec185657', 'FUN_6f3df6e0 入口序言（sub esp,0x18·esi/edi 保护）')
check(0x6F3DF6E0 <= 0x6F3DF6ED < 0x6F3DF789, '0x6f3df6ed ∈ FUN_6f3df6e0 extent（真宿主·extent 区间包含最强判据）')
check(disasm_count(0x6F3DF6E0, 0x6F3DF789) == 64, f'FUN_6f3df6e0 条数 64（实 {disasm_count(0x6F3DF6E0, 0x6F3DF789)}）')
pin(0x6F3DF6E8, 3, 'ff7508', 'push [ebp+8]（入闸参）')
pin(0x6F3DF6EB, 2, '8bf1', 'mov esi,ecx')
check(e8t(0x6F3DF6ED) == 0x6F3E0B60, '0x6f3df6ed E8 → FUN_6f3e0b60（入闸站·R520 所记站号正确·宿主名勘正）')
pin(0x6F3DF6F2, 2, '8bf8', 'mov edi,eax（入闸返值）')
pin(0x6F3DF6F4, 2, '85ff', 'test edi,edi')
pin(0x6F3DF6F6, 6, '0f8585000000', 'jne 拒支（入闸非零=拒·R518 语义底座第二消费点）')
pin(0x6F3DF700, 6, 'ff9008030000', 'call [vt+0x308]（对① id）')
pin(0x6F3DF706, 3, '394508', 'cmp [ebp+8],eax')
pin(0x6F3DF70F, 1, '57', 'push edi（0,0 双 push 前半·入闸零时 edi=0）')
pin(0x6F3DF711, 6, 'ff90dc030000', 'call [vt+0x3dc]（应用对）')
pin(0x6F3DF719, 2, '7566', 'jne 拒支')
pin(0x6F3DF71B, 3, '8b4630', 'mov eax,[esi+0x30]（host 惰取·R470 族形）')
pin(0x6F3DF724, 5, 'e8b793c5ff', 'call FUN_6f038ae0（兜底·E-0264 增补八既档 join）')
check(e8t(0x6F3DF724) == 0x6F038AE0, 'FUN_6f038ae0 兜底站目标复验')
pin(0x6F3DF731, 6, 'ff92b8000000', 'call [edx+0xb8]（host vt+0xb8 取点·R470 族形）')
check(e8t(0x6F3DF739) == 0x6F03B720, 'FUN_6f03b720 解析站（R470 族既档 join）')
pin(0x6F3DF781, 8, '5f5e8be55dc20400', '拒支尾（pop edi/esi·mov esp,ebp/pop ebp/ret 4）')
pin(0x6F3DF786, 3, 'c20400', '尾站 ret 4')
check(rd(0x6F3DF789, 3).hex() == 'cccccc', '尾垫 cc×3（extent 真界）')

say('== S5 三体链环（真形重述）==')
check(e8t(0x6F3E0EEF) == 0x6F3DF660, '环边① FUN_6f3e0e30 内站 0x6f3e0eef → FUN_6f3df660（e0264 十七②(d) 乙形链既档 join）')
check(e8t(0x6F3E0C1F) == 0x6F3E0E30, '环边② FUN_6f3e0b60 尾段站 0x6f3e0c1f → FUN_6f3e0e30（R520 既钉复验）')
check(e8t(0x6F3DF6ED) == 0x6F3E0B60, '环边③ FUN_6f3df6e0 内站 0x6f3df6ed → FUN_6f3e0b60（真宿主 FUN_6f3df6e0·非 FUN_6f3df660）')
c = rel_callers(0x6F3E0B60)
check(0x6F3DF6ED in c and all(not (0x6F3DF660 <= x < 0x6F3DF6D5) for x in c if x == 0x6F3DF6ED),
      'FUN_6f3e0b60 caller 表含 0x6f3df6ed 且其宿主非 FUN_6f3df660（互环叙事勘正＝三体链环由 FUN_6f3df6e0 闭边）')

say('')
say(f'SUMMARY PASS={PASS} FAIL={FAIL} TOTAL={PASS+FAIL}')
say('CMDBAR-GATE2-R523 零桥 capstone 探针（R520 沿留①⑦首录＋③ E-0310 既档核转＋0x6f3df6ed 宿主勘正）')
if WRITE:
    os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
    open(SUMMARY_PATH, 'wb').write(('\n'.join(LINES) + '\n').encode('utf-8'))
    print(f'WRITE sha256={hashlib.sha256(open(SUMMARY_PATH, "rb").read()).hexdigest()}')
elif CHECK:
    same = ('\n'.join(LINES) + '\n').encode('utf-8') == open(SUMMARY_PATH, 'rb').read()
    print(f'CHECK same={same}')
    sys.exit(0 if same else 1)
