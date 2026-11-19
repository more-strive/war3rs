#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0283 增补班三（零桥）：Storm Ordinal_504 分词器体解码。

收口 e0283 终态残「Ordinal_504 分词器参数面（state/buf 双出参语义）」：
  * Game.dll 两调用面（6f322960 flags 分词 / 6f32a5f0 变体串分词）形如
    Ordinal_504(&state, buf, 0x104, " ,\\r\\t\\n", 0)——五参语义名未证。
  * E-0058 解码族未含 504；本探针补 504（e0033 摘要 VA 0x1503b6f0）。

方法：纯本地字节解码（E-0058 配方），不投共享队列、不占 REA 会话。
断言：导出表 504→RVA 对合 e0033；体首固定字节模式逐位对合（模式即证据，
模式不符即失败退出——防语料漂移静默通过）。

结论（stdout；摘要随 e0283 增补班三登记入档）：
  Ordinal_504 = strtok_s 形态状态机分词原语（线程安全形，非 strtok 静态态）：
    p1 = char** 扫描游标（*p1=当前位置，逐 token 前进；首调 *p1=源串），
    p2 = token 出缓冲，p3 = 缓冲容量（调用面 0x104），p4 = 分隔符集
    （" ,\\r\\t\\n" 五分隔符），p5 = 模式位（Game.dll 两调用面恒 0）。
  双断言（tag 0x57 族，与 E-0058 的 508/509 同族）：
    门 = (*p1!=0) ∧ (p2!=0 ∨ p3==0) ∧ (p4!=0)；违则 PUSH 0x57 调处理器退。
    （ callers 先行判空与门一致：6f322960 判 ECX/*ECX 非空、6f32a5f0 判源串。）
  stdcall 5 参 ret 0x14。

确定性：无时间戳；双跑输出 sha256 一致（UTF-8+LF）。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")  # E-0050 坑：防 CRLF/GBK
sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402

STORM = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone" / "Storm.dll"
ORDINAL = 504
E0033_VA = 0x1503b6f0

# 体首固定字节模式（断言门全段；末字节 e8=CALL rel32 首字节）。
HEAD = bytes.fromhex(
    "558bec"                      # PUSH EBP; MOV EBP,ESP
    "83ec14"                      # SUB ESP,0x14
    "5356"                        # PUSH EBX; PUSH ESI
    "8b7508"                      # MOV ESI,[EBP+8]     p1=state(char**)
    "8b0e"                        # MOV ECX,[ESI]       *p1
    "f7d91bc9"                    # NEG ECX; SBB ECX,ECX
    "837d0c00"                    # CMP [EBP+0xC],0     p2
    "750a"                        # JNE +0xA
    "837d1000"                    # CMP [EBP+0x10],0    p3
    "7404"                        # JE +4
    "33d2"                        # XOR EDX,EDX
    "eb03"                        # JMP +3
    "83caff"                      # OR EDX,-1
    "8b5d14"                      # MOV EBX,[EBP+0x14]  p4=delims
    "8bc3f7d81bc0"                # MOV EAX,EBX; NEG EAX; SBB EAX,EAX
    "23c2"                        # AND EAX,EDX
    "85c1"                        # TEST ECX,EAX
    "750f"                        # JNE +0xF → 主循环
    "6a57"                        # PUSH 0x57           断言 tag
    "e8"                          # CALL rel32（目标=0x57 断言处理器族）
)
EARLY_RET = bytes.fromhex("5e5b8be55dc21400")  # POP ESI/EBX; LEAVE; RET 0x14


def fail(msg: str) -> None:
    sys.stderr.write("FAIL " + msg + "\n")
    raise SystemExit(1)


def main() -> None:
    out = []
    w = out.append
    pe = Pe(STORM)
    if pe.image_base != 0x15000000:
        fail("image base 漂移 %#x" % pe.image_base)
    ex = pe.exports()
    if ex is None or ORDINAL not in ex["table"]:
        fail("导出表无 504")
    rva, _name = ex["table"][ORDINAL]
    if pe.image_base + rva != E0033_VA:
        fail("VA 与 e0033 不符 %#x" % (pe.image_base + rva))
    w("Ordinal_504 VA %#x（导出表=e0033 摘要对合）" % E0033_VA)

    body = pe.data[pe.off(rva):pe.off(rva) + 96]
    if not body.startswith(HEAD):
        fail("体首字节模式不符（语料漂移？）")
    w("体首 %dB 固定模式逐位对合（断言门解码）" % len(HEAD))
    w("  ESI = p1（char** 状态）；ECX = *p1 != 0 ? -1 : 0")
    w("  EDX = (p2 != 0 或 p3 == 0) ? -1 : 0")
    w("  EAX = p4 != 0 ? -1 : 0；TEST ECX,(EAX&EDX) → 零即断言退")
    w("  → 正常路条件 = (*p1 != 0) ∧ (p2 != 0 ∨ p3 == 0) ∧ (p4 != 0)")

    # CALL rel32（e8=HEAD 末字节；rel32 紧随）→ 断言处理器目标（0x57 族）。
    rel = struct.unpack_from("<i", body, len(HEAD))[0]
    target = E0033_VA + len(HEAD) + rel
    w("断言处理器 CALL 目标 VA %#x（tag 0x57 族，E-0058 记处理器 0x1501d7xx 带）" % target)

    # 提前退 RET 0x14 + 第二断言（TEST EBX,EBX）+ 主循环起点。
    if EARLY_RET not in body:
        fail("RET 0x14 提前退模式缺失")
    idx = body.find(bytes.fromhex("85db"))
    if idx < 0:
        fail("第二断言 TEST EBX,EBX 缺失")
    w("第二断言 @+%#x：TEST EBX,EBX（p4==0 → PUSH 0x57 调处理器退）" % idx)
    w("主循环 @+%#x 起（8A … 扫描/拷贝/前进 *p1）" % body.find(b"\x8a", idx))

    w("")
    w("结论：Ordinal_504 = strtok_s 形态状态机分词原语（非 strtok 静态态——")
    w("  状态由调用方持有：p1=char** 扫描游标（*p1=当前位置，逐 token 前进；")
    w("  首调 *p1=源串），p2=token 出缓冲，p3=容量（调用面 0x104），")
    w("  p4=分隔符集（Game.dll 两面 \" ,\\r\\t\\n\" 五分隔符），p5=模式位恒 0。")
    w("  stdcall 5 参 ret 0x14；双断言 tag 0x57（E-0058 508/509 同族）。")
    w("  E-0283 增补事实④「state/buf 双出参」收口：state=入出游标、buf=纯出参。")
    w("")
    w("适用范围：静态字节解码；运行期线程安全面未验（真机归 TR-HARNESS）。")
    text = "\n".join(out) + "\n"
    sys.stdout.write(text)
    sys.stderr.write("sha256 %s\n" % hashlib.sha256(text.encode()).hexdigest())


if __name__ == "__main__":
    main()
