# 工程配置刀：全量 test 提速（profile 定位与处置）2026-11-14

## 目标

用户问「执行全量 test 为什么这么慢」并批准提速刀。定位 `./war3rs.ps1 test`
（= `cargo test --workspace`）12 分钟量级墙钟的构成，纪律内处置。

## 证据 ID / 依赖

- 纯构建配置刀，零行为代码改动——按 AGENTS「不需要为纯文档/构建配置更改
  伪造行为证据」，无 E-ID 消费、无 REA 依赖。
- 目标语料：本仓 testdata（页缓存态 431MB 读 0.112s，见下归因）。

## 定位经过（全部实测，非推断）

1. 基线全量：**12m14.7s**（171 套件/1585 过/1 挂；逐套件 `finished in` 总和
   726.7s ≈ 墙钟 ⇒ 套件执行占 100%，构建/链接/进程启动无罪；热构建
   `--no-run` 仅 0.37s）。
2. 逐套件 Top：mpq_header **210.55s**、blp_e0051 **59.12s**、一批 ~26-31s
   聚类（mapload_e0212 / slot55_loading_e0165 / fdf_variant_e0173 /
   fdf_inherits_e0024 / fdf_registry_e0041 / assetreg_e0157 / fdf_e0010 /
   loader_e0034 等）——聚类形态=每套件重复付同一笔全语料扫描成本。
3. 反证一（依赖无罪）：`[profile.dev.package."*"] opt-level=2` 对照全量
   **725.8s（零收益）**——sha2/jpeg-decoder/flate2/wgpu 等第三方依赖
   不是热点。
4. 反证二（磁盘无罪）：431MB war3.mpq 页缓存读 0.112s（~4GB/s）。
5. 定位结论：**war3 自身 dev 未优化代码**——SHA-256/MPQ 解密/覆盖序扫描
   等字节密集循环均为证据转录的自研实现（mapload/installroot/mpq 等
   src 文件在案），opt-level=0 下比优化慢一至两个数量级。

## 实现

根 [Cargo.toml](../../Cargo.toml) 增两段 profile（war3 本体 dev/test 提
opt-level=1，第三方依赖 2）：

```toml
[profile.dev.package.war3]
opt-level = 1

[profile.dev.package."*"]
opt-level = 2
```

- 增量编译代价小（opt-1 代码生成便宜；war3-recorder 与未来新成员默认
  仍 opt-0）；`cargo check` 不受影响。
- 不改变 `./war3rs.ps1 test` 调用面与验收语义。

## 验证（实际输出）

- 探针：blp_e0051 套件执行 **59.12s → 0.95s**（60×；探针跑含 war3 一次性
  重编 28.5s 墙钟）。
- 全量（含 war3 一次性重编）：**12m14.7s → 5m05.3s**，171 套件
  **1586 过 / 0 挂**；Top 慢套件 18.48s/6.32s/5.49s（mpq_header
  210.55s → 18.48s）。零改动稳态跑预期更低（本跑含重编）。
- 调用面等价记账：`cargo test --workspace --no-fail-fast` 与
  `./war3rs.ps1 test` 的 test 分支同一命令（ps1 仅包装）。
- 基线跑中 objdb_e0229 出现 1 挂、单独复跑 4/4 绿——在档并发竞速 flake
  同族（对照 world_entities_e0229 先例），非本刀回归；本刀全量跑 0 挂。

## 未决项 / 沿留

- mpq_header（现 18.5s）与 game_host_chain 类残余慢套件若再要压，属
  套件内部算法/复用问题（非 profile 面），未立项。
- 跨机/CI 侧无影响（CI 已被用户停用）；他窗首次拉动会付一次 war3
  重编（约 1.5-2 分钟）后进入提速态。

## 归属

- 本窗（对话窗）单刀；触碰文件=Cargo.toml + 本台账，无他窗文件。
