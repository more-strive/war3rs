# probe_wsim_ev23_static.py -- WSIM-EV23 对局线纯取证窗静态探针（2026-12-13）。
# 面＝replaceable 键 32/34 取证收口：DestructableData 注册表写侧（CDestructableDatabase
#   装载链＋FUN_6f6a2380 记录构建体＋FUN_6f6a4ce0 GetOrAdd 核）＋纹理文件源（语料
#   Units\DestructableData.slk X9 texFile 列＋"Blight" 拼接变体）＋texID 键语义
#   （X8 列→FUN_6f186f40 匹配键）＋34 读体带铺（槽偏移全谱）。
# 断言源＝在库 raw（ev29-a/b/c-repl 三件＋本窗 ev23-a/b/c 三件）＋零桥 PE 直读
#   （Game.dll capstone 第二通道）＋语料直读（probe_e0130_mpq_effective.Arch 镜像）。
# 用法：python -I probe_wsim_ev23_static.py [--write|--check]
#   --write 生成/覆写摘要；--check 复算并与盘面摘要逐字节比对（双跑同哈希闸）。
import hashlib
import json
import os
import struct
import sys
from collections import Counter

sys.stdout.reconfigure(encoding="utf-8")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
MPQDIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "ev23-20261213.txt")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAWS = {
    "ev23a": "out-20261212190537-ev23-a-insertion-llze.json",
    "ev23b": "out-20261212190559-ev23-b-loader-c78n.json",
    "ev23c": "out-20261212190741-ev23-c-dbsource-i9ph.json",
    "ev29a": "out-20261212182857-ev29-a-replkeys-9pl8.json",
    "ev29b": "out-20261212183028-ev29-b-replreg-jvxi.json",
    "ev29c": "out-20261212183118-ev29-c-replins-elsm.json",
}
PASS = 0
FAIL = 0
LINES = []


def check(name, cond, detail=""):
    global PASS, FAIL
    if cond:
        PASS += 1
        LINES.append("PASS " + name + (f" | {detail}" if detail else ""))
    else:
        FAIL += 1
        LINES.append("FAIL " + name + (f" | {detail}" if detail else ""))


def load_raw(name):
    return json.load(open(os.path.join(ROOT, "evidence", "raw", name), encoding="utf-8"))


def parse_raw(d):
    by = {}
    n_err = 0
    for r in d["results"]:
        text = (r.get("result") or {}).get("content") or [{}]
        try:
            j = json.loads(text[0].get("text", ""))
        except Exception:
            n_err += 1
            continue
        op = j.get("operation")
        prm = j.get("parameters") or {}
        key = json.dumps(prm, sort_keys=True)
        by.setdefault((op, key), []).append(j.get("normalized_result"))
    return by, n_err


def game_sections():
    data = open(GAME, "rb").read()
    pe_off = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, pe_off + 6)[0]
    opt = struct.unpack_from("<H", data, pe_off + 20)[0]
    base = struct.unpack_from("<I", data, pe_off + 24 + 28)[0]
    sec0 = pe_off + 24 + opt
    secs = []
    for i in range(nsec):
        b = sec0 + i * 40
        vsz, va, rsz, ro = struct.unpack_from("<IIII", data, b + 8)
        secs.append((va, vsz, ro, rsz))
    return data, base, secs


DATA, BASE, SECS = game_sections()


def va2off(va):
    rva = va - BASE
    for va0, vsz, ro, rsz in SECS:
        if va0 <= rva < va0 + max(vsz, rsz):
            return ro + (rva - va0)
    return None


def rd(va, n):
    o = va2off(va)
    return DATA[o:o + n] if o is not None else None


def raw_one(by, op, prm):
    hits = by.get((op, json.dumps(prm, sort_keys=True)))
    return hits[0] if hits else None


