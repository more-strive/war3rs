# -*- coding: utf-8 -*-
# R260 探针（RENDER-SPINFLAG-EV·probe_render_spinflag_ev.py）：R259 沿留移交①主面取证
# ＝锁单元 [esi+0] 自旋旗域全域读方谱＋[U+4] CS 槽全文件静态引用谱（五锁单元
#   {0x6fbe0c4c/0x6fbe2074/0x6fbdac08/0x6fbe349c/0x6fbe34e8}·锁域窗·取证窗·零桥 capstone＋PE 直读·零新 REA job）
# ＝查库先行＝既档引用即闭：[U+0] 独占域＝R259 注记四十（门 30 条 SEQ 内 cmp/test/IE 写/mov 清零·寄存器相对）
#   ＋imm32 13 站＝R259 PIN census join（PIN=probe_render_gate790_ev.py·本探针 ast 直读互 join）＝
#   [U+4] 既档＝x_1a0/x_1b0 Leave 尾块对（R249 B①·P249 PIN）＋m1_81f0 尾 push（R257 PIN seq off 0x20）＋
#   cnt_1c0 尾 push（R253 PIN）＋OsCall 六宿主 LeaveCS 站（e0328 R578 既档 7 站配对）＝
#   空洞＝E 槽 0x6fbe34ec 全库零记载＋[U+0] 直引零未档＋全谱收敛未钉（本窗）。
# ＝语义定谳（机读）＝[U+0] 自旋旗静态直引零＝全 .text raw dword 扫描命中全部 imm32 形（mov ecx,imm32
#   call-prep＝gate 实参）·内存操作数直读/直写 0 站·非 .text 节 0＝自旋旗唯一访问者＝门 [esi] 寄存器相对
#   （R259 既档）＝门独占域闭合（负结论双通道＝raw dword 扫描＋模式分类同轮）；[U+4] CS 槽谱＝恰 13 站
#   push [imm32] 形全为 LeaveCriticalSection（IAT 0x6f94e284）实参＝A/B 各 1（尾块对）＋C 2＋D 7＋E 2
#   （0x6fbe34ec 全库新钉·OsTcp 链两宿主 {0x6f160390 新宿主钉/FUN_6f161340＝e0067 join}）。
# ＝join 基准＝P248/P249/P253/P257 committed PIN ast 直读＋R259 PIN（probe_render_gate790_ev.py）互 join
#   零手抄；--write 双跑＋--check 复跑同哈希；零 War3.exe 启动/attach/运行期探针；零视觉判读；全量未跑〔多窗口令〕。
import argparse
import ast
import hashlib
import io
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(6):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-spinflag-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "S0 target sha"

TEXT = next(s for s in secs if s[0] == ".text")
_TVA, _TVSZ, _TROFF, _TRSZ = TEXT[1], TEXT[2], TEXT[3], TEXT[4]
_TBLOB = data[_TROFF:_TROFF + _TRSZ]

PASS = 0
FAIL = 0


def check(cond, label):
    global PASS, FAIL
    if cond:
        PASS += 1
    else:
        FAIL += 1
        print("CHECK-FAIL:", label)


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def raw_hits_in_text(value):
    pat = struct.pack("<I", value)
    hits = []
    i = 0
    while True:
        j = _TBLOB.find(pat, i)
        if j < 0:
            break
        hits.append(_TVA + j)
        i = j + 1
    return hits


def classify(hit_va):
    i = hit_va - _TVA
    b1 = _TBLOB[i - 1]
    b2 = _TBLOB[i - 2]
    if b1 == 0xB9:
        return "mov ecx, imm32 (call-prep)"
    if b2 == 0xFF and b1 == 0x35:
        return "push dword ptr [imm32]"
    if b2 == 0xFF and b1 == 0x15:
        return "call dword ptr [imm32]"
    if b2 == 0x8B and b1 in (0x05, 0x0D, 0x15, 0x1D, 0x25, 0x2D, 0x35, 0x3D):
        return "mov r32, [imm32]"
    if b2 == 0x89 and b1 in (0x05, 0x0D, 0x15, 0x1D, 0x25, 0x2D, 0x35, 0x3D):
        return "mov [imm32], r32"
    if b1 == 0xA1:
        return "mov eax, [imm32]"
    if b1 == 0xA3:
        return "mov [imm32], eax"
    if b2 == 0x83 and b1 == 0x3D:
        return "cmp [imm32], imm8"
    if b2 == 0xC7 and b1 == 0x05:
        return "mov [imm32], imm32"
    return "UNRESOLVED"


