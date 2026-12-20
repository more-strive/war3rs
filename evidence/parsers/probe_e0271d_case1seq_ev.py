# -*- coding: utf-8 -*-
"""MENU-CASE1SEQ-EV（menu 台账 R522；e0271 增补·SEQ-EV2）探针。

任务面＝menu 台账 R521 节沿留移交①：loadingpump case1 体 FUN_6f2d58b0 全体逐支
指令级 SEQ 转录（逐条真址＋跳转目标落位）＋R521 问句机械裁定（会话结束支是否
改走零延迟 arm 再满标度）。裁定结果只落档不落码（写码面归独立写码窗）。
在库基面＝probe_e0271c_menu_seq_ev.py PIN（R520·flat SEQ 双体在库·本刀升级为
逐条真址＋控制流逐支裁定）；查库先行零新 REA job。
零桥 capstone＋PE 直读；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn。
运行：python -I evidence/parsers/probe_e0271d_case1seq_ev.py --write|--check
摘要：evidence/summaries/e0271d-case1seq-ev.txt（--write/--check 双跑逐字节同哈希）。
PIN/STATIONS 全部由 gen_probe.py 自 Game.dll 机械读数注入（SEQ/bytes/真址/落位
全表零手抄）；语义期望表与档案 claim 为模板字面量，与机读对拍。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "e0271d-case1seq-ev.txt")
LIB_PROBE = os.path.join(HERE, "probe_e0271c_menu_seq_ev.py")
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

PINS = json.loads(r"""{"bodies":{"case1_f2d58b0":{"va":1865242800,"len":271,"tail":1865243071,"nins":81,"lines":[{"va":1865242800,"bytes":"55","text":"push ebp"},{"va":1865242801,"bytes":"8bec","text":"mov ebp, esp"},{"va":1865242803,"bytes":"8b4508","text":"mov eax, dword ptr [ebp + 8]"},{"va":1865242806,"bytes":"56","text":"push esi"},{"va":1865242807,"bytes":"8bf1","text":"mov esi, ecx"},{"va":1865242809,"bytes":"b97e000940","text":"mov ecx, 0x4009007e"},{"va":1865242814,"bytes":"8bd6","text":"mov edx, esi"},{"va":1865242816,"bytes":"ff7010","text":"push dword ptr [eax + 0x10]"},{"va":1865242819,"bytes":"e858a10300","text":"call 0x6f30fa20"},{"va":1865242824,"bytes":"83be6801000004","text":"cmp dword ptr [esi + 0x168], 4"},{"va":1865242831,"bytes":"0f84e0000000","text":"je 0x6f2d59b5"},{"va":1865242837,"bytes":"57","text":"push edi"},{"va":1865242838,"bytes":"e8c5f4e7ff","text":"call 0x6f154da0"},{"va":1865242843,"bytes":"d8a6ec010000","text":"fsub dword ptr [esi + 0x1ec]"},{"va":1865242849,"bytes":"8b8e8c010000","text":"mov ecx, dword ptr [esi + 0x18c]"},{"va":1865242855,"bytes":"d95d08","text":"fstp dword ptr [ebp + 8]"},{"va":1865242858,"bytes":"e811dadcff","text":"call 0x6f0a3300"},{"va":1865242863,"bytes":"8bf8","text":"mov edi, eax"},{"va":1865242865,"bytes":"85ff","text":"test edi, edi"},{"va":1865242867,"bytes":"7424","text":"je 0x6f2d5919"},{"va":1865242869,"bytes":"51","text":"push ecx"},{"va":1865242870,"bytes":"33d2","text":"xor edx, edx"},{"va":1865242872,"bytes":"c704240000803f","text":"mov dword ptr [esp], 0x3f800000"},{"va":1865242879,"bytes":"8bcf","text":"mov ecx, edi"},{"va":1865242881,"bytes":"e84a94ebff","text":"call 0x6f18ed50"},{"va":1865242886,"bytes":"6a00","text":"push 0"},{"va":1865242888,"bytes":"51","text":"push ecx"},{"va":1865242889,"bytes":"33d2","text":"xor edx, edx"},{"va":1865242891,"bytes":"c7042400000000","text":"mov dword ptr [esp], 0"},{"va":1865242898,"bytes":"8bcf","text":"mov ecx, edi"},{"va":1865242900,"bytes":"e8e7f5eaff","text":"call 0x6f184f00"},{"va":1865242905,"bytes":"83bee401000000","text":"cmp dword ptr [esi + 0x1e4], 0"},{"va":1865242912,"bytes":"f30f1086f0010000","text":"movss xmm0, dword ptr [esi + 0x1f0]"},{"va":1865242920,"bytes":"f30f5c4508","text":"subss xmm0, dword ptr [ebp + 8]"},{"va":1865242925,"bytes":"5f","text":"pop edi"},{"va":1865242926,"bytes":"f30f114508","text":"movss dword ptr [ebp + 8], xmm0"},{"va":1865242931,"bytes":"7470","text":"je 0x6f2d59a5"},{"va":1865242933,"bytes":"e8d68f0300","text":"call 0x6f30e910"},{"va":1865242938,"bytes":"85c0","text":"test eax, eax"},{"va":1865242940,"bytes":"7425","text":"je 0x6f2d5963"},{"va":1865242942,"bytes":"f30f104508","text":"movss xmm0, dword ptr [ebp + 8]"},{"va":1865242947,"bytes":"0f2f05840d956f","text":"comiss xmm0, dword ptr [0x6f950d84]"},{"va":1865242954,"bytes":"7617","text":"jbe 0x6f2d5963"},{"va":1865242956,"bytes":"51","text":"push ecx"},{"va":1865242957,"bytes":"8bce","text":"mov ecx, esi"},{"va":1865242959,"bytes":"f30f110424","text":"movss dword ptr [esp], xmm0"},{"va":1865242964,"bytes":"e877800100","text":"call 0x6f2ed9d0"},{"va":1865242969,"bytes":"b801000000","text":"mov eax, 1"},{"va":1865242974,"bytes":"5e","text":"pop esi"},{"va":1865242975,"bytes":"5d","text":"pop ebp"},{"va":1865242976,"bytes":"c20400","text":"ret 4"},{"va":1865242979,"bytes":"83bee401000000","text":"cmp dword ptr [esi + 0x1e4], 0"},{"va":1865242986,"bytes":"7439","text":"je 0x6f2d59a5"},{"va":1865242988,"bytes":"e89f8f0300","text":"call 0x6f30e910"},{"va":1865242993,"bytes":"85c0","text":"test eax, eax"},{"va":1865242995,"bytes":"7409","text":"je 0x6f2d597e"},{"va":1865242997,"bytes":"0f57c0","text":"xorps xmm0, xmm0"},{"va":1865243000,"bytes":"0f2f4508","text":"comiss xmm0, dword ptr [ebp + 8]"},{"va":1865243004,"bytes":"7330","text":"jae 0x6f2d59ae"},{"va":1865243006,"bytes":"83bee401000000","text":"cmp dword ptr [esi + 0x1e4], 0"},{"va":1865243013,"bytes":"741e","text":"je 0x6f2d59a5"},{"va":1865243015,"bytes":"e8848f0300","text":"call 0x6f30e910"},{"va":1865243020,"bytes":"85c0","text":"test eax, eax"},{"va":1865243022,"bytes":"7515","text":"jne 0x6f2d59a5"},{"va":1865243024,"bytes":"51","text":"push ecx"},{"va":1865243025,"bytes":"8bce","text":"mov ecx, esi"},{"va":1865243027,"bytes":"890424","text":"mov dword ptr [esp], eax"},{"va":1865243030,"bytes":"e835800100","text":"call 0x6f2ed9d0"},{"va":1865243035,"bytes":"b801000000","text":"mov eax, 1"},{"va":1865243040,"bytes":"5e","text":"pop esi"},{"va":1865243041,"bytes":"5d","text":"pop ebp"},{"va":1865243042,"bytes":"c20400","text":"ret 4"},{"va":1865243045,"bytes":"6a02","text":"push 2"},{"va":1865243047,"bytes":"8bce","text":"mov ecx, esi"},{"va":1865243049,"bytes":"e802190100","text":"call 0x6f2e72b0"},{"va":1865243054,"bytes":"8bce","text":"mov ecx, esi"},{"va":1865243056,"bytes":"e8eb81ffff","text":"call 0x6f2cdba0"},{"va":1865243061,"bytes":"b801000000","text":"mov eax, 1"},{"va":1865243066,"bytes":"5e","text":"pop esi"},{"va":1865243067,"bytes":"5d","text":"pop ebp"},{"va":1865243068,"bytes":"c20400","text":"ret 4"}],"calls":[{"site":1865242819,"callee":1865480736},{"site":1865242838,"callee":1863667104},{"site":1865242858,"callee":1862939392},{"site":1865242881,"callee":1863904592},{"site":1865242900,"callee":1863864064},{"site":1865242933,"callee":1865476368},{"site":1865242964,"callee":1865341392},{"site":1865242988,"callee":1865476368},{"site":1865243015,"callee":1865476368},{"site":1865243030,"callee":1865341392},{"site":1865243049,"callee":1865314992},{"site":1865243056,"callee":1865210784}],"branches":[{"from_va":1865242831,"from_idx":10,"mnem":"je","target":1865243061,"target_idx":77,"in_body":true},{"from_va":1865242867,"from_idx":19,"mnem":"je","target":1865242905,"target_idx":31,"in_body":true},{"from_va":1865242931,"from_idx":36,"mnem":"je","target":1865243045,"target_idx":72,"in_body":true},{"from_va":1865242940,"from_idx":39,"mnem":"je","target":1865242979,"target_idx":51,"in_body":true},{"from_va":1865242954,"from_idx":42,"mnem":"jbe","target":1865242979,"target_idx":51,"in_body":true},{"from_va":1865242986,"from_idx":52,"mnem":"je","target":1865243045,"target_idx":72,"in_body":true},{"from_va":1865242995,"from_idx":55,"mnem":"je","target":1865243006,"target_idx":59,"in_body":true},{"from_va":1865243004,"from_idx":58,"mnem":"jae","target":1865243054,"target_idx":75,"in_body":true},{"from_va":1865243013,"from_idx":60,"mnem":"je","target":1865243045,"target_idx":72,"in_body":true},{"from_va":1865243022,"from_idx":63,"mnem":"jne","target":1865243045,"target_idx":72,"in_body":true}],"imm_0x4009007e_site":1865242809},"armwait_f2ed9d0":{"va":1865341392,"len":87,"tail":1865341479,"nins":30,"lines":[{"va":1865341392,"bytes":"55","text":"push ebp"},{"va":1865341393,"bytes":"8bec","text":"mov ebp, esp"},{"va":1865341395,"bytes":"56","text":"push esi"},{"va":1865341396,"bytes":"8bf1","text":"mov esi, ecx"},{"va":1865341398,"bytes":"83bee401000000","text":"cmp dword ptr [esi + 0x1e4], 0"},{"va":1865341405,"bytes":"7443","text":"je 0x6f2eda22"},{"va":1865341407,"bytes":"83be6801000004","text":"cmp dword ptr [esi + 0x168], 4"},{"va":1865341414,"bytes":"743a","text":"je 0x6f2eda22"},{"va":1865341416,"bytes":"6a01","text":"push 1"},{"va":1865341418,"bytes":"e8c198ffff","text":"call 0x6f2e72b0"},{"va":1865341423,"bytes":"8bce","text":"mov ecx, esi"},{"va":1865341425,"bytes":"e8faecdaff","text":"call 0x6f09c6f0"},{"va":1865341430,"bytes":"8b06","text":"mov eax, dword ptr [esi]"},{"va":1865341432,"bytes":"8bce","text":"mov ecx, esi"},{"va":1865341434,"bytes":"6a01","text":"push 1"},{"va":1865341436,"bytes":"ff501c","text":"call dword ptr [eax + 0x1c]"},{"va":1865341439,"bytes":"f30f104d08","text":"movss xmm1, dword ptr [ebp + 8]"},{"va":1865341444,"bytes":"0f57c0","text":"xorps xmm0, xmm0"},{"va":1865341447,"bytes":"0f2fc1","text":"comiss xmm0, xmm1"},{"va":1865341450,"bytes":"7316","text":"jae 0x6f2eda22"},{"va":1865341452,"bytes":"6a00","text":"push 0"},{"va":1865341454,"bytes":"56","text":"push esi"},{"va":1865341455,"bytes":"6a02","text":"push 2"},{"va":1865341457,"bytes":"51","text":"push ecx"},{"va":1865341458,"bytes":"8d8e6c010000","text":"lea ecx, [esi + 0x16c]"},{"va":1865341464,"bytes":"f30f110c24","text":"movss dword ptr [esp], xmm1"},{"va":1865341469,"bytes":"e85e2a4d00","text":"call 0x6f7c0480"},{"va":1865341474,"bytes":"5e","text":"pop esi"},{"va":1865341475,"bytes":"5d","text":"pop ebp"},{"va":1865341476,"bytes":"c20400","text":"ret 4"}],"calls":[{"site":1865341418,"callee":1865314992},{"site":1865341425,"callee":1862911728},{"site":1865341469,"callee":1870398592}],"branches":[{"from_va":1865341405,"mnem":"je","target":1865341474},{"from_va":1865341414,"mnem":"je","target":1865341474},{"from_va":1865341450,"mnem":"jae","target":1865341474}]}},"stations":{"arm_positive":"0x6f2d5954","arm_zero":"0x6f2d5996","fullscale2_site":"0x6f2d59a9","completion_site":"0x6f2d59b0","imm_site":"0x6f2d58b9","gate_site":"0x6f2d5943","gate_addr":"0x6f950d84","ecx_esi_sites":["0x6f2d594d","0x6f2d5991"],"mode_sites":["0x6f2d5935","0x6f2d596c","0x6f2d5987"],"blockC":["0x6f2d597e","0x6f2d59a4"],"zero_arg_site":"0x6f2d5993","comp_pre":"0x6f2d59ae","fs_push":"0x6f2d59a5","fs_push_bytes":"6a02","fs_entries":["0x6f2d5933","0x6f2d596a","0x6f2d5985","0x6f2d598e"],"jae_le0_site":"0x6f2d597c","early_exit_site":"0x6f2d58cf","early_exit_target":"0x6f2d59b5","census_e8_case1":12,"census_e8_arm":3,"jcc_case1":10,"jcc_arm":3,"branch_table_case1":{"0x6f2d58cf":["je","0x6f2d59b5"],"0x6f2d58f3":["je","0x6f2d5919"],"0x6f2d5933":["je","0x6f2d59a5"],"0x6f2d593c":["je","0x6f2d5963"],"0x6f2d594a":["jbe","0x6f2d5963"],"0x6f2d596a":["je","0x6f2d59a5"],"0x6f2d5973":["je","0x6f2d597e"],"0x6f2d597c":["jae","0x6f2d59ae"],"0x6f2d5985":["je","0x6f2d59a5"],"0x6f2d598e":["jne","0x6f2d59a5"]},"branch_table_arm":{"0x6f2ed9dd":["je","0x6f2eda22"],"0x6f2ed9e6":["je","0x6f2eda22"],"0x6f2eda0a":["jae","0x6f2eda22"]},"ar_push1_site":"0x6f2ed9e8","ar_push1_bytes":"6a01","ar_tail":"0x6f2eda22","ar_gate_delay":"0x6f2eda0a","census_expect_case1":{"0x6f0a3300":1,"0x6f154da0":1,"0x6f184f00":1,"0x6f18ed50":1,"0x6f2cdba0":1,"0x6f2e72b0":1,"0x6f2ed9d0":2,"0x6f30e910":3,"0x6f30fa20":1},"census_expect_arm":{"0x6f09c6f0":1,"0x6f2e72b0":1,"0x6f7c0480":1}}}""")
ST = PINS["stations"]
for _k in ("arm_positive", "arm_zero", "fullscale2_site", "completion_site", "imm_site",
           "gate_site", "gate_addr", "zero_arg_site", "comp_pre", "fs_push",
           "jae_le0_site", "early_exit_site", "early_exit_target",
           "ar_push1_site", "ar_tail", "ar_gate_delay"):
    ST[_k] = int(ST[_k], 16)
ST["blockC"] = [int(x, 16) for x in ST["blockC"]]
ST["fs_entries"] = [int(x, 16) for x in ST["fs_entries"]]
ST["ecx_esi_sites"] = [int(x, 16) for x in ST["ecx_esi_sites"]]
ST["mode_sites"] = [int(x, 16) for x in ST["mode_sites"]]

CASE1_VA = PINS["bodies"]["case1_f2d58b0"]["va"]
CASE1_LEN = PINS["bodies"]["case1_f2d58b0"]["len"]
ARM_VA = PINS["bodies"]["armwait_f2ed9d0"]["va"]
ARM_LEN = PINS["bodies"]["armwait_f2ed9d0"]["len"]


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


def calls_of(rows):
    return [(a, int(o, 16)) for a, _, m, o, _ in rows if m == "call" and o.startswith("0x")]


def e9_sites(va, length):
    off = PH.va2off(secs, va)
    blob = data[off : off + length]
    return [va + k for k in range(len(blob) - 4) if blob[k] == 0xE9]


def lib_pins():
    src = open(LIB_PROBE, encoding="utf-8").read()
    i = src.index('PINS = json.loads(r"""')
    j = src.index('"""', i + 30)
    return json.loads(src[src.index("{", i) : j])


