# ev-p2-deathsource / ev-p2-gamestate 双纯取证窗任务记录（2026-11-17）

## 目标

1. **ev-p2-deathsource（E-0247）**：生命差报→监听者→死亡处理→死亡事件族源侧静态链；差报监听者注册/
   对象身份/vt+0x20 真实目标、当前/旧生命与阈值读点、首次死亡/重复写零/治疗跨界分支、死亡状态写入/
   归因记录/事件发射顺序、多死亡事件族分立（不把 EVENT_UNIT_DEATH 与 widget 死亡订阅混同）。
2. **ev-p2-gamestate（E-0248）**：GameStateEvent 键张力（0x80101+limitop/0x80203 注册键 vs 共享 notify
   硬编码 0x80202）裁决；对象类型/槽界/this 调整；注册桶键/输入通知键/输出脚本事件键三区别；值容器写→
   listener 跨越通知实际调用；相等比较注册方向/当前值来源/重挂；GetEventGameState ctx 对应；两线闭合度
   分别判定。

## 证据 ID

- **E-0247**（docs/evidence/e0247.md；索引行已登；TRACKS TR-BATTLE 挂号）
- **E-0248**（docs/evidence/e0248.md；同上；E-0242 续刀收口面——未决②⑥ 收口）

## 资源/REA 依赖

- 目标：Game.dll sha256 e04d1716…d0c3a（本地实算+15 份 raw subject 断言同值）。
- 共享热桥 D:/tools/rea-snapshots（driver 24588，game127.snapshot，Ghidra 12.1.4）；15 job 全热探针，
  零冷启动/零 --stop/零切目标；jobs×15/raw×15 入库（evidence/jobs|raw/，前缀 ev-p2-deathsource ×11、
  ev-p2-gamestate ×4）。
- 零桥语料探针 evidence/parsers/ev-p2-deathsource_commonj.py（复用 E-0240 commonj 开档/解密链）→
  summaries/ev-p2-deathsource_commonj.txt（EVENT_UNIT_DEATH=ConvertUnitEvent(53)、EVENT_WIDGET_DEATH
  =ConvertWidgetEvent(89)、EVENT_PLAYER_UNIT_DEATH=ConvertPlayerUnitEvent(20)；unitevent 106 常量+四
  native 声明原文；双跑同 sha256）。
- 查库复用零重采：E-0240 全套（生命写链/差报原语/ReceiveDamage 全文 raw 复读）、E-0242 raw
  a-subscribe/d-compare（FUN_6f25c6f0/6f25c4c0/6f25c670/6f25c2d0/6f25ed00/6f25f8b0/6f25d0f0 全文 dump）、
  e0231-timerdomain（桶路由）、e0213（事件键族/0x80259 注销站）、E-0177（CGameUI teardown）。

## 实现范围

纯取证零行为代码。产物=详情档×2+主摘要×2+语料常量表+探针脚本+jobs/raw×15+索引两行+TRACKS 挂号。
crates/零触碰；damage.rs/variable_events.rs/stream_vm/tick_exec 等他窗/他刀文件零触碰。

## 关键定谳（详见档）

- **E-0247**：三键族分立（0x80259 widget 线「dedw」类 vtable 0x6F9737B8 slot3=FUN_6f25e6d0；0x80235 单位
  线「tveu」两层挂接；0x80214 玩家单位线）；注册链 asm 定谳=**勘误 E-0240⑦**（widget 桶挂 0xd01a0←sub、
  trigger 挂 sub 自桶 0x80259）；死亡处理器 FUN_6f656da0 全序（赏金支=整数 GameState 写=跨窗互证）；
  守卫=[unit+0x5c]bit0x100（ReceiveDamage 首门+守卫执行体双证=重复写零防线）；UnitEvent 门与 E-0211
  增补Y 互证。
- **E-0248**：三层键分立裁决（输入通知键=工厂键 0x80268/0x80102·0x80104 ≠ 二段脚本键〔Variable=硬编码
  0x80202/状态族=[this+0x34]/联盟=0x8020c〕≠槽2 注册桶键）；槽界定谳（CVariable/CStateEventReg=31 槽、
  CAllianceEventReg 真槽31=当前值格选址器 ⇒ tvsg 类≠CStateEventReg）；写侧链闭合（整数差报 FUN_6f10d5d0
  /通用 float setter FUN_6f03afb0 与生命同机制——E-0240 未决④ 定谳）。

