"""Read the pinned GetUnitName wrapper and its DotA Profile input."""

import hashlib
from pathlib import Path
import re
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from probe_e0130_mpq_effective import Arch
from probe_e0318_unit_region import GAME_SHA256, ROOT
from probe_e0318_unit_static import PE, capstone


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    dll = (ROOT / "testdata/WarcraftIIIFrozenThrone/Game.dll").read_bytes()
    digest = hashlib.sha256(dll).hexdigest()
    assert digest == GAME_SHA256
    print(f"Game.dll SHA-256 {digest}; Capstone {capstone.__version__}")
    pe = PE(dll)
    decoder = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    for start, end in [
        (0x6F1E6340, 0x6F1E6363),
        (0x6F326BA0, 0x6F326BCD),
        (0x6F1DA520, 0x6F1DA534),
    ]:
        code = pe.read(start, end - start)
        instructions = list(decoder.disasm(code, start))
        assert sum(insn.size for insn in instructions) == len(code)
        print()
        for insn in instructions:
            print(f"{insn.address:08x} {insn.bytes.hex():<16} {insn.mnemonic} {insn.op_str}".rstrip())
    for addr in (0x6F98ACF8, 0x6F9882DC):
        print(f"{addr:08x} {pe.read(addr, 32).split(bytes(1), 1)[0]!r}")

    map_bytes = (ROOT / "testdata/DotA v6.83d.w3x").read_bytes()
    digest = hashlib.sha256(map_bytes).hexdigest()
    assert digest == "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c"
    assert map_bytes[0x200:0x204] == b"MPQ\x1a"
    print(f"\nDotA v6.83d.w3x SHA-256 {digest}; MPQ @ 0x200")
    with tempfile.TemporaryDirectory() as temp:
        archive = Path(temp) / "dota.mpq"
        archive.write_bytes(map_bytes[0x200:])
        mpq = Arch("dota", 0, archive)
        try:
            member = rb"Units\CampaignUnitStrings.txt"
            profile, err = mpq.read_file(member)
            assert err is None and profile is not None, err
            print(f"{member.decode('ascii')} {len(profile)} bytes SHA-256 {hashlib.sha256(profile).hexdigest()}")
            section = re.search(rb"(?ms)^\[Hmbr\]\r?\n(.*?)(?=^\[|\Z)", profile)
            assert section is not None
            name = re.search(rb"(?m)^Name=(.*?)[\r]*$", section[1])
            assert name is not None and name[1] == b'"Lord of Olympus"'
            print(f"[Hmbr] {name[0].strip().decode('ascii')}")
            _, error = mpq.read_file(b"war3map.w3u")
            print(f"war3map.w3u: {error}")
        finally:
            mpq.close()


if __name__ == "__main__":
    main()
