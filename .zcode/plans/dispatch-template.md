# 派工提示词模板（2026-12-01 起；瘦身版任务书引用本档）

窗口任务书开头固定一句：**「先读 .zcode/plans/dispatch-template.md『窗口公共段』并照做；本节未列的纪律以该档与项目记忆为准。」** 以下内容不再逐窗内嵌。

## 窗口公共段（每窗适用）

### 开工
1. 先完整读项目记忆 war3rs-window-common-prompt（身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 `C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md`。找不到就停下报告用户，不要凭印象补纪律。
2. 开工三核对：`git fetch` 后 HEAD=origin/main 且工作树无他窗在途改动；目标二进制哈希（Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`）；对应台账末节确认「下一刀」未被动过、证据档无更新增补。

### 方法（取证窗）
- 查库先行：`docs/evidence/` 全文＋`evidence/summaries/`＋`evidence/` 下 raw，不能只查 rawindex；命中即引用既有证据 ID，不重复取证。
- 零桥 capstone：`evidence/parsers/zero_disasm_cs.py`／`zero_disasm_func.py`／`zero_disasm_site.py`；函数边界沿 `probe_e0250e_cells.py` 规则；零站结论用全 .text 字节扫描并留脚本。执行对拍用 `uc_emu32.py`（先过 `--selftest`）；双真本体台先例＝`probe_e0306b_layer_wordtable_emu.py`（Game.dll＋Storm.dll，含 Storm 静态初始化与名表原语真体）。
- 脚本入 `evidence/parsers/`，摘要入 `evidence/summaries/`，双跑同哈希；探针 `--write` 自检不过即拒写。
- REA 桥冷不阻塞；桥若被用户预热才补待桥项（Ghidra 伪码/xrefs）。

### 红线（通用）
- 取证窗：负结论须两个独立通道；读 asm 得出的式子一律 `uc_emu32` 真实字节对拍后入档（2026-11-27 立规）；运行期读数只写配方不执行（执行须用户另行批准并归他机）；不解释读数、不做视觉判读、不调参数、不重打预览包；零 `crates/` 行为码（语料测试可加，加载函数只在 MPQ 缺席时 skip）。
- 写码窗：先写测试后写行为码；契约外的值一律不填，遇证据空洞在任务记录登记（地址＋所需输入输出）不投 job；预期值取摘要/探针机械生成，不手抄；既有向量全保持，被证据推翻的旧锚逐处注明依据；共享文件开工与每次提交前 `git diff` 核对、只提交自己增量；超 1000 行文件新增逻辑落子模块；f32 常数按值定义、位型只进断言。
- 全窗：CRLF 文件（如 `render/mod.rs`）按既有行尾写，rustfmt 后按字节核行尾。

### 验证
- 取证窗：零行为代码不跑全量；改了 `docs/EVIDENCE.md` 索引行就跑 `cargo test --workspace --test evidence_index_format` 须绿；任务记录如实写聚焦口径。
- 写码窗：定向套件（新测试＋同域回归 grep 取全）＋`cargo check --workspace --all-targets`＋单文件 rustfmt；触及字体/图集/屏出字面另跑 fontraster 特性门；收班正式数＝`./war3rs.ps1 test` 与 `build`——本窗独占写码时主目录直跑；他窗在途改 `crates/` 则隔离树（`git archive` 最新 main＋本窗文件叠加，放 `.local/` 下，testdata 用 Junction），任务记录注明基准。

### 账目
- 证据档文末追加消费注记/增补节（他档原文不删，勘误候选表＋改述注记）；`docs/EVIDENCE.md` 对应行只改增补列 token/开发列；台账只在文末追加（轮号按末节顺延）；`docs/TRACKS.md` 只动自己那几句；README 只按实测读数改。
- 共享文档提交前重取 HEAD，只改自己那句；冲突 fetch 后重放；台账轮号撞了按先落提交保号、后到让号。

## 派工档骨架（写新批次文件照抄结构）
标题（YYYY-MM-DD 第 N 批）＋用途句＋快照（HEAD/origin 同步与否、代码面提交号、最近全量门数字）＋前件指针＋「派工前须知」（给用户，不贴）＋每窗一段瘦身任务书＋候选池＋总验收。
瘦身任务书每窗只写六件：①身份与任务一句话（含任务记录文件名）＋模板引用句；②权威契约/问题指针（档名＋节名，逐字照办；被作废读法点名）；③本窗特有的范围与红线；④验收来源（摘要节号/草案验收号）；⑤文件面与撞面（不碰清单）；⑥验证基线与是否独占写码。
