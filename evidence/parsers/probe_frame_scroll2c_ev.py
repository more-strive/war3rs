# -*- coding: utf-8 -*-
"""probe_frame_scroll2c_ev.py -- E-0333 R496 取证窗（FRAME-SCROLL2C-EV）：
R490 沿留③收尾刀＝FUN_6f0b0450 own-body 全形（R494 沿留③承继·深夜拆小批）：
E1 FUN_6f0b0450 own-body 全形（[0x6f0b0450,0x6f0b04c7) 119B/43 条 ret 8＝CTextFrame
   文本设置体（E-0111/E-0152「SetText 族」称谓坐实·E-0118「音频族」邻体混入称谓
   勘正候选）：ebx=[ebp+8] 新串·esi=this→edi=[esi+0x1f0]+1 旧长+1→0x6f1206e2 串长
   测量站一（R474 销案语境既档）→新长+1 与旧长+1 比较 jb 支重测量 edi=新长+1＝容量
   门→FUN_6f0aee00(esi,edi) 缓冲重分配（e0215 摘要既档名）→0x6f120634([esi+0x1e4],
   新串,edi) 串拷贝（Storm 堆族 e0168/e0134 既档）→[esi+0x1e8]=新长/[esi+0x21c]=基+
   新长 尾指针双写→FUN_6f0af1c0(esi)（e0215 既档名）→slot66 call [eax+0x108] 显示串
   虚槽（R490 查库 +0x108=FUN_6f0aa2d0 join）→[ebp+0xc] 刷新旗门→非零 FUN_6f0aece0
   (esi)（e0215 既档名）→ret 8；
E2 caller 谱＝E8 恰 72 站带界登记（首 0x6f093947∈FUN_6f0937d0（R494 新站同宿主
   APPLY 族·既调 0b0210 又调 0b0450）/含 R490 站 0x6f0ae81f（arg4 零门缺省
   0x6f950d90）/0x6f2c86da..0x6f2d9d82 六连站族（E-0152 待办对象消费域）·72 站宿主谱
   不逐站归容＝沿留另窗带界）·E9 恰 0。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/frame-scroll2c-ev.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/frame-scroll2c-ev.txt"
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


def window(va, nbytes):
    off = va2off(va)
    return [(it.address, it.size, f"{it.mnemonic} {it.op_str}") for it in md.disasm(data[off : off + nbytes], va)]


def at(va, prefix):
    ins = window(va, 16)
    got = f"{ins[0][0]:#x}: {ins[0][2]}" if ins else "EMPTY"
    check(f"at {va:#x} starts {prefix!r} (got {got!r})", got.startswith(f"{va:#x}: {prefix}"))


def bytes_at(va, n):
    off = va2off(va)
    return data[off : off + n].hex()


def text_callers(target, opb):
    for nm, sva, vsize, raw, rsize in secs:
        if nm == ".text":
            traw, trsize, tva = data[raw : raw + min(vsize, rsize)], min(vsize, rsize), sva
            break
    hits, off = [], 0
    while True:
        k = traw.find(opb, off)
        if k < 0 or k >= trsize - 5:
            break
        rel = struct.unpack_from("<i", traw, k + 1)[0]
        if tva + k + 5 + rel == target:
            hits.append(tva + k)
        off = k + 1
    return hits


# ═══ E1 FUN_6f0b0450 own-body 全形 ═══
print("── E1 FUN_6f0b0450 own-body 全形 ──")

eq("E1 head bytes", bytes_at(0x6F0B0450, 8), "558bec538b5d0856")
eq("E1 extent size", 0x6F0B04C7 - 0x6F0B0450, 119)
ins1 = window(0x6F0B0450, 0x77)
eq("E1 instr count", len(ins1), 43)
eq("E1 last instr", ins1[-1][2], "ret 8")
eq("E1 body-end cc", bytes_at(0x6F0B04C7, 4), "cccccccc")

at(0x6F0B0450, "push ebp")
at(0x6F0B0451, "mov ebp, esp")
at(0x6F0B0453, "push ebx")
at(0x6F0B0454, "mov ebx, dword ptr [ebp + 8]")
at(0x6F0B0457, "push esi")
at(0x6F0B0458, "mov esi, ecx")
at(0x6F0B045A, "push edi")
at(0x6F0B045B, "push ebx")
at(0x6F0B045C, "mov edi, dword ptr [esi + 0x1f0]")
at(0x6F0B0462, "inc edi")
at(0x6F0B0463, "call 0x6f1206e2")
at(0x6F0B0468, "inc eax")
at(0x6F0B0469, "cmp eax, edi")
at(0x6F0B046B, "jae 0x6f0b0476")
at(0x6F0B046D, "push ebx")
at(0x6F0B046E, "call 0x6f1206e2")
at(0x6F0B0473, "lea edi, [eax + 1]")
at(0x6F0B0476, "push edi")
at(0x6F0B0477, "mov ecx, esi")
at(0x6F0B0479, "call 0x6f0aee00")
at(0x6F0B047E, "push edi")
at(0x6F0B047F, "push ebx")
at(0x6F0B0480, "push dword ptr [esi + 0x1e4]")
at(0x6F0B0486, "call 0x6f120634")
at(0x6F0B048B, "mov eax, dword ptr [esi + 0x1e4]")
at(0x6F0B0491, "lea ecx, [edi - 1]")
at(0x6F0B0494, "add eax, ecx")
at(0x6F0B0496, "mov dword ptr [esi + 0x1e8], ecx")
at(0x6F0B049C, "mov ecx, esi")
at(0x6F0B049E, "mov dword ptr [esi + 0x21c], eax")
at(0x6F0B04A4, "call 0x6f0af1c0")
at(0x6F0B04A9, "mov eax, dword ptr [esi]")
at(0x6F0B04AB, "mov ecx, esi")
at(0x6F0B04AD, "call dword ptr [eax + 0x108]")
at(0x6F0B04B3, "cmp dword ptr [ebp + 0xc], 0")
at(0x6F0B04B7, "je 0x6f0b04c0")
at(0x6F0B04B9, "mov ecx, esi")
at(0x6F0B04BB, "call 0x6f0aece0")
at(0x6F0B04C0, "pop edi")
at(0x6F0B04C1, "pop esi")
at(0x6F0B04C2, "pop ebx")
at(0x6F0B04C3, "pop ebp")
at(0x6F0B04C4, "ret 8")

# ═══ E2 caller 谱 ═══
print("── E2 caller 谱 ──")

e8 = text_callers(0x6F0B0450, b"\xe8")
e9 = text_callers(0x6F0B0450, b"\xe9")
eq("E2 E8 caller count (band-registered)", len(e8), 72)
eq("E2 E8 first caller", f"{e8[0]:#x}", "0x6f093947")
eq("E2 E8 last caller", f"{e8[-1]:#x}", "0x6f3b3b8e")
check("E2 R490 station 0x6f0ae81f in caller band", 0x6F0AE81F in e8)
check("E2 APPLY-family station 0x6f093947 in caller band (R494 host FUN_6f0937d0)", 0x6F093947 in e8)
eq("E2 E9 caller count", len(e9), 0)
at(0x6F0AE81F, "call 0x6f0b0450")  # R490 站复验

# ═══ 摘要 ═══
summary_head = (
    "probe_frame_scroll2c_ev.py -- E-0333 R496 取证窗（FRAME-SCROLL2C-EV）\n"
    f"R490 沿留③收尾刀（FUN_6f0b0450）＝{PASS} PASS / {FAIL} FAIL\n"
    "\n"
)
summary_body = """E1 FUN_6f0b0450 own-body 全形＝[0x6f0b0450,0x6f0b04c7) 119B/43 条 ret 8＝CTextFrame
  文本设置体（E-0111/E-0152「SetText 族」称谓坐实·E-0118「音频族」邻体混入称谓勘正
  候选＝归 E-0118 域窗）：ebx=[ebp+8] 新串·esi=this→edi=[esi+0x1f0]+1（旧长+1）→
  0x6f1206e2 串长测量站一@0x6f0b0463（R474 销案语境既档 callee）→inc eax/cmp eax,edi/
  jae 门＝新长+1≥旧长+1 复用 edi／jb 支重测量 edi=新长+1@0x6f0b0473＝容量门（新串
  更短才收缩）→FUN_6f0aee00(esi,edi) 缓冲重分配@0x6f0b0479（e0215 摘要既档名）→
  0x6f120634([esi+0x1e4],新串,edi) 串拷贝@0x6f0b0486（Storm 堆族 e0168/e0134 既档）→
  eax=[esi+0x1e4]+ecx（ecx=edi-1=新长）→[esi+0x1e8]=新长@0x6f0b0496/[esi+0x21c]=
  基+新长 尾指针@0x6f0b049e 双写＝文本缓冲三域族（0x1e4 基/0x1e8 长/0x21c 尾）→
  FUN_6f0af1c0(esi)@0x6f0b04a4（e0215 既档名）→slot66 call dword ptr [eax+0x108]
  @0x6f0b04ad＝显示串虚槽（R490 查库 CTextFrame +0x108=FUN_6f0aa2d0 join）→
  [ebp+0xc]（arg2 刷新旗）零门→非零 FUN_6f0aece0(esi)@0x6f0b04bb（e0215 既档名）→
  ret 8＝arg 形（串,刷新旗）thiscall。
E2 caller 谱＝E8 恰 72 站带界登记（首 0x6f093947∈FUN_6f0937d0＝R494 新站同宿主
  APPLY 族·既调 FUN_6f0b0210 又调本体/含 R490 站 0x6f0ae81f（arg4 零门缺省
  0x6f950d90）/0x6f2c86da..0x6f2d9d82 六连站族（E-0152 待办对象消费域）/末
  0x6f3b3b8e·72 站宿主谱不逐站归容＝沿留另窗带界）·E9 恰 0。

S0 Game.dll sha256 门 e04d1716…核符。
零桥 capstone＋PE 直读（零 REA job·桥冷）；零 War3.exe 启动/attach 零运行期探针。
"""
summary = summary_head + summary_body
if __name__ == "__main__":
    if "--write" in sys.argv:
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(summary)
        import hashlib as _h
        print(f"summary written: {SUMMARY}")
        print("summary sha256:", _h.sha256(summary.encode("utf-8")).hexdigest())
    print(f"RESULT: {PASS} PASS / {FAIL} FAIL")
    sys.exit(1 if FAIL else 0)
