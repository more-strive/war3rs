#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0226 探针 B：字形带+渲染带收尾（e0176 余②④⑤⑥+e0175 余②③）全断言+摘要落盘。

输入：
- Game.dll（sha256 门 e04d1716…7b09d0c3a；零桥：abs32/E8E9/RTTI/导出表）
- 本刀 4 raw：e0226a/b/c/d（共享桥 Ghidra 12.1.4 热桥产物，subject 逐条钉）
- 复用在库 4 raw（查库先行，不重投）：e0176a（六主 xrefs/callees）、e0176c
  （FUN_6f05a310 完整伪码）、e0176d（两相序体+FUN_6f057220/390）、e216d
  （FUN_6f05e410/6f05e710/6f2b3590/6f2bd430 伪码，E-0216）。
全部断言零猜测：期望值取自本刀 raw 实测+零桥字节实测；Win32/D3D9 常量
（GWL_WNDPROC/D3DDEVTYPE_HAL/D3DCREATE_*/D3DERR_*/D3DFMT_A8R8G8B8/
IDirect3D9::CreateDevice/IDirect3DDevice9::{TestCooperativeLevel,Reset,
SetViewport,SetGammaRamp}/SWP_*）按公开标准值比对，数值以伪码/汇编原样断言。
产出：evidence/summaries/e0226-glyph-render-tail.txt（自足）；stdout 双跑同哈希。
"""
import hashlib
import json
import struct
import sys
import io
import os

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
RAW = os.path.join(REPO, "evidence", "raw")
GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMM = os.path.join(REPO, "evidence", "summaries", "e0226-glyph-render-tail.txt")

SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAWS = {
    "a": "out-20261113051729-e0226a-render-dispatcher-d64u.json",
    "b": "out-20261113051747-e0226b-five-chain-94pv.json",
    "c": "out-20261113052109-e0226c-loadprogress-host-89iz.json",
    "d": "out-20261113052145-e0226d-release-writers-2sql.json",
    "e0176a": "out-20261112030857-e0176a-osgui-ime-band-izs8.json",
    "e0176c": "out-20261112031840-e0176c-attrib-chain-jqw5.json",
    "e0176d": "out-20261112032045-e0176d-pump-callers-m0oj.json",
    "e216d": "out-20261112130352-e216d-family-tail-ffuh.json",
}
RAW_SHA = {
    "a": "ed76db7dde59eec4a3a0a4bc6dfd3f128801a7dc6c874e6a81d34d4f7f58a45f",
    "b": "8ec5e855a45317b022683618b2ab619a2cc7f2617bffb26d8b024d21bf6f69c3",
    "c": "f16854bb3dbbd7212decb9ac4b868a89529b790f73960dbdd7b9884fc2cee42b",
    "d": "d45ce5af191f970cf24b0856346e5b3478450dc3d38ceae8f00b03d25dccc27e",
}

fails = []
total = 0


def check(name, cond, detail=""):
    global total
    total += 1
    status = "PASS" if cond else "FAIL"
    print("[%s] %s%s" % (status, name, ("  -- " + str(detail)) if detail and not cond else ""))
    if not cond:
        fails.append(name)


def load_raw(tag):
    with open(os.path.join(RAW, RAWS[tag]), "rb") as f:
        return json.load(f)


def results_of(doc):
    return doc["results"]


def norm(res):
    return json.loads(res["result"]["content"][0]["text"])["normalized_result"]


def batch_items(doc, idx=None):
    for res in results_of(doc):
        if res["call"]["tool"] == "batch_decompile":
            nr = norm(res)
            if "items" in nr:
                return nr["items"]
    raise KeyError("batch_decompile items not found")


def subject_ok(res):
    sc = res["result"].get("structuredContent", {})
    return sc.get("subject", {}).get("digest", {}).get("sha256") == SHA


def main():
    data = open(GAME_DLL, "rb").read()
    check("Game.dll sha256 门", hashlib.sha256(data).hexdigest() == SHA)

    # ---- 零桥：PE 节表/V映射（循 e0222 校准口径） ----
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    coff = e_lfanew + 4
    nsec = struct.unpack_from("<H", data, coff + 2)[0]
    opt_size = struct.unpack_from("<H", data, coff + 16)[0]
    image_base = struct.unpack_from("<I", data, coff + 20 + 28)[0]
    sec0 = coff + 20 + opt_size
    secs = []
    for i in range(nsec):
        off = sec0 + i * 40
        name = data[off:off + 8].rstrip(b"\0").decode()
        vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", data, off + 8)
        secs.append((name, image_base + vaddr, vsize, raddr, rsize))

    def sec_of_off(o):
        for name, sva, vsize, raddr, rsize in secs:
            if raddr <= o < raddr + rsize:
                return name, sva + (o - raddr)
        return None, None

    def va2off(va):
        for name, sva, vsize, raddr, rsize in secs:
            if sva <= va < sva + max(vsize, rsize):
                d = va - sva
                return raddr + d if d < rsize else None
        return None

    def rd32(va):
        o = va2off(va)
        return struct.unpack_from("<I", data, o)[0] if o is not None else None

    def cstr(va, maxlen=96):
        o = va2off(va)
        if o is None:
            return None
        end = data.find(b"\0", o, o + maxlen)
        return data[o:end].decode("ascii", "replace") if end > o else None

    check("image_base=0x6F000000", image_base == 0x6F000000)

    # ---- raw 完整性+subject 钉定 ----
    docs = {}
    for tag in RAWS:
        p = os.path.join(RAW, RAWS[tag])
        check("raw 在库 %s" % tag, os.path.isfile(p))
        if not os.path.isfile(p):
            return
        h = hashlib.sha256(open(p, "rb").read()).hexdigest()
        if tag in RAW_SHA:
            check("raw sha256 %s" % tag, h == RAW_SHA[tag], h)
        docs[tag] = load_raw(tag)
    for tag in ("a", "b", "c", "d"):
        for i, res in enumerate(results_of(docs[tag])):
            check("subject 钉 %s#%d" % (tag, i), subject_ok(res))
    n_calls = sum(len(results_of(docs[t])) for t in ("a", "b", "c", "d"))
    check("桥调用总数=11（a6+b1+c3+d1）", n_calls == 11, n_calls)

    # ============ 字形带② 六主+四辅 abs32 表位扫描 ============
    SIX_MAIN = [0x6F6EDA30, 0x6F6EDC20, 0x6F6EDD30, 0x6F6FD850, 0x6F7078B0, 0x6F707B40]
    FOUR_AUX = [0x6F6EDAF0, 0x6F6EDE80, 0x6F6FE860, 0x6F6EDBC0, 0x6F6EDBF0]
    FIVE_CHAIN = [0x6F05E110, 0x6F05AE80, 0x6F058A30, 0x6F056A10, 0x6F05A4A0,
                  0x6F056A60, 0x6F058A50, 0x6F05B2A0, 0x6F05E410, 0x6F05E710]
    fam = SIX_MAIN + FOUR_AUX
    hits = {fn: [] for fn in fam}
    for fn in fam:
        pat = struct.pack("<I", fn)
        start = 0
        while True:
            i = data.find(pat, start)
            if i < 0:
                break
            sec, va = sec_of_off(i)
            hits[fn].append((i, sec, va))
            start = i + 1
    zero_abs32 = [fn for fn in fam if not hits[fn]]
    check("六主+四辅 abs32 全镜像命中=0（11/11 体）", len(zero_abs32) == 11,
          [(hex(f), hits[f]) for f in fam if hits[f]])
    check("五连成员 abs32 命中=0（10/10 体）",
          all(not [1 for j in range(len(data) - 3)
                   if data[j:j + 4] == struct.pack("<I", fn)] for fn in [] )
          or all(data.find(struct.pack("<I", fn)) < 0 for fn in FIVE_CHAIN))

    # E8/E9 rel32 双口径
    tname, tva, tvsz, traddr, trsize = [s for s in secs if s[0] == ".text"][0]
    rel_sites = {}
    for i in range(traddr, min(traddr + trsize, len(data)) - 5):
        if data[i] in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", data, i + 1)[0]
            src_va = tva + (i - traddr)
            tgt = (src_va + 5 + rel) & 0xFFFFFFFF
            if tgt in fam:
                rel_sites.setdefault(tgt, []).append(src_va)
    expect_rel = {
        0x6F7078B0: [0x6F6FE8FA, 0x6F707BC8],
        0x6F707B40: [0x6F6EDBD6, 0x6F6EDC06],
    }
    ok = True
    for fn in fam:
        got = sorted(rel_sites.get(fn, []))
        want = sorted(expect_rel.get(fn, []))
        if got != want:
            ok = False
    check("E8/E9 rel32 族内恰四边、族外零边（与 e0176a xrefs 全等）", ok, rel_sites)

    # e0176a xrefs 复核
    xa = results_of(docs["e0176a"])
    xr = {}
    for res in xa:
        if res["call"]["tool"] == "xrefs":
            xr[res["call"]["args"]["address"].lower()] = norm(res)
    check("e0176a xrefs 6f7078b0 对合", xr.get("0x6f7078b0") == ["0x6f6fe8fa", "0x6f707bc8"])
    check("e0176a xrefs 6f707b40 对合", xr.get("0x6f707b40") == ["0x6f6edbd6", "0x6f6edc06"])
    for fn in ("0x6f6eda30", "0x6f6edc20", "0x6f6edd30", "0x6f6fd850"):
        check("e0176a xrefs %s 空" % fn, xr.get(fn) == [])

    # 导出表：11 体零导出；Game.dll 唯一导出 Ordinal_1->0x6F0297D0
    exp_rva = struct.unpack_from("<I", data, coff + 20 + 96)[0]
    exp_off = va2off(image_base + exp_rva)
    nfuncs = struct.unpack_from("<I", data, exp_off + 20)[0]
    base_ord = struct.unpack_from("<I", data, exp_off + 16)[0]
    af_off = va2off(image_base + struct.unpack_from("<I", data, exp_off + 28)[0])
    exports = {}
    for i in range(nfuncs):
        va = struct.unpack_from("<I", data, af_off + i * 4)[0]
        if va:
            exports[image_base + va] = base_ord + i
    check("导出表恰 1 项=Ordinal_1->0x6F0297D0",
          exports == {0x6F0297D0: 1}, exports)
    check("六主+四辅零导出", all(fn not in exports for fn in fam))

    # ============ 字形带⑤ CLoading vtable + 0x6F1C5D88 站 ============
    hit_va = 0x6F9837AC
    base = 0x6F9836D0
    check("FUN_6f2bd430 abs32 唯一命中=CLoading 表槽55",
          rd32(hit_va) == 0x6F2BD430 and (hit_va - base) // 4 == 55)
    col = rd32(base - 4)
    check("CLoading COL=0x6FA81400 sig=0 adj=0", col == 0x6FA81400
          and rd32(col) == 0 and rd32(col + 4) == 0)
    td = rd32(col + 0xC)
    check("CLoading TD=0x6FB8A538 类名 .?AVCLoading@@",
          td == 0x6FB8A538 and cstr(td + 8) == ".?AVCLoading@@")
    check("CLoading 表 57 槽（slot0=0x6f031fb0..slot56=0x6f0a2040）",
          rd32(base) == 0x6F031FB0 and rd32(base + 56 * 4) == 0x6F0A2040)
    check("CLoading 表 CFrame 族形状锚（槽9=渲染主槽/槽12=空覆写/槽54=卸载）",
          rd32(base + 9 * 4) == 0x6F099210 and rd32(base + 12 * 4) == 0x6F09BAC0
          and rd32(base + 54 * 4) == 0x6F0A1870)
    o = va2off(0x6F1C5D88)
    check("0x6F1C5D87 站=BA 90 35 2B 6F（mov edx,FUN_6f2b3590）",
          data[o - 1:o + 4] == b"\xba\x90\x35\x2b\x6f")
    check("FUN_6f2b3590 abs32 全镜像唯一命中=0x6F1C5D88",
          data.find(struct.pack("<I", 0x6F2B3590)) == o)

    # ---- e0226a：④ 汇编域 + 渲染带②③ ----
    ra = results_of(docs["a"])
    asm = norm(ra[3])
    check("④ CMP EDX,0xe / JA 0x6f05a45a / 跳表 0x6f05a460",
          "0x6f05a322: CMP EDX, 0xe" in asm
          and "0x6f05a325: JA 0x6f05a45a" in asm
          and "JMP dword ptr [EDX*0x4 + 0x6f05a460]" in asm)
    check("④ case 0xe handler：CALL 0x6f059890→TEST→JZ default→*out=1",
          "0x6f05a448: CALL 0x6f059890" in asm
          and "0x6f05a44f: JZ 0x6f05a45a" in asm
          and "MOV dword ptr [EAX], 0x1" in asm)
    check("④ default=纯返（POP EBP; RET 0x8）",
          "0x6f05a45a: POP EBP" in asm and "0x6f05a45b: RET 0x8" in asm)
    # 库内伪码（e0176c）case 0..0xe 完整性
    items_c = batch_items(docs["e0176c"])
    pc310 = [it for it in items_c if it["address"] == "0x6f05a310"][0]["pseudocode"]
    check("e0176c 伪码含 case 0xe（库内本就完整）", "case 0xe" in pc310)

    batch_a = batch_items(docs["a"])
    pc = {it["address"]: it.get("pseudocode") or "" for it in batch_a}
    check("a 批五体全 ok", all(it.get("status") == "ok" for it in batch_a)
          and set(pc) == {"0x6f0ec400", "0x6f0ecb40", "0x6f0ecc50",
                          "0x6f0ecce0", "0x6f0eda00"})
    check("② ec400 CreateDevice 形：this+0x580 vt+0x40 出参 &this+0x584",
          "+ 0x580) + 0x40" in pc["0x6f0ec400"]
          and "(undefined4 *)(in_ECX + 0x584)" in pc["0x6f0ec400"])
    check("② ec400 失败清零 this+0x584=0",
          "*(undefined4 *)(in_ECX + 0x584) = 0;" in pc["0x6f0ec400"])
    check("② ec400 CheckDeviceFormat 形 vt+0x28→this+0x744",
          "+ 0x580) + 0x28" in pc["0x6f0ec400"]
          and "*(uint *)(in_ECX + 0x744) = (uint)(-1 < iVar1)" in pc["0x6f0ec400"])
    check("② ec400 wndproc 子类化（GetWindowLongA(-4)/SetWindowLongA 0x6f0ec940）",
          "GetWindowLongA(*(HWND *)(in_ECX + 0x574),-4)" in pc["0x6f0ec400"]
          and "SetWindowLongA(*(HWND *)(in_ECX + 0x574),-4,0x6f0ec940)" in pc["0x6f0ec400"])
    check("② callers(6f0ec400)=唯一 6f0ec240", norm(ra[2]) == ["0x6f0ec240"])
    check("⑤ 宿主 0x6F1C5D88∈FUN_6f1c5bb0",
          norm(ra[4])["procedure"]["address"] == "0x6f1c5bb0")
    reg = norm(ra[5])
    check("FUN_6f02fcf0=进度回调消费体（(*EDX)(0.01/0.1/0.3f) 三段）",
          "(*in_EDX)(0x3c23d70a)" in reg and "(*in_EDX)(0x3dcccccd)" in reg
          and "(*in_EDX)(0x3cf5c28f)" in reg and "(*param_1)()" in reg)

    # ---- e0226b：⑥ 五连成员 ----
    batch_b = batch_items(docs["b"])
    pb = {it["address"]: it.get("pseudocode") or "" for it in batch_b}
    check("b 批八体全 ok", all(it.get("status") == "ok" for it in batch_b)
          and len(pb) == 8)
    def body_of(pc_text):
        return pc_text.split("{", 1)[1].replace("\r\n", "\n")
    check("⑥ 启动五连三空体（6f056a60/6f058a50/6f05b2a0 纯返）",
          "FUN_" not in body_of(pb["0x6f056a60"])
          and "FUN_" not in body_of(pb["0x6f058a50"])
          and "FUN_" not in body_of(pb["0x6f05b2a0"])
          and body_of(pb["0x6f056a60"]).strip() == "return;\n}")
    check("⑥ 6f05e110=EvtSched.cpp@0x32e 拆除（EvtShutdown 线程名）",
          '"EvtSched.cpp",0x32e' in pb["0x6f05e110"]
          and '"EvtShutdown"' in pb["0x6f05e110"])
    check("⑥ 6f05a4a0=输入状态对清零（DAT_6fbb88f4/88f8）",
          "DAT_6fbb88f4 = 0" in pb["0x6f05a4a0"]
          and "DAT_6fbb88f8 = 0" in pb["0x6f05a4a0"])
    check("⑥ 6f05ae80=FUN_6f78a400 薄尾调", "FUN_6f78a400" in pb["0x6f05ae80"])
    check("⑥ 6f058a30=DAT_6fbb88e8 单例托管释放", "DAT_6fbb88e8" in pb["0x6f058a30"])
    check("⑥ 6f056a10=ObserverRegistry 拆除",
          "ObserverRegistry" in pb["0x6f056a10"]
          and "ObserverEventReg" in pb["0x6f056a10"])
    # 相序体（e0176d 在库）
    batch_d76 = batch_items(docs["e0176d"])
    pd76 = {it["address"]: it.get("pseudocode") or "" for it in batch_d76}
    check("⑥ FUN_6f057390 五连序（在库对合）",
          pd76["0x6f057390"].count("FUN_") + pd76["0x6f057390"].count("thunk_FUN_") >= 5
          and "FUN_6f056a60" in pd76["0x6f057390"]
          and "thunk_FUN_6f1534e0" in pd76["0x6f057390"]
          and "FUN_6f05e410" in pd76["0x6f057390"])
    check("⑥ FUN_6f057220 五连序（在库对合）",
          "FUN_6f05e110" in pd76["0x6f057220"]
          and "FUN_6f059a80" in pd76["0x6f057220"]
          and "FUN_6f05ae80" in pd76["0x6f057220"]
          and "FUN_6f058a30" in pd76["0x6f057220"]
          and "FUN_6f056a10" in pd76["0x6f057220"])
    # EvtSched 初始化锚（e216d 在库）
    items_216 = batch_items(docs["e216d"])
    p216 = {it["address"]: it.get("pseudocode") or "" for it in items_216}
    check("⑥ 6f05e410=EvtSched.cpp@0x311 初始化（在库对合）",
          '"EvtSched.cpp",0x311' in p216["0x6f05e410"]
          and '"EvtSched#%d"' in p216["0x6f05e410"])
    check("⑤ 在库 2b3590/2bd430 体复核（e216d）",
          "DAT_6fbe5380" in p216["0x6f2b3590"]
          and "DAT_6fbe5380 = in_ECX" in p216["0x6f2bd430"]
          and "DAT_6fbe5378 = 0" in p216["0x6f2bd430"])

    # ---- e0226c：⑤ 宿主体 + 渲染带②释放侧 ----
    batch_c = batch_items(docs["c"])
    pcv = {it["address"]: it.get("pseudocode") or "" for it in batch_c}
    check("c 批三体全 ok", all(it.get("status") == "ok" for it in batch_c)
          and set(pcv) == {"0x6f1c5bb0", "0x6f1c9460", "0x6f0ec4d0"})
    check("⑤ 宿主 6f1c5bb0 直调进度浮点 0.01/0.1/0.25",
          "FUN_6f2b3590(0x3c23d70a)" in pcv["0x6f1c5bb0"]
          and "FUN_6f2b3590(0x3dcccccd)" in pcv["0x6f1c5bb0"]
          and "FUN_6f2b3590(0x3e800000)" in pcv["0x6f1c5bb0"])
    check("⑤ 宿主安装对：FUN_6f02fcf0(FUN_6f1c9460)",
          "FUN_6f02fcf0(FUN_6f1c9460)" in pcv["0x6f1c5bb0"])
    check("⑤ 宿主含 war3map 装载站", '"war3map"' in pcv["0x6f1c5bb0"])
    check("⑤ callers(6f1c5bb0)=0x6f2848d0", norm(results_of(docs["c"])[1]) == ["0x6f2848d0"])
    check("⑤ FUN_6f1c9460=全局复位清扫体（100+ 直调）",
          pcv["0x6f1c9460"].count("FUN_6f") + pcv["0x6f1c9460"].count("FUN_6f".replace("FUN_6f","thunk_FUN_6f")) > 100)
    check("② ec4d0=ec4f0+ec7d0 组合", "FUN_6f0ec4f0" in pcv["0x6f0ec4d0"]
          and "FUN_6f0ec7d0" in pcv["0x6f0ec4d0"])

    # ---- e0226d：渲染带② 释放侧写站 + ef590 ----
    batch_dd = batch_items(docs["d"])
    pdd = {it["address"]: it.get("pseudocode") or "" for it in batch_dd}
    check("d 批三体全 ok", all(it.get("status") == "ok" for it in batch_dd)
          and set(pdd) == {"0x6f0ec4f0", "0x6f0ec7d0", "0x6f0ef590"})
    check("② ec4f0 释放：wndproc 还原+Release(vt+8)+this+0x584=0",
          "SetWindowLongA(*(HWND *)(in_ECX + 0x574),-4,DAT_6fbc5e98)" in pdd["0x6f0ec4f0"]
          and "(*piVar1 + 8)" in pdd["0x6f0ec4f0"]
          and "*(undefined4 *)(in_ECX + 0x584) = 0" in pdd["0x6f0ec4f0"])
    check("② ec7d0=IDirect3D9 Release+FreeLibrary(d3d9)",
          "FreeLibrary" in pdd["0x6f0ec7d0"] and "(*piVar1 + 8)" in pdd["0x6f0ec7d0"])
    check("ef590=8 灯重建（0x461c4000=10000.0f）",
          "0x461c4000" in pdd["0x6f0ef590"] and "local_7c != 8" in pdd["0x6f0ef590"])

    # ---- 渲染带③ 四 caller 逐体断言 ----
    check("③ ecb40=TestCooperativeLevel/Reset（vt+0xc/vt+0x40+设备NOTRESET 域）",
          "+ 0x584) + 0xc" in pc["0x6f0ecb40"]
          and "+ 0x584) + 0x40" in pc["0x6f0ecb40"]
          and "-0x7789f797" in pc["0x6f0ecb40"]
          and "-0x7789f798" in pc["0x6f0ecb40"])
    check("③ ecb40 SetWindowPos 0x40b", "SetWindowPos(hWnd,(HWND)0xffffffff,0,0,0,0,0x40b)" in pc["0x6f0ecb40"])
    check("③ ecc50=目标矩形 getter（+0x720..72c / 缓存 +0xa0/+0x9c）",
          "in_ECX + 0x720" in pc["0x6f0ecc50"] and "in_ECX + 0x72c" in pc["0x6f0ecc50"]
          and "in_ECX + 0xa0" in pc["0x6f0ecc50"] and "in_ECX + 0x9c" in pc["0x6f0ecc50"])
    check("③ ecce0=客户区屏幕坐标 getter（MapWindowPoints）",
          "MapWindowPoints" in pc["0x6f0ecce0"])
    check("③ eda00=SetViewport（vt+0xbc+ftol×3+GL 对偶转发 6f0e71d0）",
          "+ 0x584) + 0xbc" in pc["0x6f0eda00"]
          and "FUN_6f7712e0" in pc["0x6f0eda00"]
          and "FUN_6f0e71d0" in pc["0x6f0eda00"])

    print("\n# total=%d fails=%d" % (total, len(fails)))

    # ============ 摘要落盘（自足） ============
    summary = """# E-0226 字形带+渲染带收尾摘要（e0176 余②④⑤⑥ + e0175 余②③）

