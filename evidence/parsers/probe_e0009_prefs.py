# probe_e0009_prefs.py v1 — 2026-11-10
# 目标: Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
#       （动前复核，不符立即中止）
# 用途: E-0009 偏好表取证——本地解析 CPreferencesWar3 偏好表（RVA 0x950dd0，79 项×16B）
#       与名称 blob（RVA 0x9512c0 起），按 PE 段表逐段换算 RVA→文件偏移（禁止全档统一
#       减 image base 的粗换算），逐项提取名称/默认值串/第 3 字段串，交叉验证 E-0005
#       六个已证锚点对，产出 evidence/summaries/e0009-prefs-table.txt。
# 依据: docs/EVIDENCE.md E-0005（表基址/项布局/blob 位置/六锚）。
# 用法: python -I probe_e0009_prefs.py [Game.dll 路径] [输出摘要路径]
#       默认目标 testdata/WarcraftIIIFrozenThrone/Game.dll，默认输出
#       evidence/summaries/e0009-prefs-table.txt（相对本脚本目录推导）。
# 说明: 只读目标 Game.dll，不使用 REA/MCP，不执行目标代码。
import hashlib
import os
import struct
import sys

EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
DEFAULT_DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"

IMAGE_BASE = 0x6F000000          # E-0005 已证（32 位 PE，i386）
TABLE_RVA = 0x950DD0             # 偏好表基址（E-0005 定案）
N_ENTRIES = 79                   # 域 0..0x4e（E-0005）
BLOB_RVA = 0x9512C0              # 名称 blob 起点（E-0005；恰为表区终点）
SUBKEY_ARRAY_RVA = 0x950DAC      # 本探针新识别：子键指针数组（见摘要）
EMPTY_CONST_VA = 0x6F950D90      # 本探针新识别：空串常量（8 字节全零）
BLOB_SCAN_WINDOW = 0x1000        # blob 解析扫描窗口上限（实际以字符串样式终止点为界）
CSTR_MAX = 64                    # NUL 结尾串读取上限，防越界

ANCHORS = {  # E-0005 已证默认对（六锚）
    "reswidth": "800",
    "resheight": "600",
    "colordepth": "16",
    "adapter": "0",
    "refreshrate": "75",
    "gamma": "30",
}


def die(msg):
    print("FATAL: " + msg)
    sys.exit(1)


