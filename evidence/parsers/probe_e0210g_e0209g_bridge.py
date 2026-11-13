# -*- coding: utf-8 -*-
"""E-0210/E-0209 增补刀G 解析探针（2026-11-13）。

输入（只读）：
  evidence/raw/out-20261113124458-e0210g-hashgate-ycdt.json        （job1 24 调用）
  evidence/raw/out-20261113124519-e0210g-syncstring-fhcr.json      （job2 9 调用）
  evidence/raw/out-20261113124522-e0209g-evtcensus-mfbb.json       （job3 9 调用）
  evidence/raw/out-20261113124529-e0209g-simplefamily-7hwj.json    （job4 4 调用）
  evidence/raw/out-20261113124901-e0209g-producers-followup-2pbm.json（job5 20 调用）
  evidence/raw/out-20261112151953-e2219e-turnwalk-jrbl.json        （库复用：FUN_6f3098d0 20759B 全文）
  evidence/raw/out-20261112152153-e2219f-host-26iq.json            （库复用：FUN_6f310c80）
  testdata/WarcraftIIIFrozenThrone/Game.dll                        （零桥直读）

用途：subject 哈希逐份钉定 + 关键伪码断言 + 零桥字节对拍（普查计数/vtable 解码/0x6f0a2730 直调点）。
运行：python -I probe_e0210g_e0209g_bridge.py（stdout 确定性输出，双跑同哈希）。
"""
import hashlib
import json
import os
import struct
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
EXPECT = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAW = {
    "job1": "out-20261113124458-e0210g-hashgate-ycdt.json",
    "job2": "out-20261113124519-e0210g-syncstring-fhcr.json",
    "job3": "out-20261113124522-e0209g-evtcensus-mfbb.json",
    "job4": "out-20261113124529-e0209g-simplefamily-7hwj.json",
    "job5": "out-20261113124901-e0209g-producers-followup-2pbm.json",
    "e2219e": "out-20261112151953-e2219e-turnwalk-jrbl.json",
    "e2219f": "out-20261112152153-e2219f-host-26iq.json",
}

asserts = [0, 0]  # pass, fail


def chk(cond, label):
    if cond:
        asserts[0] += 1
        print("  [PASS] " + label)
    else:
        asserts[1] += 1
        print("  [FAIL] " + label)


def load_raw(key):
    with open(os.path.join(ROOT, "evidence", "raw", RAW[key]), "rb") as f:
        return json.loads(f.read().decode("utf-8"))


def nr(doc, i):
    v = doc["results"][i]["result"]["structuredContent"].get("normalized_result")
    return v if isinstance(v, str) else json.dumps(v, ensure_ascii=False)


def jnr(doc, i):
    v = nr(doc, i)
    return json.loads(v) if isinstance(v, str) else v


print("== 0. 目标哈希（开工首动作同值复算，零桥直读） ==")
dll_path = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
h = hashlib.sha256(open(dll_path, "rb").read()).hexdigest()
chk(h == EXPECT, "Game.dll sha256 == e04d1716...0c3a")

print("== 1. 七份 raw subject 逐份钉定 + isError 零 ==")
docs = {}
for k in RAW:
    docs[k] = load_raw(k)
    bad = 0
    for r in docs[k]["results"]:
        sc = r["result"].get("structuredContent") or {}
        if (sc.get("subject") or {}).get("digest", {}).get("sha256") != EXPECT:
            bad += 1
        if r["result"].get("isError"):
            bad += 1
    chk(bad == 0, "%s: %d 调用全数 subject=e04d1716… 且零 isError" % (k, len(docs[k]["results"])))

