# -*- coding: utf-8 -*-
"""E-0341EV3 倒计时面 EV2 新六锚取证探针（2026-12-12；E-0341 增补 EV3）。

用法：
  python -I evidence/parsers/probe_e0341ev3_six_anchors.py          # 打印并自检
  python -I evidence/parsers/probe_e0341ev3_six_anchors.py --write  # 落盘摘要（LF）
  python -I evidence/parsers/probe_e0341ev3_six_anchors.py --check  # 校验盘面字节一致

面（零桥 PE32 直读；零 REA job 于探针内、零 crates/、零 War3.exe 启动/attach、
零运行期探针、零视觉判读、零 unicorn/执行台）：
  G0 本窗 10 份 raw subject 哈希全钉（=Game.dll 基准）。
  S1 锚(a) Router_cb FUN_6f871f70 op 索引全表：ja 门（目标＝默认臂 0x6f8722a8）＋
     `jmp [eax*4+0x6f8722b0]` 形，48 槽（op 0x1d..0x4c）逐槽解出臂桩 E8 目标＝handler；
     默认臂 13 槽（返 1）＋实 handler 35 槽。
  S2 锚(b) [provider+0x2b4] 组件静态身份：FUN_6f852150 三指令尾虚派发→组件 vt 槽13；
     组件＝Net::NetClient 薄对象（vtable 0x6fa678d8／COL 0x6facf61c／TD .?AUNetClient@Net@@／
     18 槽）；provider ctor（0x6f845970/0x6f84a360）`push 0/size/tag/8` → Ordinal_401
     0x6f120628 → 基构 FUN_6f858290 → `mov [esi+0x2b4],eax`。
  S3 锚(c) NetPlayer slot4（vt+0x10）：ctor 写 [rec]=0x6fa67830／COL(-4)=0x6facf3a8／
     TD .?AUNetPlayer@Net@@；+0x4c 实调 0x6f859fb0（全 .data 唯一）→尾跳 FUN_6f78a400；
     +0x10=0x6f78a3c0（CDataRecycler.cpp:0x7a 分配包装，E8 caller 零）＝slot 非业务派发槽。
  S4 锚(d) FUN_6f7c0920 语义名：Ordinal_401 tag `CControlSet.cpp`:0x17／0x14B 节点四域／
     可见门 (ctrl+0xb0)&3／引用计数++／双链插头＝CControlSet 集加挂；
     REA caller 46 函数 ↔ 字节面 174 E8 站括区 join。
  S5 锚(e) FUN_6f28e9f0 slot67 per-control：五处 vt+0x10c（+0x1a0/1a4/1a8/1b4/1c0，实参同 edi）＋
     两组 vt+0xd4/d0 显隐对（+0x1ac/1bc）＋两处 FUN_6f292270 门（[+0x23c]==0/1）；
     slot67 基体 0x6f0a95f0 双分支立即数恒 1（置/清 bit0）。
  S6 锚(f) e0338 S6「隐 AdvancedOptions 面板」勘正：FUN_6f2dc570 合法支
     `mov ecx,[esi+0x214]`＋`call [eax+0x10c](0)`＝StartGameButton 清焦点位，非隐面板。
输出确定性（同字节同输出）；期望值全部来自本二进制字节与在库 raw，不取自产品实现输出。
raw（evidence/raw/，10 份）：
  out-20261212071131-e0341ev23a-routerop-bdax.json
  out-20261212071213-e0341ev23b-provider-8vlb.json
  out-20261212071250-e0341ev23c-ctrlset-slot67-xb2s.json
  out-20261212071335-e0341ev23d-provslot4-aor8.json
  out-20261212071510-e0341ev23e-tables-czql.json
  out-20261212071718-e0341ev23f-cols-dffl.json
  out-20261212071738-e0341ev23g-tdnames-imzp.json
  out-20261212071836-e0341ev23h-playerctor-42br.json
  out-20261212072121-e0341ev23i-netslots-5jok.json
  out-20261212072236-e0341ev23j-tablescan-i8gx.json
"""
import bisect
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
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev3-six-anchors.txt")

