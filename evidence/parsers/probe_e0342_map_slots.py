"""Verify the E-0342 N replay excerpt and the two exact map resources."""

import argparse
from contextlib import ExitStack
import hashlib
from pathlib import Path
import re
import runpy
import struct
import tempfile
import zlib


ROOT = Path(__file__).resolve().parents[2]
PARSERS = ROOT / "evidence/parsers"
EXCERPT = ROOT / "evidence/experiments/e0342n-dota-replay-start.hex"
SUMMARY = ROOT / "evidence/summaries/e0342n-map-slots.txt"
DOTA = ROOT / "testdata/DotA v6.83d.w3x"
TEMPLE = "(4)LostTemple.w3m"
REPLAY_SHA = "9f8e5448d777c16480866528655f1a98c113a81cc3868172aadd484bbcd7336f"
IDENTITIES = {
    "War3.exe": "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2",
    "Game.dll": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
    "War3x.mpq": "511889af46359e9c01dd421c1d61818f0d5ea320f016cd281ef22e68d8bbd5da",
    TEMPLE: "fc476d972232a61c47f3055da86c2ef65456d7c6cb8e4ab6d81e1551cfc3e7ca",
    DOTA.name: "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c",
}
EXTENSIONS = ("w3e", "wpm", "doo", "w3u", "w3b", "w3d", "w3a", "w3q")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def fold16(crc):
    return (crc ^ (crc >> 16)) & 0xffff


def replay_excerpt(path, length):
    raw = path.read_bytes()
    assert sha(raw) == REPLAY_SHA, "replay identity"
    assert raw[:0x1c] == b"Warcraft III recorded game\x1a\0"
    assert struct.unpack_from("<III", raw, 0x1c) == (0x44, len(raw), 1)
    assert struct.unpack_from("<II", raw, 0x34) == (0x1b, 0x800017ab)
    assert zlib.crc32(raw[:0x40] + bytes(4)) == struct.unpack_from("<I", raw, 0x40)[0]
    csize, size, checksums = struct.unpack_from("<HHI", raw, 0x44)
    assert 0 < csize < size == 8192
    assert fold16(zlib.crc32(raw[0x44:0x48] + bytes(4))) == checksums & 0xffff
    block = raw[0x4c:0x4c + csize]
    assert fold16(zlib.crc32(block)) == checksums >> 16
    unpacked = zlib.decompressobj(-15).decompress(block[2:], size + 1)
    assert len(unpacked) == size
    return unpacked[:length]


def replay_rows(prefix):
    walk = runpy.run_path(str(PARSERS / "e0219h-typed-walk.py"))
    reader = walk["Store"](prefix)
    rows = [walk["read_record"](reader) for _ in range(5)]
    assert [record[0] for record in rows] == [0x10, 0x19, 0x1a, 0x1b, 0x1c]
    assert reader.p == len(prefix)
    _, offset, length = rows[1]
    wire_size = struct.unpack_from("<H", prefix, offset + 1)[0]
    band = prefix[offset + 3:offset + length]
    assert len(band) == wire_size == 1 + band[0] * 9 + 6
    assert band[0] == band[-1] == 10
    create = walk["Store"](prefix[1:offset])
    assert (create.dword(), create.byte()) == (1, 1)
    create.cstr(16)
    create.blob_u8(8)
    create.cstr(32)
    create.cstr(16)
    encoded = create.cstr(128)[:-1]
    tail = (create.dword(), create.dword(), create.dword())
    assert create.p == offset - 1
    stat = bytearray()
    for start in range(0, len(encoded), 8):
        mask = encoded[start]
        for index, value in enumerate(encoded[start + 1:start + 8]):
            stat.append(value if mask & (2 << index) else (value - 1) & 0xff)
    speed, flags, width, height, rotate = struct.unpack_from("<BIHHI", stat)
    map_name, _, extra = stat[13:].split(b"\0", 2)
    assert map_name == b"Maps\\DotA v6.83d.w3x" and len(extra) == 21
    assert all(prefix[start + 1:start + size] == b"\x01\x00\x00\x00"
               for _, start, size in rows[2:])
    lines = [
        f"LastReplay.w3g sha256={REPLAY_SHA} decompressed-prefix sha256={sha(prefix)} bytes={len(prefix)}",
        f"record offsets (type, offset, total bytes)={rows}",
        f"stat path={map_name.decode()} speed={speed} flags=0x{flags:x} size={width}x{height}",
        f"stat rotate=0x{rotate:08x} sha1={extra[1:].hex()} game-create tail={tail}",
        f"0x19 band size={wire_size} count={band[0]} band={band.hex()}",
    ]
    for index in range(band[0]):
        record = band[1 + index * 9:1 + (index + 1) * 9]
        lines.append(f"  record[{index}] {record.hex()}")
    lines.append(f"  tail={band[-6:].hex()}")
    return lines, (rotate, bytes(extra[1:]))


