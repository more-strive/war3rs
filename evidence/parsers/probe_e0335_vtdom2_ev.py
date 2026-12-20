# -*- coding: utf-8 -*-
"""BATTLE-VTDOM2-EV 探针：R641＝R640 节沿留移交①兑现＝R637③ 域词面三项定谳（R641·零桥 capstone＋PE 直读·零新 REA job）。
面① shl 0xa 步长定谳＝0x400 字节槽步长址算术（站 0x6f6d093e＋臂序 live join）
面② 0x6fbb2c40 断言基定谳＝WEUStringListEntry RTTI/TD 名串＝Storm!#403 释放标签（断形四参 live 对拍）
面③ 0x6fa53174 串域定谳＝Storm!578 fmt 串 '%s_%s_%02d'（live 机读·档上 UNPROVEN 前态承）＋邻串 0x6fa5316c='[%s]%s' 既档 join
面④ 互引面＝0x6f6d0830 extent/callee 谱 live join（R637 PIN 零漂移）＋thunk 0x6f120634=Ordinal_501
面⑤ 承档引用 containment（E-0300/E-0249/E-0281/E-0213/render-sdbhost4/R636 面一）
PIN 由 builder 自 Game.dll 机械读数＋R637/R636 PIN ast 提取注入（.local/vtdom-ev-r640/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_vtdom2_ev.py [--write|--check]
"""
import hashlib
import json
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/" + "evidence/summaries/e0335-vtdom2-ev.txt"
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


P = json.loads(r'''{
 "dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
 "r637_body": {
  "bytes": 359,
  "count": 94,
  "boundary": "ret+cc(9)",
  "sha": "5160c7608a135ac71ce13621d702d4a24de5f084a1b2054785167f49f35bc32c",
  "head8": "558bec6aff68fb0f",
  "pre_cc": 6
 },
 "r636_body": {
  "bytes": 234,
  "boundary": "ret+cc(6)",
  "sha": "879d2fd0171b9a90a5c33446a3e91a33d5f794cf0d569765491db44d3e364782",
  "head8": "558bec81ec100100"
 },
 "shl": [
  [
   "0x6f6d093e",
   "shl esi, 0xa"
  ]
 ],
 "calls": [
  [
   "0x6f6d08ad",
   "call 0x6f6cc5e0"
  ],
  [
   "0x6f6d08c5",
   "call dword ptr [eax + 8]"
  ],
  [
   "0x6f6d08ca",
   "call 0x6f6de410"
  ],
  [
   "0x6f6d08ed",
   "call 0x6f6d02f0"
  ],
  [
   "0x6f6d0936",
   "call 0x6f7057e0"
  ],
  [
   "0x6f6d0949",
   "call 0x6f120634"
  ],
  [
   "0x6f6d0962",
   "call 0x6f1205ce"
  ],
  [
   "0x6f6d0974",
   "call 0x6f6d02f0"
  ],
  [
   "0x6f6d098c",
   "call 0x6f771125"
  ]
 ],
 "relwin": {
  "va0": "0x6f6d0958",
  "hex": "6a006afe68402cbb6f50e867fca4ffeb10ff75",
  "call": "0x6f6d0962",
  "tgt": "0x6f1205ce"
 },
 "str_b2c40": {
  "va": "0x6fbb2c40",
  "hex": "2e3f4155574555537472696e674c697374456e7472794040",
  "text": ".?AUWEUStringListEntry@@",
  "len": 24
 },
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
 "thunk_634": {
  "hex": "ff2580e6946f",
  "iat": "0x6f94e680",
  "ff25": true
 },
 "r636_fmt": {
  "needle_hits": [
   "0x6f6d0768"
  ],
  "live740_join": true,
  "body": {
   "bytes": 234,
   "boundary": "ret+cc(6)",
   "sha": "879d2fd0171b9a90a5c33446a3e91a33d5f794cf0d569765491db44d3e364782",
   "head8": "558bec81ec100100"
  }
 },
 "doc_needles": [
  [
   "docs/evidence/e0300.md",
   "0x400 槽步长（shl 0xa）"
  ],
  [
   "docs/evidence/e0300.md",
   "'.?AUWEUStringListEntry@@'@0x6fbb2c40"
  ],
  [
   "evidence/summaries/render-sdbhost4-ev.txt",
   "WEUStringListEntry RTTI 名＝Storm!403 释放标签"
  ],
  [
   "evidence/summaries/render-sdbhost4-ev.txt",
   "0x6fa5316c=b'[%s]%s'"
  ],
  [
   "docs/evidence/e0249.md",
   "FUN_6f6d02f0"
  ],
  [
   "docs/evidence/e0249.md",
   "串值→Ordinal_501 拷 buf"
  ],
  [
   "evidence/summaries/e0281-oecal-ev.txt",
   "FUN_6f6d0830 带查"
  ],
  [
   "docs/evidence/e0213.md",
   "0x6f120634＝jmp [0x6f94e680]＝Storm.dll!Ordinal_501"
  ],
  [
   "docs/evidence/e0335.md",
   "0x6fa53174 .rdata 串指针"
  ],
  [
   "docs/evidence/e0335.md",
   "shl esi,0xa（×1024 步长址算术站 0x6f6d093e）"
  ],
  [
   "docs/evidence/e0300.md",
   "逗号分词 0x400 槽串列表构造器"
  ]
 ]
}''')

