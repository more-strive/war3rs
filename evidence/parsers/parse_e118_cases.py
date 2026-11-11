#!/usr/bin/env python3
"""E-0118 第二刀：Battle.net 屏板 slot3 case 逐语义表（确定性，UTF-8/LF）。

表提取：e118b raw 三张 slot3 分发体（case→handler）；语义注记：E-0102 注册对
（[15] regs=10/[16] regs=0）+ e118c raw 109 体签名分类（切屏/弹窗/578/命令串）。
输出 evidence/summaries/e0118-case-semantics.txt（双跑同哈希）。
"""
import hashlib, json, glob, os, re

RAW = os.path.join(os.path.dirname(__file__), '..', 'raw')
OUT = os.path.join(os.path.dirname(__file__), '..', 'summaries', 'e0118-case-semantics.txt')
DISPATCH = {'Main': '0x6f2d0db0', 'Chatroom': '0x6f2d0270', 'ChatPanel': '0x6f2cfbc0'}

def load(name):
    p = os.path.join(RAW, name)
    d = json.loads(open(p, encoding='utf-8').read())
    out = {}
    for r in d['results']:
        t = r['result']['content'][0]['text']
        nr = json.loads(t)
        if 'normalized_result' in nr:
            nr = nr['normalized_result']
        for it in nr.get('items', []):
            out[it['address']] = it.get('pseudocode') or ''
    return out

# e118b: 分发体；e118c: handler 体
slot3_raw = [n for n in os.listdir(RAW) if 'e118b-cores' in n][0]
handlers_raw = [n for n in os.listdir(RAW) if 'e118c-handlers' in n][0]
b3 = load(slot3_raw)
bh = load(handlers_raw)

tables = {}
for scr, disp in DISPATCH.items():
    ps = b3[disp]
    cur = None
    tbl = {}
    for line in ps.splitlines():
        mc = re.match(r'\s*case (0x[0-9a-f]+|\d+):', line)
        if mc:
            cur = int(mc.group(1), 0)
            continue
        mf = re.search(r'(FUN_6f[0-9a-f]{6})\(', line)
        if mf and cur is not None and cur not in tbl:
            tbl[cur] = mf.group(1)
    tables[scr] = tbl

anno = {
 ('Main',0):'TOSButton 注册对 0→条款面板装入(FUN_6f2ddbd0 面板族)',
 ('Main',1):'NewAccountButton 1→注册面板族',
 ('Main',2):'直发注册 FUN_6f0bf020=2→realm 回退链(E-0064)',
 ('Main',3):'ChangePasswordButton 3',
 ('Main',4):'ChangeEmailButton 4',
 ('Main',5):'LogonButton 5→弹窗+FUN_6f29e8f0 连接门',
 ('Main',6):'偏好读(FUN_6f023e00/ed0 偏好单例)+设备判定弹窗(E-0064 槽11 族呼应)',
 ('Main',8):'AgreeButton 8→面板族',
 ('Main',9):'DisagreeButton 9→面板族',
 ('Main',11):'弹窗+FUN_6f30fa20(net 注册)',
 ('Main',13):'FUN_6f30d990 net 发送带',
 ('Main',15):'FUN_6f33b500 音乐族(E-0008 音乐邻域)',
 ('Main',16):'OKButton 0x10→连接流程族(FUN_6f2c8540/8880/cf240/d9770)',
 ('Main',17):'CancelButton 0x11→焦点+FUN_6f09dd80',
 ('Main',19):'FUN_6f2c07c0 GlueData 单例+FUN_6f2efac0',
 ('Main',25):'SetScreen 核心 FUN_6f2e6520(E-0008)+framedef 错误串+战役族 FUN_6f209810/214220/215210=切战役屏',
 ('Chatroom',2):'GlueData 单例+FUN_6f2df110/ec950/ee170 net 族',
 ('Chatroom',8):'124 行大体：FUN_6f14d670/14d910/14df10=E-0094 消息宿主族交互',
 ('ChatPanel',16):'"BNET_STATUS_ANONSEARCH_CANCEL" 匿名搜索取消',
 ('ChatPanel',26):'"/w %s %s" 私聊命令+578 查名(103 行)',
 ('ChatPanel',27):'"/f a %s" 好友添加命令',
 ('ChatPanel',31):'"/w %s %s" 私聊(57 行)',
 ('ChatPanel',33):'"CLAN_RANK_%d" 氏族阶(32 行)',
 ('ChatPanel',34):'"BNET_ANON_FIND_TITLE_SCHEDULED" 预约游戏搜索(99 行)+FUN_6f30eda0 通道注册(E-0109 原语消费)',
 ('ChatPanel',35):'"BNET_STATUS_ANONSEARCH_FOUND"(67 行)',
 ('ChatPanel',36):'"BNET_STATUS_ANONSEARCH_JOINWAIT"(50 行)',
 ('ChatPanel',20):'FUN_6f0573d0+FUN_6f0909c0(E-0059 工厂链)+FDF 帧创建族=动态 UI 装入',
 ('ChatPanel',22):'同上动态装入族',
 ('ChatPanel',24):'同上动态装入族',
 ('ChatPanel',32):'FUN_6f30eda0 通道注册(E-0109 原语消费实证)',
}
L = ['E-0118 Battle.net 屏板 slot3 case 逐语义表（parse_e118_cases.py v1，签名分类+注册对交叉）',
     'raw: %s / %s' % (slot3_raw, handlers_raw),
     'raw sha256: %s / %s' % (
         hashlib.sha256(open(os.path.join(RAW, slot3_raw),'rb').read()).hexdigest(),
         hashlib.sha256(open(os.path.join(RAW, handlers_raw),'rb').read()).hexdigest()),
     'Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a',
     '分发体: Main 0x6f2d0db0(%d case)/Chatroom 0x6f2d0270(%d)/ChatPanel 0x6f2cfbc0(%d)；下行注册对源=E-0102 表([15] regs=10/[16] regs=0)' % (
         len(tables['Main']), len(tables['Chatroom']), len(tables['ChatPanel'])),
     '签名图例: 切屏=调 FUN_6f2e6520；弹窗=调 FUN_6f090b00；578=Ordinal_578 查名',
     '']
for scr in ('Main', 'Chatroom', 'ChatPanel'):
    L.append('== %s ==' % scr)
    for case in sorted(tables[scr]):
        fn = tables[scr][case]
        ps = bh.get(fn, '')
        sig = []
        if 'FUN_6f2e6520' in ps: sig.append('切屏')
        if 'FUN_6f090b00' in ps: sig.append('弹窗')
        if 'Ordinal_578' in ps: sig.append('578')
        strs = re.findall(r'"([^"]{6,60})"', ps)
        calls = sorted(set(re.findall(r'(FUN_6f[0-9a-f]{6})\(', ps)))
        calls = [c for c in calls if c != fn][:8]
        a = anno.get((scr, case), '')
        L.append('  case %-3x %-12s %3d行 [%s] %s' % (case, fn, len(ps.splitlines()), '|'.join(sig) or '-', ('注:' + a) if a else ''))
        if strs:
            L.append('        串: %s' % ' | '.join(strs[:3]))
        if calls:
            L.append('        调: %s' % ' '.join(calls))
open(OUT, 'w', encoding='utf-8', newline='\n').write('\n'.join(L) + '\n')
print('WROTE %s (%d lines)' % (OUT, len(L)))
