#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333g_hud_ev6_static.py — E-0333 增补（HUD-EV6）字节面探针 v1（2026-12-07 HUD-EV6）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、零 War3.exe、零 crates\\。
面（EV5 未决①②③⑤⑥＋E-0209 沿留③④＋消费注记七沿留复核定谳）：
  §1 整函数钉（ctx 四体/派发链/成本槽/构造域/E-0209/FPS 源族）。
  §2 变换 ctx 构建定谳（EV5 未决③）：FUN_6f0d2370 头段四体站（expand 6f0d0a80→multiply 6f1ab770→det 6f1ad1e0→
     inverse 6f1ad3f0）＋近/远路门＋FUN_6f0d3370 逆阵薄壳＋FUN_6f1ad140 六项式助手＋FUN_6f1ad1e0 行列式三调＋
     FUN_6f1ac280 伴随矩阵构建＋FUN_6f1ad3f0=伴随×1.0/k＋FUN_6f1abac0 矩阵×标量拷贝（查库命中即引：6f0d0a80=E-0303、
     6f1ab770=E-0300 增补八、6f1abb40=EV5 E5 在档）。
  §3 Draw FUN_6f3a3120 调用序转录钉（EV5 未决②升级：线索级→字节钉转录；地形图/单位点/视口贴图/悬停 ping 四段
     ＋设备态原语族 [0x6fbc5420]＋FUN_6f1ab2d0 点累积＋FUN_6f0d2370 站）。
  §4 派发链定谳（EV5 未决①补第二通道）：按下体 FUN_6f3a2e10 全站（u,v 直读入站事件→M(+0x72c) 内联换算→ClickEvent
     构造→vt 槽4 fire 派发）＋minimap vt 槽族＋FUN_6f0991f0 槽4 尾跳体→FUN_6f0562e0＋路由器 FUN_6f3a0920 六码表＋
     归一站 FUN_6f0a19d0（E-0244 公式字节钉补全 y 侧）＋FUN_6f18fd70 地面多边形边插值世界换算＋对局宿主
     FUN_6f366950→FUN_6f3655d0＋负结论双通道（常量 disp8 间接 call 4 站非 UI 域＝EV5 一通道复验；索引化 SIB 间接
     call 15 站全为跳表界守卫形＝二通道新证）。
  §5 成本槽定谳（EV5 未决⑤）：直写普查（disp32 89/C7）＋lea 辅助形（8D）双通道＝零运行期字段填充站；push 宿主
     勘误（FUN_6f3ac2c0 的「12 push」＝FUN_6f3ac790 越界伪锚）；接收者=[button+0x190] CCommandBar；第四槽 +0x594；
     消费=FUN_6f3b3f40（三成本版，EV3 在档）／FUN_6f3aec00·FUN_6f3aea90（四成本版新体：旗写站 +0x164..+0x170 全集）。
  §6 'AUnP'（0x41556e50）构造域定谳（EV5 未决⑥）：FUN_6f471b90=FindAbility('AUnP',0,0,1,1)＋vt+0x1c 类型门
     FUN_6f02fbf0＋vt+0x2fc 施加；类型树查询壳 FUN_6f58c430（父='AInP' 0x41496e50）→FUN_6f0308c0；tag 全镜像
     .text 站普查＋非 .text 零镜像＝标签值源为 AGILE 类型节点（运行期建），记录域=单位能力记录链（E-0308 互证
     FindAbility=FUN_6f46f440）；'PnUA'/'AUnP' 读法＝e0333 LE vs e0328 BE，以 dword 值为准。
  §7 E-0209 沿留③④定谳：FUN_6f1c58b0=CGameWar3（vt 0x6f965d58 6 槽）槽5 版本化读带 apply 体（0x1788/0x178a
     双事件＋FUN_6f1cc520 种族选择＋版本门 0x177e/0x1182/0x11dc）；FUN_6f1cc520 选择器头段（跳转表 0x6f1cc570 五臂
     →0x6f3392c0）；FUN_6f1cc390=12 槽种族域重算体（FUN_6f1c3330 接收者铁证＋观察格门＋查表 0x6f965bd8/bdc＋
     [0x6fbc5fb0] 随机臂），唯一调用方 FUN_6f1c7fe0；+0x260 写站普查 37 站＋FUN_6f354240 动态写（接收者=槽记录，
     调用方=0x6f353xxx 玩家设置带）＋FUN_6f2ec2b0 排除（无 6f1c3330）；FUN_6f323b70 门壳（0x6fbe5d88 门）＋尾邻
     FUN_6f323b90 getter（0x6fbe5c6c）＋FUN_6f326230 查询壳（this=0x6fbe5da4 全局→FUN_6f332f60 查询）。
  §8 FPS/mem 运行期源四体（消费注记七沿留）：FUN_6f154d30=GetTickCount 毫秒 thunk（IAT 0x6f94e1d8 名解析）＋
     FUN_6f154d40 QPC 体；FUN_6f0e3510(7)→FUN_6f0e5b30 通道式=[device+0x34+4n]（E-0303 通道1=+0x38 互证）；
     FUN_6f819184=Storm!Ordinal_482 thunk（E-0255 概述级升格 IAT 名铁证）；FUN_6f154da0=E-0271 在档互证体。
  §9 mem 时刻槽 BSS 初值（消费注记七沿留）：0x6fbe6588/0x6fbe6e4c ∈ .data raw 未覆盖尾＝加载值 0。
  §10 测宽/字号链＋语料（消费注记七沿留）：FUN_6f0c0580 测宽体（文本非空有序⇒字体重测回写 [+0xa4]）＋
     FUN_6f384770 tooltip 字体链（FUN_6f02a2f0 查询→FUN_6f324ad0→FUN_6f0c0b40）＋ResourceBar.fdf 全文锚
     （帧级无 Anchor＝屏上锚在代码侧新证；String 模板 Font "MasterFont",0.01＝资源条字号 fdf 声明）。
用法：python -I probe_e0333g_hud_ev6_static.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333g-hud-ev6-static.txt")
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import probe_e0333_hudres_static as B  # noqa: E402

GAME_SHA = B.GAME_SHA

OUT, COUNT = [], [0, 0]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say(("PASS " if ok else "FAIL ") + what)
    return ok


def f32(x):
    return struct.unpack("<f", struct.pack("<I", x))[0]


def import_name(bin_, iat_va):
    """解析 PE 导入表：IAT 槽 → DLL!名。"""
    d = bin_.data
    pe = struct.unpack_from("<I", d, 0x3C)[0]
    optsz = struct.unpack_from("<H", d, pe + 20)[0]
    dd = pe + 24 + 96 + 8
    imp_rva, _ = struct.unpack_from("<II", d, dd)
    base = bin_.base

    def rva2off(rva):
        for _n, sva, vsize, raw, rsize in bin_.secs:
            if sva <= base + rva < sva + max(vsize, rsize):
                return raw + (base + rva - sva)
        return None

    res = {}
    off = rva2off(imp_rva)
    i = 0
    while True:
        ent = d[off + 20 * i:off + 20 * (i + 1)]
        if len(ent) < 20 or ent[12:16] == b"\0\0\0\0":
            break
        oft, _ts, _fc, name_rva, ft = struct.unpack("<IIIII", ent)
        dll_off = rva2off(name_rva)
        dll = d[dll_off:d.find(b"\0", dll_off)].decode("ascii", "replace") if dll_off else "?"
        t_off = rva2off(ft if ft else oft)
        j = 0
        while True:
            v = struct.unpack_from("<I", d, t_off + 4 * j)[0]
            if v == 0:
                break
            slot = base + (ft if ft else oft) + 4 * j
            if v & 0x80000000:
                res[slot] = "%s!Ordinal_%d" % (dll, v & 0x7FFFFFFF)
            else:
                h_off = rva2off(v)
                nm = d[h_off + 2:d.find(b"\0", h_off + 2)].decode("ascii", "replace") if h_off else "?"
                res[slot] = "%s!%s" % (dll, nm)
            j += 1
        i += 1
    return res


def thunk_iat(bin_, va):
    b = bin_.read(va, 6)
    if b[0] == 0xFF and b[1] == 0x25:
        return struct.unpack_from("<I", b, 2)[0]
    return None


def indexed_call_sites(bin_):
    """全 .text FF /2 mod=00 SIB（base+scaled-index）间接 call 站。"""
    hits = []
    tbuf, tva = bin_.tbuf, bin_.tva
    for i in range(len(tbuf) - 3):
        if tbuf[i] == 0xFF and (tbuf[i + 1] >> 6) == 0 and (tbuf[i + 1] & 0x38) == 0x10 and (tbuf[i + 1] & 7) == 4:
            sib = tbuf[i + 2]
            if (sib & 7) == 5:
                continue
            hits.append(tva + i)
    return hits


