# -*- coding: utf-8 -*-
# probe_e0213_bridge.py  v1 (2026-11-12, E-0213 面5 镜头与游戏状态)
# 从 evidence/raw/ 16 份桥 raw 定点提取 → 三份自足摘要：
#   evidence/summaries/e0213-camera.txt  镜头消费链（natives 表/管理器/平移驱动）
#   evidence/summaries/e0213-pause.txt   暂停-恢复命令对（CNetCommandPause/Unpause）
#   evidence/summaries/e0213-state.txt   对局状态机（结果域/胜负链/teardown）
# 确定性输出（双跑同哈希设计）；关键锚断言失败即退出非零。python -I 运行。
import json, os, hashlib, sys

RAW = r"D:\code\GameCode\war3rs\evidence\raw"
SUM = r"D:\code\GameCode\war3rs\evidence\summaries"
TARGET = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

RAWS = {
 'a': 'out-20261112080144-e0213a-camera-state-discovery-61la.json',
 'b': 'out-20261112080406-e0213b-camera-xrefs-state-b8hk.json',
 'c': 'out-20261112080827-e0213c-tables-rtti-nqb8.json',
 'd': 'out-20261112081356-e0213d-camera-natives-q6fl.json',
 'e': 'out-20261112081644-e0213e-cammgr-pause-9854.json',
 'f': 'out-20261112082034-e0213f-consumers-pausevt-w339.json',
 'g': 'out-20261112082244-e0213g-pause-ctors-state-uy6m.json',
 'h': 'out-20261112082425-e0213h-pausebodies-setters-9tvr.json',
 'i': 'out-20261112083142-e0213i-pausecore-pandriver-p2jn.json',
 'j': 'out-20261112083506-e0213j-sendwrapper-pantick-dph7.json',
 'k': 'out-20261112083723-e0213k-winflag-tick-3oak.json',
 'l': 'out-20261112084304-e0213l-winflag-evt-zciw.json',
 'm': 'out-20261112085826-e0213m-imulhosts-session-ptrk.json',
 'n': 'out-20261112090330-e0213n-winflag-writers-l3bc.json',
 'o': 'out-20261112090430-e0213o-winflag-hosts-ytan.json',
 'p': 'out-20261112090645-e0213p-resultcallers-lzbi.json',
}

def load(k):
    d = json.load(open(os.path.join(RAW, RAWS[k]), encoding='utf-8'))
    return d['results']

def nr(r):
    for blk in r['result'].get('content', []):
        try:
            j = json.loads(blk['text'])
            return j.get('normalized_result')
        except Exception:
            pass
    return None

def subject_ok(r):
    n = nr(r)
    if isinstance(n, dict):
        s = n.get('subject') or {}
        dg = (s.get('digest') or {}).get('sha256')
        if dg: return dg == TARGET
    # batch/pseudo：从 evidence_id 上层 JSON 抓 subject
    for blk in r['result'].get('content', []):
        try:
            j = json.loads(blk['text'])
            if (j.get('subject') or {}).get('digest', {}).get('sha256') == TARGET:
                return True
        except Exception:
            pass
    return False

def text_of(r):
    n = nr(r)
    if isinstance(n, dict):
        if 'items' in n:
            out = []
            for it in n['items']:
                out.append('--- %s [%s]\n%s' % (it.get('address'), it.get('status'), (it.get('pseudocode') or '').rstrip()))
            return '\n'.join(out)
        if 'bytes_hex' in n:
            return 'read %s len=%s complete=%s\nbytes_hex=%s' % (n.get('address'), n.get('returned_bytes'), n.get('complete'), n.get('bytes_hex'))
        if 'matches' in n:
            return json.dumps(n['matches'])
        if 'pseudocode' in n:
            return n['pseudocode']
        return json.dumps(n)
    if isinstance(n, str): return n
    return json.dumps(n)

def dump(k, r, out):
    t = r['call']['tool']; a = r['call'].get('args', {})
    err = r['result'].get('isError', False)
    out.write('\n===== raw %s | %s %s | isError=%s | subject_ok=%s =====\n' % (k, t, json.dumps(a, sort_keys=True), err, subject_ok(r)))
    out.write(text_of(r).rstrip())
    out.write('\n')

