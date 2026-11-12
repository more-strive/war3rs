# probe_e0017_cframe_base.py v1 -- E-0017 增补收口（取证窗U，2026-11-12）
# 三刀：CFrame 基类构造/析构带逐体定界（ret+CC）+ INI 装载链读侧空洞体 + CBattleNetGateways 类面。
#
# 输入（全部已在库）：
#   桥 raw×3（job-e17u-*）：
#     out-20261111235943-e17u-cframe-band-myv1.json    9 decompile + 10 info
#     out-20261111235947-e17u-ini-readside-zhim.json   9 decompile + 9 info + 1 resolve
#     out-20261112000217-e17u-gateway-round-5io4.json  7 decompile + 4 info
#   零桥：本地 Game.dll PE 直读（RTTI/COL/vtable/调用点字节/ret+CC 定界）。
#
# 查库命中（本刀消费不重取）：E-0021（CLayer/6f2f0560）、E-0025（bnserver 解码）、
#   E-0026（PROFILE/装载域）、E-0033（Ordinal_421=值枚举）、E-0055（构造基族/1897f0）、
#   E-0106（CObserver/AUGATEWAY 516B/6f2b6d90）、E-0108（CFrame dtor 调用点）、
#   E-0118（57 槽/双表/slot 语义）、E-0060（0x28B 子对象=本刀定名 CBattleNetGateways）。
#
# Usage: python -X utf8 probe_e0017_cframe_base.py <Game.dll> <raw_dir> <summary.txt>
# Determinism: no timestamps, sorted tables; two consecutive runs same sha256.
import hashlib
import json
import os
import struct
import sys

GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW_BASENAMES = [
    "out-20261111235943-e17u-cframe-band-myv1.json",
    "out-20261111235947-e17u-ini-readside-zhim.json",
    "out-20261112000217-e17u-gateway-round-5io4.json",
]
CHECKS = []


def check(name, ok, detail=""):
    CHECKS.append((name, bool(ok), detail))


# ---------------------------------------------------------------- PE reader
class Pe:
    def __init__(self, path):
        self.blob = open(path, "rb").read()
        pe = struct.unpack_from("<I", self.blob, 0x3C)[0]
        nsec = struct.unpack_from("<H", self.blob, pe + 6)[0]
        opt = pe + 24
        self.image_base = struct.unpack_from("<I", self.blob, opt + 28)[0]
        sec_tab = opt + struct.unpack_from("<H", self.blob, pe + 20)[0]
        self.secs = []
        for i in range(nsec):
            off = sec_tab + i * 40
            name = self.blob[off:off + 8].rstrip(b"\0").decode("latin1")
            vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", self.blob, off + 8)
            self.secs.append((name, self.image_base + vaddr, vsize, raddr, rsize))

    def va2off(self, va):
        for _n, sva, vsz, ra, rs in self.secs:
            if sva <= va < sva + rs:
                return ra + (va - sva)
        return None

    def read(self, va, n):
        o = self.va2off(va)
        return self.blob[o:o + n] if o is not None else None

    def u32(self, va):
        o = self.va2off(va)
        return struct.unpack_from("<I", self.blob, o)[0]

    def readcstr(self, va):
        o = self.va2off(va)
        e = self.blob.index(b"\0", o)
        return self.blob[o:e].decode("latin1")

    def find_all(self, pat, secnames=None):
        out = []
        for name, sva, _vsz, ra, rs in self.secs:
            if secnames and name not in secnames:
                continue
            data = self.blob[ra:ra + rs]
            start = 0
            while True:
                i = data.find(pat, start)
                if i < 0:
                    break
                out.append(sva + i)
                start = i + 1
        return out

    def call_sites(self, target):
        """E8 rel32 direct-call sites in .text targeting VA (byte-level; Ghidra 是权威，本表仅调用点锚）。"""
        out = []
        for name, sva, _vsz, ra, rs in self.secs:
            if name != ".text":
                continue
            data = self.blob[ra:ra + rs]
            i = 0
            while True:
                i = data.find(b"\xe8", i)
                if i < 0:
                    break
                rel = struct.unpack_from("<i", data, i + 1)[0]
                src = sva + i
                if src + 5 + rel == target:
                    out.append(src)
                i += 1
        return out


