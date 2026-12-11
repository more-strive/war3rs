# SPLAT-STRIP-W4 世界渲染线纯消费写码窗任务记录（2026-12-11，台账 w44 第 64 轮）

## 目标

消费 E-0313 增补（SPLAT-STRIP-EV4，第 63 轮 `2133378f`）契约增量 E13m–E13q 五行（EV4 消费移交明示「下一写码窗按 e0313.md 增补 §G 契约表 E13m–E13q 接线」），按证据充分度取舍落码；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 开工对账结论

- 基准身份：certutil 实跑一致 War3.exe `487622df…`／Game.dll `e04d1716…`。
- 台账占号：开工实读 worldrender-parity-ledger.md 末节＝w44 第 63 轮（SPLAT-STRIP-EV4 已落库 2133378f），本窗顺延认领第 64 轮。
- 消费前置：读 docs/evidence/e0313.md 增补（SPLAT-STRIP-EV4）§A–§G＋evidence/summaries/e0313q-splatstrip-ev4-static.txt（108/108，sha256 `f2927562…b279`，纯 LF 1331 行）＋消费注记十九——核 E13m–E13q 未被消费（注记十九只覆盖 E13h–E13l）。
- 查库命中即引（零重复取证）：EV2/EV3/EV4 全节＋e0313n §1/§2＋e0313m §2.4/§2.5/§2.6＋e0313 行 25（Q2 native 零 Width 入口）/69（记录布局 +0x1c=Width）/72（LightningData.slk 13 列 Width／CLightningInfo+0x24）/286（置脏站谱）＋E-0295＋E-0254 事实A/B＋E-0328 族＋FONT-W2（FUN_6f7712e0 截断在档）＋FHRES-EV §A/§C。
- 产品现状＝lightning_strip.rs 第 62 轮面（StripSlotRole/SLOT_ROLES/GATE_FILL_BLOCKS/strip_quad_half_width 等）之上补差；EV3 §G 余项 1/2/7（回调 esi 实现体/resolver 16 宿主域/叶体数值向量面）＋驱动宿主运行期接线缺席登记沿留。
- 工作树在途件归属：menuflow cornerseq.rs/maplist.rs＋render/frameui/editbox.rs（M）＝menu-lobby-textx 外部窗在途；三份外部任务记录（loadchain-accept×2/menu-lobby-textx）＝未跟踪他窗件——零触碰零卷入。调度令重启后重核 HEAD＝`08c8eeeb`（MENU-TABNAV-W R179）。

## 证据契约（EV4 §G 表五行 → 落码映射）

| 契约 | 落码面 | 摘要验收节 |
|---|---|---|
| E13m | lightning.rs width 字段注记升级（SLK 域链＋创建期定死三通道）＋八锚常量块（写站/装载站/层/压栈站/行注册表/壳/壳读站/死站 setter） | static §1 |
| E13n | lightning_strip.rs `tex_divisor`（lahf/test ah,0x44/jp 四 outcome 真值表）＋`slot5_texture_phase_matrix`（恒等三行＋相位÷除数＋v 就地改写＋translate_column_accum）＋SLOT5_IDENT_COPY_ROWS＋三站锚 | static §2 |
| E13o | lightning_strip.rs `DEVICE_VT_SLOT_BODIES` 五行（apply 0x04＋四槽三表目标体＋八件摘要句）＋类层级三 vtable＋池名标签＋安装体三站＋PURECALL_SLOTS＋派发站四钉＋UV 区三偏移＋0x228 域 | static §3 |
| E13p | lightning_strip.rs `FN_PENDING_FLUSH_BODY` 冲刷链登记面＋四站＋入队侧六站 re-pin＋设备域字段偏移表＋`FLUSH_TRIGGER_STATIONS` 四站＋`APPLY_CHANNEL_SEMANTICS` 五行＋GL 域头四 pin＋D3d 助手两锚（设备带不建模＝登记面） | static §4 |
| E13q | lightning.rs 六锚（RNG 实例 0x6fbf16a0/步进体/修正表 {0.0,2^32}/2.0f/resize/trunc）＋blend_buffer/geometry_core 注记升级（行为零改动） | static §5 |

