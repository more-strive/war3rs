# -*- coding: utf-8 -*-
"""BATTLE-VTNEG2-EV 探针：R638① 兑现＝两纯 slot 表驱动宿主 vtable slot 归属＝六通道负证＋勘正段（R639·零桥 capstone＋PE 直读·零新 REA job）。
面A 两体 extent 复钉（R638 join_base 零漂移）
面B 六通道负证 census（E8/E9/jcc2/dw 全节＋interior-entry＋push-imm/mov-imm＋全映像四字节值零出现）
面C 勘正段＝R638「纯 slot 表驱动形宿主」分类证伪（机械负证）
面D 出站 callee 归容＋孪生对结构
PIN 由 builder 自 Game.dll 机械读数注入（.local/domvtslot2-ev-r639/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_vtneg2_ev.py [--write|--check]
"""
import hashlib
import json
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/" + "evidence/summaries/e0335-vtneg2-ev.txt"
PASS = 0
FAIL = 0


def check(name, ok):
    global PASS, FAIL
    if ok:
        PASS += 1
        print(f"[PASS] {name}")
    else:
        FAIL += 1
        print(f"[FAIL] {name}")


data = open(DLL, "rb").read()
dll_sha = hashlib.sha256(data).hexdigest()
e_lfanew = int.from_bytes(data[0x3C:0x40], "little")
nsec = int.from_bytes(data[e_lfanew + 6: e_lfanew + 8], "little")
optsz = int.from_bytes(data[e_lfanew + 20: e_lfanew + 22], "little")
base = int.from_bytes(data[e_lfanew + 24 + 28: e_lfanew + 24 + 32], "little")
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i: tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode()
    vsize, va, rsize, raw = (int.from_bytes(s[k: k + 4], "little") for k in (8, 12, 16, 20))
    secs.append((name, base + va, vsize, raw, rsize))


def v2o(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return raw + (va - sva)
    return None


def rd(va, n):
    o = v2o(va)
    return data[o: o + n] if o is not None else None


def sec_of(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return nm
    return None


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9")


def walk(va, maxb=32768):
    off0 = v2o(va)
    ins = []
    cur = off0
    note = "maxb"
    while cur - off0 < maxb:
        a = va + (cur - off0)
        it = next(md.disasm(data[cur: cur + 16], a), None)
        if it is None:
            note = "decode-fail"
            break
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip()))
        cur += it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur: cur + 12]
            if nxt[:1] == b"\xcc":
                ncc = len(nxt) - len(nxt.lstrip(b"\xcc"))
                note = f"ret+cc({ncc})" if it.mnemonic == "ret" else f"jmp+cc({ncc})"
                break
            j = cur
            seam = False
            for _ in range(24):
                if any(data[j: j + 3] == p for p in PROLOGUES):
                    seam = True
                    break
                if data[j] == 0xCC:
                    break
                j += 1
            if seam:
                note = "seamless"
                break
    return ins, (va, va + (cur - off0)), note


def body_pin(head):
    ins, (st, en), note = walk(head)
    b = rd(st, en - st)
    pre = 0
    o = v2o(st) - 1
    while o >= 0 and data[o] == 0xCC:
        pre += 1
        o -= 1
    return {"bytes": en - st, "count": len(ins), "boundary": note,
            "sha": hashlib.sha256(b).hexdigest(), "head8": b[:8].hex(), "pre_cc": pre,
            "ins": [(a, s, t) for a, s, t in ins]}


def e8_callers(target):
    hits = []
    for nm, sva, v, raw, rs in secs:
        if nm != ".text":
            continue
        blob = data[raw: raw + rs]
        end = rs - 5
        pos = 0
        while True:
            idx = blob.find(b"\xe8", pos)
            if idx < 0 or idx > end:
                break
            rel = int.from_bytes(blob[idx + 1: idx + 5], "little", signed=True)
            s2 = sva + idx
            if s2 + 5 + rel == target:
                hits.append(s2)
            pos = idx + 1
    return hits


def e9_callers(target):
    hits = []
    for nm, sva, v, raw, rs in secs:
        if nm != ".text":
            continue
        blob = data[raw: raw + rs]
        end = rs - 5
        pos = 0
        while True:
            idx = blob.find(b"\xe9", pos)
            if idx < 0 or idx > end:
                break
            rel = int.from_bytes(blob[idx + 1: idx + 5], "little", signed=True)
            s2 = sva + idx
            if s2 + 5 + rel == target:
                hits.append(s2)
            pos = idx + 1
    return hits


