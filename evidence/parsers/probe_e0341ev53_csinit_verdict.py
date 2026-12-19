# -*- coding: utf-8 -*-
"""MENU-E0341-EV53（E-0341 增补 EV53）探针：cs_init 0x6f157040「cookie」称谓勘正候选裁定。

e0341.md:912（EV12 事实E12-④）称 0x6f86c772 站为「cookie call FUN_6f157040」；R243/e0291
定谳 0x6f157040＝cs_init＝InitializeCriticalSection(this) 转发体（非 cookie 原语）＝勘正候选。
本探针机械复核定谳：零桥 capstone＋PE 直读＋在库 raw/伪码伪影对拍。
运行：python -I evidence/parsers/probe_e0341ev53_csinit_verdict.py --write|--check
摘要：evidence/summaries/e0341ev53-csinit-verdict.txt（--write/--check 双跑逐字节同哈希）。
零 War3.exe 启动/attach/运行期探针；零视觉判读；零 REA job。
"""
import hashlib
import importlib.util
import io
import json
import os
import struct
import sys

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", newline="\n")

_spec = importlib.util.spec_from_file_location(
    "pehelper", os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0324_doodad_audio_static.py"))
PH = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(PH)
import capstone

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev53-csinit-verdict.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    emit("[{}] {}{}".format("PASS" if cond else "FAIL", name, ("  " + detail) if detail else ""))


data, base, secs = PH.load_pe(GAME)
sha = hashlib.sha256(data).hexdigest()
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

emit("==============================================================================")
emit("MENU-E0341-EV53 probe: cs_init 0x6f157040 'cookie' naming verdict (e0341.md:912)")
emit("target Game.dll sha256 = " + sha)
emit("==============================================================================")
check("S0.target.sha256", sha == GAME_DLL_SHA256, sha)


def rb(va, n):
    o = PH.va2off(secs, va)
    return data[o:o + n]


def r32(va):
    o = PH.va2off(secs, va)
    return struct.unpack_from("<I", data, o)[0] if o is not None else None


def cstr(va, maxlen=96):
    o = PH.va2off(secs, va)
    if o is None:
        return None
    return data[o:o + maxlen].split(b"\0", 1)[0].decode("latin-1")


def rva2off(rva):
    for _, sva, vs, ro, rs in secs:
        if sva - base <= rva < sva - base + max(vs, rs):
            return ro + (rva - (sva - base))
    return None


def decode_at(va, n):
    o = PH.va2off(secs, va)
    return list(md.disasm(data[o:o + n], va))


def parse_imports():
    e = struct.unpack_from("<I", data, 0x3C)[0]
    imp_rva = struct.unpack_from("<I", data, e + 24 + 104)[0]
    iat = {}
    o = rva2off(imp_rva)
    idx = 0
    while True:
        oft, ts, fc, name_rva, ft = struct.unpack_from("<IIIII", data, o + 20 * idx)
        if not (oft or ft or name_rva):
            break
        dll = cstr(base + name_rva, 32)
        j = 0
        while True:
            t = struct.unpack_from("<I", data, rva2off(oft or ft) + 4 * j)[0]
            if t == 0:
                break
            if t & 0x80000000:
                nm = "%s!#%d" % (dll, t & 0xFFFF)
            else:
                nm = "%s!%s" % (dll, cstr(base + t + 2))
            iat[base + ft + 4 * j] = nm
            j += 1
        idx += 1
    return iat


iat = parse_imports()

# ---------------------------------------------------------------- S1 cs_init own body
CI = 0x6F157040
ci_bytes = rb(CI, 14)
ci_ins = decode_at(CI, 16)
ci_ins = [i for i in ci_ins if i.address < CI + 14]
emit("")
emit("-- S1  cs_init 0x6f157040 own-body (R243 ⑥ verdict 14B/7 re-pin) --")
check("S1.bytes", ci_bytes.hex() == "568bf156ff1568e2946f8bc65ec3",
      "body 14B = " + ci_bytes.hex())
check("S1.size14", len(ci_bytes) == 14 and len(ci_ins) == 7,
      "14B / %d insns" % len(ci_ins))
mn = [i.mnemonic for i in ci_ins]
ops = [i.op_str for i in ci_ins]
check("S1.seq.mnem", mn == ["push", "mov", "push", "call", "mov", "pop", "ret"], str(mn))
check("S1.seq.ops", ops == ["esi", "esi, ecx", "esi", "dword ptr [0x6f94e268]", "eax, esi", "esi", ""],
      " | ".join(o for o in ops))
check("S1.tail.ccwall", rb(CI + 14, 2) == b"\xcc\xcc", "bytes @+14 = " + rb(CI + 14, 2).hex())

# ---------------------------------------------------------------- S2 IAT names direct proof
emit("")
emit("-- S2  IAT slot import names (PE import table direct) --")
check("S2.iat.initcs", iat.get(0x6F94E268) == "KERNEL32.dll!InitializeCriticalSection",
      "IAT[0x6f94e268] = %s" % iat.get(0x6F94E268))
check("S2.iat.delcs", iat.get(0x6F94E288) == "KERNEL32.dll!DeleteCriticalSection",
      "IAT[0x6f94e288] = %s" % iat.get(0x6F94E288))

# ---------------------------------------------------------------- S3 cs_delete own body
CD = 0x6F1571E0
cd_bytes = rb(CD, 8)
cd_ins = [i for i in decode_at(CD, 10) if i.address < CD + 8]
emit("")
emit("-- S3  cs_delete 0x6f1571e0 own-body (8B/3) --")
check("S3.bytes", cd_bytes.hex() == "51ff1588e2946fc3", "body 8B = " + cd_bytes.hex())
check("S3.seq", [i.mnemonic for i in cd_ins] == ["push", "call", "ret"]
      and cd_ins[1].op_str == "dword ptr [0x6f94e288]",
      " | ".join(i.mnemonic + " " + i.op_str for i in cd_ins))

# ---------------------------------------------------------------- S4 station 0x6f86c772
ST = 0x6F86C772
emit("")
emit("-- S4  station 0x6f86c772 in FUN_6f86c6e0 (linear domain + rel32 + this-load) --")
body_start = 0x6F86C6E0
ins_all = decode_at(body_start, 0x400)
tail = None
for i in ins_all:
    if i.mnemonic == "ret":
        tail = i.address + i.size
        break
addr2ins = {i.address: i for i in ins_all if i.address < tail}
n_ins = len([a for a in addr2ins if a < tail])
body_len = tail - body_start
check("S4.body.extent", tail == 0x6F86C826 and body_len == 326 and n_ins == 73,
      "first ret @0x6f86c825 ret1 -> tail 0x%x; body %dB / %d insns" % (tail, body_len, n_ins))
check("S4.station.inbody", body_start <= ST <= tail and ST in addr2ins,
      "0x6f86c772 exact-instruction-start within [0x6f86c6e0, 0x6f86c826)")
st_ins = addr2ins.get(ST)
check("S4.station.bytes", st_ins is not None and st_ins.bytes.hex() == "e8c9a88eff",
      "call bytes " + (st_ins.bytes.hex() if st_ins else "-"))
rel = struct.unpack("<i", bytes.fromhex("c9a88eff"))[0]
check("S4.station.rel32", ST + 5 + rel == CI,
      "rel32 %d -> 0x%x + 5 + rel = 0x6f157040" % (rel, ST))
this_ld = addr2ins.get(0x6F86C765)
check("S4.thisload", this_ld is not None and this_ld.bytes.hex() == "8d8f88010000"
      and this_ld.op_str == "ecx, [edi + 0x188]",
      "lea ecx,[edi+0x188] @0x6f86c765 = CRITICAL_SECTION object at Game+0x188")
u16 = addr2ins.get(0x6F86C76B)
check("S4.u16clear", u16 is not None and u16.bytes.hex() == "66898700010000"
      and u16.op_str == "word ptr [edi + 0x100], ax",
      "mov word [edi+0x100],ax @0x6f86c76b (ax=0 via xor eax,eax @0x6f86c75f) = separate +0x100 field clear")
check("S4.order", 0x6F86C75F < 0x6F86C765 < 0x6F86C76B < ST,
      "byte order xor-eax(0x6f86c75f) < lea-ecx(0x6f86c765) < u16-clear(0x6f86c76b) < call(0x6f86c772)")

# ---------------------------------------------------------------- S5 caller census
emit("")
emit("-- S5  cs_init caller census (E8 rel32 + dword data) across image --")
tva, tblob = None, b""
for nm, sva, vs, ro, rs in secs:
    if nm == ".text":
        tva = sva
        tblob = data[ro:ro + min(vs, rs)]
sites = []
for i in range(len(tblob) - 5):
    if tblob[i] == 0xE8:
        r = struct.unpack_from("<i", tblob, i + 1)[0]
        if tva + i + 5 + r == CI:
            sites.append(tva + i)
check("S5.e8.count", len(sites) == 67, "E8 direct callers = %d (R243 census E8 67 join)" % len(sites))
join5 = [0x6F86C772, 0x6F018F47, 0x6F004A85, 0x6F004B15, 0x6F004B35]
check("S5.e8.join5", all(s in sites for s in join5),
      "join {0x6f86c772(e0341:912), 0x6f018f47(e0341:515), 0x6f004a85/0x6f004b15/0x6f004b35(e0291 CS stubs call-sites)} all IN")
dw_hits = {}
for nm, sva, vs, ro, rs in secs:
    if nm in (".text", ".rdata", ".data"):
        blob = data[ro:ro + min(vs, rs)]
        hits = [sva + i for i in range(0, len(blob) - 3)
                if struct.unpack_from("<I", blob, i)[0] == CI]
        dw_hits[nm] = hits
dw_total = sum(len(v) for v in dw_hits.values())
check("S5.dw.count", dw_total == 1 and dw_hits[".text"] == [0x6F05E4A1],
      "dword refs = %d (R243 census DW 1 join) @ %s" % (dw_total, [hex(h) for h in dw_hits[".text"]]))
emit("E8 sites: " + " ".join(hex(s) for s in sites))

# ---------------------------------------------------------------- S6 real cookie primitives contrast
emit("")
emit("-- S6  real cookie primitives contrast (negative verdict, two channels) --")
sci_head = rb(0x6F772578, 16)
sci_ins = decode_at(0x6F772578, 8)
check("S6.sci.shape", sci_head.hex() == "558bec83ec148365f4008365f800a174"
      and sci_ins[0].mnemonic == "push" and sci_ins[0].op_str == "ebp",
      "__security_init_cookie 0x6f772578 head16 = " + sci_head.hex() + " (55 8b ec prologue, not 14B forwarder)")
enc = sorted(k for k, v in iat.items() if v.endswith("!EncodePointer"))
dec = sorted(k for k, v in iat.items() if v.endswith("!DecodePointer"))
check("S6.iat.encdec", enc == [0x6F94E108] and dec == [0x6F94E104],
      "EncodePointer IAT 0x%x / DecodePointer IAT 0x%x" % (enc[0], dec[0]))
check("S6.slot.disjoint", 0x6F94E268 not in enc and 0x6F94E268 not in dec,
      "cs_init IAT slot 0x6f94e268 disjoint from Encode/DecodePointer slots")
check("S6.body.nocookie", b"\xe8" not in ci_bytes[0:4],
      "cs_init 14B body carries zero direct call into 0x6f772578 (single [IAT] call only)")

# ---------------------------------------------------------------- S7 FUN_6f86c6e0 callers (912 line re-pin)
emit("")
emit("-- S7  FUN_6f86c6e0 E8/E9 callers (e0341.md:912 claim re-pin) --")
c62_e8, c62_e9 = [], []
for i in range(len(tblob) - 5):
    if tblob[i] in (0xE8, 0xE9):
        r = struct.unpack_from("<i", tblob, i + 1)[0]
        if tva + i + 5 + r == body_start:
            (c62_e8 if tblob[i] == 0xE8 else c62_e9).append(tva + i)
check("S7.e8two", c62_e8 == [0x6F871CB0, 0x6F874E70] and len(c62_e9) == 0,
      "E8 callers = %s / E9 = %d (912 claim {0x6f871cb0, 0x6f874e70} join)" % ([hex(s) for s in c62_e8], len(c62_e9)))

# ---------------------------------------------------------------- S8 ev25-a pseudocode artifact in-archive
emit("")
emit("-- S8  ev25-a Ghidra pseudocode artifact (naming source) --")
raw_rel = os.path.join("evidence", "raw", "out-20261212130435-ev25-a-bodies-v3k3.json")
raw_j = json.loads(open(raw_rel, "rb").read().decode("utf-8", "replace"))


def walk(o):
    if isinstance(o, dict):
        for v in o.values():
            yield from walk(v)
    elif isinstance(o, list):
        for v in o:
            yield from walk(v)
    elif isinstance(o, str):
        yield o


pc = None
for s in walk(raw_j):
    if "FUN_6f86c6e0(void)" in s:
        pc = s
        break
tok_arg = "FUN_6f157040(uVar2);" in (pc or "")
tok_ck = "uVar2 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;" in (pc or "")
check("S8.pc.arg", pc is not None and tok_arg,
      "ev25-a raw FUN_6f86c6e0 pseudocode renders 'FUN_6f157040(uVar2)' (GS cookie value mis-attached as arg)")
check("S8.pc.cookie", pc is not None and tok_ck,
      "'uVar2 = DAT_6fb6a774 ^ &stack' cookie compute present in same pseudocode")
check("S8.pc.nothiscall", pc is not None and "void FUN_6f86c6e0(void)" in pc,
      "Ghidra signature drops thiscall ECX (void (void) decl) = ECX arg invisible in pseudocode")

# ---------------------------------------------------------------- S9 e0341.md:912 verbatim tokens
emit("")
emit("-- S9  e0341.md:912 verbatim tokens (correction candidate in-archive) --")
md_doc = open(os.path.join("docs", "evidence", "e0341.md"), "rb").read().decode("utf-8", "replace")
md_lines = md_doc.split("\n")
l912 = md_lines[911]
check("S9.cookie.token", "cookie `call FUN_6f157040` @0x6f86c772" in l912,
      "line 912 carries 'cookie `call FUN_6f157040` @0x6f86c772' (original text, not rewritten)")
check("S9.u16.token", "u16 `[edi+0x100]` 清 @0x6f86c76b" in l912, "u16 clear token in line 912")
check("S9.vft.token", "mov dword [edi],0x6fa67a04" in l912, "vft restore token in line 912")
check("S9.callers.token", "{0x6f871cb0∈Router_cb op 域, 0x6f874e70∈Router 域}" in l912,
      "E8 callers token in line 912")

# ---------------------------------------------------------------- verdict
emit("")
emit("-- verdict --")
emit("勘正候选裁定＝成立：e0341.md:912「cookie `call FUN_6f157040` @0x6f86c772」称谓错误。")
emit("机器事实：0x6f157040＝14B/7 cs_init＝push esi/mov esi,ecx/push esi/call [IAT 0x6f94e268]")
emit("＝KERNEL32.dll!InitializeCriticalSection/mov eax,esi/pop esi/ret（thiscall 转发体，")
emit("e0291/R243 定谳复证·两通道独立：体级 SEQ＋IAT 名直证）。0x6f86c772＝E8 rel32 直调")
emit("cs_init，站前 0x6f86c765 lea ecx,[edi+0x188]＝Game 对象 [+0x188] CRITICAL_SECTION")
emit("初始化站。「cookie」称谓来源＝ev25-a Ghidra 伪码 FUN_6f157040(uVar2)：Ghidra void(void)")
emit("声明丢 thiscall ECX，把体首 GS cookie 计算 uVar2=DAT_6fb6a774^&stack 误渲染为实参＝")
emit("伪码参数伪影。912 行其余事实抽查零漂移（u16 清/vft 恢复/E8 callers 恰 2 站对合）；")
emit("既档 census 对合（E8 67/DW 1@0x6f05e4a1）。R243 沿留⑦ e0341.md:912 勘正候选就此闭合。")

emit("")
emit("-- runtime-maintained --")
emit("912 行其余叙述（list1 自哨兵/list2 第三清零站/recycler vft 0x6fa67838 等）＝本刀零触碰承原样；")
emit("0x6f86cxxx 族邻站（0x6f86c259/2d9/359/3ff/92f 等 cs_init 多站惯例）旁证登记不逐站钉＝沿留。")

emit("")
fails = [n for (n, okc, d) in CHECKS if not okc]
emit("checks: %d  pass: %d  fail: %d" % (len(CHECKS), len(CHECKS) - len(fails), len(fails)))
if fails:
    emit("FAILURES: " + ", ".join(fails))
else:
    emit("ALL PASS")

text = "\n".join(EMIT_LINES) + "\n"
digest = hashlib.sha256(text.encode("utf-8")).hexdigest()

if MODE == "--write":
    full = os.path.join(os.getcwd(), SUMMARY_REL)
    os.makedirs(os.path.dirname(full), exist_ok=True)
    with open(full, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print("written %s  sha256=%s  bytes=%d" % (SUMMARY_REL, digest, len(text.encode("utf-8"))))
else:
    full = os.path.join(os.getcwd(), SUMMARY_REL)
    if os.path.exists(full):
        old = open(full, encoding="utf-8", newline="").read()
        old_digest = hashlib.sha256(old.encode("utf-8")).hexdigest()
        same = old_digest == digest
        print("check %s  sha256=%s (file %s)" % ("SAME" if same else "DIFF", digest, old_digest[:16]))
        sys.exit(0 if same else 1)
    else:
        print("check: summary file missing (%s)" % SUMMARY_REL)
        sys.exit(2)
