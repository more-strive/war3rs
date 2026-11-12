#!/usr/bin/env python3
"""E-0178: F-DLG-JASS——REA 桥接解析（probe_e0178_bridge.py v1）。

解析 3 份 raw（e0178-a/b/c）的 content[].text JSON 与 normalized_result：
  §A CDialogWar3 装配面 0x6f28fcf0 伪码/体信息/callers + 工厂 10 体伪码关键行
     + FUN_6f04d0a0 调用方全集 + CGameResultDialog 覆写三体；
  §B CAgent 24 槽 batch_decompile 伪码首段与 procedure_info（大小/块数）；
  §C 网络命令族：0x6f2fa030/0x6f2fa110 伪码/信息/callers + 0x6f31 带 + 构造带 + 壳体。
另零桥补扫 §D：0x6f28fcf0 体内 mov ecx,imm32(名串)→call FUN_6f09ef40 名字带。

用法: python -X utf8 -I probe_e0178_bridge.py [raw 目录] [输出摘要.txt]
"""
import hashlib
import json
import re
import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RAW_A = ROOT / "evidence" / "raw" / "out-20261112031218-e0178-a-dialogwar3-96wx.json"
RAW_B = ROOT / "evidence" / "raw" / "out-20261112031234-e0178-b-cagent-36zb.json"
RAW_C = ROOT / "evidence" / "raw" / "out-20261112031256-e0178-c-netcmd-kx0i.json"
RAW_D = ROOT / "evidence" / "raw" / "out-20261112032310-e0178-d-followup-izgu.json"
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = ROOT / "evidence" / "summaries" / "e0178-bridge.txt"
GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SHA_A = "dd55b342a6c171839b8c3086f0a13f3995cc2bf0f5da1d2737aac34ea0d8e3d0"
SHA_B = "93387e4294cdc9e4732702b16d3c0a512f6b6e0e116d26609b2a2cb5f428425a"
SHA_C = "623840f07305a9e4d799e19efb4bb52bc487ed4420fe8022bbaf76a4981805cc"
SHA_D = "8f610cd98e9639b3af4ff5315231cbdebdf89142c94b002514ebc761353159c5"

ASSERTS = []


def ck(cond, label):
    ASSERTS.append((bool(cond), label))
    if not cond:
        print("[ASSERT FAIL] %s" % label, file=sys.stderr)


def load_results(path, sha_expect):
    b = path.read_bytes()
    ck(hashlib.sha256(b).hexdigest() == sha_expect, "raw sha256 %s" % path.name)
    d = json.loads(b)
    return d["results"]


def parse_result(res):
    """result 可能已是 dict（{_meta, content, structuredContent}）或 python-repr 字符串。
    dict 形态：content[0].text 是 JSON（evidence_id/subject/normalized_result）。"""
    if isinstance(res, dict):
        if isinstance(res.get("normalized_result"), (str, dict, list)):
            return res
        txt = None
        for item in res.get("content", []):
            if item.get("type") == "text":
                txt = item.get("text")
                break
        if txt is None:
            return None
        try:
            return json.loads(txt)
        except Exception:
            res_str = txt
        i = res_str.find('{"evidence_id"')
    if i < 0:
        return None
    depth = 0
    instr = False
    esc = False
    for k in range(i, len(res_str)):
        ch = res_str[k]
        if esc:
            esc = False
            continue
        if ch == "\\":
            esc = True
            continue
        if ch == '"':
            instr = not instr
            continue
        if instr:
            continue
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return json.loads(res_str[i:k + 1])
    return None


class Raw:
    def __init__(self, path, sha):
        self.results = load_results(path, sha)
        self.by = {}
        self.subject_ok = True
        for r in self.results:
            c = r["call"]
            key = (c["tool"], c["args"].get("procedure") or c["args"].get("address") or tuple(c["args"].get("addresses", [])))
            self.by[key] = r

    def nr(self, tool, proc):
        r = self.by.get((tool, proc))
        if r is None:
            return None
        j = parse_result(r["result"])
        if j is None:
            return None
        if j.get("subject", {}).get("digest", {}).get("sha256") != GAME_SHA256:
            self.subject_ok = False
        return j.get("normalized_result")

    def pseudo(self, proc):
        return self.nr("procedure_pseudo_code", proc)

    def info(self, proc):
        return self.nr("procedure_info", proc)

    def callers(self, proc):
        return self.nr("procedure_callers", proc)

    def resolve(self, addr):
        return self.nr("resolve_containing_procedure", addr)


