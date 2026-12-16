#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-CONT-EV 探针（battle 台账 R429·纯取证零码；初取 R427 撞号让号·文件名保初取号＝BATTLE-NEXT-EV probe_battle_next_ev_r421 先例）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔零桥通道〕；--write 双跑同哈希）。

消费面＝R409 沿留⑥（R396 勘误追记一沿留③·R395 沿留②原样接转·R422 沿留④ 现读
顺延第一未闭件·e0213 域静态可闭）：

  ①kind0x100 两发送体臂选条件（0xa0013 vs 0xa0015）＝两臂体同构薄包装字节级＋
    分派核 FUN_6f3a62a0 kind0x100 case 臂选门＋⑦/⑩ 外层劈分（在档 join 站复钉）＋
    第三语境 FUN_6f3a6af0（a0013-only 负结论）：
    - FUN_6f3ae5d0 [0x6f3ae5d0,0x6f3ae65f) 143B/54 条·ret 0x20·尾 call 0x6f69fda0
      （0xa0013 UnitOrderTargetImage2·E-0210 名）＝kind0x100 无光标信息形臂（⑩ join）
    - FUN_6f3ae780 [0x6f3ae780,0x6f3ae80f) 143B/54 条·ret 0x20·尾 call 0x6f6a02b0
      （0xa0015 UnitOrderTargetImageFogged2）＝kind0x100 有光标信息形臂（⑦ join）
    - 两体前 133 字节（call 前）完全同构＝仅尾 call rel32 互异；8 栈参
      {+8 发送者记录→ecx、+0xc 句柄对源→edx、+0x10/+0x14 两 float 参传址、
      +0x18 arg5、+0x1c arg6、+0x20/+0x24 两旗源 dword}→六段位组装 esi→发送体。
    - 分派核 FUN_6f3a62a0（1604B·R395/E-0340:586 join）kind 切换＝[edi+0x14]&0x3ff
      键−2→byte 表 @0x6f3a68f4{0:kind2, 1:kind4/6, 2:kind0x100, 3:其余 251}×
      dword 跳表 @0x6f3a68e4 4 项；kind0x100 case @0x6f3a66a6＝FUN_6f3995d0→
      FUN_6f359d40→[ebp+8] 门选定位族 FUN_6f3bef10/FUN_6f3beeb0→r；r==0→臂选块
      @0x6f3a67a6；r==0x57 特判 @0x6f3a671b；其余非零→释放 [ebp+0xc] 引用并清零
      @0x6f3a672d→二次定位 FUN_6f3bee80 @0x6f3a676c→非零 FUN_6f34fc10 错误提示
      （R422④ join）/零→臂选块。臂选门＝[ebp+8]==0 ∨ [ebp+0xc]==0→a0013（站
      0x6f3a6810·第 5 参=[ebp+0xc] 原值或释放后 0）；两非零→a0015（站 0x6f3a67de·
      第 5 参=&[ebp-0x68]＝FUN_6f685560 attack_context_snapshot 快照缓冲
      [E-0257 join·站 0x6f3a6481 核内构建]）。[ebp+8] 终值＝arg3?FUN_6f635190(arg2):0
      （@0x6f3a6461..74·FUN_6f635190＝非进行局态门 e0264 g1 join）；[ebp+0xc]＝
      arg2＝光标信息对象（头活性门 test byte[+0x20],4 @0x6f3a6358）。
    - 外层劈分（R395 ⑦⑩ 在档 join＋本窗站复钉）：⑦ 0x1a0065 幽灵点击容器
      FUN_6f3a0fd0→a0015 站 {0x6f3a141b, 0x6f3a149e}；⑩ 0x10064 无光标形容器
      FUN_6f3a4af0→a0013 站 {0x6f3a4ded}。
    - 第三语境 FUN_6f3a6af0 [0x6f3a6af0,0x6f3a7098)（宿主 FUN_6f3a09b0 事件跳表
      尾跳站 0x6f3a0a44 E9 进入）kind 切换 byte 表 @0x6f3a70a8{0:{2,6}, 1:{4},
      2:{0x100}, 3:其余 251}×跳表 @0x6f3a7098；kind0x100 case @0x6f3a6f78→
      FUN_6f3bee80 定位→a0013 站 0x6f3a7006（第 5 参=FUN_6f3bee80 返值·命中路 0）
      ＝该路径 kind0x100 恒走 0xa0013 臂（容器内 0x6f3ae780 E8 站零＝负结论）。
  ②0xa0010 回落臂分派条件（R398③ 发送体 caller 面 接续）＝三级链全闭：
    sender 0x6f69ffa0（0xa0010 UnitOrderBasic）→FUN_6f3ae4e0（R398③ 旗组装薄包装·
    唯一 E8 caller 站 0x6f3ae52a join）→FUN_6f375ea0 [0x6f375ea0,0x6f376015)
    373B/129 条·ret 0x14＝0xa0010 直发总装体（唯一 E8 caller 站 0x6f37532e）→
    FUN_6f3752c0（UI 域 realize 总分派体·ret 0x18·6 栈参）：arg3&0x3ff 旗域
    test bl,1 @0x6f375320→bit0→FUN_6f375ea0（0xa0010 直发臂）/test 0x280 @
    0x6f375344→FUN_6f376020/test 0x18 @0x6f375375→FUN_6f375100/否则 kind 切换
    （byte 表 @0x6f375400{0:{2,4,6,0x100}, 1:{0x20}, 2:其余 250}×跳表 @0x6f3753f4）
    →FUN_6f377a50/FUN_6f377960。FUN_6f3752c0 唯一 E8 caller 谱＝6 站六容器；
    FUN_6f375ea0 体＝FUN_6f398520→[+0x3c8]→FUN_6f398950 按钮记录→查询类
    FUN_6f276490/6f276040→非零 FUN_6f34fc10 错误提示返 0/零→arg3 bit14→选中单位
    FUN_6f2725e0→FUN_6f673620（AutoCastButtonClick 真身主·R415 档）→旗 3 位组装
    →FUN_6f3ae4e0 站 0x6f376002→返 1。UI 域带下游不触网发族负结论＝FUN_6f377a50
    call 谱零核/零臂/零发送体引用＋三 setter 纯置位（this+0x18/0x20/0x28）。
    分派核 caller 全谱＝6 站六容器（R395 4 站 join＋新 2 站 FUN_6f39a0e0/
    FUN_6f3a5e20·后者 14B 适配薄壳）。全族十函数 E8/E9/imm32 全 .text 普查＝
    零 imm32 间接引用（纯直调族）。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'battle-cont-ev-r427.txt')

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
    else:
        FAIL += 1
        say(f'[FAIL] {msg}')


