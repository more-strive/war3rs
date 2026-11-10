# war3rs 项目约定（每个会话自动加载）

规范正文在 **ARCHITECTURE.md**，动手前先读相关章节；架构决策记录在 docs/adr/。
此处只列最容易踩的硬规则，细节以规范为准。
（本文件与 CLAUDE.md 双副本同源——改此文件须同步拷贝另一份，防双轨漂移）：

- **当前主线（2026-11-10 用户定案）**：完整客户端分阶段重写，编辑器后置、
 服务端后置；以 `docs/CLIENT_REWRITE.md` 与 ADR-0020 的阶段/验收为准。
 先用 REA 复核资源/材质/渲染契约，解决贴图与 FPS；旧服务端/DotA 里程碑
 不代表客户端完成。构建图隔离等工程纪律继续有效，本地宿主另立 ADR。

- **文件体量**（§4.1）：软目标 ≤500 行，硬上限 800 行。超限按**职责**拆模块
 （一个命令域/一个关注点一个文件），不按行数机械切割；测试随模块走
 （`foo.rs` + `foo/tests.rs`）；crate 根只做声明/门面/分发。
 守门测试 `w3cli/tests/file_size_limit.rs` 随 `cargo test --workspace` 执行，
 豁免表只减不增，新文件一律不进表。
- **确定性**（§5.5）：模拟代码禁用超越函数（clippy disallowed-methods 拒绝）、
 固定 id 序遍历、FNV-1a 逐 tick 哈希；墙钟只进报告不进模拟。
- **CI 未启用**：门禁 = 本地 `cargo fmt --all` + `cargo clippy --workspace
  --all-targets -- -D warnings` + `cargo test --workspace`，提交前跑全；
  动 w3render/w3game/w3cli 的 window 门控面（app/ 等 bevy 面）或被其
  穷举匹配的枚举（Order 等）时**加跑** `cargo clippy -p w3render
  --features window --all-targets -- -D warnings`（默认门禁编不到该面
  ——2026-11-09 三实证，ARCHITECTURE §6.9）。
- **并发会话提交纪律**（双窗口共享工作树）：只提交自己工作流的文件，
 对方在途刀（src + tests）绝不卷入；验收测试依赖对方在途刀时，以
 「离开谁的提交、测试会挂」判定先后——会挂的那个后提（等对方文件
 离开未提交清单再提），提交信息写明依赖顺序。
- **板面活表纪律**（PARALLEL.md §三/§五，273 刀档案化后）：占用表只留
 活行（🔨 在途 / ⏸ 挂起 / ⚠ 阻塞）；落库翻 ✅ 后**删行或迁
 `docs/parallel/archive.md`，不留活表**；查历史刀/先例连 archive.md
 一起 grep（「详见占用表 ✅ 行」的旧引用由该档承接）。
- **「可玩」口径**（用户定案 2026-11-07，SOLO S6）：DotA 可玩 = **UI、
 地形、操作**三件事都对原版一比一，缺一不可。M5 DoD / S1–S5 只是引擎
 侧闭环/最小闭环——文档、汇报、提交信息一律不得记作「DotA 可玩已达成」
 （§7 M5 行名已正名「引擎闭环」）；R4 3D 地形进窗（ADR-0016）由此
 升格为可玩必要件，非观感余量。
- **VM 死循环定位**（燃料探针，2026-11 实战）：解释器 `Stmt::Loop` 每圈
 烧燃料、死循环不会自然 panic——把 `with_fuel` 压到「挂点前合法消耗 +
 小余量」（TICK 日志读挂点燃料值），死循环几秒烧干、`ExecError(line)`
 直接点名 JASS 行号。别拿全额预算干等：4e9 在 debug 模式要烧 30+ 分钟。
- **假设档定点逆向通道**（ADR-0015）：语义/数值假设档推不动时，优先走
  REA 定点逆向定案——目标 `testdata/WarcraftIIIFrozenThrone/Game.dll`
  （13,187,048 B，sha256 `e04d1716…`，1.27.0.5224 引擎主体；原
  `E:\MigratedData\…` 路径 2026-11-09 已失效；War3.exe 是壳、平台注入
  dll 不碰；完整安装目录不作分发资产（ADR-0014）。**探针一律走
  `D:\tools\rea-snapshots\rea-job.mjs`**——REA 每个进程新建私有
  Ghidra 运行目录、退出即删，直连 MCP = 每个新窗口冷启动约 10 分钟；
  常驻 spool 会话跨窗口复用，探针毫秒级（ADR-0015 成本节）。结论须带
  证据（地址/伪代码）并与语料锁交叉后落刀；流程与首批问题队列见
  docs/adr/0015（1.26 语义差分纪律同 PRNG 先例）；
  证据通道三岔口：尺寸/公式→REA、最终像素→实拍/像素分析、素材本体→
  MPQ 直解——OCR/量图类需求先分流，不默认量图（详见 ADR-0015 边界节）。
- 公共 API 走 crate 根 re-export 保持路径稳定；w3render/w3game 等 client 侧
  crate 不得依赖 w3sim/w3server（构建图物理隔离，勿"顺手"加依赖）。
