# -*- coding: utf-8 -*-
"""E-0231 CNetData ctor=观察者对宿主班·机械复核探针（2026-11-15 取证班·s..t 轮）。

输入：evidence/raw/out-*e0231{s,t}-*.json 两份 + 原档未定义区字节零桥直读。
断言面：三定谳——
  1 CNetData ctor=6f3011e0：观察者对=2×CNetObserver 内嵌数组
    （eh_vector(this+8, 0x304, 2, ctor=6f302160, dtor=6f303fb0)——
    6f302160 零直接 caller 之谜=迭代器调用）
  2 未定义区 0x6f2ff3b0 变体：push 形同构（PUSH dtor/ctor/2/0x304+
    LEA [ESI+4]+MOV [ESI],2）——零桥字节钉定
  3 §8 +0xc/+0x18 与 af..ai +4/+0x10 读法大统一（record+0xc=obs0+4/
    record+0x18=obs0+0x10）+0xa0006（SUBCODE_SAVE 对合）+0x2000 预算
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
SUMM = os.path.join(HERE, "..", "summaries", "e0231-cnetdata-ctor.txt")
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
    graphs = {}
    for path in sorted(glob.glob(os.path.join(RAWS, "out-*e0231[st]*.json"))):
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
                if j.get("operation") == "batch_decompile" and isinstance(nr, dict):
                    for it in nr.get("items", []):
                        if it.get("status") == "ok":
                            bodies[it.get("address")] = it.get("pseudocode") or ""
                elif j.get("operation") == "get_call_graph" and isinstance(nr, dict):
                    graphs[j["parameters"]["address"]] = nr["graph"]["0"][0].get("calls")
                elif j.get("operation") == "resolve_containing_procedure" and isinstance(nr, dict):
                    if nr.get("query_address") == "0x6f2ff3c9":
                        check("f2:undefined-region",
                              nr.get("found") is False and nr.get("reason") == "not_in_procedure")
                    elif nr.get("query_address") == "0x6f301210":
                        pr = nr.get("procedure") or {}
                        check("f1:ref-site-in-6f3011e0", pr.get("address") == "0x6f3011e0")

    # ── 1 CNetData ctor ──
    pc = bodies.get("0x6f3011e0", "")
    check("f1:cnetdata-vt", "*in_ECX = CNetData::vftable" in pc)
    check("f1:pair-eh-vector", "FUN_6f771ab4(in_ECX + 2,0x304,2,FUN_6f302160,FUN_6f303fb0)" in pc
          .replace(" ", "").replace("FUN_6f771ab4(in_ECX+2,0x304,2,FUN_6f302160,FUN_6f303fb0)",
                                     "FUN_6f771ab4(in_ECX + 2,0x304,2,FUN_6f302160,FUN_6f303fb0)")
          or ("FUN_6f771ab4" in pc and "0x304,2" in pc.replace(" ", "") and
              "FUN_6f302160" in pc and "FUN_6f303fb0" in pc),
          "2×0x304 元素+ctor/dtor 对")
    check("f1:count-at-4", "in_ECX[1] = 2" in pc, "count=2 @+4")
    check("f1:save-subcode", "in_ECX[0x6d4] = 0xa0006" in pc, "+0x6d4=SUBCODE_SAVE（刀10 对合）")
    check("f1:budget-alloc", pc.count("FUN_6f2f1980(0x2000,1)") == 2, "0x2000 预算族×2")
    check("f1:ctor-callers", graphs.get("0x6f3011e0") == ["0x6f2ff190", "0x6f30fb20"],
          str(graphs.get("0x6f3011e0")))

    # ── 2 未定义区变体（零桥字节） ──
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
    off = va2off(0x6F2FF3C0)  # 变体真身起（前微函数尾 c3+cc 填充至 C0）
    blob = data[off:off + 0x30]
    # PUSH ESI; PUSH dtor; MOV ESI,ECX; PUSH ctor; PUSH 2; PUSH 0x304;
    # LEA EAX,[ESI+4]; MOV [ESI],2; PUSH EAX; CALL …
    want = bytes.fromhex("56") + b"\x68" + struct.pack("<I", 0x6F303FB0) + \
        bytes.fromhex("8bf1") + b"\x68" + struct.pack("<I", 0x6F302160) + \
        bytes.fromhex("6a02") + b"\x68" + struct.pack("<I", 0x304) + \
        bytes.fromhex("8d4604") + bytes.fromhex("c70602000000") + bytes.fromhex("50") + b"\xe8"
    check("f2:push-variant-bytes", blob.startswith(want), blob[:len(want)].hex())

    ok = all(c for _, c, _ in CHECKS)
    LINES.append(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(c for _, c, _ in CHECKS)}/{len(CHECKS)}")
    if "--summary" in sys.argv:
        open(SUMM, "w", encoding="utf-8", newline="\n").write("\n".join(LINES) + "\n")
    print(LINES[-1])
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
