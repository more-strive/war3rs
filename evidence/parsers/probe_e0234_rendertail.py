# -*- coding: utf-8 -*-
"""E-0234 FrameUI 文本/纹理渲染尾段取证班·机械复核探针（2026-11-15）。

输入：evidence/raw/out-*e0234{a..f}-*.json 六份（共享驱动热桥 game127 会话产物）。
断言面：九事实（阴影提交端/TEXTBLOCK 绘制体/相对单位换算器/片元矩阵栈/
批容器赋值器/设备带快照/kerning 表/FT 虚分派桩/vtable 与类层）+ 溯源门
（subject digest 全 e04d1716…）。双跑同哈希纪律循 E-0150。

用法：python -I evidence/parsers/probe_e0234_rendertail.py
退出码 0=全过；摘要出 summaries/e0234-rendertail.txt（--summary 开关）。
"""
import json
import glob
import hashlib
import sys
import os

DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
HERE = os.path.dirname(os.path.abspath(__file__))
RAWS = os.path.join(HERE, "..", "raw")
SUMM = os.path.join(HERE, "..", "summaries", "e0234-rendertail.txt")

CHECKS = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        print(f"FAIL: {name} {detail}")


def load_calls():
    """raw 文件名后缀 -> {tool: [normalized_result…]}（subject digest 溯源门）。"""
    out = {}
    for path in sorted(glob.glob(os.path.join(RAWS, "out-*e0234*.json"))):
        tag = os.path.basename(path).split("-")[2]  # e0234a..f
        d = json.load(open(path, encoding="utf-8"))
        for r in d.get("results", []):
            res = r.get("result")
            if not isinstance(res, dict):
                continue
            for c in res.get("content", []):
                try:
                    j = json.loads(c["text"])
                except Exception:
                    continue
                nr = j.get("normalized_result", j)
                subj = j.get("subject", {})
                dg = subj.get("digest", {}).get("sha256", "")
                if dg:
                    check(f"{tag}:subject-digest", dg == DIGEST, dg[:16])
                tool = r["call"]["tool"]
                out.setdefault((tag, tool), []).append(nr)
    return out


def bodies(b):
    """batch_decompile normalized_result -> {FUN_name: pseudocode}。"""
    out = {}
    for nr in b:
        for it in nr.get("items", []):
            p = it.get("procedure", {})
            nm = p.get("name") if isinstance(p, dict) else None
            if nm and it.get("status") == "ok":
                out[nm] = it.get("pseudocode") or ""
    return out


