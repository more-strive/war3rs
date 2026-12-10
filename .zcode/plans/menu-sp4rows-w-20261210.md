# SP4ROWS-W：屏 4 档案板真实列表与新增落盘刀（菜单台账 R162）

日期：2026-12-10。开窗 HEAD `10a20ba0`（台账末节实读 R160=PKG-W 落库；R161=在途 SP4KB-W〔menu-sp4kb-window-20261210.md，拥有 window.rs〕，本窗顺延认领 R162 先落保号）；**班中 HEAD 漂移 `acf2ca1d`（PRE2DT-W 第 55 轮）＋`2680ca63`（SP4KB-W R161 落库）两笔先落**——git diff 实读零触本窗文件面（2680ca63 提交信息明示 runtime.rs/sp_profile.rs/glue/{mod,cases/single_player}.rs/profile_store.rs/新套件＝SP4ROWS-W 面、其 menuflow::window 5/5 在本窗 runtime 改造后复跑同绿）；提交前重读台账末节核定 R161 落库后本节取 162 无跳号。纯消费写码窗：零新 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR。全量未跑（多窗口令 2026-12-05）。

## 目标

在既有屏 4 入口接入已证档案扫描（FUN_6f226820/FUN_6f20b170/FUN_6f21f0e0）、行生成（FUN_6f2de470）、选中项（FUN_6f291d50/FUN_6f229930）与 case 7 新增落盘（FUN_6f209e60/FUN_6f20db00/FUN_6f2199e0/FUN_6f211aa0）。消费 E-0122 增补（SP4ROWS-EV）事实⑧–⑬与契约 C-SP4ROW-1/2/3，交叉核对 E-0227、E-0329 与 `evidence/summaries/e0122b-sp4rows-ev.txt`（115/115）。窗口键入归 SP4KB-W（R161），保持 `feed_profile_char`/`feed_profile_key` 签名，留出 `menuflow/window.rs`。

## 基准身份核对（开工实测）

