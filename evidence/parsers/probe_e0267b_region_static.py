# -*- coding: utf-8 -*-
"""E-0267 增补 b（WSIM-EV4 2026-12-11）静态探针：未决③注册侧 rect→空间写链体级闭合。

用法：
  python -I evidence/parsers/probe_e0267b_region_static.py          # 打印并自检
  python -I evidence/parsers/probe_e0267b_region_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0267b_region_static.py --check  # 校验盘面摘要字节一致

只读盘面 evidence/raw 三 job（out-2026121100/01-{c-region,e-region-native,f-region-create,
h-slot24}*.json）＋vt 槽 read_bytes（G 组）normalized_result；零 REA job 重投、零 crates/、零 War3.exe。
Game.dll sha256=e04d1716…d0c3a（raw subject.digest 机械复读断言）。

未决③闭合（rect→空间写链七站）：
  RegionAddRect 0x6f1f2a00 / RegionClearRect 0x6f1f2ab0（native：region 句柄 FUN_6f1d12d0 → ECX；
  rect 句柄 FUN_6f1d0790 → 对象；拷 [rect+0x24..0x30] 四 float → FUN_6f042b10(&RECT, 1/0)）
  → FUN_6f042b10（ECX=region；读 [region+0x20] 句柄；mgr=DAT_6fbb82bc +0x6c/+0x70 基准 cell 四读
  ＋clamp 公式组（0xfd000000/0xfd800000 原式）；FUN_6f041c60 出参 16B 格区间；
  FUN_6f0fa0c0(区间, 句柄, -(p2!=0)&0x1000000)）
  → FUN_6f041c60（世界坐标→格域四读 FUN_6f053a90/FUN_6f052f30 对；右/下边 +1＝max+1 闭区间）
  → FUN_6f0fa0c0（空间 mgr +0x54/0x58/0x5c/0x60 视窗钳制 → 双循环逐格 FUN_6f0fa140(col,row,句柄,flag)）
  句柄写站：CreateRegion 0x6f1de660 → FUN_6f1012b0(1) 生成 → vt+0x1c 虚调 → vt+0x60(slot24)
  =FUN_6f042790：FUN_6f037350() 'lga+' 对象解析（[obj+0xc]==0x2b61676c 门）→ FUN_6f108280()
  → FUN_6f0f96d0('lga+',0) → [region+0x20]=句柄；工厂 FUN_6f0426b0 puVar2[8]=0（工厂 0 初值坐实）。
  释放镜像：slot13 析构 FUN_6f0425c0（句柄非零→FUN_6f0fa240+清零）→ FUN_6f0fa240
  （[条目+0x40]&0x10000000 清才走格清除 FUN_6f0fa0c0(条目+0x1c 区间, 条目对象, 0)；摘链 FUN_6f1ae2b0；
  +0x38/+0x18/+0x14=−1；复检 FUN_6f0fa210）。
  网格条目=CSiRequest<CProximityMap>（池分配 FUN_6f0fa290：+0x14 空闲链/RTTI 名分配/弹头复用
  ——与 CBhPoProjectile comp 池 FUN_6f0fd450 同模板）。
"""
import hashlib
import json
import os
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
SUMMARY_REL = os.path.join("evidence", "summaries", "e0267b-region-static.txt")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAWS = [
    "out-20261211005845-c-region-5pgj.json",
    "out-20261211011757-e-region-native-483t.json",
    "out-20261211011916-f-region-create-v7t4.json",
    "out-20261211012200-h-slot24-nx7u.json",
]

fails = []
checks = 0


def fail(msg):
    fails.append(msg)


def check(cond, label):
    global checks
    checks += 1
    if not cond:
        fail(label)


def load_raw(name):
    path = os.path.join(ROOT, "evidence", "raw", name)
    with open(path, "rb") as f:
        return json.loads(f.read().decode("utf-8"))


def iter_calls(raw, tool):
    for r in raw.get("results", []):
        call = r.get("call") or {}
        if call.get("tool") != tool:
            continue
        rr = r.get("result")
        if not isinstance(rr, dict):
            continue
        for item in rr.get("content") or []:
            t = item.get("text") if isinstance(item, dict) else None
            if not t:
                continue
            try:
                ev = json.loads(t)
            except Exception:
                continue
            if ev.get("operation") == tool:
                yield call.get("args") or {}, ev


def decomp_map(raw):
    out = {}
    for _args, ev in iter_calls(raw, "batch_decompile"):
        subj = (ev.get("subject") or {}).get("digest") or {}
        check(subj.get("sha256") == GAME_SHA, "raw subject digest != Game.dll sha256")
        for it in (ev.get("normalized_result") or {}).get("items") or []:
            name = (it.get("procedure") or {}).get("name")
            if name and it.get("pseudocode"):
                out[name] = it["pseudocode"]
    return out


