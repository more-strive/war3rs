#!/usr/bin/env python3
"""E-0340 攻击域 [unit+0x248]/[+0x24c] 写站 152 站全表噪声甄别（E-0257 增补六沿留②③续刀）。

零桥静态探针：消费 evidence/raw/ 在库件（e0257r 四 pattern 搜索 + e0340a..n 十四件本窗 raw），
双通道归函互证（原 raw search_bytes procedure 归属 × resolve_containing_procedure 复钉），
Capstone 站级解码，按宿主正证据分类五类；孤儿死码岛 PE 双扫（E8/E9 rel32 + 绝对 dword）。

用法：python -I probe_e0340.py            # 自检（断言全过，打印 PASS 计数）
      python -I probe_e0340.py --write    # 确定性摘要写入 evidence/summaries/
      python -I probe_e0340.py --check    # 与在档摘要逐字节比对
"""
import hashlib
import json
import re
import struct
import sys
from pathlib import Path

from capstone import Cs, CS_ARCH_X86, CS_MODE_32

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
SUMMARY = ROOT / "evidence" / "summaries" / "e0340-atk-writers-denoise-static.txt"
PE = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"

R_E0257R = "out-20261125030329-e0257r-atk-writers-ymm8.json"
R_RESOLVE = [
    "out-20261212012242-e0340a-atk-wstation-resolve-lcbq.json",
    "out-20261212012325-e0340b-atk-wstation-resolve-r9ou.json",
    "out-20261212012326-e0340c-atk-wstation-resolve-seri.json",
    "out-20261212012327-e0340d-atk-wstation-resolve-tty1.json",
]
R_BODIES = [
    "out-20261212012405-e0340e-atk-wstation-bodies-hbuq.json",
    "out-20261212012409-e0340f-atk-wstation-bodies-d930.json",
    "out-20261212012411-e0340g-atk-wstation-bodies-vzwp.json",
    "out-20261212012416-e0340h-atk-wstation-bodies-kdr9.json",
]
R_ORPHAN = "out-20261212012420-e0340i-atk-wstation-orphan-cbpq.json"
R_ORPHAN_OWN = "out-20261212012631-e0340j-atk-wstation-orphan-own-w6sr.json"
R_WINDOWS = "out-20261212012801-e0340k-atk-wstation-windows-d4sd.json"
R_HOSTS = "out-20261212012929-e0340l-atk-wstation-hosts-r230.json"
R_KNOWN = "out-20261212013214-e0340m-atk-knownhosts-6uvz.json"
R_LAST = "out-20261212013344-e0340n-atk-lastcallers-svq1.json"

# 在档 12 站（E-0257 增补六 fact E 宿主级 resolve，e0257r32-atk-ev.txt L141-145）。
KNOWN_12 = [
    "0x6f64f6fa", "0x6f64f70a", "0x6f66ca48", "0x6f66ce7c", "0x6f66fa64",
    "0x6f66fa78", "0x6f677fb3", "0x6f67b727", "0x6f67c125", "0x6f652d66",
    "0x6f656e82", "0x6f65a4f0",
]

