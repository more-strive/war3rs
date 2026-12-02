#!/usr/bin/env python3
"""probe_e0319_cache_hashtable_static.py — E-0319 游戏缓存/同步存储/哈希表 + 存档句柄序列化 静态取证探针（零桥）

覆盖静态面（盘面 Game.dll 的 capstone 线性反汇编钉值、数据段直读、四档 MPQ 覆盖序 common.j 实测；
零 REA job、不启动 War3.exe、不碰 crates/）：
  0) 身份核对：Game.dll / War3.exe sha256；生效 common.j（War3Patch.mpq）sha256 与 122 名声明抽取；
  1) 122 名 native 三方对齐（native_table.rs / common.j / Game.dll），复现 E-0211 审计 family() 分类（45+77）；
  2) 逐名入口指纹（指令数/字节数/call 目标），解析门（null 句柄/空串）与内层核心目标；
  3) Handle 族 77 名 call 目标聚类（67 独立核心 0x6f1d1910..0x6f1d2db0 步长 0x50 +
     10 名共享 0x6f1f09c0(load)/0x6f1f3a90(save) 无类型门核心）；
  4) Cache 族 45 名 call 聚类 + GameCache 双层 key intern 链；
  5) 底层核心反汇编钉（6f1cf9d0/6f1cf890 句柄解析、6f1c31a0/6f1c3170 存储上下文、
     6f215230 桶查找、6f22c470/6f22c6b0 槽写、6f1d1550 类型门、6f1d1910/6f1f09c0/6f1f3a90）；
  6) SyncStored* 发包边界（引用 E-0210，只记 native→五型对，不展开 P3）。

用法：
  python -I evidence/parsers/probe_e0319_cache_hashtable_static.py [--write]
确定性：无时间戳；连续两次运行输出逐字节同 sha256。
"""

import hashlib
import importlib.util
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import capstone  # noqa: E402

EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_WAR3_SHA256 = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
GAME_DLL_REL = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3_EXE_REL = os.path.join("testdata", "WarcraftIIIFrozenThrone", "War3.exe")
NATIVE_TABLE_REL = os.path.join("crates", "war3", "src", "jass", "native_table.rs")
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0319-cache-hashtable-static.txt")
BS = chr(92)


def _load(name, rel):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, rel))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


_hero = _load("e0319_hero_base", "probe_e0308_hero_static.py")
_mpq = _load("e0319_mpq", "probe_e0130_mpq_effective.py")
PeImage, read_mpq_file = _hero.PeImage, _hero.read_mpq_file
CHAIN, Arch = _mpq.CHAIN, _mpq.Arch
MPQ_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")

L = []


def emit(s=""):
    L.append(s)


