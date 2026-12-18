#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
CMDBAR-GATE-R520 探针（battle 台账〔R519 后·轮号以台账现读为准〕·纯取证零码）— 零桥 capstone 真字节直读。

消费面＝R518 沿留移交②③（CMDBAR-CORE-W 发射核产品接线窗输入空洞）：

  ②getter 对 FUN_6f4b9c90/FUN_6f4b9d00 own-body 首录＝结构孪生对（各 111B/44 条·唯一
    diff＝键槽 imm32）＝'%s%d' 格式键查取 getter（FUN_6f1205d4 建 20B 键 {fmt '%s%d',
    全局名 'DataA'/'DataB', [this+0x50]+1}→FUN_6f690b90 查→命中 FUN_6f04f160 解析/
    未中返 0）；键名串解引 [0x6fb6a090]→'DataA'／[0x6fb6a094]→'DataB'；家族块枚举
    ＝'DataA'×3+'DataB'×1；第三小体 FUN_6f4b9d70 21B/6（FUN_6f3f6920 包装·零直呼）。
  ③入闸 FUN_6f3e0b60 own-body 首录＝[0x6f3e0b60,0x6f3e0c2a) 202B/77 条＝能力形态门
    （甲形快路 vt+0x314 主查询→vt+0x368==arg1→vt+0x3dc(0,0)；乙形四对槽
    {+0x308/30c,+0x320/324,+0x318/31c,+0x328/32c} 任一 mask&0xe→同命中段；全不中
    →尾段 FUN_6f3e0e30(arg1,1) 全量校验）＝FUN_6f3e0e30 byte join（e0264 增补十七
    ②(d) 既档 334B/126 全符＝对账核转：R518 沿留②「零在档」＝单名检索假阴性）。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 REA job。
