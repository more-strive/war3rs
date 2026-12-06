# M-MISC-W2 菜单纯消费写码窗（2026-12-06）——MENU-EV3 三件（E-0331 未决③／E-0273 增补／E-0334 Q6）

## 目标

纯消费写码（菜单线）：消费 MENU-EV3（cdba4aab）落在三份证据档的三件，各自成刀提交、先红后绿：

- (a) LAN 房间列表行文本装配（E-0331 增补「MENU-EV3：未决③ 闭」节；摘要
  `evidence/summaries/e0331c-menu-ev3-rowtext.txt` 32/32）——Storm 串三原语
  （§R5 六向量有执行向量，按向量落按向量验）＋`game_list_row_text` 七站序
  （静态钉级）。
- (b) 屏 21 槽3 转发体＋TeamSetup/PlayerSlot 映射对拍（E-0273 增补节；摘要
  `evidence/summaries/e0273b-menu-ev3-teamsetup.txt` 39/39；全静态字节钉级）。
- (c) 文本帧小件四项（E-0334 增补「MENU-EV3：Q6 小件四项」节；摘要
  `evidence/summaries/e0334c-menu-ev3-misc.txt` 25/25；静态钉级）。

零 REA job、零新 E-ID、零 War3.exe 启动/attach。任务书前提＝派工档
`.zcode/plans/parallel-development-prompts-20261205c.md`「预备任务书 ›
M-MISC-W2」；开工 HEAD 85d1eea7（20:39）。

## 开工对拍（任务书两岔定谳）

### case3/case4 语义（raw 账本对拍——定谳「按证据定表」）

读 E-0277 raw 账本 `evidence/raw/out-20261118130601-e277a-teamsetup-handlers-tzsk.json`
（batch_decompile 8 体，Game.dll sha256 `e04d1716…` 与在档一致）：

- `FUN_6f298820(param_1)` 伪码＝`FUN_6f29a640(*(param_1+0x10))` 单调——**同构
  行操作、无 FUN_6f29d1c0**（与 case1/2 体 0x6f295bd0/0x6f298610 全同形）；
- `FUN_6f298840(param_1)` 伪码＝`FUN_6f29d1c0(*(param_1+0x14));
  FUN_6f29a640(*(param_1+0x10))`——**带 FUN_6f29d1c0(+0x14)＋行操作(+0x10)**。

跳表字节钉（probe_e0273b §T2.arms，--check 复跑 PASS）：case3→0x6f298820、
case4→0x6f298840。⇒ **MENU-EV3 增补读法正确**：case3＝同构行操作、case4＝
FUN_6f29d1c0+行操作。**E-0277 事实② 的 case3/case4 归属互换＝勘误候选**
（原文不改，写进 e0273.md 消费注记二，归 E-0277 归属窗勘正）。

### 0xa/0xb（字节钉＋两档互证——直接按证据改）

§T2.jt 十二项逐项值（探针 want_jt）：case0xa→0x6f296c65（与越界同落出口，
**非臂**）、case0xb→0x6f296c5f→call 0x6f296df0。E-0273 事实⑥（11 case
0..9,0xb）互证。产品旧表 `0xa→LinearFindSelect, 0xb→EbPerE0273` 错位一轮，
按证据改：`teamsetup_case(0xa)=None`、`0xb→LinearFindSelect`、`EbPerE0273`
变体撤销。

### 档位表（③不冲突不动）

MENU-EV3 §T5 只钉 tier idx1..4＝{0x5a,0x50,0x46,0x3c}（90/80/70/60）与 idx0
出口，未说「恰四臂」——与产品 `handicap_of_option` 五档+默认 100（E-0277②
e277b 逐句）不冲突，不动、不补证。race {1,2,8,4}（idx1..4）同理：idx0→出口
与 E-0277②「default→0x20」不矛盾（出口可能为 default 汇合点，返回值语义未
钉）——`race_code_of_option` 不动，消费注记登记对拍结论。

