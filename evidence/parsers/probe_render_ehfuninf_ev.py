# -*- coding: utf-8 -*-
# R295 探针（RENDER-EHFUNINF-EV·probe_render_ehfuninf_ev.py）：R294 节沿留移交①兑现
# ＝imm 七值记录节点域词深面＝域词定谳（承既档引用 audio-r69/e0281 FuncInfo 结构既档）
# ＝七值指向体＝**MSVC x86 EH FuncInfo {magic 0x19930522·maxState·pUnwindMap} 七份**
#   （R294「链表形」误读勘正＝尾 4B 实为 pUnwindMap unwind map 指针＝本刀机读定谳）
#   ①七份 FuncInfo 全字段机读 {magic 七值同 0x19930522·maxState {1/6/4/3/2/3/12}·
#   pUnwindMap {ba8bc/ac78/aca8/acec/ad28/ad5c/ae20}·nTryBlocks=0·pTryBlockMap=0·
#   pEST=0·pESTList=1}＝②pUnwindMap→unwind map 单项 walk {toState=-1·pFunc} 七份
#   **pFunc 全落 0x6f8ba 域＝FuncInfo↔funclet 宿主配对机读定谳** {a8c4→5f0 新 funclet/
#   ac54→7b0·ad04→950·ad38→8d0·ad74→aa40＝**R283 四件既钉 join**（R287 HOSTS_CEN
#   sha/size/head8 逐字段 join）/acc8→928 新 funclet/adfc→620＝R285 新体既钉 join}＝
#   ③0x19930522 .rdata census 10532 站（FuncInfo 结构形判据全过＝群全图·逐节点深读
#   归域窗沿留）＝mov eax,&FuncInfo 站谱七站全落 0x6f8ba 域承 R294
#   （取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自机械读数注入（builder .local/render-ehfuninf-ev-r295/
#   recon.py→facts.json→gen_probe.py·join 常量自 probe_render_domword_ev.py ast 提取），
#   零手抄；--write 双跑＋--check 复跑同哈希。
import argparse
import hashlib
import os
import struct
import sys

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
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-ehfuninf-ev.txt")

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


def rd32(va):
    o = va2off(secs, va)
    return struct.unpack_from("<I", data, o)[0]


def sec_of(va):
    for n, sva, vs, ro, rs in secs:
        if sva <= va < sva + max(vs, rs):
            return "%s[%08x)" % (n, sva)
    return None


def funcinfo_read(va):
    names = ["magic", "maxState", "pUnwindMap", "nTryBlocks", "pTryBlockMap",
             "nIPMap", "pIPMap", "pEST", "pESTList"]
    fields = {}
    for i, nm in enumerate(names):
        v = rd32(va + i * 4)
        if nm == "magic":
            fields[nm] = "0x%08x" % v
            fields["magic_ok"] = v == 0x19930522
            if v != 0x19930522:
                break
        elif nm.startswith("p"):
            fields[nm] = ("0x%08x" % v) if v else "0"
        else:
            fields[nm] = v
    return fields


def unwind_walk(pu_va, max_items=64):
    items = []
    o = va2off(secs, pu_va)
    if o is None:
        return items
    for i in range(max_items):
        to_state = struct.unpack_from("<i", data, o + i * 8)[0]
        pfunc = struct.unpack_from("<I", data, o + i * 8 + 4)[0]
        items.append({"toState": to_state, "pFunc": "0x%08x" % pfunc,
                      "sec": sec_of(pfunc)})
        if to_state == -1:
            break
        if not (-0x100 <= to_state <= 0x100):
            items[-1]["anomaly"] = True
            break
    return items