def dw_hits_all_sections(value):
    pat = struct.pack("<I", value)
    hits = []
    i = 0
    while True:
        j = data.find(pat, i)
        if j < 0:
            break
        hits.append(j)
        i = j + 1
    return hits


def nearest_prologue(site, span=600):
    PROS = [bytes.fromhex(h) for h in ("558bec", "8bff55", "6aff68", "8bff8b",
                                       "568bf1", "538bd9", "568bf9", "578bf9")]
    o = site - _TVA
    win = _TBLOB[max(0, o - span):o]
    found = None
    for p in PROS:
        j = win.rfind(p)
        if j >= 0:
            va = _TVA + o - len(win) + j
            if found is None or va > found:
                found = va
    return found


def load_pin(fn, name="PIN"):
    src = io.open(os.path.join(HERE, fn), encoding="utf-8").read()
    for node in ast.walk(ast.parse(src)):
        if (isinstance(node, ast.Assign) and len(node.targets) == 1
                and isinstance(node.targets[0], ast.Name) and node.targets[0].id == name):
            return ast.literal_eval(node.value)
    raise SystemExit("PIN %s not found: " % name + fn)


P248 = load_pin("probe_render_leasedeep_ev.py")
P249 = load_pin("probe_render_leasedeep2_ev.py")
P253 = load_pin("probe_render_lockdeep3_ev.py")
P257 = load_pin("probe_render_lockvt_ev.py")
PG = load_pin("probe_render_gate790_ev.py", name="PIN_G")

X1A0 = P249["bodies"]["x_1a0"]
X1B0 = P249["bodies"]["x_1b0"]
CNT = P253["bodies"]["cnt_1c0"]
M1 = P257["ctor_bodies"]["m1_81f0"]

# PIN_S＝本窗机械读数（builder .local/render-spinflag-ev-r260/recon3.py 注入零手抄）
PIN_S = {
    "units": [
        "0x6fbe0c4c",
        "0x6fbe2074",
        "0x6fbdac08",
        "0x6fbe349c",
        "0x6fbe34e8"
    ],
    "u0": {
        "0x6fbdac08": [
            "0x6f1581c0",
            "0x6f1581f0"
        ],
        "0x6fbe0c4c": [
            "0x6f157ed0"
        ],
        "0x6fbe2074": [
            "0x6f157f20"
        ],
        "0x6fbe349c": [
            "0x6f1595c0",
            "0x6f15969e",
            "0x6f159734",
            "0x6f159b04",
            "0x6f159cfa",
            "0x6f159d9e",
            "0x6f159df2"
        ],
        "0x6fbe34e8": [
            "0x6f16039f",
            "0x6f161381"
        ]
    },
    "u4": {
        "0x6fbdac0c": [
            "0x6f1581d7",
            "0x6f158210"
        ],
        "0x6fbe0c50": [
            "0x6f1581a0"
        ],
        "0x6fbe2078": [
            "0x6f1581b0"
        ],
        "0x6fbe34a0": [
            "0x6f15965b",
            "0x6f159713",
            "0x6f1597ff",
            "0x6f159c3f",
            "0x6f159d4b",
            "0x6f159db6",
            "0x6f159e02"
        ],
        "0x6fbe34ec": [
            "0x6f160470",
            "0x6f16156d"
        ]
    },
    "tail": {
        "0x6f1581d7": {
            "gap": 0,
            "mov": None
        },
        "0x6f158210": {
            "gap": 0,
            "mov": None
        },
        "0x6f1581a0": {
            "gap": 0,
            "mov": None
        },
        "0x6f1581b0": {
            "gap": 0,
            "mov": None
        },
        "0x6f15965b": {
            "gap": 0,
            "mov": None
        },
        "0x6f159713": {
            "gap": 0,
            "mov": None
        },
        "0x6f1597ff": {
            "gap": 0,
            "mov": None
        },
        "0x6f159c3f": {
            "gap": 6,
            "mov": "893dd884b66f"
        },
        "0x6f159d4b": {
            "gap": 6,
            "mov": "8935e484b66f"
        },
        "0x6f159db6": {
            "gap": 0,
            "mov": None
        },
        "0x6f159e02": {
            "gap": 0,
            "mov": None
        },
        "0x6f160470": {
            "gap": 0,
            "mov": None
        },
        "0x6f16156d": {
            "gap": 0,
            "mov": None
        }
    },
    "hosts_e": {
        "0x6f160470": "0x6f160390",
        "0x6f16156d": "0x6f161343"
    },
    "iat_leave": "0x6f94e284",
    "iat_enter": "0x6f94e280",
    "dist": {
        "0x6f157ed0": 5,
        "0x6f157f20": 5,
        "0x6f1581c0": 5,
        "0x6f1581f0": 5,
        "0x6f1595c0": 5,
        "0x6f15969e": 5,
        "0x6f159734": 5,
        "0x6f159b04": 6,
        "0x6f159cfa": 12,
        "0x6f159d9e": 5,
        "0x6f159df2": 5,
        "0x6f16039f": 5,
        "0x6f161381": 5
    }
}

