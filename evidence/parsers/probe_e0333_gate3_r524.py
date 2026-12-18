#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
CMDBAR-GATE3-R524 探针（battle 台账 R523 后·纯取证零码）— 零桥 capstone 真字节直读。

消费面＝R523 沿留移交①②：
  ①FUN_6f68edf0 own-body 全转录＝〔0x6f68edf0,0x6f68ee20) 48B/21 条 bare ret＝CAbilityDefData*
    惰建/查取体（e0310 业务义＋e0257 R32 三步链摘要 own-body 逐站坐实）＝
    [ebp-4] 键槽(=ecx 键源)→FUN_6f17a710 哈希→FUN_6f696560(ecx=0x6fbecd28 容器,哈希) 查/建
    →零→FUN_6f689d70(esi) 建档→bare ret eax（表指针）；e0257「6f68edf0([node+0x34],0)」
    双参记法精化＝实体单参 ecx 消费·调用方 edx=0 死参残留（双例互证）。
  ②FUN_6f3df6e0 own-body 尾段全转录＝R523 未逐段 0x6f3df73e..0x6f3df780 十九条＋中段补钉＝
    尾段发射＝vt+0xb8 取点 vec3→FUN_6f03b720 解析→三 dword 栈构→**call [vt+0x458]**
    （站 0x6f3df762·thiscall 4 参=构基址/&构[1]/1/&arg1·第 4 参=id 写出通道）→读回 arg1→
    0xdd 校验拒→**call [vt+0x42c]**（站 0x6f3df777·换 id 槽·新钉）→返 edi；caller 恰 2 站
    （0x6f4a0f4f/0x6f4a117f·前置邻域·宿主非 FUN_6f4a12b0 负证）。
  副产品＝0x6f68ee20 紧邻体首录壳〔0x6f68ee20,0x6f68ee68) 72B/31 条＝查表布尔查询体
    （FUN_6f68edf0→[+0x2c] 门→FUN_6f04f160 解析→FUN_6f68fe20 软浮点转整→返 1/0 双出口 ret 4）。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 REA job。
