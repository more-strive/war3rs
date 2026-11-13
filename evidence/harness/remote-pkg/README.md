# 他机执行包（K2 标定期 + 运行期⑤⑥⑦）

建档：2026-11-13。性质：**执行手册 + 打包/回收工具**，不是证据档、不是验收依据。
依据链：`evidence/harness/k2-calibration-plan.md` §3（六项清单）、`k2-20261112.md` §9（K2 裁决）、
`k2-calibration-20261112.md`（受控矩阵 + 断言建议）、`.zcode/plans/plan-next-batch-20261113.md` T1。

## 0. 边界（先读这段，再动手）

- 本包**只能在本机以外的 Windows 机器执行**。本机（当前电脑）`War3.exe` 禁开、禁 attach（2026-11-13 用户令）。
- 本包不含原版资产、不含 War3.exe、不含探针源码。原版安装由执行机自备并校验身份。
- 本包**不产出验收结论**。产物回收后由仓库侧断言脚本判绿/红，判定归用户。
- 执行机上**不要**修改场景 JSON、不要改 recorder 参数矩阵、不要挑跑次。矩阵是判定输入的一部分。

## 1. 包里有什么

| 文件 | 用途 | 在哪跑 |
|---|---|---|
| `manifest.py` | 生成/校验语料与二进制清单（sha256+字节数） | 本机生成，他机校验 |
| `manifest.txt` | 上者生成的清单（打包时随包分发） | 只读 |
| `collect.ps1` | 把一批 bundle 打成 zip + 逐包 sha256 | 他机 |
| `probes/README.md` | 进程内只读探针的外置约束与配方（**源码不入仓**） | 他机 |
| `../../harness/scenarios/*.json` | 场景语料（K2 主用 2 份，见 §4） | 他机只读消费 |
| `../../harness/captures/k2cal-20261112/` | 11-12 受控矩阵 10 份对照捕获 + 3 份顺带项捕获（`e0206-save-attempt1/2`、`e0219-ring-scenario-cap`）+ MANIFEST | 对齐基准 |

> 注：基线 `k2cal-20261112/MANIFEST.txt` 只登记 10 份 K2 矩阵包，另 3 份属顺带项采集（不在 K2 判定范围）。
> 本包 `manifest.txt` 覆盖该目录全部 13 份，用于完整性校验，不改变判定范围。

## 2. 执行机前置校验（任一不满足即停，不要"跑通再说"）

1. **原版身份**：war3.exe 版本 `1.27.0.52240 en-US`，i386。与 `docs/EVIDENCE.md` 基准身份一致；不一致则全部产物作废。
2. **隔离副本**：把整个安装目录复制到独立路径再跑，**不动安装源目录**。原版会向 HKLM 写 `InstallPath/GamePath`（E-0204），副本跑可避免污染。
3. **显示与捕获前提**：Desktop Duplication 要求被测窗口在前台且可见。录制期间**不要锁屏、不要切走、不要最小化**；屏幕分辨率/缩放与录制参数记录在 `bundle.environment` 里，不要中途改。
4. **无并发**：同一时间只跑一个 recorder 实例；跑完立刻收进程（`Stop-Process`），不要留后台。
5. **冷启动**：每跑都是冷启动（进程全新），不叠跑、不复用已开窗口。
6. **网络**：K2 主包**不需要**联网；E-0207 需要联网对局，单独跑（见 §7）。

## 3. 构建

```powershell
cargo build -p war3-recorder --release
# 产物：target\release\war3-recorder.exe（~486 KB，无原版资产依赖）
```

构建后先做**无桌面自检**（不需要 War3.exe、不需要显示器）：

```powershell
.\target\release\war3-recorder.exe --plan-only --scenario evidence\harness\scenarios\menu-options-return-noesc.json
# 期望：scenario: menu-options-return-noesc (2 steps, timeline 4 events)
#       capture window: 0..5360 ms (timeline end 2360 ms) + 4 行事件
#       rc=0
```

自检失败 = 场景解析或工具链问题，**先修再上机**，不要带病采集。

## 4. 录制矩阵（K2 标定期，10 跑）

| 场景 | 跑次 | 命名 |
|---|---|---|
| `menu-options-return-noesc` | 5 | `<scenario>-r1` … `-r5` |
| `menu-options-return` | 5 | 同上 |

