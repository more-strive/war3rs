# -*- coding: utf-8 -*-
"""BATTLE-VTDOM4-EV 探针：R643＝R642 节沿留移交①兑现＝0x6f3251f0 own-body 逐句展开（R643·零桥 capstone＋PE 直读·零新 REA job）。
面① own-body 全 SEQ 131 条 live==R632 PIN 逐位恒等＋五段叙事（序言三参寄存器装载/域查前置/命中臂/miss 回环/五 getter 回退链）
面② provenance 定谳＝{ebx=[ebp+0x10]·esi=[ebp+8]·edi=[ebp+0xc]} callee-save 装载站机读
面③ 0x6f68ea50＝CAbilityCustomData getter（E-0229 六 getter 表既档·extent 142B/48 本刀首钉）＋五 getter 回退链同序承（hudbd）
面④ 0x6f697ea0 迭代复位 setter（hudbd 承·写链 [[this+0xc]+0x21c]←arg·+0x21c 业务语义 UNPROVEN 负证）＋同模板双 thunk 站谱（0x6f696500 五站∈R633 census 20 站·0x6f690ac0 唯一站 R635 census）
PIN 由 builder 自 Game.dll 机械读数＋R632/R635/R633 PIN ast 提取注入（.local/vtdom-ev-r640/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_vtdom4_ev.py [--write|--check]
"""
import hashlib
import json
import os
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/" + "evidence/summaries/e0335-vtdom4-ev.txt"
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
            "ins": ins}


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
    return [hex(x) for x in hits]


