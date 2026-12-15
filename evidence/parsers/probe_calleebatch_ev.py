#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
CALLEEBATCH-EV R401 探针（battle 台账 R401·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔桥冷〕；--write 双跑同哈希）。

来源注记：本探针消化死窗 TIMER-CLAMP-W 留盘未跟踪件 CTARGET-TAIL-EV3
（probe_ctarget_tail_ev3.py 61 钉）——钉值经本窗重跑自证（--check 61/0 同哈希
1703978c…）后归档入本窗探针；两处勘正＋两处本窗增强：
  勘正一：FUN_6f0385c0「恒零」在库已定谳（e0211 增补Z-3 §Z-3§3 L1288/L1319，
    Z-2§7 条件面已收窄退役）——留盘件「e0211:1181 勘误候选」框架销案，
    1181 系 Z-2 历史段文本；本窗字节复核降为 join。
  勘正二：S3 枚举注册形锚 E-ID＝e0264:581（FUN_6f18e490([0x6fbed148],名,值)
    attack=6·"attack" 第三站 0x6f6a6f56 ∈ populate FUN_6f6a6f50），留盘件误写 e0210。
  增强一：S9 增天真映射假值成因复现钉（.data off≥rsz 越界读落 .reloc raw 区
    ＝R400「静态=0x343833db」精确成因）。
  增强二：S10 全部 rel32 call/jmp 靶脚本化解析断言（口算禁令）。

消费面＝CTARGET-TAIL-EV2 R400 沿留 ①③④：
  ① 新 callee 业务名批量（Position/CControl 域·效果域·注册表访问器对·模型域·
     重验族·realize 族·set/get 原语族）——在库名命中即引＋未名体零桥逐体转录定名。
  ③ 0x1160 事件 id 常量语义＝'orp^' 观测域记录 dword2（id 槽）取值（CTriggerWar3
     slot8 上报 16B 模板 [+8]=0x1160〔kind='gfl`'·variant 2/1〕静态模板双枚字节复核；
     CGhostImage slot8 以 0x1160 作 FUN_6f03c180 非零门参·不入记录）。
  ④ [0x6fbed398]＝InstanceGenerator<CGhostImage> 静态单例槽（.data BSS 零填充区·
     唯一写站 0x6f0176f6 写生成器 vt 0x6fa50c68·FUN_6f6bd0b0=5B 地址 getter·R400
     「静态=0x343833db」＝.data 越界读落 .reloc 假值〔SHOREBAND-EV 同款坑〕勘误候选）。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 REA job。
