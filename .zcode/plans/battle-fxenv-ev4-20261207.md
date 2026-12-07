# FXENV-EV4 光照回调输入装配与帧内消费取证（2026-12-07，对局线纯取证窗，battle R131）

## 目标
E-0313 光照回调（E11 三读数）的字段生产者、回调注册关系与帧消费顺序全链定谳：从 FUN_6f368480 的 FUN_6f184f00 站与三回调注册点追宿主调用链；[light+0x398]/[+0x39c]/[+0x19c]/[+0x18c] 来源与有效阶段；槽 8 刷新分支 bit4/bit2 与 vt+4/vt+8 目标体三段区分；装载态分支静态确认。本窗只交付证据、探针和文档。

## 证据 ID 与依赖
- E-0313 本档全节（EV2 F 节／EV3 C 节／消费注记一二三四五）＋消费注记三 U-FH-1..4（归本窗复核）＋消费注记五未决（刷新回调体未取证等）。
- 查库复用（零重复取证）：E-0231 事实G（IdleTick/AsyncIdle 累计）、E-0254（FUN_6f368480 相机带 FUN_6f346980）、E-0124/E-0295/E-0303/E-0304（FUN_6f184f00＝vt+0xc Draw 转发）、E-0253（软浮点族）、E-0264（ColorFriend 选圈色邻域）、E-0130（覆盖序）。
- 开工核对：War3.exe `487622df…`／Game.dll `e04d1716…` certutil 实跑与档头一致。共享文档四份工作树＝陈旧基（他窗 BLOBFILE 不回写：e0313.md 缺 HEAD 注记四尾 78 行、EVIDENCE/TRACKS/台账缺 R127–R130 段）→全部 BLOBFILE 自 HEAD 字节构造。

## 取证方式与物证
- REA 共享 spool（D:/tools/rea-snapshots/rea-job.mjs，桥热、driver pid 12324）六 job：e0313f-lightdom／lightdom2／lightdom3／lightdom4／lightdom5＋四笔小型 --calls 补投（6kqp/tyag/lrgw/du0e）——raw 九件入 `evidence/raw/out-20261207*.json`（job 定义五件 `evidence/jobs/job-e0313f-lightdom*.json`）。FUN_6f36ea70 的 procedure_references 原语恒 invalid_request→xrefs 原语替代（全库恰一站 0x6f36d6a9）。
- 零桥 Capstone 本地探针：`evidence/parsers/probe_e0313d_fxenv_ev4_static.py`（sha256 `89fbbdd43c63117b80b13bbb5530eaa70b5796fa1314d07fc9be49d376261e9b`）→摘要 `evidence/summaries/e0313d-fxenv-ev4-static.txt`（**166/166**，--write 双跑同哈希 `d29cc7a735a636d704dd5fcf74858ee0ee6259ed725c412f3933862a34587888`）。含 MPQ 真档读（内部复用 probe_e0006_decrypt.Crypt，覆序 War3Patch>War3xLocal>War3x>war3）。
- 零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID（归 E-0313 增补）。

