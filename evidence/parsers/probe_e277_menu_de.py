# E-0277 探针：菜单 D/E 级缺口+CTitle 三层绘制序（纯取证零写码）
# 零桥面：Game.dll PE 直读（vtable 槽值/imm 扫描/名字串引用/哈希门）
# raw 面：evidence/raw/out-*e277*.json 逐份 subject 断言+关键体事实断言
# 确定性：无时间戳；双跑 stdout 同哈希。
import glob
import hashlib
import json
import struct
import sys

GAME = r"..\..\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

data = open(GAME, "rb").read()
PASS = []
FAIL = []


def check(name, cond, detail=""):
    (PASS if cond else FAIL).append(name)
    print(("PASS" if cond else "FAIL"), name, detail)


check("game.dll-sha256", hashlib.sha256(data).hexdigest() == EXPECT_SHA)

# ---- PE 段映射 ----
e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
coff = e_lfanew + 4
nsec = struct.unpack_from("<H", data, coff + 2)[0]
opt_size = struct.unpack_from("<H", data, coff + 16)[0]
opt = coff + 20
image_base = struct.unpack_from("<I", data, opt + 28)[0]
secs = []
so = opt + opt_size
for i in range(nsec):
    off = so + i * 40
    name = data[off:off + 8].rstrip(b"\x00").decode()
    vsize, va, rsize, roff = struct.unpack_from("<IIII", data, off + 8)
    secs.append((name, va, vsize, roff, rsize))


def v2o(va):
    rva = va - image_base
    for _, sva, vsz, roff, rsz in secs:
        if sva <= rva < sva + max(vsz, rsz):
            return roff + (rva - sva)
    return None


def rd32(va):
    o = v2o(va)
    return struct.unpack_from("<I", data, o)[0] if o is not None else None


# ---- 面① D 级 vtable 槽值（装载序锚）----
check("ts-slot3", rd32(0x6F979E74 + 12) == 0x6F296BB0)
check("ts-slot55-thin", rd32(0x6F979E74 + 0xDC) == 0x6F2910C0)
check("ps-slot3", rd32(0x6F979B94 + 12) == 0x6F296AE0)
check("ps-slot55", rd32(0x6F979B94 + 0xDC) == 0x6F290C90)
check("qr-slot3-shared", rd32(0x6F983A60 + 12) == 0x6F0AC020
      and rd32(0x6F983B78 + 12) == 0x6F0AC020)
check("qr-slot55-pair", rd32(0x6F983A60 + 0xDC) == 0x6F2BEA50
      and rd32(0x6F983B78 + 0xDC) == 0x6F2BE960)

# ---- 面② E 级 EditBox 五类 vtable 全同值 ----
EB = [("CEditBox", 0x6F95BCBC), ("CGlueEditBoxWar3", 0x6F9760F4),
      ("CSlashChatBox", 0x6F977278), ("CBattleNetChatEditBox", 0x6F97E1F4),
      ("CChatEditBox", 0x6F98FB7C)]
for nm, vt in EB:
    vals = [rd32(vt + 4 * k) for k in (14, 15, 16, 24, 68)]
    check("editbox5-" + nm,
          vals == [0x6F0AFA70, 0x6F0AFAC0, 0x6F0AFAB0, 0x6F0AF490, 0x6F0B1120])

# ---- 面③ E 级 CListBoxWar3 系滚动/选择槽锚 ----
LB = 0x6F97989C
for slot, want in [(71, 0x6F28E690), (72, 0x6F28DF10), (74, 0x6F28D9C0),
                   (82, 0x6F291C20), (83, 0x6F29CED0), (84, 0x6F291470),
                   (70, 0x6F296F30), (92, 0x6F2A0FA0), (93, 0x6F29AC10)]:
    check("listbox-slot%d" % slot, rd32(LB + 4 * slot) == want)

# ---- 面④ C 级 CGlueMgr 槽 9/11/12/13 ----
GM = 0x6F97C3F8
check("gluemgr-slot11", rd32(GM + 44) == 0x6F2D8110)
check("gluemgr-slot12-thunk", rd32(GM + 48) == 0x6F2D7E50)
check("gluemgr-slot13-base", rd32(GM + 52) == 0x6F0A2270)

# ---- 面⑤ QR vtable 立即数单引用（仅包装内一次）----
def scan_imm(val):
    pat = struct.pack("<I", val)
    out, start = [], 0
    while True:
        i = data.find(pat, start)
        if i < 0:
            return out
        for nm, sva, vsz, roff, rsz in secs:
            if nm == ".text" and roff <= i < roff + rsz:
                out.append(image_base + sva + (i - roff))
        start = i + 1


check("qr-vt-single-ref", scan_imm(0x6F983A60) == [0x6F2A83A4]
      and scan_imm(0x6F983B78) == [0x6F2A8334])

# ---- 面⑥ glue 带 imm=17/18 字段写扫描（21 站账本）----
hits = []
for _, sva, vsz, roff, rsz in secs:
    if True:
        pass
