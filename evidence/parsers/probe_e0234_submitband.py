# -*- coding: utf-8 -*-
"""E-0234 渲染提交带残项班·机械复核探针（2026-11-15 取证班·g..j 轮）。

输入：evidence/raw/out-*e0234{g,h,i,j}-*.json 四份（共享驱动热桥 game127 会话
产物）+ 原档 Game.dll 直读段（TD/CHD/vtable 邻域零桥自证）。
断言面：四事实——
  A 提交原语族=CGxDevice 虚槽薄包装（双计数器 6fbc543c/6fbc5440 配对 +
     槽 0x68/0x6c/0x70/0x74/0x78/0x98 尾跳形；3670 asm=JMP [EAX+0x78]）
  B 6f7712e0=__ftol2（double→i64 CRT 原语：i64 界值+无效路径 0x8000…）
  C 0x6fa7401c=TSHashTable<FONTHASHOBJ,HASHKEY_STR> RTTI COL（非 thunk；
     TD/CHD/vtable[-1] 零桥直读自证）
  D 管理器读方消费面（6f0e2da0 七体/6f0e7370 三体 caller 集）
双跑同哈希纪律循 E-0150/rendertail。

用法：python -I evidence/parsers/probe_e0234_submitband.py [--summary]
退出码 0=全过；--summary 写 summaries/e0234-submitband.txt。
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
SUMM = os.path.join(HERE, "..", "summaries", "e0234-submitband.txt")
DLL = os.path.join(HERE, "..", "..", "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

CHECKS = []
LINES = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    LINES.append(("PASS" if cond else "FAIL") + f": {name}" + (f" {detail}" if detail else ""))
    if not cond:
        print(f"FAIL: {name} {detail}")


def load_calls():
    """raw 文件名后缀 -> {(tag, tool): [normalized_result…]}（digest 溯源门）。"""
    out = {}
    for path in sorted(glob.glob(os.path.join(RAWS, "out-*e0234[g-j]*.json"))):
        tag = os.path.basename(path).split("-")[2]  # e0234g..j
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
                nr = j.get("normalized_result", j)
                subj = j.get("subject", {})
                dg = subj.get("digest", {}).get("sha256", "")
                if dg:
                    check(f"{tag}:subject-digest", dg == DIGEST, dg[:16])
                out.setdefault((tag, r["call"]["tool"]), []).append((j, nr))
    return out


def va2off_factory():
    data = open(DLL, "rb").read()
    check("dll-digest", hashlib.sha256(data).hexdigest() == DIGEST, "Game.dll sha256")
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    coff = e_lfanew + 4
    nsec = struct.unpack_from("<H", data, coff + 2)[0]
    opt_size = struct.unpack_from("<H", data, coff + 16)[0]
    opt = coff + 20
    base = struct.unpack_from("<I", data, opt + 28)[0]
    check("dll-image-base", base == 0x6F000000, hex(base))
    secs = []
    for i in range(nsec):
        s = opt + opt_size + i * 40
        vsize, vaddr, rawsize, rawptr = struct.unpack_from("<IIII", data, s + 8)
        secs.append((vaddr, vsize, rawptr, rawsize))
    return data, base, secs


def va2off(data, base, secs, va):
    rva = va - base
    for vaddr, vsize, rawptr, rawsize in secs:
        if vaddr <= rva < vaddr + max(vsize, rawsize):
            return rawptr + (rva - vaddr)
    return None


def main():
    data_calls = load_calls()

    def bodies(tags):
        out = {}
        for tag in tags:
            for _, nr in data_calls.get((tag, "batch_decompile"), []):
                for it in nr.get("items", []):
                    p = it.get("procedure", {})
                    nm = p.get("name") if isinstance(p, dict) else None
                    if nm and it.get("status") == "ok":
                        out[nm] = it.get("pseudocode") or ""
        return out

    B = bodies(["e0234g", "e0234j"])

    # ── 事实A：提交原语族=设备虚槽薄包装（未决 a 收口） ──
    pc = B.get("FUN_6f0e35b0", "")
    check("fA:35b0-inc-543c", "_DAT_6fbc543c + 1" in pc.replace("  ", " "))
    check("fA:35b0-slot-68", "+ 0x68" in pc and "DAT_6fbc5420" in pc)
    pc = B.get("FUN_6f0e3670", "")
    check("fA:3670-dec-543c", "_DAT_6fbc543c + -1" in pc.replace("  ", " "))
    check("fA:3670-slot-78", "+ 0x78" in pc)
    pc = B.get("FUN_6f0e3550", "")
    check("fA:3550-inc-5440", "_DAT_6fbc5440 + 1" in pc.replace("  ", " "))
    check("fA:3550-slot-6c", "+ 0x6c" in pc)
    pc = B.get("FUN_6f0e3540", "")
    check("fA:3540-slot-70", "+ 0x70" in pc and "543c" not in pc and "5440" not in pc)
    pc = B.get("FUN_6f0e3640", "")
    check("fA:3640-dec-5440", "_DAT_6fbc5440 + -1" in pc.replace("  ", " "))
    check("fA:3640-slot-74", "+ 0x74" in pc)
    pc = B.get("FUN_6f0e3520", "")
    check("fA:3520-triple", all(f"FUN_6f{x}" in pc for x in ("0e3550", "0e3540", "0e3640")))
    pc = B.get("FUN_6f0e34b0", "")
    check("fA:34b0-slot-98", "+ 0x98" in pc)
    pc = B.get("FUN_6f0e1380", "")
    check("fA:1380-loop-8", "iVar1 = 8" in pc and "FUN_6f0e11d0" in pc)
    pc = B.get("FUN_6f0e11d0", "")
    check("fA:11d0-gate", "in_ECX[2]" in pc and "FUN_6f0e38a0(0,0x100,0x100)" in pc.replace(" ", ""))
    # asm：3670 尾跳形（计数器 DEC + JMP 槽 0x78）。
    asm = ""
    for _, nr in data_calls.get(("e0234j", "procedure_assembly"), []):
        asm += nr if isinstance(nr, str) else json.dumps(nr)
    check("fA:3670-asm-dec", "DEC dword ptr [0x6fbc543c]" in asm)
    check("fA:3670-asm-jmp", "JMP dword ptr [EAX + 0x78]" in asm)
    check("fA:3670-asm-ecx-load", "MOV ECX, dword ptr [0x6fbc5420]" in asm)

    # ── 事实B：6f7712e0=__ftol2 CRT 原语（未决 c 收口） ──
    pc = B.get("FUN_6f7712e0", "")
    check("fB:ftol2-i64-bound", "9.223372036854776e+18" in pc)
    check("fB:ftol2-invalid-path", "0x8000000000000000" in pc and "FUN_6f77147d" in pc)
    check("fB:ftol2-xmm0-in", "in_XMM0" in pc and "0x433" in pc)

    # ── 事实C：0x6fa7401c=TSHashTable<FONTHASHOBJ,HASHKEY_STR> COL（未决 d 收口） ──
    rb_hex = None
    an = ""
    for j, nr in data_calls.get(("e0234i", "read_bytes"), []):
        rb_hex = nr.get("bytes_hex")
    for j, nr in data_calls.get(("e0234i", "address_name"), []):
        an = nr if isinstance(nr, str) else ""
    check("fC:name-col", "TSHashTable<FONTHASHOBJ,HASHKEY_STR>" in an and
          "Complete_Object_Locator" in an, an[:60])
    expect_hex = ("000000000000000000000000" + "1817b86f" + "3040a76f" +
                  "0000000000000000" + "01000000")
    check("fC:bytes32", rb_hex == expect_hex, (rb_hex or "")[:40])
    # 零桥直读自证：TD 名/CHD/vtable 邻域。
    data, base, secs = va2off_factory()
    td = va2off(data, base, secs, 0x6FB81718)
    end = data.index(b"\x00", td + 8)
    td_name = data[td + 8:end].decode("ascii", "replace")
    check("fC:td-name", td_name == ".?AV?$TSHashTable@UFONTHASHOBJ@@VHASHKEY_STR@@@@", td_name)
    chd = va2off(data, base, secs, 0x6FA74030)
    sig, attr, nb, pbca = struct.unpack_from("<IIII", data, chd)
    check("fC:chd-shape", (sig, attr, nb, pbca) == (0, 0, 1, 0x6FA74040),
          f"{sig:x},{attr:x},{nb},{pbca:x}")
    vts = [struct.unpack_from("<I", data, va2off(data, base, secs, 0x6F9645DC + i * 4))[0]
           for i in range(9)]
    check("fC:vt-dual-table", vts[:4] == [0x6F17E710, 0x6F17EDB0, 0x6F0E1CF0, 0x6FA7401C] and
          vts[4:8] == [0x6F17EDD0, 0x6F17EE00, 0x6F17E660, 0x6F17E980], ",".join(hex(v) for v in vts[:8]))
    key_off = va2off(data, base, secs, 0x6F9645FC)
    check("fC:vt-tail-keyfmt", data[key_off:key_off + 8] == b"%s-%d-%f",
          data[key_off:key_off + 8].decode("ascii", "replace"))

    # ── 事实D：管理器读方消费面（未决 b 收窄） ──
    exp_da0 = {"0x6f0d1270", "0x6f0d9060", "0x6f0da870", "0x6f13a9b0",
               "0x6f196d20", "0x6f2902c0", "0x6f394700"}
    exp_7370 = {"0x6f0e3ab0", "0x6f0ecde0", "0x6f0f0a90"}
    got = {}
    for j, nr in data_calls.get(("e0234h", "get_call_graph"), []):
        root = j["parameters"]["address"]
        l0 = nr["graph"]["0"][0]
        got[root] = set(l0["calls"])
    check("fD:2da0-callers", got.get("0x6f0e2da0") == exp_da0,
          ",".join(sorted(got.get("0x6f0e2da0", set()))))
    check("fD:7370-callers", got.get("0x6f0e7370") == exp_7370,
          ",".join(sorted(got.get("0x6f0e7370", set()))))

    ok = all(c for _, c, _ in CHECKS)
    LINES.append(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(c for _, c, _ in CHECKS)}/{len(CHECKS)}")
    if "--summary" in sys.argv:
        open(SUMM, "w", encoding="utf-8", newline="\n").write("\n".join(LINES) + "\n")
    print(LINES[-1])
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
