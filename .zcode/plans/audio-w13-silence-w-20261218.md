# AUDIO-W13-SILENCE-W 任务记录（2026-12-18·续跑令恢复轮）

## 目标
audio 台账轮 81（AUDIO-W12-SILENCE-W，6a1d449f）沿留①「静音带宿主接线」落码，两步：
1. **承载形乙落码**（调度 2026-12-18 裁定，用户可否决）：类别位字升进程级单源——
   `audio::category` 持有进程级位字（引擎 `DAT_6fb694a4` 文件后备初值 0xffffffff 同形），
   `AudioDirector.master_flags` 改为其视图；`--map` 直进／托管 stepper／无头三入口都可接线。
2. **静音带接线**（E-0279 消费注记十八② 配方）：`world_build.rs::step_9_world_start_and_finish`
   内 begin_world 成功后入带（保存站＝存 `word&SFX` 原值＋清 bit3）、全出口（Ok／Err 早退／
   panic 展开）恢复；开跑站链（5）与 4.3/4.4 产品诊断站相对带界未证＝不入带。

## 身份与基点
- audio 线写码窗（调度派·GLM-5.3-Flash）；调度基点 HEAD=66f4d155；开工 fetch HEAD=04078210
  （本地领先 origin/main eef65c9c 一笔＝MOUSE-PAN-W R522 他窗未推·零共享档交集·随本窗 push 带远
  ＝BLOBFILE 记忆形态⑰先例）；台账末节现读轮 81＝取**轮 82** 零撞号。
- 中断史：上一轮因内存护栏（FreeVirtualMemory<10GB）被调度中断，任务面未落库；续跑令后余量
  11GB 恢复，从中断处续做（前轮已完成：fetch 对账＋台账/tr-audio/消费注记十八/产品码面读盘）。

## 证据 ID 与资源依赖
- E-0279（增补⑮/⑯①③＋消费注记十八）、E-0211（J3＝FUN_6f1c7fe0 全伪码 raw
  `evidence/raw/out-20261114052555-job-qn8o.json`）、E-0238（§1 extent）。
- 在档摘要：`evidence/summaries/e0279d-audio-ev4.txt`、`evidence/summaries/audio-w12-silence-host.txt`
  （19 行 3815B·sha256 fb73a3ad…917d，轮 81 双跑同哈希）。
- 静态钉：`evidence/parsers/e0279d_static.py`（`1a:*`）、`evidence/parsers/e0279c_static_a.py`（`s_catbits`）。
- **零新 REA job**（写码窗红线）；零 War3.exe 启动/attach；零运行期探针；零视觉判读。

## 证据契约（落码前置·站序/字节值/出口集合）
引擎站序（消费注记十八①·三源 join 在档闭）：
- 保存站 0x6f1c802e `FUN_6f1bb270`：`local := word & 8`（**原值承载**，恒 0 或 8）→
  `FUN_6f33d2c0(mask=8, enable=0)`＝清 bit3。世界初始化 `FUN_6f76e960(1,1)` 之前。
- 恢复站 0x6f1c83e0 `FUN_6f1bd9e0`：`enable := local != 0` → `FUN_6f33d2c0(mask=8, enable)`＝
  按保存值回写 bit3；**同值零差集早退**；带内其他位不受影响。
- 全出口：正常流 `goto LAB_6f1c83d6`（恰 2 支：世界初始化失败/非 credits）汇入恢复站＋
  异常展开函子 0x6f8bde40 尾跳恢复体＝正常/异常都恰好一次恢复。
- 验收向量（输入＝合成启动与退出行程，预期＝每出口后位字值与引擎站序一致）：
  V1 正常行程（word=0xffffffff → 入带 0xfffffff7·saved=0x8 → 出带回 0xffffffff）；
  V2 已静音入带（word=0xfffffff7 → 零差集·saved=0 → 出带零差集）；
  V3 带内 Err 早退行程（恢复）；V4 带内 panic 展开行程（恢复＝展开函子产品对位）；
  V5 带内只回写 bit3（带内清 bit9，出带后 bit9 保持清）；V6 进程单源视图（两 director
  实例读同一字·toggle 经单源互见）；V7 产品接线结构（step_9 源面：带块含 4.2 挂载/相机/4.5
  main、不含开跑站链与 4.3/4.4；守卫恰一站）。

## 实现范围
- `crates/war3/src/audio/category.rs`：进程单源 `WORD`(AtomicU32)+`word/set_word/reset_to_initial/
  apply_global`+视图 `WordView{get,set,apply,clear,raise}`（clear/raise＝`FUN_6f3399d0`/`FUN_6f339a60`
  原语形）；既有 `apply(&mut u32)` 局部形保留＝位级契约承载。
