#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
CAM-EXPLORE-EV CTargetMode slot9 进场回调体探针（R392·纯取证零码）— 零桥 capstone 直读（无 REA job；--write 双跑同哈希）。

消费面＝battle 台账 R388 沿留③「explore3-10 中站体级按需」余量：
  死窗留盘 .local/cam-edge-ev4/ explore3-10 逐件对账后唯一未闭中站＝0x6f38c45d 宿主
  （FUN_6f34f760 相机栈取顶体五 E8 消费者中唯一无库面者·explore5b 只留 0x60 邻域窗）。
  本探针体级定谳＝FUN_6f38c070＝CTargetMode vt slot9（+0x24）进场回调（.rdata 0x6f98bea4
  唯一安装·E8/E9 零直调）＋全形五段站级钉＋沿留新面登记。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台。
"""

import sys
import os
import io
import struct
import hashlib

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')

try:
    import capstone  # noqa: F401
except ImportError:
    capstone = None

GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
EXPECTED_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'cam-explore-ev-ctargetmode-slot9-20261215.txt')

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

FN = 0x6f38c070           # 体起点
FN_END = 0x6f38c6a8       # int3 垫起（体 [FN, FN_END) = 0x638B）
EXTENT = FN_END - FN


def va2off(va):
    for name, sva, vsz, raw, rsz in SECS:
        if sva <= va < sva + max(vsz, rsz):
            return raw + (va - sva)
    return None


def b(va, n):
    o = va2off(va)
    return DATA[o:o + n] if o is not None else b''


def f32(va):
    o = va2off(va)
    return struct.unpack_from('<f', DATA, o)[0] if o is not None else None


def call_target(site):
    """站 VA 处 E8 rel32 机械解目标。"""
    o = va2off(site)
    rel = struct.unpack_from('<i', DATA, o + 1)[0]
    return site + 5 + rel


def e9_target(site):
    o = va2off(site)
    rel = struct.unpack_from('<i', DATA, o + 1)[0]
    return site + 5 + rel


TB_BASE = 0x6f010000
TB = b(TB_BASE, 0x180000)


def census_callers(target):
    """全 .text E8/E9 直调普查。"""
    hits = []
    for i in range(len(TB) - 5):
        op = TB[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from('<i', TB, i + 1)[0]
            if TB_BASE + i + 5 + rel == target:
                hits.append((TB_BASE + i, chr(op)))
    return hits


def main():
    # ===== T0 环境自检 =====
    sha = hashlib.sha256(DATA).hexdigest()
    check(sha == EXPECTED_SHA, f'T0 Game.dll sha256 = {sha[:16]}…{sha[-8:]}')

    # ===== T1 体界 =====
    section('T1 FUN_6f38c070 体界（SEH 序言／尾 ret／int3 垫）')
    check(b(FN, 5) == bytes.fromhex('558bec6aff'),
          f'体起点 {FN:#x} 序言 push ebp; mov ebp,esp; push -1（SEH 形）＝ {b(FN, 5).hex()}')
    check(b(FN + 5, 5) == bytes.fromhex('68fbf98d6f'),
          f'SEH scope handler push 0x6f8df9fb @+5 ＝ {b(FN + 5, 5).hex()}')
    check(b(FN_END - 2, 2) == bytes.fromhex('5dc3'),
          f'体尾 pop ebp; ret @0x6f38c6a6 ＝ {b(FN_END - 2, 2).hex()}')
    check(b(FN_END, 3) == b'\xcc\xcc\xcc',
          f'体界 {FN:#x}..{FN_END:#x}（0x{EXTENT:X}B）尾 int3 垫 @0x6f38c6a8')

    # ===== T2 安装面＝CTargetMode vt slot9 =====
    section('T2 安装面＝CTargetMode vt 0x6f98be80 slot9（.rdata 唯一 imm32·E8/E9 零直调）')
    needle = struct.pack('<I', FN)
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
    check(len(hits) == 1 and hits[0] == ('.rdata', 0x6f98bea4),
          f'imm32 {FN:#x} 全节唯一命中＝.rdata @0x6f98bea4（实测 {[(n, hex(v)) for n, v in hits]}）')
    vt = struct.unpack_from('<12I', DATA, va2off(0x6f98be80))
    check(vt[9] == FN, f'CTargetMode vt+0x24 slot9 = {FN:#x}（表值直读实测 {vt[9]:#x}）')
    check(vt[0] == 0x6f031fb0 and vt[2] == 0x6f056af0,
          f'公共形状 slot0 AddRef=0x6f031fb0/slot2 注册薄门=0x6f056af0（e0335 join）')
    check(vt[3] == 0x6f3a09b0, f'CTargetMode slot3 事件臂表值＝0x6f3a09b0（新钉·各模式）')
    check(vt[7] == 0x6f39ca10, f'CTargetMode slot7 表值＝0x6f39ca10（新钉·各模式）')
    check(vt[10] == 0x6f390c40, f'CTargetMode slot10 取消槽表值＝0x6f390c40（各模式·e0340 CDragScrollMode slot10 同形）')
    col_self = struct.unpack_from('<I', DATA, va2off(0x6f98be7c))[0]
    check(col_self == 0x6fa867f0, f'vt[-1] @0x6f98be7c = 0x6fa867f0（CTargetMode COL·e0335 join·实测 {col_self:#x}）')
    col_next = struct.unpack_from('<I', DATA, va2off(0x6f98beac))[0]
    check(col_next == 0x6fa86844, f'0x6f98beac = 0x6fa86844＝CDragSelectMode vt[-1]（vt 0x30 步进布局直证·实测 {col_next:#x}）')
    callers = census_callers(FN)
    check(len(callers) == 0, f'E8/E9 → {FN:#x} 全 .text = {len(callers)} 站（虚槽面两通道之一）')

    # ===== T3 头段（CGameUI getter／CGameState／选集容器） =====
    section('T3 头段钉（本机玩家 glue→[+0x34] 选集容器；[edi+0x14] bit23/24 双旗）')
    check(call_target(0x6f38c0a8) == 0x6f34f3a0, f'0x6f38c0a8 call 机械解 = 0x6f34f3a0（CGameUI 单例 getter·WSIM-EV19 join）')
    check(b(0x6f38c0ad, 6) == bytes.fromhex('8b0d3842be6f'),
          'mov ecx,[0x6fbe4238]（CGameState 单例·e0257 join）')
    check(b(0x6f38c0b9, 6) == bytes.fromhex('8b80bc030000'),
          'mov eax,[eax+0x3bc]（CGameUI→wf·e0193a 事实B join）')
    check(b(0x6f38c0c2, 4) == bytes.fromhex('0fb74128'),
          'movzx eax,word [ecx+0x28]（CGameState+0x28 本机玩家 id word）')
    check(call_target(0x6f38c0c7) == 0x6f1c3330, f'0x6f38c0c7 call 机械解 = 0x6f1c3330（本机玩家 glue·e0250 FUN_6f372a90 同形 join）')
    check(b(0x6f38c0e0, 3) == bytes.fromhex('8b4034'),
          'mov eax,[eax+0x34]（glue→玩家选集容器·e0250 FUN_6f372a90 [+0x34] 同位 join）')
    check(b(0x6f38c0e6, 7) == bytes.fromhex('c7473400000000'),
          'mov [edi+0x34],0（模式槽清 0）')
    check(b(0x6f38c0d1, 6) == bytes.fromhex('81e100008000') and b(0x6f38c0d7, 6) == bytes.fromhex('81e200000001'),
          '[edi+0x14] 双旗掩码 and 0x800000（→bit23 [ebp-0x74]）/and 0x1000000（→bit24 [ebp-0x6c]）')

    # ===== T4 候选循环（快照 getter 双变体＋句柄表解＋'lga+' 门＋argmax） =====
    section('T4 候选循环钉（FUN_6f275300/6f275ed0 双快照＋[0x6fbe40a8] 句柄解＋argmax）')
    check(call_target(0x6f38c11f) == 0x6f275300, f'0x6f38c11f call 机械解 = 0x6f275300（选集快照 getter A·新钉）')
    check(call_target(0x6f38c267) == 0x6f275ed0, f'0x6f38c267 call 机械解 = 0x6f275ed0（选集快照 getter B·e0250 FUN_6f372a90 join）')
    check(b(0x6f38c124, 8) == bytes.fromhex('f30f100514e0986f'),
          'movss xmm0,[0x6f98e014]（argmax 初值读站）')
    init_bits = struct.unpack_from('<I', DATA, va2off(0x6f98e014))[0]
    v_init = f32(0x6f98e014)
    check(init_bits == 0xFF800000 and v_init == float('-inf'),
          f'0x6f98e014 = 0xFF800000（−inf 位型·argmax 起点非阈值·实测 {v_init}）')
    lg = bytes.fromhex('81790c6c67612b')
    cnt_lg = 0
    body = b(FN, EXTENT)
    pos = 0
    while True:
        i = body.find(lg, pos)
        if i < 0:
            break
        cnt_lg += 1
        pos = i + 1
    check(cnt_lg == 3, f"'lga+' 门 cmp [x+0xc],0x2b61676c 体内心 {cnt_lg} 站（{FN + body.find(lg):#x} 首站·E-0335 'lga+' join）")
    check(b(0x6f38c1d3, 4) == bytes.fromhex('837e2000'), '[esi+0x20]==0 活性门 @0x6f38c1d3（循一）')
    check(b(0x6f38c319, 4) == bytes.fromhex('837f2000'), '[edi+0x20]==0 活性门 @0x6f38c319（循二）')
    check(b(0x6f38c55d, 4) == bytes.fromhex('837a2000'), '[edx+0x20]==0 活性门 @0x6f38c55d（最佳面）')
    check(call_target(0x6f38c1df) == 0x6f399560 and call_target(0x6f38c32c) == 0x6f399560,
          'FUN_6f399560 双站机械解（e0335 CCommandBar 光标读法 join）')
    check(call_target(0x6f38c1ea) == 0x6f669690 and call_target(0x6f38c337) == 0x6f669690,
          'FUN_6f669690 双站机械解（评分核·新面沿留）')
    check(call_target(0x6f38c221) == 0x6f388b30 and call_target(0x6f38c24d) == 0x6f388b30,
          'FUN_6f388b30 候选收集双站机械解（新钉）')
    check(b(0x6f38c20f, 4) == bytes.fromhex('0f2f4598') and b(0x6f38c218, 5) == bytes.fromhex('f30f114598'),
          '循一 comiss xmm0,[ebp-0x68] @0x6f38c20f＋movss [ebp-0x68],xmm0 @0x6f38c218（best 更新对）')
    check(call_target(0x6f38c370) == 0x6f3f7ed0 and call_target(0x6f38c3d9) == 0x6f3f7ed0 and
          call_target(0x6f38c382) == 0x6f02fbf0 and call_target(0x6f38c3eb) == 0x6f02fbf0,
          '循二 AgentPtr 换持对（FUN_6f3f7ed0＋FUN_6f02fbf0 is-a·R389③ join）双站机械解')

    # ===== T5 相机栈取顶＋光标刷新＋0x1a0066/67 注册 =====
    section('T5 收尾段钉（FUN_6f1205ce typed-free／FUN_6f34f760 取顶／光标刷新／wf 注册对）')
    check(b(0x6f38c448, 10) == bytes.fromhex('6a006afe683828b86f50'),
          'FUN_6f1205ce 实参序列 push 0/push -2/push 0x6fb82838/push ptr（CAgentPtr<CUnit> typed-free·Storm!#403 join）')
    check(call_target(0x6f38c452) == 0x6f1205ce, f'0x6f38c452 call 机械解 = 0x6f1205ce')
    check(call_target(0x6f38c45d) == 0x6f34f760, f'0x6f38c45d call 机械解 = 0x6f34f760（相机栈取顶·ecx=[ebp-0x8c]=CGameUI·五消费体之一）')
    check(b(0x6f38c468, 2) == bytes.fromhex('3bc7'), 'cmp eax,edi（栈顶 vs this 幂等门 @0x6f38c468）')
    check(call_target(0x6f38c46e) == 0x6f362120, f'0x6f38c46e call 机械解 = 0x6f362120（光标内层·e0313 CSelectMode slot9 同形 join）')
    check(b(0x6f38c473, 7) == bytes.fromhex('83bbc001000000'), 'cmp [ebx+0x1c0],0（[wf+0x1c0] 门）')
    check(b(0x6f38c47e, 6) == bytes.fromhex('6a046a016a01'), 'FUN_6f369810 实参 (1,1,4) @0x6f38c47e')
    check(call_target(0x6f38c484) == 0x6f369810, f'0x6f38c484 call 机械解 = 0x6f369810（延迟光标 push）')
    check(b(0x6f38c48b, 6) == bytes.fromhex('6a006a006a04'), 'FUN_6f36d230 实参 (4,0,0) @0x6f38c48b')
    check(call_target(0x6f38c491) == 0x6f36d230 and call_target(0x6f38c498) == 0x6f36c240,
          'FUN_6f36d230/FUN_6f36c240 机械解（e0313 CSelectMode 同形·本体光标 id=4）')
    check(b(0x6f38c4a2, 5) == bytes.fromhex('6866001a00') and b(0x6f38c4a7, 5) == bytes.fromhex('6866001a00'),
          '0x1a0066 等值对双 push @0x6f38c4a2/0x6f38c4a7')
    check(b(0x6f38c4ac, 10) == bytes.fromhex('c783c401000001000000'),
          'mov [ebx+0x1c4],1（[wf+0x1c4]=1 置位站）')
    check(b(0x6f38c4be, 5) == bytes.fromhex('6867001a00') and b(0x6f38c4c3, 5) == bytes.fromhex('6867001a00'),
          '0x1a0067 等值对双 push @0x6f38c4be/0x6f38c4c3')
    check(b(0x6f38c4b6, 3) == bytes.fromhex('ff5008') and b(0x6f38c4c8, 3) == bytes.fromhex('ff5008'),
          'wf vt+8 注册双站（call [eax+8]·R390③ 注册槽 join）')

    # ===== T6 最佳面（hover 名字／AOE 指示） =====
    section('T6 最佳面钉（vt+0x2b0 名→FUN_6f36d870／vt+0x2bc/2b4/2c0→FUN_6f36d700）')
    check(b(0x6f38c56d, 6) == bytes.fromhex('ff90b0020000'), 'call [eax+0x2b0]（名字 getter·bit23 支）@0x6f38c56d')
    check(call_target(0x6f38c576) == 0x6f36d870, f'0x6f38c576 call 机械解 = 0x6f36d870（e0300 ③ 站 join·建筑幽灵互斥释）')
    check(b(0x6f38c58b, 6) == bytes.fromhex('ff90c0020000') and b(0x6f38c59c, 6) == bytes.fromhex('ff90bc020000') and
          b(0x6f38c5bc, 6) == bytes.fromhex('ff90b4020000'),
          'vt+0x2c0／vt+0x2bc／vt+0x2b4 三站（bit24 支·e0300 ②「贴图/直径/标志」join）')
    check(b(0x6f38c5a9, 8) == bytes.fromhex('f30f590598ad956f'),
          'mulss xmm0,[0x6f95ad98]（×2.0f 直径倍率站）')
    check(abs(f32(0x6f95ad98) - 2.0) < 1e-6, f'0x6f95ad98 = 2.0f（实测 {f32(0x6f95ad98)}）')
    check(call_target(0x6f38c5c5) == 0x6f36d700, f'0x6f38c5c5 call 机械解 = 0x6f36d700（e0300 ② 站 join·AOE 指示建槽 type=5）')

    # ===== T7 尾段（SELECTTARGET 取串／通知／脏标／模态窗表→闪选圈尾） =====
    section('T7 尾段钉（SELECTTARGET 串对象／0xfffed312／FUN_6f0576f0 三查→FUN_6f37a570）')
    check(b(0x6f38c5cf, 5) == bytes.fromhex('b9fc44996f'), 'mov ecx,0x6f9944fc（静态串对象·FUN_6f090b00 this）')
    check(b(0x6f9944fc, 12) == b'SELECTTARGET',
          f'0x6f9944fc = "SELECTTARGET"（12B·实测 {b(0x6f9944fc, 12).decode("ascii", "replace")}）')
    check(b(0x6f38c5ea, 6) == bytes.fromhex('c70012d3feff'), 'mov dword ptr [eax],0xfffed312（通知/事件 id 字面·eax=esp 副本 @0x6f38c5da）')
    check(call_target(0x6f38c5f4) == 0x6f356a60, f'0x6f38c5f4 call 机械解 = 0x6f356a60（新钉·体级按需沿留）')
    check(call_target(0x6f38c601) == 0x6f354fc0, f'0x6f38c601 call 机械解 = 0x6f354fc0（脏标站·E-0255 join）')
    check(b(0x6f38c606, 5) == bytes.fromhex('b902000000') and b(0x6f38c616, 5) == bytes.fromhex('b912010000') and
          b(0x6f38c631, 5) == bytes.fromhex('b913010000'),
          'FUN_6f0576f0 三查 (2/0x112/0x113) 常量站')
    check(call_target(0x6f38c60b) == 0x6f0576f0 and call_target(0x6f38c61b) == 0x6f0576f0 and
          call_target(0x6f38c636) == 0x6f0576f0 and call_target(0x6f38c658) == 0x6f37a570,
          'FUN_6f0576f0 三站＋FUN_6f37a570 机械解（e0335「0x112/0x113 键查询→FUN_6f37a570」闪选圈尾 join）')
    check(call_target(0x6f38c69f) == 0x6f771125, f'0x6f38c69f call 机械解 = 0x6f771125（R391 读法注记＝MSVC /GS cookie 配对·无业务语义·消费可忽略）')

    say('')
    say(f'## 结果: {PASS} PASS / {FAIL} FAIL')
    return 0 if FAIL == 0 else 1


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
