# 世界渲染线 w44 第51轮｜SPLAT-DEFER-EV 纯取证（2026-12-09）

> 轮号记法：台账圈号字至 ㊿（50）止，51 起无单字圈号，本窗起用阿拉伯数字「第51轮」；提交前重读台账末节核定，
> 被占则顺延（先落保号、后到让号）。

## 目标

清账 `docs/evidence/e0300.md` 增补十八 §F6「新沿留」中可静态项四件（`[+0x9c4]` 非零分配方与真机装载时序两项＝运行期，归他机，本窗不取）：

1. ① `FUN_6f7438d0`（v<11 tile 装载路径）投 loader 向量——增补十八 §D 四基线图全 v11 未覆盖档；执行台合成 v<11 档对拍。
2. ② `FUN_6f368e00`（`0x6f3688bf` 的第二读者）全函数转录与语义。
3. ③ rec[8] 低半字节钳制上限 `[+0xf0]`（tileset 数）的运行期写方＝E-0314 U-1 装载链静态半边（对账 E-0314 在档面＋ERRATA-W `3750d922` 已钉真式 `0xE0|flag&0xF` 按 `[+0xf0]` 钳制）。
4. ④ byte13 位语义＝E-0298/E-0314 rec+0xc 旗域在档面对账与缺口腔证。

## 证据 ID

- 宿档：E-0300（增补十六 §D/§F①、增补十七 §D/§F、增补十八 §C/§D/§F6、勘误裁定节）；本窗产出落 **增补十九**，零新 E-ID。
- 对账：E-0212 刀15（`FUN_6f7438d0`/`FUN_6f743820`/`FUN_6f72b110`/`FUN_6f733490`/`FUN_6f733230`/`FUN_6f72ee70` Ghidra 伪码在库 raw `out-20261113023843-e0212d15d-w3e-tilefields-rj0d.json`／`out-…021154-e0212d15b-…json`）、
  E-0252 事实①（`FUN_6f73d020` tileset 装载编排体／`FUN_6f6bffa0` CTerrainDB／Terrain.slk 177 行）、
  E-0314（Q1 rec+0xc 旗域、U-1/U-2）、E-0298（无 rec+0xc 高字节条目＝缺口本体）、E-0313 站⑮（`FUN_6f368480` 帧序）、
  E-0254（`0x6f368841/0x6f3688bf` 字节钉）、E-0321（`[0x6fbed448]` 非 WorldEdit 模式配置装载门）。

## 资源/REA 依赖