P = json.loads(r'''{
 "dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
 "r632_51f0": {
  "bytes": 374,
  "insns": 131,
  "boundary": "ret+cc(10)",
  "sha": "f548f1746120bf3b5391eb1918bd0b7ed4db424ec75b6c248cade261ff69928b",
  "head8": "558bec81ec100100",
  "term": "ret 0xc"
 },
 "r632_51f0_seq": [
  [
   1865568752,
   1,
   "push ebp"
  ],
  [
   1865568753,
   2,
   "mov ebp, esp"
  ],
  [
   1865568755,
   6,
   "sub esp, 0x110"
  ],
  [
   1865568761,
   5,
   "mov eax, dword ptr [0x6fb6a774]"
  ],
  [
   1865568766,
   2,
   "xor eax, ebp"
  ],
  [
   1865568768,
   3,
   "mov dword ptr [ebp - 4], eax"
  ],
  [
   1865568771,
   1,
   "push ebx"
  ],
  [
   1865568772,
   3,
   "mov ebx, dword ptr [ebp + 0x10]"
  ],
  [
   1865568775,
   1,
   "push esi"
  ],
  [
   1865568776,
   3,
   "mov esi, dword ptr [ebp + 8]"
  ],
  [
   1865568779,
   1,
   "push edi"
  ],
  [
   1865568780,
   3,
   "mov edi, dword ptr [ebp + 0xc]"
  ],
  [
   1865568783,
   6,
   "mov dword ptr [ebp - 0x110], ecx"
  ],
  [
   1865568789,
   5,
   "call 0x6f323b90"
  ],
  [
   1865568794,
   6,
   "mov dword ptr [ebp - 0x10c], eax"
  ],
  [
   1865568800,
   2,
   "test eax, eax"
  ],
  [
   1865568802,
   2,
   "je 0x6f325252"
  ],
  [
   1865568804,
   1,
   "push edi"
  ],
  [
   1865568805,
   1,
   "push esi"
  ],
  [
   1865568806,
   2,
   "mov ecx, eax"
  ],
  [
   1865568808,
   5,
   "call 0x6f022250"
  ],
  [
   1865568813,
   2,
   "test eax, eax"
  ],
  [
   1865568815,
   2,
   "je 0x6f325252"
  ],
  [
   1865568817,
   6,
   "mov ecx, dword ptr [ebp - 0x10c]"
  ],
  [
   1865568823,
   1,
   "push ebx"
  ],
  [
   1865568824,
   1,
   "push edi"
  ],
  [
   1865568825,
   1,
   "push esi"
  ],
  [
   1865568826,
   5,
   "call 0x6f022160"
  ],
  [
   1865568831,
   1,
   "pop edi"
  ],
  [
   1865568832,
   1,
   "pop esi"
  ],
  [
   1865568833,
   1,
   "pop ebx"
  ],
  [
   1865568834,
   3,
   "mov ecx, dword ptr [ebp - 4]"
  ],
  [
   1865568837,
   2,
   "xor ecx, ebp"
  ],
  [
   1865568839,
   5,
   "call 0x6f771125"
  ],
  [
   1865568844,
   2,
   "mov esp, ebp"
  ],
  [
   1865568846,
   1,
   "pop ebp"
  ],
  [
   1865568847,
   3,
   "ret 0xc"
  ],
  [
   1865568850,
   5,
   "call 0x6f021fb0"
  ],
  [
   1865568855,
   1,
   "push edi"
  ],
  [
   1865568856,
   1,
   "push esi"
  ],
  [
   1865568857,
   2,
   "mov ecx, eax"
  ],
  [
   1865568859,
   6,
   "mov dword ptr [ebp - 0x10c], eax"
  ],
  [
   1865568865,
   5,
   "call 0x6f022250"
  ],
  [
   1865568870,
   2,
   "test eax, eax"
  ],
  [
   1865568872,
   2,
   "jne 0x6f325231"
  ],
  [
   1865568874,
   5,
   "call 0x6f68ea50"
  ],
  [
   1865568879,
   1,
   "push ebx"
  ],
  [
   1865568880,
   1,
   "push edi"
  ],
  [
   1865568881,
   1,
   "push esi"
  ],
  [
   1865568882,
   2,
   "mov ecx, eax"
  ],
  [
   1865568884,
   6,
   "mov dword ptr [ebp - 0x10c], eax"
  ],
  [
   1865568890,
   5,
   "call 0x6f696500"
  ],
  [
   1865568895,
   2,
   "test eax, eax"
  ],
  [
   1865568897,
   2,
   "je 0x6f3252b8"
  ],
  [
   1865568899,
   6,
   "mov ecx, dword ptr [ebp - 0x110]"
  ],
  [
   1865568905,
   3,
   "push dword ptr [ecx + 4]"
  ],
  [
   1865568908,
   6,
   "mov ecx, dword ptr [ebp - 0x10c]"
  ],
  [
   1865568914,
   5,
   "call 0x6f697ea0"
  ],
  [
   1865568919,
   6,
   "mov ecx, dword ptr [ebp - 0x10c]"
  ],
  [
   1865568925,
   1,
   "push ebx"
  ],
  [
   1865568926,
   1,
   "push edi"
  ],
  [
   1865568927,
   1,
   "push esi"
  ],
  [
   1865568928,
   5,
   "call 0x6f690ac0"
  ],
  [
   1865568933,
   1,
   "pop edi"
  ],
  [
   1865568934,
   1,
   "pop esi"
  ],
  [
   1865568935,
   1,
   "pop ebx"
  ],
  [
   1865568936,
   3,
   "mov ecx, dword ptr [ebp - 4]"
  ],
  [
   1865568939,
   2,
   "xor ecx, ebp"
  ],
  [
   1865568941,
   5,
   "call 0x6f771125"
  ],
  [
   1865568946,
   2,
   "mov esp, ebp"
  ],
  [
   1865568948,
   1,
   "pop ebp"
  ],
  [
   1865568949,
   3,
   "ret 0xc"
  ],
  [
   1865568952,
   5,
   "call 0x6f68eae0"
  ],
  [
   1865568957,
   1,
   "push ebx"
  ],
  [
   1865568958,
   1,
   "push edi"
  ],
  [
   1865568959,
   1,
   "push esi"
  ],
  [
   1865568960,
   2,
   "mov ecx, eax"
  ],
  [
   1865568962,
   6,
   "mov dword ptr [ebp - 0x10c], eax"
  ],
  [
   1865568968,
   5,
   "call 0x6f696500"
  ],
  [
   1865568973,
   2,
   "test eax, eax"
  ],
  [
   1865568975,
   2,
   "jne 0x6f325283"
  ],
  [
   1865568977,
   5,
   "call 0x6f68ec90"
  ],
  [
   1865568982,
   1,
   "push ebx"
  ],
  [
   1865568983,
   1,
   "push edi"
  ],
  [
   1865568984,
   1,
   "push esi"
  ],
  [
   1865568985,
   2,
   "mov ecx, eax"
  ],
  [
   1865568987,
   6,
   "mov dword ptr [ebp - 0x10c], eax"
  ],
  [
   1865568993,
   5,
   "call 0x6f696500"
  ],
  [
   1865568998,
   2,
   "test eax, eax"
  ],
  [
   1865569000,
   2,
   "jne 0x6f325283"
  ],
  [
   1865569002,
   5,
   "call 0x6f68ec00"
  ],
  [
   1865569007,
   1,
   "push ebx"
  ],
  [
   1865569008,
   1,
   "push edi"
  ],
  [
   1865569009,
   1,
   "push esi"
  ],
  [
   1865569010,
   2,
   "mov ecx, eax"
  ],
  [
   1865569012,
   6,
   "mov dword ptr [ebp - 0x10c], eax"
  ],
  [
   1865569018,
   5,
   "call 0x6f696500"
  ],
  [
   1865569023,
   2,
   "test eax, eax"
  ],
  [
   1865569025,
   2,
   "jne 0x6f325283"
  ],
  [
   1865569027,
   5,
   "call 0x6f68ed20"
  ],
  [
   1865569032,
   1,
   "push ebx"
  ],
  [
   1865569033,
   1,
   "push edi"
  ],
  [
   1865569034,
   1,
   "push esi"
  ],
  [
   1865569035,
   2,
   "mov ecx, eax"
  ],
  [
   1865569037,
   6,
   "mov dword ptr [ebp - 0x10c], eax"
  ],
  [
   1865569043,
   5,
   "call 0x6f696500"
  ],
  [
   1865569048,
   6,
   "mov ecx, dword ptr [ebp - 0x110]"
  ],
  [
   1865569054,
   2,
   "test eax, eax"
  ],
  [
   1865569056,
   6,
   "jne 0x6f325289"
  ],
  [
   1865569062,
   5,
   "push 0x104"
  ],
  [
   1865569067,
   6,
   "lea eax, [ebp - 0x108]"
  ],
  [
   1865569073,
   1,
   "push eax"
  ],
  [
   1865569074,
   1,
   "push esi"
  ],
  [
   1865569075,
   5,
   "call 0x6f321030"
  ],
  [
   1865569080,
   2,
   "test eax, eax"
  ],
  [
   1865569082,
   6,
   "lea edx, [ebp - 0x108]"
  ],
  [
   1865569088,
   6,
   "mov eax, dword ptr [ebp - 0x110]"
  ],
  [
   1865569094,
   1,
   "push ebx"
  ],
  [
   1865569095,
   3,
   "cmove edx, esi"
  ],
  [
   1865569098,
   1,
   "push edi"
  ],
  [
   1865569099,
   3,
   "mov ecx, dword ptr [eax + 4]"
  ],
  [
   1865569102,
   5,
   "call 0x6f18b190"
  ],
  [
   1865569107,
   3,
   "mov ecx, dword ptr [ebp - 4]"
  ],
  [
   1865569110,
   1,
   "pop edi"
  ],
  [
   1865569111,
   1,
   "pop esi"
  ],
  [
   1865569112,
   2,
   "xor ecx, ebp"
  ],
  [
   1865569114,
   1,
   "pop ebx"
  ],
  [
   1865569115,
   5,
   "call 0x6f771125"
  ],
  [
   1865569120,
   2,
   "mov esp, ebp"
  ],
  [
   1865569122,
   1,
   "pop ebp"
  ],
  [
   1865569123,
   3,
   "ret 0xc"
  ]
 ],
 "r635_ac0": {
  "bytes": 22,
  "insns": 10,
  "boundary": "jmp+cc(10)",
  "sha": "40f233c85a8b482ac20880b25e794545f87232ad25bb8c0b559cac72d70dbe57",
  "head8": "558bec8b490885c9",
  "term": "jmp 0x6f6d0740"
 },
 "r633_6500": {
  "bytes": 22,
  "insns": 10,
  "boundary": "jmp+cc(10)",
  "sha": "866b8f4e5b74910a8d5545424fccfbb1ff83e93e0d7cae9de48061a6fa969cb5",
  "head8": "558bec8b490885c9",
  "term": "jmp 0x6f6de490"
 },
 "r635_setter": {
  "bytes": 19,
  "insns": 7,
  "boundary": "ret+cc(12)",
  "sha": "6f27b86c8c82c63cfbbc9b5a316fd988ee362b6f91de77ffc537e593c926f365",
  "head8": "558bec8b490c8b45",
  "term": "ret 4"
 },
 "r633_6500_census_e8": [
  "0x6f324de8",
  "0x6f324e36",
  "0x6f324e4f",
  "0x6f324e68",
  "0x6f324e81",
  "0x6f324f88",
  "0x6f324fd6",
  "0x6f324fef",
  "0x6f325008",
  "0x6f325021",
  "0x6f32527a",
  "0x6f3252c8",
  "0x6f3252e1",
  "0x6f3252fa",
  "0x6f325313",
  "0x6f3253d5",
  "0x6f32541c",
  "0x6f325461",
  "0x6f32547c",
  "0x6f325497"
 ],
 "r635_setter_census_e8": [
  "0x6f324e00",
  "0x6f324fa0",
  "0x6f3250f4",
  "0x6f32511d",
  "0x6f325146",
  "0x6f32516b",
  "0x6f325190",
  "0x6f325292",
  "0x6f3253ed",
  "0x6f325434"
 ],
 "egl_extent": {
  "bytes": 142,
  "count": 48,
  "boundary": "ret+cc(2)",
  "sha": "1219bf7334d350c40250ba04407269f354e1ea60f47bc5baeba23cb28f6fbf27",
  "head8": "558bec6aff68a1cd",
  "pre_cc": 9
 },
 "egl_head": [
  [
   "0x6f68ea50",
   "push ebp"
  ],
  [
   "0x6f68ea51",
   "mov ebp, esp"
  ],
  [
   "0x6f68ea53",
   "push -1"
  ],
  [
   "0x6f68ea55",
   "push 0x6f92cda1"
  ],
  [
   "0x6f68ea5a",
   "mov eax, dword ptr fs:[0]"
  ],
  [
   "0x6f68ea60",
   "push eax"
  ],
  [
   "0x6f68ea61",
   "sub esp, 8"
  ],
  [
   "0x6f68ea64",
   "push esi"
  ]
 ],
 "egl_tail": [
  [
   "0x6f68ead1",
   "mov dword ptr fs:[0], ecx"
  ],
  [
   "0x6f68ead8",
   "pop ecx"
  ],
  [
   "0x6f68ead9",
   "pop esi"
  ],
  [
   "0x6f68eada",
   "mov esp, ebp"
  ],
  [
   "0x6f68eadc",
   "pop ebp"
  ],
  [
   "0x6f68eadd",
   "ret"
  ]
 ],
 "de490_extent": {
  "bytes": 23,
  "count": 9,
  "boundary": "ret+cc(9)",
  "sha": "73317d65ecde39f99718b8f7abead9c119cbd431a4024ba56721c4f41d32e4fb",
  "head8": "558bec6a00ff7510",
  "pre_cc": 9
 },
 "provenance": {
  "ebx": [
   "0x6f325241",
   "pop ebx"
  ],
  "edi": [
   "0x6f32523f",
   "pop edi"
  ],
  "esi": [
   "0x6f325240",
   "pop esi"
  ]
 },
 "doc_needles": [
  [
   "docs/evidence/e0229.md",
   "FUN_6f68ea50→+0x40→(**4**)+CAbilityCustomData"
  ],
  [
   "docs/evidence/e0229.md",
   "**AbilityDB 惰性 getter FUN_6f68ea50**"
  ],
  [
   "evidence/summaries/hudbd-backdrop-skin.txt",
   "五 CCustomData 域"
  ],
  [
   "evidence/summaries/hudbd-backdrop-skin.txt",
   "各配 FUN_6f697ea0 迭代复位"
  ],
  [
   "evidence/summaries/hudbd-backdrop-skin.txt",
   "FUN_6f321030(名,buf,0x104) 格式回落"
  ],
  [
   "evidence/summaries/hudbd-backdrop-skin.txt",
   "FUN_6f022250(域查) 命中→FUN_6f022450 取值"
  ],
  [
   "evidence/summaries/e0335-callee3-ev.txt",
   "0x6f690ac0＝E8 恰 1 站 0x6f3252a0"
  ],
  [
   "evidence/summaries/e0335-callee3-ev.txt",
   "mov [ecx+0x21c],eax 域写站（+0x21c 域）"
  ],
  [
   "evidence/summaries/e0335-callee5-ev.txt",
   "0x6f696500＝22B/10 jmp+cc(10)·E8 恰 20 站＝高频转发 thunk"
  ]
 ]
}''')

