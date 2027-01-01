#!/usr/bin/env python -I
"""Transcribe world-frame unit model submissions from the pinned Game.dll."""

import runpy
from pathlib import Path


def main():
    here = Path(__file__).resolve().parent
    pe = runpy.run_path(str(here / "e0300-w44e-zero.py"))
    img = pe["load_img"]()
    lines = [f"Game.dll SHA256 {img.sha256}"]
    for entry in (0x6F368E30, 0x6F0CAAE0, 0x6F368E90, 0x6F36F2C0, 0x6F370920):
        pe["dump_body"](img, entry, lines.append)
    path = here.parent / "raw" / "e0313-unit-model-queues.txt"
    path.write_bytes(("\n".join(lines) + "\n").encode("utf-8"))


if __name__ == "__main__":
    main()