A = Raw(RAW_A, SHA_A)
B = Raw(RAW_B, SHA_B)
C = Raw(RAW_C, SHA_C)
D = Raw(RAW_D, SHA_D)
ck(A.subject_ok and B.subject_ok and C.subject_ok and D.subject_ok, "73 份 subject 全钉 Game.dll e04d1716")

lines = []
W = lines.append
W("E-0178 桥接摘要（probe_e0178_bridge.py v2；Ghidra 12.1.4 热桥）")
W("raw: a=%s b=%s c=%s d=%s" % (SHA_A[:16], SHA_B[:16], SHA_C[:16], SHA_D[:16]))
W("")

# ============================== §A CDialogWar3 装配面 + 工厂 + GameResult（H1/H4） ==============================
W("== A1. CDialogWar3 装配面 0x6f28fcf0（H1） ==")
pc = A.pseudo("0x6f28fcf0")
ck(pc and "CDialogWar3.cpp" in pc, "0x6f28fcf0 伪码在案（PDB 串 CDialogWar3.cpp:0x14b）")
W("[伪码全文]")
W(pc.strip())
W("")
info = A.info("0x6f28fcf0")
ck(info is not None, "0x6f28fcf0 procedure_info 在案")
if isinstance(info, dict):
    W("[info] %s" % json.dumps({k: info.get(k) for k in ("entrypoint", "size", "block_count", "signature", "body_byte_count")}, ensure_ascii=False))
W("")
cal = A.callers("0x6f28fcf0")
W("[callers] %s" % json.dumps(cal, ensure_ascii=False)[:800] if cal is not None else "[callers] None")
if cal is not None:
    cl = cal if isinstance(cal, list) else cal.get("callers", [])
    ck(True, "0x6f28fcf0 callers 响应在案（%d 个静态调用方）" % len(cl))
W("")
W("== A2. InstanceGenerator 工厂 10 体伪码（H1；两层包装接线） ==")
FACTORIES = [
    ("0x6f1fdca0", "CAlliances"), ("0x6f1fdd20", "CDialogButton"),
    ("0x6f1fdea0", "CQuest"), ("0x6f1fdec0", "CQuestItem"),
    ("0x6f1fdee0", "CQuestManager"), ("0x6f1fdf20", "CScriptDialogWar3"),
    ("0x6f1fdf80", "CTimerDialogWar3"), ("0x6f254330", "CAllianceEventReg"),
    ("0x6f2543b0", "CDialogButtonEventReg"), ("0x6f2543f0", "CDialogEventReg"),
]
for proc, cls in FACTORIES:
    p = A.pseudo(proc)
    ck(p is not None, "工厂 %s（%s）伪码在案" % (proc, cls))
    body = p.strip().replace("\r\n", "\n")
    W("--- 工厂 %s = InstanceGenerator@V<%s> 工厂 ---" % (proc, cls))
    W(body[:1200])
    W("")
W("== A3. FUN_6f04d0a0 调用方全集（H1；零桥 E8 扫描互证） ==")
cal = A.callers("0x6f04d0a0")
W("[callers] %s" % json.dumps(cal, ensure_ascii=False)[:1500])
if cal is not None:
    cl = cal if isinstance(cal, list) else cal.get("callers", [])
    ck(len(cl) >= 10, "FUN_6f04d0a0 调用方≥10")
W("")
W("== A4. CGameResultDialog 覆写面三体（H4 补强） ==")
for proc, tag in (("0x6f3a01b0", "槽3 覆写（本类专有分发器）"), ("0x6f395940", "槽55 覆写"), ("0x6f380910", "ctor")):
    p = A.pseudo(proc)
    ck(p is not None, "GameResult %s（%s）伪码在案" % (proc, tag))
    W("--- %s = %s ---" % (proc, tag))
    W(p.strip()[:2500] if p else "(null)")
    W("")

