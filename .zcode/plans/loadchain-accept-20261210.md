# 任务档：E-0338 载图正式入口 headless 验收窗·lib 侧（载图 E2E 第三窗）

- 日期：2026-12-10。开工基线 HEAD `20d1a27d`（E-0338 消费落码 LOADCHAIN-W 已入库＝派发
  前置满足）；班内前移复核至 `d19d0622` 后提交。提交：**`a481eac1`**（window_stage 临时 index，files changed=5 回读核对：menuflow.rs＋scrollbar.rs＋e0338.md＋tr-glue.md＋EVIDENCE.md〔blob 基提交绑定〕）。
- 性质：验收窗（消费零新 REA job）。本机零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- **并行双开窗协调**：套件侧窗（--test 档 V1–V10，`loadchain_e0338.rs`＋e0338.md 验收
  注记一）=并行窗，已收口提交 `9325e06e`，其任务档
  `.zcode/plans/loadchain-accept-suite-20261210.md` 首节与本窗互认（彼=套件增补＋注记一；
  本窗=menuflow.rs lib 侧 UI 点击链＋EVIDENCE 行＋TRACKS ⑧尾）。本窗模型级「就绪门两侧」
  用例与其 V6–V8 全覆盖重叠，按去重撤销；lib 侧 UI 链验收面归本窗（其注记明载）。
