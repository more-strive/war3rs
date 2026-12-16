#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-ORDREAL-EV R415 探针（battle 台账 R415·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔零桥通道〕；--write 双跑同哈希）。

消费面＝battle 台账 R414 沿留移交（R415 起）①⑤（⑥勘误复核随窗）：
  ① FUN_6f2735e0（1453B 订单 realize 体·469 指令 23 call）全转录＝R400（CTARGET-TAIL-EV2）在档
     join 引用即闭（evidence/summaries/ctarget-tail-ev-20261216.txt S5–S8 段 753 行含 469 行全
     转录·零重转录）；本窗真增量＝[0x6fbb81d4] 缺省值语义定谳（发送体上下文）：
       BSS dword 槽（.data vsz>rsz 尾即 BSS·真零初始化·零桥 PE 假红坑复核）＝CRT thunk
       0x6f001a30 `xor edx,edx; mov ecx,0x6fbb81d4; jmp 0x6f053b90`（全局初值写入原语·e0231
       「0.0f 恒常量三证」join）→ *[0x6fbb81d4]=0；FUN_6f6a0180 装配发送体缺省支站
       0x6f6a0229 读 *[0x6fbb81d4]→源 [edx+0x10]/[edx+0x14] 两 dword 缺省 0（E-0213 L343
       字节级成立）；同区 thunk 族＝全局常量槽族 {0x6fbb81c4←−100000/0x6fbb81c8←−10000/
       0x6fbb81d0←−1/0x6fbb8294←9999/0x6fbb8298←10000/0x6fbb81f8←9/0x6fbb81ac←movss xmm0}；
       R408「BSS tick 池」命名翻正候选＝FUN_6f674250 段1 位旗支基值 [0x6fbb81c4]=−100000
       （选集比较值·0xc0000000 位旗单位沉底）/缺省支 [0x6fbb81d4]=0。
  ⑤ FUN_6f33bcb0 逐返码语义 1/2/3 与 FUN_6f33d980 门内表：
       FUN_6f33bcb0 真体界 [0x6f33bcb0,0x6f33befd) 589B·185 指令·ret 0x14（E-0279「组合件」
       体级首录）；返值域 {0,1,2,3,4}＝主链 FUN_6f32da10（播放引擎核·E-0129 事实⑤）透传：
       FUN_6f32da10 真体界 [0x6f32da10,0x6f32dea9) 1178B·336 指令·6 站 ret 0x18 早退＋尾 ret
       （E-0129「5,828B」容量勘误候选）；返码折叠器 FUN_6f33dea0（34B·{0→0,1→1,3→2,其他→4}）
       ——2＝FUN_6f144e30 提交返 3（播放成功）；1＝提交返 1；0＝提交返 0（装载失败→负缓存
       FUN_6f335520 插入）；3＝FUN_6f3262e0 音标签查找失败（lea eax,[edi+3]·"can't locate sound
       label"）；4＝折叠器其他码＋距离裁剪（cutoff 串·E-0129 join）/ZOOMEDINONLY/文件名拼装失败
       /master 禁音空参面；0 另有 FUN_6f31fb60 flags 门失败站。FUN_6f33bcb0 自身返 {0,4} 面＝
       master bit3/后缀≥6/音组模板缺失/构造失败→4，谓词（slot59 玩家序号+FUN_6f1ccf30·bit18
       slot25·slot64 可见性 FUN_6f635190 非进行局态）→0；bit5 未置→后缀 {0,1} 走 FUN_6f33b410
       列点击音后返 0。Pissed 支 cmp eax,−1＝返值域外防御死值（域无 −1）。
       FUN_6f33d980 门内表全闭＝桶基 [0x6fbe5ef4]＋掩码 [0x6fbe5efc]（三读站共享：门 R398 在档
       ＋登记体 0x6f335ae0＋撤销体 FUN_6f33c290）＋容器 0x6fbe5ed8 GetOrAdd＝FUN_6f32d8d0
       （E-0149 vt+4 虚调同构第六孪生·E8 恰 2 callers）；登记体 0x6f335ae0（[0x6fbe61c4] 前置
       门→走查→FUN_6f32d8d0→节点 [esi]=键→GetTickCount+0xfa＝**节点 +0x18=now+250ms 截止**
       ）E8 恰 1 caller 0x6f33de6b∈FUN_6f33ddd0（SEH·E8 零 caller 静态孤儿＝vt 承载候选）；
       撤销体 FUN_6f33c290（走查命中→FUN_6f33e830 链摘除→[0x6fbe5ed8] vt slot0）E8 恰 1
       caller 0x6f65c508∈FUN_6f65c480（test [unit+0x5c],0x10000 bit16 门·单位清理链尾段·
       FUN_6f03afb0(0x6fbb81d4) 定时器族移除同段·E-0213 L71 join）——**门语义＝单位 ack 音
       250ms 节流窗（门开播·播后登记 now+250ms 截止·单位清理时撤节点）**；[0x6fbe5ef4]/
       [0x6fbe5efc] Game.dll 内零静态写站（.text disp32/imm32 双形＋全文件字节扫描双通道恰
       6 hits 全读形＝负结论双通道成立·运行期初始化链沿留）。
  ⑥ R413 消费期勘误候选①②复核回写（字节级双绿）：
       ①FUN_6f673640 布尔化 @0x6f673687 `48 f7 d8 5e 1b c0 f7 d8`＝dec/neg/pop esi/sbb/neg
       ＝ **(r != 1)**（R413 unicorn 对拍一致；R396①原文「＝==1」半句勘误成立）。
       ②FUN_6f6735c0 体级＝**YesAttack 确认体**（门→FUN_6f666d50→mov edx,3 @0x6f6735fa→
       FUN_6f33bcb0(unit,3,&pt,0,0,0)→同款 (r!=1) 布尔化）；AutoCastButtonClick 业务名真宿主
       ＝FUN_6f673620（20B：FUN_6f677e90 复位→FUN_6f33bc20(0x6fa4cf58)→返 1·站 0x6f67362a
       与 R413 消费注记 click_stations 对合）——R398 E8 六站列表「0x6f6735d0∈FUN_6f6735c0
       AutoCastButtonClick」业务名张冠李戴（归属勘误成立）。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'battle-ordreal-ev-20261216.txt')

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
    return data, secs, pe_off, opt_sz


