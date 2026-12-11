# EVIDENCE-INDEX-W2 EVIDENCE 索引欠行补登窗任务记录（2026-12-12，登记面纯文档窗）

## 目标

acc0b428（EVIDENCE-INDEX-W 索引欠行补登窗）之后新欠行补登＋`docs/TRACKS.md` 台账末节索引指针同步。零 REA job、零新 E-ID、零 crates/ 触碰。

## 开工对账

- 动前基准哈希 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- DAG 核对：acc0b428（索引补登，远端）→ 12dc7972（render 用户窗，远端）→ 与本地 4754a829（WSIM-EV9）合并 99151e74；`b46f1acf`（ERRATA-W R197）为 acc0b428 祖先＝其索引面已入 acc0b428 扫描域。
- `git diff --name-only acc0b428 HEAD` 树 diff：`docs/evidence/` 仅 e0231.md；台账仅 battle-parity-ledger.md；轨道档仅 tr-battle.md；EVIDENCE.md/TRACKS.md 零变更（WSIM-EV9 明记「索引 token 归收班窗」）。

## 欠行清单（盘面 diff 实际；权威链＝台账账目行→详情档末节节名→索引行窗口码 grep 零命中）

1. **E-0231 增补列欠 WS29 token**（已知欠）：battle 台账末节 R242（2026-12-12 WSIM-EV9 对局线纯取证窗）＋e0231.md 末节「增补 WS29」＝臂内九件/内层两件/句柄原语对/三键串形勘正候选；行内 grep `WSIM-EV9`/`WS29` 零命中。实登。
2. **E-0325 增补列欠「勘误裁定一」token**：menu 台账 R197（ERRATA-W）→ e0325.md 末节 `## 勘误裁定一（2026-12-11，ERRATA-W…）`；行内 grep `ERRATA-W` 零命中。**acc0b428 提交信息②声称已登「E-0325（…＋ERRATA-W 勘误裁定一＋…）」但其 EVIDENCE.md 实改 diff 无此 token＝执行缺口**，本窗补齐。
3. **E-0108 增补列欠「勘误」token**：e0108.md 末节 `## 勘误（2026-12-11，ERRATA-W…）`（MENU-FOCUS8-W 勘正候选三件之 (b) 裁定落档）；行内 grep `ERRATA-W` 零命中；acc0b428 ② 未列＝漏检。实登。
4. **TRACKS.md 台账末节索引对局行 R241→R242**：台账真身末节＝R242（2026-12-12 WSIM-EV9）；菜单 R197／渲染第73轮（W9，SPLAT-STRIP-W9）／音频轮19（AUDIO-W5R）三行与台账现势一致＝零触碰。

## 不登判定

- render 12dc7972 用户窗（lightning_strip 拆分＋script_runtime/测试修复＋popup-zorder-w、gameclient-string-heap 任务记录）：零 `docs/evidence/` 写入＝无档边不登（acc0b428 ③ 先例「开发列不得推断」）。
- audio 轮19（E-0279 AUDIO-CAT-W/W5/W5R token）、渲染第73轮（E-0313 W8/W9 token）已由 acc0b428 登记在行＝零欠。
- font/fdf 线：acc0b428 后零详情档变更＝零欠。
- 在途窗 WSIM-EV10（ws17a/ws17b job＋e0231.md/e0247.md 工作树 M）／MENU-EV19（probe_menu_ev19）／AUDIO-EV6（probe_e0279f）尚未收班＝其索引 token 归收班窗，勿预登。

## 实现

- `docs/EVIDENCE.md` 三行增补列 python 二进制整读整写（CRLF 守恒），整格预算按瘦身纪律④「窗口码/注记号/日期全保留、仅收描述关键词」压缩：
  - E-0231：压「WSIM-EV4–EV8B＝WS12–WS28 六窗定谳」→「…定谳」（-2）＋追加段 `WSIM-EV9 WS29＝臂内九件·内层两件·句柄原语对·三键串形勘正候选（12-12）`（45 字）＝格 115→159。
  - E-0325：压「消费注记五（CHATWRAP-W）串体/截断/携色落码」→「消费注记五（CHATWRAP-W）」＋「增补六注记八（MENU-SCROLLBTN-W 布点/重复落码）」→「增补六注记八（MENU-SCROLLBTN-W）」（合计 -18）＋追加段 `ERRATA-W勘误裁定一（12-11）`（20 字，无空格形＝AUDIO-EV2增补⑥-⑨ 行内先例）＝格 157→160 整。
  - E-0108：直加 `ERRATA-W勘误（12-11）`（17 字）＝格 17→35。
- `docs/TRACKS.md`：对局行末节格 R241（WSIM-W6）→R242（WSIM-EV9），只改末节格（acc0b428 ⑤ 先例）。

## 验证

- `cargo test -p war3 --test evidence_index_format` 实跑：`test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s`。
- 行尾守恒：EVIDENCE.md 动前/动后双查 CRLF 396／bare LF 0；TRACKS.md CRLF 78／bare LF 0。
- numstat：EVIDENCE.md 3/3、TRACKS.md 1/1。
- 全量未跑（多窗口令 2026-12-05）。

## 未决项／沿留

- E-0325 增补格 160 整＝零余量：下次该行增补须先按瘦身纪律迁段（e0325.md「索引行迁移」节，归归属窗）。
- E-0231 增补格 159 余 1。
- E-0325/E-0315 两处 ERRATA-W token 形（无空格 vs 「ERRATA-W 勘误登记（12-10）」带空格）不统一＝既有行不动，仅登记。

## 文件域

本窗仅触碰：`docs/EVIDENCE.md`、`docs/TRACKS.md`、本任务记录。他窗在途件零触碰零卷入：crates world_sim_sub 三件＋battle_wsimsub_e0231.rs（M）、e0231.md/e0247.md（M）、ws17a/b／menu-ev19／e0279f 探针 job/raw/摘要（未跟踪）、plan-sess_30216a08（未跟踪）。