def main():
    data = load_calls()
    B = bodies(data.get(("e0234b", "batch_decompile"), []) +
               data.get(("e0234c", "batch_decompile"), []) +
               data.get(("e0234e", "batch_decompile"), []) +
               data.get(("e0234f", "batch_decompile"), []))

    # ── 事实③ 相对单位换算器（6f17f6e0 内三连调） ──
    pc = B.get("FUN_6f78a220", "")
    check("f3:78a220-div-0.8", "0.8" in pc and "param_1 / 0.8" in pc.replace("  ", " "))
    check("f3:78a220-div-0.6", "param_2 / 0.6" in pc.replace("  ", " "))

    # ── 事实④ 片元矩阵栈（E-0223 未决⑥） ──
    pc = B.get("FUN_6f12f2f0", "")
    check("f4:f2f0-stack-dat", "DAT_6fbee648" in pc)
    check("f4:f2f0-push-0xc", "DAT_6fbee648 + 0xc" in pc and "= DAT_6fbee648 + -0xc" in pc)
    check("f4:f2f0-top-copy", ("+ 0x90" in pc) and ("+ 0x64" in pc or "100)" in pc))
    check("f4:f2f0-bit4-write", "0xfffffffb" in pc and "| 4" in pc)
    check("f4:f2f0-gate-0x10", "& 0x10" in pc and "FUN_6f12e900" in pc and "FUN_6f12eb70" in pc)
    check("f4:e840-arena", "DAT_6fbc6b78" in B.get("FUN_6f12e840", ""))
    check("f4:e820-index-base", "DAT_6fbc6b70" in B.get("FUN_6f12e820", ""))

    # ── 事实⑤ 批容器赋值器（E-0223 未决⑤ 结构面） ──
    pc = B.get("FUN_6f12cfb0", "")
    check("f5:cfb0-c3vector", "AVC3Vector" in pc and "param_1 * 0xc" in pc)
    check("f5:cea0-u16-index", "param_1 * 2" in B.get("FUN_6f12cea0", ""))
    pc = B.get("FUN_6f13beb0", "")
    check("f5:beb0-two-grows", pc.count("FUN_6f0e0490") == 2)
    check("f5:beb0-x4-offset", "* 4.0" in pc)
    check("f5:beb0-dtor-tail", "FUN_6f1249d0" in pc and "FUN_6f13b940" in pc)

    # ── 事实⑥ 设备带快照（E-0224 未决 g 收窄） ──
    pc = B.get("FUN_6f0e4d00", "")
    check("f6:4d00-fields", "+ 0xac" in pc and "+ 0xcc" in pc and "+ 0xd0" not in pc.replace("+ 0xd0\"", ""))
    check("f6:7370-dims", "+ 0xe4" in B.get("FUN_6f0e7370", "") and "+ 0xf8" in B.get("FUN_6f0e7370", ""))
    check("f6:3ab0-tailjump", "FUN_6f0e7370" in B.get("FUN_6f0e3ab0", ""))

    # ── 事实⑦ kerning 表（E-0224 未决 f 收口） ──
    pc = B.get("FUN_6f0d8370", "")
    check("f7:8370-table", "DAT_6f95d6a0" in pc and "2 < uVar2" in pc.replace("  ", " "))

    # ── 事实⑧ FT 虚分派桩（E-0217 未决②收口） ──
    pc = B.get("FUN_6f7c1980", "")
    check("f8:1980-vdispatch", "+ 0x60" in pc and "+ 0x54" in pc)
    pc = B.get("FUN_6f7c1ac0", "")
    check("f8:1ac0-vdispatch", "+ 0x58" in pc)
    check("f8:1ac0-pad64", "+ 0x20 & 0xffffffc0" in pc.replace("  ", " "))

    # ── 事实⑨ vtable 与类层 ──
    rb = data.get(("e0234c", "read_bytes"), [])
    check("f9:readbytes-present", len(rb) == 1)
    if rb:
        import struct
        hx = rb[0].get("bytes_hex", "")
        raw = bytes.fromhex(hx)
        slots = [struct.unpack("<I", raw[i * 4:i * 4 + 4])[0] for i in range(8)]
        want = [0x6F17E710, 0x6F17EDB0, 0x6F0E1CF0, 0x6FA7401C,
                0x6F17EDD0, 0x6F17EE00, 0x6F17E660, 0x6F17E980]
        check("f9:vtable-slots", slots == want, [hex(s) for s in slots])
        tail = raw[32:]
        check("f9:cache-key-fmt", b"%s-%d-%f" in tail)
        check("f9:hextblock-str", b"HTEXTBLOCK" in tail and b"TextBlock.cpp" in tail)
    an = data.get(("e0234c", "address_name"), [])
    check("f9:614-name", an and "HTEXTBLOCK" in json.dumps(an))
    asm = data.get(("e0234b", "procedure_assembly"), [])
    check("f9:ctor-vt-imm", asm and "0x6f9645dc" in json.dumps(asm))

    # 槽位体（e0234d）
    D = bodies(data.get(("e0234d", "batch_decompile"), []))
    pc = D.get("FUN_6f17e710", "")
    check("f9:slot0-dtor-chain", "TEXTBLOCK::vftable" in pc and "CHandleObject::vftable" in pc
          and "FUN_6f0cee40" in pc)
    check("f9:slot5-hashobj", "FONTHASHOBJ::vftable" in D.get("FUN_6f17ee00", ""))

    # ── 事实①② 提交端与绘制体 ──
    pc = B.get("FUN_6f0dc380", "")
    check("f1:shadow-color-concat", "CONCAT13(*(undefined1 *)(in_ECX + 0x2f)" in pc.replace("  ", " "))
    check("f1:shadow-gate-1c", "+ 0x1c) != 0" in pc.replace("  ", " "))
    check("f1:two-draw-calls", pc.count("FUN_6f0e35b0") == 2)
    check("f1:shadow-first", pc.index("&local_18,0,0,0") < pc.index("iVar1 + 0x30"))
    check("f1:fixedcolor-gate", "& 8) == 0" in pc.replace("  ", " ") and "in_ECX + 0x2c" in pc)
    check("f1:italic-state-sel", "0x11" in pc and "0x1f" in pc and "& 0x80" in pc)
    check("f1:font-glyph-tex", "+ 0x1d0" in pc and "+ 0x44)" in pc)
    pc = B.get("FUN_6f0dee80", "")
    check("f2:draw-body", "FUN_6f0e3ab0" in pc and "FUN_6f0d6990" in pc
          and "FUN_6f0d6aa0" in pc and "FUN_6f0dc380" in pc)
    check("f2:dirty-flush", "FUN_6f0d7e30" in pc and "+ 0x80" in pc)
    check("f2:int-float-table", "DAT_6f9517c0" in pc)
    check("f2:da250-floor", "2.0 /" in B.get("FUN_6f0da250", "") and "0xfffffffb" not in B.get("FUN_6f0da250", ""))
    check("f2:6990-projmat", "FUN_6f0d30f0" in B.get("FUN_6f0d6990", ""))

    # ── 调用图/xrefs 溯源（e0234a） ──
    xr = data.get(("e0234a", "xrefs"), [])
    check("xa:6650-two-sites", xr and xr[0] == ["0x6f0cea99", "0x6f0d8081"])
    if len(xr) > 1 and isinstance(xr[1], list):
        head4 = xr[1][:4] == ["0x6f0d66f0", "0x6f0decc9", "0x6f0decd3", "0x6f13bf26"]
        check("xa:0490-many-sites", head4 and len(xr[1]) >= 10,
              f"total={len(xr[1])}")  # 共享池扩体：首四站+6f13/6f37/6f6e/6f71 等带十余站
    else:
        check("xa:0490-many-sites", False)
    cg = data.get(("e0234a", "get_call_graph"), [])
    ok = False
    if cg:
        g = cg[0].get("graph", {})
        e0 = g.get("0")
        ok = bool(e0) and e0[0].get("address") == "0x6f0d9180" and e0[0].get("calls") == ["0x6f0d7e30"]
    check("xa:9180-caller-d7e30", ok)

    passed = sum(1 for _, okk, _ in CHECKS if okk)
    print(f"PASS {passed}/{len(CHECKS)}")
    if "--summary" in sys.argv:
        write_summary(passed)
    return 0 if passed == len(CHECKS) else 1


