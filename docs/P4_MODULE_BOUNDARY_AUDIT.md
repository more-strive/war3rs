# P4 模块边界盘整——crates/war3 外部依赖面与导出面审计

- 性质：**只读审计报告**，不实施任何改动（Cargo.toml/src 只读）。认领依据见 `docs/evidence/e0037.md` 尾认领块（线四刀面三）。
- 时点：2026-11-12。**工作树含他窗在途**（快照见 §6），计数类结论以 HEAD 已收口面为准、在途模块标注「含在途段」；在途内容不作结论依据。
- 数据来源：`git show HEAD:crates/war3/Cargo.toml`（HEAD 基线，实测无 `[dev-dependencies]` 段）；src 全 80 文件 43,740 行（工作树时点，含在途）；死重扫描两轮命令与结果见 §4。

---

## 1. 外部依赖面清单（HEAD 基线逐项）

HEAD `crates/war3/Cargo.toml`：`[dependencies]` 5 项（4 精确钉版），**无 `[dev-dependencies]`**。逐项审计：

| 依赖 | 版本/门 | 消费方（实测） | 用途与证据 | 收敛判定 |
|---|---|---|---|---|
| jpeg-decoder | `=0.3.2`（无门） | `blp/mod.rs` 唯一 | BLP1 JPEG 路解码（E-0051）；像素哈希回归锚随解码器 IDCT 舍入变，故精确钉版（Cargo.toml 注记） | **不可收敛**——证据验收依赖该具体实现；升级走独立刀 |
| windows-sys | `0.59`（optional，`win32` 门，默认关） | `window/win32.rs` 唯一 | 窗口/设备链真后端（E-0078）；feature 四门（Foundation/Gdi/LibraryLoader/WindowsAndMessaging） | **不可收敛**——默认关=构建卫生；feature 门即收敛面 |
| wgpu | `=30.0.1`（optional，`render` 门，default 含） | `render/{adapter,params,quad,shell,texture,mod}` 六文件 | 渲染后端（ADR-0002；精确钉版=审计定点①） | **不可收敛**——渲染方向本体 |
| winit | `=0.30.13`（optional，`render` 门） | `render/shell.rs`（+在途 `harness/render_runner.rs`） | 窗口/输入/事件循环（ADR-0002 方向档） | **不可收敛**——同上 |
| pollster | `=0.4.0`（optional，`render` 门） | `render/shell.rs` 唯一 | wgpu Future 原生同步桥（Cargo.toml 注记：wgpu 30 官方示例同款） | **不可收敛**——三行级桥，无可替换收益 |
| （sha2） | `=0.10.9`（optional，`harness-render` 门） | `harness/render_runner.rs` | **他窗在途**（TR-HARNESS；Cargo.toml/Cargo.lock 工作树在途 diff 实测，非 HEAD 基线） | 本报告不结论；收口后可复扫 |

**零依赖强度（现状 strengths，须维持）**：核心解析面 21 模块（mpq/fdf/pe/prefs/loader/boot/gamemain/loadsrc/imports/rtti/storm/profile/save/assetreg/font/audio/devchain/dialog/frametype/uidref/blp）零第三方依赖（std-only）。SHA-256/JSON 等自足实现有先例与理由：`tests/common/mod.rs` 头注「测试间不引依赖」；harness 内置严格子集 JSON 解析器（Cargo.toml 注记：拒绝 serde_json 的 `PartialEq<Value>` 名字解析推理污染实证，E-0103）。

## 2. pub 导出面盘点

### 2.1 库根形态

`lib.rs`：24 个无条件 `pub mod` + `harness`（feature 门）/`render`（feature 门）两个条件模块；**lib 根 `pub use` 计数=0**（实测）——扁平模块命名空间（消费者走 `war3::mpq::…` 全路径），无门面再导出层。这是全 crate 一致的现行惯例。

### 2.2 各模块 pub 项计数（工作树时点实测；`^\s*pub (fn|struct|enum|const|trait|type)` 口径）

单文件模块：assetreg 231 / save 212 / devchain 198 / font 178 / prefs 80 / framedef 52 / boot 44 / blp 34 / loader 30 / dialog 25 / gamemain 11 / frametype 13 / pe 9 / rtti 9 / loadsrc 69 / profile 8 / storm 8 / uidref 8 / audio 4（内含 chain/global/mss/strings 四内联 `pub mod`）/ imports 5 / lib 26。
目录模块：glue 434（14 文件）/ fdf 274（12 文件+在途 cframe.rs）/ window 195（11 文件）/ mpq 161（6 文件）/ harness 77（含在途 render_runner.rs）/ render 75（8 文件）。
合计约 **3,2xx** 项（扫描两轮 3172/3281，口径差异见 §4）。

### 2.3 再导出（pub use）点清单（全部实测）