lines = []


def A(s):
    lines.append(s)


check("S0 目标哈希（PIN.dll_sha vs live）", dll_sha == P["dll_sha"])
check("S0 PE 头 image base", base == 0x6F000000)

A("== BATTLE-VTDOM4-EV 摘要（R643＝R642 节沿留移交①兑现＝0x6f3251f0 own-body 逐句展开）==")
A("Game.dll sha256 " + dll_sha + "（动前实跑一致）＝零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 crates")
A("join 基准＝R632 CALLEE4-EV PIN（0x6f3251f0 extent+seq 131 条机读提取零手抄）＋R635 CALLEE3-EV PIN（0x6f690ac0/0x6f697ea0 extent+census）＋R633 CALLEE5-EV PIN（0x6f696500 extent+census 20 站）＋E-0229 六 getter 全表/hudbd-backdrop-skin 查询链既档＝骨架引用即闭零重证·业务语义不猜")

A("")
A("== 面① own-body 全 SEQ 131 条 live join＋五段叙事 ==")
live = body_pin(0x6F3251F0)
ins51 = live["ins"]
lb = {f: live[f] for f in ("bytes", "count", "boundary", "sha", "head8", "pre_cc")}
pb = {}
for f in ("bytes", "insns", "boundary", "sha", "head8", "pre_cc"):
    if f in P["r632_51f0"]:
        pb["count" if f == "insns" else f] = P["r632_51f0"][f]
