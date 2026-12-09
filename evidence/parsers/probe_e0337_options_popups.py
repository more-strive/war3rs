# -*- coding: utf-8 -*-
"""E-0337 选项页动态下拉数据源取证探针：从 evidence/raw/ 的 REA job 原始输出
机械解析钉值断言，产出 evidence/summaries/e0337-options-dynamic-popups.txt。
用法：python -I evidence/parsers/probe_e0337_options_popups.py（在仓库根目录）。
双跑同哈希为验收门。"""
import io
import json
import hashlib
import os
import re
import sys

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW = os.path.join(ROOT, "evidence", "raw")
OUT = os.path.join(ROOT, "evidence", "summaries", "e0337-options-dynamic-popups.txt")

TARGET_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

results = []
lines = []


def check(name, ok, detail=""):
    results.append(ok)
    lines.append("PASS %s %s" % (name, detail) if ok else "FAIL %s %s" % (name, detail))


def load_pseudo(stem):
    """stem=raw 文件名去 out- 前缀；返回 {procedure: pseudocode_text}。"""
    path = os.path.join(RAW, "out-" + stem + ".json")
    with open(path, "rb") as f:
        data = json.loads(f.read().decode("utf-8"))
    out = {}
    for r in data["results"]:
        res = r["result"]
        text = res["content"][0]["text"]
        inner = json.loads(text)
        subject = inner.get("subject") or {}
        digest = (subject.get("digest") or {}).get("sha256", "")
        if digest and digest != TARGET_SHA:
            raise SystemExit("target digest mismatch in " + stem)
        if "normalized_result" not in inner:
            continue
        nr = inner["normalized_result"]
        if not isinstance(nr, str):
            continue
        m = re.search(r"^[A-Za-z_][\w* \t]*?(FUN_[0-9a-f]+)\(", nr, re.M)
        if not m:
            # normalized_result 可能是 dict（callers/xrefs/bytes）
            continue
        out[m.group(1)] = nr
    return out


def load_norm(stem, idx):
    path = os.path.join(RAW, "out-" + stem + ".json")
    with open(path, "rb") as f:
        data = json.loads(f.read().decode("utf-8"))
    inner = json.loads(data["results"][idx]["result"]["content"][0]["text"])
    nr = inner["normalized_result"]
    return nr


# ---- ① 分辨率链 ----
A = load_pseudo("20261209012352-e0337a2-resolution-9kxc")
check("a.ad0-ptr", "return &DAT_6fbb80c4;" in A["FUN_6f027ad0"],
      "FUN_6f027ad0=表对象指针")
check("a.fill-count-cap", "0x16 < iVar7" in A["FUN_6f299570"],
      "同组行数>0x16 分支")
check("a.fill-hi-height", "0x3c03126f" in A["FUN_6f299570"], "紧凑字号位型")
check("a.fill-lo-height", "0x3c343958" in A["FUN_6f299570"], "常规字号位型")
check("a.label-format", '"%dx%dx%d"' in A["FUN_6f28da40"], "项名格式")
check("a.label-width", "*(undefined4 *)(param_1 + 8)" in A["FUN_6f28da40"], "宽=+8")

F = load_pseudo("20261209012623-e0337f-builders-hzfk")
check("f.dedupe-key", '"%d %d %d %d"' in F["FUN_6f026e90"], "去重键四元组")
check("f.dedupe-75", "puVar13[5] - 0x4b" in F["FUN_6f026e90"], "|refresh-75| 择优")
check("f.cleanup-name", "AUCachedDisplayMode" in F["FUN_6f027660"], "表对象类型名")

H = load_pseudo("20261209012739-e0337h-enum-67c7")
check("h.score-form", "(piVar4[2] - param_2)" in H["FUN_6f027960"], "最近模式评分")
check("h.refresh-optional", "piVar4[5] != 0" in H["FUN_6f027960"], "p5=0 不计分")

J = load_pseudo("20261209012901-e0337j-src-80om")
check("j.pref-order", H is not None and
      "FUN_6f023ed0(4,&local_c);" in J["FUN_6f0278e0"] and
      "FUN_6f023ed0(3,&local_8);" in J["FUN_6f0278e0"],
      "id4=refresh→param5, id3=adapter→param6")

K = load_pseudo("20261209012943-e0337k-enum2-fad3")
check("k.enumdd", "EnumDisplayDevicesA((LPCSTR)0x0,0,&local_24c,0)" in K["FUN_6f0e7b70"],
      "仅第一显示设备")