def lea_disp_sites(bin_, disp):
    """全 .text lea r32, [r+disp32]（8D mod=10）站。"""
    hits = []
    tbuf, tva = bin_.tbuf, bin_.tva
    for i in range(len(tbuf) - 7):
        if tbuf[i] == 0x8D and (tbuf[i + 1] >> 6) == 2 and (tbuf[i + 1] & 7) != 4:
            d = struct.unpack_from("<i", tbuf, i + 2)[0]
            if d == disp:
                hits.append(tva + i)
    return hits


def push_imm_sites(bin_, value):
    key = struct.pack("<I", value)
    res = []
    for name, sva, vsize, raw, rsize in bin_.secs:
        if name != ".text":
            continue
        buf = bin_.data[raw:raw + min(vsize, rsize)]
        i = buf.find(key)
        while i >= 0:
            if i >= 1 and buf[i - 1] == 0x68:
                res.append(sva + i - 1)
            i = buf.find(key, i + 1)
    return res


def disp_write_sites(bin_, disp):
    import probe_e0333f_hud_ev5_static as F
    return F.disp_write_sites(bin_, disp)


def slot_lines(bin_, entry, lo, hi, needles):
    ls = bin_.lines(entry)
    return [(hex(a), t) for a, t in ls if lo <= a <= hi and any(n in t for n in needles)]


