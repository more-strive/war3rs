# -*- coding: utf-8 -*-
"""E-0134④ 域 AUDIO-EV18：Water 标签递归域＋臂尾几何面取证（2026-12-15，音频线轮 41）。

消费面：audio 台账轮 40（AUDIO-SPLAT-W de7e1c02）沿留「Water 标签递归面（查表#2/parser#2/
+0x3c 门#2/几何/尾 NULL 门）＝消费需先取证（递归查表域/几何面不在档）」。

零桥 capstone 真字节（零 REA job、零进程、零视觉判读、零 crates）：
  S0 身份三哈希。
  S1 门#2 后尾段结构站钉 [0x6f764803,0x6f764abf)：tokenizer thunk 站/几何段比例源与符号翻转/
     四角高度项进角计算/FUN_6f87c410 站/NULL 门/送达/尾组。
  S2 递归可达性定谳：尾段回边扫描＝恰 1 条（门#2 未就绪退 0 边）＋e0279 增补㉔ E8 普查
     （query 恰 2 站全在装载体）＝装载臂单趟线性＝Water 标签递归深度恒 1（一查一解析不重入）。
  S3 join 叙事：e0147 L50（FUN_6f87c410＝四点几何累加体·唯一 caller＝本装载体）＋E-0134④
    （obj+0x2c 比例/obj+0x20/+0x24 几何）＋EV13/EV14 站表。

用法：python -I evidence/parsers/probe_e0134_tailgeom_audio_ev18.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0134-tailgeom-audio-ev18.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
WAR3_EXE = os.path.join(GAME_DIR, "War3.exe")
STORM = os.path.join(GAME_DIR, "Storm.dll")
WAR3_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

ARM = 0x6F7646D0
TAIL_LO, TAIL_HI = 0x6F764803, 0x6F764AC0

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


# ---------------------------------------------------------------- S1 尾段站钉
def s1_tail():
    w("S1 装载体门#2 后尾段站钉（[0x6f764803,0x6f764abf)＝臂尾几何面）：")
    pin(img, 0x6F764803, "cmp", "dword ptr [esi + 0x3c],0")     # 门#2（EV13 join）
    pin(img, 0x6F764807, "je", "0x6f7647ab")                    # 未就绪退 0 边
    pin(img, 0x6F764809, "mov", "ecx,dword ptr [esi + 0x28]")
    pin(img, 0x6F76480C, "call", "0x6f76e5d0")                  # tokenizer thunk（EV14 join）
    pin(img, 0x6F764832, "movss", "xmm0,dword ptr [esi + 0x2c]")  # obj+0x2c 比例源
    pin(img, 0x6F76483F, "xorps", "xmm7,xmmword ptr [0x6f95a590]")  # 符号翻转＝−比例
    pin(img, 0x6F764A8D, "call", "0x6f87c410")                  # 四点几何累加体（e0147 join）
    pin(img, 0x6F764A92, "cmp", "dword ptr [esi + 0x35],0x4c4c554e")  # NULL 门（EV13 join）
    pin(img, 0x6F764AA4, "call", "0x6f33b210")                  # 音频送达（EV13 join）
    pin(img, 0x6F764AB5, "call", "0x6f771125")                  # E-0020 尾组
    w("  四角高度项：[ebp-0x48]（旗源臂高/out 高度槽）进角计算站 0x6f76494a／0x6f7649d1"
      "（addss xmm3,[ebp-0x48]）＝EV14 高度→四角 Z 源的消费面（矩阵四点变换 z 项）。"
      "比例链＝obj+0x2c→xmm0→xorps [0x6f95a590]（−0.0×4 符号掩码＝取负·EV14 S5 join）→"
      "四角矩阵逐项 mulss/addss（0x6f76484e..0x6f7649e4 密集段）→FUN_6f87c410(&local,&顶点带)。")
    w("")


# ---------------------------------------------------------------- S2 递归可达性
def s2_recursion():
    w("S2 递归可达性定谳（尾段 [0x6f764803,0x6f764ac0) 回边扫描＋在库普查 join）：")
    backs = []
    for ins in img.md.disasm(img.r(TAIL_LO, TAIL_HI - TAIL_LO), TAIL_LO):
        if ins.mnemonic.startswith("j") and ins.op_str.startswith("0x"):
            tgt = int(ins.op_str, 16)
            if tgt < TAIL_LO:
                backs.append((ins.address, ins.mnemonic, ins.op_str))
    check("s2:backedge-exit-only", backs == [(0x6F764807, "je", "0x6f7647ab")],
          str([(hex(a), m, o) for a, m, o in backs]))
    w("  尾段回边恰 1 条＝0x6f764807 je 0x6f7647ab＝门#2 未就绪**退 0 边**（非循环）；"
      "全臂无回边进查询#2（0x6f7647e7）/parser#2（0x6f7647fb）/旗门（0x6f7647bf）。")
    w("  join＝e0279 增补㉔ E8 普查：query FUN_6f76a410 恰 2 站 {0x6f764789,0x6f7647e7}、"
      "parser FUN_6f762ef0 恰 2 站 {0x6f76479d,0x6f7647fb}＝全部在装载体体内，parser 零查询"
      "调用（其内部 GetOrAdd＝建节点非重查，EV13④）。")
    w("  **定谳＝装载臂单趟线性：查询#1→（miss）parser#1→门#1→查询#2（Water 标签作名）→"
      "（miss）parser#2→门#2→tokenizer→几何段→NULL 门→送达＝每臂至多一查一解析、Water 标签"
      "递归深度恒 1（不重入、无标签链追查）**——产品侧 splat_audio_label 的 Water 二查即引擎"
      "全形，无第三级。")
    w("")


# ---------------------------------------------------------------- S3 join 叙事
def s3_join():
    w("S3 join（在库零重证）：")
    w("  e0147 L50＝FUN_6f87c410＝4 迭代 do-while 浮点累加（顶点带 +0x20/+0x24 几何）＝包围盒/"
      "四点累积体，**唯一 caller＝本装载体 FUN_6f7646d0**（本窗钉站 0x6f764a8d）；E-0134④＝"
      "obj+0x2c 比例/obj+0x20/+0x24 几何（本窗站 0x6f764832 字节钉）；e0293 uber-geometry "
      "摘要同体载（L427 四点几何累加互证）。")
    w("  EV13 站表 join＝门#2 0x6f764803／NULL 门 0x6f764a92／送达 0x6f764aa4；EV14 join＝"
      "tokenizer thunk 0x6f76480c／符号掩码 [0x6f95a590]／高度槽 [ebp-0x48] 四角 Z 源。")
    w("  域归属：本节＝音频装载体臂尾面（E-0134④ 域）；FUN_6f87c410 体级逐式＝e0147 收口注记"
      "4 已定谳（四点几何累加）＝零重证；运行期归 TR-HARNESS。")
    w("")
    w("适用范围：静态真字节（零桥 capstone）＋回边扫描；几何段密集浮点逐式（0x6f76484e.."
      "0x6f764a89）＝本窗钉结构与关键项站级、逐式全转录沿留（单位/渲染域按需）；运行期归 "
      "TR-HARNESS。零 REA job、零新 raw、零 War3.exe 启动/attach、零运行期探针、零 unicorn/"
      "执行台、零视觉判读、零 crates/。")


def build():
    del LINES[:]
    del CHECKS[:]
    s0_identity()
    s1_tail()
    s2_recursion()
    s3_join()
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
