# PREFS-BAND-W：装载屏玩家槽带生产接线写码窗（菜单台账 R200，2026-12-12）

## 目标

tr-prefs 下一刀裁决落地（R199 前沿「下一刀=装载屏玩家槽带生产接线写码刀」）：消费 MENU-EV20
（e14153d3，R199）登记的 E-0287 增补 E 事实⑳㉑㉒，把「fill_band 零生产调用点」的
产品编排接线缺口按成因定性补承——①FUN_6f29d270 界检查逐槽 SetText 分派壳建模；
②fill_band 对应体 FUN_6f2eb0a0 生产接线（CLoading ctor 近战路门臂）；③槽带初值来源
链三链承载注记；④沿留登记不取证。

## 证据 ID 与依赖

- **E-0287 增补 E**（docs/evidence/e0287.md，R199 登记）＝唯一消费权威面；事实⑳
  （FUN_6f29d270 42B 分派壳）、事实㉑（fill_band 四通道普查＝生产站 0x6f2bd92b∈
  CLoading ctor 近战路门臂）、事实㉒（Play 面写链字节定谳＋9B 重建体逐句）。
- 在档 join（零重证）：E-0166（CTextFrame::SetText 单源 `glue::builders::
  TEXTFRAME_SET_TEXT`）、E-0109（9B 槽记录布局 `glue::netglue::SLOT_GS_LIVE_*`）、
  E-0338 G3（loadchain.rs 既有 Play 链模型）、E-0287 增补二（loadingpump 三锚
  BAND_GATE_READ/BAND_CTOR_CALL/OBSERVER_REG_CALL 与 EV2 门形）。
- 摘要 `evidence/summaries/menu-ev20-slotband-census.txt`（sha256 bcf71e47…f28，
  9/9 PASS）＋raw 两件（out-20261212001040-menu-ev20a／out-20261212001507-menu-ev20b）
  ＝分派壳 assembly/体界与 Play 面循环字节复读源。
- 写码窗零新 REA job、零新 E-ID。

## 实现范围（触及件六 src＋一套件）

1. `crates/war3/src/game_session/loadchain.rs`：新 G3-EV20 段——分派壳常量族＋
   `GsRowNameBand`＋`set_row_text`（门序逐站转录，无符号 JNC 语义）＋
   `row_name_chain`（Play 循环纯核，offset 单源 join `metadata_preload`）＋
   `SLOT_SETUP_PLAY_STATION`/`PANE_GS_PTR_OFF`/RTTI 双标签 VA；`PlayMetadataPreload`
   doc 补 out1/out2 归属；lib 内嵌单测三件。
2. `crates/war3/src/glue/loadingpump.rs`：`LoadingEvent::BandFilled`＋
   `attach_band_filled_gated`（近战路门臂全序：bit9 门→0x6f2bd92b fill_band→
   0x6f2bd940 观察者注册填装后序；门拒结构化返 None）；R149 `attach_band_gated`
   保留并存零改动。
3. `crates/war3/src/glue/netglue.rs`：9B 重建链段 `SLOT_SETUP_*` 常量族（体/带域/
   RTTI tag/三站全谱/逐槽写方五 VA/常量写/条件写/尾段缺省 +6=0x60 vs 存档面 0x20
   唯一异字节）。
4. `crates/war3/src/fdf/slot55/loading_targets.rs`：`GS_SLOT_GETTER`/
   `GS_SLOT_TABLE_OFF` 读源常量＋`BAND_CTOR` doc 生产站接线注。
5. `crates/war3/src/fdf/slot55/loading_band_fill.rs`：模块头②增补 E 锚段（生产站
   接线指认＋显示面链读源）。
6. `crates/war3/tests/slot55_band_chain_e0287e.rs`（新套件 7 测）：摘要活档对合＋
   分派壳钉值/门序行为/行名串链 join＋门臂三锚/站字节转移算术/门谓词真值＋生产流
   门拒/生产形/BandFilled＋9B 链全谱/两面唯一异字节/stride join＋显示面旗式输入。

## 未决项（沿留登记，不取证）

- GS 单例 +0x17c/+0x180 行文本帧表构造方未逐句（原版沿留；产品 `GsRowNameBand`
  表条目以显式输入投影承载，不冒充构造方）。
- 臂序站前 `call SetText`（0x6f2bd926 前序）实参域未逐句＝不建模。
- CGameState 槽对象域（team/race/handicap 等）写方＝会话/联机面体（R199 沿留原样）。
- `FUN_6f2d8500`（E-0338 沿留）原样。
- 9B 记录域值语义名（+3 status/+6 race_mask 等在 E-0109 名表内）不改写；两面缺省
  +6 字节差（0x60/0x20）业务语义 UNPROVEN 沿留。
- 继承欠账（非本窗域，移交归属窗）：game_session_pause_play_e0213_e0229 编译红
  （218ceacb R191 PlayRequest 增 `game_type_flags` 未同步该套件）；mapload_e0212
  TEMP 根写盘 code 5 环境红（2026-12-10 护栏既知，WSIM-W8 R245 同报）。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 新套件 slot55_band_chain_e0287e **7/7 EXIT=0**。
- 同域回归：loadchain_e0338 10/10、slot55_loading_e0165 11/11、
  slot55_loading_band_e0287b 23/23、menu_lmload_savedgame_e0338 6/6、
  menu_misc_ev3_consume1 11/11、glue_netglue_e0109 5/5、
  glue_netglue_cases_e0109_e0200 3/3、glue_cases_skirmish_e0229 16/16、
  glue_bnet_e0118 4/4（全 EXIT=0）。
- lib 自家模块单测：--lib loadchain 23/23、--lib netglue 8/8、--lib loadingpump 7/7。
- `cargo check -p war3 --lib` EXIT=0 零警。
- rustfmt 触及六件二跑收敛幂等；行尾守恒：新套件/新任务记录纯 LF，netglue/
  loading_targets 纯 CRLF 盘面（blob LF 守恒），loadchain/loadingpump/
  loading_band_fill 纯 LF；e0287.md/台账纯 LF 追加；tr-prefs 纯 CRLF 12 行
  （11 CRLF＋尾空）1:1 替换守恒。
- 基准哈希动前 sha256sum 实跑一致：War3.exe 487622df…5e0f2／Game.dll e04d1716…0c3a。
- 班中自检红 3 笔全自身笔误：Rust `~` 编译红、assert! 格式串 `{` 未转义、门谓词
  「先取反后移位」手抄错＋「2 人 1 队旗值」场景错（机械对拍当场抓获，按证据改期望，
  实现零改动——手抄公式须机械对拍纪律第五例），修正后全绿。

## 账目

- docs/evidence/e0287.md 消费注记四（纯 LF 追加 659→705 行）。
- .zcode/plans/menu-parity-ledger.md R200 节（纯 LF 追加 3337→3391 行）。
- docs/tracks/tr-prefs.md 前沿行 1:1 替换（CRLF 守恒）。
- 本任务记录（新件纯 LF）＋新套件一件。
- EVIDENCE.md/TRACKS.md 不在文件域（索引 token 归收班窗，R186/R189/R224/R242 先例）；
  evidence_index_format 未跑＝索引表未动。
- 零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零
  unicorn；他窗在途件（render walk/mod、tick_exec/state.rs、audio.rs、
  audio_sm_console_e0279.rs、tests/common/native_ledger.rs、WSIM-EV11 ws18 系
  evidence、plan-sess_30216a08）零触碰零卷入。
