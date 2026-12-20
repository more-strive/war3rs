# -*- coding: utf-8 -*-
"""BATTLE-VTDOM3-EV 探针：R642＝R641 节沿留移交③兑现＝0x6fa53174 '%s_%s_%02d' caller 侧实参谱与拼名业务面（R642·零桥 capstone＋PE 直读·零新 REA job）。
面① 六参实参谱机读＝0x6f6d0740 内 Storm!578(buf,0x104,fmt,A,B,C) 全切片 live join（R636 叙事 join）
面② caller 链 live join＝0x6f6d0740 E9 恰 1∈0x6f690ac0（R636）→0x6f690ac0 E8 恰 1∈0x6f3251f0（R635 PIN）→三体 extent 零漂移（R636/R635/R632 PIN）
面③ caller 实参谱空洞展开＝0x6f3251f0 站窗 live join（0x6f68ea50 返值→0x6f696500 前置门→0x6f697ea0 setter 中介→{ebx,edi,esi} 三栈参）
面④ 拼名业务面 UNPROVEN 负证＝fmt 串全库仅本世系命中机读（fmt 三槽位业务名零在档·不造词）
PIN 由 builder 自 Game.dll 机械读数＋R636/R635/R632 PIN ast 提取注入（.local/vtdom-ev-r640/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_vtdom3_ev.py [--write|--check]
"""
import hashlib
import json
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/" + "evidence/summaries/e0335-vtdom3-ev.txt"
PASS = 0
FAIL = 0


def check(name, ok):
    global PASS, FAIL
    if ok:
        PASS += 1
        print(f"[PASS] {name}")
    else:
        FAIL += 1
        print(f"[FAIL] {name}")


data = open(DLL, "rb").read()
dll_sha = hashlib.sha256(data).hexdigest()
e_lfanew = int.from_bytes(data[0x3C:0x40], "little")
nsec = int.from_bytes(data[e_lfanew + 6: e_lfanew + 8], "little")
optsz = int.from_bytes(data[e_lfanew + 20: e_lfanew + 22], "little")
base = int.from_bytes(data[e_lfanew + 24 + 28: e_lfanew + 24 + 32], "little")
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i: tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode()
    vsize, va, rsize, raw = (int.from_bytes(s[k: k + 4], "little") for k in (8, 12, 16, 20))
    secs.append((name, base + va, vsize, raw, rsize))


def v2o(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return raw + (va - sva)
    return None


def rd(va, n):
    o = v2o(va)
    return data[o: o + n] if o is not None else None


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9")


def walk(va, maxb=32768):
    off0 = v2o(va)
    ins = []
    cur = off0
    note = "maxb"
    while cur - off0 < maxb:
        a = va + (cur - off0)
        it = next(md.disasm(data[cur: cur + 16], a), None)
        if it is None:
            note = "decode-fail"
            break
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip()))
        cur += it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur: cur + 12]
            if nxt[:1] == b"\xcc":
                ncc = len(nxt) - len(nxt.lstrip(b"\xcc"))
                note = f"ret+cc({ncc})" if it.mnemonic == "ret" else f"jmp+cc({ncc})"
                break
            j = cur
            seam = False
            for _ in range(24):
                if any(data[j: j + 3] == p for p in PROLOGUES):
                    seam = True
                    break
                if data[j] == 0xCC:
                    break
                j += 1
            if seam:
                note = "seamless"
                break
    return ins, (va, va + (cur - off0)), note


def body_pin(head):
    ins, (st, en), note = walk(head)
    b = rd(st, en - st)
    pre = 0
    o = v2o(st) - 1
    while o >= 0 and data[o] == 0xCC:
        pre += 1
        o -= 1
    return {"bytes": en - st, "count": len(ins), "boundary": note,
            "sha": hashlib.sha256(b).hexdigest(), "head8": b[:8].hex(), "pre_cc": pre,
            "ins": ins}


def e8_callers(target):
    hits = []
    for nm, sva, v, raw, rs in secs:
        if nm != ".text":
            continue
        blob = data[raw: raw + rs]
        end = rs - 5
        pos = 0
        while True:
            idx = blob.find(b"\xe8", pos)
            if idx < 0 or idx > end:
                break
            rel = int.from_bytes(blob[idx + 1: idx + 5], "little", signed=True)
            s2 = sva + idx
            if s2 + 5 + rel == target:
                hits.append(s2)
            pos = idx + 1
    return hits


