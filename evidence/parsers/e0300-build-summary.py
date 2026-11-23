#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-build-summary.py — E-0300 增补三摘要构建（零桥只读，确定性输出，双跑同哈希）。

版本: v1 2026-11-23（E-0300 增补三取证窗 w41 R6）
输入: evidence/raw 下本窗 8 发 raw（文件名固定）+ 在档旧 raw（体取最长伪码）。
输出: evidence/summaries/e0300-geoset-cliff.txt（UTF-8 LF）；stdout 打印产物 SHA-256。
纪律: 逐发核对 results[].call / isError / subject.digest.sha256；isError 或 subject 不符即失败。
用法: python -I e0300-build-summary.py [输出路径]
"""
import hashlib
import importlib.util
import json
import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("e0300_rawindex", HERE / "e0300-rawindex.py")
ri = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(ri)
RAW = ri.RAW

SUBJECT = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
WINDOW_RAW = [
    ("job-e0300e0-session.json", "out-20261123022233-e0300e0-session-0tnp.json", "会话目标核对"),
    ("job-e0300e-discover.json", "out-20261123022315-e0300e-discover-5jkz.json", "发现批：调用站宿主/xrefs/签名搜索/2 asm"),
    ("job-e0300f-resolve.json", "out-20261123022549-e0300f-resolve-qix8.json", "宿主解析+xrefs+搜索语义校验"),
    ("job-e0300g-writers.json", "out-20261123022748-e0300g-writers-klrv.json", "主反编译批 20 体+2 asm"),
    ("job-e0300h-cellchain.json", "out-20261123023646-e0300h-cellchain-ro75.json", "cell 带全链 30 体+5 asm+0x1c 步用户全谱"),
    ("job-e0300i-placement.json", "out-20261123024148-e0300i-placement-dxzt.json", "放置/装载链 33 体+静态表读字"),
    ("job-e0300j-drawpins.json", "out-20261123025345-e0300j-drawpins-z3sw.json", "绘制带 asm 钉定+方位表+25 体"),
    ("job-e0300k-quadstream.json", "out-20261123025708-e0300k-quadstream-4upz.json", "全局 quad 流写方 7 体+签名搜索"),
]

PSEUDO_GROUPS = [
    ("A. 两洞写方（Terrain geoset 构建/填充）", [
        "0x6f72a230", "0x6f72a590", "0x6f718400", "0x6f740ac0", "0x6f740cb0", "0x6f740da0",
        "0x6f741610", "0x6f729b80", "0x6f71e7e0", "0x6f7431c0", "0x6f7433c0", "0x6f743c60",
        "0x6f743d70", "0x6f7433d0", "0x6f72d060", "0x6f732f20", "0x6f72e020", "0x6f72cf30",
        "0x6f72e0f0", "0x6f715510"]),
    ("B. 槽表与 geoset 缓存", [
        "0x6f7131c0", "0x6f725f70", "0x6f723170", "0x6f734ec0", "0x6f70e030", "0x6f720a80",
        "0x6f720b00", "0x6f738950", "0x6f72f1e0", "0x6f72ee30", "0x6f7312e0", "0x6f73b9e0",
        "0x6f734820"]),
    ("C. 逐帧链与脏位", [
        "0x6f714d10", "0x6f721cd0", "0x6f721a50", "0x6f721b70", "0x6f741770", "0x6f741fd0",
        "0x6f73ed70", "0x6f73d9f0", "0x6f721680", "0x6f725030", "0x6f726430", "0x6f726500",
        "0x6f73a830", "0x6f721020"]),
    ("D. 绘制带", [
        "0x6f7376e0", "0x6f737860", "0x6f7377b0", "0x6f737470", "0x6f73de20", "0x6f73de40",
        "0x6f7370a0", "0x6f736c20", "0x6f737500", "0x6f737620", "0x6f737960", "0x6f72f790",
        "0x6f72f6e0", "0x6f705090", "0x6f704950", "0x6f704970", "0x6f0e3500", "0x6f0e34c0",
        "0x6f0e34f0", "0x6f0e5c20", "0x6f0e7040", "0x6f0e55e0"]),
    ("E. CliffModel 链（cliff/water/CliffDoodad 三生产方+挂接+纹理）", [
        "0x6f713700", "0x6f731960", "0x6f733f70", "0x6f742080", "0x6f748610", "0x6f748ed0",
        "0x6f748380", "0x6f725bc0", "0x6f732fa0", "0x6f733040", "0x6f726e20", "0x6f726e80",
        "0x6f726c70", "0x6f725990", "0x6f726570", "0x6f712360", "0x6f712950", "0x6f725350",
        "0x6f73f750", "0x6f73f610", "0x6f72f0c0", "0x6f7209f0", "0x6f733230", "0x6f6c8d00",
        "0x6f713e40", "0x6f722f10", "0x6f73ee20", "0x6f743bf0", "0x6f72ee70", "0x6f715ff0",
        "0x6f717820", "0x6f715bd0"]),
]

ASM_ITEMS = [
    ("0x6f7131c0", "e", None), ("0x6f713700", "e", None), ("0x6f72a590", "g", None),
    ("0x6f7377b0", "h", None), ("0x6f737860", "h", None), ("0x6f740ac0", "h", None),
    ("0x6f740cb0", "h", None), ("0x6f721cd0", "h", None), ("0x6f736c20", "j", None),
    ("0x6f737500", "j", None), ("0x6f737960", "j", None), ("0x6f71e7e0", "k", ("head", 44)),
    ("0x6f726c70", "j", ("tail", 14)),
]

HEADER = """E-0300 增补三 摘要（2026-11-23 w41 R6 取证窗；自足版，事实全文见 docs/evidence/e0300.md「增补三」）
目标 Game.dll e04d1716…b09d0c3a（共享热桥不切目标，8 发零 isError）。
对象=对局地形「Terrain geoset」两洞写方（0x1c 步条目/0x4c 槽 cell 域）+W3 消费契约。

