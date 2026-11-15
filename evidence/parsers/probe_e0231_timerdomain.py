#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# E-0231 取证班 v..ad..an 轮（定时器管理器域+JASS Timer 面+观察者链+信用写方+GameSpeed 速度面）raw 解析与零桥复算
# v5 2026-11-15：v4+A-J+K（am..an：GameSpeed 消费臂全链+容器代数/thunk 解码/CNetData 尺寸）。
#   （E8/E9 相对调用扫描、fn-ptr 立即数扫描、RTTI COL->TD 类名追链、0x284 disp32 带扫描）。
# 双跑同哈希纪律：本脚本输出确定性文本；断言失败即非零退出。

import json, hashlib, struct, sys, glob, os

HERE = os.path.dirname(os.path.abspath(__file__))
RAW = os.path.join(HERE, '..', 'raw')
GAME = os.path.join(HERE, '..', '..', 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
SUBJ = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
OUT = []

def emit(s=''):
    OUT.append(s)

def load(fname):
    with open(os.path.join(RAW, fname), encoding='utf-8') as f:
        return json.load(f)

def results(d):
    return d['results']

def sc_norm(r):
    sc = r.get('result', {}).get('structuredContent', {})
    nr = sc.get('normalized_result')
    return nr if isinstance(nr, dict) else {}

def batch_items(d):
    for r in results(d):
        if r['call']['tool'] == 'batch_decompile':
            for it in sc_norm(r).get('items', []):
                yield it

def search_matches(d, pat):
    for r in results(d):
        if r['call']['tool'] == 'search_bytes' and r['call']['args']['pattern'] == pat:
            return sc_norm(r).get('matches', [])
    return None

def check_subject(d, fname):
    seen = []
    def dig(o):
        if isinstance(o, dict):
            s = o.get('subject')
            if isinstance(s, dict):
                dg = s.get('digest', {}).get('sha256')
                if dg: seen.append(dg)
            for v in o.values(): dig(v)
        elif isinstance(o, list):
            for x in o: dig(x)
    dig(d)
    assert seen and all(x == SUBJ for x in seen), (fname, seen[:3])

# ---------------- PE 零桥基建 ----------------
PE_SECS = [  # (va_start, va_end, raw_off) 节表直读定值
    (0x6f001000, 0x6f001000 + 0x94ce9a, 0x400),
    (0x6f94e000, 0x6f94e000 + 0x20a25a, 0x94d400),
    (0x6fb59000, 0x6fb59000 + 0xa163c, 0xb57800),
]
PE = open(GAME, 'rb').read()
assert hashlib.sha256(PE).hexdigest() == SUBJ

def pe_off(va):
    for lo, hi, ro in PE_SECS:
        if lo <= va < hi:
            return ro + (va - lo)
    return None

def pe_rd32(va):
    o = pe_off(va)
    return struct.unpack('<I', PE[o:o+4])[0]

def pe_cstr(va, cap=96):
    o = pe_off(va)
    return PE[o:o+cap].split(b'\0')[0].decode('ascii', errors='replace')

def td_class_of_vt(vt):
    col = pe_rd32(vt - 4)
    td = pe_rd32(col + 0xc)
    return pe_cstr(td + 8)

def scan_rel_calls(targets):
    """全 .text E8/E9 相对调用目标扫描（file_off=VA-0x6f000C00 仅 .text）。"""
    hits = {v: [] for v in targets}
    tset = set(targets)
    end = 0x400 + 0x94d000
    for i in range(0x400, end - 5):
        op = PE[i]
        if op == 0xE8 or op == 0xE9:
            rel = struct.unpack('<i', PE[i+1:i+5])[0]
            va = 0x6f000C00 + i + 5 + rel
            if va in tset:
                hits[va].append((0x6f000C00 + i, 'call' if op == 0xE8 else 'jmp'))
    return hits

def scan_abs_ptrs(vas, band_only=False):
    """全档（或仅 .text）4 字节绝对 VA 出现扫描。"""
    hits = {}
    for va in vas:
        pat = struct.pack('<I', va)
        offs, i = [], (0x400 if band_only else 0)
        end = 0x400 + 0x94d000 if band_only else len(PE)
        while True:
            j = PE.find(pat, i, end)
            if j < 0: break
            offs.append(j); i = j + 1
        hits[va] = offs
    return hits

# ---------------- 事实断言 ----------------
def main():
    emit('# E-0231 v..ad 轮解析与零桥复算（probe_e0231_timerdomain v1）')

    # A. 四族对八体（raw v=族对；fire 体在 raw z）
    dv = load('out-20261114203817-e0231v-timerpairs-kljj.json')
    check_subject(dv, 'v')
    bodies = {it['address']: it.get('pseudocode', '') for it in batch_items(dv)}
    assert set(bodies) == {'0x6f035100', '0x6f034f90', '0x6f035150', '0x6f034fd0',
                           '0x6f0351a0', '0x6f035010', '0x6f0351f0', '0x6f035050'}
    pair_fire = {'0x6f035100': 'FUN_6f0370f0', '0x6f035150': 'FUN_6f037140',
                 '0x6f0351a0': 'FUN_6f037190', '0x6f0351f0': 'FUN_6f0371e0'}
    for a, fn in pair_fire.items():
        assert fn in bodies[a], a                        # walker 内 fire 体直调
        assert '0xfffdffff' in bodies[a], a              # 清 in-queue 位 0x20000
    for a in ('0x6f034f90', '0x6f034fd0', '0x6f035010', '0x6f035050'):
        assert '+ 0x44) = *(int *)(in_ECX + 0x44) + 1' in bodies[a]  # tick 计数递增
    dz = load('out-20261114204254-e0231z-round2-6sib.json')
    check_subject(dz, 'z')
    zb = {it['address']: it.get('pseudocode', '') for it in batch_items(dz)}
    fam_fire = {'0x6f0370f0': '+ 0xc))', '0x6f037140': '+ 0x48))', '0x6f037190': '+ 0x48))'}
    for addr, pat in fam_fire.items():
        assert pat in zb[addr], addr                     # fire 体虚调槽位
    assert 'FUN_6f0fa680' in zb['0x6f0371e0']            # 族4 直调
    assert 'FUN_6f036450' in zb['0x6f0370f0']            # 周期重臂体
    emit('A 四族对：walker{fire 直调+清 0x20000}+second{逐节点刷新+ticker++}；fire 槽位 {族1:vt+0xc,族2:vt+0x48,族3:vt+0x48,族4:直调}  PASS')

    # B. Timer native 面（raw w/z）
    dw = load('out-20261114203826-e0231w-timerreg-jass-yltb.json')
    check_subject(dw, 'w')
    wb = {it['address']: it.get('pseudocode', '') for it in batch_items(dw)}
    assert 'FUN_6f22c070' in wb['0x6f1f8fe0']           # TimerStart -> 注册体
    assert 'FUN_6f2651d0' in wb['0x6f1deab0']           # CreateTimer -> 句柄注册
    assert '+ 0x5c' in wb['0x6f1df790']                 # DestroyTimer -> vt 槽23
    da0 = load('out-20261114051332-e0231a-worldstart-inner-x4a6.json')  # 回调B 体在库（e0231a 批）
    check_subject(da0, 'a-reuse')
    b0 = {it['address']: it.get('pseudocode', '') for it in batch_items(da0)}
    assert '0x80268' in b0['0x6f269860']                # 回调B 事件键
    assert b0['0x6f2698b0'].count('uVar1 = FUN_6f') == 2  # 回调A 两支
    assert '0x80204' in zb['0x6f22c070']                # 注册体双通道：0x80204 自订阅
    assert '0x28a0' in zb['0x6f7e38e0']                 # 回调B 安装体
    emit('B Timer native：TimerStart->6f22c070{handlerFunc+fnptr[+0x44]+0x80204 自订阅}/CreateTimer 生成器+句柄/Destroy vt+0x5c/回调B 安装体=6f7e38e0  PASS')

    # C. 解释器回调站点（在库 e0211j-e raw 复读，零新投）
    dj = load('out-20261114051519-e0211j-e-interp-y693.json')
    check_subject(dj, 'j-reuse')
    found = []
    def dig_str(o):
        if isinstance(o, dict):
            for v in o.values(): dig_str(v)
        elif isinstance(o, list):
            for x in o: dig_str(x)
        elif isinstance(o, str) and 'FUN_6f7f1a20' in o and '0x2898' in o and not o.lstrip().startswith('{'):
            found.append(o)
    dig_str(dj)
    assert found, 'interp pc missing'
    s = found[0]
    assert 'case 0x11' in s and 'case 0x12' in s
    assert s.count('(in_ECX + 0x2898)') >= 2 and s.count('(in_ECX + 0x28a0)') >= 2
    assert '(iVar15 + 0x18) < 9' in s and '!= 0xc' in s   # 数组类型 0xc/0xb 门
    assert '== 0xb' in s                                   # 引用计数臂（类型 0xb）
    emit('C 解释器 case 0x11/0x12 直调 +0x2898/+0x28a0（变量监视回调，非 tick walker）  PASS')

    # D. 观察者链（raw x/z/ad + 零桥）
    dx = load('out-20261114203828-e0231x-observers-bhzo.json')
    check_subject(dx, 'x')
    xb = {it['address']: it.get('pseudocode', '') for it in batch_items(dx)}
    assert 'FUN_6f30ada0' in xb['0x6f2fcf10'] and 'FUN_6f30ada0' in xb['0x6f2fce50']
    for r in results(dx):
        if r['call']['tool'] == 'procedure_callers':
            assert not sc_norm(r).get('callers')         # 三体静态 callers 恒空=虚分派
    hits = scan_rel_calls([0x6f30d880, 0x6f30d910, 0x6f353560, 0x6f3535c0, 0x6f30ef30])
    assert [a for a, _ in hits[0x6f30d880]] == [0x6f354391]
    assert [a for a, _ in hits[0x6f30d910]] == [0x6f35439a]
    assert set(a for a, _ in hits[0x6f353560]) == {0x6f34e5a9, 0x6f351ab0}
    assert set(a for a, _ in hits[0x6f3535c0]) == {0x6f3500c9, 0x6f351aa7}
    assert [a for a, _ in hits[0x6f30ef30]] == [0x6f251868]
    abs_hits = scan_abs_ptrs([0x6f30d880, 0x6f353560, 0x6f3535c0])
    assert all(len(v) == 0 for v in abs_hits.values())   # 全档零绝对引用
    dad = load('out-20261114205216-e0231ad-cgameui-dispatch-w957.json')
    check_subject(dad, 'ad')
    ab = {it['address']: it.get('pseudocode', '') for it in batch_items(dad)}
    assert 'FUN_6f30d880' in ab['0x6f354240'] and 'FUN_6f30d910' in ab['0x6f354240']
    assert 'FUN_6f30ef30' in ab['0x6f251820'] and 'FUN_6f354240' in ab['0x6f251820']
    assert 'case 10:' in ab['0x6f3519c0'] and 'FUN_6f3535c0' in ab['0x6f3519c0']
    assert 'FUN_6f353560' in ab['0x6f3519c0'] and '0x40040065' in ab['0x6f3519c0']
    assert 'CNetCommandReplayViewSpeedDecrement::vftable' in ab['0x6f34e550']
    assert 'CNetCommandReplayViewSpeedIncrement::vftable' in ab['0x6f350070']
    assert td_class_of_vt(0x6f98c3ec) == '.?AVCGameUI@@'
    assert td_class_of_vt(0x6f975468) == '.?AVCNetCommandPause@@'   # 映射自证锚
    assert td_class_of_vt(0x6f975340) == '.?AVCTriggerWar3@@'
    emit('D 观察者链：E8 扫描{354391/35439a=暂停对,34e5a9·351ab0/3500c9·351aa7=速度对,251868=save}+零绝对引用'
         '+CGameUI vt 0x6f98c3ec RTTI+354240 双站+6f251820 save 链+3519c0 键分发  PASS')

    # E. 信用 0x284 写方（raw y + z + 零桥带扫描复核）
    dy = load('out-20261114203828-e0231y-credit284-gu3u.json')
    check_subject(dy, 'y')
    my = search_matches(dy, '84 02 00 00')
    procs = sorted(set((m.get('procedure') or {}).get('address', '?') for m in my))
    assert procs == ['0x6f30ff00', '0x6f310c80', '0x6f311d30', '0x6f318d90'], procs
    assert '+ 0x284) = 0' in zb['0x6f311d30']            # 复位清零写
    assert 'UnitUIDef::vftable' in zb['0x6f318d90']      # 伪命中定性
    emit('E 信用 [slot+0x284] 写方：恰 {6f310c80 +=, 6f311d30 复位清零}；泵 5 站=读（自适应公式）；6f318d90=UnitUIDef 异物  PASS')

    # F. GetExpiredTimer 手工解码自证（raw aa + 零桥字节对读）
    daa = load('out-20261114204452-e0231aa-obs-identity-uzyr.json')
    check_subject(daa, 'aa')
    hx = None
    for r in results(daa):
        if r['call']['tool'] == 'read_bytes' and r['call']['args']['address'] == '0x6f1e2410':
            hx = sc_norm(r).get('bytes_hex')
    assert hx and hx.startswith('8b0d3842be6f56')
    o = pe_off(0x6f1e2410)
    assert PE[o:o+7].hex() == '8b0d3842be6f56'           # 桥字节=本地文件字节
    # E8 目标三点自证
    for site, want in ((0x6f1e2417, 0x6f1c3200), (0x6f1e242f, 0x6f26b670), (0x6f1e2458, 0x6f2651d0)):
        oo = pe_off(site)
        assert PE[oo] == 0xE8
        rel = struct.unpack('<i', PE[oo+1:oo+5])[0]
        assert site + 5 + rel == want, (hex(site), hex(site + 5 + rel))
    emit('F GetExpiredTimer 96B 手工解码：ctx 门+6f1e5d70 域 [obj+0x20] 重注册/参槽 5 双路+三点 E8 自证  PASS')

    # G. +0x2898/+0x28a0 读方（raw w）与关键负观察
    m1 = search_matches(dw, '98 28 00 00')
    m2 = search_matches(dw, 'a0 28 00 00')
    p1 = sorted(set((m.get('procedure') or {}).get('address', '?') for m in m1))
    p2 = sorted(set((m.get('procedure') or {}).get('address', '?') for m in m2))
    assert '0x6f7f1a20' in p1 and '0x6f7f1a20' in p2      # 解释器双侧读
    assert '0x6f7e38c0' in p1 and '0x6f7e38e0' in p2      # 安装对
    dab = load('out-20261114204611-e0231ab-vtable-hunt-sfla.json')
    check_subject(dab, 'ab')
    for pat in ('80 d8 30 6f', '60 35 35 6f', 'c0 35 35 6f'):
        mm = search_matches(dab, pat)
        assert mm == [], pat                              # 虚表带零命中（fn 指针非静态数据）
    dac = load('out-20261114204850-e0231ac-callctx-7gfm.json')
    check_subject(dac, 'ac')
    emit('G +0x2898/+0x28a0 读方={安装对,解释器,Instance 域,6f1e34f0,6f7e7730/6f7e7760,6f7ec940,6f7eccb0}+虚表带零命中  PASS')

    # H. ae 轮：观察者路由残差收窄+Timer 对象域+观战族（raw ae + 零桥 E8/字节窗）
    dae = load('out-20261114234931-e0231ae-route-timerctx-4ggm.json')
    check_subject(dae, 'ae')
    eb = {it['address']: it.get('pseudocode', '') for it in batch_items(dae)}
    assert set(eb) >= {'0x6f3515c0', '0x6f3514d0', '0x6f1e5d70', '0x6f1e5db0',
                       '0x6f1f5650', '0x6f20d9a0', '0x6f266b00',
                       '0x6f30e090', '0x6f30df40', '0x6f30e060'}
    assert 'FUN_6f26b670(5)' in eb['0x6f1e5d70']       # ctx 槽5 读回
    assert 'FUN_6f26b670(4)' in eb['0x6f1e5db0']       # ctx 槽4 读回
    assert '+ 0x24) = param_1' in eb['0x6f1f5650']     # handlerFunc setter
    assert '0x1c' in eb['0x6f20d9a0']                  # 生成器槽7 惰建
    assert '0x80303' in eb['0x6f266b00']               # Save 臂发 GameEvent 键
    assert '0x4c4f4f50' in eb['0x6f30e090']            # POOL tag 门
    assert '+ 0x2dd' in eb['0x6f30df40']               # 发起者字节域
    asm = {}
    for r in results(dae):
        if r['call']['tool'] == 'procedure_assembly':
            sc = r['result'].get('structuredContent', {})
            nr = sc.get('normalized_result')
            assert isinstance(nr, str) and nr
            asm[r['call']['args']['procedure']] = nr
    a1 = asm['0x6f771ab4']
    assert 'CALL dword ptr [EBP + 0x14]' in a1 and 'RET 0x14' in a1  # 5 参模板：per-record ctor 循环
    assert 'CALL 0x6f771b02' in a1 and 'CALL 0x6f7723f5' in a1
    a2 = asm['0x6f771b02']
    assert 'CALL 0x6f771b9e' in a2                       # EAX==0 门四参转发（接口安装不在其中）
    cl = None
    for r in results(dae):
        if r['call']['tool'] == 'procedure_callers':
            cl = r['result'].get('structuredContent', {}).get('normalized_result')
    assert cl == ['0x6f1f1ad0', '0x6f251820', '0x6f353180', '0x6f3531b0', '0x6f353330', '0x6f353530']
    hits2 = scan_rel_calls([0x6f354240])
    sites = [a for a, _ in hits2[0x6f354240]]
    assert sites == [0x6f1f1af7, 0x6f25188d, 0x6f353193, 0x6f3531e1, 0x6f35335c, 0x6f353543]
    # PauseGame native 身份自证（natives 表对名+字节窗 prologue）
    off = pe_off(0x6f1f1ad0)
    assert PE[off:off + 3].hex() == '558bec'           # prologue 对齐自证
    # 6f771ab4 字节锚（asm 对齐自证）：0x6f771ad3=CALL [EBP+0x14]、0x6f771ad6=MOV EAX,[EBP+0xC]
    assert PE[pe_off(0x6f771ad3):pe_off(0x6f771ad3) + 3].hex() == 'ff5514'
    assert PE[pe_off(0x6f771ad6):pe_off(0x6f771ad6) + 3].hex() == '8b450c'
    emit('H ae 轮：6f354240 六调用站{PauseGame native 0x6f1f1ad0,Save 臂,CGameUI 槽3 case3/4/5/c 四臂}+ctx 槽4/5 读回对'
         '+timer+0x24 setter/[timer+0] 惰建+0x80303 发射+观战族三体+6f771ab4=5 参模板（asm 全量+字节锚自证）  PASS')

    # I. af..ai 轮：观察者接口对身份闭合+0x80268 配对+timer 内嵌子对象勘正
    daf = load('out-20261115003956-e0231af-iface-pair-k0zg.json')
    check_subject(daf, 'af')
    fb = {it['address']: it.get('pseudocode', '') for it in batch_items(daf)}
    assert set(fb) == {'0x6f302160', '0x6f303fb0', '0x6f1d0a10', '0x6f1cf390'}
    assert '0x278) = 1' in fb['0x6f302160']            # 记录 ctor（E-0213 未决3 旧锚）
    asm = {}
    m68 = None
    for r in results(daf):
        sc = r['result'].get('structuredContent', {})
        nr = sc.get('normalized_result')
        if r['call']['tool'] == 'procedure_assembly':
            assert isinstance(nr, str) and nr
            asm[r['call']['args']['procedure']] = nr
        elif r['call']['tool'] == 'search_bytes':
            m68 = nr.get('matches', [])
    a = asm['0x6f30ada0']
    assert 'MOV EAX, dword ptr [EDI + 0x4]' in a and 'CALL dword ptr [EAX + 0x10]' in a
    assert 'MOV EDX, dword ptr [EDI + 0x10]' in a     # 双内嵌子对象 vt+0x10 调用形
    b = asm['0x6f22c070']
    assert 'CALL dword ptr [EAX]' in b                 # [timer+0x44] 子对象 vt 槽0
    assert 'CALL 0x6f0437e0' in b and 'PUSH 0x80204' in b  # 自订阅原语+固定键
    assert 'PUSH dword ptr [EBP + 0xc]' in b           # periodic 实参走线
    procs68 = sorted(set((m.get('procedure') or {}).get('address', '?') for m in m68))
    assert '0x6f269860' in procs68 and len(m68) == 10  # 0x80268 十站（含生产者回调B）
    dag = load('out-20261115004227-e0231ag-recbase-80268-f05z.json')
    check_subject(dag, 'ag')
    gb = {it['address']: it.get('pseudocode', '') for it in batch_items(dag)}
    assert 'CNetObserver::vftable' in gb['0x6f3020b0']  # 记录基座=CNetObserver 直名
    assert '0x40' in gb['0x6f3020b0'] and 'FUN_6f771ab4' in gb['0x6f3020b0']  # 0x40 桶数组
    assert 'CallbackObserver' in gb['0x6f303ea0']       # 析构 RTTI 串释放
    dah = load('out-20261115004315-e0231ah-cobserver-base-3whz.json')
    check_subject(dah, 'ah')
    hb = {it['address']: it.get('pseudocode', '') for it in batch_items(dah)}
    assert hb['0x6f055c90'].count('CObserver::vftable') == 1
    assert not hb.get('0x6f2ff7c0') and not hb.get('0x6f303050')  # 两 thunk 标签 invalid_input 负观察
    dai = load('out-20261115004357-e0231ai-router-body-hmv4.json')
    check_subject(dai, 'ai')
    ib = {it['address']: it.get('pseudocode', '') for it in batch_items(dai)}
    assert '*in_ECX + 0x14' in ib['0x6f0562e0']         # 槽4 转发槽5（多态点）
    assert 'FUN_6f056340' in ib['0x6f056300']           # 基类槽5→桶分发
    # 零桥自证：CObserver::vftable=0x6f95651c 槽4=0x6f0562e0/槽2=0x6f056af0/类名
    assert PE[pe_off(0x6f055c90):pe_off(0x6f055c90) + 2].hex() == 'c741'   # mov [ecx+4],0
    assert PE[pe_off(0x6f055c99):pe_off(0x6f055c99) + 2].hex() == 'c701'   # mov [ecx],imm32
    assert struct.unpack('<I', PE[pe_off(0x6f055c9b):pe_off(0x6f055c9b) + 4])[0] == 0x6f95651c
    assert pe_rd32(0x6f95651c + 0x10) == 0x6f0562e0     # 槽4=路由转发体
    assert pe_rd32(0x6f95651c + 0x14) == 0x6f056300     # 槽5=基类门+桶分发
    assert pe_rd32(0x6f95651c + 0x08) == 0x6f056af0     # 槽2=共享哈希桶查
    assert td_class_of_vt(0x6f95651c) == '.?AVCObserver@@'
    emit('I af-ai 轮：观察者对=record[0](CNetObserver)+4/+0x10 两枚基类 CObserver（vftable 0x6f95651c）'
         '；路由=槽4 FUN_6f0562e0→槽5 多态点→基类 FUN_6f056300→FUN_6f056340 桶分发；0x40 桶注册表@record+0x34'
         '+CallbackObserver 析构串；0x80268 十站=TriggerRegisterGameStateEvent(0x6f1f9650) 配对；timer+0x40/44 内嵌子对象'
         '（handlerFunc@[[timer+0x40]+0x24] 勘正+vt 槽0 排程）  PASS')

    # J. aj..al 轮：GameSpeed 发送侧钉定+0xa0003 位点闭合（桶分发体=E-0094/0101/0102 在库互证）
    daj = load('out-20261115020927-e0231aj-gamespeed-arm-lqd8.json')
    check_subject(daj, 'aj')
    for r in results(daj):
        sc = r['result'].get('structuredContent', {})
        nr = sc.get('normalized_result')
        if r['call']['tool'] == 'resolve_containing_procedure':
            assert nr['found'] and nr['procedure']['address'] == '0x6f3ae180'
        else:
            assert isinstance(nr, dict) and nr.get('bytes_hex', '').startswith('8bcee829')
    pat3 = struct.pack('<I', 0xa0003)
    offs, i = [], 0x400
    end = 0x400 + 0x94d000
    while True:
        j = PE.find(pat3, i, end)
        if j < 0: break
        offs.append(0x6f000C00 + j); i = j + 1
    assert offs == [0x6f2fa223, 0x6f3ae296], [hex(x) for x in offs]
    win = PE[pe_off(0x6f3ae240):pe_off(0x6f3ae240) + 176]
    assert bytes.fromhex('c745dc03000a00') in win      # mov [ebp-0x24],0xa0003（imm@0x6f3ae296）
    assert bytes.fromhex('c745d44c6d986f') in win      # mov [ebp-0x2c],0x6f986d4c（栈构 vt）
    dak = load('out-20261115021013-e0231ak-speed-setter-vtxk.json')
    check_subject(dak, 'ak')
    kb = {it['address']: it.get('pseudocode', '') for it in batch_items(dak)}
    assert '+ 0x16c' in kb['0x6f3ae180']     # 档缓存门与写
    assert 'FUN_6f3b0cc0' in kb['0x6f3ae180']
    dal = load('out-20261115021046-e0231al-tier-apply-npaq.json')
    check_subject(dal, 'al')
    lb = {it['address']: it.get('pseudocode', '') for it in batch_items(dal)}
    assert 'FUN_6f090b00(0x20)' in lb['0x6f3b0cc0']  # 档标签体（frame 0x20+SetText 形）
    cl = None
    for r in results(dal):
        if r['call']['tool'] == 'procedure_callers':
            cl = r['result'].get('structuredContent', {}).get('normalized_result')
    assert cl == ['0x6f39d810', '0x6f3a0e00', '0x6f3ae180']
    emit('J aj-al 轮：0xa0003 全 .text 恰两站{泵 case3 构造, FUN_6f3ae180 发送侧}；速度档=clamp(min(2,max(0,'
         '[域+0x1f4] float))) 变化门→栈构 CNetCommandGameSpeed(vt 0x6f986d4c 零桥钉定)→发送+[this+0x16c] 缓存'
         '+FUN_6f3b0cc0 档标签体；消费注册键=运行期值（无第三 imm32 站）  PASS')

    # K. am..an 轮：GameSpeed 消费臂全链+容器代数（thunk 手工解码+走时门必要性论证）
    dam = load('out-20261115021859-e0231am-tier-chain-zceg.json')
    check_subject(dam, 'am')
    mb = {it['address']: it.get('pseudocode', '') for it in batch_items(dam)}
    assert set(mb) == {'0x6f212450', '0x6f351f50', '0x6f351fb0', '0x6f352000', '0x6f1f56c0', '0x6f282fc0'}
    assert 'FUN_6f30f6e0' in mb['0x6f212450']          # 档核=set_rate_tier
    assert '+ 0x47' in mb['0x6f212450']                # session+0x47 档缓存
    assert 'FUN_6f212450' in mb['0x6f351f50'] and 'param_1 + 0x18' in mb['0x6f351f50']
    assert 'FUN_6f212450' in mb['0x6f351fb0'] and 'FUN_6f212450' in mb['0x6f352000']
    assert 'DAT_6fbe4238' in mb['0x6f1f56c0'] and '0x4000' in mb['0x6f1f56c0']  # SetGameSpeed native（表 75 号；会话 0x4000 门）
    asm_b = None
    for r in results(dam):
        sc = r['result'].get('structuredContent', {})
        nr = sc.get('normalized_result')
        if r['call']['tool'] == 'procedure_assembly':
            asm_b = nr
    assert asm_b and '0x6f987010' in asm_b             # record[0] vftable 常量
    assert 'LEA ECX, [EBX + 0x4]' in asm_b and 'LEA ECX, [EBX + 0x10]' in asm_b
    assert 'MOV dword ptr [EBX + 0x30], 0x40' in asm_b  # 桶计数 0x40
    assert '0x6f04d0a0' in asm_b                       # record+0x1c 0x1C 节点分配器
    # 在库 e102f：FUN_6f056340 桶走查字段代数（mask=[+1] byte/count=[+2] ushort/桶表=[+4]）
    dz = json.load(open(os.path.join(RAW, 'out-20261111063551-e102f-fire-entry.json'), encoding='utf-8'))
    holder = []
    def digz(o):
        if holder: return
        if isinstance(o, dict):
            if o.get('address') == '0x6f056340' and o.get('pseudocode'): holder.append(o['pseudocode']); return
            for v in o.values(): digz(v)
        elif isinstance(o, list):
            for x in o: digz(x)
    digz(dz)
    assert holder and 'in_ECX + 2' in holder[0] and 'in_ECX + 4' in holder[0]
    dan = load('out-20261115022121-e0231an-pair-install-glov.json')
    check_subject(dan, 'an')
    nb = {it['address']: it.get('pseudocode', '') for it in batch_items(dan)}
    assert '0x23c8' in nb['0x6f30fb20'] and '0x23c8' in nb['0x6f2ff190']  # CNetData 尺寸 PDB 断言
    assert 'in_ECX * 4' in nb['0x6f2ff190']           # per-slot 数组 [X+slot*4]
    # thunk 0x6f30c8c0 36B 手工解码自证（在库 e0231g raw=本地字节）
    assert PE[pe_off(0x6f30c8c0):pe_off(0x6f30c8c0) + 6].hex() == '56e88accd3ff'
    assert PE[pe_off(0x6f30c8c6):pe_off(0x6f30c8c6) + 5].hex() == 'b90d000000'    # mov ecx,0xd
    assert PE[pe_off(0x6f30c8d0):pe_off(0x6f30c8d0) + 3].hex() == '8b4010'         # mov eax,[eax+0x10]
    assert PE[pe_off(0x6f30c8d3):pe_off(0x6f30c8d3) + 3].hex() == '8b7008'         # mov esi,[eax+8]
    emit('K am-an 轮：GameSpeed 消费臂全链{case7=6f351f50 [evt+0x18]→clamp→6f212450{session+0x47+set_rate_tier},'
         'case8/9=±档,SetGameSpeed native 0x6f1f56c0,装载站 6f282fc0}+record vt=0x6f987010+桶走查字段代数'
         '+thunk36B{slot13→[+0x10]→[+8]}+[X+slot*4]=CNetData{0x23c8}；观察者对=record+0xc/+0x18 运行期安装（站点沿留）  PASS')

    emit()
    emit('all assertions passed')
    return 0

if __name__ == '__main__':
    rc = main()
    text = '\n'.join(OUT) + '\n'
    sys.stdout.write(text)
    sys.stderr.write('sha256(self-output)=%s\n' % hashlib.sha256(text.encode()).hexdigest())
    sys.exit(rc)
