# -*- coding: utf-8 -*-
"""BATTLE-DOMTAIL3-EV 探针：R636① 兑现＝出站新面 3 枚 own-body 逐句（R637·零桥 capstone＋PE 直读·零新 REA job）。
面A 三体 extent 新钉（R636 SEQ 叙事值 join 参照零漂移）
面B census 三通道＋宿主归容（4 件＝既档 1＋新 3 extent 级）
面C 逐句 SEQ 机械解（域词不猜）
PIN 由 builder 自 Game.dll 机械读数注入（.local/domtail3-ev-r637/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_domtail3_ev.py [--write|--check]
"""
import hashlib
import json
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/" + "evidence/summaries/e0335-domtail3-ev.txt"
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


def host_out(site, back=0x3000):
    o0 = v2o(site)
    cands = []
    for d in range(4, back):
        p = o0 - d
        if any(data[p: p + 3] == q for q in PROLOGUES):
            cand = site - d
            try:
                ins, (st, en), note = walk(cand)
            except Exception:
                continue
            if note in ("maxb", "decode-fail"):
                continue
            if st <= site < en:
                cands.append(cand)
    return (min(cands), len(cands)) if cands else (None, 0)


P = json.loads(r'''{
 "dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
 "bodies": {
  "0x6f6de950": {
   "bytes": 114,
   "count": 50,
   "boundary": "ret+cc(12)",
   "sha": "71634dc42a409965c7fb200e87ed6e95b801fad85d788a521971786358f7cb2e",
   "head8": "558bec538bd9837b",
   "pre_cc": 14,
   "e8_n": 1,
   "e8_sites": [
    "0x6f6d0791"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f6d0740": {
     "head": "0x6f6d0740",
     "bytes": 234,
     "count": 75,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f6d0791"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f6d4e60": {
   "bytes": 156,
   "count": 64,
   "boundary": "ret+cc(4)",
   "sha": "c8c56a4bd5f69b0a795129de1a0bd3976e9a209bddabf6de1b950bd45ddbcfe8",
   "head8": "558bec53568bf157",
   "pre_cc": 4,
   "e8_n": 3,
   "e8_sites": [
    "0x6f6d07b1",
    "0x6f6dc9cf",
    "0x6f6dca3c"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f6d0740": {
     "head": "0x6f6d0740",
     "bytes": 234,
     "count": 75,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f6d07b1"
     ]
    },
    "0x6f6dc9c0": {
     "head": "0x6f6dc9c0",
     "bytes": 83,
     "count": 32,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f6dc9cf"
     ]
    },
    "0x6f6dca20": {
     "head": "0x6f6dca20",
     "bytes": 94,
     "count": 38,
     "boundary": "ret+cc(2)",
     "sites": [
      "0x6f6dca3c"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f6d0830": {
   "bytes": 359,
   "count": 94,
   "boundary": "ret+cc(9)",
   "sha": "5160c7608a135ac71ce13621d702d4a24de5f084a1b2054785167f49f35bc32c",
   "head8": "558bec6aff68fb0f",
   "pre_cc": 6,
   "e8_n": 2,
   "e8_sites": [
    "0x6f6d0810",
    "0x6f6d10e5"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f6d0740": {
     "head": "0x6f6d0740",
     "bytes": 234,
     "count": 75,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f6d0810"
     ]
    },
    "0x6f6d1010": {
     "head": "0x6f6d1010",
     "bytes": 242,
     "count": 76,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f6d10e5"
     ]
    }
   },
   "unresolved": []
  }
 },
 "seq": {
  "0x6f6de950": {
   "count": 50,
   "pairs": [
    [
     "0x6f6de968",
     "0x6f120694"
    ],
    [
     "0x6f6de991",
     "0x6f120682"
    ]
   ],
   "vcalls": [],
   "jn": 5,
   "tail": "ret 4"
  },
  "0x6f6d4e60": {
   "count": 64,
   "pairs": [
    [
     "0x6f6d4e6e",
     "0x6f6d3d30"
    ],
    [
     "0x6f6d4e7e",
     "0x6f6db920"
    ]
   ],
   "vcalls": [
    [
     "0x6f6d4ea0",
     "call dword ptr [edx + 4]"
    ]
   ],
   "jn": 7,
   "tail": "ret 0xc"
  },
  "0x6f6d0830": {
   "count": 94,
   "pairs": [
    [
     "0x6f6d08ad",
     "0x6f6cc5e0"
    ],
    [
     "0x6f6d08ca",
     "0x6f6de410"
    ],
    [
     "0x6f6d08ed",
     "0x6f6d02f0"
    ],
    [
     "0x6f6d0936",
     "0x6f7057e0"
    ],
    [
     "0x6f6d0949",
     "0x6f120634"
    ],
    [
     "0x6f6d0962",
     "0x6f1205ce"
    ],
    [
     "0x6f6d0974",
     "0x6f6d02f0"
    ],
    [
     "0x6f6d098c",
     "0x6f771125"
    ]
   ],
   "vcalls": [
    [
     "0x6f6d08c5",
     "call dword ptr [eax + 8]"
    ]
   ],
   "jn": 5,
   "tail": "ret 0x14"
  }
 },
 "new_callees": {
  "0x6f6cc5e0": {
   "bytes": 262,
   "count": 99,
   "boundary": "ret+cc(10)",
   "head8": "558bec83ec145657"
  },
  "0x6f6d3d30": {
   "bytes": 85,
   "count": 36,
   "boundary": "ret+cc(11)",
   "head8": "558bec5153568bf1"
  },
  "0x6f6db920": {
   "bytes": 137,
   "count": 53,
   "boundary": "ret+cc(7)",
   "head8": "558bec8bd1578b7a"
  }
 },
 "new_hosts": {
  "0x6f6d1010": {
   "bytes": 242,
   "count": 76,
   "boundary": "ret+cc(12)"
  },
  "0x6f6dc9c0": {
   "bytes": 83,
   "count": 32,
   "boundary": "ret+cc(12)"
  },
  "0x6f6dca20": {
   "bytes": 94,
   "count": 38,
   "boundary": "ret+cc(2)"
  }
 }
}''')

