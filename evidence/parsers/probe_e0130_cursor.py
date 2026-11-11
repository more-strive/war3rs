# probe_e0130_cursor.py v1 — E-0130 面二：光标 skin 消费面零桥普查（Game.dll/War3.exe PE + 语料档）
#
# 在库锚（消费面已有证据，本探针只补静态面）：
#   E-0012/E-0078/E-0113：主窗类光标 = LoadCursorA(hInst,"BlizzardCursor.cur")，
#     失败回退 LoadCursorA(hInst,0x7f00)（E-0078：回退支仍带模块实例）；BlizPlay=LoadCursorA(NULL,0x7f00)。
#   E-0056：FUN_6f0e3050 生态有 ClipCursor(0)（USER32，ecx==0 分支）。
#   E-0002 RTTI：Game.dll 有 CCursorFrame / CCursorTokenizer 类（对局内光标帧族）。
#   E-0042：66 档 FDF 引用闭包 0 光标命中（e0042-uidref.txt 全文无 cursor 词）。
#   E-0130 主清单：语料四档 UI\Cursor\* 9 名（5 blp + 4 mdx）；war3skins\cursors 与
#     BlizzardCursor.cur 按名四档全缺（光标资产不入 MPQ、war3skins 概念不在档内路径）。
#
# 本探针三段（确定性，无时间戳）：
#   [A] Game.dll/War3.exe USER32 光标族导入名清单（imports() 目录直读）
#   [B] Game.dll/War3.exe 资源树 RT_CURSOR(1)/RT_GROUP_CURSOR(14) 具名资源 +
#       位数据 SHA-256（LoadCursorA(hInst,名) 的模块资源面身份）
#   [C] Game.dll 字符串域（.rdata/.data 可打印串）含 "cursor"（不分大小写）逐条 + RVA
#
# 用法: python -I probe_e0130_cursor.py [输出报告]

import hashlib
import json
import os
import struct
import sys
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from parse_e0033_imports import Pe  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
TARGETS = ["Game.dll", "War3.exe"]
CURSOR_FAMILY = (
    "SetCursor", "SetCursorPos", "LoadCursorA", "LoadCursorW", "LoadImageA", "LoadImageW",
    "ShowCursor", "ClipCursor", "GetCursorPos", "CreateCursor", "DestroyCursor",
    "SetSystemCursor",
)
RT_CURSOR = 1
RT_GROUP_CURSOR = 14


def resource_walk(pe):
    """资源树展开：返回 [(type, name, lang, data_rva, size)]。

    标准三层层级：type → name → lang；条目第二 dword 位31=1 指子目录
    （RVA 相对资源目录起点），=0 指数据描述符（DataRVA, Size）。"""
    rva, _ = pe.dir(2)
    if rva == 0:
        return []
    out = []

    def entry_name(node, i):
        v = pe.u32(node + 16 + 8 * i)
        if v & 0x80000000:
            s = rva + (v & 0x7FFFFFFF)
            ln = pe.u16(s)
            return "".join(chr(pe.u16(s + 2 + 2 * i2)) for i2 in range(ln))
        return str(v)

    def walk(node, depth, path):
        named = pe.u16(node + 12)
        count = pe.u16(node + 14)
        for i in range(count):
            nm = entry_name(node, i)
            v = pe.u32(node + 16 + 8 * i + 4)
            if v & 0x80000000:
                walk(rva + (v & 0x7FFFFFFF), depth + 1, path + [nm])
            else:
                drva, size = struct.unpack_from("<II", pe.data, pe.off(rva + v))
                out.append((tuple(path), nm, drva, size))

    walk(rva, 1, [])
    return out


def string_census(pe, needle=b"ursor"):
    """.data/.rdata 可打印串普查（≥6 字符，含 needle 不分大小写）。"""
    hits = []
    for name, vaddr, span, raddr, rsize in pe.sections:
        if name not in (".rdata", ".data"):
            continue
        blob = pe.data[raddr:raddr + rsize]
        i = 0
        while i < len(blob):
            j = i
            while j < len(blob) and 32 <= blob[j] < 127:
                j += 1
            if j - i >= 6 and needle in blob[i:j].lower():
                hits.append((name, pe.image_base + vaddr + i, blob[i:j].decode("latin1")))
            i = j + 1
    return hits


