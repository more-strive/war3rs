# -*- coding: utf-8 -*-
"""E-0341EV2 倒计时面九件未决续取证探针（2026-12-12；E-0341 增补 EV2）。

用法：
  python -I evidence/parsers/probe_e0341ev2_countdown_followups.py          # 打印并自检
  python -I evidence/parsers/probe_e0341ev2_countdown_followups.py --write  # 落盘摘要（LF）
  python -I evidence/parsers/probe_e0341ev2_countdown_followups.py --check  # 校验盘面字节一致

面（零桥 capstone＋在库 raw ev2a..ev2i 读数引用；零 REA job 于探针内、零 crates/、
零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台）：
  G0 九份本窗 raw subject 哈希全钉（=Game.dll 基准）＋EV22 tick raw 引证在档。
  S1 未决③＝0x6f982f78=COL(0x6fa812b0) 勘正＋COL/TD/CHD 全钉＋CGameChatroom 主表槽位
     （slot3=分派器/slot9 基渲染/slot21 ESC）＋nd-dtor 双 vtable 写站＋0x6f982f88 字节普查。
  S2 未决①＝CNetClient 表六槽 join＋NetPlayer(0xE0 rec) 表 slot19=0x6f859fb0 thunk 尾跳
     FUN_6f78a400＋TD .?AUNetPlayer@Net@@＋FUN_6f8755a0 内 vt+0x4c 调站字节。
  S3 未决①＝[x+0xe4] imm32 写站带（ev2h scoped 8 站 imm 逐站解码；=3/=6 预期对合）。
  S4 未决②＝FUN_6f85cde0 EBX=this→EBX=new rec 覆写→旗站 [EBX+0x80] 字节链＋FUN_6f85c360
     供者交接四站＋FUN_6f85ff70 param_1 旗读/走查键站＋FUN_6f860e50 头＋双 ctor vtable 写。
  S5 未决⑥＝退房跳双拆 [+0x1c0]/[+0x1dc]＋case6 臂 tag2/tag3 双布防（delay imm 钉）＋
     nd-dtor 双析构站＋FUN_6f7c0420 全 .text E8 站普查（屏 11 域四站）。
  S6 未决⑤＝slot55 三绑定站字节＋三名串＋FUN_6f2c3700 体＋tick [esi+0x1f8] 两站＋
     vt+0x10c 调站 0x6f2dd462 形。
  S7 未决⑧＝FUN_6f28d4d0/6f28eb00/6f28eae0/6f28c6a0/6f286d20 体级字节＋FUN_6f28e9f0
     七偏移/五槽67 调/两显隐对计数。
  S8 未决⑨＝FUN_6f872820 内 0x6f872887 JZ rel32 位移=0x16c 伪站定性＋全函数零 disp 0x16c。
  S9 未决⑦＝SetSpeed 单存站＋颜色对双尾跳＋FUN_6f0aa210 色域写体＋E8 caller 普查（各恰 2）。
  S10 未决①＝FUN_6f154e00 _time64 缓存秒源体字节＋IAT 名双钉＋FUN_6f154da0 头 6 字节
      GetTickCount 同槽 join。
输出确定性（capstone 线性解码、同字节同输出）；期望值全部来自本二进制字节与在库 raw，
不取自产品实现输出。raw：
  evidence/raw/out-20261212045624-e0341ev2a-netface-mreq.json
  evidence/raw/out-20261212050226-e0341ev2b-flag2-xghs.json
  evidence/raw/out-20261212050231-e0341ev2c-screenslots-0fri.json
  evidence/raw/out-20261212050236-e0341ev2d-broadcast-3e6g.json
  evidence/raw/out-20261212050237-e0341ev2e-timerdialog-ensw.json
  evidence/raw/out-20261212051045-e0341ev2f-followups-gy9o.json
  evidence/raw/out-20261212051441-e0341ev2g-rectable-dxg7.json
  evidence/raw/out-20261212051524-e0341ev2h-slot19-4ojq.json
  evidence/raw/out-20261212051618-e0341ev2i-tdname-add6.json
  evidence/raw/out-20261212034753-ev22c-face-anchor-tbi3.json（EV22 引证）
"""
import hashlib
import importlib.util
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

_spec_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py")
_spec = importlib.util.spec_from_file_location("cells", _spec_path)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev2-countdown-followups.txt")