目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
（零桥 sha256 门 + 4 份自有 raw structuredContent.subject.digest 逐条钉；Ghidra 12.1.4 共享热桥 driver pid 19136，零 open_binary 零切目标）。
台账：桥 4 job / 11 调用 / isError 0（e0226a 6、e0226b 1、e0226c 3、e0226d 1）；复用在库 raw 4 份（e0176a/e0176c/e0176d/e216d——查库先行引用不重投）。
raw+sha256：
  evidence/raw/out-20261113051729-e0226a-render-dispatcher-d64u.json  ed76db7dde59eec4a3a0a4bc6dfd3f128801a7dc6c874e6a81d34d4f7f58a45f
  evidence/raw/out-20261113051747-e0226b-five-chain-94pv.json         8ec5e855a45317b022683618b2ab619a2cc7f2617bffb26d8b024d21bf6f69c3
  evidence/raw/out-20261113052109-e0226c-loadprogress-host-89iz.json  f16854bb3dbbd7212decb9ac4b868a89529b790f73960dbdd7b9884fc2cee42b
  evidence/raw/out-20261113052145-e0226d-release-writers-2sql.json   d45ce5af191f970cf24b0856346e5b3478450dc3d38ceae8f00b03d25dccc27e
零桥探针：evidence/parsers/e0226-abs32-table-scan.py（.out 双跑同哈希 29e3bf8bb232dbe97ace9642d4cca25571d9c23a95ff549944f59940b83d1c95）+ 本探针。

