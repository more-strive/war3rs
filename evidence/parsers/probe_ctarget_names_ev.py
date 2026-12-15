#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
CTARGET-NAMES-EV CTargetMode kind 码/返码/事件与光标对象字段/光标资产/二级 callee 体级探针
（battle 台账 R395·纯取证零码）— 零桥 capstone＋真字节直读 Game.dll（无 REA job〔桥冷〕；
--write 双跑同哈希）。

消费面＝battle 台账 R394 沿留移交 ①②④⑤：
  ① kind 码 {2,4,6,0x100} 与返码 {0xdd,0x57} 业务名：
     kind→分派族五体→CNetCommand 码 imm32 机械提取（0xa0011/0xa0012/0xa0013/0xa0014/0xa0015，
     名源 E-0210 70 码表）；0xdd＝E-0250「未识别订单」＋FUN_6f2765e0 空选集缺省站＋FUN_6f353620
     出表 NULL；0x57＝FUN_6f353620(0x57)→串键 "Cantpawn"@0x6f98d024。
  ② 事件/光标信息对象字段业务名：四事件类 RTTI（e0313 join）＋四 ctor 字节钉＋FUN_6f36ec40
     悬停事件发送体填充站（record+0x2c 旧悬停句柄／+0x30 新悬停实体句柄／+0x34 入场旗 0=离场
     1=入场／+0x1c..0x23 拾取位置 qword）＋slot14 CGhostSpriteClickEvent +0x38=幽灵图句柄站。
  ④ 光标 id {4,5,6,7} 资产对照：e0262 R346 token 注册表字节重证（11 串）＋FUN_6f36d1a0 着色
     RGB 表 0x6f98dc24 id4..7 行＋E-0130 光标资产轴（UI\\Cursor\\*Cursor .blp+.mdx）口径 join。
  ⑤ 二级 callee 体级站级转录：FUN_6f6a0180（294B）／FUN_6f2765e0（164B）／FUN_6f1c02d0（124B，
     [this+0x34]=CFogOfWarMap 迷雾位掩码查询·FUN_6f1c3010 态机 join）／FUN_6f353620（2229B＋
     217 项跳表＝命令错误码→串键全表）／FUN_6f1c5010（33B）／FUN_6f38b940（230B，ecx=订单 id、
     {0xd000f attack, 0xd0010 attackground} 特判·E-0310:348 勘误行 join）。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'ctarget-names-ev-20261216.txt')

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


# ---------------------------------------------------------------- PE 装载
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
    return data, secs


DATA, SECS = load_pe(GAME_DLL)


def rd(va, n):
    for sva, vsz, raw, rsz in SECS:
        if sva <= va < sva + max(vsz, rsz):
            off = raw + (va - sva)
            return DATA[off:off + n]
    return None


def cstr(va, cap=64):
    s = rd(va, cap)
    z = s.find(b'\x00')
    return s[:z].decode('ascii', 'replace')


def e8_target(va):
    b = rd(va, 5)
    assert b[0] == 0xE8, f'not E8 at {va:#x}'
    rel = struct.unpack_from('<i', b, 1)[0]
    return va + 5 + rel


def imm32(va):
    return struct.unpack_from('<I', rd(va, 4), 0)[0]


# ---------------------------------------------------------------- 钉与断言
def pin(va, n, expect_hex, label):
    got = rd(va, n)
    check(got is not None and got.hex() == expect_hex,
          f'{label} @0x{va:08x} = {got.hex() if got else "OOB"}')


def call_pin(va, expect_target, label):
    got = rd(va, 5)
    tgt = e8_target(va)
    check(got[0] == 0xE8 and tgt == expect_target,
          f'{label} @0x{va:08x} -> 0x{tgt:08x}')


def body_extent(va, size, label, cc=8):
    b = rd(va + size, cc)
    check(all(c == 0xCC for c in b), f'{label} 体尾 CC @0x{va + size:08x} = {b.hex()}')


def data_dword(va, expect, label):
    check(imm32(va) == expect, f'{label} [0x{va:08x}] = 0x{imm32(va):08x}')


