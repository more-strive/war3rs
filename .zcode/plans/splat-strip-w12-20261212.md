# SPLAT-STRIP-W12 任务记录（2026-12-12，世界渲染线纯消费写码窗，台账＝世界渲染 w44 第 75 轮）

## 目标

消费 470e9169（E-0313 增补（SPLAT-STRIP-EV9），世界渲染台账第 74 轮）三业务名定谳面：①s35 定名消费（「关联对象型签校验谓词」正名对齐，W9 落注 s37 机械形句并入语义句）②s36 定名消费（「0xd01a3 周期事件间隔供给体」）③s10 负结论消费（不落猜测名沿留运行期＋值域谱）④E-0340EV3 SLK join 借注对齐（仅指认零落码）⑤契约增量 E13as–E13av 四行对齐。任务书⑥降级条款未触发（开工对账＝EV9 未被消费，e0313.md 末节后无消费注记廿六）。

## 开工对账与基线

- 哨兵 clean（`python -I scripts/window_stage.py sentinel --fix`＝index==HEAD tree）；开工 HEAD `54b4ca05`。
- 基线哈希动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- tr-render 前沿实读＝第 74 轮 EV9（`470e9169`）＋「下一刀＝消费窗接 E13as–E13av」＝未被消费非核转窗，顺延认领第 75 轮。
- 避雷清单核＝WSIM-EV14 域（menuflow/glue M 件＋bsev13/wsimev14 evidence 新件）＋MENU-W13 域＋game_hud/** M 件＋render walk·mod/tick_exec state M 件零触碰零卷入。

## 证据 ID 与依赖（零新 REA job、零新 E-ID；查库先行零重复取证）

- E-0313 增补（SPLAT-STRIP-EV9）§A/§B/§C/§D/§E/§F（e0313.md 行 1972–2030）＝唯一权威面；摘要 `evidence/summaries/e0313v-splatstrip-ev9-static.txt`（LF 归一 sha256 `60c8c09a1ce5fb2901a2ed83cfe6a18261f4aafcc1e09a0a6d7a4f3edc6dd00b`，37 条 [PASS]）。
- 查库复用：E-0213（FUN_6f043700 注册首参＝数据地址先例，EV9 §C 同形句内引）；E-0178（CAgent 槽10 空体对合）；E-0340EV3（e0340.md 增补三：UnitBalance 'type' 列 18 相异值普查×12 词位表 10-11/12 命中＝五槽承载自定义 type 词 fourCC 匹配面＝E13av 借注源，仅指认零落码）。
- 落点勘正：契约表落点写 `lightning.rs`，grep 实测 `world_runtime/fx_env/lightning.rs` 零既有 s35/s10/s36 句（EV8 E13ak–E13ar 登记句实际落 lightning_strip 模块）→实落点＝`crates/war3/src/render/lightning_strip.rs`＋`crates/war3/src/render/lightning_strip/family_vt.rs`。

## 实现范围（注记级对齐，零行为改动）

1. `family_vt.rs` E13am 块注记升级：s36 形状句（EV8 §5.4 原样保留）后并 E13au 定谳句（0.1f 写形六类 0 站编译期常量＋s30 尾段注册闭环 `call [vt+0x90]`→comiss 0.0f 门→this＝[+0x64] CAgentTimer 子对象＋0xd01a3 恰 2 站闭环＋Drain 0.0f 不注册走 s42＋CRopeBase bit1 启用旗）；新增 E13as 正名句（期望值链双钉＋COL/TD＋slot7 对合＋句柄对解析；s37 语义句＝关联对象非 CAbilityChainLightning 型步长 12 否则 25）；新增 E13at 负结论句（N 谱维持＋值域谱 {0,10,11,14,15}＋读方三通道全负）；新增 E13av SLK 借注句。
2. `lightning_strip.rs`：模块头 ③ 追加 EV9 消费段（E13as/E13at/E13au/E13av 四组）；④ UNPROVEN 余额句改写（旧「八族 42 槽业务名余额」句销案＝s35/s36 已定谳、s10 负结论、余额＝s10 N 量纲运行期面＋s35 A 组 5 站 esi/edi 语义弱证沿留）；ABSENT_FACES 条 6 同步改写＋缺席登记面范围句扩 E13as–E13av。
3. `render_splat_strip_e0313.rs` 扩展（零行为断言面）：`SUM_V` 常量＋新测试 `ev9_e13as_e13av_business_names`（摘要身份全哈希钉＋逐条计数＋G0–G8 逐锚＋详情档业务名句/负结论句/契约表四行＋ABSENT_FACES 正名后余额双锚）＋`absent_faces_declared` resolved 清单增补「业务名未证＝EV8 §I.4」＋文件头权威面/验收向量/窗口链补 EV8/EV9 两行。

## 未决项（沿留移交，本窗零取证零裁决）

- s10 N 量纲＝运行期面（EV9 §I.5 对拍观察；他机/用户配合）。
- s35 A 组 5 站 esi/edi 语义弱证比较消费面＝归属窗裁（EV9 §E.2）。
- 'whOA' 0x414f6877／'msAA' 0x4141736d＝能力域窗沿留锚。
- EV8「57B」记法差（实测 54B）＝EV8 归属窗记法候选；EV8 §I 余项（§H2 E-0267／§H3／§H4／§I.5 他机对拍／§I.6 驱动窗接线）原样接转。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 套件 `render_splat_strip_e0313` **55→56/56**（`.local/run_test_temp.sh` 隔离通道实际输出 `test result: ok. 56 passed; 0 failed`）。
- `cargo check -p war3 --lib` **EXIT=0**（10.23s，零告警）。
- rustfmt --check 触及三件全 OK；行尾守恒＝lightning_strip.rs 纯 CRLF 218→233／family_vt.rs 纯 CRLF 414→439／测试件纯 LF。
- lightning_strip 模块内零单测（无可跑项）。
- 首跑 1 红全改本窗钉值＝检查计数钉「PASS 37/37」对 EV9 摘要无「PASS n/n」总行记法（37 条逐条 [PASS]）→改钉逐条计数 37＋零 [FAIL] 全绿（自检红先核自己钉值先例）。

## 账目

`crates/war3/src/render/lightning_strip.rs`＋`crates/war3/src/render/lightning_strip/family_vt.rs`（注记级）＋`crates/war3/tests/render_splat_strip_e0313.rs`（56/56）＋`docs/evidence/e0313.md`（消费注记廿六纯追加 LF 2030→2037）＋`.zcode/plans/worldrender-parity-ledger.md`（第 75 轮节纯追加 CRLF 1641→1649）＋`docs/tracks/tr-render.md`（前沿行第 75 轮置顶＋第 74 轮降前序，13 行维持）＋本记录（新件 LF）；零 EVIDENCE.md/TRACKS.md（索引 token 归收班窗）＝零 REA job 零新 E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台。