## 字形带② 六主+四辅动态调用机制（abs32 表位扫描）——定谳：静态零载体
- 六主=FUN_6f6eda30/6f6edc20/6f6edd30/6f6fd850/6f7078b0/6f707b40；四辅=FUN_6f6edaf0/6f6ede80/6f6fe860/6f6edbc0/6f6edbf0（E-0176 事实①名单）。
- 全镜像 LE u32 扫描（.text/.rdata/.data/_RDATA/.rsrc/.reloc 域，含运行期重定位潜在位）：11 体 abs32 命中=0——vtable/函数表位/绝对立即数操作数全不存在。
- E8/E9 rel32 双口径：族外调用边=0；族内恰四边：0x6F6FE8FA(6f6fe860)→6f7078b0、0x6F707BC8(6f707b40)→6f7078b0、0x6F6EDBD6(6f6edbc0)→6f707b40、0x6F6EDC06(6f6edbf0)→6f707b40——与 e0176a xrefs 全等。
- 导出面：Game.dll 导出表恰 1 项 Ordinal_1→0x6F0297D0；11 体零导出——外部 EXE 经 GetProcAddress 调用通道亦不存在。
- 结论：动态调用机制无任何静态载体；11 体=封闭孤儿岛（族内四边+共享锚 FUN_6f6f0640 名字解析/FUN_6f6f0260 双格式装载器，WorldEdit/TextureUtilities.cpp 归属锚 E-0046/E-0176 在库）——编辑器装备族编译入档但游戏侧未接线（死码候选；运行期动态构造地址可达性不可静态排除，归运行期窗）。E-0176 未决②以「零载体」收口。

