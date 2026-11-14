# 窗口创建/消息泵/输入预过滤/UI 分发 P0 面闭合刀（2026-11-14，写码窗，纯消费零新 REA job）

## 目标

闭合 TR-WIN 域 P0 剩余面：窗口创建（已落 E-0078 锚定复核）、引擎输入回调 wndproc
（E-0142 未决③明示「归泵面窗」）、泵后端契约（Recording/Win32 双后端，E-0099 未决②
静态半边）、激活/失活写方、鼠标坐标转换、IME/系统命令异常消息路径、通知槽归属核对。

## 证据清单（先查库结论）

| E-ID | 状态 | 本刀取用 | 备注 |
|---|---|---|---|
| E-0011 | 部分证据 | 导入面锚（GetMessage/Peek/Dispatch 消息循环在导入面） | 只引用不重证 |
| E-0012 | 部分证据 | 主窗/BlizPlay 创建序列（E-0078 已消费） | 锚定复核 |
| E-0078 | 已验证 | window/{contract,backend,recording,win32} 既有面；后端契约扩展挂载点 | 消费注记 |
| E-0094 | 投递链契约闭合 | pump 既有；外框门 [0x6fbdaa1c] 写方收口引用 | 消费注记 |
| E-0099 | 已验证 | wndproc.rs 两窗面（激活/失活 BlizPlay 已落）；win32 接线未决②静态半边 | 消费注记 |
| E-0104 | 已验证 | pump.rs 泵/预滤/分发器；空闲链门读侧；退出对=环读/填充界 | 消费注记 |
| E-0133/0137/0141 | 已验证 | RingLog16/修饰键既有模型（复用） | 不改语义只追加 |
| E-0146 | 已验证 | input.rs 门禁面（焦点门/TAB） | 只读引用 |
| **E-0142** | 部分证据 | 事实：FUN_6f153710=输入回调真身（LRESULT 前端）；**未决③「逐消息表归泵面窗」=本刀**；主 switch 伪码全文在 `evidence/summaries/e0142-backend-tail.txt` §0x6f153710 | 收口注记 |
| **E-0174** | 部分证据（开发=未开发） | **D7 五内层体**：FUN_6f153650 环压入体/6f152dc0 键码门/6f152d00 掩码门/6f153df0 鼠标缓存/6f152ca0 回中 + 20 行消息表（`evidence/summaries/e0174-g1res.txt` §G） | 消费注记+开发列 |

目标哈希：Game.dll `e04d1716…7b09d0c3a`（两摘要内置断言）。

## 范围→落点映射

1. **主窗/BlizPlay 创建**：已落（E-0078 window/backend.rs）；本刀仅锚定复核，零改动。
2. **wndproc**：主窗/BlizPlay 已落（E-0099）；**缺口=引擎输入回调 FUN_6f153710**
   （第三个 wndproc，设备装配 0x6f027f06 `MOV EDX,0x6f153710` 安装、留存
   DAT_6fbc5434）→ `window/input_wndproc.rs` 新模块。
3. **消息预滤/加速键/焦点**：已落（E-0104 prefilter + E-0146 input）；零改动。
4. **鼠标坐标转换**：FUN_6f153710 WM_MOUSEMOVE 双模式（DAT_6fbdaa10 门：绝对
   ScreenToClient vs Δ+回中 FUN_6f152ca0）+ 缓存 FUN_6f153df0 → 同新模块。
5. **GetMessage/PeekMessage/DispatchMessage 关系**：泵已落（E-0104 run_pump）；
   **缺口=泵后端契约**（测试各自 mock→生产级 Recording 后端 + win32 FFI 静态接线）
   → recording.rs/win32.rs 追加。
6. **通知槽 60/61/66/67**：E-0169 已收口且落码 glue/ctrlrt.rs（红线：不修改 Glue
   页面业务）→ 本刀零改动，归属核对入档。
7. **激活/失活**：BlizPlay 面已落；**缺口=WM_ACTIVATEAPP→DAT_6fb673ec 空闲门写方、
   WM_ACTIVATE→按键掩码清零** → 新模块承载（与 pump::targets::IDLE_FLAG 同址跨模块锚）。