LIB = lib_pins()

# ---------------------------------------------------------------- S1/S2/S3
body_facts = {}
for key, (va, length) in (("case1_f2d58b0", (CASE1_VA, CASE1_LEN)),
                          ("armwait_f2ed9d0", (ARM_VA, ARM_LEN))):
    pin = PINS["bodies"][key]
    rows = decode_body(va, length)
    check("S1.%s.extent" % key, pin["va"] == va and pin["len"] == length, "%d/%d" % (pin["va"], pin["len"]))
    check("S1.%s.nins" % key, pin["nins"] == len(rows), "%d vs %d" % (pin["nins"], len(rows)))
    ok_addr = all(p["va"] == a for p, (a, _, _, _, _) in zip(pin["lines"], rows))
    ok_bytes = all(p["bytes"] == b5 for p, (_, _, _, _, b5) in zip(pin["lines"], rows))
    ok_text = all(norm(p["text"]) == norm(("%s %s" % (m, o)).strip()) for p, (_, _, m, o, _) in zip(pin["lines"], rows))
    check("S1.%s.addr" % key, ok_addr)
    check("S1.%s.bytes" % key, ok_bytes)
    check("S1.%s.text" % key, ok_text)
    lib = LIB["bodies"][key]
    lib_txt = [norm(("%s %s" % (m, o)).strip()) for m, o in lib["seq"]]
    mine_txt = [norm(("%s %s" % (m, o)).strip()) for _, _, m, o, _ in rows]
    diff = [(k, a, b) for k, (a, b) in enumerate(zip(lib_txt, mine_txt)) if a != b]
    check("S3.%s.lib_flat_seq_zero_diff" % key, lib["nins"] == len(rows) and not diff, str(diff[:3]))
    body_facts[key] = rows

