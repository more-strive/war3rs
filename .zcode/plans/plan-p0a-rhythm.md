# P0 限跑班·线一 TR-HARNESS 节奏钳制刀（k2-calibration-plan §3.3 授权可先落码项）

窗口：P0 限跑班·线一写码窗（冻结 worktree `D:\code\GameCode\war3rs-wt-p0a`，detached HEAD=f340511）。
性质：纯静态写码 + headless 测试（本机禁启 War3.exe/禁 attach——用户 2026-11-13 当面约束沿守）。

## 目标

k2-calibration-plan.md §3.3 明文授权的可先落码项（§1 三行）：

1. **帧采集节奏钳制双案并行**（两案都实现为可选模式，缺省=到达驱动=既有行为）：
   - A 案「固定节拍拉取」：节拍=主显示刷新率整数分频档（60Hz→div2=30fps/div4=15fps），`--frame-mode fixed_tick --frame-div <n>` 配置化；
   - B 案「到达驱动+逐帧到达时间戳」：缺省模式，逐帧记录到达**绝对时标**（UNIX epoch μs）入 bundle。
2. **PCM 段边界绝对时标**：每段记录段首边界绝对时标（WASAPI `GetBuffer` `qpcPosition` 锚+样本钟线性内推）。
3. **环境清单**：每跑 bundle 附 `environment` 顶层可选对象（GPU/驱动/OS/刷新率/DPI），全部系统 API/注册表机械采集，取不到的字段=null 留空不猜。

## 证据 ID 与依赖

- **E-0107**（docs/evidence/e0107.md）：harness 首版 schema 单一定义点（`war3::harness`）、recorder 结构（DXGI DD/WASAPI loopback/事件流）、schema 不变原则——本刀全部消费面，零新 REA job。
- **k2-calibration-plan.md §1/§3.3**（evidence/harness/）：受控重采协议规格（节奏钳制双案/段边界时标/环境清单三行明文）+「可先落码+headless 测试，通道就位即用」授权。
- **k2-calibration-20261112.md**：定标数据档（帧密度 57-80fps 漂移=钳制动机；PCM 段哈希跨跑全互异=段边界时标动机；引用其 §7 K2 终裁接线不回退）。
- 公开 SDK 语义（非 REA 取证面，机械采集依据）：WASAPI qpcPosition（包首帧 QPC 时刻）、EnumDisplaySettings/EnumDisplayDevices、DXGI CheckInterfaceSupport、注册表 Display 类安装键 MatchingDeviceId、HKCU WindowMetrics AppliedDPI、GetSystemTimePreciseAsFileTime、FILETIME↔epoch 公开换算常数 11_644_473_600s。

## 实现范围

### war3 harness schema（加法扩展，E-0107 schema 不变原则）

- `FrameHash.arrival_epoch_us: Option<u64>`（B 案逐帧到达绝对时标；会话钟原点线性映射导出）。
- `PcmSegmentHash.boundary_epoch_us: Option<u64>`（段首边界绝对时标；qpcPosition 锚；锚不可得=None；段尾=段首+samples/rate 可导出不重复记录）。
- `CaptureBundle.environment: Option<JsonValue>`（顶层可选键；出现时必须是对象）。
- 序列化：可选字段**有值才输出**（缺省缺键）——既有捕获（evidence/harness/captures/ 全部 15 份）字节形状不变、回读/diff 行为不变。
- 既有字段名序语义零改动；`schema_version` 恒 1。

### recorder（crates/war3-recorder）

- `frames.rs`：`run_until`（到达驱动，行为保持）+ `run_until_fixed_tick`（A 案：每拍 `AcquireNextFrame(0)` 拉取最新交付更新暂存纹理，随后对暂存纹理**当前内容**采样一帧——桌面静止产出重复哈希样本，密度恒定；首帧交付前不产样本不猜；ACCESS_LOST 重建后 have_content 复位）。拉取/采样拆 `acquire_next`/`sample_staging` 共用助手。
- `pcm.rs`：每包记 `PacketAnchor{start_sample, qpc}`（qpcPosition=0 不记锚）；段边界=「样本序≤段首」最近锚线性内推（100ns 域整数运算）→会话相对 μs→绝对 epoch μs；锚缺失=None 留空。
- `segmenter.rs`：`RawSegment.start_sample`（段首边界样本序，精确无舍入——时标锚定输入）。
- `session.rs`：`Clock` 增原点绝对时刻（`GetSystemTimePreciseAsFileTime` 相继读取，线性映射规则 meta 透明可复算）/`origin_qpc`/`qpc_to_session_us`（早于原点=None）/`epoch_us_at`；`FrameRhythm::{Arrival, FixedTick{div}}`；A 案刷新率解析失败/为 0 显式报错不猜；meta 增 `frame_mode`/`frame_tick_div`/`frame_tick_refresh_hz`/`frame_tick_period_us`（B 案 tick 三键缺省缺键）/`clock_origin_epoch_us`/`clock_origin_qpc`/`qpc_freq`。
- `envinfo.rs`（新，cfg(windows)）：`gather()` → `{gpu:[{description,vendor_id,device_id,dedicated_video_bytes,luid,driver_version(CheckInterfaceSupport,常拒=null),registry_driver(Display 类键按 PCI VEN/DEV 机械对合:registry_key/matching_device_id/driver_version/provider_name/driver_date)}], os:{product_name,display_version,current_build_number,ubr}, displays:[{device_name,device_string,attached_to_desktop,primary,mode{width,height,refresh_hz}|null}], dpi_system(进程 as-returned), dpi_registry(HKCU AppliedDPI 用户会话 DPI)}`；`primary_refresh_hz()`（PRIMARY 旗标优先，ATTACHED 次选，0=无效）。
- `main.rs`：`--frame-mode arrival|fixed_tick`（缺省 arrival）/`--frame-div <n>`（缺省 2，前后置顺序无关）；USAGE 增补。
- `Cargo.toml`：windows 0.59 增三 feature（`Win32_System_Registry`/`Win32_System_SystemInformation`/`Win32_UI_HiDpi`）——recorder 非 harness 零依赖门约束面，crates/war3 门不动。
- 重建侧 `render_runner`：`environment: None`/`arrival_epoch_us: None`（离屏回读非复制层交付，锚语义不同，不猜）。