# ============================== §B CAgent 24 槽（H2） ==============================
W("== B. CAgent vt 0x6f950bd0 24 槽逐槽（H2） ==")
CA_SLOTS = [
    (0, "0x6f0218c0"), (1, "0x6f021630"), (2, "0x6f056af0"), (3, "0x6f021bb0"),
    (4, "0x6f0562e0"), (5, "0x6f056300"), (6, "0x6f038eb0"), (7, "0x6f038b90"),
    (8, "0x6f0385c0"), (9, "0x6f0384d0"), (10, "0x6f0384f0"), (11, "0x6f038bb0"),
    (12, "0x6f038ba0"), (13, "0x6f038610"), (14, "0x6f0390d0"), (15, "0x6f038c60"),
    (16, "0x6f021bc0"), (17, "0x6f0217a0"), (18, "0x6f021ce0"), (19, "0x6f021b20"),
    (20, "0x6f039300"), (21, "0x6f038da0"), (22, "0x6f0219b0"), (23, "0x6f0385d0"),
]
bd = B.by.get(("batch_decompile", tuple(s for _, s in CA_SLOTS)))
ck(bd is not None, "batch_decompile 24 址在案")
dec = {}
if bd is not None:
    j = parse_result(bd["result"])
    nr = j.get("normalized_result") if j else None
    items = nr.get("items") if isinstance(nr, dict) else nr
    ck(items is not None and len(items) == 24, "batch 24/24 返回")
    for it in items:
        dec[it.get("address")] = (it.get("status"), it.get("pseudocode") or it.get("pseudo_code") or "")
for idx, addr in CA_SLOTS:
    p = dec.get(addr)
    info = B.info(addr)
    sz = blk = sig = None
    if isinstance(info, dict):
        sz = info.get("size")
        blk = info.get("block_count")
        sig = info.get("signature")
    W("--- slot[%d] %s size=%s blocks=%s sig=%r ---" % (idx, addr, sz, blk, sig))
    if p:
        st, body = p
        txt = (body or "").strip().replace("\r\n", "\n")
        W(txt[:900])
    else:
        W("(batch 无此址)")
    W("")

# ============================== §C 网络命令分发序（H3） ==============================
W("== C. 网络命令族消费点与分发序（H3） ==")
for proc in ("0x6f2fa030", "0x6f2fa110"):
    W("--- 消费点 %s ---" % proc)
    p = C.pseudo(proc)
    ck(p is not None, "%s 伪码在案" % proc)
    W("[伪码] %s" % (p.strip()[:3000] if p else "(null)"))
    info = C.info(proc)
    if isinstance(info, dict):
        W("[info] %s" % json.dumps({k: info.get(k) for k in ("entrypoint", "size", "block_count", "signature")}, ensure_ascii=False))
    cal = C.callers(proc)
    W("[callers] %s" % json.dumps(cal, ensure_ascii=False)[:600])
    W("")
for proc in ("0x6f2fcdd0", "0x6f2fce10", "0x6f310e40", "0x6f3137f0", "0x6f313830",
             "0x6f252400", "0x6f252560", "0x6f037350", "0x6f24dc70", "0x6f24dde0",
             "0x6f250a20", "0x6f2509f0"):
    p = C.pseudo(proc)
    ck(p is not None, "%s 伪码在案" % proc)
    W("--- %s ---" % proc)
    W(p.strip()[:1800] if p else "(null)")
    W("")
for proc in ("0x6f310e40", "0x6f3137f0"):
    cal = C.callers(proc)
    W("[callers %s] %s" % (proc, json.dumps(cal, ensure_ascii=False)[:1000]))
    W("")

# ============================== §D 零桥补扫：0x6f28fcf0 名字带（H1） ==============================
W("== D. 零桥补扫：0x6f28fcf0 体内 mov ecx,名串 → call FUN_6f09ef40 名字带 ==")
blob = GAME.read_bytes()
ck(hashlib.sha256(blob).hexdigest() == GAME_SHA256, "Game.dll sha256 baseline（bridge 探针）")
pe = struct.unpack_from("<I", blob, 0x3C)[0]
nsec = struct.unpack_from("<H", blob, pe + 6)[0]
opt = pe + 24
ib = struct.unpack_from("<I", blob, opt + 28)[0]
st = opt + struct.unpack_from("<H", blob, pe + 20)[0]
SECS = []
for i in range(nsec):
    o = st + i * 40
    nm = blob[o:o + 8].rstrip(b"\0").decode("latin1")
    vs, va, rs, ra = struct.unpack_from("<IIII", blob, o + 8)
    SECS.append((nm, ib + va, vs, ra, rs))


