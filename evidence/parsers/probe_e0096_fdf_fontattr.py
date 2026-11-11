"""E-0096: FDF 语料 Font 属性值普查（零桥，复用 E-0009 Archive + E-0040 CheckedArchive）。
回答合流判据的语料侧：FDF Font 属性写的是注册名（MasterFont 等）还是字体文件路径。
确定性：固定档案、固定 toc 序、只读；无时间戳。
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0009_fdf_grammar import Archive  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CORPUS = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')

def main():
    a = Archive(os.path.join(CORPUS, 'war3.mpq'))
    toc_raw = a.read_file('UI\\FrameDef\\FrameDef.toc')
    assert toc_raw, 'FrameDef.toc missing'
    toc = toc_raw.decode('latin-1')
    names = [l.strip() for l in toc.splitlines() if l.strip() and not l.strip().startswith('//')]
    vals = {}
    misses = []
    for n in names:
        data = a.read_file(n)
        if data is None:
            misses.append(n)
            continue
        txt = data.decode('latin-1', errors='replace')
        for m in re.finditer(r'(?i)(masterfont|dfst|frizqt|font[\w]*\s*=\s*"?[^",\n]+)', txt):
            v = m.group(1).strip().strip('"').strip()
            vals.setdefault(v.lower(), []).append(n)
    print('toc entries:', len(names), 'misses:', misses)
    for v in sorted(vals):
        print(repr(v), '->', len(vals[v]), 'refs, e.g.', sorted(set(vals[v]))[:4])
    if not vals:
        print('NO font-related match in whole corpus')

if __name__ == '__main__':
    main()