- `crates/war3/src/audio/director.rs`：`master_flags: category::WordView`；`category_enabled`/
  `apply_audio_toggle` 经视图。
- `crates/war3/src/audio/category/silence_band.rs`：`save_and_mute_global`/`restore_global`＋
  `SilenceBandGuard`（enter=保存站/Drop=恢复站·三路各一次）。
- `crates/war3/src/menuflow/assemble.rs`：构造字段改视图。
- `crates/war3/src/bin/game_client/world_build.rs`：step_9 带块（begin_world 成功后→4.5 末）。
- 测试面：`menuflow/tests.rs`、`audio_backend_e0029_e0129.rs`、`audio_category_e0279{,b}.rs`、
  `audio_pool_e0237_e0129.rs`、`audio_variant_e0280.rs`、`soundinfo_animlookups_e0279.rs`、
  `soundinfo_e0279_e0280.rs`、`screenmgr_ext_e0008.rs`、`loading_vertical_e0212_e0121.rs` 构造/断言
  修齐＋位字并行串行闸；新套件 `audio_silence_band_e0279_r82.rs`＝验收向量 V0–V7。

## 未决项（不补猜）
- 开跑站链（--open-gate）触发源未证（E-0231 沿留）→ 不入带；4.3/4.4 产品诊断站相对带界未证
  → 不入带（消费注记十八② 原样）。
- `FUN_6f339520(0)`＝保存前一站的产品对位（LoadingProgress 起点站）未核（轮 81 沿留 (b)）→ 按需。
- bit3 清是否掐断正在播样本、bit9 置是否就地重播当前曲＝既有未决（apply 文档沿守）；运行期
  行为归 TR-HARNESS。

## 验证结果（实际输出）
- **cargo check -p war3 --lib --bins**：exit 0（0 error·含 game_client bin＝带块接线编译绿；19.97s 含他窗构建锁排队）。
- **定向十套件（cargo test -p war3 --test×10 --no-fail-fast --test-threads=4）**：**69/69 绿 0 failed**＝
  audio_silence_band_e0279_r82 **9**（V0–V8 全绿·--nocapture 输出 SILENCE-BAND v0..v8 ok 行）＋
  audio_backend_e0029_e0129 **10**＋audio_category_e0279 **5**＋audio_category_e0279b **7**（含 B6 改全局形）＋
  audio_pool_e0237_e0129 **5**＋audio_variant_e0280 **6**＋soundinfo_animlookups_e0279 **7**＋
  soundinfo_e0279_e0280 **6**＋screenmgr_ext_e0008 **11**＋loading_vertical_e0212_e0121 **3**。
- **rustfmt --edition 2021 --check**：全触及件绿（category/director/silence_band/assemble/menuflow tests/world_build/十套件＋新套件）。
- **evidence_index_format**：绿（E-0279 开发行整格 93≤100·单段≤45·行数/CR 守恒）。
- **运行验证受阻（登记）**：menuflow 两 lib 测试（audio_category_load…／audio_category_options…）同款机械改形
  但 **lib test 目标编译红＝树上既存他窗已落库 cfg(test) 破编译**（HEAD 7e09f0c3 现态：`game_hud/cmdbar_emit_core.rs`
  #[cfg(test)] mod 借用错族 E0596/E0373/E0515/E0502＋`tests/jass_stream_e0211.rs`/`menu_chat_hist_e0325.rs`/
  `menu_lan_e0325.rs` E0609 `strings`＋`battle_boolexpr_e0211/shell.rs` E0046 trait 缺项）＝零触碰不代修，
  运行补验归破编译修复窗；九个同款 pattern 集成套件全绿＝改形正确性侧面。
- **共享树竞态一笔（登记）**：他窗构建循环致 lib 元数据陈旧＝套件编译 E0425「WordView not found」假象（源在盘
  grep 命中）＝touch 本窗 lib 件强制重编即清＝多窗同树 stale-rlib 新形态。
- **全量未跑〔多窗口令〕**。

## 验证过程红谱（自检三型辨位·机器读数为准零改动）
- V7 首跑红 1 笔＝`misc_sources`/`row_selector` 用首现 find 撞文件头 WorldLaunch 结构体字段（类型路径早现）
  ＝改末现 rfind（4.3/4.4 调用站）修正（自身断言缺陷·非接线缺陷）。
- animlookups 假红一轮＝首版串行闸置 helper 内（构造期即释放＝行程期未串行）＝锁移三个 director 行程测试体修正。
- 新套件 E0425/assert 缺参 1 笔（assert_eq! 单参）＝V8 改 assert! 修正。
- 三处 unused import 收口（本窗引入的 SilenceBandGuard in e0279b＋两套件 `master` 因字段视图化孤儿）；
  既存 unused（soundinfo NameResolver/SoundSource·variant NameResolver）＝HEAD 现态沿守不动。