"""
import sys, os, io, struct, hashlib
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
import capstone

GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'cmdbar-gate3-r524.txt')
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

say('== S1 FUN_6f68edf0 own-body 全转录＝CAbilityDefData* 惰建/查取体 ==')
check(disasm_count(0x6F68EDF0, 0x6F68EE20) == 21, f'FUN_6f68edf0 条数 21（实 {disasm_count(0x6F68EDF0, 0x6F68EE20)}）')
pin(0x6F68EDF0, 3, '558bec', '入口序言')
pin(0x6F68EDF3, 1, '51', 'push ecx（键槽分配）')
pin(0x6F68EDF4, 1, '56', 'push esi')
pin(0x6F68EDF5, 3, '8d45fc', 'lea eax,[ebp-4]（键槽址）')
pin(0x6F68EDF8, 2, '8bf1', 'mov esi,ecx（键源=thiscall this）')
pin(0x6F68EDFA, 1, '50', 'push eax（栈参=&键槽）')
pin(0x6F68EDFB, 2, '8bc8', 'mov ecx,eax（this=&键槽·双通道同址）')
pin(0x6F68EDFD, 3, '8975fc', 'mov [ebp-4],esi（键槽=键源）')
check(e8t(0x6F68EE00) == 0x6F17A710, '站① FUN_6f17a710（哈希体·22 处既档 join）')
pin(0x6F68EE05, 1, '50', 'push eax（哈希值入栈）')
pin(0x6F68EE06, 5, 'b928cdbe6f', 'mov ecx,0x6fbecd28（全局容器）')
check(struct.unpack('<I', rd(0x6FBECD28, 4))[0] == 0x0, '[0x6fbecd28]=0x0（.data 静态零值＝运行期惰建容器指针槽）')
check(e8t(0x6F68EE0B) == 0x6F696560, '站② FUN_6f696560（查/建·e0257 R32 摘要 join）')
pin(0x6F68EE10, 2, '85c0', 'test eax,eax')
pin(0x6F68EE12, 2, '7507', 'jne 命中支（==0 落建档）')
pin(0x6F68EE14, 2, '8bce', 'mov ecx,esi（建档 this=键源）')
check(e8t(0x6F68EE16) == 0x6F689D70, '站③ FUN_6f689d70（建档·e0257 join）')
pin(0x6F68EE1B, 1, '5e', 'pop esi')
pin(0x6F68EE1C, 2, '8be5', 'mov esp,ebp')
pin(0x6F68EE1E, 1, '5d', 'pop ebp')
pin(0x6F68EE1F, 1, 'c3', 'bare ret（eax=查/建表指针·无栈参清理）')
pin(0x6F68EE20, 3, '558bec', 'extent 真界：尾后零 cc 紧贴 0x6f68ee20 新序言（pad 真界规则）')
want1 = [0x6F3D82ED, 0x6F3D92B3, 0x6F3F678E, 0x6F3F68FE, 0x6F3F6939, 0x6F3F6C29, 0x6F3F6DE9,
         0x6F3F6E9E, 0x6F3F6FAE, 0x6F3F6FE9, 0x6F3F7399, 0x6F3F7429, 0x6F3F7489, 0x6F3F74E9,
         0x6F3F7549, 0x6F3F75A9, 0x6F3F7609, 0x6F3F7669, 0x6F3F76C9, 0x6F3F7729, 0x6F3F78C9, 0x6F3F79E9,
         0x6F3F7E49, 0x6F3F86CE, 0x6F3F9D9E, 0x6F3FA349, 0x6F3FA3BE, 0x6F3FA769, 0x6F3FAC3E,
         0x6F3FAD89, 0x6F3FADEE, 0x6F3FD655, 0x6F3FF48A, 0x6F40A1A0, 0x6F412510, 0x6F454ECB,
         0x6F4BB090, 0x6F4BB509, 0x6F4E3A18, 0x6F4E3A78, 0x6F4F72E8, 0x6F4F7748, 0x6F4F77D8,
         0x6F4F8078, 0x6F4F8828, 0x6F4F88B8, 0x6F4F9098, 0x6F4F9193, 0x6F50B72E, 0x6F50B754,
         0x6F50BAB3, 0x6F50C893, 0x6F57ABF0, 0x6F57AD50, 0x6F57ADC0, 0x6F57AF90, 0x6F57AFE0,
         0x6F57BB90, 0x6F57CEA0, 0x6F5C748C, 0x6F6061B4, 0x6F64FA77, 0x6F68EE30]
check(rel_callers(0x6F68EDF0) == want1, f'FUN_6f68edf0 caller 谱恰 62 站全表（实 {len(rel_callers(0x6F68EDF0))}）')
check(0x6F3F678E in range(0x6F3F6780, 0x6F3F67AB), '站 0x6f3f678e ∈ FUN_6f3f6780 extent（R523 ①既档 join）')
check(0x6F3F6939 in range(0x6F3F6920, 0x6F3F6979), '站 0x6f3f6939 ∈ E-0310 Q2 Area 取值体 extent（R523 S3 既钉）')
check(0x6F3F7429 in range(0x6F3F7410, 0x6F3F7469), '站 0x6f3f7429 ∈ DataA 取值体 extent（e0169 既档）')
check(0x6F3F7489 in range(0x6F3F7470, 0x6F3F74C9), '站 0x6f3f7489 ∈ DataB 取值体 extent（e0309 既档）')
check(0x6F3F74E9 in range(0x6F3F74D0, 0x6F3F7529), '站 0x6f3f74e9 ∈ DataC 取值体 extent（e0309 既档）')
check(0x6F3FAC3E in range(0x6F3FAC30, 0x6F3FAC5B), '站 0x6f3fac3e ∈ FUN_6f3fac30 extent（e0257 88b0 两表·本刀 extent 勘定）')
check(0x6F68EE30 in range(0x6F68EE20, 0x6F68EE68), '站 0x6f68ee30 ∈ 0x6f68ee20 紧邻体 extent（本刀首录壳）')

say('== S2 0x6f68ee20 紧邻体首录壳（副产品）＝查表布尔查询体 ==')
check(disasm_count(0x6F68EE20, 0x6F68EE68) == 31, f'0x6f68ee20 条数 31（实 {disasm_count(0x6F68EE20, 0x6F68EE68)}）')
pin(0x6F68EE20, 4, '558bec51', '入口序言（push ecx 槽）')
pin(0x6F68EE25, 2, '8bf2', 'mov esi,edx（键源=edx 参·与 FUN_6f68edf0 调用方 edx=0 死参相对照＝本体真消费 edx）')
check(e8t(0x6F68EE27) == 0x6F04F160, '站 FUN_6f04f160（DB 解析·R520 沿留②记名 join）')
pin(0x6F68EE2C, 2, '33d2', 'xor edx,edx')
pin(0x6F68EE2E, 2, '8bc8', 'mov ecx,eax（解析返值→FUN_6f68edf0 键源）')
check(e8t(0x6F68EE30) == 0x6F68EDF0, '站 call FUN_6f68edf0（惰建/查取·本刀①体）')
pin(0x6F68EE35, 2, '85c0', 'test eax,eax')
pin(0x6F68EE37, 2, '7509', 'jne 门段')
pin(0x6F68EE39, 2, '33c0', '零支 xor eax,eax（返 0）')
pin(0x6F68EE42, 4, '83782c00', 'cmp [eax+0x2c],0（容器有效门·FUN_6f3f6780 同形门）')
pin(0x6F68EE46, 2, '74f1', 'je 零支')
pin(0x6F68EE48, 1, '56', 'push esi')
pin(0x6F68EE49, 3, '8d4dfc', 'lea ecx,[ebp-4]')
pin(0x6F68EE4C, 1, '51', 'push ecx（转整出参）')
pin(0x6F68EE4D, 3, '8d4818', 'lea ecx,[eax+0x18]（子域=thiscall）')
check(e8t(0x6F68EE50) == 0x6F68FE20, '站 FUN_6f68fe20（软浮点转整·e0309 join）')
pin(0x6F68EE55, 1, '5e', 'pop esi')
pin(0x6F68EE56, 2, '8b08', 'mov ecx,[eax]')
pin(0x6F68EE58, 3, '8b4508', 'mov eax,[ebp+8]（out 参）')
pin(0x6F68EE5B, 2, '8908', 'mov [eax],ecx（写 out）')
pin(0x6F68EE5D, 5, 'b801000000', 'mov eax,1（命中支返 1）')
pin(0x6F68EE65, 3, 'c20400', '尾站 ret 4')
pin(0x6F68EE68, 8, 'cccccccccccccccc', '尾垫 cc×8 后邻 0x6f68ee70 新体（extent 真界）')

say('== S3 FUN_6f3df6e0 own-body 尾段全转录（R523 未逐段补齐）==')
check(disasm_count(0x6F3DF6E0, 0x6F3DF789) == 64, f'FUN_6f3df6e0 条数 64 复验（实 {disasm_count(0x6F3DF6E0, 0x6F3DF789)}）')
pin(0x6F3DF709, 2, '7574', 'jne 0x6f3df77f（对① 不配→返 edi 路径·非拒支）')
pin(0x6F3DF70B, 2, '8b06', 'mov eax,[esi]')
pin(0x6F3DF70D, 2, '8bce', 'mov ecx,esi')
pin(0x6F3DF710, 1, '57', 'push edi（双 0 push 后半·新钉·R523 只钉前半 0x6f3df70f）')
pin(0x6F3DF717, 2, '85c0', 'test eax,eax（vt+0x3dc 返值门·新钉）')
pin(0x6F3DF71E, 2, '85c0', 'test eax,eax（host 槽门·新钉）')
pin(0x6F3DF720, 2, '7507', 'jne 0x6f3df729（host 非零直用·新钉）')
pin(0x6F3DF722, 2, '8bce', 'mov ecx,esi（兜底 this·新钉）')
pin(0x6F3DF729, 2, '8b10', 'mov edx,[eax]（host vt·新钉）')
pin(0x6F3DF72B, 3, '8d4de8', 'lea ecx,[ebp-0x18]（vec3 出参槽·新钉）')
pin(0x6F3DF72E, 1, '51', 'push ecx（新钉）')
pin(0x6F3DF72F, 2, '8bc8', 'mov ecx,eax（取点 this=host·新钉）')
pin(0x6F3DF737, 2, '8bc8', 'mov ecx,eax（解析 this=取点返值·新钉）')
say('-- 尾段 0x6f3df73e..0x6f3df780（R523 未逐·本刀十九站新钉）--')
pin(0x6F3DF73E, 3, '8b45e8', 'mov eax,[ebp-0x18]（取点 vec3[0]）')
pin(0x6F3DF741, 3, '8d4d08', 'lea ecx,[ebp+8]')
pin(0x6F3DF744, 1, '51', 'push ecx（参4=&arg1·id 写出通道）')
pin(0x6F3DF745, 3, '8945f4', 'mov [ebp-0xc],eax（构[0]）')
pin(0x6F3DF748, 3, '8d4df8', 'lea ecx,[ebp-8]')
pin(0x6F3DF74B, 3, '8b45ec', 'mov eax,[ebp-0x14]')
pin(0x6F3DF74E, 3, '8945f8', 'mov [ebp-8],eax（构[1]）')
pin(0x6F3DF751, 3, '8b45f0', 'mov eax,[ebp-0x10]')
pin(0x6F3DF754, 2, '6a01', 'push 1（参3）')
pin(0x6F3DF756, 1, '51', 'push ecx（参2=&构[1]·0x6f3df748 消费点）')
pin(0x6F3DF757, 3, '8945fc', 'mov [ebp-4],eax（构[2]）')
pin(0x6F3DF75A, 3, '8d4df4', 'lea ecx,[ebp-0xc]')
pin(0x6F3DF75D, 2, '8b06', 'mov eax,[esi]（vt）')
pin(0x6F3DF75F, 1, '51', 'push ecx（参1=构基址）')
pin(0x6F3DF760, 2, '8bce', 'mov ecx,esi（thiscall）')
pin(0x6F3DF762, 6, 'ff9058040000', 'call [vt+0x458]（尾段发射站·新钉槽）')
pin(0x6F3DF768, 3, '8b7d08', 'mov edi,[ebp+8]（读回 arg1＝发射写回通道兑现）')
pin(0x6F3DF76B, 6, '81ffdd000000', 'cmp edi,0xdd（校验拒码·e0264 十七 join）')
pin(0x6F3DF771, 2, '750c', 'jne 返段')
pin(0x6F3DF773, 2, '8b06', 'mov eax,[esi]')
pin(0x6F3DF775, 2, '8bce', 'mov ecx,esi')
pin(0x6F3DF777, 6, 'ff902c040000', 'call [vt+0x42c]（0xdd 换 id 槽·新钉）')
pin(0x6F3DF77D, 2, '8bf8', 'mov edi,eax')
pin(0x6F3DF77F, 2, '8bc7', 'mov eax,edi（返 edi＝写回 arg1 或换 id）')
pin(0x6F3DF789, 7, 'cccccccccccccc', '尾垫 cc×7 全垫（R523 S4 只钉前 3·本刀补全垫）')
pin(0x6F3DF790, 4, '558bec5d', '邻体 0x6f3df790 序言（thunk 形·extent 真界）')
want2 = [0x6F4A0F4F, 0x6F4A117F]
check(rel_callers(0x6F3DF6E0) == want2, f'FUN_6f3df6e0 caller 谱恰 2 站（实 {[hex(x) for x in rel_callers(0x6F3DF6E0)]}）')
check(0x6F4A0F4F < 0x6F4A12B0 and 0x6F4A117F < 0x6F4A12B0,
      '负证：两站 < FUN_6f4a12b0 extent 下界（R470 站 0x6f4a12bc join）＝宿主非 FUN_6f4a12b0（R520「∈…域」域窗措辞精确化）')
check(0x6F4A0F4F - 0x6F4A0EFC == 0x53 and 0x6F4A117F - 0x6F4A114B == 0x34,
      '交叉对：0x6f4a0f4f−R520 入闸站 0x6f4a0efc=0x53·0x6f4a117f−0x6f4a114b=0x34（前置邻体双调形域窗）')

say('== S4 对拍与互证（e0257 三步链 own-body 坐实＋e0310 业务义）==')
check([e8t(0x6F68EE00), e8t(0x6F68EE0B), e8t(0x6F68EE16)] == [0x6F17A710, 0x6F696560, 0x6F689D70],
      'e0257 三步链逐站恒等（哈希→查/建==0→建档 thiscall esi·R32 摘要 own-body 全符）')
pin(0x6F3FAC33, 4, '837e5400', 'FUN_6f3fac30 惰取槽门（与 FUN_6f3f6780 0x6f3f6783 同字节）')
pin(0x6F3FAC3C, 2, '33d2', 'FUN_6f3fac30 xor edx,edx（edx=0 死参第二例）')
pin(0x6F3FAC43, 3, '894654', 'FUN_6f3fac30 [esi+0x54]=eax 写站（与 FUN_6f3f6780 0x6f3f6793 同字节）')
check(rd(0x6F3FAC33, 4) == rd(0x6F3F6783, 4) and rd(0x6F3FAC43, 3) == rd(0x6F3F6793, 3),
      '惰建形字节恒等：FUN_6f3fac30 vs FUN_6f3f6780（cmp [esi+0x54],0＋[esi+0x54]=eax 写站）＝同构惰建双例')
check(disasm_count(0x6F3FAC30, 0x6F3FAC5B) == 18, f'FUN_6f3fac30 条数 18·extent [0x6f3fac30,0x6f3fac5b) 43B 勘定（实 {disasm_count(0x6F3FAC30, 0x6F3FAC5B)}）')
pin(0x6F3FAC5B, 5, 'cccccccccc', 'FUN_6f3fac30 尾垫 cc×5（尾桩 cc 数不定·紧贴下体序言）')
pin(0x6F3FAC60, 3, '558bec', '邻体 0x6f3fac60 序言（extent 真界）')

say('')
say(f'SUMMARY PASS={PASS} FAIL={FAIL} TOTAL={PASS+FAIL}')
say('CMDBAR-GATE3-R524 零桥 capstone 探针（R523 沿留①② own-body 全转录＋0x6f68ee20 首录壳）')
if WRITE:
    os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
    open(SUMMARY_PATH, 'wb').write(('\n'.join(LINES) + '\n').encode('utf-8'))
    print(f'WRITE sha256={hashlib.sha256(open(SUMMARY_PATH, "rb").read()).hexdigest()}')
elif CHECK:
    same = ('\n'.join(LINES) + '\n').encode('utf-8') == open(SUMMARY_PATH, 'rb').read()
    print(f'CHECK same={same}')
    sys.exit(0 if same else 1)
