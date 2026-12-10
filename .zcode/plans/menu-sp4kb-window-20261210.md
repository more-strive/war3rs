# SP4KB-W：屏 4 `NewProfileEditBox` 窗口键入接线刀（菜单台账 R161）

日期：2026-12-10。开窗 HEAD 见收尾段号位。纯消费写码窗：零新 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR。

## 目标

`crates/war3/src/menuflow/window.rs` 的 `KeyboardInput`／`Ime::Commit` 路由扩 `Some(4)` 臂：屏 4 档案板
`NewProfileEditBox` 接收窗口键入——按下先走已证编辑键（消费即止），其余事件落回字符域或导航尾；
IME 提交沿用现有字符域与 Ctrl/Alt 规则；ESC 保留给弹窗关闭/屏退回导航。只改 `window.rs` 接线与
本窗定向测试；**不改 `runtime.rs`、`sp_profile.rs`、档案 I/O**（屏 4 列表与落盘归另窗）。

## 证据 ID 与依赖（查库命中即引，零重复取证）

| ID / 位置 | 取用面 |
|---|---|
| E-0315 收口注记五（`docs/evidence/e0315.md`） | 契约 **C-SP4-KB**：window.rs 键盘路由屏 4 臂→`feed_profile_char`/`feed_profile_key`（R128 备接口）→ProfileBoardState 编辑框；字符域=u16 码位（case2 形）、键域=引擎键码（E-0174 键码门表）；验收=屏 8/11 既有向量域同形扩展 |
| E-0315 消费注记七（同档） | R128 备接口与 mouse.rs `Some(4)` 点击聚焦臂已落；沿留「窗口层键入接线归粒子偏好窗」＝本窗承接面 |
| E-0174 D7 逐消息表（`docs/evidence/e0174.md`） | 键码门表（ESC 0x1b→0x200、Enter 0x0d→0x201、Backspace 0x08→0x202、方向/Home/End/Delete 族）；WM_CHAR 印刷域；IME 域门；`edit_engine_key_of`＝该表在档落码单源（tests/window_input_wndproc_e0174 钉死），本窗复用不新造映射 |
| E-0244 ①③（`docs/evidence/e0244.md`） | 投递原语 FUN_6f05ae90 sink 链 consume-stop；0x40060064 主臂→键码查找 FUN_6f099b30→槽21；0x40060067→当前对象→槽20 OnChar；0x40060068→槽24（OS 泵/IME） |
| `evidence/summaries/e0122b-sp4rows-ev.txt` §F5 | case4=单键（EDX=键码，节点型 0x1c）；case2=字符流（count+u16 数组 `movzx word` 逐字，节点型 1）；case1=键+掩码快照；kind 值域=E-0174 未决②沿留 |
| E-0108④ / E-0315 事实⑤ | CEditBox 槽21 键表（0x200 失焦/0x201 回车/0x202 退格/0x209 删除/0x204/0x206 左右/0x20a/0x20b 首尾）、槽 11 0.5s 光标闪烁（共享承载） |
| E-0334 C10 | 编辑框光标闪烁/光标域共享承载（不改） |

