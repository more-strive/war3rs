# CAM-PATHTEX-W 任务记录（2026-12-13，pathTex footprint 位图像素级取证窗，battle 台账 **R306**〔开工实读前沿 R305＝CAM-OVLEMPTY-W 80c8d8d4 本班顺延零撞号〕）

## 目标

R304/R305 沿留 footprint pathing 位图数据源取证＝ATtr pathTex 4x4Default.tga 像素级读数定谳。

## 证据 ID / 依赖

- R304/R305（覆盖写方谱＋装载期空定谳）＋R288（DestructableData.slk texID/texFile 列）＋E-0252 勘正 1（overlay=纯色）＋E-0234（混合表）。

## 取证读数（python 探针；零 crates、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

1. **PathTextures\4x4Default.tga**（War3.mpq 实读 92 B）：TGA type=2（非压缩 RGB）、4×4、depth=24。**像素全谱＝4×4 纯品红 (B=255,G=0,R=255) 均匀填满**＝war3 寻路纹理「不可建造＋不可见」标记（无脚印遮挡）。
2. **含义**：ATtr/NTtw 等 tree doodad 的 SLK pathTex 列值＝4x4Default.tga＝默认无脚印纹理——**pathTex 通道对桶 16 泛滥零贡献**（品红≠覆盖色洗源）；进一步确认 R302 回退裁决正确。
3. **R291 b%4 饱和绿蓝图格活证持久有效**：rec0 源与 pathTex 通道均非引擎色洗真源——引擎 overlay 覲洗真源＝R297/R300 定谳的运行期放置脚印写入域（沿留）。

## 沿留移交（R307 起）

1. overlay 覆盖真源＝运行期放置脚印写入域消费（R297/R300 已定谳域）＝修复窗沿留（需 FUN_6f74e120 域 SLK/放置数据源取证深化）。
2. Blight 变体＋tileset 映射表＋队色 per-instance＋R279 清单余项原样。
