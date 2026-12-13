# -*- coding: utf-8 -*-
"""ev32 臂3 第二通道：Game.dll .text disp32 普查（0x17c/0x178/0x1ac/0x19c/0x18c 域）。

问题：ctx+0x17c 覆盖网格指针域有无「绕过 FUN_6f737a70 的直写站」。
方法：capstone 线性反汇编 .text，收集所有含指定 disp32 内存操作数的指令，
按读/写分类。写站（operand.write=1）= 覆盖域写方候选全谱。
与在库 xrefs（e0298 ⑧）+ REA procedure_callers（ev32-b）构成多通道。

用法：python -I ev32_disp17c_census.py <Game.dll> [--write|--check]
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SUMMARY = os.path.join(REPO, "evidence", "summaries", "ev32-disp17c.txt")
DISPS = (0x17C, 0x178, 0x1AC, 0x19C, 0x18C, 0x188)


def sections(data):
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
    optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
    base = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
    tbl = e_lfanew + 24 + optsz
    out = []
    for i in range(nsec):
        s = data[tbl + 40 * i: tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, rawn = struct.unpack_from("<IIII", s, 8)
        out.append((name, base + va, vsize, data[rawn: rawn + rsize], rsize))
    return base, out


def main():
    dll = sys.argv[1]
    data = open(dll, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    _, secs = sections(data)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    lines = []
    lines.append("ev32 arm3 disp32 census (.text linear sweep, capstone 32)")
    lines.append("dll_sha256=%s" % sha)
    hits = {d: [] for d in DISPS}
    insn_count = 0
    for name, sva, vsize, raw, rsize in secs:
        if name != ".text":
            continue
        code = raw[:rsize]
        off = 0
        while off < len(code):
            advanced = False
            for insn in md.disasm(code[off:], sva + off):
                advanced = True
                insn_count += 1
                for op in insn.operands:
                    if op.type == capstone.x86.X86_OP_MEM:
                        d = op.mem.disp & 0xFFFFFFFF
                        if d in hits:
                            hits[d].append((insn.address, insn.mnemonic, insn.op_str,
                                            "W" if op.access & capstone.CS_AC_WRITE else "R"))
                off = insn.address - sva + insn.size
            if not advanced:
                off += 1
    lines.append("insns=%d" % insn_count)
    for d in DISPS:
        rows = hits[d]
        writes = [r for r in rows if r[3] == "W"]
        lines.append("disp_0x%x total=%d write=%d read=%d" % (d, len(rows), len(writes), len(rows) - len(writes)))
        for va, mn, ops, acc in rows:
            lines.append("  %s %s %s %s" % (hex(va), acc, mn, ops))
    digest = hashlib.sha256(("\n".join(lines) + "\n").encode("utf-8")).hexdigest()
    lines.append("assert_digest_sha256=%s" % digest)
    text = "\n".join(lines) + "\n"
    if "--write" in sys.argv:
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("written", SUMMARY)
    print(text)


if __name__ == "__main__":
    main()
