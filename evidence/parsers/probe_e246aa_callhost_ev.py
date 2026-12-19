#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246aa_callhost_ev.py v1 — E-0246 增补批 aa：R490 沿留②主面闭合＝caller 三站宿主 own-body（MENU-CALLHOST-EV·menu 台账 R491·2026-12-19）
#   主面＝FUN_6f389210／FUN_6f389230／FUN_6f3ae120（0x6f3ae960 的 E8 caller 三站宿主＝批 z 事实④ containment）own-body 体级取证：
#     ① FUN_6f389210 [0x6f389210,0x6f38922f) 0x1F/14＝二域容器赋值算子（E8/E9/全节 dword 三通道零＝死码候选）
#     ② FUN_6f389230 [0x6f389230,0x6f389257) 0x27/18＝三域结构赋值算子（＋尾域 +0xc 拷贝·三通道零＝死码候选）
#     ③ FUN_6f3ae120 [0x6f3ae120,0x6f3ae14b) 0x2B/18＝CLogDialog vt[57]『文本拷出』虚方法（vt-only·方向与 slot58 相反）
#   余面＝④ slot57/58 派发站普查（call [reg+0xe4] 恰 21 站／call [reg+0xe8] 恰 33 站）＋包装对 0x6f359b60/0x6f359b90 own-body
#        ＋对象链归属（CGameUI vt[28] 0x6f352800 惰建 CChatMode→[+0x23c]；CChatMode ctor 0x6f37f7c0 按名取帧 'LogDialog'→[+0x10]）
#        ＋caller 两站（CGameWar3 存档写 vt[4] 0x6f1caa20／推入体 FUN_6f1ca740）
#     ⑤ 模板孪生族普查（210 形 66 员／230 形 35 员／120 形唯一）
#     ⑥ 余力①（R490 沿留①）＝0x6f3a84e0 vt+4 元素释放靶＝RCString vt[1] 0x6f051080 标量删除析构 own-body
#   builder 机械产出（本地工作件 gen_probe_aa.py＋emit_probe_aa.py）：SEQ 元组／站址／sha256／普查期望值全机读注入零手抄。
#   用法: python -I probe_e246aa_callhost_ev.py --write   断言全 PASS 后写摘要 evidence/summaries/e246aa-callhost.txt
#         python -I probe_e246aa_callhost_ev.py --check   断言全 PASS 后与在档摘要逐字节对拍（默认）
#   零桥 capstone＋PE 直读，零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246aa-callhost.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"
assert MODE in ("--write", "--check"), "usage: --write | --check"

lines = []
def out(s=""):
    print(s)
    lines.append(s)
npass = 0
def ok(cond, label):
    global npass
    assert cond, "FAIL: " + label
    npass += 1
    lines.append("[PASS] " + label)

data = open(DLL, "rb").read()
ok(hashlib.sha256(data).hexdigest() == EXPECT_SHA, "S0 Game.dll sha256 基线 e04d1716…0c3a")

f = open(DLL, "rb")
def rd(o, n):
    f.seek(o); return f.read(n)
def u32a(o):
    return struct.unpack("<I", rd(o, 4))[0]
e_lfanew = u32a(0x3c)
nsec = struct.unpack("<H", rd(e_lfanew + 6, 2))[0]
opt_size = struct.unpack("<H", rd(e_lfanew + 20, 2))[0]
image_base = struct.unpack("<I", rd(e_lfanew + 24 + 28, 4))[0]
sec_off = e_lfanew + 24 + opt_size
secs = []
for i in range(nsec):
    b = sec_off + i * 40
    nm = rd(b, 8).rstrip(b"\x00").decode()
    vsz, va, rsz, ro = struct.unpack("<IIII", rd(b + 8, 16))
    secs.append((nm, va, vsz, ro, rsz))
T = next(s for s in secs if s[0] == ".text")
tbody = rd(T[3], T[4])
TEXT_VA0 = image_base + T[1]
def off(va):
    return va - image_base - T[1]
def va2off(va):
    rva = va - image_base
    for nm, sva, vsz, ro, rsz in secs:
        if sva <= rva < sva + max(vsz, rsz):
            if rva - sva < rsz:
                return ro + (rva - sva)
    return None
def rdva(va, n):
    return rd(va2off(va), n)
def u32va(va):
    return struct.unpack("<I", rdva(va, 4))[0]
def cstr(va, maxlen=64):
    return rdva(va, maxlen).split(b"\x00")[0]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

def walk_range(va_start, va_end):
    pos = off(va_start); insns = []
    while TEXT_VA0 + pos < va_end:
        ins = next(md.disasm(tbody[pos:pos + 16], TEXT_VA0 + pos))
        insns.append(ins)
        pos += ins.size
    return insns

def walk_to_ret(entry):
    """真尾走查：线性解码·体内条件跳目标须在体内（pending 集）·ret 族后随 CC 垫或 55 8b ec 序言即真尾"""
    pos = off(entry); insns = []; pending = set()
    while True:
        ins = next(md.disasm(tbody[pos:pos + 16], TEXT_VA0 + pos))
        insns.append(ins); pos += ins.size
        if ins.mnemonic.startswith("j") and ins.op_str.startswith("0x"):
            t = int(ins.op_str, 16)
            if t >= entry and ins.mnemonic != "jmp":
                pending.add(t)
        pending = {t for t in pending if t >= TEXT_VA0 + pos}
        if ins.mnemonic.startswith("ret") and not pending:
            if tbody[pos] == 0xCC or tbody[pos:pos + 3] == b"\x55\x8b\xec":
                return insns
        assert len(insns) <= 5000, "walk_to_ret LIMIT " + hex(entry)

def ext(entry):
    ins = walk_to_ret(entry)
    return ins, ins[-1].address + ins[-1].size

def seg_sha(insns):
    return hashlib.sha256(b"".join(i.bytes for i in insns)).hexdigest()

def pad(end):
    p = 0
    while rdva(end + p, 1) == b"\xcc":
        p += 1
    return p

def pre(entry):
    p = 0
    while rdva(entry - p - 1, 1) == b"\xcc":
        p += 1
    return (p, rdva(entry - p - 3, 3).hex())

def next3(end):
    return rdva(end + pad(end), 3).hex()

def col_td(vt):
    col = u32va(vt - 4)
    td = struct.unpack("<I", rdva(col + 12, 4))[0]
    return col, td, cstr(td + 8, 64).decode("latin-1")

def rel_census(target):
    e8, e9 = [], []
    n = len(tbody)
    j = 0
    while j < n - 4:
        c = tbody[j]
        if c == 0xE8 or c == 0xE9:
            if TEXT_VA0 + j + 5 + struct.unpack("<i", tbody[j + 1:j + 5])[0] == target:
                (e8 if c == 0xE8 else e9).append(TEXT_VA0 + j)
            j += 5
        else:
            j += 1
    return e8, e9

def dword_census_all(target):
    needle = struct.pack("<I", target)
    hits = []
    for nm, sva, vsz, ro, rsz in secs:
        body = rd(ro, rsz)
        p = 0
        while True:
            i2 = body.find(needle, p)
            if i2 < 0:
                break
            hits.append((nm, image_base + sva + i2))
            p = i2 + 1
    return hits

def norm_seq(entry, end):
    o = []
    for i in walk_range(entry, end):
        if i.mnemonic == "call" and i.op_str.startswith("0x"):
            o.append(("call", "T"))
        elif i.mnemonic.startswith("j") and i.op_str.startswith("0x"):
            o.append((i.mnemonic, "rel%+#x" % (int(i.op_str, 16) - i.address - i.size)))
        else:
            o.append((i.mnemonic, i.op_str))
    return o

def masked_search(pat, wild):
    res = []
    n = len(tbody); m = len(pat)
    anchor = 0
    while anchor in wild: anchor += 1
    ab = pat[anchor]; pos = 0
    while True:
        i2 = tbody.find(bytes([ab]), pos + anchor)
        if i2 < 0 or i2 + m - anchor > n: break
        start = i2 - anchor
        if start >= 0 and all(k in wild or tbody[start + k] == pat[k] for k in range(m)):
            res.append(TEXT_VA0 + start)
        pos = i2 + 1
    return res

def vt_call_sites(disp):
    sites = []
    n = len(tbody)
    d = struct.pack("<I", disp)
    j = 0
    while j < n - 7:
        if tbody[j] == 0xFF and (tbody[j + 1] >> 3) & 7 == 2:
            modrm = tbody[j + 1]
            mod = modrm >> 6
            rm = modrm & 7
            if mod == 2 and rm != 4 and tbody[j + 2:j + 6] == d:
                sites.append(TEXT_VA0 + j)
            elif mod == 2 and rm == 4 and (tbody[j + 2] & 7) == 4 and tbody[j + 3:j + 7] == d:
                sites.append(TEXT_VA0 + j)
            j += 2
        else:
            j += 1
    return sites

