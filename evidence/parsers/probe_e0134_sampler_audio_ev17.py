# -*- coding: utf-8 -*-
"""E-0134④ 域 AUDIO-EV17：FUN_6f67d290 单位可行走覆载多点采样体机制级全形
（2026-12-15，音频线轮 39，纯取证窗）。

消费面：audio 台账轮 38 沿留②「FUN_6f67d290 采样点全集语义（九样本布局/阈源 [ebp+8] 上游
＝单位域按需）」。零桥 capstone（零 REA job、零进程、零视觉判读、零 crates）。

定谳面：
  S0 身份三哈希。
  S1 vt57 调用侧：FUN_6f650050＝[unit+0x280] bit3 门＋查询点指针穿入（勘正注记二＝
     [ebp+8] 非调用方阈参）。
  S2 采样体入口链：R=FUN_6f322200／状态=FUN_6f3221e0 三态分派／θ=vt+0xb8→vt+0x1c／
     可行走臂旗=[unit+0x1fc]&0x38。
  S3 角族常量：π [0x6f95a588]／π/2 [0x6fa4d4e0]／π/4 [0x6fa4d4dc]；三角＝MSVCR120
     _libm_sse2_sin/cos_precise（IAT thunk 0x6f771fb6/0x6f77212e 5B 尾跳）。
  S4 每点双探形：{x',y',0}→FUN_6f76fab0（ecx=−2 魔数 this）基面高＋walkable_z→comiss
     择高支（极性逐式＝单位域沿留）。
  S5 九站 4/3/2 三态布局＋共享出口 0x6f67da8f（st(0) 返回聚合高度）。

用法：python -I evidence/parsers/probe_e0134_sampler_audio_ev17.py [--write|--check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

try:
    import capstone  # noqa: F401
except ModuleNotFoundError:
    sys.path.insert(0, os.path.normpath(os.path.join(ROOT, ".local", "pylib")))
    import capstone  # noqa: F401

from probe_ui_audio_render_tail_static import Image, DIGEST, DLL  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0134-sampler-audio-ev17.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
WAR3_EXE = os.path.join(GAME_DIR, "War3.exe")
STORM = os.path.join(GAME_DIR, "Storm.dll")
WAR3_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

VT57 = 0x6F650050
SAMPLER = 0x6F67D290

LINES = []
CHECKS = []


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        print("[RED] %s  %s" % (name, detail))


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for blk in iter(lambda: f.read(1 << 20), b""):
            h.update(blk)
    return h.hexdigest()


def n(s):
    return s.replace(" ", "")


def pin(img_, site, mnem, ops):
    ins = img_.dis(site, 1)
    if not ins:
        check("pin:%08x" % site, False, "undecodable")
        return ""
    i = ins[0]
    ok = i.mnemonic == mnem and n(i.op_str) == n(ops)
    check("pin:%08x" % site, ok, "%s %s" % (i.mnemonic, i.op_str))
    return "%s %s" % (i.mnemonic, i.op_str)


img = Image(DLL)


# ---------------------------------------------------------------- S0 身份
def s0_identity():
    check("s0:game-sha256", hashlib.sha256(img.data).hexdigest() == DIGEST, DIGEST[:16])
    check("s0:war3exe-sha", sha256_file(WAR3_EXE) == WAR3_EXE_SHA, WAR3_EXE_SHA[:16])
    check("s0:storm-sha", sha256_file(STORM) == STORM_SHA, STORM_SHA[:16])
    w("S0 身份：Game.dll sha256=%s／War3.exe %s…5e0f2／Storm.dll %s…e63eb（三哈希门全过）。"
      % (DIGEST, WAR3_EXE_SHA[:16], STORM_SHA[:16]))
    w("")


# ---------------------------------------------------------------- S1 vt57 侧
def s1_vt57():
    w("S1 vt57（FUN_6f650050）调用侧：")
    pin(img, 0x6F65007A, "test", "byte ptr [esi + 0x280],8")   # bit3 门
    pin(img, 0x6F650081, "je", "0x6f6500ab")
    pin(img, 0x6F650083, "mov", "eax,dword ptr [ebp + 8]")     # vt57 栈参＝{x,y} 指针
    pin(img, 0x6F650088, "movss", "xmm0,dword ptr [eax]")
    pin(img, 0x6F650096, "lea", "eax,[ebp - 8]")
    pin(img, 0x6F650099, "push", "eax")
    pin(img, 0x6F65009F, "call", "0x6f67d290")
    w("  **勘正注记二（R37 站语境读法）**：vt57 栈参＝查询点 {x,y} 指针（穿入采样体 "
      "[ebp+8]）＝**非阈参**；采样体内 [ebp+8] 槽被改用作 walkable_z 高度出参槽（edx 站 "
      "0x6f67d4e5 lea edx,[ebp+8]）与浮点草稿——R37 摘要「高度>[ebp+8] 栈参阈＝与音频装载体"
      "旗门同形」读法勘正（形似实异：comiss 比较对象＝同点基面高 vs 覆载高与样本高度极值链，"
      "无调用方阈参）。")
    w("")


# ---------------------------------------------------------------- S2 入口链
def s2_head():
    w("S2 采样体入口链：")
    pin(img, 0x6F67D29B, "mov", "edi,ecx")
    pin(img, 0x6F67D29D, "mov", "esi,dword ptr [edi + 0x30]")
    pin(img, 0x6F67D2A2, "call", "0x6f322200")            # →R（fstp [ebp-4]）
    pin(img, 0x6F67D2AC, "call", "0x6f3221e0")            # →状态 esi∈{0,1,2}
    pin(img, 0x6F67D2B7, "call", "dword ptr [edx + 0xb8]")
    pin(img, 0x6F67D2C5, "call", "dword ptr [edx + 0x1c]")  # →θ_base（[ebp-8]）
    pin(img, 0x6F67D2C8, "mov", "edi,dword ptr [edi + 0x1fc]")
    pin(img, 0x6F67D2D3, "and", "edi,0x38")               # 可行走臂旗
    pin(img, 0x6F67D2D6, "sub", "esi,2")
    pin(img, 0x6F67D2D9, "je", "0x6f67d8d9")              # state2
    pin(img, 0x6F67D2DF, "dec", "esi")
    pin(img, 0x6F67D2E0, "je", "0x6f67d64a")              # state1
    w("  R=FUN_6f322200([unit+0x30])→[ebp-4]；θ_base=unit vt+0xb8→vt+0x1c(&[ebp-8])；"
      "可行走臂旗 edi=[unit+0x1fc]&0x38（0→walkable 段整体跳过站 0x6f67d4da/0x6f67d9cd）；"
      "三态分派＝FUN_6f3221e0 状态 {2→0x6f67d8d9, 1→0x6f67d64a, 0→主臂}。")
    w("")


# ---------------------------------------------------------------- S3 角族与三角
def s3_angles():
    w("S3 角族常量与三角：")
    pin(img, 0x6F67D331, "addss", "xmm0,dword ptr [0x6f95a588]")
    pin(img, 0x6F67D38A, "subss", "xmm0,dword ptr [0x6fa4d4e0]")
    pin(img, 0x6F67D3E3, "addss", "xmm0,dword ptr [0x6fa4d4e0]")
    pin(img, 0x6F67D64A, "addss", "xmm0,dword ptr [0x6f95a588]")
    pin(img, 0x6F67D6A1, "subss", "xmm0,dword ptr [0x6fa4d4dc]")
    pin(img, 0x6F67D924, "addss", "xmm0,dword ptr [0x6f95a588]")
    for va, exp, v in ((0x6F95A588, "db0f4940", 3.1415927410125732),
                       (0x6FA4D4E0, "db0fc93f", 1.5707963705062866),
                       (0x6FA4D4DC, "db0f493f", 0.7853981852531433)):
        got = struct.unpack_from("<f", img.r(va, 4))[0]
        check("s3:const:%08x" % va, img.r(va, 4).hex() == exp and abs(got - v) < 1e-6,
              img.r(va, 4).hex())
    w("  [0x6f95a588]=π／[0x6fa4d4e0]=π/2／[0x6fa4d4dc]=π/4。三角＝IAT 尾跳 thunk："
      "0x6f771fb6→[0x6f94e3fc]=MSVCR120!_libm_sse2_sin_precise；0x6f77212e→[0x6f94e3d8]="
      "_libm_sse2_cos_precise（5B ff 25 形）。采样点＝查询点＋R·(cosθ_i, sinθ_i)："
      "state0 角族 θ+{0,π,−π/2,+π/2}；state1 θ+{π,−π/4,…}；state2 π 族两点。")
    w("")


# ---------------------------------------------------------------- S4 每点双探
def s4_probe_pair():
    w("S4 每点双探形（基面高＋可行走覆载高→comiss 择高支）：")
    pin(img, 0x6F67D458, "lea", "ecx,[edx - 2]")           # 魔数 this=−2
    pin(img, 0x6F67D45B, "call", "0x6f76fab0")             # 基面高（E-0250 join）
    pin(img, 0x6F67D482, "call", "0x6f76fab0")
    pin(img, 0x6F67D4A9, "call", "0x6f76fab0")
    pin(img, 0x6F67D4D0, "call", "0x6f76fab0")
    pin(img, 0x6F67D4D8, "test", "edi,edi")                # 可行走臂旗
    pin(img, 0x6F67D4DA, "je", "0x6f67d62f")
    pin(img, 0x6F67D4E5, "lea", "edx,[ebp + 8]")           # 高度出参槽复用
    pin(img, 0x6F67D519, "comiss", "xmm0,xmm1")
    pin(img, 0x6F67D51C, "ja", "0x6f67d526")
    w("  站级形＝{x',y',0}（z=0 push 0）→FUN_6f76fab0(ecx=−2)＝基面高；edi≠0 时同点 "
      "walkable_z（edx=出参槽）→comiss 基面 vs 覆载→ja 保基面支；**择高支极性与存槽逐式"
      "（d521 形）＝单位域沿留**（本窗只钉形不裁极性）；E-0327 GetLocationZ max(基面,可行走)"
      " 同族 join。")
    w("")


# ---------------------------------------------------------------- S5 九站与出口
def s5_nine():
    w("S5 九 walkable_z 站＝三态布局 4/3/2：")
    stations = [0x6F67D501, 0x6F67D547, 0x6F67D58A, 0x6F67D5DC,
                0x6F67D7F1, 0x6F67D837, 0x6F67D87D, 0x6F67D9FA, 0x6F67DA49]
    for st in stations:
        pin(img, st, "call", "0x6f76e630")
    check("s5:census9", sorted(img.find_calls(0x6F76E630)) ==
          sorted([0x6F3638AA, 0x6F366764, 0x6F36DABD, 0x6F6320FD, 0x6F650227] +
                 stations + [0x6F680333, 0x6F76472E]), "16 站全表复核")
    pin(img, 0x6F67DA8F, "movss", "dword ptr [ebp + 8],xmm0")
    pin(img, 0x6F67DA94, "fld", "dword ptr [ebp + 8]")
    w("  state0 主臂 4（d501/547/58a/5dc）＋state1 3（d7f1/837/87d）＋state2 2（d9fa/a49）；"
      "**共享出口 0x6f67da8f＝st(0) 返回聚合有效地面高度**（fld [ebp+8]→x87 浮点返回；x87 "
      "返回约定与 FUN_6f322200 fstp 消费侧对合）。聚合＝样本高度 comiss 链取极值（d5dc..d648/"
      "d619 jbe 共享出口）。")
    w("")


# ---------------------------------------------------------------- S6 定谳
def s6_verdict():
    w("S6 定谳（机械摘自 S1–S5；摘要不含探针外推导）：")
    w("  ① 勘正注记二＝[ebp+8] 非调用方阈参（查询点指针/出参槽/草稿三用；R37「栈参阈」读法"
      "勘正）。")
    w("  ② 采样体全形（机制级）＝FUN_6f67d290(ecx=unit, 栈=&{x,y}) → st(0) 聚合高度；R/θ/"
      "可行走臂旗/三态分派如 S2；角族如 S3；每点双探如 S4；九站 4/3/2 如 S5。")
    w("  ③ vt57＝[unit+0x280] bit3 门（0x6f65007a）＋bit1 getter（e0264 勘误行 join）＋"
      "FUN_6f66ea60(1) 门→采样体。")
    w("  ④ 域归属：本节＝单位域（E-0250/E-0264 CUnit）按需件的音频线交付（R37 沿留②闭合）；"
      "深内业＝三态业务语义/state0..2 对应单位形态/择高极性逐式/FUN_6f322200 半径语义/"
      "FUN_6f3221e0 状态语义/FUN_6f66ea60 门体＝单位域沿留原样。音频侧关联＝R36 臂支旗查询域"
      "同族（audio 装载体＝单点门版；本采样体＝多点聚合版）。")
    w("")
    w("适用范围：静态真字节（零桥 capstone）＋IAT 名直读；运行期归 TR-HARNESS。零 REA job、"
      "零新 raw、零 War3.exe 启动/attach、零运行期探针、零 unicorn/执行台、零视觉判读、"
      "零 crates/。")


def build():
    del LINES[:]
    del CHECKS[:]
    s0_identity()
    s1_vt57()
    s2_head()
    s3_angles()
    s4_probe_pair()
    s5_nine()
    s6_verdict()
    return "\n".join(LINES) + "\n"


def main():
    text = build()
    red = [c for c in CHECKS if not c[1]]
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if WRITE:
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
    elif os.path.exists(SUMM):
        with open(SUMM, "r", encoding="utf-8", newline="") as f:
            old = f.read()
        if hashlib.sha256(old.encode("utf-8")).hexdigest() != digest:
            print("[RED] summary-hash-drift")
            red.append(("summary-hash", False, digest))
    print("checks=%d pass=%d red=%d" % (len(CHECKS), len(CHECKS) - len(red), len(red)))
    print("summary-sha256=%s" % digest)
    return 1 if red else 0


if __name__ == "__main__":
    sys.exit(main())
