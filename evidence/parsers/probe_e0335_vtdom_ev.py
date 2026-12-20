# -*- coding: utf-8 -*-
"""BATTLE-VTDOM-EV 探针：R639② 兑现＝VTNEG2 系两体（0x6f6dc9c0/0x6f6dca20）域词谱定谳＝域词窗世系接替窗（R640·零桥 capstone＋PE 直读·零新 REA job）。
面① 断言域 {0xad7/0xad8} 定谳＝Storm\H\stpl.h 源行锚对（调试断言宏）＝四站机读形 live 对拍＋R403 承档形恒等
面② 串域 0x6f9518fc 定谳＝Storm 源路径锚串 live 字节读
面③ 桶表域 [0x24]/[0x1c] 定谳＝TSHashTable 族布局位＝R637 两体 live 机读 join
面④ 互引面＝四 Storm thunk FF25 IAT 槽 live 对拍（序号承档 E-0053 事实⑧/E-0302 导入解析）
面⑤ 承档引用 containment（E-0213 增补三 R403/E-0147/E-0149/E-0156/E-0211/E-0246/E-0297 系/E-0302/E-0053/E-0300）
PIN 由 builder 自 Game.dll 机械读数＋R639/R637 PIN ast 提取注入（.local/vtdom-ev-r640/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_vtdom_ev.py [--write|--check]
"""
import hashlib
import json
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/" + "evidence/summaries/e0335-vtdom-ev.txt"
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


def call_sites(ins):
    return [[hex(a), t.split()[-1]] for a, s, t in ins if t.startswith("call ") and not t.startswith("call dword") and not t.startswith("call qword")]


def jcc_count(ins):
    return sum(1 for a, s, t in ins if t.split()[0].startswith("j") and t.split()[0] != "jmp")


