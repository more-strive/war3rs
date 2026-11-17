# ev-scene-chain-20261117 任务记录（取证窗：场景纵向链 E-0249）

## 目标

解除正式入口固定 HeroArchMage（U-ER-1：实体→模型路径 file 域零取证）与诊断地形（W3E→世界坐标/纹理/UV/相机零取证）的关键证据阻塞；闭合「Booty Bay 某条真实记录与一块地形进入同一个相机空间」纵向链。**零渲染代码改动**；terrain_textured 的层号/UV/格点→NDC 工程约定不当作原版契约；render/anima.rs 他窗在途未触碰。

## 证据 ID

- **E-0249**（新登记）：`docs/evidence/e0249.md` + 索引行（EVIDENCE.md，插于 E-0248/E-0250 之间）。
- 引用不重证：E-0212（w3e 读体刀15/容器/E-0130 覆盖序）、E-0229（doo 记录/CDoodads vt/DB 带）、E-0235（MDL/装载链/发射带）、E-0213（相机管理器/域 id）、E-0241（units.doo）、E-0183/E-0130（扩展名分流/覆盖序）。

## 资源/REA 依赖

- 共享 spool（driver 24588 热），18 发零 isError 零冷桥零切换；job/raw 全入 `evidence/jobs|raw/`（哈希表见 e0249.md）。
- 语料：war3.mpq/(2)BootyBay.w3m（嵌套 MPQ@0x200）、War3Patch.mpq Units\DestructableData.slk、war3.mpq scripts\common.j + (listfile)。资产不落盘（临时切片自清理域）。
- 探针：`evidence/parsers/e0249-probe-scene-chain.py`（`python -I` 双跑同哈希 `9eec576d…`）；摘要 `evidence/summaries/e0249-scene-chain.txt`。

## 实现范围（零代码；纯证据+登记）

- 面① 实体→模型：DB vt+0x14 字段值原语全链（FUN_6f6d0d60/6f6cb680/6f6d02f0/占位门 6f6d03d0 "none"/"_"）、vt+0xa8=pathTex 门勘正、footprint 32.0 子格戳记、**变体→模型=文件名数字后缀+D/S 态**（语料机制，E-0229 未决16 语料侧）。
- 面② 地形→世界：头尾双 u32=原点浮点（E-0212 未决①收口）、0x1c 角点记录逐字节（h14=高度/纹理=flag 低 4 位/byte9/byte10 定谳）、高度公式（h14×0.25−2048+level×128+悬崖角型+DAT_6fbede6c 运行值−256 语料裁决）、cell=128u、双线性四角序、地面网格 4×4 细分 z=采样+2.0、20 纹理桶、阴影 4px/cell。
- 面③ 相机：GL_MODELVIEW 装载体 FUN_6f0f0f30（第 3 列取负）/GL_PROJECTION FUN_6f0f1150（ctx+0x1a4+layer×0x40）、ctx+0x13c 相机基域、common.j 域 id 0..6 对照（E-0213 未决2 语料侧闭合）。
- **同空间硬验收**：Booty Bay rec0（LTlt variant4）f2=292.625 由 w3e 角点独立回算 diff=0.000000；全域 1912/1994（余 82 全落悬崖/坡道域）；资源链 rec0→LordaeronTree4.mdx（6713B sha256 c9d26494…）。

## 未决项（残留面 R1..R6，详见 e0249.md）

R1 模型 file 域消费调用站（原语闭、挂接站未逐）；R2 变体/态后缀拼名体；R3 DAT_6fbede6c 运行期写方；R4 透视构造体（ctx+0x1a4 写方）；R5 相机基合成体（ctx+0x13c 写方）；R6 子格覆盖网格展开通道。

## 勘正（归归属窗复核）

1. 渲染层 ground14=「纹理下标」语义与引擎相悖（=高度域）；纹理下标=flag 低 4 位——归渲染窗消费时改语义（本窗零代码）。
2. E-0229 vt+0xa8「模型生成」→pathTex 门（已在本档登记，E-0229 档未回写）。
3. E-0212 刀15「FUN_6f7712e0 流读」→float→int 转换体（E-0212 档未回写）。

## 验证结果

- 探针双跑同哈希（stdout `9eec576db9cc9f80951e982ce7717e8db099a9df47418d98f9399a3163d08e6f`），断言全过（w3e/doo 尺寸等式、原点重构、rec0 4CC、纹理域<16、LTlt file 列、rec0 回算 diff=0）。
- REA 18 发 subject 全钉 `e04d1716…`，零 isError。
- `cargo test -p war3 --test evidence_index_format`（索引行格式守卫）结果见下轮记录（登记后必跑）。

## 提交面（本窗工件）

evidence/jobs/ev-scene-chain-20261117_{a..f}.json ×6、evidence/raw/out-20261117*-ev-scene-chain-20261117_*.json ×18、evidence/parsers/e0249-probe-scene-chain.py、evidence/summaries/e0249-scene-chain.txt、docs/evidence/e0249.md、docs/EVIDENCE.md（外科式插入一行）、本计划档。