print("== 2. 库复用链（E-0219 raw）：泵上游实参链锚 ==")
pc98 = nr(docs["e2219e"], 0)
chk("FUN_6f310c80(&local_1f8,uVar5,0)" in pc98, "FUN_6f3098d0 case 0x1e→FUN_6f310c80(store,uVar5,0)")
chk("FUN_6f310c80(&local_1f8,uVar5,1)" in pc98, "FUN_6f3098d0 case 0x1f→FUN_6f310c80(store,uVar5,1)")
chk("uVar5 = *(uint *)(in_ECX + 0x610)" in pc98, "uVar5=env+0x610（本机槽）——泵 param_2 实参来源")
chk("*(char *)(param_1 + 0x15) == '\\0'" in pc98, "记录+0x15 泵旗标门（0/本机槽二源）")
chk(pc98.count('"CNetEvent') >= 33, "FUN_6f3098d0 前段=CNetEvent 实名构造族（>=33 处名字串）")
pc_c80 = nr(docs["e2219f"], 0)
chk("FUN_6f3086a0(param_1,param_2)" in pc_c80, "FUN_6f310c80→FUN_6f3086a0(store,param_2=槽位)——param_2 透传定案")
chk("*(int *)(in_ECX + 0x1c68) = *(int *)(in_ECX + 0x1c68) + 1" in pc_c80, "param_2==0→[env+0x1c68]+=1")

print("== 3. job1：哈希查表/注销/装填/门/ParseError ==")
pc = nr(docs["job1"], 0)
chk("*(int *)(in_ECX + 0x1c) + (*(uint *)(in_ECX + 0x24) & param_1 & 0xff) * 0xc" in pc,
    "FUN_6f30c1f0 桶式=[env+0x1c]+(([env+0x24]&key&0xff)*0xc)")
chk("*puVar2 == (param_1 & 0xff)" in pc, "记录+0x00=netId 键匹配")
chk(nr(docs["job1"], 1) == '["0x6f3078c0", "0x6f30c590", "0x6f310380"]', "c1f0 callers=三消费体")
chk("return *(undefined4 *)(in_ECX + 0x2a8)" in nr(docs["job1"], 2), "FUN_6f249330=[env+0x2a8] 纯 getter")
chk(nr(docs["job1"], 3).count("0x") == 11, "6f249330 callers=11 站")
chk("CNetObserver::ParseError" in nr(docs["job1"], 6), "FUN_6f310e40=CNetObserver::ParseError 薄壳")
pc = nr(docs["job1"], 12)
chk("FUN_6f0520f0(\"CNetData::OnPostPlayerLeave %s (netId=%u)\\n\",iVar4 + 0x19" in pc,
    "PlayerLeave 回调读记录+0x19=名字串（E-0213 对合）")
pc = nr(docs["job5"], 15)
chk("FUN_6f30cc70((uint)param_1,0,0)" in pc, "FUN_6f306e60 经 FUN_6f30cc70 插入记录（装填原语）")
chk("*(byte *)((int)puVar7 + 0x36) = bVar9 | 0x80" in pc, "记录+0x36=(netId-1)|0x80 装填写")
chk("(int)puVar7 + 0x19) = *param_2" in pc.replace("*(undefined4 *)(", "(").replace("*(undefined4 *)", "") or
    "+ 0x19) = *param_2" in pc, "记录+0x19=16B 名字内联拷贝")
chk("memcpy((void *)((int)puVar7 + 0x2a" in pc, "记录+0x2a=副名(≤8B)拷贝")
pc = nr(docs["job5"], 18)
chk("*(byte *)(iVar2 + 0x36)" in pc and "bVar1 & 0xffffff7f" in pc,
    "FUN_6f3078c0=记录注销体（+0x36 高位 0x80 分双数组）")

print("== 4. job2：SyncString 收侧普查（桥 search+零桥全文件计数对拍） ==")
m1 = jnr(docs["job2"], 0)["matches"]
m2 = jnr(docs["job2"], 1)["matches"]
chk(len(m1) == 1 and m1[0]["address"] == "0x6f250295", "0x000a006f 全库唯一位点=0x6f250295（ctor 内）")
chk(len(m2) == 2 and m2[0]["address"] == "0x6f25009c" and m2[1]["address"] == "0x6f252d92",
    "0x000a0074 双位点=ctor 带 0x6f25009c+发送带 0x6f252d92")
ss = jnr(docs["job2"], 2)
chk(len(ss) == 5 and ss[-1]["value"] == "SyncStoredString", "JASS native 名 5 枚含 SyncStoredString")
chk(jnr(docs["job2"], 4) == [], "GetLastSynced* 名串零（1.26 无此族）")
# 零桥：整文件计数对拍
data = open(dll_path, "rb").read()
chk(data.count(bytes.fromhex("6f000a00")) == 1, "零桥全文件计数 6f000a00==1")
chk(data.count(bytes.fromhex("74000a00")) == 2, "零桥全文件计数 74000a00==2")
chk(jnr(docs["job2"], 7)["procedure"]["address"] == "0x6f250260", "0x6f2502c5 宿主 resolve=FUN_6f250260（ctor 体）")
chk(jnr(docs["job2"], 8)["found"] is False, "0x6f2500c6 宿主 resolve=not_in_procedure（ctor 带函数边界间隙）")

