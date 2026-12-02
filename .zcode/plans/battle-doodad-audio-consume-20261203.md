# D2-W 写码窗任务记录：E-0324 可破坏物/装饰物/可跟踪物 33 ＋ 声音/音乐 33/37（＋跨族 4）消费刀（D1–D5，2026-12-03）

- **窗口身份**：D2-W（对局线纯消费写码窗；接力 C2-W `58905b1c`；零 REA job、零 War3.exe 启动/attach、零新取证）
- **开工基线**：`git fetch origin` 后 `HEAD == origin/main == e4a2e1e7`（已含 C2-W `58905b1c` R66、M22-W `0bb441c2` 第 96 轮、W19-W `e4a2e1e7` w44 第 18 轮；满足 `≥ 0bb441c2`）。
- **台账轮号**：**R69**（提交前最新 `HEAD == origin/main == 8e18e182` 已含 R67 A1-EV 与 R68 B11-EV，本窗按先提交保号纪律顺延 R69）。
- **目标二进制（sha256sum 实测一致）**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe` `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- **消费证据 ID**：**E-0324**（`docs/evidence/e0324.md` 契约 D1–D5；battle 台账 R60 交出）。查库引用不重证：E-0211（`NATIVE_TABLE` 1291 与 `family()`）、E-0229（`DestructableData.slk`/`Doodads.slk`）、E-0279/E-0280/E-0283（SoundInfo 五表、变体选择器与音频旗标）、E-0292（`CAgent` 与 `vt+0x5c` 销毁尾）、E-0314（`CDestructable::SetLife` `0.4f+0.001f` 致死门）。
- **在档摘要与探针 SHA-256 依赖（纯 LF，sha256sum 实测与 e0324.md 一致）**：
  - `evidence/summaries/e0324-doodad-audio-static.txt`：`169ed4fd1fa8019028598d88b89095083abcdfff695faeabc6d90d8887e6db9a`（142/142 PASS）
  - `evidence/summaries/e0324-doodad-audio-emu.txt`：`39dc4c2ba59dfa996f14723ec63aa55fe082c358af34015f8e5454ad46f1327a`（Q2=40 ＋ Q3=45 ＝ 85/85 PASS）
  - `evidence/parsers/probe_e0324_doodad_audio_static.py`：`d76a72d0c10dff8e25061eebccf099aaef6aa0d2654c1b6fef95fd22e210a26e`
  - `evidence/parsers/probe_e0324_doodad_audio_emu.py`：`cf75bece79d5e5dce110f4f131eb471069b497abf62981f295148cf217e483cd`
- **ROSTER_SHA1 钉死（`"{name}|0x{va:08x}|{sig}"` 换行拼接 sha1）**：
  - `doodad_33`：`d19d437c9c320db8eac25a1a9d42ae3d06e48d76`
  - `audio_33_common`：`7badfadeb33a586b62c2935e9e1ab4295d63dff1`
  - `audio_37_full`：`2660e0b17ff59e90891dd25c2b6d199867b96ff0`
  - `cross_extras_4`：`53396cc70dffa62482d010604753cc47de2cf9ba`
  - `combined_66_common`：`9831d00b3d754acc6447514ab53cd2e6e1f35caf`
  - `combined_70_full`：`c175425cb34e744d1cf4c5708e1deef35335b8cd`
- **并行避让（零触碰）**：`menuflow/`、`glue/`、`fdf/`、`prefs/`、`render/`、`harness/`、`menu-parity-ledger.md`、`worldrender-parity-ledger.md`、`docs/evidence/e0213.md`（未提交残改）、A1-EV 在途（`e0257.md`/`e0258.md`/`battle-attack-gather-ev-20261203.md`/`probe_e0257_e0258_*`/`e0257-e0258-*`）、W19-W/B11-EV 证据档（`e0235`/`e0300`/`e0326`/`e0309`/`e0311`）。

## 证据契约与验收输入／预期（先于行为码落笔）