LEAVE_BYTES = bytes.fromhex("ff1584e2946f")


def body_join(pin_entry, tag, with_rets=True):
    seq = []
    va = pin_entry["start"]
    jmax = 0
    rets = []
    iend = None
    kind = None
    while True:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            iend = va
            kind = "hit_cc" if b and b[0] == 0xCC else "oob"
            break
        try:
            ins = next(md.disasm(b, va))
        except Exception:
            iend = va
            kind = "bad_decode"
            break
        seq.append((ins.address - pin_entry["start"], ins.bytes.hex(), ins.mnemonic, ins.op_str))
        nxt = va + ins.size
        if ins.mnemonic in ("jmp", "jne", "je", "ja", "jae", "jb", "jbe", "jg", "jge", "jl", "jle",
                            "js", "jns") and ins.op_str.startswith("0x"):
            jmax = max(jmax, int(ins.op_str, 16))
        if ins.mnemonic == "ret" or (ins.mnemonic == "jmp" and ins.op_str.startswith("0x")):
            nb = rb(nxt, 1)
            cc = 0
            while nb == bytes([0xCC]):
                cc += 1
                nb = rb(nxt + cc, 1)
            rets.append(ins.address - pin_entry["start"])
            if jmax > ins.address:
                va = nxt
                continue
            iend = nxt
            kind = "ret_cc%d" % cc if cc else "ret_pad"
            break
        va = nxt
    size = iend - pin_entry["start"]
    check(size == pin_entry["size"], "%s size" % tag)
    check(len(seq) == pin_entry["insns"], "%s insns" % tag)
    check(kind == pin_entry["kind"], "%s kind" % tag)
    if with_rets and "rets" in pin_entry:
        check(rets == pin_entry["rets"], "%s rets" % tag)
    check(hashlib.sha256(rb(pin_entry["start"], size)).hexdigest() == pin_entry["sha"],
          "%s sha" % tag)
    check(NL.join("%x|%s|%s|%s" % x for x in seq) == pin_entry["seq"], "%s seq" % tag)
    return seq


