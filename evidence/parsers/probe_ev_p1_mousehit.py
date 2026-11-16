#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0244 ev-p1-mousehit——前端鼠标命中与控件激活静态取证探针（确定性，双跑同哈希）。

输入：
  evidence/raw/out-2026111615{2401,2411,2412,2802,3132,3243,3733,3908,4217,4405,4603}-ev-p1-mousehit-*.json（11 份，jobs a..k）
  testdata/WarcraftIIIFrozenThrone/Game.dll（活档零桥：节表/RTTI/vtable 槽值/立即数普查）
输出：
  evidence/summaries/ev-p1-mousehit.txt（自足摘要：链路逐段+地址+字段+适用范围+未决+验收输入）
双层解析：content[].text 内 JSON → normalized_result；空/isError 不算证据（探针断言 subject 全等）。
"""
import hashlib
import json
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = ROOT / "evidence" / "summaries" / "ev-p1-mousehit.txt"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAWS = [
    ("a", "out-20261116152401-ev-p1-mousehit-a-dispatch-qk9t.json"),
    ("b", "out-20261116152411-ev-p1-mousehit-b-keydispatch-wkqx.json"),
    ("c", "out-20261116152412-ev-p1-mousehit-c-primitive-callers-hyyl.json"),
    ("d", "out-20261116152802-ev-p1-mousehit-d-walker-2dal.json"),
    ("e", "out-20261116153132-ev-p1-mousehit-e-routers-psxp.json"),
    ("f", "out-20261116153243-ev-p1-mousehit-f-installers-q83p.json"),
    ("g", "out-20261116153733-ev-p1-mousehit-g-cliobserver-isbv.json"),
    ("h", "out-20261116153908-ev-p1-mousehit-h-buttonpath-jx9h.json"),
    ("i", "out-20261116154217-ev-p1-mousehit-i-bases-uxi2.json"),
    ("j", "out-20261116154405-ev-p1-mousehit-j-walkfinal-2zr1.json"),
    ("k", "out-20261116154603-ev-p1-mousehit-k-framewalk-1605.json"),
    # 零桥复用（E-0162 在档 raw，只读消费 FUN_6f09b490 体）：
    ("e162a", "out-20261112000340-e162a-title-trigger-8sm8.json"),
]

checks = []


def ck(name, cond):
    checks.append((bool(cond), name))


def sha256_file(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


# ---------- raw 双层解析 ----------
def load_raw(path):
    d = json.loads(Path(path).read_text(encoding="utf-8"))
    items = {}
    n_ok = 0
    for r in d.get("results", []):
        call = r.get("call") or {}
        tool = call.get("tool")
        args = call.get("args") or {}
        key = args.get("procedure") or args.get("address") or args.get("start")
        body = ""
        for t in (r.get("result") or {}).get("content") or []:
            if isinstance(t, dict) and t.get("type") == "text":
                body += t.get("text", "")
        if not body:
            items[(tool, key)] = None
            continue
        j = json.loads(body)
        dig = (j.get("subject") or {}).get("digest", {}).get("sha256", "")
        if dig != GAME_SHA:
            raise SystemExit(f"subject mismatch in {path.name}: {key} {dig}")
        n_ok += 1
        items[(tool, key)] = j.get("normalized_result")
    return items, n_ok, len(d.get("results", []))


RAW_SHA = {}
PC = {}      # (tool, proc) -> normalized_result
CALLS = {}   # tag -> (ok, total)
for tag, fn in RAWS:
    p = RAW / fn
    RAW_SHA[tag] = sha256_file(p)
    items, ok, total = load_raw(p)
    CALLS[tag] = (ok, total)
    PC.update(items)
    ck(f"raw[{tag}] subject 全等 Game.dll（{ok}/{total} 调用非空）", ok == total and total > 0)


def pc(proc):
    v = PC.get(("procedure_pseudo_code", proc))
    if not isinstance(v, str):
        raise SystemExit(f"missing pseudo {proc}")
    return v


def callers(proc):
    v = PC.get(("procedure_callers", proc))
    return v if isinstance(v, list) else []


def xrefs(addr):
    v = PC.get(("xrefs", addr))
    return v if isinstance(v, list) else []


def resolve(addr):
    v = PC.get(("resolve_containing_procedure", addr))
    if isinstance(v, dict):
        return (v.get("procedure") or {}).get("address")
    return None


# ---------- 活档零桥 ----------
blob = GAME.read_bytes()
ck("Game.dll sha256", hashlib.sha256(blob).hexdigest() == GAME_SHA)
pe = struct.unpack_from("<I", blob, 0x3C)[0]
nsec = struct.unpack_from("<H", blob, pe + 6)[0]
optsz = struct.unpack_from("<H", blob, pe + 20)[0]
IB = struct.unpack_from("<I", blob, pe + 24 + 28)[0]
SECS = []
for i in range(nsec):
    o = pe + 24 + optsz + i * 40
    nm = blob[o:o + 8].rstrip(b"\0").decode("latin1")
    vs, va, rs, ra = struct.unpack_from("<IIII", blob, o + 8)
    SECS.append((nm, IB + va, vs, ra, rs))


def va_off(v):
    for nm, base, vs, ra, rs in SECS:
        if base <= v < base + vs:
            return ra + (v - base)
    return None


def rd(v, n):
    o = va_off(v)
    return blob[o:o + n] if o is not None else b""


def u32(v):
    b = rd(v, 4)
    return struct.unpack("<I", b)[0] if b else None


def cstr(v, cap=96):
    return rd(v, cap).split(b"\0")[0].decode("latin1")


def col_name(vt):
    col = u32(vt - 4)
    if not col:
        return None
    td = u32(col + 12)
    if not td:
        return None
    return cstr(td + 8)


def vslot(vt, i):
    return u32(vt + i * 4)


# vtable 身份（零桥 RTTI）
VT = {
    "CLayerInputObserver": 0x6F95A6AC,
    "CFrame": 0x6F95A760,
    "CSimpleFrame": 0x6F95C8A4,
    "CScreenFrame": 0x6F95D2E4,
    "CControl": 0x6F95CBF4,
    "CButtonFrame": 0x6F95B318,
    "CListBoxWar3": 0x6F976390,
    "CEditBox": 0x6F95BCBC,
    "CGlueButtonWar3": 0x6F975D40,
    "CGlueEditBoxWar3": 0x6F9760F4,
    "CSlashChatBox": 0x6F977278,
    "CBattleNetChatEditBox": 0x6F97E1F4,
    "CChatEditBox": 0x6F98FB7C,
}
for nm, vt in VT.items():
    ck(f"RTTI[{nm}] COL 名串 == .?AV{nm}@@", col_name(vt) == f".?AV{nm}@@")

# 槽值锚（本刀定谳）
ck("CLayerInputObserver slot3 == 0x6f09b490（帧族键分发器=路由器观察者回调）",
   vslot(VT["CLayerInputObserver"], 3) == 0x6F09B490)
ck("CLayerInputObserver slot2 == 0x6f056af0（CObserver 注册）",
   vslot(VT["CLayerInputObserver"], 2) == 0x6F056AF0)
for nm in ("CControl", "CButtonFrame", "CGlueButtonWar3"):
    ck(f"{nm} 槽14/15/16 == 0x6f0bec20/0x6f0bedf0/0x6f0bedb0",
       vslot(VT[nm], 14) == 0x6F0BEC20 and vslot(VT[nm], 15) == 0x6F0BEDF0
       and vslot(VT[nm], 16) == 0x6F0BEDB0)
for nm in ("CFrame", "CScreenFrame"):
    ck(f"{nm} 槽14/16 == 别名 thunk 0x6f09ba20/0x6f09ba40",
       vslot(VT[nm], 14) == 0x6F09BA20 and vslot(VT[nm], 16) == 0x6F09BA40)
ck("CFrame 槽10 == 0x6f0a22b0（命中自测基座：+0x108 门→坐标→FUN_6f0bd460）",
   vslot(VT["CFrame"], 10) == 0x6F0A22B0)
ck("CSimpleFrame 槽10 == 0x6f0ba1a0（rect 自测 +0x98..+0xa4）且槽3 == 0x6f0bd920（E-0209③ 同址）",
   vslot(VT["CSimpleFrame"], 10) == 0x6F0BA1A0 and vslot(VT["CSimpleFrame"], 3) == 0x6F0BD920)
ck("CSimpleFrame 槽14 == 0x6f0b9b50（坐标委派槽10）",
   vslot(VT["CSimpleFrame"], 14) == 0x6F0B9B50)
ck("CEditBox/CGlueEditBoxWar3/CSlashChatBox/CBattleNetChatEditBox/CChatEditBox 槽14 == 0x6f0afa70",
   all(vslot(VT[n], 14) == 0x6F0AFA70 for n in
       ("CEditBox", "CGlueEditBoxWar3", "CSlashChatBox", "CBattleNetChatEditBox", "CChatEditBox")))
ck("CEditBox 槽15/16 == 0x6f0afac0/0x6f0afab0",
   vslot(VT["CEditBox"], 15) == 0x6F0AFAC0 and vslot(VT["CEditBox"], 16) == 0x6F0AFAB0)

# 数据域锚
for a in (0x6FBB88E8, 0x6FBB88EC, 0x6FBB88F4, 0x6FBB88F8, 0x6FBB8900, 0x6FBB8904, 0x6FBB8908,
          0x6FBB890C, 0x6FBB8910, 0x6FBB9D7C, 0x6FBB9D80, 0x6FBB9D88, 0x6FBB9D8C, 0x6FBB9D90,
          0x6FBB9D94, 0x6FBB9D98, 0x6FBB9DC0, 0x6FBB9DC8, 0x6FBB9E04, 0x6FBB9E08,
          0x6FB6630C, 0x6FB66424, 0x6FB6643C, 0x6FB6645C, 0x6FBDAB80):
    ck(f"数据址 {a:#x} 落已初始化节内", va_off(a) is not None)

# 0x40060064 立即数 .text 普查（与 Ghidra search_bytes 46 命中对合）
n_local = 0
for nm, base, vs, ra, rs in SECS:
    if base <= 0x6F001000 and 0x6F94D000 <= base + vs:
        seg = blob[ra + (0x6F001000 - base): ra + (0x6F94D000 - base)]
        n_local = seg.count(b"\x64\x00\x06\x40")
gh = PC.get(("search_bytes", "0x6f001000"))
gh_hits = []
if isinstance(gh, dict):
    gh_hits = gh.get("matches") or []
ck("0x40060064 立即数本地计数 == Ghidra search_bytes 46 命中", n_local == len(gh_hits) == 46)

# 伪码指纹（关键体必含锚）
FP = [
    ("0x6f059e90", "DAT_6fbb88f8 = DAT_6fbb88f8 | 1 <<"),
    ("0x6f059f00", "DAT_6fbb88f8 = DAT_6fbb88f8 & ~"),
    ("0x6f09b490", "0x400500c8"),
    ("0x6f09b490", "0x40060068"),
    ("0x6f09bb60", "DAT_6fbb9d8c"),
    ("0x6f09bc10", "_DAT_6fb6630c"),
    ("0x6f099b70", "DAT_6fbb9d7c"),
    ("0x6f099b30", "DAT_6fbb9d98"),
    ("0x6f0598f0", "DAT_6fbb8910"),
    ("0x6f059160", "0x40060064"),
    ("0x6f09c6f0", "DAT_6fbb9d7c = in_ECX"),
    ("0x6f09c750", "DAT_6fbb9d80 = in_ECX"),
    ("0x6f0bec20", "FUN_6f0bd460" if False else "FUN_6f0be2d0(4)"),
    ("0x6f0bedf0", "FUN_6f0be3a0"),
    ("0x6f0bedb0", "FUN_6f0be3e0"),
    ("0x6f0bd460", "0x50)"),
    ("0x6f0aac60", "0x40090069"),
    ("0x6f0be3a0", "_DAT_6fb6642c = 0x40090064"),
    ("0x6f0be3e0", "_DAT_6fb6645c = 0x40090067"),
    ("0x6f0a22b0", "0x108"),
    ("0x6f0ba1a0", "0x54)"),
]
for proc, frag in FP:
    ck(f"指纹 {proc} 含「{frag}」", frag in pc(proc))

ck("FUN_6f0bec20 callers == [0x6f0afa70]（CEditBox 槽14 覆写唯一 caller）",
   callers("0x6f0bec20") == ["0x6f0afa70"])
ck("FUN_6f0bedf0 callers == [0x6f0afac0]", callers("0x6f0bedf0") == ["0x6f0afac0"])
ck("FUN_6f0bedb0 callers == [0x6f0afab0]", callers("0x6f0bedb0") == ["0x6f0afab0"])
ck("FUN_6f09b490 callers 空（纯虚槽安装位=数据引用 0x6f95a6b8=CLayerInputObserver slot3）",
   callers("0x6f09b490") == [] and xrefs("0x6f09b490") == ["0x6f95a6b8"])
ck("FUN_6f153df0 callers ⊆ {0x6f153490,0x6f153550,0x6f153710}",
   set(callers("0x6f153df0")) <= {"0x6f153490", "0x6f153550", "0x6f153710"})
ck("DAT_6fbb9d80 xrefs 含写方站 0x6f09c750/0x6f09ddf0",
   "0x6f09c750" in xrefs("0x6fbb9d80") and "0x6f09ddf0" in xrefs("0x6fbb9d80"))
ck("FUN_6f0bd460 callers 14 站含 CFrame 槽10 带（0x6f0a19d0/0x6f0a22b0/0x6f0a3d20）",
   {"0x6f0a19d0", "0x6f0a22b0", "0x6f0a3d20"} <= set(callers("0x6f0bd460")))
ck("DAT_6fbb9d90 写站仅 slot7 族+拆除（0x6f09cfd3/0x6f09d009/0x6f099081/0x6f099093）",
   set(xrefs("0x6fbb9d90")) >= {"0x6f09cfd3", "0x6f09d009", "0x6f099081", "0x6f099093"} and
   set(xrefs("0x6fbb9d90")) <= {"0x6f099081", "0x6f099093", "0x6f09bb73", "0x6f09bb93",
                                "0x6f09bbdd", "0x6f09bc5a", "0x6f09bc8d", "0x6f09bcc9",
                                "0x6f09bcec", "0x6f09bd16", "0x6f09bd4d", "0x6f09cfd3",
                                "0x6f09cfe9", "0x6f09d009"})
ck("0x6f0ac216 归属 FUN_6f0ac180=CCheckBox ctor（E-0108 事实② 同址）",
   resolve("0x6f0ac216") == "0x6f0ac180")

# ---------- 摘要 ----------
L = []
W = L.append
W("E-0244 前端鼠标命中与控件激活静态链——ev-p1-mousehit 探针摘要")
W("=" * 78)
W(f"目标：Game.dll sha256 {GAME_SHA}")
W("输入 raw（11 份，subject 逐份全等；sha256 见下）：")
for tag, fn in RAWS:
    W(f"  [{tag}] evidence/raw/{fn}")
    W(f"       sha256 {RAW_SHA[tag]}")
W("零桥：Game.dll 活档（节表/RTTI COL/vtable 槽值/立即数普查/数据域定位）。")
W(f"断言：{sum(1 for c, _ in checks if c)}/{len(checks)} PASS（双跑同哈希）。")
W("")
W("## §1 链路总图（点→候选→门控→捕获/释放→激活→fire）")
W("")
W("物理层（E-0174 D7 已证，本刀只复述接口）：wndproc FUN_6f153710 → 掩码门 FUN_6f152d00")
W("（201/202→1、204/205→4、207/208→2、20b/20c→8/0x10）→ 环压入 FUN_6f153650（基 0x6fbdaa38，")
W("stride 0x14 五字段）+SetCapture/ReleaseCapture（DAT_6fbdaa34）+位置缓存 FUN_6f153df0。")
W("")
W("①环读：引擎主循环 FUN_6f05f710（[ctx+0x44]&2 门）→ 第二泵驱动 FUN_6f059b00：")
W("  while FUN_6f1532b0(三出参)≠0 → FUN_6f05a310(事件分派体) switch(edx=记录 kind)。")
W("②事件合成（case 臂，体逐条在档）：")
W("  case7 FUN_6f059e90=按钮按下：DAT_6fbb88f8 |= 1<<btn（btn<3）；节点{掩码,参数1,参数2}→FUN_6f05ae90。")
W("  case8 FUN_6f059f00=按钮抬起：DAT_6fbb88f8 &= ~(1<<btn)；同上投递。")
W("  case9 FUN_6f059f70=移动：FUN_6f0598f0 把 ECX/EDX 浮点坐标钳制到视口")
W("    [DAT_6fbb8904..0x6fbb8910]（边界 ±1.0）后入节点；节点含类型 DAT_6fbb8900/标志")
W("    DAT_6fbb88f4/掩码 DAT_6fbb88f8/FUN_6f059a50()（=DAT_6fbb8900==1?2:0 模式位）。")
W("  case12 FUN_6f05a0e0=滚轮：param→float 增量+坐标；case6 FUN_6f059e10=状态清零")
W("    （FUN_6f05a4a0：DAT_6fbb88f4/88f8 清）；case5=钩子 DAT_6fbb88ec（FUN_6f059890）。")
W("③投递原语 FUN_6f05ae90：ECX=sink；FUN_6f05c230 按节点型预处理（型2=FUN_6f05beb0、")
W("  型8/9=AUEvtKeyDown 键表 FUN_6f05c0c0（sink+0x1c8 键处理链、型8命中升10）、")
W("  型0xb/0xe=FUN_6f05c210 置/清 sink+0x1c4 位）；随后侵入链 splice（sink+0x5c 起、")
W("  步长 0xc）+顺序回调 [entry+8]()，**返回非 0 即停=候选优先序按注册序先到先consume**。")
W("④路由安装：glue 输入面初始化 FUN_6f09a430（FUN_6f1759d0(1.0f 层,0,FUN_6f09be30,")
W("  &DAT_6fbb9e20)+FUN_6f099ba0+FUN_6f09c680 十三连装+FUN_6f09c6e0）；13 安装器")
W("  0x6f0590c0..0x6f059480 同形：FUN_6f058990(键) 取/建 per-键处理器→FUN_6f0566d0(键) 查询→")
W("  缺则 FUN_6f057a90 建→根对象->槽2(键,键) 注册；15 键环 0x40060064..68→0x400500c8..cd→")
W("  0x40040064/65（E-0164/E-0170⑤ 键域对合）。")
W("⑤路由器=CLayerInputObserver（RTTI .?AVCLayerInputObserver@@，vtable 0x6f95a6ac，11 槽；")
W("  表后即 \"CLayer.cpp\" PDB 串；槽3=FUN_6f09b490 零代码 caller、唯一数据引用 0x6f95a6b8")
W("  =本表 slot3——安装式观察者回调；槽7/8=AUKEYINPUTKEYCODE 注册表插/毁（FUN_6f09a760/)")
W("  FUN_6f09a630，串 0x6fb7cd00）；单例全局 DAT_6fbb88e8，输入状态域 +0xc/+0x10/+0x18/+0x1c..")
W("  =DAT_6fbb88f4(标志)/88f8(钮掩码)/8900(型)/8904..8910(视口浮点四至)。")
W("⑥帧族键分发器 FUN_6f09b490（=CLayerInputObserver 槽3；e162a 体本刀全臂定谳）：")
W("  0x40040064：FUN_6f0cf660+FUN_6f099980(=DAT_6fbb9d88)→FUN_6f0996a0；")
W("  0x40040065：FUN_6f099980→**槽4 fire**（vt+0x10）；")
W("  0x400500c8 族（&2 离场门 DAT_6fb662e8）：c8→FUN_6f09bb60、c9→FUN_6f09bcc0、")
W("  ca→FUN_6f09bc10（**事件镜像 0x6fb6630c..338+坐标对 DAT_6fbb9e04/08**）、")
W("  cb→FUN_6f09bc80、cc→FUN_6f09bbd0、cd→FUN_6f09bd40；")
W("  0x4006006x 族（&1 门）：64 主臂=FUN_6f099b70 当前对象→槽50 查询→**槽21**；")
W("  槽49/模态 FUN_6f0576f0+FUN_6f09bd80（接管者槽42）→键码查找 FUN_6f099b30(param+0x10)")
W("  →槽21；0x203 双击→FUN_6f09bdb0；65→键码查找→槽22；66→键码查找→槽23；")
W("  67/68→当前对象→槽20/槽24。")
W("  **查找链（FUN_6f099e00→FUN_6f099b30/FUN_6f099b70）：模态键表（基 DAT_6fbb9dc0/掩码")
W("  DAT_6fbb9dc8、节点步 0xc、node[0]==键码→node[6]）→DAT_6fbb9d7c→DAT_6fbb9d98(焦点)")
W("  →DAT_6fbb9d88→DAT_6fbb9d94。**")
W("⑦鼠标族投递目标（FUN_6f09bb60/bc10/bc80/bbd0/bd40 五臂同构）：**DAT_6fbb9d80→")
W("  DAT_6fbb9d8c(接管者)→DAT_6fbb9d90(活动控件) 三级优先**，命中者收虚拟调用：")
W("  c8 臂守卫 (事件+0x18 & ~事件+0x14)==0（无新按下）且 DAT_6fbb9d90==0∧掩码≠0∧接管者≠0")
W("  时 → **接管者->槽7(1)（激活）**；随后目标->**槽14**（按下）；ca→**槽16**（按住/移动）、")
W("  cb/cd→槽17/槽19、cc→槽18。")
W("⑧控件接收面（零桥槽值+体级）：CControl 槽14/15/16=**0x6f0bec20/0x6f0bedf0/0x6f0bedb0**")
W("  （命中按下/抬起点击/按住跟踪；CButtonFrame/CGlueButtonWar3/CGlueTextButtonWar3/")
W("  CGlueCheckBoxWar3 全部继承不改写）；槽14 门=事件+0x14 钮掩码 & this+0x1e0(接受钮集)")
W("  ∧this+0x1dc==0(未按住)∧this+0x1d4 字节 bit0(使能)→置域A(4)+焦点舞步")
W("  （FUN_6f09cca0：DAT_6fbb9d9c==0 时旧焦点槽44(DAT_6fbb9d98->vt+0xb0)、新焦点槽43")
W("  查询 vt+0xac 通过才落 DAT_6fbb9d98）；槽15=clear 域A(4)→域B bit2→FUN_6f0be470")
W("  (0x40090065 通知)→**点击门=事件+0x14==this+0x1dc(按下钮=抬起钮=捕获语义)**∧域B bit1==0")
W("  →域A(0x10)∧域A(1)→**槽59(vt+0xec 点击音/CMouseEvent)**→FUN_6f0be3a0(钮) ；")
W("  槽16=域B(8)∧域A(8)→FUN_6f0be3e0(**拖跟 0x40090067 事件：坐标+0x24/+0x28+三字段镜像")
W("  0x6fb6645c 组**)。CEditBox/CGlueEditBoxWar3/CSlashChatBox/CBattleNetChatEditBox/")
W("  CChatEditBox 五类覆写 14/15/16=0x6f0afa70/0x6f0afac0/0x6f0afab0（基调用+插字符定位")
W("  +0x1f8/+0x1fc 按下 x 载荷+弹层显隐 FUN_6f0b0260）。CSimpleFrame 槽14=0x6f0b9b50")
W("  （事件+0x24/+0x28 坐标→**本对象槽10**）；槽10=0x6f0ba1a0 rect 自测（this+0x98..+0xa4、")
W("  门 this+0x54）；槽15=0x6f0b9950 **逐钮子链 fan-out**（this+0xb8+btn*4 头数组+")
W("  this+0xe4+btn*0xc 链，逐子 vt+0x30=槽12）。CFrame 槽10=0x6f0a22b0：**this+0x108 命中区")
W("  对象非空门**→事件坐标→FUN_6f0bd460；槽14-24=CFrame 族基表别名 thunk（0x6f09ba20 族，")
W("  尾跳本对象槽4=fire 重派发）。")
W("⑨矩形谓词 FUN_6f0bd460：this+0x54 门→[+0x48,+0x50]×[+0x44,+0x4c] 闭区间包含测试，")
W("  点源=DAT_6fbb9e04/08（ca 臂坐标缓存）；14 调用站=0x6f0a19d0（rect 命中→坐标归一")
W("  (x−+0x130)/(+0x138−+0x130)→FUN_6f18fd70；caller=0x6f0a35b0 Button 槽10 基座+0x6f366950）、")
W("  0x6f0a22b0（CFrame 槽10）、0x6f0a3d20、0x6f0b3240/0x6f0b3c40/0x6f0b3e60（PopupMenu")
W("  命中/取消/列表选）、0x6f291470/0x6f297a70/0x6f2d7aa0（glue 带）、0x6f3683f0/0x6f36d5c0/")
W("  0x6f36d700/0x6f36d870（对局带）、0x6f3c2a90。")
W("⑩fire：FUN_6f0be3a0=**点击通知 fire**——FUN_6f0566d0(0x40090064) 查询→静态事件件")
W("  0x6fb66424 组{_DAT_6fb6642c=0x40090064、_DAT_6fb66434=钮、_DAT_6fb66438=this}→")
W("  **this->槽4(vt+0x10) fire**→观察者桶走查（E-0101③ 屏槽3 case，槽55 注册对载荷）。")
W("  平行件：FUN_6f0be470→0x6fb6643c 组（0x40090065）；FUN_6f0be3e0→0x6fb6645c 组")
W("  （0x40090067 拖跟）。Button 槽3（0x6f0aac60）=**键盘/按下伴生面**：键 0x40060064")
W("  param∈{0x20(Space),0x201(WM_LBUTTONDOWN)} 或 0x40090069→栈组 CMouseEvent")
W("  {vftable,0,0xffffffff,1,0.5f,0.5f}→槽59→FUN_6f0be3a0(1)；CheckBox 槽3（0x6f0ac500）")
W("  同形仅 0x20。")
W("⑪激活（槽7/DAT_6fbb9d90）：DAT_6fbb9d90 写站全集={FUN_6f09cfd0/FUN_6f09d000（槽7 体，")
W("  键盘 RETURN 域=E-0101④）}+FUN_6f098f50（拆除，caller=槽54 FUN_6f0a1870）；鼠标侧触发=")
W("  ①c8 臂「无活动控件+钮按下+接管者在」→接管者->槽7(1)；②FUN_6f2ed9d0 型帧自激活")
W("  （FUN_6f2e72b0(1) 音频+FUN_6f09c6f0(DAT_6fbb9d7c=this)+槽7(1)+0.15s CEventTimer）。")
W("  路由捕获：FUN_6f09c6f0/FUN_6f09c750=DAT_6fbb9d7c/DAT_6fbb9d80 赋值体；调用方=")
W("  PopupMenu 槽3（0x6f0b3c40 激活路）、FUN_6f29eac0/FUN_6f29e8f0/FUN_6f2ec950/")
W("  FUN_6f2ed9d0/FUN_6f28db50（glue 屏带捕获/悬停安装/延迟写族）、FUN_6f2ec430")
W("  （FUN_6f2e0a00+FUN_6f2e4bd0+槽53 显+FUN_6f09c750=接管鼠标目标）。")
W("")
W("## §2 普通菜单按钮首条完整路径（交付件）")
W("")
W("MainMenu 按钮 B（CButtonFrame 系，槽14/15/16 继承基座；观察者=屏经槽55 注册对）：")
W("1. 用户左键按下：wndproc 0x201→掩码门→环记录；主循环第二泵弹出→FUN_6f05a310 case7")
W("   →DAT_6fbb88f8|=1→节点投递 FUN_6f05ae90→sink 链 consume-stop。")
W("2. sink 键处理器（0x400500c8 族安装件）→CLayerInputObserver 单例 fire→槽3=")
W("   FUN_6f09b490 c8 臂 FUN_6f09bb60：无新钮门过→目标三级链 DAT_6fbb9d80→8c→90")
W("   （无捕获/接管时=DAT_6fbb9d90 活动控件，其由 hover/键盘域设置）→B->槽14。")
W("   【游走空洞见未决①：目标解析中的逐子 slot10 矩形游走体未在本刀定位）")
W("3. B->槽14=0x6f0bec20：使能门(+0x1d4 bit0)+接受钮门(+0x1e0)&掩码+未按住(+0x1dc==0)")
W("   →置域A(4) 按下位+焦点舞步（DAT_6fbb9d98 焦点持有者迁移 FUN_6f09cca0）。")
W("4. 移动/拖出：ca 臂→B->槽16=0x6f0bedb0：域B(8)∧域A(8)→FUN_6f0be3e0 拖跟事件")
W("   0x40090067（坐标镜像）→fire；拖出范围行为由屏级消费（未逐句=未决②）。")
W("5. 左键抬起：case8→掩码清→c8/cd 臂→B->槽15=0x6f0bedf0：clear 按下位→点击门")
W("   （+0x14 钮==+0x1dc 按下钮=捕获校验+域B 门）→域A(0x10)∧(1)→槽59 点击音")
W("   →FUN_6f0be3a0(钮)→**this->槽4 fire 0x40090064/钮**→屏槽3 case（槽55 注册的事件号）")
W("   →屏 case 动作（切屏/音频/偏好——E-0114/E-0121 case 表已产品化）。")
W("6. 键盘平行面：Space(0x20)/Enter 经 0x40060064 族→当前对象/键码查找→槽21/槽7 激活链")
W("   （E-0094④/E-0167⑥ 已证）；Button 槽3 伴生 0x201 音效面。")
W("")
W("## §3 验收输入/预期（供后续实现窗）")
W("")
W("输入形（事件节点，字段序按 case7/8/9 臂）：{钮索引/掩码、坐标 x/y(float，视口钳制±1.0)、")
W("标志、型}；目标解析：DAT_6fbb9d80(捕获)→DAT_6fbb9d8c(接管)→DAT_6fbb9d90(活动) 三级。")
W("预期序（按钮）：按下=域A(4)+焦点迁移；抬起同钮=点击（域A(4)清→槽59→fire 0x40090064）；")
W("抬起异钮/域B 门=无点击；移动按住=0x40090067 拖跟；无活动控件+钮按下+接管者在=接管者激活。")
W("坐标谓词：FUN_6f0bd460 闭区间 [l,r]×[t,b]（this+0x48/+0x50/+0x44/+0x4c），门 this+0x54；")
W("CFrame 槽10 前置门 this+0x108；CSimpleFrame rect=+0x98..+0xa4、门 +0x54。")
W("")
W("## §4 未决项（不造替代实现）")
W("")
W("① **逐子命中游走体**：谁递归遍历子链调 slot10/slot34（MouseEnter/Leave 维护、hover→")
W("  DAT_6fbb9d90/DAT_6fbb9d7c 设置的通用游走）未定位——候选=屏级槽16/34 覆写带")
W("  （0x6f2970e0..0x6f297440 MouseEnter/Leave 调用站=Options 带覆写、FUN_6f2ec950 悬停安装、")
W("  FUN_6f29eac0/FUN_6f2ec430 捕获带）或 sink 链内处理器；键盘域对照=FUN_6f149710 逐子")
W("  槽19（E-0094⑤，已证非鼠标路径）。本刀证到：坐标→ca 臂缓存 DAT_6fbb9e04/08→逐帧")
W("  FUN_6f0bd460/slot10 自测调用站 14 处（分带在档），但通用树游走循环体未取得。")
W("② 拖出/取消逐句：slot15 域B(8) 分支=FUN_6f0be3e0（拖跟）已证，取消（cancel）路径")
W("  未逐句；SetCapture/ReleaseCapture 与 DAT_6fbb9d80 捕获释放（FUN_6f09ddf0 清除）联动")
W("  的运行期时序归运行期面。")
W("③ DAT_6fbb9d8c（接管者）鼠标侧设置点全集未枚举（E-0059 广播③语义在档）。")
W("④ CLayerInputObserver 表后 15 槽表（0x6f95a6e4，无邻接 COL，xrefs 空）归属未定。")
W("⑤ CMouseEvent::vftable（0x6fb66424 组）类名与虚槽未单独取证（静态事件件组三件在档）。")
W("⑥ 0x40060064 立即数 46 站中 0x6f1e0eca/0x6f1e0f8e/0x6f34a4fa/0x6f3578xx/0x6f39f-0x6f3a0")
W("  带对局内逐站归属未展开（对局 UI 归后续窗）。")
W("")
W("## §5 断言清单")
W("")
for c, n in checks:
    W(f"[{'ok' if c else 'FAIL'}] {n}")
W("")
failed = [n for c, n in checks if not c]
if failed:
    sys.stderr.write("FAILED:\n" + "\n".join(failed) + "\n")
OUT.write_text("\n".join(L) + "\n", encoding="utf-8", newline="\n")
print(f"{sum(1 for c, _ in checks if c)}/{len(checks)} -> {OUT}")
sys.exit(1 if failed else 0)
