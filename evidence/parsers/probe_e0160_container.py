# probe_e0160_container.py v1 -- E-0160 请求带容器与源档收尾
#
# Faces (claim block at docs/evidence/e0159.md tail, 2026-11-12 取证窗T 续刀):
#   (1) 容器类身份定案：宿主=CCampaignListBox 列表盒控件（非屏）——
#       vftable 双表 0x6f978f38(派生)/0x6f9790b8(基)；入队链=FUN_6f28b160 →
#       槽87 FUN_6f28be60(薄转发 → 槽86) → FUN_6f28be80 真插入体：
#       AUCListBoxWar3Node 0x10B 包装（侵入式双链，头哨兵 this+0x1e8/计数 +0x1f0，
#       ~负值哨兵同 E-0143 族）+ TRefCnt 引用转移 ±1 + 选中界 +0x1f8/+0x1fc/+0x21c
#       + 首项自动选中 FUN_6f29b880（E-0094 槽32 广播体）+ 脏位 +0x210。
#       **E-0159「+0x1F4 队列」勘误级精化：+0x1F4=列表盒当前选中节点指针，
#        FUN_6f291d50=选中项 getter（node+8=item），非 FIFO 队列头**；
#       E-0152 的 15 容器=15 屏各自列表盒控件实例。
#   (2) mode4 尾段（零桥，体在 e159d raw）：0x6f2eb500 尾段 "Mission%d" 节循环——
#       key[3]=atoi 完成态 + FUN_6f214fc0 进度门 + 扩展名测试
#       （Ordinal_506 长度 + Ordinal_509 对 DAT_6f982ed0/0x6f982ed4 双扩展名）：
#       普通战役=mode1 / 扩展名命中=mode4；行上限 0x80。
#   (3) CampaignList 档级来源（双文件定案）：读侧=CCampaignMenu ctor
#       FUN_6f2a74f0——screen+0x408=ProfileInternal::PROFILE（FUN_6f18ae80），
#       "CampaignFile_V%d" 版本化名（DAT_6fb592f0）→FUN_6f324ad0 解析→
#       FUN_6f18b1d0(0) 装载（MPQ 资产档）；写侧=FUN_6f20db00——
#       "%sSave\\Profile%d" 空位搜索（<100000）+ "%s\\Campaigns.w3p" 落名
#       （玩家存档目录 Campaigns.w3p）。
#   附：case11 三支（-3 自定义 DAT_6fbe5388/-2 列表装载/≥0 章节 FUN_6f2b0110）、
#       章节号反查 FUN_6f2b0070（Ordinal_509 忽略大小写）、刷新体 FUN_6f2e25e0、
#       FUN_6f18b1d0 18 callers、CCampaignMenu 表 57 槽 vt+0x15c=字符串数据证伪。
#
# Usage: python -X utf8 probe_e0160_container.py <Game.dll> <raw_dir> <summary.txt>
# Determinism: no timestamps, sorted tables; two consecutive runs same sha256.
import hashlib
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0147_s3_prep import GAME_SHA256, Pe

RAW_BASENAMES = [
    "out-20261111234317-e160a-container-id-dgv5.json",
    "out-20261111234445-e160b-identity-chain-to8d.json",
    "out-20261111234623-e160c-slot87-and-file-pcrf.json",
    "out-20261111234710-e160d-listbox-vt-x9ux.json",
    "out-20261111234749-e160e-slot87-targets-bruu.json",
    "out-20261111234831-e160f-enqueue-fallback-awjq.json",
    "out-20261111234900-e160g-insert-and-fallback-26lw.json",
]
E159D_RAW = "out-20261111210729-e159d-source-context-pkhr.json"
EXPECT = {"e160a": 5, "e160b": 5, "e160c": 5, "e160d": 4, "e160e": 6, "e160f": 2, "e160g": 2}
CHECKS = []


def check(name, ok, detail=""):
    CHECKS.append((name, bool(ok), detail))


def load_raw(raw_dir, base):
    d = json.load(open(os.path.join(raw_dir, base), encoding="utf-8"))
    out = []
    for r in d["results"]:
        inner = json.loads(r["result"]["content"][0]["text"])
        out.append((r["call"], inner.get("normalized_result", inner), inner))
    return out


def get(raws, tool, key, value):
    for call, nr, inner in raws:
        if call["tool"] == tool and call["args"].get(key) == value:
            return nr
    return None


def has(name, pc, needle):
    ok = isinstance(pc, str) and needle in pc
    check(name, ok, "" if ok else "missing: %s" % needle)


