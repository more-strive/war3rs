# -*- coding: utf-8 -*-
"""STORM-590-EV3 探针（storm 线·无台账·tr-storm 前沿行记刀）：render 台账 R154 沿留③
「Ordinal_590 返回值语义全谱＝按需（Storm 域）」对账核转＝audio 线既档（E-0221 增补
AUDIO-EV10/EV11/EV12/EV13＋E-0279 多节）已覆盖主体（normalize 体 48 指令＋哈希核 195
指令逐指令转录＋返回 c＝u32 哈希＋真值向量族＋Game.dll IAT/thunk 机械链＋落码
string_hash_storm_590），本刀补 **Game.dll 侧 Ordinal_590 调用站全谱普查（三通道）**：
  D2 FF25 尾跳通道＝jmp [0x6f94e6c0] 全 .text 恰一站＝thunk 本体
  D3 FF15 IAT 通道＝call dword ptr [IAT] 恰零站＝全走 thunk 通道定谳
  D4 E8 直调通道＝call 0x6f120694 恰 301 站（站谱 sha256 钉）
  D5 宿主归容器＝恰 283 宿主（表 sha256 钉）＋既档宿主对拍＋模板同构族归并
  D6 无缝正名单笔＝0x6f12b6bf 站真宿主 0x6f12b6a3（ret 8 后无缝序言·cc 边界表漏）
     ＝e0302 事实 93「shadow 键查 0x6f12b6a0」站级假起点勘正候选
  D7 缺省支 push/call 分离复钉＝push ebx @0x6f763352＋call thunk @0x6f76335a
零 REA job（零桥 capstone PE 直读）、零 crates/ 行为改动、零 War3.exe 启动/attach、
零运行期探针、零视觉判读；只读盘面 Game.dll/Storm.dll。

用法：
  python -I evidence/parsers/probe_storm590_ev3.py          # 打印并自检
  python -I evidence/parsers/probe_storm590_ev3.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_storm590_ev3.py --check  # 校验盘面摘要字节一致
"""
import bisect
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "storm590-ev3.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
STORM = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Storm.dll")

STORM_DLL_SHA256 = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
ORD590_IAT = 0x6F94E6C0          # Game.dll IAT 槽＝Storm!#590（E-0279 增补㉒①/EV10 既档）
ORD590_THUNK = 0x6F120694        # thunk jmp [IAT]（E-0221 事实④ 同值）
SITES_SHA = "19ec8cbfc1d0f2500c299ff6b7b40015725ca175e9517c2342e7e85f85521df8"
HOSTS_SHA = "5af0381064949c9164f1548a7c052f295cdd8c912062821a37f115ff63d5841a"

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")

storm_data = open(STORM, "rb").read()
sha_storm = hashlib.sha256(storm_data).hexdigest()
check("S0.Storm.sha256", sha_storm == STORM_DLL_SHA256,
      sha_storm[:16] + "…（E-0058 STORM_SHA 同值）")


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n]


sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
PAT_JMP = b"\xff\x25" + struct.pack("<I", ORD590_IAT)   # jmp dword ptr [IAT]
PAT_CALL = b"\xff\x15" + struct.pack("<I", ORD590_IAT)  # call dword ptr [IAT]


def find_bytes(pattern):
    hits = []
    start = 0
    while True:
        i = raw_text.find(pattern, start)
        if i < 0:
            break
        hits.append(sva + i)
        start = i + 1
    return hits


def find_e8(target):
    hits = []
    for i in range(len(raw_text) - 5):
        if raw_text[i] == 0xE8:
            site = sva + i
            if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == target:
                hits.append(site)
    return hits


# cc>=2 函数间填充边界（一次线性预扫；边界＝cc 串终点＝函数真起点）
BOUNDS = []
_i, _n = 0, len(raw_text)
while _i < _n:
    if raw_text[_i] == 0xCC:
        _j = _i
        while _j < _n and raw_text[_j] == 0xCC:
            _j += 1
        if _j - _i >= 2:
            BOUNDS.append(_j)
        _i = _j
    else:
        _i += 1


def linear_reach(cand, site):
    """cand 线性解码可达 site（站为指令边界）"""
    co, so = cand - sva, site - sva
    for x in md.disasm(raw_text[co:so + 16], cand):
        if x.address == site:
            return True
        if x.address > site:
            break
    return False


def host_of(site):
    off = site - sva
    k = bisect.bisect_left(BOUNDS, off) - 1
    for step in range(k, max(-2, k - 10), -1):
        cand_off = BOUNDS[step] if step >= 0 else 0
        if linear_reach(sva + cand_off, site):
            return sva + cand_off
    return None


