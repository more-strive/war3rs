# probe_prefs_gsthis_ev.py v1 — PREFS-GSTHIS-EV FUN_6f2998f0 this 来源链定谳＋[核+0] vftable 域取证窗
#   （menu 台账 R426·零桥 capstone 通道·零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读）
# 任务面（menu 台账 R425 沿留①＝勘误候选⑫「GS 带=NGS 带」收口钥匙；顺延次件＝数据核 [核+0] 域名）：
#   ① FUN_6f2998f0 E8 caller 恰 1 站 0x6f29a5b7∈FUN_6f29a520＝单呼链；
#   ② FUN_6f2998f0 头部宿主辨析＝edi=this(CTeamSetup)＋ebx=FUN_6f2821e0()=NGS（体头直取·站
#      0x6f299926/92b）＝体内带/旗/门访问宿主全 NGS＝勘误候选⑫成立闭合（R403/R419/R420「GS」标签
#      宿主=NGS＝GS=NGS 同对象·带实例定谳＝三实例·R423「第四实例」翻案成立）；
#   ③ this=CTeamSetup 域族（FUN_6f29a520 站 0x6f29a565 cmp [edi+0x16c]=R414 行界 join＋[edi+0x168]/
#      +0x170/+0x18c＋FUN_6f2998f0 站 0x6f299935 [edi+0xb4] 虚调）；
#   ④ FUN_6f29a520 caller 恰 3 站（0x6f296ce0∈5B thunk 虚表通道/0x6f2bd223 mov ecx,[edi+0x1f8]/
#      0x6f2c32d4 mov ecx,[ebx+0x2e4]＝CTeamSetup 指针槽解引用）；
#   ⑤ R423 既档勘误＝站 0x6f2c32be REBUILD 第三 caller 宿主＝mov ecx,eax=FUN_6f2821e0()=NGS
#      （站 0x6f2c32aa 工厂懒建+0x6f2c32b1 getter 直证·勘误「ECX=edi∈Play 面」读法）＝REBUILD
#      三 caller 全 NGS 补强；
#   ⑥ [核+0]＝vftable 指针域（ctor 站 0x6f1bb127 mov dword [esi],0x6f965c60 写 [核+0]＝R420 O1
#      join＋FUN_6f2998f0 四站 mov eax,[esi]→call [eax+0xd0/0xd4]/vt+0x1c 虚调形态）。
# 输出确定性：固定 Game.dll/固定算法/固定格式；--write/--check 双跑同 sha256。
# 用法: python -I probe_prefs_gsthis_ev.py [--write|--check]
import argparse
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, "..", ".."))
DATA_DIR = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(DATA_DIR, "Game.dll")
WAR3_EXE = os.path.join(DATA_DIR, "War3.exe")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "prefs-gsthis-ev.txt")

EXPECTED_WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

STATE = {"pass": 0, "fail": 0}
BUF = []


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


def load_pe(path):
    d = open(path, "rb").read()
    e = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, e + 6)[0]
    optsz = struct.unpack_from("<H", d, e + 20)[0]
    base = struct.unpack_from("<I", d, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, base + va, vsize, raw, rsize))
    return d, secs


D, SECS = load_pe(GAME_DLL)


def va2off(va):
    for _, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA 0x%x 不在节内" % va)


def bb(va, n):
    return D[va2off(va):va2off(va) + n]


def h(b):
    return b.hex()


def rel32_target(site):
    return site + 5 + struct.unpack("<i", bb(site + 1, 4))[0]


traw = None
TVA = TN = None
for _n, _sva, _vs, _raw, _rs in SECS:
    if _n == ".text":
        traw = D[_raw:_raw + min(_vs, _rs)]
        TVA = _sva
        TN = min(_vs, _rs)


def e8_callers(target):
    out = []
    i = traw.find(b"\xe8")
    while i >= 0:
        if i + 5 <= TN:
            if TVA + i + 5 + struct.unpack_from("<i", traw, i + 1)[0] == target:
                out.append(TVA + i)
        i = traw.find(b"\xe8", i + 1)
    return sorted(out)


# ---------------------------------------------------------------- §0
def sec0():
    p("\n## §0 目标身份锚")
    w = hashlib.sha256(open(WAR3_EXE, "rb").read()).hexdigest()
    g = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    chk("S0.war3_sha", w == EXPECTED_WAR3_SHA, "War3.exe sha256=%s" % w)
    chk("S0.game_sha", g == EXPECTED_GAME_SHA, "Game.dll sha256=%s" % g)


# ---------------------------------------------------------------- §1 单呼链
def sec1():
    p("\n## §1 FUN_6f2998f0 E8 caller 恰 1 站（单呼链）")
    cs = e8_callers(0x6F2998F0)
    chk("S1.solo", cs == [0x6F29A5B7],
        "E8 caller 恰 1 站 0x6f29a5b7∈FUN_6f29a520（实得 %s）" % [hex(a) for a in cs])
    chk("S1.inbody", 0x6F29A520 <= 0x6F29A5B7 < 0x6F29A638,
        "站 0x6f29a5b7 落于 FUN_6f29a520 体界 [0x6f29a520,0x6f29a638)")


