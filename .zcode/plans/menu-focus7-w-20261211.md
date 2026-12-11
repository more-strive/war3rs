# MENU-FOCUS7-W 任务记录（2026-12-11，菜单线对账核转窗——菜单台账 R193）

## 目标（简报原样）

MENU-FOCUS7-W 菜单线纯消费写码窗：消费 MENU-EV17（R187 增补十一，`e7e4bd70` 落库）定谳面接线。四项范围＝①+0xb0 可见族门模型接线（位0 自隐藏位＋E-0059「位0 可见」极性勘正候选采纳＋位1 父隐藏继承三写方对齐）；②slot66 四态索引接线（button_state_index 外态 0x66/0x67 四象限＋内态 0x65/0x64＋0x64..0x67 名集＋按钮四态注册体）；③域A bit0=焦点资格位／bit1=激活·持焦显示位语义名核转；④双端容器哨兵形核转（锚头自哨兵 {+0=0,+4=自指锚,+8=~自指锚}＋负锚终止——产品 TabFocusNext 注册链承载对合评估）。

## 对账结论（本窗定谳）

**简报范围已被 MENU-FOCUS6-W（R189）全量消费落库**＝零重复落码，本窗转对账核转窗。

- 开工查库对账（按简报「先查库对账」令）：`docs/evidence/e0325.md` 增补十一（R187，`e7e4bd70`）之后已落**消费注记十二（MENU-FOCUS6-W，2026-12-11）**；对应提交 `67bce204`（＋勘正附属 `07ed9060`）已在 main。简报写于台账 R187 时点（引用「MENU-FOCUS5 刚落」），实际台账末节实读＝R192（R189/R190/R192 班中先落库）——简报号位与范围双双过期，属「班中多窗落号密集」错开（简报自身预判条款）。
- 台账认领：实读末节 R192（`13c3a7d5`）顺延实取 **R193**，注明错开（R191 台账缺席＝R192 节已登记缺口）。
- 逐项对合（简报四项 ↔ R189 落码面①–④）：①=落码面①（`render/frameui/visgate_e0325.rs` 位常量 8＋纯核 9＋内测 5；E-0059 极性勘正采纳＝位0 置即隐藏；frameui.rs 守卫「现值等价⇒注释/契约升级、零极性翻转」路线与简报分支条件一致）；②=落码面②（tabnav.rs `button_state_index` 外态勘正＝`0x67` 恰为域A bit2∧~域B bit9 单象限、余三象限 `0x66`〔EV16 读法勘正采纳〕；内态 bit0 清→0x65／bit0∧bit1∧bit4∧域B 位0→0x64／余支 None；`BUTTON_TEXTURE_STATE_NAMES`＝{0x64 Hilighted,0x65 Disabled,0x66 Up,0x67 Down}；`BUTTON_STATE_REGISTRATION_ORDER`＝[Hilighted,Disabled,Up,Down]＝FUN_6f0aad60 注册序（0x6f95cbc0 先→0x6f95b2f0 后）；`CHECKBOX_TEXTURE_STATE_ROWS`＝{Checked→0x66,Unchecked→0x67,Depressed→0x68}；`button_state_name`）＋接线评估＝登记不接线（产品四态索引通道未建、名→FDF 属性字对应未取证不猜＝简报「落码面不足按降级先例交付」分支）；③=落码面④（位名常量六件 `DOMAIN_A_FOCUS_ELIGIBLE_BIT`/`DOMAIN_A_ACTIVE_FOCUS_BIT`/`DOMAIN_A_PRESSED_BIT`/`DOMAIN_A_HILIGHT_BIT`/`DOMAIN_B_LOW_BIT`〔名沿留〕/`DOMAIN_B_ASSEMBLY_BIT`＋`auto_unfocus_on_disable` 参数正名 `enabled_now`→`eligible_now`＋runtime.rs 三处文档精化〔`focus_frame` 字段/`defocus_all`/`accept_ring_target`，零行为〕）；④=落码面③（`ChainLink`＋`AnchoredChainModel`＝锚头自哨兵 {head=~锚,end=自指锚}／push_tail 尾插 splice〔首插旧端=锚自身⇒head 写〕／walk=node+4 步进＋jle 负锚终止；12 屏逐屏声明序建链走查对合＝`menu_focusvis_e0325` T3）。
- 证据身份复核：`evidence/summaries/e0325m-focusres-ev.txt` 本机实跑＝39,366 B／sha256 `8b23db2f7726997bec99fa66f333df6fa7a21167ebd4daf72919ea73e4a90e54`（套件 T1 钉值机械一致）；基准哈希 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- R181/R186 消费注记核未被消费之答案：简报范围内 R186（消费注记十一）的顺延项＝button_state_index「登记不接线」，已由 R189（消费注记十二）按证据完成勘正＋名集＋注册体序＋接线评估；R186 余顺延项（slot55 默认环边逐屏帧名、屏 12 环编辑框成员、ctrl/alt 互斥门等）不在简报四项范围＝维持登记。

## 消费取舍清单（本窗实取＝零）

