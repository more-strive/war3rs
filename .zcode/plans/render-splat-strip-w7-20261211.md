# SPLAT-STRIP-W7 世界渲染线纯消费写码窗（2026-12-11，w44 第 70 轮）

## 目标

消费 SPLAT-STRIP-EV7（世界渲染台账第 69 轮，`0b40b0d5` 落库）§G 沿留七项清账后的契约增量 **E13ad–E13aj 七行**（`docs/evidence/e0313.md` 增补（SPLAT-STRIP-EV7）§I 表）全量落码；产品现状＝`render/lightning_strip.rs`（W4/W5/W6 已落）＋`world_runtime/fx_env/lightning.rs` 之上补差；**行为面零改动**（slot38/安装体/+0x54/快路变换链/八族表＝登记面产品不建模）。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 对账结论（查库先于落码）

- 开工核哈希：War3.exe `487622dfee2d…`／Game.dll `e04d1716603c…`（sha256sum 实跑，与 E-0313 基准身份一致）。
- 台账末节实读＝第 69 轮（SPLAT-STRIP-EV7 `0b40b0d5` 已落库），顺延认领第 70 轮；基提交 `ab91ab3f`（本窗在途期间无并行落库；开工快照 HEAD 13c3a7d5 后他窗 MENU-FOCUS7-W 落 `ab91ab3f`）。
- 消费对账：`grep E13ad|E13ae|E13af|E13ag|E13ah|E13ai|E13aj` 于 `crates/`＋`docs/tracks/` 零命中＝EV7 契约增量全零消费（W5 E13r–E13w 第 66 轮、W6 E13x–E13ac 第 68 轮已消费面不重做）。
- 查库命中即引（零重复取证）：EV6 §A–§F＋EV5 §A/§E/§F/§G＋EV4 §C/§D＋EV3 §D/§G＋E-0240（CUnit vftable）＋E-0250（行 37/45/312/469/715/840）＋E-0253＋E-0267 §4（槽6/槽8 在档面）＋E-0226（D3d 对偶域）＋E-0011（主窗创建）＋E-0106＋E-0174＋E-0018。

## 证据契约（E13ad–E13aj 逐条落点）

| 契约 | 落点文件 | 落码面 | 验收向量（摘要节） |
|---|---|---|---|
| E13ad | lightning.rs | `FN_INSTALL_SLOT_SHARED_PRED` 注记升级（slot38＝索引色衰减/夹取更新体）＋`SHARED_PRED_STATIONS` 十一站＋`FN_SHARED_PRED_SETTLE`＋`SHARED_PRED_DWORD_REFS` 九站＋`VT_CROPE_BASE`＋`FN_INSTALL_SLOT_BODY`＋`ST_INSTALL_BODY_*` 七钉＋三参协议定谳＋TLS 三锚＋`ST_ASM200_CTX_LOAD`＋`ST_COLOR_SETTER_INDEXED_WRITE`＋`SISTER_SHELL_E8_CALLERS`＋strip_callback_ctx 双域句 | static §1 |
| E13ae | lightning.rs | `FN_CA_UNIT_PTR_SETTER`＋`ST_CA_UNIT_PTR_*`＋`ST_CA_CTOR_ZERO_54`＋`FN_CA_BASE_CTOR`/`VT_CRLAGENT_BASE`＋slot12 thunk 双体＋`ST_CA_SLOT12_*`＋`FN_CA_SLOT8_FORWARDER`＋`ST_CA_F8_*`＋`CA_SLOT6_FORWARD_OFFSET`＋`CA_UNIT_PTR_E8_WRITERS`＋`FN_FLAG54_OR2_*`/`ST_FLAG54_*`＋`CA_FIELD_UNIT_PTR` 定性句（引用计数对象指针/跨类勿统一） | static §2 |
| E13af | lightning.rs | `CB_FASTPATH_STATIONS` 十站＋`FN_CB_TIMEBASE_BODY`＋`ST_CB_TQ_*`＋`ST_CB_TQ_XOR_SIGN`＋`FN_CB_TIMEBASE_CALL_A/B`＋`ADDR_CB_FASTPATH_G1/G2`＋三变换体三组＋`FN_CB_MATRIX_COL_ASSEMBLE`/`FN_CB_SOFTADD`＋`FN_CB_ATTACH_BODY`＋`ST_CB_AT_*`＋`ADDR_CB_WORLD_OFFSET_XYZ`＋`FN_CB_ATTACH_DEFAULT_BODY`＋`CB_FASTPATH_UNPROVEN_NOTES` 四点 | static §3 |
| E13ag | lightning_strip.rs | `FAMILY_VT_TABLE_ROWS` 八行＋`FAMILY_VT_SHARED_SLOTS` 24 槽＋`FAMILY_VT_VARYING_SLOT_OFFSETS` 18 槽＋`FAMILY_VT_SLOT38_SHARED_PRED`＋`CM_DRAIN_EXTRA_SLOT_TARGET`＋`FAMILY_VT_TAIL_FIRST_DWORD` 八行＋槽数勘正句（42 槽非 52）＋表尾异质句 | static §4 |
| E13ah | lightning_strip.rs | `GL_VT_SLOT3_TARGET`/`ADDR_GL_VT_SLOT3_ENTRY`/`ADDR_GL_SLOT13_ENTRY`/`GL_SLOT3_BODY_BEGIN/END`/`FN_BASE_VT_SLOT3_BODY`/`ST_GL_SLOT3_*`/`FN_D3D_VT_SLOT3_BODY`/`ST_D3D_SLOT3_HWND_WRITE`＋`FN_MAIN_WINDOW_CREATE_BODY` 注记勘正（VT_SLOT3 归属句） | static §5 |
| E13ai | lightning_strip.rs | `STRIP_TAIL_LEN_BYTES` 407＋`STRIP_TAIL_INSN_COUNT` 90＋`ST_TAIL_HALF_CONST_LOAD`＋±支四站＋`ST_TAIL_LOOP_GATE`＋`ST_TAIL_EXIT_LOAD_60`＋`STRIP_TAIL_BEGIN` 注记勘正（407B 端点定谳） | static §6 |
| E13aj | lightning.rs | `TAG_UNIT_TYPE_SIGNATURE_BYTES`＋`TAG_CLASS_AGENT_BASE*_BYTES`＋`U3W4_IMM_STATIONS`＋型签/getter/槽7 行三处注记勘正（4CC 'u3w+'） | static §7 |