lb2 = {k: lb[k] for k in pb}
check("S1 0x6f3251f0 extent live==R632 PIN 零漂移", lb2 == pb)
seq_live = [[a, s, t] for a, s, t in ins51]
seq_pin = [[int(x[0]) if isinstance(x[0], str) else x[0], x[1], x[2]] for x in P["r632_51f0_seq"]]
check("S1 全 SEQ 131 条 live==R632 PIN 逐位恒等", seq_live == seq_pin)
A("全 SEQ 131 条 live==R632 PIN 逐位恒等（374B/131 ret+cc(10) sha f548f174…）＝五段叙事（全站机读·域词承档不猜）＝"
  "**段A 序言**（0x6f3251f0..0x6f32520f）＝cookie [0x6fb6a774] xor ebp（e0134/e0264 join）＋sub esp,0x110＋**callee-save 三参寄存器装载** {push ebx/mov ebx,[ebp+0x10] 站 0x6f325204＝arg3·push esi/mov esi,[ebp+8] 站 0x6f325208＝arg1·push edi/mov edi,[ebp+0xc] 站 0x6f32520c＝arg2}＋mov [ebp-0x110],ecx（this 缓存）＝"
  "**段B 域查前置**＝call 0x6f323b90（站 0x6f325215·R628 清单域簇同址域 0x6f323f00 邻带）→mov [ebp-0x10c],eax 缓存→test/je 0x6f325252（miss 臂）＝"
  "**段C 域查命中臂**（0x6f325224..0x6f32524f）＝push edi/push esi→mov ecx,eax→call 0x6f022250（域查·hudbd 查询链 FUN_6f325090 同族既档承）→test/je miss→mov ecx,[ebp-0x10c]→push ebx/edi/esi→call 0x6f022160（三参取值·站 0x6f32523a）→**pop edi/esi/ebx 回填三站（0x6f32523f-41）**→GS check 0x6f771125（crates FN_GS_CHECK 单源 join）→ret 0xc＝"
  "**段D miss 回环臂**（0x6f325252..0x6f325268）＝call 0x6f021fb0（站 0x6f325252）→push edi/push esi→mov ecx,eax→mov [ebp-0x10c],eax→call 0x6f022250 二查→**jne 0x6f325231 回环命中臂**＝"
  "**段E 五 getter 回退链**（0x6f32526a..0x6f325363·面③④）")

