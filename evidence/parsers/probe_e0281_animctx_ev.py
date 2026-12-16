# -*- coding: utf-8 -*-
r"""E-0281 动画控制器域＋ctor/dtor＋R3/R4 残面（2026-12-16，音频线轮 57
AUDIO-TAIL2-EV；消费轮 56 沿留②③⑤ e0281 域件；零桥 capstone＋PE 直读通道）。

任务面（audio 台账轮 56 沿留②③⑤＝e0281 域件）＝
  ② CDoodads ctor 双站（0x6f74a893/0x6f74bedc）宿主函数体级＝mgr 单例域按需
  ③ FUN_6f6f1f50/FUN_6f6f21e0（动画播放/停止助写体）体级与 [rec+0x58] 动画控制
    器域＋FUN_6f74dfb0 全体级＝动画/旗域消费按需
  ⑤ e0281 余残面（R1/R3/R4）＝R3 FUN_6f6d6ab0 体级＋R4 FUN_6f6db730 归属
    （R1 单位挂接站＝132 调用大面维持原样另刀）

查库先行（零 REA job·命中即引用）：
  - 轮 56 定谳C：FUN_6f759200 state0/state1 调 FUN_6f6f1f50([rec+0x58],名,0,0)／
    FUN_6f6f21e0([rec+0x58],名,0,0,0)＝本窗两体调用语境。
  - e0332-unitanim-static S6.1：FUN_6f6f1f50/6f6f20b0/6f6f21e0＝FUN_6f12fa70（模型
    置序入口）E8 直调 15 站宿主名单＝本窗体级 join。
  - e0300.md:2512：岸波回调 0x6f743c40 立刻 call 6f6f21e0(ecx=model,edx="stand")＝
    本窗 caller 0x6f743c4b join。
  - e0298:697：FUN_6f74dfb0＝生成宿主 FUN_6f758300 param_3!=0 支「地形高度施加」
    （FUN_6f727ee0 水/悬崖旗＋FUN_6f72fd50）＝本窗体级正面 join。
  - 轮 55 定谳B：0x6f74e073 整覆写站宿主＝FUN_6f74dfb0＝本窗体界内站级 join；
    FUN_6f74a970@0x6f74aa59 mov 清零站宿主＝本窗 ctor 链 join。
  - e0281 事实C：FUN_6f6d5f60 预缓存走查器调 FUN_6f6d6ab0 第二缓冲〔portrait 域，
    R3〕＝本窗 caller 0x6f6d6020 join＋语义升级。
  - e0249 面①：DB vt+0x14 取值原语＝R4 FUN_6f6db730 call [eax+0x14] join。
  - AUDIO-EV10（e0279 增补㉒）：Storm!Ordinal_509＝_strnicmp 名门折叠＝F1F50/F21E0
    序列名匹配 join；e0279 增补㉓：count=0x7fffffff 仅装载常量＝F1F50 同款。
  - e0134 EV22②：Storm!Ordinal_578＝sprintf 拼径原语＝R3 族 7/8/9 尾段拼径 join。
  - e0279 增补㉔：0x6f120688=Ordinal_507 strdup／0x6f1205ce=Ordinal_403 释放 thunk＝
    本窗 IAT 复证。
  真空洞＝七件体级全库零在档＝本窗铺面。

定谳（详见 e0281.md 增补注记 2026-12-16 E0281-ANIMCTX-EV 节）：
  A. FUN_6f6f1f50＝动画序列按名匹配置序播放助写体（69 条 [0x6f6f1f50,0x6f6f1feb)
     ret 8·thiscall ecx=控制器 edx=名串＋栈参{arg1,arg2}）＝FUN_6f12f610 取序列数
     →逐序列 FUN_6f12f630 取名→Storm!Ordinal_509(序列名,名串,0x7fffffff) 折叠匹配
     →命中 FUN_6f12fa70(控制器,序号,0) 置序＋FUN_6f12f500 播放＋arg2 出参写
     not(loop)&1→返 1；未命中返 0（0x6f7fffffff count＝e0279 增补㉓同款常量）。
  B. FUN_6f6f21e0＝同名命中收集＋随机选一播放助写体（168 条
     [0x6f6f21e0,0x6f6f23a7) ret 0xc·SEH cookie）＝Ordinal_506 取名长→逐序列
     Ordinal_509(名,count) 匹配→命中收集 CArray<ObjectChance> {seq,时长×100.0
     截整}（TD '.?AUObjectChance@@'@0x6fbb338c）→FUN_6f7011a0 随机选一→
     FUN_6f12fa70/FUN_6f12f500 置序播放→Ordinal_403 释放容器→返 ebx（1=命中）。
  C. [rec+0x58]＝动画控制器对象槽＝FUN_6f12f610/630/fa70/f500 置序播放原语族 this
     （FUN_6f759200 读站 0x6f75922d/0x6f759266）＋写方谱＝init 清零 FUN_6f74a970
     站 0x6f74aa06＋模板拷贝 FUN_6f750bc0 站 0x6f750c10（e0298 生成链 join）。
  D. FUN_6f74dfb0＝装饰记录地形吸附刷新体（117 条 [0x6f74dfb0,0x6f74e117) ret 4
     双出口）＝bit3 早退零／bit17/bit6 门→FUN_6f727ee0(&z,&rec+0xc) 水/悬崖查→
     bit18 or 0x40000/and 0xfffbffff 重写（站 0x6f74e073＝轮 55 join）→
     FUN_6f72fd50 地形高施加 rec+0x14／FUN_6f74fdb0 备源→|Δz|<2^-22 阈值
     （0x6f95a884）门→超阈 FUN_6f75e300 通知返 1。＝e0298「地形高度施加」正面；
     轮 55「旗 dword 重写助写体」＝站级局部面读法（bit18 域重写）。
  E. CDoodads ctor/dtor 双站定谳＝0x6f74a893∈FUN_6f74a860（47 条 ret 4）＝
     CDoodads::CDoodads 构造体（vt 写站 0x6f74a891 imm32@0x6f74a893·基类 init
     FUN_6f74a970·+0x118 容器 ctor FUN_6f74a640·三 DB 装配 +0xf4=FUN_6f702ac0
     CDoodadDB/+0xf8=FUN_6f702730 CDestructableDB（轮 55 [mgr+0xf8] join ✓）/
     +0x10c=FUN_6f703e20()＝表读原语 mov eax,[ecx*4+0x6fb6a4d0] 取 [6]）；0x6f74bedc
     ∈FUN_6f74beb0（52 条裸 ret）＝CDoodads::~CDoodads 析构体（vt 重写＋容器清除
     FUN_6f755840/FUN_6f74bc80＋Ordinal_403 释放 TD '.?AUDoodadCustomAnim@@'
     @0x6fbb4340＝[esi+0x148] 容器元素类型＋TD 0x6fb7a270 释放＋基类析构
     FUN_6f74bf70）＝轮 56「ctor 双站」实况＝ctor+dtor 两站。
  F. R3 FUN_6f6d6ab0＝族×域×状态→OE 类型类别键查询分发体（229 条
     [0x6f6d6ab0,0x6f6d6d64) ret 0x18·SEH cookie）＝栈参{族 0..9,objId,域,状态,
     出参,cap}·跳转表 T1@0x6f6d6d0c 10 项→[总管+0x4d0..0x4ec] 槽八 callee；
     域 0x22/0x23/0x12 分派→WESTRING_OE_TYPECAT_SUFFIX_* 键名 14 串
     （0x6fa5356c..0x6fa53740）＝尾段族 7/8/9 状态 0→DOODBASE/非 0→DOODVAR＋
     Storm!Ordinal_578 拼接＋Ordinal_503 拷出。＝事实C「第二缓冲 portrait 域」
     候选销案升级：非 portrait，是音效/对象编辑器类型类别键查询。
  G. R4 FUN_6f6db730＝DB vt+0x14 域号 0 取值包装体（10 条 [0x6f6db730,0x6f6db747)
     ret 0xc·call [eax+0x14] push 0）＝E8 caller 恰 2 {0x6f6d683d∈FUN_6f6d6530
     （e0281 job e-fileconsumers 在档体）·0x6f6dbd66∈FUN_6f6dbd40（R3 族 9
     callee）}·imm32 恰 0＝非 vt 槽＝族无关通用包装。R4「family 9 归属——item?」
     候选销案：域 0=file 取值通用包装（e0249 面① vt+0x14 原语 join）。
  H. 附带发现＝FUN_6f75ac10（世界对象 0x188 步带创建体·e0265）＝CDoodads vt+0xd0
     （imm32 槽 0x6fa59aec＝VT_CD+0xd0）虚分派体。

方法论守恒：零桥 sweep 一律单次偏移；钉值一律脚本真字节提取（recon 三波在
.local/audio-tail2-ev/ 不入仓）；prologue 回扫 host 值以显式差值核过。

零桥真字节（零 REA job、零进程、零视觉判读、零 crates、零 unicorn/执行台）：
  S0  Game.dll sha256 门。
  S1  FUN_6f6f1f50 体界＋关键站钉＋E8 caller 谱＋全文转录。
  S2  FUN_6f6f21e0 体界＋关键站钉＋E8 caller 宿主谱＋全文转录。
  S3  [rec+0x58] 槽：读站两枚＋写方谱（disp8+disp32 域窗普查）＋生命线两钉。
  S4  FUN_6f74dfb0 体界＋站级钉＋E8 caller 宿主谱＋全文转录。
  S5  ctor/dtor：两体体界＋站级钉＋三 DB 装配 join＋表读原语＋0x6fb6a4d0 表＋TD 名。
  S6  R3 分发体：体界＋三跳转表全钉＋键名串 14 钉＋槽×族映射＋尾段拼径＋caller。
  S7  R4 包装体：体界 10 条＋caller 恰 2 宿主 join＋imm32 恰 0。

用法：python -I evidence/parsers/probe_e0281_animctx_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-animctx-ev.txt")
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


def body(img, entry, maxn=400):
    """disasm from entry until ret followed by int3/prologue; [(va, txt, size)]."""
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


def dump(img, entry, label):
    ins = body(img, entry)
    end = ins[-1][0] + ins[-1][2] if ins else entry
    w("  %s 0x%08x：%d 条·extent [0x%08x,0x%08x)" % (label, entry, len(ins), entry, end))
    for va, t, _sz in ins:
        w("    0x%08x  %s" % (va, t))
    return ins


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


def prologue_of(img, site):
    d = img.data
    _nm, tva, tvs, tra, trs = img.text
    so = img.off(site)
    i = d.rfind(b"\x55\x8b\xec", tra, so)
    return (tva + (i - tra)) if i >= 0 else None


F_PLAY = 0x6F6F1F50
F_RAND = 0x6F6F21E0
F_DFB0 = 0x6F74DFB0
F_R3 = 0x6F6D6AB0
F_R4 = 0x6F6DB730
F_CTOR = 0x6F74A860
F_DTOR = 0x6F74BEB0
VT_CD = 0x6FA59C7C


def run_s0():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    ok = sha == GAME_SHA
    check("s0:game_sha", ok, sha)
    w("== S0 Game.dll sha256 门 ==")
    w("  %s＝%s" % (sha, "OK" if ok else "MISMATCH"))


def run_s1():
    img = Image(GAME_DLL)
    w("== S1 FUN_6f6f1f50＝动画序列按名匹配置序播放助写体 ==")
    ins = dump(img, F_PLAY, "体级")
    ok_len = len(ins) == 69
    ok_end = ins[-1][0] == 0x6F6F1FE8
    check("s1:len69", ok_len and ok_end, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins = [
        (0x6F6F1F58, "mov dword ptr [ebp - 4], edx"),
        (0x6F6F1F5D, "call 0x6f12f610"),
        (0x6F6F1F7D, "mov ecx, ebx"),
        (0x6F6F1F7F, "call 0x6f12f630"),
        (0x6F6F1F8C, "push 0x7fffffff"),
        (0x6F6F1F95, "call 0x6f120682"),
        (0x6F6F1FAE, "push 0"),
        (0x6F6F1FB4, "call 0x6f12fa70"),
        (0x6F6F1FC2, "cmovne eax, dword ptr [ebp - 0x1c]"),
        (0x6F6F1FC7, "call 0x6f12f500"),
        (0x6F6F1FDB, "mov dword ptr [ecx], eax"),
        (0x6F6F1F6D, "ret 8"),
        (0x6F6F1FAB, "ret 8"),
        (0x6F6F1FE8, "ret 8"),
    ]
    allok = all(pin(img, va, want) for va, want in pins)
    check("s1:body_pins", allok, "14 站")
    w("  关键站钉 14＝%s（FUN_6f12f610 序列数→FUN_6f12f630 逐序列→Ordinal_509"
      "(0x7fffffff count·e0279 增补㉓同款) 折叠匹配→命中 FUN_6f12fa70 置序＋"
      "FUN_6f12f500 播放＋arg2 出参 not(loop)&1→返 1／未命中返 0·三 ret 8 出口）"
      % ("OK" if allok else "MISMATCH"))
    e8 = e89_census(img, F_PLAY)
    ok = sorted(e8) == [0x6F6F2011, 0x6F759241, 0x6F759272, 0x6F7592CB,
                        0x6F75934F, 0x6F759376]
    check("s1:e8_callers", ok, str([hex(x) for x in e8]))
    im = imm32_hits(img, F_PLAY)
    ok2 = len(im) == 0
    check("s1:imm32_zero", ok2, str(len(im)))
    w("  E8 caller 恰 6＝%s（0x6f6f2011∈FUN_6f6f1ff0 邻体＋FUN_6f759200 两站"
      "＋0x6f7592cb/0x6f75934f/0x6f759376∈FUN_6f7592a0 邻体）·imm32 恰 0＝%s"
      % ("OK" if ok else "MISMATCH", "OK" if ok2 else "MISMATCH"))


def run_s2():
    img = Image(GAME_DLL)
    w("== S2 FUN_6f6f21e0＝同名命中收集＋随机选一播放助写体 ==")
    ins = dump(img, F_RAND, "体级")
    ok_len = len(ins) == 168
    ok_end = ins[-1][0] == 0x6F6F23A4
    check("s2:len168", ok_len and ok_end, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins = [
        (0x6F6F21E3, "push -1"),
        (0x6F6F21E5, "push 0x6f931828"),
        (0x6F6F21EA, "mov eax, dword ptr fs:[0]"),
        (0x6F6F2212, "call 0x6f12f610"),
        (0x6F6F222F, "ret 0xc"),
        (0x6F6F223C, "call 0x6f1206e2"),
        (0x6F6F2266, "call 0x6f6f3a10"),
        (0x6F6F2299, "call 0x6f120682"),
        (0x6F6F22AE, "call 0x6f709c20"),
        (0x6F6F22FF, "mulss xmm0, dword ptr [0x6f9517b8]"),
        (0x6F6F230A, "cvttss2si eax, xmm0"),
        (0x6F6F232C, "call 0x6f7011a0"),
        (0x6F6F235A, "call 0x6f12fa70"),
        (0x6F6F2365, "call 0x6f12f500"),
        (0x6F6F2386, "push 0x6fbb338c"),
        (0x6F6F238C, "call 0x6f1205ce"),
        (0x6F6F23A4, "ret 0xc"),
    ]
    allok = all(pin(img, va, want) for va, want in pins)
    check("s2:body_pins", allok, "17 站")
    w("  关键站钉 17＝%s（SEH cookie 序言→Ordinal_506 名长→逐序列 Ordinal_509 "
      "匹配→命中收集 {seq, 时长×100.0 截整} CArray<ObjectChance>→FUN_6f7011a0 "
      "随机选一→FUN_6f12fa70/FUN_6f12f500 置序播放→Ordinal_403 释放容器·双 ret 0xc）"
      % ("OK" if allok else "MISMATCH"))
    f32 = struct.unpack_from("<f", img.data, img.off(0x6F9517B8))[0]
    ok_c = f32 == 100.0
    check("s2:const100", ok_c, "%r" % f32)
    td = img.r(0x6FBB338C, 18)
    ok_td = td == b".?AUObjectChance@@"
    check("s2:td_objectchance", ok_td, repr(td))
    w("  常量 0x6f9517b8=100.0＝%s／TD 0x6fbb338c='.?AUObjectChance@@'＝%s"
      % ("OK" if ok_c else "MISMATCH", "OK" if ok_td else "MISMATCH"))
    e8 = e89_census(img, F_RAND)
    hosts = {}
    for s in e8:
        # 0x6f743c4b 宿主＝0x6f743c40 岸波回调（e0300:2512 在档体口径；裸回扫
        # 会撞 0x6f743c10 假序言噪声）
        p = 0x6F743C40 if s == 0x6F743C4B else prologue_of(img, s)
        hosts.setdefault(p, []).append(s)
    want_hosts = {0x6F6F1FF0: 3, 0x6F6F23B0: 2, 0x6F743C40: 1, 0x6F759200: 2,
                  0x6F7593B0: 1, 0x6F759430: 1, 0x6F75C9B0: 1}
    got_hosts = {k: len(v) for k, v in hosts.items()}
    ok2 = got_hosts == want_hosts
    check("s2:e8_hosts", ok2, str({hex(k): v for k, v in got_hosts.items()}))
    w("  E8 caller 恰 11·宿主谱 7 体＝%s（FUN_6f6f1ff0×4／FUN_6f6f23b0×2／"
      "0x6f743c40 岸波回调 e0300 join×1／FUN_6f759200×2／FUN_6f7593b0×1／"
      "FUN_6f759430×1／FUN_6f75c9b0×1）"
      % ("OK" if ok2 else "MISMATCH(%s)" % {hex(k): v for k, v in got_hosts.items()}))
    im = imm32_hits(img, F_RAND)
    ok3 = len(im) == 0
    check("s2:imm32_zero", ok3, str(len(im)))


def run_s3():
    img = Image(GAME_DLL)
    d = img.data
    w("== S3 [rec+0x58] 动画控制器槽 ==")
    pins = [
        (0x6F75922D, "mov ecx, dword ptr [esi + 0x58]"),
        (0x6F759266, "mov ecx, dword ptr [esi + 0x58]"),
    ]
    allok = all(pin(img, va, want) for va, want in pins)
    check("s3:read_pins", allok, "2 站")
    w("  FUN_6f759200 读站 2＝%s（[rec+0x58]→ecx＝FUN_6f6f1f50/6f6f21e0 this）"
      % ("OK" if allok else "MISMATCH"))
    # disp8 form census in e0281 domain window
    _nm, tva, tvs, tra, trs = img.text
    hits = []
    i = tra
    while i < tra + trs - 4:
        va = tva + (i - tra)
        if 0x6F6C0000 <= va < 0x6F770000:
            if d[i] == 0x89 and 0x40 <= d[i + 1] <= 0x7F and d[i + 2] == 0x58:
                rm = d[i + 1] & 7
                if rm != 4:
                    hits.append(va)
            elif d[i] == 0xC7 and 0x41 <= d[i + 1] <= 0x47 and d[i + 2] == 0x58:
                rm = d[i + 1] & 7
                if rm != 4:
                    hits.append(va)
        i += 1
    host0 = prologue_of(img, 0x6F74AA06)
    host1 = prologue_of(img, 0x6F750C10)
    pin(img, 0x6F74AA06, "mov dword ptr [esi + 0x58], 0")
    pin(img, 0x6F750C10, "mov dword ptr [edi + 0x58], eax")
    ok_a = host0 == 0x6F74A970
    ok_b = host1 == 0x6F750BC0
    check("s3:init_host", ok_a, "%08x" % (host0 or 0))
    check("s3:copy_host", ok_b, "%08x" % (host1 or 0))
    w("  写方谱（disp8+disp32 域窗 [0x6f6c0000,0x6f770000)）＝%d 站；生命线两钉＝"
      "init 清零 0x6f74aa06∈FUN_6f74a970＝%s／模板拷贝 0x6f750c10∈FUN_6f750bc0＝"
      "%s（e0298 生成链 join：FUN_6f74b1a0→FUN_6f758300→FUN_6f750bc0 拷贝）"
      % (len(hits), "OK" if ok_a else "MISMATCH(%08x)" % (host0 or 0),
         "OK" if ok_b else "MISMATCH(%08x)" % (host1 or 0)))
    w("  ⇒ [rec+0x58]＝动画控制器对象槽（FUN_6f12f610/630/fa70/f500 置序播放原语族 "
      "this·模板拷贝传递＋init 清零）")


def run_s4():
    img = Image(GAME_DLL)
    w("== S4 FUN_6f74dfb0＝装饰记录地形吸附刷新体 ==")
    ins = dump(img, F_DFB0, "体级")
    ok_len = len(ins) == 117
    ok_end = ins[-1][0] == 0x6F74E114
    check("s4:len117", ok_len and ok_end, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins = [
        (0x6F74DFB7, "mov esi, dword ptr [ebp + 8]"),
        (0x6F74DFC3, "test al, 8"),
        (0x6F74DFD8, "shr eax, 0x11"),
        (0x6F74DFDB, "shr edi, 6"),
        (0x6F74DFF8, "mov ecx, dword ptr [ecx + 0x94]"),
        (0x6F74E00D, "call 0x6f727ee0"),
        (0x6F74E064, "or eax, 0x40000"),
        (0x6F74E06B, "and eax, 0xfffbffff"),
        (0x6F74E073, "mov dword ptr [esi + 0x84], eax"),
        (0x6F74E086, "call 0x6f72fd50"),
        (0x6F74E0B6, "call dword ptr [eax + 0x28]"),
        (0x6F74E0C3, "call 0x6f74fdb0"),
        (0x6F74E0DB, "andpd xmm0, xmmword ptr [0x6f95a890]"),
        (0x6F74E0FD, "call 0x6f75e300"),
        (0x6F74E10B, "ret 4"),
        (0x6F74E114, "ret 4"),
    ]
    allok = all(pin(img, va, want) for va, want in pins)
    check("s4:body_pins", allok, "16 站")
    xmm = img.r(0x6F95A890, 16)
    ok_x = xmm == b"\xff" * 7 + b"\x7f" + b"\xff" * 7 + b"\x7f"
    f32 = struct.unpack_from("<f", img.data, img.off(0x6F95A884))[0]
    ok_c = abs(f32 - 2.384185791015625e-07) < 1e-18
    check("s4:const_xmm", ok_x, xmm.hex())
    check("s4:const_thr", ok_c, "%r" % f32)
    w("  关键站钉 16＝%s（bit3 早退零→bit17/bit6 门→FUN_6f727ee0(&z,&rec+0xc) 水/"
      "悬崖查→bit18 or 0x40000／and 0xfffbffff→站 0x6f74e073 整覆写（轮 55 join）→"
      "FUN_6f72fd50 地形高施加 rec+0x14／FUN_6f74fdb0 备源→虚调 [eax+0x28]→"
      "|Δz|<2^-22（0x6f95a884=%r·|abs| 掩码 0x6f95a890）门→超阈 FUN_6f75e300 通知"
      "返 1·双 ret 4）＝e0298「地形高度施加」正面；轮 55「旗重写助写体」＝站级局部面"
      % ("OK" if allok else "MISMATCH", f32))
    e8 = e89_census(img, F_DFB0)
    hosts = sorted(prologue_of(img, s) for s in e8)
    ok = hosts == [0x6F752340, 0x6F758300, 0x6F7596B0, 0x6F759880,
                   0x6F75CBB0, 0x6F75E0C0]
    check("s4:e8_hosts", ok, str([hex(x) for x in hosts]))
    w("  E8 caller 恰 6·宿主谱＝%s（FUN_6f752340／FUN_6f758300＝e0298 生成宿主 "
      "join／FUN_6f7596b0＝轮 55 旗刷新体尾段 join／FUN_6f759880／FUN_6f75cbb0／"
      "FUN_6f75e0c0）·imm32 恰 0"
      % ("OK" if ok else "MISMATCH(%s)" % [hex(x) for x in hosts]))
    im = imm32_hits(img, F_DFB0)
    check("s4:imm32_zero", len(im) == 0, str(len(im)))


def run_s5():
    img = Image(GAME_DLL)
    d = img.data
    w("== S5 CDoodads ctor/dtor 双站定谳 ==")
    ins1 = dump(img, F_CTOR, "FUN_6f74a860 构造体")
    ok1 = len(ins1) == 47 and ins1[-1][0] == 0x6F74A948
    check("s5:ctor_len", ok1, "len=%d end=%08x" % (len(ins1), ins1[-1][0]))
    ins2 = dump(img, F_DTOR, "FUN_6f74beb0 析构体")
    ok2 = len(ins2) == 52 and ins2[-1][0] == 0x6F74BF58
    check("s5:dtor_len", ok2, "len=%d end=%08x" % (len(ins2), ins2[-1][0]))
    o1 = img.off(0x6F74A893)
    ok3 = d[o1 - 2:o1] == b"\xc7\x06"
    o2 = img.off(0x6F74BEDC)
    ok4 = d[o2 - 2:o2] == b"\xc7\x06"
    check("s5:vt_write_ctx", ok3 and ok4, "%s/%s" % (d[o1 - 2:o1].hex(), d[o2 - 2:o2].hex()))
    pins = [
        (0x6F74A891, "mov dword ptr [esi], 0x6fa59c7c"),
        (0x6F74A88C, "call 0x6f74a970"),
        (0x6F74A8CC, "call 0x6f74a640"),
        (0x6F74A8FD, "call 0x6f702ac0"),
        (0x6F74A908, "call 0x6f702730"),
        (0x6F74A90D, "mov ecx, 6"),
        (0x6F74A92C, "call 0x6f703e20"),
        (0x6F74A948, "ret 4"),
    ]
    allok1 = all(pin(img, va, want) for va, want in pins)
    check("s5:ctor_pins", allok1, "8 站")
    pins2 = [
        (0x6F74BEDA, "mov dword ptr [esi], 0x6fa59c7c"),
        (0x6F74BEE7, "call 0x6f750fc0"),
        (0x6F74BF0D, "call 0x6f1205ce"),
        (0x6F74BF1C, "call 0x6f74bc80"),
        (0x6F74BF43, "call 0x6f74bf70"),
        (0x6F74BF58, "ret"),
    ]
    allok2 = all(pin(img, va, want) for va, want in pins2)
    check("s5:dtor_pins", allok2, "6 站")
    td = img.r(0x6FBB4340, 22)
    ok_td = td == b".?AUDoodadCustomAnim@@"
    check("s5:td_doodadcustomanim", ok_td, repr(td))
    w("  构造体 FUN_6f74a860（站 0x6f74a891 imm32@0x6f74a893）＝%s／析构体 "
      "FUN_6f74beb0（站 0x6f74beda imm32@0x6f74bedc）＝%s；TD 0x6fbb4340="
      "'.?AUDoodadCustomAnim@@'＝%s（[esi+0x148] 容器元素类型·Ordinal_403 释放）"
      % ("OK" if allok1 and ok1 else "MISMATCH", "OK" if allok2 and ok2 else "MISMATCH",
         "OK" if ok_td else "MISMATCH"))
    # ctor: +0xf4=FUN_6f702ac0() CDoodadDB, +0xf8=FUN_6f702730() CDestructableDB,
    # +0x10c=FUN_6f703e20() 表读原语取 tbl[6]（0x6fb6a4d0＝枚举/旗表非 DB 指针表）
    ok_p = pin(img, 0x6F703E20, "mov eax, dword ptr [ecx*4 + 0x6fb6a4d0]")
    tbl = [img.u32(0x6FB6A4D0 + 4 * k) for k in range(10)]
    ok_t = tbl[6] == 1
    check("s5:dbtable", ok_t, str([hex(v) for v in tbl]))
    w("  两 DB 装配＝+0xf4=FUN_6f702ac0()（CDoodadDB 懒单例·轮 50 join）／"
      "+0xf8=FUN_6f702730()（CDestructableDB·轮 55 [mgr+0xf8] join ✓）；"
      "+0x10c=FUN_6f703e20()＝mov eax,[ecx*4+0x6fb6a4d0] 表读原语取 [6]＝%s"
      % ("OK" if ok_p else "MISMATCH"))
    w("  0x6fb6a4d0 表 10 项＝%s（枚举/旗表·非 .text 指针表·语义归沿留）"
      % [hex(v) for v in tbl])
    # FUN_6f75ac10 = CDoodads vt+0xd0 slot check
    slot = img.u32(0x6FA59AEC)
    ok_s = slot == 0x6F75AC10
    check("s5:ac10_slot", ok_s, "%08x" % slot)
    w("  附带发现＝FUN_6f75ac10（世界对象 0x188 步带创建体·e0265）＝CDoodads "
      "vt+0xd0（槽 0x6fa59aec 槽值=FUN_6f75ac10）＝%s" % ("OK" if ok_s else "MISMATCH"))


def run_s6():
    img = Image(GAME_DLL)
    w("== S6 R3 FUN_6f6d6ab0＝族×域×状态→OE 类型类别键查询分发体 ==")
    ins_raw = body(img, F_R3)
    # 体界止于 ret 0x18@0x6f6d6d08（后续 0x6f6d6d0c 起为跳转表数据区·裸扫描会
    # 把表当指令解码——真体界 [0x6f6d6ab0,0x6f6d6d0b) 含尾 nop）
    cut = next(i for i, x in enumerate(ins_raw) if x[0] == 0x6F6D6D08) + 1
    ins = ins_raw[:cut]
    w("  FUN_6f6d6ab0 体级：%d 条·extent [0x%08x,0x%08x)（ret 0x18@0x6f6d6d08＋"
      "尾 nop 0x6f6d6d0b·其后为跳转表数据区）" % (len(ins), F_R3, 0x6F6D6D0B))
    for va, t, _sz in ins:
        w("    0x%08x  %s" % (va, t))
    ok_len = len(ins) == 180
    ok_end = ins[-1][0] == 0x6F6D6D08
    check("s6:len180", ok_len and ok_end, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    t1 = [img.u32(0x6F6D6D0C + 4 * k) for k in range(10)]
    ok_t1 = t1 == [0x6F6D6AE5, 0x6F6D6AE5, 0x6F6D6AFA, 0x6F6D6B57, 0x6F6D6BAC,
                   0x6F6D6C1C, 0x6F6D6B81, 0x6F6D6C51, 0x6F6D6B6C, 0x6F6D6B97]
    check("s6:table1", ok_t1, str([hex(v) for v in t1]))
    t2 = [img.u32(0x6F6D6D34 + 4 * k) for k in range(6)]
    ok_t2 = t2 == [0x6F6D6B27, 0x6F6D6C07, 0x6F6D6B4D, 0x6F6D6C4A, 0x6F6D6C0E,
                   0x6F6D6C15]
    check("s6:table2", ok_t2, str([hex(v) for v in t2]))
    t3 = [img.u32(0x6F6D6D4C + 4 * k) for k in range(4)]
    ok_t3 = t3 == [0x6F6D6C07, 0x6F6D6B4D, 0x6F6D6C4A, 0x6F6D6C15]
    check("s6:table3", ok_t3, str([hex(v) for v in t3]))
    w("  跳转表三张＝T1@0x6f6d6d0c（10 族）＝%s／T2@0x6f6d6d34（族 4 域 0x22 状态 "
      "0..5）＝%s／T3@0x6f6d6d4c（族 5 域 0x22 状态 0..3）＝%s"
      % ("OK" if ok_t1 else "MISMATCH", "OK" if ok_t2 else "MISMATCH",
         "OK" if ok_t3 else "MISMATCH"))
    slot_map = [(0x4D0, 0x6F6E6830, "0x6f6d6ae5 族 0/1"), (0x4D0, 0x6F6E6830, None),
                (0x4D4, 0x6F6D5C90, "族 3"), (0x4D8, 0x6F6C5630, "族 4"),
                (0x4DC, 0x6F6DBC50, "族 5"), (0x4E0, 0x6F6DBDC0, "族 6"),
                (0x4E4, 0x6F6CFB00, "族 7"), (0x4E8, 0x6F6CFB90, "族 8"),
                (0x4EC, 0x6F6DBD40, "族 9")]
    pins = [
        (0x6F6D6AE5, "mov ecx, dword ptr [ecx + 0x4d0]"),
        (0x6F6D6AF0, "call 0x6f6e6830"),
        (0x6F6D6B57, "mov ecx, dword ptr [ecx + 0x4d4]"),
        (0x6F6D6B62, "call 0x6f6d5c90"),
        (0x6F6D6BAC, "mov ecx, dword ptr [ecx + 0x4d8]"),
        (0x6F6D6BB7, "call 0x6f6c5630"),
        (0x6F6D6C1C, "mov ecx, dword ptr [ecx + 0x4dc]"),
        (0x6F6D6C27, "call 0x6f6dbc50"),
        (0x6F6D6B81, "mov ecx, dword ptr [ecx + 0x4e0]"),
        (0x6F6D6B8D, "call 0x6f6dbdc0"),
        (0x6F6D6C51, "mov ecx, dword ptr [ecx + 0x4e4]"),
        (0x6F6D6C5C, "call 0x6f6cfb00"),
        (0x6F6D6B6C, "mov ecx, dword ptr [ecx + 0x4e8]"),
        (0x6F6D6B77, "call 0x6f6cfb90"),
        (0x6F6D6B97, "mov ecx, dword ptr [ecx + 0x4ec]"),
        (0x6F6D6BA2, "call 0x6f6dbd40"),
    ]
    allok = all(pin(img, va, want) for va, want in pins)
    check("s6:slot_pins", allok, "16 站")
    w("  [总管+0x4d0..0x4ec] 槽×族映射八 callee 站钉 16＝%s（0x4d0 族 0/1→"
      "FUN_6f6e6830／0x4d4 族 3→FUN_6f6d5c90／0x4d8 族 4→FUN_6f6c5630／"
      "0x4dc 族 5→FUN_6f6dbc50／0x4e0 族 6→FUN_6f6dbdc0（多 push 状态参）／"
      "0x4e4 族 7→FUN_6f6cfb00／0x4e8 族 8→FUN_6f6cfb90／0x4ec 族 9→FUN_6f6dbd40）"
      % ("OK" if allok else "MISMATCH"))
    keys = [
        (0x6FA5356C, "WESTRING_OE_TYPECAT_SUFFIX_TARGET"),
        (0x6FA53590, "WESTRING_OE_TYPECAT_SUFFIX_SPECIAL"),
        (0x6FA535B4, "WESTRING_OE_TYPECAT_SUFFIX_SCORESCREEN"),
        (0x6FA535DC, "WESTRING_OE_TYPECAT_SUFFIX_CASTER"),
        (0x6FA53600, "WESTRING_OE_TYPECAT_SUFFIX_EFFECT"),
        (0x6FA53624, "WESTRING_OE_TYPECAT_SUFFIX_AREAEFFECT"),
        (0x6FA5364C, "WESTRING_OE_TYPECAT_SUFFIX_MISSILE"),
        (0x6FA53670, "WESTRING_OE_TYPECAT_SUFFIX_NORMAL"),
        (0x6FA53694, "WESTRING_OE_TYPECAT_SUFFIX_TURNOFF"),
        (0x6FA536B8, "WESTRING_OE_TYPECAT_SUFFIX_RESEARCH"),
        (0x6FA536DC, "WESTRING_OE_TYPECAT_SUFFIX_BUFF"),
        (0x6FA536FC, "WESTRING_OE_TYPECAT_SUFFIX_DEAD"),
        (0x6FA5371C, "WESTRING_OE_TYPECAT_SUFFIX_DOODBASE"),
        (0x6FA53740, "WESTRING_OE_TYPECAT_SUFFIX_DOODVAR"),
    ]
    allok_k = True
    for va, want in keys:
        got = img.cstr(va, 64)
        okk = got == want
        allok_k = allok_k and okk
        check("s6:key_%08x" % va, okk, repr(got))
    w("  WESTRING_OE_TYPECAT_SUFFIX_* 键名 14 串全钉＝%s" % ("OK" if allok_k else "MISMATCH"))
    pins2 = [
        (0x6F6D6C7E, "call 0x6f700320"),
        (0x6F6D6C8C, "call 0x6f12063a"),
        (0x6F6D6CAD, "mov ecx, 0x6fa5371c"),
        (0x6F6D6CC4, "mov ecx, 0x6fa53740"),
        (0x6F6D6CC9, "call 0x6f700320"),
        (0x6F6D6CE2, "call 0x6f1205d4"),
        (0x6F6D6CF3, "call 0x6f12063a"),
        (0x6F6D6D00, "call 0x6f771125"),
        (0x6F6D6D08, "ret 0x18"),
    ]
    allok2 = all(pin(img, va, want) for va, want in pins2)
    check("s6:tail_pins", allok2, "8 站")
    w("  尾段钉 8＝%s（FUN_6f700320 按键读值转串（ecx=键名串）→Ordinal_503 拷出／"
      "族 7/8/9：状态 0→DOODBASE 键·非 0→DOODVAR 键＋Ordinal_578 拼接（e0134 "
      "EV22② 同款拼径原语）→Ordinal_503 拷出→SEH cookie check ret 0x18）"
      % ("OK" if allok2 else "MISMATCH"))
    e8 = e89_census(img, F_R3)
    ok_c = e8 == [0x6F6D6020]
    check("s6:e8_one", ok_c, str([hex(x) for x in e8]))
    h = prologue_of(img, 0x6F6D6020)
    ok_h = h == 0x6F6D5F60
    check("s6:e8_host", ok_h, "%08x" % (h or 0))
    w("  E8 caller 恰 1＝0x6f6d6020∈FUN_6f6d5f60（预缓存走查器·e0281 事实C join）＝"
      "%s ⇒ R3「portrait/关联资源」候选销案：定谳＝音效/对象编辑器类型类别键查询"
      % ("OK" if ok_c and ok_h else "MISMATCH"))


def run_s7():
    img = Image(GAME_DLL)
    w("== S7 R4 FUN_6f6db730＝DB vt+0x14 域号 0 取值包装体 ==")
    ins = dump(img, F_R4, "体级")
    ok_len = len(ins) == 10
    ok_end = ins[-1][0] == 0x6F6DB744
    check("s7:len10", ok_len and ok_end, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins = [
        (0x6F6DB733, "push dword ptr [ebp + 0x10]"),
        (0x6F6DB736, "mov eax, dword ptr [ecx]"),
        (0x6F6DB73B, "push 0"),
        (0x6F6DB740, "call dword ptr [eax + 0x14]"),
        (0x6F6DB744, "ret 0xc"),
    ]
    allok = all(pin(img, va, want) for va, want in pins)
    check("s7:body_pins", allok, "5 站")
    e8 = e89_census(img, F_R4)
    hosts = sorted(prologue_of(img, s) for s in e8)
    ok_c = e8 == [0x6F6D683D, 0x6F6DBD66]
    check("s7:e8_two", ok_c, str([hex(x) for x in e8]))
    h1 = prologue_of(img, 0x6F6D683D)
    h2 = prologue_of(img, 0x6F6DBD66)
    ok_h = h1 == 0x6F6D6530 and h2 == 0x6F6DBD40
    check("s7:e8_hosts", ok_h, "%08x/%08x" % (h1 or 0, h2 or 0))
    im = imm32_hits(img, F_R4)
    ok_i = len(im) == 0
    check("s7:imm32_zero", ok_i, str(len(im)))
    w("  10 条 ret 0xc 站钉 5＝%s（call [eax+0x14]·push 0＝域号 0·e0249 面① DB "
      "vt+0x14 取值原语 join）；E8 caller 恰 2＝%s（0x6f6d683d∈FUN_6f6d6530＝"
      "e0281 job e-fileconsumers 在档体／0x6f6dbd66∈FUN_6f6dbd40＝R3 族 9 callee）"
      "·imm32 恰 0＝非 vt 槽 ⇒ R4「family 9 归属——item?」候选销案：族无关通用"
      "包装（域 0=file 取值）" % ("OK" if allok else "MISMATCH",
                                  "OK" if ok_c and ok_h else "MISMATCH"))


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_animctx_ev.py [--write|--check]")
        return 2
    run_s0()
    run_s1()
    run_s2()
    run_s3()
    run_s4()
    run_s5()
    run_s6()
    run_s7()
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
