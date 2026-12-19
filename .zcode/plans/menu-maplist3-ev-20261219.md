# MENU-MAPLIST3-EV 任务记录（menu 台账 R505·续棒取证窗·本会话第 2 棒到限）

- **日期**：2026-12-19；调度续棒令（调度侧现读 HEAD=cdde8ddb5）；GLM-5.3-Flash；前刀 R504＝cdde8ddb5。
- **目标**＝消费 R504 沿留五件（E-0273 域）：①CBattleNetMain 三编辑框业务名与 [+0x2a0] 模式值语义②TeamInviteDialog 自身装载体③0x6f2c4110 业务名④slot3 case15/17/18/19 四 handler⑤loader/rebind callee join。

## 对账

fetch 后 HEAD==origin/main==cdde8ddb5＝调度现读一致；台账末节现读 R504；取 R505 零撞号；班中本地前移一笔 {2658f8d9f＝RENDER-Q2BAND-EV2 render R231·本地落库未推·E-0291 行与本窗 E-0273 行行级不相交·blob 自本地 HEAD 真身构造含其行·push 随带无害形态⑰}；同批窗在途件（CINEGATE-EV35/Q2BAND-EV2）零触碰；Game.dll sha256 动前实跑一致；sentinel clean。

## 定谳摘要（详档 e0273.md 增补·MENU-MAPLIST3-EV 节）

1. **①**＝**CBattleNetMain::slot55＝0x6f2b9d60**（740 条·安装 0x6f980ac0·census 零）＝装载谱机读＝**登录面板域 {+0x1f8=AccountName·+0x1fc=Password·+0x218=SelectedRealmValue·+0x21c=LoginPanel·+0x200=PasswordRecoveryButton}＋新账号面板域 {+0x23c=NAAccountName·+0x240=NAPassword·+0x244=NARepeatPassword·+0x248=NATextArea·+0x24c=NewAccountPanel}**＝SIB 三编辑框业务名定谳（NA 新账号表单·case3 帐户错误键闭环）。**模式域 [+0x2a0] 静态写站谱＝ctor 0x6f2a6cc0 零 init 恰 1 站 0x6f2a6d81**（ctor 全形·vt 0x6f2a6d02·双表 0x6f980acc·基 E-0017·imm32 全节唯一命中）；89 族九站归属清单＝域内零存站；{3,4,5,6,7} 非零静态写站零＝运行期连接流程状态（E-0109 bnet 状态机邻接）＝逐值语义域窗沿留。
2. **②**＝TeamInviteDialog 装载体负结论强化：ctor 0x6f2a7290 唯一 caller＝factory 0x6f2a3f80（零域装载）＋全域 {0x2a8,0x2b0} store 站九枚归属清单（TeamPanel×2/SPMenu×2/他带×5）＝装载体未定位沿留维持；孪生 esi 零重载复钉。
3. **③**＝**0x6f2c4110＝字符串含 '@' 且含 '.' 判定体** 26 条全钉（strchr 0x6f8190f4 CRT·dl 0x40/0x2e·neg/sbb/neg 布尔化）；callers 四站全∈连接流程族。
4. **④**＝case15 0x6f2cf880 8 条 wrapper（**GlueScreenClick 音效 thunk** 0x6f33b500→case17 链）；case17 0x6f2c8b10 57 条（焦点 E-0061/timer/setter e0179 既档）；case18 0x6f2c8370 33 条（取串＋弹窗）；**case19 臂尾＝CGlueMgr::SetScreen 0x6f2e6520 161 条＝E-0008 既档 join（extent 零漂移）＝census 二十站全钉＝E-0090「20 调用点」既档精确对合**。
5. **⑤**＝loader/rebind callee join（多档引用 E-0008/e0179/E-0061/E-0055/E-0317/E-0020/E-0109/Storm 串池＋零在档 26 枚登记）。

## EVIDENCE.md 勘正笔随带（重要）

R504 提交消息声称「E-0273 行增补列尾加 token『；MAPLIST2 五件闭合（12-19 R504 见档）』」**实未入列**——该 token 落于行尾最后一个管道之后（表外游离文本·cells[6] 读数不变·evidence_index_format 不察）。本窗 R505 blob 同式随误（MAPLIST3 亦游离）。**本笔勘正**＝两 token 迁入增补列内（cell6）＋注记五段瘦身迁详情档（在档机械核）＋MAPLIST3 token 补加＝cell 154/160·行尾游离文本断言入闸（本笔起）。落库读回含结构断言（增补列 token 在位＋他窗 token 持久）。

## 未决项（沿留移交 R506 起）

①[+0x2a0] 模式值 {3,4,5,6,7} 逐值语义（运行期·域窗/他机）②TeamInviteDialog +0x2a8/+0x2b0 装载体（槽 57/58 未扫）③0x6f2c4110 业务名④case15 外 caller 0x6f2d758f 宿主⑤slot55 体余 callee 与 TOS 面装载细节。

## 验证结果（实际输出）

- 探针 `python -I evidence/parsers/probe_menu_maplist3_ev.py`＝**checks=43 fail=0 SELF-CHECK ALL PASS**；--write 双跑＋--check 同哈希：摘要 sha256 **ebfcd29753546f356c86291ac19f81cfc0781e854993eaa1939ab6a14e3c60c7**（5933B 纯 LF）；探针 sha256 **65398ba810a1472822f226906ecb836e85169ad9195e23bcad7e9988c1fc6929**。
- 生成期自检红族（全自身面·机器读数为准）：census 钉型元组表×2、H5/H6 头部 8bf1 反抄、esi 重载断言未按站前置域扫描、模板双反斜杠×3、STRAY 字面两版。
- evidence_index_format：落 blob 后 **6 passed 0 failed**（EXIT 0）。
- 全量未跑〔多窗口令〕。

## 实现范围

纯取证零码。crates/ 零触碰。落库件＝e0273.md 增补节＋台账 R505 节＋tr-glue 前沿 R505＋EVIDENCE.md E-0273 行（token 迁位勘正＋MAPLIST3 token）＋探针/摘要两新件＋本记录。工作件留 .local/menu-maplist-ev-r505/ 不入仓。他窗在途件零触碰零卷入。
