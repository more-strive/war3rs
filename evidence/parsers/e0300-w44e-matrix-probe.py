#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w44e-matrix-probe.py v1 — 世界渲染 w44⑤ 取证窗零桥探针（E-0300 增补八）。

目的：cliff 带／（误名）水面带绘制前置的静态证据一次取全，供写码窗转录与 Rust 测试锚。零桥（capstone 直读盘面
Game.dll），不碰共享 REA 桥、不启动/不 attach 任何进程。

身份：Game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（不符即停）。
确定性：纯静态读、固定序、无时间戳；双跑输出逐字节同（--check 对摘要档）。

节次：
  A 身份与工具版本
  B 函数体全尸（带 call/jmp 目标与绝对地址操作数注解；函数边界沿 probe_e0250e_cells.py 的 func_range 规则）
  C 函数体引用到的绝对地址常量（原始字节、f32/int、串）
  D 表（角偏移表、三角模板、缺省纯色桶色表/α表、分配名串）
  E 调用站（全 .text 字节级 E8/E9 rel32）与 FUN_6f703b80 各调用站的 ECX 上下文
  F DAT_6fbede6c 写方   G TerrainModel+0x78 写方   H 跨通道互证（在档 Ghidra 汇编 vs capstone）
  H2 跨通道互证（在档 Ghidra 体文本——C 伪码／大写汇编列表——的直调序列 vs capstone）
  I-S 符号执行直读各原语输出槽公式   I-P 接线钉   I-Q 整数下标直线段数值执行   I-R 语料对合（两条模型名规则 vs E-0130 MPQ 生效清单）
  I-N 位级模型锚与对拍（手写模型 vs 符号执行式求值）
  自检（不符退出码 3）

用法：python -I e0300-w44e-matrix-probe.py [--mode main|sweep78] [--check] [--write]
  --mode sweep78  全 .text 位移 0x78 存储普查（负结论的镜像级通道；耗时较长，单独一份摘要）
  --write         把本次输出写入 evidence/summaries/<对应摘要文件名>
