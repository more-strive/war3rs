# MENU-E8-W（2026-12-09，菜单线消费裁决窗，菜单台账 R152）：E-0337 E8 可选面裁决——不落，维持沿留（纯文档零行为码）

## 目标

裁决 `docs/evidence/e0337.md` 消费注记二之后的「增补（MENU-E0337-EV2，R145）」节交付的 E8 可选面（提交 `8a0166e4`）：

- **E8-a**（弹窗面可承载件）：三键取串站点桥接（getstr FETCH_SITES 增 SOUND_BASESERVICES_FAILED／SOUND_3D_PROVIDER_FAILED／SOUND_BASESERVICES_FELLBACK 三行）＋ `DialogWar3Face` show(mode=1, kind=0, callback=None) 形状。
- **E8-b**（触发条件边界）：原版 state2 位缺两臂＋FELLBACK 臂；两种合法承载＝(i) 弹窗面不落（默认）／(ii) 以「音频后端能力评估失败」等价事件触发（产品自定语义，登记偏离）。

裁决纪律：先查库核对产品 `audio::director` 与菜单弹窗承载面实况；产品确无 CSoundManager 等价承载＝E8 不落、维持沿留、只在 e0337.md 追加消费注记三（纯文档收班）；认有可落面才写证据契约与验收后落码。禁止为落码而落码。

## 开工核

- 开窗 HEAD `50d1b728`，`git fetch` 后 `origin/main` 同值；工作树开工时干净。`War3.exe` sha256 `487622df…e5e0f2`／`Game.dll` sha256 `e04d1716…0d0c3a` 核符。
- 任务书引用提交 `8a0166e4`（MENU-E0337-EV2，R145）是 HEAD 祖先，在 main 可见。
- **命中即停核查：未命中**——`git log` 近 40 笔、`docs/evidence/`、`evidence/summaries/`、台账、`.zcode/plans/` 全查，E8 仅见于 R145 契约两行与 R145 任务记录；无他窗裁决/消费。
- 号位：菜单台账 HEAD 末节＝第 150 轮；并行窗 MENU-CHAT-HIST-W（`.zcode/plans/menu-chat-hist-20261209.md`）在途认 **R151**——本窗按任务书取 **R152**，提交前重读 HEAD 末节核定。
- 共享档行尾基线（HEAD blob）：`e0337.md` LF（CR=0）、台账 LF（CR=0）、`EVIDENCE.md` CRLF（CR=394）、`TRACKS.md` CRLF（CR=262）；四件盘面＝HEAD。
- 在途他窗件零触碰（`git status` 逐项判归属，均非本窗件）：开工时为 `docs/evidence/e0325.md` 与 `menu-chat-hist` 任务记录；收班时扩至多窗在编辑的 `crates/war3/src/{font,glue,menuflow,script_runtime}/**`、`crates/war3/tests/menu_*`、`docs/evidence/{e0253,e0264,e0300,e0325}.md` 及未跟踪的任务记录／探针（`menu-chat-hist`／`menu-chat-layout-ev2`／`battle-unit-create-w`／`worldrender-splat-height-ev2`／`probe_e0333k_*` 等）。

## 证据 ID 与查库先行（零重复取证、零 REA job）

- **E-0337**（宿主档）：R141 §④（`FUN_6f339df0` 重建＝能力位 `DAT_6fbe5d74|=1/|=2`；`FUN_6f339d80` 能力位读；`FUN_6f339510=DAT_6fbe5944&1`）＋增补（EV2）§① state2 全形＋E8 契约。
- **E-0289 事实②**：Options 槽11 覆写体 `FUN_6f298040`＝`+0x168` 三态状态机；case0xa＝`FUN_6f2986e0` 置 `+0x168=1` 一次性门。
- **E-0064 事实③**：槽11＝渲染前覆写（Options＝状态机＋`FUN_6f023e00` 偏好读）——FETCH_SITES 屏 3 (case None) 行的出处。
- **E-0283 增补事实⑨**：`DAT_6fbe5d74` 写站按址钉（`=0`@0x6f339e6f／bit0 OR@0x6f33a00b／bit1 OR@0x6f33a033），全在重建体 `FUN_6f339df0` 内；事实③⑧＝`FUN_6f3262e0` 调试门读站。
- **E-0246／E-0129**：`FUN_6f090b00`＝按名取串原语；屏乐装载失败旗 `DAT_6fb69494`＋0.08f 定时（`chain::SCREEN_MUSIC_TRACK`）。
- **在库 raw 机械对拍**（零新 job）：
  - `evidence/raw/out-20261209042709-e0337ev2b-popup-face-b37x.json`（sha256 `209453cc…b5c3`）：`FUN_6f298040` 伪码 ev_dd66365a…／asm ev_e47a33be…——state2 两取串站（`CALL 0x6f090b00`@0x6f298113 键 1|2、@0x6f29815a 键 3）、两显示站（`CALL 0x6f29e8f0`@0x6f29812d／@0x6f298174，(kind 0, callback 0, p3 0, p4 4, p5 1)）、`CALL 0x6f339510`@0x6f298141、`CALL 0x6f339cd0`@0x6f298179、`CALL 0x6f025a70`@0x6f298185、`CALL 0x6f0b41a0`@0x6f298191。
  - `evidence/raw/out-20261209032613-e0337eva-leftovers-e03v.json`（sha256 `24edc791…a465`）：`FUN_6f339d80`＝`return DAT_6fbe5d74;`（ev_98bddc8f…）；`FUN_6f339df0`（ev_4314ef5c…）内 `DAT_6fbe5d74 = 0`→`|= 1`→`DAT_6fbe5944 &= ~1`→`FUN_6f32b0c0`≠0→`|= 2`；`FUN_6f33d380`（ev_45dc601d…）只写 `DAT_6fbe5944 &= ~1`，对 `DAT_6fbe5d74` 零写。
  - `evidence/raw/out-20261209013318-e0337c2-provider-wpkf.json`（sha256 `1cd0df2c…b805`）：`FUN_6f339510`＝`return DAT_6fbe5944 & 1;`（ev_97bea6f6…）。
