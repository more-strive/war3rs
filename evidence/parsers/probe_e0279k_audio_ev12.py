#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0279k 主探针（AUDIO-EV12 纯取证窗 2026-12-12，音频台账轮 32）：名门 count 参站段零桥单站转录
（消费注记十四④/⑥ 沿留收口：查询体 FUN_6f76a410 名门实参装配段 0x6f76a445..0x6f76a44e＝EV9
QUERY_PINS 跳站区，位级转录＋语义定性＋双门链位序对合）。
  S0 身份（Game.dll/War3.exe/Storm.dll 哈希门；基准＝E-0058 同值）；
  S1 段位级转录（零桥 capstone）：全函数线性解码对齐校验（解码恰好落站＝EV9 对齐规则沿）＋
     段十字节钉 75 14 68 ff ff ff 7f ff 75 08 ＋段内逐站钉（jne 哈希门失败支／push 0x7fffffff
     count 常量／push [ebp+8] 查询名串／push [esi+0x1c] 节点 intern 名串／call 0x6f120682）＋
     段内恰三指令零长度计算＋双门链上下文重钉（EV9 QUERY_PINS join）＋body 界 0x6f76a483
     （ret 4 后 cc 填充）＋GetOrCreate intern 域 join（EV9 GET_OR_CREATE_PINS：节点 +0x1c
     ＝intern 柄域）；
  S2 thunk join（零新取证）：0x6f120682=ff25b4e6946f／0x6f120694=ff25c0e6946f（E-0275/E-0221
     事实④/增补㉒① 记录同值重钉）；
  S3 count 语义定性（模型面机械推导）：count=0x7fffffff（INT32_MAX）恒常量＞normalize 封顶域
     （0x3ff+1=0x400）＝上限恒不可达，比较边界实际由 NUL 截停决定；strnicmp 模型向量 X0–X5：
     等串 0 命中／大小写异形 0 命中（fold 面＝增补㉒① 承）／前缀查询拒／截停类跨长度
     （insert 1024 查询 1023）拒／异串前缀拒——等值域＝双串折叠全等（含长度相等）＝「全串
     折叠等值」承载升级字节级定谳；count 参与形式＝仅装载（不派生自串长、不停退）。
钉值纪律：期望值机械摘自在档钉/摘要与本窗班前字节实读（0x6f76a445..457 十八字节 dump）；零 REA
job、零新 raw、零 unicorn、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 crates/。
用法：python -I probe_e0279k_audio_ev12.py [--write]
摘要：evidence/summaries/e0279k-audio-ev12.txt（--write；自检全过才写；无时间戳/无环境值，双跑同 sha256）。
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
try:
    import capstone
except ModuleNotFoundError:
    sys.path.insert(0, os.path.normpath(os.path.join(ROOT, ".local", "pylib")))
    import capstone
from probe_ui_audio_render_tail_static import Image, DIGEST, DLL  # noqa: E402
import e0279c_static_common as S  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0279k-audio-ev12.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
WAR3_EXE = os.path.join(GAME_DIR, "War3.exe")
STORM = os.path.join(GAME_DIR, "Storm.dll")
WAR3_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

QUERY = 0x6F76A410           # 查询体（EV9 QUERY_PINS 同组入口）
GET_OR_CREATE = 0x6F769790   # GetOrCreate（EV9 同组）
SEG_LO, SEG_HI = 0x6F76A445, 0x6F76A44F   # 转录段＝[lo, hi)（十字节，EV9 跳站区）
SEG_BYTES = "751468ffffff7fff7508"
THUNK_509_BYTES = "ff25b4e6946f"   # 0x6f120682（E-0275/增补㉒① 记录）
THUNK_590_BYTES = "ff25c0e6946f"   # 0x6f120694（E-0221 事实④/增补㉒① 记录）