"""
import hashlib
import importlib.util
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SUMMARY = {"main": "e0300-w44e-matrix-probe.txt", "sweep78": "e0300-w44e-sweep78.txt"}


def _load(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), HERE / (name + ".py"))
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


Z = _load("e0300-w44e-zero")
FM = _load("e0300-w44e-f32model")
SX = _load("e0300-w44e-symexec")
FACTS = _load("e0300-w44e-probe-facts")
MODEL = _load("e0300-w44e-probe-model")

# 函数体分组：(组名, [(入口, 角色)])
GROUPS = [
    ("B1 任务书①五个矩阵原语本体（全库原无体）", [
        (0x6F1AD590, "绕轴旋转施加：this := FUN_6f1ab770(this, R)，R=FUN_6f1ad5f0(角, 轴, normalize)；ret 0xc"),
        (0x6F1AB630, "逐顶点变换：ECX=出参 vec3（返 EAX），EDX=入参 vec3，栈=阵；含平移（下标 12/13/14）"),
        (0x6F1ADE60, "平移写入：ECX=阵，栈=向量；写下标 12/13/14"),
        (0x6F729040, "恒等阵置位（void；与 FUN_6f0d0af0 同效）"),
        (0x6F726380, "矩形层号扫描：ECX=地形 this，栈=(矩形{r0,c0,r1,c1}, &min 出参, &max 出参|0)"),
    ]),
    ("B2 原语的内层体与同族", [
        (0x6F1AD5F0, "轴角→4x4：ECX=出参阵，EDX=轴，栈=(角, normalize)；normalize==0 时按 1/sqrt 归一"),
        (0x6F1AB770, "矩阵合成：ECX=出参，EDX=B，栈=A；out[4i+j]=Σk A[4k+j]·B[4i+k]"),
        (0x6F0D0AF0, "恒等阵置位（返 EAX=this）"),
        (0x6F7262B0, "格四角层 min/max：ECX=this，EDX=列, ESI=行（寄存器），栈=(行, 列, &min, &max)"),
    ]),
    ("B3 任务书②十二体（在库原仅伪码单发）", [
        (0x6F73E130, "CliffModel 变换：(条目, 位置{x,y,z}, 角指针, 法线旗)"),
        (0x6F742080, "cliff 放置：ECX=地形 this，(条目, 旗)"),
        (0x6F73F610, "斜坡放置：ECX=地形 this，(条目, 旗)"),
        (0x6F714650, "格角吸附：ECX=地形 this，(条目, 旗)"),
        (0x6F714520, "单顶点吸附：ECX=地形 this，(节点, 顶点序, 旗, &原点 xyz, &四角高度, &四角法线载荷)"),
        (0x6F712950, "斜坡条目生成：ECX=地形 this，(x, y, &四角层, tile, 变体种子, 条目链表宿主)"),
        (0x6F712360, "水格放置：ECX=地形 this，(x, y, 宿主)"),
        (0x6F726570, "斜坡变体数探测（带缓存）：ECX=地形 this，(tile, &相对层[4])"),
        (0x6F725990, "斜坡模型名：ECX=地形 this，(&相对层[4], tile, 变体, 缓冲区, 容量)"),
        (0x6F725BC0, "cliff 类型纹理（惰性，ret 4）：ECX=地形 this，栈=cliff 类型号（斜坡路传 tile、cliff 路传变体）"),
        (0x6F748380, "占位纹理替换：ECX=条目，EDX=纹理值，(占位号 0xb)"),
        (0x6F733040, "cliff 格→方位表下标：ECX=地形 this，(列, 行, &下标)"),
    ]),
    ("B4 条目生成、条目/节点链操作、块驱动与重放置", [
        (0x6F713700, "cliff 条目生成：ECX=地形 this，(x, y, 宿主)"),
        (0x6F731960, "条目分配（0x24 步，末尾追加并清零）：ECX=宿主"),
        (0x6F748ED0, "节点链搬入条目：ECX=目的条目，(源条目)"),
        (0x6F747D80, "条目析构：ECX=条目"),
        (0x6F73F750, "块内全部 CliffModel 重放置（法线旗=0）：ECX=地形 this，(宿主块)；按条目 +0x10 bit0 选 cliff/斜坡放置体"),
        (0x6F721A50, "块脏位分派器：ECX=地形 this，(块)；bit0 支=法线流刷新＋FUN_6f73f750 重放置"),
    ]),
    ("B5 吸附步被调", [
        (0x6F722900, "世界→格记录下标：ECX=地形 this，(&顶点 xy)；越界返 −1"),
        (0x6F7279D0, "角高度读出（x87 返）：ECX=地形 this，(列, 行, 记录指针, 加成旗)"),
        (0x6F72C2F0, "双线性 z＋法线：(&{dx,dy,z}, &四角高度, snap, &法线出参, 四角法线载荷)"),
    ]),
    ("B6 绘制原语与两带绘制体、pass 编排", [
        (0x6F736C20, "cliff 纹理面绘制：ECX=地形 this，(条目)"),
        (0x6F737500, "块阴影贴图投影绘制（原误名「水面带」）：ECX=地形 this，(块)"),
        (0x6F736D50, "裙边体（与 FUN_6f736c20 成对调用；本轮只转录不逐指令判读）"),
        (0x6F736980, "地形主 pass 序"),
        (0x6F7370A0, "cliff 纹理＋裙边 pass"),
        (0x6F737620, "阴影投影 pass 编排：(投影旗, 回退旗, 回退模式)"),
        (0x6F7376E0, "地面 pass"),
        (0x6F737400, "0xa0 槽对象按类绘制：(类号, 子模式)"),
        (0x6F73DE20, "地形可见门：ctx+0x970 bit15 → 1，否则 bit0"),
        (0x6F73DE40, "conv：ctx+0x970 bit15 → 0，否则 bit6"),
        (0x6F705090, "索引绘制：(ECX=mode, EDX=count, 栈=索引缓冲, 统计桶|−1, conv, conv 路径转发参)"),
        (0x6F0E35B0, "批发射顶点流：(ECX=顶点数, EDX=位置, 栈 11 参)→设备 vt+0x68"),
        (0x6F704950, "纹理绑定（值→对象）：ECX=纹理值, EDX, (fmt)"),
        (0x6F704970, "纹理绑定：ECX=纹理对象, EDX, (fmt)"),
        (0x6F0E3670, "结束批发射（设备 vt+0x78）"),
        (0x6F0E38E0, "顶点流格式 A：ECX=(0)→设备 vt+0x60"),
        (0x6F0E38D0, "顶点流格式 B：ECX=(2)→设备 vt+0x64"),
        (0x6F73A830, "逐块灯色施加：ECX=块（FUN_6f726500 取色→设备状态 8）"),
    ]),
    ("B7 缺省纯色桶链", [
        (0x6F703B80, "缺省纯色桶：mov edx,3; jmp FUN_6f703410（调用站 EDX 不参与）"),
        (0x6F703410, "桶取用：ECX=色类 c, EDX=类型 t；DAT_6fbed4e0[c*16+t] 惰建"),
        (0x6F703460, "色值：ECX=出参, EDX=色类, (α表下标)"),
        (0x6F04F200, "桶句柄引用：ECX=桶（空→0；否则引用计数+1 返桶指针）"),
        (0x6F04F1E0, "return ecx"),
    ]),
    ("B8 TerrainModel 元素管理与 ShadowTexture 链", [
        (0x6F72ABD0, "ShadowTexture 数组构建＋block+0x78 指针写入"),
        (0x6F7217B0, "ShadowTexture 数组拆卸（逐块 +0x78 清零）"),
        (0x6F73D850, "ctx+0x21e4 设置变更→重建"),
        (0x6F70DA30, "TerrainModel 赋值（+0x78 随拷）"),
        (0x6F70DB60, "TerrainModel 缺省构造（不清 +0x78）"),
        (0x6F710750, "TerrainModel 析构"),
        (0x6F73BB80, "块数组 resize"),
        (0x6F734B50, "块数组增长（元素赋值搬迁）"),
        (0x6F73D9F0, "TerrainModel 按列行初始化"),
        (0x6F7424C0, "阴影纹理渲目标开启（FUN_6f0e38a0）"),
        (0x6F7424E0, "块的阴影纹理渲目标开启"),
        (0x6F73EDE0, "全部阴影纹理渲目标开启"),
        (0x6F742500, "脏矩形内各块阴影重渲"),
        (0x6F743C30, "索引宿主内存估计"),
        (0x6F730A70, "地形缓存统计（只读 +0x78 邻域）"),
    ]),
    ("B9 初始化 thunk", [
        (0x6F017BB0, "DAT_6fbede6c = 128.0f × (−2.0f)"),
    ]),
]

XREF_KEY = [0x6F1AD590, 0x6F1AB630, 0x6F1ADE60, 0x6F729040, 0x6F726380, 0x6F1AD5F0, 0x6F1AB770, 0x6F7262B0,
            0x6F73E130, 0x6F742080, 0x6F73F610, 0x6F714650, 0x6F714520, 0x6F712950, 0x6F712360, 0x6F726570,
            0x6F725990, 0x6F725BC0, 0x6F748380, 0x6F733040, 0x6F703B80, 0x6F703410, 0x6F72ABD0, 0x6F7217B0,
            0x6F737620, 0x6F737500, 0x6F736C20, 0x6F736980]
BUCKET = 0x6F703B80

EXPECTED_R = (   # cliff 形锚（R 轴角阵、Mv 顶点阵、Mn 法线阵；首跑读数回填，此后任何变动即自检红）
    [0xB33BBD2E, 0xBF800000, 0x00000000, 0x00000000, 0x3F800000, 0xB33BBD2E, 0x00000000, 0x00000000,
     0x00000000, 0x00000000, 0x3F7FFFFF, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x3F800000],
    [0xB33BBD2E, 0xBF800000, 0x00000000, 0x00000000, 0x3F800000, 0xB33BBD2E, 0x00000000, 0x00000000,
     0x00000000, 0x00000000, 0x3F7FFFFF, 0x00000000, 0x449A5000, 0xC40DD000, 0x00000000, 0x3F800000],
    [0xB33BBD2E, 0xBF800000, 0x00000000, 0x00000000, 0x3F800000, 0xB33BBD2E, 0x00000000, 0x00000000,
     0x00000000, 0x00000000, 0x3F7FFFFF, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x3F800000])


def collect(L):
    def out(s=""):
        L.append(s)
    return out


def run_main(img, out):
    import capstone
    out("# e0300-w44e-matrix-probe v1（世界渲染 w44⑤ 零桥探针；E-0300 增补八）")
    out("# A. Game.dll size=%d sha256=%s；capstone %s；.text va=0x%08x size=0x%x；INT3 锚点=%d；函数边界规则=probe_e0250e_cells.func_range"
        % (len(img.data), img.sha256, capstone.__version__, img.tva, img.tn, len(img.anchors)))
    refs, entries = set(), []
    for title, items in GROUPS:
        out("")
        out("######## %s ########" % title)
        for va, role in items:
            out("")
            out("---- FUN_%08x：%s ----" % (va, role))
            b, r = Z.dump_body(img, va, out)
            refs.update(r)
            entries.append(va)
    entries = sorted(set(entries))
    out("")
    out("== C. 函数体引用到的绝对地址常量（按地址序；仅列有原始字节者）==")
    for va in sorted(refs):
        o = img.va2off(va)
        if o is None:
            out("  0x%08x  %s" % (va, Z.describe_ref(img, va)))
            continue
        raw = img.data[o:o + 4]
        w = int.from_bytes(raw, "little")
        out("  0x%08x  %s  bytes=%s  u32=0x%08x  f32=%r  int=%d  %s" % (
            va, Z.sec_of(img, va), raw.hex(), w, Z.f_of(w), int.from_bytes(raw, "little", signed=True),
            Z.describe_ref(img, va)))
    out("")
    out("== D. 表 ==")
    dx = [int.from_bytes(img.data[img.va2off(0x6FA583C4 + 4 * i):img.va2off(0x6FA583C4 + 4 * i) + 4], "little", signed=True)
          for i in range(4)]
    dy = [int.from_bytes(img.data[img.va2off(0x6FA583D4 + 4 * i):img.va2off(0x6FA583D4 + 4 * i) + 4], "little", signed=True)
          for i in range(4)]
    tri = [int.from_bytes(img.data[img.va2off(0x6FA583F0 + 4 * i):img.va2off(0x6FA583F0 + 4 * i) + 4], "little") for i in range(6)]
    out("  角偏移表 @0x6fa583c4 dx=%s  @0x6fa583d4 dy=%s；三角模板 @0x6fa583f0 u32×6=%s" % (dx, dy, tri))
    out("  缺省纯色桶色表 DAT_6fb6a558（22 dword，下标=色类 c；FUN_6f703410 门 c≤0x15、t≤3）与 α 表 @0x6fa54518：")
    out("  （FUN_6f703460：出参 dword=色表[c]，再把出参第 4 字节换成 α 表[t]——下表按内存字节序列出低三字节；通道命名 RGB/BGR 不由本批证据裁定）")
    for c in range(22):
        w = Z.word(img, 0x6FB6A558 + 4 * c)
        out("    c=%2d  @0x%08x u32=0x%08x  低三字节(内存序)=%3d,%3d,%3d  高字节=0x%02x" % (
            c, 0x6FB6A558 + 4 * c, w, w & 255, (w >> 8) & 255, (w >> 16) & 255, (w >> 24) & 255))
    o = img.va2off(0x6FA54518)
    out("  α 表 @0x6fa54518 bytes=%s（下标 t；FUN_6f703b80 走 t=3）" % img.data[o:o + 4].hex())
    out("  0x6fb6a508：u32=0x%08x（FUN_6f704970 通道复位用的缺省色值）" % Z.word(img, 0x6FB6A508))
    out("  0x6fbed4e0：桶句柄表 DAT_6fbed4e0[c*16+t]——BSS，无原始字节（加载清零=未建）")
    out("")
    out("== E. 调用站（全 .text 字节级 E8/E9 rel32 一次扫描；站址须落在某锚点对齐扫描的指令边界上才计入）==")
    all_targets = set(entries) | set(XREF_KEY)
    xr = Z.xref_index(img, all_targets)
    for t in XREF_KEY:
        sites = xr.get(t, [])
        rows, ent_set = [], set()
        for va, kind in sites:
            off = img.va2off(va)
            ent, how = Z.site_entry(img, off)
            if ent is not None:
                ent_set.add(ent)
            rows.append("0x%08x/%s@%s" % (va, kind, ("0x%08x" % ent) if ent else "?"))
        out("  FUN_%08x：%d 站；宿主入口 %d 个 %s" % (t, len(sites), len(ent_set), " ".join("0x%08x" % e for e in sorted(ent_set))))
        if len(rows) <= 14:
            out("      " + " ".join(rows))
    out("")
    out("  FUN_6f703b80 调用站的 ECX 上下文（该体自置 EDX=3，调用站只需 ECX=色类；回溯到最近一次写 ECX 的指令，"
        "其间 call 数>0 则 ECX 可能已被被调改写）：")
    for va, kind in xr.get(BUCKET, []):
        off = img.va2off(va)
        start, stream = Z.stream_to(img, off, 0x180)
        ent, how = Z.site_entry(img, off)
        out("    站 0x%08x  宿主入口下界=%s  对齐流起点=0x%08x" % (va, ("0x%08x" % ent) if ent else "?", start or 0))
        ncalls = Z.last_reg_write(img, stream, "ecx", out)
        out("      ⇒ 其后 call 数=%s" % ("?" if ncalls is None else ncalls))
    return refs, entries, xr


def self_check(img, res, out):
    """res：各节返回值的字典。返回不符项列表。"""
    bad = []
    Z_ = Z

    def need(label, ok):
        out("  [%s] %s" % ("OK" if ok else "FAIL", label))
        if not ok:
            bad.append(label)
    out("")
    out("== 自检 ==")
    b = Z_.body(img, 0x6F703B80)
    need("FUN_6f703b80 体 == [mov edx, 3; jmp 0x6f703410]",
         [(g.mnemonic, g.op_str) for g in b["ins"]] == [("mov", "edx, 3"), ("jmp", "0x6f703410")])
    b = Z_.body(img, 0x6F017BB0)
    need("初始化 thunk 0x6f017bb0 四指令",
         [(g.mnemonic, g.op_str) for g in b["ins"]] == [
             ("movss", "xmm0, dword ptr [0x6fb6a6a4]"), ("mulss", "xmm0, dword ptr [0x6f95d54c]"),
             ("movss", "dword ptr [0x6fbede6c], xmm0"), ("ret", "")])
    c = res["cell"]
    need("DAT_6fbede6c：全镜像出现点全解析、直接写站唯一=0x6f017bc0、无取址站",
         c["unresolved"] == 0 and c["w_sites"] == [0x6F017BC0] and c["cnt"].get("W") == 1
         and not any(k.startswith("A") for k in c["cnt"]))
    need("DAT_6fbede6c 写入值位型 == 0xc3800000（−256.0f）且 thunk 在 _initterm 指针表内",
         c["value_bits"] == 0xC3800000 and c["table"] == (0x6F95084C, 0x6F950A94))
    g = res["field78"]
    idx = sorted((va, t) for e, va, t in g["stores"] if FACTS.INDEXED_78.search(t))
    need("地形带 +0x78 变址形写站恰两处（清零 0x6f721800、赋值 0x6f72accf）",
         idx == [(0x6F721800, "mov dword ptr [ecx + eax + 0x78], 0"), (0x6F72ACCF, "mov dword ptr [eax + edx + 0x78], ecx")])
    need("地形带无跨 +0x78 的宽存储", g["cover"] == [])
    need("分配名串 .?AUShadowTexture@@ / .?AUCliffModel@@ / .?AUTerrainModel@@",
         Z_.cstr(img, 0x6FBB3B34) == ".?AUShadowTexture@@" and Z_.cstr(img, 0x6FBB3998) == ".?AUCliffModel@@"
         and Z_.cstr(img, 0x6FBB3A70) == ".?AUTerrainModel@@")
    need("缺省纯色桶 10 调用站（E8/E9 字节级）", len(res["xr"].get(BUCKET, [])) == 10)
    x = res["cross"]
    strict = [r for r in x if r[0] in (0x6F736C20, 0x6F737500, 0x6F7377B0, 0x6F737860)]
    need("跨通道互证：%d 份 Ghidra 汇编与 capstone 共同地址归一后零差异（两带绘制体及地面带两体的 %d 份须边界全同）"
         % (len(x), len(strict)),
         bool(x) and all(r[2]["ok"] for r in x) and len(strict) == 8
         and all(r[2]["same_set"] and not r[2]["diffs"] for r in strict))
    a = res["archived"]
    need("在档体文本直调序列互证：%d 份（C 伪码＋汇编列表）对 capstone 无「异」" % len(a),
         bool(a) and all(r[4] for r in a))
    need("接线钉 %d 条全符" % len(FACTS.WIRING_PINS), not res["pins"])
    need("整数下标直线段数值执行：%d 条式全同" % len(res["ints"]), bool(res["ints"]) and all(res["ints"]))
    c = res["corpus"]
    need("语料对合（E-0130 生效清单）：方位表 16 码×两目录 32/32 在档；Cliffs 字母码四字母位取值均为 ABC",
         c.get("trans") and c.get("letters"))
    m = res["model"]
    need("位级模型对拍：%d 项全同" % len(m["checks"]), not m["fails"])
    if EXPECTED_R is not None:
        need("cliff 形 R/Mv/Mn 位型锚", m["anchor"]["R"] == EXPECTED_R[0] and m["anchor"]["Mv"] == EXPECTED_R[1]
             and m["anchor"]["Mn"] == EXPECTED_R[2])
    out("-- 自检%s" % ("全过" if not bad else "不符 %d 项：%s" % (len(bad), bad)))
    return bad


def main():
    argv = sys.argv[1:]
    mode = "main"
    if "--mode" in argv:
        mode = argv[argv.index("--mode") + 1]
    L = []
    out = collect(L)
    img = Z.load_img()
    bad = []
    if mode == "main":
        res = {}
        res["refs"], res["entries"], res["xr"] = run_main(img, out)
        res["cell"] = FACTS.section_cell(img, Z, out)
        res["field78"] = FACTS.section_field78(img, Z, out)
        res["cross"] = FACTS.section_cross(img, Z, out)
        res["archived"] = FACTS.section_archived(img, Z, GROUPS, out)
        res["sym"] = FACTS.section_symbolic(img, Z, SX, out)
        res["pins"] = FACTS.section_pins(img, Z, res["entries"], out)
        res["ints"] = FACTS.section_intsym(img, Z, out)
        res["corpus"] = FACTS.section_corpus(img, Z, out)
        res["model"] = MODEL.section_model(img, Z, FM, SX, res["sym"], out)
        bad = self_check(img, res, out)
    elif mode == "sweep78":
        r = MODEL.mode_sweep78(img, Z, FACTS, out)
        out("")
        out("== 自检 ==")
        for label, ok in (("带变址形写站恰两处（0x6f721800、0x6f72accf）",
                           sorted(s[1] for s in r["idx"]) == [0x6F721800, 0x6F72ACCF]),
                          ("带外宿主直调地形模块函数=0", not r["cand"])):
            out("  [%s] %s" % ("OK" if ok else "FAIL", label))
            if not ok:
                bad.append(label)
    else:
        raise SystemExit("未知 --mode " + mode)
    text = "\n".join(L) + "\n"
    h = hashlib.sha256(text.encode("utf-8")).hexdigest()
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    print(text + "# probe_output_sha256=%s" % h)
    if "--write" in argv:
        p = HERE.parents[1] / "evidence" / "summaries" / SUMMARY[mode]
        if bad:
            print("REFUSED --write：自检不符 %d 项，摘要未改" % len(bad))
        else:
            p.write_bytes((text + "# probe_output_sha256=%s\n" % h).encode("utf-8"))
            print("WROTE %s" % p)
    if "--check" in argv:
        p = HERE.parents[1] / "evidence" / "summaries" / SUMMARY[mode]
        old = p.read_text(encoding="utf-8").split("# probe_output_sha256=")[-1].strip() if p.exists() else None
        same = old == h
        print("DOUBLE-RUN(%s): %s" % (mode, "ALL-MATCH" if same else "MISMATCH"))
        if not same:
            bad.append("double-run")
    return 3 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
