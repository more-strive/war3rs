# 取证窗 B｜未选英雄时的 HUD 显隐与输入（2026-12-16）

目标：按证据回答「进入 DotA v6.83d 后普通开局为何没看到左上选英雄区、底部疑似过早出现小地图/菜单」，只取证与登记，不改 `crates/`、不改相机/场景/单位、不启动或 attach 原版进程。记录实际入口、阵营/槽位、首个可见世界帧、首个可操作帧，区分单人与 LAN，并把「未取得英雄」与「当前空选」拆开；用户印象只作问题来源，不作原版预期。

依赖与查库：开工读 AGENTS/PROJECT/EVIDENCE/TRACKS/tr-battle/CONVENTIONS/COLLABORATION/evidence/README；核对在途认领，哨兵 `SENTINEL: clean (index == HEAD tree)`，HEAD `48c00bff`；基准哈希 War3.exe `487622df…e0f2`、Game.dll `e04d1716…0c3a`、DotA 地图 `f7bbaad8…2140c`（含 LBVF CHEAT PACK 注释，结论仅限此哈希，未执行/移植作弊逻辑）。复用 E-0328（ShowInterface 四态/CGameUI 显隐体）、E-0209、E-0193、E-0212、E-0216、E-0255、E-0333、E-0335、E-0231；未投新 REA job、未开新桥、未终止共享会话。生效脚本哈希：`scripts\war3map.j` 3169637B `2419cc4a…9933`（顶名 `war3map.j` MISSING，回落命中；全 CRLF 98425 行），War3Patch.mpq 生效 `Scripts\Blizzard.j` 451847B `d290865b…e62c`、common.j 166690B `9cb04da1…ce924`。零桥探针 `evidence/parsers/probe_e0328_dota_opening_hud.py`，摘要 `evidence/summaries/e0328-dota-opening-hud.txt`，工作文件仅落 `.local/dota-opening-hud-ev/`，原版资产不入库。

## 2026-12-16 勘误

E-0328 增补四已更正库存对象、有效选集、LAN 入口及淡入侧小地图写点，补记 E-0238 引擎启动读段的条件隐藏调用。正时长淡入完成站、普通新局的显隐状态及真实小地图层的数据提交仍待核。探针 64/64 PASS，`--check` 双跑同哈希 `3620d925…ce4a0df`，错误地图和摘要不一致的检查均退出 1。下方验证结果中的 59/59 与退出码 5 为原窗口记录。本次勘误后执行 cargo test -p war3 --test evidence_index_format，实际 6 通过、0 失败。全量未跑（多窗口令）。

取证范围与结论见 `docs/evidence/e0328.md` 增补四及摘要。
- 普通无命令路径（config/main/InitCustomTeams/HA1/InitTrig_Map/触发器注册/计时器）无 ShowInterface/EnableUserUI/EnableUserControl/CinematicModeBJ 直接或 BJ 包装调用。地图脚本 ShowInterface/EnableUserUI 各 0 站；EnableUserControl/CinematicModeBJ 仅 C52 两站。
- 唯一静态可达电影模式入口＝聊天 `-ah` → DB2 L29964 `PMI("FF2",AH)` → `ExecuteFunc("FF2")` → FF2 门槛 `TimerGetElapsed(M)∈[15,60]` ∧ `GetTriggerPlayer()==WO` ∧ `IL==false` → C82 → C52。`-mode1/-mode2`（ZB2/ZE2/AH_RegisterCommands）脚本内零注册/零调用（静态死代码，不排除引擎按名调用，未证）。`bj_gameStarted` 0.01s 置真，计时器回调已执行且本地 force 门满足时，C52 的 ShowInterface 正时长参数为 0.5。
- `FUN_6f356480` 体级：flag=0 隐藏聊天条、内部控制关、CMinimap(`[CGameUI+0x3c0]`) `+0x624=0/+0x61c=1`、多个帧 `vt+0xd0`，fadeout 另置 `[+0x180]=1` 并补间，fade≤0 另置 3 且 alpha=0；flag≠0 反向恢复 `[+0x624]=1/+0x61c=1`、内部控制开、补间/显帧，fade≤0 置 4。`FUN_6f34ebd0` 同时写 `[CGameUI+0x1ac]` 与 `[CWorldFrame+0x1c0]=!flag`。CGameUI 各偏移→帧名/业务名映射仍未证。
- config 10 槽（Player(1..5) NIGHTELF、7..11 UNDEAD，全 MAP_CONTROL_USER，10 队，起点同坐标）；main 每槽 `CreateUnit('ncop')` 后 `ClearSelectionForPlayer`+`SelectUnitAddForPlayer` 选中（10 对，93211..93293）。BJ 检查本地玩家，选择 native 检查存活和可选条件，当前只确认选择请求。`InitTrig_Circle_of_Power`/HD1 为静态死代码，不参与开局。h02C 是两间商店的侦察守卫库存，YB2/KV2/L72 函数体未见直接 UI/选择调用。菜单有 LAN 交接，独立 CLI 路径未覆盖该入口。
- 当前程序表现（只作静态/测试钉值，不作原版预期）：`FIRST_FRAME_EMISSION` 四帧 WaitWorld 首帧 12 quad（ConsoleUI 9＋ResourceBar 3；UpperButtonBar 0、CinematicPanel ctor 隐藏 0）；`cine_ui.interface_state/user_control/user_ui` 仅写不读，HUD 每帧 `link.apply→first_frame` 不消费；`apply_cinematic_visibility` 产品路径零调用。`target/debug/game_client.exe --headless` 本机实测 exit 5、stdout/stderr 0 字节（环境性），动态「首帧/可操作帧」未取得，不能据此宣称画面状态。

