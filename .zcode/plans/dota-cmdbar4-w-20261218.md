# DOTA-CMDBAR4-W 任务记录（battle 台账 R532·2026-12-18）

## 目标

用户报障后半句「还有**点击效果**」兑现＝**酒馆命令卡 12 格点击→购买订单接线**（R528 沿留②·R530 承②；purchase.rs 头注指名的「按钮动作入口」上游面）＋**R530 真图标勘正升级**（R530 沿留⑤：包内覆盖档六档并入——八 id 的 `Art` 勘正/补齐）。消费落码窗：零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 撞号让号对账（本窗取号 R532 的由来）

- 用户令「继续」＋原版截图参考（酒馆 12 格真图标显示面）＝本窗初认 R528 沿留①（真图标）＋报障后半（点击）。
- 班中他窗连环落库：R529/R531（BATTLE-CARRYCHK 两棒）＋**R530 DOTA-CMDBAR3-W＝沿留①真图标先落库保号**（370bca48·同 MOUSE-SELECT-W 会话三棒）＋R470 MENU-COCFIRE-EV。本窗草稿（pre-R530 形状）stash 让面（`git stash@{0}`，工作件留 `.local/cmdbar3-icon-w/` 不入仓），重基 fdd7bf53d 消费 R530 落库形状（chain `txt_tables`/`command_cell_quads` per-cell 下标矢量/`SELL-TABLE bands=N` 行）续作，台账真身末节现读 R531＝改取 **R532** 零撞号。

## 查库先行（空洞成立）

- 售钮图标源引擎读取链（哪一 body 读单位 Art 写按钮纹理）＝**全库零命中**（grep `Sellitems/售卖面板/售钮/sell button` 零档）——本面维持**显式输入承载**（R528 兜底/R530 Art 键读侧同口径），引擎链＝沿留取证窗。
- 点击→购买上游＝全库零命中（R528 沿留②在案未消费）。
- 命中/几何面在档：`command_button_at`（E-0333 ctor 几何单源）＋`cursor_to_ctx_px`（R344 先例）＋`execute_purchase` 站序域（E-0256 消费注记十二）。

## 语料真档读数（本窗定谳·勘正 R530）

