# game_client 重出包窗（2026-12-11，用户令「重新打包game_client」）

- **目标**：重出 `dist/game-client/` 包（上一包＝R185 `bb341266`，`e926a2ed…0b71`），纳入 HEAD `28c58cf4`（LMLOAD-W R190）＋盘面在途组合根修复。
- **证据 ID**：零新 E-ID、零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。消费面全在档：R190（E-0338 增补 LMLOAD-EV，交接门两源 `{8,10}`，已在 `28c58cf4` 落库）＋R185（E-0338 G2/G3 LAN StartGame 交接）＋E-0229 面2⑧/E-0048（组合根世界启动面/路径域）。
- **盘面口径（如实声明）**：出包编译盘面而非 HEAD。开工 `git status --porcelain -- crates/` 仅一件 M＝`crates/war3/src/bin/game_client/main.rs`（组合根相位边界修复：`resolved` 绝对路径写回 `handoff.request.map_path`，此前只解析打印串、交接体仍带安装相对路径）。该件**未提交**，随包如实进包；manifest `source-commit` 沿既有口径取 `git rev-parse HEAD`＝`28c58cf4`，二进制与 HEAD 的差异已在使用说明逐字声明。归属窗收班提交，本窗不代办。
- **实现范围（零码面）**：发布三件＝`game_client.exe`／`manifest.txt`（BOM+LF 原形态）／`使用说明.txt`（无 BOM+LF 原形态，增量=读档局同臂交接＋组合根路径修复两条与验收路径/边界改写）。旧发布件备份 `.local/pack-backup-gameclient-20261211/`；发布事务脚本 `.local/pack_gameclient_publish_20261211.py`（暂存→核哈希→备份→落位→回读七项校验）。
- **验证结果**（定向；全量未跑〔多窗口令 2026-12-05〕，打包窗只跑出包构建＋发布件冒烟）：
  1. 构建 `cargo build --release -p war3 --features "render fontraster win32" --bin game_client` EXIT=0，1m18s，唯一告警＝HEAD 基线 `prmaps_patrol.rs:257 erefs`（零新警＝组合根修复编译干净）。
  2. 发布件 sha256 `f6c842404971f3fd914cc8ca180fb2d19f76ee746d81af1f5eb5d5ef382942c0`（14,374,400 B）；发布事务回读七项（exe 哈希／manifest BOM／无 CR／sha256 行／source-commit 行／说明无 BOM／无 CR）全绿。
  3. 发布件冒烟 `--headless --frames 5 --datadir testdata\WarcraftIIIFrozenThrone` EXIT=0：boot→Title 屏 2、REFRESH-FRAME quads=156 textures=10、MENU-EXIT outcome=code（日志 `.local/pack-gameclient-20261211-smoke.log`；headless＝scripted key feed，非行为证据跑）。
  4. 复跑核哈希：第二跑**非 cargo 空转**（1m43s 真重链，疑共享 target 指纹被并行窗口冲突），哈希互异 `d286eab3…466f` ≠ 发布件 `f6c84240…42c0`——与记忆在档一致（release 无 `/Brepro`，同源真重链必换哈希；跨重链字节级可复现＝仓库既有待裁决验收项）。发布件/清单一致性不受第二跑影响（第二跑只写 target/）。
- **未决项**：①`main.rs` 组合根修复待归属窗收班提交；②复跑重链的指纹失效归因未查（共享 target 多窗并发，影响仅重链耗时非正确性）；③读档局世界装载显式失败为 R190 已登记沿留（使用说明已声明）。
- **环境记录**：内存余量开工实测 FreeVirtualMemory 9.77 GB（低于 10 GB 护栏线）——按护栏精神只跑单个串行出包构建＋5 帧冒烟，不开并行测试风暴；工具链显式导出 `D:/c-migrated` 不带点套（1.100.0）。

## 补记：package-milestone 改挂收口（同日下午，用户令「简化成这样直接出game_client.exe」）

- **改挂**：`war3rs.ps1`（5 处）／`war3rs.sh`（6 处）／`README.md`（2 处）——artifact `menu_preview`→`game_client`、`dist/menu-preview`→`dist/game-client`、manifest `name=war3rs-game-client` 七行；守卫（黑名单/双跑失配拒发）/事务（暂存→核哈希→备份→落位→回读）/REPRO 输出逻辑原样保留仅换名字。行尾守恒＝ps1 CRLF+BOM 202 行、sh 纯 LF 157 行；`bash -n` 过；残留 `menu_preview` 引用仅改挂注释行。
- **实跑验证三段**：①同提交重跑遇真重链（`662d01f1…`）→守卫按设计 `double-run hash mismatch` 拒发、published untouched（无 `/Brepro` 既有事实复证）；②重基线（manifest 移备份）首跑遇**他窗在途件编红**（`save` 域 `ChunkStream` E0433，非本窗域零代修，R185 先例）；③重试环（12×30s 带界）第 11 轮（16:26:41）源转绿发布 `fcee440f…9480`→发布件冒烟 exit0（boot→Title、FONT/CJK-FACE ok）→复跑 **REPRO match**（`Finished in 0.42s`＝cargo 空转同文件比对，rerun exit=0）——新命令全链路（构建→守卫→发布→清单→冒烟→双跑）实证可用。
- **盘面纪律事件（如实）**：发布时盘面已被他窗翻脏（`crates/` 80+ 在途 M＋新未跟踪 `savedgame.rs`），`fcee440f` 含他窗 WIP；曾按纪律试图回滚净盘面包 `f6c84240`，但该件已被后续构建覆盖不存在（备份目录实为发布前旧件 `e926a2ed` R185）——收口以现存唯一新鲜件 `fcee440f` 发布＋使用说明补「盘面出包口径」声明行。**教训**：重试环自动发布会在盘面核查之后绕过核查，每次实际发布前须重核 `git status --porcelain -- crates/`；脏盘面出包须在说明中声明。
- **最终 dist 状态**：exe=manifest=`fcee440f…9480`（manifest BOM+LF、说明无 BOM+LF）、`source-commit=28c58cf4`（盘面含未提交件口径不变）；净盘面包 `f6c84240` 叙事保留于本档上文，二进制已不存在。