- **D1｜可破坏物生命周期与属性核（21 native）**：
  - `Create{,Dead}Destructable{,Z}`：度转弧走 `world_runtime::softfloat::soft_mul(deg, f32::from_bits(0x3c8efa35))`（Q2-A1..A6）；SLK 表若 `fixedRot >= 0.0f` 则覆写 `face`（同乘 π/180）；`scale` 硬钳 `[0.1f, 10.0f]`；`variation` 按无符号 `min(var as u32, num_var.saturating_sub(1))` 夹取（负值回绕至最大变体）；非 Z 版按半径 `|r| < 0.001f -> tier -2` 否则 `min(trunc(r * 0.0078125f), 3)`（Q2-B1..B5）交采样回调；`CreateDead*` 初血 `0.0f`，活创取 SLK `max_life`（无表缺省 100.0f）；`isDead = 0.0f >= life`；死态播动画 `1`（Death）、活态播 `4`（Stand）。
  - `GetDestructableLife`：先查 `is_dead()`（`0.0f >= life`），**死态强制返 `0.0f`**（Q2-C3：`-5.0f → 0.0f`）；null 返 `0.0f`。
  - `KillDestructable`：`SetLife(0.0f)`（Q2-D7）；`RemoveDestructable`：标记 `removed`（`vt+0x5c`），此后句柄解析失败。
  - `DestructableRestoreLife(d, req, birth)`：活态直接 no-op（Q2-D1）；死态若 `|0.0f - req| < 0.001f` 恢复 `max_life`，否则 `max(req, 0.5f)`（Q2-D2..D6）；`birth != 0` 播 `0`（Birth）并排队 `4`（Stand），`birth == 0` 直播 `4`。
  - `SetDestructableMaxLife(d, new_max)`：`delta = new_max - old_max` 为 `0.0f` 早退（Q2-E4）；否则按 `life / old_max` 缩放并夹下限 `is_dead ? 0.0f : 1.0f`（Q2-E1..E3）。
  - `ShowDestructable`（`+0x20 bit0` hidden，Q2-C1）、`Set/IsDestructableInvulnerable`（`+0x20 bit3`，Q2-C2）、`Set/GetDestructableOccluderHeight`（`+0x40`＋刷新计数，Q2-C5/C6）、`SetDestructableAnimation`（mode=0）／`QueueDestructableAnimation`（mode=2，空白分词）、`SetDestructableAnimationSpeed`（`+0x5c`，Q2-C7）、`GetDestructableTypeId/X/Y/Name`（SLK 缓存名）。
- **D2｜枚举/事件/命令/集结点＋装饰物与可跟踪物（12 ＋ 2 已落对齐）**：
  - `EnumDestructablesInRect`：筛选矩形内未销毁可破坏物，支持过滤槽 9（`GetFilterDestructable`）与枚举槽 12（`GetEnumDestructable`）的嵌套压弹栈与枚举计划记录；`GetTriggerDestructable` 校验句柄存活（已移除返 0，Q2-G5）；`GetOrderTargetDestructable` 限事件 `0x80228`/`0x8024d` 且过可破坏物存活门；`GetUnitRallyDestructable` 读单位集结可破坏物槽（存活门）。
  - `SetDoodadAnimation` / `SetDoodadAnimationRect`：对 `doodadID` 先做 `u32::swap_bytes`（`bswap32`）比对记录 `type_id_swapped`（`-1` 通配）；圆形版严格 `d^2 < r^2`、`nearestOnly` 按 `d^2` 排序截断为 1；`CDoodad_SetAnim` 不区分大小写识别 `"soundon"`/`"soundoff"`/`"show"`（清 bit27）/`"hide"`（置 bit27），普通动画写动画槽＋状态 `animRandom ? 7 : 5`＋5 字节前缀 `"death"` 关音（非 `"death"` 开音，Q2-F1..F6）。
  - `CreateTrackable`（`'+trk'` `0x2b74726b`，存 model/x/y/facing）与 `GetTriggeringTrackable`（严格检查 `(event_id - 7) <= 1` 即 `7`/`8` 对应 `0x80207`/`0x80208`，Q2-G1..G4）。