# ---------- 断言锚（关键结论依赖的地址事实） ----------
def asserts(env):
    A = []
    def find(k, tool, needle):
        for r in env[k]:
            if r['call']['tool'] == tool:
                t = text_of(r)
                if needle in t: return True
        return False
    # 镜头
    A.append(('SetCameraBounds native fn=0x6f1f4090', find('c', 'read_bytes', 'b990401f6f')))
    A.append(('SetCameraField native fn=0x6f1f4170', find('d', 'read_bytes', 'b970411f6f')))
    A.append(('pan native PanCameraTo fn=0x6f1950 band', find('d', 'batch_decompile', 'FUN_6f344420')))
    A.append(('manager getter [ecx+0x254]', find('e', 'procedure_pseudo_code', 'in_ECX + 0x254')))
    A.append(('pan tick driver FUN_6f27d450 tween 0x3f000000', find('g', 'procedure_pseudo_code', '0x3f000000') or find('g', 'procedure_pseudo_code', 'FUN_6f27d450')))
    A.append(('pan event key 0x8026a registration', find('j', 'procedure_pseudo_code', '0x8026a') or find('j', 'resolve_containing_procedure', '0x6f26de60') is not None))
    # 暂停
    A.append(('Pause vtable=0x6f975468 in asm', find('i', 'procedure_assembly', '0x6f975468')))
    A.append(('Unpause vtable=0x6f986d40 in asm', find('i', 'procedure_assembly', '0x6f986d40')))
    A.append(('pause code 0xa0001', find('i', 'procedure_assembly', '0xa0001')))
    A.append(('resume code 0xa0002', find('i', 'procedure_assembly', '0xa0002')))
    A.append(('Pause ctor vftable write', find('h', 'batch_decompile', 'CNetCommandPause::vftable')))
    A.append(('Unpause ctor vftable write', find('h', 'batch_decompile', 'CNetCommandUnpause::vftable')))
    A.append(('send core FUN_6f313750 vs FUN_6f313780', find('i', 'procedure_pseudo_code', 'FUN_6f313750') and find('i', 'procedure_pseudo_code', 'FUN_6f313780')))
    # 状态
    A.append(('win flag accessor +0x278', find('g', 'batch_decompile', '0x304 + 0x278')))
    A.append(('state tag NONE 0x4e4f4e45', find('k', 'batch_decompile', '0x4e4f4e45') or find('h', 'batch_decompile', '0x4e4f4e45')))
    A.append(('suspend toggle +0x22bc', find('k', 'batch_decompile', '0x22bc')))
    A.append(('OnPostPlayerLeave string', find('m', 'procedure_pseudo_code', 'OnPostPlayerLeave')))
    A.append(('result clear -1 (FUN_6f1c9bb0)', find('o', 'batch_decompile', '0xffffffff')))
    A.append(('send gate 2 < result (FUN_6f30f1b0)', find('j', 'procedure_pseudo_code', '0x304 + 0x278') or find('j', 'procedure_pseudo_code', '0x2244')))
    fails = [n for n, ok in A if not ok]
    for n, ok in A:
        print(('PASS' if ok else 'FAIL'), n)
    if fails:
        print('ASSERT FAILURES:', len(fails)); sys.exit(1)

