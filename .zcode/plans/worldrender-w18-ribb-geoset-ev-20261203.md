# W18-EV 纯取证窗任务记录（世界渲染与模型资产线·w44 第⑰轮）

- **日期**：2026-12-03
- **轨道**：TR-RENDER（对局地面/岸波/设备流）＋ TR-ASSET（RIBB/CGxuLight/粒子密度）
- **性质**：纯取证窗（**零 `crates/` 修改、零新 E-ID、零 REA job、零 War3.exe 启动/attach**；全程零桥 Capstone ＋ `evidence/parsers/uc_emu32.py` 真字节执行台）
- **开工基线**：`HEAD = origin/main = fbb9a143f81aff5dfc6167cce709dd1a72ecebc2`（`d0c5d9d1` 可见，哨兵 clean；工作树内 `e0213/e0247/e0308–0310` 与 `battle-rejects-k1-ev-20261202.md` 等属并行对局窗在途，零交集、不触碰）
- **目标二进制核验**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（一致）
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（一致）

## 目标与四面取证范围（交付 W19-W 可落码契约）

1. **Q1｜`RIBB` 完整落盘→发射闭环 ＋ `CGxuLight` `[10]`/`6f0cc0e0`（`E-0235` 增补）**：
   - 全尸解析 `FUN_6f83b730` / `FUN_6f83b440`（MDX `RIBB` 块解析字段 → `0x168` MDL 记录）及安装/更新桥（`6f13edd0`→`6f13e9a0` / `6f77db20` RIBB 支 → `0x164` 运行态对象 `+0x120..+0x134` 与 `heightAbove/heightBelow/alpha/color/lifespan/emissionRate/rows/cols/materialId/gravity` 精确偏移映射）；
   - 解析 `FUN_6f19ae90` 全尸与调用上游，定谳 W17-W 抽象的 `RibbonBasis`（基向量实参来源）及重力/节点世界矩阵作用方式；并复核 `FUN_6f19b0e0` / `FUN_6f19c520` / `FUN_6f19bc20` 实参/偏移；
   - 补查 `CGxuLight` 沿留 `[10]`（`+0x28`）全消费方与 `FUN_6f0cc0e0` 参数域（与 `E-0304` 互证对账）；
   - `uc_emu32` 真字节执行对拍向量。
2. **Q2｜岸波与场景渲染树沿留四体（`E-0300` 增补十四）**：
   - 全尸解析 `FUN_6f77a360`（模型动画步进内部，岸波与场景实体共用）；
   - 全尸解析 `FUN_6f12e120`（W17 `6f12f270` 原样透传两标量的真实语义）及 `FUN_6f12f270`→`6f12e120`→`6f12f0a0` 完整实参链；
   - 全尸解析并核对 `FUN_6f0e34b0` / `FUN_6f0e35b0`（设备渲染态绑定与 13 参顶点流包装实参，与 W17 丝带 `6f19bc20`、水体 `6f737960` 调用边界逐参对齐）。
3. **Q3｜`GEOSET_UNSUPPORTED` 8 项中 3 个静态缺口攻坚（`E-0300` 增补十四）**：
   - `ConvPath`：`FUN_6f705090` / `FUN_6f705120` 完整转换臂与全部调用站/门控条件；
   - `InlineEntryBand`：`FUN_6f73ee20` 全尸及附加层/内联条目生产方与消费方；
   - `TileVariantFlagSource`：`FUN_6f6fe930` / `FUN_6f70a180` / `FUN_6f6fe390` / `FUN_6f713e90` 复核（核对增补六 P⑤ 已定案的 `+0x1c=W/+0x20=H` 与全消费面），明确可销案项与负证据边界。
4. **Q4｜全局粒子密度偏好与画质档绑定（`E-0326` 增补一，闭未决①）**：
   - 扫描 `0x6f199e10`（粒子密度 setter/getter 及底层全局地址）全部写方与 `CPreferencesWar3` / `FUN_6f023310` 偏好 ID 映射（Options `Particles` 低/中/高三档的具体 `density_scale` 浮点值），核查其在 `PRE2`/`PREM`/`RIBB` 中的消费与统一口径，经 `.rdata` 直读与 `uc_emu32` 钉死。

## 证据 ID 与资源/REA 依赖

- **增补既有条目（不新领 E-ID）**：`E-0235`（`docs/evidence/e0235.md`）、`E-0300`（`docs/evidence/e0300.md`）、`E-0326`（`docs/evidence/e0326.md`）。
- **前置引用**：`E-0234`、`E-0235`（刀11 / 事实㊶–㊸）、`E-0268`、`E-0290`、`E-0300`（增补五/六/九/十一/十二/十三）、`E-0303`、`E-0304`（事实①③④）、`E-0326`（事实①–⑤、未决①）。
- **REA 依赖**：零 REA job；全部以零桥 PE32 + Capstone + `evidence/parsers/uc_emu32.py`（Unicorn 2.1.4）直读/真字节执行 `Game.dll` 完成。

