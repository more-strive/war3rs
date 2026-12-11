# MENU-FOCUS8-W 任务记录（2026-12-11，菜单线纯消费写码窗——菜单台账 R196）

## 目标（简报原样）

MENU-FOCUS8-W：消费 R194（MENU-EV18，commit 351d8467）登记的 E-0325 增补十二（增补十一沿留 1–6 全清账），消费候选面（落码范围由开工对账后按证据闭合与产品承载现状定，仅证据闭合项）：
① slot52/53 消费全谱落注记（slot52 直调 E8 恰 1＝0x6f2888aa∈CGlueToolTipWar3 单元＋E9 恰 1＝0x6f0a3430 文本族覆写尾跳；slot53 E8=0＋E9 恰 1＝0x6f0a3ba0；FUN_6f09d3a0 零消费死体；FUN_6f099610 纯内部恰 3 站；slot52/53 各恰 85 vtable 引用＝虚分派主导）
② Storm!#401 alloc=(size,tag,line,flags) 四参语义消费（如产品侧分配登记面有对应承载则注记升级；EV17「0xae/0x272/0x3b3 分配参数差异」读法作废＝174/626/947 行勘正对齐）
③ FUN_6f095cb0「1334B」四函数连并勘正（317+877+79+54B，间隙 7B）登记面对齐
④ BN 四类 slot55 边表全解消费（CBattleNetChatPanel/ClanInviteDialog/CustomJoinPanel 双链/StandardPanel）
⑤ 0x6f975d40=CGlueButtonWar3、0x6f9922fc=CPortraitButton 定名与覆写槽集 7/10 按钮族派生类定性落注记
⑥ 域B bit9=ControlStyle AUTODOWN 全链消费（名表 0x6f959b28 11 项→解析向 FUN_6f0804b0→序列化向 FUN_6f080600→装配步 FUN_6f093e40→slot66 按下回落 0x66 位级闭环；FUN_6f095170 零引用未接线体登记不造）——此面为产品装配/焦点域承载重点，按 FOCUS2-7 已落形接线。
④⑤ 如产品无 BN/按钮族承载则登记面注记即可，不造空壳。

## 对账结论（开工定谳）

- 台账末节开工实读 R194（与任务书快照一致）；收班复读时班中并行窗落库三提交（f382c4e7 AUDIO-W5R／05744896 SP-STATION-W／0ca10451 WSIM-W5），其中 SP-STATION-W 取台账 **R195**——本窗顺延实取 **R196**（任务书预判错开情形）。并行三提交经 `git diff --name-only 351d8467..HEAD` 核对本窗文件域＝零触碰（唯一交叉＝台账追加他窗节，提交时以 HEAD 现基追加）。
- 消费注记十二/十三只覆盖增补十一——增补十二（事实㊻–㊿）在开工时点**零消费记录**，本窗为该增补首消费窗。
- 产品承载现状六面普查：①slot52/53＝`evtchain::targets` 有锚常量但**极性误名**（`SLOT52_SHOW_VT/SLOT53_HIDE_VT`＝E-0059 旧极性，与 E-0177/R189 定谳相抵）；②alloc＝产品已有首/二/三/四参逐参承载（frame_chain/cache_hashtable/assetreg/save 等 20+ 处），EV17「对象族分配参数差异」读法未污染产品＝注记升级即可；③`FUN_6f095cb0` 在 `factory_targets` 记作「同带走查器」（体界勘正后站集归属重划＝注记升级）；④BN 四类边表＝登记面（bnet classes 表有 ChatPanel/ClanInviteDialog 两行锚可对合）；⑤按钮族 vtable＝`controls::CONTROL_FAMILY` CGlueButtonWar3 行 main_vt 同址，但 overrides 口径与增补十二差分互斥（活档裁决见下）；⑥AUTODOWN 全链＝`domain_b::ASSEMBLY_BIT9/10` 位常量在库（E-0169 ④ 写方体口径）但**无位来源**（解析向/序列化向/装配步三体零承载）＝本窗主落码面。
- 语料普查（本窗新增取证性读数，全部产品 `war3::mpq` Rust 读取＋生效链 E-0130，零外部工具）：生效 FDF 86 件、生效 `ControlStyle` 声明 24 条、值域恰三种子（`AUTOTRACK`×2／`AUTOTRACK|HIGHLIGHTONMOUSEOVER`×15／`AUTOTRACK|HIGHLIGHTONFOCUS|HIGHLIGHTONMOUSEOVER`×7＝旗标 0x1/0x41/0x51）；**零 AUTODOWN/ATLEASTONE 声明** ⇒ 装配步对语料恒清位 ⇒ `Control::new` 零初值等价 ⇒ 控件装配站接线＝空操作，不造（登记）。
- 活档裁决三则（Game.dll 只读直读，PE+rtti 模块）：
  1. 名表字节真值类位号＝**2**（六项）——探针头注第 25 行「类位1」＝注释面笔误（F1 钉值行/详情档 @2 为准）。
  2. CGlueButtonWar3 对 CButtonFrame 主表 68 槽域内差分＝**恰 5 槽 {1,10,34,35,59}**；对 CControl 基表差分＝**恰 9 槽 {1,3,10,34,35,59,62,63,66}＝E-0108 事实③ 产品 overrides 行** ⇒ E-0108「对正确父表」实为对 CControl 基表；增补十二⑤「7 槽」扫描域 0..72 越主表界（index 68＝次表 COL·offset 0xb4／index 71＝次表槽 2）。两份证据各自字节成立、比较基不同＝勘正候选登记（归属窗裁）。
  3. CPortraitButton 主表 **73 槽**（非 72）：父表域内覆写 {1,3,11,12,27,46}＋扩展槽 68..72；增补十二⑤「10 槽」扫描域 0..72 漏 slot 72（0x6f3be500）。同上登记。