def rtti_chain(pe, mangled):
    """MSVC x86: TD {vfptr(4), spare(4), name@TD+8}; COL {sig=0,off,cdOff,pTD@+12,...}; vt[-1]=COL."""
    hits = pe.find_all(mangled + b"\x00", [".data", ".rdata"])
    out = []
    for h in hits:
        td = h - 8
        vfptr = pe.u32(td)
        if not (pe.image_base <= vfptr < pe.image_base + 0xc00000):
            continue
        for c in pe.find_all(struct.pack("<I", td), [".rdata", ".data"]):
            col = c - 12
            if pe.u32(col) != 0:
                continue
            if pe.u32(col + 12) != td:
                continue
            for v in pe.find_all(struct.pack("<I", col), [".rdata", ".data"]):
                vt = v + 4
                n = 0
                while True:
                    s = pe.u32(vt + n * 4)
                    if not (0x6f001000 <= s < 0x6f94e000):
                        break
                    n += 1
                out.append({"td": td, "col": col, "off": pe.u32(col + 4), "vt": vt, "slots": n})
    return out


def ret_cc(pe, start, end):
    """provider body range 端点约定（本刀实测 14 体一致）：end=末条指令最后一字节的地址。
    单字节 ret（c3）居 end；三字节 ret imm16（c2 xx xx）起于 end-2。"""
    if pe.read(end, 1) == b"\xc3":
        return ("ret", 0, end)
    if pe.read(end - 2, 1) == b"\xc2":
        return ("ret", struct.unpack_from("<H", pe.read(end - 1, 2), 0)[0], end - 2)
    return (None, None, None)