- **DotA 包自嵌全量数据档**：`Units\{Campaign,Human,Orc,Undead,NightElf,Neutral}UnitFunc.txt`＝53,399/107,012/18,665/26,733/38,361/**40,471**B（Neutral＝E-0323 摘要 MEMBERS L15 钉值核符；`file` 列外另有四 SLK 全量自嵌）。
- **十二售出 id（n008＝E-0323 摘要 L130 逐字）的 `Art=` 分落包内覆盖档**：Campaign 七 {Hmbr=BTNAvatar/Hjai=BTNJaina/H004=BTNSorceress/H00A=BTNHeroFarseer/Emns=BTNFurion/H00S=BTNStorm/N01A=BTNSpellBreaker}＋Human 一 {Hblm=BTNHeroArchMage}＋Neutral 二 {N00B=BTNFaerieDragon/N0EG=BTNSylvanusWindrunner}＋NightElf 二 {Emoo=BTNDryad/E02J=BTNThrall}；Orc/Undead 对十二 id 零节。
- **三条覆写安装根链值**（包内档后表覆写胜出）：Hmbr=BTNAvatar≠安装链 BTNHeroMountainKing／**Hblm=BTNHeroArchMage≠BTNHeroBloodElfPrince（R530 四键钉值之一被包内档覆写）**／Emoo=BTNDryad≠BTNPriestessOfTheMoon；自定义 id H004/H00A/H00S/N01A 仅包内 Campaign 档有节（安装根无源）。**R530 合并链只并入包内 NeutralUnitFunc 一档＝八 id 图标错/落兜底**＝本刀勘正。
- n0GJ 八项（摘要 L131 逐字）同链：Ntin=BTNHeroTinker/H00K=BTNGoblinSapper/Hmkg=BTNOgreMagi/E00P=BTNChimaera/Orkn=BTNShadowHunter/E02X=BTNMedivh/H0DO=BTNDragonHawk/N0MD=BTNPriest。
- **取价**：Goldcost/Lumbercost 二十 id 两键全缺席（包内六档＋合并终值）＝取价 (0,0) 语料承载；引擎取价体 `FUN_6f3e54f0` 数据源未证＝沿留。
- **BTN 贴图覆盖序命中**：BTNAvatar/BTNJaina/BTNSorceress/BTNHeroArchMage/BTNSylvanusWindrunner/BTNHeroFarseer/BTNDryad/BTNFurion/BTNThrall/BTNTemp＝war3.mpq；BTNFaerieDragon/BTNSpellBreaker/BTNTavern＝War3x.mpq；**BTNStorm＝DotA 包内 9,277B**（自嵌自定义图标）。
- 本机 testdata DotA 容器＝8,218,959B/sha256 `326d7ea8…7495` ≠登记样本 8,230,219B/`f7bbaad8…2140c`（两机差；war3map.j 3,026,043B≠3,169,637B＝不同 build 容器；**成员数据档一致**＝六档字节钉值两机同真值）。

## 证据 ID（全部在库引用，零新取证）

E-0323 OPENING-A 事实 B＋摘要 L130/L131/MEMBERS L15（Sellunits 逐字＋Neutral 40,471B）；E-0333 CMD-BAR-EV3（ctor 几何/`command_button_at`）＋B4k（DefaultButton 兜底链）；E-0256 增补十/十一＋消费注记十二（`execute_purchase` 站序域/`PurchaseRequest` 显式门形）；E-0245 §6（资源 ×10 约定）；E-0335（`cursor_to_ctx_px` R344 先例域）；R530 落库形状（chain `txt_tables`/per-cell 下标矢量）。基准哈希：Game.dll `e04d1716…0c3a`（在档沿引；纯消费零读二进制）。

## 实现范围（crates 三件改＋新套件一）

1. **`world_build.rs`** 地图包块五档并入：包内 Campaign→Human→Orc→Undead→NightElf→Neutral（尾）逐档 `parse_txt_object_table`→`table.merge`（后表覆写安装带；包内顺序＝显式声明承载，id 跨档无交集语料下序不敏感，真值序＝沿留④）；`sell_icon_art_for_entity`/帧内 art 收集零改动自动拾取包内覆写。
2. **`world_entry.rs`**：`purchase_for_entity(entity, unit_id)`（链级薄包装＝沿留②接线：实体→脚本句柄→已登记售表门→`PurchaseRequest::new` 缺省放行形＋`buyer_slot=map_host().local_slot`（None＝引擎 `local_14==0` 早退面）＋`prices=unit_cost_from_table` 语料承载→`execute_purchase` 站序域；`CompiledProgram` 帧内零克隆装配）＋`unit_cost_from_table` 纯核（`Goldcost`/`Lumbercost` 读侧 trim-parse·缺席/非数值＝0）。
3. **`windowed.rs`**：`command_cell_left_click`（光标→`cursor_to_ctx_px`→`command_button_at` 命中→绑定记录（可售单位 id＝订单 id 承载）→`purchase_for_entity`；命中格＝消费不落世界拾取；`CMDBAR-BUY cell/record/outcome/sold/slot/charged` 结构化行逐次门）＋点击分支命中优先（零命中落 `world_left_click` 既有链原样）。
4. **新套件 `tests/cmdbar_sell_art_r532.rs`** 3 测：①包内六档在场＋字节钉值；②world_build 同源重组（安装带 EffectChain→包内六档覆写）→20 项 Art 终值逐字（含三条覆写胜出钉＋四自定义 id）＋取价 (0,0)；③per-cell 下标矢量（Some 格序）/长度失配空矢量/命中右下边界归邻格（BootyBay fixture＝hud_selection_state_e0333 同源）。语料缺席＝skip 如实。

## 验证结果（实际输出；全量未跑〔多窗口令〕）

- `cargo check -p war3 --lib`／`--bin game_client` EXIT=0 零警。
- 新套件 `cmdbar_sell_art_r532` **3/3**（严格语料在场）。
- 定向回归：objtxt_table_e0323 **5/5**·hud_selection_state_e0333 **3/3**·battle_misc_ui_flow_e0328 **35/0**·game_hud_world_e0209 **3/3**·world_pick_projection_e0335 **3/3**。
- rustfmt 四触及件 --check CLEAN。
- **本机环境红（零代码回归）**：dota_lane 语料身份门三套件（dota_tavern_select_e0328 5/dota_initial_selection_e0328 4/dota_purchase_e0256_e0328 4）＋bin `dota_menu_play_submits_twelve_taverns` 1——同一根因＝testdata DotA 容器身份断言（世界文件 sha 门）；R530 同套件在登记样本机实跑绿；本机红灯在语料门 assert（产品码未达）。
- 窗口画面未逐像素对照（真机面沿留；离屏断言＋结构化行承载）。

## 未决项（沿留移交 R533 起）

1. 售钮图标源**引擎读取链**（全库零在档）＝取证窗；本面维持显式输入承载。
2. 取价体 `FUN_6f3e54f0` 数据源（单价链真值；本面＝Goldcost 读侧语料承载，二十 id 缺席＝(0,0)）。
3. 重复购买/售罄位（CAbilitySellUnit stock 面＝purchase.rs PostSale 站登记形）。
4. 命令格 hover tooltip（承 R530③/R528④）＝tip 域窗。
5. txt 定义档装载真值序（承 R530④；本刀包内序显式声明）＝引擎 txt 装载语义取证窗。
6. R531/R529 及更早沿留原样。