case1 = body_facts["case1_f2d58b0"]
arm = body_facts["armwait_f2ed9d0"]
idx1 = {r[0]: k for k, r in enumerate(case1)}

# ---------------------------------------------------------------- S4 census
c1_calls = calls_of(case1)
ar_calls = calls_of(arm)
expect1 = ST["census_expect_case1"]
got1 = {}
for _, callee in c1_calls:
    got1[callee] = got1.get(callee, 0) + 1
check("S4.case1.e8_count", len(c1_calls) == ST["census_e8_case1"], str(len(c1_calls)))
check("S4.case1.callee_dist", got1 == {int(k, 16): v for k, v in expect1.items()}, "%r" % got1)
check("S4.case1.e9_zero", not e9_sites(CASE1_VA, CASE1_LEN))
expect_ar = ST["census_expect_arm"]
got_ar = {}
for _, callee in ar_calls:
    got_ar[callee] = got_ar.get(callee, 0) + 1
check("S4.armwait.e8_count", len(ar_calls) == ST["census_e8_arm"], str(len(ar_calls)))
check("S4.armwait.callee_dist", got_ar == {int(k, 16): v for k, v in expect_ar.items()}, "%r" % got_ar)
check("S4.armwait.e9_zero", not e9_sites(ARM_VA, ARM_LEN))