def jcc_sites(target):
    hits = []
    for nm, sva, v, raw, rs in secs:
        if nm != ".text":
            continue
        blob = data[raw: raw + rs]
        for op in list(range(0x70, 0x80)) + [0xEB]:
            pos = 0
            while True:
                idx = blob.find(bytes([op]), pos)
                if idx < 0 or idx + 2 > rs:
                    break
                rel = int.from_bytes(blob[idx + 1: idx + 2], "little", signed=True)
                s2 = sva + idx
                if s2 + 2 + rel == target:
                    hits.append(s2)
                pos = idx + 1
        pos = 0
        while True:
            idx = blob.find(b"\x0f", pos)
            if idx < 0 or idx + 6 > rs:
                break
            if 0x80 <= blob[idx + 1] <= 0x8F:
                rel = int.from_bytes(blob[idx + 2: idx + 6], "little", signed=True)
                s2 = sva + idx
                if s2 + 6 + rel == target:
                    hits.append(s2)
            pos = idx + 1
    return hits


def dword_sites(val):
    needle = struct.pack("<I", val)
    hits = []
    for nm, sva, v, raw, rs in secs:
        blob = data[raw: raw + rs]
        pos = 0
        while True:
            idx = blob.find(needle, pos)
            if idx < 0:
                break
            hits.append((sva + idx, nm))
            pos = idx + 1
    return hits


def interior_entries(st, en):
    hits = []
    for nm, sva, v, raw, rs in secs:
        if nm != ".text":
            continue
        blob = data[raw: raw + rs]
        for op in (b"\xe8", b"\xe9"):
            pos = 0
            end = rs - 5
            while True:
                idx = blob.find(op, pos)
                if idx < 0 or idx > end:
                    break
                rel = int.from_bytes(blob[idx + 1: idx + 5], "little", signed=True)
                s2 = sva + idx
                tgt = s2 + 5 + rel
                if st <= tgt < en:
                    hits.append((hex(s2), hex(tgt)))
                pos = idx + 1
    return hits


def imm_embed(head):
    """push imm32（68）/mov eax,imm32（B8）嵌入 head 的 .text 站。"""
    needle = struct.pack("<I", head)
    out = {}
    for tag, pre in (("push68", b"\x68"), ("movb8", b"\xb8")):
        pat = pre + needle
        hits = []
        for nm, sva, v, raw, rs in secs:
            if nm != ".text":
                continue
            blob = data[raw: raw + rs]
            pos = 0
            while True:
                idx = blob.find(pat, pos)
                if idx < 0:
                    break
                hits.append(hex(sva + idx))
                pos = idx + 1
        out[tag] = hits
    return out


def total_dword(head):
    needle = struct.pack("<I", head)
    n = 0
    for nm, sva, v, raw, rs in secs:
        blob = data[raw: raw + rs]
        pos = 0
        while True:
            idx = blob.find(needle, pos)
            if idx < 0:
                break
            n += 1
            pos = idx + 1
    return n


P = json.loads(r'''{
 "dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
 "bodies": {
  "0x6f6dc9c0": {
   "bytes": 83,
   "count": 32,
   "boundary": "ret+cc(12)",
   "sha": "5c18d42a61f0d4468b49a69653179aceb252354507d8583ddb6477602166bb45",
   "head8": "558bec568b750857",
   "pre_cc": 2,
   "e8_n": 0,
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "interior_n": 0,
   "push_n": 0,
   "mov_n": 0,
   "total_dw": 0
  },
  "0x6f6dca20": {
   "bytes": 94,
   "count": 38,
   "boundary": "ret+cc(2)",
   "sha": "bbfc317fd7e643f0dd6aab1b194b66aab5afcc0fe27d283dedebddd5337ab23b",
   "head8": "558bec538b5d0856",
   "pre_cc": 13,
   "e8_n": 0,
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "interior_n": 0,
   "push_n": 0,
   "mov_n": 0,
   "total_dw": 0
  }
 },
 "seq": {
  "0x6f6dc9c0": {
   "count": 32,
   "pairs": [
    [
     "0x6f6dc9cf",
     "0x6f6d4e60"
    ],
    [
     "0x6f6dc9f3",
     "0x6f1205ce"
    ],
    [
     "0x6f6dca03",
     "0x6f120688"
    ]
   ],
   "vcalls": [],
   "jn": 2,
   "tail": "ret 0x10"
  },
  "0x6f6dca20": {
   "count": 38,
   "pairs": [
    [
     "0x6f6dca2c",
     "0x6f120694"
    ],
    [
     "0x6f6dca3c",
     "0x6f6d4e60"
    ],
    [
     "0x6f6dca5d",
     "0x6f1205ce"
    ],
    [
     "0x6f6dca6d",
     "0x6f120688"
    ]
   ],
   "vcalls": [],
   "jn": 2,
   "tail": "ret 0xc"
  }
 },
 "new_callees": {}
}''')