### FUN_6f2c5c80 写目的地（任务书「核得上才接线」岔——核不上）

e0331.md 第 251 行与探针 §R1 对「行」缓冲（Storm!#501 覆写起点）只写「行」，
未钉到字段/出参级；全库 grep `6f2c5c80` 仅 e0165（附带发现＋未决④ 0x6f2c5e11
位点宿主未定）与 e0331 三处，无 vtable 槽/调用方证据。且 E-0317 契约 C2 是
**屏 5** `CMapListBoxItem`（地图列表）面，FUN_6f2c5c80 是**屏 8** 房间列表行
装配——产品 `menuflow/lan.rs` 第 256 行的 `MapListRowOverlay.text` 只是结构
复用承载。⇒ **核不上：只落纯核、接线点登记，lan.rs 第 256 行不改**（消费注
记一登记）。

## 落码范围（三刀）

### 刀(a) `crates/war3/src/glue/lansession/lmjoin_sel_e0331.rs`（追加段）

- 常量锚：FUN_6f2c5c80/两谓词体/测宽体/截断体 VA、IAT 四槽、Storm 跳板四
  VA、cap 0x40、max_w 0.3375、键 VA×2、回落空串 VA、格式串 VA+字面、色码
  头/尾 VA+字面、ADV_FLAG_OBSERVERS(bit4)/ADV_FLAG_REFEREES(bit0x16)。
- 三原语＋一承载：`storm_str_501`（dst[0] 起覆写＋NUL 收尾＋cap−1 截断，返
  拷贝长度；R5.501_overwrite/501_cap 位级）、`storm_str_503`（dst[..cap] 首
  NUL 处有界追加；无 NUL⇒不拷贝仅守卫 NUL@cap−1，返回新长度；R5.503 三向
  量位级——cat_empty 的 dst[7]==0 证明 cap−1 守卫无条件；守卫站与追加尾 NUL
  写序不可分辨按行为级落，注记登记）、`storm_str_506`（strlen）、
  `storm_str_578_capped`（format 后 cap−1 截断——%u/%s/%% 展开属 CRT 公有
  行为，格式串字节 R1 已钉）。
- `game_list_row_text(game_name, cur, max, adv_flags, observers_label,
  referees_label, measure, font_h, advance) -> Vec<u8>`：①键选（obs 位先于
  ref 位、两假回落空标签）→②格式化 `(%u/%u)%s`（首 %u←cur〔块+0xb8〕、次
  %u←max〔块+0xb0〕）→③测宽（#506 strlen→measure(&buf2,font_h)）→④截断
  （fit_text_ellipsis 既有承载，max_w=0.3375−测宽，cap 0x40）→⑤列装（#501
  覆写→#503×3 色码头/buf2/色码尾，cap 0x40 每站）→#506 取串长输出。**不接
  线**（见上对拍）；标签串值＝本地化面＝显式输入（键名是钉）。
- 新测试（tests/menu_misc_ev3_consume2.rs a01–a04）：a01 §R5 六向量机械解析
  （b'…' 转义解析＋eax）、a02 七站/键/字面量/0.3375（LE bytes）/IAT 槽锚、
  a03 七站序行为表（obs 优先/ref/两假空标签＋测宽闭包记录 buf2 与 font_h）、
  a04 截断支（max_w 负⇒空截断名⇒行＝色码段照走）＋cap 行（局名占满 0x3f⇒
  #503 无 NUL 便不拷贝＝追加无余量）。

### 刀(b) `crates/war3/src/glue/teamsetup.rs`＋新子模块 `screen21_forward.rs`＋`tests.rs` 锚改