P = json.loads(r'''{
 "dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
 "twin": {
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
 "r637": {
  "0x6f6de950": {
   "bytes": 114,
   "count": 50,
   "boundary": "ret+cc(12)",
   "sha": "71634dc42a409965c7fb200e87ed6e95b801fad85d788a521971786358f7cb2e",
   "head8": "558bec538bd9837b",
   "pre_cc": 14
  },
  "0x6f6d4e60": {
   "bytes": 156,
   "count": 64,
   "boundary": "ret+cc(4)",
   "sha": "c8c56a4bd5f69b0a795129de1a0bd3976e9a209bddabf6de1b950bd45ddbcfe8",
   "head8": "558bec53568bf157",
   "pre_cc": 4
  }
 },
 "sites": [
  {
   "body": "0x6f6dc9c0",
   "kind": "rel",
   "core": "6a0068d70a000068fc18956f",
   "arg1": "50",
   "va0": "0x6f6dc9e6",
   "call": "0x6f6dc9f3",
   "tgt": "0x6f1205ce"
  },
  {
   "body": "0x6f6dc9c0",
   "kind": "intern",
   "core": "68d80a000068fc18956f",
   "arg1": "56",
   "va0": "0x6f6dc9f8",
   "call": "0x6f6dca03",
   "tgt": "0x6f120688"
  },
  {
   "body": "0x6f6dca20",
   "kind": "rel",
   "core": "6a0068d70a000068fc18956f",
   "arg1": "50",
   "va0": "0x6f6dca50",
   "call": "0x6f6dca5d",
   "tgt": "0x6f1205ce"
  },
  {
   "body": "0x6f6dca20",
   "kind": "intern",
   "core": "68d80a000068fc18956f",
   "arg1": "53",
   "va0": "0x6f6dca62",
   "call": "0x6f6dca6d",
   "tgt": "0x6f120688"
  }
 ],
 "str": {
  "va": "0x6f9518fc",
  "hex": "443a5c4275696c645365727665725c335c776f726b2d6769745c7761726372616674332d7265706f7369746f72795c53746f726d5c485c7374706c2e68",
  "text": "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\Storm\\H\\stpl.h",
  "len": 61
 },
 "thunks": {
  "0x6f1205ce": {
   "hex": "ff25c8e5946f",
   "iat": "0x6f94e5c8"
  },
  "0x6f120688": {
   "hex": "ff25b8e6946f",
   "iat": "0x6f94e6b8"
  },
  "0x6f120694": {
   "hex": "ff25c0e6946f",
   "iat": "0x6f94e6c0"
  },
  "0x6f120682": {
   "hex": "ff25b4e6946f",
   "iat": "0x6f94e6b4"
  }
 },
 "bucket": {
  "0x6f6de950": {
   "ins24": [
    [
     "0x6f6de956",
     "cmp dword ptr [ebx + 0x24], -1"
    ],
    [
     "0x6f6de971",
     "and ecx, dword ptr [ebx + 0x24]"
    ],
    [
     "0x6f6de99c",
     "and eax, dword ptr [ebx + 0x24]"
    ]
   ],
   "ins1c": [
    [
     "0x6f6de977",
     "mov ecx, dword ptr [ebx + 0x1c]"
    ],
    [
     "0x6f6de9a2",
     "mov eax, dword ptr [ebx + 0x1c]"
    ]
   ],
   "lea3": [
    [
     "0x6f6de974",
     "lea edx, [ecx + ecx*2]"
    ]
   ],
   "calls": [
    [
     "0x6f6de968",
     "call 0x6f120694"
    ],
    [
     "0x6f6de991",
     "call 0x6f120682"
    ]
   ]
  },
  "0x6f6d4e60": {
   "ins24": [
    [
     "0x6f6d4e68",
     "cmp dword ptr [esi + 0x24], -1"
    ],
    [
     "0x6f6d4e7a",
     "and edi, dword ptr [esi + 0x24]"
    ],
    [
     "0x6f6d4e89",
     "and edi, dword ptr [esi + 0x24]"
    ]
   ],
   "ins1c": [
    [
     "0x6f6d4e8c",
     "mov eax, dword ptr [esi + 0x1c]"
    ]
   ],
   "lea3": [],
   "calls": [
    [
     "0x6f6d4e6e",
     "call 0x6f6d3d30"
    ],
    [
     "0x6f6d4e7e",
     "call 0x6f6db920"
    ],
    [
     "0x6f6d4ea0",
     "call dword ptr [edx + 4]"
    ]
   ]
  }
 },
 "doc_needles": [
  [
   "evidence/summaries/battle-tail2-ev-20261216.txt",
   "6a0068d70a000068fc18956f50e8"
  ],
  [
   "evidence/summaries/battle-tail2-ev-20261216.txt",
   "68d80a000068fc18956f8d85f8fe"
  ],
  [
   "evidence/summaries/battle-tail2-ev-20261216.txt",
   "D:\\\\BuildServer\\\\3\\\\work-git\\\\warcraft3-repository\\\\Storm\\\\H\\\\stpl.h"
  ],
  [
   "evidence/summaries/battle-tail2-ev-20261216.txt",
   "0xad7=stpl.h 行 2775·Storm 调试断言宏"
  ],
  [
   "docs/evidence/e0213.md",
   "push 0xad7/0xad8＋串 0x6f9518fc='D:\\BuildServer\\3\\work-git\\warcraft3-repository\\Storm\\H\\stpl.h'＝行 2775/2776·日志 thunk 0x6f1205ce/0x6f120688"
  ],
  [
   "docs/evidence/e0213.md",
   "Storm stpl.h 调试断言宏对"
  ],
  [
   "docs/evidence/e0302.md",
   "0x6f120688＝FF25 直槽 jmp [IAT 0x6f94e6b8]＝Storm.dll!Ordinal_507"
  ],
  [
   "docs/evidence/e0302.md",
   "0x6f120694＝FF25 直槽桩"
  ],
  [
   "docs/evidence/e0302.md",
   "＝**Storm.dll!Ordinal_590**"
  ],
  [
   "docs/evidence/e0302.md",
   "0x6f120682＝`jmp [0x6f94e6b4]`＝**Storm.dll!Ordinal_509**"
  ],
  [
   "docs/evidence/e0302.md",
   "IAT 0x6f94e5c8=#403"
  ],
  [
   "docs/evidence/e0053.md",
   "0x6f1205ce=Storm!#403 free"
  ],
  [
   "docs/evidence/e0053.md",
   "0x6f120688=#507 strdup"
  ],
  [
   "docs/evidence/e0211.md",
   "+0x1c=桶数组（0xc/项）/+0x24=掩码"
  ],
  [
   "docs/evidence/e0300.md",
   "（桶 stride 0xc）"
  ],
  [
   "docs/evidence/e0300.md",
   "stpl.h 0x6f9518fc 行 0xad7/0xad8"
  ],
  [
   "docs/evidence/e0246.md",
   "Storm!403(0x6f9518fc/0xad7)"
  ],
  [
   "docs/evidence/e0246.md",
   "Storm!507(0x6f9518fc/0xad8)"
  ],
  [
   "docs/evidence/e0149.md",
   "stpl.h:0xad7 释放对 0xad8 intern"
  ],
  [
   "docs/evidence/e0156.md",
   "名 intern（stpl.h:0xad7/0xad8 对）"
  ]
 ]
}''')