| 位置 | 再导出内容 | 评价 |
|---|---|---|
| `mpq/mod.rs` | `crypt::{CryptTable, TableKey}` | 收敛：把子模块核心类型提为模块根，惯例一致 |
| `render/mod.rs` | adapter/params/present/quad/shell/texture 六组选择性类型+常量；**`pub use wgpu::{…10 类型}` 选择性 + `pub use pollster; pub use wgpu;` 整 crate** | 整 crate 再导出=全 crate 最宽泄漏面；头注有明示理由（S1 起无头验证路径需更宽类型面，上游只挂 war3 门面）——现用可接受，见建议 R4 |
| `window/mod.rs` | backend/{…}/contract::{icon_slot,Mode}/pump/{…} | 惯例一致 |
| `window/win32.rs` | `cfg(win32) pub use imp::Win32` / 否则 `pub use imp_stub::Win32` | 双后端同名面，编译期切换，惯例一致 |
| `window/observer.rs` | `pub use targets::{…}` | 惯例一致 |
| `harness/mod.rs` | render_runner/diff/driver/json/scenario/schema 六组（**含在途段**） | schema 单一定义点=war3-recorder 双端同构前提（E-0107） |

### 2.4 死重扫描（无外部引用的 pub 项）

方法学：对 `crates/war3/src` 全部 `.rs` 逐文件提取 `pub fn/struct/enum/const/trait/type` 项名（两轮合计 3172/3281 项），在 `crates/war3/src`+`crates/war3/tests`+`crates/war3-recorder/src`+`crates/war3/examples`（2026-11-12 工作树；tests/examples 含他窗在途未跟踪文件）中查该名在**本文件之外**的出现；第二轮剔除纯注释行后复扫。**结果：两轮死重均为 0**——抽出的每个 pub 项都在别处被引用（跨模块消费或测试断言）。
抽样复核：save/assetreg/font/boot/loader/prefs 六个单文件大模块（约 663 项）按同一方法逐项核亦零死重；这六文件均非在途文件，等价于 HEAD 口径结论。
结论（保守表述）：**当前不存在可判定的无主 pub 项**；「无消费者导出」类收敛建议失去对象。剩余收敛空间只在**粒度与归属**（§3/§5），不在「删导出」。

## 3. 跨模块依赖边（实测，`use crate::` 口径）

```
pe ← {storm, rtti, prefs, loadsrc, loader, imports, gamemain, frametype,
      dialog, devchain, boot, glue{mod,controls}, fdf{value,dfa}}   ——基座，13+ 消费方
mpq ← {uidref, fdf::tree}
fdf ← {uidref}（Block/Document/Entry/Stmt/Value）
rtti ← {dialog}
gamemain → boot：pub(crate) 复用（text_span/insn_len/thunk_symbol，E-0039 交接）
prefs ← {render::params, render::shell}（RuntimePreferences 偏好初值面）
window ← {glue::evtchain}（GlueEvent/observer 联动）
blp ← {render::texture}（Pixels/U16Format）
render 内部自聚合；harness ← {render::shell/present/params, prefs}（在途段）
```

- 层级**无环**（pe 为底座、mpq/fdf 为数据层、rtti 为元层，UI/窗口/渲染在上）——边界健康。
- 唯一的「子模块反向依赖上层」形：`boot`（上层启动链）复用 `gamemain`（E-0035 门控体解析）的 `pub(crate)` 助手——属证据交接（E-0039 记明「gamemain 只需把三助手开放为 pub(crate) 供复用」），非分层破坏，但**与 loader.rs 内私有同名助手构成双实现**（见建议 R2）。

## 4. 验证记录（实测命令与时点）

- 依赖消费方定位：`grep -rln "jpeg_decoder|windows_sys|winit::|pollster::|wgpu::" crates/war3/src`（结果见 §1 表）。
- lib 根再导出：`grep -c "pub use" crates/war3/src/lib.rs` = 0。
- 死重扫描两轮：全量 `find crates/war3/src -name "*.rs"` 循环 + 名称级 grep（含/不含纯注释行两口径），2026-11-12 执行，结果 3172 项/0 死重、3281 项/0 死重（项数差异=两轮正则对多行声明的计数差，不影响死重判定）。在途未跟踪文件 `harness/render_runner.rs` 被排除出被扫集（他窗半成品不结论）。
- pub 项计数：逐模块 `grep -c` 实测（§2.2 表，工作树时点）。

## 5. 模块边界与证据子系统对齐面

