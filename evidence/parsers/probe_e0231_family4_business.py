# -*- coding: utf-8 -*-
"""E-0231 EvtSched 族布局+族4 业务班·机械复核探针（2026-11-16 取证班·z 轮）。

输入：evidence/raw/out-*e0231z-*.json + 原档 6f02efc0 字节零桥解码 +
raw u（步进体在库复读）。
断言面：三定谳——族基址布局（ESI=0x6fbc5fb0 槽+{0x14,0xBC,0x164} 步长
0xA8）/族对模板 0x50 步长/族4=24 位句柄链实体通知域。双跑同哈希循 E-0150。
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
SUMM = os.path.join(HERE, "..", "summaries", "e0231-family4-business.txt")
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
    for path in sorted(glob.glob(os.path.join(RAWS, "out-*e0231z-*.json"))):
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
                nr = j.get("normalized_result")
                items = nr.get("items") if isinstance(nr, dict) else []
                for it in (items or []) if isinstance(items, list) else []:
                    if isinstance(it, dict) and it.get("status") == "ok":
                        bodies[it.get("address")] = it.get("pseudocode") or ""

    # ── 族4 业务体（6f0fa7b0） ──
    pc = bodies.get("0x6f0fa7b0", "")
    check("fZ:24bit-chain", "in_ECX + 0x28" in pc and "0xffffff" in pc
          and "* 8" in pc.replace("uVar6 * 8", "* 8"),
          "per-id 槽头+节点表 stride 8+24 位链（0xffffff 终止）")
    check("fZ:gen-counters", "0xb4) = *(int *)(in_ECX + 0xb4) + 1" in pc and "0x38) != iVar3" in pc,
          "代计数 0xB4+对象代 0x38/0x3c")
    check("fZ:lru-track", "in_ECX + 0xb0) = *(int *)(in_ECX + 0xb0) + -1" in pc
          and "in_ECX + 0xac) = uVar6" in pc, "LRU 对 0xAC/0xB0")
    check("fZ:tag-dispatch", "0x2000000" in pc and "0x1000000" in pc, "8 位 tag 双值分派")

    # ── 族基址布局（6f02efc0 零桥字节） ──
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
    def va2off(va):
        rva = va - base
        for vaddr, vsize, rawptr, rawsize in secs:
            if vaddr <= rva < vaddr + max(vsize, rawsize):
                return rawptr + (rva - vaddr)
        return None
    off = va2off(0x6F02EFC0)
    blob = data[off:off + 0x41]
    check("fZ:esi-global", blob[0x13:0x19] == bytes.fromhex("8b35") +
          struct.pack("<I", 0x6FBC5FB0), "MOV ESI,[0x6fbc5fb0]（四族数组基槽）")
    check("fZ:fam2-off14", blob[0x20:0x23] == bytes.fromhex("8d4e14"), "族2=LEA ECX,[ESI+0x14]")
    check("fZ:fam3-offbc", blob[0x29:0x2F] == bytes.fromhex("8d8e") +
          struct.pack("<I", 0xBC), "族3=LEA ECX,[ESI+0xBC]")
    check("fZ:fam4-off164", blob[0x35:0x3B] == bytes.fromhex("8d8e") +
          struct.pack("<I", 0x164), "族4=LEA ECX,[ESI+0x164]")
    check("fZ:stride-a8", (0xBC - 0x14) == 0xA8 and (0x164 - 0xBC) == 0xA8,
          "族步长恒 0xA8")
    check("fZ:fam1-mgr40", blob[0x0F:0x12] == bytes.fromhex("8b4940"),
          "族1=MOV ECX,[mgr+0x40]（指针字段）")

    ok = all(c for _, c, _ in CHECKS)
    LINES.append(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(c for _, c, _ in CHECKS)}/{len(CHECKS)}")
    if "--summary" in sys.argv:
        open(SUMM, "w", encoding="utf-8", newline="\n").write("\n".join(LINES) + "\n")
    print(LINES[-1])
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