XREF_RAW = "out-20261111103427-e130a-cursor-xrefs-b64g.json"      # job-e130a（subject Game.dll e04d1716…）
CONSUMERS_RAW = "out-20261111103819-e130b-cursor-consumers-24ce.json"  # job-e130b（subject 同上）
XREF_ADDRS = {
    "0x6f95d840": '"BlizzardCursor.cur" 串',
    "0x6f94e7ec": "SetCursor IAT 槽",
    "0x6f97bba0": '"Cursor"（skin 键名）串',
    "0x6f959210": '"CursorSprite" 串',
    "0x6f995ee8": '"PlacementCursor" 串',
    "0x6f959298": '"EditCursorColor" 串',
    "0x6fa55d08": '"Terrain Cursor - Enabled" 串',
    "0x6fa55d24": '"Terrain Cursor - Color" 串',
}


def xref_results(rawdir):
    """job-e130a/e130b raw 回放：[(地址, 标注, [引用址…], 含入函数…)]（确定性）。"""
    rows = []
    d = json.load(open(os.path.join(rawdir, XREF_RAW), encoding="utf-8"))
    for r in d["results"]:
        addr = r["call"]["args"]["address"]
        nr = json.loads(r["result"]["content"][0]["text"]).get("normalized_result", [])
        rows.append((addr, XREF_ADDRS.get(addr, "?"), list(nr)))
    contains = []
    d2 = json.load(open(os.path.join(rawdir, CONSUMERS_RAW), encoding="utf-8"))
    for r in d2["results"]:
        addr = r["call"]["args"]["address"]
        nr = json.loads(r["result"]["content"][0]["text"]).get("normalized_result", {})
        proc = nr.get("procedure", {})
        contains.append((addr, proc.get("address"), proc.get("name"), proc.get("status")))
    return rows, contains


def war3skins_cursor_keys(crypt_mod):
    """胜出档 UI\war3skins.txt 的 Cursor/PlacementCursor 键（E-0040 注册 sha 对账）。"""
    data, err = crypt_mod.read_file(b"UI\\war3skins.txt")
    if err:
        return [("读取失败: %s" % err, "")]
    txt = data.decode("utf-8", "replace")
    rows = []
    section = "?"
    for i, ln in enumerate(txt.splitlines(), 1):
        s = ln.strip()
        if s.startswith("[") and s.endswith("]"):
            section = s
        if "cursor" in ln.lower() and "=" in ln:
            rows.append(("[%s] 行%d" % (section, i), ln.strip()))
    return rows