def e9_callers(target):
    hits = []
    for nm, sva, v, raw, rs in secs:
        if nm != ".text":
            continue
        blob = data[raw: raw + rs]
        end = rs - 5
        pos = 0
        while True:
            idx = blob.find(b"\xe9", pos)
            if idx < 0 or idx > end:
                break
            rel = int.from_bytes(blob[idx + 1: idx + 5], "little", signed=True)
            s2 = sva + idx
            if s2 + 5 + rel == target:
                hits.append(s2)
            pos = idx + 1
    return hits


P = json.loads(r'''{
 "dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
 "r636_0740": {
  "bytes": 234,
  "boundary": "ret+cc(6)",
  "sha": "879d2fd0171b9a90a5c33446a3e91a33d5f794cf0d569765491db44d3e364782",
  "head8": "558bec81ec100100"
 },
 "r635_ac0": {
  "bytes": 22,
  "insns": 10,
  "boundary": "jmp+cc(10)",
  "sha": "40f233c85a8b482ac20880b25e794545f87232ad25bb8c0b559cac72d70dbe57",
  "head8": "558bec8b490885c9",
  "term": "jmp 0x6f6d0740"
 },
 "r635_ac0_seq": [
  [
   1869155008,
   1,
   "push ebp"
  ],
  [
   1869155009,
   2,
   "mov ebp, esp"
  ],
  [
   1869155011,
   3,
   "mov ecx, dword ptr [ecx + 8]"
  ],
  [
   1869155014,
   2,
   "test ecx, ecx"
  ],
  [
   1869155016,
   2,
   "jne 0x6f690ad0"
  ],
  [
   1869155018,
   2,
   "xor eax, eax"
  ],
  [
   1869155020,
   1,
   "pop ebp"
  ],
  [
   1869155021,
   3,
   "ret 0xc"
  ],
  [
   1869155024,
   1,
   "pop ebp"
  ],
  [
   1869155025,
   5,
   "jmp 0x6f6d0740"
  ]
 ],
 "r635_ac0_census": {
  "e8": [
   "0x6f3252a0"
  ],
  "e9": [],
  "host": "0x6f3251f0",
  "prev": [
   "0x6f32529f",
   "push esi"
  ]
 },
 "r632_51f0": {
  "bytes": 374,
  "insns": 131,
  "boundary": "ret+cc(10)",
  "sha": "f548f1746120bf3b5391eb1918bd0b7ed4db424ec75b6c248cade261ff69928b",
  "head8": "558bec81ec100100"
 },
 "six_arg_slice": [
  [
   "0x6f6d0753",
   "mov eax, dword ptr [ebp + 8]"
  ],
  [
   "0x6f6d0756",
   "push ebx"
  ],
  [
   "0x6f6d0757",
   "push edi"
  ],
  [
   "0x6f6d0758",
   "push dword ptr [ebp + 0x10]"
  ],
  [
   "0x6f6d075b",
   "mov ebx, ecx"
  ],
  [
   "0x6f6d075d",
   "mov dword ptr [ebp - 0x10c], eax"
  ],
  [
   "0x6f6d0763",
   "mov ecx, dword ptr [ebp + 0xc]"
  ],
  [
   "0x6f6d0766",
   "push ecx"
  ],
  [
   "0x6f6d0767",
   "push eax"
  ],
  [
   "0x6f6d0768",
   "push 0x6fa53174"
  ],
  [
   "0x6f6d076d",
   "lea eax, [ebp - 0x108]"
  ],
  [
   "0x6f6d0773",
   "mov dword ptr [ebp - 0x110], ecx"
  ],
  [
   "0x6f6d0779",
   "push 0x104"
  ],
  [
   "0x6f6d077e",
   "push eax"
  ],
  [
   "0x6f6d077f",
   "call 0x6f1205d4"
  ],
  [
   "0x6f6d0784",
   "add esp, 0x18"
  ]
 ],
 "caller_window": [
  [
   "0x6f325261",
   "call 0x6f022250"
  ],
  [
   "0x6f325266",
   "test eax, eax"
  ],
  [
   "0x6f325268",
   "jne 0x6f325231"
  ],
  [
   "0x6f32526a",
   "call 0x6f68ea50"
  ],
  [
   "0x6f32526f",
   "push ebx"
  ],
  [
   "0x6f325270",
   "push edi"
  ],
  [
   "0x6f325271",
   "push esi"
  ],
  [
   "0x6f325272",
   "mov ecx, eax"
  ],
  [
   "0x6f325274",
   "mov dword ptr [ebp - 0x10c], eax"
  ],
  [
   "0x6f32527a",
   "call 0x6f696500"
  ],
  [
   "0x6f32527f",
   "test eax, eax"
  ],
  [
   "0x6f325281",
   "je 0x6f3252b8"
  ],
  [
   "0x6f325283",
   "mov ecx, dword ptr [ebp - 0x110]"
  ],
  [
   "0x6f325289",
   "push dword ptr [ecx + 4]"
  ],
  [
   "0x6f32528c",
   "mov ecx, dword ptr [ebp - 0x10c]"
  ],
  [
   "0x6f325292",
   "call 0x6f697ea0"
  ],
  [
   "0x6f325297",
   "mov ecx, dword ptr [ebp - 0x10c]"
  ],
  [
   "0x6f32529d",
   "push ebx"
  ],
  [
   "0x6f32529e",
   "push edi"
  ],
  [
   "0x6f32529f",
   "push esi"
  ],
  [
   "0x6f3252a0",
   "call 0x6f690ac0"
  ]
 ],
 "str_a53174": {
  "va": "0x6fa53174",
  "hex": "25735f25735f25303264",
  "text": "%s_%s_%02d",
  "len": 10
 },
 "str_a5316c": {
  "va": "0x6fa5316c",
  "hex": "5b25735d2573",
  "text": "[%s]%s",
  "len": 6
 },
 "doc_needles": [
  [
   "docs/evidence/e0335.md",
   "push arg3/arg2/arg1/push 0x6fa53174 .rdata 串指针"
  ],
  [
   "docs/evidence/e0335.md",
   "0x6f690ac0 22B/10 jmp 尾跳＝null 守卫转发 thunk"
  ],
  [
   "docs/evidence/e0335.md",
   "0x6f3251f0 374B/131 ret+cc(10)＝本级最大体"
  ],
  [
   "docs/evidence/e0335.md",
   "E8 恰 0/E9 恰 1（站 0x6f690ad1∈0x6f690ac0"
  ],
  [
   "evidence/summaries/e0335-callee3-ev.txt",
   "0x6f690ac0＝E8 恰 1 站 0x6f3252a0"
  ],
  [
   "evidence/summaries/e0335-callee4-ev.txt",
   "0x6f3251f0＝374B/131 ret+cc(10)＝本级最大体"
  ]
 ]
}''')