基准身份核对（开工实测 `sha256sum`）：War3.exe
`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、Game.dll
`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` —— 与 `docs/EVIDENCE.md`
基准行逐字一致。

## 证据契约（窗口路由层转录映射）

引擎序（收口注记五＋E-0244①③）→窗口承载（winit 域）：

1. **case4 单键臂** → `WindowEvent::KeyboardInput` Pressed：
   `edit_engine_key_of(code)`（E-0174 键码门域，在档单源）→ `.filter(|&k| k != 0x200)`
   （ESC 0x200 保留给弹窗关闭/屏退回导航链，C-SP4-KB「调用方先行保留」）→
   `MenuRuntime::feed_profile_key(ek)`；返回 true（sink 链 consume-stop）则事件止，不落导航尾。
2. **case2 字符流臂** → 同事件 `event.text` 域：`!mods.ctrl && !mods.alt` 门（组合键不入编辑框）
   下逐字符 `filter(|c| !c.is_control())` → `feed_profile_char(ch)`；任一消费则事件止。
3. **IME 提交（槽 24 域）** → `WindowEvent::Ime(Ime::Commit)`：沿用现有 IME 臂形状
   （逐字符 `filter !is_control` → feed；无 Ctrl/Alt 检查——提交文本已过组合域），扩 `Some(4)`。
4. **未消费面**：编辑键失配（如字母/数字无 text、失焦、模态弹窗 `dialog_visible()` 门）→
   `false` → 落回既有 `vk_of(code)` 导航尾（`feed_face`），与屏 3/8/11/列表屏共用。
5. **行为等价抽取**：现有 Pressed 块（timer clock＋Some(3)／Some(8|11)／列表屏 Backspace 三臂）
   抽为 `route_editbox_press(&mut MenuRuntime, now, mods, code, text) -> bool`，IME 块抽为
   `route_ime_commit(&mut MenuRuntime, now, text)`——臂逐字搬移不改行为，headless 测试驱动同一
   函数体（＝窗口臂实际分派面，非直调 runtime 接口）。

## 验收预期（写码前钉死；期望值取自证据档与既有套件向量域，非实现输出）

| # | 输入（走 `route_editbox_press`/`route_ime_commit`，mgr.current==Some(4)） | 预期 |
|---|---|---|
| T1 | 点击 `NewProfileEditBox`（获焦）→ KeyA text="a" → "b" → "c" | 三次均 `true`；`edit.text=="abc"`；不落导航 |
| T2 | text="Hero" 后 Backspace / ArrowLeft / ArrowRight / Delete / Home / End | 全 `true`；text/cursor 按 CEditBox 键表语义（删尾/左移/右移/右删/到 0/到尾） |
| T3 | Enter（text=Some("\r") 或 KeyCode::Enter） | `true`（0x201 登记读数 `last_enter_engine_key=Some(0x201)`，不派发 case——sp_profile 未决①口径）；屏号不变 |
| T4 | `route_ime_commit("雷神")` | 逐字入框 `edit.text=="雷神"`（UTF-8 字节门 15 内）；控制字符被滤 |
| T5 | 未点击（未聚焦）输入；点击框外失焦后输入 | 均 `false`（`handle_char` 未聚焦门）；落导航尾（KeyA → unrouted 面，屏 4 不变） |
| T6 | `show_war3_dialog` 后输入字符/编辑键 | 均 `false`（`dialog_visible()` 模态门经路由面命中） |
| T7 | 聚焦态按 ESC（KeyCode::Escape） | `route_editbox_press` 返回 `false`（0x200 过滤＝路由不吞）；随后 `vk_of(0x1B)`→`feed_face(Escape)` 走既有导航尾退回屏 2（E-0167⑥ 族） |
| T8 | 屏 3／8／11 回归 | `menu_editbox_caret_e0315` 全绿＋`menuflow::runtime` 全绿（抽臂行为等价）；屏 8 臂路由消费抽后仍命中（同套件覆盖） |

同域回归（仅直调 runtime 接口，按派工令作非分派面佐证）：`cargo test -p war3 --lib sp4_profile_board`。

## 命令与验证口径

- `cargo check -p war3 --bin menu_preview`
- `cargo test -p war3 --lib menuflow::window`（含本窗新测）
- `cargo test -p war3 --lib sp4_profile_board`
- `cargo test -p war3 --test menu_editbox_caret_e0315`
- 触及文件 rustfmt；`cargo test -p war3 --test evidence_index_format`（EVIDENCE 行改动门）。
- 全量未跑（多窗口令 2026-12-05）。实际输出回填下方「验证结果」。

## 未决项（登记移交，不写猜测）

- U1 屏 4 初始焦点写站沿留（e0315 收口注记五；候选=屏入场带，FUN_6f098890 清 TABFOCUSNODE／
  FUN_6f09cca0 焦点移交族 E-0061 在档可作下一取证入口）——本窗沿用点击聚焦。
- U2 Enter 登记事件（0xa/0x6/0xb）语义未证（sp_profile 未决①）——窗口层照实只喂 0x201，不派发。
- U3 泵记录 kind 值域=EDX 域（E-0174 未决②）沿留；本窗不造 kind 面。
- U4 键码门表 F 键/PgUp/PgDn 域（0x20c..）未入 `edit_engine_key_of`——E-0174 门表在档、归其归属
  窗扩表；本窗零改映射。
- U5 模态弹窗下 ESC→弹窗关闭链（`feed_face` 已证键路）归 E-0246/E-0272 域，本窗不改。

## 实现范围

- `crates/war3/src/menuflow/window.rs`：抽 `route_editbox_press`／`route_ime_commit`（三既有臂逐字
  搬移）＋新增 `Some(4)` 两臂（KeyboardInput Pressed／Ime::Commit）；`mod tests` 增屏 4 路由向量组
  （自搭 assemble boot2→真实点击入场→真实点击聚焦，助手生态对齐 runtime.rs 既有 sp4 形）。
- 不触：`runtime.rs`、`sp_profile.rs`、`mouse.rs`、`menuflow.rs`、Cargo.toml、他窗在途件。

## 号位

开窗 HEAD `10a20ba0`（台账末节实读第 160 轮＝PKG-W 已落；R158/R159 同日先落）——本窗认领菜单台账
**R161**；提交前重读台账末节核定 161 空位维持。班中他窗在途（SP4ROWS-W 落盘窗：sp_profile.rs／
glue/{mod,cases/single_player}.rs／profile_store.rs／runtime.rs;音频/粒子系各件）零触碰零卷入。
班中后段他窗 runtime.rs 在途 mid-edit 破 lib 编译（E0507 `last_add_disk` @runtime.rs:2068）——
非本窗面零代修；本窗套件读数在破前实测全绿，evidence_index_format 按隔离树配方
（git archive HEAD=`10a20ba0`＋本窗四共享档叠加＋独立 CARGO_TARGET_DIR=.local/menu-w10-iso/target）
出读数。

## 验证结果（实际输出）

- `cargo check -p war3 --features "render fontraster" --bin menu_preview`：**EXIT=0**（13.22s）；
  warning 全落他窗在途/既有文件（lan.rs／world_runtime／game_input/router_arms／runtime.rs:3056），
  window.rs 零警。
- `cargo test -p war3 --lib menuflow::window`：**5 passed / 0 failed**（含本窗新两测
  `sp4win_screen4_keyboard_routes_typing_edit_keys_gates`、
  `sp4win_screen4_escape_not_consumed_returns_to_navigation`；T1–T7 全命中——首轮跑曾红于本测试
  期望算术〔"Hero"→"Her" 删 'e' 期望笔误 "Hro"〕，修期望后绿；实现行为零改）。
- `cargo test -p war3 --lib sp4_profile_board`：**1 passed / 0 failed**。
- `cargo test -p war3 --test menu_editbox_caret_e0315`：**8 passed / 0 failed**（屏 3/8/11 回归）。
- 同域扩展 `cargo test -p war3 --lib menuflow::`：**83 passed / 0 failed**。
- `evidence_index_format`：**5 passed / 0 failed EXIT=0**（隔离树，见号位节）。
- rustfmt：触及增量干净（残余 diff 仅 window.rs:5/14 import 区＝HEAD 既有陈旧基，HEAD 版同 diff，
  不动）。
- 全量未跑（多窗口令 2026-12-05）。

