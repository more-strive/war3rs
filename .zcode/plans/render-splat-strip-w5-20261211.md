# SPLAT-STRIP-W5 世界渲染线纯消费写码窗任务记录（2026-12-11，世界渲染台账 w44 第 66 轮）

## 目标

消费 E-0313 增补（SPLAT-STRIP-EV5，第 65 轮 1712cd68）契约增量 E13r–E13w 可落码面全量（EV5 消费移交明示「下一写码窗按 §G 契约表接线」）：①E13r 基 vt 纯虚槽族五槽业务命名表＝resolve 双后端对偶＋slot9 hWnd getter 双域偏移＋RTTI 三件锚；②E13s 35b0(ret 0x2c)→5bc0(ret 0x34) 栈参通路＝11 栈参/零归一五对/13 参映射＋基类计数体＋双后端 call-5bc0 头站；③E13t 死站家族登记＝未接线 API 残留定谳＋家族 wiring 图 13 行（产品零建模）；④E13u 深度栈＋弹回体闭环＝dev+0x18 深度栈计数定谳采纳＋值队列消费方＝弹回体＋容器布局补域表；⑤E13v/w 余项清账锚＝回调 esi 目标集 16 站＋resolver 16 宿主域表＋WidgetDamageData 域锚＋叶体 4+1 数值向量面四站接线表。

## 号位与开工对账

- 台账认号：开工实读 `worldrender-parity-ledger.md` 末节＝第 65 轮 SPLAT-STRIP-EV5（1712cd68 已落库），本窗顺延认领**第 66 轮**。
- 基准身份：动前 certutil 实跑一致 War3.exe `487622df…`／Game.dll `e04d1716…`。
- 查库先行：`docs/evidence/e0313.md` 增补（SPLAT-STRIP-EV5）§A–§H 全读＋摘要 `evidence/summaries/e0313r-splatstrip-ev5-static.txt`（121/121，sha256 `cd8649bc…57ddf` 本机复算一致）＋EV2/EV3/EV4 既有档；全库 grep 零 E13r–E13w 消费锚＝未消费确认；**零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读**。
- EV5 既有勘正候选消费对账：EV5 §G6「勘正候选两件归 EV4 归属窗（消费面＝W4 已落码 lightning_strip.rs 注记里的『代际门/54bf』两处，由归属窗/勘误窗消化）」——本窗按 EV5 §D 定谳**采纳**该两件（常量改名），勘正候选归属仍登记不越证（产品注记注明采纳出处）。

## 证据契约（EV5 §H 六行逐行对账）

| 契约 | 档面覆盖 | 本窗落码 |
|---|---|---|
| E13r | 五槽业务命名表（slot1/9/12/13/14 → D3d/GL 目标体＋语义名） | `lightning_strip.rs`：`DEVICE_VT_SLOT_RESOLVE` 五行（slot1 apply／slot9 GetWindowHandle／slot12 GetRenderTargetRect／slot13 GetClientScreenOrigin／slot14 CheckDeviceSurface）＋`DEVICE_FIELD_HWND_GL/D3D`＋GetDC 链三锚＋`ST_MAPWINDOWPOINTS_CALL`＋`ST_SURFACE_GATE_COMISS/SETA`＋RTTI 三锚 |
| E13s | 35b0→5bc0 栈参通路 | `lightning_strip.rs`：`ST_DRAW_CALL_SITE`＋`ST_WRAPPER_COUNTER_INC/RET_2C`＋`DRAW_SUBMIT_CALL_ARGS` 11 栈参＋`DRAW_SUBMIT_ZERO_NORM_PAIRS`＋`draw_submit_arg_zero_norm`＋`DRAW_SUBMIT_CALLEE_MAP` 13 参＋`FN_DRAW_SUBMIT_BASE_BODY`＋`ST_BASE_BODY_COUNTER_ADD/RET_34`＋`ST_D3D/GL_CALL_BASE_BODY` |
| E13t | b390 死站成因＋家族 wiring 图 | `lightning.rs`：`FN_WIDTH_SETTER_DEAD` 注记定谳（未接线 API 残留四支）＋`WIDTH_SETTER_FAMILY_WIRING` 13 行＋`ST_WIDTH_WRITE_DEAD_BODY`＋`WIDTH_READ_STATIONS` |
| E13u | dev+0x18 深度栈＋容器布局＋值队列消费方＝弹回体 | `lightning_strip.rs`：`DEVICE_FIELD_DEPTH_CAP/COUNT/ARRAY`＋`*_GRAIN` 两域＋压栈/弹回体注记升级＋站钉十三枚＋`DEPTH_PUSH/POP_WRAPPER_CALLERS` 9/8＋`ST_ENQUEUE_DEPTH_DEDUP_GATE/DEPTH_READ/VALQUEUE_DEPTH_WRITE/CACHE_ENTRY_WRITE` |
| E13v | 回调 esi 目标实现体＋resolver 16 宿主域表 | `lightning.rs`：`STRIP_CALLBACK_TARGET_STATIONS` 16 站＋`FN_STRIP_CALLBACK_MAIN/B/C`＋`FN_CB_HANDLE_RESOLVE`＋helper A/B＋`RESOLVER_HOST_TABLE` 16 行＋`ADDR_WIDGET_DAMAGE_DATA_NAME`＋`RESOLVER_HOST_DAMAGE_DOMAIN`＋strip_callback 字段注记升级；`lightning_strip.rs`：分派协议补钉两站（0x6f87a9ee/0x6f87aa16） |
| E13w | 叶体 4+1 数值向量面 | `lightning_strip.rs`：`LEAF_M_PUSH_STATIONS` 恰 4＋`LEAF_XFORM_CALL_STATIONS` 1:1＋`ST_LEAF_GENPT_LOAD`＋`ST_LEAF_TRANSLATE_CALL/M_SLOT5`＋`LEAF_CALL_WIRING` 四站接线表（不接线＝EV3 §G 口径维持） |

