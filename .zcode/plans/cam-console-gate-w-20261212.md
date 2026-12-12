# CAM-CONSOLE-GATE-W 任务记录（2026-12-12，overlay 呈现门控刀，battle 台账 **R270**〔开工实读前沿 R269＝WORLD-STAY-W 1dfcad64 本班顺延〕）

## 目标

消费 R269 根因定谳（overlay 叠画把地形全盖黑）+ 后续四探针深化发现：①把诊断纯色覆盖层退出对局呈现（确实的修复件）；②地形黑屏集成面继续定位（记录深化读数）。

## 证据 ID / 依赖

- R269 根因定谳（1dfcad64）：ground 单独手工 pass＝4194304 全非黑；ground+overlay 叠画＝256 px（黑覆实锤）。
- 本窗深化读数：overlay 呈现门控后（overlay_gpu=None→terrain_layer Geoset{ground, None}）活环帧仍 61370（黑地形）→**地形 pass 在 frame3d 活环编码中零可见碎片，而同 GPU 手工 pass 满图**＝集成面问题仍在（非 overlay 单因）。DEBUG-VP 机械对拍：view_proj 矩阵数学正确（target→ndc (0,0,0.96) 居中；角点出域合理）＝相机矩阵嫌疑排除。
- E-0298 消费刀②（overlay 纯色路径显示叠层=诊断性质，「纯色路径显示」自证）＋未决②（引擎类实参沿留）。

## 落码（两件）

- `windowed.rs`：呈现门控——全桶 PureColor=诊断验证面计划（`o.plan.is_pure_color_diagnostic()`）时 overlay_gpu 不构建/不附（诊断纯色路径显示不入对局呈现）；TileSlot 真纹理档在场时随其接入。
- `plan.rs`：`OverlayTexturePlan::is_pure_color_diagnostic()`（全桶 PureColor 判据，消费面）。
- `terrain.rs`：`GeosetFaceCpu.view` pub(super)（诊断探针遗留；门控实现不再依赖，可后续收内）——本窗保留 pub(super) 形。

## 验证（定向；全量未跑〔多窗口令〕）

- cargo build/check EXIT=0；rustfmt 触及件幂等；行尾守恒。
- 离屏驱动实跑：61370 不变（预期内——门控只移除 overlay 黑覆，地形黑屏是独立集成面）；SCENE-TERRAIN-ORIGIN 行持续输出（地形矩形居中在案）。
- 零 War3.exe 启动/attach、零视觉判读。

## 沿留移交（下一 face，优先级排序）

1. **地形黑屏集成面**（frame3d pass1 活环编码零可见碎片 vs 同 GPU 手工 pass 满图——GPU 抓帧管线取证：RenderFrame 逐 pass 编码读回，bistream 级定位零碎片的 pass）＝最高优先。
2. overlay 真纹理档（未决② 引擎类实参）证后接入呈现。
3. String 面（CSimpleRender 字形）＝E-0333 (e)① 沿留。
4. 世界相位驻留面已证无问题（150s 驻留）；相机对域已证正确（ORIGIN 行）。
