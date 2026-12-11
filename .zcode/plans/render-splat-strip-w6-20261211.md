# SPLAT-STRIP-W6 世界渲染线纯消费写码窗任务记录（2026-12-11，世界渲染台账 w44 第 68 轮）

## 目标

消费 E-0313 增补（SPLAT-STRIP-EV6，第 67 轮 `4cf92ee7…34f7` 摘要 229/229）契约增量 E13x–E13ac 可落码面全量（EV6 §H 表六行）：①E13x [dev+0x5c] 累计值读方链＝写站双件／滚动体快照窗／帧调度体头段／索引 getter＋E8 三 caller 索引谱 {1,7,7}（FPS 显示链）＋索引 2 零业务读方负结论；②E13y 回调三体属主类 RTTI＝CUnit／CAgentBaseAbs／安装父类八族＋业务名＝单位挂接端点供给；③E13z resolver 16 宿主→八族 RTTI 全表定名；④E13aa slot13 GL 体界勘正 [440,74da) 154B＋主窗创建体 hWnd 写站新锚；⑤E13ab slot5 尾段 [ada8,af3f) 十二站转录；⑥E13ac 宽度域读站五站逐站定性。

## 号位与开工对账

- 台账认号：开工实读 `worldrender-parity-ledger.md` 末节＝第 67 轮 SPLAT-STRIP-EV6（取证窗），本窗顺延认领**第 68 轮**。
- 基准身份：动前 certify 实核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`＝与 `docs/EVIDENCE.md` 基准一致；开工 HEAD `28c58cf4`；`window_stage.py sentinel --fix` 报 clean。
- 工作区基线：`git status` 开工即含他窗在途件（menuflow/maplist/loadchain/save 系 M 等），本窗零触碰零卷入（见「收尾·文件域」）。
- 查库先行（零重复取证）：`docs/evidence/e0313.md` 增补（SPLAT-STRIP-EV6）§A–§H 全读＋摘要 `evidence/summaries/e0313s-splatstrip-ev6-static.txt`（229/229，sha256 `4cf92ee766350d8bff2b4d11b485c4704eb25c723e7bac7c929d9f54d99234f7` 本机复算一致；探针 `probe_e0313s_splatstrip_ev6_static.py` sha256 `fe012327…e475` 复算一致）＋EV2–EV5 既有谱＋`docs/evidence/e0313.md` 共享锚（E-0011/E-0017 族）。**零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读**。

## 证据契约（EV6 §H 六行逐行对账）

| 契约 | 档面覆盖 | 本窗落码 |
|---|---|---|
| E13x | 读方链（写站双件/滚动体/索引 getter/三 caller 索引谱 {1,7,7}/索引 2 负结论） | `lightning_strip.rs`：`ST_BASE_BODY_SECOND_ACC_ADD`／`FN_DRAW_SUBMIT_SECOND_ACC`／`FN_TICK_NORM_HELPER`＋`TICK_DIVISOR_TABLE`/`TICK_BASE_TABLE`＋`FN_TICK_PAIR_STORE`/`FN_TICK_DELTA_ACCUM`＋`DEVICE_FIELD_TICK_PAIR_A/B`＋`FN_FRAME_STAT_ROLL`/`ST_FRAME_STAT_ROLL_CALL`＋`FRAME_STAT_SNAPSHOT_WINDOW` 八槽＋`FRAME_STAT_SNAPSHOT_INDEX_DRAW_SUBMIT`＋`FN_FRAME_SCHEDULER_BODY`＋七站＋`FN_FRAME_TIME_QUERY`＋`ADDR_F32_1_3`/`ADDR_F32_0_005`＋`FN_FRAME_STAT_GETTER`/thunk＋`FRAME_STAT_GETTER_CALLERS`＋巡检节流器五锚＋FPS 链四锚；`FN_DRAW_SUBMIT_BASE_BODY` 注记升级（读方链定谳句） |
| E13y | 回调属主类 RTTI 三件 | `lightning.rs`：`STRIP_CALLBACK_BODY_BOUNDS` 三体＋`ST_CB_AGENT_TO_UNIT`＋`FN_CB_UNIT_VALIDITY_GATE`＋`TAG_CLASS_AGENT_BASE`/`TAG_CLASS_AGENT_BASE_ALT`/`TAG_UNIT_TYPE_SIGNATURE`＋`FN_UNIT_TYPE_SIGNATURE_GETTER`/`ST_UNIT_FLAG_GATE`＋`RTTI_CUNIT_*`＋`CUNIT_VT_SLOT_SPECTRUM` 七槽＋`FN_UNIT_POSITION_PROVIDER`/`UNIT_POSITION_MEMBER_OFF`＋`RTTI_CAGENTBASEABS_*`＋`ADDR_CA_AGENT_BASE_RTTI_NAME`＋三构造站＋`CA_FIELD_UNIT_PTR`＋`CB_CTX_ENDPOINT_DISPATCH_SLOT`/`ST_CB_CTX_ENDPOINT_DISPATCH`；`strip_callback` 字段注记升级（属主类定名＋业务名） |
| E13z | resolver 16 宿主→八族表 | `lightning.rs`：`ResolverHostRow.family` 列（16 行逐行族名）＋`RESOLVER_HOST_FAMILIES` 八族（RTTI/双壳/双槽/COL）＋`PANEL_INSTALL_OFFSETS`＋`FN_INSTALL_SLOT_SHARED_PRED`；表注记升级（归类定谳＝EV5「不越证」销案） |
| E13aa | slot13 体界勘正＋hWnd 写站 | `lightning_strip.rs`：`GL_SLOT13_BODY_BEGIN/END/LEN`／`ST_GL_SLOT13_RET4`／`FN_MAIN_WINDOW_CREATE_BODY`／`ST_MAIN_WINDOW_CREATE_CALL`／`ST_MAIN_WINDOW_FLAG_SET`／`ADDR_MAIN_WINDOW_FLAG`／`ST_DEVICE_HWND_WRITE`；`DEVICE_FIELD_HWND_GL` 注记补写方锚；`DEVICE_VT_SLOT_RESOLVE` slot13 行 note 157B→154B |
| E13ab | slot5 尾段站面 | `lightning_strip.rs`：`STRIP_TAIL_BEGIN/END`／`ST_TAIL_LOOP_BACK_TARGET`／`TAIL_CURSOR_STRIDE`／`TAIL_STATION_ROLES` 十二站＋折叠点游标拷贝段两锚；`SQRT_CONTEXT_END` 与 `strip_quad_half_width` 注记同步（不再是缺席面） |
| E13ac | 读站五站定性 | `lightning.rs`：`WIDTH_READ_STATION_ROLES` 五行（station/bytes/role）＋`WIDTH_READ_STATIONS` 改由行表单源派生＋缺省门三站；`width` 字段注记补定性引用 |

## 实现范围

- 产品行为面零改动（几何链/混合环/UV 既有 emu 套件承载）；全部为注记/常量/表登记面，零新行为函数。
- ABSENT_FACES 7→7 余额改写（销案移出五面；新登四面；沿留两面）。
- 设备带帧统计/调度/索引 getter 与条带尾段站面＝**登记面，产品不建模**（EV6 §G7／§G9 口径）。

## 机械对拍（期望值不取自实现输出）

- 回边 rel32 字节解码：`0f825ffdffff`→rel −0x2a1；站 0x6f87af2f＋6＝0x6f87af35；0x6f87af35−0x2a1＝0x6f87ac94＝`ST_TAIL_LOOP_BACK_TARGET`。
- `89 87 78050000`：modrm 0x87＝mod10/reg eax/rm edi，disp32 LE＝0x578＝`DEVICE_FIELD_HWND_GL`（写站域解码）。
- `c7 05 6c54bc6f 01000000`：址 LE＝0x6fbc546c＝`ADDR_MAIN_WINDOW_FLAG`，值＝1。
- `75 0c`：rel8＝+12；jne **taken 目标＝站＋2＋12**；缺省支＝**fall-through** 0x6f87a31c（首版断言写「taken 落点＝缺省支」即红，按字节改正）。
- `89 87 78050000`：modrm 0x87＝mod10/reg eax/rm edi，disp32 LE＝0x578＝`DEVICE_FIELD_HWND_GL`（写站域解码）。
- `c7 05 6c54bc6f 01000000`：址 LE＝0x6fbc546c＝`ADDR_MAIN_WINDOW_FLAG`，值＝1。
- `83 44 24 10 18`：imm＝0x18＝24B＝2×12B 顶点＝`TAIL_CURSOR_STRIDE`。
- `68 4c17bf6f`：imm32＝0x6fbf174c＝`SLOT3_ADDR`（叶体 M 实参）。
- LE dword 换字：`lga+`→0x2b61676c／`aga+`→0x2b616761（`u3sw+` 见勘正候选 4：立即数只四字节）。
- 常量展开：1.3f→1.2999999523162842（f64）／0.005f→0.004999999888241291。
- 快照窗索引机械推导：(0x3c−0x34)/4＝2＝`FRAME_STAT_SNAPSHOT_INDEX_DRAW_SUBMIT`；门阈值 0x3a98＝15000。

## 勘正候选登记

1. **slot13 体界（归 EV5 归属窗）**：EV5「[440,4dd) 157B」→实体 [0x6f0e7440,0x6f0e74da) 154B；产品按端点落码＋注记，不改证据档字节。
2. **本窗新登：EV6 §E 窗长记法「245B」与端点差不符**——[0x6f87ada8,0x6f87af3f) 端点差＝0x197＝407B，摘要 §5／详情档 §E 记法「245B」（探针常量注释同源）。本窗按端点落码、不改证据档字节；记法勘正候选归 EV6／本档归属窗（同「读法以字节为准」W44 修正表先例）。
3. EV5 callee 槽映射端点候选（a11′=[ebp+0x38]）维持 W5 落码不动（归属窗未裁前不重复登记）。
4. **本窗新登（记法疑点，不越证）**：e0313.md §B 型签标签写 `'u3sw+'`（五字符），而 getter `FUN_6f667470` 立即数 0x2b773375 只四字节＝LE `75 33 77 2b`＝`'u3w+'`（第 3 字符 `w`，无 `s`）——产品常量按 dword 落值、测试按 `b"u3w+"` 断字节；记法归属 EV6／§B 归属窗。

## 班中实录

- 编译窗口互扰（如实记）：本窗在途期 `crates/war3/src/save/content.rs` 被他窗改写（+65 行，`ChunkStream` 未导入）导致 lib 一度不可编译——本窗零触碰该文件，等待他窗修正后复跑；期间先落「零行为」注记面与文档，不绕道改他人文件、不建副本树。
- 首跑红核账：见「验证」节逐条（自检红先核自己钉值）。
- 编译等待期做静态自检（不等编译才验）：脚本 `.local/w6-token-audit.py`／`w6-token-pair2.py`（函数域内）把六个新测的字符串 token 与摘要/详情档逐条对合，拦下三处必红——①「EV6 摘要身份＝sha256 行＋expected 对照行」双行式，而断言照抄 EV5 单行带 OK 格式（`Game.dll sha256 = …0c3a OK` 在 EV6 摘要不存在）；②快照窗 `+0x4c` 槽 token 写作 `[dev+0x6c] 滚出`，摘要原文为 `+0x6c 滚出`；③`line_with(&s, "FUN_6f044150 27B")` 取到的是标题行（尾部为「→[obj+0x54]」），而断言查的 `[agent+0x54]＝CUnit 指针取链` 在其下一行——改按后续行取 needle＋另断标题句。三处均改测试断言，未改证据档与产品常量。

## 验证（定向；全量未跑〔多窗口令 2026-12-05〕）

- **验证实读**（定向；全量未跑〔多窗口令 2026-12-05〕）：`render_splat_strip_e0313` **32→38/38**（38 passed／0 failed／0 ignored）／同域 battle_fx_env 系 5 套件 **41/41**（8/8/6/12/7）／render_splat_e0300 **16/16**（均 `.local/run_test_temp.sh` 隔离通道实际输出）／`cargo check -p war3 --features render --lib` **EXIT=0**（1 告警＝`erefs`∈prmaps_patrol.rs 非本窗面）／rustfmt 幂等四件＋行尾守恒（lightning_strip.rs 纯 LF 2295／lightning.rs 纯 CRLF 1530／套件纯 LF 4364／e0313.md 纯 LF 1759）。
- **首跑红核账（5 红，全改本窗钉值）**：编译期 2 错＝①`assert_eq!(prod_index, vec![1,7,7], "索引谱 {1,7,7}")` 格式串花括号未转义（改 `{{1,7,7}}`）；②`u32::from_le_bytes(*b"u3sw+")` 五字节装 u32（改 `b"u3w+"`＋记法疑点登记）。运行期 3 红＝③同上型签字节（`&b"u3sw+"[..4]`＝`u3sw` 亦错，删该臆断断言）；④`le_u32(&gate.bytes[2..])`＝`825ffdffff` 超 8 hex（rel32 取 `[4..]`，opcode `0f 82` 占四字符）；⑤`75 0c` taken 目标被当缺省支（改 fall-through 双断：`jne+2==BRANCH` 与 `jne+2+12==BRANCH+0x0c`）。

## 未决项（EV6 §G 原样移交）

1. FUN_6f6b2b50 八表共享前驱体（撤销/基座推定，体未转录）。
2. FUN_6f76f5a0 安装体真身（体未逐）。
3. CAgentBaseAbs+0x54 CUnit 指针写方族（对象域）。
4. FUN_6f66edb0 快路后半段变换链三体（对象域）。
5. 八族父类 vtable 其余槽（CMissile 族 52 槽域）。
6. 巡检节流器业务语义名（登记不越证）。
7. 设备带帧统计/调度/索引 getter＋尾段站面（登记面，产品不建模）。
8. 驱动宿主运行期接线（wf vt 槽 12 op0x14 归驱动窗）。

## 收尾与提交

- **提交**：`66135ded`（窗口临时 index 提交，基 `218ceacb`，8 件＝lightning_strip.rs／fx_env/lightning.rs／render_splat_strip_e0313.rs／e0313.md／TRACKS.md／tr-render.md／台账／本记录）。
- **并发事件（如实记）**：本窗对 `docs/EVIDENCE.md` E-0313 行的手术内容已随他窗提交 `218ceacb` 一并入基（他窗「发布脏盘面」式全盘 add；内容正是本窗版本、零差异），故该件不在本窗 diff 内、不重复提交；提交前 `git status` 已核该件无改动、`window_stage commit --dry-run` 报 files=8。他窗在途件零触碰零卷入。
- **文件域**：九件＝源码两件＋套件一件＋证据档一件＋共享索引两件（EVIDENCE.md 已入基／TRACKS.md 本次）＋轨道档一件＋台账＋任务记录；零 `evidence/`（raw/summaries/parsers）触碰、零 dist/.local 入仓、零 worktree。
- **沿留移交**：EV6 §G 八项原样（见上）＋本窗新登记法疑点一件（`'u3sw+'` vs `'u3w+'`）归 EV6／§B 归属窗。
- 全量未跑（多窗口令 2026-12-05）。
