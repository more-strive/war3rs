# E2-W 写码窗任务记录：E-0313 昼夜/天空・天气/闪电/特效・图像/贴花/漂浮文字消费刀（E1–E6，2026-12-02）

- **窗口身份**：E2-W（纯消费写码窗；零 REA job、零 War3.exe 启动/attach）
- **开工基线**：`0ba1823d`（T2-W 提交推送后最新 `origin/main`）
- **目标二进制（复核一致）**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- **消费证据 ID**：**E-0313**（`docs/evidence/e0313.md` 契约 E1–E6；battle 台账 R52 交出）；查库引用 E-0211（71+2 native 入口）、E-0248（`CGameState` 格 2）、E-0250（`world_runtime::softfloat` 截断软浮点）、E-0130/E-0229（四档 MPQ 覆盖序＋SLK 解析器）。
- **摘要与探针 SHA-256 依赖**：
  - `evidence/summaries/e0313-fx-env-static.txt`（LF sha256 `910cbad652ec96638fe30e71048f154ead258493be080132dedc442b4a366835`，16/16 PASS）
  - `evidence/summaries/e0313-fx-env-emu.txt`（LF sha256 `1483ba5a8c2e05aa883f151534a1256e58c7f417b6445ef817652ab574a5aa1b`，90/90 PASS）
  - `evidence/parsers/probe_e0313_fx_env_static.py`（LF sha256 `d6f23e0b8d3b433d84f1a159df7d351225f6b8e9a86eeea038e99ff3532ae954`）
  - `evidence/parsers/probe_e0313_fx_env_emu.py`（LF sha256 `340196c94f775e569ad43702def9096a66600ac6d6edf1537ee57008f6aaadb9`）
- **四档 MPQ 生效资源依赖（经 `objdb::EffectChain` 装载）**：
  - `Units\MiscData.txt`（`War3Patch.mpq`，2248 B，`430bbacfba248704…`：`DayLength=480`/`Dawn=6`/`Dusk=18`/`DayHours=24`/`EffectDeathTime=5`）
  - `Splats\LightningData.slk`（`War3x.mpq`，3539 B，`5583399165cde950…`，14 列×15 行，读 13 列）
  - `TerrainArt\Weather.slk`（`War3x.mpq`，13095 B，`9102c66f3693e415…`，46 列×21 行，读 `effectID`+44 列）
  - `Splats\UberSplatData.slk`（`War3Patch.mpq`，17926 B，`eb54ec7249ee6885…`，24 列×53 行，读 22 列）

## 证据契约与验收输入／预期（先于行为码落笔）

- **E1 昼夜时钟与天空**（`fx_env/daynight.rs`；5 native）：
  - `DayNightConstants` 实读 `Units\MiscData.txt` `[Misc]` 五键（缺省同盘面 `480/6/18/24/5`）；
  - `GetTimeOfDayScale`（`clamp(base+vel*eval, lo, hi)`）/ `SetTimeOfDayScale`（差报；仅 `flags==0` 重挂）；
  - `SuspendTimeOfDay(true/false)`（bit0 置/清；释放推进器令牌按引用计数决定析构；清位后 `flags==0` 每次都重挂，余位非零如 `5→4` 不重挂）；
  - `rearm_clock`（`FUN_6f26df90`）：门①/门②独立；软浮点 `rate = soft_div(soft_mul(scale, DayHours), DayLength)` 精确命中 A3 全部 12 组位型（含 `scale=0.1 → 0x3ba3d70a`、`3/12/600 → 0x3d75c290`、`1/24/1440 → 0x3c888888`）；
  - 事件分派 `dispatch_event` 19 键跳表（`0x80262` 回卷 0.0 差报、`0x80263` 昼夜分类 `FUN_6f266020`：`eps=0x3c23d70a` 软浮点加减 `Dawn±eps`/`Dusk±eps`，16 组向量全等并发 `0x80264`/`0x80265`）；
  - `SetDayNightModels`（光照域 `[+0x338]/[+0x33c]` 惰建复用、空串跳过该槽）vs `SetSkyModel`（入口判空、非空先 release 再重建、null 释放清零；CGameUI 空则零动作）。