RAW_CTRLSET = "out-20261212071250-e0341ev23c-ctrlset-slot67-xb2s.json"
RAWS = [
    "out-20261212071131-e0341ev23a-routerop-bdax.json",
    "out-20261212071213-e0341ev23b-provider-8vlb.json",
    RAW_CTRLSET,
    "out-20261212071335-e0341ev23d-provslot4-aor8.json",
    "out-20261212071510-e0341ev23e-tables-czql.json",
    "out-20261212071718-e0341ev23f-cols-dffl.json",
    "out-20261212071738-e0341ev23g-tdnames-imzp.json",
    "out-20261212071836-e0341ev23h-playerctor-42br.json",
    "out-20261212072121-e0341ev23i-netslots-5jok.json",
    "out-20261212072236-e0341ev23j-tablescan-i8gx.json",
]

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


def u32(va):
    return struct.unpack_from("<I", rb(va, 4), 0)[0]


def hx(bs):
    return bs.hex(" ").upper()


def rel32_target(station_va, rel):
    """E8/E9 站：下一条指令起算。"""
    return station_va + 5 + rel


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


def cstr(va, n=64):
    bs = rb(va, n)
    z = bs.find(b"\x00")
    return bs[:z if z >= 0 else n].decode("latin-1")


def td_name(col_va):
    """MSVC COL → pTD → 类型描述符名（pTD+8 起 cstr）。"""
    ptd = struct.unpack_from("<I", rb(col_va, 20), 12)[0]
    return cstr(ptd + 8)


def col_of(vtable_va):
    """vtable-4 的 COL 指针。"""
    return u32(vtable_va - 4)


def raw_nr(rel_name, tool, **argmatch):
    """从在库 raw 取某一次调用的 normalized_result。"""
    p = os.path.join("evidence", "raw", rel_name)
    d = json.load(open(p, encoding="utf-8"))
    for r in d.get("results") or []:
        call = r.get("call") or {}
        if call.get("tool") != tool:
            continue
        args = call.get("args") or {}
        if any(args.get(k) != v for k, v in argmatch.items()):
            continue
        content = (r.get("result") or {}).get("content") or [{}]
        try:
            return json.loads(content[0].get("text") or "{}").get("normalized_result")
        except Exception:
            return None
    return None


img = C.Img(GAME)

emit("== E-0341EV3 倒计时面 EV2 新六锚取证探针 ==")
emit(f"Game.dll sha256 {img.sha256}")
check("G0.game-dll-sha", img.sha256 == GAME_DLL_SHA256, GAME_DLL_SHA256)

bad_raw = []
for name in RAWS:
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
        bad_raw.append(name)
check("G0.raw-subjects", not bad_raw, f"{len(RAWS)} 份本窗 raw subject 全=基准")

# ---------------- S1 锚(a) Router_cb op 索引全表 ----------------
emit("")
emit("== S1 锚(a) FUN_6f871f70 op 索引（48 槽 op 0x1d..0x4c）==")
head = rb(0x6F871F8E, 8)
check(
    "S1.dispatch-form",
    head == bytes.fromhex("8b450c") + bytes.fromhex("b901000000"),
    hx(head) + " MOV EAX,[EBP+0xc]（op 字节）＋ MOV ECX,1（默认返回值预置）",
)
tail_form = rb(0x6F871F96, 11)
check(
    "S1.ma-form",
    tail_form == bytes.fromhex("0fb6c083c0e383f82f0f87"),
    hx(tail_form) + " movzx eax,al / add eax,-0x1d / cmp eax,0x2f / ja（ma 形：非平表，索引门先出界）",
)
ja_rel = struct.unpack_from("<i", rb(0x6F871FA1, 4), 0)[0]
check(
    "S1.ja-to-default",
    0x6F871FA5 + ja_rel == 0x6F8722A8,
    f"JA → 0x{0x6F871FA5 + ja_rel:08x}（＝默认臂，出界即跳过跳表）",
)
jt = rb(0x6F871FA5, 7)
check(
    "S1.jump-table-op",
    jt == bytes.fromhex("ff2485b022876f"),
    hx(jt) + " JMP [EAX*4+0x6f8722b0]",
)

tbl = rb(0x6F8722B0, 48 * 4)
entries = [struct.unpack_from("<I", tbl, i * 4)[0] for i in range(48)]
default_arm = 0x6F8722A8
ops_default = [0x1D + i for i, e in enumerate(entries) if e == default_arm]
ops_handler = [0x1D + i for i, e in enumerate(entries) if e != default_arm]
check("S1.default-arm-count", len(ops_default) == 13, f"{[hex(o) for o in ops_default]}")
check("S1.handler-count", len(ops_handler) == 35, "35 实 handler（与 e0325 增补二「Router_cb 35 包」对合）")
dflt = rb(default_arm, 6)
check(
    "S1.default-arm-body",
    dflt == bytes.fromhex("5f8bc15e5dc2"),
    hx(dflt) + " POP EDI / MOV EAX,ECX / POP ESI / POP EBP / RET（ECX＝1 默认返回值）",
)