# ---------------------------------------------------------------- S5 branches
c1_br = [(a, m, int(o, 16)) for a, _, m, o, _ in case1
         if m == "jmp" or (m.startswith("j") and o.startswith("0x"))]
check("S5.case1.jcc_count", len(c1_br) == ST["jcc_case1"], str(len(c1_br)))
check("S5.case1.no_jmp", all(m != "jmp" for _, m, _ in c1_br))
check("S5.case1.targets_in_body", all(t in idx1 for _, _, t in c1_br))
br_table = {a: (m, t) for a, m, t in c1_br}
expect_br = {int(a, 16): (m, int(t, 16)) for a, (m, t) in ST["branch_table_case1"].items()}
check("S5.case1.branch_table", br_table == expect_br, str(set(br_table) ^ set(expect_br)))

ar_br = [(a, m, int(o, 16)) for a, _, m, o, _ in arm if m.startswith("j") and o.startswith("0x")]
expect_ar_br = {int(a, 16): (m, int(t, 16)) for a, (m, t) in ST["branch_table_arm"].items()}
ok_ar = {a: (m, t) for a, m, t in ar_br} == expect_ar_br
check("S5.armwait.branch_table", ok_ar, str(sorted(ar_br)))

# ---------------------------------------------------------------- S6 key stations
st_pos = ST["arm_positive"]
st_zero = ST["arm_zero"]
st_fs2 = ST["fullscale2_site"]
st_comp = ST["completion_site"]
imm_site = ST["imm_site"]
gate_site = ST["gate_site"]
check("S6.case1.station_kinds",
      line_at(case1, st_pos)[2] == "call" and line_at(case1, st_zero)[2] == "call"
      and line_at(case1, st_fs2)[2] == "call" and line_at(case1, st_comp)[2] == "call",
      "station kinds")