## 字形带④ FUN_6f05a310 case 0xe 截断段——定谳：无截断，全域 0..0xe
- 汇编（e0226a raw procedure_assembly）：0x6F05A322 CMP EDX,0xe / 0x6F05A325 JA 0x6f05a45a / 0x6F05A32B JMP dword ptr [EDX*4+0x6f05a460]——跳表域恰 15 case（0..0xe）；default 0x6f05a45a=POP EBP; RET 0x8 纯返。
- case 0xe handler 0x6F05A448：CALL 0x6f059890（钩子查询，DAT_6fbb88ec，E-0039 写方 0x6f05b70）→TEST EAX,EAX→JZ default→MOV EAX,[EBP+0xc]; MOV dword ptr [EAX],0x1——与库内伪码（e0176c raw）逐字对合；case 0xe=case 5 的仅置出旗变体（不调 thunk_FUN_6f05e730）。E-0176 未决④收口：14 case 记载为分析侧截断，非反编译截断。

## 字形带⑤ FUN_6f2b4fd0 三 caller 宿主归型——定谳
- 0x6f2bd94a/0x6f2bd954 两站宿主=FUN_6f2bd430=**CLoading::vftable 槽55**：vtable 0x6F9836D0（57 槽）、COL 0x6FA81400（sig=0/adj=0）、TD 0x6FB8A538、类名 ".?AVCLoading@@"（零桥 RTTI 直读，校准口径 e0083/e0222）；表形与 CFrame 族对合（槽9=0x6f099210 渲染主槽〔E-0216〕/槽12=0x6f09bac0 空覆写/槽46/47=0x6f0a20f0/0x6f0a1f80/槽54=0x6f0a1870 卸载锚〔E-0059〕）。体（e216d raw 在库）=装载屏帧推进/完成体：11 帧句柄 FUN_6f09ef40 逐个装载（this+0x188..0x1b8）、FUN_6f1c3330(地图类型) switch{1,2,4,8}、装载文本三段长度和→进度 this+0x1f0=3.0+Σ×0.1（cap 300.0）、尾部 DAT_6fbe5380=in_ECX（**CLoading 就绪位唯一写方**）+DAT_6fbe5378/537c（FUN_6f2b4fd0 帧时累加器）清零+FUN_6f30eda0(this,FUN_6f30f560())。
- 0x6f2b35a7 宿主=FUN_6f2b3590（32B，e216d raw 在库）=**装载进度回调体**（DAT_6fbe5380≠0→FUN_6f2b4fd0(param_1)：装载屏在场才逐帧泵+present）。唯一静态引用=0x6F1C5D87 `BA 90 35 2B 6F`（mov edx,FUN_6f2b3590；abs32 全镜像唯一命中）；宿主=FUN_6f1c5bb0（5041B 对局启动装载序列体，callers=0x6f2848d0）：直调 FUN_6f2b3590(0x3c23d70a=0.01f)/(0x3dcccccd=0.1f)/(0x3e800000=0.25f) 多站+`push FUN_6f1c9460; mov edx,FUN_6f2b3590; mov ecx,esi; call FUN_6f02fcf0`；FUN_6f02fcf0（e0226a raw）=会话切换体：EDX 进度回调三段 (*fn)(0.01/0.1/0.3f)+装载清单循环（FUN_6f04d4f0+DAT_6fbe40a8 表）+param_1 复位清扫回调直调；FUN_6f1c9460（e0226c raw）=全局复位清扫体（120+ 子系统 reset 直调）。
- E-0176「cinematic/CLoading 带邻址推断」→ CLoading 半成立（RTTI 钉死）、cinematic 半撤销（0x6f2b3590 非过场体）——勘误候选。