# ---------- D2 thunk 本体与 FF25 尾跳通道 ----------
b_thunk = rb(ORD590_THUNK, 6)
check("D2.thunk.bytes", b_thunk == PAT_JMP,
      "0x6f120694 原字节 ff25c0e6946f（E-0221 事实④ 同值复验）")
jmp_sites = find_bytes(PAT_JMP)
check("D2.ff25.sites", jmp_sites == [ORD590_THUNK],
      "jmp [0x6f94e6c0] 全 .text 恰一站＝thunk 本体（无其他尾跳引用）")

# ---------- D3 FF15 IAT 通道＝恰零站 ----------
ff15_sites = find_bytes(PAT_CALL)
check("D3.ff15.zero", ff15_sites == [],
      "call [0x6f94e6c0] 全 .text 恰零站＝Game.dll 全走 thunk 通道定谳")

# ---------- D4 E8 直调通道＝恰 301 站（站谱钉） ----------
e8_sites = sorted(find_e8(ORD590_THUNK))
sites_str = ",".join("0x%08x" % s for s in e8_sites)
check("D4.e8.count", len(e8_sites) == 301,
      f"E8→0x6f120694 恰 {len(e8_sites)} 站（原始字节命中同 301＝无假站混入）")
check("D4.e8.sites.sha256", hashlib.sha256(sites_str.encode()).hexdigest() == SITES_SHA,
      "站谱清单 sha256 " + SITES_SHA[:16] + "…（升序逗号串口径）")

# ---------- D5 宿主归容器＝恰 283 宿主（表钉） ----------
hosts = {}
for s in e8_sites:
    hosts[s] = host_of(s)
check("D5.hosts.resolved", all(hosts.values()), "301 站宿主归容器全成立")
hosts[0x6F12B6BF] = 0x6F12B6B9   # D6 无缝正名一笔（见下），先并入表再钉
hosts[0x6F76335A] = 0x6F7632E7   # D6 无缝正名二笔（见下）
uniq = {}
for s, h in hosts.items():
    uniq.setdefault(h, []).append(s)
host_str = ";".join(
    "0x%08x:" % h + ",".join("0x%08x" % s for s in sorted(uniq[h]))
    for h in sorted(uniq))
check("D5.hosts.count", len(uniq) == 283, f"唯一宿主恰 {len(uniq)}")
check("D5.hosts.sha256", hashlib.sha256(host_str.encode()).hexdigest() == HOSTS_SHA,
      "宿主表（含 D6 修正）sha256 " + HOSTS_SHA[:16] + "…（宿主:站逗号串分号连接口径）")

# 既档宿主对拍（E-0279/e0302/R146–R152 既档名＝引用不重证·本刀全谱复钉）
KNOWN_HOSTS = [
    (0x6F76A410, [0x6F76A428], "查询体 FUN_6f76a410（E-0279 增补㉒① QUERY 站）"),
    (0x6F769790, [0x6F76979C], "GetOrCreate FUN_6f769790（增补㉑① GET_OR_CREATE 站）"),
    (0x6F7632E7, [0x6F76335A], "缺省支带 0x6f7632e7（增补㉔① hash 站·无缝正名见 D6/D7）"),
    (0x6F177160, [0x6F177183], "intern（E-0279 FUN_6f179410 callers 既档）"),
    (0x6F179410, [0x6F17942F], "第二表按标签串查找体（E-0279 既档宿主）"),
    (0x6F332C00, [0x6F332C18], "环境表按串查找体（E-0279 既档宿主）"),
    (0x6F775F90, [0x6F775F9D], "句柄登记体（R151 既档）"),
    (0x6F7769C0, [0x6F7769CC], "CONT-c 死码候选（R151 既档·死者亦呼 normalize＝机械事实）"),
    (0x6F776B10, [0x6F776B28], "R141 名单余下体（既档）"),
]
for h, ss, desc in KNOWN_HOSTS:
    got = uniq.get(h, [])
    check(f"D5.known.{hex(h)}", got == ss,
          f"{desc}＝站 {got == ss and [hex(x) for x in ss] or [hex(x) for x in got]}")

# ---------- D6 无缝正名两笔（机器读数为准·自检红一轮勘误后定谳） ----------
ret8 = rb(0x6F12B69D, 3)
prolog_a = rb(0x6F12B6A0, 3)
third = rb(0x6F12B6B9, 6)
check("D6.a.ret8.prolog", ret8 == b"\xc2\x08\x00" and prolog_a == b"\x55\x8b\xec",
      "ret 8 @0x6f12b69d（c2 08 00）→0x6f12b6a0＝55 8b ec 序言体（e0302 事实 93 既档名"
      "＝无缝第二段真起点·既档名无误）")