def seq_check(insns, expect, label):
    got = [(i.mnemonic, i.op_str) for i in insns]
    bad = [(k, g, e) for k, (g, e) in enumerate(zip(got, expect)) if g != e]
    ok(not bad and len(got) == len(expect), label + (" 差异:%r" % bad[:4] if bad else ""))

def parse_st(lit):
    return [(k, int(a, 16), m, o) for k, a, m, o in lit]

def st_fmt(stations):
    return "/".join("%s %s" % (k, hex(a)) for k, a, _, _ in stations)

def st_check(insns, stations, label):
    m = {i.address: i for i in insns}
    for key, a, mn, ops in stations:
        i = m.get(a)
        assert i is not None and i.mnemonic == mn and i.op_str == ops, "station %s @%s expected %r %r got %r" % (key, hex(a), mn, ops, i)
    ok(True, label + " 站 {%s}" % st_fmt(stations))

def kernel(insns, a, b):
    idx = [i.address for i in insns]
    s, t = idx.index(a), idx.index(b)
    return [(i.mnemonic, i.op_str) for i in insns[s:t + 1]]

def body_report(tag, entry, ins, end, exp):
    """extent re-pin block shared by the own-body sections; exp = builder-injected expectations"""
    sha = seg_sha(ins)
    ok(len(ins) == exp["n"] and end == exp["end"] and rdva(entry, 3).hex() == exp["pro"],
       "%s extent [%s,%s) 0x%X/%d 条·序言 %s·前置垫 %dcc（前体尾 %s）·真尾 %s·后垫 %dcc·次体首字节 %s" % (
           tag, hex(entry), hex(end), end - entry, len(ins), exp["pro"], pre(entry)[0], pre(entry)[1],
           (ins[-1].mnemonic + " " + ins[-1].op_str).strip(), pad(end), next3(end)))
    ok(pre(entry) == exp["pre"] and pad(end) == exp["pad"] and next3(end) == exp["nxt"] and (ins[-1].mnemonic + " " + ins[-1].op_str).strip() == exp["ret"],
       "%s 真界复钉＝前置垫/后垫/次体首字节/尾 ret 与 builder 机读期望恒等（prologue 回扫＋线性包含＋真尾核验）" % tag)
    return sha

# ============ S1 FUN_6f389210 ============
out("")
out("== S1 FUN_6f389210 own-body＝二域容器赋值算子（0x6f3ae960 caller 站 0x6f389223 宿主·R490 批 z 事实④） ==")
EXP210 = {'n': 14, 'end': 0x6f38922f, 'pre': (1, 'c20400'), 'pad': 1, 'nxt': '558bec', 'ret': 'ret 4', 'pro': '558bec'}
b210, e210 = ext(0x6f389210)
sha210 = body_report("S1", 0x6f389210, b210, e210, EXP210)

# extent=0x1f insns=14 sha=0a1bf058cdf3f46e5ae0d951a57f053b23b6ad7b7b4fcb5b6b03ea714a54a397
SEQ_6f389210 = [
    ('push', 'ebp'),
    ('mov', 'ebp, esp'),
    ('mov', 'eax, dword ptr [ebp + 8]'),
    ('push', 'esi'),
    ('mov', 'esi, ecx'),
    ('cmp', 'esi, eax'),
    ('je', '0x6f389228'),
    ('push', 'dword ptr [eax + 8]'),
    ('push', 'dword ptr [eax + 4]'),
    ('call', '0x6f3ae960'),
    ('mov', 'eax, esi'),
    ('pop', 'esi'),
    ('pop', 'ebp'),
    ('ret', '4'),
]

seq_check(b210, SEQ_6f389210, "S1 SEQ 14 条全元组对拍（sha %s)" % sha210)
ok(sha210 == '0a1bf058cdf3f46e5ae0d951a57f053b23b6ad7b7b4fcb5b6b03ea714a54a397', "S1 字节 sha256 整流锚恒等")
ST210 = parse_st([['guard_cmp', '0x6f389219', 'cmp', 'esi, eax'], ['guard_je', '0x6f38921b', 'je', '0x6f389228'], ['push_src', '0x6f38921d', 'push', 'dword ptr [eax + 8]'], ['push_n', '0x6f389220', 'push', 'dword ptr [eax + 4]'], ['call960', '0x6f389223', 'call', '0x6f3ae960'], ['ret_this', '0x6f389228', 'mov', 'eax, esi']])
st_check(b210, ST210, "S1")
addr210 = [i.address for i in b210]
ok(addr210.index([a for k, a, _, _ in ST210 if k == "call960"][0]) == 9, "S1 call 0x6f3ae960 站 idx=9（批 z『站 idx 9』复钉）")
e8, e9 = rel_census(0x6f389210); dw = dword_census_all(0x6f389210)
ok([hex(x) for x in e8] == [] and [hex(x) for x in e9] == [] and [(n, hex(v)) for n, v in dw] == [],
   "S1 进入通道三通道全零 E8=0／E9=0／全节 dword=0＝死码候选（未被引用的模板实例化·运行期判别归他机）")
ok(e210 - 0x6f389210 == 0x1F and not any(int(i.op_str, 16) < 0x6f389210 or int(i.op_str, 16) >= e210 for i in b210 if i.mnemonic.startswith("j")),
   "S1 体内跳目标全在体内（je 一枚）·无短跳/E9 尾形")
out("S1 定谳＝thiscall（ecx=this={+4 计数,+8 基址} 二域容器·arg1=源容器·ret 4）＝self-guard cmp esi,eax→je 跳过→push [eax+8]（源基址）／push [eax+4]（源计数）"
    "→call 0x6f3ae960（批 z own-body＝RCString 数组重建赋值体 join）→mov eax,esi 返 this＝**二域容器赋值算子（operator= 形）**；"
    "三通道零＝未被引用的模板实例化（死码候选·S5 模板 210 形族成员）。")

# ============ S2 FUN_6f389230 ============
out("")
out("== S2 FUN_6f389230 own-body＝三域结构赋值算子（0x6f3ae960 caller 站 0x6f389244 宿主） ==")
EXP230 = {'n': 18, 'end': 0x6f389257, 'pre': (1, 'c20400'), 'pad': 9, 'nxt': '558bec', 'ret': 'ret 4', 'pro': '558bec'}
b230, e230 = ext(0x6f389230)
sha230 = body_report("S2", 0x6f389230, b230, e230, EXP230)

# extent=0x27 insns=18 sha=e24ebd9e18eb11e1403c8ffa29e9acd723c6faf653da08295cab4dc65a781e2a
SEQ_6f389230 = [
    ('push', 'ebp'),
    ('mov', 'ebp, esp'),
    ('push', 'esi'),
    ('push', 'edi'),
    ('mov', 'edi, dword ptr [ebp + 8]'),
    ('mov', 'esi, ecx'),
    ('cmp', 'esi, edi'),
    ('je', '0x6f389249'),
    ('push', 'dword ptr [edi + 8]'),
    ('push', 'dword ptr [edi + 4]'),
    ('call', '0x6f3ae960'),
    ('mov', 'eax, dword ptr [edi + 0xc]'),
    ('mov', 'dword ptr [esi + 0xc], eax'),
    ('mov', 'eax, esi'),
    ('pop', 'edi'),
    ('pop', 'esi'),
    ('pop', 'ebp'),
    ('ret', '4'),
]

seq_check(b230, SEQ_6f389230, "S2 SEQ 18 条全元组对拍（sha %s)" % sha230)
ok(sha230 == 'e24ebd9e18eb11e1403c8ffa29e9acd723c6faf653da08295cab4dc65a781e2a', "S2 字节 sha256 整流锚恒等")
ST230 = parse_st([['arg', '0x6f389235', 'mov', 'edi, dword ptr [ebp + 8]'], ['this', '0x6f389238', 'mov', 'esi, ecx'], ['guard_cmp', '0x6f38923a', 'cmp', 'esi, edi'], ['guard_je', '0x6f38923c', 'je', '0x6f389249'], ['push_src', '0x6f38923e', 'push', 'dword ptr [edi + 8]'], ['push_n', '0x6f389241', 'push', 'dword ptr [edi + 4]'], ['call960', '0x6f389244', 'call', '0x6f3ae960'], ['tail_load', '0x6f389249', 'mov', 'eax, dword ptr [edi + 0xc]'], ['tail_store', '0x6f38924c', 'mov', 'dword ptr [esi + 0xc], eax'], ['ret_this', '0x6f38924f', 'mov', 'eax, esi']])
st_check(b230, ST230, "S2")
addr230 = [i.address for i in b230]
ok(addr230.index([a for k, a, _, _ in ST230 if k == "call960"][0]) == 10, "S2 call 0x6f3ae960 站 idx=10（批 z『站 idx 10』复钉）")
e8, e9 = rel_census(0x6f389230); dw = dword_census_all(0x6f389230)
ok([hex(x) for x in e8] == [] and [hex(x) for x in e9] == [] and [(n, hex(v)) for n, v in dw] == [],
   "S2 进入通道三通道全零 E8=0／E9=0／全节 dword=0＝死码候选（未被引用的模板实例化·运行期判别归他机）")
