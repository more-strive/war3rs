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
