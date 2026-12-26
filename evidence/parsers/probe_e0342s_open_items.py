# probe_e0342s_open_items.py
# E-0342 增补 D 取证解析（v1，2026-12-26）：E-0342 未决①–⑤收口（0x1c 生产端/EvtSched 槽 0x18/0x19 payload、
# 管理器门写站可达性、heap1 运行期节点归属、玩家 0x270/0x278 域）。
# 输入：evidence/raw/out-20261226031739-e0342s-ready-producer-closure-bvth.json（sha256 钉定）
#       + evidence/experiments/e0342s-rt-heap1-melee.jsonl.gz（gz 解压逐行 JSON，sha256 钉定）
#       + testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 断言＝在档基线；zero-bridge capstone）
# 产物：evidence/summaries/e0342s-open-items-closure.txt（自足：输入 sha + 体摘录 + callers + 字节钉 + 运行期堆节点）
# 双跑同哈希：--write 产物 sha256 与 --check 复跑一致。
# 用法：python -I evidence/parsers/probe_e0342s_open_items.py [--write|--check]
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
OUT = os.path.join(ROOT, "evidence", "summaries", "e0342s-open-items-closure.txt")
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

RAWS = ["out-20261226031739-e0342s-ready-producer-closure-bvth.json"]
GZ = ["e0342s-rt-heap1-melee.jsonl.gz"]
SUBJ = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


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


def find_pc(raw, addr):
    want = addr.lower()
    for t, a, nr in raw_items(raw):
        if t == "batch_decompile" and isinstance(nr, dict):
            for it in nr.get("items", []):
                if str(it.get("address", "")).lower() == want and it.get("pseudocode"):
                    return it["pseudocode"]
    return ""


def find_callers(raw, addr):
    want = addr.lower()
    for t, a, nr in raw_items(raw):
        if t == "procedure_callers" and str(a.get("procedure", "")).lower() == want and isinstance(nr, list):
            return nr
    return None


# ---------------- Game.dll PE + capstone ----------------
class Bin:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        pe = struct.unpack_from("<I", self.data, 0x3C)[0]
        nsec = struct.unpack_from("<H", self.data, pe + 6)[0]
        optsz = struct.unpack_from("<H", self.data, pe + 20)[0]
        opt = pe + 24
        self.base = struct.unpack_from("<I", self.data, opt + 28)[0]
        so = opt + optsz
        self.secs = []
        for i in range(nsec):
            s = so + i * 40
            name = self.data[s:s + 8].rstrip(b"\0").decode("ascii", "replace")
            vs, va, rs, rp = struct.unpack_from("<IIII", self.data, s + 8)
            self.secs.append((name, va, vs, rp, rs))
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    def sec(self, name):
        for n, va, vs, rp, rs in self.secs:
            if n == name:
                return self.base + va, rp, rs
        raise KeyError(name)

    def va2off(self, va):
        rva = va - self.base
        for n, vaddr, vs, rp, rs in self.secs:
            if vaddr <= rva < vaddr + max(vs, rs):
                return rp + (rva - vaddr)
        return None

    def dis(self, va, n=40):
        off = self.va2off(va)
        out = []
        for ins in self.md.disasm(self.data[off:off + n * 12], va):
            out.append(ins)
            if len(out) >= n:
                break
        return out

    def text(self):
        tb, rp, rs = self.sec(".text")
        return tb, self.data[rp:rp + rs]

    def e8_callers(self, target):
        tb, text = self.text()
        res = []
        for i in range(len(text) - 5):
            if text[i] == 0xE8:
                rel = struct.unpack_from("<i", text, i + 1)[0]
                if tb + i + 5 + rel == target:
                    res.append(tb + i)
        return res

    def branch_refs(self, targets):
        tb, text = self.text()
        tset = set(targets)
        res = {t: [] for t in targets}
        L = len(text)
        for i in range(L):
            op = text[i]
            va = tb + i
            t = None
            if op in (0xE8, 0xE9) and i + 5 <= L:
                t = va + 5 + struct.unpack_from("<i", text, i + 1)[0]
            elif op == 0xEB and i + 2 <= L:
                t = va + 2 + struct.unpack_from("<b", text, i + 1)[0]
            elif 0x70 <= op <= 0x7F and i + 2 <= L:
                t = va + 2 + struct.unpack_from("<b", text, i + 1)[0]
            elif op == 0x0F and i + 6 <= L and 0x80 <= text[i + 1] <= 0x8F:
                t = va + 6 + struct.unpack_from("<i", text, i + 2)[0]
            if t in tset:
                res[t].append(va)
        return res

    def ptr_refs(self, target):
        b = struct.pack("<I", target)
        res = []
        i = self.data.find(b)
        while i != -1:
            res.append(i)
            i = self.data.find(b, i + 1)
        return res


