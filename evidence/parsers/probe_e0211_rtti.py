#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0211_rtti.py v1 — E-0211 面3 JASS 脚本域 RTTI 普查（零桥）。

类名串→TD→COL→vtable（与 probe_e0178_static locate_class 同构，E-0031 约定）。
普查对象：
  §1 Jass2 家族：CJassFunc、JassFrame/JassHandle/JassString/JassThreadLocal/JassArray
     （struct 名在 TD 域即证身份）、TSHashTable<JassHandle,HASHKEY_CONSTSTR>、
     TAllocatorHashTable<JassHandle,HASHKEY_CONSTSTR,256>、TSExplicitList<JassHandle,…>
  §2 脚本域注册表族：Agent2HandleReg/Func2AgentReg/Filter2AgentReg（struct）+
     其 TSHashTable/TSExplicitList/TAllocatorHashTable 模板实例
  §3 CAgent 基准复核（E-0178 TD 0x6fb79e9c→COL 0x6fa6afd4→vt 0x6f950bd0 24 槽）
  §4 CAgentPtr<T> 模板全谱 + CTriggerExecution/CTrigger 族 RTTI 名普查
  §5 TriggerActionNode TD（0x6f27a3f0/0x6f27a5e0 分配串 s_AUTriggerActionNode）
用法: python -I probe_e0211_rtti.py <repo根> <输出摘要.txt>
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

REPO = sys.argv[1] if len(sys.argv) > 1 else r"D:\code\GameCode\war3rs"
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.join(
    REPO, "evidence", "summaries", "e0211-rtti.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

L = []
A = L.append
CK = {"p": 0, "f": 0}


def ck(cond, label):
    CK["p" if cond else "f"] += 1
    if not cond:
        A("!! FAIL: %s" % label)
    return cond


def sha(b):
    return hashlib.sha256(b).hexdigest()


blob = open(GAME, "rb").read()
ck(sha(blob) == GAME_SHA, "Game.dll sha256")
pe = struct.unpack_from("<I", blob, 0x3C)[0]
nsec = struct.unpack_from("<H", blob, pe + 6)[0]
opt = pe + 24
image_base = struct.unpack_from("<I", blob, opt + 28)[0]
sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]
SECS = []
for i in range(nsec):
    o = sec_tab + i * 40
    name = blob[o:o + 8].rstrip(b"\0").decode("latin1")
    vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", blob, o + 8)
    SECS.append((name, image_base + vaddr, max(vsize, rsize), raddr, rsize))
TEXT = next(s for s in SECS if s[0] == ".text")
RDATA = next(s for s in SECS if s[0] == ".rdata")
DATA = next(s for s in SECS if s[0] == ".data")


def va_off(va):
    for name, sva, vsz, ra, rs in SECS:
        if sva <= va < sva + vsz:
            return ra + (va - sva)
    return None


def off_va(off):
    for name, sva, vsz, ra, rs in SECS:
        if ra <= off < ra + rs:
            return sva + (off - ra)
    return None


def read(va, n):
    o = va_off(va)
    return blob[o:o + n] if o is not None else b""


def u32(va):
    b = read(va, 4)
    return struct.unpack_from("<I", b, 0)[0] if len(b) == 4 else 0


def cstr(va, cap=200):
    o = va_off(va)
    if o is None:
        return None
    e = blob.find(b"\0", o, o + cap)
    return blob[o:e if e >= 0 else o + cap].decode("latin1", "replace")


def in_text(va):
    return TEXT[1] <= va < TEXT[1] + TEXT[2]


def find_all(pat, lo, hi):
    out, i = [], blob.find(pat, lo, hi)
    while i != -1:
        out.append(i)
        i = blob.find(pat, i + 1, hi)
    return out


def find_ref_dword(value, sec):
    lo, hi = sec[3], sec[3] + sec[4]
    return [off_va(o) for o in find_all(struct.pack("<I", value), lo, hi)]


def find_ref_wide(value):
    out = []
    for sec in (RDATA, DATA):
        out += find_ref_dword(value, sec)
    return out