## 实现范围

- 产品行为面零改动（几何链/混合环/UV 既有 emu 套件承载）；全部为注记/常量/表登记面＋一个 cmove 语义纯转录函数（`draw_submit_arg_zero_norm`，设备带不接线）。
- ABSENT_FACES 7→7 余额改写（销案移出＝回调 esi＋resolver 16 宿主/栈参通路逐字节/叶体 4+1 数值向量面/死站成因/代际戳递增方＋值队列消费方；新登＝[dev+0x5c] 累计值业务读方/回调三体虚槽属主类与业务名/resolver 其余宿主域归类/GL slot13 体 4dd 以远零碎；改写＝vt 其余槽 wrapper 谱七槽内部〔纯虚五槽业务命名已落〕；沿留＝slot5 尾段 0x6f87ada8 以远/驱动宿主运行期接线＋GL 提交面汇合点）。
- 常量改名（EV5 §D 定谳采纳）：`ST_ENQUEUE_GENERATION_GATE`→`ST_ENQUEUE_DEPTH_DEDUP_GATE`、`ST_ENQUEUE_GENERATION_WRITE`→`ST_ENQUEUE_CACHE_ENTRY_WRITE`、`DEVICE_FIELD_GENERATION`→`DEVICE_FIELD_DEPTH_COUNT`；54bb 站注记改「通道缓存表条目写」；新站 0x6f0e54c8/0x6f0e54c5。

## 机械对拍（期望值不取自实现输出）

- callee 槽映射 python push 序×cdecl 独立预推：ecx_in→[ebp+0x8]/edx_in→[ebp+0xc]/a1→[ebp+0x10]/…/a11′→[ebp+0x38]，n=13、ret 0x34=52B=13 dword 自洽。
- 零归一真值表 V1–V5（a8≠0 保 8/a8==0 归零/全非零恒等/全零/交替 guard 全零）。
- slot14 GL 面积门四向量（全零假/恰 1.0 假〔seta＝严格 above〕/640×480 真/NaN 假〔comiss 无序〕）。

## 勘正采纳与候选登记

1. **E13u 两件采纳**（EV5 §D 定谳）：dev+0x18「代际戳→深度栈计数」（常量改名三件）；「54bb/54bf 值队列条目→通道缓存表条目写」（新站 54c8 承接）。勘正候选归属仍归 EV4 归属窗，产品注记注明采纳出处。
2. **callee 槽映射端点勘正候选（归 EV5 归属窗）**：摘要 §2.3 表与详情档 §B「a1..a11→[ebp+0x10..0x34]」端点写 0x34——机械推导双约束（13 push 执行序 cdecl 末 push＝最低址＋ret 0x34=52B=13 dword 清栈）定 a11′=[ebp+0x38]（产品表按 0x38 落码＋注记；不改证据档字节；W44 修正表「读法以字节为准」先例）。
3. **摘要 §2.2 节题「零归一四对」＝笔误**：列值恰五对，详情档 §B「零归一五对」为准（登记不越证）。

