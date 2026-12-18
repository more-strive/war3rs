# 任务记录：AUDIO-W12-SILENCE-W 静音带宿主接线对账窗（audio 线轮 81·2026-12-18）

## 目标

tr-audio 可写刀②＝静音带宿主接线消费刀：把 `audio::category::silence_band`（已落码未接线，AUDIO-W5R 轮 19 位字级行为面）接入 game_client 世界启动序列的正确宿主位。任务书两分支：接线位证据闭合→落码＋测试；不闭合→如实写明阻塞、零猜测接线、收班。

## 开工对账

- 调度基点 HEAD 现读（0ed00d41 之后最新）；开工 fetch＝本机 HEAD `e05c0652`（origin/main `b7b4939f`＋本地 STORM-590-EV2 续跑对账笔一笔未推＝他窗在途零触碰）。
- 落位前重 fetch＝HEAD `97d1ee25`（origin/main 同点）：班中 6 笔他窗先落（RENDER-SKIRT25-EV R182／BATTLE-REALCAST-W R517／DOTA-CMDBAR-W 对账／DOTA-CINEGATE-EV20 续棒七 R516 等），与本窗文件面零交集（tr-audio／e0279／audio 台账／world_build.rs／window/phase.rs 五件 blob 现读同哈希）。
- 任务面现读：tr-audio 可写刀行②在档未被消费（可写刀行②原文＋前沿行 R80 末棒）；`AUDIO-W12-SILENCE-W` 全库 git log --grep 零命中＝零撞名零撞车。

## 证据 ID 与资源/REA 依赖（查库命中引用·零重证）

- **E-0211 J3（增补 J3）**：`FUN_6f1c7fe0`＝世界启动编排本体正名；全伪码 raw `evidence/raw/out-20261114052555-job-qn8o.json`（sha256 `a5a5108755372f56c121f08faad4f82b6a84c81bd5b8e0a52ecb18fe6897d7cf`，Ghidra procedure_pseudo_code，subject Game.dll `e04d1716…0c3a`）。
- **E-0279 增补⑯①／e0279d 静态钉 `1a:*`**（`evidence/parsers/e0279d_static.py`＋`evidence/summaries/e0279d-audio-ev4.txt` L4）：两体/两站/展开函子/调用面（恢复体 E8 恰 [0x6f1c83e0]·E9 恰 [0x6f8bde43]；保存体 E9 零）＋`FUN_6f339520` 3 站宿主列钉。
- **E-0238**（`evidence/summaries/e0238-progress-hosts.txt` §1）：`FUN_6f1c7fe0` 体界 [0x6f1c7fe0,0x6f1c83f6)。
- **E-0063**（`evidence/summaries/e0063-callsites.txt` L111/L148 块）：启动体两段（FUN_6f2848d0／FUN_6f284f90）调用站 asm 序。
- **产品源码现读**（钉版 b7b4939f git 直读）：`bin/game_client/world_build.rs` step_9／`bin/game_client/phase.rs`／`menuflow/window.rs`／`menuflow/window/phase.rs`／`menuflow/runtime.rs`／`audio/director.rs`／`audio.rs`（global）／`audio/category/silence_band.rs`。
- 零 REA job、零新 raw、零新 E-ID。

## 实现范围（零行为改动＝对账收班）

**定谳①（引擎侧站序＝在档闭）**：`FUN_6f1c7fe0` 全伪码站序＝SEH 帧→[ecx+0x3e0]=1→FUN_6f339520()→FUN_6f1bb270()〔保存站 0x6f1c802e＝带入口〕→local_8=0〔进 try〕→…→FUN_6f76e960(1,1)〔世界初始化·保存之后＝增补⑯①「之前」句逐字相合〕→…→FUN_6f68b6d0()〔挂载链〕→…→LAB_6f1c8312→FUN_6f1ef710()〔main〕→FUN_6f26de20(1)/FUN_6f26de60(1)→credits 四图名 Ordinal_509×4→〔credits/特殊支 FUN_6f30d720()〕→LAB_6f1c83d6→local_8=0xffffffff→FUN_6f1bd9e0()〔恢复站 0x6f1c83e0＝带出口〕；goto LAB_6f1c83d6 恰 2（世界初始化失败支＋非 credits 支）＝异常展开函子 0x6f8bde40 尾跳恢复体＝全出口（正常/异常）还原 bit3。产品站对位配方＝begin_world 成功后入带／4.2 挂载站＋相机初始化站＋4.5 main 带内／全出口恢复（restore：Ok 与 Err 早退同义务）；开跑站链（--open-gate）相对带界未证＝不入带。

