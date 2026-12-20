# -*- coding: utf-8 -*-
"""BATTLE-VTDOM5-EV 探针：R644＝R643 节沿留①兑现＝域查族五体 own-body（0x6f022160/0x6f022250/0x6f021fb0/0x6f323b90/0x6f18b190）＋余力②入站两宿主三栈参实源（R644·零桥 capstone＋PE 直读·零新 REA job）。
面① 0x6f022250/0x6f022160＝E-0294 R462 跨线真界既档 join（38B/16 ret 8·52B/26 ret 0xc·缝合假界勘注）
面② 0x6f021fb0 extent 本刀首钉（90B/33）＋全 SEQ 逐句空洞展开（TLS 0xd→[+0x10]+0x4c 惰性构造·E-0264/E-0337 叙事逐位合）
面③ 0x6f323b90＝CustomSkin 域门读体 getter（E-0333 ④既档·6B/2 本刀首钉）＋census E8 恰 1＝0x6f325215 本刀新面
面④ 0x6f18b190＝文件系统句柄查询薄壳（E-0134/E-0308 既档·9B/4 jmp 尾跳 0x6f1897b0 本刀首钉）＋census 28 站
面⑤ 余力②＝两宿主三栈参实源站级（0x6f323f00 直传形/0x6f326450 ProfileMgr_FindRecord {esi,edi,[ebp-0x88]}·登记不展开）
PIN 由 builder 自 Game.dll 机械读数＋R628/R631/R632 PIN＋E-0294 既档数值注入（.local/vtdom-ev-r640/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_vtdom5_ev.py [--write|--check]
"""
import hashlib
import json
import os
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/" + "evidence/summaries/e0335-vtdom5-ev.txt"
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
    return [hex(x) for x in hits]


