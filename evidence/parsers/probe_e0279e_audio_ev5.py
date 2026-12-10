#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0279e 主探针（AUDIO-EV5 纯取证窗 2026-12-10，音频台账轮 17）：AUDIO-W4 沿留「归桥」项清账——
FUN_6f765b80（TSHashTable<CSplatKeys> 扩容重分布体）体 dump＋逐指令转录＋扩容语义定谳。
  S0 身份（Game.dll e04d1716… 哈希门）＋三笔 job raw 证据 ID/subject 机械复读；
  S1 体三段字节摘要钉＋逐站指令钉（体界 329+99+57=485B＋体界外伴随段 0x6f765d34..6f 零外部入站）；
  S2 保桶体 FUN_6f7690b0 触发站字节钉＋单 caller 普查（E8 全库恰 0x6f769129）；
  S3 伴从体钉：FUN_6f76cdf0（cell 清空）/FUN_6f76be60（桶数组包装 resize）/FUN_6f76ade0
     （Storm!405 realloc＋失败回落 401+拷贝+403 释放）/FUN_6f767db0（工厂头插站）；
  S4 语义模型（纯 Python 忠实转录；零执行台零 unicorn）：扩容梯 3→7→…→0x1fff 封顶／
     T4 实况重放（bench 断言 total==2 对合）／继续插入触发点＋扩容后桶分布预期（ZZZZ→桶5、
     N0000→桶1＝共链拆分）／单探针阈 13-14／缓存衰减算术；
  S5 消费面对账（soundinfo/splatkeys.rs 只读标记）＋T4 登记面勘正机械复算
     （colliding_names(5,8) 实返 1 名；ZZZZ&3==N0000&3==1 同桶、&7 5≠1 mask7 拆桶）。
