# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev25.py -- E-0328 R505 取证窗（DOTA-CINEGATE-EV25）：
R504 沿留⑤拼刀（1–3 件小体）＝FUN_6f2e9190/FUN_6f2e91e0/FUN_6f3a7920 三体
extent 补钉＋逐句＝首 ret 假界勘正两体（jb 越早退块入续体＝真界 76B/32 与 239B/76）
＋FUN_6f2e91e0＝Scene%d 惰性装载器（"%s%d"＋"Scene" 格式串实读·FUN_6f1205d4 格式化
＋FUN_6f02a420 查表＋FUN_6f339670 建载→[esi+0x1d4] 缓存写·cookie 三出口 FUN_6f771125
E-0169 既档）＋FUN_6f2e9190＝帧记录取用链（FUN_6f0a3300 FRAME_FETCH e0281 既档→
FUN_6f185810→FUN_6f0a2570＋FUN_6f04f1a0）＋FUN_6f3a7920＝现动画 id getter
（FUN_6f0a3300＋FUN_6f185aa0·种子 0xa/败回 4·cmove 形·e0333 既档语义）
＋caller 谱三通道＋宿主归容（FUN_6f2c6b00 R504 既档域/FUN_6f2edd80 ZFog e0297
既档/FUN_6f3aeeb0 新钉/FUN_6f3afc70 e0333 既档/FUN_6f3b5ca0 R504 既档）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev25.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev25.txt"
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


def true_extent(va, maxb=2048):
    off, _ = va2off(va)
    ins = []
    for it in md.disasm(data[off : off + maxb], va):
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        if it.mnemonic == "ret":
            k = off + it.address - va + it.size
            nxt = data[k : k + 4]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                return ins, it.address + it.size
    return ins, ins[-1][0] + ins[-1][1]


def txt(ins):
    return [f"{a:#x}: {t}" for a, _, t in ins]


tsec = [s for s in secs if s[0] == ".text"][0]
tva, traw, trsize = tsec[1], data[tsec[3] : tsec[3] + tsec[4]], tsec[4]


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


# ── E1 FUN_6f2e9190 真 extent＋逐句（首 ret 假界勘正） ──
ins1, end1 = true_extent(0x6F2E9190)
eq("E1 FUN_6f2e9190 真 extent", (ins1[0][0], end1), (0x6F2E9190, 0x6F2E91DC))
eq("E1 size/insns", (end1 - 0x6F2E9190, len(ins1)), (76, 32))
eq("E1 首 ret 假界勘正（侦察 26B→真 76B·续体 50B）", end1 - (0x6F2E9190 + 26), 50)
T1 = txt(ins1)
seq("E1", T1, (
    ("0x6f2e9197", "mov edi, dword ptr [ebp + 8]"),
    ("0x6f2e919a", "cmp edi, dword ptr [esi + 0x1c4]"),
    ("0x6f2e91a0", "jb 0x6f2e91aa"),
    ("0x6f2e91a2", "pop edi"),
    ("0x6f2e91a3", "xor eax, eax"),
    ("0x6f2e91a7", "ret 4"),
    ("0x6f2e91aa", "call 0x6f0a3300"),
    ("0x6f2e91af", "test eax, eax"),
    ("0x6f2e91b1", "je 0x6f2e91a2"),
    ("0x6f2e91b3", "mov edx, edi"),
    ("0x6f2e91b5", "mov ecx, eax"),
    ("0x6f2e91b7", "call 0x6f185810"),
    ("0x6f2e91bc", "mov edi, eax"),
    ("0x6f2e91be", "test edi, edi"),
    ("0x6f2e91c0", "je 0x6f2e91a2"),
    ("0x6f2e91c2", "push edi"),
    ("0x6f2e91c3", "mov ecx, esi"),
    ("0x6f2e91c5", "call 0x6f0a2570"),
    ("0x6f2e91ca", "mov ecx, edi"),
    ("0x6f2e91cc", "call 0x6f04f1a0"),
    ("0x6f2e91d2", "mov eax, 1"),
    ("0x6f2e91d9", "ret 4"),
))
off1, _ = va2off(0x6F2E9190)
eq("E1 尾后字节", data[off1 + 76 : off1 + 78].hex()[:2], "cc")

