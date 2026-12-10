#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313m_fhres_ev_static.py — E-0313 增补（FHRES-EV）静态取证探针（零桥 capstone 纯字节读）

残沿留四件清账（消费注记三 R121 移交四件；查库命中即引不重复取证）：
  §0 目标身份
  §1 ①闪电生成核 FUN_6f87a410 病态输入路径字节面（除法零守卫/截断助手/resize/点写/中段环出口）
     ＋resize FUN_6f0d3620 语义（符号混合比较/零释放/grow 助手 12n 字节请求）＋
     截断助手 FUN_6f7712e0 inf/NaN 支（eax=0 返回）＋生成核 E8 调用面（病态入口面界定）
  §2 ②FUN_6f87a9d0 条带体：体范围定界＋结构站钉（回调分派/[edi+0x48]=1/恒等基A·B 装卸）＋
     体内 callee 普查＋E8 调用面＋闪电记录 ctor 回调域（+0x80..+0x8c）写站普查＋
     0x6fbf16ex 全局旗与恒等对象引用普查
  §3 ③BSS 专用 RNG 六槽逐槽普查：.text imm32 站＋全镜像非 .text 站＋宿主函数定界
     （int3 padding＋序言形规则）＋宿主 caller 普查（语义归属面；已知三槽归属对拍在库证据）
  §4 ④差报接收链：FUN_6f10e820 体转录钉＋36B 载荷布局＋FUN_6f10d800 监听链（[域+0x64] 逐节点
     vt+0x20）＋姊妹派发体 0x6f10d830/0x6f10d860＋发布方普查（E8 callers 宿主定界）
用法：
  python -I evidence/parsers/probe_e0313m_fhres_ev_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313m-fhres-ev-static.txt（确定性输出，双跑同哈希）。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa: E402

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313m-fhres-ev-static.txt")

# —— 已在库事实（引用不改）：E-0322 RNG init 钉值、EV2 D/EV3 A 生成核正常路径全式、
#    EV3 B 六槽清单与 0x6fbf16a0 归属、E-0306 §选序体 0x6fbe4044 归属、E-0324 §SndDef_CalcPitch
#    0x6fbe610c pitch 消费、E-0280 emu 真 RNG 写 0x6fbe610c、E-0221 FUN_6f154d30=GetTickCount
#    IAT thunk、E-0295 §基A/B FUN_6f87a9d0 四站恒等实参、E-0254 §槽21 wrapper callers、
#    E-0333k S8.5、E-0240 K 档差报尾钩、E-0314 生命链形状。

FUN_GEN = 0x6F87A410        # 闪电几何生成核
FUN_TRUNC = 0x6F7712E0      # f32 截断助手
FUN_RESIZE = 0x6F0D3620     # 12B 元素向量 resize
FUN_GROW = 0x6F0D3560       # resize 增长助手（realloc/alloc＋拷贝）
FUN_BAND = 0x6F87A9D0       # 条带体（回调对象）
FUN_SETTER_ASL = 0x6F87B1B0 # AvgSegLen setter（band 后继函数，定界用）
FUN_CTOR = 0x6F879ED0       # 闪电记录 ctor
FUN_CREATE = 0x6F87A1F0     # 创建/装填体
FUN_PERFRAME = 0x6F87B3B0   # 每帧体
FUN_DIFFPUB = 0x6F10E820    # 差报分发（E10 下游）
FUN_LISTEN = 0x6F10D800     # 监听链走查
SLOT = {                    # 六 BSS 专用 RNG 槽（EV3 B 清单）
    "RNG_6FBE3F74": 0x6FBE3F74,
    "RNG_6FBE3F94": 0x6FBE3F94,
    "RNG_6FBE4044": 0x6FBE4044,   # 'SpRi'（E-0306 选序）
    "RNG_6FBE610C": 0x6FBE610C,   # 音频（E-0324/E-0280）
    "RNG_6FBE6DC4": 0x6FBE6DC4,
    "RNG_6FBF16A0": 0x6FBF16A0,   # 闪电（EV3 B）
}
AUX = {"RNG_6FBE404C": 0x6FBE404C, "BUF_6FBF16A8": 0x6FBF16A8, "FLAGS_6FBF16B4": 0x6FBF16B4,
       "GATE_6FBF16E8": 0x6FBF16E8, "IDENT_B_6FBF16B8": 0x6FBF16B8, "IDENT_A_6FBF16EC": 0x6FBF16EC,
       "IDENT_2_6FBF171C": 0x6FBF171C}