A("")
A("== 面② provenance 定谳＝三实参寄存器 callee-save 装载站机读 ==")
prov_ok = True
atlas = {hex(a): t for a, s, t in ins51}
for reg, want in (("ebx", ("0x6f325204", "mov ebx, dword ptr [ebp + 0x10]")),
                  ("esi", ("0x6f325208", "mov esi, dword ptr [ebp + 8]")),
                  ("edi", ("0x6f32520c", "mov edi, dword ptr [ebp + 0xc]"))):
    prov_ok = prov_ok and atlas.get(want[0]) == want[1]
check("S2 provenance 三装载站 live 对拍（ebx=[ebp+0x10]/esi=[ebp+8]/edi=[ebp+0xc]）", prov_ok)
A("provenance 定谳（live 机读）＝**ebx=[ebp+0x10]（arg3）@0x6f325204·esi=[ebp+8]（arg1）@0x6f325208·edi=[ebp+0xc]（arg2）@0x6f32520c**＝callee-save push+mov 直装形＝R642 VTDOM3 caller 实参谱 {arg1=ebx·arg2=edi·arg3=esi} 的源站就此解出＝thunk 链三栈参＝0x6f3251f0 自身三栈参的寄存器传递形（0x6f022160 取值站 0x6f32523a 后 pop edi/esi/ebx 回填三站 0x6f32523f-41 承 R642 站窗）＝上游（0x6f3251f0 入站 census E8 恰 2 站 {0x6f323f0d∈0x6f323f00·0x6f3264c1∈0x6f326450}＝R632 PIN 既钉）三栈参实源＝上游 own-body 域窗沿留")

