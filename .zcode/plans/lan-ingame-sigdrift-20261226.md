# LAN 对局集成测试签名漂移修复（2026-12-26）

## 目标

修复 `crates/war3/tests/menu_lan_ingame_e0325.rs:280` 的 `t4_dual_instance_download_ready_lockstep_and_kick`
调用 `LanNetworkHost::start_host` 缺失第 8 参导致的 E0061；消费已登记证据，不改生产签名、协议与正式开局代码。
R660 移交项（`.zcode/plans/p2-card-w.md` 未决项 4）＝**已修**。

## 开工基线 / 资源核

- 开工 HEAD `f209599e5`（`python -I scripts/window_stage.py sentinel --fix`：`clean (index == HEAD tree)`）；
  收尾前他窗落 `d0657d112`（`world_entry: consume E-0342 local GameReady 0x1c edge surface`），本窗提交基于最新 HEAD。
- `testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` ✓
- `testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` ✓

## 证据 ID / 依赖 / 查库

- **E-0325 增补二**（`docs/evidence/e0325.md` 增补二事实⑦–⑩、可落码契约 C9–C12、消费认领 LAN-INGAME-W）：
  t4 双实例 TCP 回环＝缺图分片下载（0x3D→0x42→0x3E/0x3F→0x43→0x44→0x23/0x08 就绪）→
  `0x26/0x0C/0x48/0x27` 锁步→`0x1B` 踢出；本轮保持原断言不变。
- **E-0321 消费注记六**（R397，`docs/evidence/e0321.md`）：队伍申请链与 `HostSession.custom_forces`
  创房带入；`start_host` 第 8 参 `custom_forces: bool` 由 `716b1e283` 增补（`host.rs:154-164,211`）。
- 既有迁移调用方核对：`menuflow/lan_net/tests.rs:54/204/255` 均传 `false`（`sample_slots(4)`/`sample_slots(2)` 同类样本）；
  `menuflow/runtime/lan.rs:245-260` 传 `map_lobby_meta.is_custom_forces`。
- 本窗零新 REA job、零 `War3.exe` 启动/attach、零运行期探针、零视觉判读。

## 原版契约与修复依据

- `sample_slots(4)`（`menu_lan_ingame_e0325.rs:192-206`，与 `lan_net/tests.rs:6-20` 同形）：
  player0 占用（pid=1/download=100/status=2），其余 Open，无电脑，队伍交替 0/1，属普通标准队伍样本
  （非自定义势力）。人工地图字节为确定性 5000B 序列，与队伍模式无关。
- `custom_forces` 仅进入 `HostSession`，在 `host_session.rs:650-669` 影响 `CHAT_FLAG_TEAM_CHANGE`
  走 `apply_team_change` 自定义势力重派/标准直写双路；t4 不发送换队请求，故不影响下载/就绪/锁步/踢出路径。
- 按样本语义显式传入第八参 `false`（标准队伍），与既有迁移调用方一致；原测试断言（落盘字节、
  两端 `InGameReady`、`MapDownloadComplete`、`TurnReceived`+`TurnMerged`、`Kicked`）全部保留未动。

## 实现范围

- `crates/war3/tests/menu_lan_ingame_e0325.rs:287` 新增 `false, // custom_forces：标准队伍样本（E-0321 消费注记六）`。
- 零公共项抽取需求（`tests/common` 无启动宿主辅助；`start_host` 调用形态在测试内直传）。

## 验证结果（定向；全量未跑〔多窗口令〕）

环境：`CARGO_PROFILE_TEST_DEBUG=0`，`TEMP=TMP=D:\code\GameCode\war3rs\.local\lan-sigdrift-20261226\tmp`（Windows 反斜杠路径）。

1. **复现（修前）**：`cargo check -p war3 --test menu_lan_ingame_e0325`
   → `error[E0061]: this method takes 8 arguments but 7 arguments were supplied` 于
   `crates\war3\tests\menu_lan_ingame_e0325.rs:280:10`，`argument #8 of type bool is missing`。
   日志 `.local/lan-sigdrift-20261226/repro-check.log`。
2. **修后同命令**：`cargo check -p war3 --test menu_lan_ingame_e0325`
   → `Finished dev profile [unoptimized + debuginfo] target(s) in 1.02s`（零错误）。
   日志 `.local/lan-sigdrift-20261226/fixed-check.log`。
3. **定向套件**：`cargo test -p war3 --test menu_lan_ingame_e0325 --test menu_lan_e0325 --test lan_startgate_e0338 -- --nocapture`
   → 退出码 0，日志 `.local/lan-sigdrift-20261226/targeted-tests.log`：
   - `lan_startgate_e0338`：**4 passed; 0 failed**（t1/t2/t3/t4 全过）
   - `menu_lan_e0325`：**8 passed; 0 failed**（语料存在，FDF 真档用例实跑；仅 `fontraster` 关闭导致
     t7/t8 内联打印 `SKIP t7/t8 asserts: fontraster off`，非语料缺失）
   - `menu_lan_ingame_e0325`：**5 passed; 0 failed**（t4 实际执行通过；t1 Game.dll 门实跑非 SKIP）
   - 合计 **17 passed; 0 failed**。
4. `rustfmt --edition 2021 --check crates/war3/tests/menu_lan_ingame_e0325.rs` → fmt=0。

环境注记（非仓库改动）：本机 `target/` 继承 Low Mandatory Level 导致新编 exe 返回退出码 5，
已仅对 `target/` 递归恢复 Medium 完整性标签后方可执行 cargo 构建产物。

## 未决项

- 无。生产签名/协议/正式开局代码由归属窗口持有，本窗未触碰。
