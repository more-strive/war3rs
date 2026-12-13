# CAM-OVLSRC-W 任务记录（2026-12-13，overlay 覆盖源勘误候选取证窗，battle 台账 **R290**〔开工实读前沿 R289＝CAM-TREEFIX-W 96322bef 本班顺延零撞号〕）

## 目标

overlay 真纹理档 face 的源面验证：OverlayFace 现绑 war3map.wpm 装载字节源（E-0298 消费刀②）与引擎覆盖域的真源对合——定谳后决定修复面。

## 证据 ID / 依赖

- R286/R287/R289（b6070e9d/daf4bbf8/96322bef）＋R288（WSIM-EV23 写侧收口）。
- E-0252 勘正 1（assembly 级定谳）：20 桶纹理＝**纯色纹理**（FUN_6f703410 色表惰建），overlay mesh＝纯色覆盖/显示层**非 tile 贴图地面 pass**。
- E-0298 消费刀②：「wpm 装载字节源」绑定＝本窗勘误候选对象。

## 取证读数（REA ev30-a/b 两 job 零 isError＋MPQ wpm 字节域扫描；零 crates、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

1. **DotA wpm 字节值域语义＝寻路旗标**（war3map.wpm 262,144 子格全谱）：lo 半 `{0:187152, 8:14944, 10(0xA):24464, 14(0xE):35584}`——0=全阻（树/崖）、8=fly-only（水面）、0xE=walk+fly+build（开阔地）；hi 半 `{0,4,6,12(0xC),14}`＝建造/变体旗域。**war3map.wpm＝寻路图**（标准 wpm 语义）。
2. **引擎覆盖源链（ev30-a）**：FUN_6f7178d0（ctx+0x970&4 门）→`FUN_6f725030`→覆盖环＝`FUN_6f7250b0(uVar12,uVar9,…)`/`FUN_6f725150`（坐标形）→`FUN_6f726960(param_1,param_2,param_3)`。
3. **FUN_6f726960 体级（ev30-b）＝定谳**：覆盖字节＝`*(u32*)(ctx+0x17c + (ctx+0xbc)*y + x)*4`（**ctx+0x17c 角点 u32 数组**，0xbc=角 stride）按 4×12B 模板（DAT_6fa581e0 掩码/DAT_6fa581e4 移位/DAT_6fa581e8 位门；值&0x40=白旗）拆位组装——**纯内存角面读，零 MPQ 读取站**。FUN_6f7178d0/FUN_6f726960/覆盖环与 war3map.wpm **零读取关系**（引擎 wpm 消费＝寻路面 FUN_6f6cf930 族，独立域）。
4. **勘误候选实锤**：E-0298 消费刀② OverlayFace「wpm 装载字节源」绑定＝**覆盖域源误绑**（wpm=寻路图；覆盖真源=ctx+0x17c 角点数组＝w3e 角面 rec 域装载）——归归属窗裁定（e0298 档勘误＋OverlayFace 装载源改 w3e 角面）。
5. **R290 原 face（TileSlot 真纹理档）随之作废**：E-0252 勘正 1（assembly 级）＝桶纹理表＝**纯色纹理**（色表 DAT_6fb6a558 8 色×α 表 DAT_6fa54518 {0x40,0x80,0xc0,0xff}）——overlay mesh＝纯色覆盖/显示层**非 tile 贴图 pass**，TileSlot 档无引擎对应物。类实参（未决②）＝alpha 类选择面（拆位模板值&0x40 白旗＝alpha 面定谳候选——类实参沿留）。
6. DotA 覆盖域谱（(lo,hi) 对谱）：(0,4)=127,524/(0,6)=59,628/(8,0)=8,936/(8,4)=6,008/(10,12)=24,268/(14,12)=29,072 等＝纯色 alpha 色洗谱域（修复窗消费面）。

## 验证

- 干净树维持（零 crates 触碰）；REA 两 job 零 isError；零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- 班中实录：face 修正一次（TileSlot 真纹理档→勘误候选取证）＝E-0252 勘正 1 + ev30-b 字节级定谳两源对合后撤回原 face（「不写猜测回退」纪律）。

## 沿留移交（R291 起）

1. **overlay 真色洗修复面**（下一写码窗）：OverlayFace 装载源改 w3e 角面 rec 域（corner ground14 拆位→桶键 32/34 等价面——w3e 角 rec+8 低 nibble=ground tile id、高 nibble=cliff/层；桶组合位=邻角 tile 组合）——纯色类 alpha 洗（类实参=未决②沿留或拆位白旗面定谳）。
2. e0298 勘误裁定（归归属窗）：wpm 绑定误绑节＋OverlayFace 改源。
3. R289 沿留清单原样（tileset 映射表/Blight 变体/队色 per-instance）。
4. R279 清单余项原样。