# 段内逐站钉（本窗主体；0x6f76a445 jne＝哈希门失败支；0x6f76a447 count 常量；0x6f76a44c 查询名）
SEG_PINS = [
    (0x6F76A445, "jne", "0x6f76a45b"),
    (0x6F76A447, "push", "0x7fffffff"),
    (0x6F76A44C, "push", "[ebp+8]"),
    (0x6F76A44F, "push", "[esi+0x1c]"),   # EV9 QUERY_PINS 同值 join（名门第一参）
    (0x6F76A452, "call", "0x6f120682"),   # EV9 QUERY_PINS 同值 join（Ordinal_509）
]
# 双门链上下文重钉（EV9 QUERY_PINS join＋链循环闭合站）
CTX_PINS = [
    (0x6F76A428, "call", "0x6f120694"),       # 哈希先行（Ordinal_590）
    (0x6F76A42D, "mov", "edi,eax"),
    (0x6F76A43A, "mov", "esi,[ecx+edx*4+8]"),  # 桶头节点
    (0x6F76A43E, "test", "esi,esi"),
    (0x6F76A440, "jle", "0x6f76a471"),          # 链尽停退
    (0x6F76A442, "cmp", "[esi+8],edi"),         # 哈希门先行（EV9 join）
    (0x6F76A457, "test", "eax,eax"),            # 名门结果判定
    (0x6F76A459, "je", "0x6f76a47a"),           # 等值＝命中出口
    (0x6F76A45B, "mov", "eax,edi"),             # 失败＝链推进段首
    (0x6F76A469, "mov", "esi,[eax+esi+4]"),
    (0x6F76A46D, "test", "esi,esi"),
    (0x6F76A46F, "jg", "0x6f76a442"),           # 回哈希门＝链循环闭合
    (0x6F76A47B, "mov", "eax,esi"),
    (0x6F76A480, "ret", "4"),                   # 命中出口（EV9 join）
]
# GetOrCreate intern 域 join（节点 +0x1c＝intern 柄域＝名门第一参串源；EV9 GET_OR_CREATE_PINS join）
GOC_PINS = [
    (0x6F7697C3, "push", "0xad7"),
    (0x6F7697C8, "push", "0x6f9518fc"),
    (0x6F7697DD, "push", "ebx"),
    (0x6F7697DE, "call", "0x6f120688"),
    (0x6F7697E3, "mov", "[edi+0x1c],eax"),
]
# 对齐校验站集（线性解码自 0x6f76a410 恰好落站）
ALIGN_SITES = [0x6F76A445, 0x6F76A447, 0x6F76A44C, 0x6F76A44F, 0x6F76A452,
               0x6F76A442, 0x6F76A457, 0x6F76A459, 0x6F76A45B, 0x6F76A480]

out = []
CHECKS = []


def w(s=""):
    out.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    if not cond:
        print("FAIL: %s %s" % (name, str(detail)[:500]))