print("== 5. job3：事件码普查命中表（桥）+零桥对拍 ==")
exp = {"c9001a00": 2, "ca001a00": 2, "cb001a00": 4, "2d011a00": 2, "87031a00": 3,
       "88031a00": 1, "89031a00": 1, "03010f00": 2, "0e010f00": 1}
for i, (pat, n) in enumerate(exp.items()):
    got = len(jnr(docs["job3"], i)["matches"])
    zc = data.count(bytes.fromhex(pat))
    chk(got == n and zc == n, "0x%s：桥 %d 命中=零桥 %d=期望 %d" % (pat[6:] + pat[:2] and pat, got, zc, n))
hits_cb = [m["procedure"]["address"] for m in jnr(docs["job3"], 2)["matches"] if m["procedure"]]
chk(set(hits_cb) == {"0x6f38bd50", "0x6f3a0600", "0x6f3a51c0"}, "0x1a00cb 三体={注册站,第二消费体,QuestDialog evt8 臂}")

print("== 6. job4/5：simple 族与次表 ==")
chk(nr(docs["job4"], 0) == '["0x6f0a2730"]', "FUN_6f0bd920 直调 callers 唯一=0x6f0a2730")
vt = jnr(docs["job4"], 2)["bytes_hex"]
dwords = [vt[i:i + 8] for i in range(0, len(vt), 8)]
chk(len(dwords) == 6, "UpperButtonBar 次表 0x6f98efd4 六槽解码")
batch4 = jnr(docs["job4"], 1)
chk(batch4["succeeded"] == 7 and batch4["failed"] == 0, "job4 batch 7/7")
cg = [it for it in batch4["items"] if it["address"] == "0x6f349fa0"][0]["pseudocode"]
chk("0x1a0066,0x1a0066" in cg and "0x1a0067,0x1a0067" in cg,
    "CGameUI ctor 经帧 vt+8 注册 0x1a0066/0x1a0067（0x1a00xx 族注册形态）")
ub = [it for it in batch4["items"] if it["address"] == "0x6f3852f0"][0]["pseudocode"]
chk("CUpperButtonBar::vftable" in ub and "FUN_6f7c0290" in ub, "UpperButtonBar ctor 双表写+内嵌 CEventTimer")
pc = nr(docs["job5"], 7)
chk("FUN_6f0bf020(iVar7 + 0xf0103,in_ECX,1)" in pc, "0xf0103+索引 经标准通道 FUN_6f0bf020 发射（生产方）")
pc = nr(docs["job5"], 0)
chk("FUN_6f29aa70(0x1a00ca,in_ECX,1)" in pc and "FUN_6f29aa70(0x1a00c9,in_ECX,1)" in pc,
    "0x1a00ca/0x1a00c9 生产方=FUN_6f396c90 经 FUN_6f29aa70")
chk("CQuestItemList::vftable" in pc, "FUN_6f396c90 含 CQuestItemList 构造（Ordinal 0x240）")
pc = nr(docs["job5"], 3)
chk("FUN_6f7c0480(0x3ecccccd,0x1a012d,in_ECX,1)" in pc, "0x1a012d=CEventTimer 0.4f(0x3ecccccd) 周期事件")
pc = nr(docs["job5"], 5)
chk("FUN_6f7c0480(DAT_6fb69bc8,0x1a0389,puVar4,1)" in pc, "0x1a0389=CEventTimer(DAT_6fb69bc8 间隔) 周期重建")
chk("FUN_6f3c1420();" in pc, "0x1a0389 生产体直调重建体 FUN_6f3c1420")
pc = nr(docs["job5"], 9)
chk("FUN_6f0bf020(0x1a0387,in_ECX,1)" in pc, "0x1a0387 生产站#2=Multiboard slot55 装配完成即发")
chk("CMultiBoard.cpp" in pc, "Multiboard slot55 含 PDB 锚 'CMultiBoard.cpp'")
pc = nr(docs["job5"], 2)
chk("0x1a00cb" in pc and "0x40060064" in pc, "FUN_6f3a0600=0x1a00cb 第二消费体+键通道 0x40060064")
pc = [it for it in jnr(docs["job5"], 19)["items"] if it["address"] == "0x6f3a0af0"][0]["pseudocode"]
for off in ("+ 0x228", "+ 0x238", "+ 0x23c", "+ 0x240"):
    chk(off in pc, "UpperButtonBar 次表槽3 路由含 CGameUI 域帧槽 %s" % off)

