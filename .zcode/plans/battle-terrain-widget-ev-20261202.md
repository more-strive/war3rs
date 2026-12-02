# T1 窗任务记录：地形通行与形变 native 族＋Widget 生命与坐标 native 族取证（E-0314）

- **日期**：2026-12-02
- **窗口角色**：T1 窗（纯取证，零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach）
- **开工基线**：`git fetch` 后 `HEAD == origin/main == 6932967a`（菜单 M13 消费刀，第 81 轮），工作树干净（`git status --short` 空），`HEAD...origin/main` 左右计数 `0 0`
- **目标二进制哈希核对**：
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（一致）
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（一致）
- **新登证据 ID**：**E-0314**（动手前全库 grep：`docs/`、`.zcode/plans/`、`evidence/summaries/`、`crates/war3/src/` 内 `\bE-031[2-9]\b|\be031[2-9]\b` 零命中；`docs/evidence/` 现存末两档为 e0310.md、e0311.md）
- **台账末节核对**：开工时末节 R48；收班对账时 I2-W 已落 R49、Q2-W 已落 R50（HEAD 前移至 `75bbe6cc`，含依赖刷新刀）——本窗按让号惯例顺延登记 **battle R51**。
- **目标**：打通 `docs/matrix.md` §3.3 两块空白 native 面——「地形通行与形变」（任务书点名 12 名：`Get/SetTerrainType`、`GetTerrainCliffLevel/Variance`、`Is/SetTerrainPathable`、`TerrainDeform{Crater,Random,Ripple,Wave,Stop,StopAll}`；矩阵行记「族 14」系按名序机械分组，另 2 名见下）与「Widget 生命与坐标」4 名（`Get/SetWidgetLife`、`GetWidgetX/Y`），补齐 JASS 脚本运行期修改地形/通行格网并触发渲染脏位与 A\* 路径层联动的上游契约（T1–T5）。

## 已有证据引用（查库先行，不重复取证；只引用不改他档原文）

- **E-0211**（`crates/war3/src/jass/native_table.rs`）：16 个目标 native 入口地址与签名（本窗面全表见 `docs/evidence/e0314.md`）。
- **E-0250**（`docs/evidence/e0250.md` 事实 D／事实 E；**红线档，W15 在途，零触碰**）：
  - 事实 D：`FUN_6f7231a0`(mgr,&{x,y})→线性 idx（`col=round((x−[mgr+0xc8])/128+0.5)`、`row=round((y−[mgr+0xc4])/128+0.5)`，1 格=128.0）；运行期地形表 `[mgr+0xe4]`、tile 项 stride `0x1c`、tile id=`[表+4+(w×row+col)×0x1c] &0x3ffff`、level=`[表+8+…] &0xf`；地形管理器单例 `DAT_6fbee158`。
  - 事实 E：`IsTerrainPathable 0x6f1e8440`→`FUN_6f1e3be0`（类型→位掩码 0→0xff、1→0x2、2→0x4、3→0x8、4→0x10、5→0x20、6→0x40、7→0x80，其余→0）→`FUN_6f030eb0`→`FUN_6f030d70`→`FUN_6f0f5a80`→`FUN_6f0f5100`；格项高字节=8 位面掩码、低 24 位=连通域节点链 id。
  - 增补七/八：`pf=[mgr+0x24c]` 768×384 格网；查询对象 `[mgr+0x250]`。
- **E-0240**（`docs/evidence/e0240.md`）：`CWidget` vt=`0x6fa49f4c`、`CUnit` vt=`0x6fa4a704`；承伤 `vt+0x120`／生命写 `vt+0x124`／治疗 `vt+0x128`／生命读 `vt+0x12c`；句柄解析器 `FUN_6f1d17d0`（widget）；生命字段 stat 块 `+0x78` 当前值夹取 `[+0x80,+0x84]`；`SetWidgetLife`/`GetWidgetLife` 入口体在档未消费（摘要 `parallel-ev-damage-20261116_a-entries.txt`）。
- **E-0247**：死亡处理=`FUN_6f10d800` 差报分发监听者链；`death_gate` 0.1f 门。
- **E-0300**（**红线档，零触碰**）：`FUN_6f727660`＝bit2 附加层（门 flags bit2 ∧ `ctx+0x790` 容器非空；`ctx+4` 计数×`ctx+8` 数组 0x78 步 entry+4≠0→`FUN_6f725d00` float 网格采样求和）；「ctx+4/+8 附加层数组装载写方沿留」；「附加形变层 `host+0x790` 沿既有声明口径」。
- **库内转储**（`evidence/parsers/_dump/e0250-mov-b/`）：`0x6f1e5920.c`、`0x6f1e59c0.c`、`0x6f1e5a10.c`、`0x6f1e8440.c`、`0x6f1f6c60.c`——5 个入口的 Ghidra 伪码（2026-11-17 运动契约窗），本窗引用并补 asm 与被调体。
- **全库零记载（真空洞）**：`FUN_6f76e5f0`／`FUN_6f76e600`（tile 类型／变体读体）、`SetTerrainType 0x6f1f6c90` 体、`FUN_6f030690`（SetTerrainPathable 核）、6 个 `TerrainDeform*` native 全部、`GetWidgetX/Y`、形变对象类与 `host+0x790` 容器写方。

## 计划研究问题

