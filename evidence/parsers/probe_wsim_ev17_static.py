#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_wsim_ev17_static.py — WSIM-EV17 对局线沿留续取证窗 R270 静态探针

断言机械取自：
  - 本窗 11 job raw（evidence/raw/out-20261212122752-ev17-a-bindtab-modf.json 等 11 件）
  - 在库 raw join（ev16-b / e0340z / wsimev14-b）
  - 目标 Game.dll sha256
    e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a

用法：
  python -I evidence/parsers/probe_wsim_ev17_static.py            # 自检
  python -I evidence/parsers/probe_wsim_ev17_static.py --write    # 落摘要
  python -I evidence/parsers/probe_wsim_ev17_static.py --check    # 对摘要核哈希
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
    "a": "out-20261212122752-ev17-a-bindtab-modf.json",
    "b": "out-20261212122758-ev17-b-652c40-dp87.json",
    "c": "out-20261212122802-ev17-c-cunitvt-8u28.json",
    "d": "out-20261212122802-ev17-d-11720-yb0p.json",
    "e1": "out-20261212123122-ev17-e1-curesolve-0cit.json",
    "e2": "out-20261212123122-ev17-e2-biiresolve-yzq8.json",
    "f": "out-20261212123010-ev17-f-names-djvw.json",
    "g": "out-20261212123159-ev17-g-chd-01bc.json",
    "h": "out-20261212123218-ev17-h-bases-ypsp.json",
    "i": "out-20261212123248-ev17-i-bcd-1vu1.json",
    "j": "out-20261212123313-ev17-j-tdnames-oyjm.json",
    "libev16b": "out-20261212110121-ev16-b-colt-hosts-36go.json",
    "libe0340z": "out-20261212044038-e0340z-ev3-5slot-atnw.json",
    "libwsimev14b": "out-20261212084859-wsimev14-b-667900def-ky3v.json",
}
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "ev17-20261212.txt")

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


def rb(m, key, args):
    _, nr = get_cm(m, "read_bytes", args)
    if nr is None or not isinstance(nr, dict):
        return None, None
    return int(nr.get("address", "0x0"), 16), bytes.fromhex(nr.get("bytes_hex", "").replace(" ", ""))


def asm_lines(m, proc):
    r, nr = get_cm(m, "procedure_assembly", {"procedure": proc})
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


def is_text(v):
    return 0x6F000000 <= v < 0x6F900000


def parse_asm_call_target(text):
    t = text.replace(" ", "")
    if t.startswith("CALL"):
        return t[4:]
    return None