- **D3｜声音对象 `CSound`/`CSoundInternal` 与属性/独占门（含 SLK→Miles、衰减与音高怪癖）**：
  - 与 `tick_exec.rs` 既有 8 名（`CreateMIDISound`/`CreateSoundFromLabel`/`StartSound`/`StopSound`/`KillSoundWhenDone`/`NewSoundEnvironment`/`SetMapMusic`/`ConvertSoundType`）共用 `SOUND_HANDLE_BASE` 分配序与镜像同步，保持既有 `jass_tick_exec_e0211_e0231` 零回退。
  - `SndDef` 默认值（Q3-A1：`vol=127, pitch=1.0, pitchVar=0.0, prio=100, ch=0, flags=0, min=1000, max=10000, cut=1000, cutSq=1e6, coneIn=0, coneOut=0, coneVol=127, lastVar=-1`）；`Snd_FadeRates` 无符号 `max(u32(r), 1)`（Q3-A2..A5）；`Snd_FlagsConvert` 11 位映射（Q3-B1..B7）；四大创建入口旗标分派（Q3-C1..C7：`CreateSound` 独占 `own=1`、`CreateSoundFromLabel` 共享 `own=0`、`CreateSoundFilenameWithLabel` 非空标签 `0x1001/0x1101` 独占、空标签回落 `CreateSoundFromLabel`）。
  - 独占门 `[+0x13c]`：`SetSoundChannel`（`u32(ch) <= 15 && own`）、`SetSoundDistanceCutoff`（写 `cutoff`＋`cutoff^2`）、`SetSoundDistances`（`dirty |= 1`, `min/max`）、`SetSoundConeAngles`、`SetSoundParamsFromLabel`（保留 `WANT3D bit0`）均检 `own != 0`（Q3-D1..D7）。
  - `SetSoundPosition`/`SetSoundConeOrientation`/`SetSoundVelocity` 分别置 `dirty` `bit1`/`bit4`/`bit2`，**`SetSoundPosition` 额外解绑 `[+0x134]` 附加单位**（引用计数减 1 并清零，Q3-D8）；`AttachSoundToUnit` 校验存活单位并挂接。
  - 音量与音高：`VolClampOrMap` 线性直返/曲线无符号夹 127（Q3-E1）；`SndChan_SetVol` 总开关×音量组×3D 系数×`trunc(100.0 / 1.5^(d/min - 1.0))` 衰减（Q3-E5：`128*0.5*44/100 = 28`）；`SndChan_SetPitch` 下限 `0.001f` ＋ **`0.0f`/`1.0f` 早退 no-op 原版怪癖** ＋ 重复值缓存（Q3-E6..E8）；`SndDef_CalcPitch` `RANDOMPITCH(0x1000)` 对称扰动（Q3-E9..E10）；`Set/GetSoundDuration` `bit0`/`bit1` 缓存状态机（Q3-F1）；`GetSoundFileDuration`/`GetSoundIsLoading`/`GetSoundIsPlaying`/`SetSoundPlayPosition`。
- **D4｜堆叠环境音与音乐曲目栈**：
  - `RegisterStackedSound`/`UnregisterStackedSound` ＋ 全表 4 名非 `common.j` 堆叠音原语 `ClearStackedSound`/`ClearStackedSoundRect`/`SetStackedSound`/`SetStackedSoundRect`。
  - `ClearMapMusic`（清曲目表＋`idx = -1`＋`buf0 = 0`，Q3-F2）、`PlayMusic`/`PlayMusicEx`（`'%s_V%d'` + `';'` 分曲）、`PlayThematicMusic`/`PlayThematicMusicEx`（`flags = 0x21` 淡出常规音乐）、`EndThematicMusic`（停主题音并回落 `ResumeMusic(1)`）、`ResumeMusic`/`StopMusic`/`SetMusicVolume`（无符号夹 127，Q3-E2..E4）、`SetMusicPlayPosition`/`SetThematicMusicPlayPosition`。
- **D5｜跨族 4 名与脚本等待**：
  - `VolumeGroupSetVolume`（8 组 `0..7` 启动 `1000ms` 线性淡变，Q3-F3）、`VolumeGroupReset`（仅对 `cur != 1.0f || active` 组启动 `1000ms` 复位至 `1.0f`，Q3-F4）。
  - `GetAbilitySound` / `GetAbilitySoundById`（`soundType == 1` 读 `effectSoundLooped`，其余读 `effectSound`，Q3-F5..F7）。
  - `TriggerWaitForSound`（写当前脚本等待帧 `state = 1, sound, offset_f32`，Q3-F8）。

## 残余未决项（沿用 E-0324 U1–U4，不猜测）

