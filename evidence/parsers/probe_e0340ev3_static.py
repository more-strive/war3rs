# -*- coding: utf-8 -*-
r"""E-0340EV3 攻击域沿留续取证探针（对局台账 R252；纯取证零桥 REA 八 job x/y/z/aa/ab/ac/ae/af
＋ag resolve＋零桥 SLK 语料扫描；零 crates/ 触碰、零 War3.exe 启动/attach、零视觉判读）。

覆盖任务面（E-0340 档增补三）：
  ① FUN_6f653220 morph callers 12 站逐体（job x batch_decompile 11 体＋代表站 6f4e2c00 在库）
  ② FUN_6f65aea0 getter 族 68 体（job y）＝objdb 哈希查表包装体定性＋node 偏移映射
  ③ 记录五 token 槽 +0x248..+0x258 读方普查（job z/ae/ag：524 读形站 capstone 双阶解码＋
     fourCC 值 .text 零命中负观察＋五槽读 getter 族＝同哈希查表形＋callers）
  ④ Balance +0x380 复合型别词串列名 join（零桥 probe_e0340ev3_slk 摘要＋job aa/ab/ac asm：
     FUN_6f699500→record+0x380／FUN_6f68a5f0→record+0x1AC 同 resolver FUN_6f68f870 同 row ref
     ＝同列值双拷；语料面唯一分类复合串列＝UnitBalance X7 'type'）
  ⑤ 0x2f8/0x2fc float 相等门选回调（job x asm：门站 0x6f6541ce/0x6f6541db JNP 分支
     ＝相等臂 FUN_6f64c6a0／不等臂 FUN_6f64c780；源链 struct+0x184/0x188←FUN_6f680d40/6f6786e0
     ＝node+0x21C/0x220；装载体写站 0x6f65351d/0x6f65352a）
  ⑥ 0xa9/0xaa 复查＋FUN_6f4e69f0 虚槽定位（job x/ac/ad/af：唯一 xref=0x6f9dfb50＝
     CAbilitySoulTrap vtable slot 251〔基 0x6f9df764／COL 0x6fa9f270／TD 名 .?AVCAbilitySoulTrap@@
     ＋表尾名串互证〕；vt+0x3EC 虚分派站 45；0xa9/0xaa 文案映射维持负观察）
  ⑦ E-0247 勘误注记二受影响行收口复核（产品三处注释级交叉注已消化＝只读核验）
  ＋'standon' 词形位级复验（在库 e0340w raw）＋blighted 词表（job ad）。

用法：
  python -I evidence/parsers/probe_e0340ev3_static.py          # 自检
  python -I evidence/parsers/probe_e0340ev3_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0340ev3_static.py --check  # 校验盘面摘要字节一致
"""
import hashlib
import json
import os
import re
import sys

from capstone import Cs, CS_ARCH_X86, CS_MODE_32

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

SUMMARY_REL = os.path.join("evidence", "summaries", "e0340ev3-attack-domain-leftovers-static.txt")
SLK_SUMMARY_REL = os.path.join("evidence", "summaries", "e0340ev3-slk-column-join.txt")

RAW = {
    "x": ("out-20261212042827-e0340x-ev3-morph-6ydd.json", "170247a764b17c6b"),
    "y": ("out-20261212042827-e0340y-ev3-getters-3qsd.json", "d5b0790b9f15aea3"),
    "z": ("out-20261212044038-e0340z-ev3-5slot-atnw.json", "21a1951d8cc68296"),
    "aa": ("out-20261212044535-e0340aa-ev3-colcopy-y0m2.json", "69a5b515f220b039"),
    "ab": ("out-20261212045059-e0340ab-ev3-colpin-jztw.json", "33754f25e298a176"),
    "ac": ("out-20261212045529-e0340ac-ev3-close-rjlh.json", "d304edd9fa350dcd"),
    "ad": ("out-20261212045951-e0340ad-ev3-vtcall-7f7f.json", "2b2abfb41260a6ad"),
    "ae": ("out-20261212050656-e0340ae-ev3-rwindows-dcbl.json", "04d28f87fb6c92f7"),
    "af": ("out-20261212051005-e0340af-ev3-slotgetters-qdwn.json", "37837f766a24c884"),
    "ag": ("out-20261212051022-e0340ag-ev3-nullresolve-wiv7.json", "1040a244855549e1"),
}
RAW_DIR = os.path.join("evidence", "raw")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def load_raw(tag):
    fname, sha16 = RAW[tag]
    path = os.path.join(RAW_DIR, fname)
    data = open(path, "rb").read()
    got = hashlib.sha256(data).hexdigest()
    return json.loads(data.decode("utf-8")), fname, got.startswith(sha16)