DATA, SECS, PE_OFF, OPT_SZ = load_pe(GAME_DLL)


def rd(va, n):
    for sva, vsz, raw, rsz in SECS:
        if sva <= va < sva + max(vsz, rsz):
            off = va - sva
            if off >= rsz:
                return b'\x00' * n  # BSS 尾＝零页（raw<vsz 假红坑复核）
            return DATA[raw + off:raw + off + n]
    return None


def cstr(va, cap=96):
    s = rd(va, cap)
    if s is None:
        return None
    z = s.find(b'\x00')
    return s[:z].decode('ascii', 'replace')


def pin(va, n, expect_hex, label):
    got = rd(va, n)
    check(got is not None and got.hex() == expect_hex,
          f'{label} @0x{va:08x} = {got.hex() if got else "OOB"}')


def call_pin(va, expect_target, label):
    got = rd(va, 5)
    assert got[0] == 0xE8, f'not E8 at {va:#x}'
    tgt = va + 5 + struct.unpack_from('<i', got, 1)[0]
    check(tgt == expect_target, f'{label} @0x{va:08x} -> 0x{tgt:08x}')


def scan_e8(target):
    sva, vsz, raw, rsz = SECS[0]
    blob = DATA[raw:raw + rsz]
    hits = []
    start = 0
    while True:
        i = blob.find(b'\xe8', start)
        if i < 0:
            break
        rel = struct.unpack_from('<i', blob, i + 1)[0]
        if sva + i + 5 + rel == target:
            hits.append(sva + i)
        start = i + 1
    return hits


def scan_bytes_global(va):
    pat = struct.pack('<I', va)
    hits = []
    i = 0
    while True:
        i = DATA.find(pat, i)
        if i < 0:
            break
        hits.append(i)
        i += 1
    return hits


def vt_slot(vt_va, idx):
    v = rd(vt_va + idx * 4, 4)
    return struct.unpack_from('<I', v, 0)[0]


def scan_word48_100():
    """word+0x48 bit8(0x100) 直接立即数形全 .text 零站扫描（测试/写/movzx 组合三通道）"""
    sva, vsz, raw, rsz = SECS[0]
    blob = DATA[raw:raw + rsz]
    total = 0
    for modrm_reg in (0x40, 0x48, 0x50, 0x58, 0x70, 0x78):  # eax/ecx/edx/ebx/esi/edi
        if blob.find(bytes([0x66, 0xF7, modrm_reg, 0x48, 0x00, 0x01])) >= 0:
            total += 1
    for i in range(len(blob) - 14):
        if blob[i] == 0x0F and blob[i + 1] == 0xB7 and (blob[i + 2] & 0xC7) == 0x40 and blob[i + 3] == 0x48:
            tail = blob[i + 4:i + 16]
            if tail[:5] == b'\xa9\x00\x01\x00\x00' or tail[:6] == b'\x81\xe0\x00\x01\x00\x00' or tail[:3] == b'\xc1\xe8\x08':
                total += 1
    for modrm in range(0xC0, 0x100):
        if (modrm >> 3) & 7 in (1, 2):  # or / and
            if blob.find(bytes([0x66, 0x81, modrm, 0x48, 0x00, 0x01])) >= 0:
                total += 1
    return total


