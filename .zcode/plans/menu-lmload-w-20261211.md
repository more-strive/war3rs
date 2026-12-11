# LMLOAD-W 菜单线纯消费写码窗（菜单台账 R190，2026-12-11）

- **窗代号**：LMLOAD-W；**E-ID**：E-0338 增补 LMLOAD-EV（LMLOAD-EV 纯取证窗，菜单台账 R188，落库 `800964c2`）＝S1–S8 机械钉值＋①–③ 定谳面＋未决①–⑧；**零新 E-ID、零 REA job**（查库命中即引）、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 worktree。
- **基准身份**：`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`／`Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（动前 `certutil -hashfile` 实跑一致）。
- **开工基点**：HEAD `bb81b57b`。**号位**：任务书预判末节 R188，实读台账末节＝R189（MENU-FOCUS6-W，`67bce204` 落库）＝顺延实取 **R190**（无跳号）。

## 对账结论（先查库，消费即引）

1. `docs/evidence/e0338.md`「增补（LMLOAD-EV 2026-12-11 …）」在档（515–675 行）：①四址填充克隆族＋续臂三体（S1/S2）②屏 1 切入臂核＋LAN 读档局入口直调形＋`return_screen=10` 来源（S3/S4）③产品差距清单五条＋勘正候选三件＋未决①–⑧。**R188 后无消费注记**（末条注记＝R185 LAN-START-W）⇒ 本刀消费面无重复登记。
2. `evidence/summaries/e0338ev4-lmload-ev.txt` 实跑核对：7,862 B／`[PASS]` 110／`[FAIL]` 0／尾行 `断言 110/110 PASS`／sha256 `226a1d8e6923db3d11c1760c1505ce0a57cb3981dc9244749e5e0498b935658c`／纯 LF 131 行（与增补登记同哈希）。
3. 产品现状（读码核对，未改动前）：
   - **屏 11 `(11,0)` 臂**＝`switch_with_audio(1)`＋`loading_request_chain`（E-0338 G2 登记＋布防）＋`LOAD-REQUEST` 行＋**交接门 `filter(|c| c.return_screen != 10)`**（R185 LAN-START-W 落）＋`multi` 支 `host_start_game()`。⇒ 读档源（`return_screen=10`）不交接不终止，用户停在装载屏。
   - **屏 10 `(10,0)` 臂**＝选中存档路径→偏好 `0x41` 玩家名→`open_hosted(…, ret=10)`→`write_global_request(10)`→进屏 11；无存档会话对象／在场门／直调形承载。
   - **`return_screen` 写方**＝`open_hosted` 参数（屏 9→8、屏 8 Join→8、屏 10→10）；`consume_return_screen` 读 `{8,10}` 后重置哨兵 `0x11`。
4. 判定：R185 的 `!= 10` 排除是**产品工程声明**，与 R188 S6 定谳冲突（`FUN_6f2dc570` 本臂 create/load 不分叉）；读档源世界交接＝证据充分可落码，读档局装载全链（`.w3z`→世界）＝证据不足（无产品承载）⇒ 登记不造。

## 消费取舍清单（按证据充分度）

| 面 | 证据 | 取舍 | 落点 |
|---|---|---|---|
| 屏 11 交接门两源放宽（`{8,10}`） | S6 `no-f283320`／`no-eda0-e610`（本臂零填充/零会话生成/零通知＝不分叉）＋S3 直调形＋S4 `DAT_6fb69028=0xa` | **落码（本刀唯一行为面）** | `runtime.rs` `(11,0)` 臂＋`lmload_e0338::start_handoff_allowed/source` |
| 屏 10 入口孪生直调形（`FUN_6f2cd2e0`＝`FUN_6f2cd000` 孪生，差 flags 1/0x200 与会话字段源） | S3 全转录 | 落码（注记＋登记表 `LAN_HOST_ENTRY_FORMS`，零行为） | `runtime.rs` `(10,0)` 臂注记＋`lmload_e0338.rs` |
| 四址填充克隆族（0xF0 步进／81 条／唯一分叉＝送达码 `{3,0x14,0xd,4}`／尾通知 `0x40090064`＋`'LOOP'`） | S1 | 落码登记（产品唯一接线＝Skirmish Play 形 `0x6f2d8970`；三姊妹形登记不接线） | `lmload_e0338.rs` |
| 续臂三体（骨架 202 条／`edx` 常量 `{4,5,0xe}`／存档支 `0x200`＝CSaveGame→联机注册→12 参形→双注册） | S2 | 落码登记（零行为；`edx` 业务名沿留） | `lmload_e0338.rs` |
| `return_screen=10` 来源（`FUN_6f2d4120` kind==1→`DAT_6fb69028=0xa`＋延迟切屏 `0xb`） | S4 | 落码登记＋产品 `consume_return_screen` 对合断言 | `lmload_e0338.rs`＋套件 T4 |
| StartGame 臂门序十步（网络槽门→TeamSetup→阵容 9B 走查→门域→非法弹窗 `(0,0,0,4,0)`／合法支 `vt+0x10c`＋`+0x610` latch＋TeamSetup 清零） | S6/S7 | 落码登记（**零行为**：弹窗串号未取证不造；阵容合法性门产品化沿留） | `lmload_e0338.rs` |
| 存档局支全支（S5：`DAT_6fbe5358`＋名/路径安装＋速度分类） | S5 | **不重复落码**（E-0338 G3 原登记面在档；产品无承载面列入缺席） | — |
| 屏 1 通用切入臂核（SetScreen(1) 两态同体；0x200 随请求 flags） | R188 ② | 不落码（已由 S6 交接门证据覆盖；原注记保留） | — |

## 证据契约（写码前钉）

- **交接门**：`start_handoff_allowed(rs) ⇔ rs ∈ {8,10}`（8＝`LMCreate`/`LMJoin` 源，10＝`LMLoad` 读档源）；其余值非本臂可达态（退房消费后哨兵 `0x11` 已离屏 11）⇒ 零写。来源标签：8→`lan-chatroom-start`、10→`lan-chatroom-start-load`。
- **交接载荷**：`PlayRequest{map_path=大厅/存档选中路径, flags=PLAY_REQUEST_GATE_BIT(0x200)}`＋`adv_flags` 随行；读档源 `0x200`＝原版直调 `flags=0x200` 字面（同值异域：门位／存档局位）。
- **四址族**：相邻入口差 `0xF0`；体 81 条、`ret@[20,29,80]`、成功 `ret 0x24`、被调集 `n=8`；delta 归一唯一分叉下标 69＝尾通知 `mov edx,<送达码>`；送达码＝屏 slot3 case 号。
- **续臂**：三体骨架逐条全等（202 条），唯一差＝四站 `mov edx,{4,5,0xe}`；`0x200` 存档支＝`FUN_6f1bb0f0`→`FUN_6f22fb40`→`FUN_6f283320` 12 参形→`FUN_6f30eda0` 双注册→`FUN_6f1bd940`。
- **LAN 读档入口**：`0x6f2cd2e0`（caller 恰一 `0x6f2d22f0`）→ 直调站 `0x6f2cd3df`（`push 0x200`）、第三实参 `0xc`、会话对象 `[edi+0x168]`、`[+0x400]` 在场门两站（`0x6f2cd38a/0x6f2cd3a3`）、字段域 `{0x3e4,0x379,0x37c,0x404}`、败支槽 `0x12c`；**与四址族地址不重叠**（不经 `FUN_6f2d8880` 族）。
- **StartGame 门序**：`6f30e890`（NONE `0x4e4f4e45`／stride `0x304`／`{+0x278<3,+0x28c}`）→`6f2821e0`→`6f287280`→`6f2820b0`→`6f090b00`（串 0x200）→`6f29e8f0(0,0,0,4,0)`→`6f30d5c0`（`+0x610` latch→`0x6f83fa30`）→`6f286d40/6f286d60`→`6f771125`；阵容 9 字节步长、`[+2]==2` 占用、`[+4]` 队伍、`0xc` 裁判；**零 `6f283320`/`6f30eda0`/`6f30e610`**。

## 实现范围（触及件）

1. **新** `crates/war3/src/menuflow/lmload_e0338.rs`（382 行，纯 LF）：档头证据契约＋S1 四址族（`LoadRequestFillSite` 表＋体形常量）＋S2 续臂三体（`ContinuationArm` 表＋五被调）＋S3 直调形（`LanHostEntryForm` 孪生对表＋地址/字段常量）＋S4 来源常量＋S6 门序十步（`StartGameGateStep` 表＋数值常量）＋产品对合（`PRODUCT_WIRED_FILL_VA`／未接线三址／`start_handoff_allowed`／`start_handoff_source`）＋内部 2 测。
2. **改** `crates/war3/src/menuflow.rs`（2827→2830 行，CRLF 守恒）：`pub mod lmload_e0338;` 声明＋两行注记。
3. **改** `crates/war3/src/menuflow/runtime.rs`（5543→5565 行，CRLF 守恒，零 rustfmt 重写）：`(10,0)` 臂孪生直调形注记；`(11,0)` 臂交接门放宽＋注释改写（含勘正候选① 产品侧改读）＋来源标签行。
4. **改** `crates/war3/src/menuflow/lan.rs`（2773→2825 行，纯 LF）：新 `e2e_t8_lmload_source_start_game_hands_off`（真点击链 8 LoadButton→10 OK→11 StartGame）。
5. **新** `crates/war3/tests/menu_lmload_e0338.rs`（393 行，纯 LF）：T1–T5（摘要身份／四址族／续臂／直调形＋S4／门序＋交接门）。
6. **改** `docs/evidence/e0338.md`（675→703 loneLF，纯 LF 追加）：消费注记（LMLOAD-W）。
7. **新** `.zcode/plans/menu-lmload-w-20261211.md`（本件）＋台账 R190 节。

## 验证结果（定向；**全量未跑（多窗口令 2026-12-05）**）

| 门 | 命令/通道 | 实际输出 |
|---|---|---|
| 新套件 | `.local/run_test_temp.sh menu_lmload_e0338` | `5 passed; 0 failed`（EXIT=0） |
| lib menuflow 过滤 | `--lib` 复制到 TEMP 执行 `menuflow::` | `141 passed; 0 failed; 965 filtered out`（EXIT=0） |
| 同域 `menu_lan_e0325` | 同上通道 | `8 passed; 0 failed` |
| 同域 `menu_lan_ingame_e0325` | 同上 | `5 passed; 0 failed` |
| 同域 `menu_lan_subscreen_e0331` | 同上 | `19 passed; 0 failed` |
| 同域 `menu_lmcreate_widgets_e0325` | 同上 | `7 passed; 0 failed` |
| 同域 `loadchain_e0338` | 同上 | `10 passed; 0 failed` |
| 编译 | `cargo check -p war3 --features render,fontraster --lib --bin menu_preview` | `EXIT=0`（1 告警＝HEAD 基线 `prmaps_patrol.rs:257 erefs`，零本窗新警） |
| 格式 | `rustfmt --check`（三件纯 LF） | 幂等 RECHECK=0；CRLF 件 LF 副本 `rustfmt --check` 零 diff（未重写盘面） |
| 行尾 | 盘面计数 | `runtime.rs` CRLF 5565／LF 5565；`menuflow.rs` 2830／2830；`lan.rs` CR=0；新件二纯 LF |

**红转绿实证**：临时把交接门还原为 R185 的 `filter(|c| c.return_screen != 10)` → `e2e_t8` panic「读档源 StartGame 应登记世界交接」；恢复新门即绿（产品码零回改，测试钉值未动）。

**班中实录（自检红先核自己钉值）**：①`e2e_t8` 首跑用单存档条目 → 屏 10 OK 弹 `NETERROR_NOSAVEDGAMESELECTED`：入场懒装载 `load_mode_root(…, true)` 只在 `count>1` 自动选下标 1（E-0320 C2，`e2e_t4` 同前提），改两条目即绿；②新套件首编 `error: invalid format string`＝断言文案含 `{4,5,0xe}`（rust 视作格式参数）→ 改 `4/5/0xe`；③e2e 编号撞既有 `e2e_t7_lmjoin_caret_blinks_through_case_timer_pump` → 改 `t8`。

## 缺席面（登记不猜）

1. **读档局装载全链（`.w3z` 存档→世界相位）未建模**：存档会话对象字段域（`DAT_6fbe5358` `+0x3e4/+0x379/+0x37c/+0x404/+0x430/+0x400`）、存档名安装 `FUN_6f1bfba0`、路径安装 `FUN_6f051310`×2 无产品承载（E-0338 增补 ③ 产品差距 1–3 原样）。交接后世界相位对存档路径按地图装载链分流（`classify`→`w3i`）**显式失败**，不静默补默认行为。
2. **`FUN_6f2c5980`（LMLoad 存档装载准备）体未取**＝新洞，角色不猜（S3 只钉 call 站在体）。
3. **StartGame 阵容合法性门未产品化**：非法支弹窗串号（取串 `0x200`）与文案未取证，仅门序登记。
4. **`FUN_6f283320` 12 参形逐参语义名／续臂 `edx` 常量业务名／`TeamSetup +0x34/+0x38` 语义名**＝未取证域，按地址登记。

## 沿留移交

- 读档局装载全链产品建模（存档会话对象／存档名安装／`.w3z` 世界装载）＝下一窗入口。
- `FUN_6f2c5980` 体级；`FUN_6f283320` 12 参形逐参名；续臂 `edx {4,5,0xe}` 业务名。
- StartGame 阵容合法性门产品化（弹窗串号取证后）＋客机（`joined` 非房主）StartGame 行为门（E-0325 域）。
- 五新站（`0x6f2998f0/0x6f2d4740/0x6f2d68b0/0x6f28c6e0/0x6f392990`）体级与 `0x6f83fa30`／`FUN_6f83fa50`／`FUN_6f84ed30` 三址关系（E-0338 未决⑤⑦原样）。
- 勘正候选② （E-0126 事实⑦「全等」→骨架全等＋四站 edx 差）／③（`FUN_6f2dc570` 1475B＝伪码字符数）归属窗裁。

## 文件域与避让

- 触及＝`crates/war3/src/menuflow/{runtime.rs,menuflow.rs,lan.rs,lmload_e0338.rs}`＋`crates/war3/tests/menu_lmload_e0338.rs`＋`docs/evidence/e0338.md`＋台账＋本记录。
- 零触碰＝render/atlas 系与 fdf/font fields 系（用户窗在途 M）、render/lightning（SPLAT-STRIP-W5）、world_events/tick/world_sim_sub（WSIM-W2）、glue/campaign（CAMPAIGN-W）、`evidence/` 证据档、dist/.local 入仓面、`menu_resolution_*`、两份 loadchain-accept 任务记录、menu-lobby-textx 任务记录；他窗在途件（cornerseq/maplist/render editbox/e0339 系）零卷入。
- `EVIDENCE.md`／`TRACKS.md`／`tr-glue.md` 不在本窗文件域（索引 token 与轨道前沿行归收班窗，R189 先例）；`evidence_index_format` 未跑＝索引表未动。
- 零 REA job、零运行期探针、零视觉判读、零本机 War3.exe 启动/attach、未建 worktree。
