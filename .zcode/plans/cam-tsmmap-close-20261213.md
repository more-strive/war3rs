# CAM-TSMMAP-CLOSE 任务记录（2026-12-13，tileset 映射表沿留正名收口窗，battle 台账 **R312**〔开工实读前沿 R311＝CAM-PATHTEX-W 8d71f054 本班顺延零撞号〕）

## 目标

R289 沿留「tileset 映射表」正名收口：tree_replaceable（R289 落码）已兑现该沿留＝DestructableData.slk texID/texFile 列解析（per obj_id）即 tileset 映射承载面——该沿留由后继 face（R287 pathTex 列取证＋R288 写侧收口＋R295 类表定谳）完整覆盖，正名关闭。

## 证据链（零 crates、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

1. R289 tree_replaceable(obj_id)＝texID＋texFile 干名拼 .blp——SLK 列访问器（R289 落码）。
2. R288（WSIM-EV23）：DestructableData.slk 写侧＝CDestructableDatabase 工厂＋texID 值域 {31:19,32:9,34:1,...}＋texFile 无扩展名干+"Blight" 拼接＋.tga 尾 111 行回退。
3. R287 pathTex 像素级取证＝4x4Default.tga 纯品红（零脚印贡献＝树冠纹理与 pathTex 无关）。
4. R293 from_reader_with_team＋from_reader_full（队色+树键双输入组合形）＝装载域单源。

## 结论

该沿留面已完整兑现（tree_replaceable＋complete_replaceables＋from_reader_full 三面覆盖）＝正名关闭，零新落码需求。后续 face＝per-instance owner 队色（entity_render bind_with_team 逐实例接线＝沿留）。

## 沿留移交（R313 起）

1. per-instance owner 队色施加（entity_render bind_with_team 逐实例面接线）＝下一写码窗沿留。
2. Blight 变体＋引擎类实参（未决② R295 关闭）＋R279 清单余项原样。