lines = []


def A(s):
    lines.append(s)


check("S0 目标哈希（PIN.dll_sha vs live）", dll_sha == P["dll_sha"])
check("S0 PE 头 image base", base == 0x6F000000)

A("== BATTLE-DOMTAIL3-EV 摘要（R636① 兑现＝出站新面 3 枚 own-body 逐句）==")
A(f"Game.dll sha256 {dll_sha}（动前实跑一致）＝零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 crates")
A("join 基准＝R636 TAIL740-EV SEQ 叙事值（156B/64·114B/50·359B/94·builder 机读转录）＋R636 既档 callee join（0x6f120694/0x6f120682/0x6f1205ce/0x6f120634/0x6f6d02f0 e0313/0x6f6de410 e0340/0x6f7057e0 e0300/0x6f771125）＋0x6f6d0740＝R636 主面既档（e0335）＝骨架引用即闭零重证")

A("")
A("== 面A 三体 extent 新钉（R636 叙事值 join） ==")
for key, bp in P["bodies"].items():
    live = body_pin(int(key, 16))
    ok = (live["bytes"], live["count"], live["boundary"], live["sha"], live["head8"], live["pre_cc"]) == \
         (bp["bytes"], bp["count"], bp["boundary"], bp["sha"], bp["head8"], bp["pre_cc"])
    check(f"S1 {key} extent {bp['bytes']}B/{bp['count']} {bp['boundary']} pre_cc {bp['pre_cc']} 新钉 join", ok)
    A(f"{key}＝{bp['bytes']}B/{bp['count']} {bp['boundary']} pre_cc {bp['pre_cc']} head8 {bp['head8']} sha {bp['sha'][:16]}…")

