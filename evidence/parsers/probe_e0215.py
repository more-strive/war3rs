# -*- coding: utf-8 -*-
# E-0215 解析器：形状级四小项合刀
# 输入：evidence/raw/out-20261112124450-e215a-anchors-jzfg.json（面①③④）
#       evidence/raw/out-20261112124459-e215b-callees-00el.json（面②）
# 输出：evidence/summaries/e0215-anchors.txt / e0215-callees.txt
# 版本：2026-11-12 初版（P0 跑完班·取证窗）；纯机械提取，零语义推断。
import json, io, re, sys, os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RAWD = os.path.join(ROOT, 'raw')
SUMD = os.path.join(ROOT, 'summaries')

def load(fn):
    return json.load(io.open(os.path.join(RAWD, fn), encoding='utf-8'))

def text(res):
    return json.loads(res['result']['content'][0]['text'])

HOSTS_GLUE = ['0x6f28895d','0x6f292828','0x6f292ad1','0x6f292ed0','0x6f292f2f','0x6f293029','0x6f29353a','0x6f2935f8','0x6f2936e7','0x6f293890','0x6f293a76','0x6f293d8c','0x6f29416c','0x6f29437c','0x6f294ace','0x6f294ba9','0x6f294c90','0x6f299b39','0x6f2c4350','0x6f2ddec1','0x6f2e67f0','0x6f2e6bf9','0x6f2e6e45','0x6f2e7b60','0x6f2e9d40']
HOSTS_FM = ['0x6f0aa8f0','0x6f0ae290','0x6f0ae5e0','0x6f0ae6a7','0x6f0b2010','0x6f0b4df0','0x6f0b5c90']
HOSTS_IG = ['0x6f37f45f','0x6f39ca70','0x6f39cd74','0x6f3bf490']
ALL = HOSTS_GLUE + HOSTS_FM + HOSTS_IG

# E-0136 BUILDERS 24 {frame_def: (builder_va, ctor_va)}（crates/war3/src/glue/builders.rs 活档）
BUILDERS = {
 'Title': (0x6f2a4630, 0x6f2a8ca0), 'Loading': (0x6f2a2ed0, 0x6f2a7ac0),
 'MainMenuFrame': (0x6f2a45b0, 0x6f2a7e20), 'OptionsMenu': (0x6f2a2d50, 0x6f288df0),
 'SinglePlayerMenu': (0x6f2a3260, 0x6f2a8a50), 'Skirmish': (0x6f2a3160, 0x6f2a8bd0),
 'CustomCampaignMenu': (0x6f2a28c0, 0x6f2a7660), 'CampaignMenu': (0x6f2a3e00, 0x6f2a74f0),
 'LocalMultiplayerJoin': (0x6f2a35e0, 0x6f2a7ca0), 'LocalMultiplayerCreate': (0x6f2a3a60, 0x6f2a7be0),
 'LocalMultiplayerLoad': (0x6f2a3c70, 0x6f2a7d40), 'GameChatroom': (0x6f2a29c0, 0x6f2a77d0),
 'ScoreScreenFrame': (0x6f2a39e0, 0x6f2a8440), 'ViewReplayScreen': (0x6f2a3760, 0x6f2a8dc0),
 'LoadSavedGameScreen': (0x6f2a2bd0, 0x6f2a7a30), 'BattleNetMainFrame': (0x6f2a4730, 0x6f2a6cc0),
 'BattleNetChatroom': (0x6f2a3bf0, 0x6f2a60f0), 'QuickReplayDialog': (0x6f2a33e0, 0x6f2a8390),
 'QuickReplayConfirmDialog': (0x6f2a3660, 0x6f2a8320), 'TeamSetup': (0x6f2a4520, 0x6f2890a0),
 'PlayerSlot': (0x6f2a3ae0, 0x6f288f00), 'TeamColorMenu': (0x6f2a3360, 0x6f289070),
 'LoadingPlayerSlot': (0x6f2a2840, 0x6f2a7bb0), 'MinimapImage': (0x6f2a4400, 0x6f0a2c20),
}
KNOWN_VA = {}
for n, (b, c) in BUILDERS.items():
    KNOWN_VA[b] = 'builder:' + n
    KNOWN_VA[c] = 'ctor:' + n