def read_archive(archive, name):
    data, error = archive.read_file(name)
    assert error in (None, "MISSING"), (archive.label, name, error)
    return data


def map_rows(install, replay_checksums, scratch):
    metadata = runpy.run_path(str(PARSERS / "e0212d15-parse-w3e-w3i.py"))
    archive = metadata["Arch"]
    lines = []
    with ExitStack() as stack:
        stores = [archive(name, 0, install / name) for name in
                  ("War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq")]
        for store in stores:
            stack.enter_context(store.f)
        temple = read_archive(stores[2], TEMPLE.encode("ascii"))
        for name, blob in ((TEMPLE, temple), (DOTA.name, DOTA.read_bytes())):
            assert sha(blob) == IDENTITIES[name] and blob.startswith(b"HM3W")
            with tempfile.TemporaryDirectory(dir=scratch) as folder:
                path = Path(folder) / "map.mpq"
                path.write_bytes(blob[0x200:])
                inner = archive(name, 0, path)
                with inner.f:
                    lines.extend(map_resource_rows(inner, stores, name, blob, metadata,
                                                   replay_checksums))
    return lines


def map_resource_rows(inner, stores, name, blob, metadata, replay_checksums):
    w3i = read_archive(inner, b"war3map.w3i")
    info = metadata["parse_w3i"](w3i)
    signed_index, = struct.unpack("<i", struct.pack("<I", info["u32_448"]))
    title = blob[8:blob.index(0, 8)].decode("ascii")
    width, height = info["pre_408"]
    lines = [
        f"{name} sha256={sha(blob)} bytes={len(blob)} HM3W title={title}",
        f"  war3map.w3i sha256={sha(w3i)} bytes={len(w3i)} consumed={info['end']}",
        f"  version={info['version']} flags=0x{info['flags']:x} size={width}x{height}",
        f"  loading index={signed_index} model={info.get('cstr_44c')!r}",
        f"  player (id,type,race,fixed start)={[(p['a'], p['b'], p['c'], p['d']) for p in info['players']]}",
        f"  force masks={','.join(f'{p['b']:08x}' for p in info['forces'])}",
    ]
    scripts = []
    for script in (b"common.j", b"blizzard.j", b"war3map.j"):
        for member in (script, b"scripts\\" + script):
            hit = next(((a.label, b) for a in (inner, *stores)
                        if (b := read_archive(a, member)) is not None), None)
            if hit:
                source, data = hit
                lines.append(f"  {script.decode()} source={source}:{member.decode()} sha256={sha(data)}")
                scripts.append(data)
                break
        else:
            raise ValueError(f"Missing {script!r} for {name}")
    common, blizzard, script = scripts
    checksum_word = 0x03f1379e
    rotate = rol3(rol3(file_acc(common) ^ file_acc(blizzard)) ^ checksum_word)
    rotate = rol3(rotate ^ file_acc(script))
    digest = hashlib.sha1(common + blizzard + struct.pack("<I", checksum_word) + script)
    present = []
    for extension in EXTENSIONS:
        member = "war3map." + extension
        data = read_archive(inner, member.encode())
        if data is not None:
            digest.update(data)
            rotate = rol3(rotate ^ file_acc(data))
            present.append(f"{member}={sha(data)}")
    if name == DOTA.name:
        assert (rotate, digest.digest()) == replay_checksums, "DotA map descriptor checksums"
    lines.append(f"  descriptor rotate=0x{rotate:08x} SHA-1={digest.hexdigest()}")
    lines.append(f"  map members={','.join(present)}")
    lines.extend(script_rows(script))
    return lines