- 新子模块：屏 21 转发体纯核 `screen21_slot3_forward(visible, case) ->
  Screen21Slot3Outcome`（门吞/CallSlot68 无栈参/Return1/Return0/
  CallSlotWithThis{0x114|0x118|0x4c} 双传形/>5 Return0）＋次表四槽
  SCREEN21_VT_SECONDARY_SLOTS＋TeamSetup 跳表十二臂/十一 handler 表＋
  PlayerSlot 六 handler 表＋race/tier 内层映射锚＋0x2422 工厂站（ecx=
  0x6f979d28）＋case0xb 线性查行环纯核 `linear_find_row_8b`＋命中站记录
  （FUN_6f2917f0/FUN_6f28ccb0）＋0xff 工厂 ecx=0x6f979cfc。
- `teamsetup_case` 按证据改：`1|2|3→RowOpAt10`、`4→Body14ThenRowOp`、
  `0xa→None`、`0xb→LinearFindSelect`、`EbPerE0273` 变体删除（枚举/分支/doc
  逐处注依据）；fire_teamsetup 的 EbPerE0273 分支删、LinearFindSelect 注释
  case0xb。
- 行域写站四条对拍（任务书指令「有差按证据改」）：
  - `set_team` 一致（<0xc 门→+0x18c）不改；
  - **`RACE_MASK` 0x00ff_ffbf→0xffff_ffbf**（E-0277② 原文字面＋§T6
    「(arg−1)&~0x40」同形；旧承载高 16 位多清零）；
  - **`set_race` 按证据改**：§T6.cd20 钉「[row+0x188]=arg＋(arg−1)&~0x40≤0x1f
    索引跳表」＝**先无条件写 arg 原值**（0x40 扩展位保留）再索引门——旧
    「掩码后非位码拒绝」承载与写序钉相反，撤销；返回＝索引门通过位（菜单
    下标经 E-0321② race_menu_index 族，u8 跳表 0x6f29cdbc）；
  - **`set_handicap` 补门形**：返回 bool＝`==0x64`（100）尾跳 FUN_6f0b41a0
    刷新位（§T6.c670；写总是发生先行）；
  - **`set_color` 补门形**：返回 bool＝`==0xff` 工厂位（FUN_6f0909c0 ecx=
    0x6f979cfc push 4，§T6.c5d0）；classify_color 分类面保留（E-0321②/E-0277②
    三档定性并存在档，不互斥——0xff 特值既取串也懒建工厂，消费注记登记）。
- `TeamSetupEvent`：HandicapSet 加 `refresh` 字段、ColorSet 加 `factory` 字
  段、Body14ThenRowOp/RowOp/LinearSelect doc case 号随证据改、RaceSet 记
  arg 原值；fire_teamsetup 调用处随改。
- lib 单测锚改（glue/teamsetup/tests.rs）：`race_setter_mask` 重写（写原值＋
  索引门逐值表）、`teamsetup_case_table` 重写（0xa None/0xb LinearFind/case3
  RowOpAt10/case4 Body14ThenRowOp，逐处注依据）。
- 既有套件锚改：tests/menu_de_consume_e0277.rs `RaceSet{race:1}` →
  `RaceSet{race:0x41}`（依据＝§T6.cd20 写 arg 原值，逐处注明）。
- `fire_playerslot` 返回形 `Option<DomainWrite>` 不动（「臂尾 ret 4 透传
  handler 返回值」是引擎槽3 体的 eax 直通面，与产品写路承载不同面——不加新
  返回方法：跳表锚表已承 play erslot 面，注记登记）。

### 刀(c) 新模块 `crates/war3/src/fdf/fields/listboxitem_apply.rs`（与 text_apply.rs 同级；fields.rs 挂载两行）＋builders.rs 常量＋listbox_highlight_e0334b.rs 三处注改

- `apply15_colours`：两支门各自独立判（def+0x21c bit0/bit1，可同开）；
  打包链逐位＝×255.0f→cvttss2si i32→u8 钳→shl 累或（§X2.chan244 钉形）；
  四通道读取序按钉（+0x1fc..+0x208 / +0x20c..+0x218 升序）；**通道→shl 位数
  映射＝显式输入枚举 `ColourShiftMap`**（探针与摘要均未钉到指令级——MENU/
  EditBox 族 `A<<24|R<<16|G<<8|B` 与 TEXT 族 `R<<24|G<<16|B<<8|A` 两先例并
  存、LISTBOXITEM 体归属未取证，不自拟，消费注记登记「齐备即接」）；脏站两
  站址常量。