**定谳②（产品侧结构阻塞＝零落码）**：类别位字唯一存储＝`AudioDirector.master_flags`（逐实例 pub u32；`audio::global::MASTER_FLAGS` 仅地址常量 0x6fb6_94a4；audio/ 零 static/thread_local/OnceLock/AtomicU32）——引擎侧为进程全局 DAT_6fb694a4。唯一在役实例＝MenuRuntime.director：struct MenuApp 无 pub＋字段私有／MenuWindowPhase.app 私有／pub fn 12 个零访问器；bin/game_client 对 AudioDirector/master_flags/silence_band 引用 0（"audio" 命中恰 2＝cli.rs 文档行＋main.rs audio_recording:false）；launch_world 三入口装配时刻均无可触达位字；silence_band 产品调用站＝0。本窗码面仅 bin/game_client（任务书避雷③读法＝「bin/game_client 之外禁触碰」——避雷①已预设触碰 bin/game_client，与 AUDIO-W10「音频线窗不触 game_client」边界相承；此解读已如实登记）＝域内无可接线位字＝不造合成位字、不加无真实供给方的空管道＝阻塞收班。

**沿留（裁决项归用户/调度）**：位字承载形二选一——甲 MenuWindowPhase 增位字访问器（仅托管链路可接线）；乙 类别位字升进程级单源（三入口均可接线·引擎同形·本窗建议）＋与首个世界相位音频消费站（E-0151 运行期面）同窗排期。附：开跑站链带界按需；FUN_6f339520(0) 产品对位（LoadingProgress 起点站）未核按需。

## 未决项

1. 位字承载形裁决（甲/乙二选一）＝用户/调度。
2. 开跑站链（--open-gate 三站）相对静音带带界的引擎侧站序＝未证（E-0231 触发源沿留同源）。
3. FUN_6f339520(0)（保存前一站）的产品对位＝未核。
4. bit3 清是否掐断正在播样本＝apply 既有未决维持。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_audio_w12_silence_host.py`（零桥零 capstone；raw JSON／在档摘要／解析器源直读＋产品源码钉版 b7b4939f git 直读）：
  - 首跑 `--write`：58 checks，9 red（全自身钉值缺陷＝尾段 token 首现/末现×1、e0063 列表窗起算错一行×2、e0279d_static 十六进制常量大小写手抄错×4、跨行 `.net_event_state3`×1、s2:after 并入序列断言）＝机器读数为准逐笔修正。
  - 修正后 `--write` 双跑：`WROTE … audio-w12-silence-host.txt (19 lines) sha256 fb73a3ad2e1109e22897ba269828075b0a14e6fe755c98a70a4a06dae112917d`，两跑 `checks: 58 total, 0 red`，EXIT=0。
  - `--check` 复跑：`summary_hash_match=True sha256 fb73a3ad…`，`checks: 59 total, 0 red`，EXIT=0。
- 摘要 `evidence/summaries/audio-w12-silence-host.txt`：19 行、3815B、纯 LF（CR=0）、尾换行完整。
- `cargo check`／套件未跑＝crates/ 零触碰（纯对账窗无 cargo 门）；**全量未跑（多窗口令）**。

## 账目

- docs/evidence/e0279.md：消费注记十八（BLOBFILE 自 HEAD blob 97d1ee25 纯 LF 尾追加·显式 --base）。
- .zcode/plans/audio-asset-ledger.md：轮 81 节（同口径 BLOBFILE）。
- docs/tracks/tr-audio.md：可写刀行② 增写＋前沿行 1:1 锚替换（LF blob 自 HEAD 构造）。
- evidence/parsers/probe_audio_w12_silence_host.py＋evidence/summaries/audio-w12-silence-host.txt：两新件。
- 本任务记录新件。
- EVIDENCE.md／TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件（盘面 M 件＋?? 未跟踪件）零触碰零代修零卷入。