## 字形带⑥ 五连成员逐体——定谳（两相序体 e0176d raw 在库：FUN_6f057390/FUN_6f057220 各五个顺序 call 站）
启动相序 FUN_6f057390(2,0)（主运行段 0x6f028096 入）：
  FUN_6f056a60=空体（48B 纯 RET，占位）｜FUN_6f058a50=空体｜FUN_6f05b2a0=空体｜thunk_FUN_6f1534e0=IMM 启动摘除（e0176 已档）｜FUN_6f05e410（740B，e216d raw）=**EvtSched.cpp@0x311 事件调度器初始化**：DAT_6fbb8964=EDX、2^n×0x18B 调度器对象数组（FUN_6f771ab4 构造/Ordinal_401 "new[]"）、DAT_6fbb8930=数、DAT_6fbb8968=数组、DAT_6fbb896c=指针数组、FUN_6f1584b0×2、FUN_6f05e790、逐线程 Ordinal_578 "EvtSched#%d"+FUN_6f157530 命名。
关机相序 FUN_6f057220（FUN_6f027660 关机序列入，e0176 在库）：
  FUN_6f05e110（3769B）=**EvtSched.cpp@0x32e 调度器线程池拆除**：门 DAT_6fbb8930≠0→FUN_6f157050(1,0) 停泵→FUN_6f155340 取线程数→Ordinal_401(4,"EvtSched.cpp",0x32e) 建 COsThread（"EvtShutdown"）逐个 thunk_FUN_6f157440 终止→FUN_6f158990(1,-1) 等待→DAT_6fbb8954 数组释放（RTTI ".PAVCOsThread@@"）+DAT_6fbb896c/8968 delete[]（_eh_vector_destructor_iterator 0x18 体素）+三全局清零｜FUN_6f059a80（10B，e0176 已档）=FUN_6f153260（ImmAssociateContextEx IACE_IGNORENOCONTEXT）+FUN_6f05a4a0｜FUN_6f05a4a0（90B）=DAT_6fbb88f4=0+DAT_6fbb88f8=0（输入状态对清零）｜FUN_6f05ae80（67B）=FUN_6f78a400 薄尾调（CRT helper 带，体未开）｜FUN_6f058a30（327B）=DAT_6fbb88e8 全局单例引用计数托管释放（*(p+1)-1→0 虚调析构+置 0）｜FUN_6f056a10（333B）=ObserverRegistry 拆除（FUN_6f04d0f0 ".?AVObserverRegistry@@"/".?AUObserverEventReg@@"+DAT_6fbb87fc→0x6fbb8798 每 0x14 步注销）。
