# ev-booltype-20261116: zero-bridge COL-pointer scan -> InstanceGenerator vtables.
# MSVC RTTI: vtable[-1] (the dword before the vtable) points at the COL.
# Scanning .rdata for dwords equal to each COL address locates the vtable base
# (slot0 = scan_hit + 4). Then prints slot 7 (+0x1c) targets.
# COLs from e0211i-discovery S1e. usage: python -I <script> <Game.dll>
import json
import struct
import sys

COLS = {
    'InstanceGenerator<CTriggerExecution>': 0x6fa7dcb8,
    'InstanceGenerator<CTriggerCondition>': 0x6fa7ddb8,
    'InstanceGenerator<CTriggerWar3>': 0x6fa7deb8,
    'InstanceGenerator<CFilterFunc>': 0x6fa75944,
    'CTriggerExecution': 0x6fa7db60,
    'CTriggerCondition': 0x6fa7dd60,
    'CTriggerAction': 0x6fa7dbb8,
    'CTriggerWar3': 0x6fa7de60,
}


def main():
    path = sys.argv[1]
    data = open(path, 'rb').read()
    e_lfanew = struct.unpack_from('<I', data, 0x3c)[0]
    nsec = struct.unpack_from('<H', data, e_lfanew + 6)[0]
    opt_size = struct.unpack_from('<H', data, e_lfanew + 20)[0]
    image_base = struct.unpack_from('<I', data, e_lfanew + 24 + 28)[0]
    sec_off = e_lfanew + 24 + opt_size
    secs = []
    for i in range(nsec):
        off = sec_off + i * 40
        name = data[off:off + 8].rstrip(b'\0').decode('ascii')
        vsize, vaddr, rsize, raddr = struct.unpack_from('<IIII', data, off + 8)
        secs.append((name, image_base + vaddr, vsize, raddr, rsize))

    def va_to_off(va):
        rva = va - image_base
        for name, base, vsize, raddr, rsize in secs:
            if base <= va < base + max(vsize, rsize):
                if rva - (base - image_base) < rsize:
                    return raddr + (rva - (base - image_base)), name
                return None, name
        return None, '?'

    out = []
    for cls, col in COLS.items():
        hits = []
        for name, base, vsize, raddr, rsize in secs:
            if name not in ('.rdata', '.data'):
                continue
            blob = data[raddr:raddr + rsize]
            needle = struct.pack('<I', col)
            start = 0
            while True:
                idx = blob.find(needle, start)
                if idx < 0:
                    break
                slot_va = base + idx
                hits.append(slot_va)
                start = idx + 1
        rec = {'class': cls, 'col': hex(col), 'vtable_minus1_slots': [hex(h) for h in hits]}
        slots = []
        for h in hits[:3]:
            vt = h + 4
            off, sec = va_to_off(vt)
            if off:
                row = []
                for i in range(12):
                    val = struct.unpack_from('<I', data, off + i * 4)[0]
                    toff, tsec = va_to_off(val) if val else (None, '?')
                    row.append({'slot': i, 'value': hex(val),
                                'text': bool(toff and tsec == '.text')})
                slots.append({'vtable': hex(vt), 'slots': row})
        rec['vtables'] = slots
        out.append(rec)
    print(json.dumps(out, indent=1))


if __name__ == '__main__':
    main()
