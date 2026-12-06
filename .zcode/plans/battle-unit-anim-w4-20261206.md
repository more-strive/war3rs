# battle-unit-anim-w4-20261206（UANIM-W4 纯消费写码窗·对局线「单位动画接线」）

## 目标

把 UANIM-EV3（对局台账 R119）补齐的接线前置接进对局流程：K4 init_sequence 真字节修法、建单位→出生→站立主链接线、死亡转移条件树纯核与死亡站接线、复生体两路与 0xD01DA 链模型、UnitSide 初始化写入与 swim 三站、小件（'lga+' 写核登记／有序表插入条件 T8）。零 REA job、零 War3.exe 启动/attach、零新 E-ID。

## 证据 ID 与依赖

- 消费在库：E-0336「增补（UANIM-EV3）」（一）–（四）＋事实①–⑩＋消费注记（UANIM-3）；E-0247「增补四（UANIM-EV3）」（死亡转移域全树、投递原语、24 处理器映射）；E-0333「增补五」（'lga+' 写核指针）；E-0308（英雄复活面——只查证不动）。
- 验收向量＝`evidence/summaries/e0336c-unitanim-ev3-emu.txt`（9 检，LF sha256 f21ae9ee…）与 `e0336c-unitanim-ev3-static.txt`（31 检，LF sha256 cc9240f2…）；转录依据＝探针 `probe_e0336c_unitanim_ev3_{static,emu}.py`（复跑不改）。两摘要身份钉在新套件内 LF 归一断言（git archive CRLF 免疫）。

## 开工裁定（任务书点名先裁的事项）

1. **(b)「创建时的 FUN_6f66b7b0(记录,1,1)」与「挂接时的 build_sprite」＝两次独立请求**。证据：FUN_6f66b7b0 恰 4 E8 方（0x6f57f9ce/0x6f654297/0x6f66ceb9/0x6f673e22，静态摘要行 9）与建精灵体 FUN_6f6a0d80 的两站（0x6f6a0e95/0x6f6a0ea9，S8.1–S8.2）互不重叠；站形不同（(0,0x200,1)→时长选路 vs (0,0,0)/(4,0,0)）；创建路径证据只点名初始化体尾段站 0x6f66ceb9。保守形落法＝既有 `build_sprite` 保留不动、另投 `request_birth_stand(media, true)` 一次（`UnitAnimInstance.birth_stand_applied` 旗防重，每单位恰一次）。
2. **请求桥二选一＝并列生命周期请求队列**。`UnitAttrState` 新增 `birth_stand_pending: BTreeMap<i32, UnitBirthStandPending>`＋`mark_birth_stand_pending`／`take_birth_stand_pending`（句柄升序、取走即清）。理由：`AnimRequest` 是 E-0332 契约 3/⑨ 的「JASS 动画 native 交请求体的输入形」，出生→站立不是该族语义；在 `AnimRequest` 加字段会改既有契约形与全部构造点（`take_anim_requests` 既有语义不受影响）。
3. **创建站钩子＝只接 `CreateUnit` native 臂**（`tick_exec/native/units.rs`）。证据点名「CreateUnit native→FUN_6f630f20@0x6f630f36」经 FUN_6f65a140；其余（CreateUnitAtLoc／CreateBlightedGoldmine／CreateUnitByName／CreateUnitAtLocByName／RestoreUnit／PlaceRandomUnit／world_aux.rs 恢复面／units.doo 放置／训练完成／造尸）的 FUN_6f65a140 30 方逐一归属＝UANIM-EV4，不接（产品 create_unit_world 的其余调用方如实登记在消费注记）。
4. **kill_unit 与 death_process 不同径**：`unit_attrs/state.rs::kill_unit`＝KillUnit native（E-0318 U4/T15）直派 `vt+0x124(0.0)`＝SetLife 面（E-0240：HP 唯一写点、死亡处理在差报监听者域）；死亡处理七步在 `attack_chain::death_process`。死亡站接线只落 death_process 侧，kill_unit 不动。
5. **(d) 复活接线查证＝无证据**：e0336.md 增补（一）／e0247.md 增补四只记 0xD01DA 驱动链四站（分派包装／两投递方／桶注册），e0308.md 与 `revive.rs`（E-0308 H5 面）零 0xD01DA 记载 ⇒ 只落模型（`revive_message_dispatch`），`revive_hero` 不动，登记「复活 native→0xD01DA 投递未取证」。
6. **(c) 死亡站接线的落点形**：`death_process` 既有两参签名与 `execute.rs:481` 调用点零变化（`attack_chain_e0257_e0247` 47 测锚不动）；新增超集包装 `death_process_with_death_transition`（七步＋`death_transition(this,0,0)` 一次，投递序追加为 `DeathProcessOp::DeathTransitionDispatched` 尾行）。attack_chain 域无 UnitAnim 通道、execute.rs 与呈现驱动/bin 侧不在本窗文件面——对局宿主侧把死亡站切到该入口＝下一窗（消费注记如实登记）。