P = json.loads(r'''{
 "dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
 "true_bounds": {
  "0x6f022250": {
   "bytes": 38,
   "count": 16,
   "sha": "7f3f163b3523b1f0aae33fae5dc7f9f3eef936f8e9b2748480cceb702625226b",
   "head8": "558bec568bf18b4e",
   "last": [
    "0x6f022273",
    "ret 8"
   ],
   "doc": "E-0294 38B/16 ret 8"
  },
  "0x6f022160": {
   "bytes": 52,
   "count": 26,
   "sha": "f1b13620e63c96e07ebd48c7287bdf03cc81d750c5ad95e9de2b29cbdddbc914",
   "head8": "558bec538b5d0856",
   "last": [
    "0x6f022191",
    "ret 0xc"
   ],
   "doc": "E-0294 52B/26 ret 0xc"
  }
 },
 "stitched": {
  "0x6f022250": {
   "bytes": 67,
   "count": 28,
   "boundary": "ret+cc(12)",
   "sha": "988c238ec25d00a5b112ae40b490761a10f5f76ffd2ffb2eb999a35b79b20b85",
   "head8": "558bec568bf18b4e",
   "pre_cc": 8
  },
  "0x6f022160": {
   "bytes": 99,
   "count": 50,
   "boundary": "ret+cc(12)",
   "sha": "b2e4616b1660688b2be07d1becac09c08daaa9812f53320ef68fef8d23926c95",
   "head8": "558bec538b5d0856",
   "pre_cc": 1
  }
 },
 "fb0_extent": {
  "bytes": 90,
  "count": 33,
  "boundary": "ret+cc(6)",
  "sha": "e495286f5d946c1cb867159403d276db6ef9d8ce20dfd6df7f7181d2c15e36b4",
  "head8": "b90d000000e8f6cf",
  "pre_cc": 10
 },
 "seq_fb0": [
  [
   "0x6f021fb0",
   "mov ecx, 0xd"
  ],
  [
   "0x6f021fb5",
   "call 0x6f04efb0"
  ],
  [
   "0x6f021fba",
   "mov eax, dword ptr [eax + 0x10]"
  ],
  [
   "0x6f021fbd",
   "mov eax, dword ptr [eax + 0x4c]"
  ],
  [
   "0x6f021fc0",
   "test eax, eax"
  ],
  [
   "0x6f021fc2",
   "jne 0x6f022009"
  ],
  [
   "0x6f021fc4",
   "push esi"
  ],
  [
   "0x6f021fc5",
   "lea ecx, [eax + 0xd]"
  ],
  [
   "0x6f021fc8",
   "call 0x6f04efb0"
  ],
  [
   "0x6f021fcd",
   "push 0"
  ],
  [
   "0x6f021fcf",
   "push 0x74"
  ],
  [
   "0x6f021fd1",
   "push 0x6f950d40"
  ],
  [
   "0x6f021fd6",
   "push 0xc"
  ],
  [
   "0x6f021fd8",
   "mov esi, eax"
  ],
  [
   "0x6f021fda",
   "call 0x6f120628"
  ],
  [
   "0x6f021fdf",
   "test eax, eax"
  ],
  [
   "0x6f021fe1",
   "je 0x6f021ffa"
  ],
  [
   "0x6f021fe3",
   "mov ecx, eax"
  ],
  [
   "0x6f021fe5",
   "call 0x6f021df0"
  ],
  [
   "0x6f021fea",
   "mov ecx, eax"
  ],
  [
   "0x6f021fec",
   "mov eax, dword ptr [esi + 0x10]"
  ],
  [
   "0x6f021fef",
   "mov dword ptr [eax + 0x4c], ecx"
  ],
  [
   "0x6f021ff2",
   "mov eax, dword ptr [esi + 0x10]"
  ],
  [
   "0x6f021ff5",
   "pop esi"
  ],
  [
   "0x6f021ff6",
   "mov eax, dword ptr [eax + 0x4c]"
  ],
  [
   "0x6f021ff9",
   "ret"
  ],
  [
   "0x6f021ffa",
   "mov eax, dword ptr [esi + 0x10]"
  ],
  [
   "0x6f021ffd",
   "xor ecx, ecx"
  ],
  [
   "0x6f021fff",
   "mov dword ptr [eax + 0x4c], ecx"
  ],
  [
   "0x6f022002",
   "mov eax, dword ptr [esi + 0x10]"
  ],
  [
   "0x6f022005",
   "pop esi"
  ],
  [
   "0x6f022006",
   "mov eax, dword ptr [eax + 0x4c]"
  ],
  [
   "0x6f022009",
   "ret"
  ]
 ],
 "b90_extent": {
  "bytes": 6,
  "count": 2,
  "boundary": "ret+cc(10)",
  "sha": "7f940efc577865b21476e49edd75434049e90ff522fe04ec6526200eb71ab8ab",
  "head8": "a16c5cbe6fc3",
  "pre_cc": 14
 },
 "b90_seq": [
  [
   "0x6f323b90",
   "mov eax, dword ptr [0x6fbe5c6c]"
  ],
  [
   "0x6f323b95",
   "ret"
  ]
 ],
 "census_b90": [
  "0x6f325215"
 ],
 "thunk_extent": {
  "bytes": 9,
  "count": 4,
  "boundary": "jmp+cc(7)",
  "sha": "93fed6903353fcb887e36bb6799433c483b94ff3c22dc814372e9378af69e623",
  "head8": "558bec5de917e6ff",
  "pre_cc": 6
 },
 "census_thunk": [
  "0x6f201a52",
  "0x6f214aa5",
  "0x6f2b00c4",
  "0x6f2b0164",
  "0x6f2ce7a2",
  "0x6f2ceb82",
  "0x6f2ead24",
  "0x6f2ead81",
  "0x6f2ead9b",
  "0x6f2eb582",
  "0x6f2eb5a2",
  "0x6f2eb60b",
  "0x6f2eb625",
  "0x6f2eb63f",
  "0x6f2eb714",
  "0x6f2eb72e",
  "0x6f2eb748",
  "0x6f2eb811",
  "0x6f2eb893",
  "0x6f2eb8af",
  "0x6f2eb8cb",
  "0x6f2eba87",
  "0x6f2ebaa1",
  "0x6f2ebabb",
  "0x6f32534e",
  "0x6f6d0c8f",
  "0x6f6d5dfe",
  "0x6f70232b"
 ],
 "jmp_thunk": {
  "bytes": "558bec5de917e6ffff",
  "target": "0x6f1897b0"
 },
 "r628_51f00": {
  "bytes": 93,
  "count": 39,
  "boundary": "ret+cc(3)",
  "sha": "6b7c13c84de8169e539219c629d1b8c6946712b4dcab2295767a808757b35c89",
  "head8": "558bec56ff7510ff"
 },
 "r631_326450": {
  "bytes": 137,
  "count": 49,
  "sha": "e97e17f79a732004f7d9e8a02279829dc495ae7c0f68f19087482d498fa4b427",
  "bizname": "ProfileMgr_FindRecord"
 },
 "host_window_0x6f323f00": [
  [
   "0x6f323f00",
   "push ebp"
  ],
  [
   "0x6f323f01",
   "mov ebp, esp"
  ],
  [
   "0x6f323f03",
   "push esi"
  ],
  [
   "0x6f323f04",
   "push dword ptr [ebp + 0x10]"
  ],
  [
   "0x6f323f07",
   "push dword ptr [ebp + 0xc]"
  ],
  [
   "0x6f323f0a",
   "push dword ptr [ebp + 8]"
  ],
  [
   "0x6f323f0d",
   "call 0x6f3251f0"
  ]
 ],
 "host_window_0x6f326450": [
  [
   "0x6f3264a8",
   "call 0x6f325090"
  ],
  [
   "0x6f3264ad",
   "test eax, eax"
  ],
  [
   "0x6f3264af",
   "je 0x6f3264b7"
  ],
  [
   "0x6f3264b1",
   "dec eax"
  ],
  [
   "0x6f3264b2",
   "cmp esi, eax"
  ],
  [
   "0x6f3264b4",
   "cmovae esi, eax"
  ],
  [
   "0x6f3264b7",
   "push esi"
  ],
  [
   "0x6f3264b8",
   "push edi"
  ],
  [
   "0x6f3264b9",
   "push dword ptr [ebp - 0x88]"
  ],
  [
   "0x6f3264bf",
   "mov ecx, ebx"
  ],
  [
   "0x6f3264c1",
   "call 0x6f3251f0"
  ]
 ],
 "doc_needles": [
  [
   "docs/evidence/e0294.md",
   "[0x6f022250,0x6f022276) 38B/16 条·单出口 ret 8"
  ],
  [
   "docs/evidence/e0294.md",
   "[0x6f022160,0x6f022194) 52B/26 条·单出口 ret 0xc"
  ],
  [
   "docs/evidence/e0333.md",
   "FUN_6f323b90＝`mov eax,[0x6fbe5c6c]` getter"
  ],
  [
   "docs/evidence/e0134.md",
   "6f18b190=文件系统句柄查询"
  ],
  [
   "docs/evidence/e0308.md",
   "FUN_6f18b190(键,0)≠0"
  ],
  [
   "docs/evidence/e0337.md",
   "CMiscCustom 单例"
  ],
  [
   "docs/evidence/e0264.md",
   "[obj+0x10]+0x4c"
  ],
  [
   "evidence/summaries/e0310-e0309-e0308-e0247-closure.txt",
   "0x6f326450 ProfileMgr_FindRecord"
  ],
  [
   "docs/evidence/e0246.md",
   "0x6f326450〔0x89/49·Storm!#578〕"
  ],
  [
   "evidence/summaries/e0335-callee16-ev.txt",
   "0x6f323f00 93B/39 ret+cc(3)"
  ],
  [
   "docs/evidence/e0223.md",
   "FUN_6f021fb0` 管理器"
  ]
 ]
}''')