lines = []


def A(s):
    lines.append(s)


check("S0 目标哈希（PIN.dll_sha vs live）", dll_sha == P["dll_sha"])
check("S0 PE 头 image base", base == 0x6F000000)

A("== BATTLE-VTDOM3-EV 摘要（R642＝R641 节沿留移交③兑现＝0x6fa53174 '%s_%s_%02d' caller 侧实参谱与拼名业务面）==")
A("Game.dll sha256 " + dll_sha + "（动前实跑一致）＝零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 crates")
A("join 基准＝R636 TAIL740-EV PIN（0x6f6d0740 body）＋R635 CALLEE3-EV PIN（0x6f690ac0 extent/seq/census 机读提取零手抄）＋R632 CALLEE4-EV PIN（0x6f3251f0 extent）＋R641 VTDOM2-EV 串域既档（0x6fa53174='%s_%s_%02d'/0x6fa5316c='[%s]%s'）＝骨架引用即闭零重证·域词不猜")

A("")
A("== 面① 六参实参谱机读＝0x6f6d0740 内 Storm!578(buf,0x104,fmt,A,B,C) 全切片 ==")
live = body_pin(0x6F6D0740)
ins78 = live["ins"]
slice6 = [(hex(a), txt) for a, s, txt in ins78 if 0x6F6D0753 <= a <= 0x6F6D0784]
check("S1 六参切片 0x6f6d0753..0x6f6d0784 16 条 live==PIN", [list(x) for x in slice6] == P["six_arg_slice"])
A("全切片 live==PIN（0x6f6d0753..0x6f6d0784 16 条）＝{mov eax,[ebp+8]（A 载入）→push ebx/push edi（callee 保存寄存器·非实参）→push [ebp+0x10]（C 先推）→mov ebx,ecx（ebx=this）→mov [ebp-0x10c],eax（A 缓存）→mov ecx,[ebp+0xc]（B 载入）→push ecx（B）→push eax（A）→push 0x6fa53174（fmt 站 0x6f6d0768）→lea eax,[ebp-0x108]（buf）→mov [ebp-0x110],ecx（B 缓存）→push 0x104（容量）→push eax（buf）→call 0x6f1205d4（Storm!578·E-0053⑧/E-0300 既档）→add esp,0x18 清栈}＝**cdecl push 序（先推＝末参）机读形＝Storm!578(buf, 0x104, '%s_%s_%02d', A=[ebp+8], B=[ebp+0xc], C=[ebp+0x10])＝拼名 '%s_%s_%02d' 的三实参槽位机读序 {槽1=A 槽2=B 槽3=C}**＝R636 面一「push arg3/arg2/arg1/push 0x6fa53174 .rdata 串指针/lea eax,[ebp-0x108] 本地 0x104 缓冲/push 0x104/push eax→call 0x6f1205d4」叙事逐位合＝A/B 缓存 [ebp-0x10c]/[ebp-0x110] 后段复用（0x6f6de950 查读键名 buf 供给）＝fmt 三槽位业务名不猜（面④ UNPROVEN 负证）")