## 未决项

- E-0247 ①-⑥（**核心①=生命≤0 跨越判定体**：[生命属性+0x64] 节点类与 vt+0x20 通知体——与 E-0248 ⑥
  同断点跨窗共享；消费窗死亡判定以「监听者域置 0x100 位」为界不猜阈值）。
- E-0248 ①-⑧（**核心①②=tvfg notify 承接体与 tvfg 类 vtable**——浮点线消费窗开写前先闭；⑧ GAME_STATE_*
  语料常量名=E-0242 未决⑦ 承接，探针改键面即可复用）。

## 验证结果

- `cargo test -p war3 --test evidence_index_format` → **5/5 ok**（本窗唯一应跑套件；不跑全仓 test/build）。
- 每份 REA raw 双层解析（content[].text JSON+normalized_result）零 isError（记档项：首投 0xd01a0 搜索
  pattern 笔误 a0d10d00 作废重投；0x6f6f1077=非指令边界巧合销案；FUN_6f66c930 callers=空如实记档）。
- 提交：a2d95b76（38 files，window_stage 临时 index）+ 3411543a（行尾恢复补丁）+ 本记录档；索引行/详情档/
  TRACKS 全链登记完成；工作树余量=他窗在途（glue/mod.rs 等）未触碰。

## 工具链教训（归多窗台账）

- **window_stage commit 的 PATH=BLOBFILE 在 core.autocrlf=true 下经 `git hash-object -w`（无
  --no-filters）会剥 CR**——本窗被他窗 E-0243 两行的 CR 卷入又恢复（3411543a）；修复建议=工具内
  hash-object 加 `--no-filters`（归工具维护窗）。
- EVIDENCE 表内插行：插入串**不得带前导 EOL**（尾部空行区会截断 GFM 表格，evidence_index_format 红）。
- 他窗两次抢提交（b3db0a4f/9d223758）期间共享文件 blob 须以「提交时点 HEAD」重建；window_stage CAS
  基点竞速实测安全（父提交自动追新）。

## 续班（2026-11-17 同日·沿留收口轮；提交 9dff6f31+行尾恢复 0dd51e84）

承接 ev-p2-crossnotify（d3f1feb6）登记沿留①④⑦⑧，四轮 job（L 站点普查/M 回扫窗/N COL+槽带/O 转换体+类名）：

- **沿留① 裁决（前提修正+负观察销案）**：vt+0x20=差报**接收**槽非转换槽——挂接原语 FUN_6f10a920/a8d0
  （[watcher+0x40/0x30]=TARGET；旗 0x2000/0x1000=attach 即直发）+直发体 FUN_6f10ade0/ace0（36B
  {tag"ler^"×2,+0xc=1/0}→TARGET->vt+0x20）钉定；FUN_6f6bb960 三 .rdata 位 COL 回扫=三 vtable
  0x6f996c58/0x6f99e904/0x6fa50b40（slot3 全=FUN_6f6bb960），RTTI 定名 **CEffectImage/Pos/Fogged**
  （E-0247 未决⑤ 类名收口）；其 vt+0x20=FUN_6f0385c0（return 0）/FUN_6f3e80b0（转发形）——不转换。
  新沿留①′=容器写→令牌 slot3 调用站点（槽带锚 FUN_6f045010/6f044510/6f0443f0）。
- **E-0248 未决④⑦⑧ 闭合**：④FUN_6f256c10=引用计数换装 setter；⑦FUN_6f26b670=ctx 槽访问器
  （{索引@+0x98+slot·0x10,表基@+0x9c}，值=[表-4+索引·4]）；⑧GAME_STATE 三常量语料对合
  （DIVINE_INTERVENTION=0/DISCONNECTED=1/TIME_OF_DAY=2，ev-p2-gamestate_commonj.txt）。
- 验证：evidence_index_format 5/5；4 raw subject 同值零 isError；行尾 CR 剥除工具缺陷第二次复发
  （0dd51e84 同配方恢复）——修复建议（hash-object 加 --no-filters）仍归工具维护窗。