A("")
A("== 面B census 三通道＋宿主归容谱（最外覆盖语义） ==")
for key, bp in P["bodies"].items():
    live_e8 = e8_callers(int(key, 16))
    live_e9 = e9_callers(int(key, 16))
    live_j2 = jcc_sites(int(key, 16))
    live_dw = dword_sites(int(key, 16))
    check(f"S2 {key} E8 {bp['e8_n']} 站", len(live_e8) == bp["e8_n"] and [hex(s) for s in live_e8] == bp["e8_sites"])
    check(f"S2 {key} E9/jcc2/dw {bp['e9_n']}/{bp['jcc_n']}/{bp['dw_n']}", len(live_e9) == bp["e9_n"] and len(live_j2) == bp["jcc_n"] and len(live_dw) == bp["dw_n"])
    hok = True
    nst = 0
    for site_s in bp.get("unresolved", []):
        h, _n = host_out(int(site_s, 16), back=0x6000)
        if h is not None:
            hok = False
    for _hk, hs in bp["hosts"].items():
        for site_s in hs["sites"]:
            nst += 1
            h, _n = host_out(int(site_s, 16))
            if h is None:
                h, _n = host_out(int(site_s, 16), back=0x6000)
            if h is None or hex(h) != hs["head"]:
                hok = False
            else:
                lp = body_pin(h)
                if (lp["bytes"], lp["count"], lp["boundary"]) != (hs["bytes"], hs["count"], hs["boundary"]):
                    hok = False
    check(f"S3 {key} 宿主归容（最外覆盖×{nst} 站）", hok)

A("")
A("== 面C 逐句 SEQ 机械解（域词不猜·全站机读） ==")
for key, sp in P["seq"].items():
    head = int(key, 16)
    ins, (st, en), note = walk(head)
    pairs = [[hex(a), t.split()[1]] for a, s, t in ins if t.startswith("call 0x")]
    vcs = [[hex(a), t] for a, s, t in ins if t.startswith("call dword ptr")]
    jn = sum(1 for a, s, t in ins if t.split()[0] in
             ("jo", "jno", "jb", "jae", "je", "jne", "jbe", "ja", "js", "jns", "jp", "jnp", "jl", "jge", "jle", "jg", "jmp"))
    okc = len(ins) == sp["count"] and pairs == sp["pairs"] and vcs == sp["vcalls"] and jn == sp["jn"] and ins[-1][2] == sp["tail"]
    check(f"S4 {key} SEQ {sp['count']} 条·站对 {len(sp['pairs'])}·虚调 {len(sp['vcalls'])}·jcc {sp['jn']}·尾 '{sp['tail']}'", okc)

