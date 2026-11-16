# 任务记录：P2 寻路与地形阻挡刀面（2026-11-16）

## 目标
从 W3E / 路径纹理（wpm）/ 对象数据建立阻挡网格数据模型；为单位移动命令提供结构化路径结果；记录路径失败、目标不可达与边界情况。证据不足 → 只完成数据模型与 Pending 分支，不实现 A*/速度/碰撞半径/目标吸附。

## 证据 ID（全部在库，零新 REA job）
- E-0212 刀15：w3e v11 tile 7B 读法 + w×h 域 + 引擎 w−1/h−1 + 尺寸等式；事实D：war3map.wpm `MP3W` 头（@4 恒 0、@8/@12 raw、数据自 @16）格语义 UNPROVEN（未决④）；tile 位→可走性映射无 REA、行列映射消费端 UNPROVEN。
- E-0210 表1/表3：移动命令子码 0x10 Basic / 0x11 TargetPoint、命令码 dword、wire 载荷序；Basic 三 dword 与 TargetPoint 两 float 的坐标系/业务语义 UNPROVEN（边界 2）。
- E-0229 放置记录：doo `EntityInstance`=静态审计对象（非可操作单位），动态阻挡未证。
- E-0231：`unit-movement`/`pathing`=Unsupported（无证据面，世界模拟本体未开）。

查库经过：`docs/evidence/` 全库 grep 仅命中 e0229/e0231 的 Unsupported 登记；`evidence/summaries/` 命中为同名子串误中；原版路径查询/可走性/目标点修正零 REA。先查库后取证结论=空洞，按纪律本窗不投 job（取证与写码分窗）。

## 资源/REA 依赖
- 资源：`testdata/WarcraftIIIFrozenThrone/war3.mpq` 档内 `(2)BootyBay.w3m` → `war3map.w3e`（193×97，v11）+ `war3map.wpm`（@8/@12={768,384}）。
- REA：无新 job；消费上述在库 E-ID 原始结果与摘要。

## 未决项（全部保持 Pending，不猜）
1. w3e tile level/flag/byte 位→可走性映射（需 REA 读体消费侧）。
2. wpm @16 起格/位语义（E-0212 未决④）。
3. 原版路径查询入口/算法/结果结构（零 REA）。
4. 目标点修正（吸附/最近可走格）规则（零 REA）。
5. 单位移动/寻路世界模拟本体（E-0231 未决①，Unsupported）。
6. 对象动态阻挡/碰撞半径（E-0229 静态审计面外）。

## 实现范围（文件白名单，仅本刀面）
- `crates/war3/src/world_runtime/pathing.rs`（新增）：`BlockingGrid`/`BlockingGridSources`/`PathPlanner`/`PathJournal`/`PathQuery`/`PathResult`/`PathFailure`/`TargetCorrection`/`MoveOrderPathReceipt` + `PATHING_PENDING`；`query`/`evaluate` 恒 Pending，零执行钩。
- `crates/war3/src/world_runtime.rs`：仅加 6 行模块声明（不碰时钟/会话/相位）。
- `crates/war3/tests/pathing_e0212_e0210.rs`（新增，6 测）：真档网格 raw 投影 + wpm 头锚 + 固定坐标双查同值 + 边界/不可达/缺档/目标修正 + 移动命令回执 + 台账有界单调。
- `docs/evidence/e0212.md`：消费注记（不触碰他窗在途的 EVIDENCE.md / e0231.md）。
- 未修改 UI、JASS VM、网络协议、mapload/render 及他窗在途文件。

## 验证结果
- `cargo check -p war3 --lib --target-dir target_p2`：Finished（绿）。
- `cargo test -p war3 --test pathing_e0212_e0210 --target-dir target_p2`：6 passed / 0 failed。
- `cargo test -p war3 --lib world_runtime::pathing --target-dir target_p2`：4 passed / 0 failed（首轮 3/1 因合成测试向量字节序笔误 `01 80`→`80 01`，已修；真档集成测试始终绿）。
- `cargo test -p war3 --test world_runtime_e0231 --target-dir target_p2`：9 passed / 0 failed（回归）。
- rustfmt 三文件 clean；`world_runtime.rs` diff=6 行模块声明（无他面改写）。
- 收刀状态：已提交（本刀 5 文件单独 commit；多窗共享工作树，他窗 world_entry/live_state/netcmd/chain/EVIDENCE/e0231 在途不碰不代提交）。