A("")
A("== 面③ 0x6f68ea50＝CAbilityCustomData getter（E-0229 六 getter 表既档）＋五 getter 回退链同序承 ==")
egl = body_pin(0x6F68EA50)
le = {f: egl[f] for f in ("bytes", "count", "boundary", "sha", "head8", "pre_cc")}
check("S3 0x6f68ea50 extent live==PIN（142B/48 ret+cc(2) 本刀首钉）", le == {k: P["egl_extent"][k] for k in le})
egl_head = [[hex(a), t] for a, s, t in egl["ins"][:8]]
egl_tail = [[hex(a), t] for a, s, t in egl["ins"][-6:]]
check("S3 0x6f68ea50 head/tail 切片 live==PIN（SEH 帧＋fs:[0] 恢复尾）", egl_head == P["egl_head"] and egl_tail == P["egl_tail"])
A("0x6f68ea50 extent 142B/48 ret+cc(2) pre_cc 9 head8 558bec6aff68a1cd sha 1219bf73…＝SEH 帧（push -1/scope 0x6f92cda1）惰性 getter 形（E-0229「AbilityDB 惰性 getter FUN_6f68ea50：TLS（FUN_6f04efb0）会话 +0x40 槽空→Ordinal_401→FUN_6f6823a0 构造」既档承·extent 数值本刀首钉）＝**返值对象身份承档＝CAbilityCustomData（E-0229 六 getter→CCustom*Data 全表「FUN_6f68ea50→+0x40→(4)+CAbilityCustomData」直名承·'Units\AbilityData'@0x6fa4df60 单例）**＝"
  "**五 getter 回退链同序承档**（hudbd「五 CCustomData 域（FUN_6f68ea50/eae0/ec90/ec00/ed20，各配 FUN_6f697ea0 迭代复位+FUN_6f690840 查）」＝本体机读同序 {0x6f68ea50 AbilityDB(4) 站 0x6f32526a→0x6f68eae0 CBuff(5) 站 0x6f3252b8→0x6f68ec90 CUnit(0) 站 0x6f3252d1→0x6f68ec00 CItem(1) 站 0x6f3252ea→0x6f68ed20 CUpgrade(6) 站 0x6f325303}＝E-0229 六 getter 表槽位直名承）＝全败回落 **call 0x6f321030(esi,buf[ebp-0x108],0x104) 站 0x6f325333（hudbd「miss→FUN_6f321030(名,buf,0x104) 格式回落」既档承）**→call 0x6f18b190 尾查（站 0x6f32534e·ecx=[eax+4]·三参 ebx/edi/edx=buf|esi cmove 形）→GS check→ret 0xc")