## 机械对拍（期望值不取自实现输出）

- E13ad 安装协议三参栈位＝push 序 [父this]→[edx]→[ecx] 逆序推导（callee [ebp+8]=最后 push 的 ecx＝记录索引、[ebp+0xc]=edx＝回调、[ebp+0x10]=父 this＝ctx，与装配体 `mov esi,[ebp+0x10]` 转录对合）。
- rel32 解码十一条（独立预推）：settle `e868b30b00`→0x6f76dee0／sister `e8d9c90b00`→0x6f76f580／安装 getter `e8b371ffff`→0x6f766760／安装 asm `e84cbc1000`→0x6f87b200／xform→0x6f8826f0／bind→0x6f4df530／attach→0x6f669be0／软加→0x6f0529d0／slot12 E9 尾跳 `dbfaffff`→−0x525→0x6f03a390／thunk lookup→0x6f02f1e0／thunk setter→0x6f03aa50；另取负/四元数/列装配/默认体/基表 slot3/主窗创建六 callee。
- E13ae `inc [eax+4]` modrm 解码（ff 40 04＝mod01 reg=/0 rm=EAX＋disp8 0x04＝TRefCnt 域）；写站 `89 41 54` disp8=0x54＝字段偏移；构造清零 modrm 0x46(ESI)。
- E13af `xor eax,0x80000000`（imm32 LE 00 00 00 80）符号位翻转。
- E13ag 槽数推导＝(末槽偏移÷4)+1（42×7＋43×1）＋24 共享+18 差异=42 机械等式＋表尾 addr＝基址+偏移推导＋ASCII 首 dword 换字（0x69624143→"CAbi"、0x706f5243→"CRop"）。
- E13ah slot3/slot13 引用站偏移推导（0x95d96c−0x95d960=0x0c→slot3／0x95d994−…=0x34→slot13／相隔 13−3=10）＋`c7 05 6c54bc6f` 址/值双解码＋`89 87 78050000` modrm/disp32 解码（mod10/reg EAX/rm EDI/disp 0x578）。
- E13ai 端点差 0xaf3f−0xada8=0x197=407＋245 反证（两落点≠±支四站址）＋末条 3B 止于窗尾＋`×0.5f` disp32 解码 0x6f950d88。
- E13aj `to_le_bytes` 换字（0x2b773375→b"u3w+"、0x2b61676c→b"lga+"、0x2b616761→b"aga+"）。

## 勘正候选登记（一件，归 EV7 归属窗）

GL vt slot3 体长记法——摘要 §5.3 标题「377B」与端点差 0x75f0−0x74e0=0x110（272B）不符（端点两处一致 [0x6f0e74e0,0x6f0e75f0)）；产品按端点落码、测试断言端点差，不改证据档字节（同 slot13「157B→154B」先例）。

## 实现范围

- `crates/war3/src/render/lightning_strip.rs`：E13ag/E13ah/E13ai 常量与表＋头契约 EV7 消费段＋④缺席面改写＋ABSENT_FACES 7→7 余额改写。
- `crates/war3/src/world_runtime/fx_env/lightning.rs`：E13ad/E13ae/E13af/E13aj 常量与表＋头注释 EV7 消费段＋型签三处注记勘正＋strip_callback_ctx 双域句。
- `crates/war3/tests/render_splat_strip_e0313.rs`：新增 7 测试＋SUM_T＋summary_identity EV7 段＋absent_faces_declared 改写＋头注释 EV7 段。
- 零触碰：world_events/tick/world_sim_sub、menuflow、camstate/glue campaign、font/fdf/atlas、evidence/（raw/summaries/parsers）、dist/.local 入仓面、两份 loadchain-accept 任务记录、menu-lobby-textx 任务记录、他窗在途 M 件（game_client/main.rs、load.rs、script_runtime 系）。

