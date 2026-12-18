#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
CMDBAR-PKT-EV 探针（battle 台账〔调度快照基点 R517 后·轮号以台账现读为准〕·纯取证零码）— 零桥 capstone 真字节直读。

消费面＝E-0333 增补 CMD-BAR-EV9 节沿留移交（R514 起）③④：

  ③R473 沿留① os_pkt+0x14/+0x18 直接填装站（内队出链/设备态域）定谳：
    - 发射链五体（FUN_6f4a12b0/FUN_6f528cb0/FUN_6f4a15f0/FUN_6f41bd50/FUN_6f545390）
      全 extent 写站扫描＝零 os_pkt 域写站（唯一 +0x14/+0x18 触点＝壳③ [ebp] 栈信封读）＝负证。
    - 真填装域＝输入管线六生产者：四臂包经 FUN_6f0598f0 出参两站
      （0x6f059a14 *arg1=(float)钳制x/(right-left)、0x6f059a37 *arg2=1.0f-(float)钳制y/(bottom-top)
      ＝客户区归一化坐标 y 翻转，无条件存储〔矩形有效性门只护 warp 段〕）；
      臂1 包 movdqu 常量零；臂3 包 cvtdq2ps(mode)×(arg1) 两站。
    - 分母源 FUN_6f153210＝GetClientRect 包装（IAT 名机械定谳）＝R473「GetCursorPos 包装」标签勘正候选。
    - 链路：drain 15 码跳表（type9..13→五臂生产者）→FUN_6f059f70 等构造包→FUN_6f05ae90 观察者泵
      →臂（[node+8](ecx=包, edx=[node+0xc])）→ctor movss ×0.8（e0313 既档 join）。
  ④R473 沿留③ 六臂 event_id 语义表：
    - 六臂↔队列码↔event_id↔带A缩放 四元组（两注册带双源同配对确认）；
      带 B＝第二注册家族 FUN_6f058060＋FUN_6f056e00 门＋统一 -1 参。
    - 生产者包语义（press=累积掩码置位 / release=清位 / 模式置位）＋出链 case2 置/清 [mgr+0x1c4]。
    - 消费侧 imm32 站全 enumeration（switch/cmp/c745c4/push 形＋宿主址）＝按钮槽/命令 id 对应的下游边界。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 REA job。
