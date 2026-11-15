# -*- coding: utf-8 -*-
"""E-0234 渲染带终批·机械复核探针（2026-11-15 取证班·n 轮）。

输入：evidence/raw/out-*e0234n-*.json + 原档 alpha ref 表零桥直读。
断言面：n 轮五定谳——alpha ref 表/D3D 雾门与包装族/字节×scale 色转换/
"Gfx NoFog" 注册表门/D3D 纹理级 setter（vt+0x104+0x1348·0x134c 脏域）。
双跑同哈希纪律循 E-0150。
"""
import json
import glob
import hashlib
import os
import struct
import sys

DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
HERE = os.path.dirname(os.path.abspath(__file__))
RAWS = os.path.join(HERE, "..", "raw")
SUMM = os.path.join(HERE, "..", "summaries", "e0234-d3dwrap.txt")
DLL = os.path.join(HERE, "..", "..", "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

CHECKS = []
LINES = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    LINES.append(("PASS" if cond else "FAIL") + f": {name}" + (f" {detail}" if detail else ""))
    if not cond:
        print(f"FAIL: {name} {detail}")


def main():
    bodies = {}
    for path in sorted(glob.glob(os.path.join(RAWS, "out-*e0234n-*.json"))):
        d = json.load(open(path, encoding="utf-8"))
        for r in d.get("results", []):
            res = r.get("result")
            if not isinstance(res, dict):
                continue
            for c in res.get("content", []):
                try:
                    j = json.loads(c["text"])
                except Exception:
                    continue
                dg = j.get("subject", {}).get("digest", {}).get("sha256", "")
                if dg:
                    check("digest", dg == DIGEST, dg[:16])
                for it in (j.get("normalized_result") or {}).get("items", []) or []:
                    if it.get("status") == "ok":
                        bodies[it.get("address")] = it.get("pseudocode") or ""

    # alpha ref 表（5200=表取值体；DAT_6fb66618 六档 {255,192,4,4,4,4}）。
    pc = bodies.get("0x6f0e5200", "")
    check("fN:5200-table-fetch", "DAT_6fb66618 + param_1 * 4" in pc, pc.replace("\r", "").replace("\n", " ")[:80])
    data = open(DLL, "rb").read()
    check("dll-digest", hashlib.sha256(data).hexdigest() == DIGEST)
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    coff = e_lfanew + 4
    nsec = struct.unpack_from("<H", data, coff + 2)[0]
    opt_size = struct.unpack_from("<H", data, coff + 16)[0]
    opt = coff + 20
    base = struct.unpack_from("<I", data, opt + 28)[0]
    check("dll-image-base", base == 0x6F000000)
    secs = []
    for i in range(nsec):
        s = opt + opt_size + i * 40
        vsize, vaddr, rawsize, rawptr = struct.unpack_from("<IIII", data, s + 8)
        secs.append((vaddr, vsize, rawptr, rawsize))
    def rd(va, n):
        rva = va - base
        for vaddr, vsize, rawptr, rawsize in secs:
            if vaddr <= rva < vaddr + max(vsize, rawsize):
                off = rawptr + (rva - vaddr)
                return [struct.unpack_from("<I", data, off + i * 4)[0] for i in range(n)]
        return None
    check("fN:alpha-ref-table", rd(0x6FB66618, 6) == [255, 192, 4, 4, 4, 4],
          str(rd(0x6FB66618, 6)))

    # D3D 包装族：雾门 0x1002/字节×scale 色转换/NoFog 注册表门/纹理级 setter。
    pc = bodies.get("0x6f0eef40", "")
    check("fN:eef40-fog-gate", "in_DX == 0x1002" in pc)
    pc = bodies.get("0x6f0f01e0", "")
    check("fN:f01e0-byte-scale", "(float)in_EDX[2] * param_1" in pc and "in_EDX[1] * param_1" in pc,
          "字节×scale 归一（GL 1/255 对偶）")
    pc = bodies.get("0x6f0eefd0", "")
    check("fN:efd0-nofog-reg", 'Ordinal_423("Warcraft III","Gfx NoFog"' in pc,
          "Storm#423 族注册表门（E-0138 交叉）")
    pc = bodies.get("0x6f0ef460", "")
    check("fN:ef460-stage-setter", "0x1348 + param_1 * 8" in pc and "0x134c + param_1 * 8" in pc
          and "+ 0x104))" in pc and "0x584" in pc,
          "vt+0x104 SetTextureStageState+脏域（[0x584] 设备=E-0226）")
    pc = bodies.get("0x6f0f0120", "")
    check("fN:f0120-wrap", "FUN_6f0eefa0" in pc and "!= 0)" in pc)
    pc = bodies.get("0x6f0e5220", "")
    check("fN:5220-unit-dirty", "in_ECX" in pc and len(pc.splitlines()) <= 30,
          "纹理单元暂存脏检查（eb230 前置）")

    ok = all(c for _, c, _ in CHECKS)
    LINES.append(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(c for _, c, _ in CHECKS)}/{len(CHECKS)}")
    if "--summary" in sys.argv:
        open(SUMM, "w", encoding="utf-8", newline="\n").write("\n".join(LINES) + "\n")
    print(LINES[-1])
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