钉值纪律：全部期望值机械引用 REA raw 装配/真实字节/在档 bench 断言（先跑后钉）。零 unicorn 执行台。
用法：python -I probe_e0279e_audio_ev5.py [--write]
摘要：evidence/summaries/e0279e-audio-ev5.txt（--write；自检全过才写；无时间戳/无环境值，双跑同 sha256）。
"""
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
from probe_ui_audio_render_tail_static import Image, DIGEST, DLL  # noqa: E402
import e0279c_static_common as S  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0279e-audio-ev5.txt")
RAW = [
    ("e0279e-grow-body", "out-20261210132710-e0279e-grow-body-svg6.json"),
    ("e0279e-grow-body-b", "out-20261210133449-e0279e-grow-body-b-pl0o.json"),
    ("e0279e-grow-body-c", "out-20261210133658-e0279e-grow-body-c-t8ag.json"),
]
GROW = 0x6F765B80          # 扩容重分布体（本窗正身）
PROBE = 0x6F7690B0         # 保桶体（触发站宿主）
CELLCLR = 0x6F76CDF0       # 桶形 cell 清空助手
RESIZE = 0x6F76BE60        # 桶数组包装 resize
CAPGROW = 0x6F76ADE0       # 包装容量扩（Storm!405 realloc）
FACTORY = 0x6F767DB0       # vt+4 节点工厂（头插）
THUNK_401 = 0x6F120628
THUNK_405 = 0x6F12062E
THUNK_403 = 0x6F1205CE
REG = 0x6FBEE0D4           # 宿主（e0279d 增补⑯② 已定谳，此处只引用）
RANGES = [(0x6F765B80, 0x6F765CC9), (0x6F765CD0, 0x6F765D33), (0x6F765D71, 0x6F765DAA)]
RANGE_SHA = [
    "5a62813d959fca97828453b688922fd829fde38faafc4a5bb4edf5bc1961aa89",   # 329B
    "64db2c0a3b1406f54e2c9426681a319421e4ea00f52f38c6ead85647cafbefdf",   # 99B
    "2e9fd69e39654fee88132454d2599ed9db633bb63bb6ccdcdb1770eb67e16879",   # 57B
]
ORPHAN = (0x6F765D34, 0x6F765D70)   # 体界外伴随段（排水环，静态零外部入站）
COMPANION = [
    (0x6F7690B0, 0x6F76913A, 138, "d86709e901819a6ea765f62794e1115ca354212e62312dad476f9b3710fec690"),  # 保桶体
    (0x6F76CDF0, 0x6F76CE33, 67, "e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa"),   # cell 清空
    (0x6F76BE60, 0x6F76BF55, 245, "87f084c35185b73ac5e6f85500e3b2ba70d695e59154645cede40ac66a227de0"),  # resize
    (0x6F76ADE0, 0x6F76AF20, 320, "54f02e3cb011f775348f721ef8b66578d522f1cf2dc039b229a0228c28b497b3"),  # 容量扩
    (0x6F767DB0, 0x6F767E60, 176, "a4df8167fbfdd15e1778bc283cda56822a328b628f715887e3a329f83cf6f3ad"),  # 工厂
]

out = []
CHECKS = []


def w(s=""):
    out.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    if not cond:
        print("FAIL: %s %s" % (name, str(detail)[:500]))


def fnv(s):
    """引擎哈希（e0279d bench fnv 机械转录；T2/T3/T4 对真实节点+8 验证）。"""
    h = 0x811C9DC5
    for ch in s.encode("latin-1"):
        h = ((h ^ ch) * 0x01000193) & 0xFFFFFFFF
    return h


def colliding_names(n, mod=8):
    """e0279d bench colliding_names 机械转录（T4 向量生成器）。"""
    buckets = {}
    i = 0
    while len(buckets) < n:
        name = "N%04d" % i
        i += 1
        buckets.setdefault(fnv(name) & (mod - 1), []).append(name)
    return sorted(buckets.values(), key=len, reverse=True)[0][:n]


# ---------------------------------------------------------------- S0 身份与 raw 复读
def s0_identity(check, w):
    img = Image(DLL)
    check("s0:sha256", hashlib.sha256(img.data).hexdigest() == DIGEST, DIGEST[:16])
    w("身份：Game.dll sha256=%s（certutil 开窗实跑一致）；基准 War3.exe 487622df…" % DIGEST)
    for tag, fn in RAW:
        p = os.path.join(ROOT, "evidence", "raw", fn)
        d = json.load(open(p, encoding="utf-8"))
        digest = hashlib.sha256(open(p, "rb").read()).hexdigest()
        ids = []
        subj = set()
        n_calls = 0
        for res in d["results"]:
            n_calls += 1
            ev = json.loads(res["result"]["content"][0]["text"])
            if "evidence_id" not in ev:
                continue
            ids.append(ev["evidence_id"][:12])
            subj.add(ev["subject"]["digest"]["sha256"])
        check("s0:raw-%s" % tag, subj == {DIGEST} and len(ids) == n_calls - 1,
              "%s %s" % (digest[:16], ids))
        w("job raw：%s sha256=%s（evidence/%s）evidence_id 前 12=%s" % (fn, digest, fn, ",".join(ids)))
    return img


# ---------------------------------------------------------------- S1 体三段＋逐站钉
def s1_body(img, check, w):
    ok = True
    for (a, b), sha in zip(RANGES, RANGE_SHA):
        o1, o2 = img.off(a), img.off(b)
        d = img.data[o1:o2]
        got = hashlib.sha256(d).hexdigest()
        check("s1:range-%08x" % a, got == sha and len(d) == b - a, "%d %s" % (len(d), got[:16]))
        ok = ok and got == sha
    tot = sum(b - a for a, b in RANGES)
    check("s1:total-485", tot == 485, tot)
    w("体界：3 段 [0x6f765b80,0x6f765cc9)+[0x6f765cd0,0x6f765d33)+[0x6f765d71,0x6f765daa)＝"
      "329+99+57=485B（三段 sha256 钉全中；REA info 记 488B＝provider 体集合记账含段缘，"
      "差 3B 不在段内）；段间字节＝0xEB06 回跳立即数＋8D9B…6B 对齐 nop。")
    d = S.dis(img, GROW, 300, 0x240)
    pin = lambda rows: S.pins(img, GROW, rows, 0x240)  # noqa: E731
    # 序言与局部 cell 构造（栈上空桶形 cell：{0xdddddddd, self+4, ~self+4}）
    check("s1:prologue", pin([
        (0x6F765B80, "push", "ebp"), (0x6F765B81, "mov", "ebp,esp"),
        (0x6F765B83, "sub", "esp,0x18"), (0x6F765B86, "mov", "eax,ecx"),
        (0x6F765B88, "mov", None), (0x6F765B8F, "mov", None),
        (0x6F765BA3, "mov", "[ebp-0x14],eax"), (0x6F765BA6, "not", "esi"),
        (0x6F765BA9, "mov", "[ebp-0x10],esi"), (0x6F765BAC, "call", "0x6f76cdf0")]))
    check("s1:locals", pin([
        (0x6F765B97, "mov", None), (0x6F765B9A, "inc", "eax"), (0x6F765B9B, "mov", "[ebp-0xc],eax"),
        (0x6F765BB9, "mov", "ebx,0xc"), (0x6F765BBE, "mov", "[ebp-0x18],ebx"),
        (0x6F765BC4, "cmp", None), (0x6F765BC7, "jbe", "0x6f765c37")]))
    # loop1：逐桶弹头（bucket.+8 为锚槽，unlink 写回推进）→ 局部链尾插
    check("s1:loop1-head", pin([
        (0x6F765BD0, "mov", None), (0x6F765BD3, "mov", None), (0x6F765BD6, "mov", None),
        (0x6F765BDA, "test", "esi,esi"), (0x6F765BDC, "jle", "0x6f765c2b"),
        (0x6F765BDE, "lea", None), (0x6F765BE1, "mov", None), (0x6F765BE3, "test", "ebx,ebx"),
        (0x6F765BE5, "je", "0x6f765c13"), (0x6F765BE7, "mov", None),
        (0x6F765BEA, "test", "ecx,ecx"), (0x6F765BEC, "jg", None), (0x6F765BEE, "not", "ecx")]))
    check("s1:loop1-unlink", pin([
        (0x6F765BF4, "sub", None), (0x6F765BF7, "add", "ecx,eax"), (0x6F765BF9, "mov", None),
        (0x6F765BFB, "mov", None), (0x6F765BFD, "mov", None), (0x6F765C00, "mov", None),
        (0x6F765C03, "mov", None), (0x6F765C09, "mov", None)]))
    check("s1:loop1-splice", pin([
        (0x6F765C10, "mov", "ecx,[ebp-0x14]"), (0x6F765C13, "mov", None),
        (0x6F765C15, "mov", None), (0x6F765C18, "mov", None), (0x6F765C1B, "mov", None),
        (0x6F765C1E, "mov", "ecx,edx"), (0x6F765C20, "mov", "ebx,[ebp-0x18]"),
        (0x6F765C23, "mov", None), (0x6F765C26, "mov", "[ebp-0x14],ecx"),
        (0x6F765C29, "jmp", "0x6f765bd0"),
        (0x6F765C2B, "inc", "edi"), (0x6F765C2C, "add", "edx,0xc"),
        (0x6F765C32, "cmp", None), (0x6F765C35, "jb", "0x6f765bd0")]))
    # resize 站（ecx=this+0x14 包装；arg=新桶数）与 param==0 支（掩码:=-1）
    check("s1:resize-site", pin([
        (0x6F765C37, "mov", None), (0x6F765C3A, "mov", None),
        (0x6F765C3D, "push", "esi"), (0x6F765C3E, "lea", "ecx,[ebx+0x14]"),
        (0x6F765C41, "call", "0x6f76be60"), (0x6F765C46, "test", "esi,esi"),
        (0x6F765C48, "je", "0x6f765cc2")]))
    check("s1:loop2-normalize", pin([
        (0x6F765C54, "mov", "edi,[ebx+0x1c]"), (0x6F765C57, "add", "edi,edx"),
        (0x6F765C59, "cmp", None), (0x6F765C5C, "je", "0x6f765cb3"),
        (0x6F765C9D, "mov", None), (0x6F765CA3, "mov", None), (0x6F765CA5, "not", "ebx"),
        (0x6F765CA7, "mov", None), (0x6F765CAD, "mov", "[edi],0xc"),
        (0x6F765CB3, "add", "edx,0xc"), (0x6F765CB6, "dec", "eax"),
        (0x6F765CBD, "jne", "0x6f765c54")]))
    check("s1:mask-write", pin([
        (0x6F765CBF, "mov", None), (0x6F765CC2, "lea", None),
        (0x6F765CC5, "mov", None), (0x6F765CC8, "jmp", "0x6f765cd0")]))
    # loop3：弹局部链头（锚槽 [ebp-0x10] 自推进）→ hash&新掩码 → 新桶尾插
    check("s1:loop3-head", pin([
        (0x6F765CD0, "mov", "edx,[ebp-0x10]"), (0x6F765CD3, "test", "edx,edx"),
        (0x6F765CD5, "jle", "0x6f765d71"), (0x6F765CDB, "mov", None),
        (0x6F765CDE, "and", None), (0x6F765CE1, "lea", None),
        (0x6F765CE4, "mov", "eax,[ebx+0x1c]"), (0x6F765CE7, "mov", None),
        (0x6F765CEA, "lea", None), (0x6F765CED, "add", "esi,edx")]))
    check("s1:loop3-splice", pin([
        (0x6F765D1E, "mov", None), (0x6F765D21, "mov", None),
        (0x6F765D23, "mov", None), (0x6F765D26, "mov", None), (0x6F765D29, "mov", None),
        (0x6F765D2C, "mov", None), (0x6F765D2F, "mov", None),
        (0x6F765D32, "jmp", "0x6f765cd0")]))
    # 体界外伴随段（排水环）与收尾（局部链关闭＋ret 4）
    check("s1:orphan-loop", pin([
        (0x6F765D34, "test", "edx,edx"), (0x6F765D36, "jle", "0x6f765d71"),
        (0x6F765D38, "mov", "esi,[ebp-0x18]"), (0x6F765D3B, "add", "esi,edx"),
        (0x6F765D6C, "mov", "edx,[ebp-0x10]"), (0x6F765D6F, "jmp", "0x6f765d34")]))
    check("s1:epilogue", pin([
        (0x6F765D71, "mov", None), (0x6F765D74, "pop", "edi"),
        (0x6F765D7B, "test", "edx,edx"), (0x6F765D7D, "jg", "0x6f765d92"), (0x6F765D7F, "not", "edx"),
        (0x6F765D81, "mov", None), (0x6F765D89, "mov", None),
        (0x6F765D8F, "ret", None), (0x6F765DA8, "ret", None)]))
    # 伴随段可达性：全 .text EB/E9/E8 入站普查＝零外部（唯 d4c 内跳与 d6f 回边）
    data = img.data
    _, tv, _vs, _tra, trs = img.text
    tg = set(range(ORPHAN[0], ORPHAN[1]))
    hits = []
    for a in range(tv, tv + trs):
        o = img.off(a)
        b0 = data[o] if o is not None else 0
        if b0 == 0xEB:
            rel = struct.unpack("<b", data[img.off(a + 1):img.off(a + 1) + 1])[0]
            if a + 2 + rel in tg:
                hits.append(a)
        elif b0 in (0xE9, 0xE8):
            rel = struct.unpack("<i", data[img.off(a + 1):img.off(a + 1) + 4])[0]
            if a + (5 if b0 == 0xE9 else 5) + rel in tg:
                hits.append(a)
    check("s1:orphan-no-entry", all(h in (0x6F765D4C, 0x6F765D6F) for h in hits) and hits,
          [hex(h) for h in hits])
    w("伴随段：0x6f765d34..0x6f765d6f＝排水环（弹局部链头→unlink→不重哈希→锚槽重载→回边）；"
      "全 .text EB/E9/E8 入站普查＝{0x6f765d4c 内跳, 0x6f765d6f 回边}＝静态零外部入站（Ghidra 体界外）——"
      "疑编译器外联/清空变体路径，入口未定谳＝沿留不越证。")
    w("逐指令转录（184 条，机械引用 raw procedure_assembly ev_8d7cbdc1…）：见摘要 §A 全表。")
    return ok
# ---------------------------------------------------------------- S2 保桶体触发站
def s2_probe_body(img, check, w):
    check("s2:mask-guard", S.pins(img, PROBE, [
        (0x6F7690B3, "mov", "edx,ecx"), (0x6F7690B6, "mov", None),
        (0x6F7690B9, "cmp", None), (0x6F7690BF, "jb", "0x6f7690c8"),
        (0x6F7690C1, "xor", "eax,eax"), (0x6F7690C5, "ret", None)], 0x90))
    check("s2:decay", S.pins(img, PROBE, [
        (0x6F7690C8, "mov", None), (0x6F7690CB, "cmp", None),
        (0x6F7690CE, "jbe", "0x6f7690d8"), (0x6F7690D0, "add", None),
        (0x6F7690D3, "mov", None), (0x6F7690D8, "mov", None)], 0x90))
    check("s2:walk", S.pins(img, PROBE, [
        (0x6F7690E3, "lea", None), (0x6F7690E6, "mov", None),
        (0x6F7690E9, "lea", None), (0x6F7690EC, "mov", None),
        (0x6F7690EF, "test", "ecx,ecx"), (0x6F7690F1, "jle", "0x6f769110"),
        (0x6F7690F3, "inc", None), (0x6F7690F6, "cmp", None),
        (0x6F7690FA, "ja", "0x6f769118")], 0x90))
    check("s2:walker", S.pins(img, PROBE, [
        (0x6F7690FE, "je", "0x6f769106"), (0x6F769100, "mov", None),
        (0x6F769102, "add", None), (0x6F769106, "lea", None),
        (0x6F769109, "mov", None), (0x6F76910E, "jg", "0x6f7690f3"),
        (0x6F769110, "pop", "esi"), (0x6F769111, "xor", "eax,eax")], 0x90))
    check("s2:grow-site", S.pins(img, PROBE, [
        (0x6F769118, "lea", None), (0x6F76911F, "mov", None),
        (0x6F769126, "push", "eax"), (0x6F769127, "mov", "ecx,edx"),
        (0x6F769129, "call", "0x6f765b80"), (0x6F76912F, "mov", None),
        (0x6F769136, "ret", None)], 0x90))
    check("s2:sole-caller", S.e8_sites(img, GROW) == [0x6F769129], S.e8_sites(img, GROW))
    w("触发站（字节级）：mask≥0x1fff→ret0 永不扩容（cmp 0x1fff/jb，0x6f7690b9）；缓存衰减＝"
      "cache≤3→0、≥4→cache−3（cmp 3/jbe，0x6f7690cb，逐 GetOrAdd 探测一次）；桶链走查逐节点 "
      "cache+1，cache>13 即扩容（cmp 0xd/ja，0x6f7690f6，13 不触发）；扩容实参＝LEA EAX,[EDI*2+2]"
      "＝mask×2+2＝新桶数（0x6f769118）、扩容前 cache:=0（0x6f76911f）、调用站 0x6f769129、返 1"
      "（GetOrAdd 据此重算 idx）；E8 全库直调站恰 1＝0x6f769129；保桶体整段 [0x6f7690b0,0x6f76913a) "
      "138B sha256 钉（见 s3:digest）。")


# ---------------------------------------------------------------- S3 伴从体钉
def s3_companions(img, check, w):
    # 五伴从体整段 sha256 钉（字节级：保桶体/cell 清空/resize/容量扩/工厂）
    for a, b, n, sha in COMPANION:
        o1, o2 = img.off(a), img.off(b)
        d = img.data[o1:o2]
        check("s3:digest-%08x" % a, len(d) == n and hashlib.sha256(d).hexdigest() == sha,
              "%d %s" % (len(d), hashlib.sha256(d).hexdigest()[:16]))
    check("s3:cellclr", S.pins(img, CELLCLR, [
        (0x6F76CDF2, "mov", "edi,ecx"), (0x6F76CDF4, "mov", None),
        (0x6F76CDF7, "test", "edx,edx"), (0x6F76CDF9, "jle", "0x6f76ce30"),
        (0x6F76CDFB, "mov", None), (0x6F76CDFD, "add", "eax,edx"),
        (0x6F76CE03, "je", "0x6f76cdf4"), (0x6F76CE2E, "jmp", "0x6f76cdf4"),
        (0x6F76CE32, "ret", None)], 0x50))
    check("s3:resize-shape", S.pins(img, RESIZE, [
        (0x6F76BE67, "mov", None), (0x6F76BE6E, "mov", None),
        (0x6F76BE71, "cmp", "ebx,eax"), (0x6F76BE73, "jbe", "0x6f76beed"),
        (0x6F76BE75, "cmp", None), (0x6F76BE77, "jbe", "0x6f76bea2"),
        (0x6F76BE79, "mov", None), (0x6F76BE81, "call", "0x6f763a10"),
        (0x6F76BE9D, "call", "0x6f76ade0")], 0x100))
    check("s3:resize-init", S.pins(img, RESIZE, [
        (0x6F76BEC1, "mov", None), (0x6F76BEC7, "mov", None), (0x6F76BECE, "mov", None),
        (0x6F76BED0, "not", "eax"), (0x6F76BED2, "mov", None), (0x6F76BED8, "mov", None),
        (0x6F76BEE1, "mov", None),
        (0x6F76BEFF, "call", "0x6f76cdf0"), (0x6F76BF49, "mov", None),
        (0x6F76BF52, "ret", None)], 0x100))
    check("s3:capgrow", S.pins(img, CAPGROW, [
        (0x6F76ADF4, "cmp", None), (0x6F76AE48, "push", "0x10"),
        (0x6F76AE4F, "mov", None), (0x6F76AE51, "push", "0x6fbb47d0"),
        (0x6F76AE5B, "call", "0x6f12062e"), (0x6F76AE60, "mov", None),
        (0x6F76AE65, "jne", "0x6f76af16"), (0x6F76AE74, "call", "0x6f120628"),
        (0x6F76AEC7, "call", "0x6f76cdf0"), (0x6F76AF11, "call", "0x6f1205ce"),
        (0x6F76AF1C, "ret", None)], 0x140))
    check("s3:factory", S.pins(img, FACTORY, [
        (0x6F767DB9, "or", None), (0x6F767DC0, "push", None),
        (0x6F767DC2, "push", "0x6fbb4614"), (0x6F767DC7, "add", None),
        (0x6F767DCB, "call", "0x6f120628"), (0x6F767DD6, "call", "0x6f75f8b0"),
        (0x6F767DE4, "mov", None), (0x6F767DE6, "add", "edx,esi"),
        (0x6F767DEF, "lea", None), (0x6F767E21, "lea", None),
        (0x6F767E24, "mov", None), (0x6F767E26, "mov", None),
        (0x6F767E29, "mov", None), (0x6F767E3C, "mov", None),
        (0x6F767E57, "mov", None), (0x6F767E5D, "ret", None)], 0xC0))
    w("伴从体：①FUN_6f76cdf0＝桶形 cell 清空（walk 基 cell.+0、锚槽 cell.+8 自推进弹头、"
      "节点只摘链不释放；FUN_6f765b80 入口 0x6f765bac 对新建空 cell＝防御性空转）；"
      "②FUN_6f76be60＝包装 {+0 容量,+4 计数,+8 基,+0xc 粒度} resize：grow 路径容量不足时"
      "按粒度对齐调 FUN_6f76ade0，新桶区初始化 {0xdddddddd, self+4, ~self+4}，计数:=新值；"
      "收缩路径逐桶 FUN_6f76cdf0 清链（节点不释放）后计数:=新值——旧桶数组块不被显式 free；"
      "③FUN_6f76ade0＝容量扩真身：Storm!405（thunk 0x6f12062e）realloc(旧基, param×12, "
      "'.?AV_?TSExplicitList@UCSplatKeys@'@0x6fbb47d0, −2, 0x10)＝成功即 realloc 内部释放旧块；"
      "失败回落 Storm!401（thunk 0x6f120628）新分配＋逐桶拷贝空 cell＋Storm!403"
      "（thunk 0x6f1205ce）释放旧块——**扩容全程零节点释放**；④FUN_6f767db0＝vt+4 工厂"
      "（Ordinal_401(0x40+名长, '.?AUCSplatKeys@'@0x6fbb4614, −2, 旗|8)＋ctor FUN_6f75f8b0）"
      "＝**头插**：bucket.+8←新柄（0x6f767e3c/0x6f767e57）、new.f4←旧首柄（0x6f767e29）、"
      "旧首.f0←新 cell（0x6f767e3a/0x6f767e55）——与 grow loop3 尾插对照＝插入序双形态定谳。")
    w("布局定谳：节点＝{+0 vt,+8 哈希,+0xc 桶链 f0,+0x10 桶链 f4,+0x14 MRU f0,+0x18 MRU f4,"
      "+0x1c intern 名,…}（链 cell＝节点基+0xc，walk 恒定基 0xc 与工厂 cell 算式双方要求 "
      "bucket.+0==0xc——live 桶恒值，惰建规范站 FUN_6f767470 体未 dump＝沿留低优）；"
      "e0279d T4 走查编码 next=[柄+0x10] 与本转录逐字节互洽（cell=柄+0xc、f4=cell+4）。")


# ---------------------------------------------------------------- S4 语义模型（纯 Python 忠实转录）
class Node:
    __slots__ = ("name", "hash", "next")

    def __init__(self, name):
        self.name = name
        self.hash = fnv(name)
        self.next = None


class Bucket:
    """桶 cell 行为面：head=桶.+8 锚槽（第一柄/尾插序首元）；anchor=桶.+4 尾指针（行为无关，略）。"""

    def __init__(self):
        self.head = None

    def insert_head(self, node):        # 工厂 FUN_6f767db0 头插
        node.next = self.head
        self.head = node

    def append_tail(self, node):        # grow loop3 尾插（桶.+4 尾指针推进）
        if self.head is None:
            self.head = node
        else:
            p = self.head
            while p.next is not None:
                p = p.next
            p.next = node

    def pop_head(self):                 # loop1/FUN_6f76cdf0 弹头（锚槽自推进；unlink 清 cell＝[EDX]=0/[EDX+4]=0）
        n = self.head
        if n is not None:
            self.head = n.next
            n.next = None
        return n

    def walk(self):
        n = self.head
        while n is not None:
            yield n
            n = n.next


class Sim:
    """TSHashTable<CSplatKeys> 行为面（FUN_6f7690b0/FUN_6f765b80 忠实转录；惰建=e0279d 已证 4 桶/掩码 3）。"""

    def __init__(self):
        self.mask = -1
        self.buckets = None
        self.cache = 0
        self.grow_log = []

    def lazy(self):
        self.buckets = [Bucket() for _ in range(4)]
        self.mask = 3

    def probe(self, idx):
        """FUN_6f7690b0：ret True＝扩容发生（GetOrAdd 须重算 idx）。"""
        if self.mask >= 0x1FFF:
            return False
        self.cache = 0 if self.cache < 4 else self.cache - 3
        b = self.buckets[idx]
        grew = False
        for _ in b.walk():
            self.cache += 1
            if self.cache > 13:
                grew = True
                break
        if grew:
            self.cache = 0
            self.grow(self.mask * 2 + 2)
        return grew

    def grow(self, new_count):
        """FUN_6f765b80：loop1 逐桶弹头→局部尾插；resize（节点零释放）；掩码:=param−1；loop3 弹局部头→尾插。"""
        local = []
        for b in self.buckets:
            while True:
                n = b.pop_head()
                if n is None:
                    break
                local.append(n)
        self.buckets = [Bucket() for _ in range(new_count)]
        self.mask = new_count - 1
        self.grow_log.append(new_count)
        while local:
            n = local.pop(0)
            self.buckets[n.hash & self.mask].append_tail(n)

    def insert(self, name):
        """GetOrAdd 行为面：探桶（或扩容后重算 idx）→工厂头插。"""
        if self.mask == -1:
            self.lazy()
        idx = fnv(name) & self.mask
        if self.probe(idx):
            idx = fnv(name) & self.mask
        self.buckets[idx].insert_head(Node(name))
        return idx

    def walk_total(self):
        return sum(1 for b in self.buckets for _ in b.walk())

    def chain(self, idx):
        return [n.name for n in self.buckets[idx].walk()] if 0 <= idx < len(self.buckets) else None


def s4_model(check, w):
    # v1 惰建→封顶梯（全同桶向量：fnv&0x1fff 恒同值，逐梯触发）：3→7→…→0xfff→0x1fff（11 次）后封顶
    v = fnv("W00000") & 0x1FFF
    pool = []
    i = 0
    while len(pool) < 400:
        nm = "W%05d" % i
        if fnv(nm) & 0x1FFF == v:
            pool.append(nm)
        i += 1
    sim = Sim()
    seen = []
    for nm in pool:
        sim.insert(nm)
        seen.append(sim.mask)
    ladder = [m for m in dict.fromkeys(seen) if m >= 0]
    check("v1:ladder", ladder == [3, 7, 15, 31, 63, 127, 255, 511, 1023, 2047, 4095, 8191], ladder)
    check("v1:cap", sim.mask == 8191 and len(sim.grow_log) == 11 and
          sim.grow_log == [8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192] and
          sim.probe(fnv(pool[-1]) & 8191) is False,
          "%s %s" % (sim.mask, sim.grow_log))
    w("v1 封顶梯（全同桶 &0x1fff 向量 %d 名）：mask 序列 %s＝11 次 grow（4→8192 桶；每次新桶数＝"
      "mask×2+2，grow_log=%s）；mask=0x1fff 后探测恒不扩容（cmp 0x1fff/jb 守门）——与 AnimLookups 族"
      "上限 8192 桶同口径。" % (len(pool), ladder, sim.grow_log))
    # v2 T4 实况重放：T2 WSL0（后 T3 真 ctor 原位重构造清场）→ZZZZ→N0000
    sim = Sim()
    sim.insert("WSL0")           # T2
    sim = Sim()                  # T3 FUN_6f75ef50 原位重构造＝清场（bench 实况）
    sim.insert("ZZZZ")           # T3 缺省支节点注册（惰建 4 桶）
    sim.insert("N0000")          # T4 colliding_names(5,8) 实返 1 名
    check("v2:total", sim.walk_total() == 2 and sim.mask == 3 and sim.cache == 1,
          "%d mask=%s cache=%s" % (sim.walk_total(), sim.mask, sim.cache))
    check("v2:cochain", fnv("ZZZZ") & 3 == 1 and fnv("N0000") & 3 == 1 and
          sim.chain(1) == ["N0000", "ZZZZ"], sim.chain(1))
    w("v2 T4 实况重放：ZZZZ（&3=1）＋N0000（&3=1）同桶共链；头插序 walk＝[N0000, ZZZZ]；"
      "cache＝1（探 1 节点链）、mask 恒 3 不扩容——与在档 bench 断言逐值对合"
      "（t4:walk-total total==len(names)+1==2、t4:no-grow-yet mask==3、t4:roundtrip-hit-all）。")
    # v3 继续插入→触发点＋扩容后分布预期（共链拆分＋保序搬运）
    sim = Sim()
    ins_order = ["ZZZZ", "N0000"]
    sim.insert("ZZZZ")
    sim.insert("N0000")
    ext = []
    i = 0
    while len(ext) < 8:
        nm = "N%04d" % i
        if fnv(nm) & 3 == 1 and fnv(nm) != fnv("N0000"):
            ext.append(nm)
        i += 1
    trigger_at = None
    for k, nm in enumerate(ext):
        before = len(sim.chain(fnv(nm) & sim.mask) or [])
        m0 = sim.mask
        sim.insert(nm)
        ins_order.append(nm)
        if sim.mask != m0 and trigger_at is None:
            trigger_at = (k, nm, before)
    check("v3:trigger", trigger_at is not None and sim.mask == 7 and sim.grow_log == [8],
          "%s %s %s" % (trigger_at, sim.mask, sim.grow_log))
    chains = {i: sim.chain(i) for i in range(8) if sim.chain(i)}
    ok_split = (sim.chain(1) is not None and "N0000" in sim.chain(1) and
                "ZZZZ" in (sim.chain(5) or []) and "N0000" not in (sim.chain(5) or []) and
                fnv("ZZZZ") & 7 == 5 and fnv("N0000") & 7 == 1)
    check("v3:split-strict", ok_split, str(chains))
    # 保序搬运：扩容后各桶链＝扩入序倒读（工厂头插序 walk 序）按 fnv&7 过滤
    expect = {}
    for nm in reversed(ins_order):
        expect.setdefault(fnv(nm) & 7, []).append(nm)
    check("v3:order-preserved", all(chains.get(i, []) == expect[i] for i in expect),
          "got=%s expect=%s" % (str(chains), str(expect)))
    w("v3 扩容分布预期：自 v2 态续插同桶（&3=1）名至触发——触发插入＝第 %s 名 %s（探时链长 %s，"
      "衰减算术：先 ≤3→0/≥4→−3 再逐节点+1，累计>13）；grow 后 mask 3→7（8 桶）；"
      "**T4 共链拆分＝ZZZZ→桶 5（&7=5）、N0000→桶 1（&7=1）**；保序搬运＝扩容后各桶链＝扩入序"
      "倒读（工厂头插 walk 序）按 fnv&新掩码过滤（v3:order-preserved 逐名断言）；扩容后桶分布 %s。"
      % (trigger_at[0] if trigger_at else "?", trigger_at[1] if trigger_at else "?",
         trigger_at[2] if trigger_at else "?", str(chains)))
    # v4 单探针阈：手工构造 13/14 节点桶（隔离插入期缓存累积），cache=0 直探
    for n, expect in ((13, False), (14, True)):
        sim = Sim()
        sim.lazy()
        b = sim.buckets[1]
        tail = None
        for k in range(n):
            nd = Node("T%02d" % k)
            nd.hash = fnv("T%02d" % k)
            if tail is None:
                b.head = nd
            else:
                tail.next = nd
            tail = nd
        sim.cache = 0
        grew = sim.probe(1)
        check("v4:thresh-%d" % n, grew == expect, "%s %s" % (grew, sim.mask))
    w("v4 阈值：探前链长 13→cache 13 不越（13 不>13）不扩容；14→cache 14>13 扩容——"
      "「单探针阈 14/缓存累积阈 >13」双通道，登记面旧读「链深阈值 13 未越」语义精化为"
      "「跨调用衰减 3 的累积器（衰减−3/探测、逐节点+1、>13 触发、触发前清 0）」。")
    # v5 衰减算术钉
    sim = Sim()
    sim.lazy()
    tab = []
    for c0 in (0, 1, 3, 4, 5, 13, 14):
        sim.cache = c0
        grew = sim.probe(1)
        tab.append((c0, sim.cache, grew))
        sim.cache = c0
    check("v5:decay-table", tab == [(0, 0, False), (1, 0, False), (3, 0, False), (4, 1, False),
                                    (5, 2, False), (13, 10, False), (14, 11, False)], str(tab))
    w("v5 衰减算术（空桶探针）：cache 0/1/3→0；4→1；5→2；13→10；14→11（先衰减后累加 0 节点；"
      "空链不触发）。")


# ---------------------------------------------------------------- S5 消费面对账＋勘正复算
def s5_recon(check, w):
    names = colliding_names(5, 8)
    check("v6:colliding-names", names == ["N0000"], str(names))
    check("v6:fnv-pins", fnv("WSL0") == 0x130A399B and fnv("ZZZZ") == 0xE6EAC4A5 and
          fnv("N0000") == 0x1735D401, "%s %s %s" % (hex(fnv("WSL0")), hex(fnv("ZZZZ")), hex(fnv("N0000"))))
    check("v6:same-bucket", fnv("ZZZZ") & 3 == 1 and fnv("N0000") & 3 == 1 and
          fnv("ZZZZ") & 7 == 5 and fnv("N0000") & 7 == 1,
          "%d %d %d %d" % (fnv("ZZZZ") & 3, fnv("N0000") & 3, fnv("ZZZZ") & 7, fnv("N0000") & 7))
    p = os.path.join(ROOT, "crates", "war3", "src", "soundinfo", "splatkeys.rs")
    txt = open(p, encoding="utf-8").read()
    marks = ["扩容重分布体未 dump", "FUN_6f765b80", "grow_requests", "链深>13"]
    check("s5:markers", all(m in txt for m in marks), [m for m in marks if m not in txt])
    w("勘正复算（v6）：colliding_names(5,8) 实返 ['N0000']＝1 名（N0000..N0007 恰散满 mod-8 八桶，"
      "函数返回＝最长桶列表截断）——e0279d 登记面「T4 5 个 mod-8 碰撞名同桶共链」勘正候选：实况＝"
      "ZZZZ+names 两节点同桶（&3=1；mod-8 不同桶：ZZZZ&7=5、N0000&7=1），「5」为实参非返回；"
      "f nv 钉 WSL0=0x130a399b/ZZZZ=0xe6eac4a5 与在档 bench/产品钉同值。")
    w("消费面对账（crates/war3/src/soundinfo/splatkeys.rs 只读，零触碰）：现行「扩容重分布不建模＝"
      "带界沿留、触发仅计 grow_requests」面在本窗定谳后可升级——①重分布建模＝模型 v1–v5 忠实转录"
      "（工厂头插/grow 尾插/保序搬运/衰减缓存触发/mask×2+2/0x1fff 封顶）；②保桶触发注记「链深>13 且 "
      "掩码<0x1fff」精化＝衰减缓存累积器语义（缓存≠单桶链深）；③fnv1 名＝项目内名（实为 XOR 先"
      "乘后序、0x01000193——与 bench fnv 同式，勿改行为只可改名注）。消费窗按本链接线；本窗零 crates/。")


# ---------------------------------------------------------------- §A 转录全表（机械引用 raw）
TRANSCRIPT = """0x6f765b80: PUSH EBP
0x6f765b81: MOV EBP, ESP
0x6f765b83: SUB ESP, 0x18
0x6f765b86: MOV EAX, ECX
0x6f765b88: MOV [EBP-0x18], 0xdddddddd
0x6f765b8f: MOV [EBP-0x4], EAX
0x6f765b92: LEA ECX, [EBP-0x18]
0x6f765b95: PUSH EBX
0x6f765b96: PUSH ESI
0x6f765b97: MOV EAX, [EAX+0x24]
0x6f765b9a: INC EAX
0x6f765b9b: MOV [EBP-0xc], EAX
0x6f765b9e: LEA EAX, [EBP-0x14]
0x6f765ba1: MOV ESI, EAX
0x6f765ba3: MOV [EBP-0x14], EAX
0x6f765ba6: NOT ESI
0x6f765ba8: PUSH EDI
0x6f765ba9: MOV [EBP-0x10], ESI
0x6f765bac: CALL 0x6f76cdf0
0x6f765bb1: XOR EDI, EDI
0x6f765bb3: MOV [EBP-0x10], ESI
0x6f765bb6: LEA ECX, [EBP-0x14]
0x6f765bb9: MOV EBX, 0xc
0x6f765bbe: MOV [EBP-0x18], EBX
0x6f765bc1: MOV [EBP-0x14], ECX
0x6f765bc4: CMP [EBP-0xc], EDI
0x6f765bc7: JBE 0x6f765c37
0x6f765bc9: XOR EDX, EDX
0x6f765bcb: MOV [EBP-0x8], EDX
0x6f765bd0: MOV EAX, [EBP-0x4]
0x6f765bd3: MOV EAX, [EAX+0x1c]
0x6f765bd6: MOV ESI, [EDX+EAX+0x8]
0x6f765bda: TEST ESI, ESI
0x6f765bdc: JLE 0x6f765c2b
0x6f765bde: LEA EDX, [EBX+ESI]
0x6f765be1: MOV EBX, [EDX]
0x6f765be3: TEST EBX, EBX
0x6f765be5: JZ 0x6f765c13
0x6f765be7: MOV ECX, [EDX+0x4]
0x6f765bea: TEST ECX, ECX
0x6f765bec: JG 0x6f765bf2
0x6f765bee: NOT ECX
0x6f765bf0: JMP 0x6f765bf9
0x6f765bf2: MOV EAX, EDX
0x6f765bf4: SUB EAX, [EBX+0x4]
0x6f765bf7: ADD ECX, EAX
0x6f765bf9: MOV [ECX], EBX
0x6f765bfb: MOV ECX, [EDX]
0x6f765bfd: MOV EAX, [EDX+0x4]
0x6f765c00: MOV [ECX+0x4], EAX
0x6f765c03: MOV [EDX], 0x0
0x6f765c09: MOV [EDX+0x4], 0x0
0x6f765c10: MOV ECX, [EBP-0x14]
0x6f765c13: MOV [EDX], ECX
0x6f765c15: MOV EAX, [ECX+0x4]
0x6f765c18: MOV [EDX+0x4], EAX
0x6f765c1b: MOV [ECX+0x4], ESI
0x6f765c1e: MOV ECX, EDX
0x6f765c20: MOV EBX, [EBP-0x18]
0x6f765c23: MOV EDX, [EBP-0x8]
0x6f765c26: MOV [EBP-0x14], ECX
0x6f765c29: JMP 0x6f765bd0
0x6f765c2b: INC EDI
0x6f765c2c: ADD EDX, 0xc
0x6f765c2f: MOV [EBP-0x8], EDX
0x6f765c32: CMP EDI, [EBP-0xc]
0x6f765c35: JC 0x6f765bd0
0x6f765c37: MOV EBX, [EBP-0x4]
0x6f765c3a: MOV ESI, [EBP+0x8]
0x6f765c3d: PUSH ESI
0x6f765c3e: LEA ECX, [EBX+0x14]
0x6f765c41: CALL 0x6f76be60
0x6f765c46: TEST ESI, ESI
0x6f765c48: JZ 0x6f765cc2
0x6f765c4a: XOR EDX, EDX
0x6f765c4c: MOV [EBP-0x8], ESI
0x6f765c4f: MOV [EBP-0xc], EDX
0x6f765c52: MOV EAX, ESI
0x6f765c54: MOV EDI, [EBX+0x1c]
0x6f765c57: ADD EDI, EDX
0x6f765c59: CMP [EDI], 0xc
0x6f765c5c: JZ 0x6f765cb3
0x6f765c5e: LEA EBX, [EDI+0x4]
0x6f765c61: MOV ECX, [EBX+0x4]
0x6f765c64: TEST ECX, ECX
0x6f765c66: JLE 0x6f765c9d
0x6f765c68: MOV EAX, [EDI]
0x6f765c6a: ADD EAX, ECX
0x6f765c6c: MOV ESI, [EAX]
0x6f765c6e: TEST ESI, ESI
0x6f765c70: JZ 0x6f765c61
0x6f765c72: MOV EDX, [EAX+0x4]
0x6f765c75: TEST EDX, EDX
0x6f765c77: JG 0x6f765c7d
0x6f765c79: NOT EDX
0x6f765c7b: JMP 0x6f765c84
0x6f765c7d: MOV ECX, EAX
0x6f765c7f: SUB ECX, [ESI+0x4]
0x6f765c82: ADD EDX, ECX
0x6f765c84: MOV [EDX], ESI
0x6f765c86: MOV EDX, [EAX]
0x6f765c88: MOV ECX, [EAX+0x4]
0x6f765c8b: MOV [EDX+0x4], ECX
0x6f765c8e: MOV [EAX], 0x0
0x6f765c94: MOV [EAX+0x4], 0x0
0x6f765c9b: JMP 0x6f765c61
0x6f765c9d: MOV EDX, [EBP-0xc]
0x6f765ca0: MOV EAX, [EBP-0x8]
0x6f765ca3: MOV [EBX], EBX
0x6f765ca5: NOT EBX
0x6f765ca7: MOV [EDI+0x8], EBX
0x6f765caa: MOV EBX, [EBP-0x4]
0x6f765cad: MOV [EDI], 0xc
0x6f765cb3: ADD EDX, 0xc
0x6f765cb6: DEC EAX
0x6f765cb7: MOV [EBP-0xc], EDX
0x6f765cba: MOV [EBP-0x8], EAX
0x6f765cbd: JNZ 0x6f765c54
0x6f765cbf: MOV ESI, [EBP+0x8]
0x6f765cc2: LEA EAX, [ESI-1]
0x6f765cc5: MOV [EBX+0x24], EAX
0x6f765cc8: JMP 0x6f765cd0
0x6f765cd0: MOV EDX, [EBP-0x10]
0x6f765cd3: TEST EDX, EDX
0x6f765cd5: JLE 0x6f765d71
0x6f765cdb: MOV EAX, [EDX+0x8]
0x6f765cde: AND EAX, [EBX+0x24]
0x6f765ce1: LEA ECX, [EAX+EAX*2]
0x6f765ce4: MOV EAX, [EBX+0x1c]
0x6f765ce7: MOV ESI, [EAX+ECX*4]
0x6f765cea: LEA EBX, [EAX+ECX*4]
0x6f765ced: ADD ESI, EDX
0x6f765cef: MOV EDI, [ESI]
0x6f765cf1: TEST EDI, EDI
0x6f765cf3: JZ 0x6f765d1e
0x6f765cf5: MOV ECX, [ESI+0x4]
0x6f765cf8: TEST ECX, ECX
0x6f765cfa: JG 0x6f765d00
0x6f765cfc: NOT ECX
0x6f765cfe: JMP 0x6f765d07
0x6f765d00: MOV EAX, ESI
0x6f765d02: SUB EAX, [EDI+0x4]
0x6f765d05: ADD ECX, EAX
0x6f765d07: MOV [ECX], EDI
0x6f765d09: MOV ECX, [ESI]
0x6f765d0b: MOV EAX, [ESI+0x4]
0x6f765d0e: MOV [ECX+0x4], EAX
0x6f765d11: MOV [ESI], 0x0
0x6f765d17: MOV [ESI+0x4], 0x0
0x6f765d1e: MOV ECX, [EBX+0x4]
0x6f765d21: MOV [ESI], ECX
0x6f765d23: MOV EAX, [ECX+0x4]
0x6f765d26: MOV [ESI+0x4], EAX
0x6f765d29: MOV [ECX+0x4], EDX
0x6f765d2c: MOV [EBX+0x4], ESI
0x6f765d2f: MOV EBX, [EBP-0x4]
0x6f765d32: JMP 0x6f765cd0
0x6f765d34: TEST EDX, EDX
0x6f765d36: JLE 0x6f765d71
0x6f765d38: MOV ESI, [EBP-0x18]
0x6f765d3b: ADD ESI, EDX
0x6f765d3d: MOV EDI, [ESI]
0x6f765d3f: TEST EDI, EDI
0x6f765d41: JE 0x6f765d34
0x6f765d43: MOV ECX, [ESI+0x4]
0x6f765d46: TEST ECX, ECX
0x6f765d48: JG 0x6f765d4e
0x6f765d4a: NOT ECX
0x6f765d4c: JMP 0x6f765d55
0x6f765d4e: MOV EAX, ESI
0x6f765d50: SUB EAX, [EDI+0x4]
0x6f765d53: ADD ECX, EAX
0x6f765d55: MOV [ECX], EDI
0x6f765d57: MOV ECX, [ESI]
0x6f765d59: MOV EAX, [ESI+0x4]
0x6f765d5c: MOV [ECX+0x4], EAX
0x6f765d5f: MOV [ESI], 0x0
0x6f765d65: MOV [ESI+0x4], 0x0
0x6f765d6c: MOV EDX, [EBP-0x10]
0x6f765d6f: JMP 0x6f765d34
0x6f765d71: MOV ECX, [EBP-0x14]
0x6f765d74: POP EDI
0x6f765d75: POP ESI
0x6f765d76: POP EBX
0x6f765d77: TEST ECX, ECX
0x6f765d79: JZ 0x6f765da5
0x6f765d7b: TEST EDX, EDX
0x6f765d7d: JG 0x6f765d92
0x6f765d7f: NOT EDX
0x6f765d81: MOV [EDX], ECX
0x6f765d83: MOV EAX, [EBP-0x14]
0x6f765d86: MOV ECX, [EBP-0x10]
0x6f765d89: MOV [EAX+0x4], ECX
0x6f765d8c: MOV ESP, EBP
0x6f765d8e: POP EBP
0x6f765d8f: RET 0x4
0x6f765d92: LEA EAX, [EBP-0x14]
0x6f765d95: SUB EAX, [ECX+0x4]
0x6f765d98: ADD EDX, EAX
0x6f765d9a: MOV [EDX], ECX
0x6f765d9c: MOV EAX, [EBP-0x14]
0x6f765d9f: MOV ECX, [EBP-0x10]
0x6f765da2: MOV [EAX+0x4], ECX
0x6f765da5: MOV ESP, EBP
0x6f765da7: POP EBP
0x6f765da8: RET 0x4"""


# ---------------------------------------------------------------- main
def main():
    img = s0_identity(check, w)
    s1_body(img, check, w)
    s2_probe_body(img, check, w)
    s3_companions(img, check, w)
    s4_model(check, w)
    s5_recon(check, w)
    n_all = len(CHECKS)
    ok_all = all(ok for _n, ok in CHECKS)
    w("")
    w("§A FUN_6f765b80 逐指令转录（184 条；体三段 485B sha256 钉；含体界外伴随段 0x6f765d34..6f；"
      "助记符/操作数机械引用 raw ev_8d7cbdc1…，栈操作数缩写 [EBP±x]/[EDX+…] 形）：")
    w("")
    for line in TRANSCRIPT.splitlines():
        w(line)
    w("")
    w("自检 %d/%d %s；静态=True 模型=True 对账=True" %
      (n_all, n_all, "PASS" if ok_all else "FAIL"))
    w("结论：")
    w("  ① FUN_6f765b80(thiscall, [esp+8]=新桶数)＝TSHashTable<CSplatKeys> 扩容重分布体："
      "loop1 逐旧桶弹头（bucket.+8 锚槽自推进，恒定 walk 基 0xc）→栈上局部桶形 cell 尾插；"
      "FUN_6f76be60 resize（包装 {+0 容量,+4 计数,+8 基,+0xc 粒度}；容量不足按粒度对齐 "
      "FUN_6f76ade0=Storm!405 realloc，失败回落 401+拷贝+403；旧数组块零显式 free）；"
      "loop2 新桶规范化 {0xc, self+4, ~self+4}；掩码:=param−1；loop3 弹局部链头→hash&新掩码→"
      "新桶尾插（全局序＝旧桶头出序＝头插序，保序搬运）；节点全程零释放；尾段关闭局部链；ret 4。")
    w("  ② 触发（FUN_6f7690b0 字节级）：mask≥0x1fff 永不扩容（封顶 8192 桶，与 AnimLookups 族同口径）；"
      "缓存＝跨探测衰减累积器（每次探测先 ≤3→0/≥4→−3，再逐节点 +1，>13 触发；触发前清 0）；"
      "扩容实参＝mask×2+2＝新桶数；GetOrAdd 探测返 1 重算 idx。单探针阈＝探前链长 ≥14；"
      "链长 ≤13 靠连续探测累积触发。")
    w("  ③ 插入序双形态：工厂 FUN_6f767db0＝头插（bucket.+8←新柄）；grow loop3＝尾插（保序搬运）——"
      "T4 实况向量（ZZZZ+N0000 同桶 &3=1）若续插触发扩容：mask 3→7 共链拆分（ZZZZ→桶 5、N0000→桶 1）。")
    w("  ④ 勘正候选：e0279d T4 登记「5 个 mod-8 碰撞名」实况＝1 名（colliding_names(5,8) 返回最长桶列表 "
      "['N0000']）；「链深阈值 13」精化＝衰减缓存累积器语义；0x6f816458 域外新增＝体界外伴随段 "
      "0x6f765d34..6f（排水环，静态零外部入站＝沿留）。")
    w("  ⑤ 消费面（后续消费窗）：splatkeys.rs 扩容重分布可按本转录建模（v1–v5 向量即验收向量）；"
      "grow_requests 触发计数升级为衰减缓存模型。本窗零 crates/ 触碰。")
    w("适用范围：静态字节（capstone 真字节＋REA raw 双通道）＋纯 Python 忠实转录模型；"
      "运行期行为归 TR-HARNESS。零 War3.exe 启动/attach、零运行期探针、零执行台、零视觉判读。")
    text = "\n".join(out) + "\n"
    if WRITE:
        if not ok_all:
            print("SELF-CHECK FAILED — summary not written")
            sys.exit(1)
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("wrote %s sha256=%s" % (SUMM, hashlib.sha256(text.encode()).hexdigest()))
    print("checks %d/%d %s" % (sum(1 for _n, ok in CHECKS if ok), n_all,
                               "PASS" if ok_all else "FAIL"))
    sys.exit(0 if ok_all else 1)


if __name__ == "__main__":
    main()
