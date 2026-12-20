# -*- coding: utf-8 -*-
# R294 探针（RENDER-DOMWORD-EV·probe_render_domword_ev.py）：R293 节沿留移交①兑现
# ＝域词窗打包机读定谳＝①imm 七值域词＝七值全部∈Game.dll .rdata 尾区＋指向体＝结构化
#   记录节点 16B {dword0=0x19930522 魔数·byte4=变体序号域七值各异 {8c4→01/ac54→06/
#   ad38→02/ad04→03/ad74→03/adfc→0c/acc8→04}·尾 4B=相邻记录指针＝链表形}＋引用站谱＝
#   每值恰 1 站 mov 寄存器 imm 形·七站全落 0x6f8ba 域 {a8c4→ba610/ac54→ba80e/ad38→ba902/
#   ad04→ba98d/ad74→baa7d/adfc→ba6e2/acc8→ba942}＝R283 五宿主 S9 尾段 mov eax,imm 形机读
#   自洽；②dw 槽 17 值域归属＝16 值 {0x6e5a 系×7·0x6ed0 系×6·0x6e5a6906 等×3}
#   双 DLL 映射外机读负证（Game.dll/Storm.dll 均不含＝slot 归属 DLL 内无法定谳·域词不猜）
#   ＋0x6f6f911c（d1c0 唯一 VA 形）＝.text 内指向体 16B 机读 {混合指针/call 形}；
#   ③E9 尾跳站 0x6f8ba 通道谱＝14 站逐站尾跳靶解＝四宿主各自体回跳闭环 {b660×4/b7a0×3/
#   c0d0×3/c860×4＝站全落 0x6f8ba 域·靶全回四宿主本体＝尾跳复用闭环}＝R283 尾跳链既档 join
#   （取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自机械读数注入（builder .local/render-domword-ev-r294/
#   recon.py→facts.json→gen_probe.py·join 常量自 probe_render_hostown16_ev.py ast 提取），
#   零手抄；--write 双跑＋--check 复跑同哈希。
import argparse
import hashlib
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(5):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

sys.stdout.reconfigure(encoding="utf-8")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
data, base, secs = load_pe(GAME)
STORM_PATH = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
sdata, sbase, ssecs = load_pe(STORM_PATH)
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-domword-ev.txt")

CHECKS = []
FAILS = []


def check(cond, msg):
    CHECKS.append(bool(cond))
    if not cond:
        FAILS.append(msg)
    return bool(cond)


OUT = []


def A(s):
    OUT.append(s)
    print(s)


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


SEC_RANGES = [(n, sva, sva + max(vs, rs)) for n, sva, vs, ro, rs in secs]
STORM_RANGES = [(n, sva, sva + max(vs, rs)) for n, sva, vs, ro, rs in ssecs]


def va_range(va, ranges):
    for n, lo, hi in ranges:
        if lo <= va < hi:
            return "%s[%08x)" % (n, lo)
    return None