def rol3(value):
    return ((value << 3) | (value >> 29)) & 0xffffffff


def file_acc(data):
    limit = len(data) & ~3
    value = 0
    for (word,) in struct.iter_unpack("<I", memoryview(data)[:limit]):
        value = rol3(value ^ word)
    for byte in data[limit:]:
        value = rol3(value ^ byte)
    return value


def script_rows(script):
    lines = ["  Script declarations (resources):"]
    wanted = {b"config", b"InitCustomPlayerSlots", b"InitCustomTeams"}
    current = None
    controllers = []
    teams = []
    for lineno, line in enumerate(script.splitlines(), start=1):
        start = re.match(rb"function (\w+) takes", line)
        if start and start[1] in wanted:
            current = start[1].decode("ascii")
            lines.append(f"  line {lineno}: {current}")
        elif line == b"endfunction" and current:
            lines.append(f"    last line {lineno}, controller setters={controllers}, team setters={teams}")
            current = None
            controllers, teams = [], []
        elif current:
            controller = re.search(rb"SetPlayerController\(\s*Player\((\d+)\),\s*(\w+)", line)
            team = re.search(rb"SetPlayerTeam\(\s*Player\((\d+)\),\s*(\d+)", line)
            setup = re.search(rb"call (SetPlayers|SetTeams)\(\s*(\d+)|call (InitCustom\w+)\(", line)
            if controller:
                controllers.append((int(controller[1]), controller[2].decode("ascii")))
            if team:
                teams.append((int(team[1]), int(team[2])))
            if setup:
                lines.append(f"    line {lineno}: {line.strip().decode('ascii')}")
    return lines


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--install", type=Path, default=ROOT / "testdata/WarcraftIIIFrozenThrone")
    cli.add_argument("--replay", type=Path, help="verify the excerpt against the original local file")
    mode = cli.add_mutually_exclusive_group(required=True)
    mode.add_argument("--write", action="store_true")
    mode.add_argument("--check", action="store_true")
    args = cli.parse_args()
    for name in ("War3.exe", "Game.dll", "War3x.mpq"):
        with (args.install / name).open("rb") as stream:
            assert hashlib.file_digest(stream, "sha256").hexdigest() == IDENTITIES[name], name
    prefix = bytes.fromhex(EXCERPT.read_text(encoding="ascii"))
    if args.replay:
        assert replay_excerpt(args.replay, len(prefix)) == prefix, "replay excerpt differs"
    replay, checksums = replay_rows(prefix)
    scratch = ROOT / ".local/local-match-start-20261229"
    scratch.mkdir(parents=True, exist_ok=True)
    lines = ["# E-0342 N: map resources and historical replay", "", *replay, "",
             *map_rows(args.install, checksums, scratch)]
    result = ("\n".join(lines) + "\n").encode("utf-8")
    if args.write:
        SUMMARY.write_bytes(result)
    else:
        assert result == SUMMARY.read_bytes(), "summary differs"
    print(f"{'WROTE' if args.write else 'CHECK OK'} {SUMMARY.name} sha256={sha(result)}")


if __name__ == "__main__":
    main()
