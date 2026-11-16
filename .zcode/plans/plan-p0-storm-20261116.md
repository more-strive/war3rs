# P0 资源装载面班（2026-11-16）

## 目标

按任务书推进 P0 资源装载面：MPQ 覆盖序/嵌套/散文件、Storm 查档/解密/压缩/扇区、安装根定位、资源身份与错误面；为 P1/P2 提供可消费契约。

## 证据 ID 与消费

- **E-0130**（散文件层登记）：消费+重登记——清理移除三件后常量未回调的漂移红收口。
- **E-0098+E-0007**（档案链/嵌套挂载/文件密钥）：归属窗裁决——fix-key 减法项坐标域定谳（零桥三环字节钉）。
- **E-0182**（MPQ 压缩三槽）：盘点增补——多法链标记普查（样本面勘正+下刀挂号）。

## 资源/REA 依赖

- 零 REA job（共享桥全程冷；三刀均零桥直读 Storm.dll 字节/语料档，探针入 evidence/parsers）。
- 语料：testdata/WarcraftIIIFrozenThrone（四档 MPQ+33 散件，身份复核全等）。

## 交付三刀

1. **E-0130 散文件重登记回调（f0bb7a74）**：查证=三件移除链（11-13 09:37 清理执行 380d7a8 处方）+现存 33 件逐件 size+sha256 与原登记全等；LOOSE_FILES 36→33 回调+P4 审计文档同步+索引行；baseline_corpus_audit 转绿。
2. **E-0098 fix-key 裁决定谳（d0da418a）**：装载体 0x15020a90 重定基环（0x15020d3b..d79）发现——268 减法项减回装载期 `node[0]+=[卷+0x130]` 重定基，净算术 `key=(盘上相对 offset+hash3)^real` 基准/嵌套统一；探针 18 断言双跑同哈希；产品 mount_filerec 净算术建模+链面 Err 钉死解除（T.mpq (listfile) 链读=直读字节级全等 503B）；e0007 收口注记。
3. **E-0182 增补挂号（本刀）**：2863 名 MULTI_METHOD_CHAIN（265MB 音频面）位级普查——100% 同含 0x40/0x80+0x01 位（纯 ADPCM 零名，Huffman=强制首解锁）；69 名 0x10/0x20 残留位=0x15bf0 合法集张力面；下一取证刀五点挂号（解锁 253MB 音频读面+E-0130 未决②回填）。

## 未决项（本窗登记/沿留）

- **E-0182 下刀五点**（①0x10/0x20 位语义 ②0x41 双法执行序 ③Huffman 双表+解码核体级 ④ADPCM 表 dump ⑤2863 名验证）——下一取证窗。
- **E-0203 未决①②③**（内部写方运行期实放/FileCache .pre 场景/Logs 条件）——运行期阻塞，归他机/用户。
- **e0218 C3/C4**（来源 B>A 次序=设计推断；GMFA 失败/截断面沿留）——运行期证实前维持标注。
- **e0098 沿留**：装载体 0x15020a90 间接调用链（静态零直引，不碍算术）。
- **e0130 未决①**（bnserver sha 勘误+mpq_e0025 陈旧锚）——归后续写码窗。

## 实现范围

- `crates/war3/src/mpq/chain/open.rs`（mount_filerec 密钥段净算术建模，+8 行域注释）。
- `crates/war3/tests/baseline_corpus_audit.rs`（LOOSE_FILES 回调+头注）、`tests/mpq_chain_baseline_e0093_e0098.rs`（Err 断言→正向全等断言+裁决史头注）。
- 探针：`evidence/parsers/probe_e0098_fixkey_rebase.py`、`probe_e0182_chain_census.py`；摘要两份（双跑同哈希）。
- docs：e0098/e0007/e0182/e0130 增补/收口段、EVIDENCE 四行、TRACKS TR-STORM 两处、P4_CORPUS_BASELINE_AUDIT 三处。

## 验证结果

- baseline_corpus_audit 1/1 绿；mpq_chain_baseline 7/7；mpq 家族回归 e0007 5/e0093 14/e0025 1/e0130 1/e0110 12/e0006 16/e0043 3/header 5/loader_baseline 5/boot_chain 2；lib 228；evidence_index_format 5/5；rustfmt --edition 2021 clean（均隔离 CARGO_TARGET_DIR）。
- 探针双跑同哈希：e0098-fixkey-rebase `355a84be…`、e0182-chain-census `0ff11f26…`。
- `cargo check --all-targets` 红面=他窗 client_input/game_client 在途文件（非本刀域，归属在案）。

## 事故记录（多窗协作）

本窗 27cc8c3d 曾卷入 glue pageface 窗 7 件暂存件（第二轮 add 后未重验暂存清单）；经 commit-tree+临时 index+CAS 重放修复：本窗净提交 d0da418a（恰 8 件）+tickexec 窗提交原样重放（42de21a0→20d48ef3，内容/消息零变）；被卷窗暂存态经 index 差异自动回归。配方入工具链记忆 #50。