check("S6.case1.callees",
      calls_of([line_at(case1, st_pos)])[0][1] == 0x6F2ED9D0
      and calls_of([line_at(case1, st_zero)])[0][1] == 0x6F2ED9D0
      and calls_of([line_at(case1, st_fs2)])[0][1] == 0x6F2E72B0
      and calls_of([line_at(case1, st_comp)])[0][1] == 0x6F2CDBA0,
      "station callees")
check("S6.case1.imm_line",
      "mov ecx, 0x4009007e" == norm(("%s %s" % (line_at(case1, imm_site)[2], line_at(case1, imm_site)[3])).strip())
      and line_at(case1, imm_site)[4] == "b97e000940",
      "GameStart imm line")
gate_f32 = PH.rf32(data, secs, ST["gate_addr"])
check("S6.gate_const_f32_zero", gate_f32 == 0.0, repr(gate_f32))
check("S6.gate_line",
      ("comiss", "xmm0, dword ptr [0x6f950d84]") == (line_at(case1, gate_site)[2], line_at(case1, gate_site)[3]),
      "gate comiss line")
ecx_sites = ST["ecx_esi_sites"]
check("S6.r520_join.ecx_esi",
      all("ecx, esi" in line_at(case1, v)[3] for v in ecx_sites),
      "r520 pinned ecx=esi sites machine-join")