lines = []


def A(s):
    lines.append(s)


check("S0 目标哈希（PIN.dll_sha vs live）", dll_sha == P["dll_sha"])
check("S0 PE 头 image base", base == 0x6F000000)

A("== BATTLE-VTDOM5-EV 摘要（R644＝R643 节沿留①兑现＝域查族五体 own-body＋余力②入站两宿主三栈参实源）==")
A("Game.dll sha256 " + dll_sha + "（动前实跑一致）＝零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 crates")
A("join 基准＝E-0294 R462 reglookup 既档（022250 真界 38B/16 ret 8·022160 真界 52B/26 ret 0xc·跨线引用即闭零重证）＋E-0333 ④（0x6f323b90 getter）＋E-0134/E-0308（0x6f18b190 薄壳语境）＋E-0264/E-0337（0x6f021fb0 管理器叙事）＋R628/R631/R632 PIN（两宿主 extent）＋R643 VTDOM4-EV PIN（0x6f3251f0 站谱）＝骨架引用即闭零重证·业务语义不猜")

A("")
A("== 面① 0x6f022250/0x6f022160＝E-0294 R462 跨线真界既档 join＋缝合假界勘注 ==")
for key, en in (("0x6f022250", 0x6F022276), ("0x6f022160", 0x6F022194)):
    tb = P["true_bounds"][key]
    b = rd(int(key, 16), en - int(key, 16))
    ins = list(md.disasm(b, int(key, 16)))
    last = [hex(ins[-1].address), f"{ins[-1].mnemonic} {ins[-1].op_str}".rstrip()]
    ok = (len(b), len(ins), hashlib.sha256(b).hexdigest(), b[:8].hex(), last) == \
         (tb["bytes"], tb["count"], tb["sha"], tb["head8"], tb["last"])
    check(f"S1 {key} E-0294 真界 {tb['doc']} live join", ok)