def verify():
    g = PIN_S
    units = [int(u, 16) for u in g["units"]]
    # ①[U+0] 自旋旗静态直引零（独占域闭合）：五基 raw 全 .text 命中全 imm32 形·站集 join PIN·全文件双通道
    for u in units:
        key = "0x%08x" % u
        hits = raw_hits_in_text(u)
        check(len(hits) == len(g["u0"][key]), "%s U+0 hit count" % key)
        kinds = sorted(classify(h) for h in hits)
        check(kinds == sorted(["mov ecx, imm32 (call-prep)"] * len(hits)),
              "%s U+0 all-imm32 (zero mem-operand direct refs)" % key)
        preps = sorted(h - 1 for h in hits)
        check(preps == sorted(int(s, 16) for s in g["u0"][key]), "%s U+0 prep sites join PIN" % key)
        check(len(dw_hits_all_sections(u)) == len(hits), "%s U+0 whole-file count == text count" % key)
        # prep->callsite join R259 PIN census（互窗 join）
        for p in preps:
            d = g["dist"]["0x%08x" % p]
            cs = p + d
            check(cs in [int(x, 16) for x in PG["census_e8"]],
                  "%s prep 0x%08x -> R259 census 0x%08x" % (key, p, cs))
    check(sum(len(v) for v in g["u0"].values()) == 13, "U+0 total 13 (R259 census join)")
    # ②[U+4] CS 槽谱：13 站 push [imm32] 形·全 LeaveCS 实参（尾随字节逐位）
    total4 = 0
    for s in sorted(int(x, 16) for v in g["u4"].values() for x in v):
        total4 += 1
        b = rb(s, 6)
        check(b[:2] == bytes.fromhex("ff35"), "slot push ff35 @0x%08x" % s)
        tail = rb(s + 6, 6)
        tinfo = g["tail"]["0x%08x" % s]
        if tinfo["gap"] == 0:
            check(tail == LEAVE_BYTES, "slot push->call LeaveCS @0x%08x" % s)
        else:
            check(rb(s + 6, 6).hex() == tinfo["mov"], "slot push->gap mov @0x%08x" % s)
            check(rb(s + 12, 6) == LEAVE_BYTES, "slot gap->call LeaveCS @0x%08x" % s)
    check(total4 == 13, "U+4 total 13 push stations")
    # ③分槽 join＝A/B 尾块对（P249）＋C（P253 cnt_1c0＋P257 m1 off 0x20）＋E 新钉宿主
    check([int(x, 16) for x in g["u4"]["0x6fbe0c50"]] == [X1A0["start"]], "A slot == x_1a0 start")
    check([int(x, 16) for x in g["u4"]["0x6fbe2078"]] == [X1B0["start"]], "B slot == x_1b0 start")
    sx = body_join(X1A0, "x_1a0")
    check([x for x in sx if x[1] == "ff35500cbe6f"], "x_1a0 seq contains push A-slot")
    sb = body_join(X1B0, "x_1b0")
    check([x for x in sb if x[1] == "ff357820be6f"], "x_1b0 seq contains push B-slot")
    sc = body_join(CNT, "cnt_1c0")
    check(any(h == "ff350cacbd6f" for o, h, m, s2 in sc), "cnt_1c0 seq contains push C-slot")
    sm = body_join(M1, "m1_81f0", with_rets=False)
    check(any(o == 0x20 and h == "ff350cacbd6f" for o, h, m, s2 in sm),
          "m1 seq off 0x20 push C-slot")
    for site, host in g["hosts_e"].items():
        check(nearest_prologue(int(site, 16)) == int(host, 16),
              "E-slot host prologue join 0x%08x" % int(site, 16))
    check(sorted(int(x, 16) for x in g["u4"]["0x6fbe34ec"]) ==
          sorted(int(x, 16) for x in g["hosts_e"]), "E slot sites == host sites")
    # ④全谱收敛断言
    check(sorted(sum((v for v in g["u4"].values()), [])) ==
          sorted(["0x%08x" % s for s in [0x6f1581a0, 0x6f1581b0, 0x6f1581d7, 0x6f158210,
                                         0x6f15965b, 0x6f159713, 0x6f1597ff, 0x6f159c3f,
                                         0x6f159d4b, 0x6f159db6, 0x6f159e02,
                                         0x6f160470, 0x6f16156d]]), "U+4 full spectrum 13")


