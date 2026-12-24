"""E-0336 creation-time CAbilityRoot dispatch and unit sequence selection, v1."""
from contextlib import ExitStack
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory

from probe_e0130_mpq_effective import Arch
from probe_e0302_keyrange_corpus import chunks, parse_geoa, rng
from probe_e0308_hero_static import parse_slk
from probe_e0332_unitanim_static import Bin, wordtable_static
from probe_e0332_unitanim_corpus import CHAIN, name_ids, parse_mdx, ref_match_ce0

ROOT = Path(__file__).resolve().parents[2]
GAME = ROOT / "testdata/WarcraftIIIFrozenThrone"
MAP = ROOT / "testdata/DotA v6.83d.w3x"


def inspect_engine(b):
    print("CAbilityRoot", b.vtable_of(0x6F9AAAD0 + 0x80))
    for offset in (0x1C, 0x80):
        print("vtable +%02x -> %08x" % (offset, b.u32(0x6F9AAAD0 + offset)))
    print("delimiters", repr(b.cstr(0x6F9B7C08)))
    for va, size in [(0x6F66D3A8, 0x43), (0x6F454EFB, 4), (0x6F456918, 31),
                     (0x6F456CD0, 16), (0x6F3FD0B0, 6), (0x6F3FE74A, 5),
                     (0x6F4192B3, 63), (0x6F630F45, 14)]:
        print("%08x" % va, b.read(va, size).hex())
        for addr, instruction in b.disasm(va, size, False):
            print("  %08x %s" % (addr, instruction))


def inspect_archives(arcs, b):
    def read(name):
        key = name.encode("ascii")
        for source, arc in arcs:
            if arc.find_neutral(key) is not None:
                data, err = arc.read_file(key)
                assert not err, (name, err)
                print(source, name, len(data), sha256(data).hexdigest())
                return data
        raise KeyError(name)

    def fields(table, keys, cols):
        rows = parse_slk(read(table + ".slk"))
        for key in keys:
            print(key, [(col, rows[key][col]) for col in cols])

    units = "e00R e011 e00S e019 u00M".split()
    fields(r"Units\UnitUI", units, ["file", "modelScale", "uberSplat", "buildingShadow"])
    fields(r"Units\UnitAbilities", units + ["etrp", "eaoe"], ["abilList"])
    fields(r"Units\AbilityData", ["Aro1", "Aro2"], ["code"])
    fields(r"Splats\UberSplatData", ["ESMA"], ["Scale", "BirthTime", "Decay"])
    model = read(r"Buildings\NightElf\AncientProtector\AncientProtector.mdx")
    words = {b.cstr(a).lower(): i for i, a, _ in wordtable_static(b)[0]}
    seqs = parse_mdx(model)[1]
    ids = [sorted(name_ids(s["name"], words)) for s in seqs]
    for i, s in enumerate(seqs):
        print(i, s["name"], s["start"], s["end"], ids[i])
    for tags in ([4], [4, 11]):
        print("match", tags, ref_match_ce0(ids, tags, 0))
    geoa = parse_geoa(next(data for tag, data in chunks(model) if tag == "GEOA"))
    for rec in geoa:
        if rec["gid"] not in (5, 6, 7, 12):
            continue
        lt, global_id, keys = rec["kgao"]
        for i in (0, 11):
            lo, hi = rng(keys, seqs[i]["start"], seqs[i]["end"], True)
            print("KGAO", rec["gid"], lt, global_id, "seq", i, "keys", keys[lo:hi])


def main():
    print("probe_e0336_root.py v1")
    for path in [GAME / "War3.exe", GAME / "Game.dll", MAP]:
        print(path.name, sha256(path.read_bytes()).hexdigest())
    b = Bin(GAME / "Game.dll")
    inspect_engine(b)
    blob = MAP.read_bytes()
    assert blob[512:516] == b"MPQ\x1a"
    local = ROOT / ".local"
    local.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=local) as td, ExitStack() as stack:
        sliced = Path(td) / MAP.name
        sliced.write_bytes(blob[512:])
        archives = []
        for path in [sliced] + [GAME / n for n in CHAIN]:
            arc = Arch(path.name, 0, str(path))
            stack.callback(arc.f.close)
            archives.append((path.name, arc))
        inspect_archives(archives, b)


if __name__ == "__main__":
    main()