- `apply23_colour_channels`：体序纯核＝基 apply（FUN_6f092c50=idx2）先行→
  [this+0x1a8]/[+0x1ac] 两子对象透传（载荷 def+0x204/+0x208）→门 bit1 写
  `[def+0x214]=[this+0x1b0]`／门 bit2 写 `[def+0x20c]=[this+0x1b4]`（各随
  FUN_6f0b4df0 一站）——apply[15] 打包源的动态供给侧；分派器/索引站/取表
  站/两写站/表槽 idx15/idx23 常量。
- 谓词 `predicate_6f0e2ac0`：四步短路序纯核（管理器门→键选择 arg==0→0xa8、
  ≠0→0xaa→键已在场即返 0→tail(0)≠0 布尔），三被调体闭包注入；模块内
  #[cfg(test)] 单测四枚（打包链/两支门/体序/短路序含闭包调用序断言）。
- builders.rs：TEXTFRAME_SET_TEXT_SHA256（整函数钉）＋TEXT_OFF_SUBFRAME_254
  负锚 doc（§X1.no254：`54 02 00 00` 不在场）＋TEXTFRAME_FRAMED_CTOR
  （0x6f0ae290；与既有 `TEXTFRAME_CTOR`=0x6f0a9000 池运行对象构造体异体同
  名族——命名「帧型 ctor」区分，不 englobing 旧常量）＋TEXTFRAME_CTOR_VT
  （0x6f95bcbc）＋三子帧槽站三枚。
- listbox_highlight_e0334b.rs 只改三处注（头注 apply[15] 句、字段注
  color_hover/color_rest）指向新模块；`ListBoxItemHiState` 字段不动。
- apply[15]/apply[23] 均**不接调用方**（apply 表 idx＝FDF 解析域运行期值
  +0x2c 无 imm 写站）；语料菜单两色恒 0 既有承载不变。
- 新测试（套件 c01–c04）：c01 SetText sha/旁路站/三子帧槽站/vt 机械解析＋
  负锚、c02 apply15 锚＋打包链两映射形行为、c03 apply23 锚（站址自探针源
  机械解析）＋体序纯核、c04 谓词键选择/门序锚。

## 不在刀内（登记不改，全数照任务书）

E-0331 未决①与消费注记一 (b)–(f)；E-0273 未决②⑤、FUN_6f29a520/a640 细面、
sink 链构造域、hover 文本装配 FUN_6f29f350 与 FUN_6f0aa210 脏站（§T7 只登
记——产品无对应面）；E-0334 apply 表 idx 写方（FDF 解析域）、FUN_6f0e2b10
（相邻体未动）；E-0277 事实② 原文不改不追加（勘误候选只在消费注记）。

## 未决项（消费中发现）

1. FUN_6f2c5c80「行」缓冲归属（vtable 槽/出参面）——接线点登记
   （lan.rs 第 256 行），待取证后接线（所需：FUN_6f2c5c80 的 vtable 归属或
   唯一调用站＋「行」缓冲的出参/字段定性）。
2. apply[15] 两支「通道→shl」装配序指令级钉——`ColourShiftMap` 显式输入已
   备，齐备即接（所需：0x6f093f75/0x6f093ff1 两站前 shl imm8 逐通道序列）。
3. Storm!#503 守卫站写序（追加尾 NUL 与 cap−1 守卫的先后）——行为级两形同
   果，不影响输出（R5 三向量已闭行为面）。
4. PlayerSlot case1 idx0 出口（0x6f298598）与 E-0277②「default→0x20」的合
   汇关系（返回值语义）——race_code_of_option 不动，登记。

## 验证（定向口径，全量未跑——多窗口令 2026-12-05）