PIN = {'BASE': {'sha256': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'}, 'JOIN_R294': {'IMM7': {'0x6fada8c4': {'sec': '.rdata[6f94e000)', 'body16': '2205931901000000bca8ad6f00000000', 'dword0': '0x19930522', 'sites_push': [], 'sites_mov': ['0x6f8ba610']}, '0x6fadac54': {'sec': '.rdata[6f94e000)', 'body16': '220593190600000078acad6f00000000', 'dword0': '0x19930522', 'sites_push': [], 'sites_mov': ['0x6f8ba80e']}, '0x6fadad38': {'sec': '.rdata[6f94e000)', 'body16': '220593190200000028adad6f00000000', 'dword0': '0x19930522', 'sites_push': [], 'sites_mov': ['0x6f8ba902']}, '0x6fadad04': {'sec': '.rdata[6f94e000)', 'body16': '2205931903000000ecacad6f00000000', 'dword0': '0x19930522', 'sites_push': [], 'sites_mov': ['0x6f8ba98d']}, '0x6fadad74': {'sec': '.rdata[6f94e000)', 'body16': '22059319030000005cadad6f00000000', 'dword0': '0x19930522', 'sites_push': [], 'sites_mov': ['0x6f8baa7d']}, '0x6fadadfc': {'sec': '.rdata[6f94e000)', 'body16': '220593190c00000020aead6f00000000', 'dword0': '0x19930522', 'sites_push': [], 'sites_mov': ['0x6f8ba6e2']}, '0x6fadacc8': {'sec': '.rdata[6f94e000)', 'body16': '2205931904000000a8acad6f00000000', 'dword0': '0x19930522', 'sites_push': [], 'sites_mov': ['0x6f8ba942']}}}, 'FUNCINFO': {'0x6fada8c4': {'magic': '0x19930522', 'maxState': 1, 'pUnwindMap': '0x6fada8bc', 'nTryBlocks': 0, 'pTryBlockMap': '0', 'nIPMap': 0, 'pIPMap': '0', 'pEST': '0', 'pESTList': '0x00000001', 'magic_ok': True}, '0x6fadac54': {'magic': '0x19930522', 'maxState': 6, 'pUnwindMap': '0x6fadac78', 'nTryBlocks': 0, 'pTryBlockMap': '0', 'nIPMap': 0, 'pIPMap': '0', 'pEST': '0', 'pESTList': '0x00000001', 'magic_ok': True}, '0x6fadacc8': {'magic': '0x19930522', 'maxState': 4, 'pUnwindMap': '0x6fadaca8', 'nTryBlocks': 0, 'pTryBlockMap': '0', 'nIPMap': 0, 'pIPMap': '0', 'pEST': '0', 'pESTList': '0x00000001', 'magic_ok': True}, '0x6fadad04': {'magic': '0x19930522', 'maxState': 3, 'pUnwindMap': '0x6fadacec', 'nTryBlocks': 0, 'pTryBlockMap': '0', 'nIPMap': 0, 'pIPMap': '0', 'pEST': '0', 'pESTList': '0x00000001', 'magic_ok': True}, '0x6fadad38': {'magic': '0x19930522', 'maxState': 2, 'pUnwindMap': '0x6fadad28', 'nTryBlocks': 0, 'pTryBlockMap': '0', 'nIPMap': 0, 'pIPMap': '0', 'pEST': '0', 'pESTList': '0x00000001', 'magic_ok': True}, '0x6fadad74': {'magic': '0x19930522', 'maxState': 3, 'pUnwindMap': '0x6fadad5c', 'nTryBlocks': 0, 'pTryBlockMap': '0', 'nIPMap': 0, 'pIPMap': '0', 'pEST': '0', 'pESTList': '0x00000001', 'magic_ok': True}, '0x6fadadfc': {'magic': '0x19930522', 'maxState': 12, 'pUnwindMap': '0x6fadae20', 'nTryBlocks': 0, 'pTryBlockMap': '0', 'nIPMap': 0, 'pIPMap': '0', 'pEST': '0', 'pESTList': '0x00000001', 'magic_ok': True}}, 'UNWIND': {'0x6fada8c4': {'pUnwindMap': '0x6fada8bc', 'items': [{'toState': -1, 'pFunc': '0x6f8ba5f0', 'sec': '.text[6f001000)'}], 'status': 'ok'}, '0x6fadac54': {'pUnwindMap': '0x6fadac78', 'items': [{'toState': -1, 'pFunc': '0x6f8ba7b0', 'sec': '.text[6f001000)'}], 'status': 'ok'}, '0x6fadacc8': {'pUnwindMap': '0x6fadaca8', 'items': [{'toState': -1, 'pFunc': '0x6f8ba928', 'sec': '.text[6f001000)'}], 'status': 'ok'}, '0x6fadad04': {'pUnwindMap': '0x6fadacec', 'items': [{'toState': -1, 'pFunc': '0x6f8ba950', 'sec': '.text[6f001000)'}], 'status': 'ok'}, '0x6fadad38': {'pUnwindMap': '0x6fadad28', 'items': [{'toState': -1, 'pFunc': '0x6f8ba8d0', 'sec': '.text[6f001000)'}], 'status': 'ok'}, '0x6fadad74': {'pUnwindMap': '0x6fadad5c', 'items': [{'toState': -1, 'pFunc': '0x6f8baa40', 'sec': '.text[6f001000)'}], 'status': 'ok'}, '0x6fadadfc': {'pUnwindMap': '0x6fadae20', 'items': [{'toState': -1, 'pFunc': '0x6f8ba620', 'sec': '.text[6f001000)'}], 'status': 'ok'}}, 'CENSUS': {'hits': 10532, 'plausible': 10532, 'va_lo': 1873610824, 'va_hi': 1874151832, 'seven_in_group': ['0x6fada8c4', '0x6fadac54', '0x6fadacc8', '0x6fadad04', '0x6fadad38', '0x6fadad74', '0x6fadadfc']}}

FI_KEYS = ('magic', 'maxState', 'pUnwindMap', 'nTryBlocks', 'pTryBlockMap', 'nIPMap', 'pIPMap', 'pEST', 'pESTList', 'magic_ok')
FI_ORDER = ['0x6fada8c4', '0x6fadac54', '0x6fadacc8', '0x6fadad04', '0x6fadad38', '0x6fadad74', '0x6fadadfc']

live_fi = {}
live_uw = {}
for k in FI_ORDER:
    va = int(k, 16)
    live_fi[k] = funcinfo_read(va)
    pu = live_fi[k].get("pUnwindMap")
    if pu and pu != "0":
        live_uw[k] = unwind_walk(int(pu, 16))


# ================= S0 基线＋join =================
A("[S0] 基线")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == PIN["BASE"]["sha256"], "S0 sha")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == GAME_DLL_SHA256, "S0 GAME_DLL_SHA256 join")
A("  Game.dll sha256 == %s == GAME_DLL_SHA256 join" % PIN["BASE"]["sha256"])
A("[S0b] join 基（R294 PIN·imm 七值 mov 站谱承）")
for k in sorted(PIN["JOIN_R294"]["IMM7"], key=lambda x: int(x, 16)):
    pj = PIN["JOIN_R294"]["IMM7"][k]["sites_mov"]
    A("  imm %s mov 站 %s（R294 PIN 承·S2 配对面）" % (k, pj))