lines = []


def A(s):
    lines.append(s)


check("S0 目标哈希（PIN.dll_sha vs live）", dll_sha == P["dll_sha"])
check("S0 PE 头 image base", base == 0x6F000000)

A("== BATTLE-VTDOM-EV 摘要（R639② 兑现＝VTNEG2 系两体域词谱定谳＝域词窗世系接替窗）==")
A("Game.dll sha256 " + dll_sha + "（动前实跑一致）＝零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 crates")
A("join 基准＝R639 VTNEG2-EV PIN（bodies/seq 机读提取零手抄）＋R637 DOMTAIL3-EV PIN（0x6f6de950/0x6f6d4e60 extent）＋承档四族（E-0213 增补三 BATTLE-TAIL2-EV R403 断言串/断言对①②·E-0147/E-0149/E-0156/E-0246/E-0297 stpl.h:0xad7/0xad8 行锚·E-0211/E-0300 桶表布局·E-0302 导入解析四桩·E-0053 事实⑧）＝骨架引用即闭零重证·域词不猜")

A("")
A("== 面A R639 两体 extent/seq 复钉（零漂移基准） ==")
for key, bp in P["twin"].items():
    live = body_pin(int(key, 16))
    ok = (live["bytes"], live["count"], live["boundary"], live["sha"], live["head8"], live["pre_cc"]) == \
         (bp["bytes"], bp["count"], bp["boundary"], bp["sha"], bp["head8"], bp["pre_cc"])
    check(f"S1 {key} extent {bp['bytes']}B/{bp['count']} {bp['boundary']} pre_cc {bp['pre_cc']} join", ok)
    sq = P["seq"][key]
    lc = call_sites(live["ins"])
    lj = jcc_count(live["ins"])
    tail = live["ins"][-1][2]
    ok2 = lc == sq["pairs"] and lj == sq["jn"] and tail == sq["tail"] and live["count"] == sq["count"]
    check(f"S1 {key} seq 站谱 {len(sq['pairs'])} 对/jcc {sq['jn']}/尾 {sq['tail']} join", ok2)

A("")
A("== 面B R637 桶表两体 extent 复钉（桶表域载体零漂移） ==")
for key, bp in P["r637"].items():
    live = body_pin(int(key, 16))
    ok = (live["bytes"], live["count"], live["boundary"], live["sha"], live["head8"], live["pre_cc"]) == \
         (bp["bytes"], bp["count"], bp["boundary"], bp["sha"], bp["head8"], bp["pre_cc"])
    check(f"S2 {key} extent {bp['bytes']}B/{bp['count']} {bp['boundary']} join", ok)

A("")
A("== 面① 断言域 {0xad7/0xad8} 定谳＝Storm\\H\\stpl.h 源行锚对（调试断言宏） ==")
for st in P["sites"]:
    body = st["body"]
    head = int(body, 16)
    bp = P["twin"][body]
    bodybytes = rd(head, bp["bytes"])
    core = bytes.fromhex(st["core"])
    full = core + bytes.fromhex(st["arg1"])
    idxs = []
    pos = 0
    while True:
        i = bodybytes.find(full, pos)
        if i < 0:
            break
        idxs.append(i)
        pos = i + 1
    va0 = head + idxs[0] if len(idxs) == 1 else None
    okc = len(idxs) == 1 and hex(va0) == st["va0"]
    ins, _, _ = walk(va0, maxb=40) if va0 else ([], None, None)
    c = next((t for a, s, t in ins if t.startswith("call ")), None)
    okc = okc and c is not None and c.split()[-1] == st["tgt"] and hex(ins[[t for a, s, t in ins].index(c)][0]) == st["call"]
    tag = "rel(释放)" if st["kind"] == "rel" else "intern(复制)"
    check(f"S3 {body} {tag} 形 {st['core']}+arg1 {st['arg1']} 站 {st['call']}→{st['tgt']} live 对拍", okc)
