#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
CAM-EDGE-EV3 边缘滚动生产体取证窗（R340·纯取证零码）— 零桥静态探针 v2
证据登记面：
  - e0213.md 增补（R340）A 面：8 方向码生产链全闭 + caseD_1 门链/跳表 + 双轴驱动体级
  - e0340.md 增补（R340）C 面：CDragScrollMode slot3 信号转发 + 相机栈顶 + CSimpleConsole + slot15 装载
  - e0262.md 增补（R340）B 面：FUN_6f36d230 光标枚举↔token 语料对照（e0130 未决⑥收口面）
零桥 capstone 直读（无 REA job；--write 双跑同哈希）。
"""

import sys
import os
import io
import struct
import hashlib

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')

try:
    import capstone
except ImportError:
    capstone = None

GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
EXPECTED_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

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
    return data, secs, img_base


def va2off(secs, va):
    for name, sva, vsz, raw, rsz in secs:
        if sva <= va < sva + max(vsz, rsz):
            o = raw + (va - sva)
            if o < raw + rsz:
                return o
    return None


def bytes_at(data, secs, va, n):
    o = va2off(secs, va)
    if o is None:
        return None
    return data[o:o + n]


def read_dword(data, secs, va):
    b = bytes_at(data, secs, va, 4)
    if b is None or len(b) < 4:
        return None
    return struct.unpack_from('<I', b)[0]


def read_float(data, secs, va):
    b = bytes_at(data, secs, va, 4)
    if b is None or len(b) < 4:
        return None
    return struct.unpack_from('<f', b)[0]


def e8_callers(data, secs, target, lo=None, hi=None):
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    t_name, t_va, t_vsz, t_raw, t_rsz = [s for s in secs if s[0] == '.text'][0]
    tb = data[t_raw:t_raw + t_rsz]
    res = []
    pos = 0
    lo_off = (lo - t_va) if lo else 0
    hi_off = (hi - t_va) if hi else len(tb)
    while True:
        idx = tb.find(b'\xe8', pos, hi_off)
        if idx == -1:
            break
        if idx + 5 <= len(tb) and idx >= lo_off:
            rel = struct.unpack_from('<i', tb, idx + 1)[0]
            if (t_va + idx + 5 + rel) & 0xffffffff == target:
                res.append(t_va + idx)
        pos = idx + 1
    return res


def disasm_at(data, secs, va, n):
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    o = va2off(secs, va)
    return list(md.disasm(data[o:o + n], va))


def joins(ins):
    return ' | '.join(f'{i.mnemonic} {i.op_str}' for i in ins)


def rtti_name(data, secs, vt_va):
    b = bytes_at(data, secs, vt_va - 4, 4)
    if b is None:
        return None
    col = struct.unpack_from('<I', b)[0]
    co = va2off(secs, col)
    if co is None:
        return None
    td = struct.unpack_from('<I', data, co + 12)[0]
    to = va2off(secs, td + 8)
    if to is None:
        return None
    end = data.find(b'\x00', to, to + 128)
    return data[to:end].decode('ascii', 'replace')


def vt_slots(data, secs, vt_va, n):
    o = va2off(secs, vt_va)
    if o is None:
        return None
    return [struct.unpack_from('<I', data, o + 4 * k)[0] for k in range(n)]


def main():
    if capstone is None:
        print('capstone missing — probe cannot run')
        return 2

    sha = hashlib.sha256(open(GAME_DLL, 'rb').read()).hexdigest()
    check(sha == EXPECTED_SHA, f'0 Game.dll sha256 = {sha[:8]}…{sha[-5:]}')
    data, secs, img_base = load_pe(GAME_DLL)

    # ============ S1 FUN_6f342730 8 方向 → 光标枚举跳表 ============
    section('S1 FUN_6f342730 dir→cursor_id 跳表 @0x6f34285c（10 项，dir-1 索引）')
    jt = [read_dword(data, secs, 0x6f34285c + 4 * k) for k in range(10)]
    check(all(jt), f'S1 跳表 10 项全读 {[hex(x) for x in jt]}')
    expect = {1: 0xc, 2: 0xd, 4: 0xa, 5: 0xe, 6: 0x10, 8: 0xb, 9: 0xf, 10: 0x11}
    arm_targets = {
        0x6f3427da: 0xc, 0x6f3427e1: 0xd, 0x6f3427e8: 0xa, 0x6f3427ef: 0xb,
        0x6f3427f6: 0xe, 0x6f3427fd: 0xf, 0x6f342804: 0x10, 0x6f34280b: 0x11,
        0x6f342810: None,
    }
    for d in range(1, 11):
        entry = jt[d - 1]
        cid = arm_targets.get(entry, '?')
        if d in expect:
            check(cid == expect[d],
                  f'S1 dir={d} → entry {entry:#x} → cursor_id {cid:#x}（期望 {expect[d]:#x}）')
        else:
            check(cid is None,
                  f'S1 dir={d}（非法码）→ entry {entry:#x} → 汇合点 0x6f342810（无光标切换）')
    for a, cid in sorted(arm_targets.items()):
        if cid is None:
            continue
        b = bytes_at(data, secs, a, 7)
        if a == 0x6f34280b:
            # 尾臂无 jmp——直落汇合点 0x6f342810（mov ecx, edi = 8b cf）
            check(b[:5] == b'\xbe' + struct.pack('<I', cid) and b[5:7] == b'\x8b\xcf',
                  f'S1 臂 0x{a:08x} = mov esi,{cid:#x}; 直落 0x6f342810（字节 {b.hex()}）')
        else:
            check(b[:5] == b'\xbe' + struct.pack('<I', cid) and b[5] == 0xeb,
                  f'S1 臂 0x{a:08x} = mov esi,{cid:#x}; jmp 0x6f342810（字节 {b.hex()}）')

    # ============ S2 FUN_6f342730 双轴位分解 + 尾段链 ============
    section('S2 FUN_6f342730 双轴位分解＋尾段光标施加链')
    t2730 = joins(disasm_at(data, secs, 0x6f342730, 0x130))
    check('test bl, 1 | je 0x6f34275f' in t2730, 'S2 bit0(&1) 门 @0x6f342744')
    check('push 1 | push edi | call 0x6f347970' in t2730,
          'S2 bit0 → FUN_6f347970(active, 1, speed)（Y 轴 up 槽）')
    check('push 0 | push edi | call 0x6f347970' in t2730,
          'S2 bit1 → FUN_6f347970(active, 0, speed)（Y 轴 down 槽）')
    check('push 0 | push edi | call 0x6f343290' in t2730,
          'S2 bit2 → FUN_6f343290(active, 0, speed)（X 轴 left 槽）')
    check('push 1 | push edi | call 0x6f343290' in t2730,
          'S2 bit3 → FUN_6f343290(active, 1, speed)（X 轴 right 槽）')
    check('call 0x6f34f3a0' in t2730 and 'mov edi, dword ptr [eax + 0x3bc]' in t2730,
          'S2 尾段 FUN_6f34f3a0()→[CGameUI+0x3bc]=wf')
    check('call 0x6f36c240' in t2730, 'S2 尾段 FUN_6f36c240()（清滚动着色）')
    check('call 0x6f369810' in t2730, 'S2 尾段 FUN_6f369810(1,0,0)')
    check('call 0x6f36d230' in t2730, 'S2 尾段 FUN_6f36d230(cursor_id,0,0)')
    check('mov dword ptr [edi + 0x1c0], 1' in t2730, 'S2 尾段 [wf+0x1c0]=1（滚动态旗）')
    check('mov dword ptr [edi + 0x1c0], esi' in t2730 and 'call 0x6f3697c0' in t2730,
          'S2 停滚支 [wf+0x1c0]=0 + FUN_6f3697c0()（弹延迟光标）')

    # ============ S3 双轴驱动 FUN_6f347970 / FUN_6f343290 体级 ============
    section('S3 双轴驱动 FUN_6f347970(Y)/FUN_6f343290(X) 体级')
    c970 = e8_callers(data, secs, 0x6f347970)
    c290 = e8_callers(data, secs, 0x6f343290)
    in_2730 = lambda a: 0x6f342730 <= a < 0x6f342730 + 0x130
    check(len(c970) == 2 and all(in_2730(a) for a in c970),
          f'S3 FUN_6f347970 E8 恰 2 全在 FUN_6f342730 {c970 and [hex(x) for x in c970]}')
    check(len(c290) == 2 and all(in_2730(a) for a in c290),
          f'S3 FUN_6f343290 E8 恰 2 全在 FUN_6f342730 {c290 and [hex(x) for x in c290]}')
    t970 = joins(disasm_at(data, secs, 0x6f347970, 0x180))
    t290 = joins(disasm_at(data, secs, 0x6f343290, 0x180))
    check('mov esi, dword ptr [edi + ebx*4 + 0x45c]' in t970,
          'S3 FUN_6f347970 槽基 [cam+0x45c+axis*4]（Y 轴 tweener 句柄槽对）')
    check('mov esi, dword ptr [edi + ebx*4 + 0x454]' in t290,
          'S3 FUN_6f343290 槽基 [cam+0x454+axis*4]（X 轴 tweener 句柄槽对）')
    check('movss xmm0, dword ptr [0x6f951ea8]' in t970, 'S3 970 速度基常量 [0x6f951ea8]')
    check('movss xmm0, dword ptr [0x6f951eac]' in t290, 'S3 290 速度基常量 [0x6f951eac]')
    v1 = read_float(data, secs, 0x6f951ea8) or 0
    v2 = read_float(data, secs, 0x6f951eac) or 0
    check(abs(v1 - 3000.0) < 0.5 and abs(v2 - 3000.0) < 0.5,
          f'S3 [0x6f951ea8]/[0x6f951eac] = 3000.0f 双常量（直读 {v1:.1f}/{v2:.1f}）')
    check('mov ecx, ebx' in t970 and 'call 0x6f3469c0' in t970,
          'S3 970 符号位 FUN_6f3469c0(axis)（ST(0) 返 ±1.0f，fmul 消费）')
    check('mov ecx, ebx' in t290 and 'call 0x6f3469c0' in t290,
          'S3 290 符号位 FUN_6f3469c0(axis)')
    check('subss xmm1, dword ptr [0x6fb696f8]' in t290,
          'S3 290 X 轴角偏置 [0x6fb696f8]（BSS 运行期相机朝向源）')
    check('call 0x6f771fb6' in t970 and 'call 0x6f77212e' in t970,
          'S3 970 sin/cos 对（E-0323 勘正在档 6f771fb6=sin/6f77212e=cos）')
    check('call 0x6f771fb6' in t290 and 'call 0x6f77212e' in t290,
          'S3 290 sin/cos 对')
    check('lea ecx, [edi + 0x1a4]' in t970 and 'call 0x6f03e6e0' in t970,
          'S3 970 尾段 FUN_6f03e6e0([cam+0x1a4], &X, &Y, &out, DAT_6fbb81d4)')
    check('lea ecx, [edi + 0x1a4]' in t290 and 'call 0x6f03e6e0' in t290,
          'S3 290 尾段 FUN_6f03e6e0 同构')
    check('mov dword ptr [edi + ebx*4 + 0x45c], eax' in t970,
          'S3 970 句柄写回 [cam+0x45c+axis*4]=out')
    check('mov dword ptr [edi + ebx*4 + 0x454], eax' in t290,
          'S3 290 句柄写回 [cam+0x454+axis*4]=out')
    check('push 0x6fbb81d4 | mov ecx, esi | call 0x6f0467f0' in t970,
          'S3 970 active==0 支 FUN_6f0467f0(句柄, DAT_6fbb81d4) 取消修饰符')
    check('push 0x6fbb81d4 | mov ecx, esi | call 0x6f0467f0' in t290,
          'S3 290 active==0 支 FUN_6f0467f0 同构')
    check('mov dword ptr [edi + ebx*4 + 0x45c], 0' in t970,
          'S3 970 清槽 [cam+0x45c+axis*4]=0')
    check('mov dword ptr [edi + ebx*4 + 0x454], 0' in t290,
          'S3 290 清槽 [cam+0x454+axis*4]=0')
    b = bytes_at(data, secs, 0x6f3469c0, 29)
    check(b[7:11] == struct.pack('<I', 0xbf800000) and b[18:22] == struct.pack('<I', 0x3f800000),
          f'S3 FUN_6f3469c0 字节钉 0xbf800000@+7/0x3f800000@+18 双常量')

    # ============ S4 MovementModifier / 修饰符取消 ============
    section('S4 FUN_6f03e6e0 MovementModifier 构造 + FUN_6f0467f0 取消')
    t3e0 = joins(disasm_at(data, secs, 0x6f03e6e0, 0x74))
    check('push 0xc7' in t3e0 and 'push 0x6f9529d8' in t3e0 and 'call 0x6f120628' in t3e0,
          'S4 Ordinal_401(·, 0x6f9529d8, 0xc7) 工厂')
    check('mov dword ptr [esi + 4], 0 | mov dword ptr [esi + 8], 0xffffffff | mov dword ptr [esi + 0xc], 0xffffffff' in t3e0,
          'S4 修饰符初值 [+4]=0/[+8]=-1/[+0xc]=-1')
    check('mov dword ptr [esi], 0x6f9529b8' in t3e0, 'S4 vt 写站 [obj]=0x6f9529b8')
    check(rtti_name(data, secs, 0x6f9529b8) == '.?AVMovementModifier@@',
          'S4 vt 0x6f9529b8 RTTI = .?AVMovementModifier@@')
    slots = vt_slots(data, secs, 0x6f9529b8, 6)
    check(slots[:6] == [0x6f031fb0, 0x6f03b980, 0x6f043e10, 0x6f043d80, 0x6f043e40, 0x6f043e60],
          f'S4 MovementModifier vt 前 6 槽 {[hex(x) for x in slots]}')
    t670 = joins(disasm_at(data, secs, 0x6f0467f0, 0x5e))
    check('call 0x6f037350' in t670 and 'call 0x6f10c980' in t670,
          'S4 FUN_6f0467f0 = FUN_6f037350 注册表查 → FUN_6f10c980 移除')

    # ============ S5 CCameraWar3 vt 17 槽补钉 ============
    section('S5 CCameraWar3 vt 0x6f98b37c 补钉（slot6/8/9/12）')
    vtc = vt_slots(data, secs, 0x6f98b37c, 17)
    check(vtc[4] == 0x6f0562e0 and vtc[5] == 0x6f056300,
          f'S5 slot4/5 = 0x6f0562e0/300（模式族标准体）')
    check(vtc[6] == 0x6f038eb0, f'S5 slot6 = 0x6f038eb0（E-0108 注册体形）{hex(vtc[6])}')
    check(vtc[12] == 0x6f038ba0 and bytes_at(data, secs, 0x6f038ba0, 2) == b'\xc2\x04',
          f'S5 slot12 = 0x6f038ba0 = ret 4 空桩（字节 {bytes_at(data, secs, 0x6f038ba0, 2).hex()}）')
    check(vtc[8] == 0x6f3428e0, 'S5 slot8 = 0x6f3428e0（缺省初始化器，CAM-EV4 在档）')
    check(vtc[9] == 0x6f341950, 'S5 slot9 = 0x6f341950（快照序列化器→14 槽批量重派发）')
    t950 = joins(disasm_at(data, secs, 0x6f341950, 0x180))
    check('mov edx, dword ptr [esi + 0xcc]' in t950 and 'call dword ptr [edx + 0xc]' in t950,
          'S5 slot9 体首槽 +0xcc 起 vt[3] 重派发')
    for off in (0xcc, 0xe4, 0xfc, 0x114, 0x12c, 0x144, 0x15c, 0x174, 0x18c,
                0x1a4, 0x1b4, 0x1d0, 0x468, 0x4ac):
        check(f'[esi + {off:#x}]' in t950,
              f'S5 slot9 批量重派发槽 [cam+{off:#x}]')

    # ============ S6 caseD_1 方向码分派跳表 ============
    section('S6 FUN_6f343dd0 caseD_1 方向码跳表')
    idx_table = list(bytes_at(data, secs, 0x6f344328, 11))
    check(idx_table == [0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0x8b],
          f'S6 码表 @0x6f344328 = {idx_table}（code3/code7→1 拒绝，{1,2,4,5,6,8,9,10}→0 滚动臂，code11→0x8b 逸出）')
    jt6 = [read_dword(data, secs, 0x6f344320 + 4 * k) for k in range(8)]
    check(jt6[0] == 0x6f343e54 and jt6[1] == 0x6f343f66,
          f'S6 跳表 @0x6f344320 slot0={jt6[0]:#x}(滚动臂) slot1={jt6[1]:#x}(拒绝)')

    # ============ S7 滚动臂六门链 ============
    section('S7 鼠标滚动臂六门链字节钉')
    t7 = joins(disasm_at(data, secs, 0x6f343e54, 0x90))
    check('call 0x6f3436b0' in t7 and 'jne 0x6f343f66' in t7,
          'S7 门1 FUN_6f3436b0()==0（[cam+0x464] 句柄门）')
    check('cmp dword ptr [esi + 0x30], eax | jne 0x6f343f66' in t7,
          'S7 门2 [cam+0x30]==0（mousescrolldisable 旗）')
    check('cmp dword ptr [ebx + 0x1ac], eax | je 0x6f343f66' in t7,
          'S7 门3 [CGameUI+0x1ac]!=0（在局旗）')
    check('cmp dword ptr [ebp - 4], eax | jne 0x6f343f66' in t7,
          'S7 门4 local_8==0（当前模式 vt+0x18）')
    check('mov ecx, dword ptr [ebx + 0x24c] | cmp dword ptr [ecx + 0xa0], 0 | jne 0x6f34430f' in t7,
          'S7 门5 [sel+0xa0]==0（非框选门）')
    check('mov ecx, dword ptr [ebx + 0x250] | call 0x6f374ae0 | test eax, eax | jne 0x6f34430f' in t7,
          'S7 门6 FUN_6f374ae0()==0（非拖拽门）')
    check('movss xmm0, dword ptr [esi + 0x4fc]' in t7 and 'push 1' in t7 and 'call 0x6f342730' in t7,
          'S7 尾段 FUN_6f342730(dir, active, speed=[cam+0x4fc], is_mouse=1)')

    # ============ S8 键盘滚动臂 ============
    section('S8 键盘方向键→FUN_6f342730 四臂')
    kb_arms = {
        '0x204 → dir 4': (0x6f344081, 4),
        '0x205 → dir 1': (0x6f344109, 1),
        '0x206 → dir 8': (0x6f3440e1, 8),
        '0x207 → dir 2': (0x6f3440ba, 2),
    }
    for label, (va, d) in kb_arms.items():
        t = joins(disasm_at(data, secs, va, 0x30))
        ok = ('movss xmm0, dword ptr [esi + 0x500]' in t
              and (f'push {d}' in t) and 'call 0x6f342730' in t
              and ('push 0' in t or 'push eax' in t))
        check(ok, f'S8 {label}（speed=[cam+0x500], is_mouse=0, push {d}）')
    # 键值判别结构：0x204 直接 cmp；0x205/206/207 用 sub eax,0x205 + dec eax 链
    t_kb = joins(disasm_at(data, secs, 0x6f343ffc, 0x130))
    check('cmp eax, 0x204' in t_kb and 'sub eax, 0x205' in t_kb,
          'S8 键值判别 = cmp 0x204 + sub 0x205/dec 链')

    # ============ S9 cam vt[3] 直呼站三件 ============
    section('S9 CCameraWar3 vt[3] 直呼站全谱（mode 转发 3 站）')
    for va in (0x6f3a0f8c, 0x6f3a5ddc, 0x6f3a6a55):
        b = bytes_at(data, secs, va, 3)
        check(b == b'\xff\x52\x0c',
              f'S9 直呼站 0x{va:08x} = call dword ptr [edx+0xc]（字节 {b.hex()}）')
    tf760 = joins(disasm_at(data, secs, 0x6f34f760, 0x2e))
    check('cmp dword ptr [ecx + 0x1bc], 0 | je 0x6f34f787' in tf760,
          'S9 FUN_6f34f760 相机栈 peek [X+0x1bc] 计数门')
    check('mov eax, dword ptr [ecx + 0x1c0] | lea eax, [eax + edx*4] | add eax, -4 | mov eax, dword ptr [eax]' in tf760,
          'S9 栈顶取 [X+0x1c0+(n-1)*4]')

    # ============ S10 CDragScrollMode slot3 信号转发头 ============
    section('S10 CDragScrollMode slot3 信号 id 判别头')
    tfcd0 = joins(disasm_at(data, secs, 0x6f39fcd0, 0x50))
    check('cmp eax, 0x1a0068 | ja 0x6f39fd07' in tfcd0, 'S10 id 上界 0x1a0068')
    check('sub eax, 0x1a0064 | je 0x6f39fcf5' in tfcd0, 'S10 id 0x1a0064 → 0x6f3a5da0')
    check('dec eax | jne 0x6f39fd0e' in tfcd0, 'S10 id 0x1a0065 → 0x6f3a0f50')
    check('jmp 0x6f3a6a00' in tfcd0, 'S10 id 0x1a0068 → 0x6f3a6a00')
    check('cmp eax, 0x400500c9' in tfcd0 and 'jmp 0x6f3a4fa0' in tfcd0,
          'S10 id 0x400500c9 → FUN_6f3a4fa0（中键拖拽，R335 C⑥ 在档）')

    # ============ S11 三转发容器 [+0x28] 子类型门 ============
    section('S11 转发容器 [+0x28] 门（1/4=滚动转发 / 2=拖拽启动）')
    tf50 = joins(disasm_at(data, secs, 0x6f3a0f50, 0x4e))
    check('cmp eax, 1 | je 0x6f3a0f71 | cmp eax, 4 | jne 0x6f3a0f96' in tf50,
          'S11 0x6f3a0f50（0x1a0065）仅 [msg+0x28]∈{1,4}')
    check('mov ecx, dword ptr [esi + 0x250] | call 0x6f373650' in tf50,
          'S11 停拖拽 FUN_6f373650')
    check('call 0x6f34f760' in tf50 and 'push edi | call dword ptr [edx + 0xc]' in tf50,
          'S11 FUN_6f34f760 栈顶相机取 + push edi(msg) → [[cam]+0xc] 转发')
    ta00 = joins(disasm_at(data, secs, 0x6f3a6a00, 0x66))
    check('cmp edx, 2 | jne 0x6f3a6a5f' in ta00, 'S11 0x6f3a6a00（0x1a0068）三分 {1,4,2}')
    check('lea edx, [edi + 0x1c] | push edx | call 0x6f3739e0' in ta00,
          'S11 [msg+0x28]==2 → FUN_6f3739e0([msg+0x1c])（拖拽启动）')
    tda0 = joins(disasm_at(data, secs, 0x6f3a5da0, 0x50))
    check('cmp eax, 1 | je 0x6f3a5dc1 | cmp eax, 4 | jne 0x6f3a5de6' in tda0,
          'S11 0x6f3a5da0（0x1a0064）同 {1,4} 门')
    check('call 0x6f356e50' in tf50 and 'call 0x6f356e50' in ta00,
          'S11 尾段 FUN_6f356e50（模式清理）')

    # ============ S12 FUN_6f36d230 光标设置体 ============
    section('S12 FUN_6f36d230 双跳表 + 尾写 + 着色链')
    td230 = joins(disasm_at(data, secs, 0x6f36d230, 0x210))
    check('call 0x6f34f3a0' in td230 and 'call 0x6f0ca020' in td230 and 'call 0x6f0a3300' in td230,
          'S12 头段 FUN_6f34f3a0→FUN_6f0ca020→FUN_6f0a3300（光标组件）')
    check('cmp dword ptr [ebx + 0x1c0], 0 | jne 0x6f36d425' in td230,
          'S12 再入门 [wf+0x1c0]!=0 → return')
    check('movzx eax, byte ptr [edi + 0x6f36d450] | jmp dword ptr [eax*4 + 0x6f36d438]' in td230,
          'S12 双跳表 idx @0x6f36d450 / jt @0x6f36d438')
    idx12 = list(bytes_at(data, secs, 0x6f36d450, 18))
    check(idx12 == [0, 1, 1, 1, 2, 3, 3, 3, 3, 4, 5, 5, 5, 5, 5, 5, 5, 5],
          f'S12 idx 表 18 字节 = {idx12}（id0→jt1[0]; 1..3→jt1[1]; 4→jt1[2]; 5..9→jt1[3]; 10..17→jt1[5]）')
    jt12a = [read_dword(data, secs, 0x6f36d438 + 4 * k) for k in range(6)]
    check(jt12a == [0x6f36d3a7, 0x6f36d38c, 0x6f36d395, 0x6f36d39e, 0x6f36d3c7, 0x6f36d29e],
          f'S12 jt1 6 项 = {[hex(x) for x in jt12a]}')
    jt12b = [read_dword(data, secs, 0x6f36d464 + 4 * k) for k in range(8)]
    check(jt12b == [0x6f36d2bd, 0x6f36d2d8, 0x6f36d2f3, 0x6f36d371, 0x6f36d30e, 0x6f36d335, 0x6f36d35c, 0x6f36d365],
          f'S12 jt2 8 项 = {[hex(x) for x in jt12b]}')
    check('mov dword ptr [ebx + 0x1ac], edi' in td230, 'S12 尾写 [wf+0x1ac]=cursor_id')
    check('call 0x6f36d1a0' in td230, 'S12 尾段 FUN_6f36d1a0（着色）')
    check('mov dword ptr [ebp - 0x14], 5' in td230, 'S12 id4 → token 5（放置族）')
    check('call 0x6f6fe6d0' in td230 and 'call 0x6f051310' in td230 and 'call 0x6f186f40' in td230 and 'call 0x6f04f1a0' in td230,
          'S12 id4 放置臂 FUN_6f6fe6d0 + FUN_6f051310 + FUN_6f186f40(·,0x15) + FUN_6f04f1a0')

    # ============ S13 光标 token 对构造 ============
    section('S13 方向 token 对构造（FUN_6f36d230 内）')
    td2 = joins(disasm_at(data, secs, 0x6f36d29e, 0x120))
    check('mov dword ptr [ebp - 0x10], 6' in td2, 'S13 token 基 [ebp-0x10]=6（Scroll）')
    for tid in (7, 8, 9, 0xa):
        lit = f'{tid:#x}' if tid >= 0xa else str(tid)
        check(f'mov dword ptr [ebp - 0xc], {lit}' in td2,
              f'S13 子 token {tid} 臂存在')
    for extra in (7, 8):
        check(f'mov dword ptr [ebp - 8], {extra}' in td2,
              f'S13 对角支 [ebp-8]={extra}（第二 token）')
    check('call 0x6f186590' in td2, 'S13 FUN_6f186590 token 设定原语')
    t590 = joins(disasm_at(data, secs, 0x6f186590, 0x120))
    check('mov esi, dword ptr [ebx + 0x30]' in t590 and 'call 0x6f1837e0' in t590 and 'call 0x6f182ce0' in t590,
          'S13 FUN_6f186590 = sprite token 核心（[obj+0x30] → FUN_6f1837e0 → FUN_6f182ce0）')

    # ============ S14 FUN_6f36d1a0 着色 + RGB 表 ============
    section('S14 FUN_6f36d1a0 着色 + RGB 30B 表 @0x6f98dc24')
    td1a0 = joins(disasm_at(data, secs, 0x6f36d1a0, 0x90))
    check('cmp edx, 8 | jne 0x6f36d1ed' in td1a0, 'S14 id==8 特支')
    check('movzx ecx, word ptr [ecx + 0x28] | call 0x6f3266b0' in td1a0,
          'S14 id8 → FUN_6f3266b0（运行期玩家色表 [DAT_6fbe6194+idx*4]）')
    check('movzx ecx, byte ptr [edx + edx*2 + 0x6f98dc24]' in td1a0,
          'S14 默认支 3 字节 RGB 表 @0x6f98dc24（id*3 步进）')
    check('call 0x6f18ebc0' in td1a0, 'S14 尾段 FUN_6f18ebc0(esi, &dword, 5) 写 tint')
    rgb = bytes_at(data, secs, 0x6f98dc24, 27)
    expect_rgb = bytes.fromhex('ffffff' 'ffff00' 'ff0000' '00ff00' 'ffffff' 'ffff00' 'ff0000' '00ff00' 'ff0a20')
    check(rgb == expect_rgb,
          f'S14 RGB 表 9 组（27B）= {rgb.hex()}')
    t266 = joins(disasm_at(data, secs, 0x6f3266b0, 0x1c))
    check('call 0x6f324c90' in t266 and 'call 0x6f31f0d0' in t266
          and 'mov ecx, dword ptr [0x6fbe6194]' in t266 and 'lea eax, [ecx + eax*4]' in t266,
          'S14 FUN_6f3266b0 = [DAT_6fbe6194 + idx*4] 变址取色（前置 6f324c90/6f31f0d0）')
    tbc0 = joins(disasm_at(data, secs, 0x6f18ebc0, 0x12))
    check('push dword ptr [ebp + 8] | push 1 | call 0x6f18e880' in tbc0,
          'S14 FUN_6f18ebc0 = FUN_6f18e880(1, color) 封装')

    # ============ S15 token 语料注册表 ============
    section('S15 光标 token 语料注册表 FUN_6f3351a0（12 站）')
    ins1a0 = disasm_at(data, secs, 0x6f3351a0, 0xe0)
    mov_edx = [int(i.op_str.split(',')[1], 16) for i in ins1a0
               if i.mnemonic == 'mov' and i.op_str.startswith('edx, 0x6f')]
    check(mov_edx == [0x6f9895c0, 0x6f9895c8, 0x6f9895d0, 0x6f9895d8, 0x6f9895e8,
                      0x6f9895f8, 0x6f9895f8, 0x6f989604, 0x6f98960c, 0x6f989614,
                      0x6f95b308, 0x6f95b30c],
          f'S15 token 串序列（12 项，HoldItem×2）= {[hex(x) for x in mov_edx]}')
    str_at = lambda va: bytes_at(data, secs, va, 16).split(b'\x00')[0].decode('ascii', 'replace')
    names = [str_at(va) for va in mov_edx]
    check(names == ['Normal', 'Select', 'Target', 'TargetSelect', 'InvalidTarget',
                    'HoldItem', 'HoldItem', 'Scroll', 'Left', 'Right', 'Up', 'Down'],
          f'S15 token 名表 = {names}')
    idxs = []
    for i in ins1a0:
        if i.mnemonic == 'push':
            try:
                v = int(i.op_str, 0)
            except ValueError:
                continue
            if 0 <= v <= 0xa:
                idxs.append(v)
    check(idxs == [0, 1, 2, 3, 4, 5, 5, 6, 7, 8, 9, 0xa],
          f'S15 token 索引序列 = {idxs}（HoldItem 双注册 id5）')
    check(all(i.op_str == '0x6f18e490' for i in ins1a0 if i.mnemonic == 'call'),
          'S15 注册原语统一 FUN_6f18e490')
    c1a0 = e8_callers(data, secs, 0x6f3351a0)
    check(c1a0 == [0x6f33e568], f'S15 唯一直呼 0x6f33e568 ∈ FUN_6f33e550（惰性 getter）')
    for va, nm in ((0x6f989604, 'Scroll'), (0x6f98960c, 'Left'), (0x6f989614, 'Right')):
        pat = struct.pack('<I', va)
        cnt = data.count(pat)
        check(cnt == 1, f'S15 "{nm}" 串指针 {va:#x} 全镜像引用恰 {cnt}（注册体独占）')

    # ============ S16 FUN_6f369810 / FUN_6f3697c0 延迟光标栈 ============
    section('S16 FUN_6f369810 延迟推入 + FUN_6f3697c0 弹出')
    t810 = joins(disasm_at(data, secs, 0x6f369810, 0x90))
    check('mov ebx, dword ptr [ecx + 0x1ac]' in t810 or 'mov ebx, dword ptr [ebp + 0x10]' in t810,
          'S16 FUN_6f369810 push0 取 [wf+0x1ac] / push 非 0 取参 3')
    check('mov edx, dword ptr [ecx + 0x1b4]' in t810 and 'mov eax, dword ptr [ecx + 0x1b8]' in t810,
          'S16 栈底/容量域 [+0x1b4]/[+0x1b8]')
    check('cmp dword ptr [ebp + 8], 0' in t810 and 'cmp dword ptr [ecx + 0x1c0], 0' in t810,
          'S16 push0+滚动态守卫')
    check('lea esi, [ecx + 0x1b0]' in t810 and 'call 0x6f361c40' in t810 and 'call 0x6f36a5a0' in t810,
          'S16 环形缓冲 [wf+0x1b0] 扩容 FUN_6f361c40 + 追加 FUN_6f36a5a0')
    t7c0 = joins(disasm_at(data, secs, 0x6f3697c0, 0x50))
    check('cmp dword ptr [edi + 0x1c0], 0 | jne 0x6f369809' in t7c0,
          'S16 FUN_6f3697c0 滚动态守卫')
    check('call 0x6f050d00' in t7c0 and 'call 0x6f36d230' in t7c0 and 'call 0x6f36d010' in t7c0,
          'S16 弹顶 FUN_6f050d00 → FUN_6f36d230 回放 → FUN_6f36d010 缩容')

    # ============ S17 slot14 信号构造 ============
    section('S17 slot14 FUN_6f366950 三态分类臂 + 信号构造')
    t14 = joins(disasm_at(data, secs, 0x6f367ec3, 0x30))
    check('call 0x6f366950 | dec eax | je 0x6f367f47 | dec eax | je 0x6f367ee4' in t14,
          'S17 FUN_6f366950 返回三态 {1→0x6f367f47, 2→0x6f367ee4, 0→退出}')
    pat64 = b'\x68' + struct.pack('<I', 0x1a0064)
    st64 = []
    pos = 0
    t = [s for s in secs if s[0] == '.text'][0]
    tb = data[t[3]:t[3] + t[4]]
    while True:
        i = tb.find(pat64, pos)
        if i == -1:
            break
        st64.append(t[1] + i)
        pos = i + 1
    check(len(st64) == 3,
          f'S17 push 0x1a0064 恰 3 站（wf ctor 注册对 0x6f35f94b/50 + slot14 构造 0x6f368037）{[hex(x) for x in st64]}')

    # ============ S18 [CGameUI+0x420] CSimpleConsole ============
    section('S18 [CGameUI+0x420] = CSimpleConsole')
    tf10 = joins(disasm_at(data, secs, 0x6f383f10, 0x40))
    check('call 0x6f0b8c00' in tf10 and 'mov dword ptr [esi], 0x6f992d68' in tf10,
          'S18 CSimpleConsole ctor FUN_6f383f10 = base FUN_6f0b8c00 + vt 0x6f992d68')
    check(rtti_name(data, secs, 0x6f992d68) == '.?AVCSimpleConsole@@',
          'S18 vt 0x6f992d68 RTTI = .?AVCSimpleConsole@@')
    tb8 = joins(disasm_at(data, secs, 0x6f0b8c00, 0x40))
    check('mov dword ptr [esi], 0x6f95c8a4' in tb8, 'S18 基类 ctor FUN_6f0b8c00 写 vt 0x6f95c8a4')
    check(rtti_name(data, secs, 0x6f95c8a4) == '.?AVCSimpleFrame@@',
          'S18 CSimpleFrame 基 vt 0x6f95c8a4 RTTI')
    check('mov dword ptr [esi + 0x12c], 0x3b83126f' in tf10 and 'mov dword ptr [esi + 0x130], 0x3b83126f' in tf10,
          'S18 [+0x12c]/[+0x130] = 0x3b83126f（0.004f 精确字节）')
    cf10 = e8_callers(data, secs, 0x6f383f10)
    check(sorted(cf10) == [0x6f347d5f, 0x6f34a920],
          f'S18 E8 恰 2 {sorted([hex(x) for x in cf10])}（0x6f34a920∈CGameUI ctor / 0x6f347d10 辅助构造体）')
    check(0x6f349fa0 <= 0x6f34a920 < 0x6f349fa0 + 6120,
          'S18 0x6f34a920 ∈ CGameUI ctor 体界（0x6f349fa0 + 6120B）')
    t57810 = joins(disasm_at(data, secs, 0x6f3578b4, 0x10))
    check('mov ecx, dword ptr [edi + 0x420] | push esi | call 0x6f392200' in t57810,
          'S18 CGameUI ctor 尾段 [edi+0x420] → FUN_6f392200(1)')
    t2200 = joins(disasm_at(data, secs, 0x6f392200, 0x26))
    check('mov dword ptr [ecx + 0x128], eax' in t2200 and 'push 4 | push 2 | call 0x6f0b95d0' in t2200,
          'S18 FUN_6f392200 = [+0x128] 高亮 setter → FUN_6f0b95d0(2,4)')
    t95d0 = joins(disasm_at(data, secs, 0x6f0b95d0, 0x3a))
    check('shl edi, cl' in t95d0 and 'or dword ptr [esi + 0x8c], edi' in t95d0,
          'S18 FUN_6f0b95d0 = [+0x8c] 位掩码旗 setter（bit2|bit4）')

    # ============ S19 CSimpleConsole slot14 事件体 ============
    section('S19 CSimpleConsole slot14 = FUN_6f3a4400')
    vt_console = vt_slots(data, secs, 0x6f992d68, 40)
    check(vt_console[14] == 0x6f3a4400, 'S19 vt slot14 = 0x6f3a4400')
    t4400 = joins(disasm_at(data, secs, 0x6f3a4400, 0x138))
    check('mov dword ptr [edi + 0x124], 0' in t4400 and 'mov dword ptr [edi + 0x124], eax' in t4400,
          'S19 [+0x124] 边缘判定位写')
    check('comiss xmm0, dword ptr [esi + 0x24]' in t4400 and 'comiss xmm0, dword ptr [esi + 0x28]' in t4400,
          'S19 鼠标 vt[9]（[evt+0x24]/[+0x28] 坐标）→ comiss 对偶判别')
    check('cmovae eax, ecx' in t4400 and 'cmovae edx, ecx' in t4400,
          'S19 cmovae 位组合')
    check('mov dword ptr [ebp - 0x20], 0x6f95cd48' in t4400,
          'S19 CControlTrackEvent 栈构造（vt 0x6f95cd48）')
    check('mov ecx, dword ptr [edi + 0x128]' in t4400 and 'call dword ptr [eax + 0xc]' in t4400,
          'S19 [+0x128] 观察者链 + FUN_6f0b8580 经 vt+0xc')
    check('mov ebx, dword ptr [edi + 0x124]' in t4400 and 'cmp eax, ebx | je 0x6f3a4521' in t4400,
          'S19 [+0x124] 旧值快照比较（无变化不发射）')

    # ============ S20 CControlTrackEvent vs MovementModifier ============
    section('S20 CControlTrackEvent vt 0x6f95cd48 vs MovementModifier 0x6f9529b8')
    check(rtti_name(data, secs, 0x6f95cd48) == '.?AVCControlTrackEvent@@',
          'S20 0x6f95cd48 RTTI = .?AVCControlTrackEvent@@')
    check(rtti_name(data, secs, 0x6f9529b8) == '.?AVMovementModifier@@',
          'S20 0x6f9529b8 RTTI = .?AVMovementModifier@@')
    tdf50 = joins(disasm_at(data, secs, 0x6f0bdf50, 0x20))
    check('mov dword ptr [ecx + 8], 0x40090068' in tdf50 and 'mov dword ptr [ecx], 0x6f95cd6c' in tdf50,
          'S20 CControlTrackEvent 栈事件 = [+8]=0x40090068 + [0]=0x6f95cd6c')

    # ============ S21 CSimpleFrame slot14 基 ============
    section('S21 CSimpleFrame vt slot14 基 = FUN_6f0b9b50')
    vt_frame = vt_slots(data, secs, 0x6f95c8a4, 20)
    check(vt_frame[14] == 0x6f0b9b50, 'S21 CSimpleFrame slot14 = 0x6f0b9b50')
    t9b50 = joins(disasm_at(data, secs, 0x6f0b9b50, 0x2c))
    check('movss xmm0, dword ptr [eax + 0x24]' in t9b50 and 'call dword ptr [eax + 0x28]' in t9b50,
          'S21 基 slot14 取 [evt+0x24] → 调 [this vt]+0x28')

    # ============ S22 [CGameUI+0x3f0] 相机栈容器宿主 ============
    section('S22 [CGameUI+0x3f0] = CSimpleMessageFrame 实例＋[CGameUI+0x1bc/0x1c0] 相机栈')
    pat3f0 = struct.pack('<I', 0x3f0)
    pos = 0x6f340000 - t[1]
    hits3f0 = []
    while True:
        i = tb.find(pat3f0, pos, 0x6f360000 - t[1])
        if i == -1:
            break
        va = t[1] + i
        for back in (2, 3, 4, 1):
            ıns = list(capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32).disasm(tb[i - back:i + 12], va - back))
            if ıns and ıns[0].address <= va < ıns[0].address + ıns[0].size and '0x3f0' in ıns[0].op_str:
                hits3f0.append((ıns[0].address, ıns[0].mnemonic, ıns[0].op_str))
                break
        pos = i + 1
    check(len(hits3f0) == 12, f'S22 [CGameUI+0x3f0] 站恰 12（1 写 + 11 读）')
    writers3f0 = [h for h in hits3f0 if h[1] == 'mov' and h[2] == 'dword ptr [edi + 0x3f0], eax']
    check(len(writers3f0) == 1 and writers3f0[0][0] == 0x6f34b060, 'S22 写站恰 1 @0x6f34b060')
    tb030 = joins(disasm_at(data, secs, 0x6f34b030, 0x32))
    check('push 0x194 | call 0x6f120628' in tb030 and 'call 0x6f0c1ac0' in tb030,
          'S22 +0x3f0 = Ordinal_401(0x194, CGameUI.cpp) → FUN_6f0c1ac0')
    t1ac0 = joins(disasm_at(data, secs, 0x6f0c1ac0, 0x60))
    check('call 0x6f0b8c00' in t1ac0 and 'mov dword ptr [esi], 0x6f95cf38' in t1ac0,
          'S22 FUN_6f0c1ac0 = base FUN_6f0b8c00 + vt 0x6f95cf38')
    check(rtti_name(data, secs, 0x6f95cf38) == '.?AVCSimpleMessageFrame@@',
          f'S22 vt 0x6f95cf38 RTTI = {rtti_name(data, secs, 0x6f95cf38)}＝CSimpleMessageFrame 实例（R339 C⑱ 0x194B 系精确定位：0x6f34b035 push 0x194）')
    cf10f = e8_callers(data, secs, 0x6f34f760)
    check(sorted(cf10f) == sorted([0x6f356e56, 0x6f38c45d, 0x6f3a0f7e, 0x6f3a5dce, 0x6f3a6a47]),
          f'S22 FUN_6f34f760 栈 peek E8 恰 5 {[hex(x) for x in sorted(cf10f)]}')

    # ============ S23 FUN_6f3437d0 slot15 装载体三态族 ============
    section('S23 FUN_6f3437d0 slot15 装载体 vslot/release/read-backed 三态族')
    t37d0 = joins(disasm_at(data, secs, 0x6f3437d0, 0x340))
    for off in (0x60, 0x504, 0x528, 0x54c, 0x570):
        check(f'push 9 | lea eax, [edi + {off:#x}]' in t37d0 and 'call 0x6f04d900' in t37d0,
              f'S23 vslot 初始化 [cam+{off:#x}, +9]（push 9）')
    for off in (0x50, 0x4c4, 0x4cc, 0x4dc, 0x4e4, 0x4ec, 0x4f4):
        check(f'lea esi, [edi + {off:#x}]' in t37d0 and 'call 0x6f04d520' in t37d0,
              f'S23 release 槽基 [cam+{off:#x}]（FUN_6f04d520）')
    check('lea eax, [edi + 0x4fc] | mov ecx, ebx | push eax | call 0x6f04d520' in t37d0,
          'S23 release 槽 [cam+0x4fc]')
    check('lea eax, [edi + 0x500] | mov ecx, ebx | push eax | call 0x6f04d520' in t37d0,
          'S23 release 槽 [cam+0x500]')
    check('mov dword ptr [edi + 0x1c8], eax' in t37d0, 'S23 [cam+0x1c8] 读回写')
    for off in (0x454, 0x45c, 0x464, 0x458, 0x460):
        check(f'lea edx, [edi + {off:#x}]' in t37d0 and 'call 0x6f340cb0' in t37d0,
              f'S23 read-backed 对 [cam+{off:#x}]（FUN_6f340cb0）')
    check('call 0x6f346850' in t37d0, 'S23 尾段 FUN_6f346850（tick 注册）')
    t6850 = joins(disasm_at(data, secs, 0x6f346850, 0xc0))
    check('push 0x6f342020' in t6850, 'S23 FUN_6f346850 注册 FUN_6f342020 tick 回调（CAM-EV 域在档）')
    check('push 0x6f02f430' in t6850, 'S23 FUN_6f346850 注册 FUN_6f02f430 事件回调')
    for off in (0x174, 0xfc, 0x12c):
        check(f'lea eax, [esi + {off:#x}]' in t6850,
              f'S23 FUN_6f346850 订阅槽 [cam+{off:#x}]')

    # ============ S24 CDragScrollManager 全生命周期复核 ============
    section('S24 CDragScrollManager 生命周期复核（零微洞）')
    check(e8_callers(data, secs, 0x6f37c520) == [0x6f368597],
          'S24 FUN_6f37c520 唯一 E8 = 0x6f368597（CWorldFrameWar3 slot11）')
    check(e8_callers(data, secs, 0x6f37a1d0) == [0x6f3681a1],
          'S24 FUN_6f37a1d0 唯一 E8 = 0x6f3681a1（CWorldFrameWar3 slot16）')

    # ============ 合计 ============
    say('')
    say(f'== 合计: pass={PASS} fail={FAIL} ==')
    say('== sha256(本摘要 stdout) 将由 --write 双跑核对 ==')
    return 0 if FAIL == 0 else 1


if __name__ == '__main__':
    rc = main()
    # --write 落摘要文件（stdout 全文），供双跑同哈希核对
    if '--write' in sys.argv:
        ai = sys.argv.index('--write')
        out = sys.argv[ai + 1] if ai + 1 < len(sys.argv) else None
        if out:
            os.makedirs(os.path.dirname(out) or '.', exist_ok=True)
            body = '\n'.join(LINES) + '\n'
            open(out, 'w', encoding='utf-8', newline='\n').write(body)
            print(f'[write] {out} bytes={len(body.encode("utf-8"))} sha256={hashlib.sha256(body.encode("utf-8")).hexdigest()}')
    sys.exit(rc)
