#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_wsim_ev18_static.py — WSIM-EV18 对局线沿留续取证窗 R272 静态探针

断言机械取自：
  - 本窗 6 job raw（evidence/raw/out-20261212131332-ev18-a-refresh-2m38.json 等 6 件）
  - 在库 raw join（ev17-c CUnit/BII vtable dump / ev17-e1 CUnit resolve 名面）
  - 目标 Game.dll sha256
    e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a

用法：
  python -I evidence/parsers/probe_wsim_ev18_static.py            # 自检
  python -I evidence/parsers/probe_wsim_ev18_static.py --write    # 落摘要
  python -I evidence/parsers/probe_wsim_ev18_static.py --check    # 对摘要核哈希
"""
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW = {
    "a": "out-20261212131332-ev18-a-refresh-2m38.json",
    "a2": "out-20261212131351-ev18-a2-6f676600probe-o4r2.json",
    "a3": "out-20261212131410-ev18-a3-6f359920body-pn3w.json",
    "b1": "out-20261212131334-ev18-b1-genvt-skru.json",
    "b2": "out-20261212131502-ev18-b2-tdjoin-l2mo.json",
    "b3": "out-20261212131547-ev18-b3-genresolve-9hop.json",
    "c": "out-20261212131619-ev18-c-hostbodies-k83w.json",
    "libev17c": "out-20261212122802-ev17-c-cunitvt-8u28.json",
    "libev17e1": "out-20261212123122-ev17-e1-curesolve-0cit.json",
}
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "ev18-20261212.txt")

PASS = 0
FAIL = 0
LINES = []


def check(name, cond, detail=""):
    global PASS, FAIL
    if cond:
        PASS += 1
        LINES.append(f"PASS {name}" + (f" | {detail}" if detail else ""))
    else:
        FAIL += 1
        LINES.append(f"FAIL {name}" + (f" | {detail}" if detail else ""))


def sha256_file(p):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def norm(r):
    sc = r["result"].get("structuredContent")
    nr = sc.get("normalized_result") if isinstance(sc, dict) else None
    if isinstance(nr, str):
        try:
            nr = json.loads(nr)
        except Exception:
            return nr
    return nr


def load_raw(key):
    p = os.path.join(ROOT, "evidence", "raw", RAW[key])
    return json.load(open(p, encoding="utf-8"))


def cm(doc):
    out = {}
    for r in doc["results"]:
        out[(r["call"]["tool"], json.dumps(r["call"].get("args", {}), sort_keys=True))] = r
    return out


def get_cm(m, tool, args):
    r = m.get((tool, json.dumps(args, sort_keys=True)))
    return (None, None) if r is None else (r, norm(r))


def rb(m, addr):
    _, nr = get_cm(m, "read_bytes", {"address": addr, "length": ANY_LEN.get(addr, 32)})
    if nr is None or not isinstance(nr, dict):
        return None
    return bytes.fromhex(nr.get("bytes_hex", "").replace(" ", ""))


ANY_LEN = {}


def asm_lines(m, proc):
    _, nr = get_cm(m, "procedure_assembly", {"procedure": proc})
    t = nr if isinstance(nr, str) else ""
    out = []
    for l in t.split("\n"):
        l = l.strip()
        if ":" in l:
            a, _, rest = l.partition(":")
            try:
                out.append((int(a, 16), rest.strip()))
            except ValueError:
                pass
    return out


def info_of(m, proc):
    _, nr = get_cm(m, "procedure_info", {"procedure": proc})
    return nr if isinstance(nr, dict) else (json.loads(nr) if isinstance(nr, str) else None)


def resolve_map(doc):
    out = {}
    for r in doc["results"]:
        if r["call"]["tool"] != "resolve_containing_procedure":
            continue
        nr = norm(r)
        out[nr["query_address"]] = nr
    return out


def main():
    global PASS, FAIL, ANY_LEN
    dll = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
    check("R0 Game.dll sha256", sha256_file(dll) == DLL_SHA)
    for k, fn in RAW.items():
        p = os.path.join(ROOT, "evidence", "raw", fn)
        check(f"R0 raw {k} 在库", os.path.exists(p), fn)

    # ---- R0 isError 面：ev18-a 恰 4 预期 isError（FUN_6f676600 thunk 拒绝＝定谳一部分），其余零 ----
    a_doc = load_raw("a")
    errs = [(r["call"]["tool"], r["call"]["args"].get("procedure"))
            for r in a_doc["results"] if r["result"].get("isError")]
    check("R0 ev18-a 恰 4 isError 且全 FUN_6f676600",
          len(errs) == 4 and all(t.startswith("procedure_") and p == "FUN_6f676600" for t, p in errs),
          str(errs))
    no_iserror = True
    for k in RAW:
        if k == "a":
            continue
        d = load_raw(k)
        for r in d["results"]:
            if isinstance(r.get("result"), dict) and r["result"].get("isError"):
                no_iserror = False
    check("R0 其余 8 raw 零 isError", no_iserror)

    # ---- S1 FUN_6f676600 = thunk_FUN_6f359920 定谳 ----
    a2 = cm(load_raw("a2"))
    _, rres = get_cm(a2, "resolve_containing_procedure", {"address": "0x6f676600"})
    check("S1a 6f676600 resolve found thunk", rres is not None and rres.get("found")
          and rres["procedure"]["classification"].get("thunk") is True
          and rres["procedure"]["classification"].get("thunk_target") == "0x6f359920")
    rng = rres["procedure"]["body"]["ranges"][0]
    check("S1b thunk 体 5B [0x6f676600,0x6f676604)",
          rng["start"] == "0x6f676600" and rng["end"] == "0x6f676604"
          and rres["procedure"]["body"]["total_bytes"] == 5)
    ANY_LEN["0x6f676600"] = 256
    b = rb(a2, "0x6f676600")
    check("S1c thunk 字节 e9 rel32 目标 0x6f359920",
          b is not None and b[0] == 0xE9
          and struct.unpack_from("<i", b, 1)[0] + 0x6F676605 == 0x6F359920)
    _, xr = get_cm(a2, "xrefs", {"address": "0x6f676600"})
    check("S1d thunk 引用层 70 站（thunk 面新钉；652c40 体级 xrefs 39/callers 37＝增补八③既有面）",
          isinstance(xr, list) and len(xr) == 70,
          str(len(xr) if isinstance(xr, list) else -1))

    # ---- S2 FUN_6f359920 真身体级（652c40 刷新臂） ----
    a3 = cm(load_raw("a3"))
    inf = info_of(a3, "FUN_6f359920")
    check("S2a 6f359920 26B/3 块/[0x6f359920,0x6f359939)",
          inf and inf["body"]["total_bytes"] == 26 and inf["basicblock_count"] == 3
          and inf["body"]["ranges"][0]["start"] == "0x6f359920"
          and inf["body"]["ranges"][0]["end"] == "0x6f359939")
    asm = asm_lines(a3, "FUN_6f359920")
    seq = " | ".join(f"{a:x}:{t}" for a, t in asm)
    want = ["PUSH ESI", "MOV ESI, ECX", "XOR EDX, EDX", "XOR ECX, ECX",
            "CALL 0x6f34f3a0", "TEST EAX, EAX", "CALL 0x6f355060", "POP ESI", "RET"]
    check("S2b 刷新臂两步薄壳 asm 序列",
          all(w in seq for w in want), seq[:120])
    _, callers = get_cm(a3, "procedure_callers", {"procedure": "FUN_6f359920"})
    check("S2c 真身直调恰一站 0x6f512c00", callers == ["0x6f512c00"], str(callers))

    # ---- S3 FUN_6f17bdf0 getter 柄构造体全形 ----
    a1 = cm(a_doc)
    inf = info_of(a1, "FUN_6f17bdf0")
    check("S3a 6f17bdf0 137B/6 块/[0x6f17bdf0,0x6f17be78)",
          inf and inf["body"]["total_bytes"] == 137 and inf["basicblock_count"] == 6
          and inf["body"]["ranges"][0]["start"] == "0x6f17bdf0"
          and inf["body"]["ranges"][0]["end"] == "0x6f17be78")
    asm = asm_lines(a1, "FUN_6f17bdf0")
    seq = " | ".join(f"{a:x}:{t}" for a, t in asm)
    want = ["PUSH 0x6f8bb251", "MOV EAX, [0x6fb6a774]", "CALL 0x6f17d6b0",
            "PUSH 0x6f96452c", "CALL 0x6f04d150", "CALL 0x6f17ab70",
            "MOV EDX, 0x6f96452c", "CALL 0x6f04f1c0"]
    check("S3b SEH/cookie/查缓存/intern/初始化/挂接 asm 站序",
          all(w in seq for w in want), seq[:200])
    _, pc = get_cm(a1, "procedure_pseudo_code", {"procedure": "FUN_6f17bdf0"})
    check("S3c 伪码含 intern 域名 HDBFIELD", isinstance(pc, str) and "HDBFIELD" in pc)
    _, callers = get_cm(a1, "procedure_callers", {"procedure": "FUN_6f17bdf0"})
    check("S3d callers 21 站含两绑定表宿主",
          isinstance(callers, list) and len(callers) == 21
          and "0x6f691d60" in callers and "0x6f6944f0" in callers,
          str(len(callers) if isinstance(callers, list) else -1))

    # ---- S4 两邻表全槽普查 ----
    b1 = cm(load_raw("b1"))
    b2 = cm(load_raw("b2"))
    b3_doc = load_raw("b3")
    b3 = cm(b3_doc)
    rmap = resolve_map(b3_doc)
    ANY_LEN.update({"0x6fac2ed4": 32, "0x6fac302c": 32, "0x6fac2fd4": 32,
                    "0x6fac30d4": 32, "0x6fac32c4": 32, "0x6fac330c": 32,
                    "0x6fac74c4": 32, "0x6fac751c": 32, "0x6fac2f2c": 32,
                    "0x6fbb03a0": 64, "0x6fbb0bd8": 64,
                    "0x6fbadc00": 512, "0x6fbae600": 768})

    def col(base):
        return rb(b2, hex(base)) or rb(b1, hex(base))

    def col_fields(v):
        _, off, cd, ptd, pchd = struct.unpack_from("<IIIII", v, 0)
        return off, cd, ptd, pchd

    # CDetectedData 本体（COL 0x6fac2ed4）
    v = col(0x6FAC2ED4)
    off, cd, ptd, pchd = col_fields(v)
    td = rb(b2, "0x6fbadc00")
    name = td[0x38:].split(b"\x00")[0]
    check("S4a CDetectedData 本体 COL pTD 0x6fbadc30 名 '.?AVCDetectedData@@'",
          ptd == 0x6FBADC30 and name == b".?AVCDetectedData@@" and pchd == 0x6FAC2EE8,
          f"{hex(ptd)} {name!r}")
    lib17c = cm(load_raw("libev17c"))
    ANY_LEN["0x6fa4a700"] = 2048
    dump = rb(lib17c, "0x6fa4a700")
    det = [struct.unpack_from("<I", dump, 0x6fa4a8f0 - 0x6fa4a700 + i * 4)[0] for i in range(30)]
    ok = all(hex(x) in rmap and rmap[hex(x)].get("found") for x in det)
    check("S4b CDetectedData 本体 30 槽全 resolve 零未决", ok)
    # IG<CDetectedData>（COL 0x6fac2f2c）
    v = col(0x6FAC2F2C)
    _, _, ptd, _ = col_fields(v)
    check("S4c IG<CDetectedData> pTD 0x6fbae5b4（R270 档面对合）", ptd == 0x6FBAE5B4, hex(ptd))
    igd = [0x6F662F20, 0x6F65B5F0, 0x6F655F90]
    check("S4d IG<CDetectedData> 3 槽钉值全 resolve",
          all(hex(x) in rmap and rmap[hex(x)].get("found") for x in igd))
    # IG<CUpgradeEffect>（COL 0x6fac751c）与本体（COL 0x6fac74c4）
    ANY_LEN["0x6fa4e5c0"] = 640
    ud = rb(b1, "0x6fa4e5c0")
    v = rb(b2, "0x6fac751c")
    _, _, ptd, _ = col_fields(v)
    td = rb(b3, "0x6fbb0bd8")
    check("S4e IG<CUpgradeEffect> pTD 0x6fbb0bd8 名 IG 模板",
          ptd == 0x6FBB0BD8
          and td[8:].split(b"\x00")[0] == b".?AV?$InstanceGenerator@VCUpgradeEffect@@@@")
    igu = [struct.unpack_from("<I", ud, 0x6fa4e624 - 0x6fa4e5c0 + i * 4)[0] for i in range(3)]
    check("S4f IG<CUpgradeEffect> 3 槽钉值 {68d240,bfc0,b180} 全 resolve",
          igu == [0x6F68D240, 0x6F68BFC0, 0x6F68B180]
          and all(hex(x) in rmap and rmap[hex(x)].get("found") for x in igu))
    v = rb(b2, "0x6fac74c4")
    _, _, ptd, pchd = col_fields(v)
    td = rb(b3, "0x6fbb03a0")
    check("S4g CUpgradeEffect 本体 COL pTD 0x6fbb03a0 名 '.?AVCUpgradeEffect@@'",
          ptd == 0x6FBB03A0 and td[8:].split(b"\x00")[0] == b".?AVCUpgradeEffect@@")
    upg = [struct.unpack_from("<I", ud, 0x6fa4e634 - 0x6fa4e5c0 + i * 4)[0] for i in range(32)]
    ok = all(hex(x) in rmap and rmap[hex(x)].get("found") for x in upg)
    check("S4h CUpgradeEffect 本体 32 槽全 resolve 零未决", ok)
    uniq = sorted(set(det + igd + upg + igu))
    check("S4i 68 槽去重 48 地址全 resolve", len(uniq) == 48
          and all(hex(x) in rmap and rmap[hex(x)].get("found") for x in uniq),
          str(len(uniq)))
    # 同区顺带 join 面（TD 名钉值，登记不展开）
    td_a = rb(b2, "0x6fbadc00")
    td_b = rb(b2, "0x6fbae600")

    def tdname(ptd):
        src, rel = (td_a, ptd - 0x6fbadc00) if ptd < 0x6FBAE600 else (td_b, ptd - 0x6FBAE600)
        return src[rel + 8:].split(b"\x00")[0]

    v = col(0x6FAC302C); _, _, ptd, _ = col_fields(v)
    n1 = tdname(ptd)
    v = col(0x6FAC2FD4); _, _, ptd2, _ = col_fields(v)
    n2 = tdname(ptd2)
    v = col(0x6FAC30D4); _, _, ptd3, _ = col_fields(v)
    n3 = tdname(ptd3)
    v = col(0x6FAC32C4); _, _, ptd4, _ = col_fields(v)
    n4 = tdname(ptd4)
    v = col(0x6FAC330C); _, _, ptd5, _ = col_fields(v)
    n5 = tdname(ptd5)
    check("S4j 同区五表 TD join {IG<SharedVisionData>,CSharedVisionData,IG<CUnitRefList>,TSHashTable,TAllocatorHashTable}",
          n1 == b".?AV?$InstanceGenerator@VCSharedVisionData@@@@"
          and n2 == b".?AVCSharedVisionData@@"
          and n3 == b".?AV?$InstanceGenerator@VCUnitRefList@@@@"
          and n4.startswith(b".?AV?$TSHashTable@UUnitDataNode@@")
          and n5.startswith(b".?AV?$TAllocatorHashTable@UUnitDataNode@@"),
          f"{n1!r} {n2!r} {n3!r} {n4[:36]!r} {n5[:40]!r}")

    # ---- S5 四零覆盖宿主体级 ----
    cdoc = cm(load_raw("c"))
    inf = info_of(cdoc, "FUN_6f60d860")
    check("S5a 6f60d860 694B/39 块", inf and inf["body"]["total_bytes"] == 694
          and inf["basicblock_count"] == 39)
    asm = asm_lines(cdoc, "FUN_6f60d860")
    seq = " | ".join(f"{a:x}:{t}" for a, t in asm)
    want = ["CALL 0x6f61e5a0", "MOV EAX, [0x6fbe4238]", "MOVZX EAX, word ptr [EAX + 0x28]",
            "CALL 0x6f3589e0", "CALL 0x6f61be20", "CALL 0x6f46f440"]
    check("S5b 6f60d860 采集链站序 {61e5a0 门/GameState+0x28 对比/3589e0(0x49)/61be20(1,0,1,1)/46f440}",
          all(w in seq for w in want), seq[:200])
    inf = info_of(cdoc, "FUN_6f6c0b50")
    asm = asm_lines(cdoc, "FUN_6f6c0b50")
    seq = " | ".join(t for _, t in asm)
    check("S5c 6f6c0b50 362B/1 块 MOVDQU 快照拷贝",
          inf and inf["body"]["total_bytes"] == 362 and inf["basicblock_count"] == 1
          and seq.count("MOVDQU") >= 5 and "MOVQ XMM0, qword ptr [EBX + 0x38]" in seq,
          str(inf["body"]["total_bytes"] if inf else -1))
    inf = info_of(cdoc, "FUN_6f6d82c0")
    asm = asm_lines(cdoc, "FUN_6f6d82c0")
    seq = " | ".join(t for _, t in asm)
    check("S5d 6f6d82c0 1603B/60 块 0x25c 步长大循环",
          inf and inf["body"]["total_bytes"] == 1603 and inf["basicblock_count"] == 60
          and "IMUL EAX, ESI, 0x25c" in seq and "CALL 0x6f701b70" in seq,
          str(inf["body"]["total_bytes"] if inf else -1))
    inf = info_of(cdoc, "FUN_6f6df3d0")
    asm = asm_lines(cdoc, "FUN_6f6df3d0")
    seq = " | ".join(t for _, t in asm)
    check("S5e 6f6df3d0 141B/12 块 0x25c 步长双串域释放",
          inf and inf["body"]["total_bytes"] == 141 and inf["basicblock_count"] == 12
          and "ADD EBX, 0x25c" in seq and seq.count("CALL 0x6f1205ce") == 2
          and "PUSH 0x6fbb2d08" in seq and "PUSH 0x6fbb2ce4" in seq,
          str(inf["body"]["total_bytes"] if inf else -1))

    # ---- S6 CUnit 118 槽 resolve 名面（在库 join 零重证转录） ----
    e1 = load_raw("libev17e1")
    n1 = resolve_map(e1)
    nf = sum(1 for r in e1["results"]
             if r["call"]["tool"] == "resolve_containing_procedure"
             and not norm(r).get("found"))
    check("S6a ev17-e1 122 resolve calls＝118 唯一键零 notfound",
          len(e1["results"]) == 122 and len(n1) == 118 and nf == 0,
          f"calls={len(e1['results'])} keys={len(n1)} nf={nf}")
    cunit = [(off, struct.unpack_from("<I", dump, 0x6fa4a704 - 0x6fa4a700 + off)[0])
             for off in range(0, 0x1D8, 4)]
    ok = all(hex(v) in n1 and n1[hex(v)].get("found") for _, v in cunit)
    check("S6b CUnit 118 槽全 resolve 名面 join 零未决", ok, str(len(cunit)))
    s114 = dict(cunit).get(0x114)
    s120 = dict(cunit).get(0x120)
    check("S6c +0x114=FUN_6f6693e0/+0x120=FUN_6f67dc40 钉值维持",
          s114 == 0x6F6693E0 and s120 == 0x6F67DC40, f"{hex(s114)}/{hex(s120)}")
    detset = set(det)
    shared = [off for off, v in cunit if v in detset]
    check("S6d CUnit 118 槽与 CDetectedData 本体同实现交集面", len(shared) >= 14,
          f"{len(shared)} 槽 {[hex(o) for o in shared][:20]}")

    # ---- S7 引用即闭面（在档现文存在性；零重证） ----
    p = os.path.join(ROOT, "docs", "evidence", "e0250.md")
    t = open(p, encoding="utf-8", newline="").read()
    check("S7a e0250 消费注记十六「项旗业务名静态不可取维持」在档",
          "项旗业务名静态不可取维持" in t)
    p = os.path.join(ROOT, "docs", "evidence", "e0340.md")
    t = open(p, encoding="utf-8", newline="").read()
    check("S7b e0340 0xa9/0xaa 文案映射负观察在档（增补二④）",
          "0xa9/0xaa 消费链" in t and "负观察" in t)
    p = os.path.join(ROOT, "docs", "evidence", "e0278.md")
    t = open(p, encoding="utf-8", newline="").read()
    check("S7c e0278 blighted 支面在档", "blighted 支" in t)
    p = os.path.join(ROOT, ".zcode", "plans", "battle-parity-ledger.md")
    t = open(p, encoding="utf-8", newline="").read()
    check("S7d 台账 R263 CAM-EV3 移交清单（沿留㊀–㊅）在档", "沿留移交（R264 起）" in t and "㊀" in t)
    check("S7e 台账末节现读 R271（沿留移交 R272 起）", "沿留移交（R272 起）" in t)

    print(f"PASS {PASS} / FAIL {FAIL}")
    for l in LINES:
        if l.startswith("FAIL"):
            print(l)
    if "--write" in sys.argv:
        body = "\n".join(LINES) + "\n"
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(body)
        h = hashlib.sha256(open(SUMMARY, "rb").read()).hexdigest()
        print(f"SUMMARY sha256 {h}")
    elif "--check" in sys.argv:
        h = hashlib.sha256(open(SUMMARY, "rb").read()).hexdigest()
        body = "\n".join(LINES) + "\n"
        same = open(SUMMARY, encoding="utf-8", newline="").read() == body
        print(f"CHECK {'OK' if same else 'MISMATCH'} sha256 {h}")
        if not same:
            sys.exit(1)


if __name__ == "__main__":
    main()
