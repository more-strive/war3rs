# 世界渲染 w44②：契约 2 定稿落码（2026-11-26，纯消费零新 job 零启动）

窗=主目录（w44①取证窗同日续刀，用户令「直接开始写码」）。开工核对：0f28398c
（==origin/main，本链 w44① 提交）；Game.dll e04d1716…b09d0c3a 逐位同；War3.exe
零启动零 attach。多窗在途：菜单/对局/文档窗改动在工作树（提交走 blob 直造，
零卷入）。

## 目标

E-0300 增补六 O 节「契约 2 定稿版」（CliffWaterNibbleRebuild）全量消费：
CliffTypes 行域+FUN_6f741980 重建链落码+注册表销案+game_client 入口接线。

## 证据契约（e0300.md 增补六 O 节+消费注记五；判读 asm 先行）

- **FUN_6f741980 全尸**（e0249s-rebuild-ri9a 在档）：三支分类（cliff
  mode0∧mode1/FUN_6f726c70；水/FUN_6f725350+FUN_6f7262b0 min 层**双槽**；
  bit3→byte10>>4）→`uVar8<ref 计数`→行槽 fourCC（**+0x1c=groundTile/
  +0x20=upperTile 回落**——增补六 N 终裁）→FUN_6f722f10 查插→
  `(idx&0xf)<<4|低`；'NOTH'→`|0xf0`；越界/未分类→`0xe0|低`。
- **asm 复核增得（勘误候选两条，归 E-0300 归属窗）**：
  1. FUN_6f725350 asm 0x6f725437 读 `[rec+0xa]` 非 `[rec+8]` ⇒ **重建序无关**
     （「序依赖」读法作废——增补五 W/消费注记四）。
  2. 「每图恰 1 角 <ref 计数」不符：实测 byte10>>4 分布 BootyBay
     {1:17978,15:743}/IceCrown {0:182,1:36525,15:542}/Forestwalk {0:25921}；
     重建覆盖 4265/4360/25 角（消费注记三记载有误）。

## 实现范围

- `render/terrain_cliff_types.rs`（新）：CliffTypes 12 列解析（行键 cliffID；
  组合路径=texDir\texFile.blp〔FUN_6f6c8430 变参骑栈形；注册表覆盖支=声明
  不实现〕）+`ref_rows`（悬空 id=结构化拒）+`rebuild_corner_nibbles`（全图
  单遍转录）+地址锚 14 个。
- `render/terrain_geoset_source.rs`：`corner_grid_from_w3e` 签名扩
  （`refs: &[&CliffTypesRow]`+`tile_table: &mut Vec<[u8;4]>`）；`refs=[]` ⇒ 全角
  0xe0|低=既有声明输入形。
- `render/terrain_geoset.rs`：GEOSET_UNSUPPORTED 销案 CliffWaterNibbleRebuild
  （13→12）+模块文档落码态改写。
- `render/terrain_art.rs`：`TerrainTextureAssembly::from_ids`（表参数形）。
- `bin/game_client`：对局入口 CliffTypes 装载+真 ref 行+增长后表纹理解析+
  SCENE-GEOSET 审计 `rebuild=refs{N},nonE{M}`。
- 测试：新 `render_terrain_cliff_types`（6 测）+source/band2 适配。

## 验收输入与预期（探针=evidence/parsers/e0300-w45-rebuild-probe.py；
输出=evidence/summaries/e0300-w45-rebuild-probe.txt，双跑 ALL-MATCH，
sha256=684d1f26d277e8ed600221805b52e7d56181805333c615c29dd7e72c1679ecec）

- 三图高 nibble 直方图：BootyBay {4:4265, 14:14456}、IceCrown {0:181,
  5:4179, 14:32889}、Forestwalk {2:25, 14:25896}；表零增长；首 8 事件角
  （水岸 (0,37) 起 Lgrs@4/(3,82) 起 Nsnw@5/(83,159) 起 Agrs@2）。
- 合成：水支双槽（层==min→ground 槽 idx0、否则 upper 槽 idx1）/upper 回落/
  `refs=[]` 全 0xe0/bit3→byte10>>4/NOTH→0xf0/查插 append idx2。
- BootyBay smoke：SCENE-GEOSET rebuild=refs2,nonE4265（探针位级吻合）。

## 验证结果

- 定向（target2）：render_terrain_cliff_types **6/6**、
  render_terrain_geoset_source **5/5**（**w41 三图帧哈希钉值保持**——声明
  输入形回归口径 refs=[]）、render_terrain_geoset_band2 **8/8**、
  render_terrain_geoset_e0300 6/6、terrain_normal_e0298 6/6、
  render_terrain_gpu_e0212 4/4、game_client_entry **7/7**、lib **591/0**。
- BootyBay headless smoke EXIT=0（blocks=1152 slots=3875 emissions=2723
  cells=192x96 p=64 rebuild=refs2,nonE4265；PRESENTED terrain=1——emissions
  2777→2723=水岸角并入游程分组的引擎真值形）。
- 全量 `./war3rs.ps1 test`（CARGO_TARGET_DIR=target2）：**首跑 EXIT=0 全绿**
  （终端尾=Doc-tests war3 正常收口）；此后 7 次复跑全数撞 360 墓碑风暴
  （LNK1104=构建/测试 exe 链接即被隔离，病灶集逐轮轮换 1–7 个不收敛；
  -j2/-j1/清墓碑/冷却均不收敛——w42② 在档环境缺陷同源，治本=用户侧加白
  `target*/debug/**`，待手动）。收口验证：`cargo check --workspace
  --all-targets` 绿（36s）+post-fmt 定向套件复跑全绿（上列 8 项 633 测）。
  全量首跑与定向复跑之间隔 rustfmt（格式面）——定向复跑=终态行为面。

## 未决项

- 勘误候选两条（序无关+覆盖面）归 E-0300 归属窗裁定回写。
- cliff/水面带几何仍=CliffBand/WaterBand（MDL 文件体读取器缺段——增补六 Q）。
- 组合纹理路径的注册表覆盖支=声明不实现（clone 直取 SLK 列值）。

## 坑（本轮实录）

1. RUSTUP_HOME 正确值=`D:\c-migrated\rustup`（无点）；`.rustup` 为半态副本
   （误用触发组件重装冲突报错）。CARGO_HOME=`D:\c-migrated\cargo`；
   `/d/c-migrated/cargo/bin/cargo.exe` 直呼。powershell 调 war3rs.ps1 需补
   PATH（当前 shell 无用户 PATH 段）。
2. 合成测试表 fixture 笔误（upper fourCC 不在表→插入 idx2≠预期 1）——
   探针/Rust 双实现互证即刻暴露（预期值机械生成的价值实证）。
3. mod.rs 整文件 EOL 翻转（python 编辑 LF vs HEAD CRLF）——盘面归一收口。
4. w43① 探针 parse_slk 有两种（剥引号/不剥）——band2 版剥、w43a 版不剥；
   复用须核对（本轮探针首跑 KeyError 即此因）。