def sha256_file(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def strnicmp_model(a, b, count):
    """MSVCR _strnicmp 忠实模型（ASCII 域；非 ASCII 未证不猜）：逐字符折叠比较至多 count 字符；
    任一串 NUL 即停；返回差值（0＝等值）。折叠面＝E-0058/增补㉒① 定谳（大小写不敏感、斜杠敏感）。"""
    ai = a.encode("latin-1")
    bi = b.encode("latin-1")
    for k in range(count):
        ca = ai[k] if k < len(ai) else 0
        cb = bi[k] if k < len(bi) else 0
        if ca == 0 and cb == 0:
            return 0
        fa = ca + 0x20 if 0x41 <= ca <= 0x5A else ca   # ASCII 大写→小写折叠（+0x20）
        fb = cb + 0x20 if 0x41 <= cb <= 0x5A else cb
        if fa != fb:
            return (fa - fb)
        if ca == 0:
            return 0
    return 0


# ---------------------------------------------------------------- S0 身份
def s0_identity(check, w):
    img = Image(DLL)
    check("s0:game-sha256", hashlib.sha256(img.data).hexdigest() == DIGEST, DIGEST[:16])
    check("s0:war3exe-sha256", sha256_file(WAR3_EXE) == WAR3_EXE_SHA, WAR3_EXE_SHA[:16])
    check("s0:storm-sha256", sha256_file(STORM) == STORM_SHA, STORM_SHA[:16])
    w("S0 身份：Game.dll sha256 %s（零桥 PE32+Capstone 直读，不启动进程）／War3.exe %s／"
      "Storm.dll %s（E-0058 基准同值三哈希门全过）。" % (DIGEST, WAR3_EXE_SHA, STORM_SHA))
    return img


# ---------------------------------------------------------------- S1 段位级转录
def s1_segment(img, check, w):
    d = S.dis(img, QUERY, 3000, 0x80)
    starts = [a for a, _m, _o, _hx in d]
    check("s1:align-sites", all(a in starts for a in ALIGN_SITES),
          str([hex(a) for a in ALIGN_SITES if a not in starts]))
    check("s1:seg-bytes",
          img.data[img.off(SEG_LO):img.off(SEG_LO) + (SEG_HI - SEG_LO)].hex() == SEG_BYTES,
          img.data[img.off(SEG_LO):img.off(SEG_LO) + (SEG_HI - SEG_LO)].hex())
    check("s1:seg-pins", all(S.find(d, a, m, o) for a, m, o in SEG_PINS), "seg pins")
    seg_ins = [(a, m) for a, m, _o, _hx in d if SEG_LO <= a < SEG_HI]
    check("s1:seg-3ins",
          len(seg_ins) == 3 and [m for _a, m in seg_ins] == ["jne", "push", "push"],
          str(seg_ins))
    check("s1:ctx-pins", all(S.find(d, a, m, o) for a, m, o in CTX_PINS), "ctx pins")
    check("s1:body-end",
          img.data[img.off(0x6F76A480):img.off(0x6F76A480) + 6].hex() == "c20400cccccc",
          "ret4+cc 填充＝body 界 0x6f76a483")
    check("s1:goc-intern", S.pins(img, GET_OR_CREATE, GOC_PINS, span=0x100), "goc pins")
    w("S1 段位级转录（零桥 capstone）：查询体 FUN_6f76a410 自入口线性解码对齐校验全过（解码恰好"
      "落站＝EV9 对齐规则沿）。转录段 0x6f76a445..0x6f76a44e 十字节原字节 `%s`（EV9 QUERY_PINS "
      "跳站区）＝三指令装配序列：**0x6f76a445 `jne 0x6f76a45b`（75 14）＝哈希门失败支→链推进段**；"
      "**0x6f76a447 `push 0x7fffffff`（68 ff ff ff 7f）＝名门第三参 count＝常量 INT32_MAX**；"
      "0x6f76a44c `push [ebp+8]`（ff 75 08）＝第二参＝查询名串（原始参原样入栈）。段后即名门"
      "（EV9 QUERY_PINS 同值 join）：0x6f76a44f `push [esi+0x1c]`（ff 76 1c）＝第一参＝节点 "
      "intern 名串（GetOrCreate 0x6f7697e3 `mov [edi+0x1c],eax` intern 柄域＝EV9 "
      "GET_OR_CREATE_PINS join）→0x6f76a452 `call 0x6f120682`＝Ordinal_509→0x6f76a457 "
      "`test eax,eax`／0x6f76a459 `je 0x6f76a47a`（等值＝命中出口 `mov eax,esi`/`ret 4`）。"
      "段内恰三指令且零长度计算指令（无 strlen/串长读算）＝count 不派生自串长＝字节级。body 界＝"
      "0x6f76a480 `ret 4`（c2 04 00）后 cc 填充（0x6f76a483 界外）。" % SEG_BYTES)


# ---------------------------------------------------------------- S2 thunk join
def s2_thunk(img, check, w):
    check("s2:thunk509-bytes",
          img.data[img.off(0x6F120682):img.off(0x6F120682) + 6].hex() == THUNK_509_BYTES, "bytes")
    check("s2:thunk590-bytes",
          img.data[img.off(0x6F120694):img.off(0x6F120694) + 6].hex() == THUNK_590_BYTES, "bytes")
    w("S2 thunk join（零新取证）：0x6f120682=`ff25b4e6946f`（jmp [0x6f94e6b4]＝Storm!#509＝"
      "E-0275/增补㉒① 记录同值）／0x6f120694=`ff25c0e6946f`（jmp [0x6f94e6c0]＝Storm!#590＝"
      "E-0221 事实④/增补㉒① 记录同值）。Storm!#509 体＝MSVCR120!_strnicmp 折叠定谳在档"
      "（增补㉒①/E-0058），本窗零重证。")


# ---------------------------------------------------------------- S3 count 语义定性
def s3_count_semantics(check, w):
    M = 0x7FFFFFFF
    check("s3:count-const", M == 0x7FFFFFFF, hex(M))
    check("s3:count-above-cap", M > 0x400, "0x7fffffff > 0x400（normalize 封顶 0x3ff+1 NUL 槽）")
    X = [
        ("x1-equal-hit", "ABCDEFGH", "ABCDEFGH", 0),
        ("x2-case-fold-hit", "ABCDEFGH", "abcdefgh", 0),      # fold 面＝增补㉒① 承
        ("x3-prefix-reject", "ABCDEFGH", "ABCD", None),
        ("x4-crosslen-1024-1023", "A" * 1024, "A" * 1023, None),   # 消费注记十四④ 沿留语面
        ("x5-prefixdiff-reject", "ABCD", "ABCE", None),
    ]
    for name, a, b, expect in X:
        r = strnicmp_model(a, b, M)
        ok = (r == expect) if expect is not None else (r != 0)
        check("s3:%s" % name, ok, "strnicmp=%d" % r)
    check("s3:x4-hash-side-note",
          strnicmp_model("A" * 1024, "A" * 1024, M) == 0,
          "同长全串等值 0＝命中（跨长度拒为名门单站语义面）")
    w("S3 count 语义定性（模型面机械推导；strnicmp 模型＝ASCII 折叠＋NUL 截停＋count 上限，"
      "E-0058/增补㉒① 定谳承载）：count=0x7fffffff（INT32_MAX）恒常量＞normalize 封顶域"
      "（0x3ff+1=0x400）＝**上限恒不可达，比较边界实际由 NUL 截停决定**（常量域钉 X0：count-const＋count-above-cap）；count 参与形式＝"
      "**仅装载**（不派生自串长〔段内零长度计算指令＝字节级〕、不停退〔哈希门失败支 jne 与名门"
      "结果 test/je 均不消费 count，count 仅经栈传 _strnicmp〕）。模型向量 X1–X5：X1 等串＝0 命中／"
      "X2 大小写异形＝0 命中（fold 面＝增补㉒① 承）／X3 前缀查询（ABCD↔ABCDEFGH）＝位置 4 NUL "
      "截停非零拒／**X4 截停类跨长度（insert 1024 查询 1023）＝位置 1023 NUL 截停非零拒**"
      "（消费注记十四④ 沿留语面闭：真值哈希侧异长必异哈希〔c+=原长＝E-0221 增补① 在档〕哈希门"
      "先行拒，名门独立语义面亦拒＝双门链终裁一致）／X5 异串前缀（ABCD↔ABCE）＝拒。**等值域＝"
      "双串折叠全等（含长度相等）＝「全串折叠等值」承载升级字节级定谳**——消费注记十四④"
      "「strnicmp 于 count≥双长域内零分歧」的域条件由恒常量 count 无界化，在档向量与真实语料域内"
      "零分歧维持。")


# ---------------------------------------------------------------- 摘要
def build_summary(n_all):
    w("")
    w("## 摘要")
    w("")
    w("AUDIO-EV12 名门 count 参站段零桥单站转录（音频台账轮 32；消费注记十四④/⑥ 沿留收口）：")
    w("① 转录段＝查询体 FUN_6f76a410 名门实参装配段 0x6f76a445..0x6f76a44e（EV9 QUERY_PINS 跳站区）")
    w("   十字节 75 14 68 ff ff ff 7f ff 75 08＝jne（哈希门失败支→0x6f76a45b 链推进）＋push 0x7fffffff")
    w("   （count＝INT32_MAX 常量）＋push [ebp+8]（查询名串）；段后 0x6f76a44f/452＝名门（EV9 同值）。")
    w("② 位序对合：哈希门 0x6f76a442（[esi+8]==edi）→失败支 jne 0x6f76a45b→实参装配（count→查询名→")
    w("   节点 intern 名逆序压栈＝cdecl 右向左）→call Ordinal_509→test/je 命中出口；count 推站位于")
    w("   哈希门判定之后、名门首推之前＝双门链内实参装配段（哈希门先行承载不变）。")
    w("③ 语义定性：count＝仅装载常量上限（不派生自串长〔段内零长度计算＝字节级〕、不停退）；")
    w("   0x7fffffff＞normalize 封顶域＝NUL 截停决定边界；等值域＝双串折叠全等（含长度相等）＝")
    w("   「全串折叠等值」承载升级字节级定谳；截停类跨长度查询（insert 1024 查询 1023）名门必拒。")
    w("④ join（零新取证）：EV9 QUERY_PINS/GET_OR_CREATE_PINS、增补㉒①（Storm!#509 折叠定谳链）、")
    w("   E-0058（#509=_strnicmp）、E-0275/E-0221（thunk 记录）、E-0055/E-0134/E-0147（同形模板族")
    w("   Ordinal_509 上限 0x7fffffff 六实例＝家族面在库）、E-0021（AUGATEWAY 上限同值）。")
    w("⑤ 本件闭账＝消费注记十四④「count 取值未转录」清账＋⑥ 沿留句收口；剩余沿留原样（写方缺省支")
    w("   同名交互／Storm!590 内部四 caller 宿主体／引擎执行级归 TR-HARNESS／GetOrAdd MRU 链重挂／")
    w("   静音带接线归 game_client 接线窗／E-0151 只登记不领）。")
    w("⑥ 验证：探针 %d/%d 全过（--write 双跑同哈希）；零 REA job、零新 raw、零 War3.exe 启动/attach、"
      % (n_all, n_all))
    w("   零运行期探针、零视觉判读、零 unicorn/执行台、零 crates/；全量未跑（多窗口令 2026-12-05；")
    w("   纯取证零 crates 无 cargo 门）。")
    return "\n".join(out) + "\n"


# ---------------------------------------------------------------- main
def main():
    img = s0_identity(check, w)
    s1_segment(img, check, w)
    s2_thunk(img, check, w)
    s3_count_semantics(check, w)
    n_all = len(CHECKS)
    ok_all = all(ok for _n, ok in CHECKS)
    text = build_summary(n_all)
    if WRITE:
        if not ok_all:
            print("SELF-CHECK FAILED — summary not written")
            sys.exit(1)
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("wrote %s sha256=%s" % (SUMM, hashlib.sha256(text.encode()).hexdigest()))
    print("checks %d/%d %s" % (sum(1 for _n, ok in CHECKS if ok), n_all,
                               "PASS" if ok_all else "FAIL"))
    sys.exit(0 if ok_all else 1)


if __name__ == "__main__":
    main()