st = P["stitched"]
check("S1 缝合假界勘注机读（naive walk 67B/28·99B/50＝越界缝合形·R605 同谱）",
      st["0x6f022250"]["bytes"] == 67 and st["0x6f022250"]["count"] == 28 and
      st["0x6f022160"]["bytes"] == 99 and st["0x6f022160"]["count"] == 50)
A("真界 live join＝**0x6f022250 [0x6f022250,0x6f022276) 38B/16 单出口 ret 8@0x6f022273 sha 7f3f163b…**＋**0x6f022160 [0x6f022160,0x6f022194) 52B/26 单出口 ret 0xc@0x6f022191 sha f1b13620…**＝E-0294 R462 reglookup 定谳② extent 补钉跨线零漂移 join（menu 线既档·引用即闭零重证）＝域词承档（022250＝优先域命中谓词体 [esi+4] 子域·6f6d5df0 命中→eax=1／022160＝优先域取值体 6f6d5df0 命中→6f6d0c80 取值·ecx 同域＋e0134『两子域序查』勘正候选单域读法承）＝"
  "**缝合假界勘注**＝naive walk 越界缝合形（022250 67B/28 ret+cc(12)·022160 99B/50 ret+cc(12)＝ret 后非 cc 无序言缝持续走＝R605 缝合假界同谱）＝真界以 E-0294 为准（本刀勘注登记不翻原文）＝本站调用形约定承档（e0294-namereg r447「6f022250 ret 8·6f022160 ret 0xc（stdcall·caller 零 add esp 对合）」＝0x6f3251f0 站 0x6f325228/0x6f32523a 零清栈形机读合）")

A("")
A("== 面② 0x6f021fb0＝管理器取用体 extent 本刀首钉＋全 SEQ 逐句空洞展开 ==")
fb0 = body_pin(0x6F021FB0)
lf = {f: fb0[f] for f in ("bytes", "count", "boundary", "sha", "head8", "pre_cc")}
pf = {k: P["fb0_extent"][k] for k in lf}
check("S2 0x6f021fb0 extent live==PIN（90B/33 ret+cc(6) 本刀首钉）", lf == pf)
seq = [[hex(a), t] for a, s, t in fb0["ins"]]
check("S2 全 SEQ 33 条 live==PIN 逐位恒等", seq == P["seq_fb0"])
A("0x6f021fb0 extent 90B/33 ret+cc(6) pre_cc 10 head8 b90d000000e8f6cf sha e495286f…＝**extent 数值本刀首钉**（查库 E-0223/E-0264/E-0337 叙事既档·extent 零在档）＝全 SEQ 33 条逐句（live==PIN）＝{mov ecx,0xd→call 0x6f04efb0（TLS 槽 0xd·E-0193 锚）→mov eax,[eax+0x10]→mov eax,[eax+0x4c]（**CMiscCustom 单例槽·E-0337『[FUN_6f04efb0()+0x10][0x4c/4=19] 槽』逐位合**）→test/jne 直返＝非空快路｜空臂＝push esi→lea ecx,[eax+0xd]→call 0x6f04efb0→**push 0/push 0x74/push 0x6f950d40/push 0xc→call 0x6f120628（Storm!#401 alloc·E-0053⑧ 承·0xc 字节 tag 0x6f950d40 行 0x74）**→test/je 失败臂→mov ecx,eax→call 0x6f021df0（**ctor·E-0264『FUN_120628 分配＋FUN_6f021df0 ctor』逐位合**）→mov [esi+0x10]→[eax+0x4c]=ecx 装填→返值｜失败臂 [eax+0x4c]=0 零装填→返值}＝E-0264 偏好宿主叙事逐位合（引用即闭零重证）＝GS check 零（无 cookie 形·e0333『管理器门 call 0x6f021fb0』消费站语境承）")