A("体① 0x6f6de950 114B/50 ret+cc(12)（pre_cc 14·head8 558bec538bd9837b）＝ebp 帧＋ebx=this＋**[ebx+0x24]==-1 门（站 0x6f6de956）→零返臂 xor eax/ret 4**＝push [ebp+8]→call 0x6f120694（既档·R636 join·站 0x6f6de968）→edi＝**and edi,[ebx+0x24]（mask 站 0x6f6de971）→lea edx,[ecx+ecx*2]（三 dword 步长站 0x6f6de974）→mov ecx,[ebx+0x1c]（表基站 0x6f6de977）→[ecx+edx*4+8] 计数读**＝循环 {cmp [esi],edi id 门（站 0x6f6de982）→push 0x7fffffff/push [ebp+8]/push [esi+0x14]→call 0x6f120682（既档·R636 join·站 0x6f6de991）→test/je 出→[eax+esi+4] 桶内链步进（站 0x6f6de9a8）}＝双出口 {eax=esi 返节点站 0x6f6de9ba/零返站 0x6f6de9b2}＋ret 4 双臂＝mask 桶表 id 查找器（E8 恰 1 站 0x6f6d0791∈0x6f6d0740＝R636 主面既档站）")
A("体② 0x6f6d4e60 156B/64 ret+cc(4)（pre_cc 4·head8 558bec53568bf157）＝ebp 帧＋esi=this＋**[esi+0x24]==-1 惰建门（站 0x6f6d4e68）→call 0x6f6d3d30（新·站 0x6f6d4e6e）**＋ebx=[ebp+8]＋and edi,ebx（mask 站 0x6f6d4e7a）→push edi→call 0x6f6db920（新·站 0x6f6d4e7e）→test/je＋[esi+0x1c] 表基（站 0x6f6d4e8c）→lea ecx,[edi+edi*2]（三 dword 步长）＋**push {[ebp+0x10]/[ebp+0xc]/&桶} 三参→call dword ptr [edx+4] vt slot1（站 0x6f6d4ea0·[esi] vt 基）**＝返 ebx 节点→双臂 {esi+4 加法臂 jmp 0x6f6d4eb3/零臂 lea [esi+8] 备用链头站 0x6f6d4eb0}＝**链摘除/重挂双写对偶 {mov edi,[edx]/[edx+4] 计数→not ecx 负数臂（站 0x6f6d4ec0）/sub eax 臂→[ecx]=edi/[ecx+4]=eax 双写→[edx]=0/[edx+4]=0 清槽站 0x6f6d4ed5/db}→[esi+8] 新链头（站 0x6f6d4ee2）→[edx]=ecx/[edx+4]=eax/[ecx+4]=ebx/[esi+8]=edx 四写挂接**＋ret 0xc（3 栈参）＝mask 桶表节点迁移器（E8 恰 3 站 {0x6f6d07b1∈0x6f6d0740 R636 主面/0x6f6dc9cf∈0x6f6dc9c0 83B/32 新宿主/0x6f6dca3c∈0x6f6dca20 94B/38 新宿主}·vt slot1 [edx+4]·域词不猜）")
A("体③ 0x6f6d0830 359B/94 ret+cc(9)（pre_cc 6·head8 558bec6aff68fb0f）＝SEH 帧 scope **0x6f930ffb**（新 scope 值·站 0x6f6d0835）＋cookie [0x6fb6a774] xor ebp（e0134/e0264 join）＋fs:[0] 链＋sub esp,0x428 大栈帧＋edi=this＋esi=[ebp+0x18]＋**[ebp-0x424] 五槽零写五站（0x6f6d087b-99）**＝push {&buf[ebp-0x424]/esi/[ebp+0xc]/[ebp+8]}→call 0x6f6cc5e0（新·站 0x6f6d08ad）→test/je 出＝**vt slot2 [eax+8]（站 0x6f6d08c5）→call 0x6f6de410（e0340 既档 join·站 0x6f6d08ca）→cmp eax,-1 门（站 0x6f6d08d1）双臂** {==-1 臂: push 0x400/lea [ebp-0x410]/lea [ebp-0x424]→call 0x6f6d02f0（e0313 既档 join·站 0x6f6d08ed）→byte [ebp-0x410] 门→**[ebp-0x434] 四槽零写四站→call 0x6f7057e0（e0300 既档 join·站 0x6f6d0936）→push [ebp+0x14]→shl esi,0xa（×1024 步长址算术站 0x6f6d093e）→add esi,[ebp-0x42c]→push esi/push ebx→call 0x6f120634（既档 join·站 0x6f6d0949）→[ebp-0x42c] test→push {0,-2,0x6fbb2c40}→call 0x1205ce（既档 断言形·站 0x6f6d0962）}｜{非-1 臂: push [ebp+0x14]/lea/push ebx→call 0x6f6d02f0 二站（0x6f6d0974）}＝SEH 拆帧＋cookie 校验 0x771125（站 0x6f6d098c＝R606 hotkey_clear.rs FN_GS_CHECK 单源 join）＋ret 0x14（5 栈参）＝SEH 大栈帧双路径 Storm 缓冲读出器（E8 恰 2 站 {0x6f6d0810∈0x6f6d0740 R636 主面站/0x6f6d10e5∈0x6f6d1010 242B/76 ret+cc(12) 新宿主}）")

A("")
A("== 面D 出站 callee＋宿主归容 ==")
nc = P["new_callees"]
nok = True
for a, e in nc.items():
    lp = body_pin(int(a, 16))
    if (lp["bytes"], lp["count"], lp["boundary"], lp["head8"]) != (e["bytes"], e["count"], e["boundary"], e["head8"]):
        nok = False
