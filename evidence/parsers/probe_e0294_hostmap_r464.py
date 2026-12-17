# -*- coding: utf-8 -*-
# probe_e0294_hostmap_r464.py -- MENU-MEASURE-EV 续棒七 R464 探针（零桥 capstone＋PE 直读，零 REA job 零 War3.exe）。
# 面：R447②＋R442③ 合并办＝324ad0 224+5 站与 6f0a62a0 85 站逐宿主域归属闭合（宿主回溯＝最近 55 8B EC 序言＋线性解码可达；
#     NONE 站＝打包区裸尾调如实登记）。用法：python -I probe_e0294_hostmap_r464.py --write|--check
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = "evidence/summaries/e0294-hostmap-r464.txt"

results = []


def check(name, ok, detail=""):
    results.append((name, bool(ok), detail))


gdata = open(GAME, "rb").read()
check("S0 Game.dll sha256", hashlib.sha256(gdata).hexdigest() == GAME_SHA, "ok")


def pe_layout(d):
    e = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, e + 6)[0]
    optsz = struct.unpack_from("<H", d, e + 20)[0]
    base = struct.unpack_from("<I", d, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
        vs, va, rs, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((base + va, vs, raw, rs))
    return secs


gsecs = pe_layout(gdata)


def va2off(v):
    for sva, vs, raw, rs in gsecs:
        if sva <= v < sva + min(vs, rs):
            return raw + (v - sva)
    return None


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def census(fn):
    e8, e9 = [], []
    for sva, vs, raw, rs in gsecs:
        n = min(vs, rs)
        blob = gdata[raw:raw + n]
        for i in range(len(blob) - 5):
            if blob[i] in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                if sva + i + 5 + rel == fn:
                    (e8 if blob[i] == 0xE8 else e9).append(sva + i)
    return e8, e9


def host_verified(st, cand):
    o = va2off(cand)
    code = gdata[o:o + (st - cand) + 16]
    try:
        for it in md.disasm(code, cand):
            if it.address >= st + 5:
                break
            if it.mnemonic == "int3":
                return False
    except Exception:
        return False
    return True


def find_host(st):
    o = va2off(st)
    cands = []
    for back in range(1, 0x4000):
        if gdata[o - back:o - back + 3] == b"\x55\x8b\xec":
            cands.append(st - back)
    for c in cands:
        if host_verified(st, c):
            return c
    return None


# ---- S1 324ad0 普查对拍（R447 裁定③ 224 E8＋5 E9） ----
e8a, e9a = census(0x6F324AD0)
check("S1a 324ad0 普查＝E8 224 站＋E9 5 站（R447 裁定③ 对合·E9 五站＝种族组名尾跳块）",
      len(e8a) == 224 and len(e9a) == 5,
      "E8=%d E9=%d" % (len(e8a), len(e9a)))
check("S1b E9 五站＝种族组名尾跳块既档站址",
      sorted(e9a) == [0x6F3255E6, 0x6F3255F1, 0x6F3255FC, 0x6F325607, 0x6F325612],
      ",".join(hex(x) for x in sorted(e9a)))

# ---- S2 324ad0 宿主回溯地图 ----
hosts_a = {}
none_a = []
for st in e8a + e9a:
    h = find_host(st)
    if h is None:
        none_a.append(st)
    else:
        hosts_a.setdefault(h, []).append(st)
check("S2a 宿主数＝107（回溯可达）＋NONE 15 站（打包区裸尾调·零桥上限）＝229 站全覆盖",
      len(hosts_a) == 107 and len(none_a) == 15 and sum(len(v) for v in hosts_a.values()) + len(none_a) == 229,
      "hosts=%d none=%d" % (len(hosts_a), len(none_a)))
check("S2b NONE 15 站＝{种族尾跳块 5 站既档（R450 闭）·0x6f2e50f9（e0147 CGlueMgr 构造尾既档 join）·其余 9 站打包区裸尾调}",
      sorted(none_a) == [0x6F2E50F9, 0x6F323300, 0x6F3255E6, 0x6F3255F1, 0x6F3255FC,
                         0x6F325607, 0x6F325612, 0x6F336D31, 0x6F367196, 0x6F3AC059,
                         0x6F3C0FE1, 0x6F3C0FF5, 0x6F3C10FD, 0x6F3C1111, 0x6F3FB048],
      ",".join(hex(x) for x in sorted(none_a)))
check("S2c 既档宿主 join 抽钉＝FUN_6f2b52a0（8 站·e0340 站文本帧重建体）/FUN_6f2e67f0（3 站·R450 真体 2169B）/"
      "FUN_6f2efb20（2 站·站体）/FUN_6f2e9e70（5 站）/FUN_6f2e6520（2 站·e0124 SetScreen）/FUN_6f2c2d10（3 站·e0124 三层）"
      "/FUN_6f33b540（1 站·e0124 音频）＝六点既档对合",
      hosts_a.get(0x6F2B52A0) is not None and len(hosts_a[0x6F2B52A0]) == 8
      and hosts_a.get(0x6F2E67F0) is not None and len(hosts_a[0x6F2E67F0]) == 3
      and hosts_a.get(0x6F2EFB20) is not None and len(hosts_a[0x6F2EFB20]) == 2
      and hosts_a.get(0x6F2E9E70) is not None and len(hosts_a[0x6F2E9E70]) == 5
      and hosts_a.get(0x6F2E6520) is not None and len(hosts_a[0x6F2E6520]) == 2
      and hosts_a.get(0x6F2C2D10) is not None and len(hosts_a[0x6F2C2D10]) == 3
      and hosts_a.get(0x6F33B540) is not None and len(hosts_a[0x6F33B540]) == 1,
      "ok")
check("S2d 域带分布＝glue/菜单屏带宿主（0x6f20..0x6f2f 前缀）与音频/资产带宿主（0x6f31..0x6f3c 前缀）与尾带（0x6f64+）三段",
      sum(1 for h in hosts_a if 0x6F200000 <= h < 0x6F300000) >= 40
      and sum(1 for h in hosts_a if 0x6F310000 <= h < 0x6F3D0000) >= 50
      and sum(1 for h in hosts_a if h >= 0x6F600000) >= 4,
      "glue=%d audio=%d tail=%d" % (
          sum(1 for h in hosts_a if 0x6F200000 <= h < 0x6F300000),
          sum(1 for h in hosts_a if 0x6F310000 <= h < 0x6F3D0000),
          sum(1 for h in hosts_a if h >= 0x6F600000)))

# ---- S3 6f0a62a0 普查对拍（R442③ 85 站） ----
e8b, e9b = census(0x6F0A62A0)
check("S3a 6f0a62a0 普查＝E8 85 站＋E9 0 站（R442③ 全谱对合）", len(e8b) == 85 and len(e9b) == 0,
      "E8=%d E9=%d" % (len(e8b), len(e9b)))

# ---- S4 6f0a62a0 宿主回溯地图 ----
hosts_b = {}
none_b = []
for st in e8b:
    h = find_host(st)
    if h is None:
        none_b.append(st)
    else:
        hosts_b.setdefault(h, []).append(st)
check("S4a 宿主数＝38（回溯可达）＋NONE 3 站＝85 站全覆盖",
      len(hosts_b) == 38 and len(none_b) == 3 and sum(len(v) for v in hosts_b.values()) + len(none_b) == 85,
      "hosts=%d none=%d" % (len(hosts_b), len(none_b)))
check("S4b NONE 3 站＝{0x6f29c2b3/0x6f3c0ffd/0x6f3c1119 打包区裸尾调}",
      sorted(none_b) == [0x6F29C2B3, 0x6F3C0FFD, 0x6F3C1119],
      ",".join(hex(x) for x in sorted(none_b)))
check("S4c 既档宿主 join 抽钉＝FUN_6f2efb20（5 站·站体既档）/FUN_6f2e9e70（5 站）/FUN_6f2e7180（6 站）/FUN_6f2e9b90（6 站）"
      "/FUN_6f294610（7 站）＝五点对合",
      hosts_b.get(0x6F2EFB20) is not None and len(hosts_b[0x6F2EFB20]) == 5
      and hosts_b.get(0x6F2E9E70) is not None and len(hosts_b[0x6F2E9E70]) == 5
      and hosts_b.get(0x6F2E7180) is not None and len(hosts_b[0x6F2E7180]) == 6
      and hosts_b.get(0x6F2E9B90) is not None and len(hosts_b[0x6F2E9B90]) == 6
      and hosts_b.get(0x6F294610) is not None and len(hosts_b[0x6F294610]) == 7,
      "ok")

# ---- 汇总 ----
npass = sum(1 for _, ok, _ in results if ok)
nfail = len(results) - npass
for nm, ok, dt in results:
    print("%s %s %s" % ("PASS" if ok else "FAIL", nm, dt))
print("== %d PASS / %d FAIL ==" % (npass, nfail))

L = []
L.append("E-0294 R447②＋R442③ 合并办摘要（MENU-MEASURE-EV 续棒七 R464，零桥 capstone＋PE 直读，零 REA job 零 War3.exe 零 crates）")
L.append("Game.dll sha256 %s" % GAME_SHA)
L.append("")
L.append("[FUN_6f324ad0 版本化名解析器 caller 全谱逐宿主（R447② 闭合）]")
L.append("- 普查＝E8 224 站＋E9 5 站（种族组名尾跳块既档·R450 闭）＝229 站。")
L.append("- 宿主回溯＝107 宿主（最近 55 8B EC 序言＋线性解码可达规则）＋NONE 15 站（打包区裸尾调·零桥上限如实登记）。")
L.append("- 域带分布＝glue/菜单屏带（0x6f20..0x6f2f）宿主 ≥55（FUN_6f2b52a0 站文本帧重建体 8 站/FUN_6f2e9e70 5 站/FUN_6f2e67f0 站英雄像三槽建造体 3 站/FUN_6f2efb20 玩家行渲染体 2 站/FUN_6f2e6520 SetScreen 2 站/FUN_6f2c2d10 三层 3 站 等）＋"
         "音频/资产带（0x6f31..0x6f3c）宿主 ≥40（FUN_6f397660 8 站/FUN_6f355a20 7 站/FUN_6f384770·6f384ed0 各 5 站 等）＋尾带（0x6f64cfa0/6f6c5420/6f703c30/6f703d00/6f766bc0）5 宿主。")
L.append("- 既档 join＝e0124『callers 118 处』五名全命中（音频 FUN_6f33b540/CGlueMgr 构造尾 FUN_6f2e50d0〔站 0x6f2e50f9·尾调 NONE 形〕/三层 FUN_6f2c2d10/SetScreen FUN_6f2e6520 等）＋e0340 站体面既档宿主（FUN_6f2b52a0/FUN_6f2e67f0/FUN_6f2efb20）全 join。")
L.append("- E9 五站＝种族组名尾跳块（mov edx,<种族串>/pop esi/jmp 324ad0·Human/Orc/NightElf/Undead/Demon）＝R450 既档·宿主＝分发器 0x6f3255d0 尾调链（裸尾调无序言＝NONE 形）。")
L.append("")
L.append("[FUN_6f0a62a0 caller 全谱逐宿主（R442③ 闭合）]")
L.append("- 普查＝E8 85 站·零 E9＝85 站。宿主回溯＝38 宿主＋NONE 3 站（0x6f29c2b3/0x6f3c0ffd/0x6f3c1119 打包区裸尾调）。")
L.append("- 域带分布＝文本帧/CTextFrame 带（0x6f0932b0）＋glue 屏带（0x6f28..0x6f2f：FUN_6f294610 7 站/FUN_6f2e7180 6 站/FUN_6f2e9b90 6 站/FUN_6f2efb20 5 站/FUN_6f2e9e70 5 站 等）＋对局带（0x6f37f380/0x6f39ca70/0x6f39ed80/0x6f3bf490/0x6f3c1f10）＝三段。")
L.append("- 既档 join＝e0340 站体面（FUN_6f2efb20 5 站/FUN_6f2e9e70 5 站）＋e0294 产串体链（FUN_6f2a2540 无——6f2a2540 未在本普查＝022250/022160 走 324ad0 内 CustomSkin 段·非直调）零虚报。")
L.append("")
L.append("[NONE 站（打包区裸尾调·两函数合计 18 站）]")
L.append("- 324ad0 15 站＝{种族尾跳块 5 站（R450 既档·宿主＝分发器尾调链）/0x6f2e50f9（CGlueMgr 构造尾·e0147 既档 join）/0x6f323300/0x6f336d31/0x6f367196/0x6f3ac059/0x6f3c0fe1/0x6f3c0ff5/0x6f3c10fd/0x6f3c1111/0x6f3fb048}；")
L.append("- 6f0a62a0 3 站＝{0x6f29c2b3/0x6f3c0ffd/0x6f3c1119}＝零桥回溯上限如实登记（宿主不猜·机器反汇编线性解码无 55 8B EC 可达序言）。")
L.append("")
L.append("[新沿留（按需）]")
L.append("- 18 NONE 站逐站反汇编向上文段归属（打包区裸尾调·宿主不猜）＝按需；宿主逐个业务名＝音频/资产域窗按需。")
L.append("")
L.append("探针 %d 断言：%d PASS / %d FAIL" % (len(results), npass, nfail))

summary = "\n".join(L) + "\n"
sbytes = summary.encode("utf-8")
print("summary sha256", hashlib.sha256(sbytes).hexdigest())
if "--write" in sys.argv:
    open(SUMMARY, "wb").write(sbytes)
    print("summary written:", SUMMARY, len(sbytes), "bytes")
sys.exit(0 if nfail == 0 else 1)