out("S2 定谳＝S1 同核＋尾域：self-guard cmp esi,edi→je→push [edi+8]／push [edi+4]→call 0x6f3ae960→mov eax,[edi+0xc]／mov [esi+0xc],eax"
    "（**尾域 +0xc 拷贝站**）→mov eax,esi 返 this＝**三域结构 {+4 计数,+8 基址,+0xc 尾域} 赋值算子**（S5 模板 230 形族成员）。")

# ============ S3 FUN_6f3ae120 = CLogDialog vt[57] ============
out("")
out("== S3 FUN_6f3ae120 own-body＝CLogDialog vt[57]『文本拷出』虚方法（0x6f3ae960 caller 站 0x6f3ae13a 宿主） ==")
EXP120 = {'n': 18, 'end': 0x6f3ae14b, 'pre': (7, 'c20400'), 'pad': 5, 'nxt': '558bec', 'ret': 'ret 4', 'pro': '558bec'}
b120, e120 = ext(0x6f3ae120)
sha120 = body_report("S3", 0x6f3ae120, b120, e120, EXP120)

# extent=0x2b insns=18 sha=11587c57e7b14873c1e549d87f7a575825d414e4b034f29cf708542653decca7
SEQ_6f3ae120 = [
    ('push', 'ebp'),
    ('mov', 'ebp, esp'),
    ('push', 'esi'),
    ('push', 'edi'),
    ('mov', 'edi, dword ptr [ebp + 8]'),
    ('lea', 'esi, [ecx + 0x170]'),
    ('cmp', 'edi, esi'),
    ('je', '0x6f3ae13f'),
    ('push', 'dword ptr [esi + 8]'),
    ('mov', 'ecx, edi'),
    ('push', 'dword ptr [esi + 4]'),
    ('call', '0x6f3ae960'),
    ('mov', 'eax, dword ptr [esi + 0xc]'),
    ('mov', 'dword ptr [edi + 0xc], eax'),
    ('pop', 'edi'),
    ('pop', 'esi'),
    ('pop', 'ebp'),
    ('ret', '4'),
]

seq_check(b120, SEQ_6f3ae120, "S3 SEQ 18 条全元组对拍（sha %s)" % sha120)
ok(sha120 == '11587c57e7b14873c1e549d87f7a575825d414e4b034f29cf708542653decca7', "S3 字节 sha256 整流锚恒等")
ST120 = parse_st([['arg', '0x6f3ae125', 'mov', 'edi, dword ptr [ebp + 8]'], ['lea_this', '0x6f3ae128', 'lea', 'esi, [ecx + 0x170]'], ['guard_cmp', '0x6f3ae12e', 'cmp', 'edi, esi'], ['guard_je', '0x6f3ae130', 'je', '0x6f3ae13f'], ['push_src', '0x6f3ae132', 'push', 'dword ptr [esi + 8]'], ['ecx_dst', '0x6f3ae135', 'mov', 'ecx, edi'], ['push_n', '0x6f3ae137', 'push', 'dword ptr [esi + 4]'], ['call960', '0x6f3ae13a', 'call', '0x6f3ae960'], ['tail_load', '0x6f3ae13f', 'mov', 'eax, dword ptr [esi + 0xc]'], ['tail_store', '0x6f3ae142', 'mov', 'dword ptr [edi + 0xc], eax']])
st_check(b120, ST120, "S3")
addr120 = [i.address for i in b120]
ok(addr120.index([a for k, a, _, _ in ST120 if k == "call960"][0]) == 11, "S3 call 0x6f3ae960 站 idx=11（批 z『站 idx 11』复钉）")
lea120 = [i for i in b120 if i.mnemonic == "lea"][0]
ok((hex(lea120.address), lea120.bytes.hex()) == ('0x6f3ae128', '8db170010000'), "S3 lea esi,[ecx+0x170] 机读字节钉 0x6f3ae128/8db170010000（[this+0x170] 自身行数组容器·批 s/z 同域）")
VT = 0x6f98fa34
band = [(s, hex(u32va(VT + 4 * s))) for s in (55, 56, 57, 58)]
ok(band == [(55, '0x6f396c20'), (56, '0x6f0a2040'), (57, '0x6f3ae120'), (58, '0x6f39d750')] and u32va(VT + 57 * 4) == 0x6f3ae120, "S3 CLogDialog 主虚表 0x6f98fa34 槽带 vt[55]=0x6f396c20/vt[56]=0x6f0a2040/vt[57]=0x6f3ae120/vt[58]=0x6f39d750（E-0209 摘要槽值 join·vt[57]=本证体）")
col, td, nm_ = col_td(VT)
ok((hex(col), hex(td), nm_) == ('0x6fa883fc', '0x6fb8e5c8', '.?AVCLogDialog@@'), "S3 COL→TD 名走查＝vt-4→COL %s→TD %s→%r（lesson 142 机器读）" % (hex(col), hex(td), nm_))
e8, e9 = rel_census(0x6f3ae120); dw = dword_census_all(0x6f3ae120)
ok([hex(x) for x in e8] == [] and [hex(x) for x in e9] == [] and [(n, hex(v)) for n, v in dw] == [('.rdata', '0x6f98fb18')] and dw == [(".rdata", VT + 57 * 4)],
   "S3 进入通道＝E8 0／E9 0／全节 dword 恰 1（.rdata 0x6f98fb18＝0x6f98fa34+57×4）＝vt-only 虚槽成员（活口＝虚调用）")
out("S3 定谳＝thiscall（ecx=this=CLogDialog·arg1=出参结构·ret 4）＝lea esi,[ecx+0x170]（自身行数组容器）→self-guard cmp edi,esi→je 跳过"
    "→push [esi+8]／mov ecx,edi（**ecx=arg1=目标**）／push [esi+4]→call 0x6f3ae960（重建赋值核 join）→mov eax,[esi+0xc]／mov [edi+0xc],eax"
    "→尾 eax=自身容器尾域值＝**源=this->m170·目标=arg1＝与 slot58 方向相反＝CLogDialog『文本拷出』虚方法（返回尾域值）**。")