# ── E2 FUN_6f2e91e0 真 extent＋Scene%d 惰性装载器逐句 ──
ins2, end2 = true_extent(0x6F2E91E0)
eq("E2 FUN_6f2e91e0 真 extent", (ins2[0][0], end2), (0x6F2E91E0, 0x6F2E92CF))
eq("E2 size/insns", (end2 - 0x6F2E91E0, len(ins2)), (239, 76))
T2 = txt(ins2)
seq("E2", T2, (
    ("0x6f2e91e3", "sub esp, 0x20c"),
    ("0x6f2e91e9", "mov eax, dword ptr [0x6fb6a774]"),
    ("0x6f2e91ee", "xor eax, ebp"),
    ("0x6f2e91f9", "cmp eax, dword ptr [esi + 0x1c4]"),
    ("0x6f2e91ff", "jb 0x6f2e9214"),
    ("0x6f2e9209", "call 0x6f771125"),
    ("0x6f2e9211", "ret 4"),
    ("0x6f2e9214", "cmp byte ptr [esi + 0x1d8], 0"),
    ("0x6f2e921c", "je 0x6f2e9270"),
    ("0x6f2e921f", "push 0x6f97bbf8"),
    ("0x6f2e9224", "push 0x6f986290"),
    ("0x6f2e922f", "push 0x104"),
    ("0x6f2e9235", "call 0x6f1205d4"),
    ("0x6f2e923a", "add esp, 0x14"),
    ("0x6f2e9250", "lea ecx, [esi + 0x1d8]"),
    ("0x6f2e925e", "call 0x6f02a420"),
    ("0x6f2e9263", "test eax, eax"),
    ("0x6f2e9265", "je 0x6f2e9270"),
    ("0x6f2e926e", "jne 0x6f2e9284"),
    ("0x6f2e9279", "call 0x6f771125"),
    ("0x6f2e9281", "ret 4"),
    ("0x6f2e9288", "call 0x6f2ee650"),
    ("0x6f2e928d", "push 0"),
    ("0x6f2e928f", "push 0x400"),
    ("0x6f2e9294", "push 0xf"),
    ("0x6f2e9296", "push 0xf"),
    ("0x6f2e92a4", "call 0x6f339670"),
    ("0x6f2e92ab", "mov dword ptr [esi + 0x1d4], eax"),
    ("0x6f2e92b3", "call 0x6f33ba00"),
    ("0x6f2e92c4", "call 0x6f771125"),
    ("0x6f2e92cc", "ret 4"),
))
# cookie 三出口＝三处 FUN_6f771125
eq("E2 FUN_6f771125 出口恰 3", sum(1 for t in T2 if t.endswith("call 0x6f771125")), 3)
# 格式串实读
def rd_str(va, n=64):
    for nm, sva, vs, raw, rs in secs:
        if sva <= va < sva + min(vs, rs):
            o = raw + (va - sva)
            return data[o : o + n].split(b"\0")[0]
    return b""
eq("E2 格式串 0x6f986290", rd_str(0x6F986290), b"%s%d")
eq("E2 格式串 0x6f97bbf8", rd_str(0x6F97BBF8), b"Scene")
off2, _ = va2off(0x6F2E91E0)
eq("E2 尾后字节", data[off2 + 239 : off2 + 241].hex()[:2], "cc")

# ── E3 FUN_6f3a7920 extent＋现动画 id getter 逐句 ──
ins3, end3 = true_extent(0x6F3A7920)
eq("E3 FUN_6f3a7920 extent", (ins3[0][0], end3), (0x6F3A7920, 0x6F3A7951))
eq("E3 size/insns", (end3 - 0x6F3A7920, len(ins3)), (49, 18))
T3 = txt(ins3)
seq("E3", T3, (
    ("0x6f3a7923", "push ecx"),
    ("0x6f3a7924", "push 0"),
    ("0x6f3a7926", "push 1"),
    ("0x6f3a7928", "mov dword ptr [ebp - 4], 0xa"),
    ("0x6f3a792f", "call 0x6f0a3300"),
    ("0x6f3a7934", "lea edx, [ebp - 4]"),
    ("0x6f3a7937", "mov ecx, eax"),
    ("0x6f3a7939", "call 0x6f185aa0"),
    ("0x6f3a793e", "mov ecx, dword ptr [ebp - 4]"),
    ("0x6f3a7941", "test eax, eax"),
    ("0x6f3a7943", "mov edx, 4"),
    ("0x6f3a7948", "cmove ecx, edx"),
    ("0x6f3a794b", "mov eax, ecx"),
    ("0x6f3a7950", "ret "),
))
off3, _ = va2off(0x6F3A7920)
eq("E3 尾后 0xCC 填充", data[off3 + 49 : off3 + 53].hex(), "cc" * 4)

# ── E4 caller 谱三通道＋宿主归容 ──


