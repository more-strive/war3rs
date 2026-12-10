# 任务记录：LOADCHAIN-W 写码窗（E-0338 消费；载图 E2E 第二窗）

日期：2026-12-10。窗型：写码窗（消费已登记证据，零 REA job、零 War3.exe、零探针）。

## 目标

消费 E-0338（取证窗 ac5cb0652d6d）：`loadingpump.rs` LOAD_TASK_MAP 占位换真链＋
装载会话执行链结构层落码＋menuflow 交接点接线。

## 证据 ID

E-0338（G1/G2/G3 消费；G4 不落）＋既有 E-0229 面2/E-0271/E-0212/E-0238/E-0287。
权威面=docs/evidence/e0338.md G1–G3 节；验收向量=evidence/summaries/
e0338-loadchain.txt（sha256 2bec8726…cfe905a）。

## 实现范围

- `glue/session_channel.rs`（新）：64 桶键注册表（桶=键&0x3f；节点
  {+0xc 环链,+0x10 键,+0x14 值,+0x18 载荷}；重注册更新 +0x18；通知派发=+0x14
  值面）＋键族常量（72/78/79/7a/7b/81，7b 与 loadingpump 编译期对合）＋
  CallbackObserver vftable 0x6f986ff4＋BNET 'TENB' 魔数。
- `game_session/loadchain.rs`（新）：GameStart 键 10 站表（kind 七态）＋
  normalize_session_mode（FUN_6f2856d0 分支表）＋session_load_exec
  （FUN_6f282fc0 形：存档局门 0x200〔与 loadingpump 带门编译期对合〕＋速度分类
  0x4000000→2/0x1000000→0/0x8000000→3/else→1）＋SLOT55_COMPLETION_TAIL 7 步＋
  metadata_preload（步长 0x6c/头偏移 8）＋register_session_panel（键 79/7a/7e/
  81/78 注册序）。
- `glue/loadingpump.rs`：LOAD_REQUEST_MAP/占位字段/占位事件撤销→类型化
  LoadRequestRecord{+0x14 路径,+0xc flags,+0x10 adv_flags}＋
  register_load_request/arm_game_start_observer/slot55_completion_notify
  （显式输入驱动；+0x610 生产值源=世界相位会话柄——接线沿留不造）。
- `menuflow/runtime.rs`：loading_request_placeholder→loading_request_chain；
  两生产调用点（Skirmish Play/LAN StartGame 臂）传真记录＋布防。
- `menuflow.rs` 测试：0x11 占位钉与 Some(1) 占位钉→类型化记录钉。

## 未决项

- 运行期触发序（7e 通知相对世界构建的时序）不建模——E-0231 未决7 口径不变。
- 槽55 完成尾的体级触发分支未逐支钉（E-0124/E-0165 消费面）——slot55_completion_notify
  为显式输入驱动入口。
- **他窗知会（归 b1610eaa 该窗）**：HEAD lib-test 档被
  `glue/textarea/scrollbar.rs:262` 测试内 `super::anchors`（应 crate 路径）挡编译
  ——本窗零触碰，验证走隔离树（.local/iso-loadchain 验证补丁不入库）。

## 验证结果

- `cargo test -p war3 --test loadchain_e0338`：**7 passed / 0 failed**（主树
  --test 档；本套件钉跨模块键单一源/执行链组合序/站表域/类型化事件序/摘要
  sha256 2bec8726…）。首跑 1 红＝通道派发面误用 +0x18 载荷（应为 +0x14 值面）
  ——对拍抓红后翻正（e0338.md 消费注记如实记）。
- 模块内单测：session_channel 4＋loadchain 7＋loadingpump（占位改类型化链）
  ——lib-test 全档跑受上条他窗 bug 挡（主树），隔离树同域回归（loading/
  skirmish 过滤）额度截断未跑完；模块单测的编译面已由 loadchain_e0338（依赖
  lib 全量编译）与 lib 非测档编译覆盖。
- `cargo test -p war3 --test evidence_index_format`：**6 passed / 0 failed**
  （索引行开发列改「落码待验」后复跑）。
- 全量未跑（多窗口令）。零 crates 外触碰；零 War3.exe/attach/探针/视觉判读。