# ================= S1 七份 FuncInfo 全字段 =================
A("[S1] 七份 FuncInfo 全字段机读（域词定谳＝MSVC x86 EH FuncInfo·承 audio-r69/e0281 既档结构）")
EXPECT_MAX = {"0x6fada8c4": 1, "0x6fadac54": 6, "0x6fadacc8": 4, "0x6fadad04": 3,
              "0x6fadad38": 2, "0x6fadad74": 3, "0x6fadadfc": 12}
for k in FI_ORDER:
    lf = live_fi[k]
    pj = PIN["FUNCINFO"][k]
    check(lf["magic"] == pj["magic"] == "0x19930522", "S1 %s magic" % k)
    check(lf["magic_ok"] is True, "S1 %s magic_ok" % k)
    check(lf["maxState"] == pj["maxState"] == EXPECT_MAX[k], "S1 %s maxState" % k)
    check(lf["pUnwindMap"] == pj["pUnwindMap"], "S1 %s pUnwindMap" % k)
    for raw_k in ("nTryBlocks", "pTryBlockMap", "pEST"):
        check(lf[raw_k] == pj[raw_k], "S1 %s raw %s" % (k, raw_k))
    A("  FuncInfo %s {magic 0x19930522·maxState %s·pUnwindMap %s·nTryBlocks 0·pEST 0}" %
      (k, lf["maxState"], lf["pUnwindMap"]))
A("  **R294「byte4=变体序号域」勘正＝maxState 字段（EH 状态机最大值）·「尾 4B=相邻记录指针＝链表形」勘正＝pUnwindMap unwind map 指针＝本刀机读定谳（域词承 audio-r69/e0281 FuncInfo 既档结构）**")
A("  maxState 谱 {1/6/4/3/2/3/12}＝imm 七值站序 {ba610/ba80e/ba942/ba98d/ba902/baa7d/ba6e2} 对合（域词不猜）")