## 逐件落点

（新测试落点二选一＝**新套件** `tests/battle_unit_anim_e0336b.rs`：本窗验收向量来自两份新摘要（e0336c-unitanim-ev3-{emu,static}.txt），与既有套件的摘要源（e0332b）不同源，独立套件使「摘要身份钉→向量→断言」聚在一档；既有套件零改锚。）
- **(a) K4**：`unit_anim/mod.rs::init_sequence` 按真字节改写——入口清精灵旗 0x4000000、残值入第三参候选（站 0x6f183a5d/a62）；记录旗 0x800 并入第三参候选（站 0x6f183ad1/ad9）；第三参＝候选≠0?8:0（站 0x6f183b37–3f）；记录旗清掩码 `~0xac0` 不变。模头两处＋`AnimSideEvent::SpriteFlagOr` 文档同步改判（**不再发射**——0x800 是记录旗非精灵旗；枚举臂保留作审计面占位）。
- **(b) 主链接线**：`units.rs` CreateUnit 臂登记（句柄非 0 时 `mark_birth_stand_pending(h, default)`）→ `UnitAnimHost::take_requests` 取走（已挂接当场施加／未挂接 `birth_stand_deferred` 暂存至首次挂接／媒体缺席弃并计数）→ 施加＝`apply_birth_stand`（side init 写入＋`request_birth_stand(media, true)`）。`HostCounts` 加 `birth_stand_applied`／`birth_stand_dropped`。
- **(c) 死亡转移**：`lifecycle.rs` 落 `death_transition` 纯核（树全式；外部调用 `FUN_6f46f040`／`FUN_6f631570`／`FUN_6f1e7af0` 做显式输入、`FUN_6f655ee0`／`FUN_6f470ca0`／`FUN_6f6607d0` 记调用不落行为；`f60_bit6`＝[+0x60] bit6 显式输入；`f1fc` 取自有承载 `side.f1fc`）；投递 id 经既有 `post_message`（四站之外维持 `NotModelled`——outcome 不再收集处理器结果，delivered 序＝投递原语入口序）；24 映射表落 `HANDLER_TABLE`（`HandlerShape` Body/三内联形）＋`DEATH_TRANSITION_CALLERS`（FUN_6f5c8a80(0,0)／FUN_6f65c480@0x6f65c51a(1,1)）。接线＝death.rs 包装入口（裁定 6）。
- **(d) 复生体**：`engine.rs` 落 `request_revive_stand`（门＝死亡位显式输入；arg0 归一——软减 1.0f、|x−1.0|<0.001f ⇒ vt+0x130 替值（显式输入）否则 min(x, 钳)（显式输入）；非动画调用 `ReviveCall` 七臂显式输入记录〔FUN_6f03ed90 的 edi＝调用方遗留值＝无效参，如实注明勿转录成行为〕；两路极性＝arg1≠0 ⇒ +0x8c(0,0,0)→+0x90(4,0,(排除查询==0))、arg1==0 ⇒ +0x8c(4,(排除查询==0),1)）；`revive_message_dispatch`＝0xD01DA case→FUN_6f3dbe50→复生体(arg1=vt+0x130 返回值) 模型。第三实参常量 0x6fbed0f0 未钉＝只登记（`ReviveInputs` 文档注明）。既有 `request_bidirectional_stand`（显式选路）保留不动（既有套件锚），其文档改判指向真选路。
- **(e) UnitSide 写方**：`switch.rs` 落 `SideInitSources`＋`UnitSide::apply_side_init`（三来源字段＋bit4 显式输入——字段语义未取证不解释）；swim 三站 `SwimWriteStation`×`apply_swim_write_station` 纯站函数（显式触发输入，不接调用方）；`SWIM_WRITE_BODIES`／`FN_UNIT_INIT_BODY`／`SIDE_INIT_MOVE_CHAIN`／`FN_SIDE_INIT_BIT4` 常量。初始化写入接到 (b) 消费站（同属 FUN_6f66c930，随登记载荷 `UnitBirthInit` 携带——创建站现按缺省零登记，init 块/移动记录真值产品无承载＝登记空洞）。
- **(f) 小件**：'lga+' 状态域写核 FUN_6f03ed40——产品无 `[记录+0x94]+0x3c` 状态字节承载 ⇒ **只登记不落**（消费注记＋字节面门在套件内）；有序表插入条件 T8＝`sprite_event.rs::ordered_table_insert_required`（旗 bit0 ∨ 回调在场——表链结构不建模）＋`FN_ORDERED_INSERT`／`FN_ORDERED_GATE_BODY`／三偏移常量。FUN_6f18ee20 降序插入体未钉＝只登记。

## 已取证未消费清单（登记不改）

