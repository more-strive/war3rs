#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
CTARGET-TAIL-EV3 R401 探针（battle 台账 R401·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔桥冷〕；--write 双跑同哈希）。

消费面＝CTARGET-TAIL-EV2 R400 沿留 ①③④：
  ① 新 callee 业务名批量（Position/CControl 域·效果域·音频/枚举注册表对·模型域·
     重验族·realize 族·set/get 原语族）——在库名命中即引＋未名体零桥逐体转录定名。
  ③ 0x1160 事件 id 常量语义＝'orp^' 观测域记录 dword2（id 槽）取值（CTriggerWar3
     slot8 上报 16B 模板 [+8]=0x1160〔kind='gfl`'·variant 2/1〕静态模板双枚字节复核；
     CGhostImage slot8 以 0x1160 作 FUN_6f03c180 非零门参·不入记录）。
  ④ [0x6fbed398]＝InstanceGenerator<CGhostImage> 静态单例槽（.data BSS 零填充区·
     构造站 0x6f0176f8 写生成器 vt 0x6fa50c68·FUN_6f6bd0b0=5B 地址 getter·R400
     「静态=0x343833db」＝.data 越界读落 _RDATA 假值〔SHOREBAND-EV 同款坑〕）。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'ctarget-tail-ev3-20261216.txt')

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


