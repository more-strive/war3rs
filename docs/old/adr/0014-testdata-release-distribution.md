# ADR-0014：测试语料走私有 Release 分发，不入 git 也不走 LFS

日期：2026-11-06 ｜ 状态：已实现（Release testdata-v1 + `scripts/fetch-testdata.sh`，
提交 5a46f10/0554053）

## 问题

`testdata/` 共五文件约 1GB（DotA 6.83d 地图 8MB + 官方四 MPQ ~995MB），
`.gitignore` 三重排除（`/testdata`、`*.mpq`、`*.w3x`），Mac 端开发需要全量语料，
分发渠道需定案。约束：

- GitHub 普通提交单文件 100MB **硬上限**：WAR3.MPQ 632MB、War3x.mpq 342MB
  物理不可能；其余三件合计 75MB 直接入 git 也会永久加重每个克隆。
- Git LFS 免费额度：存储 1GiB 被 1003MB 顶格（后续加语料即超），
  **每月带宽 1GiB**——双机任何一次全量克隆即烧光当月额度，要么等下月
  要么买 $5/月 50GB pack。
- Blizzard 版权资产：只能私有仓库协作者范围内分发，仓库不得转公开。
- 测试缺席语义：语料不在时依赖它的测试自动跳过（`Archive::open` 失败 →
  eprintln 跳过），裸仓库可编译跑测试，但 e2e corpus 空转。

## 决策

1. 五文件作为资产挂私有仓库 Release **testdata-v1**（GitHub 单附件上限
   2GB，最大件 632MB 合规；不占 git 历史，无月度带宽墙）。资产名 = 原文件
   名空格换点号（GitHub 资产名不吃空格，上传与 PATCH 改名均强制归一为点，
   实测 `DotA v6.83d.w3x` → `DotA.v6.83d.w3x`），落位路径由清单承载，
   拉取脚本负责资产名 → 本地空格名归位。
2. `scripts/testdata-manifest.sha256` 记录 sha256 + 相对 `testdata/` 的
   落位路径（含 `WarcraftIIIFrozenThrone/` 子目录映射）。
3. `scripts/fetch-testdata.sh` 幂等拉取：已存在且校验通过跳过（断点续拉），
   逐文件 `gh release download` 后校验哈希；macOS 无 `sha256sum` 自动退
   `shasum -a 256`。前置一次性 `gh auth login`。
4. `.gitattributes` 钉 `*.sh`/`*.sha256` `eol=lf`：Mac 端 shebang 对 CRLF
   敏感，清单行尾带 `\r` 会污染哈希比对。
5. 后续新增语料 = 清单加行 + Release 传资产，**不走 git**；`.gitignore`
   三重排除不动。

## 验证与界限

本地五文件对清单 sha256 全验通过；脚本比对逻辑实跑（全走跳过分支）；
README「测试语料」段已记拉取入口。界限：Release 资产无增量版本化，
换文件即全量重传替换；`testdata-v1` 不随语料演进自动升版，大改版时
建 `testdata-v2` 并同步清单；版权红线——资产仅限本私有仓库协作者
本地开发使用，严禁外传或仓库转公开。
