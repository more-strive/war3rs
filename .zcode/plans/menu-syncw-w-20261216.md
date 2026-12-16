# 任务记录：MENU-SYNCW-W（menu 台账 R434·消费落码窗）

## 目标
R431 沿留移交②（R432/R433 原样接转）＝`glue::scroll::ListScrollState::sync_window` 两附加支（hidden 支 `&& visible_rows > 0` 附加门／active 支 `else if cur > new_max` 写侧钳制）删改对齐裁决＋消费落码＋listscroll/menu_de_consume_e0277 同域定向套件。

## 证据 ID 与依赖
- E-0277 事实④（docs/evidence/e0277.md）＋raw e277e（evidence/raw/out-20261118130617-e277e-listbox-scroll-8emc.json，批 1 第 7 项＝FUN_6f28e690 全体伪码 143 行；subject sha256 `e04d1716…0c3a` 在档核符）＝滚动条同步段 L46-L79 引擎真形基座。
- E-0322④ 反向式（`FUN_6f291b10` 读侧钳制 `si > (int)max → si = (int)max`）＝撤 else 钳制后的 cur 承载通道（Unicorn Q4-E2..E5 对拍在档）。
- R431/R432/R433 台账节（对账与承继语境）。
- 零 REA job、零新 raw、零新 E-ID；零桥零探针零视觉判读。

## 裁决
两附加支在 raw e277e L46-L79 均无对应站：①hidden 支门 raw L47-48＝仅 `visible < total`（无 `visible > 0` 守卫；visible==0 退化域引擎照样 `max=total`、`FUN_6f0ab3b0(total)`、vt+0xd4 显示；行走查界 raw L108 `uVar8 < uVar7`＝visible==0 时零行消费该退化域）②active 支 raw L66-79＝max 写新值后仅 `[+0x21c]` preserve 平移支（L69-77）无 else＝写侧不钳超域 cur，读侧钳制承载＝按默认「按引擎真形删支对齐」落码；保留选项反证零。

## 实现范围
- crates/war3/src/glue/scroll.rs：sync_window 删支两件＋函数 doc 引擎真形注记＋L102 `|| visible_rows == 0` 附加子句旁注（登记不落码）；lib 新增 `sync_window_aligns_engine_true_form` 判别向量（hidden 支 visible==0 退化域 `{max,cur,visible}={25.0,25.0,true}`＋first=25 引擎真形〔读侧 si≥total→si=0；行走查界 0 不消费〕／active 支三步：preserve 平移支 `{7.0,6.0}`→收缩 stale cur `{4.0,6.0,first=0}`）。
- crates/war3/tests/menu_de_consume_e0277.rs：listscroll_anchors 锚镜像（同形向量）＋档头契约行补 MENU-SYNCW-W 注记。

## 未决项（沿留移交 R435 起）
- **本窗新增**＝sync_window L102 hide 门 `|| visible_rows == 0` 附加子句无引擎对应站（raw L61 门仅 `visible < total`、else 支 L81-86 无 visible==0 条款）；可达面＝`visible_cap_ui` 退化布局高度可返 0（lan/join.rs＋maplist/minimap.rs 调用方）＝活建模非死码；对齐形态＝删子句（raw 同在档零新取证）＝同域下一刀候选。
- R431③（slot-71 转换帧截断稳态等价登记）⑤（World 域 27 站照录维持）原样接转。

## 验证结果（实际输出）
- cargo check -p war3 rc=0 零警告（.local/menu-syncw-w/check.log）。
- 定向套件（--workspace 指纹；全量未跑〔多窗口令〕）：
  - lib：1186 passed / 0 failed（test_lib2.log）
  - menu_de_consume_e0277 6/6＋menu_campaign_scroll_e0322 5/5（test_dom.log）
  - list_layout_e0169 6/6＋menu_lan_subscreen_e0331 19/19＋menu_s8rows_slot72_consume_e0169 8/8＋menu_s9rows_consume_e0169 8/8（test_dom2.log）
  - 合计 1240/0。
- rustfmt 两触面 --edition 2021 --check rc=0。
- 自检红一轮＝lib 首跑 1185/1（新向量钉值错：默认态 visible=false，首轮 sync 走 hidden 支、preserve 平移支未消费），向量改三步形后 lib 1186/0＝「自检红先核自己钉值」续证。

## 账目
docs/evidence/e0277.md 消费注记三＋menu 台账 R434 节＋tr-glue 前沿行 R434 置顶（三共享档 BLOBFILE 自落位前一刻 HEAD blob 纯 LF、显式 --base）＋crates 两件＋本记录新件；工作件留 .local/menu-syncw-w/（check/test 日志＋blob 构建脚本）不入仓；EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件（RENDER-TAIL3-EV 三新件＋音频 BLOBFILE 陈旧工作树态两件）零触碰零代修零卷入。

---

# 追记：R435 自任接续（2026-12-16 同窗·R434 落库推送 b59a5699 后）

## 目标
R434 沿留移交件消费＝`sync_window` hide 门 `|| visible_rows == 0` 附加子句删支对齐（raw e277e L61/L81-86 引擎真形，零新取证）。

## 避让核查
ListSessions 全 idle（四并行窗均已落库收班：03959544 render R122／65102f21 render R121／5f205697 audio 轮 59／7da17063 battle R416）＋git log 台账末节现读 R434＝无窗在做本面＝自任接续取号 R435。

## 裁决与落码
hide 门附加子句无引擎对应站（L61 门仅 `visible < total`；else 支 L81-86 无 visible==0 条款）＝撤。active 且 visible==0 且 total>visible 时引擎走 active 同步支（max=total、preserve/无-else 同形）非隐藏。下溢护栏不受影响（active 同步段仍由 `total_rows <= visible_rows` 门先返保证减法安全）。落码＝hide 门删子句＋doc 补 hide 门真形行＋lib 判别向量增段（`(25,0)`→`(30,0)`＝`{30.0,30.0,true}`，旧形 `{25.0,25.0,false}` 判别）＋menu_de_consume_e0277 锚镜像。

## 验证结果（实际输出）
- cargo check -p war3 rc=0 零警告（check2.log）。
- lib 1186/0（test_lib3.log）；menu_de_consume_e0277 6/6＋menu_campaign_scroll_e0322 5/5＋list_layout_e0169 6/6＋menu_lan_subscreen_e0331 19/19＋menu_s8rows_slot72_consume_e0169 8/8＋menu_s9rows_consume_e0169 8/8（test_dom3.log）＝1238/0。全量未跑〔多窗口令〕。
- rustfmt 两触面 --check rc=0；验证一轮绿零自检红。

## 沿留移交（R436 起）
R431③⑤ 原样；`sync_window` 对齐销案（hidden 支门／hide 门／preserve 无-else 三面全对齐 raw e277e L46-L86·visible==0 退化域分歧关闭）＝本窗收班不自任再接续。

## R435 账目
docs/evidence/e0277.md 消费注记四＋menu 台账 R435 节＋tr-glue 前沿行 R435 置顶（三共享档 BLOBFILE 自落位前一刻 HEAD blob 纯 LF、显式 --base）＋crates 两件＋本记录追记；工作件留 .local/menu-syncw-w/ 不入仓。
