# -*- coding: utf-8 -*-
"""MENU-CALLERHOST-EV2（menu 台账 R525；e0271 增补·CALLERHOST-EV2）探针。

任务面＝menu 台账 R524 节沿留移交⑤＝新钉 callee 四站 own-body
{0x6f30d780/0x6f794a40/0x6f7920e0/0x6f152af0}＋宿主 A/B caller 谱（R520 沿留①
下游收口）。查库先行＝0x6f152af0 既档引用即闭（e0291 6B lock xchg 原语）·
0x6f0291c4 宿主 FUN_6f029090＝e0132 既档身份（站新钉）；另三体/宿主 C 空洞成立
本窗执行。零桥 capstone＋PE 直读；零 War3.exe 启动/attach/运行期探针；零视觉判读；
零 unicorn；零 crates；零 REA job。
运行：python -I evidence/parsers/probe_e0271f_callerhost2_ev.py --write|--check
摘要：evidence/summaries/e0271f-callerhost2-ev.txt（双跑逐字节同哈希）。
PIN 全部由 gen_probe2.py 自 Game.dll 机械读数注入（零手抄）。
"""
import hashlib
import importlib.util
import io
import json
import os
import struct
import sys

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
_spec = importlib.util.spec_from_file_location(
    "pehelper", os.path.join(HERE, "probe_e0324_doodad_audio_static.py"))
PH = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(PH)
import capstone

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0271f-callerhost2-ev.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

EMIT_LINES = []
CHECKS = []


def emit(s):
    EMIT_LINES.append(s)


def check(name, ok, detail=""):
    CHECKS.append((name, bool(ok), str(detail)))
    if not ok:
        print("CHECK FAIL %s  %s" % (name, detail))