def sha(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


# ---------- 权威 family 分类（复刻 native_coverage_audit_e0211.rs::family） ----------
def family(name):
    has = lambda k: k in name
    save_load = name.startswith("Save") or name.startswith("Load")
    if has("AI"):
        return "AI"
    if save_load and name.endswith("Handle"):
        return "HANDLE"
    if (has("Stored") or name.startswith("Store") or name.startswith("HaveStored")
            or name.startswith("GetStored") or name.startswith("Flush")
            or name.startswith("RemoveSaved") or has("GameCache") or has("Hashtable")
            or (save_load and (name.endswith("Boolean") or name.endswith("Integer")
                               or name.endswith("Real") or name.endswith("Str")))):
        return "CACHE"
    return "OTHER"


def read_native_table():
    src = open(os.path.join(ROOT, NATIVE_TABLE_REL), encoding="utf-8").read()
    pat = re.compile(r'n\(\s*"([^"]+)",\s*"([^"]+)",\s*(0x[0-9a-fA-F_]+),\s*(true|false)')
    rows = []
    for m in pat.finditer(src):
        rows.append((m.group(1), m.group(2), int(m.group(3).replace("_", ""), 16),
                     m.group(4) == "true"))
    return rows


def read_common_j():
    """四档覆盖序抽 scripts\\common.j；返回 (src, bytes)。"""
    rel = "Scripts" + BS + "common.j"
    hit = None
    for name, prio in CHAIN:
        p = os.path.join(MPQ_DIR, name)
        if not os.path.isfile(p):
            continue
        arch = Arch(name, prio, p)
        data = read_mpq_file(arch, rel)
        if data is not None:
            hit = (name, data)
            break
    return hit


def parse_common_j_decls(data):
    """抽 native 声明名：native <name> takes ... returns ..."""
    text = data.decode("utf-8", errors="replace")
    names = {}
    for m in re.finditer(r"\bnative\s+([A-Za-z_][A-Za-z0-9_]*)\s+takes", text):
        names[m.group(1)] = True
    return names


def insn_sig(pe, va, maxb=0x90):
    """从入口线性反汇编到首 ret；返回 (指令数, 字节数, call目标列表, 文本行列表)。"""
    off = pe.va2off(va)
    assert off is not None, "unmapped 0x%x" % va
    code = pe.data[off:off + maxb]
    calls, lines, n, size = [], [], 0, 0
    for ins in pe.md.disasm(code, va):
        txt = "%s %s" % (ins.mnemonic, ins.op_str.strip())
        lines.append("  0x%08x  %-7s %s" % (ins.address, ins.mnemonic, ins.op_str))
        n += 1
        size += ins.size
        if ins.mnemonic == "call" and ins.op_str.startswith("0x"):
            calls.append(int(ins.op_str, 16))
        if ins.mnemonic.startswith("ret"):
            break
    return n, size, calls, lines


def fn_body(pe, va, maxb=0x120, maxc=60):
    off = pe.va2off(va)
    assert off is not None, "unmapped 0x%x" % va
    code = pe.data[off:off + maxb]
    lines, n = [], 0
    for ins in pe.md.disasm(code, va):
        lines.append("  0x%08x  %-7s %s" % (ins.address, ins.mnemonic, ins.op_str))
        n += 1
        if ins.mnemonic.startswith("ret") or n >= maxc:
            break
    return lines


def main():
    write = "--write" in sys.argv
    emit("# E-0319 静态取证摘要（游戏缓存/同步存储/哈希表 + 存档句柄序列化 122 native）")

    # 0 身份
    emit("")
    emit("## 0 身份与生效 common.j")
    pe = PeImage(os.path.join(ROOT, GAME_DLL_REL))
    war3 = open(os.path.join(ROOT, WAR3_EXE_REL), "rb").read()
    emit("  Game.dll sha256 = %s" % pe.sha256)
    emit("  War3.exe sha256 = %s" % hashlib.sha256(war3).hexdigest())
    emit("  ID-CHECK game=%s war3=%s" % (pe.sha256 == EXPECTED_GAME_SHA256,
                                          hashlib.sha256(war3).hexdigest() == EXPECTED_WAR3_SHA256))
    hit = read_common_j()
    assert hit is not None, "common.j 未解出"
    cj_src, cj = hit
    cj_sha = hashlib.sha256(cj).hexdigest()
    emit("  Scripts\\common.j src=%s size=%d sha256=%s" % (cj_src, len(cj), cj_sha))
    decls = parse_common_j_decls(cj)
    emit("  common.j native 声明总数=%d" % len(decls))

    # 1 三方对齐
    rows = read_native_table()
    sel = [r for r in rows if family(r[0]) in ("CACHE", "HANDLE")]
    ca = sorted([r for r in sel if family(r[0]) == "CACHE"], key=lambda r: r[0])
    hd = sorted([r for r in sel if family(r[0]) == "HANDLE"], key=lambda r: r[0])
    emit("")
    emit("## 1 122 名三方对齐与分类（native_table.rs / common.j / Game.dll）")
    emit("  family CACHE=%d  HANDLE=%d  TOTAL=%d" % (len(ca), len(hd), len(ca) + len(hd)))
    missing_cj = [r[0] for r in sel if r[0] not in decls]
    emit("  122 名在 common.j 缺失声明: %d %s" % (len(missing_cj), missing_cj))
    emit("  [CACHE] 45 名:")
    for n, s, a, _ in ca:
        emit("    %-28s 0x%08x %-40s cj=%s" % (n, a, s, "Y" if n in decls else "N"))
    emit("  [HANDLE] 77 名:")
    for n, s, a, _ in hd:
        emit("    %-32s 0x%08x %-42s cj=%s" % (n, a, s, "Y" if n in decls else "N"))

    # 2 逐名入口指纹
    emit("")
    emit("## 2 逐名入口静态指纹（指令数/字节数/call 目标）")
    fp = {}
    for n, s, a, _ in sel:
        ni, sz, calls, _lines = insn_sig(pe, a)
        fp[n] = (ni, sz, calls)
        emit("  [%-6s] %-32s 0x%08x %3dins/%3dB calls=%s"
             % (family(n), n, a, ni, sz, ",".join("0x%x" % c for c in calls)))

    # 3 Handle 聚类
    emit("")
    emit("## 3 Handle 族 77 名 call 目标聚类（类型门分界）")
    import collections
    hc = collections.Counter()
    for n, s, a, _ in hd:
        for c in fp[n][2]:
            hc[c] += 1
    shared = sorted([(t, c) for t, c in hc.items() if c > 1])
    uniq = sorted([t for t, c in hc.items() if c == 1])
    emit("  核心目标总数=%d  共享(>1)=%s  独立(==1)=%d" % (len(hc),
         ",".join("0x%x:%d" % (t, c) for t, c in shared), len(uniq)))
    emit("  共享核心成员:")
    for t, c in shared:
        members = [n for n, s, a, _ in hd if t in fp[n][2]]
        emit("    0x%08x x%d : %s" % (t, c, ",".join(members)))
    emit("  独立核心区间: 0x%x..0x%x（步长 0x50，共 %d）"
         % (min(uniq), max(uniq), len(uniq)))
    steps = sorted((uniq[i + 1] - uniq[i]) for i in range(len(uniq) - 1))
    emit("  独立核心相邻差集(前12)=%s" % steps[:12])

    # 4 Cache 聚类
    emit("")
    emit("## 4 Cache 族 45 名 call 聚类")
    cc = collections.Counter()
    for n, s, a, _ in ca:
        for c in fp[n][2]:
            cc[c] += 1
    for t, c in sorted(cc.items()):
        emit("  0x%08x : %d" % (t, c))

    # 5 底层核心反汇编钉
    emit("")
    emit("## 5 底层核心反汇编钉（真实字节，逐指令）")
    cores = [
        ("handle->hashtable FUN_6f1cf9d0", 0x6f1cf9d0),
        ("gamecache->obj FUN_6f1cf890", 0x6f1cf890),
        ("store-ctx FUN_6f1c31a0", 0x6f1c31a0),
        ("gamecache-ctx FUN_6f1c3170", 0x6f1c3170),
        ("bucket-lookup FUN_6f215230", 0x6f215230),
        ("int-write FUN_6f22c6b0", 0x6f22c6b0),
        ("handle-write FUN_6f22c470", 0x6f22c470),
        ("slot-write FUN_6f22c7c0", 0x6f22c7c0),
        ("type-gate FUN_6f1d1550", 0x6f1d1550),
        ("load-core typed FUN_6f1d1910", 0x6f1d1910),
        ("load-core shared FUN_6f1f09c0", 0x6f1f09c0),
        ("save-core shared FUN_6f1f3a90", 0x6f1f3a90),
        ("save-core typed FUN_6f1d2d10", 0x6f1d2d10),
    ]
    for name, va in cores:
        emit("  ---- %s 0x%08x ----" % (name, va))
        for ln in fn_body(pe, va):
            emit(ln)

    # 6 Sync 边界
    emit("")
    emit("## 6 SyncStored* 发包边界（引用 E-0210，不展开 P3）")
    emit("  五型 native: SyncStoredBoolean/Integer/Real/String/Unit（均在 CACHE 45 表内）")
    emit("  E-0210 发包链: native→FUN_6f22d4d0→FUN_6f252d50(Ordinal_501 三串拷贝0x100截断)→FUN_6f24edb0")
    emit("  子码 0xa006b..0xa006f；SyncStoreString 0xa006f 收侧零消费（码级+泵级双证，E-0210）")

    # 勘正候选
    emit("")
    emit("## 勘正候选")
    emit("  K-1: 标量族实际名为 LoadStr/SaveStr（非 LoadString/SaveString）；native_table.rs 与 common.j 以机械名对齐。")
    emit("  K-2: HaveSavedHandle/RemoveSavedHandle 由审计 family() 归入 CACHE 45，非 HANDLE 77。")
    emit("  K-3: Store* 5 名归 CACHE 45（矩阵举例 StoreInteger 属实）；ReloadGameCachesFromDisk 因含 GameCache 归 CACHE 45。")
    emit("  K-4: RestoreUnit 不含任何缓存关键词（Stored/Store*/Flush/GameCache/Hashtable/Save*/Load*），审计 family() 落到 has(\"Unit\") 的「单位」桶，不在本窗 122 名内。")

    text = "\n".join(L) + "\n"
    if write:
        open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n").write(text)
    sys.stdout.write(text)


if __name__ == "__main__":
    main()
