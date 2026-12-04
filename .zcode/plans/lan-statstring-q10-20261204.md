# LAN-STATSTRING-Q10-W 任务记录（2026-12-04）

消费 E-0331 增补一 Q10，修正局域网 GAMEINFO statString 编解码布局，并把房主高级选项接到加入页屏 8（闭 E-0331 消费注记未决 a）。纯消费写码窗：零 REA job、零 War3.exe 启动/attach、零视觉判读；证据空洞登记交取证窗。

## 一、目标与开工核

- 开工核对基线（`testdata/WarcraftIIIFrozenThrone/`）：
  - `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` ＝ EVIDENCE 基准；
  - `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` ＝ EVIDENCE 基准。
- 查库命中（不重证）：E-0331 增补一 Q6/Q8/Q10/Q11＋`evidence/summaries/e0331-mapinfo-layout-stmts.txt`（44/44，sha256 `99a18a3a…1d84`）；E-0325 增补一（W3GS 帧/GameInfoBlock，`e0325-w3gs-lan.txt` 36/36）；E-0321①（默认旗标 `0x648`）；E-0331 消费认领（未决 a＝本窗对象）。

## 二、两条证据相抵处（按 Q10 定谳落码）

| | E-0325 增补一消费注记一（旧产品化读法） | E-0331 增补一 Q10（真字节，胜） |
|---|---|---|
| 速度 | 「首 dword 低 2 位＝速度」（编码端 `(flags & !3) \| speed` 折叠，解码端 `speed = flags & 3`） | `[0] u8 speed`（解码体校验 `<=2`）与 `[1..4] u32 adv_flags LE` **分立顺序读写，之间零位运算**（读侧 `0x6f8427c9..e2`、写侧 `0x6f841bf6..c05` 双向铁证，探针 Q10-2） |
| 后果 | NORMAL(1) 速度局旗标永远含速度位 ⇒ `SetFlags ==0x648` 不可达 ⇒ 屏 8 高级选项恒清空（消费注记未决 a） | NORMAL 局 `[stat+0x34]` 可直接 `==0x648` ⇒ 默认旗标隐藏支可达 |

勘正文本已在 E-0331 增补一（「以本节为准」）；本窗落实协议层勘正并在 `e0325.md` 追加勘误注记（引用定案 E-0331 Q10）。

## 三、证据契约（消费面）

**statString 明文布局**（Q10，`FUN_6f842750` 读／`FUN_6f841bf0` 写，`evidence/summaries/e0331-mapinfo-layout-stmts.txt` §Q10）：

```
[0]     u8   speed（解码体校验 <=2，超限整块失败）
[1..4]  u32  adv_flags（LE；0x648=默认 ⇒ SetFlags 隐藏整板）
[5..6]  u16  map_w → stat+0x38
[7..8]  u16  map_h → stat+0x3a
[9..12] u32  map_crc → stat+0x3c
[13..]  cstr map_path（cap 0x36 含 NUL → stat+0x54）
        cstr creator（cap 0x10 含 NUL → stat+0x8a）
        1B   → stat+0x30（编码端取值未证，见未决①）
        可选 20B SHA-1 → stat+0x40..0x54（缺 ⇒ 清零；尾游标==总长）
```

- `game_type_flags`（`stat+0xa0`，bit `0x200`=存档局）**不取自 statString**：直拷 GameInfoBlock `[+0xb4]`（=外层 GAMEINFO `game_type` 字段，E-0325 增补一布局），前提 `[+0xb0]` slots_total 过 `1..=16` 合法门（`dec eax; cmp eax,0xf; ja`）。
- 掩码层（每 7 明文字节前置 1B 掩码；解码语义＝「把明文 bit0 强制为掩码位」：`dl=al>>1` 起按字节移位、`cl=(al^dl)&1`、`al^=cl`）：产品 `encode_stat_string`/`decode_stat_string` 与该语义双向兼容（密文恒奇、掩码 bit(i+1)=明文 bit0），**不动**。
- case 4（Q8，`0x6f2dbd00`）：体首无条件清空四件（`FUN_6f2b15c0`）→ 取选中（`FUN_6f291ca0`）→ 解码失败即早退保持清空 → 依次填 GameCreatorValue（截断 16B）→ GameSpeedValue（4 键表）→ MapInfoPane（`stat+0xa0 & 0x200` 存档局走存档读图支〔未决 d，不落〕；常图走 `.w3m/.w3x` 后缀门原路径透传）→ `AdvancedOptionsDisplay::SetFlags(stat+0x34)`（`==0x648` 隐藏，Q6）。
- 清选中（idx=-1）不触发 case 4（Q10c：事件 6 唯一站 SelectRow `0<=idx<count 且 notify!=0`）；case 9 删行走清空体——产品面＝清选中只清不填（已落）。

