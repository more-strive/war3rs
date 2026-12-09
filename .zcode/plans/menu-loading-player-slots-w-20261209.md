# 写码｜屏 22 加载玩家槽（menu-loading-player-slots-w，2026-12-09）

开工 HEAD：`7ce894a4`（派工基点同值）。工作树干净。菜单台账下一节 = R149。

## 目标

消费 `7ce894a4` 落库的 E-0287 增补（E-0287D），把屏 22 `CLoadingPlayerSlot` 接到屏 1
`CLoading` 的已证创建、就绪消费与释放路径：

1. `FUN_6f2bda00` 四站绑定（ReadyHighlight/Level/Name/Race → +0x174/+0x168/+0x16c/+0x170），
   粗键=行玩家 id（每行独立名空间），零注册。
2. `FUN_6f2eb0a0` + `FUN_6f2ddcc0` 玩家槽带：行创建、字段写回、push_back、锚与高度累计、
   三趟（普通/封锁/观察者）显式输入。
3. `FUN_6f2e7960` 就绪消费：门 +0x1e4==0 ∧ +0x1d4≠0 ∧ +0x1cc<+0x1d4，逐字节匹配
   行 +0x178 → `FUN_6f2e8b10(1)` → 行 +0x174 vt+0xd4（显），收尾游标=计数。
4. 释放站：`FUN_6f2b1190`（持有者清空）/`FUN_6f2ad1e0`（持有者删除）/`FUN_6f2ab620`
   （CLoading 删除析构两 tag 释放）三者的分工——行帧归帧树、指针数组与就绪流归本带。

## 证据 ID 与依赖

| 面 | 证据 | 引用点 |
|---|---|---|
| 四站对表/字段/接收类/失败语义/尾虚调槽52 | E-0287 增补·事实⑤ | `docs/evidence/e0287.md` 增补段 |
| 粗键=行玩家 id（EDX 转发链）/每行独立名空间 | 事实⑥ | E-0163①（外层桶表节点首字段==粗键） |
| 数组带清点/分档旗/三趟/尾段高度 | 事实⑦ | E-0177 GRD 高度自适应同原语 |
| 逐槽填装（行创建/字段/push_back/锚/行高） | 事实⑧ | 伪码 `FUN_6f2ddcc0`（本窗复核 raw） |
| 更新体/高亮体/显隐极性裁决 | 事实⑨ | E-0177 极性（0xd4=显/0xd0=隐） |
| `Loading.fdf` 双档语料（独立根/6 声明/版本覆盖） | 事实⑩ | E-0124、E-0165 §⑨、E-0130 全哈希 |
| 拆卸/释放链 | 事实⑪ | E-0064 字段面 |
| 屏 1 13 绑定/三段门/`+0x1e4` 旗标 | E-0165 §B2 | `binding.rs` `LOADING_TABLE` |
| 屏 1 帧泵（槽3 三臂/槽11 每帧门） | E-0271③④ | `glue/loadingpump.rs` |
| 行对象 0x17c / ctor / vftable / 构建器 | E-0013、E-0287① | `glue/builders.rs`、`loading_targets.rs` |

raw/摘要（本窗复核，未投新 job）：`evidence/summaries/e0287d-screen22-band.txt`（122/122 PASS，
双跑同哈希）、`evidence/raw/out-20261209072208-e0287d-screen22-band-7x61.json`（`FUN_6f2ddcc0`
/`FUN_6f2e8b10` 伪码 + callers 三投）、`evidence/parsers/probe_e0287d_screen22_band.py`、以及
E-0165-a raw 内的 `FUN_6f2e7960` 伪码（本窗逐句复核字节读形）。

## 同偏移冲突核对（+0x1d4/+0x1d8，本窗不做合并）

- E-0287D ⑤/⑨ 体级（`FUN_6f2e7960` 伪码）：`uVar2=*(u32*)(this+0x1d4)` 计数、
  `bVar1=*(byte*)(idx + *(int*)(this+0x1d8))` **逐字节读**、游标 `+0x1cc`、
  行数 `+0x1c0`、行指针数组 `+0x1c4`。
- E-0271③（`FUN_6f2da460` case0 描述）与产品模型 `glue::loadingpump::LoadingQueue`：
  `{+0x1d0 上限, +0x1d4 计数, +0x1d8 数组, +0x1dc 容量}`，元素按 `u32 标识` 承载，
  2 的幂扩容。