| 简报项 | 取舍 | 依据 |
|---|---|---|
| ①+0xb0 位模型 | 不重复消费（R189 已落） | 查库命中即引；产品四件现状机械核验＝与摘要逐项一致 |
| ②slot66 四态索引 | 不重复消费（R189 已落勘正＋名集＋注册序） | 同上；接线评估登记不接线＝R189 证据充分度裁决维持 |
| ③位名精化 | 不重复消费（R189 已落） | 同上 |
| ④哨兵链对合 | 不重复消费（R189 已落） | 同上 |

本窗零产品码改动（`git diff` 触及面＝三账目文件纯追加，零 src/tests 改动）。

## 证据契约（被核验对象＝R189 已落契约）

权威面＝`docs/evidence/e0325.md` 增补十一事实㊵–㊷＋勘正候选汇总＋沿留带；验收向量＝`evidence/summaries/e0325m-focusres-ev.txt`（129 PASS / 0 FAIL / 0 SKIP，39,366 B，sha256 `8b23db2f…90e54`）；产品承载＝R189 五码面件＋新套件二（见上表对合列）。钉值机械引用／纯核逐句转录／消费窗零 REA job（R189 契约原文，本窗复核未动）。

## 实现范围

零新增实现（对账核转窗）。三账目文件纯追加：本任务记录（新件）＋台账 R193 节（追加）＋`docs/evidence/e0325.md` 消费注记十三（追加）。零 src/、零 tests/、零 EVIDENCE.md/TRACKS.md/tr-glue.md（索引 token 与轨道行归收班窗，R186/R189 先例）。

## 验证结果（定向；全量未跑（多窗口令 2026-12-05））

现 HEAD `13c3a7d5`（含 d1365b72 全树 fmt 后）＋他窗在途 M 并存态实跑：

- `cargo check -p war3 --features render,fontraster --lib --bin menu_preview` EXIT=0，1 告警＝HEAD 基线（prmaps_patrol.rs:257 erefs，零新警）。
- `menu_focusvis_e0325` **5/5**（`.local/run_test_temp.sh`；t1 证据钉值/t2 守卫⇔可见族全枚举＋attach·setter·重写·短路·ctor/t3 锚链形＋12 屏声明序/t4 外态四象限＋勘正向量＋名集/注册序/CheckBox 域/t5 位名常量＋自动失焦门＋值域收敛）。
- `menu_tabring_e0325` **6/6**（含 T4 外态勘正锚更新版）。
- `menu_options_widgets_e0315` **7/7**；`menu_chat_hist_e0325` **13/13**；`menu_chat_scrollbar_e0325h` **6/6**；`menu_chatroom_teamsetup_e0321` **6/6**。
- lib（--features render,fontraster）：`menuflow::` 过滤 **143/143**（R189 时 138，净增 5 系后续窗新增，全绿）；`render::frameui::visgate_e0325` **5/5**；`menuflow::mouse::` **42/42**。
- rustfmt `--check` 幂等六件全过：visgate_e0325.rs／tabnav.rs／frameui.rs／runtime.rs／menu_focusvis_e0325.rs／menu_tabring_e0325.rs。
- 行尾守恒（python 计数）：visgate 236 纯 LF／tabnav 490 纯 LF／menu_focusvis 420 纯 LF／menu_tabring 535 纯 LF（R189 记 534＋07ed9060 勘正 1 行）；frameui 358 纯 CRLF／runtime 5596 纯 CRLF（较 R189 记 5543 增 53 行系 R190/R192 后续窗落库，CR=LF 守恒）。零 rustfmt 重写事故。

## 缺席面（缺席登记，零消费零猜测）

1. `+0xb0` 位1 产品帧体写方接线（待 fdf 域窗）——fdf/font fields 系＝本窗避让域（用户窗在途 M）。
2. 按钮纹理态四态索引通道与槽位名、名→FDF 属性名字面对应——未取证不猜（R189 登记维持）。
3. 域B 位0 业务名与 bit9↔`+0x18c` 旗标字映射闭环（增补十一沿留6）——取证域。
4. 增补十一沿留 1–5 原样（slot52/53 等直接 E8 caller 全谱逐宿主定性／alloc 第三参分配器语义／FUN_6f095cb0 逐句／BN 族 slot55 成对链字段名表／0x6f975d40/0x6f9922fc 类身份）——取证窗域。
5. 事实㊸（d040 宿主屏名表，BN 族 P3 后置）／事实㊹（四体机制面）／事实㊺（0x23c 池站族分配器语义）——R189 已裁决登记不消费，维持。

## 纪律与避让

- 零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读；哈希动前 sha256sum 实跑一致。
- 零触碰：render/atlas 系、fdf/font fields 系（用户窗在途 M）、render/lightning（SPLAT-STRIP-W7 避让）、world_events/tick/world_sim_sub（WSIM-W4 避让）、script_runtime/compiler 系（用户窗在途 M：compiler.rs/stmt.rs）、game_client/main.rs 与 game_session/load.rs（他窗在途 M）、menu_resolution_*、两份 loadchain-accept 任务记录、menu-lobby-textx 任务记录、dist/.local 入仓面、tests/tmp_dota_*probe_20261211.rs（他窗未跟踪件）、plan-sess_*.md（他窗会话件）。
- 提交走 `python -I scripts/window_stage.py sentinel --fix` ＋ `window_stage.py commit`（临时 index，仅本窗三账目文件）；提交后核 `git show --stat` 与纯追加方向。
