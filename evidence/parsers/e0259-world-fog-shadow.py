#!/usr/bin/env python -I
"""Transcribe the world fog layout, sight fields, and structure shadow transitions."""

import runpy
from pathlib import Path


def main():
    here = Path(__file__).resolve().parent
    pe = runpy.run_path(str(here / "e0300-w44e-zero.py"))
    img = pe["load_img"]()
    lines = [f"Game.dll SHA256 {img.sha256}"]
    for entry in (
        0x6F017B90, 0x6F232EB0, 0x6F76D960, 0x6F724E60,
        0x6F697FF0, 0x6F696080, 0x6F64D6F0, 0x6F64D710,
        0x6F64D660, 0x6F64D680, 0x6F66B720, 0x6F64E7E0,
        0x6F67C7B0, 0x6F231BB0, 0x6F054060, 0x6F053A90, 0x6F052F30,
        0x6F234620, 0x6F67BE10, 0x6F67BDD0, 0x6F044150,
        0x6F668F40, 0x6F64E750, 0x6F695330, 0x6F68F5E0,
        0x6F335650, 0x6F32DF80, 0x6F66EA60, 0x6F64C1E0,
        0x6F3F82B0, 0x6F46F440, 0x6F419230, 0x6F3DB260,
        0x6F3DB390, 0x6F41BB50, 0x6F67C700,
    ):
        pe["dump_body"](img, entry, lines.append)
    for start, end in (
        (0x6F64EAF0, 0x6F64EB09), (0x6F64F360, 0x6F64F38E),
        (0x6F66C98F, 0x6F66C9C1), (0x6F66CAA0, 0x6F66CAA7),
        (0x6F66D70E, 0x6F66D724), (0x6F234189, 0x6F2341BD),
        (0x6F41B4DF, 0x6F41B4F0), (0x6F673E29, 0x6F673E4E),
    ):
        lines.append(f"== instruction window {start:#x}..{end:#x}")
        offset = img.va2off(start)
        for ins in img.mdd.disasm(img.data[offset:offset + end - start], start):
            lines.append(pe["line_of"](img, ins)[0])
    for state in range(-4, 0):
        target = pe["word"](img, 0x6F67C79C + 4 * (state + 4))
        lines.append(f"structure shadow state {state}: {target:#x}")
    path = here.parent / "raw" / "e0259-world-fog-shadow.txt"
    path.write_bytes(("\n".join(lines) + "\n").encode("utf-8"))


if __name__ == "__main__":
    main()