## 定谳要点（详档「增补（FXENV-EV4）」全录）
1. **光照域＝CGameUI 单例本身**（勘误候选）：+0x338/+0x33c/+0x354/+0x398/+0x39c/+0x19c/+0x18c 全在 CGameUI 上；[CGameUI+0x3bc]＝FUN_6f35efb0 建的事件监听管理器（非光照域）。产品 LightDomainState 独立建模＝承载等价，勘正候选归消费窗。
2. **四装配槽生产者**：[+0x398]=config("Misc","ScaledAnimTime")=60（值站 0x6f35f624，ctor 零站 0x6f34a274）；[+0x39c]=config("Misc","DayHours")=24（值站 0x6f35f644，零站 0x6f34a27e）；参序 FUN_6f02a4b0(ecx=&out, edx=节, 栈=(键,默认)) 由 FUN_6f26df90 对照站定谳；MiscData.txt 真档（sha 430bbacf…）双键核过——回调 A 基线值＝(60×T)÷24＝2.5×T。[+0x19c] 宿主链＝FUN_6f357810（attach/detach，事件键 0x40060064/65/66＋0x400500cd）→FUN_6f36d530（释旧存新）；域 4 释放＝FUN_6f346ae0 case 4。[+0x18c..0x194]＝帧宿主每主支帧槽 7 读 12B 直写（0x6f3687ff..0e），init 0.0f（FUN_6f343460 @0x6f343568）。
3. **注册面恰 6 站**：A×3（0x6f366f65/0x6f366ff6/0x6f36d68b）＋B×2（0x6f366f83/0x6f367014）＋C×1（0x6f36d6a9）；原语 FUN_6f18ecd0（[rec+0x10]=cbfn/[rec+0x14]=ctx=CGameUI/[rec+0x18]=旗 float，登记即置门 bit2）；记录＝CSpriteUber_ 内嵌成员 slot0..8↔+0x84..+0x1b4，vt 五族（slot0=0x6f964658/slot1,3=0x6f96476c/slot2,7=0x6f964644/slot5=0x6f964794/slot6,8=0x6f9647a8）。
4. **门位勘误（升级消费注记五/E11 常量）**：刷新门＝bit2（0x04）·臂选＝bit1（0x02，置→vt+8）——E11 产品常量 0x10/0x04 与 EV3 C 节文字「bit4 门（bit2 选臂）」均勘误；字节 test al,4／test al,2 @0x6f18e70d/0x6f18e712。槽号分工：FUN_6f343150=槽 7／FUN_6f3431c0=FUN_6f342890=槽 8（edx 选址；FUN_6f18ea90 push 3 死参）。
5. **vt+4/vt+8 十体三段契约**（刷新回调体未决①闭）：tmp 预置=现快照→cbfn(ecx=[rec+0x14] ctx, edx=&tmp, 栈=0)→vt+0xc(record,&tmp) 提交→`and 0xfb` 清门；刷新回调即注册的 cb A/B/C 本体。
6. **帧宿主主支 24 站序**（字节钉全集探针 §2）：inner 装载 0x6f368779→槽 7 读→槽 8 读→天空站（edx=inner，[+0x354]≠0 门）→槽 7 二读→[+0x18c] 直写→FUN_6f770670(&A,&B,5.0f)（[+0x38c] 门支）→昼站（无零门）→FUN_6f770670(&A,&B,[+0x238])→TextTag→夜站（无零门）→FUN_6f369370(dt,&inner) 128 项带→[+0x238]=0。**U-FH-1 闭合：FUN_6f770670 实参＝[+0x238]**。A/B 二元组消费面＝FUN_6f770670 两站；C 消费面＝[+0x18c]（回调 C 源）。
7. **装载态四分支**：未装载＝昼/夜站无门＋FUN_6f184f00 无空门（静态崩溃面＝装载前置约定）；首装＝工厂 ecx=1→CSpriteUber_ 128 池＋装载请求 {4}；重用＝回调重注册（bit2 再武装）；卸载＝SetSkyModel(null) 字节链＋域 4 释放＋FUN_6f04f1a0 引用核。

## 未决项（本班新登）
- U-13：模型自身槽 0/1（回调 A/B 注册槽）的读侧触发体（装载完成链）未逐＝1 job 级空洞。
- U-14：FUN_6f133540 宿主派生体（Draw 侧槽 7/8 的 ecx 源）未逐（归渲染线）。
- U-15：帧头段 [+0x23c]/[+0x390] 消费体（精灵显式时钟域）未逐（U-FH-4 沿）。
- FUN_6f361d00 四轮 clamp/trunc 的 DAT_6fbb82bc±0x70/0x6c 域语义未逐（帧宿主邻接面）。
- 勘误候选移交消费窗：光照域归属、门位 0x04/0x02、产品 LightDomainState 字段归属按 CGameUI 直挂读式。

## 验证结果
- 探针自检 166/166 PASS；--write 双跑同哈希（上）；裸跑输出与在档摘要逐行全等。
- evidence_index_format 隔离树（git archive HEAD＋本窗 EVIDENCE/e0313 blob 叠置、独立 CARGO_TARGET_DIR、testdata Junction）：见「收班」节实跑数。
- crates/ 零触碰＝无 cargo 门（纯文档/证据窗不伪造行为验证）；**全量未跑（多窗口令 2026-12-05）**。

## 收班
- 提交：**71697251c9b4**（`window_stage.py commit`，files changed=22 回读核对＝4 BLOBFILE〔e0313/EVIDENCE/TRACKS/台账〕＋18 直列〔任务记录＋probe＋summary＋jobs×5＋raw×10〕，零卷入他窗件；SKIP-WORKTREE-SYNC 两条＝盘面陈旧基不回写；提交基点 b1d8d5de 零他窗交错）。
- 验证：evidence_index_format 隔离树（git archive HEAD=b1d8d5de＋四 blob＋probe/summary/jobs/raw 叠置、独立 CARGO_TARGET_DIR、testdata Junction）**5/5 EXIT=0**（构建 4m06s）；probe 自检 166/166 双跑同哈希。
- 清理：Junction 先摘→isotree/iso-target 删除；.local/lightdom-20261207/ 留探索伪码 pc_*.c／extract_raw.py／read_miscdata.py／fix_probe_pins*.py／blob×4＋commit-msg 作账目复现记录。
- 账目回填（本笔）：台账 R131 (h) 行补提交号（BLOBFILE 单行改动核过）＋本节直列。