## 产物清单（已落盘并校验）

- 探针脚本：`evidence/parsers/e0300_w18_ribb_geoset_probe.py`（零桥 PE32 + Capstone + `uc_emu32.py` 真字节执行台）
- 摘要文件：`evidence/summaries/e0300-w18-ribb-geoset-probe.txt`（`python -I -X utf8` 双跑同 `sha256=4f780574d55ffd697edcd6ef5d77f24632ac74857c02d84b0f4c23a2d8e2f987`，`PASS=97 / FAIL=0`）
- 文档更新：
  - `docs/evidence/e0235.md`（增补·W18-EV 事实㊹–㊻ + W19-W 契约）
  - `docs/evidence/e0300.md`（增补十四 A–E + W19-W 契约，保持 HEAD 纯 CRLF）
  - `docs/evidence/e0326.md`（增补一 事实⑥⑦，**闭未决①** + W19-W 契约）
  - `docs/EVIDENCE.md`（同步 E-0235 / E-0300 / E-0326 三行索引，严守列宽纪律）
  - `docs/TRACKS.md`（同步 TR-RENDER / TR-ASSET 总览、台账末节与详情节）
  - `.zcode/plans/worldrender-parity-ledger.md`（追加 w44 第⑰轮）

## 查库先行结论

- `docs/evidence/e0300.md:1065`（增补六 P⑤）已给 `FUN_6f6fe930` 命名初证：`+0x18`=mip 数据指针数组（返回值）、`+0x1c`=宽 W（EDX 出参）、`+0x20`=高 H（栈出参 param_1）、`+0x24`=param_2 出参，故 `tile+0xc = (W > H)`；W13/W14/W15 未将该项自 `GEOSET_UNSUPPORTED` 销案——已在 Q3 全尸+真字节复核并交付销案契约。
- `docs/evidence/e0304.md:10,16,43` 已定谳 `CGxuLight+0x28`（`[10]`）为 `f32` 权重、`FUN_6f0cc0e0` 为选灯堆入堆（主键 `+4`、次键 `+0x28`）；与 `crates/war3/src/render/scene_lights.rs:94` 既有 `computed: i32` 存在不一致——已在 Q1 全库扫写/读站并真字节对拍交付对账契约。
- `docs/evidence/e0234.md` / `e0268.md` / `e0290.md` / `e0303.md` 已定谳 `FUN_6f0e34b0` 为设备槽 38 渲染态/纹理绑定（`FUN_6f0e5840`）、`FUN_6f0e35b0` 为设备槽 26 立即数组 13 参批发射（`FUN_6f0f17a0`）；W16 事实㊸对 `FUN_6f19bc20` 调 `6f0e34b0` / `6f0e35b0` 的读法已在 Q1/Q2 正式勘正。

## 四面核心发现与勘误汇总

1. **Q1（`E-0235` 事实㊹–㊻）**：
   - `RIBB` 解析 `6f83b730→6f83a850(0x168)→6f83b440`（52 B 静态尾精确文件序，静态色 `(R,G,B)` vs `KRCO (B,G,R)`）→ 场景安装 `6f13edd0→6f13e9a0` → 逐帧求值 `6f77f9d0/6f77f810` → `CRibbonEmitter (0x164)` 与 `CRibbonVertex (.?AUCRibbonVertex@@)` 全闭环。
   - **W16/W17 五处结构勘误**：`19b0e0` `arg0=(f32)emissionRate`（非 length）、`+0x50=1/lifespan`（非 `1/n`）；`+0xf8..+0x104` 是 `TSGrowableArray<CGxMat>`（材质层表，非段环），`19bc20` 按层循环调 `6f0e34b0` 绑材质；`19ade0` 是格 UV（非环复位）；`RibbonBasis` 真身＝节点 3×4 列主世界矩阵 `[0x6fbee648]`（Col1=`+Y` 宽轴、Col2=`+Z` Hermite 切线、Col3=`Pos`，修正 `prev`/`cur` 槽位反标）；`19c520` 正号重力 `delta_z = g*(2*age*dt+dt^2)` 与老化 UV；真字节另捕得 `FUN_6f19c140` 原版 f32 精度怪癖（63 个 `>=131` 奇数 alpha 向偶舍入偏移，含 `alpha=255 → 0x00`）。
   - `CGxuLight+0x28` 恒为 `f32` 权重，`6f0cc0e0` 唯一调用方 `0x6f0cc87e`（`6f0cc650`），`CPriorityQ` 按 `type==0` 优先 + `f32 >=`（`setae`）排序（非严格 LIFO），勘正 `scene_lights.rs:94` `computed: i32`。
