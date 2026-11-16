# 工程配置刀：链接器 rust-lld + Defender 排除（改 lib 后重建提速）2026-11-16

## 目标

用户问「项目测试、编译各要多久，能否优化」并令「需要改」。当日实测定位全量
测试稳态仅 87s，真瓶颈=改 war3 lib 后 `cargo test --workspace --no-run` 的
~220 个测试 exe 重链接波（471s，95% 为 link.exe ≈2s/链接）。本刀处置链接侧。

## 证据 ID / 依赖

纯构建配置 + 机器级 Defender 配置，零行为代码——按 AGENTS「不需要为纯文档/
构建配置更改伪造行为证据」，无 E-ID、无 REA 依赖。

## 定位经过（全部实测，2026-11-16 本机 20C/32GB/MSVC）

| 场景 | 耗时 | 备注 |
|---|---|---|
| 全量测试·稳态 | **87s** | 216 套件 2101 过 0 挂（--no-fail-fast 完整跑） |
| 改 lib 后 no-run（link.exe 基线） | **471s** | 只编 2 crate；链接波 ≈450s |
| release·零改动 / 改 bin / 改 lib | 0.24s / 16-30s / 79s | |
| 依赖 511 rlib | 11-07 起冻结 | 冷构建罕见、未测 |

- 陷阱在案：测量期勿在 target 上跑 du/find（599s 污染样本即此）；管道后
  `$?` 是 grep 退出码（73s 假绿实为 objdb_e0229 在档 flake fail-fast 截断）。
- 稳态全量最大单套 6.1s；冷开 451MB 语料单套可至 21.7s（冷 IO 税）。

## 实现

1. `.cargo/config.toml` 增 `[target.x86_64-pc-windows-msvc] linker = "rust-lld"`
   （rustc 特判裸名→sysroot 自带副本；scratch crate 验证 + `cargo build -v`
   复核实际调用）。
2. Defender 排除表增 `target\` 与 `testdata\`（机器级；改前排除表仅
   D:\Code\npc）。

## 验证（实际输出，逐波隔离归因）

- wave#1 基线 link.exe（AV 开）：471s。
- wave#2 rust-lld（AV 开）：418s 后撞邻窗在途 scratch（zz_scratch_dump_cfgmain.rs
  语法半成品，按在档配方 sha256 快照→.rs.hold 让路）；其中 106 crate 级联重编
  （proc-macro 链）+ 已试链接全部无链接错误。
- wave#3 rust-lld + Defender 排除（touch lib + no-run，2 crate 重编）：**431s**。
- **归因勘误：链接器非瓶颈**——lld+AV 排除两刀合计仅 471→431s（-8%）。开题时
  「~220 exe 重链接占 95%」的推断不成立（仅 2 个 Compiling 单元却耗 431s 的
  构成未拆明），真构成须空闲窗 `cargo test --workspace --no-run --timings`
  逐单元拆解（未决项）。
- 绿门：`cargo test --workspace --no-fail-fast`（lld 链接产物）**2127 过 / 0 挂**
  （该跑 172s 含 220 个刚重写 exe 冷首载+邻窗争锁污染；link.exe 时代干净稳态
  参考=87s/2101 过；lld 稳态复测待空闲窗）。lld 产物全部可执行、全绿。
- 机器级一次代价：链接器切换使全 workspace 链接指纹脏（proc-macro 级联 106
  crate 重编+全量重链；其他机器拉取后首个构建多付约 7 分钟）。

## 未决项 / 沿留

- cargo-nextest（套件执行 77.5s→~15-25s）未做：开发加速件，另刀再说。
- dev profile debug 收紧（line-tables-only）备选未动。
- lld 对 release debug=1 PDB 的长期表现观察（本刀验收含 release 链接+运行）。
