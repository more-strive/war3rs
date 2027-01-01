#!/usr/bin/env python -I
"""E-0259 static transcription for the terrain height and CUnit sight inputs."""

import hashlib
import importlib.util
import struct
from pathlib import Path


def main():
    here = Path(__file__).resolve().parent
    spec = importlib.util.spec_from_file_location("zero", here / "e0300-w44e-zero.py")
    zero = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(zero)
    img = zero.load_img()
    shell_hash = zero.sha256_file(zero.DLL.with_name("War3.exe"))
    assert shell_hash == "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"

    lines = [f"Game.dll SHA256 {img.sha256}", f"War3.exe SHA256 {shell_hash}"]
    targets = {0x6f2323c0, 0x6f64e7e0, 0x6f76e620}
    calls = zero.xref_index(img, targets)
    assert calls[0x6f2323c0] == [(0x6f1c8259, "call")]
    assert [site for site, _ in calls[0x6f64e7e0]] == [0x6f234197, 0x6f2346e7, 0x6f66b7a4]
    for target, sites in sorted(calls.items()):
        for site, kind in sites:
            host, _ = zero.site_entry(img, img.va2off(site))
            lines.append(f"{site:#010x} {kind} {target:#010x}, host {host:#010x}")

    operand = struct.pack("<I", 0x6fbec4cc)
    text = img.data[img.traw:img.traw + img.tn]
    refs = [img.tva + i for i in range(len(text)) if text.startswith(operand, i)]
    assert refs == [0x6f016296, 0x6f67c7ca, 0x6f67c7f2, 0x6f67c83b]
    lines.append("0x6fbec4cc .text operand offsets: " + ", ".join(hex(site) for site in refs))

    for entry in (
        0x6f2323c0, 0x6f76e560, 0x6f726900, 0x6f7329d0, 0x6f7654c0, 0x6f7710e0,
        0x6f6a20d0, 0x6f762750, 0x6f016290, 0x6f64d680, 0x6f64d710,
        0x6f672d60, 0x6f672c70, 0x6f673110, 0x6f653170, 0x6f054060,
    ):
        body, _ = zero.dump_body(img, entry, lines.append)
        assert body["ins"] and body["size"] > 0

    raw = ("\n".join(lines) + "\n").encode("utf-8")
    dst = zero.RAW / "e0259-fog-inputs.txt"
    dst.write_bytes(raw)
    print(hashlib.sha256(raw).hexdigest())


if __name__ == "__main__":
    main()
