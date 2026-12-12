#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0231ev10_static.py —— WSIM-EV10（对局台账 R243）纯静态复核探针。

本窗＝WS29（R242 4754a829）沿留移交面七项清账：
  ①0x6f039940（int 写原语孪生）与 0x6f10d670（d6xx 新站）体级＋进入形；
  ②三臂共有双站 0x6f10ac50·0x6f10ae60 体级与进入形；
  ③0x6f10dc00（在档即引 E-0247/E-0310）·0x6f10dff0 体级（＋新站 6f10df50/6f10e9a0）；
  ④软减四操作数形机械对拍（emu 探针 probe_e0231ev10_emu.py 子进程复核）；
  ⑤CAgentTimer 新站对 0x6f042fc0（在档即引 E-0310）·0x6f0432c0 体级（＋上游 6f043530）；
  ⑥表拷贝尾站对 FUN_6f041f40·FUN_6f1092a0 字节全等定性＋FUN_6f1a7430 体级核验；
  ⑦FUN_6f041a60 关注掩码合成体全形＋E-0267 §4 域界标注。

权威输入＝本窗五批 REA raw（subject.sha256=Game.dll e04d1716…0c3a）＋在库
R242 ws16w raw（e9e0 尾链切片钉值源）＋盘面 Game.dll（零桥字节扫描）＋在库
档面 join 源（e0169/e0235/e0247/e0250/e0250e/e0250g/e0253/e0254/e0255/e0267/
e0278/e0310/e0330/timerev3 摘要）。零 REA 复调、零视觉判读；全部断言＝raw
JSON 机械解码＋asm 行 token＋callers/xrefs 列表对拍＋LE 四字符机械转写＋
盘面字节扫描＋在库档面 grep。
用法：probe_e0231ev10_static.py [--write]；--check 复算 evidence/summaries/
e0231-ev10-static.txt 的 sha256 与本探针输出一致（LF 纯文本，双跑同哈希）。
"""
import io
import json
import struct
import subprocess
import sys
import hashlib
from pathlib import Path

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
SUM = ROOT / "evidence" / "summaries" / "e0231-ev10-static.txt"
DLL = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
EMU = ROOT / "evidence" / "parsers" / "probe_e0231ev10_emu.py"

GAME_DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
F_A = "out-20261211234644-ws17a-ev10a-stations-sjk0.json"
F_B = "out-20261211234644-ws17b-ev10b-timerface-s0ax.json"
F_C = "out-20261211235612-ws17c-ev10c-xrefs-tails-y3ru.json"
F_D = "out-20261211235725-ws17d-ev10d-tailasm-fctg.json"
F_E = "out-20261212000034-ws17e-ev10e-growasm-c0pn.json"
F_W = "out-20261211224622-ws16w-ev9d-asm-face-i7tz.json"   # 在库 R242（e9e0 切片钉值源）

PASS = 0
FAIL = 0
LINES = []


def emit(msg):
    LINES.append(msg)


def check(name, ok, detail=""):
    global PASS, FAIL
    if ok:
        PASS += 1
        emit("[PASS] %s%s" % (name, (" — " + detail) if detail else ""))
    else:
        FAIL += 1
        emit("[FAIL] %s%s" % (name, (" — " + detail) if detail else ""))


def load(name):
    return json.loads((RAW / name).read_text(encoding="utf-8"))


def txt(job, i):
    return job["results"][i]["result"]["content"][0]["text"]


def nr(job, i):
    return json.loads(txt(job, i))["normalized_result"]


def asm(job, i):
    a = nr(job, i)
    return {l.split(":", 1)[0].strip(): l.strip()
            for l in a.splitlines() if l.strip() and ":" in l}


def asm_has(job, i, needle):
    return any(needle in l for l in nr(job, i).splitlines())


def decomp_items(job, i):
    return {it["address"].lower(): it.get("pseudocode", "") for it in nr(job, i)["items"]}


def info_of(job, i):
    n = nr(job, i)
    b = n.get("body", {})
    return n.get("length"), b.get("ranges"), b.get("total_bytes")


def file_sha(name):
    return hashlib.sha256((RAW / name).read_bytes()).hexdigest()


def grep_doc(rel, needle):
    p = ROOT / rel
    if not p.exists():
        return False
    return needle in p.read_text(encoding="utf-8", errors="replace")


def le4(dword):
    """0x5e736967 → 'gis^'（小端字节序机械转写，零手抄）。"""
    return bytes([(dword >> s) & 0xFF for s in (0, 8, 16, 24)]).decode("ascii")


def pe_sections(data):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        if rsize:
            secs.append((base + va, data[raw:raw + rsize]))
    return secs


def byte_scan(target_va):
    """零桥字节扫描：E8/E9 rel32 调用/跳转站普查＋dword LE 函数指针字普查。"""
    data = DLL.read_bytes()
    hits_call, hits_ptr = [], []
    want = struct.pack("<I", target_va)
    for va, blob in pe_sections(data):
        n = len(blob)
        # dword LE 函数指针字
        off = blob.find(want)
        while off != -1:
            hits_ptr.append(va + off)
            off = blob.find(want, off + 1)
        # E8/E9 rel32
        for i in range(n - 5):
            op = blob[i]
            if op == 0xE8 or op == 0xE9:
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                if va + i + 5 + rel == target_va:
                    hits_call.append(va + i)
    return hits_call, hits_ptr


def pins():
    return [
        ("ws17a", F_A), ("ws17b", F_B), ("ws17c", F_C),
        ("ws17d", F_D), ("ws17e", F_E), ("ws16w(in-lib R242)", F_W),
    ]


def main():
    ja, jb, jc, jd, je, jw = (load(f) for f in (F_A, F_B, F_C, F_D, F_E, F_W))

    # ============ §0 基线与 raw 身份 ============
    for tag, f in pins():
        d = json.loads((RAW / f).read_text(encoding="utf-8"))
        subs = {r["result"]["structuredContent"]["subject"]["digest"]["sha256"]
                for r in d["results"]}
        check("S0 %s subject 唯一且=Game.dll" % tag, subs == {GAME_DLL_SHA}, f)
    emit("")
    emit("## raw 六件 sha256 钉值")
    for tag, f in pins():
        emit("PIN %s %s %s" % (tag, file_sha(f), f))

    # ============ §1 任务①：int 写原语孪生 0x6f039940 ＋ d6xx 新站 0x6f10d670 ============
    emit("")
    emit("## §1 任务① 0x6f039940／0x6f10d670 双微体（24B）＋进入形")
    for addr, ai, ii, ci in (("0x6f039940", 11, 1, 6), ("0x6f10d670", 12, 2, 7)):
        ln, rng, tb = info_of(ja, ii)
        check("S1 %s 体级 24B（end=含尾字节）" % addr, ln == 24 and tb == 24
              and rng == [{"start": addr, "end": "0x%08x" % (int(addr, 16) + ln - 1)}],
              "len=%d ranges=%s" % (ln, rng))
        check("S1 %s callers=[]（零直调）" % addr, nr(ja, ci) == [], str(nr(ja, ci)))
    a940 = asm(ja, 11)
    check("S1 6f039940 旧值读 EDX,[ECX+0x78]",
          a940.get("0x6f039943") == "0x6f039943: MOV EDX, dword ptr [ECX + 0x78]", "")
    check("S1 6f039940 栈参新值 EAX,[EBP+0x8]",
          a940.get("0x6f039946") == "0x6f039946: MOV EAX, dword ptr [EBP + 0x8]", "")
    check("S1 6f039940 直写站 [ECX+0x78]=EAX",
          a940.get("0x6f03994c") == "0x6f03994c: MOV dword ptr [ECX + 0x78], EAX", "")
    check("S1 6f039940 差报 CALL 0x6f10d5d0",
          a940.get("0x6f03994f") == "0x6f03994f: CALL 0x6f10d5d0", "")
    check("S1 6f039940 RET 0x4",
          a940.get("0x6f039955") == "0x6f039955: RET 0x4", "")
    a670 = asm(ja, 12)
    check("S1 6f10d670 XOR 翻转站 [ECX+0x78]^=EAX",
          a670.get("0x6f10d679") == "0x6f10d679: XOR dword ptr [ECX + 0x78], EAX", "")
    check("S1 6f10d670 差报 CALL 0x6f10d5d0",
          a670.get("0x6f10d67f") == "0x6f10d67f: CALL 0x6f10d5d0", "")
    check("S1 6f10d670 RET 0x4",
          a670.get("0x6f10d685") == "0x6f10d685: RET 0x4", "")
    for addr in ("0x6f039940", "0x6f10d670"):
        check("S1 %s REA xrefs=[]" % addr, nr(jc, 0 if addr == "0x6f039940" else 1) == [],
              str(nr(jc, 0 if addr == "0x6f039940" else 1)))
        hc, hp = byte_scan(int(addr, 16))
        check("S1 %s 零桥 E8/E9 站=0" % addr, hc == [], str(hc))
        check("S1 %s 零桥 dword 指针字=0（非 vtable 槽值）" % addr, hp == [], str(hp))
    check("S1 孪生源 6f039900 在档（E-0255 L159 asm 全录）",
          grep_doc("docs/evidence/e0255.md",
                   "EDX=[ECX+0xc]; ECX=[ECX+8]; CALL 6f037350"), "e0255.md")

    # ============ §2 任务②：三臂共有双站 0x6f10ac50·0x6f10ae60 ============
    emit("")
    emit("## §2 任务② 0x6f10ac50（141B）／0x6f10ae60（121B）体级＋进入形")
    ln, rng, tb = info_of(ja, 3)
    check("S2 ac50 体级 141B", ln == 141 and rng == [{"start": "0x6f10ac50", "end": "0x6f10acdc"}], str(rng))
    ln, rng, tb = info_of(ja, 4)
    check("S2 ae60 体级 121B", ln == 121 and rng == [{"start": "0x6f10ae60", "end": "0x6f10aed8"}], str(rng))
    check("S2 ac50 callers=[0x6f11f510]", nr(ja, 8) == ["0x6f11f510"], str(nr(ja, 8)))
    check("S2 ae60 callers=e0278 摘链对",
          nr(ja, 9) == ["0x6f10af80", "0x6f10afe0"], str(nr(ja, 9)))
    ac = asm(ja, 13)
    check("S2 ac50 当前项门 CMP EDI,[ESI+0x20]",
          ac.get("0x6f10ac5a") == "0x6f10ac5a: CMP EDI, dword ptr [ESI + 0x20]", "")
    check("S2 ac50 同项支 vt+0x10 虚调 CALL [EAX+0x10]",
          ac.get("0x6f10ac63") == "0x6f10ac63: CALL dword ptr [EAX + 0x10]", "")
    check("S2 ac50 置 bit23 OR [ESI+0x4c],0x800000",
          ac.get("0x6f10ac6c") == "0x6f10ac6c: OR dword ptr [ESI + 0x4c], 0x800000", "")
    check("S2 ac50 旗门 bit10 TEST [ESI+0x4c],0x400",
          ac.get("0x6f10ac73") == "0x6f10ac73: TEST dword ptr [ESI + 0x4c], 0x400", "")
    check("S2 ac50 报头 'gis^'(0x5e736967) PUSH",
          ac.get("0x6f10ac81") == "0x6f10ac81: PUSH 0x5e736967"
          and le4(0x5E736967) == "gis^", "")
    check("S2 ac50 三臂站 af00/ace0/ade0",
          ac.get("0x6f10ac86") == "0x6f10ac86: CALL 0x6f10af00"
          and ac.get("0x6f10ac9e") == "0x6f10ac9e: CALL 0x6f10ace0"
          and ac.get("0x6f10acb6") == "0x6f10acb6: CALL 0x6f10ade0", "")
    check("S2 ac50 撤销门 [this+0x1c] 同项＋CALL 0x6f109ef0",
          ac.get("0x6f10acbb") == "0x6f10acbb: MOV EAX, dword ptr [ESI + 0x1c]"
          and ac.get("0x6f10accb") == "0x6f10accb: CALL 0x6f109ef0", "")
    check("S2 ac50 清 bit23 AND 0xff7fffff＋RET 0x4",
          ac.get("0x6f10acd0") == "0x6f10acd0: AND dword ptr [ESI + 0x4c], 0xff7fffff"
          and ac.get("0x6f10acda") == "0x6f10acda: RET 0x4", "")
    ae = asm(ja, 14)
    check("S2 ae60 双目标空门 [ESI+0x30]/[ESI+0x40]",
          ae.get("0x6f10ae63") == "0x6f10ae63: CMP dword ptr [ESI + 0x30], 0x0"
          and ae.get("0x6f10ae69") == "0x6f10ae69: CMP dword ptr [ESI + 0x40], 0x0", "")
    check("S2 ae60 bit22 反相门 SHR 0x16＋NOT",
          ae.get("0x6f10ae72") == "0x6f10ae72: SHR EAX, 0x16"
          and ae.get("0x6f10ae75") == "0x6f10ae75: NOT EAX", "")
    check("S2 ae60 置 bit22 OR 0x400000",
          ae.get("0x6f10ae7b") == "0x6f10ae7b: OR dword ptr [ESI + 0x4c], 0x400000", "")
    check("S2 ae60 报头 'dne^'(0x5e656e64) PUSH",
          ae.get("0x6f10ae8c") == "0x6f10ae8c: PUSH 0x5e656e64"
          and le4(0x5E656E64) == "dne^", "")
    check("S2 ae60 旗门 bit5/bit4/bit6→ade0/ace0/af00",
          ae.get("0x6f10ae82") == "0x6f10ae82: TEST byte ptr [ESI + 0x4c], 0x20"
          and ae.get("0x6f10ae91") == "0x6f10ae91: CALL 0x6f10ade0"
          and ae.get("0x6f10ae96") == "0x6f10ae96: TEST byte ptr [ESI + 0x4c], 0x10"
          and ae.get("0x6f10aea7") == "0x6f10aea7: CALL 0x6f10ace0"
          and ae.get("0x6f10aeac") == "0x6f10aeac: TEST byte ptr [ESI + 0x4c], 0x40"
          and ae.get("0x6f10aebb") == "0x6f10aebb: CALL 0x6f10af00", "")
    check("S2 ae60 bit20 撤销门＋清 bit22 AND 0xffbfffff＋RET",
          ae.get("0x6f10aec0") == "0x6f10aec0: TEST dword ptr [ESI + 0x4c], 0x100000"
          and ae.get("0x6f10aecb") == "0x6f10aecb: CALL 0x6f109ef0"
          and ae.get("0x6f10aed0") == "0x6f10aed0: AND dword ptr [ESI + 0x4c], 0xffbfffff"
          and ae.get("0x6f10aed8") == "0x6f10aed8: RET", "")
    xr50 = nr(je, 1)
    check("S2 ac50 xrefs=22（1 直调站＋21 vtable 槽值）", len(xr50) == 22
          and "0x6f11f52b" in xr50
          and all(x.startswith("0x6f9") or x.startswith("0x6f95") or x == "0x6f11f52b" for x in xr50),
          "%d refs" % len(xr50))
    check("S2 ac50 vtable 槽值在档 join（e0250e +0x048 行）",
          grep_doc("evidence/summaries/e0250e-bodies-asm.txt", "+0x048 0x6f952810: 0x6f10ac50"),
          "e0250e-bodies-asm.txt")
    xr60 = nr(je, 2)
    check("S2 ae60 xrefs=2（af80/afe0 体内 call 站 0x6f10afc7/0x6f10b027）",
          xr60 == ["0x6f10afc7", "0x6f10b027"], str(xr60))

    # ============ §3 任务③：0x6f10dc00 在档即引＋0x6f10dff0 体级（＋df50/e9a0） ============
    emit("")
    emit("## §3 任务③ 0x6f10dc00（在档即引）·0x6f10dff0（134B）·FUN_6f10df50（147B）·FUN_6f10e9a0（49B）")
    check("S3 dc00 在档（E-0247 L184 FloatListener_OnChange 端到端）",
          grep_doc("docs/evidence/e0247.md", "FloatListener_OnChange@0x6f10dc00")
          and grep_doc("docs/evidence/e0247.md", "0x5e6c6973"), "e0247.md")
    check("S3 dc00 体级在档（e0310 closure 摘要 172B sha256）",
          grep_doc("evidence/summaries/e0310-e0309-e0308-e0247-closure.txt",
                   "0x6f10dc00 FloatListener_OnChange")
          and grep_doc("evidence/summaries/e0310-e0309-e0308-e0247-closure.txt",
                       "d71afea3db78f3f64cb40687d0f28d0dfe0b65a4104762dc25d6d7093dac7458"),
          "e0310 closure")
    ln, rng, tb = info_of(ja, 5)
    check("S3 dff0 体级 134B", ln == 134 and rng == [{"start": "0x6f10dff0", "end": "0x6f10e075"}], str(rng))
    check("S3 dff0 callers=[0x6f10e5b0,0x6f10e660]", nr(ja, 10) == ["0x6f10e5b0", "0x6f10e660"],
          str(nr(ja, 10)))
    df = asm(ja, 15)
    check("S3 dff0 头站 getter CALL 0x6f10e1d0（WS29 ①三体之一）",
          df.get("0x6f10dffa") == "0x6f10dffa: CALL 0x6f10e1d0", "")
    check("S3 dff0 旗门 TEST byte [ESI+0x4f],0x1",
          df.get("0x6f10e005") == "0x6f10e005: TEST byte ptr [ESI + 0x4f], 0x1", "")
    check("S3 dff0 头三站链 d790→mul(0x7c)→add(0x78)",
          df.get("0x6f10e011") == "0x6f10e011: CALL 0x6f10d790"
          and df.get("0x6f10e017") == "0x6f10e017: LEA EDX, [ESI + 0x7c]"
          and df.get("0x6f10e01d") == "0x6f10e01d: CALL 0x6f0527e0"
          and df.get("0x6f10e023") == "0x6f10e023: LEA EDX, [ESI + 0x78]"
          and df.get("0x6f10e029") == "0x6f10e029: CALL 0x6f0529d0", "")
    check("S3 dff0 钳域 [ESI+0x80]/[ESI+0x84]",
          df.get("0x6f10e036") == "0x6f10e036: LEA ECX, [ESI + 0x80]", "")
    check("S3 dff0 尾投 CALL 0x6f10df50＋撤销支 CALL 0x6f109ef0",
          df.get("0x6f10e05e") == "0x6f10e05e: CALL 0x6f10df50"
          and df.get("0x6f10e06b") == "0x6f10e06b: CALL 0x6f109ef0", "")
    ln, rng, tb = info_of(jc, 2)
    check("S3 df50 体级 147B", ln == 147 and rng == [{"start": "0x6f10df50", "end": "0x6f10dfe2"}], str(rng))
    check("S3 df50 callers=[0x6f10dc00(在档),0x6f10dff0]",
          nr(jc, 5) == ["0x6f10dc00", "0x6f10dff0"], str(nr(jc, 5)))
    f5 = asm(jc, 7)
    check("S3 df50 栈 cookie DAT_6fb6a774（E-0169 join）",
          f5.get("0x6f10df56") == "0x6f10df56: MOV EAX, [0x6fb6a774]", "")
    check("S3 df50 阈值判定 CALL 0x6f10e9a0",
          f5.get("0x6f10df67") == "0x6f10df67: CALL 0x6f10e9a0", "")
    check("S3 df50 撤销支 CALL 0x6f109ef0",
          f5.get("0x6f10df72") == "0x6f10df72: CALL 0x6f109ef0", "")
    check("S3 df50 报头 'sil^'(0x5e6c6973)＋'ltr`'(0x6072746c)×2",
          f5.get("0x6f10df7d") == "0x6f10df7d: MOV dword ptr [EBP + -0x30], 0x5e6c6973"
          and le4(0x5E6C6973) == "sil^"
          and f5.get("0x6f10df84") == "0x6f10df84: MOV dword ptr [EBP + -0x2c], 0x6072746c"
          and le4(0x6072746C) == "ltr`"
          and f5.get("0x6f10df8b") == "0x6f10df8b: MOV dword ptr [EBP + -0x28], 0x6072746c", "")
    check("S3 df50 +0xc=this＋MOVDQU 零窗",
          f5.get("0x6f10df92") == "0x6f10df92: MOV dword ptr [EBP + -0x24], ESI"
          and "MOVDQU xmmword ptr [EBP + -0x20]" in f5.get("0x6f10dfaa", ""), "")
    check("S3 df50 直投 [this+0x30]->vt+0x20",
          f5.get("0x6f10dfb9") == "0x6f10dfb9: CALL dword ptr [EAX + 0x20]", "")
    check("S3 df50 出界支 CALL 0x6f10e380（R240 距离监视在档）",
          f5.get("0x6f10dfcd") == "0x6f10dfcd: CALL 0x6f10e380", "")
    check("S3 df50 RET 0x4", f5.get("0x6f10dfca") == "0x6f10dfca: RET 0x4", "")
    ln, rng, tb = info_of(jd, 1)
    check("S3 e9a0 体级 49B", ln == 49 and rng == [{"start": "0x6f10e9a0", "end": "0x6f10e9d0"}], str(rng))
    e9 = asm(jd, 2)
    check("S3 e9a0 软减标准三参形（dst=自参槽复用＋栈=&[this+0x50] 零元）",
          e9.get("0x6f10e9a3") == "0x6f10e9a3: MOV EDX, dword ptr [EBP + 0x8]"
          and e9.get("0x6f10e9a6") == "0x6f10e9a6: LEA EAX, [ECX + 0x50]"
          and e9.get("0x6f10e9ad") == "0x6f10e9ad: CALL 0x6f0528b0", "")
    check("S3 e9a0 阈值=[0x6fbc5fd8]（mgr+0x28）＋abs 位＋SETA",
          e9.get("0x6f10e9b2") == "0x6f10e9b2: MOVSS XMM0, dword ptr [0x6fbc5fd8]"
          and e9.get("0x6f10e9bc") == "0x6f10e9bc: AND EAX, 0x7fffffff"
          and e9.get("0x6f10e9c6") == "0x6f10e9c6: COMISS XMM0, dword ptr [EBP + 0x8]"
          and e9.get("0x6f10e9ca") == "0x6f10e9ca: SETA AL", "")
    check("S3 'sil^'/'ltr`' 标签对在档 join（E-0278 → CPoReThresholdLis）",
          grep_doc("docs/evidence/e0278.md", "CPoReThresholdLis"), "e0278.md")

    # ============ §4 任务④：软减四操作数形机械对拍 ============
    emit("")
    emit("## §4 任务④ 软减/软除 ABI＋e9e0 尾链栈参链接形（emu 探针子进程复核）")
    sb = asm(jb, 13)
    check("S4 sub 头参 EAX,[EBP+0x8]＋*EDX 读入＋b 取负号位 XOR 0x80000000",
          sb.get("0x6f0528b4") == "0x6f0528b4: MOV EAX, dword ptr [EBP + 0x8]"
          and sb.get("0x6f0528b7") == "0x6f0528b7: MOV EDX, dword ptr [EDX]"
          and sb.get("0x6f0528c4") == "0x6f0528c4: XOR EAX, 0x80000000", "")
    check("S4 sub 尾 *ECX=EDX＋返 &dst＋RET 0x4",
          sb.get("0x6f0529a8") == "0x6f0529a8: MOV dword ptr [ESI], EDX"
          and sb.get("0x6f0529aa") == "0x6f0529aa: MOV EAX, ESI"
          and sb.get("0x6f0529b1") == "0x6f0529b1: RET 0x4", "")
    dv = asm(jb, 14)
    check("S4 div EDI=EDX(分子)＋ESI=ECX(dst)＋栈=分母",
          dv.get("0x6f052af5") == "0x6f052af5: MOV EDI, EDX"
          and dv.get("0x6f052af7") == "0x6f052af7: MOV ESI, ECX"
          and dv.get("0x6f052af9") == "0x6f052af9: MOV EDX, dword ptr [EBP + 0x8]", "")
    check("S4 div rcp CALL 0x6f053ff0＋mul CALL 0x6f0527e0",
          dv.get("0x6f052b05") == "0x6f052b05: CALL 0x6f053ff0"
          and dv.get("0x6f052b0f") == "0x6f052b0f: CALL 0x6f0527e0", "")
    check("S4 div 相等快路 *ESI=0x3f800000（1.0f）＋RET 0x4",
          dv.get("0x6f052b1d") == "0x6f052b1d: MOV dword ptr [ESI], 0x3f800000"
          and dv.get("0x6f052b27") == "0x6f052b27: RET 0x4", "")
    e9e0 = asm(jw, 5)
    check("S4 e9e0 尾链推序：先推 &[EDI+0x7c](rate)→后推 &[EBP+0xc](clamp)→CALL sub",
          e9e0.get("0x6f10ea4d") == "0x6f10ea4d: LEA EAX, [EDI + 0x7c]"
          and e9e0.get("0x6f10ea50") == "0x6f10ea50: PUSH EAX"
          and e9e0.get("0x6f10ea51") == "0x6f10ea51: LEA EAX, [EBP + 0xc]"
          and e9e0.get("0x6f10ea54") == "0x6f10ea54: PUSH EAX"
          and e9e0.get("0x6f10ea55") == "0x6f10ea55: CALL 0x6f0528b0", "")
    check("S4 e9e0 尾链 div：EDX=sub 结果＋残栈 &[+0x7c] 成分母",
          e9e0.get("0x6f10ea45") == "0x6f10ea45: LEA ECX, [EBP + -0x10]"
          and e9e0.get("0x6f10ea48") == "0x6f10ea48: MOV dword ptr [EBP + 0xc], EAX"
          and e9e0.get("0x6f10ea4b") == "0x6f10ea4b: MOV EDX, EBX"
          and e9e0.get("0x6f10ea5a") == "0x6f10ea5a: MOV EDX, EAX"
          and e9e0.get("0x6f10ea5c") == "0x6f10ea5c: LEA ECX, [EBP + -0x14]"
          and e9e0.get("0x6f10ea5f") == "0x6f10ea5f: CALL 0x6f052af0", "")
    check("S4 在档 ABI 三源 join（E-0267/E-0253）",
          grep_doc("docs/evidence/e0267.md", "ecx=&dst,edx=&rect 边,栈=&mgr 域")
          and grep_doc("docs/evidence/e0253.md", "dst＝*edx−*栈参"), "e0267/e0253")
    check("S4 6f052af0=除法在档（E-0254「除 af0〔相等→1.0f 快路〕」）",
          grep_doc("docs/evidence/e0254.md", "除 af0"), "e0254.md")
    check("S4 WS29 ⑤沿留原句在档（机械对拍前不定谳）",
          grep_doc("docs/evidence/e0231.md", "FUN_6f0528b0 四操作数调用形"), "e0231.md")
    r = subprocess.run([sys.executable, "-I", str(EMU)], cwd=str(ROOT),
                       capture_output=True, text=True, encoding="utf-8", errors="replace")
    tail = [l for l in r.stdout.splitlines() if l.startswith("=== 汇计")]
    check("S4 emu 探针 23/23（probe_e0231ev10_emu.py 子进程：A 原语 ABI 7＋B e9e0 尾链 10＋DLL 哈希 1＋C 掩码合成直跑 5）",
          r.returncode == 0 and tail == ["=== 汇计：PASS=23 FAIL=0"],
          (tail[-1] if tail else r.stdout[-120:]))

    # ============ §5 任务⑤：CAgentTimer 新站对 ============
    emit("")
    emit("## §5 任务⑤ 0x6f042fc0（在档即引）·0x6f0432c0（137B）·上游 0x6f043530（86B）")
    check("S5 6f042fc0 在档（E-0310 CTimerWar3 vt+0x08 ScheduleImpl）",
          grep_doc("docs/evidence/e0310.md", "vt+0x08 = 0x6f042fc0")
          and grep_doc("docs/evidence/e0310.md", "ScheduleImpl"), "e0310.md")
    check("S5 6f042fc0 在档（timerev3 J2 eps 钳接触宿主）",
          grep_doc("evidence/summaries/e0231-timerev3-static.txt", "0x6f042fc0 订阅 clock-sel 变体"),
          "e0231-timerev3-static.txt")
    ln, rng, tb = info_of(jb, 1)
    check("S5 6f0432c0 体级 137B", ln == 137 and rng == [{"start": "0x6f0432c0", "end": "0x6f043348"}], str(rng))
    check("S5 6f0432c0 callers=[0x6f043530]", nr(jb, 6) == ["0x6f043530"], str(nr(jb, 6)))
    c0 = asm(jb, 11)
    check("S5 6f0432c0 读原语链 6f04d4f0×4",
          sum(1 for l in nr(jb, 11).splitlines() if "CALL 0x6f04d4f0" in l) == 4, "")
    check("S5 6f0432c0 6f0527b0 链 2 站",
          sum(1 for l in nr(jb, 11).splitlines() if "CALL 0x6f0527b0" in l) == 2, "")
    check("S5 6f0432c0 首读零门 XOR EAX,EAX 返 0",
          c0.get("0x6f04333f") == "0x6f04333f: XOR EAX, EAX", "")
    check("S5 6f0432c0 堆首入 CALL 0x6f043670（R242 在档 join）",
          c0.get("0x6f043328") == "0x6f043328: CALL 0x6f043670", "")
    check("S5 6f0432c0 周期旗 OR [EAX+0x10],0x1",
          c0.get("0x6f043333") == "0x6f043333: OR dword ptr [EAX + 0x10], 0x1", "")
    check("S5 6f0432c0 RET 0x4", c0.get("0x6f04333c") == "0x6f04333c: RET 0x4", "")
    check("S5 6f043670 族1 堆首入在档（e0330 G2）",
          grep_doc("docs/evidence/e0330.md", "0x6f043670"), "e0330.md")
    ln, rng, tb = info_of(jc, 3)
    check("S5 6f043530 体级 86B", ln == 86 and rng == [{"start": "0x6f043530", "end": "0x6f043585"}], str(rng))
    check("S5 6f043530 callers 三站",
          nr(jc, 6) == ["0x6f043590", "0x6f3c4e30", "0x6f4c0c90"], str(nr(jc, 6)))
    g30 = asm(jd, 0)
    check("S5 6f043530 mgr=[0x6fbb82bc]",
          g30.get("0x6f043534") == "0x6f043534: MOV EBX, dword ptr [0x6fbb82bc]", "")
    check("S5 6f043530 前置 CALL 0x6f037be0（EDX=&[this+8]）",
          g30.get("0x6f043541") == "0x6f043541: LEA EDX, [EDI + 0x8]"
          and g30.get("0x6f043544") == "0x6f043544: CALL 0x6f037be0", "")
    check("S5 6f043530 读 [this+0x10]＋bit2 门 TEST 0x4",
          g30.get("0x6f04354f") == "0x6f04354f: PUSH ESI"
          and g30.get("0x6f043550") == "0x6f043550: CALL 0x6f04d4f0"
          and g30.get("0x6f043555") == "0x6f043555: TEST byte ptr [ESI], 0x4", "")
    check("S5 6f043530 clock_sel 分派 [mgr+0x44]／[mgr+0x40]",
          g30.get("0x6f04355a") == "0x6f04355a: MOV EDX, dword ptr [EBX + 0x44]"
          and g30.get("0x6f043570") == "0x6f043570: MOV EDX, dword ptr [EBX + 0x40]", "")
    check("S5 6f043530 CALL 0x6f0432c0＋[this+0xc]=条目",
          g30.get("0x6f043561") == "0x6f043561: CALL 0x6f0432c0"
          and g30.get("0x6f043566") == "0x6f043566: MOV dword ptr [EDI + 0xc], EAX"
          and g30.get("0x6f04356d") == "0x6f04356d: RET 0x4", "")

    # ============ §6 任务⑥：表拷贝尾站对＋FUN_6f1a7430 ============
    emit("")
    emit("## §6 任务⑥ FUN_6f041f40≡FUN_6f1092a0（59B 字节全等）＋FUN_6f1a7430（158B）")
    hexa = nr(jb, 15)["bytes_hex"][:118]
    hexb = nr(jb, 16)["bytes_hex"][:118]
    check("S6 双体 read_bytes 前 59B hex 全等（含 RET 0xc 尾 c20c00）",
          hexa == hexb and hexa.endswith("c20c00") and len(hexa) == 118, hexa)
    check("S6 双体体级 59B",
          info_of(jb, 2)[0] == 59 and info_of(jb, 3)[0] == 59, "")
    check("S6 尾站 c2 0c 00＝RET 0xc（三栈参）＋stride8 写形 890cc2/894cc204",
          "890cc2" in hexa and "894cc204" in hexa, "")
    check("S6 容量钳 CMOVB 0f42fa＋空域门 JAE 731a",
          "0f42fa" in hexa and "731a" in hexa, "")
    check("S6 双体 callers 各恰一（6f041af0/6f1080b0 私有）",
          nr(jb, 7) == ["0x6f041af0"] and nr(jb, 8) == ["0x6f1080b0"],
          "%s/%s" % (nr(jb, 7), nr(jb, 8)))
    check("S6 循环源不推进＝重复填充语义（E-0235「重复填 n 份」join）",
          grep_doc("docs/evidence/e0235.md", "重复填 n 份"), "e0235.md")
    ln, rng, tb = info_of(jb, 4)
    check("S6 6f1a7430 体级 158B", ln == 158 and rng == [{"start": "0x6f1a7430", "end": "0x6f1a74cd"}], str(rng))
    call7430 = nr(jb, 9)
    check("S6 6f1a7430 callers=39", len(call7430) == 39, "%d" % len(call7430))
    check("S6 6f1a7430 同域 callee 六站在列",
          set(["0x6f041af0", "0x6f1080b0", "0x6f0f2f90", "0x6f0f3030", "0x6f0cc190", "0x6f11ee80"])
          <= set(call7430), "")
    g43 = asm(je, 0)
    check("S6 6f1a7430 尺寸门 param_1 vs [ESI+0x10]＋前保留区 SUB EDI,EAX",
          g43.get("0x6f1a7434") == "0x6f1a7434: MOV EBX, dword ptr [EBP + 0x8]"
          and g43.get("0x6f1a7442") == "0x6f1a7442: MOV EDI, dword ptr [ESI + 0x8]"
          and g43.get("0x6f1a7445") == "0x6f1a7445: SUB EDI, EAX", "")
    check("S6 6f1a7430 EH 头 6f1a7410(8)＋6f1a73f0",
          g43.get("0x6f1a744e") == "0x6f1a744e: PUSH 0x8"
          and g43.get("0x6f1a7450") == "0x6f1a7450: CALL 0x6f1a7410"
          and g43.get("0x6f1a7458") == "0x6f1a7458: CALL 0x6f1a73f0", "")
    check("S6 6f1a7430 三支 6f12062e(重分配)/6f120628(分配)/6f1205ce(释放)",
          g43.get("0x6f1a746b") == "0x6f1a746b: CALL 0x6f12062e"
          and g43.get("0x6f1a7475") == "0x6f1a7475: CALL 0x6f120628"
          and g43.get("0x6f1a7492") == "0x6f1a7492: CALL 0x6f1205ce", "")
    check("S6 6f1a7430 零尺寸支柄=−1＋回写三槽",
          g43.get("0x6f1a7497") == "0x6f1a7497: MOV dword ptr [ESI + 0x4], 0xffffffff"
          and g43.get("0x6f1a74a3") == "0x6f1a74a3: MOV dword ptr [ESI + 0x10], EBX"
          and g43.get("0x6f1a74a6") == "0x6f1a74a6: MOV dword ptr [ESI + 0xc], EAX"
          and g43.get("0x6f1a74ac") == "0x6f1a74ac: MOV dword ptr [ESI + 0x8], EAX", "")
    check("S6 6f1a7430 param_2==0 清零回调 CALL 0x6f1a75c0（DL=0）＋RET 0x8",
          g43.get("0x6f1a74bc") == "0x6f1a74bc: XOR DL, DL"
          and g43.get("0x6f1a74be") == "0x6f1a74be: CALL 0x6f1a75c0"
          and g43.get("0x6f1a74cb") == "0x6f1a74cb: RET 0x8", "")
    check("S6 6f1a7430 在档三源 join（E-0211/E-0235/E-0278）",
          grep_doc("docs/evidence/e0211.md", "FUN_6f1a7430 重分配")
          and grep_doc("docs/evidence/e0235.md", "6f1a7430(cap+扩)*4")
          and grep_doc("docs/evidence/e0278.md", "FUN_6f1a7430"), "e0211/e0235/e0278")
    check("S6 分配站 6f120628 在档（E-0235 节点族）",
          grep_doc("docs/evidence/e0235.md", "6f120628"), "e0235.md")

    # ============ §7 任务⑦：FUN_6f041a60 关注掩码合成体＋E-0267 §4 域界 ============
    emit("")
    emit("## §7 任务⑦ FUN_6f041a60（113B）掩码合成全形＋域界标注")
    ln, rng, tb = info_of(jb, 5)
    check("S7 6f041a60 体级 113B", ln == 113 and rng == [{"start": "0x6f041a60", "end": "0x6f041ad0"}], str(rng))
    check("S7 6f041a60 callers=[0x6f041d60]（逐格链走查体私有）",
          nr(jb, 10) == ["0x6f041d60"], str(nr(jb, 10)))
    a60 = asm(jb, 12)
    check("S7 选择器字节 MOVZX byte [EAX+0x3f]",
          a60.get("0x6f041a69") == "0x6f041a69: MOVZX EDX, byte ptr [EAX + 0x3f]", "")
    check("S7 键域基 MOV EBX,0x10000＋旗域读 [EAX+0x34]",
          a60.get("0x6f041a6d") == "0x6f041a6d: MOV EBX, 0x10000"
          and a60.get("0x6f041a72") == "0x6f041a72: MOV ESI, dword ptr [EAX + 0x34]", "")
    check("S7 高 nibble 移位 SHR 0x4 AND 7＋SHL EBX,CL",
          a60.get("0x6f041a77") == "0x6f041a77: SHR ECX, 0x4"
          and a60.get("0x6f041a7a") == "0x6f041a7a: AND ECX, 0x7"
          and a60.get("0x6f041a80") == "0x6f041a80: SHL EBX, CL", "")
    check("S7 bit17 位选（SHR 0x11 AND 1）×低 nibble（AND 0xf）移位",
          a60.get("0x6f041a89") == "0x6f041a89: SHR EDI, 0x11"
          and a60.get("0x6f041a91") == "0x6f041a91: AND EDI, 0x1"
          and a60.get("0x6f041a84") == "0x6f041a84: AND ECX, 0xf"
          and a60.get("0x6f041a96") == "0x6f041a96: SHL EDI, CL", "")
    check("S7 bit26/bit25 二选一支（SHR 0x1a/0x19 AND 1＋SUB 2＋SHL 0x1c/0x1a）",
          a60.get("0x6f041a9a") == "0x6f041a9a: SHR ECX, 0x1a"
          and a60.get("0x6f041aa0") == "0x6f041aa0: SHR ESI, 0x19"
          and a60.get("0x6f041aa3") == "0x6f041aa3: SUB EAX, ECX"
          and a60.get("0x6f041aaf") == "0x6f041aaf: SUB ECX, ESI"
          and a60.get("0x6f041aa8") == "0x6f041aa8: SHL EAX, 0x1c"
          and a60.get("0x6f041aba") == "0x6f041aba: SHL ECX, 0x1a", "")
    check("S7 byte bit7 二选一支（SHR 0x7 AND 1＋SUB 2＋SHL 0x18）",
          a60.get("0x6f041ab4") == "0x6f041ab4: SHR EAX, 0x7"
          and a60.get("0x6f041abd") == "0x6f041abd: SUB EDX, EAX"
          and a60.get("0x6f041ac1") == "0x6f041ac1: SHL EDX, 0x18", "")
    check("S7 OR 链合成＋RET（无栈参）",
          a60.get("0x6f041aad") == "0x6f041aad: OR EDI, EAX"
          and a60.get("0x6f041abf") == "0x6f041abf: OR EDI, ECX"
          and a60.get("0x6f041ac4") == "0x6f041ac4: OR EDI, EDX"
          and a60.get("0x6f041ac6") == "0x6f041ac6: OR EDI, EBX"
          and a60.get("0x6f041ad0") == "0x6f041ad0: RET", "")
    check("S7 E-0267 §4 旗域 join（0x1000000 enter／0x2000000 墓碑／0x10000000 可通知）",
          grep_doc("docs/evidence/e0267.md", "0x2000000=墓碑跳过；0x1000000=enter 位")
          and grep_doc("docs/evidence/e0267.md", "0x10000000"), "e0267.md")
    check("S7 [条目+0x34] 槽律在档（WS18 slot-rebuild）",
          grep_doc("docs/evidence/e0267.md", "[条目+0x34]=(mask&0xffffff)|高字节|0x1000000"),
          "e0267.md")

    # ============ §8 记法勘正候选面 ============
    emit("")
    emit("## §8 WS29 记法勘正候选面（在档依据）")
    check("S8 6f052af0＝除法非规格化（E-0254 在档）",
          grep_doc("docs/evidence/e0254.md", "除 af0"), "e0254.md")
    check("S8 6f0527b0＝读档写穿（E-0250 在档；WS29 ⑨「链式软加」记法勘正候选）",
          grep_doc("docs/evidence/e0250.md", "（读档写穿）"), "e0250.md")
    check("S8 表尾站「拷贝」→「重复填充」语义（WS29 ⑦⑩记法勘正候选；E-0235 join）",
          grep_doc("docs/evidence/e0235.md", "重复填 n 份"), "e0235.md")
    check("S8 'ltr`' 标签在档（E-0278 CPoReThresholdLis／E-0211 码域）",
          grep_doc("docs/evidence/e0278.md", "CPoReThresholdLis")
          and grep_doc("docs/evidence/e0211.md", "0x6072746c"), "e0278/e0211")

    emit("")
    emit("## 汇计")
    emit("PASS=%d FAIL=%d" % (PASS, FAIL))
    sys.exit(0 if FAIL == 0 else 1)


if __name__ == "__main__":
    try:
        main()
    finally:
        if "--write" in sys.argv:
            SUM.write_bytes(("\n".join(LINES) + "\n").encode("utf-8"))
            h = hashlib.sha256(SUM.read_bytes()).hexdigest()
            print("WROTE %s sha256=%s" % (SUM, h))
        elif "--check" in sys.argv:
            disk = SUM.read_bytes()
            h_disk = hashlib.sha256(disk).hexdigest()
            out = "\n".join(LINES) + "\n"
            h_calc = hashlib.sha256(out.encode("utf-8")).hexdigest()
            print("CHECK %s sha256=%s %s" % (SUM, h_disk,
                                             "OK" if h_disk == h_calc and disk.decode("utf-8") == out else "MISMATCH"))
            sys.exit(0 if h_disk == h_calc else 1)
        else:
            print("\n".join(LINES[-8:]))
            print("PASS=%d FAIL=%d" % (PASS, FAIL))
            sys.exit(0 if FAIL == 0 else 1)