def pin(data, va, expected_hex, msg):
    b = rd(data, va, len(expected_hex) // 2)
    check(b == bytes.fromhex(expected_hex), f'{msg}（@0x{va:08x} 期望 {expected_hex}·实际 {b.hex(" ")}）')


def rd(data, va, n):
    off = va2off(data, va)
    return data[off:off + n]


def va2off(data, qva):
    e = struct.unpack_from('<I', data, 0x3C)[0]
    nsec = struct.unpack_from('<H', data, e + 6)[0]
    optsz = struct.unpack_from('<H', data, e + 20)[0]
    base = struct.unpack_from('<I', data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        vsz, sva, rsz, raw = struct.unpack_from('<IIII', s, 8)
        if base + sva <= qva < base + sva + min(vsz, rsz):
            return raw + (qva - (base + sva))
    raise SystemExit(f'VA 0x{qva:08x} 不在任何节内')


def scan_e8(data, tva, traw, trsz, target):
    """全 .text E8 站（rel 解析＝目标精确匹配）。"""
    end = traw + trsz
    out = []
    i = traw
    while i < end - 5:
        if data[i] == 0xE8:
            rel = struct.unpack_from('<i', data, i + 1)[0]
            site = tva + (i - traw)
            if site + 5 + rel == target:
                out.append(site)
        i += 1
    return out


def scan_e9(data, tva, traw, trsz, target):
    end = traw + trsz
    out = []
    i = traw
    while i < end - 5:
        if data[i] == 0xE9:
            rel = struct.unpack_from('<i', data, i + 1)[0]
            site = tva + (i - traw)
            if site + 5 + rel == target:
                out.append(site)
        i += 1
    return out


def scan_imm(data, tva, traw, trsz, target):
    end = traw + trsz
    pat = struct.pack('<I', target)
    out = []
    j = data.find(pat, traw, end)
    while j >= 0:
        out.append(tva + (j - traw))
        j = data.find(pat, j + 1, end)
    return out


def call_site(data, site, target, msg):
    b = rd(data, site, 5)
    ok = b[0] == 0xE8 and site + 5 + struct.unpack_from('<i', b, 1)[0] == target
    check(ok, f'{msg}（@0x{site:08x} 期望 call→0x{target:08x}·实际 {b.hex(" ")}）')


def jmp_site(data, site, target, msg):
    b = rd(data, site, 5)
    ok = b[0] == 0xE9 and site + 5 + struct.unpack_from('<i', b, 1)[0] == target
    check(ok, f'{msg}（@0x{site:08x} 期望 jmp→0x{target:08x}·实际 {b.hex(" ")}）')


def main():
    global PASS, FAIL
    raw = open(GAME_DLL, 'rb').read()
    sha = hashlib.sha256(raw).hexdigest()
    check(sha == EXPECTED_SHA, f'S0 基准哈希 Game.dll（期望 {EXPECTED_SHA[:12]}…·实际 {sha[:12]}…）')
    say(f'[PASS] S0 基准哈希 = {sha[:16]}…')

    e = struct.unpack_from('<I', raw, 0x3C)[0]
    nsec = struct.unpack_from('<H', raw, e + 6)[0]
    optsz = struct.unpack_from('<H', raw, e + 20)[0]
    base = struct.unpack_from('<I', raw, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    tva = traw = trsz = None
    for i in range(nsec):
        s = raw[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b'\0').decode('ascii', 'replace')
        vsz, sva, rsz, rraw = struct.unpack_from('<IIII', s, 8)
        if name == '.text':
            tva, traw, trsz = base + sva, rraw, rsz
    say(f'.text [{tva:#x},{tva + trsz:#x}) rsz={trsz:#x}')

    # ── S1 两臂体全形＋同构 ──
    say('')
    say('── S1 kind0x100 两臂体全形（FUN_6f3ae5d0=0xa0013 臂 / FUN_6f3ae780=0xa0015 臂）──')
    pre_a = rd(raw, 0x6f3ae5d0, 0x85)   # call 前全段 0x85=133B
    pre_b = rd(raw, 0x6f3ae780, 0x85)
    check(pre_a == pre_b, 'S1 两臂体 call 前 133 字节完全同构（仅尾 call rel32 互异）')
    pin(raw, 0x6f3ae5d0, '558bec8b55248bc2', 'S1 FUN_6f3ae5d0 头 8B（push ebp;mov ebp,esp;mov edx,[ebp+0x24];mov eax,edx）')
    pin(raw, 0x6f3ae780, '558bec8b55248bc2', 'S1 FUN_6f3ae780 头 8B 同形')
    call_site(raw, 0x6f3ae655, 0x6f69fda0, 'S1 a0013 臂尾 call→发送体 FUN_6f69fda0（0xa0013）')
    call_site(raw, 0x6f3ae805, 0x6f6a02b0, 'S1 a0015 臂尾 call→发送体 FUN_6f6a02b0（0xa0015）')
    pin(raw, 0x6f3ae65a, '5e5dc22000cc', 'S1 a0013 尾序（pop esi;pop ebp;ret 0x20＋CC 垫 1B）')
    pin(raw, 0x6f3ae80a, '5e5dc22000cc', 'S1 a0015 尾序同形')
    pin(raw, 0x6f3ae660, '558bec', 'S1 a0013 码域尾界＝CC 垫后紧接邻体 0x6f3ae660（码域 [d0,5f) 143B/54 条）')
    # 位组装六段抽钉（a0013 体·b 体由同构断言覆盖）
    pin(raw, 0x6f3ae5de, 'c1e804', 'S1 位组 shr eax,4（arg8 bit4）')
    pin(raw, 0x6f3ae5e1, 'c1ee02', 'S1 位组 shr esi,2（arg8 bit2）')
    pin(raw, 0x6f3ae5ef, 'c1e602', 'S1 位组 shl esi,2')
    pin(raw, 0x6f3ae5f9, '03f6', 'S1 位组 add esi,esi（<<1·03 f6 reg 形）')
    pin(raw, 0x6f3ae625, '2500010000', 'S1 位组 and eax,0x100（arg7 bit8..15 域）')
    pin(raw, 0x6f3ae634, 'c1e912', 'S1 位组 shr ecx,0x12（arg7 bit18→and 4）')
    pin(raw, 0x6f3ae63c, '0bf1', 'S1 位组 or esi,ecx')
    pin(raw, 0x6f3ae644, '0bf2', 'S1 位组 or esi,edx（arg8 bit0）')
    pin(raw, 0x6f3ae641, '8b4d08', 'S1 ecx=[ebp+8]=发送者记录指针')
    pin(raw, 0x6f3ae646, '8b550c', 'S1 edx=[ebp+0xc]=句柄对源')
    pin(raw, 0x6f3ae649, '56ff751cff7518508d451050', 'S1 发送体实参 push 序（flags,arg6,arg5,&f2,&f1）')
    # 发送体代码 imm32 钉（0xa0013/0xa0015 码在发送体内·R395 在档 join 抽钉）
    check(scan_imm(raw, tva, traw, trsz, 0x6f3ae5d0) == [], 'S1 负结论：FUN_6f3ae5d0 imm32 全 .text 零引用')
    check(scan_imm(raw, tva, traw, trsz, 0x6f3ae780) == [], 'S1 负结论：FUN_6f3ae780 imm32 全 .text 零引用')

    # ── S2 分派核 FUN_6f3a62a0 kind 切换＋0x100 case 臂选门 ──
    say('')
    say('── S2 分派核 FUN_6f3a62a0（kind 切换＋kind0x100 case 臂选门）──')
    pin(raw, 0x6f3a68e1, 'c20c00', 'S2 核尾 ret 0xc（码域 [0x6f3a62a0,0x6f3a68e4) 1604B·R395/E-0340:586 join）')
    pin(raw, 0x6f3a62a3, '6aff6858', 'S2 SEH 序言 push -1（6a ff）＋push imm32 头（68 58）')
    pin(raw, 0x6f3a62a6, '58098e6f', 'S2 SEH handler 0x6f8e0958 imm32（0x6f3a62a6..a9）')
    pin(raw, 0x6f3a62b7, 'a174a7b66f', 'S2 cookie [0x6fb6a774] 读')
    call_site(raw, 0x6f3a62cf, 0x6f34f3a0, 'S2 FUN_6f34f3a0（CGameUI 单例访问器·R394 档 join）')
    pin(raw, 0x6f3a6302, '8b750c', 'S2 esi=[ebp+0xc]=arg2')
    pin(raw, 0x6f3a6305, '83fe04', 'S2 cmp esi,4（arg2==4 早退臂）')
    call_site(raw, 0x6f3a630c, 0x6f356e50, 'S2 FUN_6f356e50（显示原语·arg2==4 早退支）')
    pin(raw, 0x6f3a6311, '8d46fd', 'S2 lea eax,[esi-3]（arg2==4 返 1）')
    pin(raw, 0x6f3a6325, 'c20c00', 'S2 早退 ret 0xc')
    pin(raw, 0x6f3a6358, 'f6412004', 'S2 头活性门 test byte [ecx+0x20],4（arg2 光标信息对象）')
    pin(raw, 0x6f3a6461, '837d1000', 'S2 cmp [ebp+0x10](arg3),0')
    call_site(raw, 0x6f3a646a, 0x6f635190, 'S2 FUN_6f635190（非进行局态门·e0264 g1 join）')
    pin(raw, 0x6f3a646f, '894508', 'S2 [ebp+8]=eax（arg3 非零支）')
    pin(raw, 0x6f3a6474, 'c7450800000000', 'S2 [ebp+8]=0（arg3 零支）')
    call_site(raw, 0x6f3a6481, 0x6f685560, 'S2 FUN_6f685560（attack_context_snapshot 快照体·E-0257 join）')
    pin(raw, 0x6f3a6489, '25ff030000', 'S2 and eax,0x3ff（kind=[edi+0x14]&0x3ff）')
    pin(raw, 0x6f3a6491, '83c0fe', 'S2 add eax,-2（键=kind−2·83 c0 fe）')
    pin(raw, 0x6f3a6494, '3dfe000000', 'S2 cmp eax,0xfe')
    pin(raw, 0x6f3a649f, '0fb680f4683a6f', 'S2 movzx eax,byte [eax+0x6f3a68f4]（byte 表基）')
    pin(raw, 0x6f3a64a6, 'ff2485e4683a6f', 'S2 jmp dword [eax*4+0x6f3a68e4]（跳表基）')
    bt = rd(raw, 0x6f3a68f4, 255)
    check(bt[0] == 0 and bt[2] == 1 and bt[4] == 1 and bt[254] == 2,
          f'S2 byte 表关键值（kind2→0·kind4→1·kind6→1·kind0x100→2；实际 {bt[0]}/{bt[2]}/{bt[4]}/{bt[254]}）')
    from collections import Counter
    hist = Counter(bt)
    check(hist == Counter({3: 251, 1: 2, 0: 1, 2: 1}),
          f'S2 byte 表值谱（{{3:251, 1:2, 0:1, 2:1}}·实际 {dict(hist)}）')
    jt = [struct.unpack_from('<I', raw, va2off(raw, 0x6f3a68e4) + 4 * i)[0] for i in range(4)]
    check(jt == [0x6f3a65c9, 0x6f3a64ad, 0x6f3a66a6, 0x6f3a681a],
          f'S2 跳表 4 项（case0=0x6f3a65c9/case1=0x6f3a64ad/case2=0x6f3a66a6/case3=0x6f3a681a·实际 {[hex(v) for v in jt]}）')
    # 0x100 case 块
    call_site(raw, 0x6f3a66a8, 0x6f3995d0, 'S2 case2 头 FUN_6f3995d0（edi→[ebp-0x20]）')
    call_site(raw, 0x6f3a66b0, 0x6f359d40, 'S2 case2 FUN_6f359d40（触发原语·在档族 join）')
    pin(raw, 0x6f3a66b5, '837d0800', 'S2 case2 cmp [ebp+8],0（定位族选门）')
    call_site(raw, 0x6f3a66dc, 0x6f3bef10, 'S2 定位族 FUN_6f3bef10（[ebp+8]≠0 支·R395 ⑦ join）')
    call_site(raw, 0x6f3a6700, 0x6f3beeb0, 'S2 定位族 FUN_6f3beeb0（[ebp+8]==0 支）')
    pin(raw, 0x6f3a6705, '894510', 'S2 [ebp+0x10]=定位返值 r（arg3 槽复用）')
    call_site(raw, 0x6f3a6708, 0x6f358930, 'S2 FUN_6f358930（r 判读前触发）')
    pin(raw, 0x6f3a6712, '0f848e000000', 'S2 je 0x6f3a67a6（r==0→臂选块）')
    pin(raw, 0x6f3a6718, '83f857745f', 'S2 cmp eax,0x57＋je 0x6f3a677c（0x57 特判·R395 ⑦ join 复钉）')
    pin(raw, 0x6f3a6724, 'ff4904', 'S2 dec [ecx+4]（r 其他非零：释放 arg2 引用计数）')
    pin(raw, 0x6f3a672b, 'ff10', 'S2 call [eax]（vt[0] release）')
    pin(raw, 0x6f3a672d, 'c7450c00000000', 'S2 [ebp+0xc]=0（释放后清零＝臂选门零支可达根因）')
    call_site(raw, 0x6f3a676c, 0x6f3bee80, 'S2 二次定位 FUN_6f3bee80（定位族第五形·R395 档 join）')
    call_site(raw, 0x6f3a6794, 0x6f34fc10, 'S2 FUN_6f34fc10 命令错误提示体（R422④ join·码=二次定位返值）')
    pin(raw, 0x6f3a679c, 'be01000000', 'S2 esi=1（错误臂返旗）')
    # 臂选门
    pin(raw, 0x6f3a67a6, '837d0800', 'S2 臂选门① cmp [ebp+8],0')
    pin(raw, 0x6f3a67aa, '8b450c', 'S2 臂选门② mov eax,[ebp+0xc]')
    pin(raw, 0x6f3a67ad, '743985c07435', 'S2 je 0x6f3a67e8（→a0013）＋test eax,eax＋je（→a0013）＝门＝[ebp+8]==0 ∨ [ebp+0xc]==0→a0013')
    pin(raw, 0x6f3a67b8, '8d4598', 'S2 a0015 支 lea eax,[ebp-0x68]（快照缓冲址）')
    pin(raw, 0x6f3a67c4, '50', 'S2 a0015 支 push eax（第 5 参=快照缓冲）')
    call_site(raw, 0x6f3a67de, 0x6f3ae780, 'S2 a0015 臂站 0x6f3a67de（两非零→FUN_6f3ae780）')
    pin(raw, 0x6f3a67f6, '50', 'S2 a0013 支 push eax（第 5 参=[ebp+0xc] 原值/释放后 0）')
    call_site(raw, 0x6f3a6810, 0x6f3ae5d0, 'S2 a0013 臂站 0x6f3a6810（[ebp+8]==0 ∨ [ebp+0xc]==0→FUN_6f3ae5d0）')
    check(scan_imm(raw, tva, traw, trsz, 0x6f3a62a0) == [], 'S2 负结论：分派核 imm32 全 .text 零引用')

    # ── S3 caller 全谱＋⑦⑩ 外层劈分站复钉 ──
    say('')
    say('── S3 臂体 caller 全谱＋⑦/⑩ 外层劈分（R395 在档 join 站复钉）──')
    s13 = scan_e8(raw, tva, traw, trsz, 0x6f3ae5d0)
    s15 = scan_e8(raw, tva, traw, trsz, 0x6f3ae780)
    check(s13 == [0x6f3a4ded, 0x6f3a6810, 0x6f3a7006],
          f'S3 FUN_6f3ae5d0 E8 恰 3 站（期望 4ded∈⑩/6810∈核/7006∈FUN_6f3a6af0·实际 {[hex(x) for x in s13]}）')
    check(s15 == [0x6f3a141b, 0x6f3a149e, 0x6f3a67de],
          f'S3 FUN_6f3ae780 E8 恰 3 站（期望 141b/149e∈⑦/67de∈核·实际 {[hex(x) for x in s15]}）')
    check(scan_e9(raw, tva, traw, trsz, 0x6f3ae5d0) == [] and scan_e9(raw, tva, traw, trsz, 0x6f3ae780) == [],
          'S3 负结论：两臂体 E9 尾跳站全 .text 零')
    say(f'[PASS] S3 站归谱：a0013 {{"0x6f3a4ded"∈FUN_6f3a4af0（⑩ 无光标形·R395 join）, "0x6f3a6810"∈核, "0x6f3a7006"∈FUN_6f3a6af0}}；'
        f'a0015 {{"0x6f3a141b/0x6f3a149e"∈FUN_6f3a0fd0（⑦ 幽灵点击·R395 join）, "0x6f3a67de"∈核}}')

    # ── S4 0xa0010 回落臂三级链 ──
    say('')
    say('── S4 0xa0010 回落臂三级链（sender→FUN_6f3ae4e0→FUN_6f375ea0→FUN_6f3752c0）──')
    check(scan_e8(raw, tva, traw, trsz, 0x6f3ae4e0) == [0x6f376002],
          'S4 FUN_6f3ae4e0 E8 恰 1 站 = 0x6f376002（全 .text）')
    call_site(raw, 0x6f3ae52a, 0x6f69ffa0, 'S4 R398③ join 复钉：FUN_6f3ae4e0→发送体 0x6f69ffa0（0xa0010）')
    pin(raw, 0x6f375ea0, '558bec83ec18535657', 'S4 FUN_6f375ea0 头（push ebp;sub esp,0x18;push ebx/esi/edi）')
    pin(raw, 0x6f376012, 'c21400', 'S4 FUN_6f375ea0 尾 ret 0x14（码域 [0x6f375ea0,0x6f376015) 373B/129 条）')
    call_site(raw, 0x6f375edf, 0x6f398520, 'S4 FUN_6f398520（this→wf/命令栏宿主）')
    call_site(raw, 0x6f375ef3, 0x6f398950, 'S4 FUN_6f398950（命令栏查按钮·⑦ 档 join）')
    call_site(raw, 0x6f375f5f, 0x6f276490, 'S4 查询类 FUN_6f276490（edi 门非零支·e0250 callers 族档）')
    call_site(raw, 0x6f375f6b, 0x6f276040, 'S4 查询类 FUN_6f276040（edi 门零支）')
    call_site(raw, 0x6f375f75, 0x6f358930, 'S4 FUN_6f358930（查询返值判读前触发）')
    call_site(raw, 0x6f375f8a, 0x6f668890, 'S4 FUN_6f668890（错误路径单位域取值）')
    call_site(raw, 0x6f375f98, 0x6f668e40, 'S4 FUN_6f668e40（GetUnitRace·e0318 档 join）')
    call_site(raw, 0x6f375fa4, 0x6f34fc10, 'S4 FUN_6f34fc10 命令错误提示体（查询返值非零→提示→返 0）')
    pin(raw, 0x6f375fab, '33c0', 'S4 错误臂 xor eax,eax（返 0 不发送·33 c0）')
    call_site(raw, 0x6f375fbd, 0x6f2725e0, 'S4 FUN_6f2725e0（选中单位 getter·arg3 bit14 支）')
    call_site(raw, 0x6f375fc8, 0x6f673620, 'S4 FUN_6f673620（AutoCastButtonClick 真身主·R415 档 join）')
    pin(raw, 0x6f375fd4, '397508', 'S4 旗 bit0 cmp [ebp+8],esi')
    pin(raw, 0x6f375fd7, '0f45f0', 'S4 cmovne esi,eax（bit0=[ebp+8]!=0·0f 45 f0）')
    pin(raw, 0x6f375fe0, '83ce02', 'S4 or esi,2（bit1=arg3 bit25 [ebp-0x18]）')
    pin(raw, 0x6f375ff5, '83ce04', 'S4 or esi,4（bit2=edi 谓词/FUN_6f392c10(this)）')
    call_site(raw, 0x6f375fec, 0x6f392c10, 'S4 FUN_6f392c10（this 谓词·slot3-arms 档 join）')
    pin(raw, 0x6f375ff8, '56ff75108b', 'S4 尾 push 序前 5B（push esi;push [ebp+0x10];mov ecx,edi 头）')
    call_site(raw, 0x6f376002, 0x6f3ae4e0, 'S4 FUN_6f375ea0→FUN_6f3ae4e0（0xa0010 包装体·唯一站）')
    pin(raw, 0x6f376009, 'b801000000', 'S4 成功返 1（mov eax,1）')
    check(scan_imm(raw, tva, traw, trsz, 0x6f3ae4e0) == [] and scan_imm(raw, tva, traw, trsz, 0x6f375ea0) == [],
          'S4 负结论：FUN_6f3ae4e0/FUN_6f375ea0 imm32 全 .text 零引用')

    # ── S5 FUN_6f3752c0 UI 域 realize 总分派体 ──
    say('')
    say('── S5 FUN_6f3752c0（UI 域 realize 总分派体·0xa0010 直发门）──')
    pin(raw, 0x6f3752c0, '558bec51568bf1', 'S5 头（push ecx/esi;mov esi,ecx·7B）')
    call_site(raw, 0x6f3752da, 0x6f272380, 'S5 FUN_6f272380（玩家域单位取·零→返 0）')
    call_site(raw, 0x6f3752ee, 0x6f651530, 'S5 FUN_6f651530（进行局单位门·零→返 0）')
    call_site(raw, 0x6f3752fb, 0x6f392c10, 'S5 FUN_6f392c10（this 谓词位 OR 入 arg6）')
    pin(raw, 0x6f375308, '81e3ff030000', 'S5 and ebx,0x3ff（arg3 旗域掩码）')
    pin(raw, 0x6f375320, 'f6c301', 'S5 test bl,1（arg3 bit0＝0xa0010 直发门）')
    pin(raw, 0x6f375323, '741f', 'S5 je 0x6f375344（bit0 零→下一门·74 1f rel8 形）')
    call_site(raw, 0x6f37532e, 0x6f375ea0, 'S5 bit0→FUN_6f375ea0（0xa0010 直发臂·唯一站）')
    pin(raw, 0x6f375344, 'f7c380020000', 'S5 test ebx,0x280（bit7|bit9 门）')
    call_site(raw, 0x6f375358, 0x6f376020, 'S5 bit0x280→FUN_6f376020')
    pin(raw, 0x6f375375, 'f6c318', 'S5 test bl,0x18（bit3|bit4 门）')
    call_site(raw, 0x6f375385, 0x6f375100, 'S5 bit0x18→FUN_6f375100')
    pin(raw, 0x6f37539e, '0fb6830054376f', 'S5 movzx eax,byte [ebx+0x6f375400]（byte 表基）')
    pin(raw, 0x6f3753a5, 'ff2485f453376f', 'S5 jmp dword [eax*4+0x6f3753f4]（跳表基）')
    bt2 = rd(raw, 0x6f375400, 255)
    check(bt2[0] == 0 and bt2[2] == 0 and bt2[4] == 0 and bt2[254] == 0 and bt2[30] == 1,
          f'S5 byte 表关键值（kind{{2,4,6,0x100}}→0→FUN_6f377a50·kind0x20→1→FUN_6f377960·实际 {bt2[0]}/{bt2[2]}/{bt2[4]}/{bt2[254]}/{bt2[30]}）')
    hist2 = Counter(bt2)
    check(hist2 == Counter({2: 250, 0: 4, 1: 1}),
          f'S5 byte 表值谱（{{2:250, 0:4, 1:1}}·实际 {dict(hist2)}）')
    jt2 = [struct.unpack_from('<I', raw, va2off(raw, 0x6f3753f4) + 4 * i)[0] for i in range(3)]
    check(jt2 == [0x6f3753ac, 0x6f3753cb, 0x6f3753e6],
          f'S5 跳表 3 项（case0=FUN_6f377a50 臂/case1=FUN_6f377960 臂/case2=返 0·实际 {[hex(v) for v in jt2]}）')
    call_site(raw, 0x6f3753bd, 0x6f377a50, 'S5 case0 臂 FUN_6f377a50（kind {2,4,6,0x100}）')
    call_site(raw, 0x6f3753d8, 0x6f377960, 'S5 case1 臂 FUN_6f377960（kind 0x20）')
    pin(raw, 0x6f3753e6, '5f5b33c0', 'S5 fail 支 pop edi/ebx＋xor eax,eax（33 c0）')
    pin(raw, 0x6f3753ee, 'c21800', 'S5 尾 ret 0x18（码域尾 0x6f3753f1）')
    u5 = scan_e8(raw, tva, traw, trsz, 0x6f3752c0)
    check(u5 == [0x6f375675, 0x6f3762e0, 0x6f376b60, 0x6f377d34, 0x6f39f4c7, 0x6f3c2c44],
          f'S5 FUN_6f3752c0 E8 恰 6 站六容器（实际 {[hex(x) for x in u5]}）')
    check(scan_imm(raw, tva, traw, trsz, 0x6f3752c0) == [], 'S5 负结论：FUN_6f3752c0 imm32 全 .text 零引用')

    # ── S6 第三语境 FUN_6f3a6af0（kind0x100 恒 a0013）──
    say('')
    say('── S6 FUN_6f3a6af0（事件分派体·kind0x100 恒走 0xa0013 臂负结论）──')
    check(scan_e9(raw, tva, traw, trsz, 0x6f3a6af0) == [0x6f3a0a44],
          'S6 进入谱：E9 尾跳恰 1 站 0x6f3a0a44（宿主 FUN_6f3a09b0）')
    jmp_site(raw, 0x6f3a0a44, 0x6f3a6af0, 'S6 宿主 FUN_6f3a09b0 事件跳表尾跳→FUN_6f3a6af0')
    pin(raw, 0x6f3a0a26, '2d65001a00', 'S6 宿主事件码基 sub eax,0x1a0065（事件族跳表域）')
    pin(raw, 0x6f3a7095, 'c20400', 'S6 FUN_6f3a6af0 尾 ret 4（码域 [0x6f3a6af0,0x6f3a7098) 1448B）')
    pin(raw, 0x6f3a6ba6, '25ff030000', 'S6 and eax,0x3ff（kind=[edi+0x14]&0x3ff）')
    pin(raw, 0x6f3a6c5e, '83c0fe', 'S6 add eax,-2（83 c0 fe）')
    bt3 = rd(raw, 0x6f3a70a8, 255)
    check(bt3[0] == 0 and bt3[2] == 1 and bt3[4] == 0 and bt3[254] == 2,
          f'S6 byte 表关键值（kind2→0·kind4→1·kind6→0·kind0x100→2·实际 {bt3[0]}/{bt3[2]}/{bt3[4]}/{bt3[254]}）')
    hist3 = Counter(bt3)
    check(hist3 == Counter({3: 251, 0: 2, 1: 1, 2: 1}),
          f'S6 byte 表值谱（{{3:251, 0:2, 1:1, 2:1}}·实际 {dict(hist3)}）')
    jt3 = [struct.unpack_from('<I', raw, va2off(raw, 0x6f3a7098) + 4 * i)[0] for i in range(4)]
    check(jt3 == [0x6f3a6ea7, 0x6f3a6c7a, 0x6f3a6f78, 0x6f3a7082],
          f'S6 跳表 4 项（case0={2,6}/case1={4}/case2={0x100}/case3=fail·实际 {[hex(v) for v in jt3]}）')
    call_site(raw, 0x6f3a6fc0, 0x6f3bee80, 'S6 kind0x100 case 定位 FUN_6f3bee80（站 0x6f3a6fc0）')
    pin(raw, 0x6f3a6fe0, '56', 'S6 a0013 第 5 参 push esi（=FUN_6f3bee80 返值·命中路 0）')
    call_site(raw, 0x6f3a7006, 0x6f3ae5d0, 'S6 kind0x100 case a0013 站 0x6f3a7006')
    w15_in = [s for s in scan_e8(raw, tva, traw, trsz, 0x6f3ae780) if 0x6f3a6af0 <= s < 0x6f3a7098]
    check(w15_in == [], 'S6 负结论：FUN_6f3a6af0 容器内 a0015 站零（kind0x100 恒走 0xa0013 臂）')
    check(scan_imm(raw, tva, traw, trsz, 0x6f3a6af0) == [], 'S6 负结论：FUN_6f3a6af0 imm32 全 .text 零引用')

    # ── S7 分派核 caller 全谱＋UI 域带下游负结论 ──
    say('')
    say('── S7 分派核 caller 全谱（6 站）＋UI 域带下游不触网发族负结论 ──')
    core_callers = scan_e8(raw, tva, traw, trsz, 0x6f3a62a0)
    check(core_callers == [0x6f39a1ee, 0x6f3a19c1, 0x6f3a1b54, 0x6f3a2058, 0x6f3a55b5, 0x6f3a5e2d],
          f'S7 分派核 E8 恰 6 站（R395 4 站 join＋新 2 站·实际 {[hex(x) for x in core_callers]}）')
    check(scan_e9(raw, tva, traw, trsz, 0x6f3a62a0) == [], 'S7 负结论：分派核 E9 尾跳站零')
    # FUN_6f3a5e20 14B 适配薄壳全形
    pin(raw, 0x6f3a5e20, '558bec8b4508', 'S7 FUN_6f3a5e20 头（mov eax,[ebp+8]）')
    pin(raw, 0x6f3a5e27, 'ff7028', 'S7 push [eax+0x28]')
    pin(raw, 0x6f3a5e2a, 'ff7030', 'S7 push [eax+0x30]')
    call_site(raw, 0x6f3a5e2d, 0x6f3a62a0, 'S7 FUN_6f3a5e20→分派核（适配薄壳·14B/9 条 ret 4）')
    pin(raw, 0x6f3a5e32, '5dc20400', 'S7 pop ebp;ret 4')
    # FUN_6f377a50 call 谱负结论（UI 域 {2,4,6,0x100} 臂下游零核/零臂/零发送体）
    NET_FAM = {0x6f3a62a0, 0x6f3ae4e0, 0x6f3ae540, 0x6f3ae5d0, 0x6f3ae660,
               0x6f3ae6f0, 0x6f3ae780, 0x6f69fcd0, 0x6f69fda0, 0x6f69feb0,
               0x6f69ffa0, 0x6f6a0180, 0x6f6a02b0}
    import capstone
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    off = va2off(raw, 0x6f377a50)
    bad = []
    for ins in md.disasm(raw[off:off + 3000], 0x6f377a50):
        if ins.mnemonic == 'call' and ins.op_str.startswith('0x'):
            t = int(ins.op_str, 16)
            if t in NET_FAM:
                bad.append((ins.address, t))
        if ins.mnemonic == 'ret':
            nxt = raw[off + (ins.address - 0x6f377a50) + ins.size:
                      off + (ins.address - 0x6f377a50) + ins.size + 3]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
    check(bad == [], f'S7 负结论：FUN_6f377a50（UI 域 kind {{2,4,6,0x100}} 臂）call 谱零核/零臂/零发送体引用（实际 {bad}）')
    pin(raw, 0x6f3b3a72, '895118', 'S7 setter FUN_6f3b3a60 存槽 [ecx+0x18]')
    pin(raw, 0x6f3b3ad2, '895120', 'S7 setter FUN_6f3b3ac0 存槽 [ecx+0x20]')
    pin(raw, 0x6f3b3aa2, '895128', 'S7 setter FUN_6f3b3a90 存槽 [ecx+0x28]')

    # ── 收尾 ──
    say('')
    say(f'总计：{PASS} PASS / {FAIL} FAIL')
    return FAIL


if __name__ == '__main__':
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument('--write', action='store_true', help='写摘要文件')
    ap.add_argument('--check', action='store_true', help='复跑并核对摘要同哈希')
    args = ap.parse_args()

    rc = main()
    body = '\n'.join(LINES) + '\n'
    if args.write:
        with open(SUMMARY_PATH, 'w', encoding='utf-8', newline='\n') as f:
            f.write(body)
        h = hashlib.sha256(open(SUMMARY_PATH, 'rb').read()).hexdigest()
        print(f'--write 摘要落盘 {SUMMARY_PATH} sha256 {h}')
    if args.check:
        h_old = hashlib.sha256(open(SUMMARY_PATH, 'rb').read()).hexdigest()
        h_new = hashlib.sha256(body.encode('utf-8')).hexdigest()
        same = h_old == h_new
        print(f'--check 摘要同哈希 = {same}（{h_new}）')
        if not same:
            rc = 1
    sys.exit(1 if rc else 0)
