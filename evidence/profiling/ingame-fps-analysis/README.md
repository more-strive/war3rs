# 进入对局后低帧率复现与逐帧分段 profiling 存档

本目录保存 2026-12-18 对 `dist/game-client/game_client.exe`（提交
`388b8488723c4bc4e5db32ca2a2c6b58b8446e0d`，release）做低帧率归因时使用的脚本与原始日志，
对应分析文档 [docs/INGAME_FPS_ANALYSIS.md](../../../docs/INGAME_FPS_ANALYSIS.md)。

原始工作件留在本机 `.local/ingame-fps-analysis/`（该目录不入仓）；入仓副本只排除可重建的
`game_client_profile.exe` / `.pdb` 与展开的 `src/` 源码树。仓库 `.gitignore` 忽略 `*.log`，故日志
以 `*.log.txt` 命名保存，内容为原始 stdout 逐字节拷贝。

## 文件

| 路径 | 说明 |
|---|---|
| `logs/world-*.stdout.log.txt` | 发布包 `game_client.exe` 三轮尺寸/CPU 采样原始 stdout（`sample_window.py` 产出）；`size-runs.jsonl` 为提取的摘要 |
| `logs/profile-*.log.txt` | profiling 构建逐帧 `FRAME-PROFILE` 日志（`build_profile.py` 口径，见下） |
| `logs/profile-posecheck.log.txt` | 追加 `POSE-PROFILE` 打印后的单轮日志（确认实际存在 122 脚本单位、121 姿态实例） |
| `scripts/build_profile.py` | 从提交 `388b8488` 的 `git archive` 源码副本插入 14 段 `Instant::now()` 计时、省略层环境变量与 HUD 复读计时，并直接调用 `rustc` 生成 profiling 可执行文件（复用 release 构建依赖 rlib） |
| `scripts/windowed-instrumentation.patch` | `crates/war3/src/bin/game_client/windowed.rs` 相对 `388b8488` 的完整插桩 diff（含 `WAR3RS_PROFILE_OMIT_TERRAIN/WORLD/POSE`、`POSE-PROFILE`、`HUD-PROFILE-READ/TEXTURES`、`FRAME-PROFILE`） |
| `scripts/sample_window.py` | 发布包窗口尺寸与进程 CPU 采样脚本（Win32 `SetWindowPos`/`GetProcessTimes`） |
| `scripts/analyze.py`、`scripts/analyze2.py` | 解析 `FRAME-PROFILE` 稳态帧（`ts_ms >= 7000`，`--ms 12000/18000` 运行）中位数/以 14 段列口径；`analyze2.py` 兼容早期 12 段日志 |
| `scripts/profile-columns.json` | 14 段计时列名 |
| `scripts/size-runs.jsonl` | 三轮发布包采样的摘要 JSONL |
| `scripts/rustc-args.txt` | profiling 构建实际传给 `rustc` 的参数记录（本机路径，仅供审计） |

## 运行方式（分析时在本机仓库根目录执行）

```powershell
# 1) 构建 profiling 可执行文件（要求本机已有同提交 release 依赖产物）
python scripts/build_profile.py

# 2) 逐轮采集（工作目录=仓库根）
.\game_client_profile.exe --datadir .\testdata\WarcraftIIIFrozenThrone `
  --map '.\testdata\DotA v6.83d.w3x' --window --ms 12000 --prefs-store memory `
  > .local/ingame-fps-analysis/profile-detail.log

# 省略实验仅用于归因（环境变量存在即跳过对应层，不是产品分支）
$env:WAR3RS_PROFILE_OMIT_TERRAIN = '1'
$env:WAR3RS_PROFILE_OMIT_WORLD   = '1'
$env:WAR3RS_PROFILE_OMIT_POSE    = '1'

# 3) 稳态统计
python scripts/analyze2.py
```

`sample_window.py` 直接运行 `dist/game-client/game_client.exe`，输出 `world-{small-a,large,small-b}.stdout.log`。

## 日志口径

- `FRAME-PROFILE` 行格式：`ts_ms=<ms>,size=<w>x<h>,<14 段微秒>,<world_model_instances>,<world_particle_batches>`；
  早期四轮（`profile-detail.log.txt` 之前）只有 12 段，`analyze2.py` 按文件名分口径。
- 剖析对象是**重建端** `game_client`；未投 REA job、未启动或附加原版 `War3.exe`、未做原版帧率对拍、GPU 时间戳或帧捕获。
- 省略实验轮缺少对应层，只用于拆解单帧成本，不代表产品行为；正式修复后的验证见 `docs/INGAME_FPS_ANALYSIS.md`。
