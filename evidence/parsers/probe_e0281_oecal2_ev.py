# -*- coding: utf-8 -*-
r"""E-0281 OE/WE 键域旁旗表＋mgr 值域＋三邻体（2026-12-16，音频线轮 59
AUDIO-OECAL2-EV 续棒刀；消费轮 58 沿留⑥接转＝轮 57 沿留①②；零桥 capstone＋
PE 直读通道）。

任务面（audio 台账轮 59＝e0281 域件）＝
  ① 0x6fb6a4d0 枚举/旗表语义与 [mgr+0x10c] 值域定谳（mgr 单例域）
  ② FUN_6f7592a0/FUN_6f7593b0/FUN_6f759430 三邻体体级（轮 57「CBlightPuffs
    类域余面」标签→本轮 RTTI 精化＝CDoodads/CWorldObjects/非虚）

查库先行（零 REA job·命中即引用）：
  - 轮 57 定谳E（e0281.md E0281-ANIMCTX-EV 节）：CDoodads ctor +0x10c=
    FUN_6f703e20()＝mov eax,[ecx*4+0x6fb6a4d0];ret 取 tbl[6]=1；表 10 项读数
    {0,0,0,0,0,1,1,-1,1,1}＝枚举/旗表非 DB 指针表·语义归沿留＝本窗 ①。
  - e0229 L463：FUN_6f74a860=CDoodads ctor（+0x10c=FUN_6f703e20() DAT_6fb6a4d0
    表查）；e0229 L462：FUN_6f770fe0=CDoodads 全局单例 getter（DAT_6fbee15c）。
  - e0241 L24：「.doo」读器三表全谱＝CDoodads@0x6fa59c7c/CWorldObjects@0x6fa59ac8
    （RTTI .?AVCWorldObjects@@）/CBlightPuffs@0x6fa59e48；基 ctor=FUN_6f74a970
    装 CWorldObjects 表、CDoodads ctor 调基后覆写＝本轮 RTTI 走链 join。
  - e0279 L547：注册原语 FUN_6f179ce0（Storm!#580+FUN_6f179d50 写表 0x6fbe3c8c·
    callers 恰 6 含 0x6f707f00＝本窗注册环 join）；L578/L594：SMVerbose 空体
    FUN_6f179f20 callers 恰 4 含 0x6f707c00＝本窗命令处理器 join；L492：重建体
    11 站＋邻接 5 站宿主含 FUN_6f707f00＝本窗站 join；增补⑳：X 槽语义 3=整。
  - e0321 L42：运行时配置档表 [0x6fb6a310,0x6fb6a4d0) 56 项＝旗表前邻接边界。
  - e0332 L151：速率链 [精灵+0x190]→FUN_6f12fb80→FUN_6f77a500→[动画对象+0x48]
    ＝FUN_6f12fb80=动画速率设置体 join；e0302 L653/L660 同 join。
  - R57 定谳A/B caller 谱：FUN_6f7592a0 三站呼 FUN_6f6f1f50、FUN_6f7593b0/
    FUN_6f759430 各一站呼 FUN_6f6f21e0＝本窗三体 join。
  真空洞＝旗表语义/名表配对/写体通道/idx6 读者全谱/[mgr+0x10c] 值域/三邻体
  体级全库零在档＝本窗铺面。

定谳（详见 e0281.md 增补注记 2026-12-16 E0281-OECAL2-EV 节）：
  A. 0x6fb6a4d0＝7 项调试旗表（idx 0..6·默认 {0,0,0,0,0,1,1}；idx7..9 邻接
     静态 {-1,1,1} 无读者）。旗名/描述交替表 base 0x6fa53878（stride 8、
     {cmd@8k, desc@8k+4}）：k0 wenodel 'Disabling of map archive file deletion'
     /k1 mmhires 'High resolution minimap generation'/k2 mmfilter 'Minimap
     median filter'/k3 wenoanim 'Disabling of object animations'/k4
     debugimageload 'Display of image files loaded'/k5 combinecliffs 'Combine
     cliff model optimization'/k6 desthm 'Destructibles use height map'。
     轮 57「表 10 项」读法订正＝有效表界 7 项（idx≥7 无任何访问站）·登记不翻原文。
  B. 三访问原语：getter FUN_6f703e20（mov eax,[ecx*4+tbl];ret·E8 caller 恰 9 站
     七宿主）；翻转写体 FUN_6f705ee0（xor eax,eax;cmp [ecx*4+tbl],eax;sete al;
     mov 回写;ret·无序言短体·E8/imm32/槽三通道全零＝静态不可达死孪体）；
     消息翻转写体 FUN_6f707c00（置旗+sprintf '%s turned %s'（desc@0x6fa5387c
     +8k·ON 0x6f990814/OFF 0x6f990818）→FUN_6f179f20(&buf,0)（SMVerbose 空体
     e0279 join）→ret 1·imm32 引用恰 2＝0x6f7078a1（thunk 体 mov ecx 站）+
     0x6f707f21（注册环 push 站））。
  C. 注册环 FUN_6f707f00＝esi=0..6 七连注册：ecx=[esi*8+0x6fa53878]（cmd 名）·
     X 槽 [ebp-8]=3（整数读法·e0279 增补⑳ join）·X 槽内容 [ebp-4]=esi＝旗索引·
     标签 push 0x6fa54a14='WorldEdit'（节点 +0x3c）·handler=FUN_6f707c00·
     registrar=FUN_6f179ce0（E-0279 增补⑳ 域·Storm!#580）；FUN_6f707f00 自身
     E8 caller 恰 1 站 0x6f704405。⇒ 七命令＝SM 控制台命令（WorldEdit 组），
     分发经 FUN_6f179230 调 [节点+0x40]＝FUN_6f707c00(索引)。
  D. 读者谱＝getter 九站索引图 {0x6f71d8c4:5, 0x6f72410c:1, 0x6f74a92c:6,
     0x6f75185b:3, 0x6f75309d:1, 0x6f7531fd:1, 0x6f7536db:6, 0x6f753be8:6,
     0x6f758b38:6}；表直接 imm32 站恰 5＝{getter 自身, FUN_6f705ee0×2,
     FUN_6f707c00×2}。语义互证＝idx3 'Disabling of object animations'（默认 0
     ＝动画不禁用）门 FUN_6f751840 动画播放支；idx6 'desthm'（默认 1）族见 E；
     idx1 'High resolution minimap generation'（默认 0）读者三站宿主
     FUN_6f7240e0/FUN_6f752ff0 均 E8/imm32/槽三通道全零＝静态不可达宿主
     （R55 DAT_6fbed448 时序件同形先例）；idx5 'combinecliffs' 读者
     FUN_6f71d880←FUN_6f715ff0。idx0/2/4 无静态读者。
  E. idx6 消费四体＝①CDoodads ctor 站 0x6f74a931 mov [esi+0x10c],eax＝mgr
     +0x10c 缓存；②FUN_6f7536d0＝CDoodads vt+0x140（tbl[6]==0→返 -1 门）；③
     FUN_6f753be0＝CDoodads vt+0x138（三态：tbl[6]≠0→1；==0→[rec+0x87] bit0
     ?3:1）；④FUN_6f758b30＝CDoodads vt+0x94（槽 0x6fa59d10·imm32 恰 1·E8 零
     ＝虚分派）＝mgr 自身旗漂移检测刷新体：cmp [esi+0x10c],tbl[6]→不等则
     写回+FUN_6f75e0c0(this,0,0)（元素遍历刷新·e0314 join）。⇒ [mgr+0x10c]
     值域定谳＝tbl[6]（desthm 旗）缓存·域 {0,1}·ctor 取 1·vt+0x94 读比刷新；
     [obj+0x10c]（CBlightPuffs 实例）同域同构（fun_6f758ad0 ≠ 本旗读者——
     序言回扫坑订正见 G）。
  F. 三邻体体级（轮 57「CBlightPuffs 类域余面」标签→RTTI 精化）＝
     ①FUN_6f7592a0＝CDoodads vt+0x28（槽 0x6fa59ca4·[0x6f7592a0,0x6f75938d)）
     ＝装饰记录 birth/death 动画状态机：[rec+0x150] 状态 0..7 跳表
     0x6f759390 8 项 {0:0x6f7592c2 birth→FUN_6f12fb80(10.0)→state1／
     1,6:0x6f759318 1.0f+FUN_6f6f20b0 停播／2:0x6f759334 1.0f+death→state3／
     3:0x6f759363 death(0,1)→state4／4:0x6f75932f 空转／5,7:0x6f759380 委派
     FUN_6f759430／>7:0x6f75932a 停播不写态}＝与 FUN_6f759200（CBlightPuffs
     vt+0x28·轮 56）同构异类。
     ②FUN_6f7593b0＝CWorldObjects vt+0x28（槽 0x6fa59af0·[0x6f7593b0,0x6f759430)
     40 条·SEH cookie）＝按名播放分发体：vt+0x98 虚取名（buf 0x104）→空名早退
     →[rec+0x84] bit5 门选 FUN_6f6f21e0（随机选一）或 FUN_6f6f1ff0（e0332 S6.1
     join·体级归动画域窗）。
     ③FUN_6f759430＝非虚（E8 caller 恰 1＝0x6f759383∈FUN_6f7592a0·无槽）
     ＝CDoodads 自定义动画播放尾助（[0x6f759430,0x6f7594b3) 42 条 ret 4）：
     [rec+0x150]∈{5,7} 门→idx=[rec+0x154]≠-1→[this+0x148]（CArray<DoodadCustomAnim>
     ·R57 join）+idx*0x6c 元素→state7→state6 预写→[elem+4] 门选
     FUN_6f6f21e0/FUN_6f6f1ff0(elem+8 名,…)→命中零→state6。
  G. 附带发现＝FUN_6f758ad0＝CBlightPuffs vt+0x158（槽 0x6fa59fa0·[0x6f758ad0,
     0x6f758b1a) ret 0xc）＝寿命批量推进体：arg float×[0x6f95668c]→cvttss2si
     →[ecx+0x40] 计数×[ecx+0x44] 数组 stride 0x188 逐元素 [elem+0x84] bit24
     门→[elem+0x148]+=值（join R55 bit24 死态旗/R57 dtor +0x148 容器域/
     e0265 0x188 步带）；0x6f758b20 孤立 ret 0xc 桩。序言回扫坑订正＝0x6f758b30
     真体（push esi 序言）曾误归 FUN_6f758ad0（rfind 55 8b ec 命中前函数）。
  H. static unreachability＝FUN_6f752ff0（idx1 读者·两站）与 FUN_6f7240e0
     （idx1 读者）：E8/E9+imm32+槽三通道全零＝静态不可达（负结论三通道纪律）。

用法：python -I evidence/parsers/probe_e0281_oecal2_ev.py [--write|--check]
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

from probe_ui_audio_render_tail_static import Image  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-oecal2-ev.txt")
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

LINES = []
CHECKS = []


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))


def n(s):
    return s.replace(" ", "")


def off2va(img, o):
    for nm, v, vs, ra, rs in img.secs:
        if ra <= o < ra + rs:
            return v + (o - ra)
    return None


def pin(img, va, want):
    got = list(img.md.disasm(img.r(va, 16), va))[:1]
    got = n("%s %s" % (got[0].mnemonic, got[0].op_str)) if got else None
    ok = got == n(want)
    check("pin:%08x" % va, ok, "got %r want %r" % (got, n(want)))
    return ok


def u32at(img, va):
    o = img.off(va)
    return struct.unpack_from("<I", img.data, o)[0] if o is not None else None


def cstr(img, va, cap=100):
    o = img.off(va)
    if o is None:
        return b""
    b = img.data[o:o + cap]
    z = b.find(b"\x00")
    return b[:z if z >= 0 else cap]


def body(img, entry, maxn=400):
    d = img.data
    va = entry
    out = []
    while len(out) < maxn:
        o = img.off(va)
        if o is None:
            break
        try:
            i = next(img.md.disasm(d[o:o + 16], va))
        except StopIteration:
            break
        txt = "%s %s" % (i.mnemonic, i.op_str)
        out.append((va, txt, i.size))
        if i.mnemonic == "ret":
            nxt = d[o + i.size:o + i.size + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                return out
        va += i.size
    return out


def e89_census(img, target):
    d = img.data
    _nm, tva, tvs, tra, trs = img.text
    hits = []
    for i in range(tra, tra + trs - 4):
        op = d[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", d, i + 1)[0]
            if tva + (i - tra) + 5 + rel == target:
                hits.append(tva + (i - tra))
    return hits


def imm32_hits(img, val):
    d = img.data
    hits = []
    i = d.find(struct.pack("<I", val))
    while i >= 0:
        hits.append(i)
        i = d.find(struct.pack("<I", val), i + 1)
    return hits


def imm32_va(img, val):
    return [off2va(img, o) for o in imm32_hits(img, val)]


def prologue_of(img, site):
    d = img.data
    _nm, tva, tvs, tra, trs = img.text
    so = img.off(site)
    i = d.rfind(b"\x55\x8b\xec", tra, so)
    return (tva + (i - tra)) if i >= 0 else None


def lin(img, va, end):
    d = img.data
    out = []
    while va < end:
        o = img.off(va)
        if o is None:
            break
        try:
            i = next(img.md.disasm(d[o:o + 16], va))
        except StopIteration:
            break
        out.append((va, "%s %s" % (i.mnemonic, i.op_str), i.size))
        va += i.size
    return out


def idx_backscan(img, site, idx):
    """assert b9 <idx> within 40 bytes before site (mov ecx, imm32; ctor gap=31)."""
    d = img.data
    o = img.off(site)
    pat = struct.pack("<BI", 0xB9, idx)
    window = d[max(o - 40, 0):o]
    return window.find(pat) >= 0


TBL = 0x6FB6A4D0
F_GET = 0x6F703E20
F_TOG = 0x6F705EE0
F_SET = 0x6F707C00
F_REG = 0x6F707F00
F_REGPRIM = 0x6F179CE0
F_92A0 = 0x6F7592A0
F_93B0 = 0x6F7593B0
F_9430 = 0x6F759430
F_8B30 = 0x6F758B30
F_8AD0 = 0x6F758AD0
VT_CD = 0x6FA59C7C
VT_CWO = 0x6FA59AC8
VT_CBP = 0x6FA59E48


def run_s0():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    ok = sha == GAME_SHA
    check("s0:game_sha", ok, sha)
    w("== S0 Game.dll sha256 门 ==")
    w("  %s＝%s" % (sha, "OK" if ok else "MISMATCH"))


def run_s1(img):
    w("== S1 0x6fb6a4d0 旗表 7 项＋旗名/描述交替表 ==")
    vals = [u32at(img, TBL + 4 * k) for k in range(7)]
    ok = vals == [0, 0, 0, 0, 0, 1, 1]
    check("s1:tbl7", ok, str(vals))
    tail = [u32at(img, TBL + 28 + 4 * k) for k in range(3)]
    ok_t = tail == [0xFFFFFFFF, 1, 1]
    check("s1:tail3_statics", ok_t, str(tail))
    w("  tbl[0..6]＝%s（默认 desthm/combinecliffs 置位）＝%s；idx7..9 邻接静态＝%s"
      "（无任何访问站·轮 57『表 10 项』读法订正＝有效界 7 项）"
      % (vals, "OK" if ok else "MISMATCH", ["0x%x" % (v & 0xFFFFFFFF) for v in tail]))
    names = ["wenodel", "mmhires", "mmfilter", "wenoanim", "debugimageload",
             "combinecliffs", "desthm"]
    descs = ["Disabling of map archive file deletion",
             "High resolution minimap generation",
             "Minimap median filter",
             "Disabling of object animations",
             "Display of image files loaded",
             "Combine cliff model optimization",
             "Destructibles use height map"]
    ok_all = True
    for k in range(7):
        cp = u32at(img, 0x6FA53878 + 8 * k)
        dp = u32at(img, 0x6FA53878 + 8 * k + 4)
        okk = (cstr(img, cp) == names[k].encode() and
               cstr(img, dp) == descs[k].encode())
        ok_all = ok_all and okk
        check("s1:name%d" % k, okk, "%r/%r" % (cstr(img, cp), cstr(img, dp)))
    check("s1:msgbase_station", pin(img, 0x6F707C3A,
                                    "push dword ptr [edx*8 + 0x6fa5387c]"),
          "desc 推参站")
    w("  交替表 {cmd@8k+0x6fa53878, desc@8k+4} 七项全钉＝%s（wenodel/mmhires/"
      "mmfilter/wenoanim/debugimageload/combinecliffs/desthm）；消息推参站 "
      "0x6f707c3a（imm32 位 0x6f707c3d）[edx*8+0x6fa5387c]＝desc@8k+4 别名基＝OK" % ("OK" if ok_all else "MISMATCH"))


def run_s2(img):
    w("== S2 三访问原语 ==")
    ins = body(img, F_GET)
    ok_len = len(ins) == 2
    check("s2:get_len2", ok_len, "len=%d" % len(ins))
    ok_p = (pin(img, 0x6F703E20, "mov eax, dword ptr [ecx*4 + 0x6fb6a4d0]") and
            pin(img, 0x6F703E27, "ret"))
    w("  getter FUN_6f703e20＝2 条（mov eax,[ecx*4+tbl];ret）＝%s"
      % ("OK" if ok_len and ok_p else "MISMATCH"))
    ok_t = (pin(img, 0x6F705EE0, "xor eax, eax") and
            pin(img, 0x6F705EE2, "cmp dword ptr [ecx*4 + 0x6fb6a4d0], eax") and
            pin(img, 0x6F705EE9, "sete al") and
            pin(img, 0x6F705EEC, "mov dword ptr [ecx*4 + 0x6fb6a4d0], eax") and
            pin(img, 0x6F705EF3, "ret"))
    e8t = e89_census(img, F_TOG)
    imt = [v for v in imm32_va(img, F_TOG) if v]
    ok_tz = e8t == [] and imt == []
    check("s2:tog_pins", ok_t, "5 站")
    check("s2:tog_dead", ok_tz, "e8=%d imm32=%d" % (len(e8t), len(imt)))
    w("  翻转写体 FUN_6f705ee0＝无序言短体 5 站钉＝%s·E8/imm32 全零＝%s"
      "（sete al 翻转置位·静态不可达死孪体·负结论双通道）"
      % ("OK" if ok_t else "MISMATCH", "OK" if ok_tz else "MISMATCH"))
    pins = [
        (0x6F707C13, "mov edx, dword ptr [ebp + 8]"),
        (0x6F707C19, "mov eax, 0x6f990814"),
        (0x6F707C1E, "mov esi, 0x6f990818"),
        (0x6F707C23, "cmp dword ptr [edx*4 + 0x6fb6a4d0], ecx"),
        (0x6F707C2A, "sete cl"),
        (0x6F707C2F, "mov dword ptr [edx*4 + 0x6fb6a4d0], ecx"),
        (0x6F707C36, "cmove eax, esi"),
        (0x6F707C3A, "push dword ptr [edx*8 + 0x6fa5387c]"),
        (0x6F707C47, "push 0x6fa575bc"),
        (0x6F707C52, "call 0x6f1205d4"),
        (0x6F707C62, "call 0x6f179f20"),
        (0x6F707C7A, "ret"),
    ]
    ok_s = all(pin(img, va, want) for va, want in pins)
    ok_str = (cstr(img, 0x6F990814) == b"ON" and cstr(img, 0x6F990818) == b"OFF"
              and cstr(img, 0x6FA575BC) == b"%s turned %s")
    refs = [v for v in imm32_va(img, F_SET) if v]
    ok_r = sorted(refs) == [0x6F7078A1, 0x6F707F21]
    check("s2:set_pins", ok_s, "12 站")
    check("s2:set_strings", ok_str, "ON/OFF/fmt")
    check("s2:set_refs2", ok_r, str([hex(x) for x in refs]))
    w("  消息翻转写体 FUN_6f707c00＝12 站钉＝%s（置旗 cl=(old==0)→sprintf "
      "'%%s turned %%s'(desc,ON 0x6f990814/OFF 0x6f990818)→FUN_6f179f20(&buf,0)"
      "＝SMVerbose 空体 e0279 L578 join→ret 1）；imm32 引用恰 2＝%s（0x6f7078a1"
      " thunk 体 mov ecx 站＋0x6f707f21 注册环 push 站）"
      % ("OK" if ok_s and ok_str else "MISMATCH", "OK" if ok_r else "MISMATCH"))


def run_s3(img):
    w("== S3 注册环 FUN_6f707f00＝SM 控制台七连注册 ==")
    pins = [
        (0x6F707F10, "mov ecx, dword ptr [esi*8 + 0x6fa53878]"),
        (0x6F707F1A, "push 0x6fa54a14"),
        (0x6F707F20, "push 0x6f707c00"),
        (0x6F707F2A, "mov dword ptr [ebp - 8], 3"),
        (0x6F707F32, "mov edx, 1"),
        (0x6F707F37, "mov dword ptr [ebp - 4], esi"),
        (0x6F707F3A, "call 0x6f179ce0"),
        (0x6F707F40, "cmp esi, 7"),
        (0x6F707F43, "jl 0x6f707f10"),
    ]
    ok_p = all(pin(img, va, want) for va, want in pins)
    ok_lbl = cstr(img, 0x6FA54A14) == b"WorldEdit"
    cal = e89_census(img, F_REG)
    ok_c = cal == [0x6F704405]
    prim = e89_census(img, F_REGPRIM)
    ok_j = 0x6F707F00 in [prologue_of(img, s) or 0 for s in prim]
    set6 = sorted(set(prologue_of(img, s) or 0 for s in prim))
    ok_set6 = (set6 == sorted([0x6F339DF0, 0x6F35D2D0, 0x6F707F00, 0x6F736200,
                               0x6F743AA0]) and len(prim) == 16)
    check("s3:reg_pins", ok_p, "9 站")
    check("s3:label", ok_lbl, repr(cstr(img, 0x6FA54A14)))
    check("s3:reg_caller", ok_c, str([hex(x) for x in cal]))
    check("s3:prim_join", ok_j, "FUN_6f707f00∈FUN_6f179ce0 callers")
    check("s3:prim_set6", ok_set6, "stations=%d %s" % (len(prim), [hex(x) for x in set6]))
    w("  注册环＝9 站钉＝%s（esi=0..6：ecx=cmd[esi*8+0x6fa53878]·X 槽 [ebp-8]=3"
      "（整读法·e0279 增补⑳）·X 槽内容 [ebp-4]=esi＝旗索引·标签 'WorldEdit'"
      "（0x6fa54a14·节点+0x3c）·handler=FUN_6f707c00·registrar=FUN_6f179ce0）"
      "；FUN_6f707f00 E8 caller 恰 1＝0x6f704405＝%s；registrar 站数恰 6（rfind 宿主集五值＝0x6f339df0/0x6f35d2d0/0x6f707f00/"
      "0x6f736200/0x6f743aa0·e0279 L547 REA 直查 0x6f736280/0x6f743ae0 两站分野"
      "＝序言回扫合并·在档勘正候选既有）＝%s"
      % ("OK" if ok_p and ok_lbl else "MISMATCH", "OK" if ok_c else "MISMATCH",
         "OK" if ok_j and ok_set6 else "MISMATCH"))


def run_s4(img):
    w("== S4 读者谱＝getter 九站索引图＋表直接站 ==")
    idxmap = [(0x6F71D8C4, 5), (0x6F72410C, 1), (0x6F74A92C, 6), (0x6F75185B, 3),
              (0x6F75309D, 1), (0x6F7531FD, 1), (0x6F7536DB, 6), (0x6F753BE8, 6),
              (0x6F758B38, 6)]
    ok_all = True
    for site, idx in idxmap:
        okk = idx_backscan(img, site, idx)
        ok_all = ok_all and okk
        check("s4:idx@%08x=%d" % (site, idx), okk, "")
    e8 = e89_census(img, F_GET)
    ok_e = e8 == [s for s, _i in idxmap]
    hosts = sorted(set(prologue_of(img, s) or 0 for s in e8))
    ok_h = hosts == sorted([0x6F71D880, 0x6F7240E0, 0x6F74A860, 0x6F751840,
                            0x6F752FF0, 0x6F7536D0, 0x6F753BE0, 0x6F758AD0])
    direct = [v for v in imm32_va(img, TBL) if v and 0x6F400000 <= v < 0x6F800000]
    ok_d = sorted(direct) == sorted([0x6F703E23, 0x6F705EE5, 0x6F705EEF,
                                     0x6F707C26, 0x6F707C32])
    check("s4:e8_nine", ok_e, str([hex(x) for x in e8]))
    check("s4:hosts7", ok_h, str([hex(x) for x in hosts]))
    check("s4:direct5", ok_d, str([hex(x) for x in direct]))
    w("  getter E8 caller 恰 9 站索引图＝%s（{71d8c4:5, 72410c:1, 74a92c:6, "
      "75185b:3, 75309d:1, 7531fd:1, 7536db:6, 753be8:6, 758b38:6}·mov ecx,imm "
      "回扫 40B 钉〔ctor gap=31B〕）；宿主集 7＝%s（prologue 回扫值·0x6f758b30 真体归属见 S5）；"
      "表直接 imm32 站恰 5＝%s（getter 自身＋FUN_6f705ee0×2＋FUN_6f707c00×2）"
      % ("OK" if ok_all and ok_e else "MISMATCH", "OK" if ok_h else "MISMATCH",
         "OK" if ok_d else "MISMATCH"))


def run_s5(img):
    w("== S5 idx6（desthm）消费四体＝[mgr+0x10c] 值域 ==")
    ok = True
    ok &= pin(img, 0x6F74A931, "mov dword ptr [esi + 0x10c], eax")
    check("s5:ctor_station", ok, "0x6f74a931")
    p1 = [(0x6F7536D6, "mov ecx, 6"), (0x6F7536DB, "call 0x6f703e20"),
          (0x6F7536E2, "jne 0x6f7536ec"), (0x6F7536E4, "or eax, 0xffffffff"),
          (0x6F7536E9, "ret 4"), (0x6F7536EF, "test byte ptr [ecx + 0x87], 1")]
    ok1 = all(pin(img, va, want) for va, want in p1)
    check("s5:7536d0", ok1, "6 站")
    p2 = [(0x6F753BE3, "mov ecx, 6"), (0x6F753BE8, "call 0x6f703e20"),
          (0x6F753BFB, "mov eax, 3"), (0x6F753C02, "mov eax, 1"),
          (0x6F753C08, "ret 4")]
    ok2 = all(pin(img, va, want) for va, want in p2)
    check("s5:753be0", ok2, "5 站")
    p3 = [(0x6F758B30, "push esi"), (0x6F758B31, "mov esi, ecx"),
          (0x6F758B33, "mov ecx, 6"), (0x6F758B38, "call 0x6f703e20"),
          (0x6F758B3D, "cmp dword ptr [esi + 0x10c], eax"),
          (0x6F758B4B, "mov dword ptr [esi + 0x10c], eax"),
          (0x6F758B51, "call 0x6f75e0c0"), (0x6F758B57, "ret")]
    ok3 = all(pin(img, va, want) for va, want in p3)
    check("s5:758b30", ok3, "8 站")
    slot94 = u32at(img, VT_CD + 0x94)
    ok94 = slot94 == F_8B30
    check("s5:slot_94", ok94, hex(slot94 or 0))
    ref = [v for v in imm32_va(img, F_8B30) if v]
    ok_r = ref == [VT_CD + 0x94]
    e8b = e89_census(img, F_8B30)
    ok_e = e8b == []
    check("s5:8b30_slotonly", ok_r and ok_e,
          "imm32=%s e8=%d" % ([hex(x) for x in ref], len(e8b)))
    w("  idx6 消费四体＝ctor 站 0x6f74a931（mgr+0x10c 缓存写）＋FUN_6f7536d0="
      "CDoodads vt+0x140（tbl[6]==0→-1 门·6 站）＋FUN_6f753be0=CDoodads "
      "vt+0x138（三态 1/3·5 站）＋FUN_6f758b30=CDoodads vt+0x94（槽 "
      "0x6fa59d10 恰 1·E8 零＝虚分派·cmp [esi+0x10c],tbl[6] 漂移检测→写回+"
      "FUN_6f75e0c0(this,0,0) 刷新）＝%s ⇒ [mgr+0x10c] 值域定谳＝tbl[6] 缓存"
      "·域 {0,1}·ctor 取 1"
      % ("OK" if ok and ok1 and ok2 and ok3 and ok94 and ok_r and ok_e
         else "MISMATCH"))


def run_s6(img):
    w("== S6 [obj+0x10c] 全文件 census（字节级 disp32 扫＋指令级 vetting） ==")
    d = img.data
    _nm, tva, tvs, tra, trs = img.text
    found = []
    for i in range(tra, tra + trs - 4):
        if d[i] == 0x0C and d[i + 1] == 0x01 and d[i + 2] == 0x00 and d[i + 3] == 0x00:
            for back in (1, 2, 3, 4):
                va = tva + (i - back - tra)
                o = img.off(va)
                if o is None:
                    continue
                try:
                    ii = next(img.md.disasm(d[o:o + 16], va))
                except StopIteration:
                    continue
                txt = "%s %s" % (ii.mnemonic, ii.op_str)
                if ii.address + ii.size == tva + (i + 4 - tra) and "0x10c]" in txt:
                    found.append((va, txt))
                    break
    seen = set()
    stations = []
    for va, txt in found:
        if va in seen:
            continue
        seen.add(va)
        stations.append((va, txt))
    band = [va for va, t in stations
            if 0x6F74A000 <= va < 0x6F760000 and not t.startswith("call dword ptr")]
    ok_b = sorted(band) == [0x6F74A931, 0x6F758B3D, 0x6F758B4B]
    check("s6:band3", ok_b, str([hex(x) for x in sorted(band)]))
    check("s6:total", len(stations) == 585, "total=%d" % len(stations))
    w("  全文件 [reg+0x10c] 指令级站恰 %d（含 UI/动画域他对象）；CDoodads/"
      "CBlightPuffs 域带 [0x6f74a000,0x6f760000) 非 call 形恰 3＝%s（ctor 写 "
      "0x6f74a931＋FUN_6f758b30 比对/写回 0x6f758b3d/0x6f758b4b）＝%s"
      % (len(stations), [hex(x) for x in sorted(band)], "OK" if ok_b else "MISMATCH"))


def run_s7(img):
    w("== S7 FUN_6f7592a0＝CDoodads vt+0x28＝birth/death 动画状态机 ==")
    slot = [v for v in imm32_va(img, F_92A0) if v and 0x6FA00000 <= v < 0x6FB00000]
    ok_s = slot == [0x6FA59CA4]
    check("s7:slot", ok_s, str([hex(x) for x in slot]))
    tdva = u32at(img, (u32at(img, 0x6FA59C78) or 0) + 0xC)
    ok_td = cstr(img, tdva + 8) == b".?AVCDoodads@@"
    check("s7:td", ok_td, repr(cstr(img, tdva)))
    jt = [u32at(img, 0x6F759390 + 4 * k) for k in range(8)]
    ok_j = jt == [0x6F7592C2, 0x6F759318, 0x6F759334, 0x6F759363, 0x6F75932F,
                  0x6F759380, 0x6F75932F, 0x6F759380]
    check("s7:jumptable", ok_j, str([hex(x) for x in jt]))
    pins = [
        (0x6F7592A4, "mov esi, dword ptr [ebp + 8]"),
        (0x6F7592A7, "mov edx, ecx"),
        (0x6F7592A9, "mov ecx, dword ptr [esi + 0x58]"),
        (0x6F7592B0, "mov eax, dword ptr [esi + 0x150]"),
        (0x6F7592B6, "cmp eax, 7"),
        (0x6F7592BB, "jmp dword ptr [eax*4 + 0x6f759390]"),
        (0x6F7592C6, "mov edx, 0x6f98a388"),
        (0x6F7592CB, "call 0x6f6f1f50"),
        (0x6F7592DA, "mov dword ptr [esp], 0x41200000"),
        (0x6F7592E1, "call 0x6f12fb80"),
        (0x6F7592E6, "mov dword ptr [esi + 0x150], 1"),
        (0x6F7592F5, "mov dword ptr [esp], 0x3f800000"),
        (0x6F759304, "call 0x6f6f20b0"),
        (0x6F759346, "mov edx, 0x6f98a390"),
        (0x6F75934F, "call 0x6f6f1f50"),
        (0x6F759354, "mov dword ptr [esi + 0x150], 3"),
        (0x6F75936C, "mov dword ptr [esi + 0x150], 4"),
        (0x6F759376, "call 0x6f6f1f50"),
        (0x6F759383, "call 0x6f759430"),
        (0x6F75938A, "ret 4"),
    ]
    ok_p = all(pin(img, va, want) for va, want in pins)
    ok_str = (cstr(img, 0x6F98A388) == b"birth" and cstr(img, 0x6F98A390) == b"death")
    check("s7:body_pins", ok_p, "20 站")
    check("s7:strings", ok_str, "birth/death")
    w("  体界 [0x6f7592a0,0x6f75938d)·槽 0x6fa59ca4＝CDoodads vft+0x28（COL TD "
      "%s）＝%s；[rec+0x150] 0..7 跳表 8 项＝%s（0:birth→FUN_6f12fb80(10.0f)"
      "→state1／1,6:1.0f+FUN_6f6f20b0 停播／2:1.0f+death→state3／3:death(0,1)"
      "→state4／4:空转／5,7:委派 FUN_6f759430／>7:0x6f75932a 停播不写态）·"
      "20 站钉＝%s·birth/death 串＝%s＝FUN_6f759200（CBlightPuffs vt+0x28·"
      "轮 56）同构异类"
      % (cstr(img, tdva + 8).decode(), "OK" if ok_s and ok_td else "MISMATCH",
         "OK" if ok_j else "MISMATCH", "OK" if ok_p else "MISMATCH",
         "OK" if ok_str else "MISMATCH"))


def run_s8(img):
    w("== S8 FUN_6f7593b0＝CWorldObjects vt+0x28＝按名播放分发体 ==")
    slot = [v for v in imm32_va(img, F_93B0) if v and 0x6FA00000 <= v < 0x6FB00000]
    ok_s = slot == [0x6FA59AF0]
    check("s8:slot", ok_s, str([hex(x) for x in slot]))
    tdva = u32at(img, (u32at(img, 0x6FA59AC4) or 0) + 0xC)
    ok_td = cstr(img, tdva + 8) == b".?AVCWorldObjects@@"
    check("s8:td", ok_td, repr(cstr(img, tdva)))
    ins = lin(img, F_93B0, 0x6F759430)
    ok_len = len(ins) == 40
    check("s8:len40", ok_len, "len=%d" % len(ins))
    pins = [
        (0x6F7593C3, "mov eax, dword ptr [ecx]"),
        (0x6F7593DD, "call dword ptr [eax + 0x98]"),
        (0x6F7593E3, "cmp byte ptr [ebp - 0x108], 0"),
        (0x6F7593EC, "test byte ptr [esi + 0x84], 0x20"),
        (0x6F7593F9, "mov ecx, dword ptr [esi + 0x58]"),
        (0x6F759404, "call 0x6f6f21e0"),
        (0x6F75941A, "call 0x6f6f1ff0"),
        (0x6F75940F, "call 0x6f771125"),
        (0x6F759417, "ret 4"),
    ]
    ok_p = all(pin(img, va, want) for va, want in pins)
    check("s8:body_pins", ok_p, "9 站")
    w("  体界 [0x6f7593b0,0x6f759430) 40 条·槽 0x6fa59af0＝CWorldObjects "
      "vft+0x28（COL TD %s）＝%s；vt+0x98 虚取名（buf 0x104）→空名早退→"
      "[rec+0x84] bit5 门选 FUN_6f6f21e0（随机选一）/FUN_6f6f1ff0（e0332 "
      "S6.1 join·体级归动画域窗）＝%s"
      % (cstr(img, tdva + 8).decode(), "OK" if ok_s and ok_td and ok_len else "MISMATCH",
         "OK" if ok_p else "MISMATCH"))


def run_s9(img):
    w("== S9 FUN_6f759430＝非虚＝CDoodads 自定义动画播放尾助 ==")
    cal = e89_census(img, F_9430)
    ok_c = cal == [0x6F759383]
    check("s9:caller1", ok_c, str([hex(x) for x in cal]))
    slot = [v for v in imm32_va(img, F_9430) if v and 0x6FA00000 <= v < 0x6FB00000]
    ok_s = slot == []
    check("s9:no_slot", ok_s, str([hex(x) for x in slot]))
    ins = lin(img, F_9430, 0x6F7594B3)
    ok_len = len(ins) == 42
    check("s9:len42", ok_len, "len=%d" % len(ins))
    pins = [
        (0x6F75943A, "mov eax, dword ptr [esi + 0x150]"),
        (0x6F759440, "cmp eax, 5"),
        (0x6F759445, "cmp eax, 7"),
        (0x6F75944A, "mov ecx, dword ptr [esi + 0x154]"),
        (0x6F759450, "cmp ecx, -1"),
        (0x6F759455, "imul edx, ecx, 0x6c"),
        (0x6F759461, "add edx, dword ptr [edi + 0x148]"),
        (0x6F75946A, "sete cl"),
        (0x6F759471, "mov dword ptr [esi + 0x150], 6"),
        (0x6F75947B, "cmp dword ptr [edx + 4], 0"),
        (0x6F75948E, "call 0x6f6f21e0"),
        (0x6F759498, "call 0x6f6f1ff0"),
        (0x6F7594A3, "mov dword ptr [esi + 0x150], 6"),
        (0x6F7594B0, "ret 4"),
    ]
    ok_p = all(pin(img, va, want) for va, want in pins)
    check("s9:body_pins", ok_p, "14 站")
    w("  体界 [0x6f759430,0x6f7594b3) 42 条 ret 4·E8 caller 恰 1＝0x6f759383"
      "∈FUN_6f7592a0·无槽＝%s；[rec+0x150]∈{5,7} 门→idx=[rec+0x154]≠-1→"
      "[this+0x148]+idx*0x6c（CArray<DoodadCustomAnim>·R57 join）→state7 预写 "
      "state6→[elem+4] 门选 FUN_6f6f21e0/FUN_6f6f1ff0(elem+8 名)→命中零→"
      "state6＝%s" % ("OK" if ok_c and ok_s and ok_len else "MISMATCH",
                      "OK" if ok_p else "MISMATCH"))


def run_s10(img):
    w("== S10 静态不可达负结论三通道＋附带 FUN_6f758ad0 体级 ==")
    for fn in (0x6F752FF0, 0x6F7240E0):
        e8 = e89_census(img, fn)
        im = [v for v in imm32_va(img, fn) if v]
        sl = [v for v in imm32_va(img, fn) if v and 0x6FA00000 <= v < 0x6FB00000]
        ok = e8 == [] and im == [] and sl == []
        check("s10:dead_%08x" % fn, ok,
              "e8=%d imm32=%d slot=%d" % (len(e8), len(im), len(sl)))
        w("  FUN_%08x（idx1 读者宿主）E8/E9＝%d·imm32＝%d·槽＝%d ⇒ 静态不可达"
          "（R55 时序件同形三通道先例）＝%s" % (fn, len(e8), len(im), len(sl),
                                                "OK" if ok else "MISMATCH"))
    slot = [v for v in imm32_va(img, F_8AD0) if v and 0x6FA00000 <= v < 0x6FB00000]
    ok_s = slot == [0x6FA59FA0]
    check("s10:8ad0_slot", ok_s, str([hex(x) for x in slot]))
    tdva = u32at(img, (u32at(img, VT_CBP - 4) or 0) + 0xC)
    ok_td = cstr(img, tdva + 8) == b".?AVCBlightPuffs@@"
    check("s10:8ad0_td", ok_td, repr(cstr(img, tdva)))
    pins = [
        (0x6F758AD0, "push ebp"),
        (0x6F758AD3, "movss xmm0, dword ptr [ebp + 0x10]"),
        (0x6F758ADA, "mulss xmm0, dword ptr [0x6f95668c]"),
        (0x6F758AE3, "cvttss2si esi, xmm0"),
        (0x6F758AF3, "imul eax, dword ptr [eax + edx*4], 0x188"),
        (0x6F758AFD, "test dword ptr [eax + 0x84], 0x1000000"),
        (0x6F758B09, "add dword ptr [eax + 0x148], esi"),
        (0x6F758B17, "ret 0xc"),
    ]
    ok_p = all(pin(img, va, want) for va, want in pins)
    check("s10:8ad0_pins", ok_p, "8 站")
    w("  附带＝FUN_6f758ad0＝CBlightPuffs vt+0x158（槽 0x6fa59fa0·TD %s）＝寿命"
      "批量推进体（arg float×[0x6f95668c]→cvttss2si→[ecx+0x40]×[ecx+0x44] "
      "stride 0x188 逐元素 bit24 门→[elem+0x148]+=值·ret 0xc·8 站钉＝%s；join "
      "R55 bit24/R57 +0x148/e0265 0x188 步带）；序言回扫坑订正＝0x6f758b30 真体"
      "（push esi 序言）非 FUN_6f758ad0 延续＝S5 归属"
      % (cstr(img, tdva + 8).decode(), "OK" if ok_s and ok_td and ok_p else "MISMATCH"))


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_oecal2_ev.py [--write|--check]")
        return 2
    run_s0()
    img = Image(GAME_DLL)
    run_s1(img)
    run_s2(img)
    run_s3(img)
    run_s4(img)
    run_s5(img)
    run_s6(img)
    run_s7(img)
    run_s8(img)
    run_s9(img)
    run_s10(img)
    text = "\n".join(LINES) + "\n"
    reds = [c for c in CHECKS if not c[1]]
    if WRITE:
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s (%d lines)" % (SUMM, len(LINES)))
    print("checks: %d total, %d red" % (len(CHECKS), len(reds)))
    for c in reds:
        print("RED %s %s" % (c[0], c[2]))
    return 1 if reds else 0


if __name__ == "__main__":
    sys.exit(main())