`Get-FileHash`：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`——与 `docs/EVIDENCE.md` 基准行逐字一致（摘要头 sha256 同）。

## 证据 ID 与依赖（查库命中即引，零重复取证）

| ID / 位置 | 取用面 |
|---|---|
| E-0122 增补（SP4ROWS-EV）事实⑧ | 单例布局 `{+0 容量,+4 计数,+8 数组,+0xc 粒度,+0x10 当前索引,+0x14 子对象}`；FUN_6f214220 惰性取（无视实参，勘误①）；FUN_6f222d00/20/80、FUN_6f215540 恒等、FUN_6f209810 当前档；FUN_6f229930=按名选当前（勘误②，flag≠0 建）；扫描回调 FUN_6f20b170（目录位门+跳 ./..+`%s%s\Campaigns%s`+存在门+载槽+追加）；扫描尾取串 id 0x49→选缺省 |
| 事实⑨ | 槽装载 FUN_6f21f0e0 门链：装载 FUN_6f18b1d0→节 FUN_6f18b240（缺=自愈 FUN_6f214a20/2199e0/211aa0）→PlayerName FUN_6f18afb0→FUN_6f18aff0/FUN_6f20af50（未转录沿留）→ShowScreen∈[0,count−1]/TutorialCleared∈[0,1]/Difficulty∈[0,3]（FUN_6f20a790）；任一败=槽丢弃。**档案名=Campaigns.w3p 内 PlayerName 键值** |
| 事实⑩⑪⑫⑬ | 槽55 绑定（+0x280 运行期 List）；行生成 FUN_6f2de470 全序（slot94 全清→清 +0x2b4 标题→逐行 vt+0x164(item,−1) 尾追加→`i==0∨509(entry,当前)==0`→标题=entry＋vt+0x14c(i,0)）；选中 getter FUN_6f291d50（[+0x1f4] 节点→[+8] item=档名串）；刷新 FUN_6f2f0f60=[单例+4]>0 setg→8 站 vt+0x10c（勘误③=焦点位传播器，实参原样承载不派生显隐） |
| 契约 C-SP4ROW-1/2/3（e0122.md） | 扫描承载/行生成形/落盘链序；C-SP4ROW-2 验收向量=单例 {A,B,C} 当前 B→三行全插、标题终值 B、选中行 B（i==0 先选 A 再被 B 覆盖） |
| E-0122 事实④＋raw `out-20261111084415-e121a-spcases-376d.json`（FUN_6f2c7060 伪码复读） | Add 建档支全序＝FUN_6f209e60(name)→FUN_6f229930(name,**0**)→FUN_6f2de470→(+0x284)+0x10c(0)→FUN_6f2f0f60→FUN_6f2ec6b0(1,1)；空名/已存在支照旧 |
| E-0329 事实①＋C1（消费注记一已落码） | Campaigns.w3p 纯文本 INI（逗号条件引号＋节尾 \n）、`%I64d` 有符号往返、空间门 FUN_6f211aa0（est≥free→PROFILE_NEEDDISKSPACE 弹窗不写）、空位 1..=99999、路径三原语 |
| E-0329 缺省值与 campaign.rs `CampaignProgress::new_for_profile` | FUN_6f2199e0 形缺省键＝PlayerName=name、ShowScreen=0、TutorialCleared=0、Difficulty=1（摘要 F2 汇编逐句）；掩码=catalog DefaultOpen→OPEN/LOCKED 初值 |
| E-0227 ⑤＋`profile.rs` | 读原语 `parse_layout`（60B 布局形）＋`atoi`（575=atoi 单源） |
| E-0160①②④ | 列表盒容器/选中项/索引感知插入（−1 尾追加）与 SelectIndex 域 |

## 关键定谳与两处勘误候选（消费窗注记，交 e0122.md 消费注记二）

1. **缺省键值勘误候选**：C-SP4ROW-3 契约行「ShowScreen=末档/TutorialCleared=1/Difficulty=3」与摘要 F2 `FUN_6f2199e0` 汇编（`push 0`/`push 0`/`push 1`）不符——末档/1/3 是事实⑨ **校验上界**（count−1/1/3）非缺省写值。产品按汇编落 0/0/1（campaign.rs `new_for_profile` 同形已档）。
2. **FUN_6f229930 旧注记勘误**：`glue/cases/single_player.rs::PROFILE_ADD_CHAIN` 注释「清域」沿 E-0273⑤ 旧读法，按勘误②订正为「按名选当前档」（常量值不变，仅注释）。
3. **刷新批站**：FUN_6f2f0f60 的 `FUN_6f214220→FUN_6f20d830` = [**单例**+4]＝行计数（事实⑬文作「[槽+4]」——汇编 ecx=单例；批站使能=行数>0）。8 站表 `{+0x28c,+0x288,+0x2b0,+0x294,+0x298,+0x29c,+0x2a4,+0x2ac}`（摘要 F1 汇编恰 8 站；事实⑬文末「…」以汇编为准）。

## 证据契约（产品承载形）

- **C-SP4ROW-1（单例与数据源）→ `glue/profile_store.rs`**：
  - `ProfileRow { name, full_path, dir_path }`＝槽对象 {+0x64 全路径,+0x168 目录路径}＋档名（行条目=该串，FUN_6f215540 恒等）。
  - `ProfileStore { rows, current_index }`＝单例 {+4 计数,+8 数组,+0x10 当前索引}（容量/粒度为重分配域，产品 Vec 承载不冒充）。
  - `load_from_save_dir(install_root, section, catalog_count, default_name)`＝FUN_6f226820→FUN_6f20b170→FUN_6f21f0e0：存档目录=`"%sSave\"`（0x6f9701d4 字面形）；`read_dir` **读数序承载不排序**（C-SP4ROW-1「扫描序=FindFirstFile 序，产品以读数序承载」）；回调门=目录位（is_dir）＋跳 `"."/".."`（0x6f962f34/38；read_dir 不产生，守卫照录）＋`{dir}\Campaigns.w3p` 存在（FUN_6f156850）＋槽装载门。
  - 槽装载门（转录链）：`parse_layout`（FUN_6f18b1d0 域）→节存在（FUN_6f18b240；缺=自愈 FUN_6f214a20 未转录→产品跳过+沿留）→PlayerName 存在（FUN_6f18afb0）→ShowScreen∈[0,count−1]/TutorialCleared∈[0,1]/Difficulty∈[0,3]（FUN_6f20a790 形；值经 `profile::atoi`；count=catalog_count，count==0=产品退化目录→丢弃，头注声明）。FUN_6f18aff0/FUN_6f20af50 等值门未转录→不承载（沿留）。
  - 扫描尾选缺省＝FUN_6f229930(default_name, 0)：命中→current_index；miss→current_index=0＋空串（id 0x49 取串存储域未建模→`default_name` 显式入参，本轮生产恒 None，沿留）。
  - `find_row`/`index_of`＝FUN_6f222d20/80（Storm!509 ASCII 大小写不敏感）；`current_row`＝FUN_6f209810（越界 None）。
