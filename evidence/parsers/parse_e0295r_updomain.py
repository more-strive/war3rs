#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""parse_e0295r_updomain.py — E-0295 增补注记六（w41 菜单像素面取证窗，2026-11-24）摘要提取 v1。

输入：evidence/raw/ 在档 raw（本窗 e0295r..ak 首轮 + 在库 e0295o/e0295q/e0297i/e0297b）。
输出：自足摘要（目标身份、地址/签名、结构布局、结论所依赖的 asm/伪码摘录、适用范围、
未决、双跑比对表）。全部结论由断言从 raw 提取，断言失败即非零退出、不写摘要。
up 公式不取手读：对 FUN_6f190210 的 asm 行做符号演算（多项式）提取。

用法: python -I parse_e0295r_updomain.py <输出摘要.txt> [--run2 清单.json]
  --run2：双跑清单（[{slug,run1,run2,same,calls,not_ok}]），给定时写入双跑比对表；
  run2 raw 不入库（沿 e0295o 先例），表内记 run2 文件名与逐 call 同哈希结论。
确定性：无时间戳；连续两次运行输出同 sha256。
"""
import hashlib
import json
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
BASELINE = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

JOB_SLUG = [
    ("r", "r-loadchain-identity", "out-20261124105507-e0295r-loadchain-identity-91u1.json"),
    ("s", "s-baseb", "out-20261124105513-e0295s-baseb-re5r.json"),
    ("t", "t-campair", "out-20261124105514-e0295t-campair-wktv.json"),
    ("u", "u-camera-class", "out-20261124105726-e0295u-camera-class-77x0.json"),
    ("v", "v-camera-ctor", "out-20261124105941-e0295v-camera-ctor-m123.json"),
    ("w", "w-camera-ctor-asm", "out-20261124110214-e0295w-camera-ctor-asm-1pzt.json"),
    ("x", "x-angle-semantics", "out-20261124110828-e0295x-angle-semantics-h8xk.json"),
    ("y", "y-angle-writers", "out-20261124111414-e0295y-angle-writers-33vl.json"),
    ("z", "z-baseb-callers", "out-20261124111939-e0295z-baseb-callers-lvbh.json"),
    ("aa", "aa-base-writers", "out-20261124112044-e0295aa-base-writers-yiwo.json"),
    ("ab", "ab-setter-slots", "out-20261124112223-e0295ab-setter-slots-yfl8.json"),
    ("ac", "ac-slot11-posture", "out-20261124112929-e0295ac-slot11-posture-mu7g.json"),
    ("ad", "ad-posture-base", "out-20261124113012-e0295ad-posture-base-2q9p.json"),
    ("ae", "ae-content-callback", "out-20261124113305-e0295ae-content-callback-gdj5.json"),
    ("af", "af-content-draw-cb", "out-20261124113341-e0295af-content-draw-cb-9lpa.json"),
    ("ag", "ag-content-draw-cb2", "out-20261124113538-e0295ag-content-draw-cb2-u2ad.json"),
    ("ah", "ah-content-draw-body", "out-20261124114002-e0295ah-content-draw-body-2y2l.json"),
    ("ai", "ai-content-vt3", "out-20261124114148-e0295ai-content-vt3-rzox.json"),
    ("aj", "aj-spriteuber-vtable", "out-20261124114300-e0295aj-spriteuber-vtable-stvm.json"),
    ("ak", "ak-spriteuber-draw", "out-20261124114439-e0295ak-spriteuber-draw-88h8.json"),
    ("al", "al-modelband-baseb", "out-20261124130020-e0295al-modelband-baseb-ecu6.json"),
]
LIB_RAW = {
    "o": "out-20261123012227-e0295o-viewbasis-gb2j.json",
    "q": "out-20261123015158-e0295q-consts-1vfd.json",
    "e0297i": "out-20261119112034-e0297i-bandchannel-14pq.json",
    "e0297b": "out-20261119104455-e0297b-entryproj-mg4e.json",
}

FAILS = []
LOG = []


def check(name, cond, detail=""):
    line = "%s %s%s" % ("OK  " if cond else "FAIL", name, ("  " + detail) if detail else "")
    print(line)
    LOG.append(line)
    if not cond:
        FAILS.append(name)
    return cond


def payload(res):
    for c in (res or {}).get("content", []) or []:
        try:
            p = json.loads(c.get("text", ""))
        except Exception:
            continue
        if isinstance(p, dict):
            return p
    return {}


def load(path):
    """返回 calls 列表：dict(tool,args,norm,status,is_error) + file_sha256 + subject。"""
    data = json.loads(Path(path).read_text(encoding="utf-8"))
    out = {"file": Path(path).name, "file_sha256": hashlib.sha256(Path(path).read_bytes()).hexdigest(),
           "calls": [], "subject": None}
    for r in data.get("results", []) or []:
        call = r.get("call") or {}
        p = payload(r.get("result"))
        norm = p.get("normalized_result", p.get("result")) if "normalized_result" in p or "result" in p else p
        if p.get("error") or r.get("isError"):
            status = "error"
        elif norm in (None, "", [], {}):
            status = "empty"
        else:
            status = "ok"
        c = {"tool": call.get("tool"), "args": call.get("args") or {}, "norm": norm, "status": status}
        out["calls"].append(c)
        if c["tool"] == "open_binary" and isinstance(norm, dict):
            out["subject"] = norm.get("sha256")
    return out


R = {}


def find(prefix, tool, **match):
    for c in R[prefix]["calls"]:
        if c["tool"] != tool:
            continue
        if all(c["args"].get(k) == v for k, v in match.items()):
            return c
    return None


def asm(prefix, proc):
    c = find(prefix, "procedure_assembly", procedure=proc)
    return c["norm"] if c and c["status"] == "ok" else ""


def pseudo_items(prefix):
    out = {}
    for c in R[prefix]["calls"]:
        if c["tool"] == "batch_decompile" and isinstance(c["norm"], dict):
            for it in c["norm"].get("items", []) or []:
                proc = it.get("procedure") or {}
                if it.get("status") == "ok" and isinstance(it.get("pseudocode"), str):
                    out[proc.get("address")] = it["pseudocode"].replace("\r\n", "\n").strip("\n")
    return out


def xrefs(prefix, addr):
    c = find(prefix, "xrefs", address=addr)
    return c["norm"] if c and isinstance(c["norm"], list) else None


def read_hex(prefix, addr):
    c = find(prefix, "read_bytes", address=addr)
    return c["norm"]["bytes_hex"] if c and isinstance(c["norm"], dict) else None


def dwords(hexs):
    b = bytes.fromhex(hexs)
    return [struct.unpack_from("<I", b, i)[0] for i in range(0, len(b) - 3, 4)]


def lines(text, lo=None, hi=None):
    out = []
    for ln in text.split("\n"):
        m = re.match(r"^(0x[0-9a-f]+): (.*)$", ln)
        if not m:
            continue
        a = int(m.group(1), 16)
        if (lo is None or a >= lo) and (hi is None or a <= hi):
            out.append((a, m.group(2)))
    return out


# ---------- 多项式（符号演算 up 公式） ----------
def pmul(a, b):
    out = {}
    for ma, ca in a.items():
        for mb, cb in b.items():
            m = tuple(sorted(ma + mb))
            out[m] = out.get(m, 0.0) + ca * cb
    return {m: c for m, c in out.items() if c != 0.0}


def padd(a, b):
    out = dict(a)
    for m, c in b.items():
        out[m] = out.get(m, 0.0) + c
    return {m: c for m, c in out.items() if c != 0.0}


def pneg(a):
    return {m: -c for m, c in a.items()}


def pstr(a, varname):
    out = ""
    for m, c in sorted(a.items(), key=lambda kv: (len(kv[0]), kv[0])):
        body = "·".join(varname[v] for v in m) if m else "%g" % abs(c)
        term = ("" if (m and abs(c) == 1.0) else "%g·" % abs(c)) + body
        out = (("-" if c < 0 else "") + term) if not out else out + (" - " if c < 0 else " + ") + term
    return out or "0"


def derive_up(asm210, const_neg_mask, const_zero):
    """对 FUN_6f190210 的浮点段做符号演算。const_neg_mask=符号掩码值的字节串。"""
    X = {}
    up = {}
    neg = ("NEG",)
    for addr, ins in lines(asm210, 0x6f190289, 0x6f190359):
        m = re.match(r"^MOVSS XMM(\d), dword ptr \[ESI \+ 0x([0-9a-f]+)\]$", ins)
        if m:
            X[int(m.group(1))] = {(int(m.group(2), 16),): 1.0}
            continue
        m = re.match(r"^MOVSS XMM(\d), dword ptr \[0x([0-9a-f]+)\]$", ins)
        if m:
            X[int(m.group(1))] = {neg: 1.0} if int(m.group(2), 16) == 0x6f95a590 else {(): const_zero}
            continue
        m = re.match(r"^MOVAPS XMM(\d), XMM(\d)$", ins)
        if m:
            X[int(m.group(1))] = X[int(m.group(2))]
            continue
        m = re.match(r"^MULSS XMM(\d), (XMM(\d)|dword ptr \[0x[0-9a-f]+\])$", ins)
        if m:
            src = X[int(m.group(3))] if m.group(3) else {(): const_zero}
            X[int(m.group(1))] = pmul(X[int(m.group(1))], src)
            continue
        m = re.match(r"^ADDSS XMM(\d), XMM(\d)$", ins)
        if m:
            X[int(m.group(1))] = padd(X[int(m.group(1))], X[int(m.group(2))])
            continue
        m = re.match(r"^XORPS XMM(\d), XMM(\d)$", ins)
        if m and X.get(int(m.group(2))) == {neg: 1.0}:
            X[int(m.group(1))] = pneg(X[int(m.group(1))])
            continue
        m = re.match(r"^MOVSS dword ptr \[EBP \+ -0x(8|4|c)\], XMM(\d)$", ins)
        if m:
            up[{"c": "x", "8": "y", "4": "z"}[m.group(1)]] = X[int(m.group(2))]
    names = {0xf0: "cos(a0)", 0xf4: "sin(a0)", 0x140: "cos(a5)", 0x144: "sin(a5)",
             0x168: "cos(a6)", 0x16c: "sin(a6)"}
    return up, names


def expected_up():
    """手读对照式（E-0295 增补注记六判读）：a0x=cos(a0)…；返回 x/y/z 三个多项式。"""
    v = lambda off: {(off,): 1.0}
    a0x, a0y, c5, s5, a6x, a6y = v(0xf0), v(0xf4), v(0x140), v(0x144), v(0x168), v(0x16c)
    x = padd(pmul(s5, a6y), pmul(pneg(pmul(a0y, a6x)), c5))
    y = padd(pmul(pneg(a6x), s5), pmul(pneg(pmul(a0y, a6y)), c5))
    z = pmul(c5, a0x)
    return {"x": x, "y": y, "z": z}


def main():
    sys.stdout = __import__("io").TextIOWrapper(sys.stdout.buffer, encoding="utf-8")
    out_path = sys.argv[1]
    run2 = None
    if "--run2" in sys.argv:
        run2 = json.loads(Path(sys.argv[sys.argv.index("--run2") + 1]).read_text(encoding="utf-8"))
    for key, slug, fn in JOB_SLUG:
        R[key] = load(RAW / fn)
    for key, fn in LIB_RAW.items():
        R[key] = load(RAW / fn)

    # ── 目标身份 ──
    subj_ok = all(R[k]["subject"] == BASELINE for k, _s, _f in JOB_SLUG)
    check("A1 二十一份 raw subject sha256 逐份=基准", subj_ok)
    not_ok = [(k, c["tool"], c["args"]) for k, _s, _f in JOB_SLUG for c in R[k]["calls"] if c["status"] != "ok"]
    not_ok += [(k, c["tool"], it.get("address")) for k, _s, _f in JOB_SLUG for c in R[k]["calls"]
               if c["tool"] == "batch_decompile" and isinstance(c["norm"], dict)
               for it in c["norm"].get("items", []) or [] if it.get("status") != "ok"]

    # ── A2..A4 装载链 ──
    a = asm("r", "0x6f133540")
    check("A2 FUN_6f133540 记录指针=[[doc+0x104]+[doc+0x110][idx]*4] 尾跳 FUN_6f04f200",
          "MOV EAX, dword ptr [ECX + 0x104]" in a and "MOV ECX, dword ptr [EAX + EDX*0x4]" in a
          and a.rstrip().endswith("JMP 0x6f04f200"))
    a = asm("r", "0x6f04f200") + asm("r", "0x6f04f1e0")
    check("A3 FUN_6f04f200=取柄（ECX==0→0；否则原样返回并 [EAX+4]+1）",
          "TEST ECX, ECX" in a and "INC dword ptr [EAX + 0x4]" in a and "MOV EAX, ECX" in a)
    a = asm("r", "0x6f185810")
    check("A4 FUN_6f185810 模型=*(外层+0x20)，idx<[model+0x100] 后尾跳 FUN_6f133540",
          "MOV ECX, dword ptr [EDI + 0x20]" in a and "CALL 0x6f133600" in a and "CMP ESI, EAX" in a
          and "JMP 0x6f133540" in a)

    # ── A7/A8 构造 ──
    a = asm("w", "0x6f18fb70")
    pairs = []
    for (_addr, ins) in lines(a):
        m = re.match(r"^LEA ECX, \[ESI \+ (0x[0-9a-f]+)\]$", ins)
        if m:
            pairs.append([int(m.group(1), 16), None])
        m = re.match(r"^LEA EAX, \[EDI \+ (0x[0-9a-f]+)\]$", ins)
        if m and pairs:
            pairs[-1][1] = int(m.group(1), 16)
    check("A7 FUN_6f18fb70 PUSH 0x170+\"HCAMERA\"(0x6f964ab8) 分配；九轨 vt+0xc 收 &src[T+0x1c]",
          "PUSH 0x170" in a and "PUSH 0x6f964ab8" in a and "CALL 0x6f120628" in a
          and len(pairs) == 9 and all(t is not None and s == t + 0x1c for t, s in pairs),
          "T=[%s]" % ",".join(hex(t) for t, _s in pairs))
    st = find("r", "search_strings")["norm"]
    names = {s["value"]: s["address"] for s in st}
    check("A8 串 'HCAMERA'@0x6f964ab8 / RTTI '.?AVCCamera@@'@0x6fb81d80",
          names.get("HCAMERA") == "0x6f964ab8" and names.get(".?AVCCamera@@") == "0x6fb81d80")

    # ── A9/A10 CCamera ctor ──
    a = asm("w", "0x6f18f180")
    vt = {0: 0x6f964aac} if "MOV dword ptr [ESI], 0x6f964aac" in a else {}
    regs = {"ESI": 0}
    for _addr, ins in lines(a):
        m = re.match(r"^LEA (ECX|EBX|EDI|EAX), \[ESI\]$", ins)
        if m:
            regs[m.group(1)] = 0
        m = re.match(r"^LEA (ECX|EBX|EDI|EAX), \[ESI \+ (0x[0-9a-f]+)\]$", ins)
        if m:
            regs[m.group(1)] = int(m.group(2), 16)
        m = re.match(r"^MOV dword ptr \[(ECX|EBX|EDI|EAX|ESI)( \+ (0x[0-9a-f]+))?\], (0x6f[0-9a-f]+)$", ins)
        if m:
            vt[regs[m.group(1)] + (int(m.group(3), 16) if m.group(3) else 0)] = int(m.group(4), 16)
    exp_vt = {0x20: 0x6f96476c, 0x48: 0x6f96476c, 0x70: 0x6f964644, 0x90: 0x6f964644, 0xb0: 0x6f964644,
              0xd0: 0x6f964a98, 0xf8: 0x6f964a98, 0x120: 0x6f964a98, 0x148: 0x6f964a98}
    check("A9 CCamera ctor：*this=CCamera::vftable 0x6f964aac；九轨 vtable（C3Vector×2=0x6f96476c/float×3=0x6f964644/CAngle×4=0x6f964a98）",
          vt.get(0) == 0x6f964aac and all(vt.get(k) == v for k, v in exp_vt.items()) and len(vt) == 10,
          "落位=%s" % ",".join("%x=%x" % kv for kv in sorted(vt.items())))
    reg = []
    cur_id = None
    for _addr, ins in lines(a, 0x6f18f5d6, 0x6f18f662):
        m = re.match(r"^PUSH 0x([0-9a-f]+)$", ins)
        if m:
            cur_id = int(m.group(1), 16)
        m = re.match(r"^LEA EAX, \[ESI \+ (0x[0-9a-f]+)\]$", ins)
        if m and cur_id is not None:
            reg.append((int(m.group(1), 16), cur_id))
            cur_id = None
        m = re.match(r"^PUSH (EBX|EDI)$", ins)
        if m and cur_id is not None:
            reg.append((regs[m.group(1)], cur_id))
            cur_id = None
    exp_reg = [(0x20, 7), (0x48, 8), (0x70, 1), (0x90, 2), (0xb0, 3), (0xd0, 0), (0xf8, 4), (0x120, 5), (0x148, 6)]
    check("A10 managed id↔轨偏移 7@20 8@48 1@70 2@90 3@b0 0@d0 4@f8 5@120 6@148", reg == exp_reg, str(reg))
    ang = []
    base = None
    for _addr, ins in lines(a, 0x6f18f300, 0x6f18f5ce):
        m = re.match(r"^LEA (EAX|EBX|EDI), \[ESI \+ (0x[0-9a-f]+)\]$", ins)
        if m:
            base = int(m.group(2), 16)
        m = re.match(r"^CALL 0x6f18e9c0$", ins)
        if m and base is not None and (not ang or ang[-1][0] != base):
            ang.append([base, None, None])
        m = re.match(r"^(?:MOVSS dword ptr \[[A-Z]+ \+ 0x24\], XMM0|MOVSS dword ptr \[ESI \+ 0x16c\], XMM0)$", ins)
        if m and ang:
            ang[-1][1] = "sin"
        m = re.match(r"^(?:MOVSS dword ptr \[[A-Z]+ \+ 0x20\], XMM0|MOVSS dword ptr \[ESI \+ 0x168\], XMM0)$", ins)
        if m and ang:
            ang[-1][2] = "cos"
    check("A11 四 CAngle（@d0/f8/120/148）：缺省角经 FUN_6f18e9c0 归一；sin→轨+0x24、cos→轨+0x20",
          [x[0] for x in ang] == [0xd0, 0xf8, 0x120, 0x148] and all(x[1] == "sin" and x[2] == "cos" for x in ang))
    an = {c["args"]["address"]: c["norm"] for c in R["z"]["calls"] if c["tool"] == "address_name"}
    check("A12 导入名：0x6f771fb6=sin / 0x6f77212e=cos（MSVCR120 libm_sse2_*_precise）",
          "sin_precise" in str(an.get("0x6f771fb6")) and "cos_precise" in str(an.get("0x6f77212e")))
    c2 = struct.unpack("<f", bytes.fromhex(read_hex("y", "0x6fb689e4"))[:4])[0]
    c3 = struct.unpack("<f", bytes.fromhex(read_hex("y", "0x6fb689e4"))[4:8])[0]
    check("A13 [0x6fb689e4]=2π=%r、[0x6fb689e8]=缺省 fov 角静态初值=%r rad（π/2）" % (c2, c3),
          abs(c2 - 6.2831855) < 1e-5 and abs(c3 - 1.5707964) < 1e-5)
    pi_ = {k: v for k, v in pseudo_items("y").items()}
    p = pi_.get("0x6f1901a0", "")
    check("A14 CAngle::SetStatic FUN_6f1901a0：归一→变则置脏 8→sin(+0x24)/cos(+0x20)",
          "FUN_6f18e9c0(*param_1)" in p and "| 8" in p and "in_ECX + 0x24" in p and "in_ECX + 0x20" in p)

    # ── A15 转换站 ──
    a = asm("y", "0x6f13f240")
    seq = [ins for _addr, ins in lines(a, 0x6f13f2c6, 0x6f13f33f)]
    txt = "\n".join(seq)
    check("A15 FUN_6f13f240 EDX=4←[EDI-4](节点+0x5c=fov) / 2←[EDI](+0x60=far) / 3←[EDI+4](+0x64=near)",
          "MOVSS XMM0, dword ptr [EDI + -0x4]" in txt and "MOV EDX, 0x4" in txt
          and "MOVSS XMM0, dword ptr [EDI]" in txt and "MOV EDX, 0x2" in txt
          and "MOVSS XMM0, dword ptr [EDI + 0x4]" in txt and "MOV EDX, 0x3" in txt)
    check("A16 FUN_6f13f240 EDX=5 ← 0.0f（roll 轨静态置零）",
          "MOV EDX, 0x5" in txt and "MOV dword ptr [ESP], 0x0" in txt)
    check("A17 FUN_6f13f240 FUN_6f18ec20：EDX=7←[EDI-0x10](节点+0x50=position) / 8←[EDI+0x38](+0x98=target)，flags=0",
          "LEA EAX, [EDI + -0x10]" in txt and "MOV EDX, 0x7" in txt
          and "LEA EAX, [EDI + 0x38]" in txt and "MOV EDX, 0x8" in txt and txt.count("PUSH 0x0") >= 2)

    # ── A18 up 公式（符号演算） ──
    neg_hex = read_hex("q", "0x6f95a590")
    q = read_hex("q", "0x6f950d80")
    const_zero = struct.unpack("<f", bytes.fromhex(q)[4:8])[0]  # 0x6f950d84
    up, upnames = derive_up(asm("o", "0x6f190210"), neg_hex, const_zero)
    exp_up = expected_up()
    check("A18 up 符号演算=手读对照式（a0/a5/a6=轨 id0/5/6 角）：up.x=%s ; up.y=%s ; up.z=%s"
          % tuple(pstr(up[k], upnames) for k in ("x", "y", "z")), up == exp_up)

    # ── A19 静态写站轨号普查 ──
    xs50 = set(xrefs("y", "0x6f18ed50"))
    xs20 = set(xrefs("y", "0x6f18ec20"))
    slot = {}
    for c in R["ab"]["calls"]:
        if c["tool"] != "read_bytes" or not isinstance(c["norm"], dict):
            continue
        site = int(c["norm"]["address"], 16) + 28
        b = bytes.fromhex(c["norm"]["bytes_hex"])
        idx = [i for i in range(len(b) - 4) if b[i] == 0xBA]
        edx = int.from_bytes(b[idx[-1] + 1:idx[-1] + 5], "little") if idx else None
        slot.setdefault("ed50" if hex(site) in xs50 else "ec20", []).append((site, edx))
    hist = {k: {} for k in slot}
    for k, v in slot.items():
        for _s, e in v:
            hist[k][e] = hist[k].get(e, 0) + 1
    roll = sorted(hex(s) for k in slot for s, e in slot[k] if e == 5)
    check("A19 写站普查 FUN_6f18ed50×%d FUN_6f18ec20×%d；轨#5 写站=%s"
          % (len(xs50), len(xs20), ",".join(roll)), len(xs50) == 55 and len(xs20) == 33, str(hist))
    pi_ = pseudo_items("ab")
    p = pi_.get("0x6f0956b0", "")
    check("A20 帧自定义相机 FUN_6f0956b0：bit2→#2(far) bit0→#8(target) bit1→#5(度×π/180) +0x2c==1→#7 否则 #6/#1",
          "3.1415927" in p and "/ 180.0" in p and "0x2c) == 1" in p and "FUN_6f0a2570" in p)
    check("A21 FUN_6f0956b0 callers 唯一=0x6f092ad4", xrefs("ac", "0x6f0956b0") == ["0x6f092ad4"])

    # ── A22 基 B ──
    a510 = asm("s", "0x6f13a510")
    check("A22 FUN_6f13a510 三分支：A [+0x104]≠0→FUN_6f0e3920；B 调色板≠0→基B←条目 0x30B 原样；C 恒等→基B",
          "MOV ECX, dword ptr [EDI + 0x104]" in a510 and "CALL 0x6f0e3920" in a510
          and "MOVDQU XMM0, xmmword ptr [EAX + 0x20]" in a510 and "CALL 0x6f0e39e0" in a510
          and "LEA ECX, [EBP + -0x6c]" in a510 and "CALL 0x6f0a3d80" in a510)
    pi_ = pseudo_items("s")
    check("A23 FUN_6f0a3d80=3×4 恒等初始化", "*in_ECX = 0x3f800000" in pi_.get("0x6f0a3d80", "")
          and "in_ECX[8] = 0x3f800000" in pi_.get("0x6f0a3d80", ""))
    a0e0 = asm("s", "0x6f13a0e0")
    check("A24 FUN_6f13a0e0 门 [ctx+0x10]==0 ∧ 旗字节≠0；尾 [+0x104]==0 → 基B 复位恒等（0x6f13a12d）",
          "CMP dword ptr [EDI + 0x10], 0x0" in a0e0 and "CMP byte ptr [EAX + ESI*0x8 + 0x3], 0x0" in a0e0
          and "CMP dword ptr [EBX + 0x104], 0x0" in a0e0 and "CALL 0x6f0a3d80" in a0e0 and "CALL 0x6f0e39e0" in a0e0)
    a = asm("s", "0x6f0ead80")
    comp = [ins for _addr, ins in lines(a, 0x6f0eb1e5, 0x6f0eb218)]
    check("A25 复合站字节：A=lea[EDI+0x13c](push) B=lea edx[EDI+0x16c] out=lea ecx[ESP+0x3c]→FUN_6f1aa2b0→FUN_6f0f0f30→清 +0xbe0",
          comp[:6] == ["CMP dword ptr [EDI + 0xbe0], 0x0", "JNZ 0x6f0eb1f6", "MOV EAX, dword ptr [ESP + 0x10]",
                       "TEST EAX, EAX", "JZ 0x6f0eb222", "LEA EAX, [EDI + 0x13c]"]
          and "LEA EDX, [EDI + 0x16c]" in comp and "LEA ECX, [ESP + 0x3c]" in comp
          and "CALL 0x6f1aa2b0" in comp and "CALL 0x6f0f0f30" in comp)
    a = asm("s", "0x6f1aa2b0")
    check("A26 FUN_6f1aa2b0 头：A=[EBP+8] B=EDX；out[0]=A[0]·B[0]+A[0xc]·B[4]+A[0x18]·B[8]",
          lines(a)[0][1] == "PUSH EBP" and "MOV EAX, dword ptr [EBP + 0x8]" in a
          and "MOVSS XMM4, dword ptr [EDX + 0x4]" in a and "MOVSS XMM1, dword ptr [EAX]" in a
          and "MULSS XMM0, XMM4" in a and "MULSS XMM1, XMM2" in a)
    a = asm("s", "0x6f175550")
    pres = dict(lines(a, 0x6f17572a, 0x6f175796))
    check("A27 呈现环每视口：FUN_6f0e3980(视口)→基B←[0x6f95ac20]×3 恒等(0x6f17575f)→基A(0x6f175796)",
          pres.get(0x6f17572a) == "CALL 0x6f0e3980" and pres.get(0x6f17575f) == "CALL 0x6f0e39e0"
          and pres.get(0x6f175796) == "CALL 0x6f0e3970"
          and sum(1 for _a, i in lines(a, 0x6f17572f, 0x6f17575f) if "0x6f95ac20" in i) == 3)
    idrow = dwords(read_hex("q", "0x6f95ac20"))
    check("A28 [0x6f95ac20]={1,0,0,0}（恒等行常量）", idrow == [0x3f800000, 0, 0, 0])
    wa = xrefs("aa", "0x6f0e3970")
    wb = xrefs("s", "0x6f0e39e0")
    check("A29 基 A 包装 FUN_6f0e3970 全库 %d 站 / 基 B 包装 FUN_6f0e39e0 全库 %d 站；槽体仅经 vtable 引用"
          % (len(wa), len(wb)), len(wa) == 16 and len(wb) == 17
          and xrefs("aa", "0x6f0f11b0") == ["0x6f95d9b0"] and xrefs("aa", "0x6f0f12c0") == ["0x6f95d9b4"]
          and xrefs("aa", "0x6f0e71a0") == ["0x6f0ed98f", "0x6f0f11b9", "0x6f95d788"]
          and xrefs("aa", "0x6f0e7230") == ["0x6f0edc2b", "0x6f0f12c9", "0x6f95d78c"])
    a = asm("ad", "0x6f87abc1")
    check("A30 FUN_6f87a9d0 基B/基A 实参=静态恒等常量 0x6fbf16b8（0x6f87abb7/0x6f87abc1）",
          "MOV ECX, 0x6fbf16b8" in a and "CALL 0x6f0e39e0" in a and "CALL 0x6f0e3970" in a)

    # ── A31 相机对 ──
    a = asm("t", "0x6f18e700")
    check("A31 FUN_6f18e700：ESI=[[ECX+0x10]+EDX*4]（第 EDX 号 TManaged）；出参←轨 +0x1c 12B",
          "MOV EAX, dword ptr [ECX + 0x10]" in a and "MOV ESI, dword ptr [EAX + EDX*0x4]" in a
          and "MOVQ XMM0, qword ptr [ESI + 0x1c]" in a and "MOV EAX, dword ptr [ESI + 0x24]" in a)
    a = asm("e0297b", "0x6f76f9b0")
    l = lines(a, 0x6f76f9b8, 0x6f76fa0a)
    k160 = [i for i, (_a, x) in enumerate(l) if x == "CALL 0x6f190160"][0]
    check("A32 FUN_6f76f9b0：EDI=ECX(this)；FUN_6f18ea90(EDX=8)→[EBP-0xc]；(EDX=7)→[EBP-0x18]；FUN_6f190160(ECX=EDI,EDX=rect)",
          [x for _a, x in l if x.startswith("MOV EDX, 0x")] == ["MOV EDX, 0x8", "MOV EDX, 0x7"]
          and [x for _a, x in l if x in ("LEA EAX, [EBP + -0xc]", "LEA EAX, [EBP + -0x18]")]
          == ["LEA EAX, [EBP + -0xc]", "LEA EAX, [EBP + -0x18]"]
          and any(x == "MOV EDI, ECX" for _a, x in l)
          and [x for _a, x in l[k160 - 3:k160]] == ["PUSH 0x0", "MOV EDX, ESI", "MOV ECX, EDI"])
    a = asm("ac", "0x6f2d8110")
    l = dict(lines(a, 0x6f2d8193, 0x6f2d81d4))
    check("A33 槽11 FUN_6f2d8110：读 cam #7/#8 → 写姿态对象[0x6fbe559c] #1/#0 → FUN_6f33d280（不写相机）",
          l.get(0x6f2d8193) == "CALL 0x6f18ea90" and l.get(0x6f2d81a3) == "CALL 0x6f18ea90"
          and l.get(0x6f2d81b9) == "CALL 0x6f18ec20" and l.get(0x6f2d81cc) == "CALL 0x6f18ec20"
          and l.get(0x6f2d81a8) == "MOV ECX, dword ptr [0x6fbe559c]" and l.get(0x6f2d81b4) == "MOV EDX, 0x1"
          and l.get(0x6f2d81ca) == "XOR EDX, EDX")

    # ── A34 内容绘制链 ──
    a = asm("ae", "0x6f0caa90")
    check("A34 FUN_6f0caa90：ctx={content,α,cam=[EBP+0x10],0}；EDX=0x6f0cb4a0→FUN_6f1854a0(ECX=content)",
          "MOV EDX, 0x6f0cb4a0" in a and "MOV dword ptr [EBP + -0x10], EAX" in a and "CALL 0x6f1854a0" in a)
    a = asm("ai", "0x6f184f00")
    check("A35 FUN_6f184f00 薄壳：PUSH 0/[EBP+0xc]/EDX(cam)/ECX 后 CALL [vt+0xc]",
          "PUSH 0x0" in a and "PUSH EDX" in a and "CALL dword ptr [EAX + 0xc]" in a)
    vt = dwords(read_hex("aj", "0x6f96485c"))
    check("A36 CSpriteUber_ vtable 0x6f96485c 槽3(+0xc)=%s" % hex(vt[3]), vt[3] == 0x6f182300)
    p = pseudo_items("ak").get("0x6f182300", "")
    check("A37 CSpriteUber_::Draw FUN_6f182300：FUN_6f18ea90×2 取相机对→FUN_6f12f0a0(scale,相机对)（节点求值，非设备基）",
          "FUN_6f18ea90(&local_14)" in p and "FUN_6f18ea90(&local_20)" in p
          and "FUN_6f12f0a0(*(undefined4 *)(in_ECX + 0xe8),&local_14,&local_20)" in p)
    hx = read_hex("ag", "0x6f0cb4a0")
    b = bytes.fromhex(hx)
    rel = int.from_bytes(b[0x16 + 1:0x16 + 5], "little", signed=True)
    tgt = 0x6f0cb4a0 + 0x16 + 5 + rel
    check("A38 0x6f0cb4a0（Ghidra 无函数定义，字节直读）CALL 目标=%s（=A35 薄壳）" % hex(tgt), tgt == 0x6f184f00
          and b[0] == 0x56 and b[1] == 0x57 and b[2:4] == b"\x8b\xf2")
    a = asm("ak", "0x6f182300")
    l = lines(a, 0x6f182471, 0x6f1824d2)
    check("A43 CSpriteUber_::Draw asm：param_2≠0→以 param_2 为轨宿主；否则 FUN_6f133540(*(this+0x20), param_3)；读序 EDX=7(eye)→[EBP-0x10]、EDX=8(target)→[EBP-0x1c]",
          "TEST ESI, ESI" in a and "MOV ECX, dword ptr [EDI + 0x20]" in a and "CALL 0x6f133540" in a
          and [x for _a, x in l if x in ("MOV EDX, 0x7", "MOV EDX, 0x8", "LEA EAX, [EBP + -0x10]", "LEA EAX, [EBP + -0x1c]")]
          == ["MOV EDX, 0x7", "LEA EAX, [EBP + -0x10]", "LEA EAX, [EBP + -0x1c]", "MOV EDX, 0x8",
              "LEA EAX, [EBP + -0x10]", "MOV EDX, 0x7", "LEA EAX, [EBP + -0x1c]", "MOV EDX, 0x8"])
    calls = set(x[len("CALL "):] for _a, x in lines(a) if x.startswith("CALL 0x"))
    check("A44 CSpriteUber_::Draw 全体 CALL 目标（%d 个）不含任何基/投影安装体" % len(calls),
          not (calls & {"0x6f0e3970", "0x6f0e39e0", "0x6f0e3940", "0x6f0e3920", "0x6f190160", "0x6f190210",
                        "0x6f0e7230", "0x6f0e71a0"})
          and {"0x6f18ea90", "0x6f12f0a0", "0x6f133540"} <= calls, " ".join(sorted(calls)))
    l9 = [x for _a, x in lines(a, 0x6f18251e, 0x6f18253d)]
    check("A45 Draw 的 FUN_6f12f0a0 实参：(scale=[this+0xe8], &[EBP-0x10]=eye, &[EBP-0x1c]=target)，ECX=[this+0x20]",
          l9[:3] == ["MOVSS XMM0, dword ptr [EDI + 0xe8]", "LEA EAX, [EBP + -0x1c]", "PUSH EAX"]
          and l9[3:6] == ["LEA EAX, [EBP + -0x10]", "PUSH EAX", "PUSH ECX"]
          and l9[6:8] == ["MOV ECX, dword ptr [EDI + 0x20]", "LEA EDX, [EBP + 0xffffff78]"]
          and l9[8:10] == ["MOVSS dword ptr [ESP], XMM0", "CALL 0x6f12f0a0"])
    a = asm("ai", "0x6f184f00")
    l4 = [x for _a, x in lines(a)]
    check("A46 FUN_6f184f00 透传：PUSH 0 / [EBP+0xc] / EDX / ECX 后 α 覆首槽 ⇒ Draw 实参=(α, this, 第三参, 0)",
          l4[2:8] == ["MOV EAX, dword ptr [ECX]", "MOVSS XMM0, dword ptr [EBP + 0x8]", "PUSH 0x0",
                      "PUSH dword ptr [EBP + 0xc]", "PUSH EDX", "PUSH ECX"]
          and l4[8:10] == ["MOVSS dword ptr [ESP], XMM0", "CALL dword ptr [EAX + 0xc]"])
    a = asm("ac", "0x6f0a3880")
    check("A39 FUN_6f0a3880：门 首参≠0∧[content+0x1a0]≠0 → FUN_6f18ed50(ECX=首参, EDX=2, [content+0x114]×f)",
          "CMP dword ptr [ECX + 0x1a0], 0x0" in a and "MOVSS XMM0, dword ptr [ECX + 0x114]" in a
          and "MOV EDX, 0x2" in a and "MULSS XMM0, dword ptr [EBP + 0xc]" in a)
    p = pseudo_items("e0297i").get("0x6f13ef60", "")
    check("A40 0x164 类=CRibbonEmitter：FUN_6f13ef60 分配串 s___AVCRibbonEmitter___6fb7fdac×param_1*0x164 + FUN_6f19a4c0/FUN_6f19aa80",
          "s___AVCRibbonEmitter___6fb7fdac" in p and "param_1 * 0x164" in p and "FUN_6f19a4c0" in p and "FUN_6f19aa80" in p)
    p = pseudo_items("x").get("0x6f1320d0", "")
    check("A41 FUN_6f1320d0=模型相机表拷贝（+0x100 计数/+0x104 数组，逐项 FUN_6f18fb70）",
          "+ 0x100" in p and "+ 0x104" in p and "FUN_6f18fb70" in p)
    p = pseudo_items("z").get("0x6f2d7cc0", "")
    check("A42 FUN_6f2d7cc0=UI 正交绘制体（FUN_6f190000→基B 恒等→两 quad）", "FUN_6f190000" in p and "FUN_6f0e39e0" in p)

    ident = {}
    for proc, lo, hi, site in (("0x6f13a780", 0x6f13a7f2, 0x6f13a816, 0x6f13a816),
                               ("0x6f0df070", 0x6f0df169, 0x6f0df18a, 0x6f0df18a)):
        l = lines(asm("al", proc), lo, hi)
        ident[site] = (sum(1 for _a, x in l if "0x6f95ac20" in x) == 3 and l[-1][1] == "CALL 0x6f0e39e0")
    l = dict(lines(asm("al", "0x6f19dff0"), 0x6f19dff0, 0x6f19e1b9))
    ident["dff0"] = (sum(1 for _a, x in lines(asm("al", "0x6f19dff0"), 0x6f19e00c, 0x6f19e076) if "0x6f95ac20" in x) == 9
                     and l.get(0x6f19e0a3) == "LEA ECX, [EBP + -0x64]" and l.get(0x6f19e0a6) == "CALL 0x6f0e39e0"
                     and l.get(0x6f19e0ab) == "LEA ECX, [EBP + -0x64]" and l.get(0x6f19e0ae) == "CALL 0x6f0e3970"
                     and l.get(0x6f19e19b) == "LEA ECX, [EBP + 0xffffff6c]" and l.get(0x6f19e1b1) == "CALL 0x6f0e39e0"
                     and l.get(0x6f19e1b6) == "LEA ECX, [EBP + -0x34]" and l.get(0x6f19e1b9) == "CALL 0x6f0e3970")
    check("A47 模型/粒子/设备带剩余基 B 站：FUN_6f13a780(0x6f13a816)/FUN_6f0df070(0x6f0df18a)=恒等行常量；"
          "FUN_6f19dff0 入口基B/基A←恒等[EBP-0x64]、收尾装回入口保存矩阵", all(ident.values()), json.dumps({hex(k) if isinstance(k, int) else k: v for k, v in ident.items()}))
    if FAILS:
        print("FAILED:", FAILS)
        return 1

    L = []
    L.append("E-0295 增补注记六——w41 菜单像素面取证窗 raw 定点提取摘要（parse_e0295r_updomain.py v1，2026-11-24）")
    L.append("目标 Game.dll sha256 %s（二十一份 raw 逐份钉同值）" % BASELINE)
    L.append("非 ok（如实计「未取得」，不作证据）：%d 处 %s" % (len(not_ok), json.dumps(not_ok, ensure_ascii=False)))
    L.append("")
    L.append("raw（首轮入库；sha256=文件哈希）：")
    for key, slug, fn in JOB_SLUG:
        L.append("  %s" % fn)
        L.append("      sha256 %s  calls=%d" % (R[key]["file_sha256"], len(R[key]["calls"])))
    L.append("  在库复用：%s" % "、".join(LIB_RAW.values()))
    if run2:
        L.append("")
        L.append("双跑比对（同 job 重投，逐 call 规范化摘要——只哈希 normalized_result；run2 raw 不入库，沿 e0295o 先例）：")
        for r in run2:
            L.append("  %-22s calls=%d not-ok=%d same=%s  run2=%s" % (
                r["slug"], r["calls"], r["not_ok"], r["same"], r["run2"]))
    L.append("")
    L.append("断言 %d 条全部 OK（提取即断言；任一失败即非零退出、不写摘要）：" % len(LOG))
    L.extend("  " + x for x in LOG)
    L.append("")
    L.append("一、相机记录类 CCamera（未决④ 结构答案）")
    L.append("  对象 0x170B（PUSH 0x170+\"HCAMERA\"）；+0x00 CCamera::vftable 0x6f964aac +0x04 引用计数 +0x0c 管理轨数 9 +0x10 TManaged* 数组")
    for t, s in pairs:
        L.append("  轨@+0x%03x ← 拷贝 ctor FUN_6f18fb70 以 &src[+0x%03x]（同轨求值结果）调 vt+0xc 置静态值" % (t, s))
    L.append("  managed id↔轨偏移：%s" % " ".join("%d@%x" % (i, o) for o, i in reg))
    L.append("  结果域：+0x3c=id7 position(eye)  +0x64=id8 target  +0x8c=id1  +0xac=id2 far  +0xcc=id3 near  +0xec=id0 角")
    L.append("            +0x114=id4 fov 角  +0x13c=id5 角  +0x164=id6 角；CAngle 轨内 +0x1c 角 +0x20 cos +0x24 sin")
    L.append("  up（对 FUN_6f190210 asm 的符号演算）：up.x=%s ; up.y=%s ; up.z=%s" % tuple(
        pstr(up[k], upnames) for k in ("x", "y", "z")))
    L.append("  转换站 FUN_6f13f240：#4←节点+0x5c(fov) #2←+0x60(far) #3←+0x64(near) #5←0.0f #7←+0x50(position) #8←+0x98(target)")
    L.append("  写站轨号直方图：%s" % json.dumps(hist, ensure_ascii=False))
    L.append("  轨 #5 写站（FUN_6f18ed50 EDX=5 / FUN_6f18ec20 EDX=5）：%s" % ",".join(roll))
    L.append("")
    L.append("二、摘录（结论所依赖的 asm/伪码，逐行取自 raw）")

    def ex(title, text, lo=None, hi=None):
        L.append("── %s" % title)
        for addr, ins in lines(text, lo, hi):
            L.append("  %x: %s" % (addr, ins))

    def exp(title, body, start=None, stop=None):
        L.append("── %s" % title)
        on = start is None
        for ln in body.split("\n"):
            if not on and start in ln:
                on = True
            if on:
                L.append("  " + ln)
            if on and stop and stop in ln:
                break

    ex("EX1 FUN_6f133540（取相机记录）", asm("r", "0x6f133540"))
    ex("EX2 FUN_6f04f1e0 / FUN_6f04f200（取柄）", asm("r", "0x6f04f1e0") + "\n" + asm("r", "0x6f04f200"))
    ex("EX3 FUN_6f185810", asm("r", "0x6f185810"))
    ex("EX4 FUN_6f18fb70 头（分配）", asm("w", "0x6f18fb70"), 0x6f18fb70, 0x6f18fbca)
    ex("EX5 FUN_6f18fb70 首轨与末轨（vt+0xc 收 &src[T+0x1c]）", asm("w", "0x6f18fb70"), 0x6f18fbe8, 0x6f18fc0a)
    ex("EX6 CCamera ctor 第四 CAngle（角 +0x1c→sin +0x24/cos +0x20）", asm("w", "0x6f18f180"), 0x6f18f52b, 0x6f18f5ce)
    ex("EX7 CCamera ctor managed id 注册尾段", asm("w", "0x6f18f180"), 0x6f18f5d6, 0x6f18f662)
    ex("EX8 转换站 FUN_6f13f240 每节点写站段", asm("y", "0x6f13f240"), 0x6f13f2be, 0x6f13f33f)
    exp("EX9 CAngle 静态写体 FUN_6f1901a0", pseudo_items("y").get("0x6f1901a0", ""))
    exp("EX10 帧自定义相机 FUN_6f0956b0", pseudo_items("ab").get("0x6f0956b0", ""))
    exp("EX11 FUN_6f13ef60（0x164 类=CRibbonEmitter 数组）", pseudo_items("e0297i").get("0x6f13ef60", ""), "FUN_6f13ef60", "FUN_6f19aa80();")
    exp("EX12 FUN_6f1320d0（模型相机表拷贝）", pseudo_items("x").get("0x6f1320d0", ""))
    ex("EX13 FUN_6f13a0e0（geoset 绘制门+基 B 复位）", asm("s", "0x6f13a0e0"))
    ex("EX14 FUN_6f13a510（基 B 三分支）", asm("s", "0x6f13a510"), 0x6f13a54c, 0x6f13a5ba)
    exp("EX15 FUN_6f0a3d80（3×4 恒等）", pseudo_items("s").get("0x6f0a3d80", ""))
    ex("EX16 复合站 FUN_6f0ead80", asm("s", "0x6f0ead80"), 0x6f0eb1e5, 0x6f0eb218)
    ex("EX17 FUN_6f1aa2b0 头（A=[EBP+8] B=EDX）", asm("s", "0x6f1aa2b0"), 0x6f1aa2b0, 0x6f1aa302)
    ex("EX18 呈现环 FUN_6f175550 每视口基 A/基 B", asm("s", "0x6f175550"), 0x6f17572a, 0x6f175796)
    ex("EX19 FUN_6f18e700（读第 EDX 号轨当前值）", asm("t", "0x6f18e700"))
    ex("EX20 FUN_6f76f9b0（相机对→带驱动）", asm("e0297b", "0x6f76f9b0"), 0x6f76f9b8, 0x6f76fa0a)
    ex("EX21 槽 11 FUN_6f2d8110 相机在场支", asm("ac", "0x6f2d8110"), 0x6f2d8155, 0x6f2d81d9)
    ex("EX22 FUN_6f0caa90（ctx 与回调指针）", asm("ae", "0x6f0caa90"))
    ex("EX23 FUN_6f184f00（虚槽 3 薄壳）", asm("ai", "0x6f184f00"))
    exp("EX24 CSpriteUber_::Draw FUN_6f182300 相机对段", pseudo_items("ak").get("0x6f182300", ""),
        "local_14 = 0x3f800000;", "FUN_6f12f0a0(")
    ex("EX24b CSpriteUber_::Draw asm（轨宿主选取+读序）", asm("ak", "0x6f182300"), 0x6f182471, 0x6f1824d2)
    ex("EX24c CSpriteUber_::Draw asm（FUN_6f12f0a0 实参）", asm("ak", "0x6f182300"), 0x6f18251e, 0x6f18253d)
    ex("EX25 FUN_6f0a3880", asm("ac", "0x6f0a3880"))
    ex("EX26 FUN_6f87a9d0 基 B/基 A 两站", asm("ad", "0x6f87abc1"), 0x6f87ab9c, 0x6f87abc1)
    L.append("── EX27 0x6f0cb4a0（Ghidra 无函数定义；read_bytes 字节直读，CALL 目标程序复算）")
    b = bytes.fromhex(read_hex("ag", "0x6f0cb4a0"))
    for i in range(0, 0x50, 16):
        L.append("  %x: %s" % (0x6f0cb4a0 + i, b[i:i + 16].hex(" ")))
    L.append("  0x6f0cb4b6: CALL 0x%x ; 0x6f0cb4d1: CALL 0x%x ; 0x6f0cb4e1: CALL 0x%x" % (
        0x6f0cb4bb + int.from_bytes(b[0x17:0x1b], "little", signed=True),
        0x6f0cb4d6 + int.from_bytes(b[0x32:0x36], "little", signed=True),
        0x6f0cb4e6 + int.from_bytes(b[0x42:0x46], "little", signed=True)))
    ex("EX29a FUN_6f13a780 基 B 站", asm("al", "0x6f13a780"), 0x6f13a7f2, 0x6f13a816)
    ex("EX29b FUN_6f0df070 基 B 站", asm("al", "0x6f0df070"), 0x6f0df169, 0x6f0df18a)
    ex("EX29c FUN_6f19dff0 入口基 A/基 B 装恒等", asm("al", "0x6f19dff0"), 0x6f19e00c, 0x6f19e0ae)
    ex("EX29d FUN_6f19dff0 收尾装回", asm("al", "0x6f19dff0"), 0x6f19e19b, 0x6f19e1b9)
    L.append("── EX28 基 A/基 B 写站全集（xrefs）")
    L.append("  FUN_6f0e3970(基 A 包装) ×%d：%s" % (len(wa), " ".join(wa)))
    L.append("  FUN_6f0e39e0(基 B 包装) ×%d：%s" % (len(wb), " ".join(wb)))
    L.append("  FUN_6f0e71a0(→ctx+0x13c)：%s ; FUN_6f0e7230(→ctx+0x16c)：%s ; 槽体 FUN_6f0f11b0/FUN_6f0f12c0 仅 vtable 引用 0x6f95d9b0/0x6f95d9b4" % (
        " ".join(xrefs("aa", "0x6f0e71a0")), " ".join(xrefs("aa", "0x6f0e7230"))))
    L.append("")
    L.append("适用范围：帧树 +0x140 相机支（菜单背景 3D）；世界场景相机（E-0254 域）不经此链。")
    L.append("未决：①轨 id0/id6 的关键帧绑定与运行期值（本窗仅证转换站不写、缺省 0）；②billboard 类型位 0xe0 的消费（E-0235㉘）；")
    L.append("       ③near 文件域 331 与 E-0297 运行期注记二记值 100 的出入；④rigid geoset 分支 B 的调色板条目来源（E-0276④）。")
    text = "\n".join(L) + "\n"
    Path(out_path).write_text(text, encoding="utf-8", newline="\n")
    print("sha256:", hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 0


if __name__ == "__main__":
    sys.exit(main())
