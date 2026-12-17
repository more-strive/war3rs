# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev29.py -- E-0328 R512 取证窗（DOTA-CINEGATE-EV29）：
R511 沿留①拆段专刀＝FUN_6f4d0c60 own-body 逐句全转录〔段一 186 行〕＝
extent [0x6f4d0c60,0x6f4d10a3) 1091B/371 裸 ret（R511 既档复验）＝SEH 大编排体
（handler 0x6f8ff3e8＋cookie 0x6fb6a774＋fs:[0]）＝thiscall ecx=ebx 对象
（[ebx+0x30] 惰性取 FUN_6f038ae0 e0250 族既档）＝段一＝序言/SEH＋惰性取＋前段编排带
（0x6f4d0c60..0x6f4d0e92·186 行 SEQ 钉值表机器生成零手抄·R505/R507 纪律）＝
段二余 185 行（0x6f4d0e94..0x6f4d10a2·含尾段 tag 0xb 语境 R511 既钉）沿留拆段二。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev29.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev29.txt"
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
    for nm, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva), nm
    raise SystemExit(f"VA {va:#x} 不在节内")


# ── E1 extent 复验（R511 既档） ──
VA = 0x6F4D0C60
END = 0x6F4D10A3
off1, _ = va2off(VA)
eq("E1 extent", (VA, END), (0x6F4D0C60, 0x6F4D10A3))
eq("E1 size 1091B", END - VA, 1091)
eq("E1 序言 55 8b ec", data[off1 : off1 + 3].hex(), "558bec")
eq("E1 尾后 0xCC 填充", data[off1 + 1091 : off1 + 1094].hex(), "cccccc")
ins1 = []
for it in md.disasm(data[off1 : off1 + 2048], VA):
    ins1.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
    if it.mnemonic == "ret":
        k = off1 + it.address - VA + it.size
        nxt = data[k : k + 4]
        if nxt[:1] == b"\xCC" or nxt[:3] == b"\x55\x8b\xec":
            break
eq("E1 insns 371", len(ins1), 371)
eq("E1 tail 裸 ret", ins1[-1][2], "ret ")
T1 = [f"{a:#x}: {t}" for a, _, t in ins1]
check("E1 SEH handler 0x6f8ff3e8", any(t == "0x6f4d0c65: push 0x6f8ff3e8" for t in T1))
check("E1 cookie 0x6fb6a774", any(t == "0x6f4d0c77: mov eax, dword ptr [0x6fb6a774]" for t in T1))
check("E1 惰性取 FUN_6f038ae0", any(t == "0x6f4d0c94: call 0x6f038ae0" for t in T1))