"""
import sys, os, io, struct, hashlib
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
import capstone

GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'cmdbar-pkt-ev-r518.txt')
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
def off_of_rva(rva):
    for sva, vsz, raw, rsz in secs:
        rel = rva - (sva - img_base)
        if 0 <= rel < rsz: return raw + rel
    return None
TEXT_VA = 0x6F001000
TEXT_BLOB = None
for sva, vsz, raw, rsz in secs:
    if sva == TEXT_VA: TEXT_BLOB = data[raw:raw + rsz]
_md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
_md.detail = True
def body_pad(start, max_bytes=0x2000):
    """线性走查真界：ret 后随 >=2 连续 int3 或新序言 55 8b ec 即停，否则穿 ret 继续。"""
    code = rd(start, max_bytes)
    out = []
    end = start
    for ins in _md.disasm(code, start):
        out.append(ins)
        end = ins.address + ins.size
        if ins.mnemonic == 'ret':
            nxt = rd(end, 3)
            if nxt[:2] == b'\xcc\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
    return out, end
def disasm_count(start, end):
    code = rd(start, end - start)
    return sum(1 for _ in _md.disasm(code, start))
def rel_callers(t):
    out = []
    for i in range(len(TEXT_BLOB) - 5):
        if TEXT_BLOB[i] in (0xE8, 0xE9) and TEXT_VA + i + 5 + struct.unpack_from('<i', TEXT_BLOB, i + 1)[0] == t:
            out.append(TEXT_VA + i)
    return out
def imm_text_refs(t):
    tb = struct.pack('<I', t); out = []; i = 0
    while True:
        i = TEXT_BLOB.find(tb, i)
        if i < 0: break
        out.append(TEXT_VA + i); i += 1
    return out
def e8t(va):
    b = rd(va, 5)
    return va + 5 + struct.unpack_from('<i', b, 1)[0]
def pin(va, n, expect, label):
    got = rd(va, n)
    check(got is not None and got.hex() == expect, f'{label} @0x{va:08x}')
def iat_name(slot_va):
    slot_rva = slot_va - img_base
    imp_rva = struct.unpack_from('<I', data, pe_off + 24 + 96 + 8)[0]
    d = off_of_rva(imp_rva)
    if d is None: return None
    k = 0
    while True:
        oft, tds, fwd, name_rva, ft = struct.unpack_from('<IIIII', data, d + k * 20)
        if ft == 0 and name_rva == 0: break
        arr = oft if oft else ft
        a_off = off_of_rva(arr)
        if a_off is None: k += 1; continue
        idx = 0
        while True:
            v = struct.unpack_from('<I', data, a_off + idx * 4)[0]
            if v == 0: break
            if ft + idx * 4 == slot_rva and not (v & 0x80000000):
                hn = off_of_rva(v)
                if hn: return data[hn + 2:hn + 2 + 64].split(b'\x00')[0].decode('ascii', 'replace')
            idx += 1
        k += 1
    return None
def store_scan(label, va):
    """extent 内写内存指令扫描：disp 0x14/0x18 写站，返回非栈基写站清单。"""
    insns, end = body_pad(va)
    bad = []
    for ins in insns:
        if ins.mnemonic in ('push', 'pop'): continue
        for op in ins.operands:
            if op.type == capstone.x86.X86_OP_MEM and op.mem.disp in (0x14, 0x18):
                acc = getattr(op, 'access', None)
                is_wr = (acc is not None and (acc & getattr(capstone, 'CS_AC_WRITE', 2))) or \
                        (acc is None and ins.mnemonic in ('mov', 'movss', 'movups', 'movd', 'xchg') and ins.operands and ins.operands[0] is op)
                if is_wr:
                    base = ins.reg_name(op.mem.base) if op.mem.base else 'none'
                    if base not in ('ebp', 'esp'):
                        bad.append((hex(ins.address), base, ins.mnemonic + ' ' + ins.op_str))
    check(len(bad) == 0, f'{label} 非栈基 +0x14/+0x18 写站=0（实 {len(bad)} {bad[:3]}）')
    return bad

say('== S1 既档 join（e0313 R473 ctor 映射/EV9 臂基元）==')
pin(0x6F0585BD, 3, '8b4604', 'ctor os_pkt+0x04(btn_mask) 读')
pin(0x6F0585E1, 5, 'f30f104618', 'ctor movss xmm0,[esi+0x18]')
pin(0x6F0585EC, 5, 'f30f104614', 'ctor movss xmm0,[esi+0x14]')
check(e8t(0x6F0585F6) == 0x6F78A2D0, 'ctor ×0.8 原语 FUN_6f78a2d0（既档复钉）')
ARMS = (0x6F058D30, 0x6F058DA0, 0x6F058E10, 0x6F058E80, 0x6F058EF0, 0x6F058F60)
ARM_IDS = (0x400500C8, 0x400500CC, 0x400500CA, 0x400500CB, 0x400500C9, 0x400500CD)
ARM_ENDS = (0x6F058D9C, 0x6F058E0C, 0x6F058E7C, 0x6F058EEC, 0x6F058F5C, 0x6F058FCC)
for k, ae in enumerate(ARMS):
    check(rd(ae, 3).hex() == '558bec', f'臂{k} 入口 SEH 序言 @0x{ae:08x}')
    insns, end = body_pad(ae)
    check(end == ARM_ENDS[k] and len(insns) == 36, f'臂{k} extent=[0x{ae:08x},0x{end:08x}) {end-ae}B/{len(insns)}条（期望 108B/36）')
    idva = ae + 0x46
    got = struct.unpack('<I', rd(idva, 4))[0]
    check(rd(ae + 0x43, 3).hex() == 'c745c4' and got == ARM_IDS[k], f'臂{k} event_id c745c4 站 @0x{idva:08x} = 0x{got:08x}')
    check(rd(ae + 0x4A, 3).hex() == 'ff5010', f'臂{k} handler vt slot4 投递 @0x{ae+0x4A:08x}')

say('== S2 面③ 填装站：FUN_6f0598f0（客户区归一化比值两站）==')
insns, end = body_pad(0x6F0598F0)
check(0x6F0598F0 < end <= 0x6F059A50, f'FUN_6f0598f0 extent 尾=0x{end:08x}')
pin(0x6F0598F0, 3, '558bec', '钳制/归一化管线入口')
pin(0x6F059900, 8, 'f30f102d1089bb6f', 'movss xmm5,[0x6fbb8910]（右）')
pin(0x6F05990B, 8, 'f30f101d0889bb6f', 'movss xmm3,[0x6fbb8908]（左）')
pin(0x6F05991D, 8, 'f30f10358c0d956f', 'movss xmm6,[0x6f950d8c]（margin 1.0f）')
check(struct.unpack_from('<i', rd(0x6F059939, 6), 2)[0] + 0x6F059939 + 6 == 0x6F0599E4, '门 jnp@0x6f059939 → 0x6f0599e4（比值段汇合）')
check(struct.unpack_from('<i', rd(0x6F05995D, 6), 2)[0] + 0x6F05995D + 6 == 0x6F0599E4, '门 jnp@0x6f05995d → 0x6f0599e4（比值段汇合＝存储无条件）')
pin(0x6F059963, 4, '660f6ecf', 'movd xmm1,edi（钳制 x 载入）')
pin(0x6F059967, 3, '0f5bc9', 'cvtdq2ps xmm1')
pin(0x6F05996A, 4, '660f6ec6', 'movd xmm0,esi')
pin(0x6F059971, 3, '0f5bc0', 'cvtdq2ps xmm0')
pin(0x6F0599B0, 4, 'f30f2cf9', 'cvttss2si edi,xmm1（钳制 x 出）')
pin(0x6F0599D7, 4, 'f30f2cf0', 'cvttss2si esi,xmm0（钳制 y 出）')
check(e8t(0x6F0599DF) == 0x6F153550, 'warp 前送 FUN_6f153550（ClientToScreen+SetCursorPos）')
check(e8t(0x6F0599E7) == 0x6F153210, '分母源调用 FUN_6f153210（GetClientRect 包装）')
pin(0x6F0599EC, 3, '8b45f4', 'mov eax,[ebp-0x0c]（rect.right）')
pin(0x6F0599EF, 3, '2b45ec', 'sub eax,[ebp-0x14]（-left＝宽 A）')
pin(0x6F0599F2, 4, '660f6ecf', 'movd xmm1,edi（钳制 x）')
pin(0x6F0599F6, 3, '0f5bc9', 'cvtdq2ps xmm1')
pin(0x6F0599FF, 4, '660f6ec0', 'movd xmm0,eax（宽）')
pin(0x6F0599A3 + 0x60, 0, '', '') if False else None
pin(0x6F059A03, 3, '0f5bc0', 'cvtdq2ps xmm0（宽→f32）')
pin(0x6F059A06, 3, '8b45f8', 'mov eax,[ebp-0x08]（rect.bottom）')
pin(0x6F059A09, 3, '2b45f0', 'sub eax,[ebp-0x10]（-top＝高 B）')
pin(0x6F059A0C, 4, 'f30f5ec8', 'divss xmm1,xmm0（x/宽·机器操作数序）')
pin(0x6F059A10, 4, '660f6ec0', 'movd xmm0,eax（高）')
pin(0x6F059A14, 4, 'f30f110b', '填装站① movss [ebx],xmm1（*arg1=包+0x14=x/宽）')
pin(0x6F059A18, 4, '660f6ece', 'movd xmm1,esi（钳制 y）')
pin(0x6F059A24, 3, '0f5bc9', 'cvtdq2ps xmm1')
pin(0x6F059A27, 4, 'f30f5ec8', 'divss xmm1,xmm0（y/高）')
pin(0x6F059A2B, 8, 'f30f10058c0d956f', 'movss xmm0,[0x6f950d8c]（1.0f）')
pin(0x6F059A33, 4, 'f30f5cc1', 'subss xmm0,xmm1（1-y/高·y 翻转）')
pin(0x6F059A37, 4, 'f30f1100', '填装站② movss [eax],xmm0（*arg2=包+0x18）')
check(disasm_count(0x6F0598F0, 0x6F059A46) == 107, f'FUN_6f0598f0 条数 107（实 {disasm_count(0x6F0598F0, 0x6F059A46)}）')

say('== S2b 面③ 分母源 FUN_6f153210＝GetClientRect 包装（勘正候选）==')
pin(0x6F153210, 3, '568bf1', '矩形 getter 入口（push esi; mov esi,ecx）')
pin(0x6F153222, 7, '833d28aabd6f00', 'busy 槽1 门 [0x6fbdaa28]')
pin(0x6F15322B, 7, '833d2caabd6f00', 'busy 槽2 门 [0x6fbdaa2c]')
check(e8t(0x6F153236) == 0x6F14D670, '窗口句柄查取 FUN_6f14d670')
pin(0x6F15323B, 5, '6820aabd6f', 'push 0x6fbdaa20（RECT 缓存槽）')
pin(0x6F153241, 6, 'ff156ce8946f', 'call [0x6f94e86c]')
pin(0x6F15324B, 8, 'f30f6f0520aabd6f', 'movdqu xmm0,[0x6fbdaa20]（16 字节载入）')
pin(0x6F153258, 4, 'f30f7f06', 'movdqu [esi],xmm0（16 字节拷出＝4 dword）')
for slot, want in ((0x6F94E86C, 'GetClientRect'), (0x6F94E7DC, 'ClientToScreen'), (0x6F94E7F4, 'SetCursorPos'),
                   (0x6F94E7F8, 'GetCursorPos'), (0x6F94E7E0, 'ScreenToClient')):
    nm = iat_name(slot)
    check(nm == want, f'IAT [0x{slot:08x}] = {want}（实 {nm}）')

say('== S2c 面③ 模式槽 getter FUN_6f059a50 ==')
pin(0x6F059A50, 2, '33c0', 'xor eax,eax')
pin(0x6F059A52, 5, 'b902000000', 'mov ecx,2')
pin(0x6F059A57, 7, '833d0089bb6f01', 'cmp [0x6fbb8900],1')
pin(0x6F059A5E, 3, '0f44c1', 'cmove eax,ecx')
pin(0x6F059A61, 1, 'c3', 'ret')
check(disasm_count(0x6F059A50, 0x6F059A62) == 5, 'FUN_6f059a50 18B/5 条')

say('== S2d 面③ 六生产者逐站（包构造+填装接线）==')
# FUN_6f059f70 码0xb/臂0（press）
insns, end = body_pad(0x6F059F70)
check(end == 0x6F059FE9 and len(insns) == 40, f'FUN_6f059f70 extent=[0x6f059f70,0x{end:08x}) {end-0x6F059F70}B/{len(insns)}条')
pin(0x6F059F96, 2, '0bca', 'or ecx,edx（累积掩码 |=）')
pin(0x6F059F98, 6, '890df488bb6f', '[0x6fbb88f4]=ecx（累积槽写）')
pin(0x6F059F9E, 3, '8955dc', '[ebp-0x24]=edx（包+0x04=btn_mask）')
check(e8t(0x6F059FA7) == 0x6F059A50, 'mode getter 调用（包+0x10 源）')
pin(0x6F059FB5, 3, '8d45f0', 'lea eax,[ebp-0x10]（出参2=包+0x18）')
pin(0x6F059FB9, 3, '8d45ec', 'lea eax,[ebp-0x14]（出参1=包+0x14）')
check(e8t(0x6F059FBD) == 0x6F0598F0, 'FUN_6f0598f0 填装调用（0x6f059fbd）')
pin(0x6F059FC5, 5, 'ba0b000000', '事件码 edx=0xb')
check(e8t(0x6F059FD3) == 0x6F05AE90, '入泵 FUN_6f05ae90（0x6f059fd3）')
# FUN_6f05a060 码0xc/臂2
insns, end = body_pad(0x6F05A060)
check(end == 0x6F05A0D1 and len(insns) == 39, f'FUN_6f05a060 extent {end-0x6F05A060}B/{len(insns)}条')
pin(0x6F05A08B, 7, 'c745dc00000000', '[ebp-0x24]=0（包+0x04=0）')
check(e8t(0x6F05A095) == 0x6F059A50, 'mode getter（0x6f05a095）')
pin(0x6F05A0A2, 3, '8d45f0', 'lea eax,[ebp-0x10]（出参2）')
pin(0x6F05A0A6, 3, '8d45ec', 'lea eax,[ebp-0x14]（出参1）')
check(e8t(0x6F05A0AA) == 0x6F0598F0, 'FUN_6f0598f0 填装调用（0x6f05a0aa）')
pin(0x6F05A0B2, 5, 'ba0c000000', '事件码 edx=0xc')
check(e8t(0x6F05A0BA) == 0x6F05AE90, '入泵（0x6f05a0ba）')
# FUN_6f05a160 码0xe/臂4（release）
insns, end = body_pad(0x6F05A160)
check(end == 0x6F05A1E5 and len(insns) == 44, f'FUN_6f05a160 extent {end-0x6F05A160}B/{len(insns)}条')
pin(0x6F05A176, 6, '8b0df488bb6f', 'mov ecx,[0x6fbb88f4]')
pin(0x6F05A17E, 2, 'f7d0', 'not eax（~mask）')
pin(0x6F05A180, 2, '23c8', 'and ecx,eax（累积清位）')
pin(0x6F05A18F, 6, '890df488bb6f', '[0x6fbb88f4]=ecx')
check(e8t(0x6F05A19B) == 0x6F059A50, 'mode getter（0x6f05a19b）')
pin(0x6F05A1AC, 3, '8d45f0', 'lea eax,[ebp-0x10]（出参2）')
pin(0x6F05A1B0, 3, '8d45ec', 'lea eax,[ebp-0x14]（出参1）')
check(e8t(0x6F05A1B4) == 0x6F0598F0, 'FUN_6f0598f0 填装调用（0x6f05a1b4）')
pin(0x6F05A1BC, 5, 'ba0e000000', '事件码 edx=0xe')
check(e8t(0x6F05A1CA) == 0x6F05AE90, '入泵（0x6f05a1ca）')
# FUN_6f05a1f0 码0x10/臂5
insns, end = body_pad(0x6F05A1F0)
check(end == 0x6F05A261 and len(insns) == 37, f'FUN_6f05a1f0 extent {end-0x6F05A1F0}B/{len(insns)}条')
pin(0x6F05A218, 7, 'c745dc00000000', '[ebp-0x24]=0（包+0x04=0）')
check(e8t(0x6F05A225) == 0x6F059A50, 'mode getter（0x6f05a225）')
pin(0x6F05A233, 3, '8d45f0', 'lea eax,[ebp-0x10]（出参2）')
pin(0x6F05A237, 3, '8d45ec', 'lea eax,[ebp-0x14]（出参1）')
check(e8t(0x6F05A23B) == 0x6F0598F0, 'FUN_6f0598f0 填装调用（0x6f05a23b）')
pin(0x6F05A243, 5, 'ba10000000', '事件码 edx=0x10')
check(e8t(0x6F05A24B) == 0x6F05AE90, '入泵（0x6f05a24b）')
# FUN_6f059ff0 码0xf/臂1（模式置位·坐标常量零）
insns, end = body_pad(0x6F059FF0)
check(end == 0x6F05A057 and len(insns) == 32, f'FUN_6f059ff0 extent {end-0x6F059FF0}B/{len(insns)}条')
pin(0x6F05A008, 5, 'f30f7f45d8', 'movdqu [ebp-0x28],xmm0（包+0x00..+0x0f 清零）')
pin(0x6F05A018, 6, '89150089bb6f', '[0x6fbb8900]=edx（模式槽写）')
pin(0x6F05A01E, 5, 'f30f7f45e8', 'movdqu [ebp-0x18],xmm0（包+0x14..+0x23 常量零＝臂1 包无坐标）')
pin(0x6F05A023, 7, 'c745f800000000', '[ebp-0x08]=0（包+0x20=0）')
check(e8t(0x6F05A030) == 0x6F059A50, 'mode getter（0x6f05a030）')
pin(0x6F05A038, 5, 'ba0f000000', '事件码 edx=0xf')
check(e8t(0x6F05A043) == 0x6F05AE90, '入泵（0x6f05a043）')
# FUN_6f05a0e0 码0xd/臂3（cvtdq2ps 双站）
insns, end = body_pad(0x6F05A0E0)
check(end == 0x6F05A154 and len(insns) == 35, f'FUN_6f05a0e0 extent {end-0x6F05A0E0}B/{len(insns)}条')
pin(0x6F05A108, 4, 'c745dc00', 'mov dword [ebp-0x24],0（头 4 字节）')
check(e8t(0x6F05A112) == 0x6F059A50, 'mode getter（0x6f05a112）')
pin(0x6F05A117, 4, '660f6ec2', 'movd xmm0,edx')
pin(0x6F05A11D, 3, '0f5bc0', 'cvtdq2ps xmm0')
pin(0x6F05A123, 5, 'ba0d000000', '事件码 edx=0xd')
pin(0x6F05A12C, 5, 'f30f1145ec', '填装站 movss [ebp-0x14]（包+0x14=(float)mode getter edx）')
pin(0x6F05A131, 5, '660f6e4508', 'movd xmm0,[ebp+8]（arg1）')
pin(0x6F05A136, 3, '0f5bc0', 'cvtdq2ps xmm0')
pin(0x6F05A139, 5, 'f30f1145f0', '填装站 movss [ebp-0x10]（包+0x18=(float)arg1）')
check(e8t(0x6F05A13E) == 0x6F05AE90, '入泵（0x6f05a13e）')

say('== S2e 面③ drain 15 码跳表与 case 块（OS type→码→生产者）==')
pin(0x6F05A322, 3, '83fa0e', 'cmp edx,0xe（OS type 域 0..14）')
pin(0x6F05A32B, 7, 'ff249560a4056f', 'jmp [edx*4+0x6f05a460]')
tbl = rd(0x6F05A460, 60)
cases = [struct.unpack_from('<I', tbl, i * 4)[0] for i in range(15)]
want_cases = [0x6F05A332, 0x6F05A344, 0x6F05A355, 0x6F05A366, 0x6F05A37A, 0x6F05A38B, 0x6F05A3AA,
              0x6F05A3B8, 0x6F05A3CC, 0x6F05A3E0, 0x6F05A3F7, 0x6F05A434, 0x6F05A409, 0x6F05A41B, 0x6F05A448]
check(cases == want_cases, f'15 项跳表真序（机器读数；type11/12/13=0x6f05a434/409/41b）')
case_calls = ((0x6F05A33B, 0x6F059D70, 't0'), (0x6F05A34C, 0x6F059DC0, 't1'), (0x6F05A35D, 0x6F05A2A0, 't2'),
              (0x6F05A371, 0x6F059E40, 't3'), (0x6F05A382, 0x6F05A270, 't4'), (0x6F05A3AF, 0x6F059E10, 't6'),
              (0x6F05A3C3, 0x6F059E90, 't7'), (0x6F05A3D7, 0x6F059F00, 't8'), (0x6F05A3EE, 0x6F059F70, 't9→臂0'),
              (0x6F05A400, 0x6F05A060, 't10→臂2'), (0x6F05A412, 0x6F05A0E0, 't11→臂3'), (0x6F05A42B, 0x6F05A160, 't12→臂4'),
              (0x6F05A43F, 0x6F05A1F0, 't13→臂5'))
for st, t, tag in case_calls:
    check(e8t(st) == t, f'drain case {tag} call @0x{st:08x} → 0x{t:08x}')

say('== S2f 面③ 观察者泵 FUN_6f05ae90 与出链 case 表 ==')
insns, end = body_pad(0x6F05AE90)
check(end == 0x6F05B07D and len(insns) == 182, f'FUN_6f05ae90 extent=[0x6f05ae90,0x{end:08x}) 493B/{len(insns)}条')
pin(0x6F05AEC5, 2, '6a57', 'push 0x57（空门兜底 tag）')
check(e8t(0x6F05AEC7) == 0x6F120622, '0x57 兜底 alloc')
check(e8t(0x6F05AEE6) == 0x6F05C230, '同步分派 FUN_6f05c230（0x6f05aee6）')
check(e8t(0x6F05AEFA) == 0x6F05E700, '位读取器 FUN_6f05e700（0x6f05aefa）')
pin(0x6F05AF10, 7, '8d1c4517000000', 'lea ebx,[eax*2+0x17]')
pin(0x6F05AF19, 3, '8d1c9e', 'lea ebx,[esi+ebx*4]（槽基=ecx+0x5c+code*12）')
pin(0x6F05AFFB, 4, '837e1400', 'cmp [esi+0x14],0（节点环旗）')
pin(0x6F05B001, 3, '8b560c', 'mov edx,[esi+0xc]（节点 ctx→臂 edx）')
pin(0x6F05B004, 3, '8b4d08', 'mov ecx,[ebp+8]（包→臂 ecx）')
pin(0x6F05B007, 3, '8b4608', 'mov eax,[esi+8]（节点 fnptr=臂址）')
pin(0x6F05B00A, 2, 'ffd0', 'call eax（臂调用站）')
pin(0x6F05AEE0, 3, 'ff7508', 'push [ebp+8]（包载荷穿透分派）')
t3 = [struct.unpack_from('<I', rd(0x6F05C290, 12), i * 4)[0] for i in range(3)]
check(t3 == [0x6F05C25D, 0x6F05C267, 0x6F05C277], f'出链 case 表 3 项（实 {[hex(x) for x in t3]}）')
bt = rd(0x6F05C2A0, 13)
check(bt.hex() == '00030303030301010302030302', f'13 字节表（码2..14→case；码0xb→2/码0xe→2/码0xd→3）')
pin(0x6F05C247, 3, '8d46fe', 'lea eax,[esi-2]（码域）')
pin(0x6F05C27F, 3, '0f94c0', 'sete al（码==0xb 置位旗）')
pin(0x6F05C282, 3, '8b5204', 'mov edx,[edx+4]（包+4=btn_mask 作位掩码）')
pin(0x6F05C213, 4, '837d0800', 'FUN_6f05c210 门 cmp [ebp+8],0')
pin(0x6F05C219, 6, '0991c4010000', 'or [ecx+0x1c4],edx（置位支）')
pin(0x6F05C225, 6, '2191c4010000', 'and [ecx+0x1c4],edx（清位支·edx 已取反）')
pin(0x6F05E700, 9, '8b4144d1e883e001c3', 'FUN_6f05e700 全形 9B/4 条＝[ecx+0x44] bit1 读取器（R473 候选域勘正候选：非出链分派体）')
check(disasm_count(0x6F05E700, 0x6F05E709) == 4, 'FUN_6f05e700 4 条')

say('== S2g 面③ 模式置位包装 FUN_6f059ca0（臂1 生产者 caller）==')
insns, end = body_pad(0x6F059CA0)
check(end == 0x6F059D02 and len(insns) == 38, f'FUN_6f059ca0 extent 98B/{len(insns)}条')
pin(0x6F059CC8, 2, '23c1', 'and eax,ecx（掩码子集门）')
pin(0x6F059CCA, 2, '3bc8', 'cmp ecx,eax')
pin(0x6F059CDE, 6, '890dfc88bb6f', '[0x6fbb88fc]=ecx（新设备态槽写）')
pin(0x6F059CE4, 6, '3b350089bb6f', 'cmp esi,[0x6fbb8900]（模式同值门）')
check(e8t(0x6F059CEE) == 0x6F153510, '前置 FUN_6f153510')
check(e8t(0x6F059CF7) == 0x6F059FF0, '→码 0xf 生产者（臂1）')

say('== S2h 面③ 发射链五体负证（任务书点名链上零 os_pkt 填装站）==')
CHAIN = ((0x6F4A12B0, 0x6F4A13E5, 115, 'FUN_6f4a12b0'), (0x6F528CB0, 0x6F528DC4, 104, 'FUN_6f528cb0'),
         (0x6F4A15F0, 0x6F4A1652, 37, 'FUN_6f4a15f0'), (0x6F41BD50, 0x6F41BD9C, 29, 'FUN_6f41bd50'),
         (0x6F545390, 0x6F5453B6, 15, 'FUN_6f545390'))
for va, wend, wcnt, name in CHAIN:
    insns, end = body_pad(va)
    check(end == wend and len(insns) == wcnt, f'{name} extent join＝[0x{va:08x},0x{end:08x}) {end-va}B/{len(insns)}条（R470/R513 既档）')
    store_scan(name, va)
pin(0x6F41BD83, 3, 'ff7518', '壳③ [ebp+0x18] 信封参读')
pin(0x6F41BD86, 3, 'ff7514', '壳③ [ebp+0x14] 信封参读（唯一 +0x14/+0x18 触点＝栈参非包域）')

say('== S3 面④ 六臂语义表：带 A 注册 thunk（FUN_6f057a90/±1.0f）==')
BAND_A = (
    (0x6F059250, 0x6F05929E, 0x400500C8, 0x6F058D30, 0x6F059276, 0xB, 0x6F05927B, 0x6F059269, '3f800000', 0x6F059280, 0x6F05925F, 0x6F059258),
    (0x6F0592A0, 0x6F0592EE, 0x400500CC, 0x6F058DA0, 0x6F0592C6, 0xF, 0x6F0592CB, 0x6F0592B9, 'bf800000', 0x6F0592D0, 0x6F0592AF, 0x6F0592A8),
    (0x6F0592F0, 0x6F05933E, 0x400500CA, 0x6F058E10, 0x6F059316, 0xC, 0x6F05931B, 0x6F059309, '3f800000', 0x6F059320, 0x6F0592FF, 0x6F0592F8),
    (0x6F059340, 0x6F05938E, 0x400500CB, 0x6F058E80, 0x6F059366, 0xD, 0x6F05936B, 0x6F059359, '3f800000', 0x6F059370, 0x6F05934F, 0x6F059348),
    (0x6F059390, 0x6F0593DE, 0x400500C9, 0x6F058EF0, 0x6F0593B6, 0xE, 0x6F0593BB, 0x6F0593A9, 'bf800000', 0x6F0593C0, 0x6F05939F, 0x6F059398),
    (0x6F0593E0, 0x6F05942E, 0x400500CD, 0x6F058F60, 0x6F059406, 0x10, 0x6F05940B, 0x6F0593F9, 'bf800000', 0x6F059410, 0x6F0593EF, 0x6F0593E8),
)
for i, (st, send, uid, arm, armst, code, codest, scst, scv, regst, gatest, getst) in enumerate(BAND_A):
    insns, end = body_pad(st)
    check(end == send and len(insns) == 24, f'带A thunk{i} extent 78B/{len(insns)}条 @0x{st:08x}')
    check(rd(st + 1, 5).hex() == '68' + struct.pack('<I', uid).hex(), f'带A thunk{i} id push @0x{st+1:08x} = 0x{uid:08x}')
    check(rd(armst, 5).hex() == 'ba' + struct.pack('<I', arm).hex(), f'带A thunk{i} 臂址 mov edx @0x{armst:08x}')
    check(rd(codest, 5).hex() == 'b9' + struct.pack('<I', code).hex(), f'带A thunk{i} 队列码 mov ecx = 0x{code:x}')
    check(rd(scst, 7).hex() == 'c70424' + struct.pack('<I', int(scv, 16)).hex(), f'带A thunk{i} 缩放 imm32 = {scv}')
    check(e8t(regst) == 0x6F057A90, f'带A thunk{i} 注册体 FUN_6f057a90')
    check(e8t(gatest) == 0x6F0566D0, f'带A thunk{i} 观察者门 FUN_6f0566d0')
    check(e8t(getst) == 0x6F058990, f'带A thunk{i} 管理器 FUN_6f058990')

say('== S3b 面④ 带 B 第二注册家族（FUN_6f058060/门 FUN_6f056e00/参 -1）==')
BAND_B = (
    (0x6F059620, 0x400500C8, 0x6F058D30, 0xB, 0x6F059659, 0x6F05962D, 0x6F059647),
    (0x6F059660, 0x400500CC, 0x6F058DA0, 0xF, 0x6F059699, 0x6F05966D, 0x6F059687),
    (0x6F0596A0, 0x400500CA, 0x6F058E10, 0xC, 0x6F0596D9, 0x6F0596AD, 0x6F0596C7),
    (0x6F0596E0, 0x400500CB, 0x6F058E80, 0xD, 0x6F059719, 0x6F0596ED, 0x6F059707),
    (0x6F059720, 0x400500C9, 0x6F058EF0, 0xE, 0x6F059759, 0x6F05972D, 0x6F059747),
    (0x6F059760, 0x400500CD, 0x6F058F60, 0x10, 0x6F059799, 0x6F05976D, 0x6F059787),
)
for i, (st, uid, arm, code, regst, gatest, negst) in enumerate(BAND_B):
    check(rd(st + 1, 5).hex() == '68' + struct.pack('<I', uid).hex(), f'带B block{i} id push @0x{st+1:08x}')
    check(e8t(gatest) == 0x6F056E00, f'带B block{i} 二级门 FUN_6f056e00')
    check(rd(negst, 2).hex() == '6aff', f'带B block{i} push -1')
    check(e8t(regst) == 0x6F058060, f'带B block{i} 第二注册体 FUN_6f058060（码 0x{code:x} 臂 0x{arm:08x} 同配对）')

say('== S3c 面④ 注册体 FUN_6f057a90（桶去重+缩放入节点）==')
insns, end = body_pad(0x6F057A90)
check(end == 0x6F057B63 and len(insns) == 82, f'FUN_6f057a90 extent 211B/{len(insns)}条')
pin(0x6F057AA0, 3, '83fa1d', '码域门 cmp edx,0x1d（0..0x1c）')
pin(0x6F057AE5, 7, '8d0cb52088bb6f', '桶基 lea ecx,[esi*4+0x6fbb8820]（8 桶×12B）')
pin(0x6F057AF1, 7, '8b0cb58888bb6f', '桶计数 [esi*4+0x6fbb8888]')
pin(0x6F057B00, 3, '39590c', '去重 cmp [ecx+0xc],ebx（callback）')
pin(0x6F057B23, 5, 'f30f10450c', 'movss xmm0,[ebp+0xc]（缩放 ±1.0f 读入）')
check(e8t(0x6F057B37) == 0x6F05B360, '命中节点更新 FUN_6f05b360')

say('== S3d 面④ 臂 caller 三通道与 ctor caller 谱 ==')
for k, ae in enumerate(ARMS):
    check(rel_callers(ae) == [], f'臂{k} E8+E9 直呼=0（纯指针回调）')
    refs = imm_text_refs(ae)
    wref = [0x6F059277, 0x6F059650] if k == 0 else [0x6F0592C7, 0x6F059690] if k == 1 else \
           [0x6F059317, 0x6F0596D0] if k == 2 else [0x6F059367, 0x6F059710] if k == 3 else \
           [0x6F0593B7, 0x6F059750] if k == 4 else [0x6F059407, 0x6F059790]
    check(refs == wref, f'臂{k} imm32 引用恰 2 站＝带A+带B（实 {[hex(x) for x in refs]}）')
ctor_callers = rel_callers(0x6F058560)
want_ctor = [0x6F058D5F, 0x6F058DCF, 0x6F058E3F, 0x6F058EAF, 0x6F058F1F, 0x6F058F8F,
             0x6F0B7F84, 0x6F0B8006, 0x6F0B810D, 0x6F0B8193, 0x6F353136]
check(ctor_callers == want_ctor, f'ctor caller 谱 11 站（6 臂+第二生产族 4+0x6f353136）')

say('== S3e 面④ 消费侧 imm32 站全 enumeration（臂外）==')
CONSUMER = {
    0x400500C8: [0x6F059252, 0x6F05928C, 0x6F059291, 0x6F059622, 0x6F059633, 0x6F09B4A1, 0x6F0B7F9B,
                 0x6F2A8D22, 0x6F2D72A6, 0x6F2E18A5, 0x6F2E18AA, 0x6F2EF897, 0x6F34A548, 0x6F34A54D],
    0x400500CC: [0x6F0592A2, 0x6F0592DC, 0x6F0592E1, 0x6F059662, 0x6F059673],
    0x400500CA: [0x6F0592F2, 0x6F05932C, 0x6F059331, 0x6F0596A2, 0x6F0596B3, 0x6F0B8029],
    0x400500CB: [0x6F059342, 0x6F05937C, 0x6F059381, 0x6F0596E2, 0x6F0596F3],
    0x400500C9: [0x6F059392, 0x6F0593CC, 0x6F0593D1, 0x6F059722, 0x6F059733, 0x6F09B531, 0x6F0B8120,
                 0x6F351B8D, 0x6F35F980, 0x6F35F985, 0x6F39FD08, 0x6F39FD31],
    0x400500CD: [0x6F0593E2, 0x6F05941C, 0x6F059421, 0x6F059762, 0x6F059773, 0x6F0B81A6, 0x6F343EFB,
                 0x6F357860, 0x6F357865, 0x6F3578ED],
}
arm_st = set()
for ae in ARMS:
    arm_st.update(range(ae, ae + 0x70))
for uid, want in CONSUMER.items():
    got = [x for x in imm_text_refs(uid) if x not in arm_st]
    check(got == want, f'0x{uid:08x} 臂外站全表 {len(want)} 站（实 {len(got)}）')
# 形态分类钉（switch/cmp/覆写/push）
pin(0x6F09B4A1 - 1, 1, '3d', 'switch cmp eax,0x400500c8（宿主 0x6f09b490）')
pin(0x6F09B531 - 1, 1, '2d', 'switch sub eax,0x400500c9（同宿主·跳表基）')
pin(0x6F0B7F9B - 3, 3, 'c745c4', '第二生产族 event_id 覆写（宿主 0x6f0b7f40）')
pin(0x6F0B8029 - 3, 3, 'c745c4', '第二生产族覆写 ca（宿主 0x6f0b7f40 域）')
pin(0x6F0B8120 - 3, 3, 'c745c4', '第二生产族覆写 c9（宿主 0x6f0b80d0）')
pin(0x6F0B81A6 - 3, 3, 'c745c4', '第二生产族覆写 cd（宿主 0x6f0b8160）')
pin(0x6F343EFB - 2, 2, '81ff', '消费 switch cmp edi,0x400500cd（宿主 0x6f343dd0）')
pin(0x6F351B8D - 2, 2, '293d', '消费 cmp eax,0x400500c9（宿主 0x6f3519c0）')
pin(0x6F39FD08 - 1, 1, '3d', '消费 cmp eax,0x400500c9（宿主 0x6f39fcd0）')
pin(0x6F39FD31 - 1, 1, '3d', '消费 cmp eax,0x400500c9（宿主 0x6f39fd20）')
pin(0x6F34A548 - 1, 1, '68', 'CGameUI ctor（0x6f349fa0）双 push c8 站①')
pin(0x6F34A54D - 1, 1, '68', 'CGameUI ctor 双 push c8 站②')

say('== S4 面③④ 生产者 caller 谱（全走 drain 分派体/模式包装/批量释放环）==')
prod_want = (
    (0x6F059F70, [0x6F05A3EE]), (0x6F05A060, [0x6F05A400]), (0x6F05A0E0, [0x6F05A412]),
    (0x6F05A160, [0x6F059D9E, 0x6F05A42B]), (0x6F059FF0, [0x6F059CF7]), (0x6F05A1F0, [0x6F05A43F]),
    (0x6F05A270, [0x6F05A382]), (0x6F059E90, [0x6F05A3C3]), (0x6F059F00, [0x6F05A3D7]))
for t, want in prod_want:
    got = rel_callers(t)
    check(got == want, f'生产者 0x{t:08x} caller 谱 {len(want)} 站（实 {[hex(x) for x in got]}）')
insns, end = body_pad(0x6F059D70)
check(end == 0x6F059DB5 and len(insns) == 32, f'FUN_6f059d70 批量释放环 extent 69B/{len(insns)}条')
pin(0x6F059D88, 3, '8d70ff', 'lea esi,[eax-1]（最低位提取）')
check(e8t(0x6F059D9E) == 0x6F05A160, '批量环→release 生产者 FUN_6f05a160')

say('')
say(f'SUMMARY PASS={PASS} FAIL={FAIL} TOTAL={PASS+FAIL}')
say('CMDBAR-PKT-EV 零桥 capstone 探针（E-0333 EV9 沿留③④闭合：os_pkt+0x14/+0x18 填装站＋六臂 event_id 语义表）')
if WRITE:
    os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
    open(SUMMARY_PATH, 'wb').write(('\n'.join(LINES) + '\n').encode('utf-8'))
    print(f'WRITE sha256={hashlib.sha256(open(SUMMARY_PATH, "rb").read()).hexdigest()}')
elif CHECK:
    same = ('\n'.join(LINES) + '\n').encode('utf-8') == open(SUMMARY_PATH, 'rb').read()
    print(f'CHECK same={same}')
    sys.exit(0 if same else 1)
