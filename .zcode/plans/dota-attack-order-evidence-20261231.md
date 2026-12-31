# 攻击订单与自动索敌取证（2026-12-31）

## 目标和范围

把真实 DotA v6.83d 首波的 `IssuePointOrder(unit, "attack", x, y)` 接到 E-0261 已有点移动链，区分有效 widget 的追击与攻击启动，并给自动索敌提供计时、距离和候选比较依据。DotA 样本 SHA-256 为 `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c`。本窗负责静态取证和契约登记，行为实现与实图回归归写码窗。

## 证据和依赖

- E-0257 增补八登记 `0xd000f` 经 `0x6f47d250` 分流。无扩展的空 widget 走 `0xd016b`，有效 widget 通过目标门后走 `0xd016f` 和 `0xd0168`。索敌计时 `0xd01c1` 走 `0x6f4768c0 → 0x6f4765f0`。
- 复用 E-0310 的 native 构造、订单注册和提交契约，E-0250/E-0261 的坐标和移动契约，E-0340 的目标查询和启动链，E-0278 的候选比较体，E-0254 的软浮点算子与 E-0318 的 `GetUnitAcquireRange`。
- 固定 `testdata/WarcraftIIIFrozenThrone/War3.exe` SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` 及同目录 `Game.dll` SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。以 `probe_e0257_attack_order_dispatch.py` 静态直读 PE 段和跳表，Capstone 5.0.7 反汇编。共享 REA 会话当时有三项排队，未投新任务。无原版进程启动、attach、仿真或视觉判读。

## 消费验收和未决项

- `dota_local_ready_natural_first_wave` 在对局时间 106005/107010 ms 有 24 个首波单位收到空 widget 点攻。消费回归需保留 `0xd000f` 订单与原始 XY，首波单位经已存在的移动链开始向目的地位移。
- 有效目标回归需观察目标保留、追击、进范围后的攻击启动。静态证据已测定追击范围 `max(武器范围,32.0)` 及 `FLT_MAX` 条件覆写。索敌重排间隔为空目标句柄 0.5 秒、非空 1.0 秒。初次间隔还有随机乘数。候选分数同分时以距离比较，距离有序相等时保留先枚举者。
- 完整候选评分、空间枚举顺序、原版初始计时随机值、点攻到达、目标消失再续走、编队、扩展记录、目标失败通知和后备臂的运行状态仍待核对。

## 验证结果

- `python evidence/parsers/probe_e0257_attack_order_dispatch.py --write` 与 `--check` 均输出 `PASS=85 FAIL=0`。摘要 SHA-256 为 `7047234f22955b12fd2a8ac9d37b0e7972caa370910e7a6f027fb2f805e72bfa`。
- `cargo test -p war3 --test evidence_index_format` 构建 `document-features` 遇到 MSVC `LNK1104`。用 `rustc --edition 2021 --test` 独立构建同一套索引测试并运行，实际 `6 passed; 0 failed`。
- 全量未跑（多窗口令）。

## 续刀：索敌圆查与任务栈

- E-0257 增补九登记 provider 圆门和枚举顺序、无符号评分比较，以及临时目标结束后的重派。静态探针 `probe_e0257_attack_acquisition.py` 复用增补八的 PE `Image` 与二进制身份。行为契约复用 E-0250 的碰撞半径换算、E-0254 的软浮点算子、E-0318 的联盟掩码、E-0258-f 的任务构造，以及 E-0278/E-0340 R553 的任务处理转录。
- 圆查验收覆盖含源/候选半径的等边界。评分验收覆盖无符号高低字优先、同分选近、等距保留首项。临时攻击结束验收覆盖只在实际弹出 `0xd016f` 后续派、无快照重派前驱栈顶、有快照先派旧目标 XY。
- 未决：原版死亡通知到攻击收尾的实参分支，首波模式与旗值，最终续走原 XY 的整链，provider 桶重挂顺序，评分尾部字段和初始随机时序。行为消费及实图验证交由写码窗。
- 静态探针 `--write` 和 `--check` 均输出 `PASS=41 FAIL=0`，摘要 SHA-256 `3e72d55e4a7d5bdce7e61697510cdbdd8cd164026edeca84bac4e0965343bc92`。`cargo test -p war3 --test evidence_index_format` 本机仍因 `document-features` 链接 `LNK1104` 退出 1。对应测试独立编译执行 `6 passed; 0 failed`。全量未跑（多窗口令）。

## 续刀：目标死亡与重派

- E-0257 增补十登记普通死亡主路发出的 `0xd01a4` 通知。复用 E-0247 `0x6f65c480`、E-0336 `0x6f671fc0`、E-0269 的 `SetUnitOwner` 键，以及增补九和 E-0278 的 `0x6f47fb50/0x6f479a60` 任务契约。证据来自同一哈希固定 `Game.dll` 的表项和字节直读。源 widget 和可借出的单位目标分别挂接 `0xd01a4` 与 `0xd01a2`。
- 消费时用普通死亡核对 `[unit+0x5c]&0x100` 先置位、`0xd01a4` 后送、`0x6f4791b0` 拒绝死目标并置攻击能力 `0x40000` 再收尾的次序。旧目标可解且 attacker 快照抑制位清时，实际弹出追击后先下发旧目标 XY 的 `0xd016c`。抑制位已置或旧目标无法解出时，直接重派剩余栈顶。
- 未决项为首波运行旗值与存活任务栈、快照点后续走原始路线的实图记录。行为代码及实图回归交由写码窗，本续刀补证据和输入契约。
- 静态探针 `--write` 和 `--check` 均输出 `PASS=65 FAIL=0`，摘要 SHA-256 `3ad8c7aaeec41905734aae1d97554b921591d945436884b9323e96c4836c02c6`。更新索引后再次执行已独立编译的 `evidence_index_format`，实际 `6 passed; 0 failed`。全量未跑（多窗口令）。

## 续刀：点攻前驱及攻击计时续派

- E-0257 增补十一记录无扩展点攻选择模式 7 或 1 的旗门、同模式自动追击的前驱链、`0xd0163/0xd01af` 暂停配对及 `0xd016a/0xd01b2` 攻击间隔续派。复用同一 PE 解析和表项读取，沿用 E-0278 R553 栈原语、E-0261 移动订阅与 E-0134 AUDIO-EV22 零槽初始化证据。
- 验收覆盖正计时暂停、零值继续、模式恢复、快照点已在距离门内与进入真实移动两条路径。原始点攻 XY 与快照 XY 分别检查。实图首波运行旗值、栈顶状态、移动轨迹及初始随机时序仍待核对。
- 静态探针 `--write` 和 `--check` 均输出 `PASS=85 FAIL=0`，摘要 SHA-256 `e0b6dab01d9e6159334f53a61e43cba3672d01690679cc498719c74d3e745cf4`。更新索引后运行独立编译的 `evidence_index_format`，实际 `6 passed; 0 failed`。全量未跑（多窗口令）。
