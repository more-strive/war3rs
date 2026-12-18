# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev20h.py -- E-0328 R513 取证窗（DOTA-CINEGATE-EV20 续棒七）：
R510 沿留③闭合＝控件名表数据面＝FUN_6f2bd430/FUN_6f2bda00 名字键 19 内联 C 串字节级
全转录（键址＝串起点非指针·内联形态机器钉）＋键↔域映射表（FUN_6f09ef40 名字纯查
e0017 既档 join＝[ebx+0x188..0x1b8] 十三域＋FUN_6f2bda00 [edi+0x168..0x174] 四子帧域
＋FUN_6f324ad0 双名参）＝CLoading 屏 FrameDef 控件名族业务名表定谳。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev20h.txt。
"""
import hashlib
import struct
import subprocess
import sys

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev20h.txt"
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


def va2off(va):
    for _, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} 不在节内")


def read_cstr(va, maxb=64):
    off = va2off(va)
    end = data.find(b"\x00", off, off + maxb)
    if end < 0:
        end = off + maxb
    return data[off:end]


# ── E1 控件名表 19 键内联 C 串字节级全转录 ──
TABLE = [
    (0x6F984D90, b"LoadingBackground", "[ebx+0x188]"),
    (0x6F984DA4, b"LoadingBar", "[ebx+0x18c]"),
    (0x6F984DB0, b"LoadingBarText", "[ebx+0x190]"),
    (0x6F984DD4, b"LoadingCustomPanel", "[ebx+0x194]"),
    (0x6F984DE8, b"LoadingTitleText", "[ebx+0x198]"),
    (0x6F984DFC, b"LoadingSubtitleText", "[ebx+0x19c]"),
    (0x6F984E10, b"LoadingText", "[ebx+0x1a0]"),
    (0x6F984E1C, b"LoadingMeleePanel", "[ebx+0x1a4]"),
    (0x6F984E30, b"LoadingMeleeGameTypeLabel", "[ebx+0x1a8]"),
    (0x6F984E4C, b"LoadingMeleeGameTypeValue", "[ebx+0x1ac]"),
    (0x6F984E68, b"LoadingMeleeMapName", "[ebx+0x1b0]"),
    (0x6F97C350, b"MinimapImage", "[ebx+0x1b4]"),
    (0x6F984E7C, b"LoadingMeleePlayerContainer", "[ebx+0x1b8]"),
    (0x6F984F2C, b"LoadingPlayerSlotReadyHighlight", "FUN_6f2bda00 [edi+0x174]"),
    (0x6F984F4C, b"LoadingPlayerSlotLevel", "FUN_6f2bda00 [edi+0x168]"),
    (0x6F984F64, b"LoadingPlayerSlotName", "FUN_6f2bda00 [edi+0x16c]"),
    (0x6F984F7C, b"LoadingPlayerSlotRace", "FUN_6f2bda00 [edi+0x170]"),
    (0x6F984DC0, b"LoadingProgressBar", "FUN_6f324ad0 名参（段一 C）"),
    (0x6F984E98, b"LoadingMeleeBackground", "FUN_6f324ad0 名参（段二 L）"),
]
eq("E1 键数", len(TABLE), 19)
seen_str = {}
for key, want, dom in TABLE:
    got = read_cstr(key)
    eq(f"E1 key {key:#x} → {dom}", got, want)
    seen_str.setdefault(want, []).append(key)
eq("E1 串文去重种数", len(seen_str), 19)

# ── E2 内联形态机器钉（键址＝串起点非指针）──
for key, first4 in ((0x6F984D90, b"Load"), (0x6F97C350, b"Mini"), (0x6F984F2C, b"Load")):
    off = va2off(key)
    eq(f"E2 *(u32){key:#x} 首四字节", data[off : off + 4], first4)

# ── E3 键↔域映射站复验（R507 段一 SEQ 既钉站＋FUN_6f2bda00）──
import capstone
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def va2off_cs(va):
    return va2off(va)


def listing(va, maxb=8192):
    off = va2off_cs(va)
    out = []
    for it in md.disasm(data[off : off + maxb], va):
        out.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        if it.mnemonic in ("ret", "jmp"):
            k = off + it.address - va + it.size
            nxt = data[k : k + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return out


def contains(lines, station):
    return any(t.startswith(station) for t in lines)


T = txt_ = [f"{a:#x}: {t}" for a, _, t in listing(0x6F2BD430)]
PAIRS = [
    ("0x6f2bd452: mov ecx, 0x6f984d90", "0x6f2bd464: mov dword ptr [ebx + 0x188], eax"),
    ("0x6f2bd46a: mov ecx, 0x6f984da4", "0x6f2bd476: mov dword ptr [ebx + 0x18c], eax"),
    ("0x6f2bd47c: mov ecx, 0x6f984db0", "0x6f2bd48d: mov dword ptr [ebx + 0x190], eax"),
    ("0x6f2bd4d9: mov ecx, 0x6f984dd4", "0x6f2bd4e5: mov dword ptr [ebx + 0x194], eax"),
    ("0x6f2bd4eb: mov ecx, 0x6f984de8", "0x6f2bd4f7: mov dword ptr [ebx + 0x198], eax"),
    ("0x6f2bd4fd: mov ecx, 0x6f984dfc", "0x6f2bd509: mov dword ptr [ebx + 0x19c], eax"),
    ("0x6f2bd50f: mov ecx, 0x6f984e10", "0x6f2bd520: mov dword ptr [ebx + 0x1a0], eax"),
    ("0x6f2bd550: mov ecx, 0x6f984e1c", "0x6f2bd55c: mov dword ptr [ebx + 0x1a4], eax"),
    ("0x6f2bd562: mov ecx, 0x6f984e30", "0x6f2bd56e: mov dword ptr [ebx + 0x1a8], eax"),
    ("0x6f2bd574: mov ecx, 0x6f984e4c", "0x6f2bd580: mov dword ptr [ebx + 0x1ac], eax"),
    ("0x6f2bd586: mov ecx, 0x6f984e68", "0x6f2bd592: mov dword ptr [ebx + 0x1b0], eax"),
    ("0x6f2bd598: mov ecx, 0x6f97c350", "0x6f2bd5a4: mov dword ptr [ebx + 0x1b4], eax"),
    ("0x6f2bd5aa: mov ecx, 0x6f984e7c", "0x6f2bd5bb: mov dword ptr [ebx + 0x1b8], eax"),
]
for setline, wrline in PAIRS:
    check(f"E3 映射 {setline.split(': ')[1]} → {wrline.split(', ')[1]}", contains(T, setline) and contains(T, wrline))

off2 = va2off(0x6F2BDA00)
T2 = [f"{a:#x}: {t}" for a, _, t in ((
    (it.address, it.size, f"{it.mnemonic} {it.op_str}")
) for it in md.disasm(data[off2 : off2 + 512], 0x6F2BDA00))]
PAIRS2 = [
    ("0x6f2bda0c: mov ecx, 0x6f984f2c", "0x6f2bda18: mov dword ptr [edi + 0x174], eax"),
    ("0x6f2bda1e: mov ecx, 0x6f984f4c", "0x6f2bda2a: mov dword ptr [edi + 0x168], eax"),
    ("0x6f2bda30: mov ecx, 0x6f984f64", "0x6f2bda3c: mov dword ptr [edi + 0x16c], eax"),
    ("0x6f2bda42: mov ecx, 0x6f984f7c", "0x6f2bda52: mov dword ptr [edi + 0x170], eax"),
]
for setline, wrline in PAIRS2:
    check(f"E3 映射 {setline.split(': ')[1]} → {wrline.split(', ')[1]}", contains(T2, setline) and contains(T2, wrline))

# ── J 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()
e0017 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0017.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0017 FUN_6f09ef40 名字纯查既档", "FUN_6f09ef40" in e0017)
e0287 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0287.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0287 LoadingPlayerSlot 槽55 既档", "FUN_6f2bda00" in e0287)
e0328 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0328.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0328 R507 增补二十九段基既档", "增补二十九" in e0328)
check("J1 e0328 R508 增补三十（FUN_6f2bda00 machine 面）既档", "增补三十" in e0328)

# ── 摘要 ──
lines = [
    "E-0328 R513 DOTA-CINEGATE-EV20 续棒七（R510 沿留③闭合＝控件名表数据面）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 控件名表 19 键内联 C 串字节级全转录＝键址＝串起点（非指针·*(u32)key 首四字节＝串文前四字符机器钉 Load/Mini/Loadi）＝FUN_6f09ef40（e0017 名字纯查既档 join）名字键族＝CLoading 屏 FrameDef 控件名族：LoadingBackground→[ebx+0x188]/LoadingBar→[ebx+0x18c]/LoadingBarText→[ebx+0x190]/LoadingCustomPanel→[ebx+0x194]/LoadingTitleText→[ebx+0x198]/LoadingSubtitleText→[ebx+0x19c]/LoadingText→[ebx+0x1a0]/LoadingMeleePanel→[ebx+0x1a4]/LoadingMeleeGameTypeLabel→[ebx+0x1a8]/LoadingMeleeGameTypeValue→[ebx+0x1ac]/LoadingMeleeMapName→[ebx+0x1b0]/MinimapImage→[ebx+0x1b4]/LoadingMeleePlayerContainer→[ebx+0x1b8]＝FUN_6f2bda00 四子帧：LoadingPlayerSlotReadyHighlight→[edi+0x174]/LoadingPlayerSlotLevel→[edi+0x168]/LoadingPlayerSlotName→[edi+0x16c]/LoadingPlayerSlotRace→[edi+0x170]＝FUN_6f324ad0 双名参：LoadingProgressBar（段一 C）/LoadingMeleeBackground（段二 L）＝串文去重 19 种",
    "E3 键↔域映射站复验＝R507 段一 SEQ 既钉站十三对（set/wr 行配对机器钉）＋FUN_6f2bda00 四对＝域族映射表业务名定谳＝R507/R508 两刀的 [ebx+0x188..0x1b8]/[edi+0x168..0x174] 域族全部业务名落位",
    "J join＝e0017 名字纯查原语（FUN_6f09ef40 语义闭合）＋e0287 CLoadingPlayerSlot 槽55＋e0328 R507/R508 段基＝R510 沿留③就此闭合＝R510 沿留①④承原样（e0287/e0278 既档域零重复裁定留后续）",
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
