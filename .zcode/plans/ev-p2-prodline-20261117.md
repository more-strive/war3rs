# 任务记录：ev-p2-prodline（R2 取证班线B·训练/建造/生产队列取证，E-0256）

日期：2026-11-17
窗口：`ev-p2-prodline`（纯取证零码）
交付：`docs/evidence/e0256.md`（新 E-ID，部分证据）

## 1 任务原文要覆盖与落点

| 目标 | 落点 | 状态 |
|---|---|---|
| ① 训练队列（QueueUnit native→队列结构/容量上限/队首推进站/取消退费） | native 入口校正 `IssueImmediateOrderById 0x6f1e90a0`；队列构造常量 `+0xa0=7`/`+0xa4` 槽 0/`+0x118=7`；训练门序七站；返码分层 | 结构/容量/门序**已证**；推进站与取消退费**未证**（沿留①⑪） |
| ② 建造链（build 订单→放置→进度→完成→农民释放） | `IssueBuildOrderById 0x6f1e8fd0`；硬门 `FUN_6f651920`（0/0x45 放行）；进度容器 = `CAbilityBaseBuild +0x6c..+0x90` 内嵌 Float/FloatMini + 双 -1 哨兵 | 订单与容器**已证**；进度推进/完成落位/农民释放**未证**（沿留②③） |
| ③ 资源扣减时点（训练/建造/研究各自扣费站） | 验价站 `vt+0x300`（三族成本 accessor 对，返 0/8/9，**只判不扣**）；扣账原语 `FUN_6f23db10/50`；**资源格定谳** `state+0x80+i*0x10`→句柄表→值对象 `+0x78`（×10 存、10⁷ 钳） | 验价/原语/格**已证**；三路径真扣账调用点**未证**（沿留②） |
| ④ 人口（food used/cap） | 玩家级 `state+0x90` 格；单位类型节点 `+0x5c` used / `+0x60` made；增减站 `FUN_6f23dac0`（峰值 `+0x24c`）；`SetUnitUseFood` 的 `0x200` 位幂等门 | used **全链已证**；cap **未证**（沿留④） |
| ⑤ 科技树前置校验（objdb techtree，E-0229 对照） | 容器 `FUN_6f211930` GetOrAdd（三族类旗标 2/4/8）；前置两表递归 `FUN_6f215f40`（flags 0x20/8/2）；单位级前置 `vt+0x310→vt+0x30c`；可生产清单 `FUN_6f325fc0/6f3267d0` | 引擎侧**已证**；objdb 数据侧未打通（沿留⑤） |

## 2 产物

- job：`evidence/jobs/job-e0256-a..u`（20 份）
- raw：`evidence/raw/out-2026111706*-e0256-*.json`（20 份，sha256 逐份入摘要【〇】）
- 探针：`evidence/parsers/probe_e0256_rtti.py`（零桥 RTTI，槽窗口 0..0x35c）
- dump：`evidence/parsers/dump_e0256.py` + `evidence/parsers/_dump/e0256-{a..k,s}/`（151 体 + 12 INDEX）
- 摘要：`evidence/parsers/summarize_e0256.py` → `evidence/summaries/e0256-prodline.txt`（254 行，20 raw 账本 + 虚表锚 + 调用关系 + 43 伪码 + 5 汇编）；`evidence/summaries/e0256-rtti.txt`（3873 行，22 类）
- 详情档：`docs/evidence/e0256.md`
- 索引：`docs/EVIDENCE.md`（253 条，ID 升序插行）；轨道：`docs/TRACKS.md`（TR-BATTLE 范围 + 已闭合挂号）

## 3 验证

- `cargo test --test evidence_index_format`：**5/5 通过**（列数/连续/计数/升序/字数上限/链接在档）。
- 双跑同哈希：`e0256-rtti.txt` = `1419483a…65a2fa`（3873 行）；`e0256-prodline.txt` = `8c37e147…6591e`（254 行）。
- 目标身份：20 份 raw 的 `subject.digest.sha256` 全为 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- 零源码改动（`git status` 中 `crates/` 改动均属他窗）。

## 4 关键结论摘要

1. **三队列类表长不同**：Queue 0x6f9a95e4 止 +0x34c、BuildQueue 0x6f9a9d68 止 +0x338、Research 0x6f9aa0f0 止 +0x338；基类 CAbility 止 +0x2f0，其后为抽象 0 槽。
2. **容量常量只在训练队列**：`+0xa0=7` + 7 槽（`+0xa4..+0xbc`）+ 第二队列 `+0x118=7`（`+0x11c..+0x134`）；建造/研究构造只清 `+0x94/+0x98`。
3. **资源格定谳（勘正 E-0253）**：状态对象上是格数组 `state+0x80+i*0x10`（格内 `{+0x8 句柄,+0xc 标签}`），值是「句柄表 `DAT_6fbe40a8` 解析出的值对象 `+0x78`」；金 i=9→0x110、木 i=10→0x120、食物占用 i=1→0x90。
4. **扣账形 = 先验后扣**：`vt+0x300` 只判（0/8/9），真扣在 `FUN_6f23db10/50` 负值调用（商店体 `0x6f407cd0` 直证）；`FUN_6f23db90` 首行 `amount==0` 短路。
5. **人口传导有幂等门**：`SetUnitUseFood` 仅在单位 `+0x64` 的 bit `0x200` 翻转时调 `FUN_6f23dac0`；峰值记 `+0x24c` 只升不降。
6. **归属取器定名**：`FUN_6f668890` = `FUN_6f1c3330(vt+0xec())` → `*(this+0x58+slot*4)`，即「能力记录 +0x58 = 玩家槽→玩家状态」表。
7. **进度写站不在引擎内**：`FUN_6f471810`（建造）/`FUN_6f471b90`（升级）的 caller 只有对应 native，引擎不由此推进进度。

## 5 未决（与详情档 §11 同号）

①队列槽写入/推进站 ②三路径真扣账调用点 ③建造完成落位与农民释放 ④food cap 站 ⑤objdb techtree 数据侧 ⑥12 类事件发射站 ⑦第二队列 +0x118 用途 ⑧`FUN_6f3e00c0`（+0x34c）触发条件 ⑨`FUN_6f3ff890/8d0` 未采体 ⑩`FUN_6f673990/6f662bf0` 语义 ⑪同盟分享数组写方 ⑫`+0x24c` 峰值消费方

## 6 后续建议

- 沿留①②可一刀并做：以「推入三原语 `FUN_6f680620` 的下游」为轴，从 `0x6f1e90d0` 分段取体，向上补扣账、向下补槽写入与推进。
- 沿留③宜与 E-0255（HUD 进度条）/E-0247（死亡门）交叉：完成落位大概率与 `+0x2b0` 单位槽登记同站。
- 沿留④（food cap）可沿 `FUN_6f029ec0`（`0x6f3e00c0` 的人口门里出现的 cap 读点）单点突破。