check(f"S5 本刀出站新登记 callee {len(nc)} 枚 extent 对拍", nok)
nh = P["new_hosts"]
hok = True
for a, e in nh.items():
    lp = body_pin(int(a, 16))
    if (lp["bytes"], lp["count"], lp["boundary"]) != (e["bytes"], e["count"], e["boundary"]):
        hok = False
check(f"S5 本刀 census 新宿主 {len(nh)} 件 extent 对拍", hok)
A(f"三体出站 callee 去重 11 枚＝既档 8 枚引用即闭（0x120694/0x120682/0x1205ce/0x120634 四件 R636 既档 join＋0x6f6d02f0 e0313＋0x6f6de410 e0340＋0x6f7057e0 e0300＋0x771125 GS check）＋**新登记面 3 枚 extent 级登记不展开逐句**（extent 由 builder 自 Game.dll 机械读数注入零手抄·PIN live 对拍）{{0x6f6cc5e0 262B/99 ret+cc(10)；0x6f6d3d30 85B/36 ret+cc(11)；0x6f6db920 137B/53 ret+cc(7)}}")
A(f"三体 census 宿主 unique 4 件＝既档 1 件（0x6f6d0740＝R636 主面 e0335 既档）＋**新宿主 3 件 extent 级登记不展开逐句**（extent 由 builder 机械注入·PIN live 对拍）{{0x6f6d1010 242B/76 ret+cc(12)；0x6f6dc9c0 83B/32 ret+cc(12)；0x6f6dca20 94B/38 ret+cc(2)}}〔未归容站 0 机读落 PIN〕")

A("")
A("== 语义归判（域词不发明·承既档 join） ==")
A("三体机械解汇总＝①0x6f6de950＝[0x24] mask＋[0x1c] 表基三 dword 步长桶表 id 查找器（0x6f120694 节点构造＋0x6f120682 比对既档 join·[eax+esi+4] 桶内链步进）②0x6f6d4e60＝同桶表节点迁移器（[esi+0x24]==-1 惰建门→0x6f3d30 新·vt slot1 三参·链摘除/重挂双写对偶 [edx]/[edx+4] 清槽 [esi+8] 新链头）③0x6f6d0830＝SEH 大栈帧双路径 Storm 缓冲读出器（scope 0x6f930ffb 新·0x428 帧·五槽零写·vt slot2→0x6f6de410 e0340 join·-1 门双臂 0x6f6d02f0 e0313 join·shl esi,0xa＝0x400 步长址算术·0x6f7057e0 e0300 join·0x6f120634 写·0x1205ce 断言·cookie join 0x771125·ret 0x14）＝三体同域（0x6f6d 带＝0x6f6d0740 尾跳体 callee 域）·域词全 UNPROVEN")
A("消费侧互证＝R636 注记（TAIL740-EV）主面 SEQ 三站 {0x6f6d0791/0x6f6d07b1/0x6f6d0810} 全落本面三体＝0x6f6d0740 尾跳体消费面就地展开")

A("")
A("== 沿留移交（R638 起·按需域窗） ==")
A("①census 新宿主 3 件 own-body 逐句（extent 本刀已钉）＝域窗另刀②出站新登记 3 callee own-body 逐句（extent 本刀已钉）＝域窗另刀③域词面（[0x24] mask/[0x1c] 表基桶表域/shl 0xa 步长/0x6fbb2c40 断言域/0x6fa53174 串域）＝域词窗沿留④R636②「0x6f120688/0x6f120694 extent 钉」承原样＝**R636 节沿留移交①「出站新面 3 枚 own-body 逐句」就此闭合（落档不落码）**")

A("")
A("== provenance ==")
A(f"探针 evidence/parsers/probe_e0335_domtail3_ev.py（builder gen_probe.py 自 Game.dll 机械读数注入·工作件 .local/domtail3-ev-r637/ 不入仓）＝{PASS}/{PASS + FAIL} SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"DOMTAIL3" not in _old:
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