## 机械对拍（期望值不取自实现输出；python f32 独立预推）

- 除数门五 outcome 位型：1.0→3F800000 保／−1.0→BF800000 保／±0.0→3F800000 替换／NaN 7FC00000 透传；另 0.5/−2.0 非平凡透传。
- slot5 三向量：A1 恒等基＋v=(7.0,−0.25,0)→平移列 {40E00000,BE800000,0}／A0 零基全零／A2 [1..12]→{41800000,41BE0000,41FC0000}（j1 先序）。
- NaN 传导：恒等阵下 0×NaN=NaN＝平移列三轴全 NaN（引擎 mulss 同域真实形；首版断言「x 不受扰」错已改）。
- 抖动两支：合成 u32 0x81234567→2.0−f＝0x3F397532／0x01234567→f−2.0＝0xBF397532（Sterbenz 精确）。
- 端点装填行为对拍：A=(10,20,30)/B=(110,120,30)/ASL=20→点数 10、点0←A/点n←B。

## 实现范围

- `crates/war3/src/render/lightning_strip.rs`：头契约③ EV4 段＋④沿留余额改写；E13n 函数两件＋SLOT5_IDENT_COPY_ROWS＋三站锚；E13o/E13p 常量区（三 vtable/池名标签/安装体三站/PURECALL_THUNK+SLOTS/派发站四钉/DeviceVtSlotBody 表五行/FN_PENDING_FLUSH_BODY＋四站/入队侧六站/设备域字段表/FlushTriggerStation 表四站/FN_PERFRAME_ASSEMBLY_TAIL/ApplyChannelSemantics 表五行/GL 域头四 pin/D3d 助手两锚/UV 区三偏移/0x228 域）；ABSENT_FACES 8→7 按 EV4 §F 余额改写；REC_WIDTH_OFF/FN_DIRTY_PENDING_ENQUEUE/slot5 装配链锚三处注记时效升级。
- `crates/war3/src/world_runtime/fx_env/lightning.rs`：头注释 E13m/E13q 行；E13m 常量块八件；E13q 常量块六件；width 字段注记升级（SLK 域定谳＋创建期定死）；blend_buffer 注记升级（EV4 §E 折线点列重填全式）；geometry_core 注记 EV4 §E 逐指令对合段。行为零改动。
- `crates/war3/tests/render_splat_strip_e0313.rs`：头契约 EV4 权威面；SUM_Q＋summary_identity_and_pass_counts 增钉（108/108＋sha256＋探针 b004516a…3c01＋raw bc5c050d…/ev_33e41603）；五个新测试（width_domain_slk_chain_e13m/slot5_divisor_gate_truth_table_e13n/device_vt_slot_bodies_e13o/pending_flush_chain_e13p/noise_fill_body_e13q）；absent_faces_declared 按 EV4 §F 余额改写（销案四 token 移入 resolved、新增四 key）。

## 未决项（缺席登记面，EV4 §F 原样沿留）

回调 esi 目标实现体＋resolver 16 宿主业务域／设备带 vt 其余槽（0x50/0x54/0x5c/0x60/0x6c/0x70/0x74）目标体内部＋基类纯虚槽族外基类槽业务命名／slot 0x68 wrapper 35b0(ret 0x2c)→5bc0(ret 0x34) 栈参通路逐字节／slot5 顶点装配 0x6f87ada8 以远＋叶体 4+1 调用点数值向量面／FUN_6f87b390 Width setter 死站成因／dev+0x18 代际戳递增方与值队列 [dev+0x04] 消费方／驱动宿主运行期接线（wf 走查体 vt 槽 12 op0x14 面归驱动窗）＋GL 提交面汇合点。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 套件 `render_splat_strip_e0313`：21→**26/26**（`.local/run_test_temp.sh` 隔离通道实际输出 `test result: ok. 26 passed; 0 failed`，exit 0）。
- 同域回归：battle_fx_env_e0313 8/8＋e0313b 8/8＋e0313c 6/8→6/6＋e0313d 12/12＋e0313e 7/7＝**41/41**＋render_splat_e0300 **16/16**（同通道 exit 0；与 W3 基线持平零回归）。
- `cargo check -p war3 --features render --lib`：**EXIT=0**（1 告警＝erefs∈world_sim_sub/prmaps_patrol.rs＝GAME-TICK-W 在库件，非本窗触及面）。
- evidence_index_format：**6/6**（EVIDENCE.md 改动后守门，同通道 exit 0）。
- rustfmt：触及三件（lightning_strip.rs/套件/lightning.rs）幂等（--check 过；lightning.rs 按 CRLF 件配方 rustfmt 后 LF→CRLF 复原再核）。
- 行尾守恒：lightning_strip.rs 纯 LF 1628 行／套件纯 LF 2756 行／lightning.rs 纯 CRLF 870 行（改前 787）／e0313.md 纯 LF 1593 行（改前 1584）／台账纯 CRLF 1554 行（改前 1545）／EVIDENCE.md 纯 CRLF 395／TRACKS.md 纯 CRLF 78／tr-render.md 纯 LF 13。

