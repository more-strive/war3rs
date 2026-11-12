#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0161_prefs_residue.py — E-0161 偏好系统残余取证探针（取证窗乙/TR-PREFS，并行窗J2）。

输入（相对仓库根）：
  evidence/raw/out-20261111235235-e161a-cache-buckets-dfpe.json  （job-e161a：缓存桶布局/扩容 16 调用）
  evidence/raw/out-20261111235239-e161b-fn3cc0-kvp4.json          （job-e161b：FUN_6f023cc0 用途 7 调用）
  evidence/raw/out-20261111235423-e161c-caller-chain-epj8.json    （job-e161c：caller 链收口 6 调用）
  evidence/raw/out-20261111235542-e161d-grow-trigger-qysi.json    （job-e161d：扩容时机定案 4 调用）

产出：evidence/summaries/e0161-prefs-residue.txt（自足摘要）+ 机器断言（exit 0=全过）。
纪律：空结果/isError=未取得证据；subject 逐份钉 Game.dll sha256 e04d1716…7b09d0c3a。
版本：v1（2026-11-12 取证窗乙）。
"""
import json
import hashlib
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAWS = [
    ("e161a", ROOT / "evidence/raw/out-20261111235235-e161a-cache-buckets-dfpe.json", 16),
    ("e161b", ROOT / "evidence/raw/out-20261111235239-e161b-fn3cc0-kvp4.json", 7),
    ("e161c", ROOT / "evidence/raw/out-20261111235423-e161c-caller-chain-epj8.json", 6),
    ("e161d", ROOT / "evidence/raw/out-20261111235542-e161d-grow-trigger-qysi.json", 4),
]
OUT = ROOT / "evidence/summaries/e0161-prefs-residue.txt"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

checks = []
def check(name, ok, note=""):
    checks.append((name, bool(ok), note))

def sha256(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()

# ── 载入：results[] -> {tool:addr: normalized_result} ──
by_key = {}
n_calls = 0
n_pinned = 0
bad = []
for tag, path, expect in RAWS:
    d = json.loads(path.read_text(encoding="utf-8"))
    rs = d["results"]
    check("raw %s call count == %d" % (tag, expect), len(rs) == expect, str(len(rs)))
    for res in rs:
        n_calls += 1
        call = res["call"]
        addr = call["args"].get("procedure") or call["args"].get("address")
        key = "%s:%s" % (call["tool"], addr)
        try:
            sc = res["result"].get("structuredContent") or {}
            subj = sc.get("subject") or {}
            if subj.get("name") == "Game.dll" and subj.get("digest", {}).get("sha256") == GAME_SHA:
                n_pinned += 1
            j = json.loads(res["result"]["content"][0]["text"])
            nr = j.get("normalized_result")
            if nr is None or j.get("isError") is True:
                bad.append(key)
                continue
            by_key[key] = nr
        except Exception as e:
            bad.append("%s(%s)" % (key, e))

check("total bridge calls == 33", n_calls == 33, str(n_calls))
check("all 33 calls subject-pinned to Game.dll e04d1716", n_pinned == 33, "%d/33" % n_pinned)
check("zero isError/empty results", not bad, ",".join(bad))

def pseudo(addr):
    v = by_key.get("procedure_pseudo_code:%s" % addr)
    return v if isinstance(v, str) else ""
def asm(addr):
    v = by_key.get("procedure_assembly:%s" % addr)
    return v if isinstance(v, str) else ""
def callers(addr):
    v = by_key.get("procedure_callers:%s" % addr)
    return v if isinstance(v, list) else None
def info(addr):
    v = by_key.get("procedure_info:%s" % addr)
    return v if isinstance(v, dict) else {}

P = {a: pseudo(a) for a in
     ["0x6f024890", "0x6f0247f0", "0x6f024190", "0x6f023f60", "0x6f022750", "0x6f0227d0",
      "0x6f023cc0", "0x6f023c60", "0x6f02c060", "0x6f024ec0", "0x6f024ea0", "0x6f027660",
      "0x6f024e10", "0x6f024450", "0x6f024d80", "0x6f0243f0"]}

# ════ 机器断言 ════
# 面① 容器身份
check("A1 基构造甲 FUN_6f022750 = TSHashTable<PrefString,HASHKEY_NONE>",
      "TSHashTable<PrefString,HASHKEY_NONE>::vftable" in P["0x6f022750"])
check("A2 基构造乙 FUN_6f0227d0 = TSHashTable<PrefValue,HASHKEY_NONE>",
      "TSHashTable<PrefValue,HASHKEY_NONE>::vftable" in P["0x6f0227d0"])
check("A3 两基构造 mask 初态 -1（in_ECX[9]=0xffffffff）",
      "in_ECX[9] = 0xffffffff" in P["0x6f022750"] and "in_ECX[9] = 0xffffffff" in P["0x6f0227d0"])
check("A4 两基构造 0xc 桶项守卫（in_ECX[1]=0xc）",
      "in_ECX[1] = 0xc" in P["0x6f022750"] and "in_ECX[1] = 0xc" in P["0x6f0227d0"])
check("A5 PrefString 带守护 0xc 分支调 FUN_6f025b50；PrefValue 带 FUN_6f025ba0",
      "FUN_6f025b50" in P["0x6f022750"] and "FUN_6f025ba0" in P["0x6f0227d0"])
# 面① 分配器
check("B1 数值分配器 FUN_6f024890：mask==-1 惰性初始化调 FUN_6f024450",
      "FUN_6f024450" in P["0x6f024890"])
check("B2 字符串分配器 FUN_6f0247f0：惰性初始化调 FUN_6f0243f0",
      "FUN_6f0243f0" in P["0x6f0247f0"])
check("B3 寻桶 bucket = id & this[9]（0x24）+桶基址 this[7]（0x1c）+步进 0xc（两体）",
      ("& in_ECX[9]" in P["0x6f024890"] and "in_ECX[7] + uVar5 * 0xc" in P["0x6f024890"])
      and ("& in_ECX[9]" in P["0x6f0247f0"] and "in_ECX[7] + uVar5 * 0xc" in P["0x6f0247f0"]))
check("B4 get-or-add 虚回调 thiscall vt+4（两体同形）",
      "(*in_ECX + 4)" in P["0x6f024890"] and "(*in_ECX + 4)" in P["0x6f0247f0"])
check("B5 数值带 grow 判定=FUN_6f024e10、字符串带=FUN_6f024d80",
      "FUN_6f024e10" in P["0x6f024890"] and "FUN_6f024d80" in P["0x6f0247f0"])
check("B6 LRU 头插/摘链环（this+8 头）两体同形",
      "in_ECX[2] = (int)piVar4" in P["0x6f024890"] and "in_ECX[2] = (int)piVar4" in P["0x6f0247f0"])
check("B7 FUN_6f024890 callers == [0x6f024ec0, 0x6f025a70]",
      callers("0x6f024890") == ["0x6f024ec0", "0x6f025a70"], repr(callers("0x6f024890")))
check("B8 FUN_6f0247f0 callers == [0x6f024ea0, 0x6f025930]",
      callers("0x6f0247f0") == ["0x6f024ea0", "0x6f025930"], repr(callers("0x6f0247f0")))
check("B9 0x6f024ec0/0x6f024ea0 = 薄包装（回调后写 key 于节点+0）",
      "*puVar1 = param_1" in P["0x6f024ec0"] and "*puVar1 = param_1" in P["0x6f024ea0"]
      and "FUN_6f024890" in P["0x6f024ec0"] and "FUN_6f0247f0" in P["0x6f024ea0"])
# 面① 扩容时机
check("C1 惰性初始化初配 4 桶/mask=3（数值 FUN_6f024450 调 FUN_6f0257c0(4)）",
      "= 3;" in P["0x6f024450"].replace("\r", "") and "FUN_6f0257c0(4)" in P["0x6f024450"])
check("C2 字符串惰性初始化同形（FUN_6f0243f0 调 FUN_6f0256c0(4)）",
      "= 3;" in P["0x6f0243f0"].replace("\r", "") and "FUN_6f0256c0(4)" in P["0x6f0243f0"])
check("C3 grow 判定上限 mask>0x1ffe 停扩（两带同形）",
      "0x1ffe" in P["0x6f024e10"] and "0x1ffe" in P["0x6f024d80"])
check("C4 grow 触发阈值 0xd（链走查计数）两带同形",
      "0xd <" in P["0x6f024e10"] and "0xd <" in P["0x6f024d80"])
check("C5 扩容量 = mask*2+2（纯翻倍）；数值带调 FUN_6f024190、字符串带调 FUN_6f023f60",
      "* 2 + 2" in P["0x6f024e10"] and "FUN_6f024190(" in P["0x6f024e10"]
      and "* 2 + 2" in P["0x6f024d80"] and "FUN_6f023f60(" in P["0x6f024d80"])
check("C6 重配尾 mask = 新桶数-1（resizer 两体同形）",
      "+ 0x24) = param_1 + -1" in P["0x6f024190"] and "+ 0x24) = param_1 + -1" in P["0x6f023f60"])
check("C7 resizer 再散列按节点首 dword & 新 mask（两体同形）",
      "& *(uint *)(iVar10 + 0x24)" in P["0x6f024190"] and "& *(uint *)(iVar10 + 0x24)" in P["0x6f023f60"])
check("C8 resizer 内部阵列分配/桶头初始化族配对（数值 0x6f025ba0/0x6f0257c0；字符串 0x6f025b50/0x6f0256c0）",
      "FUN_6f025ba0" in P["0x6f024190"] and "FUN_6f0257c0(param_1)" in P["0x6f024190"]
      and "FUN_6f025b50" in P["0x6f023f60"] and "FUN_6f0256c0(param_1)" in P["0x6f023f60"])
# 汇编锚
check("D1 分配器汇编锚 CMP [ESI+0x24],-0x1 + AND EDI,[ESI+0x24]（两体）",
      "CMP dword ptr [ESI + 0x24], -0x1" in asm("0x6f024890")
      and "AND EDI, dword ptr [ESI + 0x24]" in asm("0x6f024890")
      and "CMP dword ptr [ESI + 0x24], -0x1" in asm("0x6f0247f0")
      and "AND EDI, dword ptr [ESI + 0x24]" in asm("0x6f0247f0"))
check("D2 resizer 汇编锚 MOV [EBX+0x24]（mask 写回）+ AND EAX,[EBX+0x24]（再散列）（两体）",
      "MOV dword ptr [EBX + 0x24], EAX" in asm("0x6f024190")
      and "AND EAX, dword ptr [EBX + 0x24]" in asm("0x6f024190")
      and "MOV dword ptr [EBX + 0x24], EAX" in asm("0x6f023f60")
      and "AND EAX, dword ptr [EBX + 0x24]" in asm("0x6f023f60"))
# 面② FUN_6f023cc0
check("E1 FUN_6f023cc0 体 = 构键 Warcraft III+子键 → 423（型0）/422（型1）读、无缓存动作",
      "Warcraft III" in P["0x6f023cc0"] and "Ordinal_423" in P["0x6f023cc0"]
      and "Ordinal_422" in P["0x6f023cc0"] and "FUN_6f025" not in P["0x6f023cc0"])
check("E2 FUN_6f023cc0 callers 全集 == [0x6f02c060]（唯一）",
      callers("0x6f023cc0") == ["0x6f02c060"], repr(callers("0x6f023cc0")))
check("E3 FUN_6f023cc0 xrefs == [0x6f02c22d]（引用点在唯一 caller 体内）",
      by_key.get("xrefs:0x6f023cc0") == ["0x6f02c22d"], repr(by_key.get("xrefs:0x6f023cc0")))
check("E4 FUN_6f023cc0 体长 208B/5 块",
      info("0x6f023cc0").get("length") == 208 and info("0x6f023cc0").get("basicblock_count") == 5)
check("E5 caller FUN_6f02c060：单例确保 FUN_6f023e00 → FUN_6f023cc0(0) 直读探针",
      "FUN_6f023e00" in P["0x6f02c060"] and "FUN_6f023cc0(0)" in P["0x6f02c060"])
check("E6 探针==0 → 缓存播种 FUN_6f025a70（id 0/1/2/6/7/8/9/10/0xb/0xc/0xd+条件 0x17）",
      "iVar10 == 0" in P["0x6f02c060"] and "FUN_6f025a70(0," in P["0x6f02c060"]
      and "FUN_6f025a70(2," in P["0x6f02c060"] and "FUN_6f025a70(0xd," in P["0x6f02c060"]
      and "FUN_6f025a70(0x17,1)" in P["0x6f02c060"])
check("E7 硬件探测形：CPU 频档/显存档/模式枚举/0x10de 显卡特判/档位表 0x6fb594xx",
      "FUN_6f155390" in P["0x6f02c060"] and "0x10de" in P["0x6f02c060"]
      and "FUN_6f0e2e40" in P["0x6f02c060"] and "DAT_6fb594c8" in P["0x6f02c060"])
check("E8 FUN_6f02c060 callers == [0x6f027e20]（E-0139/E-0142 显示/设备带函数）",
      callers("0x6f02c060") == ["0x6f027e20"], repr(callers("0x6f02c060")))
check("E9 FUN_6f02c060 体长 664B/23 块",
      info("0x6f02c060").get("length") == 664 and info("0x6f02c060").get("basicblock_count") == 23)
# 面② 附带：FUN_6f023c60
check("F1 FUN_6f023c60 = 单例拆除（DAT_6fbb8080 判空→两缓存拆 FUN_6f024580/6f0244f0→FUN_6f022f60→debug delete→全局置 0）",
      "DAT_6fbb8080 != 0" in P["0x6f023c60"] and "FUN_6f024580" in P["0x6f023c60"]
      and "FUN_6f0244f0" in P["0x6f023c60"] and "FUN_6f022f60" in P["0x6f023c60"]
      and "Ordinal_403" in P["0x6f023c60"] and "DAT_6fbb8080 = 0" in P["0x6f023c60"])
check("F2 FUN_6f023c60 callers == [0x6f027660, 0x6f029280]（关机序列+全量保存尾站）",
      callers("0x6f023c60") == ["0x6f027660", "0x6f029280"], repr(callers("0x6f023c60")))
check("F3 FUN_6f027660 = 关机/拆除序列体（含 CachedDisplayMode 释放）",
      "FUN_6f023e00" in P["0x6f027660"] and "FUN_6f023c60" in P["0x6f027660"]
      and "CachedDisplayMode" in P["0x6f027660"])

# ════ 摘要（自足） ════
o = []
o.append("E-0161 偏好系统残余取证摘要（取证窗乙/TR-PREFS；探针双跑须同哈希）")
o.append("")
o.append("来源 raw（SHA-256）：")
for tag, path, expect in RAWS:
    o.append("  %s  %s" % (path.name, sha256(path)))
o.append("subject：33/33 调用逐份钉 Game.dll sha256 %s" % GAME_SHA)
o.append("")
o.append("═══ 面① 运行时缓存桶布局与扩容（E-0005/E-0032 未决② 收口）═══")
o.append("")
o.append("[容器身份] 两套缓存 = TSHashTable 模板两实例（vtable 符号直名，基构造体内）：")
o.append("  字符串缓存 = TSHashTable<PrefString,HASHKEY_NONE>（基构造 FUN_6f022750，单例 +0x00 子对象；")
o.append("    读侧 this+0x1c 桶基/this+0x24 mask = E-0032 FUN_6f023e60/FUN_6f025930 所见）")
o.append("  数值缓存   = TSHashTable<PrefValue,HASHKEY_NONE>（基构造 FUN_6f0227d0，单例 +0x28 子对象；")
o.append("    其 +0x1c/+0x24 = 单例 +0x44/+0x4c = E-0032 FUN_6f023ed0/FUN_6f025a70 所见）")
o.append("  单例宿主 = DAT_6fbb8080（E-0005 FUN_6f023e00 懒初始化 FUN_6f022950——交叉引用不重证）。")
o.append("")
o.append("[TSHashTable 子对象布局 0x28B]（基构造两体同形）")
o.append("  +0x00 vftable；+0x04 = 0xc（节点内 LRU 链偏移常量）；+0x08/+0x0c LRU 头环（自指+~负哨兵编码；")
o.append("  与 E-0143 失效环/E-0159 GetOrAdd 五核同族编码）；+0x10 链走查摊还计数器；+0x1c 桶数组指针（初 0）；")
o.append("  +0x24 mask（初 0xffffffff=未分配哨兵）。桶项 0xc 字节 {+0 标签 4, +4 自链, +8 ~自链负哨兵}。")
o.append("  节点：+0 键（prefs=id，E-0032 已证），+0xc LRU 链，+0x18 值/串副本（E-0032 已证，拷贝上限 0x1000）。")
o.append("")
o.append("[分配器] FUN_6f024890（数值）/FUN_6f0247f0（字符串），thiscall，(id, p2, p3)：")
o.append("  1) mask==-1 → 惰性初始化 FUN_6f024450（数值）/FUN_6f0243f0（字符串）：mask=3、FUN_6f0257c0(4)/")
o.append("     FUN_6f0256c0(4) 分配 4 桶并逐桶初始化头。")
o.append("  2) bucket = id & mask；grow 判定 FUN_6f024e10（数值）/FUN_6f024d80（字符串）：")
o.append("     上限 mask>0x1ffe 停扩；this+0x10 计数器先衰减 3（<4 清零），沿该桶链走查累加，>0xd（13）触发扩容；")
o.append("     扩容量 = mask*2+2（即桶数×2），调重配器 FUN_6f024190（数值）/FUN_6f023f60（字符串）后重算 bucket。")
o.append("  3) get-or-add 虚回调 vt+4：(*(vt+4))(buckets + bucket*0xc, p2, p3) 桶内取/建节点（返回节点指针）。")
o.append("  4) LRU 头插/移前：既有链摘出后头插入 this+8 环。")
o.append("  5) callers 全集：数值 [FUN_6f024ec0（薄包装：回调后节点+0 写键）, FUN_6f025a70（数值缓存写）]；")
o.append("     字符串 [FUN_6f024ea0（同形薄包装）, FUN_6f025930（字符串缓存写）]——消费面即 E-0032 两写入口。")
o.append("")
o.append("[重配器] FUN_6f024190（数值）/FUN_6f023f60（字符串），(newCount)：")
o.append("  旧桶全节点摘链入临时链（保 LRU 序）→ 释放旧数组 → FUN_6f0257c0/FUN_6f0256c0(newCount) 分配新数组")
o.append("  → 逐桶初始化头 → mask = newCount-1 → 节点按 (节点+0 键 & 新 mask) 再散列回桶。")
o.append("  构造期初配（FUN_6f022950，e0032 raw 在档）：ensure-capacity 形 mask+1<count 才重配，")
o.append("  数值带按型0 项数 67 → 128 桶（mask 127），字符串带按型1 项数 12 → 16 桶（mask 15），上限 0x2000。")
o.append("")
o.append("═══ 面② FUN_6f023cc0 用途（E-0005/E-0032 未决③ 收口）═══")
o.append("")
o.append("[体] 208B/5 块：构键 Ordinal_501(\"Warcraft III\")+Ordinal_503(子键名)；型0 → Ordinal_423(key,值名,0,&int)；")
o.append("  型1 → Ordinal_422(key,值名,0,buf,0x1000)。不触缓存（无 FUN_6f025* 回存）——**注册表直读旁路**；")
o.append("  返回值 = 包装序号 EAX 直通（Ghidra 误型 void；唯一 caller 消费其 EAX）。")
o.append("  前提：Ordinal_423/422 调用第 3 实参 flags=0 → HKCU 主+读失败 HKLM 回落、根前缀")
o.append("  Software\\Blizzard Entertainment\\（E-0038 定案，E-0036 未决残项交叉引用闭合——零桥）。")
o.append("")
o.append("[callers 全集] 唯一 = FUN_6f02c060（引用点 0x6f02c22d）。")
o.append("  FUN_6f02c060（664B/23 块）= 硬件自动探测+首配播种体：FUN_6f155390 探测旗标、CPU 频档")
o.append("  （in_XMM0/1e6 → /590 档）、显存档（FUN_6f155310 >>0x14 → *0.0078125 档）、FUN_6f155440、")
o.append("  FUN_6f0e2e40 模式枚举；0x6fb59510 表（步 0x14）模式匹配含 0x10de（NVIDIA）特判 → DAT_6fb5972c 档位索引；")
o.append("  档位表 0x6fb594c8/0x6fb594ec（cpuTier*3+memTier）与 0x6fb59480+i*0xc（模式表）。")
o.append("  语义：FUN_6f023e00() 确保单例 → **FUN_6f023cc0(0)（直读注册表 reswidth 探针）**；结果==0")
o.append("  （=注册表未配置 reswidth；0 为无效宽，两义合一）→ FUN_6f025a70 播种缓存：id 0/1/2（宽/高/深←模式表）、")
o.append("  6/7（←档位表）、8/9（纹理尺寸档 clamp）、10（0x10/0x20——与 E-0032 应用面 id10 白名单吻合）、")
o.append("  0xb/0xc/0xd、条件 0x17（DAT_6fbb82b0==7）。播种只写缓存；落盘走 FUN_6f029280 全量保存链。")
o.append("  触发链：0x6f027fb0（GameMain 门控体，E-0039/E-0139 在库）→ FUN_6f027e20（显示/设备带，E-0139/E-0142")
o.append("  Gfx 键消费函数）→ FUN_6f02c060 → FUN_6f023cc0。")
o.append("")
o.append("[附带收口] FUN_6f023c60（89B/5 块）= 偏好单例拆除体：DAT_6fbb8080 非空 → FUN_6f024580(0)/FUN_6f0244f0(0)")
o.append("  （两 TSHashTable 拆除）→ FUN_6f022f60（对象析构）→ Ordinal_403(p,\"delete\",-1,0)（debug delete）→ 全局置 0。")
o.append("  callers = [FUN_6f027660（关机/子系统拆除序列体，含 CachedDisplayMode 释放）, FUN_6f029280（E-0032")
o.append("  全量保存链尾站）]——保存后即拆除单例，后续读经 FUN_6f023e00 惰性重建。")
o.append("")
o.append("═══ 未决（沿留，不猜）═══")
o.append("  ① vt+4 桶内 get-or-add 回调本体未逐句开（虚调用目标在 TSHashTable 两 vtable；与 E-0159 五核同构")
o.append("    类比不冒充等价）；② 桶数组分配器 FUN_6f0257c0/6f0256c0 与桶头初始化族 FUN_6f025ba0/6f025b50 内部未开；")
o.append("  ③ this+0x10 摊还计数器 -3/13 设计语义只到字节级复述；④ 拆除带 FUN_6f024580/6f0244f0/FUN_6f022f60 体未开；")
o.append("  ⑤ FUN_6f02c060 硬件探测族（FUN_6f155390/6f155310/6f155440/6f0e2e40）与质量表 0x6fb594xx 逐项语义")
o.append("    归硬件探测面另刀；⑥ FUN_6f023cc0 型1 路径 EAX 直通返回值（422 形）未在指令级钉死（在档唯一调用")
o.append("    只走型0）。")
o.append("")
o.append("═══ 伪码全文（结论依据）═══")
NAMES = {
    "0x6f022750": "基构造 甲（字符串缓存 TSHashTable<PrefString>）",
    "0x6f0227d0": "基构造 乙（数值缓存 TSHashTable<PrefValue>）",
    "0x6f024890": "数值节点分配器（get-or-add+LRU）",
    "0x6f0247f0": "字符串节点分配器（get-or-add+LRU）",
    "0x6f024e10": "数值带 grow 判定",
    "0x6f024d80": "字符串带 grow 判定",
    "0x6f024450": "数值带惰性初始化",
    "0x6f0243f0": "字符串带惰性初始化",
    "0x6f024190": "数值带重配器",
    "0x6f023f60": "字符串带重配器",
    "0x6f024ec0": "数值分配薄包装（额外 caller）",
    "0x6f024ea0": "字符串分配薄包装（额外 caller）",
    "0x6f023cc0": "注册表直读旁路（面②主体）",
    "0x6f023c60": "偏好单例拆除体",
    "0x6f02c060": "硬件自动探测+首配播种体（唯一 caller）",
    "0x6f027660": "关机/子系统拆除序列体",
}
for addr, name in NAMES.items():
    o.append("")
    o.append("──── FUN_%s  %s" % (addr[2:], name))
    o.append(P[addr].replace("\r", "").rstrip())
o.append("")
o.append("═══ 汇编锚（指令级复核）═══")
o.append("FUN_6f024890/FUN_6f0247f0（两体同形）：")
for a in ["0x6f024890", "0x6f0247f0"]:
    for ln in asm(a).splitlines():
        if "[ESI + 0x24], -0x1" in ln or ("AND EDI, dword ptr [ESI + 0x24]" in ln):
            o.append("  " + ln)
o.append("FUN_6f024190/FUN_6f023f60（两体同形，mask 写回与再散列）：")
for a in ["0x6f024190", "0x6f023f60"]:
    for ln in asm(a).splitlines():
        if ("MOV dword ptr [EBX + 0x24], EAX" in ln) or ("AND EAX, dword ptr [EBX + 0x24]" in ln):
            o.append("  " + ln)
o.append("")
o.append("═══ callers 表 ═══")
for a in ["0x6f024890", "0x6f0247f0", "0x6f023cc0", "0x6f023c60", "0x6f02c060"]:
    o.append("  FUN_%s <- %s" % (a[2:], callers(a)))
o.append("  xrefs 0x6f023cc0 <- %s" % by_key.get("xrefs:0x6f023cc0"))
o.append("")
o.append("=" * 78)
npass = sum(1 for _, ok, _ in checks if ok)
o.append("checks: %d/%d passed" % (npass, len(checks)))
for name, ok, note in checks:
    o.append("  [%s] %s%s" % ("PASS" if ok else "FAIL", name, ("  " + note) if (note and not ok) else ""))

OUT.parent.mkdir(parents=True, exist_ok=True)
OUT.write_text("\n".join(o) + "\n", encoding="utf-8", newline="\n")
print("summary -> %s  (%d/%d checks passed)" % (OUT, npass, len(checks)))
print("summary sha256: " + sha256(OUT))
sys.exit(0 if npass == len(checks) else 1)