A("0xad7＝stpl.h 行 2775（0xad7 十进制 2775）／0xad8＝行 2776＝**Storm stpl.h 调试断言宏对**（E-0213 增补三 BATTLE-TAIL2-EV R403「push 0xad7/0xad8＋串 0x6f9518fc＝'D:\\BuildServer\\3\\work-git\\warcraft3-repository\\Storm\\H\\stpl.h'＝行 2775/2776·日志 thunk 0x6f1205ce/0x6f120688」既档承＋E-0149「调用形 (名,源文件,行号) stpl.h:0xad7 释放对 0xad8 intern」＋E-0246「Storm!403(0x6f9518fc/0xad7) 释放→Storm!507(0x6f9518fc/0xad8) 复制新串」＋E-0297「stpl.h Storm 模板族 0xad7/0xad8 断言锚」）＝R639「断言域」读法精化＝**非崩溃断言码·系 Storm intern API 源行调试锚（承档词形「断言对/断言锚」同值承）**")
rr = [s for s in P["sites"] if s["kind"] == "rel"]
ii = [s for s in P["sites"] if s["kind"] == "intern"]
check("S3 两站 12B 释放核恒等＋arg1 恒等（6a00+68 d70a0000+68 fc18956f+50）", len(set(s["core"] for s in rr)) == 1 and len(set(s["arg1"] for s in rr)) == 1)
check("S3 两站 10B intern 核恒等（68 d80a0000+68 fc18956f）·arg1 载体位差机读 esi/ebx", len(set(s["core"] for s in ii)) == 1 and len(set(s["arg1"] for s in ii)) == 2)
A("四站机读形（live==PIN 逐站）＝body① rel 站 0x6f6dc9f3（va0 0x6f6dc9e6）＝body② rel 站 0x6f6dca5d（va0 0x6f6dca50）同 13B 形 6a0068d70a000068fc18956f50＝push 0/push 0xad7/push 0x6f9518fc/push eax→call 0x6f1205ce＝body① intern 站 0x6f6dca03（va0 0x6f6dc9f8）形 68d80a000068fc18956f56＝push 0xad8/push 0x6f9518fc/push esi→call 0x6f120688＝body② intern 站 0x6f6dca6d（va0 0x6f6dca62）形 68d80a000068fc18956f53＝push 0xad8/push 0x6f9518fc/push ebx→call 0x6f120688＝**与 E-0213 增补三 R403 摘要 S2 断言对①②形逐字节同谱**（R403 rel 形 85c07412+同 13B 核+e8·R403 intern 形同 10B 核+8d85f8fe lea 形＝核恒等·arg1 载体位差机读：本系 rel arg1=eax/intern arg1=esi|ebx·R403 intern arg1=lea [ebp-0x108] 本地缓冲）")

A("")
A("== 面② 串域 0x6f9518fc 定谳＝Storm 源路径锚串 ==")
raw = rd(0x6F9518FC, 256)
z = raw.find(b"\x00")
s = raw[:z]
check("S4 串 live==PIN（hex 全等）", s.hex() == P["str"]["hex"])
check("S4 串文本＝'D:\\BuildServer\\3\\work-git\\warcraft3-repository\\Storm\\H\\stpl.h'（61B＋NUL·E-0213 增补三 R403 断言串承）", s.decode("latin-1") == P["str"]["text"] and len(s) == 61)

A("")
A("== 面④ 互引面＝四 Storm thunk FF25 IAT 槽 live 对拍（序号承档 E-0053 事实⑧＋E-0302 导入解析） ==")
for t, e in P["thunks"].items():
    b = rd(int(t, 16), 6)
    imm = int.from_bytes(b[2:6], "little")
    check(f"S5 {t} FF25 jmp [IAT {e['iat']}] live 对拍", b[0:2] == b"\xff\x25" and b.hex() == e["hex"] and hex(imm) == e["iat"])
A("0x6f1205ce＝FF25 jmp [0x6f94e5c8]＝Storm.dll!#403（free/释放·E-0053 事实⑧＋E-0302 三桩复钉对拍承）／0x6f120688＝FF25 jmp [0x6f94e6b8]＝Storm.dll!#507（strdup 分配形·E-0053 事实⑧「0x6f120688=#507 strdup」＋E-0302 L1192 邻桩承）／0x6f120694＝FF25 jmp [0x6f94e6c0]＝Storm.dll!Ordinal_590（MPQ 名规整 normalize·E-0302 键哈希函数解名承）／0x6f120682＝FF25 jmp [0x6f94e6b4]＝Storm.dll!Ordinal_509（＝MSVCR120!_strnicmp 折叠大小写无关串比较·E-0302 承）＝四桩 FF25+IAT VA live 机读全中＝**两体 [edi+0x14] 名槽写回语义承档＝{旧名→#403(stpl.h,0xad7) 释放＋新名→#507(stpl.h,0xad8) 复制}＝E-0246 串句柄 setter intern swap 对同谱形**")