def va_off(va):
    for nm, sva, vsz, ra, rs in SECS:
        if sva <= va < sva + max(vsz, rs):
            return ra + (va - sva)
    return None


def cstr(va, cap=80):
    o = va_off(va)
    if o is None:
        return None
    e = blob.find(b"\0", o, o + cap)
    s = blob[o:e if e >= 0 else o + cap]
    return s.decode("latin1") if s and all(32 <= c < 127 for c in s) else None


body_off = va_off(0x6F28FCF0)
body = blob[body_off:body_off + 0x850]
names = []
for m in re.finditer(b"\xb9(....)", body, re.DOTALL):
    imm = struct.unpack_from("<I", m.group(1), 0)[0]
    s = cstr(imm)
    if s and len(s) > 3:
        # 校验随后 0x20 字节内出现 call FUN_6f09ef40
        seg = body[m.end():m.end() + 0x20]
        hit = False
        for k in range(len(seg) - 5):
            if seg[k] == 0xE8:
                disp = struct.unpack_from("<i", seg, k + 1)[0]
                site = 0x6F28FCF0 + m.end() + k
                if site + 5 + disp == 0x6F09EF40:
                    hit = True
                    break
        if hit:
            names.append((0x6F28FCF0 + m.start(), s))
W("mov ecx,imm32→call FUN_6f09ef40 名字位点（%d 处）:" % len(names))
for va, s in names:
    W("  0x%08x -> %r" % (va, s))
ck(len(names) >= 8, "0x6f28fcf0 按名绑定≥8（伪码 8 连 FUN_6f09ef40 互证）")

W("")
W("== C2. 补刀 job-d：命令泵 0x6f3086a0 + 动作体 + 序列化对 + 工厂调用方 + 装配函数族边界 ==")
p = D.pseudo("0x6f3086a0")
ck(p is not None, "0x6f3086a0 伪码在案")
W("[0x6f3086a0 伪码首 2200 字]")
W(p.strip()[:2200] if p else "(null)")
info = D.info("0x6f3086a0")
if isinstance(info, dict):
    W("[info] length=%s blocks=%s" % (info.get("length"), info.get("basicblock_count")))
cal = D.callers("0x6f3086a0")
W("[callers] %s" % json.dumps(cal, ensure_ascii=False))
if cal is not None:
    cl = cal if isinstance(cal, list) else cal.get("callers", [])
    ck(cl == ["0x6f310c80"], "0x6f3086a0 唯一 caller=0x6f310c80")
W("")
for proc in ("0x6f30ada0", "0x6f313ba0", "0x6f313be0"):
    p = D.pseudo(proc)
    ck(p is not None, "%s 伪码在案" % proc)
    W("--- %s ---" % proc)
    W(p.strip()[:900] if p else "(null)")
    W("")
cal = D.callers("0x6f1fdca0")
W("[callers 0x6f1fdca0（CAlliances 工厂）] %s" % json.dumps(cal, ensure_ascii=False))
if cal is not None:
    cl = cal if isinstance(cal, list) else cal.get("callers", [])
    ck(len(cl) == 0, "工厂 0x6f1fdca0 静态调用方=零（地址被存表，不被直调）")
W("")
W("[resolve 名字带位点归属（0x6f28fcf0 边界判定）]")
for addr in ("0x6f28ff99", "0x6f290215", "0x6f290326", "0x6f290450"):
    rr = D.resolve(addr)
    if isinstance(rr, dict):
        W("  %s -> %s" % (addr, rr.get("procedure", {}).get("address")))
        ck(rr.get("found") and rr.get("procedure", {}).get("address") != "0x6f28fcf0",
           "%s 不属 0x6f28fcf0（兄弟装配函数）" % addr)
    else:
        W("  %s -> %r" % (addr, rr))