## 缺席登记面（EV7 §H 承接；ABSENT_FACES 7 条）

1. 设备带 vt 其余槽目标体内部＝GL 面归设备带 E-0254 沿留。
2. 设备带帧统计/帧调度/索引 getter 面＝登记面产品不建模（EV6 §G7 维持）。
3. 条带体尾段站面＝E13ab 转录＋E13ai 407B 端点定谳（登记不接线）。
4. CAgentBaseAbs+0x54 槽6 接收方类名（E-0267 记 CTriggerRegion）＝跨档归属沿留＝EV7 §H2（字段定性已定谳＝引用计数对象指针，E13ae 落码；slot38/安装体/+0x54 写方族＝EV7 §A/§B 清账）。
5. FUN_6f66edb0 运行期未证四点＋FUN_6f66ed10 朝向语义/+0x230..0x23c 四域业务名＝EV7 §H3/H4 沿留（静态站序已落 E13af＝EV7 §C 清账）。
6. 八族主表 18 差异槽槽体内部＋表尾异质数据完整解读＝EV7 §H1/H5 沿留（42/43 槽实测界已落 E13ag；「52 槽域」口径销案＝52 槽属 CMissileBounce）。
7. 驱动宿主运行期接线＝EV7 §H6 原样；巡检节流器业务语义名＝登记不越证；设备带登记面＝EV7 §H7（EV6 §A 口径维持）；GL 提交面汇合点＝设备带 E-0254 不越证。

## 验证结果（定向套件实际输出；全量未跑〔多窗口令 2026-12-05〕）

- `render_splat_strip_e0313`：**38→45/45**（`test result: ok. 45 passed; 0 failed; 0 ignored`，`.local/run_test_temp.sh` 隔离通道实际输出）。新增 install_protocol_slot38_e13ad／ca_unit_ptr_refcount_setter_e13ae／callback_transform_chain_e13af／family_vt_table_bounds_e13ag／gl_slot3_body_attribution_e13ah／strip_tail_length_correction_e13ai／unit_type_signature_4cc_e13aj。
- 同域 battle_fx_env 系 5 套件：**41/41**（8/8/6/12/7，test result ok ×5）。
- `render_splat_e0300`：**16/16**（test result ok）。
- `cargo check -p war3 --features render --lib`：**EXIT=0**（1 告警＝`erefs`∈prmaps_patrol.rs，非本窗面）。
- rustfmt 幂等（三件 `--check` 通过）＋行尾守恒：lightning_strip.rs 纯 LF 2664／lightning.rs 纯 CRLF 1899（rustfmt 行尾翻转即 python 原子复原，`--check` 对 CRLF 形幂等）／套件纯 LF 5430。
- 首跑红核账（11 红，全改本窗钉值）：①rel32 hex 切片偏移（`gate_hex[2..]`→`[4..]`，opcode `0f 82` 占 4 hex）②③摘要句跨行断言（白名单句/UNPROVEN① 拆两段 token）④getter 字节形在详情档不在摘要（分源）⑤Drain 43 槽句摘要形「为真槽」≠详情档形（分源断言）⑥详情档加粗区间「**7 表恰 42 槽…43 槽**」整段（星号位置）⑦52 槽勘正句在详情档（分源）⑧记法勘正句「**笔误**（多插 s）」星号断开⑨4CC 定谳句摘要短形「（'u3w+'）」⑩unused import 14 项（补常量断言消解）⑪冗余恒真断言（机械修正）——全部改本窗钉值，未动证据档与产品常量。

## 未决项（沿留移交）

EV7 §H 七项原样承接（见缺席登记面）；新登一件勘正候选（GL slot3 体长「377B」记法疑点，归 EV7 归属窗）。下一刀＝EV7 §H 沿留对象域取证窗（八族 18 差异槽槽体逐体＋表尾异质）＋运行期面（[0x6fbb81d4]/[0x6fbb81d8] 初值写方＋朝向语义＋三体数值对拍）＋槽6 接收方类名跨档裁决（归 E-0267 归属窗）＋驱动宿主运行期接线（wf vt 槽 12 op0x14 面归驱动窗）。

## 账目

e0313.md 消费注记廿三（追加 9 行 LF 守恒 1867→1876）＋EVIDENCE.md E-0313 行手术（index-row 基提交绑定 `ab91ab3f`；开发列迁出「W5 廿一」段、增补列迁出「W 骨架消费」段腾预算；dev 82/100 sup 160/160）＋docs/tracks/tr-render.md 前沿行两处锚定替换（第 69 轮转前序、第 70 轮转前沿；13 行 LF 守恒）＋台账第 70 轮节（CRLF 1603→1613 守恒）＋本任务记录。文件域七件＝lightning_strip.rs／lightning.rs／render_splat_strip_e0313.rs／e0313.md／EVIDENCE.md／tr-render.md／台账／任务记录；零 evidence/（raw/summaries/parsers）触碰、零 dist/.local 入仓面、零 worktree；共享索引单行走 index-row 基提交绑定机制，守索引字数与行尾规则。
