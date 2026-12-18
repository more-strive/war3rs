#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
CMDBAR-APPLIER-R474 探针（battle 台账 R474·纯取证零码）— 零桥 capstone 真字节直读。

消费面＝①R469 沿留②对账核转（引用即闭）＋②R470 沿留①两体 own-body 首录：

  ①R469 沿留②（CMinimap 祖先链翻转位 +0xc bit3）＝**已由 R381/EV56② 闭合**——
    三成员出生面（CMinimap ctor +0xc 序 0→0x40 无 bit3／容器 +0xc=0x12／CGameUI
    +0xc=0x1）＋全 .text 普查双形（imm 形恰 1 站 0x6f0a3c90＝or [esi+0xc],8）＋
    bit3 唯一直写站宿主＝CScrollFrame 专用 ctor FUN_6f0a3c20＝「出生即滚动变换
    帧」旗→裁定 minimap→容器[+0x41c]→CGameUI 链 bit3 全零→走查翻转支不触发→
    **M(+0x72c) 直收屏幕 UI 域事件坐标**（R365 A4 支字节坐实）。本窗只做 byte
    复核 join（0x6f0a3c90／0x6f0a3c20 两站），不重证。
  ②R470 沿留①两体首录：
    FUN_6f41bd50＝[0x6f41bd50,0x6f41bd9c) 76B/29 条·ret 0x38＝**第三转发壳**：
      esi=[ebp+8]（栈首参对象）→拷其首 8 字节 {vt,+4} 到栈对 [ebp-8/-4]→
      12 dword 原参重推（[ebp+0xc..0x3c]）→**FUN_6f3dc4d0 转发**（ecx/edx 调用
      方直穿＝发射核 this/单位信封）＝e0264 增补十五族谱第三壳（壳①FUN_6f3dc6a0
      89B 双 8B 拷贝／核 FUN_6f3dc4d0 449B 既档）——E8 恰 9 站全落能力域
      {0x6f3e7e92/0x6f3ed710/0x6f3ed7e1/0x6f3ed8cd/0x6f40c79e/0x6f4a13c3〔R470
      6f4a12b0 施加站〕/0x6f528db0〔R470 6f528cb0 施加站〕/0x6f54c50a/0x6f61313d}。
    FUN_6f545390＝[0x6f545390,0x6f5453b6) 38B/15 条·**bare ret（栈中立）**＝
      槽选择器：eax=[esi+0x30] 惰取 FUN_6f038ae0→cmp [eax+0x30],[esi+0x18c]→
      等＝返 [esi+0x190]／不等＝返 [esi+0x18c]（eax 直返）；调用侧 13 push 信封
      穿体透传（R470 6f528cb0 push→选→mov edx,eax→施加）＝E8 恰 2 站
      {0x6f528da7〔R470 在档〕/0x6f54b58e 新站}。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 REA job。
