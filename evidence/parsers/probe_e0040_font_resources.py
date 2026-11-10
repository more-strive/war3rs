"""E-0040 v2: independent archive occurrences, not effective overlay selection.
Reuse E-0009 lookup/decryption and E-0025 explode transcription.
Store metadata and font-related configuration excerpts, never font asset bytes.
"""
import hashlib
import json
import struct
import zlib
from pathlib import Path
from probe_e0009_fdf_grammar import Archive, base_name
from probe_e22c_explode import Explode

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / 'testdata/WarcraftIIIFrozenThrone'


def evidence_bytes(filename, index):
    source = ROOT / 'evidence/raw' / filename
    result = json.loads(source.read_text(encoding='utf-8'))['results'][index]['result']
    assert not result.get('isError'), 'REA error'
    values = [json.loads(c['text']) for c in result['content'] if c.get('type') == 'text']
    normalized = [v['normalized_result'] for v in values if 'normalized_result' in v]
    assert len(normalized) == 1
    return bytes.fromhex(normalized[0]['bytes_hex'])


E6 = 'out-20261110033000-e6-explode2-h7nt.json'
E22 = 'out-20261110045010-e22a-explode3-eive.json'
TABLES = tuple(evidence_bytes(E6, i)[:size] for i, size in
               [(4, 64), (5, 64), (6, 16), (7, 32)])
split = evidence_bytes(E6, 8)
TABLES += (split[:16], split[16:32], evidence_bytes(E6, 9)[:256],
           evidence_bytes(E22, 1)[:512])


class EvidenceExplode(Explode):
    """FUN_15001ae0 initializes ws+0x14 from payload byte 2, not zero."""
    def __init__(self, tables, data):
        super().__init__(tables, data)
        self.buf = data[2]


class CheckedArchive(Archive):
    def read_file(self, name):
        bi = self.find(name.encode('ascii'))
        if bi is None:
            return None
        off, packed, real, flags = struct.unpack_from('<4I', self.bb, bi * 16)
        self.used_explode = False
        if flags & 0x1000000:
            raise ValueError('single-unit layout not covered by this probe')
        if flags & 0xFF00:
            output = bytearray()
            count = (real + self.sector - 1) // self.sector
            self.f.seek(off)
            raw = bytearray(self.f.read(packed))
            key = self.c.hash_string(base_name(name).encode('ascii'), 3)
            if flags & 0x20000:
                key = ((off + key) ^ real) & 0xFFFFFFFF
            table = raw[:4 * (count + 1)]
            if flags & 0x10000:
                self.c.decrypt(table, (key - 1) & 0xFFFFFFFF)
            offsets = struct.unpack('<%dI' % (count + 1), table)
            for i in range(count):
                assert offsets[i] < offsets[i + 1] <= packed
                data = bytearray(raw[offsets[i]:offsets[i + 1]])
                if flags & 0x10000:
                    self.c.decrypt(data, (key + i) & 0xFFFFFFFF)
                size = min(self.sector, real - i * self.sector)
                if len(data) == size:
                    decoded = data
                elif data and data[0] == 2:
                    decoded = zlib.decompress(data[1:])
                elif data and data[0] == 8:
                    self.used_explode = True
                    decoded = EvidenceExplode(TABLES, data[1:]).decode()
                else:
                    raise ValueError('compression marker unsupported: ' + data[:1].hex())
                assert len(decoded) == size, 'decoded sector size mismatch'
                output.extend(decoded)
            result = bytes(output)
        else:
            result = super().read_file(name)
        assert len(result) == real
        return result


paths = [r'UI\war3skins.txt', r'UI\war3fonts.txt', r'UI\MiscData.txt',
         r'UI\FrameDef\GlobalStrings.fdf', r'Fonts\FRIZQT__.TTF',
         r'Fonts\dfst-m3u.ttf']
rows = ['E-0040 font resources v2; independent archive inventory, NOT overlay order.',
        'Decryption E-0006/7/9; raw/zlib/explode E-0025; each sector length checked.']
for filename in (E6, E22):
    rows.append(json.dumps({'REA_tables': filename, 'sha256': hashlib.sha256(
        (ROOT / 'evidence/raw' / filename).read_bytes()).hexdigest()}))
for archive_name in ['war3.mpq', 'War3x.mpq', 'War3xLocal.mpq', 'War3Patch.mpq']:
    source = CORPUS / archive_name
    with source.open('rb') as stream:
        digest = hashlib.file_digest(stream, 'sha256').hexdigest()
    arc = CheckedArchive(str(source))
    rows.append(json.dumps({'archive': archive_name, 'sha256': digest}))
    for path in paths:
        row = {'path': path}
        try:
            data = arc.read_file(path)
            if data is None:
                row['status'] = 'not found by E-0009 hash lookup'
            else:
                row.update(size=len(data), sha256=hashlib.sha256(data).hexdigest())
                if arc.used_explode:
                    row['validation'] = 'Corrected initial bit buffer per FUN_15001ae0; independent byte verification pending'
                if path.lower().endswith(('.txt', '.fdf')):
                    row['nul_count'] = data.count(b'\0')
                    row['font_lines'] = [{'line': i, 'raw_latin1': line}
                        for i, line in enumerate(data.decode('latin1').splitlines(), 1)
                        if 'font' in line.lower() or '.ttf' in line.lower()]
                else:
                    row['signature_hex'] = data[:4].hex()
        except (ValueError, AssertionError, struct.error) as error:
            row['unresolved'] = str(error)
        rows.append(json.dumps(row, ensure_ascii=True))
    arc.f.close()
dst = ROOT / 'evidence/summaries/e0040-font-resources.txt'
dst.write_text('\n'.join(rows) + '\n', encoding='utf-8')
print(dst)