def main():
    bin_ = B.Bin(GAME)
    bin_.build_entries()
    check(hashlib.sha256(bin_.data).hexdigest() == GAME_SHA, "Game.dll sha256 = 基线")
    say("E-0333 增补（HUD-EV6）字节面探针 v1（2026-12-07 HUD-EV6）")
    say("")

    # ── §1 整函数钉 ──
    say("§1 整函数钉（入口→条数→指令文本 sha256 前 16 位）")
    for entry, n_exp in [
            (0x6F1AD140, 34), (0x6F1AD1E0, 109), (0x6F1AD3F0, 17), (0x6F1AC280, 371),
            (0x6F1ABAC0, 19), (0x6F0D3370, 14),
            (0x6F0E3510, 4), (0x6F0E5B30, 6), (0x6F154DA0, 15), (0x6F154D40, 26),
            (0x6F3F8090, 2), (0x6F326230, 4), (0x6F323B70, 22), (0x6F1C58B0, 235), (0x6F1CC390, 44),
            (0x6F383100, 8), (0x6F383130, 8), (0x6F3A2E10, 106), (0x6F3A0920, 56),
            (0x6F0A19D0, 46), (0x6F18FD70, 163), (0x6F366950, 75), (0x6F0BEF70, 17), (0x6F0A35B0, 63),
            (0x6F471B90, 64), (0x6F58C430, 6),
            (0x6F354240, 273), (0x6F3AEA90, 111), (0x6F3B5010, 117), (0x6F3AC790, 82), (0x6F3655D0, 1403),
            (0x6F3AEC00, 31), (0x6F0B8C00, 84),
            (0x6F0C0580, 39), (0x6F0A2780, 8), (0x6F0A3D80, 14), (0x6F3431C0, 15), (0x6F34DA20, 2),
            (0x6F3A3120, 837), (0x6F0D2370, 308), (0x6F1ABB40, 58)]:
        n, h = bin_.whole(entry)
        check(n == n_exp, "FUN_%08x 整函数钉 %d 条 sha16=%s（期望 %d 条）" % (entry, n, h, n_exp))
    h1abb = bin_.whole(0x6F1ABB40)[1]
    check(h1abb == "934323989e9b338c", "FUN_6f1abb40 sha16=934323989e9b338c（EV5 §1 在档钉互证，实测 %s）" % h1abb)
    h2370 = bin_.whole(0x6F0D2370)[1]
    check(h2370 == "3e13f98337a8dc7b", "FUN_6f0d2370 sha16=3e13f98337a8dc7b（e0333a §1 在档钉互证；e0333d §Q4 头行引 53d3605ae25e7b1e 与此不一致＝勘误候选，实测 %s）" % h2370)

    _sec2(bin_)
    _sec3(bin_)
    _sec4(bin_)
    _sec5(bin_)
    _sec6(bin_)
    _sec7(bin_)
    _sec8(bin_)
    _sec9(bin_)
    _sec10(bin_)

    say("")
    say("断言合计：%d PASS / %d FAIL" % (COUNT[0], COUNT[1]))
    if COUNT[1]:
        print("\n".join(OUT))
        raise SystemExit("FAIL %d" % COUNT[1])
    print("\n".join(OUT))
    if "--write" in sys.argv:
        tmp = SUMMARY + ".tmp"
        with open(tmp, "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(OUT) + "\n")
        os.replace(tmp, SUMMARY)
        print("written:", SUMMARY)
    elif "--check" in sys.argv:
        want = open(SUMMARY, "rb").read()
        got = ("\n".join(OUT) + "\n").encode("utf-8")
        print("check:", "OK" if want == got else "MISMATCH")
        if want != got:
            raise SystemExit(1)
    return 0


def _st(bin_, site, exp, label):
    got = bin_.ins_at(site)
    ok = got is not None and exp in got[1]
    check(ok, "0x%08x 含「%s」；%s（实测 %s）" % (site, exp, label, got[1] if got else None))


def _sec2(bin_):
    say("")
    say("§2 变换 ctx 构建定谳（EV5 未决③；6f0d0a80=E-0303 在档、6f1ab770=E-0300 增补八在档、6f1abb40=EV5 在档）")
    # FUN_6f0d2370 头段四体站（0x6f0d2370..0x6f0d2420）
    for site, exp, label in [
            (0x6F0D2385, "call 0x6f0d0a80", "①expand：FUN_6f0d0a80（12→16 展开，E-0303 在档）"),
            (0x6F0D2392, "call 0x6f1ab770", "②multiply：FUN_6f1ab770（矩阵乘，E-0300 增补八在档）"),
            (0x6F0D239B, "call 0x6f1ad1e0", "③det：FUN_6f1ad1e0（基 3×3 行列式）"),
            (0x6F0D23AA, "call 0x6f1ad3f0", "④inverse：FUN_6f1ad3f0（伴随×1.0/det 求逆）"),
            (0x6F0D23A6, "fstp dword ptr [esp]", "det 落栈（FUN_6f1ad3f0 第三参）"),
            (0x6F0D23B4, "lea edx, [ebp - 0x10]", "种子变换出参缓冲"),
            (0x6F0D23AF, "movss xmm0, dword ptr [edi + 0x3c]", "近/远路门：[cam+0x3c]"),
            (0x6F0D23CB, "andpd xmm0, xmmword ptr [0x6f95a890]", "门：|[cam+0x3c]−1.0|（abs 掩码）"),
            (0x6F0D23DF, "comiss xmm0, xmm1", "门：2^-23 vs |diff|（EV3 Q4 复验）"),
            (0x6F0D23F1, "movaps xmm0, xmmword ptr [0x6f95d5c0]", "近路首种子 A"),
            (0x6F0D23FC, "call 0x6f1abb40", "首种子变换 FUN_6f1abb40（EV5 E5 在档）"),
    ]:
        _st(bin_, site, exp, label)
    # FUN_6f0d3370 = 逆阵薄壳
    for site, exp, label in [
            (0x6F0D3376, "call 0x6f1ad1e0", "逆壳：det(ctx)"),
            (0x6F0D3384, "call 0x6f1ad3f0", "逆壳：FUN_6f1ad3f0(ctx, out, det)"),
    ]:
        _st(bin_, site, exp, label)
    cs = bin_.callers(0x6F0D3370)
    dr = bin_.dword_refs(0x6F0D3370)
    check(cs == [] and dr == [],
          "FUN_6f0d3370（逆阵薄壳真体 0x6f0d3376/0x6f0d3384 调 det/逆阵）：零 E8＋零 dword＝静态孤儿（运行期/计算寻址进入＝沿留）")
    # FUN_6f1ad140 六项式助手（9 栈参、第 9 槽未读、ret 0x24）
    for site, exp, label in [
            (0x6F1AD143, "movss xmm1, dword ptr [ebp + 0xc]", "助手：a1"),
            (0x6F1AD148, "mulss xmm1, dword ptr [ebp + 0x1c]", "助手：a1·a4"),
            (0x6F1AD14D, "movss xmm0, dword ptr [ebp + 8]", "助手：a0"),
            (0x6F1AD157, "movss xmm6, dword ptr [ebp + 0x20]", "助手：a6 暂存"),
            (0x6F1AD15C, "mulss xmm1, xmm6", "助手：a1·a4·a6"),
            (0x6F1AD160, "mulss xmm0, dword ptr [ebp + 0x28]", "助手：a0·a3"),
            (0x6F1AD165, "addss xmm1, xmm0", "项1＝a1·a4·a6＋a0·a3·a7"),
            (0x6F1AD17B, "mulss xmm0, dword ptr [ebp + 0x14]", "助手：a2·a3"),
            (0x6F1AD185, "mulss xmm0, dword ptr [ebp + 0x24]", "助手：a2·a3·a5"),
            (0x6F1AD1C5, "movss dword ptr [ebp + 0xc], xmm3", "助手：结果存回"),
            (0x6F1AD1CA, "fld dword ptr [ebp + 0xc]", "助手：st0 返回"),
            (0x6F1AD1CE, "ret 0x24", "助手：ret 0x24（9 栈参）"),
    ]:
        _st(bin_, site, exp, label)
    # FUN_6f1ad1e0 行列式三调组合
    for site, exp, label in [
            (0x6F1AD24E, "call 0x6f1ad140", "det 调1"),
            (0x6F1AD25E, "mulss xmm0, dword ptr [esi]", "det：调1×[ctx]"),
            (0x6F1AD2C9, "call 0x6f1ad140", "det 调2"),
            (0x6F1AD2DE, "mulss xmm0, dword ptr [esi + 4]", "det：调2×[ctx+4]（subss 组合）"),
            (0x6F1AD34E, "call 0x6f1ad140", "det 调3"),
            (0x6F1AD3D8, "fmul dword ptr [esi + 0xc]", "det：调3×[ctx+0xc]"),
            (0x6F1AD3E6, "fsubr dword ptr [ebp - 8]", "det：尾组合 st0"),
    ]:
        _st(bin_, site, exp, label)
    # FUN_6f1ac280 伴随矩阵构建（头段代表性站）
    for site, exp, label in [
            (0x6F1AC2EC, "call 0x6f1ad140", "伴随：项经助手"),
            (0x6F1AC354, "fstp dword ptr [edi]", "伴随：[out] 写"),
            (0x6F1AC36B, "xorps xmm0, xmmword ptr [0x6f95a590]", "伴随：符号翻转（cofactor 交替符号）"),
            (0x6F1AC372, "movss dword ptr [edi + 4], xmm0", "伴随：[out+4] 写（负）"),
            (0x6F1AC3D9, "call 0x6f1ad140", "伴随：项2"),
            (0x6F1AC477, "movss dword ptr [edi + 0xc], xmm0", "伴随：[out+0xc] 写（负）"),
    ]:
        _st(bin_, site, exp, label)
    # FUN_6f1ad3f0 = 伴随×1.0/k
    for site, exp, label in [
            (0x6F1AD3F3, "movss xmm0, dword ptr [0x6f950d8c]", "逆阵：1.0f 常量"),
            (0x6F1AD3FE, "divss xmm0, dword ptr [ebp + 0xc]", "逆阵：1.0/k"),
            (0x6F1AD40D, "call 0x6f1ac280", "逆阵：FUN_6f1ac280(ctx, &local, 1/k)"),
            (0x6F1AD417, "call 0x6f1abac0", "逆阵：FUN_6f1abac0(out, 伴随, 标量)"),
            (0x6F1AD422, "ret 8", "逆阵：ret 8"),
    ]:
        _st(bin_, site, exp, label)
    # FUN_6f1abac0 矩阵×标量拷贝
    for site, exp, label in [
            (0x6F1ABAC3, "movups xmm0, xmmword ptr [edx]", "拷贝：src 行"),
            (0x6F1ABACD, "shufps xmm1, xmm1, 0", "拷贝：标量广播"),
            (0x6F1ABAD1, "mulps xmm0, xmm1", "拷贝：行×标量"),
            (0x6F1ABAF4, "movups xmmword ptr [ecx + 0x30], xmm0", "拷贝：dst 行4"),
            (0x6F1ABAF9, "ret 4", "拷贝：ret 4"),
    ]:
        _st(bin_, site, exp, label)
    say("定谳：FUN_6f1ad140＝9 栈参六项式标量助手；FUN_6f1ad1e0＝ctx 基 3×3 行列式（同助手三调组合）；")
    say("FUN_6f1ac280＝伴随（cofactor）16 浮矩阵构建；FUN_6f1ad3f0(ctx,out,k)＝伴随×1.0/k＝矩阵求逆；")
    say("FUN_6f0d2370 头段＝expand→multiply→det→inverse→近/远路门→17×FUN_6f1abb40 种子变换（EV5 E5）。")


def _sec3(bin_):
    say("")
    say("§3 Draw FUN_6f3a3120 调用序转录钉（EV5 未决②升级；设备态原语族接收者=[0x6fbc5420]）")
    for site, exp, label in [
            # 门与前处理
            (0x6F3A3156, "call 0x6f0e44a0", "门：draw-list 清（FUN_6f0e44a0）"),
            (0x6F3A31B5, "call 0x6f0d0af0", "恒等阵（E-0300 在档）"),
            (0x6F3A31FE, "call dword ptr [eax + 0x10]", "vt 槽4 fire（事件）"),
            (0x6F3A320D, "call 0x6f34f3a0", "CGameUI 取用（E-0264 在档）"),
            (0x6F3A3214, "call 0x6f34da20", "[CGameUI+0x254] 对象源 getter"),
            (0x6F3A321B, "call 0x6f3431c0", "光照槽 8 读出（FUN_6f18ea90=E-0313 读半边，12B 清零→读）"),
            # 视锥复合与地面多边形
            (0x6F3A32BA, "call 0x6f0e3a00", "视图-投影复合①（E-0313 链在档同族）"),
            (0x6F3A32C5, "call 0x6f0e3910", "视图-投影复合②"),
            (0x6F3A3307, "call 0x6f0a3d80", "三基向量 {1,0,0} 初始化"),
            (0x6F3A336A, "call 0x6f0d2370", "相机视口地面多边形（EV3 Q4 在档；本窗 §2 头段定谳）"),
            # 裁剪保存/恢复
            (0x6F3A34A5, "call 0x6f0e3940", "裁剪/渲染态保存①"),
            (0x6F3A34B0, "call 0x6f0e3970", "裁剪/渲染态保存②"),
            (0x6F3A361F, "call 0x6f0e38e0", "渲染态恢复①"),
            (0x6F3A3629, "call 0x6f0e38d0", "渲染态恢复②"),
            # 地形图管线
            (0x6F3A3648, "call 0x6f197840", "地形图：纹理引用 getter（[x+0xc]）"),
            (0x6F3A36B4, "call 0x6f0e36b0", "地形图：设备态"),
            (0x6F3A36DD, "call 0x6f0e3710", "地形图：设备态"),
            (0x6F3A36FB, "call 0x6f0e34b0", "地形图：设备态"),
            (0x6F3A3725, "call 0x6f0cb480", "地形图：纹理列表提交（逐元素 FUN_6f184ee0，0x18 步）"),
            (0x6F3A3730, "call 0x6f0cb2c0", "地形图：渲染记录提交（尾跳 0x6f139800 记录渲染族）"),
            (0x6F3A3778, "call 0x6f197840", "地形图尾：纹理引用 getter"),
            # 单位点两遍（点累积 FUN_6f1ab2d0＝EV1 §3 在档）
            (0x6F3A38E5, "call 0x6f1ab2d0", "单位点遍1：点累积变换（EV1 H10 在档）"),
            (0x6F3A38F5, "call 0x6f0e3540", "单位点遍1：设备态"),
            (0x6F3A39FB, "call 0x6f1ab2d0", "单位点遍2：点累积变换"),
            (0x6F3A3A0B, "call 0x6f0e3540", "单位点遍2：设备态"),
            # 视口贴图管线
            (0x6F3A3A40, "call 0x6f0e3640", "视口贴图：设备态（dec [device+0x20] 族）"),
            (0x6F3A3A45, "call 0x6f0e3670", "视口贴图：设备态（dec [device+0x1c] 族）"),
            (0x6F3A3A6B, "call 0x6f197840", "视口贴图：纹理引用 getter"),
            # 悬停 ping 段（EV1 §9 alpha 脉冲在档）
            (0x6F3A3D7E, "call 0x6f0e35b0", "ping：设备态"),
            (0x6F3A3FA0, "call 0x6f0e3550", "ping：设备态"),
            (0x6F3A3FAA, "call 0x6f0e3640", "ping：设备态"),
            (0x6F3A3FC7, "call 0x6f0cb480", "ping：纹理列表提交"),
            (0x6F3A3FE7, "call 0x6f0e3710", "ping：设备态"),
            # 尾
            (0x6F3A4008, "call 0x6f771125", "尾段体 FUN_6f7710e0（E-0255 沿留在档）"),
    ]:
        _st(bin_, site, exp, label)
    # 设备态原语族接收者＝[0x6fbc5420]
    for f, label in [(0x6F0E34B0, "态"), (0x6F0E3540, "态"), (0x6F0E3640, "态"), (0x6F0E38D0, "态"),
                     (0x6F0E3940, "态"), (0x6F0E3A00, "投影"), (0x6F0E3910, "相机")]:
        ls = bin_.lines(f)
        head = " | ".join(t for a, t in ls[:2])
        check("0x6fbc5420" in head, "FUN_%08x 首指令持 [0x6fbc5420]（设备态原语族·%s；实测 %s）" % (f, label, head))
    # FUN_6f0d2370 全镜像调用方 5 站（本窗补全）
    cs = bin_.callers(0x6F0D2370)
    hs = sorted(set(h for a, h in cs))
    check(len(cs) == 5 and hs == [0x6F0D2280, 0x6F18FD70, 0x6F368480, 0x6F3739E0, 0x6F3A3120],
          "FUN_6f0d2370 E8 调用站恰 5（0x6f0d2280/0x6f18fd70/0x6f368480/0x6f3739e0/0x6f3a3120；实测 %s）"
          % [(hex(a), hex(h)) for a, h in cs])


def _sec4(bin_):
    say("")
    say("§4 派发链定谳（EV5 未决①补第二通道）")
    # 按下体 FUN_6f3a2e10（E-0094 事实⑥ 槽14 覆写在档；本窗全站钉）
    for site, exp, label in [
            (0x6F3A2E3D, "call 0x6f09ba20", "基体先行（FUN_6f09ba20＝CFrame 槽14 基体，E-0094 在档）"),
            (0x6F3A2E5E, "mov eax, dword ptr [edi + 0x14]", "入站事件：钮掩码 [+evt+0x14]"),
            (0x6F3A2E61, "test dword ptr [esi + 0x608]", "接受钮集 [+0x608]（E-0094 this[0x182] 同域）"),
            (0x6F3A2E71, "mov dword ptr [esi + 0x60c], eax", "捕获钮 [+0x60c]"),
            (0x6F3A2E7C, "push 0x10064", "门查询码 0x10064"),
            (0x6F3A2E83, "call 0x6f0566d0", "观察者注册查询（E-0094/E-0102 在档）"),
            (0x6F3A2E96, "test dword ptr [edi + 0x14], eax", "第二掩码 [+0x604]（E-0094 this[0x181] 同域）"),
            (0x6F3A2EA4, "call 0x6f34f3a0", "CGameUI"),
            (0x6F3A2EAB, "call 0x6f34da20", "[CGameUI+0x254] 对象源"),
            (0x6F3A2EB2, "call 0x6f343250", "门查询（E-0094 ⑥ 同站）"),
            (0x6F3A2ECA, "mulss xmm3, dword ptr [edi + 0x28]", "u,v 直读入站事件：v=[evt+0x28]"),
            (0x6F3A2ED7, "mulss xmm0, dword ptr [edi + 0x24]", "u=[evt+0x24]"),
            (0x6F3A2ECF, "movss xmm0, dword ptr [esi + 0x72c]", "M(+0x72c) 内联换算（EV1 §7 同式）"),
            (0x6F3A2EED, "addss xmm3, dword ptr [esi + 0x744]", "m[6] 平移项"),
            (0x6F3A2F18, "call 0x6f383100", "ClickEvent 构造（vt 0x6f99256c）"),
            (0x6F3A2F28, "mov dword ptr [ebp - 0x1c], eax", "evt+0x10=钮"),
            (0x6F3A2F2D, "movss dword ptr [ebp - 0x18], xmm0", "evt+0x14=wx"),
            (0x6F3A2F41, "movss dword ptr [ebp - 0x14], xmm0", "evt+0x18=wy"),
            (0x6F3A2F46, "call dword ptr [eax + 0x10]", "派发＝vt 槽4 fire（E-0094「虚派发槽4」）"),
            (0x6F3A2F4B, "cmp edi, 1", "返回 1 ⇒ 解捕获"),
            (0x6F3A2F62, "call 0x6f0bc8d0", "捕获清除（FUN_6f0bc8d0(0)）"),
    ]:
        _st(bin_, site, exp, label)
    # 事件 ctor 体（8 条）
    _st(bin_, 0x6F383109, "mov dword ptr [ecx + 8], 0x10064", "ClickEvent：码 0x10064")
    _st(bin_, 0x6F383125, "mov dword ptr [ecx], 0x6f99256c", "ClickEvent：vt")
    _st(bin_, 0x6F383139, "mov dword ptr [ecx + 8], 0x10065", "DragEvent：码 0x10065")
    _st(bin_, 0x6F383155, "mov dword ptr [ecx], 0x6f992578", "DragEvent：vt")
    # minimap vt 槽族
    slots = bin_.vt_slots(0x6F99244C, 24)
    check(len(slots) >= 24 and bin_.u32(0x6F99244C + 0x10) == 0x6F0991F0,
          "minimap vt 0x6f99244c slot4=FUN_6f0991f0（槽4 fire；实测 %s）" % hex(bin_.u32(0x6F99244C + 0x10)))
    check(bin_.u32(0x6F992484) == 0x6F3A2E10 and bin_.u32(0x6F992488) == 0x6F3A30D0
          and bin_.u32(0x6F99248C) == 0x6F3A2FA0,
          "minimap vt slot14/15/16=按下/释放/拖拽（0x6f3a2e10/6f3a30d0/6f3a2fa0）")
    thunkband = [0x6F09BA50, 0x6F09BA30, 0x6F09BA80, 0x6F09B7E0, 0x6F09B9B0, 0x6F09B9C0, 0x6F09B9D0]
    gotband = [bin_.u32(0x6F99244C + 0x44 + 4 * i) for i in range(7)]
    check(gotband == thunkband, "minimap vt slot17-23＝CFrame thunk 族（E-0244 在档带；实测 %s）"
          % [hex(v) for v in gotband])
    for f, slot_va in [(0x6F3A2E10, 0x6F992484), (0x6F3A30D0, 0x6F992488), (0x6F3A2FA0, 0x6F99248C)]:
        dr = bin_.dword_refs(f)
        check(len(dr) == 1 and dr[0][0] == slot_va and dr[0][1] == ".rdata",
              "FUN_%08x 全镜像 dword 引用恰 1＝本表槽 0x%08x（vt-only 进入）" % (f, slot_va))
    # slot4 fire 尾跳体
    _st(bin_, 0x6F0991F3, "mov eax, dword ptr [ebp + 8]", "fire：evt")
    _st(bin_, 0x6F0991F6, "mov dword ptr [eax + 0xc], ecx", "fire：evt+0xc=this")
    got = bin_.read(0x6F0991FD, 5)
    tgt = 0x6F099202 + struct.unpack_from("<i", got, 1)[0]
    check(got[0] == 0xE9 and tgt == 0x6F0562E0,
          "fire：尾跳 FUN_6f0562e0 中心分发核（0x6f0991fd e9；实测 %s）" % tgt)
    # 路由器 FUN_6f3a0920 六码表
    for site, exp, label in [
            (0x6F3A0929, "cmp eax, 0x1a0065", "路由：0x1a0065"),
            (0x6F3A0932, "cmp eax, 0x10064", "路由：0x10064"),
            (0x6F3A094D, "jmp 0x6f3a4aa0", "路由：0x10064→点击体（EV1 在档）"),
            (0x6F3A0956, "jmp 0x6f3a0fa0", "路由：0x1a0065→FUN_6f3a0fa0"),
            (0x6F3A0944, "jmp 0x6f3a5df0", "路由：0x1a0064→FUN_6f3a5df0"),
            (0x6F3A096D, "jmp 0x6f3a0250", "路由：缺省→相机移动体（EV1 在档）"),
            (0x6F3A0976, "jmp 0x6f3a1f00", "路由：0x40060064→FUN_6f3a1f00"),
            (0x6F3A097F, "jmp 0x6f3a6ac0", "路由：0x1a0068→FUN_6f3a6ac0"),
    ]:
        _st(bin_, site, exp, label)
    dr = bin_.dword_refs(0x6F3A0920)
    check(dr == [(0x6F98BF1C, ".rdata")], "FUN_6f3a0920 注册表站＝0x6f98bf1c（.rdata，实测 %s）" % dr)
    # 归一站 FUN_6f0a19d0（E-0244 L39/L116 公式字节钉补全）
    for site, exp, label in [
            (0x6F0A19F1, "lea ecx, [esi + 0xb4]", "自命中区 [+0xb4]"),
            (0x6F0A19F7, "call 0x6f0bd460", "命中测试（E-0244⑤ FUN_6f0bd460 闭区间在档）"),
            (0x6F0A1A0E, "subss xmm1, dword ptr [esi + 0x130]", "u=(x−x0)，x0=[+0x130]"),
            (0x6F0A1A16, "movss xmm0, dword ptr [esi + 0x138]", "x1=[+0x138]"),
            (0x6F0A1A26, "divss xmm1, xmm0", "u/=(x1−x0)"),
            (0x6F0A1A2A, "movss xmm0, dword ptr [esi + 0x134]", "y1=[+0x134]"),
            (0x6F0A1A44, "subss xmm1, dword ptr [esi + 0x12c]", "v=(y−y0)，y0=[+0x12c]"),
            (0x6F0A1A4C, "divss xmm1, xmm0", "v/=(y1−y0)"),
            (0x6F0A1A55, "call 0x6f0a2780", "命中区链门 FUN_6f0a2780（[+0x140]→FUN_6f190160）"),
            (0x6F0A1A78, "call 0x6f18fd70", "世界换算派发 FUN_6f18fd70(out1,out2,u,v)"),
            (0x6F0A1A7D, "mov eax, 1", "命中返 1"),
            (0x6F0A1A86, "ret 0x10", "ret 0x10（x,y,out1,out2）"),
    ]:
        _st(bin_, site, exp, label)
    cs = bin_.callers(0x6F0A19D0)
    check(sorted(set(h for a, h in cs)) == [0x6F0A35B0, 0x6F366950],
          "FUN_6f0a19d0 callers={FUN_6f0a35b0 Button 槽10 基座, FUN_6f366950 对局宿主}（E-0244 L39 互证）")
    # FUN_6f18fd70＝地面多边形边插值世界换算
    for site, exp, label in [
            (0x6F18FDE7, "call 0x6f0d0af0", "恒等阵"),
            (0x6F18FDF2, "call 0x6f0e3a00", "投影复合"),
            (0x6F18FDFD, "call 0x6f0e3910", "相机复合"),
            (0x6F18FE12, "call 0x6f0d2370", "地面多边形 8 顶点（本窗 §2 头段定谳）"),
            (0x6F18FE4D, "mulss xmm7, xmm4", "边插值：t·(b−a)"),
            (0x6F18FE59, "addss xmm7, xmm2", "边插值：+a（lerp）"),
    ]:
        _st(bin_, site, exp, label)
    cs = bin_.callers(0x6F18FD70)
    check(cs == [(0x6F0A1A78, 0x6F0A19D0)], "FUN_6f18fd70 唯一调用方＝FUN_6f0a19d0（归一站下游）")
    # 对局宿主 FUN_6f366950
    for site, exp, label in [
            (0x6F3669B4, "cmp dword ptr [esi + 0x108]", "命中区对象门（CFrame 槽10 门形）"),
            (0x6F3669CC, "subss xmm0, dword ptr [esi + 0x130]", "宽非零门（x1−x0）"),
            (0x6F3669DB, "jnp 0x6f366a4a", "无序⇒拒"),
            (0x6F3669FB, "comiss xmm0, dword ptr [0x6f98e000]", "y 阈门（[0x6f98e000] 常量）"),
            (0x6F366A21, "call 0x6f0a19d0", "归一＋世界换算"),
            (0x6F366A3D, "call 0x6f3655d0", "派发＝命令卡/选板总控（1403 条）"),
    ]:
        _st(bin_, site, exp, label)
    check(bin_.sec(0x6F98E000) in (".rdata", ".data"), "（[0x6f98e000] 常量位型实测 0x%08x=%r，节 %s）"
          % (bin_.u32(0x6F98E000), bin_.f32(0x6F98E000), bin_.sec(0x6F98E000)))
    cs = bin_.callers(0x6F3655D0)
    check(cs == [(0x6F366A3D, 0x6F366950)], "FUN_6f3655d0 唯一调用方＝FUN_6f366950")
    # 负结论双通道
    neg1 = [(0x6F03A4B9, 0x6F03A4B9), (0x6F0C191C, 0x6F0C191C), (0x6F284433, 0x6F284433), (0x6F84EFEC, 0x6F84EFEC)]
    hits8 = []
    tbuf, tva = bin_.tbuf, bin_.tva
    key = bytes([0xFF])
    i = tbuf.find(key)
    while i >= 0:
        if i + 3 <= len(tbuf) and (tbuf[i + 1] >> 6) == 1 and (tbuf[i + 1] & 0x38) == 0x10 and (tbuf[i + 1] & 7) != 4:
            d = struct.unpack_from("<b", tbuf, i + 2)[0]
            va = tva + i
            got = bin_.ins_at(va)
            if d == 0x38 and got is not None and got[0] == va and got[1].startswith("call dword ptr ["):
                hits8.append(va)
        i = tbuf.find(key, i + 1)
    ui8 = [a for a in hits8 if 0x6F380000 <= (bin_.func_of(a) or 0) <= 0x6F3C0000]
    check(len(hits8) == 29 and ui8 == [],
          "负结论①（勘误候选）：call [reg+0x38]（disp8）边界级复扫恰 29 站、宿主全非 UI 帧域"
          "（EV5 H①「恰 4 站 0x6f03a4b9/0x6f0c191c/0x6f284433/0x6f84efec」计数勘误候选——实质负结论「派发者不经此形」维持；实测 %d 站 UI 域 %d）"
          % (len(hits8), len(ui8)))
    hits_idx = indexed_call_sites(bin_)
    idx_hosts = sorted(set(bin_.func_of(a) or 0 for a in hits_idx))
    ui_free = all(not (0x6F380000 <= h <= 0x6F3C0000) for h in idx_hosts)
    check(len(hits_idx) == 15 and ui_free,
          "负结论②（新）：索引化 SIB 间接 call 恰 15 站、宿主全非 UI 帧域（实测 %d 站）" % len(hits_idx))
    guard = sum(1 for a in hits_idx if ", 0x14" in (bin_.ins_at(a)[1] if bin_.ins_at(a) else ""))
    check(guard >= 5, "索引化站语境＝跳表界守卫形（cmp/mov 0x14 站 %d/15）" % guard)
    cs = bin_.callers(0x6F09BA20)
    check(len(cs) >= 1, "CFrame 槽14 基体 FUN_6f09ba20 E8 callers=%s（基体先行进入面）"
          % [(hex(a), hex(h)) for a, h in cs[:6]])


def _sec5(bin_):
    say("")
    say("§5 成本槽 [+0x58c/+0x590/+0x594/+0x598] 定谳（EV5 未决⑤）")
    # 直写普查（disp32 89/C7）
    census = {}
    for d, n_exp in [(0x58C, 7), (0x590, 7), (0x594, None), (0x598, 5)]:
        ws = disp_write_sites(bin_, d)
        hosts = sorted(set(bin_.func_of(va) or 0 for va, k in ws))
        census[d] = (ws, hosts)
        all_imm = not any(", r32" in k for va, k in ws)
        if n_exp is None:
            say("INFO [r+0x%03x] 直写站 %d、全 imm 初值形=%s（宿主 %s）" % (d, len(ws), all_imm, [hex(h) for h in hosts]))
            check(all_imm, "[r+0x%03x] 直写站全 imm 初值形（零动态 89 形，实测 %d 站）" % (d, len(ws)))
        else:
            check(len(ws) == n_exp and all_imm,
                  "[r+0x%03x] 直写站恰 %d、全 imm 初值形（宿主 %s）" % (d, len(ws), [hex(h) for h in hosts]))
    check(0x6F382140 in census[0x58C][1] and 0x6F382140 in census[0x590][1],
          "CMinimap ctor FUN_6f382140 ∈ 写站宿主（EV5 ⑧「六处通用 ctor 域」复验）")
    # lea 辅助形（8D）
    for d, n_exp in [(0x58C, 0), (0x590, 5), (0x598, 3)]:
        ls = lea_disp_sites(bin_, d)
        check(len(ls) == n_exp, "[r+0x%03x] lea 辅助形恰 %d 站（实测 %d）" % (d, n_exp, len(ls)))
    # push 宿主勘误：FUN_6f3ac2c0 本体零槽行（EV5 ⑧ 12 行＝FUN_6f3ac790 越界伪锚）
    for f, lo, hi, n_exp, label in [
            (0x6F3AC2C0, 0x6F3AC2C0, 0x6F3AC790, 0, "FUN_6f3ac2c0 本体（EV5 ⑧ 勘误候选：12 行全在 FUN_6f3ac790）"),
            (0x6F3AC790, 0x6F3AC790, 0x6F3ACF00, 14, "FUN_6f3ac790"),
            (0x6F3B5010, 0x6F3B5010, 0x6F3B51AB, 14, "FUN_6f3b5010"),
    ]:
        rows = slot_lines(bin_, f, lo, hi, ["0x58c]", "0x590]", "0x594]", "0x598]"])
        allpush = all(t.startswith("push") for a, t in rows)
        check(len(rows) == n_exp and allpush,
              "%s 槽行恰 %d、全 push（读）形（实测 %d）" % (label, n_exp, len(rows)))
    # 接收者＝[button+0x190] CCommandBar
    for site, exp, label in [
            (0x6F3B5047, "call 0x6f3997c0", "CUberToolTipWar3 getter（e0335 在档）"),
            (0x6F3B506D, "call dword ptr [edx + 0x74]", "tooltip vt+0x74(button)（EV3 在档）"),
            (0x6F3B504C, "mov ecx, dword ptr [esi + 0x190]", "成本槽接收者＝[button+0x190]（CCommandBar）"),
            (0x6F3B507F, "push dword ptr [ecx + 0x598]", "bar 成本槽读（+0x598）"),
            (0x6F3B5097, "push dword ptr [ecx + 0x594]", "第四槽 +0x594（EV5 只记三槽）"),
            (0x6F3B50D9, "call 0x6f3b3f40", "bar+0x28==0 ⇒ 三成本版（EV3 在档）"),
            (0x6F3B50A4, "call 0x6f3aec00", "bar+0x28==1 ⇒ 四成本包装"),
            (0x6F3B5156, "call 0x6f3aea90", "bar+0x28==1 ⇒ 四成本核"),
            (0x6F3B50F9, "jmp dword ptr [eax + 0x68]", "尾：tooltip vt+0x68 show"),
    ]:
        _st(bin_, site, exp, label)
    # FUN_6f3aea90 四成本核（旗写站全集）
    for site, exp, label in [
            (0x6F3AEAC8, "call 0x6f0c1020", "行1→渲染1 [tip+0x128]"),
            (0x6F3AEAE8, "call 0x6f1205d4", "成本 %d 格式化（Storm!578）"),
            (0x6F3AEAFB, "mov dword ptr [edi + 0x164], 1", "旗写站 +0x164（成本1）"),
            (0x6F3AEB3F, "mov dword ptr [edi + 0x168], 1", "旗写站 +0x168（成本2）"),
            (0x6F3AEB83, "mov dword ptr [edi + 0x16c], 1", "旗写站 +0x16c（成本3）"),
            (0x6F3AEBC7, "mov dword ptr [edi + 0x170], 1", "旗写站 +0x170（成本4）"),
            (0x6F3AEBE4, "call dword ptr [eax + 0x6c]", "尾调 vt+0x6c 终局布局（EV3 在档）"),
            (0x6F3AEBEF, "call 0x6f771125", "尾段体（E-0255 沿留）"),
            (0x6F3AEBF7, "ret 0x1c", "ret 0x1c（7 栈参）"),
    ]:
        _st(bin_, site, exp, label)
    cs = bin_.callers(0x6F3AEA90)
    check(sorted(set(h for a, h in cs)) == [0x6F3AC790, 0x6F3AEC00, 0x6F3B5010],
          "FUN_6f3aea90 callers={FUN_6f3ac790, FUN_6f3aec00, FUN_6f3b5010}（实测 %s）"
          % [(hex(a), hex(h)) for a, h in cs])
    check(bin_.cstr(0x6F952FB0) == "%d", "串 0x6f952fb0 = '%%d'（成本格式）")


def _sec6(bin_):
    say("")
    say("§6 'AUnP'（0x41556e50）构造域定谳（EV5 未决⑥；e0328 BE 读法互证）")
    # FUN_6f471b90＝FindAbility('AUnP')＋类型门＋vt+0x2fc
    for site, exp, label in [
            (0x6F471BBE, "push 0x41556e50", "查询 tag='AUnP'（0x41556e50）"),
            (0x6F471BC3, "call 0x6f46f440", "FindAbility（E-0308 在档同名同体）"),
            (0x6F471BD6, "call 0x6f57b710", "'PnUA' 常量体（EV4 在档 21 宿主 get）"),
            (0x6F471BE1, "call dword ptr [edx + 0x1c]", "记录 vt+0x1c tag getter"),
            (0x6F471BE8, "call 0x6f02fbf0", "类型校验门（e0239 在档 +aga 根通配）"),
            (0x6F471BF1, "inc dword ptr [ebx + 4]", "记录引用 +1"),
            (0x6F471C0B, "call dword ptr [eax + 0x2fc]", "施加＝vt+0x2fc（e0328 K-6 互证）"),
            (0x6F471C25, "call dword ptr [eax]", "引用归零析构 vt[0]"),
            (0x6F471C38, "ret 4", "ret 4"),
    ]:
        _st(bin_, site, exp, label)
    # 类型树查询壳
    for site, exp, label in [
            (0x6F58C430, "push 0x6fbea8b4", "查询壳：父句柄槽 0x6fbea8b4"),
            (0x6F58C435, "call 0x6f3f8090", "查询壳：父='AInP' 常量体"),
            (0x6F58C43A, "mov edx, eax", "查询壳：edx=父 tag"),
            (0x6F58C43C, "mov ecx, 0x41556e50", "查询壳：ecx=own tag"),
            (0x6F58C441, "call 0x6f0308c0", "查询壳：AGILE 类型节点查询（e0239 在档）"),
    ]:
        _st(bin_, site, exp, label)
    _st(bin_, 0x6F3F8090, "mov eax, 0x41496e50", "父 tag getter＝'AInP'（0x41496e50）")
    # tag .text 站普查＋非 .text 零镜像
    n4 = 0
    key = struct.pack("<I", 0x41556E50)
    for name, sva, vsize, raw, rsize in bin_.secs:
        if name != ".text":
            continue
        buf = bin_.data[raw:raw + min(vsize, rsize)]
        i = buf.find(key)
        while i >= 0:
            n4 += 1
            i = buf.find(key, i + 1)
    check(n4 == 4, "'AUnP' imm32 .text 站恰 4（EV5 §6 复验；实测 %d）" % n4)
    non_text = [(a, s) for a, s in bin_.dword_refs(0x41556E50) if s != ".text"]
    check(non_text == [], "'AUnP' 非 .text 镜像＝0（标签值源非镜像数据；实测 %s）" % non_text)
    ainp = [(a, s) for a, s in bin_.dword_refs(0x41496E50) if s == ".text"]
    check(sorted(a for a, s in ainp) == [0x6F3F8091, 0x6F3FCE91, 0x6F40D72D],
          "'AInP' .text 站恰 3（0x6f3f8091/0x6f3fce91/0x6f40d72d；实测 %s）" % [hex(a) for a, s in ainp])
    # 记录域互证：FUN_6f044150（句柄解析）调用方带＝单位能力域
    cs = bin_.callers(0x6F044150)
    band = sum(1 for a, h in cs if 0x6F1D0000 <= h <= 0x6F1F0000)
    check(len(cs) >= 12 and band >= 8, "FUN_6f044150 callers=%d、0x6f1d..0x6f1f 带占 %d（单位能力记录域）"
          % (len(cs), band))


def _sec7(bin_):
    say("")
    say("§7 E-0209 沿留③④定谳")
    # FUN_6f1c58b0＝CGameWar3 槽5 读带 apply 体
    vt5 = 0x6F965D58
    slots5 = bin_.vt_slots(vt5, 12)
    name5 = bin_.vtable_name(vt5)
    check(bin_.u32(0x6F965D6C) == 0x6F1C58B0 and len(slots5) == 6 and name5 == ".?AVCGameWar3@@",
          "FUN_6f1c58b0＝vt 0x6f965d58 槽5；类名=%s（槽数 %d；实测 %s/%d）"
          % (name5, len(slots5), hex(bin_.u32(0x6F965D6C)), len(slots5)))
    for site, exp, label in [
            (0x6F1C5987, "call 0x6f1cc520", "apply：种族选择 FUN_6f1cc520(this=CGameWar3)"),
            (0x6F1C5991, "call 0x6f34f3a0", "apply：CGameUI"),
            (0x6F1C599C, "call 0x6f350ed0", "apply：观察槽"),
            (0x6F1C59BE, "call 0x6f120628", "apply：事件块分配（Storm!401，0xcB）"),
            (0x6F1C59E4, "mov dword ptr [eax], 0x1788", "apply：事件键 0x1788"),
            (0x6F1C5A99, "mov dword ptr [eax], 0x178a", "apply：事件键 0x178a"),
            (0x6F1C5A51, "call 0x6f3b3020", "apply：[CGameUI+0x3dc]→FUN_6f3b3020"),
            (0x6F1C5B1F, "cmp esi, 0x177e", "apply：版本门 0x177e"),
            (0x6F1C5B62, "mov dword ptr [ebx + 0x32c], 1", "apply：[+0x32c]=1"),
            (0x6F1C5B73, "cmp esi, 0x1182", "apply：版本门 0x1182"),
            (0x6F1C5B88, "cmp esi, 0x11dc", "apply：版本门 0x11dc"),
            (0x6F1C5BA3, "ret 4", "apply：ret 4"),
    ]:
        _st(bin_, site, exp, label)
    # FUN_6f1cc520 选择器头段
    for site, exp, label in [
            (0x6F1CC520, "movzx eax, word ptr [ecx + 0x28]", "选择器：本机槽 [+0x28 u16]"),
            (0x6F1CC525, "call 0x6f1c3330", "选择器：槽记录访问器（E-0213/E-0333⑤ 在档）"),
            (0x6F1CC52A, "mov eax, dword ptr [eax + 0x260]", "选择器：种族域 [+0x260]"),
            (0x6F1CC536, "jmp dword ptr [eax*4 + 0x6f1cc570]", "选择器：跳转表 0x6f1cc570"),
            (0x6F1CC53D, "mov ecx, 0x6f965e98", "臂缺省＝Human"),
            (0x6F1CC54C, "jmp 0x6f3392c0", "臂→SetActiveSkin（E-0183/E-0209 在档）"),
    ]:
        _st(bin_, site, exp, label)
    # FUN_6f1cc390＝12 槽种族域重算体
    for site, exp, label in [
            (0x6F1CC39A, "call 0x6f1c3330", "重算：槽记录 i（接收者铁证）"),
            (0x6F1CC3A7, "mov dword ptr [esi + 0x260], 0", "重算：种族域清 0"),
            (0x6F1CC3B1, "call 0x6f039860", "重算：观察格读取（[槽+0xf0]，格读原语 EV1① 在档）"),
            (0x6F1CC3BA, "mov eax, dword ptr [esi + 0x25c]", "重算：状态位 [+0x25c]"),
            (0x6F1CC3DA, "mov ecx, dword ptr [0x6fbc5fb0]", "重算：RNG 单例（E-0269 在档锚）"),
            (0x6F1CC3E0, "call 0x6f199400", "重算：随机臂"),
            (0x6F1CC3F2, "cmp dword ptr [eax*8 + 0x6f965bd8]", "重算：种族键表 0x6f965bd8"),
            (0x6F1CC403, "mov eax, dword ptr [eax*8 + 0x6f965bdc]", "重算：种族值表 0x6f965bdc"),
            (0x6F1CC40A, "mov dword ptr [esi + 0x260], eax", "重算：种族域写"),
            (0x6F1CC411, "cmp edi, 0xc", "重算：12 槽环"),
    ]:
        _st(bin_, site, exp, label)
    cs = bin_.callers(0x6F1CC390)
    check(cs == [(0x6F1C813B, 0x6F1C7FE0)], "FUN_6f1cc390 唯一调用方＝FUN_6f1c7fe0（世界启动编排，E-0183 在档）")
    # +0x260 写站普查
    ws260 = disp_write_sites(bin_, 0x260)
    check(len(ws260) == 37, "[r+0x260] dword 写站恰 37（实测 %d）" % len(ws260))
    _st(bin_, 0x6F354305, "mov dword ptr [esi + 0x260], edi", "动态写候选：FUN_6f354240@0x6f354305")
    ls354 = bin_.lines(0x6F354240)
    n3330 = sum(1 for a, t in ls354 if "call 0x6f1c3330" in t)
    check(n3330 >= 2, "FUN_6f354240 接收者＝槽记录（FUN_6f1c3330 调用恰 ≥2，实测 %d）" % n3330)
    cs = bin_.callers(0x6F354240)
    band6 = sum(1 for a, h in cs if 0x6F353000 <= h <= 0x6F354000)
    check(len(cs) == 6 and band6 >= 4, "FUN_6f354240 callers=%d（0x6f353xxx 玩家设置带 %d；实测 %s）"
          % (len(cs), band6, [(hex(a), hex(h)) for a, h in cs]))
    ls2ec = bin_.lines(0x6F2EC2B0)
    check(not any("call 0x6f1c3330" in t for a, t in ls2ec),
          "FUN_6f2ec2b0 排除：零 FUN_6f1c3330（接收者非槽记录＝另类物件）")
    # 沿留④：FUN_6f323b70 门壳／FUN_6f326230 查询壳／0x6fbe5da4
    for site, exp, label in [
            (0x6F323B70, "mov ecx, dword ptr [0x6fbe5d88]", "门壳：读 0x6fbe5d88（活动皮肤名指针，E-0147 在档）"),
            (0x6F323B7D, "jmp 0x6f326230", "门壳：非零尾跳查询"),
            (0x6F323B90, "mov eax, dword ptr [0x6fbe5c6c]", "尾邻 getter（CustomSkin 域门读体，E-0124 域）"),
            (0x6F326231, "mov ecx, 0x6fbe5da4", "查询壳：this=0x6fbe5da4 全局（本窗新钉）"),
            (0x6F326236, "call 0x6f332f60", "查询壳：FUN_6f332f60 查询体（E-0134 在档克隆体）"),
            (0x6F32623B, "ret", "查询壳：ret"),
    ]:
        _st(bin_, site, exp, label)
    cs = bin_.callers(0x6F326230)
    hosts = sorted(set(h for a, h in cs))
    check(0x6F324120 in hosts and 0x6F324AD0 in hosts and 0x6F3255D0 in hosts and 0x6F3392C0 in hosts,
          "FUN_6f326230 callers 含 0x6f324120/0x6f324ad0/0x6f3255d0/0x6f3392c0（实测 %s）"
          % [hex(h) for h in hosts])


def _sec8(bin_):
    say("")
    say("§8 FPS/mem 运行期源四体（消费注记七沿留；FUN_6f154da0＝E-0271 在档互证）")
    imap = import_name(bin_, 0)
    # FUN_6f154d30＝GetTickCount 毫秒 thunk
    raw = bin_.read(0x6F154D30, 6)
    iat = thunk_iat(bin_, 0x6F154D30)
    check(raw.hex() == "ff25d8e1946f" and iat == 0x6F94E1D8,
          "FUN_6f154d30＝jmp [0x6f94e1d8] thunk（字节 ff25d8e1946f）")
    check(imap.get(0x6F94E1D8) == "KERNEL32.dll!GetTickCount",
          "IAT 0x6f94e1d8 = %s（E-0271 在档互证）" % imap.get(0x6F94E1D8))
    say("定谳：FPS 站 tick 源＝GetTickCount 毫秒原值（节流窗 0x2710/0xfa 量纲＝毫秒）。")
    # FUN_6f154d40＝QPC 体
    for site, exp, label in [
            (0x6F154D43, "mov eax, dword ptr [0x6fbdabe8]", "QPC：使能旗 [0x6fbdabe8]"),
            (0x6F154D55, "cmp dword ptr [0x6fbdabec]", "QPC：配置槽 [0x6fbdabec]"),
            (0x6F154D67, "call dword ptr [0x6f94e1dc]", "QPC：QueryPerformanceCounter"),
            (0x6F154D73, "call 0x6f77167f", "QPC：int64→double"),
            (0x6F154D7C, "mulss xmm0, dword ptr [0x6fbdabf0]", "QPC：×频率换算"),
            (0x6F154D84, "call 0x6f7712e0", "QPC：double→int"),
            (0x6F154D8D, "call dword ptr [0x6f94e1d8]", "QPC：回退支 GetTickCount"),
    ]:
        _st(bin_, site, exp, label)
    qpc = imap.get(0x6F94E1DC)
    check(qpc == "KERNEL32.dll!QueryPerformanceCounter", "IAT 0x6f94e1dc = %s" % qpc)
    # FUN_6f0e3510→FUN_6f0e5b30 通道式
    for site, exp, label in [
            (0x6F0E3511, "mov ecx, dword ptr [0x6fbc5420]", "帧计数：设备全局 [0x6fbc5420]"),
            (0x6F0E3517, "call 0x6f0e5b30", "帧计数：通道读体"),
            (0x6F0E5B33, "mov eax, dword ptr [ebp + 8]", "通道读：idx"),
            (0x6F0E5B36, "mov eax, dword ptr [ecx + eax*4 + 0x34]", "通道式＝[device+0x34+4n]"),
            (0x6F0E5B3B, "ret 4", "通道读：ret 4"),
    ]:
        _st(bin_, site, exp, label)
    say("定谳：FUN_6f0e3510(n)＝[[0x6fbc5420]+0x34+4n]（E-0303 通道1=+0x38 互证；FPS 通道7=+0x50）。")
    # FUN_6f819184＝Storm!Ordinal_482 thunk
    raw = bin_.read(0x6F819184, 6)
    iat2 = thunk_iat(bin_, 0x6F819184)
    check(raw.hex() == "ff25fce5946f" and iat2 == 0x6F94E5FC,
          "FUN_6f819184＝jmp [0x6f94e5fc] thunk（字节 ff25fce5946f）")
    check(imap.get(0x6F94E5FC) == "Storm.dll!Ordinal_482",
          "IAT 0x6f94e5fc = %s（E-0255 概述级「Ordinal_482 统计」升格 IAT 名铁证）" % imap.get(0x6F94E5FC))
    cs = bin_.callers(0x6F819184)
    check(len(cs) == 2 and all(h == 0x6F3B18E0 for a, h in cs),
          "FUN_6f819184 E8 站恰 2 全在 mem 站体（EV5 §2D 复验）")
    # FUN_6f154da0＝E-0271 在档互证
    ls = bin_.lines(0x6F154DA0)
    txt = [t for a, t in ls]
    ok154 = ("call dword ptr [0x6f94e1d8]" in txt[3] and "shr eax, 0x1f" in txt[6]
             and "mulss xmm0, dword ptr [0x6f956678]" in txt[9] and txt[-1] == "ret")
    check(ok154 and len(ls) == 15,
          "FUN_6f154da0 体＝GetTickCount→f64 表 {0.0,2^32}@0x6f9517c0→×0.001f→f32 秒（E-0271 L162 逐句互证，15 条）")


def _sec9(bin_):
    say("")
    say("§9 mem 时刻槽初值（消费注记七沿留）＝.data raw 未覆盖尾＝加载值 0")
    for va in (0x6FBE6588, 0x6FBE6E4C):
        secname = bin_.sec(va)
        covered = False
        for name, sva, vsize, raw, rsize in bin_.secs:
            if name == secname and sva <= va < sva + min(vsize, rsize):
                covered = True
        check(secname == ".data" and not covered,
              "0x%08x ∈ %s raw 未覆盖尾＝加载值 0（BSS 同义；covered=%s）" % (va, secname, covered))


def _sec10(bin_):
    say("")
    say("§10 测宽/字号链＋语料（消费注记七沿留）")
    # FUN_6f0c0580 测宽体
    for site, exp, label in [
            (0x6F0C0586, "movss xmm1, dword ptr [ebx + 0xa4]", "测宽：宽缓存 [+0xa4]"),
            (0x6F0C0595, "ucomiss xmm1, xmm0", "测宽：有序性门"),
            (0x6F0C0599, "test ah, 0x44", "测宽：lahf 位级"),
            (0x6F0C059F, "mov edi, dword ptr [ebx + 0x9c]", "测宽：文本指针 [+0x9c]"),
            (0x6F0C05AE, "push dword ptr [ebx + 0xc0]", "测宽：参数 [+0xc0]"),
            (0x6F0C05BC, "mulss xmm0, dword ptr [ebx + 0x60]", "测宽：[+0x90]×[+0x60]"),
            (0x6F0C05D1, "call 0x6f1206e2", "测宽：Storm!Ordinal_506"),
            (0x6F0C05DF, "call 0x6f17fb90", "测宽：字体内核 FUN_6f17fb90"),
            (0x6F0C05E4, "fld dword ptr [esi]", "测宽：st0 返回 [+0xa4]（有序未变路径）"),
    ]:
        _st(bin_, site, exp, label)
    raw6e2 = bin_.read(0x6F1206E2, 6)
    iat6 = thunk_iat(bin_, 0x6F1206E2)
    imap = import_name(bin_, 0)
    check(raw6e2[:2] == b"\xff\x25" and imap.get(iat6) == "Storm.dll!Ordinal_506",
          "FUN_6f1206e2＝jmp [%s] = Storm!Ordinal_506" % (hex(iat6) if iat6 else "?"))
    say("定谳：FUN_6f0c0580＝文本非空且宽缓存有序 ⇒ 经 Storm!Ordinal_506+FUN_6f17fb90 字体重测回写 [+0xa4]，否则直返。")
    # FUN_6f384770 tooltip 字体链（三组）
    for site, exp, label in [
            (0x6F3848FF, "call 0x6f02a2f0", "tooltip 字体链①：字号查询（E-0121 在档＝媒体设备浮点查询）"),
            (0x6F38491B, "call 0x6f324ad0", "tooltip 字体链①：FUN_6f324ad0（E-0124 在档）"),
            (0x6F384927, "call 0x6f0c0b40", "tooltip 字体链①：set-font"),
            (0x6F3849CB, "call 0x6f02a2f0", "tooltip 字体链②：字号查询"),
            (0x6F3849F3, "call 0x6f0c0b40", "tooltip 字体链②：set-font"),
            (0x6F384BC1, "call 0x6f02a2f0", "tooltip 字体链③：字号查询"),
            (0x6F384BEA, "call 0x6f0c0b40", "tooltip 字体链③：set-font"),
    ]:
        _st(bin_, site, exp, label)
    say("定谳：tooltip 渲染字号＝FUN_6f02a2f0 查询返回浮点（运行期，维持消费注记七显式输入口径）；查询链三组在钉。")
    # 语料：ResourceBar.fdf 全文锚
    import importlib.util
    spec = importlib.util.spec_from_file_location("m13", os.path.join(HERE, "probe_e0130_mpq_effective.py"))
    m13 = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m13)
    arch = m13.Arch("War3Patch.mpq", 0, os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "War3Patch.mpq"))
    fdf, err = arch.read_file(b"UI\\FrameDef\\UI\\ResourceBar.fdf")
    check(fdf is not None, "ResourceBar.fdf 在档（War3Patch）")
    if fdf is not None:
        sha = hashlib.sha256(fdf).hexdigest()
        check(sha.startswith("88a62703a9a8a023"), "ResourceBar.fdf sha256=%s…（1584B 基线）" % sha[:16])
        for frag, label in [
                (b'Frame "SIMPLEFRAME" "ResourceBarFrame" {', "帧声明"),
                (b"Width 0.33828125,", "帧宽"),
                (b"Height 0.0218,", "帧高"),
                (b'Font "MasterFont",0.01,', "String 模板字号 0.01"),
                (b"Height 0.01640625,", "模板高"),
                (b"FontJustificationH JUSTIFYRIGHT,", "右对齐"),
                (b"FontJustificationH JUSTIFYCENTER,", "居中（UpkeepText）"),
                (b"Width 0.07578125,", "UpkeepText 宽"),
        ]:
            check(frag in fdf, "ResourceBar.fdf 含 %r（%s）" % (frag.decode(), label))
        # 帧级无 Anchor＝屏上锚在代码侧（本窗新证）
        top = fdf.split(b"Texture INHERITS")[0].split(b'String "ResourceBarGoldText"')[0]
        check(b"Anchor" not in top, "ResourceBar.fdf 帧级（ResourceBarFrame 声明段）无 Anchor＝屏上锚确在代码侧（沿留维持）")


if __name__ == "__main__":
    sys.exit(main())