## 四、验收输入/预期（Q10 证据向量）

1. **向量 A（速度 1 × 默认旗标 0x648 共存）**：plain `01 48 06 00 00 80 00 80 00 00 00 00 00 | 61 00 | 54 00 | 00`（speed=1、flags=0x648 LE、128×128、crc=0、"a"、"T"、尾字节；18B）⇒ 编码字面量 `03 01 49 07 01 01 81 01 | 81 81 01 01 01 01 01 61 | 01 01 55 01 01`（21B；手抄首版掩码位错一位〔j=6 应置 bit7〕，独立 Python 实现机械对拍抓出后钉死；Q10 语义独立解码器〔`dl=mask>>1` 逐字节移位＋force bit0〕对该字面量还原明文成功）。编码端输出==字面量；解码端对该字面量还原 `(speed=1, adv_flags=0x648)`。
2. **向量 B（非默认旗标独立）**：speed=2、adv_flags=`0x40` ⇒ 解码 `(2, 0x40)`，`set_flags_text_keys(0x40)` 显示且 `TeamsTogetherValue=YES`。
3. **向量 C（speed 校验）**：明文首字节 7 ⇒ 解码整块失败（`None`）。
4. **向量 D（截断/尾形边界）**：缺尾 1B ⇒ `None`；尾多 1B ⇒ `None`；恰余 20B ⇒ `map_sha1=Some`；80 字节路径编码 ⇒ 还原 53 字节（cap 0x36−1）；creator 16 字节 ⇒ 15 字节（cap 0x10−1）。
5. **向量 E（game_type 来源）**：GAMEINFO `game_type=0x201` 与 statString adv_flags 无关；`entry.game_type & 0x200` 驱动存档局门（常图支被跳过）。
6. **回环（真 socket 双实例）**：房主 `(speed=1, adv_flags=0x648)` 广告 ⇒ 客机发现表读到 `speed==1 ∧ adv_flags==0x648`（旧读法会给出 `0x64A`）；第二房主 `(speed=0, adv_flags=0x608)` ⇒ 读到 `(0, 0x608)`；Join 链不受影响。
7. **屏 8 界面**：默认旗标条目 ⇒ `AdvancedOptionsDisplay` 隐藏；非默认条目 ⇒ 显示且 7 值帧按串表展开；切换房间读到新数据；解码失败条目 ⇒ 四件保持清空。

## 五、修改范围

- `crates/war3/src/glue/w3gs.rs`：`StatStringPlain` 新结构；`build_stat_string_encoded` 改 `(speed, adv_flags, w, h, crc, path, creator)` 按 Q10 布局＋尾 1B；`parse_stat_string_encoded` 顺序读模型（speed≤2 门、creator 后必读 1B、SHA-1 尾门、游标==总长）；掩码层不动；测试向量 A–E。
- `crates/war3/src/menuflow/lan_net.rs`：`DiscoveredLanGame` `game_flags→adv_flags`＋新增 `game_type`/`stat_decoded`；`HostSession` 同名改；`build_game_info_packet` 去速度折叠；poll 解析接新 API；回环测试两根向量。
- `crates/war3/src/menuflow/lan.rs`：`LanGameEntry`＋`adv_flags`/`game_type`/`stat_decoded`；`LanJoinState`＋`adv_display_flags`（默认 `0x648`）。
- `crates/war3/src/menuflow/lan/lmjoin_summary.rs`：case 4 补齐 stat_decoded/slots 门/存档局门/`SetFlags` 填充；文档更新。
- `crates/war3/src/menuflow/runtime.rs`（已核对归属的接口接缝）：屏 8 `adv_flags` 供给 `8 => lan_join…adv_display_flags`（原 `8 => None` 待勘正桩）；`GamesUpdated` 映射补字段。
- `crates/war3/tests/menu_lan_subscreen_e0331.rs`＋`lmjoin_summary.rs` 内测试：条目结构补字段；speed-7 期望按 Q10 改解码失败语义。

## 六、未决项（空洞，交取证窗）