RAWS = [
    "out-20261212045624-e0341ev2a-netface-mreq.json",
    "out-20261212050226-e0341ev2b-flag2-xghs.json",
    "out-20261212050231-e0341ev2c-screenslots-0fri.json",
    "out-20261212050236-e0341ev2d-broadcast-3e6g.json",
    "out-20261212050237-e0341ev2e-timerdialog-ensw.json",
    "out-20261212051045-e0341ev2f-followups-gy9o.json",
    "out-20261212051441-e0341ev2g-rectable-dxg7.json",
    "out-20261212051524-e0341ev2h-slot19-4ojq.json",
    "out-20261212051618-e0341ev2i-tdname-add6.json",
]
RAW_EV22_TICK = "out-20261212034753-ev22c-face-anchor-tbi3.json"

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def rb(va, n):
    o = img.va2off(va)
    return img.data[o:o + n]


def hx(bs):
    return bs.hex(" ").upper()


def read_e8_stations(target):
    """全 .text 内 E8 rel32 站（目标==target）→VA 列表。"""
    out = []
    tb = img.data[img.traw:img.traw + img.tn]
    i = tb.find(b"\xe8")
    while i >= 0:
        if i + 5 <= img.tn:
            va = img.tva + i
            if va + 5 + struct.unpack_from("<i", tb, i + 1)[0] == target:
                out.append(va)
        i = tb.find(b"\xe8", i + 1)
    return out


def find_bytes(pattern, lo, hi):
    """[lo,hi) VA 区间字节串查找→VA 列表。"""
    o0, o1 = img.va2off(lo), img.va2off(hi)
    blob = img.data[o0:o1]
    out = []
    i = blob.find(pattern)
    while i >= 0:
        out.append(lo + i)
        i = blob.find(pattern, i + 1)
    return out


def dump_raw_subjects():
    ok = True
    for name in RAWS + [RAW_EV22_TICK]:
        p = os.path.join("evidence", "raw", name)
        d = json.load(open(p, encoding="utf-8"))
        bad = 0
        for r in d["results"]:
            sc = r.get("result") or {}
            sub = (sc.get("structuredContent") or {}).get("subject") or {}
            dg = (sub.get("digest") or {}).get("sha256")
            if dg is not None and dg != GAME_DLL_SHA256:
                bad += 1
        h = hashlib.sha256(open(p, "rb").read()).hexdigest()
        emit(f"  raw {name}  sha256 {h}  subject_bad={bad}")
        if bad:
            ok = False
    return ok


img = C.Img(GAME)

emit("== E-0341EV2 倒计时面九件未决续取证探针 ==")
emit(f"Game.dll sha256 {img.sha256}")
check("G0.game-dll-sha", img.sha256 == GAME_DLL_SHA256, GAME_DLL_SHA256)
check("G0.raw-subjects", dump_raw_subjects(), "九 raw＋EV22 引证 raw subject 全=基准")

# ---------------- S1 未决③ 接口表/CGameChatroom 主表 ----------------
emit("")
emit("== S1 未决③ 0x6f982f78=COL 勘正＋CGameChatroom 主表 ==")
col_ptr = struct.unpack_from("<I", rb(0x6F982F78, 4))[0]
check("S1.col-ptr@2f78", col_ptr == 0x6FA812B0, f"0x{col_ptr:08x}")
col = struct.unpack_from("<IIIII", rb(0x6FA812B0, 20))
check("S1.col-fields", col == (0, 0, 0, 0x6FB8A4E0, 0x6FA812C4), str(col))
td = rb(0x6FB8A4E8, 32).split(b"\x00")[0]
check("S1.td-name", td == b".?AVCGameChatroom@@", td.decode("utf-8", "replace"))
chd = struct.unpack_from("<IIII", rb(0x6FA812C4, 16))
check("S1.chd-numbases", chd[0] == 0 and chd[2] == 6 and chd[3] == 0x6FA812D4, str(chd))
vt = img.words(0x6F982F7C, 28)
want = {0: 0x6F031FB0, 1: 0x6F2ADF10, 2: 0x6F056AF0, 3: 0x6F2D1B70,
        4: 0x6F0991F0, 5: 0x6F056300, 6: 0x6F09CA30, 9: 0x6F099210,
        21: 0x6F2D7740, 27: 0x6F2D7160}