# 臂桩形（9B）：push [ebp+0x14] / mov ecx,edi / push [ebp+0x10] / push esi / call HANDLER
PROLOGUE = bytes.fromhex("ff7514") + bytes.fromhex("8bcf") + bytes.fromhex("ff7510") + bytes.fromhex("56")
op_map = {}
for i, e in enumerate(entries):
    op = 0x1D + i
    if e == default_arm:
        op_map[op] = None
        continue
    stub = rb(e, 14)
    okp = stub[:9] == PROLOGUE
    call = stub[9:10] == b"\xe8"
    tgt = rel32_target(e + 9, struct.unpack_from("<i", stub, 10)[0]) if call else 0
    op_map[op] = (e, tgt, okp and call)

emit("  ── op 索引全表（op: 臂桩 → handler）")
for op in range(0x1D, 0x4D):
    v = op_map[op]
    if v is None:
        emit(f"  op 0x{op:02x}: 默认臂 0x6f8722a8（返 1，无 handler）")
    else:
        arm, tgt, ok = v
        emit(f"  op 0x{op:02x}: 0x{arm:08x} → 0x{tgt:08x}{'' if ok else '  [FORM-MISMATCH]'}")
check("S1.all-stub-form", all(v is None or v[2] for v in op_map.values()), "48 槽桩形/默认臂全覆盖")

EXPECT = {
    0x1F: 0x6F872CC0,  # 开局请求 handler（EV2 事实⑦）
    0x20: 0x6F872DA0,  # 倒计时对 0x0A/0x0B 收包 handler（EV2 事实①）
    0x23: 0x6F8737F0,  # GAMELOADED_SELF（e0325 增补二 P3）
    0x26: 0x6F873D20,  # ACTION
    0x27: 0x6F873F70,  # ACK
    0x28: 0x6F873510,  # 聊天转发
    0x29: 0x6F872BE0,  # ping
    0x2E: 0x6F872D80,  # 空桩
    0x3A: 0x6F872D90,  # 空桩
    0x41: 0x6F872600,  # MAPCHECK
    0x42: 0x6F872820,  # MAPSIZE
    0x43: 0x6F872370,  # MAPPART
    0x44: 0x6F872530,  # MAPPARTOK
    0x45: 0x6F872A10,  # MAPPARTNOTOK
    0x46: 0x6F873790,
}
for op, want in sorted(EXPECT.items()):
    got = op_map[op][1] if op_map[op] else None
    check(f"S1.op-{op:02x}", got == want, f"0x{op:02x} → 0x{(got or 0):08x}（期望 0x{want:08x}）")
check(
    "S1.band-stub-pair",
    rb(0x6F872D80, 3) == bytes.fromhex("b80100") and rb(0x6F872D90, 3) == bytes.fromhex("b80100"),
    "0x2e/0x3a＝mov eax,1 空桩（e0325 事实⑧ join）",
)

