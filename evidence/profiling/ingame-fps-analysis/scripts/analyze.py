import json, statistics as st
from pathlib import Path
folder = Path(__file__).resolve().parent
logs = folder.parent / 'logs' if (folder.parent / 'logs').is_dir() else Path('.local/ingame-fps-analysis')
cols = json.loads((folder/'profile-columns.json') if (folder/'profile-columns.json').exists() else (folder.parent/'scripts'/'profile-columns.json').read_text())
for name in ['profile-detail','profile-gate-open','profile-gate-closed','profile-no-terrain']:
    rows=[]
    for line in (logs/f'{name}.log.txt') if (logs/f'{name}.log.txt').exists() else (folder/f'{name}.log').read_text(encoding='utf-8').splitlines():
        if line.startswith('FRAME-PROFILE '):
            parts=line[len('FRAME-PROFILE '):].split(',')
            ts=int(parts[0].split('=')[1])
            size=parts[1].split('=')[1]
            vals=list(map(int, parts[2:2+len(cols)]))
            draws=int(parts[2+len(cols)]); pbatches=int(parts[3+len(cols)])
            rows.append((ts,size,vals,draws,pbatches))
    steady=[r for r in rows if r[0]>=7000]
    print(f'\n=== {name}: total={len(rows)} steady(ts>=7000)={len(steady)} size={steady[-1][1] if steady else None} draws={steady[-1][3] if steady else None} pbatches={steady[-1][4] if steady else None}')
    if not steady: continue
    ts=[r[0] for r in steady]
    iv=[b-a for a,b in zip(ts,ts[1:])]
    print(f'frame interval median={st.median(iv):.1f}ms p90={sorted(iv)[int(len(iv)*.9)]}ms mean={st.mean(iv):.1f}ms')
    sums=[sum(r[2]) for r in steady]
    print(f'sum of 14 stages median={st.median(sums)/1000:.1f}ms mean={st.mean(sums)/1000:.1f}ms  (unaccounted median={(st.median(iv)-st.median(sums))/1000:.1f}ms)')
    for i,c in enumerate(cols):
        vals=[r[2][i]/1000 for r in steady]
        print(f'{i:2d} {c:24s} median={st.median(vals):7.2f} mean={st.mean(vals):7.2f} p90={sorted(vals)[int(len(vals)*.9)]:7.2f} max={max(vals):7.2f}')
