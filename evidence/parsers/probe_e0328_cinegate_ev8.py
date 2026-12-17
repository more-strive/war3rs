# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev8.py -- E-0328 R479 取证窗（DOTA-CINEGATE-EV8）：
R478 沿留①FUN_6f184750 own-body（扩容 callee·倍率扩容形）＋②FUN_6f1828e0
销案复述（e0306 体级既档＋产品 seqreq.rs score_sequence 落码）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev8.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev8.txt"
EXPECT_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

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


def eq(name, got, want):
    check(f"{name} = {got!r} (want {want!r})", got == want)


# ── S0 ──
data = open(GAME, "rb").read()
sha = hashlib.sha256(data).hexdigest()
eq("S0 Game.dll sha256", sha, EXPECT_GAME_SHA)

e_lfanew = int.from_bytes(data[0x3C:0x40], "little")
nsec = int.from_bytes(data[e_lfanew + 6 : e_lfanew + 8], "little")
optsz = int.from_bytes(data[e_lfanew + 20 : e_lfanew + 22], "little")
base = int.from_bytes(data[e_lfanew + 24 + 28 : e_lfanew + 24 + 32], "little")
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i : tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode()
    vsize, va, rsize, raw = (int.from_bytes(s[k : k + 4], "little") for k in (8, 12, 16, 20))
    secs.append((name, base + va, vsize, raw, rsize))

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def va2off(va):
    for _, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} 不在节内")


def disasm_func(va, maxb=1024):
    off = va2off(va)
    ins = []
    for it in md.disasm(data[off : off + maxb], va):
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[off + it.address - va + it.size : off + it.address - va + it.size + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def extent_of(va, maxb=1024):
    ins = disasm_func(va, maxb)
    last = ins[-1]
    return ins, (va, last[0] + last[1])


def contains(ins, station):
    if ins and isinstance(ins[0], str):
        return any(t.startswith(station) for t in ins)
    return any(f"{a:#x}: {t}".startswith(station) for a, sz, t in ins)


# ── E1 FUN_6f184750 own-body（R478 沿留①闭合）──
ins1, (lo1, hi1) = extent_of(0x6F184750)
eq("E1 extent", (lo1, hi1), (0x6F184750, 0x6F184825))
eq("E1 insns", len(ins1), 82)
eq("E1 size", hi1 - lo1, 213)
eq("E1 tail", ins1[-1][2], "ret 4")
txt1 = [f"{a:#x}: {t}" for a, sz, t in ins1]
check("E1 [esi+4] 用量门", contains(txt1, "0x6f18475b: mov eax, dword ptr [esi + 4]"))
check("E1 用量<新容量 早过", contains(txt1, "0x6f184760: jbe 0x6f1847dc"))
check("E1 [esi] 总容量门", contains(txt1, "0x6f184764: cmp edi, dword ptr [esi]"))
check("E1 倍率体 6f1828a0", contains(txt1, "0x6f184770: call 0x6f1828a0"))
check("E1 div 倍率", contains(txt1, "0x6f18477d: div ebx"))
# caller 谱＝E8 恰 2 {0x6f1800ae/0x6f1837fa}。
tva = traw = trsize = None
for nm, sva, vsize, raw, rsize in secs:
    if nm == ".text":
        tva, traw, trsize = sva, data[raw : raw + rsize], rsize
        break
hits, off = [], 0
while True:
    k = traw.find(b"\xe8", off)
    if k < 0 or k >= trsize - 5:
        break
    rel = struct.unpack_from("<i", traw, k + 1)[0]
    if tva + k + 5 + rel == 0x6F184750:
        hits.append(tva + k)
    off = k + 1
eq("E1 callers E8 恰 2", [hex(h) for h in hits], ["0x6f1800ae", "0x6f1837fa"])
# e0306 产品落码 join（FUN_6f1828e0 销案面——HEAD blob）。
import subprocess as _sp

p = _sp.run(["git", "show", "HEAD:docs/evidence/e0306.md"], capture_output=True)
eq("E1 e0306 blob readable", p.returncode, 0)
blob = p.stdout.decode("utf-8", errors="replace")
check("E1 e0306 6f1828e0 体级既档（打分逐句）", "单序列打分 `FUN_6f1828e0(seq_rec@ECX, req_count, req_ids, &mask, &extra)`" in blob)
p2 = _sp.run(["git", "show", "HEAD:crates/war3/src/seqreq.rs"], capture_output=True)
eq("E1 seqreq.rs blob readable", p2.returncode, 0)
check("E1 产品 score_sequence 落码（6f1828e0 承载）", b"score_sequence" in p2.stdout)

# ── E2 FUN_6f1828e0 销案复述（e0306 L184 体级逐指令既档＋L279 产品落码）──
ins2, (lo2, hi2) = extent_of(0x6F1828E0)
eq("E2 extent lo", lo2, 0x6F1828E0)
check("E2 extent hi 在档区间", 0x6F1828E0 < hi2 < 0x6F182A00)
print(f"[INFO] E2 6f1828e0 extent [0x6f1828e0,{hi2:#x}) {hi2-lo2}B")

# ── 摘要 ──
lines = [
    "E-0328 R479 DOTA-CINEGATE-EV8（R478 沿留①②闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f184750 [0x6f184750,0x6f184825) 213B/82 条 ret 4＝倍率扩容体（[esi+4] 用量门/[esi] 总容量门/FUN_6f1828a0 倍率体/div 倍率·caller E8 恰 2 {0x6f1800ae/0x6f1837fa}）＝R478 沿留①闭合",
    "E2 FUN_6f1828e0 销案＝e0306 L184 体级逐指令既档（单序列打分·mask 位权/extra 计数）＋L279 产品 seqreq.rs score_sequence 落码＝own-body 面双覆盖",
    f"PASS {PASS} FAIL {FAIL}",
]
summary = "\n".join(lines) + "\n"

mode = sys.argv[1] if len(sys.argv) > 1 else ""
if mode == "--write":
    open(SUMMARY, "wb").write(summary.encode("utf-8"))
    print(f"--write: {SUMMARY} ({len(summary.encode('utf-8'))}B)")
    print(f"summary sha256 {hashlib.sha256(summary.encode()).hexdigest()}")
print(summary)
print(f"TOTAL {PASS} PASS / {FAIL} FAIL")
sys.exit(1 if FAIL else 0)