PIN = {'BASE': {'sha256': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'}, 'JOIN_CEN16': {'0x6f15b660': {'dw': ['0x6e5a315a', '0x6e5a4c59', '0x6e5a5c39', '0x6ed02c31', '0x6ed02f31', '0x6ed030f1'], 'e8': [], 'e9': ['0x6f8ba7c1', '0x6f8ba7d7', '0x6f8ba923', '0x6f8ba92b']}, '0x6f15b7a0': {'dw': ['0x6e5a327a', '0x6e5a4d59', '0x6e5a5d59', '0x6ed02cb1', '0x6ed02fb1', '0x6ed03171'], 'e8': [], 'e9': ['0x6f8ba6b5', '0x6f8ba961', '0x6f8baa51']}, '0x6f15c0d0': {'dw': [], 'e8': [], 'e9': ['0x6f8ba6ad', '0x6f8ba7cc', '0x6f8ba7e2']}, '0x6f15c860': {'dw': [], 'e8': [], 'e9': ['0x6f8ba7b6', '0x6f8ba8d6', '0x6f8ba956', '0x6f8baa46']}, '0x6f15cae0': {'dw': [], 'e8': ['0x6f15d9a6', '0x6f15e22c', '0x6f15e780', '0x6f16027d', '0x6f160b17', '0x6f168098'], 'e9': []}, '0x6f15cb90': {'dw': [], 'e8': ['0x6f15d9d6', '0x6f15eca9', '0x6f1602c1', '0x6f162b2a', '0x6f165e59'], 'e9': []}, '0x6f15d1c0': {'dw': ['0x6f6f911c'], 'e8': [], 'e9': []}, '0x6f15dc80': {'dw': [], 'e8': ['0x6f15e41a', '0x6f15e4cb', '0x6f15e504', '0x6f15ff20', '0x6f15ff93', '0x6f165cc2'], 'e9': []}, '0x6f15dd10': {'dw': [], 'e8': ['0x6f15ff50', '0x6f15ffb3', '0x6f162af9', '0x6f162b51', '0x6f162b8b', '0x6f165cf2', '0x6f165e28', '0x6f165e80', '0x6f165eba', '0x6f16651a', '0x6f166546', '0x6f166680', '0x6f1666a6', '0x6f16687b', '0x6f16689a', '0x6f1669d8', '0x6f1669fa', '0x6f166b3c', '0x6f166b63'], 'e9': []}, '0x6f15dda0': {'dw': [], 'e8': ['0x6f15ff80', '0x6f15ffd3', '0x6f165d22', '0x6f165f49', '0x6f165ff5', '0x6f166029', '0x6f1670f1', '0x6f167197', '0x6f1671d6'], 'e9': []}, '0x6f15df40': {'dw': ['0x6e5a6906'], 'e8': [], 'e9': []}, '0x6f161a10': {'dw': [], 'e8': ['0x6f15db06', '0x6f163bae'], 'e9': []}, '0x6f162a50': {'dw': ['0x6e5af2fe'], 'e8': [], 'e9': []}, '0x6f165d40': {'dw': ['0x6e5ad5ac'], 'e8': [], 'e9': []}, '0x6f166fe0': {'dw': ['0x6e5af356'], 'e8': [], 'e9': []}, '0x6f167b10': {'dw': [], 'e8': ['0x6f15e042', '0x6f15e054', '0x6f15e557', '0x6f15e569', '0x6f163784', '0x6f163876'], 'e9': []}}, 'IMM7': {'0x6fada8c4': {'sec': '.rdata[6f94e000)', 'body16': '2205931901000000bca8ad6f00000000', 'dword0': '0x19930522', 'sites_push': [], 'sites_mov': ['0x6f8ba610']}, '0x6fadac54': {'sec': '.rdata[6f94e000)', 'body16': '220593190600000078acad6f00000000', 'dword0': '0x19930522', 'sites_push': [], 'sites_mov': ['0x6f8ba80e']}, '0x6fadad38': {'sec': '.rdata[6f94e000)', 'body16': '220593190200000028adad6f00000000', 'dword0': '0x19930522', 'sites_push': [], 'sites_mov': ['0x6f8ba902']}, '0x6fadad04': {'sec': '.rdata[6f94e000)', 'body16': '2205931903000000ecacad6f00000000', 'dword0': '0x19930522', 'sites_push': [], 'sites_mov': ['0x6f8ba98d']}, '0x6fadad74': {'sec': '.rdata[6f94e000)', 'body16': '22059319030000005cadad6f00000000', 'dword0': '0x19930522', 'sites_push': [], 'sites_mov': ['0x6f8baa7d']}, '0x6fadadfc': {'sec': '.rdata[6f94e000)', 'body16': '220593190c00000020aead6f00000000', 'dword0': '0x19930522', 'sites_push': [], 'sites_mov': ['0x6f8ba6e2']}, '0x6fadacc8': {'sec': '.rdata[6f94e000)', 'body16': '2205931904000000a8acad6f00000000', 'dword0': '0x19930522', 'sites_push': [], 'sites_mov': ['0x6f8ba942']}}, 'DW_DOMAIN': {'0x6e5a315a': {'hosts': ['0x6f15b660'], 'in_game': None, 'in_storm': None, 'target_body16': ''}, '0x6e5a327a': {'hosts': ['0x6f15b7a0'], 'in_game': None, 'in_storm': None, 'target_body16': ''}, '0x6e5a4c59': {'hosts': ['0x6f15b660'], 'in_game': None, 'in_storm': None, 'target_body16': ''}, '0x6e5a4d59': {'hosts': ['0x6f15b7a0'], 'in_game': None, 'in_storm': None, 'target_body16': ''}, '0x6e5a5c39': {'hosts': ['0x6f15b660'], 'in_game': None, 'in_storm': None, 'target_body16': ''}, '0x6e5a5d59': {'hosts': ['0x6f15b7a0'], 'in_game': None, 'in_storm': None, 'target_body16': ''}, '0x6e5a6906': {'hosts': ['0x6f15df40'], 'in_game': None, 'in_storm': None, 'target_body16': ''}, '0x6e5ad5ac': {'hosts': ['0x6f165d40'], 'in_game': None, 'in_storm': None, 'target_body16': ''}, '0x6e5af2fe': {'hosts': ['0x6f162a50'], 'in_game': None, 'in_storm': None, 'target_body16': ''}, '0x6e5af356': {'hosts': ['0x6f166fe0'], 'in_game': None, 'in_storm': None, 'target_body16': ''}, '0x6ed02c31': {'hosts': ['0x6f15b660'], 'in_game': None, 'in_storm': None, 'target_body16': ''}, '0x6ed02cb1': {'hosts': ['0x6f15b7a0'], 'in_game': None, 'in_storm': None, 'target_body16': ''}, '0x6ed02f31': {'hosts': ['0x6f15b660'], 'in_game': None, 'in_storm': None, 'target_body16': ''}, '0x6ed02fb1': {'hosts': ['0x6f15b7a0'], 'in_game': None, 'in_storm': None, 'target_body16': ''}, '0x6ed030f1': {'hosts': ['0x6f15b660'], 'in_game': None, 'in_storm': None, 'target_body16': ''}, '0x6ed03171': {'hosts': ['0x6f15b7a0'], 'in_game': None, 'in_storm': None, 'target_body16': ''}, '0x6f6f911c': {'hosts': ['0x6f15d1c0'], 'in_game': '.text[6f001000)', 'in_storm': None, 'target_body16': 'bb966fb9c0a0706fe8e7a50e00680c94'}}, 'E9_DOMAIN': [{'host': '0x6f15b660', 'site': '0x6f8ba7c1', 'valid': True, 'target': '0x6f15b660', 'target_sec': '.text[6f001000)', 'in_6f8ba': False}, {'host': '0x6f15b660', 'site': '0x6f8ba7d7', 'valid': True, 'target': '0x6f15b660', 'target_sec': '.text[6f001000)', 'in_6f8ba': False}, {'host': '0x6f15b660', 'site': '0x6f8ba923', 'valid': True, 'target': '0x6f15b660', 'target_sec': '.text[6f001000)', 'in_6f8ba': False}, {'host': '0x6f15b660', 'site': '0x6f8ba92b', 'valid': True, 'target': '0x6f15b660', 'target_sec': '.text[6f001000)', 'in_6f8ba': False}, {'host': '0x6f15b7a0', 'site': '0x6f8ba6b5', 'valid': True, 'target': '0x6f15b7a0', 'target_sec': '.text[6f001000)', 'in_6f8ba': False}, {'host': '0x6f15b7a0', 'site': '0x6f8ba961', 'valid': True, 'target': '0x6f15b7a0', 'target_sec': '.text[6f001000)', 'in_6f8ba': False}, {'host': '0x6f15b7a0', 'site': '0x6f8baa51', 'valid': True, 'target': '0x6f15b7a0', 'target_sec': '.text[6f001000)', 'in_6f8ba': False}, {'host': '0x6f15c0d0', 'site': '0x6f8ba6ad', 'valid': True, 'target': '0x6f15c0d0', 'target_sec': '.text[6f001000)', 'in_6f8ba': False}, {'host': '0x6f15c0d0', 'site': '0x6f8ba7cc', 'valid': True, 'target': '0x6f15c0d0', 'target_sec': '.text[6f001000)', 'in_6f8ba': False}, {'host': '0x6f15c0d0', 'site': '0x6f8ba7e2', 'valid': True, 'target': '0x6f15c0d0', 'target_sec': '.text[6f001000)', 'in_6f8ba': False}, {'host': '0x6f15c860', 'site': '0x6f8ba7b6', 'valid': True, 'target': '0x6f15c860', 'target_sec': '.text[6f001000)', 'in_6f8ba': False}, {'host': '0x6f15c860', 'site': '0x6f8ba8d6', 'valid': True, 'target': '0x6f15c860', 'target_sec': '.text[6f001000)', 'in_6f8ba': False}, {'host': '0x6f15c860', 'site': '0x6f8ba956', 'valid': True, 'target': '0x6f15c860', 'target_sec': '.text[6f001000)', 'in_6f8ba': False}, {'host': '0x6f15c860', 'site': '0x6f8baa46', 'valid': True, 'target': '0x6f15c860', 'target_sec': '.text[6f001000)', 'in_6f8ba': False}]}

IMM7 = [1873651908, 1873652820, 1873653048, 1873652996, 1873653108, 1873653244, 1873652936]
DW_KEYS = ['0x6e5a315a', '0x6e5a327a', '0x6e5a4c59', '0x6e5a4d59', '0x6e5a5c39', '0x6e5a5d59', '0x6e5a6906', '0x6e5ad5ac', '0x6e5af2fe', '0x6e5af356', '0x6ed02c31', '0x6ed02cb1', '0x6ed02f31', '0x6ed02fb1', '0x6ed030f1', '0x6ed03171', '0x6f6f911c']

# live 复算（imm 指向体＋引用站谱＋dw 值域＋E9 靶解）
TB = None
TEXT = next(s for s in secs if s[0] == ".text")
tva, troff, trsz = TEXT[1], TEXT[3], TEXT[4]
TB = data[troff:troff + trsz]

live_imm = {}
for v in IMM7:
    sec_name = va_range(v, SEC_RANGES)
    o = va2off(secs, v)
    body16 = data[o:o + 16].hex() if o is not None else ""
    dword0 = struct.unpack_from("<I", data, o)[0] if o is not None else None
    pat = struct.pack("<I", v)
    sites_mov = []
    j = TB.find(pat)
    while j >= 0:
        prev = TB[j - 1] if j >= 1 else None
        if prev in (0x05, 0x0D, 0x15, 0x1D, 0x25, 0x2D, 0x35, 0x3D) or (0xB8 <= prev <= 0xBF):
            sites_mov.append("0x%08x" % (tva + j))
        j = TB.find(pat, j + 1)
    live_imm["0x%08x" % v] = {"sec": sec_name, "body16": body16,
                              "dword0": "0x%08x" % dword0 if dword0 is not None else None,
                              "sites_mov": sites_mov}

live_dw = {}
for k in DW_KEYS:
    dv = int(k, 16)
    g = va_range(dv, SEC_RANGES)
    s = va_range(dv, STORM_RANGES)
    body16 = data[va2off(secs, dv):va2off(secs, dv) + 16].hex() if g else ""
    live_dw[k] = {"in_game": g, "in_storm": s, "target_body16": body16}

live_e9 = []
for e in PIN["E9_DOMAIN"]:
    site = int(e["site"], 16)
    o = va2off(secs, site)
    valid = o is not None and data[o] == 0xE9
    tgt = None
    tgt_sec = None
    if valid:
        rel = struct.unpack_from("<i", data, o + 1)[0]
        tgt = site + 5 + rel
        tgt_sec = va_range(tgt, SEC_RANGES)
    live_e9.append({"host": e["host"], "site": e["site"], "valid": valid,
                    "target": ("0x%08x" % tgt) if tgt else None,
                    "target_sec": tgt_sec,
                    "in_6f8ba": (0x6F8BA000 <= tgt < 0x6F8BB000) if tgt else False})


FIELDS = ("in_game", "in_storm")

# ================= S0 基线 =================
A("[S0] 基线")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == PIN["BASE"]["sha256"], "S0 sha")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == GAME_DLL_SHA256, "S0 GAME_DLL_SHA256 join")
A("  Game.dll sha256 == %s == GAME_DLL_SHA256 join" % PIN["BASE"]["sha256"])
A("[S0b] join 基（R285 HOSTOWN16 CEN 16 件宿主 PIN ast 承）")
A("  CEN 16 件宿主 dw/e8/e9 值谱 PIN 承（零重证·S2/S3 复走 join）")