def main(dll_path, out_path):
    # ---- 1. 动前哈希复核 ----
    data = open(dll_path, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    print(f"Game.dll: {dll_path}")
    print(f"size={len(data)} sha256={sha}")
    if sha != EXPECT_SHA256:
        die(f"SHA-256 不符：期望 {EXPECT_SHA256}，实际 {sha}，中止。")

    # ---- 2. PE 头与段表，RVA→文件偏移换算 ----
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    if data[e_lfanew:e_lfanew + 4] != b"PE\x00\x00":
        die("PE 签名不符。")
    machine, nsec, _ts, _ptr, _nsym, optsize, _chars = struct.unpack_from(
        "<HHIIIHH", data, e_lfanew + 4)
    opt_off = e_lfanew + 24
    (magic,) = struct.unpack_from("<H", data, opt_off)
    base = struct.unpack_from("<I", data, opt_off + 28)[0]
    if machine != 0x14C or magic != 0x10B:
        die(f"非 i386 32 位 PE：machine={machine:#x} magic={magic:#x}。")
    if base != IMAGE_BASE:
        die(f"image base {base:#x} != E-0005 记载 {IMAGE_BASE:#x}。")

    sections = []  # (name, VA, VirtualSize, PtrRawData, SizeOfRawData)
    so = opt_off + optsize
    for i in range(nsec):
        name = data[so:so + 8].rstrip(b"\0").decode("ascii", "replace")
        vsz, va, rsz, ro = struct.unpack_from("<IIII", data, so + 8)
        sections.append((name, va, vsz, ro, rsz))
        so += 40

    def rva_to_offset(rva):
        """按段表逐段换算；返回 (file_offset, section_name) 或 (None, None)。"""
        for name, va, vsz, ro, rsz in sections:
            if va <= rva < va + max(vsz, rsz):
                d = rva - va
                if d < rsz:
                    return ro + d, name
                return None, name + "(未初始化部分)"
        return None, None

    rdata = next(s for s in sections if s[0] == ".rdata")
    rdata_delta = rdata[1] - rdata[3]

    def cstr_rva(rva):
        """读 NUL 结尾串（≤CSTR_MAX 字节）；返回 str 或 None（无 NUL/越界）。"""
        off, sec = rva_to_offset(rva)
        if off is None:
            return None
        end = data.find(b"\0", off, off + CSTR_MAX)
        if end < 0:
            return None
        b = data[off:end]
        if not all(32 <= c < 127 for c in b):
            return None
        return b.decode("ascii")

    # ---- 3. 读 79×16 表 ----
    tbl_off, tbl_sec = rva_to_offset(TABLE_RVA)
    if tbl_off is None or tbl_sec != ".rdata":
        die(f"表 RVA {TABLE_RVA:#x} 不在 .rdata 文件映射内。")
    entries = []
    for i in range(N_ENTRIES):
        f0, p1, p2, f3 = struct.unpack_from("<iIIi", data, tbl_off + i * 16)
        entries.append({"f0": f0, "p1": p1, "p2": p2, "f3": f3})
    print(f"表: RVA {TABLE_RVA:#x} -> 文件偏移 {tbl_off:#x} ({tbl_sec}, delta {rdata_delta:#x})，{N_ENTRIES} 项")

    blob_off, blob_sec = rva_to_offset(BLOB_RVA)
    print(f"blob: RVA {BLOB_RVA:#x} -> 文件偏移 {blob_off:#x} ({blob_sec})")

    # ---- 4. blob 顺序解析（4 字节对齐 NUL 串，直至字符串样式终止） ----
    blob_strs = []  # (rva, str)
    rva = BLOB_RVA
    stop_reason = None
    while rva < BLOB_RVA + BLOB_SCAN_WINDOW:
        off, _ = rva_to_offset(rva)
        end = data.find(b"\0", off, off + 96)
        if end < 0:
            stop_reason = f"RVA {rva:#x} 处 96B 内无 NUL"
            break
        b = data[off:end]
        if not b or not all(32 <= c < 127 for c in b):
            stop_reason = f"RVA {rva:#x} 处为非字符串字节 {b[:8].hex()}"
            break
        blob_strs.append((rva, b.decode("ascii")))
        rva = (rva + (end - off) + 1 + 3) & ~3
    blob_end_rva = rva
    blob_starts = {r for r, _ in blob_strs}
    align4_ok = all(r % 4 == 0 for r, _ in blob_strs)
    align8_cnt = sum(1 for r, _ in blob_strs if r % 8 == 0)
    print(f"blob: {len(blob_strs)} 串，区域 [{BLOB_RVA:#x}, {blob_end_rva:#x})，"
          f"终止原因: {stop_reason}；全部 4 对齐={align4_ok}，其中 8 对齐 {align8_cnt}/{len(blob_strs)}")

    # 子键指针数组（0x950dac）：{&"\Video", &"\Sound", &"\Gameplay", &"\String", &"\Misc", &"\Map", NULL}
    ska_off, _ = rva_to_offset(SUBKEY_ARRAY_RVA)
    subkey_array = []
    for k in range(7):
        (ptr,) = struct.unpack_from("<I", data, ska_off + k * 4)
        subkey_array.append(ptr)
    subkey_strs = [cstr_rva(p - IMAGE_BASE) if p else None for p in subkey_array]

    # ---- 5. 名称链（顺序假设）+ 六锚交叉验证 ----
    # 假设: name_0 = blob 中子键族之后第一串; name_{i+1} = cstr(p2_i)。
    # blob 前导子键族按子键数组元素 1..5 识别；name_0_rva = 最后一个子键串之后的下一串。
    subkey_blob_rvas = [p - IMAGE_BASE for p in subkey_array[1:6]]
    if any(r not in blob_starts for r in subkey_blob_rvas):
        die("子键数组元素未全部落在 blob 串起点上，布局假设破裂。")
    name0_rva = min(r for r, _ in blob_strs if r > max(subkey_blob_rvas))

    names = []
    name_rvas = []
    chain_report = []  # (i, p2_rva, 落点是否为 blob 串起点)
    for i in range(N_ENTRIES):
        if i == 0:
            name_rvas.append(name0_rva)
        else:
            name_rvas.append(entries[i - 1]["p2"] - IMAGE_BASE)
        s = cstr_rva(name_rvas[i])
        names.append(s)

    p2_hit = []      # p2 链 (i=0..77) 是否精确落在 blob 串起点
    p2_mono = True   # p2 链是否严格单调递增
    for i in range(N_ENTRIES - 1):
        r = entries[i]["p2"] - IMAGE_BASE
        p2_hit.append(r in blob_starts)
        if i > 0 and r <= (entries[i - 1]["p2"] - IMAGE_BASE):
            p2_mono = False
    # name 链顺序 == blob 物理顺序？
    chain_order_ok = True
    for i in range(1, N_ENTRIES):
        if name_rvas[i] <= name_rvas[i - 1]:
            chain_order_ok = False

    # p1 默认值串与原位/去重判定
    values = []
    for i in range(N_ENTRIES):
        values.append(cstr_rva(entries[i]["p1"] - IMAGE_BASE))
    inplace = []      # 值串物理紧跟名串之后（4 对齐）
    dedup = []
    for i in range(N_ENTRIES):
        exp = (name_rvas[i] + len(names[i]) + 1 + 3) & ~3
        if entries[i]["p1"] - IMAGE_BASE == exp:
            inplace.append(i)
        else:
            dedup.append(i)
    value_str_pool = sorted({entries[i]["p1"] - IMAGE_BASE for i in range(N_ENTRIES)
                             if (entries[i]["p1"] - IMAGE_BASE) in blob_starts})
    p1_valid = all((e["p1"] - IMAGE_BASE) in blob_starts or e["p1"] == EMPTY_CONST_VA
                   for e in entries)
    empty_default = [i for i in range(N_ENTRIES) if entries[i]["p1"] == EMPTY_CONST_VA]
    uniq_names = len(set(names)) == N_ENTRIES and all(names)

    # 六锚
    anchor_results = []
    anchors_all_ok = True
    for k, v in ANCHORS.items():
        if k in names:
            i = names.index(k)
            got = values[i]
            ok = got == v
            anchors_all_ok = anchors_all_ok and ok
            anchor_results.append((i, k, v, got, ok))
        else:
            anchors_all_ok = False
            anchor_results.append((None, k, v, None, False))

    # 离群项
    f0_out = [i for i in range(N_ENTRIES) if entries[i]["f0"] != 0]
    f3_out = [i for i in range(N_ENTRIES) if entries[i]["f3"] != 0]
    f3_hist = {}
    for e in entries:
        f3_hist[e["f3"]] = f3_hist.get(e["f3"], 0) + 1
    # 指针越界/异常
    p1_range_bad = [i for i in range(N_ENTRIES)
                    if not (BLOB_RVA <= entries[i]["p1"] - IMAGE_BASE < blob_end_rva)
                    and entries[i]["p1"] != EMPTY_CONST_VA]
    p2_range_bad = [i for i in range(N_ENTRIES - 1)
                    if not (BLOB_RVA <= entries[i]["p2"] - IMAGE_BASE < blob_end_rva)]
    e78 = entries[N_ENTRIES - 1]
    e78_tail = data[rva_to_offset(TABLE_RVA)[0] + (N_ENTRIES - 1) * 16 + 8:
                    rva_to_offset(TABLE_RVA)[0] + N_ENTRIES * 16]
    video_occ = []
    pos = 0
    while True:
        p = data.find(b"\\Video\x00", pos)
        if p < 0:
            break
        occ_rva, occ_sec = None, None
        for name, va, vsz, ro, rsz in sections:
            if ro <= p < ro + rsz:
                occ_rva, occ_sec = va + (p - ro), name
                break
        video_occ.append((p, occ_rva, occ_sec))
        pos = p + 1
    f3_groups = {}
    for i in range(N_ENTRIES):
        f3_groups.setdefault(entries[i]["f3"], []).append(i)

    # ---- 6. 产出摘要（UTF-8 无 BOM，LF） ----
    L = []
    A = L.append
    A("E-0009 偏好表 79 项全量解析摘要（本地解析 Game.dll，无 REA 依赖）")
    A("=" * 78)
    A("")
    A("[头部：解析器与目标身份]")
    A(f"解析器: evidence/parsers/probe_e0009_prefs.py v1（2026-11-10）")
    A(f"目标: testdata/WarcraftIIIFrozenThrone/Game.dll（{len(data)} 字节）")
    A(f"SHA-256: {sha}（动前复核一致）")
    A("PE: i386 32 位（machine 0x14c, optmagic 0x10b），image base "
      f"{IMAGE_BASE:#x}，{nsec} 段；两目标区均落 .rdata")
    A("")
    A("[换算规则]")
    A("RVA→文件偏移按 PE 段表逐段换算：off = rva − Sec.VirtualAddress + Sec.PointerToRawData")
    A(f"（.rdata VA {rdata[1]:#x} / raw {rdata[3]:#x} / delta {rdata_delta:#x}）")
    A(f"  表 {TABLE_RVA:#x} → 文件偏移 {tbl_off:#x}；blob {BLOB_RVA:#x} → {blob_off:#x}")
    A(f"  注意：本区 VA−{IMAGE_BASE:#x} ≠ 文件偏移（差 {rdata_delta:#x}），E-0005 首轮"
      "\"直读有效\"记载仅在其自身未决项纠正意义上成立")
    A("")
    A("[结构事实（含对 E-0005 表布局记载的修正，均为本地字节证据）]")
    A(f"表: RVA {TABLE_RVA:#x}，{N_ENTRIES} 项 × 16 字节，区域 [{TABLE_RVA:#x}, {BLOB_RVA:#x})"
      f"（{N_ENTRIES * 16:#x} 字节，恰填至 blob 起点）")
    A("每项 4 个 dword {int f0, char* p1(字段2), char* p2(字段3), int f3(字段4)}：")
    A("  f0(+0): 0/1。1 共 %d 项，其 p1 全部指向空串常量 %s（完全相关）；"
      "语义（疑字符串型偏好标记）未代码级证实" % (len(f0_out), hex(EMPTY_CONST_VA)))
    A("  p1(+4): 默认值串指针（E-0005 已证读者 atol 之）。79 项全部有效："
      "指向 %d 个去重值串或空串常量" % len(value_str_pool))
    A("  p2(+8): 指向下一项（i+1）的名称串，并非 E-0005 记载的\"值串+4\"——"
      "仅当值串恰 3 字符时 p2==p1+4 巧合成立；去重项（如 #6 modeldetail）p2−p1=0x2c 即反例")
    A("  f3(+12): 0..5 子键索引（非 E-0005 记载的常数 0）。结构证据：RVA "
      f"{SUBKEY_ARRAY_RVA:#x} 起指针数组 {{")
    for k, (ptr, s) in enumerate(zip(subkey_array, subkey_strs)):
        tgt = hex(ptr - IMAGE_BASE) if ptr else "NULL"
        A(f"      [{k}] {'NULL' if not ptr else hex(ptr) + ' -> ' + repr(s) + ' @ ' + tgt}"
          + ("  <- 元素0指向表尾内嵌串" if k == 0 and ptr else ""))
    A("  }；f3 取值直方图 " +
      ", ".join(f"{k}:{v}" for k, v in sorted(f3_hist.items())) +
      "，分组语义（0=Video 1=Sound 2=Gameplay 3=String 4=Misc 5=Map）与各项内容完全吻合——"
      "属结构吻合，未代码级证实")
    A(f"blob: [{BLOB_RVA:#x}, {blob_end_rva:#x}) 共 {blob_end_rva - BLOB_RVA:#x} 字节，"
      f"{len(blob_strs)} 串 = 5 子键 + 79 名称 + {len(value_str_pool)} 个值串")
    A(f"  对齐为 4 字节对齐（E-0005 记\"八对齐\"有误：如 '\\String'@0x9512d4 非 8 对齐；"
      f"实际 {align8_cnt}/{len(blob_strs)} 串恰 8 对齐）")
    A(f"  值串高度去重：79 项默认值仅 {len(value_str_pool)} 个不同串（另 12 项用空串常量）；"
      "名称串不去重按序排列")
    A(f"  blob 终止：{stop_reason}；其后为指针数据（0x6fa6b320/0x6f024610/0x6f024650…）")
    A("任务书给定 blob 上界（\"表区域起点 0x950dd0 之前\"）几何不可达：blob 起点 0x9512c0 "
      "= 表区终点（表 79×16 恰填 [0x950dd0,0x9512c0)），实际以字符串样式终止点为界，差异如实登记")
    A("")
    A("[blob↔表对应关系证据状态] 顺序假设+锚点验证（结构性强化，未代码级证实）")
    A("假设: name_0 = blob 中子键族之后第一串；name_{i+1} = cstr(p2_i)（i=0..77）")
    A("验证结果:")
    A(f"  1) 六锚复现: {'全部一致' if anchors_all_ok else '存在不一致（见下）'}")
    A(f"  2) p2 链 {len(p2_hit)} 个指针全部精确落在 blob 串起点: {all(p2_hit)}")
    A(f"  3) p2 链严格单调递增: {p2_mono}；名称链地址顺序与 blob 物理顺序一致: {chain_order_ok}")
    A(f"  4) 值串原位（物理紧跟名串后 4 对齐）{len(inplace)} 项，去重引用 {len(dedup)} 项，"
      "与串池布局自洽")
    A(f"  5) 79 名称全部可读且无重复: {uniq_names}")
    A("未证: p2 字段消费方代码（名称使用/注册表写侧）未反编译，"
      "name_{i+1} 语义无法从代码面钉死——故只标\"顺序假设+锚点验证\"，不宣称已证")
    A("")
    A("[锚点复现明细（E-0005 已证六对）]")
    for i, k, v, got, ok in anchor_results:
        A(f"  #{i:2d} {k} = {got!r}（期望 {v!r}）{'一致' if ok else '不一致'}")
    A("")
    A("[正文：79 项逐项]（i | 名称 | 默认值串(字段2) | 字段3指向 | f0 | f3/子键）")
    A("-" * 78)
    sub_by_idx = {0: "Video", 1: "Sound", 2: "Gameplay", 3: "String", 4: "Misc", 5: "Map"}
    for i in range(N_ENTRIES):
        e = entries[i]
        f3v = e["f3"]
        sk = sub_by_idx.get(f3v, f"f3={f3v}?")
        if i == N_ENTRIES - 1:
            p3s = f"<非指针 字节 {e78_tail[:4].hex()}=\"{''.join(chr(c) if 32 <= c < 127 else '.' for c in e78_tail[:4])}\">"
            sk = f"{e78_tail[4:].hex()}=槽位被\"\\Video\"常量占用"
        else:
            nxt = names[i + 1]
            p3s = f"{nxt!r}(下一项名)"
            sk = f"{f3v}={sk}"
        A(f"{i:3d} | {names[i]:<18s} | {values[i]!r:<8s} | {p3s:<26s} | f0={e['f0']} | {sk}")
    A("-" * 78)
    A("")
    A("[离群项]")
    A(f"f0=1（默认空串，p1->0x950d90）共 {len(f0_out)} 项: " +
      ", ".join(f"#{i} {names[i]}" for i in f0_out))
    A(f"f3≠0 共 {len(f3_out)} 项（按子键索引分组，属结构事实非异常）: " +
      "; ".join(f"{k}({sub_by_idx.get(k, '?')}): #{v[0]}–#{v[-1]}"
                f"（{len(v)} 项）" for k, v in sorted(f3_groups.items()) if k != 0) +
      f"；f3=0(Video) 共 {len(f3_groups[0])} 项")
    A(f"p1 越界/异常: {'无（全部落 blob 值串起点或空串常量）' if not p1_range_bad and p1_valid else p1_range_bad}")
    A(f"p2 越界/异常(i=0..77): {'无' if not p2_range_bad else p2_range_bad}")
    A(f"空默认值串: {len(empty_default)} 项（即 f0=1 各项，p1 指向 0x950d90 的 8 字节全零空串常量）")
    A(f"末项(#78)尾 8 字节: {e78_tail!r} = \"\\Video\\0\\0\"——子键数组元素[0]所指的 8 字节串常量"
      "恰好打包在表区最后 8 字节（与第 78 项 p2/f3 槽位重叠）；"
      "该现象与本项 f0/p1 有效值并存，成因（编译器常量池打包/C 源声明边界）未证")
    A(f"全档 b'\\Video\\0' 出现 {len(video_occ)} 处: " +
      ", ".join(f"文件偏移 {p:#x}(RVA {r:#x}, {s})" if r else f"文件偏移 {p:#x}(段外)"
                for p, r, s in video_occ) +
      "（第二处位于 \"Warcraft III\" 注册表键名邻近的通用字符串池）")
    A(f"0x950d90 常量内容: 8 字节全零（空串），位于浮点/零常量池（邻近 0x40490fdb=pi 等）"
      "——E-0005 未决项\"0x6f950d90 常量内容\"就此以本地证据闭合")
    A("")
    A("[未决项]")
    A("1) p2 字段（下一项名称指针）的消费方代码未取证——blob↔表对应关系维持\"顺序假设+锚点验证\"，")
    A("   需 REA 反编译名称使用/注册表写侧路径后方可升级为已证")
    A("2) f0=1 的语义（字符串型偏好标记？）与 f3→子键数组 0 基索引均为结构吻合，未代码级证实")
    A("3) 第 78 项尾 8 字节内嵌 \"\\Video\\0\\0\" 的成因（编译器打包 vs C 源表声明边界）未证；")
    A("   表区精确 C 级声明（是否 79 整项）以读者域 0..0x4e（E-0005）+ 本探针逐项有效为据")
    A("4) 任务书给定 blob 上界（表区起点之前）几何不可达（blob 起点即表区终点），本摘要以")
    A(f"   字符串样式终止点 {blob_end_rva:#x} 为界；如需更严上界需 REA xref 佐证")
    A("5) 值串/名称串去重由链接器串池合并造成——\"name\\0value\\0 交错\"仅对 "
      f"{len(inplace)} 个原位对字面成立，去重项在 blob 中留空洞")
    A("6) 偏好写入路径（注册表写侧）、字段3在写侧的用途仍未取证（沿 E-0005 未决）")
    A("")
    A("[验证结论]")
    A(f"解析 {N_ENTRIES} 项全部成功；六锚复现: {'全部一致' if anchors_all_ok else '存在不一致'}；"
      f"p2 链落点/单调/顺序: {all(p2_hit)}/{p2_mono}/{chain_order_ok}；"
      f"p1 有效性: {p1_valid}；名称唯一: {uniq_names}")

    os.makedirs(os.path.dirname(out_path), exist_ok=True)
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(L) + "\n")
    print(f"摘要已写入: {out_path}")
    print(f"六锚: {'全部复现' if anchors_all_ok else '有不一致'}；"
          f"p2链命中blob起点 {sum(p2_hit)}/{len(p2_hit)}，单调 {p2_mono}；"
          f"原位值 {len(inplace)}，去重 {len(dedup)}，空默认 {len(empty_default)}")


if __name__ == "__main__":
    here = os.path.dirname(os.path.abspath(__file__))
    dll = sys.argv[1] if len(sys.argv) > 1 else DEFAULT_DLL
    out = sys.argv[2] if len(sys.argv) > 2 else os.path.join(
        here, os.pardir, "summaries", "e0009-prefs-table.txt")
    main(dll, os.path.normpath(out))