## 班中实录

- 套件首跑 1 红＝本窗自洽断言算式笔误（`assert_eq!(0x34*4, 52)` 应为 `assert_eq!(0x34, 52)`——0x34 即 52 十进制；自检红先核自己钉值实例），机械修正后绿。
- 导入块一处笔误（`draw_submit_zero_norm_unused` 不存在）当场修。
- rustfmt 后复跑同绿；lightning.rs 纯 CRLF 1216 行守恒未翻。

## 验证（定向；全量未跑〔多窗口令 2026-12-05〕）

- 套件 `render_splat_strip_e0313` **26→32/32**（新增 device_vt_slot_resolve_e13r／draw_submit_stack_path_e13s／width_setter_dead_cause_e13t／depth_stack_pop_body_e13u／callback_target_set_resolver_hosts_e13v／leaf_vector_wiring_e13w；summary_identity_and_pass_counts 增 SUM_R 121/121＋sha256 `cd8649bc…57ddf`＋探针 0ed6656b…33195 钉；absent_faces_declared 按 EV5 §G 余额改写）——`.local/run_test_temp.sh` 隔离通道实际输出 `test result: ok. 32 passed; 0 failed`，rustfmt 后复跑同绿。
- 同域回归：battle_fx_env 系 5 套件 **41/41**（8/8/6/12/7，与 W4 基线持平）＋render_splat_e0300 **16/16**（均隔离通道实际输出 exit 0）。
- `cargo check -p war3 --features render --lib` **EXIT=0**（1 告警＝erefs∈world_sim_sub/prmaps_patrol.rs＝GAME-TICK-W 在库件非本窗面，HEAD 既有）。
- 触及三件 rustfmt 幂等＋行尾守恒：lightning_strip.rs 纯 LF 1973 行／lightning.rs 纯 CRLF 1216 行守恒／套件纯 LF 3645 行；EVIDENCE.md 纯 CRLF 395 行守恒／TRACKS.md 纯 CRLF 78 行守恒／tr-render.md 纯 LF 13 行守恒／e0313.md 纯 LF 1667 行（1659→1667 注记廿一＋迁移 bullet）。

## 未决项（EV5 §G 原样移交＋本窗新登）

1. [dev+0x5c] 累计值业务读方（E13s 登记面；消费方沿留）。
2. 回调三体虚槽属主类与业务名（对象域）。
3. resolver 其余宿主域归类（零串锚宿主；上游归属归对象域取证窗）。
4. 驱动宿主运行期接线（wf 走查体 vt 槽 12 op0x14 面归驱动窗＝EV5 §F 原样）。
5. GL slot13 体 0x6f0e7440 剩余段（4dd 以远零碎）。
6. 勘正候选归属窗裁：callee 槽映射端点（a11′=[ebp+0x38]）归 EV5 归属窗；dev+0x18/54bb 两件归 EV4 归属窗（产品已按 EV5 定谳采纳）。
7. slot5 顶点装配 0x6f87ada8 以远（体尾段加/减两支）＝EV3 §G7 原样。

## 文件域

crates/war3/src/render/lightning_strip.rs＋crates/war3/src/world_runtime/fx_env/lightning.rs＋crates/war3/tests/render_splat_strip_e0313.rs＋docs/evidence/e0313.md（消费注记廿一＋索引行迁移 bullet，LF 追加）＋docs/EVIDENCE.md（E-0313 开发列单行手术，迁「注记十九」段照录入注记廿一）＋docs/TRACKS.md（台账指针行 64→66）＋docs/tracks/tr-render.md（前沿行两处锚定替换，第65转前序＋消费注记、第66转前沿）＋worldrender-parity-ledger.md（第 66 轮节 CRLF 追加）＋本任务记录。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读；零 evidence/ 证据档触碰、零 dist/.local 入仓面、零 menuflow/world_events/tick/ai/camstate/glue campaign/font/soundinfo/menu_resolution_*、零两份 loadchain-accept 任务记录、零 menu-lobby-textx 任务记录；他窗在途件（menuflow cornerseq/maplist/editbox M、e0231ws12 取证窗 evidence/raw 五件＋probe＋摘要、focus4b_tests 等未跟踪件）零触碰零卷入。