def main():
    dll, raw_dir, out_path = sys.argv[1], sys.argv[2], sys.argv[3]
    dg = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    check("Game.dll sha256 == e04d1716 (E-0160 baseline)", dg == GAME_SHA256, dg)
    pe = Pe(dll)

    lines = []
    w = lines.append
    w("=" * 78)
    w("E-0160 container & source-file closeout (probe v1)")
    w("=" * 78)

    raws, total, subj_bad, err_calls = {}, 0, 0, 0
    for base in RAW_BASENAMES:
        tag = base.split("-")[2][:5]
        raws[tag] = load_raw(raw_dir, base)
        check("raw %s call count == %d" % (tag, EXPECT[tag]),
              len(raws[tag]) == EXPECT[tag], str(len(raws[tag])))
        d = json.load(open(os.path.join(raw_dir, base), encoding="utf-8"))
        for r in d["results"]:
            inner = json.loads(r["result"]["content"][0]["text"])
            total += 1
            if "error" in inner:
                err_calls += 1
            elif inner.get("subject", {}).get("digest", {}).get("sha256") != GAME_SHA256:
                subj_bad += 1
    check("28/29 calls subject-pinned + 1 declared isError（find_xrefs 歧义=双 vtable 地址证据）",
          total == 29 and subj_bad == 0 and err_calls == 1,
          "total=%d subj_bad=%d err=%d" % (total, subj_bad, err_calls))

    # ------------------------------------------------ (1) container identity
    w("")
    w("## (1) 容器类身份：CCampaignListBox 侵入式双链 + 选中模型（E-0159 勘误级精化）")
    x = get(raws["e160a"], "find_xrefs_to_name", "name", "CCampaignListBoxData::vftable")
    xs = json.dumps(x, ensure_ascii=False)
    check("CCampaignListBoxData::vftable @0x6f978ddc, xrefs 5",
          '"address": "0x6f978ddc"' in xs and len(x.get("xrefs", [])) == 5, xs[:120])
    asm = get(raws["e160c"], "procedure_assembly", "procedure", "0x6f28b160")
    has("asm: MOV EBX,ECX（this 全程同体）", asm, "MOV EBX, ECX")
    has("asm: CALL [EAX+0x15c]（虚槽87）", asm, "CALL dword ptr [EAX + 0x15c]")
    has("asm: MOV [EBX+0x210],1（脏位）", asm, "MOV dword ptr [EBX + 0x210], 0x1")
    has("asm: LEA EAX,[EDI+0x10e]（+0x10e 拷贝对）", asm, "LEA EAX, [EDI + 0x10e]")
    rb = get(raws["e160c"], "read_bytes", "address", "0x6f982dfc")
    check("CCampaignMenu 57 槽表 vt+0x15c 处=字符串数据（非槽）",
          rb.get("bytes_hex", "").startswith("752e6800534b"), rb.get("bytes_hex", "")[:20])
    import struct

    def rd32(va):
        return struct.unpack("<I", pe.read(va, 4))[0]

    check("vftA 0x6f978f38 slot86/87 == 0x6f28be80/0x6f28be60",
          (rd32(0x6f978f38 + 0x158), rd32(0x6f978f38 + 0x15c)) == (0x6F28BE80, 0x6F28BE60))
    check("vftB 0x6f9790b8 slot86/87 == 0x6f09b8b0/0x6f09b8e0（基表=广播 32 族）",
          (rd32(0x6f9790b8 + 0x158), rd32(0x6f9790b8 + 0x15c)) == (0x6F09B8B0, 0x6F09B8E0))
    rtti_data = pe.read(0x6FB89768, 32).split(b"\x00")[0]
    check("RTTI 串 .?AVCCampaignListBoxData@@ @0x6fb89768",
          rtti_data == b".?AVCCampaignListBoxData@@", str(rtti_data))
    tag = pe.read(0x6FB8918C, 40).split(b"\x00")[0]
    check("包装件 RTTI 名 .?AUCListBoxWar3Node@@ @0x6fb8918c",
          tag == b".?AUCListBoxWar3Node@@", str(tag))
    fwd = get(raws["e160f"], "procedure_pseudo_code", "procedure", "0x6f28be60")
    has("槽87=薄转发 → 槽86（vt+0x158）", fwd, "+ 0x158")
    ins = get(raws["e160g"], "procedure_pseudo_code", "procedure", "0x6f28be80")
    for needle, what in (
        ("Ordinal_401(0x10", "AUCListBoxWar3Node 0x10B 分配"),
        ("in_ECX + 0x1e8", "头哨兵/侵入链 +0x1e8"),
        ("in_ECX + 0x1f0) <= param_3", "计数 +0x1f0 界判"),
        ("in_ECX + 0x1f0) = *(int *)(in_ECX + 0x1f0) + 1", "计数自增"),
        ("~uVar1", "~负值哨兵（E-0143 同族）"),
        ("FUN_6f29b880()", "首项自动选中=广播体 32（E-0094）"),
        ("in_ECX + 0x210", "脏位 +0x210"),
    ):
        has("插入体 FUN_6f28be80：%s" % what, ins, needle)
    w("  入队链：FUN_6f28b160 → vftA 槽87 FUN_6f28be60（薄转发）→ 槽86 FUN_6f28be80")
    w("  容器=CCampaignListBox 侵入式双链（AUCListBoxWar3Node 0x10B 包装：{next,prev,item,aux}）；")
    w("  +0x1e8 头哨兵/+0x1f0 计数/+0x1f8·+0x1fc 选中界/+0x21c 追加界；TRefCnt 引用转移 ±1。")
    w("  **勘误级精化（对 E-0159/E-0151「队列」措辞）：+0x1F4=当前选中节点指针、")
    w("   FUN_6f291d50=选中项 getter（node+8=item）——列表盒选择模型，非 FIFO 队列；")
    w("   E-0152 15 容器=15 屏各自列表盒控件；8 消费者=各屏选中项读取面。**")

    # ------------------------------------------------ (2) mode4 tail
    w("")
    w("## (2) 0x6f2eb500 mode4 尾段（零桥，体在 e159d raw）")
    d159 = load_raw(raw_dir, E159D_RAW)
    eb500 = get(d159, "procedure_pseudo_code", "procedure", "0x6f2eb500")
    for needle, what in (
        ('Ordinal_578(local_118,0x104,"Mission%d",0)', '"Mission%d" 节循环'),
        ("atoi(pcVar6)", "key[3] 完成态 atoi"),
        ("FUN_6f214fc0", "进度门"),
        ("Ordinal_506(&DAT_6f982ed0)", "扩展名 A 长度"),
        ("Ordinal_506(&DAT_6f982ed4)", "扩展名 B 长度"),
        ("local_2e4 = 1", "普通战役=mode1"),
        ("local_2e4 = 4", "扩展名命中=mode4"),
        ("0x80 < iVar2", "行上限 0x80"),
    ):
        has("mode4 尾段：%s" % what, eb500, needle)
    w("  Mission%d 逐节：{名1=键0, 名2=键1, 路径=键2, 完成态=键3(atoi)}；")
    w("  扩展名测试（Ordinal_506 尾长 + Ordinal_509 忽略大小写）对 DAT_6f982ed0/ed4")
    w("  双扩展名分流 mode1（战役档）/mode4（扩展名命中）；上限 0x80 行。")

    # ------------------------------------------------ (3) source file
    w("")
    w("## (3) CampaignList 档级来源（双文件定案）")
    ctor = get(raws["e160e"], "procedure_pseudo_code", "procedure", "0x6f2a74f0")
    has("CCampaignMenu ctor：CCampaignMenu::vftable", ctor, "CCampaignMenu::vftable")
    has("ctor：PROFILE 对象 FUN_6f18ae80 → screen+0x408", ctor, "FUN_6f18ae80()")
    has("ctor：in_ECX[0x102] 存 PROFILE（+0x408）", ctor, "in_ECX[0x102] = uVar2")
    has('ctor："CampaignFile_V%d" 版本化名', ctor, '"%s_V%d","CampaignFile",DAT_6fb592f0')
    has("ctor：FUN_6f324ad0 解析", ctor, "FUN_6f324ad0(0)")
    has("ctor：FUN_6f18b1d0(0) 装载", ctor, "FUN_6f18b1d0")
    fb = get(raws["e160g"], "procedure_pseudo_code", "procedure", "0x6f20db00")
    has("写侧：'%sSave\\\\Profile%d' 空位搜索", fb, '%sSave\\\\Profile%d')
    has("写侧：上限 100000", fb, "100000")
    has("写侧：'Profile%d' 档名", fb, '"Profile%d"')
    has("写侧：'%s\\\\Campaigns.w3p' 落名", fb, '%s\\\\Campaigns.w3p')
    has("写侧：Ordinal_401(0x488,…)", fb, "Ordinal_401(0x488")
    has("写侧：Ordinal_501(iVar1,ECX,100)", fb, "Ordinal_501(iVar1,in_ECX,100)")
    w("  读侧=MPQ 资产档：CCampaignMenu ctor 以 \"CampaignFile_V%d\" 版本化名（DAT_6fb592f0）")
    w("    解析（FUN_6f324ad0，E-0134/E-0156 版本化名族）→ FUN_6f18b1d0(0) 装载进 screen+0x408 PROFILE。")
    w("  写侧=玩家存档：FUN_6f20db00 在 %sSave\\Profile%d 找空位（<100000），")
    w("    0x488B 进度对象 + Campaigns.w3p 落名（写路径 FUN_6f2199e0/6f211aa0）。")

    # ------------------------------------------------ (4) auxiliary bodies
    w("")
    w("## (4) 辅助体")
    c11 = get(raws["e160b"], "procedure_pseudo_code", "procedure", "0x6f2b4b50")
    for needle in ("param_1 == -3", "FUN_6f2eae90(&DAT_6fbe5388)", "param_1 == -2",
                   "FUN_6f2eac70()", "FUN_6f2b0110(param_1)", "FUN_6f2eb500(uVar1)"):
        has("case11 体：%s" % needle, c11, needle)
    res = get(raws["e160c"], "procedure_pseudo_code", "procedure", "0x6f2b0110")
    has("章节解析体 FUN_6f2b0110：CampaignList 计数+跳空+取值", res, 'FUN_6f18afa0("CampaignList")')
    idx = get(raws["e160d"], "procedure_pseudo_code", "procedure", "0x6f2b0070")
    has("章节号反查 FUN_6f2b0070：Ordinal_509 忽略大小写比对", idx,
        "Ordinal_509(param_1,pcVar2,0x7fffffff)")
    cnt = get(raws["e160b"], "procedure_pseudo_code", "procedure", "0x6f189710")
    has("节计数=链表步进（E-0026 同形）", cnt, "+ 0x1c")
    callers = get(raws["e160d"], "procedure_callers", "procedure", "0x6f18b1d0")
    got = sorted(c.lower() for c in (callers or []))
    check("FUN_6f18b1d0 callers == 18（含 ctor 0x6f2a74f0/[Skins] 0x6f32a2b0/glue-data 0x6f30e540）",
          len(got) == 18 and "0x6f2a74f0" in got and "0x6f32a2b0" in got
          and "0x6f30e540" in got, str(len(got)))
    refresh = get(raws["e160c"], "procedure_pseudo_code", "procedure", "0x6f2e25e0")
    for needle in ("+ 0x140", "+ 0x144", "+ 300", "FUN_6f0bd7c0", "FUN_6f0bd630"):
        has("刷新体 FUN_6f2e25e0：%s" % needle, refresh, needle)
    ss = get(raws["e160c"], "search_strings", "pattern", "CampaignList")
    s = json.dumps(ss, ensure_ascii=False)
    check("串面：CampaignList@0x6f96fc94 + CampaignListBox@0x6f97c1d0 + RTTI@0x6fb89768",
          '"0x6f96fc94"' in s and '"0x6f97c1d0"' in s and '"0x6fb89768"' in s)
    w3p = get(raws["e160d"], "search_strings", "pattern", "w3p")
    check("'%s\\\\Campaigns.w3p' @0x6f9701a8 唯一引用 0x6f20dc1e",
          '"0x6f9701a8"' in json.dumps(w3p, ensure_ascii=False))

    # ------------------------------------------------ footer
    w("")
    w("=" * 78)
    w("checks: %d/%d passed" % (sum(1 for _, ok, _ in CHECKS if ok), len(CHECKS)))
    for name, ok, detail in CHECKS:
        w("  [%s] %s%s" % ("PASS" if ok else "FAIL", name,
                           (" -- " + detail) if (detail and not ok) else ""))
    w("")
    w("open items: DAT_6f982ed0/0x6f982ed4 两扩展名字面（零桥可读，写码刀顺手）；")
    w("  CCampaignListBox 基/派双表 RTTI 精名（COL 0x6fa7f8e4/0x6fa7f94c TD 链）；")
    w("  CampaignFile_V%d 资产档在 MPQ 内的实际路径（语料面 war3.mpq 按名 extract 可证）。")
    text = "\n".join(lines) + "\n"
    open(out_path, "w", encoding="utf-8", newline="\n").write(text)
    print("sha256(summary) =", hashlib.sha256(text.encode()).hexdigest())
    bad = [c for c in CHECKS if not c[1]]
    print("checks: %d/%d passed" % (len(CHECKS) - len(bad), len(CHECKS)))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
