# LOADCHAIN-EV5：装载会话执行链余项续取证窗（菜单台账 R204，2026-12-12）

## 目标

任务书 LOADCHAIN-EV3（装载会话执行链余项取证窗，tr-glue 待取证⑧余项，E-0338 域增补）四件：
①MM case0x16 fire 站定位与体级定谳；②FUN_6f281770·FUN_6f2d8500 体级；③通道接口
[会话+4]/[+0x10] vt 实现环余面；④开战提交另两 caller（FUN_6f1c2a90/6f2c6d60）体级。

**改号说明**：任务书窗号 LOADCHAIN-EV3 与 R173 已落库窗同名（tr-glue ⑧「LOADCHAIN-EV3 已落
2026-12-10 R173」在案）——按并行窗同号配方改号 **LOADCHAIN-EV5**（R168=EV2、R173=EV3、
R188=LMLOAD-EV〔探针前缀 e0338ev4 已占用〕，顺延 EV5）；探针/摘要前缀 e0338ev5·loadchain-ev5
同步；台账顺延实取 R204（开工台账末节实读 R203＝快照一致零转窗）。

## 基线核验

- 动前 sha256sum 实跑一致：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`／
  Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- 哨兵 clean（index == HEAD tree）；开工 HEAD `6b375c82`（R203 MENU-EV22 落库后）。
- 班中并行窗在途件（零触碰零卷入）：docs/EVIDENCE.md、docs/TRACKS.md M（索引窗域）；
  render/frameui/walk.rs、render/mod.rs、tick_exec/state.rs M；crates/war3/src/menuflow/lan/countdown.rs、
  evidence/jobs/e0340x/y/z-ev3 未跟踪（COUNTDOWN-W／E-0340EV3 域）。

## 开工对账（四件定级）

1. **任务① MM case0x16 fire 站＝已清账**：EV2 增补②（静态面闭＝7d 键 B 表送达码 0x16，
   case0x15 臂 0x6f2d26f7 武装→case0x16 臂 0x6f2d270d 注销＋DAT_6fb69028=2＋延迟切屏）＋
   EV3 增补①（7d 准确发出站＝泵 FUN_6f3098d0 case0x1a→FUN_6f2f6e70→FUN_6f30ada0）＋
   EV3 增补②（target 侧＝[MM+0x370] 嵌入记录，vt[3]=CMainMenu slot3=0x6f2d2410）三窗面
   合围闭合。零重证，登记引证＋e0271.md 交界注记（销案互链落档）。
2. **任务② FUN_6f281770＝真余项**（E-0109 e109c 伪码 77 行在档但无汇编字节面/caller 普查）；
   **FUN_6f2d8500＝已闭**（MENU-EV21 事实㉗＝CSkirmish 槽11 Play 钮 handler，零重证引证，
   本窗探针 S5 复读同值 join）。
3. **任务③ 环内余体＝已清账**：EV2 S2.1–S2.12 十二体全谱在档；唯一名义余员 FUN_6f056e00
   ＝E-0141 指令级转录在档（前段/续段 0x6f056e20/收尾 FUN_6f0562c0）。零重证引证＋
   S5 头 16 字节复读 join。
4. **任务④ 两 caller＝在档即引＋字节落位补证**：FUN_6f1c2a90＝E-0177 体全录在档；
   FUN_6f2c6d60＝E-0126 case-d 流在档。本窗补 FUN_6f1c2330 调用站/门域字节钉＋
   FUN_6f2c6d60 勘补早退支。

## REA job 清单

**零新 REA job**（共享 spool 未动）——本窗空洞为字节级，零桥 capstone 覆盖（EV2 R168/EV3
R173 先例）；在库 raw 复用＝`evidence/raw/out-20261111065749-e109c-netcore-s6wt.json`
（sha256 `6394b3ec0d9ef1bd1e4dee4795bf8bb661867daec9dca50133f04035fc65dae6`，伪码域写断言
11 标记全 OK）。

## 证据 ID 与登记

- 详情档：docs/evidence/e0338.md 增补 EV5 节（四件＋未决项更新；纯 LF 追加 783→900 行）。
- 交界注记：docs/evidence/e0271.md（未决②销案互链；纯 CRLF 追加 193→204 行）。
- 引证档（零重证）：E-0338 EV2/EV3/LMLOAD-EV 增补、E-0109（e109c 伪码）、E-0141
  （FUN_6f056e00）、E-0177（FUN_6f1c2a90 体全录）、E-0126（SS case0xd）、MENU-EV21
  （e0287.md 事实㉗）、E-0231（事实B）、E-0063/E-0147/E-0193（FUN_6f1c2a90 再入面）、
  E-0206（签名伪影先例）。
- 台账：.zcode/plans/menu-parity-ledger.md R204 节（纯 LF 追加 3514→3523 行）。
- 轨道：docs/tracks/tr-glue.md ⑧ 余项清账注＋前沿行前置 R204（两行锚替换，行数 11 不变
  纯 LF 保持）。
- EVIDENCE.md/TRACKS.md 索引 token 归收班窗（本窗零触碰）。

## 取证范围（新证面）

1. **FUN_6f281770 体级**（0x6f281770..0x6f281902，105 条，ret 4＝thiscall+单栈参）：
   七级门链站序（FUN_6f287020→6f30f560〔+0x610 读，值经 EDX 进 6f30da70＝EV2③ 数据流
   补钉〕→6f283400〔局部记录填充〕→**6f282fc0 跑在局部记录上**→6f282140→6f30e890→
   6f282b20）；门拓扑（门1-5 败→错误支，门6-7 败→静默出）；错误支勘正
   FUN_6f30e9c0(ecx=7, edx=0, [this+0x2c])（伪码 in_ECX[0xb] 勘误候选）；旗标字 rec+0x34
   双位提取 neg/sbb→FUN_6f282b40(bool{bit4|18|22},0,bit18)；fire 事件栈
   {vt=0x6f9754bc CEventChangeGameSetup,0,0,0}→[vt+0x10] 槽4（VA 首钉）；caller 恰 1 站
   0x6f284193∈FUN_6f284140（this=GS ECX 继承＋[GS+0xa4]=[evt+0x14] kind 门＋栈参
   param_1+0x120）。
2. **FUN_6f1c2a90 字节面**：双 caller 落位（E8 0x6f2ee615∈FUN_6f2ee590／E9 尾跳
   0x6f1c2a7f∈FUN_6f1c2a10）；+0x2fc thunk 门三站；+0x324 门 0x6f1c2b0a→FUN_6f1c2330
   站 0x6f1c2b15。
3. **FUN_6f2c6d60 体级**（0x6f2c6d60..0x6f2c6dcd）：census E8 恰两站（0x6f2d2a28∈
   FUN_6f2d2950 DISPATCH_SCORE_SCREEN／0x6f2d79a0∈槽21 FUN_6f2d7970）；头序/门/两支
   全字节钉；**勘补＝FUN_6f1c2330 返 0 裸 ret 早退支（E-0126 未录）**。
4. **FUN_6f1c2330 caller census**：E8 恰 3 {0x6f1c2b15, 0x6f284863∈FUN_6f2847f0 就绪门,
   0x6f2c6d9d}＝G2 三 caller 全字节落位。

## 未决项

- E-0338 未决4/6＝**闭**（本窗）；未决5＝闭（EV2②+EV3①）；未决1 环内逐体面＝闭
  （EV2 S2＋E-0141）。
- 沿留原样：未决7（速度分类业务语义名＝数据面）、未决8（跨线程＝运行期）、LMLOAD-EV
  ①–⑦、EV3 新增沿留低优（FUN_6f852150/FUN_6f09f000/7d 族其余送达码臂）、TLS 动态身份
  （运行期面）。
- 新登记小项：FUN_6f30da70/6f283400/6f282140/6f282b20/6f282b40 门链被调族体级沿留；
  0x6f9754bc vftable 邻域与槽4 消费端；E-0109 伪码两处签名伪影勘误候选归其归属窗。

## 验证结果（实际输出）

- 零桥探针 `evidence/parsers/probe_e0338ev5_loadchain_ev5.py`
  （sha256 `840c131e4cbfff7d59b685b00de360fe547d1cef3fd7d034155b83a8c7fba21e`）：
  **41/41 PASS**；`--write` → `evidence/summaries/e0338ev5-loadchain-ev5.txt`
  （sha256 `44f9845c91002488b394e03f825c619488055938481873c70434bcbf51a94ca3`，56 行）；
  `--check` ×2 与 sha256sum 三方一致＝双跑逐字节同哈希。
- 首跑 38/41：三笔全自身脚本笔误（jcc 0F 84 rel32 误读 rel8／窗口切片越位／head16
  期望串多一 00）修正后全绿。
- 登记守恒：git diff --numstat＝e0338 117/0、e0271 11/0、台账 9/0（纯追加）＋tr-glue
  2/2（整行替换）＝零异常删除；行尾守恒＝e0338/台账/tr-glue 纯 LF、e0271 纯 CRLF
  （patch 脚本断言逐档 PASS）。
- **全量未跑（多窗口令 2026-12-05）**；纯取证窗零 crates/ 触碰，cargo check 不适用。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
