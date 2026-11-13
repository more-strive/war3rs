# e0209d17-probe-bodies.py v1 — E-0209 刀17：12 本类分发器 19 被调内层体·零桥机械面
#   消费 evidence/raw/out-*-e0209d17-a-armbodies-*.json（job：1 batch_decompile 19 体伪码
#   + 19 procedure_info 体域）+ Game.dll 字节直读（哈希门 e04d1716…）。
#   机械产出（逐体）：
#     ① 体长/体域（raw procedure_info body.total_bytes/ranges/basicblock_count）
#     ② 体字节 E8 候选表：体域内逐字节 E8 目标（.text 落点；操作数误中如实并存）
#     ③ e8_first_real：首条目标 ∈ 伪码 FUN 被调集 的 E8（offset,target）——测试锚
#     ④ this 读域/写域/参数读域/vt 虚调位移/FUN 被调集/int·float 常量（伪码文本机械正则）
#     ⑤ 伪码全文收录（摘要自足，不回读 raw 可复核）
#   byte 级扫描 + raw 消费，零新桥调用；确定性输出，python -I 双跑同哈希。
# 用法: python -I e0209d17-probe-bodies.py <安装根目录> <raw目录> <输出摘要.txt>
import glob
import hashlib
import json
import os
import re
import struct
import sys

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW_GLOB = "out-*-e0209d17-a-armbodies-*.json"

PATH = os.path.join(sys.argv[1] if len(sys.argv) > 1 else r"D:\code\GameCode\war3rs-wt17\testdata\WarcraftIIIFrozenThrone", "Game.dll")
RAWDIR = sys.argv[2] if len(sys.argv) > 2 else os.path.join(
    os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), "evidence", "raw")
OUT = sys.argv[3] if len(sys.argv) > 3 else os.path.join(
    os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))),
    "evidence", "summaries", "e0209d17-arm-bodies.txt")

# 19 体 →（分发器帧类名, 关联 case 事件码）——关联面源自既有档（e0209-hud-cases.txt
# 事实③ 8 体伪码/hudframes.rs slot3_dispatch 刀12 表），本脚本只带序不作断言对象。
BODIES = [
    (0x6F39ED80, "AllianceSlot", (0, 3)),
    (0x6F3A5820, "AllianceSlot", (1, 2)),
    (0x6F39F3A0, "ChatDialog", (0,)),
    (0x6F3A5780, "ChatDialog", (1,)),
    (0x6F3A5160, "ChatDialog", (2,)),
    (0x6F3A54D0, "ChatDialog", (3,)),
    (0x6F3A5B10, "CinematicPanel", (0,)),
    (0x6F39F8B0, "CinematicPanel", (1,)),
    (0x6F3A5190, "LogDialog", (0,)),
    (0x6F3A4A40, "QuestDialog", (0x1A00CA,)),
    (0x6F3A51C0, "QuestDialog", (8,)),
    (0x6F3A5230, "QuestDialog", (0x1A00C9,)),
    (0x6F3A1E50, "QuestDialog", (0x40060064,)),
    (0x6F39EFE0, "ScriptDialog", (0xF0103,)),   # 区间臂 [0xf0103,0xf010e] idx 派发
    (0x6F356E50, "ScriptDialog", (0xF0103,)),   # 同区间臂尾段（分发器顺序调用）
    (0x6F3AC090, "TimerDialog", (0x1A012D,)),
    (0x6F3C10B0, "Multiboard", (0x1A0387,)),
    (0x6F3C0FB0, "Multiboard", (0x1A0388,)),
    (0x6F3C1420, "Multiboard", (0x1A0389,)),
]

blob = open(PATH, "rb").read()
sha = hashlib.sha256(blob).hexdigest()
assert sha == GAME_DLL_SHA256, "Game.dll sha256 mismatch"

cands = sorted(glob.glob(os.path.join(RAWDIR, RAW_GLOB)))
assert cands, "raw 缺失: %s" % RAW_GLOB
raw = json.load(open(cands[0], encoding="utf-8"))
raw_name = os.path.basename(cands[0])


def u32(b, i):
    return struct.unpack_from("<I", b, i)[0]


def s32(b, i):
    return struct.unpack_from("<i", b, i)[0]


pe = struct.unpack_from("<I", blob, 0x3C)[0]
nsec = struct.unpack_from("<H", blob, pe + 6)[0]
opt = pe + 24
image_base = struct.unpack_from("<I", blob, opt + 28)[0]
sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]
secs = []
for i in range(nsec):
    off = sec_tab + i * 40
    name = blob[off:off + 8].rstrip(b"\0").decode("latin1")
    vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", blob, off + 8)
    secs.append((name, image_base + vaddr, vsize, raddr, rsize))


def where(v):
    for name, sva, vsz, ra, rs in secs:
        if sva <= v < sva + max(vsz, rs):
            return name
    return "?"


def read(va, n):
    for name, sva, vsz, ra, rs in secs:
        if sva <= va < sva + max(vsz, rs):
            lim = max(vsz, rs)
            n = min(n, sva + lim - va)
            return blob[ra + (va - sva): ra + (va - sva) + n]
    return None


# ── raw 消费 ──
pseudo = {}
extents = {}
nr0 = None
for r in raw["results"]:
    res = r.get("result")
    if not res:
        continue
    txt = res["content"][0]["text"]
    j = json.loads(txt)
    # 每份 raw 的 subject.digest 钉同哈希（raw 门）
    assert j["subject"]["digest"]["sha256"] == GAME_DLL_SHA256, "raw subject.digest 异常"
    nr = j["normalized_result"]
    if nr0 is None:
        nr0 = nr
    if "items" in nr:  # batch_decompile
        assert nr["succeeded"] == 19 and nr["failed"] == 0, "batch 未全成"
        for it in nr["items"]:
            pseudo[int(it["address"], 16)] = it["pseudocode"].replace("\r\n", "\n")
    elif "entrypoint" in nr:  # procedure_info
        extents[int(nr["entrypoint"], 16)] = nr

