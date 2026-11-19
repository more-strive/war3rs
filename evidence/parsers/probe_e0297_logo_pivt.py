# probe_e0297_logo_pivt.py v1 — E-0297 Logo 条目定位域语料探针（w42 R27·零桥刀）
# 任务：三变体 WarCraftIIILogo(.mdx/_exp/_expbeta) PIVT/BONE/GEOS/节域直读——
#   E-0297 增补事实③ 只登记了 GEOS 顶点域；PIVT（模型局部原点）与 BONE 静态
#   变换未录。菜单带请求侧（层装配 vt+0xe8）零位置载荷 ⇒ 条目平移候选源=
#   模型自身（PIVT/骨变换）或装载记录残值。本探针补齐语料事实供判读。
# 用法: python -X utf8 probe_e0297_logo_pivt.py <安装根目录> <输出摘要.txt>
# 确定性：无时间戳、全表排序；连续两次运行同 sha256。
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq

VARIANTS = [
    ("WarCraftIIILogo", "war3.mpq", "UI\\Glues\\MainMenu\\WarCraftIIILogo\\WarCraftIIILogo.mdx"),
    ("WarCraftIIILogo_exp", "War3x.mpq", "UI\\Glues\\MainMenu\\WarCraftIIILogo_exp\\WarCraftIIILogo_exp.mdx"),
    ("WarCraftIIILogo_expbeta", "War3x.mpq", "UI\\Glues\\MainMenu\\WarCraftIIILogo_expbeta\\WarCraftIIILogo_expbeta.mdx"),
]

TAGS = {
    b"VERS": "VERS", b"MODL": "MODL", b"SEQS": "SEQS", b"MTLS": "MTLS",
    b"TEXS": "TEXS", b"GEOS": "GEOS", b"BONE": "BONE", b"PIVT": "PIVT",
}


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def parse(data):
    out = {"chunks": [], "pivt": [], "bone": {}, "geos_vtx_domain": None, "modl_name": None}
    if data[:4] != b"MDLX":
        out["magic"] = "NOT-MDLX"
        return out
    off = 4
    while off + 8 <= len(data):
        tag = data[off:off + 4]
        size = struct.unpack("<I", data[off + 4:off + 8])[0]
        body = data[off + 8:off + 8 + size]
        out["chunks"].append((tag.decode("latin1"), size))
        if tag == b"PIVT":
            n = size // 12
            out["pivt"] = [struct.unpack("<3f", body[i * 12:i * 12 + 12]) for i in range(n)]
        elif tag == b"MODL":
            # MDL 布局：name[0x50] 前 0x50 字节域（版本相关），保守取内嵌名（跳过前 0x50 处不可靠，改记首 0x20 域 hex）
            out["modl_head_hex"] = body[:0x20].hex()
        elif tag == b"BONE":
            # BONE 节点：ObjectId u32 @0 / ParentId u32 @4 / Flags u32 @8 / GeosetId i32 @0xc
            # / GeosetId2 i32 @0x10 →（版本差异）多数字节为 KG 轨；此处只解节点头与静态尾
            node_count = size // 0x98 if size % 0x98 == 0 else None
            out["bone"]["size"] = size
            out["bone"]["head"] = body[:0x18].hex()
            out["bone"]["node_count_if_0x98"] = node_count
        elif tag == b"GEOS":
            # GEOS=[count u32][geoset 块...]，每块=[tag u32][size u32][...]
            try:
                gcount = struct.unpack("<I", body[:4])[0]
            except Exception:
                gcount = 0
            out["geos_count_field"] = gcount
            sub = 4
            while sub + 8 <= len(body):
                stag = body[sub:sub + 4]
                ssize = struct.unpack("<I", body[sub + 4:sub + 8])[0]
                if stag == b"VRTX":
                    sbody = body[sub + 8:sub + 8 + ssize]
                    n = ssize // 12
                    vs = [struct.unpack("<3f", sbody[i * 12:i * 12 + 12]) for i in range(n)]
                    if vs:
                        dom = (
                            min(v[0] for v in vs), max(v[0] for v in vs),
                            min(v[1] for v in vs), max(v[1] for v in vs),
                            min(v[2] for v in vs), max(v[2] for v in vs),
                        )
                        dom = tuple(f32(c) for c in dom)
                        prev = out["geos_vtx_domain"]
                        out["geos_vtx_domain"] = dom if prev is None else tuple(
                            (min(prev[i], dom[i]) if i % 2 == 0 else max(prev[i], dom[i]))
                            for i in range(6)
                        )
                    out.setdefault("geos_vtx_counts", []).append(n)
                sub += 8 + ssize
        off += 8 + size
    return out


def main(root, out_path):
    lines = []
    for label, arc, inner in VARIANTS:
        path = os.path.join(root, arc)
        try:
            m = Mpq(path)
            data = m.read(inner)
            if data is None:
                # 归档/路径未命中：逐档尝试定位（覆盖序 war3/War3x/Patch/Local）
                data = None
                for alt in ("war3.mpq", "War3x.mpq", "War3Patch.mpq", "War3xLocal.mpq"):
                    if alt == arc:
                        continue
                    try:
                        d2 = Mpq(os.path.join(root, alt)).read(inner)
                    except Exception:
                        d2 = None
                    if d2 is not None:
                        arc = alt + "(relocated)"
                        data = d2
                        break
        except Exception as e:  # 如实登记不可读
            lines.append("variant %s archive=%s inner=%s READ-FAIL %r" % (label, arc, inner, e))
            continue
        if data is None:
            lines.append("variant %s inner=%s NOT-IN-ARCHIVES" % (label, inner))
            continue
        r = parse(data)
        lines.append("variant %s archive=%s inner=%s bytes=%d sha256=%s" % (
            label, arc, inner, len(data), hashlib.sha256(data).hexdigest()))
        lines.append("  chunks=%s" % ",".join("%s:%d" % c for c in r["chunks"]))
        lines.append("  pivt=%s" % (["(%.6g,%.6g,%.6g)" % tuple(p) for p in r["pivt"]],))
        lines.append("  bone_size=%(size)s bone_head=%(head)s node_count_if_0x98=%(node_count_if_0x98)s" % r["bone"])
        lines.append("  geos_count_field=%s geos_vtx_counts=%s" % (r.get("geos_count_field"), r.get("geos_vtx_counts")))
        if r["geos_vtx_domain"] is not None:
            lines.append("  geos_vtx_domain=(x[%.6g,%.6g] y[%.6g,%.6g] z[%.6g,%.6g])" % r["geos_vtx_domain"])
        else:
            lines.append("  geos_vtx_domain=UNPARSED")
    text = "\n".join(lines) + "\n"
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print(text)
    print("summary-sha256", hashlib.sha256(text.encode()).hexdigest())


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
