# 任务记录：BATTLE-UIREAL2-EV（battle 台账 R435·纯取证零码·接棒判死窗）

窗口＝ZCode 派工体系窗（非 Codex）·模型 GLM-5.3-Flash·battle 线取证窗·2026-12-17（本地凌晨班）。

## 目标

接棒判死窗 BATTLE-UIREAL-EV（sess_f53efeb0·零落库），消费 battle 台账 R433 沿留⑤「UI 域 realize 余臂三体
FUN_6f376020/6f375100/6f377960 体级」（R429④ 原件）为主，余量取③「四直调容器语境面＋R432 新站宿主语境面」；
死窗留盘件按死窗留盘件配方消化（复核合格接手完善、不合格还原重做）。纯取证零码，增量一律写 `docs/evidence/e0213.md`。

## 证据 ID

- E-0213（docs/evidence/e0213.md）＝本刀增补节「BATTLE-UIREAL2-EV R435」所在档；消费其 R429–R433 各节。
- 查库 join（命中即引零重证）：E-0210（e0210:59 直构造带）／E-0213:320（R395⑦ 分派体调用形实参名）／E-0250（e0250:1488 smart 单独注册）／
  E-0262（事实① 0x40060064 站）／E-0279（e0279:1075 门 join）／E-0310 Q4（静态订单表＝`crates/war3/src/world_runtime/spell/order_table.rs`）／
  E-0313（e0313:922/929 CSelectMode/CTargetMode/CBuildMode slot3）／E-0318（e0318:60 GetUnitRace 尾跳）／
  E-0325（e0325:739 模态窗查询）／E-0333（e0333:104 PanCameraTo 宿主·:299 肖像总调度·:740/:771 计数包裹）／
  E-0335（e0335:23/45 CSelectMode slot3）／E-0177（e0177:31 模态菜单切换体）／E-0340（e0340:587 路由器臂级读法）。

## 资源 / REA 依赖

- 目标二进制：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、
  War3.exe sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（`testdata/WarcraftIIIFrozenThrone/`·开工 sha256sum 核符）。
- REA 桥：自核＝驱动未运行·Ghidra 桥冷·队列 33 → 按任务书走零桥 capstone 通道；全程零 REA job。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 开工对账

- fetch 后 HEAD＝origin/main＝3e286575（调度基点 e0977e75 之后一笔 DOTA-SPECEFF2-W 先落库）。
- 台账真身（HEAD blob）末节现读 R434（DOTA-SPECEFF2-W）→ 任务书「R434 起现读顺延、其节先落它保号」预判成真 → **让号取 R435**。
- 前身窗 sess_f53efeb0：ListSessions+ReadSession 现读 status=unknown、updatedAt 2026-12-16T17:53:50Z（本地 12-17 01:53）、git log 零落库 → 判死接手。
  留盘未跟踪两件 `evidence/parsers/probe_battle_uireal_ev.py`（898 行）＋`evidence/summaries/battle-uireal-ev-r434.txt`（r434 属在途预占号）＋
  `.local/battle-uireal-ev/` 工作件；任务记录未建、证据节/台账节/前沿行零落笔。
- 盘面 `M docs/evidence/e0213.md`＝陈旧基纯删除形态（缺 R433 节 53 行·BLOBFILE 未回写已知形）·零本窗增量 → 零触碰，增量自 HEAD blob 构造。

## 死窗留盘件复核定谳

- 机械面：tile 逐站全覆盖平铺＋整体 sha256＋capstone 条数/体界自洽；本窗复跑 575 PASS / 0 FAIL；摘要哈希 `407532e9…6a7471` 与其留盘 w1/w2/c1 一致。
- 读法面：本窗自写脚本独立反汇编三臂＋分派体（113/93/81/127 条·末址全合）逐指令核对 docstring 读法成立。
- caller 谱：两实现互异的全镜像引用扫描（E8/E9 rel32 反查＋imm32 全文件）独立复扫同值。
- 语义标注逐项查库审计 → 自拟名四处勘正：「锁/解锁」→计数包裹（e0333i）／「CBuildMode 注册体」→slot3 事件处理体（e0313:929）／
  「迭代取物·能力链借出体」→引用对链逐员匹配体（链员类型未证）／「ctx 装配」→光标信息读法体（e0213:288/320）；docstring「旗 2 位」→三位旗字。