def main():
    say('== CTARGET-TAIL-EV3 R401 摘要（真字节直读·零桥）==')
    check(hashlib.sha256(DATA).hexdigest() == EXPECTED_SHA,
          f'Game.dll sha256 = {EXPECTED_SHA}')

    say('')
    say('## S1 Position/CControl 域七体')
    pin(0x6f0385c0, 6, '33c0c20400cc', 'S1 FUN_6f0385c0 全体=恒 0 空桩（xor eax,eax; ret 4·2 条）'
        '——e0178「空体」读法字节证实；e0211:1181「seq_base 语境分派」读法=勘误候选（恒 0 特例）')
    pin(0x6f0384d0, 8, '558bec8b01ff7508', 'S1 FUN_6f0384d0 head（CControl slot9 基体·e0178「转发壳→虚调槽10」）')
    pin(0x6f0384f0, 8, '33c0c20400cccccc', 'S1 FUN_6f0384f0 全体（CControl slot10 基体·e0178「空体 return 0」）')
    pin(0x6f0390d0, 8, '558bec6aff683800', 'S1 FUN_6f0390d0 head（CControl slot14 基体·e0178「重销毁带」＝虚调槽18+引用释放族）')
    pin(0x6f038c60, 8, '558bec6aff68e0ff', 'S1 FUN_6f038c60 head（CControl slot15 基体·e0178「广播遍历带」＝虚调槽19+FUN_6f04d4f0+FUN_6f037be0）')
    pin(0x6f03c180, 8, '558bec83ec30a174', 'S1 FUN_6f03c180 head（SEH·0x30 栈帧）')
    pin(0x6f03b720, 8, '558bec568b750856', 'S1 FUN_6f03b720 head（位置读取原语·e0264/e0250 在档名·本批 join 引用）')

    say('')
    say('## S2 效果域三体（e0264 增补在档名·字节复核）')
    pin(0x6f339400, 8, '558bec83ec088bc2', 'S2 FUN_6f339400 head（外观[\'shadowOffset\'] 节点取值 {+0x80,+0x84}）')
    pin(0x6f339470, 8, '558bec83ec088bc2', 'S2 FUN_6f339470 head（外观[\'shadowSize\'] 节点取值 {+0x88,+0x8c}）')
    pin(0x6f326210, 8, 'ba58a9986fe8060e', 'S2 FUN_6f326210 head（影名节点取值＝配置对象+0x4c）')

    say('')
    say('## S3 枚举注册表访问器对（0x6f6a7760/0x6f6a7700＝R400「弹道带」读法未证注记）')
    pin(0x6f6a7760, 10, 'a144d1be6f85c07519b9', 'S3 FUN_6f6a7760 head（[0x6fbed144] 惰建访问器）')
    pin(0x6f6a7700, 10, 'a148d1be6f85c07519b9', 'S3 FUN_6f6a7700 head（[0x6fbed148] 惰建访问器）')
    pin(0x6f6a7769, 5, 'b950a5956f', 'S3 工厂 ecx=0x6f95a550（静态上下文）')
    pin(0x6f6a7778, 5, 'e843fdffff', 'S3 populate 调用 FUN_6f6a74c0（0x6fbed144 臂）')
    pin(0x6f6a7718, 5, 'e833f8ffff', 'S3 populate 调用 FUN_6f6a6f50（0x6fbed148 臂）')
    say('  S3 定谳＝两体＝[0x6fbed144]/[0x6fbed148] 双枚举注册表惰建访问器对'
        '（FUN_6f18e390 工厂·populate FUN_6f6a74c0/6f6a6f50·R400「弹道带查询链」称谓未证）；'
        '[0x6fbed148]＝e0210 枚举表注册形在档（"attack"=6·FUN_6f18e490([0x6fbed148],名,值)）·'
        'e0265 音频链经过点。')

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
    pin(0x6f275ee0, 11, '558bec81c1c40100005de9', 'S6 FUN_6f275ee0 thunk（add ecx,0x1c4→FUN_6f275d90）')
    pin(0x6f275ed0, 11, '558bec81c1e80100005de9', 'S6 FUN_6f275ed0 thunk（add ecx,0x1e8→同靶 FUN_6f275d90）')
    pin(0x6f271290, 10, '558bec6aff6808d08c6f', 'S6 FUN_6f271290 head（SEH realize 族配套体·[0x6fbe4238]+word+0x28）')
    pin(0x6f1c8d30, 16, '558bec8b4508538bd956578bf08b7b08', 'S6 FUN_6f1c8d30 head（TRef 数组段批量释放体）')
    say('  S6 FUN_6f326ba0＝"Sync remove dead" 选集死清日志（e0250 在档名·引用即闭）；'
        'FUN_6f275ee0/ed0＝两容器（+0x1c4/+0x1e8）快照清 thunk 对（同靶 FUN_6f275d90·e0250 '
        '「6f275ed0(EDI,&snap 16B 清)」在档）；FUN_6f1c8d30＝[ebx+8] 槽阵 [arg..count) '
        '逐项 dec+vt slot0 析构（e0250/e0335「容量保障」语境 join）。')

    say('')
    say('## S7 set/get 原语族（流对象 {+8 游标,+0xc 界,+0x10 位置}·界检 FUN_6f04d310）')
    pin(0x6f04e050, 14, '558bec568bf18b4608578d7e088b', 'S7 FUN_6f04e050 head（+2 字节=word 写·slot14 word[+0x48/+0x4a] 臂）')
    pin(0x6f04e1d0, 14, '558bec568bf18b4608578d7e088b', 'S7 FUN_6f04e1d0 head（+4=dword 写·e0210/e0250「写原语」在档）')
    pin(0x6f04e110, 14, '558bec568bf18b4608578d7e088b', 'S7 FUN_6f04e110 head（dword 写·+0x54/+0x58/+0x5c 臂）')
    pin(0x6f04e0b0, 14, '558bec568bf18b4608578d7e088b', 'S7 FUN_6f04e0b0 head（dword 写·+0x40 臂）')
    pin(0x6f04e170, 14, '558bec568bf18b4608578d7e088b', 'S7 FUN_6f04e170 head（dword 写·slot18 +0x20/+0x24 臂）')
    pin(0x6f04d420, 10, '558bec568bf16a02ff76', 'S7 FUN_6f04d420 head（push 2=word 读·e0231「word 读」在档）')
    pin(0x6f04d490, 10, '558bec568bf16a04ff76', 'S7 FUN_6f04d490 head（push 4=dword 读·e0231「双 dword 读」在档）')
    pin(0x6f04d4f0, 10, '558bec568bf16a04ff76', 'S7 FUN_6f04d4f0 head（push 4=dword 读·e0250「流读」在档）')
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
    pin(0x6f6bcd2a, 5, 'e891b897ff', 'S8 call FUN_6f0385c0（恒 0 空桩·seq 基位）')
    pin(0x6f6bcd3f, 5, 'e83cf497ff', 'S8 call FUN_6f03c180（\'orp^\'+\'sop`\' 记录装配上报）')
    pin(0x6f03c1ca, 10, 'c745d06f72705ec745d4', 'S8 FUN_6f03c180 记录 +0=\'orp^\'/+4=\'sop`\' imm 写')
    pin(0x6f03c1f2, 5, 'e8d97b0000', 'S8 call FUN_6f043dd0（E-0211 上报体·引用即闭）')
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
          '＝R400「静态=0x343833db」系 .data 越界读落 _RDATA 假值（SHOREBAND-EV 同款坑·runtime 0 起构造）')
    pin(0x6f0176f6, 10, 'c70598d3be6f680ca56f', 'S9 唯一写站 mov [0x6fbed398],0x6fa50c68（生成器 vt 直写·动态初始化）')
    pin(0x6f6bd0b0, 5, 'b898d3be6f', 'S9 FUN_6f6bd0b0 全体=mov eax,0x6fbed398; ret（5B 地址 getter·slot25 表项址惯形）')
    pin(0x6f6bda40, 5, '6898d3be6f', 'S9 push 0x6fbed398（生成器地址实参站）')
    pin_u32(0x6fa50c64, 0x6facaa90, 'S9 vt 0x6fa50c68 前 dword=COL 0x6facaa90')
    check(cstr(0x6fbb2784 + 8, 48).startswith('.?AV?$InstanceGenerator@VCGhostImage@@@@'),
          'S9 COL 0x6facaa90→TD 0x6fbb2784＝InstanceGenerator<CGhostImage>（RTTI 名自证）')
    pin_u32(0x6fa50c74, 0x6facaa3c, 'S9 对照 CGhostImage vt 0x6fa50c78 前 dword=COL 0x6facaa3c（TD CGhostImage·R398 在档）')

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
