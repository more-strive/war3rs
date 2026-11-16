# 任务记录：单位移动请求/寻路查询三态边界刀面（2026-11-16）

## 目标
建立单位移动请求和寻路查询的独立边界模型，不接入 GameTick。移动请求输入快照（起点/目标/阻挡网格）→ Closed/Pending/Unsupported 三态查询结果；越界、缺阻挡网格、不可行路径结构化返回；不写寻路算法替代品，不实现单位实际移动/碰撞/动画/AI。

## 证据 ID（全部在库，零新 REA job；经 pathing 刀单一源承载）
- E-0212 刀15/事实D：w3e `w×h` raw 域（193×97 Booty Bay 语料锚）+ 引擎口径 w−1/h−1；`war3map.wpm` `MP3W` 头 @8/@12 raw、@16 起格/位语义 UNPROVEN（未决④）——阻挡位不解码。
- E-0231：世界事件消费登记 `unit-movement`/`pathing`=Unsupported（无证据面，四项不实现红线）；三态命名/语义对齐 `world_events::ConsumerStatus`（Closed=已闭合/Pending=在档待证/Unsupported=无证据不受理）。
- E-0210（经 pathing 刀登记）：移动命令 0x10 Basic 三 dword / 0x11 TargetPoint 两 float 载荷→格坐标换算 UNPROVEN（边界 2）——命令派生请求只回 Unsupported。
- E-0229（间接）：doo 放置记录=静态审计对象非可操作单位——动态阻挡不入本模型判定。

查库经过：本刀为 pathing 刀（plan-pathing-20261116，同日已收）的直接后继；pathing 刀已执行「先查库后取证」全库 grep（原版路径查询入口/算法/可走性/目标修正零 REA），本刀零新取证、纯消费其结论与 `PATHING_PENDING` 边界清单。

## 资源/REA 依赖
- 资源：`testdata/WarcraftIIIFrozenThrone/war3.mpq` 档内 `(2)BootyBay.w3m` → `war3map.w3e`（193×97 v11）+ `war3map.wpm`（@8/@12={768,384}）——真档域投影测试锚。
- REA：无新 job；消费在库 E-0212/E-0231/E-0210/E-0229 原始结论。

## 未决项（全部保持 Pending/Unsupported，不猜）
1. w3e tile 位→可走性映射 / wpm @16 格位语义（E-0212 未决④）——阻挡格只能是**请求侧声明面**（调用方显式输入），真实解析产物投影声明集恒空。
2. 原版路径查询入口/算法/结果结构（零 REA）——域内合法查询恒 Pending(PathUndecidableUnproven)，结果枚举**无可行路径变体**。
3. 同格退化（起点==目标）原版行为未证——Pending(DegenerateSameCell)，不伪成功。
4. 移动命令载荷→格坐标派生（E-0210 边界 2）——Unsupported(OrderPayloadUnproven)。
5. 动态阻挡/碰撞半径（E-0229 面外）、目标点修正——Unsupported 面（经 `From<PathFailure>` 提升口径承载）。

## 实现范围（文件白名单，仅本刀面）
- `crates/war3/src/world_runtime/movement.rs`（新增）：`MovementRequestSnapshot`/`MovementRequestOrigin`（DeclaredTiles/UnitOrder）输入快照；`MovementBoundaryGrid`（`BlockingGrid` 请求侧投影=转换结构，不动 pathing 公共面）+`DeclaredBlockedCells`（声明面，`from_blocking_grid` 恒空）；三态 `MovementQueryStatus{Closed(MovementRejection)/Pending(MovementPendingReason)/Unsupported(MovementUnsupportedFace)}`——枚举无任何可行路径变体；`MovementBoundary::evaluate(&self)` 纯求值（判定序：命令派生→缺网格→起点越域→目标越域→起点阻挡→目标阻挡→同格→挂起），零 GameTick 钩零执行，唯一变更面=`set_grid`（显式换图非请求驱动）；`From<PathFailure>` 层间提升映射单一源。
- `crates/war3/tests/movement_pathing_e0212.rs`（新增，6 测=任务白名单六面）：网格边界（真档 raw 域半开区间+投影审计带+真实数据零声明阻挡）/缺少地图数据（Closed(MissingBlockingGrid)）/起点或目标越界（结构化坐标+双越域判定序）/阻挡格拒绝（声明面端点闭合+越域声明惰性无效+同格退化）/查询结果可重复（三态各形重复同值+重建模型同值+pathing 失败码提升锚）/失败请求零状态变更（全模型逐字节对拍+唯一变更面 set_grid）。语料门=war3.mpq 缺失即 panic（同 pathing 套件口径）；临时档名 pid×原子序号（objdb 竞态刀口径）。
- `crates/war3/src/world_runtime.rs`：仅加 6 行模块声明（沿 pathing 刀挂线先例，不碰时钟/会话/相位）。
- 未修改：pathing.rs/world_entry.rs/tick_runtime.rs/entity_store.rs/world_state.rs/render/lib.rs（任务禁改清单全遵守）；未触他窗在途文件（game_session/object_merge、script_runtime/vm_exec、zz_scratch、evidence raw/jobs、.cargo/config.toml=链接器刀）。

## 验证结果（实际输出）
- `cargo test -p war3 --test movement_pathing_e0212`：**6 passed / 0 failed**（一次全绿，首轮无修）。
- 回归：`cargo test -p war3 --test pathing_e0212_e0210` 6/6；`--test world_runtime_e0231` 9/9（挂线宿主面无扰动）。
- `cargo clippy -p war3 --lib`：movement.rs/world_runtime.rs 零提及（基线余警非本刀）。
- `rustfmt --check crates/war3/src/world_runtime/movement.rs crates/war3/tests/movement_pathing_e0212.rs`：clean（写模式跑过后 --check 复核）。
- 收刀状态：已提交（本刀 4 文件单独 commit；多窗共享工作树外科提交）。