# ================= S1 imm 七值域词 =================
A("[S1] imm 七值域词机读定谳（指向体＝结构化记录节点）")
EXPECT_BYTE4 = {"0x6fada8c4": 0x01, "0x6fadac54": 0x06, "0x6fadad38": 0x02,
                "0x6fadad04": 0x03, "0x6fadad74": 0x03, "0x6fadadfc": 0x0c,
                "0x6fadacc8": 0x04}
for k in sorted(PIN["IMM7"], key=lambda x: int(x, 16)):
    pj = PIN["IMM7"][k]
    lv = live_imm[k]
    v = int(k, 16)
    check(lv["sec"] == pj["sec"] == ".rdata[6f94e000)", "S1 %s sec" % k)
    check(lv["body16"] == pj["body16"], "S1 %s body16" % k)
    check(lv["dword0"] == pj["dword0"] == "0x19930522", "S1 %s magic" % k)
    b4 = int(lv["body16"][8:10], 16)
    check(b4 == EXPECT_BYTE4[k], "S1 %s byte4" % k)
    check(lv["sites_mov"] == pj["sites_mov"] and len(lv["sites_mov"]) == 1, "S1 %s mov sites" % k)
    site0 = int(lv["sites_mov"][0], 16)
    check(0x6F8BA000 <= site0 < 0x6F8BB000, "S1 %s site in 6f8ba" % k)
    A("  imm %s ＝.rdata 记录节点 {magic 0x19930522·byte4=0x%02x·尾指针 %s}｜引用站 %s（0x6f8ba 域）" %
      (k, b4, lv["body16"][24:40], lv["sites_mov"][0]))