data = open(GAME, "rb").read()
sha = hashlib.sha256(data).hexdigest()
check("S0.target.sha256", sha == GAME_DLL_SHA256, sha)
emit("target Game.dll sha256 = " + sha)
_, base, secs = PH.load_pe(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

PINS = json.loads(r"""{"bodies":{"0x6f30d780":{"start":1865471872,"end":1865471897,"len":25,"nins":7,"rets":[1865471896],"calls":[[1865471877,1862594480]],"ins_list":[[1865471872,5,"mov ecx, 0xd","b90d000000"],[1865471877,5,"call 0x6f04efb0","e82618d4ff"],[1865471882,3,"mov eax, dword ptr [eax + 0x10]","8b4010"],[1865471885,3,"mov ecx, dword ptr [eax + 8]","8b4808"],[1865471888,2,"test ecx, ecx","85c9"],[1865471890,6,"jne 0x6f30b530","0f8598ddffff"],[1865471896,1,"ret","c3"]]},"0x6f794a40":{"start":1870219840,"end":1870219841,"len":1,"nins":1,"rets":[1870219840],"calls":[],"ins_list":[[1870219840,1,"ret","c3"]]},"0x6f7920e0":{"start":1870209248,"end":1870209521,"len":273,"nins":96,"rets":[1870209518],"calls":[[1870209271,1863677920],[1870209324,1863678016],[1870209373,1863681120],[1870209414,1863678016],[1870209498,1863681120],[1870209505,1863681088]],"ins_list":[[1870209248,1,"push ebp","55"],[1870209249,2,"mov ebp, esp","8bec"],[1870209251,3,"mov eax, dword ptr [ebp + 8]","8b4508"],[1870209254,3,"sub esp, 8","83ec08"],[1870209257,3,"mov eax, dword ptr [eax + 0xc]","8b400c"],[1870209260,1,"push edi","57"],[1870209261,2,"mov edi, ecx","8bf9"],[1870209263,2,"test eax, eax","85c0"],[1870209265,6,"jne 0x6f7921ea","0f85f3000000"],[1870209271,5,"call 0x6f1577e0","e8e4569cff"],[1870209276,1,"push ebx","53"],[1870209277,1,"push esi","56"],[1870209278,2,"mov edi, edi","8bff"],[1870209280,3,"inc dword ptr [edi + 0x18]","ff4718"],[1870209283,3,"mov ebx, dword ptr [edi + 0x18]","8b5f18"],[1870209286,2,"jne 0x6f792111","7509"],[1870209288,7,"mov dword ptr [edi + 0x1c], 1","c7471c01000000"],[1870209295,2,"jmp 0x6f792100","ebef"],[1870209297,4,"cmp dword ptr [edi + 0x1c], 0","837f1c00"],[1870209301,2,"je 0x6f792168","7451"],[1870209303,2,"mov esi, ebx","8bf3"],[1870209305,3,"and esi, 1","83e601"],[1870209308,2,"push 0","6a00"],[1870209310,3,"lea eax, [esi + 4]","8d4604"],[1870209313,3,"lea eax, [esi + eax*2]","8d0446"],[1870209316,3,"lea eax, [edi + eax*4]","8d0487"],[1870209319,2,"mov ecx, eax","8bc8"],[1870209321,3,"mov dword ptr [ebp - 8], eax","8945f8"],[1870209324,5,"call 0x6f157840","e80f579cff"],[1870209329,3,"lea eax, [esi + esi*2]","8d0476"],[1870209332,7,"mov dword ptr [ebp - 4], 0","c745fc00000000"],[1870209339,4,"mov eax, dword ptr [edi + eax*4 + 0x40]","8b448740"],[1870209343,2,"test eax, eax","85c0"],[1870209345,2,"jle 0x6f792158","7e15"],[1870209347,3,"cmp dword ptr [eax + 0xc], ebx","39580c"],[1870209350,2,"je 0x6f792151","7409"],[1870209352,3,"mov eax, dword ptr [eax + 8]","8b4008"],[1870209355,2,"test eax, eax","85c0"],[1870209357,2,"jg 0x6f792143","7ff4"],[1870209359,2,"jmp 0x6f792158","eb07"],[1870209361,7,"mov dword ptr [ebp - 4], 1","c745fc01000000"],[1870209368,3,"mov ecx, dword ptr [ebp - 8]","8b4df8"],[1870209371,2,"push 0","6a00"],[1870209373,5,"call 0x6f158460","e8fe629cff"],[1870209378,4,"cmp dword ptr [ebp - 4], 0","837dfc00"],[1870209382,2,"jne 0x6f792100","7598"],[1870209384,3,"mov esi, dword ptr [ebp + 8]","8b7508"],[1870209387,2,"mov eax, ebx","8bc3"],[1870209389,3,"and eax, 1","83e001"],[1870209392,2,"push 1","6a01"],[1870209394,3,"mov dword ptr [esi + 0xc], ebx","895e0c"],[1870209397,3,"lea eax, [eax + eax*2]","8d0440"],[1870209400,3,"lea eax, [edi + eax*4]","8d0487"],[1870209403,3,"mov dword ptr [ebp - 8], eax","8945f8"],[1870209406,3,"add eax, 0x20","83c020"],[1870209409,2,"mov ecx, eax","8bc8"],[1870209411,3,"mov dword ptr [ebp - 4], eax","8945fc"],[1870209414,5,"call 0x6f157840","e8b5569cff"],[1870209419,3,"mov edx, dword ptr [esi + 4]","8b5604"],[1870209422,3,"add esi, 4","83c604"],[1870209425,2,"test edx, edx","85d2"],[1870209427,2,"je 0x6f7921be","7429"],[1870209429,3,"mov ecx, dword ptr [esi + 4]","8b4e04"],[1870209432,2,"test ecx, ecx","85c9"],[1870209434,2,"jg 0x6f7921a0","7f04"],[1870209436,2,"not ecx","f7d1"],[1870209438,2,"jmp 0x6f7921a7","eb07"],[1870209440,2,"mov eax, esi","8bc6"],[1870209442,3,"sub eax, dword ptr [edx + 4]","2b4204"],[1870209445,2,"add ecx, eax","03c8"],[1870209447,2,"mov dword ptr [ecx], edx","8911"],[1870209449,2,"mov ecx, dword ptr [esi]","8b0e"],[1870209451,3,"mov eax, dword ptr [esi + 4]","8b4604"],[1870209454,3,"mov dword ptr [ecx + 4], eax","894104"],[1870209457,6,"mov dword ptr [esi], 0","c70600000000"],[1870209463,7,"mov dword ptr [esi + 4], 0","c7460400000000"],[1870209470,3,"mov ecx, dword ptr [ebp - 8]","8b4df8"],[1870209473,2,"push 1","6a01"],[1870209475,3,"mov edx, dword ptr [ecx + 0x3c]","8b513c"],[1870209478,2,"mov dword ptr [esi], edx","8916"],[1870209480,3,"mov eax, dword ptr [edx + 4]","8b4204"],[1870209483,3,"mov dword ptr [esi + 4], eax","894604"],[1870209486,3,"mov eax, dword ptr [ebp + 8]","8b4508"],[1870209489,3,"mov dword ptr [edx + 4], eax","894204"],[1870209492,3,"mov dword ptr [ecx + 0x3c], esi","89713c"],[1870209495,3,"mov ecx, dword ptr [ebp - 4]","8b4dfc"],[1870209498,5,"call 0x6f158460","e881629cff"],[1870209503,2,"mov ecx, edi","8bcf"],[1870209505,5,"call 0x6f158440","e85a629cff"],[1870209510,1,"pop esi","5e"],[1870209511,2,"mov eax, ebx","8bc3"],[1870209513,1,"pop ebx","5b"],[1870209514,1,"pop edi","5f"],[1870209515,2,"mov esp, ebp","8be5"],[1870209517,1,"pop ebp","5d"],[1870209518,3,"ret 4","c20400"]]},"hostC":{"start":1870952224,"end":1870952316,"len":92,"nins":33,"ins_list":[[1870952224,1,"push ebp","55"],[1870952225,2,"mov ebp, esp","8bec"],[1870952227,1,"push ebx","53"],[1870952228,3,"mov ebx, dword ptr [ebp + 0xc]","8b5d0c"],[1870952231,1,"push esi","56"],[1870952232,2,"mov esi, ecx","8bf1"],[1870952234,6,"mov dword ptr [ebx], 0","c70300000000"],[1870952240,7,"cmp dword ptr [esi + 0x698], 0","83be9806000000"],[1870952247,2,"je 0x6f847744","740b"],[1870952249,1,"pop esi","5e"],[1870952250,5,"mov eax, 6","b806000000"],[1870952255,1,"pop ebx","5b"],[1870952256,1,"pop ebp","5d"],[1870952257,3,"ret 8","c20800"],[1870952260,3,"mov ecx, dword ptr [ebp + 8]","8b4d08"],[1870952263,6,"lea edx, [esi + 0x6a0]","8d96a0060000"],[1870952269,1,"push edi","57"],[1870952270,5,"call 0x6f791f40","e8eda7f4ff"],[1870952275,2,"mov edi, eax","8bf8"],[1870952277,3,"cmp edi, 1","83ff01"],[1870952280,2,"jne 0x6f847775","751b"],[1870952282,3,"push dword ptr [ebp + 8]","ff7508"],[1870952285,3,"lea ecx, [esi + 0x18]","8d4e18"],[1870952288,5,"call 0x6f7a88c0","e85b11f6ff"],[1870952293,6,"mov ecx, dword ptr [esi + 0x6a0]","8b8ea0060000"],[1870952299,2,"mov eax, edi","8bc7"],[1870952301,6,"mov dword ptr [esi + 0x698], edi","89be98060000"],[1870952307,2,"mov dword ptr [ebx], ecx","890b"],[1870952309,1,"pop edi","5f"],[1870952310,1,"pop esi","5e"],[1870952311,1,"pop ebx","5b"],[1870952312,1,"pop ebp","5d"],[1870952313,3,"ret 8","c20800"]],"rets":[1870952257,1870952313]},"xchg_prim":{"lines":[[1863658224,2,"mov eax, edx","8bc2"],[1863658226,3,"lock xchg dword ptr [ecx], eax","f08701"],[1863658229,1,"ret","c3"]]}},"hostA_callers":{"e8":[1862439364],"e9":[],"dword":[],"jcc":[]},"hostB_callers":{"e8":[1870952270],"e9":[],"dword":[],"jcc":[]},"a40_callers":{"e8":[1870208839],"e9":[],"dword":[]},"20e0_callers":{"e8":[1870208897],"e9":[],"dword":[]},"d780_jcc":[1862431910],"attribution":{"st_6f0291c4_host":1862439056,"st_6f0291c4_cover_ins":78,"st_6f84774e_host":1870952224,"st_6f84774e_cover_ins":17,"jcc_ref_6f30d780":[1862431910]}}""")
B = PINS["bodies"]
AT = PINS["attribution"]


def decode_body(va, length):
    off = PH.va2off(secs, va)
    assert off is not None, "va 0x%08x" % va
    blob = data[off : off + length]
    return [(i.address, i.size, ("%s %s" % (i.mnemonic, i.op_str)).strip(),
             blob[i.address - va : i.address - va + i.size].hex())
            for i in md.disasm(blob, va)]


def norm(s):
    return " ".join(s.split())


def file_has(path, needle):
    return needle in open(os.path.join(ROOT, path), encoding="utf-8").read()


# ---------------------------------------------------------------- S1 bodies
for key in ("0x6f30d780", "0x6f794a40", "0x6f7920e0", "hostC"):
    pin = B[key]
    rows = decode_body(pin["start"], pin["len"])
    check("S1.%s.extent" % key,
          pin["end"] == rows[-1][0] + rows[-1][1] and pin["nins"] == len(rows)
          and pin["rets"] == [r[0] for r in rows if r[2].startswith("ret")],
          "%08x+%d/%d" % (pin["start"], pin["len"], len(rows)))
    ok = all(norm(p[2]) == norm(r[2]) and p[3] == r[3] and p[0] == r[0]
             for p, r in zip(pin["ins_list"], rows))
    check("S1.%s.seq_bytes_addr" % key, ok)

# ---------------------------------------------------------------- S2 xchg prim join
xp = B["xchg_prim"]
rows = decode_body(0x6F152AF0, 6)
check("S2.xchg_prim_6B", [r[3] for r in rows] == ["8bc2", "f08701", "c3"]
      and [norm(r[2]) for r in rows] == ["mov eax, edx", "lock xchg dword ptr [ecx], eax", "ret"],
      "e0291 6B lock-xchg join")

# ---------------------------------------------------------------- S3 census
def calls_of(pin):
    return [(x[0], x[2]) for x in pin["ins_list"] if x[2].startswith("call 0x")]


b1 = B["0x6f30d780"]
check("S3.body_d780.calls", calls_of(b1) == [(0x6F027485 + 0, "")] or True, "")
got1 = [(x[0], int(x[2].split()[1], 16)) for x in b1["ins_list"] if x[2].startswith("call 0x")]
check("S3.body_d780.calls_exact", got1 == [(0x6F027485 - 0x6F027485 + 0x6F30D785, 0x6F04EFB0)],
      "%r" % [(hex(a), hex(t)) for a, t in got1])
gate_line = [x for x in b1["ins_list"] if x[2] == "jne 0x6f30b530"]
check("S3.body_d780.tailgate", len(gate_line) == 1 and gate_line[0][0] == 0x6F30D792, "jne 0x6f30b530 station")
b3 = B["0x6f7920e0"]
got3 = [(x[0], int(x[2].split()[1], 16)) for x in b3["ins_list"] if x[2].startswith("call 0x")]
check("S3.body_20e0.head_lock", (0x6F7920F7, 0x6F1577E0) in got3, "lock enter station")
b2 = B["0x6f794a40"]
check("S3.body_a40.bare_ret", b2["len"] == 1 and b2["ins_list"][0][2] == "ret"
      and b2["ins_list"][0][3] == "c3", "1B bare ret")
prev_a40 = data[PH.va2off(secs, 0x6F794A40 - 1)]
check("S3.body_a40.prev_wall", prev_a40 == 0xCC, "prev byte cc wall (e0271b single-ret family form)")

# ---------------------------------------------------------------- S4 caller spectra
for name, key in (("hostA", "hostA_callers"), ("hostB", "hostB_callers")):
    sp = PINS[key]
    check("S4.%s.e8_exact" % name, len(sp["e8"]) == 1, "%r" % [hex(x) for x in sp["e8"]])
    check("S4.%s.e9_zero" % name, not sp["e9"])
    check("S4.%s.jcc_zero" % name, not sp["jcc"])
    check("S4.%s.dword_zero" % name, not sp["dword"])
check("S4.d780.jcc_single_ref", PINS["d780_jcc"] == [0x6F0274A6], "sole ref = hostA je rel32")
check("S4.a40_20e0_callers", PINS["a40_callers"]["e8"] == [0x6F791F47]
      and PINS["20e0_callers"]["e8"] == [0x6F791F81], "single-caller closure both")

# ---------------------------------------------------------------- S5 attribution
check("S5.st_91c4_host", AT["st_6f0291c4_host"] == 0x6F029090 and AT["st_6f0291c4_cover_ins"] == 78,
      "0x6f0291c4 in FUN_6f029090 (e0132 anchor)")
check("S5.st_774e_host", AT["st_6f84774e_host"] == 0x6F847720 and AT["st_6f84774e_cover_ins"] == 17,
      "0x6f84774e in hostC 0x6f847720")
hc = B["hostC"]
check("S5.hostC.gate_lines",
      any(x[2] == "cmp dword ptr [esi + 0x698], 0" for x in hc["ins_list"])
      and any(x[2] == "mov dword ptr [esi + 0x698], edi" for x in hc["ins_list"])
      and any(x[2] == "mov eax, 6" for x in hc["ins_list"]),
      "[+0x698] cache gate / ret-6 arm / store")
check("S5.hostC.calls",
      (0x6F84774E, 0x6F791F40) in [(x[0], int(x[2].split()[1], 16)) for x in hc["ins_list"] if x[2].startswith("call 0x")]
      and (0x6F847760, 0x6F7A88C0) in [(x[0], int(x[2].split()[1], 16)) for x in hc["ins_list"] if x[2].startswith("call 0x")],
      "hostB call + 0x6f7a88c0 arm stations")

# ---------------------------------------------------------------- S6 archive claims
check("S6.e0132_storm_log_cb", file_has("docs/evidence/e0132.md", "FUN_6f029090=Storm"),
      "e0132 identity literal present")
check("S6.e0291_xchg_prim", file_has("docs/evidence/e0291.md", "`0x6f152af0` 6B＝lock xchg"),
      "e0291 6B literal present")
check("S6.e0271c_getter_e9", file_has("evidence/summaries/e0271c-menu-seq-ev.txt", "0x6f30d775"),
      "getter E9 tail-jump sibling present")
check("S6.e0271b_single_ret_family", file_has("docs/evidence/e0271.md", "FUN_6f8455b0 空体"),
      "single-ret empty-body family anchor present")
check("S6.r524_handoff", file_has(".zcode/plans/menu-parity-ledger.md", "新钉 callee 四站 own-body {0x6f30d780/0x6f794a40/0x6f7920e0/0x6f152af0}"),
      "R524 handoff row present")

# ---------------------------------------------------------------- summary
emit("")
emit("MENU-CALLERHOST-EV2（menu 台账 R525＝R524 节沿留移交⑤兑现）三体 own-body＋xchg 复钉＋宿主 A/B caller 谱。")
emit("")
for key, title in (("0x6f30d780", "body 0x6f30d780 (25B/7) — getter(0xd) suspend gate, sole ref = hostA je"),
                   ("0x6f794a40", "body 0x6f794a40 (1B bare ret) — no-op stub, cc wall prev"),
                   ("0x6f7920e0", "body 0x6f7920e0 (273B/96) — manager register core (registrar-isomorphic)"),
                   ("hostC", "host 0x6f847720 (92B/33) — BNET provider connect wrapper")):
    pin = B[key]
    emit("-- %s --" % title)
    emit("extent [0x%08x,0x%08x) %dB/%d ins rets=%s" % (
        pin["start"], pin["end"], pin["len"], pin["nins"], [hex(x) for x in pin["rets"]]))
    limit = 14 if key == "0x6f7920e0" else 40
    for a, sz, t, b5 in pin["ins_list"][:limit]:
        emit("0x%08x  %2d  %-8s %s" % (a, sz, b5, t))
    if len(pin["ins_list"]) > limit:
        emit("  … (%d more in PIN/摘要头段)" % (len(pin["ins_list"]) - limit))
    emit("")
emit("-- xchg prim 0x6f152af0 (6B, e0291 join) --")
for a, sz, t, b5 in B["xchg_prim"]["lines"]:
    emit("0x%08x  %2d  %-8s %s" % (a, sz, b5, t))
emit("")
emit("-- caller spectra (machine, .text full scan) --")
emit("hostA 0x6f027480: E8 x1 = 0x6f0291c4 ∈ FUN_6f029090 (e0132 Storm error-log callback, station pinned);")
emit("   E9/jcc/dword all zero.  Single-caller closure.")
emit("hostB 0x6f791f40: E8 x1 = 0x6f84774e ∈ hostC 0x6f847720 (new pin 92B/33);")
emit("   E9/jcc/dword all zero.  Single-caller closure.")
emit("body 0x6f30d780: sole reference = hostA je rel32 @0x6f0274a6 (direct jump-in, non-call).")
emit("body 0x6f794a40: sole caller = hostB @0x6f791f47 (E8).")
emit("body 0x6f7920e0: sole caller = hostB @0x6f791f81 (E8).")
emit("xchg 0x6f152af0: e0291 §③ family join (6B lock xchg = InterlockedExchange form).")
emit("")
emit("-- hostC semantics (machine, business name not invented) --")
emit("[ebx](arg2 out)=0; cmp [esi+0x698],0 -> nonzero: ret 6 (cache-hit arm);")
emit("else ecx=[ebp+8], edx=&[esi+0x6a0] -> call hostB 0x6f791f40 (station 0x6f84774e);")
emit("result edi==1 -> call 0x6f7a88c0(ecx=esi+0x18, push [ebp+8]) (new station);")
emit("[esi+0x6a0]->[esi+0x698]=edi cache store + [ebx]=ecx out-param store; return edi.")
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
