# 主链输入环班（input_ring）任务记录 · 2026-11-16

## 目标

闭合主链输入环的库侧缺口：**帧间输入采集 → 逐帧 drain → `FrameInput.inputs`**。
窗口宿主（winit/未来真窗口入口）在两帧之间累积事件，帧构造时一次排空喂给
`frame_driver::FrameDriver`（步①输入采集既有链零改动）。

查库结论（认领前核对）：
- game_client 窗（plan-game-client-20261116.md §5/§7）windowed 模式明确
  「**不接游戏键义路由，E-0174 归属窗**」=输入面未被占，本班承接；
- 输入与命令域窗（war3rs-input-cmdqueue，两刀已收班）产物
  `game_input::source`（`NormalizedInput` 全 D7 消息表/`winit_key`/
  `from_normalized`→`SourcedInput`）**全部只读消费，零文件重叠**。

## 证据 ID（纯消费，零新取证）

- **E-0174 D7**（主消费）：引擎输入回调逐消息表/键码门/环形压入——
  归一化单一源=`normalize_ring`/`NormalizedInput`（本班零复制零新语义）；
- E-0094④（press→release→click 激活链——环排空经总线可复现暂停命令对）；
- E-0117④（修饰键=消费期活读非事件流——环内无 ModifierProbe 事件位，
  读数经宿主另行供给，本班不镜像）；
- E-0213 面③（CameraPanTick 输入起源未证〔未决①〕——平移不入环，恒
  宿主显式输入承载）；
- E-0231 刀13（`FrameInput` 供给面=本环的下游）。

## 资源/REA 依赖

零新 REA job。语料：war3.mpq 档内 (2)BootyBay.w3m（集成测试用）。

## 实现范围

- 新增 `crates/war3/src/input_ring.rs`（lib.rs 注册，非 render 门——只依赖
  game_input/glue::evtrt/frame_driver 既有面）：
  - `InputRing`：`(InputOrigin, NormalizedInput)` 对 FIFO 采集（到达序=
    发生序；无容量语义——引擎 RingLog16=诊断环形日志非输入队列，**不镜像
    不类比**，档头注记）；
  - `push(origin, norm)` / `push_winit_key(WinitKeyInput)`（薄包装
    `source::winit_key`，origin=Winit）；
  - `drain(gate) -> Vec<SourcedInput>`：逐条 `from_normalized`（键盘族→
    真事件；鼠标/字符/IME/焦点族→`InputEvent::Unknown` 结构化去向注记
    ——「无会话命令面在证」零伪造命令）；排空=逐帧消费语义；
  - `drain_frame(ts_ms, gate, send_readings, outbox_flush) -> FrameInput`：
    一步装配整帧输入（环+读数+装配参数）；
  - `pending()`/`len()` 审计面。
- `crates/war3/src/lib.rs`：`pub mod input_ring;`+档头一行。
- 测试 `crates/war3/tests/input_ring_e0174_e0231.rs`：FIFO 序+排空语义/
  winit 键三态分类/press→release 暂停命令对经驱动帧①步（Booty Bay 真档
  集成）/鼠标·字符·IME→Unknown 零命令/混合来源标签/`drain_frame` 装配
  对合/修饰键非事件位注记。
- 登记：EVIDENCE E-0174 开发列+e0174.md 消费注记+TRACKS TR-WIN 行。

## 边界（勿越）

1. **零新事件语义**：环只做收集/排序/排空；VK 转写/消息归一化/去向注记
   单一源=`game_input::source`，本班不复制不放宽；winit 非键盘事件的
   →NormalizedInput 构造=宿主域（变体即结构体，宿主自构造），本班不造
   winit 鼠标适配面（不猜掩码位语义）。
2. **不镜像引擎环**：RingLog16=wndproc 诊断日志（320B 环形带），非输入
   队列；本环=宿主侧帧间采集，容量/覆盖语义不宣称。
3. **修饰键读数不入环**（E-0117④ 活读）；CameraPanTick 不入环（起源
   未证）；两者恒显式输入承载。
4. 不改 game_input/frame_driver/world_entry 本体（`drain_frame` 只消费
   FrameInput 既有构造器）。

## 未决项（沿留）

- winit 鼠标/滚轮→NormalizedInput 宿主适配（归消费窗=未来 winit 入口/
  game_client 后继，掩码位语义须先有证据或显式宿主域标注）；
- 引擎侧环记录（Win32Ring 来源）的宿主采集接线（wndproc 泵后端=win32
  门 FFI，真窗口运行期面）。

## 验证结果

**冻结树 HEAD 89c10fd4 单变量验证**（主树他窗 entity-state-layer 在途破
编译不入场；worktree `../war3rs-frz-iring`+testdata Junction+隔离 target）：

- `cargo test --test input_ring_e0174_e0231`：**4/4 全绿**（FIFO 序+排空
  语义+winit repeat 三态/press→release 暂停命令对经驱动帧①步〔Booty Bay
  真档：会话镜像置起+出站镜像 1 条+ledger OutboundEnqueued+GAME_STATE
  分立锚〕/非键盘六族全 Unknown 零命令〔世界驱动 6 ticks 不受影响〕/
  修饰键=活读投影非事件位）；
- lib 单测 input_ring 2/2（roundtrip+drain_frame 装配对合）；
- 邻域回归：frame_driver_e0231 9/9+entry_cmdqueue_e0231 5/5+
  world_entry_e0231 10/10；
- rustfmt --check 两触及文件 clean；索引格式回归 5/5。

刀中修正二则：`drain_frame` 初版经 builder 装配漏传 `send_readings`（默认
OPEN 吞调用方读数）→改字面构造；集成测 `state` 常量误入 netcmd（实为
netsession）。

登记联动：EVIDENCE E-0174 开发列+e0174.md 消费注记+TRACKS TR-WIN 行。
