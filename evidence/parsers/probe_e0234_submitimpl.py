# -*- coding: utf-8 -*-
"""E-0234 提交带实现面班·机械复核探针（2026-11-15 取证班·k..l 轮）。

输入：evidence/raw/out-*e0234{k,l}-*.json 两份 + 原档三表零桥直读
（图元除数 DAT_6fb665e8/退化减 DAT_6fb66600/GL 枚举 DAT_6fb66d8c）。
断言面：五定谳——
  E 基类统计累加器（槽 26/27/28 基表体：+0x5c/+0x74·+0x78/+0x60·+0x64）
  F GL 绘制站（槽 27 暂存 0xbc0/0xbc4/0xbc8；槽 28=glDrawElements
    （mode 表索引+0x1403+条件 glFinish）；槽 30 条件回调 6fbc5e00）
  G D3D 绘制站（槽 28=[this+0x584] vt+0x128*…=DrawIndexedPrimitive 域）
  H 图元计数公式（5b70=count/div−sub；三表值域锚）
  I predraw 双后端五连链同构（尾步共享 6f0e54f0）+渲染态单元中继 3890
双跑同哈希纪律循 E-0150。

用法：python -I evidence/parsers/probe_e0234_submitimpl.py [--summary]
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
SUMM = os.path.join(HERE, "..", "summaries", "e0234-submitimpl.txt")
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
    for path in sorted(glob.glob(os.path.join(RAWS, "out-*e0234[k-l]*.json"))):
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
                        # 按地址键（thunk 同名碰撞规避；名前缀 thunk_/FUN_ 由
                        # 断言面各自处理）。
                        bodies[it.get("address")] = it.get("pseudocode") or ""

    # ── E 基类统计累加器 ──
    pc = bodies.get("0x6f0e5bc0", "")
    flat = pc.replace("\r", "").replace("\n", "")
    check("fE:26-base-acc", "in_ECX + 0x5c) = *(int *)(in_ECX + 0x5c) + param_1" in flat)
    pc = bodies.get("0x6f0e5bd0", "")
    check("fE:27-base-store", "+ 0x74) = param_1" in pc and "+ 0x78) = param_2" in pc)
    pc = bodies.get("0x6f0e5ba0", "")
    flat = pc.replace("\r", "").replace("\n", "")
    check("fE:28-base-prim", "FUN_6f0e5b70" in pc and "+ 0x60" in pc and
          "+ 100) + 1" in flat)
    check("fE:29-30-noop", bodies.get("0x6f0e5c30", "").count("return") == 1 and
          bodies.get("0x6f0e5c50", "").count("return") == 1)

    # ── F GL 绘制站 ──
    pc = bodies.get("0x6f0f18d0", "")
    check("fF:gl27-stage", "+ 0xbc4) = param_2" in pc and "+ 0xbc0) = param_1" in pc
          and "+ 0xbc8) = param_3" in pc and "FUN_6f0e5bd0" in pc)
    pc = bodies.get("0x6f0f1750", "")
    check("fF:gl28-drawelements", "glDrawElements" in pc and "DAT_6fb66d8c" in pc
          and "0x1403" in pc and "FUN_6f0eaa30" in pc and "FUN_6f0e5ba0" in pc)
    check("fF:gl28-finish-gate", "0x504) & 0x20" in pc and "glFinish" in pc)
    pc = bodies.get("0x6f0f1b60", "")
    check("fF:gl30-callback", "DAT_6fbc5df8" in pc and "_DAT_6fbc5e00" in pc)
    pc = bodies.get("0x6f0f17a0", "")
    check("fF:gl26-flush", "FUN_6f0e5bc0" in pc and "0xb88" in pc and "FUN_6f0d3620" in pc)

    # ── G D3D 绘制站 ──
    pc = bodies.get("0x6f0ee9f0", "")
    check("fG:d3d28-dip", "FUN_6f0ef910" in pc and "0x584" in pc and "+ 0x148" in pc
          and "FUN_6f0e5ba0" in pc)
    check("fG:d3d28-714-718", "0x714" in pc and "0x718" in pc)
    check("fG:d3d29-30-thunks", "thunk_FUN_6f0e5c30" in bodies.get("0x6f0eeda0", "")
          and "thunk_FUN_6f0e5c50" in bodies.get("0x6f0eeea0", ""))
    pc = bodies.get("0x6f0f1a30", "")
    check("fG:gl29-thunk", "thunk_FUN_6f0e5c30" in pc)

    # ── H 图元计数公式+三表（零桥直读） ──
    pc = bodies.get("0x6f0e5b70", "")
    check("fH:formula", "DAT_6fb665e8" in pc and "DAT_6fb66600" in pc and
          "param_2 / " in pc.replace("  ", " ") and "return param_2 - " in pc)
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
                return [struct.unpack_from("<i", data, off + i * 4)[0] for i in range(n)]
        return None
    check("fH:div-table", rd(0x6FB665E8, 6) == [1, 2, 1, 3, 1, 1], str(rd(0x6FB665E8, 6)))
    check("fH:sub-table", rd(0x6FB66600, 6) == [0, 0, 1, 0, 2, 2], str(rd(0x6FB66600, 6)))
    check("fH:mode-table", rd(0x6FB66D8C, 7) == [0, 1, 3, 4, 5, 6, 0], str(rd(0x6FB66D8C, 7)))

    # ── I predraw 链+渲染态中继 ──
    pc = bodies.get("0x6f0eaa30", "")
    check("fI:gl-predraw-5", all(f"FUN_6f{x}" in pc for x in
          ("0ead80", "0eac20", "0eaa60", "0eb230", "0e54f0")))
    pc = bodies.get("0x6f0ef910", "")
    check("fI:d3d-predraw-5", all(f"FUN_6f{x}" in pc for x in
          ("0efb60", "0efac0", "0ef940", "0efe30", "0e54f0")))
    pc = bodies.get("0x6f0e3890", "")
    check("fI:state-relay", "FUN_6f0e6bc0" in pc)
    pc = bodies.get("0x6f0d3620", "")
    check("fI:pool-reserve-c3vector", "Ordinal_403" in pc and "6fb7df54" in pc and "FUN_6f0d3560" in pc)

    ok = all(c for _, c, _ in CHECKS)
    LINES.append(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(c for _, c, _ in CHECKS)}/{len(CHECKS)}")
    if "--summary" in sys.argv:
        open(SUMM, "w", encoding="utf-8", newline="\n").write("\n".join(LINES) + "\n")
    print(LINES[-1])
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