def render_summary():
    L = []
    A = L.append
    A("R260 RENDER-SPINFLAG-EV＝render 台账 R260＝R259 沿留移交①兑现（锁单元 [esi+0] 自旋旗域全域读方谱＋[U+4] CS 槽全文件静态引用谱·五锁单元 {0x6fbe0c4c/0x6fbe2074/0x6fbdac08/0x6fbe349c/0x6fbe34e8}·锁域窗取证窗·零桥 capstone＋PE 直读·零新 REA job〔查库先行＝[U+0] 独占域＝R259 注记四十既档（门 30 条 SEQ 内寄存器相对访问）＋imm32 13 站＝R259 PIN census 互 join·[U+4] 既档＝x_1a0/x_1b0 尾块对（R249 B①/P249 PIN）＋m1_81f0 尾 push（R257 PIN seq off 0x20）＋cnt_1c0 尾 push（R253 PIN）＋OsCall 六宿主 LeaveCS 站（e0328 R578 7 站配对）＝空洞＝E 槽 0x6fbe34ec 全库零记载＋[U+0] 直引零未档＋全谱收敛未钉〕）＝验证＝evidence/parsers/probe_render_spinflag_ev.py --write 双跑＋--check 复跑同哈希（计数见命令行·U+0 零直引五基断言＋prep→R259 census 互窗 join＋U+4 13 站尾随字节逐位＋A/B/C 三 PIN body join＋E 新钉宿主 join＋全谱收敛）＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零 crates＝全量未跑〔多窗口令〕。")
    A("主面①＝**[U+0] 自旋旗静态直引零＝门独占域机读闭合**＝五单元基 raw dword 全文件扫描（双通道＝.text 扫描＋全节扫描同轮零非 .text）＝**恰 13 命中全部 imm32 形（mov ecx,imm32 call-prep＝惰建门实参）·内存操作数直读/直写 0 站**＝prep 站集逐位 join R259 census 13 站（互窗 join＝P_G ast 直读·距 {+5 主形/+6（0x6f159b04）/+12（0x6f159cfa）}）＝自旋旗唯一访问者＝门 [esi] 寄存器相对族 {cmp/test 双检·InterlockedExchange 写 1·mov 清 0}＝R259 既档 30 条 SEQ 承载＝**[U+0] 域写方=门独占定谳（无第二写方无外部读方）**。")
    A("主面②＝**[U+4] CS 槽全文件静态引用谱＝恰 13 站 push [imm32] 形·全为 LeaveCriticalSection〔IAT 0x6f94e284〕实参**＝A 槽 0x6fbe0c50 ×1 站 0x6f1581a0（x_1a0 尾块·R249 B①/P249 PIN body join）＋B 槽 0x6fbe2078 ×1 站 0x6f1581b0（x_1b0 孪生·P249 PIN body join）＋C 槽 0x6fbdac0c ×2 站 {0x6f1581d7∈cnt_1c0 计数弹出体（R253/P253 PIN join）·0x6f158210∈m1_81f0 装填体（R257 PIN seq off 0x20 逐位 join）}＋D 槽 0x6fbe34a0 ×7 站 {0x6f15965b/0x6f159713/0x6f1597ff/0x6f159c3f/0x6f159d4b/0x6f159db6/0x6f159e02}＝OsCall 带六宿主 LeaveCS 实参（e0328 R578 既档 7 站配对＝push+6 直连形 ×5／push+6→mov [0x6fb684d8],edi 或 mov [0x6fb684e4],esi→+12 call 间隔形 ×2）＋**E 槽 0x6fbe34ec ×2 站 0x6f160470/0x6f16156d＝全库新钉（push→call LeaveCS 逐位·OsTcp 链两宿主＝0x6f160390（最近序言 558bec 新宿主钉·含 R259 gate 站 0x6f1603a4 同体）/FUN_6f161340（0x6f161343 序言·e0067 W32\\OsTcp.cpp 初始化链 join）**＝非 .text 节引用零＝CS 槽纯代码通道。")
    A("沿留移交（R261 起·按需域窗）＝①0x6f160390 宿主 own-body 逐句（OsTcp 链宿主新钉·域窗按需）②h850 node 链自由链交织全模型（R258 沿留②承原样·链结构域窗）③cx_6b0 孤置运行期可达性（承运行期他机）④0x6f174d40 域外转发语义（R249 沿留承原样）⑤OsCall 带六宿主 own-body（battle e0328 域·render 线不取）＝**R259 沿留移交①就此闭合（自旋旗独占域＋CS 槽 13 站全谱落档·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R260 节「自旋旗谱」句核落库。")
    return NL.join(L) + NL


def main():
    global PASS, FAIL
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    verify()

    text = render_summary()
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if args.write:
        with open(SUMMARY, "wb") as f:
            f.write(text.encode("utf-8"))
        print("write: %s sha256=%s (%d B)" % (SUMMARY, digest, len(text.encode("utf-8"))))
    elif args.check:
        with open(SUMMARY, "rb") as f:
            old = f.read()
        same = hashlib.sha256(old).hexdigest() == digest
        print("check: %s sha256=%s" % ("SAME" if same else "DIFF", digest[:16]))
        if not same:
            global FAIL
            FAIL += 1
    else:
        print("summary sha256=%s (%d B)" % (digest, len(text.encode("utf-8"))))
    print("%d/%d SELF-CHECK %s" % (PASS, PASS + FAIL,
                                   "ALL PASS" if FAIL == 0 else "FAILED"))
    sys.exit(0 if FAIL == 0 else 1)


if __name__ == "__main__":
    main()
