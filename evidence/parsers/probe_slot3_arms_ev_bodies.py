#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
SLOT3-ARMS-EV CTargetMode slot3 十臂体级＋能力链宿主类写方探针（battle 台账 R394·纯取证零码）—
零桥 capstone 递归下降＋真字节直读 Game.dll（无 REA job〔桥冷〕；--write 双跑同哈希）。

消费面＝battle 台账 R393 沿留移交 ①（slot3 十臂体级；0x6f3a0250／0x6f3a6af0 e0333/e0340 在档只 join）
      ＋②（[arg0+0x1dc] 链宿主类与写方；E-0310／E-0250:895 join＋字节级补钉）：
  0x50064→0x6f3a5530   0x50065→0x6f3a1920   0x30064→0x6f39f3e0   0x30065→0x6f3a1aa0
  0x40060064→0x6f3a1f30   0x40060066→0x6f3a20a0
  0x1a0065→0x6f3a0fd0（两级跳表）   0x1a0066→0x6f3a5e40   0x1a0067→0x6f3a1620   0x10064→0x6f3a4af0（两级跳表）
PINS＝(VA, 字节数, 期望 hex, 标签) 机械导出自 Game.dll 真字节（生成器核对每段首尾落在指令边界）；
CALLS＝E8 rel32 机械解全站；INDIRECT＝call [reg+disp] 槽位表；TABLES＝两级跳表（dword 表＋255 项字节索引表）；
RDIS＝递归下降覆盖核（码域连续覆盖＝体界）；CENSUS＝全 .text E8/E9＋全镜像 imm32；
GHIDRA＝库内 raw ev58-c-edge-c-face-hosts 第 24 项伪码 token 互证；CHAIN＝能力链原语钉＋调用站＋单位带写形候选普查。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台。
"""

import sys
import os
import io
import json
import struct
import hashlib

import capstone
from capstone import x86_const

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')

GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
EXPECTED_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'slot3-arms-ev-bodies-20261215.txt')
RAW58_SHA = 'bfc3ce44b77c78758eefde211c9c987fce13af7caf365e85ec801a771368e4ba'
GHIDRA_TOKENS = [
    'puVar2 = *(undefined4 **)(*(int *)(param_1 + 0xc) + 0x238)',
    'puVar2[1] = puVar2[1] + 1',
    'iVar4 = FUN_6f037350(uVar3)',
    '*(int *)(iVar4 + 0xc) == 0x2b61676c',
    '(puVar2[0x17] & 0x100) == 0',
    'uVar5 = FUN_6f3a62a0(puVar2,*(undefined4 *)(param_1 + 0x10),0)',
    'uVar5 = 1',
]

PASS = 0
FAIL = 0
LINES = []


def say(msg):
    LINES.append(msg)
    print(msg)


def check(cond, msg):
    global PASS, FAIL
    if cond:
        PASS += 1
        say(f'[PASS] {msg}')
    else:
        FAIL += 1
        say(f'[FAIL] {msg}')


def section(title):
    say(f'## {title}')


def load_pe(path):
    data = open(path, 'rb').read()
    pe_off = struct.unpack_from('<I', data, 0x3c)[0]
    nsec = struct.unpack_from('<H', data, pe_off + 6)[0]
    opt_sz = struct.unpack_from('<H', data, pe_off + 20)[0]
    img_base = struct.unpack_from('<I', data, pe_off + 24 + 28)[0]
    sec_off = pe_off + 24 + opt_sz
    secs = []
    for i in range(nsec):
        o = sec_off + i * 40
        name = data[o:o + 8].rstrip(b'\x00').decode('ascii', 'replace')
        vsz, rva, rsz, raw = struct.unpack_from('<IIII', data, o + 8)
        secs.append((name, img_base + rva, vsz, raw, rsz))
    return data, secs


DATA, SECS = load_pe(GAME_DLL)
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = True


def va2off(va):
    for name, sva, vsz, raw, rsz in SECS:
        if sva <= va < sva + max(vsz, rsz):
            return raw + (va - sva)
    return None


def b(va, n):
    o = va2off(va)
    return DATA[o:o + n] if o is not None else b''


def u32(va):
    return struct.unpack('<I', b(va, 4))[0]


def call_target(site):
    """站 VA 处 E8/E9 rel32 机械解目标。"""
    rel = struct.unpack('<i', b(site + 1, 4))[0]
    return site + 5 + rel


def sec_by_name(name):
    for s in SECS:
        if s[0] == name:
            return s
    return None


def census_op(target, op):
    """全 .text（整节 raw 字节）指定操作码 E8 或 E9 的 rel32 直达站普查。"""
    name, sva, vsz, raw, rsz = sec_by_name('.text')
    tb = DATA[raw:raw + rsz]
    hits = []
    for i in range(len(tb) - 5):
        if tb[i] == op:
            rel = struct.unpack_from('<i', tb, i + 1)[0]
            if sva + i + 5 + rel == target:
                hits.append(sva + i)
    return hits


def census_e8e9(target):
    return sorted(census_op(target, 0xE8) + census_op(target, 0xE9))


def census_imm32(value):
    """全镜像各节 4 字节 LE 字面普查（返回 [(节名, VA)]）。"""
    needle = struct.pack('<I', value)
    hits = []
    for name, sva, vsz, raw, rsz in SECS:
        blob = DATA[raw:raw + rsz]
        pos = 0
        while True:
            i = blob.find(needle, pos)
            if i < 0:
                break
            hits.append((name, sva + i))
            pos = i + 1
    return hits


def rdis_cover(start, end):
    """递归下降：jcc 双路、jmp 直达、两级跳表按 TABLES2 解；call 只记不跟。返回 {va: insn}。"""
    ins = {}
    work = [start]
    seen = {start}
    while work:
        va = work.pop()
        while True:
            if va in ins or not (start <= va < end):
                break
            dec = list(MD.disasm(b(va, min(16, end - va)), va))
            if not dec:
                break
            i = dec[0]
            ins[va] = i
            nxt = va + i.size
            m = i.mnemonic
            if m == 'jmp':
                op = i.operands[0]
                if op.type == x86_const.X86_OP_IMM:
                    t = op.imm
                    if t not in seen:
                        seen.add(t)
                        work.append(t)
                elif op.type == x86_const.X86_OP_MEM and va in TABLES2:
                    dw, bt, n = TABLES2[va]
                    for k in range(n):
                        t = u32(dw + 4 * b(bt + k, 1)[0])
                        if t not in seen and start <= t < end:
                            seen.add(t)
                            work.append(t)
                break
            if m.startswith('j'):
                op = i.operands[0]
                if op.type == x86_const.X86_OP_IMM:
                    t = op.imm
                    if t not in seen and start <= t < end:
                        seen.add(t)
                        work.append(t)
                va = nxt
                continue
            if m in ('ret', 'retf', 'hlt', 'int3', 'ud2'):
                break
            va = nxt
    return ins


def rng_text(idxs, base=0):
    """索引列表→区间文本（加 base 偏移显示）。"""
    rngs = []
    for k in idxs:
        if rngs and k == rngs[-1][1] + 1:
            rngs[-1][1] = k
        else:
            rngs.append([k, k])
    return '[' + ','.join(f'{a + base:#x}' if a == z else f'{a + base:#x}..{z + base:#x}' for a, z in rngs) + ']'


def cc_entry(site):
    """体界＝向前回溯到首个 int3 之后的字节（CC 界函数起点·先例口径；代码内 0xCC 字节会给出伪起点）。"""
    name, sva, vsz, raw, rsz = sec_by_name('.text')
    o = va2off(site) - raw
    tb = DATA[raw:raw + rsz]
    j = o
    while j >= 0 and tb[j - 1] != 0xCC:
        j -= 1
    return sva + j


def sweep_aligned(site):
    """从 CC 界起点线性扫是否恰好落在 site（跳表区会失步→False）。"""
    ent = cc_entry(site)
    o = va2off(ent)
    for ins in MD.disasm(DATA[o:o + (site - ent) + 16], ent):
        if ins.address == site:
            return True
        if ins.address > site:
            return False
    return False


def band_scan(lo, hi, disp):
    """带内 disp32/imm32==disp 的内存/立即操作数站（回溯 1..9 字节解码·先例 fieldscan 口径）。"""
    SSE_STORES = ('movq', 'movss', 'movsd', 'movlps', 'movhps', 'movlpd', 'movhpd', 'movups', 'movaps',
                  'movupd', 'movapd', 'movdqu', 'movdqa')
    name, sva, vsz, raw, rsz = sec_by_name('.text')
    tb = DATA[raw:raw + rsz]
    pat = struct.pack('<I', disp)
    out = {}
    i = lo - sva
    end = hi - sva
    while True:
        k = tb.find(pat, i, end)
        if k < 0:
            break
        i = k + 1
        va_end = sva + k + 4
        for back in range(1, 10):
            st = k - back
            if st < 0:
                continue
            dec = list(MD.disasm(tb[st:k + 16], sva + st, 1))
            if not dec:
                continue
            ins = dec[0]
            if ins.address + ins.size < va_end or ins.address > sva + k or ins.address in out:
                continue
            acc = None
            for o in ins.operands:
                if o.type == x86_const.X86_OP_MEM and o.mem.disp == disp and o.mem.base not in (
                        x86_const.X86_REG_EBP, x86_const.X86_REG_ESP):
                    a = o.access
                    acc = 'RW' if (a & 3) == 3 else ('W' if a & 2 else ('R' if a & 1 else 'W?'))
                    if ins.mnemonic == 'lea':
                        acc = 'LEA'
                    elif ins.mnemonic == 'call':
                        acc = 'CALLI'
                    elif o is ins.operands[0] and ins.mnemonic in SSE_STORES:
                        acc = 'W?'  # capstone 对 SSE 存储的内存操作数访问位不可靠→按写形候选登记
                    break
                if o.type == x86_const.X86_OP_IMM and o.imm == disp:
                    acc = 'IMM'
                    break
            if acc is not None:
                out[ins.address] = (acc, f'{ins.mnemonic} {ins.op_str}', sweep_aligned(ins.address))
    return [(a,) + out[a] for a in sorted(out)]


# 十臂：入口, R393 外延终（CC 处）, 码域终（末 ret 后首间隙）, 事件码, 简名, 码域内指令数
BODIES = [
    (0x6f3a0fd0, 0x6f3a161f, 0x6f3a150d, 0x1a0065, '0x1a0065', 419),
    (0x6f3a1620, 0x6f3a191c, 0x6f3a191c, 0x1a0067, '0x1a0067', 253),
    (0x6f3a1920, 0x6f3a1a18, 0x6f3a19fe, 0x50065, '0x50065', 80),
    (0x6f3a1aa0, 0x6f3a1c08, 0x6f3a1c08, 0x30065, '0x30065', 133),
    (0x6f3a1f30, 0x6f3a2095, 0x6f3a2095, 0x40060064, '0x40060064', 122),
    (0x6f3a20a0, 0x6f3a2157, 0x6f3a2157, 0x40060066, '0x40060066', 64),
    (0x6f3a4af0, 0x6f3a4f97, 0x6f3a4e88, 0x10064, '0x10064', 299),
    (0x6f3a5530, 0x6f3a5674, 0x6f3a55ef, 0x50064, '0x50064', 68),
    (0x6f3a5e40, 0x6f3a6297, 0x6f3a6297, 0x1a0066, '0x1a0066', 367),
    (0x6f39f3e0, 0x6f39f4d5, 0x6f39f4d5, 0x30064, '0x30064', 87),
]

# 两级跳表：站 → (dword 表基, 字节索引表基, 字节表项数)
TABLES2 = {
    0x6f3a119e: (0x6f3a1510, 0x6f3a1520, 255),
    0x6f3a4c22: (0x6f3a4e88, 0x6f3a4e98, 255),
}

# R393 分发体 slot3=0x6f3a09b0 尾跳站 → 本刀十臂入口（对合 R393 探针 ARMS 表）
DISPATCH = [
    (0x1a0065, 0x6f3a0a3b, 0x6f3a0fd0),
    (0x1a0067, 0x6f3a0a56, 0x6f3a1620),
    (0x50065, 0x6f3a0a06, 0x6f3a1920),
    (0x30065, 0x6f3a09f3, 0x6f3a1aa0),
    (0x40060064, 0x6f3a0a5f, 0x6f3a1f30),
    (0x40060066, 0x6f3a0a78, 0x6f3a20a0),
    (0x10064, 0x6f3a09ea, 0x6f3a4af0),
    (0x50064, 0x6f3a0a0f, 0x6f3a5530),
    (0x1a0066, 0x6f3a0a4d, 0x6f3a5e40),
    (0x30064, 0x6f3a09e1, 0x6f39f3e0),
]

PINS = [
    (1866076112, 23, '558bec6aff68b8068e6f64a1000000005083ec54535657', '序言＋SEH 帧（scope 表 0x6f8e06b8）'),
    (1866076152, 58, '8bf933d28d4a01e89ce3faff8bd8a13842be6f8bc88945e00fb7502852e81623e2ff8b40348bc88945e4e8b915edff8945ec85c00f8497040000', 'edi=this（模式）; ebx=CGameUI（FUN_6f34f3a0(1)·WSIM-EV19 join）; CGameState; 本机玩家→[player+0x34] 选集容器→[ebp-0x1c]; FUN_6f2725e0 选集元→[ebp-0x14]; test'),
    (1866076210, 41, '8b7508837e280475208bcbe80e5efbffb8010000008b4df464890d00000000595f5e5b8be55dc20400', 'esi=evt; [evt+0x28]==4 支＝FUN_6f356e50(CGameUI) UI 刷新→返 1'),
    (1866076251, 20, '8bcfe8fe84ffff837e28018945f00f855a040000', '[ebp-0x10]=FUN_6f399560(this)（模式上下文 getter·R393③）; [evt+0x28]!=1→返 0'),
    (1866076271, 21, 'ff76388d4de8e826cae5ff8b75e8c745fc00000000', 'push [evt+0x38]（光标信息域3 handle·e0335:152）; lea ecx,[ebp-0x18]; call FUN_6f1fdaa0（handle→对象）; 空门'),
    (1866076292, 23, '85f60f84530400008bcee87d67c9ff85c00f8444040000', 'FUN_6f037810 活性门（E-0309 IsLiveAgile join）'),
    (1866076315, 31, '8b4508ff77108b8bc8030000ff770cf30f7e401c8b4024660fd645b88945c0', '光标信息域4/5/6 拷贝 movq [evt+0x1c]→[ebp-0x48]＋[evt+0x24]→[ebp-0x40]; 实参 [mode+0x10]/[mode+0xc]; ecx=[CGameUI+0x3c8] 命令栏'),
    (1866076346, 28, 'e89178ffff8b4de48945d8e84615edff33c98bf0e81d66cbff8945dc', 'call FUN_6f398950（按钮记录→[ebp-0x28]·e0310:218 FindButton）; FUN_6f272610 选集计数→esi; FUN_6f0576f0(0)→[ebp-0x24]'),
    (1866076374, 56, '8b4714c1e81983e0018945d483fe0176278b4dec6a01e86fd92c0085c075198bcfc7450801000000e8cddc010085c0740eba01000000eb09', '[mode+0x14] bit25→[ebp-0x2c]; 可视锁门一：计数>1 ∧ FUN_6f66ea60(选集元,1)==0→[ebp+8]=1'),
    (1866076430, 9, 'c745080000000033d2', '可视锁门二：[ebp+8]≠0 ∧ FUN_6f3bedd0(this)!=0→edx=1（否则 edx=0）'),
    (1866076439, 32, '8b45d885c074088b88b8050000eb05b9010000008b471433f6c1e80af7d023c1', 'ecx=按钮记录?[rec+0x5b8]:1; cond=(~([mode+0x14]>>10))&ecx&1'),
    (1866076471, 43, 'b90100000083e0013975dc0f45f1837dd400740383ce02837d0800740383ce0885d2740383ce1085c0750b', '旗位组装 bit0=q(0)≠0 / bit1=bit25 / bit3=[ebp+8]≠0 / bit4=edx≠0'),
    (1866076514, 14, '8bcfe8a71affff85c0740383ce04', 'cond==0 时 FUN_6f392c10(this)!=0→bit2'),
    (1866076528, 22, '8b47148d4da0ff75e825ff030000894508e88a432e00', 'kind=([mode+0x14]&0x3ff)→[ebp+8]; push [ebp-0x18]; lea ecx,[ebp-0x60]; call FUN_6f685510（光标信息快照 0x18B）'),
    (1866076550, 31, '8b450883c0fe3dfe0000000f871b0300000fb68020153a6fff248510153a6f', '两级跳表分派：add eax,-2; cmp eax,0xfe; ja→缺省; movzx [eax+0x6f3a1520]; jmp [eax*4+0x6f3a1510]'),
    (1866076581, 40, 'e8968bfbff8b45e00fb748288bc683e004508d45a050ff75f051ff77108b4de4e816dd01008945d8', 'case1（kind 4/6）头：FUN_6f359d40 计数+1; call FUN_6f3beee0（定位族薄壳·e0250:1687）→[ebp-0x28]; FUN_6f358930 计数−1'),
    (1866076621, 12, 'e85e77fbff8b45d885c0756d', '结果≠0→0x6f3a1246'),
    (1866076633, 45, 'f30f1045bc8d45a056ff77148bcf5083ec08f30f11442404f30f1045b8f30f110424ff75f0ff7710e8ead40000', '结果 0 支：call FUN_6f3ae6f0（分派族第五模板→FUN_6f6a0180）'),
    (1866076678, 24, '8b75dc8d45b85650ff75e88b55ec8b4f10e884a6feff85f6', '公共尾：esi=q(0); lea eax,[ebp-0x48]; push esi; push eax; push [ebp-0x18]; edx=选集元; ecx=[mode+0x10]; call FUN_6f38b8a0（目标可见∧可行走判定·e0134:100）; test esi'),
    (1866076702, 20, '75128bcbe8295cfbff8d7e018b75e8e9af020000', 'FUN_6f38b8a0==0 支：FUN_6f356e50(CGameUI) 刷新; edi=esi+1=1'),
    (1866076722, 20, '8bcfe8478dffff8b75e8bf01000000e99b020000', 'FUN_6f38b8a0≠0 支：call FUN_6f399f80(this)（[mode+0x34]=1 激活置位）; edi=1'),
    (1866076742, 13, '837d080474073ddd0000007426', '结果≠0：kind==4→错误显示；==0xdd→转 case0（六栈参形重试）'),
    (1866076755, 38, '8b45ec6a008b4830e8e07b2c00508b45d88bcb50e8a4e9faff8b75e8bf01000000e968020000', '错误显示：FUN_6f668e40([选集元+0x30]) 种族; call FUN_6f34fc10(CGameUI, 结果, 种族, 0); edi=1'),
    (1866076793, 69, 'e8c28afbff8b45e0f30f1045bc8b4de4f30f1145d40fb750288bc6f30f1045b883e004508d45d4f30f1145d0508d45d050ff75f052ff7710e89adb01008945d8e87276fbff', 'case0（kind 2）头：FUN_6f359d40; call FUN_6f3bee50（定位族薄壳）; FUN_6f358930'),
    (1866076862, 17, '837dd800756d837d08028bcff30f1045bc', '结果≠0→0x6f3a1331 错误显示; kind==2 判别'),
    (1866076879, 51, '56ff7714752d83ec08f30f11442404f30f1045b8f30f110424ff75f0ff7710e84dd200008b75dc8d45b856506a00e90fffffff', 'kind==2 支：call FUN_6f3ae540（分派族→FUN_6f69fcd0）; jmp 公共尾 0x6f3a1211'),
    (1866076930, 47, '6a0083ec08f30f11442404f30f1045b8f30f110424ff75f0ff7710e8ced300008b75dc8d45b856506a00e9e0feffff', 'kind==6 支：call FUN_6f3ae6f0; jmp 公共尾 0x6f3a1211'),
    (1866076977, 37, '8b45ec6a008b4830e8027b2c0050ff75d88bcbe8c7e8faff8b75e8bf01000000e98b010000', '错误显示支（FUN_6f34fc10）; edi=1'),
    (1866077014, 10, '8bcfe87382ffff894508', 'case2（kind 0x100）头：[ebp+8]=FUN_6f3995d0(this)（第二句柄对上下文·e0335:100）'),
    (1866077024, 51, 'e8db89fbff8b45e00fb748288bc683e00450ff75088945cc8d45a050ff75f051ff77108b4de4e885db01008945d8e89d75fbff', 'FUN_6f359d40; call FUN_6f3bef10（定位族薄壳）; FUN_6f358930'),
    (1866077075, 20, '8b45d885c00f84d500000083f8570f84ab000000', '结果==0→0x6f3a1473; ==0x57→0x6f3a1452 特判'),
    (1866077095, 75, 'e89489fbffff75cc8b45e08d4dc8ff7508f30f1045bc510fb740288d4dc451ff75f08b4de450ff7710f30f1145c8f30f1045b8f30f1145c4e89cda01008945d8e84475fbff837dd800753b', '其余非零：二次定位 call FUN_6f3bee80（定位族第五薄壳）; FUN_6f358930'),
    (1866077170, 59, 'f30f1045bc8bcf56ff7714ff75086a0083ec08f30f11442404f30f1045b8f30f110424ff75f0ff7710e860d300008b75e8bf01000000e9b4000000', '二次结果 0 支：call FUN_6f3ae780（分派族）; jmp 公共尾'),
    (1866077229, 37, '8b45ec6a008b4830e8067a2c0050ff75d88bcbe8cbe7faff8b75e8bf01000000e98f000000', '二次结果≠0：错误显示; edi=1'),
    (1866077266, 33, '8b45ec6a008b4830e8e1792c00506a578bcbe8a7e7faff8b75e8bf01000000eb6e', '0x57 特判：call FUN_6f34fc10(CGameUI, 0x57, 种族, 0); edi=1'),
    (1866077299, 63, 'f30f1045bc8d45a056ff77148bcfff75085083ec08f30f11442404f30f1045b8f30f110424ff75f0ff7710e8ddd200008b75dc8d45b856506a00e95ffdffff', '首结果 0 支：call FUN_6f3ae780; jmp 公共尾'),
    (1866077362, 23, '8b4de8c745fcffffffff85c97409ff490475048b01ff10', '缺省支：释放 [ebp-0x18]; xor eax,eax'),
    (1866077385, 22, '33c08b4df464890d00000000595f5e5b8be55dc20400', '返 0 段：SEH 尾; ret 4'),
    (1866077407, 46, '33ffc745fcffffffff85f6740bff4e0475068b168bceff128bc78b4df464890d00000000595f5e5b8be55dc20400', '出口1：xor edi,edi（光标信息门未过）/ mov [ebp-4],-1 / 释放 esi; eax=edi; ret 4'),
    (1866077453, 3, '8d4900', '码域后对齐垫 lea ecx,[ecx]'),
    (1866077456, 16, '79123a6fa5113a6f56133a6fb2143a6f', '两级跳表 dword 表 4 项'),
    (1866077472, 255, '000301030103030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030302', '两级跳表字节索引表 255 项'),
    (1866077727, 1, 'cc', '体界 0x6f3a161f CC×1'),
    (1866077728, 20, '558bec6aff68f0068e6f64a1000000005083ec3c', '序言＋SEH 帧（scope 表 0x6f8e06f0）'),
    (1866077768, 34, '8bd98b353842be6f33d28975e40fb746288d4a018945f0e83cddfaff8bb8bc030000', 'ebx=this; CGameState→[ebp-0x1c]; 本机槽→[ebp-0x10]; wf=[FUN_6f34f3a0(1)+0x3bc]'),
    (1866077802, 30, '33c03986c00300008b75080f95c06683c8060fb7c0837e34008945e87558', '[ebp-0x18]=6|([CGameState+0x3c0]!=0); esi=evt; [evt+0x34]!=0→主体'),
    (1866077832, 18, '8bcbe801e2feff83bfc0010000008bcf7428', '[evt+0x34]==0 支：FUN_6f38f890(this)（释放 [mode+0x30]·R393）; [wf+0x1c0]!=0 支'),
    (1866077865, 25, 'b8010000008b4df464890d00000000595f5e5b8be55dc20400', '返 1 段（SEH 尾）'),
    (1866077850, 15, 'e8a1abfcffc787c401000001000000', 'FUN_6f36c240(wf) 清滚动着色; [wf+0x1c4]=1'),
    (1866077890, 30, 'e8f980fcffb8010000008b4df464890d00000000595f5e5b8be55dc20400', '[wf+0x1c0]==0 支：FUN_6f3697c0(wf); 返 1'),
    (1866077920, 33, '8b0d3842be6f0fb7412850e8401ce2ffff76308d4dec8b40348945dce89fc3e5ff', '本机玩家; [player+0x34]→[ebp-0x24]; push [evt+0x30]; lea ecx,[ebp-0x14]; call FUN_6f1fdaa0'),
    (1866077953, 18, '8b75ecc745fc0000000085f60f84db010000', 'esi=[ebp-0x14]; mov [ebp-4],0; test esi,esi; je 出口'),
    (1866077971, 56, '8b56108b4e0ce8325cc9ff85c00f84c801000033c981780c6c67612b0f94c133d285c90f45d085d20f84ad010000837a20000f85a3010000', "解引用 FUN_6f037350＋'lga+' 门＋[+0x20]==0 活性门"),
    (1866078027, 12, '8d45d0508d4e30e8c99fc9ff', 'lea eax,[ebp-0x30]; push eax; lea ecx,[esi+0x30]; call FUN_6f03b720（位置供给）'),
    (1866078039, 13, '8b4508837834000f8473010000', 'cmp [evt+0x34],0; je 0x6f3a18d7（静态死支·入口已判非零）'),
    (1866078052, 26, 'ff70308d4d08e831c3e5ffff75088d4db8c645fc01e8923d2e00', 'push [evt+0x30]; lea ecx,[ebp+8]; call FUN_6f1fdaa0; push [ebp+8]; lea ecx,[ebp-0x48]; call FUN_6f685510（光标信息快照）'),
    (1866078078, 41, '8b43148bcf6a006a0083e0046a008945e0e87c80fcff8bcbe8f5e0feff8b4d088d45d450e849d3fcff', '[ebp-0x20]=[mode+0x14]&4; FUN_6f369810(wf,0,0,0); FUN_6f38f890(this); ecx=[ebp+8]; lea eax,[ebp-0x2c]; push; call FUN_6f36eaf0（位置/4）'),
    (1866078119, 17, '8b4508b9000400008b75f0668548487623', 'eax=evt; ecx=0x400; esi=本机槽'),
    (1866078136, 35, '8b45e88b4de46a000fb7c0506a008d45d45056e8e0e4e1ffc745e80000000085c07407', 'test word [o2+0x48],0x400; jbe(≡je)→[ebp-0x18]=1; 否则 call FUN_6f1bfcb0(CGameState, 本机槽, &[ebp-0x2c], 0, 6|fl, 0); eax==0→[ebp-0x18]=0；否则 1（o2＝FUN_6f1fdaa0 解析对象）'),
    (1866078171, 17, 'c745e801000000837de0000f84c0000000', '[ebp-0x18]=1; cmp [ebp-0x20],0; je→光标 (4,0,0) 支'),
    (1866078188, 29, 'e84f85fbff8d45b88bcb50e8647dffff8b4ddc5056ff7310e8474bedff', 'FUN_6f359d40; FUN_6f399560(this,&快照); FUN_6f276350([ebp-0x24], [mode+0x10], 本机槽, ctx)'),
    (1866078217, 31, '8bf0e82071fbff85f674146a016a006a048bcfe80fbafcff33ffe996000000', 'FUN_6f358930; 结果==0→继续; 否则 FUN_6f36d230(wf,4,0,1); xor edi,edi; jmp 出口（返 0）'),
    (1866078248, 20, '837de800744e8b45080fb74048a9000400007740', 'cmp [ebp-0x18],0; je→光标 (5,0,0) 支; test word [o2+0x48],0x400; ja(≡jne)→光标 (5,0,0) 支'),
    (1866078268, 45, 'ff75f08b5de48bcb0fb6f056e8e3b6e2ff56ff75f08bcb8945dce88537e2ff56ff75f08bcb8945e0e87737e2ff', '三谓词：w=低字节 [o2+0x48]; FUN_6f1ccf30(CGameState, w, 本机槽)→[ebp-0x24]; FUN_6f1c4fe0 ×2 同实参→[ebp-0x20]/eax'),
    (1866078313, 19, '8b4d08f7d8ba000100001bc040668551487608', 'neg/sbb/inc（第三谓词==0→1）; test word [o2+0x48],0x100; jbe(≡je)→光标选择'),
    (1866078332, 8, '6a006a006a05eb2e', '光标 (5,0,0) 支'),
    (1866078340, 28, '837ddc0074086a006a006a07eb20837de00074086a006a006a05eb12', '光标选择：[ebp-0x24]≠0→(7,0,0); [ebp-0x20]≠0→(5,0,0)'),
    (1866078368, 12, '85c074156a006a006a06eb06', '光标选择：第三谓词==0→(6,0,0); 否则不切光标'),
    (1866078380, 13, '6a006a006a048bcfe877b9fcff', '光标 (4,0,0) 支'),
    (1866078393, 25, 'bf010000008b4d08c645fc0085c97409ff490475048b01ff10', 'edi=1; 释放 [ebp+8]'),
    (1866078423, 23, '8bcbe8b2dffeff6a016a006a048bcfe845b9fcff8b75ec', '[evt+0x34]==0 子支（静态死支·入口已判非零）：FUN_6f38f890(this); FUN_6f36d230(wf,4,0,1)'),
    (1866078446, 24, '33ffc745fcffffffff85f6740bff4e0475068b168bceff12', '出口：xor edi,edi（门未过支）/ mov [ebp-4],-1 / 释放 esi'),
    (1866078470, 22, '8bc78b4df464890d00000000595f5e5b8be55dc20400', 'mov eax,edi; SEH 尾; ret 4'),
    (1866078496, 20, '558bec6aff6818078e6f64a10000000050535657', '序言＋SEH 帧（scope 表 0x6f8e0718）'),
    (1866078533, 5, '8bd98b7d08', 'mov ebx,ecx（this=模式）; mov edi,[ebp+8]（evt）'),
    (1866078538, 7, '8b470c85c07514', 'mov eax,[edi+0xc]; test eax,eax; jne（[evt+0xc] 空门）'),
    (1866078545, 20, '8b4df464890d00000000595f5e5b8be55dc20400', '空门返回段（eax=0·SEH 尾·ret 4）'),
    (1866078565, 12, '8b406c8d4d08ffb024010000', 'mov eax,[eax+0x6c]; lea ecx,[ebp+8]; push [eax+0x124]（句柄源＝[[[evt+0xc]+0x6c]+0x124]）'),
    (1866078577, 5, 'e81a7de1ff', 'call FUN_6f1b9690（句柄 id→对象解析·e0318:61/e0340:634 join）'),
    (1866078582, 14, '8b7508c745fc0000000085f67449', 'esi=[ebp+8]（解析结果）; mov [ebp-4],0; test esi,esi; je 空支'),
    (1866078596, 11, '8b56108b4e0ce8c159c9ff', 'mov edx,[esi+0x10]; mov ecx,[esi+0xc]; call FUN_6f037350（句柄对解引用）'),
    (1866078607, 27, '85c0743a33c981780c6c67612b0f94c133d285c90f45d085d27423', "test eax,eax; je 空支; 'lga+' 门（sete/cmovne）"),
    (1866078634, 15, '837a2000751df7465c000100007514', 'cmp [edx+0x20],0 活性门; test [esi+0x5c],0x100 旗门'),
    (1866078649, 13, '6a00ff77108bcb56e8da480000', 'push 0; push [edi+0x10]; mov ecx,ebx; push esi; call FUN_6f3a62a0（右键分派核·e0340:586）'),
    (1866078662, 7, '8b75088bf8eb05', 'esi=[ebp+8]; edi=eax; jmp 释放段'),
    (1866078669, 5, 'bf01000000', '空支 mov edi,1'),
    (1866078674, 7, 'c745fcffffffff', 'mov [ebp-4],-1（SEH 退出门）'),
    (1866078681, 15, '85f6740bff4e0475068b068bceff10', '释放段：test esi,esi; je; dec [esi+4]; jne; call [eax]（vt0 释放）'),
    (1866078696, 22, '8bc78b4df464890d00000000595f5e5b8be55dc20400', 'mov eax,edi; SEH 尾; ret 4'),
    (1866078718, 2, 'cccc', '体界 CC×2（码域终 0x6f3a19fe）'),
    (1866078720, 24, '568bf1e8f89af9ff6a048bcee88f040100b8010000005ec3', '紧邻 packed 小叶函数 0x6f3a1a00（push esi 形无序言·非本臂·R393 外延 248B 多计段）'),
    (1866078744, 1, 'cc', '外延终 0x6f3a1a18 CC'),
    (1866078880, 31, '558bec83ec0c538b5d08578bf98b430c89450885c075085f5b8be55dc20400', '序言; ebx=evt; edi=this; eax=[evt+0xc]→[ebp+8]; test eax,eax; jne'),
    (1866078911, 53, '33d2568d4a01e8d6d8faff8b0d3842be6f894df48b80c40300008bb0480100000fb7412850e84718e2ffff75088bce8b40348945f8', 'FUN_6f34f3a0(1); CGameState→[ebp-0xc]; esi=[[CGameUI+0x3c4]+0x148]; [player+0x34]→[ebp-8]; push [ebp+8]; mov ecx,esi'),
    (1866078964, 12, 'e88779ffff89450885c07841', 'call FUN_6f399480（按帧查索引）; test eax,eax; js→返 0'),
    (1866078976, 14, '8b4df8e8d80aedff8bf085f67433', 'ecx=[ebp-8]; call FUN_6f2725e0→esi（选集元）; test esi,esi; je→返 0'),
    (1866078990, 11, '8b47103b0578a6a46f7449', 'eax=[mode+0x10]; cmp eax,[0x6fa4a678]（=0xd0021）; je→掉落支'),
    (1866079001, 21, '6a016a016a006a00e8ca9b1900508bcee812d90c00', "非掉落支：push 1; push 1; push 0; push 0; call FUN_6f53b6f0（常量 'AInv'）; push eax; ecx=esi; call FUN_6f46f440"),
    (1866079022, 30, '85c0740f8b4d08518bc8e8b3a0190085c0750b5e5f33c05b8be55dc20400', 'test eax,eax; je→返 0; ecx=[ebp+8]; push ecx; ecx=eax; call FUN_6f53bbf0（AInv 取槽·e0309:54）; test; jne'),
    (1866079052, 22, '6a00ff73108bcf50e8474700005e5f5b8be55dc20400', 'push 0; push [ebx+0x10]; ecx=edi; push eax; call FUN_6f3a62a0（右键分派核）; ret 4'),
    (1866079041, 11, '5e5f33c05b8be55dc20400', '返 0 支'),
    (1866079074, 26, 'e8a998f9ff8b1d74a6a46f8bcf035d08e8e979ffff8bcf8945fc', '掉落支：FUN_6f33b410（点击音）; ebx=[0x6fa4a674]（=0xd0022）+索引; call FUN_6f399560; call FUN_6f3995d0'),
    (1866079100, 38, 'e84f7affff894508e8b781fbffff75088b45f4ff75fc0fb7482851538bcee891ec2d008945f8', 'FUN_6f359d40; push [ebp+8]; push [ebp-4]; 本机槽; push ebx（0xd0022+idx）; ecx=esi; call FUN_6f680830（Unit_CanIssueTgt·e0310:126）→[ebp-8]; FUN_6f358930'),
    (1866079138, 27, 'e8896dfbff837df80075316a066800020000ff75088bcfff75fc53', 'cmp [ebp-8],0; jne; push 6; push 0x200; push [ebp+8]; ecx=edi; push [ebp-4]; push ebx'),
    (1866079165, 21, 'e84ecc00008bcfe85769ffff8bc8e88052fbff5e5f', 'call FUN_6f3ae810（对局输入带·e0210:59）; FUN_6f398520→FUN_6f356e50 刷新; 返 1'),
    (1866079198, 23, '8b4e30e85a722c006a0050ff75f88bcfe82d69ffff8bc8', 'ecx=[esi+0x30]; call FUN_6f668e40（种族）; push 0; push eax; push [ebp-8]; ecx=edi; call FUN_6f398520; ecx=eax'),
    (1866079221, 19, 'e816e0faff5e5fb8010000005b8be55dc20400', 'call FUN_6f34fc10（错误提示）; 返 1'),
    (1866080048, 21, '558bec83ec105356578bf1e8e065ffff8b7d088bd8', '序言; esi=this; ebx=CGameUI（FUN_6f398520）; edi=evt; edx=[evt+0x10]'),
    (1866080069, 24, '8b571081fa130100007f7881fa120100007d0583ea027577', '键码分派 {0x112,0x113,2}'),
    (1866080093, 35, 'b902000000e88957cbff8945fc85c07515b912010000e87857cbff85c0750433ffeb0c', '[ebp-4]=q(2)（FUN_6f0576f0(2)）; 非零→edi=1; 否则 q(0x112)'),
    (1866080128, 39, '8b45fcbf0100000085c0750eb913010000e85a57cbff85c07405b80100000085ff751385c0750f', 'edi=q(2)≠0∨q(0x112)≠0; eax=edi∨q(0x113)≠0'),
    (1866080167, 15, '33c98bd750e8bf85fdff8b7d08eb1e', '键态 (0,0,0) 支：xor ecx,ecx; mov edx,edi; push eax; call FUN_6f37a570'),
    (1866080182, 18, 'b9010000008bd750e8ad85fdff8b7d08eb0c', '键态 (1,edi,eax) 支：mov ecx,1; mov edx,edi; push eax; call FUN_6f37a570; edi=evt'),
    (1866080200, 12, '81fa000200000f84a7000000', 'cmp edx,0x200; je→0x6f3a207b'),
    (1866080212, 15, '8b46103b0578a6a46f0f8483000000', 'eax=[mode+0x10]; cmp eax,[0x6fa4a678]（=0xd0021 掉落单）; je→0x6f3a2066'),
    (1866080227, 7, '8bcee87675ffff', 'call FUN_6f399560(esi)→[ebp-4]'),
    (1866080234, 35, '8b8bc40300008945fc8b894801000085c074698d4508508d45f8508d45f4508d45f050', 'ecx=[[CGameUI+0x3c4]+0x148]; test eax,eax; je; 四出参指针压栈'),
    (1866080269, 56, '83ec208bd4c7024c21956f8b4704c7026021956f8942048b47088942088b470c89420cf30f6f4710c7025065956ff30f7f4210e8dba6ffff', 'sub esp,0x20; evt[4..0x23] 副本; call FUN_6f39c720（子帧命中查找）'),
    (1866080325, 12, '85c0741d8b45083b45fc7515', 'test eax,eax; je; eax=[ebp+8]; cmp eax,[ebp-4]; jne'),
    (1866080337, 12, '6a006a01508bcee843420000', 'push 0; push 1; push eax; ecx=esi; call FUN_6f3a62a0（右键分派核）; ret 4'),
    (1866080358, 21, '8b8b1402000057e8ee42fdff5f5e5b8be55dc20400', 'mov ecx,[ebx+0x214]; push edi; call FUN_6f376360（e0262:164 join）; ret 4'),
    (1866080379, 26, '8bcbe8ce4dfbffe88993f9ff5f5eb8010000005b8be55dc20400', 'FUN_6f356e50(ebx) 刷新; FUN_6f33b410（点击音）; 返 1'),
    (1866080416, 11, '558bec568bf1e87564ffff', '序言; esi=this; call FUN_6f398520→CGameUI'),
    (1866080427, 23, '8b55088bc88b421083f8027f22742a85c00f858b000000', 'edx=evt; ecx=eax; eax=[evt+0x10]; 键码分派（>2: −0x112≤1 即 {0x112,0x113}; ==2; ==0）'),
    (1866080450, 9, '3946340f8482000000', '[evt+0x10]==0 支：cmp [mode+0x34],eax; je→返 1'),
    (1866080459, 15, 'e8804dfbffb8010000005e5dc20400', '[mode+0x34]!=0：FUN_6f356e50(ecx) 刷新; mov eax,1; ret 4'),
    (1866080474, 10, '05eefeffff83f8017769', 'add eax,-0x112; cmp eax,1; ja→返 1'),
    (1866080484, 17, '57b902000000e80156cbff8bf885ff7512', 'push edi; mov ecx,2; call FUN_6f0576f0→edi; test edi,edi; jne esi=1'),
    (1866080501, 18, 'b912010000e8f155cbff85c0750433f6eb09', 'mov ecx,0x112; call FUN_6f0576f0; test; jne esi=1; xor esi,esi; jmp'),
    (1866080519, 23, 'be0100000085ff750eb913010000e8d655cbff85c07405', 'mov esi,1; test edi,edi; jne; mov ecx,0x113; call FUN_6f0576f0; test eax,eax; je; mov eax,1'),
    (1866080542, 14, 'b8010000005f85f6751885c07514', 'pop edi; test esi,esi; jne; test eax,eax; jne'),
    (1866080556, 10, '33c98bd650e83a84fdff', '键态 (0,esi,eax) 支：xor ecx,ecx; mov edx,esi; push eax; call FUN_6f37a570'),
    (1866080576, 13, 'b9010000008bd650e82384fdff', '键态 (1,esi,eax) 支：mov ecx,1; mov edx,esi; push eax; call FUN_6f37a570'),
    (1866080589, 10, 'b8010000005e5dc20400', 'mov eax,1; pop esi; pop ebp; ret 4'),
    (1866091248, 25, '558bec83ec4453568b353842be6f33d2578bf98975ec8d4a01', '序言; esi=CGameState; edi=this; FUN_6f34f3a0(1)'),
    (1866091273, 38, 'e892a8faff0fb756288bd8528bce895df4e811e8e1ff8b70348bce8975f0e8b4daecff8945f8', 'ebx=CGameUI; 本机玩家; esi=[player+0x34]→[ebp-0x10]; eax=FUN_6f2725e0（选集元）→[ebp-8]'),
    (1866091311, 8, '85c00f8446030000', 'test eax,eax; je→返 0（空选集）'),
    (1866091319, 25, '8bcfe8224affff8945fc8b45088b481083f9010f85fb020000', '[ebp-4]=FUN_6f399560(edi); eax=evt; ecx=[evt+0x10]; cmp ecx,1; jne→0x6f3a4e4b'),
    (1866091344, 28, 'ff77108b4714ff770c8b8bc803000025ff0300008945dce8e43dffff', 'push [mode+0x10]; [ebp-0x24]=[mode+0x14]&0x3ff（kind）; push [mode+0xc]; ecx=[CGameUI+0x3c8]; call FUN_6f398950→ebx（按钮记录）'),
    (1866091372, 33, '8bce8bd8e89bdaecff33c98bf0e8722bcbff8945e88b4714c1e81983e0018945e0', 'esi=FUN_6f272610（选集计数）; [ebp-0x18]=FUN_6f0576f0(0)（q(0)）; [ebp-0x20]=[mode+0x14] bit25'),
    (1866091405, 41, '83fe0176208b4df86a01e8c49e2c0085c075128bcf8d7001e826a2010085c074068bd6eb0433f633d2', '可视锁门：计数>1 ∧ FUN_6f66ea60(选集元,1)==0→esi=1; ∧FUN_6f3bedd0(edi)!=0→edx=1'),
    (1866091446, 52, '85db74088b8bb8050000eb05b9010000008b471433dbc1e80af7d023c1b90100000083e001395de80f45d9837de000740383cb02', 'ecx=按钮记录?[rec+0x5b8]:1; cond=(~([mode+0x14]>>10))&ecx&1; 旗 bit0=q(0)≠0; bit1=bit25'),
    (1866091498, 32, '85f6740383cb0885d2740383cb1085c0750b8bcfe80de0feff85c0740383cb04', '旗 bit3=esi≠0; bit4=edx≠0; cond==0 时 FUN_6f392c10(edi)!=0→bit2'),
    (1866091530, 31, '8b45dc83c0fe3dfe0000000f87620200000fb680984e3a6fff2485884e3a6f', '两级跳表分派：add eax,-2; cmp eax,0xfe; ja→返 0; movzx [eax+0x6f3a4e98]; jmp [eax*4+0x6f3a4e88]'),
    (1866091561, 40, 'e81251fbff8b4dec83e304536a00ff75fc0fb741288b4df050ff7710e8b682fdff8bf0e8df3cfbff', 'case1（kind 4）头：FUN_6f359d40; call FUN_6f37cf00（定位族薄壳·e0250:1687）→esi'),
    (1866091601, 37, '8b45f86a008b4830e8e2412c008b4df45056e8a8affaff5f5eb8010000005b8be55dc20400', 'FUN_6f358930; 错误显示 FUN_6f34fc10(CGameUI, 结果, 种族, 0); 返 1'),
    (1866091638, 71, 'e8c550fbff8b75088d55e48b4dec528d55e0f30f1046180fb741288b4f10f30f1145e4f30f104614f30f1145e052ff75fc50518b4df0f6c3047407e87a18edffeb05e81314edff', 'case0（kind 2/6）头：FUN_6f359d40; 局部 {[evt+0x18]→[ebp-0x1c], [evt+0x14]→[ebp-0x20]}; test bl,4→FUN_6f2760d0 / FUN_6f276530'),
    (1866091709, 20, '894508e86b3cfbff837d08007574837ddc028bcf', 'FUN_6f358930; cmp [ebp+8],0; jne→错误显示'),
    (1866091729, 75, 'f30f10461853ff7714752083ec08f30f11442404f30f104614f30f110424ff75fcff7710e846980000eb206a0083ec08f30f11442404f30f104614f30f110424ff75fcff7710e844990000', '结果 0 支：kind==2→call FUN_6f3ae540; 否则（6）push 0 后 call FUN_6f3ae660'),
    (1866091804, 35, 'f30f1046148d45c8f30f1145c8f30f104618f30f1145ccc745d000000000e9cd000000', '12B 点 {[evt+0x14],[evt+0x18],0}→[ebp-0x38]; jmp 汇合尾 0x6f3a4e0c'),
    (1866091839, 39, '8b45f86a008b4830e8f4402c008b4df450ff7508e8b8aefaff5f5eb8010000005b8be55dc20400', '错误显示支：FUN_6f668e40([选集元+0x30]); call FUN_6f34fc10(CGameUI, 结果, 种族, 0); 返 1'),
    (1866091878, 72, 'e8d54ffbff8b45088b4decf30f1040180fb771288bcff30f1145d8f30f1040148bc383e004f30f1145d450e83a48ffff8b4df0508d45d8508d45d450ff75fc56ff7710e8d2a00100', 'case2（kind 0x100）头：FUN_6f359d40; push 旗&4; call FUN_6f3995d0(edi); call FUN_6f3bee80（定位族第五薄壳）→esi'),
    (1866091950, 26, '8bf0e87b3bfbff85f60f8594feffff53ff77148bcfe80848ffff', 'FUN_6f358930; test esi,esi; jne→错误显示'),
    (1866091976, 42, '8b5d088bcf505683ec08f30f104318f30f11442404f30f104314f30f110424ff75fcff7710e8de970000', '结果 0 支：call FUN_6f3995d0; call FUN_6f3ae5d0（分派族）'),
    (1866092018, 26, 'f30f1043148d45bcf30f1145bcf30f104318f30f1145c08975c4', '12B 点 {[evt+0x14],[evt+0x18],esi=0}→[ebp-0x44]'),
    (1866092044, 18, '8b5de88b55f88b4f1053506a00e8226bfeff', '汇合尾：call FUN_6f38b940(edi, [mode+0x10], 0, &pt, q(0))'),
    (1866092062, 24, '85db75148b4df4e82620fbff5f5e8d43015b8be55dc20400', 'q(0)==0 支：FUN_6f356e50(CGameUI) 刷新; 返 ebx+1=1'),
    (1866092086, 21, '8bcfe84351ffff5f5eb8010000005b8be55dc20400', 'q(0)!=0 支：call FUN_6f399f80(edi)（激活置位）; 返 1'),
    (1866092107, 50, '83f904752df30f10401883ec088bcbf30f11442404f30f104014f30f110424e8318cfaff5f5eb8010000005b8be55dc20400', '[evt+0x10]==4 支：ecx=CGameUI; {x=[evt+0x14],y=[evt+0x18]} 8B; call FUN_6f34daa0（PanCameraTo·e0333:104）; 返 1'),
    (1866092157, 11, '5f5e33c05b8be55dc20400', '返 0 支'),
    (1866092168, 16, '764c3a6f294c3a6f664d3a6f7d4e3a6f', '两级跳表 dword 表 4 项（紧随码域无垫）'),
    (1866092184, 255, '000301030003030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030302', '两级跳表字节索引表 255 项'),
    (1866092439, 1, 'cc', '外延终 0x6f3a4f97 CC'),
    (1866093872, 20, '558bec6aff68e8088e6f64a10000000050535657', '序言＋SEH 帧（scope 表 0x6f8e08e8）'),
    (1866093909, 5, '8bd98b7d08', 'mov ebx,ecx（this=模式）; mov edi,[ebp+8]（evt）'),
    (1866093914, 9, '8b770c8bb638020000', 'esi=[[evt+0xc]+0x238]（句柄源·与 0x50065 臂的 0x6c/0x124 查表形互异）; mov [ebp+8],esi'),
    (1866093926, 7, '85f67403ff4604', 'test esi,esi; je; inc [esi+4]（局部持有 +1）'),
    (1866093933, 11, 'c745fc0000000085f67446', 'mov [ebp-4],0; test esi,esi; je 空支'),
    (1866093944, 11, '8b56108b4e0ce8cd1dc9ff', 'mov edx,[esi+0x10]; mov ecx,[esi+0xc]; call FUN_6f037350'),
    (1866093955, 27, '85c0743733c981780c6c67612b0f94c133d285c90f45d085d27420', "test eax,eax; je 空支; 'lga+' 门"),
    (1866093982, 15, '837a2000751af7465c000100007511', 'cmp [edx+0x20],0 活性门; test [esi+0x5c],0x100 旗门'),
    (1866093997, 13, '6a00ff77108bcb56e8e60c0000', 'push 0; push [edi+0x10]; mov ecx,ebx; push esi; call FUN_6f3a62a0（右键分派核）'),
    (1866094010, 9, '8bf8eb05bf01000000', 'mov edi,eax; jmp 释放段'),
    (1866094014, 5, 'bf01000000', '空支 mov edi,1'),
    (1866094019, 7, 'c745fcffffffff', 'mov [ebp-4],-1'),
    (1866094026, 15, '85f6740bff4e0475068b068bceff10', '释放段：dec [esi+4]; jne; call [eax]（vt0）'),
    (1866094041, 22, '8bc78b4df464890d00000000595f5e5b8be55dc20400', 'mov eax,edi; SEH 尾; ret 4'),
    (1866094063, 1, 'cc', '体界 CC×1（码域终 0x6f3a55ef）'),
    (1866094064, 132, '568bf1e8085ff9ff83be6801000006751c33d28d4a01e8959dfaff85c074178bc8e83a18fbffb8010000005ec36a018bcee87ac80000b8010000005ec3cccccc568bf18b866801000083f801741d83c0fe83f8037727e8b55ef9ff6a018bcee82ccb0000b8010000005ec3e8a05ef9ff8b8e700100006a00e8a3c40000b8010000005ec3', '紧邻 packed 小体群 [0x6f3a55f0,0x6f3a5674)（push esi 形无序言·非本臂·R393 外延 324B 多计段）'),
    (1866094196, 1, 'cc', '外延终 0x6f3a5674 CC'),
    (1866096192, 45, '558bec6aff6830098e6f64a1000000005083ec3c535657a174a7b66f33c5508d45f464a3000000008bf9897dd4', '序言＋SEH 帧（scope 表 0x6f8e0930）; edi=this→[ebp-0x2c]'),
    (1866096237, 36, 'a13842be6f33d28945e48d4a01e82195faff8b75088b98bc030000837e3400895dd07530', 'CGameState→[ebp-0x1c]; wf=[FUN_6f34f3a0(1)+0x3bc]→[ebp-0x30]; esi=evt; [evt+0x34]!=0→主体'),
    (1866096273, 18, '8bcfe8f899feff83bbc0010000008bcb7414', '[evt+0x34]==0 支：FUN_6f38f890(this); [wf+0x1c0]!=0 支'),
    (1866096291, 30, 'e89863fcffc783c401000001000000e9c7030000e80439fcffe9bd030000', 'FUN_6f36c240(wf); [wf+0x1c4]=1; jmp 出口 / FUN_6f3697c0(wf); jmp 出口'),
    (1866096321, 42, '8b0d3842be6f0fb7412850e85fd4e1ff837e34008b40348945dc8b45e40fb740288945e80f847f030000', '本机玩家; [player+0x34]→[ebp-0x24]; 本机槽→[ebp-0x18]; cmp [esi+0x34],0; je→0x6f3a626a（入口已判非零＝静态死支）'),
    (1866096363, 44, 'ff76308d4d08e89a37e1ffff76308d4df0c745fc00000000e818f8e2ffff76308d4decc645fc01e8298decff', '[evt+0x30] 三路解析：h=FUN_6f1b9690→[ebp+8]; unit=FUN_6f1d5720→[ebp-0x10]; hold=FUN_6f26ec40→[ebp-0x14]'),
    (1866096407, 39, '8b47148b75f083e004c645fc028945d885f60f84fa0200008bcee8da18c9ff85c00f84eb020000', '[ebp-0x28]=[mode+0x14]&4; esi=[ebp-0x10]; test; je→早退清理; call FUN_6f037810 活性门; je→早退清理'),
    (1866096446, 13, '6a006a006a008bcbe8c538fcff', 'push 0; push 0; push 0; ecx=ebx(wf); call FUN_6f369810(wf,0,0,0)'),
    (1866096459, 27, '8b47303b45ec74138bcfe83699feff8d45ec508d4f30e8bac2fcff', '[mode+0x30]!=[ebp-0x14]→FUN_6f38f890(this); lea eax,[ebp-0x14]; push eax; lea ecx,[edi+0x30]; call FUN_6f372220（typed 赋值 [mode+0x30]）'),
    (1866096486, 28, '8b4df0e822f228008bf0c745e00000000085f674078bcfe80e99feff', 'esi=FUN_6f635190([ebp-0x10])（六重门·e0264:502 join）; [ebp-0x20]=0; test esi,esi; je; FUN_6f38f890(this)'),
    (1866096514, 94, '837dd8007458ff75f08d4db8e8cdf52d00e8a83dfbff8bcf85f6741a8d45b850e8b935ffff8b4ddc50ff75e8ff7710e89a03edffeb17ff75f0e8a035ffff8b4ddc50ff75e8ff7710e8e102edff8bf0e85a29fbff33c085f60f94c08945e0', '[mode+0x14]&4 支：FUN_6f685560 快照（e0257:339 join）; FUN_6f359d40; FUN_6f399560; esi==0→FUN_6f2762b0 / 否则 FUN_6f276350; FUN_6f358930; [ebp-0x20]=(esi==0)'),
    (1866096608, 46, '837d08008b75f08bce6a010f84290100008b3eff97f0000000f7d88bce1bc083e00283c804506a00ff9700010000', '分支 N 头（[ebp+8]!=0）：push 1; call [vt+0xf0](esi,1); 旗 4|2·b; push 旗; push 0; call [vt+0x100](esi,0,旗)'),
    (1866096654, 40, '8b75e48b4e34f6412401750485c0743e8b4d088b01ff903c01000085c0752f8b4d08f64120027426', '门链：test byte [CGameState+0x34]+0x24,1 / call [h_vt+0x13c](h) / test byte [h+0x20],2'),
    (1866096694, 38, 'e855f1280085c0751d8b4d08f7818002000000040000750e8b016a016a01ff9090010000eb08', 'FUN_6f635190(h); test [h+0x280],0x400; push 1; push 1; call [h_vt+0x190](h,1,1)'),
    (1866096732, 8, '8b4dd4e82c98feff', '门败支：FUN_6f38f890([ebp-0x2c])'),
    (1866096740, 18, '837de0000f849a0000008b4d08e81a282c00', 'cmp [ebp-0x20],0; je→光标 (4,0,0) 支'),
    (1866096758, 46, '8b7de88bc857e88f7de9ff8bc8e8a8dae1ffff75088bce8945d457e87aefe1ffff75088bce8945d857e86cefe1ff', '归属/位测试链：FUN_6f668890(h)→FUN_6f23de10→FUN_6f1c3b30(…,本机槽)→[ebp-0x2c]; FUN_6f1c5010(unit,h,本机槽) ×2→[ebp-0x28]/标志'),
    (1866096804, 35, '8b4d08f7d81bf646e83f882c0085c074126a006a006a058bcbe86e71fcffe921010000', 'esi=(第二结果==0); ecx=h; call FUN_6f66e8f0（类型门·e0253:45 join）; test; je; 否则光标 (5,0,0)'),
    (1866096839, 65, '837dd40074126a006a006a078bcbe85671fcffe909010000837dd80075d08b4508f640600175c785f60f84f20000006a006a006a068bcbe82d71fcffe9e0000000', '光标选择：[ebp-0x2c]≠0→(7,0,0); [ebp-0x28]≠0→(5,0,0); [h+0x60]&1→(5,0,0); esi≠0→(6,0,0); 否则不切'),
    (1866096904, 18, '6a006a006a048bcbe81b71fcffe9ce000000', '光标 (4,0,0) 支'),
    (1866096922, 55, '8b45e48b1e8bb8c0030000ff93f0000000f7d81bc033c983e00285ff0f95c10bc18bce83c804506a00ff930001000085c00f8497000000', '分支 Z 头（[ebp+8]==0）：edi=[CGameState+0x3c0]; call [vt+0xf0](esi,1); 旗 4|2·b|(edi!=0); call [vt+0x100](esi,0,旗); test; je→清理'),
    (1866096977, 24, '8b4dd033c03945e06a000f95c06a0083c00450e8c770fcff', 'FUN_6f36d230(wf, 4|([ebp-0x20]!=0), 0, 0)'),
    (1866097001, 16, '8b4dec85c97478e81bf0280085c0756f', 'ecx=[ebp-0x14]; test; je→清理; call FUN_6f635190; test; jne→清理'),
    (1866097017, 47, '8d45dc508d4dece8bbb3fcff8b4ddc8bf18975d085c97406ff41048b4ddcc645fc0385c97409ff490475048b01ff10', 'lea eax,[ebp-0x24]; push eax; lea ecx,[ebp-0x14]; call FUN_6f371540（R393 join）; 持有/释放临时'),
    (1866097064, 45, '85f6741a8bcee85d16c9ff85c0740ff746200010000074158b068bceeb058b4dec8b016a016a01ff9090010000', 'FUN_6f037810 活性门＋[esi+0x20]&0x1000→选择 esi 否则回退 [ebp-0x14]; push 1; push 1; call [vt+0x190](obj,1,1)'),
    (1866097109, 19, 'c645fc0285f6740bff4e0475068b068bceff10', '释放 esi（dec [esi+4]→0 即 call [eax]）'),
    (1866097128, 40, '8b4decc645fc0185c97409ff490475048b01ff108b4df0c645fc0085c97409ff490475048b01ff10', '清理 [ebp-0x14]'),
    (1866097168, 25, '8b4d08c745fcffffffff85c97460ff4904755b8b01ff10eb55', '清理 [ebp+8]'),
    (1866097193, 65, '8b4decc645fc0185c9740cff490475048b01ff108b75f0c645fc0085f6740bff4e0475068b068bceff108b4d08c745fcffffffff85c97409ff490475048b01ff10', '早退清理 [ebp-0x14]/[ebp-0x10]/[ebp+8]'),
    (1866097258, 20, '8bcfe81f96feff6a016a006a048bcbe8b26ffcff', 'FUN_6f38f890(edi); FUN_6f36d230(wf,4,0,1)'),
    (1866097278, 25, 'b8010000008b4df464890d00000000595f5e5b8be55dc20400', 'mov eax,1; SEH 尾; ret 4'),
    (1866068960, 15, '558bec8b550883ec088b420c538bd9', '序言（无 SEH）; edx=evt; eax=[evt+0xc]; ebx=this'),
    (1866068975, 10, '8b889001000085c97509', 'ecx=[eax+0x190]（命令按钮记录）; test ecx,ecx; jne'),
    (1866068985, 9, '33c05b8be55dc20400', '记录空支 xor eax,eax; ret 4（返 0）'),
    (1866068994, 6, '837a100474f1', 'cmp [edx+0x10],4; je→返 0（按键位 4 支吞没）'),
    (1866069000, 18, '8b4104568b71088945f88b41106a008945fc', '[ebp-8]=[rec+4]; esi=[rec+8]（订单 id）; [ebp-4]=[rec+0x10]; push 0'),
    (1866069018, 5, 'e8a192ffff', 'call FUN_6f3986c0（按索引取上下文·新钉）→[ebp+8]'),
    (1866069023, 8, '894508e8e9bff9ff', 'call FUN_6f33b410（点击音·e0126:17 join）; cmp esi,[0x6fa4a618]（=0xd0020）'),
    (1866069031, 15, '3b3518a6a46f7507e86c35ebffeb5b', 'jne; call FUN_6f2529a0（发 0xa0066 事件体）; jmp 汇合'),
    (1866069046, 48, '3b351ca6a46f744e3b3520a6a46f74463b3524a6a46f743e3b3528a6a46f74363b352ca6a46f742e3b3530a6a46f7426', '六比较 [0x6fa4a61c..0x6fa4a630]（=0xd001a..0xd001f）任一相等→call FUN_6f252a10（发 0xa0067 事件体）'),
    (1866069094, 13, '3b3504a6a46f752333d28d4a01', 'cmp esi,[0x6fa4a604]（=0xd000b purchase）; jne→汇合'),
    (1866069107, 30, 'e828fffaff8bc8e8d179fbff5eb8010000005b8be55dc20400e87f35ebff', 'purchase 支：FUN_6f34f3a0(1)→FUN_6f356e50(CGameUI) 刷新; 返 1'),
    (1866069137, 21, '33d2578d4a01e804fffaff8bb81402000085ff750b', '汇合：FUN_6f34f3a0(1); edi=[CGameUI+0x214]; test edi,edi; jne'),
    (1866069158, 11, '5f5e33c05b8be55dc20400', '[CGameUI+0x214]==0 支返 0'),
    (1866069169, 12, '6a00ff75088bcbe8a3a0ffff', 'push 0; push [ebp+8]; ecx=ebx; call FUN_6f399560'),
    (1866069181, 15, '50ff75fc8bcf56ff75f8e8f45dfdff', 'push eax; push [ebp-4]; ecx=edi; push esi; push [ebp-8]; call FUN_6f3752c0（kind 分派体·新钉）'),
    (1866069196, 9, '5f5e5b8be55dc20400', '尾 pop ×3; mov esp,ebp; pop ebp; ret 4'),
]

# 十臂内 E8 直调全站（站, 目标）——按臂分组
CALLS = {
    '0x1a0065': [
        (0x6f3a0fff, 0x6f34f3a0),
        (0x6f3a1015, 0x6f1c3330),
        (0x6f3a1022, 0x6f2725e0),
        (0x6f3a103d, 0x6f356e50),
        (0x6f3a105d, 0x6f399560),
        (0x6f3a1075, 0x6f1fdaa0),
        (0x6f3a108e, 0x6f037810),
        (0x6f3a10ba, 0x6f398950),
        (0x6f3a10c5, 0x6f272610),
        (0x6f3a10ce, 0x6f0576f0),
        (0x6f3a10ec, 0x6f66ea60),
        (0x6f3a10fe, 0x6f3bedd0),
        (0x6f3a1164, 0x6f392c10),
        (0x6f3a1181, 0x6f685510),
        (0x6f3a11a5, 0x6f359d40),
        (0x6f3a11c5, 0x6f3beee0),
        (0x6f3a11cd, 0x6f358930),
        (0x6f3a1201, 0x6f3ae6f0),
        (0x6f3a1217, 0x6f38b8a0),
        (0x6f3a1222, 0x6f356e50),
        (0x6f3a1234, 0x6f399f80),
        (0x6f3a125b, 0x6f668e40),
        (0x6f3a1267, 0x6f34fc10),
        (0x6f3a1279, 0x6f359d40),
        (0x6f3a12b1, 0x6f3bee50),
        (0x6f3a12b9, 0x6f358930),
        (0x6f3a12ee, 0x6f3ae540),
        (0x6f3a131d, 0x6f3ae6f0),
        (0x6f3a1339, 0x6f668e40),
        (0x6f3a1344, 0x6f34fc10),
        (0x6f3a1358, 0x6f3995d0),
        (0x6f3a1360, 0x6f359d40),
        (0x6f3a1386, 0x6f3bef10),
        (0x6f3a138e, 0x6f358930),
        (0x6f3a13a7, 0x6f359d40),
        (0x6f3a13df, 0x6f3bee80),
        (0x6f3a13e7, 0x6f358930),
        (0x6f3a141b, 0x6f3ae780),
        (0x6f3a1435, 0x6f668e40),
        (0x6f3a1440, 0x6f34fc10),
        (0x6f3a145a, 0x6f668e40),
        (0x6f3a1464, 0x6f34fc10),
        (0x6f3a149e, 0x6f3ae780),
    ],
    '0x1a0067': [
        (0x6f3a165f, 0x6f34f3a0),
        (0x6f3a168a, 0x6f38f890),
        (0x6f3a169a, 0x6f36c240),
        (0x6f3a16c2, 0x6f3697c0),
        (0x6f3a16eb, 0x6f1c3330),
        (0x6f3a16fc, 0x6f1fdaa0),
        (0x6f3a1719, 0x6f037350),
        (0x6f3a1752, 0x6f03b720),
        (0x6f3a176a, 0x6f1fdaa0),
        (0x6f3a1779, 0x6f685510),
        (0x6f3a178f, 0x6f369810),
        (0x6f3a1796, 0x6f38f890),
        (0x6f3a17a2, 0x6f36eaf0),
        (0x6f3a17cb, 0x6f1bfcb0),
        (0x6f3a17ec, 0x6f359d40),
        (0x6f3a17f7, 0x6f399560),
        (0x6f3a1804, 0x6f276350),
        (0x6f3a180b, 0x6f358930),
        (0x6f3a181c, 0x6f36d230),
        (0x6f3a1848, 0x6f1ccf30),
        (0x6f3a1856, 0x6f1c4fe0),
        (0x6f3a1864, 0x6f1c4fe0),
        (0x6f3a18b4, 0x6f36d230),
        (0x6f3a18d9, 0x6f38f890),
        (0x6f3a18e6, 0x6f36d230),
    ],
    '0x50065': [
        (0x6f3a1971, 0x6f1b9690),
        (0x6f3a198a, 0x6f037350),
        (0x6f3a19c1, 0x6f3a62a0),
    ],
    '0x30065': [
        (0x6f3a1ac5, 0x6f34f3a0),
        (0x6f3a1ae4, 0x6f1c3330),
        (0x6f3a1af4, 0x6f399480),
        (0x6f3a1b03, 0x6f2725e0),
        (0x6f3a1b21, 0x6f53b6f0),
        (0x6f3a1b29, 0x6f46f440),
        (0x6f3a1b38, 0x6f53bbf0),
        (0x6f3a1b54, 0x6f3a62a0),
        (0x6f3a1b62, 0x6f33b410),
        (0x6f3a1b72, 0x6f399560),
        (0x6f3a1b7c, 0x6f3995d0),
        (0x6f3a1b84, 0x6f359d40),
        (0x6f3a1b9a, 0x6f680830),
        (0x6f3a1ba2, 0x6f358930),
        (0x6f3a1bbd, 0x6f3ae810),
        (0x6f3a1bc4, 0x6f398520),
        (0x6f3a1bcb, 0x6f356e50),
        (0x6f3a1be1, 0x6f668e40),
        (0x6f3a1bee, 0x6f398520),
        (0x6f3a1bf5, 0x6f34fc10),
    ],
    '0x40060064': [
        (0x6f3a1f3b, 0x6f398520),
        (0x6f3a1f62, 0x6f0576f0),
        (0x6f3a1f73, 0x6f0576f0),
        (0x6f3a1f91, 0x6f0576f0),
        (0x6f3a1fac, 0x6f37a570),
        (0x6f3a1fbe, 0x6f37a570),
        (0x6f3a1fe5, 0x6f399560),
        (0x6f3a2040, 0x6f39c720),
        (0x6f3a2058, 0x6f3a62a0),
        (0x6f3a206d, 0x6f376360),
        (0x6f3a207d, 0x6f356e50),
        (0x6f3a2082, 0x6f33b410),
    ],
    '0x40060066': [
        (0x6f3a20a6, 0x6f398520),
        (0x6f3a20cb, 0x6f356e50),
        (0x6f3a20ea, 0x6f0576f0),
        (0x6f3a20fa, 0x6f0576f0),
        (0x6f3a2115, 0x6f0576f0),
        (0x6f3a2131, 0x6f37a570),
        (0x6f3a2148, 0x6f37a570),
    ],
    '0x10064': [
        (0x6f3a4b09, 0x6f34f3a0),
        (0x6f3a4b1a, 0x6f1c3330),
        (0x6f3a4b27, 0x6f2725e0),
        (0x6f3a4b39, 0x6f399560),
        (0x6f3a4b67, 0x6f398950),
        (0x6f3a4b70, 0x6f272610),
        (0x6f3a4b79, 0x6f0576f0),
        (0x6f3a4b97, 0x6f66ea60),
        (0x6f3a4ba5, 0x6f3bedd0),
        (0x6f3a4bfe, 0x6f392c10),
        (0x6f3a4c29, 0x6f359d40),
        (0x6f3a4c45, 0x6f37cf00),
        (0x6f3a4c4c, 0x6f358930),
        (0x6f3a4c59, 0x6f668e40),
        (0x6f3a4c63, 0x6f34fc10),
        (0x6f3a4c76, 0x6f359d40),
        (0x6f3a4cb1, 0x6f276530),
        (0x6f3a4cb8, 0x6f2760d0),
        (0x6f3a4cc0, 0x6f358930),
        (0x6f3a4cf5, 0x6f3ae540),
        (0x6f3a4d17, 0x6f3ae660),
        (0x6f3a4d47, 0x6f668e40),
        (0x6f3a4d53, 0x6f34fc10),
        (0x6f3a4d66, 0x6f359d40),
        (0x6f3a4d91, 0x6f3995d0),
        (0x6f3a4da9, 0x6f3bee80),
        (0x6f3a4db0, 0x6f358930),
        (0x6f3a4dc3, 0x6f3995d0),
        (0x6f3a4ded, 0x6f3ae5d0),
        (0x6f3a4e19, 0x6f38b940),
        (0x6f3a4e25, 0x6f356e50),
        (0x6f3a4e38, 0x6f399f80),
        (0x6f3a4e6a, 0x6f34daa0),
    ],
    '0x50064': [
        (0x6f3a557e, 0x6f037350),
        (0x6f3a55b5, 0x6f3a62a0),
    ],
    '0x1a0066': [
        (0x6f3a5e7a, 0x6f34f3a0),
        (0x6f3a5e93, 0x6f38f890),
        (0x6f3a5ea3, 0x6f36c240),
        (0x6f3a5eb7, 0x6f3697c0),
        (0x6f3a5ecc, 0x6f1c3330),
        (0x6f3a5ef1, 0x6f1b9690),
        (0x6f3a5f03, 0x6f1d5720),
        (0x6f3a5f12, 0x6f26ec40),
        (0x6f3a5f31, 0x6f037810),
        (0x6f3a5f46, 0x6f369810),
        (0x6f3a5f55, 0x6f38f890),
        (0x6f3a5f61, 0x6f372220),
        (0x6f3a5f69, 0x6f635190),
        (0x6f3a5f7d, 0x6f38f890),
        (0x6f3a5f8e, 0x6f685560),
        (0x6f3a5f93, 0x6f359d40),
        (0x6f3a5fa2, 0x6f399560),
        (0x6f3a5fb1, 0x6f276350),
        (0x6f3a5fbb, 0x6f399560),
        (0x6f3a5fca, 0x6f2762b0),
        (0x6f3a5fd1, 0x6f358930),
        (0x6f3a6036, 0x6f635190),
        (0x6f3a605f, 0x6f38f890),
        (0x6f3a6071, 0x6f668890),
        (0x6f3a607c, 0x6f23de10),
        (0x6f3a6083, 0x6f1c3b30),
        (0x6f3a6091, 0x6f1c5010),
        (0x6f3a609f, 0x6f1c5010),
        (0x6f3a60ac, 0x6f66e8f0),
        (0x6f3a60bd, 0x6f36d230),
        (0x6f3a60d5, 0x6f36d230),
        (0x6f3a60fe, 0x6f36d230),
        (0x6f3a6110, 0x6f36d230),
        (0x6f3a6164, 0x6f36d230),
        (0x6f3a6170, 0x6f635190),
        (0x6f3a6180, 0x6f371540),
        (0x6f3a61ae, 0x6f037810),
        (0x6f3a626c, 0x6f38f890),
        (0x6f3a6279, 0x6f36d230),
    ],
    '0x30064': [
        (0x6f39f41a, 0x6f3986c0),
        (0x6f39f422, 0x6f33b410),
        (0x6f39f42f, 0x6f2529a0),
        (0x6f39f473, 0x6f34f3a0),
        (0x6f39f47a, 0x6f356e50),
        (0x6f39f48c, 0x6f252a10),
        (0x6f39f497, 0x6f34f3a0),
        (0x6f39f4b8, 0x6f399560),
        (0x6f39f4c7, 0x6f3752c0),
    ],
}

# 间接调用 call [reg+disp]（站, 期望字节, disp）
INDIRECT = [
    (1866077383, 'ff10', 0),
    (1866077429, 'ff12', 0),
    (1866078416, 'ff10', 0),
    (1866078468, 'ff12', 0),
    (1866078694, 'ff10', 0),
    (1866094039, 'ff10', 0),
    (1866096627, 'ff97f0000000', 240),
    (1866096648, 'ff9700010000', 256),
    (1866096675, 'ff903c010000', 316),
    (1866096724, 'ff9090010000', 400),
    (1866096933, 'ff93f0000000', 240),
    (1866096963, 'ff9300010000', 256),
    (1866097062, 'ff10', 0),
    (1866097103, 'ff9090010000', 400),
    (1866097126, 'ff10', 0),
    (1866097146, 'ff10', 0),
    (1866097166, 'ff10', 0),
    (1866097189, 'ff10', 0),
    (1866097211, 'ff10', 0),
    (1866097233, 'ff10', 0),
    (1866097256, 'ff10', 0),
]

# 两级跳表字节、.rdata 订单 id 字、音效键串对象、FUN_6f6372b0 tag 体
TABLES = [
    (1866077456, 16, '79123a6fa5113a6f56133a6fb2143a6f', '两级跳表 dword 表 0x6f3a1510'),
    (1866077472, 255, '000301030103030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030302', '两级跳表字节索引表 [0x6f3a1520, 0x6f3a161f)'),
    (1866092168, 16, '764c3a6f294c3a6f664d3a6f7d4e3a6f', '两级跳表 dword 表 0x6f3a4e88'),
    (1866092184, 255, '000301030003030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030302', '两级跳表字节索引表 [0x6f3a4e98, 0x6f3a4f97)'),
    (1873061380, 4, '0b000d00', '.rdata 订单 id 字 0xd000b（静态串对象首 dword）'),
    (1873061400, 4, '20000d00', '.rdata 订单 id 字 0xd0020（静态串对象首 dword）'),
    (1873061404, 4, '1a000d00', '.rdata 订单 id 字 0xd001a（静态串对象首 dword）'),
    (1873061408, 4, '1b000d00', '.rdata 订单 id 字 0xd001b（静态串对象首 dword）'),
    (1873061412, 4, '1c000d00', '.rdata 订单 id 字 0xd001c（静态串对象首 dword）'),
    (1873061416, 4, '1d000d00', '.rdata 订单 id 字 0xd001d（静态串对象首 dword）'),
    (1873061420, 4, '1e000d00', '.rdata 订单 id 字 0xd001e（静态串对象首 dword）'),
    (1873061424, 4, 'f3010d00', '.rdata 订单 id 字 0xd001f（静态串对象首 dword）'),
    (1873061492, 4, '22000d00', '.rdata 订单 id 字 0xd0022（静态串对象首 dword）'),
    (1873061496, 4, '21000d00', '.rdata 订单 id 字 0xd0021（静态串对象首 dword）'),
    (1873061336, 4, '42010d00', '.rdata 订单 id 字 0xd0142（静态串对象首 dword）'),
    (1872287352, 12, '4e6f466f6f64536f756e6400', "音效键串对象 'NoFoodSound'"),
    (1872287364, 12, '4e6f476f6c64536f756e6400', "音效键串对象 'NoGoldSound'"),
    (1872287376, 14, '4e6f4c756d626572536f756e6400', "音效键串对象 'NoLumberSound'"),
    (1872287392, 12, '4e6f4d616e61536f756e6400', "音效键串对象 'NoManaSound'"),
    (1872287404, 19, '496e76656e746f727946756c6c536f756e6400', "音效键串对象 'InventoryFullSound'"),
    (1872287424, 15, '43616e74506c616365536f756e6400', "音效键串对象 'CantPlaceSound'"),
    (1872287440, 16, '4f6666426c69676874556e6465616400', "音效键串对象 'OffBlightUndead'"),
    (1872287456, 17, '43616e74526f6f744e69676874456c6600', "音效键串对象 'CantRootNightElf'"),
    (1868788400, 6, 'b87333772bc3', 'FUN_6f6372b0 tag 体'),
    (1872179920, 4, 'b01f036f', '事件发射体静态对象指针 0x6f9732d0'),
    (1872179932, 4, 'b01f036f', '事件发射体静态对象指针 0x6f9732dc'),
]

# 零命中一级 callee 首读整体钉（码域整段）
CALLEE_PINS = [
    (1866041024, 47, '558bec8bc18b4d088b5488208b4c8818e87becc9ff85c0741081780c6c67612b75078b40545dc2040033c05dc20400', "FUN_6f3986c0（47B·ret 4）＝按索引取上下文：句柄对 @{this+0x18+idx*4}/{+0x20+idx*4}→FUN_6f037350→'lga+' 门→[rec+0x54]（R393③FUN_6f399560 的按索引形）"),
    (1864706576, 110, '558bec6aff6858958c6f64a1000000005083ec18a174a7b66f33c5508d45f464a300000000c745e000000000c745e467000a00c745e800000000c745ec0200000066c745f06700c745dcdc32976f33d2c745fc000000008d4ddce881bdffff8b4df464890d00000000598be55dc3', 'FUN_6f252a10（110B·SEH）＝事件发射体：构造 {0,0xa0067,0,2,word 0x67}＋静态对象 0x6f9732dc→FUN_6f24e7f0(&obj,0)'),
    (1864706464, 110, '558bec6aff6828958c6f64a1000000005083ec18a174a7b66f33c5508d45f464a300000000c745e000000000c745e466000a00c745e800000000c745ec0200000066c745f06600c745dcd032976f33d2c745fc000000008d4ddce881bcffff8b4df464890d00000000598be55dc3', 'FUN_6f2529a0（110B·SEH）＝事件发射体：构造 {0,0xa0066,0,2,word 0x66}＋静态对象 0x6f9732d0→FUN_6f24e680(&obj,0)'),
    (1864121136, 36, '558bec81c198000000e8225de7ff8b4d08ba01000000d3e223c2f7d81bc0f7d85dc20400', 'FUN_6f1c3b30（36B·ret 4）＝玩家 stat 位测试：FUN_6f039860(ecx+0x98)>>arg & 1 布尔化'),
    (1866057504, 186, '558bec83ec108b45288b912c0100008945f48b452c8945fc8b45308945f88b45348945f053565785d274528d34d50400000003b1300100008b4ef88d76f84a85c9743683b99400000000742d83b9380100000074248b81900100008b5d183998ac05000075138b78083b3dd8a5a46f74088b581083fb40750f85d275bb5f5e33c05b8be55dc230008b40048b55f46a0089028b45fc89388b45f889188b8990010000e8f9beffff8b4df05f5e5b8901b8010000008be55dc23000', 'FUN_6f39c720（186B·ret 0x30）＝子帧命中查找：逆序遍历 [this+0x130] 表；obj 门×3＋[rec+0x5ac]==arg＋[rec+8]!=0xd0142＋[rec+0x10]!=0x40→四出参 {+4,+8,+0x10,FUN_6f3986c0(rec,0)} 返 1'),
    (1865896640, 305, '558bec51568bf18b0d3842be6f0fb7412850e859e0e4ff8b4834e8a1d0efff85c0750933c05e8be55dc218008bc8e83dc22d0085c074ec53578bcee810d901008b4d108bd98b551c81e3ff0300008b7d140bd08b450c89551cc745fc00000000f6c301741f52575150ff75088bcee86d0b00008945fc83f801742c8b450c8b4d108b551cf7c380020000741352ff7518575150ff75088bcee8c30c0000eb038b45fc83f801750e5f5bb8010000005e8be55dc21800f6c31874198b45108bce57508b450c50e876fdffff5f5b5e8be55dc2180083c3fe81fbfe00000077480fb6830054376fff2485f453376fff75188b45108bce57508b450c50ff7508e88e2600005f5b5e8be55dc21800ff751c8b450c8bce5750ff7508e8832500005f5b5e8be55dc218005f5b33c05e8be55dc21800', 'FUN_6f3752c0（305B 码＋两级跳表·ret 0x18）＝kind 分派：选集门 FUN_6f272380/FUN_6f651530；旗|=FUN_6f392c10(this)；kind&1→FUN_6f375ea0；&0x280→FUN_6f376020；&0x18→FUN_6f375100；{2,4,6,0x100}→FUN_6f377a50；0x20→FUN_6f377960；其余返 0'),
    (1869108496, 76, '558bec83ec0c568b75088d45f4578bf9508d4e30e8f7619bff8b465089070fb7464825ff00000089470c8b46588947048b465c8947088b45f48947108b45f88947148bc75f5e8be55dc20400', 'FUN_6f685510（76B·ret 4）＝光标信息快照构造：FUN_6f03b720(&[obj+0x30],&pt)→out+0x10（12B）；out{+0=[obj+0x50],+4=[obj+0x58],+8=[obj+0x5c],+0xc=word[obj+0x48]&0xff}'),
    (1866198656, 45, '558bec837d2000ff751cff7518ff7514ff7510ff750cff75087409e84077ebff5dc21c00e8c772ebff5dc21c00', 'FUN_6f3bee80（45B·ret 0x1c）＝定位族第五薄壳：arg6==0→FUN_6f276170 else FUN_6f2765e0（e0250:1687 四体表外）'),
    (1866198480, 88, '558bec515356e82550c6ff8bf08d45fc506a2c8bcee8e650c6ff33db8d45fc395dfc8bce506a2d0f94c3e8d150c6ff837dfc00741bb902000000e8e188c9ff85c0740d33c085db5e0f94c05b8be55dc35e8bc35b8be55dc3', 'FUN_6f3bedd0（88B）＝配置键态谓词对：r=(读 0x2c==0)；读 0x2d!=0 ∧ FUN_6f0576f0(2)!=0→r 取反（FUN_6f023ed0 读原语·e0032:9 join）'),
    (1866131184, 140, '558bec8b55208bc2568b4d1c8bf2c1e804c1ee0283e00183e601f30f104514c1e6020bf0f30f11451403f6f30f1045108bc2f30f114510c1e80383e0010bf08bc2d1e883e20183e001c1e6020bf08bc1c1e80303f625000100000bf08bc1c1e81083e020c1e9120bf083e1040bf18d45148b4d080bf28b550c56ff7518508d451050e8091a2f005e5dc21c00', 'FUN_6f3ae6f0（140B·ret 0x1c）＝分派族第五模板：word2/word1 旗打包→push {packed,[ebp+0x18],&[ebp+0x14],&[ebp+0x10]}; ecx=[ebp+8]; edx=[ebp+0xc]; call FUN_6f6a0180（e0250:1688 四体表外）'),
    (1866047360, 44, '33d2568bf18d4a01e81354fbff8b90bc030000c74634010000005e83baac0100000975078bc8e9a5cefbffc3', 'FUN_6f399f80（44B）＝激活置位：[mode+0x34]=1; wf=[CGameUI+0x3bc]; [wf+0x1ac]==9→尾跳 FUN_6f356e50(CGameUI)'),
    (1866044544, 59, '558bec568bb12c01000033d285f67e1c8b81300100008b4d0883c0048d642400390874104283c0083bd67cf483c8ff5e5dc204008bc25e5dc20400', 'FUN_6f399480（59B·ret 4）＝按 key 查索引：表 [this+0x130]（计数 [this+0x12c]·8B 步）{+4==key}→索引，未命中 −1'),
    (1866017808, 57, '558bec51e8e711c9ff8d4dfc516a3b8bc8e8aa12c9ff837dfc007417b901000000e8ba4accff85c07409b8010000008be55dc333c08be55dc3', 'FUN_6f392c10（57B）＝配置键态谓词：FUN_6f023ed0(FUN_6f023e00(),0x3b,&v)!=0 ∧ FUN_6f0576f0(1)!=0→1'),
    (1865884192, 91, '558bec8b45085356578b388bd985ff741fe87a502c008b178bcf8bf0ff521c8bd68bc8e8a8d9cbff85c074048bf7eb0233f68b0b3bce741a85c97409ff490475048b01ff1085f6740785ff7403ff470489335f5e8bc35b5dc20400', 'FUN_6f372220（91B·ret 4）＝typed AgentPtr 赋值体（tag=FUN_6f6372b0()·R393④FUN_6f388b30 同形异 tag）'),
    (1865870064, 43, '558bec568b750883c13056c70600000000c7460400000000e833ffccffc13e028bc6c17e04025e5dc20400', 'FUN_6f36eaf0（43B·ret 4）＝对象 +0x30 位置 /4 量化：FUN_6f03ea40 写出后 sar 2 两分量（e0259:134 同式 join）'),
    (1864821824, 150, '558bec6aff6888cb8c6f64a1000000005051535657a174a7b66f33c5508d45f464a3000000008bf9897df0c707000000008b5d08c745fc0000000085db741fe82c863c008b138bcb8bf0ff521c8bd68bc8e85a0fdcff85c074048bf3eb0233f68b0f3bce741a85c97409ff490475048b01ff1085f6740785db7403ff430489378bc78b4df464890d00000000595f5e5b8be55dc20400', 'FUN_6f26ec40（150B·SEH·ret 4）＝typed AgentPtr 构造持持体：*out=0; 对象非空∧is-a(FUN_6f6372b0 tag)→inc [obj+4]; *out=obj'),
    (1864105136, 45, '558becb8010000008bd1844510751aff75188b4d08ff751466d3e08bcaff750c0fb7c050e8f70500005dc21400', 'FUN_6f1bfcb0（45B·ret 0x14）＝位掩码壳：a3&1→返 1；否则 FUN_6f1c02d0(this, 1<<(a1&15), a2, a4, a5)'),
    (1865743376, 283, '558bec83ec088bc18945f883b8ac010000000f84fd000000535657ff7508e8ed39000033f68945fc33db33ff85c00f84de00000038180f84d60000008b450883c0fd3dce0000000f87830000000fb68054fd346fff24852cfd346f8b4510bb01000000be78d6986f89450c8bfbeb2dbe84d6986feb21be90d6986feb1abea0d6986feb13beacd6986feb0cbb01000000eb0abec0d6986fbf010000008b450c83f801720583f80676278b0d3842be6f0fb7412850e86736e7ff8b806002000089450ceb0cbed0d6986feb05bee0d6986f8b4df833c085db0f45450c50ff75fce80c0a000085f6750ee8f3b7feff5f5e5b8be55dc20c008bce85ff750ee80fbffeff5f5e5b8be55dc20c008b550ce83ebffeff5f5e5b8be55dc20c00', 'FUN_6f34fc10（283B 码＋两级跳表·ret 0xc）＝命令错误提示体：[CGameUI+0x1ac]==0 直退；文本=FUN_6f353620(码)；码→(音效键,显示参旗)；FUN_6f350700(CGameUI,文本,显示参)；音效 FUN_6f33bc60(键,种族)/FUN_6f33bc20(键)/FUN_6f33b4f0()'),
]

# 新面 callee 的 E8/E9 全 .text 调用站普查期望（目标, 站表）——由本探针首读锁定
CALLEE_CALLERS = {
    0x6f1bfcb0: [1865898775, 1866078155, 1868900240],
    0x6f1c3b30: [1865906149, 1866096771],
    0x6f2529a0: [1865897354, 1865902695, 1866069039],
    0x6f252a10: [1865897570, 1865902917, 1866069132],
    0x6f26ec40: [1865740630, 1865905787, 1865919597, 1865920029, 1866096402],
    0x6f34fc10: [1865779709, 1865896370, 1865898302, 1865899940, 1865900321, 1865901323, 1865901670, 1865904273, 1865904738, 1865906723, 1865906966, 1866047958, 1866076775, 1866076996, 1866077248, 1866077284, 1866079221, 1866091619, 1866091859, 1866098103, 1866098324, 1866098580, 1866100361, 1866218977, 1866219447, 1866219789],
    0x6f36eaf0: [1866078114],
    0x6f372220: [1865906044, 1866096481],
    0x6f3752c0: [1865897589, 1865900768, 1865902944, 1865907508, 1866069191, 1866214468],
    0x6f392c10: [1865896699, 1865898438, 1865900012, 1865904186, 1865905035, 1866076516, 1866091518, 1866097749, 1866099791],
    0x6f3986c0: [1865893018, 1865897313, 1865900532, 1866041010, 1866057279, 1866057291, 1866057666, 1866069018, 1866214342],
    0x6f399480: [1866078964],
    0x6f399f80: [1866076724, 1866092088, 1866098052, 1866100254],
    0x6f39c720: [1865903032, 1866080320],
    0x6f3ae6f0: [1866076673, 1866076957, 1866097964],
    0x6f3bedd0: [1865903980, 1865904989, 1866076414, 1866091429, 1866097647, 1866099699],
    0x6f3bee80: [1866077151, 1866091945, 1866098540, 1866100672],
    0x6f685510: [1865898223, 1866076545, 1866078073, 1866214875, 1866215220, 1866217501],
}

PIN_GROUPS = [
    (43, 'TP 0x1a0065 臂 0x6f3a0fd0 站级钉（码 1341B·R393 外延 1615B）'),
    (30, 'TP 0x1a0067 臂 0x6f3a1620 站级钉（码 764B·R393 外延 764B）'),
    (19, 'TP 0x50065 臂 0x6f3a1920 站级钉（码 222B·R393 外延 248B）'),
    (15, 'TP 0x30065 臂 0x6f3a1aa0 站级钉（码 360B·R393 外延 360B）'),
    (15, 'TP 0x40060064 臂 0x6f3a1f30 站级钉（码 357B·R393 外延 357B）'),
    (12, 'TP 0x40060066 臂 0x6f3a20a0 站级钉（码 183B·R393 外延 183B）'),
    (29, 'TP 0x10064 臂 0x6f3a4af0 站级钉（码 920B·R393 外延 1191B）'),
    (17, 'TP 0x50064 臂 0x6f3a5530 站级钉（码 191B·R393 外延 324B）'),
    (31, 'TP 0x1a0066 臂 0x6f3a5e40 站级钉（码 1111B·R393 外延 1111B）'),
    (16, 'TP 0x30064 臂 0x6f39f3e0 站级钉（码 245B·R393 外延 245B）'),
]

SUMMARY = [
    '范围＝CTargetMode vt 0x6f98be80 slot3 分发体 0x6f3a09b0（R393 十三臂表）十臂的体级零桥转录；0x1a0064 臂 22B 壳→FUN_6f3a62a0、0x1a0068 臂 0x6f3a6af0（e0340:586）、缺省臂 0x6f3a0250（e0333:288）在档只 join。十臂一律 this=模式对象（ecx）、[ebp+8]=事件 evt、ret 4；入口 E8 零直调、E9 恰分发体尾跳 1 站、全镜像 imm32 零出现（TH）；臂内 E8 直调 193 站／去重目标 76。',
    'evt 字段静态读数（e0335:152 0x1a0065 事件构造注记＋e0333:287 坐标注记 join；其余为本刀读数，业务名沿留）＝[evt+8]=事件码；[evt+0xc]=帧/源对象；[evt+0x10]=按键位或键码（分派核第 3 参）；[evt+0x14]/[evt+0x18]=光标 x/y；[evt+0x1c..0x27]=光标信息域4/5/6；[evt+0x28]=按键位（e0335:152）；[evt+0x30]=目标对象柄；[evt+0x34]=域2 子旗；[evt+0x38]=域3 handle；[h+0x48]=word{低字节=玩家位,bit8=0x100,bit10=0x400}（h＝FUN_6f1fdaa0 对域3 handle 的解析对象）。',
    '体界（递归下降连续覆盖＋CC 填充双证·TF）＝0x1a0065 臂码 [0x6f3a0fd0,0x6f3a150d) 1341B＋3B 垫＋16B dword 表＋255B 字节表＝外延 1615B（0x6f3a161f CC）；0x1a0067 臂 [0x6f3a1620,0x6f3a191c) 764B；0x50065 臂码 [0x6f3a1920,0x6f3a19fe) 222B；0x30065 臂 [0x6f3a1aa0,0x6f3a1c08) 360B；0x40060064 臂 [0x6f3a1f30,0x6f3a2095) 357B；0x40060066 臂 [0x6f3a20a0,0x6f3a2157) 183B；0x10064 臂码 [0x6f3a4af0,0x6f3a4e88) 920B＋16B dword 表＋255B 字节表＝外延 1191B（0x6f3a4f97 CC）；0x50064 臂码 [0x6f3a5530,0x6f3a55ef) 191B；0x1a0066 臂 [0x6f3a5e40,0x6f3a6297) 1111B；0x30064 臂 [0x6f39f3e0,0x6f39f4d5) 245B。',
    '体界精化（登记不翻 R393 原文）＝R393 TD「十二臂体界」按「末 ret 后 CC」外延法计 0x50065 臂 248B／0x50064 臂 324B，实测码域仅 222B／191B，其后各仅 CC×2／CC×1 即接无序言 packed 小体（0x6f3a1a00 起 24B push esi 形叶函数；[0x6f3a55f0,0x6f3a5674) 132B 多枚同形小体），该段非臂体（SLOT-DISPATCH-EV R410「带内嵌跳表或紧邻 packed 体时 ret 后随 CC 外延法失步」同型）。',
    "① 0x50064→0x6f3a5530（191B·SEH）＝句柄源 [[evt+0xc]+0x238]（AgentPtr 包装·非空即 inc [esi+4] 持有）→FUN_6f037350 句柄对解引用→'lga+' 门→[+0x20]==0 活性→[esi+0x5c]&0x100==0→eax=FUN_6f3a62a0(this, esi, [evt+0x10], 0)（右键命令分派核三参形·e0340:586）；任一门败→1；释放（dec→0 即 vt[0]）。② 0x50065→0x6f3a1920（222B·SEH）＝同形孪生，仅句柄源改 FUN_6f1b9690(&[ebp+8], [[[evt+0xc]+0x6c]+0x124])（句柄 id 查表解析·e0318:61/e0340:634 join），且 [evt+0xc] 空时返 0。Ghidra 伪码互证＝evidence/raw/out-20261214085825-ev58-c-edge-c-face-hosts-ty1l.json 第 24 项（ev_bc24971c65ade59572394512497ab18f05dc32ce84e8c31241b5940e48e1c0a5）与①逐句全符（含 puVar2[0x17]&0x100）。",
    '③ 0x30064→0x6f39f3e0（245B）＝命令卡按钮订单派发：rec=[[evt+0xc]+0x190]（命令按钮记录 {+4,+8 订单 id,+0x10}）；rec==0→返 0；[evt+0x10]==4→返 0；ctx=FUN_6f3986c0(rec,0)；FUN_6f33b410 点击音（e0126:17 join）；订单 id==0xd0020→FUN_6f2529a0（发 0xa0066）；∈{0xd001a..0xd001f}→FUN_6f252a10（发 0xa0067）；==0xd000b→FUN_6f34f3a0(1)→FUN_6f356e50(CGameUI) 刷新→返 1；否则 edi=[CGameUI+0x214]，0→返 0，FUN_6f3752c0(edi, [rec+4], 订单 id, [rec+0x10], 0, ctx, FUN_6f399560(this))。订单 id 名＝E-0310 注册表 join（0xd0020 CmdSelectSkill 关联码 e0310:270／0xd000b purchase e0310:272／0xd001a build e0250:1488）。',
    "④ 0x30065→0x6f3a1aa0（360B）＝库存槽点击（掉落单模式）：frame=[evt+0xc] 空→返 0；idx=FUN_6f399480([[CGameUI+0x3c4]+0x148], frame)<0→返 0；unit=FUN_6f2725e0([player+0x34])==0→返 0；[mode+0x10]==0xd0021（掉落点/目标单·e0309:60）→掉落支：FUN_6f33b410；order=0xd0022+idx（掉落入槽单·e0309:442）；ctx/ctx2=FUN_6f399560/FUN_6f3995d0；r=FUN_6f680830(unit, order, 本机槽, ctx, ctx2)（Unit_CanIssueTgt·e0310:126）；r==0→FUN_6f3ae810(this, order, ctx, ctx2, 0x200, 6)（对局输入带·e0210:59）＋FUN_6f398520→FUN_6f356e50 刷新→返 1；r!=0→FUN_6f34fc10(CGameUI, r, FUN_6f668e40([unit+0x30]), 0)→返 1。非掉落支：abil=FUN_6f46f440(unit, 'AInv'〔FUN_6f53b6f0 常量体·e0257:571〕, 0, 0, 1, 1)（ret 0x14）；item=FUN_6f53bbf0(abil, idx)（AInv 取槽·e0309:54）；均非空→FUN_6f3a62a0(this, item, [evt+0x10], 0)，否则返 0。",
    '⑤ 0x40060064→0x6f3a1f30（357B）＝键事件处理：[evt+0x10]∈{2,0x112,0x113}→键态 FUN_6f37a570(ecx, edx, 栈参)：a=q(2)!=0∨q(0x112)!=0、b=a∨q(0x113)!=0（q=FUN_6f0576f0 键态查询·R392 join）→a!=0 调 (1,a,b)，否则 b!=0 调 (0,0,b)，否则调 (0,0,0)；==0x200→FUN_6f356e50(CGameUI)＋FUN_6f33b410→返 1；[mode+0x10]==0xd0021→FUN_6f376360([CGameUI+0x214], evt)（e0262:164 join）；否则 ctx=FUN_6f399560(this)；hit=FUN_6f39c720([[CGameUI+0x3c4]+0x148], evt[4..0x23] 副本, &out×4)；hit∧[rec+0x10]==ctx→FUN_6f3a62a0(this, [rec+0x10], 1, 0)；否则 FUN_6f376360。⑥ 0x40060066→0x6f3a20a0（183B）＝[evt+0x10]==0→[mode+0x34]!=0 时 FUN_6f356e50(CGameUI) 刷新→返 1；∈{2,0x112,0x113}→同⑤键态形；其余→返 1。',
    '⑦ 0x1a0065→0x6f3a0fd0（1341B 码＋两级跳表·SEH）＝左键确认分派：[evt+0x28]==4→FUN_6f356e50(CGameUI) 刷新→返 1；!=1→返 0；unit=FUN_6f2725e0([player+0x34])==0→返 0；ctx=FUN_6f399560(this)；h=FUN_6f1fdaa0([evt+0x38]) 空或 FUN_6f037810(h)==0→返 0；rec=FUN_6f398950([CGameUI+0x3c8], [mode+0xc], [mode+0x10])；kind=[mode+0x14]&0x3ff；旗位组装（见下）；snapshot=FUN_6f685510(h)→[ebp-0x60]；跳表键 kind−2：{2}→case0、{4,6}→case1、{0x100}→case2、其余→释放 h 返 0。',
    '⑦续 case 体（定位族→分派族→FUN_6f38b8a0→激活；sel=选集容器）＝case1（4/6）：r=FUN_6f3beee0(sel, [mode+0x10], 本机槽, ctx, &snapshot, 旗&4)；r!=0：kind==4 或 r!=0xdd→错误显示 FUN_6f34fc10(CGameUI, r, 种族, 0)→返 1，kind==6∧r==0xdd→转 case0；r==0→FUN_6f3ae6f0(this, [mode+0x10], ctx, {域5,域4}, &snapshot, [mode+0x14], 旗)→公共尾。case0（2）：r=FUN_6f3bee50(sel, [mode+0x10], 本机槽, ctx, &y, &x, 旗&4)；r!=0→错误显示→返 1；r==0→kind==2 ? FUN_6f3ae540(this, [mode+0x10], ctx, {域5,域4}) : FUN_6f3ae6f0(…)→公共尾。case2（0x100）：ctx2=FUN_6f3995d0(this)；r=FUN_6f3bef10(sel, [mode+0x10], 本机槽, ctx, &snapshot, ctx2, 旗&4)；r==0→FUN_6f3ae780(this, [mode+0x10], ctx, {域5,域4}, &snapshot, ctx2, [mode+0x14], 旗)→公共尾；r==0x57→FUN_6f34fc10(CGameUI, 0x57, 种族, 0)→返 1；其余→r2=FUN_6f3bee80(sel, [mode+0x10], 本机槽, ctx, &y, &x, ctx2, 旗&4)，r2!=0→错误显示，r2==0→FUN_6f3ae780(…)→公共尾。公共尾＝v=FUN_6f38b8a0(ecx=[mode+0x10], edx=unit, 0, h, {域5,域4}, q(0))（目标可见∧可行走判定·e0134:100）；v!=0→FUN_6f399f80(this)（[mode+0x34]=1 激活）；v==0→FUN_6f356e50(CGameUI)；均返 1（种族=FUN_6f668e40([unit+0x30])）。',
    "⑧ 0x1a0066→0x6f3a5e40（1111B·SEH）＝悬停目标换持与预选高亮：[evt+0x34]==0 支＝FUN_6f38f890(this)→[wf+0x1c0]!=0 ? FUN_6f36c240(wf)＋[wf+0x1c4]=1 : FUN_6f3697c0(wf)→返 1（与⑨同形）。主体：sel=[player+0x34]；[evt+0x30] 三路解析 h=FUN_6f1b9690→[ebp+8]、unit=FUN_6f1d5720→[ebp-0x10]、hold=FUN_6f26ec40→[ebp-0x14]（'s3w+' typed）；unit 空或 FUN_6f037810(unit)==0→早退清理（返 0）；FUN_6f369810(wf,0,0,0)；[mode+0x30]!=hold→FUN_6f38f890(this)＋FUN_6f372220(&[mode+0x30],&hold)（typed 换持）；g=FUN_6f635190(unit)（六重门·e0264:502 join）；g!=0→FUN_6f38f890(this)；[mode+0x14]&4!=0→snapshot=FUN_6f685560(unit)（e0257:339 join）且 f=（g==0 ? FUN_6f2762b0(sel,[mode+0x10],本机槽,unit) : FUN_6f276350(sel,[mode+0x10],本机槽,FUN_6f399560(this,&snapshot))）==0；bit2==0 时 f=0。",
    '⑧续 h!=0 支＝r=[h_vt+0xf0](h,1)；r2=[h_vt+0x100](h, 0, 4|2·(r!=0))；门（(byte [CGameState+0x34]+0x24 & 1)!=0 ∨ r2!=0）∧ [h_vt+0x13c](h)==0 ∧ (byte [h+0x20]&2)!=0 ∧ FUN_6f635190(h)==0 ∧ ([h+0x280]&0x400)==0→[h_vt+0x190](h,1,1)；门败→FUN_6f38f890(this)；f==0→光标 (4,0,0)；否则 P=FUN_6f1c3b30(FUN_6f23de10(FUN_6f668890(h)), 本机槽)、Q=FUN_6f1c5010(unit,h,本机槽)、R=(FUN_6f1c5010(unit,h,本机槽)==0)：FUN_6f66e8f0(h)!=0→(5,0,0)；P!=0→(7,0,0)；Q!=0→(5,0,0)；[h+0x60]&1→(5,0,0)；R→(6,0,0)；否则不切。h==0 支＝r=[h_vt+0xf0](unit,1)；r2=[h_vt+0x100](unit, 0, 4|2·(r!=0)|([CGameState+0x3c0]!=0))；r2==0→清理；FUN_6f36d230(wf, 4|(f!=0), 0, 0)；hold 空或 FUN_6f635190(hold)!=0→清理；out=FUN_6f371540(&hold,&out)；obj=out 活(FUN_6f037810)∧[out+0x20]&0x1000 ? out : hold→[obj_vt+0x190](obj,1,1)；两支汇合后恒 FUN_6f38f890(this)＋FUN_6f36d230(wf,4,0,1)→返 1（0x6f3a5ed1 `cmp [esi+0x34],0; je` 为静态死支·入口已判非零）。',
    "⑨ 0x1a0067→0x6f3a1620（764B·SEH）＝悬停光标判定：fl=6|([CGameState+0x3c0]!=0)；[evt+0x34]==0 支＝FUN_6f38f890(this)→[wf+0x1c0]!=0 ? FUN_6f36c240(wf)＋[wf+0x1c4]=1 : FUN_6f3697c0(wf)→返 1。主体：sel=[player+0x34]；o=FUN_6f1fdaa0([evt+0x30])（空／解引用空／非 'lga+'／[+0x20]!=0 任一→返 0）；FUN_6f03b720(&[o+0x30],&pt)；o2=FUN_6f1fdaa0([evt+0x30])→snapshot=FUN_6f685510(o2)；FUN_6f369810(wf,0,0,0)；FUN_6f38f890(this)；p=FUN_6f36eaf0(o2)（位置/4）；cw=word [o2+0x48]：bit10 置位→t=FUN_6f1bfcb0(CGameState, 本机槽, &p, 0, fl, 0)（m=t!=0，但 bit10 置位时两路均落光标 (5,0,0)＝t 值对光标选择无影响）；[mode+0x14]&4!=0→q=FUN_6f276350(sel, [mode+0x10], 本机槽, FUN_6f399560(this,&snapshot))，q!=0→光标 (4,0,1) 返 0；bit2==0→光标 (4,0,0)；bit10 置位→光标 (5,0,0)；否则 w=cw&0xff：bit8 置位→光标 (5,0,0)；否则 A=FUN_6f1ccf30(CGameState,w,本机槽)／B,C=FUN_6f1c4fe0(CGameState,w,本机槽)×2：A!=0→(7,0,0)；B!=0→(5,0,0)；C==0→(6,0,0)；否则不切；释放 o2 返 1（0x6f3a175a `cmp [eax+0x34],0; je 0x6f3a18d7` 为静态死支）。",
    '⑩ 0x10064→0x6f3a4af0（920B 码＋两级跳表·无 SEH）＝无光标信息形的左键分派：unit=FUN_6f2725e0([player+0x34])==0→返 0；ctx=FUN_6f399560(this)；[evt+0x10]==4→FUN_6f34daa0(CGameUI, {x=[evt+0x14], y=[evt+0x18]})（PanCameraTo·e0333:104）→返 1；!=1→返 0；rec=FUN_6f398950([CGameUI+0x3c8], [mode+0xc], [mode+0x10])；kind=[mode+0x14]&0x3ff；旗位组装（同⑦）；跳表键 kind−2：{2,6}→case0、{4}→case1、{0x100}→case2、其余→返 0。',
    '⑩续 case 体＝case1（4）：r=FUN_6f37cf00(sel, [mode+0x10], 本机槽, ctx, 0, 旗&4)；FUN_6f358930；FUN_6f34fc10(CGameUI, r, 种族, 0)→返 1。case0（2/6）：FUN_6f359d40；r=（旗&4==0 ? FUN_6f2760d0(sel,[mode+0x10],本机槽,ctx,&y,&x) : FUN_6f276530(…)）；r!=0→错误显示→返 1；r==0→kind==2 ? FUN_6f3ae540(this,[mode+0x10],ctx,{x,y}) : FUN_6f3ae660(this,[mode+0x10],ctx,{x,y},0,[mode+0x14],旗)；pt={[evt+0x14],[evt+0x18],0}→汇合尾。case2（0x100）：r=FUN_6f3bee80(sel,[mode+0x10],本机槽,ctx,&y,&x,ctx2=FUN_6f3995d0(this),旗&4)；r!=0→错误显示→返 1；r==0→FUN_6f3ae5d0(this,[mode+0x10],ctx,{x,y},0,ctx2,[mode+0x14],旗)；pt={x,y,0}→汇合尾。汇合尾＝FUN_6f38b940(this,[mode+0x10],0,&pt,q(0))；q(0)!=0→FUN_6f399f80(this)（激活置位）→返 1；q(0)==0→FUN_6f356e50(站 0x6f3a4e25·该支 ecx=ebx=q(0)=0 静态读数)→返 1。',
    '模式旗字 [mode+0x14]（R392「bit23/bit24 双旗」与 e0340:586「kind 子码 [ECX+0x14]&0x3ff」同属此字）＝bit0..9 kind 码（分派键·取值 {2,4,6,0x100} 有臂）；bit2（值 4）单测＝查询支门（⑧⑨ 及旗位 bit2 实参「旗&4」）；bit10＝旗位 bit2 取反门；bit23/bit24＝R392 建筑幽灵互斥释／AOE 指示；bit25＝旗位 bit1。旗位组装模板（⑦⑩ 同形·与 e0340:586 核体同模板；q=FUN_6f0576f0）＝bit0=q(0)!=0；bit1=bit25；bit2=((bit10==0)∧(rec?[rec+0x5b8]&1:1))∨FUN_6f392c10(this)!=0；bit3=(选集计数>1)∧(FUN_6f66ea60(unit,1)==0)；bit4=bit3 条件成立∧(FUN_6f3bedd0(this)!=0)。',
    '两级跳表＝dword 表 {0x6f3a1510／0x6f3a4e88} 4 项＋字节索引表 255 项（键 kind−2，`cmp eax,0xfe; ja` 界·取值集合恰 {0,1,2,3}）：⑦ {2}→0x6f3a1279（case0）、{4,6}→0x6f3a11a5（case1）、{0x100}→0x6f3a1356（case2）、其余 251 索引→0x6f3a14b2（case3）；⑩ {2,6}→0x6f3a4c76（case0）、{4}→0x6f3a4c29（case1）、{0x100}→0x6f3a4d66（case2）、其余 251 索引→0x6f3a4e7d（case3）。两臂 kind→case 归组互异（4 与 6 在 ⑦ 同组、在 ⑩ 异组）。',
    '新面 callee 首读一＝FUN_6f34fc10（283B 码＋两级跳表·ret 0xc·CGameUI(this, 码, 种族, 0)）＝命令错误提示体：[CGameUI+0x1ac]==0 直退；文本=FUN_6f353620(码)（2229B＋表）空直退；码→case（键 码−3·207 项）：0x3→NoFoodSound（显示参旗1·改取第 3 参）、0x8→NoGoldSound、0x9→NoLumberSound、0x11→InventoryFullSound、0xd1→NoManaSound、{0x44,0x47}→CantPlaceSound（以上带参 FUN_6f33bc60(键,显示参)）、0x43→OffBlightUndead、0x4d→CantRootNightElf（FUN_6f33bc20(键)·e0279:91 join）、{0x5a,0x5b}→仅显示参旗1 无音效、其余→无音效；显示参旗1 时显示参=第 2 参∈[1,6] ? 第 2 参 : [本机玩家+0x260]，否则 0；FUN_6f350700(CGameUI, 文本, 显示参) 显示；无音效键→FUN_6f33b4f0()（InterfaceError）。十臂内 7 站（⑦4／⑩2／④1）实参＝(0xdd 或定位族返码或 CanIssue 返码, 种族, 0)／(0x57, 种族, 0)→均落「其余」case。',
    "新面 callee 首读二（库内 0x／FUN_／裸写三记法零命中·TI 整体钉＋调用站普查）＝FUN_6f399f80（44B）＝[mode+0x34]=1 激活置位，[wf+0x1ac]==9 时尾跳 FUN_6f356e50(CGameUI)；FUN_6f392c10（57B）＝FUN_6f023ed0(FUN_6f023e00(),0x3b,&v)!=0 ∧ FUN_6f0576f0(1)!=0；FUN_6f3bedd0（88B）＝r=(读 0x2c==0)，读 0x2d!=0 ∧ FUN_6f0576f0(2)!=0→r 取反（FUN_6f023ed0 读原语·e0032:9 join；键 id 语义运行期）；FUN_6f3986c0（47B）＝句柄对 @{this+0x18+idx*4}/{+0x20+idx*4}→FUN_6f037350→'lga+'→[rec+0x54]（R393③ 的按索引形）；FUN_6f399480（59B）＝表 [this+0x130]（计数 [this+0x12c]·8B 步）按 {+4==key} 查索引；FUN_6f39c720（186B·ret 0x30）＝逆序遍历同表，obj 门×3＋[rec+0x5ac]==arg＋[rec+8]!=0xd0142（无键哨兵·e0335:78）＋[rec+0x10]!=0x40→四出参 {[rec+4],[rec+8],[rec+0x10],FUN_6f3986c0(rec,0)} 返 1；FUN_6f3752c0（305B 码＋两级跳表·ret 0x18）＝选集门 FUN_6f272380/FUN_6f651530→旗|=FUN_6f392c10(this)→kind&1→FUN_6f375ea0／&0x280→FUN_6f376020／&0x18→FUN_6f375100／{2,4,6,0x100}→FUN_6f377a50／0x20→FUN_6f377960／其余返 0；FUN_6f685510（76B）＝光标信息快照 {+0=[obj+0x50],+4=[obj+0x58],+8=[obj+0x5c],+0xc=word[obj+0x48]&0xff,+0x10=位置 12B（FUN_6f03b720(&[obj+0x30])）}；FUN_6f372220（91B）／FUN_6f26ec40（150B）＝'s3w+'（0x2b773373·FUN_6f6372b0 常量体）typed AgentPtr 赋值体／构造持持体（R393④ 'abil' 体同形）；FUN_6f36eaf0（43B）＝对象 +0x30 位置 /4 量化（FUN_6f03ea40→sar 2·e0259:134 同式）；FUN_6f1bfcb0（45B·ret 0x14）＝位掩码壳→FUN_6f1c02d0(this, 1<<(a1&15), a2, a4, a5)；FUN_6f1c3b30（36B）＝FUN_6f039860(ecx+0x98)>>arg&1；FUN_6f2529a0／FUN_6f252a10（各 110B·SEH）＝事件发射体（0xa0066／0xa0067）→FUN_6f24e680／FUN_6f24e7f0(&obj,0)。",
    '定位族第五薄壳＝FUN_6f3bee80（45B·ret 0x1c·arg6==0→FUN_6f276170 else FUN_6f2765e0；e0250:1687／e0340:646 四体表外）；分派族第五模板＝FUN_6f3ae6f0（140B·ret 0x1c·word2/word1 旗打包→FUN_6f6a0180 294B；e0250:1688 四体表外）；分派核 FUN_6f3a62a0（1604B·ret 0xc·e0340:586 在档）本刀新增 4 站＝①0x6f3a19c1／②0x6f3a55b5／④0x6f3a1b54／⑤0x6f3a2058（R393 1 站 0x6f3a5e2d 之外）。小 getter 读法＝FUN_6f398520（10B）＝尾跳 FUN_6f34f3a0(1) 取 CGameUI（忽略 this）；FUN_6f2725e0（21B）＝[sel+0x20c]==0→0 否则 FUN_6f272910(sel,0)（选集首元）；FUN_6f272610（7B）＝[sel+0x1f8]（选集计数）。',
    '模式对象字段（本刀读数）＝[mode+0xc]/[mode+0x10]＝命令栏查按钮实参对（FUN_6f398950(bar,[mode+0xc],[mode+0x10])·e0310:218 FindButton）；[mode+0x10]＝模式订单 id（==0xd0021 掉落单判别·R393「模式槽」读法精化）；[mode+0x14]＝旗字（上）；[mode+0x18..0x1c]/[mode+0x20..0x24]＝两路上下文句柄对（FUN_6f399560/FUN_6f3995d0·e0335:100）；[mode+0x30]＝持有目标槽（⑧经 FUN_6f372220 换持·R393 FUN_6f38f890 释放）；[mode+0x34]＝激活旗（域内写方＝FUN_6f399f80 置 1／slot10 0x6f390c40 清 0；⑥直读；全镜像写方普查归 R393 沿留⑤）。',
    '.rdata 订单 id 字（静态串对象首 dword·E-0250/E-0309/E-0310 注册表 join）＝[0x6fa4a604]=0xd000b／[0x6fa4a618]=0xd0020／[0x6fa4a61c..0x6fa4a630]=0xd001a..0xd001f／[0x6fa4a674]=0xd0022／[0x6fa4a678]=0xd0021／[0x6fa4a5d8]=0xd0142。',
    '勘正候选（登记不翻原文）＝(a) R393 TD 两臂外延（0x50065 臂 248B→码 222B；0x50064 臂 324B→码 191B，见「体界精化」）；(b) e0250:1687／e0340:646「定位族四薄壳／分派族四体」各缺第五形（FUN_6f3bee80／FUN_6f3ae6f0·两臂与核体均调用）；(c) E-0250:895「+0x1dc/+0x1e0 写站（单位带）」10 站清单缺经指针写方（FUN_6f46dd80→FUN_6f206680／FUN_6f471160）与 movq 站 0x6f66f572，且「FUN_6f64e810 写 eax＝运行期赋值候选」对象类型可定为记录装载体（登记不翻原文）；(d) R393①「选集元素」读法＝宿主为 CUnit（[CUnit+0x1dc/+0x1e0]＝CAgentPtr<CAbility> 单链表头·E-0310:21/33、E-0250:37/101、E-0333:496/554、E-0278:300 join）。链头对写方五类（TK 字节级钉）＝W0 构造＝FUN_6f643580（CUnit ctor·E-0340:102）@0x6f643998 `mov [unit+0x1e0],-1`／@0x6f6439a2 `mov [unit+0x1dc],-1`；W1 存档读回＝FUN_6f66f310（存档流装载体·E-0340:143）@0x6f66f572 `movq [unit+0x1dc],{−1,−1}`＋@0x6f66f57a `[unit+0x1e4]=0`；W2 插入＝FUN_6f46dd80（Unit_InsertAbil·E-0310:35·E8 52 站）@0x6f46de4f `call FUN_6f206680(&head, abil)`→@0x6f2066af/0x6f2066b4 经指针写 `*pair=[rec+0x14]; pair[1]=[rec+0x18]`（新节点 next←旧头对 @0x6f46de33/de39；快槽写 ×5）；W3 摘除＝FUN_6f471160（Unit_RemoveAbility_core·E-0310:36·E8 211 站）@0x6f4712ad/0x6f4712b2 `head←next.next`／@0x6f4712be/0x6f4712b7 `head=−1/−1`（中段 node.next 写 @0x6f471262/68、@0x6f471274/6d；快槽清 ×5）；W4 全摘＝FUN_6f471120 循环逐头 W3（E8 恰 1 站 0x6f67eac3）。带内普查（TK·先例 fieldscan 口径·回溯解码＋CC 界线性扫对齐票）＝unit 0x6f46–0x6f47 带 0x1dc 59 站（CALLI 7／IMM 33／LEA 15／R 4·全对齐票）与 0x1e0 43 站（CALLI 14／R 29）写形零；unit 0x6f64–0x6f6c 带 0x1dc 64 站（对齐票 59）／0x1e0 40 站（对齐票 37），写形候选 11 站＝E-0250:895 既有「+0x1dc/+0x1e0 写站（单位带）」10 站清单（对象类型未核）＋本窗新增 movq 站 0x6f66f572。对象类型核定＝W0 ctor 两站 0x6f643998/0x6f6439a2＝CUnit；0x6f64f558/0x6f64fb2e＝FUN_6f64e810 记录装载体（单位类型记录·E-0340:102/143 join·递归下降复核在体·「写 eax」＝流读字段回填，非运行期 CUnit 链头）；0x6f682f45/0x6f682f4f＝CUnitDatabase ctor 自身字段（E-0340:143）；0x6f6843f3/0x6f6843fd＝清零段（E-0250:895 归 FUN_6f682b00；本窗递归下降自 0x6f682b00 首间隙 0x6f682ff9，其后归属未复核）；0x6f6c07a9/0x6f6c07f9＝FUN_6f6c0790（E-0250:895「疑非 CUnit」维持）。漏站坑实证＝直扫 disp32 抓不到经指针写（W2/W3 全部 `mov [esi],…` 形），须自 lea/add 取址站追进被调体；CC 界线性扫对含 0xCC 字节代码（如 `mov [ecx+0xcc],…`）会失票，W0 站由递归下降自入口复核。',
    '未决项（沿留）＝(a) kind 码 {2,4,6,0x100} 与返码 {0xdd,0x57} 业务名（命令域注册表窗）；(b) 事件/光标信息对象字段业务名（[evt+0x34]/[h+0x48..0x5c]/[h+0x60]/[h+0x280]/vt+0xf0/0x100/0x13c/0x190）；(c) 键码 {2,0x112,0x113,0x200} 与配置键 id {0x3b,0x2c,0x2d} 键名（运行期）；(d) 光标 id {4,5,6,7} 资产对照（CCursorFrame 专项·e0262:344 口径）；(e) 二级 callee 体级：FUN_6f6a0180／FUN_6f2765e0／FUN_6f1c02d0／FUN_6f353620（2229B＋表）／FUN_6f1c5010／FUN_6f38b940；(f) 能力链沿留：快槽 {+0x1e8,+0x1ec,+0x1f0,+0x1f4,+0x1f8} 与链表互斥写方全表、ctor 以 disp8/批量形访问的 +0x1dc 邻域写站、0x6f684xxx 清零段宿主定名、FUN_6f4713d0 等读者族逐体；(g) R393 沿留③vt+0x21c 业务名、④+0x3c/+0x40/+0x44 字段名、⑤[mode+…] 全镜像写方普查、⑥运行期项、⑦e0335:156/235 勘正消费。',
]


def main():
    # ===== T0 环境自检 =====
    sha = hashlib.sha256(DATA).hexdigest()
    check(sha == EXPECTED_SHA, f'T0 Game.dll sha256 = {sha[:16]}…{sha[-8:]}')
    tsec = sec_by_name('.text')
    check(tsec is not None and tsec[1] == 0x6f001000 and max(tsec[2], tsec[4]) == 0x94d000,
          f'.text = [0x{tsec[1]:x}, 0x{tsec[1] + max(tsec[2], tsec[4]):x})（全节普查基准）')

    # ===== 结论摘要（摘要自足：消费窗不回读 raw）=====
    section('结论摘要（适用范围＝Game.dll e04d1716…静态字节；CTargetMode vt 0x6f98be80 slot3=0x6f3a09b0 分发体十臂；运行期语义沿留）')
    for line in SUMMARY:
        say(line)

    # ===== PINS 钉值站（机械导出真字节）=====
    start = 0
    for cnt, title in PIN_GROUPS:
        section(title)
        for va, n, hx, label in PINS[start:start + cnt]:
            check(b(va, n) == bytes.fromhex(hx), f'{label}（{va:#x}·{n}B）')
        start += cnt
    check(start == len(PINS), f'PINS 分段守恒：{start} == {len(PINS)}')

    # ===== E8 机械解 =====
    total = 0
    for name, sites in CALLS.items():
        section(f'TC {name} 臂内 E8 rel32 机械解（{len(sites)} 站）')
        for site, tgt in sites:
            total += 1
            check(b(site, 1) == b'\xe8' and call_target(site) == tgt, f'call {site:#x} → {tgt:#x}')
    check(total == 193, f'E8 站数守恒：十臂合计 {total} == 193')
    tgts = sorted({t for sites in CALLS.values() for _, t in sites})
    check(len(tgts) == 76, f'去重目标数：{len(tgts)} == 76')

    section('TD 间接调用槽位表（call [reg+disp]）')
    for site, hx, disp in INDIRECT:
        dec = list(MD.disasm(b(site, 6), site))
        ok = bool(dec) and bytes(dec[0].bytes).hex() == hx and dec[0].mnemonic == 'call'
        if ok:
            op = dec[0].operands[0]
            ok = op.type == x86_const.X86_OP_MEM and op.mem.disp == disp
        check(ok, f'间接调用站 {site:#x} {hx}（[vt+{disp:#x}]）')

    # ===== 两级跳表 =====
    section('TE 两级跳表（键＝([mode+0x14]&0x3ff)−2；字节表值→dword 表项）')
    for site in sorted(TABLES2):
        dw, bt, n = TABLES2[site]
        btb = b(bt, n)
        check(sorted(set(btb)) == [0, 1, 2, 3], f'{site:#x} 字节表 {bt:#x} {n} 项取值集合恰 {{0,1,2,3}}')
        for ci in range(4):
            t = u32(dw + 4 * ci)
            idx = [k for k in range(n) if btb[k] == ci]
            say(f'  {site:#x} case{ci}→{t:#x}：{len(idx)} 项＝索引 {rng_text(idx)}＝kind 码 {rng_text(idx, 2)}')
    for va, n, hx, label in TABLES:
        check(b(va, n) == bytes.fromhex(hx), f'{label}（{va:#x}·{n}B）')

    # ===== 递归下降覆盖核（码域连续＝体界）=====
    section('TF 递归下降覆盖核（码域＝[入口, 码域终) 连续覆盖；外延余量＝垫＋表或 CC＋紧邻小体）')
    for s, ext, code_end, code, name, nins_want in BODIES:
        ins = rdis_cover(s, ext)
        covered = set()
        for a, i in ins.items():
            covered.update(range(a, a + i.size))
        nins = sum(1 for a in ins if a < code_end)
        gap = s
        while gap in covered:
            gap += 1
        tail = b(code_end, ext - code_end)
        contig = gap == code_end and set(range(s, code_end)) <= covered and nins == nins_want
        if code in (0x1a0065, 0x10064):
            pad = (tail[:3] == b'\x8d\x49\x00') if code == 0x1a0065 else True
            ok = contig and pad and b(ext, 1) == b'\xcc'
        else:
            ok = contig and b(ext, 1) == b'\xcc'
        check(ok, f'{name} 臂 {s:#x}：码域 [{s:#x}, {code_end:#x}) = {code_end - s}B 连续覆盖 {nins} 条；'
                  f'外延 [{s:#x}, {ext:#x}) = {ext - s}B；码域后 {ext - code_end}B＝{tail.hex()[:70]}')

    # ===== 分发对合 =====
    section('TG 分发对合（R393 分发体 0x6f3a09b0 尾跳站→十臂入口）')
    for code, site, tgt in DISPATCH:
        check(b(site, 1) == b'\xe9' and call_target(site) == tgt, f'{code:#x} 臂尾跳 {site:#x} → {tgt:#x}')
    vt = struct.unpack_from('<12I', DATA, va2off(0x6f98be80))
    check(vt[3] == 0x6f3a09b0, f'CTargetMode vt 0x6f98be80 slot3 表值＝{vt[3]:#x}（R392/R393 join）')

    # ===== 全 .text 普查 =====
    section('TH 全 .text E8/E9＋全镜像 imm32 普查（十臂入口均仅由分发体尾跳到达）')
    for s, ext, code_end, code, name, _ in BODIES:
        site = [st for c, st, t in DISPATCH if t == s][0]
        check(census_op(s, 0xE8) == [] and census_op(s, 0xE9) == [site],
              f'{name} 臂 {s:#x}：E8 零站；E9 恰 1 站＝分发体 {site:#x}')
        check(census_imm32(s) == [], f'{name} 臂 {s:#x} 全镜像 imm32 零出现（非函数指针安装）')

    section('TI 新面 callee 调用站普查＋整体钉（库内三记法零命中的一级 callee 首读）')
    for tgt, want in sorted(CALLEE_CALLERS.items()):
        got = census_e8e9(tgt)
        check(got == sorted(want), f'callee {tgt:#x} E8/E9 全 .text 恰 {len(want)} 站＝{[hex(x) for x in got]}')
    for va, n, hx, label in CALLEE_PINS:
        check(b(va, n) == bytes.fromhex(hx), f'{label}（{va:#x}·{n}B）')
    for dw, bt, n, lo, label in CALLEE_TABLES:
        ncase = 0
        while ncase < 64 and 0x6f001000 <= u32(dw + 4 * ncase) < 0x6f94e000:
            ncase += 1
        btb = b(bt, n)
        check(sorted(set(btb)) == list(range(ncase)), f'{label}：dword 表 {dw:#x} {ncase} 项·字节表 {bt:#x} {n} 项取值全合法')
        for ci in range(ncase):
            idx = [k for k in range(n) if btb[k] == ci]
            say(f'  {label} case{ci}→{u32(dw + 4 * ci):#x}：码 {rng_text(idx, lo)}')
    for va, n, hx, label in CALLEE_TABLE_BYTES:
        check(b(va, n) == bytes.fromhex(hx), f'{label}（{va:#x}·{n}B）')

    section('TJ Ghidra 伪码互证（库内 raw ev58-c-edge-c-face-hosts 第 24 项＝0x6f3a5530）')
    raw_path = os.path.join('evidence', 'raw', 'out-20261214085825-ev58-c-edge-c-face-hosts-ty1l.json')
    raw_sha = hashlib.sha256(open(raw_path, 'rb').read()).hexdigest()
    check(raw_sha == RAW58_SHA, f'raw sha256 = {raw_sha}')
    with open(raw_path, 'r', encoding='utf-8') as f:
        doc = json.load(f)
    pseudo = None
    for r in doc['results']:
        args = (r.get('call') or {}).get('args') or {}
        if args.get('procedure') == '0x6f3a5530':
            pseudo = ((r.get('result') or {}).get('structuredContent') or {}).get('normalized_result')
    check(pseudo is not None and 'FUN_6f3a5530' in pseudo, 'raw 内取到 0x6f3a5530 伪码')
    pseudo = pseudo or ''
    for tok in GHIDRA_TOKENS:
        check(tok in pseudo, f'伪码含 {tok!r}')
    check('ev_bc24971c65ade59572394512497ab18f05dc32ce84e8c31241b5940e48e1c0a5' in json.dumps(doc),
          'evidence_id ev_bc24971c…e1c0a5 在 raw 内')

    section('TK R393 沿留②：[unit+0x1dc/+0x1e0] 能力链宿主类与写方（E-0310 join＋字节级补钉）')
    start = 0
    for cnt, title in CHAIN_GROUPS:
        section(title)
        for va, n, hx, label in CHAIN_PINS[start:start + cnt]:
            check(b(va, n) == bytes.fromhex(hx), f'{label}（{va:#x}·{n}B）')
        start += cnt
    check(start == len(CHAIN_PINS), f'CHAIN_PINS 分组守恒：{start} == {len(CHAIN_PINS)}')
    for tgt, want in sorted(CHAIN_CALLERS.items()):
        got = census_e8e9(tgt)
        if isinstance(want, tuple):
            ok = len(got) == want[0] and hashlib.sha256(','.join(hex(x) for x in got).encode()).hexdigest()[:16] == want[1]
        else:
            ok = got == want
        check(ok, f'链原语 {tgt:#x} E8/E9 全 .text {"恰 %d 站（sha %s）" % want if isinstance(want, tuple) else "站表"}＝{len(got)} 站实测')
    for bi, (lo, hi, name) in enumerate(BANDS):
        for disp in (0x1dc, 0x1e0):
            rows = band_scan(lo, hi, disp)
            w = [(a, acc, txt, al) for a, acc, txt, al in rows if acc in ('W', 'RW', 'W?')]
            check(w == BAND_WANT[(bi, disp)],
                  f'{name} {disp:#x}：模式站 {len(rows)}（对齐票 {sum(1 for r in rows if r[3])}）；写形候选 {len(w)}＝'
                  + '；'.join(f'{a:#x} {acc} {t}' + ('' if al else '〔无对齐票〕') for a, acc, t, al in w))
            kinds = {}
            for a, acc, txt, al in rows:
                kinds[acc] = kinds.get(acc, 0) + 1
            say(f'  {name} {disp:#x} 访问分类计数＝{dict(sorted(kinds.items()))}')

    say('')
    say(f'## 结果: {PASS} PASS / {FAIL} FAIL')
    return 0 if FAIL == 0 else 1


CALLEE_TABLES = [
    (0x6f34fd2c, 0x6f34fd54, 0xcf, 3, 'FUN_6f34fc10 错误码→case'),
    (0x6f3753f4, 0x6f375400, 0xff, 2, 'FUN_6f3752c0 kind→case'),
]

CALLEE_TABLE_BYTES = [
    (1865743660, 40, '6bfc346f7ffc346f86fc346f94fc346fd4fc346fa2fc346fdbfc346f9bfc346f8dfc346fe0fc346f', 'FUN_6f34fc10 错误码→case dword 表'),
    (1865743700, 207, '000909090901020909090909090903090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090405090905090909090906090909090909090909090909070709090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090909090908', 'FUN_6f34fc10 错误码→case 字节索引表'),
    (1865896948, 12, 'ac53376fcb53376fe653376f', 'FUN_6f3752c0 kind→case dword 表'),
    (1865896960, 255, '000200020002020202020202020202020202020202020202020202020202010202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020200', 'FUN_6f3752c0 kind→case 字节索引表'),
]

# R393 沿留②：[unit+0x1dc/+0x1e0] 能力链（CAgentPtr<CAbility> 单链表头·E-0310 join）写方补钉
CHAIN_PINS = [
    (1866921024, 7, '558bec568b7508', '序言; esi=能力 fourCC'),
    (1866921031, 38, '81fe75624e417f44745c81fe756248417f14745281fe75624541744a81fe756247417442eb62', 'cmp 链一：{ANbu,AHbu,AEbu,AGbu}→0x6f46f4ad；否则 jmp 0x6f46f4cf'),
    (1866921069, 16, '81fe72654841741381fe766e49417552', "'AHer'/'AInv' 比较"),
    (1866921085, 11, '8b81f80100005e5dc21400', "'AInv'→mov eax,[ecx+0x1f8]; ret 0x14"),
    (1866921096, 11, '8b81f00100005e5dc21400', "'AHer'→mov eax,[ecx+0x1f0]; ret 0x14"),
    (1866921107, 26, '81fe6b7461417f28741b81fe75624f41740881fe756255417522', "cmp 链二：'Aatk'/'AObu'/'AUbu'"),
    (1866921133, 11, '8b81f40100005e5dc21400', '建造族→mov eax,[ecx+0x1f4]; ret 0x14'),
    (1866921144, 11, '8b81e80100005e5dc21400', "'Aatk'→mov eax,[ecx+0x1e8]; ret 0x14"),
    (1866921155, 12, '81fe766f6d410f8492000000', "'Amov' 比较; je 0x6f46f561"),
    (1866921167, 21, '8b81e001000081c1dc0100005357230183f8ff746b', '链头读：mov eax,[ecx+0x1e0]; add ecx,0x1dc; and eax,[ecx]; cmp eax,-1; je 未命中'),
    (1866921188, 12, 'e8674cbdff8bf885ff746090', 'call FUN_6f044150（句柄对→记录）; test; je 未命中'),
    (1866921200, 26, '8b47288d4f2423018bdf83f8ff750433ffeb07e8484cbdff8bf8', '逐记录：next 对 [edi+0x24]/[edi+0x28]（双 −1 或 FUN_6f044150 返 0 终止）'),
    (1866921226, 18, 'f64320207406837d1800eb04837d1400742f', '过滤门 [ebx+0x20]&0x20＋实参旗 [ebp+0x18]/[ebp+0x14] 判别'),
    (1866921244, 26, '8b43348bcb8945088b03ff501c837d10007405397508eb023bc6', '标签比对：[ebx+0x34] 或 vt+0x1c() == code；is-a(FUN_6f02fbf0) 兜底'),
    (1866921270, 25, '7420837d0c00740d8bd68bc8e8a906bcff85c0750d85ff75a1', '命中 je 0x6f46f558 / [ebp+0xc] 门 / 续走判别'),
    (1866921291, 13, '85ff75a15f5b33c05e5dc21400', '循环尾 test edi,edi; jne 0x6f46f4f0；未命中 ret 0x14'),
    (1866921304, 9, '5f8bc35b5e5dc21400', '命中：mov eax,ebx; ret 0x14'),
    (1866921313, 11, '8b81ec0100005e5dc21400', "'Amov'→mov eax,[ecx+0x1ec]; ret 0x14"),
    (1866921324, 12, 'cccccccc558bec81ecac0100', '体界 0x6f46f56c CC×12'),
    (1864394368, 13, '558bec568bf18b4d0885c97431', '序言; esi=&句柄对; ecx=对象; test; je 空支'),
    (1864394381, 15, '8b51108b490ce8b80ce3ff85c07422', 'FUN_6f037350 句柄对解引用; test; je 空支'),
    (1864394396, 16, '33c981780c6c67612b0f44c885c97412', "'lga+' 门"),
    (1864394412, 18, '8b411489068b41188946048bc65e5dc20400', '写入站：*pair=[rec+0x14]; pair[1]=[rec+0x18]; mov eax,esi; ret 4'),
    (1864394430, 20, 'c74604ffffffff8bc6c706ffffffff5e5dc20400', '空支：pair[1]=-1; mov eax,esi; *pair=-1; ret 4'),
    (1864394450, 14, 'cccccccccccccccccccccccccccc', '体界 CC×14'),
    (1866915200, 37, '558bec6aff68584f8f6f64a10000000050535657a174a7b66f33c5508d45f464a300000000', '序言＋SEH（scope 表 0x6f8f4f58）'),
    (1866915237, 15, '8bf18b7d08f64720400f85c5020000', 'esi=unit; edi=abil; test byte [abil+0x20],0x40; jne 尾（已置位不重复插入）'),
    (1866915252, 14, '8b078bcfff90e001000085c07429', 'call [abil_vt+0x1e0](abil); test; je 链接段'),
    (1866915266, 14, '8b068bceff901c01000085c0741b', 'call [unit_vt+0x11c](unit); test; je 链接段'),
    (1866915280, 27, '8bcfe83997f6ff8b4df464890d00000000595f5e5b8be55dc20400', '拒绝支：FUN_6f3d7510(abil) 释放; SEH 尾; ret 4'),
    (1866915307, 20, '8b86dc0100008d9edc01000023430483f8ff743f', '链接段：ebx=&unit.head（lea [unit+0x1dc]）; 掩码对 !=-1'),
    (1866915327, 11, '8bcbe84a63bdff85c07434', 'call FUN_6f044150(&head)→旧头记录'),
    (1866915338, 15, '8b50108b480ce83b95bcff85c07425', '旧头记录句柄对解引用 FUN_6f037350'),
    (1866915353, 23, '33c981780c6c67612b0f94c133d285c90f45d085d2740e', "'lga+' 门"),
    (1866915376, 14, '8b42148947248b4218894728eb0e', 'new.next←旧头句柄对 {[rec+0x14],[rec+0x18]}→[abil+0x24]/[abil+0x28]'),
    (1866915390, 14, 'c74728ffffffffc74724ffffffff', '空链支 new.next=-1/-1'),
    (1866915404, 8, '578bcbe82c88d9ff', '链头写入站：push abil; mov ecx,ebx(&head); call FUN_6f206680'),
    (1866915412, 41, '8b078bcfff501c3d75624e417f39744e3d756248417f1274453d75624541743e3d756247417437eb52', "call [abil_vt+0x1c] 取 fourCC；建造族/'AInv' 比较"),
    (1866915453, 30, '3d72654841740f3d766e4941754489bef8010000eb3c89bef0010000eb34', "'AHer'→[unit+0x1f0]=abil / 'AInv'→[unit+0x1f8]=abil（快槽写站）"),
    (1866915483, 52, '3d6b7461417f2074163d75624f4174073d75625541751d89bef4010000eb1589bee8010000eb0d3d766f6d41750689beec010000', "'Aatk'→[unit+0x1e8] / 建造族→[unit+0x1f4] / 'Amov'→[unit+0x1ec]（快槽写站）"),
    (1866915535, 20, '8b078bcfff90b00100008b078bcfff90b4010000', 'call [vt+0x1b0]; call [vt+0x1b4]'),
    (1866915555, 40, '8b86b801000085c0740a506a008bcfe8a9c0f7ff8b86c401000085c0740a506a018bcfe895c0f7ff', '[unit+0x1b8]/[unit+0x1c4]→FUN_6f3e9fa0(abil,0/1,x)'),
    (1866915595, 59, '83bed001000000741d8b078bcfff90d000000085c0740fffb6d00100008bcf6a00e86fc0f7ff8b8ed401000085c9740b8b07518bcfff90bc000000', '[unit+0x1d0]→vt+0xd0 门→FUN_6f3e9fa0; [unit+0x1d4]→call [vt+0xbc]'),
    (1866915654, 69, '83bed801000000743c578d4d08e8e8f9f0ff8b4d08c745fc0000000085c974118b01ffb6d8010000ff90bc0000008b4d08c745fcffffffff85c97409ff490475048b01ff10', '[unit+0x1d8]→FUN_6f37d940→call [vt+0xbc]'),
    (1866915723, 108, '8b078bcfff90d801000085c074288b86bc01000085c0740a506a008bcfe8f3bff7ff8b86c801000085c0740a506a018bcfe8dfbff7ff8b078bcfff90dc01000085c074288b86c001000085c0740a506a008bcfe8bdbff7ff8b86cc01000085c0740a506a018bcfe8a9bff7ff', 'vt+0x1d8/vt+0x1dc 门→[unit+0x1bc]/[unit+0x1c8]/[unit+0x1c0]/[unit+0x1cc]→FUN_6f3e9fa0'),
    (1866915831, 66, '83be58010000007e398b078bcfff90e001000085c0752b8b078bcfff90e401000085c0751d8b078bcfff501c8bf0e8e6d200003bf0750b6a016a008bcfe867bff7ff', '[unit+0x158]>0 支：vt+0x1e0/0x1e4 为 0 ∧ vt+0x1c()==FUN_6f47b310()→FUN_6f3e9fa0(abil,0,1)'),
    (1866915897, 23, '8b4304230383f8ff74368bcbe80661bdff8bf085f67429', '通知环头：掩码对; call FUN_6f044150(&head)'),
    (1866915920, 41, '8b46288d4e2423018bde83f8ff750433f6eb07e8e860bdff8bf08b038bcb57ff90a401000085f675d7', '通知环：next 对; call [node_vt+0x1a4](node,abil)'),
    (1866915961, 20, '8b4df464890d00000000595f5e5b8be55dc20400', 'SEH 尾; ret 4'),
    (1866915981, 6, 'cccccc558bec', '体界 0x6f46e08d CC×6'),
    (1866928416, 16, '56578bf9eb0a8da424000000008d4900', 'push esi; push edi; mov edi,ecx(unit); jmp 0x6f471130'),
    (1866928432, 17, '8b87dc0100002387e001000083f8ff7419', '循环头：掩码对 [unit+0x1e0]&[unit+0x1dc] !=-1'),
    (1866928449, 13, '8d8fdc010000e80430bdff85c0', 'lea ecx,[edi+0x1dc]; call FUN_6f044150; test; je 尾'),
    (1866928462, 12, '740a508bcfe808000000ebd6', 'push eax; mov ecx,edi; call FUN_6f471160(逐头摘除); jmp 循环头'),
    (1866928474, 3, '5f5ec3', 'pop edi; pop esi; ret'),
    (1866928477, 3, 'cccccc', '对齐垫 lea esp,[esp]'),
    (1866928480, 29, '558bec5153578b7d088bd9895dfc85ff0f8446020000f6472008567555', '序言; edi=abil; ebx=unit; test; je 尾; [abil+0x20]&8 已置→跳 0x6f4711d2'),
    (1866928509, 20, '834f20088d8bdc0100008b4104230183f8ff7436', 'or [abil+0x20],8; lea ecx,[unit+0x1dc]; 掩码对'),
    (1866928529, 15, 'e8ba2fbdff8bf085f6742b8d642400', 'call FUN_6f044150(&head)→首记录'),
    (1866928544, 39, '3bf7740b8b168bce57ff92a80100008b46288d4e24230183f8ff740be88f2fbdff8bf085f675d9', '通知环一：node!=abil→call [node_vt+0x1a8](node,abil); next 对'),
    (1866928583, 11, '8b078bcf57ff90a8010000', 'call [abil_vt+0x1a8](abil,abil)'),
    (1866928594, 40, '8b83e00100008db3dc010000230683f8ff0f84d20100008bcee8602fbdff33db85c00f84c1010000', '摘链：eax=[unit+0x1e0]; esi=&unit.head; 掩码对; FUN_6f044150; xor ebx,ebx'),
    (1866928634, 47, '8d9b000000008d48243bc774228bd88b4104230183f8ff0f84a4010000e8342fbdff85c075e05e5f5b8be55dc20400', '查找环：node==abil→0x6f471229；否则 ebx=node; next 对; 未找到 ret 4'),
    (1866928681, 68, '8b4104230185db744b83f8ff7436e8142fbdff85c0742d8b50108b480ce80561bcff85c0741e33c981780c6c67612b0f44c885c9740e8b41148943248b4118894328eb57', '中段摘链：node.next←next.next 句柄对 {[rec+0x14],[rec+0x18]}→[ebx+0x24]/[ebx+0x28]'),
    (1866928749, 16, 'c74328ffffffffc74324ffffffffeb47', '中段空后继：node.next=-1/-1'),
    (1866928765, 71, '83f8ff7435e8c92ebdff85c0742c8b50108b480ce8ba60bcff85c0741d33c981780c6c67612b0f44c885c9740d8b411489068b4118894604eb0dc74604ffffffffc706ffffffff', '链头写站：head←next.next（mov [esi],eax / mov [esi+4],eax）或 head=-1/-1'),
    (1866928836, 81, '8b078bcfff501c3d75624e417f7d0f848e0000003d756248417f240f84810000003d75624541747a3d7562474174738bcfe81662f6ff5e5f5b8be55dc204003d7265484174283d766e49410f859f000000', 'call [abil_vt+0x1c] 取 fourCC；缺省→FUN_6f3d7510(abil) 释放; ret 4'),
    (1866928917, 29, '8b45fc8bcfc780f801000000000000e8e761f6ff5e5f5b8be55dc20400', "'AInv'→[unit+0x1f8]=0（快槽清站）; FUN_6f3d7510(abil); ret 4"),
    (1866928946, 29, '8b45fc8bcfc780f001000000000000e8ca61f6ff5e5f5b8be55dc20400', "'AHer'→[unit+0x1f0]=0; 释放; ret 4"),
    (1866928975, 81, '3d6b7461417f4a742b3d75624f4174073d75625541754e8b45fc8bcfc780f401000000000000e89661f6ff5e5f5b8be55dc204008b45fc8bcfc780e801000000000000e87961f6ff5e5f5b8be55dc20400', "建造族→[unit+0x1f4]=0; 'Aatk'→[unit+0x1e8]=0; 释放; ret 4"),
    (1866929056, 36, '3d766f6d41750d8b45fcc780ec010000000000008bcfe85561f6ff5e5f5b8be55dc20400', "'Amov'→[unit+0x1ec]=0; FUN_6f3d7510(abil); ret 4"),
    (1866929092, 12, 'cccccccccccccccccccccccc', '体界 0x6f4713c4 CC×12'),
    (1869018420, 76, '8d45e450c745e8ffffffffc745e4ffffffffc745ec00000000e89edf9dff8d45e88bce50e893df9dff8d45ec8bce50e858df9dfff30f7e45e48bce8b45ec660fd683dc0100008983e4010000', '存档读回：本地 {−1,−1,0} 初始化＋三次流读（FUN_6f04d4f0×2/FUN_6f04d4c0）→movq [unit+0x1dc],{−1,−1}＋[unit+0x1e4]=0'),
    (1868839240, 70, 'c786c001000000000000c786c401000000000000c786c801000000000000c786cc01000000000000c786d001000000000000c786d401000000000000c786d801000000000000', 'ctor 清零段 [unit+0x1c0..0x1d8]=0'),
    (1868839310, 10, 'c786e401000000000000', '[unit+0x1e4]=0'),
    (1868839320, 10, 'c786e0010000ffffffff', 'W0 链头高字 mov [unit+0x1e0],-1'),
    (1868839330, 10, 'c786dc010000ffffffff', 'W0 链头低字 mov [unit+0x1dc],-1'),
    (1868839340, 20, 'c786e401000000000000c786fc01000000000000', '[unit+0x1e4]=0（重复清零）＋[unit+0x1fc]=0'),
    (1869098811, 60, 'c781d8010000ffffffffc781dc01000000000000c781e001000000000000c781e4010000ffffffffc781e801000000000000c781ec01000000000000', 'CUnitDatabase 自身 +0x1d8..+0x1f4 清零/−1（含 +0x1dc/+0x1e0=0·非链头语义）'),
]

CHAIN_GROUPS = [
    (19, 'TK FUN_6f46f440 FindAbility'),
    (6, 'TK FUN_6f206680 句柄对赋值原语'),
    (25, 'TK FUN_6f46dd80 Unit_InsertAbil（E-0310:35 join）'),
    (6, 'TK FUN_6f471120 全摘环（逐头摘除）'),
    (16, 'TK FUN_6f471160 Unit_RemoveAbility_core（E-0310:36 join）'),
    (1, 'TK FUN_6f66f310 存档流装载体（E-0340:143 join）链头重置站'),
    (5, 'TK FUN_6f643580 CUnit ctor（E-0340:102 join）链头初值站'),
    (1, 'TK FUN_6f682b00 CUnitDatabase ctor（E-0340:143 join）自身字段（非 CUnit 链头）'),
]

# 链原语 E8/E9 全 .text 调用站：值＝站表（≤64 站）或 (站数, 站表 sha256 前 16)
CHAIN_CALLERS = {
    0x6f206680: [1864757196, 1864757713, 1866311821, 1866312014, 1866327611, 1866327699, 1866327788, 1866385759, 1866387808, 1866401409, 1866428290, 1866436701, 1866495119, 1866503226, 1866513754, 1866513862, 1866573887, 1866574631, 1866575925, 1866915407, 1866952149, 1866992902, 1866993086, 1867398685, 1867492900, 1867597333, 1867825154, 1867825184, 1867834354, 1868110119, 1868110727, 1868394594, 1868394704, 1868420956, 1868439872, 1868617470, 1868712819, 1868797990, 1868965504, 1869038978, 1869039030, 1869045209, 1869045253, 1869078964, 1869270544, 1871236190, 1871259009, 1871286467, 1871292901, 1871293892, 1871313085, 1871313122, 1871323637, 1871323653, 1871332242, 1871335157, 1871356158, 1871359831, 1871363827, 1871363841, 1871364167, 1871366516, 1871366537],
    0x6f46dd80: [1866302226, 1866303505, 1866306278, 1866311147, 1866311234, 1866457782, 1866457849, 1866495110, 1866586705, 1866820877, 1866820907, 1866915990, 1866926229, 1866930400, 1866930671, 1866930907, 1867397708, 1867397804, 1867443426, 1867698091, 1867709735, 1867711351, 1867916736, 1867917024, 1867917171, 1868034134, 1868034233, 1868034809, 1868035634, 1868071726, 1868246131, 1868587496, 1868904623, 1868904846, 1868904993, 1868905078, 1868905506, 1868905830, 1868906614, 1868906689, 1869008720, 1869008838, 1869009030, 1869009119, 1869009203, 1869009295, 1869009350, 1869009651, 1869009815, 1869009981, 1869010089, 1869081922],
    0x6f46f440: (937, '6da5e45b6feb9e4e'),
    0x6f471120: [1869081283],
    0x6f471160: (211, 'a70e245ec22c8ded'),
    0x6f643580: [1868970081, 1868977800],
    0x6f66f310: [],
    0x6f682b00: [1868820891, 1869002911],
}

# 单位带内 disp32/imm32 0x1dc/0x1e0 写形候选全表（含未对齐票）：(带序, disp) → [(站, 访问, 文本, 对齐票)]
BANDS = [(0x6f46d000, 0x6f472000, 'unit-0x6f46-0x6f47 带'), (0x6f643000, 0x6f6c1000, 'unit-0x6f64-0x6f6c 带')]
BAND_WANT = {
    (0, 476): [],
    (0, 480): [],
    (1, 476): [(1868839330, 'W', 'mov dword ptr [esi + 0x1dc], 0xffffffff', False), (1868887384, 'W', 'mov dword ptr [ebx + 0x1dc], eax', True), (1869018482, 'W?', 'movq qword ptr [ebx + 0x1dc], xmm0', True), (1869098821, 'W', 'mov dword ptr [ecx + 0x1dc], 0', False), (1869104115, 'W', 'mov dword ptr [ecx + 0x1dc], 0', True), (1869350905, 'W', 'mov dword ptr [esi + 0x1dc], 0', False)],
    (1, 480): [(1868839320, 'W', 'mov dword ptr [esi + 0x1e0], 0xffffffff', False), (1868888878, 'W', 'mov dword ptr [ebx + 0x1e0], eax', True), (1869098831, 'W', 'mov dword ptr [ecx + 0x1e0], 0', False), (1869104125, 'W', 'mov dword ptr [ecx + 0x1e0], 0', True), (1869350825, 'W', 'mov dword ptr [esi + 0x1e0], 0', True)],
}


if __name__ == '__main__':
    rc = main()
    summary = '\n'.join(LINES) + '\n'
    if '--write' in sys.argv:
        os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
        with open(SUMMARY_PATH, 'w', encoding='utf-8', newline='\n') as f:
            f.write(summary)
        h = hashlib.sha256(summary.encode('utf-8')).hexdigest()
        print(f'--write summary -> {SUMMARY_PATH} sha256 {h}')
    elif '--check' in sys.argv:
        h = hashlib.sha256(summary.encode('utf-8')).hexdigest()
        if os.path.exists(SUMMARY_PATH):
            with open(SUMMARY_PATH, 'r', encoding='utf-8', newline='') as f:
                old = f.read()
            same = hashlib.sha256(old.encode('utf-8')).hexdigest() == h
            print(f'--check sha256 {h} same={same}')
            if not same:
                rc = 2
        else:
            print(f'--check summary missing ({SUMMARY_PATH})')
            rc = 2
    sys.exit(rc)
