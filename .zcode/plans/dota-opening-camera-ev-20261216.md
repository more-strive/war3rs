# OPENING-CAMERA-EV 任务记录（对局台账 R412·取证窗 A｜开局镜头与左上酒馆）

- 身份：war3rs 对局线取证窗（纯取证零码；与主目录 HUD 并行窗互不触碰）。
- 目标：用户反馈「普通开局（本地玩家不输入模式命令）看不到左上选英雄区、底部疑似过早显示小地图/菜单」。本窗只调查镜头、脚本单位、场景；HUD 显隐归并行窗（E-0328/E-0209 只读）。交付逐阶段输入/预期/来源、可钉值向量与欠证点，不改 `crates/`。
- 开工对账：工作目录主目录（无 worktree）。`War3.exe` `487622df…5e0f2`／`Game.dll` `e04d1716…0c3a` 与 EVIDENCE 基准同；`testdata/DotA v6.83d.w3x` 与安装目录 Maps 副本同 `f7bbaad8…2140c`（8,230,219 B）；嵌套 `scripts\war3map.j` `2419cc4a…9933`（3,169,637 B）、`war3map.w3i` `91613c2a…b60d`；`war3mapUnits.doo` 缺档。地图含 LBVF CHEAT PACK 注释，仅此哈希有效，未执行/移植作弊逻辑。查库先行命中 E-0211/0212/0213/0229/0231/0253/0254/0281/E-0323（含消费注记三），未投新 REA job，零原版进程启动/attach，零视觉判读。台账前沿 R411 属并行 HUD 窗，顺延取号 **R412**。

## 2026-12-16 勘误

- 复核 E-0323 OPENING-A，修正回退槽选择。无有效候选时保留 `-1`。模型目录命中仅说明归档包含对应条目，逐酒馆加载、存活、可见与绘制继续待核。
- 摘要重生成 306 行，SHA-256 `437de7f9b07f0551f919da65f2caf7adae97e7b973d3a635a5e61bdd788e5f96`，双跑一致。既有二进制三次离屏运行成功，目标均为 `(0,0,0)`，使用显式开局门。复核日志留在 `.local/dota-opening-20261216/`。下方保留原取证窗口的执行记录。本次勘误后执行 cargo test -p war3 --test evidence_index_format，实际 6 通过、0 失败。全量未跑（多窗口令）。

## 证据 ID / 依赖

- 主写：`docs/evidence/e0323.md` **增补 OPENING-A**（新静态事实 A/B/C＋逐阶段向量＋未决）；`docs/EVIDENCE.md` E-0323 索引行增补列压缩后加 OPENING-A 标记（159/160 字，开发列不变）；`docs/tracks/tr-battle.md` 前沿行 R412。
- 复用只读：E-0211（config 装载核站先于世界编排）、E-0212（地图/脚本格式与回落路径）、E-0213/E-0254（相机 native、矩阵、margin）、E-0229（units.doo/sloc 缺档勘误）、E-0231（世界启动十三段）、E-0253（U-D3 脚本单位读面）、E-0281（unit file 域）、E-0323 消费注记三（旧跑 `target=(0,0,0)` 只记当时实现）。
- 新入仓解析产物：`evidence/parsers/e0323-opening-camera-a.py`、`evidence/summaries/e0323-opening-camera-a.txt`（262 行，双跑同哈希 `d32280fd68bc1af7e08812e8cb36408ee2045ea022bd619ce789a5c5d8444a80`）。REA job/raw：本窗零投递（静态 PE 直读＋地图成员解析均命中既有证据面，未发现需新 job 的 REA 空洞）。地图脚本本体不入仓。
- 资源解析记录：MPQ 生效链复用 `probe_e0130_mpq_effective.Arch`（key=0、切 `@0x200` 嵌套 MPQ）；w3i 用 `e0212d15-parse-w3e-w3i.py::parse_w3i(b,3)`；UnitUI.slk 用 PWXL 坐标解析（Y 变开新行，X1=ID、X3=file、X7=name），行号按 LF 切分（样本含 1 个 0x85，不可用 `splitlines()`）。

