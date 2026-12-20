# AUDIO-HOSTWIRE-W 任务记录（audio 台账轮 104·消费落码窗 2026-12-20）

## 目标

消费 audio 台账轮 100 节沿留移交①「宿主接线刀」（E-0291）：
`AudioDirector::apply_audio_toggle` bit9 停链臂现行 `StopScope::AllMusic`（`FUN_6f33d870` 形·R82）
→ 级联链面替换（`FUN_6f339290(ecx=0/1)` 旗门形＝注记十六③⑤＋十八④ 转录接线）＋
`MusicCascadeState` 宿主承载形裁决（三句柄进程全局）。写码窗零新 REA job、零 War3.exe
启动/attach/运行期探针、零视觉判读、零 unicorn/执行台；全量未跑〔多窗口令〕。

## 对账（开工）

- 开工 fetch：HEAD==origin/main==eba5597247ab48327570ec4fa81e2adc2aff73d5（调度基点一致）。
- 台账末节现读＝轮 102（AUDIO-POOLGET-EV·eba559724 节主自落）→ 本窗初取轮 103。
- **班中基点前移两笔（落库前现读重对账）**：9ae284a73（BATTLE-OVERRIDECENSUS-EV·battle
  台账 R601·与本面零行为交集）→ **851820f41（AUDIO-POOLREG-EV·audio 台账轮 103＝轮 102
  沿留②兑现·先落库保号）**＝本窗**让号改取轮 104**（先落库保号、后到让号先例）；取证
  注记号同谱：注记三十八已被 POOLREG 占＝本窗消费笔取**消费注记八**。落库共享档 blob 全部
  自新基 HEAD==origin/main==851820f41 现读重建·显式 --base。
- 任务面零消费核转：轮 100 沿留①在 tr-audio/台账/e0291 均未被他窗落码消费；tr-audio 可写刀⑤
  已翻「已落码（audio 轮 100）」＝本窗不在可写刀区新开刀面，只做沿留①接线刀。
- 前身窗核态：sess_04e1b3eb（AUDIO-SILENCECAS-W·轮 100 落码 6fffac293 已闭合）updatedAt
  05:41:40Z＝未活跃（实时口径非在跑）；若复活按令自行开工对账让位。其留盘未跟踪件＝任务
  记录已随 6fffac293 落库，盘面无其未跟踪码件。
- 盘面他窗在途件（零触碰零卷入）：`crates/war3/src/game_input.rs` M＋
  `crates/war3/src/game_input/taker_prot.rs` ??＋`.zcode/plans/battle-takerprot-w-20261220.md`
  ??（BATTLE-TAKERPROT-W）／`evidence/parsers/probe_render_sdbhost20_ev.py` M＋
  `evidence/summaries/render-sdbhost20-ev.txt` M＋`evidence/summaries/audio-hitcc-ev.txt` M
  （render/sdbhost20 系）／`.local_q2sub_ledger_tail.txt` ??（q2sub 残留）。〔开工时
  `probe_audio_poolreg_ev.py`/`probe_e0335_overridecensus_ev.py` 尚为未跟踪＝其窗在途探针
  零触碰；班中两窗已各自落库收编（POOLREG/OVERRIDECENSUS 两笔）。〕
- 避让名单：AUDIO-STUBUP-EV 续棒（sess_040549ad·idle 已落库轮 101 4355fc197）／
  BATTLE-READYCALLEE-EV（sess_25fa86b2·已落库 e7bd7ebb7）／BATTLE-TAKERPROT-W
  （sess_9d481809·在途）——battle 域与 battle 台账零触碰。

## 证据 ID／资源依赖（查库先行·零新 REA job）

- `docs/evidence/e0291.md` 取证注记十六③⑤（轮 92：停链助手 0x6f33b120 三全局句柄
  {0x6fbe61cc/0x6fbe61d0/0x6fbe5b5c}／旗门 0x6f339290／B 0x6f144e00 唯一站 0x6f33b17c＋
  主句柄不清零）、十八④（轮 93：判定门 0x6f33a250 E8 恰七站宿主〔含 0x6f33d870＝e0129④
  音乐全停〕／装载臂 0x6f33c360 E9 恰四站宿主〔含旗门旗≠0 支〕／停后重装臂 0x6f339af0）、
  二十③（轮 94：参数化重布防体死体候选）；消费注记七（轮 100：七体逐句转录＋宿主接线
  沿留定义＋`regress_director_toggle_unchanged` 钉形说明）。
- `docs/evidence/e0129.md` 事实④（停止链 `FUN_6f33d870`＝活动门→`FUN_6f33d940`+
  `FUN_6f33a300`→**三全局句柄 DAT_6fbe61cc/61d0/5b5c 逐清**＝`stop_screen_music` 句柄清
  面出典；屏乐链 `FUN_6f33b670` 清挂起句柄→gate bit9+latch→建乐轨）。
