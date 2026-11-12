# -*- coding: utf-8 -*-
# K2 标定期受控重采——跑间方差分析器（k2cal-20261112 矩阵）
# 输入：evidence/harness/captures/k2cal-20261112/<scenario>-r<N>/bundle.json
# 输出：逐跑指标表 + 两两对比（事件序列/坍缩帧序列/PCM 段）+容差推导数据
# 版本：2026-11-12 初版（P0 跑完班·本机受控重采）。纯机械统计，零验收断言。
import json, io, os, sys, itertools

BASE = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), 'evidence', 'harness', 'captures', 'k2cal-20261112')

def load_group(scenario):
    runs = []
    for d in sorted(os.listdir(BASE)):
        if d.startswith(scenario + '-r') and os.path.isdir(os.path.join(BASE, d)):
            p = os.path.join(BASE, d, 'bundle.json')
            if os.path.exists(p):
                runs.append((d, json.load(io.open(p, encoding='utf-8'))))
    return runs

def collapse(frames):
    out = []
    for f in frames:
        if not out or out[-1] != f['sha256']:
            out.append(f['sha256'])
    return out

def metrics(b):
    fr = b['frames']; pc = b['pcm']; ev = b['events']
    span_ms = (fr[-1]['t_us'] - fr[0]['t_us']) / 1000 if len(fr) > 1 else 0
    col = collapse(fr)
    return dict(frames=len(fr), distinct=len(set(f['sha256'] for f in fr)),
                collapsed=len(col), span_ms=round(span_ms, 1),
                fps=round(len(fr) / span_ms, 1) if span_ms else 0,
                pcm=len(pc), events=len(ev),
                first_t=fr[0]['t_us'] if fr else None)

def ev_seq(b):
    return [(e['payload'].get('kind'), e['payload'].get('vk'), e['payload'].get('x'), e['payload'].get('y')) for e in b['events']]

def seq_equal_slip(a, b):
    """最长公共子序列长度与首异位（坍缩帧序列对齐用）。"""
    n, m = len(a), len(b)
    dp = [[0] * (m + 1) for _ in range(n + 1)]
    for i in range(n - 1, -1, -1):
        for j in range(m - 1, -1, -1):
            dp[i][j] = dp[i + 1][j + 1] + 1 if a[i] == b[j] else max(dp[i + 1][j], dp[i][j + 1])
    lcs = dp[0][0]
    first_diff = next((k for k in range(min(n, m)) if a[k] != b[k]), None if a[:min(n, m)] == b[:min(n, m)] else min(n, m))
    return lcs, first_diff

def main(scenario):
    runs = load_group(scenario)
    if not runs:
        print('no bundles for', scenario); return
    print('== %s: %d runs ==' % (scenario, len(runs)))
    rows = []
    for name, b in runs:
        m = metrics(b)
        rows.append((name, m))
        print('%-34s frames=%-4d distinct=%-4d collapsed=%-4d span=%-7s fps=%-5s pcm=%-3d events=%d rect=%s' % (
            name, m['frames'], m['distinct'], m['collapsed'], m['span_ms'], m['fps'], m['pcm'], m['events'],
            (b['meta'].get('window_rect') or b['meta'].get('meta', {}).get('window_rect'))))
    # 两两
    print('\n== pairwise ==')
    for (n1, b1), (n2, b2) in itertools.combinations(runs, 2):
        e1, e2 = ev_seq(b1), ev_seq(b2)
        ev_eq = e1 == e2
        c1, c2 = collapse(b1['frames']), collapse(b2['frames'])
        lcs, fd = seq_equal_slip(c1, c2)
        p1 = [s['sha256'] for s in b1['pcm']]; p2 = [s['sha256'] for s in b2['pcm']]
        pcm_eq = sum(1 for x, y in zip(p1, p2) if x == y)
        print('%-14s vs %-14s events=%s collapsed %d/%d lcs=%d firstdiff=%s pcm-eq %d/%d' % (
            n1[-2:], n2[-2:], 'EQ' if ev_eq else 'NE', len(c1), len(c2), lcs, fd, pcm_eq, max(len(p1), len(p2))))
    # 容差推导数据
    cols = [r[1]['collapsed'] for r in rows]
    frs = [r[1]['frames'] for r in rows]
    if len(cols) > 1:
        print('\ncollapsed range=%d..%d  spread=%d  frames range=%d..%d spread=%d' % (
            min(cols), max(cols), max(cols) - min(cols), min(frs), max(frs), max(frs) - min(frs)))

if __name__ == '__main__':
    for sc in (sys.argv[1:] or ['menu-options-return-noesc', 'menu-options-return']):
        main(sc)
        print()
