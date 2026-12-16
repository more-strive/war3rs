# -*- coding: utf-8 -*-
r"""E-0281 R3 八 callee 体级＋族 0..9 业务名（2026-12-16，音频线轮 58
AUDIO-OECAL-EV；消费轮 57 沿留③＝音效族域按需件；零桥 capstone＋PE 直读通道）。

任务面（audio 台账轮 57 沿留③＝e0281 R3 面）＝
  FUN_6f6d6ab0（族×域×状态→OE 类型类别键查询分发体·R3 定谳F 在档）的八 callee
  体级全转录 {FUN_6f6e6830/6f6d5c90/6f6c5630/6f6dbc50/6f6dbdc0/6f6cfb00/
  6f6cfb90/6f6dbd40} ＋族 0..9 业务名定谳。勿取＝沿留⑥ R1 单位挂接站、
  沿留② CBlightPuffs 三邻体、沿留④⑤动画域件。

查库先行（零 REA job·命中即引用）：
  - 轮 57 定谳F：R3 体界/三跳转表/键名 14 串/槽×族映射/caller＝本窗 join 基面。
  - e0229 L179：DB 标准带 ctor 全表 {CUnitDB 0x6f6c0380/CAbilityDB 0x6f6bf400/
    CBuffDB 0x6f6bf500/CDestructableDB 0x6f6bf810/CDoodadDB 0x6f6bf8f0/
    CItemDB 0x6f6bfae0/CUpgradeDB 0x6f6c04e0}＝本窗 getter→ctor join 判据；
    L30 FUN_6f6c0670=CWEDatabase ctor＝CSpawnDB 基类 join；FUN_6f6c5880=字段
    注册体 join。
  - 轮 50（e0281 事实②）：FUN_6f706020=CUnitDB getter/FUN_6f702730=
    CDestructableDB getter/FUN_6f702ac0=CDoodadDB getter/FUN_6f6c5880 字段注册/
    FUN_6f6cf840 S 形六实参/FUN_6f6cffc0(numVar dom6)/FUN_6f6cffe0(numVar dom9)
    ＝本窗 join；FUN_6f6cac30/FUN_6f6cabe0=两带行柄（轮 50 ⑤）＝本窗 join。
  - e0281 定谳G：FUN_6f6db730＝DB vt+0x14 域号 0 取值包装体（caller 恰 2）＝
    族 9 callee 内站 join。
  - e0134 EV22②：Storm!Ordinal_578(0x6f1205d4)=sprintf 拼径原语＝回退拼径 join；
    AUDIO-EV10/e0279 增补㉒㉓：Ordinal_509(0x6f120682)=_strnicmp 折叠＋count
    0x7fffffff 常量＝注册体去重 join。
  - e0229 L30：DAT_6fbed498=FUN_6f6bf500()=CBuffDB ctor＝FUN_6f700b90 getter join。
  真空洞＝八 callee 体级与族 0..9 业务名全库零在档＝本窗铺面。

定谳（详见 e0281.md 增补注记 2026-12-16 E0281-OECAL-EV 节）：
  A. 槽装配 FUN_6f6bf5a0＝总管 DB 表初始化体（65 条 [0x6f6bf5a0,0x6f6bf6e1)
     SEH 0x6f930631）＝gate [0x6fbed448]→八 getter 逐槽装配 [mgr+0x4d0..0x4ec]
     {+0x4d0=FUN_6f706020 CUnitDB·+0x4d4=FUN_6f704510 CItemDB·+0x4d8=
     FUN_6f7004d0 CAbilityDB·+0x4dc=FUN_6f700b90 CBuffDB·+0x4e0=FUN_6f7061b0
     CUpgradeDB·+0x4e4=FUN_6f702730 CDestructableDB·+0x4e8=FUN_6f702ac0
     CDoodadDB·+0x4ec=FUN_6f705750 CSpawnDB}→尾段 FUN_6f6d8a10＋FUN_6f6d7d40。
  B. 四 getter 认类＝FUN_6f704510→ctor 0x6f6bfae0(CItemDB·e0229 join)·全局
     0x6fbed47c·0x1f0·WEUtilities 0xd5e／FUN_6f7004d0→0x6f6bf400(CAbilityDB)·
     0x6fbed494·0x1f0·0xd64／FUN_6f7061b0→0x6f6c04e0(CUpgradeDB)·0x6fbed49c·
     0x1f0·0xd66／FUN_6f705750→0x6f6bff20(CSpawnDB 新认类)·0x6fbed4a4·0x1cc·
     0xd68。
  C. CSpawnDB ctor 0x6f6bff20（40 条 [0x6f6bff20,0x6f6bff99)）＝CWEDatabase
     ctor FUN_6f6c0670('Splats\SpawnData','Name')＋vt 0x6fa52e0c（COL 0x6facafdc
     →TD '.?AVCSpawnDB@@'）＋字段注册 FUN_6f6c5880 表 [0x6fa515e8,0x6fa515f0)
     两字段 {'Model','version'}＝Splats\SpawnData 贴图注册表。
  D. 八 callee 体级（详见摘要 S5 全文转录）＝族0/1/2 FUN_6f6e6830（95 条
     ret 0xc·特殊名表支 FUN_6f6d5680/FUN_6f6e5150＋Propernames 支 FUN_6f6d5240/
     FUN_6f6dd800/FUN_6f6de6d0＋'Name'+' '＋'EditorSuffix' 拼接）；族3
     FUN_6f6d5c90（29 条·FUN_6f6d1010 'Name' 单发）；族4 FUN_6f6c5630（71 条·
     FUN_6f6c5190 父行解析查询＋WESTRING_UNKNOWN '%s (%s)' 回退＋'EditorSuffix'）；
     族5 FUN_6f6dbc50（81 条·'EditorName'→'Bufftip'→WESTRING_UNKNOWN 回退＋
     'EditorSuffix'）；族6 FUN_6f6dbdc0（70 条 ret 0x10·四栈参含状态）；族7
     FUN_6f6cfb00（53 条·DB vt+0x14 域 4+5·'_' 0x5f 首字符过滤）；族8
     FUN_6f6cfb90（10 条·域 3 直通）；族9 FUN_6f6dbd40（43 条·FUN_6f6db730 域 0
     'Model'→FUN_6f154050 basename→'.' 截尾＝文件名去扩展名）。
  E. 族 0..9 业务名定谳＝族0/1/2=CUnitDB（单位）三面：族0 域键式行查询
     {0x12→vt+0x14 dom0x23+哨兵/0x1e→dom0x20/0x26→dom0(file)+band 门+
     '%s_V%d'+'.mdl'/0x27→'Art'/0x2e→dom0x14+哨兵/0x2f→dom0x15|0x16 条件}；
     族1 'Missileart' 固定支·计数恒 2（FUN_6f6dabf0 `mov eax,2;ret`）；族2
     域0x22 状态0/1='Targetart'/'Specialart'·域0x23='ScoreScreenIcon'/
     'Casterupgradeart'＋typecat TARGET/SPECIAL/SCORESCREEN/CASTER；族3=物品
     CItemDB（域0x22→dom0+'.mdl' 物品模型/域0x23→'Art'）；族4=技能 CAbilityDB
     （域0x22 状态0..5='CasterArt'/'TargetArt'/'SpecialArt'/'EffectArt'/
     'Areaeffectart'/'Missileart'·变体≠0 行键首字符→0x42 'B'/域0x23 状态0..2=
     'Art'/'Unart'/'Researchart'·typecat CASTER/TARGET/SPECIAL/EFFECT/
     AREAEFFECT/MISSILE＋NORMAL/TURNOFF/RESEARCH）；族5=光环/增益 CBuffDB（域
     0x23='Buffart'/域0x22 状态0..3='TargetArt'/'SpecialArt'/'EffectArt'/
     'Missileart'·typecat TARGET/SPECIAL/EFFECT/MISSILE＋BUFF）；族6=科技升级
     CUpgradeDB（域0x23='Art' 带变体·ret 0x10）；族7=可破坏物 CDestructableDB
     （callee 域4+5·域0x12 状态→dom7/8+'none'/'_' 校验·typecat DEAD）；族8=
     装饰物 CDoodadDB（callee 域3 直通·域0x12→FUN_6f6d0430/域0x22→dom2）；
     族9=CSpawnDB Splats\SpawnData（callee 域0='Model' 去扩展名·typecat 无）。
  F. 尾段真字节订正笔＝0x6f6d6c91 族门 `8b 45 08 83 c0 f9 83 f8 01 77 5c`＝
     族-7∈{0,1} unsigned→ja 跳过＝**DOODBASE/DOODVAR 尾段仅族 7/8，族 9 跳过**
     ＝轮 57 摘要/e0281 定谳F「族 7/8/9 尾段」措辞订正（登记不翻原文）；
     附订正笔二＝槽×族映射实为「0x4d0 族 0/1/2→FUN_6f6e6830」（族 2 分支
     0x6f6d6afa 亦读 [ecx+0x4d0]，五分发函数 T 表一致）＝轮 57「族 0/1」
     计数缺位补全。
  G. typecat 键读值通道＝FUN_6f700320＝WorldEditStrings 表键读值转串（键基
     0x6fa57200 经 FUN_6f7020d0·缺串回退 WESTRING_WARNING_MISSINGSTRING→
     '%s: %s' 警告文本）＝14 键 WESTRING_OE_TYPECAT_SUFFIX_* 全文钉。
  H. 特殊名表＝0x6fbed3d8..0x6fbed400 11 dword＝运行期初始化（静态字节=遗留
     浮点数组·首 dword 0x3ada3abd）＝FUN_6f017860 字节交换舞步逐槽写 {TALT/
     HERO/TWN1..TWN9}（imm 0x54414c54 等五形）＝名表 0x6fa50d2c 11 指针
     WESTRING_SPECEQUIV_{TALT,HERO,TWN1..TWN9}一一对应；扫描 FUN_6f6d5680
     （[0x6fbed3d8,0x6fbed404)）＋取值 FUN_6f6e5150（cmp 0xb）＋索引取 FUN_6f6e5140
     （cmp 0xa）＝FAM0 特殊名支。
  I. 上游链＝总管装配尾段 FUN_6f6d8a10（2218 条线性窗 [0x6f6d8a10,0x6f6da6fd)
     含跳表脱锚区·体尾沿留）→六呼 FUN_6f6d5e10(总管,域,容器) 域 {0x22,0x23,
     0x12,0x2f,0x30,0x36}→FUN_6f6d5e10（116 条·12 族循环 cmp ebx,0xc）→
     FUN_6f6d5f60（86 条·走查器=行柄 FUN_6f6d69d0+计数 FUN_6f6d6350+首行
     FUN_6f6d68f0+名 FUN_6f6d6530+R3 FUN_6f6d6ab0）→FUN_6f6c5e30 注册体
     （167 条·记录 stride 0x188 {+0 id,+4 名 0x104,+0x108 typecat 0x80}·
     Ordinal_509 0x7fffffff 折叠去重·', ...'/', ' 截断标记·WESTRING_UNKNOWN
     兜底）＝OE 对象条目（名×类型类别）预缓存域；域非音效直连＝沿留③
     「音效族域」标签按本轮证据精化。

方法论守恒：零桥 sweep 一律单次偏移；钉值一律脚本真字节提取（recon 五波在
.local/audio-oecal-ev/ 不入仓）；跳表数据区不进 body() 扫描（S1 表直读 dword）。

零桥真字节（零 REA job、零进程、零视觉判读、零 crates、零 unicorn/执行台）：
  S0  Game.dll sha256 门。
  S1  R3 分发体：T1/T2/T3 原始值＋尾段真字节订正笔＋9 槽站＋8 呼站＋14 键串
      ＋族 2/4/5/7 后缀键站。
  S2  槽装配 FUN_6f6bf5a0：体界＋SEH＋gate＋12 清零站＋八 getter→槽站＋尾段。
  S3  四 getter：体界 42 条×4＋全局/ctor/尺寸/WEUtilities 行号。
  S4  CSpawnDB ctor：体界 40 条＋CWEDatabase join＋vt/COL/TD＋两字段名。
  S5  八 callee：体界×8＋逐体站钉＋全文转录。
  S6  族 0..9 业务名：五分发函数表原始值＋名查询域键站＋计数常数＋'B' 换键站。
  S7  特殊名表：静态字节≠objId＋初始化体＋11 id 写站＋11 名指针＋取值/扫描体。
  S8  上游链：d8a10 巨大体头站＋六呼域常量＋d5e10/d5f60/c5e30 体界与站＋
      d7d40 注册步。
  S9  查询原语族：d1010/c5190/c8d00/700320/d5680/e5150/d5240/dd800/de6d0/
      154050/e81f0 体界与站。

用法：python -I evidence/parsers/probe_e0281_oecal_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-oecal-ev.txt")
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


def pins(img, lst, tag):
    bad = [hex(va) for va, want in lst if not pin(img, va, want)]
    check(tag, not bad, "miss %s" % ",".join(bad))
    return not bad


def pin_bytes(img, va, want):
    got = img.r(va, len(want))
    ok = got == want
    check("pinb:%08x" % va, ok, "got %s want %s" % (got.hex(), want.hex()))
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


def dump(img, entry, label, maxn=400):
    ins = body(img, entry, maxn)
    end = ins[-1][0] + ins[-1][2] if ins else entry
    w("  %s 0x%08x：%d 条·extent [0x%08x,0x%08x)" % (label, entry, len(ins), entry, end))
    for va, t, _sz in ins:
        w("    0x%08x  %s" % (va, t))
    return ins


def e8_census(img, target):
    d = img.data
    _nm, tva, tvs, tra, trs = img.text
    hits = []
    for i in range(tra, tra + trs - 4):
        if d[i] == 0xE8:
            rel = struct.unpack_from("<i", d, i + 1)[0]
            if tva + (i - tra) + 5 + rel == target:
                hits.append(tva + (i - tra))
    return hits


def prologue_of(img, site):
    d = img.data
    _nm, tva, tvs, tra, trs = img.text
    i = d.rfind(b"\x55\x8b\xec", tra, img.off(site))
    return (tva + (i - tra)) if i >= 0 else None


def str_at(img, va, maxlen=64):
    o = img.off(va)
    if o is None:
        return "<unmapped>"
    e = img.data.find(b"\x00", o, o + maxlen)
    return img.data[o:e].decode("ascii", "replace")


def table(img, va, cnt):
    o = img.off(va)
    return struct.unpack_from("<%dI" % cnt, img.data, o)


F_R3 = 0x6F6D6AB0
F_FILL = 0x6F6BF5A0
F_G_ITEM = 0x6F704510
F_G_ABI = 0x6F7004D0
F_G_UPG = 0x6F7061B0
F_G_SPAWN = 0x6F705750
F_SPAWN_CTOR = 0x6F6BFF20
CALLEES = [
    (0x6F6E6830, 95, 0x6F6E692F, "FAM0/1/2"),
    (0x6F6D5C90, 29, 0x6F6D5CDA, "FAM3"),
    (0x6F6C5630, 71, 0x6F6C5703, "FAM4"),
    (0x6F6DBC50, 81, 0x6F6DBD37, "FAM5"),
    (0x6F6DBDC0, 70, 0x6F6DBE8D, "FAM6"),
    (0x6F6CFB00, 53, 0x6F6CFB89, "FAM7"),
    (0x6F6CFB90, 10, 0x6F6CFBA7, "FAM8"),
    (0x6F6DBD40, 43, 0x6F6DBDBA, "FAM9"),
]


def run_s0():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    ok = sha == GAME_SHA
    check("s0:sha256", ok, sha[:16])
    w("== S0 Game.dll sha256 门＝%s（%s…）" % ("OK" if ok else "MISMATCH", sha[:16]))


def run_s1(img):
    w("== S1 R3 分发体 FUN_6f6d6ab0＝跳转表＋尾段真字节＋键串（轮 57 定谳F join）")
    ins = body(img, F_R3, 400)[:180]
    ok_len = len(ins) == 180 and ins[-1][0] == 0x6F6D6D08
    check("s1:extent", ok_len, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    t1 = table(img, 0x6F6D6D0C, 10)
    ok_t1 = t1 == (0x6F6D6AE5, 0x6F6D6AE5, 0x6F6D6AFA, 0x6F6D6B57, 0x6F6D6BAC,
                   0x6F6D6C1C, 0x6F6D6B81, 0x6F6D6C51, 0x6F6D6B6C, 0x6F6D6B97)
    check("s1:t1", ok_t1, " ".join("%08x" % v for v in t1))
    t2 = table(img, 0x6F6D6D34, 6)
    ok_t2 = t2 == (0x6F6D6B27, 0x6F6D6C07, 0x6F6D6B4D, 0x6F6D6C4A, 0x6F6D6C0E,
                   0x6F6D6C15)
    check("s1:t2", ok_t2, " ".join("%08x" % v for v in t2))
    t3 = table(img, 0x6F6D6D4C, 4)
    ok_t3 = t3 == (0x6F6D6C07, 0x6F6D6B4D, 0x6F6D6C4A, 0x6F6D6C15)
    check("s1:t3", ok_t3, " ".join("%08x" % v for v in t3))
    ok_tail = pin_bytes(img, 0x6F6D6C91,
                        bytes.fromhex("8b450883c0f983f80177 5c".replace(" ", "")))
    check("s1:tail_bytes", ok_tail, "族-7∈{0,1}→ja＝尾段仅族 7/8·族 9 跳过")
    slot_pins = [
        (0x6F6D6AE5, "mov ecx, dword ptr [ecx + 0x4d0]"),
        (0x6F6D6AFA, "mov ecx, dword ptr [ecx + 0x4d0]"),
        (0x6F6D6B57, "mov ecx, dword ptr [ecx + 0x4d4]"),
        (0x6F6D6BAC, "mov ecx, dword ptr [ecx + 0x4d8]"),
        (0x6F6D6C1C, "mov ecx, dword ptr [ecx + 0x4dc]"),
        (0x6F6D6B81, "mov ecx, dword ptr [ecx + 0x4e0]"),
        (0x6F6D6C51, "mov ecx, dword ptr [ecx + 0x4e4]"),
        (0x6F6D6B6C, "mov ecx, dword ptr [ecx + 0x4e8]"),
        (0x6F6D6B97, "mov ecx, dword ptr [ecx + 0x4ec]"),
    ]
    pins(img, slot_pins, "s1:slot9")
    call_pins = [
        (0x6F6D6AF0, "call 0x6f6e6830"),
        (0x6F6D6B05, "call 0x6f6e6830"),
        (0x6F6D6B62, "call 0x6f6d5c90"),
        (0x6F6D6BB7, "call 0x6f6c5630"),
        (0x6F6D6C27, "call 0x6f6dbc50"),
        (0x6F6D6B8D, "call 0x6f6dbdc0"),
        (0x6F6D6C5C, "call 0x6f6cfb00"),
        (0x6F6D6B77, "call 0x6f6cfb90"),
        (0x6F6D6BA2, "call 0x6f6dbd40"),
    ]
    pins(img, call_pins, "s1:call9")
    keys = {
        0x6FA5356C: "WESTRING_OE_TYPECAT_SUFFIX_TARGET",
        0x6FA53590: "WESTRING_OE_TYPECAT_SUFFIX_SPECIAL",
        0x6FA535B4: "WESTRING_OE_TYPECAT_SUFFIX_SCORESCREEN",
        0x6FA535DC: "WESTRING_OE_TYPECAT_SUFFIX_CASTER",
        0x6FA53600: "WESTRING_OE_TYPECAT_SUFFIX_EFFECT",
        0x6FA53624: "WESTRING_OE_TYPECAT_SUFFIX_AREAEFFECT",
        0x6FA5364C: "WESTRING_OE_TYPECAT_SUFFIX_MISSILE",
        0x6FA53670: "WESTRING_OE_TYPECAT_SUFFIX_NORMAL",
        0x6FA53694: "WESTRING_OE_TYPECAT_SUFFIX_TURNOFF",
        0x6FA536B8: "WESTRING_OE_TYPECAT_SUFFIX_RESEARCH",
        0x6FA536DC: "WESTRING_OE_TYPECAT_SUFFIX_BUFF",
        0x6FA536FC: "WESTRING_OE_TYPECAT_SUFFIX_DEAD",
        0x6FA5371C: "WESTRING_OE_TYPECAT_SUFFIX_DOODBASE",
        0x6FA53740: "WESTRING_OE_TYPECAT_SUFFIX_DOODVAR",
    }
    bad = [hex(v) for v, s in keys.items() if str_at(img, v) != s]
    check("s1:keys14", not bad, "miss %s" % ",".join(bad))
    pins(img, [
        (0x6F6D6B27, "mov ecx, 0x6fa535dc"),
        (0x6F6D6B31, "mov ecx, 0x6fa535b4"),
        (0x6F6D6B4D, "mov ecx, 0x6fa53590"),
        (0x6F6D6C07, "mov ecx, 0x6fa5356c"),
        (0x6F6D6BDC, "mov ecx, 0x6fa536b8"),
        (0x6F6D6BE6, "mov ecx, 0x6fa53694"),
        (0x6F6D6BF0, "mov ecx, 0x6fa53670"),
        (0x6F6D6C37, "mov ecx, 0x6fa536dc"),
        (0x6F6D6C6C, "mov ecx, 0x6fa536fc"),
        (0x6F6D6C4A, "mov ecx, 0x6fa53600"),
        (0x6F6D6C0E, "mov ecx, 0x6fa53624"),
        (0x6F6D6C15, "mov ecx, 0x6fa5364c"),
    ], "s1:suffix12")
    w("  T1=%s／T2=%s／T3=%s" % (
        " ".join("%08x" % v for v in t1), " ".join("%08x" % v for v in t2),
        " ".join("%08x" % v for v in t3)))
    w("  尾段真字节 @0x6f6d6c91＝8b 45 08 83 c0 f9 83 f8 01 77 5c＝族-7∈{0,1}"
      " unsigned→ja＝DOODBASE/DOODVAR 尾段仅族 7/8·族 9 跳过＝轮 57「族 7/8/9」"
      "订正笔（登记不翻原文）")
    w("  槽×族映射订正笔二＝0x4d0 实为族 0/1/2 三族（族 2 分支 0x6f6d6afa 同读"
      " [ecx+0x4d0]·五分发函数 T 表一致）＝轮 57「族 0/1」计数缺位补全")
    w("  族 2 后缀键：域0x22 状态0/1→TARGET/SPECIAL·域0x23→SCORESCREEN/CASTER；"
      "族 4 域0x22(状态0..5·T2)→CASTER/TARGET/SPECIAL/EFFECT/AREAEFFECT/MISSILE·"
      "域0x23→NORMAL/TURNOFF/RESEARCH；族 5 域0x22(状态0..3·T3)→TARGET/SPECIAL/"
      "EFFECT/MISSILE·域0x23→BUFF；族 7 域0x12∧状态1→DEAD")


def run_s2(img):
    w("== S2 槽装配 FUN_6f6bf5a0＝总管 DB 表初始化体")
    ins = body(img, F_FILL, 200)
    ok_len = len(ins) == 65 and ins[-1][0] == 0x6F6BF6E0
    check("s2:extent", ok_len, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins(img, [
        (0x6F6BF5A5, "push 0x6f930631"),
        (0x6F6BF5C9, "push 0x6f6c2dc0"),
        (0x6F6BF5CE, "push 0x6f6bfc70"),
        (0x6F6BF5D3, "push 0x4a"),
        (0x6F6BF5D5, "push 0x10"),
        (0x6F6BF5D8, "call 0x6f771ab4"),
        (0x6F6BF65C, "cmp dword ptr [0x6fbed448], 0"),
        (0x6F6BF667, "je 0x6f6bf6cf"),
    ], "s2:head")
    zero = [(0x6F6BF5E4, "0x4f0"), (0x6F6BF5EE, "0x4f4"), (0x6F6BF5F8, "0x4f8"),
            (0x6F6BF602, "0x4fc"), (0x6F6BF60C, "0x4d0"), (0x6F6BF616, "0x4d4"),
            (0x6F6BF620, "0x4d8"), (0x6F6BF62A, "0x4dc"), (0x6F6BF634, "0x4e0"),
            (0x6F6BF63E, "0x4e4"), (0x6F6BF648, "0x4e8"), (0x6F6BF652, "0x4ec")]
    bad = []
    for va, lbl in zero:
        got = list(img.md.disasm(img.r(va, 16), va))[:1]
        want = n("mov dword ptr [esi + %s], 0" % lbl)
        if got is None or n("%s %s" % (got[0].mnemonic, got[0].op_str)) != want:
            bad.append("%08x:%s" % (va, lbl))
    check("s2:zero12", not bad, "miss %s" % ",".join(bad))
    fill = [
        (0x6F6BF669, "call 0x6f706020"), (0x6F6BF66E, "mov dword ptr [esi + 0x4d0], eax"),
        (0x6F6BF674, "call 0x6f704510"), (0x6F6BF679, "mov dword ptr [esi + 0x4d4], eax"),
        (0x6F6BF67F, "call 0x6f7004d0"), (0x6F6BF684, "mov dword ptr [esi + 0x4d8], eax"),
        (0x6F6BF68A, "call 0x6f700b90"), (0x6F6BF68F, "mov dword ptr [esi + 0x4dc], eax"),
        (0x6F6BF695, "call 0x6f7061b0"), (0x6F6BF69A, "mov dword ptr [esi + 0x4e0], eax"),
        (0x6F6BF6A0, "call 0x6f702730"), (0x6F6BF6A5, "mov dword ptr [esi + 0x4e4], eax"),
        (0x6F6BF6AB, "call 0x6f702ac0"), (0x6F6BF6B0, "mov dword ptr [esi + 0x4e8], eax"),
        (0x6F6BF6B6, "call 0x6f705750"), (0x6F6BF6BD, "mov dword ptr [esi + 0x4ec], eax"),
        (0x6F6BF6C3, "call 0x6f6d8a10"), (0x6F6BF6CA, "call 0x6f6d7d40"),
    ]
    pins(img, fill, "s2:fill")
    w("  65 条 [0x6f6bf5a0,0x6f6bf6e1)·SEH 0x6f930631·FUN_6f771ab4(esi,0x10,0x4a,"
      "0x6f6bfc70,0x6f6c2dc0)·12 清零站 {+0x4f0..+0x4fc,+0x4d0..+0x4ec}·gate"
      " [0x6fbed448]==0 短路·八 getter 逐槽装配·尾段 FUN_6f6d8a10＋FUN_6f6d7d40"
      "＝全形 OK")
    dump(img, F_FILL, "体级", 200)


def run_s3(img):
    w("== S3 四 getter 认类（ctor join＝e0229 ctor 表）")
    spec = [
        (F_G_ITEM, 0x6F704595, 0x6Fbed47C, "0x6fbed47c", 0x6F6BFAE0, "0x6f6bfae0",
         "0x1f0", "push 0xd5e", "CItemDB"),
        (F_G_ABI, 0x6F700555, 0x6Fbed494, "0x6fbed494", 0x6F6BF400, "0x6f6bf400",
         "0x1f0", "push 0xd64", "CAbilityDB"),
        (F_G_UPG, 0x6F706235, 0x6Fbed49C, "0x6fbed49c", 0x6F6C04E0, "0x6f6c04e0",
         "0x1f0", "push 0xd66", "CUpgradeDB"),
        (F_G_SPAWN, 0x6F7057D5, 0x6Fbed4A4, "0x6fbed4a4", 0x6F6BFF20, "0x6f6bff20",
         "0x1cc", "push 0xd68", "CSpawnDB"),
    ]
    for entry, endva, glob, globs, ctor, ctors, size, lineno, cls in spec:
        ins = body(img, entry, 120)
        ok = len(ins) == 42 and ins[-1][0] == endva - 1
        check("s3:%08x:len" % entry, ok, "len=%d end=%08x" % (len(ins), ins[-1][0]))
        gsite = entry + (0x25 if entry == F_G_ITEM else
                         (0x25 if entry == F_G_ABI else
                          (0x25 if entry == F_G_UPG else 0x25)))
        pins(img, [
            (gsite, "mov eax, dword ptr [%s]" % globs),
            (entry + 0x2F, lineno),
            (entry + 0x39, "push %s" % size),
            (entry + 0x56, "call %s" % ctors),
            (entry + 0x5B, "mov dword ptr [%s], eax" % globs),
        ], "s3:%08x:pins" % entry)
        w("  FUN_%08x＝%s 惰性 getter（42 条·全局 %s·ctor %s e0229%s·分配 %s）" % (
            entry, cls, globs, ctors,
            " join" if cls != "CSpawnDB" else " 表外新认类（S4）", size))
        dump(img, entry, "FUN_%08x 体级" % entry, 120)


def run_s4(img):
    w("== S4 CSpawnDB ctor FUN_6f6bff20＝Splats\\SpawnData 贴图注册表")
    ins = body(img, F_SPAWN_CTOR, 120)
    ok = len(ins) == 40 and ins[-1][0] == 0x6F6BFF98
    check("s4:extent", ok, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins(img, [
        (0x6F6BFF25, "push 0x6f930808"),
        (0x6F6BFF4A, "push 0x6f97bb24"),
        (0x6F6BFF4F, "push 0x6fa52e30"),
        (0x6F6BFF54, "call 0x6f6c0670"),
        (0x6F6BFF60, "mov esi, 0x6fa515e8"),
        (0x6F6BFF65, "mov dword ptr [edi], 0x6fa52e0c"),
        (0x6F6BFF76, "call 0x6f6c5880"),
        (0x6F6BFF7E, "cmp esi, 0x6fa515f0"),
        (0x6F6BFF98, "ret"),
    ], "s4:pins")
    ok_path = str_at(img, 0x6FA52E30) == "Splats\\SpawnData"
    check("s4:path", ok_path, repr(str_at(img, 0x6FA52E30)))
    flda = struct.unpack_from("<I", img.data, img.off(0x6FA515E8))[0]
    fldb = struct.unpack_from("<I", img.data, img.off(0x6FA515EC))[0]
    ok_f = (str_at(img, flda) == "Model" and str_at(img, fldb) == "version")
    check("s4:fields", ok_f, "%r/%r" % (str_at(img, flda), str_at(img, fldb)))
    col = struct.unpack_from("<I", img.data, img.off(0x6FA52E0C - 4))[0]
    td = struct.unpack_from("<I", img.data, img.off(col + 0xC))[0]
    tdname = str_at(img, td + 8, 60)
    ok_td = tdname == ".?AVCSpawnDB@@"
    check("s4:td", ok_td, "COL=%08x TD=%08x name=%r" % (col, td, tdname))
    w("  40 条 [0x6f6bff20,0x6f6bff99)·SEH 0x6f930808·CWEDatabase ctor "
      "FUN_6f6c0670('Splats\\SpawnData','Name')·vt 0x6fa52e0c·COL 0x%08x→TD "
      "'%s'·字段表 [0x6fa515e8,0x6fa515f0) {'%s','%s'} 经 FUN_6f6c5880 注册"
      "＝CSpawnDB 认类（族 9 DB）" % (col, tdname, str_at(img, flda),
                                      str_at(img, fldb)))
    dump(img, F_SPAWN_CTOR, "体级", 120)
def run_s5(img):
    w("== S5 八 callee 体级（族 0..9 查询体）")
    specs = [
        (0x6F6E6830, 95, 0x6F6E692F, [
            (0x6F6E6843, "push ebx"),
            (0x6F6E6844, "mov ebx, dword ptr [ebp + 8]"),
            (0x6F6E6848, "mov esi, ecx"),
            (0x6F6E684D, "mov edi, dword ptr [ebp + 0xc]"),
            (0x6F6E6856, "call 0x6f6d5680"),
            (0x6F6E6866, "call 0x6f6e5150"),
            (0x6F6E687B, "ret 0xc"),
            (0x6F6E6881, "call 0x6f6c8d00"),
            (0x6F6E6889, "call 0x6f6d5240"),
            (0x6F6E6895, "call 0x6f6dd800"),
            (0x6F6E68AE, "call 0x6f6de6d0"),
            (0x6F6E68CD, "call 0x6f6d1010"),
            (0x6F6E68E2, "push 0x6fa51908"),
            (0x6F6E68EB, "call 0x6f6d1010"),
            (0x6F6E6903, "push 0x6f965c00"),
            (0x6F6E692C, "ret 0xc"),
        ], "族0/1/2 FUN_6f6e6830＝CUnitDB 名查询体（95 条 ret 0xc）＝特殊名表支"
           " FUN_6f6d5680→FUN_6f6e5150(WESTRING_SPECEQUIV)／Propernames 支 "
           "FUN_6f6d5240(vt+0x18 dom4)→FUN_6f6dd800(计数)→FUN_6f6de6d0(读值)"
           "／回退 FUN_6f6d1010 'Name'＋' '＋'EditorSuffix' 拼接"),
        (0x6F6D5C90, 29, 0x6F6D5CDA, [
            (0x6F6D5CAD, "call 0x6f6c8d00"),
            (0x6F6D5CBD, "push 0x6f97bb24"),
            (0x6F6D5CC3, "call 0x6f6d1010"),
            (0x6F6D5CD7, "ret 0xc"),
        ], "族3 FUN_6f6d5c90＝CItemDB 'Name' 单发（29 条 ret 0xc）"),
        (0x6F6C5630, 71, 0x6F6C5703, [
            (0x6F6C5663, "call 0x6f6c5190"),
            (0x6F6C567A, "mov ecx, 0x6fa52180"),
            (0x6F6C567F, "call 0x6f700320"),
            (0x6F6C5699, "push 0x6f96703c"),
            (0x6F6C56A0, "call 0x6f1205d4"),
            (0x6F6C56BE, "push 0x6fa51908"),
            (0x6F6C56C4, "call 0x6f6c5190"),
            (0x6F6C5700, "ret 0xc"),
        ], "族4 FUN_6f6c5630＝CAbilityDB 名查询体（71 条 ret 0xc）＝FUN_6f6c5190"
           " 父行解析查询＋WESTRING_UNKNOWN '%s (%s)' 回退（Ordinal_578）＋"
           "'EditorSuffix'"),
        (0x6F6DBC50, 81, 0x6F6DBD37, [
            (0x6F6DBC71, "call 0x6f6c8d00"),
            (0x6F6DBC80, "push 0x6fa5296c"),
            (0x6F6DBC8B, "call 0x6f6d1010"),
            (0x6F6DBC99, "push 0x6f988dbc"),
            (0x6F6DBCA4, "call 0x6f6d1010"),
            (0x6F6DBCBB, "mov ecx, 0x6fa52180"),
            (0x6F6DBCD0, "push 0x6f96703c"),
            (0x6F6DBCEF, "push 0x6fa51908"),
            (0x6F6DBD34, "ret 0xc"),
        ], "族5 FUN_6f6dbc50＝CBuffDB 名查询体（81 条 ret 0xc）＝'EditorName'→"
           "'Bufftip'→WESTRING_UNKNOWN '%s (%s)' 回退＋'EditorSuffix'"),
        (0x6F6DBDC0, 70, 0x6F6DBE8D, [
            (0x6F6DBDE1, "call 0x6f6c8d00"),
            (0x6F6DBDF1, "push 0x6f97bb24"),
            (0x6F6DBDF9, "call 0x6f6d1010"),
            (0x6F6DBE8A, "ret 0x10"),
        ], "族6 FUN_6f6dbdc0＝CUpgradeDB 名查询体（70 条 ret 0x10·四栈参含状态）"
           "＝'Name'[状态]＋WESTRING_UNKNOWN 回退＋'EditorSuffix'[状态]"),
        (0x6F6CFB00, 53, 0x6F6CFB89, [
            (0x6F6CFB22, "push 4"),
            (0x6F6CFB27, "call dword ptr [eax + 0x14]"),
            (0x6F6CFB38, "push 5"),
            (0x6F6CFB44, "call dword ptr [eax + 0x14]"),
            (0x6F6CFB51, "cmp al, 0x5f"),
            (0x6F6CFB86, "ret 0xc"),
        ], "族7 FUN_6f6cfb00＝CDestructableDB 域 4+5 取值体（53 条 ret 0xc·"
           "vt+0x14 双域·'_' 0x5f 首字符过滤＋' ' 前缀跳过）"),
        (0x6F6CFB90, 10, 0x6F6CFBA7, [
            (0x6F6CFB9B, "push 3"),
            (0x6F6CFBA0, "call dword ptr [eax + 0x14]"),
            (0x6F6CFBA4, "ret 0xc"),
        ], "族8 FUN_6f6cfb90＝CDoodadDB 域 3 直通体（10 条 ret 0xc）"),
        (0x6F6DBD40, 43, 0x6F6DBDBA, [
            (0x6F6DBD66, "call 0x6f6db730"),
            (0x6F6DBD76, "call 0x6f154050"),
            (0x6F6DBD7C, "call 0x6f1206e2"),
            (0x6F6DBD87, "cmp cl, 0x2e"),
            (0x6F6DBD8C, "cmp cl, 0x5c"),
            (0x6F6DBDA5, "mov byte ptr [esi + eax], 0"),
            (0x6F6DBDA2, "ret 0xc"),
        ], "族9 FUN_6f6dbd40＝CSpawnDB 'Model' 去扩展名体（43 条 ret 0xc）＝"
           "FUN_6f6db730（e0281 定谳G join·域 0）→FUN_6f154050 basename→"
           "倒序扫 '.' 截尾/'\\' 停"),
    ]
    for entry, cnt, endva, plst, note in specs:
        ins = body(img, entry, 400)
        end = ins[-1][0] + ins[-1][2] if ins else entry
        ok = len(ins) == cnt and end == endva
        check("s5:%08x:len" % entry, ok, "len=%d end=%08x" % (len(ins), end))
        pins(img, plst, "s5:%08x:pins" % entry)
        w("  %s" % note)
        dump(img, entry, "FUN_%08x 体级" % entry, 400)


def run_s6(img):
    w("== S6 族 0..9 业务名定谳＝五分发函数表＋名查询域键站")
    tabs = [
        ("R3 T1", 0x6F6D6D0C, 10, "6f6d6ae5 6f6d6ae5 6f6d6afa 6f6d6b57 6f6d6bac 6f6d6c1c 6f6d6b81 6f6d6c51 6f6d6b6c 6f6d6b97"),
        ("计数 T", 0x6F6D64FC, 10, "6f6d6476 6f6d6476 6f6d6476 6f6d6489 6f6d649c 6f6d64ab 6f6d64ba 6f6d64c9 6f6d64d8 6f6d64e7"),
        ("行柄 T", 0x6F6D6A7C, 10, "6f6d69e6 6f6d69e6 6f6d69e6 6f6d69f8 6f6d6a0a 6f6d6a1c 6f6d6a2e 6f6d6a40 6f6d6a52 6f6d6a64"),
        ("首行 T", 0x6F6D699C, 10, "6f6d6906 6f6d6906 6f6d6906 6f6d6918 6f6d692a 6f6d693c 6f6d694e 6f6d6960 6f6d6972 6f6d6984"),
        ("名查 T", 0x6F6D6850, 10, "6f6d654d 6f6d65f6 6f6d661a 6f6d665d 6f6d669a 6f6d66df 6f6d671f 6f6d6743 6f6d67de 6f6d682a"),
        ("名查域2 T", 0x6F6D6878, 8, "6f6d65af 6f6d6598 6f6d656a 6f6d6581 6f6d65c6 6f6d65dd 6f6d684a 06060600"),
        ("名查域2b T", 0x6F6D68B4, 8, "6f6d6795 6f6d6760 6f6d67b6 6f6d67ca 6f6d684a 04040400 04040404 04040404"),
        ("条目数 T", 0x6F6D6434, 8, "6f6d6367 6f6d6380 6f6d642a 6f6d6398 6f6d63b9 6f6d63d4 6f6d63ec 6f6d6411"),
    ]
    for name, va, cnt, want in tabs:
        vals = " ".join("%08x" % v for v in table(img, va, cnt))
        ok = vals == want
        check("s6:tab:%s" % name, ok, vals)
    w("  五分发函数（计数 FUN_6f6d6460/行柄 FUN_6f6d69d0/首行 FUN_6f6d68f0/名查 "
      "FUN_6f6d6530/条目数 FUN_6f6d6350）族→槽映射与 R3 T1 全一致＝族0/1/2→"
      "+0x4d0 CUnitDB·族3→+0x4d4 CItemDB·族4→+0x4d8 CAbilityDB·族5→+0x4dc "
      "CBuffDB·族6→+0x4e0 CUpgradeDB·族7→+0x4e4 CDestructableDB·族8→+0x4e8 "
      "CDoodadDB·族9→+0x4ec CSpawnDB")
    ins = body(img, 0x6F6DABF0, 20)
    ok = len(ins) == 2 and n(ins[0][1]) == n("mov eax, 2")
    check("s6:cnt2", ok, str(ins[:1]))
    pins(img, [
        (0x6F6DB6CE, "push 0x6f98901c"),
        (0x6F6E5110, "mov eax, 0x6f98929c"),
        (0x6F6E5117, "mov eax, 0x6f9892d8"),
        (0x6F6E51C0, "mov eax, 0x6f988dfc"),
        (0x6F6E51C7, "mov eax, 0x6f989368"),
        (0x6F6C5437, "mov eax, 0x6f9891a8"),
        (0x6F6C543E, "mov eax, 0x6fa528c4"),
        (0x6F6C5445, "mov eax, 0x6f988db0"),
        (0x6F6C5507, "mov esi, 0x6fa52914"),
        (0x6F6C550E, "mov esi, 0x6fa52920"),
        (0x6F6C5515, "mov esi, 0x6fa5292c"),
        (0x6F6C551C, "mov esi, 0x6fa52938"),
        (0x6F6C5523, "mov esi, 0x6f988d94"),
        (0x6F6C552A, "mov esi, 0x6f98901c"),
        (0x6F6C553E, "mov ecx, 0x42"),
        (0x6F6C554C, "cmovne eax, ecx"),
        (0x6F6D395D, "push 0x6f988db4"),
        (0x6F6C63A7, "mov esi, 0x6fa52920"),
        (0x6F6C63AE, "mov esi, 0x6fa5292c"),
        (0x6F6C63B5, "mov esi, 0x6fa52938"),
        (0x6F6C63BC, "mov esi, 0x6f98901c"),
        (0x6F6D39AE, "push 0x6f988db0"),
        (0x6F6D0400, "push 0x6fa4adb0"),
        (0x6F6D0414, "push 0x6f962b8c"),
        (0x6F6D03E5, "add eax, 7"),
        (0x6F6DAB0B, "push 2"),
    ], "s6:namekeys")
    keymap = {
        0x6F98901C: "Missileart", 0x6F98929C: "Specialart", 0x6F9892D8: "Targetart",
        0x6F988DFC: "Casterupgradeart", 0x6F989368: "ScoreScreenIcon",
        0x6F9891A8: "Researchart", 0x6FA528C4: "Unart", 0x6F988DB0: "Art",
        0x6FA52914: "CasterArt", 0x6FA52920: "TargetArt", 0x6FA5292C: "SpecialArt",
        0x6FA52938: "EffectArt", 0x6F988D94: "Areaeffectart", 0x6F988DB4: "Buffart",
        0x6FA4ADB0: "none", 0x6F962B8C: "_", 0x6F970C50: ".mdl",
        0x6F97BB24: "Name", 0x6FA51908: "EditorSuffix", 0x6F965C00: " ",
        0x6FA52180: "WESTRING_UNKNOWN", 0x6F988DBC: "Bufftip", 0x6FA5296C: "EditorName",
        0x6F96703C: "%s (%s)", 0x6F989048: "Propernames",
        0x6F950B78: "%s_V%d", 0x6FA57200: "WorldEditStrings",
        0x6FA57214: "WESTRING_WARNING_MISSINGSTRING",
    }
    bad = [hex(v) for v, s in keymap.items() if str_at(img, v) != s]
    check("s6:strings", not bad, "miss %s" % ",".join(bad))
    w("  域键全谱＝族0{0x12→vt+0x14 dom0x23+哨兵/0x1e→dom0x20/0x26→dom0(file)"
      "+band 门+'%s_V%d'+'.mdl'/0x27→'Art'/0x2e→dom0x14+哨兵/0x2f→dom0x15|0x16}"
      "·族1 'Missileart' 计数恒 2（FUN_6f6dabf0 mov eax,2）·族2 'Targetart'/"
      "'Specialart'/'ScoreScreenIcon'/'Casterupgradeart'·族4 'CasterArt'/…/"
      "'Missileart'＋'Art'/'Unart'/'Researchart'（变体≠0 行键首字符→0x42 'B'"
      " 换键·FUN_6f6c54e0）·族5 'Buffart'＋'TargetArt'/'SpecialArt'/'EffectArt'/"
      "'Missileart'·族6 'Art' 带变体·族7 dom7/8＋'none'/'_' 校验·族8 dom2/3")
    w("  业务名＝族0/1/2 单位（CUnitDB）·族3 物品（CItemDB）·族4 技能（CAbilityDB）"
      "·族5 光环/增益（CBuffDB）·族6 科技升级（CUpgradeDB）·族7 可破坏物"
      "（CDestructableDB）·族8 装饰物（CDoodadDB）·族9 Splat 出生贴图（CSpawnDB）")


def run_s7(img):
    w("== S7 特殊名表＝运行期初始化（静态字节≠objId）")
    d0 = struct.unpack_from("<I", img.data, img.off(0x6Fbed3D8))[0]
    check("s7:static_nonid", d0 == 0x3ADA3ABD, "%08x" % d0)
    ins = body(img, 0x6F017860, 120)
    end = ins[-1][0] + ins[-1][2] if ins else 0
    ok = end == 0x6F0179F4 and ins[-1][1].startswith("ret")
    check("s7:init_extent", ok, "len=%d end=%08x" % (len(ins), end))
    pins(img, [
        (0x6F017864, "mov dword ptr [ebp - 4], 0x54414c54"),
        (0x6F017883, "mov dword ptr [0x6fbed3d8], eax"),
        (0x6F017888, "mov dword ptr [ebp - 4], 0x4845524f"),
        (0x6F0178A7, "mov dword ptr [0x6fbed3dc], eax"),
        (0x6F0178CB, "mov dword ptr [0x6fbed3e0], eax"),
        (0x6F0178EF, "mov dword ptr [0x6fbed3e4], eax"),
        (0x6F017913, "mov dword ptr [0x6fbed3e8], eax"),
        (0x6F017941, "mov dword ptr [0x6fbed3ec], eax"),
        (0x6F017965, "mov dword ptr [0x6fbed3f0], eax"),
        (0x6F017989, "mov dword ptr [0x6fbed3f4], eax"),
        (0x6F0179A3, "mov dword ptr [0x6fbed3f8], eax"),
        (0x6F0179D1, "mov dword ptr [0x6fbed3fc], eax"),
        (0x6F0179EB, "mov dword ptr [0x6fbed400], eax"),
    ], "s7:init_pins")
    names = ["WESTRING_SPECEQUIV_TALT", "WESTRING_SPECEQUIV_HERO"]
    names += ["WESTRING_SPECEQUIV_TWN%d" % i for i in range(1, 10)]
    ptrs = table(img, 0x6FA50D2C, 11)
    bad = [str(i) for i in range(11) if str_at(img, ptrs[i]) != names[i]]
    check("s7:names11", not bad, "miss idx %s" % ",".join(bad))
    ids = ["TALT", "HERO"] + ["TWN%d" % i for i in range(1, 10)]
    w("  静态首 dword @0x6fbed3d8＝0x%08x（遗留浮点数组·非 objId）＝运行期由 "
      "FUN_6f017860（%d 条·字节交换舞步 0x54414c54→'TALT' 等五形）写入 11 槽 "
      "{%s}＝名表 0x6fa50d2c 11 指针 WESTRING_SPECEQUIV_* 一一对应＝扫描 "
      "FUN_6f6d5680（[0x6fbed3d8,0x6fbed404) 11 dword）＋按名 FUN_6f6e5150"
      "（cmp 0xb）＋索引 FUN_6f6e5140（cmp 0xa）" % (d0, len(ins), "/".join(ids)))
    dump(img, 0x6F017860, "FUN_6f017860 体级", 120)


def run_s8(img):
    w("== S8 上游链＝总管装配尾段→驱动→走查→注册")
    pins(img, [
        (0x6F6D8A15, "push 0x6f93107b"),
        (0x6F6D8A21, "sub esp, 0x198"),
        (0x6F6D8A75, "call 0x6f6d61d0"),
        (0x6F6D8A7A, "lea ecx, [edi + 0x1d0]"),
        (0x6F6D8A80, "call 0x6f6dbfe0"),
    ], "s8:d8a10_head")
    sites = [0x6F6DA628, 0x6F6DA638, 0x6F6DA648, 0x6F6DA658, 0x6F6DA668, 0x6F6DA678]
    doms = [0x22, 0x23, 0x12, 0x2F, 0x30, 0x36]
    ok_sites = e8_census(img, 0x6F6D5E10) == sites
    check("s8:six_calls", ok_sites, str([hex(x) for x in e8_census(img, 0x6F6D5E10)]))
    ok_doms = True
    for site, dom in zip(sites, doms):
        blk = img.r(site - 2, 3)
        if blk[0] != 0x6A or blk[1] != dom or blk[2] != 0xE8:
            ok_doms = False
    check("s8:six_doms", ok_doms, "域 {0x22,0x23,0x12,0x2f,0x30,0x36}")
    ins = body(img, 0x6F6D5E10, 300)
    ok = len(ins) == 116 and ins[-1][0] == 0x6F6D5F54
    check("s8:d5e10", ok, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins(img, [(0x6F6D5E40, "call 0x6f6d5f60"),
               (0x6F6D5F45, "cmp ebx, 0xc")], "s8:d5e10_pins")
    ins = body(img, 0x6F6D5F60, 300)
    ok = len(ins) == 86 and ins[-1][0] == 0x6F6D6078
    check("s8:d5f60", ok, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins(img, [
        (0x6F6D5F84, "call 0x6f6d6460"),
        (0x6F6D5FA4, "call 0x6f6d69d0"),
        (0x6F6D5FB8, "call 0x6f6d6350"),
        (0x6F6D5FC7, "call 0x6f6d68f0"),
        (0x6F6D5FF9, "call 0x6f6d6530"),
        (0x6F6D6020, "call 0x6f6d6ab0"),
        (0x6F6D6041, "call 0x6f6c5e30"),
    ], "s8:d5f60_pins")
    ins = body(img, 0x6F6C5E30, 300)
    ok = len(ins) == 167 and ins[-1][0] == 0x6F6C6019
    check("s8:c5e30", ok, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins(img, [
        (0x6F6C5E53, "push 0x7fffffff"),
        (0x6F6C5E61, "call 0x6f120682"),
        (0x6F6C5E6B, "add edi, 0x188"),
        (0x6F6C5EC6, "push 0x6fa53764"),
        (0x6F6C5F59, "push 0x6fa52340"),
        (0x6F6C5FF2, "mov ecx, 0x6fa52180"),
        (0x6F6C6019, "ret 0x10"),
    ], "s8:c5e30_pins")
    e8 = e8_census(img, 0x6F6C5E30)
    hosts = sorted(prologue_of(img, s) for s in e8)
    check("s8:c5e30_callers", e8 == [0x6F6C6113, 0x6F6D6041] and hosts == [0x6F6C6020, 0x6F6D5F60],
          str([hex(x) for x in e8]))
    ins = body(img, 0x6F6D7D40, 20)
    ok = len(ins) == 6 and ins[-1][0] == 0x6F6D7D56
    check("s8:d7d40", ok, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins(img, [
        (0x6F6D7D40, "lea eax, [ecx + 0x4f0]"),
        (0x6F6D7D46, "mov edx, 0x6f6e8090"),
        (0x6F6D7D4C, "mov ecx, 0x6fa5378c"),
        (0x6F6D7D51, "call 0x6f701b70"),
    ], "s8:d7d40_pins")
    w("  FUN_6f6d8a10＝总管域预缓存驱动（2218 条线性窗 [0x6f6d8a10,0x6f6da6fd)"
      "·含跳表脱锚区·体尾沿留·槽装配尾段调用）→六呼 FUN_6f6d5e10(总管,域,容器)"
      " 域 {0x22,0x23,0x12,0x2f,0x30,0x36}→FUN_6f6d5e10（116 条 ret 8·12 族循环"
      " cmp ebx,0xc）→FUN_6f6d5f60（86 条 ret 0xc·行柄/计数/首行/名/R3/注册 六站"
      " 全钉）→FUN_6f6c5e30（167 条 ret 0x10·注册体·E8 恰 2 站 {0x6f6c6020 体/"
      "FUN_6f6d5f60}·Ordinal_509 折叠去重·stride 0x188）＋FUN_6f6d7d40（6 条·"
      "FUN_6f701b70(0x6fa5378c,mgr+0x4f0,0x6f6e8090) 尾注册步）")
    dump(img, 0x6F6D5E10, "FUN_6f6d5e10 体级", 300)
    dump(img, 0x6F6D5F60, "FUN_6f6d5f60 体级", 300)
    dump(img, 0x6F6D7D40, "FUN_6f6d7d40 体级", 20)


def run_s9(img):
    w("== S9 查询原语族（体界＋站钉）")
    specs = [
        (0x6F6D1010, 76, 0x6F6D1102, [
            (0x6F6D1023, "cmp dword ptr [ecx + 0x1cc], 0"),
            (0x6F6D104C, "lea esi, [ecx + 0x1d4]"),
            (0x6F6D1063, "call 0x6f6de490"),
            (0x6F6D10E5, "call 0x6f6d0830"),
            (0x6F6D108E, "call 0x6f6c8d40"),
            (0x6F6D10AC, "call 0x6f7020d0"),
            (0x6F6D10C1, "ret 0x14"),
        ], "FUN_6f6d1010＝双带字段查询体（76 条 ret 0x14）＝[db+0x1cc] 扩展带门→"
           "[db+0x1d0/0x1d8] 标准带/自定义带 FUN_6f6de490 探测/FUN_6f6d0830 带查"
           "→回退 FUN_6f6c8d40+FUN_6f7020d0"),
        (0x6F6C5190, 63, 0x6F6C5227, [
            (0x6F6C51B9, "call 0x6f6c8d00"),
            (0x6F6C51C5, "call 0x6f6de4b0"),
            (0x6F6C51D7, "call 0x6f6c6230"),
            (0x6F6C51FA, "call 0x6f6d1010"),
            (0x6F6C520F, "ret 0x18"),
        ], "FUN_6f6c5190＝父行解析查询体（63 条 ret 0x18）＝FUN_6f6de4b0 门→"
           "FUN_6f6c6230 父行 id→FUN_6f6d1010"),
        (0x6F6C8D00, 12, 0x6F6C8D1F, [
            (0x6F6C8D00, "mov eax, ecx"),
            (0x6F6C8D02, "mov byte ptr [edx], cl"),
            (0x6F6C8D07, "mov byte ptr [edx + 3], al"),
            (0x6F6C8D1A, "mov byte ptr [edx + 4], 0"),
            (0x6F6C8D1E, "ret"),
        ], "FUN_6f6c8d00＝objId→4 字符键体（12 条 bare ret·LSB 先序）"),
        (0x6F700320, 65, 0x6F7003EE, [
            (0x6F700342, "mov ecx, 0x6fa57200"),
            (0x6F700347, "call 0x6f7020d0"),
            (0x6F700360, "push 0x6fa57214"),
            (0x6F7003A6, "push 0x6f956938"),
            (0x6F7003CA, "call 0x6f7029f0"),
        ], "FUN_6f700320＝WorldEditStrings 键读值转串（65 条）＝键基 0x6fa57200 "
           "FUN_6f7020d0→缺串回退 WESTRING_WARNING_MISSINGSTRING→'%s: %s' 警告"
           "→FUN_6f7029f0"),
        (0x6F6D5680, 10, 0x6F6D569C, [
            (0x6F6D5680, "mov eax, 0x6fbed3d8"),
            (0x6F6D568C, "cmp eax, 0x6fbed404"),
            (0x6F6D5693, "xor eax, eax"),
        ], "FUN_6f6d5680＝特殊表 objId 扫描体（10 条·[0x6fbed3d8,0x6fbed404)）"),
        (0x6F6E5150, 21, 0x6F6E518E, [
            (0x6F6E5157, "cmp dword ptr [ecx*4 + 0x6fbed3d8], eax"),
            (0x6F6E5161, "cmp ecx, 0xb"),
            (0x6F6E5157, "cmp dword ptr [ecx*4 + 0x6fbed3d8], eax"),
            (0x6F6E516B, "mov ecx, 0x6fa52180"),
            (0x6F6E5170, "call 0x6f700320"),
            (0x6F6E5179, "mov ecx, dword ptr [ecx*4 + 0x6fa50d2c]"),
            (0x6F6E518B, "ret 4"),
        ], "FUN_6f6e5150＝特殊表按名取 WESTRING 体（21 条 ret 4·未命中→"
           "WESTRING_UNKNOWN）"),
        (0x6F6D5240, 11, 0x6F6D5257, [
            (0x6F6D5243, "mov eax, dword ptr [ecx]"),
            (0x6F6D5245, "push 4"),
            (0x6F6D524A, "call dword ptr [eax + 0x18]"),
            (0x6F6D5254, "ret 4"),
        ], "FUN_6f6d5240＝DB vt+0x18 域 4 成员判定薄壳（11 条 ret 4）"),
        (0x6F6DD800, 23, 0x6F6DD83F, [
            (0x6F6DD819, "call 0x6f6c8d00"),
            (0x6F6DD81E, "push 0x6f989048"),
            (0x6F6DD829, "call 0x6f6d0690"),
            (0x6F6DD83C, "ret 4"),
        ], "FUN_6f6dd800＝'Propernames' 列计数体（23 条 ret 4·FUN_6f6d0690）"),
        (0x6F6DE6D0, 29, 0x6F6DE71B, [
            (0x6F6DE6ED, "call 0x6f6c8d00"),
            (0x6F6DE6FE, "push 0x6f989048"),
            (0x6F6DE704, "call 0x6f6d1010"),
            (0x6F6DE718, "ret 0x10"),
        ], "FUN_6f6de6d0＝'Propernames'[状态] 读值体（29 条 ret 0x10）"),
        (0x6F154050, 36, 0x6F154098, [
            (0x6F15405A, "mov dl, 0x5c"),
            (0x6F15405F, "call 0x6f12067c"),
            (0x6F154064, "mov dl, 0x2f"),
            (0x6F15407E, "call 0x6f120634"),
            (0x6F154087, "ret 4"),
        ], "FUN_6f154050＝basename 取体（36 条 ret 4·strrchr '\\\\'/'/' 双扫→后 "
           "段拷贝）"),
        (0x6F6E81F0, 13, 0x6F6E820D, [
            (0x6F6E81F0, "test ecx, ecx"),
            (0x6F6E8200, "cmp al, 0x5f"),
            (0x6F6E820C, "ret"),
        ], "FUN_6f6e81f0＝空串/'_' 哨兵校验体（13 条 bare ret·1=哨兵/0=有效）"),
    ]
    for entry, cnt, endva, plst, note in specs:
        ins = body(img, entry, 200)
        end = ins[-1][0] + ins[-1][2] if ins else entry
        ok = len(ins) == cnt and end == endva
        check("s9:%08x:len" % entry, ok, "len=%d end=%08x" % (len(ins), end))
        pins(img, plst, "s9:%08x:pins" % entry)
        w("  %s" % note)


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_oecal_ev.py [--write|--check]")
        return 2
    img = Image(GAME_DLL)
    run_s0()
    run_s1(img)
    run_s2(img)
    run_s3(img)
    run_s4(img)
    run_s5(img)
    run_s6(img)
    run_s7(img)
    run_s8(img)
    run_s9(img)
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