def vtable_slot_count(vt):
    n = 0
    while True:
        d = u32(vt + 4 * n)
        if d == 0 or not in_text(d):
            return n
        n += 1


def locate_class(mangled_tail):
    """类名串→TD→COL→vtable（E-0031/E-0084 约定）。"""
    res = []
    for prefix in (b".?AV", b".?AU"):
        pat = prefix + mangled_tail
        for off in find_all(pat, DATA[3], DATA[3] + DATA[4]):
            nv = off_va(off)
            td = nv - 8
            cols = []
            for ref in find_ref_wide(td):
                col = ref - 12
                if u32(col) != 0:
                    continue
                obj_off = u32(col + 4)
                for vref in find_ref_wide(col):
                    vt = vref + 4
                    cols.append({"col": col, "offset": obj_off, "vt": vt,
                                 "slots": vtable_slot_count(vt)})
            res.append({"td": td, "cols": cols})
    return res


A("E-0211 面3 JASS 脚本域 RTTI 普查（probe_e0211_rtti.py v1，零桥）")
A("目标: Game.dll sha256 %s" % GAME_SHA)
A("约定: TD 名=.?A[VU]<名>；COL{0,off,cd,TD,CHD}；vt=COL 引用+4；槽计=vt 连续 .text 落段")
A("")

# ── §1 Jass2 家族 ──
A("§1 Jass2 家族 RTTI：")
for tail, note in [
    (b"CJassFunc@@\x00", "编译函数对象类"),
    (b"JassFrame@@\x00", "帧 struct"),
    (b"JassHandle@@\x00", "句柄 struct"),
    (b"JassString@@\x00", "串 struct"),
    (b"JassThreadLocal@@\x00", "TLS 会话类"),
    (b"JassArray@@\x00", "数组类"),
]:
    r = locate_class(tail)
    name = tail.rstrip(b"\x00").decode()
    if not r:
        A("   %-16s TD 无命中（名字在 .data 断言串域出现，非 RTTI TD 形态——记负证据）" % name)
        continue
    for h in r:
        if h["cols"]:
            for c in h["cols"]:
                A("   %-16s TD 0x%08x COL 0x%08x off=%d vt 0x%08x（%d 槽）%s"
                  % (name, h["td"], c["col"], c["offset"], c["vt"], c["slots"], note))
        else:
            A("   %-16s TD 0x%08x 无 COL/vtable（纯 struct/非多态）%s" % (name, h["td"], note))
r = locate_class(b"CJassFunc@@\x00")
ck(len(r) == 1 and r[0]["td"] == 0x6FB82FF0, "CJassFunc TD 定位唯一")
for tail in (b"?$TSHashTable@UJassHandle@@VHASHKEY_CONSTSTR@@@@\x00",
             b"?$TAllocatorHashTable@UJassHandle@@VHASHKEY_CONSTSTR@@$0IA@@@\x00",
             b"?$TSExplicitList@UJassHandle@@$0?CCCCCCCD@@@\x00"):
    r = locate_class(tail)
    nm = tail.rstrip(b"\x00").decode().lstrip("?$")
    if r:
        h = r[0]
        if h["cols"]:
            c = h["cols"][0]
            A("   %-52s TD 0x%08x COL 0x%08x vt 0x%08x（%d 槽）"
              % (nm[:52], h["td"], c["col"], c["vt"], c["slots"]))
        else:
            A("   %-52s TD 0x%08x 无 COL" % (nm[:52], h["td"]))
    else:
        A("   %-52s TD 无命中" % nm[:52])

# ── §2 注册表族 ──
A("")
A("§2 脚本域注册表 struct 族：")
for tail in (b"Agent2HandleReg@@\x00", b"Func2AgentReg@@\x00", b"Filter2AgentReg@@\x00"):
    r = locate_class(tail)
    nm = tail.rstrip(b"\x00").decode()
    if r:
        A("   %-18s TD 0x%08x（%d 处；%s）"
          % (nm, r[0]["td"], len(r), "COL %d" % len(r[0]["cols"]) if r[0]["cols"] else "无 COL"))
    else:
        A("   %-18s TD 无命中" % nm)