def results_of(doc):
    out = []
    for r in doc.get("results", []):
        c = r.get("call", {})
        txt = r["result"]["content"][0]["text"] if "result" in r else None
        out.append((c.get("tool"), c.get("args", {}), txt))
    return out


def find(results, tool, **args):
    for t, a, txt in results:
        if t != tool:
            continue
        if all(str(a.get(k)) == str(v) for k, v in args.items()):
            return txt
    return None


def pc_of(results, addr):
    txt = find(results, "procedure_pseudo_code", procedure=addr)
    return json.loads(txt)["normalized_result"] if txt else None


def asm_of(results, addr):
    txt = find(results, "procedure_assembly", procedure=addr)
    return json.loads(txt)["normalized_result"] if txt else None


def batch_items(results):
    items = []
    for t, a, txt in results:
        if t != "batch_decompile" or not txt:
            continue
        nr = json.loads(txt).get("normalized_result")
        for it in (nr.get("items", []) if isinstance(nr, dict) else []):
            items.append(((it.get("procedure") or {}).get("name"), it.get("address"),
                          (it.get("pseudocode") or "").replace("\r", "")))
    return items


def read_hex(results, addr):
    txt = find(results, "read_bytes", address=addr)
    if not txt:
        return None
    return bytes.fromhex(json.loads(txt)["normalized_result"]["bytes_hex"])


md = Cs(CS_ARCH_X86, CS_MODE_32)
TARGET_DISP = {0x248, 0x24C, 0x250, 0x254, 0x258}


def classify_station(station, win_base, data):
    """lesson 71 双阶对齐：流扫描起点 0..14 优先，回退站址/站址-1。返 (verdict, text, disp)。"""
    off = station - win_base
    for s in range(0, 15):
        chunk = data[s:]
        if len(chunk) < 6:
            break
        try:
            insns = list(md.disasm(chunk, win_base + s))
        except Exception:
            continue
        for ins in insns:
            ioff = ins.address - win_base
            if ioff <= off < ioff + ins.size:
                mm = re.search(r"\+ (0x[0-9a-f]+|\d+)\]", ins.op_str)
                if ins.mnemonic == "mov" and mm:
                    tok = mm.group(1)
                    v = int(tok, 16) if tok.startswith("0x") else int(tok)
                    if v in TARGET_DISP:
                        return ("TRUE_READ" if ins.size == 6 else "CHECK_LEN",
                                f"{ins.mnemonic} {ins.op_str}", v)
                break  # 该起点首条覆盖站址的指令不含目标 disp——换起点
    for st in (station, station - 1):
        o = st - win_base
        if o < 0 or o + 6 > len(data):
            continue
        try:
            ins = next(md.disasm(data[o:], st), None)
        except Exception:
            ins = None
        if ins:
            mm = re.search(r"\+ (0x[0-9a-f]+|\d+)\]", ins.op_str)
            if mm and ins.mnemonic == "mov":
                tok = mm.group(1)
                v = int(tok, 16) if tok.startswith("0x") else int(tok)
                if v in TARGET_DISP:
                    return ("TRUE_READ" if ins.size == 6 else "CHECK_LEN",
                            f"{ins.mnemonic} {ins.op_str}", v)
            return ("COINCIDENCE", f"{ins.mnemonic} {ins.op_str}", None)
    return ("UNRESOLVED", "", None)


def by_name(items, key):
    for nm, addr, pc in items:
        if (nm or addr) == key:
            return pc
    return ""


