#!/usr/bin/env python -I
"""Transcribe DNC frame and terrain light calls from the pinned Game.dll."""

import runpy
from pathlib import Path


def main():
    here = Path(__file__).resolve().parent
    pe = runpy.run_path(str(here / "e0300-w44e-zero.py"))
    img = pe["load_img"]()
    lines = [f"Game.dll SHA256 {img.sha256}"]
    for entry in (
        0x6F366F10, 0x6F36EA90, 0x6F18ECD0, 0x6F18EE20, 0x6F18F030,
        0x6F1875B0, 0x6F184C00, 0x6F12F500, 0x6F77A370, 0x6F77BA30,
        0x6F3681C0, 0x6F363020, 0x6F185450, 0x6F1331D0, 0x6F357EA0,
        0x6F736980, 0x6F7376E0, 0x6F7377B0, 0x6F737860, 0x6F73A830,
        0x6F726500, 0x6F704950, 0x6F704970,
    ):
        pe["dump_body"](img, entry, lines.append)
    for start, end in (
        (0x6F182300, 0x6F182430), (0x6F363350, 0x6F3633C8),
        (0x6F35F25F, 0x6F35F2BC), (0x6F354411, 0x6F354448),
        (0x6F354570, 0x6F35458D),
    ):
        lines.append(f"== instruction window {start:#x}..{end:#x}")
        offset = img.va2off(start)
        for ins in img.mdd.disasm(img.data[offset:offset + end - start], start):
            lines.append(pe["line_of"](img, ins)[0])
    for index in range(4):
        target = pe["word"](img, 0x6F3633C8 + 4 * index)
        lines.append(f"light group {index}: {target:#x}")
    for index in (1, 11, 12, 13, 14):
        target = pe["word"](img, 0x6F3632D0 + 4 * index)
        lines.append(f"render layer {index}: {target:#x}")
    path = here.parent / "raw" / "e0313-dnc-terrain-frame.txt"
    path.write_bytes(("\n".join(lines) + "\n").encode("utf-8"))


if __name__ == "__main__":
    main()