# ============ S4 slot57/slot58 kernel mirror ============
out("")
out("== S4 slot58（批 v GAMMA）体内联核 vs S2/S3 语句形＝方向镜像机器对拍 ==")
g58, eg58 = ext(0x6f39d750)
ok(len(g58) == 35 and eg58 == 0x6f39d7a8 and seg_sha(g58) == 'f5bdc72250b444cabcaa1459ed46e21fe04a2a867994e3b95b9a4127e4f27221', "S4 slot58 体 extent 0x58/35 条·体 sha f5bdc72250b444cabcaa1459ed46e21fe04a2a867994e3b95b9a4127e4f27221 复钉（批 v GAMMA／批 z 既档恒等）")
ST58 = parse_st([['guard_cmp', '0x6f39d761', 'cmp', 'ebx, esi'], ['guard_je', '0x6f39d763', 'je', '0x6f39d772'], ['push_src', '0x6f39d765', 'push', 'dword ptr [esi + 8]'], ['ecx_dst', '0x6f39d768', 'mov', 'ecx, ebx'], ['push_n', '0x6f39d76a', 'push', 'dword ptr [esi + 4]'], ['call960', '0x6f39d76d', 'call', '0x6f3ae960'], ['tail_load', '0x6f39d772', 'mov', 'eax, dword ptr [esi + 0xc]'], ['tail_store', '0x6f39d775', 'mov', 'dword ptr [ebx + 0xc], eax'], ['call_3c0', '0x6f39d796', 'call', '0x6f38d3c0']])
st_check(g58, ST58, "S4 slot58")
D58 = dict((k, a) for k, a, _, _ in ST58); D120 = dict((k, a) for k, a, _, _ in ST120); D230 = dict((k, a) for k, a, _, _ in ST230)
K58 = kernel(g58, D58["guard_cmp"], D58["tail_store"]); K120 = kernel(b120, D120["guard_cmp"], D120["tail_store"]); K230 = kernel(b230, D230["guard_cmp"], D230["tail_store"])
ok(K58 == [('cmp', 'ebx, esi'), ('je', '0x6f39d772'), ('push', 'dword ptr [esi + 8]'), ('mov', 'ecx, ebx'), ('push', 'dword ptr [esi + 4]'), ('call', '0x6f3ae960'), ('mov', 'eax, dword ptr [esi + 0xc]'), ('mov', 'dword ptr [ebx + 0xc], eax')] and K120 == [('cmp', 'edi, esi'), ('je', '0x6f3ae13f'), ('push', 'dword ptr [esi + 8]'), ('mov', 'ecx, edi'), ('push', 'dword ptr [esi + 4]'), ('call', '0x6f3ae960'), ('mov', 'eax, dword ptr [esi + 0xc]'), ('mov', 'dword ptr [edi + 0xc], eax')] and K230 == [('cmp', 'esi, edi'), ('je', '0x6f389249'), ('push', 'dword ptr [edi + 8]'), ('push', 'dword ptr [edi + 4]'), ('call', '0x6f3ae960'), ('mov', 'eax, dword ptr [edi + 0xc]'), ('mov', 'dword ptr [esi + 0xc], eax')], "S4 三核全元组机读恒等（slot58 8 条／S3 8 条／S2 7 条）")
dst58 = [x for x in K58 if x[0] == "mov" and x[1].startswith("ecx, ")][0][1].split(", ")[1]
dst120 = [x for x in K120 if x[0] == "mov" and x[1].startswith("ecx, ")][0][1].split(", ")[1]
src58 = [x for x in K58 if x[0] == "push" and x[1].endswith("+ 8]")][0][1]
src120 = [x for x in K120 if x[0] == "push" and x[1].endswith("+ 8]")][0][1]
ok(src58 == src120 == "dword ptr [esi + 8]" and dst58 == "ebx" and dst120 == "edi" and D58["call960"] == 0x6f39d76d and D120["call960"] == 0x6f3ae13a,
   "S4 方向定谳＝两核源容器同为 esi〔push [esi+8]／push [esi+4]〕·目标 ecx＝**slot58:ebx（=&this->m170·批 z lea ebx,[edi+0x170]）vs slot57:edi（=arg1 出参）**"
   "＝slot58『装入』vs slot57『拷出』＝镜像对；S2 核＝slot58 体内联形的未内联版本（dst=esi this·src=edi arg1）")
e8, e9 = rel_census(0x6f38d3c0)
ok([hex(x) for x in e8] == ['0x6f34cfef', '0x6f357789', '0x6f357803', '0x6f39d796'] and e9 == [] and D58["call_3c0"] in e8, "S4 0x6f38d3c0（批 s S2『限时文本提交体』join）E8 恰 4 站 0x6f34cfef/0x6f357789/0x6f357803/0x6f39d796（含 slot58 体内站＝this=CLogDialog 自用站）")

# ============ S5 template twin census ============
out("")
out("== S5 模板孪生族普查（掩码搜 .text·jcc 位移归一·lesson R520） ==")
r210 = rdva(0x6f389210, 0x1F); r230 = rdva(0x6f389230, 0x27); r120 = rdva(0x6f3ae120, 0x2B)
m210 = masked_search(r210, list(range(0x13, 0x17))); m230 = masked_search(r230, list(range(0x14, 0x18)))
m120 = masked_search(r120, list(range(0x1a, 0x1e)) + list(range(0x0a, 0x0e)))
T210 = [(x, int(next(md.disasm(rdva(x + 0x13, 16), x + 0x13)).op_str, 16)) for x in m210]
T230 = [(x, int(next(md.disasm(rdva(x + 0x14, 16), x + 0x14)).op_str, 16)) for x in m230]
n210 = norm_seq(0x6f389210, 0x6f38922f); n230 = norm_seq(0x6f389230, 0x6f389257)
ok(len(T210) == 66 and all(norm_seq(x, x + 0x1F) == n210 and rdva(x + 0x1F, 1) == b"\xcc" for x, _ in T210)
   and len(set(c for _, c in T210)) == 66, "S5 210 形（rel32 掩码）全 .text 恰 66 员＝FUN_6f389210 指令级归一恒等·员员尾随 CC 垫·核 callee 66 个全异")
ok([(hex(a), hex(c)) for a, c in T210] == [('0x6f0706d0', '0x6f0758c0'), ('0x6f0706f0', '0x6f075990'), ('0x6f070710', '0x6f075a20'), ('0x6f130b10', '0x6f136000'), ('0x6f130b30', '0x6f1360c0'), ('0x6f130b50', '0x6f136140'), ('0x6f130b70', '0x6f1361c0'), ('0x6f130b90', '0x6f136250'), ('0x6f130c10', '0x6f1362e0'), ('0x6f130c30', '0x6f1363a0'), ('0x6f13b4f0', '0x6f13d350'), ('0x6f181620', '0x6f1844b0'), ('0x6f181640', '0x6f184540'), ('0x6f19ab40', '0x6f19bef0'), ('0x6f19ab60', '0x6f19bff0'), ('0x6f19ab80', '0x6f19c060'), ('0x6f206580', '0x6f2297f0'), ('0x6f2065a0', '0x6f229860'), ('0x6f2313c0', '0x6f233630'), ('0x6f27f6e0', '0x6f286bd0'), ('0x6f27f700', '0x6f286c40'), ('0x6f27f720', '0x6f286cb0'), ('0x6f28a060', '0x6f29bf20'), ('0x6f2ac560', '0x6f2e47e0'), ('0x6f2ac580', '0x6f2e4860'), ('0x6f2ac5a0', '0x6f2e48e0'), ('0x6f2ac5c0', '0x6f2e4960'), ('0x6f2ac5e0', '0x6f2e4ad0'), ('0x6f304740', '0x6f3124c0'), ('0x6f304760', '0x6f312550'), ('0x6f3891f0', '0x6f3ae8f0'), ('0x6f389210', '0x6f3ae960'), ('0x6f6c34e0', '0x6f6e32d0'), ('0x6f6c3500', '0x6f6e3320'), ('0x6f6c3520', '0x6f6e33a0'), ('0x6f6c3540', '0x6f6e3480'), ('0x6f6c3560', '0x6f6e3510'), ('0x6f6eae80', '0x6f6fc4e0'), ('0x6f710960', '0x6f73a960'), ('0x6f710980', '0x6f73aa60'), ('0x6f7109a0', '0x6f73ac30'), ('0x6f7109c0', '0x6f73ac80'), ('0x6f745040', '0x6f746c60'), ('0x6f747f70', '0x6f749540'), ('0x6f747f90', '0x6f749640'), ('0x6f74c330', '0x6f75bee0'), ('0x6f74c350', '0x6f75bf50'), ('0x6f761360', '0x6f76b950'), ('0x6f761380', '0x6f76ba20'), ('0x6f7613a0', '0x6f76baa0'), ('0x6f784200', '0x6f788710'), ('0x6f784220', '0x6f788780'), ('0x6f784240', '0x6f788810'), ('0x6f7a8690', '0x6f7ba700'), ('0x6f7a86b0', '0x6f7ba770'), ('0x6f7a86d0', '0x6f7ba7e0'), ('0x6f7a86f0', '0x6f7ba860'), ('0x6f7a8710', '0x6f7ba8d0'), ('0x6f7a8730', '0x6f7ba940'), ('0x6f7a8750', '0x6f7ba9a0'), ('0x6f7a8770', '0x6f7baa10'), ('0x6f7a8790', '0x6f7bab10'), ('0x6f7a87b0', '0x6f7bab70'), ('0x6f84ea00', '0x6f851e30'), ('0x6f84ea20', '0x6f851e90'), ('0x6f8767d0', '0x6f877d30')], "S5 210 形族全表 66 对（成员→数组赋值核）机读恒等")
ok(len(T230) == 35 and all(norm_seq(x, x + 0x27) == n230 for x, _ in T230) and len(set(c for _, c in T230)) == 35
   and set(c for _, c in T230) <= set(c for _, c in T210), "S5 230 形（rel32 掩码）全 .text 恰 35 员＝FUN_6f389230 指令级归一恒等·核 callee 35 个全异且⊂210 形核集")