lines = []


def A(s):
    lines.append(s)


check("S0 目标哈希（PIN.dll_sha vs live）", dll_sha == P["dll_sha"])
check("S0 PE 头 image base", base == 0x6F000000)

A("== BATTLE-VTDOM2-EV 摘要（R641＝R640 节沿留移交①兑现＝R637③ 域词面三项定谳＝域词窗世系接替窗续做）==")
A("Game.dll sha256 " + dll_sha + "（动前实跑一致）＝零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 crates")
A("join 基准＝R637 DOMTAIL3-EV PIN（0x6f6d0830 extent 机读提取零手抄）＋R636 TAIL740-EV PIN（0x6f6d0740 body 四字段）＋承档族（E-0300「0x400 槽步长（shl 0xa）」/「'.?AUWEUStringListEntry@@'@0x6fbb2c40 释放站」·E-0249「FUN_6f6d02f0 串值→Ordinal_501 拷 buf」·E-0281 OECALE「FUN_6f6d0830 带查」·E-0213 增补三 R403「0x6f120634＝Ordinal_501」·render-sdbhost4「0x6fbb2c40 Storm!403 释放标签」/「0x6fa5316c='[%s]%s'」·R636 面一六参形）＝骨架引用即闭零重证·域词不猜")

A("")
A("== 面① shl 0xa 步长定谳＝0x400 字节槽步长址算术 ==")
live = body_pin(0x6F6D0830)
ins = live["ins"]
shl = [[hex(a), t] for a, s, t in ins if t.startswith("shl") and ", 0xa" in t]
check("S1 shl 站谱 live==PIN（0x6f6d093e 'shl esi, 0xa'）", shl == P["shl"])
seq_txts = [t for a, s, t in ins]
seq_at = {hex(a): t for a, s, t in ins}
arm = [seq_at.get(h) for h in ("0x6f6d0936", "0x6f6d093b", "0x6f6d093e", "0x6f6d0941", "0x6f6d0947", "0x6f6d0948", "0x6f6d0949")]
arm_ok = arm == ["call 0x6f7057e0", "push dword ptr [ebp + 0x14]", "shl esi, 0xa",
                 "add esi, dword ptr [ebp - 0x42c]", "push esi", "push ebx", "call 0x6f120634"]
check("S1 -1 臂七站序 live 对拍（0x6f7057e0→push arg→shl→add→push esi/ebx→call 0x6f120634）", arm_ok)
A("站 0x6f6d093e 'shl esi, 0xa'（live==PIN）＝esi×0x400＝**0x400 字节槽步长址算术**＝E-0300「0x400 栈缓冲→逐字节环 cl==','（0x2c）分段→0x400 槽步长（shl 0xa）Storm!501 拷贝」0x6f7057e0 逗号分词 0x400 槽串列表构造器既档形同款算术承＝本臂序 live 对拍全符＝call 0x6f7057e0（站 0x6f6d0936·E-0300 既档 own-body join）→push [ebp+0x14]→shl esi,0xa→add esi,[ebp-0x42c]→push esi/push ebx→call 0x6f120634（站 0x6f6d0949·Storm!501 串拷贝）＝R637「×1024 步长址算术」读法精化＝**0x400 槽步长址算术（域词承档·非泛指倍乘）**")