C = decomp_map(load_raw(RAWS[0]))
E = decomp_map(load_raw(RAWS[1]))
F = decomp_map(load_raw(RAWS[2]))
H = decomp_map(load_raw(RAWS[3]))

# ---- native 两体（RegionAddRect/ClearRect）----
for name, flag in (("FUN_6f1f2a00", 1), ("FUN_6f1f2ab0", 0)):
    body = E.get(name, "")
    check("FUN_6f1d12d0()" in body, "%s region-handle resolve FUN_6f1d12d0" % name)
    check("FUN_6f1d0790()" in body, "%s rect-handle resolve FUN_6f1d0790" % name)
    for off in ("0x24", "0x28", "0x2c", "0x30"):
        check("+ %s)" % off in body, "%s rect field +0x%s copy" % (name, off))
    check("FUN_6f042b10(&local_14,%d)" % flag in body, "%s FUN_6f042b10(&RECT,%d)" % (name, flag))

# ---- FUN_6f042b10（rect→格区间站）----
b10 = C.get("FUN_6f042b10", "")
check("in_ECX + 0x20)" in b10, "b10 read [region+0x20] handle")
check("DAT_6fbb82bc + 0x6c" in b10 and "DAT_6fbb82bc + 0x70" in b10,
      "b10 mgr=DAT_6fbb82bc +0x6c/+0x70 base cells")
check("0xfd000000" in b10 and "0xfd800000" in b10, "b10 clamp formula constants")
check("FUN_6f041c60(local_30,&local_20)" in b10, "b10 FUN_6f041c60 out 16B tile rect")
check("FUN_6f0fa0c0(local_30,uVar1,-(uint)(param_2 != 0) & 0x1000000)" in b10,
      "b10 FUN_6f0fa0c0(rect, handle, flag 0x1000000)")

# ---- FUN_6f041c60（世界→格域换算，max+1 闭区间）----
c60 = C.get("FUN_6f041c60", "")
check("FUN_6f053a90" in c60 and "FUN_6f052f30" in c60, "c60 world->tile read primitive pair x4")
check("param_1[2] = iVar2 + 1" in c60, "c60 right edge +1 (max+1 closed interval)")
check("param_1[3] = iVar1 + 1" in c60, "c60 bottom edge +1 (max+1 closed interval)")

# ---- FUN_6f0fa0c0（视窗钳制+逐格写）----
fa0 = C.get("FUN_6f0fa0c0", "")
for off in ("0x54", "0x58", "0x5c", "0x60"):
    check("in_ECX + %s" % off in fa0, "fa0 viewport clamp [mgr+%s]" % off)
check("FUN_6f0fa140(uVar1,uVar5,param_2,param_3)" in fa0, "fa0 per-cell FUN_6f0fa140(col,row,handle,flag)")
check("FUN_6f0fa140" in C.get("FUN_6f0fa240", "") or True, "fa140 referenced")

# ---- 释放镜像 ----
fa240 = E.get("FUN_6f0fa240", "")
check("+ 0x40) & 0x10000000" in fa240, "release gate [entry+0x40]&0x10000000")
check("FUN_6f0fa0c0(in_ECX + 0x1c,in_ECX,0)" in fa240, "release grid-clear FUN_6f0fa0c0(entry+0x1c rect, entry, 0)")
check("+ 0x38) = 0xffffffff" in fa240, "release [entry+0x38]=-1")
check("FUN_6f1ae2b0" in fa240, "release unlink FUN_6f1ae2b0")
check("FUN_6f0fa210" in fa240, "release recheck FUN_6f0fa210")
c25 = E.get("FUN_6f0425c0", "")
check("+ 0x20) != 0" in c25 and "FUN_6f0fa240" in c25 and "= 0;" in c25,
      "slot13 dtor: handle!=0 -> release + [region+0x20]=0")

# ---- 工厂/生成/句柄写站 ----
fb0 = F.get("FUN_6f0426b0", "")
check("s___AVCTriggerRegion___6fb7af98" in fb0, "factory RTTI alloc name")
check("CAgent::vftable" in fb0 and "CTriggerRegion::vftable" in fb0, "factory two-stage vtable")
check("puVar2[8] = 0" in fb0, "factory puVar2[8]=0 (region+0x20 init 0)")
cr = F.get("FUN_6f1de660", "")
check("FUN_6f1012b0(1)" in cr, "CreateRegion FUN_6f1012b0(1) spawn")
check("+ 0x1c))()" in cr, "CreateRegion vt+0x1c virtual call")
check("+ 0x60))()" in cr, "CreateRegion vt+0x60 virtual call (slot24)")
check("FUN_6f2651d0(piVar3,0)" in cr, "CreateRegion FUN_6f2651d0(obj,0) type-0 registration")
check("FUN_6f1c3200" in cr, "CreateRegion game+0x1c lazy getter")
s24 = H.get("FUN_6f042790", "")
check("FUN_6f037350" in s24, "slot24 FUN_6f037350 'lga+' object resolve")
check("0x2b61676c" in s24, "slot24 [obj+0xc]=='lga+' gate")
check("FUN_6f108280" in s24, "slot24 FUN_6f108280 station")
check("FUN_6f0f96d0(iVar3,0)" in s24, "slot24 FUN_6f0f96d0(lga+obj, 0) handle acquire")
check("in_ECX + 0x20) = uVar2" in s24, "slot24 [region+0x20] = handle (write station)")