ok([(hex(a), hex(c)) for a, c in T230] == [('0x6f070730', '0x6f0758c0'), ('0x6f070760', '0x6f075990'), ('0x6f070790', '0x6f075a20'), ('0x6f130bb0', '0x6f136000'), ('0x6f130be0', '0x6f1360c0'), ('0x6f19ac00', '0x6f19bef0'), ('0x6f19ac30', '0x6f19bff0'), ('0x6f19ac60', '0x6f19c060'), ('0x6f27f740', '0x6f286cb0'), ('0x6f2ac600', '0x6f2e47e0'), ('0x6f2ac630', '0x6f2e4860'), ('0x6f2ac660', '0x6f2e48e0'), ('0x6f2ac690', '0x6f2e4960'), ('0x6f2ac6c0', '0x6f2e4ad0'), ('0x6f304780', '0x6f3124c0'), ('0x6f389230', '0x6f3ae960'), ('0x6f6c3580', '0x6f6e32d0'), ('0x6f6c35b0', '0x6f6e3320'), ('0x6f6c35e0', '0x6f6e33a0'), ('0x6f6c3610', '0x6f6e3480'), ('0x6f6c3640', '0x6f6e3510'), ('0x6f6eaea0', '0x6f6fc4e0'), ('0x6f7109e0', '0x6f73a960'), ('0x6f710a10', '0x6f73aa60'), ('0x6f710a70', '0x6f73ac30'), ('0x6f710aa0', '0x6f73ac80'), ('0x6f745060', '0x6f746c60'), ('0x6f74c390', '0x6f75bee0'), ('0x6f74c3c0', '0x6f75bf50'), ('0x6f761410', '0x6f76b950'), ('0x6f761440', '0x6f76ba20'), ('0x6f761470', '0x6f76baa0'), ('0x6f7a87d0', '0x6f7ba700'), ('0x6f7a8800', '0x6f7ba7e0'), ('0x6f8767f0', '0x6f877d30')], "S5 230 形族全表 35 对机读恒等")
ok(m120 == [0x6f3ae120], "S5 120 形（rel32＋lea disp32 双掩码）全 .text 唯一＝FUN_6f3ae120 无同形兄弟（CLogDialog 专属实现）")
out("S5 210 形族（66 员）：" + ", ".join("%s→%s" % (hex(a), hex(c)) for a, c in T210))
out("S5 230 形族（35 员）：" + ", ".join("%s→%s" % (hex(a), hex(c)) for a, c in T230))
out("S5 判读（机器事实＝两形同形异核 66/35 员·『模板实例化族』为判读）＝编译器生成的『容器／结构赋值算子』族（每元素类型一核）：FUN_6f389210∈210 形（核 0x6f3ae960）·"
    "孪生邻体 0x6f3891f0 同形异核→0x6f3ae8f0（e0176『向量拷贝』既档 join）·FUN_6f389230∈230 形（同核 0x6f3ae960）＝RCString 元素类型各一例；"
    "两体三通道零＝未被引用的实例化。")

# ============ S6 dispatch-site census + wrapper pair ============
out("")
out("== S6 slot57/58 派发站普查＋包装对 own-body（CGameUI 侧 slot57/58 调用入口） ==")
E4 = vt_call_sites(0xE4); E8S = vt_call_sites(0xE8)
ok([hex(x) for x in E4] == ['0x6f0a3b28', '0x6f0a43da', '0x6f0a4ca1', '0x6f0abf85', '0x6f0ef05b', '0x6f0ef430', '0x6f29f52c', '0x6f2e9a16', '0x6f2e9a3a', '0x6f2e9a83', '0x6f359bb4', '0x6f3a4647', '0x6f3ee3f2', '0x6f3ff449', '0x6f4bf890', '0x6f4bfa10', '0x6f56adec', '0x6f56b1bc', '0x6f5cdd28', '0x6f5d72ad', '0x6f756ef9'], "S6 call [reg+0xe4] 全 .text 恰 21 站")
ok([hex(x) for x in E8S] == ['0x6f092f57', '0x6f0a3fc8', '0x6f0a61dc', '0x6f0abfc5', '0x6f28f99c', '0x6f2b10b9', '0x6f2b792b', '0x6f2bc53f', '0x6f2bca36', '0x6f2bd4c8', '0x6f2bd7e7', '0x6f2bd8f8', '0x6f2be5cb', '0x6f2c2dfe', '0x6f2c3008', '0x6f2c30e2', '0x6f2ce0c1', '0x6f2cebb1', '0x6f2d3920', '0x6f2e9977', '0x6f2eddb3', '0x6f359b84', '0x6f380d15', '0x6f390132', '0x6f390262', '0x6f3935cc', '0x6f3ac061', '0x6f409ee8', '0x6f470f11', '0x6f5db392', '0x6f756fed', '0x6f758bd3', '0x6f75dbd1'], "S6 call [reg+0xe8] 全 .text 恰 33 站")
out("S6 +0xe4 站表（21）：" + "/".join(hex(x) for x in E4))
out("S6 +0xe8 站表（33）：" + "/".join(hex(x) for x in E8S))
out("S6 注＝+0xe4/+0xe8＝call [reg+disp32]（FF /2·mod=10）槽号 57/58 的 disp32 虚调形全表；槽号 disp32 跨类共用（站宿主对象类型须逐站判别）；"
    "CLogDialog 归属站由包装对（S6）与对象链（S7）机器钉定，其余站宿主归属＝按需域窗（沿留）。")
EXPW = {'W60': {'n': 18, 'end': 0x6f359b8c, 'pre': (14, '005ec3'), 'pad': 4, 'nxt': '568bf1', 'ret': 'ret', 'pro': '568bf1'}, 'W90': {'n': 18, 'end': 0x6f359bbc, 'pre': (4, '005ec3'), 'pad': 4, 'nxt': 'ff8188', 'ret': 'ret', 'pro': '568bf1'}}
b60, e60 = ext(0x6f359b60); b90, e90 = ext(0x6f359b90)
sha60 = body_report("S6 W60", 0x6f359b60, b60, e60, EXPW["W60"])
sha90 = body_report("S6 W90", 0x6f359b90, b90, e90, EXPW["W90"])

# extent=0x2c insns=18 sha=0261f75a3ef78e98f99a48f9492cc7979328d798d42c38df6d067229cebadde1
SEQ_6f359b60 = [
    ('push', 'esi'),
    ('mov', 'esi, ecx'),
    ('xor', 'edx, edx'),
    ('xor', 'ecx, ecx'),
    ('call', '0x6f34f3a0'),
    ('test', 'eax, eax'),
    ('je', '0x6f359b8a'),
    ('mov', 'ecx, dword ptr [eax + 0x23c]'),
    ('test', 'ecx, ecx'),
    ('je', '0x6f359b8a'),
    ('mov', 'ecx, dword ptr [ecx + 0x10]'),
    ('test', 'ecx, ecx'),
    ('je', '0x6f359b8a'),
    ('mov', 'eax, dword ptr [ecx]'),
    ('push', 'esi'),
    ('call', 'dword ptr [eax + 0xe8]'),
    ('pop', 'esi'),
    ('ret', ''),
]

# extent=0x2c insns=18 sha=8eb3c3d5613b411e6483e136950f2073e3c59cea7b0fce5ea8e1716bd7ab8df9
SEQ_6f359b90 = [
    ('push', 'esi'),
    ('mov', 'esi, ecx'),
    ('xor', 'edx, edx'),
    ('xor', 'ecx, ecx'),
    ('call', '0x6f34f3a0'),
    ('test', 'eax, eax'),
    ('je', '0x6f359bba'),
    ('mov', 'ecx, dword ptr [eax + 0x23c]'),
    ('test', 'ecx, ecx'),
    ('je', '0x6f359bba'),
    ('mov', 'ecx, dword ptr [ecx + 0x10]'),
    ('test', 'ecx, ecx'),
    ('je', '0x6f359bba'),
    ('mov', 'eax, dword ptr [ecx]'),
    ('push', 'esi'),
    ('call', 'dword ptr [eax + 0xe4]'),
    ('pop', 'esi'),
    ('ret', ''),
]