# ---------------- S2 锚(b) [provider+0x2b4] 组件身份 ----------------
emit("")
emit("== S2 锚(b) [provider+0x2b4]＝Net::NetClient 薄对象（尾虚派发 vt 槽13）==")
d150 = rb(0x6F852150, 11)
check(
    "S2.dispatch-3ins",
    d150 == bytes.fromhex("8b89b4020000") + bytes.fromhex("8b01") + bytes.fromhex("ff6034"),
    hx(d150) + " mov ecx,[ecx+0x2b4] / mov eax,[ecx] / jmp [eax+0x34]（槽13）",
)
g80 = rb(0x6F840E80, 22)
check(
    "S2.getter-e-chain",
    g80[:5] == bytes.fromhex("b90e000000")
    and g80[5] == 0xE8
    and g80[10:14] == bytes.fromhex("85c07407")
    and g80[14:16] == bytes.fromhex("8bc8")
    and g80[16] == 0xE9,
    hx(g80[:17]) + " MOV ECX,0xe（provider 单例 0xe）/ CALL 单例 getter / TEST-JZ / MOV ECX,EAX / JMP",
)
c80 = g80[5:10]
check(
    "S2.getter-call-a",
    c80[0] == 0xE8 and rel32_target(0x6F840E85, struct.unpack_from("<i", c80, 1)[0]) == 0x6F04EFB0,
    hx(c80) + " CALL 0x6f04efb0（单例 getter，e0338 S6.1）",
)
j80 = rb(0x6F840E90, 5)
check(
    "S2.getter-tail-jmp",
    j80[:1] == b"\xe9" and rel32_target(0x6F840E90, struct.unpack_from("<i", j80, 1)[0]) == 0x6F852150,
    hx(j80) + " JMP 0x6f852150（尾虚派发）",
)
base_ctor = rb(0x6F858290, 16)
check(
    "S2.component-base-ctor",
    base_ctor == bytes.fromhex("c701d878a66f") + bytes.fromhex("8bc1") + bytes.fromhex("c7410400000000") + bytes.fromhex("c3"),
    hx(base_ctor) + " MOV [ECX],0x6fa678d8 / MOV EAX,ECX / MOV [ECX+4],0 / RET",
)
netcli_vt = 0x6FA678D8
col = col_of(netcli_vt)
check("S2.col-ptr", col == 0x6FACF61C, f"vtable-4 COL＝0x{col:08x}")
name = td_name(col)
check("S2.td-name", name == ".?AUNetClient@Net@@", name)
slots = [u32(netcli_vt + 4 * i) for i in range(18)]
tail = u32(netcli_vt + 4 * 18)
check(
    "S2.vtable-18-slots",
    all(0x6F000000 <= s < 0x6F900000 for s in slots) and tail == 0x4374654E,
    f"18 槽全 .text＋槽 18 起即 \"NetClient.cpp\" tag 串（{cstr(netcli_vt + 4 * 18, 16)}）",
)
check("S2.slot13", slots[13] == 0x6F864A50, f"vt+0x34 slot13＝0x{slots[13]:08x}（FUN_6f864a50）")
s13 = rb(0x6F864A50, 12)
check(
    "S2.slot13-body-head",
    s13 == bytes.fromhex("558bec51568b710485f67470")
    and u32(0x6F864A5F) == 0x6FBF1458
    and u32(0x6F864A6A) == 0x6FBF146C,
    hx(s13) + " 头＋MOV ECX,0x6fbf1458（会话表互斥）＋MOV ECX,[0x6fbf146c]（walk 链头）",
)
walk13 = rb(0x6F864A8F, 0x22)
check(
    "S2.slot13-walk-gates",
    walk13[:6] == bytes.fromhex("8b8130010000")
    and walk13[6:16] == bytes.fromhex("83f8047c2683f8067d21")
    and walk13[16:23] == bytes.fromhex("83b94402000000")
    and walk13[25:31] == bytes.fromhex("8b8948010000"),
    hx(walk13[:31]) + " [sess+0x130] state∈[4,6) ∧ [sess+0x244]!=0 → [sess+0x148]",
)
PROV_CTORS = (
    (0x6F845970, 0x9C, 0x6FA6752C, "NetProviderLOOP", 0x6F845A1E, 0x6F845A38),
    (0x6F84A360, 0xD8, 0x6FA676F8, "NetProviderLTCP", 0x6F84A449, 0x6F84A463),
)
for fn, size_imm, tag_va, tag, store, zero in PROV_CTORS:
    blob = rb(fn, 0x200)
    site = blob.find(
        bytes.fromhex("6a00") + bytes.fromhex("68") + struct.pack("<I", size_imm)
        + bytes.fromhex("68") + struct.pack("<I", tag_va) + bytes.fromhex("6a08")
    )
    alloc_ok = base_ok = False
    j = blob.find(b"\xe8")
    while j >= 0:
        tgt = rel32_target(fn + j, struct.unpack_from("<i", blob, j + 1)[0])
        if tgt == 0x6F120628 and site >= 0 and j > site:
            alloc_ok = True
        if tgt == 0x6F858290 and blob[j + 5:j + 11] == bytes.fromhex("8986b4020000"):
            base_ok = True
        j = blob.find(b"\xe8", j + 1)
    store_ok = blob.find(bytes.fromhex("8986b4020000")) == store - fn
    check(
        f"S2.ctor-{tag}",
        site >= 0 and alloc_ok and base_ok and store_ok,
        f"PUSH 0/0x{size_imm:x}/\"{cstr(tag_va, 24)}\"/8 → Ordinal_401 0x6f120628 → 基构 0x6f858290"
        f" → MOV [ESI+0x2b4],EAX @0x{store:08x}",
    )
    check(
        f"S2.ctor-teardown-{tag}",
        rb(zero, 10) == bytes.fromhex("c786b4020000") + bytes.fromhex("00000000"),
        f"0x{zero:08x} C7 86 B4 02 00 00 00 00 00 00（清 [esi+0x2b4]，组件槽有置有清）",
    )