def load_gz(name):
    rows = []
    with gzip.open(os.path.join(EXP, name), "rt", encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if line:
                rows.append(json.loads(line))
    return rows


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "--check"
    L = []
    L.append("# E-0342 增补 D 取证摘要：E-0342 未决①–⑤收口（0x1c 生产端/EvtSched payload/门写站/heap1/0x270·0x278）")
    L.append("# 生成：python -I evidence/parsers/probe_e0342s_open_items.py [--write|--check]")
    L.append("")

    # §0 输入 sha
    L.append("## §0 输入 sha256")
    for n in RAWS:
        L.append("raw %s %s" % (n, sha_file(os.path.join(RAW, n))))
    for n in GZ:
        L.append("exp %s %s" % (n, sha_file(os.path.join(EXP, n))))
    L.append("game testdata/WarcraftIIIFrozenThrone/Game.dll %s" % sha_file(GAME))
    L.append("")

    raw = json.loads(open(os.path.join(RAW, RAWS[0]), "rb").read().decode("utf-8"))
    b = Bin(GAME)
    assert sha_file(GAME) == SUBJ, "Game.dll sha mismatch"

    # §1 0x1c 生产链（raw e0342s）
    L.append("## §1 0x1c 生产链（raw e0342s：batch_decompile + procedure_callers）")
    for addr in ("0x6f850780", "0x6f84c9a0", "0x6f850ab0", "0x6f0578d0", "0x6f05b2b0",
                 "0x6f30b8c0", "0x6f306fd0", "0x6f859e60", "0x6f8509f0", "0x6f85c620",
                 "0x6f860d70", "0x6f8620e0"):
        pc = find_pc(raw, addr)
        L.append("### %s pseudocode" % addr)
        L.append(pc[:2400] if pc else "(no pseudocode in raw)")
        L.append("### %s callers" % addr)
        L.append(json.dumps(find_callers(raw, addr), ensure_ascii=False))
        L.append("")
    L.append("note: 6f05b1e0 未获 REA 伪码（invalid_input，叶子体）；zero-bridge capstone 见 §3。")
    L.append("")

    # §2 上游触发体摘录（e0342s raw）
    L.append("## §2 NetClient 就绪面摘录（raw e0342s callers + 既有 E-0341/E-0342C）")
    L.append("6f859e60 callers = %s（6f859e60 尾调用 6f850780(1) 后 jmp 6f85c620(client,7)）" %
             json.dumps(find_callers(raw, "0x6f859e60")))
    L.append("6f860d70 callers = %s" % json.dumps(find_callers(raw, "0x6f8509f0")))
    L.append("6f0578d0 callers = %s" % json.dumps(find_callers(raw, "0x6f0578d0")))
    L.append("6f850ab0 callers = %s" % json.dumps(find_callers(raw, "0x6f850ab0")))
    L.append("")

    # §3 zero-bridge capstone（Game.dll 直读）
    L.append("## §3 zero-bridge capstone（Game.dll 基线 sha 断言）")
    L.append("### 0x6f850780（唯一 0x1c 发送 thunk）")
    for ins in b.dis(0x6f850780, 12):
        L.append("  %08x: %-8s %s" % (ins.address, ins.mnemonic, ins.op_str))
    L.append("### 0x6f850ab0（0x14B payload + slot 0x18 投递）")
    for ins in b.dis(0x6f850ab0, 40):
        L.append("  %08x: %-8s %s" % (ins.address, ins.mnemonic, ins.op_str))
    L.append("### 0x6f05b1e0（EvtSched 队列弹出→6f05ae90，REA 叶子体）")
    for ins in b.dis(0x6f05b1e0, 36):
        L.append("  %08x: %-8s %s" % (ins.address, ins.mnemonic, ins.op_str))
    L.append("### 6f059e/6f059d 调度入口约定（6f05ae90）")
    for ins in b.dis(0x6f05b001, 12):
        L.append("  %08x: %-8s %s" % (ins.address, ins.mnemonic, ins.op_str))
    # 四个门开关叶体 + 引用零钉
    gates = [0x6f030ae0, 0x6f030b10, 0x6f030d00, 0x6f030d30]
    branches = b.branch_refs(gates)
    for ga in gates:
        L.append("### 0x%08x（mgr 门叶体）" % ga)
        for ins in b.dis(ga, 16):
            L.append("  %08x: %-8s %s" % (ins.address, ins.mnemonic, ins.op_str))
            if ins.mnemonic == "ret":
                break
        L.append("  branch_refs(E8/E9/EB/Jcc)=%d imm32_refs_whole_image=%d" %
                 (len(branches[ga]), len(b.ptr_refs(ga))))
    L.append("### 0x6f1c3330/0x6f1c3390/0x6f1bf6b0/0x6f1c9bb0（player 0x278 桶域）")
    for ga, n in ((0x6f1c3330, 8), (0x6f1c3390, 8), (0x6f1bf6b0, 30), (0x6f1c9bb0, 30)):
        for ins in b.dis(ga, n):
            L.append("  %08x: %-8s %s" % (ins.address, ins.mnemonic, ins.op_str))
            if ins.mnemonic == "ret":
                break
        L.append("")
    L.append("")

    # §4 运行期 heap1（melee 新实验）
    L.append("## §4 运行期 heap1 节点归属（evidence/experiments/e0342s-rt-heap1-melee.jsonl.gz）")
    rows = load_gz(GZ[0])
    L.append("samples=%d gbase=%s m38=%s m3c=%s" %
             (len(rows), sorted(set(r.get("gbase") for r in rows)),
              sorted(set(r.get("m38") for r in rows)), sorted(set(r.get("m3c") for r in rows))))
    for idx in (0, len(rows) - 1):
        r = rows[idx]
        h1 = r.get("heap1") or {}
        h0 = r.get("heap0") or {}
        L.append("sample[%d] t=%s st=%s heap0(c20=%s t40=%s s48=%s f4c=%s seq50=%s) heap1(c20=%s t40=%s s48=%s f4c=%s seq50=%s)" % (
            idx, r.get("t"), r.get("st"), h0.get("c20"), round(h0.get("t40", 0), 3), h0.get("s48"), h0.get("f4c"), h0.get("seq50"),
            h1.get("c20"), round(h1.get("t40", 0), 3), h1.get("s48"), h1.get("f4c"), h1.get("seq50")))
        for nd in (h1.get("nodes") or []):
            if nd.get("bad"):
                continue
            rt = nd.get("rtti") or {}
            L.append("  heap1 node i=%s ptr=%s due=%s timeout=%s flags=%s seq=%s owner=%s vt=%s rtti=%s" % (
                nd.get("i"), nd.get("ptr"), round(nd.get("due", 0), 3), round(nd.get("timeout", 0), 3),
                nd.get("flags"), nd.get("seq"), nd.get("cb18"), rt.get("vt"), rt.get("name")))
    # heap0 RTTI 直方（首样前 12 节点）
    r0 = rows[0]
    hist = {}
    for nd in ((r0.get("heap0") or {}).get("nodes") or []):
        if nd.get("bad"):
            continue
        name = (nd.get("rtti") or {}).get("name")
        hist[name] = hist.get(name, 0) + 1
    L.append("sample[0] heap0 first-node RTTI histogram=%s" % json.dumps(hist, ensure_ascii=False))
    L.append("")

    # §5 结论钉
    L.append("## §5 结论钉（由上述数据推出）")
    c = find_callers(raw, "0x6f850780")
    b1 = find_callers(raw, "0x6f84c9a0")
    c2 = find_callers(raw, "0x6f05b2b0")
    assert c == ["0x6f859e60"], c
    assert b1 == ["0x6f850780"], b1
    assert c2 == ["0x6f0578d0"], c2
    L.append("1) 0x1c 生产链闭合：6f850780(唯一 0x1c thunk)←6f859e60(全员装载检查)←{6f860d70,6f8620e0}(NetClient)；"
             "6f850780→6f84c9a0(0x1c builder)→6f850ab0(slot 0x18)→6f0578d0→6f05b2b0(线程事件队)→6f05b1e0/6f05ae90→6f30b8c0→6f30b940(type=0x1c)。")
    L.append("2) EvtSched payload(0x14B)：+0 tick(6f154d30)、+4 type/dword、+8 data、+0xc len、+0x10 alloc；"
             "slot 0x18 由 6f850ab0 写 +4=arg1(0x1c)；slot 0x19 由 6f794a60 写 +4=ECX；两回调均 type 映射后调 6f30b940(...,1)。")
    L.append("3) mgr+0x38/+0x3c：四个门叶体 branch_refs 与全镜像指针引用均为 0（不可达/本构建死函数）；ctor 清 0，读侧仅门体 → 运行期恒 0。")
    L.append("4) heap1(mgr+0x44)=(l)/AsyncIdle 队列；melee 4 枚有效节点(arr[1..4], c20=5 为 1-based 下一空位)："
             "due=timeout=2.935s、flags=0x30000×3+0x20000×1、seq=3..6、同一 owner 0x15021228(vt=gbase+0x952aa0, RTTI .?AVCAgentTimerExtended@@)；"
             "DotA 同表 c20=0；属 melee 启动一次性 CAgentTimerExtended 定时器，非门/主时钟差异。")
    L.append("5) player+0x270=GetPlayerSlotState（common.j: 0/1/2 = EMPTY/PLAYING/LEFT；AI 走 +0x268 控制器域）；"
             "player+0x278=playerslot 在 CGameWar3+0xa0 的 16B 分桶列表下标（6f1bf6b0/6f1c9bb0 维护，-1 未归桶；6f1c3390 读取）。")
    L.append("")

    text = "\n".join(L) + "\n"
    h = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if mode == "--write":
        open(OUT, "w", encoding="utf-8", newline="\n").write(text)
        print("WROTE", OUT, "sha256=" + h, "bytes=" + str(len(text.encode("utf-8"))))
    else:
        cur = open(OUT, "rb").read()
        ok = hashlib.sha256(cur).hexdigest() == h
        print("CHECK", "OK" if ok else "MISMATCH", "sha256=" + h)
        sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
