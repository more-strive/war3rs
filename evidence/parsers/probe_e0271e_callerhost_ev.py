# -*- coding: utf-8 -*-
"""MENU-CALLERHOST-EV（menu 台账 R524；e0271 增补·CALLERHOST-EV）探针。

任务面＝menu 台账 R522 节沿留移交⑤＝FUN_6f0572e0 另三站宿主域
{0x6f02749b∈0x6f02 引导带/0x6f028442/0x6f791f4c}（R520 沿留①兑现）：
0x6f028442 宿主＝e0302 既档 0x6f0281f4 启动聚合初始化大函数（引用即闭零重证）；
0x6f02749b 宿主 0x6f027480 与 0x6f791f4c 宿主 0x6f791f40＝空洞成立本窗零桥
capstone 钉 extent＋own-body＋census＋身份面。零 War3.exe 启动/attach/运行期探针；
零视觉判读；零 unicorn/执行台；零 crates。查库先行零新 REA job。
运行：python -I evidence/parsers/probe_e0271e_callerhost_ev.py --write|--check
摘要：evidence/summaries/e0271e-callerhost-ev.txt（--write/--check 双跑逐字节同哈希）。
PIN 全部由 gen_probe.py 自 Game.dll 机械读数注入（SEQ/bytes/extent 全表零手抄）；
身份 join 与档案 claim 为模板字面量，与机读对拍。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "e0271e-callerhost-ev.txt")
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

PINS = json.loads(r"""{"stations":{"host1":{"start":1862431872,"end":1862431917,"len":45,"nins":11,"rets":[1862431916],"lines":[{"va":1862431872,"bytes":"ba01000000","text":"mov edx, 1"},{"va":1862431877,"bytes":"b9dc80bb6f","text":"mov ecx, 0x6fbb80dc"},{"va":1862431882,"bytes":"e861b61200","text":"call 0x6f152af0"},{"va":1862431887,"bytes":"85c0","text":"test eax, eax"},{"va":1862431889,"bytes":"7519","text":"jne 0x6f0274ac"},{"va":1862431891,"bytes":"3905d480bb6f","text":"cmp dword ptr [0x6fbb80d4], eax"},{"va":1862431897,"bytes":"7411","text":"je 0x6f0274ac"},{"va":1862431899,"bytes":"e840fe0200","text":"call 0x6f0572e0"},{"va":1862431904,"bytes":"3b05d480bb6f","text":"cmp eax, dword ptr [0x6fbb80d4]"},{"va":1862431910,"bytes":"0f84d4622e00","text":"je 0x6f30d780"},{"va":1862431916,"bytes":"c3","text":"ret"}]},"host2":{"start":1870208832,"end":1870208910,"len":78,"nins":36,"rets":[1870208890,1870208909],"lines":[{"va":1870208832,"bytes":"53","text":"push ebx"},{"va":1870208833,"bytes":"56","text":"push esi"},{"va":1870208834,"bytes":"57","text":"push edi"},{"va":1870208835,"bytes":"8bda","text":"mov ebx, edx"},{"va":1870208837,"bytes":"8bf1","text":"mov esi, ecx"},{"va":1870208839,"bytes":"e8f42a0000","text":"call 0x6f794a40"},{"va":1870208844,"bytes":"e88f538cff","text":"call 0x6f0572e0"},{"va":1870208849,"bytes":"8bc8","text":"mov ecx, eax"},{"va":1870208851,"bytes":"e878ba0100","text":"call 0x6f7ad9d0"},{"va":1870208856,"bytes":"8bf8","text":"mov edi, eax"},{"va":1870208858,"bytes":"56","text":"push esi"},{"va":1870208859,"bytes":"8bcf","text":"mov ecx, edi"},{"va":1870208861,"bytes":"e83ee50100","text":"call 0x6f7b04a0"},{"va":1870208866,"bytes":"8bf0","text":"mov esi, eax"},{"va":1870208868,"bytes":"83fe01","text":"cmp esi, 1"},{"va":1870208871,"bytes":"7412","text":"je 0x6f791f7b"},{"va":1870208873,"bytes":"85ff","text":"test edi, edi"},{"va":1870208875,"bytes":"741d","text":"je 0x6f791f8a"},{"va":1870208877,"bytes":"8b17","text":"mov edx, dword ptr [edi]"},{"va":1870208879,"bytes":"8bcf","text":"mov ecx, edi"},{"va":1870208881,"bytes":"6a01","text":"push 1"},{"va":1870208883,"bytes":"ff12","text":"call dword ptr [edx]"},{"va":1870208885,"bytes":"5f","text":"pop edi"},{"va":1870208886,"bytes":"8bc6","text":"mov eax, esi"},{"va":1870208888,"bytes":"5e","text":"pop esi"},{"va":1870208889,"bytes":"5b","text":"pop ebx"},{"va":1870208890,"bytes":"c3","text":"ret"},{"va":1870208891,"bytes":"57","text":"push edi"},{"va":1870208892,"bytes":"b958e6be6f","text":"mov ecx, 0x6fbee658"},{"va":1870208897,"bytes":"e85a010000","text":"call 0x6f7920e0"},{"va":1870208902,"bytes":"8903","text":"mov dword ptr [ebx], eax"},{"va":1870208904,"bytes":"8bc6","text":"mov eax, esi"},{"va":1870208906,"bytes":"5f","text":"pop edi"},{"va":1870208907,"bytes":"5e","text":"pop esi"},{"va":1870208908,"bytes":"5b","text":"pop ebx"},{"va":1870208909,"bytes":"c3","text":"ret"}]},"host1_calls":{"0x6f02748a":"0x6f152af0","0x6f02749b":"0x6f0572e0"},"host2_calls":{"0x6f791f47":"0x6f794a40","0x6f791f4c":"0x6f0572e0","0x6f791f53":"0x6f7ad9d0","0x6f791f5d":"0x6f7b04a0","0x6f791f81":"0x6f7920e0"},"host1_tail_call":"0x6f0274a6","host2_vt_site":"0x6f791f73","host2_mgr_site":"0x6f791f7c","host2_store_site":"0x6f791f86","host2_cmp_site":"0x6f791f64"}}""")
ST = PINS["stations"]


def decode_body(va, length):
    off = PH.va2off(secs, va)
    assert off is not None, "va 0x%08x not in file" % va
    blob = data[off : off + length]
    out = []
    for ins in md.disasm(blob, va):
        raw = blob[ins.address - va : ins.address - va + ins.size]
        out.append((ins.address, ins.size, ins.mnemonic, ins.op_str, raw.hex()))
    end = out[-1][0] + out[-1][1]
    assert out[0][0] == va and end - va == length, "extent mismatch"
    return out


def norm(s):
    return " ".join(s.split())


def line_at(rows, va):
    hits = [r for r in rows if r[0] == va]
    assert len(hits) == 1, "line_at 0x%08x -> %d" % (va, len(hits))
    return hits[0]


def file_has(path, needle):
    return needle in open(os.path.join(ROOT, path), encoding="utf-8").read()


# ---------------------------------------------------------------- S1 extents
host1_rows = decode_body(ST["host1"]["start"], ST["host1"]["len"])
host2_rows = decode_body(ST["host2"]["start"], ST["host2"]["len"])
for nm, rows, key in (("host1", host1_rows, "host1"), ("host2", host2_rows, "host2")):
    st_ = ST[key]
    check("S1.%s.extent" % nm,
          st_["start"] == rows[0][0] and st_["start"] + st_["len"] == rows[-1][0] + rows[-1][1]
          and st_["nins"] == len(rows) and st_["rets"] == [r[0] for r in rows if r[2].startswith("ret")],
          "%08x+%d/%d rets=%r" % (st_["start"], st_["len"], len(rows), st_["rets"]))
    ok_lines = all(norm(p["text"]) == norm(("%s %s" % (m, o)).strip())
                   and p["bytes"] == b5 and p["va"] == a
                   for p, (a, _, m, o, b5) in zip(st_["lines"], rows))
    check("S1.%s.seq_bytes_addr" % nm, ok_lines)

# ---------------------------------------------------------------- S2 linear cover (station in host, no int3)
for nm, rows, key, stn in (("host1", host1_rows, "host1", 0x6F02749B),
                           ("host2", host2_rows, "host2", 0x6F791F4C)):
    vas = {r[0] for r in rows}
    check("S2.%s.station_in_body" % nm, stn in vas, hex(stn))
    pre = [r for r in rows if r[0] < stn]
    check("S2.%s.no_int3_before_station" % nm, not any(r[2] == "int3" for r in pre))
    check("S2.%s.station_is_call_572e0" % nm,
          norm(("%s %s" % (line_at(rows, stn)[2], line_at(rows, stn)[3])).strip()) == "call 0x6f0572e0")

# ---------------------------------------------------------------- S3 census
def calls_of(rows):
    return [(a, int(o, 16)) for a, _, m, o, _ in rows if m == "call" and o.startswith("0x")]


def e9_in_flow(rows):
    return [a for a, _, m, o, b5 in rows if m == "jmp" and b5.startswith("e9")]


c1 = calls_of(host1_rows)
c2 = calls_of(host2_rows)
check("S3.host1.e8_exact", [(a, t) for a, t in c1] == [(int(k, 16), int(v, 16)) for k, v in ST["host1_calls"].items()], "%r" % [(hex(a), hex(t)) for a, t in c1])
check("S3.host2.e8_exact", [(a, t) for a, t in c2] == [(int(k, 16), int(v, 16)) for k, v in ST["host2_calls"].items()], "%r" % [(hex(a), hex(t)) for a, t in c2])
check("S3.host1.e9_zero", not e9_in_flow(host1_rows))
check("S3.host2.e9_zero", not e9_in_flow(host2_rows))

# ---------------------------------------------------------------- S4 gates / key lines
check("S4.host1.edx1_ecx_gate",
      norm(("%s %s" % (host1_rows[0][2], host1_rows[0][3])).strip()) == "mov edx, 1"
      and "mov ecx, 0x6fbb80dc" == norm(("%s %s" % (host1_rows[1][2], host1_rows[1][3])).strip()),
      "head lines")
gate_reads = [norm(("%s %s" % (r[2], r[3])).strip()) for r in host1_rows if "0x6fbb80d4" in r[3]]
check("S4.host1.gate_reads_x2", len(gate_reads) == 2
      and gate_reads[0] == "cmp dword ptr [0x6fbb80d4], eax"
      and gate_reads[1] == "cmp eax, dword ptr [0x6fbb80d4]", "%r" % gate_reads)
tail_call = line_at(host1_rows, int(ST["host1_tail_call"], 16))
check("S4.host1.tailcall_line", norm(("%s %s" % (tail_call[2], tail_call[3])).strip()) == "je 0x6f30d780",
      "tail call je 0x6f30d780")
check("S4.host2.mgr_line",
      "mov ecx, 0x6fbee658" == norm(("%s %s" % (line_at(host2_rows, int(ST["host2_mgr_site"], 16))[2],
                                                line_at(host2_rows, int(ST["host2_mgr_site"], 16))[3])).strip()),
      "mgr thiscall line")
check("S4.host2.vt_call",
      norm(("%s %s" % (line_at(host2_rows, int(ST["host2_vt_site"], 16))[2],
                       line_at(host2_rows, int(ST["host2_vt_site"], 16))[3])).strip()) == "call dword ptr [edx]",
      "vt[0] call line")
check("S4.host2.store_line",
      norm(("%s %s" % (line_at(host2_rows, int(ST["host2_store_site"], 16))[2],
                       line_at(host2_rows, int(ST["host2_store_site"], 16))[3])).strip()) == "mov dword ptr [ebx], eax",
      "out-param store line")
check("S4.host2.cmp_je_split",
      "cmp esi, 1" == norm(("%s %s" % (line_at(host2_rows, int(ST["host2_cmp_site"], 16))[2],
                                       line_at(host2_rows, int(ST["host2_cmp_site"], 16))[3])).strip()),
      "cmp esi,1 split")

# ---------------------------------------------------------------- S5 e0302 join (0x6f028442)
check("S5.e0302_biginit_extent", file_has("docs/evidence/e0302.md", "0x6f0281f4＝启动聚合初始化大函数＝151 条 [0x6f0281f4,0x6f028494) 672B"),
      "e0302 extent literal present")
check("S5.mtx28_station_repinned", file_has("evidence/parsers/probe_render_mtx28_ev.py", "(0x6f028442, 0x6f0572e0)"),
      "station repinned in in-lib probe census")

# ---------------------------------------------------------------- S6 archive identities
check("S6.e0132_replay_identity", file_has("docs/evidence/e0132.md", "FUN_6f027480=`\"%s_%s_replay\"`+Ordinal_586"),
      "e0132 identity literal present")
check("S6.e0204_boot_flag", file_has("docs/evidence/e0204.md", "0x6fbb80d4"), "e0204 boot flag global present")
check("S6.e0341_gamestore_join", file_has("docs/evidence/e0341.md", "FUN_6f7b04a0"), "e0341 GameStore join present")
check("S6.e0341_warden_chain", file_has("docs/evidence/e0341.md", "6f7ad9d0"), "e0341 Warden/BattleNetChat chain member present")
check("S6.e0291_mgr_bucket", file_has("docs/evidence/e0291.md", "0x6fbee658 管理器"), "e0291 bucket-lock manager present")
check("S6.e0271_handoff_row", file_has("docs/evidence/e0271.md", "0x6f02749b/0x6f028442/0x6f791f4c〔三站宿主域本窗不钉＝沿留〕"),
      "R520 handoff row present")

# ---------------------------------------------------------------- summary
emit("")
emit("MENU-CALLERHOST-EV（menu 台账 R524＝R522 节沿留移交⑤兑现＝FUN_6f0572e0 另三站宿主域）")
emit("0x6f028442＝引用即闭（e0302 既档 0x6f0281f4 extent）；0x6f02749b/0x6f791f4c 两宿主本窗钉。")
emit("")
emit("-- host A: 0x6f027480 (station 0x6f02749b) --")
emit("extent [0x6f027480,0x6f0274ad) 45B/11 ins/2 E8/E9 zero; bare ret c3 single exit")
emit("(jne 0x6f0274ac + je 0x6f0274ac merge into tail).")
for a, sz, m, o, b5 in host1_rows:
    mark = "  ; == STATION" if a == 0x6F02749B else ""
    emit("0x%08x  %2d  %-8s %-40s %s%s" % (a, sz, b5, norm(("%s %s" % (m, o)).strip()), m, mark))
emit("gates: 0x6f152af0(edx=1, ecx=0x6fbb80dc) -> test eax/eax jne tail;")
emit("  cmp [0x6fbb80d4],eax je tail (e0204 boot init flag global join);")
emit("  call getter(0) via 0x6f0572e0 shell -> cmp eax,[0x6fbb80d4] -> je 0x6f30d780 (tail-call, new station).")
emit("identity join: e0132 fact D names 0x6f027480 = auto-replay path builder")
emit("  (\"%s_%s_replay\" + Ordinal_586 + \"%s%s%s\" + .w3g); extent/station were unpinned until now.")
emit("")
emit("-- host B: 0x6f791f40 (station 0x6f791f4c) --")
emit("extent [0x6f791f40,0x6f791f8e) 78B/36 ins/5 E8/E9 zero; fastcall (ecx=this->esi, edx=out->ebx);")
emit("two exits: ret@0x6f791f7a (main) and ret@0x6f791f8d (split-branch tail).")
for a, sz, m, o, b5 in host2_rows:
    mark = ""
    if a == 0x6F791F4C:
        mark = "  ; == STATION"
    elif a == int(ST["host2_vt_site"], 16):
        mark = "  ; vt[0](obj,1) teardown call"
    elif a == int(ST["host2_mgr_site"], 16):
        mark = "  ; manager thiscall (e0291 bucket-lock mgr join)"
    elif a == int(ST["host2_store_site"], 16):
        mark = "  ; out-param [ebx] = eax"
    emit("0x%08x  %2d  %-8s %-40s %s%s" % (a, sz, b5, norm(("%s %s" % (m, o)).strip()), m, mark))
emit("chain: call 0x6f794a40 (new station) -> getter(0) -> 0x6f7ad9d0 (e0341 Warden/BattleNetChat")
emit("  ctor-domain callers-spectrum member join) -> 0x6f7b04a0 (e0341 GameStore ctor domain,")
emit("  E-0067 join; arg push esi) -> result esi: ==1 -> 0x6f7920e0(ecx=0x6fbee658 manager) +")
emit("  [ebx]=eax store; else obj!=null -> vt[0](obj,1) teardown; return esi either way.")
emit("domain attribution: 0x6f79xxxx object band (new pin; no prior archive identity).")
emit("")
emit("-- census (machine) --")
emit("host1 E8 2: {6f152af0:1 lock-prim (e0291 lock family band join), 6f0572e0:1 getter(0)}  E9 zero")
emit("host2 E8 5: {6f794a40:1, 6f0572e0:1 getter(0), 6f7ad9d0:1, 6f7b04a0:1, 6f7920e0:1}")
emit("  + vt[0] indirect call station 0x6f791f73 (push 1 arg)  E9 zero")
emit("")
emit("-- three-station domain closed --")
emit("0x6f02749b -> host 0x6f027480 (45B, pinned this window; identity e0132 join)")
emit("0x6f028442 -> host 0x6f0281f4 (e0302 pinned extent, zero-cost closure)")
emit("0x6f791f4c -> host 0x6f791f40 (78B, pinned this window)")
emit("FUN_6f0572e0 E8 caller spectrum {factory x3 + these three} = all six hosts now attributed.")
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