- FUN_6f65a140 的 30 方逐一归属（UANIM-EV4）——本窗只接 CreateUnit 一跳。
- 出生体非动画旁效：ubersplat≠0 ⇒ FUN_6f65a0f0（render/unit_shadow/ubersplat.rs 已有转录——「创建时触发」事实登记）、'modelColor' 列读与 [unit+0x2d4]（全仓零承载）、FUN_6f64be00、FUN_6f650b10。
- FUN_6f5c8a80 解挂体其余内部步骤（观察对解挂 0xd01a0／'dayA' 查询——未钉）；FUN_6f65c480 中段帧块；FUN_6f65c620（0xD01DA 本地投递体）与 FUN_6f6673c0（事件容器构造体之一）、FUN_6f18ee20（有序表降序插入体）——均未钉只登记。
- 'lga+' 状态域写核 FUN_6f03ed40 五包装（产品无承载）；[记录+0xc0/0xc4] 写方（负结论双通道在档，运行期沿留）；[unit+0x1ec]/[+0x300] 写方；vt+0x40 disp8 19 站归属；环容量增长支；FUN_6f57f7e0 订单表项语义；复活 native→0xD01DA 投递。

## 被改旧行为

- `init_sequence` 第三参读法：旧＝`sprite_flag_0x4000000?8:0`（R100 读法）→ 新＝(入口精灵旗残值 ∨ 记录旗 0x800)?8:0，且入口清精灵旗（K4 真字节，emu K1–K3 位级）。SpriteFlagOr 事件不再发射（旧读法「置精灵旗 0x800」作废——文档改判，枚举臂保留）。
- 既有套件断言零改锚：`battle_unit_anim_events_e0336`（U5B/U5C 的 flag 域不含 0x800 行——第三参变化不影响其断言面，实测两套件绿）；`battle_unit_anim_e0332`（request_bidirectional_stand 显式选路入口保留）。接线改动全部走新增面（新字段/新方法/新入口），`death_process` 既有签名与调用序零变化。

## 验证结果（定向口径；全量未跑——多窗口令 2026-12-05）

- **隔离树**（`git archive 85d1eea7`＝开工 HEAD＋本窗 11 文件叠加、独立 `CARGO_TARGET_DIR=E:/Temp/uanim-w4-target`（正斜杠）、testdata Junction；驱动三道门〔清单绝对路径＋每套件存在断言＋非空断言〕、cargo 命令行 `--test` 计数=9 与清单数核过、日志头 `Compiling war3` 在案）：定向 **9 套件 147/0 EXIT=0**——
  - 新套件 `battle_unit_anim_e0336b` **13/13**（预期值全机械解析两摘要；byte_gates 站自探针源机械转写、行 20 or 两式按探针原形或断言）；
  - 同域回归：`battle_unit_anim_events_e0336` 24/0、`battle_unit_anim_e0332` 19/0、`battle_unit_anim_integrate_e0332` 12/0、`attack_chain_e0257_e0247` **47/0**（既有锚零改）、`death_source_e0263` 6/0、`battle_hero_e0308` 14/0、`battle_attrpub_e0264` 5/0、`battle_unit_attrs_e0318` 7/0。
  - 回归清单对账：任务书「至少含」六套（events_e0336／e0332／integrate／attack_chain_e0257_e0247／death_source_e0263／battle_hero_e0308）逐项勾对齐＋grep 取全补 `battle_attrpub_e0264`／`battle_unit_attrs_e0318`（kill_unit／create_unit_world／take_anim_requests 引用面）＋`evidence_index_format`（账目 blob 置入后单独跑，见收班节）。
- `cargo check -p war3 --all-targets`（隔离树、独立 target）EXIT=0。
- 单文件 rustfmt --edition 2021：本窗 10 件全过（rustfmt 后隔离树复跑仍绿＝格式变更无语义）。
- **换基判定**：班中 HEAD 前移至 c7e1af11（838eb447 BOOLEXPR-4／d3dae25d HUD-W3／两核账笔／出包窗／M-MISC-W1）——`git diff 85d1eea7..HEAD` 对本窗验证面（unit_anim／unit_attrs／tick_exec/native/units.rs／attack_chain／hero＋9 套件）**零交集**，读数对本窗行为面有效（如实记录：取数基 85d1eea7 不变、他窗提交零交集零重跑）。
- 主目录快信号（非权威）：新套件首跑 12/1（byte_gates 行 20 or 两式误当双钉）→修后 13/13；权威数只认隔离树。

## 收班（回填）

- 提交号（files changed 回读核对、零卷入他窗在途件）见提交消息；evidence_index_format 隔离树（archive 基点＋五 blob 置入、独立 target）实跑＝5 passed / 0 failed EXIT=0。
- 收尾清理：隔离树摘 Junction 后删（0 重解析点核后 rm）；`.local/uanim-w4-20261206/` 留 build_tree.py／run_suites.py／accounts.py／三份账目分节／suites.txt／test.log（可再生成，不入仓）。
- 号位账：开工核定对局台账末节 R121（派出时点）；班中 R122（BOOLEXPR-4 838eb447）／R123（HUD-W3 d3dae25d）相继先落——本窗实取 **R124**（追加前重读 HEAD 末节=R123 核定）。