- 基准哈希核验（本窗实测，与 EVIDENCE 一致）：
  - War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`

## 目标与正式入口

从产品已有本地地图启动入口推进到已证实的加载和开战交接，补足跨模块回归。
正式入口＝`menuflow/runtime.rs` Skirmish Play 块（`LOAD-ENTRY-REQUESTED
source=skirmish-play`，`FUN_6f2da110` 体消费面）：真输入链 click PlayGameButton→地图门→
`switch_with_audio(1)`（`enter_loading_screen(0)` 懒建装载运行期）→`loading_request_chain`
（register_load_request＋arm_game_start_observer）→`play_handoff`。第二生产调用点 LAN
StartGame 臂（(11,0)）记录不验收（非本地地图入口）。

## 证据 ID 与依赖（零新取证）

E-0338（e0338.md G1–G4；取证窗 ac5cb065）G1 通道（`FUN_6f30c180`/`6f3119c0`/`6f311ae0`/
`6f30ed20`/`6f30eda0`/`6f30f560`；CallbackObserver vftable 0x6f986ff4）、G2 键站 10 行
（0x6f284576..0x6f2f7a73）、G3 执行链全景；关联 E-0229 面2⑤⑥⑦⑧、E-0231 事实B、E-0271
EV2 事实⑫、E-0238⑦。摘要 `evidence/summaries/e0338-loadchain.txt`。产品依赖=已落库
`glue/session_channel.rs`＋`game_session/loadchain.rs`＋`glue/loadingpump.rs`＋
`menuflow/runtime.rs loading_request_chain`＋`game_session::{LoadSession,PlayRequest}`＋
`world_entry::WorldEntryChain`。

## 实现范围（最终＝一件用例；第二件按去重撤销）

- `crates/war3/src/menuflow.rs` tests 增 `e0338_entry_skirmish_play_loadchain_acceptance`
  （真输入链 boot→MM→SP→Skirmish→PlayGameButton，不直调 helper 绕入口）：①类型化装载
  请求＋GameStart 布防＋事件序（登记→布防→完成尾通知 0x610 显式输入）②单一键源
  0x4009007e≡通道键≡站点键（桶 62）＋通道派发恰落启动体 0x6f2848d0（Register7e→
  InBodySelfSend 宿主；就绪门键 0x40090081→0x6f2847f0）③就绪门装载侧（带门过／无
  BandGateSavedGameSkipped／就绪观察者注册态；请求 +0xc 门位与 stat+0xa0 带门域分立）
  ④正常交接 handoff→from_play_request→run→Started(origin=MenuPlay gate_bit=true)→
  WorldEntryChain::begin_world→WorldInitialized。静态调用形状与产品 headless 观察分开记账。
- 撤销件：`e0338_readiness_gate_two_sides_agree`（模型级两侧对合）——与并行窗 V6–V8
  （`formal_entry_readiness_gate_both_sides_cross_module`）全覆盖重叠，按去重纪律删除，
  两侧验收归属随套件侧落库。
- **窄修（红转绿）**：`crates/war3/src/glue/textarea/scrollbar.rs:262`——b1610eaa 既有
  lib-test 编译错挡（`mod tests` 内 `super::anchors` 的 super=scrollbar 自身，应为
  `crate::glue::textarea::anchors`）。该文件核无在途改动与认领（工作树净、无认领块），
  一行窄修，lib-test 档解锁。

## 验证结果（实际输出；全量未跑——多窗口令）

- `cargo check -p war3 --lib`：Finished 干净（10.59s，29 既有 warning；读数时点早于
  render 窗 splat_host.rs 在途落盘——班末该文件致 lib E0308＝他窗在途，非本刀面）。
- `cargo test -p war3 --test loadchain_e0338`：**10 passed; 0 failed**（含并行窗在途
  V1–V10＝混合状态如实记；9325e06e 后同绿）。
- `cargo test -p war3 --lib menuflow::tests::e0338_entry_skirmish_play_loadchain_acceptance`：
  **1 passed; 0 failed**（scrollbar 窄修后，红转绿复现完成）。
- 同域回归 `cargo test -p war3 --lib menuflow::`：**94 passed; 0 failed**（含 Play 接缝
  /装载链/Skirmish 列表族＝上窗注记所待补跑，本窗执行）。
- `cargo test -p war3 --test world_entry_e0231`：**0 passed; 10 failed＝环境红**（非代码
  缺陷）：`booty_path` 写 `%TEMP%` 根目录 code 5 PermissionDenied——本窗独立探针复现
  同根因（与并行窗环境读数一致）：rust 新编 exe 直建 TEMP 根/D 盘浅层文件被 360 安全
  卫士行为防护拒绝（python 白名单例外且真落盘核验；TEMP 子目录、项目目录可写；Defender
  Not running）。套件在库未动（dc90daa5 收口件），处置归环境窗/归属窗： booty_path 改
  TEMP 子目录承载（并行窗套件 handover 向量同款已绿可作先例）或机器侧加白。
- `evidence_index_format`：cargo 档当班被 render 窗在途 splat_host.rs E0308 挡路未跑成；
  **逐断言等价 python 复验 ALL PASS（336 行；脚本 `.local/e0338-acc/check_index_format.py`）**
  ＝cargo 正式复跑登记为待补（待 render 窗收口后由后续窗/收班门执行）。

## 登记面

- `docs/evidence/e0338.md` 验收注记二（lib 侧；与套件侧注记一互补）——本窗落。
- `docs/EVIDENCE.md` E-0338 行增补列 token「E-0338W 验收（套件 9325e06e＋lib 侧入口链＋
  scrollbar 窄修；详见档）」（index-row 基提交绑定 9325e06e，blob 构造）——本窗落。
- `docs/TRACKS.md` ⑧尾登记**沿留**：TRACKS.md 当班被重构窗持有（docs/tracks/ 拆分＋
  归档在途），本窗不触碰——接续点＝本档＋e0338.md 注记二＋EVIDENCE 行（均落）。

## 改动范围与提交

`crates/war3/src/menuflow.rs`＋`crates/war3/src/glue/textarea/scrollbar.rs`＋
`docs/evidence/e0338.md`＋`docs/EVIDENCE.md`（blob）；本任务档沿 .zcode/plans 本地档
惯例不提交。屏 3 分辨率测试归原窗口（已由 937108e2 转正），未触碰。

## 未决与沿留（e0338.md 未决项口径不变）

1. 通道接口 `[会话+4]/[+0x10]` vt 实现体＋TLS 身份；5. MM case0x16 fire 站；
8. 跨线程时序归运行期；`+0x610` 载荷生产值源=世界相位会话柄（接线沿留）；槽55 完成尾
触发分支沿留（E-0124/E-0165 消费面）。本刀＝headless 工程验证口径，**原版一致性验收
未做**（EVIDENCE 状态列不动：部分证据）。