A("")
A("== 面② 0x6fbb2c40 断言基定谳＝WEUStringListEntry RTTI/TD 名串＝Storm!#403 释放标签 ==")
bodybytes = rd(0x6F6D0830, live["bytes"])
core = bytes.fromhex(P["relwin"]["hex"][:26])
full = bytes.fromhex(P["relwin"]["hex"])
idxs = []
pos = 0
while True:
    i = bodybytes.find(full, pos)
    if i < 0:
        break
    idxs.append(i)
    pos = i + 1
okr = len(idxs) == 1 and hex(0x6F6D0830 + idxs[0]) == P["relwin"]["va0"]
check("S2 断形窗 live==PIN（13B 6a006afe68402cbb6f50＋call/tgt）", okr)
raw = rd(0x6FBB2C40, 128)
z = raw.find(b"\x00")
s = raw[:z]
check("S3 0x6fbb2c40 live==PIN（'.?AUWEUStringListEntry@@'）", s.hex() == P["str_b2c40"]["hex"] and s.decode("latin-1") == ".?AUWEUStringListEntry@@")
A("live 字节读 0x6fbb2c40＝'.?AUWEUStringListEntry@@'（live==PIN·render-sdbhost4 D5c「0x6fbb2c40=b'.?AUWEUStringListEntry@@'（WEUStringListEntry RTTI 名＝Storm!403 释放标签·miss 臂 push -2）」机读既档承＋E-0300「'.?AUWEUStringListEntry@@'@0x6fbb2c40 释放站 0x6f6c67d2」承）＝体③ 断形 live==PIN＝站 0x6f6d0962（va0 0x6f6d0958）13B 形 6a006afe68402cbb6f50＝push 0/push -2/push 0x6fbb2c40/push eax→call 0x6f1205ce＝**Storm!#403 debug-free 四参形 (ptr, tag 串 '.?AUWEUStringListEntry@@', −2, 0)**（E-0300 R218「Storm!#403 debug-free 四参形 (ptr, szFileName, line…)」同谱承）＝R637「断言域」读法精化＝**Storm!#403 释放类型标签（WEUStringListEntry 条目释放）·非断言码**")

A("")
A("== 面③ 0x6fa53174 串域定谳＝Storm!578 fmt 串 '%s_%s_%02d'（档上 UNPROVEN 前态承→live 机读定谳） ==")
raw2 = rd(0x6FA53174, 128)
z2 = raw2.find(b"\x00")
s2 = raw2[:z2]
check("S4 0x6fa53174 live==PIN（'%s_%s_%02d'）", s2.hex() == P["str_a53174"]["hex"] and s2.decode("latin-1") == "%s_%s_%02d")
raw3 = rd(0x6FA5316C, 128)
z3 = raw3.find(b"\x00")
s3 = raw3[:z3]
check("S4 邻串 0x6fa5316c live==PIN（'[%s]%s'）", s3.hex() == P["str_a5316c"]["hex"] and s3.decode("latin-1") == "[%s]%s")
A("live 字节读 0x6fa53174＝'%s_%s_%02d'（live==PIN·档上前态＝e0335-tail740-ev「0x6fa53174·0x6f9518fc 串指针内容 UNPROVEN 不猜」承·0x6f9518fc 半边已由 R640 VTDOM-EV 闭合）→本刀 live 机读定谳＝**R636 六参 Storm 串调用（0x6f6d0740 面一）的 Storm!578（0x6f1205d4·E-0053⑧/E-0300 既档）有界格式化 fmt＝'%s_%s_%02d'（两 %s＋两位零填充十进制序号·fmt 形机读）**＝fmt push 站 0x6f6d0768 live join（R636 六参形承）＝邻串 join＝0x6fa5316c＝'[%s]%s'（live==PIN＝render-sdbhost4 D5c 机读既档承·Storm!578 fmt 串带邻域恒等·E-0300 cfc90 拼名同带）")