- 判定：同一 CLoading 对象同一偏移，两处都认 `+0x1d4=计数`；**元素宽度冲突**
  （u32 标识 vs 单字节）与「2 幂扩容 ↔ 就绪流长度」关系未证（case0 体本窗未复读）。
  故：本窗**不合并、不改 `LoadingQueue`**，就绪流以带内独立显式输入承载；冲突登记为
  未决，队列转就绪流需单独证据。

## 实现范围

1. `crates/war3/src/fdf/cframe.rs`：名字表加粗键层（`register_child_name_scoped`
   /`find_child_scoped`，`COARSE_KEY_SLOT55=0` 为无作用域旧形）——E-0163①/事实⑥ 的两级表
   模型补齐（模型原为「外层粗键退化为单桶」）。
2. `crates/war3/src/fdf/slot55/loading_band.rs`（新）：
   - `PLAYER_SLOT_TABLE`（index 22 / class `CLoadingPlayerSlot` / slot55 `0x6f2bda00` /
     4 行 / 零事件 / 零使能 / 零通道）；
   - `bind_player_slot_row`（复用 `bind.rs` 的 `FieldDomain`/`BindEvent`/引用计数挂接，
     查名走行粗键）；
   - `LoadingBand`（容器 +0x1b8 / 计数 +0x1c0 / 数组 +0x1c4 / 容量 +0x1bc / 量子 +0x1c8 /
     游标 +0x1cc / 就绪计数 +0x1d4 / 就绪流 +0x1d8）＋ `BandEvent` 事件面；
   - 行锚 `y` 与累计高按 `h-0.001875`（`ROW_SPACING`）；行高由调用方显式输入
     （`vt[(行+0xb4)]+0x1c` 度量未建模）；
   - 就绪消费 `consume_ready(gate)`；释放 `clear()`/`release()` 分离。
3. `crates/war3/src/fdf/slot55.rs`：模块声明与 re-export。
4. `crates/war3/src/glue/loadingpump.rs`：`LoadingScreenRt` 持 `Option<LoadingBand>`
   （CLoading 属主）+ `attach_band`。
5. `crates/war3/src/menuflow/runtime.rs` **仅装载臂**：`enter_loading_screen` 建宿主
   （容器=屏 1 `LoadingMeleePlayerContainer`，缺容器=结构化行不静默）＋
   `loading_band_push_player`/`loading_band_ready`/`loading_band_release` 三入口。
6. 新测试 `crates/war3/tests/slot55_loading_band_e0287d.rs`。

不触：屏 11 `ChatTextArea`、对局 `game_client`、渲染组合点、`LoadingQueue` 语义、
`loading_visibility_calls` 矩阵、`bind.rs` 既有表。

## 验收输入与预期

| 向量 | 输入 | 预期 |
|---|---|---|
| 全在场 | 4 名全在树的行 | 4 字段挂接 + 隐藏 ReadyHighlight + 行入数组 |
| 四项分别缺失 | 逐名各缺一次 | 该字段空、其余写回、`RowAborted`、不入数组 |
| 零注册 | 表结构 | 4 行零 `event`/零 `enable_gate`/零 `column_channel` |
| 两行同名隔离 | 两行同 4 名 | 各按行 id 取到不同帧；无域串扰 |
| 建时就绪 | `+0x268==1` | 隐藏→显示序（`BuildReady`） |
| 分帧追加 | 逐帧追加 id 字节 | 只消费未读段、游标推进、重复 id 重发显 |
| 未知 id | 流含未注册 id | 无行匹配、游标仍推进 |
| 关门后重开 | `gate!=0` → `gate=0` | 门关保留游标零广播；重开继续消费 |
| 重建不留脏引用 | `release()` 后重建 | 计数/流/数组清零，行帧归帧树（不误销毁） |
| 容器高度 | 三行 h 已知 | `acc += h-0.001875` 逐行、锚 y 逐行递减 |
| 真档对合 | 生效 `War3xLocal.mpq` `Loading.fdf` | 6 声明序/名/类型 = 表；容器帧在编译树内 |

命令：`cargo test -p war3 --test slot55_loading_e0165 --test screenmgr_loading_e0008
--test loading_vertical_e0212_e0121 --test evidence_index_format` ＋ 本窗
`--test slot55_loading_band_e0287d`；`cargo check -p war3 --lib`。全量未跑（多窗口令）。

## 未决（本窗新登记候选）

1. `FUN_6f2afc10` 增长量子体未取（容量扩容的量子来源）——模型按「最小所需容量」承载并标记。
2. 行高度量 `vt[(行+0xb4)]+0x1c` 的取值体（布局 face）未建模——显式输入。
3. 行名字解析链 `FUN_6f2e8970`/`FUN_6f24a890(1)`/`FUN_6f2ddef0`（旗=1 格式化）未逐体
   ——名字显式输入，格式化支记 Pending。