"""

import sys
import os
import io
import struct
import hashlib

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')

GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
EXPECTED_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'calleebatch-ev-20261216.txt')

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


def load_pe(path):
    data = open(path, 'rb').read()
    pe_off = struct.unpack_from('<I', data, 0x3C)[0]
    nsec = struct.unpack_from('<H', data, pe_off + 6)[0]
    opt_sz = struct.unpack_from('<H', data, pe_off + 20)[0]
    img_base = struct.unpack_from('<I', data, pe_off + 24 + 28)[0]
    secs = []
    for i in range(nsec):
        o = pe_off + 24 + opt_sz + i * 40
        vsz, rva, rsz, raw = struct.unpack_from('<IIII', data, o + 8)
        secs.append((img_base + rva, vsz, raw, rsz))
    return data, secs, pe_off, opt_sz


DATA, SECS, PE_OFF, OPT_SZ = load_pe(GAME_DLL)


def rd_raw(va, n):
    """File-visible bytes only (BSS zero-fill region returns b'')."""
    for sva, vsz, raw, rsz in SECS:
        if sva <= va < sva + vsz:
            off = va - sva
            if off >= rsz:
                return b''
            return DATA[raw + off:raw + off + n]
    return b''


def cstr(va, cap=64):
    s = rd_raw(va, cap)
    if not s:
        return None
    z = s.find(b'\x00')
    return s[:z].decode('ascii', 'replace')


def pin(va, n, expect_hex, label):
    got = rd_raw(va, n)
    check(got is not None and got.hex() == expect_hex,
          f'{label} @0x{va:08x} = {got.hex() if got else "BSS/None"}')


def pin_imm32(va, expect, label):
    b = rd_raw(va, 4)
    got = struct.unpack_from('<I', b, 0)[0] if len(b) == 4 else None
    check(got == expect, f'{label} @0x{va:08x} imm32 = {hex(got) if got is not None else "BSS/None"}')


def pin_u32(va, expect, label):
    b = rd_raw(va, 4)
    got = struct.unpack_from('<I', b, 0)[0] if len(b) == 4 else None
    check(got == expect, f'{label} @0x{va:08x} dword = {hex(got) if got is not None else "BSS/None"}')


def s32(x):
    return x - 0x100000000 if x >= 0x80000000 else x


def pin_call(va, expect_target, label):
    """E8 rel32 站靶解析断言（脚本计算·口算禁令）。"""
    b = rd_raw(va, 5)
    ok = len(b) == 5 and b[0] == 0xE8
    tgt = va + 5 + s32(struct.unpack_from('<I', b, 1)[0]) if ok else None
    check(ok and tgt == expect_target,
          f'{label} @0x{va:08x} rel32 -> {hex(tgt) if tgt is not None else "BSS/None"} (期望 {hex(expect_target)})')


def pin_jmp_thunk(va, add_imm, expect_target, label):
    """thunk：push ebp/mov ebp,esp/add ecx,imm/pop ebp/jmp rel32 靶解析断言。"""
    b = rd_raw(va, 16)
    ok = len(b) == 16 and b[3] == 0x81 and b[4] == 0xC1
    imm = struct.unpack_from('<I', b, 5)[0] if ok else None
    idx = b.find(b'\x5d\xe9')
    tgt = va + idx + 1 + 5 + s32(struct.unpack_from('<I', b, idx + 2)[0]) if ok and idx >= 0 else None
    check(ok and imm == add_imm and tgt == expect_target,
          f'{label} @0x{va:08x} add ecx,{imm:#x} jmp -> {hex(tgt) if tgt is not None else "BSS/None"} (期望 {hex(expect_target)})')


def main():
    say('== CALLEEBATCH-EV R401 摘要（真字节直读·零桥）==')
    say('来源＝死窗 TIMER-CLAMP-W 留盘件 CTARGET-TAIL-EV3 钉值消化·本窗重跑自证（勘正二·增强二见档头注记）')
    check(hashlib.sha256(DATA).hexdigest() == EXPECTED_SHA,
          f'Game.dll sha256 = {EXPECTED_SHA}')

    say('')
    say('## S1 Position/CControl 域七体')
    pin(0x6f0385c0, 6, '33c0c20400cc', 'S1 FUN_6f0385c0 全体=恒 0 空桩（xor eax,eax; ret 4·2 条）'
        '——e0178:55「空体（return 0）」＋e0211 增补Z-3§3「恒零体（无条件）」在档 join·字节复核'
        '（留盘件「e0211:1181 勘误候选」销案：1181 系 Z-2 历史段·Z-3 L1319 已登记勘正）')
    pin(0x6f0384d0, 8, '558bec8b01ff7508', 'S1 FUN_6f0384d0 head（CAgent slot9 基体·e0178:56「转发壳→虚调槽10」）')
    pin(0x6f0384f0, 8, '33c0c20400cccccc', 'S1 FUN_6f0384f0 全体（CAgent slot10 基体·e0178:57「空体 return 0」）')
    pin(0x6f0390d0, 8, '558bec6aff683800', 'S1 FUN_6f0390d0 head（CAgent slot14 基体·e0178:59「重销毁带」＝虚调槽18+引用释放族）')
    pin(0x6f038c60, 8, '558bec6aff68e0ff', 'S1 FUN_6f038c60 head（CAgent slot15 基体·e0178:60「广播遍历带」＝虚调槽19+FUN_6f04d4f0+FUN_6f037be0）')
    pin(0x6f03c180, 8, '558bec83ec30a174', 'S1 FUN_6f03c180 head（SEH·0x30 栈帧）')
    pin(0x6f03b720, 8, '558bec568b750856', 'S1 FUN_6f03b720 head（位置读取原语·e0264/e0250 在档名·本批 join 引用）')

    say('')
    say('## S2 效果域三体（e0264 增补在档名·字节复核）')
    pin(0x6f339400, 8, '558bec83ec088bc2', 'S2 FUN_6f339400 head（外观[\'shadowOffset\'] 节点取值 {+0x80,+0x84}）')
    pin(0x6f339470, 8, '558bec83ec088bc2', 'S2 FUN_6f339470 head（外观[\'shadowSize\'] 节点取值 {+0x88,+0x8c}）')
    pin(0x6f326210, 8, 'ba58a9986fe8060e', 'S2 FUN_6f326210 head（影名节点取值＝配置对象+0x4c）')

    say('')
    say('## S3 注册表惰建访问器对（0x6f6a7760/0x6f6a7700＝R400「弹道带」读法未证注记）')
    pin(0x6f6a7760, 10, 'a144d1be6f85c07519b9', 'S3 FUN_6f6a7760 head（[0x6fbed144] 惰建访问器）')
    pin(0x6f6a7700, 10, 'a148d1be6f85c07519b9', 'S3 FUN_6f6a7700 head（[0x6fbed148] 惰建访问器）')
    pin(0x6f6a7769, 5, 'b950a5956f', 'S3 工厂 ecx=0x6f95a550（静态上下文）')
    pin_call(0x6f6a7778, 0x6f6a74c0, 'S3 populate 调用（0x6fbed144 臂）')
    pin_call(0x6f6a7718, 0x6f6a6f50, 'S3 populate 调用（0x6fbed148 臂）')
    say('  S3 定谳＝两体＝[0x6fbed144]/[0x6fbed148] 双注册表惰建访问器对'
        '（FUN_6f18e390 工厂·populate FUN_6f6a74c0/6f6a6f50·R400「弹道带查询链」称谓未证维持）；'
        '[0x6fbed148]＝e0264:581 枚举表注册形在档（FUN_6f18e490([0x6fbed148],名,值)·"attack"=6·'
        '第三站 0x6f6a6f56 ∈ populate FUN_6f6a6f50）·e0265:25 音频链经过点（6f6a7730→6f6a7760→'
        '6f6a7700→FUN_6f33def0）。〔留盘件引用 E-ID 勘正：e0210→e0264〕')

    say('')
    say('## S4 模型域三体（e0279 序列化对在档名）')
    pin(0x6f186330, 8, '558bec6aff6878b9', 'S4 FUN_6f186330 head（CSpriteUber 存档序列化/设侧·e0279 对档）')
    pin(0x6f185d80, 8, '558bec6aff6801b9', 'S4 FUN_6f185d80 head（CSpriteUber 反序列化/装侧·e0279 对档）')
    pin(0x6f185a10, 8, '558bec8b0183ec0c', 'S4 FUN_6f185a10 head（0xc 栈帧·edx=&out12B）')
    pin(0x6f185a1f, 3, 'ff503c', 'S4 call [vt+0x3c]（slot15 位置原语）')
    pin(0x6f185a22, 4, 'f30f7e00', 'S4 movq xmm0,[eax]（结果 12B 前段）')
    pin(0x6f185a26, 4, '660fd606', 'S4 movq [esi],xmm0（out 前 8B）')
    pin(0x6f185a2a, 3, '8b4008', 'S4 mov eax,[eax+8]（out+8）')
    say('  S4 FUN_6f185a10＝模型对象 vt slot15 位置三元组 out 读原语（12B {+0/+4/+8}→edx 出参·ret）')

    say('')
    say('## S5 重验族四体')
    pin(0x6f6bcb00, 10, '558bec83ec3c568bf18d', 'S5 FUN_6f6bcb00 head（SEH·0x3c 栈帧·状态机步进体）')
    pin(0x6f6bcb0e, 5, '8d4e30e80a', 'S5 lea ecx,[esi+0x30]+call FUN_6f03b720')
    pin(0x6f6bcb4e, 6, 'c74640fdffff', 'S5 mov [esi+0x40],-3（−1 态 arg1==0 臂状态写回）')
    pin(0x6f6bcb75, 10, '66854648742cf30f1045', 'S5 test word[esi+0x48],0x400（bit10 持有挂接旗·R400 对合）')
    say('  S5 FUN_6f6bcb00＝CGhostImage 位置/效果状态机步进体（[esi+0x40] 哨兵 −3/−2/−1 三臂·'
        'Position 三向量入局·效果应用 FUN_6f6a2090/FUN_6f3265c0·状态写回；R400「复位」称谓=逐支行为）；'
        'FUN_6f635bd0＝vt slot92 读 −4 哨兵门→slot93 设 arg 体（20B）；FUN_6f635bb0＝[ecx+0x38] −4 门+直写体（12B）；'
        'FUN_6f76f010＝两跳包装（push ecx→FUN_6f771060→FUN_6f7367c0·5B+尾自清·深层 callee 名沿留）')
    pin(0x6f635bd0, 8, '558bec568bf18b06', 'S5 FUN_6f635bd0 head（vt slot92 读门）')
    pin(0x6f635bde, 4, '83f8fc74', 'S5 cmp eax,-4（−4 哨兵门）')
    pin(0x6f635bb0, 8, '558bec837938fc74', 'S5 FUN_6f635bb0 head（[ecx+0x38] −4 门）')
    pin(0x6f76f010, 15, '51e84a2000008bc8e8a377fcffc3cc', 'S5 FUN_6f76f010 全体（两跳包装+int3）')

    say('')
    say('## S6 realize 族五体')
    pin_jmp_thunk(0x6f275ee0, 0x1c4, 0x6f275d90, 'S6 FUN_6f275ee0 thunk（add ecx,0x1c4→同靶）')
    pin_jmp_thunk(0x6f275ed0, 0x1e8, 0x6f275d90, 'S6 FUN_6f275ed0 thunk（add ecx,0x1e8→同靶）')
    pin(0x6f271290, 10, '558bec6aff6808d08c6f', 'S6 FUN_6f271290 head（SEH realize 族配套体·[0x6fbe4238]+word+0x28）')
    pin(0x6f1c8d30, 16, '558bec8b4508538bd956578bf08b7b08', 'S6 FUN_6f1c8d30 head（TRef 数组段批量释放体）')
    say('  S6 FUN_6f326ba0＝"Sync remove dead" 选集死清日志（e0250:1690 在档名·引用即闭）；'
        'FUN_6f275ee0/ed0＝两容器（+0x1c4/+0x1e8）快照清 thunk 对（同靶 FUN_6f275d90·e0250:1666 '
        '「6f275ed0(EDI,&snap 16B 清)」:189「FUN_6f275d90 快照」在档）；FUN_6f1c8d30＝[ebx+8] 槽阵 [arg..count) '
        '逐项 dec+vt slot0 析构（e0250/e0335「容量保障」语境 join）。')

    say('')
    say('## S7 set/get 原语族（流对象 {+8 游标,+0xc 界,+0x10 位置}·界检 FUN_6f04d310）')
    pin(0x6f04e050, 14, '558bec568bf18b4608578d7e088b', 'S7 FUN_6f04e050 head（+2 字节=word 写·slot14 word[+0x48/+0x4a] 臂·e0219:45「写 u16 原语」在档）')
    pin(0x6f04e1d0, 14, '558bec568bf18b4608578d7e088b', 'S7 FUN_6f04e1d0 head（+4=dword 写·e0210:51/e0250「写原语」在档）')
    pin(0x6f04e110, 14, '558bec568bf18b4608578d7e088b', 'S7 FUN_6f04e110 head（dword 写·+0x54/+0x58/+0x5c 臂）')
    pin(0x6f04e0b0, 14, '558bec568bf18b4608578d7e088b', 'S7 FUN_6f04e0b0 head（dword 写·+0x40 臂）')
    pin(0x6f04e170, 14, '558bec568bf18b4608578d7e088b', 'S7 FUN_6f04e170 head（dword 写·slot18 +0x20/+0x24 臂）')
    pin(0x6f04d420, 10, '558bec568bf16a02ff76', 'S7 FUN_6f04d420 head（push 2=word 读·e0210:51「read word」在档）')
    pin(0x6f04d490, 10, '558bec568bf16a04ff76', 'S7 FUN_6f04d490 head（push 4=dword 读·e0231「双 dword 读」在档）')
    pin(0x6f04d4f0, 10, '558bec568bf16a04ff76', 'S7 FUN_6f04d4f0 head（push 4=dword 读·e0210:51「read dword」/e0250「流读」在档）')
    pin(0x6f04d460, 10, '558bec568bf16a04ff76', 'S7 FUN_6f04d460 head（dword 读·游标推进出参形 A）')
    pin(0x6f04d4c0, 10, '558bec568bf16a04ff76', 'S7 FUN_6f04d4c0 head（dword 读·游标推进出参形 B）')
    pin(0x6f04d466, 4, '6a04ff76', 'S7 读原语 push N 头（界检 FUN_6f04d310）')

    say('')
    say('## S8 ③0x1160 事件 id 常量语义')
    pin(0x6f975400, 16, '6f72705e676c66606011000002000000',
        'S8 CTriggerWar3 slot8 上报 16B 模板 A＝{\'orp^\',\'gfl`\',0x1160,2}（e0211:183/1181 在档·字节复核）')
    pin(0x6f9753f0, 16, '6f72705e676c66606011000001000000',
        'S8 模板 B＝{\'orp^\',\'gfl`\',0x1160,1}（两模板仅 +0xc 异）')
    pin(0x6f6bcd20, 10, '558bec5357ff75088bd9', 'S8 CGhostImage slot8 体 FUN_6f6bcd20 head（vt slot8=0x6f6bcd20）')
    pin(0x6f6bcd31, 5, '6860110000', 'S8 push 0x1160（FUN_6f03c180 arg2 门参）')
    pin_call(0x6f6bcd2a, 0x6f0385c0, 'S8 call FUN_6f0385c0（恒 0 空桩·seq 基位）')
    pin_call(0x6f6bcd3f, 0x6f03c180, 'S8 call FUN_6f03c180（\'orp^\'+\'sop`\' 记录装配上报）')
    pin(0x6f03c1ca, 10, 'c745d06f72705ec745d4', 'S8 FUN_6f03c180 记录 +0=\'orp^\'/+4=\'sop`\' imm 写')
    pin_call(0x6f03c1f2, 0x6f043dd0, 'S8 call FUN_6f043dd0（E-0211 上报体·引用即闭）')
    say('  S8 定谳＝0x1160＝\'orp^\' 观测域记录 dword2（id 槽）取值：CTriggerWar3 slot8 上报'
        ' 16B 静态模板 [+8]=0x1160（kind=\'gfl`\'·variant 2/1 双枚）；CGhostImage slot8 以 0x1160 '
        '作 FUN_6f03c180 非零门参（arg2 门·不入记录·其记录 +8=2/+0xc=[0x6fb59478]）。'
        '\'orp^\' 域业务语义＝e0211:183「观测/上报域，语义未证沿留」同沿留——静态可证边界止于'
        ' 0x11xx 段 id 常量同值两域。')

    say('')
    say('## S9 ④[0x6fbed398]＝InstanceGenerator<CGhostImage> 静态单例槽')
    secinfo = None
    for sva, vsz, raw, rsz in SECS:
        if sva <= 0x6fbed398 < sva + vsz:
            secinfo = (hex(sva), vsz, rsz, 0x6fbed398 - sva)
    check(secinfo is not None and secinfo[3] >= secinfo[2],
          f'S9 0x6fbed398 ∈ .data BSS 零填充区（sec={secinfo[0]} off={secinfo[3]:#x} ≥ raw={secinfo[2]:#x}）'
          '＝R400「静态=0x343833db」系 .data 越界读假值（SHOREBAND-EV 同款坑·runtime 0 起构造）')
    # 本窗增强一：假值成因精确复现（天真映射忽略 rsz 界→落 .reloc raw 区）
    naive_off = None
    for sva, vsz, raw, rsz in SECS:
        if sva <= 0x6fbed398 < sva + vsz:
            naive_off = raw + (0x6fbed398 - sva)
    nb = DATA[naive_off:naive_off + 4] if naive_off is not None else b''
    naive_val = struct.unpack_from('<I', nb, 0)[0] if len(nb) == 4 else None
    in_reloc = any(raw <= naive_off < raw + rsz for sva, vsz, raw, rsz in SECS
                   if sva == 0x6fbfd000)
    check(naive_val == 0x343833db and in_reloc,
          f'S9 天真映射文件位 0x{naive_off:#x} 字节={nb.hex()}→imm32={hex(naive_val) if naive_val is not None else "?"}'
          '（落 .reloc raw 区）＝R400「0x343833db」假值成因精确复现（增强一）')
    pin(0x6f0176f6, 10, 'c70598d3be6f680ca56f', 'S9 唯一写站 mov [0x6fbed398],0x6fa50c68（生成器 vt 直写·动态初始化）')
    pin(0x6f6bd0b0, 5, 'b898d3be6f', 'S9 FUN_6f6bd0b0 全体=mov eax,0x6fbed398; ret（5B 地址 getter·slot25 表项址惯形）')
    pin(0x6f6bda40, 5, '6898d3be6f', 'S9 push 0x6fbed398（生成器地址实参站）')
    pin_u32(0x6fa50c64, 0x6facaa90, 'S9 vt 0x6fa50c68 前 dword=COL 0x6facaa90')
    check(cstr(0x6fbb2784 + 8, 48).startswith('.?AV?$InstanceGenerator@VCGhostImage@@@@'),
          'S9 COL 0x6facaa90→TD 0x6fbb2784＝InstanceGenerator<CGhostImage>（RTTI 名自证）')
    pin_u32(0x6fa50c74, 0x6facaa3c, 'S9 对照 CGhostImage vt 0x6fa50c78 前 dword=COL 0x6facaa3c（TD CGhostImage·R398 在档）')

    say('')
    say('## S10 rel32 靶解析断言全集（增强二·口算禁令）')
    pin_call(0x6f6bcd2a, 0x6f0385c0, 'S10 CGhostImage slot8 call1')
    pin_call(0x6f6bcd3f, 0x6f03c180, 'S10 CGhostImage slot8 call2')
    pin_call(0x6f03c1f2, 0x6f043dd0, 'S10 FUN_6f03c180 上报体 call')
    pin_call(0x6f6a7778, 0x6f6a74c0, 'S10 0x6fbed144 臂 populate')
    pin_call(0x6f6a7718, 0x6f6a6f50, 'S10 0x6fbed148 臂 populate')
    pin_call(0x6f76f011, 0x6f771060, 'S10 FUN_6f76f010 第一跳')
    pin_call(0x6f76f018, 0x6f7367c0, 'S10 FUN_6f76f010 第二跳')
    pin_jmp_thunk(0x6f275ee0, 0x1c4, 0x6f275d90, 'S10 realize thunk +0x1c4')
    pin_jmp_thunk(0x6f275ed0, 0x1e8, 0x6f275d90, 'S10 realize thunk +0x1e8')

    say('')
    say('## S11 R402①FUN_6f6bcb00 全转录闭（extent [0x6f6bcb00,0x6f6bcc61)·104 条·ret 8）')
    pin(0x6f6bcb28, 26, '8b464083f8fd0f84a300000083f8fe742383f8ff0f8517010000',
        'S11 三哨兵分派（[esi+0x40] cmp −3 je/cmp −2 je/cmp −1 jne·余值直退）')
    pin(0x6f6bcb4d, 9, '5fc74640fdffffff5e',
        'S11 −1 态 arg1==0 臂＝pop edi→[esi+0x40]:=−3→pop esi（无效果施加·直接降态）')
    pin(0x6f6bcb5c, 15, '8b7d0885ff740a837d0c000f84ec00',
        'S11 −2 态门＝arg1==0 或 arg2≠0 才施加（arg1≠0∧arg2==0 无写回退出）')
    pin(0x6f6bcbd7, 12, '8b7d0885ff7505397d0c7476',
        'S11 −3 态门＝arg1≠0 或 arg2≠0 才施加（全零无写回退出）')
    pin(0x6f6bcbe6, 11, 'b800040000668546487429',
        'S11 −3 支 bit10 门站（mov eax,0x400; test word[esi+0x48],ax·与 −2 支同构双站）')
    pin(0x6f6bcc4c, 10, '33c085ff0f95c083c0fd',
        'S11 尾段状态写回＝[esi+0x40]:=(arg1≠0?−2:−3)（setne+add −3 形）')
    pin(0x6f6bcc59, 8, '5f5e8be55dc20800',
        'S11 无写回退出臂（pop edi/pop esi/mov esp,ebp/pop ebp/ret 8）＝extent 尾 0x6f6bcc61')
    pin_call(0x6f6bcb9d, 0x6f6a2090, 'S11 −2 支 bit10 开侧施加')
    pin_call(0x6f6bcba7, 0x6f3265c0, 'S11 −2 支 bit10 关侧名查')
    pin_call(0x6f6bcc13, 0x6f6a2090, 'S11 −3 支 bit10 开侧施加')
    pin_call(0x6f6bcc1a, 0x6f3265c0, 'S11 −3 支 bit10 关侧名查')
    pin_call(0x6f6bcc47, 0x6f76d720, 'S11 关侧命名效果施加原语（mov ecx,eax 后）')
    say('  S11 定谳＝FUN_6f6bcb00＝CGhostImage 显隐状态机步进体（thiscall esi=this·栈参 (arg1,arg2) ret 8）：'
        '头 FUN_6f03b720([esi+0x30] Position→[ebp-0x18] 12B) 暂存重排 [ebp-0xc/-8/-4]；三分支 −3/−2/−1 门'
        '（全零组合无写回退出两臂）；效果双通道＝bit10 开侧 FUN_6f6a2090(ecx=[esi+0x50],edx=&vec,push arg1)／'
        '关侧 FUN_6f3265c0()→"structureShadow" 命名效果 [obj+0x50]→ecx,eax→0x6f76d720；尾段 [esi+0x40]:='
        '(arg1≠0?−2:−3)；−1 态 arg1==0 臂直写 −3。R400「复位」称谓按逐支行为定谳收档。')

    say('')
    say('## S12 R402①效果双通道业务名＋支撑四点（⑤IG create 体并入）')
    pin(0x6f3265c0, 19, 'ba60a9986fe8560a000085c07501c38b4050c3',
        'S12 FUN_6f3265c0 全体（7 条 ret）＝"structureShadow" 命名效果查找薄壳'
        '（mov edx,名串→FUN_6f327020→返 [eax+0x50]·eax=0 直返）')
    pin(0x6f98a960, 16, '737472756374757265536861646f7700',
        'S12 命名效果串 0x6f98a960 = "structureShadow\\0"（库外新钉·CGhostImage 非持有挂接变体名查源）')
    pin(0x6f6a2090, 8, '558bec83ec0c568b', 'S12 FUN_6f6a2090 head（0xc 栈帧·esi=edx=&vec12B）')
    pin(0x6f6a20be, 7, '5e8be55dc20400', 'S12 FUN_6f6a2090 尾 ret 4·extent 0x6f6a20c3')
    pin(0x6f6a20a8, 3, 'f30f7e', 'S12 movq xmm0,[esi]（12B 向量前 8B 搬运→[ebp-0xc]）')
    pin_call(0x6f6a20b9, 0x6f76d720, 'S12 宿主取得后施加转发（ecx=eax·push [ebp+8]=arg1）')
    pin(0x6f6a67b3, 5, 'a128d1be6f', 'S12 FUN_6f6a67a0 掩码读 [0x6fbed128]（−1 哨兵）')
    pin(0x6f6a67bd, 6, '8b0d20d1be6f', 'S12 FUN_6f6a67a0 表基读 [0x6fbed120]')
    pin(0x6f6a67c5, 3, '8d1440', 'S12 桶索引 lea edx,[eax+eax*2]（12B/桶·[ecx+edx*4]）')
    pin(0x6f6a67f0, 3, '83c138', 'S12 命中臂 add ecx,0x38（条目+0x38=TRef）')
    pin_call(0x6f6a67f3, 0x6f0516f0, 'S12 TRef 读原语（E-0053 ⑤b/E-0094 在档名·引用即闭）')
    pin(0x6f6a67e8, 8, '5f33c05e8be55dc3', 'S12 未命中返 0 臂（pop edi/xor eax/eax=0/epi/ret）')
    pin(0x6f76d720, 24, '558becff75085251e8333900008bc8e8ec63faff5dc20400',
        'S12 0x6f76d720 全体（20B ret 4）＝效果施加共享原语（push [ebp+8]/push edx/push ecx→'
        'FUN_6f771060→mov ecx,eax→0x6f713b20）——FUN_6f76f010 两跳第一跳同体')
    pin_call(0x6f76d728, 0x6f771060, 'S12 施加原语第一跳（与 FUN_6f76f010 第一跳同靶）')
    pin_call(0x6f76d72f, 0x6f713b20, 'S12 施加原语第二跳')
    pin(0x6f327020, 16, '558bec5153568bd98d4dfc57895dfce8', 'S12 FUN_6f327020 head（0x18 栈帧·ebx=ecx）')
    pin(0x6f6bcf30, 16, '558bec6aff68c104936f64a100000000',
        'S12 0x6f6bcf30 head（SEH·0x8 栈帧）＝IG<CGhostImage> create 借出体')
    pin_call(0x6f6bcf56, 0x6f6bd0b0, 'S12 create 首跳＝5B 地址 getter（[0x6fbed398]·S9 join）')
    pin(0x6f6bcf5b, 9, '6afe687027bb6f6a00', 'S12 create 栈参（push −2/push 0x6fbb2770/push 0）')
    pin(0x6f6bcf64, 3, '8d4804', 'S12 lea ecx,[eax+4]（IG+4 分配器槽位）')
    pin_call(0x6f6bcf67, 0x6f04d150, 'S12 CDataAllocator::Allocate 借出（E-0017:36 在档名·引用即闭）')
    pin(0x6f6bcf7b, 11, '85f674078bcee87af9ffff', 'S12 空记录臂（test esi; je+7; mov ecx,esi; call）')
    pin_call(0x6f6bcf81, 0x6f6bc900, 'S12 新记录构造初始化（0x6f6bc900·体级沿留）')
    pin(0x6f6bcf86, 12, '8bc68b4df464890d00000000', 'S12 create 尾（mov eax,esi; fs:[0] 恢复）')
    pin(0x6f6bcf97, 1, 'c3', 'S12 create extent 尾 ret·extent [0x6f6bcf30,0x6f6bcf98)')
    say('  S12 定谳＝效果双通道业务名：bit10 开侧＝FUN_6f6a2090＝效果对象经 FUN_6f6a67a0 双键桶查'
        '（表 {[0x6fbed120] 基,[0x6fbed128] 掩码 −1 哨兵}·桶 12B·条目 {+0=id,+0x14=arg,+0x38=TRef}）'
        '取宿主 TRef→12B 向量转发 0x6f76d720 施加原语（FUN_6f771060→0x6f713b20 两跳·与 FUN_6f76f010 '
        '第一跳同靶）；bit10 关侧＝FUN_6f3265c0 按 "structureShadow" 名串查效果（FUN_6f327020 名查壳）'
        '取 [obj+0x50] 直呼同一施加原语；⑤IG create 借出体 0x6f6bcf30 全形（0x6f6bd0b0 取 [0x6fbed398] '
        'IG 址→IG+4 分配器槽位→FUN_6f04d150(0,0x6fbb2770,−2) CDataAllocator::Allocate 借出→'
        '空记录 0x6f6bc900 构造→返记录）。')
    say('')
    say('== 统计 ==')
    say(f'PASS={PASS} FAIL={FAIL}')
    return FAIL


if __name__ == '__main__':
    rc = main()
    if '--write' in sys.argv:
        with open(SUMMARY_PATH, 'w', encoding='utf-8', newline='\n') as f:
            f.write('\n'.join(LINES) + '\n')
        digest = hashlib.sha256(open(SUMMARY_PATH, 'rb').read()).hexdigest()
        print(f'--write summary -> {SUMMARY_PATH}')
        print(f'sha256 = {digest}')
    if '--check' in sys.argv:
        digest = hashlib.sha256(open(SUMMARY_PATH, 'rb').read()).hexdigest()
        print(f'--check summary sha256 = {digest}')
    sys.exit(1 if rc else 0)