- 处置＝合格接手完善：机械面钉值零改动 → 改名 `evidence/parsers/probe_battle_uireal2_ev.py`＋`evidence/summaries/battle-uireal2-ev-r435.txt`；
  原名两件吸收后移出仓树留 `.local/battle-uireal2-ev/dead-original/`。

## 实现范围（取证定谳）

1. 三臂体级全转录（FUN_6f376020／FUN_6f375100／FUN_6f377960）。
2. 分派体 FUN_6f3752c0 码域逐站平铺＋两级跳表＋实参编组与实参名 join（arg2＝订单 id·arg3＝旗字）。
3. caller 谱：三臂核专属；发送体 FUN_6f3ae810 恰 3 站；零档 callee；直读形 FUN_6f276040 恰 4 站（接棒补钉）。
4. 四直调容器语境面：CSelectMode slot3 路由器 FUN_6f3756a0 全形（接棒补转录·FUN_6f375810＝0x1a0065 臂）／CTargetMode slot3 跳表 FUN_6f3a09b0 码域平铺／
   FUN_6f3770b0 两入口／FUN_6f376ef0 六 caller／查询类直调六站窗（订单实参恒 smart）／RTTI 身份／宿主体界 11 体。
5. 常量槽 join（unroot／smart）＋ORDER_TABLE 机械解析对拍；错误路径三臂同构字节级坐实；零档 callee 观察钉；静态零引用体 FUN_6f376e40。
6. 勘正候选两件（登记不翻原文）：e0335:45（0x40060064 臂路由）／e0340:160（6f668e40 题名）。

## 验证结果

- 探针 `python -I evidence/parsers/probe_battle_uireal2_ev.py` → `总计：732 PASS / 0 FAIL`（继承段 575＋接棒补钉 157；exit 0）。
- `--write` 双跑＋`--check` 复跑：三次同哈希 sha256 `191c028ccbdc5e95136a9db1cf6c5e6c4f81723a4a46eb2cb90ccb46efbf9298`
  （`--check 摘要同哈希 = True`）；探针与摘要两件 CR 计数 0（纯 LF）。
- 自检红实录：首跑 728/4、次跑 730/2 → 732/0；6 笔全在接棒补钉段且全为自身手抄错（`neg eax` 编码 f7df→f7d8／发送体尾段指令序／
  'lga+' 门起始址／neg·push 0·sbb 真实序＋错误码极性注记反写）逐笔真字节修正；继承段钉值零改动。
- 纯取证零码：无 cargo 面（cargo 门不适用）；**全量未跑（多窗口令）**。

## 未决项 / 沿留移交（R436 起）

①七闭包体级（FUN_6f680540/6f680830·按需）②FUN_6f276040 体级③四直调容器与两站宿主体级（FUN_6f375810/6f3770b0/6f3a1620/6f3a5e40＋FUN_6f376ef0/6f3a4af0·
本刀仅语境面）④新薄壳 FUN_6f37ced0 体级⑤三 setter 与 FUN_6f377a50 下游⑥FUN_6f635190 参数面⑦键 0x2c/0x2d 业务名（E-0009 表域窗）
⑧R422/R426–R428 沿留接转⑨本刀新面＝路由器其余臂体级＋FUN_6f6687d0 链员类型与 vt+0x21c/vt+0x1c 语义＋`out->vt[0x244]` 与 [btn+0x5b8]
selector 域（运行期他机）＋[CGameUI+0x220] 帧域 +0x174/+0x178 字段语义＋FUN_6f376e40 静态孤儿运行期核（他机）＋两勘正候选裁定。

## 账目

`docs/evidence/e0213.md`（增补节）／`.zcode/plans/battle-parity-ledger.md`（R435 节）／`docs/tracks/tr-battle.md`（前沿行置顶）／
`evidence/parsers/probe_battle_uireal2_ev.py`／`evidence/summaries/battle-uireal2-ev-r435.txt`／本记录。
EVIDENCE.md／TRACKS.md 索引 token 零触碰（归收班窗）；crates/ 零触碰；他窗在途件零触碰零代修零卷入。
工作件留 `.local/battle-uireal2-ev/`（独立反汇编 dis.py·两通道引用扫描 refscan.py·查库 grep_lib.py/ctx.py·生成器 gen_probe.py＋inc_*·死窗原件两件）不入仓。
