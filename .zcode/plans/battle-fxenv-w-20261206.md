# FXENV-W 纯消费写码窗任务记录（2026-12-06，对局线 FX 环境逐帧行为消费刀）

## 目标

消费 docs/evidence/e0313.md「增补（FXENV-EV2）」节落码契约 **E7／E8／E10**（A／C／E 节，G 节契约表）＋验收向量 `evidence/summaries/e0313b-fxenv-ev2-{emu,static}.txt`（emu T1 19／T2 14／T3 4／T4 37；static 56），给产品特效环境补「逐帧推进」整类行为与闪电段几何生成。五件（(a)–(e)，各可成刀）：(a) E7 TextTag 逐帧老化/淡出/自动销毁；(b) E8 贴花逐帧相位推进；(c) E10 昼夜 ctor 初值钉值与写核注记（行为面不变）；(d) `FxEnvState::advance_frame` 显式推进入口（只落入口与纯核，不接调用点）；(e) E9 闪电段几何生成核＋专用 RNG 显式播种。零 REA job、零 War3.exe 启动/attach。

## 证据 ID 与资源/REA 依赖

- 基档：e0313.md「增补（FXENV-EV2）」A／C／D／E／G／H 节＋消费注记一原文；上游只引不重取：E-0231 事实G（IdleTick 载荷槽 `[CGameUI+0x238]`）、E-0332 S5（显式时间槽 `[0x6fbe3d70]`）、E-0253 增补二（RNG 核＝`TableRng`）、E-0322（init 钉值 `{0x12345678, 0x7c746084}`）；同档「增补（SPLAT-EV）」节（28d6a41b）已读——它讲 0xa0 槽渲染侧与建站，与 (b) 相位推进不重叠，无冲突项。
- 开工探针定谳（摘要未漂）：`probe_e0313b_fxenv_ev2_emu.py --check`＝**74/74 EXIT=0**；旧探针 `probe_e0313_fx_env_emu.py`（无 `--check` 参数，裸跑＝打印不落盘）重跑 **90/90**，LF 归一 sha256 `1483ba5a…3540e5`＝在档哈希（盘面 CRLF 为 git 检出形）。
- 前任任务记录 `.zcode/plans/battle-fxenv-ev2-20261206.md`（R114 定谳与未决）已读。

## 产品现状对拍（开工核对）

- `world_runtime/fx_env/**` 此前只有 native 写入的状态，全环境无逐帧推进入口（漂浮文字不老化不淡出、贴花相位不走）——与任务书「编排窗已核」一致。
- 记录字段齐备：texttag（age/lifespan/fadepoint/color/alpha_aux_28/flags）、image_splat（phase_start_tick/total_ticks/image_slot/birth_ticks/paused_ticks/paused_flag_48/phase_4c 逐个对上 C 节偏移 +4/+8/+2c/+3c/+40/+48/+4c）、lightning（start/end/avg_seg_len/noise_scale）。

## 实现范围（逐件落点）

