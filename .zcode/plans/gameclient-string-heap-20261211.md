# game_client 进 DotA 对局线：运行期串堆迁 core＋玩家名读写对 2026-12-11

## 目标

用户令 2026-12-11「能进 DotA 对局」：`game_client` 世界入口链在 DotA v6.83d 的 `SCRIPT-MAIN` 被「运行期串堆不达桥」沿留面连环卡死（实录①`GetObjectName`：`NativeUnsupported { what: "运行期串堆不达桥：产出串不在字面量表（VM 串模型限——平台沿留）" }`；串桥修复后实录②`GetPlayerName`：`串 getter 链尾调体未逐（e0269 补记八）`）。逐面闭洞至 `main` 完成、世界入局。

## 证据 ID / 资源依赖

纯消费零新证：

- **E-0211 增补R**（RCString intern 族）：内容寻址契约——字面量 id 域（编译器 symref 下标）优先，新内容入堆取 `RUNTIME_STRING_BASE` 起 id，同内容同 id；引擎=进程级 CStringManager 单例 `DAT_6fbb8748` 跨会话共享。本次消费＝把堆宿主从 `VmSession`（会话级）迁 `TickExecCore`（core 级＝进程单例同形），native 返回串与 VM 拼接产物（0x20 臂）同堆同 id 域。
- **E-0328 §3.4**（GetObjectName `0x6f1e34a0→0x6f326ba0` 查键 `"name"`／缺失回退 `"Default string"`）——已落码的查名面不动，本刀只通返回通道。
- **E-0327 A5**（SetPlayerName `0x6f1f6240 → 0x6f051310(player+0x24, name)`）＝玩家名字域 `[player+0x24]` RCString 写侧钉位。
- **E-0269 补记八**（GetPlayerName `0x6f1e3d40`：player 解析门→null→返 0〔EAX 残留直证〕；命中→串 getter 链尾调体未逐）＝null 面＋读侧未逐登记。
- 验证语料＝本机 `testdata/`（DotA v6.83d 在档）。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 实现范围

**串堆迁移（闭「不达桥」沿留）**：

- `tick_exec.rs`：`TickExecCore` 新增 `pub strings: StringHeap`（derive Default 随生）；`literal_strings` 字段注记里「运行期串堆=会话域不达桥」沿留句撤除。
- `stream_vm.rs`：`VmSession` 卸 `strings` 字段（构造点 5 处随减）；`NativeBridge` 新增必选方法 `intern_string(&mut self,&str)->i32`／`runtime_string_text(&self,i32)->Option<String>`；拼接 0x20 臂与 `string_text` 运行期分支改走桥；`StringHeap` 补 `Debug`（core 派生需要）；头部/堆体文档注记同步（宿主=core，进程单例同形）。
- `tick_exec/native.rs`：桥两法在 `TickExecCore` 实现（`self.strings.intern/get`）。
- `tick_exec/runtime.rs`：`TickExecDomain` 卸 `strings` 字段（族1 活核换入/换出舞步随减一元）；`run_core_entry` 卸 strings 参；`string_text` 读 core 堆。
- `tick_exec/boolexpr_eval.rs`：`CoreRealm` 卸 `strings` 字段。
- `world_runtime/ai/drive.rs`：`AiScriptVm` 卸 `strings` 字段（三处构造/解构随减；跨 VM 共享同 id 域＝引擎单例同形）。
- **七族串门双域化**（`text_arg` 添 core 堆读兜底；`string_result`/`out_string` 添堆 intern 兜底，签名 `&TickExecCore`→`&mut`）：`misc_ui_flow_natives`（out_string/text_arg＋math_str 头注）、`cache_hashtable_natives`、`camera_fog_natives`、`doodad_audio_natives`、`player_trig_geom_natives`、`quest_board_natives`、`unit_attrs_natives`。死常量 `STR_RESULT`×4／`STR_OUT_UNREACHABLE`×1 删除；`ht_load_scalar`/`gc_get` 改 `&mut`（借 core 的存量串先取 owned 再 intern）。

**玩家名读写对**：

- `tick_exec.rs`：`player_names: BTreeMap<i32,i32>`（槽→串 id 原样，`map_host.name_id` 同型先例）。
- `tick_exec/native/players.rs`：`GetPlayerName` 拒面改读面（null player→INTEGER 0 维持 e0269 直证；命中→读 `player_names`，缺席=null 串 id 0）；`SetPlayerName` 新臂（写 `player_names`，E-0327 A5；native 无返回值）。

## 验证结果

- `cargo check -p war3 --features render`：Finished 零警告（串堆迁移面；玩家名对在其后落码，随下条整体复核）。
- `cargo test -p war3 --features render --lib script_runtime`：exit 0（后台任务 b0b47dld2）。
- 无头探针（`--headless --map …DotA v6.83d.w3x`）：修复①前 `SCRIPT-MAIN-BLOCKED GetObjectName`；修复①后该站放行（`dota_probe3.log`），下一站现形 `GetPlayerName`（串联实测：串桥有效）。
- 〈待回填〉树愈后 release 复编＋`game_client_entry`／native 族套件＋DotA 探针终态。
- 全量未跑（多窗口令 2026-12-05）。

## 未决项

- **GetPlayerName 读侧链尾调体（6f1ea930/6f1ea4x）仍未逐**：产品按「E-0327 A5 写侧钉位字段＋读写对同域」承载；缺席名（无 SetPlayerName 写入的槽）=null 串 id 0——引擎会话初始化名字链未证。补证走「查库→投 job→登记」循环，消费注记待 REA。
- 其余 native 读串位点（`ai_natives/entry.rs`、`fx_env_natives`、`spell_natives`、`presentation.rs` 等字面量独读点）未双域化——非本刀触及面，DotA 探针迭代中按需逐点补（同型一行兜底）。
- 他窗 `render/lightning_strip` 分件在途致整树瞬时红——本刀验证延后至愈合（构建重试循环挂后台）。
