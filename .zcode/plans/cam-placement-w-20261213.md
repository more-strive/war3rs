# CAM-PLACEMENT-W 任务记录（2026-12-13，放置域覆盖写面取证窗，battle 台账 **R304**〔开工实读前沿 R303＝WSIM-EV27 本班顺延；预取 R303 被其先落库占号＝让号实取 R304〕）

## 目标

R302 沿留①取证消费：FUN_6f74e120 域精读（ev32-a raw 在库）＝放置覆盖写面参数/类源/脚印域定谳——修复窗（OverlayFace 放置域承载）证据契约前置。

## 证据 ID / 依赖

- R297/R300（覆盖写方谱定谳）＋ev32-a raw（FUN_6f74e120/6f7251e0/6f7251a0/6f725150/6f7250b0 五体伪码在库）。
- E-0234 档 1/2＝Alpha 混合＋E-0252 勘正 1（纯色桶纹理）＋E-0298 消费刀②（wpm 误绑已勘正＝R290）。

## 取证定谳（FUN_6f74e120 体级 4,376 字伪码全读；零 crates、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

1. **门**：DAT_6fbed448 装载门＋param_1+0x84 bit11(0x800)＝不可覆盖门＋param_2 活死态门（in_ECX[0x2c]≠0 或 +0x84 bit10(0x400)==0 时 param_2 必须为 0）＋vt+0xa8 调用（hash 键 DAT_6fb6a774）。
2. **类源**（local_2c）：vt+0x150≠0→类 2；+0x84 bit10(0x400)→类 8；否则类 4（初值）。＝**类∈{2,4,8}三值**。
3. **阴影位**：param_2≠0→uVar3|=0x2000→+0x84 bit13 置（活死态翻转写回）。
4. **footprint 双环**：FUN_6f754a40(&local_70,param_1,&local_60)＋FUN_6f754ce0(&local_80,param_1)＝放置物坐标锚→local_64/68=宽高域→local_6c/70=放置原点格→逐格 `local_3c=*local_24`（**param_1+0x180 pathing 位图字节**＝footprint 数据源）→`FUN_6f7203a0()`→写站。
5. **写站**：`FUN_6f712f50(local_14,uVar3,类,uVar2,param_2)`＝覆盖网格写（类+alpha uVar2）＋`FUN_6f737a70(local_14,uVar3,8,uVar5)`＝阴影写（类 8＋uVar5|=0x80＝pathing buffer 字节非零时桶+0x80→桶 16 域）。
6. **桶 16 泛滥机理闭**：+0x180 pathing buffer 字节非零→uVar5|=0x80→覆盖写含 0x80→bit7→桶 16＝**放置物脚印遮挡格**（非 origin 绕回——R297 假设证伪后本窗正面定谳）。
7. **FUN_6f742780(&local_50,0x20)**＝放置坐标 side 效果（0x20=32 字节）。

## 修复契约（R305 写码窗）

- OverlayFace 放置域承载：world_entities doo 实例→放置坐标锚→footprint pathing 位图→FUN_6f712f50 等价写（类∈{2,4,8}＋alpha uVar2＋阴影 0x80→桶 16）→覆盖网格→mesh 渲染。
- footprint 位图数据源＝param_1+0x180 buffer（放置物对象域）——SLK 列对应面＝沿留取证。

## 验证

- 零 crates 触碰（纯取证窗）；ev32-a raw 在库消费零新 job；零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 沿留移交（R305 起）

1. OverlayFace 放置域承载落码（本窗契约）＝修复窗首选。
2. footprint 位图 SLK 列对应面取证。
3. Blight 变体＋tileset 映射表＋队色 per-instance＋R279 清单余项。