assert len(pseudo) == 19 and len(extents) == 19, "raw 体数 %d/%d" % (len(pseudo), len(extents))

L = []
A = L.append
A("# E-0209 刀17 对局 HUD 12 分发器 19 被调内层体·零桥机械面（e0209d17-probe-bodies.py v1）")
A("# Game.dll sha256=%s；raw=%s（batch 19/19 全成 + procedure_info 19/19）" % (sha, raw_name))
A("# 关联面（owner/evts）= 既有档事实③（e0209-hud-cases.txt）/刀12 slot3_dispatch 表；本脚本零定性只机械。")
A("")

THISH = re.compile(r"\*\(\w+ \*\)\((?:in_ECX) \+ (0x[0-9a-f]+|\d+)\)")
WRITEH = re.compile(r"\*\(\w+ \*\)\(in_ECX \+ (0x[0-9a-f]+|\d+)\)\s*=[^=]")
PARAMH = re.compile(r"\*\(\w+ \*\)\(param_1 \+ (0x[0-9a-f]+|\d+)\)")
VTCALL = re.compile(r"\*\*\(code \*\*\)\(\*in_ECX \+ (0x[0-9a-f]+)\)")
# 绑定帧虚调：(**(code **)(**(int **)(in_ECX + SLOT) + VTOFF))(...)
VTPAIR = re.compile(r"\(\*\*\(code \*\*\)\(\*\*\(int \*\*\)\(in_ECX \+ (0x[0-9a-f]+|\d+)\) \+ (0x[0-9a-f]+|\d+)\)\)\(")


def _num(m):
    return int(m, 16) if m.startswith("0x") else int(m)


def pairlist(ms):
    vals = sorted({(_num(a), _num(b)) for a, b in ms})
    return ", ".join("+0x%x→+0x%x" % p for p in vals)
FUNC = re.compile(r"FUN_([0-9a-f]{8})\(")
NUM = re.compile(r"(?<![\w])(-?(?:0x[0-9a-f]+|\d+\.\d+))(?![\w])")


def offlist(ms):
    vals = sorted({int(m, 16) if m.startswith("0x") else int(m) for m in ms})
    return ", ".join("0x%x" % v for v in vals)


for i, (va, owner, evts) in enumerate(BODIES):
    ext = extents[va]
    body = pseudo[va]
    rng = ext["body"]["ranges"][0]
    lo, hi = int(rng["start"], 16), int(rng["end"], 16)
    assert lo == va and ext["length"] == ext["body"]["total_bytes"], "extent 非连续/不一致"
    nbytes = read(va, ext["length"])
    assert nbytes is not None and len(nbytes) == ext["length"], "体字节读不全"
    A("== [%d] 0x%08x  owner=%s evts=%s ==" % (i, va, owner, ",".join("0x%x" % e for e in evts)))
    A("  body: len=%d end=0x%08x blocks=%d" % (ext["length"], hi, ext["basicblock_count"]))
    # ② 字节级 E8 候选表（含操作数误中——如实并存，测试只锚 ③）
    e8s = []
    for k in range(len(nbytes) - 4):
        if nbytes[k] == 0xE8:
            t = va + k + 5 + s32(nbytes, k + 1)
            e8s.append((k, t))
    funs_txt = set(int(m, 16) for m in FUNC.findall(body))
    e8_real = [(k, t) for k, t in e8s if t in funs_txt]
    A("  e8_candidates: %d（目标落 .text=%d）" % (
        len(e8s), sum(1 for _, t in e8s if where(t) == ".text")))
    if e8_real:
        k, t = e8_real[0]
        A("  e8_first_real: off=0x%x target=0x%08x" % (k, t))
    else:
        A("  e8_first_real: -（体无直调——如实记档）")
    A("  this_reads: %s" % (offlist(THISH.findall(body)) or "-"))
    A("  this_writes: %s" % (offlist(re.findall(WRITEH, body)) or "-"))
    A("  param_reads: %s" % (offlist(PARAMH.findall(body)) or "-"))
    A("  vt_calls: %s" % (", ".join("+" + m for m in sorted(set(VTCALL.findall(body)), key=lambda s: int(s, 16))) or "-"))
    A("  vt_pairs: %s" % (pairlist(VTPAIR.findall(body)) or "-"))
    A("  fun_calls: %s" % (", ".join("%08x" % v for v in sorted(funs_txt)) or "-"))
    nums = [m for m in NUM.findall(body)]
    ints = sorted({int(n, 16) if n.startswith("0x") else int(n) for n in nums
                   if not n.startswith("0x") or int(n, 16) > 0x10})
    floats = sorted({n for n in nums if "." in n})
    A("  consts: int=%s float=%s" % (
        ", ".join(hex(v) for v in ints[:24]) or "-", ", ".join(floats) or "-"))
    A("  ---- 伪码全文（raw %s 0x%08x） ----" % (raw_name, va))
    for ln in body.split("\n"):
        if ln.strip():
            A("    " + ln.strip())
    A("  ----")
    A("")

A("== 断言合计: pass=0 fail=0 ==")
with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(L) + "\n")
print("written %s (%d lines)" % (OUT, len(L)))