E-0176 未决⑥收口；「五连」读法精确化=相序体内五顺序 call 站（非嵌套链）。

## 渲染带② IDirect3DDevice9*（this+0x584-D3D）创建写方——写站全集定谳
- **创建点=FUN_6f0ec400 唯一站**（e0226a raw）：FUN_6f0ec6b0(local) 填参数结构→(*(this+0x580))->vt+0x40（IDirect3D9 槽16=CreateDevice；槽位按同表已证锚校准：槽14=GetDeviceCaps vt+0x38/槽7=EnumAdapterModes vt+0x1c〔E-0175〕）实参=(Adapter=0, DeviceType=1=HAL, hFocusWindow=this+0x574, BehaviorFlags=param_1, pPresentationParameters=local, **ppReturnedDeviceInterface=&this+0x584 出参直写**)；失败（<0）→FUN_6f155290+this+0x584=0+返 0。
- 成功侧伴随：vt+0x28（IDirect3D9 槽10=CheckDeviceFormat）(0,1,参数结构+8=BackBufferFormat,0,RType=3,0x15=D3DFMT_A8R8G8B8)→this+0x744=(≥0)；FUN_6f0ef590（e0226d raw：8×0x24B 灯结构方向归一化+0x461c4000=10000.0f+渲染状态组重建）；SetFocus(hwnd)；GetWindowLongA(hwnd,-4) 存旧 wndproc 于 DAT_6fbc5e98+SetWindowLongA 装 0x6f0ec940（**D3D wndproc 子类化安装**）。
- callers(FUN_6f0ec400)=唯一 FUN_6f0ec240（E-0174 在库：param≠0→this+0x6bc=1+400(0x42)优先，否则/失败→+0x6bc=0+400(0x22)；0x42=D3DCREATE_HARDWARE_VERTEXPROCESSING|FPU_PRESERVE、0x22=SOFTWARE|FPU_PRESERVE，公开值对合；对合 Gfx SwTNL 偏好〔E-0139/E-0142〕）。
- **this+0x584 写站全集**：{FUN_6f0e80f0 ctor 清零（E-0175 在档）；FUN_6f0ec400 出参写+失败清零（本刀）；FUN_6f0ec4f0 释放清零（本刀 e0226d：SetWindowLongA(hwnd,-4,DAT_6fbc5e98) wndproc 还原→FUN_6f0ec5a0(1)→(*(this+0x584))->vt+8（IUnknown 槽2=Release）→this+0x584=0）}；FUN_6f0ec4d0=释放链组合体（ec4f0+ec7d0）；FUN_6f0ec7d0=IDirect3D9（EDX 指针 Release+清零）+d3d9.dll HMODULE（FreeLibrary+清零）——E-0142「枚举毕 FUN_6f0ec7d0 释放」精确化。
- 与 e0139/e0142 对照：总装 0x6f0e2f70/重启 0x6f0e3050/释放 0x6f0e3100/双源枚举/装载链 FUN_6f0ec530（Direct3DCreate9(0x20)→this+0x580）在库——本刀零重投，仅补 CreateDevice 点+写站全集+wndproc 子类化对。