# ── E2 段一 SEQ＝186 行钉值表（机器生成零手抄） ──
SEG1 = [
    ("0x6f4d0c60", "push ebp"),
    ("0x6f4d0c61", "mov ebp, esp"),
    ("0x6f4d0c63", "push -1"),
    ("0x6f4d0c65", "push 0x6f8ff3e8"),
    ("0x6f4d0c6a", "mov eax, dword ptr fs:[0]"),
    ("0x6f4d0c70", "push eax"),
    ("0x6f4d0c71", "sub esp, 0x20"),
    ("0x6f4d0c74", "push ebx"),
    ("0x6f4d0c75", "push esi"),
    ("0x6f4d0c76", "push edi"),
    ("0x6f4d0c77", "mov eax, dword ptr [0x6fb6a774]"),
    ("0x6f4d0c7c", "xor eax, ebp"),
    ("0x6f4d0c7e", "push eax"),
    ("0x6f4d0c7f", "lea eax, [ebp - 0xc]"),
    ("0x6f4d0c82", "mov dword ptr fs:[0], eax"),
    ("0x6f4d0c88", "mov ebx, ecx"),
    ("0x6f4d0c8a", "mov edi, dword ptr [ebx + 0x30]"),
    ("0x6f4d0c8d", "mov dword ptr [ebp - 0x14], edi"),
    ("0x6f4d0c90", "test edi, edi"),
    ("0x6f4d0c92", "jne 0x6f4d0c9e"),
    ("0x6f4d0c94", "call 0x6f038ae0"),
    ("0x6f4d0c99", "mov edi, eax"),
    ("0x6f4d0c9b", "mov dword ptr [ebp - 0x14], eax"),
    ("0x6f4d0c9e", "mov edx, dword ptr [ebx]"),
    ("0x6f4d0ca0", "mov ecx, ebx"),
    ("0x6f4d0ca2", "call dword ptr [edx + 0x1c]"),
    ("0x6f4d0ca5", "mov esi, eax"),
    ("0x6f4d0ca7", "call 0x6f4b8d60"),
    ("0x6f4d0cac", "mov ecx, edi"),
    ("0x6f4d0cae", "cmp eax, esi"),
    ("0x6f4d0cb0", "jne 0x6f4d0cbc"),
    ("0x6f4d0cb2", "mov eax, dword ptr [edi]"),
    ("0x6f4d0cb4", "call dword ptr [eax + 0x84]"),
    ("0x6f4d0cba", "jmp 0x6f4d0cc5"),
    ("0x6f4d0cbc", "push 0"),
    ("0x6f4d0cbe", "push 0"),
    ("0x6f4d0cc0", "call 0x6f66abd0"),
    ("0x6f4d0cc5", "mov eax, dword ptr [ebx + 0x30]"),
    ("0x6f4d0cc8", "test eax, eax"),
    ("0x6f4d0cca", "jne 0x6f4d0cd3"),
    ("0x6f4d0ccc", "mov ecx, ebx"),
    ("0x6f4d0cce", "call 0x6f038ae0"),
    ("0x6f4d0cd3", "mov esi, dword ptr [ebx + 0x30]"),
    ("0x6f4d0cd6", "mov edi, dword ptr [eax + 0x30]"),
    ("0x6f4d0cd9", "test esi, esi"),
    ("0x6f4d0cdb", "jne 0x6f4d0ce6"),
    ("0x6f4d0cdd", "mov ecx, ebx"),
    ("0x6f4d0cdf", "call 0x6f038ae0"),
    ("0x6f4d0ce4", "mov esi, eax"),
    ("0x6f4d0ce6", "push 1"),
    ("0x6f4d0ce8", "push 1"),
    ("0x6f4d0cea", "push 0"),
    ("0x6f4d0cec", "push 1"),
    ("0x6f4d0cee", "call 0x6f61be20"),
    ("0x6f4d0cf3", "push eax"),
    ("0x6f4d0cf4", "mov ecx, esi"),
    ("0x6f4d0cf6", "call 0x6f46f440"),
    ("0x6f4d0cfb", "test eax, eax"),
    ("0x6f4d0cfd", "je 0x6f4d0d05"),
    ("0x6f4d0cff", "mov edi, dword ptr [eax + 0x114]"),
    ("0x6f4d0d05", "mov esi, dword ptr [ebx + 0x30]"),
    ("0x6f4d0d08", "test esi, esi"),
    ("0x6f4d0d0a", "jne 0x6f4d0d15"),
    ("0x6f4d0d0c", "mov ecx, ebx"),
    ("0x6f4d0d0e", "call 0x6f038ae0"),
    ("0x6f4d0d13", "mov esi, eax"),
    ("0x6f4d0d15", "push 1"),
    ("0x6f4d0d17", "push 1"),
    ("0x6f4d0d19", "push 0"),
    ("0x6f4d0d1b", "push 0"),
    ("0x6f4d0d1d", "call 0x6f57b710"),
    ("0x6f4d0d22", "push eax"),
    ("0x6f4d0d23", "mov ecx, esi"),
    ("0x6f4d0d25", "call 0x6f46f440"),
    ("0x6f4d0d2a", "test eax, eax"),
    ("0x6f4d0d2c", "je 0x6f4d0d34"),
    ("0x6f4d0d2e", "mov edi, dword ptr [eax + 0xa8]"),
    ("0x6f4d0d34", "mov esi, dword ptr [ebx + 0x34]"),
    ("0x6f4d0d37", "mov dword ptr [ebp - 0x2c], 0"),
    ("0x6f4d0d3e", "mov dword ptr [ebp - 0x28], 0"),
    ("0x6f4d0d45", "mov dword ptr [ebp - 0x24], 0"),
    ("0x6f4d0d4c", "mov dword ptr [ebp - 0x20], 0"),
    ("0x6f4d0d53", "mov ecx, edi"),
    ("0x6f4d0d55", "mov dword ptr [ebp - 4], 0"),
    ("0x6f4d0d5c", "call 0x6f323020"),
    ("0x6f4d0d61", "mov ecx, esi"),
    ("0x6f4d0d63", "mov edi, eax"),
    ("0x6f4d0d65", "call 0x6f326670"),
    ("0x6f4d0d6a", "mov edx, 1"),
    ("0x6f4d0d6f", "mov ecx, esi"),
    ("0x6f4d0d71", "cmp eax, edx"),
    ("0x6f4d0d73", "cmova edx, eax"),
    ("0x6f4d0d76", "call 0x6f326630"),
    ("0x6f4d0d7b", "lea ecx, [ebp - 0x2c]"),
    ("0x6f4d0d7e", "mov dword ptr [ebp - 0x28], 0"),
    ("0x6f4d0d85", "push dword ptr [eax + 8]"),
    ("0x6f4d0d88", "push dword ptr [eax + 4]"),
    ("0x6f4d0d8b", "call 0x6f060060"),
    ("0x6f4d0d90", "push dword ptr [edi + 8]"),
    ("0x6f4d0d93", "lea ecx, [ebp - 0x2c]"),
    ("0x6f4d0d96", "push dword ptr [edi + 4]"),
    ("0x6f4d0d99", "call 0x6f060060"),
    ("0x6f4d0d9e", "mov eax, dword ptr [ebx + 0xe4]"),
    ("0x6f4d0da4", "mov ecx, ebx"),
    ("0x6f4d0da6", "mov edi, dword ptr [ebp - 0x14]"),
    ("0x6f4d0da9", "mov dword ptr [ebp - 0x18], eax"),
    ("0x6f4d0dac", "mov eax, dword ptr [ebx + 0xdc]"),
    ("0x6f4d0db2", "mov dword ptr [ebp - 0x1c], eax"),
    ("0x6f4d0db5", "movzx eax, byte ptr [edi + 0x24]"),
    ("0x6f4d0db9", "push eax"),
    ("0x6f4d0dba", "mov eax, dword ptr [ebx]"),
    ("0x6f4d0dbc", "push 0"),
    ("0x6f4d0dbe", "call dword ptr [eax + 0x29c]"),
    ("0x6f4d0dc4", "push eax"),
    ("0x6f4d0dc5", "lea edx, [ebp - 0x18]"),
    ("0x6f4d0dc8", "lea ecx, [ebp - 0x1c]"),
    ("0x6f4d0dcb", "call 0x6f6ba440"),
    ("0x6f4d0dd0", "mov dword ptr [ebp - 0x10], eax"),
    ("0x6f4d0dd3", "test eax, eax"),
    ("0x6f4d0dd5", "je 0x6f4d0dfa"),
    ("0x6f4d0dd7", "call 0x6f6bb180"),
    ("0x6f4d0ddc", "mov ecx, dword ptr [ebp - 0x10]"),
    ("0x6f4d0ddf", "mov esi, eax"),
    ("0x6f4d0de1", "mov edx, dword ptr [ecx]"),
    ("0x6f4d0de3", "call dword ptr [edx + 0x1c]"),
    ("0x6f4d0de6", "mov edx, esi"),
    ("0x6f4d0de8", "mov ecx, eax"),
    ("0x6f4d0dea", "call 0x6f02fbf0"),
    ("0x6f4d0def", "test eax, eax"),
    ("0x6f4d0df1", "mov eax, dword ptr [ebp - 0x10]"),
    ("0x6f4d0df4", "je 0x6f4d0dfa"),
    ("0x6f4d0df6", "mov esi, eax"),
    ("0x6f4d0df8", "jmp 0x6f4d0dfc"),
    ("0x6f4d0dfa", "xor esi, esi"),
    ("0x6f4d0dfc", "mov ecx, dword ptr [ebx + 0xf4]"),
    ("0x6f4d0e02", "cmp ecx, esi"),
    ("0x6f4d0e04", "je 0x6f4d0e27"),
    ("0x6f4d0e06", "test ecx, ecx"),
    ("0x6f4d0e08", "je 0x6f4d0e16"),
    ("0x6f4d0e0a", "dec dword ptr [ecx + 4]"),
    ("0x6f4d0e0d", "jne 0x6f4d0e16"),
    ("0x6f4d0e0f", "mov eax, dword ptr [ecx]"),
    ("0x6f4d0e11", "call dword ptr [eax]"),
    ("0x6f4d0e13", "mov eax, dword ptr [ebp - 0x10]"),
    ("0x6f4d0e16", "test esi, esi"),
    ("0x6f4d0e18", "je 0x6f4d0e21"),
    ("0x6f4d0e1a", "test eax, eax"),
    ("0x6f4d0e1c", "je 0x6f4d0e21"),
    ("0x6f4d0e1e", "inc dword ptr [eax + 4]"),
    ("0x6f4d0e21", "mov dword ptr [ebx + 0xf4], esi"),
    ("0x6f4d0e27", "mov ecx, dword ptr [ebx + 0xf4]"),
    ("0x6f4d0e2d", "call 0x6f6a0d30"),
    ("0x6f4d0e32", "mov ecx, dword ptr [edi + 0x30]"),
    ("0x6f4d0e35", "mov dword ptr [ebp - 0x18], eax"),
    ("0x6f4d0e38", "call 0x6f3247b0"),
    ("0x6f4d0e3d", "movzx edx, byte ptr [edi + 0x24]"),
    ("0x6f4d0e41", "mov ecx, dword ptr [ebx + 0xf4]"),
    ("0x6f4d0e47", "push edx"),
    ("0x6f4d0e48", "push dword ptr [ebp - 0x28]"),
    ("0x6f4d0e4b", "mov edx, eax"),
    ("0x6f4d0e4d", "push dword ptr [ebp - 0x24]"),
    ("0x6f4d0e50", "call 0x6f6ba4c0"),
    ("0x6f4d0e55", "mov dword ptr [ebp - 0x10], eax"),
    ("0x6f4d0e58", "test eax, eax"),
    ("0x6f4d0e5a", "je 0x6f4d0e7f"),
    ("0x6f4d0e5c", "call 0x6f6bb180"),
    ("0x6f4d0e61", "mov ecx, dword ptr [ebp - 0x10]"),
    ("0x6f4d0e64", "mov esi, eax"),
    ("0x6f4d0e66", "mov edx, dword ptr [ecx]"),
    ("0x6f4d0e68", "call dword ptr [edx + 0x1c]"),
    ("0x6f4d0e6b", "mov edx, esi"),
    ("0x6f4d0e6d", "mov ecx, eax"),
    ("0x6f4d0e6f", "call 0x6f02fbf0"),
    ("0x6f4d0e74", "test eax, eax"),
    ("0x6f4d0e76", "mov eax, dword ptr [ebp - 0x10]"),
    ("0x6f4d0e79", "je 0x6f4d0e7f"),
    ("0x6f4d0e7b", "mov esi, eax"),
    ("0x6f4d0e7d", "jmp 0x6f4d0e81"),
    ("0x6f4d0e7f", "xor esi, esi"),
    ("0x6f4d0e81", "mov ecx, dword ptr [ebx + 0xf0]"),
    ("0x6f4d0e87", "cmp ecx, esi"),
    ("0x6f4d0e89", "je 0x6f4d0eac"),
    ("0x6f4d0e8b", "test ecx, ecx"),
    ("0x6f4d0e8d", "je 0x6f4d0e9b"),
    ("0x6f4d0e8f", "dec dword ptr [ecx + 4]"),
    ("0x6f4d0e92", "jne 0x6f4d0e9b"),

]
nseg = len(SEG1)
eq("E2 段一行数 186", nseg, 186)
for st, want in SEG1:
    got = next((t for t in T1 if t.startswith(st + ":")), None)
    eq(f"E2 {st}", got and got.split(": ", 1)[1], want)