- **E2 闪电**（`fx_env/lightning.rs`；10 native + `LightningData.slk`）：
  - 13 列 SLK 读入器：`Dir=""` 仍拼 `"\" + file`；`file` 缺失不装纹理但 `valid=true`；SLK 无此行返句柄 0；
  - 句柄=`idx + 1`（0=空）；`AddLightning` 先取终点 `(x2,y2)` 再取起点 `(x1,y1)` 地面高；`checkVisibility=true` 先测起点后测终点、两测皆 0 返 0 不建/不移；
  - 无钳制颜色打包 `cvttss2si(c * 255.0f) & 0xff`（B1 全部 9 组向量逐 dword 命中，含 `1.5/2/-0.5/-1 → 0x017efe81`、`nan/inf`）；`GetLightningColorA/R/G/B` 走 `soft_div(int_to_f32(byte), 255.0f)`（B2 全部 7 组×4=28 位型 0 ULP 全等）；
  - `DestroyLightning` 双销别名怪癖精确复刻（连销两次压入重复索引→后两次 Add 拿到同一句柄 `ha == hb`）。
- **E3 特效与技能特效**（`fx_env/effect.rs`；13 native）：
  - `AddSpecialEffect/Loc` 地面高、`path=null` 不设门照建、域门三失败返 null；
  - `AddSpecialEffectTarget` 空格切段 `attach`（空串/0 段返 null，非空追加部件附加名表）；
  - `effecttype` 6+1 跳表（`1..=6` 各臂，`0` 与 `>=7` 走缺省臂）；名称变体 `AddSpellEffect/Loc`/`GetAbilityEffect` 对码 0 设门返 null，**`AddSpellEffectTarget` 门比较 −1 故未知名以码 0 进入取值臂**；
  - `DestroyEffect` 句柄门（`h==0 || h<0x100000`）与三分支（8 组 `(dur, hostDead)` 矩阵：立即销毁 / `dur` 旗 1 / `EffectDeathTime` 旗 0）＋Fogged 宿主通知链（`(-1,-1)` 跳过、`(x,-1)` 仍取、域门失败跳过）。
- **E4 天气**（`fx_env/weather.rs`；3 native + `Weather.slk`）：
  - `rect=null` 返 null 且不惰建管理器；首次有效调用惰建 512 格网（列主序 `col * rows + row`）；
  - 句柄=最小未用非负整数（**首条为 0**）；`effectId` 字节翻转（`'RLai' 0x526c6169 → 0x69616c52`）；坐标钳制不改退化序（`(0,0,1024,512)→[38,39,47,48,56,57]`、全越界 117 格、退化 0 格）；
  - `EnableWeatherEffect` 同旗去重、总开关∧旗 决定音区回调有效旗（`AmbientSound` 空或 `"-"` 不调）；`RemoveWeatherEffect` 末条覆盖删槽；未知/已删句柄记 `WESTRING_WARNING_BADWEATHEREFFECT: <h>`。
- **E5 图像与地面贴花**（`fx_env/image_splat.rs`；17 native + `UberSplatData.slk`）：
  - 图像 0xa0 池（无上限、首次 `bit0==0` 复用、`sizeZ/originZ` 丢弃、细分 `2 - trunc(size * -0.0078125)` 命中 `512/128/100 → 6/3/2`、`imageType==0` 拼 `"ReplaceableTextures\\Shadows\\" + file`、装载失败返 `-1` 槽立复用、各 setter 位域与脏位精确命中）；
  - **U-5 显式安全口径**：产品侧在安全 Rust 中对图像句柄执行**边界检查（`<0 || >=len` 静默忽略，禁止越界内存写）**，并对 `SetImageAboveWater(h, flag)` 提供双口——JASS 桥默认将第 3 槽 `use_water_alpha` 置 `false`（消栈残留 UB），底层 `set_image_above_water_raw(h, flag, slot3_alpha)` 暴露显式第 3 参以供位级对拍 D1 全部 4 组向量 `[0x6b, 0x26b, 0x46b, 0x66b]`；
  - 贴花 0x50 池（`UberSplatData.slk` 22 列、LIFO 无上限、内建 `imageType=4` 图像槽、tick=`trunc(v*256.0)`、`noBirthTime`/`forcePaused` 标志组合、纹理失败回收槽返 `-1`、`ResetUbersplat`/`FinishUbersplat` 颜色插值与第二段色差重算、双销别名怪癖）。
