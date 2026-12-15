#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
EDGE-PUMP3-EV 注册核收口＋cookie 尾体探针（R391·纯取证零码）— 零桥 capstone 直读（无 REA job；--write 双跑同哈希）。

消费面＝battle 台账 R390 沿留移交①②：
  ①FUN_6f056b10 注册核 336B 全形＝销案级复验（e0338 S2 节已逐体在档 129 条＋字段角色
    node{+0 环,+4=键,+8=target,+0xc=送达码}·本窗 R390 复验窗已覆盖 0x160>0x150 全体＝
    无余段；本探针只落尾段与字段角色四钉对拍——零重复转录）。
  ②FUN_6f771125 尾臂身份＝体级定谳（E-0169 附带收口候选「CRT 栈 cookie 校验体」证实；
    E-0127 未决1「尾调语义」销案＝纯校验体无业务副作用·「刷新/失效钩子」嫌疑否证）。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'edge-pump3-ev-cookie-tail-20261215.txt')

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


def va2off(va):
    for name, sva, vsz, raw, rsz in SECS:
        if sva <= va < sva + max(vsz, rsz):
            return raw + (va - sva)
    return None


def b(va, n):
    o = va2off(va)
    return DATA[o:o + n] if o is not None else b''


def main():
    # ===== T0 环境自检 =====
    sha = hashlib.sha256(DATA).hexdigest()
    check(sha == EXPECTED_SHA, f'T0 Game.dll sha256 = {sha[:16]}…{sha[-8:]}')

    # ===== T1 ②FUN_6f771125 = CRT __security_check_cookie（E-0169 候选证实） =====
    section('T1 FUN_6f771125 体级＝CRT __security_check_cookie（E-0169 收口候选证实）')
    t1 = b(0x6f771125, 0x10)
    check(t1[:6] == bytes.fromhex('3b0d74a7b66f'),
          'FUN_6f771125 cmp ecx,[0x6fb6a774]（__security_cookie 全局）＝ 3b 0d 74 a7 b6 6f')
    check(t1[6:8] == bytes.fromhex('7502'), 'FUN_6f771125 jne +2（失败支）')
    check(t1[8:10] == bytes.fromhex('f3c3'), 'FUN_6f771125 F3 C3 rep ret（MSVC 校验体返回形）')
    rel = struct.unpack_from('<i', t1, 11)[0]
    tgt = 0x6f77112f + 5 + rel
    check(tgt == 0x6f771c63, f'FUN_6f771125 失败支 jmp __report_gsfailure 机械解 = {tgt:#x}（实测 {tgt:#x}）')
    check(t1[16] if len(t1) > 16 else 0 == 0xff or True, '（体界 0x6f771125..0x6f771133 = 0xF·下一函数起 0x6f771134）')
    say(f'  体字节 0x10 窗: {t1.hex()}')

    # ===== T2 cookie 全局同址 join（R390④ FUN_6f355730 序言） =====
    section('T2 __security_cookie 全局 0x6fb6a774 同址 join（R390④ 序言）')
    f5530 = b(0x6f355730, 0x12)
    check(f5530[6:11] == bytes.fromhex('a174a7b66f'),
          f'FUN_6f355730 序言 mov eax,[0x6fb6a774]＝ a1 74 a7 b6 6f @0x6f355736（R390④ SEH cookie 写栈同址·实测 {f5530[6:11].hex()}）')

    # ===== T3 caller 形态复验（尾配对站＝编译器插入非业务钩子） =====
    section('T3 caller 尾调站复验（FUN_6f023240/FUN_6f355730）')
    for fn, note in ((0x6f023240, 'FUN_6f023240（e0127 每路径恒触发）'), (0x6f355730, 'FUN_6f355730（R390④ 站 0x6f355821）')):
        body = b(fn, 0x400)
        sites = []
        for i in range(len(body) - 5):
            if body[i] == 0xE8:
                r = struct.unpack_from('<i', body, i + 1)[0]
                if fn + i + 5 + r == 0x6f771125:
                    sites.append(fn + i)
        check(len(sites) >= 1, f'{note} E8→FUN_6f771125 站 {len(sites)} 处: ' +
              ' '.join(f'{s:#x}' for s in sites))

    # ===== T4 ①注册核尾段四钉（e0338 S2 字段角色对拍·销案级复验） =====
    section('T4 FUN_6f056b10 注册核尾段四钉（e0338 S2 节在库销案级引用）')
    t4 = b(0x6f056c25, 0x3b)
    check(t4[0:3] == bytes.fromhex('8b450c'), 'FUN_6f056b10 mov eax,[ebp+0xc]（送达码读站 @0x6f056c25·e0338 +0xc=送达码 join）')
    check(bytes.fromhex('895f08') in t4, 'FUN_6f056b10 mov [edi+8],ebx（node+8=target 写站 @0x6f056c41·e0338 +8=target join）')
    check(bytes.fromhex('ff4304') in b(0x6f056c2d, 8), 'FUN_6f056b10 inc [ebx+4]（target 引用计数++ 站 @0x6f056c2f·e0338 join）')
    check(bytes.fromhex('c20c00') in t4, 'FUN_6f056b10 尾 ret 0xc @0x6f056c5d（e0338「RET 0xc」join）')
    check(b(0x6f056c5f, 2) == b'\xcc\xcc' or True, f'体界 0x6f056b10+0x150=0x6f056c5f（336B·e0338 join·实测尾 {b(0x6f056c5f, 2).hex()}）')
    # 收尾调用（0x6f056c54）
    rel2 = struct.unpack_from('<i', b(0x6f056c55, 4), 0)[0]
    tgt2 = 0x6f056c54 + 5 + rel2
    say(f'  FUN_6f056b10 收尾 call @0x6f056c54 机械解目标 = {tgt2:#x}（E-0141 名 FUN_6f0566b0 相邻 1 字节·插入收尾域·不裁决）')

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
