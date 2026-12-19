# MENU-MAPLIST2-EV 任务记录（menu 台账 R504·续棒取证窗）

- **日期**：2026-12-19；调度续棒令（调度侧现读 HEAD=c63ac3269）；GLM-5.3-Flash；同会话续棒（前刀 R503＝744816d2d）。
- **目标**＝消费 R503 沿留移交五件（E-0273 域）：①SIB 分派宿主类归属与模式域语义②0x6f2bf8f6/0x2bf950 teardown 站宿主体③装载体 extent④分派表 case3/5/6/7 臂 own-body⑤H5/H6 callee join。

## 对账

fetch 后 HEAD==origin/main==c63ac3269＝调度现读一致；台账末节现读 R503；取 R504 零撞号；同批窗 BATTLE-CINEGATE-EV4（battle R564）已落库零交集、CINEWIRE-EV3 在途件零触碰；Game.dll sha256 动前实跑一致；sentinel clean。**开工查库发现 R503 节头缺陷**：台账 HEAD blob 中 R503 节头带杂散引号前缀（`""## R503`＝上窗落库 blob 内联重建切片 m+8 误携三引号尾两字符）——本窗台账 blob 同笔字节级勘正＋节头结构断言入闸。

## 定谳摘要（详档 e0273.md 增补·MENU-MAPLIST2-EV 节）

1. **勘正三笔**（R503 历史节不回改）：ⅰ 0x6f2d9940/0x6f2d9ae0 两函数独立（缝判读 ret+cc3 / ret 4+cc×4）＝0x6f2d9940＝CBattleNetMain slot3 case1 handler（NewAccountButton→注册面板族·E-0118 join）、0x6f2d9ae0＝独立模式分派体 [0x6f2d9ae0,0x6f2d9b28)；ⅱ 模式域＝**[ecx+0x2a0]**∈{3,4,5,6,7}（R503 误读 0xa0）；ⅲ 唯一 E8 入口＝**0x6f2d0e16**∈slot3 **case16 臂**（R504 侦察期 0x6f2d19f6＝手算假站撤回）。
2. **①**＝类归属定谳＝**CBattleNetMain**（slot3 体 207 条·安装 0x6f9809f0＝vt 0x6f9809e4 slot3·COL 走查 `.?AVCBattleNetMain@@` 机读直证·E-0118「Main」join）；事件跳表 0x6f2d1004 二十项全钉（E-0118 15 handler 全数机读对合＋case15..19 新钉）；**case16＝事件 0x10 OKButton→连接流程族**（E-0118 case-semantics join 机读坐实）；五臂 this＝CBattleNetMain（esi 透传）＝SIB 三编辑框＝CBattleNetMain 域。
3. **②**＝teardown 宿主＝**CSinglePlayerMenu::slot55**（0x6f2bf6c0 433 条·安装 0x6f983ed0·COL 走查同名·名串 CancelPanel/MainPanel/ProfileNameText/CampaignButton/LoadSavedButton·引用交换门 dec[+4]→vt[0] 释放）＝R503「BNINV teardown 域」假设机读推翻（E-0152 三度）。
4. **③**＝装载体 0x6f2bbe90 [..0x6f2bc759) ret_cc7 526 条＝**CBattleNetTeamPanel::slot55**（安装 0x6f9821d0·COL 走查同名·正向读复钉·census 零）＝R503「BNINV 装载站」精化；TeamInviteDialog 自身装载体未钉＝新沿留。
5. **④**＝case3 143 条（E-0340 帐户错误键选择体既档引用＋机读复钉）/case5 102/case6 178/case7 119 全钉；0x6f79 带 per-arm callee＝e0341 BN sink 族既档 join；0x6f2c4110 26 条零在档新钉。
6. **⑤**＝callee join 全表（多档引用 e0179/e0340/e0277/e0122/e0134/e0114/e0126/e0121/e0255/E-0061/e0213＋零在档 25 枚登记）。

## 未决项（沿留移交 R505 起）

①CBattleNetMain 三编辑框域业务名与 [+0x2a0] 模式值逐值语义②TeamInviteDialog 自身 +0x2a8/+0x2b0 装载体③0x6f2c4110 业务名④slot3 case15/17/18/19 四 handler own-body⑤loader/rebind 体余 callee 业务名。

## 验证结果（实际输出）

- 探针 `python -I evidence/parsers/probe_menu_maplist2_ev.py`＝**checks=69 fail=0 SELF-CHECK ALL PASS**。
- --write 双跑＋--check 同哈希：摘要 sha256 **f44ccce5e96419ebaee46620b9893366384a8f00fe7975cc87c185756f5cd0e1**（34786B 纯 LF）；探针 sha256 **22842b9cbb36ff590e3b474fd242e90c06c8b1c72d0d0fbc1b2b7d5cbf230af6**。
- 生成期自检红族（全自身面·机器读数为准）：模板文件直读双反斜杠未还原×55、token 槽误填 notes 表×3、DISP 手抄 20B 长度与 ops 全串两处。
- evidence_index_format：落 blob 后跑 **6 passed 0 failed**（EXIT 0）。
- 全量未跑〔多窗口令〕。

## 实现范围

纯取证零码。crates/ 零触碰。落库件＝e0273.md 增补节＋台账 R504 节＋R503 节头勘正（同 blob）＋tr-glue 前沿 R504＋EVIDENCE.md E-0273 行（CWIRE 段瘦身迁详情档〔在档机械核〕＋MAPLIST2 token）＋探针/摘要两新件＋本记录。工作件留 .local/menu-maplist-ev-r504/ 不入仓。他窗在途件零触碰零卷入。