- **EV2 摘要复核**：`evidence/parsers/probe_e0337ev2_residues_static.py`（纯静态件）本窗复跑双跑 **47/47 PASS**，`probe-only sha256 726c47b53fe84bea43b7cefbb5b31c9dc14a9f441135ab31b196bb297d741293`＝在库 `evidence/summaries/e0337ev2-residues-static.txt` 逐位同。

## 产品面实读（裁决依据）

- **音频**（`crates/war3/src/audio.rs`＋`audio/{backend,director,pool,pooled_playback}.rs`）：`AudioBackend` trait 仅 `play/stop/set_volume`；`AudioDirector` 十字段无能力位；生产后端 `AudioBackendBox::{Null,Recording}`（`menuflow.rs:286`、`menuflow/assemble.rs:743`）皆非输出后端（真设备归 TR-HARNESS）；全仓检索 `6fbe5944/6fbe5d74/6f339d80/6f339510/6f339df0/6f33d380/CSoundManager` 零行为承载（相关者仅注释与登记文案：`audio/pooled_playback.rs:340` E-0283 调试位注记「该面未建模不造」、`glue/popupface.rs:152/171` 与 `glue/cases/main_menu.rs:55` 的站点说明串）。
- **弹窗**：`GlueMgr::show_war3_dialog`（`glue/screenmgr/route.rs:483`）→`DialogWar3Face::show`（`dialog/face.rs:123`）已承载 mode1 形，生产消费者 `runtime::show_lan_error`（`menuflow/runtime.rs:1851`）；`request_popup(3, None)` 零生产调用方（仅测试）。FETCH_SITES 屏 3 (case None) 既有行（`glue/popupface.rs:166`，`keys: &[]`／`display: Unverified`／buffer 0x200）即槽11 state2 取串站；屏 3 行数锁＝1（`tests/pages_vertical_e0008_e0101.rs:161`）。
- **提供者选择**：`OptionsWidgetsState::apply_popup_pick`（`menuflow/options_widgets.rs:1112`）ProviderMenu→`PrefEdited{0x17,选中,case 0xa}`＋`pick_item`；`menuflow/runtime.rs:1236` 即时 `prefs.write_int`＋`ok_values` 镜像＋case 0xa 直发＝原版合流臂（偏好写 0x17＋列表选中）。

## 裁决

**E8-a／E8-b 均不落；E8-b 取承载 (i)。** 理由五条（详档＝e0337.md 消费注记三核①–⑤）：

1. 触发三输入产品零承载——不可评。
2. 等价事件无证据依据：现有失败信号（`Rejected`／`AudioPoolError`）属装载/播放面；映射到提供者弹窗＝经验设计，且 Null 后端下恒发、Recording 后端下恒不发＝取决于测试后端选择的产品构件行为。
3. 显示形已承载但不是可落面：弹窗面＝触发＋取串＋显示，缺触发无可达路径；「注入能力位的纯核」＝无生产调用方代码且 FELLBACK 旗置位站未钉。
4. E8-a「增三行」形不可直落：原版是两处取串站，忠实形＝既有屏 3 行补三备选键＋`DialogChain`；增三行会破行数锁且三分之二行不可达。
5. 可达合流臂既有承载，零缺口。

**附带登记两项**：

