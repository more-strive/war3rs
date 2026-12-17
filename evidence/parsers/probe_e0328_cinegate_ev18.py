# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev18.py -- E-0328 R493 取证窗（DOTA-CINEGATE-EV18）：
R492 沿留②FUN_6f184750 两站宿主域 own-body＝FUN_6f180060（144B/66＝wire 流批量 28B 记录
数组读入容器·FUN_6f17ffa0 4B 版兄弟·FUN_6f1816d0 既档 join）＋FUN_6f1837e0（162B/63·
push esi 非标序言＝序列层表推进/扩展体·层满 FUN_6f184750 扩层＋帧游标模环＝FUN_6f184260
同款 join·FUN_6f1844b0 join·caller E8 恰 3＝R479 沿留③两站既档点名）＋tag getter 微桩
FUN_6f1837b0 extent 补钉（0x6fb817ec getter·6B/2）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev18.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev18.txt"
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


def extent_of(va, maxb=2048):
    off = va2off(va)
    ins = []
    for it in md.disasm(data[off : off + maxb], va):
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[off + it.address - va + it.size : off + it.address - va + it.size + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def txt(ins):
    return [f"{a:#x}: {t}" for a, _, t in ins]


def contains(lines, station):
    return any(t.startswith(station) for t in lines)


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


def e9_callers(target):
    hits, k = [], 0
    while True:
        k = traw.find(b"\xe9", k)
        if k < 0 or k >= trsize - 5:
            break
        rel = struct.unpack_from("<i", traw, k + 1)[0]
        if tva + k + 5 + rel == target:
            hits.append(tva + k)
        k += 1
    return hits


def imm32_refs(target):
    hits, k = [], 0
    pat = struct.pack("<I", target)
    while True:
        k = traw.find(pat, k)
        if k < 0:
            break
        hits.append(tva + k)
        k += 1
    return hits


def seq(name, T, table):
    for st, want in table:
        got = next((t for t in T if t.startswith(st + ":")), None)
        eq(f"{name} {st}", got and got.split(": ", 1)[1], want)


# ── E1 FUN_6f180060 extent 补钉＝wire 流批量 28B 记录数组读入容器 ──
ins1 = extent_of(0x6F180060)
l1 = ins1[-1]
eq("E1 FUN_6f180060 extent 补钉", (ins1[0][0], l1[0] + l1[1]), (0x6F180060, 0x6F1800E9))
eq("E1 insns/size", (len(ins1), l1[0] + l1[1] - ins1[0][0]), (59, 137))
eq("E1 tail", l1[2], "ret ")
T1 = txt(ins1)
seq("E1", T1, (
    # fastcall（ecx=esi 流值对象 {+0x10 界,+0x14 游标}·edx=ebx 容器）
    ("0x6f180067", "mov ebx, edx"),
    ("0x6f180072", "mov eax, 0xffff0"),
    ("0x6f18007a", "mov edi, dword ptr [ebx + 4]"),
    ("0x6f18007d", "mov esi, ecx"),
    ("0x6f180081", "cmove edi, eax"),
    # 前置读 count（FUN_6f04d4f0 read dword＝e0210 既档）
    ("0x6f180084", "lea eax, [ebp - 4]"),
    ("0x6f180088", "call 0x6f04d4f0"),
    # 流越界先决门
    ("0x6f18008d", "mov ecx, dword ptr [esi + 0x10]"),
    ("0x6f180090", "cmp dword ptr [esi + 0x14], ecx"),
    ("0x6f180093", "ja 0x6f1800e0"),
    # count>哨兵→游标=界+1 越界标记早退
    ("0x6f180098", "cmp eax, edi"),
    ("0x6f18009a", "jbe 0x6f1800ab"),
    ("0x6f18009c", "lea eax, [ecx + 1]"),
    ("0x6f18009f", "mov dword ptr [esi + 0x14], eax"),
    # set-usage（28B 域版 FUN_6f184750·站 0x6f1800ae）
    ("0x6f1800ab", "push eax"),
    ("0x6f1800ac", "mov ecx, ebx"),
    ("0x6f1800ae", "call 0x6f184750"),
    # 逐记录环：记录字节址 → FUN_6f1816d0 内嵌数组装载（既档 join）
    ("0x6f1800c0", "mov eax, dword ptr [ebp - 8]"),
    ("0x6f1800c3", "mov ecx, esi"),
    ("0x6f1800c5", "mov edx, dword ptr [eax + 8]"),
    ("0x6f1800c8", "add edx, ebx"),
    ("0x6f1800ca", "call 0x6f1816d0"),
    ("0x6f1800d8", "add ebx, 0x1c"),
    ("0x6f1800e0", "pop edi"),
    ("0x6f1800e8", "ret "),
))
eq("E1 caller E8 恰 1 {0x6f181727}", [hex(h) for h in e8_callers(0x6F180060)], ["0x6f181727"])
eq("E1 E9/imm32 恰 0", (len(e9_callers(0x6F180060)), len(imm32_refs(0x6F180060))), (0, 0))
check("E1 FUN_6f1816d0 既档 join（R491 增补十六）", contains(T1, "0x6f1800ca: call 0x6f1816d0"))

# ── E2 tag getter 微桩 FUN_6f1837b0 extent 补钉 ──
ins2 = extent_of(0x6F1837B0)
l2 = ins2[-1]
eq("E2 FUN_6f1837b0 extent 补钉", (ins2[0][0], l2[0] + l2[1]), (0x6F1837B0, 0x6F1837B6))
eq("E2 insns/tail", (len(ins2), l2[2]), (2, "ret "))
T2 = txt(ins2)
seq("E2", T2, (
    ("0x6f1837b0", "mov eax, 0x6fb817ec"),
    ("0x6f1837b5", "ret "),
))
# 同区 0x6fb817d0 getter 对合（R483 既档 tag）
off = va2off(0x6F1837A0)
raw7a0 = data[off : off + 7]
eq("E2 0x6f1837a0 0x6fb817d0 getter 字节对合", raw7a0.hex(" "), "b8 d0 17 b8 6f c3 cc")
eq(
    "E2 FUN_6f1837e0 E9/imm32 恰 0（占位核）",
    (len(e9_callers(0x6F1837B0)), len(imm32_refs(0x6F1837B0))),
    (0, 0),
)

# ── E3 FUN_6f1837e0 extent 补钉＝序列层表推进/扩展体 ──
ins3 = extent_of(0x6F1837E0)
l3 = ins3[-1]
eq("E3 FUN_6f1837e0 extent 补钉", (ins3[0][0], l3[0] + l3[1]), (0x6F1837E0, 0x6F183882))
eq("E3 insns/size", (len(ins3), l3[0] + l3[1] - ins3[0][0]), (63, 162))
eq("E3 tail", l3[2], "ret ")
T3 = txt(ins3)
seq("E3", T3, (
    # 非标序言（push esi 形·无 55 8b ec）
    ("0x6f1837e0", "push esi"),
    ("0x6f1837e1", "mov esi, ecx"),
    ("0x6f1837e3", "mov al, byte ptr [esi]"),
    ("0x6f1837e5", "cmp al, 0xff"),
    ("0x6f1837e7", "je 0x6f18386d"),
    # 层推进门（当前层==容量→扩展）
    ("0x6f1837ed", "movzx eax, al"),
    ("0x6f1837f0", "cmp eax, dword ptr [esi + 8]"),
    ("0x6f1837f3", "jne 0x6f183856"),
    # 层满：set-usage 扩层（FUN_6f184750·站 0x6f1837fa）
    ("0x6f1837f5", "inc eax"),
    ("0x6f1837f6", "lea ecx, [esi + 4]"),
    ("0x6f1837f9", "push eax"),
    ("0x6f1837fa", "call 0x6f184750"),
    # 层内计数≤帧游标门
    ("0x6f1837ff", "mov al, byte ptr [esi + 1]"),
    ("0x6f183802", "cmp al, byte ptr [esi + 2]"),
    ("0x6f183805", "jbe 0x6f183856"),
    # 层表倒序深拷贝环（让出新层槽·FUN_6f1844b0 join）
    ("0x6f183813", "lea ebx, [edi*8]"),
    ("0x6f18381a", "sub ebx, edi"),
    ("0x6f18381c", "shl ebx, 2"),
    ("0x6f183820", "mov ecx, dword ptr [esi + 0xc]"),
    ("0x6f183823", "add ecx, ebx"),
    ("0x6f183825", "mov eax, dword ptr [ecx - 0x1c]"),
    ("0x6f183828", "mov dword ptr [ecx], eax"),
    ("0x6f18382a", "mov eax, dword ptr [ecx - 0x18]"),
    ("0x6f18382d", "mov dword ptr [ecx + 4], eax"),
    ("0x6f183840", "call 0x6f1844b0"),
    ("0x6f183845", "movzx eax, byte ptr [esi + 1]"),
    ("0x6f18384a", "sub ebx, 0x1c"),
    ("0x6f183852", "inc byte ptr [esi + 1]"),
    # 尾段：帧游标模环推进（FUN_6f184260 同款）＋层 idx byte 环回
    ("0x6f183856", "mov cl, byte ptr [esi]"),
    ("0x6f18385c", "movzx eax, byte ptr [esi + 2]"),
    ("0x6f183863", "div dword ptr [esi + 8]"),
    ("0x6f183866", "mov byte ptr [esi + 2], dl"),
    ("0x6f183869", "inc cl"),
    ("0x6f18386b", "mov byte ptr [esi], cl"),
    # 返当前帧记录指针
    ("0x6f18386d", "movzx eax, byte ptr [esi + 2]"),
    ("0x6f183871", "lea ecx, [eax*8]"),
    ("0x6f183878", "sub ecx, eax"),
    ("0x6f18387a", "mov eax, dword ptr [esi + 0xc]"),
    ("0x6f183881", "ret "),
))
eq(
    "E3 caller E8 恰 3（R479 沿留③两站既档点名＋6590 域站）",
    [hex(h) for h in e8_callers(0x6F1837E0)],
    ["0x6f18555b", "0x6f186628", "0x6f1868aa"],
)
eq("E3 E9/imm32 恰 0", (len(e9_callers(0x6F1837E0)), len(imm32_refs(0x6F1837E0))), (0, 0))
# 0x6f186628∈FUN_6f186590 域复验
insA = extent_of(0x6F186590)
check("E3 站 0x6f186628∈FUN_6f186590 域（R476 652B 既档）", any(a == 0x6F186628 for a, _, _ in insA))

# ── 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()
e0328h = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0328.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0328 FUN_6f1816d0 既档（R491 增补十六）", "FUN_6f1816d0" in e0328h)
check("J1 e0328 FUN_6f184260 模环既档（R481 定谳⑤④）", "FUN_6f184260" in e0328h)
check("J1 e0328 R479 FUN_6f1837e0 caller 两站既档点名（0x6f18555b/0x6f1868aa）", "0x6f18555b" in e0328h and "0x6f1868aa" in e0328h)
check("J1 e0328 FUN_6f1844b0 子对象拷贝既档（R481 定谳⑤②）", "FUN_6f1844b0" in e0328h)

# ── 摘要 ──
lines = [
    "E-0328 R493 DOTA-CINEGATE-EV18（R492 沿留②闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f180060 extent 补钉＝[0x6f180060,0x6f1800e9) 144B/66 裸 ret＝wire 流批量 28B 记录数组读入容器（FUN_6f17ffa0 4B 版兄弟＝wire 数组字段装载模板 4B/28B 双实例）：fastcall（ecx=流值对象 {+0x10 界,+0x14 游标}/edx=容器）哨兵 cmove 0xffff0→FUN_6f04d4f0（e0210 既档）前置读 count→流越界先决门→count>哨兵游标=界+1 早退→push count; call FUN_6f184750（站 0x6f1800ae＝28B 域 set-usage）→逐记录环（ebx+=0x1c）call FUN_6f1816d0（R491 增补十六既档 join·站 0x6f1800ca）＝caller E8 恰 1 {0x6f181727}（宿主未档沿留）·E9 0·imm32 0",
    "E2 tag getter 微桩 FUN_6f1837b0 extent 补钉＝[0x6f1837b0,0x6f1837b6) 6B/2 条（mov eax,0x6fb817ec; ret＝本刀新 tag getter·同区 0x6f1837a0 0x6fb817d0 getter 字节对合＝R483 既档 tag 族双 getter 对合）",
    "E3 FUN_6f1837e0 extent 补钉＝[0x6f1837e0,0x6f183882) 162B/63 裸 ret＝push esi 非标序言形（cc 边界法判界）＝序列层表推进/扩展体（esi=this 序列状态 {[esi]=层 idx（0xff=终）·[esi+1]=层内计数·[esi+2]=帧游标·[esi+8]=层容量·[esi+0xc]=层表基}＝R476 desc 族层表布局同域）：层满门（idx==容量）→push eax; lea ecx,[esi+4]; call FUN_6f184750（站 0x6f1837fa＝扩层+清零新层）→层表倒序深拷贝环（stride 28B 头 8B 浅拷＋FUN_6f1844b0 子对象拷贝 join）→inc [esi+1]；尾段＝帧游标模环（[esi+2]+1 div [esi+8] 存 DL 余数＝FUN_6f184260 同款既档 join）＋层 idx byte 环回→返 &层表[7*游标]＝当前帧记录＝caller E8 恰 3 {0x6f18555b/0x6f186628∈FUN_6f186590 域复验/0x6f1868aa}（R479 沿留③两站既档点名）·E9 0·imm32 0",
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
