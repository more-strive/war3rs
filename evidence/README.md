# evidence/——REA 与解析证据的版本管理库

本目录是全队共享的唯一证据库：REA 原始输出、job 定义、解析脚本、提取摘要、
桥血缘档全部入 git 管理。不同电脑、不同开发窗口使用**同一份**分析数据，
不依赖任何一台机器的本地目录。

## 目录

| 子目录 | 内容 | 来源 |
|---|---|---|
| `raw/` | REA 原始输出 `out-*.json`（含 `results[].call` 完整投递参数） | `D:/tools/rea-snapshots/spool/out-*.json` |
| `jobs/` | job 定义 JSON（可重投的取证配方） | 探针工作区 |
| `parsers/` | 解析/探针脚本（Python 等，含版本注释） | 探针工作区 |
| `summaries/` | 从 raw 定点提取的摘要：类清单、伪代码导出、站点表 | 解析脚本产物 |
| `snapshots/` | REA 桥血缘档（`game127.snapshot` 等）与探针工作产物 | 探针工作区 |
| `tools/` | `rea-job.mjs` / `rea-mcp-driver.mjs` 与探针工作区使用说明 | 探针工作区 |

## 制度

1. **仓库是唯一产地**：解析脚本、job 定义、摘要**直接在本目录创作与编辑**
   （`parsers/`、`jobs/`、`summaries/`），不设任何仓外暂存区；REA 原始输出
   由探针产生后从活队列复制进 `raw/`。登记进 `docs/evidence/` 条目详情档与
   `docs/EVIDENCE.md` 索引时引用仓库相对路径（如
   `evidence/raw/out-20261110015409-job-tii1.json`）。
2. **禁止提交**：原版二进制、游戏资产（MPQ 内容、贴图、模型、音频档）。
   raw 输出中的分析性摘录（伪代码/字符串清单/结构十六进制）不属于资产本体。
3. **文件名不改**：raw 输出保留探针工作区原文件名（含时间戳），保证与
   `spool/` 活队列可互查；同内容重跑产生的新 out 是新文件，不覆盖旧的。
4. **本机活队列不是仓库**：`D:/tools/rea-snapshots/` 仅是运行态队列
   （含 `driver.pid`、`spool/done/` 流转档，不入库）。跨机重建队列：复制
   `tools/` 下三个文件到目标机某目录，按其 README 冷启动即可；
   `snapshots/game127.snapshot` 是 Game.dll 分析血缘档，随仓库分发。
5. **读取纪律**：大 out 文件用脚本定点提取（见 `parsers/`），不整份贴进
   上下文；解析 `content[].text` 中的 JSON 与 `normalized_result`。
6. **摘要自足**：摘要必须让消费窗不回读 raw、不重跑 REA——至少含目标
   地址/序号、函数签名、关键字段与结构布局、结论所依赖的伪码摘录、
   适用范围与未决项；只有一句话结论、无可核摘录的摘要不合格，按第 5 条
   补提取后再登记。
7. **查库先行**：投新 job 前先按地址、函数名、子系统关键词检索
   `docs/EVIDENCE.md` 索引、`docs/evidence/` 条目详情与 `summaries/`；命中即
   引用既有 E-ID，空洞才投 job。取证按子系统面批量投递（一次 job 覆盖整块
   面），E-ID 粒度面向子系统，不按单功能开证。

## 完整性

每次登记对引用的 raw 文件记 SHA-256（写入 EVIDENCE 条目）。本目录由
git 管理，历史可回溯。