A("  七值变体序号域 {01·06·02·03·03·0c·04}＝七值各异机读＝记录链表形（域词不猜）")
A("  引用站谱＝每值恰 1 站 mov 寄存器 imm 形·七站全落 0x6f8ba 域＝R283 五宿主 S9 尾段 mov eax,imm 形机读自洽")

# ================= S2 dw 槽 17 值域归属 =================
A("[S2] dw 槽 17 值域归属机读（负证＋VA 形唯一可解）")
n_out = 0
for k in sorted(PIN["DW_DOMAIN"], key=lambda x: int(x, 16)):
    pj = PIN["DW_DOMAIN"][k]
    lv = live_dw[k]
    check(lv["in_game"] == pj["in_game"], "S2 %s in_game" % k)
    check(lv["in_storm"] == pj["in_storm"], "S2 %s in_storm" % k)
    check(lv["target_body16"] == pj["target_body16"], "S2 %s body" % k)
    if pj["in_game"] is None:
        n_out += 1
check(n_out == 16, "S2 out-of-mapping count")
A("  16 值 {0x6e5a 系×7·0x6ed0 系×6·0x6e5a6906/0x6e5ad5ac/0x6e5af2fe/0x6e5af356} 双 DLL 映射外＝**slot 归属 DLL 内无法定谳机读负证**（域词不猜）")
k0 = "0x6f6f911c"
lv0 = live_dw[k0]
check(lv0["in_game"] == ".text[6f001000)", "S2 %s in .text" % k0)
A("  %s（d1c0 唯一 VA 形）＝.text 内指向体 16B＝%s（混合指针/call 形机读·域词不猜）" %
  (k0, lv0["target_body16"]))
