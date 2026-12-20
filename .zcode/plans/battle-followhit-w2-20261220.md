# BATTLE-FOLLOWHIT-W2 任务记录（battle 台账 R590·消费落码窗；任务书预期 R589＝班中被 BATTLE-INPUTEV4（c1cc36b8）先落库保号占用＝按「先落库保号、后到让号」让号实取 R590）

日期：2026-12-20；窗：sess_d881efe6（GLM-5.3-Flash·第十二代宿主轮 2 派工令）；基点 HEAD=fff9c0fe6（开工 fetch 后 origin/main 同点）。
前身窗 sess_1b301502（BATTLE-FOLLOWHIT-W）2026-12-20 08:4x 判死（续跑 2/2 零落库）＝开工 ListSessions+ReadSession 核其现态：卡在证据对账消息（查 CASTDIFF-EV cb4336931 可达性）·零提交零落库零留盘件（git log --all grep followhit 仅 R588 提交对其「在途预期占 R587」文字提及；.zcode/plans/battle-followhit-w-20261220.md 不存在；.local/*followhit* 不存在）＝无继承件；其会话内证据读数（S3 命中支机读序等）与本窗自读 dump 互证一致。

## 一、目标

battle 台账 R585 节沿留移交②③消费落码（camstate 域整合续刀）：
- ② **dbl_hit→follow_pan_on_hit 产品 host 挂接**（R583 沿留⑤域·事件管线侧接线；R585 沿留②同面）——recall_flow 的 `RecallFlowOutcome.dbl_hit` 生产侧目前零消费方，本刀落 host。
- ③ **FUN_6f666d50 位置读产品供给**（实体域位置查询·显式输入沿 R583 契约；R585 沿留③同面；R586 沿留⑤「666d50 位置读供给＝写码面」同面承此）。

## 二、证据 ID 与锚

| 证据 | 载体 | 本刀消费面 |
|---|---|---|
| E-0340:564 | docs/evidence/e0340.md（0x6f34 带 FUN_6f34dae0 146B/9blk 门链行） | 五门链→FUN_6f666d50(&out,0)→getter→FUN_6f346440(x,y) 两 float；R585 消费注记三十二 UNPROVEN②③＝本刀面 |
| E-0340 增补 R586 | 同档 | 两瞬移面闭合 UNPROVEN①（承原样·本刀不触）；沿留⑤「666d50 位置读供给＝写码面」承此 |
| E-0328 | docs/evidence/e0328.md 增补五十三/五十四＋消费注记（R583） | FUN_6f376360 事件总处理体；camera_follow_gate/on_hit 单源承载契约；recall_flow 契约 |
| 机读 dump | evidence/parsers/_dump/e0260/0x6f376360.c L185-205 | **S3 命中支精确序**＝dbl 命中门〔`iVar4==[this+0xc] ∧ t<[this+0x10]+0.5`〕→`iVar4=FUN_6f272380(); if(iVar4!=0)`→`iVar8=FUN_6f037810(); if(iVar8!=0)`→`FUN_6f34dae0(ECX=iVar4)`→`[this+0xc]=0xffffffff` 复位无条件→return 1；e0213-camera.txt raw f L1207-1229＝FUN_6f34dae0 伪码全形（vt+0x100(0,4) 在 param_1 上·FUN_6f666d50(&local_10,0) force=0） |
| E-0254 事实D | docs/evidence/e0254.md | FUN_6f666d50 体级直译＝`ManagerTargetCache`+`ManagerDomainRead` 已在库（camstate::camera·2026-11-18 消费注记三落码）；refresh(d,force) 契约（out=(x,y,z)·force=0＝机读第二实参 0） |
| E-0213 P2 摄像机刀 | camstate/camera.rs（GameCamera::pan_instant＝FUN_6f344420 转录面） | 常速 3000 u/s·dist<0.001 即时落位 vec z=0 |
| R584 定谳 | 66aa09d63（e0328 增补五十五） | wire「组号+4」勘正候选成立＝实参组号原值——本刀不涉 wire 语义面，注记承定谳 |
| R588 | 07d27e458 | 666d50@343da1 聚焦循环站域 join（同站域既档互证·本刀不触 CAMDEEP 沿留①–⑤） |

**Game.dll sha256**＝e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（套件身份门复跑核）。

## 三、证据契约（写码前定谳；机读为准）

1. **S3 命中支序**（dump L185-205）：双击命中门已在 R583 `CtrlGroupDblClickState::note` 承载（命中返 true＋复位 [this+0xc]=-1）；**产品序注记**＝机读序「命中→主单位门→有效门→跟随→复位」，R583 产品承载把复位并入 note（先于本 host）——复位只写双击账两字段、跟随不读该账，行为等价；该时序差异沿 R583 消费注记原文如实登记，本刀不改 R583 承载。
2. **主单位门两读数**：`FUN_6f272380()≠0`（主单位 getter 非空）∧ `FUN_6f037810()≠0`（'+agl' 有效门）——显式读数承载（CameraFollowGateReadings 同型先例），产品不建模 CSelectMode 对象账。
3. **FUN_6f34dae0 内部序**（raw f L1215-1226）：target 门 FUN_6f343250()==0（零才进）∧ param_1≠0 → FUN_6f037350()≠0 → [h+0xc]==0x2b61676c（'lga+'）→ [h+0x20]==0 → param_1 vt+0x100(0,4)≠0 → **FUN_6f666d50(&out,0)（force=0）** → getter → FUN_6f346440(x,y)。
4. **位置读供给**：门链（五门·单源 `camera_follow_gate`）过才发生读（原体门败早退＝无读）；读＝`ManagerTargetCache::refresh(d, false)`；产品供 (x,y) 两 float（提交面 FUN_6f346440 两 float·e0340:564；z 支沿留＝FUN_6f344420 无 z 支）。
5. **顺序保真**：位置读只在主单位门两读数全过之后发生（原体读在 S3 门后的 FUN_6f34dae0 体内）——host 先主单位门、后供给读、再 follow_pan_on_hit（五门在 follow_pan_on_hit 内部单源复判）。

## 四、实现范围

- `crates/war3/src/camstate/cam_follow.rs` 扩展（依赖方向 camstate→game_input 既有）：`follow_va` 增 2 钉（FN_MAIN_UNIT_GETTER 0x6f272380／FN_MAIN_UNIT_VALID 0x6f037810＝`game_hud::coccup::IS_LIVE_AGILE_VA` join）；③`follow_unit_position(gate,mgr,domain)`；②`RecallHitMainUnitReadings{main_unit_present,main_unit_valid}`＋`recall_hit_follow(dbl_hit,main,gate,mgr,domain,cam)`（主单位门→③供给→follow_pan_on_hit）。
- `crates/war3/tests/cam_followhit_e0340_e0328.rs` 新套件（dump 机读 oracle 复读＋VA 钉/PE 映射＋门矩阵＋位置向量＋序保真）。
- 模块内测试增 supplier/host 单元形；`game_input/ctrlgroup.rs` 零触碰（单源原样）。

## 五、验收向量（开写前钉）

- 主单位门翻转（present/valid 各一）→ `ManagerDomainRead` 零调用＋零 pan＋fired=false（序保真位）。
- 五门逐门翻转→ supplier 返 None（读被门拦）→ 零 pan。
- dbl_hit=false → 零读零 pan。
- 位置向量：MockDomain 疑变支 requery=(3100.0,200.0)→ pan Motion{duration=1.0, velocity=[3000,0]}（R585 T3 同基）；静支同点→ Settled。
- dump oracle：L185-205 四锚（FUN_6f272380/FUN_6f037810/FUN_6f34dae0/0xffffffff）逐条 containment＋出现序。
- VA 钉：两新钉值 assert＋IS_LIVE_AGILE_VA join＋ctrlgroup::RECALL_KEY_CALLERS 0x6f272380:45 join＋PE 节表映射在档（sha256 门）。

## 六、未决项（沿留不猜）

- **运行期接线真身**（FUN_6f30df40 读数实际接线＝R583 沿留⑤运行期整合·R585 UNPROVEN②运行期半边）：本刀＝模型层 host 承载，运行期归他机/后续窗。
- 引擎跟随尾提交 FUN_6f346440 vs 产品承载 FUN_6f344420 两瞬移面差异：R586 已体级闭合（UNPROVEN①销）；产品按 R583 契约承载 pan_instant 不替换（契约裁定由证据支撑）。
- FUN_6f272380（主单位 getter 6B 槽取）own-body 逐支＝取证面沿留（本刀只钉 VA＋callers 计数 join）。
- vt+0x100(0,4) 语义（param_1 vt 槽调用·返回门）业务名沿留——读数布尔显式承载不猜。
- CtrlGroupDblClickState 默认初值（R580 沿留④承原样）。

## 七、验证结果（实际读数）

- 新套件 `cam_followhit_e0340_e0328` **7/7**（EXIT 0·三跑全绿：首跑两自身红修正后全绿＋fmt 后复跑同绿）。
- lib 模块内测试 `cam_follow` 过滤 **9/9**（R585 六条＋本刀三条；EXIT 0）。
- 同域回归七套 **82/0**：battle_ctrlgroup_e0328 12／cam_drag_scroll_e0340 12／cam_edge_pan_drive_e0213 12／cam_edge_pan_e0213 9／cam_mouse_pan_e0213 6／camera_state_e0213 15（首跑 13/2＝TEMP 根 code 5 既有环境红·TMP/TEMP 指项目子目录重跑 15/0·在档配方）／camstate_e0213 16。
- cargo check -p war3 --lib EXIT 0（13.49s 零新增警告；lib test 6 警告全既档他域 glue/render/menuflow＝非本窗引入）。
- rustfmt 两触及件 --write 后 --check CLEAN。
- 期中红三笔全自身：①套件 E0432 `CameraFollowGateReadings` 误从 camstate 导入（类型在 ctrlgroup 域·改单源导入）②raw f 钉行「FUN_6f666d50(&local_10, 0)」多一空格（摘要原文「(&local_10,0)」对拍修正）③build_blobs insert_at 用字符计数非字节计数（插点多字节序列中部＝decode 红·改 `.encode()` 字节计数）＝机器读数为准改检查侧。
- **全量未跑（多窗口令 2026-12-05）**。

## 八、班中让号与账目

- **班中基点前移四笔**（落库前 fetch 现读）：1301562e0/c3af9145f（MENU-CASE1SEQ-EV menu R522）＋274a625d1（RENDER-LEASEDEEP2-EV render R249）＋c1cc36b8（BATTLE-INPUTEV4 battle **R589**＝本窗任务书预期号被其先落库保号占用）＝逐笔与本面零行为交集（INPUTEV4＝e0335/E-0335 行/台账 R589 节/tr-battle R589 行·其沿留⑧「R585 UNPROVEN②③承原样」在档＝本面未被其消费）＝**让号实取 R590**；四共享档 blob 自终基 c1cc36b8 现读重建·显式 --base。
- 触及文件＝`crates/war3/src/camstate/cam_follow.rs`（扩展 +285 行级）＋`crates/war3/tests/cam_followhit_e0340_e0328.rs`（新）＋`.zcode/plans/battle-followhit-w2-20261220.md`（本记录）＋docs/evidence/e0340.md（消费注记三十三·BLOBFILE）＋.zcode/plans/battle-parity-ledger.md（R590 节·BLOBFILE）＋docs/tracks/tr-battle.md（R590 前沿行置顶·BLOBFILE）＋docs/EVIDENCE.md（E-0340 行开发列·BLOBFILE 行级字节替换·CR 守恒 397·恰一行差）＝crates 其余零触碰＝工作件留 .local/followhit-w2-r589/（sec 三稿＋row 稿＋build_blobs.py＋四 blob＋测试日志）不入仓。
- blob 断言全过：e0340/ledger 前缀追加形；tr-battle 前插未触区字节恒等；EVIDENCE 恰一行差＋CR 守恒＋格 95→94≤100＋单段 ≤45。
- **提交＝87a391073**（主刀 7 件·817 ins/15 del·--base c1cc36b8）＋本笔补录（任务记录单件·提交号回填·零行为改动）＝push 后 origin/main==HEAD==87a391073（c1cc36b83..87a391073·代理 TLS 瞬态由重试循环换路）＝evidence_index_format 6/0（受保护 swap 跑法）＝工作树收尾复核＝本窗文件零残留（EVIDENCE.md swap 恢复残留已 checkout 对齐 HEAD·恰一行差＝本窗行）；盘面余留 M/?? 全他窗在途（e0335 M＝他窗·sdbhost20 两 M·audio-hitcc M·q2sub ??·leasedeep3/regchain ??）零触碰。