seq_check(b60, SEQ_6f359b60, "S6 W60 SEQ 18 条全元组对拍（sha %s)" % sha60)
seq_check(b90, SEQ_6f359b90, "S6 W90 SEQ 18 条全元组对拍（sha %s)" % sha90)
ok(sha60 == '0261f75a3ef78e98f99a48f9492cc7979328d798d42c38df6d067229cebadde1' and sha90 == '8eb3c3d5613b411e6483e136950f2073e3c59cea7b0fce5ea8e1716bd7ab8df9', "S6 包装对字节 sha256 整流锚恒等")
STW60 = parse_st([['this', '0x6f359b61', 'mov', 'esi, ecx'], ['getter', '0x6f359b67', 'call', '0x6f34f3a0'], ['p_load', '0x6f359b70', 'mov', 'ecx, dword ptr [eax + 0x23c]'], ['q_load', '0x6f359b7a', 'mov', 'ecx, dword ptr [ecx + 0x10]'], ['vt_load', '0x6f359b81', 'mov', 'eax, dword ptr [ecx]'], ['push_arg', '0x6f359b83', 'push', 'esi'], ['vcall', '0x6f359b84', 'call', 'dword ptr [eax + 0xe8]']]); STW90 = parse_st([['this', '0x6f359b91', 'mov', 'esi, ecx'], ['getter', '0x6f359b97', 'call', '0x6f34f3a0'], ['p_load', '0x6f359ba0', 'mov', 'ecx, dword ptr [eax + 0x23c]'], ['q_load', '0x6f359baa', 'mov', 'ecx, dword ptr [ecx + 0x10]'], ['vt_load', '0x6f359bb1', 'mov', 'eax, dword ptr [ecx]'], ['push_arg', '0x6f359bb3', 'push', 'esi'], ['vcall', '0x6f359bb4', 'call', 'dword ptr [eax + 0xe4]']])
st_check(b60, STW60, "S6 W60")
st_check(b90, STW90, "S6 W90")
a60 = rdva(0x6f359b60, 0x2C); a90 = rdva(0x6f359b90, 0x2C)
diff = [hex(k) for k in range(0x2C) if a60[k] != a90[k]]
D60 = dict((k, a) for k, a, _, _ in STW60); D90 = dict((k, a) for k, a, _, _ in STW90)
g60 = next(md.disasm(rdva(D60["getter"], 16), D60["getter"])); g90 = next(md.disasm(rdva(D90["getter"], 16), D90["getter"]))
ok(diff == ['0x8', '0x26'] and g60.op_str == g90.op_str == "0x6f34f3a0" and D60["vcall"] in E8S and D90["vcall"] in E4,
   "S6 包装对孪生＝字节差恰 0x8/0x26〔0x8＝call rel32 站址位移伪差（同靶 0x6f34f3a0＝CGameUI 单例 getter·批 r own-body join）·0x26＝真差 call [eax+0xe8] vs [eax+0xe4]〕"
   "·两 vcall 站∈派发站普查表")
c60, c60e9 = rel_census(0x6f359b60); c90, c90e9 = rel_census(0x6f359b90)
ok([hex(x) for x in c60] == ['0x6f1ca7e2'] and [hex(x) for x in c90] == ['0x6f1cab8f'] and c60e9 == c90e9 == []
   and dword_census_all(0x6f359b60) == [] and dword_census_all(0x6f359b90) == [],
   "S6 包装对进入通道＝E8 恰 1 各 {0x6f1ca7e2／0x6f1cab8f}·E9 0·全节 dword 0（纯直调面）")
ins_r = walk_range(0x6f1ca740, 0x6f1ca810)
st_check(ins_r, parse_st([['this', '0x6f1ca743', 'mov', 'edi, ecx'], ['lea', '0x6f1ca7da', 'lea', 'esi, [edi + 0x3f0]'], ['movecx', '0x6f1ca7e0', 'mov', 'ecx, esi'], ['callw', '0x6f1ca7e2', 'call', '0x6f359b60'], ['rel_vcall', '0x6f1ca7f9', 'call', 'dword ptr [eax + 4]'], ['vt_load', '0x6f1ca7f7', 'mov', 'eax, dword ptr [ecx]'], ['push0', '0x6f1ca7f5', 'push', '0']]), "S6 W60 caller 站∈FUN_6f1ca740")
ok(pre(0x6f1ca740) == (0, 'c20800') and rdva(0x6f1ca740, 5).hex() == '5356578bf9',
   "S6 FUN_6f1ca740 入口＝无缝序言 53 56 57 8b f9（前体 FUN_6f1ca710 尾 ret 8 0x6f1ca73d·零 CC 垫＝『跨 seamless 界线性覆盖假宿主』形·lesson 141）")
ins_x = walk_range(0x6f284cd2, 0x6f284ce7)
st_check(ins_x, parse_st([['slot', '0x6f284cd2', 'mov', 'edi, dword ptr [0x6fbe4238]'], ['movecx', '0x6f284ce0', 'mov', 'ecx, edi'], ['callr', '0x6f284ce2', 'call', '0x6f1ca740']]), "S6 FUN_6f1ca740 唯一 caller（0x6f28 域）")
e8r, e9r = rel_census(0x6f1ca740)
ok([hex(x) for x in e8r] == ["0x6f284ce2"] and e9r == [], "S6 FUN_6f1ca740 E8 恰 1 站 0x6f284ce2·E9 0")
ins_s = walk_range(0x6f1caa20, 0x6f1cabb0)
st_check(ins_s, parse_st([['lea', '0x6f1cab89', 'lea', 'ecx, [ebx + 0x3f0]'], ['callw', '0x6f1cab8f', 'call', '0x6f359b90'], ['leadx', '0x6f1cab94', 'lea', 'edx, [ebx + 0x3f0]'], ['movecx', '0x6f1cab9a', 'mov', 'ecx, esi'], ['ser', '0x6f1cab9c', 'call', '0x6f1b9270']]), "S6 W90 caller 站∈FUN_6f1caa20")
W3 = ('0x6f965d58', '0x6fa7511c', '0x6fb82ba8')
ok(u32va(0x6f965d58 + 16) == 0x6f1caa20 and u32va(0x6f965d58 + 20) == 0x6f1c58b0 and (hex(col_td(0x6f965d58)[0]), hex(col_td(0x6f965d58)[1]), col_td(0x6f965d58)[2]) == (W3[1], W3[2], ".?AVCGameWar3@@"),
   "S6 FUN_6f1caa20＝CGameWar3 主表 0x6f965d58 vt[4]（vt[5]=0x6f1c58b0 存/载对·e0223/e0287 既档 join）·COL→TD 名走查 .?AVCGameWar3@@")
ins_ser = walk_range(0x6f1b9270, 0x6f1b92be)
st_check(ins_ser, parse_st([['count', '0x6f1b927d', 'mov', 'edi, dword ptr [eax + 4]'], ['w_count', '0x6f1b9281', 'call', '0x6f04e1d0'], ['base', '0x6f1b9293', 'mov', 'ecx, dword ptr [eax + 8]'], ['getstr', '0x6f1b9298', 'call', '0x6f0516f0'], ['w_str', '0x6f1b92aa', 'call', '0x6f04ea50'], ['stride', '0x6f1b92af', 'add', 'ebx, 0xc']]), "S6 序列化体 0x6f1b9270")
ok(ins_ser[-1].mnemonic.startswith("ret"), "S6 0x6f1b9270 尾 ret（写 count＋逐行取 char* 写串·stride 0xc·空串缺省 0x6f950d90）")
out("S6 定谳＝**包装对＝CGameUI 侧 LogDialog slot57/58 调用入口**：")
out("  W60 0x6f359b60(arg1)＝esi=arg1→call 0x6f34f3a0(0,0)（CGameUI 单例 getter·批 r own-body join）→[eax+0x23c]→[ecx+0x10]→非空门→push esi→call [vt+0xe8]（slot58『装入』）")
out("  W90 0x6f359b90(arg1)＝同链→push esi→call [vt+0xe4]（slot57『拷出』）")
out("  caller ① FUN_6f1ca740（this=[0x6fbe4238] 槽对象〔e0165 称 CGameState／e0193 称世界单例·称谓张力见 S9〕·唯一 caller 站 0x6f284ce2 宿主 0x6f28 域）："
    "lea esi,[edi+0x3f0]→mov ecx,esi→call W60＝**把 this->m3f0 行数组推入 LogDialog（slot58）**→逐元素 call [vt+4](0) 释放"
    "（RCString 标量删除析构·S8 join）→e0340 既档：释放数组基＋[+0x3f0/3f4/3f8] 清零（『世界重置清理体』）")
out("  caller ② FUN_6f1caa20＝CGameWar3 存档写 vt[4]：lea ecx,[ebx+0x3f0]→call W90＝**slot57 把 LogDialog 当前行数组拷入 this->m3f0**"
    "→紧邻 lea edx,[ebx+0x3f0]／mov ecx,esi(流)→call 0x6f1b9270（写 count＋逐行串）＝**对局消息行随存档落盘**"
    "（e0287『存/载对 FUN_6f1caa20/FUN_6f1c58b0』字符串数组三元组 join）")

