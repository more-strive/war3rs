# CAM-WATERROW-EV 任务记录（2026-12-14，水行 id 选择源取证窗，battle 台账 **R321**〔开工实读前沿 R320＝WSIM-EV31' a51ca350 顺延零撞号〕）

## 目标

R318 沿留①：水行 id 选择源定谳——纯取证窗（单 job ev52-a 5 调用零 isError）＋语料全行清单锚。

## 证据（e0300.md 增补二十一登记）

1. ev52-a：FUN_6f7064d0＝CWaterDB 单例惰初始化；FUN_6f72c250＝哈希桶查找/插入（行缓存原语）；FUN_6f727df0 callers 恰 4＝全水体消费链自身（岸波/水层初始化/LUT/行填充），无外部 id 写方站。
2. 语料全行清单（套件 WATER-ROW 锚）：Water.slk＝13 行、每 tileset 字母恰一行 ×Sha，行形同构（cells=2 numTex=45 rate=(8,8,1)），无深水行。
3. 销案：选择域＝tileset 字母→单行映射；产品 lookup_with_fallback(tileset,mode)＝引擎同效。残余＝哈希键串 ECX 线程源头未逐体追（如实沿留行）。

## 验证（定向；全量未跑〔多窗口令〕）

- render_terrain_water_e0300 **11/11**（WATER-ROW 全行清单＋selected-C=CSha 锚）；rustfmt --check CLEAN。
- 零 crates 行为面、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 沿留移交（R322 起）

1. 岸波帧动画接线（shore_sprite 已落码，接线面大＝独立窗）＋水体 pass 深度交互＋多水层。
2. R317 沿留①③原样（关系色域链——他窗 ev51 teamcolor 域在途避让／doo 时序声明面）＋R279 清单余项。