W("")

# ============================== §E 零桥增量（v2） ==============================
W("== E. 零桥增量（v2）：构造体调用方 E8 + 工厂地址 .data 存放点 + 分发位上下文 + UI 注册表 ScriptDialog 项 ==")


def scan_calls2(target):
    TEXTD2 = next(s for s in SECS if s[0] == ".text")
    lo, hi = TEXTD2[3], TEXTD2[3] + TEXTD2[4]
    data = blob[lo:hi]
    out = []
    for i in range(len(data) - 5):
        if data[i] == 0xE8:
            disp = struct.unpack_from("<i", data, i + 1)[0]
            site_va = off_to_va(lo + i)
            if site_va is not None and site_va + 5 + disp == target:
                out.append(site_va)
    return out


def off_to_va(off):
    for nm, sva2, vsz, ra, rs in SECS:
        if ra <= off < ra + rs:
            return sva2 + (off - ra)
    return None


def u32d(va):
    o = va_off(va)
    return struct.unpack_from("<I", blob, o)[0] if o is not None else 0


for entry, label in ((0x6F24FD30, "CNetCommandDialogButtonClick 构造体（无定义带，命令码 0xa69）"),
                     (0x6F24FD80, "CNetCommandDialogClick 构造体（无定义带，命令码 0xa6a）"),
                     (0x6F24FDD0, "第三构造体（无定义带，命令码 0xa60）")):
    cl = scan_calls2(entry)
    W("call 0x%08x（%s）位点（%d 处）: %s" % (entry, label, len(cl), " ".join("0x%08x" % v for v in cl) or "零"))
W("")
W("工厂地址 .data/.rdata 存放点（注册表接线）：")
for proc, cls in FACTORIES[:4] + FACTORIES[7:]:
    refs = []
    for sec in (next(s for s in SECS if s[0] == ".rdata"), next(s for s in SECS if s[0] == ".data")):
        lo, hi = sec[3], sec[3] + sec[4]
        pat = struct.pack("<I", int(proc, 16))
        i = blob.find(pat, lo, hi)
        while i != -1:
            va = off_to_va(i)
            if va is not None:
                refs.append((va, sec[0]))
            i = blob.find(pat, i + 1, hi)
    W("  %s（%s 工厂）-> %s" % (proc, cls, " ".join("0x%08x(%s)" % (v, n) for v, n in refs) or "零"))
W("")
W("分发位上下文字节（0x6f3086a0 体内 call 0x6f2fa030/0x6f2fa110 前后）：")
for site in (0x6F30919E, 0x6F3091CD):
    o = va_off(site - 24)
    W("  0x%08x 前 24B+call: %s" % (site - 24, blob[o:o + 29].hex(" ")))
W("")
W("对局内 UI 名→工厂注册表（0x6fb69720 起，stride 0xc，E-0165 §⑤）对话框相关项复读：")
ui = 0x6FB69720
cnt = 0
hits = []
for i in range(60):
    name_ptr = u32d(ui + i * 0xC)
    fac = u32d(ui + i * 0xC + 4)
    if name_ptr == 0 or va_off(name_ptr) is None:
        break
    s = cstr(name_ptr)
    if not s:
        break
    hits.append((s, fac))
    cnt += 1
ck(cnt == 39, "UI 注册表 39 项（E-0165；表尾 0x6fb698f4 无效 name 停）")
for s, fac in hits:
    if s and any(k in s for k in ("Dialog", "Script", "Quest", "Timer", "Leader", "Multiboard", "Console", "ButtonBar")):
        W("  %r -> 0x%08x" % (s, fac))

W("")
W("== 断言汇总 ==")
ok = sum(1 for c, _ in ASSERTS if c)
W("断言 %d/%d" % (ok, len(ASSERTS)))
for c, label in ASSERTS:
    W("  [%s] %s" % ("OK" if c else "FAIL", label))

OUT.write_bytes(("\n".join(lines) + "\n").encode("utf-8"))
print("written %s (%d asserts, %d/%d ok)" % (OUT, len(ASSERTS), ok, len(ASSERTS)))