A("")
A("== 面④ 互引面＝0x6f6d0830 extent/callee 谱 live join（R637 PIN 零漂移）＋thunk 0x6f120634 ==")
lb = {f: live[f] for f in ("bytes", "count", "boundary", "sha", "head8", "pre_cc")}
pb = {f: P["r637_body"][f] for f in ("bytes", "count", "boundary", "sha", "head8", "pre_cc")}
check("S5 0x6f6d0830 extent live==R637 PIN 零漂移", lb == pb)
calls = [[hex(a), t] for a, s, t in ins if t.startswith("call ")]
check("S5 直/间接 call 9 站谱 live==PIN", calls == P["calls"])
b = rd(0x6F120634, 6)
imm = int.from_bytes(b[2:6], "little")
check("S6 thunk 0x6f120634 FF25 jmp [0x6f94e680] live 对拍", b[0:2] == b"\xff\x25" and b.hex() == P["thunk_634"]["hex"] and hex(imm) == P["thunk_634"]["iat"])
live740 = body_pin(0x6F6D0740)
j740 = {f: live740[f] for f in ("bytes", "boundary", "sha", "head8")} == {f: P["r636_body"][f] for f in ("bytes", "boundary", "sha", "head8")}
bb740 = rd(0x6F6D0740, live740["bytes"])
fmt_hits = []
pos = 0
fneed = b"\x68" + struct.pack("<I", 0x6FA53174)
while True:
    i = bb740.find(fneed, pos)
    if i < 0:
        break
    fmt_hits.append(hex(0x6F6D0740 + i))
    pos = i + 1
check("S7 0x6f6d0740 extent live==R636 PIN（4 字段）＋fmt push 站 0x6f6d0768", j740 and fmt_hits == P["r636_fmt"]["needle_hits"])
A("0x6f6d0830 extent live==R637 PIN 零漂移（359B/94 ret+cc(9) pre_cc 6 head8 558bec6aff68fb0f sha 5160c760…）＝直/间接 call 9 站谱 live==PIN＝{0x6f6cc5e0@0x6f6d08ad（R637 新登记面承）/vt slot2 间接 call dword ptr [eax + 8]@0x6f6d08c5/0x6f6de410@0x6f6d08ca（E-0340 字段槽号承）/0x6f6d02f0 双站@0x6f6d08ed·0x6f6d0974（E-0249「串值→Ordinal_501 拷 buf」承）/0x6f7057e0@0x6f6d0936（E-0300 逗号分词构造器承）/0x6f120634@0x6f6d0949（Storm!501）/0x6f1205ce@0x6f6d0962（#403）/0x6f771125@0x6f6d098c（GS check·crates FN_GS_CHECK 单源 join）}＝thunk 0x6f120634＝FF25 jmp [0x6f94e680]＝**Storm.dll!Ordinal_501**（live==PIN＝E-0213 增补三 R403 thunk① 承）＝0x6f6d0740 extent live==R636 PIN（234B ret+cc(6) sha 879d2fd0…）＋fmt push 站 0x6f6d0768＝**R637 体③「SEH 大栈帧双路径 Storm 缓冲读出器」callee 全既档零新钉维持＝E-0281 OECALE「FUN_6f6d0830 带查」既档业务名承（OE/WE 查询原语族）**")

A("")
A("== 承档引用 containment（运行期逐条机读） ==")
for rel, nd in P["doc_needles"]:
    d = open(ROOT + "/" + rel, "rb").read().decode("utf-8")
    check(f"S8 承档 {rel} ⊃ {nd[:44]}…", nd in d)

A("")
A("== 沿留移交（R642 起·按需域窗） ==")
A("①两体运行期入口通道他机承原样②R636②「0x6f120688/0x6f120694 extent 钉」承原样③0x6fa53174 '%s_%s_%02d' 的 caller 侧实参谱与拼名业务面＝域词窗沿留（fmt 三槽位业务名不猜·另刀）＝**R640 节沿留移交①「R637③ shl 0xa 步长/0x6fbb2c40 断言基/0x6fa53174 串域」就此闭合（三项承档/live 定谳·落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_vtdom2_ev.py（builder .local/vtdom-ev-r640/ recon2→facts2→gen_probe2 自 Game.dll 机械读数＋R637/R636 PIN ast 提取零手抄·不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"VTDOM2" not in _old:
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