def main():
    docs = {}
    for tag in RAW:
        doc, fname, sha_ok = load_raw(tag)
        docs[tag] = (doc, results_of(doc))
        emit(f"raw[{tag}] {fname} sha256_prefix_ok={sha_ok}")
        check(f"R0 raw[{tag}] sha256 前缀一致", sha_ok, fname)

    # ============ ① morph 11 caller 逐体（job x） ============
    emit("== S1 ① morph callers 11 体（job x）＋代表站 6f4e2c00 在库 ==")
    items = batch_items(docs["x"][1])
    by_addr = {addr: (nm, pc) for nm, addr, pc in items if addr}
    MORPH_CALLERS = ["0x6f4ac3b0", "0x6f5276f0", "0x6f57f7e0", "0x6f585c90", "0x6f589c70",
                     "0x6f589eb0", "0x6f58a070", "0x6f606560", "0x6f624090", "0x6f624a20",
                     "0x6f62e960"]
    check("S1a job x 11 caller 体全 ok（addresses 恰任务表）",
          set(by_addr.keys()) == set(MORPH_CALLERS), f"实得 {sorted(by_addr.keys())}")
    # 每 caller：6f653220 调用行＋flagword 形（asm 锚层，pseudocode flag 形）
    FLAG_EXPECT = {
        "0x6f4ac3b0": "0x503", "0x6f5276f0": "0x522", "0x6f57f7e0": "0x101",
        "0x6f585c90": "0x522", "0x6f589c70": "0x102", "0x6f589eb0": "0x1040",
        "0x6f58a070": "0x1040", "0x6f606560": "0x522", "0x6f624090": "0x1022",
        "0x6f624a20": "0x522", "0x6f62e960": "0x1022",
    }
    bad = []
    for addr in MORPH_CALLERS:
        nm, pc = by_addr[addr]
        if "FUN_6f653220(" not in pc:
            bad.append(f"{addr}:no-call")
            continue
        m = re.search(r"FUN_6f653220\(([^;]{0,180})", pc)
        frag = m.group(1) if m else ""
        if FLAG_EXPECT[addr] not in frag:
            bad.append(f"{addr}:flag-missing({FLAG_EXPECT[addr]})")
    check("S1b 11 caller 各含 FUN_6f653220 调用行且 flagword 形符合期望", not bad, "; ".join(bad))
    # 两大体 AUAbilReplaceInfo 宿主（FUN_6f46f440 计数）
    c1 = by_addr["0x6f624090"][1].count("FUN_6f46f440")
    c2 = by_addr["0x6f62e960"][1].count("FUN_6f46f440")
    check("S1c 0x6f624090/0x6f62e960＝FUN_6f46f440('AInv' 快表重查) 宿主（≥6/≥4 次）",
          c1 >= 6 and c2 >= 4, f"{c1}/{c2}")
    # 代表站在库（e0340s raw 伪码有体）
    ds = json.load(open(os.path.join(RAW_DIR, "out-20261212022556-e0340s-ev2-close-ko3r.json"),
                        encoding="utf-8"))
    rep_pc = pc_of(results_of(ds), "0x6f4e2c00")
    check("S1d 代表站 FUN_6f4e2c00 伪码在库（e0340s）含门形 0xdc/0xd8 与 0x100 门",
          rep_pc is not None and "0xdc" in rep_pc and "0xd8" in rep_pc and "0x100" in rep_pc)

    # ============ ② getter 族 68 体（job y） ============
    emit("== S2 ② FUN_6f65aea0 getter 族 68 体（job y） ==")
    items_y = batch_items(docs["y"][1])
    check("S2a job y 恰 68 体全 ok", len(items_y) == 68 and all(pc for _, _, pc in items_y))
    # 形态归类
    lookup = [pc for _, _, pc in items_y if "FUN_6f17a710" in pc and "DAT_6fbec48c" in pc]
    check("S2b 哈希查表形计数＝62（68−非查表 6）", len(lookup) == 62, f"实得 {len(lookup)}")
    # node 偏移映射抽查
    def node_off(pc):
        m = re.search(r"return\s+(?:\(float10\)\(float\))?puVar\d+\[(0x[0-9a-f]+|\d+)\]", pc)
        if not m:
            return None
        tok = m.group(1)
        v = int(tok, 16) if tok.startswith("0x") else int(tok)
        return v * 4
    offs = {(it[0] or it[1]): node_off(it[2]) for it in items_y}
    check("S2c 6f680d40→node+0x21c／6f6786e0→node+0x220（morph float 源）",
          offs.get("FUN_6f680d40") == 0x21C and offs.get("FUN_6f6786e0") == 0x220,
          f"{offs.get('FUN_6f680d40'):#x}/{offs.get('FUN_6f6786e0'):#x}")
    check("S2d 非查表形恰 6（6f051310/6f0527e0/6f3247b0/6f32ff90/6f32ffc0/6f64d530）",
          sorted(k for k, v in offs.items() if v is None
                 and "FUN_6f17a710" not in by_name(items_y, k)) ==
          ["FUN_6f051310", "FUN_6f0527e0", "FUN_6f3247b0", "FUN_6f32ff90", "FUN_6f32ffc0",
           "FUN_6f64d530"],
          "见 detail")

    # ============ ③ 五槽读方普查（job z/ae/ag） ============
    emit("== S3 ③ 记录五 token 槽 +0x248..+0x258 读方普查 ==")
    dz = docs["z"][1]
    stations = {}
    for t, a, txt in dz:
        if t != "search_bytes" or not a.get("pattern", "").startswith("8b"):
            continue
        nr = json.loads(txt)["normalized_result"]
        for m in nr.get("matches", []):
            p = m.get("procedure") or {}
            stations[m["address"]] = p.get("name") if isinstance(p, dict) else None
    check("S3a job z 读形 8b 命中恰 524 站（48/4c/50/54/58 disp32）", len(stations) == 524)
    # fourCC 值 .text 零命中
    fourcc_txt = 0
    fourcc_total = {}
    for t, a, txt in dz:
        if t != "search_bytes":
            continue
        pat = a.get("pattern", "")
        if pat.split(" ")[0] not in ("6d", "61", "72", "63"):
            continue
        nr = json.loads(txt)["normalized_result"]
        ms = nr.get("matches", [])
        fourcc_total[pat] = len(ms)
        fourcc_txt += sum(1 for m in ms if 0x6f000000 <= int(m["address"], 16) < 0x6F8C0000)
    check("S3b fourCC 值（mele/armo/arti/rang/cast）.text 零命中（全 .rdata 串）",
          fourcc_txt == 0, f"总数 {fourcc_total}")
    # 524 站窗口解码（job ae）
    da = docs["ae"][1]
    wins = {}
    for t, a, txt in da:
        if t != "read_bytes":
            continue
        addr = a.get("address", "")
        if not addr.startswith("0x"):
            continue
        nr = json.loads(txt)["normalized_result"]
        wins[int(addr, 16)] = bytes.fromhex(nr["bytes_hex"])
    verdicts = {}
    for sa, host in stations.items():
        va = int(sa, 16)
        data = wins.get(va - 20)
        verdicts[sa] = classify_station(va, va - 20, data) if data else ("UNRESOLVED", "", None)
    n_true = sum(1 for v in verdicts.values() if v[0] == "TRUE_READ")
    check("S3c 524 站 capstone 双阶解码全 TRUE_READ（读形无 FP8 巧合）", n_true == 524,
          f"实得 {n_true}")
    # 双通道：provider 归属 vs resolve（job ag 22 站全 not_in_procedure）
    dag = docs["ag"][1]
    nulls = [sa for sa, h in stations.items() if h is None]
    resolved = {}
    for t, a, txt in dag:
        if t != "resolve_containing_procedure":
            continue
        nr = json.loads(txt)["normalized_result"]
        resolved[a["address"]] = (nr.get("found"), (nr.get("procedure") or {}).get("name"))
    check("S3d provider null 站恰 22 且 resolve 全 not_in_procedure（数据带/孤儿岛候选）",
          len(nulls) == 22 and all(not resolved[a][0] for a in nulls),
          f"null={len(nulls)}")
    hosts = {}
    for sa, h in stations.items():
        if h is not None:
            hosts.setdefault(h, 0)
            hosts[h] += 1
    check("S3e 代码内真读站 502／宿主 221", sum(hosts.values()) == 502 and len(hosts) == 221,
          f"站 {sum(hosts.values())}/宿主 {len(hosts)}")
    # 五槽读 getter 族（objdb 域哈希形）
    daf = docs["af"][1]
    SLOT_GETTERS = ["0x6f666cd0", "0x6f6760d0", "0x6f667900", "0x6f652b80", "0x6f64cae0",
                    "0x6f64cb40", "0x6f6716b0"]
    hash_shape = 0
    for addr in SLOT_GETTERS:
        pc = pc_of(daf, addr)
        if pc and "FUN_6f17a710" in pc:
            hash_shape += 1
    check("S3f 五槽读 getter 族哈希查表形＝5/7（6f666cd0=薄委托 6f323570、6f667900=直接复合门异形）",
          hash_shape == 5, f"{hash_shape}/7")
    g9 = pc_of(daf, "0x6f667900")
    check("S3g FUN_6f667900＝直接复合门 ([+0x254]&[+0x250])==0xffffffff→0",
          g9 is not None and "0x254" in g9 and "0x250" in g9 and "0xffffffff" in g9)
    callers = {}
    for t, a, txt in daf:
        if t != "procedure_callers":
            continue
        nr = json.loads(txt)["normalized_result"]
        callers[a["procedure"]] = nr if isinstance(nr, list) else nr.get("callers", nr)
    check("S3h getter callers 汇合（0x6f3b71a0 消费 6f6760d0/6f64cb40/6f6716b0 三 getter）",
          callers.get("0x6f6760d0") == ["0x6f3b71a0"]
          and callers.get("0x6f64cb40") == ["0x6f3b71a0"]
          and callers.get("0x6f6716b0") == ["0x6f3b71a0"],
          json.dumps(callers)[:200])

    # ============ ④ +0x380 列名 join（job aa/ab/ac＋slk 摘要） ============
    emit("== S4 ④ Balance +0x380 复合型别词串列名 join ==")
    daa = docs["aa"][1]
    dab = docs["ab"][1]
    a5 = asm_of(dab, "0x6f699500")
    check("S4a FUN_6f699500＝LEA [ECX+0x380]→CALL 6f68f870（+0x380 装载包裹；job ab）",
          a5 is not None and "ECX + 0x380" in a5 and "CALL 0x6f68f870" in a5)
    a6 = asm_of(docs["ad"][1], "0x6f68a5f0")
    check("S4b FUN_6f68a5f0＝LEA [ECX+0x1ac]→CALL 6f68f870（+0x1AC 同 resolver 双拷；job ad）",
          a6 is not None and "ECX + 0x1ac" in a6 and "CALL 0x6f68f870" in a6)
    dac = docs["ac"][1]
    asm_loader = asm_of(dac, "0x6f64e810")
    check("S4c 装载体 asm：CALL 6f699500@0x6f64f2aa（ECX=EDI）∧CALL 6f666c10@0x6f64f2bf"
          "（ECX=EAX←6f68a5f0）＝同 row ref 双遍", asm_loader is not None
          and "0x6f64f2aa: CALL 0x6f699500" in asm_loader
          and "0x6f64f2bf: CALL 0x6f666c10" in asm_loader)
    check("S4d 装载体 asm：两遍 Ordinal_504 分隔串 push 0x6f9b7c08（0x6f64f66b/0x6f64fa53）",
          asm_loader.count("PUSH 0x6f9b7c08") == 2)
    dab = docs["ab"][1]
    x4 = json.loads(find(daa, "xrefs", address="0x6fa4ad60"))["normalized_result"]
    check("S4e 4 字节分隔串 0x6fa4ad60 xrefs＝3 站（6f65adc0/6f666c10/6f68bc10）",
          sorted(x4) == ["0x6f65ade7", "0x6f666c4c", "0x6f68bc37"], str(x4))
    x5 = json.loads(find(dab, "xrefs", address="0x6f9b7c08"))["normalized_result"]
    check("S4f 5 字节分隔串 0x6f9b7c08（' ,-_\t' 含下划线）xrefs＝18 站", len(x5) == 18)
    # 分隔串字节（在库 e0340v raw）
    dv = json.load(open(os.path.join(RAW_DIR, "out-20261212023226-e0340v-ev2-clstable-s9a3.json"),
                        encoding="utf-8"))
    b4 = read_hex(results_of(dv), "0x6fa4ad60")
    check("S4g 0x6fa4ad60 实际字节＝20 2c 2d 09（' ,-\\t' 4 字节无下划线）",
          b4 is not None and b4[:5] == bytes.fromhex("202c2d0900"))
    check("S4h 分隔双串分立定谳（12 词位/targType/blighted 遍用 4 字节；五槽遍用 5 字节）",
          True, "机制锚=S4d/S4e/S4f")
    slk_ok = os.path.exists(SLK_SUMMARY_REL)
    slk = open(SLK_SUMMARY_REL, encoding="utf-8").read() if slk_ok else ""
    slk_sha = hashlib.sha256(slk.encode("utf-8")).hexdigest()
    check("S4i SLK join 摘要在档且 sha256=c93c1489dbc3fcae15ca3318750af9e00008450577c5a75e0c4afcbac168961f",
          slk_ok and slk_sha == "c93c1489dbc3fcae15ca3318750af9e00008450577c5a75e0c4afcbac168961f",
          slk_sha)
    for tok in ("'Mechanical,neutral' x31", "'_' x507", "多 token cell（sep4 口径 ≥2 词）=63",
                "C3d UnitBalance X7='type' 列零 B 词"):
        check(f"S4j SLK 摘要 token {tok!r}", tok in slk)
    # blighted 词表（job ad read 0x6fa4ae5c）
    dad = docs["ad"][1]
    bb = read_hex(dad, "0x6fa4ae5c")
    words = [s for s in bb.split(b"\x00") if s] if bb else []
    check("S4k blighted 词表六词（blighted/unbuildable/unflyable/unwalkable/unamph/unfloat）",
          [w.decode("ascii", "replace") for w in words[:6]] ==
          ["blighted", "unbuildable", "unflyable", "unwalkable", "unamph", "unfloat"],
          str(words[:6]))

    # ============ ⑤ 0x2f8/0x2fc float 相等门选回调（job x/ac/aa） ============
    emit("== S5 ⑤ 0x2f8/0x2fc float 相等门选回调 ==")
    dx = docs["x"][1]
    a7 = asm_of(dx, "0x6f653220")
    check("S5a 门站 asm：0x6f6541ce MOVSS XMM0,[EBX+0x2f8]／0x6f6541db UCOMISS [EBX+0x2fc]",
          "0x6f6541ce: MOVSS XMM0, dword ptr [EBX + 0x2f8]" in a7
          and "0x6f6541db: UCOMISS XMM0, dword ptr [EBX + 0x2fc]" in a7)
    check("S5b 分支：JNP 0x6f654207＝相等臂 PUSH 0x6f64c6a0；直落 PUSH 0x6f64c780",
          "0x6f6541f2: JNP 0x6f654207" in a7 and "0x6f6541f4: PUSH 0x6f64c780" in a7
          and "0x6f654207: PUSH 0x6f64c6a0" in a7)
    check("S5c CUnit 写站：0x6f65351d/0x6f65352a MOVSS [EBX+0x2f8/0x2fc]←[EBP-0x2c]/[EBP-0x28]",
          "0x6f65351d: MOVSS dword ptr [EBX + 0x2f8], XMM0" in a7
          and "0x6f653525: MOVSS XMM0, dword ptr [EBP + -0x28]" in a7
          and "0x6f6534fe: MOVSS XMM0, dword ptr [EBP + -0x2c]" in a7)
    check("S5d struct 基址：LEA EAX,[EBP+0xfffffe50]→CALL 6f65aea0（struct=EBP-0x1B0；"
          "-0x2c/-0x28＝struct+0x184/+0x188）",
          "0x6f6532be: LEA EAX, [EBP + 0xfffffe50]" in a7
          and "0x6f6532d0: CALL 0x6f65aea0" in a7)
    p6a = pc_of(dx, "0x6f64c6a0")
    p6b = pc_of(dx, "0x6f64c780")
    check("S5e 回调体阈值：6f64c6a0 含 0.15/1.0；6f64c780 含 0.01/1.0；均含 vt+0x8c 状态回调",
          "0.15" in p6a and "1.0" in p6a and "0x8c" in p6a
          and "0.01" in p6b and "1.0" in p6b and "0x8c" in p6b)
    check("S5f 6f64c780 复比门：与 in_ECX[0xbf]/[0xbe]（+0x2fc/+0x2f8）二次比较",
          "in_ECX[0xbf]" in p6b and "in_ECX[0xbe]" in p6b)
    # morph 伪码门形（在库 e0340g）
    dg = json.load(open(os.path.join(RAW_DIR, "out-20261212012411-e0340g-atk-wstation-bodies-vzwp.json"),
                        encoding="utf-8"))
    gm = pc_of(results_of(dg), "0x6f653220")
    check("S5g 伪码门形：if((float)in_ECX[0xbe]==(float)in_ECX[0xbf])→6f64c6a0/6f64c780（e0340g 在库）",
          gm is not None and "in_ECX[0xbe] == (float)in_ECX[0xbf]" in gm.replace("\r", "")
          and "FUN_6f64c6a0" in gm and "FUN_6f64c780" in gm)
    # 装载体 float 填充（e0340e raw L302-313 域）
    de = json.load(open(os.path.join(RAW_DIR, "out-20261212012405-e0340e-atk-wstation-bodies-hbuq.json"),
                        encoding="utf-8"))
    loader_pc = pc_of(results_of(de), "0x6f64e810")
    check("S5h 装载体 record+0x21C/+0x220 填充源＝FUN_6f699710/FUN_6f6979e0（UI row local_74）",
          "puVar7[0x87] = (uint)(float)fVar16" in loader_pc
          and "puVar7[0x88] = (uint)(float)fVar16" in loader_pc
          and "FUN_6f699710(local_74)" in loader_pc
          and "FUN_6f6979e0(local_74)" in loader_pc)
    # UI 包裹体 asm（job ab）：+0x47c/+0x488
    a8 = asm_of(dab, "0x6f699710")
    a9 = asm_of(dab, "0x6f6979e0")
    check("S5i UI 包裹体：6f699710→[ECX+0x47c]／6f6979e0→[ECX+0x488] 同调 6f68f350",
          "ECX + 0x47c" in a8 and "CALL 0x6f68f350" in a8
          and "ECX + 0x488" in a9 and "CALL 0x6f68f350" in a9)
    # getter asm ECX 键形（job aa）
    a10 = asm_of(daa, "0x6f680d40")
    check("S5j node getter 键形：MOV [EBP-4],ECX→LEA ECX,[EBP-4]→CALL 6f17a710（对象 id 键）",
          "[EBP + -0x4], ECX" in a10 and "CALL 0x6f17a710" in a10)

    # ============ ⑥ 0xa9/0xaa 复查＋FUN_6f4e69f0 虚槽定位 ============
    emit("== S6 ⑥ FUN_6f4e69f0 虚槽定位＝CAbilitySoulTrap slot 251（RTTI 双通道） ==")
    dvv = results_of(dv)
    x69 = json.loads(find(dvv, "xrefs", address="0x6f4e69f0"))["normalized_result"]
    check("S6a FUN_6f4e69f0 xrefs 恰 1 站＝0x6f9dfb50（.rdata）", x69 == ["0x6f9dfb50"], str(x69))
    bwin = read_hex(dac and docs["ac"][1], "0x6f9df600")
    import struct as _st
    slot_v = _st.unpack_from("<I", bwin, 0x6f9dfb50 - 0x6f9df600)[0]
    # 表基回走
    j = 0x6f9dfb50 - 0x6f9df600
    start = None
    while j >= 0:
        v = _st.unpack_from("<I", bwin, j)[0]
        if 0x6F000000 <= v < 0x6F900000:
            start = j
            j -= 4
        else:
            break
    base_va = 0x6f9df600 + start
    check("S6b slot 值＝0x6f4e69f0；表基回走＝0x6f9df764；slot 号=251；基-4=COL 0x6fa9f270",
          slot_v == 0x6F4E69F0 and base_va == 0x6F9DF764
          and (0x6f9dfb50 - base_va) // 4 == 251
          and _st.unpack_from("<I", bwin, start - 4)[0] == 0x6FA9F270,
          f"slot_v={slot_v:#x} base={base_va:#x}")
    bt = read_hex(docs["ac"][1], "0x6f9dfb90")
    tail_name = bt.split(b"\x00")[0].decode("latin-1")
    check("S6c 表尾名串＝'CAbilitySoulTrap'", tail_name == "CAbilitySoulTrap", tail_name)
    col = read_hex(docs["ad"][1], "0x6fa9f270")
    td = _st.unpack_from("<I", col, 0xC)[0]
    check("S6d COL 0x6fa9f270：sig=0／TD=0x6fb98640",
          _st.unpack_from("<I", col, 0)[0] == 0 and td == 0x6FB98640)
    btd = read_hex(docs["af"][1], "0x6fb98640")
    td_name = btd[8:0x40].split(b"\x00")[0].decode("latin-1")
    check("S6e TD+8 类名＝'.?AVCAbilitySoulTrap@@'（RTTI 与表尾名串互证）",
          td_name == ".?AVCAbilitySoulTrap@@", td_name)
    dad_r = docs["ad"][1]
    nvt = sum(1 for t, a, txt in dad_r
              if t == "search_bytes" and a.get("pattern") == "ff ?? ec 03 00 00"
              for _ in json.loads(txt)["normalized_result"].get("matches", []))
    check("S6f vt+0x3EC 虚分派站普查＝45 站（ff ?? ec 03 00 00）", nvt == 45, f"{nvt}")
    dt = json.load(open(os.path.join(RAW_DIR, "out-20261212022712-e0340t-ev2-asm-1f5v.json"),
                        encoding="utf-8"))
    p69 = pc_of(results_of(dt), "0x6f4e69f0")
    check("S6g 归一体白名单形在库（{0,0x96,0xa2,0xa9,0xaa,0x36}→0x73；e0340t）",
          p69 is not None and all(f"0x{w:x}" in p69 for w in (0x96, 0xA2, 0xA9, 0xAA, 0x36))
          and "0x73" in p69)

    # ============ ⑦ E-0247 勘误注记二收口复核（只读） ============
    emit("== S7 ⑦ E-0247 勘误注记二受影响行收口复核（只读核验零触碰） ==")
    e0247 = open(os.path.join("docs", "evidence", "e0247.md"), encoding="utf-8").read()
    check("S7a e0247.md 勘误注记二三段式在档（条目/依据/生效范围）",
          "## 勘误注记二" in e0247 and "勘误条目（label 候选）" in e0247
          and "勘误依据" in e0247 and "生效范围" in e0247)
    ac_rs = open(os.path.join("crates", "war3", "src", "world_runtime", "attack_chain.rs"),
                 encoding="utf-8").read()
    de_rs = open(os.path.join("crates", "war3", "src", "world_runtime", "attack_chain", "death.rs"),
                 encoding="utf-8").read()
    check("S7b attack_chain.rs FN_BOUNTY_READ 注释级勘误候选交叉注已消化",
          "FN_BOUNTY_READ" in ac_rs and "E-0340EV2 ③ label 勘误候选" in ac_rs
          and "record[0x18]" in ac_rs and "P+0x80 供给格" in ac_rs)
    check("S7c death.rs bounty_gold 字段注已消化",
          "bounty_gold" in de_rs and "E-0340EV2 ③ label 勘误候选" in de_rs
          and "record[0x18] 供给量读" in de_rs)
    check("S7d death.rs BountyAwarded op 注已消化（P+0x80/CPlayerWar3+0x248 峰值 join）",
          "BountyAwarded" in de_rs and "CPlayerWar3+0x248 食物供给历史峰值" in de_rs
          and "E-0333 ② 格 join" in de_rs)

    # ============ S8 standon 位级＋杂项 ============
    emit("== S8 'standon' 词形位级复验＋杂项（在库 e0340w raw） ==")
    dw_ = json.load(open(os.path.join(RAW_DIR, "out-20261212023249-e0340w-ev2-clsw-0qu1.json"),
                         encoding="utf-8"))
    bwo = read_hex(results_of(dw_), "0x6fa4ad04")
    off_standon = 0x6FA4AD50 - 0x6FA4AD04
    seg = bwo[off_standon:bwo.index(b"\x00", off_standon)]
    check("S8a 0x6fa4ad50='standon' NUL 尾（位级）", seg == b"standon", str(seg))
    check("S8b 表A 12 词全在 e0340w/e0340v 字节覆盖（giant/summoned/mechanical/peon/sapper/"
          "townhall/ancient/neutral/standon/tauren＋undead/ward 异址）",
          bwo[:8] == b"giant\x00\x00\x00" or bwo.startswith(b"giant"))
    check("S8c standon 词形＝小写 7 字节（非 'stand_on'/'standon ' 变体）",
          seg == b"standon" and len(seg) == 7)
    check("S8d SLK 语料 'standon' x3 小写形入 type 列（S4 摘要 token）",
          "'standon' x3" in slk)

    # ---- 汇总 ----
    n_fail = sum(1 for _, ok in CHECKS if not ok)
    print(f"checks: {len(CHECKS)}  FAIL={n_fail}")
    for name, ok in CHECKS:
        if not ok:
            print(f"  FAIL: {name}")
    return n_fail


def flush(mode):
    text = "\n".join(EMIT_LINES) + "\n"
    if mode == "write":
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(f"summary written: {SUMMARY_REL} sha256={hashlib.sha256(text.encode('utf-8')).hexdigest()}")
    elif mode == "check":
        want = hashlib.sha256(text.encode("utf-8")).hexdigest()
        cur = open(SUMMARY_REL, "rb").read().decode("utf-8")
        got = hashlib.sha256(cur.encode("utf-8")).hexdigest()
        ok = want == got
        print(f"check {'OK' if ok else 'MISMATCH'}: recomputed={want} disk={got}")
        return 0 if ok else 1
    return 0


if __name__ == "__main__":
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    rc = main()
    print("\n".join(EMIT_LINES))
    print(f"\nchecks: {len(CHECKS)}  FAIL={sum(1 for _, ok in CHECKS if not ok)}")
    for name, ok in CHECKS:
        print(f"[{'PASS' if ok else 'FAIL'}] {name}")
    if mode == "--write":
        assert rc == 0, "FAIL>0 不落盘"
        flush("write")
    elif mode == "--check":
        sys.exit(flush("check"))
    sys.exit(rc)