def host_of(station):
    so = station - tva
    k = so
    lo = max(0, so - 8192)
    while k >= lo:
        if traw[k : k + 3] == b"\x55\x8b\xec":
            ok = False
            for it in md.disasm(traw[k : so + 16], tva + k):
                if it.address + it.size > station:
                    ok = True
                    break
                if it.mnemonic == "ret":
                    break
            if ok:
                return tva + k
        k -= 1
    return None


eq("E4 FUN_6f2e9190 E8 恰 1", [hex(h) for h in e8_callers(0x6F2E9190)], ["0x6f2c6b50"])
eq("E4 FUN_6f2e91e0 E8 恰 2", [hex(h) for h in e8_callers(0x6F2E91E0)], ["0x6f2c6b24", "0x6f2edfb6"])
eq("E4 FUN_6f3a7920 E8 恰 3", [hex(h) for h in e8_callers(0x6F3A7920)], ["0x6f3aef5a", "0x6f3afc98", "0x6f3b5d1e"])
eq("E4 E9 三体恰 0", (len(e9_callers(0x6F2E9190)), len(e9_callers(0x6F2E91E0)), len(e9_callers(0x6F3A7920))), (0, 0, 0))
eq("E4 imm32 三体恰 0", (len(imm32_refs(0x6F2E9190)), len(imm32_refs(0x6F2E91E0)), len(imm32_refs(0x6F3A7920))), (0, 0, 0))
# 域归属（R504 既档域／e0297 既档 extent／e0333 既档）
check("E4 站 0x6f2c6b24/0x6f2c6b50∈FUN_6f2c6b00 域（R504 既档 25 行转录域）", 0x6F2C6B00 <= 0x6F2C6B24 < 0x6F2C6C00 and 0x6F2C6B00 <= 0x6F2C6B50 < 0x6F2C6C00)
check("E4 站 0x6f2edfb6∈FUN_6f2edd80 域（R504 659B/e0297 ZFog 既档）", 0x6F2EDD80 <= 0x6F2EDFB6 < 0x6F2EDD80 + 0x293)
eq("E4 站 0x6f3afc98 宿主回扫（e0333 既档）", hex(host_of(0x6F3AFC98)), hex(0x6F3AFC70))
eq("E4 站 0x6f3aef5a 宿主回扫（新钉）", hex(host_of(0x6F3AEF5A)), hex(0x6F3AEEB0))
eq("E4 站 0x6f3b5d1e 宿主回扫（R504 既档）", hex(host_of(0x6F3B5D1E)), hex(0x6F3B5CA0))

# ── J 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()


def blob(path):
    return subprocess.run(["git", "show", f"{head_sha}:{path}"], capture_output=True).stdout.decode("utf-8")


e0328h = blob("docs/evidence/e0328.md")
check("J1 e0328 R504 增补二十六 FUN_6f2c6b00 帧推进链 census 既档", "FUN_6f2e91e0/FUN_6f0a3300（FRAME_FETCH e0281 既档 join）→FUN_6f186820(arg2=0x200)·fstp st(0)→FUN_6f2e9190" in e0328h)
check("J1 e0328 R504 移交⑤五 callee 既档", "FUN_6f2e91e0/FUN_6f2e9190/FUN_6f3a7920/FUN_6f66a710 本刀新见 callee" in e0328h)
check("J1 e0328 FUN_6f185aa0 既档（ev4/ev5 域）", "FUN_6f185aa0" in e0328h)
check("J1 e0328 0x6f771125 cookie 校验 E-0169 既档", "0x6f771125" in e0328h)
check("J1 e0328 FRAME_FETCH 本世系既档标签", "FRAME_FETCH" in e0328h)
e0233 = blob("docs/evidence/e0233.md")
check("J1 e0233 FUN_6f0a3300 正档既档（R505 注记六档引勘正同源）", "FUN_6f0a3300" in e0233 or "6f0a3300" in e0233)
e0279 = blob("docs/evidence/e0279.md")
check("J1 e0279 0x6f2e91e0 caller 列表既档（0x 形）", "0x6f2e91e0" in e0279)
e0297 = blob("docs/evidence/e0297.md")
check("J1 e0297 FUN_6f2edd80 ZFog 雾幕安装既档", "FUN_6f2edd80" in e0297 and "ZFog" in e0297)
e0333 = blob("docs/evidence/e0333.md")
check("J1 e0333 FUN_6f3afc70 重放链既档", "FUN_6f3afc70" in e0333)
check("J1 e0333 FUN_6f3a7920 现动画语义既档", "FUN_6f3a7920" in e0333)
e0334 = blob("docs/evidence/e0334.md")
check("J1 e0334 %s%d 串 0x6f986290 既档", "0x6f986290" in e0334)
e0008 = blob("evidence/summaries/e0008-screenenum.txt")
check("J1 e0008 摘要 Scene 串 0x6f97bbf8 既档", "0x6f97bbf8" in e0008)
e0124 = blob("docs/evidence/e0124.md")
check("J1 e0124 FUN_6f04f1a0 既档", "FUN_6f04f1a0" in e0124)
e0287 = blob("docs/evidence/e0287.md")
check("J1 e0287 FUN_6f1205d4 既档", "FUN_6f1205d4" in e0287)