check(
    "S2.ctor-file-tags",
    cstr(0x6FA6752C, 24) == "NetProviderLOOP.cpp" and cstr(0x6FA676F8, 24) == "NetProviderLTCP.cpp",
    "两 ctor 的 Ordinal_401 文件 tag 原文",
)
p80_head = rb(0x6F8400A0, 0x16)
check(
    "S2.singleton-magic",
    u32(0x6F8400A2) == 0x424E4554 and u32(0x6F8400AA) == 0x4C4F4F50 and u32(0x6F8400B2) == 0x5443504E,
    hx(p80_head) + " CMP ESI,'BNET'(0x424e4554)/'LOOP'(0x4c4f4f50)/'TCPN'(0x5443504e)"
    "（FUN_6f840080 单例 0xe 装配三支）",
)


def _e8_tgt(station):
    return rel32_target(station, struct.unpack_from("<i", rb(station + 1, 4), 0)[0])


check(
    "S2.singleton-registry-calls",
    [_e8_tgt(s) for s in (0x6F8400B8, 0x6F8400C6, 0x6F8400D4)] == [0x6F0572E0] * 3,
    "三支均先 CALL 0x6f0572e0（单例注册器）再按魔数分派 ctor",
)
check(
    "S2.singleton-magic-ctors",
    [_e8_tgt(s) for s in (0x6F8400BF, 0x6F8400CD, 0x6F8400DB)] == [0x6F84AB40, 0x6F845D60, 0x6F847440],
    "魔数分支 ctor：TCPN→0x6f84ab40 / LOOP→0x6f845d60 / BNET→0x6f847440",
)

# ---------------- S3 锚(c) NetPlayer slot4 ----------------
emit("")
emit("== S3 锚(c) NetPlayer（0xE0 rec）slot4＝vt+0x10 字节身份 ==")
ctor = rb(0x6F8582BE, 6)
check("S3.ctor-vt", ctor == bytes.fromhex("c7013078a66f"), hx(ctor) + " MOV [ECX],0x6fa67830（FUN_6f8582a0）")
np_vt = 0x6FA67830
np_col = col_of(np_vt)
check("S3.col-ptr", np_col == 0x6FACF3A8, f"vtable-4 COL＝0x{np_col:08x}（EV2 事实⑦同值）")
check("S3.td-name", td_name(np_col) == ".?AUNetPlayer@Net@@", td_name(np_col))
check("S3.slot0-dtor", u32(np_vt) == 0x6F859980, f"slot0＝0x{u32(np_vt):08x}（scalar deleting dtor）")
check("S3.slot4", u32(np_vt + 0x10) == 0x6F78A3C0, f"slot4（vt+0x10）＝0x{u32(np_vt + 0x10):08x}")
check("S3.slot19", u32(np_vt + 0x4C) == 0x6F859FB0, f"slot19（vt+0x4c）＝0x{u32(np_vt + 0x4C):08x}")
thunk = rb(0x6F859FB0, 5)
check(
    "S3.flush-thunk",
    thunk[:1] == b"\xe9" and rel32_target(0x6F859FB0, struct.unpack_from("<i", thunk, 1)[0]) == 0x6F78A400,
    hx(thunk) + " JMP 0x6f78a400",
)
call_site = rb(0x6F8755E5, 3)
check("S3.call-site", call_site == bytes.fromhex("ff504c"), hx(call_site) + " CALL [EAX+0x4c]（FUN_6f8755a0）")
w = rb(0x6F78A3C0, 0x50)
w_alloc = struct.unpack_from("<i", w, 0x23)[0]
check(
    "S3.wrapper-tag",
    w[:6] == bytes.fromhex("558bec8b4d10")
    and u32(0x6F78A3C7) == 0x7A
    and u32(0x6F78A3D9) == 0x6FA5D100
    and rel32_target(0x6F78A3E2, w_alloc) == 0x6F120628
    and w[0x2C:0x2E] == bytes.fromhex("7402")
    and w[0x2E:0x30] == bytes.fromhex("8931")
    and rb(0x6F78A3F0, 5) == bytes.fromhex("5e5dc21000"),
    hx(w[:0x35]) + " CDataRecycler 分配包装（line 0x7a／默认 tag 0x6fa5d100／*param_2=param_1／retn 0x10）",
)
check("S3.wrapper-default-tag", cstr(0x6FA5D100, 24) == "CDataRecycler.cpp", cstr(0x6FA5D100, 24))
check("S3.wrapper-no-e8-callers", read_e8_stations(0x6F78A3C0) == [], "E8 caller 零＝纯表槽（0x6fa67840/68/80/6fa67a24/aab0...）")
cnt = 0
data_lo, data_hi = img.va2off(0x6FA00000), img.va2off(0x6FC00000)
blob = img.data[data_lo:data_hi]
pat = struct.pack("<I", 0x6F859FB0)
i = blob.find(pat)
while i >= 0:
    cnt += 1
    i = blob.find(pat, i + 1)