核心定谳：
1. 两洞同一写方：FUN_6f72a230=TerrainModel geoset 构建体（引擎调试串
   "Terrain geoset cache: %d del, %d load, mem - %d used / %d alloc (%.1f%%)"）。
   洞①：0x1c 条目数组宿主=TerrainModel+4 {+4 容量,+8 计数,+0xc 数组,+0x10 粒度}
   （ctx+0x104 数组 0x94 步元素=TerrainModel，RTTI "AUTerrainModel"；旧称 vc/块）；
   FUN_6f73b9e0(0) 清计数后逐「同纹理游程」内联 push（增长 FUN_6f734820），条目填充
   FUN_6f72a590。条目 {+0 纹理对象,+4 字节 tile 序号(空 0xf0/越界 0xff),+8 容器
   {+8 容量,+0xc 游程长,+0x10 int 数组指针,+0x14 粒度},+0x18 槽号}。
   洞②：0x4c 槽 {+0 占用,+4 设备 VB 句柄,+8 顶点格式签名(分配器实参 3),
   +0xc/+0x10/+0x14 位置流 头/顶点数/数据(12B xyz),+0x1c/+0x20/+0x24 法线流(12B),
   +0x2c/+0x30/+0x34 UV 流(8B),+0x3c/+0x40/+0x44/+0x48 索引 容量/数/u16 指针/粒度}；
   填充体=FUN_6f740ac0(位置+法线)/FUN_6f72a590·FUN_6f718400(UV+索引)/
   FUN_6f740cb0(条目槽自块级槽按线性格序拷贝)/FUN_6f741610(上 GPU)。
   槽表宿主=*(this+0x14c) {+0 标志,+4 容量,+8 计数,+0xc 表指针,+0x10 粒度}。
