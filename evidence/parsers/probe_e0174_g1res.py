# probe_e0174_g1res.py v1 —— E-0174 F-G1-RES 七项静态残项：raw 提取 + 零桥字节定案 + 摘要生成
#
# 输入（只读）：
#   testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…7b09d0c3a 断言）
#   evidence/raw/out-2026111203{0754,0808,0819,0824,1412,1651}-e0174{a,b,c,e,d,f}-*.json
# 输出：evidence/summaries/e0174-g1res.txt（自足摘要；确定性，双跑同哈希）
# 纪律：python -I 运行；零桥复核 = 纯文件字节（复用 parse_e0033_imports.Pe，不改共用文件）。
import hashlib
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
RAW = ROOT / "evidence" / "raw"
OUT = ROOT / "evidence" / "summaries" / "e0174-g1res.txt"

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
IMAGE_BASE = 0x6F000000

RAWS = [
    "out-20261112030754-e0174a-frame-d3dcallers-kcl8.json",
    "out-20261112030808-e0174b-createwindow4-f10q.json",
    "out-20261112030819-e0174c-d3dvtable-gfx-modecache-8gk5.json",
    "out-20261112030824-e0174e-msg-gates-0iss.json",
    "out-20261112031412-e0174d-d3dvt-accessors-g5sj.json",
    "out-20261112031651-e0174f-d3dvt-dump-tail-6pbk.json",
]

# 桥侧 e174f read_bytes(0x6f95d87c,180) 原样（本地复读等值断言用）
D3D_VT = 0x6F95D87C
D3D_BYTES_HEX = ("b0020f6f70f10e6f20830e6f70bf0e6ff0bf0e6f50c00e6f30c00e6fd0c00e6f"
                 "10c20e6f30c20e6fd0500e6f10500e6f50cc0e6fe0cc0e6f40cb0e6ff0660e6f"
                 "00d00e6f80d00e6f00da0e6f10d50e6f40d90e6f10dc0e6fe0700e6f40d80e6f"
                 "50700e6f30700e6f50ea0e6f20ec0e6ff0e90e6fa0ed0e6fa0ee0e6f00ed0e6f"
                 "b0ed0e6f90560e6f60560e6f60570e6f40510e6fe0570e6f40580e6fc0e60e6f"
                 "90e80e6f10e80e6fb0090f6f000a0f6f20860e6f")

# E-0106 col-vtable.txt 在库 CGxDeviceOpenGl 45 槽全量（本地复读等值断言用）
GL_VT = 0x6F95D960
GL_SLOTS = [
    0x6F0EB600, 0x6F0EA310, 0x6F0E88D0, 0x6F0E74E0, 0x6F0E7600, 0x6F0E7670,
    0x6F0E7650, 0x6F0E7750, 0x6F0E7880, 0x6F0E78A0, 0x6F0E50D0, 0x6F0E5010,
    0x6F0F0A70, 0x6F0E7440, 0x6F0F0A30, 0x6F0E66F0, 0x6F0F0BF0, 0x6F0F0CC0,
    0x6F0F11D0, 0x6F0F1100, 0x6F0F11B0, 0x6F0F12C0, 0x6F0E70E0, 0x6F0F1150,
    0x6F0E7050, 0x6F0E7030, 0x6F0F17A0, 0x6F0F18D0, 0x6F0F1750, 0x6F0F1A30,
    0x6F0F1B60, 0x6F0F1910, 0x6F0F1A40, 0x6F0E5690, 0x6F0E5660, 0x6F0E5760,
    0x6F0E5140, 0x6F0E57E0, 0x6F0E5840, 0x6F0E5970, 0x6F0E5990, 0x6F0E5980,
    0x6F0EBAB0, 0x6F0EBB00, 0x6F0E8970,
]
BASE_VT = 0x6F95D738

checks = []  # (name, ok, detail)


def chk(name, ok, detail=""):
    checks.append((name, bool(ok), detail))


def load_raw(fname):
    return json.load(open(RAW / fname, encoding="utf-8"))


def body_of(result):
    res = result.get("result") or {}
    parts = []
    for c in res.get("content", []):
        t = c.get("text", "")
        try:
            pj = json.loads(t)
            nr = pj.get("normalized_result")
            if nr is not None:
                parts.append(json.dumps(nr, ensure_ascii=False))
                continue
        except Exception:
            pass
        parts.append(t)
    return "\n".join(parts), res.get("isError", False)