- **C-SP4ROW-2（行生成）→ `sp_profile.rs::rebuild_rows`**：清列表（rows.clear）→清标题（profile_name_text=""）→逐行 `rows.push(name)`（vt+0x164(item,−1) 尾追加承载）→`i==0∨eq_ignore_case_ascii(entry, 当前)`→标题=entry＋`selected=Some(i)`（vt+0x14c(i,0)，flag=0 无附加刷新）。C-SP4ROW-2 向量 {A,B,C} 当前 B→三行全插、标题 B、selected=B 下标。
- **C-SP4ROW-3（新增落盘）→ `ProfileStore::create_and_append`**（FUN_6f209e60→FUN_6f20db00 序）：空位 `find_first_free_profile_slot`（1..=99999；存在=目录位 is_dir，FUN_6f156550 0x10 位形）→穷尽=NoFreeSlot（引擎 FUN_6f205bd0 清理返 0，产品无槽可清）→`create_dir`（FUN_6f20a6b0 体沿留；**返值不检=转录形**，败仍走后续）→缺省键 `CampaignProgress::new_for_profile`（0/0/1＋DefaultOpen 掩码）→`CampaignProfileIni::from_campaign_progress`（空自定义表）→空间门（est≥avail→`PROFILE_NEEDDISKSPACE` 不写，槽仍建仍追加=转录形；avail==est→写）→`write_to_file_checked`（fopen wt→fwrite→fclose 序承载；**LF 字节落盘，"wt" 文本模式 CRLF 转换归运行期窗**）→Created{row, write_ok}；落盘败仍返槽=转录形（FUN_6f20db00 尾 `mov eax,edi`）。
- **Add 体接线 → `sp_profile.rs::add_from_edit(ctx)`**：空名/已存在支照旧；建档支序＝create_and_append→`select_by_name(name)`（FUN_6f229930(name,0)）→`rebuild_rows()`（FUN_6f2de470）→enable_write=Some(0)→批站实参 `last_batch_focus_arg=Some((rows>0) as u32)`（FUN_6f2f0f60；勘误③ 实参原样不派生）→notify (1,1)。
- **进屏钩 → `runtime.rs::pump_sp_profile` 扩边沿**：`ScreenSwitched{to:4}`＝进屏边沿（屏 2→4 走 case0x1a→consume_delayed_single_player 直切，不经 switch_with_audio）→惰性扫描一次（FUN_6f214220 惰性取形；install_root/campaign_rt 取自 MenuRuntime）＋`rebuild_rows()`。install_root=显式承载字段（FUN_6f153f60 推导链沿留；生产=装配期 gamedir 归一尾分隔符；**测试覆写临时目录**——testdata 只读）。
- **`vt+0x10c` 实参按证据原样承载**：8 站表＋实参（行数>0 setg 形）落常量与审计字段，不派生显隐/使能布尔结论（勘误③）。

## 验收输入与预期（写码前钉死；期望值全取自证据档，非实现输出）

新套件 `crates/war3/tests/menu_sp4_rows_e0122b.rs`（headless，仅写 `std::env::temp_dir()` 子目录；合成 INI 语料=PlayerName/ShowScreen/TutorialCleared/Difficulty＋掩码行）：

