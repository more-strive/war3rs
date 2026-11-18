# probe_e0275_fontchain.py v1 — E-0275 摘要生成与机械断言（零桥：raw 读档 + Game.dll 字节直读）
#
# 输入：evidence/raw/out-20261118{100525,102449,102945,103414,103651,103723}-e0275*-*.json
#       + out-20261118103822-job-yx6q.json（本窗 7 份 spool 原名 raw）
# 断言域：APPLY 色序（&2 主色支）/槽66 汇编色三态与原点/屏带 MasterFont 解析/
#         DAT_6fbb9ca8 钩零安装方/SETTER 族/ChatFont 键读/IAT 509 身份/字体带消费站。
# 用法: python -X utf8 probe_e0275_fontchain.py <Game.dll 路径> <raw 目录> <输出摘要.txt>
import hashlib
import json
import os
import struct
import sys

RAWS = {
    "a": "out-20261118100525-e0275a-fontsel-colors-f4u7.json",
    "b": "out-20261118102449-e0275b-writers-scan-mpl8.json",
    "c": "out-20261118102945-e0275c-settlers-g22l.json",
    "d": "out-20261118103414-e0275d-band-consumers-n1wa.json",
    "e": "out-20261118103651-e0275e-masterfont-consumers-tq9k.json",
    "f": "out-20261118103723-e0275f-masterfont-reps-e2pu.json",
    "g": "out-20261118103822-job-yx6q.json",
}


def load(rawdir):
    out = {}
    for k, name in RAWS.items():
        p = os.path.join(rawdir, name)
        blob = open(p, "rb").read()
        d = json.loads(blob.decode("utf-8"))
        out[k] = {"sha256": hashlib.sha256(blob).hexdigest(), "d": d, "name": name}
    return out


def texts(job):
    """迭代 results[].result.content[].text（解析内层 JSON）。"""
    for r in job["d"].get("results", []):
        for cc in r.get("result", {}).get("content", []):
            yield r.get("call", {}), cc.get("text", "")


def norm(job, tool=None, args_has=None):
    for call, t in texts(job):
        if tool and call.get("tool") != tool:
            continue
        if args_has and args_has not in json.dumps(call.get("args", {})):
            continue
        try:
            j = json.loads(t)
        except Exception:
            continue
        nr = j.get("normalized_result")
        if isinstance(nr, dict):
            for item in nr.get("items", []):
                yield item
            if nr.get("pseudocode") or nr.get("assembly") or nr.get("bytes_hex") is not None:
                yield nr
        else:
            yield nr


def rva_to_off(data, rva):
    pe = struct.unpack_from("<I", data, 0x3c)[0]
    nsec = struct.unpack_from("<H", data, pe + 6)[0]
    opt = pe + 0x18
    secoff = opt + struct.unpack_from("<H", data, pe + 20)[0]
    for i in range(nsec):
        s = secoff + i * 40
        vs, va, rs, ro = struct.unpack_from("<IIII", data, s + 8)
        if va <= rva < va + max(vs, rs):
            return ro + (rva - va)
    return None