- **Q1 运行期地形格读写**：世界 `(x,y)`→地形角点索引换算；`SetTerrainType(x,y,terrainType,variation,area,shape)` 方形/圆形刷涂范围；角点 tile 字段改写与触发的地形脏位（对照 E-0300 `block+0x4c`，仅交叉引用）。
- **Q2 运行期通行格网读写**：`pathingtype` 枚举→路径器高字节位掩码精确转换表；`IsTerrainPathable` 反转语义（以真字节为准）；`SetTerrainPathable` 对 cell 数组的精确位操作。
- **Q3 地形形变**：形变对象与 `host+0x790` 附加层容器的关系；Crater/Random/Ripple/Wave 四函数参数、时间推进、叠加方式；`Stop`/`StopAll` 衰减结束机制。
- **Q4 Widget 4 native**：`CWidget` 虚槽多态分发（`CUnit`/`CDestructable`/`CItem`）；`SetWidgetLife` 致死门对接 E-0240/E-0247。

## 资源与工具依赖

- 零桥 capstone 反汇编（`evidence/parsers/zero_disasm_func.py` 及探针内嵌线性反汇编）；只读盘面 Game.dll。
- Unicorn x86-32 真字节执行对拍（`evidence/parsers/uc_emu32.py`，本窗开工实测 `--selftest` 10/10 PASS）。
- 零 REA job、零 War3.exe 启动/attach。

## 实现范围

- 纯取证：新建 `evidence/parsers/probe_e0314_terrain_widget_static.py`、`evidence/parsers/probe_e0314_terrain_widget_emu.py`（及摘要 `evidence/summaries/e0314-*.txt`）、新建 `docs/evidence/e0314.md`；增量更新 `docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/matrix.md` §3.3 两行、`.zcode/plans/battle-parity-ledger.md`（文末追加 R49）。
- 零 `crates/` 行为代码触碰；**不碰** `docs/evidence/e0300.md`、`docs/evidence/e0250.md`、`.zcode/plans/worldrender-parity-ledger.md`。

## 未决项

- **U-1**：默认变化权重表 `mgr+0xa0`（+0xa4 计数/+0xa8 数据）的运行期内容与填充方（地图装载链）未取——本窗合成表验证算法（抽取式真字节已闭），真实表需他机装载态。
- **U-2**：装载标志 `[0x6fbed448]` 唯一写站 `FUN_6f705410` 两路直接引用数=0——调用方未定位（疑经表/虚调用）；「运行期恒 0」读法待他机装载态确认。
- **U-3**：邻接体未逐（不阻塞契约）：`FUN_6f73a960`、`FUN_6f70d320`、`FUN_6f741810`、`FUN_6f734700/0x6f719870/0x6f734660`、`FUN_6f7716ba`。
- **U-4**：烘焙 `or` 未掩码写回在 z9>16383 时污染 bits14+（按真字节复刻；E-0300 z9<512 约束下正常地图不可达，「原版可达性」未证）。
- **U-5**：CUnit 修正链真体（`FUN_6f108e10/6f108e40`）本窗替身=1.0；本体归 E-0240/E-0255 域。
- **U-6**：CWidget 基 vtable（0x6fa49f4c）的直接实例化面未普查。
- **勘正候选 K-1**：`DAT_6fb593e0` 盘面初值=0.4f（0x3ecccccd，21 处 .text 引用全读形）；E-0247 档与产品码（entity_store.rs / trigger_events.rs / receive_damage.rs）记 0.1f 与盘面不符——**E-0247 勘误＋产品码 0.1→0.4 修正留后续窗**（e0247.md 不在本窗可改清单、本窗零行为码）。
- **勘正候选 K-2**：引擎无 0.405f 常量（0x3ECF5C29 全文件 0 次）；致死门实为 0.4f＋0.001f 容差带＋旧值>0.4f 门。`SetTerrainType` shape==0=圆、非零=方（与直觉相反序）。

## 验证结果（聚焦口径：纯取证零行为码，全量未跑）

- 静态探针 `probe_e0314_terrain_widget_static.py`：**234/234 PASS**（含 494 条指令级钉，其中 emu 裁定补钉 154 条；`--write` 双跑同哈希 `567d53a4f30607e0462edb35b2309ae8672168fd9e697eb060ac955064b526c3`）。
- emu 探针 `probe_e0314_terrain_widget_emu.py`：**190/190 PASS**（输出 sha256 `e9bc85ce81705cd2600b858c4d687bb21b78dfbab9c4a14277e9c07338eac9fd`；`--write` 双跑同哈希、`--check` ALL-MATCH，摘要文件 sha256 `68f2acc06ce01ff5c8407f1045c61d9486c58218f5e97756ba1cd0f48ce9d093`）。
- 对拍量：Q1 读 825 项＋刷涂 20 场景整表逐 dword＋变体表 17 例；Q2 2304 Set＋1152 Is；Q3 四高度函数 ≈7900 点＋13 条并发 26 帧全链＋Stop/StopAll/烘焙 9 场景；Q4 生命读 60＋写 150＋坐标 180。全部逐位一致。
- `cargo test --workspace --test evidence_index_format`：**5/5 PASS**（共享档登记后跑，见提交前验证）。
- 提交：`window_stage.py commit`，圈定本窗文件（探针×2＋rig＋models＋摘要×2＋e0314.md＋四共享档＋任务记录）。
