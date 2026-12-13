# CAM-OVLEMPTY-W 任务记录（2026-12-13，overlay 装载期空承载正名窗，battle 台账 **R305**〔开工实读前沿 R304＝CAM-PLACEMENT-W 2d85e989 本班顺延零撞号；R303/R304 已落库零重录〕）

## 目标

落 R304 沿留①＝OverlayFace 覆盖字节源正名：装载期空（引擎 ctx+0x19c memset 0 对齐＝R297/R300 定谳）替代 rec0 模板拆位误绑源——零视觉面净变化（R302 门控已回退）。

## 落码（一件）

- `mesh.rs`：OverlayFace::from_map_file 覆盖字节源改 **装载期空**（`vec![0_u8; tile_w * tile_h]`＝引擎 ctx+0x19c memset 0 对齐）；rec0 模板拆位退役（R290/R297/R300 勘误消费完成＝非引擎等价源面退役）。
- 对齐引擎语义：装载期 memset 0→放置域写入→覆盖 mesh 渲染（R300 定谳链）。

## 验证（定向；全量未跑〔多窗口令〕）

- cargo build EXIT=0 零 warning＋lib **1128/1128**＋零行为面净变化（R302 门控已回退＝视觉面不变）。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 沿留移交（R306 起）

1. OverlayFace 放置域承载落码＝footprint pathing 位图 SLK 列对应面取证＋write_coverage_tile API 声明（R304 契约消费＝修复窗首选）。
2. Blight 变体＋tileset 映射表（R289 沿留）＋引擎类实参（未决② R295 关闭＝静态类表定谳）。
3. 队色 per-instance（R293 沿留）＋R279 清单余项。