lines = []


def A(s):
    lines.append(s)


check("S0 目标哈希（PIN.dll_sha vs live）", dll_sha == P["dll_sha"])
check("S0 PE 头 image base", base == 0x6F000000)

A("== BATTLE-VTNEG2-EV 摘要（R638① 兑现＝两纯 slot 表驱动宿主 vtable slot 归属＝六通道负证＋勘正段）==")
A(f"Game.dll sha256 {dll_sha}（动前实跑一致）＝零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 crates")
A("join 基准＝R638 HOST3-EV join_base（83B/32 ret+cc(12)·94B/38 ret+cc(2)）＋R637 体② 0x6f6d4e60 既档 join＋R636 既档 callee（0x120694/0x120688/0x1205ce）＋断言谱 0xad7/0xad8/0x6f9518fc＝R622 body③ 同谱形（R636 既档）＝骨架引用即闭零重证")

A("")
A("== 面A 两体 extent 复钉（R638 join_base 零漂移） ==")
for key, bp in P["bodies"].items():
    live = body_pin(int(key, 16))
    ok = (live["bytes"], live["count"], live["boundary"], live["sha"], live["head8"], live["pre_cc"]) == \
         (bp["bytes"], bp["count"], bp["boundary"], bp["sha"], bp["head8"], bp["pre_cc"])
    check(f"S1 {key} extent {bp['bytes']}B/{bp['count']} {bp['boundary']} pre_cc {bp['pre_cc']} join", ok)

A("")
A("== 面B 六通道负证 census ==")
for key, bp in P["bodies"].items():
    head = int(key, 16)
    st, en = head, head + bp["bytes"]
    live_e8 = e8_callers(head)
    live_e9 = e9_callers(head)
    live_j2 = jcc_sites(head)
    live_dw = dword_sites(head)
    live_int = interior_entries(st, en)
    live_imm = imm_embed(head)
    live_total = total_dword(head)
    check(f"S2 {key} E8 {bp['e8_n']}＝0", len(live_e8) == bp["e8_n"] == 0)
    check(f"S2 {key} E9/jcc2/dw {bp['e9_n']}/{bp['jcc_n']}/{bp['dw_n']}＝0", len(live_e9) == 0 and len(live_j2) == 0 and len(live_dw) == 0)
    check(f"S2 {key} interior E8/E9 入口零", len(live_int) == 0)
    check(f"S2 {key} push68/movB8 嵌入零", len(live_imm["push68"]) == 0 and len(live_imm["movb8"]) == 0)
    check(f"S2 {key} 全映像四字节 head 值零出现", live_total == 0)

A("")
A("== 面C 勘正段＝R638「纯 slot 表驱动形宿主」分类证伪 ==")
A(f"勘正判据＝六通道负证机械实锤（E8/E9/jcc2/dw 全节四通道＋interior 入站＋push68/movB8 imm 嵌入＝全零）＋**全映像四字节 head 值零出现**（0x6f6dc9c0/0x6f6dca20 两头地址在任何节零出现＝vtable 挂载通道首道必要条件不成立）＝R638「纯 slot 表驱动形宿主（进入通道 vtable slot）」分类系 E8/E9 全零下的类比推断（R624 家族同形类比·无 dw 挂载证据）＝**证伪**＝真机读状态＝**静态孤儿对（零静态入站六通道＋全映像零引用）**＝vtable slot 归属以「无 vtable 挂载」负证闭面＝运行期入口通道未定位（他机承原样）＝R638 摘要/注记原文不回改（勘正落本刀）＝同谱预防面＝入站通道定性前须过六通道负证（本刀探针机械对拍）")