# ============ S7 object chain attribution ============
out("")
out("== S7 对象链归属＝[CGameUI+0x23c]→[+0x10] 定谳为 CLogDialog ==")
CU = ('0x6f98c3ec', '0x6fa8672c', '0x6fb8d614')
ok(u32va(int(CU[0], 16) + 12) == 0x6f3519c0 and u32va(int(CU[0], 16) + 112) == 0x6f352800 and dword_census_all(0x6f352800) == [(".rdata", int(CU[0], 16) + 112)]
   and (hex(col_td(int(CU[0], 16))[0]), hex(col_td(int(CU[0], 16))[1]), col_td(int(CU[0], 16))[2]) == (CU[1], CU[2], ".?AVCGameUI@@"),
   "S7 CGameUI 主表 0x6f98c3ec（vt[3]=0x6f3519c0＝R486 join·vt[28]=0x6f352800·COL→TD 名走查 .?AVCGameUI@@）")
ins_m = walk_range(0x6f352800, 0x6f352a3f)
STM = parse_st([['this', '0x6f352827', 'mov', 'esi, ecx'], ['gate', '0x6f3529b4', 'cmp', 'dword ptr [esi + 0x23c], 0'], ['size', '0x6f3529c9', 'push', '0x14'], ['alloc', '0x6f3529cb', 'call', '0x6f120628'], ['ctor_call', '0x6f3529e4', 'call', '0x6f37f7c0'], ['store', '0x6f352a10', 'mov', 'dword ptr [esi + 0x23c], edi']])
st_check(ins_m, STM, "S7 CGameUI vt[28]")
ok(pre(0x6f352800) == (3, 'c20400') and (hex(ins_m[-1].address), ins_m[-1].mnemonic, pad(0x6f352a3f)) == ('0x6f352a3e', 'ret', 1),
   "S7 CGameUI vt[28] own 段 [0x6f352800,0x6f352a3f)＝前置垫 3（前体尾 ret 4）·尾 ret 0x6f352a3e·后垫 1（惰建带：[+0x23c]==0 门→alloc 0x14→ctor→存回）")
ins_g = walk_range(0x6f34f3a0, 0x6f34f426)
st_check(ins_g, parse_st([['slot_load', '0x6f34f3c8', 'mov', 'eax, dword ptr [0x6fbe6350]'], ['slot_store', '0x6f34f410', 'mov', 'dword ptr [0x6fbe6350], ecx']]), "S7 getter 0x6f34f3a0")
ge8, _ = rel_census(0x6f34f3a0)
ok(D60["getter"] in ge8 and D90["getter"] in ge8, "S7 包装对 getter 站∈0x6f34f3a0 E8 census（单例槽 [0x6fbe6350]＝CGameUI·批 r own-body join）")
ins_c = walk_range(0x6f37f7c0, 0x6f37f8c8)
STC = parse_st([['this', '0x6f37f7e5', 'mov', 'esi, ecx'], ['vt_write', '0x6f37f7f6', 'mov', 'dword ptr [esi], 0x6f98fb4c'], ['mode_query', '0x6f37f80a', 'call', '0x6f30e910'], ['test', '0x6f37f81a', 'test', 'eax, eax'], ['branch', '0x6f37f81c', 'je', '0x6f37f875'], ['chat_name', '0x6f37f81e', 'mov', 'ecx, 0x6f98b52c'], ['chat_find', '0x6f37f823', 'call', '0x6f0909c0'], ['chat_store', '0x6f37f828', 'mov', 'dword ptr [esi + 0xc], eax'], ['log_name', '0x6f37f875', 'mov', 'ecx, 0x6f98b538'], ['log_find', '0x6f37f87a', 'call', '0x6f0909c0'], ['log_store', '0x6f37f87f', 'mov', 'dword ptr [esi + 0x10], eax'], ['backptr', '0x6f37f8b7', 'mov', 'dword ptr [eax + 0x168], esi']])
st_check(ins_c, STC, "S7 CChatMode ctor")
DC = dict((k, a) for k, a, _, _ in STC)
ok(pre(0x6f37f7c0) == (5, 'c20c00'), "S7 CChatMode ctor 入口前置垫 5（前体尾 ret 0xc）")
CM = ('0x6f98fb4c', '0x6fa87be0', '0x6fb8e300')
ok(u32va(int(CM[0], 16) - 4) == int(CM[1], 16) and (hex(col_td(int(CM[0], 16))[0]), hex(col_td(int(CM[0], 16))[1]), col_td(int(CM[0], 16))[2]) == (CM[1], CM[2], ".?AVCChatMode@@"),
   "S7 CChatMode 虚表 0x6f98fb4c·COL→TD 名走查 .?AVCChatMode@@（ctor 体内 mov [esi],vt 写站 join·e0083 既档身份）")
ok(cstr(0x6f98b52c) == b"ChatDialog" and cstr(0x6f98b538) == b"LogDialog" and [hex(x) for x in struct.unpack("<IIIIII", rdva(0x6fb69738, 24))] == ['0x6f98b52c', '0x6f348720', '0x0', '0x6f98b538', '0x6f3488a0', '0x0'],
   "S7 注册表项机读＝[0x6fb69738] {ChatDialog,0x6f348720,0}／[0x6fb69744] {LogDialog,0x6f3488a0,0}（E-0209『名→工厂注册表 39 项』join）")
e8c, e9c = rel_census(0x6f37f7c0)
ok([hex(x) for x in e8c] == [hex([a for k, a, _, _ in STM if k == "ctor_call"][0])] and e9c == [],
   "S7 CChatMode ctor E8 恰 1 站＝CGameUI vt[28] 体内 ctor_call 站·E9 0")
ok(int(next(md.disasm(rdva(DC["branch"], 16), DC["branch"])).op_str, 16) == DC["log_name"],
   "S7 ctor 分支定谳＝call 0x6f30e910（e0209『单人/多人模式判定』join）→test eax,eax→je→'LogDialog' 支（eax==0）／落入 'ChatDialog' 支（eax!=0）"
   "＝**LogDialog 仅单人支绑入 [+0x10]·多人支绑 'ChatDialog' 入 [+0xc]**")
pat = b"\x8b\x86\x3c\x02\x00\x00"
j = tbody.find(pat, off(0x6f357760), off(0x6f357760) + 0x30)
ins1 = walk_range(TEXT_VA0 + j, TEXT_VA0 + j + 0x30)
st_check(ins1, parse_st([['p_load', '0x6f35776f', 'mov', 'eax, dword ptr [esi + 0x23c]'], ['q_load', '0x6f357779', 'mov', 'ecx, dword ptr [eax + 0x10]'], ['call_3c0', '0x6f357789', 'call', '0x6f38d3c0']]), "S7 同链 this 用站①")
ins2 = walk_range(0x6f3577b0, 0x6f35780c)
st_check(ins2, parse_st([['this', '0x6f3577b7', 'mov', 'esi, ecx'], ['p_load', '0x6f3577ec', 'mov', 'ecx, dword ptr [esi + 0x23c]'], ['q_load', '0x6f3577f7', 'mov', 'ecx, dword ptr [ecx + 0x10]'], ['call_3c0', '0x6f357803', 'call', '0x6f38d3c0']]), "S7 同链 this 用站②∈FUN_6f3577b0")
e8c0, _ = rel_census(0x6f38d3c0)
CH1 = parse_st([['p_load', '0x6f35776f', 'mov', 'eax, dword ptr [esi + 0x23c]'], ['q_load', '0x6f357779', 'mov', 'ecx, dword ptr [eax + 0x10]'], ['call_3c0', '0x6f357789', 'call', '0x6f38d3c0']]); CH2 = parse_st([['this', '0x6f3577b7', 'mov', 'esi, ecx'], ['p_load', '0x6f3577ec', 'mov', 'ecx, dword ptr [esi + 0x23c]'], ['q_load', '0x6f3577f7', 'mov', 'ecx, dword ptr [ecx + 0x10]'], ['call_3c0', '0x6f357803', 'call', '0x6f38d3c0']])
ok([a for k, a, _, _ in CH1 if k == "call_3c0"][0] in e8c0 and [a for k, a, _, _ in CH2 if k == "call_3c0"][0] in e8c0,
   "S7 同链 this 用站两枚∈0x6f38d3c0 E8 4 站（批 s 既档 0x6f357789/0x6f357803）＝CLogDialog 非虚成员体以同链对象为 this＝静态类型互证")