- **U1**：非线性音量曲线 128 项表（`0x6fbe3810`）为 BSS 运期初始化；模型支持显式注入 128 项表，默认提供线性模式与单位恒等查表。
- **U2**：`Destructable` 寻路脚印位图写入（`0x6f632a70`）与视野遮挡树增量重算（`0x6f233bc0`）留事件/计数钩子，不猜测格掩码。
- **U3**：`GetSoundFileDuration`（`0x6f1449c0`）文件头解码留元数据表注入面，缺省 0ms。
- **U4**：`CTrackable` 射线拾取留事件注入接口，headless 经测试驱动 `0x80207`/`0x80208` 闭环。

## 实现范围

1. 新增 `crates/war3/src/world_runtime/doodad_audio/{mod,destructable,doodad_trackable,sound,music_volume}.rs`
2. 新增 `crates/war3/src/script_runtime/doodad_audio_natives.rs`；最小接线 `world_runtime.rs`、`script_runtime.rs`、`script_runtime/tick_exec.rs`、`script_runtime/cache_hashtable_natives.rs`（`CoreLiveness` 增补可破坏物/可跟踪物/声音句柄识别）
3. 新增验收套件 `crates/war3/tests/battle_doodad_audio_e0324.rs`（必要时配子模块 `tests/doodad_audio_e0324/`）；同步 `crates/war3/tests/native_coverage_audit_e0211.rs` 新增 E-0324 族锁
4. 同步文档：`docs/evidence/e0324.md`（消费认领＋注记一）、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/matrix.md` §3.3、`.zcode/plans/battle-parity-ledger.md`

## 验证结果

聚焦验证口径（2026-12-03，工具链 `D:\c-migrated\rustup\toolchains\stable-x86_64-pc-windows-msvc\bin`；全量套件未跑）：

- `cargo test --workspace --test battle_doodad_audio_e0324`：exit=0，**4/4 passed**（0 failed；含四份证据 LF SHA-256、自检行 142/142 与 85/85、6 个 `ROSTER_SHA1` 纯 Rust 复算、Q2 40/40 ＋ Q3 45/45 ＝ 85/85 真字节向量对拍、74 新增＋10 既有桥覆盖）
- `cargo test --workspace --test native_coverage_audit_e0211 -- --nocapture`：exit=0，**11/11 passed**（0 failed）
  - 实测台账：`NATIVE_TABLE` 1291 名＝`ArmedOk=802, ArmedReject=69, TableUnsupported=420, NotInTable=0, Panic=0`（有臂 **871/1291**）；`common.j` 1160 名＝`ArmedOk=798, ArmedReject=69, TableUnsupported=293`（有臂 **867/1160**）
  - 族级清零：`可破坏物/可跟踪物/装饰物` **35/35**（33 Ok＋2 `TriggerRegisterTrackable*` Reject）、`声音/音乐` **45/45**（`common.j` **41/41**＋非 `common.j` 4/4）、`技能/能力` **27/32**（`GetAbilitySound*` +2）、`组/点/矩形/区域` **20/43**（`VolumeGroup*` +2）
- `cargo test --workspace --test jass_tick_exec_e0211_e0231`：exit=0，**18/18 passed**
- `cargo test --workspace --test battle_camera_fog_e0323`：exit=0，**6/6 passed**
- `cargo test --workspace --test battle_terrain_widget_e0314`：exit=0，**7/7 passed**
- `cargo test --workspace --test evidence_index_format`：exit=0，**5/5 passed**
- `cargo test -p war3 --lib doodad_audio`：exit=0，**9/9 passed**（726 filtered out）
- `cargo check --workspace --all-targets`：exit=0（本窗新增模块零 warning）
- `rustfmt --edition 2021 --check`：本窗全部新增/独立源文件 exit=0，零 diff；`tick_exec.rs` 本窗新增行零 diff；全部本窗文件纯 LF（CR=0）
- 消费期勘正候选：**K-1**（`probe_e0324_doodad_audio_emu.py` Q2-F5 传 `(0, s_ptr, 1, 0)` 给 `CDoodad_SetAnim` 时实测 `[drec+0x150]==5` 与 `e0324.md` 文字 `animRandom ? 7 : 5` 的栈参位序差异，不现场反汇编，按契约文字落码并留取证窗复核）。