# ================= S2 unwind walk＋配对定谳 =================
A("[S2] pUnwindMap→unwind map 单项 walk＋FuncInfo↔funclet 宿主配对机读定谳")
JOIN283 = {"0x6fadac54": "0x6f8ba7b0", "0x6fadad04": "0x6f8ba950",
           "0x6fadad38": "0x6f8ba8d0", "0x6fadad74": "0x6f8baa40"}
JOIN285 = {"0x6fadadfc": "0x6f8ba620"}
for k in FI_ORDER:
    lu = live_uw.get(k, [])
    pu = PIN["UNWIND"].get(k, {})
    check(len(lu) == len(pu.get("items", [])), "S2 %s unwind len" % k)
    for a, b in zip(lu, pu.get("items", [])):
        check(a["toState"] == b["toState"] and a["pFunc"] == b["pFunc"], "S2 %s item" % k)
    pfunc = lu[0]["pFunc"] if lu else None
    tag = ""
    if k in JOIN283:
        check(pfunc == JOIN283[k], "S2 %s join283" % k)
        tag = "＝R283 四件既钉 join（HOSTS_CEN sha/size/head8 逐字段）"
    elif k in JOIN285:
        check(pfunc == JOIN285[k], "S2 %s join285" % k)
        tag = "＝R285 新体既钉 join"
    else:
        tag = "＝新 funclet extent 未钉登记（域窗沿留）"
    A("  FuncInfo %s unwind 单项 {toState=%s·pFunc=%s} %s" %
      (k, lu[0]["toState"] if lu else "-", pfunc, tag))
A("  pFunc 全落 0x6f8ba 域＝**FuncInfo↔funclet 宿主配对机读定谳**＝mov eax,&FuncInfo 站（七站 0x6f8ba 域）与 unwind pFunc 宿主同域配对＝SEH 注册对（域词不猜）")

# ================= S3 census 群全图 =================
A("[S3] 0x19930522 .rdata census（FuncInfo 结构形判据群全图）")
lv_count = 0
lv_plaus = 0
lo_v = None
hi_v = None
pat = (0x19930522).to_bytes(4, "little")
RD = next(s for s in secs if s[0] == ".rdata")
rdva, rdoff, rdsize = RD[1], RD[3], RD[4]
RDB = data[rdoff:rdoff + rdsize]
j = RDB.find(pat)
while j >= 0:
    va = rdva + j
    ms = struct.unpack_from("<I", data, rdoff + j + 4)[0]
    pu = struct.unpack_from("<I", data, rdoff + j + 8)[0]
    if 0 <= ms <= 0x100 and (0x6f94e000 <= pu < 0x6fb5825a):
        lv_plaus += 1
        va_i = va
        lo_v = va_i if lo_v is None else min(lo_v, va_i)
        hi_v = va_i if hi_v is None else max(hi_v, va_i)
    lv_count += 1
    j = RDB.find(pat, j + 1)
check(lv_count == PIN["CENSUS"]["hits"], "S3 census hits")
check(lv_plaus == PIN["CENSUS"]["plausible"], "S3 census plausible")
check(lo_v == PIN["CENSUS"]["va_lo"] and hi_v == PIN["CENSUS"]["va_hi"], "S3 census range")
seven = set(PIN["CENSUS"]["seven_in_group"])
for sv in sorted(seven, key=lambda x: int(x, 16)):
    check(int(sv, 16) in range(PIN["CENSUS"]["va_lo"], PIN["CENSUS"]["va_hi"] + 1), "S3 seven in group")
A("  0x19930522 .rdata census＝%d 站（FuncInfo 结构形判据全过 %d＝群全图·va range 0x%08x-0x%08x）" %
  (PIN["CENSUS"]["hits"], PIN["CENSUS"]["plausible"], PIN["CENSUS"]["va_lo"], PIN["CENSUS"]["va_hi"]))
A("  imm 七值全部在群内（seven_in_group=%d）＝群逐节点深读＝域窗沿留（域词不猜）" % len(seven))
A("  maxState 分布谱落 PIN＝imm 七值站谱承 R294＝census 群域词登记（10532 站全表归域窗沿留）")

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
