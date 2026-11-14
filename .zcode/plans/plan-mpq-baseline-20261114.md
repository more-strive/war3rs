# P0 资源装载基线与覆盖序闭合刀（2026-11-14 写码窗）

## 目标

闭合 P0 资源装载基线：四档案覆盖关系、`-datadir`/exe 目录回落、嵌套 MPQ/归档
对象生命周期、Storm 查档/按名查文件/本地散文件优先级、资源缺失/locale/失败路径。
任务书给定范围与红线（不动 FDF/Glue/GameSession、零替代资源、三槽保持显式
Unsupported、测试记录源哈希+MPQ 路径+覆盖序）。

## 证据 ID（先查库后落码，13 面全读，零新 REA job）

E-0003（装载序主体）/E-0006/E-0007（双表/密钥/扇区加密）/E-0044（链键序+归档闸
参形+互证①勘误②）/E-0048（0x1f850+#288 导出锚）/E-0093（查档产品面+显式传参
纪律）/E-0098（链生命周期写侧）/E-0130（覆盖序生效清单+嵌套实体面）/E-0181
（事实⑤ 0x22a90 mode 派生）/E-0182（三槽定名=显式 Unsupported 红线依据）/
E-0203（运行期负证据=嵌套挂载不写档本体）/E-0218（R1 定位序定案）/E-0221
（回调安装面，边界参考）。

## 空洞定界（查库结论：本刀闭合的四个面）

1. `-datadir` 基路径源缺失（installroot 只有 A=exe 已证/B=注册表设计推断；
   C=`-datadir` 为已证面未落码——E-0039 槽 4/E-0044 勘误②/E-0218 事实④）。
2. Allow Local Files→mode 全局接线缺失（#423→FUN_6f021080→#263；E-0044 互证①/
   E-0172/E-0181 事实⑤）+ 0x22a90/#288 mode 派生查询形未包装。
3. 链面 locale/platform 硬编码 NEUTRAL（违 E-0093 显式传参纪律）。
4. 嵌套档 volume=None（293 建档后不可查不可读——生命周期读面断头）。

## 实现范围

- `crates/war3/src/mpq/chain/open.rs`：`open_file_full`（locale 显式全参形；既有
  open_file/open_file_with_block_ext=NEUTRAL 缺省包装）+`open_file_derived`（0x22a90）
  +`exists_288`（#288 存在性形）。
- `crates/war3/src/mpq/chain/reopen.rs`：`attach_nested_volume`（嵌套档装配期双表
  解析=Archive::open_at(父卷路径, 父 pos+block 偏移)；解析时机未证=急解析等价承载
  注记；深层嵌套累加口径未证=边界）。
- `crates/war3/src/loader/installroot.rs`：`BasePathSource::Datadir`+
  `locate_from_boot`（C→A；#270 非空分支同形；空串/缺省观测等价注记）。
- `crates/war3/src/loader/baseline.rs`（新）：地址/序号锚+`allow_local_files_value`
  （#423 形）+`apply_allow_local_files`（FUN_6f021080：DAT_6fbb7ff8 存值+0x497d0
  未逐体边界+`-(flag)&3`→#263）+`locate_baseline`（C→B→A）+`assemble_baseline`/
  `open_baseline`（定位→L4 校验→四档开链→门；override_keys 审计面）。
- `crates/war3/src/loader.rs`：`pub mod baseline;`。
- 测试：`tests/loader_baseline_e0003_e0218.rs`（5：定位序 C/A/空串/溢出、C→B→A
  优先序、门→mode 3/0、真语料装配 [war3.mpq 哈希实算对锚+override_keys [8,3,1,0]
  +war3skins.txt 生效源=War3Patch 逐字节对拍+缺失名码 2]、缺根短路码 3/行 3）、
  `tests/mpq_chain_baseline_e0093_e0098.rs`（7：locale 宽限命中、#288 门随 mode、
  0x22a90 本地盘出口、嵌套四实体钉值表+War3x T.mpq 锚、T.mpq 293 重开→attach→
  覆盖序→读面矛盾钉死、attach 边界 0x57、(listfile) 压缩族 0x3ee）。
  两套头注均记录：源文件哈希（IDENTITY_ANCHORS 单源+war3.mpq 实算）、MPQ 路径
  （语料常量）、覆盖序（[8,3,1,0] 与嵌套键 0x12 先于基档键 0）。

## 新发现（登记）

- **fix-key 密钥 archive_pos 减法项矛盾（勘误候选，归 e0098/e0007 归属窗）**：
  E-0098 转录 `(block.offset−[卷+0x130]+key)^real` 在基准档（[卷+0x130]=0）与
  `offset+key` 等价（真档海量验证）；嵌套档基址非零时两口径分岔，语料唯一嵌套
  fix-key 样本（T.mpq 内 (listfile)）实测按不减口径自洽（探针双案对照 2026-11-14）。
  产品处置：mount_filerec 转录照录；链面嵌套 fix-key 读=矛盾面钉死（Err 断言）；
  直读口径测试可解（503B explode）。原版行为未运行期证实（本机禁跑）。