- 轮 100 落码既档：`crates/war3/src/audio/music_cascade.rs`（七体逐句＋套件 14/14）；
  `crates/war3/tests/audio_music_cascade_e0291.rs`；`.zcode/plans/audio-asset-ledger.md`
  轮 100 补录节（eba559724 节主自补）。
- Game.dll sha256 `e04d1716…0c3a`（既有登记沿引；写码窗不触二进制）。

## 证据契约（写码前置声明）

1. **接线面＝级联链**：bit9 差集双臂同走旗门 `FUN_6f339290` 形（注记十六③：位字原语清/置体
   E9 尾跳站 {0x6f339a54/0x6f339ae6} 进旗门；t7 机读 bit9 双态 ecx=0/1）——
   - 差集清臂：`flag_gate(st, ecx=0, hooks)`＝存锁存 [0x6fb6949c]→判定门 0x6f33a250→
     停链助手 0x6f33b120→B 0x6f144e00（`AudioBackend::stop(StopScope::Handle)`＝
     `FUN_6f1712d0` 形单源复用）；**替换 R82 `StopScope::AllMusic` 臂**
     （`FUN_6f33d870`＝全停/清场语境，沿守 `leave_screen`/`stop_screen_music`）。
   - 差集置臂：`flag_gate(st, ecx=1, hooks)`＝存锁存→装载臂 0x6f33c360（注记十八④
     旗门旗≠0 支 E9 机读）；检查体替身恒 1 → 装载臂「检查体非零 ret」支＝SEQ 机读支
     ＝零后端站（与 R82 置臂零停播站行为一致；「就地重播」未证面沿守——重建边界＝
     下一次屏乐评估）。
2. **承载形裁决（本窗）**：`MusicCascadeState` 升**进程级单源**（`category::WordView`
   承载形乙同族·audio 轮 82 先例）：引擎侧旗 [0x6fb6949c]/主句柄 [0x6fbe5b5c]/挂起
   [0x6fbe61d0]/布防槽 [0x6fbe61cc] 全为进程全局（地址锚在档），产品不持逐实例副本；
   `AudioDirector.master_alt_gate: bool` 字段形沿守＝单源读出镜像（同步点＝接线站），
   十三处既有构造面零波及。
3. **主句柄承载点**：`enter_screen_music` 播放成功即位写单源 `main_handle`（e0129④ 屏乐
   链建乐轨＝当前乐柄；注记十六③/十八④ 全停链读站机读「主句柄＝当前乐柄」）。**引擎
   [0x6fbe5b5c] 写站全库无载＝证据空洞（登记未决·取证域窗）**，产品承载点＝Played 即位。
4. **`stop_screen_music` 补 d870 句柄清面**：e0129④ 停止链机读「三全局句柄 61cc/61d0/5b5c
   逐清」——产品 d870 形补三句柄清（leave_screen 复合链内主句柄残置由本面消化）。
5. **未证面替身（不补猜）**：检查体 `FUN_6f144c10` 本体语义未证（轮 100 沿留②承原样）→
   接线替身恒 1（停播级联可达＝R82 停播效果沿守）；杀柄/定时/清核替身 no-op/0；事件
   `Vec<CascadeEvent>` 就地丢弃。**等值路 edx 实参态未证（轮 100 沿留③承原样）→ 接线取
   0＝等值零联动面**（与「同值重写零差集零联动」契约同族）。
6. **既有面不动**：`leave_screen` 复合离屏链形、`play_click_sound`/`play_sound_3d`/
   `apply_ui_volume`、pooled 播放面、置位臂「重建边界＝下一次屏乐评估」语义全部沿守。

## 验收输入/预期（先写后码）

- **H1 差集清臂级联**（喂柄 main=0x1234/armed=0x111/pending=0x222，alt_gate=1）：
  `apply_audio_toggle(MUSIC, false)` → 后端恰 `[Stop(Handle(0x1234))]`（替换原 AllMusic）；
  单源 `alt_gate==0`；`main_handle` **保持 0x1234**（B 主句柄不清零机读）；armed/pending
  双清＝0；`master_alt_gate` 镜像 false。
- **H2 差集置臂装载**（alt_gate=0/main=0x1234）：`apply_audio_toggle(MUSIC, true)` →
  后端零站（装载臂检查体非零 ret 支）；单源 `alt_gate==1`；镜像 true。
- **H3 清→置→清往返**：第二清仍级联（锁存往返）；同值等值路（latch 已==ecx 且 edx=0）
  纯 ret＝零停播站（等值零联动面）。