# ---------------------------------------------------------------- §2 头部宿主辨析
def sec2():
    p("\n## §2 FUN_6f2998f0 头部宿主辨析＝edi=this(CTeamSetup)＋ebx=NGS")
    chk("S2.this_edi", h(bb(0x6F29991E, 2)) == "8bf9",
        "站 0x6f29991e mov edi,ecx＝this→edi（CTeamSetup·§3 域族）")
    chk("S2.ngs_get", h(bb(0x6F299926, 5)) == "e8b588feff"
        and rel32_target(0x6F299926) == 0x6F2821E0,
        "站 0x6f299926 call FUN_6f2821e0＝NGS getter（体头直取）")
    chk("S2.ngs_ebx", h(bb(0x6F29992B, 2)) == "8bd8",
        "站 0x6f29992b mov ebx,eax＝**ebx=NGS（非 this·R425 旧读法订正主钉）**")
    chk("S2.null_gate", h(bb(0x6F29992D, 6)) == "85db0f84ec05",
        "test ebx,ebx; jne 过门＝NGS 空判（空→0x6f299f21 失败出口）")
    chk("S2.this_vt", h(bb(0x6F299935, 6)) == "8b97b4000000"
        and h(bb(0x6F299952, 3)) == "ff5210",
        "mov edx,[edi+0xb4]→call [edx+0x10]＝this 域虚调（CTeamSetup +0xb4 槽）")


# ---------------------------------------------------------------- §3 this=CTeamSetup 域族
def sec3():
    p("\n## §3 this=CTeamSetup 域族（FUN_6f29a520 流水线站）")
    chk("S3.cmp_16c", h(bb(0x6F29A565, 7)) == "399f6c01000074",
        "站 0x6f29a565 cmp dword [edi+0x16c],ebx; je＝**CTeamSetup 行界 vs NGS 带记录数比对"
        "（R414 既档 [CTeamSetup+0x16c] 行界 join）**")
    chk("S3.lea_168", h(bb(0x6F29A575, 3)) == "8d8f68",
        "站 0x6f29a575 lea ecx,[edi+0x168]→FUN_6f29c370＝行项容器重建")
    chk("S3.mov_170", h(bb(0x6F29A590, 3)) == "8b8770",
        "站 0x6f29a590 mov eax,[edi+0x170]→FUN_6f0909c0 逐行建＝行项数组")
    chk("S3.push_18c", h(bb(0x6F29A5D0, 3)) == "ffb78c",
        "站 0x6f29a5d0 push dword [edi+0x18c]＝刷新后传参")
    chk("S3.pipe", rel32_target(0x6F29A52D) == 0x6F2821E0
        and rel32_target(0x6F29A551) == 0x6F287280
        and rel32_target(0x6F29A55B) == 0x6F282DF0,
        "FUN_6f29a520 流水线＝getter→带基取址体→count getter（0x6f29a52d/0x6f29a551/0x6f29a55b）")


# ---------------------------------------------------------------- §4 caller 三站
def sec4():
    p("\n## §4 FUN_6f29a520 caller 恰 3 站（CTeamSetup 指针槽解引用）")
    cs = e8_callers(0x6F29A520)
    chk("S4.callers", cs == [0x6F296CE0, 0x6F2BD223, 0x6F2C32D4],
        "E8 caller 恰 3 站（实得 %s）" % [hex(a) for a in cs])
    chk("S4.slot_1f8", h(bb(0x6F2BD21D, 6)) == "8b8ff8010000",
        "站 0x6f2bd223 前 mov ecx,[edi+0x1f8]＝CTeamSetup 指针槽（R400 +0x1f0 族邻域）")
    chk("S4.slot_2e4", h(bb(0x6F2C32CE, 6)) == "8b8be4020000",
        "站 0x6f2c32d4 前 mov ecx,[ebx+0x2e4]＝CTeamSetup 指针槽（Play 面 0x6f2c3160 持槽）")
    chk("S4.thunk", h(bb(0x6F296CE0, 5))[:2] == "e8"
        and rel32_target(0x6F296CE0) == 0x6F29A520
        and e8_callers(0x6F296CDD) == [],
        "站 0x6f296ce0∈5B thunk（call FUN_6f29a520; ret 4·紧跟前体无 CC 填充）＝E8 零站虚表通道")