mode_sites = [a for a, t in c1_calls if t == 0x6F30E910]
check("S6.mode_query_sites_x3", mode_sites == ST["mode_sites"], "%r" % [hex(x) for x in mode_sites])

# ---------------------------------------------------------------- S7 verdict
blk_lo, blk_hi = ST["blockC"]
blk_c = [r for r in case1 if blk_lo <= r[0] <= blk_hi]
check("S7a.blockC_range", blk_c[0][0] == blk_lo and blk_c[-1][0] + blk_c[-1][1] - 1 <= blk_hi,
      "%08x..%08x" % (blk_c[0][0], blk_c[-1][0]))
blk_c_calls = calls_of(blk_c)
check("S7a.zero_arm_only_exit",
      [t for _, t in blk_c_calls if t != 0x6F30E910] == [0x6F2ED9D0]
      and [a for a, t in blk_c_calls if t == 0x6F2ED9D0] == [st_zero],
      "%r" % [(hex(a), hex(t)) for a, t in blk_c_calls])
check("S7a.zero_arg_via_eax",
      line_at(case1, ST["zero_arg_site"])[2] == "mov" and "esp], eax" in line_at(case1, ST["zero_arg_site"])[3],
      "[esp]=eax=0 store line")
check("S7b.no_fullscale_in_session_end",
      all(t not in (0x6F2E72B0, 0x6F2CDBA0) for _, t in blk_c_calls),
      "block C callee set excludes fs2/completion")
ar_fs = [r for r in arm if r[2] == "call" and r[3].startswith("0x6f2e72b0")][0]
ar_fs_k = {r[0]: k for k, r in enumerate(arm)}[ar_fs[0]]
ar_push1 = arm[ar_fs_k - 1]
check("S7c.armwait_push1_before_fs2",
      norm(("%s %s" % (ar_push1[2], ar_push1[3])).strip()) == "push 1"
      and ar_push1[4] == ST["ar_push1_bytes"] and ar_push1[0] + 2 == ar_fs[0],
      "push1@%08x bytes=%s fs=%08x" % (ar_push1[0], ar_push1[4], ar_fs[0]))
ar_tail = [r for r in arm if r[0] >= ST["ar_tail"]]
check("S7d.armwait_gate_tail_no_eax",
      ar_tail[0][2] == "pop" and not any(r[2] == "mov" and "eax, 1" in r[3] for r in arm),
      "tail=%r" % [r[2] for r in ar_tail])
check("S7e.armwait_gate_targets",
      all(t == ST["ar_tail"] for _, (_, t) in expect_ar_br.items()),
      "all three armwait gates -> tail")

# ---------------------------------------------------------------- S8 fullscale branch position
fs_push = line_at(case1, ST["fs_push"])
comp_pre = line_at(case1, ST["comp_pre"])
check("S8.fullscale_block",
      fs_push[2] == "push" and fs_push[4] == ST["fs_push_bytes"] and st_fs2 == ST["fs_push"] + 4
      and comp_pre[2] == "mov" and st_comp == ST["comp_pre"] + 2,
      "push2..fs2..compPre..comp layout")
entries = sorted(a for a, (_, t) in expect_br.items() if t == ST["fs_push"])
check("S8.fullscale_entries", entries == ST["fs_entries"], "%r" % [hex(x) for x in entries])
check("S8.remaining_le0_to_completion_pre",
      br_table[ST["jae_le0_site"]] == ("jae", ST["comp_pre"]),
      "jae -> completion pre (skips direct fs2)")
check("S8.status4_exit_ret1",
      br_table[ST["early_exit_site"]] == ("je", ST["early_exit_target"])
      and norm(("%s %s" % (line_at(case1, ST["early_exit_target"])[2],
                           line_at(case1, ST["early_exit_target"])[3])).strip()) == "mov eax, 1",
      "status4 exit merges into tail mov eax,1")