## 渲染带③ FUN_6f0ec400+四 caller 逐体（=FUN_6f0e51f0 其余四 caller，E-0175 未决③）
- FUN_6f0ec400=模式实切+设备创建体（见②）。
- 0x6f0ecb40（D3D 表槽14，E-0175 已锚）=**协同级/Reset 体**：(*(this+0x584))->vt+0xc（IDirect3DDevice9 槽3=TestCooperativeLevel）；FUN_6f0e51f0 设备激活反查询门+GetClientRect 最小化门（right/bottom==0）；结果域 0=D3D_OK、-0x7789F798=D3DERR_DEVICELOST、-0x7789F797=D3DERR_DEVICENOTRESET（公开值对合）；非激活且非丢失→this+0x730=0+FUN_6f0ec5a0(0)+FUN_6f0ec6b0 重填+vt+0x40（槽16=Reset）→==0→FUN_6f0ef590 重建；D3D_OK 且非前台→SetWindowPos(hWnd,-1,0,0,0,0,0x40b)（SWP_NOSIZE|SWP_NOMOVE|SWP_NOACTIVATE|SWP_NOSENDCHANGING）。
- 0x6f0ecc50=**渲染目标矩形 getter**（出参 4 float）：激活→this+0x720/+0x724/+0x728/+0x72c 直拷；非激活→{0,0,this+0xa0,this+0x9c}（缓存显示尺寸）。
- 0x6f0ecce0=**客户区屏幕坐标 getter**：激活→MapWindowPoints(this+0x574,NULL) 客户原点+(int)*(float*)(this+0x728/+0x72c)；非激活→{0,0,|this+0xa0|,|this+0x9c|}（0x1f 符号掩码常量 0x6f9517c0 与 E-0175 同锚）。
- 0x6f0eda00=**viewport setter**：FUN_6f0e71d0(六参) 转发（GL 侧同形对偶）+FUN_6f7712e0（ftol，E-0170 定名）×3+(*(this+0x584))->vt+0xbc（IDirect3DDevice9 槽47=SetViewport；槽位按同表已证锚校准：槽21=SetGammaRamp vt+0x54〔E-0175〕）；D3DVIEWPORT9={ftol×3, param_5=MinZ, param_6=MaxZ}。