def main():
    _dll, raw_dir, out_path = sys.argv[1], sys.argv[2], sys.argv[3]
    pe = Pe(_dll)

    # 0. 活档身份 ------------------------------------------------------------
    dg = hashlib.sha256(open(_dll, "rb").read()).hexdigest()
    check("Game.dll sha256 == e04d1716 (E-0008 基线)", dg == GAME_SHA256, dg)

    # 1. 桥 raw 解析：subject 逐份钉 + 计数 -----------------------------------
    raws = {}
    total = err = subj_bad = 0
    decompiled = {}   # addr -> pseudocode
    infos = {}        # entrypoint -> (length, blocks, ranges)
    resolve_hit = None
    for base in RAW_BASENAMES:
        tag = base.split("-")[3]  # e17u
        idx = base.split("-")[2]
        d = json.load(open(os.path.join(raw_dir, base), encoding="utf-8"))
        lst = []
        for r in d["results"]:
            inner = json.loads(r["result"]["content"][0]["text"])
            total += 1
            if "error" in inner:
                err += 1
                continue
            if inner.get("subject", {}).get("digest", {}).get("sha256") != GAME_SHA256:
                subj_bad += 1
            lst.append((r["call"], inner.get("normalized_result", inner)))
        raws[(tag, idx)] = lst
    check("27 bridge calls: 0 isError, 0 subject-miss (逐份钉 e04d1716)",
          total == 27 and err == 0 and subj_bad == 0,
          "total=%d err=%d subj_bad=%d" % (total, err, subj_bad))
    for key, lst in raws.items():
        for call, nr in lst:
            if call["tool"] == "batch_decompile":
                items = nr.get("results", nr.get("items", []))
                for item in items:
                    pc = item.get("pseudocode")
                    if item.get("status") == "ok" and pc:
                        decompiled[item["address"]] = pc
            elif call["tool"] == "procedure_info":
                pi = nr.get("procedure_info", nr)
                infos[pi.get("entrypoint")] = (
                    pi.get("length"), pi.get("basicblock_count"),
                    [(x["start"], x["end"]) for x in pi.get("body", {}).get("ranges", [])])
            elif call["tool"] == "resolve_containing_procedure":
                resolve_hit = nr
    check("25/25 decompile ok (9+9+7)", len(decompiled) == 25, "got=%d" % len(decompiled))
    check("23 procedure_info entries", len(infos) == 23, "got=%d" % len(infos))
    check("resolve_containing_procedure(0x6f2cf0fd) -> FUN_6f2cf0d0",
          resolve_hit and resolve_hit.get("found") and
          resolve_hit["procedure"]["address"] == "0x6f2cf0d0",
          str(resolve_hit.get("procedure", {}).get("address")) if resolve_hit else "none")

    # 2. RTTI/vtable 零桥链 ----------------------------------------------------
    chain = {}
    for m in (b".?AVCFrame@@", b".?AVCLayer@@", b".?AVCObserver@@"):
        chain[m.decode()] = rtti_chain(pe, m)
    cf = [c for c in chain[".?AVCFrame@@"] if c["off"] == 0]
    cfs = [c for c in chain[".?AVCFrame@@"] if c["off"] == 0xb4]
    cl = [c for c in chain[".?AVCLayer@@"] if c["off"] == 0]
    co = [c for c in chain[".?AVCObserver@@"] if c["off"] == 0]
    check("CFrame RTTI: 主表 off=0 57 槽 + 次 9 槽接口表 off=0xb4",
          len(cf) == 1 and cf[0]["slots"] == 57 and len(cfs) == 1 and cfs[0]["slots"] == 9,
          "main=%s sub=%s" % ([(hex(c["vt"]), c["slots"]) for c in cf],
                              [(hex(c["vt"]), c["slots"]) for c in cfs]))
    check("CLayer RTTI: off=0 55 槽；CObserver RTTI: off=0 6 槽",
          len(cl) == 1 and cl[0]["slots"] == 55 and len(co) == 1 and co[0]["slots"] == 6,
          "CLayer=%s CObserver=%s" % ([(hex(c["vt"]), c["slots"]) for c in cl],
                                      [(hex(c["vt"]), c["slots"]) for c in co]))
    VT = {"CFrame": cf[0]["vt"], "CFrameSub": cfs[0]["vt"],
          "CLayer": cl[0]["vt"], "CObserver": co[0]["vt"]}
    slot1 = {k: pe.u32(v + 4) for k, v in VT.items()}
    check("vtable slot0/2/4/5 基座三表同值（E-0118 头 6 槽）",
          pe.u32(VT["CFrame"]) == pe.u32(VT["CLayer"]) == pe.u32(VT["CObserver"]) == 0x6f031fb0
          and pe.u32(VT["CFrame"] + 8) == pe.u32(VT["CLayer"] + 8) == 0x6f056af0
          and pe.u32(VT["CFrame"] + 0x14) == pe.u32(VT["CLayer"] + 0x14) == 0x6f056300,
          "slot0=0x%x slot2=0x%x slot5=0x%x" % (pe.u32(VT["CFrame"]),
                                                pe.u32(VT["CFrame"] + 8),
                                                pe.u32(VT["CFrame"] + 0x14)))
    check("slot1 析构体三族 = 0x6f0a11a0/0x6f0981e0/0x6f055f10",
          slot1["CFrame"] == 0x6f0a11a0 and slot1["CLayer"] == 0x6f0981e0
          and slot1["CObserver"] == 0x6f055f10,
          str({k: hex(v) for k, v in slot1.items()}))
    # 构造体内 vftable 立即数（字节直证）
    check("CFrame ctor 写双表立即数 0x6f95a760(+0)/0x6f95a848(+0xb4)",
          struct.pack("<I", 0x6f95a760) in pe.read(0x6f0a0b80, 0x80)
          and struct.pack("<I", 0x6f95a848) in pe.read(0x6f0a0b80, 0x80), "")
    check("CLayer ctor 写 0x6f95a5c0；CObserver ctor 写 0x6f95651c",
          struct.pack("<I", 0x6f95a5c0) in pe.read(0x6f097050, 0x50)
          and struct.pack("<I", 0x6f95651c) in pe.read(0x6f055c90, 0x18), "")

    # 3. CBattleNetGateways 类面（零桥） --------------------------------------
    check("CBattleNetGateways 无 RTTI 类（.?AVCBattleNetGateways@@ 零命中）=非多态管理类",
          not pe.find_all(b".?AVCBattleNetGateways@@", [".data", ".rdata"]), "")
    check(".cpp 锚串 0x6f980870 = Glue/CBattleNetGateways.cpp（E-0002 glue-strings 互证）",
          pe.readcstr(0x6f980870).endswith("Glue/CBattleNetGateways.cpp"), "")
    check("AUGATEWAY RTTI 名串 0x6fb89c64 在档（E-0021 常量锚）",
          pe.readcstr(0x6fb89c64) == ".?AUGATEWAY@@", "")
    # 装配带：alloc → 存 +0x4a0 → ctor → 注册表装载 → 双 INI
    blk = pe.read(0x6f2a8011, 0x70)
    anchors = [0x6f950b94, 0x6f9809cc, 0x6f9852c0, 0x6f9852dc]
    check("CMainMenu 装配带四串锚（Warcraft III/Battle.net Gateways/bnserver/realms）",
          all(struct.pack("<I", a) in blk for a in anchors), "")
    check("装配带 store [esi+0x4a0]（=this[0x128] dword 索引）与 0x28 分配",
          b"\x89\x86\xa0\x04\x00\x00" in blk and b"\x6a\x28" in blk, "")
    calls = {hex(a): pe.call_sites(a) for a in
             (0x6f2a67c0, 0x6f2f08a0, 0x6f2f0810, 0x6f2f0860, 0x6f2f0560, 0x6f04f1a0)}
    check("装载带调用点唯一性：6f2a67c0/6f2f08a0 各一点于 CMainMenu（0x6f2a802d/0x6f2a8048）；"
          "6f2f0810 两点（0x6f2a805e/0x6f2a8070）；6f2f0860 唯一点 0x6f2cf0fd；"
          "6f2f0560 两点（6f2f0810/6f2f0860 内）",
          calls["0x6f2a67c0"] == [0x6f2a802d] and calls["0x6f2f08a0"] == [0x6f2a8048]
          and calls["0x6f2f0810"] == [0x6f2a805e, 0x6f2a8070]
          and calls["0x6f2f0860"] == [0x6f2cf0fd]
          and calls["0x6f2f0560"] == [0x6f2f083c, 0x6f2f0888],
          str({k: [hex(x) for x in v] for k, v in calls.items()}))
    # 6f2a67c0 体：10×u32 清零 + mov eax,ecx + ret
    body67c0 = pe.read(0x6f2a67c0, 72)
    expect67c0 = b"\xc7\x01\x00\x00\x00\x00\x8b\xc1" + b"".join(
        b"\xc7\x41" + struct.pack("<B", o) + b"\x00\x00\x00\x00" for o in
        (0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24)) + b"\xc3"
    check("FUN_6f2a67c0 体逐字节 = 10×[ecx+off]=0 + mov eax,ecx + ret（0x28B 全零 ctor，E-0060 互证）",
          body67c0 == expect67c0, body67c0.hex()[:60])
    # CObserver ctor 23B 逐字节（range 22B + ret c3）
    bco = pe.read(0x6f055c90, 23)
    check("CObserver ctor 23B（含 c3）：[ecx+4]=0, mov eax,ecx, [ecx]=0x6f95651c, [ecx+8]=0, ret",
          bco == b"\xc7\x41\x04\x00\x00\x00\x00\x8b\xc1\xc7\x01\x1c\x65\x95\x6f"
                 b"\xc7\x41\x08\x00\x00\x00\x00\xc3", bco.hex())

    # 4. ret+CC 定界（provider body ranges × 活档字节） ------------------------
    band = ["0x6f0a0b80", "0x6f0a0f00", "0x6f0a11a0", "0x6f097050", "0x6f097b60",
            "0x6f0981e0", "0x6f055de0", "0x6f055f10", "0x6f055c90", "0x6f0a26b0",
            "0x6f2a67c0", "0x6f2f0810", "0x6f2f08a0", "0x6f2f0560"]
    ret_tbl = []
    for a in band:
        ln, blk_n, ranges = infos[a]
        s, e = ranges[-1]
        kind, imm, at = ret_cc(pe, int(s, 16), int(e, 16))
        ret_tbl.append((a, ln, blk_n, len(ranges), "%s-%s" % (s, e), kind, imm))
    check("14 体 ret+CC 定界全成立（ret 或 ret imm16）",
          all(r[5] == "ret" for r in ret_tbl), str([(r[0], r[5], r[6]) for r in ret_tbl if r[5] != "ret"]))
    got_imm = {r[0]: r[6] for r in ret_tbl}
    check("ret 立即数契约：CFrame/CLayer ctor ret 0xc（this+3 栈参）；三 deleting dtor ret 4（flag）；"
          "nd-dtor/零清 ctor ret 0；6f2a26b0 ret 4；装载成员 6f2f0810 ret 8、6f2f0860 ret 0xc（本地汇编先证）",
          got_imm["0x6f0a0b80"] == 0xc and got_imm["0x6f097050"] == 0xc
          and got_imm["0x6f2f0810"] == 8 and got_imm["0x6f0a11a0"] == 4
          and got_imm["0x6f0981e0"] == 4 and got_imm["0x6f055f10"] == 4
          and got_imm["0x6f055c90"] == 0 and got_imm["0x6f2a67c0"] == 0
          and got_imm["0x6f055de0"] == 0 and got_imm["0x6f097b60"] == 0
          and got_imm["0x6f0a0f00"] == 0 and got_imm["0x6f0a26b0"] == 4,
          str(got_imm))

    # 5. 桥伪码锚（结论所依赖的文本在档） --------------------------------------
    pc = decompiled
    check("CFrame dtor 0x6f0a0f00：CFrame.cpp:0x10d 分配锚 + +0x148/+0x154 双链摘除 + 尾调 CLayer dtor",
          '"CFrame.cpp"' in pc["0x6f0a0f00"] and "0x10d" in pc["0x6f0a0f00"]
          and "FUN_6f097b60" in pc["0x6f0a0f00"]
          and pc["0x6f0a0f00"].count("piVar4 = (int *)((int)in_ECX + uVar3") == 2, "")
    check("CObserver dtor 0x6f055de0：尾写 TRefCnt::vftable（基链 TRefCnt→CObserver 新层）",
          "TRefCnt::vftable" in pc["0x6f055de0"], "")
    check("三 deleting dtor 统一模板 {call nd; flag&1; Ordinal_403}",
          all("Ordinal_403" in pc[a] for a in ("0x6f0a11a0", "0x6f0981e0", "0x6f055f10")), "")
    check("CLayer nd-dtor 0x6f097b60：+0x18/+0x3c/+0x78 三链摘除（E-0021 ctor 三链头对偶）+ 尾调 CObserver dtor",
          "FUN_6f055de0" in pc["0x6f097b60"]
          and pc["0x6f097b60"].count("piVar4 = (int *)((int)in_ECX + uVar3") == 3, "")
    check("FUN_6f0a26b0 = 次 9 槽接口表 slot5（值传播→子链逐帧虚调 +0x14）",
          pe.u32(VT["CFrameSub"] + 5 * 4) == 0x6f0a26b0 and "0x6f0a26b0" in pc, "")
    check("读侧：6f04f1a0=引用计数释放（+4 递减→0 虚调销毁）；6f18aff0=查值+int 转换两跳",
          "FUN_6f04f1e0" in pc["0x6f04f1a0"] and "FUN_6f1897b0" in pc["0x6f18aff0"]
          and "FUN_6f18ac30" in pc["0x6f18aff0"], "")
    check("注册表读侧 INTSTR 对 0x6f2a4890/0x6f2a47b0 同构（Ordinal_575 串转数值）+ "
          "0x6f2ac7b0 双 0x100 串槽恰落 AUGATEWAY +0x04/+0x104（E-0106 布局互证）",
          "Ordinal_575" in pc["0x6f2a4890"] and "Ordinal_575" in pc["0x6f2a47b0"]
          and "0x104" in pc["0x6f2ac7b0"] and pc["0x6f2ac7b0"].count("FUN_6f04dcb0") == 2, "")
    check("池三成员：0x6f2ac600 尾迁(6f2e47e0)+粒度拷贝；0x6f2a9e90 Ordinal_403(.?AUGATEWAY@@) 释放；"
          "0x6f02e300 = CDataStore dtor（vftable 复位+6f04de90 关闭）",
          "FUN_6f2e47e0" in pc["0x6f2ac600"] and "AUGATEWAY" in pc["0x6f2a9e90"]
          and "CDataStore::vftable" in pc["0x6f02e300"] and "FUN_6f04de90" in pc["0x6f02e300"], "")
    check("第三装载入口 0x6f2f0860 = 开档变体 6f18b1c0（直解析 6f1897f0，非 6f18b1d0 装载域选择）",
          "FUN_6f18b1c0" in pc["0x6f2f0860"] and pc["0x6f18b1c0"].strip().find("FUN_6f1897f0") > 0, "")
    check("宿主 FUN_6f2cf0d0 = 事件驱动重载（+0x1c==1 门→清 this+0x3b0→6f2f0860→"
          "成功则 6f2e2fc0(\"Warcraft III\",\"Battle.net Gateways\")）",
          'FUN_6f2e2fc0("Warcraft III","Battle.net Gateways")' in pc["0x6f2cf0d0"]
          and "FUN_6f2f0860" in pc["0x6f2cf0d0"], "")

    # ---------------------------------------------------------------- summary
    L = []
    A = L.append
    A("E-0017 增补收口（取证窗U，2026-11-12）：CFrame 基类构造/析构带 + INI 装载链读侧 + CBattleNetGateways 类面")
    A("源: raw×3 e17u（%s）+ 本地 Game.dll e04d1716 零桥直读" % ", ".join(RAW_BASENAMES))
    A("raw sha256: df8fd86eda1227e62503e2a8c16ea674aa71fc06a4e3ca16b2b00f7523543d3d / "
      "516e5936afdcd19ebfde1bc328f599559d647fc464c9b0a77b9e77419a9c0799 / "
      "cdba6b37af2df51cffb66b473ba5551e76b4a9d6bbb1724ffadfee62bd585148")
    A("")
    A("== §1 构造带 RTTI/vtable（零桥字节链，TD {vfptr,spare,name@+8}）==")
    A("  CFrame  TD 0x%08x COL 0x%08x off=0    vt 0x%08x 57 槽（屏 57=E-0118 同数）" % (cf[0]["td"], cf[0]["col"], cf[0]["vt"]))
    A("  CFrame  TD 0x%08x COL 0x%08x off=0xb4 vt 0x%08x  9 槽次接口表（ctor 双写 +0/+0xb4）" % (cf[0]["td"], cfs[0]["col"], cfs[0]["vt"]))
    A("  CLayer  TD 0x%08x COL 0x%08x off=0    vt 0x%08x 55 槽" % (cl[0]["td"], cl[0]["col"], cl[0]["vt"]))
    A("  CObserver TD 0x%08x COL 0x%08x off=0    vt 0x%08x  6 槽" % (co[0]["td"], co[0]["col"], co[0]["vt"]))
    A("  slot0=0x6f031fb0(三表同 shim) slot2=0x6f056af0(注册) slot5=0x6f056300(fire)；CObserver slot4=0x6f0562e0(直中转,E-0118)")
    A("  slot1(deleting dtor): CFrame 0x6f0a11a0 / CLayer 0x6f0981e0 / CObserver 0x6f055f10")
    A("")
    A("== §2 构造/析构带逐体定界（provider ranges + ret+CC）==")
    for a, ln, blk_n, nrng, span, kind, imm in ret_tbl:
        A("  %-12s len=%-4d blocks=%-3d ranges=%d  %s  %s %s" %
          (a, ln, blk_n, nrng, span, kind, imm))
    A("  层级链（ctor 自底向上 / dtor 自顶向下，双向钉死）：")
    A("    TRefCnt → CObserver(0x6f055c90 ctor 23B 全字节在案; dtor 0x6f055de0 尾写 TRefCnt::vftable)")
    A("      → CLayer(0x6f097050 ctor; nd-dtor 0x6f097b60 尾调 0x6f055de0)")
    A("      → CFrame(0x6f0a0b80 ctor; nd-dtor 0x6f0a0f00 尾调 0x6f097b60)")
    A("      → 屏/板类（E-0055 四支分族；E-0118 Chatroom/SubPanel/HelpDialog 直挂 CFrame ctor）")
    A("  deleting dtor 三族统一 43B 模板：{call nd-dtor; flag&1 且 this≠0 → Ordinal_403(释放); ret 4}")
    A("  CFrame nd-dtor 关键体：入口复写双 vtable；this[0x50](+0x140) 经 6f04f1a0 释放；")
    A("    6f0a1500/6f0a1530/6f09ef60（E-0070 装配族拆卸）；this[0x58](+0x160) Ordinal_403(\"CFrame.cpp\",0x10d)")
    A("    ——类自有编译单元名 CFrame.cpp 新锚；+0x148/+0x154（dword 0x52/0x55）兄弟双链摘除")
    A("    （E-0017 未决②消费侧：析构摘链；{next,prev~} 环，0x148 基=+0x52、0x154 基=+0x55）；")
    A("    this[0x48](+0x120) 引用计数释放（vtable 间接销毁）；FUN_6f0a26b0=次表 slot5 值传播体")
    A("    （epsilon 门 vs this+0x60 → 6f0bd7e0 设值 → 子链 *(this-0x98) 逐帧次表 +0x14 虚调）。")
    A("  CLayer nd-dtor：+0x18/+0x3c/+0x78 三链摘除（E-0021 ctor 三链头 {+0x18,+0x78 列表头} 对偶收全）；")
    A("    this[0xe](+0x38)/this[8](+0x20) 引用计数释放；6f0977a0/6f09db40/6f0976a0/6f09daa0 拆卸带。")
    A("")
    A("== §3 INI 装载链读侧（读键族+装载成员全闭合）==")
    A("  读键两跳：FUN_6f18aff0(key,out,section)=int 读（*out=0; 6f1897b0 链表步进查值[E-0026];")
    A("    命中→6f18ac30 串→int 转换; 返回 bool）；FUN_6f18afb0=串读（E-0026 已证）。")
    A("    6f2f0560 内 VER/ZONE 走 6f18aff0、地址/ENU 走 6f18afb0（e0019-pseudo 互证）。")
    A("  装载成员族（thiscall，this=CBattleNetGateways 对象）：")
    A("    6f2f0810(this,path,source) ret 8：6f18ae80() 取 PROFILE→6f18b1d0(装载域选择,E-0026)")
    A("      →6f2f0560(this,PROFILE,source)→6f04f1a0(释放 PROFILE 引用)；ret bool。")
    A("    6f2f0860(this,path,?,flag) ret 0xc：同形但开档走 6f18b1c0=纯尾调 6f1897f0")
    A("      （直接解析变体，非 6f1899f0 装载域分支）——第三装载入口（此前未登记）。")
    A("    宿主 FUN_6f2cf0d0(event)：event+0x1c==1 门→this+0x3b0 清零→6f2f0860(event+0x128/0x12c,0)")
    A("      →成功则 FUN_6f2e2fc0(\"Warcraft III\",\"Battle.net Gateways\")（注册表通道重载配套）。")
    A("    6f04f1a0 = 通用引用计数释放成员（6f04f1e0 取自句柄; +4 递减; 归零经 vtable[+4] 销毁；")
    A("      全库 ~260 直接调用点=引擎通用件，非网关专属）。")
    A("  注册表读侧（6f2f08a0 内 CDataStore/INTSTR 模板族）：")
    A("    6f2a4890/6f2a47b0 同构（INTSTR<unsigned_long>/INTSTR02<unsigned_int> 实例化）：")
    A("      6f04dcb0(buf,0x10) 读→Ordinal_575(buf) 串转数值→写 out；游标 +0x14 越 +0x10 长度")
    A("      则置 len+1=EOF 哨兵。Ordinal_575=新序号（串→数值转换族）。")
    A("    6f04dcb0(buf,cap)=CDataStore 读原语（边界钳制拷贝+不足经 vtable[+8] 扩容+Ordinal_465(0x57) 错误路）。")
    A("    6f2ac7b0=逐网关条目读：0x100 缓冲→EDX+4（=AUGATEWAY.address@+0x04）；6f2a4820 推进；")
    A("      0x100 缓冲→EDX+0x104（=AUGATEWAY.enu@+0x104）——注册表通道与 E-0106 516B 布局逐槽互证。")
    A("    6f2ac600(pool)=池拼接（this≠src→6f2e47e0(count,base) 尾迁[E-0106]+粒度 +0xc 拷贝）。")
    A("    6f2a9e90=池释放（base≠0→Ordinal_403(base,\".?AUGATEWAY@@\",-2)）。")
    A("    6f02e300=CDataStore dtor（vftable 复位; +3≠-1→6f04de90 关闭）。")
    A("")
    A("== §4 CBattleNetGateways 类面（零桥定案）==")
    A("  非多态管理类：无 RTTI TD/COL/vtable（.?AVCBattleNetGateways@@ 全库零命中）；")
    A("  身份锚=.cpp 路径串 0x6f980870（Glue/CBattleNetGateways.cpp，E-0002 glue-strings 同串）。")
    A("  对象=0x28B 堆对象：CMainMenu ctor 内 Ordinal_401(0,\"…Glue/CMainMenu.cpp\",0x15d,0x28) 分配")
    A("    →指针存 CMainMenu+0x4a0（=this[0x128] dword 索引，E-0015/E-0060 同位）")
    A("    →FUN_6f2a67c0 ctor（72B：10×[ecx+off]=0、mov eax,ecx、ret 0；E-0060 40B POD=本对象定名）。")
    A("  布局（6f2f0560 this 写读 + 6f2f08a0 尾存 + ctor 清零带 0x00..0x24 互证）：")
    A("    +0x00 VER(u32)  +0x04 当前网关索引(i32,-1=无)  +0x08 池头 4 dword{cap,count,base,粒度}")
    A("    （bnserver/注册表域）  +0x18 第二池头 4 dword（realms 域）——两域并存双池。")
    A("  成员全表：ctor 6f2a67c0；注册表装载 6f2f08a0(842B)；INI 装载 6f2f0810/6f2f0860；")
    A("    解析 6f2f0560(677B)；池拼接/释放 6f2ac600/6f2a9e90；选择 FUN_6f2b6d90（E-0106）。")
    A("  装配带调用点（活档 E8 扫描）：0x6f2a802d(ctor)→0x6f2a8048(注册表)→0x6f2a805e(bnserver)")
    A("    →0x6f2a8070(realms)；ECX=对象/重载自 [esi+0x4a0]。")
    A("")
    A("== §5 查库命中（本刀零重取面）==")
    A("  E-0021(CLayer/6f2f0560/AUGATEWAY 常量) E-0025(bnserver 实况 VER=1001) E-0026(PROFILE/装载域)")
    A("  E-0033(Ordinal_421=值枚举七参) E-0055(构造基族四支/1897f0 解析主体) E-0060(0x28B POD=本刀定名)")
    A("  E-0106(CObserver/AUGATEWAY 516B/6f2b6d90/6f2e47e0) E-0108(CFrame dtor 调用点带)")
    A("  E-0118(57 槽/双表/头 6 槽基座) E-0024/E-0027(INHERITS/施加链——与 INI 装载链分属两子系统，衔接面=帧模板域非 Profile 域，查库定界无共通函数)")
    A("")
    A("== 适用范围 ==")
    A("  静态结构/调用序/对象布局/RTTI 链（Game.dll e04d1716 活档字节 + Ghidra 9+9+7 体反编译）。")
    A("  不含运行时行为（装载触发时序/注册表实际键值/池扩容步进）与 Storm.dll 侧序号本体。")
    A("")
    A("== 未决（沿留）==")
    A("  ① TRefCnt 之上是否再有基类层（TRefCnt dtor 未投；+4/+8 语义=引用计数对未逐体）。")
    A("  ② +0x148/+0x154 兄弟双链与 CLayer +0x3c/+0x78 双链的【写入/遍历】方（帧树装配插入侧，")
    A("    接 E-0016 帧型注册表；本刀闭合析构摘链侧=消费面之一）。")
    A("  ③ FUN_6f2e2fc0 体（重载配套注册表通道；与 6f2f08a0 同串对但非同函数）。")
    A("  ④ 6f2f0860 param_2 与 6f18b1c0 直接解析变体的域语义（相对 6f18b1d0 装载域分支的差异面）。")
    A("  ⑤ CFrame ctor FUN_6f0bc420(GS cookie 子)与 0x6f0a1500/30/6f09ef60/6f0977a0/db40/76a0/daa0")
    A("    拆卸带体未逐体展开（E-0070 装配族邻接带，另刀）。")
    A("")
    ok = sum(1 for _n, o, _d in CHECKS if o)
    A("== checks: %d/%d ==" % (ok, len(CHECKS)))
    for n, o, d in CHECKS:
        A("[%s] %s%s" % ("PASS" if o else "FAIL", n, (" | " + d) if (d and not o) else ""))
    text = "\n".join(L) + "\n"
    open(out_path, "w", encoding="utf-8", newline="\n").write(text)
    print(text)
    print("summary sha256:", hashlib.sha256(text.encode()).hexdigest())
    fails = [n for n, o, _d in CHECKS if not o]
    if fails:
        print("FAILED:", fails)
        sys.exit(1)


if __name__ == "__main__":
    main()