A("")
A("== 面④ 0x6f697ea0 迭代复位 setter＋同模板双 thunk 站谱 ==")
st = body_pin(0x6F697EA0)
lst = {f: st[f] for f in ("bytes", "boundary", "sha", "head8")}
pst = {f: P["r635_setter"][f] for f in ("bytes", "boundary", "sha", "head8") if f in P["r635_setter"]}
lst2 = {k: lst[k] for k in pst}
check("S4 0x6f697ea0 extent live==R635 PIN 零漂移", lst2 == pst)
se8 = e8_callers(0x6F697EA0)
check("S4 setter census E8 恰 10 站 live==R635 PIN（0x6f325292∈列）", se8 == P["r635_setter_census_e8"] and "0x6f325292" in se8)
a65 = body_pin(0x6F696500)
p65 = {f: P["r633_6500"][f] for f in ("bytes", "boundary", "sha", "head8") if f in P["r633_6500"]}
a65b = {k: {f: a65[f] for f in p65}[k] for k in p65}
check("S4 0x6f696500 extent live==R633 PIN 零漂移", a65b == p65)
e865 = e8_callers(0x6F696500)
own65 = sorted(h for h in e865 if 0x6F3251F0 <= int(h, 16) < 0x6F3251F0 + 374)
check("S4 0x6f696500 census 20 站 live==R633 PIN·本体五站 0x6f32527a/c8/e1/fa/313 全∈", e865 == P["r633_6500_census_e8"] and own65 == sorted(["0x6f32527a", "0x6f3252c8", "0x6f3252e1", "0x6f3252fa", "0x6f325313"]))
ac0 = body_pin(0x6F690AC0)
pac0 = {f: P["r635_ac0"][f] for f in ("bytes", "boundary", "sha", "head8") if f in P["r635_ac0"]}
ac0b = {k: {f: ac0[f] for f in pac0}[k] for k in pac0}
check("S4 0x6f690ac0 extent live==R635 PIN 零漂移", ac0b == pac0)
e8ac0 = e8_callers(0x6F690AC0)
check("S4 0x6f690ac0 census E8 恰 1 {0x6f3252a0} live==R635 PIN", e8ac0 == ["0x6f3252a0"])
de = body_pin(0x6F6DE490)
pde = {"bytes": P["de490_extent"]["bytes"], "boundary": P["de490_extent"]["boundary"], "sha": P["de490_extent"]["sha"], "head8": P["de490_extent"]["head8"]}
ldb = {f: de[f] for f in ("bytes", "boundary", "sha", "head8")}
check("S4 尾跳靶 0x6f6de490 extent live==PIN（23B/9 既档承）", ldb == pde)
A("0x6f697ea0 迭代复位 setter＝R635 ③既钉逐句承（19B/7 ret+cc(12)：mov ecx,[this+0xc]（域 +0xc 句柄）→mov eax,[ebp+8]→**mov [ecx+0x21c],eax 域写站**→ret 4）＝**hudbd「各配 FUN_6f697ea0 迭代复位」域词承＝CCustomData 查询域五 getter 各配迭代复位**＝census E8 恰 10 站全落查询域带 {0x6f324e00/0x6f324fa0/0x6f3250f4/0x6f32511d/0x6f325146/0x6f32516b/0x6f325190/**0x6f325292 本体站**/0x6f3253ed/0x6f325434}＝本站写链机读＝setter(this=[ebp-0x10c]=getter 返值·arg=[[ebp-0x110] this 缓存+4])→**[[CAbilityCustomData+0xc]+0x21c]←[arg]**＝+0x21c 域业务语义 UNPROVEN 负证（CCustom*Data 对象 +0x21c 零在档·写链机读登记不猜）＝"
  "**同模板双 thunk 站谱＝0x6f696500 五站复用 {0x6f32527a AbilityDB 臂/0x6f3252c8 eae0 臂/0x6f3252e1 ec90 臂/0x6f3252fa ec00 臂/0x6f325313 ed20 臂}全∈R633 census 20 站＋0x6f690ac0 唯一站 0x6f3252a0（R635 census）**＝同模板 null 守卫转发对（R635 ①②既钉·尾跳靶 0x6f6de490 23B/9 既档 join＋0x6f6d0740 234B/75 R636 既钉）＝门败臂汇合谱机读（eae0/ec90/ec00 臂 jne 0x6f325283 回 setter 块·ed20 臂 jne 0x6f325289 直入 push [ecx+4] 站·ecx=[ebp-0x110] 预载站 0x6f325318）＝尾段 GS check 0x6f771125 双站（0x6f325247 命中臂/0x6f32535b 回落臂·crates FN_GS_CHECK 单源 join）")