状态矩阵（原版依据 / 当前程序表现分列，详见档内表）：进入世界＝脚本零 UI native + 发出 ncop 选择请求，产品 12 quad；可操作但空选＝脚本未构造该状态，产品无输入消费；选中酒馆/购买英雄后选中＝脚本 sell 触发器无 UI native，产品无对应 HUD 变化；电影模式进入/退出＝仅 `-ah` 15–60s 窗可达，产品 `apply_cinematic_visibility` 仅测试显式驱动。

未决：①`[CGameUI+0x180]/+0x1ac/+0x1b0/+0x28c` 与 `[CWorldFrame+0x1c0]/+0x1c4` 消费方；②`[+0x3c0]` CMinimap `+0x624/+0x61c` 与 `[+0x3ec/3f0/3e4/3f4/400/41c/424/428/3ac/3a8]` 帧身份；③`FUN_6f392740/6f34e0c0/6f32e050/6f32e080/6f356bf0/6f356900/6f322670/6f322330` 体级（raw 全库 MISSING）；④CinematicPanel 显示触发源（`FUN_6f392740` 是否即过场使能）与 `-mode1/-mode2` 引擎按名调用；⑤首个可操作帧/小地图实时纹理/命令卡按钮的真实提交来源（本机 headless exit 5，需他机或用户配合）；⑥未取得英雄时的地图 UI 文本（PXI/QRI/DisplayTimedTextToForce）是否与 HUD 显隐有关（未见直接调用，未穷尽间接）。

验证结果：`probe_e0328_dota_opening_hud.py` 自检 59/59 PASS，`--write` 摘要 13213B sha256 `b7f5078404552b888db09ce9047961809a08c50e9d7e9299f324c9746e9d4bc4`；`--check` 双跑 `same=True` 同哈希。定向命令 `cargo test -p war3 --test evidence_index_format --test game_hud_e0209 --test game_hud_render_e0209 --test hud_cinepanel_ctorhide_e0193_e0177` 已执行：编译 4m11s 成功，但所有 `target/` 下测试二进制（含 `--list`）及 `target/debug/game_client.exe --version` 在本机均 **exit 5、stdout/stderr 0 字节**，属环境性执行失败，测试输出不可采信、不能记 PASS。改以 Python 按 `evidence_index_format.rs` 纪律静态复核 E-0328 行：7 列字数 `[6,42,4,24,10,77,29]`，开发列单段 24≤45/整格 24≤100，增补列单段 `[3,33,17,21]` 全≤50/整格 77≤160，标题 42≤56、状态枚举、日期格式、链接在档；索引头 339 条＝实际 339 行。全量未跑（多窗口令）。工作树他窗在途件（`crates/war3/src/glue/teamsetup.rs` 等）零触碰零卷入。
