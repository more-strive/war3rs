# probe_e0296_bngate.py v1 — E-0296 BN 可用门提取器族（w31 取证窗）
# 任务：对 5 份 e0296 raw + e0190 在库 raw 做机械断言：
#   ① FUN_6f029ab0 门胶水 asm 尾段（rec+0x20/出参 A==0x13/SETZ→EAX）与伪码门形；
#   ② FUN_6f0545c0 外壳（0x34 次 bignum 累加+三出参）；
#   ③ FUN_6f054450 值表数字化（%0x34 位置游走+v/5·v%5 基 5 对）；
#   ④ FUN_6f0544c0 大数乘加（肢×乘数+进位）；
#   ⑤ FUN_6f054770 GF 表走查（UNK_6f956210+0x1d0 起步进 0x10 子段）；
#   ⑥ FUN_6f054500 位洗牌（0x78 位循环+0xb/0x6d/0x62 索引游走）；
#   ⑦ 值表 256B 全量（25 有效字符→0..24+小写镜像，余 0xff）；
#   ⑧ GF 表 800B 读数与 0x1d0 子段首字节。
# 用法: python -X utf8 -I probe_e0296_bngate.py <输出摘要.txt>
import glob
import hashlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RAW_DIR = os.path.join(HERE, "..", "raw")

SUBJECT = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

checks = [0]
def ok(name, cond, detail=""):
    checks[0] += 1
    if not cond:
        print(f"FAIL {name} {detail}")
        raise SystemExit(1)
    print(f"PASS {name} {detail}")

_OUT = sys.argv[1] if len(sys.argv) > 1 else None
if _OUT:
    sys.stdout = open(_OUT, "w", encoding="utf-8", newline="\n")

def load_last(pattern):
    fs = sorted(glob.glob(os.path.join(RAW_DIR, pattern)))
    assert fs, pattern
    return json.load(open(fs[-1], encoding="utf-8"))

def load_exact(name):
    return json.load(open(os.path.join(RAW_DIR, name), encoding="utf-8"))

def nr_of(res):
    j = json.loads(res["result"]["content"][0]["text"])
    assert j["subject"]["digest"]["sha256"] == SUBJECT
    nr = j["normalized_result"]
    if isinstance(nr, str):
        nr = json.loads(nr)
    return nr

def pseudo(nr, va):
    items = []
    def walk(o):
        if isinstance(o, dict):
            if isinstance(o.get("pseudocode"), str):
                items.append(o)
            for v in o.values():
                walk(v)
        elif isinstance(o, list):
            for v in o:
                walk(v)
    walk(nr)
    for it in items:
        if str(it.get("address", "")).lower() == va:
            return it["pseudocode"]
    return None

def text_of(res):
    return json.loads(res["result"]["content"][0]["text"])["normalized_result"]

# ── ① 门胶水（e0296d asm + e0296c 伪码） ────────────────────────────
d = load_last("out-*-e0296d-bngate-asm-*.json")
asm = text_of(d["results"][1])
ok("① asm-rec2", "LEA ECX, [ECX + 0x20]" in asm, "提取输入=第二记录（基+0x20）")
ok("① asm-cmp13", "CMP dword ptr [EBP + -0x6c], 0x13" in asm, "出参 A==0x13")
ok("① asm-setz", "SETZ BL" in asm and "MOV EAX, EBX" in asm, "返回=(出参A==0x13)")
ok("① asm-outa", "LEA EDX, [EBP + -0x6c]" in asm, "EDX=出参 A 槽")

d = load_last("out-*-e0296c-bngatebody-*.json")
nr = nr_of(d["results"][1])
pg = pseudo(nr, "0x6f029ab0")
ok("① glue-load", pg is not None and "FUN_6f313340(local_78)" in pg, "记录装载")
ok("① glue-count", pg is not None and "local_68 != 2" in pg, "计数域==2 门")
ok("① glue-extract", pg is not None and "FUN_6f0545c0(local_74,local_20)" in pg, "提取调用")

# ── ② 外壳（e0190 5ur8 在库） ──────────────────────────────────────
d = load_exact("out-20261112060638-job-5ur8.json")
t = text_of(d["results"][0])
ok("② shell-loop", "iVar1 = 0x34;" in t, "52 字节累加循环")
ok("② shell-outs", "*in_EDX = local_4c >> 10" in t and "*param_1 = (local_4c & 0x3ff) << 0x10" in t,
   "三出参：A=top>>10/B=拼接/C=低 12B")

# ── ③④⑤⑥ 四原语（e0296a） ─────────────────────────────────────────
d = load_last("out-*-e0296a-bnextractor-*.json")
nr = nr_of(d["results"][1])
p4550 = pseudo(nr, "0x6f054450")
ok("③ digitize-pos", p4550 is not None and "(uVar5 + 0x7b5) % 0x34" in p4550, "位置游走 (pos+0x7b5)%52")
ok("③ digitize-base5", p4550 is not None and "bVar2 / 5" in p4550 and "bVar2 % 5" in p4550,
   "v/5·v%5 基 5 对写入")
ok("③ digitize-26", p4550 is not None and "uVar4 < 0x1a" in p4550, "26 字符输入")
ok("③ digitize-table", p4550 is not None and "DAT_6f9563f0" in p4550, "值表基址")

p44c0 = pseudo(nr, "0x6f0544c0")
ok("④ muladd", p44c0 is not None and "* (ulonglong)in_EDX + (ulonglong)param_3" in p44c0,
   "肢×乘数+进位（乘数=寄存参）")