# ---------------------------------------------------------------- S9 completion body gate order (in-lib join)
tc = LIB["bodies"]["tcomplete_f2cdba0"]["seq"]
tc_txt = [norm(("%s %s" % (m, o)).strip()) for m, o in tc]
expect_tc = [
    "push esi", "mov esi, ecx", "lea ecx, [esi + 0x16c]", "call 0x6f7c0420",
    "cmp dword ptr [esi + 0x1e4], 0", "je 0x6f2cdbc9",
    "call 0x6f30e910", "test eax, eax", "je 0x6f2cdbc9",
    "push 2", "mov ecx, esi", "call 0x6f2e72b0",
    "mov ecx, dword ptr [esi + 0x1f4]", "call 0x6f30ecf0",
    "mov eax, 1", "pop esi", "ret",
]
check("S9.tcomplete_gate_order", tc_txt == expect_tc, "completion gate order join")
s3_txt = [norm(("%s %s" % (m, o)).strip()) for m, o in LIB["bodies"]["slot3_f2d1f00"]["seq"]]
check("S9.slot3_jmp_case1", "jmp 0x6f2d58b0" in s3_txt, "slot3 case1 tail-jump target")

# ---------------------------------------------------------------- S10 archive claims
def file_has(path, needle):
    return needle in open(os.path.join(ROOT, path), encoding="utf-8").read()


check("S10.e0271_dual_arm_sites", file_has("docs/evidence/e0271.md", "0x6f2d5954")
      and file_has("docs/evidence/e0271.md", "0x6f2d5996"), "SEQ-EV dual arm pins in file")
check("S10.e0271_fact4_old_reading", file_has("docs/evidence/e0271.md", "FUN_6f2e72b0(2)（满标度投递"),
      "fact4 old reading present")
check("S10.loadingpump_old_note", file_has("crates/war3/src/glue/loadingpump.rs", "满标度直投+完成体"),
      "old else-branch note present (affected surface)")
check("S10.r521_ledger_handoff", file_has(".zcode/plans/menu-parity-ledger.md", "0x6f2d59bf 界内满标度支位置未钉"),
      "R521 handoff question in ledger")

# ---------------------------------------------------------------- summary
emit("")
emit("MENU-CASE1SEQ-EV（menu 台账 R522＝R521 沿留移交①兑现）case1 全体逐支 SEQ")
emit("＋R521 问句机械裁定；在库基面 probe_e0271c PIN（R520 flat SEQ）零 diff 复验。")
emit("")
emit("-- body extent (machine) --")
emit("FUN_6f2d58b0  [0x6f2d58b0,0x6f2d59bf) 271B/81 ins/%d E8/%d jcc all-in-body/E9 zero" % (ST["census_e8_case1"], ST["jcc_case1"]))
emit("FUN_6f2ed9d0  [0x6f2ed9d0,0x6f2eda27)  87B/30 ins/%d E8/%d jcc all-in-body/E9 zero" % (ST["census_e8_arm"], ST["jcc_arm"]))
emit("")
emit("-- case1 per-insition true addresses (81) --")
call_sites = {a: t for a, t in c1_calls}
for a, sz, m, o, b5 in case1:
    tag = ""
    if a in call_sites:
        tag = "; call 0x%08x" % call_sites[a]
    if a == st_pos:
        tag += " ; ARM+delay (r520 join)"
    elif a == st_zero:
        tag += " ; ARM+0 session-end sole exit"
    elif a == st_fs2:
        tag += " ; fullscale(2) submit station"
    elif a == st_comp:
        tag += " ; completion body station"
    elif a == imm_site:
        tag += " ; GameStart event imm"
    elif a == gate_site:
        tag += " ; remaining>0.0f gate (const=0.0f)"
    marks = ""
    if a in br_table:
        bm, bt = br_table[a]
        marks = "  ->0x%08x(%s)" % (bt, bm)
    emit("0x%08x  %2d  %-8s %-38s %-8s %s%s" % (a, sz, b5, ("%s %s" % (m, o)).strip(), m, marks, tag))
