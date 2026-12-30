"""Read the region-query call chain from the pinned 1.27 Game.dll."""

import hashlib
from pathlib import Path
import sys

# python -I omits the script directory from its import path.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from probe_e0318_unit_static import PE, capstone


ROOT = Path(__file__).resolve().parents[2]
GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
WINDOWS = [
    ("IsUnitInRegion", 0x6F1E8A30, 0x6F1E8A63),
    ("CUnit position wrapper", 0x6F0427F0, 0x6F042829),
    ("XYZ to XY wrapper", 0x6F0427D0, 0x6F0427E4),
    ("IsPointInRegion", 0x6F1E8270, 0x6F1E8290),
    ("Shared cell query and identity comparison", 0x6F0428F7, 0x6F042970),
]


def main():
    data = (ROOT / "testdata/WarcraftIIIFrozenThrone/Game.dll").read_bytes()
    digest = hashlib.sha256(data).hexdigest()
    if digest != GAME_SHA256:
        raise SystemExit(f"Unexpected Game.dll SHA-256: {digest}")
    pe = PE(data)
    decoder = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    print(f"Game.dll SHA-256 {digest}")
    print(f"Capstone {capstone.__version__}")
    for name, start, end in WINDOWS:
        code = pe.read(start, end - start)
        instructions = list(decoder.disasm(code, start))
        if sum(insn.size for insn in instructions) != end - start:
            raise SystemExit(f"Incomplete instruction decode for {name}")
        print(f"\n{name} [0x{start:08x}, 0x{end:08x})")
        for insn in instructions:
            print(f"{insn.address:08x}  {insn.bytes.hex():<26}  "
                  f"{insn.mnemonic} {insn.op_str}".rstrip())


if __name__ == "__main__":
    main()