A("")
A("== 面② caller 链 live join＝0x6f3251f0→(E8@0x6f3252a0)→0x6f690ac0→(E9@0x6f690ad1)→0x6f6d0740 ==")
lb = {f: live[f] for f in ("bytes", "boundary", "sha", "head8")}
pb = {f: P["r636_0740"][f] for f in ("bytes", "boundary", "sha", "head8")}
check("S2 0x6f6d0740 extent live==R636 PIN 零漂移", lb == pb)
lac0 = body_pin(0x6F690AC0)
pac0 = {f: P["r635_ac0"][f] for f in ("bytes", "boundary", "sha", "head8") if f in P["r635_ac0"]}
lac0b = {f: lac0[f] for f in pac0}
check("S3 0x6f690ac0 extent live==R635 PIN 零漂移", lac0b == pac0)
ac0_seq = [(hex(a), t) for a, s, t in lac0["ins"]]
pin_seq = [(hex(a), t) for a, s, t in P["r635_ac0_seq"]]
check("S3 0x6f690ac0 seq 10 条 live==R635 PIN（jmp 0x6f6d0740 尾跳形）", ac0_seq == pin_seq)
l51 = body_pin(0x6F3251F0)
p51 = {f: P["r632_51f0"][f] for f in ("bytes", "boundary", "sha", "head8") if f in P["r632_51f0"]}
l51b = {f: l51[f] for f in p51}
check("S4 0x6f3251f0 extent live==R632 PIN 零漂移", l51b == p51)
e8ac0 = [hex(x) for x in e8_callers(0x6F690AC0)]
e9ac0 = [hex(x) for x in e9_callers(0x6F690AC0)]
e8740 = [hex(x) for x in e8_callers(0x6F6D0740)]
e9740 = [hex(x) for x in e9_callers(0x6F6D0740)]
ce8 = P["r635_ac0_census"]["e8"]
chost = P["r635_ac0_census"]["host"]
check("S5 census live join＝0x6f690ac0 E8 恰 1 {0x6f3252a0}∈0x6f3251f0（R635 PIN）", e8ac0 == ce8 and chost == "0x6f3251f0" and e9ac0 == [])
check("S5 census live join＝0x6f6d0740 E8 恰 0/E9 恰 1 {0x6f690ad1}（R636 承）", e8740 == [] and e9740 == ["0x6f690ad1"])
A("caller 链全段 live join＝0x6f3251f0（374B/131 ret+cc(10)·R632 既钉 own-body·E8 站 0x6f3252a0）→call 0x6f690ac0（22B/10 jmp+cc(10)·null 守卫转发 thunk·R635 既钉·seq 10 条 live==PIN·尾跳 0x6f6d0740）→0x6f6d0740（234B/75 ret+cc(6)·R636 既钉·E8 恰 0/E9 恰 1 站 0x6f690ad1∈0x6f690ac0）＝**0x6f6d0740 单入口尾跳体（R636 面二）＋0x6f690ac0 单 caller（R635 census）＝fmt 拼名链全段 caller 谱机读定谳＝唯一业务 caller＝0x6f3251f0**")