## 取证范围与结论（详见 e0323.md 增补）

1. 起点链（原版）：config `DefineStartLocation` 0..9 全 (-6990,6840)；`ForcePlayerStartLocation` 写 c4/d4 旗与玩家 `[+0x274]`；`FUN_6f1cc590` 尾段选槽后以本地槽读起点表；`FUN_6f3463b0(x,y)` 写 `[mgr+0x4c4/+0x4c8]` 与 target 向量，唯一 caller 0x6f1cc883。w3i 坐标 (-6912,-7744)/(6464,6848) 不是本图镜头来源；无 units.doo 时真实来源为 JASS config 写入。
2. 边界与移镜：`SetCameraBounds` 唯一处 L91310（四 margin 默认 0 即 -7552/-7936/7552/7424）→ `FUN_6f345420` 写 +0x4cc..+0x4d8，`FUN_6f341a70` 钳制投影；`SetCameraPosition` 3 处（CO2/PO2），Quick/Reset/Field 0 处；`XZ2` CameraSetup 只对 `Player(0)/Player(6)` 且受 `ZM` 门控。
3. 酒馆：`main` 内联 12 个 n0EO 占位→原位重建 12 类（表见证据档），owner Player(15)、朝向 270；UnitUI file 全为 `buildings\other\Tavern\Tavern`（War3x.mpq 可达），Neutral 表给出名称/Sellunits；模式函数 X02/XH2/XI2 后续 `ShowUnit(false)`/`PauseUnit(true)`，普通开局未输模式命令不预设已执行。`InitTrig_Tavern` 调用 `ZG1`，未见前者有调用方。
4. 当前程序（只读）：`target_pos=(0,0,0)`、`boundary=None`，presentation 记录无生产读取方，headless 仅末帧一次 `update_script_units`、无 `set_camera_ground_z`。已定位初始目标写站差异。逐酒馆运行状态待核。

## 未决项

- U-O1 `[mgr+0x4c4/+0x4c8]` 首帧直接读方与 target 到呈现矩阵中间链；U-O2 `FUN_6f1cc590` switch 四臂 0x10 记录业务名（本图十起点同坐标不影响期望）；U-O3 回调级 config→世界初始化严格时序；U-O4 `ZM`/RD/CD/SD 模式布尔初值与投票时机；U-O5 首可见帧/首可操作帧与 LAN/单人差异（运行期面）；U-O6 两起点不同对照图与无起点图（Vector 已列，未构造）；U-O7 无起点时 `idx=-1` 读 `[gs-0x2c+0xac/+0xb0]` 的语义不猜。

## 验证结果（实际输出）

- 解析摘要双跑：`python evidence/parsers/e0323-opening-camera-a.py` 两次输出逐字节相同，`sha256sum evidence/summaries/e0323-opening-camera-a.txt` = `d32280fd68bc1af7e08812e8cb36408ee2045ea022bd619ce789a5c5d8444a80`；解析器退出码 0，无 stderr。
- 定向测试：尝试 `cargo test -p war3 --test evidence_index_format -- --nocapture`，实际输出 `error: test failed … process didn't exit successfully: …evidence_index_format-*.exe (exit code: 5)`；**未取得通过输出**。
- headless 实跑：尝试 `target/debug/game_client.exe --map … --headless --frames 8 --open-gate` 与 `cargo run -p war3 --bin game_client -- --help`，均 exit 5、零 stdout/stderr；`menu_preview.exe`、`war3_game.exe`、独立 `rustc` hello.exe 同状（复制到 `.local`、非沙箱模式亦同），既有 python 正常。判为本环境「新编译 PE 不可执行」阻塞，非本窗代码/证据失败；不据此宣称任何 headless 数值。**全量未跑（多窗口令）**。
- 零 `crates/` 修改、零原版进程、零 REA job、零视觉判读；工作件仅 `.local/dota-opening-20261216/`（解析脚本/摘要/日志/地图成员临时件，不入仓）＋上述证据库新件与三份共享文档行。