- **勘正**：EV2 §①「承载边界定谳」句两字并书（以 `DAT_6fbe5944` 概称能力位，并把拆除体 `&=~1` 列为能力位写站）。修订读法＝能力位字 `DAT_6fbe5d74` 写站全在重建体；拆除体只清 FELLBACK 旗 `DAT_6fbe5944`。结论面不变。任务书摘要「DAT_6fbe5944 bit0/bit1 缺位测」同承此并书。
- **新未决 U-E8-①**（归音频域取证窗）：`DAT_6fbe5944` bit0 置位站未钉（全库仅三 raw 命中皆为读/清；清零后首调用 `FUN_6f32b0c0`＝候选宿主，体未取）。

## REA 依赖

零 REA job、零桥调用、零 War3.exe 启动/attach、零运行期探针、零视觉判读。仅读在库 raw／摘要，并复跑纯静态探针一次（双跑）。

## 未决项

- U-E8-①（见上）——本窗新登记，交音频域取证窗。
- R141 残余①（`FUN_6f0475a0` 设备查询族）、E3 设备重切运行期面：维持原登记，本窗不涉。
- 旁系 E-0114 case0x18 同能力位族弹窗：同因沿留，归 E-0114 域，本窗不裁。

## 实现范围

纯文档：`docs/evidence/e0337.md` 消费注记三＋`docs/EVIDENCE.md` E-0337 行开发/增补 token＋`docs/TRACKS.md` 台账末节索引菜单行（150→152）＋菜单台账 R152 节＋本任务记录。零 `crates/`、零行为代码、零新 E-ID。

**再入场条件**（三者同时满足）：(1) U-E8-① 闭合；(2) 产品取得能力位等价承载的真机侧来源（真设备音频后端与能力评估模型＝TR-HARNESS 域，「非 Miles 后端如何对应 bit0/bit1」届时另行裁决）；(3) 屏 3 取串站按「既有行补三备选键＋显示链」形与触发同刀落。

## 验证结果

- **EV2 探针复跑**：`evidence/parsers/probe_e0337ev2_residues_static.py` 双跑 **47/47 PASS**，`probe-only sha256 726c47b53fe84bea43b7cefbb5b31c9dc14a9f441135ab31b196bb297d741293`＝在库摘要逐位同（纯静态件，零 REA job）。
- **`cargo test --workspace --test evidence_index_format`**：`test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s`，EXIT=0。两处基准同读数：
  - 隔离树（`.local/menu-e8-adjudication/iso`＝`git archive HEAD 50d1b728`＋本窗 EVIDENCE.md 增量，独立 target）：首跑 4 passed／1 failed——「链接_格式与详情档在档」红，原因是隔离树只取了 `docs/EVIDENCE.md`、未带 `docs/evidence/` 详情档（本窗搭建缺件，非索引行问题）；补齐 `docs/` 后 5/5。
  - 主目录：首两跑 EXIT=101＝他窗在途破编译（attempt 1 `font/markup.rs:480/594` E0061/E0063；attempt 2 `ChatFaceHandles` E0425/E0433、`LanChatroomState.chat_lines` E0609——并行窗 MENU-CHAT-HIST-W 编辑中），按纪律不代修；attempt 3（18:55:29）5/5。
- **`cargo check --workspace --all-targets`**：EXIT=0——隔离树 `Finished dev profile in 1m 10s`；主目录 `Finished dev profile in 23.79s`（含他窗在途改动，参考数）。
- 聚焦口径，**全量未跑**（多窗口令 2026-12-05；纯文档窗零 `crates/` 触碰，无新增套件、无同域回归套件需跑）。
- **共享档行尾**（提交前逐件回读）：EVIDENCE／TRACKS CRLF 守恒（CR=394／262）、e0337.md／台账 LF 零 CR——读数见提交信息与台账 R152「登记」行。

## 过程注记

- 开窗后 HEAD 被他窗推进一次：`50d1b728`→`619841c3`（对局线 HEROMISC-W2，仅动 `docs/TRACKS.md` 对局行／对局台账／`e0308.md`）。本窗共享档增量全部在提交时从当时 HEAD 字节重建（`docs/EVIDENCE.md` 两 HEAD 同字节，本窗增量 blob sha256 不变＝`f17fd0d7…ed8f9`）。
- 任务书括注「BLOBFILE 自 HEAD 字节构造（纯 LF）」：`docs/TRACKS.md` HEAD blob 为 CRLF（CR=262），按既有口径 CRLF 守恒（整文件翻转＝行尾事故）；`e0337.md`／台账纯 LF。以实读为准。
- 任务书摘要「DAT_6fbe5944 bit0/bit1 缺位测」承 EV2 承载边界句的两字并书，勘正见 e0337.md 消费注记三。