def main():
    dst = sys.argv[1] if len(sys.argv) > 1 else str(
        ROOT / "evidence" / "summaries" / "e0130-cursor-face.txt")
    out = []
    A = out.append
    A("E-0130 面二 光标 skin 消费面静态普查（probe_e0130_cursor.py v1，零桥本地 PE）")
    A("在库锚: E-0012/E-0078 主窗 LoadCursorA(hInst,\"BlizzardCursor.cur\")+回退 0x7f00；"
      "E-0042 FDF 闭包 0 光标；E-0130 主清单: 档内光标=UI\\Cursor\\* 9 名，war3skins\\cursors 档内全缺")
    A("")
    for tgt in TARGETS:
        p = CORPUS / tgt
        pe = Pe(p)
        A("[%s] sha256=%s" % (tgt, hashlib.sha256(pe.data).hexdigest()))
        # A. 导入
        cursor_imports = []
        user32_total = 0
        for dll, items in pe.imports():
            if dll.lower() == "user32.dll":
                user32_total = len(items)
                for kind, key, slot_va in items:
                    if kind == "name" and key in CURSOR_FAMILY:
                        cursor_imports.append((key, slot_va))
        A("  [A] USER32 名称导入 %d 个；光标族命中: %s" % (
            user32_total,
            ", ".join("%s@%#x" % (k, s) for k, s in cursor_imports) or "无"))
        # B. 资源
        res = resource_walk(pe)
        cur_res = []
        for path, nm, drva, size in res:
            typ = path[0]
            if typ in (str(RT_CURSOR), str(RT_GROUP_CURSOR)):
                cur_res.append((typ, path[1] if len(path) > 1 else "-", nm, drva, size))
        A("  [B] 资源树: RT_CURSOR=%d RT_GROUP_CURSOR=%d（全树叶 %d）" % (
            sum(1 for r in cur_res if r[0] == str(RT_CURSOR)),
            sum(1 for r in cur_res if r[0] == str(RT_GROUP_CURSOR)),
            len(res)))
        for typ, _grp, nm, drva, size in sorted(cur_res, key=lambda r: (r[0], r[2])):
            data = pe.data[pe.off(drva):pe.off(drva) + size]
            A("    %s 名=%r rva=%#x size=%d sha256=%s" % (
                "GROUP" if typ == str(RT_GROUP_CURSOR) else "CURSOR",
                nm, drva, size, hashlib.sha256(data).hexdigest()))
        named_groups = [r for r in cur_res if r[0] == str(RT_GROUP_CURSOR) and not r[2].isdigit()]
        A("    具名组（LoadCursorA(hInst,名) 命中面）: %s" % (
            ", ".join("%r(rva=%#x,size=%d)" % (r[2], r[3], r[4]) for r in sorted(named_groups, key=lambda r: r[2])) or "无"))
        # C. 字符串
        hits = string_census(pe)
        A("  [C] .rdata/.data 含 \"cursor\" 串 %d 条:" % len(hits))
        for sec, va, s in hits:
            A("    %s va=%#x %r" % (sec, va, s))
        A("")

    # D. job-e130a/e130b 回放（raw 已入库）
    A("[D] REA job 回放（job-e130a xrefs + job-e130b resolve_containing_procedure；subject Game.dll e04d1716…）")
    rawdir = ROOT / "evidence" / "raw"
    rows, contains = xref_results(str(rawdir))
    for addr, tag, refs in rows:
        A("  %s %s -> %s" % (addr, tag,
                             ", ".join(refs) if refs else "无引用（注: Ghidra xrefs 漏 MOV imm32 形，E-0096 工具面教训，空≠缺席）"))
    contains_by_site = {c[0]: c for c in contains}
    for site, paddr, pname, status in contains:
        A("  含入: %s -> %s (%s, %s)" % (site, paddr, pname, status))
    A("")

    # E. war3skins.txt Cursor 键（胜出档）
    A("[E] UI\\war3skins.txt 光标键（胜出档 War3Patch.mpq，sha256 53cedda87d59c6d27ad2d30680d37faa410d37e9917c00b21d473cce9eed70c7=E-0040 注册值）")
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from probe_e0130_mpq_effective import Arch
    arc = Arch("War3Patch.mpq", 8, str(CORPUS / "War3Patch.mpq"))
    for where, ln in war3skins_cursor_keys(arc):
        A("  %s: %s" % (where, ln))
    arc.close()
    A("")

    A("[面结论] 光标 skin 消费面（E-0130）:")
    A("  ① 窗口类光标: LoadCursorA(hInst,\"BlizzardCursor.cur\")（E-0012/E-0078）——Game.dll/War3.exe 资源树均无该具名光标资源"
      "（本探针 [B]），静态面判定走回退支 0x7f00（IDC_ARROW）；第二消费点 FUN_6f0ec800 体语义未决。")
    A("  ② 对局光标皮肤: war3skins.txt [Human]/[Orc]/[NightElf]/[Undead]/[Default] 节 Cursor=UI\\Cursor\\<Race>Cursor.mdl"
      "（本探针 [E]），键名 \"Cursor\" 串 0x6f97bba0 有 4 个代码消费者（FUN_6f2bed30=ScoreScreenFrame 槽55/E-0064、FUN_6f2c0e20、"
      "FUN_6f2c2720、FUN_6f349fa0）+PlacementCursor 键消费者 FUN_6f3f9540——war3skins 消费面在 E-0096 两消费者之外新增 4 键读点（键读形）。")
    A("  ③ war3skins\\cursors 目录路径: 二进制 0 命中 + 语料四档按名全缺（主清单）——该路径在本版本无消费面，光标资产走 UI\\Cursor\\*"
      "（档内 9 名: 5 blp + 4 mdx；键值写 .mdl 而档内仅同名 .mdx——与 E-0042 未决① 模型扩展名替换同面，双面互证）。")
    A("  ④ SetCursor 引擎级切换: Game.dll IAT 0x6f94e7ec 两调用点 FUN_6f148dd0/FUN_6f14dc40（引擎泵邻域）；War3.exe 壳亦导入 SetCursor。")
    A("  ⑤ 未决: 上列 8 个消费者函数体语义（本窗 job 预算 2 已用尽）；CCursorFrame/CCursorTokenizer/CursorMode 对局内光标族（P2 面）；"
    "CursorSprite/EditCursorColor/Terrain Cursor 串零 xref（imm32 漏报风险，E-0096 教训）。")

    text = "\n".join(out) + "\n"
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    with open(dst, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print("written %s sha256=%s" % (dst, hashlib.sha256(text.encode("utf-8")).hexdigest()))


if __name__ == "__main__":
    main()