2. **Q2（`E-0300` 增补十四 A–C）**：
   - `6f77a360→6f77a1e0→6f77ba30`（循环 `6f77be00` 欧氏取模 / 非循环 `bit31` 钳位 / 回调返 0 早退跳过 `PREM(+0x7c)/PRE2(+0x88)/RIBB(+0x70)` `dt_sec = raw_dt*0.001f` 广播）。
   - `6f12f270→6f12e120`（`T(pos)·R(axis,angle)·S(scale)`，`|angle|<2^-22` 跳过旋转）→ `6f12f0a0`（W17 两透传标量 `a4/a5` 真身＝`const C3Vector* cam_eye` 槽 7 与 `cam_target` 槽 8）；勘误 W16/W17：`ShoreSpriteEntry+0x10 = angle_rad`（非高度）、`0x6fb66e34 = CNullStatus`（非默认精灵模型）。
   - `6f0e34b0`（槽 38 `6f0e5840` 6-dword `CGxMat` 影子比对→`+0x520` 脏标）与 `6f0e35b0`（槽 26 `6f0f17a0` 13 参顶点流、5 组空指针步幅清零与缺省哨兵 `0x6fb66da4`/`0x6fb66db0`/`0x6fbc5fa8`），逐参对齐 RIBB/水体/地面调用边界。
3. **Q3（`E-0300` 增补十四 D）**：
   - 3 项静态空洞全部击穿并**可于 W19-W 销案（`GEOSET_UNSUPPORTED` 8 → 5）**：`ConvPath`（`6f705090`/`6f705120` 线框模式 3/4/直通 + `6f73de40` `bit6 & !bit15` 门，全 5 处调用方）、`InlineEntryBand`（瘟疫层 `TerrainModel+0x14` `tile_id=0xfe` + `TileSets` 装载 + `ctx+0x1d8=(W>H)` + `6f715510` 扩展变体映射 80 组真字节对拍 + `ctx+0x970 & 0x400` 门）、`TileVariantFlagSource`（`6f6fe930` 全 6 处调用方 + TGA/BLP 头闭环确认 `EDX=W, stack=H`、`tile+0xc=(W>H)`）。
4. **Q4（`E-0326` 增补一，闭未决①）**：
   - `0x6f199e10`（`fld [0x6fb689ec]`，`.data` 初值 `1.0f`）唯一写链 `6f19a2c0 [0,1]` ← `6f76f700`（同步写天气 `[0x6fb6a73c]`＋脏标 `0x6fbedffc`）← `6f023310 pref_id=11 ("particles")`：**`0(Low)→0.25f`、`1(Med)→0.50f`、`2(High)→0.90f`（勘正非 `1.0f`!）、`else→1.0f`** + 4 伴随开关（`+0x970 bit11/12/13`、`+0x964` 岸波）；全 `.text` 唯一 3 读方＝`PREM`×1 + `PRE2`×2，**`RIBB` 零消费**。

## 实现范围

纯取证窗，零 `crates/` 修改；全部交付 W19-W 落码契约（详 `e0235.md` 事实㊹–㊻、`e0300.md` 增补十四 E 节、`e0326.md` 增补一）。

## 未决项（收尾现状）

- `E-0326` 未决①：**已闭合**；未决②（角层与对局单位模型 `PRE2` 接入）沿留消费窗。
- `GEOSET_UNSUPPORTED` 经 W19-W 消费销案 3 项后剩余 **5 项**明确非静态/运行期边界：`NoGroundGateWriter`、`UvParamRuntime`、`SortedListPath`、`ShadowProjection`（J6 他机像素对拍）、`VisibilityOrder`。
- 其余旧待桥 43 体（`e0300.md` 增补九）不属本窗四面，仍按桥热排期沿留。

## 验证结果

- 探针双跑：`python -I -X utf8 evidence/parsers/e0300_w18_ribb_geoset_probe.py --write` & `--check` → **`PASS=97 / FAIL=0`**，两次运行 `sha256` 完全一致：`4f780574d55ffd697edcd6ef5d77f24632ac74857c02d84b0f4c23a2d8e2f987`。
- `evidence_index_format` 回归锁：`cargo test -p war3 --test evidence_index_format` → **`5 passed; 0 failed`**（0.01s，合并最新 `HEAD` `E-0318` 后二次复验亦 5/5 全绿）。
- 行尾核验：`docs/evidence/e0300.md` 保持纯 CRLF 同 HEAD，其余 8 文件保持纯 LF 同 HEAD；无任何 `crates/` 修改。

