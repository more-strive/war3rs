"""E-0040 v1: static font string anchors; byte references are candidates only.
No disassembly, asset extraction, or visual inspection. Run from repository root.
"""
import hashlib
import json
import re
import struct
from pathlib import Path
from parse_e0033_imports import Pe

ROOT = Path(__file__).resolve().parents[2]
target = ROOT / 'testdata/WarcraftIIIFrozenThrone/Game.dll'
expected = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
pe = Pe(target)
digest = hashlib.sha256(pe.data).hexdigest()
assert digest == expected, 'target identity mismatch'
lines = ['E-0040 font static anchors, parser v1', 'Game.dll sha256=' + digest,
         'Scope: ASCII strings and exact VA byte occurrences in executable code section.',
         'References are NOT decoded instructions or proven xrefs/callers.']
anchors = []
for match in re.finditer(rb'[\x20-\x7e]{5,}\x00', pe.data):
    value = match.group()[:-1].decode('ascii')
    if not re.search(r'font|\.ttf|\.otf|freetype', value, re.I):
        continue
    offset = match.start()
    sections = [s for s in pe.sections if s[3] <= offset < s[3] + s[4]]
    if len(sections) != 1:
        continue
    section = sections[0]
    va = pe.image_base + section[1] + offset - section[3]
    refs = []
    for name, rva, _, raw, size in pe.sections:
        if name != '.text':
            continue
        body = pe.data[raw:raw + size]
        needle = struct.pack('<I', va)
        start = 0
        while (pos := body.find(needle, start)) >= 0:
            refs.append(hex(pe.image_base + rva + pos))
            start = pos + 1
    lines.append(json.dumps({'va': hex(va), 'file_offset': offset,
                             'string': value, 'candidate_va_bytes': refs}, ensure_ascii=False))
    if refs:
        anchors.append(va)
dst = ROOT / 'evidence/summaries/e0040-font-anchors.txt'
dst.write_text('\n'.join(lines) + '\n', encoding='utf-8')
# Read-only queries: do not open/switch analysis target automatically.
job = {'calls': [{'tool': 'xrefs', 'args': {'address': hex(va)}} for va in anchors]}
(ROOT / 'evidence/jobs/job-e40-font-xrefs.json').write_text(
    json.dumps(job, indent=2) + '\n', encoding='utf-8')
print(f'{dst}: {len(lines) - 4} strings, {len(anchors)} anchors with candidates')