| # | 输入 | 预期 |
|---|---|---|
| T1 扫描门 | Save\ 下：`DirA`（合法 w3p PlayerName=A）、`MyHero`（合法、非 ProfileN 名）、`NoW3p`（无 Campaigns.w3p）、`NoName`（w3p 无 PlayerName）、普通文件 `Plain` | rows=读数序 [A, H]（顺序=read_dir 序复算对拍）；NoW3p/NoName/文件全跳过 |
| T2 校验界 | catalog_count=6：ShowScreen=5 过／=6 丢／"garbage"→atoi=0 过；TutorialCleared=2 丢；Difficulty=4 丢；节名不匹配（version 1 段写 `[Campaign]`）丢 | 按门逐向量丢/过 |
| T3 A/B/C 当前 B（C-SP4ROW-2 向量） | store=[A,B,C]（读数序），`select_by_name("B")` 后 `rebuild_rows` | rows=[A,B,C]；profile_name_text=="B"；selected==Some(B 下标)；首行先选被 B 覆盖（title 中间态断言经单测覆核） |
| T4 落盘成功 | Profile1 合法在场，catalog 两役（一 DefaultOpen）→ create "Hero" | 目录=`Profile2`（首个空位）；w3p 含 `PlayerName=Hero`/`ShowScreen=0`/`TutorialCleared=0`/`Difficulty=1`/OPEN 行 `-4035225266123964415`/LOCKED 行 `576460752303423488`；行追加＋current=Hero；重扫同 root 行在场 |
| T5 首个空位 | 仅 Profile3 在场 → create | 建 `Profile1` |
| T6 重复名 | 行名 "Hero" 在册 → add "HERO"（509 大小写不敏感） | AddNameExists；零建目录零写文件零追加 |
| T7 空间不足 | available=Some(0) | journal=DiskGateBlocked(PROFILE_NEEDDISKSPACE)；w3p **不写**；目录已建（转录序）；槽仍追加；outcome 仍 AddAccepted＋notify(1,1) |
| T8 成功后重读 | T4 后新 store 重扫 | 行名=Hero 在册 |
| T9 空档/空位穷尽 | 空 Save 扫描→rows 空；rebuild→标题空 selected None；NoFreeSlot 支经 99999 全占不可测（开销），以空位序断言 T4/T5 承载 | — |

runtime 级既有套件（`menuflow::runtime::tests::sp4_profile_board_*`，corpus 门）：⑤ Add-accepted 面改走临时目录覆写（`install_root` 显式字段）＋journal 断言；⑥–⑩ 支不变。

## 实现范围（本窗拥有面）

- 新建 `crates/war3/src/glue/profile_store.rs`（单例族＋扫描＋落盘；证据契约四段式头）＋ `glue/mod.rs` 一行挂接。
- `crates/war3/src/menuflow/sp_profile.rs`：ProfileBoardState 字段面更新（store/rows/profile_name_text/scanned/install_root/last_batch_focus_arg/last_add_disk；移除 directory 内存端口）＋`rebuild_rows`＋`add_from_edit(ctx)`＋单测适配。
- `crates/war3/src/menuflow/runtime.rs`：`pump_sp_profile` 边沿扩展（ScreenSwitched{to:4} 扫描+行生成；case7 传 ctx）＋屏 4 装配日志行＋既有 sp4 测试适配（临时目录）。`feed_profile_char`/`feed_profile_key` 签名不动。
- `crates/war3/src/glue/cases/single_player.rs`：新增 FUN_6f2de470/FUN_6f2f0f60/8 站表/0x2b4 等常量＋PROFILE_ADD_CHAIN 注释勘误②订正（值不变）。
- 新建 `crates/war3/tests/menu_sp4_rows_e0122b.rs`。
- 账目：`docs/evidence/e0122.md` 认领块＋消费注记二（勘误候选两件）；`docs/EVIDENCE.md` E-0122 行开发 token；`docs/TRACKS.md` 菜单行 160→162＋台账 R162 节；`menu-parity-ledger.md` R162 节；本任务记录。

## 未决项（登记移交，不写猜测）