A("")
A("== 承档引用 containment＋UNPROVEN 负证（运行期逐条机读） ==")
for rel, nd in P["doc_needles"]:
    d = open(ROOT + "/" + rel, "rb").read().decode("utf-8")
    check(f"S5 承档 {rel} ⊃ {nd[:44]}…", nd in d)
hits = []
for root in ("docs/evidence", "evidence/summaries"):
    for dp, _, fs in os.walk(ROOT + "/" + root):
        for fn in fs:
            p = os.path.join(dp, fn)
            try:
                dd = open(p, "rb").read()
            except OSError:
                continue
            for ln in dd.split(b"\n"):
                if b"0x21c" in ln and (b"CustomData" in ln or b"CAbilityCustomData" in ln):
                    hits.append(os.path.relpath(p, ROOT).replace("\\", "/"))
                    break
allowed = sorted(["docs/evidence/e0335.md", "evidence/summaries/e0335-vtdom4-ev.txt"])
check("S6 CCustom*Data×0x21c 同行零在档负证（本世系除外）", set(hits) <= set(allowed))
A("负证机读＝docs/evidence＋evidence/summaries 全树 CCustomData/CAbilityCustomData 与 0x21c 同行仅命中 " + str(sorted(hits)) + "（本世系）＝**+0x21c 域业务语义 UNPROVEN 如实登记（不造词）**＝写链机读承（[[getter 返值+0xc]+0x21c]←[this 缓存+4]）")

A("")
A("== 沿留移交（R644 起·按需域窗） ==")
A("①0x6f022160/0x6f022250/0x6f021fb0/0x6f323b90/0x6f18b190 域查族 own-body＝域窗沿留②0x6f3251f0 入站两宿主 0x6f323f00/0x6f326450 三栈参实源＝上游 own-body 域窗沿留③0x6fa53174 fmt 三槽位业务名与拼名产物业务语义＝UNPROVEN 承（另刀）④两体运行期入口通道他机承原样⑤R636②「0x6f120688/0x6f120694 extent 钉」承原样＝**R642 节沿留移交①「0x6f3251f0 own-body 逐句展开」就此闭合（全 SEQ 131 逐位恒等＋provenance/身份/迭代复位/双 thunk 四面机读定谳·落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_vtdom4_ev.py（builder .local/vtdom-ev-r640/ recon4→facts4→gen_probe4 自 Game.dll 机械读数＋R632/R635/R633 PIN ast 提取零手抄·不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"VTDOM4" not in _old:
            print(f"[REFUSE] {SUMMARY} 已存在且非本探针产出（摘要守卫）")
            sys.exit(2)
    with open(SUMMARY, "wb") as f:
        f.write(want.encode("utf-8"))
    print(f"[WRITE] {SUMMARY} 落盘 sha256 {want_sha}")
elif "--check" in sys.argv:
    got = open(SUMMARY, "rb").read()
    got_sha = hashlib.sha256(got).hexdigest()
    check("摘要哈希对拍（盘面 vs 现算）", got_sha == want_sha)

print(f"\nTOTAL: {PASS} PASS / {FAIL} FAIL")
probe_self = open(__file__, "rb").read()
print(f"probe sha256 {hashlib.sha256(probe_self).hexdigest()} {len(probe_self)}B")
if FAIL:
    sys.exit(1)