- **E-0218 索引行缺位**（挂号窗漏登，详情档在库）：本刀顺位补行。
- 语料嵌套实体块级钉值（T.mpq/War3_low/War3_med/A.mpq 全 STORED flags=0x80000000；
  (listfile) 族=0x84000200 压缩族）与 T.mpq 内嵌档头（ver0/shift3/hash16/block11）。

## 资源/REA 依赖

零 REA job（纯消费）。真语料 testdata/WarcraftIIIFrozenThrone（四档案+War3.exe；
身份锚=IDENTITY_ANCHORS）。一次性探针（嵌套 flags/密钥双案对照/fix-key 普查）在
临时目录未入库，结论钉入测试与 e0098.md 增补。

## 未决项（沿留）

- fix-key 嵌套口径裁决（e0098/e0007 归属窗；运行期证实=他机/用户）。
- `FUN_6f021080` 中段 callee `0x497d0` 体；`-datadir` 0x104 溢出的原版 0xa1 面。
- Allow Local Files 运行态散文件覆盖实测（E-0130 未决⑦ 运行半边）。
- 非零 locale 条目严格比对面（语料零样本，合成面在 mpq_e0093）。
- 深层嵌套（>1）累加口径；嵌套档表解析时机（懒/急）。
- 三槽压缩算法（E-0182 定名/零样本）保持显式 Unsupported 不变。

## 验证结果（实际输出）

- 本刀两套：loader_baseline 5/5、mpq_chain_baseline 7/7（共享树绿窗口实跑）。
- 同域回归：mpq_chain_e0110 16/16、mpq_e0093 14/14（原记 15/15=转录笔误，
  套件自 d74e23c4 未改动、当轮即 14 测）、installroot_e0218 9/9、
  loadsrc_e0138 14/14。
- `cargo check -p war3` 绿；本刀文件 check 零警告；rustfmt --edition 2021 --check
  七文件零 diff。
- 共享树两轮他窗在途破编译（glue/teamcolor.rs、fdf/registry/variant_targets.rs），
  按协作纪律轮询自愈（poll 3 GREEN）后完成终验；未触碰他窗文件。
- 登记联动：EVIDENCE 四处（E-0003 开发列/E-0093 增补列/E-0098 增补列/E-0218 补行）
  + e0003/e0218/e0093/e0098 尾注 + TRACKS TR-STORM + matrix 行 16。

## 复验（2026-11-14 再派发窗）

同一任务书再派发；查库定界＝工作已随 d74e23c4（HEAD 祖先）全量入库：窗口文件
（baseline.rs/chain open·reopen/installroot.rs/loader.rs 挂行/两测试套）对
d74e23c4 零漂移（其后仅 E-0232 壳窗对 loader.rs 加 `pub mod shelltail;`，无交叠）；
EVIDENCE 四行/TR-STORM/matrix 行 16 均在档。台账文件原为 d74e23c4 漏 add 孤儿，
复验期间已由补漏窗 b27f84ec 按原样字节补落；本段＝再派发窗复验记录与
mpq_e0093 计数勘正随本窗提交。复验实测输出：

- loader_baseline 5/5、mpq_chain_baseline 7/7（含 L4 身份哈希校验＝目标二进制
  核对；语料锚未漂移）。
- 同域回归：installroot_e0218 9/9、loadsrc_e0138 15/15（E-0232 壳窗后 14→15）、
  mpq_chain_e0110 16/16、mpq_e0093 14/14。
- `cargo check -p war3 --all-targets` 零 error，本窗文件零警告。
- 全量 `./war3rs.ps1 test`（=cargo test --workspace 无 no-fail-fast）在
  baseline_corpus_audit 首红中止——该红自述「散文件合计漂移（E-0130 登记 36）
  →走 E-0130 重登记」＝在档白名单，非本窗面。补跑 `cargo test --workspace
  --no-fail-fast`：162 套件 1514 过/7 挂，红集逐套归属——
  baseline_corpus_audit 1（E-0130 语料漂移在档红）+render_e0135 3
  （request_adapter NotFound=WARP 环境面在档）+game_host_chain_e0212_e0209 2
  （AdapterUnavailable=WARP 环境面在档）+world_entities_e0229 1
  （query_interface_stability：human01_w3u 固定临时名+开档即删，套件内并发
  竞态 flake——单套复跑 3/3 绿；测试卫生项归世界实体窗，非本窗面）。
  本窗两套件+同域四套件全绿，零可归本窗红。

主树他窗在途（lib.rs/render/runtime_host/script_runtime/world_runtime/
game_host 测试/terrain_gpu 等）未触碰。