# ── 宿主判定表（本窗逐体证据；五类）──────────────────────────────────
# A1 已定谳 CUnit（在档互证）
A1 = {"0x6f66c930": "CUnit 初始化器（e0265 +0x1ac=0x6f66c930 库内互证，增补六 fact E 在档）"}
# A2 CUnit 位串域强候选（callers/在档身份/写形三重）
A2 = {
    "0x6f64e810": "CUnit 域（callers=0x6f669910/0x6f66b840 单位核区；宿主在档 e0257/e0336）",
    "0x6f66f310": "CUnit 域（callers=[] vt 进入形；单位核区 0x6f66f）",
    "0x6f67c110": "CUnit+0x24c 条件 setter（FUN_6f6693e0 vt+0x114 读链 join，增补六 fact E；"
                  "callers=0x6f5801a0/0x6f653220/0x6f66a080/0x6f6730e0/0x6f67f100 单位域）",
    "0x6f643580": "CUnit 域强候选（callers=0x6f663810/0x6f665640 单位核区；在档 e0264d 选圈可见性面）",
    "0x6f682b00": "CUnit 域强候选（callers=0x6f63f140/0x6f66b840 单位域；在档 e0250/e0264/e0333）",
}
# A3 候选（中）：域偏 CUnit 但基对象未逐句定谳
A3 = {
    "0x6f653220": "不定偏 CUnit 域（体调 FUN_6f67c110 setter；callers 混 ability+order+unit；"
                  "+0x2f8/+0x2fc float 邻域；基 ebx 未逐句）",
}
# D1p 同偏移他结构·player 峰值字段（正证据：FUN_6f662900+FUN_6f039860+FUN_6f039900
# 三原语单调 max 形；含对增补六 12 站的 5 站勘正）
D1_PLAYER = [
    "0x6f677ef0", "0x6f67b5b0", "0x6f652c80", "0x6f656da0", "0x6f65a140",
    "0x6f526530", "0x6f526a70", "0x6f40a980",
]
PLAYER_KNOWN_STATIONS = ["0x6f677fb3", "0x6f67b727", "0x6f652d66", "0x6f656e82", "0x6f65a4f0"]
# D1o 同偏移他结构·其余正证据
D1_OTHER = {
    "0x6f4747f0": "ability 数据块 init（[0x244..0x254]={0.0f,0x6f96fd80 指针,0.0f,2,指针} 交替，非位串）",
    "0x6f56fcb0": "ability 对象 [0x224..0x248] 九 dword 连域清零＋+0x20 bit9 清",
    "0x6f48a960": "ability 域块 init（[0x240..0x250] 五站 {0,0,0,0xa,0}；callers 14 站全 ability 域）",
    "0x6f582020": "world-flow init（vt store 序＋0xd0000..0xd0400 循环；e0258 收获 RTTI 域）",
    "0x6f3bb8c0": "HUD 双句柄域（'+agl' 门＋FUN_6f037350 句柄解析；≥0x428 大对象）",
    "0x6f3d8530": "camera 域（唯一 caller 0x6f4f1140）",
    "0x6f318d90": "timer/昼夜域（callers 全 0x6f32x）",
    "0x6f70be00": "terrain/贴花域（caller 0x6f771060）",
    "0x6f262a60": "事件态对象（写 +0x24c=0x80268 事件键常量；E-0242 GameStateEvent 键域）",
    "0x6f269860": "事件态对象（写 +0x24c=0x80268 事件键常量；在档 e0242）",
    "0x6f7fd540": "session 域（≥0x416 大对象；callers 0x6f7fc 域）",
    "0x6f803700": "session 域（0x6f80）",
    "0x6f804570": "session 域（0x6f80；+0x24c=[+0x25c]−[+0x258] 形）",
    "0x6f804bd0": "session 域（0x6f80）",
    "0x6f85b740": "w3gs/session 域（0x6f85；word 写形）",
    "0x6f85bdb0": "w3gs/session 域（0x6f85；+0x23c 上界夹取）",
    "0x6f85bf40": "w3gs/session 域（0x6f85）",
    "0x6f85cde0": "w3gs/session 域（0x6f85；param_6 基 word 写）",
    "0x6f85d0a0": "w3gs/session 域（0x6f85；vt+0x40 调后清）",
    "0x6f85eaf0": "w3gs/session 域（0x6f85）",
    "0x6f85fd70": "w3gs/session 域（0x6f85）",
    "0x6f89ca20": "AI 域（0x6f89；在档 e0330）",
    "0x6f8a0b00": "loadchain 域（0x6f8a；在档 e0212）",
    "0x6f6dc500": "render/sprite 域（caller 0x6f6e8420）",
    "0x6f6c0b50": "render/sprite 域（callers 0x6f6exxx；≤0x71 小对象域）",
    "0x6f103d60": "script/WSIM 域（0x6f10）",
    "0x6f105930": "script/WSIM 域（0x6f10）",
    "0x6f107dc0": "script/WSIM 域（0x6f10；旧值 vt+0x10 调后清）",
    "0x6f1088d0": "script/WSIM 域（0x6f10）",
    "0x6f13fb50": "screen 域（0x6f13）",
}
# D2 域归属判读（宿主域＋在档身份＋写形＋邻域画像；未逐句深读——后续精化沿留）
D2 = [
    "0x6f0ac870", "0x6f0ac980", "0x6f0acb40", "0x6f0ad240", "0x6f0ae110",
    "0x6f0ae290", "0x6f0af490", "0x6f0afac0", "0x6f0b0260", "0x6f0b0fc0",
    "0x6f2387b0", "0x6f23dac0", "0x6f249400", "0x6f288ca0", "0x6f289140",
    "0x6f28eb60", "0x6f28f170", "0x6f28f6b0", "0x6f2902c0", "0x6f29d380",
    "0x6f29d420", "0x6f29d4b0", "0x6f2a5f30", "0x6f2a7e20", "0x6f2a8440",
    "0x6f2b9d60", "0x6f2baa70", "0x6f2bb770", "0x6f2be270", "0x6f2bed30",
    "0x6f2c9f20", "0x6f2ca410", "0x6f2ca4d0", "0x6f2caa60", "0x6f349fa0",
    "0x6f34bd40", "0x6f353280", "0x6f3532c0", "0x6f35efb0", "0x6f367a90",
    "0x6f36d5c0",
]
# FP8 编码巧合（c7 /0 disp8 形：字节列 [48/4c 02 00 00]=disp8+imm 低 3 字节，非 +0x248/0x24c 写）
FP8 = ["0x6f200780", "0x6f73eb00", "0x6f73ec80", "0x6f7ccc60", "0x6f82b2f0"]
# 孤儿站（Ghidra 未归函）：chunk1/chunk2=死码岛（零入引用）；island3=活岛（被 FUN_6f3532c0
# 以 mov ecx,0x6f358090 回调指针装载；menu 域对象 init 语义可见）
ORPHANS = {"0x6f29f620": "chunk1", "0x6f29f62a": "chunk1", "0x6f6c0cea": "chunk2",
           "0x6f6c0cf4": "chunk2", "0x6f3580a1": "island3"}

