# ADR-0001：MPQ 读取用纯 Rust 实现（暂不用 StormLib FFI）

- 状态：已接受（2026-11-02）
- 背景：架构基线（ARCHITECTURE.md §9.2）将"StormLib FFI vs 纯 Rust"列为 M0 评估项

## 上下文

- 本机无 cmake/MSVC 构建链，StormLib（C++）FFI 需要先解决构建问题
- 目标范围已收敛到经典 War3 + DotA 地图（§2.1）：经典客户端与 .w3x 地图均为 **MPQ v1**（哈希表+块表，zlib/PKWARE 压缩），不涉及 V2+ 的 HET/BET 表与 CASC
- wowdev.wiki 有完整格式规范与官方已知测试向量（加密表首项、hash_string 参考值），纯 Rust 实现可严格自证
- 解析器是攻击面（地图文件=不可信输入），纯 Rust + 无 unsafe 便于 fuzz 与审计

## 决策

`w3mpq` crate 纯 Rust 实现 MPQ v1 只读：

- 哈希表/块表解密、扇区读取、zlib（flate2 纯 Rust 后端）先行
- PKWARE DCL（mask 0x08）暂不实现，遇到即明确报错——war3 地图内容以 zlib 为主，DotA 实测后再决定是否补
- V2+（HET/BET）、补丁链（PTCH）、CASC 明确拒绝并报"不支持"，留给未来（必要时届时再评估 StormLib）
- 对外只暴露 `Archive` + `VirtualFileSystem` trait，未来换实现不动调用方

## 后果

- 无外部 C 依赖，`cargo test` 即可全链路验证（含用测试写入器做的往返测试）
- 若实测发现 DotA 地图/官方 MPQ 大量使用 PKWARE DCL 或 V2+ 特性，回滚本决策引入 StormLib

## 实测回访（2026-11-05，第一百五十三刀）

`crates/w3map/tests/map_load_corpus.rs` 对安装目录全部 **129 张官方图**做整图装载，
把「是否大量使用 PKWARE DCL」这个悬而未决的问题测出来了：

| 面 | 结果 |
|---|---|
| DotA 与 TFT 战役图（41 张，w3i v25+） | `war3map.wts` 全部 zlib —— **决策当初的判断对 DotA 成立** |
| RoC 官方战役图（88 张，w3i v18） | 其中 **84 张**的 `war3map.wts` 是 `mask=0x08`（PKWARE DCL），**一张都读不出文本** |
| 合计 | 84 / 129 = **65% 的官方图地图名停在 `TRIGSTR_xxx`** |

即：本 ADR 的回滚条件（「大量使用」）**已被打中**，但命中面很窄——只有
RoC 地图的 wts 段，几何/对象/脚本段仍是 zlib。

两条待选路径（**尚未改动本 ADR 的决策**，需架构确认后另起一刀）：

- **(a) 纯 Rust 补 DCL explode 解压**（推荐）：约 200 行表驱动解码，保住
  「零 C 依赖 + 可 fuzz」这条本 ADR 的核心不变量；验证语料现成——84 张图的
  wts 解出来必须是可读文本（地图名如 `The Death Sheep`），错一字节即红。
- **(b) 回滚本决策引入 StormLib**：一次性解决 DCL/Huffman/BZip2，但引入 cmake/MSVC
  构建链与 C++ FFI，与本机无构建链的现状（见上下文）直接冲突。

在有 (a) 的可行路径前，先按 (b) 回滚的代价明显更高，故记档待办而非立即回滚。
`map_load_corpus` 把 84 这个数字钉成「只许收敛不许增长」的欠账上限。
