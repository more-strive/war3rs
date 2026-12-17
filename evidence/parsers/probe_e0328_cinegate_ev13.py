# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev13.py -- E-0328 R487 取证窗（DOTA-CINEGATE-EV13）：
R485 沿留④FUN_6f1a2400 孪生与 FUN_6f1a2300 语义分野（同算法双实例各绑容器族：
clamp/grain/primitive 三件套逐体机器读数＋caller 双站宿主）＋
⑤0x6f1205ce/0x6f120628 Storm 堆族 thunk 序谱销案对账（e0053 事实⑧既档 join＋FF25 字节机读）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev13.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev13.txt"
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


tva = traw = trsize = None
for nm, sva, vsize, raw, rsize in secs:
    if nm == ".text":
        tva, traw, trsize = sva, data[raw : raw + rsize], rsize
        break


def e8_callers(target):
    hits, k = [], 0
    while True:
        k = traw.find(b"\xe8", k)
        if k < 0 or k >= trsize - 5:
            break
        rel = struct.unpack_from("<i", traw, k + 1)[0]
        if tva + k + 5 + rel == target:
            hits.append(tva + k)
        k += 1
    return hits


# ── E1 FUN_6f1a2400 孪生分野（R485 沿留④闭合）──
insB, (loB, hiB) = extent_of(0x6F1A2400)
eq("E1 FUN_6f1a2400 extent（R485 复验）", (loB, hiB), (0x6F1A2400, 0x6F1A24F6))
eq("E1 insns/size", (len(insB), hiB - loB), (93, 246))
eq("E1 tail", insB[-1][2], "ret 8")
txtB = [f"{a:#x}: {t}" for a, sz, t in insB]
check("E1 B inline grow clamp ≤0x40", contains(txtB, "0x6f1a24b4: cmp esi, 0x40"))
check("E1 B grain call 6f182860（站 0x6f1a24bc）", contains(txtB, "0x6f1a24bc: call 0x6f182860"))
check("E1 B primitive call 6f184010（站 0x6f1a24db）", contains(txtB, "0x6f1a24db: call 0x6f184010"))
check("E1 B 尾写用量 mov [edi+4],esi", contains(txtB, "0x6f1a24e5: mov dword ptr [edi + 4], esi"))
insA, (loA, hiA) = extent_of(0x6F1A2300)
eq("E1 FUN_6f1a2300 extent（R481 复验）", (loA, hiA), (0x6F1A2300, 0x6F1A23F6))
txtA = [f"{a:#x}: {t}" for a, sz, t in insA]
check("E1 A inline grow clamp ≤2", contains(txtA, "0x6f1a23b4: cmp esi, 2"))
check("E1 A grain call 6f182820（站 0x6f1a23bc）", contains(txtA, "0x6f1a23bc: call 0x6f182820"))
check("E1 A primitive call 6f183f40（站 0x6f1a23db）", contains(txtA, "0x6f1a23db: call 0x6f183f40"))
check("E1 共同 callee call 6f150af0 双体同站", contains(txtA, "0x6f1a239a: call 0x6f150af0") and contains(txtB, "0x6f1a249a: call 0x6f150af0"))
eq("E1 B caller E8 恰 1 {0x6f185783}", [hex(h) for h in e8_callers(0x6F1A2400)], ["0x6f185783"])
eq("E1 A caller E8 恰 1 {0x6f1866d1}（R481 复验）", [hex(h) for h in e8_callers(0x6F1A2300)], ["0x6f1866d1"])
insH, (loH, hiH) = extent_of(0x6F1856F0)
eq("E1 B caller 宿主 FUN_6f1856f0 extent", (loH, hiH), (0x6F1856F0, 0x6F18580D))
eq("E1 宿主 insns/size", (len(insH), hiH - loH), (83, 285))
eq("E1 宿主 tail", insH[-1][2], "ret 8")
check("E1 站 0x6f185783 落域", contains([f"{a:#x}: {t}" for a, _, t in insH], "0x6f185783: call 0x6f1a2400"))

# ── E2 ⑤销案对账（e0053 事实⑧既档 join＋FF25 字节机读）──
b5ce = data[va2off(0x6F1205CE) : va2off(0x6F1205CE) + 6]
b628 = data[va2off(0x6F120628) : va2off(0x6F120628) + 6]
eq("E2 0x6f1205ce thunk 字节", b5ce.hex(" "), "ff 25 c8 e5 94 6f")
eq("E2 0x6f120628 thunk 字节", b628.hex(" "), "ff 25 78 e6 94 6f")
eq("E2 0x6f1205ce IAT 槽 VA", hex(struct.unpack_from("<I", b5ce, 2)[0]), "0x6f94e5c8")
eq("E2 0x6f120628 IAT 槽 VA", hex(struct.unpack_from("<I", b628, 2)[0]), "0x6f94e678")
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()
e0053 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0053.md"], capture_output=True).stdout.decode("utf-8")
check("E2 e0053 事实⑧既档 join（0x6f1205ce=Storm!#403 free）", "0x6f1205ce=Storm!#403 free" in e0053)
check("E2 e0053 事实⑧既档 join（0x6f120628=#401 alloc）", "0x6f120628=#401 alloc" in e0053)

# ── 摘要 ──
lines = [
    "E-0328 R487 DOTA-CINEGATE-EV13（R485 沿留④闭合＋⑤销案对账）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f1a2400＝FUN_6f1a2300 精确孪生分野定谳＝同极值 weight 扫描算法双实例各绑容器族：A（caller 0x6f1866d1∈FUN_6f186590）＝clamp 2＋grain FUN_6f182820＋primitive FUN_6f183f40；B（caller 0x6f185783∈FUN_6f1856f0 285B/83 ret 8）＝clamp 0x40＋grain FUN_6f182860＋primitive FUN_6f184010＝与 R483 primitive↔grain 族绑定对合＝inline grow 块（非包装体调用）＋尾写 [edi+4]；共同 callee FUN_6f150af0（新钉·candidate 记录取值族）",
    "E2 ⑤销案＝e0053 事实⑧既档 join（0x6f1205ce=Storm!#403 free·IAT 0x6f94e5c8／0x6f120628=#401 alloc·IAT 0x6f94e678·FF25 disp32=IAT 槽绝对 VA 机读复验）＝引用不重证",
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