ok("④ muladd-carry", p44c0 is not None and "(ulonglong)lVar2 >> 0x20" in p44c0, "进位=高 32 位")
ok("④ muladd-down", p44c0 is not None and "puVar3 = puVar3 + -1" in p44c0, "肢自顶向下")

p4770 = pseudo(nr, "0x6f054770")
ok("⑤ gf-table", p4770 is not None and "UNK_6f956210" in p4770, "GF 表基址")
ok("⑤ gf-subtables", p4770 is not None and "local_c = 0x1d0" in p4770 and "local_c + -0x10" in p4770,
   "0x1d0 起 0x10 步子段")
ok("⑤ gf-xor", p4770 is not None and "^" in p4770 and "0x1d" in p4770, "双查表 XOR 混合 30 轮")

p4500 = pseudo(nr, "0x6f054500")
ok("⑥ shuffle-120", p4500 is not None and "local_20 < 0x78" in p4500, "0x78=120 位循环")
ok("⑥ shuffle-walk", p4500 is not None and "uVar2 + 0xb" in p4500 and "uVar2 - 0x6d" in p4500
   and "uVar2 - 0x62" in p4500, "源索引游走 +0xb/−0x6d/−0x62")
ok("⑥ shuffle-src", p4500 is not None and "local_18[3 - (uVar2 >> 5)]" in p4500, "源=4 dword 窗")

# ── ⑦ 值表 256B（e0296e） ──────────────────────────────────────────
d = load_last("out-*-e0296e-valuetable-*.json")
nr = nr_of(d["results"][1])
hx = None
def find_hex(o):
    global hx
    if isinstance(o, dict):
        if "bytes_hex" in o:
            hx = o["bytes_hex"]
            return
        for v in o.values():
            find_hex(v)
    elif isinstance(o, list):
        for v in o:
            find_hex(v)
find_hex(nr)
b = bytes.fromhex(hx)
ok("⑦ valtab-len", len(b) == 256, "")
valid = {i: v for i, v in enumerate(b) if v != 0xFF}
exp = {}
upper = "246789BCDEFGHJKMNPRTVWXYZ"
for k, ch in enumerate(upper):
    exp[ord(ch)] = k
    exp[ord(ch.lower())] = k
ok("⑦ valtab-entries", valid == exp,
   f"25 大写+小写镜像（2→0..Z→24），共 {len(valid)} 项")

# ── ⑧ GF 表 800B（e0296b） ─────────────────────────────────────────
d = load_last("out-*-e0296b-keytables-*.json")
nr = nr_of(d["results"][2])
hx = None
find_hex(nr)
g = bytes.fromhex(hx)
ok("⑧ gf-len", len(g) == 800, "覆盖 0x2d0 需求（0x1d0+0x100）")
ok("⑧ gf-head", g[:8].hex() == "0904070f0d0a030b", "首 8 字节")
ok("⑧ gf-sub", g[0x1d0] != 0 or g[0x1d0 + 1] != 0, "0x1d0 子段在场")

# ── ⑨ 记录装载器（e0190 在库） ─────────────────────────────────────
t = text_of(d0 := load_exact("out-20261112060638-job-5ur8.json")["results"][3])
ok("⑨ store-append", "FUN_6f3135e0(iVar1 + 1)" in t and "iVar1 * 0x20 + in_ECX[2]" in t,
   "0x20 步追加+计数域")
ok("⑨ store-marker", '"sgubon"' in t, "标记串比较")
ok("⑨ store-reads", "FUN_6f3134d0(0x20,local_24)" in t and "FUN_6f3134d0(0x40,local_24)" in t,
   "0x20/0x40 两记录形")

# ── ⑩ asm 保真复核（e0296f） ──────────────────────────────────────
d = load_last("out-*-e0296f-shuffle-asm-*.json")
a500 = text_of(d["results"][1])
a5c0 = text_of(d["results"][2])
ok("⑩ asm-mult5", "MOV EDX, 0x5" in a5c0 and "LEA ECX, [EDX + -0x1]" in a5c0,
   "乘数=5+肢数=4 字面")
ok("⑩ asm-4limb", "MOV dword ptr [EBP + -0x48], 0x0" in a5c0 and "MOVQ qword ptr [EBP + -0x44]" in a5c0,
   "4 肢 16B 清零三写")
ok("⑩ asm-feed52", "MOV ESI, 0x34" in a5c0 and "DEC ESI" in a5c0, "倒序喂 digit[51]→[0]")
ok("⑩ asm-outa", "SHR EAX, 0xa" in a5c0, "outA=顶肢>>10")
ok("⑩ asm-shuffle-copy", "MOVDQU XMM0" in a500 and "MOVDQU xmmword ptr [EBP + -0x14]" in a500,
   "源窗 16B 全量拷贝")
ok("⑩ asm-shuffle-walk", "ADD EAX, 0xb" in a500 and "CMP EAX, 0x78" in a500 and "SUB EAX, 0x78" in a500,
   "活路径=(src+0xb)%0x78；0x6d/0x62 支死码")
ok("⑩ asm-shuffle-120", "CMP ESI, 0x78" in a500, "0x78 位循环")

print(f"\nTOTAL {checks[0]}/{checks[0]} PASS")
if _OUT:
    sys.stdout.close()
    sys.stdout = sys.__stdout__
    with open(_OUT, "rb") as fh:
        print("summary-sha256", hashlib.sha256(fh.read()).hexdigest())
