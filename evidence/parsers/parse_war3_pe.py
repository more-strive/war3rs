#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0001 War3.exe PE 证据提取器 v1（2026-11-10）。

输入：REA inspect_pe_imports / inspect_pe_resources 原始输出 JSON
（spool/out-*.json，结构 {started, results[], finished}，
result.content[0].text -> JSON -> normalized_result）。
用法：python -I parse_war3_pe.py <rea-output.json>
输出：导入 DLL/函数清单 + 资源树要点（人类可读登记摘要）。
"""
import json
import re
import struct
import sys

WAR3 = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\War3.exe"


def normalized(result_entry):
    res = result_entry["result"]
    txt = res["content"][0]["text"]
    obj = json.loads(txt)
    return obj.get("normalized_result", obj)


def main(path):
    d = json.load(open(path, encoding="utf-8"))
    imps = res = None
    for r in d["results"]:
        tool = r["call"]["tool"]
        if tool == "inspect_pe_imports":
            imps = normalized(r)
        elif tool == "inspect_pe_resources":
            res = normalized(r)

    print("== PE imports ==")
    print("machine:", imps["machine"], imps["bits"], "bit | imphash:", imps["imphash"]["md5"])
    print("coverage:", imps["coverage"]["status"], "dlls:", imps["coverage"]["examined_dlls"],
          "imports:", imps["coverage"]["imports"])
    for im in imps["imports"]:
        dll = im.get("dll") or im.get("name") or "?"
        fns = [f.get("name") or ("ord" + str(f.get("ordinal"))) for f in (im.get("functions") or [])]
        print(f"DLL {dll}: {len(fns)}")
        if dll.lower().startswith("kernel32"):
            print("  KERNEL32 full:", ", ".join(sorted(fns)))

    print("\n== resources ==")
    print("coverage:", res["coverage"]["status"], "resources:", res["coverage"].get("resources"))
    for e in res["resources"]:
        t = e.get("type")
        tid = t.get("id") if isinstance(t, dict) else t
        nm = e.get("name")
        nm_s = nm.get("name") if isinstance(nm, dict) and nm.get("kind") == "name" else (
            "id" + str(nm.get("id")) if isinstance(nm, dict) else str(nm))
        lang = e.get("language")
        lang_s = lang.get("id") if isinstance(lang, dict) else lang
        pay = e.get("payload") or {}
        loc = pay.get("location") or {}
        print(f"type={tid} name={nm_s} lang={lang_s} file_off={loc.get('offset')} bytes={loc.get('bytes')} sha256={pay.get('sha256','')[:12]}")

    # VS_VERSION_INFO 解析（type=16 条目）
    for e in res["resources"]:
        t = e.get("type")
        if isinstance(t, dict) and t.get("id") == 16:
            loc = (e.get("payload") or {}).get("location") or {}
            off, n = loc["offset"], loc["bytes"]
            data = open(WAR3, "rb").read()[off:off + n]
            s = data.decode("utf-16-le", errors="replace")
            print("\n== VS_VERSION_INFO (file off %d, %d B) ==" % (off, n))
            for key in ("FileVersion", "ProductVersion", "ProductName", "CompanyName",
                        "LegalCopyright", "OriginalFilename", "InternalName"):
                m = re.search(re.escape(key) + r"\x00+([^\x00]+?)\x00", s)
                if m:
                    print(f"{key} = {m.group(1)}")
            wLength, valLength, _ = struct.unpack_from("<HHH", data, 0)
            print("wLength:", wLength, "valLength:", valLength)


if __name__ == "__main__":
    main(sys.argv[1])
