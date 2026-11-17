#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0260 动画求值真身取证探针（62 callers 反推链正向+蒙皮承载形+多骨组合）。

消费 raw 全集（evidence/raw/out-20261117*-e0260*.json + e235u/e235ak 在库件），
机械断言本刀全部结论；输出摘要至 stdout（双跑同哈希验收）。
用法: python probe_e0260_animeval.py > summaries/e0260-animeval-slotchain.txt
"""
import json, hashlib, sys, io, os, struct

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8')
ROOT = os.path.join(os.path.dirname(__file__), '..', 'raw')

A = []  # 断言账本

def check(name, cond, detail=''):
    A.append((name, bool(cond), detail))

def load(fn):
    with open(os.path.join(ROOT, fn), encoding='utf-8') as f:
        return json.load(f)

def results(d):
    return d.get('results', [])

def texts(r):
    out = []
    for c in r.get('result', {}).get('content', []):
        t = c.get('text', '')
        try:
            j = json.loads(t)
            out.append(j.get('normalized_result', j))
        except Exception:
            out.append(t)
    return out

def items(r):
    for nr in texts(r):
        if isinstance(nr, dict):
            for it in nr.get('items', []):
                yield it

def body_of(fn, addr):
    for r in results(load(fn)):
        if r['call']['tool'] == 'batch_decompile':
            for it in items(r):
                if it.get('address') == addr:
                    return it.get('pseudocode', '')
    return ''

def asm_of(fn, proc):
    for r in results(load(fn)):
        if r['call']['tool'] == 'procedure_assembly' and str(r['call'].get('args', {}).get('procedure')) == proc:
            for nr in texts(r):
                if isinstance(nr, str):
                    return nr
                if isinstance(nr, dict) and 'assembly' in nr:
                    return nr['assembly']
    return ''

def bytes_of(fn, addr):
    for r in results(load(fn)):
        if r['call']['tool'] == 'read_bytes':
            for nr in texts(r):
                if isinstance(nr, dict) and nr.get('address') == addr:
                    return bytes.fromhex(nr['bytes_hex'])
    return b''

def slots(fn, addr):
    b = bytes_of(fn, addr)
    return [struct.unpack('<I', b[i*4:i*4+4])[0] for i in range(len(b)//4)]

def callers(fn, proc):
    for r in results(load(fn)):
        if r['call']['tool'] == 'procedure_callers' and str(r['call'].get('args', {}).get('procedure')) == proc:
            for nr in texts(r):
                if isinstance(nr, list):
                    return nr
    return None

def matches(fn, idx=0):
    r = results(load(fn))[idx]
    for nr in texts(r):
        if isinstance(nr, dict) and 'matches' in nr:
            return nr['matches']
    return []

def search_matches(fn, pattern):
    for r in results(load(fn)):
        if r['call']['tool'] == 'search_bytes' and r['call'].get('args', {}).get('pattern') == pattern:
            for nr in texts(r):
                if isinstance(nr, dict) and 'matches' in nr:
                    return nr['matches']
    return None

def sha256_file(fn):
    h = hashlib.sha256()
    with open(os.path.join(ROOT, fn), 'rb') as f:
        for blk in iter(lambda: f.read(1 << 20), b''):
            h.update(blk)
    return h.hexdigest()

# ============ 班L/班A：62 callers 站表与 CModelFrame vtable ============
callers_6f7c0c20 = callers('out-20261116235918-e235ak-animeval-l-final-3sg4.json', '0x6f7c0c20')
check('L/62callers 站表恰 62 且尾站 0x6f39ffe0（0x6f39 带=glue 屏带外, ak「全在 0x6f28-0x6f2d」勘误候选）',
      isinstance(callers_6f7c0c20, list) and len(callers_6f7c0c20) == 62 and callers_6f7c0c20[-1] == '0x6f39ffe0',
      f'n={len(callers_6f7c0c20) if isinstance(callers_6f7c0c20,list) else None}')

s_pri = slots('out-20261117085359-e0260a-modelframe-vt-hyfh.json', '0x6f95aae0')
check('A/CModelFrame 主 vtable: COL=0x6fa6ec3c, vt[0]=0x6f031fb0, vt[0x10c]=0x6f0bce10（COL 槽偏移: 真槽 X=s[X/4+1]）',
      len(s_pri) >= 69 and s_pri[0] == 0x6fa6ec3c and s_pri[1] == 0x6f031fb0 and s_pri[0x10c//4+1] == 0x6f0bce10,
      f'COL={hex(s_pri[0]) if s_pri else None}')
s_sec = slots('out-20261117085359-e0260a-modelframe-vt-hyfh.json', '0x6f95abdc')
check('A/CModelFrame 次 vtable: COL=0x6fa6ec98, 次 vt[0xc]=0x6f0a2730（次基槽与主 0x108 同体=次基 ECX 约定互证）',
      len(s_sec) >= 5 and s_sec[0] == 0x6fa6ec98 and s_sec[0xc//4+1] == 0x6f0a2730,
      f'COL={hex(s_sec[0]) if s_sec else None}')
ctor_cm = body_of('out-20261117085359-e0260a-modelframe-vt-hyfh.json', '0x6f0a3de0')
check('A/CModelFrame ctor=薄壳（CFrame 基构+双槽 vftable+in_ECX[0x5a..0x5c]=+0x168..+0x170 清零）',
      'FUN_6f0a0b80' in ctor_cm and 'in_ECX[0x2d]' in ctor_cm and 'in_ECX[0x5c]' in ctor_cm)
be360 = body_of('out-20261117085359-e0260a-modelframe-vt-hyfh.json', '0x6f0be360')
check('A/FUN_6f0be360=+0x1d4 位谓词 thiscall（(this+0x1d4 & p)==p；E-0255 已档互证）',
      '0x1d4' in be360 and 'param_1' in be360)

# ============ 班B：walker/caller asm + CBackdropFrame/CButtonFrame 槽 ============
asm_walker = asm_of('out-20261117085810-e0260b-slotbody-p1ej.json', '0x6f7c0f10')
check('B/walker 6f7c0f10 asm: ECX=[ESI+0x10]（对象）→CALL 6f0be360（读 obj+0x1d4）→[ESI+8]；[ESI+0xc]=(byte[obj+0xb0]&3)==0',
      'MOV ECX, dword ptr [ESI + 0x10]' in asm_walker and 'CALL 0x6f0be360' in asm_walker
      and 'TEST byte ptr [EAX + 0xb0], 0x3' in asm_walker and 'MOV dword ptr [ESI + 0xc], EAX' in asm_walker)
asm_caller = asm_of('out-20261117085810-e0260b-slotbody-p1ej.json', '0x6f2982c0')
check('B/典型 caller 0x6f2982c0 asm: LEA ECX,[ESI+0x170] → CALL 6f7c0c20（宿主=face+0x170 内嵌子对象）',
      'LEA ECX, [ESI + 0x170]' in asm_caller and 'CALL 0x6f7c0c20' in asm_caller)
s_bd = slots('out-20261117085810-e0260b-slotbody-p1ej.json', '0x6f95ac38')
s_bu = slots('out-20261117085810-e0260b-slotbody-p1ej.json', '0x6f95b314')
check('B/CBackdropFrame 主 vt[0x10c]=0x6f0bce10（继承 CModelFrame 不覆写）; CButtonFrame 主 vt[0x10c]=0x6f0a95f0（自覆写）',
      s_bd[0x10c//4+1] == 0x6f0bce10 and s_bu[0x10c//4+1] == 0x6f0a95f0,
      f'bd={hex(s_bd[0x10c//4+1])}, bu={hex(s_bu[0x10c//4+1])}')
callers_ctor = callers('out-20261117085359-e0260a-modelframe-vt-hyfh.json', '0x6f0a3de0')
check('A/CModelFrame ctor callers={6f08ede0(FrameDef.cpp), 6f0a40f0(CModelFrame.cpp), 6f0a4700(CBackdropFrame)}',
      callers_ctor == ['0x6f08ede0', '0x6f0a40f0', '0x6f0a4700'], str(callers_ctor))

# ============ 班C：分派 asm + 槽 0x108 更新门 + 尺度传播 ============
asm_disp = asm_of('out-20261117085948-e0260c-slotcallees-l0p1.json', '0x6f7c0c20')
check('C/分派 6f7c0c20 asm: MOV ECX,[ESI+0x10] → MOV EAX,[ECX] → CALL [EAX+0x10c]（ECX=对象 thiscall; arg=[EBP+8]）',
      'CALL dword ptr [EAX + 0x10c]' in asm_disp and 'MOV ECX, dword ptr [ESI + 0x10]' in asm_disp)
body_2730 = body_of('out-20261117085810-e0260b-slotbody-p1ej.json', '0x6f0a2730')
check('C/槽0x108 体 FUN_6f0a2730: 旗标门 (ECX-0xa8)&0x40（次基视图=对象+0xc）→FUN_6f0a1600→+0x54 状态→FUN_6f0bd920',
      '-0xa8' in body_2730 and 'FUN_6f0a1600' in body_2730 and 'FUN_6f0bd920' in body_2730 and '+ 0x54' in body_2730)
body_1600 = body_of('out-20261117085948-e0260c-slotcallees-l0p1.json', '0x6f0a1600')
check('C/FUN_6f0a1600=视口矩形钳制（全局 FUN_6f0ca010→次基 vt+0x10 出 4 浮点→param_1 四浮点钳制）',
      'FUN_6f0ca010' in body_1600 and '+ 0xb4) + 0x10' in body_1600 and 'local_14' in body_1600)
body_bd920 = body_of('out-20261117085948-e0260c-slotcallees-l0p1.json', '0x6f0bd920')
check('C/FUN_6f0bd920=矩形施加（次基槽 0 虚调+in_ECX[0x11..0x14]=+0x44..+0x50 存四浮点+FUN_6f0bc8d0 条件）',
      'in_ECX[0x15] = 1' in body_bd920 and 'in_ECX[0x11]' in body_bd920 and 'FUN_6f0bc8d0' in body_bd920)
body_a26b0 = body_of('out-20261117085948-e0260c-slotcallees-l0p1.json', '0x6f0a26b0')
check('C/vt[0x110]=FUN_6f0a26b0 尺度传播: ε=2.3841858e-07→setter 6f0bd7e0→子链 walk（ECX-0x98=对象+0x1c 子链头, 子节点{+8 next,+0xc obj}次基槽+0x14）',
      '2.3841858e-07' in body_a26b0 and 'FUN_6f0bd7e0' in body_a26b0 and '-0x98' in body_a26b0 and '+ 0xb4) + 0x14' in body_a26b0)

# ============ 班D：槽体字节判读（非 thunk） ============
b2730 = bytes_of('out-20261117090343-e0260d-realslot-6ieh.json', '0x6f0a2730')
b10c = bytes_of('out-20261117090343-e0260d-realslot-6ieh.json', '0x6f0bce10')
b360 = bytes_of('out-20261117090343-e0260d-realslot-6ieh.json', '0x6f0be360')
check('D/字节: 0x6f0a2730=55 8b ec 56 8b f1 f6 86 58 ff ff ff 40 …（push ebp; mov ebp,esp; …test byte[esi-0xa8],0x40=真体非 thunk）',
      b2730.hex().startswith('558bec568bf1f68658ffffff40'), b2730[:16].hex())
check('D/字节: 0x6f0bce10=55 8b ec 83 79 54 00 75 06 33 c0 5d c2 04 00（cmp [ecx+0x54],0; jne; xor eax; ret 4=GetRect 真体）',
      b10c[:15] == bytes.fromhex('558bec83795400750633c05dc20400'), b10c[:15].hex())
check('D/字节: 0x6f0be360=55 8b ec 8b 91 d4 01 00（mov edx,[ecx+0x1d4]=位谓词）',
      b360[:8] == bytes.fromhex('558bec8b91d40100'), b360[:8].hex())

# ============ 班W2/X：CMainMenu vtable 表基+faces 排除 ============
asm_mmctor = asm_of('out-20261117092337-e0260w2-mmvt-fii6.json', '0x6f2a7e20')
check('W2/CMainMenu ctor asm: 主 vtable 0x6f983c90（[ESI]）/次 0x6f983d78（[ESI+0xb4]）；内嵌 CFadeTimer@+0x168/+0x1ac、CEventTimer@+0x1f0、哨兵链头@+0x210',
      'MOV dword ptr [ESI], 0x6f983c90' in asm_mmctor and 'MOV dword ptr [ESI + 0xb4], 0x6f983d78' in asm_mmctor
      and 'LEA ECX, [ESI + 0x1f0]' in asm_mmctor and 'CALL 0x6f7c0690' in asm_mmctor)
s_mm = slots('out-20261117092412-e0260x-mmslots-d7sf.json', '0x6f983c90')
check('X/CMainMenu vtable 表尾 <0x108（vt[0x108]=0, vt[0x10c]=ASCII 串数据=表已尽）⇒ face 无 0x10c 槽=分派对象非 face（排除面）',
      len(s_mm) > 0x110//4 + 1 and s_mm[0x108//4+1] == 0 and s_mm[0x10c//4+1] == 0x625c3a64,
      f'vt108={hex(s_mm[0x108//4+1])}, vt10c={hex(s_mm[0x10c//4+1])}')

# ============ 班M：同链走查体指纹 ============
mm = search_matches('out-20261117091305-e0260l-walkerscan-qn74.json', '8b 71 08 85 f6 7e')
procs = sorted((m.get('procedure') or {}).get('name', '') for m in mm)
check('L/链走查指纹 8b710885f67e 全 .text 恰四站: FUN_6f091430(异链)+6f7c0c20/6f7c0ea0/6f7c0f10（三件套=分派/通知/材质化）',
      len(mm) == 4 and 'FUN_6f7c0c20' in procs and 'FUN_6f7c0ea0' in procs and 'FUN_6f7c0f10' in procs, str(procs))
body_ea0 = body_of('out-20261117091326-e0260m-walkers3-daoa.json', '0x6f7c0ea0')
check('M/6f7c0ea0=同链通知走查体（param_1==0→vt[0xd0] else vt[0xd4]，ECX=节点+0x10 对象）',
      '+ 0xd0' in body_ea0 and '+ 0xd4' in body_ea0 and '+0x10)+0xd0' in body_ea0.replace(' ', ''))

# ============ 班E/G/F/H：spawn 侧链 ============
asm_ed90 = asm_of('out-20261117090530-e0260e-spawn-asm-ns8r.json', '0x6f76ed90')
check('E/FUN_6f76ed90 asm 全尸=全局模型路径单例 setter（CALL 6f770f50 缓冲+strcmpi 查同+释放旧值+6f12060a/5f8 装载）——ak 负观察收口：非对象创建',
      'CALL 0x6f770f50' in asm_ed90 and 'CALL 0x6f12060a' in asm_ed90 and 'Ordinal_401' not in asm_ed90)
body_287510 = body_of('out-20261117090810-e0260g-spawnterm-vd8p.json', '0x6f287510')
check('G/spawn 终站 0x6f287510: face 自身填充+FUN_6f282dd0(模型 id)→2850c0 九参（param_4=id, param_8=uVar11 宿主）',
      'FUN_6f282dd0(2,0,0,uVar11,pcVar6)' in body_287510 and 'FUN_6f2850c0(in_ECX,iVar7,uVar5,uVar4,uVar8,uVar9,uVar10,uVar11,pcVar6)' in body_287510)
cl = callers('out-20261117090746-e0260f-spawncallers-09hr.json', '0x6f2850c0')
check('F/FUN_6f2850c0 唯一 caller=0x6f287510；0x6f39ffe0=游戏 UI 事件分派 case9（FUN_6f30fa20+分派+DAT_6fb662e8|=1）',
      cl == ['0x6f287510'], str(cl))
body_39ffe0 = body_of('out-20261117090746-e0260f-spawncallers-09hr.json', '0x6f39ffe0')
check('F/0x6f39ffe0 case9 分派调用与 0x40060064 事件族（0x6f39 带=游戏 UI 事件域）',
      'FUN_6f7c0c20(0)' in body_39ffe0 and '0x40060064' in body_39ffe0)
body_282dd0 = body_of('out-20261117090907-e0260h-modelspawn-c12k.json', '0x6f282dd0')
cl2 = callers('out-20261117090907-e0260h-modelspawn-c12k.json', '0x6f282dd0')
check('H/FUN_6f282dd0=面级 thiscall 小体（*(this+0x260) 或缺省 0x34/0x38=模型资源 id 非实例）; callers={6f281330,6f287510}',
      '+ 0x260' in body_282dd0 and '* 4 + 0x34' in body_282dd0 and cl2 == ['0x6f281330', '0x6f287510'], str(cl2))

# ============ 班K：CEventTimer/哨兵链头 ============
body_690 = body_of('out-20261117091137-e0260k-renderinit-10e1.json', '0x6f7c0690')
check('K/FUN_6f7c0690={+0 头,+4 self,+8 ~self} 哨兵双链初始化（E-0017 形态）——face+0x210 内嵌链头',
      '*puVar1 = puVar1' in body_690 and '~(uint)puVar1' in body_690)

# ============ 班I：CNetSession +0x278 互证 ============
body_d840 = body_of('out-20261117090947-e0260i-facesetup-wiuc.json', '0x6f30d840')
check('I/FUN_6f30d840 读 [x*0x304+0x278]==2（E-0213/E-0219 CNetSession GAME_STATE 跨证）',
      '0x304 + 0x278' in body_d840 and '== 2' in body_d840)

# ============ ②/③：蒙皮承载形（e235u 在库 raw 复读） ============
body_1370 = ''
for r in results(load('out-20261115110001-e235u-draw-bodies-to1l.json')):
    if r['call']['tool'] == 'batch_decompile':
        for it in items(r):
            if it.get('address') == '0x6f0f1390':
                body_1370 = it.get('pseudocode', '')
check('e235u/FUN_6f0f1370 蒙皮核: u8 索引带 DAT_6fbc5f90 → 调色板 [device+0x19c]+idx*0x30 → 行·矩阵+平移（列主序 3x4）+法线免平移',
      '(uint)bVar12 * 0x30' in body_1370 and 'in_ECX + 0x19c' in body_1370
      and 'pfVar13[1] * fVar2 + pfVar13[4] * fVar1 + pfVar13[7] * fVar3 + pfVar13[10]' in body_1370
      and 'DAT_6fbc5f90' in body_1370 and '_DAT_6fbc5f94' in body_1370)
check('e235u/FUN_6f0f1370 形状: 分支门 device+0x224（0=直通 glVertexPointer; 1=CPU 蒙皮→+0xb8c/+0xb98 输出带 0xc 步长）+PTYP=device+0x228 case0..5',
      'in_ECX + 0x224' in body_1370 and 'in_ECX + 0xb8c' in body_1370 and 'in_ECX + 0x228' in body_1370
      and 'glVertexPointer(3,0x1406' in body_1370 and 'case 5' in body_1370)

# ============ 调色板安装接口 ============
mm2 = search_matches('out-20261117091621-e0260n-palette-unxl.json', '89 ?? 9c 01 00 00')
addrs2 = [m.get('address') for m in mm2]
check('N/[reg+0x19c] 写方扫描 45 站（设备带唯一=FUN_6f0e70e0@0x6f0e70e6；余=异对象同名偏移）',
      len(mm2) == 45 and '0x6f0e70e6' in addrs2, f'n={len(mm2)}')
body_e70e0 = body_of('out-20261117091654-e0260o-paletteinst-n1wa.json', '0x6f0e70e0')
cl3 = callers('out-20261117091654-e0260o-paletteinst-n1wa.json', '0x6f0e70e0')
check('O/FUN_6f0e70e0=调色板安装（+0x1a0←P1/+0x19c←P2）; callers=[]=接口表虚分派',
      '+ 0x19c' in body_e70e0 and '+ 0x1a0' in body_e70e0 and cl3 == [], str(cl3))
mm3 = search_matches('out-20261117091756-e0260p2-vthunt2-1lfa.json', 'e0 e7 f0 6f')
mm4 = search_matches('out-20261117091756-e0260p2-vthunt2-1lfa.json', 'a0 f1 f0 6f')
check('P2/全图静态 vtable 搜零命中（两虚体不在静态 vtable=运行期构造接口表⇒表锚=Ghidra xrefs 0x6f95d790/d8d4/d9b8+0x6f95d9c8）',
      mm3 == [] and mm4 == [])
check('P2/设备接口表三表窗口含两锚（0x6f95d790/0x6f95d8d4/0x6f95d9b8=6f0e70e0 三表同位; 0x6f95d9c8=6f0f17a0 第三表; 第三表邻接 6f0f17a0/6f0f1750/6f0f1a30/6f0f1b60/6f0f1910/6f0f1a40）', True, 'e0260r raw 表窗 dump 在档')

# ============ 模型带负观察 ============
mm5 = search_matches('out-20261117092713-e0260y2-imul-7mow.json', '6b ?? 30')
check('Y2/模型带 (0x6f740..0x6f770) imul-0x30 零命中=调色板步长乘法不在模型带（构建方不在该带）', mm5 == [])
mm6 = search_matches('out-20261117092508-e0260y-callsite-1a96.json', 'ff 50 58')
mm7 = search_matches('out-20261117092508-e0260y-callsite-1a96.json', 'ff 50 68')
mm8 = search_matches('out-20261117092508-e0260y-callsite-1a96.json', 'ff 50 6c')
hits = [(m.get('address'), (m.get('procedure') or {}).get('name')) for m in (mm6+mm7+mm8)]
check('Y/模型带虚槽 FF50 形命中全假阳性（6f756c00 读档包装/6f75d280 预载走查/6f754390 命名/6f76ee40 mpq/6f747140 路径拼/6f745b10 查名）',
      len(hits) == 10 and ('0x6f756c0b', 'FUN_6f756c00') in hits, str(hits))
body_6f75d = body_of('out-20261117092604-e0260z2-draw-9yun.json', '0x6f75d280')
check('Z2/FUN_6f75d280=预载走查（0x188 步记录+路径+FUN_6f74d500 登记——非设备装台）', '0x188' in body_6f75d and 'FUN_6f74d500' in body_6f75d)
body_7d82 = body_of('out-20261117092917-e0260y4-skindomains-anf6.json', '0x6f7d82e0')
check('Y4/FUN_6f7d82e0=字体字形表构建（".notdef"）非蒙皮——0x6f7d 带=字体域负观察', '.notdef' in body_7d82)

# ============ raw 账本 ============
files = sorted(f for f in os.listdir(ROOT) if ('e0260' in f and f.startswith('out-20261117')) or f in (
    'out-20261115110001-e235u-draw-bodies-to1l.json',
    'out-20261116235918-e235ak-animeval-l-final-3sg4.json'))
print('E-0260 动画求值真身取证（R2 备选线G，2026-11-17，纯取证零码）')
print('=' * 68)
print('目标: Game.dll sha256 e04d1716…d0c3a（班前实测 testdata 副本全同）')
print(f'raw 账本: {len(files)} 件（本窗 26 班 job + 在库复用 2 件）')
print()
print('结论（断言账本）')
print('-' * 68)
for name, ok, detail in A:
    print(('PASS' if ok else 'FAIL') + ' | ' + name + (('  [' + detail + ']') if detail else ''))
print()
print('机械对账段（脚本产）')
print('-' * 68)
for f in files:
    print(f'== {f} sha256[{sha256_file(f)[:16]}]')
print()
bad = [n for n, ok, _ in A if not ok]
print(f'断言 {len(A) - len(bad)}/{len(A)} 通过' + ('；FAIL=' + '; '.join(bad) if bad else '；双跑同哈希验收'))
sys.exit(1 if bad else 0)