A("")
A("== 面③ 桶表域 [0x24]/[0x1c] 定谳＝TSHashTable 族宿主布局位 ==")
for key, e in P["bucket"].items():
    live = body_pin(int(key, 16))
    ins = live["ins"]
    ins24 = [[hex(a), t] for a, s, t in ins if "+ 0x24]" in t]
    ins1c = [[hex(a), t] for a, s, t in ins if "+ 0x1c]" in t]
    lea3 = [[hex(a), t] for a, s, t in ins if t.startswith("lea") and "ecx + ecx" in t]
    calls = [[hex(a), t] for a, s, t in ins if t.startswith("call ")]
    ok = ins24 == e["ins24"] and ins1c == e["ins1c"] and lea3 == e["lea3"] and calls == e["calls"]
    check(f"S6 {key} 0x24×{len(e['ins24'])}/0x1c×{len(e['ins1c'])}/lea 步长/call×{len(e['calls'])} 站谱 live join", ok)
A("+0x24＝掩码（−1＝惰建门）／+0x1c＝桶数组表基（桶 stride 0xc＝三 dword/项）＝E-0211「宿主 +0x1c=桶数组（0xc/项）/+0x24=掩码（-1 触发扩容）」＋E-0300「桶索引=hash&掩码→[桶表+idx*12+8] 链头（桶 stride 0xc）」既档承＝R637 两体 live 机读同形 join（0x6f6de950 finder＝cmp dword ptr [ebx+0x24],-1 站 0x6f6de956＋and ecx,[ebx+0x24] 站 0x6f6de971＋mov ecx,[ebx+0x1c] 站 0x6f6de977＋lea edx,[ecx+ecx*2] 站 0x6f6de974＝0x6f6d4e60 migrator＝cmp dword ptr [esi+0x24],-1 站 0x6f6d4e68＋and edi,[esi+0x24] 双站＋mov eax,[esi+0x1c] 站 0x6f6d4e8c）＝VTNEG2 系两体经 0x6f6d4e60（R637 体② mask 桶表节点迁移器）消费该布局＝域词谱第三项闭合")

A("")
A("== 面⑤ 勘正候选＝R636/R639「R622 body③ 同谱形」指针全库零定位 ==")
A("battle 台账 R622＝BIG4SEQ-EV 四体逐句（0x6f568130/0x6f5871d0/0x6f3e0540/0x6f408360）面二–面五行无该谱（0xad7/0xad8/0x6f9518fc 全行零命中）＋worldrender/menu/audio 台账无 R622 节＝**同谱形真身锚＝E-0213 增补三 BATTLE-TAIL2-EV R403 定谳②**（0x6f713b20 深层体·摘要 S2 断言对①②＋断言串＝本刀面①② 承档源）＝转写偏差候选登记（原文不回改·R636 转写偏差第七例同谱配方·勘正归后续窗核转）")

A("")
A("== 承档引用 containment（运行期逐条机读） ==")
for rel, nd in P["doc_needles"]:
    d = open(ROOT + "/" + rel, "rb").read().decode("utf-8")
    check(f"S7 承档 {rel} ⊃ {nd[:44]}…", nd in d)

A("")
A("== 沿留移交（R641 起·按需域窗） ==")
A("①R637③「shl 0xa 步长/0x6fbb2c40 断言域/0x6fa53174 串域」＝域词窗沿留承原样（本刀任务面＝R639② 三项·R637③ 独立余项不扩面）②R636②「0x6f120688/0x6f120694 extent 钉」承原样③两体运行期入口通道他机承原样＝**R639 节沿留移交②「域词面」就此闭合（0xad7/0xad8 断言域＋0x6f9518fc 串域＋桶表域 [0x24]/[0x1c] 三项全承档定谳·零 UNPROVEN 余项·落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_vtdom_ev.py（builder .local/vtdom-ev-r640/ recon→facts→gen_probe 自 Game.dll 机械读数＋R639/R637 PIN ast 提取零手抄·不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"VTDOM" not in _old:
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