2. 触发时序：构造 FUN_6f73d9f0 置脏 0x8000；装载后 FUN_6f7249c0(零 xref 疑虚方法)
   →FUN_6f72ee30 对全部 +0==−1 的块 FUN_6f72f1e0(=FUN_6f72a230+FUN_6f718400)；
   逐帧 FUN_6f714d10→FUN_6f721cd0：头 FUN_6f738950（不可见块 FUN_6f720b00 释放槽、
   可见块且 +0==−1 惰性构建、占用<30% 触发整理）→可见块脏位分派 FUN_6f721a50
   （bit4→FUN_6f741980+FUN_6f72a230+FUN_6f742430；0x8000→FUN_6f721680+FUN_6f717820
   +FUN_6f72f1e0）。FUN_6f721b70=可见块收集（ctx+0x114 表；+0x4e bit1 已建/bit0 可见）。
3. 数据源：TerrainVertex(ctx+0xe4,0x1c 步,RTTI "AVTerrainVertex")：+8 字节=地面 tile
   （高 nibble，==0xe 取低 nibble；FUN_6f7433d0）、+9 字节=变体位（&0x1f）、+0xa 字节
   {低 nibble 层号,高 nibble cliff/water tile 号}、+0xc u16 位域（bit1/2/3）、
   +0x10..+0x18 法线三浮点。每格 4 角 tile 号升序（FUN_6f71e7e0）→首层=底 tile
   （rec+9 bit0→角掩码 0xf 全覆盖），其余=过渡层（角掩码 bit1=TL,bit0=TR,bit3=BR,
   bit2=BL）。CellInfo+8 纹理对象=ctx+0xf4[tile×0x10]+4（地图地面 tile 表，计数 ctx+0xf0；
   越界=纯色桶 FUN_6f703b80+序号 0xff）。UV：P=0x40>>(this+0x960&31)，
   F=SortableTile+4（低 2 位象限、bit8 扩展宽、bit9 半区偏移、bits2-7 V 偏移），
   角序表 [2,3,0,1]（V 镜像序），内缩表 DAT_6fb6a62c/64c=[1,-1,…]/256。
4. 绘制带（asm 级）：FUN_6f7377b0 地面游程：纹理 ECX=条目+0（首条目 fmt=0/后续 2，
   EDX=0）→FUN_6f0e35b0(ECX=cell+0x10 顶点数,EDX=cell+0x14 位置,0xc,cell+0x24 法线,
   0xc,0,0,0,0,cell+0x34 UV,8,0,0)→FUN_6f705090(idx=cell+0x44,0,conv,ctx+0x95c)
   前置 ECX=3/EDX=cell+0x40。FUN_6f736c20 cliff 面：每组 FUN_6f704950(ECX=outer[0]
   纹理值,fmt 2)，inner 项 {+0 mode,+0xc count,+0x10 索引,+4 设备缓冲→FUN_6f0e3500
   =设备 vt 槽 40}。FUN_6f737500 水面：纹理=*[*(model+0x78)+8]（FUN_6f704970），
   块级 quad idx=model+0x84/count=model+0x80，节点 UV=+0x64。FUN_6f737960 层环：
   纹理=FUN_6f72f790 出参 lt[+0x144][lt[+0x178]]，+0x154=fmt 栈参、+0x158→EDX；
   全局流 this+0x740(位置=层对象位置+lt+0x164)/+0x750(UV=层对象 UV+lt+0x15c/+0x160)
   /+0x760(逐顶点颜色 FUN_6f63e110)。
5. CliffModel 链（0x24 条目,RTTI "AUClliffModel"）：三生产方 FUN_6f713700(cliff)/
   FUN_6f712950(water 斜坡)/FUN_6f715d20(CDoodad) 均 FUN_6f748610 按名装载+
   FUN_6f731960 取条目+FUN_6f748ed0 搬链；FUN_6f742080 变换放置（方位表
   0x6fa58408 16×0x18 {code[4],码2[4],int,int,dx,dy}：(dx,dy)×128+格原点，
   z=min 层号×32+DAT_6fbede6c，rot=DAT_6fb6a66c×-90°）；FUN_6f748380 把组槽号
   ==0xb 的纹理值换成 FUN_6f725bc0(变体)=ctx+0x134[变体×0x150]+4。模型名=
   "Doodads\\Terrain\\%s\\"+tileset+0x22c+code(R→L)+变体+".mdl"。