# ================================================================ 主流程
def main():
    sha = hashlib.sha256(DATA).hexdigest()
    check(sha == EXPECTED_SHA, f'T0 Game.dll sha256 = {sha[:16]}…{sha[-8:]}')

    say('')
    say('## S1 FUN_6f6a0180 体级（294B＝UI 侧直发 CNetCommandUnitOrderTargetImageFogged 装配发送体）')
    pin(0x6f6a01ac, 7, 'c745b414000a00', 'S1 [ebp-0x4c]=0xa0014（命令码 UnitOrderTargetImageFogged·E-0210）')
    pin(0x6f6a01ba, 7, 'c745bc02000000', 'S1 [ebp-0x44]=2')
    pin(0x6f6a01c1, 6, '66c745c01400', 'S1 word[ebp-0x40]=0x14（子码）')
    pin(0x6f6a01c7, 7, 'c745acac6d986f', 'S1 [ebp-0x54]=vt 0x6f986dac（CNetCommandUnitOrderTargetImageFogged·e0210 泵 case 同形）')
    pin(0x6f6a0229, 5, 'a1d481bb6f', 'S1 mov eax,[0x6fbb81d4]（缺省值源）')
    pin(0x6f6a0256, 6, '8b0d3842be6f', 'S1 mov ecx,[0x6fbe4238]（CGameState 全局）')
    pin(0x6f6a0277, 4, '0fb74128', 'S1 movzx eax,word[ecx+0x28]')
    call_pin(0x6f6a027c, 0x6f1c3330, 'S1 call FUN_6f1c3330（库内 246 caller 原语）')
    call_pin(0x6f6a0286, 0x6f2735e0, 'S1 call FUN_6f2735e0')
    call_pin(0x6f6a0290, 0x6f69a4d0, 'S1 call FUN_6f69a4d0（记录发送体）')
    pin(0x6f6a02a3, 3, 'c21000', 'S1 ret 0x10')
    body_extent(0x6f6a0180, 294, 'S1 FUN_6f6a0180')
    check(imm32(0x6f6a01af) == 0x000a0014, 'S1 码 imm32@0x6f6a01af = 0x000a0014')

    say('')
    say('## S2 分派族五体→CNetCommand 码映射（kind 业务名链）')
    call_pin(0x6f3ae5bf, 0x6f69fcd0, 'S2 FUN_6f3ae540(分派族一)尾 call FUN_6f69fcd0')
    call_pin(0x6f3ae6e2, 0x6f69feb0, 'S2 FUN_6f3ae660(分派族三)尾 call FUN_6f69feb0')
    call_pin(0x6f3ae655, 0x6f69fda0, 'S2 FUN_6f3ae5d0(分派族四)尾 call FUN_6f69fda0')
    call_pin(0x6f3ae805, 0x6f6a02b0, 'S2 FUN_6f3ae780(分派族五)尾 call FUN_6f6a02b0')
    call_pin(0x6f6a0290, 0x6f69a4d0, 'S2 FUN_6f3ae6f0(分派族五模板)尾链→FUN_6f6a0180→FUN_6f69a4d0')
    check(imm32(0x6f69fcff) == 0x000a0011, 'S2 发送体 FUN_6f69fcd0 码 imm32@0x6f69fcff = 0xa0011 UnitOrderTargetPoint')
    check(imm32(0x6f69fdcf) == 0x000a0013, 'S2 发送体 FUN_6f69fda0 码 imm32@0x6f69fdcf = 0xa0013 UnitOrderTargetImage2')
    check(imm32(0x6f69fedf) == 0x000a0012, 'S2 发送体 FUN_6f69feb0 码 imm32@0x6f69fedf = 0xa0012 UnitOrderTargetImage')
    check(imm32(0x6f69ffcf) == 0x000a0010, 'S2 发送体 FUN_6f69feb0 第二记录 imm32@0x6f69ffcf = 0xa0010 UnitOrderBasic')
    check(imm32(0x6f6a02df) == 0x000a0015, 'S2 发送体 FUN_6f6a02b0 码 imm32@0x6f6a02df = 0xa0015 UnitOrderTargetImageFogged2')

    say('')
    say('## S3 FUN_6f2765e0 体级（164B＝选集逐员订单尝试聚合体·空选集返 0xdd）')
    pin(0x6f27660f, 5, 'bfdd000000', 'S3 mov edi,0xdd（缺省返码·E-0250 未识别订单）')
    pin(0x6f276614, 2, '7458', 'S3 je 空选集（[esi+0x20c]==0）→返 0xdd')
    call_pin(0x6f276616, 0x6f359d40, 'S3 call FUN_6f359d40（〔CGameUI+0x288〕+1 包裹·e0333i join）')
    pin(0x6f27661b, 6, '8b860c020000', 'S3 mov eax,[esi+0x20c]（选集快照）')
    call_pin(0x6f276649, 0x6f6806d0, 'S3 call FUN_6f6806d0（点单下发原语·六参透传·IssueInstantPointOrderById 内层 join）')
    pin(0x6f276652, 4, '3bc70f4c', 'S3 cmp eax,edi + cmovl 头')
    pin(0x6f276654, 3, '0f4cf8', 'S3 cmovl edi,eax（最小返码聚合）')
    pin(0x6f276660, 2, '33ff', 'S3 xor edi,edi（受理返 0 即出）')
    call_pin(0x6f276669, 0x6f358930, 'S3 call FUN_6f358930（〔CGameUI+0x288〕−1 包裹）')
    pin(0x6f276681, 3, 'c21800', 'S3 ret 0x18')
    body_extent(0x6f2765e0, 164, 'S3 FUN_6f2765e0')

    say('')
    say('## S4 FUN_6f1c02d0 体级（124B＝迷雾位掩码查询体·[this+0x34]=CFogOfWarMap）')
    pin(0x6f1c02d8, 3, '8b7934', 'S4 mov edi,[ecx+0x34]（迷雾图对象）')
    pin(0x6f1c02e3, 4, '8b476048', 'S4 mov eax,[edi+0x60]; dec（宽钳）')
    pin(0x6f1c02e7, 3, '8b4f68', 'S4 mov ecx,[edi+0x68]（行移位）')
    pin(0x6f1c02ef, 4, '8b476c48', 'S4 mov eax,[edi+0x6c]; dec（高钳）')
    pin(0x6f1c0303, 5, 'b9ff0f0000', 'S4 mov ecx,0xfff（表 A 12 位掩码）')
    pin(0x6f1c030e, 5, '03f2ba00f0', 'S4 add esi,edx + mov edx,0xf000（表 B 基）')
    pin(0x6f1c0315, 4, '668b0470', 'S4 mov ax,word[eax+esi*2]（表 A 读）')
    call_pin(0x6f1c032d, 0x6f1c3010, 'S4 call FUN_6f1c3010（迷雾态机实现体·E-0259 4x3 状态矩阵 join）')
    pin(0x6f1c0344, 4, '1bc0f7d8', 'S4 sbb/neg（布尔化）')
    pin(0x6f1c0349, 3, 'c21000', 'S4 ret 0x10')
    body_extent(0x6f1c02d0, 124, 'S4 FUN_6f1c02d0', cc=4)
    pin(0x6f1bfcb0, 45,
        '558becb8010000008bd1844510751aff75188b4d08ff751466d3e08bcaff750c0fb7c050e8f70500005dc21400',
        'S4 壳 FUN_6f1bfcb0 全 45B（test byte[a3],1→返 1；否则 FUN_6f1c02d0(this,[a2],1<<(a1&0xff) 截 16 位,[a4],[a5])·ret 0x14）')

    say('')
    say('## S5 FUN_6f1c5010 体级（33B＝虚槽 +0xec 委托薄包装）')
    pin(0x6f1c501b, 6, 'ff90ec000000', 'S5 call [eax+0xec]（arg2 解引用对象 vt+0xec）')
    call_pin(0x6f1c5027, 0x6f1c4fe0, 'S5 call FUN_6f1c4fe0(this,[arg1],slot_ec 结果)')
    pin(0x6f1c502e, 3, 'c20800', 'S5 ret 8')
    body_extent(0x6f1c5010, 33, 'S5 FUN_6f1c5010')
    call_pin(0x6f3a6091, 0x6f1c5010, 'S5 ⑨臂站 0x6f3a6091 → FUN_6f1c5010')
    call_pin(0x6f3a609f, 0x6f1c5010, 'S5 ⑨臂站 0x6f3a609f → FUN_6f1c5010')

    say('')
    say('## S6 FUN_6f38b940 体级（230B＝右键分派带·ecx=订单 id 非-thiscall）')
    call_pin(0x6f38b977, 0x6f34f3a0, 'S6 call FUN_6f34f3a0(1,0) CGameUI getter')
    pin(0x6f38b983, 6, '8b88bc030000', 'S6 mov ecx,[eax+0x3bc]（CWorldFrameWar3）')
    call_pin(0x6f38b999, 0x6f364120, 'S6 call FUN_6f364120（指示器请求体·UnitAddIndicator 域 e0318 join）')
    call_pin(0x6f38b9a4, 0x6f363830, 'S6 call FUN_6f363830(&pt,订单id)（交互带可行走覆载查询包装体·e0134 join）')
    call_pin(0x6f38b9ad, 0x6f1b9690, 'S6 call FUN_6f1b9690(&out,arg4)（句柄解引用）')
    pin(0x6f38b9b9, 6, '3b3d08a6a46f', 'S6 cmp edi,[0x6fa4a608]')
    pin(0x6f38b9c1, 6, '3b3d7ca6a46f', 'S6 cmp edi,[0x6fa4a67c]')
    data_dword(0x6fa4a608, 0x000d000f, 'S6 [0x6fa4a608]=0xd000f attack（E-0310:348 勘误行）')
    data_dword(0x6fa4a67c, 0x000d0010, 'S6 [0x6fa4a67c]=0xd0010 attackground')
    pin(0x6f38b9d5, 3, 'c1e818', 'S6 shr eax,0x18（dword[+0x30] 顶字节）')
    pin(0x6f38b9d8, 3, '83c0bf', 'S6 add eax,-0x41（种族字母门 −A）')
    call_pin(0x6f38b9e0, 0x6f6737c0, 'S6 call FUN_6f6737c0(unit)（attack/attackground∧种族字母支一）')
    call_pin(0x6f38b9eb, 0x6f6735c0, 'S6 call FUN_6f6735c0(unit)（AutoCastButtonClick·ui-audio-render-tail join）')
    call_pin(0x6f38b9f6, 0x6f673640, 'S6 call FUN_6f673640(unit)（他订单/兜底支）')
    pin(0x6f38ba23, 3, 'c20c00', 'S6 ret 0xc')
    body_extent(0x6f38b940, 230, 'S6 FUN_6f38b940')
    pin(0x6f3a4e0c, 3, '8b5de8', 'S6 ⑩尾站 mov ebx,[ebp-0x18]（q(0)）')
    pin(0x6f3a4e0f, 3, '8b55f8', 'S6 ⑩尾站 mov edx,[ebp-0x8]（对象）')
    pin(0x6f3a4e12, 3, '8b4f10', 'S6 ⑩尾站 mov ecx,[edi+0x10]（[mode+0x10] 订单 id→ecx）')
    call_pin(0x6f3a4e19, 0x6f38b940, 'S6 ⑩尾站 call FUN_6f38b940')

    say('')
    say('## S7 FUN_6f353620 体级（2229B＋217 项跳表＝命令错误码→串键全表）')
    pin(0x6f353628, 3, '83c0fd', 'S7 add eax,-3（键=码−3）')
    pin(0x6f35362b, 5, '3dd8000000', 'S7 cmp eax,0xd8（表界 217 项）')
    pin(0x6f353630, 6, '0f8799080000', 'S7 ja default')
    pin(0x6f353636, 7, 'ff2485d83e356f', 'S7 jmp dword[eax*4+0x6f353ed8]')
    pin(0x6f353ecf, 6, '8bc15dc20400', 'S7 default＝mov eax,ecx(0)（prologue xor ecx,ecx）; ret 4＝返 NULL')
    t = struct.unpack('<217I', rd(0x6f353ed8, 217 * 4))
    keys = {}
    nulls = []
    for i, tgt in enumerate(t):
        b = rd(tgt, 10)
        if b[0] == 0xB9 and b[5:7] == b'\x8b\xc1' and b[7] == 0x5D and b[8:10] == b'\xc2\x04':
            sp = struct.unpack_from('<I', b, 1)[0]
            keys[i + 3] = (sp, cstr(sp))
        else:
            nulls.append(i + 3)
    check(len(keys) == 200, f'S7 跳表 217 项＝200 串键 + {len(nulls)} 缺省 NULL')
    check(nulls == [21, 32, 69, 84, 85, 100, 101, 102, 104, 107, 113, 124, 146, 148, 183, 184, 185],
          f'S7 缺省(NULL) 17 码 = {[hex(c) for c in nulls]}')
    join_codes = {0x3: 'Nofood', 0x4: 'Invalidcontrolgroup', 0x8: 'Nogold', 0x9: 'Nolumber',
                  0x11: 'Inventoryfull', 0x43: 'Offblight', 0x44: 'Cantplace',
                  0x47: 'Tooclosetomine', 0x4d: 'Cantroot', 0x57: 'Cantpawn',
                  0x5a: 'Nottownhall', 0x5b: 'Notownportalhalls', 0xd1: 'Nomana'}
    for code, want in sorted(join_codes.items()):
        sp, got = keys[code]
        check(got == want, f'S7 码 0x{code:02x} → "{got}" @0x{sp:08x}')
    check(0xdd not in keys, 'S7 码 0xdd−3=0xda>0xd8＝出表→缺省 NULL（无文本无音效直退）')
    pin(0x6f353a3c, 8, 'b924d0986f8bc15d', 'S7 case 0x57：mov ecx,0x6f98d024（"Cantpawn"）')
    check(cstr(0x6f98d024) == 'Cantpawn', 'S7 [0x6f98d024] = "Cantpawn"')

    say('')
    say('## S8 四事件类 ctor＋悬停发送体填充站（②）')
    pin(0x6f35edec, 6, 'c701f8dd986f', 'S8 ctor 0x6f35edb0 vt=0x6f98ddf8（CGhostSpriteClickEvent·0x1a0065）')
    pin(0x6f35edf3, 3, 'c20400', 'S8 ctor65 ret 4（+8=arg）')
    pin(0x6f35eedc, 6, 'c70104de986f', 'S8 ctor 0x6f35eea0 vt=0x6f98de04（CSpriteTrackEvent·0x1a0066）')
    pin(0x6f35ee09, 7, 'c7410867001a00', 'S8 ctor 0x6f35ee00 +8=0x1a0067（CGhostSpriteTrackEvent）')
    pin(0x6f35ee3a, 6, 'c70110de986f', 'S8 ctor67 vt=0x6f98de10')
    pin(0x6f35ef69, 7, 'c741086a001a00', 'S8 ctor 0x6f35ef60 +8=0x1a006a（CTrackableTrackEvent）')
    pin(0x6f35ef9a, 6, 'c7011cde986f', 'S8 ctor6a vt=0x6f98de1c')
    pin(0x6f36efb2, 6, '8d8d74ffffff', 'S8 FUN_6f36ec40 lea ecx,[ebp-0x8c]（track 事件记录基）')
    call_pin(0x6f36efb8, 0x6f35eea0, 'S8 FUN_6f36ec40 ctor66（0x1a0066 CSpriteTrackEvent）')
    call_pin(0x6f36f0ab, 0x6f35ef60, 'S8 FUN_6f36ec40 ctor6a（0x1a006a CTrackableTrackEvent）')
    call_pin(0x6f36f120, 0x6f35ee00, 'S8 FUN_6f36ec40 ctor67（0x1a0067 CGhostSpriteTrackEvent·[ebp+8] 幽灵图非零支）')
    pin(0x6f36f056, 7, 'c745a801000000', 'S8 record+0x34（[ebp-0x58]）=1 入场')
    pin(0x6f36f14d, 7, 'c745a800000000', 'S8 record+0x34（[ebp-0x58]）=0 离场')
    pin(0x6f36f011, 3, '518bce', 'S8 push &record＋mov ecx,esi')
    pin(0x6f36f014, 3, 'ff5010', 'S8 call [eax+0x10]＝wf slot4 fire')
    pin(0x6f367f63, 5, '6865001a00', 'S8 slot14 push 0x1a0065')
    pin(0x6f367f68, 6, '8d8d50ffffff', 'S8 slot14 lea ecx,[ebp-0xb0]（click 事件记录基）')
    call_pin(0x6f367f6e, 0x6f35edb0, 'S8 slot14 ctor65（CGhostSpriteClickEvent·e0313 唯一站 join）')
    pin(0x6f367f85, 3, '894588', 'S8 slot14 record+0x38（[ebp-0x78]）←[ebp-0x3c] 幽灵图句柄对')
    pin(0x6f367f7f, 3, '894584', 'S8 slot14 record+0x34（[ebp-0x7c]）←[ebp-0x40]')
    pin(0x6f367f8b, 6, '898574ffffff', 'S8 slot14 record+0x24（[ebp-0x8c]）←[ebp-0x30]')
    pin(0x6f367f91, 3, '8b4314', 'S8 slot14 mov eax,[ebx+0x14]（→record+0x28 源）')
    pin(0x6f367fa0, 6, '898578ffffff', 'S8 slot14 record+0x28（[ebp-0x88]）←[ebx+0x14]')

    say('')
    say('## S11 R396 接续：确认支两体＋FUN_6f69feb0 单记录勘误＋邻接 UnitOrderBasic 发送体')
    say('-- S11a FUN_6f6737c0（156B＝attack/attackground 战吼确认体·ack 后缀 5=Warcry·节流计数）')
    call_pin(0x6f6737c9, 0x6f677e90, 'S11a call FUN_6f677e90（提交原语域）')
    call_pin(0x6f6737d0, 0x6f33d980, 'S11a call FUN_6f33d980（门·零→返 1）')
    pin(0x6f6737e3, 6, 'ff0d18a0b66f', 'S11a dec [0x6fb6a018]（战吼节流计数）')
    pin(0x6f6737e9, 2, '7807', 'S11a js 负→重填')
    pin(0x6f6737f3, 5, 'b90c61be6f', 'S11a mov ecx,0x6fbe610c（PRNG 源）')
    call_pin(0x6f6737f8, 0x6f199400, 'S11a call FUN_6f199400（PRNG·e0279 join）')
    pin(0x6f673803, 4, '0fa4ca02', 'S11a shld edx,ecx,2（64 位 ×4 高半）')
    pin(0x6f673809, 3, 'c1e102', 'S11a shl ecx,2（×4 低半）')
    pin(0x6f673815, 5, 'a318a0b66f', 'S11a mov [0x6fb6a018],eax（重填＝PRNG×4+4）')
    call_pin(0x6f67381e, 0x6f666d50, 'S11a call FUN_6f666d50（管理器目标点缓存读出·E-0249/E-0254 join）')
    pin(0x6f673826, 2, '6a10', 'S11a push 0x10')
    pin(0x6f67382d, 5, 'ba05000000', 'S11a mov edx,5（ack 后缀 5=Warcry·e0279 后缀表 0x6fb696b4）')
    call_pin(0x6f673835, 0x6f33bcb0, 'S11a call FUN_6f33bcb0(unit,5,&pt,0,0x10,0,unit)（ack 族音组组合件）')
    pin(0x6f673844, 3, '83fa02', 'S11a cmp edx,2（返 2→清计数）')
    pin(0x6f673848, 3, '0f44c8', 'S11a cmove ecx,eax')
    pin(0x6f67384e, 6, '890d18a0b66f', 'S11a mov [0x6fb6a018],ecx')
    pin(0x6f673854, 3, '0f95c0', 'S11a setne al（返 eax!=1）')
    pin(0x6f67385b, 1, 'c3', 'S11a ret')
    body_extent(0x6f6737c0, 156, 'S11a FUN_6f6737c0', cc=4)
    say('-- S11b FUN_6f673640（83B＝通用订单确认体·ack 后缀 2=Yes）')
    call_pin(0x6f673649, 0x6f677e90, 'S11b call FUN_6f677e90')
    call_pin(0x6f673650, 0x6f33d980, 'S11b call FUN_6f33d980（门·零→返 1）')
    call_pin(0x6f67366b, 0x6f666d50, 'S11b call FUN_6f666d50')
    pin(0x6f67367a, 5, 'ba02000000', 'S11b mov edx,2（ack 后缀 2=Yes）')
    call_pin(0x6f673682, 0x6f33bcb0, 'S11b call FUN_6f33bcb0(unit,2,&pt,0,0,0)')
    pin(0x6f673687, 8, '48f7d85e1bc0f7d8', 'S11b dec/neg/sbb/neg（布尔化返 ==1）')
    pin(0x6f673692, 1, 'c3', 'S11b ret')
    body_extent(0x6f673640, 83, 'S11b FUN_6f673640')
    say('-- S11c FUN_6f69feb0 单记录勘误＋邻接第二体（0xa0010 UnitOrderBasic 发送体）')
    pin(0x6f69fef7, 7, 'c745bc946d986f', 'S11c FUN_6f69feb0 记录 vt=0x6f986d94（CNetCommandUnitOrderTargetImage）')
    pin(0x6f69fef1, 6, '66c745d01200', 'S11c FUN_6f69feb0 word 子码=0x12')
    call_pin(0x6f69ff7d, 0x6f69a1f0, 'S11c FUN_6f69feb0 发送 FUN_6f69a1f0（单记录 0xa0012）')
    pin(0x6f69ff90, 3, 'c21000', 'S11c FUN_6f69feb0 ret 0x10')
    check(all(c == 0xCC for c in rd(0x6f69ff93, 13)), 'S11c 体间 CC 垫 [0x6f69ff93,0x6f69ffa0)=13B')
    pin(0x6f69ffa0, 11, '558bec6aff6878de926f64', 'S11c 邻接第二体起（SEH 序言）')
    pin(0x6f69ffcc, 7, 'c745d410000a00', 'S11c 第二体 [ebp-0x2c]=0xa0010（UnitOrderBasic）')
    pin(0x6f69ffe1, 6, '66c745e01000', 'S11c 第二体 word 子码=0x10')
    pin(0x6f69ffe7, 7, 'c745cc7c6d986f', 'S11c 第二体 记录 vt=0x6f986d7c')
    call_pin(0x6f6a0028, 0x6f1c3330, 'S11c 第二体 call FUN_6f1c3330')
    call_pin(0x6f6a0032, 0x6f2735e0, 'S11c 第二体 call FUN_6f2735e0（订单 realize 体）')
    call_pin(0x6f6a003c, 0x6f699f10, 'S11c 第二体 发送 FUN_6f699f10')
    pin(0x6f6a004f, 3, 'c20400', 'S11c 第二体 ret 4')
    say('-- S11d FUN_6f2735e0（1453B＝订单 realize 体·首段分类）')
    pin(0x6f273628, 5, '68704f976f', 'S11d push "Realizing %s for player %d"@0x6f974f70')
    call_pin(0x6f27362f, 0x6f273290, 'S11d call FUN_6f273290（通知/日志原语·Ghidra 伪码在库 join）')
    check(len(rd(0x6f2735e0, 1453)) == 1453, 'S11d FUN_6f2735e0 码域 1453B（首间隙界·全转录沿留）')

    say('')
    say('## S9 光标 token 注册表＋着色 RGB 表（④·e0262 R346 字节重证）')
    toks = [(0x6f9895c0, 'Normal'), (0x6f9895c8, 'Select'), (0x6f9895d0, 'Target'),
            (0x6f9895d8, 'TargetSelect'), (0x6f9895e8, 'InvalidTarget'), (0x6f9895f8, 'HoldItem'),
            (0x6f989604, 'Scroll'), (0x6f98960c, 'Left'), (0x6f989614, 'Right'),
            (0x6f95b308, 'Up'), (0x6f95b30c, 'Down')]
    for va, want in toks:
        check(cstr(va) == want, f'S9 串 0x{va:08x} = "{cstr(va)}"')
    rgb = [rd(0x6f98dc24 + i * 3, 3).hex() for i in range(9)]
    check(rgb == ['ffffff', 'ffff00', 'ff0000', '00ff00', 'ffffff', 'ffff00', 'ff0000', '00ff00', 'ff0a20'],
          f'S9 FUN_6f36d1a0 着色 RGB 表 0x6f98dc24 前 9 组 = {rgb}（id4=ffffff id5=ffff00 id6=ff0000 id7=00ff00·id0..7 与 id0..3 周期相同）')

    # ============================================================ 摘要
    summary = build_summary(t, keys, nulls, rgb)
    return summary