固定参数（**不要改**）：

```powershell
.\target\release\war3-recorder.exe `
  --scenario evidence\harness\scenarios\<scenario>.json `
  --out <批次目录>\<scenario>-r<i> `
  --inject sendinput `
  --tail-ms 3000 `
  --pcm-segment-ms 200
```

- `--out` 目录**必须不存在**：recorder 拒绝覆盖已存在的 `bundle.json`（`write_refuses_overwrite`）。跑前删干净或换新批次目录。
- 节奏两案（`--frame-mode arrival|fixed_tick` + `--frame-div n`）属标定 A/B，跑完主矩阵后再单独开一组，不要混进这 10 跑。
- 每跑记录：rc、起止墙钟时间、`bundle.environment` 是否完整（GPU/驱动/OS/刷新率/DPI，取不到为 null 属允许）。

## 5. 回收

```powershell
.\collect.ps1 -Batch <批次目录> -Out k2cal-<日期>.zip
# 产出：<批次目录>\MANIFEST.txt（逐 bundle sha256 + 字节数）+ <Out>.zip + zip 的 sha256
```

把 **zip 与其 sha256** 回传。仓库侧落 `evidence/harness/captures/<批次>/`（保留 `MANIFEST.txt` 原样）。

## 6. 回灌与断言

回收后的目录按批次放置：

```
evidence/harness/captures/k2cal-<日期>/
  MANIFEST.txt
  menu-options-return-noesc-r1/bundle.json
  ...
```

断言执行（仓库侧，只认实际输出）：

```powershell
$env:WAR3_K2_CAPTURES = "evidence\harness\captures\k2cal-<日期>"
cargo test --features harness --test harness_k2_calibration
```

- 未设 `WAR3_K2_CAPTURES` 时默认仍指 `k2cal-20261112`（原 10 份对照），行为不变。
- 断言口径（K2 终裁 2026-11-12）：**EVENTS 精确序列全等 + 帧/段计数窗口**；帧哈希/PCM 哈希在这两个场景族**不设断言**（跨跑非确定性已定案），不要拿哈希失配当失败。
- 失败即失败，不解释成"环境噪声"——除 `bundle.environment` 缺项导致的可归因差异，须逐条写进回收说明。

## 7. 他机顺带项（与主包分开跑，各自独立判定）

| 项 | 内容 | 前置 | 与主包关系 |
|---|---|---|---|
| E-0205 余面 | cinematic 两态时长复现（禁令前两态时长不一致未复现） | 可正常播放片头 | 独立，需单独录制 |
| E-0206 深层 | 装载进度值生产方（进程内读，残洞已收窄为单点） | 只读探针（见 `probes/README.md`），**须用户单独明示** | 独立，需装载场景 |
| E-0207 | 游戏结束屏 case2 投递方 | **需联网对局环境**（K4 同类） | 独立，环境可能仍缺 |
| E-0104 环形带 | 环形带时序采样与退出对演化 | 可正常进出对局 | 可与 E-0207 同批 |

**没有明示批准就不要跑 E-0206 探针。** 探针限只读原语（Toolhelp / OpenProcess / PEB32 walk / ReadProcessMemory），零注入、零写内存、零终止进程。

## 8. 失败处置

| 现象 | 处置 |
|---|---|
| recorder rc≠0 | 原样回传 stderr，不要重跑覆盖，不要改参数重试 |
| 无 `bundle.json` | 多半是启动失败或超窗；回传启动日志与窗口截图 |
| 帧数远低于窗口 | 说明窗口不在前台/被遮挡/被锁屏，该跑作废并重跑（在回收说明里标注作废跑次） |
| 事件序列与其他跑不同 | **不要挑跑**。异常跑原样回传，这是判定输入 |
| 报 `bundle.json` 已存在 | 目录复用，换新目录 |

## 9. 纪律（与本仓 AGENTS.md 同口径）

- 产物只经 §5 回收，**不入 git 手工塞**；回收后由仓库侧登记。
- 解释性文件（截图、截屏、口头描述）**不能替代** bundle；bundle 外的东西不参与判定。
- 不伪造、不补跑、不裁剪事件流、不改场景 JSON。
- 本机（开发机）不执行本包任何"启动 War3.exe"的步骤。