def parse_a():
    d = load('out-20261112124450-e215a-anchors-jzfg.json')
    infos, callers, searches, pseudos = {}, {}, [], {}
    for r in d['results']:
        t = r['call']['tool']; a = r['call']['args']
        if t == 'procedure_info':
            nr = text(r).get('normalized_result', {})
            infos[a['procedure'].lower()] = nr if isinstance(nr, dict) else {}
        elif t == 'procedure_callers':
            nr = text(r).get('normalized_result', [])
            callers[a['procedure'].lower()] = nr if isinstance(nr, list) else ([] if not isinstance(nr, dict) else nr.get('callers', []))
        elif t == 'search_bytes':
            searches.append((a['pattern'], text(r).get('normalized_result', {})))
        elif t == 'procedure_pseudo_code':
            pseudos[a['procedure'].lower()] = text(r).get('normalized_result', '')
    out = io.StringIO()
    w = out.write
    w('# E-0215 摘要 a：34 宿主 info/callers + aga+/lga+ 常量搜索 + 斜体 0x80 三体\n')
    w('# raw: out-20261112124450-e215a-anchors-jzfg.json（Game.dll e04d1716…0c3a, 2026-11-12）\n')
    w('# 注：procedure_info 将宿主站址解析进所属函数（name/entrypoint/length）；\n')
    w('#     callers=* 标注=命中 E-0136 BUILDERS 24 域锚（builder:/ctor:）。\n\n')
    w('== 面① 宿主→所属函数+callers（三带分组） ==\n')
    for band, hs in (('glue', HOSTS_GLUE), ('framemethod', HOSTS_FM), ('ingame', HOSTS_IG)):
        w('\n-- %s 带 --\n' % band)
        for h in hs:
            i = infos.get(h, {}) or {}
            nm = i.get('name', '?')
            ep = i.get('entrypoint', '?')
            ln = i.get('length', '?')
            bb = i.get('basicblock_count', '?')
            cl = callers.get(h, [])
            if not isinstance(cl, list):
                cl = []
            names = []
            for va in cl:
                try:
                    vi = int(va, 16) if isinstance(va, str) else va
                except Exception:
                    continue
                tag = KNOWN_VA.get(vi)
                names.append(('%s*%s*' % (va, tag)) if tag else str(va))
            w('  %-12s -> %-14s entry=%-12s len=%-6s bb=%-4s callers=[%s]\n' % (h, nm, ep, ln, bb, ', '.join(names) if names else '[]'))
    w('\n== 面③ 常量搜索（.text 初始化内存，Ghidra） ==\n')
    for pat, nr in searches:
        ms = nr.get('matches', [])
        w('\npattern %s: %d matches, complete=%s, next_cursor=%s\n' % (pat, len(ms), nr.get('complete'), bool(nr.get('next_cursor'))))
        for m in ms:
            pr = m.get('procedure') or {}
            w('  %-12s %s  proc=%s\n' % (m.get('address'), m.get('segment'), pr.get('address') or '-'))
    w('\n== 面④ 斜体 0x80 三体（机械摘录） ==\n')
    for a, pc in pseudos.items():
        w('\n--- %s (%d 行) ---\n' % (a, len(pc.split('\n'))))
        w(pc + '\n')
    io.open(os.path.join(SUMD, 'e0215-anchors.txt'), 'w', encoding='utf-8', newline='\n').write(out.getvalue())
    print('anchors summary written', len(out.getvalue()))

def parse_b():
    import glob
    fn = 'out-20261112124459-e215b-callees-00el.json'
    d = load(fn)
    r = d['results'][0]
    j = text(r)
    nr = j.get('normalized_result', {})
    items = nr.get('results') or nr.get('items') or []
    out = io.StringIO()
    w = out.write
    w('# E-0215 摘要 b：ChatPanel/Main/Chatroom 形状行 33 callee 批量反编译\n')
    w('# raw: %s（Game.dll e04d1716…0c3a, 2026-11-12）\n' % fn)
    if not items and isinstance(nr, dict):
        w('\n[结构探查] keys=%s\n' % list(nr.keys()))
    for it in items:
        addr = it.get('address') or it.get('selector')
        ok = it.get('ok', it.get('success'))
        pc = it.get('pseudocode') or it.get('pseudo_code') or ''
        w('\n===== %s ok=%s (%d 行) =====\n' % (addr, ok, len(pc.split('\n')) if pc else 0))
        w((pc or json.dumps(it, ensure_ascii=False)[:200]) + '\n')
    io.open(os.path.join(SUMD, 'e0215-callees.txt'), 'w', encoding='utf-8', newline='\n').write(out.getvalue())
    print('callees summary written', len(out.getvalue()))

if __name__ == '__main__':
    parse_a()
    parse_b()