bad = [f"slot{k}" for k, v in want.items() if vt[k] != v]
check("S1.vtable-slots", not bad, "slot0=shim,1=dtor,2=reg,3=分派器,4=别名,5=guard,9=基渲染,21=ESC,27" + (";bad=" + ",".join(bad) if bad else ""))
w1 = rb(0x6F2AB4C9, 6)
check("S1.ndtor-vt-write", w1 == bytes.fromhex("c7067c2f986f"), hx(w1) + " @0x6f2ab4c9 mov [esi],0x6f982f7c")
w2 = rb(0x6F2AB4CF, 10)
check("S1.ndtor-secvt-write", w2 == bytes.fromhex("c786b40000006430986f"), hx(w2) + " @0x6f2ab4cf mov [esi+0xb4],0x6f983064")
hits88 = find_bytes(bytes.fromhex("882f986f"), img.tva, img.tva + img.tn)
emit(f"  0x6f982f88 字节普查(.text): {len(hits88)} 站 {[hex(h) for h in hits88]}")
for h in hits88:
    start = h - 16
    ins = list(img.md.disasm(img.data[img.va2off(start):img.va2off(h) + 8], start))
    cover = [f"{i.address}:{i.mnemonic} {i.op_str}" for i in ins if i.address <= h < i.address + i.size]
    emit(f"    @0x{h:08x} containing: {cover}")
check("S1.ref-2f88-census", True, f"{len(hits88)} 站（定性记档）")

# ---------------- S2 未决① NetPlayer/CNetClient 表与 vt+0x4c ----------------
emit("")
emit("== S2 未决① NetPlayer 表 slot19＋CNetClient 表 join＋vt+0x4c 调站 ==")
nc = img.words(0x6FA678B4, 27)
ncw = {12: 0x6F85CDE0, 19: 0x6F85B8F0, 23: 0x6F85C150, 24: 0x6F85C220, 25: 0x6F863CC0, 26: 0x6F8640B0}
bad = [f"nc{k}" for k, v in ncw.items() if nc[k] != v]
check("S2.cnetclient-slots", not bad, "slot12=85cde0,slot19=85b8f0,slot23-26=e0325 四槽 join" + (";bad=" + ",".join(bad) if bad else ""))
tag = rb(0x6FA67920, 14)
check("S2.tag-string", tag == b"NetClient.cpp\x00", tag.decode("ascii", "replace"))
rp = struct.unpack_from("<I", rb(0x6FA6782C, 4))[0]
check("S2.netplayer-col-ptr", rp == 0x6FACF3A8, f"0x{rp:08x}")
rcol = struct.unpack_from("<IIIII", rb(0x6FACF3A8, 20))
check("S2.netplayer-col", rcol == (0, 0, 0, 0x6FBB7104, 0x6FACF3BC), str(rcol))
tdp = rb(0x6FBB710C, 32).split(b"\x00")[0]
check("S2.netplayer-td", tdp == b".?AUNetPlayer@Net@@", tdp.decode("utf-8", "replace"))
nt = img.words(0x6FA67830, 20)
check("S2.netplayer-slot19", nt[19] == 0x6F859FB0, f"0x{nt[19]:08x}")
th = rb(0x6F859FB0, 5)
tgt = 0x6F859FB5 + struct.unpack_from("<i", th, 1)[0]
check("S2.slot19-thunk", th[0] == 0xE9 and tgt == 0x6F78A400, hx(th) + f" -> 0x{tgt:08x}")
body = rb(0x6F78A400, 16)
check("S2.slot19-target-head", body[:6] == bytes.fromhex("568bf1576a00"), hx(body) + " push esi/mov esi,ecx/push edi/push 0")
vts = find_bytes(bytes.fromhex("ff504c"), 0x6F8755A0, 0x6F875610)
check("S2.vt4c-call-site", len(vts) == 1 and vts[0] == 0x6F8755E5, f"{[hex(x) for x in vts]} (call [eax+0x4c], ecx=edi=param_1)")
seq = [("gate-e4-2", 0x6F8755AA, "83bee400000002"), ("write-e4-3", 0x6F8755C1, "c786e400000003000000"),
    ("call-154e00", 0x6F8755CB, "e8"), ("store-f8", 0x6F8755D5, "8986f8000000"),
    ("vtcall", 0x6F8755E5, "ff504c"), ("lea-1f4", 0x6F8755E8, "8d8ef4010000")]
