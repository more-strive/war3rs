# CAM-REPLKEY-W 任务记录（2026-12-13，replaceable 注册域带铺取证窗＋键 32/34 源面闭合，battle 台账 **R287**〔开工实读前沿 R286＝CAM-TILEWH2-W b6070e9d 本班顺延零撞号〕）

## 目标

R286 沿留首选：replaceable 注册域（0x6f6a2–0x6f6a6 带）带铺取证＋键 32/34 纹理文件源定谳。

## 证据 ID / 依赖

- R286 定谳（b6070e9d）：树类 doodad 18 型 TEXS＝replaceable 32/34 空路径→texture_slot_for 白垫；ev29-a/b/c 读侧三槽/施加链/模块带 xrefs。
- e0279 消费注记四（TEAMCOLOR-W）＋增补（SPLAT-EV）A/B/C（键匹配写站 FUN_6f134530/算子/灰阶回退键面）＝键面权威。

## 取证读数（零 crates、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

1. **带铺**（ev29-d）：34 站→33 容器全谱 FUN_6f6a21xx–6f6a6exx；ev29-e 全 30 未知体 batch_decompile＝读侧外全 getter 同形；0x6f6a3650＝域内大消费体；**0x6f6a32f0＝doodad 变体模型路径派生体**（`Ordinal_578(...,"%s%s%s.mdl",基名,Ordinal_578(local_10,5,DAT_6fa501e8,变体号)当 +0x16>1,季符 S/D)`）＋0x6f6a4960＝域内发射体。**注册插入体（写侧）未定位＝沿留**。
2. **键 32/34 文件源闭合**（MPQ listfile 扫描探针 probe_r287_tree_tex_scan.py **7/7 PASS** --write/--check 双跑同哈希 sha256 18b78d78…0fbf）：War3.mpq 树模型族 30 mdx 全谱（0–9×{无,S,D}）；非 .mdx 树相关仅 `ReplaceableTextures\AshenvaleTree\{AshenTree.blp 87,864 B, AshenTreeBlight.blp 109,684 B}`（实读钉值）＋BarrensTree/FelwoodTree 族在档；树模型同目录近名纹理 5 探全 miss＝**键注册制非同目录文件制**（首跑 None 返回误判 hit＝判定逻辑修正后全绿，自检红先核自己钉值先例）。
3. **修复契约（R288 写码窗）**：texture_slot_for 键 32/34 扩→按地图 tileset 树纹理族 blp（DotA 'C'→AshenvaleTree 声明推断标注；引擎 tileset→族映射表＝沿留）＋Blight 变体（E-0259/E-0278 域沿留）＋键 1/2 队色承载面（from_reader_with_team 设计＝R286 沿留）同窗落码。

## 验证

- 干净树（触及件与 HEAD 逐字节同）：cargo build EXIT=0＋lib 1128/1128（R286 维持）。
- 摘要 evidence/summaries/r287-tree-tex-src.txt 双跑同哈希；零行为改动＝纯取证窗。

## 账目

- evidence/{jobs/ev29-d-bandresolve.json,ev29-e-bandbodies.json,ev29-f-insert.json,raw/out-…-ev29-{d,e,f}-*.json,parsers/probe_r287_tree_tex_scan.py,parsers/gen_r287_summary.py,summaries/r287-tree-tex-src.txt}＋docs/evidence/e0279.md（增补㉕ HEAD blob 追加）＋docs/tracks/tr-battle.md（前沿行 R287）＋.zcode/plans/battle-parity-ledger.md（R287 节）＋本记录。
- 班中实录：FRONT_ROW 字面 \\n 吞行第四次＝行级守卫当场捕获重建（守卫已成固定前置）；MPQ helper read() None 返回假 hit＝判定逻辑修正。
- 沿留移交（R288 起）：见修复契约；注册插入体（写侧）取证沿留。