- Tab 环成员帧存在性核（对账新发现，登记移交非本窗改）：环成员 57 帧中 **3 名在生效语料无 Frame 声明**（屏 2 `MultiPlayerButton`／屏 5·9 `CreateGameButton`，牵涉 5 条声明边目标缺席）——原版解析站双查名门下这些边不挂；产品环表按声明边承载、宿主在这些屏按 Tab 走 defocus 后无新焦点。归 Tab 环域窗裁决（沿留 4 默认环边域相邻），本窗零改动。

## 消费取舍清单

| 简报项 | 取舍 | 落码 |
|---|---|---|
| ⑥ AUTODOWN 全链 | **全量落码**（主面） | 新 `glue::ctrlrt::style`（名表 11 行＋解析向＋序列化向＋装配步四纯核＋锚常量族）＋`tabnav` 位常量单源化＋`assemble_domain_b_from_style`/`button_state_from_style` 闭环入口＋`domain_b` 位名升级 |
| ① slot52/53 谱 | 落码（极性正名＋注记） | `SLOT52_HIDE_VT/SLOT53_SHOW_VT` 四件改名（值不变）＋极性/消费谱文档＋tooltip 创建体骨架注记 |
| ② alloc 四参 | 注记升级 | 产品承载逐参在库（非本窗新面）；套件 const-join 对合＋EV17 作废读法未污染核 |
| ③ 95cb0 勘正 | 注记＋套件界算术 | 「同带走查器」标签维持（站集不变）；四函数界/间隙/int3/尾 ret 活档钉 |
| ④ BN 边表 | 登记面（④ 如产品无承载即注记） | 套件登记面：类表两行锚对合＋内嵌次表行＋活档 slot55/RTTI 四类 |
| ⑤ vtable RTTI | 落注记＋活档复现＋勘正候选 | 契约行同址核＋E 节扫描域复现＋表长内真差分裁决 |
| 装配站接线 | 不造 | 语料零 AUTODOWN ⇒ 装配步对语料恒清位＝零行为差（T6 钉死） |

## 证据契约

权威面＝`docs/evidence/e0325.md` 增补十二事实㊻–㊿＋勘正候选汇总＋沿留带；验收向量＝`evidence/summaries/e0325n-focusxref-ev.txt`（66 PASS / 0 FAIL / 0 SKIP，11,478 B，sha256 `153756fe…0786b`，本机实跑一致）；模型来源＝`evidence/parsers/probe_e0325n_focusxref_ev.py`。前序在库锚（查库命中即引）：E-0255 增补E（0x146→FUN_6f0804b0→def+0x18c＋名表 VA）／E-0169 fact④（域B bit9/10 装配链位写方体）／E-0111 事实③（分隔串共用）／E-0108 事实①③⑤（契约行/overrides/TOOLTIP_START）／E-0052→E-0225（SAME_BAND_WALKER/派发表）／E-0130（生效链）／R189 visgate（极性采纳）。钉值机械引用／纯核逐句转录／消费窗零 REA job。

## 实现范围（触及件清单）

新增二件：`crates/war3/src/glue/ctrlrt/style.rs`（330 行 LF：锚常量 14＋`ControlStyleRow`/`CONTROL_STYLE_TABLE` 11 行＋`parse_control_style`/`serialize_control_style`/`transfer_style_bits` 三纯核＋内测 4）＋`crates/war3/tests/menu_focus8_e0325.rs`（1746 行 LF：T0–T12 十三测）。改动八件：`ctrlrt.rs`（+8 行：style 模块声明段，混合行尾字节级插入守恒）／`ctrlrt/domain_b.rs`（+5：bit9/bit10 类域名升级）／`menuflow/tabnav.rs`（+48：位常量单源派生＋两闭环入口＋增补十二头注段）／`glue/controls.rs`（+11：tooltip 骨架注记＋overrides 比较基精化）／`glue/evtchain.rs`（+8−2：SLOT52_HIDE_VT/SLOT53_SHOW_VT 正名＋极性文档）／`glue/hostface.rs`（+3−3 同名）＋两测试件常量名跟随（各 4 处）。**零行为改动**＝槽52/53 仅名（vt 偏移值不变）、装配站不接线、环表零触碰。