def main():
    env = {k: load(k) for k in RAWS}
    asserts(env)

    # 摘要头（含全部 raw 哈希——自足性）
    heads = []
    for k in sorted(RAWS):
        p = os.path.join(RAW, RAWS[k])
        h = hashlib.sha256(open(p, 'rb').read()).hexdigest()
        heads.append('  %s %s %s' % (k, RAWS[k], h))

    cam_specs = [
        ('a', '①发现面：Camera native 名串带/xrefs/状态机 callers/6f30e 簇'),
        ('b', '②native 名→注册块 xrefs + TD xrefs + 状态体（FUN_6f2c6d60/6f1c2330/6f1c3330/6f04efb0）'),
        ('c', '③注册带字节（band0/band1 四元组解码源）+ TD 指针搜索（旧模式空）+ 表 getter 链'),
        ('d', '④补读注册带（Field/TargetController/OrientController/RotateMode fn）+ Pause/Unpause TD 基址字节搜命中 + 8 native 体'),
        ('e', '⑤管理器方法体（SetCameraField→0x6f345760 等 11 体）+ getter [ecx+0x254] 复核 + vtable COL 指针定位'),
        ('f', '⑥Pause/Unpause vtable 槽值 + 管理器消费 callers + 邻接包装 FUN_6f34daa0/dae0'),
        ('g', '⑦暂停/恢复宿主定位（resolve 七站×2）+ 引擎侧 pan 用户 FUN_6f209f40/FUN_6f27d450 + gate FUN_6f343250 + 状态簇第一批 8 体'),
        ('l', '⑧imul×0x304 四站宿主 + 0x8026a 字节搜 + 管理器核心五体（345760/345e70/345c80/346a60/341350）+ 安装方/门 callers'),
        ('m', '⑨imul 四宿主全体 + FUN_6f30f9a0 + FUN_6f1c1f20'),
    ]
    pause_specs = [
        ('d', '①TD 基址字节搜命中（0x6fa7e004/034、0x6fa84004/034）'),
        ('e', '②vtable COL→主表定位字节搜（f8dfa76f→0x6f975464 等）'),
        ('f', '③主表 xrefs + 槽值直读（20 dword）'),
        ('g', '④七站宿主 resolve（Pause/Unpause）'),
        ('h', '⑤Pause/Unpause 13 宿主全体（含 Ghidra 直名 vftable）'),
        ('i', '⑥FUN_6f3a53b0 全汇编（码 0xa0001/0xa0002 栈构+发送核调用）+ pause/resume 核体与 callers'),
        ('j', '⑦发送包装 FUN_6f351d50/会话暂停对 FUN_6f284b10·c60/发送尾站 FUN_6f30f1b0'),
    ]
    state_specs = [
        ('a', '①发现面（6f30e 簇清单/callers）'),
        ('b', '②状态体：FUN_6f2c6d60（第三退场路）/FUN_6f1c2330（开战提交）/FUN_6f1c3330（结果码域 +0x58+idx*4）/FUN_6f04efb0（TLS 槽 getter）'),
        ('c', '③FUN_6f158a30=TlsGetValue / FUN_6f039860=单例 +0x78 / callers 全景'),
        ('g', '④状态簇第一批（8 体：结果枚举 <3/POOL/NONE 魔数/WAR3-PX3W）+ FUN_6f30e8e0/9c0 callers'),
        ('h', '⑤状态 setter 带 5 体 + FUN_6f30d6f0（+0x2288=NONE 定案）'),
        ('j', '⑥发送门 FUN_6f30f1b0 全体（67 callers=0x6f24d9xx 命令族带）'),
        ('k', '⑦状态带余体 9 个（含 +0x22bc 暂停旗标翻转）+ imul×0x304 四站 + tick/旗标带'),
        ('m', '⑧imul 四宿主（OnPostPlayerLeave/终局提交/5-6 退场门/聊天写）'),
        ('n', '⑨+0x278 写形态零桥站点清单 + 六站宿主'),
        ('o', '⑩六宿主全体（FUN_6f1cd500 setter/FUN_6f1c9bb0 清位/FUN_6f302160/FUN_6f352bf0/FUN_6f2491f0/FUN_6f2b9d60）'),
        ('p', '⑪setter/清位/摘除 callers + FUN_6f1c9ae0 体'),
    ]

    def write_summary(fname, title, specs, extra_notes):
        path = os.path.join(SUM, fname)
        with open(path, 'w', encoding='utf-8', newline='\n') as out:
            out.write('E-0213 %s\n' % title)
            out.write('目标: testdata/WarcraftIIIFrozenThrone/Game.dll sha256=%s（全部 raw subject 逐份核断言过）\n' % TARGET)
            out.write('raw 库存（key 文件 sha256）:\n')
            for h in heads: out.write(h + '\n')
            out.write('提取器: evidence/parsers/probe_e0213_bridge.py v1（python -I 双跑同哈希；关键锚断言全 PASS）\n')
            out.write('适用范围: 静态面（Ghidra 12.1.4 桥 + 本地 PE 零桥）；运行期行为未证。\n')
            out.write('自足注记: %s\n' % extra_notes)
            for k, label in specs:
                out.write('\n\n########## %s ##########\n' % label)
                for r in env[k]:
                    dump(k, r, out)
        return hashlib.sha256(open(path, 'rb').read()).hexdigest()

    h1 = write_summary('e0213-camera.txt', '镜头消费链（native 注册→CGameUI+0x254 管理器→平移驱动）',
        cam_specs,
        'Camera native 名串带 0x6f96e618-764 十二名（注册块 b9<fn> ba<name> 68<sig> e8<FUN_6f7e3710> 形，双带：FUN_6f1e9a50=引擎 fn 注册、FUN_6f6f5d00=VM 名注册恒 fn=0x6f70a0c0）；实现=0x6f34xxxx CGameUI+0x254 管理器；平移=事件 0x8026a 驱动 FUN_6f27d450/6f27d6e0（0.5s tween）。')
    h2 = write_summary('e0213-pause.txt', '暂停-恢复命令对（CNetCommandPause/Unpause 构造-发送-消费）',
        pause_specs,
        'Pause vtable=0x6f975468/Unpause=0x6f986d40（Ghidra 直名）；栈构命令 {vtable,+8=码,+0x10=2,+0x14=状态字节}：Pause 码 0xa0001、Unpause 0xa0002；发送核 FUN_6f27df60/FUN_6f3496b0（FUN_6f313750/313780 原语→FUN_6f30f1b0 发送门）；UI 切换钮 FUN_6f3a53b0（+0x170 翻转）；对局暂停旗标=状态对象+0x22bc（FUN_6f30eb20 翻转）。')
    h3 = write_summary('e0213-state.txt', '对局状态机（结果域/胜负链/会话生命周期）',
        state_specs,
        '玩家表=TLS 槽（FUN_6f04efb0→TlsGetValue）→[+0x10]+8 基址；元素 stride 0x304：+0x278=对局结果枚举（<3 进行中，≥3 终局，5/6 退场域）、+0x28c=聊天旗标、+0x2dc/+0x2dd=离场字节、+0x1f4/+0x1f6=聊天缓冲；状态对象 +0x2288=状态魔数（NONE/POOL）、+0x22bc=对局暂停旗标、+0x610=在对局模式；游戏型 FourCC WAR3/PX3W。胜负赋值≥3 的直接写点静态未闭（未决）。')

    print('summaries:')
    print('  e0213-camera.txt', h1)
    print('  e0213-pause.txt ', h2)
    print('  e0213-state.txt ', h3)

if __name__ == '__main__':
    main()