# 在档 12 站→宿主（增补六 fact E resolve 结果；地址在库摘要 e0257r32-atk-ev.txt L141-145）
KNOWN_HOSTS = {
    "0x6f64f6fa": "0x6f64e810", "0x6f64f70a": "0x6f64e810",
    "0x6f66ca48": "0x6f66c930", "0x6f66ce7c": "0x6f66c930",
    "0x6f66fa64": "0x6f66f310", "0x6f66fa78": "0x6f66f310",
    "0x6f677fb3": "0x6f677ef0", "0x6f67b727": "0x6f67b5b0",
    "0x6f67c125": "0x6f67c110", "0x6f652d66": "0x6f652c80",
    "0x6f656e82": "0x6f656da0", "0x6f65a4f0": "0x6f65a140",
}

CHECKS = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))


def load_raw(fname):
    return json.loads((RAW / fname).read_text(encoding="utf-8"))


def norm(result):
    sc = result.get("structuredContent")
    if sc is None:
        sc = json.loads(result["content"][0]["text"])
    return sc.get("normalized_result", sc)


def main():
    md = Cs(CS_ARCH_X86, CS_MODE_32)

    # ── 1. 站表与 pattern 直方（e0257r 在库 raw 重取）─────────────────
    raw0 = load_raw(R_E0257R)
    stations, kind, orig_proc = [], {}, {}
    for r in raw0["results"]:
        call = r["call"]
        if call["tool"] != "search_bytes":
            continue
        pat = call["args"]["pattern"]
        ms = norm(r["result"])["matches"]
        check(f"pattern {pat} count", len(ms) == {"89 ?? 48 02 00 00": 39, "89 ?? 4c 02 00 00": 31,
                                                  "c7 ?? 48 02 00 00": 47, "c7 ?? 4c 02 00 00": 35}[pat],
              str(len(ms)))
        for m in ms:
            a = m["address"]
            kind[a] = pat
            orig_proc[a] = (m.get("procedure") or {}).get("address")
            if a not in stations:
                stations.append(a)
    stations.sort()
    check("unique stations", len(stations) == 152, str(len(stations)))
    check("known 12 subset", set(KNOWN_12) <= set(stations))

    # ── 2. 双通道归函互证（resolve 复钉 × 原 raw procedure 归属）────────
    fnmap = {}
    for f in R_RESOLVE:
        for r in load_raw(f)["results"]:
            call = r["call"]
            if call["tool"] != "resolve_containing_procedure":
                continue
            nr = norm(r["result"])
            if nr.get("found"):
                fnmap[call["args"]["address"]] = nr["procedure"]["address"]
    unresolved = [a for a in stations if a not in KNOWN_12]
    check("resolve covered", len(fnmap) == 135 and set(fnmap) == set(unresolved) - set(ORPHANS),
          f"{len(fnmap)}")
    agree = sum(1 for a, fn in fnmap.items() if orig_proc.get(a) == fn)
    check("dual-channel agreement", agree == 135, f"{agree}/135")
    check("orphans unattributed", all(orig_proc.get(a) is None for a in ORPHANS))

    # ── 3. 宿主伪码库（85 体 + 已知宿主补体）──────────────────────────
    bodies = {}
    for f in R_BODIES:
        for r in load_raw(f)["results"]:
            call = r["call"]
            if call["tool"] == "procedure_pseudo_code":
                nr = norm(r["result"])
                bodies[call["args"]["procedure"]] = nr if isinstance(nr, str) else ""
    for f in (R_KNOWN,):
        for r in load_raw(f)["results"]:
            call = r["call"]
            if call["tool"] == "procedure_pseudo_code":
                nr = norm(r["result"])
                bodies[call["args"]["procedure"]] = nr if isinstance(nr, str) else ""

    # ── 4. 宿主→判定映射完备性 ────────────────────────────────────────
    hosts = sorted(set(fnmap.values()) | set(KNOWN_HOSTS.values()))
    verdict = {}
    for h in hosts:
        if h in FP8:
            continue
        if h in A1:
            verdict[h] = "A1"
        elif h in A2:
            verdict[h] = "A2"
        elif h in A3:
            verdict[h] = "A3"
        elif h in D1_PLAYER:
            verdict[h] = "D1p"
        elif h in D1_OTHER:
            verdict[h] = "D1o"
        elif h in D2:
            verdict[h] = "D2"
        else:
            raise AssertionError(f"host {h} 未列入判定表")
    check("verdict covers known+resolved hosts",
          set(verdict) == (set(fnmap.values()) | set(KNOWN_HOSTS.values())) - set(FP8))
    check("verdict table total", len(A1) + len(A2) + len(A3) + len(D1_PLAYER) + len(D1_OTHER) + len(D2)
          == len(hosts) - len(FP8), f"{len(verdict)} vs hosts {len(hosts)}")

    # ── 5. 站级 Capstone 解码（确定性对齐）────────────────────────────
    wins = {}
    for r in load_raw(R_WINDOWS)["results"]:
        call = r["call"]
        if call["tool"] != "read_bytes":
            continue
        base = int(call["args"]["address"], 16)
        wins[base + 20] = norm(r["result"]).get("bytes_hex", "")
    offpat = re.compile(r"\+ (0x[0-9a-f]+)")

    def decode(a):
        ai = int(a, 16)
        b = bytes.fromhex(wins[ai])
        # 阶段一：流对齐扫描（起点 0..14，取覆盖 ai 的指令）
        for start in range(15):
            ins = list(md.disasm(b[start:], ai - 20 + start))
            cov = [i for i in ins if i.address <= ai < i.address + i.size]
            if not cov:
                continue
            i0 = cov[0]
            if "0x248" in i0.op_str or "0x24c" in i0.op_str:
                return i0, ins[max(0, ins.index(i0) - 3):ins.index(i0) + 4]
            if ai - i0.address <= 2 and i0.mnemonic in ("mov", "dec", "ror"):
                return i0, ins[max(0, ins.index(i0) - 3):ins.index(i0) + 4]
        # 阶段二：指令起点 ∈ {ai, ai-1}（66 前缀字写形）
        for s in (ai - 1, ai):
            off = s - (ai - 20)
            ins = list(md.disasm(b[off:], s))
            if ins and ins[0].address <= ai < ins[0].address + ins[0].size:
                return ins[0], ins[:5]
        raise AssertionError(f"{a} decode failed")

    forms = {}
    for a in stations:
        i0, ctx = decode(a)
        forms[a] = f"{i0.mnemonic} {i0.op_str}"
    # FP8 类指令不得含 0x248/0x24c
    for h in FP8:
        for a in stations:
            if fnmap.get(a) == h:
                check(f"FP8 form {a}", "0x248" not in forms[a] and "0x24c" not in forms[a], forms[a])
    # A 类指令必须访问 0x248/0x24c（含 KNOWN_12 已知站）
    inv_known = {}
    for k, v in KNOWN_HOSTS.items():
        inv_known.setdefault(v, []).append(k)
    for h, cls in verdict.items():
        if cls in ("A1", "A2", "A3"):
            mine = [a for a in stations if fnmap.get(a) == h] + inv_known.get(h, [])
            for a in mine:
                check(f"{cls} form {a}", "0x248" in forms[a] or "0x24c" in forms[a], forms[a])

    # ── 6. player-peak 正证据（三原语 triple + 单调 max 写形）──────────
    PRIMS = ("FUN_6f662900", "FUN_6f039860", "FUN_6f039900")
    for h in D1_PLAYER:
        b = bodies.get(h, "")
        check(f"player-peak prims {h}", all(p in b for p in PRIMS) and "+ 0x248" in b,
              ",".join(p for p in PRIMS if p in b))
    known_player = [a for a in KNOWN_12 if a in PLAYER_KNOWN_STATIONS]
    check("errata known-station count", len(known_player) == 5, str(known_player))

    # ── 7. 孤儿死码岛（PE 双扫零入引用 + chunk 字节形）─────────────────
    data = PE.read_bytes()
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, pe + 6)[0]
    opt = struct.unpack_from("<H", data, pe + 20)[0]
    secs = []
    for i in range(nsec):
        off = pe + 24 + opt + i * 40
        name = data[off:off + 8].rstrip(b"\x00").decode()
        vsz, va, rsz, ra = struct.unpack_from("<IIII", data, off + 8)
        secs.append((name, va, vsz, ra, rsz))
    tsec = [s for s in secs if s[0] == ".text"][0]
    tb = data[tsec[3]:tsec[3] + tsec[2]]
    for tgt, label in ((0x29F620, "chunk1"), (0x6C0CEA, "chunk2")):
        n_e8 = sum(1 for i in range(len(tb) - 5) if tb[i] in (0xE8, 0xE9)
                   and tsec[1] + i + 5 + struct.unpack_from("<i", tb, i + 1)[0] == tgt)
        needle = struct.pack("<I", 0x6F000000 + tgt)
        n_abs = data.count(needle)
        check(f"{label} zero inbound (E8/E9+abs)", n_e8 == 0 and n_abs == 0, f"E8E9={n_e8} abs={n_abs}")
    # chunk 字节形（probe e0340i read_bytes 直读）
    orphan_reads = {}
    for r in load_raw(R_ORPHAN)["results"]:
        call = r["call"]
        if call["tool"] == "read_bytes":
            orphan_reads[call["args"]["address"]] = norm(r["result"]).get("bytes_hex", "")
    check("chunk1 bytes", orphan_reads.get("0x6f29f618", "").startswith("cc" * 8 + "c7814c02000000"
                                                                        "0000" + "00c7814802000000000000"),
          orphan_reads.get("0x6f29f618", "")[:48])
    check("chunk2 bytes", orphan_reads.get("0x6f6c0cec", "").startswith(
        "4802000000000000c7814c02000000000000c7815002000000000000c7815402000000000000"),
        orphan_reads.get("0x6f6c0cec", "")[:64])
    # island3 形：xor edx/xor ecx; call 0x6f34f3a0; test; push 1; mov ecx,eax;
    #   [eax+0x248]=0; call 0x6f34e720; mov eax,1; ret —— 入站＝FUN_6f3532c0 体内
    #   mov ecx,0x6f358090 立即数装载（回调指针）1 处，E8/E9=0。
    n_iso_e8 = sum(1 for i in range(len(tb) - 5) if tb[i] in (0xE8, 0xE9)
                   and tsec[1] + i + 5 + struct.unpack_from("<i", tb, i + 1)[0] == 0x358090)
    n_iso_abs = data.count(struct.pack("<I", 0x6F358090))
    check("island3 single abs ref, zero E8/E9", n_iso_e8 == 0 and n_iso_abs == 1,
          f"E8E9={n_iso_e8} abs={n_iso_abs}")
    check("island3 loader in FUN_6f3532c0",
          b"\xb9\x90\x80\x35\x6f" in data, "mov ecx,0x6f358090 needle")
    # chunk1 出链 jmp → FUN_6f7c0420（释放助体）；其入站 E8/E9 计数>0（通用助体非属主）
    n_cont = sum(1 for i in range(len(tb) - 5) if tb[i] in (0xE8, 0xE9)
                 and tsec[1] + i + 5 + struct.unpack_from("<i", tb, i + 1)[0] == 0x7C0420)
    check("chunk1 outbound jmp target 0x6f7c0420 callers>30", n_cont > 30, str(n_cont))

    # ── 8. 分类计数 ──────────────────────────────────────────────────
    counts = {"A1": 0, "A2": 0, "A3": 0, "D1p": 0, "D1o": 0, "D2": 0, "FP8": 0, "ORPHAN": 0}
    cls_of = {}
    for a in stations:
        if a in ORPHANS:
            c = "ORPHAN"
        elif fnmap.get(a) in FP8:
            c = "FP8"
        else:
            host = fnmap.get(a) or KNOWN_HOSTS[a]
            c = verdict[host]
        cls_of[a] = c
        counts[c] += 1
    check("class sum", sum(counts.values()) == 152, json.dumps(counts))
    check("A1=2", counts["A1"] == 2, str(counts["A1"]))
    check("A2=13", counts["A2"] == 13, str(counts["A2"]))
    check("A3=1", counts["A3"] == 1, str(counts["A3"]))
    check("D1p=10", counts["D1p"] == 10, str(counts["D1p"]))
    check("D1o=51", counts["D1o"] == 51, str(counts["D1o"]))
    check("D2=65", counts["D2"] == 65, str(counts["D2"]))
    check("D1o hosts annotated", len(D1_OTHER) == 30, str(len(D1_OTHER)))
    check("D2 hosts", len(D2) == 41, str(len(D2)))
    check("FP8=5", counts["FP8"] == 5, str(counts["FP8"]))
    check("ORPHAN=5", counts["ORPHAN"] == 5, str(counts["ORPHAN"]))
    # 勘正：KNOWN_12 中 5 站为 player 域
    check("errata 5/12", all(cls_of[a] == "D1p" for a in PLAYER_KNOWN_STATIONS))
    check("errata CUnit-side 7/12",
          sum(1 for a in KNOWN_12 if cls_of[a] in ("A1", "A2")) == 7)

    # ── 9. 0xa9/0xaa 命名面 join（在档 E-0309 报错码族）────────────────
    e0309 = (ROOT / "docs" / "evidence" / "e0309.md").read_text(encoding="utf-8")
    check("e0309 shop ercode family", "0xdd/0x52/0x8d/0xa2/0xaa/0x72/0x13/0xd9/0x8c" in e0309)
    check("e0309 errcode body", "0x6f3dcee0" in e0309 and "0x6f3dcee0(ecx=ability; [unit]) ret 4" in e0309)
    e0257 = (ROOT / "docs" / "evidence" / "e0257.md").read_text(encoding="utf-8")
    check("e0257 factD candidate", "0xaa=AInv 找不到或 item 不在栏" in e0257)
    # caller 体证明错误码同族（0xcf 同命名空间返回形；体自 R_KNOWN raw 现取）
    check("caller errcode family", "0xcf" in bodies.get("0x6f4a1620", ""))

    # ── 输出 ────────────────────────────────────────────────────────
    fails = [(n, d) for n, ok, d in CHECKS if not ok]
    print(f"probe_e0340: PASS={len(CHECKS) - len(fails)} FAIL={len(fails)}")
    for n, d in fails:
        print(f"  FAIL {n}: {d}")
    if fails:
        sys.exit(1)

    if "--write" in sys.argv or "--check" in sys.argv:
        lines = render(stations, kind, fnmap, cls_of, forms, counts, verdict, n_cont)
        text = "\n".join(lines) + "\n"
        if "--write" in sys.argv:
            SUMMARY.write_text(text, encoding="utf-8", newline="\n")
            h = hashlib.sha256(SUMMARY.read_bytes()).hexdigest()
            print(f"summary written sha256={h}")
        else:
            want = SUMMARY.read_text(encoding="utf-8")
            got = hashlib.sha256(text.encode("utf-8")).hexdigest()
            have = hashlib.sha256(want.encode("utf-8")).hexdigest()
            if got != have:
                print(f"CHECK-FAIL summary drift got={got} have={have}")
                sys.exit(1)
            print(f"check ok sha256={have}")