- **E6 漂浮文字**（`fx_env/texttag.rs`；13 native）：
  - 内嵌池硬上限 **100**、LIFO 分配序 **`99 → 0`**、满池再建返 `0`；
  - 记录初值（`lifespan=100.0, fadepoint=90.0, color=0xffffffff, alpha_aux=0xff, has_frame=false, flags=0x9`）；
  - 全部 11 个 setter（`Age/Fadepoint/Lifespan/Color` 不改 `+0x28`/`Velocity`/`Permanent` bit3/`Suspended` bit1/`Visibility` bit2=`!flag`/`Pos` 叠加地面高/`PosUnit` 叠加单位坐标+飞行高+height/`Text` 重建帧）；
  - `DestroyTextTag` 双销拦截安全（bit4 `0x10` 阻止重复入空闲表、仅 1 项且复用同槽）。

## 实现范围

1. 新增 `crates/war3/src/world_runtime/fx_env/{mod,daynight,lightning,effect,weather,image_splat,texttag}.rs`
2. 新增 `crates/war3/src/script_runtime/fx_env_natives.rs`（61 名 E1–E6 主目标全入桥；保留 `ConvertEffectType` 既有恒等臂并同步 `SetDayNightModels` 既有 `presentation` 兼容面；10 名 `Save/Load*Handle` 严格留给 E-0319 `CHashtable` 消费窗不越界）
3. 最小接线 `crates/war3/src/world_runtime.rs`、`crates/war3/src/script_runtime.rs`、`crates/war3/src/script_runtime/tick_exec.rs`
4. 新增验收套件 `crates/war3/tests/battle_fx_env_e0313.rs`（覆盖四份证据 SHA-256、四份 MPQ 真档装载、A1–A6 / B1–B9 / C1–C2 / D1–D3 / §S 软浮点 90 组向量对拍与 61 名 JASS 桥全覆）并同步 `tests/native_coverage_audit_e0211.rs`
5. 文档同步：`docs/evidence/e0313.md`（消费注记一）、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/matrix.md`、`.zcode/plans/battle-parity-ledger.md`（R58）

## 边界与未决项

- **U-1..U-7**：沿用 `docs/evidence/e0313.md`（`CWeatherEmitter` 粒子、闪电段噪声几何、贴花逐帧推进/TextTag 逐帧老化、MDX 死亡动画时长真源、光照域装载回调、TextTag UI 帧排版归渲染/后续取证窗；U-5 安全口径已如上显式定案）。
- **10 名 `Save/Load*Handle`**：归属 E-0319 契约 H4/H5，本窗不越界实现。

## 验证结果（2026-12-02 实测）

- `cargo test --workspace --test battle_fx_env_e0313`：**8/8 passed**（`f0_evidence_pins_and_mpq_resources`、`e1_daynight_scale_suspend_rate_dispatch_models`、`e2_lightning_color_handles_order_slk`、`e3_effects_jump_table_name_gates_destroy`、`fx_env_e0313::e4_weather_grid_clamp_enable_sound_remove_reuse`、`fx_env_e0313::e5_image_and_ubersplat_pools_and_u5_policy`、`fx_env_e0313::e6_texttag_pool_100_and_safe_double_destroy`、`e7_jass_bridge_61_natives_end_to_end`）
- `cargo test --workspace --test native_coverage_audit_e0211`：**7/7 passed**（新增 `fx_env_family_armed_61` 锁、更新 `spell_ability_family_armed_25`；全表 `1291` 有臂 `470`〔`ArmedOk=404, ArmedReject=66`〕，`common.j` `1160` 有臂 `470` / `TableUnsupported=690`；`昼夜/天空` 5/5、`天气/闪电/特效` 18/18、`图像` 10/10 全清零，`技能/能力` 25/32，`对话/文本` 26/40，`战争迷雾/可见性` 5/29）
- `cargo test --workspace --test jass_tick_exec_e0211_e0231`：**18/18 passed**
- `cargo test --workspace --test battle_terrain_widget_e0314`：**7/7 passed**
- `cargo test --workspace --test battle_spell_e0310`：**8/8 passed**
- `cargo test --workspace --test evidence_index_format`：**5/5 passed**
- `cargo check --workspace --all-targets`：**EXIT=0**（本窗新增模块零 warning）
- `rustfmt --edition 2021`：全部触及 Rust 文件零 diff，全 LF 行尾。
- 临时目录 `.local/e2w` 已清理。