4. `vt+0xd8`（行创建中止支）语义未证——中止后帧保留在树上，不销毁。
5. `+0x25c` bit6 施加对与 `FUN_6f2e88c0`/`FUN_6f3266a0` 未逐体——不建模字段值。
6. `+0x1d4/+0x1d8` 与 `LoadingQueue` 元素宽度冲突（见上节）——需单独证据。
7. 观察者数 `FUN_6f039860` 与 `+0x270==1` 分档门体级未钉——三趟按显式输入。
8. 就绪流真生产方（写 `+0x1d4/+0x1d8` 的站）与计时器 `FUN_6f7c02e0` 注册站未钉。

## 收刀（2026-12-09，本窗实测）

### 验证结果（实际输出；全量未跑〔多窗口令 2026-12-05〕）

- 新测 `slot55_loading_band_e0287d`：**17 passed; 0 failed**（表身份/四站表/摘要对表/生效档
  声明对表/投影同构/真档容器/全在场/四项分别缺失/建时就绪/两行同名隔离/锚与累计高/容量
  量子/就绪流分帧含未知与重复/关门保留游标/清空不销毁帧/释放后重建/真档真树绑定）。
- `slot55_loading_e0165` **11 passed; 0 failed**；`screenmgr_loading_e0008`
  **6 passed; 0 failed**；`loading_vertical_e0212_e0121` **3 passed; 0 failed**；
  `evidence_index_format` **5 passed; 0 failed**。
- `cargo check -p war3 --lib` **EXIT=0**（28 warnings 全为既有基线）。
- `rustfmt --edition 2021 --check` 七文件 **FMT-CLEAN**。

**绕行说明（他窗在途阻断）**：他窗 `worldrender-pre2-host-w` 在途改
`bin/game_client/{cli,headless,windowed}.rs` 与 `render/particle2*.rs`、`model3d/particles.rs`
（`apply_particles_pref` 挪入 `g.particles`，两边尚未同时改完），`bin "game_client"` 编译
失败 ⇒ `cargo test --test …` 连带无法产出 libtest。本窗五套件改用
`cargo rustc -p war3 --test <名>` 单目标构建（不编 bin）＋直跑
`target/debug/build/war3/<hash>/out/<名>-<hash>.exe`（同一测试二进制，零触碰他窗文件）。
该窗收口后 `cargo test --test …` 可原样复跑复现上述读数。

### 落码中查出的真档结构勘正（本窗新事实，已入测试锁）

生效档 `Loading.fdf` 的 `LoadingPlayerSlot` 子树是**嵌套形**：root 两直接子帧
（`ReadyHighlight` HIGHLIGHT ＋ `LoadingPlayerSlotBackdrop` BACKDROP），三 `TEXT`
（Level/Name/Race）挂 `Backdrop` 下——声明面 6 条（root＋5）原序不变，但**不是**五行平铺。
原 `binding_station_def()` 平铺四站形式据此撤回，改同构嵌套；新测
`projection_matches_effective_fdf_shape` 逐层（深度/类型/名）对生效档编译树钉死。
四站查名仍按行粗键平作用域命中，嵌套不影响绑定与两行隔离。

### 落码面（五文件）

1. `crates/war3/src/fdf/cframe.rs`：两级名字表（`name_nodes: Vec<(u32,String,FrameId)>`、
   `find_child_scoped`/`register_child_name_scoped`；旧 API 委托 `COARSE_KEY_SLOT55`）。
2. `crates/war3/src/fdf/slot55/bind.rs`：`bind_row_scoped(…, coarse)`，`bind_row` 委托粗键 0。
3. `crates/war3/src/fdf/slot55/loading_band.rs`（新）：表＋行带＋三趟＋就绪消费＋释放分工。
4. `crates/war3/src/glue/loadingpump.rs`：`LoadingScreenRt.band` ＋ `attach_band`。
5. `crates/war3/src/menuflow/runtime.rs`（仅装载臂）：`LoadingMeleePlayerContainer` 挂行带
   ＋三显式入口＋`LOADING-BAND-*` 结构化行。
6. `crates/war3/tests/slot55_loading_band_e0287d.rs`（新，17 用例）。

### 未决去向

原登记 8 项全部保留（其中 `+0x1d4/+0x1d8` 与 `LoadingQueue` 的同偏移冲突**裁决不合并**，
按体级字节读承载、不动 `LoadingQueue`），并已逐条写入 `docs/evidence/e0287.md`
「消费注记」未决表与 `loading_band` 模块头。