def build_summary(t, keys, nulls, rgb):
    S = []
    S.append('CTARGET-NAMES-EV CTargetMode kind 码/返码/事件与光标对象字段/光标资产/二级 callee 体级摘要')
    S.append('（battle 台账 R395·2026-12-16·纯取证零码·零桥 capstone＋真字节直读 Game.dll；零 REA job〔桥冷〕')
    S.append(' 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台；全量未跑〔多窗口令〕）')
    S.append('')
    S.append('== 结论段 ==')
    S.append('① kind 码 {2,4,6,0x100} 业务名链（字节级）：kind 由臂内两级跳表（键 kind−2）归组后调分派族；')
    S.append('   分派族五体尾 call 发送体，发送体内 CNetCommand 码 imm32 机械提取＝')
    S.append('   kind 2 → FUN_6f3ae540 → FUN_6f69fcd0（码 0xa0011 UnitOrderTargetPoint @0x6f69fcff）')
    S.append('   kind 6 → FUN_6f3ae660 → FUN_6f69feb0（码 0xa0012 UnitOrderTargetImage @0x6f69fedf·单记录）')
    S.append('   kind 4/6（⑦臂有光标信息形）→ FUN_6f3ae6f0 → FUN_6f6a0180（码 0xa0014 UnitOrderTargetImageFogged @0x6f6a01af）')
    S.append('   kind 0x100 → FUN_6f3ae5d0 → FUN_6f69fda0（码 0xa0013 UnitOrderTargetImage2 @0x6f69fdcf）／')
    S.append('                FUN_6f3ae780 → FUN_6f6a02b0（码 0xa0015 UnitOrderTargetImageFogged2 @0x6f6a02df）')
    S.append('   名源＝E-0210 70 命令码表；kind 4 另有 e0340 在档 \'+0x14]&0x80000 \'CloseEnoughRange\'\' 门（近距变体）；')
    S.append('   kind→查询类归组＝e0333i（HUD-EV8）selector 分派在档：2→cls0=FUN_6f2760d0／4,6→cls1=FUN_6f2762b0／')
    S.append('   0x100→cls2=FUN_6f276210+FUN_6f276170（本刀零重证只 join）。')
    S.append('   即：kind 2＝点目标（TargetPoint）；kind 4/6＝图像目标（TargetImage 族；4＝近距 \'CloseEnoughRange\' 变体）；')
    S.append('   kind 0x100＝图像目标 2（TargetImage2 族）。〔R396 勘误：R395 曾记「FUN_6f69feb0 体含第二记录 0xa0010」')
    S.append('   ＝ imm32 扫描窗误越体界——0xa0010 @0x6f69ffcf 实属邻接第二体 0x6f69ffa0（UnitOrderBasic 发送体），')
    S.append('   非 FUN_6f69feb0 体内记录；FUN_6f69feb0 单记录 0xa0012→FUN_6f69a1f0（本刀 S11c 字节钉）。〕')
    S.append('② 返码业务名：0xdd＝E-0250 返码三态「0xdd（221）＝未识别订单」；本刀字节补钉＝')
    S.append('   FUN_6f2765e0（定位族第五形目标体）空选集 [sel+0x20c]==0 直接 mov edi,0xdd 返回站 0x6f27660f；')
    S.append('   显示路径＝FUN_6f353620(0xdd) 出表（0xdd−3=0xda>0xd8）→缺省返 0＝无文本无音效；')
    S.append('   分派语境＝e0333i selector 失败 0xdd→落 cls0 重试＋R394 ⑦ kind6∧r==0xdd→转 case0（回落点单）。')
    S.append('   0x57＝FUN_6f353620(0x57)→串键 "Cantpawn"@0x6f98d024（case 体 0x6f353a3c）；')
    S.append('   FUN_6f34fc10 音效表无 0x57→无音效支（R394 摘要「其余 case」join）。')
    S.append('③ FUN_6f353620（2229B＋表）＝命令错误码→串键全表：prologue add eax,-3/cmp 0xd8/ja/jmp [eax*4+0x6f353ed8]；')
    S.append('   217 项＝200 串键＋17 项目标即缺省标签（NULL）：码 {0x15,0x20,0x45,0x54,0x55,0x64,0x65,0x66,0x68,0x6b,0x71,0x7c,0x92,0x94,0xb7,0xb8,0xb9}；')
    S.append('   出表码（如 0xdd=0xda>0xd8）同样 NULL；全表见附录 B。串键经 FUN_6f350700（CGameUI,文本,显示参）解析显示。')
    S.append('④ 二级 callee 体级定谳：')
    S.append('   FUN_6f6a0180（294B·ret 0x10·ecx=this/edx=源结构）＝UI 侧直发 CNetCommandUnitOrderTargetImageFogged')
    S.append('     装配发送体：栈记录 {vt 0x6f986dac, +8=0xa0014, +0x10=2, +0x14=word 0x14, +0x16=word[arg4]}＋')
    S.append('     源字段拷贝（[edx+0xc]/[edx+0x10] 句柄对缺省 −1、[edx]/[edx+4]/[edx+8] 三 dword、byte[edx+0xc] 缺省 0xff、')
    S.append('     [edx+0x10]/[edx+0x14]）、[0x6fbb81d4] 缺省值源、[0x6fbe4238]+0x28 word→FUN_6f1c3330→FUN_6f2735e0(,0)→')
    S.append('     FUN_6f69a4d0(记录,0) 发送（e0210 泵 case 0x6f2fbd98 同 vt 同字段形互证）。')
    S.append('   FUN_6f2765e0（164B·ret 0x18·thiscall=选择集）＝选集逐员订单尝试聚合体：空选集返 0xdd；')
    S.append('     FUN_6f359d40（〔CGameUI+0x288〕+1）包裹→遍历 [eax+0xc] 链逐员 FUN_6f6806d0(六参透传, ecx=[esi+8])；')
    S.append('     返 0＝受理即出（返 0）；否则 edi=最小返码；FUN_6f358930（−1）包裹收尾。')
    S.append('     FUN_6f6806d0＝点单下发原语（IssueInstantPointOrderById 0x6f1e9140 内层·e0309 join）。')
    S.append('   FUN_6f1c02d0（124B·ret 0x10）＝迷雾位掩码查询体：edi=[this+0x34]＝CFogOfWarMap（E-0259 域 join）；')
    S.append('     点 {x,y}=[arg2]→钳 [+0x60]−1／[+0x6c]−1／负→0→esi<<[+0x68]→idx=x+y；')
    S.append('     表 A word[[+0x2c]+idx*2]&0xfff、表 B word[[+0x30]+idx*2]|0xf000→FUN_6f1c3010(表B值,表A值,arg1)')
    S.append('     （cdecl ret 0xc·ECX=CFogOfWarMap·4x3 状态矩阵 e0259 在档）→有 out 存之→返 (值&mask)!=0。')
    S.append('     壳 FUN_6f1bfcb0（45B·ret 0x14）＝test byte[a3],al(1)→返 1；否则 FUN_6f1c02d0(this,[a2],')
    S.append('     1<<(a1&0xff) 经 movzx 截 16 位,[a4],[a5])。⑨臂调用（FUN_6f1bfcb0）结果不读＝死值（R394 在档）。')
    S.append('   FUN_6f1c5010（33B·ret 8）＝虚槽委托薄包装：[[arg2]+0xec](arg2) 结果→FUN_6f1c4fe0(this,arg1,·)；')
    S.append('     e0264 F11 门1 真体读法（布尔化在 caller）join；⑨臂双站 0x6f3a6091/0x6f3a609f。')
    S.append('   FUN_6f38b940（230B·ret 0xc·非-thiscall：ecx=订单 id、edx=单位对象）＝右键分派带：')
    S.append('     FUN_6f34f3a0(1,0)→wf=[CGameUI+0x3bc]；arg6(q)==0 时：arg5==0→FUN_6f363830(&pt,订单id)＝交互带')
    S.append('     可行走覆载查询（e0134 join），否则 [arg5+0x20]&1==0→FUN_6f364120(wf,arg5,订单id)＝指示器请求')
    S.append('     （UnitAddIndicator 同形 e0318 join）；FUN_6f1b9690(&out,arg5) 解引用→订单 id∈{0xd000f attack,')
    S.append('     0xd0010 attackground}（常量池 0x6fa4a608/0x6fa4a67c·E-0310:348 勘误行）∧对象非空→种族字母门')
    S.append('     （dword[+0x30]>>0x18−0x41≤0x19＝\'A\'..\'Z\'）→FUN_6f6737c0(unit)→零则 FUN_6f6735c0(unit)')
    S.append('     （AutoCastButtonClick）→零则 FUN_6f673640(unit)；他订单直 FUN_6f673640(unit)；尾解引用计数释放。')
    S.append('     ⑩臂汇合尾站＝ecx=[mode+0x10]（订单 id）／edx=[ebp-0x8]／push q(0)（R394「FUN_6f38b940(this,…)」')
    S.append('     读法勘正候选＝首参实为订单 id 非 this）。')
    S.append('⑤ 事件对象字段业务名（②）：四事件类＝e0313 RTTI join（0x1a0064 CSpriteClickEvent／0x1a0065')
    S.append('   CGhostSpriteClickEvent／0x1a0066 CSpriteTrackEvent／0x1a0067 CGhostSpriteTrackEvent／0x1a006a')
    S.append('   CTrackableTrackEvent）；四 ctor（0x6f35edb0/6f35eea0/6f35ee00/6f35ef60）＝最小构造（+4/+0xc/+0x14..+0x24')
    S.append('   零清·+8=事件码·vt 末写）；+0x28 以后字段由发送方填：')
    S.append('   track 事件（FUN_6f36ec40 发送体·记录基 [ebp-0x8c]）：+0x1c..+0x23＝拾取位置 {x,y} qword；')
    S.append('   +0x24＝拾取上下文 dword（[ebp-0x38]）；+0x2c＝旧悬停实体句柄（[wf+0x240] 旧值·离场支实证）；')
    S.append('   +0x30＝新悬停实体句柄（⑧「三路解析」读）；+0x34＝入场旗（0=离场/1=入场·站 0x6f36f056/0x6f36f14d；')
    S.append('   e0313 hover 事件序 join）；发送＝wf slot4（[eax+0x10]）；0x1a006a 支→FUN_6f210b30（CTrackable::OnTrack）。')
    S.append('   click 事件（slot14 FUN_6f367c70·记录基 [ebp-0xb0]）：+0x1c..+0x23＝拾取位置 qword；+0x24＝[ebp-0x30]；')
    S.append('   +0x28＝[ebx+0x14]；+0x34/+0x38＝幽灵图句柄对（FUN_6f1fdaa0 \'+wgh\' CGhostImage 域·+0x38 站')
    S.append('   0x6f367f8e）＝⑦臂 FUN_6f1fdaa0([evt+0x38]) 读法闭合。')
    S.append('⑥ 光标 id {4,5,6,7} 资产对照（④）：功能轴＝e0262 R346 token 注册表字节重证：')
    S.append('   id 4＝InvalidTarget、5＝HoldItem、6＝Scroll、7＝Left（全 11 串见附录 C）；')
    S.append('   着色轴＝FUN_6f36d1a0 RGB 表 0x6f98dc24（3B×18·id*3 步进）id4=ffffff/id5=ffff00/id6=ff0000/')
    S.append('   id7=00ff00（id0..7 与 id0..3 四色周期相同·id8=ff0a20 破周期）；')
    S.append('   资产轴＝E-0130③ 口径：光标资产实走 UI\\Cursor\\*（9 名 BTNAcron/Human/NightElf/Orc/Undead Cursor')
    S.append('   .blp+.mdx）＋war3skins.txt 五节 Cursor=UI\\Cursor\\<Race>Cursor.mdl／PlacementCursor 键（皮肤轴·')
    S.append('   e0130 五引用点）；功能 id↔贴图逐 id 一一对应静态面不存在＝同模型按 id 着色/序列区分（e0262:352）。')
    S.append('')
    S.append('== R396 接续定谳（同刀第二段·沿留①②④）==')
    S.append('⑦ FUN_6f6737c0（156B·thiscall=单位）＝attack/attackground 战吼确认体：门 FUN_6f677e90→FUN_6f33d980')
    S.append('   （零→返 1）→节流计数 [0x6fb6a018]（dec 负→PRNG FUN_6f199400(0x6fbe610c)×4+4 重填·shld/shl ×4）→')
    S.append('   FUN_6f666d50（管理器目标点缓存读出·E-0249/E-0254 join）→FUN_6f33bcb0(unit, 后缀 5=Warcry, &pt, 0,')
    S.append('   0x10, 0, unit)（ack 族音组组合件·unitSound×后缀表 0x6fb696b4 {What,Pissed,Yes,YesAttack,Ready,')
    S.append('   Warcry,...}·E-0279 join）→返值==2 清计数／返值==1→返 0／否则返 1（setne）。')
    S.append('⑧ FUN_6f673640（83B·thiscall=单位）＝通用订单确认体：同门→FUN_6f666d50→FUN_6f33bcb0(unit, 后缀 2=Yes,')
    S.append('   &pt, 0,0,0)→布尔化返（==1）。两体＝FUN_6f38b940 特判支/兜底支的业务名锚（e0279「6 调用方全在')
    S.append('   0x6f673xxx 选择/点击带」口径互证）。')
    S.append('⑨ FUN_6f69feb0 单记录勘误＋邻接第二体：FUN_6f69feb0＝[0x6f69feb0,0x6f69ff93) 单记录 {vt 0x6f986d94,')
    S.append('   码 0xa0012, 子码 word 0x12}→FUN_6f69a1f0；体间 CC 垫 13B；第二体 [0x6f69ffa0,0x6f6a0052)＝')
    S.append('   UnitOrderBasic 发送体 {vt 0x6f986d7c, 码 0xa0010, 子码 word 0x10}→FUN_6f1c3330→FUN_6f2735e0→')
    S.append('   FUN_6f699f10 发送（ret 4·调用方清理语义沿留）。')
    S.append('⑩ FUN_6f2735e0（1453B·首间隙界）＝订单 realize 体（发送链公共步）：头段 push "Realizing %s for player')
    S.append('   %d"@0x6f974f70→FUN_6f273290(1,·)（通知/日志原语·Ghidra 伪码在库 join·另串 "mirror update only..."／')
    S.append('   "..."／"delta add %-20s %x:%x for player %d" 族）；读 [this+0x1ac]；全转录沿留。')
    S.append('')
    S.append('== 勘正候选（登记不翻原文·归属窗裁定）==')
    S.append('(a) R394/摘要「FUN_6f38b940(this, [mode+0x10], …)」首参读法——真字节＝ecx=[mode+0x10]（订单 id）、')
    S.append('    edx=[ebp-0x8]（对象）；vt 对比较实为订单 id 对常量池 0xd000f/0xd0010（非类 vtable）。')
    S.append('(b) R394 摘要「case（键 码−3·207 项）」——真字节＝表界 cmp 0xd8＋ja＝217 项（200 键＋17 NULL）。')
    S.append('(c) e0250:1688「分派族四体表」缺第五形 FUN_6f3ae6f0（R394 已登记，本刀Sender 码映射补全其链）。')
    S.append('')
    S.append('== 方法注记 ==')
    S.append('- 桥冷＝零桥 capstone 递归下降（.local/slot3-arms-ev/rdis.py＋disauto.py 复用·生成器 gen_pins.py 不入仓）；')
    S.append('- ugrep 相对路径假阴性一例（cwd 漂移致六 callee 身份查询全零→回仓库根重跑复原）＝「自检红先核自己」先例环境变体；')
    S.append('- FUN_6f353620 全表机械导出（.local/ctarget-names-ev/keys_6f353620.txt 工作件不入仓）。')
    S.append('')
    S.append('== 沿留移交（R397 起）==')
    S.append('① CGhostImage（\'+wgh\'）字段业务名全表（[+0x48] word bit10/bit8／[+0x60] bit0／[+0x280] bit0x400／')
    S.append('   [+0x20] bit1·0x1000／vt+0xf0/+0x100/+0x13c/+0x190 槽名——类布局专项）')
    S.append('② FUN_6f2735e0（1453B 订单 realize 体）全转录与 [0x6fbb81d4] 缺省值语义')
    S.append('③ 0xa0010 UnitOrderBasic 发送体（0x6f69ffa0→FUN_6f699f10）caller 面与 ret 4 调用清理语义')
    S.append('④ FUN_6f33d980（门体）／FUN_6f677e90（提交原语域）业务名')
    S.append('⑤ R394 沿留③（键码/配置键 id 键名·运行期）⑥⑥⑦ 照录（能力链余项／R393 ③④⑤⑥⑦）')
    S.append('')
    S.append('== 附录 A：站级钉值全表（PINS）==')
    for line in LINES:
        if line.startswith('[PASS]'):
            S.append(line)
    S.append('')
    S.append('== 附录 B：FUN_6f353620 命令错误码→串键全表（217 项；*＝缺省 NULL）==')
    for i in range(3, 3 + len(t)):
        if i in keys:
            sp, s = keys[i]
            S.append(f'  0x{i:02x} -> "{s}" @0x{sp:08x}')
        else:
            S.append(f'  0x{i:02x} -> *NULL')
    S.append('')
    S.append('== 附录 C：光标 token 串与 RGB 表 ==')
    for va, want in [(0x6f9895c0, 'Normal'), (0x6f9895c8, 'Select'), (0x6f9895d0, 'Target'),
                     (0x6f9895d8, 'TargetSelect'), (0x6f9895e8, 'InvalidTarget'), (0x6f9895f8, 'HoldItem'),
                     (0x6f989604, 'Scroll'), (0x6f98960c, 'Left'), (0x6f989614, 'Right'),
                     (0x6f95b308, 'Up'), (0x6f95b30c, 'Down')]:
        S.append(f'  0x{va:08x} "{cstr(va)}"')
    S.append(f'  RGB 表 0x6f98dc24 前 9 组（id*3 步进）＝ {" / ".join(rgb)}')
    S.append('')
    S.append('== 账目 ==')
    S.append('探针 evidence/parsers/probe_ctarget_names_ev.py；摘要 evidence/summaries/ctarget-names-ev-20261216.txt；')
    S.append('工作件（dis_*.txt/gen_pins.py/keys_6f353620.txt）留 .local/ctarget-names-ev/ 不入仓。')
    S.append('查库先行命中引用：E-0210（70 命令码表）／E-0250:38,113,123,148,200（0xdd=未识别订单）／')
    S.append('E-0310:348（attack=0xd000f/attackground=0xd0010 勘误行）／E-0313 R195（四事件类 RTTI＋hover 事件序）／')
    S.append('e0262 R346（光标 token 注册表＋着色表）／E-0130③（光标资产轴）／e0333i（HUD-EV8 selector 分派＋0xdd→cls0）／')
    S.append('E-0259（FUN_6f1c3010 迷雾态机）／e0309（FUN_6f6806d0 点单原语 join）／e0134（FUN_6f363830 join）／')
    S.append('e0318（FUN_6f364120 UnitAddIndicator join）／ui-audio-render-tail（FUN_6f6735c0=AutoCastButtonClick join）。')
    return '\n'.join(S) + '\n'


if __name__ == '__main__':
    summary = main()
    say('')
    say(f'PASS={PASS} FAIL={FAIL}')
    if '--write' in sys.argv:
        os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
        with open(SUMMARY_PATH, 'w', encoding='utf-8', newline='\n') as f:
            f.write(summary)
        h = hashlib.sha256(summary.encode('utf-8')).hexdigest()
        print(f'--write summary -> {SUMMARY_PATH} sha256 {h}')
    elif '--check' in sys.argv:
        h = hashlib.sha256(summary.encode('utf-8')).hexdigest()
        if os.path.exists(SUMMARY_PATH):
            with open(SUMMARY_PATH, 'rb') as f:
                disk = f.read()
            same = disk == summary.encode('utf-8')
            print(f'--check same={same} sha256 {h}')
            sys.exit(0 if same else 1)
        else:
            print(f'--check missing {SUMMARY_PATH}')
            sys.exit(1)
