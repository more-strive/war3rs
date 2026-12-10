# 任务档：WSIM-EV2 世界模拟本体·订阅面续攻取证窗（对局台账 R220）

- 日期：2026-12-10 深夜。开工基线 HEAD `41e1bec4`（台账末节 R219＝本窗前刀 WSIM-EV 已收
  `93973763`/`13778555`）；全库零 R220 认领、零 WSIM-EV2 占用。基准哈希开工复核：
  - War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- 性质：**纯取证窗续攻**（同窗第二班，R219 沿留三件；零 crates/ 行为码、零 War3.exe、
  零运行期探针、零视觉判读、零 REA job——零桥 capstone 静态通道）。

## 目标（R219 沿留移交三件＋一件顺手）

1. **族1 载体写方**：0x6fbb82fc（AgileMgr+0x40）的寄存器形写站——线性数据流污点扫描
   （`mov reg,[0x6fbb82bc]` 污点→`mov [reg'+0x40],X` 存站），含 +0x38/+0x3c/+0x44 邻域；
   FUN_6f02cf00 零 +0x40 直写为负锚（R219 在档）。
2. **CAgentTimer 族槽2 订阅体逐类**：TD 名含 `CAgentTimer` 的 vtable 全表→各类槽2（+8）
   体 dump（≤40 条）→节点分配站＋callback 载体＋落族路由（`[mgr+off]`/`[0x6fbc5fb0]+off`
   引用面）——ability/buff 节点落族归属定谳（R219 WS1 沿留②）。
3. **CBhPoBehavior slot18 体＋创建链**：FUN_6f102770 全文＋call 面；comp ctor 0x6f0fbc20
   直接站（E-0250 锚：vft 0x6f960a98/构造 0x6f0fbc20）→创建链上游定谳。
4. **顺手**：FUN_6f0fa680 全文（R219 零直接 call 站注记收口——0x6f0fa7b0 入口形）；
   `?$CSiDispatch@VCAgentTimer@@K@@` vtable 0x6f952360 槽表（沿留④，cheap）。

## 产出（计划）

- `evidence/parsers/probe_e0231_wsimsub2_ev_static.py`＋`evidence/summaries/e0231-wsimsub2-ev-static.txt`
  （自检 a.. 全 PASS 才 --write；双跑同哈希）
- `docs/evidence/e0231.md` 增补（WSIM-EV2）节＋本档；EVIDENCE.md 行 token（增补列超限续迁）
  ＋tr-battle.md 前沿 R220＋台账 R220 节。

## 验证结果（实际输出；全量未跑——多窗口令）

- 探针自检 **a..h 全 PASS（0 fail）**；摘要 35,823 B **双跑同哈希** 39d22976…47299；探针 sha256 2d439235…07fe75。
- 索引增补列整格校验＝check_index_format **ALL PASS: 336 rows**（TIMER-EV3/EV4 两 token 续迁后过）。
- 零 crates/ 触碰＝零 cargo 动作；零 War3.exe；零运行期探针；零 REA job。
- 记账如实：认领提交 b7fc6e8e 误复用 R219 认领信息文件（信息错位，文件域正确）——已在台账 R220 账目节更正。
- 窗内调试三插曲（如实）：污点扫描宿主定界两轮迭代（entry_of 不适用字节位点→锚点包容→错位解码伪命中→覆盖候选×sweep 验证终版）；门体字节紧随 AsyncIdle 泵无 CC 填充＝回扫宿主属泵体（检查改语义化＋门体显式转录重钉）。


## 未决与沿留

1. ability/buff/商店容器类身份与槽2 订阅体（落族2/3 与否——owner 类 ctor vtable 装填面）。
2. [mgr+0x44] Agile/Timer Dispatch (l) 的走查宿主（泵归属）。
3. CBhPoBehavior comp 惰建包装器面。
4. FUN_6f03e790 198 条业务判读（弹道域通用订阅面假设待裁）。
5. CSiDispatch<CAgentTimer,K>（0x6f952360）slot2 越表读数 0x69542f65 真实槽边界。
R219 班十九/班二十族名勘误候选维持（主字节为准，R219 WS3）。