# ── §3 CAgent 基准复核 ──
A("")
r = locate_class(b"CAgent@@\x00")
ok = len(r) == 1 and r[0]["td"] == 0x6FB79E9C
main = [c for c in r[0]["cols"] if c["offset"] == 0] if ok else []
ck(ok and len(main) == 1 and main[0]["vt"] == 0x6F950BD0 and main[0]["slots"] == 24,
   "CAgent TD 0x6fb79e9c COL 0x6fa6afd4 vt 0x6f950bd0 24 槽（E-0178 基准复核）")
A("§3 CAgent 基准：TD 0x%08x COL 0x%08x vt 0x%08x（%d 槽）——E-0178 同值复核"
  % (r[0]["td"], main[0]["col"], main[0]["vt"], main[0]["slots"]) if ok else "§3 CAgent 复核失败")

# ── §4 CAgentPtr 全谱 + 触发器族 ──
A("")
A("§4 CAgentPtr<T> 模板全谱（TD 名扫描）：")
import re as _re
pat = _re.compile(rb"\.\?AV\?\$CAgentPtr@V([A-Za-z0-9_]+)@@")
seen = {}
for m in pat.finditer(blob):
    o = m.start()
    for name, sva, vsz, ra, rs in SECS:
        if ra <= o < ra + rs:
            seen.setdefault(m.group(1).decode(), image_base + sva + (o - ra))
            break
A("   %d 个实例：%s" % (len(seen), ", ".join(sorted(seen))))
ck(len(seen) == 18, "CAgentPtr 模板实例恰 18")
ck("CTriggerExecution" in seen, "CAgentPtr<CTriggerExecution> 在谱（触发器执行句柄族）")

A("")
A("§5 CTrigger/CTriggerExecution/TriggerActionNode TD：")
for tail in (b"CTrigger@@\x00", b"CTriggerExecution@@\x00",
             b"TriggerActionNode@@\x00", b"CTriggerCondition@@\x00",
             b"CTriggerAction@@\x00", b"CTriggerWar3@@\x00", b"CFilterFunc@@\x00"):
    r = locate_class(tail)
    nm = tail.rstrip(b"\x00").decode()
    if r:
        for h in r:
            if h["cols"]:
                for c in h["cols"]:
                    A("   %-22s TD 0x%08x COL 0x%08x off=%d vt 0x%08x（%d 槽）"
                      % (nm, h["td"], c["col"], c["offset"], c["vt"], c["slots"]))
            else:
                A("   %-22s TD 0x%08x 无 COL" % (nm, h["td"]))
    else:
        A("   %-22s TD 无命中" % nm)
r = locate_class(b"TriggerActionNode@@\x00")
ck(bool(r), "TriggerActionNode TD 存在（VM 动作节点 0xcB，Ordinal_401 分配串）")

# RTTI 全名普查：Trigger/Jass/Condition/Filter 相关
A("")
A("§6 名普查（TD/断言域含 Trigger|Jass|Condition|Filter 的唯一类名）：")
pat2 = _re.compile(rb"\.\?A[VU]([A-Za-z0-9_@$?<>,]+)@@\x00")
names = {}
for m in pat2.finditer(blob):
    n = m.group(1).decode("latin1")
    if _re.search(r"Trigger|Jass|Condition|Filter", n) and "<" not in n:
        o = m.start()
        for name, sva, vsz, ra, rs in SECS:
            if ra <= o < ra + rs:
                names[n] = image_base + (sva - image_base) + (o - ra) - 8
                break
for n in sorted(names):
    A("   0x%08x %s" % (names[n], n))
ck("CTriggerExecution" in " ".join(names), "CTriggerExecution 名在普查域")

A("")
A("── 断言 %d/%d ──" % (CK["p"], CK["p"] + CK["f"]))
out = "\n".join(L) + "\n"
with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    f.write(out)
print(out)
print("PASS %d/%d" % (CK["p"], CK["p"] + CK["f"]))
returncode = 0 if CK["f"] == 0 else 1
sys.exit(returncode)