1. **statString 尾 1B（→`stat+0x30`）编码端取值来源**：全部在库探针只转录到 GameInfoBlock 三 cstr 与 Q10a 速度/旗标写序；`0x6f841bf0` 尾段（1B 与 20B SHA-1 装填）未逐句。产品取 `0x00` 显式占位。
2. **解码尾门逐句**（`0x6f84284f..0x6f8428b5`）：SHA-1 在场判定按摘要顺序读模型落地（余 20 读、余 0 清零、余其他失败）；未逐句转录。
3. **存档局支**（`stat+0xa0 & 0x200` 读存档取图路径 `0x6f1bb0f0/0x6f22fb40/0x6f1c62b0`，E-0331 未决 d）：产品跳过常图支、`MapInfoPane` 保持清空，不猜存档读链。
4. **屏 11 入房客机端旗标**（E-0331 消费注记未决 f）：`JoinedLobby` 不带 adv_flags，维持开放。
5. **`glue/sp_meta.rs::encode_w3g_stat_string`（.w3g 回放头 0x10 块）**：明文布局沿用旧 `u32 flags + u8 0` 形——回放头 statString 是否同一布局未取证（E-0214 域，非本窗白名单），登记待取证窗。
6. **房主端 `game_type` 值域**：现值 `1`（创常图）；存档局建房（屏 10 OK）的 game_type 完整构成未取证，管道已通、值域待证。
7. **statString 地图尺寸/CRC 占位**：房主广告仍写 128×128/crc=0（真值供给面沿 `0x3D MAPCHECK` 的 `map_bytes` 通道，statString 侧未接）；尺寸字段不被 case 4 消费，登记。
8. **E-0331 未决①③**（`[pane+0x194]` 位写方、房间列表行装配格式串 `FUN_6f2c5c80`）维持开放。

## 七、验证结果

**聚焦套件（全部实际跑过，本窗改动面）**：
- `cargo test -p war3 --lib w3gs`：**14/14**（含新增 `stat_string_q10_layout_vectors_e0331` 五向量与改写后的 `gameinfo_roundtrip_with_statstring`）；
- `cargo test -p war3 --lib lmjoin_summary`：**1/1**（`t_lmjoin_selection_summary_wired_on_screen8`：默认旗标隐藏→非默认显示填帧→解码失败四件清空→清选中，屏 8 装配态全链）；
- `cargo test -p war3 --lib lan_net`：**3/3**（回环主链 speed=1×0x648 过线断言＋新增 `statstring_speed_and_adv_flags_independent_over_loopback` (0, 0x608) 过线＋退房清列表）；
- `cargo test -p war3 --lib glue::`：**193/193**；`cargo test -p war3 --lib menuflow::`：**56/56**；
- `menu_lan_subscreen_e0331`：**19/19**；`menu_lan_e0325`：**8/8**；`menu_lan_ingame_e0325`：**5/5**；
- 相邻菜单回归：`menu_nav_e0270_e0271` 9/9、`menu_all_screens_seq_e0306` 5/5、`menu_maplist_ui_e0317` 5/5、`menu_skirmish_deep_e0321` 4/4、`game_client_menu` 11/11。
- `cargo check -p war3 --workspace --all-targets`：零错误（早期一轮在他窗 stopmap 在途态报错，其后他窗修正收敛；与本窗文件无关，未触碰）。
- rustfmt：本窗 6 文件全收敛（`cargo fmt --check` 残留仅他窗文件 `game_input.rs`/`hudframes/slot3_events.rs`）；runtime.rs CRLF 保持。

**全量门（共享树混合态，如实记录）**：
- `war3rs.ps1 test`（经 `powershell -NoProfile -ExecutionPolicy Bypass -File` 调用；bash 直调 .ps1 因 BOM 假绿已避）：fail-fast 在首个测试二进制 `evidence_index_format` 中止——**唯一红＝他窗 AIDRIVE-CONT-W 在途（未提交）的 E-0330 增补列单段 96 字超 50**（工作树 `docs/EVIDENCE.md` 他窗增量；本窗提交走 HEAD-blob 通道不含该行，提交态不受影响）。按协作纪律不改他窗文件救编译。
- `cargo test --workspace --no-fail-fast` 补跑全量覆盖面：**146 块 2156 passed / 1 failed**——唯一红＝`evidence_index_format`（他窗 AIDRIVE-CONT-W 在途未提交的 E-0330 增补列单段超字数，归他窗；本窗提交态走 HEAD-blob 不含该行）。`war3rs.ps1 test` fail-fast 中止点同此。
- `war3rs.ps1 build`：**EXIT=0**（release `Finished in 49.25s`；警告均为既有）。

**回环/互通登记**：双实例回环＝本机 headless 真 socket（`menuflow::lan_net::tests` 三测，建房/发现/加入/聊天/种族/开始/退房全链＋旗标双向量）；**原版双机互通未安排**（按项目验收通道另行安排，本窗不宣称）。

## 八、提交号

- 主刀提交：**`ed1e6001ac7080f10ececdaa49a7db0657db9082`**（2026-12-04 13:45，`main`；基点 `199be47c`；`git show --stat` 核对＝恰本窗 11 文件 610+/80−：6 码文件＋EVIDENCE.md blob 通道〔恰 E-0325/E-0331 两行本窗增量，他窗在途 E-0330 行未卷入、工作树仍留〕＋TRACKS/e0325/e0331＋任务记录；提交消息经 `git cat-file` UTF-8 读回核符——控制台 GBK 乱码为显示伪影）。
