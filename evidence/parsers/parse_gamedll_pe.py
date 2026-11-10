#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0010 Game.dll PE 证据提取器 v1（2026-11-10）。

输入：REA inspect_pe_imports / inspect_pe_resources 原始输出 JSON
（结构 {started, results[], finished}，result.content[0].text -> JSON
-> normalized_result）。用途：渲染设备链取证第一步——导入面锚定
（d3d8/directdraw 是否静态导入、窗口/显示相关 user32+gdi32 面）。
用法：python -I parse_gamedll_pe.py <rea-output.json>
"""
import json
import re
import struct
import sys

GAMEDLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"

# 渲染设备链（G1）关注的导入面：D3D/DDraw 家族 + 窗口/显示 + 运行时加载
RENDER_DLLS = re.compile(r"^(d3d|ddraw|dxgi|d3dx|opengl)", re.I)
FULL_LIST_DLLS = re.compile(r"^(d3d|ddraw|dxgi|d3dx|opengl|user32|gdi32|kernel32|advapi32)", re.I)
LOADERS = ("LoadLibraryA", "LoadLibraryW", "LoadLibraryExA", "LoadLibraryExW", "GetProcAddress", "FreeLibrary")
WIN_CREATE = re.compile(r"CreateWindow|RegisterClass|AdjustWindow|ChangeDisplay|EnumDisplay|GetDeviceCaps|SetWindow|ShowWindow|UpdateWindow|GetClientRect|ClientToScreen", re.I)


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

    render_dlls, loader_hits, win_hits = [], [], []
    for im in imps["imports"]:
        dll = im.get("dll") or im.get("name") or "?"
        fns = [f.get("name") or ("ord" + str(f.get("ordinal"))) for f in (im.get("functions") or [])]
        print(f"DLL {dll}: {len(fns)}")
        if RENDER_DLLS.search(dll):
            render_dlls.append(dll)
        if FULL_LIST_DLLS.search(dll):
            print(f"  {dll} full:", ", ".join(fns))
        for fn in fns:
            if fn in LOADERS:
                loader_hits.append(f"{dll}!{fn}")
            if WIN_CREATE.search(fn):
                win_hits.append(f"{dll}!{fn}")

    print("\n== 渲染家族 DLL 静态导入 ==")
    print("命中:", ", ".join(render_dlls) if render_dlls else "无（D3D/DDraw 家族不在静态导入表）")
    print("\n== 动态加载面 ==")
    print(", ".join(loader_hits) if loader_hits else "无 LoadLibrary/GetProcAddress 静态导入")
    print("\n== 窗口/显示相关导入 ==")
    print(", ".join(win_hits) if win_hits else "无")

    print("\n== resources ==")
    print("coverage:", res["coverage"]["status"], "resources:", res["coverage"].get("resources"))
    for e in res["resources"]:
        t = e.get("type")
        tid = t.get("id") if isinstance(t, dict) else t
        pay = e.get("payload") or {}
        loc = pay.get("location") or {}
        print(f"type={tid} file_off={loc.get('offset')} bytes={loc.get('bytes')} sha256={pay.get('sha256','')[:12]}")

    for e in res["resources"]:
        t = e.get("type")
        if isinstance(t, dict) and t.get("id") == 16:
            loc = (e.get("payload") or {}).get("location") or {}
            off, n = loc["offset"], loc["bytes"]
            data = open(GAMEDLL, "rb").read()[off:off + n]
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