## 班中修正实录（首跑四红＋编译两错，均机械修正后绿）

1. E13m 压栈序句 needle 在详情档不在摘要（e0313.md §A）→补摘要 §1.5 四压栈 pin（465f/4676/4681/469e）＋改读档面。
2. E13n NaN 断言初版「x 不受扰」错——恒等阵下 0×(−NaN)=NaN 是引擎 mulss 同域真实形→改三轴 is_nan。
3. E13p E-0254 勘正候选句被加粗标记 `**` 切断→摘要取「组合末站精化」句＋档面句改读档。
4. E13q 混合环·病态两句摘要换行断开（在 §5.2 与档面 §E）→改读档面。
5. 编译：字面 `0x6f0e_eeea0` 笔误两处（产品 slot 0x78 D3d 体／测试表行）→`0x6f0e_eeea` 当场修。
6. 测试签名误用：add_lightning（无 z 参）误传 z 值→改 add_lightning_ex。
7. 台账追加首跑混入 9 个 lone LF→按行尾守卫配方归一纯 CRLF。

## 共享索引跨界修正（归属另窗，如实记录）

evidence_index_format 守门首跑 5/6 一红＝E-0334 增补列单段 55＞50，系 `7bba5335`（E0334-CORR-W）落库件——该窗提交信息只报了整格预算（136/160）漏了单段 ≤50。本窗为 EVIDENCE.md 当前唯一触及者，按索引纪律做最小机械修正：token 收缩「+0x34＝advance/1b8 bit0（详见档）」→「advance/1b8 bit0（详见档）」（49≤50），全形事实在 e0334.md「E0334-CORR-W」登记节不丢；本窗提交信息留归属存证。

## 账目

- e0313.md 消费注记二十（LF 追加 1584→1593，含索引行迁移照录）。
- 台账 w44 第 64 轮节（纯 CRLF append 1545→1554）。
- tr-render.md 前沿行两处锚定替换（第 64 轮转前沿、第 63 轮转前序＋尾句消费；纯 LF 守恒）。
- EVIDENCE.md E-0313 开发列单行手术（迁「注记十八」段照录腾预算）＋E-0334 增补列跨界修正（另窗归属如上）。
- TRACKS.md 台账渲染行 62→64。
- 本任务记录。

## 文件域（九件）

crates/war3/src/render/lightning_strip.rs＋crates/war3/src/world_runtime/fx_env/lightning.rs＋crates/war3/tests/render_splat_strip_e0313.rs＋docs/evidence/e0313.md＋docs/EVIDENCE.md＋docs/TRACKS.md＋docs/tracks/tr-render.md＋.zcode/plans/worldrender-parity-ledger.md＋本记录。零 evidence/（raw/summaries/jobs/parsers）触碰、零 dist/.local 入仓、零 menu_resolution_*、零两份 loadchain-accept 任务记录、零 menu-lobby-textx 任务记录、零 world_runtime/tick/ai 系、零 menuflow、零 camstate/font、零 glue。

全量未跑（多窗口令 2026-12-05）。