def main():
    img = PeImage(GAME)
    checks = []
    lines = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    def note(s):
        lines.append(s)

    def rd(va, n):
        off = img.va2off(va)
        assert off is not None, "unmapped 0x%08x" % va
        return img.data[off:off + n]

    def u32(va):
        return struct.unpack_from("<I", rd(va, 4))[0]

    def f32(va):
        return struct.unpack_from("<f", rd(va, 4))[0]

    name0, tva, tvsz, traw, trsz = img.secs[0]
    td = img.data[traw:traw + trsz]

    def pin(va, expect, note_):
        va = int(va, 16) if isinstance(va, str) else va
        b = rd(va, len(expect) // 2).hex()
        note("  [pin] 0x%08x = %s  # %s" % (va, b, note_))
        chk("pin.%08x" % va, b == expect, "%s != %s" % (b, expect))

    def e8_sites(target):
        out = []
        n = len(td) - 5
        i = 0
        while i < n:
            if td[i] == 0xE8:
                rel = struct.unpack_from("<i", td, i + 1)[0]
                if (tva + i + 5 + rel) & 0xFFFFFFFF == target:
                    out.append(tva + i)
            i += 1
        return out

    def e8_targets():
        out = set()
        n = len(td) - 5
        i = 0
        while i < n:
            if td[i] == 0xE8:
                rel = struct.unpack_from("<i", td, i + 1)[0]
                out.add((tva + i + 5 + rel) & 0xFFFFFFFF)
            i += 1
        return out

    ctset = e8_targets()

    def imm32_sites(val):
        pat = struct.pack("<I", val)
        hits = []
        i = 0
        while True:
            j = td.find(pat, i)
            if j < 0:
                break
            hits.append(tva + j)
            i = j + 1
        return hits

    def imm32_non_text(val):
        pat = struct.pack("<I", val)
        hits = []
        for _, sva, vsize, raw, rsize in img.secs[1:]:
            blob = img.data[raw:raw + rsize]
            i = 0
            while True:
                j = blob.find(pat, i)
                if j < 0:
                    break
                hits.append(sva + j)
                i = j + 1
        return hits

    def looks_prologue(b):
        if b[0:3] == b"\x55\x8b\xec" or b[0:2] == b"\x83\xec" or b[0:2] == b"\x6a\x68":
            return True
        if b[0:3] == b"\x8b\x44\x24":
            return True
        if b[0] in (0x51, 0x52, 0x53, 0x55, 0x56, 0x57):  # push ecx/edx/ebx/ebp/esi/edi 开头
            return True
        if b[0] in (0xb8, 0xb9, 0xba, 0xbe, 0xbf):  # mov e??, imm32
            return True
        if b[0] == 0xe9 or b[0] == 0xeb:
            return True
        return False

    def fn_start(station, limit=0x4000):
        """定界规则：向低地址回溯至最近 int3/ret 填充之后的序言形地址（probe_e0250e 规则收紧版：
        padding 必须成立，序言形必须成立；纯 padding 判据仅在此失败时按 padding 无序言形登记候选）。"""
        strict = None
        loose = None
        for d in range(0, limit):
            va = station - d
            off = img.va2off(va)
            if off is None or va < tva:
                break
            if d > 0 and img.data[off - 1] in (0xCC, 0xC3):
                b = img.data[off:off + 4]
                if loose is None:
                    loose = va
                if looks_prologue(b):
                    strict = va
                    break
        return strict, loose

    from capstone import Cs, CS_ARCH_X86, CS_MODE_32
    md = Cs(CS_ARCH_X86, CS_MODE_32)

    def disasm(va, maxb, maxline=400):
        off = img.va2off(va)
        code = img.data[off:off + maxb]
        out = []
        for ins in md.disasm(code, va):
            out.append((ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
            if len(out) >= maxline:
                break
        return out

    def dis_line(va, maxb, maxline=400, tag=""):
        for a, hx, mn, op in disasm(va, maxb, maxline):
            note("    0x%08x  %-20s %s %s" % (a, hx, mn, op))
        if tag:
            chk("dis.%s" % tag, True, "transcribed")

    # ---------- §0 目标身份 ----------
    note("== §0 目标身份 ==")
    ok = img.sha256 == EXPECTED_GAME_SHA256
    chk("game.sha256", ok, img.sha256)
    note("  Game.dll sha256 = %s %s" % (img.sha256, "OK" if ok else "MISMATCH"))

    # ---------- §1 ①生成核病态路径 ----------
    note("")
    note("== §1 ①闪电生成核 FUN_6f87a410 病态输入路径 ==")
    note("  1.1 除法与 n 计算（正常路径已档 EV2 D；此处只钉病态相关站）")
    pin("6f87a480", "f30f5e4718", "divss xmm0,[rec+0x18]（len÷ASL，前置零守卫＝0 站〔全函无 cmp/jcc 于 [edi+0x18]〕）")
    pin("6f87a485", "f30f580598ad956f", "addss xmm0,[0x6f95ad98]（+2.0f）")
    chk("const.6f95ad98", struct.pack("<f", f32(0x6F95AD98)).hex() == "00000040", "=[%s]=%.6f 应为 2.0f" % (struct.pack("<f", f32(0x6F95AD98)).hex(), f32(0x6F95AD98)))
    # 全函数无 [edi+0x18] 的守卫比较：线性扫 cmp/test 与 0x18 disp 的 jcc
    guard_sites = []
    for a, hx, mn, op in disasm(FUN_GEN, 0x2b0):
        if mn in ("cmp", "test") and "0x18]" in op:
            guard_sites.append(a)
    chk("gen.no_asl_guard", not guard_sites, "守卫站=%s（应空）" % ["%08x" % a for a in guard_sites])
    note("  除法前 ASL 守卫站普查（cmp/test …0x18]）＝%s ⇒ 零守卫" % ["%08x" % a for a in guard_sites])
    pin("6f87a48d", "e84e6eefff", "call FUN_6f7712e0（截断助手）")
    rel = struct.unpack_from("<i", rd(0x6F87A48E, 4))[0]
    chk("gen.trunc.target", (0x6F87A48D + 5 + rel) & 0xFFFFFFFF == FUN_TRUNC, "call 目标=0x%08x" % ((0x6F87A48D + 5 + rel) & 0xFFFFFFFF))
    pin("6f87a49d", "8d7001", "lea esi,[eax+1]（n=截断值+1，返回寄存器=EAX）")
    pin("6f87a4a0", "8d46ff", "lea eax,[esi-1]（n−1＝中段环界）")
    pin("6f87a4b0", "56", "push esi（n 作为 resize 实参）")
    pin("6f87a4b1", "89442434", "mov [esp+0x34],eax（n−1 存槽；resize stdcall ret4 后落 [esp+0x30]＝环界）")
    pin("6f87a4df", "e83c9185ff", "call FUN_6f0d3620（resize）")
    rel = struct.unpack_from("<i", rd(0x6F87A4E0, 4))[0]
    chk("gen.resize.target", (0x6F87A4DF + 5 + rel) & 0xFFFFFFFF == FUN_RESIZE, "call 目标=0x%08x" % ((0x6F87A4DF + 5 + rel) & 0xFFFFFFFF))
    pin("6f87a4e7", "8d1476", "lea edx,[esi+esi*2]（edx=3n）")
    pin("6f87a4ee", "660fd601", "movq [ecx],xmm0（pts[0]=A 前 8B；0x6f87a4ea=载入站 f30f7e07）")
    pin("6f87a4f5", "894108", "mov [ecx+8],eax（pts[0] 第 9..12B）")
    pin("6f87a500", "660fd64491f4", "movq [ecx+edx*4-0xc],xmm0（pts[n−1]=B：array+12(n−1)）")
    pin("6f87a50e", "894491fc", "mov [ecx+edx*4-4],eax（pts[n−1] 第 9..12B）")
    pin("6f87a515", "3bc7", "cmp eax,edi（eax=n−1 vs edi=1，有符号等值比较）")
    pin("6f87a517", "0f8497010000", "je 0x6f87a6b4（仅 n==2 才跳过中段环）")
    pin("6f87a6aa", "3b7c2430", "cmp edi,[esp+0x30]（环出口：i==n−1，有符号等值）")
    pin("6f87a6ae", "0f856cfeffff", "jne 0x6f87a520（不等继续环）")
    pin("6f87a6ba", "c20400", "ret 4")
    note("  1.2 resize FUN_6f0d3620 语义")
    pin("6f0d362a", "3b7e04", "cmp edi,[vec+4]（新计数 vs cap，有符号）")
    pin("6f0d362d", "0f8422010000", "je 0x6f0d3755（相等→无操作直达尾）")
    pin("6f0d3633", "85ff", "test edi,edi")
    pin("6f0d3635", "752f", "jne 0x6f0d3666（非零→增长路径；零→释放路径）")
    pin("6f0d364d", "c70600000000", "释放路径：[vec]=0")
    pin("6f0d3653", "c74604000000", "释放路径：[vec+4]=0")
    pin("6f0d365a", "c74608000000", "释放路径：[vec+8]=0（array=NULL）")
    pin("6f0d3668", "e8f3feffff", "call FUN_6f0d3560（grow 助手；push edi@6f0d3667=其 [ebp+8] 实参）")
    pin("6f0d3672", "0f83d9000000", "jae 0x6f0d3751（旧 cap≥新计数〔无符号〕→跳填充）")
    pin("6f0d371b", "3bdf", "cmp ebx,edi（尾段补环门，无符号）")
    pin("6f0d3751", "897e04", "mov [vec+4],edi（cap=新计数；count 由助手 [vec]=新计数写）")
    note("  grow 助手 FUN_6f0d3560（12×count 字节 Storm realloc）")
    pin("6f0d356f", "8d3440", "lea esi,[eax+eax*2]")
    pin("6f0d3577", "c1e602", "shl esi,2（请求字节=12×count，32 位回绕）")
    pin("6f0d357f", "8907", "mov [vec],eax（count=新计数先写）")
    rel = struct.unpack_from("<i", rd(0x6F0D3582, 4))[0]
    tgt = (0x6F0D3581 + 5 + rel) & 0xFFFFFFFF
    chk("grow.realloc.target", tgt == 0x6F12062E, "call 0x%08x（Storm!#405 realloc thunk）" % tgt)
    rel = struct.unpack_from("<i", rd(0x6F0D3597, 4))[0]
    tgt = (0x6F0D3596 + 5 + rel) & 0xFFFFFFFF
    chk("grow.alloc.target", tgt == 0x6F120628, "call 0x%08x（Storm!#404 alloc thunk）" % tgt)
    note("  1.3 截断助手 FUN_6f7712e0 inf/NaN 支")
    pin("6f7712e0", "b901000000", "mov ecx,1（截断模式）")
    pin("6f77130f", "25ffffff7f", "and eax,0x7fffffff（指数分类）")
    pin("6f771314", "3d0000807f", "cmp eax,0x7f800000")
    pin("6f771319", "0f834c010000", "jae 0x6f77146b（inf/NaN 支）")
    note("  inf/NaN 支转录：")
    dis_line(0x6F77146B, 0x12, tag="trunc_nonfinite")
    pin("6f771475", "33c0", "xor eax,eax（返回 EAX=0！）")
    pin("6f771477", "ba00000080", "mov edx,0x80000000")
    note("  ⇒ 生成核 n=eax+1：len 非有限（inf/NaN）或 len÷ASL 非有限（ASL=0 等）时截断支返 EAX=0 ⇒ n=1")
    note("  （EXCEPTION 站 0x6f7714b6＝E-0313 EV3 在档 SITE_ROUND_EXC 引用不改）")
    note("  1.4 n 类别→引擎走向矩阵（字节面归纳；emu 侧 e0313m-fhres-ev-emu.txt 执行台向量）")
    note("    A 类 n==1（截断∈{0,1}：含 ASL=0→±inf/NaN、非有限 len、−1<len÷ASL<1）：")
    note("      resize(1)→pts[0]=A→pts[n−1]=pts[0]=B 覆写→中段环门 n−1=0≠1 进入→")
    note("      出口 cmp i,n−1=0 对自增 i 永不成立（模 2^32 回绕前）＝无界环；")
    note("      每轮 3 次 RNG 步进＋12B 点写（array+12i 前进越界）＝越界写推进域")
    note("    B 类 n<=0（截断<=−1）：n=0→resize 零释放路径（array=NULL）→pts[0]=A→[NULL] 写＝零页写域；")
    note("      n<0→grow 助手 12n 回绕请求→分配失败支（array=NULL）→填充环自 array 前进零写＝越界域")
    note("    C 类 n>=2 正常：EV2 D/T3 在档（本窗不改）")
    note("  1.5 生成核 E8 调用面（病态入口面界定）")
    gen_callers = e8_sites(FUN_GEN)
    note("  callers = %s" % ["0x%08x" % c for c in gen_callers])
    chk("gen.callers", gen_callers == [0x6F87B40C, 0x6F87B5A6], "恰两站＝每帧体重生成站＋缓冲二次生成站")
    note("  ⇒ ASL 源＝SLK AvgSegLen 入记录（E5/D1 在档）＋FUN_6f87b1b0 setter；病态 ASL 经创建体置脏")
    note("    →首帧重生成站 0x6f87b40c 进入生成核（创建体自身不直调生成核＝caller 面佐证）")

    # ---------- §2 ②条带体 FUN_6f87a9d0 ----------
    note("")
    note("== §2 ②FUN_6f87a9d0 条带体归属 ==")
    note("  2.1 体范围定界")
    start_s, start_l = fn_start(FUN_SETTER_ASL + 1)
    band_end = FUN_SETTER_ASL  # 后继函数起点（padding 证实在下）
    off = img.va2off(FUN_SETTER_ASL)
    chk("band.next_pad", img.data[off - 1] == 0xCC and img.data[off:off + 3] == b"\x55\x8b\xec",
        "0x6f87b1b0 前字节=%02x 头=%s" % (img.data[off - 1], img.data[off:off + 3].hex()))
    note("  体范围候选 = [0x6f87a9d0, 0x6f87b1b0) = %d B；后继 0x6f87b1b0=AvgSegLen setter（EV3 A 在档）" % (FUN_SETTER_ASL - FUN_BAND))
    # 单一 E8 caller 站 0x6f87b120 宿主定界
    b120_s, b120_l = fn_start(0x6F87B120)
    note("  E8 caller 站 0x6f87b120 宿主回溯＝strict 0x%08x / loose 0x%08x" % (b120_s or 0, b120_l or 0))
    callers = e8_sites(FUN_BAND)
    note("  2.2 E8 调用面：callers(FUN_6f87a9d0) = %s" % ["0x%08x" % c for c in callers])
    chk("band.callers", callers == [0x6F87B120], "恰一站 0x6f87b120")
    off = img.va2off(0x6F87B120)
    chk("band.b120_inband", FUN_BAND <= 0x6F87B120 < FUN_SETTER_ASL and img.data[off - 1] != 0xCC,
        "站位于体内部（prevbyte=%02x＝体内自调形；体尾段再入）" % img.data[off - 1])
    note("  2.3 体内非 .text imm32 引用与体尾段转录")
    note("  体尾段 0x6f87b0e3..0x6f87b1b0 转录：")
    dis_line(0x6F87B0E3, FUN_SETTER_ASL - 0x6F87B0E3, tag="band_tail")
    note("  2.4 结构站钉")
    pin("6f87a9e1", "8bb784000000", "mov esi,[edi+0x84]（回调函数指针域）")
    pin("6f87a9e7", "85f6", "test esi,esi")
    pin("6f87a9e9", "745e", "je 0x6f87aa49（回调空→跳过分派直达全局门）")
    pin("6f87a9f6", "8b8f88000000", "mov ecx,[edi+0x88]（回调 ctx 域）")
    pin("6f87aa1d", "ffd6", "call esi（回调分派：ecx=ctx，edx/栈=端点出参缓冲）")
    pin("6f87aa29", "660fd607", "movq [edi],xmm0（变换后端点写回 [rec..+8））")
    pin("6f87aa3a", "660fd6470c", "movq [edi+0xc],xmm0（写回 [rec+0xc..+14））")
    pin("6f87aa42", "c7474801000000", "mov dword [edi+0x48],1（脏位=1，与闪电记录 +0x48 域同址）")
    pin("6f87aa49", "a1e816bf6f", "mov eax,[0x6fbf16e8]（全局门旗）")
    rel = struct.unpack_from("<i", rd(0x6F87ABB8, 4))[0]
    tgt = (0x6F87ABB7 + 5 + rel) & 0xFFFFFFFF
    chk("band.slot21_entry", tgt == 0x6F0E39E0, "0x6f87abb7 call=0x%08x（槽21 wrapper，E-0254 在档）" % tgt)
    rel = struct.unpack_from("<i", rd(0x6F87ABC2, 4))[0]
    tgt = (0x6F87ABC1 + 5 + rel) & 0xFFFFFFFF
    chk("band.basewr_entry", tgt == 0x6F0E3970, "0x6f87abc1 call=0x%08x（基A写 thunk，E-0333k S4.9 在档）" % tgt)
    rel = struct.unpack_from("<i", rd(0x6F87B0DA, 4))[0]
    tgt = (0x6F87B0D9 + 5 + rel) & 0xFFFFFFFF
    chk("band.slot21_exit", tgt == 0x6F0E39E0, "0x6f87b0d9 call=0x%08x（收尾槽21 wrapper）" % tgt)
    rel = struct.unpack_from("<i", rd(0x6F87B0E4, 4))[0]
    tgt = (0x6F87B0E3 + 5 + rel) & 0xFFFFFFFF
    chk("band.basewr_exit", tgt == 0x6F0E3970, "0x6f87b0e3 call=0x%08x（收尾基A写 thunk）" % tgt)
    note("  2.5 闪电记录 ctor 回调域写站普查（+0x80/+0x84/+0x88）")
    note("  ctor FUN_6f879ed0 内 [x+0x80]/[x+0x84]/[x+0x88] mov 站：")
    ctor_sites = []
    for a, hx, mn, op in disasm(FUN_CTOR, 0x320):
        if mn.startswith("mov") and ("+ 0x80]" in op or "+ 0x84]" in op or "+ 0x88]" in op or "+ 0x8c]" in op):
            ctor_sites.append((a, mn, op))
            note("    0x%08x  %s %s" % (a, mn, op))
    chk("band.ctor_zero84", any(a == 0x6F879F87 and "0x84], 0" in op for a, _, op in ctor_sites),
        "ctor 站 0x6f879f87 [rec+0x84]=0（回调域零初始化在档）")
    note("  2.5b 回调装配体（+0x84/+0x88 写者）钉与调用面")
    pin("6f87b200", "558bec8b4908", "FUN_6f87b200 头（索引式装配体）")
    pin("6f87b210", "8b0481", "mov eax,[ecx+arg*4]（按索引取记录）")
    pin("6f87b213", "89b088000000", "mov [rec+0x88],arg3（ctx）")
    pin("6f87b219", "899084000000", "mov [rec+0x84],arg2（callback）")
    pin("6f87b230", "558bec8b5508", "FUN_6f87b230 头（记录级装配体）")
    pin("6f87b238", "898184000000", "mov [this+0x84],[arg]+0（callback）")
    pin("6f87b241", "898188000000", "mov [this+0x88],[arg]+4（ctx）")
    csb200 = e8_sites(0x6F87B200)
    csb230 = e8_sites(0x6F87B230)
    note("  callers(FUN_6f87b200) = %s；callers(FUN_6f87b230) = %s" %
         (["0x%08x" % c for c in csb200], ["0x%08x" % c for c in csb230]))
    chk("band.installer_caller", csb200 == [0x6F76F5AF], "索引式装配体恰一站 0x6f76f5af（0x6f76f5xx 柄壳族邻域，SPLAT-EV §B 家族）")
    chk("band.installer230_zero", csb230 == [], "记录级装配体零 E8 直呼（表/虚候选）")
    note("  全 .text [reg+0x84] dword 写站普查（mov dword ptr [reg+0x84],… 编码族）：")
    hits84 = []
    i = 0
    while i < len(td) - 6:
        if td[i] == 0xC7 and (td[i + 1] & 0xC7) == 0x40 and td[i + 2] == 0x84 and td[i + 6] == 0x01 and td[i + 5] == 0 and td[i + 4] == 0 and td[i + 3] == 0:
            hits84.append(tva + i)  # mov dword [reg+0x84],1
        if td[i] == 0x89 and (td[i + 1] & 0xC0) == 0x80 and td[i + 2] == 0x84 and td[i + 3] == 0 and td[i + 4] == 0 and td[i + 5] == 0:
            hits84.append(tva + i)  # mov [reg+disp32=0x84],reg
        i += 1
    note("    站集 = %s" % ["0x%08x" % h for h in hits84])
    note("  2.6 全局门旗与恒等对象引用普查")
    for k, va in (("GATE_6FBF16E8", AUX["GATE_6FBF16E8"]), ("IDENT_B_6FBF16B8", AUX["IDENT_B_6FBF16B8"]),
                  ("IDENT_A_6FBF16EC", AUX["IDENT_A_6FBF16EC"]), ("IDENT_2_6FBF171C", AUX["IDENT_2_6FBF171C"])):
        s = imm32_sites(va)
        note("    %s 0x%08x：.text imm32 %d 站 %s；非 .text %d 站" %
             (k, va, len(s), " ".join("%08x" % x for x in s), len(imm32_non_text(va))))
    note("  2.7 体内 callee 普查（E8 目标去重序）")
    callees = []
    for a, hx, mn, op in disasm(FUN_BAND, FUN_SETTER_ASL - FUN_BAND):
        if mn == "call" and op.startswith("0x"):
            t = int(op, 16)
            if t not in callees:
                callees.append(t)
    note("    callees = %s" % ["0x%08x" % c for c in callees])
    chk("band.callee_slot_pair", 0x6F0E39E0 in callees and 0x6F0E3970 in callees, "槽21 wrapper＋基A写 thunk 在集（E-0295/E-0254 对合）")

    # ---------- §3 ③六槽逐槽普查 ----------
    note("")
    note("== §3 ③BSS 专用 RNG 六槽逐槽普查（.text imm32 全扫＋全镜像非 .text＋宿主定界＋caller 普查） ==")

    def host_of(station):
        s, l = fn_start(station)
        return s or l, s is not None

    def caller_hosts(fn_start_va, cap_hosts=8, cap_stations=12):
        cs = e8_sites(fn_start_va)
        hosts = []
        seen = set()
        for c in cs:
            h, strict = host_of(c)
            key = h
            if key not in seen:
                seen.add(key)
                hosts.append((h, strict))
            if len(hosts) >= cap_hosts:
                break
        return cs[:cap_stations], hosts

    for k in ["RNG_6FBE3F74", "RNG_6FBE3F94", "RNG_6FBE4044", "RNG_6FBE610C", "RNG_6FBE6DC4", "RNG_6FBF16A0"]:
        va = SLOT[k]
        st = imm32_sites(va)
        nt = imm32_non_text(va)
        note("  -- %s 0x%08x：.text imm32 %d 站 %s；非 .text %d 站%s" %
             (k, va, len(st), " ".join("%08x" % x for x in st), len(nt),
              "（%s）" % " ".join("%08x" % x for x in nt) if nt else ""))
        hosts = []
        for x in st:
            h, strict = host_of(x)
            if h not in [a for a, _ in hosts]:
                hosts.append((h, strict))
        note("     宿主函数（padding+序言规则；fallback 记 loose）：" +
             "；".join("0x%08x%s" % (h, "" if strict else "〔loose〕") for h, strict in hosts))
        for h, _ in hosts:
            note("     宿主 0x%08x 头 8B = %s" % (h, rd(h, 8).hex()))
            cs2, hs2 = caller_hosts(h)
            note("       E8 callers %d 站%s" % (len(e8_sites(h)),
                 "；宿主级（去重）＝" + "；".join("0x%08x%s" % (hh, "" if stt else "〔loose〕") for hh, stt in hs2) if hs2 else "（零直呼＝表/虚面）"))
            if cs2:
                note("       站样 %s" % " ".join("%08x" % c for c in cs2))

    # 已知归属对拍（引用在库证据，不重取证）
    st16 = imm32_sites(SLOT["RNG_6FBF16A0"])
    chk("slot.16a0.stations", st16 == [0x6F019203, 0x6F87A521, 0x6F87A55F, 0x6F87A5A3],
        "0x6fbf16a0 恰 4 站＝EV3 B 在档（播种 0x6f019203＋生成核三步进）")
    hosts4044 = [host_of(x)[0] for x in imm32_sites(SLOT["RNG_6FBE4044"])]
    chk("slot.4044.hosts", 0x6F1A2F40 in hosts4044, "0x6fbe4044 消费宿主含 0x6f1a2f40＝E-0306 选序体对拍")
    hosts610 = [host_of(x)[0] for x in imm32_sites(SLOT["RNG_6FBE610C"])]
    chk("slot.610c.wrapper", 0x6F324BE8 in hosts610, "0x6fbe610c 消费宿主含 0x6f324be8 小包装（E-0324 SndDef_CalcPitch 0x6f324bd0 的被调形）")
    genhosts = [host_of(x)[0] for x in (0x6F87A521, 0x6F87A55F, 0x6F87A5A3)]
    chk("slot.16a0.gen", all(h == FUN_GEN for h in genhosts), "三步进站宿主＝FUN_GEN")
    note("  再播种站 0x6f339e8e（seed=FUN_6f154d30()＝GetTickCount，任务书引 E-0221）宿主窗转录：")
    dis_line(0x6F339E70, 0x40, tag="reseed_6f339e8e")
    rel = struct.unpack_from("<i", rd(0x6F339E8F, 4))[0]
    tgt = (0x6F339E8E + 5 + rel) & 0xFFFFFFFF
    chk("reseed.init.target", tgt == 0x6F1AE7E0, "call 0x%08x＝FUN_6f1ae7e0 rng_init" % tgt)
    note("  播种态：0x6f339e8a=mov ecx,0x6fbe610c；其 seed 实参来自宿主 FUN_6f339df0 内 GetTickCount 链（上窗转录）")
    note("  3.1 零直呼宿主 E9 尾跳别名＋未知域宿主一跳上游与 callee 普查")
    e9_sites_of = {}
    n = len(td) - 5
    i = 0
    while i < n:
        if td[i] == 0xE9:
            rel = struct.unpack_from("<i", td, i + 1)[0]
            t = (tva + i + 5 + rel) & 0xFFFFFFFF
            e9_sites_of.setdefault(t, []).append(tva + i)
        i += 1

    def callee_list(fn_start_va, cap=16):
        out = []
        for a, hx, mn, op in disasm(fn_start_va, 0x900):
            if mn == "call" and op.startswith("0x"):
                t = int(op, 16)
                if t not in out:
                    out.append(t)
                if len(out) >= cap:
                    break
        return out

    for h, why in ((0x6F324BE8, "610c 小包装"), (0x6F6737F2, "610c CUnit 域小包装"), (0x6F1993D0, "3f74 槽步进包装")):
        es = e9_sites_of.get(h, [])
        note("    E9 尾跳宿主 0x%08x（%s）＝%s" % (h, why, ["0x%08x" % e for e in es] if es else "零 E9 尾跳（纯表/虚面或独立函数）"))
    for h, why in ((0x6F1985F0, "3f74 分布辅助一"), (0x6F198CF0, "3f74 分布辅助二"), (0x6F19D9C0, "3f94 消费体"),
                   (0x6F3324D0, "610c 音频消费一"), (0x6F332830, "610c 音频消费二"), (0x6F33B540, "610c 音频消费三"),
                   (0x6F382140, "6dc4 消费体"), (0x6F339DF0, "610c 再播种宿主")):
        cs = e8_sites(h)
        hs = []
        seen = set()
        for c in cs:
            hh, _ = host_of(c)
            if hh not in seen:
                seen.add(hh)
                hs.append(hh)
        note("    上游 0x%08x（%s）：E8 callers %d 站，宿主级 %s" %
             (h, why, len(cs), "；".join("0x%08x" % x for x in hs) if hs else "（零直呼）"))
        note("      callee 前 %d = %s" % (16, " ".join("%08x" % c for c in callee_list(h))))
    note("    一跳上游再上跳（归属深化）：")
    for h in (0x6F1991A0, 0x6F19F360, 0x6F19F390, 0x6F349FA0, 0x6F326830, 0x6F339550):
        cs = e8_sites(h)
        hs = []
        seen = set()
        for c in cs:
            hh, _ = host_of(c)
            if hh not in seen:
                seen.add(hh)
                hs.append(hh)
        note("      0x%08x：callers %d 站 %s；宿主级 %s" %
             (h, len(cs), " ".join("%08x" % c for c in cs[:6]),
              "；".join("0x%08x" % x for x in hs[:6]) if hs else "（零直呼）"))

    # ---------- §4 ④差报接收链 ----------
    note("")
    note("== §4 ④E10 差报接收链 FUN_6f10e820 体级＋下游 ==")
    note("  4.1 FUN_6f10e820 全体转录（160 B）")
    dis_line(FUN_DIFFPUB, FUN_LISTEN + 0x30 - FUN_DIFFPUB, tag="diffpub_full")
    pin("6f10e826", "a174a7b66f", "cookie [0x6fb6a774]")
    pin("6f10e830", "f6414f01", "test byte [域+0x4f],1（域旗 bit0 门）")
    pin("6f10e834", "8b5510", "mov edx,[ebp+0x10]（第三参）")
    pin("6f10e837", "7573", "jne 0x6f10e8ac（旗置位→跳过全分发）")
    pin("6f10e83c", "c745d06f72705e", "载荷[0]=0x5e70726f")
    pin("6f10e843", "c745d46c657260", "载荷[1]=0x6072656c")
    pin("6f10e84a", "c745d8646c7260", "载荷[2]=0x60726c64")
    pin("6f10e853", "8945e0", "载荷[4]=*[ebp+8]（旧值 bits，解引用）")
    pin("6f10e859", "894ddc", "载荷[3]=ecx（域指针）")
    pin("6f10e86c", "8945e4", "载荷[5]=*[ebp+0xc]（新值 bits，解引用）")
    pin("6f10e884", "85d2", "test edx,edx（定向监听者门）")
    pin("6f10e886", "741b", "je 0x6f10e8a3（零→域监听链）")
    pin("6f10e88a", "8d4dd0", "lea ecx,[ebp-0x30]（&载荷）")
    pin("6f10e890", "ff5020", "call [eax+0x20]（定向：edx 对象 vt+0x20(载荷&)）")
    rel = struct.unpack_from("<i", rd(0x6F10E8A8, 4))[0]
    tgt = (0x6F10E8A7 + 5 + rel) & 0xFFFFFFFF
    chk("diffpub.listen.target", tgt == FUN_LISTEN, "call 0x%08x＝FUN_6f10d800（ecx=域，栈=&载荷）" % tgt)
    note("  载荷写域 = [ebp-0x30..-0x8] 共 11 dword = 40 B（e0240 dump 记 36B＝消费侧读取域待 emu 捕获定谳）")
    note("  4.2 监听链走查 FUN_6f10d800 全体转录（48 B）")
    dis_line(FUN_LISTEN, 0x30, tag="listener_full")
    pin("6f10d804", "8b7164", "mov esi,[域+0x64]（监听者链头）")
    pin("6f10d810", "8b4e08", "mov ecx,[节点+8]（监听者对象）")
    pin("6f10d816", "ff5020", "call [eax+0x20]（vt+0x20(载荷&)）")
    pin("6f10d819", "8b7604", "mov esi,[节点+4]（next）")
    note("  4.3 姊妹派发体（同为域方法族）：0x6f10d830（节点对象 +0x30 内包装再调 vt+0x20）、0x6f10d860（[域+0x54] 链）")
    note("  0x6f10d830 头 8B=%s；0x6f10d860 头 8B=%s；两者 E8 直呼站各 %d/%d（虚面/表驱动）" %
         (rd(0x6F10D830, 8).hex(), rd(0x6F10D860, 8).hex(), len(e8_sites(0x6F10D830)), len(e8_sites(0x6F10D860))))
    note("  4.4 发布方普查")
    for fn, label in ((FUN_DIFFPUB, "FUN_6f10e820"), (FUN_LISTEN, "FUN_6f10d800")):
        cs = e8_sites(fn)
        note("  callers(%s) = %s" % (label, " ".join("%08x" % c for c in cs)))
        for c in cs:
            h, strict = host_of(c)
            note("    站 0x%08x ∈ 0x%08x%s 头 %s" % (c, h or 0, "" if strict else "〔loose〕", rd(h, 8).hex() if h else "?"))
    note("  ⇒ 发布面（E8 直呼）＝域写核族 0x6f10exxx 两函数（含 EV3 E 在档 FUN_6f10e2c0 链）；")
    note("    监听链另有直呼站（0x6f10d63f/0x6f10e802/0x6f11df0d 宿主见上行）＝域销毁/旁路发布形")

    # ---------- 汇总 ----------
    npass = sum(1 for _, ok2, _ in checks if ok2)
    note("")
    note("== 汇总 ==")
    note("PASS %d/%d" % (npass, len(checks)))
    for n2, ok2, d2 in checks:
        if not ok2:
            note("[FAIL] %s %s" % (n2, d2))
    head = "E-0313 增补（FHRES-EV）静态探针 evidence/parsers/probe_e0313m_fhres_ev_static.py\n"
    head += "探针 sha256 %s\n目标 Game.dll sha256 %s\n\n" % (
        hashlib.sha256(open(os.path.abspath(__file__), "rb").read()).hexdigest(), img.sha256)
    out = head + "\n".join(lines) + "\n"
    if "--write" in sys.argv:
        if npass != len(checks):
            print("SELF-CHECK FAILED (%d/%d) — 不写入" % (npass, len(checks)))
            for n2, ok2, d2 in checks:
                if not ok2:
                    print("  [FAIL] %s %s" % (n2, d2))
            sys.exit(1)
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(out)
        print("WROTE %s (%d B) PASS %d/%d" % (SUMMARY_OUT, len(out.encode("utf-8")), npass, len(checks)))
    else:
        print(out)
        print("PASS %d/%d" % (npass, len(checks)))


if __name__ == "__main__":
    main()