check("E3 段界＝段一末 0x6f4d0e92/段二起 0x6f4d0e94", "0x6f4d0e92: " in [t[:12] for t in T1] or any(t.startswith("0x6f4d0e92:") for t in T1))
check("E3 段二首站 0x6f4d0e94 在 T1（沿留段在档）", any(t.startswith("0x6f4d0e94: mov eax, dword ptr [ecx]") for t in T1))

# ── J 既档 join ──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()


def blob(path):
    return subprocess.run(["git", "show", f"{head_sha}:{path}"], capture_output=True).stdout.decode("utf-8")


e0328h = blob("docs/evidence/e0328.md")
check("J1 e0328 R511 extent 既档", "[0x6f4d0c60,0x6f4d10a3)" in e0328h)
check("J1 e0328 R511 移交①本面既档", "①FUN_6f4d0c60 own-body 逐句全转录（371 行）" in e0328h)
check("J1 e0328 R511 CBuffCyclone 既档", "CBuffCyclone" in e0328h)
check("J1 e0328 R509 沿留④⑤既档", "④FUN_6f66a710 宿主 0x6f4d1072 回扫未达" in e0328h)
e0336 = blob("docs/evidence/e0336.md")
check("J1 e0336 FUN_6f66a710 查体既档", "FUN_6f66a710" in e0336)

# ── 摘要 ──
lines = [
    "E-0328 R512 DOTA-CINEGATE-EV29（R511 沿留①拆段专刀·段一 186 行）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f4d0c60 extent 复验＝[0x6f4d0c60,0x6f4d10a3) 1091B/371 裸 ret＝SEH（handler 0x6f8ff3e8＋cookie 0x6fb6a774）＝[ebx+0x30] 惰性取 FUN_6f038ae0（e0250 族既档）＝R511 既档同读数。",
    "E2 段一 186 行 SEQ 钉值表全转录（0x6f4d0c60..0x6f4d0e92·机器生成零手抄）＝序言/SEH＋惰性取＋前段编排带（call 族/虚调带/分支网·R505/R507 纪律）＝段二余 185 行（0x6f4d0e94..0x6f4d10a2·含尾段 tag 0xb 语境 R511 既钉）沿留拆段二。",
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