- **H4 空门形**：单源零态（main=0）清臂 → 零后端站（停链助手 cmp [5b5c],0 je ret）。
- **H5 d870 三句柄逐清**：喂三柄 → `stop_screen_music()` → 单源三柄清零＋
  `[Stop(AllMusic)]` 恰一站（leave_screen 复合链不变）。
- **H6 主句柄承载点**：门开+解析命中 → `enter_screen` Played → 单源 `main_handle==`播放柄；
  门关（Gated）→ 单源零写。
- **H7 既有回归翻面**：`audio_music_cascade_e0291::regress_director_toggle_unchanged`
  改钉级联链面（改名 `regress_director_toggle_cascade_face`）；`audio_category_e0279`
  0x200 臂断言改空门形（该套件零喂柄＝空门 ret 零后端站；停播面钉移 H1/regress）。
- 串行闸：新套件 `audio_hostwire_e0291` 全测持 `audio_word_guard`＋`reset_cascade_state()`
  ＋`category::reset_to_initial()`（进程双单源隔离）。

## 实现范围

- `crates/war3/src/audio/music_cascade.rs`：进程级单源（`CASCADE_STATE` Mutex＋
  `cascade_state`/`set_cascade_state`/`cascade_with`/`reset_cascade_state`＋`ZEROED` 常量）
  ＋模块头 ⑤ 裁决落档。
- `crates/war3/src/audio/director.rs`：`apply_audio_toggle` 双臂走 `flag_gate`（私有
  `drive_music_cascade`）＋`enter_screen_music` 主句柄承载＋`stop_screen_music` 三句柄清
  ＋doc 翻面。
- `crates/war3/tests/audio_hostwire_e0291.rs`：新套件 H1–H6。
- `crates/war3/tests/audio_music_cascade_e0291.rs`：regress 翻面（H7）。
- `crates/war3/tests/audio_category_e0279.rs`：0x200 臂断言改空门形（H7）。

## 未决项（登记·不补猜）

- ①引擎主句柄 [0x6fbe5b5c] **写站未证**（全库证据档零写站记载；产品承载点＝ Played 即位）
  ＝取证域窗（含挂起句柄 61d0 写站）。
- ②旗门等值路 edx 实参态（位字原语尾跳站 0x6f339a54/0x6f339ae6 前段）＝轮 100 沿留③承原样。
- ③检查体 FUN_6f144c10 own-body（15B/7·callee 0x6f170260）＝轮 100 沿留②承原样。
- ④置位臂「就地重播当前曲」未证（检查体真实返值面）＝沿守未决；JASS StopMusic/ResumeMusic
  入口实参态＝轮 100 沿留④承原样。
- ⑤`FUN_6f339c60` 死体候选运行期间接通道＝轮 100 沿留⑤承原样（他机）。

## 验证结果

- 新套件 `audio_hostwire_e0291`（`cargo test --workspace --test` 形）：**6 passed 0 failed**
  EXIT 0（首跑 3 红＝H2 位字已置零差集／H6 Gated 面解析器给错／H5·regress 调用面累积
  未切片——全检查侧装配/断言笔误，模型与 director 零改动；二跑全绿）。
- 翻面回归 `audio_music_cascade_e0291`：**14 passed 0 failed** EXIT 0（
  `regress_director_toggle_unchanged` → `regress_director_toggle_cascade_face`＝级联链面
  新钉形；V0–V12 零改动全绿）。
- 同域九套件：**83 passed 0 failed** EXIT 0（audio_backend 10＋audio_category_e0279 5＋
  e0279b 7＋audio_e0129 4＋audio_pool 5＋audio_silence_band_r82 9＋audio_sm_console 9＋
  audio_splatkeys 28＋audio_variant 6；audio_category_e0279 0x200 臂断言随面更新为空门形）。
- menuflow lib 音频测试（`cargo test --workspace --lib audio_category_` 过滤）：**2 passed
  0 failed** EXIT 0（两测试随面更新：零喂柄空门形断言×1＋停播站只走句柄面 shape 断言×2）。
- screenmgr_ext_e0008（route 级音频序同域相邻）：**11 passed 0 failed** EXIT 0。
- `cargo check -p war3 --lib` EXIT 0；`cargo check -p war3 --tests` 仅 HEAD 既在红
  （`melee_stopmap_e0269` E0004＝TriggerJournalOp 枚举扩容未随改·battle 域他窗面·本窗
  零触碰零代修；lib test 目标编译过）；rustfmt --edition 2021 六触及件 --check CLEAN
  （hostwire/cascade 两件格式化后套件复跑仍 6/6＋14/14）。
- 全量未跑（多窗口令）。零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
  零 unicorn/执行台。