check("S3.flush-slot-unique", cnt == 1, f".data 段内 0x6f859fb0 表项全段恰 {cnt} 处（＝0x6fa6787c）")
emit("  ── 表簇 COL 交错（vtable 区 0x6fa6781c..0x6fa6788c）")
CLUSTER = [0x6FA6781C, 0x6FA67824, 0x6FA6782C, 0x6FA67834, 0x6FA6784C, 0x6FA67854, 0x6FA6785C, 0x6FA67874, 0x6FA6788C]
CLUSTER_WANT = [
    ".?AV?$TInstanceId@UNetPlayer@Net@@@@",
    ".?AV?$TRefInstanceId@UNetPlayer@Net@@@@",
    ".?AUNetPlayer@Net@@",
    ".?AV?$TExtraInstanceRecycler@USyncEvent@Net@@@@",
    ".?AV?$TInstanceId@UGame@NetClient@Net@@@@",
    ".?AV?$TSingletonInstanceId@UGame@NetClient@Net@@$00@@",
    ".?AV?$TInstanceRecycler@UClientTurn@Net@@@@",
    ".?AV?$TInstanceRecycler@UClientTurnsSync@Net@@@@",
    ".?AUGame@NetClient@Net@@",
]
got_names = []
for slot_va in CLUSTER:
    c = u32(slot_va)
    nm = td_name(c)
    got_names.append(nm)
    emit(f"  表位 0x{slot_va:08x} → 0x{c:08x}  {nm}")
check(
    "S3.cluster-col-names",
    got_names == CLUSTER_WANT,
    "九表位 TD 名逐一对合（COL／vtable 交错簇）",
)
ct1 = rb(0x6F859536, 6)
check(
    "S3.cluster-ctor-3838",
    ct1 == bytes.fromhex("c7063878a66f"),
    hx(ct1) + " MOV [ESI],0x6fa67838（TExtraInstanceRecycler<SyncEvent> 表基）",
)
ct2 = rb(0x6F859656, 6)
check(
    "S3.cluster-ctor-7878",
    ct2 == bytes.fromhex("c7067878a66f"),
    hx(ct2) + " MOV [ESI],0x6fa67878（TInstanceRecycler<ClientTurnsSync> 表基）",
)

# ---------------- S4 锚(d) FUN_6f7c0920 ----------------
emit("")
emit("== S4 锚(d) FUN_6f7c0920＝CControlSet 集加挂（语义名定谳）==")
ord_args = rb(0x6F7C094A, 11)
ord_call = struct.unpack_from("<i", rb(0x6F7C0956, 4), 0)[0]
check(
    "S4.ordinal-args",
    ord_args == bytes.fromhex("6a006a1768e8d8a56f6a14")
    and rel32_target(0x6F7C0955, ord_call) == 0x6F120628,
    hx(ord_args) + " push 0 / push 0x17 / push \"CControlSet.cpp\" / push 0x14 → Ordinal_401 0x6f120628",
)
check("S4.tag-string", cstr(0x6FA5D8E8, 24) == "CControlSet.cpp", cstr(0x6FA5D8E8, 24))
check(
    "S4.node-fields",
    rb(0x6F7C096D, 6) == bytes.fromhex("c70600000000") and rb(0x6F7C0973, 7) == bytes.fromhex("c7460400000000"),
    "节点 [0]=0 / [1]=0（0x14B 双链域清零）",
)
check(
    "S4.label-field",
    rel32_target(0x6F7C0985, struct.unpack_from("<i", rb(0x6F7C0986, 4), 0)[0]) == 0x6F0BE360
    and rb(0x6F7C098A, 3) == bytes.fromhex("894608"),
    "CALL 0x6f0be360(ctrl,1) → MOV [ESI+8],EAX（节点 [2]＝可见门取值）",
)
check(
    "S4.visible-gate",
    rb(0x6F7C098D, 7) == bytes.fromhex("f687b000000003") and rb(0x6F7C0996, 5) == bytes.fromhex("b801000000"),
    hx(rb(0x6F7C098D, 7)) + " TEST byte [EDI+0xb0],0x3 → [ESI+0xc]=1（可见门≠0 时取 1）",
)
check(
    "S4.refcount",
    rb(0x6F7C09A3, 3) == bytes.fromhex("ff4704"),
    "INC dword [EDI+4]（控件引用计数++）",
)
check(
    "S4.list-insert",
    rb(0x6F7C09F0, 12) == bytes.fromhex("8b4104894204897104895304"),
    hx(rb(0x6F7C09F0, 12)) + " [EDX+4]=EAX / [ECX+4]=ESI / [EBX+4]=EDX（插 screen+4 双向控件集链头）",
)
rea_callers = [int(x, 16) for x in (raw_nr(RAW_CTRLSET, "procedure_callers", procedure="0x6f7c0920") or [])]
callers_920 = read_e8_stations(0x6F7C0920)
ent = sorted(rea_callers)
brackets = {e: 0 for e in ent}
unassigned = 0
for s in callers_920:
    k = bisect.bisect_right(ent, s) - 1
    if k < 0:
        unassigned += 1
    else:
        brackets[ent[k]] += 1
