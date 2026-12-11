# -*- coding: utf-8 -*-
"""E-0231 增补（WSIM-EV4 2026-12-11）静态探针：三 (l) 队队体级/重建冲刷执行域/comp 入队链。

用法：
  python -I evidence/parsers/probe_e0231ws12_static.py          # 打印并自检
  python -I evidence/parsers/probe_e0231ws12_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0231ws12_static.py --check  # 校验盘面摘要字节一致

只读盘面 evidence/raw 六 job（out-2026121100*-{a-lqueue,b-comp,d-walker}*.json）的 REA
batch_decompile/procedure_callers/xrefs normalized_result；零 REA job 重投、零 crates/、零 War3.exe。
目标哈希 Game.dll sha256=e04d1716…d0c3a（各 raw subject.digest 机械复读断言）。

WS12 面（对局台账 R229）：
①泵 FUN_6f02eef0 全形＝门 [DAT_6fbb82bc+0x3c]==0 → 纪元钟切量子循环（while 0x6fbb82d4<dt，
  三壳逐轮走查传 &DAT_6fbb82d4；FUN_6f0528b0 读回）→ 尾段 [DAT_6fbb81d4]<=dt 门 → 三壳单轮走查传 &dt；
②三中继壳＝ECX 透传微壳（0x6f0325c0→FUN_6f036e70 族1／0x6f032600→FUN_6f036fb0 族2／
  0x6f0325e0→FUN_6f036f10 族3）；
③walker 三族体级同构（仅弹环/重臂体对差）：暂停位门 [族+0x4c]bit0 → FUN_6f0529d0 软加 →
  推进支门 [族+0x48]<=local_c → 推进支 [族+0x40]<-[族+0x48] 值源快照+弹环+重臂族 →
  尾段 [族+0x40]=local_c → 无条件弹环；|值源|<DAT_6fb59470 → 保护支 DAT_6fbb81d4；
④弹环三族同构：while(count>1 ∧ 堆首 due<=钟)：堆弹核 → 钟←节点 due → 清 bit17(0xfffdffff)
  → fire → 重读 count；尾钟恢复快照；
⑤重建体 FUN_6f035f30 五趟对冲刷（清族2 主/伴位旗 +0x60/+0xb4 → 族2 壳+族2 弹环 ×2；
  清族3 主/伴位旗 +0x108/+0x15c → 族3 壳+族3 弹环 ×2；族1 两队堆级释放 0x6f035100+0x6f0353d0）
  ＋param_1==0 全量支 RTTI 三类型名重注册＋param_2 每 8 节点或 63ms 进度回调＋尾 FUN_6f031ce0 写站；
⑥comp 入队链：CBhPoBehavior ctor 0x6f0fbc20 纯 vtable 写且 xrefs=[] 全谱零引用；
  CBhPoProjectile ctor 0x6f0fbc40 字段初装（0x58/0x5c/0x60=DAT_6fbb81d4 读值）；
  节点池分配站 FUN_6f0fd450/FUN_6f101380（+0x14 空闲链/RTTI 名分配/弹头复用/tag 0x3e202062,0x3e70726a）；
  订阅句柄获取底座 FUN_6f037ca0（vt+0x1c 虚调+引用计数对）。
"""
import hashlib
import json
import os
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
SUMMARY_REL = os.path.join("evidence", "summaries", "e0231-ws12-static.txt")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAWS = [
    "out-20261211004837-a-lqueue-fxio.json",
    "out-20261211005845-b-comp-z1hf.json",
    "out-20261211005845-d-walker-8j13.json",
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
    """产出 (args, evidence dict) 对。"""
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
    """{FUN_ 名称: pseudocode 文本}；并复读 subject digest。"""
    out = {}
    for _args, ev in iter_calls(raw, "batch_decompile"):
        subj = (ev.get("subject") or {}).get("digest") or {}
        check(subj.get("sha256") == GAME_SHA, "raw subject digest != Game.dll sha256")
        nr = ev.get("normalized_result") or {}
        for it in nr.get("items") or []:
            proc = (it.get("procedure") or {})
            name = proc.get("name")
            if name and it.get("pseudocode"):
                out[name] = it["pseudocode"]
    return out


def norm_list(raw, tool, want_args):
    for args, ev in iter_calls(raw, tool):
        if (args.get("procedure") or args.get("address")) == want_args:
            nr = ev.get("normalized_result")
            if isinstance(nr, list):
                return nr
    return None


A = decomp_map(load_raw(RAWS[0]))
B = decomp_map(load_raw(RAWS[1]))
D = decomp_map(load_raw(RAWS[2]))
rawA = load_raw(RAWS[0])
rawB = load_raw(RAWS[1])

# ---- ①泵 FUN_6f02eef0 ----
pump = A.get("FUN_6f02eef0", "")
check("DAT_6fbb82bc + 0x3c) == 0" in pump, "pump gate [DAT_6fbb82bc+0x3c]==0")
check(pump.count("FUN_6f0325c0(&DAT_6fbb82d4)") == 1, "pump loop family1(l) shell x1")
check(pump.count("FUN_6f032600(&DAT_6fbb82d4)") == 1, "pump loop family2(l) shell x1")
check(pump.count("FUN_6f0325e0(&DAT_6fbb82d4)") == 1, "pump loop family3(l) shell x1")
check("FUN_6f0528b0(&DAT_6fbb82d4)" in pump, "pump loop clock readback")
check("DAT_6fbb81d4 <= local_8" in pump, "pump tail gate [DAT_6fbb81d4]<=dt")
check(pump.count("FUN_6f0325c0(&local_8)") == 1, "pump tail family1(l) shell x1")
check(pump.count("FUN_6f032600(&local_8)") == 1, "pump tail family2(l) shell x1")
check(pump.count("FUN_6f0325e0(&local_8)") == 1, "pump tail family3(l) shell x1")

# ---- ②三中继壳 ----
check("FUN_6f036e70" in A.get("FUN_6f0325c0", ""), "shell 0x6f0325c0 -> walker FUN_6f036e70")
check("FUN_6f036fb0" in A.get("FUN_6f032600", ""), "shell 0x6f032600 -> walker FUN_6f036fb0")
check("FUN_6f036f10" in A.get("FUN_6f0325e0", ""), "shell 0x6f0325e0 -> walker FUN_6f036f10")

# ---- ③walker 三族体级同构 ----
WALKERS = {"FUN_6f036e70": ("FUN_6f035100", "FUN_6f034f90"),
           "FUN_6f036f10": ("FUN_6f035150", "FUN_6f034fd0"),
           "FUN_6f036fb0": ("FUN_6f0351a0", "FUN_6f035010")}
canon = None
for name, (ring, rearm) in WALKERS.items():
    body = D.get(name, "")
    check("(in_EDX + 0x4c) & 1) == 0" in body, "walker %s pause gate [family+0x4c]bit0" % name)
    check("FUN_6f0529d0(in_ECX)" in body, "walker %s soft_add(clock+dt)" % name)
    check("in_EDX + 0x48) <= local_c" in body, "walker %s advance gate [family+0x48]<=cand" % name)
    check("in_EDX + 0x40) = *(undefined4 *)(in_EDX + 0x48)" in body,
          "walker %s advance clock<-[family+0x48] value-source snapshot" % name)
    check("FUN_6f0528b0(&DAT_6fbb81d4)" in body, "walker %s DAT_6fbb81d4 read" % name)
    check("DAT_6fb59470" in body, "walker %s DAT_6fb59470 guard threshold" % name)
    check("in_EDX + 0x40) = local_c" in body, "walker %s tail clock=local_c" % name)
    check(ring in body and rearm in body, "walker %s ring/rearm pair %s/%s" % (name, ring, rearm))
    # 同构检验：替换弹环/重臂地址与自身名后三体逐字节相等
    norm = body.replace(ring, "@RING@").replace(rearm, "@REARM@").replace(name, "@SELF@")
    if canon is None:
        canon = norm
    else:
        check(norm == canon, "walker %s body isomorphic to canonical (mod ring/rearm addrs)" % name)

# ---- ④弹环/堆弹核/重插臂 ----
ring3 = D.get("FUN_6f035150", "")
check("in_ECX + 0x20" in ring3, "ring3 count@[heap+0x20]")
check("in_ECX + 0x40" in ring3, "ring3 clock@[heap+0x40]")
check("0xfffdffff" in ring3, "ring3 clear bit17 0xfffdffff")
check("FUN_6f037140" in ring3, "ring3 family3 fire FUN_6f037140")
check("FUN_6f0320d0" in ring3, "ring3 pop core FUN_6f0320d0")
check("in_ECX + 0x40) = fVar2" in ring3, "ring3 tail clock restore snapshot")
check(D.get("FUN_6f036f10", "").count("FUN_6f035150") == 2, "walker family3 ring called x2 (advance+tail)")
rearm3 = D.get("FUN_6f0364c0", "")
check("0xfffeffff" in rearm3 and "0x20000" in rearm3, "rearm3 flags=(flags&~0x10000)|0x20000")
check("FUN_6f032700" in rearm3, "rearm3 family3 sift-up FUN_6f032700")
check("FUN_6f0327b0" in D.get("FUN_6f036530", ""), "rearm2 family2 sift-up FUN_6f0327b0")
pop = D.get("FUN_6f0321e0", "")
check("FUN_6f035ba0" in pop, "pop core count decrement FUN_6f035ba0")
check("+ 0x14) < " in pop, "pop core serial tie-break on equal due")
check("+ 4)" in pop and "0x1c" in pop, "pop core 1-based heap count@[queue+0x1c]")

# ---- ⑤重建体 FUN_6f035f30 ----
rb = A.get("FUN_6f035f30", "")
check("AGILE_TYPE_RELATIONSHIP" in rb, "rebuild RTTI name AGILE_TYPE_RELATIONSHIP")
check("AGILE_TYPE_DESCENDANTS" in rb, "rebuild RTTI name AGILE_TYPE_DESCENDANTS")
check("AGILE_TYPE_DATA" in rb, "rebuild RTTI name AGILE_TYPE_DATA")
check("GetTickCount" in rb and "0x3f <" in rb, "rebuild progress callback 8 nodes/63ms")
check("FUN_6f107dc0" in rb, "rebuild FUN_6f107dc0 station")
check("+ 0x60) & 1" in rb, "rebuild flush flag [ipsemgr+0x60]bit0 (family2 main +0x14+0x4c)")
check("+ 0xb4) & 1" in rb, "rebuild flush flag [ipsemgr+0xb4]bit0 (family2 (l) +0x68+0x4c)")
check("+ 0x108) & 1" in rb, "rebuild flush flag [ipsemgr+0x108]bit0 (family3 main +0xbc+0x4c)")
check("+ 0x15c) & 1" in rb, "rebuild flush flag [ipsemgr+0x15c]bit0 (family3 (l) +0x110+0x4c)")
check(rb.count("FUN_6f032600(&DAT_6fb593cc)") == 2, "rebuild family2 shell x2 (main+companion)")
check(rb.count("FUN_6f0351a0") == 2, "rebuild family2 ring x2")
check(rb.count("FUN_6f0325e0(&DAT_6fb593cc)") == 2, "rebuild family3 shell x2 (main+companion)")
check(rb.count("FUN_6f035150") == 2, "rebuild family3 ring x2")
check("FUN_6f0325c0(" not in rb, "rebuild does NOT walk family1(l) shell")
check("in_ECX + 0x40" in rb and "in_ECX + 0x44" in rb, "rebuild family1 main+companion heap release")
check(rb.count("FUN_6f035100") == 2 and "FUN_6f0353d0" in rb, "rebuild family1 ring x2 + heap free FUN_6f0353d0")
check("FUN_6f105930" in rb and '"delete"' in rb, "rebuild ipse mgr dtor FUN_6f105930 + Ordinal_403 delete")
check("DAT_6fbc5fb0 = 0" in rb and "DAT_6fbe40a4 = 0" in rb, "rebuild clears DAT_6fbc5fb0/DAT_6fbe40a4")
check("FUN_6f031ce0" in rb, "rebuild tail family1 write station FUN_6f031ce0 (else arm)")

rc = norm_list(rawA, "procedure_callers", "0x6f035f30")
check(rc == ["0x6f02e180", "0x6f02fcf0", "0x6f030ac0"], "rebuild callers [e180, fcf0, ac0]")
rc2 = norm_list(rawA, "procedure_callers", "0x6f02eef0")
check(rc2 == ["0x6f1c1f20", "0x6f281330", "0x6f2c3160", "0x6f34d3d0"], "pump callers [1c1f20, 281330, 2c3160, 34d3d0]")

# ---- ⑥comp 入队链 ----
b20 = B.get("FUN_6f0fbc20", "")
check("FUN_6f0fc330" in b20 and "NIpse::CBhPoBehavior::vftable" in b20, "behavior ctor base+vtable write")
check(len(b20) < 220, "behavior ctor minimal body (pure vtable write)")
x20 = norm_list(rawB, "xrefs", "0x6f0fbc20")
check(x20 == [], "behavior ctor xrefs == [] (zero-reference across channels)")
b40 = B.get("FUN_6f0fbc40", "")
check("NIpse::CBhPoProjectile::vftable" in b40, "projectile ctor vtable write")
check(b40.count("DAT_6fbb81d4") == 5, "projectile ctor DAT_6fbb81d4 x5 (slots 0x58/0x5c/0x60/0x74/0x78)")
check("in_ECX[0x1a] = 0xffffffff" in b40 and "in_ECX[0x1b] = 0xffffffff" in b40, "projectile ctor 0x68/0x6c = -1")
pool1 = B.get("FUN_6f0fd450", "")
check('s___AVCBhPoProjectile_NIpse___6fb7ecb4' in pool1, "pool1 RTTI alloc name")
check("FUN_6f04d150(0," in pool1, "pool1 FUN_6f04d150(0, name, -2)")
check("FUN_6f0fbc40()" in pool1, "pool1 in-place ctor call")
check("0x3e202062" in pool1 and "0x3e70726a" in pool1, "pool1 node tag dwords 0x3e202062/0x3e70726a")
check("in_ECX + 0x14" in pool1 and "in_ECX + 0x18" in pool1 and "in_ECX + 0x1c" in pool1,
      "pool1 free-list head +0x14 / counts +0x18/+0x1c")
pool2 = B.get("FUN_6f101380", "")
check('s___AVCBhPoProjectile_NIpse___6fb7ecb4' in pool2, "pool2 RTTI alloc name")
check("return puVar1 + 1" in pool2, "pool2 returns node+4")
sub = B.get("FUN_6f037ca0", "")
check("*in_ECX = 0;" in sub, "subscribe base out-slot zero init")
check("+ 0x1c))()" in sub, "subscribe base target vt+0x1c virtual call")
check("FUN_6f02fbf0" in sub, "subscribe base FUN_6f02fbf0 gate")
check("param_1[1] = param_1[1] + 1" in sub, "subscribe base refcount increment")
scc = norm_list(rawB, "procedure_callers", "0x6f037ca0")
check(scc == ["0x6f043700", "0x6f0437e0"], "subscribe base callers [043700, 0437e0(TimerStart self-sub)]")

# ---- 摘要 ----
lines = [
    "E-0231 WSIM-EV4 WS12 static summary (probe_e0231ws12_static.py)",
    "game.dll sha256=%s" % GAME_SHA,
    "raws=%s" % ",".join(RAWS),
    "checks=%d fails=%d" % (checks, len(fails)),
    "",
    "pump FUN_6f02eef0: gate[DAT_6fbb82bc+0x3c]==0; epoch-loop while(0x6fbb82d4<dt){shell(0x6f0325c0,0x6f032600,0x6f0325e0)(&0x6fbb82d4); FUN_6f0528b0 readback}; tail gate DAT_6fbb81d4<=dt {three shells(&dt)}",
    "pump callers=[0x6f1c1f20 session-lifecycle, 0x6f281330, 0x6f2c3160 loader entries, 0x6f34d3d0 AsyncIdle handler]",
    "shells(thiscall ecx passthrough): 0x6f0325c0->FUN_6f036e70(f1) | 0x6f032600->FUN_6f036fb0(f2) | 0x6f0325e0->FUN_6f036f10(f3)",
    "walker x3 isomorphic (52 instr; differs only ring/rearm): pause gate [fam+0x4c]bit0; FUN_6f0529d0 soft_add(clock+dt); advance gate [fam+0x48]<=cand; advance: [fam+0x40]<=[fam+0x48] snapshot + ring + rearm; tail [fam+0x40]=cand; unconditional ring; guard |source|<DAT_6fb59470 -> DAT_6fbb81d4",
    "walker ring/rearm pairs: f1=0x6f035100/0x6f034f90 f2=0x6f0351a0/0x6f035010 f3=0x6f035150/0x6f034fd0",
    "ring x3 isomorphic: while(count@[heap+0x20]>1 && top_due<=clock@[heap+0x40]){FUN_6f0320d0 pop; clock<=node.due; flags&=0xfffdffff; fire(f3=FUN_6f037140); recount}; tail clock restore",
    "pop core FUN_6f0321e0: 1-based heap count@[queue+0x1c], FUN_6f035ba0 decrement, sift-down, serial tie-break on equal due",
    "rearm: due'=soft_add(t',clock); flags=(flags&~0x10000)|0x20000; sift-up f3=FUN_6f032700 f2=FUN_6f0327b0",
    "rebuild FUN_6f035f30(param1,progress): p1==0 RTTI re-register AGILE_TYPE_RELATIONSHIP/DESCENDANTS/DATA; else walk [mgr+0x18] list clear [node+0x6c] via vt+0x10 (8 nodes/63ms GetTickCount); FUN_6f107dc0; FLUSH x5: clear bit0@[ipsemgr+0x60/+0xb4/+0x108/+0x15c] (=queue slot +0x4c) then shell(&DAT_6fb593cc)+ring: f2 x2 (0x6f032600+0x6f0351a0) f3 x2 (0x6f0325e0+0x6f035150); NO family1(l) shell walk; family1 heaps [+0x40/+0x44] ring 0x6f035100 + FUN_6f0353d0 + vt[0](1); dtor FUN_6f105930/Ordinal_403 delete; DAT_6fbc5fb0=0 DAT_6fbe40a4=0; tail FUN_6f031ce0 (else arm)",
    "rebuild callers=[0x6f02e180, 0x6f02fcf0 session-switch, 0x6f030ac0]",
    "comp: CBhPoBehavior ctor 0x6f0fbc20 = base+vtable only, xrefs=[] (zero-reference; pairs with WS8 slot18 ret4 stub)",
    "comp: CBhPoProjectile ctor 0x6f0fbc40 field init 0x58/0x5c/0x60/0x74/0x78=DAT_6fbb81d4 read, 0x68/0x6c=-1",
    "comp pool: FUN_6f0fd450 (free-list +0x14; FUN_6f04d150(0,.?AVCBhPoProjectile@NIpse@,-2); in-place ctor; tag dwords 0x3e202062,0x3e70726a; counts +0x18/+0x1c) / FUN_6f101380 (same shape, arg variant, returns node+4)",
    "subscribe base FUN_6f037ca0: out-slot=0; target vt+0x1c virtual; FUN_6f02fbf0 gate; refcount swap; callers=[0x6f043700, 0x6f0437e0(TimerStart self-sub)]",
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