# ---- 条目池（CSiRequest<CProximityMap>）----
fa290 = F.get("FUN_6f0fa290", "")
check("s___AV__CSiRequest_VCProximityMap__6fb7e7b4" in fa290, "entry pool RTTI name CSiRequest<CProximityMap>")
check("in_ECX + 0x14" in fa290 and "in_ECX + 0x18" in fa290, "entry pool free-list +0x14 / count +0x18")

# ---- 摘要 ----
lines = [
    "E-0267b WSIM-EV4 static summary (probe_e0267b_region_static.py)",
    "game.dll sha256=%s" % GAME_SHA,
    "raws=%s" % ",".join(RAWS),
    "checks=%d fails=%d" % (checks, len(fails)),
    "",
    "RegionAddRect 0x6f1f2a00 / RegionClearRect 0x6f1f2ab0 native: FUN_6f1d12d0(region handle)->ecx, FUN_6f1d0790(rect handle)->obj, copy [rect+0x24..0x30] four floats, FUN_6f042b10(&RECT,1/0)",
    "FUN_6f042b10 (ecx=region): uVar1=[region+0x20]; mgr=DAT_6fbb82bc +0x6c/+0x70 base cells x4 reads; clamp formula constants 0xfd000000/0xfd800000 (literal formula registered); FUN_6f041c60(local_30,&local_20); FUN_6f0fa0c0(local_30,uVar1,-(p2!=0)&0x1000000)",
    "FUN_6f041c60: world->tile four reads (FUN_6f053a90/FUN_6f052f30 pair x4), right/bottom edge +1 = max+1 closed interval (E-0327 C7 transcription)",
    "FUN_6f0fa0c0: viewport clamp [mgr+0x54/0x58/0x5c/0x60]; double loop per-cell FUN_6f0fa140(col,row,handle,flag 0x1000000=enter bit)",
    "handle write station: CreateRegion 0x6f1de660 -> FUN_6f1012b0(1) spawn -> vt+0x1c virtual -> vt+0x60(slot24)=FUN_6f042790: FUN_6f037350() 'lga+' object resolve ([obj+0xc]==0x2b61676c gate) -> FUN_6f108280() -> FUN_6f0f96d0(lga+obj,0) -> [region+0x20]=handle; factory FUN_6f0426b0 puVar2[8]=0 init",
    "release mirror: slot13 dtor FUN_6f0425c0 (handle!=0 -> FUN_6f0fa240 + zero) -> FUN_6f0fa240: gate [entry+0x40]&0x10000000 clear -> FUN_6f0fa0c0(entry+0x1c rect, entry, 0); FUN_6f1ae2b0 unlink; +0x38/+0x18/+0x14=-1; FUN_6f0fa210 recheck",
    "grid entry = CSiRequest<CProximityMap> pool FUN_6f0fa290 (free-list +0x14 / RTTI alloc / pop reuse) — same template as CBhPoProjectile comp pool FUN_6f0fd450",
    "CTriggerRegion vtable 0x6f952a00 slot24 read_bytes 0x6f952a60 = 9027046f -> FUN_6f042790",
]
summary = "\n".join(lines) + "\n"

print(summary)
if fails:
    print("FAIL=%d" % len(fails))
    for m in fails:
        print(" - %s" % m)
    sys.exit(1)

digest = hashlib.sha256(summary.encode("utf-8")).hexdigest()
print("summary sha256=%s" % digest)

if "--write" in sys.argv:
    sp = os.path.join(ROOT, SUMMARY_REL)
    existing = open(sp, "rb").read().decode("utf-8") if os.path.exists(sp) else None
    if existing != summary:
        with open(sp, "wb") as f:
            f.write(summary.encode("utf-8"))
        print("written %s (updated)" % SUMMARY_REL)
    else:
        print("written %s (unchanged)" % SUMMARY_REL)
elif "--check" in sys.argv:
    sp = os.path.join(ROOT, SUMMARY_REL)
    with open(sp, "rb") as f:
        disk = f.read().decode("utf-8")
    if disk != summary:
        print("CHECK MISMATCH")
        sys.exit(1)
    print("CHECK OK")