# ---------------------------------------------------------------- §5 R423 勘误
def sec5():
    p("\n## §5 R423 既档勘误＝站 0x6f2c32be REBUILD 宿主=NGS（三 caller 全 NGS 补强）")
    chk("S5.factory", h(bb(0x6F2C32AA, 2)) == "33c9"
        and rel32_target(0x6F2C32AC) == 0x6F281460,
        "站 0x6f2c32aa xor ecx,ecx→call FUN_6f281460＝NGS 工厂懒建")
    chk("S5.ngsget", rel32_target(0x6F2C32B1) == 0x6F2821E0,
        "站 0x6f2c32b1 call FUN_6f2821e0＝NGS getter")
    chk("S5.mov_ecx", h(bb(0x6F2C32BC, 2)) == "8bc8",
        "站 0x6f2c32bc mov ecx,eax＝ECX=NGS")
    chk("S5.rebuild", rel32_target(0x6F2C32BE) == 0x6F282B40,
        "站 0x6f2c32be call FUN_6f282b40＝REBUILD 宿主=NGS（勘误 R423「ECX=edi∈Play 面」读法·"
        "REBUILD 三 caller 全 NGS 补强）")


# ---------------------------------------------------------------- §6 [核+0] vftable
def sec6():
    p("\n## §6 [核+0]＝vftable 指针域（顺延次件闭合）")
    chk("S6.ctor_vt", h(bb(0x6F1BB127, 6)) == "c706605c966f",
        "ctor 站 0x6f1bb127 mov dword [esi],0x6f965c60＝**写 [核+0]（R420 O1 join·[核+0]=vftable "
        "指针域字节级）**")
    chk("S6.vt_d4", h(bb(0x6F299D3C, 2)) == "8b06" and h(bb(0x6F299D3E, 2)) == "8bce"
        and h(bb(0x6F299D40, 6)) == "ff90d4000000",
        "站 0x6f299d3c 组：mov eax,[esi]→mov ecx,esi→call [eax+0xd4]＝vt 槽虚调（vt+0xd4）")
    chk("S6.vt_d0", h(bb(0x6F299DB4, 2)) == "8b06" and h(bb(0x6F299DB6, 2)) == "8bce"
        and h(bb(0x6F299DB8, 6)) == "ff90d0000000",
        "站 0x6f299db4 组：同形 call [eax+0xd0]＝vt 槽虚调（vt+0xd0）")
    chk("S6.vt_1c", h(bb(0x6F299D8D, 2)) == "8b06" and h(bb(0x6F299D8F, 2)) == "8bce"
        and h(bb(0x6F299D91, 3)) == "8b401c" and h(bb(0x6F299D94, 2)) == "ffd0"
        and h(bb(0x6F299ED2, 2)) == "8b06" and h(bb(0x6F299ED4, 2)) == "8bce"
        and h(bb(0x6F299ED6, 3)) == "8b401c" and h(bb(0x6F299ED9, 2)) == "ffd0",
        "站 0x6f299d8d/0x6f299ed2 组：mov eax,[esi]→mov ecx,esi→mov eax,[eax+0x1c]→call eax"
        "＝vt 槽 0x1c 虚调×2")


# ---------------------------------------------------------------- main
def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    p("# PREFS-GSTHIS-EV（e0287 增补 U·menu 台账 R426·2026-12-16）零桥字节钉摘要")
    p("# 面：FUN_6f2998f0 this 来源链定谳＝E8 单呼 FUN_6f29a520→this=CTeamSetup（R414 +0x16c 行界"
      " join＋指针槽 [edi+0x1f8]/[ebx+0x2e4] 解引用）＋体内 ebx=FUN_6f2821e0()=NGS（体头直取）＝"
      "勘误候选⑫成立闭合（GS=NGS 同对象·带实例=核/NGS/栈装载集三实例·R423「第四实例」翻案成立）＋"
      "R423 既档勘误（0x6f2c32be REBUILD 宿主=NGS）＋[核+0]=vftable 指针域（次件闭合）")
    sec0()
    sec1()
    sec2()
    sec3()
    sec4()
    sec5()
    sec6()
    p("\n总计：%d PASS / %d FAIL" % (STATE["pass"], STATE["fail"]))
    out = "\n".join(BUF) + "\n"
    if args.write:
        if STATE["fail"]:
            print(out)
            raise SystemExit("存在 FAIL，拒绝写摘要")
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(out)
        print("written:", SUMMARY_OUT)
        print(out.splitlines()[-1])
        print("sha256:", hashlib.sha256(out.encode("utf-8")).hexdigest())
    elif args.check:
        with open(SUMMARY_OUT, "r", encoding="utf-8", newline="") as f:
            old = f.read()
        same = old == out
        print("check same =", same)
        if not same:
            import difflib
            for ln in list(difflib.unified_diff(old.splitlines(), out.splitlines(),
                                                lineterm=""))[:40]:
                print(ln)
        print("sha256:", hashlib.sha256(out.encode("utf-8")).hexdigest())
        raise SystemExit(0 if same else 1)
    else:
        print(out)


if __name__ == "__main__":
    main()