check(
    "S4.callers-join",
    len(ent) == 46
    and len(callers_920) == 174
    and unassigned == 0
    and all(v > 0 for v in brackets.values())
    and sum(brackets.values()) == 174,
    f"REA caller 函数 {len(ent)} ↔ 字节面 E8 站 {len(callers_920)}；括区全非空且无落空站"
    f"（注册助手族 0x6f2922d0/0x6f2c35xx..3940 ＋ 屏槽55 族 0x6f2b75xx..0x6f2bfcd0）",
)

# ---------------- S5 锚(e) FUN_6f28e9f0 slot67 per-control ----------------
emit("")
emit("== S5 锚(e) FUN_6f28e9f0 slot67 per-control（五槽67＋两组显隐对＋两门）==")
body = rb(0x6F28E9F0, 0xED)
sites = []
i = body.find(bytes.fromhex("ff900c010000"))
while i >= 0:
    sites.append(0x6F28E9F0 + i)
    i = body.find(bytes.fromhex("ff900c010000"), i + 1)
check("S5.slot67-five", len(sites) == 5, f"{[hex(x) for x in sites]}")
offs = [struct.unpack_from("<I", rb(va - 7, 4), 0)[0] for va in sites]
check(
    "S5.slot67-offsets",
    offs == [0x1A0, 0x1A4, 0x1A8, 0x1B4, 0x1C0]
    and all(rb(va - 3, 3) == bytes.fromhex("578b01") for va in sites),
    f"{[hex(o) for o in offs]}（前导 MOV ECX,[ESI+off] ＋ PUSH EDI ＋ MOV EAX,[ECX]；e0321 位语义 1/2/4/8/0x10）",
)
vis = []
i = body.find(bytes.fromhex("ff90d4000000"))
while i >= 0:
    vis.append(("d4", 0x6F28E9F0 + i))
    i = body.find(bytes.fromhex("ff90d4000000"), i + 1)
i = body.find(bytes.fromhex("ff90d0000000"))
while i >= 0:
    vis.append(("d0", 0x6F28E9F0 + i))
    i = body.find(bytes.fromhex("ff90d0000000"), i + 1)
