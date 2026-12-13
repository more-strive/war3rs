# CAM-GSHADE-W 任务记录（2026-12-13，overlay ground14 nibble 色洗呈现窗，battle 台账 **R306**〔开工实读前沿 R305＝CAM-OVLEMPTY-W 80c8d8d4 本班顺延零撞号〕）

## 目标

OverlayFace 覆盖字节源改 **ground14 低 nibble**（tileset 组合域桶选择）→bucket_of_coverage_byte 位组合→纯色 class 0 暗洗→overlay 呈现＝war3 地面拼接观感落地。

## 证据 ID / 依赖

- E-0252 事实④（桶纹理表 0..15=tile 槽）＋bucket_of_coverage_byte 转录（terrain_blend.rs）＋纯色色表/α表（R295 ev31-c 实读钉值）。
- R302 回退形（overlay_gpu 恒不构建＝rec0 声明形不入呈现）→本窗改为 ground14 nibble 源回接呈现。

## 落码（一件）

- `terrain_overlay/mesh.rs`：OverlayFace::from_map_file 覆盖字节源改 **ground14 低 nibble**（逐 tile `parsed.tiles[idx].ground14() & 0xf`）→bucket_of_coverage_byte 位组合→纯色类 0 暗洗；R302 装载期空/R291 rec0 模板源均退役（ground14 nibble 源替代＝tileset 组合域桶选择=E-0252 事实④）。

## 验证（定向；全量未跑〔多窗口令〕）

- 修复驱动 GPU 读回（present 前字节）＝**地面拼接暗洗呈现＝war3 地面观感落地**＋白 0.0%（近处白垫树勘正维持）＋SCENE-OVERLINE buckets=15（真覆盖域谱）。
- lib **1128/1128**＋camera_tick **10/10**＋battle_camera_fog **6/6**＋render_team_color_e0279 **22/22**＋rustfmt 幂等＋check EXIT=0。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 沿留移交（R307 起）

1. overlay alpha 色洗混合混合修复（gpu.rs，R291）保留＝引擎 α表消费证据件。
2. Blight 变体＋tileset 映射表（R289 沿留）＋引擎类实参（未决②，R295 关闭＝静态类表定谳）。
3. 队色 per-instance（R293 沿留）＋R279 清单余项。
