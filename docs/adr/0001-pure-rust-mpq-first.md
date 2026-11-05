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

## 决议落定（2026-11-05，第一百六十五刀）：路径 (a) 纯 Rust explode

84 张欠账清零：`w3mpq/src/explode.rs` 按 StormLib `pklib/explode.c` 逐位等价移植
（LSB-first 位流 + 长度/距离两张反射查表；BINARY 模式，ASCII 无真语料记余量），
`decompress_masked` 接 mask=0x08 臂，单单元 FLAG_IMPLODE 臂同刀接通
（无 mask 前缀，StormLib SCompExplode 口径记假设档）。三条格式定案全部由
真语料逼出：

1. **词典预填零**：压缩流允许在输出起点之前回引（至多词典 1024/2048/4096
   字节），读到的是零——31 张图（TFT 战役系 + `(4)WarChasers`）开局即引用
   种子区；StormLib `Decompress_PKLIB` 的 `memset(work_buf, 0)` 同语义互证。
2. **双出口收尾**：显式 EOF 标记（长度槽 15 + 附加 0xFF）与「产出达到期望
   尺寸即封口」并存——129 张里 3 张（`(1)TheDeathSheep`/`HumanX03Secret`/
   `OrcX01_03`）无 EOF、靠扇区尺寸停机；`decompress_masked` 因此携带
   `expected` 参数，顺带构成解压炸弹闸（>4 MiB 拒绝）。
3. **表布局陷阱**：距离槽位码长表是 4×16 布局，按 15+15+15+15+4 行折抄会
   静默错位三个槽位（槽 47 覆盖集 {0x08,0x88} 缩成 {0x08}，流在中段失步
   成高位乱码）——与 Python 忠实转写做符号级差分对拍逮住；单测补「槽 47
   双命中 + 64 槽全覆盖」锚防复发。

验收：`map_load_corpus` **129/129 整图零失败、129 个显示名全部真解析**
（原 45 零失败 / 84 停 `TRIGSTR_xxx`），欠账上限断言升格为「全图零失败」；
fuzz mpq 靶变异体自此经 explode 路径零 panic。**回滚条件解除：本 ADR
「纯 Rust」决策维持，不引入 StormLib。**