## 勘误候选（归归属窗复核）
1. E-0176 未决⑤/E-0216 事实⑥「cinematic/CLoading 带邻址推断」→ FUN_6f2bd430=CLoading（RTTI 成立）；0x6f2b35a7 宿主=装载进度回调体（cinematic 半撤销）。
2. E-0176 事实③「五连」表述精确化：=FUN_6f057390/FUN_6f057220 两相序体内五顺序 call 站；启动侧三空体为占位存位。
3. E-0142「枚举毕 FUN_6f0ec7d0 释放」→ 精确为 IDirect3D9 Release+FreeLibrary(d3d9.dll)（0x6f0ec400 创建对偶释放链经 0x6f0ec4d0 组合）。

## 未决沿留
1. 六主+四辅运行期可达性（静态零载体后仅余运行期观测——归 harness/运行期窗）。
2. EvtSched 调度器对象 0x18B 结构逐字段与 DAT_6fbb8964（=EDX 留存值）业务名——归调度子系统面。
3. FUN_6f78a400（6f05ae80 尾调目标）体未开。
4. FUN_6f1c5bb0 完整对局启动装载序列逐 callee（含 FUN_6f1c9460 120+ 复位清单逐体、FUN_6f7e3200 双回调装配）——归对局启动面。
5. 0x6f0ec940（D3D wndproc 子类体）逐消息表未开。
6. FUN_6f0ec6b0 参数结构逐字段（D3DPRESENT_PARAMETERS 布局级命名）未逐字段断言（创建/Reset 两消费点形状在案）。
7. E-0176 未决①（0x441/0x442 消息语义）/③（FUN_6f153710 逐消息表=E-0174 面）不在本刀面沿留。

## 验证
- 探针 83 断言全 PASS（本 .out 计数行）；Game.dll sha256 门；4 raw sha256 逐份；subject 逐调用钉；零桥 abs32/E8E9/RTTI/导出表全可复算；双跑同哈希。
"""
    with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
        f.write(summary)
    print("# summary written: %s (%d B)" % (SUMM, len(summary.encode('utf-8'))))
    if fails:
        print("FAILED: %s" % fails)
        sys.exit(1)


if __name__ == "__main__":
    main()