- **(a) E7** `texttag.rs`：`TextTagPool::advance(dt)`＝`FUN_6f8781e0` 全式——按槽序遍历（含已销毁槽走 `TT_SKIP_MASK = 0x12` 门；bit2 隐藏不跳）→ `age += dt` → Permanent 支颜色 dword A 字节 ← `alpha_aux_28` 低字节（`set_alpha_byte`）→ 非 Permanent：`lifespan <= age ⇒ destroy_text_tag`（复用既有同一体，不另写销毁逻辑）→ 否则 `TextTagRecord::fade_core`＝`FUN_6f878260` 全式（`!(age > fadepoint)` 镜像 comiss jbe 含 NaN；`TEXTTAG_FADE_CLAMP = 0.99`＝`[0x6f964d88]=0x3f7d70a4` 非 1.0；`cvttss2si(base×t) & 0xFF`）。U-9（屏投影/vel 积分）、U-10（pool₂ 全参通道）不落＝沿留。
- **(b) E8** `image_splat.rs`：`advance_ubersplat(handle, dt)`＝`FUN_6f73ec80` 全式（门① image_slot==−1 返 1；门② `UBERSPLAT_DT_GATE = 2^-8` 含恰等不推进、NaN 无序照走＝jae 极性；`tick = ticks_256(dt)`；三相位顺序判断，切换帧不连推 decay；decay 完结 → `destroy_image(img)` 复用既有同一体＋image_slot=−1＋+4=0＋返 0）＋`advance_ubersplats(dt)` 集合宿主＝`FUN_6f7426d0`（Vec 下标序遍历；完结下标压 `ubersplat_free`——E5 D2 已载同一张 LIFO 空闲表弹出序与 DestroyUbersplat 入表序，完结入表接到同体；引擎 [coll+0x14] 复用表的产品等价承载，不自拟分配语义）。U-11（渐变采样）不写 current_color＝沿留。
- **(d) 入口** `mod.rs`：`FxEnvState::advance_frame(dt)`＝先 TextTag 推进、再贴花推进（帧宿主 `FUN_6f368480` 中段序）。**不接调用点**：不碰 tick_runtime.rs／tick_consumers.rs／game_input/**／bin/**。dt 源＝`[CGameUI+0x238]` IdleTick 载荷累计（≠ 精灵显式时间槽 [0x6fbe3d70]）；产品累加器 `tick_consumers.rs` 的 `IdleUi.idle_secs_238` 已在累加，「读它推进、帧尾清零」的帧宿主段产品未建＝未接项（归帧宿主建模窗）。pool₂ TextTag／闪电／天气逐帧推进不进本入口（另窗）。
- **(e) E9** `lightning.rs`：`LightningManager::geometry_core(rec, rng)`＝`FUN_6f87a410` 全式（`d = B−A`；`l2 = mulss×3＋addss×2` 链〔对角支 T3 逐位对拍；非对角求和序向量未钉，如实注记〕；`len = (l2 as f64).sqrt() as f32`＝cvtss2sd→sqrt_precise→cvtsd2ss 精度路径；`n = cvttss2si(len/ASL + 2.0f) + 1`；`pts[0]=A`、`pts[n−1]=B`；中间点每点三次 RNG：`f=(rand&0x7fffff)|0x3f800000`、`rand<0 ⇒ 2−f 否则 f−2`∈(−1,1]；`pts[i] = A + d×i×inv + noise×(NS×len)`，`inv = 1/(n−1)`，乘序＝d×i 先 ×inv 后两步 f32，**结合序落「先 A 加基向量、再原地逐分量加噪声」＝契约 D 节文字、非向量**〔T3 起点 A=0 分不出两形〕）；专用 RNG＝`segment_rng: Option<TableRng>`（复用 `script_runtime/jass_rng.rs` 的 TableRng 另起实例，不与 JASS 全局流/粒子/精灵选序共用）＋`seed_segment_rng`／`set_segment_rng_state` 显式播种＋`generate_geometry(handle)` 包装。**不设开局默认值**：专用槽 `0x6fbf16a0` 开局状态与播种站未取证（静态摘要 §5 四站 imm32 引用中 0x6f019203 未定性；T4 记录的 `{0xee721ed6, 0x34708874}` 是 T3 同台跑完 18 步末状态＝复用残留、勘误候选），未播种时返 None。病态输入（ASL≤0／非有限 len）不加断言不写猜测分支：仅截断后 `n<2`（仅病态可达）返 None，引擎侧对应行为未取证。每帧体 `FUN_6f87b3b0`（fmod 相位/脏位门/0.75·0.25 抖动）＝概述级转录无执行台向量＝未消费（FXENV-EV3 待配向量），dirty 字段保持现状。
- **(c) E10** `daynight.rs`：**行为面零改动**——①ctor 初值 {base 0, vel −1, eval −1} 三属性＝U-8 闭（TIME_OF_DAY 开局 0.0、is_day 开局 0 与产品零初始化一致）：`DayNightState::new` 与 `FloatStatAttr::default` 文档注释按 E 节改写（旧「ctor 初值未取证」句撤销）；产品 `FloatStatAttr::default() = {1.0, 0, 0}` **不改**（引擎 {0,−1,−1} 开局读数 `FUN_6f10d790` 未取证，算术巧合 1.0 不是证据）。②`write_diff` 文档注释按 E 节改写（引擎不回写三槽、发差报 FUN_6f10e2c0＝U-12；产品「base=target、vel=eval=0」等价约定保留并登记约定差异）。
- 既有套件零改动（旧锚全保持）；新套件 `tests/battle_fx_env_e0313b.rs`（新套件文件选项，6 测试）。

## 新登未决项（消费注记二登记）

1. **E10 差报方向勘误候选**（归 E-0313 归属窗，不改证据原文）：增补 E 节文字与 G 节契约表 E10 行写「diff＝软减(当前值, v)／旧−新」，而 A1 执行台向量（e0313-fx-env-emu.txt 第 6–12 行）七行全是**新−旧**（当前 1→写 2.5 得 0x3fc00000=1.5；当前 0.05→0x401ccccc=2.45）。行为面以机器向量为准：产品 `write_diff` 保持 target−cur，既有 e1 套件对拍不动。
2. **开局 `GetTimeOfDayScale` 读数未取证**：引擎 ctor {0,−1,−1} 经 `FUN_6f10d790` 的求值未取证；产品 {1,0,0} 与 {0,−1,−1} 的算术巧合＝1.0 不作证据。归下一次 FX/属性系统取证。
3. **闪电专用 RNG 槽开局状态与播种站未取证**（静态摘要 §5 0x6f019203 一站未定性；「静态初始化 thunk 后实测 {0xee721ed6, 0x34708874}」是 T3 同台残留、勘误候选）——产品 RNG 初态＝显式输入，无默认。
4. **帧宿主接线未接**：`FxEnvState::advance_frame` 无调用点；接线点＝帧宿主 slot11 中段「dt 取 `IdleUi.idle_secs_238` 推进，帧尾清零」（E-0313 B 节 FUN_6f368480 中段序），归帧宿主建模窗。
5. **E9 每帧体 FUN_6f87b3b0**（TexCoordScale fmod 相位/脏位门/重生成＋UV·索引装配/全局缓冲二次生成＋0.75·0.25 抖动；Duration 无逐帧消费）只有概述级转录没有执行台向量＝待 FXENV-EV3 配向量后落。
6. **E11 光照回调读数三式**（F 节）只有静态转录没有执行台向量、渲染侧无消费站＝池内待配向量。
7. **T1 池级差异注记**：探针池为 5 槽合成＋空闲 vector 初空；产品池恒 100 槽（预填 destroyed=0x10）、空闲栈初满。推进核语义不受影响（0x12 门跳过全等）；测试以「100 槽＋5 记录覆盖＋free_stack 清空」镜像探针池。
8. **E8 非对角 d·d 求和序**（mulss×3＋addss×2 链）与 **E9 结合序**（先加基向量再原地加噪声）＝契约文字/转录选择，T3 向量只钉对角支与 A=0 形——已在代码注释与消费注记二如实标注。

## 沿留（不改）

U-9／U-10／U-11／U-12；E9 每帧体与 dirty 字段现状；E11；专用 RNG 开局状态；帧宿主接线；pool₂ 逐帧推进（另窗）；`script_runtime/fx_env_natives.rs` 零改动（销毁体复用既有池方法，无需动 native 臂）；`script_runtime/jass_rng.rs` 零改动（只调用）。

## 验证结果

- 开工：git log 核号（开工 HEAD=73f98fc9；班中 45d5df36 LMCREATE-W、7b4d7cf8、7e8a3842 BOOLEXPR-3 R118、aa96eb0b/580ca555 UANIM-EV3 R119、fa182115 回填相继落库——均零本窗文件面交集，共享文档 blob 按收班时 HEAD 重建）；Game.dll sha256 `e04d1716…d0c3a` ✓（探针 --check 内含核）；AGENTS.md 班中无新令入库（73f98fc9→fa182115 零 diff）。
- 探针定谳：e0313b emu `--check` 74/74 EXIT=0；旧 emu 探针 90/90＋LF 归一哈希同档。
- 定向套件（隔离树 git archive HEAD＝fa182115＋本窗 6 文件、独立 CARGO_TARGET_DIR、testdata Junction；清单按任务书「至少含」＋触及域 grep 取全逐项勾对；**套件名按自动发现二进制归一**：`cache_hashtable_e0319`／`fx_env_e0313`＝子模块目录、随父二进制 `battle_cache_hashtable_e0319`／`battle_fx_env_e0313` 运行——首跑 `--test cache_hashtable_e0319` 报 no test target 后归一重跑，如实记）：
  - **battle_fx_env_e0313b（新套件 8/8）**：f0 摘要钉值／e7 池向量两轮 19 检＋fade 六组／e8 V1–V7＋tick 模型组／e8 完结入复用表／e9 T3 段点 8＋8 点逐位（预期＝探针 Python 模型逐句转录）＋RNG 末状态 {0xee721ed6, 0x34708874}＋未播种 None／e10 T4 九站机械解析＋产品零初始化一致＋A1 方向保持／d0 入口联动。先红后绿实案：①测试文件两处类型错（mk_rec 形参）＋格式串大括号——测试自身错自纠非产品码错；②两夹具误给 image_slot=−1 被门①拦（正暴露门语义正确）改 5 后全绿。
  - battle_fx_env_e0313：**8/8**（含子模块 fx_env_e0313；既有锚零改动全保持）
  - native_coverage_audit_e0211：**8/8**；两表实测全表 ArmedOk=1158／ArmedReject=133／TableUnsupported=0、common.j ArmedOk=1109／ArmedReject=51——＝BOOLEXPR-3 终态同值（1158/133＋1109/51），本窗零 native 表变动 ✓
  - battle_cache_hashtable_e0319：**30/30**（含子模块 cache_hashtable_e0319）
  - jass_rng_core_e0253：**19/19**；jass_enum_rng_e0269：**15/15**；battle_misc_ui_flow_e0328：**15/15**
  - cargo check -p war3 --all-targets：EXIT=0（1m13s；仅 render_e0295 既有 warning 非本窗文件）
  - rustfmt --edition 2021 单文件：6 文件 --check 全过
  - evidence_index_format：〔见收班节回填——隔离树 git archive HEAD＋本窗 4 blob 叠置〕
- **全量未跑（多窗口令 2026-12-05）**。零 REA job、零 War3.exe 启动/attach、零新 E-ID。

## 收班

- **提交**：e03c698f（files changed=11 回读核对＝5 源码〔mod/texttag/image_splat/daynight/lightning〕＋新套件 battle_fx_env_e0313b 637 行＋任务记录＋台账 R120 节＋e0313.md 消费注记二＋EVIDENCE E-0313 行＋TRACKS 三处；＋1034/−16，零卷入他窗件）。共享四文档走 PATH=BLOBFILE（基 0a3d8e2b；提交后盘面核 disk==blob 四/四 True，无 SKIP-WORKTREE-SYNC 残留）；五源码件 EOL-NORMALIZE 五条＝autocrlf 检出形常规回执。
- **验证终数**：battle_fx_env_e0313b 8/8；battle_fx_env_e0313 8/8（含 fx_env_e0313 子模块）；native_coverage_audit_e0211 8/8 两表 1158/133＋1109/51＝BOOLEXPR-3 终态同值；battle_cache_hashtable_e0319 30/30；jass_rng_core_e0253 19/19；jass_enum_rng_e0269 15/15；battle_misc_ui_flow_e0328 15/15；cargo check -p war3 --all-targets EXIT=0；rustfmt 6 件全过；evidence_index_format 隔离树（git archive HEAD＋本窗 4 blob 叠置）**5 passed/0 failed EXIT=0**——首跑红＝开发列消费 token 插括号内致单段 59 字超 45（分段只在括号外 ； 切），移出括号独立段后绿；班中 HEAD 两度前移（fa182115→0a3d8e2b 均纯文档）blob 随之重建复跑同 5/5。**全量未跑（多窗口令 2026-12-05）**。
- **号位**：开工核定 R117（任务书派出时点）→ 班中被 HUD-EV3（R117）、BOOLEXPR-3（R118）、UANIM-EV3（R119）相继先落占用 → 按先落保号顺延取 **R120**（追加前重读 HEAD 末节＝R119 核定；提交前 HEAD=0a3d8e2b）。
- **核账补丁（编排窗核账转来，提交后动作）**：①TRACKS 台账末节索引对局行——本窗 R120 头插的 C2 锚含「R119（」被整体替换吃掉 5 字符，补回（修后该行＝R120 头插段＋0a3d8e2b 版原行逐字节一致，脚本断言在案）；②本台账 R120 节开工行「UANIM-EV3 R119〔580ca555＋aa96eb0b＋fa182115〕」中 aa96eb0b＝fa182115 被 amend 掉的前身（不在任何分支上），改〔580ca555＋fa182115〕。PATH=BLOBFILE 零 crates/。
- **收尾清理**：隔离树 testdata Junction 先摘（dir /S /AL 复核 0 重解析点）→ tree＋target（独立 CARGO_TARGET_DIR）rm；`.local/fxenv-w/` 留四件小档（build_blobs.py 构造脚本／commit-msg.txt／两增量暂存文件）作账目复现记录。零 REA job、零 War3.exe 启动/attach、零新 E-ID（EVIDENCE 末号仍 E-0336）。

