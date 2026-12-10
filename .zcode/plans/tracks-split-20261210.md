# TRACKS.md 拆两级窗（2026-12-10，纯文档窗）

## 目标
`docs/TRACKS.md` 402KB（260 行，最长单行 76KB）超载，按 EVIDENCE.md 两级制先例拆为「索引＋轨道详情档」。

## 实现范围
- `docs/TRACKS.md` 重写为纯索引（402KB→15.3KB／79 行／最长行 813 字）：用法（grep 路径迁 `docs/tracks/`）、维护纪律（新增「轨道详情档」条；流水禁令改为「索引与轨道档均不追加」）、轨道总览（一句话行，巨格行瘦身：TR-GLUE/RENDER/ASSET/HARNESS/BATTLE 五行重写，其余九行逐字节保留）、台账末节索引（巨格三行瘦身，末节按四本台账真身回填：menu R165、battle R216、worldrender w44 第56轮、audio 轮 15；audio 行保留原文）、待核清单（原样＋新增行 8）、未归线暂存（原样）。
- 新增 `docs/tracks/tr-*.md` 14 份轨道详情档：原「## TR-*」节整体搬迁为 `# ` 标题档，节体逐字节保留；每档头部注明拆分基点 HEAD=937108e2 与「本档为唯一载体」纪律。
- `docs/tracks/tr-battle.md` 尾部追加「总览行轮流水」存档节：原总览表 TR-BATTLE 行 76KB 原文（新轮在前；表格列结构已被轮流水追加破坏），逐字节迁移，注明新轮不写此处。
- 新增 `docs/old/TRACKS-archive-20261210.md`：被瘦身巨格行原文归档（总览 5 行＋台账 3 行）。
- `AGENTS.md` 入口指针补「轨道详情档在 docs/tracks/」；`docs/PROMPT_AUTONOMOUS_LOOP.md` 四处指令改 `docs/tracks/` grep 路径与目标轨道档。
- 待核清单新增行 8：`tr-battle.md` 轨道节前沿行（R125，12-06）与迁入总览行流水末轮（R216，12-10）不同步，归属=对局窗收刀时按台账重写。

## 工具与审计
- 拆分脚本 `.local/tracks-split-20261210/split.py`（保留在 .local，不入仓）；原文件备份已清理（可由 `git show HEAD:docs/TRACKS.md` 复原）。
- 内容守恒审计：原 260 行逐行比对新产物（索引＋14 轨道档＋归档），缺失行恰 23 条＝本窗有意改写集（用法 4＋纪律 2＋总览 intro/表头 2＋台账 intro 1＋节标题升 `#` 14）；巨格原文行全部在归档档命中。
- EOL：新档纯 CRLF（与原 TRACKS.md 一致）；PROMPT_AUTONOMOUS_LOOP.md 保持 HEAD 原状（纯 LF）。

## 证据 ID / REA 依赖
零 REA job、零新 E-ID、零 War3.exe、零 crates/ 触碰、零运行期探针。纯文档重组，不改证据事实。

## 验证结果
- `cargo test --workspace --test evidence_index_format`＝**6 passed; 0 failed**（隔离树读数：`git archive HEAD` 选路径＋本窗文档覆盖＋温 target `.local/menu-w10-iso/target`；主目录 lib 被他窗在途 `unit_anim/lifecycle.rs` E0308 阻塞，按纯文档窗隔离树配方出正式读数；全量未跑〔多窗口令〕）。
- grep 快速路径：`grep -rl "可写刀|待取证|前沿与下一入口" docs/tracks/` 各 14/14 命中。
- 隔离树已拆除（重解析点扫描为零；无 testdata Junction）。

## 未决项
- 待核清单行 8（tr-battle.md 前沿行滞后两轮时段）归对局窗。
- 台账索引 battle 行此前记 R125、总览行流水记至 R216 的漂移由本次按台账真身回填修正；后续以台账正身为准。
