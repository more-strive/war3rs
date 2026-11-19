# probe_e0295_renderwalk.py v1 — E-0295 渲染走查帧数据/Logo 支选择/背景透视勘正（w31 取证窗）
# 任务：对 14 份 e0295 raw（a..n）+语料 Logo.mdx 直读做机械断言：
#   ① 帧数据 DAT_6fbb9dcc 结构定谳（FUN_6f099210 槽11 实参序/FUN_6f09be30 写方/双矩形草稿换入语义）；
#   ② DAT_6f964260 层缺省宿主矩形={0,0,1,1}；
#   ③ 槽46/47 体（布局求解+钳制支/重定基支）与 CLayoutFrame ctor 尺寸缺省（因子 0/scale 1.0）+槽6/7 getter 纯乘；
#   ④ FUN_6f0a2300 恒返 1（+0x108 命中区对象门）+rect 存储域；
#   ⑤ FUN_6f190000 帧矩形正交（中心化/交叉轴/z±500 字面量）；
#   ⑥ FUN_6f190210 相机支透视装配 + FUN_6f0d31d0 透视构造器公式（D3D z 域）；
#   ⑦ FUN_6f76f9b0 背景相机支=FUN_6f190160(0) 先行 ⇒ 背景投影=透视（任务队列「切正交」前提勘正）；
#   ⑧ 投影/基A 取值体（0xfc/0x13c 域——E-0268 对合、E-0293② 标签勘正）；
#   ⑨ CSpriteFrame vtable 0x6f95a8a4 关键槽值；
#   ⑩ 内容安装链（FUN_6f0a38c0/3a10/185810/2570/186d30/12f960/7782c0）+0x140 装载门；
#   ⑪ 菜单模型带 0x3c 条目布局与 1.5× 缩放字面量；
#   ⑫ 语料 WarCraftIIILogo.mdx：零 CAMS+VRTX 域。
# 用法: python -X utf8 -I probe_e0295_renderwalk.py <输出摘要.txt>
import glob
import re
import hashlib
import json
import os
import struct
import sys