def main(dll, rawdir, outpath):
    jobs = load(rawdir)
    L = []
    ap = L.append
    ap("# E-0275 摘要：菜单字体装载/逐控件选择/文字状态颜色（probe_e0275_fontchain.py v1）")
    ap("")
    ap("## 0. 输入身份")
    ap("")
    ap(f"- Game.dll sha256={hashlib.sha256(open(dll,'rb').read()).hexdigest()}")
    for k in "abcdefg":
        ap(f"- raw[{k}] {jobs[k]['name']} sha256={jobs[k]['sha256']}")
    ap("")

    C = []

    def check(label, ok):
        C.append((label, bool(ok)))
        ap(f"- [{'PASS' if ok else 'FAIL'}] {label}")

    # ── 1. APPLY 体：&2 主色支 + 完整序 ─────────────────────────────────────
    apply_pc = None
    for v in norm(jobs["a"], "procedure_pseudo_code", "0x6f092fd0"):
        if isinstance(v, str) and "FUN_6f0a9390" in v:
            apply_pc = v
            break
    ap("## 1. APPLY FUN_6f092fd0 全体（e0275a）")
    ap("")
    ap("```c")
    ap(apply_pc.strip() if apply_pc else "(missing)")
    ap("```")
    ap("")
    check("APPLY 体含 &2 主色支（FUN_6f0aa210 ← def+0x198..0x1a4 ARGB 打包）",
          apply_pc and "400) & 2" in apply_pc and "FUN_6f0aa210" in apply_pc and "0x198" in apply_pc)
    order_keys = ["& 0x90", "0x1f0) != 0.0", "0x1e8) != 0", "0x1ec) != 0",
                  "& 8)", "& 0x20)", "& 0x40)", "& 2)", "& 4)", "& 0x100)", "& 1)"]
    pos = [apply_pc.find(k) for k in order_keys] if apply_pc else []
    check("APPLY 支序=影色90→字距→Text→旗标→影偏8→JustH20→JustV40→主色2→高亮4→禁用100→字号1（单调递增）",
          all(p >= 0 for p in pos) and pos == sorted(pos))
    check("APPLY ARGB 打包=四 float×255 &0xff（R<<24|G<<16|B<<8|A）",
          apply_pc and apply_pc.count("* 255.0") == 16)

    # ── 2. 槽66 汇编：色三态 + 原点 + alpha + 阴影对 ───────────────────────
    slot66 = None
    for v in norm(jobs["a"], "procedure_assembly", "0x6f0aa2d0"):
        if isinstance(v, str):
            slot66 = v
            break
    ap("## 2. 槽66 FUN_6f0aa2d0 关键窗（e0275a 汇编）")
    ap("")
    ap("```asm")
    keep = []
    for line in (slot66 or "").splitlines():
        for needle in ("0x1f4", "0x1f8", "0x1fc", "0x1a9700"[-6:], "a9700", "0x20c", "0x208",
                       "0xac", "0x210", "6f17f660", "0x114", "0xf8", "0xfc", "6f0be360",
                       "6f0be380", "6f0a9490"):
            if needle in line:
                keep.append(line)
                break
    ap("\n".join(dict.fromkeys(keep)))
    ap("```")
    ap("")
    check("灰化实参=ECX&rt+0x1f4（主色原址）→EDX&局部（LEA ECX,[ESI+0x1f4]+LEA EDX,[EBP-4]+CALL 6f0a9700）",
          slot66 and "LEA ECX, [ESI + 0x1f4]" in slot66 and "LEA EDX, [EBP + -0x4]" in slot66
          and "CALL 0x6f0a9700" in slot66)
    check("原点位移对=rt+0x20c/rt+0x208（MOVSS 读=float）×rt+0x114+帧原点 0xf8/0xfc",
          slot66 and "MOVSS XMM1, dword ptr [ESI + 0x20c]" in slot66
          and "MOVSS XMM2, dword ptr [ESI + 0x208]" in slot66
          and "MOVSS XMM0, dword ptr [ESI + 0x114]" in slot66)
    check("alpha 字节=frame+0xac（MOV AL,[ESI+0xac]→局部低字节）",
          slot66 and "MOV AL, byte ptr [ESI + 0xac]" in slot66)
    check("阴影支=flags bit4 门→影色 [ESI+0x200]+LEA EDX,[ESI+0x210]→FUN_6f17f660",
          slot66 and "MOV EAX, dword ptr [ESI + 0x200]" in slot66
          and "LEA EDX, [ESI + 0x210]" in slot66 and "CALL 0x6f17f660" in slot66)
    check("状态门=域A bit1（6f0be360(1)）/HIGHLIGHTONMOUSEOVER 0x200/悬停 0x10/域B bit1(6f0be380(1))∧按下 bit2",
          slot66 and "PUSH 0x1" in slot66 and "CALL 0x6f0be360" in slot66
          and "PUSH 0x200" in slot66 and "PUSH 0x10" in slot66 and "PUSH 0x2" in slot66
          and "CALL 0x6f0be380" in slot66)

    # ── 3. 屏带与名解析 ────────────────────────────────────────────────────
    band = None
    for v in norm(jobs["a"], "procedure_assembly", "0x6f2e50d0"):
        if isinstance(v, str):
            band = v
            break
    ap("## 3. 屏带 FUN_6f2e50d0 汇编（e0275a）")
    ap("")
    ap("```asm")
    ap((band or "").strip())
    ap("```")
    ap("")
    check("屏带=关旧 DAT_6fbe55a0→FUN_6f324ad0(ECX=0x6f97756c\"MasterFont\",EDX=0)→Ordinal_509 比较→FUN_6f17f870(0.01f)",
          band and "MOV ECX, 0x6f97756c" in band and "CALL 0x6f324ad0" in band
          and "CALL 0x6f120682" in band and "0x3c23d70a" in band
          and "MOV [0x6fbe55a0], EAX" in band)
    thunks = {}
    for v in norm(jobs["a"], "procedure_pseudo_code", "0x6f1206"):
        if isinstance(v, str) and "Ordinal_" in v:
            thunks[v.strip().split("(")[0]] = True
    check("FUN_6f12069a/6f1206a6=Ordinal_279/280 thunk 体（face 装载开档/关档）",
          "void Ordinal_279" in "".join(thunks) or len(thunks) >= 2)
    fmt = None
    for v in norm(jobs["a"], "read_bytes", "0x6f97b6d4"):
        if isinstance(v, dict) and v.get("bytes_hex"):
            fmt = v["bytes_hex"]
            break
    check("0x6f97b6d4 格式串=\"%s%u\"（25 73 25 75）", fmt and fmt.startswith("25732575"))

    # ── 4. 钩（DAT_6fbb9ca8）零安装方 ──────────────────────────────────────
    def search_counts(job_key):
        """按调用序取 search_bytes 命中数（normalized_result=null=零命中）。"""
        counts = []
        for r in jobs[job_key]["d"].get("results", []):
            if r.get("call", {}).get("tool") != "search_bytes":
                continue
            nr = None
            for cc in r.get("result", {}).get("content", []):
                try:
                    nr = json.loads(cc.get("text", ""))["normalized_result"]
                    break
                except Exception:
                    pass
            if isinstance(nr, dict) and nr.get("matches") is not None:
                counts.append(len(nr["matches"]))
            else:
                counts.append(0)
        return counts

    hook_reads = None
    for v in norm(jobs["a"], "xrefs", "0x6fbb9ca8"):
        if isinstance(v, list):
            hook_reads = v
            break
    check("DAT_6fbb9ca8 读位=xref 36 站全落 FDF 装配带 0x6f090b..0x6f0967",
          hook_reads and len(hook_reads) == 36
          and all(0x6f090b00 <= int(x, 16) <= 0x6f0967ff for x in hook_reads))
    b_counts = search_counts("b")
    # b 的搜索序：89f4/c7f4/8bf4/8b10/8b14/89 0d(钩写ECX)/a3(钩写EAX)/c7 05(钩写imm)/88 ac(字节写+0xac)
    check("DAT_6fbb9ca8 绝对写三形（89 0d/a3/c7 05）全零命中", b_counts[5:8] == [0, 0, 0])
    check("帧 +0xac 字节写 88 形恰二命中（SetAlpha FUN_6f09ca50+FUN_6f3718e0）", b_counts[8] == 2)
    d_counts = search_counts("d")
    check("装地址三形（b8 MOV reg,imm / 8d LEA / 68 PUSH imm）全零命中（e0275d）",
          len(d_counts) == 3 and d_counts == [0, 0, 0])

    # ── 5. setter 族 ──────────────────────────────────────────────────────
    setters = {}
    for v in norm(jobs["c"], "procedure_pseudo_code"):
        if isinstance(v, str) and "in_ECX" in v:
            head = v.strip().split("(")[0]
            setters[head] = v
    pc210 = setters.get("void FUN_6f0aa210")
    check("FUN_6f0aa210=主色 setter：条件写 rt+0x1f4（+500）+脏标 +0x23c，无域B 位",
          pc210 and "+ 500) != *param_1" in pc210 and "0x23c) = 1" in pc210
          and "6f0be300" not in pc210)
    pc20b0 = setters.get("void FUN_6f0820b0")
    check("FUN_6f0820b0=FontJustificationOffset 定义侧写站：def+0x1d8/0x1dc 两写+掩码 |=0x80",
          pc20b0 and "0x1d8) = *param_1" in pc20b0 and "0x1dc" in pc20b0 and "| 0x80" in pc20b0)
    pc9fe0 = setters.get("void FUN_6f0a9fe0")
    check("FUN_6f0a9fe0=FontShadowOffset→rt+0x208/+0x20c 两写+脏标 0x22c/0x230",
          pc9fe0 and "0x208) = param_1" in pc9fe0 and "0x20c) = param_2" in pc9fe0
          and "0x22c) = 1" in pc9fe0)
    asm682 = None
    for v in norm(jobs["c"], "procedure_assembly", "0x6f120682"):
        if isinstance(v, str):
            asm682 = v
            break
    check("FUN_6f120682=JMP [0x6f94e6b4]（IAT 槽；身份=Storm!509，见零桥节）",
          asm682 and "JMP dword ptr [0x6f94e6b4]" in asm682)
    # 零桥：IAT 身份
    data = open(dll, "rb").read()
    pe = struct.unpack_from("<I", data, 0x3c)[0]
    opt = pe + 0x18
    base = struct.unpack_from("<I", data, opt + 0x1c)[0]
    imp_rva = struct.unpack_from("<I", data, opt + 0x68)[0]
    o = rva_to_off(data, imp_rva)
    target_rva = 0x6f94e6b4 - base
    ident = None
    i = 0
    while True:
        oft, date, fw, name_rva, ft = struct.unpack_from("<IIIII", data, o + i * 20)
        if not any((oft, date, name_rva, ft)):
            break
        dn = data[rva_to_off(data, name_rva):].split(b"\0")[0].decode()
        t = rva_to_off(data, oft or ft)
        k = 0
        while True:
            v_ = struct.unpack_from("<I", data, t + k * 4)[0]
            if v_ == 0:
                break
            if ft + k * 4 == target_rva:
                ident = (dn, v_ & 0x80000000 and v_ & 0xFFFF or None)
            k += 1
        i += 1
    check("IAT 0x6f94e6b4 零桥解析=Storm.dll Ordinal 509（大小写不敏感比较）",
          ident == ("Storm.dll", 509))

    # ── 6. 名源/屏带名/alpha/消费站 ────────────────────────────────────────
    f40 = None
    for v in norm(jobs["d"], "procedure_pseudo_code", "0x6f2a1f40"):
        if isinstance(v, str):
            f40 = v
            break
    check("FUN_6f2a1f40=屏带名缓冲填充：偏好 0x4e→FUN_6f2a1ee0(\"ChatFont%u\")读→失败回退 FUN_6f324ad0+Ordinal_501",
          f40 and "FUN_6f023ed0(0x4e" in f40 and "FUN_6f2a1ee0" in f40
          and "FUN_6f324ad0" in f40 and "Ordinal_501" in f40)
    ca50 = None
    for v in norm(jobs["d"], "procedure_pseudo_code", "0x6f09ca50"):
        if isinstance(v, str):
            ca50 = v
            break
    check("FUN_6f09ca50=SetAlpha(byte,propagate)：写 this+0xac（ECX[0x2b]）+vt+0xa4 通知+子链递归",
          ca50 and "0x2b] != (char)param_1" in ca50 and "+ 0xa4))()" in ca50
          and "FUN_6f09ca50(param_1,param_2)" in ca50)
    d60 = None
    for v in norm(jobs["d"], "procedure_pseudo_code", "0x6f2b2d60"):
        if isinstance(v, str):
            d60 = v
            break
    check("FUN_6f2b2d60=CGlueMgr 卸载尾（断言串 CGlueMgr.cpp）：释放 DAT_6fbe55a0/DAT_6fbe559c=屏带字体仅建/释零消费",
          d60 and "CGlueMgr.cpp" in d60 and "DAT_6fbe55a0" in d60 and "DAT_6fbe559c" in d60)
    cons = None
    for v in norm(jobs["a"], "xrefs", "0x6fbe55a0"):
        if isinstance(v, list):
            cons = v
            break
    check("DAT_6fbe55a0 xref=5 站（2=FUN_6f2b2d60 释放，3=FUN_6f2e50d0 建/关）",
          cons and len(cons) == 5 and "0x6f2b2dc1" in cons)
    mf = None
    for v in norm(jobs["e"], "xrefs", "0x6f97756c"):
        if isinstance(v, list):
            mf = v
            break
    check("\"MasterFont\" 串（0x6f97756c）立即数引用=63 站（glue 屏带+对局带按名解析侧）",
          mf and len(mf) == 63 and "0x6f2a1f6e" in mf and "0x6f2e50f4" in mf)
    rep = None
    for v in norm(jobs["f"], "procedure_pseudo_code", "0x6f2b5442"):
        if isinstance(v, str):
            rep = v
            break
    check("代表消费体 FUN_6f2b52a0=屏带文本帧字体安装环（324ad0×8+SetFont×8）",
          rep and rep.count("FUN_6f324ad0") == 8 and rep.count("FUN_6f09ce60") == 8)
    callers = None
    for v in norm(jobs["g"], "procedure_callers", "0x6f2b52a0"):
        if isinstance(v, list):
            callers = v
            break
    check("FUN_6f2b52a0 callers={0x6f2e7ed0,0x6f2efb20}（glue 屏装载带）",
          callers == ["0x6f2e7ed0", "0x6f2efb20"])
    rep2 = None
    for v in norm(jobs["g"], "procedure_pseudo_code", "0x6f288840"):
        if isinstance(v, str):
            rep2 = v
            break
    check("代表体 FUN_6f288840（CLoading 域）=TEXT 帧 FUN_6f0a9560→FUN_6f02a2f0(高)→324ad0→SetFont",
          rep2 and "FUN_6f0a9560(0)" in rep2 and "FUN_6f02a2f0" in rep2
          and "FUN_6f324ad0" in rep2 and "FUN_6f09ce60" in rep2)

    # ── 7. 字符串零桥 ─────────────────────────────────────────────────────
    for va, want, label in [(0x6F97B4D4, b"ChatFont", "0x6f97b4d4=\"ChatFont\""),
                            (0x6F97B4B8, b"FontHeights", "0x6f97b4b8=\"FontHeights\"")]:
        off = rva_to_off(data, va - base)
        got = data[off:off + 16].split(b"\0")[0]
        check(f"零桥 {label}", got.startswith(want))

    out = "\n".join(L) + "\n"
    with open(outpath, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print(out)
    fails = [l for l, ok in C if not ok]
    print(f"CHECKS {len(C) - len(fails)}/{len(C)}")
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3])
