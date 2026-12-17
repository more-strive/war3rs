# BATTLE-WRITABLE-KNIFE（2026-12-17）——tr-battle 重建可写刀行，让轮询调度看到对局界面的未消费写码件

用户令（2026-12-17 当面）：近期全是取证、进入游戏界面还有很多内容没写码；证据已齐的件应转写码，并让自动化轮询能识别。

## 目标

给 `docs/tracks/tr-battle.md` 重建「可写刀」行，使轮询调度的进度摘要脚本能列出 battle 轨的未消费写码件。

## 背景（本窗只读核对）

- 对局链台账 R355–R461：取证轮 80、写码轮 16；12-15 起 `ev(` 类提交每日 60–97 笔。
- 轮询每 15 分钟跑 `.local/auto-dispatch/watch_digest.py` 取进度摘要。脚本对轨道档只读 **HEAD blob** 的 `可写刀／待取证／认领` 标签行（同标签取文件里最后一行）；battle 轨自 2026-11-23 归档后没有可写刀行，脚本对 battle 的「前沿」取第一条「已取证」行，摘要里从未出现 battle 可写刀——调度选面第 1 优先级（未消费可写刀→写码窗）对 battle 一直无件可选，只能落到第 2 优先级（台账末节沿留→取证窗）。
- 摘要格式约束：可写刀行超过 370 字只留前 110 字，再补含关键词（未消费／沿留／可写…）的分句。

## 证据 ID（三件的证据面，均已在档）

- ① E-0333 增补 CMD-BAND-EV／CMD-BAR-EV2–7（battle R421–R428）；R348 纯核 `game_hud/{cmdbar_bind,cmdbar_icon,simple_button}.rs`
- ② E-0328 增补四③（引擎侧 `ShowInterface` 体级与显隐写入面）；状态面 `world_runtime::misc_ui_flow::dialog_text`（`CinematicUiState`）
- ③ E-0333 增补 MINIMAP-NORMBOX-EV2 §A4（与 `minimap_pan_target` 对接契约）；`game_hud/minimap.rs` 头注「NormBox/m72c＝显式输入沿留」

## 资源／REA 依赖

无。零 REA job、零 War3.exe、零运行期探针、零视觉判读。

## 未决项

- 三件均为待消费。写码窗消费后按 TRACKS 维护纪律在本行移除该刀或改注「落码待验」。
- ①的按钮内容写边四体（`FUN_6f4a12b0`／`6f4af640`／`6f528cb0`／`6f570190`）与 `FUN_6f35a010` 仍未取证（battle R428 沿留①②），不在本行，属配套窄取证面。
- `tr-battle.md`「前沿与下一入口」行未动：摘要脚本对 battle 不读该行（正则要求标签后直接冒号，而该行先跟全角括号；且脚本优先取第一条「已取证」行）。
- 任务/排行榜/多面板/计时器对话框的屏上呈现、聊天/消息文本区（CTextArea）是否已消费，本窗未逐项核对，未列入。

## 实现范围

仅 `docs/tracks/tr-battle.md` 增一行（329 字，插在「待取证」行前）＋本记录。零 crates、零证据档；EVIDENCE.md／TRACKS.md 索引 token 零触碰。

## 验证结果

- 三件现状（HEAD 现读 `git grep`）：`game_hud` 与 `game_client` 对 `show_interface|ShowInterface|EnableUserUI|misc_ui_flow` 仅 `aunp_factory.rs` 的 `tech_upgrade` 一处（无关）；`cmdbar_bind|cmdbar_icon|simple_button::` 在模块外零消费方；`minimap.rs:81`「NormBox/m72c=显式输入沿留」。
- 提交前构造校验（`.local/battle-wn-20261217/build_blob.py`）：自 HEAD blob 纯 LF 构造，抽掉插入行逐字节还原 HEAD；摘要脚本自身 `TRACK_LABEL_RE`／`pick(110,260)` 模拟——标签命中、329 字完整入摘要零截断。
- 提交形态：`window_stage.py commit`，`PATH=BLOBFILE`＋显式 `--base`（构造时 HEAD），CAS 失败即重建重试。
- 纯文档刀，全量测试不适用。
