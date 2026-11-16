# ev-booltype-20261116: zero-bridge PE read of CAgentGenerator::vftable @0x6f952338
# (Ghidra read_bytes returned empty for this address; e0211i precedent reads vtables
#  directly from the PE file). Prints slot table + .text classification.
# usage: python -I ev_booltype_20261116_vtread.py <Game.dll>
import json
import struct
import sys


def main():
    path = sys.argv[1]
    data = open(path, 'rb').read()
    e_lfanew = struct.unpack_from('<I', data, 0x3c)[0]
    machine, nsec = struct.unpack_from('<HH', data, e_lfanew + 4)
    opt_size = struct.unpack_from('<H', data, e_lfanew + 20)[0]
    image_base = struct.unpack_from('<I', data, e_lfanew + 24 + 28)[0]
    sec_off = e_lfanew + 24 + opt_size
    secs = []
    for i in range(nsec):
        off = sec_off + i * 40
        name = data[off:off + 8].rstrip(b'\0').decode('ascii')
        vsize, vaddr, rsize, raddr = struct.unpack_from('<IIII', data, off + 8)
        secs.append((name, vaddr, vsize, raddr, rsize))
    out = {'image_base': hex(image_base), 'sections': [
        {'name': n, 'va': hex(image_base + v), 'vsize': hex(vs)} for n, v, vs, _, _ in secs]}

    def va_to_off(va):
        rva = va - image_base
        for name, vaddr, vsize, raddr, rsize in secs:
            if vaddr <= rva < vaddr + max(vsize, rsize):
                if rva - vaddr < rsize:
                    return raddr + (rva - vaddr), name
                return None, name + '(bss-part)'
        return None, '?'

    vt = 0x6f952338
    off, sec = va_to_off(vt)
    out['vtable_va'] = hex(vt)
    out['vtable_file_offset'] = hex(off) if off else None
    out['vtable_section'] = sec
    slots = []
    if off:
        for i in range(24):
            val = struct.unpack_from('<I', data, off + i * 4)[0]
            toff, tsec = va_to_off(val) if val else (None, '?')
            kind = 'ptr'
            if toff and tsec == '.text':
                kind = 'text'
            elif val == 0:
                kind = 'zero'
            elif not toff:
                kind = 'non-image'
            slots.append({'slot': i, 'offset': hex(i * 4), 'value': hex(val), 'kind': kind,
                          'target_section': tsec if toff else None})
    out['slots'] = slots
    print(json.dumps(out, indent=1))


if __name__ == '__main__':
    main()