A("")
A("== 面③ caller 实参谱空洞展开＝0x6f3251f0 站窗（全库零在档→本刀机读展开） ==")
ins51 = l51["ins"]
ci = next(i for i, (a, s, t) in enumerate(ins51) if a == 0x6F3252A0)
win = [(hex(a), t) for a, s, t in ins51[max(0, ci - 20): ci + 1]]
check("S6 caller 站窗 0x6f325261..0x6f3252a0 21 条 live==PIN", [list(x) for x in win] == P["caller_window"])
A("站窗 live==PIN（0x6f325261..0x6f3252a0 21 条）＝机读形＝{call 0x6f022250/test/jne 回环→**call 0x6f68ea50（返值 eax＝对象源站）→push ebx/push edi/push esi（第一组三栈参）→mov ecx,eax（this=返值）→mov [ebp-0x10c],eax（缓存）→call 0x6f696500（同模板 null 守卫转发 thunk·R635 ②既钉·尾跳 0x6f6de490 既档 23 档高频共享体）→test eax,eax/je 0x6f3252b8（null 门败臂）→mov ecx,[ebp-0x110]→push [ecx+4]→mov ecx,[ebp-0x10c]→call 0x6f697ea0（R635 ③单域写 setter [ecx+0x21c]←参 既档·中介站）→mov ecx,[ebp-0x10c]（this 装载）→push ebx/push edi/push esi（第二组三栈参）→call 0x6f690ac0}**＝**caller 实参谱机读定谳＝{arg1=ebx·arg2=edi·arg3=esi 寄存器形三栈参}＋this=ecx←[ebp-0x10c]＝call 0x6f68ea50 返值缓存**＝R635 census「prev push esi」承＝寄存器 provenance 向上追＝0x6f3251f0 own-body 逐句域窗沿留（本面站级登记不猜·0x6f68ea50 返值对象身份/0x6f697ea0 写域 [0x21c] 业务面归沿留）＝空洞成立（caller 实参谱全库零在档·本刀展开）")

A("")
A("== 面④ 拼名业务面 UNPROVEN 负证＝fmt 串全库仅本世系命中机读 ==")
hits = []
for root in ("docs/evidence", "evidence/summaries"):
    for dp, _, fs in os.walk(ROOT + "/" + root):
        for fn in fs:
            p = os.path.join(dp, fn)
            try:
                dd = open(p, "rb").read()
            except OSError:
                continue
            if b"%s_%s_%02d" in dd:
                hits.append(os.path.relpath(p, ROOT).replace("\\", "/"))
allowed = sorted(["docs/evidence/e0335.md", "evidence/summaries/e0335-vtdom2-ev.txt", "evidence/summaries/e0335-vtdom3-ev.txt"])
check("S7 fmt '%s_%s_%02d' 全库仅本世系命中机读（UNPROVEN 负证）", sorted(hits) == allowed)
A("负证机读＝'%s_%s_%02d' 在 docs/evidence＋evidence/summaries 全树仅命中 " + str(sorted(hits)) + "＝R641 VTDOM2 定谳行＋R641/R642 两摘要（本世系）＝**fmt 三槽位（A/B/C）业务名与拼名产物业务语义全库零在档＝UNPROVEN 负证如实登记（不造词）**＝0x6f3251f0 业务名零在档承（R632 extent 级既档「本级最大体」·own-body 逐句沿留）＝拼名链业务面（a_b_两位序号条目名的业务归属）＝域词窗沿留另刀")

A("")
A("== 承档引用 containment（运行期逐条机读） ==")
for rel, nd in P["doc_needles"]:
    d = open(ROOT + "/" + rel, "rb").read().decode("utf-8")
    check(f"S8 承档 {rel} ⊃ {nd[:44]}…", nd in d)

A("")
A("== 沿留移交（R643 起·按需域窗） ==")
A("①0x6f3251f0 own-body 逐句（ebx/edi/esi provenance/0x6f68ea50 返值对象身份/0x6f697ea0 写域 [0x21c] 业务面/0x6f696500·0x6f690ac0 同模板双 thunk 站谱）＝域窗/逐句窗沿留②0x6fa53174 fmt 三槽位业务名与拼名产物业务语义＝UNPROVEN 承（另刀）③两体运行期入口通道他机承原样④R636②「0x6f120688/0x6f120694 extent 钉」承原样＝**R641 节沿留移交③「0x6fa53174 caller 侧实参谱与拼名业务面」就此闭合（实参谱/ caller 链机读定谳＋拼名业务面 UNPROVEN 负证·落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_vtdom3_ev.py（builder .local/vtdom-ev-r640/ recon3→facts3→gen_probe3 自 Game.dll 机械读数＋R636/R635/R632 PIN ast 提取零手抄·不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"VTDOM3" not in _old:
            print(f"[REFUSE] {SUMMARY} 已存在且非本探针产出（摘要守卫）")
            sys.exit(2)
    with open(SUMMARY, "wb") as f:
        f.write(want.encode("utf-8"))
    print(f"[WRITE] {SUMMARY} 落盘 sha256 {want_sha}")
elif "--check" in sys.argv:
    got = open(SUMMARY, "rb").read()
    got_sha = hashlib.sha256(got).hexdigest()
    check("摘要哈希对拍（盘面 vs 现算）", got_sha == want_sha)

print(f"\nTOTAL: {PASS} PASS / {FAIL} FAIL")
probe_self = open(__file__, "rb").read()
print(f"probe sha256 {hashlib.sha256(probe_self).hexdigest()} {len(probe_self)}B")
if FAIL:
    sys.exit(1)