def render(stations, kind, fnmap, cls_of, forms, counts, verdict, n_cont):
    L = []
    L.append("E-0340 攻击域 [unit+0x248]/[+0x24c] 写站 152 站全表噪声甄别（E-0257 增补六沿留②③续刀）")
    L.append("零桥静态探针 probe_e0340.py；raw=e0257r 在库件＋e0340a..n 十四件；双通道归函互证；Capstone 站级解码。")
    L.append("")
    L.append("## §1 站表盘点")
    L.append("四 pattern 计数：89 ?? 48=39 / 89 ?? 4c=31 / c7 ?? 48=47 / c7 ?? 4c=35 = 152 唯一址（每址恰一 pattern）。")
    L.append("归函：152=135 resolve 复钉＋12 在档已知（增补六 fact E）＋5 孤儿站（原 raw procedure:null 双通道一致）。")
    L.append("85 唯一宿主函数＋5 FP8 宿主＋2 孤儿块。")
    L.append("")
    L.append("## §2 分类计数（八类）")
    L.append(f"A1 已定谳 CUnit（在档互证）={counts['A1']}；A2 CUnit 域强候选={counts['A2']}；"
             f"A3 候选中（不定偏 CUnit）={counts['A3']}；D1p player 峰值域（正证据）={counts['D1p']}；"
             f"D1o 他结构正证据={counts['D1o']}；D2 域归属判读={counts['D2']}；"
             f"FP8 编码巧合（非 +0x248 写）={counts['FP8']}；孤儿死码岛={counts['ORPHAN']}。")
    L.append("")
    L.append("## §3 勘正（对 E-0257 增补六 fact E「CUnit 核区精选 12 站」）")
    L.append("12 站宿主级 resolve 中 5 站体级翻为 CPlayerWar3+0x248 峰值字段（单调 max 形：")
    L.append("FUN_6f662900 计数＋FUN_6f039860 stat 读＋FUN_6f039900 stat 写＋if(旧<新)写 +0x248）：")
    L.append("0x6f677fb3(FUN_6f677ef0 增臂)/0x6f67b727(FUN_6f67b5b0)/0x6f652d66(FUN_6f652c80 减臂)/")
    L.append("0x6f656e82(FUN_6f656da0 死亡处理器减臂：[+0x64]&0x800 门)/0x6f65a4f0(FUN_6f65a140 增臂)。")
    L.append("CUnit 侧留 7 站=0x6f64f6fa/f70a(6f64e810)+0x6f66ca48/ce7c(6f66c930 初始化器)+")
    L.append("0x6f66fa64/fa78(6f66f310)+0x6f67c125(6f67c110 条件 setter)。")
    L.append("")
    L.append("## §4 CUnit 位串域真站全表（A1/A2/A3）")
    for a in stations:
        if cls_of[a] in ("A1", "A2", "A3"):
            L.append(f"  {a} [{cls_of[a]}] {fnmap.get(a, 'ORPHAN')} | {kind[a]} | {forms[a]}")
    L.append("")
    L.append("## §5 D1 正证据站全表（player 峰值＋他结构）")
    for a in stations:
        if cls_of[a] in ("D1p", "D1o"):
            L.append(f"  {a} [{cls_of[a]}] {fnmap.get(a)} | {forms[a]}")
    L.append("")
    L.append("## §6 FP8 编码巧合站（c7 /0 disp8 形，字节列巧合非 +0x248 写）")
    for a in stations:
        if cls_of[a] == "FP8":
            L.append(f"  {a} {fnmap.get(a)} | {forms[a]}")
    L.append("")
    L.append("## §7 孤儿站（Ghidra 未归函；chunk1/chunk2 死码岛＝遗留构建变体候选，R244 双微体判读同形）")
    L.append("  chunk1 0x6f29f620/62a：int3 填充后 [ecx+0x24c]=0/[ecx+0x248]=0 → add ecx,0x250 →")
    L.append("    jmp 0x6f7c0420（通用释放助体，E8/E9 入站 %d 站跨 0x6f28..0x6f7c 屏/会话域）＝子结构" % n_cont)
    L.append("    ≤0x250 析构链残片；chunk2 0x6f6c0cea/cf4：[ecx+0x248..0x254] 四 dword 清零+ret。")
    L.append("  chunk1/chunk2 双扫：E8/E9 rel32 全 .text=0 入引用＋绝对 dword 全映像=0。")
    L.append("  island3 0x6f3580a1：活岛（menu 域）——xor edx/xor ecx → call 0x6f34f3a0 → test/je →")
    L.append("    push 1/mov ecx,eax → [eax+0x248]=0 → call 0x6f34e720 → mov eax,1/ret；")
    L.append("    入站=FUN_6f3532c0 体内 mov ecx,0x6f358090 回调指针装载恰 1 处（E8/E9=0）。")
    L.append("")
    L.append("## §8 0xa9/0xaa 命名面（E-0257 沿留③）")
    L.append("在档 join：E-0309 报错码体 0x6f3dcee0(ecx=ability; [unit]) ret 4 的命令错误码族")
    L.append("0xdd/0x52/0x8d/0xa2/0xaa/0x72/0x13/0xd9/0x8c（e0309.md 事实二第 4 条）＝0xa9/0xaa 同族")
    L.append("引擎命令错误码空间；同族 caller 体 FUN_6f4a15f0 返回 0xcf（另一失败臂）佐证同命名空间。")
    L.append("增补六 fact D 判读候选维持并升格登记：0xa9=p1 空/[p1+0x20]&1/类型非 'item'；")
    L.append("0xaa=AInv 找不到或 item 不在栏。与商店链 0xaa 谓词（[unit+0x20]&1 分支）同测试形。")
    L.append("UNPROVEN：两码到玩家可见文案串的映射（错误文案消费表未取证＝沿留）。")
    L.append("")
    L.append("## §9 判定表（宿主级证据注记）")
    for h in sorted(verdict):
        L.append(f"  {h} [{verdict[h]}]")
    L.append("")
    L.append("适用范围：静态语义（零桥 Capstone＋PE 字节扫描＋Ghidra 伪码/归属）；不含运行期验证。")
    L.append("沿留：A3 基对象未逐句；D2 域归属判读层（未逐句深读）；0xa9/0xaa 文案映射；")
    L.append("A2 四宿主（6f64e810/6f66f310/6f643580/6f682b00）写站语义名（零 init/setter 语境推定）待逐句。")
    return L


if __name__ == "__main__":
    main()