## 验证结果（只认脚本实际输出）

- `cargo test -p war3-recorder`：**26/26 绿**（segmenter 6 含 start_sample 断言、pcm 3 含锚内推/无锚 None、envinfo 5 含 FILETIME 锚点/MatchingDeviceId VEN-DEV 解析、assemble 5 含 A/B 案 meta 键形态、frames 2、main 3 含 frame-mode/div 双序解析）。
- `cargo test -p war3 --features harness --lib`：**131/131 绿**（schema 8：含既有形状无新键断言/加法字段往返/environment 非对象拒绝/非法 epoch 拒绝；diff 14：含加法可选字段不影响口径）。
- **全仓 `./war3rs.ps1 test` 实跑**：exit=101——裸 `cargo test --workspace` fail-fast 在 render_e0135 三测（既有环境挂例）处中止（中止前 86 套件 ok/699 过）。**全量裁决 `cargo test --workspace --no-fail-fast`：106 套件 ok，893 过/5 挂**，挂例=render_e0135×3（GPU 适配器 NotFound）+replay_e0214×2（testdata Replay/ 语料漂移）——两套均为基 f340511 同挂（已知环境挂例，如实登记不修不追）；p1_menu_chain_e0017 leg7（第三已知波动挂例）本轮实际 6/6 通过（wgpu/WARP 环境波动性）。
- **既有捕获可读（加法兼容实证）**：`harness_consumer_e0107` 5/5（2026-11-11 首捕获回读+对拍）+`harness_k2_calibration` 3/3（受控矩阵 10 跑全过口径）。
- envinfo API 面本机机械冒烟（临时测试跑后即删，不入仓）：GPU 双适配器+Intel Arc registry_driver 按 VEN_8086/DEV_7D51 对合挂接成功（32.0.101.8826）、Basic Render Driver registry_driver=null、OS 四值齐、displays 四屏（离桌面虚拟屏 mode=null）、dpi_registry=192/dpi_system=96、primary_refresh_hz=60——全部字段留空语义实证。
- CLI headless：`--plan-only`（exit 0 时间线展开同既有）/`--help`。
- 门禁：`cargo check -p war3 --features harness --all-targets` 0 error；`--features harness-render --all-targets` 0 error；`--no-default-features` 过；rustfmt --check 本刀 11 文件全过。

## 未决沿留

1. **双案对比择一**：A/B 两案并行采集对比归标定期执行面（他机通道或本机受控重采跑），本刀只落两案采集能力，不定案。
2. **envinfo 设备/注册表读取面真机核验**：本机冒烟已过（见上），K2 目标机（RTX 3060/32.0.16.1088）首次真实捕获时复核（与 pcm `read_format` 同先例口径）。
3. **CheckInterfaceSupport 现代驱动拒答**：本机 Intel Arc 返回 Err（driver_version=null）——注册表源已补齐驱动版本面；若 K2 目标机 NVIDIA 同拒，registry_driver 应可对合（VEN_10DE/DEV_xxxx）。
4. **A 案节拍源显示选择**：主显旗标优先/附桌面次选是本刀机械规则；DD 复制目标（适配器 0 输出 0）与主显不一致的拓扑未证——首次 A 案真实采集时对照 environment.displays 复核。
5. **帧到达时标映射精度**：QPC 原点与系统精确时钟相继读取的间隙（两次系统调用，亚 μs 级）未量化——消费方按 meta 的 clock_origin_* 可复算规则自行评估；如需更高精度可在采集侧逐帧直读 filetime（沿留不落）。
6. **A 案 tick<15.6ms 档忙等**：refresh/div>63fps 时 wait_until 尾程忙等自旋满档（既有等时策略同路径）——he机跑前如需高分频可评估让出策略（沿留）。

## 纪律声明

- 零新 REA job、零运行期动作、零 attach、零视觉面；全部行为参数有公开 SDK 语义或既有 E-0107 结构依据；schema 只加法。
- 本刀不触他窗刀面（fmt 误伤的非本刀文件已全部 `git checkout --` 还原）。