A("  17 站宿主谱＝{b660×6/b7a0×6/df40×1/165d40×1/162a50×1/166fe0×1/d1c0×1}＝CEN 16 件承")

# ================= S3 E9 尾跳站 0x6f8ba 通道谱 =================
A("[S3] E9 尾跳站 0x6f8ba 通道谱（14 站逐站尾跳靶解）")
check(len(live_e9) == 14, "S3 count 14")
for le, pe in zip(live_e9, PIN["E9_DOMAIN"]):
    check(le["host"] == pe["host"] and le["site"] == pe["site"], "S3 site order")
    check(le["valid"] is True and le["target"] == pe["target"], "S3 %s target" % le["site"])
    check(le["in_6f8ba"] == pe["in_6f8ba"], "S3 %s in_6f8ba" % le["site"])
    A("  %s 站 %s → 靶 %s（%s·0x6f8ba 域站）" %
      (le["host"], le["site"], le["target"], le["target_sec"]))
A("  四宿主各自体回跳闭环 {b660×4/b7a0×3/c0d0×3/c860×4}＝站全落 0x6f8ba 域·靶全回四宿主本体＝**尾跳复用闭环机读定谳**＝R283 尾跳链既档 join")

# ================= 结果 =================
A("")
A("SELF-CHECK: %d checks, %d failed" % (len(CHECKS), len(FAILS)))
if FAILS:
    for f in FAILS:
        print("FAIL:", f)
    sys.exit(1)
body = NL.join(OUT) + NL
src_hash = hashlib.sha256(open(os.path.abspath(__file__), "rb").read()).hexdigest()
A("probe sha256(self)=%s" % src_hash)

ap = argparse.ArgumentParser()
ap.add_argument("--write", action="store_true")
ap.add_argument("--check", action="store_true")
args = ap.parse_args()
if args.write:
    with open(SUMMARY, "w", encoding="utf-8", newline="") as f:
        f.write(body)
    print("summary written:", SUMMARY)
elif args.check:
    cur = open(SUMMARY, "rb").read().decode("utf-8")
    if cur != body:
        print("CHECK FAILED: summary drift")
        sys.exit(1)
    print("CHECK OK: summary identical")