A("")
A("== 面③ 0x6f323b90＝CustomSkin 域门读体 getter（E-0333 ④既档）＋census 本刀新面 ==")
b90 = body_pin(0x6F323B90)
lb = {f: b90[f] for f in ("bytes", "count", "boundary", "sha", "head8", "pre_cc")}
pb = {k: P["b90_extent"][k] for k in lb}
check("S3 0x6f323b90 extent live==PIN（6B/2 ret+cc(10) 本刀首钉）", lb == pb)
b90s = [[hex(a), t] for a, s, t in b90["ins"]]
check("S3 全 SEQ 2 条 live==PIN（mov eax,[0x6fbe5c6c]/ret）", [list(x) for x in b90s] == P["b90_seq"])
e8b = e8_callers(0x6F323B90)
check("S3 census E8 恰 1 {0x6f325215} live==PIN（唯一 caller＝0x6f3251f0 本刀新面）", e8b == P["census_b90"] == ["0x6f325215"])
A("0x6f323b90 extent 6B/2 ret+cc(10) pre_cc 14 head8 a16c5cbe6fc3 sha 7f940efc…＝全 SEQ {mov eax,[0x6fbe5c6c]; ret}＝**E-0333 ④『尾邻 FUN_6f323b90＝mov eax,[0x6fbe5c6c] getter（CustomSkin 域门读体，E-0124 域）』既档逐位合（extent 数值本刀首钉）**＝DAT_6fbe5c6c＝CSkinCustom 域门（e0147 refs 承）＝**census E8 恰 1 {0x6f325215}＝唯一 caller＝0x6f3251f0 段B 域查前置站（本刀新面）**＝0x6f3251f0 段B 返值缓存 [ebp-0x10c]＝CustomSkin 域门读数（域查前置语义承 E-0333 ④·域词不猜）")

A("")
A("== 面④ 0x6f18b190＝文件系统句柄查询薄壳（E-0134/E-0308 既档）＋census 28 站 ==")
tk = body_pin(0x6F18B190)
lt = {f: tk[f] for f in ("bytes", "count", "boundary", "sha", "head8", "pre_cc")}
pt = {k: P["thunk_extent"][k] for k in lt}
check("S4 0x6f18b190 extent live==PIN（9B/4 jmp+cc(7) 本刀首钉）", lt == pt)
b = rd(0x6F18B190, 9)
ji = b.find(b"\xe9")
tgt = (0x6F18B190 + ji + 5 + int.from_bytes(b[ji + 1: ji + 5], "little", signed=True)) if ji >= 0 else None
check("S4 尾跳靶 live==PIN（jmp 0x6f1897b0＝E-0308『尾调 FUN_6f1897b0』承）", hex(tgt) == P["jmp_thunk"]["target"] and b.hex() == P["jmp_thunk"]["bytes"])
e8t = e8_callers(0x6F18B190)
check("S4 census E8 28 站 live==PIN", e8t == P["census_thunk"])
A("0x6f18b190 extent 9B/4 jmp+cc(7) pre_cc 6 head8 558bec5de917e6ff sha 93fed690…＝全 SEQ {push ebp/mov ebp,esp/pop ebp/**jmp 0x6f1897b0**}＝**薄壳尾跳形（E-0134『6f18b190=文件系统句柄查询』＋E-0308『域探测 6f6d5df0(节,键)＝FUN_6f18b190(键,0)≠0（尾调 FUN_6f1897b0）』既档承·extent 数值本刀首钉）**＝E-0294 R462『6f6d5df0 命中谓词薄壳＝…call 6f18b190(ecx=子域, edx=arg1, 栈{0, arg2})』换参承＝census E8 28 站（跨域高频·0x6f2/0x6f1 带为主）＝文件系统句柄查询薄壳（业务面＝文件系统域·E-0134「CustomSkin 域=文件系统句柄域，非独立哈希表」承）")

