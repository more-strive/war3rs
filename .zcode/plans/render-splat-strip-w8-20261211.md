# SPLAT-STRIP-W8 世界渲染线纯消费写码窗（2026-12-11，w44 第 71 轮）·R218 先例降级＝对账核转零落码窗

## 目标

任务书清单＝消费 SPLAT-STRIP-EV7（世界渲染台账第 69 轮，`0b40b0d5` 落库）沿留可落码面，范围按证据充分度取舍（先查库对账）。本窗开工对账定谳＝**EV7 可落码面已被第 70 轮 SPLAT-STRIP-W7（`e60efc39`）全量消费，EV7 §H 沿留七项逐项裁决后全为取证窗/归属窗/驱动窗面 ⇒ 零可落码面**。按任务书预置降级先例（R218，battle 台账 2026-12-10 BATTLE-CONTRACT-W：候选面经对账全部已被消费时降级「对账定谳＋审计复核＋注释时效回写」零行为改动窗）交付；零 REA job、零新 E-ID、零 crates 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 worktree。

## 对账结论（查库先于落码）

- 开工核哈希：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`（sha256sum 实跑一致，`testdata/WarcraftIIIFrozenThrone` 基准语料）。
- 台账末节实读＝**第 70 轮**（SPLAT-STRIP-W7 `e60efc39` 已落库；任务书写于第 69 轮 EV7 时点＝班中多窗落号密集错开，按任务书自身规则顺延），认领**第 71 轮**；开工 HEAD=`e60efc39`；哨兵 `--fix`＝clean；工作树他窗在途（game_client dota entry 系＋e0212 script compiler 系 M＋evidence/ e0212 探针/摘要未跟踪件）零触碰零卷入。
- 消费对账：EV7 §I 契约增量 E13ad–E13aj 七行＝消费注记廿三记录 W7 全量消费；grep 复核 W7 落码 **44 符号**（SHARED_PRED_STATIONS/FAMILY_VT_TABLE_ROWS/TAG_UNIT_TYPE_SIGNATURE_BYTES/STRIP_TAIL_LEN_BYTES/GL_VT_SLOT3_TARGET/FN_CA_SLOT8_FORWARDER/CB_FASTPATH_STATIONS/FN_SHARED_PRED_SETTLE 等）于 `render/lightning_strip.rs`＋`world_runtime/fx_env/lightning.rs` 计数全非零（audited=44 missing=0）＝消费落位实态成立。
- EV7 §H 沿留七项逐项裁决（零写码窗入口）：
  1. §H1 八族 18 差异槽槽体内部逐体转录＝**对象域取证窗**（EV7 §D「只登记地址，不按类名推断业务名」口径的兑现面）；
  2. §H2 CAgentBaseAbs+0x54 槽6 接收方类名＝**E-0267 归属窗**（跨档裁决，EV7 §B「只登记不定谳跨档归属」）；
  3. §H3 `[0x6fbb81d4]`/`[0x6fbb81d8]` 运行期初值与写方＝**运行期面**（EV7 §C 静态零直接写指令已证＝落未初始化尾部；运行期取证归他机/用户配合）；
  4. §H4 `FUN_6f61be20`/`FUN_6f46f440` 朝向语义＋+0x230..0x23c 四域业务名＝**取证窗**；
  5. §H5 八族表尾异质数据完整解读＝**对象域取证窗**；
  6. §H6 驱动宿主运行期接线（wf vt 槽 12 op0x14）＝**驱动窗**（EV5 §F 原样续载）；
  7. §H7 设备带登记面＝**产品不建模口径维持**（EV6 §A 口径）。
- 前代沿留链核销：EV5 §G 六项→EV6 清账、EV6 §G 九项→EV7 清账（EV7 增补头「§G 沿留七项清账」＋§A–§G 逐节引证）＝无跨代遗漏；EV7 §I §I 表恰七行＝无未消费契约行残留。

## 审计复核（消费落位实态；期望值取自注记廿三/档面，非实现输出）

- W7 落码符号审计 44 枚全非零：SHARED_PRED_STATIONS／SHARED_PRED_DWORD_REFS／VT_CROPE_BASE／FN_SHARED_PRED_SETTLE／FN_INSTALL_SLOT_BODY／ST_INSTALL_BODY_*（7 站钉）／FN_TLS_SINGLETON_CONST／ADDR_TLS_MANAGER_SINGLETON／FN_MANAGER_LAZY_CTOR／SISTER_SHELL_E8_CALLERS／FN_CA_UNIT_PTR_SETTER／ST_CA_UNIT_PTR_*／CA_UNIT_PTR_E8_WRITERS／FN_CA_SLOT12_THUNK_BODY／FN_CA_SLOT8_FORWARDER／CB_FASTPATH_STATIONS／FN_CB_TIMEBASE_BODY／ADDR_CB_FASTPATH_G1/G2／FN_CB_XFORM1_BODY／FN_CB_XFORM2_BODY／FN_CB_ATTACH_BODY／FN_CB_ATTACH_DEFAULT_BODY／CB_FASTPATH_UNPROVEN_NOTES／FAMILY_VT_TABLE_ROWS／FAMILY_VT_SHARED_SLOTS／FAMILY_VT_VARYING_SLOT_OFFSETS／FAMILY_VT_TAIL_FIRST_DWORD／CM_DRAIN_EXTRA_SLOT_TARGET／GL_VT_SLOT3_TARGET／ADDR_GL_VT_SLOT3_ENTRY／ADDR_GL_SLOT13_ENTRY／GL_SLOT3_BODY_BEGIN／FN_BASE_VT_SLOT3_BODY／FN_D3D_VT_SLOT3_BODY／ST_D3D_SLOT3_HWND_WRITE／STRIP_TAIL_LEN_BYTES／STRIP_TAIL_INSN_COUNT／ST_TAIL_HALF_CONST_LOAD／ST_TAIL_LOOP_GATE／ST_TAIL_EXIT_LOAD_60／TAG_UNIT_TYPE_SIGNATURE／TAG_UNIT_TYPE_SIGNATURE_BYTES／U3W4_IMM_STATIONS。
- `ABSENT_FACES`（lightning_strip.rs:2656）恰 7 条与 EV7 §H 对合（§H1/H5→条6、§H2→条4、§H3/H4→条5、§H6/§H7→条7＋前代沿留三条：设备带 vt 其余槽体/帧统计面/尾段站面）。
- 套件身份锚在档：`SUM_T=evidence/summaries/e0313t-splatstrip-ev7-static.txt`＋sha256 `14e13b11…0a55bb`＋`PASS 211/211`＋`absent_faces_declared` 测试（render_splat_strip_e0313.rs:1305）。
- 勘正候选一件维持登记开放：GL vt slot3 体长记法——摘要 §5.3 标题「377B」与端点差 0x75f0−0x74e0=0x110（272B）不符（W7 注记廿三登记，归 EV7 归属窗）；改 `evidence/summaries` 属证据档字节面＝本窗禁触，产品侧已按端点落码（`GL_SLOT3_BODY_BEGIN/END`＋测试断言端点差）＝候选维持原状。

## 实现范围（零行为改动；零 crates 触碰）

- `docs/evidence/e0313.md`：消费注记廿四纯追加（对账核转节；纯 LF 追加守恒 1876→1882）。
- `.zcode/plans/worldrender-parity-ledger.md`：第 71 轮节纯追加（纯 CRLF 守恒 1613→1620）。
- `docs/TRACKS.md`：「台账末节索引」表世界渲染行 68→71 同步（收刀窗顺手回填维护纪律；W6 66135ded 落的第 68 轮行在 W7 后已陈旧；纯 CRLF 单行替换）。
- 本任务记录。
- 零触碰：EVIDENCE.md（他窗 M＋零开发列变化＝零落码，索引 token 归收班窗）、docs/tracks/tr-render.md（前沿行「下一刀＝EV7 §H 沿留」表述经本窗对账维持有效）、evidence/（raw/summaries/parsers）、world_events/tick/world_sim_sub 系、menuflow、camstate/glue campaign、font/fdf/atlas 系、dist/.local、menu_resolution_*、两份 loadchain-accept 任务记录、menu-lobby-textx 任务记录。

## 验证结果（定向套件实际输出；全量未跑〔多窗口令 2026-12-05〕）

- `render_splat_strip_e0313`：**45/45**（`test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`，`.local/run_test_temp.sh` 隔离通道实际输出，EXIT=0）。
- 同域 battle_fx_env 系 5 套件：**41/41**（8/8/6/12/7，`test result: ok` ×5，EXIT=0×5）。
- `render_splat_e0300`：**16/16**（`test result: ok. 16 passed; 0 failed`，EXIT=0）。
- `cargo check -p war3 --features render --lib`：**EXIT=0**（1 告警＝`erefs`∈prmaps_patrol.rs，非本窗面）。
- 四组读数与 W7 注记廿三记录逐字对合＝消费后状态未被扰动；零 .rs 触碰 ⇒ rustfmt/行尾守恒面零工作（两载体与套件保持 W7 收刀形态：lightning_strip.rs 纯 LF／lightning.rs 纯 CRLF／套件纯 LF）。
- 文档追加行尾守恒：e0313.md 纯 LF（追加段 LF）／台账纯 CRLF（追加段 CRLF，盘面 autocrlf 检出口径）／TRACKS.md 纯 CRLF（单行替换守恒）。

## 未决项（沿留移交）

EV7 §H 七项原样续载（逐项裁决见对账结论；登记载体＝ABSENT_FACES 7 条＋注记廿三缺席登记面）＋勘正候选一件（GL slot3 体长「377B」记法疑点，归证据档归属窗）。下一刀＝**EV7 §H 沿留兑现（取证窗）**：对象域取证班（八族 18 差异槽槽体逐体＋表尾异质数据完整解读）＋运行期面（两全局初值与写方＋朝向语义/四域业务名＋三体数值对拍，他机/用户配合）＋槽6 接收方类名跨档裁决（归 E-0267）＋驱动宿主运行期接线（归驱动窗）。

## 账目

e0313.md 消费注记廿四（纯追加）＋台账第 71 轮节（纯追加）＋TRACKS.md 台账末节索引行 68→71＋本任务记录；零 EVIDENCE.md/tr-render.md 触碰（零落码窗先例 R218）；evidence_index_format 未触发（共享索引零触碰）。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 worktree。