print("== 7. 零桥 PE 段表换算与字节锚 ==")
pe = data
e_lfanew = struct.unpack_from("<I", pe, 0x3C)[0]
nsec = struct.unpack_from("<H", pe, e_lfanew + 6)[0]
opt_size = struct.unpack_from("<H", pe, e_lfanew + 20)[0]
img_base = struct.unpack_from("<I", pe, e_lfanew + 24 + 28)[0]
chk(img_base == 0x6F000000, "PE ImageBase=0x6f000000")
sec_off = e_lfanew + 24 + opt_size
secs = []
for i in range(nsec):
    o = sec_off + i * 40
    name = pe[o:o + 8].rstrip(b"\0").decode("ascii")
    vsize, va, rsize, roff = struct.unpack_from("<IIII", pe, o + 8)
    secs.append((name, va, vsize, roff, rsize))
    print("  sec %-8s rva=0x%x vsize=0x%x raw=0x%x rsize=0x%x" % (name, va, vsize, roff, rsize))


def va2off(va):
    rva = va - img_base
    for name, sva, vsize, roff, rsize in secs:
        if sva <= rva < sva + max(vsize, rsize):
            return roff + (rva - sva)
    return None


def rd(va, n):
    off = va2off(va)
    return pe[off:off + n] if off is not None else None


# 0x6f0a2730 直调点：65B 体内应有 E8 rel32 → 0x6f0bd920
body = rd(0x6f0a2730, 65)
chk(body is not None and len(body) == 65, "0x6f0a2730 65B 零桥读出（E-0219/job5 resolve 对合长度）")
found_call = False
for i in range(len(body) - 5):
    if body[i] == 0xE8:
        rel = struct.unpack_from("<i", body, i + 1)[0]
        if 0x6f0a2730 + i + 5 + rel == 0x6f0bd920:
            found_call = True
            print("  0x6f0a2730+%d: E8 rel32→0x6f0bd920（槽3 直调点零桥钉定）" % i)
            break
chk(found_call, "0x6f0a2730 体内 E8→0x6f0bd920 直调")
vtb = rd(0x6f98efd4, 24)
chk(vtb is not None and vtb.hex() == jnr(docs["job4"], 2)["bytes_hex"], "次表 0x6f98efd4 桥 read_bytes=零桥文件字节")
slots = [struct.unpack_from("<I", vtb, i)[0] for i in range(0, 24, 4)]
print("  次表六槽 =", " ".join("0x%x" % s for s in slots))
vlf = rd(0x6f95cb54, 40)
s1, s3 = struct.unpack_from("<I", vlf, 4)[0], struct.unpack_from("<I", vlf, 12)[0]
chk(s1 == 0x6F0BD240 and s3 == 0x6F0BD920, "CLayoutFrame 主表 槽1=0x6f0bd240/槽3=0x6f0bd920（E-0140 对合）")
tbl = rd(0x6fa69940, 64)
chk(tbl is not None and tbl[0x1c:0x20] == bytes.fromhex("0e010f00"),
    "0x6fa6995c .rdata 位=键映射表字节列 {0e,01,0f,00}——0xf010e imm32 假阳性钉定")
# ctor 码写零桥对拍（E-0210 增补事实④链）
b = rd(0x6f250295 - 3, 7)
chk(b is not None and bytes.fromhex("6f000a00") in b, "0x6f250295 前后字节含 69→6f 00 0a 00 码写（ctor）")
b2 = rd(0x6f252d92 - 3, 7)
chk(b2 is not None and bytes.fromhex("74000a00") in b2, "0x6f252d92 前后字节含 74 00 0a 00（发送带实参）")

print()
print("ASSERTS pass=%d fail=%d" % (asserts[0], asserts[1]))
sys.exit(0 if asserts[1] == 0 else 1)