out("S7 定谳＝对象链机器闭合：CGameUI vt[28]（0x6f352800）惰建带 cmp [esi+0x23c],0→alloc 0x14→**call 0x6f37f7c0（CChatMode ctor）**"
    "→mov [esi+0x23c],edi＝[CGameUI+0x23c] 持 CChatMode；CChatMode ctor：mov ecx,'LogDialog'→call 0x6f0909c0（按名建帧·E-0059/E-0209 join）"
    "→mov [esi+0x10],eax→mov [eax+0x168],esi（回写 CChatMode 指针）＝**CChatMode+0x10＝名 'LogDialog' 的帧＝CLogDialog**"
    "（注册表名→工厂 0x6f3488a0→ctor 0x6f3820d0→vt 0x6f98fa34 .?AVCLogDialog@@·E-0209 join）；"
    "故包装对 [getter()→+0x23c→+0x10]→call [vt+0xe4]/[vt+0xe8]＝**CLogDialog slot57／slot58 的静态类型调用方**。")

# ============ S8 余力① RCString slot1 ============
out("")
out("== S8 余力①（R490 沿留①）＝0x6f3a84e0 vt+4 元素释放靶＝RCString vt[1] 0x6f051080 own-body ==")
RC = ('0x6f952f7c', '0x6f031fb0', '0x6f051080', '0x6fa6cd20', '0x6fb7b514')
ok((hex(u32va(int(RC[0], 16))), hex(u32va(int(RC[0], 16) + 4)), hex(col_td(int(RC[0], 16))[0]), hex(col_td(int(RC[0], 16))[1]), col_td(int(RC[0], 16))[2]) == (RC[1], RC[2], RC[3], RC[4], ".?AVRCString@@"),
   "S8 RCString 虚表 0x6f952f7c（vt[0]=0x6f031fb0·vt[1]=0x6f051080·COL→TD 名走查 .?AVRCString@@）")
ins_h = walk_range(0x6f3a84e0, 0x6f3a8536)
STH = parse_st([['vcall4', '0x6f3a84fa', 'call', 'dword ptr [eax + 4]'], ['tag_push', '0x6f3a851e', 'push', '0x6fb7b51c']])
st_check(ins_h, STH, "S8 0x6f3a84e0（批 z own-body）")
DH = dict((k, a) for k, a, _, _ in STH)
ok(next(md.disasm(rdva(DH["vcall4"], 16), DH["vcall4"])).op_str == "dword ptr [eax + 4]" and u32va(int(RC[0], 16) + 4) == 0x6f051080,
   "S8 vt+4 站 %s 的元素 vt＝RCString vt 0x6f952f7c（批 z 槰化站 0x6f3ae9be join）→[vt+4]=0x6f051080＝**元素释放靶定谳**" % hex(DH["vcall4"]))
ok(cstr(int(next(md.disasm(rdva(DH["tag_push"], 16), DH["tag_push"])).op_str, 16)) == b".?AVRCString@@",
   "S8 realloc 标签站 %s push 0x6fb7b51c＝串 '.?AVRCString@@'（e0340 既档串 join）＝数组元素类型 RCString 第二锚" % hex(DH["tag_push"]))
EXPRC = {'n': 18, 'end': 0x6f0510ab, 'pre': (0, 'c20400'), 'pad': 5, 'nxt': '558bec', 'ret': 'ret 4', 'pro': '558bec'}
brc, erc = ext(0x6f051080)
sharc = body_report("S8", 0x6f051080, brc, erc, EXPRC)

# extent=0x2b insns=18 sha=2736df9d2650ba7e17e17c3f5d193890536bb9e7594a505080aef40fd4e23049
SEQ_6f051080 = [
    ('push', 'ebp'),
    ('mov', 'ebp, esp'),
    ('push', 'esi'),
    ('mov', 'esi, ecx'),
    ('call', '0x6f050a40'),
    ('test', 'byte ptr [ebp + 8], 1'),
    ('je', '0x6f0510a4'),
    ('test', 'esi, esi'),
    ('je', '0x6f0510a4'),
    ('push', '0'),
    ('push', '-1'),
    ('push', '0x6f950b70'),
    ('push', 'esi'),
    ('call', '0x6f1205ce'),
    ('mov', 'eax, esi'),
    ('pop', 'esi'),
    ('pop', 'ebp'),
    ('ret', '4'),
]

seq_check(brc, SEQ_6f051080, "S8 SEQ 18 条全元组对拍（sha %s)" % sharc)
ok(sharc == '2736df9d2650ba7e17e17c3f5d193890536bb9e7594a505080aef40fd4e23049', "S8 字节 sha256 整流锚恒等")
STRC = parse_st([['this', '0x6f051084', 'mov', 'esi, ecx'], ['dtor_core', '0x6f051086', 'call', '0x6f050a40'], ['flag_test', '0x6f05108b', 'test', 'byte ptr [ebp + 8], 1'], ['tag_push', '0x6f051099', 'push', '0x6f950b70'], ['free_call', '0x6f05109f', 'call', '0x6f1205ce']])
st_check(brc, STRC, "S8")
e8, e9 = rel_census(0x6f051080); dw = dword_census_all(0x6f051080)
ok([hex(x) for x in e8] == [] and [hex(x) for x in e9] == [] and [(n, hex(v)) for n, v in dw] == [('.rdata', '0x6f952f80')],
   "S8 进入通道＝E8 0／E9 0／全节 dword 恰 1（.rdata 0x6f952f80＝RCString vt[1]）＝vt-only 虚槽成员")
ok(cstr(0x6f950b70) == b"delete", "S8 释放标签 0x6f950b70＝串 'delete'（e0165 等既档）")
out("S8 定谳＝**0x6f051080＝RCString 标量删除析构（scalar deleting destructor）own-body 新钉**：call 0x6f050a40（RCString 析构核·e0061/e0211 等既档 join）"
    "→test byte [ebp+8],1（删除旗·0x6f3a84e0／FUN_6f1ca740 元素环均 push 0＝不删 this）→旗非零且 this 非空→Storm!free thunk 0x6f1205ce"
    "（e0053 事实⑧ join）push {this,'delete' 标签,-1,0}→返 this·ret 4＝**R490 沿留①（vt+4 元素析构虚调类域）闭合**。")

# ============ S9 汇总 ============
out("")
out("== S9 批 aa 汇总＝勘正注记与沿留移交 ==")
out("勘正注记（历史节原文不回改·本节正引）：①批 z 事实④ containment extent 三体钉值本批复钉零漂移（0x1F/14·0x27/18·0x2B/18）；"
    "②批 r④『失效通知』→批 s 已精化为『限时文本提交体』＝本批以对象链定谳其 this（[CGameUI+0x23c]→[+0x10]）＝CLogDialog（同链三用站 join）；"
    "③e0165 称 [0x6fbe4238]『CGameState』／e0193『世界单例』与 e0287 定 FUN_6f1caa20 this＝CGameWar3 类域＝称谓张力注记（FUN_6f1ca740 this 同槽·m3f0 三元组同域·归档不裁）。")
out("沿留移交（R492 起·按需域窗）：①slot57/58 派发站普查余站宿主归属（+0xe4 余 20 站／+0xe8 余 32 站·同槽异类族＝域窗按需）"
    "②载入路回推通道（CGameWar3 vt[5] 0x6f1c58b0 读入 m3f0 后经 FUN_6f1ca740 唯一 caller 站 0x6f284ce2 宿主 own-body＝存档/会话域窗）"
    "③文本结构尾域 +0xc 语义名（slot57 返回值·未定）④210/230 形模板族 66/35 核 own-body 族（按需·只在被消费时再取证）"
    "⑤承原样＝R490③（＝R487① 30+4 体 census 新见 callee 族·查库后按需）／R490④（＝R489①–⑤）／R490⑤（＝R486⑤⑥⑦）"
    "＝**R490 沿留②主面＋①余力就此闭合**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）"
    "或台账 R491 节「R490 沿留②主面＋①余力就此闭合」句核落库＝提交后收班。")

digest = hashlib.sha256("\n".join(lines).encode("utf-8")).hexdigest()
out("")
out("summary sha256: %s" % digest)
text = "\n".join(lines) + "\n"
if MODE == "--write":
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(text)
    print("SUMMARY WRITTEN: %s (%d bytes) npass=%d" % (SUMMARY, len(text.encode("utf-8")), npass))
else:
    cur = open(SUMMARY, "rb").read()
    if cur == text.encode("utf-8"):
        print("CHECK SAME (%d bytes) npass=%d digest=%s" % (len(cur), npass, digest))
    else:
        print("CHECK MISMATCH: on-disk %d bytes vs recomputed %d bytes" % (len(cur), len(text.encode("utf-8"))))
        sys.exit(2)