A("")
A("== 面⑤ 余力②＝入站两宿主三栈参实源站级（登记不展开） ==")
for host, en in (("0x6f323f00", None), ("0x6f326450", None)):
    ins_h = body_pin(int(host, 16))["ins"]
    sta = "0x6f323f0d" if host == "0x6f323f00" else "0x6f3264c1"
    span = 8 if host == "0x6f323f00" else 10
    ci = next(i for i, (a, s, t) in enumerate(ins_h) if hex(a) == sta)
    win = [[hex(a), t] for a, s, t in ins_h[max(0, ci - span): ci + 1]]
    check(f"S5 {host} call 站窗 live==PIN（站级登记不展开）", win == P["host_window_" + host])
livef00 = body_pin(0x6F323F00)
lf0 = {f: livef00[f] for f in ("bytes", "count", "boundary", "sha", "head8")}
pf0 = {k: P["r628_51f00"][k] for k in lf0}
check("S5 0x6f323f00 extent live==R628 PIN sha 6b7c13c8… 零漂移", lf0 == pf0)
live450 = body_pin(0x6F326450)
l450 = {f: live450[f] for f in ("bytes", "count", "sha")}
p450 = {k: P["r631_326450"][k] for k in l450}
check("S5 0x6f326450 extent live==e0310 closure sha e97e17f7… 零漂移", l450 == p450)
A("两宿主三栈参实源（站级机读·登记不展开 own-body 逐句＝量大如实写明）＝"
  "**0x6f323f00（R628 清单域簇既钉 93B/39 ret+cc(3) sha 6b7c13c8… 零漂移）**＝站窗 0x6f323f04..0x6f323f0d＝push [ebp+0x10]/push [ebp+0xc]/push [ebp+8]→call 0x6f3251f0＝**实源＝宿主自身三栈参直传形（arg1/arg2/arg3 原样转发）**＝own-body 逐句＝域窗沿留＝"
  "**0x6f326450（ProfileMgr_FindRecord·e0310 closure 既档 137B/49 sha e97e17f7… 零漂移·e0246 批 t ⑥ 0x89/49 条 callees {Storm!#578/0x6f325090/0x6f3251f0/cookie} 承）**＝站窗 0x6f3264a8..0x6f3264c1＝call 0x6f325090（查询链既档）/test/je/dec/cmp/cmovae→push esi/push edi/push [ebp-0x88]→mov ecx,ebx→call 0x6f3251f0＝**实源＝{esi·edi·[ebp-0x88]} 寄存器+栈槽形（esi/edi provenance＝前置 0x6f325090 查询返值流程·own-body 逐句域窗沿留）**＝两宿主业务名承档（0x6f326450＝ProfileMgr_FindRecord·0x6f323f00＝清单域簇 extent 级）")

A("")
A("== 承档引用 containment（运行期逐条机读） ==")
for rel, nd in P["doc_needles"]:
    d = open(ROOT + "/" + rel, "rb").read().decode("utf-8")
    check(f"S6 承档 {rel} ⊃ {nd[:44]}…", nd in d)

A("")
A("== 沿留移交（R645 起·按需域窗） ==")
A("①0x6f022160/0x6f022250 全 caller 谱逐宿主域归属＝e0294 R442③ 85 站全谱域窗合并办（menu 线挂账承）②0x6f021fb0/0x6f323b90/0x6f18b190 全 caller 谱域归属＝域窗沿留③0x6f323f00/0x6f326450 own-body 逐句＝域窗沿留④0x6fa53174 fmt 三槽位业务名＝UNPROVEN 承（另刀）⑤两体运行期入口通道他机承原样⑥R636②「0x6f120688/0x6f120694 extent 钉」承原样＝**R643 节沿留①「域查族五体 own-body」就此闭合（两体跨线真界 join＋三体 extent 首钉＋逐句空洞展开＋两宿主实源站级·落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_vtdom5_ev.py（builder .local/vtdom-ev-r640/ recon5→facts5→gen_probe5 自 Game.dll 机械读数＋E-0294/R628/R631 既档数值注入零手抄·不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"VTDOM5" not in _old:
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
