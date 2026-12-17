# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev7.py -- E-0328 R478 取证窗（DOTA-CINEGATE-EV7）：
R476 沿留①闭合＝FUN_6f1837e0 desc 体 own-body（层描述符追加/扩容体）＋
FUN_6f182ce0 extent 补钉（id 聚合选择体·五栈参）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev7.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev7.txt"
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


# ── E1 FUN_6f1837e0 desc 体 own-body（R476 沿留①闭合·e0238「未逐体」登记闭合）──
ins1, (lo1, hi1) = extent_of(0x6F1837E0)
eq("E1 extent", (lo1, hi1), (0x6F1837E0, 0x6F183882))
eq("E1 insns", len(ins1), 63)
eq("E1 size", hi1 - lo1, 162)
eq("E1 tail", ins1[-1][2], "ret ")
txt1 = [f"{a:#x}: {t}" for a, sz, t in ins1]
check("E1 层计数读", contains(txt1, "0x6f1837e3: mov al, byte ptr [esi]"))
check("E1 0xff 早退", contains(txt1, "0x6f1837e7: je 0x6f18386d"))
check("E1 容量门", contains(txt1, "0x6f1837f0: cmp eax, dword ptr [esi + 8]"))
check("E1 扩容 callee 6f184750", contains(txt1, "0x6f1837fa: call 0x6f184750"))
check("E1 [esi+1]/[esi+2] 门", contains(txt1, "0x6f183802: cmp al, byte ptr [esi + 2]"))
check("E1 stride ×7（lea ×8; sub）", contains(txt1, "0x6f183813: lea ebx, [edi*8]") and contains(txt1, "0x6f18381a: sub ebx, edi"))
check("E1 ×4 shl", contains(txt1, "0x6f18381c: shl ebx, 2"))
check("E1 记录搬移 [ecx-0x1c]→[ecx]", contains(txt1, "0x6f183825: mov eax, dword ptr [ecx - 0x1c]") and contains(txt1, "0x6f183828: mov dword ptr [ecx], eax"))
r1 = None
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
    if tva + k + 5 + rel == 0x6F1837E0:
        hits.append(tva + k)
    off = k + 1
check("E1 E8 caller 含 0x6f186628（R477 own-body 站复钉）", 0x6F186628 in hits)
print(f"[INFO] E1 6f1837e0 callers E8={len(hits)} 站: {[hex(h) for h in hits[:8]]}")

# ── E2 FUN_6f182ce0 extent 补钉（id 聚合选择体·e0270/e0306 既档定性）──
ins2, (lo2, hi2) = extent_of(0x6F182CE0)
eq("E2 extent", (lo2, hi2), (0x6F182CE0, 0x6F182EEE))
eq("E2 insns", len(ins2), 195)
eq("E2 size", hi2 - lo2, 526)
eq("E2 tail", ins2[-1][2], "ret 0x10")
txt2 = [f"{a:#x}: {t}" for a, sz, t in ins2]
check("E2 out_vec 载入", contains(txt2, "0x6f182ce8: mov esi, dword ptr [ebp + 0x14]"))
check("E2 out 计数清", contains(txt2, "0x6f182cf9: mov dword ptr [esi + 4], 0"))
check("E2 [ecx+8] 门", contains(txt2, "0x6f182d03: cmp dword ptr [ecx + 8], ebx"))
check("E2 ID 集匹配扫描 6f1828e0", contains(txt2, "0x6f182d32: call 0x6f1828e0"))
check("E2 五栈参（req_ids/req_count/两出参）", contains(txt2, "0x6f182d2f: push dword ptr [ebp + 8]") and contains(txt2, "0x6f182d23: push dword ptr [ebp + 0xc]"))
# e0306 调用形 join（HEAD blob）。
import subprocess as _sp

p = _sp.run(["git", "show", "HEAD:docs/evidence/e0306.md"], capture_output=True)
eq("E2 e0306 blob readable", p.returncode, 0)
blob = p.stdout.decode("utf-8", errors="replace")
check("E2 e0306 调用形在档（五参/exact_flag&4）", "FUN_6f182ce0(media+0x18, req_count, req_ids, exact_flag, &out_vec)" in blob)
check("E2 e0306 ID 集匹配定性在档", "FUN_6f182ce0/FUN_6f1828e0" in blob)
# e0238 join（R477 own-body 对合·序列表 7 dword/stride 7）。
p = _sp.run(["git", "show", "HEAD:docs/evidence/e0238.md"], capture_output=True)
blob2 = p.stdout.decode("utf-8", errors="replace")
check("E2 e0238 序列表 7 dword 记录既档", "序列表 7 dword 记录" in blob2)
check("E2 e0238 desc 体未逐体登记在档", "FUN_6f1837e0 desc 体）未逐体" in blob2)

# ── 摘要 ──
lines = [
    "E-0328 R478 DOTA-CINEGATE-EV7（R476 沿留①闭合·desc 体/选择体两 callee）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f1837e0 [0x6f1837e0,0x6f183882) 162B/63 条 ret＝层描述符追加/扩容体（0xff 早退/容量门→FUN_6f184750 扩容/[esi+1]/[esi+2] 门/stride 28B 记录搬移环 [ecx-0x1c]→[ecx]）＝e0238「desc 体未逐体」登记闭合（caller E8 含 0x6f186628 R477 站复钉）",
    "E2 FUN_6f182ce0 [0x6f182ce0,0x6f182eee) 526B/195 条 ret 0x10＝id 聚合选择体 extent 补钉（out 计数清/[ecx+8] 门/FUN_6f1828e0 ID 集匹配扫描/五栈参 ret 0x10＝e0306 调用形对合·e0270 定性既档）",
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
