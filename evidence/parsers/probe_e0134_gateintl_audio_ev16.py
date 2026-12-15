# -*- coding: utf-8 -*-
"""E-0134④ 域 AUDIO-EV16：FPT 使能门真值链语义补强（2026-12-15，音频线轮 38，纯取证窗）。

消费面：audio 台账轮 37 沿留④「splatkeys.rs splat_audio_label FPT 使能门真值取证补强
（FUN_6f76e7d0=[obj+0x124]·注记级对齐）」——AUDIO-SPLAT-W 写码窗已派，本窗只补证据不动码面。

零桥 capstone 真字节（零 REA job、零进程、零视觉判读）：
  S0 身份三哈希。
  S1 FUN_6f7231a0 格索引公式站级 join（e0250 L58 在档公式的字节钉：1/128·0.5·截断位技巧·
     界=宽−1/高−1·域外 0xffffffff）＝e520 商/余语义补强（商=row／余=col／除数=引擎宽）。
  S2 FUN_6f72e0f0 全形 [0x6f72e0f0,0x6f72e139)＝格记录 rec+0xc 位 2 读体（界外返 1）＝
     e560 门③＝变体位须 0。
  S3 FUN_6f7274a0 全形 [0x6f7274a0,0x6f727509)＝AGILE_TYPE_DATA 类型注册表查询体
     （fourCC 键→FUN_6f17a710 哈希→全局桶表 stride 12→node+0==hash∧node+0x14==键原值→
     返节点；miss 走 FUN_6f705cc0/6f719180 惰建）＝[obj+0x124] obj=类型记录（e0239 L27
     HASHKEY_4CC 模板名 join）。
  S4 e520/e560 链接站复钉（EV14 站表 cross-ref 完整性）。
  S5 定谳与写码窗消费接口。

用法：python -I evidence/parsers/probe_e0134_gateintl_audio_ev16.py [--write|--check]
退出码 0=全过。双跑同哈希：摘要无时间戳/无环境值。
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0134-gateintl-audio-ev16.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
WAR3_EXE = os.path.join(GAME_DIR, "War3.exe")
STORM = os.path.join(GAME_DIR, "Storm.dll")
WAR3_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

CELLIDX = 0x6F7231A0
VARIETY = 0x6F72E0F0
TYPEREG = 0x6F7274A0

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


def f32(img_, va):
    return struct.unpack_from("<f", img_.r(va, 4))[0]


img = Image(DLL)


# ---------------------------------------------------------------- S0 身份
def s0_identity():
    check("s0:game-sha256", hashlib.sha256(img.data).hexdigest() == DIGEST, DIGEST[:16])
    check("s0:war3exe-sha", sha256_file(WAR3_EXE) == WAR3_EXE_SHA, WAR3_EXE_SHA[:16])
    check("s0:storm-sha", sha256_file(STORM) == STORM_SHA, STORM_SHA[:16])
    w("S0 身份：Game.dll sha256=%s／War3.exe %s…5e0f2／Storm.dll %s…e63eb（三哈希门全过）。"
      % (DIGEST, WAR3_EXE_SHA[:16], STORM_SHA[:16]))
    w("")


# ---------------------------------------------------------------- S1 格索引公式
def s1_cellidx():
    w("S1 FUN_6f7231a0 格索引公式站级（e0250 L58 在档公式的字节钉 join；mgr=ecx/edi）：")
    pin(img, 0x6F7231AA, "movss", "xmm0,dword ptr [esi]")
    pin(img, 0x6F7231AE, "subss", "xmm0,dword ptr [edi + 0xc8]")
    pin(img, 0x6F7231B6, "mulss", "xmm0,dword ptr [0x6f952108]")
    pin(img, 0x6F7231BE, "addss", "xmm0,dword ptr [0x6f950d88]")
    pin(img, 0x6F7231D4, "andpd", "xmm0,xmmword ptr [0x6f95a890]")
    pin(img, 0x6F7231ED, "movss", "xmm0,dword ptr [esi + 4]")
    pin(img, 0x6F7231F2, "subss", "xmm0,dword ptr [edi + 0xc4]")
    pin(img, 0x6F723203, "sar", "eax,7")
    pin(img, 0x6F723206, "and", "eax,0x7fff")
    pin(img, 0x6F7231FD, "mov", "esi,dword ptr [edi + 0xb4]")
    pin(img, 0x6F723265, "cmp", "ecx,dword ptr [edi + 0xb8]")
    pin(img, 0x6F723294, "or", "eax,0xffffffff")
    v = f32(img, 0x6F952108)
    check("s1:c-1/128", img.r(0x6F952108, 4).hex() == "0000003c" and v == 0.0078125, repr(v))
    v = f32(img, 0x6F950D88)
    check("s1:c-0.5", img.r(0x6F950D88, 4).hex() == "0000003f" and v == 0.5, repr(v))
    v = f32(img, 0x6FA59550)
    check("s1:c-65536", img.r(0x6FA59550, 4).hex() == "00008047" and v == 65536.0, repr(v))
    check("s1:abs-mask", img.r(0x6F95A890, 16).hex() ==
          "ffffffffffffff7fffffffffffffff7f", img.r(0x6F95A890, 16).hex())
    w("  常量钉：[0x6f952108]=0.0078125（1/128）／[0x6f950d88]=0.5／[0x6fa59550]=65536.0"
      "（2^16 位技巧整数提取）／[0x6f95a890]=双精度 abs 掩码；域外返 0xffffffff 站 "
      "0x6f723294（e0250 L58 公式 join＝col/row=round((p−origin)·2^-7+0.5)、界=宽−1"
      " [+0xb4]／高−1 [+0xb8]）。")
    w("  语义补强：FUN_6f72e520 div 除数=[terrain+0xb4]+1＝引擎宽 → 商=row(y)／余=col(x)"
      "（e560 内 idx'=(宽)·商+余 重排＝同 FUN_6f72e0f0 idx 公式）。")
    w("")


# ---------------------------------------------------------------- S2 rec+0xc 位 2 读体
def s2_variety():
    w("S2 FUN_6f72e0f0 全形（19 条 [0x6f72e0f0,0x6f72e139)，ret 8）＝格记录 rec+0xc 位 2 读体：")
    pin(img, 0x6F72E0F3, "mov", "edx,ecx")
    pin(img, 0x6F72E0F5, "mov", "eax,dword ptr [edx + 0xb4]")
    pin(img, 0x6F72E0FB, "cmp", "dword ptr [ebp + 8],eax")
    pin(img, 0x6F72E0FE, "ja", "0x6f72e130")
    pin(img, 0x6F72E103, "cmp", "ecx,dword ptr [edx + 0xb8]")
    pin(img, 0x6F72E109, "ja", "0x6f72e130")
    pin(img, 0x6F72E10B, "inc", "eax")
    pin(img, 0x6F72E10C, "imul", "eax,ecx")
    pin(img, 0x6F72E10F, "add", "eax,dword ptr [ebp + 8]")
    pin(img, 0x6F72E112, "lea", "ecx,[eax*8]")
    pin(img, 0x6F72E119, "sub", "ecx,eax")
    pin(img, 0x6F72E11B, "mov", "eax,dword ptr [edx + 0xe4]")
    pin(img, 0x6F72E121, "movzx", "eax,word ptr [eax + ecx*4 + 0xc]")
    pin(img, 0x6F72E126, "shr", "eax,2")
    pin(img, 0x6F72E129, "and", "eax,1")
    pin(img, 0x6F72E12D, "ret", "8")
    pin(img, 0x6F72E130, "mov", "eax,1")
    pin(img, 0x6F72E136, "ret", "8")
    check("s2:end", img.r(0x6F72E139, 1) == b"\xcc", img.r(0x6F72E139, 1).hex())
    w("  界门（col>宽−1／row>高−1→返 1＝拒）→idx=(宽)·row+col→rec=[terrain+0xe4+28·idx]→"
      "**movzx word [rec+0xc]→shr 2→and 1＝位 2 读**；e560 门③＝该位须 0（变体旗清）。"
      "rec+0xc word 位语义表＝**位 4 可行走**（FUN_6f72e430 test byte,0x10·EV14 钉）＋"
      "**位 2 变体旗**（本体）。")
    w("")


# ---------------------------------------------------------------- S3 类型注册表查询体
def s3_typereg():
    w("S3 FUN_6f7274a0 全形（[0x6f7274a0,0x6f727509)）＝AGILE_TYPE_DATA 类型注册表查询体：")
    pin(img, 0x6F7274A6, "mov", "ebx,ecx")
    pin(img, 0x6F7274AC, "mov", "dword ptr [ebp - 4],ebx")
    pin(img, 0x6F7274AF, "call", "0x6f17a710")
    pin(img, 0x6F7274B6, "mov", "eax,dword ptr [0x6fbedef4]")
    pin(img, 0x6F7274BB, "cmp", "eax,-1")
    pin(img, 0x6F7274C0, "mov", "ecx,dword ptr [0x6fbedeec]")
    pin(img, 0x6F7274C6, "and", "eax,esi")
    pin(img, 0x6F7274C8, "lea", "edx,[eax + eax*2]")
    pin(img, 0x6F7274CB, "lea", "edi,[ecx + edx*4]")
    pin(img, 0x6F7274CE, "mov", "ecx,dword ptr [edi + 8]")
    pin(img, 0x6F7274D1, "test", "ecx,ecx")
    pin(img, 0x6F7274D8, "cmp", "dword ptr [ecx],esi")
    pin(img, 0x6F7274DC, "cmp", "dword ptr [ecx + 0x14],eax")
    pin(img, 0x6F7274DF, "je", "0x6f727500")
    pin(img, 0x6F7274E3, "mov", "ecx,dword ptr [edx + ecx + 4]")
    pin(img, 0x6F7274EB, "call", "0x6f705cc0")
    pin(img, 0x6F7274F4, "call", "0x6f719180")
    pin(img, 0x6F727500, "pop", "edi")
    check("s3:end", img.r(0x6F727509, 1) == b"\xcc", img.r(0x6F727509, 1).hex())
    w("  链：键=ecx（ebx 备存）→**FUN_6f17a710 fourCC 哈希**（站 0x6f7274af＝e0239 查表域"
      " join）→掩码 [0x6fbedef4]（−1=未初始化门）＋表基 [0x6fbedeec]（两全局＝运行期初始化，"
      "rest 残值不判值）→桶 stride 12（lea edx,[eax+eax*2]; lea edi,[ecx+edx*4]）→链头 "
      "[bucket+8]→遍历节点双门 **node+0==hash ∧ node+0x14==键原值**（站 0x6f7274d8/dc）→"
      "命中返节点（0x6f727500 mov eax,ecx）／miss 走 FUN_6f705cc0→FUN_6f719180 惰建插入"
      "（站 0x6f7274eb/f4）。")
    w("  e0239 L27 join：类型注册子系统＝TAllocatorHashTable<AGILE_TYPE_DATA,HASHKEY_4CC,64>"
      "（PDB 模板名直出）＝本体 fourCC 键查询域 → **e560 返回 [obj+0x124] 的 obj＝该格覆载"
      "类型的 AGILE_TYPE_DATA 记录**；+0x124＝记录内管理对象/句柄域（E-0134④ SPN 支 "
      "FUN_6f76c710「管理对象 +0x124 门」同 offset 对合）。e0282 L45/e0252 L33 「FUN_6f7274a0()"
      " 取上下文」读法精化＝返 AGILE_TYPE_DATA 记录（其 ctx+0xf4 数组 stride 0x10＝e560 "
      "同表域）。")
    w("")


# ---------------------------------------------------------------- S4 链接站复钉
def s4_chain():
    w("S4 e520/e560 链接站复钉（EV14 probe_e0134_armflag 站表 cross-ref）：")
    pin(img, 0x6F72E544, "lea", "ecx,[ecx + 1]")
    pin(img, 0x6F72E547, "div", "ecx")
    pin(img, 0x6F72E580, "call", "0x6f72e0f0")
    pin(img, 0x6F72E587, "jne", "0x6f72e5d5")
    pin(img, 0x6F72E5BF, "call", "0x6f7274a0")
    pin(img, 0x6F72E5C8, "mov", "eax,dword ptr [eax + 0x124]")
    w("  e560 门序全形（语义补全后）：①商/余界门（宽−1/高−1）②FUN_6f72e0f0(col,row)==0"
      "（rec+0xc 位 2 变体旗清）③rec'+8 byte 低 nibble<[terrain+0xf0]→[terrain+0xf4] 16B "
      "id 表→FUN_6f7274a0(fourCC)→**[AGILE_TYPE_DATA+0x124] 非零**＝FPT 门真值。")
    w("")


# ---------------------------------------------------------------- S5 定谳
def s5_verdict():
    w("S5 定谳（机械摘自 S1–S4；摘要不含探针外推导）：")
    w("  ① FUN_6f72e520 商/余＝row/col 格坐标（除数=[terrain+0xb4]+1=引擎宽；e0250 L58 界对"
      " join）；FUN_6f72e0f0 idx=(宽)·row+col 与 FUN_6f7231a0 线性 idx 同式。")
    w("  ② e560 门③＝FUN_6f72e0f0 位 2 读（界外返 1 拒）；rec+0xc word 位表＝位 4 可行走＋"
      "位 2 变体旗清。")
    w("  ③ FPT 门真值链完整形＝格覆载类型 fourCC → FUN_6f7274a0 AGILE_TYPE_DATA 注册表查询"
      "（e0239 HASHKEY_4CC 域）→ **[AGILE_TYPE_DATA+0x124] 非零**＝门开（管理对象/句柄域，"
      "E-0134④ SPN 支同 offset 对合）。")
    w("  写码窗消费接口（AUDIO-SPLAT-W）：splatkeys.rs `splat_audio_label` FPT 使能门注记素材"
      "＝「门真值＝该格覆载类型记录（AGILE_TYPE_DATA，fourCC 键）+0x124 域非零（管理对象/句柄"
      "域）」；臂支旗语义注记素材＝「可行走覆载高度>贴图 z」（e0134 增补 AUDIO-EV14①）。"
      "本窗零 crates 零码面——注记落位归 AUDIO-SPLAT-W。")
    w("")
    w("适用范围：静态真字节（零桥 capstone）；FUN_6f7231a0 取整恒等式全形/FUN_6f705cc0·"
      "FUN_6f719180 惰建体/AGILE_TYPE_DATA 节点全布局＝E-0250/E-0239 域沿留原样；运行期归 "
      "TR-HARNESS。零 REA job、零新 raw、零 War3.exe 启动/attach、零运行期探针、零 unicorn/"
      "执行台、零视觉判读、零 crates/。")


def build():
    del LINES[:]
    del CHECKS[:]
    s0_identity()
    s1_cellidx()
    s2_variety()
    s3_typereg()
    s4_chain()
    s5_verdict()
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