隔离树＝`.local/iso-miscw2`（git archive 85d1eea7＋本窗文件叠置、独立
CARGO_TARGET_DIR `.local/target-miscw2`、testdata Junction）；主目录在途他
窗件多（HUD-W3/INPUT-W2/BOOLEXPR-4/M-MISC-W1 当时在途），一律隔离树取数。

- 新套件 `tests/menu_misc_ev3_consume2.rs`：先红（E0425 引未存在符号）后绿。
  三刀齐后 **11/11 PASS**（a01–a04/b01/b02/b04/c01–c04；b03 并入 b02）。
- 定向 19 套件全跑 0 failed（测试数合计 164）：builders_version_e0166 5／
  fdf_factory_e0225 11／fdf_fontfields_e0224 6／fdf_instantiate_e0019 8／
  font_menusel_e0275 22／glue_events_e0102 8（TEAM_SETUP_PAIRS 邻接补取）／
  menu_de_consume_e0277 6／menu_editbox_caret_e0315 8／menu_lan_e0325 8／
  menu_lan_ingame_e0325 5／menu_lan_subscreen_e0331 19／
  menu_lmcreate_widgets_e0325 6／menu_misc_ev3_consume2 11／
  menu_skirmish_deep_e0321 4／menu_sp_closure_e0329 6／menu_text3_e0334 17／
  menu_text_emission_e0315 2／mousehit_e0244 4／screenmgr_closure_e0008 8。
- lib：`cargo test -p war3 --lib glue::`＝**193 passed / 0 failed**（含
  glue::teamsetup:: 10——原 10 个锚改后仍 10；glue::lansession:: 4）。
- `cargo check -p war3 --all-targets`（隔离树）＝EXIT 0（Finished dev，仅既有
  警告）。
- rustfmt --edition 2021 十文件全过（六改＋两新子模块＋两套件）。
- 引用被改函数的套件 grep 取全：teamsetup 域命中 10 套件（8 在任务书清单内
  ＋glue_events_e0102 补取＋本窗新套件）、lmjoin_sel_e0331/fit_text_ellipsis
  命中 menu_lan_subscreen_e0331（清单内）；battle_hud/editbox_caret 等的
  `lan::` 命中经逐文件 grep 复核为子串误命中（零引用），不取。
- 全量未跑（多窗口令）。cargo test --workspace、./war3rs.ps1 test／build 未
  执行。

## 过程事故（如实）

- 测试侧解析器七轮自误（产品实现零错）：str.first() 编译错／RefCell guard
  贯穿后续闭包调用／`→b'` key 已含 b' 前缀／0.3375 bytes 小端序读反／
  R5.506 无 eax= 形／跳表 token 解析基 0x6f29_0000 应为 0x6f00_0000／全角
  ＋与 `＝0x`/`→0x` key 三处（hex_bits_after 期望 0x 前缀形坑族）／X3 站址
  跨行改探针全文 contains。全部为测试侧错，产品码零改动。
- builders.rs 常量撞名两案：TEXTFRAME_CTOR 与既有 0x6f0a9000（池运行对象构
  造体）同名——新常量改名 TEXTFRAME_FRAMED_CTOR（帧型 ctor，doc 注区分）；
  TEXT_OFF_SUBFRAME_254 python 补丁曾产生双行——当轮修（E0428 编译红抓）。

## 收班核账

- 开工 HEAD 85d1eea7；收班 HEAD 前移至 704161cc（六笔：BOOLEXPR-4 R122／
  HUD-W3 R123／两核账笔／菜单出包窗 5e674df3〔台账第 119 轮〕／M-MISC-W1
  c7e1af11〔台账第 118 轮〕／UANIM-W4 704161cc〔R124〕）——与本窗文件面零
  交集（共享文档按收班时 HEAD 重建追加）。台账节号顺延＝**第 120 轮**。
- 三消费注记＋台账第 120 轮＋TRACKS TR-GLUE＋EVIDENCE 三行＋提交三刀（顺序：
  先 (a) 后 (b) 后 (c)，各自成提交）。
