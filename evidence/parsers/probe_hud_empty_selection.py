"""Extract the HUD clear branches from the pinned PE and the inventory skin keys."""

import hashlib
import struct
from pathlib import Path

from capstone import CS_ARCH_X86, CS_MODE_32, Cs
from probe_e0167_fdf_panels import Archive

ROOT = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone"
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
MPQ_ORDER = ("War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "War3.mpq")


def main():
    data = (ROOT / "Game.dll").read_bytes()
    digest = hashlib.sha256(data).hexdigest()
    assert digest == DLL_SHA
    print("Game.dll SHA-256", digest)
    pe, = struct.unpack_from("<I", data, 0x3C)
    base, = struct.unpack_from("<I", data, pe + 52)
    count, = struct.unpack_from("<H", data, pe + 6)
    option_size, = struct.unpack_from("<H", data, pe + 20)
    headers = pe + 24 + option_size
    ranges = [
        struct.unpack_from("<III", data, headers + i * 40 + 12)
        for i in range(count)
    ]

    def at(address, count_bytes):
        rva = address - base
        for start, size, raw in ranges:
            if start <= rva and rva + count_bytes <= start + size:
                offset = raw + rva - start
                return data[offset:offset + count_bytes]
        raise ValueError(hex(address))

    disasm = Cs(CS_ARCH_X86, CS_MODE_32)
    for name, start, end in [
        ("Normal selection refresh and clear branch", 0x6F3A9D6C, 0x6F3A9DD4),
        ("Clear UnitDetail and show CInfoBar cover", 0x6F38F4C0, 0x6F38F501),
        ("CInfoBar cover ctor and skin binding", 0x6F381172, 0x6F381242),
        ("CGameUI clear helper", 0x6F34E0C0, 0x6F34E0E5),
        ("CCommandBar 4 x 3 clear loop", 0x6F38F300, 0x6F38F35D),
    ]:
        print(f"\n{name}")
        for ins in disasm.disasm(at(start, end - start), start):
            print(f"{ins.address:08x} {ins.mnemonic:<8} {ins.op_str}")
    print("\nCover key", at(0x6F991A34, 29).split(b"\0")[0].decode("ascii"))
    print("Cover texcoord", struct.unpack("<4f", at(0x6F994EE0, 16)))

    def effective(name):
        for container in MPQ_ORDER:
            path = ROOT / container
            if path.is_file() and (value := Archive(path).read_file(name)) is not None:
                return container, value
        raise FileNotFoundError(name)

    skin_name = "UI\\War3Skins.txt"
    source, content = effective(skin_name)
    print("\n", source, skin_name, len(content), hashlib.sha256(content).hexdigest())
    for line in content.decode("utf-8-sig").splitlines():
        if line.startswith(("ConsoleInventoryCoverTexture=", "ConsoleInventoryNoCapacity=")):
            _, path = line.split("=", 1)
            archive, payload = effective(path)
            print(line, archive, len(payload), hashlib.sha256(payload).hexdigest())


if __name__ == "__main__":
    main()
