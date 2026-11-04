# 预研备档（分析窗·ZCode，2026-11-04）

只读预研产物，**不占任何代码面**：w3render / w3jass 两把 §4.1 体量拆分刀的
实施方案 + 泄漏测试面巡检。认领拆分刀的窗口直接取用，取用后本文件对应小节
可删（全部落地后整文件删除）。

占用表背景（写备档时）：3.5 窗（w3objdata/w3sim/w3bridge/jassvm-interp）、
六号（w3objdata/units.rs ④）、本窗口⑥（file_size_limit.rs 审计）在途；
**任何拆分刀的豁免删行都要动 `w3cli/tests/file_size_limit.rs`，与其错峰**。

拆分纪律（ARCHITECTURE §4.1）：按职责拆、测试随模块走（`foo.rs + foo/tests.rs`，
w3jassvm `events.rs + events/tests.rs` 是现成先例——文件 + 同名目录）；后代模块
能访问父模块私有项，跨兄弟模块用 `pub(super)`；crate 根 re-export 路径保持不动。

---

## 一、w3render 拆分刀——✅ 已由第三十九刀消费（2026-11-04，分析窗）

方案照原样落地（app→组装+{sync,input,tex}、scene→模型+renderer、terrain→
烘焙+sampler），实际行数与预算一致；本节原文随刀删除。

## 二、w3jass 拆分刀（豁免表 -2：tycheck/parser）

tycheck.rs 1061、parser.rs 837。w3jass 是稳定核心（词法/语法/检查三件套已收官，
后续改动少），拆分纯为豁免表还债。多 `impl` 块跨文件合法（Checker/Parser 各自
的主 impl 留壳，子模块补第二个 impl 块）。

### tycheck.rs（1061）→ tycheck.rs + tycheck/{types.rs, expr.rs, tests.rs}

| 文件 | 预算 | 内容 |
|---|---|---|
| tycheck.rs | ~360 | `check()` 入口；`Checker` 结构 + 声明/语句遍历层（decl/signature/ret_type/global_decl/local_decl/array_checks/block/stmt/cur_ret/err/name_taken） |
| tycheck/types.rs | ~140 | `Ty` 表示 + 原始类型常量族 + `TypeTable`（declare/get/name/primitive/derived_from）+ `VarInfo`/`FuncSig` |
| tycheck/expr.rs | ~260 | 表达式与调用推断：can_convert/resolve_type/lookup_var/check_call/expr/binop/check_comparison/check_eq |
| tycheck/tests.rs | ~400 | 现 inline tests 迁出（pjass parity/recursion/missing-return/statement rules 等九件） |

### parser.rs（837）→ parser.rs + parser/{decl.rs, expr.rs, tests.rs}

| 文件 | 预算 | 内容 |
|---|---|---|
| parser.rs | ~230 | `parse()`、`Parser` 结构、词法消费助手（peek/at_end/line/bump/eat_kw/expect/expect_ident/describe/resync/starts_expr） |
| parser/decl.rs | ~320 | 声明与语句：decl/function_body/signature/local_decl/global_decl/stmt/if_stmt/stmts_until/paren_args |
| parser/expr.rs | ~220 | 优先级爬升链：expr→or→and→cmp→add→mul→unary→primary（含括号分组与 fourcc/hex 字面量） |
| parser/tests.rs | ~170 | 现 inline tests 迁出（pjass 优先级对拍等六件） |

验证口径：`cargo test -p w3jass` + 消费链 `cargo test -p w3jassvm`（语料测试吃
parser/check 输出，回归敏感）；fuzz 的 jass 靶（`cargo test -p w3fuzz`）非必跑
但建议（真图 war3map.j 整本种子在册）。

---

## 三、豁免表终态与顺序建议

GRANDFATHERED 现 7 条；两把拆分刀落地后 **7→2**，剩：

- `crates/w3proto/src/lib.rs`（1040）——空闲面，可作第三把拆分刀候选
- `crates/w3replay/src/lib.rs`（929）——曾属六号旧行（4.3 前置）面；该刀因
  **语料在他机**（见 PARALLEL ⚠ 2026-11-04：`D:/Game/Warcraft III-1.26` 属
  另一台电脑、/testdata gitignore 未同步）已让位，认领前与六号对齐

顺序建议：先 w3render 后 w3jass（前者同时为 M1 viewer 余量铺路——app/scene/
terrain 拆出干净边界后，viewer 扩展才不会顶在 900 行文件上加）；两刀都要等
`file_size_limit.rs` 离开 ⑥审计窗占用面（豁免删行是拆分的完成动作，gate 测试
对失效条目会报错——拆分与删行必须同一提交）。

---

## 四、泄漏测试面巡检（只读盘点，2026-11-04）

**未跑任何 workspace 测试**——3.5 窗在途改动会污染运行结果（铁律 5）；
运行验证留待占用表清空。清单与接线现状：

| 件 | 位置 | 覆盖 |
|---|---|---|
| 泄漏测试主面 | `w3server/tests/leak.rs`（7 测） | 全量下行几何 oracle 复核 / 增量显著小于全量 / 丢帧关键帧自愈 / **隐藏实体字节金丝雀**（防子串误报）/ **隐身英雄光天化日金丝雀**（v1.3）/ 残影不带最后所见之外字节 / 录像逐 tick 重放对拍 / 增量线上往返一致 |
| 可复用校验器 | `w3server/src/audit.rs` | 三断言（可见集合=实见下发 / 残影不刷新 / 无实见来源残影=凭空透露）+ `LeakKind`/`Leak` 定位信息 + 客户端视角回放器；测试、CI、`w3cli sim` 三方共用 |
| 运行时自检 | `w3cli/src/sim.rs` | 无头对局每 tick 几何 oracle 复核全部玩家下行——`w3cli sim` 跑即验 |
| 协议契约 | `w3proto/src/lib.rs`（ClientView.ghost） | 残影期间服务器不得刷新任何字段（刷新即泄漏）——注释层契约，leak.rs 金丝雀执法 |
| 拒绝码情报面 | `w3server/src/wire.rs` | 拒因文案过窄（不透露对方状态）——面窄属设计 |

现状：刀 35/36 提交口径全绿（ROADMAP 各刀验证记录）；3.5（英雄循环）落地后
**必须复跑** `cargo test -p w3server`——XP/击杀管线若触碰视图/事件面，
金丝雀是第一道闸。M5 DoD 的「泄漏测试绿」以此清单为准。