| 模块 | 证据族 | 对齐评价 |
|---|---|---|
| mpq/（6 文件） | E-0006/0007/0043（mod）、E-0093（lookup）、E-0098/E-0044（chain） | 一文件一证据族，对齐最佳 |
| loader.rs / boot.rs / gamemain.rs / loadsrc.rs | E-0034+0037 / E-0039 / E-0035 / E-0132+0138 | 一模块一子系统，对齐良好 |
| prefs.rs（1879 行单文件） | E-0028（静态表）+E-0032（读写契约）+E-0036（运行时）+E-0127（应用分发） | 单文件四证据族，最大增长风险点 |
| storm.rs（8 顶层项+内联 `pub mod registry`） | E-0033（序号表）+E-0038（注册表面） | 双族共文件（内联模块先例，e0038 认领明记「audio.rs 内联模块先例」） |
| audio.rs | E-0129 | 四内联 pub mod（chain/global/mss/strings），对齐良好 |
| save.rs（1187 行）/ assetreg.rs（1381）/ font.rs（1600）/ devchain.rs（789） | 各 2-4 族（E-0067/0082/0092/0112 等） | 单文件多族，文件级膨胀（建议 R3） |
| glue/（14 文件，434 项，最大模块） | E-0004/0008/0009/0029/0064/0090/0094/0101/0102/0108/0118/0192… | 按面分文件（screenmgr/vtables/builders/cases/bnet/netglue/events/evtchain/controls/hostface/overrides/setscreen/gluemgr），对齐可，但文件数与行数（cases.rs 1731/bnet.rs 1647 在途段）持续增长 |
| window/（11 文件） | E-0078/0094/0099/0104/0130/0133/0137/0141/0146 | 分文件对齐良好 |
| fdf/（12+在途 1 文件） | E-0010/0023/0024/0041/0053/0065/0073/0079/0085/0086/0116 | 分文件对齐良好（frontend/cframe 为在途收口段） |
| render/（8 文件）+ harness/ | ADR-0002 切片 S0-S3/E-0107 | feature 门+证据切片对齐 |
| 命名面 | 错误类型 `*Error` 族（PeError/LoadError/EntryError/PrefsError/StormError/ShellError/BlitError/UploadError/HarnessError）命名一致；语料档名拼写 `War3x.mpq`（语料实存）与证据档字符串 `War3X.mpq`（E-0003 表 0x6f950ae8 拼写）大小写两说并存——**证据/语料侧张力**，非导出面问题，如实登记不裁决 | — |

## 6. 他窗在途快照（本报告时点，不作结论依据）

`git status` 中 crates/war3 相关在途（他窗）：`M fdf/{cframe,frontend,slot55}.rs`、`M glue/{bnet,builders,cases,mod,netglue}.rs`、`?? glue/screenmgr.rs`、`M harness/mod.rs`、`?? harness/render_runner.rs`、`M render/{mod,shell}.rs`、`M window/mod.rs`、`?? tests/{glue_bnet_cases_e0118,glue_cases_esc_e0192,harness_consumer_e0107}.rs`、`?? examples/`、`M Cargo.toml/Cargo.lock`（+sha2/harness-render 门）、`M crates/war3-recorder/**`。本报告 §1 表 sha2 行、§2.2 glue/harness/render/fdf/window 计数已标注含在途段。

## 7. 建议清单（不实施，供后续窗口按证据需求取用）

- **R1** 维持 lib 根扁平命名空间与零门面 re-export 惯例（现状态健康，勿引入门面层）。
- **R2** `loader.rs` 与 `gamemain.rs` 的 PE 走查助手（`text_span`/`insn_len`/`find_cstr` 双实现）收敛：下次同时触及两模块的窗口合并为单一 `pub(crate)` 助手（例：放 pe.rs 或独立 pe-walk 模块）——现两份实现已通过各自测试钉住，合并须双测对合。
- **R3** 单文件多证据族模块（prefs.rs 1879 行/save.rs 1187/assetreg.rs 1381/font.rs 1600）若继续增长，按证据族拆目录（先例：glue/window/fdf/mpq 均为分文件对齐形态）；拆分走独立刀+全测试面回归。
- **R4** `render::wgpu`/`render::pollster` 整 crate 再导出为全 crate 最宽泄漏面：头注理由（无头验证路径宽类型面）成立期间保留；若后续外部消费面（recorder/未来 bin）稳定为只触选择性类型，可收窄为纯选择性 re-export（低优先级）。
- **R5** 依赖面收敛判定=零可移除项（§1 表）；纪律=核心解析面维持零第三方依赖+证据敏感依赖（jpeg-decoder/wgpu/winit/pollster/sha2）精确钉版；新依赖引入须过「证据验收需要+零替代」双问（jpeg-decoder 注记与 serde_json 拒因是两个在案先例）。
- **R6** 他窗在途收口后可对本报告计数表复扫一次更新（本报告结论不依赖在途段内容）。

——本档为只读审计记录：不含「已实施/已收敛」类声明；R1-R6 全部为建议，采纳与否归各证据需求窗口与编排窗。
