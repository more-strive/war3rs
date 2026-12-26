# probe_e0342t_open_items.py
# E-0342 增补 E 取证解析（v1，2026-12-26）：剩余未决项收口／更正——
# ① 增补 B 未决③ 钟全局实为只读浮点常量池（0x6fb593bc=0.1f、0x6fb59470=eps、
#    0x6fbb81d4=0.0f、0x6fbb82d4=299.0f 静态初始化）；timer 族 [+0x48]=周期阈值，
#    [+0x40] 由步体按调用方传入增量推进；6f02efc0 主路径=0.1s 定步，6f02eef0=delta 按 299s 切块。
# ② 增补 B 未决⑦ 6f1c3330 ECX 宿主=CGameWar3 全局 [0x6fbe4238]（非 env+8）。
# ③ 增补 D 剩余⑥ 五叶体 REA resolve_containing_procedure=not_in_procedure、
#    inspect_native_instruction=undecodable、read_bytes 完整（根因=Ghidra 过程表覆盖缺口）；
#    两轮运行期只读高频探针未捕获 0x1c 节点/队列项（观察边界写入摘要，非阻塞沿留）。
# 输入：evidence/raw/out-20261226034624-e0342t-remaining-95u1.json
#       + evidence/raw/out-20261226034657-e0342t-host-85no.json
#       + evidence/experiments/e0342t-rt-record-queue-probe.jsonl.gz
#       + evidence/experiments/e0342t-rt-ctx-probe.jsonl.gz
#       + testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 钉定）
# 产物：evidence/summaries/e0342t-open-items-closure.txt
# 双跑同哈希：--write 产物 sha256 与 --check 复跑一致。
# 用法：python -I evidence/parsers/probe_e0342t_open_items.py [--write|--check]
import gzip
import hashlib
import json
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW = os.path.join(ROOT, "evidence", "raw")
EXP = os.path.join(ROOT, "evidence", "experiments")
OUT = os.path.join(ROOT, "evidence", "summaries", "e0342t-open-items-closure.txt")
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
RAWS = [
    "out-20261226034624-e0342t-remaining-95u1.json",
    "out-20261226034657-e0342t-host-85no.json",
]
GZ = [
    "e0342t-rt-record-queue-probe.jsonl.gz",
    "e0342t-rt-ctx-probe.jsonl.gz",
]
SUBJ = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
LEAVES = ["0x6f030ae0", "0x6f030b10", "0x6f030d00", "0x6f030d30", "0x6f05b1e0"]


def sha_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def raw_items(raw):
    for r in raw.get("results", []):
        c = r.get("call", {})
        try:
            j = json.loads(r["result"]["content"][0]["text"])
        except Exception:
            continue
        yield c.get("tool"), c.get("args") or {}, j.get("normalized_result")


def get(raws, tool, key, val):
    out = []
    for raw in raws:
        for t, a, nr in raw_items(raw):
            if t == tool and str(a.get(key, "")).lower() == val.lower():
                out.append((a, nr))
    return out


def find_read(raws, addr):
    for t, a, nr in (x for raw in raws for x in raw_items(raw)):
        if t == "read_bytes" and a.get("address") == addr and isinstance(nr, dict):
            return nr
    return None