check(
    "S5.vis-pairs-two",
    len(vis) == 4 and sum(1 for k, _ in vis if k == "d4") == 2 and sum(1 for k, _ in vis if k == "d0") == 2,
    f"{[(k, hex(v)) for k, v in vis]}（+0x1ac/+0x1bc 两组：EDI≠0 走 vt+0xd4 显／否则 vt+0xd0 隐）",
)
check(
    "S5.vis-pair-receivers",
    u32(0x6F28EA3C) == 0x1AC and u32(0x6F28EA8B) == 0x1BC,
    "两组显隐对分别挂 [esi+0x1ac] / [esi+0x1bc]（mov ecx,[esi+off] 立即数）",
)
refresh = read_e8_stations(0x6F292270)
in_body = [s for s in refresh if 0x6F28E9F0 <= s < 0x6F28EADF]
check(
    "S5.refresh-two-gates",
    in_body == [0x6F28EA70, 0x6F28EABF]
    and rb(0x6F28EA67, 7) == bytes.fromhex("83b93c02000000")
    and rb(0x6F28EAB6, 7) == bytes.fromhex("83b93c02000001"),
    f"体窗两站 {[hex(s) for s in in_body]}（[+0x23c]==0 / ==1 且 [+0xb0]&3==0 且 [+0x1c4]!=0）；"
    f"全 .text 共 {len(refresh)} 站 {[hex(s) for s in refresh]}",
)
mask = rb(0x6F28E9FE, 3)
check(
    "S5.mask-tests",
    mask == bytes.fromhex("f6c301") and rb(0x6F28EA12, 3) == bytes.fromhex("f6c302")
    and rb(0x6F28EA26, 3) == bytes.fromhex("f6c304") and rb(0x6F28EA75, 3) == bytes.fromhex("f6c308")
    and rb(0x6F28EAC4, 3) == bytes.fromhex("f6c310"),
    "TEST BL,1/2/4/8/0x10 五掩码门（0x1d＝Name|Team|Color|Handicap 缺 Race）",
)
slot67 = rb(0x6F0A95F0, 0x23)
check(
    "S5.slot67-base-branch",
    slot67 == bytes.fromhex("558bec837d0800740dc74508010000005de9ca4c0100c74508010000005de9dd5c0100"),
    hx(slot67) + " 双分支立即数恒 1（bit0 置/清，尾跳分至 FUN_6f0be2d0 / FUN_6f0bf2f0）",
)
check(
    "S5.slot67-tail-targets",
    rel32_target(0x6F0A9601, struct.unpack_from("<i", rb(0x6F0A9602, 4), 0)[0]) == 0x6F0BE2D0
    and rel32_target(0x6F0A960E, struct.unpack_from("<i", rb(0x6F0A960F, 4), 0)[0]) == 0x6F0BF2F0,
    "param≠0→FUN_6f0be2d0(1) 置位 / param=0→FUN_6f0bf2f0(1) 清位",
)

# ---------------- S6 锚(f) FUN_6f2dc570 vt+0x10c 站 ----------------
emit("")
emit("== S6 锚(f) e0338 S6「隐 AdvancedOptions 面板」勘正：→ StartGameButton 清焦点位 ==")
st = rb(0x6F2DC6B4, 33)
check(
    "S6.legal-branch-station",
    st == bytes.fromhex("8bb5e8fdffff")
    + bytes.fromhex("6a00")
    + bytes.fromhex("8b8e14020000")
    + bytes.fromhex("8b01")
    + bytes.fromhex("ff900c010000")
    + bytes.fromhex("8b8e68010000")
    + bytes.fromhex("e8eb0e0300")
    and rel32_target(0x6F2DC6D0, struct.unpack_from("<i", st, 0x1D)[0]) == 0x6F30D5C0,
    hx(st) + " MOV ESI,[EBP-0x218] / PUSH 0 / MOV ECX,[ESI+0x214] / MOV EAX,[ECX] / CALL [EAX+0x10c]"
    " / MOV ECX,[ESI+0x168] / CALL 0x6f30d5c0",
)
check(
    "S6.arm-tail",
    rb(0x6F2DC6D5, 8) == bytes.fromhex("8b8decfdffff6a00")
    and rb(0x6F2DC6E2, 8) == bytes.fromhex("8b8decfdffff6a00")
    and rel32_target(0x6F2DC6DD, struct.unpack_from("<i", rb(0x6F2DC6DE, 4), 0)[0]) == 0x6F286D40
    and rel32_target(0x6F2DC6EA, struct.unpack_from("<i", rb(0x6F2DC6EB, 4), 0)[0]) == 0x6F286D60,
    "PUSH 0 + CALL 0x6f286d40 / PUSH 0 + CALL 0x6f286d60（同一 [EBP-0x214] 受体，e0338 S6 原文两支保留）",
)
check("S6.slot214-name", cstr(0x6F983280, 24) == "StartGameButton", cstr(0x6F983280, 24) + "（＋0x214 绑定名串，EV2 事实⑨ 字节钉）")
check("S6.no-advancedoptions", "AdvancedOptions" not in st.decode("latin-1"), "站内零 AdvancedOptions 语义物证（旧读法物证缺失）")
illegal = [0x6F9830D8, 0x6F9830EC, 0x6F983100]
emit("  ── 非法阵容三支取串（弹窗臂，与本勘正不冲突）")
for s in illegal:
    emit(f"  串 0x{s:08x}: \"{cstr(s, 64)}\"")
check("S6.illegal-strings", all(cstr(s, 8) for s in illegal), "三支串非空")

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