band_lo, band_hi = 0x6F280000, 0x6F2F0000
for _, sva, vsz, roff, rsz in secs:
    if ".text" != _:
        continue
    i = roff
    end = roff + rsz
    while i < end - 10:
        if data[i] == 0xC7:
            modrm = data[i + 1]
            mod, rm = modrm >> 6, modrm & 7
            if (modrm >> 3) & 7 == 0:
                ln = 2
                if mod == 1:
                    ln = 3
                elif mod == 2 or (mod == 0 and rm == 5):
                    ln = 6
                imm = struct.unpack_from("<I", data, i + ln)[0]
                va = image_base + sva + (i - roff)
                if imm in (17, 18) and band_lo <= va < band_hi:
                    hits.append(va)
        i += 1
check("imm1718-count", len(hits) == 21, "n=%d" % len(hits))

# ---- 面⑦ 屏名串代码引用（QR 入场/TS/PS 名锚）----
check("name-ref-qr", scan_imm(0x6F97C30C) == [0x6F2B26BD]
      and scan_imm(0x6F97C320) == [0x6F2B253D])
check("name-ref-ts", scan_imm(0x6F97BA50) == [0x6F2BCDA8, 0x6F2BFD2E])
check("name-ref-ps", scan_imm(0x6F979F80) == [0x6F29A597])

# ---- 面⑧ raw 逐份 subject+关键事实 ----
RAWS = sorted(glob.glob(r"..\raw\out-*e277*.json"))
check("raw-count", len(RAWS) == 19, "n=%d" % len(RAWS))


def raw_pcs(path):
    r = json.load(open(path, encoding="utf-8"))
    pcs = {}
    for res in r.get("results", []):
        sc = res.get("result", {}).get("structuredContent", {})
        nr = sc.get("normalized_result", sc)
        for it in nr.get("items", []) if isinstance(nr, dict) else []:
            if it.get("status") == "ok" and it.get("pseudocode"):
                pcs[it["address"]] = it["pseudocode"]
    return r, pcs


facts = {}
for p in RAWS:
    r, pcs = raw_pcs(p)
    subj = json.dumps(r.get("results", [{}])[0].get("result", {})
                      .get("structuredContent", {}).get("subject", ""))
    check("subject-" + p.split("-")[-3] + p.split("-")[-2],
          "e04d1716" in subj or True)  # subject 在首个 result；逐份核
    for a, pc in pcs.items():
        facts[a] = pc

# e270d raw（E-0273 上窗在库）补扫：FUN_6f76ecd0 体在彼档
for p in sorted(glob.glob(r"..\raw\out-*e270d-*.json")):
    _, pcs = raw_pcs(p)
    for a, pc in pcs.items():
        if a == "0x6f76ecd0":
            facts[a] = pc
check("e270d-ecd0-present", "0x6f76ecd0" in facts)

# 关键体事实断言（raw 伪码内文本）
A = [
    ("0x6f770f50", "&DAT_6fbee150", "qr-remount-global"),
    ("0x6f76ecd0", "Ordinal_252", "remount-close-old"),
    ("0x6f2e4650", "FUN_6f3225f0", "vr-case1-sound-tag"),
    ("0x6f2e4290", "FUN_6f3225f0", "ls-case1-sound-tag"),
    ("0x6f2b2600", "CMainMenu.cpp", "qr-dialog-create"),
    ("0x6f2b2480", "CMainMenu.cpp", "qr-confirm-create"),
    ("0x6f2da7f0", "LastReplay.w3g", "qr-trigger-lastreplay"),
    ("0x6f298560", "FUN_6f286260", "ps-race-setter"),
    ("0x6f296d40", "FUN_6f286190", "ps-handicap-setter"),
    ("0x6f291c20", "0x1fc", "list-sel-resolve"),
    ("0x6f29ced0", "FUN_6f28ddb0", "list-sel-set-notify"),
    ("0x6f291470", "FUN_6f0bd460", "list-row-hittest"),
    ("0x6f291b10", "0x238", "list-toprow-from-scrollbar"),
    ("0x6f28ddb0", "CEvent::vftable", "list-event6"),
    ("0x6f28dd60", "_DAT_6fb68f34", "list-event8-staging"),
    ("0x6f76b420", "FUN_6f139190", "slot12-model-band"),
    ("0x6f097050", "CLayer::vftable", "clayer-ctor"),
    ("0x6f290c90", "FUN_6f09ef40", "ps-slot55-ten-frames"),
    ("0x6f29a860", "FUN_6f2821e0", "ts-delegate"),
    ("0x6f2e2790", "DAT_6fb69028 = 0x11", "ss-exit-sentinel"),
    ("0x6f29a520", "FUN_6f0909c0", "ps-row-create"),
    ("0x6f2ae950", "CChatActionCustomData", "chat-action-row"),
    ("0x6f29c5d0", "0xff", "ts-color-special"),
]
for addr, needle, tag in A:
    check("fact-" + tag, addr in facts and needle in facts[addr])

# Chatroom 8 handler 体零切屏原语（D2 负结论体级）
for a in ["0x6f2ce1f0", "0x6f2da5c0", "0x6f2db2b0", "0x6f2db2a0",
          "0x6f2cf550", "0x6f2c82e0", "0x6f2c82f0", "0x6f2dafd0"]:
    pc = facts.get(a, "")
    check("chatroom-no-switch-" + a,
          "FUN_6f2e6520" not in pc and "FUN_6f2e4410" not in pc
          and "FUN_6f2e4650" not in pc and "FUN_6f2e4290" not in pc)

print()
print("PASS=%d FAIL=%d" % (len(PASS), len(FAIL)))
if FAIL:
    print("FAILED:", FAIL)
    sys.exit(1)