class Bin:
    def __init__(self, path):
        self.f = open(path, "rb")
        self.f.seek(0x3C)
        pe = struct.unpack("<I", self.f.read(4))[0]
        self.f.seek(pe)
        sig = self.f.read(4)
        assert sig == b"PE\0\0"
        nsec = struct.unpack("<H", self.f.read(2))[0]
        self.f.read(12)
        optsz = struct.unpack("<H", self.f.read(2))[0]
        self.f.seek(pe + 24 + 16)
        self.f.read(28 - 16)
        self.image_base = struct.unpack("<I", self.f.read(4))[0]
        self.f.seek(pe + 24 + optsz)
        self.secs = []
        for _ in range(nsec):
            b = self.f.read(40)
            nm = b[:8].rstrip(b"\0").decode("ascii", "replace")
            vs, va, rs, rp = struct.unpack_from("<IIII", b, 8)
            self.secs.append((nm, va, vs, rp, rs))
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self.md.detail = False

    def off(self, va):
        rva = va - self.image_base
        for nm, vaddr, vs, rp, rs in self.secs:
            if vaddr <= rva < vaddr + max(vs, rs):
                return rp + (rva - vaddr)
        raise KeyError(hex(va))

    def bytes(self, va, n):
        self.f.seek(self.off(va))
        return self.f.read(n)

    def dis(self, va, n):
        code = self.bytes(va, n)
        return list(self.md.disasm(code, va))


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "--check"
    assert mode in ("--write", "--check")
    for p in [GAME] + [os.path.join(RAW, x) for x in RAWS] + [os.path.join(EXP, x) for x in GZ]:
        assert os.path.isfile(p), p
    assert sha_file(GAME) == SUBJ, "Game.dll 基线哈希不符"
    raws = [json.load(open(os.path.join(RAW, x), encoding="utf-8")) for x in RAWS]
    lines = []
    lines.append("# E-0342 增补 E 剩余未决项收口摘要（probe_e0342t_open_items.py）")
    lines.append("subject Game.dll sha256 " + SUBJ)
    for x in RAWS:
        lines.append("raw %s sha256 %s" % (x, sha_file(os.path.join(RAW, x))))
    for x in GZ:
        lines.append("exp %s sha256 %s" % (x, sha_file(os.path.join(EXP, x))))

    # ── E1：常量池字节钉值 + 静态初始化 stub ──
    lines.append("## E1 常量池（增补 B 未决③ 更正：无全局钟推进方）")
    consts = [
        ("0x6fb593bc", 0.1),
        ("0x6fb59470", None),
        ("0x6fbb81d4", 0.0),
        ("0x6fbb82d4", 0.0),
    ]
    for addr, want in consts:
        rb = find_read(raws, addr)
        assert rb and rb.get("complete") and rb.get("returned_bytes") == 4, addr
        b = bytes.fromhex(rb["bytes_hex"])
        val = struct.unpack("<f", b)[0]
        if want is not None:
            assert abs(val - want) < 1e-7, (addr, val, want)
        lines.append("  %s image_bytes=%s f32=%.9g" % (addr, rb["bytes_hex"], val))
    assert find_read(raws, "0x6fb593bc")["bytes_hex"] == "cdcccc3d"
    assert find_read(raws, "0x6fbb81d4")["bytes_hex"] == "00000000"
    assert find_read(raws, "0x6fbb82d4")["bytes_hex"] == "00000000"
    # CRT 静态初始化 stub：mov edx,0x12b; mov ecx,0x6fbb82d4; jmp 6f053b90
    stub = find_read(raws, "0x6f001e20")
    assert stub and stub["bytes_hex"] == "ba2b010000b9d482bb6fe9611d0500cc"
    lines.append("  static_init@6f001e20 bytes=%s => edx=0x12b(299) ecx=0x6fbb82d4 jmp 6f053b90"
                 % stub["bytes_hex"])
    asm53 = get(raws, "procedure_assembly", "procedure", "0x6f053b90")
    assert asm53 and isinstance(asm53[0][1], str)
    s53 = asm53[0][1]
    # 6f053b90：int EDX → IEEE754 float 位数写入 [EDI]
    assert "0x6f053b90:" in s53 and "MOV dword ptr [EDI], EAX" in s53 and "0x7fffff" in s53
    assert struct.unpack("<I", struct.pack("<f", 299.0))[0] == 0x43958000
    lines.append("  6f053b90=i2f store([EDI], edx)；299.0f 位型=0x43958000（起始 BSS=0 由 CRT 静态构造写入）")

    # ── E2：timer 族阈值/累加器与 0.1s/299s 时间来源 ──
    lines.append("## E2 timer 族 [+0x48]/[+0x40] 与时间增量的真实来源")
    asm_efc0 = get(raws, "procedure_assembly", "procedure", "0x6f02efc0")[0][1]
    asm_eef0 = get(raws, "procedure_assembly", "procedure", "0x6f02eef0")[0][1]
    asm_c790 = get(raws, "procedure_assembly", "procedure", "0x6f02c790")[0][1]
    asm_6e70 = get(raws, "procedure_assembly", "procedure", "0x6f036e70")[0][1]
    assert "0x6fbb82bc" in asm_efc0 and "[ECX + 0x38]" in asm_efc0
    assert "0x6fbb82d4" in asm_eef0 and "0x6fbb81d4" in asm_eef0
    assert "0x6fbb81d4" in asm_c790 and "[EDI + 0x48]" in asm_c790
    assert "0x6fb59470" in asm_6e70 and "0x6fbb81d4" in asm_6e70
    callers_efc0 = get(raws, "procedure_callers", "procedure", "0x6f02efc0")[0][1]
    callers_eef0 = get(raws, "procedure_callers", "procedure", "0x6f02eef0")[0][1]
    assert callers_efc0 == ["0x6f1c1f20", "0x6f281330", "0x6f2c3160"], callers_efc0
    assert callers_eef0 == ["0x6f1c1f20", "0x6f281330", "0x6f2c3160", "0x6f34d3d0"], callers_eef0
    lines.append("  callers 6f02efc0=%s" % ",".join(callers_efc0))
    lines.append("  callers 6f02eef0=%s" % ",".join(callers_eef0))
    for addr in ["0x6f1c2078", "0x6f2813f3", "0x6f2c326b"]:
        hit = get(raws, "inspect_native_instruction", "address", addr)
        assert hit and hit[0][1].get("status") == "decoded"
        assert "0x6fb593bc" in hit[0][1].get("raw_disassembly", ""), (addr, hit[0][1])
        lines.append("  %s %s" % (addr, hit[0][1]["raw_disassembly"]))
    for addr, want in [("0x6f2813f8", "0x6f02efc0")]:
        hit = get(raws, "inspect_native_instruction", "address", addr)
        assert hit and want in hit[0][1].get("raw_disassembly", ""), addr
        lines.append("  %s %s" % (addr, hit[0][1]["raw_disassembly"]))
    # 同族 caller 重复设置 0.1f 实参（eef0 delta 路径随后覆盖或走同址函数）
    for addr in ["0x6f2813fd", "0x6f2c3275", "0x6f1c2082"]:
        hit = get(raws, "inspect_native_instruction", "address", addr)
        assert hit and "0x6fb593bc" in hit[0][1].get("raw_disassembly", ""), addr
    lines.append("  6f02efc0 主路径时间增量=0.1f(0x6fb593bc)；6f02eef0 以 299f 分块切 caller delta（>299 循环各步 299f）")
    lines.append("  6f02c790 ctor：timer+0x40=0.0f(0x6fbb81d4)，timer+0x48=*param_1（周期阈值）")
    lines.append("  6f036e70 步体：+0x40 累加 caller delta，跨 +0x48 阈值后相减＋eps(0x6fb59470) 近零吸附并回调")

    # ── E3：6f1c3330 宿主=CGameWar3 全局 [0x6fbe4238] ──
    lines.append("## E3 6f1c3330 宿主与玩家链（增补 B 未决⑦ 闭）")
    callers_390 = get(raws, "procedure_callers", "procedure", "0x6f1c3390")[0][1]
    assert callers_390 == ["0x6f1e4160", "0x6f251000", "0x6f280690", "0x6f281cc0", "0x6f282510"]
    asm3330 = get(raws, "procedure_assembly", "procedure", "0x6f1c3330")[0][1]
    asm3390 = get(raws, "procedure_assembly", "procedure", "0x6f1c3390")[0][1]
    asm4160 = get(raws, "procedure_assembly", "procedure", "0x6f1e4160")[0][1]
    assert "0x58" in asm3330 and "0x6f1c3390" in asm4160
    assert "0x6fbe4238" in asm4160 and "0x6f1c3390" in asm4160
    lines.append("  callers 6f1c3390=%s" % ",".join(callers_390))
    for addr, key in [("0x6f1e4175", "0x6fbe4238"), ("0x6f1e417c", "0x6f1c3390")]:
        hit = get(raws, "inspect_native_instruction", "address", addr)
        assert hit and hit[0][1].get("status") == "decoded"
        rd = hit[0][1].get("raw_disassembly", "")
        assert key in rd, (addr, rd)
        lines.append("  %s %s" % (addr, rd))
    lines.append("  => ECX=[0x6fbe4238]=CGameWar3 全局对象，槽 0x58 玩家指针表；env+8 不参与")

    # ── E4：五叶体 REA 情况 + 运行期探针 ──
    lines.append("## E4 增补 D 剩余⑥：五叶体 REA 覆盖缺口 + 运行期单点捕获观察")
    for addr in LEAVES:
        rb = find_read(raws, addr)
        rc = get(raws, "resolve_containing_procedure", "address", addr)
        ni = get(raws, "inspect_native_instruction", "address", addr)
        assert rb and rb.get("complete") and rb.get("returned_bytes", 0) >= 32, addr
        if rc:
            assert rc[0][1].get("found") is False and rc[0][1].get("reason") == "not_in_procedure", addr
        if ni:
            assert ni[0][1].get("status") == "undecodable", addr
        lines.append("  %s read_bytes=%s.. resolve=%s inspect=%s" % (
            addr, rb["bytes_hex"][:24] + "...",
            ("not_in_procedure" if rc else "n/a"),
            ("undecodable" if ni else "n/a")))
    for x in GZ:
        rows = [json.loads(l) for l in gzip.open(os.path.join(EXP, x), "rt", encoding="utf-8") if l.strip()]
        summ = [r for r in rows if r.get("ev") == "summary"][0]
        caps = [r for r in rows if str(r.get("ev", "")).startswith("CAPTURE")]
        states = [(r["st"], r["iters"]) for r in rows if r.get("ev") == "state"]
        if x.endswith("record-queue-probe.jsonl.gz"):
            assert summ["reached4"] is True and len(caps) == 0
            assert all(int(k.split(",")[0].strip("(")) != 28 for k in summ["seen_types"])
            lines.append("  %s iters=%d reached4=%s seen_types=%s capture_1c=0 states=%s" % (
                x, summ["iters"], summ["reached4"], summ["seen_types"], states))
        else:
            assert summ["reached4"] is True and summ["hits"] == 0
            lines.append("  %s iters=%d snaps=%d ptr_follows=%d hits=%d states=%s" % (
                x, summ["iters"], summ["snaps"], summ["items_checked"], summ["hits"], states))
    lines.append("  运行期窗口边界：记录队列两轮 ~0.62–0.77M 次高频轮询（~7–10µs/次）未观测 type 28；")
    lines.append("  EvtSched ctx 快照 301k 次/3 ctx/3771 指针跟随 hits=0；静态唯一链闭合不变，运行期单点捕获未取得。")

    text = "\n".join(lines) + "\n"
    if mode == "--write":
        with open(OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("wrote", OUT, sha_file(OUT))
    else:
        old = open(OUT, encoding="utf-8").read()
        assert old == text, "摘要复跑哈希不一致"
        print("check", OUT, sha_file(OUT))


if __name__ == "__main__":
    main()
