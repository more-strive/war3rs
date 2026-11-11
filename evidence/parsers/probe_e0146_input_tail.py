#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0146 输入链收口探针：分发器落穿/0x110f 唯一引用/COs 槽19 分裂/注册带 xrefs 复核。

输入：
- Game.dll（本地字节直读：0x110f 立即数扫描、COs vtable 槽19、分发器 WM_CHAR 段落穿锚）
- e145a/b/c 三 raw（spool 原名入库，本探针消费其 normalized_result）
- e61a raw（E-0087 在库，分发器体复核）

全部断言零猜测：期望值取自本刀三 raw 实测 + E-0087/E-0072/E-0128 已登记锚。
"""
import json
import hashlib
import struct
import sys
import io
import os

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
RAW = os.path.join(REPO, "evidence", "raw")
GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAWS = {
    "e145a": "out-20261111140523-e145a-dispatcher-tail-rktc.json",
    "e145b": "out-20261111140528-e145b-registry-writers-2jfs.json",
    "e145c": "out-20261111140529-e145c-os-input-ynl6.json",
    "e61a": "out-20261110133030-e61a-msg-xcheck-9u2f.json",
}

fails = []
total = 0


def check(name, cond, detail=""):
    global total
    total += 1
    status = "PASS" if cond else "FAIL"
    print("[%s] %s%s" % (status, name, ("  -- " + detail) if detail and not cond else ""))
    if not cond:
        fails.append(name)


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 16), b""):
            h.update(chunk)
    return h.hexdigest()


def load_pseudos(path):
    """raw -> {procedure: pseudocode}（procedure_pseudo_code 结果）。"""
    raw = json.load(open(path, encoding="utf-8"))
    out = {}
    for res in raw.get("results", []):
        for c in res.get("result", {}).get("content", []):
            t = c.get("text", "")
            try:
                obj = json.loads(t)
            except Exception:
                continue
            if obj.get("operation") != "procedure_pseudo_code":
                continue
            proc = obj.get("parameters", {}).get("procedure", "")
            nr = obj.get("normalized_result")
            if isinstance(nr, str) and nr.strip():
                out[proc] = nr
    return out


def load_op(path, op):
    """raw -> [(params, normalized_result)]（指定 operation）。"""
    raw = json.load(open(path, encoding="utf-8"))
    out = []
    for res in raw.get("results", []):
        for c in res.get("result", {}).get("content", []):
            t = c.get("text", "")
            try:
                obj = json.loads(t)
            except Exception:
                continue
            if obj.get("operation") == op:
                out.append((obj.get("parameters", {}), obj.get("normalized_result")))
    return out


def parse_sections(data):
    pe_off = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, pe_off + 6)[0]
    opt = struct.unpack_from("<H", data, pe_off + 20)[0]
    base = struct.unpack_from("<I", data, pe_off + 24 + 28)[0]
    secs = []
    for i in range(nsec):
        off = pe_off + 24 + opt + i * 40
        name = data[off : off + 8].rstrip(b"\x00").decode()
        vsz, va, rsz, roff = struct.unpack_from("<IIII", data, off + 8)
        secs.append((name, va, vsz, rsz, roff))
    return base, secs


def main():
    print("== E-0146 输入链收口探针 v1 ==")
    print("目标: Game.dll sha256", GAME_DLL_SHA256[:16] + "…")

    # 0. 身份
    digest = sha256_file(GAME_DLL)
    check("Game.dll 哈希与登记一致", digest == GAME_DLL_SHA256, digest[:16])

    for tag, fname in RAWS.items():
        p = os.path.join(RAW, fname)
        check("raw 在库 %s" % tag, os.path.isfile(p), fname)

    data = open(GAME_DLL, "rb").read()
    base, secs = parse_sections(data)
    text_sec = next(s for s in secs if s[0] == ".text")

    def u32(va):
        rva = va - base
        for name, v, z, r, o in secs:
            if v <= rva < v + z:
                d = rva - v
                if d < r:
                    return struct.unpack_from("<I", data, o + d)[0]
        return None

    # 1. 0x110f 立即数全库扫描：唯一真引用 = FUN_6f149a20（push 0x68 前缀）
    t_start, t_raw = text_sec[1], text_sec[4]
    text = data[t_raw : t_raw + text_sec[3]]
    needle = struct.pack("<I", 0x110F)
    hits = []
    i = text.find(needle)
    while i >= 0:
        va = base + t_start + i
        prev = text[i - 1]
        hits.append((va, prev))
        i = text.find(needle, i + 1)
    check("0x110f 立即数命中恰 3 处", len(hits) == 3, str([(hex(v), hex(p)) for v, p in hits]))
    push_hits = [va for va, p in hits if p == 0x68]
    call_hits = [va for va, p in hits if p == 0xE8]
    check("push 0x110f 唯一 = 0x6f149a25（FUN_6f149a20 体内）", push_hits == [0x6F149A25], str(push_hits))
    check(
        "另两处为 call rel32 位移字节（0x6f281cdd/0x6f7c56ed）",
        sorted(call_hits) == [0x6F281CDD, 0x6F7C56ED],
        str([hex(x) for x in call_hits]),
    )

    # 2. COs vtable 槽19（+0x4c）分裂形态复核（E-0128 五锚）
    cos = [
        ("COsImageButton", 0x6F9623B0, 0x6F148890),
        ("COsStaticText", 0x6F96242C, 0x6F147FA0),
        ("COsTextButton", 0x6F9627AC, 0x6FA73068),
        ("COsStaticBox", 0x6F962810, 0x6FA730B4),
        ("COsKeyChooser", 0x6F962B30, 0x6FA732C8),
    ]
    for cls, vt, expect in cos:
        got = u32(vt + 0x4C)
        check("%s vt+0x4c = 0x%08x" % (cls, expect), got == expect, hex(got or 0))
    code19 = {cls for cls, _, e in cos if e < 0x6F900000 or e > 0x6FB00000}
    rdata19 = {cls for cls, _, e in cos if 0x6F900000 <= e <= 0x6FB00000}
    check(
        "槽19 分裂：代码槽恰 {ImageButton,StaticText}",
        code19 == {"COsImageButton", "COsStaticText"} and len(rdata19) == 3,
        str(sorted(code19)),
    )

    # 3. e61a raw：分发器 WM_CHAR 验证通过落穿公共尾 IsDialogMessageA
    e61a = os.path.join(RAW, RAWS["e61a"])
    disp = load_pseudos(e61a).get("0x6f14e350", "")
    check("分发器体在库（e61a）", len(disp) > 500, str(len(disp)))
    check("WM_CHAR 门禁形态（0x102 + af70/afa0 + 返 0 哔声吞掉）",
          "0x102" in disp and "FUN_6f14af70" in disp and "FUN_6f14afa0" in disp)
    # 落穿序断言：哔声吞掉分支在前、IsDialogMessageA 公共尾在后（验证 1 不吞直落）
    beep_pos = disp.find("FUN_6f14d370")
    isdlg_pos = disp.rfind("IsDialogMessageA")
    check(
        "公共尾 = IsDialogMessageA（验证 1 落穿不吞；哔声分支在前）",
        beep_pos >= 0 and isdlg_pos > beep_pos,
        "beep@%d isdlg@%d" % (beep_pos, isdlg_pos),
    )

    # 4. e145a 六体锚
    a = load_pseudos(os.path.join(RAW, RAWS["e145a"]))
    check("e145a 六体齐", set(a) == {"0x6f14d670", "0x6f149750", "0x6f14b7c0", "0x6f14bca0", "0x6f14af70", "0x6f14afa0"}, str(sorted(a)))
    d670 = a.get("0x6f14d670", "")
    check("d670 三态：sel0 全局 DAT_6fbda9cc / 1 GetActiveWindow / 2 GetForegroundWindow",
          "DAT_6fbda9cc" in d670 and "GetActiveWindow" in d670 and "GetForegroundWindow" in d670)
    b = a.get("0x6f14bca0", "")
    check("bca0：type 0xf 对象扫描 + 修饰键方向 + 槽22(0x58) 设定 + 槽23(0x5c) 取值 + 回绕",
          "== 0xf" in b and "+ 0x5c" in b and "+ 0x58" in b and "FUN_6f149fe0" in b)
    q = a.get("0x6f149750", "")
    check("149750 = GetFocus -> 6f149710 解析（无 +0x30 —— E-0072 勘误）",
          "GetFocus" in q and "FUN_6f149710" in q and "0x30" not in q)
    esc = a.get("0x6f14b7c0", "")
    check("ESC 双段定名：第二段 = FUN_6f14c5f0(+0x24 对象+0xc, 0, 0)",
          "FUN_6f14c5f0" in esc and "+ 0x24" in esc)

    # 5. e145b xrefs 复核
    xb = load_op(os.path.join(RAW, RAWS["e145b"]), "xrefs")
    got_x = {p.get("address"): r for p, r in xb}
    check("xrefs 0x6fb66fa4 唯一引用 0x6f14db1d（预滤体内）",
          got_x.get("0x6fb66fa4") == ["0x6f14db1d"], str(got_x.get("0x6fb66fa4")))
    e4 = got_x.get("0x6fbda9e4", [])
    check("xrefs 0x6fbda9e4 8 引用（注册带 0x6f146-147 六处 + 预滤体两处）",
          len(e4) == 8 and sum(1 for x in e4 if x.startswith("0x6f146") or x.startswith("0x6f147")) == 6,
          str(e4))
    c8 = got_x.get("0x6fbda9c8", [])
    check("xrefs 0x6fbda9c8 9 引用", len(c8) == 9, str(len(c8)))
    callers = load_op(os.path.join(RAW, RAWS["e145b"]), "procedure_callers")
    got_c = {p.get("procedure"): r for p, r in callers}
    check("6f149710 callers 恰 2（149750/分发器）",
          got_c.get("0x6f149710") == ["0x6f149750", "0x6f14e350"], str(got_c.get("0x6f149710")))

    # 6. e145c：解析器全文 + COs 体锚
    c = load_pseudos(os.path.join(RAW, RAWS["e145c"]))
    check("e145c 六体齐", set(c) == {"0x6f14bdc0", "0x6f14c1d0", "0x6f14c0f0", "0x6f14c000", "0x6f14d030", "0x6f149710"}, str(sorted(c)))
    res = c.get("0x6f149710", "")
    check("6f149710 全文：+0x18 计数/+0x1c 数组/vt+0x4c 虚调线性扫",
          "+ 0x18" in res and "+ 0x1c" in res and "+ 0x4c" in res)
    ib = c.get("0x6f14bdc0", "")
    check("COsImageButton 槽0 体：SendMessageA(this+0x14 hwnd) —— +0x14 hwnd 字段与 type-0xa 使能门同偏移",
          "SendMessageA" in ib and "+ 0x14" in ib)
    sb = c.get("0x6f14c0f0", "")
    check("COsStaticBox：区域合并绘制（+0x38 子区域计数循环）", "CombineRgn" in sb and "+ 0x38" in sb)
    kc = c.get("0x6f14c000", "")
    check("COsKeyChooser：DrawFocusRect + +0x64 清零", "DrawFocusRect" in kc and "+ 100" in kc)

    print()
    print("断言 %d 项，FAIL %d" % (total, len(fails)))
    if fails:
        for f in fails:
            print("  FAIL:", f)
        sys.exit(1)
    print("ALL PASS")


if __name__ == "__main__":
    main()