# 摘要重定向前置（脚本顶层直跑）
_OUT = sys.argv[1] if len(sys.argv) > 1 else None
if _OUT:
    sys.stdout = open(_OUT, "w", encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
RAW_DIR = os.path.join(HERE, "..", "raw")
ROOT = os.path.join(HERE, "..", "..", "testdata", "WarcraftIIIFrozenThrone")

SUBJECT = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

checks = [0]
def ok(name, cond, detail=""):
    checks[0] += 1
    if not cond:
        print(f"FAIL {name} {detail}")
        raise SystemExit(1)
    print(f"PASS {name} {detail}")

def load(tag):
    fs = sorted(glob.glob(os.path.join(RAW_DIR, f"out-*-e0295{tag}-*.json")))
    assert fs, f"missing raw e0295{tag}"
    return json.load(open(fs[-1], encoding="utf-8"))

def norm(res):
    j = json.loads(res["result"]["content"][0]["text"])
    nr = j["normalized_result"]
    if isinstance(nr, str):
        nr = json.loads(nr)
    ok("subject", j["subject"]["digest"]["sha256"] == SUBJECT, tag_note)
    return nr

def pseudo(nr, va):
    items = []
    def walk(o):
        if isinstance(o, dict):
            if "pseudocode" in o and isinstance(o.get("pseudocode"), str):
                items.append(o)
            for v in o.values():
                walk(v)
        elif isinstance(o, list):
            for v in o:
                walk(v)
    walk(nr)
    for it in items:
        if it.get("address") == va:
            return it["pseudocode"]
    return None

# ── ① 帧数据结构（e216a 复读 + e0295g） ─────────────────────────────
tag_note = "e216a(在库复读)"
d = json.load(open(os.path.join(RAW_DIR, "out-20261112125822-e216a-anchors-8xm0.json"), encoding="utf-8"))
def lib_pc(f, want):
    """在库 raw 复读：返回含 want（函数名或地址）的伪码串（str 形 normalized_result
    或 batch 形 list 内的 pseudocode 字段）。"""
    dd = json.load(open(os.path.join(RAW_DIR, f), encoding="utf-8"))
    for r in dd["results"]:
        res = r.get("result") or {}
        cs = res.get("content") or []
        if not cs:
            continue
        try:
            j = json.loads(cs[0]["text"])
        except Exception:
            continue
        nr = j.get("normalized_result")
        if isinstance(nr, str):
            # 定义性签名匹配（防被调者提及抢先命中：定义处必被类型关键字直接前导）
            if re.search(r"(void|undefined4|int|uint|float10)\s+" + re.escape(want) + r"\(", nr):
                return nr
            continue
        # batch 形：list/嵌套 dict 中带 address/pseudocode 条目
        found = []
        def walk(o):
            if isinstance(o, dict):
                if isinstance(o.get("pseudocode"), str):
                    found.append(o)
                for v in o.values():
                    walk(v)
            elif isinstance(o, list):
                for v in o:
                    walk(v)
        walk(nr if nr is not None else j)
        addr_want = want.lower().replace("fun_", "")
        for it in found:
            if addr_want in str(it.get("address", "")).lower():
                return it["pseudocode"]
    return None

pc9210 = lib_pc("out-20261112125822-e216a-anchors-8xm0.json", "FUN_6f099210")
ok("① slot11-call", pc9210 is not None and "(**(code **)(*in_ECX + 0x2c))(*param_1,param_1[1],param_1 + 6)" in pc9210,
   "槽11=(帧数据[0],帧数据[1],帧数据+0x18)")
ok("① rectB-swap", pc9210 is not None and "param_1[6] = local_48" in pc9210, "slot47 rect B 换入帧数据[6..9]")
ok("① time-dec", pc9210 is not None and "param_1[1] = (float)param_1[1] - DAT_6fbb9e18" in pc9210, "时间步减")
ok("① child-walk", pc9210 is not None and "+ 0x24))(param_1)" in pc9210, "子链同帧数据递归槽9")
pcb = lib_pc("out-20261112125822-e216a-anchors-8xm0.json", "FUN_6f09be30")
ok("① be30-writes", pcb is not None and "_DAT_6fbb9dcc = param_2" in pcb and "_DAT_6fbb9dd0 = DAT_6fbb9e14" in pcb,
   "[0]=alpha 源,[+4]=时间源")
ok("① be30-clear", pcb is not None and "_DAT_6fbb9df4 = 0" in pcb and "_DAT_6fbb9df8 = 0" in pcb, "+0x28/+0x2c 清零")
ok("① be30-root", pcb is not None and "*DAT_6fbb9d88 + 0x24))(&DAT_6fbb9dcc" in pcb, "渲染根槽9 触发边")

# ── ② DAT_6f964260（e0295a read_bytes） ─────────────────────────────
tag_note = "e0295a"
nr = norm(load("a")["results"][2])
hx = nr["bytes_hex"] if isinstance(nr, dict) else None
ok("② 6f964260", hx is not None and hx.startswith("00000000000000000000803f0000803f"),
   "层缺省宿主矩形={0,0,1.0,1.0}")
vals = struct.unpack("<4f", bytes.fromhex(hx[:32]))
ok("② 6f964260-f", list(vals) == [0.0, 0.0, 1.0, 1.0], str(list(vals)))

# ── ③ 槽46/47+布局缺省+getter（e0295a/e/i） ─────────────────────────
nr = norm(load("a")["results"][1])
p46 = pseudo(nr, "0x6f0a20f0")
ok("③ slot46-solve", p46 is not None and "(in_ECX + 0xb4) + 0x10))(param_1)" in p46, "布局子对象 vt+0x10 求解")
ok("③ slot46-clamp", p46 is not None and "param_2 + 0x24" in p46 and "param_1[2] + fVar1" in p46,
   "&8 支按帧数据矩形钳制+偏移")
p47 = pseudo(nr, "0x6f0a1f80")
ok("③ slot47-rebase", p47 is not None and "*param_1 = *param_1 + -fVar1" in p47, "&8 支重定基(0,0,w,h)")

nr = norm(load("e")["results"][2])
pctor = pseudo(nr, "0x6f0bc420")
ok("③ ctor-factors0", pctor is not None and "in_ECX[0x16] = 0" in pctor and "in_ECX[0x17] = 0" in pctor,
   "+0x58/+0x5c 因子=0")
ok("③ ctor-scale1", pctor is not None and "in_ECX[0x18] = 0x3f800000" in pctor, "+0x60 scale=1.0")

nr = norm(load("i")["results"][1])
g6 = pseudo(nr, "0x6f0bce40")
g7 = pseudo(nr, "0x6f0bcdf0")
ok("③ getter-w", g6 is not None and "+ 0x60) * (float10)*(float *)(in_ECX + 0x58)" in g6, "w=scale×+0x58")
ok("③ getter-h", g7 is not None and "+ 0x60) * (float10)*(float *)(in_ECX + 0x5c)" in g7, "h=scale×+0x5c")

# ── ④ FUN_6f0a2300（e216d 在库复读） ────────────────────────────────
p2300 = lib_pc("out-20261112130352-e216d-family-tail-ffuh.json", "FUN_6f0a2300")
ok("④ 2300-gate", p2300 is not None and "in_ECX + 0x108) == 0" in p2300, "+0x108 命中区对象门→返 0")
ok("④ 2300-store", p2300 is not None and "in_ECX + 0x130) = uVar1" in p2300 and "in_ECX + 300) = *param_3" in p2300,
   "rect→+0x12c..0x138/+0x13c=param_2")
ok("④ 2300-ret1", p2300 is not None and "return 1" in p2300, "过门恒返 1（rect 退化不拦截）")

# ── ⑤ FUN_6f190000（e0293b 在库复读） ─────────────────────────────
p190 = lib_pc("out-20261119041726-e0293b-record-render-wwci.json", "FUN_6f190000")
ok("⑤ ortho-center", p190 is not None and "(in_ECX[2] + *in_ECX) * 0.5" in p190, "cx/cy=rect 中心")
ok("⑤ ortho-args", p190 is not None and "FUN_6f0d30f0(fVar2,fVar7,fVar4 + fVar1,fVar5,0xc3fa0000,0x43fa0000)" in p190,
   "(y0−cy,y1−cy,x0−cx,x1−cx,−500,+500)")
ok("⑤ view-trans", p190 is not None and "*in_EDX - fVar6" in p190 and "in_EDX[1] - fVar3" in p190,
   "视图平移=(锚[0]−cy,锚[1]−cx) 交叉轴")

# ── ⑥ FUN_6f190210+FUN_6f0d31d0（e0295d/m） ────────────────────────
nr = norm(load("d")["results"][1])
p210 = pseudo(nr, "0x6f190210")
ok("⑥ 210-aspect", p210 is not None and "(param_1[3] - param_1[1]) / (param_1[2] - *param_1)" in p210,
   "aspect=帧 rect 高/宽")
ok("⑥ 210-proj", p210 is not None and "FUN_6f0d31d0(*(undefined4 *)(in_ECX + 0x114)" in p210
   and "*(undefined4 *)(in_ECX + 0xcc),*(undefined4 *)(in_ECX + 0xac))" in p210, "(+0x114,aspect,+0xcc,+0xac)")
ok("⑥ 210-slot19", p210 is not None and "FUN_6f0e3940()" in p210 and "FUN_6f0e3970()" in p210, "槽19/20 装载")
p2780 = pseudo(nr, "0x6f0a2780")
ok("⑥ 2780-branch", p2780 is not None and "in_ECX + 0x140) != 0" in p2780 and "FUN_6f190000" in p2780,
   "+0x140≠0→相机支；否则 +0x108→帧矩形正交支")

nr = norm(load("m")["results"][1])
p31 = pseudo(nr, "0x6f0d31d0")
ok("⑥ 31d0-persp", p31 is not None and "in_ECX[0xb] = 1.0" in p31 and "(param_3 + param_4) / (param_4 - param_3)" in p31
   and "param_4 * -2.0 * param_3" in p31, "透视构造器 D3D z 域(m11=1)")
ok("⑥ 31d0-fov", p31 is not None and "param_2 * param_2 + 1.0" in p31 and "0.5)" in p31,
   "fov 修正式 1/√(aspect²+1)×p1×0.5→tan")
ok("⑥ 31d0-m0", p31 is not None and "*in_ECX = param_3 / ((float)dVar1 * param_3 * param_2)" in p31,
   "m[0]=1/(tan·p2)  m[5]=1/tan")

# ── ⑦ FUN_6f76f9b0（e0274c 在库复读） ─────────────────────────────
p9b0 = lib_pc("out-20261118102728-e0274c-menu-entry-r885.json", "FUN_6f76f9b0")
ok("⑦ bg-camera-path", p9b0 is not None and "FUN_6f18ea90(&local_10)" in p9b0 and "FUN_6f190160(0)" in p9b0,
   "背景相机支=相机装配先行→带渲染")
ok("⑦ bg-no-ortho", p9b0 is not None and "FUN_6f190000" not in p9b0, "背景不走帧矩形正交——「切正交」前提勘正")

# ── ⑧ 取值体（e0295a） ─────────────────────────────────────────────
nr = norm(load("a")["results"][1])
gfc = pseudo(nr, "0x6f0e70a0")
g13c = pseudo(nr, "0x6f0e7340")
ok("⑧ getter-proj", gfc is not None and "in_ECX + 0xfc" in gfc and "param_1[0xf]" in gfc, "投影=ctx+0xfc 16f")
ok("⑧ getter-basis", g13c is not None and "in_ECX + 0x13c" in g13c and "param_1[0xb]" in g13c, "基A=ctx+0x13c 12f")

# ── ⑨ CSpriteFrame vtable（e0295e read_bytes） ─────────────────────
nr = norm(load("e")["results"][1])
hx = nr["bytes_hex"]
b = bytes.fromhex(hx)
slots = {i: struct.unpack("<I", b[i*4:i*4+4])[0] for i in range(len(b) // 4)}
ok("⑨ vt-slot11", slots[11] == 0x6F0A3680, hex(slots[11]))
ok("⑨ vt-slot46", slots[46] == 0x6F0A20F0, "基体无覆写")
ok("⑨ vt-slot47", slots[47] == 0x6F0A1F80, "")
ok("⑨ vt-slot57", slots[57] == 0x6F0A3750, "")
ok("⑨ vt-slot58", slots[58] == 0x6F0A38C0, "")

# ── ⑩ 内容安装链（e0295b/c/f + e134c 在库） ────────────────────────
nr = norm(load("b")["results"][1])
p38c0 = None
pc = pseudo(nr, "0x6f0a0b80")
ok("⑩ sprite-ctor", pc is not None and "FUN_6f097050" in pc and "FUN_6f0bc420" in pc, "CFrame ctor+布局 ctor")
nr = norm(load("c")["results"][1])
p185 = pseudo(nr, "0x6f185810")
ok("⑩ 185810-gate", p185 is not None and "in_ECX + 0x20) != 0" in p185 and "FUN_6f133600" in p185,
   "obj+0x20≠0∧版本门")
p2570 = pseudo(nr, "0x6f0a2570")
ok("⑩ 2570-setter", p2570 is not None and "in_ECX + 0x140) = uVar1" in p2570, "+0x140=相机/变换对象 setter")
p133 = pseudo(norm(load("d")["results"][1]), "0x6f133600")
ok("⑩ ver-flag", p133 is not None and "+ 0x94) & 0x10" in p133 and "+ 0x100" in p133, "+0x94&0x10→+0x100")
nr = norm(load("f")["results"][1])
p3750 = pseudo(nr, "0x6f0a3750")
ok("⑩ slot57-body", p3750 is not None and "FUN_6f0bd630(0)" in p3750, "槽57=纯失效环插入")
p3430 = pseudo(norm(load("j")["results"][1]), "0x6f0a3430")
ok("⑩ slot52-body", p3430 is not None and "FUN_6f185450" in p3430 and "FUN_6f09a320" in p3430,
   "show=记录枚举+基类 show")
p3a10 = lib_pc("out-20261111122000-e134c-sprite-install-kuyd.json", "FUN_6f0a3a10")
ok("⑩ 3a10-140path", p3a10 is not None and "param_2 != -1" in p3a10 and "FUN_6f185810" in p3a10,
   "param_2≠−1 门→+0x140 装载")
ok("⑩ 3a10-band", p3a10 is not None and "FUN_6f186d30" in p3a10, "param_3≠0→带注册支")
p38c0 = lib_pc("out-20261111122000-e134c-sprite-install-kuyd.json", "FUN_6f0a38c0")
ok("⑩ 38c0-passthru", p38c0 is not None and "FUN_6f0a3a10(uVar1,param_2,param_3)" in p38c0, "param_2/3 直通")

# ── ⑪ 带条目（e0274e 在库复读） ───────────────────────────────────
pband = lib_pc("out-20261118102953-e0274e-statehop-8x3e.json", "FUN_6f7637e0")
ok("⑪ band-loop", pband is not None and "iVar2 + 0x3c" in pband and "(iVar2 + 0x30) == 0" in pband,
   "0x3c 步条目+presence 门")
ok("⑪ band-scale15", pband is not None and "0x3fc00000" in pband and "(iVar2 + 0x34) & 2" in pband,
   "+0x34 bit1→1.5f")
ok("⑪ band-first", pband is not None and "iVar2 + 4;" in pband and "FUN_6f139860()" in pband,
   "首记录 FUN_6f139860 先渲染")

# ── ⑫ 语料 Logo.mdx ────────────────────────────────────────────────
sys.path.insert(0, HERE)
from probe_e0042_uidref import Mpq

m = Mpq(os.path.join(ROOT, "war3.mpq"))
data = m.read(r"UI\Glues\MainMenu\WarCraftIIILogo\WarCraftIIILogo.mdx")
ok("⑫ mdlx", data[:4] == b"MDLX", f"{len(data)}B")
off, chunks = 4, []
while off + 8 <= len(data):
    tag = data[off:off+4].decode("latin1")
    size = struct.unpack("<I", data[off+4:off+8])[0]
    chunks.append(tag)
    if tag == "GEOS":
        o = off + 8 + 4  # geoset inclusive size 前缀
        end = off + 8 + size
        while o + 8 <= end:
            t2 = data[o:o+4].decode("latin1")
            if t2 == "VRTX":
                # count 型子块：tag(4)+count(4)+n×12B 顶点
                n = struct.unpack("<I", data[o+4:o+8])[0]
                pts = [struct.unpack("<3f", data[o+8+i*12:o+8+i*12+12]) for i in range(n)]
                xs = [p[0] for p in pts]; ys = [p[1] for p in pts]; zs = [p[2] for p in pts]
                ok("⑫ vrtx", n == 4 and all(abs(z) < 1e-9 for z in zs),
                   f"x[{min(xs):+.4f},{max(xs):+.4f}] y[{min(ys):+.4f},{max(ys):+.4f}] z=0")
                break
            s2 = struct.unpack("<I", data[o+4:o+8])[0]
            o += 8 + s2
    off += 8 + size
ok("⑫ no-cams", "CAMS" not in chunks, "零相机块⇒+0x140=0⇒帧矩形正交支")
ok("⑫ chunkset", chunks == ["VERS", "MODL", "SEQS", "MTLS", "TEXS", "GEOS", "BONE", "PIVT"], str(chunks))

print(f"\nTOTAL {checks[0]}/{checks[0]} PASS")

if _OUT:
    sys.stdout.close()
    sys.stdout = sys.__stdout__
    with open(_OUT, "rb") as fh:
        print("summary-sha256", hashlib.sha256(fh.read()).hexdigest())
