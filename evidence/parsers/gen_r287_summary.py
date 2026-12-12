# -*- coding: utf-8 -*-
"""R287 键 32/34 纹理源面摘要生成（--write 写 / --check 复跑同哈希）。"""
import hashlib
import io
import os
import subprocess
import sys

sys.stdout.reconfigure(encoding="utf-8", errors="replace")

SUMMARY = "evidence/summaries/r287-tree-tex-src.txt"


def build_body():
    out = io.StringIO()
    w = out.write
    w("R287 键 32/34 树纹理源面定谳摘要（CAM-TILEWH2-W 续窗；探针 probe_r287_tree_tex_scan.py 7/7 PASS；"
      "REA ev29-a/b/c/d/e/f 六 job 在档零 isError）\n")
    w("\n== G 探针读数（probe_r287_tree_tex_scan.py，War3.mpq (listfile) 枚举＋实读钉值）==\n")
    p = subprocess.run(
        [sys.executable, "-I", "evidence/parsers/probe_r287_tree_tex_scan.py"],
        capture_output=True,
    )
    w(p.stdout.decode("utf-8", "replace").replace(chr(13)+chr(10), chr(10)))
    w("\n== 定谳 ==\n")
    w("①键 32/34＝tileset 树纹理注册键：树类 doodad 模型（AshenTree0–9S/D/无后缀 30 变体族）TEXS 项＝"
      "replaceable 32（AshenTree 族）/34（NorthrendTree 族）、path 空、flags 0（驱动 DEBUG-TEXRAW 读数；"
      "AshenTree2S.mdx 2745 B sha256 b81a999d1853d9ed…；NorthrendTree8S.mdx 3414 B sha256 1aac8b6d4366b6cb…）。\n")
    w("②引擎施加链（ev29-a）＝FUN_6f6a6d90（param 门选 FUN_6f6a6940/FUN_6f6a2260＋FUN_6f6a22c0 均非零→"
      "FUN_6f186f40→[model+0x20] 门→FUN_6f134530(edx,1) 键匹配写纹理站）＝模型渲染前按 TEXS replaceable 键"
      "从注册表取纹理施加。\n")
    w("③注册表（ev29-a/c）＝hash FUN_6f17a710→表 DAT_6fbed120/128；键查询体 FUN_6f6a22c0 值@+0x17、"
      "FUN_6f6a2260 @+0x18、FUN_6f6a6940 @+0x19 三槽读体；模块带＝DAT_6fbed120 xrefs 34 站全落 "
      "0x6f6a2–0x6f6a6（ev29-d 33 容器去重全谐 FUN_6f6a21xx–6f6a6exx）；写侧（注册插入体）未定位＝沿留。\n")
    w("④文件源（G2/G3/G4）＝ReplaceableTextures\\AshenvaleTree\\{AshenTree.blp 87,864 B, "
      "AshenTreeBlight.blp 109,684 B}＋BarrensTree/FelwoodTree 族在档实读 OK；树模型同目录近名纹理"
      "（AshenTree2S.blp/.tga 等 5 探）全 miss＝键注册制非同目录文件制。\n")
    w("⑤修复契约（下一写码窗）＝texture_slot_for 键 32/34 扩：按地图 tileset 的树纹理族 blp 装载"
      "（DotA tileset 'C'→AshenvaleTree 声明推断标注；引擎 tileset→族映射表＝沿留）＋Blight 变体切换"
      "＝E-0259/E-0278 域沿留；键 1/2 队色承载面（from_reader_with_team 设计）同窗落码。\n")
    w("\n== REA raw 清单 ==\n")
    w("evidence/jobs/ev29-{a-replkeys,b-replreg,c-replins(R286 已入库),d-bandresolve,e-bandbodies,f-insert}.json；"
      "evidence/raw/out-20261212185534-ev29-d-bandresolve-6dwl.json / out-20261212185550-ev29-e-bandbodies-ck9y.json / "
      "out-20261212185638-ev29-f-insert-h2pz.json（本窗三件）＋R286 已入库三件。\n")
    return out.getvalue()


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "--check"
    body = build_body()
    digest = hashlib.sha256(body.encode("utf-8")).hexdigest()
    if mode == "--write":
        with io.open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(body)
        print("written", SUMMARY, "sha256", digest)
    else:
        if os.path.exists(SUMMARY):
            existing = io.open(SUMMARY, encoding="utf-8").read()
            d2 = hashlib.sha256(existing.encode("utf-8")).hexdigest()
            print("check:", "SAME" if d2 == digest else "DIFF", digest, d2)
            sys.exit(0 if d2 == digest else 1)
        else:
            print("check: summary absent", digest)
            sys.exit(2)


if __name__ == "__main__":
    main()