- 目标身份（开工实核一致）：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、
  `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（`testdata/WarcraftIIIFrozenThrone/`）。
- 开工 HEAD `3750d922`；`git fetch` 后 `origin/main` 同步；任务书开窗 HEAD 一致。
- REA：`--status`＝驱动未运行／Ghidra 桥冷／队列 5；按公共纪律不自行预热、不 `--stop`、不投冷桥；四面全为体级静态＋执行台，
  全程零桥（capstone＋`uc_emu32`＋在档合成流真装载器台架复用），零 REA job。
- 语料只读：`TerrainArt\Terrain.slk`／`UI\WorldEditData.txt`（经 `probe_e0130_mpq_effective.Arch` 按 E-0130 生效序取 War3Patch.mpq exact）。
- 红线：零 `War3.exe` 启动/attach、零运行期（进程内存类）探针、零视觉判读/OCR；零 `crates/` 触碰。

## 查库结果（命中即引用，不重复取证）

- `FUN_6f7438d0`：E-0212 刀15 Ghidra 伪码在库（raw d15d＋摘要 487–554 行）——本窗不重取伪码，改为**指令级直读复核＋执行台向量**
  （伪码两处关键读法以 capstone 逐条复核：`0x6f7438e0 cmp esi,0xa`／word 写站 `0x6f743a46`；并把摘要未定的逐版本步长钉死）。
- `FUN_6f733490`／`FUN_6f72b110`／钳制主循环：增补十六 §D 表＋增补十八 §D 真式＋在档台架——复用零改动。
- `FUN_6f368e00`：e0300 增补十八 §F6（仅列沿留）、e0313 站⑮（调用点上下文）、e0254（cmp 字节钉）——三处均无体转录，本窗为体级首录。
- `[+0xf0]`：E-0252 事实①已记「`FUN_6f713e90`…id 存 ctx+0xf4 数组 stride 0x10、ctx+0xf0 计数」摘要级——本窗补指令级写站、
  双通道普查、字母路径计数来源与 U-1 对账（引用其 §C6 语料锚不重跑）。
- byte13：E-0314 Q1 只记 byte12 位域；E-0298 全文 grep 零命中——缺口成立，本窗补位图。
- `TerrainCellRarity`／`TileSets` 节名：全库 grep 零命中——本窗首录。

## 取证与定谳（详 e0300.md 增补十九 A–D 节）

- **① v<11 tile 读体**：143 条全函数指令级复核＋五版本档（v3/v5/v8/v10）合成流真装载器逐字段对拍零不符；
  步长定谳 v3=23／v4=27／v5..7=31／v8..9=21／v10=13（E-0212「旧版 stride UNPROVEN」闭合）；byte8 真式跨版本一致
  （xor 自逆）；v∈[4,10) rec[0xc]＝读 4B 取低 word（byte13 可非 0）；v10＝直读 word；行号 f32 仅 v5..7（`ver−5 ≤2` 无符号）。
- **② FUN_6f368e00**：19 条全转录＝`[wf+0x644]/[+0x648]` 单位引用数组遍历、逐项 `call [[elem]+0x104]`、edx 透传、无返回值；
  容器生命周期（ctor 清零／析构／插入站恰 4／装载期清空）；槽 65 目标全镜像唯一（CUnit 主 vt `0x6fa4a704+0x104`＝`FUN_6f67fa20`，
  CHD 基类数组空）；`FUN_6f67fa20`＝可见性门→包围盒→色乘→`or [unit+0x2c]`→递归子模型；执行台四景（空容器/序/截断/可见性门）。
- **③ [+0xf0] 写方**：双通道普查（地形带 disp 普查 mov 21＝读 16＋写 5；全 .text 裸 disp32 1,444 处逐个解码互证同集）；
  写形 5 站＝ctor 清 0／表拆清 0／setter（全镜像零引用）／异对象两处（0x150B 单例、CWorldObjects ctor）；
  非零写方＝经 `[+0xec]` 数组头位移 4 间接写（普查盲区机理）；装载链两支（自定义=流 id 数含无效；字母=Terrain.slk 行数）；
  字母计数 18 谱钉值（'L'=6/'I'=9/'W'=6 与三基线图头对合）；重建后角点重映射环两体（`FUN_6f73d020` 尾／`FUN_6f723970`）。
  E-0314 U-1 对账：`mgr+0xa0` 权重表唯一填充站＝ctor `0x6f70c978`→`FUN_6f72f580`（18 条、value=id、weight=`FUN_6f701fb0`
  查 `[TerrainCellRarity]` `%02d`）；生效 `UI\WorldEditData.txt` 18 键值钉（Σ=570）；非 WorldEdit 模式该档不装载 ⇒ weight 恒 0
  （运行期取值语义带界沿留）。
- **④ byte13 位图**：十写站五宿主——bit0=0x100 可建造位＋bit1=0x200 判定缓存（`FUN_6f719fa0`：DB buildable＋邻格复核
  `FUN_6f72e430`/`FUN_6f72e320`；装载旗≠0 只算不写）；bit2=0x400＋bit3=0x800 cliff 角型判定缓存值/有效位（`FUN_6f72d1d0`，
  与 E-0300 行 2322 既档读法对合）；bit7=0x8000 笔刷去重位（`FUN_6f714e20` 编辑器笔刷带）；bit4/5/6 零写站（缺口腔证：
  word `[reg+0xc]` 全集 26 站立即数形全落 byte12 位域、寄存器形宿主非角记录带、非栈帧 `[reg+0xd]` 写站 0）。

## 落码契约

- SD-EV-1（v<11 tile 步长）：`mapload/w3e.rs` 接 v<11 地图时按增补十九 §A 步长表转录；验收＝台架合成流（探针
  `make_w3e_old/make_tile_old`）对 ver∈{3,5,8,10} 28B 记录逐字段一致（摘要 B5）。
- SD-EV-2（byte13 位语义）：产品消费 rec+0xc 高字节时按 §D 位图；验收＝摘要 D1/D2 钉值行机械对拍。
- SD-EV-3（钳制上界语义补注）：`render/terrain_geoset_source.rs::corner_tile_byte` 注释补「上界=`CTerrain+0xf0`
  tileset 条目计数」；验收＝现有测试不回归＋摘要 C9 钉值行。
  三件均为注释级/前置面，本窗零码。

## 未决项

1. `[+0x9c4]` 非零分配方、真机装载时序（增补十八 §F3/§F4）＝运行期，**维持归他机**。
2. `FUN_6f72e430`/`FUN_6f72e320`（bit0 邻格复核）只读未逐条转录——位语义不受影响，归后续消费窗按需。
3. `FUN_6f74a860`（[0x6fbee15c] 0x150B 单例 ctor）本体未转录（其 +0xf0 字段语义沿留）。
4. E-0314 U-1 运行期取值语义（weight 恒 0 时 `1+rand()%(0-1)` 的除零/取模行为）带界沿留（他机）。
5. v1/v2（ver<3）档：w3e 引擎门为 `ver∈[3,11]`（E-0212 既档），v<3 不入读——无向量需求，不取。

## 实现范围

纯取证零码：`docs/evidence/e0300.md`（认领块＋增补十九）、`docs/EVIDENCE.md`（E-0300 行 token）、`docs/TRACKS.md`
（台账末节索引渲染行 ㊿→51）、`.zcode/plans/worldrender-parity-ledger.md`（第51轮节）、本任务记录、
`evidence/parsers/probe_e0300_splat_defer_ev.py`＋`probe_e0300_splat_defer_ev_cd.py`＋
`evidence/summaries/e0300-splat-defer-ev.txt`。在档台架 `e0300_shev2_rig.py`/`e0300_shev2_models.py`/`uc_emu32.py` 零改动。
探索用反汇编/扫描脚本置 `.local/splat-defer-ev/` 不入仓。零 `crates/`、零 REA job、零 War3.exe 启动/attach、
零运行期探针、零视觉判读。

## 验证结果

- `python -I evidence/parsers/probe_e0300_splat_defer_ev.py testdata/WarcraftIIIFrozenThrone/Game.dll` → **120/120 PASS**、
  EXIT=0；双跑 stdout sha256 同 `eae15f954e78bb3fdad416ed1f7a04b516e71af052e29e923883639c51661805`；
  `--write` 落 `evidence/summaries/e0300-splat-defer-ev.txt`（14,277 B）；`--check` 逐字节同 EXIT=0。
- `cargo test --workspace --test evidence_index_format`：隔离树实跑（读数见收班补记）。
- 全量未跑（多窗口令 2026-12-05）；纯取证窗零 `crates/` 触碰，`cargo check` 不适用。

## 收班

- 行尾实读：`docs/EVIDENCE.md`／`docs/TRACKS.md`／`docs/evidence/e0300.md` HEAD blob＝纯 CRLF；台账＝纯 LF——共享档
  从提交时 HEAD 字节构造「HEAD＋本窗增量」blob（施加器 `.local/splat-defer-ev/apply_docs.py`：锚 count==1、CR/LF 守恒断言），
  `PATH=BLOBFILE` 经 `scripts/window_stage.py commit`；台账与本记录纯 LF。
- 号位：提交前重读台账末节核定第51轮。
- 他窗在途件（盘面，零触碰）：crates/ 全部 M/?? 件、`docs/evidence/{e0278,e0333,e0336}.md`、
  `.zcode/plans/{battle-parity-ledger,audio-ev3,battle-hud-ev10-w,menu-chat-layout-ev2,menu-e0287b-w}-*.md`、
  `evidence/{parsers,summaries}/` 下 e0325f 三件。
- 提交后核对：`git show --stat` 清单＝本窗七件；父提交＝提交时刻 HEAD；push 后核远端头。