8. **异常消息路径**：IME 域 0x10d/0x10e/0x10f/0x281/0x282 受 DAT_6fbdaa14 门、
   0x283-0x285 吞、WM_CLOSE/SC_CLOSE/SC_KEYMENU 分态、0x407 中继（已落 prefilter）
   → 新模块承载 IME/系统命令族。

## 实现范围

- `crates/war3/src/window/input_wndproc.rs`（新）：targets 锚（体界/五内层体/全局族）+
  `key_gate`（FUN_6f152dc0 全表：字母数字直过/F1..F12 +0x290/全 switch 表）+
  `mouse_button_gate`（FUN_6f152d00）+ `EngineInputState`（DAT_* 全局快照）+
  `EngineWndprocIo`（OS 查询/效果面：GetCursorPos/ScreenToClient/SetCursorPos/
  SetCapture/ReleaseCapture/GetWindowRect/GetACP/修饰键探针/DefWindowProc/输入钩）+
  `engine_input_wndproc` 20 行逐消息转录（返回 LRESULT）。
- `crates/war3/src/window/pump/deliver.rs`（追加）：`RingLog16::push_record`
  （FUN_6f153650：next=0xf 回绕；next==读游标→先推进读游标〔满环覆盖丢弃〕；
  写五字段 {+0 hwnd,+4 msg,+8 栈1,+0xc 栈2,+0x10 栈3}；填充界=next）。
- `crates/war3/src/window/recording.rs`（追加）：`RecordingPump`——PumpHost 生产
  记录后端（脚本驱动 peek/get/prefilter 结果+消息注入+空闲门/探针+调用日志）。
- `crates/war3/src/window/win32.rs`（追加，feature="win32"）：`Win32Pump` PumpHost
  FFI 静态接线（PeekMessageA(PM_NOREMOVE)/GetMessageA/TranslateMessage/
  DispatchMessageA + PrefilterIo 的 TranslateAcceleratorA/SendMessageA 中继；
  sink=注入列表〔引擎内部分发器非 FFI〕；默认档 stub）。
- `crates/war3/src/window/mod.rs`：一行 `pub mod input_wndproc;` + re-export。
- 测试：`tests/window_input_wndproc_e0174.rs`（消息表逐行+键码门全表+掩码门+环推入
  机械层+活档锚）+ `tests/window_pump_backend_e0104.rs`（Recording 泵五场景重演+
  wndproc→环→泵退出对闭环集成：入队→exit_pair_changed→pop 记录→空闲门写方联动）。

## 证据契约（行为分支→证据指认）

- WM_ACTIVATEAPP→空闲门写 wparam（E-0174 D7 表 0x1c 行；E-0104 未决③写方定案收口）。
- WM_ACTIVATE→掩码清零+入队(0,0,0)（D7 表 0x6 行）。
- WM_SIZE→外框门=lParam；0x7e 共体仅 DISPLAYCHANGE 抑制位非零时写（D7 表 0x5/0x7e 行；
  E-0094 第二泵外框门写方定案收口）。
- 键盘四消息键码门全表+特码分态（0x303=F4 修饰键探针/2=alt 钩优先；D7 表+伪码全文）。
- WM_CHAR>0x1f：>0x7f 先 GetACP()；入队字面 (short)lParam（**e0174 未决②沿留**：
  字符经寄存器入队可能性未做汇编级确认，按伪码字面转录）。
- IME 族 0x10d/0x10e/0x10f/0x281/0x282 门+0x283-0x285 吞；0x281 lParam 置 0 后落尾
  （不画组字窗，D7 表）。
- WM_MOUSEMOVE 双模式坐标转换+缓存/回中（D7 表 0x200 行+两体内伪码；回中=rect.right/2、
  rect.bottom/2 字面——非 (left+right)/2）。
- 鼠标八键掩码门 1/4/2/8/0x10+SetCapture/ReleaseCapture+DAT_6fbdaa34 释放守卫
  （D7 表+FUN_6f152d00 伪码）。
- WM_SYSCOMMAND 次序：SC_CLOSE→入队返 0；钩非空→钩尾；SC_KEYMENU→返 0；余 DefWindowProc
  （伪码字面次序，钩检查在 SC_KEYMENU 之前）。