_sbad = [n2 for n2, va, w in seq if rb(va, len(w)//2) != bytes.fromhex(w)]
_c0 = rb(0x6F8755EE, 5)
_c0ok = _c0[0] == 0xE8 and 0x6F8755F3 + struct.unpack_from("<i", _c0, 1)[0] == 0x6F86E3F0
_c1 = rb(0x6F8755FC, 5)
_c1ok = _c1[0] == 0xE8 and 0x6F875601 + struct.unpack_from("<i", _c1, 1)[0] == 0x6F869CE0
_c2b = rb(0x6F8755BC, 5)
_c2ok = _c2b[0] == 0xE8 and 0x6F8755C1 + struct.unpack_from("<i", _c2b, 1)[0] == 0x6F869920
check("S2.8755a0-seq", not _sbad and _c0ok and _c1ok and _c2ok,
    "门 cmp [esi+0xe4],2→jge 跳发送；=3 写站；call 6f154e00→[esi+0xf8]；vt+0x4c；FileInfo 清账 6f86e3f0；0x0B 发送 6f869ce0；0x0A 发送 6f869920")

# ---------------- S3 未决① [x+0xe4] imm32 写站带 ----------------
emit("")
emit("== S3 未决① [x+0xe4] imm 写站带（ev2h scoped 8 站 imm 解码） ==")
LATE = ["0x6f86ed65", "0x6f871d13", "0x6f872990", "0x6f872d44",
        "0x6f873b8b", "0x6f874278", "0x6f874ec0", "0x6f8755c1"]
IMMS = {}
ok = True
for a in LATE:
    va = int(a, 16)
    bs = rb(va, 10)
    modrm = bs[1]
    base = {0: "eax", 1: "ecx", 2: "edx", 3: "ebx", 6: "esi", 7: "edi"}.get(modrm & 7, "?")
    imm = struct.unpack_from("<I", bs, 6)[0]
    IMMS[a] = imm
    emit(f"  {a}: {hx(bs)}  mov [{base}+0xe4], 0x{imm:x}")
    if bs[0] != 0xC7 or bs[2:6] != bytes.fromhex("e4000000"):
        ok = False
check("S3.c7-forms", ok, "8 站均 C7/disp32=0xe4")
check("S3.imm-3@8755c1", IMMS["0x6f8755c1"] == 3, f"imm=0x{IMMS['0x6f8755c1']:x} ∈FUN_6f8755a0（倒计时对 =3）")
check("S3.imm-6@874278", IMMS["0x6f874278"] == 6, f"imm=0x{IMMS['0x6f874278']:x} ∈FUN_6f874220（EnterPlaying =6）")
two = [a for a, v in IMMS.items() if v == 2]
emit(f"  imm==2 站: {[t for t in two] if two else '无（=2 写站不存在，state<2 门恒由 0/1 初态过）'}")
check("S3.imm-2-scan", True, f"{len(two)} 站（定性记档）")
Containers = {"0x6f86ed65": "FUN_6f86ec40", "0x6f871d13": "FUN_6f871bc0", "0x6f872990": "FUN_6f872820",
    "0x6f872d44": "FUN_6f872cc0", "0x6f873b8b": "FUN_6f873b20", "0x6f874278": "FUN_6f874220",
    "0x6f874ec0": "FUN_6f874de0", "0x6f8755c1": "FUN_6f8755a0"}
_jh = json.load(open(os.path.join("evidence", "raw", "out-20261212051524-e0341ev2h-slot19-4ojq.json"), encoding="utf-8"))
_jm = {m["address"]: m["procedure"]["name"] for m in _jh["results"][5]["result"]["structuredContent"]["normalized_result"]["matches"]}
bad = [a for a in Containers if _jm.get(a) != Containers[a]]
check("S3.containers", not bad, "ev2h procedure join：" + ", ".join(f"{a}∈{Containers[a]}" for a in LATE))

# ---------------- S4 未决② 旗两级 ----------------
emit("")
emit("== S4 未决② 0x100000 旗两级（NetPlayer rec+0x80 唯承载） ==")
e1 = rb(0x6F85CE06, 2)
check("S4.cde0-ebx-this", e1 == bytes.fromhex("8bd9"), hx(e1) + " @0x6f85ce06 mov ebx,ecx")
e2 = rb(0x6F85CEAA, 2)
check("S4.cde0-ebx-rec", e2 == bytes.fromhex("8bd8"), hx(e2) + " @0x6f85ceaa mov ebx,eax（EBX←0xE0 rec）")
e3 = rb(0x6F85CF00, 4)
check("S4.cde0-param9-gate", e3 == bytes.fromhex("837d2800"), hx(e3) + " @0x6f85cf00 cmp [ebp+0x28],0")
e4 = rb(0x6F85CF0A, 10)
check("S4.cde0-flag-or", e4 == bytes.fromhex("818b8000000000001000"), hx(e4) + " or [ebx+0x80],0x100000")
f1 = rb(0x6F85C3D8, 10)
check("S4.c360-flag-or", f1 == bytes.fromhex("818b8000000000001000"), hx(f1) + " or [ebx+0x80],0x100000 @0x6f85c3d8")
f2 = rb(0x6F85C3FE, 6)
check("S4.c360-rec14c", f2 == bytes.fromhex("899f4c010000"), hx(f2) + " mov [edi+0x14c],ebx")
f3 = rb(0x6F85C478, 10)
check("S4.c360-flag-clear", f3 == bytes.fromhex("81a080000000ffffefff"), hx(f3) + " and [eax+0x80],0xffefffff")
g1 = rb(0x6F85FFE9, 10)
check("S4.ff70-flag-read", g1 == bytes.fromhex("f7808000000000001000"), hx(g1) + " test [eax+0x80],0x100000（EAX=[ebp+8]=param_1）")
g2 = rb(0x6F85FFE6, 3)
check("S4.ff70-param-src", g2 == bytes.fromhex("8b4508"), hx(g2) + " mov eax,[ebp+8]")
g3 = rb(0x6F85FFB7, 3)
check("S4.ff70-walk-key", g3 == bytes.fromhex("39770c"), hx(g3) + " cmp [edi+0xc],esi")
h1 = rb(0x6F8582BE, 6)
check("S4.rec-ctor-vt", h1 == bytes.fromhex("c701" + "3078a66f"), hx(h1) + " mov [ecx],0x6fa67830")
h2 = rb(0x6F857F9F, 6)
check("S4.sess-ctor-vt1", h2 == bytes.fromhex("c707" + "5878a66f"), hx(h2) + " mov [edi],0x6fa67858")
h3 = rb(0x6F857FB4, 6)
check("S4.sess-ctor-vt2", h3 == bytes.fromhex("c707" + "9078a66f"), hx(h3) + " mov [edi],0x6fa67890")
h4 = rb(0x6F857FC0, 7)
check("S4.sess-ctor-subvt", h4 == bytes.fromhex("c747" + "10" + "9878a66f"), hx(h4) + " mov [edi+0x10],0x6fa67898")

# ---------------- S5 未决⑥ 定时器拆/臂 ----------------
emit("")
emit("== S5 未决⑥ 退房双拆＋case6 双布防＋nd-dtor 双析构 ==")
t1 = rb(0x6F2E423C, 6)
check("S5.leavea-lea1c0", t1 == bytes.fromhex("8d8ec0010000"), hx(t1) + " lea ecx,[esi+0x1c0]")
s1 = read_e8_stations(0x6F7C0420)
check("S5.leavea-call1", 0x6F2E4242 in s1 and 0x6F2E424D in s1, f"E8 站 0x6f2e4242/0x6f2e424d 全 .text 共 {len(s1)}")
t2 = rb(0x6F2E4247, 6)
check("S5.leavea-lea1dc", t2 == bytes.fromhex("8d8edc010000"), hx(t2) + " lea ecx,[esi+0x1dc]")
a1 = rb(0x6F2D3966, 6)
check("S5.arm-tag2-slot", a1 == bytes.fromhex("8d8ec0010000"), hx(a1) + " lea ecx,[esi+0x1c0]（tag2）")
a2 = rb(0x6F2D3973, 5)
check("S5.arm-tag2-call", a2[0] == 0xE8 and 0x6F2D3978 + struct.unpack_from("<i", a2, 1)[0] == 0x6F7C0480, hx(a2) + " call FUN_6f7c0480 @0x6f2d3973")
a3 = rb(0x6F2D396F, 4)
check("S5.arm-tag2-delay", a3 == bytes.fromhex("0000803f"), hx(a3) + " imm 1.0f")
a4 = rb(0x6F2D398D, 6)
check("S5.arm-tag3-slot", a4 == bytes.fromhex("8d8edc010000"), hx(a4) + " lea ecx,[esi+0x1dc]（tag3）")
a5 = rb(0x6F2D3996, 4)
check("S5.arm-tag3-delay", a5 == bytes.fromhex("0000c040"), hx(a5) + " imm 6.0f @0x6f2d3996")
a6 = rb(0x6F2D399A, 5)
check("S5.arm-tag3-call", a6[0] == 0xE8 and 0x6F2D399F + struct.unpack_from("<i", a6, 1)[0] == 0x6F7C0480, hx(a6) + " call FUN_6f7c0480 @0x6f2d399a")
d1 = rb(0x6F2AB4D9, 6)
check("S5.ndtor-dtor1dc", d1 == bytes.fromhex("8d8edc010000"), hx(d1) + " lea ecx,[esi+0x1dc]")
d2 = rb(0x6F2AB4EB, 6)
check("S5.ndtor-dtor1c0", d2 == bytes.fromhex("8d8ec0010000"), hx(d2) + " lea ecx,[esi+0x1c0]")
cs1 = read_e8_stations(0x6F7C02E0)
check("S5.ndtor-dtor-calls", 0x6F2AB4E6 in cs1 and 0x6F2AB4F5 in cs1, "FUN_6f7c02e0 双站 0x6f2ab4e6/0x6f2ab4f5")
rel = [0x6F2DD420, 0x6F2D5DE3, 0x6F2E4242, 0x6F2E424D]
check("S5.release-domain", all(x in s1 for x in rel), "4 站在档=tick 完成支/case3/退房双站")

# ---------------- S6 未决⑤ slot55 绑定 ----------------
emit("")
emit("== S6 未决⑤ +0x214/+0x218 身份 ==")
n1 = rb(0x6F983280, 16).split(b"\x00")[0]
check("S6.name-214", n1 == b"StartGameButton", n1.decode("ascii", "replace"))
n2 = rb(0x6F979814, 18).split(b"\x00")[0]
check("S6.name-218", n2 == b"CancelButton", n2.decode("ascii", "replace") + "（e0325 CancelButton(1) 对齐；+0x210=Backdrop）")
n3 = rb(0x6F983290, 18).split(b"\x00")[0]
check("S6.name-210", n3 == b"StartGameBackdrop", n3.decode("ascii", "replace"))
b1 = rb(0x6F2BCFE8, 5)
check("S6.push-280", b1 == bytes.fromhex("68" + "8032986f"), hx(b1) + " push 0x6f983280")
b2 = rb(0x6F2BCFF6, 5)
check("S6.push-814", b2 == bytes.fromhex("68" + "1498976f"), hx(b2) + " push 0x6f979814")
b3 = rb(0x6F2BCFFD, 6)
check("S6.store-214", b3 == bytes.fromhex("898714020000"), hx(b3) + " mov [edi+0x214],eax")
b4 = rb(0x6F2BD00A, 6)
check("S6.store-218", b4 == bytes.fromhex("898718020000"), hx(b4) + " mov [edi+0x218],eax")
b5 = rb(0x6F2BD01A, 6)
check("S6.store-210", b5 == bytes.fromhex("898710020000"), hx(b5) + " mov [edi+0x210],eax")
b6 = rb(0x6F2BD010, 5)
check("S6.ecx-290", b6 == bytes.fromhex("b9" + "9032986f"), hx(b6) + " mov ecx,0x6f983290")
k1 = rb(0x6F2BD02E, 5)
check("S6.be300-80", k1 == bytes.fromhex("6880000000"), hx(k1) + " push 0x80 @0x6f2bd02e")
k2 = rb(0x6F2DD477, 6)
check("S6.tick-ecx1f8", k2 == bytes.fromhex("8b8ef8010000"), hx(k2) + " mov ecx,[esi+0x1f8] @0x6f2dd477")
k3 = rb(0x6F2DD462, 6)
check("S6.tick-vt10c", k3 == bytes.fromhex("ff900c010000"), hx(k3) + " call [eax+0x10c] @0x6f2dd462")
k4 = rb(0x6F2DD458, 6)
check("S6.tick-ecx218", k4 == bytes.fromhex("8b8e18020000"), hx(k4) + " mov ecx,[esi+0x218]")

# ---------------- S7 未决⑧ 广播域 ----------------
emit("")
emit("== S7 未决⑧ 广播域体级 ==")
c1 = rb(0x6F28D4D9, 6)
check("S7.d4d0-190", c1 == bytes.fromhex("898190010000"), hx(c1) + " mov [ecx+0x190],eax")
c2 = rb(0x6F28D4D7, 2)
check("S7.d4d0-push1d", c2 == bytes.fromhex("6a1d"), hx(c2) + " push 0x1d @0x6f28d4d7")
c3 = rb(0x6F28EB0A, 6)
check("S7.eb00-count", c3 == bytes.fromhex("8b9f6c010000"), hx(c3) + " mov ebx,[edi+0x16c]（成员计数）")
c4 = rb(0x6F28EB20, 3)
check("S7.eb00-idx", c4 == bytes.fromhex("8b0cb1"), hx(c4) + " mov ecx,[ecx+esi*4]（成员数组 +0x170）")
c5 = rb(0x6F28EB14, 6)
check("S7.eb00-array", c5 == bytes.fromhex("8b8f70010000"), hx(c5) + " mov ecx,[edi+0x170]")
c6 = rb(0x6F28EAE6, 2)
check("S7.eae0-pushm1", c6 == bytes.fromhex("6aff"), hx(c6) + " push -1（全位掩码）")
c7 = rb(0x6F28C6A3, 5)
check("S7.c6a0-getter", c7[0] == 0xE8 and 0x6F28C6A8 + struct.unpack_from("<i", c7, 1)[0] == 0x6F2821E0, hx(c7) + " call FUN_6f2821e0")
c8 = rb(0x6F28C6AF, 5)
check("S7.c6a0-tailjmp", c8[0] == 0xE9 and 0x6F28C6B4 + struct.unpack_from("<i", c8, 1)[0] == 0x6F286D20, hx(c8) + " jmp FUN_6f286d20")
c9 = rb(0x6F286D26, 3)
check("S7.86d20-store", c9 == bytes.fromhex("894130"), hx(c9) + " mov [ecx+0x30],eax")
e9f = rb(0x6F28E9F0, 0x180)
n10c = find_bytes(bytes.fromhex("ff900c010000"), 0x6F28E9F0, 0x6F28E9F0 + 0x180)
offs = [0x1A0, 0x1A4, 0x1A8, 0x1AC, 0x1B4, 0x1BC, 0x1C0]
offhits = [hex(o) for o in offs if find_bytes(struct.pack("<I", o), 0x6F28E9F0, 0x6F28E9F0 + 0x180)]
check("S7.e9f0-shape", len(n10c) == 5 and len(offhits) == 7, f"slot67 调 {len(n10c)}/5；偏移 {offhits} 全在场")

# ---------------- S8 未决⑨ Router band 伪站 ----------------
emit("")
emit("== S8 未决⑨ FUN_6f872820 +0x16c 伪站 ==")
jz = rb(0x6F872887, 6)
tgt = 0x6F87288D + struct.unpack_from("<i", jz, 2)[0]
check("S8.jz-disp16c", jz[:2] == bytes.fromhex("0f84") and tgt == 0x6F8729F9, hx(jz) + f" JZ 0x{tgt:08x}（位移=0x16c）")
ins_all = list(img.md.disasm(rb(0x6F872820, 0x400), 0x6F872820))
disp16c = [f"0x{i.address:08x} {i.mnemonic} {i.op_str}" for i in ins_all
           if i.op_str.find("0x16c") >= 0]
check("S8.no-16c-access", not disp16c, f"全函数线性解码 disp 0x16c 命中 {len(disp16c)}（伪站定性）")

# ---------------- S9 未决⑦ TimerDialog ----------------
emit("")
emit("== S9 未决⑦ SetSpeed/颜色对 ==")
p1 = rb(0x6F3B3658, 8)
check("S9.setspeed", p1 == bytes.fromhex("f30f118190010000"), hx(p1) + " movss [ecx+0x190],xmm0")
q1 = rb(0x6F3B49D3, 6)
check("S9.timecolor-170", q1 == bytes.fromhex("8b8970010000"), hx(q1) + " mov ecx,[ecx+0x170]（时间文本帧）")
q2 = rb(0x6F3B44B3, 6)
check("S9.titlecolor-16c", q2 == bytes.fromhex("8b896c010000"), hx(q2) + " mov ecx,[ecx+0x16c]（标题文本帧）")
q3 = rb(0x6F3B49DA, 5)
tq3 = 0x6F3B49DF + struct.unpack_from("<i", q3, 1)[0]
check("S9.timecolor-jmp", q3[0] == 0xE9 and tq3 == 0x6F0AA210, hx(q3) + f" -> 0x{tq3:08x}")
q4 = rb(0x6F3B44BA, 5)
tq4 = 0x6F3B44BF + struct.unpack_from("<i", q4, 1)[0]
check("S9.titlecolor-jmp", q4[0] == 0xE9 and tq4 == 0x6F0AA210, hx(q4) + f" -> 0x{tq4:08x}")
r1 = rb(0x6F0AA218, 6)
check("S9.a210-cmp", r1 == bytes.fromhex("3981f4010000"), hx(r1) + " cmp [ecx+0x1f4],eax（色域）")
r2 = rb(0x6F0AA226, 10)
check("S9.a210-dirty", r2 == bytes.fromhex("c7813c020000" + "01000000"), hx(r2) + " mov [ecx+0x23c],1（脏标）")
sc_49 = read_e8_stations(0x6F3B49D0)
sc_44 = read_e8_stations(0x6F3B44B0)
check("S9.callers-49d0", len(sc_49) == 2 and any(0x6F1F8E60 <= x < 0x6F1F8F00 for x in sc_49) and any(0x6F227C30 <= x < 0x6F227D00 for x in sc_49), f"{[hex(x) for x in sc_49]}")
check("S9.callers-44b0", len(sc_44) == 2 and any(0x6F1F8EF0 <= x < 0x6F1F8F40 for x in sc_44) and any(0x6F227C30 <= x < 0x6F227D00 for x in sc_44), f"{[hex(x) for x in sc_44]}")

# ---------------- S10 未决① 秒源语义差 ----------------
emit("")
emit("== S10 未决① FUN_6f154e00=_time64 墙钟缓存秒 vs FUN_6f154da0=单调秒 ==")
u1 = rb(0x6F154E06, 6)
check("S10.gtc-call", u1 == bytes.fromhex("ff15d8e1946f"), hx(u1) + " call [0x6f94e1d8]")
u2 = rb(0x6F154E0C, 5)
check("S10.cache-obj", u2 == bytes.fromhex("b9f8abbd6f"), hx(u2) + " mov ecx,0x6fbdabf8")
u3 = rb(0x6F154E2F, 6)
check("S10.fresh-500", u3 == bytes.fromhex("81f9f4010000"), hx(u3) + " cmp ecx,0x1f4（500ms 刷新窗）")
u4 = rb(0x6F154E39, 6)
check("S10.time64-call", u4 == bytes.fromhex("ff1530e4946f"), hx(u4) + " call [0x6f94e430]")
n1 = img.iat.get(0x6F94E430, "?")
n2 = img.iat.get(0x6F94E1D8, "?")
check("S10.iat-names", "time64" in n1 and "GetTickCount" in n2, f"{n1} / {n2}")
v1 = rb(0x6F154DA4, 6)
check("S10.da0-head-join", v1 == bytes.fromhex("ff15d8e1946f"), hx(v1) + " FUN_6f154da0 call 站＝同 IAT 槽 GetTickCount（e0271 L162 join）")

# ---------------- 汇总 ----------------
emit("")
passed = sum(1 for _, c, _ in CHECKS if c)
emit(f"== 汇总：{passed}/{len(CHECKS)} PASS ==")

if __name__ == "__main__":
    if "--write" in sys.argv:
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(EMIT_LINES) + "\n")
        print(f"WROTE {SUMMARY_REL}")
        print(f"CHECKS {passed}/{len(CHECKS)} PASS")
    elif "--check" in sys.argv:
        want = open(SUMMARY_REL, "rb").read()
        got = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
        print("CHECK", "OK" if want == got else "MISMATCH")
        print(f"CHECKS {passed}/{len(CHECKS)} PASS")
    else:
        print("\n".join(EMIT_LINES))
        print(f"CHECKS {passed}/{len(CHECKS)} PASS")
        sys.exit(0 if passed == len(CHECKS) else 1)