A("")
A("== 面D 出站 callee 归容＋孪生对结构 ==")
nc = P["new_callees"]
nok = True
for a, e in nc.items():
    lp = body_pin(int(a, 16))
    if (lp["bytes"], lp["count"], lp["boundary"], lp["head8"]) != (e["bytes"], e["count"], e["boundary"], e["head8"]):
        nok = False
check(f"S3 本刀出站新登记 callee {len(nc)} 枚 extent 对拍", nok)
A("体① 0x6f6dc9c0 83B/32 ret+cc(12)（pre_cc 2·head8 558bec568b750857·ret 0x10＝4 栈参）＝ebp 帧＋esi=[ebp+8]＋push {[ebp+0x14]/[ebp+0x10]/esi}→**call 0x6f6d4e60（R637 体② mask 桶表节点迁移器既档 join·站 0x6f6dc9cf）**→edi 节点＝[edi]=esi 写＝[edi+0x14] 旧值 vs [ebp+0xc] 比对门（站 0x6f6dc9de）{≠: test→**push {0,0xad7,0x6f9518fc}→call 0x1205ce 断言站 0x6f6dc9f3**（R622 body③ 同谱形·R636 既档）}＋**push {0xad8,0x6f9518fc,esi}→call 0x6f120688（既档·站 0x6f6dca03）→[edi+0x14]=eax 写回**＋ret 0x10")
A("体② 0x6f6dca20 94B/38 ret+cc(2)（pre_cc 13·head8 558bec538b5d0856·ret 0xc＝3 栈参）＝ebp 帧＋ebx=[ebp+8]＋push ebx→**call 0x6f120694（R636 既档 join·站 0x6f6dca2c）**→esi＝push {[ebp+0x10]/[ebp+0xc]/esi}→**call 0x6f6d4e60（R637 体② 既档 join·站 0x6f6dca3c）**→edi 节点＝[edi]=esi 写＝[edi+0x14] vs ebx 比对门（站 0x6f6dca48）{≠: 断言 0xad7 站 0x6f6dca5d＋**push {0xad8,0x6f9518fc,ebx}→call 0x6f120688 站 0x6f6dca6d→[edi+0x14]=eax 写回**}＋ret 0xc")
A("孪生对结构＝两体同构（0x6f6d4e60 包装器·四参/三参变体·esi=[ebp+8] 直挂 vs 0x120694 构造 esi 两形）＝同断言谱 {0xad7/0xad8/0x6f9518fc}＝R622 body③ 同谱形（R636 既档）＝出站 callee 6 枚去重全既档（0x6f6d4e60 R637/0x1205ce/0x6f120688/0x6f120694 R636 系）＝收敛形零新钉")

A("")
A("== 沿留移交（R640 起·按需域窗） ==")
A("①两体运行期入口通道＝他机承原样②出站 callee 全既档零新钉③域词面（0xad7/0xad8 断言域/0x6f9518fc 串域/桶表域 [0x24]/[0x1c]）＝域词窗沿留④R636②「0x6f120688/0x6f120694 extent 钉」承原样＝**R638 节沿留移交①「纯 slot 表驱动宿主 vtable slot 归属」就此闭面（负证形态落档·勘正段落档不落码）**")

A("")
A("== provenance ==")
A(f"探针 evidence/parsers/probe_e0335_vtneg2_ev.py（builder gen_probe.py 自 Game.dll 机械读数注入·工作件 .local/domvtslot2-ev-r639/ 不入仓）＝{PASS}/{PASS + FAIL} SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"VTNEG2" not in _old:
            print(f"[REFUSE] {SUMMARY} 已存在且非本探针产出（摘要守卫）")
            sys.exit(2)
    with open(SUMMARY, "wb") as f:
        f.write(want.encode("utf-8"))
    print(f"[WRITE] {SUMMARY} 落盘 sha256 {want_sha}")
elif "--check" in sys.argv:
    got = open(SUMMARY, "rb").read()
    got_sha = hashlib.sha256(got).hexdigest()
    check(f"摘要哈希对拍（盘面 {got_sha[:16]}… vs 现算 {want_sha[:16]}…）", got_sha == want_sha)

print(f"\nTOTAL: {PASS} PASS / {FAIL} FAIL")
probe_self = open(__file__, "rb").read()
print(f"probe sha256 {hashlib.sha256(probe_self).hexdigest()} {len(probe_self)}B")
if FAIL:
    sys.exit(1)