- **勘误候选（登记 e0174 归属注记）**：D7 表 0x215 行名「WM_MOUSEHWHEEL」误——0x215=
  WM_CAPTURECHANGED（公开 SDK 值；WM_MOUSEHWHEEL=0x20E）；行为面（清掩码+重取光标坐标
  入队=捕获丢失恢复形）支持。码按 WM_CAPTURECHVERAGE…WM_CAPTURECHANGED 命名。
- 环压入体字段载体：+0/+4=ECX/EDX 寄存器载（伪码全程无重装载=wndproc 入参 hwnd/msg；
  门后调用点的寄存器重装载不能排除——与未决②同族，显式注记）。

## 红线核对

- 不修改 glue/**（通知槽已落 ctrlrt.rs，零触碰）；不启动 War3.exe；Win32 FFI 全部
  feature="win32" 门内；默认测试全走 Recording 后端（win32 档仅 cargo check 编译门，
  沿 E-0078 先例）；不投新 REA job。

## 未决项（沿留，不猜）

- e0174 未决②：WM_CHAR/键盘入队字段寄存器级确认（伪码字面承载）。
- e0174 未决③：DAT_6fbdaa18 输入钩写方（0x6f153700 附体）与 DAT_6fb673e8 写方。
- FUN_6f153df0 +8 槽 ECX 载体值（伪码不解引用语义，显式入参承载）。
- 修饰键探针在 0x303 路的 ecx 装载（同族寄存器缺口，io 查询面承载）。
- win32 后端运行期窗口验证（E-0078 未决④/E-0099 未决②动态半边沿留）。
- FUN_6f0eca00（D3D 主窗 wndproc）逐消息面（D2 四窗归属已证，wndproc 体未消费——
  归后续刀）。

## 验证口径（触及面+同域回归）

新套件双跑 + 回归：window_pump_e0104/window_pump_tail_e0137/window_e0078/
window_wndproc_e0099/window_dispatch_e0094/window_input_e0146/glue_dispatch_e0094 +
evidence_index_format（登记后）+ cargo check -p war3 --all-targets 与 --features win32
双档 + rustfmt 触及文件。全量归收班级（用户令：写码刀聚焦验证）。

## 验证结果（2026-11-14 实跑输出为准）

- 新套件：window_input_wndproc_e0174 **15/15**（锚活档/键码门全表/掩码门/激活失活/SIZE·DISPLAYCHANGE/关闭系命令/键盘族/WM_CHAR/IME 族/坐标双模式/八键捕获/滚轮捕获丢失/尾钩/环机械层/回中半幅）；window_pump_backend_e0104 **8/8**（Recording 泵净环调用序全档/WM_QUIT 态槽 0xE/预滤消费最近出口/Dispatch 后失配无复探询/空闲链两态/闭环二则〔压入→泵尾序弹出、失活→空闲门→双工作体〕/win32 stub）。
- win32 门内：--features win32 下 window_pump_backend_e0104 **8/8**（含 win32_pump_shape：空环对查相等/门 0 开/压入失配/预滤缺省关零 FFI）+window_e0078 8/8。
- 同域回归 9 套件 **100 测全绿**：window_pump_e0104 41/window_pump_tail_e0137 5/window_e0078 8/window_wndproc_e0099 3/window_dispatch_e0094 13/window_input_e0146 4/glue_dispatch_e0094 7/window_observer_e0133 12/window_observer_e0141 7。
- `cargo check -p war3 --all-targets` 与 `--features win32 --all-targets` 双档零错；clippy 本刀文件零警（input_wndproc/recording/win32/deliver 零命中；工程余警=基线族在档）；rustfmt 触及文件 clean。
- 过程记录：共享树两度被他窗在途改动瞬态破编译（fdf/registry 中途态）——轮询自愈未触碰；EVIDENCE.md 编辑期他窗并发写入一次，重读后落笔；测试期自纠四处笔误（WM_CLOSE 入队字段=字面 (0,0,0) 非 lParam/X 键入队高字=标志字/GetACP 触发=wparam 低字节>0x7f/环形第 16 推即丢最旧），全部按 raw 复核后修正。
- 沿留未决见上「未决项」节+e0174.md 消费注记。