emit("")
emit("-- armwait per-insition true addresses (30) --")
ar_call_sites = {a: t for a, t in ar_calls}
for a, sz, m, o, b5 in arm:
    tag = ""
    if a in ar_call_sites:
        tag = "; call 0x%08x" % ar_call_sites[a]
    if a == ST["ar_push1_site"]:
        tag += " ; fullscale(1) arg (6a01)"
    elif a == ST["ar_tail"]:
        tag += " ; gate-fail tail: no mov eax"
    elif a == ST["ar_gate_delay"]:
        tag += " ; delay<=0 gate (r520 join)"
    marks = ""
    if a in expect_ar_br:
        bm, bt = expect_ar_br[a]
        marks = "  ->0x%08x(%s)" % (bt, bm)
    emit("0x%08x  %2d  %-8s %-38s %-8s %s%s" % (a, sz, b5, ("%s %s" % (m, o)).strip(), m, marks, tag))
emit("")
emit("-- case1 branch table (10 jcc, all in-body) --")
for a, m, t in c1_br:
    emit("0x%08x  %-4s -> 0x%08x  (idx %d)" % (a, m, t, idx1[t]))
emit("")
emit("-- census (machine) --")
emit("case1 E8 %d: {6f30fa20:1 unregister, 6f154da0:1 time-source, 6f0a3300:1 media-lookup," % ST["census_e8_case1"])
emit("   6f18ed50:1 preroll(1.0), 6f184f00:1 preroll(0), 6f30e910:3 mode-query,")
emit("   6f2ed9d0:2 arm, 6f2e72b0:1 fullscale, 6f2cdba0:1 completion}  E9 zero")
emit("armwait E8 %d: {6f2e72b0:1 fullscale(1), 6f09c6f0:1, 6f7c0480:1 timer-start}  E9 zero" % ST["census_e8_arm"])
emit("")
emit("-- verdict: R521 question (machine) --")
emit("① session-end path (loading & mode==0 stable) = 0x6f2d593c je -> 0x6f2d5963")
emit("   -> 0x6f2d5973 je -> 0x6f2d597e recheck block -> fall-through -> ZERO-DELAY ARM")
emit("   station 0x6f2d5996 ([esp]=eax=0) -> ret 1.  No fullscale(2), no completion body")
emit("   inside block C [0x6f2d597e..0x6f2d59a4].")
emit("② 『再满标度』半句否定：zero-delay arm enters FUN_6f2ed9d0 -> gates pass -> push 1")
emit("   (6a01) call 0x6f2e72b0 = fullscale(1) arg 1 (audio chain, ArmWaitOutcome")
emit("   activation join) -> 0x6f09c6f0 -> vt slot7(1) -> comiss 0x6f2eda0a jae (delay=0)")
emit("   -> tail, timer NOT created.  Arg 1 != fullscale 2.")
emit("③ fullscale branch position pinned = [0x6f2d59a5..0x6f2d59b4]: push 2@0x6f2d59a5 ->")
emit("   call 0x6f2e72b0@0x6f2d59a9 -> completion pre 0x6f2d59ae -> call 0x6f2cdba0@")
emit("   0x6f2d59b0.  Four entries = main not-loading + recheck not-loading x2 +")
emit("   recheck mode-revived.")
emit("④ remaining<=0 (loading & session-live) = 0x6f2d597c jae -> 0x6f2d59ae completion")
emit("   pre = SKIPS direct fullscale(2); the (2) submit happens inside completion body")
emit("   (tcomplete gate order join: disarm -> load gate -> mode gate -> fs2 -> notify).")
emit("⑤ status4 early exit = 0x6f2d58cf je -> 0x6f2d59b5 merged tail mov eax,1 -> ret 1")
emit("   (same return value as all other paths).")
emit("⑥ armwait gate-fail tail (3 jcc -> 0x6f2eda22) has no mov eax: return value unset")
emit("   on gate-fail paths (machine-literal note).")
emit("")
emit("-- fact-4 old reading correction candidates (archive-only, no code) --")
emit("E-0271 fact ④ 『remaining<=0 或会话结束 -> FUN_6f2e72b0(2)+FUN_6f2cdba0』三分：")
emit("  a. session-end (loading, mode==0 stable) = zero-delay arm -> fullscale(1)+chain,")
emit("     no timer, no completion body — old reading does not hold on this path;")
emit("  b. remaining<=0 (loading, session-live) = completion body direct call, fullscale(2)")
emit("     carried by completion-body conditional gate (once) — 『+FUN_6f2cdba0』 half")
emit("     holds, direct-submit half moves inside completion body;")
emit("  c. not-loading path = case1 direct fullscale(2) + completion body (body gate")
emit("     closed: disarm then straight tail, no resubmit/no notify) — third path old")
emit("     reading did not split out.")
emit("Affected surface: crates/war3/src/glue/loadingpump.rs pump_case1 else-branch")
emit("『无条件满标度直投+完成体（case1 路双投机械形）』note — landing the correction is")
emit("a write-window task; this window archives evidence only (R521 问句裁定落档不落码).")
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