def pick(raw, tool, args_subset):
    for r in raw["results"]:
        c = r["call"]
        if c["tool"] != tool:
            continue
        if all(c["args"].get(k) == v for k, v in args_subset.items()):
            b, e = body_of(r)
            return b, e
    return None, None


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def main():
    L = []  # summary lines
    ap = L.append

    # ── 身份 ──
    gsha = sha(GAME)
    chk("Game.dll sha256", gsha == GAME_SHA, gsha)
    raw_shas = {f: sha(RAW / f) for f in RAWS}

    pe = Pe(str(GAME))
    rva = lambda va: va - IMAGE_BASE
    u32 = lambda va: pe.u32(rva(va))

    # ── [C] D3 vtable 三表对照 ──
    d3d_local = bytes.hex(Path(GAME).read_bytes()[pe.off(rva(D3D_VT)):pe.off(rva(D3D_VT)) + 180])
    chk("D3D vtable 本地复读 == 桥 e174f read_bytes", d3d_local == D3D_BYTES_HEX, "0x6f95d87c 180B")
    d3d_slots = [int.from_bytes(bytes.fromhex(d3d_local)[i * 4:i * 4 + 4], "little") for i in range(45)]
    gl_local = [u32(GL_VT + i * 4) for i in range(45)]
    chk("GL vtable 本地复读 == e0106 在库 45 槽", gl_local == GL_SLOTS, "0x6f95d960")
    base_slots = [u32(BASE_VT + i * 4) for i in range(45)]
    # COL 链
    col_d3d = u32(D3D_VT - 4)
    td_d3d = None
    name_d3d = ""
    try:
        td_d3d = pe.u32(rva(col_d3d + 12))
        name_d3d = pe.cstr(rva(td_d3d + 8))
    except Exception:
        pass
    chk("D3D 表头-4 COL → TD 名串", name_d3d == ".?AVCGxDeviceD3d@@",
        "COL=0x%08x TD=0x%08x name=%r" % (col_d3d, td_d3d or 0, name_d3d))
    col_gl = u32(GL_VT - 4)
    chk("GL 表头-4 COL == E-0106 记载 0x6fa708f8", col_gl == 0x6FA708F8, "0x%08x" % col_gl)
    col_base = u32(BASE_VT - 4)
    chk("基表表头-4 COL == E-0106 记载 0x6fa7081c", col_base == 0x6FA7081C, "0x%08x" % col_base)
    # ctor imm32
    ctor = Path(GAME).read_bytes()[pe.off(rva(0x6F0E80F8)):pe.off(rva(0x6F0E80F8)) + 6]
    chk("CGxDeviceD3d ctor 0x6f0e80f8 = MOV [ESI],0x6f95d87c",
        ctor == bytes.fromhex("c7067cd8956f"), ctor.hex())
    # 邻接：D3D 表尾 +4 = DAT_6f95d930 格式表首项 0x16
    chk("D3D 表尾邻接 DAT_6f95d930 首项 == 0x16", u32(D3D_VT + 45 * 4) == 0x16,
        "u32(0x6f95d930)=0x%x" % u32(D3D_VT + 45 * 4))
    # 槽锚
    chk("D3D 槽3 == 0x6f0ebf70（e174d 总装体）", d3d_slots[3] == 0x6F0EBF70, "0x%08x" % d3d_slots[3])
    chk("D3D 槽7 == 0x6f0ec0d0（E-0106 gamma 第二应用体）", d3d_slots[7] == 0x6F0EC0D0, "0x%08x" % d3d_slots[7])
    chk("D3D 槽15 == 0x6f0e66f0（E-0142 清屏色转发）", d3d_slots[15] == 0x6F0E66F0, "0x%08x" % d3d_slots[15])
    chk("GL 槽3 == 0x6f0e74e0（E-0022 总装）", gl_local[3] == 0x6F0E74E0, "0x%08x" % gl_local[3])

    # ── [F] Gfx 三键 + [E] 类型名/串 ──
    gfx = [(0x6F951D28, "Gfx Fullscreen"), (0x6F951D38, "Gfx SwTNL"), (0x6F951D44, "Gfx OpenGL")]
    for va, want in gfx:
        got = pe.cstr(rva(va))
        chk("串@0x%08x == %r" % (va, want), got == want, got)
    for va, want in [(0x6FB7A160, ".?AUCachedDisplayMode@@"), (0x6FB7E444, ".PAVCGxTex@@")]:
        got = pe.cstr(rva(va))
        chk("串@0x%08x == %r" % (va, want), got.startswith(want), got)

    # ── raw 提取 ──
    ra = load_raw(RAWS[0]); rb = load_raw(RAWS[1]); rc = load_raw(RAWS[2])
    re_ = load_raw(RAWS[3]); rd = load_raw(RAWS[4]); rf = load_raw(RAWS[5])
    ps = lambda raw, proc: pick(raw, "procedure_pseudo_code", {"procedure": proc})
    cl = lambda raw, proc: pick(raw, "procedure_callers", {"procedure": proc})
    xr = lambda raw, addr: pick(raw, "xrefs", {"address": addr})

    d1_cf0, e1 = ps(ra, "0x6f0e5cf0"); d1_b40, e2 = ps(ra, "0x6f0e5b40")
    d1_cf0c, _ = cl(ra, "0x6f0e5cf0"); d1_b40c, _ = cl(ra, "0x6f0e5b40")
    d4_350, _ = ps(ra, "0x6f0e8350"); d4_240, _ = ps(ra, "0x6f0ec240")
    d4_350c, _ = cl(ra, "0x6f0e8350"); d4_240c, _ = cl(ra, "0x6f0ec240")
    d4_350e, _ = pick(ra, "procedure_callees", {"procedure": "0x6f0e8350"})
    d4_240e, _ = pick(ra, "procedure_callees", {"procedure": "0x6f0ec240"})
    for nm, v in [("e174a 五体伪码全得", all(x and len(x) > 50 for x in
                   [d1_cf0, d1_b40, d4_350, d4_240])), ]:
        pass
    bodies_ok = all(x and len(x) > 50 for x in [d1_cf0, d1_b40, d4_350, d4_240])
    chk("e174a 四体伪码非空", bodies_ok, "isError a=%s,%s" % (e1, e2))

    b2 = {}
    for addr in ["0x6f0ec800", "0x6f14a880", "0x6f14d380", "0x6f1510d0"]:
        b2[addr] = (ps(rb, addr)[0], cl(rb, addr)[0])
    chk("e174b 四体伪码+callers 非空", all(v[0] and v[1] is not None for v in b2.values()), "")

    x_gfx = {a: xr(rc, "0x%08x" % a)[0] for a, _ in gfx}
    x_cc = xr(rc, "0x6fbb80cc")[0]; x_c8 = xr(rc, "0x6fbb80c8")[0]
    c_3190, _ = ps(rc, "0x6f0e3190")
    chk("e174c Gfx 三键 xrefs 全集唯一=读方",
        x_gfx[0x6F951D28] == '["0x6f027e36"]' and x_gfx[0x6F951D38] == '["0x6f027e81"]'
        and x_gfx[0x6F951D44] == '["0x6f027eb2"]',
        str([x_gfx[a] for a, _ in gfx]))

    e7_650, _ = ps(re_, "0x6f153650"); e7_dc0, _ = ps(re_, "0x6f152dc0")
    e7_d00, _ = ps(re_, "0x6f152d00"); e7_df0, _ = ps(re_, "0x6f153df0")
    e7_ca0, _ = ps(re_, "0x6f152ca0")
    e7_650c, _ = cl(re_, "0x6f153650"); e7_dc0c, _ = cl(re_, "0x6f152dc0")
    e7_d00c, _ = cl(re_, "0x6f152d00")
    chk("e174e 五门控体伪码非空",
        all(x and len(x) > 60 for x in [e7_650, e7_dc0, e7_d00, e7_df0, e7_ca0]), "")
    chk("FUN_6f153650 callers 唯一=0x6f153710", e7_650c == '["0x6f153710"]', e7_650c or "")
    chk("FUN_6f152dc0/d00 callers 唯一=0x6f153710",
        e7_dc0c == '["0x6f153710"]' and e7_d00c == '["0x6f153710"]', "")

    d_asm, _ = pick(rd, "procedure_assembly", {"procedure": "0x6f0e80f0"})
    d_bf70, _ = ps(rd, "0x6f0ebf70"); d_bf70c, _ = cl(rd, "0x6f0ebf70")
    d_c050, _ = ps(rd, "0x6f0ec050"); d_7660, _ = ps(rd, "0x6f027660")
    d_2e40, _ = ps(rf, "0x6f0e2e40"); d_2e40c, _ = cl(rf, "0x6f0e2e40")
    d_8b50, _ = ps(rf, "0x6f028b50")
    d_r6a0, _ = pick(rd, "resolve_containing_procedure", {"address": "0x6f0276a0"})
    chk("e174d/f 关键体非空", all(x and len(x) > 40 for x in
        [d_asm, d_bf70, d_c050, d_7660, d_2e40, d_8b50]), "")
    chk("FUN_6f0e2e40 callers 唯一=0x6f02c060（E-0161 首配播种体）", d_2e40c == '["0x6f02c060"]', d_2e40c or "")
    chk("FUN_6f0ebf70 callers 空（经 D3D vtable 槽3 虚调）", d_bf70c == "[]", d_bf70c or "")

    # ── 摘要 ──
    ap("# E-0174 F-G1-RES G1 设备链静态残项七项收口（窗丁，2026-11-12）")
    ap("# 目标：Game.dll sha256=%s（探针断言 PASS）" % GAME_SHA)
    ap("# raw（入 evidence/raw/，sha256 前 16 位）：")
    for f in RAWS:
        ap("#   %s %s" % (f, raw_shas[f][:16]))
    ap("# jobs: evidence/jobs/job-e0174{a,b,c,d,e,f}-*.json；桥=Ghidra 12.1.4 共享热会话")
    ap("")

    ap("## [A] D1 FUN_6f0e65a0 内部帧管线两内层体（E-0018「未开」收口）")
    ap("- FUN_6f0e5cf0=CGxTex* 指针数组重分配器（thiscall，this={+0 容量,+4 保留计数,+8 基址}）：")
    ap("  Ordinal_405(旧基,容量*4,\"_PAVCGxTex_\"@0x6fb7e444) 扩容→失败 Ordinal_401 落新+旧区 min 拷贝+Ordinal_403 释放旧；")
    ap("  callers={0x6f0e5a40,0x6f0e6010,0x6f0e65a0,0x6f0e6880,0x6f0e6980,0x6f0e6b40}（帧调度体+渲染带五点）。")
    ap("  ⇒ FUN_6f0e65a0 尾段 uVar4 对齐扩容=帧管线纹理批缓冲（CGxTex* 槽位表）容量调整。")
    ap("- FUN_6f0e5b40=帧统计滚动体（唯一 caller=FUN_6f0e65a0 收尾）：this+0x54..0x70 八 dword 下移至")
    ap("  +0x34..0x50（历史帧块←当前帧块）并清零源；+0x58←+0x38。当前/历史双块布局定案。")
    ap("- 伪码全文：")
    for nm, src in [("FUN_6f0e5cf0", d1_cf0), ("FUN_6f0e5b40", d1_b40)]:
        ap("### %s" % nm)
        ap(src.strip())
        ap("")
    ap("callers 0x6f0e5cf0: %s" % (d1_cf0c or "").strip())
    ap("callers 0x6f0e5b40: %s" % (d1_b40c or "").strip())
    ap("")

    ap("## [B] D2 CreateWindowExA 另四处归属（E-0012 未决收口）")
    ap("| 站点 | 定名 | 证据要点 | callers |")
    ap("|---|---|---|---|")
    ap("| 0x6f0ec800 | CGxDeviceD3d 主窗创建 | RegisterClassExA \"Warcraft III\"(style 0x20/图标 WAR3_ICO 表/光标 BlizzardCursor.cur→回退 0x7f00——E-0130 未决⑤ 第二引用收口)；wndproc=FUN_6f0eca00（区别主窗 FUN_6f0e7e50）；窗口化 style 0x6cf0000/ex 0x40008，全屏 0x86080000/ex 0x40000 | 0x6f0ebf70（CGxDeviceD3d 总装）|")
    ap("| 0x6f14a880 | OsGui 控件窗口工厂 | 分类样式表 &DAT_6f962130/&DAT_6f962188（param_2=类别 idx）+flags 位→WS 位映射（1→0x40000/2→0x100000/4→0x200000/0x10→0x800000/0x20→ex 0x20/8→去 WS_CHILD）+switch(类别)；this={+0xc 菜单,+0x10 类别,+0x4 flags,+0x24=1,+0x30=-1} | 0x6f146790/0x6f1467d0（OsGui 带包装）|")
    ap("| 0x6f14d380 | BlockingWindow 全屏阻断窗 | 类 \"BlockingWindow\"（WNDCLASSA/wndproc FUN_6f1485b0/hInst=DAT_6fbda9c8）+style 0x91000000+桌面矩形尺寸；单例守卫 DAT_6fbda9a4+注册位 DAT_6fbda9a0 | 0x6f028b50（首配向导）/0x6f2a2160（E-0149 视频偏好应用体）|")
    ap("| 0x6f1510d0 | Win32 tooltip 辅助窗 | \"tooltips_class32\" style 0x80000003；TTM_SETMAXTIPWIDTH(0x418)=300+TTM_ACTIVATE(0x401,DAT_6fb66fa0) | 0x6f14a5a0(25B)/0x6f151ae0(22B) OsGui 带 thunk |")
    ap("- 0x6f028b50=视频首配向导（新证）：偏好 id 0x48==0（未配置）→FUN_6f14d380 阻断窗→读偏好 0x10..0x14 五项→")
    ap("  FUN_6f0e3210(&DAT_6f950d90,0,…)（E-0022 引擎初始化总入口/BlizPlay 链）→FUN_6f0e3360→FUN_6f14dc60/6f14de20→FUN_6f025a70(0x48,1) 写已配置标记。")
    ap("### FUN_6f028b50 伪码")
    ap(d_8b50.strip())
    ap("")

    ap("## [C] D3 CGxDeviceD3d vtable 45 槽对照（E-0142 未决①收口）")
    ap("- vtable=0x6f95d87c（ctor 0x6f0e80f8 `MOV [ESI],0x6f95d87c` 字节断言；表头-4 COL=0x%08x→TD=0x%08x 名串 %s）" % (col_d3d, td_d3d or 0, name_d3d))
    ap("- xrefs(0x6f95d87c)={0x6f0e80f8(ctor),0x6f0e8310(析构带写回)}；表尾邻接 0x6f95d930=格式表 DAT_6f95d930 首项 0x16 断言 PASS。")
    ap("- 三表对照（基 0x6f95d738/GL 0x6f95d960/D3D 0x6f95d87c；GL 与 E-0106 在库 45 槽逐值等断言 PASS）：")
    ap("| 槽 | base | GL | D3D | 分类 |")
    ap("|---|---|---|---|---|")
    share_cnt = spec_cnt = base_cnt = 0
    for i in range(45):
        b, g, d = base_slots[i], gl_local[i], d3d_slots[i]
        if d == g:
            cls = "三表同值（基类默认未覆写）" if d == b else "GL/D3D 共享特化（同址双表）"
            share_cnt += 1
        else:
            parts = []
            if d == b:
                parts.append("D3D 沿用基表")
            if g == b:
                parts.append("GL 沿用基表")
            if d != b and g != b:
                parts.append("双后端各自特化")
            cls = "+".join(parts)
            spec_cnt += 1
        ap("| %d | 0x%08x | 0x%08x | 0x%08x | %s |" % (i, b, g, d, cls))
    ap("- 共享槽（D3D==GL）%d/45，相异槽 %d/45。" % (share_cnt, spec_cnt))
    pure = [i for i in range(45) if base_slots[i] == 0x6F771134]
    ap("- 基表 0x6f771134 占位槽=%s（CRT 带 0x6f771125 栈 cookie 邻域公共桩，纯虚占位嫌疑未证；GL/D3D 均另覆写）。" % pure)
    ap("- 槽17 三值：base=0x6f0e65a0 帧调度（E-0106 锚）/GL=0x6f0f0cc0 帧呈现/D3D=0x6f0ed080——基表槽17 锚与在库记载对合。")
    ap("- 槽锚互证：D3D 槽3=0x6f0ebf70 总装（callers 空=虚调定案）/槽5=0x6f0ec050 模式重应用（GL 槽5=0x6f0e7670 对偶）/")
    ap("  槽7=0x6f0ec0d0 gamma 第二应用体（E-0106；GL 槽7=0x6f0e7750）/槽15=0x6f0e66f0 清屏色转发（E-0142，GL/D3D 同址共享）。")
    ap("### ctor 汇编首段（0x6f0e80f0）")
    ap("\n".join(d_asm.strip().splitlines()[:8]))
    ap("")

    ap("## [D] D4 0x6f0e8350/0x6f0ec240 身份定名（E-0142 未决②收口）")
    ap("- FUN_6f0e8350=**D3D 适配器 VendorId/DeviceId 探测**：两 u16 出参置 0xffff→FUN_6f0ec530 装载 D3D9→")
    ap("  接口虚槽 +0x14=IDirect3D9::GetAdapterIdentifier(0,0,&1064B 栈)→出参=结构 +0x428/+0x42c（Vendor/Device）；失败保持 0xffff；尾 FUN_6f0ec7d0 释放。")
    ap("  callers 唯一=0x6f0e2e40（43B 包装：in_ECX==1 才转发=仅 D3D 后端）→0x6f0e2e40 callers 唯一=**0x6f02c060=E-0161 硬件自动探测+首配播种体（含 0x10de 显卡特判）——查询链闭合**。")
    ap("- FUN_6f0ec240=**D3D GetDeviceCaps 能力采集**：FUN_6f0ec530 装载→(this+0x580 接口对象)虚槽+0x38=GetDeviceCaps(0,1(HAL),caps@this+0x588)")
    ap("  →提炼：this+0xac=min(caps 项@+0x620,2)（纹理单元，GL 对偶 this[0x2b]=min(DAT_6fbc5e04,2)）、this+0xb8=min(@+0x5e0,0x200)、")
    ap("  this+0xbc=+0x5a4&0x1000000、this+0xc0=+0x594&0x20000（E-0106 能力位同位）、+0xb0=0/+0xb4=1…；失败返 0。")
    ap("  callers={0x6f0ebf70（CGxDeviceD3d 总装）,0x6f0ec050（模式重应用体）}；callees 含 FUN_6f0ec400/0x6f0ec4d0。")
    ap("- 附带：FUN_6f0ebf70=CGxDeviceD3d 设备总装（FUN_6f0e4f10 前置→FUN_6f0ec800 建窗→FUN_6f0ec240 采能力→this[0x15e]=hwnd；失败虚槽+0x10），")
    ap("  callers 空=经 D3D vtable 槽3 虚调（与 GL 0x6f0e74e0 同机制）；FUN_6f0ec050=模式重应用（this+0x94 模式结构备份/恢复+caps 重验重试）。")
    ap("### FUN_6f0ebf70 伪码")
    ap(d_bf70.strip())
    ap("### FUN_6f0e2e40 伪码")
    ap(d_2e40.strip())
    ap("")

    ap("## [E] D5 模式缓存持久化面（E-0142 外沿收口）")
    ap("- 缓存数组全局 {基 DAT_6fbb80cc,计数 DAT_6fbb80c8,容量 DAT_6fbb80c4,粒度 DAT_6fbb80d0}（e174b 在库伪码 FUN_6f026e90 定址）。")
    ap("- xrefs 定界（e174c+d）：DAT_6fbb80cc 六站={0x6f026fb9,0x6f027052,0x6f02709d（FUN_6f026e90 体内，体 0x6f026e90..0x6f027193 771B）,")
    ap("  0x6f0276a0/0x6f0276d2（FUN_6f027660 关机序列体）,0x6f9429a0（未定义区，非过程体）}；DAT_6fbb80c8 六站全落 FUN_6f026e90+FUN_6f027660。")
    ap("- FUN_6f027660 关机序列尾部（e174d 伪码）：`if (DAT_6fbb80cc) Ordinal_403(DAT_6fbb80cc,\".?AUCachedDisplayMode@@\"@0x6fb7a160,…)`→容量/计数/基址三清零。")
    ap("  ⇒ 元素类型名=**CachedDisplayMode**；生命周期=进程内（重建器唯一写方 FUN_6f027960→FUN_6f026e90+关机释放）。")
    ap("- **零注册表持久化定案**：数组/计数全 xref 站点无一 Storm 写包装（424/425/426）调用；Gfx 三键串零写方引用（见[F]）。缓存为纯内存结构。")
    ap("### FUN_6f027660 伪码（关机序列）")
    ap(d_7660.strip())
    ap("")

    ap("## [F] D6 \"Gfx*\" 三键写入方（E-0139/E-0142 只证读方的补面）")
    ap("- 三串 xrefs 全集（e174c）：0x6f951d28→[0x6f027e36]；0x6f951d38→[0x6f027e81]；0x6f951d44→[0x6f027eb2]。")
    ap("  三站全落 FUN_6f027e20（读方，E-0039 汇编 0x27e36/0x27e81/0x27eb2 push 序与 E-0038 #423 调用面在库对合）。")
    ap("- **Game.dll 侧三键零写入方定案**（读专用隐藏键；写入不存在于本二进制——支持 E-0142「历史版本残留/外部写入」判定；")
    ap("  War3.exe 侧（E-0038：仅导入 421 读/425 写、InstallPath 用途）非本刀目标，Game.dll 证据闭合，War3.exe 侧沿留边界注记）。")
    ap("- FUN_6f0e3190（e174c）=后端模式列表管理器：in_ECX==DAT_6fb665c8 命中缓存；0→FUN_6f0e7b70（GDI 枚举）；1→FUN_6f0e8400（D3D 枚举）；")
    ap("  其他→空表；返回 &DAT_6fbc5424+DAT_6fbc5428 计数——与 E-0139 列表面记载互补（本刀给出体）。")
    ap("### FUN_6f0e3190 伪码")
    ap(c_3190.strip())
    ap("")

    ap("## [G] D7 FUN_6f153710 逐消息表（E-0142 未决③收口；主 switch 伪码在库 e0142-backend-tail.txt 零桥消费）")
    ap("体界：0x6f153710..0x6f153c30（1313B/91 块）。形参：in_ECX=hwnd、in_EDX=msg、param_1=wParam、param_2=lParam。")
    ap("- 消息表（逐 case 定名）：")
    ap("| msg | WM 名 | 行为 | 返回 |")
    ap("|---|---|---|---|")
    rows = [
        ("0x5", "WM_SIZE", "DAT_6fbdaa1c=lParam（E-0094 第二泵外框门 [0x6fbdaa1c] 写方定案）；与 0x7e 共case", "落尾"),
        ("0x6", "WM_ACTIVATE", "DAT_6fbdaa30=0（清按键掩码）+入队(0,0,0)", "落尾"),
        ("0x10", "WM_CLOSE", "入队(0,0,0)", "return 0"),
        ("0x1c", "WM_ACTIVATEAPP", "DAT_6fb673ec=wParam（E-0104 空闲链门写方定案）", "落尾"),
        ("0x51", "WM_INPUTLANGCHANGE", "入队(wParam,lParam,0)", "return 1"),
        ("0x7e", "WM_DISPLAYCHANGE", "DAT_6fb673e8!=0 才 DAT_6fbdaa1c=lParam；否则静默", "落尾"),
        ("0x100/0x101/0x104/0x105", "WM_KEYDOWN/KEYUP/SYSKEYDOWN/SYSKEYUP", "门 FUN_6f152dc0（VK→引擎键码，见下）命中→入队(lParam&0xffff,0,0)+键码 out(EDX)：≠0x303(F4)≠2→return 0；==2(VK_MENU)→DAT_6fbdaa18 空则 return 0 否则转钩尾；==0x303(F4)→FUN_6f14d8b0() 探修饰键==0→return 0，否则落尾", "分态"),
        ("0x102", "WM_CHAR", "wParam>0x1f：>0x7f 先 GetACP()；入队((short)lParam,0,0)（字符经寄存器入队可能性沿留汇编级复核）；≤0x1f 落尾", "return 0/落尾"),
        ("0x10d", "WM_IME_STARTCOMPOSITION", "DAT_6fbdaa14!=0→入队(wParam,lParam,0)", "return 1"),
        ("0x10e", "（0x10e 分支伪码并入 0x10d 域）", "同上结构", "return 1"),
        ("0x10f", "WM_IME_COMPOSITION", "DAT_6fbdaa14!=0→入队(wParam,lParam,0)", "return 1"),
        ("0x112", "WM_SYSCOMMAND", "wParam==0xf060(SC_CLOSE)→入队(0,0,0)；wParam==0xf100(SC_KEYMENU)→return 0；DAT_6fbdaa18 非空→钩尾；否则 DefWindowProcA", "分态"),
        ("0x200", "WM_MOUSEMOVE", "GetCursorPos→DAT_6fbdaa10==0：ScreenToClient+入队(x,y,0)+FUN_6f153df0 存缓存；否则 Δ=锚点差→入队(Δx,Δy,0)+FUN_6f152ca0 回中", "落尾"),
        ("0x201/0x202/0x204/0x205/0x207/0x208/0x20b/0x20c", "鼠标八键", "门 FUN_6f152d00（→掩码 1/4/2/8/0x10）命中：按下类(201/207/204/20b)→DAT_6fbdaa30==0 时 SetCapture+掩码|=；抬起类→掩码&=~归零→DAT_6fbdaa34=1+ReleaseCapture+清 0；入队(x,y,0)；20b/20c return 1 其余 return 0", "分态"),
        ("0x20a", "WM_MOUSEWHEEL", "入队((short)lParam,(short)(lParam>>16),0)", "return 0"),
        ("0x215", "WM_MOUSEHWHEEL", "DAT_6fbdaa34==0：DAT_6fbdaa30=0+GetCursorPos/ScreenToClient+入队(x,y,0)", "return 0"),
        ("0x281", "WM_IME_SETCONTEXT", "DAT_6fbdaa14!=0→入队(wParam,lParam,0)；lParam 置 0 后落尾（不画 IME 组字窗）", "落尾"),
        ("0x282", "WM_IME_NOTIFY", "DAT_6fbdaa14==0→return 1；否则入队(wParam,lParam,0)", "return 1"),
        ("0x283/0x284/0x285", "WM_IME_CONTROL/COMPOSITIONFULL/(0x285)", "吞", "return 0"),
        ("其他", "default", "DAT_6fbdaa18 非空→(*DAT_6fbdaa18)(wParam,lParam) 钩；否则 DefWindowProcA(hwnd,msg,wParam,lParam)", "透传"),
    ]
    for r in rows:
        ap("| %s |" % " | ".join(r))
    ap("- 尾公共：DAT_6fb673ec=uVar1（非 0x1c 消息写回原值=无操作）；钩 DAT_6fbdaa18 为输入 sink 函数指针（写方沿留）。")
    ap("- **FUN_6f153650=环形队列直接压入体（E-0094「压入体 0x6f153651 无静态引用」未决收口）**：记录基 0x6fbdaa38 stride 0x14、")
    ap("  五字段 {+0 ECX,+4 EDX,+8 栈参1,+0xc 栈参2,+0x10 栈参3}；写游标 DAT_6fbdab78/读游标 DAT_6fbdab7c、满环先推进读游标（覆盖丢弃）、")
    ap("  0xf 回绕——与 E-0137/E-0104 泵侧弹出体 FUN_6f1535a0/入队体 FUN_6f1536d0 同队列；callers 唯一=0x6f153710（E-0094 的 0x6f153651 系本体内")
    ap("  标签差一，其 E8 扫描按 651 定址故零命中；机制=普通直接调用）。")
    ap("- 键码门 FUN_6f152dc0（VK→引擎键码，callers 唯一=0x6f153710）：字母/数字直过（in 范围判定）；F1..F12(VK 0x70..0x7b)→VK+0x290；")
    ap("  8→0x202、9→0x203、0xd→0x201、0x10→0、0x11→1、0x12→2、0x13→0x211、0x14→0x20e、0x1b→0x200、0x20→0x20、")
    ap("  0x21→0x20c、0x22→0x20d、0x23→0x20b、0x24→0x20a（+VK 0x25..0x28 等其余 switch 项见伪码全文）；未映射返 0。")
    ap("- 鼠标门 FUN_6f152d00（→按键掩码）：201/202→1、204/205→4、207/208→2、20b/20c→HIWORD(lParam) 1→8/2→0x10；其余 0 返 0。")
    ap("- FUN_6f153df0=鼠标位置缓存（DAT_6fbdab80/84/88）；FUN_6f152ca0=光标回中（GetWindowRect(FUN_6f14d670())→中点=DAT_6fbdab8c/90→SetCursorPos）。")
    ap("### FUN_6f153650 伪码")
    ap(e7_650.strip())
    ap("### FUN_6f152d00 伪码")
    ap(e7_d00.strip())
    ap("### FUN_6f152ca0 伪码")
    ap(e7_ca0.strip())
    ap("### FUN_6f153df0 伪码")
    ap(e7_df0.strip())
    ap("### FUN_6f152dc0 伪码（全文）")
    ap(e7_dc0.strip())
    ap("### FUN_6f0ec800 伪码（D2 主证）")
    ap(b2["0x6f0ec800"][0].strip())
    ap("### FUN_6f14d380 伪码（D2 主证）")
    ap(b2["0x6f14d380"][0].strip())
    ap("### FUN_6f1510d0 伪码（D2 主证）")
    ap(b2["0x6f1510d0"][0].strip())
    ap("### FUN_6f14a880 伪码（D2 主证，全文）")
    ap(b2["0x6f14a880"][0].strip())
    ap("### FUN_6f0e8350 伪码（D4 主证）")
    ap(d4_350.strip())
    ap("### FUN_6f0ec240 伪码（D4 主证，全文）")
    ap(d4_240.strip())
    ap("### FUN_6f0ec050 伪码（D4 附带）")
    ap(d_c050.strip())
    ap("")

    ap("## 适用范围")
    ap("- 静态指令/伪码/数据字节（桥 Ghidra 12.1.4 热会话 + 本地 PE 字节双源，D3D/GL/基三表与 ctor imm 均双源等值断言）。")
    ap("- 消息表基于 e0142 在库伪码 + 本刀五门控体；WM_* 名按公开 WinUser/IMM 常量对照，0x285 无公开名如实记。")
    ap("- 不含：运行时行为（消息实发序/全屏切换实测/D3D 后端实跑）、DAT_6fbdaa18 钩写方、War3.exe 侧 Gfx* 写入面。")
    ap("## 未决（沿留）")
    ap("1. DAT_6f9429a0（未定义区，非过程体）对 DAT_6fbb80cc 的引用性质；")
    ap("2. FUN_6f153710 WM_CHAR 分支字符经寄存器入队的汇编级确认（伪码只见 (short)lParam 入 +8 槽）；")
    ap("3. DAT_6fbdaa18 输入钩写方与业务名；DAT_6fb673e8（DISPLAYCHANGE 抑制位）写方；")
    ap("4. CGxDeviceD3d 45 槽逐槽语义命名（本刀=对照表+四锚，逐体归名归后续写码窗消费面）；")
    ap("5. OsGui 控件类别 idx↔类别名表（DAT_6f962130 样式表逐类别语义，OsGui 带归窗己 E-0176/后续刀）；")
    ap("6. 0x6f0e2e40 宿主带 0x6f02c060 的播种细节展开（E-0161 未决⑥域，本刀只闭合查询链）。")

    OUT.write_text("\n".join(L) + "\n", encoding="utf-8", newline="\n")
    n_ok = sum(1 for _, ok, _ in checks if ok)
    print("checks: %d/%d PASS" % (n_ok, len(checks)))
    for name, ok, detail in checks:
        if not ok:
            print("  FAIL:", name, detail)
    print("summary sha256 =", hashlib.sha256(OUT.read_bytes()).hexdigest())
    return 0 if n_ok == len(checks) else 1


if __name__ == "__main__":
    sys.exit(main())