"""
import sys, os, io, struct, hashlib
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
import capstone
GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'cmdbar-applier-r474.txt')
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
def pin(va, n, expect, label):
    got = rd(va, n)
    check(got is not None and got.hex() == expect, f'{label} @0x{va:08x}')
TEXT_VA = 0x6F001000
TEXT_BLOB = None
for sva, vsz, raw, rsz in secs:
    if sva == TEXT_VA: TEXT_BLOB = data[raw:raw+rsz]
_md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
def disasm_count(start, end):
    off = None
    for sva, vsz, raw, rsz in secs:
        if sva <= start < sva + min(vsz, rsz):
            off = raw + (start - sva); break
    code = data[off:off + (end - start)]
    return sum(1 for _ in _md.disasm(code, start))
def rel_callers(t):
    out = []
    for i in range(len(TEXT_BLOB) - 5):
        if TEXT_BLOB[i] in (0xE8, 0xE9) and TEXT_VA+i+5+struct.unpack_from('<i', TEXT_BLOB, i+1)[0] == t:
            out.append(TEXT_VA + i)
    return out
def e8t(va):
    b = rd(va, 5)
    return va + 5 + struct.unpack_from('<i', b, 1)[0]

say('== S1 FUN_6f41bd50 第三转发壳 own-body 首录 ==')
pin(0x6F41BD50, 6, '558bec83ec08', '入口（push ebp; mov ebp,esp; sub esp,8）')
pin(0x6F41BD99, 3, 'c23800', '终端 ret 0x38')
check(disasm_count(0x6F41BD50, 0x6F41BD9C) == 29, f'线性条数 29（实 {disasm_count(0x6F41BD50, 0x6F41BD9C)}）')
pin(0x6F41BD5A, 3, '8b7508', 'mov esi,[ebp+8]（栈首参对象）')
pin(0x6F41BD68, 3, '8945f8', 'mov [ebp-8],eax（[esi]→栈对低）')
pin(0x6F41BD74, 3, '8945fc', 'mov [ebp-4],eax（[esi+4]→栈对高）')
pin(0x6F41BD77, 3, '8d45f8', 'lea eax,[ebp-8]（栈对地址）')
pin(0x6F41BD8C, 3, 'ff750c', 'push [ebp+0xc]（原参重推首站）')
pin(0x6F41BD8F, 1, '50', 'push eax（栈对地址末推）')
pin(0x6F41BD90, 1, 'e8', '转发 call')
check(e8t(0x6F41BD90) == 0x6F3DC4D0, '转发目标 FUN_6f3dc4d0（发射核·e0264 增补十五②既档）')
cs = rel_callers(0x6F41BD50)
exp = [0x6F3E7E92, 0x6F3ED710, 0x6F3ED7E1, 0x6F3ED8CD, 0x6F40C79E, 0x6F4A13C3, 0x6F528DB0, 0x6F54C50A, 0x6F61313D]
check(cs == exp, f'E8 恰 9 站全落能力域（实 {[hex(v) for v in cs]}）')

say('== S2 FUN_6f545390 槽选择器 own-body 首录 ==')
pin(0x6F545390, 3, '568bf1', '入口（push esi; mov esi,ecx）')
pin(0x6F5453B5, 1, 'c3', '终端 bare ret（栈中立＝13 push 信封穿体透传）')
check(disasm_count(0x6F545390, 0x6F5453B6) == 15, f'线性条数 15（实 {disasm_count(0x6F545390, 0x6F5453B6)}）')
pin(0x6F545393, 3, '8b4630', 'mov eax,[esi+0x30]（host 槽）')
pin(0x6F54539A, 1, 'e8', '惰取 call')
check(e8t(0x6F54539A) == 0x6F038AE0, '惰取 fallback FUN_6f038ae0（泵族同款）')
pin(0x6F54539F, 6, '8b8e8c010000', 'mov ecx,[esi+0x18c]')
pin(0x6F5453A5, 3, '394830', 'cmp [eax+0x30],ecx（短 disp8 形）')
pin(0x6F5453AA, 6, '8b8690010000', '等支 mov eax,[esi+0x190]')
cs2 = rel_callers(0x6F545390)
check(cs2 == [0x6F528DA7, 0x6F54B58E], f'E8 恰 2 站（实 {[hex(v) for v in cs2]}）')

say('== S3 族谱 join（e0264 增补十五①②既档字节验）==')
pin(0x6F3DC4D0, 4, '558bec83', '发射核 FUN_6f3dc4d0 入口（e0264② extent 起点验）')
pin(0x6F3DC68E, 3, 'c23800', '发射核终端 ret 0x38（extent 端验）')
pin(0x6F3DC6A0, 4, '558bec83', '转发壳① FUN_6f3dc6a0 入口（e0264① 既档验）')
pin(0x6F3DC6F6, 3, 'c23000', '壳①终端 ret 0x30')
check(e8t(0x6F4A13C3) == 0x6F41BD50 and e8t(0x6F528DB0) == 0x6F41BD50,
      'R470 两施加站复钉（0x6f4a13c3/0x6f528db0→第三壳）')

say('== S4 R469 沿留② 对账核转 byte 复核（EV56② 既档引用）==')
pin(0x6F0A3C90, 4, '834e0c08', 'bit3 唯一 imm 形写站 or dword [esi+0xc],8（EV56② 普查恰 1 站）')
pin(0x6F0A3C20, 4, '558bec56', 'CScrollFrame 专用 ctor 入口（bit3 唯一宿主）')
pin(0x6F5453B2, 2, '8bc1', '选择器不等支 mov eax,ecx（返 [esi+0x18c]）')

say('')
say(f'SUMMARY PASS={PASS} FAIL={FAIL} TOTAL={PASS+FAIL}')
say('CMDBAR-APPLIER-R474 零桥 capstone 探针（R474·施加/预备核＋R469②核转）')
if WRITE:
    os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
    open(SUMMARY_PATH, 'wb').write(('\n'.join(LINES) + '\n').encode('utf-8'))
    print(f'WRITE sha256={hashlib.sha256(open(SUMMARY_PATH,"rb").read()).hexdigest()}')
elif CHECK:
    same = ('\n'.join(LINES) + '\n').encode('utf-8') == open(SUMMARY_PATH, 'rb').read()
    print(f'CHECK same={same}')
    sys.exit(0 if same else 1)
