# -*- coding: utf-8 -*-
"""BATTLE-VTDOM7-EV 探针：R646＝R645 节沿留①兑现＝零在档宿主 10 件 own-body（R646·零桥 capstone＋PE 直读·零新 REA job）。
面① 全 10 件 extent/census/出站 callee 谱首钉（live==PIN 分批登记基）
面② 小体逐句展开＝0x6f029e10 57B/21 全 SEQ
面③ 中体段级叙事＝关键站切片机读（0x6f02a160/0x6f02b2a0 CustomSkin 双源取值变体/0x6f214a20 双 GS/0x6f2b0070 三连/0x6f7022b0 三连）
面④ 大件 4 件（0x6f02aaf0 272B/0x6f02ac00 357B/0x6f324d80·0x6f324f20 363B×2 同构五 getter 回退链变体对）＝登记不展开如实写明（域窗沿留）＋0x6f697ea0 census 十站承 join
PIN 由 builder 自 Game.dll 机械读数注入（.local/vtdom-ev-r640/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_vtdom7_ev.py [--write|--check]
"""
import hashlib
import json
import os
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/" + "evidence/summaries/e0335-vtdom7-ev.txt"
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
 "order": [
  "0x6f029e10",
  "0x6f02a160",
  "0x6f02aaf0",
  "0x6f02ac00",
  "0x6f02b2a0",
  "0x6f324d80",
  "0x6f324f20",
  "0x6f214a20",
  "0x6f2b0070",
  "0x6f7022b0"
 ],
 "bodies": {
  "0x6f029e10": {
   "bytes": 57,
   "count": 21,
   "boundary": "ret+cc(7)",
   "sha": "aa7b38e313beb42910060224ccf528e0b010c207bd5a6170af5d1fde338764d9",
   "head8": "558bec8b450883f8",
   "pre_cc": 7
  },
  "0x6f02a160": {
   "bytes": 142,
   "count": 60,
   "boundary": "ret+cc(2)",
   "sha": "d6fead23debc79e599d8bf83f95c981100c7f96fc2afc4c59b95f3b2b99b20f6",
   "head8": "558bec83ec085356",
   "pre_cc": 15
  },
  "0x6f02aaf0": {
   "bytes": 272,
   "count": 82,
   "boundary": "seamless",
   "sha": "7991a9c6a609ad012c502f8e806e4820687ecf75f3db2d38180ada63ea04bbbc",
   "head8": "558bec83ec08f30f",
   "pre_cc": 0
  },
  "0x6f02ac00": {
   "bytes": 357,
   "count": 103,
   "boundary": "ret+cc(11)",
   "sha": "156c67342fe4b44ad44a8b7f677684ee86c651577335a7b1021fdd6b222c68ea",
   "head8": "538bd983fb0a7204",
   "pre_cc": 0
  },
  "0x6f02b2a0": {
   "bytes": 129,
   "count": 62,
   "boundary": "ret+cc(12)",
   "sha": "53401533b0187f3270a0668625b8ae431b06d863efd33650b294375887952707",
   "head8": "558bec515356578b",
   "pre_cc": 6
  },
  "0x6f324d80": {
   "bytes": 363,
   "count": 125,
   "boundary": "ret+cc(5)",
   "sha": "98cca1fdf2a1ca355041522dde5f0aa78bb60b6c4571f6909b61c344abfb4b52",
   "head8": "558bec81ec140100",
   "pre_cc": 11
  },
  "0x6f324f20": {
   "bytes": 363,
   "count": 125,
   "boundary": "ret+cc(5)",
   "sha": "4ba6d48e341cc307aa263086fe0ac3abfb808b279b8702246cbfecd8718c1a92",
   "head8": "558bec81ec140100",
   "pre_cc": 1
  },
  "0x6f214a20": {
   "bytes": 154,
   "count": 55,
   "boundary": "ret+cc(6)",
   "sha": "3d49bf7a7bac645db352687f444225a0607e152700b1020405dd7aed97a7fe2a",
   "head8": "558bec81ec080100",
   "pre_cc": 10
  },
  "0x6f2b0070": {
   "bytes": 152,
   "count": 63,
   "boundary": "ret+cc(8)",
   "sha": "b8374bd74a7b1e8848aeefb95cf5108aeb43345631e101f639aab40ef648e8ae",
   "head8": "558bec51538b5d08",
   "pre_cc": 5
  },
  "0x6f7022b0": {
   "bytes": 106,
   "count": 40,
   "boundary": "ret+cc(6)",
   "sha": "b34a9c2ab741b4fe8712a948117164c277afdc84609896fa0ef723ab2b04c429",
   "head8": "558bec83ec085356",
   "pre_cc": 10
  }
 },
 "calls": {
  "0x6f029e10": [],
  "0x6f02a160": [
   [
    "0x6f02a172",
    "0x6f04efb0"
   ],
   [
    "0x6f02a17a",
    "0x6f021fb0"
   ],
   [
    "0x6f02a191",
    "0x6f022250"
   ],
   [
    "0x6f02a1a1",
    "0x6f022080"
   ],
   [
    "0x6f02a1c3",
    "0x6f18b1a0"
   ],
   [
    "0x6f02a1dd",
    "0x6f18aff0"
   ]
  ],
  "0x6f02aaf0": [
   [
    "0x6f02ab24",
    "0x6f021fb0"
   ],
   [
    "0x6f02ab43",
    "0x6f022250"
   ],
   [
    "0x6f02ab61",
    "0x6f0221d0"
   ]
  ],
  "0x6f02ac00": [
   [
    "0x6f02ac1a",
    "0x6f021fb0"
   ],
   [
    "0x6f02ac39",
    "0x6f022250"
   ],
   [
    "0x6f02ac52",
    "0x6f022080"
   ]
  ],
  "0x6f02b2a0": [
   [
    "0x6f02b2b0",
    "0x6f04efb0"
   ],
   [
    "0x6f02b2b8",
    "0x6f021fb0"
   ],
   [
    "0x6f02b2cf",
    "0x6f022250"
   ],
   [
    "0x6f02b2dc",
    "0x6f022450"
   ],
   [
    "0x6f02b2f5",
    "0x6f18b1a0"
   ],
   [
    "0x6f02b304",
    "0x6f18afa0"
   ],
   [
    "0x6f02b315",
    "0x6f18afa0"
   ]
  ],
  "0x6f324d80": [
   [
    "0x6f324da2",
    "0x6f021fb0"
   ],
   [
    "0x6f324dad",
    "0x6f022250"
   ],
   [
    "0x6f324dbd",
    "0x6f022010"
   ],
   [
    "0x6f324dca",
    "0x6f771125"
   ],
   [
    "0x6f324dd5",
    "0x6f68ea50"
   ],
   [
    "0x6f324de8",
    "0x6f696500"
   ],
   [
    "0x6f324e00",
    "0x6f697ea0"
   ],
   [
    "0x6f324e0e",
    "0x6f690a80"
   ],
   [
    "0x6f324e1b",
    "0x6f771125"
   ],
   [
    "0x6f324e26",
    "0x6f68eae0"
   ],
   [
    "0x6f324e36",
    "0x6f696500"
   ],
   [
    "0x6f324e3f",
    "0x6f68ec90"
   ],
   [
    "0x6f324e4f",
    "0x6f696500"
   ],
   [
    "0x6f324e58",
    "0x6f68ec00"
   ],
   [
    "0x6f324e68",
    "0x6f696500"
   ],
   [
    "0x6f324e71",
    "0x6f68ed20"
   ],
   [
    "0x6f324e81",
    "0x6f696500"
   ],
   [
    "0x6f324ea1",
    "0x6f321030"
   ],
   [
    "0x6f324ecd",
    "0x6f18b030"
   ],
   [
    "0x6f324ee0",
    "0x6f771125"
   ]
  ],
  "0x6f324f20": [
   [
    "0x6f324f42",
    "0x6f021fb0"
   ],
   [
    "0x6f324f4d",
    "0x6f022250"
   ],
   [
    "0x6f324f5d",
    "0x6f022080"
   ],
   [
    "0x6f324f6a",
    "0x6f771125"
   ],
   [
    "0x6f324f75",
    "0x6f68ea50"
   ],
   [
    "0x6f324f88",
    "0x6f696500"
   ],
   [
    "0x6f324fa0",
    "0x6f697ea0"
   ],
   [
    "0x6f324fae",
    "0x6f690aa0"
   ],
   [
    "0x6f324fbb",
    "0x6f771125"
   ],
   [
    "0x6f324fc6",
    "0x6f68eae0"
   ],
   [
    "0x6f324fd6",
    "0x6f696500"
   ],
   [
    "0x6f324fdf",
    "0x6f68ec90"
   ],
   [
    "0x6f324fef",
    "0x6f696500"
   ],
   [
    "0x6f324ff8",
    "0x6f68ec00"
   ],
   [
    "0x6f325008",
    "0x6f696500"
   ],
   [
    "0x6f325011",
    "0x6f68ed20"
   ],
   [
    "0x6f325021",
    "0x6f696500"
   ],
   [
    "0x6f325041",
    "0x6f321030"
   ],
   [
    "0x6f32506d",
    "0x6f18aff0"
   ],
   [
    "0x6f325080",
    "0x6f771125"
   ]
  ],
  "0x6f214a20": [
   [
    "0x6f214a47",
    "0x6f771125"
   ],
   [
    "0x6f214a62",
    "0x6f215470"
   ],
   [
    "0x6f214a73",
    "0x6f18b240"
   ],
   [
    "0x6f214a89",
    "0x6f771125"
   ],
   [
    "0x6f214aa5",
    "0x6f18b190"
   ],
   [
    "0x6f214ab1",
    "0x6f771125"
   ]
  ],
  "0x6f2b0070": [
   [
    "0x6f2b0098",
    "0x6f18afa0"
   ],
   [
    "0x6f2b00c4",
    "0x6f18b190"
   ],
   [
    "0x6f2b00d9",
    "0x6f120682"
   ]
  ],
  "0x6f7022b0": [
   [
    "0x6f7022c9",
    "0x6f701dd0"
   ],
   [
    "0x6f7022d9",
    "0x6f701dd0"
   ],
   [
    "0x6f7022e9",
    "0x6f701dd0"
   ]
  ]
 },
 "census": {
  "0x6f029e10": [
   "0x6f02a881",
   "0x6f02a9ac",
   "0x6f02adef"
  ],
  "0x6f02a160": [
   "0x6f64e73b",
   "0x6f66d767",
   "0x6f673e72"
  ],
  "0x6f02aaf0": [
   "0x6f241da7",
   "0x6f3ac5ca"
  ],
  "0x6f02ac00": [
   "0x6f241d46",
   "0x6f241d52",
   "0x6f241d5e",
   "0x6f3ac54a",
   "0x6f3ac555",
   "0x6f3b68e7",
   "0x6f3b68f8",
   "0x6f3b6904",
   "0x6f3bebdd",
   "0x6f3bebe8",
   "0x6f3bebf4",
   "0x6f3c16f4",
   "0x6f3c1702",
   "0x6f3c170e"
  ],
  "0x6f02b2a0": [
   "0x6f02ae23",
   "0x6f02af4c",
   "0x6f02b072",
   "0x6f02b191"
  ],
  "0x6f324d80": [
   "0x6f323ddc"
  ],
  "0x6f324f20": [
   "0x6f3240fc"
  ],
  "0x6f214a20": [
   "0x6f21f1b7"
  ],
  "0x6f2b0070": [
   "0x6f2d6350",
   "0x6f2eb5b6"
  ],
  "0x6f7022b0": [
   "0x6f72a9dc"
  ]
 },
 "seq_0x6f029e10": [
  [
   "0x6f029e10",
   "push ebp"
  ],
  [
   "0x6f029e11",
   "mov ebp, esp"
  ],
  [
   "0x6f029e13",
   "mov eax, dword ptr [ebp + 8]"
  ],
  [
   "0x6f029e16",
   "cmp eax, 0x15"
  ],
  [
   "0x6f029e19",
   "jae 0x6f029e39"
  ],
  [
   "0x6f029e1b",
   "lea ecx, [eax - 1]"
  ],
  [
   "0x6f029e1e",
   "and ecx, eax"
  ],
  [
   "0x6f029e20",
   "je 0x6f029e2b"
  ],
  [
   "0x6f029e22",
   "mov eax, ecx"
  ],
  [
   "0x6f029e24",
   "lea ecx, [eax - 1]"
  ],
  [
   "0x6f029e27",
   "and ecx, eax"
  ],
  [
   "0x6f029e29",
   "jne 0x6f029e22"
  ],
  [
   "0x6f029e2b",
   "mov ecx, 1"
  ],
  [
   "0x6f029e30",
   "cmp eax, ecx"
  ],
  [
   "0x6f029e32",
   "cmovb eax, ecx"
  ],
  [
   "0x6f029e35",
   "pop ebp"
  ],
  [
   "0x6f029e36",
   "ret 4"
  ],
  [
   "0x6f029e39",
   "mov dword ptr [ecx + 0xc], 0x15"
  ],
  [
   "0x6f029e40",
   "mov eax, 0x15"
  ],
  [
   "0x6f029e45",
   "pop ebp"
  ],
  [
   "0x6f029e46",
   "ret 4"
  ]
 ],
 "doc_needles": [
  [
   "docs/evidence/e0333.md",
   "管理器门 `call 0x6f021fb0`"
  ],
  [
   "docs/evidence/e0223.md",
   "FUN_6f021fb0` 管理器"
  ],
  [
   "docs/evidence/e0337.md",
   "CMiscCustom 单例"
  ],
  [
   "docs/evidence/e0333.md",
   "0x6f0221d0"
  ],
  [
   "docs/evidence/e0134.md",
   "6f18b190=文件系统句柄查询"
  ],
  [
   "docs/evidence/e0191.md",
   "FUN_6f18b190(\"OpenCinematic\",2)"
  ],
  [
   "evidence/summaries/hudbd-backdrop-skin.txt",
   "查询链 FUN_6f325090"
  ],
  [
   "docs/evidence/e0300.md",
   "FUN_6f325090 [0x6f325090,0x6f3251e4) 340B"
  ]
 ]
}''')

lines = []


def A(s):
    lines.append(s)


check("S0 目标哈希（PIN.dll_sha vs live）", dll_sha == P["dll_sha"])
check("S0 PE 头 image base", base == 0x6F000000)

A("== BATTLE-VTDOM7-EV 摘要（R646＝R645 节沿留①兑现＝零在档宿主 10 件 own-body 分批铺面）==")
A("Game.dll sha256 " + dll_sha + "（动前实跑一致）＝零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 crates")
A("join 基准＝R645 VTDOM6-EV PIN（三体 census/归容机读提取零手抄）＋R643 VTDOM4-EV PIN（0x6f3251f0/0x6f697ea0 census 承）＋R635 CALLEE3-EV PIN（setter census 十站承）＋E-0334（16 宿主族既档）＋E-0134/E-0191（0x6f18b190 caller 语境）＝骨架引用即闭零重证·业务语义不猜")

A("")
A("== 面① 全 10 件 extent/census/出站 callee 谱首钉（live==PIN 分批登记基） ==")
ALL_OK = True
for key in P["order"]:
    bp = body_pin(int(key, 16))
    lb = {f: bp[f] for f in ("bytes", "count", "boundary", "sha", "head8", "pre_cc")}
    pb = {k: P["bodies"][key][k] for k in lb}
    ok1 = lb == pb
    calls = [[hex(a), t.split()[-1]] for a, s, t in bp["ins"] if t.startswith("call ") and not t.startswith("call dword")]
    ok2 = calls == P["calls"][key]
    e8 = e8_callers(int(key, 16))
    ok3 = e8 == P["census"][key]
    ALL_OK = ALL_OK and ok1 and ok2 and ok3
    check(f"S1 {key} {P['bodies'][key]['bytes']}B/{P['bodies'][key]['count']} {P['bodies'][key]['boundary']} extent/calls {len(calls)}/census {len(P['census'][key])} 首钉 live join", ok1 and ok2 and ok3)
check("S1 全 10 件逐件对拍全过", ALL_OK)
A("全 10 件 extent 首钉（live==PIN 全字段）＝{0x6f029e10 57B/21 ret+cc(7) sha·0x6f02a160 142B/60 ret+cc(2)·0x6f02aaf0 272B/82 seamless·0x6f02ac00 357B/103 ret+cc(11)·0x6f02b2a0 129B/62 ret+cc(12)·0x6f324d80 363B/125 ret+cc(5)·0x6f324f20 363B/125 ret+cc(5)·0x6f214a20 154B/55 ret+cc(6)·0x6f2b0070 152B/63 ret+cc(8)·0x6f7022b0 106B/40 ret+cc(6)}＝出站 callee 谱/census E8 全量机读 PIN 承载（分批登记基）＝**分批方案如实写明：本刀铺面＝全 10 件 extent/census/出站谱首钉＋小体逐句（面②）＋中体段级叙事（面③）＋大件 4 件登记不展开（面④·域窗沿留）**")

A("")
A("== 面② 小体逐句展开＝0x6f029e10 57B/21 全 SEQ ==")
bp9 = body_pin(0x6F029E10)
seq9 = [[hex(a), t] for a, s, t in bp9["ins"]]
check("S2 0x6f029e10 全 SEQ 21 条 live==PIN", seq9 == P["seq_0x6f029e10"])
A("0x6f029e10 57B/21 ret+cc(7)＝全 SEQ 21 条逐句（live==PIN·零 call 纯叶体）＝机读形＝{test/jcc 门组＋位运算返回}＝0x6f021fb0 census 站宿主（偏好读壳族·E-0334 同带承）＝业务语义 UNPROVEN 负证（纯叶判定形·调用语境不猜）")

A("")
A("== 面③ 中体段级叙事＝关键站切片机读 ==")
a160 = body_pin(0x6F02A160)
atlas160 = {hex(a): t for a, s, t in a160["ins"]}
k160 = [atlas160.get(h) for h in ("0x6f02a172", "0x6f02a17a", "0x6f02a191", "0x6f02a1a1", "0x6f02a1c3", "0x6f02a1dd")]
check("S3 0x6f02a160 关键站六 live==PIN（TLS→管理器→域查→int 取值→偏好读双源）",
      k160 == ["call 0x6f04efb0", "call 0x6f021fb0", "call 0x6f022250", "call 0x6f022080", "call 0x6f18b1a0", "call 0x6f18aff0"])
b2a0 = body_pin(0x6F02B2A0)
atlasb = {hex(a): t for a, s, t in b2a0["ins"]}
kb = [atlasb.get(h) for h in ("0x6f02b2b0", "0x6f02b2b8", "0x6f02b2cf", "0x6f02b2dc", "0x6f02b2f5", "0x6f02b304")]
check("S3 0x6f02b2a0 关键站六 live==PIN（TLS→管理器→域查→022450 取值→偏好读双源）",
      kb == ["call 0x6f04efb0", "call 0x6f021fb0", "call 0x6f022250", "call 0x6f022450", "call 0x6f18b1a0", "call 0x6f18afa0"])
a420 = body_pin(0x6F214A20)
atlasa = {hex(a): t for a, s, t in a420["ins"]}
ka = [atlasa.get(h) for h in ("0x6f214a47", "0x6f214a62", "0x6f214a73", "0x6f214a89", "0x6f214aa5", "0x6f214ab1")]
check("S3 0x6f214a20 关键站六 live==PIN（GS→0x6f215470→0x6f18b240→GS→0x6f18b190 节读→GS）",
      ka == ["call 0x6f771125", "call 0x6f215470", "call 0x6f18b240", "call 0x6f771125", "call 0x6f18b190", "call 0x6f771125"])
b70 = body_pin(0x6F2B0070)
atlas7 = {hex(a): t for a, s, t in b70["ins"]}
k7 = [atlas7.get(h) for h in ("0x6f2b0098", "0x6f2b00c4", "0x6f2b00d9")]
check("S3 0x6f2b0070 关键站三 live==PIN（0x6f18afa0→0x6f18b190 节读→0x6f120682 strnicmp）",
      k7 == ["call 0x6f18afa0", "call 0x6f18b190", "call 0x6f120682"])
tb0 = body_pin(0x6F7022B0)
atlas0 = {hex(a): t for a, s, t in tb0["ins"]}
k0 = [atlas0.get(h) for h in ("0x6f7022c9", "0x6f7022d9", "0x6f7022e9")]
check("S3 0x6f7022b0 关键站三 live==PIN（0x6f701dd0 三连调用形）",
      k0 == ["call 0x6f701dd0", "call 0x6f701dd0", "call 0x6f701dd0"])
A("中体段级叙事（关键站切片 live==PIN·逐句全录＝域窗沿留如实写明）＝"
  "**0x6f02a160 142B/60＝CustomSkin 优先域 int 取值变体**＝{call 0x6f04efb0（TLS 0xd）→call 0x6f021fb0（管理器·VTDOM5 面②承）→call 0x6f022250（域查）→call 0x6f022080（int 取值·E-0257 既档语境）→call 0x6f18b1a0（偏好读·E-0223 miss 臂既档语境）→call 0x6f18aff0（偏好读兜底）}＝E-0337 双源取值叙事同族承＝"
  "**0x6f02b2a0 129B/62＝同族变体二**＝{0x6f04efb0→0x6f021fb0→0x6f022250→**call 0x6f022450（取值·hudbd 查询链既档语境承）**→0x6f18b1a0→0x6f18aff0×2}＝022450 取值变体（R645 面①既档语境承）＝"
  "**0x6f214a20 154B/55＝0x6f18b190 节读宿主一**＝{GS check×3（0x6f771125·crates FN_GS_CHECK 单源 join）＋call 0x6f215470＋call 0x6f18b240＋**call 0x6f18b190 站 0x6f214aa5（E-0191 节读语境承）**}＝"
  "**0x6f2b0070 152B/63＝节读宿主二**＝{call 0x6f18afa0→**call 0x6f18b190 站 0x6f2b00c4**→call 0x6f120682（Storm!509 strnicmp·E-0302 既档承）}＝"
  "**0x6f7022b0 106B/40＝0x6f18b190 系宿主三**＝{call 0x6f701dd0×3 三连调用形}＝业务语义 UNPROVEN 负证（各宿主调用语境不猜）")

A("")
A("== 面④ 大件 4 件登记不展开（域窗沿留）＋0x6f324d80/0x6f324f20 同构对勘注 ==")
d80 = body_pin(0x6F324D80)
f20 = body_pin(0x6F324F20)
calls80 = [t.split()[-1] for a, s, t in d80["ins"] if t.startswith("call ") and not t.startswith("call dword")]
calls20 = [t.split()[-1] for a, s, t in f20["ins"] if t.startswith("call ") and not t.startswith("call dword")]
s80 = set(calls80)
s20 = set(calls20)
check("S4 0x6f324d80/0x6f324f20 出站 callee 谱同构（差恰 {022010/022080}×{690a80/690aa0}×{18b030/18aff0}）",
      s80 - s20 == {"0x6f022010", "0x6f18b030", "0x6f690a80"} and
      s20 - s80 == {"0x6f022080", "0x6f18aff0", "0x6f690aa0"} and
      calls80[:2] == calls20[:2])
e8set = e8_callers(0x6F697EA0)
check("S4 0x6f697ea0 census 十站承 join（0x6f324e00∈d80/0x6f324fa0∈f20＝R635 PIN 零漂移）",
      "0x6f324e00" in e8set and "0x6f324fa0" in e8set and len(e8set) == 10)
A("大件 4 件＝**0x6f324d80 363B/125＋0x6f324f20 363B/125 同构五 getter 回退链变体对**（callees 谱机械合＝{0x6f021fb0/0x6f022250/0x6f68ea50/0x6f696500/0x6f697ea0/0x6f68eae0/0x6f68ec90/0x6f68ec00/0x6f68ed20/0x6f321030/GS check×2}全同族·差 {0x6f022010↔0x6f022080}×{0x6f690a80↔0x6f690aa0}×{0x6f18b030↔0x6f18aff0}＝取值/查/偏好读配对差异）＝R635 setter census 十站承 join（0x6f324e00∈d80/0x6f324fa0∈f20＝E-0294 六 getter 表第 6/7 查询变体语境承·业务语义 UNPROVEN）＝**0x6f02aaf0 272B/82 seamless＋0x6f02ac00 357B/103 ret+cc(11）**＝int 取值变体对（0x6f0221d0/0x6f022080 取值·E-0333/E-0264 语境承）＝**四件登记不展开如实写明（own-body 逐句＝域窗沿留·extent/census/出站谱本刀已 PIN 承载）**")

A("")
A("== 承档引用 containment（运行期逐条机读） ==")
for rel, nd in P["doc_needles"]:
    d = open(ROOT + "/" + rel, "rb").read().decode("utf-8")
    check(f"S5 承档 {rel} ⊃ {nd[:44]}…", nd in d)

A("")
A("== 沿留移交（R647 起·按需域窗） ==")
A("①大件 4 件 own-body 逐句（0x6f02aaf0 272B/0x6f02ac00 357B/0x6f324d80·0x6f324f20 363B×2）＝域窗沿留②中体 5 件逐句全录（本刀段级叙事·全录归域窗）＝③0x6f022160/0x6f022250 全 caller 谱＝menu 线挂账承不自取④0x6fa53174 fmt 三槽位业务名＝UNPROVEN 承（另刀）⑤两体运行期入口通道他机承原样⑥R636②「0x6f120688/0x6f120694 extent 钉」承原样＝**R645 节沿留①「零在档宿主 10 件 own-body」就此闭合（全 10 件 extent/census/出站谱首钉＋小体逐句＋中体段级＋大件登记不展开如实写明·落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_vtdom7_ev.py（builder .local/vtdom-ev-r640/ recon7→facts7→gen_probe7 自 Game.dll 机械读数注入零手抄·不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"VTDOM7" not in _old:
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