## 验证结果（定向；全量未跑（多窗口令 2026-12-05））

- 新套件 `menu_focus8_e0325` **13/13**（`.local/run_test_temp.sh` 用户 Temp 通道实际输出 test result ok EXIT=0；T0 摘要身份/锚行、T1 名表双源、T2 解析向量、T3 序列化双门/表序/往返、T4 装配步置清/派发表槽/序言字节、T5 全链闭环、T6 语料普查 24 声明、T7 环成员 ControlStyle 闭包 54 帧＋3 未声明、T8 消费谱站址、T9 alloc const-join、T10 四函数界、T11 BN 边表、T12 vtable 差分裁决。活档/语料段零 SKIP_ENV＝真跑）。
- 集成回归 **15 套 183/183 全绿**：menu_focus8 13／menu_tabring 6／menu_focusvis 5／glue_dispatch 7／glue_hostface 9／ctrlrt_texrows 15／ctrlrt_kbdnav 19／glue_evtchain 6／font_menusel 22／input_route 10／menu_chat_scrollbar_ev12 7／game_input 23／window_dispatch 13／tail_win_audio_render 17／fdf_factory 11（均 rc=0，逐套日志 `.local/menu-focus8-w/r-*.log`）。
- lib 过滤档（--features render,fontraster）：`menuflow::` **143/143**／`glue::ctrlrt` **13/13**（含 style 内测 4）／`render::frameui::visgate_e0325` **5/5**／`menuflow::mouse::` **42/42**／`glue::bnet` **5/5**（`glue::evtchain`/`glue::hostface`/`glue::controls` 过滤零测＝纯常量模块，非缺席）。
- `cargo check -p war3 --lib` EXIT=0（默认门）＋`cargo check -p war3 --features render,fontraster --lib --bin menu_preview` EXIT=0；两路各 1 告警＝HEAD 基线（prmaps_patrol.rs:257 erefs，零新警）。
- rustfmt `--check` 幂等十件全 rc=0（触及 8 件＋新 2 件）；行尾守恒（HEAD blob vs 工作树计 CR）：style.rs/menu_focus8 新件纯 LF；ctrlrt.rs 混合（HEAD 670 LF 全 LF⇒worktree 662 CRLF+16 LF＝本窗增量 8 行 LF、他窗 662 CRLF 原样）／domain_b+controls 纯 CRLF（CR=LF 守恒）／evtchain+hostface+tabnav+两测试件纯 LF 守恒。零 rustfmt 重写事故。

## 未决项（缺席登记）

1. 按钮四态纹理索引通道＋名→FDF 属性字对应（增补十一沿留3 续）：`button_state_index` 零运行期消费方维持；`button_state_from_style` 为其前置入口已备。
2. 风暴侧 UNPROVEN：Storm!#504 逐字节体（≥0x80 token 截断行为）、#508 大小写敏感性、序列化零命中出参形——头注显式边界，不猜。
3. 增补十二沿留 1–6 原样（函数级业务名/flags 逐位/属性链/BN 成员名/kind 掩码参/d3a0 死体处置）。
4. 三条活档勘正候选（本窗登记，归属窗裁）：探针头注类位1 笔误／E-0108 ③ 比较基精化（对 CControl 非 CButtonFrame）＋增补十二⑤ 扫描域越界（7/10 槽含次表 COL 与次表槽；CPortraitButton 实为 73 槽主表）。
5. Tab 环表未声明目标移交：屏 2 `MultiPlayerButton`／屏 5·9 `CreateGameButton`（3 名 5 边）在生效语料无 Frame 声明＝原版解析不挂边；产品环表处理归 Tab 环域窗。
6. 装配站接线评估维持不造：语料零 AUTODOWN/ATLEASTONE ⇒ 与 `Control::new` 零初值等价；待有 AUTODOWN 语料或非 FDF 装配路径证据再开。

## 纪律与避让

- 零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`（引号路径作 certutil 参数，绝不出现在命令位——MENU-EV18 事故配方沿守）。
- 避雷清单四窗域零触碰零卷入（SP-STATION＝menuflow 屏族/teamsetup 系/e0287/e0277/tr-prefs；WSIM-W5＝world_sim_sub/geom_region/e0231/tr-battle；SPLAT-STRIP-EV8＝e0313 系/tr-render；AUDIO-W5＝audio 域/e0279/tr-audio）；`git status` 他窗在途件（evidence/e0313u-* 等）零触碰零卷入；共享 target 无他窗 cargo 进程期间跑。
- 环境既知沿守：target 内禁执行测试 exe（全走用户 Temp 拷贝通道；曾试 `.local` 树内落 exe 被 code 5 拒＝在档约束再证，改 /tmp 通道后全绿）；工具链真身 PATH 前置（D:\c-migrated 不带点）。
- 提交走 `python -I scripts/window_stage.py sentinel --fix` ＋ `window_stage.py commit`（按文件圈定）；共享档以 commit 前一刻 HEAD（0ca10451）为基追加。
