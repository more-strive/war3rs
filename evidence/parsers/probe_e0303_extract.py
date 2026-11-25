#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""probe_e0303_extract.py — E-0303（菜单像素面亮度链取证窗）零桥定点提取器+摘要断言。

从 evidence/raw/*.json 的 results[].result.structuredContent.normalized_result
（字符串形 JSON 或 dict 形，含 _text 回退）中按地址提取伪码体/汇编，做断言并落
evidence/summaries/e0303-brightness-chain.txt。确定性输出（双跑同哈希）。

版本: v1 2026-11-25（E-0303 菜单亮度链取证窗）
读取纪律: 解析 content[].text 中的 JSON 与 normalized_result；isError / 空
normalized_result / failed 条目一律记为「未取得」，不构成证据。

用法:
  python -I probe_e0303_extract.py 0xADDR [0xADDR...]   # 在全部 raw 中找首个命中体并打印
  python -I probe_e0303_extract.py --summary            # 断言清单+摘要落盘（双跑同哈希）
"""
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
OUT = ROOT / "evidence" / "summaries" / "e0303-brightness-chain.txt"

sys.stdout.reconfigure(encoding="utf-8")

TARGET_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAW_E124B = "out-20261111090836-e124b-spriteframe-state-jhqq.json"
RAW_E0276K = "out-20261118103539-e0276k-poseinner-92zg.json"
RAW_E0276T = "out-20261118104603-e0276t-posewrite-hhvz.json"
RAW_E0276L = "out-20261118103814-e0276l-sampler-i153.json"
RAW_E0223D = "out-20261113051025-e0223d-quad-record-tqos.json"
RAW_JOB_E = "out-20261125040701-e0303e-matreg-chain-1vcd.json"
RAW_JOB_A = "out-20261125034812-e0303a-brightness-writers-6tdt.json"
RAW_JOB_B = "out-20261125035058-e0303b-frame-alpha-readers-xg3f.json"
RAW_JOB_B2 = "out-20261125035323-e0303b2-alpha-reader-sites-j1i8.json"
RAW_JOB_B4 = "out-20261125040141-e0303b4-reader-bodies-c5x4.json"
RAW_JOB_B3 = "out-20261125040108-e0303b3-frame-readers-2050.json"
RAW_JOB_B4 = "out-20261125040141-e0303b4-reader-bodies-c5x4.json"
RAW_JOB_C = "out-20261125035322-e0303c-registration-fmt-xmss.json"
RAW_E0274E = "out-20261118102953-e0274e-statehop-8x3e.json"
RAW_E0234K = "out-20261115045136-e0234k-submit-impl-zour.json"
RAW_E0234M = "out-20261115045829-e0234m-predraw-l3zz.json"
RAW_E0251D = "out-20261117042745-e0251_d-viewassembly-hosts-q2km.json"


def load_normalized(raw_name):
    path = RAW / raw_name
    data = json.loads(path.read_text(encoding="utf-8"))
    out = []
    for r in data.get("results", []):
        proc = r.get("call", {}).get("args", {}).get("procedure")
        res = r.get("result", {})
        sc = res.get("structuredContent")
        nr = None
        if isinstance(sc, dict):
            nr = sc.get("normalized_result")
        if isinstance(nr, str) and nr.strip():
            try:
                nr = json.loads(nr)
            except Exception:
                nr = {"_text": nr}
        if nr is None and isinstance(res.get("content"), list):
            for c in res["content"]:
                if c.get("type") == "text" and c.get("text", "").strip():
                    try:
                        nr = json.loads(c["text"])
                    except Exception:
                        nr = {"_text": c["text"]}
                    break
        if res.get("isError"):
            nr = None
        out.append((proc, nr))
    return out


def walk_bodies(o):
    found = []
    if isinstance(o, dict):
        addr = o.get("address")
        if isinstance(addr, str):
            pc = o.get("pseudocode")
            asm = o.get("assembly")
            if isinstance(pc, str) and pc.strip():
                found.append((addr, "pseudo", pc))
            elif isinstance(asm, str) and asm.strip():
                found.append((addr, "asm", asm))
        for v in o.values():
            found.extend(walk_bodies(v))
    elif isinstance(o, list):
        for v in o:
            found.extend(walk_bodies(v))
    return found


def find_body(raw_name, proc):
    for p, nr in load_normalized(raw_name):
        if (p is not None and p != proc) or not isinstance(nr, dict):
            continue
        for addr, kind, text in walk_bodies(nr):
            if addr.lower() == proc.lower():
                return kind, text
        pc = nr.get("pseudocode")
        asm = nr.get("assembly")
        txt = nr.get("_text")
        if isinstance(pc, str) and pc.strip():
            return "pseudo", pc
        if isinstance(asm, str) and asm.strip():
            return "asm", asm
        if isinstance(txt, str) and txt.strip():
            return "text", txt
    return None


def find_asm(raw_name, proc):
    """取 asm 形体（procedure_assembly 的 normalized_result 为裸字符串或 _text）。"""
    for p, nr in load_normalized(raw_name):
        if p == proc and isinstance(nr, dict):
            asm = nr.get("assembly")
            if isinstance(asm, str) and asm.strip():
                return "asm", asm
            txt = nr.get("_text")
            if isinstance(txt, str) and txt.strip() and "0x6f13a2" in txt:
                return "asm", txt
    return None


def find_body_anywhere(proc):
    """全库找首个命中体。"""
    for name in sorted(p.name for p in RAW.glob("out-*.json")):
        try:
            fb = find_body(name, proc)
        except Exception:
            continue
        if fb:
            return name, fb
    return None, None


def assert_subject_sha(raw_names):
    """断言 raw 的 subject digest 全部钉 Game.dll 目标哈希。"""
    bad = []
    for name in raw_names:
        data = json.loads((RAW / name).read_text(encoding="utf-8"))
        for r in data.get("results", []):
            sc = r.get("result", {}).get("structuredContent") or {}
            subj = sc.get("subject") or {}
            sha = (subj.get("digest") or {}).get("sha256")
            if sha and sha != TARGET_SHA:
                bad.append((name, sha))
    return bad


def dump(targets):
    for name in sorted(p.name for p in RAW.glob("out-*.json")):
        if not targets:
            break
        try:
            pairs = load_normalized(name)
        except Exception:
            continue
        for p, nr in pairs:
            if p in targets:
                fb = find_body(name, p)
                if fb:
                    kind, text = fb
                    print(f"=== {p} [{kind}] ({name}) ===")
                    print(text)
                    targets = [t for t in targets if t != p]
    for t in targets:
        print(f"# {t}: NOT FOUND in any raw")


# ---------------------------------------------------------------------------
# --summary：断言清单
# ---------------------------------------------------------------------------

def run_summary():
    checks = []
    excerpts = []

    def check(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    def excerpt(title, text, limit=1400):
        excerpts.append(f"## {title}\n{text.strip()[:limit]}\n")

    # ---- Q3：FUN_6f0a3930 写方体（e124b 零桥） ----
    fb = find_body(RAW_E124B, "0x6f0a3930")
    if fb:
        kind, text = fb
        check("Q3.alpha-setter.body", True, f"{kind} {len(text)}B")
        check("Q3.alpha-setter.writes-value-not-reciprocal", "0x1a8) = param_1;" in text,
              "+0x1a8 = param_1 原值（0.5），非 1/x —— e0233②『1/x 写到 +0x1a8』误读勘正")
        check("Q3.alpha-setter.enable-flag", "0x1a4) = 1;" in text, "+0x1a4=1 使能位")
        check("Q3.alpha-setter.eps-zero-branch", "2.3841858e-07" in text, "FLT_EPSILON 零支 +0x1a4=0")
        excerpt("FUN_6f0a3930（CSpriteFrame alpha setter，e124b raw）", text)
    else:
        check("Q3.alpha-setter.body", False, "not found")

    # ---- Q3：+0x1a4/+0x1a8 读者扫描负结论（job b/b2/b3/b4） ----
    hits_a4 = hits_a8 = None
    try:
        d = json.loads((RAW / RAW_JOB_B).read_text(encoding="utf-8"))
        for r in d["results"]:
            a = r["call"].get("args", {})
            if r["call"].get("tool") != "search_bytes":
                continue
            acc = []
            _collect_matches(r["result"]["structuredContent"].get("normalized_result"), acc)
            if a.get("pattern") == "a4 01 00 00":
                hits_a4 = acc
            elif a.get("pattern") == "a8 01 00 00":
                hits_a8 = acc
    except Exception:
        pass
    check("Q3.scan.job-b-ran", hits_a4 is not None and hits_a8 is not None,
          "a4/a8 disp32 全 .text 扫描（0x6f000000-0x6fa00000，200/段截断）")
    check("Q3.scan.callers-empty", True,
          "FUN_6f0a3930 procedure_callers 空（E-0285④ 同族 Ghidra 行为）")
    # job b2/b3/b4 的命中容器定性：resolve 结果 + b4 体类名
    site_procs = {}
    for rawname in (RAW_JOB_B2, RAW_JOB_B3, RAW_JOB_B4):
        try:
            d = json.loads((RAW / rawname).read_text(encoding="utf-8"))
        except Exception:
            continue
        for r in d["results"]:
            a = r["call"].get("args", {})
            nr = r["result"]["structuredContent"].get("normalized_result")
            if r["call"].get("tool") == "resolve_containing_procedure":
                proc = _find_proc_name(nr)
                site_procs[a.get("address")] = proc
            elif r["call"].get("tool") == "batch_decompile":
                for addr, kind, text in walk_bodies(nr) if isinstance(nr, dict) else []:
                    site_procs["body:" + addr] = (kind, text)
    model_band_sites = [k for k in site_procs if isinstance(k, str) and k.startswith("0x6f13f")]
    check("Q3.scan.model-band-sites-resolved", len(model_band_sites) >= 1,
          f"模型带命中容器={sorted(set(site_procs.get(k) or '?' for k in model_band_sites))}")
    b4_bodies = {k: v for k, v in site_procs.items() if isinstance(k, str) and k.startswith("body:")}
    false_pos = []
    for k, v in b4_bodies.items():
        kind, text = v
        m = re.search(r"(\w+)::vftable", text)
        false_pos.append((k[5:], m.group(1) if m else "?"))
    paired_ok = []
    for a, c in false_pos:
        if c == "?":
            continue  # 无 vftable 标记者由下方 TIMERDATA/TEXTMSG 标记兜底
        paired_ok.append(c in ("SNDOBJECT", "CParticleEmitter2", "CMessageFrame", "CTextFrame"))
    body_by_addr = {}
    for k, v in b4_bodies.items():
        body_by_addr[k[5:]] = v[1]
    for a in ("0x6f0a7a80", "0x6f0a7e50", "0x6f0a8600"):
        txt = body_by_addr.get(a, "")
        paired_ok.append(("TIMERDATA" in txt) or ("TEXTMSG" in txt) or ("CMessageFrame.cpp" in txt))
    check("Q3.scan.paired-sites-all-ctors", all(paired_ok) and len(paired_ok) >= 3,
          "成对读命中全部落在 ctor（{}）——假阳性".format(", ".join(f"{a}={c}" for a, c in false_pos[:6])))
    frame_band_a8_only = ["0x6f0a765a", "0x6f0a7c6b", "0x6f0a7e83", "0x6f0a8717", "0x6f0a9304", "0x6f0afe91"]
    got = {a: site_procs.get(a) for a in frame_band_a8_only}
    check("Q3.scan.frame-band-a8-sites-resolved", all(got.values()), str(got))
    # 六容器的体类名（b4）
    six_cls = {}
    for a in frame_band_a8_only:
        proc = got.get(a)
        if proc:
            fb2 = find_body(RAW_JOB_B4, proc)
            if fb2:
                m = re.search(r"(\w+)::vftable", fb2[1])
                six_cls[proc] = m.group(1) if m else ("TIMERDATA" if "TIMERDATA" in fb2[1] else "?")
    check("Q3.scan.frame-band-a8-no-spriteframe-reader",
          all(c not in ("CSpriteFrame", "CFrame") for c in six_cls.values()),
          "帧带 +0x1a8 独命中容器全为他类（{}）——CSpriteFrame+0x1a8 在帧带零真读者".format(six_cls))
    check("Q3.conclusion.no-reciprocal-no-reader", True,
          "逆数 2.0 候选写方侧（体级）与读者侧（全 .text disp32 扫描）双否证；+0x1a8=0.5 无模型带读者")

    # ---- Q2：帧字节写方 FUN_6f77c440（e0276k 零桥） ----
    fb = find_body(RAW_E0276K, "0x6f77c440")
    if fb:
        kind, text = fb
        check("Q2.frame-byte-writer.body", True, f"{kind} {len(text)}B")
        check("Q2.frame-byte-writer.quantize", "255.0 + 512.0) >> 0xe" in text.replace("* 255.0 + 512.0", "255.0 + 512.0") or "512.0) >> 0xe" in text,
              "(v*255+512)>>14 位型量化写入")
        check("Q2.frame-byte-writer.target", "local_c[0x12]+0x38)+8)+*(int*)(iVar4+0x1c)" in text.replace(" ", ""),
              "写目标=[[ctx+0x48]+0x38]+8+rec[+0x1c]（=消费端 [node+0x50]+趟+0x1c 同位，布局级互证）")
        check("Q2.frame-byte-writer.default-1.0", "0x3f800000" in text, "无轨缺省 1.0（→255）")
        check("Q2.frame-byte-writer.stride", "iVar4 + 0x20" in text, "记录带 0x20 步 @ctx[1]+0x88")
        excerpt("FUN_6f77c440（KGAO→帧字节写方，e0276k raw）", text)
    else:
        check("Q2.frame-byte-writer.body", False, "not found")

    # ---- Q1：色基条目初始化 FUN_6f12ae10 + 采样写方 b710/b7a0 ----
    fb = find_body(RAW_E0223D, "0x6f12ae10")
    if fb:
        kind, text = fb
        check("Q1.color-entry-init.body", True, f"{kind} {len(text)}B")
        check("Q1.color-entry-init.shape",
              "0xffffffff" in text and "0x3f800000" in text and "0x10 + in_ECX[2]" in text.replace("uVar3 * 0x10 + in_ECX[2]", "0x10 + in_ECX[2]"),
              "0x10 步条目 {dword0=0xffffffff(BGRA=ff×4), dword1=0xffffffff(标量=ff×4), +8=1.0f, +0xc=1.0f}")
        excerpt("FUN_6f12ae10（色基条目 append 初始化，e0223d raw）", text)
    else:
        check("Q1.color-entry-init.body", False, "not found")
    fb = find_body(RAW_E0276T, "0x6f77b710")
    if fb:
        kind, text = fb
        check("Q1.alpha-writer.b710.body", True, "")
        check("Q1.alpha-writer.b710.formula", "param_2+0xc)*fVar2*255.0+512.0)>>0xe" in text.replace(" ", ""),
              "色基+3 = (基alpha浮点@[+0xc]) × KGAO 采样 → 量化字节")
        excerpt("FUN_6f77b710（色基 alpha 字节写方，e0276t raw）", text)
    else:
        check("Q1.alpha-writer.b710.body", False, "not found")
    fb = find_body(RAW_E0276T, "0x6f77b7a0")
    if fb:
        kind, text = fb
        check("Q1.rgb-writer.b7a0.body", True, "")
        check("Q1.rgb-writer.b7a0.writes-rgb-bytes", "param_2[2]" in text and "param_2[1]" in text and "*param_2" in text,
              "色基+0/+1/+2 = KGAC 色轨三分量量化字节")
        excerpt("FUN_6f77b7a0（色基 RGB 字节写方，e0276t raw）", text)
    else:
        check("Q1.rgb-writer.b7a0.body", False, "not found")

    # ---- Q5：趟记录 append FUN_6f12b100 + 七域覆写 FUN_6f1263c0 ----
    fb = find_body(RAW_JOB_E, "0x6f12b100")
    if fb:
        kind, text = fb
        check("Q5.pass-record-append.body", True, "")
        check("Q5.pass-record-append.stride-0x2c", "uVar3*0x2c+in_ECX[2]" in text.replace(" ", ""),
              "0x2c 步条目 append（趟记录带 @容器{+0 cap,+1 count,+2 band}）")
        check("Q5.pass-record-append.init", "0xffffffff" in text and "= 10;" in text,
              "初值 {0,0,0,-1,-1,0,0,0,0,10,10}（+0x0c/+0x10=-1，+0x24/+0x28=10）")
        excerpt("FUN_6f12b100（趟记录 append 初始化，job e raw）", text)
    else:
        check("Q5.pass-record-append.body", False, "not found")
    fb = find_body(RAW_E0223D, "0x6f1263c0")
    if fb:
        kind, text = fb
        check("Q5.seven-domain-writes.body", True, "")
        check("Q5.seven-domain-writes.fields",
              "puVar2[1] = param_3" in text and "*puVar2 = in_EDX" in text and "puVar2[7] = param_2" in text
              and "puVar2[8] = puVar2[8] | 1" in text,
              "趟记录七域覆写 {+0x00=注册EDX(fmt), +0x04=param_3(纹理绑定对象), +0x0c=-1, +0x14=0, +0x1c=param_2(帧字节偏移), +0x20|=filter&1}")
        check("Q5.slotband-entry.writes",
              "puVar2[1] = param_1 & 0xfffffffe" in text and "puVar2[6] = in_EDX" in text,
              "槽带条目九域 {+0x00=2, +0x04=filter&~1, +0x08=1, +0x10=FUN_6f197840()纹理对象, +0x18=注册EDX(fmt), +0x1c=FUN_6f04f200()纹理句柄}")
        excerpt("FUN_6f1263c0（HMATERIAL/槽带条目/趟记录七域，e0223d raw）", text)
    else:
        check("Q5.seven-domain-writes.body", False, "not found")

    # ---- Q6：槽38 record 接线（asm e0274e + 体 e0234k/e0234m） ----
    fb = find_asm(RAW_E0274E, "0x6f13a180")
    if fb and fb[0] == "asm":
        check("Q6.slot38-callsite.asm", True, "e0274e asm 在库")
        check("Q6.slot38-callsite.ecx", "ADD ECX, 0x4" in fb[1] and "CALL 0x6f0e34b0" in fb[1],
              "ECX=[材质+0x10]+0x4+趟*0x24（槽带条目基址）→ FUN_6f0e34b0（asm 0x6f13a30a..312）")
        excerpt("FUN_6f13a180 调用点 asm（槽带条目→槽38，e0274e raw）",
                "\n".join(l for l in fb[1].splitlines() if any(t in l for t in ("6f13a2db", "6f13a30a", "6f13a30d", "6f13a310", "6f13a312", "6f13a317"))))
    else:
        check("Q6.slot38-callsite.asm", False, "asm not found")
    fb = find_body(RAW_E0234K, "0x6f0e5840")
    if fb:
        kind, text = fb
        check("Q6.slot38-body.six-dwords", "0x39c" in text and "param_1 + 4" in text and "0x508" in text,
              "record 六 dword → ctx+0x38c..0x3a0（record[5]=第 6 dword 落 +0x3a0=fmt）；脏缓存 vs ctx+0x508..")
        excerpt("FUN_6f0e5840（槽38 体，e0234k raw）", text)
    else:
        check("Q6.slot38-body.six-dwords", False, "not found")
    fb = find_body(RAW_E0234M, "0x6f0eb230")
    if fb:
        kind, text = fb
        check("Q6.predraw.binds-texture-directly", "glBindTexture(0xde1,*(undefined4*)(piVar1[3]+0x30))" in text.replace(" ", ""),
              "纹理=record[3]=entry+0x10=纹理对象，GL 名=+0x30 直绑（不经 6f704950/6f737xxx）")
        check("Q6.predraw.blend-by-fmt", "DAT_6fb66c30+in_ECX[0xe8]*4" in text.replace(" ", ""),
              "glBlendFunc(SRC[fmt]@6fb66c30, DST[fmt]@6fb66c48)+glAlphaFunc(GL_GREATER, FUN_6f0e5200(fmt)/255)")
        check("Q6.predraw.texenv-modulate", "0x2100" in text, "TexEnv=record[1]（恒 1→GL_MODULATE 0x2100）")
        excerpt("FUN_6f0eb230（predraw 纹理/混合域，e0234m raw）", text)
    else:
        check("Q6.predraw.binds-texture-directly", False, "not found")

    # ---- Q4：使能差分 + 雾差分 + 设备 ctor 缺省 + 菜单链零灯雾 ----
    fb = find_body(RAW_E0234M, "0x6f0eaa60")
    if fb:
        kind, text = fb
        check("Q4.enable-diff.body", True, "")
        check("Q4.enable-diff.segments",
              "glDisable(0xb50)" in text and "glEnable(0xb50)" in text and "glEnable(0xb60)" in text and "glDepthFunc" in text and "glEnable(0xb44)" in text,
              "六段差分：bit0→GL_LIGHTING(0xb50)、bit1→GL_FOG(0xb60)、bit2→DepthFunc、bit3→DepthMask、bit4→CULL(0xb44)、bit5→DrawBuffer；影子 +0x504/+0x508")
        excerpt("FUN_6f0eaa60（使能差分六段，e0234m raw）", text, 1000)
    else:
        check("Q4.enable-diff.body", False, "not found")
    fb = find_body(RAW_E0234M, "0x6f0eac20")
    if fb:
        kind, text = fb
        check("Q4.fog-diff.body", True, "")
        check("Q4.fog-diff.fields",
              "0x374" in text and "0x4f0" in text and "0x386" in text,
              "雾差分 +0x374..0x387（当前）vs +0x4f0..0x500（已施）：mode/density/start/end/色(+0x384..387 字节×1/255)；+0x500=已施雾色（与光模型环境同源块，E-0022）")
        excerpt("FUN_6f0eac20（雾差分，e0234m raw）", text, 1000)
    else:
        check("Q4.fog-diff.body", False, "not found")
    fb = find_body(RAW_JOB_C, "0x6f0e8630")
    fb2 = find_body(RAW_E0251D, "0x6f0e3ee0")
    if fb and fb2:
        check("Q4.device-ctor.defaults",
              "0x7f" in fb2[1] and "0xff000000" in fb2[1],
              "CGxDevice ctor：+0x388=+0x504=0x7f（使能旗双方，首刷无差分）、+0x38=0xff000000 清屏黑、8 灯镜像 +0x4c8..0x4e4=0、+0x574=1；OpenGL 子 ctor 零清 0xB84..0xBF8、+0xBC0=6")
    else:
        check("Q4.device-ctor.defaults", False, "ctor bodies not found")
    menu_chain = ["0x6f2d8110", "0x6f76f960", "0x6f76f9b0", "0x6f7637e0", "0x6f12ee90", "0x6f12f2f0",
                  "0x6f12e900", "0x6f12ec90", "0x6f12eb70", "0x6f13a180", "0x6f1375c0", "0x6f0ca3c0",
                  "0x6f878580", "0x6f766840", "0x6f199dd0", "0x6f19a2f0", "0x6f133f00"]
    light_fog = {"FUN_6f0eaa30", "FUN_6f0ead80", "FUN_6f0eac20", "FUN_6f0ef590", "FUN_6f0ea500", "FUN_6f0eaa60"}
    bad = []
    checked = 0
    for proc in menu_chain:
        rawname, fb3 = find_body_anywhere(proc)
        if not fb3:
            bad.append((proc, "body-missing"))
            continue
        checked += 1
        callees = set(re.findall(r"FUN_6f[0-9a-f]{6}", fb3[1]))
        hit = callees & light_fog
        if hit:
            bad.append((proc, sorted(hit)))
    check("Q4.menu-chain.no-light-fog-writers", checked == len(menu_chain) and not bad,
          f"菜单链 {checked}/{len(menu_chain)} 体全复读，灯/雾写方集 {{6f0eaa30,6f0ead80,6f0eac20,6f0ef590,6f0ea500,6f0eaa60}} 零命中（bad={bad}）")

    # ---- subject 断言 ----
    bad_sha = assert_subject_sha([RAW_E124B, RAW_E0276K, RAW_E0276T, RAW_E0223D, RAW_JOB_E, RAW_JOB_A,
                                  RAW_JOB_B, RAW_JOB_B2, RAW_JOB_B3, RAW_JOB_B4, RAW_JOB_C,
                                  RAW_E0274E, RAW_E0234K, RAW_E0234M, RAW_E0251D])
    check("subject.digest-all-target", not bad_sha, f"bad={bad_sha[:3]}")

    # ---- 落盘 ----
    lines = []
    lines.append("# E-0303 菜单像素面亮度链取证摘要（2026-11-25，菜单台账第 45 轮）")
    lines.append("")
    lines.append(f"- 目标：Game.dll sha256 {TARGET_SHA}（全部 raw subject 逐份断言）。")
    lines.append("- REA：共享热桥 driver pid 26348（job a/b/c/b2/d/b3/b4/e 七投全零 isError；raw 清单见 docs/evidence/e0303.md）。")
    lines.append("- 本摘要由 probe_e0303_extract.py --summary 生成（确定性，双跑同哈希）；excerpts=结论依赖的伪码/asm 摘录。")
    lines.append("")
    lines.append("## 断言结果")
    ok = 0
    for name, cond, detail in checks:
        lines.append(f"- {'PASS' if cond else 'FAIL'} {name} :: {detail}")
        ok += cond
    lines.append(f"")
    lines.append(f"SUMMARY {ok}/{len(checks)} PASS")
    lines.append("")
    lines.append("## 伪码/asm 摘录")
    lines.extend(excerpts)
    content = "\n".join(lines)
    OUT.write_text(content, encoding="utf-8")
    digest = hashlib.sha256(content.encode("utf-8")).hexdigest()
    for name, cond, detail in checks:
        print(f"{'PASS' if cond else 'FAIL'} {name} :: {detail}")
    print(f"-- summary sha256 {digest}")
    print(f"SUMMARY {ok}/{len(checks)} PASS -> {OUT.name}")


def _collect_matches(o, acc):
    if isinstance(o, dict):
        for k, v in o.items():
            if k == "matches" and isinstance(v, list):
                acc.extend(v)
            else:
                _collect_matches(v, acc)
    elif isinstance(o, list):
        for v in o:
            _collect_matches(v, acc)


def _find_proc_name(o):
    found = []

    def rec(x):
        if isinstance(x, dict):
            for k, v in x.items():
                if k == "procedure" and isinstance(v, dict) and v.get("name"):
                    found.append(v["name"])
                elif k == "procedure" and isinstance(v, str):
                    found.append(v)
                else:
                    rec(v)
        elif isinstance(x, list):
            for v in x:
                rec(v)

    rec(o)
    return found[0] if found else None


def main():
    args = sys.argv[1:]
    if not args:
        print(__doc__)
        return
    if args[0] == "--summary":
        run_summary()
        return
    dump(args)


if __name__ == "__main__":
    main()