def write_summary(passed):
    lines = [f"E-0234 FrameUI 文本/纹理渲染尾段取证班·机械复核摘要（断言 {passed}/{len(CHECKS)} PASS）",
             f"目标：Game.dll sha256 {DIGEST}", "",
             "## 事实① 阴影提交端 FUN_6f0dc380（E-0224 未决 h 收口）",
             "影先主后逐条目：entry+0x1c≠0 → 6f0e35b0(0xc, 状态块, 色=&local_18【CONCAT13(ctx+0x2f 基 alpha 字节, ctx+0x30 影色 RGB)】, …, entry+0x40, 8) 先发；主 pass 色=¬(ctx+0x70&8)?entry+0x30 逐顶点色数组(计 4):ctx+0x2c 基色(计 0, FIXEDCOLOR)。",
             "斜体门：ctx+0x70&0x80 → 渲染态 DAT_6fbc53b8=0x11，否则 0x1f；DAT_6fbc53cc=2。逐字形纹理柄=*(ctx+0x44 + 0x1d0 + 条目序×0x20)→DAT_6fbc53c4（字体对象内嵌页表）。",
             "## 事实② TEXTBLOCK 绘制体 FUN_6f0dee80+触发族",
             "6f0dee80=脏 flush(+0x80→6f0d7e30)→设备尺寸 6f0e3ab0→恒等/贴矩形矩阵（6f0d6aa0 缩放 w−x0,h−y0）→6f0d6990（层投影矩阵构建：6f7712e0×4 链+int→float 表 0x6f9517c0 {0.0,2^32} 无符号校正+6f0d30f0——E-0233「投影矩阵」定性对合）→6f0dc380 提交。",
             "触发族：6f0dfc50(间距)/6f0dfcd0(基色+min alpha 钳)/6f0e0710(+0x28 影偏 z? |=0x2000) 变值→6f0d7e30 重执行；6f0da250=FIXEDSIZE(&4)→6f0cf000+行高=max(+0x18, 2.0/(DAT_6fbbd358+表))；6f0dee20=6f0d6880/6f0dc380/6f0df940 变体。",
             "## 事实③ 相对单位换算器 FUN_6f78a220", "6f17f6e0 三连调（原点/宽/高）＝x/0.8、y/0.6（800/1000、600/1000 参考分辨率——px→FDF 相对单位除法器）。",
             "## 事实④ 片元矩阵栈（E-0223 未决⑥ 收口）", "FUN_6f12f2f0=DAT_6fbee648 矩阵栈 push（12 dword 拷至 +0xc 槽并步进）/top 12 dword→this+0x64..0x90/this+0x94 位 4 写/位 0x10 门→FUN_6f12e900（逐片变换路）/FUN_6f12eb70（纯矩阵栈路）/pop −0xc；矩阵算术叶=FUN_6f12e870/FUN_6f780120；顶点池 arena=6f12e840（DAT_6fbc6b78 bump+6f12fe10 扩）；索引基址=6f12e820（DAT_6fbc6b70+i*4）。",
             "## 事实⑤ 批容器赋值器（E-0223 未决⑤ 结构面）", "6f12cfb0=C3Vector 数组赋值（RTTI 串 6fb7df54，0xc 步进逐顶点拷）；6f12cea0=u16 索引赋值（×2）；6f13beb0=MDL 条带一次性提交+析构（6f0e0490×2 双池扩+×4.0 偏移+索引对 i/i+count+尾 6f13b940/6f1249d0 析构——beam/条带族非文本面，caller=0x6f13b68d 单站）。",
             "## 事实⑥ 设备带快照（E-0224 未决 g 收窄）", "6f0e2da0=薄包装（已档）；6f0e4d00=管理器字段快照 this+0xac/+0xb0/+0xb4/+0xb8/+0xbc/+0xc0/+0xc4/+0xc8/+0xcc(+0xd0) 10 dword；6f0e3ab0→尾跳 6f0e7370=设备尺寸出参 this+0xe4..0xf8 六 dword——带结构闭合，管理器字段写方沿留。",
             "## 事实⑦ kerning 对表（E-0224 未决 f 收口）", "FUN_6f0d8370=DAT_6f95d6a0 三槽线性查表（条目 {key1,key2,value} stride 3 dword，≤3 次探查，miss 返 0）。",
             "## 事实⑧ FT 包装带（E-0217 未决②收口为虚分派桩）", "6f7c1980/6f7c1ac0=纯间接调用桩：face+0x60→+0x14→vtable 槽 0x54/0x58——load/render 旗标在驱动对象 vtable 后不可见（静态面收口）；6f7c1ac0 位图尺寸查询含 +0x20 后 &~0x3F 的 64 字节圆整（param_2 模式门）。",
             "## 事实⑨ TEXTBLOCK vtable=0x6f9645dc（6f17f6e0 ctor MOV 立即数直证）",
             "8 槽：[0]6f17e710 标量析构（链 TEXTBLOCK::vftable→6f0cee40→CHandleObject::vftable——类层 CHandleObject←TEXTBLOCK←具体柄）[1]6f17edb0 删除析构 [2]6f0e1cf0 return0 [3]0x6fa7401c（反编译 error=thunk/跨带）[4]6f17edd0 FONTHASHOBJ 释放 [5]6f17ee00 哈希节点插入（Ordinal_401(p+0x24)+链拼接，AUFONTHASHOBJ 断言）[6]6f17e660 [7]6f17e980 复位。无绘制槽——绘制由 6f0dee80 驱动（caller 链 6f0c1500/6f0aa2d0）。vtable 后随 '%s%d%f' 缓存键+'HTEXTFONT'/'HTEXTBLOCK'/'TextBlock.cpp' 串；0x6f964614='HTEXTBLOCK' 注册名串。",
             "## 调用图/xrefs", "6f0d9180 唯一 caller=6f0d7e30（da630 同步内联执行链）；6f0d6650 恰两站={6f0cea99 影 setter, 0x6f0d8081∈d7e30 尾门}；6f0e0490=共享池扩体十余站（首四={6f0d66f0∈6f0d6650, 6f0decc9/6f0decd3∈6f0dec10 带, 6f13bf26∈6f13beb0}，余布 6f13/6f37/6f6e/6f71 带——条带/粒子族共用顶点池）。",
             "## 未决（新）", "a) 6f0e35b0/6f0e3520/6f0e3670 提交原语族逐参（本刀面外——GL 顶点流/纹理绑定的参数面）；b) 管理器 +0xac..0xf8 字段写方（设备带生产端）；c) 6f7712e0 三形（e1200 哈希/d7e30 行数/6990 链式 int）一体多用形态；d) 0x6fa7401c thunk 目标；e) entry+0x40 顶点指针与 6f0d6650 dst(+0x20)/src(+0x10) 的指针供给关系（6f0e0490 池位序推断级）。",
             "## 适用范围", "静态语义面（桥伪码+vtable 字节直读+xrefs/调用图）；运行期（矩阵值/批时序/GL 状态落点）不触及。"]
    text = "\n".join(lines) + "\n"
    open(SUMM, "w", encoding="utf-8", newline="\n").write(text)
    print("summary sha256:", hashlib.sha256(text.encode("utf-8")).hexdigest())


if __name__ == "__main__":
    sys.exit(main())