- U1 FUN_6f153f60 存档目录推导链（E-0039 命令行族邻接）未逐句——产品以 install_root 显式字段承载（生产=gamedir 归一形；测试覆写临时目录）。
- U2 取串 id 0x49 存储域（FUN_6f023e00 写/FUN_6f023e60 读）未建模——扫描尾缺省名显式入参，本轮恒 None→current_index=0；跨进程缺省选档沿留。
- U3 FUN_6f214a20（缺节自愈找节体）/FUN_6f18aff0/FUN_6f20af50（note-key 读与等值门）未转录——缺节槽产品承载为丢弃；自愈写盘不实现。
- U4 FUN_6f22f680/FUN_6f22ee10（save 前置钩）/FUN_6f229530（obj+0xcc 宿主）/FUN_6f20a6b0（建目录体）/FUN_6f156990（扫描原语体）沿留原样。
- U5 "wt" 文本模式 \n→\r\n 真机落盘字节归运行期窗（产品 std::fs::write=LF 字节）。
- U6 生产磁盘余量查询原语（FUN_6f156870 GetDiskFreeSpaceExA=Win32_Storage feature 域，依赖清单外）——生产 available_bytes=None＋结构化日志；测试经 Some 注入（e0227 先例同口径）。
- U7 确认后删除（case 8 回投支）不接（任务令沿留）；删除落盘/穷尽清理 FUN_6f205bd0 归后续。
- U8 行生成触发站：进屏触发=本窗按派工令挂 ScreenSwitched{to:4} 边沿；引擎进屏侧 FUN_6f2de470 调用站（slot55/ctor 域）未逐句——case 0xc/0xe/Add 三站在档。case 0xc（按选中行选当前 FUN_6f2dc060）触发注册未知→不接。
- U9 列表/标题的屏上渲染（运行期 List 帧＝工厂输出，无 FDF 帧）不入本窗——状态级承载，渲染面沿留。
- U10 批站 8 站各站业务名（+0x2b0/+0x29c/+0x2a4/+0x2ac 未在绑定表）与 vt+0x10c 逐站语义（勘误③=焦点位传播器，槽67）只承载站表＋实参。

## 命令与验证口径

- `cargo check -p war3 --lib`
- `cargo test -p war3 --lib menuflow::sp_profile`（本窗单测）
- `cargo test -p war3 --test menu_sp4_rows_e0122b`（新套件）
- `cargo test -p war3 --test profile_e0227`（读原语同域）
- 同域回归：`menuflow::runtime` sp4 组／`glue::cases` 表域／`menu_sp_closure_e0329`（C1 同域）／`evidence_index_format`（共享档改动门）／触及件 rustfmt --edition 2021 --check。
- 全量未跑（多窗口令 2026-12-05）。实际输出回填下方「验证结果」。

## 验证结果（实际输出，收刀时回填）

- **新套件 `cargo test -p war3 --test menu_sp4_rows_e0122b`：10 passed / 0 failed**（T0 摘要 sha256 钉 bdeb9c86…／T1 扫描门＋枚举序〔read_dir 独立复算对拍〕／T2 校验界六向量＋节门／T3 C-SP4ROW-2 契约向量 {A,B,C} 当前 B／T4 落盘缺省键＋%I64d 掩码钉值 `-4035225266123964415`·`576460752303423488`／T5 首空位 Profile3→Profile1／T6 重复名 Storm!509 大小写不敏感／T7 空间不足无写入·目录已建·槽仍追加／T8 成功后重读／T9 空扫描＋选当前域〔含 miss 支回首行与空单例 None〕）。
- **`cargo test -p war3 --lib menuflow::sp_profile`：11 passed / 0 failed**（既有九测＋新增 C-SP4ROW-2 向量测＋建档支链序测〔journal=Profile1/write_ok、选当前、行生成终值、批站实参 Some(1)〕＋Storm!509 大小写测）。
- **runtime 级 `cargo test -p war3 --lib sp4_profile_board`：1 passed / 0 failed**（真实点击链；Add-accepted 面改走临时目录覆写＋journal/选当前/行生成/批站断言；testdata 零写入）。
- **同域回归**：`profile_e0227` 8/8（读原语）；`menu_sp_closure_e0329` 6/6（C1 INI 单源）；`glue_cases_e0144` 23/23（case 表域）；`menuflow::runtime` 5/5（本窗拥有段）；`menuflow::window` **5/5**（他窗 R161 键入路由消费本窗 runtime 改造面——落库后复跑）。
- **`cargo check -p war3 --lib` EXIT=0**（班中唯一错误 E0507 `last_add_disk` 移动语义已修）。
- **rustfmt**：触及六件（profile_store.rs／cases/single_player.rs／menu_sp4_rows_e0122b.rs／sp_profile.rs／runtime.rs／glue/mod.rs）`--edition 2021 --check` 绿——注意 `glue/mod.rs` 为 mod 根，rustfmt 单文件调用会递归污染他窗面（maplist/timers/teamsetup 三件已 checkout 还原，HEAD 形零改动确认）；此后只对叶子件跑单文件 check。
- **evidence_index_format：5 passed / 0 failed EXIT=0**（工作树实跑，含本窗 E-0122 行 token）。
- **全量未跑（多窗口令 2026-12-05）**。