check("D6.a.third.body", third == bytes.fromhex("53578b7d0857"),
      "0x6f12b6b9＝53 57 8b 7d 08 57（push ebx/push edi/mov edi,[ebp+8]/push edi）＝"
      "无缝第三段真起点（ret 4 @0x6f12b6b6 后零填充·cc 边界表漏）")
check("D6.a.host.reach", linear_reach(0x6F12B6B9, 0x6F12B6BF),
      "站 0x6f12b6bf 真宿主＝0x6f12b6b9（线性可达）＝本刀正名；e0302「0x6f12b6a0 全形」"
      "extent 横跨三无缝段＝勘正候选（extent 拆分）归 e0302 域窗裁定·不改原文")
check("D6.b.seam", rb(0x6F7632E2, 1) == b"\xe9" and rb(0x6F7632E7, 3) == bytes.fromhex("0f57c0"),
      "0x6f7632e2＝e9 jmp 越段后零填充→0x6f7632e7＝0f 57 c0（xorps 非标准序言）＝"
      "缺省支带真起点（E-0279 增补㉔① 既档名✓·cc 回溯假宿主 0x6f762ef0 勘正）")
check("D6.b.host.reach", linear_reach(0x6F7632E7, 0x6F76335A),
      "站 0x6f76335a 真宿主＝0x6f7632e7（线性可达）＝无缝正名二笔")

# ---------- D7 缺省支 push/call 分离复钉 ----------
call_site = rb(0x6F76335A, 5)
check("D7.push.call",
      rb(0x6F763352, 1) == b"\x53" and rb(0x6F763353, 3) == bytes.fromhex("c745fc")
      and call_site[:1] == b"\xe8"
      and 0x6F76335A + 5 + struct.unpack_from("<i", call_site, 1)[0] == ORD590_THUNK,
      "push ebx @0x6f763352＋mov [ebp-4],2 @0x6f763353..359＋call thunk @0x6f76335a"
      "（E-0279 增补㉔① 站段 352/35a＝push/call 分离·中插 mov·本刀复钉）")

# ---------- 汇总 ----------
emit("")
emit("[J] 全谱归并（283 宿主·模板同构族）")
emit("  站族形态＝等距同构族遍布（0x6f76a310..a610 步 0x80 七站／0x6f769610..9a90 步 0xC0")
emit("  七站／0x6f1fbf30..fc62 步 0x100 七站／0x6f7e4c80..4e10 步 0x80 四站／0x6f332a80..")
emit("  2f60 八站＝模板实例化哈希容器族·每实例查询/插入体同 call thunk）")
emit("  返回值语义（既档 join＝引用不重证）＝normalize（a-z→大写＋'/'→'\\'＋首 NUL 截停＋")
emit("  0x3ff 封顶）后 Jenkins lookup2 族变体哈希 u32（返回 c 车·E-0221 增补 AUDIO-EV11①）")
emit("  消费谱＝哈希门等值（node+8/+0x00/+0x04 三容器实例·E-0279/e0302 事实93）＋桶索引")
emit("  （&mask）＋插入侧 [节点+8]:=哈希；落码双单源 storm.rs::string_hash_storm_590（")
emit("  8e74fe6f）＋soundinfo/splatkeys.rs storm590_hash（AUDIO-W13）")
emit("  Storm.dll 内部四站 {0x15024e0c,0x15025878,0x1503a15c,0x1503e6af}＝E-0221 未决9 原样沿留")
emit("  （宿主体语义归域窗按需·本刀不取）；Storm!509 名门站＝thunk 0x6f120682 通道（既档）")
emit("  R154 沿留③ 就此核转闭合＝主体 audio 线既档引用＋本刀 Game.dll 调用面全谱（301 站/283")
emit("  宿主/三通道谱）补齐＝零行为对账收班")
emit("")
emit(f"TOTAL {len(CHECKS)}  PASS {sum(1 for _, ok in CHECKS if ok)}  FAIL {sum(1 for _, ok in CHECKS if not ok)}")
print("\n".join(EMIT_LINES))
if any(not ok for _, ok in CHECKS):
    sys.stderr.write("SELF-CHECK RED\n")
    sys.exit(1)

if "--write" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    payload = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    with open(path, "wb") as f:
        f.write(payload)
    print(f"summary written: {path} ({len(payload)} bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF",
          hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)