def scan_flags5c_bits():
    """[CUnit+0x5c] 五目标位直接立即数形站谱（test/and/or/cmp dword [reg+0x5c],imm32）"""
    sva, vsz, raw, rsz = SECS[0]
    blob = DATA[raw:raw + rsz]
    targets = {0x10000: 'bit16', 0x80000: 'bit19', 0x2000000: 'bit25', 0x4000000: 'bit26', 0x8000000: 'bit27'}
    ops = {0: 'test', 4: 'and', 1: 'or', 7: 'cmp'}
    counts = {k: 0 for k in targets.values()}
    for i in range(len(blob) - 10):
        if blob[i] not in (0xF7, 0x81):
            continue
        modrm = blob[i + 1]
        if (modrm >> 6) != 1 or (modrm & 7) in (4, 5):
            continue
        if ((modrm >> 3) & 7) not in ops:
            continue
        if blob[i + 2] != 0x5C:
            continue
        imm = struct.unpack_from('<I', blob, i + 3)[0]
        if imm in targets:
            counts[targets[imm]] += 1
    return counts


def transcribe(start, length, tag, expect_n):
    import capstone as cs
    md = cs.Cs(cs.CS_ARCH_X86, cs.CS_MODE_32)
    code = rd(start, length)
    n = 0
    for ins in md.disasm(code, start):
        n += 1
        extra = ''
        if ins.mnemonic in ('call', 'jmp') and ins.bytes[0] in (0xE8, 0xE9):
            rel = struct.unpack_from('<i', bytes(ins.bytes), 1)[0]
            extra = f'   ; -> 0x{start if False else ins.address + 5 + rel:08x}'
        say(f'  {ins.address:#x} {ins.bytes.hex():<20} {ins.mnemonic} {ins.op_str}{extra}')
    check(n == expect_n, f'{tag} 全转录指令数 = {n}（{length}B）')