check("k.enumds", "EnumDisplaySettingsA(local_24c.DeviceName,iModeNum,&local_a4)" in K["FUN_6f0e7b70"],
      "全模枚举")
check("k.row-zero", "*puVar1 = 0;" in K["FUN_6f0e7b70"], "p0 恒 0")
check("k.row-imodenum", "puVar1[1] = iModeNum;" in K["FUN_6f0e7b70"], "p1=iModeNum")
check("k.dd-fmt", "0x27f < uVar3" in K["FUN_6f0e8400"], "DD 路径 width>639")

L = load_pseudo("20261209013137-e0337l-gate-kyxs")
check("l.gate-bpp", "0x10" in L["FUN_6f0e7b00"] and "0x20" in L["FUN_6f0e7b00"],
      "门 bpp∈{16,32}")
check("l.gate-width", "0x27f < *(uint *)(in_ECX + 0x6c)" in L["FUN_6f0e7b00"],
      "门 width>639 (+0x6c=dmPelsWidth)")
check("l.commit-idx", "*(int *)(in_ECX + 0x264)" in L["FUN_6f2960d0"],
      "case0x17=[+0x1ec]=表[菜单选中]")

I = load_pseudo("20261209012830-e0337i-match-56lr")
check("i.match-4tuple", "piVar3[2] != param_1" in I["FUN_6f29be20"], "四元组匹配")
check("i.match-p0", "*piVar3 != param_4)" in I["FUN_6f29be20"], "第4维=p0")
check("i.match-sel0", "FUN_6f0b41a0(0);" in I["FUN_6f29be20"], "先选 0")

# ---- ② 聊天支持链 ----
B = load_pseudo("20261209013317-e0337b2-chatsupport-9wgv")
check("b.fill-loop", "FUN_6f2a1fb0(0x100)" in B["FUN_6f299430"], "逐项取名")
check("b.count0", "FUN_6f02a380(0);" in B["FUN_6f2a1f90"], "计数=清单(0)")
N = load_norm("20261209013443-e0337n-fmt-27pw", 1)
fmt_hex = N["bytes_hex"][:8]
check("n.fmt", fmt_hex == "25732575", "格式=%s%u")
M = load_norm("20261209013406-e0337m-chat2-59la", 2)
strs = {s["value"] for s in M}
check("m.strings", {"ChatFonts", "ChatFontCount", "ChatFontDisplayName"} <= strs,
      "配置键名面")

# ---- ③ 提供者链 ----
C = load_pseudo("20261209013318-e0337c2-provider-wpkf")
check("c.count3", "return 3;" in C["FUN_6f339d00"], "计数恒 3")
check("c.getter-bound", "2 < in_ECX" in C["FUN_6f339d10"], "i≤2")
O = load_norm("20261209013544-e0337o-prov2-y4kd", 1)
tbl = bytes.fromhex(O["bytes_hex"])
ptrs = [int.from_bytes(tbl[i:i + 4], "little") for i in range(0, 60, 4)]
check("o.table-stride", ptrs[0] == 0x6f989060 and ptrs[5] == 0x6f98909c and ptrs[10] == 0x6f9890dc,
      "3 项 × 5 槽表")
P = load_norm("20261209013604-e0337p-provstr-4dud", 0)
got = []
for r in P["results"] if isinstance(P, dict) and "results" in P else []:
    pass
# provstr raw 的 normalized_result 是 dict 列表形式
if isinstance(P, dict) and "results" in P:
    for r in P["results"]:
        b = bytes.fromhex(r["bytes_hex"])
        got.append(b.split(b"\x00")[0].decode("latin1"))
else:
    # 单条 read_bytes —— results 索引在 raw 文件里逐个取
    path = os.path.join(RAW, "out-20261209013604-e0337p-provstr-4dud.json")
    with open(path, "rb") as f:
        data = json.loads(f.read().decode("utf-8"))
    for r in data["results"]:
        inner = json.loads(r["result"]["content"][0]["text"])
        nr = inner["normalized_result"]
        b = bytes.fromhex(nr["bytes_hex"])
        got.append(b.split(b"\x00")[0].decode("latin1"))
check("p.names", got == ["Dolby Surround", "Miles Emulated 3D", "Creative Labs EAX2 (tm)"],
      "固定三项名")

ok = all(results)
lines.insert(0, "E-0337 options-dynamic-popups probe: %d/%d PASS"
            % (sum(1 for r in results if r), len(results)))
lines.append("target_sha256=%s" % TARGET_SHA)
text = "\n".join(lines) + "\n"
with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    f.write(text)
print(text)
sys.exit(0 if ok else 1)