勘误候选（E-0300 既有判读，asm 级，详见档）：0x24 条目 +4=x/+0x10 字节=1（非
"+4=1"）；cell+0x44=索引缓冲、+0x40=索引数（非"纹理/门"）；TerrainModel+0x80/+0x84
=索引数/索引指针（非"水面门/纹理"）；FUN_6f6c8d00=4 字符码转串（非装载核）；
层表+0x154=fmt（非纹理槽）；槽+4=设备 VB 句柄、FUN_6f0e3500=vt 槽 40（非"模型带"）；
节点+0x64=UV 流（非"顶点流"）；FUN_6f7377b0=地面 tile 游程绘制体（非"过渡单 cell"）。

未决：脏位 4 置位方（在库伪码零命中）；TerrainModel+0x78 写方；层表装载写方；
CliffModel 文件体→节点内部生成方；FUN_6f727010/FUN_6f72d1d0 内部；FUN_6f71d880/
FUN_6f715d20 判读（raw 在档）；运行期取值（ctx+0x960/0x150、能力位 DAT_6fbedf20/28、
conv/fmt 应用侧语义）。

================================================================================
"""


def load(name):
    return json.loads((RAW / name).read_text(encoding="utf-8"))


def results(d):
    out = []
    for r in d.get("results", []):
        if r.get("isError"):
            raise SystemExit(f"isError in {r.get('call')}")
        payload = None
        for c in (r.get("result") or {}).get("content", []) or []:
            try:
                p = json.loads(c.get("text", ""))
            except Exception:
                continue
            if isinstance(p, dict):
                payload = p
                break
        if payload is None:
            raise SystemExit(f"empty payload for {r.get('call')}")
        subj = payload.get("subject") or {}
        if subj and (subj.get("digest") or {}).get("sha256") not in (None, SUBJECT):
            raise SystemExit("subject mismatch")
        out.append((r["call"]["tool"], r["call"].get("args") or {}, payload))
    return out


def main():
    out_path = Path(sys.argv[1]) if len(sys.argv) > 1 else (ri.ROOT / "evidence" / "summaries" / "e0300-geoset-cliff.txt")
    ri.scan()
    parts = [HEADER]
    # ---- raw 清单 ----
    parts.append("一、本窗 raw 清单（8 发；SHA-256）\n")
    loaded = {}
    for job, raw, note in WINDOW_RAW:
        data = (RAW / raw).read_bytes()
        rs = results(json.loads(data.decode("utf-8")))
        loaded[raw] = rs
        parts.append(f"  {raw}\n    job=evidence/jobs/{job} sha256={hashlib.sha256(data).hexdigest()} calls={len(rs)} {note}\n")
    # ---- xrefs/resolve 表 ----
    parts.append("\n二、xrefs / 宿主解析 / 签名搜索（本窗 8 发全表）\n")
    for raw, rs in loaded.items():
        for tool, args, payload in rs:
            nr = payload.get("normalized_result")
            if tool == "xrefs" and isinstance(nr, list):
                parts.append(f"  xrefs {args.get('address')}: {' '.join(nr) if nr else '(无)'}\n")
            elif tool == "resolve_containing_procedure" and isinstance(nr, dict) and nr.get("found"):
                pr = nr["procedure"]
                parts.append(f"  resolve {args.get('address')} -> {pr['name']} @ {pr['address']} bytes={pr['body'].get('total_bytes')}\n")
            elif tool == "search_bytes" and isinstance(nr, dict):
                m = nr.get("matches") or []
                parts.append(f"  search '{args.get('pattern')}' mask={args.get('mask')} {args.get('start')}..{args.get('end')} n={len(m)} complete={nr.get('complete')}\n")
                if m:
                    parts.append("    " + " ".join(str(x.get("address")) for x in m) + "\n")
    # ---- 静态表 ----
    parts.append("\n三、静态表解码（read_bytes）\n")
    rb = {}
    for raw, rs in loaded.items():
        for tool, args, payload in rs:
            if tool == "read_bytes" and isinstance(payload.get("normalized_result"), dict):
                rb[args["address"]] = bytes.fromhex(payload["normalized_result"]["bytes_hex"])

    def ints(b):
        return [struct.unpack_from("<i", b, k)[0] for k in range(0, len(b) - 3, 4)]

    def flts(b):
        return [struct.unpack_from("<f", b, k)[0] for k in range(0, len(b) - 3, 4)]

    if "0x6fa58408" in rb:
        b = rb["0x6fa58408"]
        parts.append("  方位表 @0x6fa58408（16 项×0x18；code 为 CliffModel 文件名四字母码）\n")
        for k in range(0, len(b), 0x18):
            e = b[k:k + 0x18]
            parts.append(f"    [{k // 0x18:2d}] code={e[0:4].decode('latin1')} code2={e[4:8].decode('latin1')} "
                         f"+8={struct.unpack_from('<i', e, 8)[0]} +c={struct.unpack_from('<i', e, 0xc)[0]} "
                         f"dx={struct.unpack_from('<i', e, 0x10)[0]} dy={struct.unpack_from('<i', e, 0x14)[0]}\n")
    for a, label in [("0x6fa583c4", "角偏移 dx[4]"), ("0x6fa583d4", "角偏移 dy[4]"), ("0x6fa583e4", "角掩码字节[4]"),
                     ("0x6fa583f0", "索引模式[6]"), ("0x6fa58f28", "UV 角序表[4]"), ("0x6fa59548", "常量 float[4]"),
                     ("0x6fa595c0", "SIMD ×0x1c[4]"), ("0x6fa59450", "过渡表前 16 项 {int,float}"), ("0x6fb6a62c", "U 内缩表 float[8]"),
                     ("0x6fb6a64c", "V 内缩表 float[8]"), ("0x6fb6a66c", "常量 float[8]")]:
        if a in rb:
            b = rb[a]
            parts.append(f"  {label} @{a}: ints={ints(b)[:16]} floats={[round(x, 6) for x in flts(b)[:16]]}\n")
    for a in ("0x6f970c50", "0x6fa589e0", "0x6fa58abc", "0x6fbb3c9c", "0x6fbb3cb4"):
        if a in rb:
            parts.append(f"  字符串 @{a}: {rb[a].split(b'\\0')[0].decode('latin1')!r}\n")
    # ---- 伪码 ----
    parts.append("\n四、伪码摘录（体取在档最长；来源 raw 标注）\n")
    for title, addrs in PSEUDO_GROUPS:
        parts.append(f"\n---- {title} ----\n")
        for a in addrs:
            es = [e for e in ri.INDEX.get(a, []) if e["kind"] == "pseudo"]
            if not es:
                parts.append(f"\n==== {a}: 在档无伪码 ====\n")
                continue
            best = max(es, key=lambda e: e["size"])
            body = ri.load_body(a, best)
            parts.append(f"\n==== {a} ({best['file']}) ====\n{body.rstrip()}\n")
    # ---- asm ----
    parts.append("\n五、asm 钉定（本窗）\n")
    for a, tag, window in ASM_ITEMS:
        found = None
        for raw, rs in loaded.items():
            if f"-e0300{tag}" not in raw:
                continue
            for tool, args, payload in rs:
                if tool == "procedure_assembly" and args.get("procedure") == a:
                    asm = payload.get("normalized_result")
                    if isinstance(asm, str):
                        found = asm
        if not found:
            parts.append(f"\n==== asm {a}: 未取得 ====\n")
            continue
        lines = found.split("\n")
        if window:
            kind, n = window
            lines = lines[:n] if kind == "head" else lines[-n:]
            parts.append(f"\n==== asm {a}（{kind} {n} 行）====\n" + "\n".join(lines) + "\n")
        else:
            parts.append(f"\n==== asm {a} ====\n" + found.rstrip() + "\n")
    text = "".join(parts)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(text.replace("\r\n", "\n").encode("utf-8"))
    print(hashlib.sha256(text.replace("\r\n", "\n").encode("utf-8")).hexdigest(), out_path.name, len(text.encode("utf-8")))


if __name__ == "__main__":
    main()
