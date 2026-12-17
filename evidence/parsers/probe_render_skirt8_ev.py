# -*- coding: utf-8 -*-
"""RENDER-SKIRT8-EV 探针（render worldrender 台账 R164）：R163 沿留②‴′拼批＝
FUN_6f722240 优先队列 push 体（own-body 全形）＋FUN_6f7362f0 区间移除原语
（own-body 全形·R161「堆 sift」称谓勘正落档）＋FUN_6f704950/FUN_6f736976 核转维持。

用法：
  python -I evidence/parsers/probe_render_skirt8_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt8_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt8_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝两体 own-body 静态面全库零在档〔仅本域 R161/R163 站级登记〕＝空洞维持。
零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、
零运行期探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  勘正一笔（落档）：R161 五站语境「FUN_6f7362f0＝堆 sift 原语」称谓勘正＝**优先队列
     区间移除原语**（(队列, idx, count)→越界返 0/钳尾→memmove 前移剩余段→计数递减→
     返 1；IAT [0x6f94e46c]＝memmove（hint 1768）机械定谳；FUN_6f73de70 的
     (队列,0,旧计数) 调用＝从索引 0 清空旧计数＝清队非 sift；FUN_6f720e20 pop 体
     (队列, 旧计数-1, 1) 调用＝移除尾元素）。
  D1 FUN_6f722240 [0x6f722240,0x6f7222a2) 98B ret 8·39 条＝**优先队列 push（入队+上浮）
     体**：FUN_6f7281d0(队列,0,1) 扩 1（e0300 既档调用面）→上浮循环（父=idx>>1·堆序
     byte [arg2+4] 比较·父下沉两 dword）→尾写 {arg1,arg2} 两 dword。
  D2 caller＝FUN_6f722240 E8 恰 2＝{0x6f73ded5,0x6f73df06}∈FUN_6f73de70（R163 既钉
     两站复验＝唯一调用者）；FUN_6f7362f0 恰 5（R161 既钉复跑）。
  D4 核转维持＝FUN_6f704950（纹理绑定·e0223 站级零转录）/FUN_6f736976（宿主·零转录）
     ＝R163②‴′核转登记（本刀不铺）。
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt8-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n]


def ins_map(va, n):
    return {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(va, n), va)}


# ---------- 勘正：IAT [0x6f94e46c]＝memmove ----------
v = struct.unpack_from("<I", rb(0x6F94E46C, 4), 0)[0]
hn = rb(base + v, 64)
name = hn[2:2 + 48].split(b"\x00", 1)[0].decode("ascii", "replace")
check("X1.iat", name == "memmove",
      f"IAT [0x6f94e46c]＝{name!r}（hint {struct.unpack_from('<H', hn, 0)[0]}·绑定前 RVA {v:#x}）＝"
      "FUN_6f7362f0 主支 call dword ptr [0x6f94e46c]＝memmove 前移机械定谳＝"
      "R161「堆 sift 原语」称谓勘正落档")


# ---------- D1 FUN_6f722240 push 体 ----------
blob = rb(0x6F722240, 0x6A)
s1 = ins_map(0x6F722240, 0x62)
check("D1.extent", len(blob) == 0x6A and s1.get(0x6F72229F) == ("ret", "8")
      and rb(0x6F72229F, 3) == bytes.fromhex("c20800") and blob[0x62:0x6A] == b"\xcc" * 8,
      "98B·ret 8 @0x6f72229f（c2 08 00）·39 条·尾随 cc×8·sha="
      + hashlib.sha256(blob[:0x62]).hexdigest()[:16] + "…")
SEQ = [
    (0x6F722244, "push 1"),
    (0x6F722246, "push 0"),
    (0x6F72224A, "call 0x6f7281d0"),
    (0x6F72224F, "mov eax, dword ptr [ebx + 0x1c]"),
    (0x6F722260, "mov edi, dword ptr [ebx + 0xc]"),
    (0x6F722268, "shr esi, 1"),
    (0x6F72226A, "mov cl, byte ptr [ecx + 4]"),
    (0x6F722271, "cmp cl, byte ptr [edx + 4]"),
    (0x6F722276, "mov ecx, dword ptr [edi + esi*8]"),
    (0x6F722294, "mov dword ptr [edx + eax*8], ecx"),
    (0x6F72229A, "mov dword ptr [edx + eax*8 + 4], ecx"),
]
ok_seq = all(s1.get(a) == tuple(o.split(" ", 1)) for a, o in SEQ)
check("D1.push", ok_seq,
      "push 全形＝FUN_6f7281d0(队列,0,1) 扩 1（e0300 既档调用面）→上浮循环（父=idx>>1·"
      "堆序 byte [arg2+4] 比较·新键≤父键跳出·父下沉两 dword）→尾写 [数组+idx*8]={arg1,arg2}"
      "＝**优先队列 push（入队+上浮）体**（与 FUN_6f720e20 pop 体堆序 byte [obj+4] 同域）")


# ---------- D2 FUN_6f7362f0 区间移除原语 ----------
blob2 = rb(0x6F7362F0, 0x60)
s2 = ins_map(0x6F7362F0, 0x5C)
check("D2.extent", len(blob2) == 0x60 and s2.get(0x6F736349) == ("ret", "8")
      and rb(0x6F736349, 3) == bytes.fromhex("c20800") and blob2[0x5C:0x60] == b"\xcc" * 4,
      "92B·ret 8 @0x6f736349（c2 08 00）·尾随 cc×4＝0x6f73634c·sha="
      + hashlib.sha256(blob2[:0x5C]).hexdigest()[:16] + "…")
SEQ2 = [
    (0x6F7362F7, "mov edi, dword ptr [ebp + 8]"),
    (0x6F7362FA, "mov edx, dword ptr [ebx + 0x1c]"),
    (0x6F7362FD, "cmp edi, edx"),
    (0x6F736302, "xor eax, eax"),
    (0x6F73630A, "mov esi, dword ptr [ebp + 0xc]"),
    (0x6F73630D, "lea eax, [edi + esi]"),
    (0x6F736318, "sub edx, edi"),
    (0x6F736334, "call dword ptr [0x6f94e46c]"),
    (0x6F73633D, "sub dword ptr [ebx + 0x1c], esi"),
    (0x6F736340, "mov eax, 1"),
]
ok2 = all(s2.get(a) == tuple(o.split(" ", 1)) for a, o in SEQ2)
check("D2.remove", ok2,
      "区间移除全形＝(队列, idx, count)·idx≥计数→xor eax/ret 8 返 0（越界早退·首 25B）·"
      "idx+count 超尾钳 esi=n−idx→剩余段 memmove 前移（call dword ptr [0x6f94e46c]·"
      "三参 目的=数组+idx*8/源=数组+(idx+esi)*8/字节=剩余*8）→[ebx+0x1c]−=esi·返 1＝"
      "**优先队列区间移除原语**（勘正二：非堆 sift）")


# ---------- D3 caller 普查 ----------
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
for t, name, expect in ((0x6F722240, "FUN_6f722240", [0x6F73DED5, 0x6F73DF06]),
                        (0x6F7362F0, "FUN_6f7362f0",
                         [0x6F720E56, 0x6F721A1D, 0x6F736380, 0x6F7367AC, 0x6F73DE95])):
    hits = []
    for i in range(len(raw_text) - 5):
        if raw_text[i] == 0xE8:
            site = sva + i
            if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == t:
                hits.append(site)
    check(f"D3.{name}.e8", hits == expect,
          f"{name} E8 站＝{[hex(x) for x in hits]}"
          + ({0x6F722240: "＝恰 2∈FUN_6f73de70（R163 既钉两站复验＝唯一调用者）",
              0x6F7362F0: "＝恰 5（R161 既钉复跑：pop 体移除尾元素/6f73de70 清空旧计数/"
                  "0x6f721a1d/0x6f736380/0x6f7367ac 同族队列共用）"}[t]))
    e9 = sum(1 for i in range(len(raw_text) - 5)
             if raw_text[i] == 0xE9 and sva + i + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == t)
    check(f"D3.{name}.e9", e9 == 0, "E9 零站")


# ---------- D4 核转维持 ----------
emit("")
emit("[D4] 核转维持（R163 沿留②‴′）")
emit("  FUN_6f704950（纹理绑定·e0223 站级在档·own-body 零转录）＝核转维持不铺")
emit("  FUN_6f736976（cliff 模型 pass 上层宿主·118B 裸 ret·双分支调 FUN_6f7376e0）＝核转维持不铺")
emit("  两件＝R163②‴′核转登记（本刀零触碰·沿留按需）")


# ---------- J join ----------
emit("")
emit("[J] 在档 join 与勘正")
emit("  FUN_6f7281d0＝e0300 既档调用面（(0,1) 形）＝引用不重证（本刀 push 体扩 1 同形复验）")
emit("  FUN_6f720e20 pop 体＝R161 own-body 既钉（堆序 byte [obj+4] 与 push 体 [arg2+4] 同域对合）")
emit("  FUN_6f73de70＝R163 own-body 既钉（(队列,0,旧计数) 清空调用＝勘正二语境）")
emit("  IAT [0x6f94e46c]＝memmove＝机械定谳（勘正二证据链）")
emit("  R163 沿留②‴′核转＝FUN_6f704950/FUN_6f736976 两件维持（本刀不铺）")


# ---------- 汇总 ----------
emit("")
emit(f"TOTAL {len(CHECKS)}  PASS {sum(1 for _, ok in CHECKS if ok)}  FAIL {sum(1 for _, ok in CHECKS if not ok)}")
print("\n".join(EMIT_LINES))
if any(not ok for _, ok in CHECKS):
    sys.stderr.write("SELF-CHECK RED\n")
    sys.exit(1)

if "--write" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    payload = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    with open(path, "wb") as f:
        f.write(payload)
    print(f"summary written: {path} ({len(payload)} bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF",
          hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)