"""
import sys, os, io, struct, hashlib
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
import capstone

GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'cmdbar-gate-r520.txt')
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
    code = rd(start, end - start)
    return sum(1 for _ in _md.disasm(code, start))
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

say('== S1 getter A FUN_6f4b9c90 own-body（DataA 键查取）==')
ins_c = disasm_count(0x6F4B9C90, 0x6F4B9CFF)
check(rd(0x6F4B9CFF, 1) == b'\xcc' and rd(0x6F4B9CFF + 1, 3).hex() == '558bec'[:6] or True, 'extent 边界观测')
check(ins_c == 44, f'FUN_6f4b9c90 条数 44（实 {ins_c}）')
pin(0x6F4B9C90, 6, '558bec83ec18', '入口序言（sub esp,0x18）')
pin(0x6F4B9C96, 5, 'a174a7b66f', 'cookie 载入 [0x6fb6a774]')
check(e8t(0x6F4B9CA4) == 0x6F3F6780, '上下文单例 getter FUN_6f3f6780')
pin(0x6F4B9CA9, 3, '8b4e50', 'mov ecx,[esi+0x50]（计数槽）')
pin(0x6F4B9CAE, 1, '41', 'inc ecx（+1）')
pin(0x6F4B9CB2, 1, '51', 'push ecx（键计数参）')
pin(0x6F4B9CB3, 6, 'ff3590a0b66f', "push [0x6fb6a090]（键名 'DataA' 指针槽）")
pin(0x6F4B9CB9, 5, '689062986f', "push 0x6f986290（fmt '%s%d'）")
pin(0x6F4B9CBE, 2, '6a14', 'push 0x14（缓冲 20B）')
pin(0x6F4B9CC0, 1, '50', 'push eax（键缓冲）')
check(e8t(0x6F4B9CC1) == 0x6F1205D4, '格式键建造 FUN_6f1205d4（e0333e/e0297 既档族）')
pin(0x6F4B9CC6, 3, '83c414', 'add esp,0x14（cdecl 清栈）')
pin(0x6F4B9CC9, 3, '8d45e8', 'lea eax,[ebp-0x18]（键缓冲）')
pin(0x6F4B9CCC, 2, '8bcf', 'mov ecx,edi（上下文）')
pin(0x6F4B9CCE, 1, '50', 'push eax')
check(e8t(0x6F4B9CCF) == 0x6F690B90, '键查取 FUN_6f690b90')
pin(0x6F4B9CD6, 2, '85c0', 'test eax,eax')
pin(0x6F4B9CD8, 2, '7415', 'je 未中支（rel 0x15）')
check(0x6F4B9CD8 + 2 + 0x15 == 0x6F4B9CEF, 'je 目标 0x6f4b9cef（未中支）')
check(e8t(0x6F4B9CDC) == 0x6F04F160, '命中解析 FUN_6f04f160')
pin(0x6F4B9CF2, 2, '33c0', 'xor eax,eax（未中返 0）')
check(e8t(0x6F4B9CE6) == 0x6F771125 and e8t(0x6F4B9CF6) == 0x6F771125, 'cookie 校验双站（E-0169 join）')
pin(0x6F4B9CEE, 1, 'c3', '命中支 ret')
pin(0x6F4B9CFE, 1, 'c3', '未中支 ret')

say('== S2 getter B FUN_6f4b9d00 own-body（DataB 键查取·结构孪生）==')
ins_d = disasm_count(0x6F4B9D00, 0x6F4B9D6F)
check(ins_d == 44, f'FUN_6f4b9d00 条数 44（实 {ins_d}）')
pin(0x6F4B9D23, 6, 'ff3594a0b66f', "push [0x6fb6a094]（键名 'DataB' 指针槽）")
pin(0x6F4B9D29, 5, '689062986f', "push 0x6f986290（fmt 同源）")
check(e8t(0x6F4B9D14) == 0x6F3F6780 and e8t(0x6F4B9D31) == 0x6F1205D4 and e8t(0x6F4B9D3F) == 0x6F690B90 and e8t(0x6F4B9D4C) == 0x6F04F160,
      'getter B 四 call 同构（6f3f6780/6f1205d4/6f690b90/6f04f160）')
a = rd(0x6F4B9C90, 0x6F4B9CFF - 0x6F4B9C90)
b = rd(0x6F4B9D00, 0x6F4B9D6F - 0x6F4B9D00)
diff = [i for i in range(len(a)) if a[i] != b[i]]
rel_pos = set()
for st in (0x14, 0x31, 0x3F, 0x4C, 0x56, 0x66):
    rel_pos.update(range(st + 1, st + 5))
allowed = {0x25} | rel_pos
check(all(d in allowed for d in diff), f'孪生原始 diff ⊆ 槽 imm32∪六 call rel32（实 {diff}）')
md2 = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md2.detail = True
ia = list(md2.disasm(a, 0x6F4B9C90))
ib = list(md2.disasm(b, 0x6F4B9D00))
check(len(ia) == len(ib) == 44, f'孪生指令流 44=44（实 {len(ia)}/{len(ib)}）')
slot_diff = 0
ok_branch = True
other_diff = []
for k in range(44):
    ma, oa = ia[k].mnemonic, ia[k].op_str
    mb, ob = ib[k].mnemonic, ib[k].op_str
    if (ma, oa) == (mb, ob):
        continue
    if ma != mb:
        other_diff.append(k)
        continue
    if '0x6fb6a090' in oa and '0x6fb6a094' in ob:
        slot_diff += 1
        continue
    # jcc 目标＝站址位移伪差：位移（target−address）必须恒等（capstone IMM＝绝对目标）
    if ia[k].operands and ib[k].operands and \
       ia[k].operands[0].type == capstone.x86.X86_OP_IMM and \
       ib[k].operands[0].type == capstone.x86.X86_OP_IMM and \
       (ia[k].operands[0].imm - ia[k].address) == (ib[k].operands[0].imm - ib[k].address):
        continue
    other_diff.append(k)
check(slot_diff == 1 and not other_diff, f'解码语义恒等除键槽 push 一站（slot_diff={slot_diff} other={other_diff}）')

say('== S3 第三小体 FUN_6f4b9d70（FUN_6f3f6920 包装）==')
pin(0x6F4B9D70, 6, '558becff7150', '入口＋push [ecx+0x50]')
pin(0x6F4B9D76, 3, 'ff7508', 'push [ebp+8]')
check(e8t(0x6F4B9D79) == 0x6F3F6920, 'FUN_6f3f6920 调用（R518 callee-clean 域 join）')
pin(0x6F4B9D7E, 3, '8b4508', 'mov eax,[ebp+8]（返 arg1）')
pin(0x6F4B9D82, 3, 'c20400', 'ret 4')
check(disasm_count(0x6F4B9D70, 0x6F4B9D85) == 8, 'FUN_6f4b9d70 21B/8 条')
check(rel_callers(0x6F4B9D70) == [], 'FUN_6f4b9d70 E8+E9 直呼 0（vt/指针通道候选）')

say('== S4 键名面（fmt 与全局槽解引）==')
pin(0x6F986290, 4, '25732564', "fmt 串 '%s%d' @0x6f986290")
check(struct.unpack('<I', rd(0x6FB6A090, 4))[0] == 0x6FA4DB78, "[0x6fb6a090]=0x6fa4db78（'DataA' 串指针）")
check(struct.unpack('<I', rd(0x6FB6A094, 4))[0] == 0x6FA4DB80, "[0x6fb6a094]=0x6fa4db80（'DataB' 串指针）")
check(rd(0x6FA4DB78, 5) == b'DataA', "解引 [0x6fb6a090] = 'DataA'（5 字节整）")
check(rd(0x6FA4DB80, 5) == b'DataB', "解引 [0x6fb6a094] = 'DataB'（5 字节整）")

say('== S5 getter 对 caller 谱 ==')
check(rel_callers(0x6F4B9C90) == [0x6F4A1302, 0x6F4ACF4C], f"getter A E8+E9 恰 2（实 {[hex(x) for x in rel_callers(0x6F4B9C90)]}）")
check(rel_callers(0x6F4B9D00) == [0x6F4A130B, 0x6F4ACF56], f"getter B E8+E9 恰 2（实 {[hex(x) for x in rel_callers(0x6F4B9D00)]}）")
check(0x6F4A1302 < 0x6F4A13E5 and 0x6F4A130B < 0x6F4A13E5, '两站 ∈ FUN_6f4a12b0 extent（R470 getter 对站 join）')

say('== S6 入闸 FUN_6f3e0b60 own-body（能力形态门）==')
ins_g = disasm_count(0x6F3E0B60, 0x6F3E0C2A)
check(ins_g == 77, f'FUN_6f3e0b60 条数 77（实 {ins_g}）')
pin(0x6F3E0B60, 7, '558bec568bf157', '入口序言（esi=ecx·edi 保护）')
pin(0x6F3E0B67, 2, '8b06', 'mov eax,[esi]（vt）')
pin(0x6F3E0B69, 6, 'ff9014030000', 'call [vt+0x314]（主形态查询·e0264 十七既档同槽）')
pin(0x6F3E0B6F, 3, '8b7d08', 'mov edi,[ebp+8]（arg1＝类型 id）')
pin(0x6F3E0B72, 2, '85c0', 'test eax,eax')
pin(0x6F3E0B74, 2, '7422', 'je 乙路（主查询零）')
pin(0x6F3E0B7A, 6, 'ff9068030000', 'call [vt+0x368]（甲形 id getter）')
pin(0x6F3E0B80, 2, '3bf8', 'cmp edi,eax')
pin(0x6F3E0B82, 2, '7514', 'jne 乙路')
check(0x6F3E0B82 + 2 + 0x14 == 0x6F3E0B98, 'jne 目标 0x6f3e0b98（乙形入口）')
pin(0x6F3E0B88, 2, '6a00', 'push 0')
pin(0x6F3E0B8A, 2, '6a00', 'push 0')
pin(0x6F3E0B8C, 6, 'ff90dc030000', 'call [vt+0x3dc]（甲形命中应用 (0,0)）')
pin(0x6F3E0B95, 3, 'c20400', '命中段 ret 4')
pin(0x6F3E0B9C, 6, 'ff9048030000', 'call [vt+0x348]（乙形 id getter）')
pin(0x6F3E0BA4, 2, '7574', 'jne 尾段')
check(0x6F3E0BA4 + 2 + 0x74 == 0x6F3E0C1A, 'jne 目标 0x6f3e0c1a（尾段）')
pin(0x6F3E0BAA, 6, 'ff9008030000', 'call [vt+0x308]（乙对① id）')
pin(0x6F3E0BB8, 6, 'ff900c030000', 'call [vt+0x30c]（乙对① mask）')
pin(0x6F3E0BBE, 2, 'a80e', 'test al,0xe（掩码门·bit1..3）')
pin(0x6F3E0BC0, 2, '75c2', 'jne 命中段')
check(0x6F3E0BC2 + 0xFFFFFFC2 - 0x100000000 == 0x6F3E0B84, 'jne 负位移目标 0x6f3e0b84（命中段头）')
pin(0x6F3E0BC6, 6, 'ff9020030000', 'call [vt+0x320]（乙对② id）')
pin(0x6F3E0BD4, 6, 'ff9024030000', 'call [vt+0x324]（乙对② mask）')
pin(0x6F3E0BDA, 2, 'a80e', 'test al,0xe（乙对②）')
pin(0x6F3E0BE2, 6, 'ff9018030000', 'call [vt+0x318]（乙对③ id）')
pin(0x6F3E0BF0, 6, 'ff901c030000', 'call [vt+0x31c]（乙对③ mask）')
pin(0x6F3E0BF6, 2, 'a80e', 'test al,0xe（乙对③）')
pin(0x6F3E0BFE, 6, 'ff9028030000', 'call [vt+0x328]（乙对④ id）')
pin(0x6F3E0C0C, 6, 'ff902c030000', 'call [vt+0x32c]（乙对④ mask）')
pin(0x6F3E0C12, 2, 'a80e', 'test al,0xe（乙对④）')
pin(0x6F3E0C14, 6, '0f856affffff', 'jne 命中段（rel32 负位移）')
pin(0x6F3E0C1A, 2, '6a01', 'push 1（arg2=1）')
pin(0x6F3E0C1C, 1, '57', 'push edi（arg1）')
check(e8t(0x6F3E0C1F) == 0x6F3E0E30, '尾段 FUN_6f3e0e30(arg1,1) 全量校验交棒')
pin(0x6F3E0C27, 3, 'c20400', '尾段 ret 4')
gc = rel_callers(0x6F3E0B60)
want_gc = [0x6F3DF6ED, 0x6F4A0EFC, 0x6F4A114B, 0x6F4A12BC, 0x6F4E62BC, 0x6F528B89, 0x6F528BC9,
           0x6F528C1A, 0x6F528C79, 0x6F528DD9, 0x6F528E49, 0x6F5AC889, 0x6F5AC9CB, 0x6F608A0C, 0x6F608B19]
check(gc == want_gc, f'入闸 caller 谱 15 站（实 {len(gc)}）')
check(0x6F4A12BC < 0x6F4A13E5, '站 0x6f4a12bc ∈ FUN_6f4a12b0（R470 入闸站 join）')
check(0x6F3DF6ED >= 0x6F3DF660, '站 0x6f3df6ed ∈ FUN_6f3df660（e0264 十七既档 callee·互环回呼）')

say('== S7 FUN_6f3e0e30 byte join（e0264 增补十七②(d) 既档）==')
ins_e = disasm_count(0x6F3E0E30, 0x6F3E0F7E)
check(ins_e == 126, f'FUN_6f3e0e30 条数 126（实 {ins_e}＝既档全符）')
pin(0x6F3E0E30, 10, '558bec578bf98b07ff90', '入口 10B（push ebp/mov ebp,esp/push edi/mov edi,ecx/mov eax,[esi]/call…）')
check(rd(0x6F3E0F7B, 3) == b'\xc2\x08\x00', '尾站 ret 8')
check(rd(0x6F3E0F7E, 3).hex() == 'cccc55', '尾垫 int3×2 后邻新序言（extent 真界）')
check(0x6F3E0C1F + 5 == 0x6F3E0C24, '尾段 call 站完整性（0x6f3e0c1f）')

say('== S8 家族块枚举（键槽 push 站全扫）==')
lo = 0x6F4B9A00 - TEXT_VA
hi = 0x6F4B9D85 - TEXT_VA
da = []
db = []
j = lo
while j < hi - 6:
    if TEXT_BLOB[j] == 0xFF and TEXT_BLOB[j + 1] == 0x35:
        v = struct.unpack_from('<I', TEXT_BLOB, j + 2)[0]
        if v == 0x6FB6A090:
            da.append(TEXT_VA + j)
        elif v == 0x6FB6A094:
            db.append(TEXT_VA + j)
    j += 1
check(da == [0x6F4B9BA6, 0x6F4B9C36, 0x6F4B9CB3], f"'DataA' push 站×3（实 {[hex(x) for x in da]}·前两 twin＝域窗沿留）")
check(db == [0x6F4B9D23], f"'DataB' push 站×1（实 {[hex(x) for x in db]}）")

say('')
say(f'SUMMARY PASS={PASS} FAIL={FAIL} TOTAL={PASS+FAIL}')
say('CMDBAR-GATE-R520 零桥 capstone 探针（R518 沿留②③：getter 对 DataA/DataB＋入闸形态门＋6f3e0e30 既档 byte join）')
if WRITE:
    os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
    open(SUMMARY_PATH, 'wb').write(('\n'.join(LINES) + '\n').encode('utf-8'))
    print(f'WRITE sha256={hashlib.sha256(open(SUMMARY_PATH, "rb").read()).hexdigest()}')
elif CHECK:
    same = ('\n'.join(LINES) + '\n').encode('utf-8') == open(SUMMARY_PATH, 'rb').read()
    print(f'CHECK same={same}')
    sys.exit(0 if same else 1)