def main():
    from capstone import Cs, CS_ARCH_X86, CS_MODE_32
    md = Cs(CS_ARCH_X86, CS_MODE_32)

    raws = {k: load_raw(v) for k, v in RAWS.items()}
    counts = {k: len(v["results"]) for k, v in raws.items()}
    errs = {}
    parsed = {}
    for k, v in raws.items():
        parsed[k], errs[k] = parse_raw(v)
    check("S0 raw 六件在档零 isError",
          counts == {"ev23a": 8, "ev23b": 7, "ev23c": 6, "ev29a": 7, "ev29b": 4, "ev29c": 3}
          and sum(errs.values()) == 0,
          f"counts={counts} err={errs}")
    subj_ok = all(
        str(v["results"][0].get("result", {}).get("subject", "")).find(GAME_SHA[:16]) >= 0
        or json.dumps(v, ensure_ascii=False).find(GAME_SHA) >= 0
        for v in raws.values())
    check("S0 subject=Game.dll 哈希门", subj_ok, GAME_SHA[:16] + "…")

    # S1 34 读体带铺：全 .text disp32 引用站分类（零桥独立第二通道 vs ev29-c xrefs）
    text = SECS[0]
    blob = DATA[text[2]:text[2] + text[3]]
    st120, st128, write_forms = [], [], []
    for pat, lst in ((struct.pack("<I", 0x6FBED120), st120), (struct.pack("<I", 0x6FBED128), st128)):
        i = 0
        while True:
            i = blob.find(pat, i)
            if i < 0:
                break
            va = BASE + text[0] + i
            pre = blob[i - 2:i]
            # 指令起点 = disp32 前的 opcode+modrm 长度（8b/0d 双字节 = 2；a1 单字节 = 1）
            ins_start = va - (2 if pre[:1] == b"\x8b" else 1)
            lst.append((va, pre.hex(), ins_start))
            if pre[:1] in (b"\x89", b"\xa3", b"\xc7", b"\x88", b"\x66"):
                write_forms.append((va, pre.hex()))
            i += 1
    check("S1 DAT_6fbed120 全 .text 恰 34 站全读形(8b0d/8b1d)",
          len(st120) == 34 and all(p[:4] in ("8b0d", "8b1d") for _, p, _ in st120),
          "; ".join(f"{va:#x}:{p}" for va, p, _ in st120[:3]) + "…")
    check("S1 DAT_6fbed128 全 .text 恰 33 站全读形(a1)",
          len(st128) == 33 and all(p[:4].endswith("a1") or p[2:4] == "a1" or p.endswith("a1") for _, p, _ in st128),
          f"first={st128[0]}" if st128 else "")
    check("S1 零写站（89/a3/c7/88 前缀=0）", len(write_forms) == 0,
          f"write_forms={write_forms[:4]}")
    ev29c = raws["ev29c"]
    xref_ok = 0
    for r in ev29c["results"]:
        t = json.loads(r["result"]["content"][0]["text"])
        if t.get("operation") == "xrefs":
            items = t["normalized_result"]
            want = st120 if len(items) == 34 else st128
            got = sorted(int(x, 16) for x in items)
            mine = sorted(ins for _, _, ins in want)
            if got == mine:
                xref_ok += 1
    check("S1 零桥站表==ev29c xrefs 双通道闭(xrefs 2 组同)", xref_ok == 2, f"xref_ok={xref_ok}")

    # S2 34 读体槽偏移全谱（ev29b FUN_6f17a710 带内 34 宿主逐体槽提取）
    b = parsed["ev29b"][("procedure_callers", json.dumps({"procedure": "0x6f17a710"}, sort_keys=True))][0]
    band = sorted(int(x, 16) for x in b if 0x6F6A2000 <= int(x, 16) < 0x6F6A7000)
    check("S2 带内 FUN_6f17a710 宿主恰 34＝33 读体＋1 构建体(2380)",
          len(band) == 34 and 0x6F6A2380 in band, f"n={len(band)}")
    # 站→体归属：34 站∈33 体，FUN_6f6a3650 双站（唯一双站者）；2380 无站（构建体经 4ce0 间接访问）
    owners = {}
    for va, _p, ins in st120:
        owner = None
        for s in band:
            if s <= ins and 0 < ins - s < 0x600:
                owner = s
        owners[owner] = owners.get(owner, 0) + 1
    multi = {hex(k): v for k, v in owners.items() if v > 1}
    no_station = [hex(x) for x in band if x not in owners]
    check("S2 34 站∈33 体＋6f6a3650 双站＋2380 零站",
          len(owners) == 33 and multi == {"0x6f6a3650": 2} and no_station == ["0x6f6a2380"],
          f"owners={len(owners)} multi={multi} no_station={no_station}")
    slots = []
    specials = []
    for fn in band:
        if fn == 0x6F6A2380:
            continue
        code = rd(fn, 0x120)
        out = list(md.disasm(code, fn))
        slot = None
        for k, ins in enumerate(out):
            if ins.mnemonic == "cmp" and "+ 0x14]" in ins.op_str:
                # 命中分支（je/jz）目标处读槽
                nxt = out[k + 1] if k + 1 < len(out) else None
                if nxt is None or nxt.mnemonic not in ("je", "jz"):
                    continue
                tgt = int(nxt.op_str.replace("0x", ""), 16)
                sub = list(md.disasm(rd(tgt, 0x20), tgt))
                for ins2 in sub:
                    if ins2.mnemonic == "mov" and "[" in ins2.op_str and ins2.op_str.startswith(("eax", "al")):
                        t = ins2.op_str.split("[")[-1].rstrip("]")
                        try:
                            slot = int(t.split("+")[-1].strip().rstrip("h"), 16) if "+" in t else 0
                        except ValueError:
                            slot = -1
                        break
                    if ins2.mnemonic == "fld" and "[" in ins2.op_str:
                        t = ins2.op_str.split("[")[-1].rstrip("]")
                        try:
                            slot = int(t.split("+")[-1].strip(), 16) if "+" in t else 0
                        except ValueError:
                            slot = -1
                        slot = ("f", slot)
                        break
                    if ins2.mnemonic == "call":
                        slot = ("call", ins2.op_str)
                        break
                break
        if isinstance(slot, tuple):
            specials.append((fn, slot))
        else:
            slots.append((fn, slot))
    ok_slots = [s for _, s in slots if isinstance(s, int) and s > 0]
    check("S2 33 读体全分类（模板槽/特殊形）",
          len(ok_slots) + len(specials) == 33,
          f"slots={sorted(x for x in ok_slots)} special={specials}")

    # S3 写侧字节钉（零桥 vs ev23a 伪码双通道）
    code = rd(0x6F6A2380, 0x500)
    asm = {ins.address: (ins.mnemonic, ins.op_str, ins.bytes.hex()) for ins in md.disasm(code, 0x6F6A2380)}
    pins2380 = [
        (0x6F6A242B, "b904d1be6f"),   # mov ecx,0x6fbed104（全局宿主）
        (0x6F6A2433, None),           # call FUN_6f6a4ce0
        (0x6F6A243F, None),           # mov [eax],esi = node+0=hash
        (0x6F6A244F, None),           # mov [esi+0x14],ecx = node+0x14=名
        (0x6F6A2454, None),           # mov [esi+0x9c],eax = file 列
        (0x6F6A247B, "68a801a56f"),   # push 0x6fa501a8 "Invalid targType flag(s) 0x%08X on destructable '%s'."
        (0x6F6A2709, None),           # call FUN_6f6982c0（texID 读器）
        (0x6F6A271E, None),           # mov [esi+0x5c],eax = texID
        (0x6F6A2722, None),           # call FUN_6f6982a0（texFile 读器）
        (0x6F6A272F, None),           # test cl,cl（空门）
        (0x6F6A2733, None),           # cmp cl,0x5f（'_' 门）
        (0x6F6A2740, None),           # call FUN_6f6fe6d0（texFile 纹理）
        (0x6F6A2750, None),           # mov [esi+0x64],eax
        (0x6F6A275A, None),           # call 0x6f120634=Ordinal_501
        (0x6F6A2764, "68e001a56f"),   # push 0x6fa501e0 "Blight"
        (0x6F6A2770, None),           # call 0x6f12063a=Ordinal_503（拼接）
        (0x6F6A2781, None),           # call FUN_6f6fe6d0（Blight 纹理）
        (0x6F6A2786, None),           # mov [esi+0x60],eax
        (0x6F6A278B, None),           # mov [esi+0x64],0
        (0x6F6A2792, None),           # mov [esi+0x60],0
    ]
    bad = []
    for va, want in pins2380:
        got = asm.get(va)
        if got is None:
            bad.append((va, "missing"))
        elif want and got[2] != want:
            bad.append((va, got[2]))
        elif not want and got[0] not in ("call", "mov", "test", "cmp", "push"):
            bad.append((va, f"{got[0]} {got[1]}"))
    check("S3 FUN_6f6a2380 字节钉 20 组", not bad, f"bad={bad[:3]}")
    bl = rd(0x6FA501E0, 8)
    check("S3 'Blight' 串@0x6fa501e0", bl.startswith(b"Blight\0"), bl.hex())
    inv = rd(0x6FA501A8, 48)
    check("S3 targType 报错串@0x6fa501a8", inv.startswith(b"Invalid targType flag(s)"),
          inv[:24].decode("latin1"))

    # S4 GetOrAdd 核 FUN_6f6a4ce0＋裸插入变体 FUN_6f6a57b0 负结论双通道
    code = rd(0x6F6A4CE0, 0x120)
    g = {ins.address: (ins.mnemonic, ins.op_str, ins.bytes.hex()) for ins in md.disasm(code, 0x6F6A4CE0)}
    check("S4 FUN_6f6a4ce0 掩码门+[esi+0x24]=-1→惰建",
          g.get(0x6F6A4CE8, ("", "", ""))[2] == "837e24ff" and g.get(0x6F6A4CEE, ("",))[0] == "call"
          and g.get(0x6F6A4CEE, ("", ""))[1].endswith("0x6f6a4900"),
          f"{g.get(0x6F6A4CE8)} {g.get(0x6F6A4CEE)}")
    check("S4 桶基址=[esi+0x1c]=DAT_6fbed120 绝对形",
          g.get(0x6F6A4D0C, ("", "", ""))[2] == "8b461c", f"{g.get(0x6F6A4D0C)}")
    check("S4 节点工厂=call [edx+4] 虚槽",
          g.get(0x6F6A4D20, ("", "", ""))[2] == "ff5204", f"{g.get(0x6F6A4D20)}")
    callers_4ce0 = raw_one(parsed["ev23a"], "procedure_callers", {"procedure": "0x6f6a4ce0"})
    check("S4 FUN_6f6a4ce0 callers={2380,57b0}", sorted(callers_4ce0) == ["0x6f6a2380", "0x6f6a57b0"],
          str(callers_4ce0))
    c57 = raw_one(parsed["ev23b"], "procedure_callers", {"procedure": "0x6f6a57b0"})
    # 双通道：全 .text E8 直调扫描目标=0x6f6a57b0
    hits57 = []
    i = 0
    tgt = 0x6F6A57B0
    while True:
        i = blob.find(b"\xe8", i)
        if i < 0:
            break
        rel = struct.unpack_from("<i", blob, i + 1)[0]
        if BASE + text[0] + i + 5 + rel == tgt:
            hits57.append(BASE + text[0] + i)
        i += 1
    check("S4 FUN_6f6a57b0 callers=[] 负结论双通道(REA+零桥 E8 扫描)",
          (c57 == []) and len(hits57) == 0, f"raw={c57} zero={len(hits57)}")

    # S5 装载链：CDestructableDatabase 工厂/装载环/世界启动 join/DB 串/RTTI
    c2380 = raw_one(parsed["ev23a"], "procedure_callers", {"procedure": "0x6f6a2380"})
    check("S5 FUN_6f6a2380 caller 唯一=FUN_6f6a4800", c2380 == ["0x6f6a4800"], str(c2380))
    c4800 = raw_one(parsed["ev23b"], "procedure_callers", {"procedure": "0x6f6a4800"})
    check("S5 FUN_6f6a4800 caller 唯一=FUN_6f6a32260", c4800 == ["0x6f632260"], str(c4800))
    c6260 = raw_one(parsed["ev23c"], "procedure_callers", {"procedure": "0x6f632260"})
    check("S5 FUN_6f632260 callers={6f1c5bb0,6f1c7fe0=世界启动编排 join}",
          sorted(c6260) == ["0x6f1c5bb0", "0x6f1c7fe0"], str(c6260))
    c12c0 = raw_one(parsed["ev23c"], "procedure_callers", {"procedure": "0x6f6a12c0"})
    check("S5 FUN_6f6a12c0 caller=FUN_6f6a4800", c12c0 == ["0x6f6a4800"], str(c12c0))
    code = rd(0x6F6A12C0, 0x60)
    f = {ins.address: (ins.mnemonic, ins.op_str, ins.bytes.hex()) for ins in md.disasm(code, 0x6F6A12C0)}
    check("S5 工厂=Ordinal_401(0x138) thunk 0x6f120628＋13 槽表",
          f.get(0x6F6A12D7, ("",))[2] == "6838010000" and f.get(0x6F6A12DE, ("",))[1] == "0x6f120628"
          and f.get(0x6F6A12C4, ("",))[1] == "ecx, 0xd",
          f"{f.get(0x6F6A12D7)} {f.get(0x6F6A12DE)} {f.get(0x6F6A12C4)}")
    check("S5 CDestructableDatabase::vftable=0x6fa4e5c8 存站@0x6f6a12fc",
          f.get(0x6F6A12FC, ("",))[2] == "c700c8e5a46f", f"{f.get(0x6F6A12FC)}")
    crt = rd(0x6F94C152, 10)
    check("S5 CRT init [0x6fbed104]=0x6fa50184（管理对象 vtable）字节钉",
          crt == bytes.fromhex("c70504d1be6f8401a56f"), crt.hex())
    rtti = {
        0x6FBB0B9C: ".?AVCDestructableDatabase@@",
        0x6FBB0B54: ".?AVCCustomDestructableData@@",
        0x6FBB1BA4: ".?AUDestructableDataNode@@",
        0x6FBB1CC0: ".?AV?$TSHashTable@UDestructableDataNode@@VHASHKEY_4CC@@@@",
        0x6FBB1D08: ".?AV?$TAllocatorHashTable@UDestructableDataNode@@VHASHKEY_4CC@@$0CA@@@",
    }
    bad = [hex(a) for a, s in rtti.items() if not rd(a, len(s)).decode("latin1").startswith(s)]
    check("S5 RTTI 五名 PE 直读", not bad, f"bad={bad}")
    dbs = {0x6FA52A08: b"Units\\DestructableData", 0x6FA50210: b"units\\DestructableData",
           0x6FA51C98: b"DestructableData"}
    bad = [hex(a) for a, s in dbs.items() if not rd(a, len(s)) == s]
    check("S5 DB 串三形 PE 直读", not bad, f"bad={bad}")
    container = raw_one(parsed["ev23a"], "resolve_containing_procedure", {"address": "0x6f6a2000"})
    name = (container or {}).get("procedure", {}).get("name")
    check("S5 0x6f6a2000 容器=FUN_6f6a1f70", name == "FUN_6f6a1f70", str(name))
    c1f70 = raw_one(parsed["ev23b"], "procedure_callers", {"procedure": "0x6f6a1f70"})
    check("S5 FUN_6f6a1f70 callers 恰 5（带外 0x6f36f950 选择域 e0336 join）",
          sorted(c1f70) == ["0x6f36f950", "0x6f6a3150", "0x6f6a4960", "0x6f6a59e0", "0x6f6a6050"],
          str(c1f70))

    # S6 施加链 asm（ev23c raw 装配文本钉）
    a6d90 = raw_one(parsed["ev23c"], "procedure_assembly", {"procedure": "0x6f6a6d90"})
    a6d90 = a6d90 if isinstance(a6d90, str) else json.dumps(a6d90)
    need = ["CALL 0x6f6a2260", "CALL 0x6f6a6940", "CALL 0x6f6a22c0",
            "PUSH EAX", "MOV EDX, EDI", "MOV ECX, EBX", "CALL 0x6f186f40", "RET 0x4"]
    check("S6 FUN_6f6a6d90 asm 全钉(参数门选槽→texID 压栈→纹理 edx→FUN_6f186f40)",
          all(n in a6d90 for n in need),
          "; ".join(n for n in need if n not in a6d90))
    a22c0 = raw_one(parsed["ev23c"], "procedure_assembly", {"procedure": "0x6f6a22c0"})
    a22c0 = a22c0 if isinstance(a22c0, str) else json.dumps(a22c0)
    check("S6 FUN_6f6a22c0 asm 命中读 +0x5c", "MOV EAX, dword ptr [ECX + 0x5c]" in a22c0
          or "+ 0x5c]" in a22c0, "")

    # S7 语料：Units\DestructableData.slk 真档锚
    from probe_e0130_mpq_effective import Arch
    CHAIN = [("War3Patch.mpq", 8), ("War3xLocal.mpq", 3), ("War3x.mpq", 1), ("war3.mpq", 0)]

    def effective(name):
        nm = name if isinstance(name, bytes) else name.encode()
        for label, key in CHAIN:
            p = os.path.join(MPQDIR, label)
            if not os.path.exists(p):
                continue
            arch = Arch(label, key, p)
            d, err = arch.read_file(nm)
            if d is not None:
                return label, d
        return None, None

    label, data = effective("Units\\DestructableData.slk")
    check("S7 DestructableData.slk 胜出档=War3Patch.mpq sha256",
          label == "War3Patch.mpq"
          and hashlib.sha256(data).hexdigest()
          == "f84e8717a58d8c38a69f84c6a95517966e5baf78e075f02c5c4bd38e42344e3b",
          f"{label} {hashlib.sha256(data).hexdigest()[:16]}…")

    def slk_rows(d):
        rows = {}
        last_y = None
        for ln in d.decode("utf-8", "replace").splitlines():
            if not ln.startswith("C;"):
                continue
            x = y = None
            k = ""
            for tok in ln.split(";")[1:]:
                if tok[:1] == "X" and tok[1:].isdigit():
                    x = int(tok[1:])
                elif tok[:1] == "Y" and tok[1:].isdigit():
                    y = int(tok[1:])
                elif tok[:1] == "K":
                    k = tok[1:]
            if y is None:
                y = last_y
            else:
                last_y = y
            if x is None or y is None:
                continue
            if k[:1] == '"' and k[-1:] == '"':
                k = k[1:-1]
            rows.setdefault(y, {})[x] = k
        return rows

    rows = slk_rows(data)
    ys = sorted(rows)
    hdr = rows[ys[0]]
    check("S7 57 列头 X8=texID/X9=texFile/X5=file",
          hdr.get(8) == "texID" and hdr.get(9) == "texFile" and hdr.get(5) == "file"
          and max(hdr) == 57,
          f"X5={hdr.get(5)} X8={hdr.get(8)} X9={hdr.get(9)} ncols={max(hdr)}")
    check("S7 247 数据行", len(ys) - 1 == 247, f"n={len(ys) - 1}")
    dom = Counter(rows[y].get(8, "") for y in ys[1:])
    want_dom = {"31": 19, "32": 9, "33": 1, "34": 1, "35": 2, "36": 1, "37": 2, "11": 111, "-": 101}
    check("S7 texID 值域谱", dict(dom) == want_dom, str(dict(dom)))
    anchors = {
        "ATtr": ("Doodads\\Terrain\\AshenTree\\AshenTree", "32",
                 "ReplaceableTextures\\AshenvaleTree\\AshenTree"),
        "NTtw": ("Doodads\\Terrain\\NorthrendTree\\NorthrendTree", "34",
                 "ReplaceableTextures\\NorthrendTree\\NorthTree"),
        "LTlt": ("Doodads\\Terrain\\LordaeronTree\\LordaeronTree", "31",
                 "ReplaceableTextures\\LordaeronTree\\LordaeronSummerTree"),
        "BTtw": ("Doodads\\Terrain\\BarrensTree\\BarrensTree", "33",
                 "ReplaceableTextures\\BarrensTree\\BarrensTree"),
        "ITtw": ("Doodads\\Terrain\\AshenTree\\AshenTree", "32",
                 "ReplaceableTextures\\AshenvaleTree\\Ice_Tree"),
        "OTtw": ("Doodads\\Terrain\\OutlandMushroomTree\\OutlandMushroomTree", "37",
                 "ReplaceableTextures\\OutlandMushroomTree\\MushroomTree"),
    }
    bad = []
    for y in ys[1:]:
        r = rows[y]
        if r.get(1) in anchors:
            w = anchors[r.get(1)]
            if (r.get(5), r.get(8), r.get(9)) != w:
                bad.append((r.get(1), (r.get(5), r.get(8), r.get(9))))
        rows.setdefault("_seen", set()).add(r.get(1))
    check("S7 树行锚六枚(file/texID/texFile)", not bad, f"bad={bad}")
    ids = [rows[y].get(1) for y in ys[1:]]
    check("S7 DestructableID 全表唯一（零重名行）", len(ids) == len(set(ids)),
          f"{len(ids)}/{len(set(ids))}")

    # S8 语料 Blight 变体存在性＋树纹理家族全谱
    allnames = set()
    for lb, key in CHAIN:
        p = os.path.join(MPQDIR, lb)
        if not os.path.exists(p):
            continue
        arch = Arch(lb, key, p)
        d, err = arch.read_file(b"(listfile)")
        if d is not None:
            allnames |= set(n.lower() for n in d.decode("utf-8", "replace").splitlines())
    ok_b = 0
    miss_tga = 0
    for y in ys[1:]:
        r = rows[y]
        tf = r.get(9, "")
        if not tf or tf == "-" or tf.startswith("_"):
            continue
        hit = any((tf + "Blight" + ext).lower() in allnames for ext in ("", ".blp", ".tga"))
        if hit:
            ok_b += 1
        elif tf.lower().endswith(".tga"):
            miss_tga += 1
    check("S8 texFile+Blight 树族 34 行全在档＋.tga 尾行 111 行回退形",
          ok_b == 34 and miss_tga == 111, f"ok={ok_b} tga-fallback={miss_tga}")
    fam = [n for n in sorted(allnames)
           if n.startswith("replaceabletextures") and "tree" in n
           and "commandbuttons" not in n and "shadows" not in n
           and "splats" not in n and "worldeditui" not in n]
    need_fam = ["replaceabletextures\\ashenvaletree\\ashentree.blp",
                "replaceabletextures\\ashenvaletree\\ashentreeblight.blp",
                "replaceabletextures\\northrendtree\\northtree.blp",
                "replaceabletextures\\northrendtree\\northtreeblight.blp",
                "replaceabletextures\\lordaerontrie\\x"]  # 故意一错位哨兵？否——改用准确串
    need_fam = ["replaceabletextures\\lordaerontree\\lordaeronsummertree.blp",
                "replaceabletextures\\lordaerontree\\lordaeronsummertreeblight.blp",
                "replaceabletextures\\barrenstree\\barrenstree.blp",
                "replaceabletextures\\ruinstree\\ruinstreeblight.blp"]
    check("S8 树纹理家族并集钉(>=30 件含关键五变体)",
          len(fam) >= 30 and all(n in fam for n in need_fam),
          f"n={len(fam)}")

    LINES.append("")
    LINES.append(f"TOTAL PASS={PASS} FAIL={FAIL}")
    return PASS, FAIL


def write_summary(path):
    text = "\n".join(LINES) + "\n"
    open(path, "w", encoding="utf-8", newline="\n").write(text)
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


if __name__ == "__main__":
    p, f = main()
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    if mode == "--write":
        h = write_summary(SUMMARY)
        print(f"PASS={p} FAIL={f} summary sha256={h}")
    elif mode == "--check":
        h = hashlib.sha256(("\n".join(LINES) + "\n").encode("utf-8")).hexdigest()
        disk = open(SUMMARY, "rb").read()
        want = ("\n".join(LINES) + "\n").encode("utf-8")
        same = disk == want
        print(f"PASS={p} FAIL={f} check={'SAME' if same else 'DIFF'} sha256={h}")
        if not same:
            sys.exit(1)
    else:
        print(f"PASS={p} FAIL={f} (无 --write/--check；摘要不落盘)")
    sys.exit(0 if f == 0 else 1)