# ── 摘要 ──
lines = [
    "E-0328 R505 DOTA-CINEGATE-EV25（R504 沿留⑤拼刀·三小体）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f2e9190 extent 补钉＝[0x6f2e9190,0x6f2e91dc) 76B/32 ret 4＝55 8b ec（首 ret 假界勘正＝jb 0x6f2e91aa 越早退块入续体·侦察 26B→真 76B）＝帧记录取用链：索引门 [esi+0x1c4]→FUN_6f0a3300（FRAME_FETCH·e0233 族既档〔e0281 无此名＝R505 注记六档引勘正同源〕·本世系 ev3/ev4/ev5 标签）→FUN_6f185810(frame,idx)→零门→FUN_6f0a2570(this,rec)＋FUN_6f04f1a0(rec·引用计数族·R505 既档 label)→返 1（败返 0）。",
    "E2 FUN_6f2e91e0 extent 补钉＝[0x6f2e91e0,0x6f2e92cf) 239B/76 ret 4（侦察 52B→真 239B·首 ret 假界勘正同形）＝55 8b ec＋cookie 0x6fb6a774＋sub esp 0x20c＋三出口 FUN_6f771125（E-0169 既档）＝Scene%d 惰性装载器：索引门 [esi+0x1c4]→[esi+0x1d8] 零门→FUN_6f1205d4(buf,0x104,\"%s%d\",\"Scene\",idx)（0x6f986290=\"%s%d\"/0x6f97bbf8=\"Scene\" 串实读·e0334/e0008 既档 join）→FUN_6f02a420(ecx=[esi+0x1d8] 对象,buf,0x104,0)→零/空门→FUN_6f2ee650(this,0)→FUN_6f339670(buf,0,0,0xf,0xf,0x400,0)→[esi+0x1d4]=handle 缓存写→FUN_6f33ba00(handle)→返 1。",
    "E3 FUN_6f3a7920 extent 补钉＝[0x6f3a7920,0x6f3a7951) 49B/18 裸 ret（尾后 4B 0xCC 干净）＝现动画 id getter（e0333 既档语义字节级坐实）：FUN_6f0a3300(this,1,0)→FUN_6f185aa0(frame,&[ebp-4])（种子 0xa）→test/cmove 败回 4→返 id。",
    "E4 caller 谱＝FUN_6f2e9190 E8 恰 1 {0x6f2c6b50∈FUN_6f2c6b00 R504 既档域}·FUN_6f2e91e0 E8 恰 2 {0x6f2c6b24∈FUN_6f2c6b00/0x6f2edfb6∈FUN_6f2edd80 ZFog e0297 既档}·FUN_6f3a7920 E8 恰 3 {0x6f3aef5a∈FUN_6f3aeeb0 新钉/0x6f3afc98∈FUN_6f3afc70 e0333 既档/0x6f3b5d1e∈FUN_6f3b5ca0 R504 既档}·E9/imm32 三体恰 0。",
    "J 既档 join＝R504 增补二十六 census（帧推进链序）＋e0233 FUN_6f0a3300（FRAME_FETCH·R505 注记六档引勘正同源）＋e0279 0x6f2e91e0 caller 列表（0x 形）＋e0297 ZFog＋e0333 重放链/现动画＋e0334 %s%d＋e0008 Scene＋e0124 FUN_6f04f1a0＋e0287 FUN_6f1205d4＝语义面＝FUN_6f2c6b00 帧推进链的索引取用终站（FUN_6f2e9190）与 Scene%d 资源惰性装载（FUN_6f2e91e0·[esi+0x1d4] 缓存/[esi+0x1d8] 名源域）＋portrait 域现动画 id getter（FUN_6f3a7920）＝R504 沿留⑤三件就此闭合·余二件（FUN_6f7e3710 151B 跳表派发尾/FUN_6f66a710 多 ret 疑假界需线性可达）沿留另批。",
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