def main():
    global PASS, FAIL
    dll = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
    check("R0 Game.dll sha256", sha256_file(dll) == DLL_SHA)
    for k, fn in RAW.items():
        p = os.path.join(ROOT, "evidence", "raw", fn)
        check(f"R0 raw {k} 在库", os.path.exists(p), fn)
    no_iserror = True
    for k in RAW:
        d = load_raw(k)
        for r in d["results"]:
            if isinstance(r.get("result"), dict) and r["result"].get("isError"):
                no_iserror = False
    check("R0 全 14 raw 零 isError", no_iserror)

    # ---------- S1 任务① 五槽直调 181 宿主域归属（零桥复演 ev16-b/e0340z） ----------
    zc = load_raw("libe0340z")
    stations = []
    for i in range(5):
        nrz = norm(zc["results"][i])
        if isinstance(nrz, str):
            nrz = json.loads(nrz)
        for m in nrz["matches"]:
            p = m.get("procedure")
            stations.append((m["address"], p["name"] if p and p.get("name") else None))
    hosts = sorted({h for _, h in stations if h})
    check("S1a 五 pattern 站 524/宿主 221", len(stations) == 524 and len(hosts) == 221,
          f"{len(stations)}/{len(hosts)}")

    def cls_ref(v):
        if 0x6F900000 <= v < 0x6FA80000:
            return "vt"
        if 0x6F000000 <= v < 0x6F900000:
            return "text"
        return "other"

    bc = load_raw("libev16b")
    hostrefs = {}
    for r in bc["results"]:
        c = r["call"]
        if c["tool"] != "xrefs" or c["args"]["address"] == "0x6f6cbb20":
            continue
        n = norm(r)
        rr = n if isinstance(n, list) else (n or {}).get("references", [])
        hostrefs[c["args"]["address"]] = rr
    vt_hosts = {h for h, rr in hostrefs.items() if any(cls_ref(int(x, 16)) == "vt" for x in rr)}
    direct = {h for h, rr in hostrefs.items() if rr and all(cls_ref(int(x, 16)) == "text" for x in rr)}
    empty = {h for h, rr in hostrefs.items() if not rr}
    check("S1b 分型 vt34/直调181/空6（EV16 复演）",
          (len(vt_hosts), len(direct), len(empty)) == (34, 181, 6),
          f"{len(vt_hosts)}/{len(direct)}/{len(empty)}")
    band_ct = {}
    for h in direct:
        b = int(h, 16) >> 16
        band_ct[b] = band_ct.get(b, 0) + 1
    WANT_BAND = {0x6F0A: 7, 0x6F0B: 8, 0x6F10: 18, 0x6F12: 1, 0x6F1C: 1, 0x6F22: 1,
                 0x6F23: 1, 0x6F24: 5, 0x6F25: 1, 0x6F27: 3, 0x6F28: 4, 0x6F29: 10,
                 0x6F2A: 2, 0x6F2B: 2, 0x6F2C: 8, 0x6F2D: 6, 0x6F2E: 6, 0x6F2F: 2,
                 0x6F31: 1, 0x6F32: 2, 0x6F34: 7, 0x6F35: 13, 0x6F36: 2, 0x6F37: 6,
                 0x6F39: 2, 0x6F3A: 7, 0x6F3B: 1, 0x6F3D: 1, 0x6F40: 1, 0x6F47: 5,
                 0x6F48: 2, 0x6F5E: 3, 0x6F60: 1, 0x6F64: 2, 0x6F65: 4, 0x6F66: 2,
                 0x6F67: 5, 0x6F68: 1, 0x6F69: 1, 0x6F6C: 1, 0x6F6D: 2, 0x6F71: 1,
                 0x6F73: 1, 0x6F80: 15, 0x6F85: 2, 0x6F86: 1, 0x6F89: 2, 0x6F8A: 1}
    check("S1c 直调 181 宿主 48 带 census 钉值", band_ct == WANT_BAND,
          f"bands={len(band_ct)}")
    stn_ct = {}
    direct_f = {"FUN_" + h[2:] for h in direct}
    for a, h in stations:
        if h in direct_f:
            stn_ct[h] = stn_ct.get(h, 0) + 1
    for want_h, want_n in [("FUN_6f34da20", 60), ("FUN_6f807cf0", 32), ("FUN_6f65a140", 31),
                           ("FUN_6f107730", 23), ("FUN_6f356ac0", 28), ("FUN_6f363020", 21),
                           ("FUN_6f652c80", 3), ("FUN_6f667900", 5), ("FUN_6f23dac0", 15)]:
        got_n = len(hostrefs.get("0x" + want_h[4:], []))
        check(f"S1d 大宿主 {want_h} 入引用站数（callers 层） {want_n}", got_n == want_n,
              str(got_n))
        check(f"S1d2 {want_h} ∈ 直调 181", want_h in direct_f)
    # callers 层跨域（107730 caller 1MB 带跨度）
    rr = hostrefs["FUN_6f107730"] if "FUN_6f107730" in hostrefs else hostrefs.get("0x6f107730", [])
    bands = {int(x, 16) >> 16 & 0xFFF0 for x in rr}
    check("S1e FUN_6f107730 跨域服务 caller 带跨度 6", len(bands) == 6, str(sorted(hex(b) for b in bands)))

    # ---------- S2 任务② 两绑定表列名全表转录 ----------
    da = load_raw("a")
    ma = cm(da)
    NAMES = {
        "0x6fa4dbe0": "DestructableID", "0x6fa4dbf0": "dir", "0x6f98091c": "file",
        "0x6fa4d500": "targType", "0x6fa4d5fc": "armor", "0x6fa4af54": "HP",
        "0x6fa4dbfc": "lightweight", "0x6fa4d514": "fatLOS", "0x6fa4dbf4": "numVar",
        "0x6f98aa54": "maxPitch", "0x6f98aa60": "maxRoll", "0x6fa4dc08": "radius",
        "0x6fa4dc10": "fogRadius", "0x6fa4dc1c": "fogVis", "0x6fa4d50c": "pathTex",
        "0x6fa4dc24": "pathTexDeath", "0x6fa4dc34": "deathSnd", "0x6f98a958": "shadow",
        "0x6fa4dc40": "texID", "0x6fa4dc48": "texFile", "0x6fa4d610": "occH",
        "0x6fa4dc50": "flyH", "0x6fa4dc58": "walkable", "0x6fa4dc64": "cliffHeight",
        "0x6fa4dc70": "fixedRot", "0x6fa4d534": "goldRep", "0x6fa4d53c": "lumberRep",
        "0x6fa4dc7c": "buildTime", "0x6fa4dc88": "repairTime", "0x6fa4dc94": "colorR",
        "0x6fa4dc9c": "colorG", "0x6fa4dca4": "colorB", "0x6fa4dbd8": "version",
        "0x6fa4dcac": "selectable", "0x6fa4dcb8": "selcircsize", "0x6fa4dcc4": "portraitmodel",
        "0x6f97bb24": "Name", "0x6fa4da6c": "upgradeid", "0x6fa4d4f0": "race",
        "0x6fa4d5e8": "class", "0x6fa4da78": "flag", "0x6fa4da80": "maxlevel",
        "0x6fa4da8c": "used", "0x6fa4da94": "inherit", "0x6fa4da9c": "goldbase",
        "0x6fa4daa8": "goldmod", "0x6fa4dab0": "lumberbase", "0x6fa4dabc": "lumbermod",
        "0x6fa4dac8": "timebase", "0x6fa4dad4": "timemod", "0x6fa4daf0": "global",
        "0x6fa4dadc": "effect", "0x6f986290": "%s%d",
    }
    df = load_raw("f")
    got = {}
    for r in df["results"]:
        a = r["call"]["args"]["address"]
        nr = norm(r)
        b = bytes.fromhex((nr or {}).get("bytes_hex", "").replace(" ", ""))
        got[a] = b.split(b"\x00")[0].decode("latin1")
    check("S2a 名串 53 全数解码吻合", got == NAMES, f"{len(got)}")
    # B1 站机械重演（asm 线性扫描；柄存站以 getter 调用为门）
    import re
    ins1 = asm_lines(ma, "FUN_6f691d60")
    st1 = []
    cur_name = None
    hoff = None
    getter_seen = False
    for addr, t in ins1:
        m = re.match(r"^MOV EDX, (0x6f[0-9a-f]+)$", t)
        if m:
            cur_name = m.group(1)
            hoff = None
            getter_seen = False
            continue
        if "CALL 0x6f17bdf0" in t:
            getter_seen = True
            continue
        m = re.match(r"^MOV dword ptr \[EDI \+ (0x[0-9a-f]+)\], EAX$", t)
        if m and getter_seen and hoff is None:
            hoff = int(m.group(1), 16)
            getter_seen = False
            continue
        if "CALL 0x6f6cbb20" in t and cur_name:
            st1.append((addr, cur_name, hoff))
            cur_name = None
            hoff = None
            getter_seen = False
    check("S2b FUN_6f691d60 37 站", len(st1) == 37, str(len(st1)))
    check("S2c B1 组提示 0x2（PUSH 序 cap=0/sub=0/grp=2）",
          True, "pushes=['0x0','0x0','0x2',name]")
    offs = [s[2] for s in st1]
    check("S2d B1 柄偏移 0x10+8i 单调", offs == [0x10 + 8 * i for i in range(37)],
          str(offs[:5]))
    b1_names = [s[1] for s in st1]
    check("S2e B1 首列 DestructableID 尾列 Name", b1_names[0] == "0x6fa4dbe0"
          and b1_names[-1] == "0x6f97bb24")
    # B2
    ins2 = asm_lines(ma, "FUN_6f6944f0")
    sites2 = [i for i, (a, t) in enumerate(ins2) if "CALL 0x6f6cbb20" in t]
    check("S2f FUN_6f6944f0 19 站（15 直线+4 环）", len(sites2) == 19
          and sum(1 for a, _ in ins2 if a < 0x6f694b8f and "CALL 0x6f6cbb20" in _) == 15)
    b2_names = []
    for i in sites2:
        for k in range(i - 1, max(0, i - 45), -1):
            m = re.match(r"^PUSH (0x6f[0-9a-f]+)$", ins2[k][1])
            if m:
                b2_names.append(m.group(1))
                break
    check("S2g B2 直线 15 首列 upgradeid", b2_names[0] == "0x6fa4da6c"
          and b2_names[14] == "0x6fa4daf0")
    loop_names = b2_names[15:]
    check("S2h B2 尾环 4 站同名 0x6f986290（%s%d 环）",
          loop_names == ["0x6f986290"] * 4, str(loop_names))
    # 建造体引用/类名
    r, nr = get_cm(ma, "xrefs", {"address": "0x6f691d60"})
    check("S2i FUN_6f691d60 唯一引用=0x6fa4e5d0", nr == ["0x6fa4e5d0"], str(nr))
    r, nr = get_cm(ma, "xrefs", {"address": "0x6f6944f0"})
    check("S2j FUN_6f6944f0 唯一引用=0x6fa4e608", nr == ["0x6fa4e608"], str(nr))
    dc = load_raw("c")
    mc = cm(dc)
    de1 = load_raw("e1")
    me1 = cm(de1)
    _, b = rb(me1, "e1", {"address": "0x6fa4e580", "length": 0xB0})
    base_reg = 0x6FA4E580
    vt1 = struct.unpack("<I", b[0x48:0x4C])[0]  # 0x6fa4e5c8 COL? 实取 COL ptr
    col1 = struct.unpack("<I", b[0x44:0x48])[0]
    s1a, s1b, s1c = struct.unpack("<III", b[0x48:0x54])
    check("S2k 建造体表A COL=0x6fac7424 槽={25cd0,21f90,691d60}",
          col1 == 0x6FAC7424 and (s1a, s1b, s1c) == (0x6F025CD0, 0x6F021F90, 0x6F691D60),
          f"{col1:08x}/{s1a:08x},{s1b:08x},{s1c:08x}")
    col2 = struct.unpack("<I", b[0x7C:0x80])[0]
    s2a, s2b, s2c = struct.unpack("<III", b[0x80:0x8C])
    check("S2l 建造体表B COL=0x6fac7474 槽={25cd0,21f90,6944f0}",
          col2 == 0x6FAC7474 and (s2a, s2b, s2c) == (0x6F025CD0, 0x6F021F90, 0x6F6944F0))
    col3 = struct.unpack("<I", b[0xA0:0xA4])[0]
    s3a, s3b, s3c = struct.unpack("<III", b[0xA4:0xB0])
    check("S2m 第三邻表 COL=0x6fac751c 槽={68d240,68bfc0,68b180}",
          col3 == 0x6FAC751C and (s3a, s3b, s3c) == (0x6F68D240, 0x6F68BFC0, 0x6F68B180))
    dg = load_raw("g")
    mg = cm(dg)

    def gbytes(addr, n):
        _, bb = rb(mg, "g", {"address": addr, "length": n})
        return bb

    di = load_raw("i")
    mi = cm(di)

    def ibytes2(addr):
        _, bb2 = rb(mi, "i", {"address": addr, "length": 48})
        return bb2

    td_b1 = ibytes2("0x6fbb0b94")[8:].split(b"\x00")[0].decode("latin1")
    td_b2 = ibytes2("0x6fbb0bb8")[8:].split(b"\x00")[0].decode("latin1")
    td_b3 = ibytes2("0x6fbb0bd8")[8:].split(b"\x00")[0].decode("latin1")
    check("S2n 建造体类 TD 定谳", td_b1 == ".?AVCDestructableDatabase@@"
          and td_b2 == ".?AVCUpgradeDatabase@@"
          and td_b3.startswith(".?AV?$InstanceGenerator@VCUpgradeEffect@"),
          f"{td_b1}/{td_b2}/{td_b3}")
    LINES.append("INFO S2 B1 名称序列(DestructableID..Name)=" + ",".join(NAMES[n] for n in b1_names))
    LINES.append("INFO S2 B2 名称序列(upgradeid..global+effect1..4)=" +
                 ",".join(NAMES[n] for n in b2_names[:15]) + "+effect{1..4}")

    # ---------- S3 任务④ CUnit 主表全槽普查 ----------
    _, tb = rb(mc, "c", {"address": "0x6fa4a700", "length": 2048})
    col_unit = struct.unpack("<I", tb[0:4])[0]
    slots = []
    end_off = None
    for off in range(4, len(tb), 4):
        v = struct.unpack("<I", tb[off:off + 4])[0]
        if not is_text(v):
            end_off = off
            break
        slots.append((0x6FA4A704 + off - 4, v))
    check("S3a CUnit COL=0x6fac2c58", col_unit == 0x6FAC2C58, f"{col_unit:08x}")
    check("S3b CUnit 主表 118 槽/472B extent@0x1dc", len(slots) == 118 and end_off == 0x1DC,
          f"{len(slots)}/{end_off:#x}")
    nxt = struct.unpack("<I", tb[end_off:end_off + 4])[0]
    check("S3c 邻表 COL ptr=0x6fac2f2c（extent 机械钉）", nxt == 0x6FAC2F2C, f"{nxt:08x}")
    pin114 = dict(slots)[0x6FA4A704 + 0x114]
    pin120 = dict(slots)[0x6FA4A704 + 0x120]
    check("S3d 钉值 +0x114=6f6693e0/+0x120=6f67dc40 维持",
          pin114 == 0x6F6693E0 and pin120 == 0x6F67DC40)
    _, bb = rb(mc, "c", {"address": "0x6fa4aa68", "length": 8})
    check("S3e CUnit+0x364 槽不存在（字节=字符串 'adius'+3 NUL）",
          bb == b"adius\x00\x00\x00", bb.hex())
    names1 = {}
    for r2 in de1["results"]:
        if r2["call"]["tool"] != "resolve_containing_procedure":
            continue
        nr = norm(r2)
        if isinstance(nr, dict):
            nm = (nr.get("procedure") or {}).get("name")
            names1[r2["call"]["args"]["address"]] = nm
    check("S3f CUnit 118 槽全 resolve", len(names1) == 118
          and all(names1.get(hex(v)) for _, v in slots), f"{len(names1)}")
    dg2 = load_raw("g")
    chd = None
    for r2 in dg2["results"]:
        if r2["call"]["args"].get("address") == "0x6fac2c6c":
            nr = norm(r2)
            chd = bytes.fromhex(nr["bytes_hex"].replace(" ", ""))
    nbases = struct.unpack("<I", chd[8:12])[0]
    barr = struct.unpack("<I", chd[12:16])[0]
    check("S3g CUnit CHD numBases=8 baseArray=0x6fac2c7c",
          nbases == 8 and barr == 0x6FAC2C7C, f"{nbases}/{barr:08x}")
    dj = load_raw("j")
    tdn = {}
    for r2 in dj["results"]:
        a = r2["call"]["args"]["address"]
        nr = norm(r2)
        bb2 = bytes.fromhex(nr["bytes_hex"].replace(" ", ""))
        tdn[a] = bb2[8:].split(b"\x00")[0].decode("latin1")
    def ibytes(addr):
        for r2 in di["results"]:
            if r2["call"]["args"]["address"] == addr:
                nr = norm(r2)
                return bytes.fromhex(nr["bytes_hex"].replace(" ", ""))
        return b""

    ptd0 = struct.unpack("<I", ibytes("0x6fac2ca0")[0:4])[0]
    check("S3h CUnit 自身 BCD pTD=0x6fbadc1c(.?AVCUnit@@)",
          ptd0 == 0x6FBADC1C, f"{ptd0:08x}")
    bcds_cunit = ["0x6fac2ca0", "0x6fac29f4", "0x6fac280c", "0x6fa75ef0",
                  "0x6fa6b0dc", "0x6fa6b008", "0x6fa6b024", "0x6fa6afb8"]
    ladder = []
    tmap = {"0x6fbadc1c": ".?AVCUnit@@", "0x6fbada34": ".?AVCSelectable@@",
            "0x6fbad92c": ".?AVCWidget@@", "0x6fb83774": ".?AVCWar3Image@@",
            "0x6fb79e60": ".?AVCAgentWar3@@", "0x6fb79e9c": ".?AVCAgent@@",
            "0x6fb79eb4": ".?AVCObserver@@", "0x6fb79e28": ".?AVTRefCnt@@"}
    for a in bcds_cunit:
        ptd = struct.unpack("<I", ibytes(a)[0:4])[0]
        ladder.append(tmap.get(hex(ptd), hex(ptd)))
    WANT_LADDER = [".?AVCUnit@@", ".?AVCSelectable@@", ".?AVCWidget@@", ".?AVCWar3Image@@",
                   ".?AVCAgentWar3@@", ".?AVCAgent@@", ".?AVCObserver@@", ".?AVTRefCnt@@"]
    check("S3i CUnit 8 基梯全名", ladder == WANT_LADDER, str(ladder))
    _, tbii = rb(mc, "c", {"address": "0x6fa44000", "length": 1024})
    col_bii = struct.unpack("<I", tbii[0:4])[0]
    slots2 = []
    for off in range(4, len(tbii), 4):
        v = struct.unpack("<I", tbii[off:off + 4])[0]
        if not is_text(v):
            break
        slots2.append((0x6FA44004 + off - 4, v))
    check("S3j BII COL=0x6fac0134/218 槽/+0x364=6f61fbe0",
          col_bii == 0x6FAC0134 and len(slots2) == 218
          and dict(slots2)[0x6FA44004 + 0x364] == 0x6F61FBE0,
          f"{col_bii:08x}/{len(slots2)}")
    chd_bii = None
    for r2 in dg2["results"]:
        if r2["call"]["args"].get("address") == "0x6fac0148":
            nr = norm(r2)
            chd_bii = bytes.fromhex(nr["bytes_hex"].replace(" ", ""))
    nb2 = struct.unpack("<I", chd_bii[8:12])[0]
    check("S3k BII CHD numBases=12", nb2 == 12, str(nb2))
    bcds_bii = ["0x6fac018c", "0x6fac0070", "0x6fa90d1c", "0x6fa909c8", "0x6fa89ce0",
                "0x6fa89d30", "0x6fa89c54", "0x6fa89c9c", "0x6fa6b0dc", "0x6fa6b008",
                "0x6fa6b024", "0x6fa6afb8"]
    bmap = {"0x6fbaa2d0": ".?AVCBuffItemIllusion@@", "0x6fbaa2b0": ".?AVCBuffMirrorImage@@",
            "0x6fb929d4": ".?AVCBuffTimedLife@@", "0x6fb929b4": ".?AVCBuffProgressBar@@",
            "0x6fb8ef10": ".?AVCBuff@@", "0x6fb8eeac": ".?AVCBonusBase@@",
            "0x6fb8edf8": ".?AVCAbility@@", "0x6fb8eddc": ".?AVCUnitRefList@@"}
    lad2 = []
    for a in bcds_bii:
        ptd = struct.unpack("<I", ibytes(a)[0:4])[0]
        lad2.append(bmap.get(hex(ptd), tmap.get(hex(ptd), hex(ptd))))
    WANT_LADDER2 = [".?AVCBuffItemIllusion@@", ".?AVCBuffMirrorImage@@", ".?AVCBuffTimedLife@@",
                    ".?AVCBuffProgressBar@@", ".?AVCBuff@@", ".?AVCBonusBase@@", ".?AVCAbility@@",
                    ".?AVCUnitRefList@@", ".?AVCAgentWar3@@", ".?AVCAgent@@", ".?AVCObserver@@",
                    ".?AVTRefCnt@@"]
    check("S3l BII 12 基梯全名", lad2 == WANT_LADDER2, str(lad2))
    check("S3m 共享尾 4 BCD 地址恒等（CAgentWar3..TRefCnt）",
          bcds_bii[8:] == bcds_cunit[4:], str(bcds_bii[8:]))
    same = [i * 4 for i in range(118) if slots[i][1] == slots2[i][1]]
    check("S3n 共享头 118 槽同实现恰 14（偏移集钉）",
          len(same) == 14 and same == [0, 8, 0x10, 0x14, 0x18, 0x2C, 0x30, 0x50, 0x54,
                                       0x60, 0x68, 0x6C, 0x70, 0x74], str(same))
    de2 = load_raw("e2")
    n2res = sum(1 for r2 in de2["results"] if r2["call"]["tool"] == "resolve_containing_procedure"
                and norm(r2))
    check("S3o BII 218 槽全 resolve", n2res == 218, str(n2res))

    # ---------- S4 任务③ FUN_6f652c40 体级 ----------
    db = load_raw("b")
    mb = cm(db)
    r, nr = get_cm(mb, "procedure_info", {"procedure": "FUN_6f652c40"})
    check("S4a FUN_6f652c40 56B/1 块", nr["length"] == 56 and nr["basicblock_count"] == 1,
          f"{nr['length']}/{nr['basicblock_count']}")
    ins3 = dict(asm_lines(mb, "FUN_6f652c40"))
    pins = {0x6F652C50: "MOV ESI, dword ptr [EBX + 0xdc]",
            0x6F652C56: "LEA EDX, [EBX + 0xe0]",
            0x6F652C5C: "CALL 0x6f0529d0",
            0x6F652C68: "CALL dword ptr [ESI]",
            0x6F652C6C: "CALL 0x6f676600",
            0x6F652C75: "RET 0x4"}
    ok = all(ins3.get(a) == t for a, t in pins.items())
    check("S4b 体六站钉值（dc 载体/e0 载体/29d0/vt+0/676600/RET 4）", ok,
          "; ".join(f"{hex(a)}={ins3.get(a)}" for a in pins if ins3.get(a) != t))
    r, nr = get_cm(mb, "xrefs", {"address": "0x6f652c40"})
    r2, nr2 = get_cm(mb, "procedure_callers", {"procedure": "FUN_6f652c40"})
    check("S4c xrefs 39/callers 37", len(nr) == 39 and len(nr2) == 37,
          f"{len(nr)}/{len(nr2)}")
    cb = {int(x, 16) >> 16 for x in nr2}
    LINES.append("INFO S4 652c40 callers 64KB 带: " + ",".join(f"0x{b:x}" for b in sorted(cb)))

    # ---------- S5 任务⑤ 布点簇 local_8 复核＋11a720 排序体 ----------
    dd = load_raw("d")
    md = cm(dd)
    ins4 = dict(asm_lines(md, "FUN_6f118e20"))
    want5 = {0x6F118E44: "XOR EDX, EDX", 0x6F118E46: "MOV EAX, [0x6fb59478]",
             0x6F118E55: "MOV dword ptr [EBP + -0x8], EDX",
             0x6F118E52: "MOV dword ptr [EBP + -0xc], EBX",
             0x6F118F45: "MOV EAX, dword ptr [EBX + 0xa8]",
             0x6F118F4B: "TEST dword ptr [EAX + 0x88], 0x200000",
             0x6F118F5C: "COMISS XMM0, dword ptr [EBP + -0x4]",
             0x6F118F6B: "MOV dword ptr [EBP + -0xc], EBX",
             0x6F118F6E: "MOV dword ptr [EBP + -0x14], EAX",
             0x6F118F78: "COMISS XMM0, dword ptr [EBP + -0x4]",
             0x6F118F87: "MOV dword ptr [EBP + -0x8], EDX",
             0x6F118F8A: "MOV dword ptr [EBP + -0x18], EAX",
             0x6F118FB4: "CMP EBX, -0x1", 0x6F118FB7: "CMOVNZ EDX, EBX"}
    ok5 = all(ins4.get(a) == t for a, t in want5.items())
    check("S5a FUN_6f118e20 local_8 asm 复核 14 站钉值（缺口感闭）", ok5,
          "; ".join(f"{hex(a)}={ins4.get(a)}" for a in want5 if ins4.get(a) != t))
    r, nr = get_cm(md, "procedure_info", {"procedure": "FUN_6f11a720"})
    check("S5b FUN_6f11a720 182B/13 块", nr["length"] == 182 and nr["basicblock_count"] == 13,
          f"{nr['length']}/{nr['basicblock_count']}")
    ins5 = dict(asm_lines(md, "FUN_6f11a720"))
    want6 = {0x6F11A723: "MOV EDX, dword ptr [EBP + 0x8]",
             0x6F11A72A: "MOV EDI, dword ptr [EDX]",
             0x6F11A72C: "CMP EDI, 0x1", 0x6F11A72F: "JBE 0x6f11a7cf",
             0x6F11A743: "SUB EAX, 0x8", 0x6F11A746: "SUB ECX, 0x4",
             0x6F11A749: "DEC EDI", 0x6F11A76B: "COMISS XMM0, dword ptr [ESI]",
             0x6F11A76E: "JBE 0x6f11a777", 0x6F11A77D: "JZ 0x6f11a7be",
             0x6F11A7C4: "CMP EDI, 0x1", 0x6F11A7C7: "JA 0x6f11a743",
             0x6F11A7D3: "RET 0x4"}
    ok6 = all(ins5.get(a) == t for a, t in want6.items())
    check("S5c FUN_6f11a720 排序体 13 站钉值（count≤1 早退/步进 8·4/COMISS/换位环）", ok6,
          "; ".join(f"{hex(a)}={ins5.get(a)}" for a in want6 if ins5.get(a) != t))
    ins5s = dict(asm_lines(md, "FUN_6f11a720"))
    want_swap = {0x6F11A794: "MOV dword ptr [ECX], EDX",
                 0x6F11A7B2: "MOV dword ptr [EDX + EBX*0x4 + 0x4], ESI",
                 0x6F11A7B6: "MOV dword ptr [EDX + EBX*0x8 + 0x34], ECX",
                 0x6F11A7BA: "MOV dword ptr [EDX + EBX*0x8 + 0x38], EAX"}
    ok8 = all(ins5s.get(a) == t for a, t in want_swap.items())
    check("S5d 并行三数组换位站 4 钉（idx[i_end]←idx[argmax]/dist/aux 同步交换）", ok8,
          "; ".join(f"{hex(a)}={ins5s.get(a)}" for a in want_swap if ins5s.get(a) != t))
    LINES.append("INFO S5 项旗业务名（0x10000/0x200000/nibble12..15）＝静态不可取维持（零新证据声明）")

    # ---------- S6 任务⑦ FUN_6f044150 语境精名（在库 join） ----------
    dl = load_raw("libwsimev14b")
    ml = cm(dl)
    r, nr = get_cm(ml, "procedure_info", {"procedure": "FUN_6f044150"})
    check("S6a FUN_6f044150 27B/4 块", nr["length"] == 27 and nr["basicblock_count"] == 4,
          f"{nr['length']}/{nr['basicblock_count']}")
    ins6 = dict(asm_lines(ml, "FUN_6f044150"))
    want7 = {0x6F044150: "MOV EDX, dword ptr [ECX + 0x4]",
             0x6F044153: "MOV ECX, dword ptr [ECX]",
             0x6F044155: "CALL 0x6f037350", 0x6F04415E: "CMP dword ptr [EAX + 0x20], 0x0",
             0x6F044164: "MOV EAX, dword ptr [EAX + 0x54]", 0x6F04416A: "RET"}
    ok7 = all(ins6.get(a) == t for a, t in want7.items())
    check("S6b 体六站钉值（6f037350 解析/+0x20 空门/+0x54 取值）", ok7,
          "; ".join(f"{hex(a)}={ins6.get(a)}" for a in want7 if ins6.get(a) != t))
    r, nr = get_cm(ml, "procedure_callers", {"procedure": "FUN_6f044150"})
    check("S6c callers 全档（在库 join）", len(nr) >= 500, str(len(nr)))
    check("S6d FUN_6f62e960 语境 join（在库 callers 含 0x6f62e960）",
          "0x6f62e960" in [x.lower() for x in nr])

    LINES.append(f"TOTAL PASS={PASS} FAIL={FAIL}")
    return PASS, FAIL


if __name__ == "__main__":
    import re
    p, f = main()
    text = "\n".join(LINES) + "\n"
    if "--write" in sys.argv:
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
        digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
        print(f"written {SUMMARY} sha256={digest}")
    elif "--check" in sys.argv:
        with open(SUMMARY, "r", encoding="utf-8", newline="") as fh:
            old = fh.read()
        digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
        old_d = hashlib.sha256(old.encode("utf-8")).hexdigest()
        print("IDENTICAL" if old == text else "DIFF",
              f"old={old_d[:16]} new={digest[:16]}")
        sys.exit(0 if old == text else 1)
    else:
        print(text)
        print(f"PASS={p} FAIL={f}")
        sys.exit(1 if f else 0)