def main():
    sha = hashlib.sha256(DATA).hexdigest()
    check(sha == EXPECTED_SHA, f'T0 Game.dll sha256 = {sha[:16]}…{sha[-8:]}')
    say('基准哈希 Game.dll ' + EXPECTED_SHA[:16] + '…；零桥 capstone＋真字节直读；双跑同哈希口径。')
    say('')

    # ------------------------------------------------ S1 FUN_6f33bcb0 体级
    say('## S1 面⑤ FUN_6f33bcb0（589B·185 指令·ret 0x14）＝ack 族音组组合件体级（E-0279 首录体界）')
    pin(0x6f33bcb0, 16, '558bec81ec9c010000a174a7b66f33c5', 'S1 序言（0x19c 栈帧·SEH cookie）')
    pin(0x6f33bcc3, 7, 'f605a494b66f08', 'S1 test byte [0x6fb694a4],8（master sounds disabled bit3·E-0129 join）')
    pin(0x6f33bdf3, 7, '8b149db496b66f', 'S1 后缀表 edx=[ebx*4+0x6fb696b4]（E-0279 unitSound 后缀表 join）')
    call_pin(0x6f33bdc0, 0x6f326240, 'S1 call FUN_6f326240（音组模板·e0279 join）')
    call_pin(0x6f33be0c, 0x6f33ded0, 'S1 call FUN_6f33ded0（拼后缀·e0279 join 恰 1 调用方）')
    call_pin(0x6f33be87, 0x6f32da10, 'S1 call FUN_6f32da10（播放引擎核透传·E-0129 join）')
    call_pin(0x6f33bd49, 0x6f33b410, 'S1 call FUN_6f33b410（列点击音·e0333 join·bit5 未置 What/Pissed 替代）')
    call_pin(0x6f33bd27, 0x6f1ccf30, 'S1 call FUN_6f1ccf30（两槽谓词对·WSIM-W25 join）')
    pin(0x6f33bd3d, 3, 'ff5064', 'S1 call [eax+0x64]（CUnit vt slot25=0x6f6688d0·R400 join）')
    pin(0x6f33bd74, 6, 'ff9000010000', 'S1 call [eax+0x100]（CUnit vt slot64 可见性·R400 join）')
    call_pin(0x6f33bd84, 0x6f635190, 'S1 call FUN_6f635190（非进行局态门·e0264 g1 join）')
    pin(0x6f33bebb, 2, '33c0', 'S1 返 0 站（fogged abort）')
    pin(0x6f33beea, 5, 'b804000000', 'S1 返 4 站（invalid 后缀/模板缺失/构造失败/master）')
    pin(0x6f33befa, 3, 'c21400', 'S1 尾 ret 0x14（主链=FUN_6f32da10 返值透传）')
    say('  S1 返值面＝{0,4,主链透传}：4＝master bit3/后缀≥6（cmp ebx,6 jge）/音组模板缺失/拼缀失败；'
        '0＝slot59 玩家序号+FUN_6f1ccf30 谓词败/slot64 不可见/FUN_6f635190 非局态/bit5 未置（后缀 {0,1} 走列点击音）；'
        '主链＝FUN_6f32da10(unit,后缀,&点记录,arg2..arg5) 返值（S2 定谳 {0,1,2,3,4}）')
    say('')

    # ------------------------------------------------ S2 返码折叠器与 FUN_6f32da10
    say('## S2 面⑤ 返码产生点＝FUN_6f32da10（1178B·336 指令·E-0129「5828B」容量勘误候选）＋折叠器 FUN_6f33dea0')
    pin(0x6f33dea0, 34, '83e900741a49741183e9027406b804000000c3b802000000c3b801000000c333c0c3',
        'S2 折叠器 FUN_6f33dea0 全体 34B＝{0→0,1→1,3→2,其他→4}')
    pin(0x6f32da10, 16, '558bec81ece0010000a174a7b66f33c5', 'S2 播放核序言（0x1e0 栈帧·SEH cookie）')
    pin(0x6f32da23, 7, 'f605a494b66f08', 'S2 master bit3 门（与 FUN_6f33bcb0 同源旗）')
    call_pin(0x6f32da70, 0x6f3262e0, 'S2 call FUN_6f3262e0（音标签查找·E-0129 join）')
    pin(0x6f32da8f, 3, '8d4703', 'S2 **返 3 站 lea eax,[edi+3]**＝音标签查找失败（"can\'t locate sound label"@0x6f989b18）')
    pin(0x6f32dad2, 2, '33c0', 'S2 **返 0 站**＝FUN_6f31fb60 flags 门失败（E-0151 join）')
    pin(0x6f32dc26, 5, 'b804000000', 'S2 **返 4 站A**＝距离裁剪（cutoff 串@0x6f989b3c·E-0129 join）/ZOOMEDINONLY/文件名失败')
    pin(0x6f32de64, 5, 'b804000000', 'S2 **返 4 站B**＝master/空参早退')
    call_pin(0x6f32ddfb, 0x6f144e30, 'S2 call FUN_6f144e30（HSOUND 提交·E-0129/E-0151 join）')
    call_pin(0x6f32de2b, 0x6f335520, 'S2 call FUN_6f335520（装载失败负缓存插入·E-0151 join）')
    call_pin(0x6f32de11, 0x6f33dea0, 'S2 成功支折叠器站（ecx=esi=FUN_6f144e30 返值）')
    call_pin(0x6f32de32, 0x6f33dea0, 'S2 失败支折叠器站（ecx=esi=0→返 0）')
    say('  S2 返值域定谳＝{0,1,2,3,4}：**2＝播放成功**（FUN_6f144e30 返 3→折叠 2）；1＝提交返 1；'
        '0＝装载失败（负缓存）或 flags 门；3＝音组模板缺此类型音（标签查找失败）；4＝距离/缩放/文件名/master 面拒＋折叠器其他码。'
        '调用方对合：战吼支 2 清节流＝成功；通用支 (r!=1)＝1 静默；What 支非 2 inc＝未播轮转；Pissed 支 −1/3 清游标＝3 缺音、−1 域外防御死值')
    say('')

    # ------------------------------------------------ S3 FUN_6f33d980 门内表
    say('## S3 面⑤ FUN_6f33d980 门内表全闭＝[0x6fbe5ef4] 桶基＋[0x6fbe5efc] 掩码＋容器 0x6fbe5ed8＋250ms 节流窗')
    pin(0x6f335ae0, 8, '833dc461be6f0057', 'S3 登记体头＝cmp [0x6fbe61c4],0 前置门＋push edi')
    pin(0x6f335aec, 16, 'a1fc5ebe6f5683f8ff742723c78d0c40', 'S3 登记体走查头段（a1 掩码/cmp −1/and 键/lea ×3）')
    pin(0x6f335afc, 9, 'a1f45ebe6f8b748808', 'S3 登记体表基读＋桶首 esi=[eax+ecx*4+8]')
    pin(0x6f335b23, 5, 'b9d85ebe6f', 'S3 登记体容器 ecx=0x6fbe5ed8')
    call_pin(0x6f335b28, 0x6f32d8d0, 'S3 登记体 GetOrAdd 站（FUN_6f32d8d0·E-0149 vt+4 虚调同构第六孪生）')
    call_pin(0x6f335b31, 0x6f154d30, 'S3 登记体 GetTickCount thunk 站（R398 IAT 断言同体 join）')
    pin(0x6f335b36, 8, '05fa000000894618', 'S3 **节点+0x18=GetTickCount()+0xfa（250ms 截止写站）**')
    pin(0x6f335b3e, 3, '5e5fc3', 'S3 登记体尾（体界 [0x6f335ae0,0x6f335b41)）')
    pin(0x6f33c290, 13, 'a1fc5ebe6f578bf983f8ff745c', 'S3 撤销体头（同走查构形·[0x6f33c290,0x6f33c2fb)）')
    call_pin(0x6f33c2e6, 0x6f33e830, 'S3 撤销体链摘除站（FUN_6f33e830）')
    pin(0x6f33c2eb, 13, 'a1d85ebe6fb9d85ebe6f56ff10', 'S3 撤销体尾＝[0x6fbe5ed8] vt slot0 虚调')
    pin(0x6f32d8d0, 12, '558bec53568bf157837e24ff', 'S3 GetOrAdd 核头（+0x24 掩码 −1→FUN_6f32a1f0 初始化）')
    pin(0x6f32d910, 3, 'ff5204', 'S3 GetOrAdd call [edx+4]＝vt+4 虚调（E-0149 六孪生同构）')
    h = scan_e8(0x6f33d980)
    check(h == [0x6f6735d0, 0x6f673650, 0x6f6736a9, 0x6f673719, 0x6f673779, 0x6f6737d0],
          f'S3 门 E8 callers 恰 6（R398 对合）= {[hex(x) for x in h]}')
    h = scan_e8(0x6f335ae0)
    check(h == [0x6f33de6b], f'S3 登记体 E8 callers 恰 1 = {[hex(x) for x in h]}（宿主 FUN_6f33ddd0 SEH 0x6f8d8730）')
    h = scan_e8(0x6f33ddd0)
    check(h == [], f'S3 登记体宿主 FUN_6f33ddd0 E8 callers 恰 0＝静态孤儿（vt/函数指针承载候选·R390 先例）＝沿留')
    h = scan_e8(0x6f33c290)
    check(h == [0x6f65c508], f'S3 撤销体 E8 callers 恰 1 = {[hex(x) for x in h]}（宿主 FUN_6f65c480 单位清理链）')
    pin(0x6f65c480, 11, '568bf1f7465c0001000075', 'S3 撤销宿主头＝test [esi+0x5c],0x10000 bit16 门（E-0318 域·沿留归属）')
    pin(0x6f65c4dd, 5, '68d481bb6f', 'S3 撤销宿主 push 0x6fbb81d4→FUN_6f03afb0（定时器族移除·E-0213 L71 join 同段）')
    h = scan_e8(0x6f32d8d0)
    check(h == [0x6f330f6e, 0x6f335b28], f'S3 GetOrAdd E8 callers 恰 2 = {[hex(x) for x in h]}（0x6f330f6e＝0x6f330fxx intern 族域·E-0149 带邻）')
    h = scan_e8(0x6f33e830)
    check(h == [0x6f3215f8, 0x6f321619, 0x6f33c2e6], f'S3 链摘除 E8 callers 恰 3 = {[hex(x) for x in h]}')
    hits = scan_bytes_global(0x6fbe5ef4)
    check(len(hits) == 3, f'S3 [0x6fbe5ef4] 全文件恰 3 byte-hits = {[hex(x) for x in hits]}（全读形·零写站）')
    hits = scan_bytes_global(0x6fbe5efc)
    check(len(hits) == 3, f'S3 [0x6fbe5efc] 全文件恰 3 byte-hits = {[hex(x) for x in hits]}（全读形·零写站）')
    say('  S3 门语义定谳＝**单位 ack 音 250ms 节流窗**：门开（返 0）→FUN_6f33bcb0 播；播后 FUN_6f33ddd0 域'
        '（0x6f33de6b 站）登记节点+0x18=now+250ms 截止；单位清理链 FUN_6f65c480（bit16 门段）0x6f65c508 站撤节点。'
        '[0x6fbe5ef4]/[0x6fbe5efc]＝BSS 裸槽·Game.dll 内零静态写站（.text disp32/imm32＋全文件字节扫描双通道负结论成立）'
        '＝运行期初始化链沿留（他机验证面）')
    say('')

    # ------------------------------------------------ S4 [0x6fbb81d4] 缺省值语义
    say('## S4 面① [0x6fbb81d4] 缺省值语义（发送体上下文）＝BSS 0 槽·CRT thunk 常量槽族')
    pin(0x6f001a30, 12, '33d2b9d481bb6fe954210500', 'S4 thunk 0x6f001a30＝xor edx,edx; mov ecx,0x6fbb81d4; jmp 0x6f053b90（e0231 三证 join·写 0）')
    pin(0x6f001d60, 15, 'ba6079feffb9c481bb6fe9211e0500', 'S4 thunk 0x6f001d60＝mov edx,0xfffe7960(−100000); mov ecx,0x6fbb81c4（**位旗支基值=−100000**）')
    pin(0x6f001d70, 15, 'baf0d8ffffb9c881bb6fe9111e0500', 'S4 thunk 0x6fbb81c8←−10000')
    pin(0x6f001d80, 13, '83caffb9d081bb6fe9031e0500', 'S4 thunk 0x6fbb81d0←−1')
    pin(0x6f001d40, 15, 'ba0f270000b99482bb6fe9411e0500', 'S4 thunk 0x6fbb8294←9999')
    pin(0x6f001a40, 15, 'ba10270000b99882bb6fe941210500', 'S4 thunk 0x6fbb8298←10000')
    pin(0x6f001d50, 15, 'ba09000000b9f881bb6fe9311e0500', 'S4 thunk 0x6fbb81f8←9')
    pin(0x6f674256, 5, 'b8d481bb6f', 'S4 FUN_6f674250 段1 mov eax,0x6fbb81d4（R408 join·取地址惯形）')
    pin(0x6f67425f, 7, 'f7475c000000c0', 'S4 test [unit+0x5c],0xc0000000（bit31|30 位旗门）')
    pin(0x6f674268, 5, 'b8c481bb6f', 'S4 位旗置→mov eax,0x6fbb81c4（基值=−100000·选集比较值沉底＝R408「BSS tick 池」命名翻正候选）')
    pin(0x6f67426d, 2, '8b00', 'S4 mov eax,[eax]（解引用·R408 读法字节成立）')
    pin(0x6f6a0229, 5, 'a1d481bb6f', 'S4 FUN_6f6a0180 缺省支读站 mov eax,[0x6fbb81d4]（发送体上下文）')
    pin(0x6f6a0232, 12, '8a4a0c884de88b4a10894d14', 'S4 源支 byte[edx+0xc]/dword[edx+0x10]')
    pin(0x6f6a0240, 7, 'c645e8ff894514', 'S4 **缺省支 byte 0xff＋槽=*0x6fbb81d4（=0）**')
    pin(0x6f6a01fc, 4, '668945c4', 'S4 word[ebp-0x3c]（记录 +0x18＝word[arg4]·E-0213 L343「+0x16」记法勘误候选→真位 +0x18）')
    call_pin(0x6f6a0286, 0x6f2735e0, 'S4 realize 站 FUN_6f2735e0(·,0)（R400/R396 join）')
    call_pin(0x6f6a0290, 0x6f69a4d0, 'S4 发送站 FUN_6f69a4d0(记录,0)（R396 join）')
    say('  S4 定谳＝[0x6fbb81d4]＝BSS dword 槽·CRT thunk 0x6f001a30 写 0·解引用恒 0（e0231「0.0f 恒常量」'
        'join·位型 0）→发送体 FUN_6f6a0180 源 [edx+0x10]/[edx+0x14] 两 dword 缺省 0（E-0213 L343 字节成立）；'
        '同区 thunk 族＝全局常量槽族 {−100000/−10000/−1/9999/10000/9}；R408「BSS tick 池」命名翻正候选'
        '＝FUN_6f674250 段1 两支基值 {0,−100000}（选集比较值·位旗单位沉底）——「tick 对」读法无字节支撑＝勘误候选登记不翻原文')
    say('')

    # ------------------------------------------------ S5 ⑥勘误复核（R413 消费期候选①②）
    say('## S5 面⑥ R413 消费期勘误候选①②复核（字节级双绿·回写注记随增补节）')
    pin(0x6f673687, 8, '48f7d85e1bc0f7d8', 'S5 勘误① FUN_6f673640 布尔化＝dec/neg/pop esi/sbb/neg＝**(r != 1)**（R396①「＝==1」勘误成立）')
    pin(0x6f6735c0, 9, '558bec83ec0c568bf1', 'S5 勘误② FUN_6f6735c0 序言')
    call_pin(0x6f6735d0, 0x6f33d980, 'S5 勘误② FUN_6f33d980 门站（R398 六站之一·业务名误记处）')
    pin(0x6f6735fa, 5, 'ba03000000', 'S5 勘误② **mov edx,3＝YesAttack 后缀**（FUN_6f6735c0＝YesAttack 确认体·非 AutoCastButtonClick）')
    pin(0x6f673607, 8, '48f7d85e1bc0f7d8', 'S5 勘误② 同款 (r != 1) 布尔化')
    pin(0x6f673620, 21, 'e86b480000b958cfa46fe8f185ccffb801000000c3',
        'S5 **AutoCastButtonClick 真宿主 FUN_6f673620 全体 21B**（FUN_6f677e90 复位→FUN_6f33bc20(0x6fa4cf58)→返 1）')
    call_pin(0x6f67362a, 0x6f33bc20, 'S5 FUN_6f33bc20 站（E-0129 事实③点击/复选音门体 join·站与 R413 消费注记对合）')
    say('')

    # ------------------------------------------------ S6 全转录
    say('## S6 面⑤ FUN_6f33bcb0 全转录（185 指令·[0x6f33bcb0,0x6f33befd)）')
    transcribe(0x6f33bcb0, 0x24d, 'S6 FUN_6f33bcb0', 185)
    say('')
    say('## S6b 面⑤ FUN_6f32da10 全转录（336 指令·[0x6f32da10,0x6f32dea9)·播放引擎核真体界）')
    transcribe(0x6f32da10, 0x49a, 'S6b FUN_6f32da10', 336)

    # ------------------------------------------------ S7 面② R398 两站精读勘误（bit10/bit8 记法）
    say('')
    say('## S7 面② CGhostImage word+0x48 R398 两站精读勘误＝两站均 bit10（「bit10/bit8」记法勘误候选）')
    pin(0x6f3a17aa, 5, 'b900040000', 'S7 站1 掩码装载 mov ecx,0x400 @0x6f3a17aa（⑨臂·0x6f3a17b2 站前置）')
    pin(0x6f3a17af, 7, '8b75f066854848', 'S7 站1 mov esi,[ebp-0x10]＋**test word [eax+0x48],cx（cx=0x400＝bit10）**')
    pin(0x6f3a1831, 9, '0fb74048a900040000', 'S7 站2 movzx eax,word [eax+0x48]＋**test eax,0x400（bit10）**')
    check(scan_word48_100() == 0, 'S7 word+0x48 bit8(0x100) 立即数形全 .text 零站（测试 6 寄存器形＋movzx 组合形＋写形 and/or 2 算子×8 modrm 双通道）')
    say('  S7 定谳＝R398「⑨臂站 0x6f3a17b2/0x6f3a1831＝bit10/bit8」记法勘误候选（登记不翻原文）：两站精读均 bit10'
        '（0x400）；**word+0x48 bit8(0x100) 全 .text 直接立即数形零站（双通道负结论）**＝静态不可达死位候选＝语义沿留他机')

    # ------------------------------------------------ S8 面② CGhostImage 字段全表聚合 join 钉
    say('')
    say('## S8 面② CGhostImage 字段/槽位业务名全表聚合 join 钉（R398 ctor＋R400 补强＋R399 修正＋勘误裁定·聚合终表随增补节）')
    pin(0x6f6bc900, 10, '558bec6aff68f803936f', 'S8 ctor FUN_6f6bc900 SEH 序言（R398 join）')
    pin(0x6f6bc957, 6, 'c707780ca56f', 'S8 换装站 mov [edi],0x6fa50c78（全引擎 imm32 恰 1·R398 join）')
    pin(0x6f6bc9b9, 6, 'c74760ffffff', 'S8 布局尾站 mov [edi+0x60],−1（ctor 布局 +0x60 尾·R398 join）')
    check(vt_slot(0x6fa50c78, 3) == 0x6f021bb0 and rd(0x6f021bb0, 5).hex() == '33c0c20400',
          'S8 vt slot3=0x6f021bb0＝xor eax,eax; ret 4 恒 0 空桩（CControl 基共享族·本窗贴形）')
    check(vt_slot(0x6fa50c78, 12) == 0x6f038ba0 and rd(0x6f038ba0, 3).hex() == 'c20400',
          'S8 vt slot12=0x6f038ba0＝ret 4 直接桩（3B·CControl 基共享族·本窗贴形）')
    pin(0x6f038eb0, 8, '558beca1bc82bb6f', 'S8 vt slot6=0x6f038eb0 head（SEH 形·[0x6fbb82bc] 定时器管理器单例门·CControl 域）')
    pin(0x6f039300, 8, '558bec6aff689800', 'S8 vt slot20=0x6f039300 head（SEH·CControl 域共享族）')
    pin(0x6f038da0, 8, '558bec6aff681000', 'S8 vt slot21=0x6f038da0 head（SEH·CControl 域共享族）')
    say('  S8 聚合终表（详 e0213.md 增补节）＝字段带 +0xc..+0x60 逐槽业务名（R398 布局＋R400 补强＋R399 RefMini 修正）'
        '＋vt 26 槽逐值（R398）＋九槽体级（R400）＋slot17 RefMini 翻正（R399）＋域归属勘误（R398：R397① 清单四项归 CUnit 域）'
        '＋本窗勘误（两站均 bit10·bit8 零站死位候选）＝**沿留②「CGhostImage 字段全表」聚合闭**')

    # ------------------------------------------------ S9 面③ R414 沿留③ [CUnit+0x5c] 五位业务名聚合收口
    say('')
    say('## S9 面③ [CUnit+0x5c] bit16/19/25/26/27 位业务名聚合收口（R399 谓词面 join＋本窗写方谱＋置位体贴形）')
    say('  S9 位谱（直接立即数形 test/and/or/cmp dword [reg+0x5c] 全 .text 普查）＝bit16:3／bit19:10／bit25:34／bit26:4／bit27:12 站')
    check(scan_flags5c_bits() == {'bit16': 3, 'bit19': 10, 'bit25': 34, 'bit26': 4, 'bit27': 12},
          f'S9 位谱计数断言 = {scan_flags5c_bits()}')
    pin(0x6f66e310, 10, '566a018bf1e846070000', 'S9 FUN_6f66e310 head（R399 在档 join＝bit25 谓词·slot60 前门＋test 0x2000000）')
    pin(0x6f66ecd0, 10, '566a018bf1e886fdffff', 'S9 FUN_6f66ecd0 head（R399 在档 join＝bit26 谓词·同构仅位异）')
    pin(0x6f66e31e, 7, 'f7465c00000002', 'S9 FUN_6f66e310 test bit25 站')
    pin(0x6f66ecde, 7, 'f7465c00000004', 'S9 FUN_6f66ecd0 test bit26 站')
    pin(0x6f67b170, 8, '81495c00000800c3', 'S9 **FUN_6f67b170＝bit19 置位薄桩 8B**（or [ecx+0x5c],0x80000; ret）')
    pin(0x6f67b1f0, 8, '81495c00000100c3', 'S9 **FUN_6f67b1f0＝bit16 置位薄桩 8B**（or [ecx+0x5c],0x10000; ret）')
    pin(0x6f66c9ba, 7, '814b5c00000100', 'S9 FUN_6f66c930 类型变换体 bit16 置位站（FUN_6f65b3c0==2 门后）')
    call_pin(0x6f67a687, 0x6f66e310, 'S9 总装体 bit25 谓词站（R399 S2 join @0x6f67a687）')
    call_pin(0x6f67a692, 0x6f66ecd0, 'S9 总装体 bit26 谓词站（R399 S2 join @0x6f67a692）')
    pin(0x6f67a69b, 7, 'f7475c00000800', 'S9 总装体 bit19 test 站（42 击彩蛋资格门·R413 C4 join）')
    say('  S9 归名终表＝bit16＝morph 形态写入旗（写方 morph 体 FUN_6f653220〔e0340 位族 join〕＋类型变换体 FUN_6f66c930'
        '〔FUN_6f65b3c0==2 门〕＋置位薄桩 FUN_6f67b1f0；读方 slot60 位基门第一门〔R399「基旗」〕＋FUN_6f65c480 清理链门）'
        '＝bit19＝42 击彩蛋资格旗（总装体两 test＋置位薄桩 FUN_6f67b170＋morph 写入族）＝bit25＝建造中反馈旗 A'
        '（谓词 FUN_6f66e310〔R399 在档〕＋ConstructingBuilding 臂＋AI 域 7 站 0x6f89 带目标选择）＝bit26＝建造中反馈旗 B'
        '（谓词 FUN_6f66ecd0＋能力域置位 FUN_6f57f7c0/FUN_6f5900d0）＝bit27＝slot60 位基门三级精化末判'
        '（R399 在档＋置位族 FUN_6f3db260/FUN_6f4150b0/FUN_6f419230）＝E-0318 位表补条随增补节')

    say('')
    say(f'== 统计 ==')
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
