# CMDBAR-TESTFIX-W 任务记录（audio 台账轮 88·破编译修复窗＝lib 测试补验与破面修复）

日期：2026-12-19。调度基点 HEAD=67a5878ee（fetch 同值·TLS 瞬态重试至 attempt 4 成功）。
窗口：ZCode 派工体系窗（audio 线破编译修复窗·GLM-5.3-Flash）。

## 目标

audio 台账轮 87 节沿留移交⑥消费：①实跑 menuflow 两 lib 测试（R82 同款改形件）与
cmdbar_emit_core.rs lib test；②如实记录红绿；③红＝按证据修（区分钉值过时 vs 实现回归）；
④绿＝补验收班。收口落 audio 台账轮 88 节并回写 tr-audio.md 沿留句。

## 证据 ID / 依赖

- **E-0264 增补十五②**（`docs/evidence/e0264.md`）＝cmdbar_emit_core.rs 发射核逐站转录
  契约（钉值出处：站级字节钉＝`evidence/parsers/probe_render_tail_ev.py` ②段）。
- **E-0279 消费注记十八/十九**（`docs/evidence/e0279.md`）＝静音带承载形乙（进程级单源
  `audio::category` WordView）＋R82（c9361ce88 AUDIO-W13-SILENCE-W）「menuflow 两 lib
  测试同款改形」出处（menuflow/assemble.rs＋menuflow/tests.rs）。
- 零新 REA job 零新 raw 零新 E-ID（破编译修复窗＝纯消费既有证据承载，不取证）。

## 未决项（沿留移交·轮 89 起）

- R87 沿留①–⑤原样（menuflow.rs:50 划线已闭合标注形态／读方两体体级 UI 域按需／产品忙位
  缺席面不造／bit3 清掐样本·bit9 置重播既有未决／E-0151 只登记不领）。
- 新登记：lib test 零星 warnings 四笔（render/drawpass.rs duplicate-attribute、
  glue/evtrt/opttabs.rs unused len、menuflow/mouse/focus4_tests.rs unused push×2）＝非错误、
  归属域窗按需、本窗零触碰不硬清。
- R87 登记 tests 落点四件（menu_confirm_dialog_text_e0315 等）＝集成测试目标·本窗面外
  （--lib 盘点不含）·未盘点沿守。

## 实现范围（红绿实录与修法依据）

### 盘点（先查库后动手）

`cargo test -p war3 --lib --no-run` 首盘：**错误恰 24 错全落 cmdbar_emit_core.rs**（R87 登记的
零星破面 render/drawpass、tick_exec/journal、glue/evtrt/opttabs、focus4_tests 已被他窗清为
warnings 非错误；R82 登记 jass_stream_e0211/menu_e0325/battle_boolexpr E 族已不在 --lib
错误集）＝lib test 目标是本窗唯一破面，无需他窗脚手架配方即可整编：

- E0596×11＝`env(&rec,..)` 闭包共享 `&Rec` 直 `push`（不可变借用下可变操作）；
- E0515×10＝`env()` 返回 `(EmitVt,EmitCallees)`，其字段 `&dyn Fn` 引用函数内闭包临时；
- E0373×1＝slot_dc 闭包借 `dc_ret`（env 局部）；
- E0502×2＝flag_matrix `rec.dc_calls.clear()` 撞 env 返回结构持有的借用。

menuflow 两 lib 测试定位＝R82 修齐件 `menuflow/assemble.rs`（master_flags: WordView 形）＋
`menuflow/tests.rs`（AUDIO_WORD_LOCK 串行闸＋WordView 改形；`#[cfg(test)] mod tests` 由
menuflow.rs:497 挂载）。

### 修法（触及件 1＝crates/war3/src/game_hud/cmdbar_emit_core.rs·仅 cfg(test) 区）

判读＝**测试承载不可编译**（原向量从未运行过），非钉值过时亦非实现回归（生产转录码零触碰）：
①`Rec` 录音通道十字段 `Vec`→`RefCell<Vec>`（内录承载，共享 `&Rec` 下 push 可编译）；
②`env()` 返回形退役→调用侧语句宏 `make_env!(vt, callees, &rec, dc_ret)`（闭包局部驻留
测试函数帧＝E0515/E0373 消除；绑名经宏参传入过 hygiene）；③读数借纪律＝
`.borrow()/.borrow_mut()`（E0502 消除）；④九测调用点同参展开。

**钉值/断言零改动机械自证**：字符串字面量多重集 HEAD↔工作树恒等（62↔62，脚本
`.local/cmdbar-testfix-w/lit_check.py`）＋assert 消息集恒等＋`git diff` hunk 全部落
≥L429（`#[cfg(test)] mod tests` 区）＝生产码与全部钉值字节级未动。

### 红绿实录

- 修复前：`cargo test -p war3 --lib --no-run` EXIT=101，24 错（清单见盘点节）。
- 修复后：`cargo test -p war3 --lib --no-run` **EXIT=0**（24 错清零＝lib test 目标自 R82
  起受阻面解除；余 warnings 4 笔＝他窗既存零星·非错误）。
- `cargo test -p war3 --lib game_hud::cmdbar_emit_core`：**9/9 绿**（信封钉值/站序/读法
  精化断言全过＝原向量正确，仅承载不可编译）；rustfmt 定形后复跑 **9/9 绿**（双跑）。
- `cargo test -p war3 --lib menuflow::tests`：**43/43 绿**（37.91s·真档语料；R82 同款改形
  运行补验兑现·本窗对 menuflow 面零改动纯验证）。
- `rustfmt --edition 2021 --check` 触及件：定形 5 行超长 assert 后 **CLEAN**（LF 形守恒
  794LF/0CRLF）。
- `cargo check -p war3 --lib --bins`：**EXIT=0**。
- **全量未跑〔多窗口令〕**——只跑本刀触及目标（--lib 具体过滤）＋触及 crate check。

## 账目

- crates 触及件 1：`crates/war3/src/game_hud/cmdbar_emit_core.rs`（+124/−70·全落 tests 区）。
- `docs/tracks/tr-audio.md`：前沿行轮 88 1:1 锚替换（LF blob·行数守恒 12 行）。
- audio 台账轮 88 节（blob 纯 LF 尾追加·BLOBFILE·显式 --base）。
- 本任务记录新件。
- 他窗在途件（?? probe_battle_carry9_ev.py／probe_render_sdbhost5_ev.py／
  battle-carry9-ev.txt＝battle/render 窗在飞）零触碰零卷入。
- 工作件留 `.local/cmdbar-testfix-w/` 不入仓（编译/运行日志＋字面量对拍脚本＋tmp）。
