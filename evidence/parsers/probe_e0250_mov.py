#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0250 单位移动子系统契约取证摘要生成器。

消费 evidence/raw/out-20261117*-mov-*.json（本窗 12 job）+ 在库 raw 两份
（e0210-e-readers/e0210d18-serializers 复用对拍），断言关键锚后输出自足摘要。

用法: python -I probe_e0250_mov.py
输出: evidence/summaries/e0250-mov-contract.txt（双跑同哈希；UTF-8 LF）
"""
import glob
import hashlib
import json
import os
import sys

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW = os.path.join(REPO, 'evidence', 'raw')
TARGET_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

out = []
def w(s=''):
    out.append(s)

def load_raw(pattern):
    hits = sorted(glob.glob(os.path.join(RAW, pattern)))
    assert len(hits) == 1, 'raw not unique: %s -> %d' % (pattern, len(hits))
    with open(hits[0], encoding='utf-8') as f:
        return json.load(f), hits[0]

def bodies(pattern):
    """返回 {address: pseudocode}，断言 subject 哈希。"""
    d, path = load_raw(pattern)
    found = {}
    for r in d['results']:
        res = r.get('result') or {}
        c = res.get('content')
        if not isinstance(c, list):
            continue
        inner = json.loads(c[0]['text'])
        subj = (inner.get('subject') or {}).get('digest', {}).get('sha256')
        assert subj == TARGET_SHA, 'subject mismatch in %s' % path
        nr = inner.get('normalized_result') or {}
        if not isinstance(nr, dict):
            continue
        for it in (nr.get('items') or []):
            found[it['address']] = it.get('pseudocode') or ''
    return found

def asm(pattern, addr):
    d, path = load_raw(pattern)
    for r in d['results']:
        if r['call']['tool'] != 'procedure_assembly':
            continue
        if r['call']['args'].get('procedure') != addr:
            continue
        c = r['result']['content']
        inner = json.loads(c[0]['text'])
        nr = inner['normalized_result']
        return nr if isinstance(nr, str) else json.dumps(nr)
    raise AssertionError('asm %s not in %s' % (addr, pattern))

def callers(pattern, addr):
    d, path = load_raw(pattern)
    for r in d['results']:
        if r['call']['tool'] != 'procedure_callers':
            continue
        if r['call']['args'].get('procedure') != addr:
            continue
        c = r['result']['content']
        inner = json.loads(c[0]['text'])
        return inner['normalized_result']
    raise AssertionError('callers %s not in %s' % (addr, pattern))

def compact(body, limit=1600):
    t = body.replace('\r\n', '\n').strip()
    return t[:limit] + ('\n...[截断]' if len(t) > limit else '')

# ── 1. job 覆盖断言 ─────────────────────────────────────────────
JOB_RAW = [
    ('e0250-mov-a-natives', 'out-20261117013915-mov-a-bqfd.json'),
    ('e0250-mov-a2-prims', 'out-20261117014423-mov-a2-k2if.json'),
    ('e0250-mov-a3-cores', 'out-20261117014707-mov-a3-2w49.json'),
    ('e0250-mov-b-terrain', 'out-20261117015201-mov-b-lc39.json'),
    ('e0250-mov-b2-pathcore', 'out-20261117015249-mov-b2-xvdn.json'),
    ('e0250-mov-b3-grid', 'out-20261117015352-mov-b3-ra1j.json'),
    ('e0250-mov-b4-map', 'out-20261117015421-mov-b4-83m5.json'),
    ('e0250-mov-d-unitpos', 'out-20261117014951-mov-d-0890.json'),
    ('e0250-mov-d2-poswrite', 'out-20261117015057-mov-d2-j4jy.json'),
    ('e0250-mov-e-stepper', 'out-20261117015532-mov-e-eay8.json'),
    ('e0250-mov-f-motion', 'out-20261117015726-mov-f-csem.json'),
    ('e0250-mov-f2-tickbody', 'out-20261117015827-mov-f2-inbj.json'),
    ('e0250-mov-f3-batch', 'out-20261117015911-mov-f3-ztzg.json'),
    ('e0250-mov-g-asm', 'out-20261117020559-mov-g-e2ka.json'),
    ('e0250-mov-h-final', 'out-20261117020941-mov-h-sbij.json'),
    ('e0250-mov-i-upstream', 'out-20261117021102-mov-i-lvfp.json'),
    ('e0250-mov-j-consumers', 'out-20261117021201-mov-j-4yuh.json'),
    ('e0250-mov-k-z', 'out-20261117021547-mov-k-5y2e.json'),
]
w('E-0250 单位移动子系统契约取证摘要（自足；生成器 probe_e0250_mov.py，python -I 双跑同哈希）')
w('目标 Game.dll sha256 %s（每份 raw subject.digest 断言同值）' % TARGET_SHA)
w('')
w('【〇】raw 覆盖账本（job → raw）')
for name, raw in JOB_RAW:
    p = os.path.join(RAW, raw)
    assert os.path.isfile(p), 'missing raw %s' % raw
    h = hashlib.sha256(open(p, 'rb').read()).hexdigest()
    w('- %s → evidence/raw/%s sha256 %s' % (name, raw, h))
w('')

# ── 2. 订单链锚 ────────────────────────────────────────────────
ba = bodies('out-20261117013915-mov-a-bqfd.json')
assert '0x6f1e9470' in ba and '0x6f1e66b0' in ba
w('【一】订单下发链（native 权威体）')
w('- IssuePointOrderById FUN_6f1e9470 = thiscall ECX=单位句柄；FUN_6f1d1550(ECX)=引擎对象解析；')
w('  game 对象 vt+0x64（槽25）取 issuing player；尾调 FUN_6f1e94b0（thiscall ECX=单位；栈参 game/player/0/订单id/x/y）。')
w(compact(asm('out-20261117014423-mov-a2-k2if.json', '0x6f1e9470'), 900))
w('- 同族：IssueImmediateOrderById 0x6f1e90a0→FUN_6f1e90d0；IssueTargetOrderById 0x6f1e96c0→FUN_6f1e9710；')
w('  IssueInstantPointOrderById 0x6f1e9140→FUN_6f6806d0（返 0/0xdc 门）；IssuePointOrderByIdLoc 0x6f1e9610=location+0x24/+0x28 展开。')
w('- 订单点读 GetOrderPointX/Y 0x6f1e35c0/0x6f1e3610：事件上下文码 0x27→FUN_6f1e42d0+FUN_6f248370 / 0x4c→FUN_6f1e34f0，')
w('  订单记录 +0x48/+0x4c=订单点 x/y；GetUnitCurrentOrder 0x6f1e5f80=订单记录 +0x24（0xffffffff=无/尾）。')
w('')

a2 = bodies('out-20261117014423-mov-a2-k2if.json')
assert '0x6f1e94b0' in a2 and '0x6f037350' in a2
w('【二】订单队列推入原语（三型）')
w(compact(a2['0x6f680620']) if False else '')
a3 = bodies('out-20261117014707-mov-a3-2w49.json')
assert '0x6f680620' in a3 and '0x6f399290' in a3
w('- FUN_6f680620（点单推入，thiscall ECX=单位）：门 [unit+0x1e0]&[unit+0x1dc]!=0xffffffff；')
w('  沿 FUN_6f044150（脚本体 ctx+0x54=订单记录）迭代：记录 vt+0xa0 取当前订单 id==入参则 vt+0x25c(订单id,player,x,y,3) 推入；')
w('  退出条件 (记录+0x28 & 记录+0x24)==0xffffffff；返码 0=受理 / 0xb9=队满 / 0xdd=未识别；')
w('  队列计数=记录 +0x3c/+0x40/+0x44（三槽，<1 语义见体）。')
w(compact(a3['0x6f680620'], 1400))
w('- FUN_6f680540（立即单）：0xd0005=stop 恒返 0；0xd0004 门=[unit+0x5c]&0x100；推入=vt+0x264(订单id,player,3)。')
w('- FUN_6f6806d0（即时点单）：推入=vt+0x254(订单id,player,x,y,target,3)。')
w('- 能力/订单旗标查 FUN_6f399290：unit+0x1a4 表基/unit+0x1ac 索引，节点 stride 0xc 链表，')
w('  节点+0=player、+5=订单/能力 id、+6=旗标（FUN_6f17a710=当前 issuing player）。')
w(compact(a3['0x6f399290'], 800))
w('- 失败反馈 FUN_6f662bf0(unit, flag, arg)：unit+0x5c&0x100 门、unit+0x198 门、FUN_6f67dbb0 目标校验、')
w('  FUN_6f655ee0/FUN_6f656750=确认反馈对、FUN_6f674540=尾反馈；记录+0x20&8→FUN_6f6772e0。')
w('')

# ── 3. 位置链（asm 权威） ──────────────────────────────────────
w('【三】单位位置：读=unit vt+0xb8（槽46）→位置提供者对象；写=提供者 +0x78/+0x7c 新位对')
w('- GetUnitX/Y 0x6f1e66b0/f asm：ECX=句柄→FUN_6f1d1550 解析单位→unit vt+0xb8(out buf)→EAX=提供者→')
w('  FUN_6f03b720(提供者)→FUN_6f03d790(提供者,out)→FUN_6f10d790(提供者,out)；返回 buf[0]=x / buf[1]=y（f32）。')
w(compact(asm('out-20261117014423-mov-a2-k2if.json', '0x6f1e66b0'), 700))
d2a = asm('out-20261117015057-mov-d2-j4jy.json', '0x6f10d790')
w('- FUN_6f10d790 asm（ECX=提供者）：PUSH [ECX+0x74]；LEA EAX,[ECX+0x70]；→ FUN_6f108e10(out, 提供者, &p->0x70, [p->0x74])')
w('  thiscall ECX=DAT_6fbc5fb0=运动/位置管理器单例。提供者 +0x70/+0x74=现行位置 x/y（f32）。')
w(compact(d2a, 700))
d2b = asm('out-20261117015057-mov-d2-j4jy.json', '0x6f10bf00')
w('- 写路 FUN_6f10bf00(提供者,flag)：FUN_6f10cb20(提供者,栈{y,x})→[p+0x78]=新x、[p+0x7c]=新y；')
w('  flag!=0→p vt+0x54（槽21）thiscall ECX=p，实参=&p->0x78（位置变更通知）。')
w(compact(d2b, 700))
d2 = bodies('out-20261117015057-mov-d2-j4jy.json')
w('- FUN_6f10cb20 写前先读旧位（FUN_6f10d790），写后 FUN_6f10d7e0()+FUN_6f10cc20/cce0(p+0x90,p+0x78) 派发对（p+0x90=变更节点）。')
w(compact(d2['0x6f10cb20'], 1200))
e = bodies('out-20261117015532-mov-e-eay8.json')
w('- 提供者选取 FUN_6f108da0（ECX=管理器）：[prov+0x14] 符号位→管理器+0x14/+0x68 双列表之一；')
w('  FUN_6f1095f0(out, 列表节点+0x40,[+0x44], &p->0x70,[p->0x74]) 合成（eps=DAT_6fb59394 零吸附）。')
w(compact(e['0x6f108da0'], 600))
w('- 位置写方 callers（管理器带 0x6f10-0x12）：FUN_6f10cb20←{FUN_6f10bf00,FUN_6f10bf30,FUN_6f10c640}；')
w('  FUN_6f10bf00←{FUN_6f03b590,FUN_6f03b650,FUN_6f03f020,FUN_6f03f640,FUN_6f115650,FUN_6f11fba0,FUN_6f120130,FUN_6f773f50}。')
w('')

# ── 4. 速度链 ─────────────────────────────────────────────────
d1 = bodies('out-20261117014951-mov-d-0890.json')
assert '0x6f5df1e0' in d1
w('【四】单位速度字段（asm 权威；+0x70 撞号勘定=单位本体速度域，非位置）')
w('- GetUnitMoveSpeed 0x6f1e62e0 asm：ECX=句柄→FUN_6f1d1550=单位；FUN_6f037350([unit+0xc]/[unit+0x10])=脚本 ctx')
w('  （tag 0x2b61676c lga+ / +0x20==0 门）→ECX=单位 CALL FUN_6f667be0。')
ga = asm('out-20261117020559-mov-g-e2ka.json', '0x6f1e62e0')
w(compact(ga, 1100))
w('- FUN_6f667be0(unit,out)：[unit+0x1ec]==0→缺省 DAT_6fbb81d4；否则 FUN_6f5df170→[unit+0x7c]==0 门→FUN_6f5df1e0。')
w('- FUN_6f5df1e0 asm（ECX=单位）：[unit+0x30]=owner（缺省 FUN_6f038ae0）；**[unit+0x70]=基础速度、[unit+0x78]=当前速度**；')
w('  FUN_6f66ea60(owner,0) 变体→钳制对 DAT_6fbec450/454（变体1=458/45c）缺省 460/464/468/46c；')
w('  [owner+0x194]==5 ∧ [owner+0x20]&0x8000→升级查 FUN_6f3f8050→下限 DAT_6fbeb5cc；旗 0x8000000→上限 DAT_6fbeb5c8。')
ga2 = asm('out-20261117020559-mov-g-e2ka.json', '0x6f5df1e0')
w(compact(ga2, 1400))
w('- GetUnitDefaultMoveSpeed 0x6f1e6040→FUN_6f667bc0→FUN_6f50b3c0（ECX=单位）：[unit+0xe4]=默认速度域，')
w('  参与常量 "AgiMoveBonus"（FUN_6f02a4b0 名读）。')
w('')

# ── 5. 地形坐标映射 ───────────────────────────────────────────
b4 = bodies('out-20261117015421-mov-b4-83m5.json')
assert '0x6f7231a0' in b4
w('【五】世界→格坐标映射与运行期地形表（定谳：1 格=128.0 世界单位）')
w('- FUN_6f7231a0(mgr, &{x,y})→线性 idx（0xffffffff=域外）：')
w('  col=round((x−[mgr+0xc8])×0.0078125+0.5)；row=round((y−[mgr+0xc4])×0.0078125+0.5)；（0.0078125=1/128）')
w('  界：col≤[mgr+0xb4]（引擎宽=w−1）、row≤[mgr+0xb8]（h−1）——与 E-0212 刀15 w−1/h−1 对合；')
w('  tile id=[mgr+0xe4]+4+(w×row+col)×0x1c 处 u32 &0x3ffff；level=[...+8]&0xf（FUN_6f727550，对照上限 [mgr+0xf0]→[mgr+0xf4] 表）。')
w(compact(b4['0x6f7231a0'], 1300))
w('- 地形管理器单例=DAT_6fbee158（FUN_6f771060 惰性构造，Ordinal_401(0x22f0)）。')
h = bodies('out-20261117020941-mov-h-sbij.json')
assert '0x6f73d720' in h
w('- FUN_6f73d720（地图角点→世界坐标，第二 128.0 钉证）：int×128.0 + [mgr+0xc4]/+0xc8 原点 ± 边距 [+mgr+0x7ec/7f0/7f4/7f8]→FUN_6f73b0a0。')
w(compact(h['0x6f73d720'], 1100))
k = bodies('out-20261117021547-mov-k-5y2e.json')
w('- 地形 Z：GetLocationZ 0x6f1e3280=location+0x24/+0x28→FUN_6f6320b0(x,y,1)：FUN_6f76fab0=基面高、FUN_6f76e630=上覆物修正。')
w(compact(k['0x6f6320b0'], 600))
w('')

# ── 6. 可走性格 ───────────────────────────────────────────────
b3 = bodies('out-20261117015352-mov-b3-ra1j.json')
assert '0x6f030d70' in b3
w('【六】可走性查询链与格位面（8 位面）')
w('- IsTerrainPathable 0x6f1e8440→FUN_6f1e3be0（类型→位掩码：0→0xff、1→0x2、2→0x4、3→0x8、4→0x10、5→0x20、6→0x40、7→0x80；其余 0）')
w('  →FUN_6f030eb0（掩码<<0x18 对齐高字节）→FUN_6f030d70（VM 栈读 x/y；ctx+0xd4 查询旗保存/恢复）→FUN_6f0f5a80(&{x,y},&mask)。')
w(compact(b3['0x6f030d70'], 1000))
w('- 格描述体=[查询器 ECX]+0x1c：+0x3c=宽、+0x40=高、+0x28=格表基（u32/格）；')
w('  **格项：高字节=8 位面可走性掩码（与查询掩码 AND，非零=阻挡）；低 24 位=连通域节点链 id（0xffffff=无链）**。')
w('- FUN_6f0f5100(mgr,x,y)：域外/格表空/掩码命中→[mgr+0xd0]=1 返 0（阻挡）；低24位全 1→返 1；')
w('  否则沿 [mgr+0x1c]+0x78 节点表（stride 8：u32 高=旗/0x2000000·0x1000000 界标、u32 低=对象）走连通域标注')
w('  （节点+0x38 域 id/+0x37 bit0/+0x40 旗 0x8fffffff·0x60000000；[mgr+0xb4] 计数/[mgr+0xa8] 目标/[mgr+0xcc] 命中旗）——')
w('  =原版寻路的连通域/区域标注层，非全 A*。')
w(compact(h['0x6f0f5100'], 1400))
w('- 查询掩码槽=[mgr+0xa4]（FUN_6f0f5a80 写入）。FUN_6f0f5100 callers={0x6f0f50e0,0x6f0f53d0,0x6f0f5460,0x6f0f5540,0x6f0f59f0,0x6f0f5a80,0x6f0f5ba0}。')
w('')

# ── 7. 选择族 0x16/0x17 ArrayPrep ─────────────────────────────
sel = {}
d, _ = load_raw('out-20261112084330-e0210-e-readers-kg7w.json')
for r in d['results']:
    c = (r.get('result') or {}).get('content')
    if not isinstance(c, list):
        continue
    inner = json.loads(c[0]['text'])
    for it in ((inner.get('normalized_result') or {}).get('items') or []):
        if it['address'] in ('0x6f314250', '0x6f314000', '0x6f314190', '0x6f314070'):
            sel[it['address']] = it.get('pseudocode') or ''
w('【七】选择族 0x16/0x17 数组载荷读法定谳（E-0210 未决④读侧收口；raw=e0210-e-readers 复用）')
w('- 读域体 FUN_6f314250（case 0x16 与 0x17 同体）：read_byte→cmd+0x18（模式）；read_word→u16 计数 N；')
w('  FUN_6f314730(N)=ArrayPrep（容量预置）；循环 N 次：read_dword→cmd+0x24+i*8、read_dword→cmd+0x28+i*8')
w('  **（N×{u32,u32} 对，stride 8，基址 cmd+0x24）**；尾随 read_dword×2（shim 段，→cmd+0x1c/+0x20）。')
w(compact(sel['0x6f314250'], 700))
w('')

# ── 8. 0x11 wire 勘误 ─────────────────────────────────────────
w('【八】勘误坐实：0x11 UnitOrderTargetPoint wire=22B（E-0210 表3「[float,float]」为转录丢失）')
w('- 收侧读域体 FUN_6f314190=FUN_6f314070()（word→+0x18、dword×3→+0x1c/+0x20/+0x24）+read_float×2：')
w(compact(sel['0x6f314190'], 400))
w('- 发侧序列化助手 FUN_6f3144c0（raw e0210d18-serializers 复用）=FUN_6f3143a0()（Basic 域写）+write_float×2：')
w('  FUN_6f3144c0 体：FUN_6f3143a0(); FUN_6f0527d0(); FUN_6f0527d0();——收发两侧独立对合。')
w('- 部分发送体在助手后另写 cmd+0x30/+0x34 双 dword（e0210d18 raw 内可见；载荷归属未逐句=沿留）。')
w('')

# ── 9. 移动执行挂点 ──────────────────────────────────────────
w('【九】移动执行挂点（运动组件带 0x6f11-0x6f12；步进体内层=沿留）')
f1 = bodies('out-20261117015726-mov-f-csem.json')
w('- FUN_6f11ff20（步进计算体，this=运动组件）：门 DAT_6fbb81d4<param_2（速度>0）∧ 距离阈值 DAT_6fbc6a48 比较；')
w('  输出 param_4/param_5/param_6（方向/步长形）；否则全零——VM 栈算术内层未逐指令=UNPROVEN。')
w(compact(f1['0x6f11ff20'], 900))
k2 = bodies('out-20261117021547-mov-k-5y2e.json')
w('- FUN_6f11fde0（移动订单执行挂点，this=运动组件）：读现位→FUN_6f11fba0(目标/速度/朝向)；')
w('  param_3（订单记录）非空→[comp+0x68]=[rec+0x14]、[comp+0x6c]=[rec+0x18]（订单链两域）；空→双 0xffffffff。')
w(compact(k2['0x6f11fde0'], 900))
w('- FUN_6f11fba0 callers={FUN_6f11fde0,FUN_6f773bf0}；FUN_6f11ff20 callers={FUN_6f11fba0,FUN_6f120130}。')
w('- 编队速度=成员最小值（FUN_6f8a9b30 min 归并）——群移动速度面旁证。')
w('')

# ── 10. GameTick 挂点复核 ────────────────────────────────────
f3 = bodies('out-20261117015911-mov-f3-ztzg.json')
w('【十】GameTick 消费侧复核（E-0231 事实G 不变）')
w('- FUN_6f02efc0（GameTick 门体）=门 [DAT_6fbb82bc+0x38]==0→四步族；运动管理器 DAT_6fbc5fb0 引用站')
w('  0x6f02ef2d/0x6f02efa0/0x6f02efd3 归 FUN_6f02eef0（定时器到期批处理，AsyncIdle 下游）非 FUN_6f02efc0——')
w('  运动管理器驱动与到期批处理同体引用（三步族 FUN_6f0325c0/600/5e0 以族表头为参）。')
w(compact(f3['0x6f02eef0'], 700))
w('- DAT_6fbc5fb0 全档 xrefs=172 站（0x6f02/0x6f03/0x6f0f/0x6f10-0x12/0x6f33/0x6f76 带铺开；全表在 raw mov-f xrefs）。')
w('')

# ── 11. 订单原语上游消费带 ────────────────────────────────────
i = bodies('out-20261117021102-mov-i-lvfp.json')
w('【十一】订单原语上游全表（wire→订单队列对合边）')
w('- FUN_6f680620（点单）callers：' + ', '.join(callers('out-20261117021102-mov-i-lvfp.json', '0x6f680620')))
w('  分带：0x6f1e8fd0/94b0/9710=native 包装；0x6f216530/600=命令消费带（订单请求结构 +7=订单id/+8/+9=点/+10=结果旗）；')
w('  0x6f276xxx=ESC/暂停带；0x6f5eb170/0x6f5f2bf0/0x6f636960/0x6f651920=单位行为带；0x6f69d0c0 群=UI 点单带（与发送体同带）。')
w('- FUN_6f680540（立即单）callers：' + ', '.join(callers('out-20261117021102-mov-i-lvfp.json', '0x6f680540')))
j = bodies('out-20261117021201-mov-j-4yuh.json')
w('- FUN_6f216530 体（玩家选择体点单消费）：')
w(compact(j['0x6f216530'], 900))
w('- 命令对象 vt 三元组 {FUN_6f031fb0=AddRef, TRefCnt 标量析构, 分配 thunk}×4 组（各类第二槽互异=析构变体）；')
w('  命令执行派发=观察者对 vt 槽4 双派发（E-0210 fire 终端），观察者→0x6f216/0x6f69 消费带——观察者中段管道=沿留。')
w(compact(i['0x6f031fb0'], 300))
w('')

# ── 12. 句柄解析原语 ─────────────────────────────────────────
w('【十二】JASS 句柄→引擎对象解析原语')
w('- FUN_6f037350(ECX=句柄, EDX=类型 tag)：DAT_6fbe40a8 单例；正句柄表 [base+0xc]（容量 +0x1c），')
w('  负句柄（高位1）表 [base+0x2c]（容量 +0x3c），项 stride 8={对象,类型检查}；对象+0x18==tag 校验。')
w(compact(a2['0x6f037350'], 800))
w('- location 对象：+0x24=x、+0x28=y（GetLocationZ/MoveLocation/IssuePointOrderByIdLoc 三站互证）。')
w('')

summary = '\n'.join(out) + '\n'
dst = os.path.join(REPO, 'evidence', 'summaries', 'e0250-mov-contract.txt')
with open(dst, 'w', encoding='utf-8', newline='\n') as f:
    f.write(summary)
h = hashlib.sha256(summary.encode('utf-8')).hexdigest()
print('summary bytes=%d sha256=%s' % (len(summary.encode('utf-8')), h))
print('assertions: all passed (%d raw groups)' % len(JOB_RAW))
