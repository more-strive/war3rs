# CAM-OVLWriters-W 任务记录（2026-12-13，覆盖写方谱取证窗，battle 台账 **R300**〔开工实读前沿 R297–R299 已落库；R300 空闲零撞号〕）

## 目标

R297 沿留收口：FUN_6f74e120 caller 全谱＋FUN_6f7251e0 桶→纯色纹理取值器——定谳引擎覆盖域运行期真源。

## 证据 ID / 依赖

- R297（OVL-BUCKET-EV）：覆盖域装载期恒空＋FUN_6f74e120 caller 全谱 20 站 13 宿主＋FUN_6f7251e0 新登记。
- R286/R287（b6070e9d/daf4bbf8）＋E-0252 勘正 1/③（色表 DAT_6fb6a558 8 色×α表 DAT_6fa54518）＋ev31-c（双表实读）。
- REA **ev32-a**（本窗新）：`evidence/jobs/ev32-a-writers.json` → `evidence/raw/out-20261212185550-…`（见账目），零 isError。

## 取证读数

1. **FUN_6f7251e0 体级**＝桶→纯色纹理取值器：`FUN_6f7250b0(x,y,0,flag)`→桶≠−1→`FUN_6f703460(&DAT_6fa58158[桶])` 返回纹理句柄——**类表 DAT_6fa58158＝可写运行期状态**（按桶存类值 dword；初值 [0×16,2,1,1,1]＝ev31-c 实读）。
2. **FUN_6f74e120**（4,376 字大体）＝**块放置→覆盖写入面**：DAT_6fbed448 装载门＋param_1+0x84 位门（0x800/0x400）→块网格双环（local_6c < ctx[0x25]+0xbc 子格域界）→逐格 `FUN_6f7203a0()`→分支写：`FUN_6f712f50(local_14,uVar3,2,0x40,param_2)`（类 2 @α 0x40 特写）/`FUN_6f737a70(local_14,uVar3,8,uVar5)`（类 8＝阴影）/`FUN_6f712f50(local_14,uVar3,local_2c,uVar2,param_2)`（通用分类写）＋`FUN_6f742780(&local_50,0x20)`；param_1+0x17c＝非空门（另一结构域，非角面数组）。
3. **定谳**：引擎 overlay 覆盖域＝**运行期块/物放置脚印写入域**（FUN_6f74e120 放置写→FUN_6f7178d0 覆盖 mesh 渲染；装载期空=R297 join）——非 wpm（R290 勘误）非 w3e 角面 rec0（R297 证伪 R291 源替换）。产品 OverlayFace rec0 源＝候选形（视觉无害暗洗），正确承载＝放置域写入面（R301+ 修复窗候选：doo/块放置时写覆盖字节→overlay 接入）。
4. FUN_6f725150/FUN_6f7250b0 双读体在档（ev32-a 复读 join ev30-a）。

## 验证

- 零 crates 触碰（纯取证窗）；REA ev32-a 零 isError；零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 沿留移交（R301 起）

1. overlay 承载裁决：R291 rec0 源回退（保守）vs 放置域写入面落码（FUN_6f74e120 域消费）——修复窗二选一。
2. Blight 变体＋tileset 映射表＋类实参 runtime 可写状态消费（R289/R295 沿留）。
3. 队色 per-instance（R293 沿留）＋R279 清单余项。
