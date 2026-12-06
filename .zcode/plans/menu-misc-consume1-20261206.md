# M-MISC-W1 任务记录（2026-12-06，纯消费写码窗·菜单线三件）

任务书＝`.zcode/plans/parallel-development-prompts-20261205c.md`「预备任务书 › M-MISC-W1」；开工 HEAD=7eb3ede3（任务书派出时）→开工实核 HEAD=91b5b8a2（班中 SPLAT-W 42f6785e＋91b5b8a2、S9ROWS-EV 68fa0bbf〔菜单台账 R117〕相继落库；`git diff 7eb3ede3..HEAD -- <本窗文件面>` 为空＝本窗文件面零变动，行号仍核）。权威面＝MENU-EV3（cdba4aab＋e684273d）三份证据档增补节＋三份摘要（e0244b-emu 30 检／e0244b-static 39 检／e0271b-loadgate 49 检）。零 REA job、零 War3.exe 启动/attach、零新 E-ID。

## 目标（三件互不相干、各自成刀提交、先红后绿）

- **(a) 鼠标族投递目标三级优先改序（E-0244 勘误消费）**：`glue::mousehit::TargetChain::resolve` 旧序 `capture→takeover→active` 改真序 **`capture→active→takeover`**（六链位体 emu §E1 九组合：CAT→CAP／CA0→CAP／C0T→CAP／C00→CAP／0AT→ACT／0A0→ACT／00T→TAKE／000→零派发）；五处旧序注改写（头注 9–10／24、结构体注 126、方法注 138、内联测试 427–462）；内联测试 `target_chain_priority` 改九组合全表断言（预期自 emu §E1 第 7–10 行机械解析）；新套件加静态钉锚表（六体地址+sha256、链核 20 字节、三全局操作数字节出现计数，自 static §S1／§S5 机械解析）。不碰：`game_input/router_arms.rs`（已真序，在途窗文件面）、`game_input/route.rs:579`（仅填 active，两序等价）。不扩证：c8 激活支／c9 副派链 emu 向量（§E2/§E3）＝game_input 面，本窗只列「已取证未消费」。
- **(b) 会话挂接门＋装载等待臂（E-0271 增补消费；静态钉级）**：lansession.rs 新增纯核 `provider_attach`（六出口：已初始化(6)／未知 tag(4)／构造败(4)／连接门 r≠1→{code, 拆除, arg3 清零}／成功→{注册, 单例写入, 返 1}）、`attach_status_byte`、十站 tag 表常量（§L2 第 23–31 行 9 站逐站钉＋e8_total=10 计数钉——第 8 个 LOOP 站无逐站钉不补猜）、`time_source_secs`（GetTickCount→有符号 dword→{0.0,2^32} 符号修正→×0.001f→f32 秒；乘法精度域摘要未钉到指令级＝按 cvtpd2ps 收尾读作 f64 域乘并标注）、`lan_gate_from_attach` 折算函数；loadingpump.rs 新增纯核 `arm_wait`（双门→「state←1」「捕获 setter」「槽7(1)」三步＋remaining>0 起 CaseTimer 形定时{tag 2, armed_duration=remaining, deadline=now+remaining}）；evtrt.rs 只改 `lan_gate` 字段注（301–302）。四处「未证」注改写（lansession 头注 18／LanGate 注 187–188、loadingpump 头注 21–23、evtrt 字段注）。
- **(c) 条值满标度查询门＋七站定值（E-0238 增补消费；静态钉级）**：progress.rs 新增纯核 `bar_value_query`（三重 FLDZ 门逐条判按原序；记录标量=运行期序列态显式输入不设默认）、七站表常量 `SLICE_STATIONS_NON_IMM32`、合并直方图常量 `SLICE_STATION_HISTOGRAM`；头注 25–29、`new` 注、`SLICE_005`/`SLICE_STEP` 站数注按证据改写（「七站已定值」「满标度＝装载条动画对象当前序列的序列表记录 +0x14 标量」）。地址常量沿用本档无 0x6f 前缀偏移形。不接调用方、`step()` 不动。

## 证据 ID／资源

- 查库复用（只引不重取）：E-0244（事实③＋勘误节）、E-0271（增补 MENU-EV3 节）、E-0238（增补 MENU-EV3 节）、E-0335（对局线真序先落面——只读对拍）、E-0323（PROVIDER_* 常量既有锚）、E-0270（CaseTimer 模型域）。零 REA job、零新 job、零新探针（消费窗不投）。
- 摘要机械解析：预期值一律由 `.local/menu-misc-w1/gen_tables.py` 从三份摘要文件逐行解析生成 Rust 片段（不手抄），生成物存 `.local/menu-misc-w1/`（本机可再生，不入仓）。
- 探针复跑口径（可复跑不改）：`python -I evidence/parsers/probe_e0244b_menu_ev3_static.py --check` 等三件——本窗按静态钉消费，不重跑执行台。

## 文件面（本窗增量）

crates/war3/src/glue/mousehit.rs、glue/lansession.rs、glue/loadingpump.rs、glue/evtrt.rs（仅字段注）、loadsrc/progress.rs；新测试 tests/menu_misc_ev3_consume1.rs。不碰清单照任务书（game_input.rs 与 game_input/**、menuflow/**、render/**、fdf/**、font/**、loadsrc/ 其余、world_runtime/**、script_runtime/**、bin/**、glue/teamsetup*、glue/builders.rs、glue/lansession/ 子目录、render/frameui/listbox_highlight_e0334b.rs）。盘面他窗在途件（HUD-W3 game_hud/**、INPUT-W2 game_input/**、BOOLEXPR-4 script_runtime/**、S9ROWS-EV e0169/e0316/e0317/e0331+探针）只读不碰。

## 未决项（沿留移交）

- E-0244 未决②–⑥ 原样；c8 激活支／c9 副派链执行台向量＝已取证未消费（game_input 面）。
- E-0271 未决①②、FUN_6f2e72b0／FUN_6f30e020 内部细体、十站运行期调用序、FUN_6f7c0480 CEventTimer 全模型（evtrt CaseTimer 屏绑定域）＝原样。
- E-0238 未决⑤（运行期时序）＝原样；bar_value_query 序列表记录标量=显式输入（运行期值不猜）。
- arm_wait 定时器记录=本模块局部形（tag/armed_duration/deadline）——evtrt::CaseTimer 需屏绑定字段（screen），本臂输入面未钉屏号，不伪造；接线归后续窗。
- pump_case1 事件日志未接 arm_wait（既有内联断言 `log.last()==BudgetWait` 锁死事件序；接线点＝BudgetWait 之后追加，归后续窗按证据改锚时同步）。

## 验证（定向口径，全量未跑）

新套件 tests/menu_misc_ev3_consume1.rs（预期值机械解析，先红后绿）＋同域回归：mousehit_e0244、input_mouse_click_e0174_e0244、battle_input_e0335（确认未波及）、menu_lan_e0325、menu_lan_subscreen_e0331、menu_lmcreate_widgets_e0325、menu_nav_e0270_e0271、menu_timer_wallclock_e0270、loadprogress_e0238、screenmgr_loading_e0008、slot55_loading_e0165、loading_vertical_e0212_e0121、screenmgr_closure_e0008、dialog_replay_e0272、evidence_index_format；lib 单测 glue::mousehit::（现 8）、glue::lansession::（现 4）、glue::loadingpump::（现 3）、loadsrc::progress::（现 12）。cargo check -p war3 --all-targets；单文件 rustfmt。隔离树取数（git archive HEAD＋本窗文件、独立 CARGO_TARGET_DIR、testdata Junction）。**全量未跑（多窗口令 2026-12-05）**。

## 验证结果（收班回填）

隔离树＝`.local/menu-misc-w1/tree`（git archive HEAD 91b5b8a2＋本窗六文件叠置、独立 CARGO_TARGET_DIR、testdata Junction 绝对路径；班中 HEAD 前移 85d1eea7＝S9ROWS-EV 钉值交叉核补钉纯文档零 crates/，共享文档 blob 按收班时 HEAD 重建）。

- **先红后绿**：红相＝HEAD 源码＋新套件 `cargo test --test menu_misc_ev3_consume1` → E0432×3（新 API 缺席）EXIT=101（red.log）；绿相见下。
- **定向 16 套件**（run_suites.sh 三道门：清单绝对路径＋逐套件 `-f` 断言＋ARGS 非空；cargo 命令行存 cargo_cmdline.txt）：**126 passed / 0 failed，EXIT=0**（test_run.log）——menu_misc_ev3_consume1 11/11＋任务书「至少含」15 套全取：mousehit_e0244／input_mouse_click_e0174_e0244／battle_input_e0335〔确认未波及〕／menu_lan_e0325／menu_lan_subscreen_e0331／menu_lmcreate_widgets_e0325／menu_nav_e0270_e0271／menu_timer_wallclock_e0270／loadprogress_e0238／screenmgr_loading_e0008／slot55_loading_e0165／loading_vertical_e0212_e0121／screenmgr_closure_e0008／dialog_replay_e0272／evidence_index_format（5/5，测的是置入隔离树的本窗 TRACKS/EVIDENCE/e-doc 增量）。引用被改函数的套件 grep 取全＝tests/ 面 grep 六套全在清单内，无清单外增量。
- **lib 过滤四组**：glue::mousehit::（8/8）／glue::lansession::（4/4）／glue::loadingpump::（3/3）／loadsrc::progress::（12/12）。
- **cargo check -p war3 --all-targets**：EXIT=0（check2.log 首跑〔rustfmt 前〕2m19s＋rustfmt 后复跑 check3.log 同值）。
- **单文件 rustfmt --edition 2021**：六文件全过；**事故如实**＝误喂 evtrt.rs（mod 声明文件）递归改写 `glue/evtrt/timers.rs` 8 行（他窗面）——发现即 `git restore` 还原（timers.rs 当时盘面净＝无他窗在途，零内容损失；isolated-tree-verify-traps「逐叶子文件 rustfmt」旧坑复燃一次）。
- **首版套件两处自误**（先红假信号）：①测试级常量与产品导入撞名 E0255×4＋ArmTimer 误从 lansession 导入 E0432——EXPECT_* 前缀＋改 import 后过；②l5 站址对表首版按全 VA 比产品偏移形假红（1888527≠1864159503）——按「VA＝偏移＋0x6f000000」改写比较后绿。均为测试侧错，产品码零改动。
- **CRLF 字节核**：五 src 盘面全 CRLF 无孤 LF；新件（套件/任务记录）纯 LF；三 e-doc 盘面全 CRLF（blob＝HEAD＋LF 节，走 PATH=BLOBFILE）；TRACKS/EVIDENCE 混合形 CR/LF 计数不变（apply 脚本断言）。
- **换基 838eb447 终跑**（班中 HEAD 第二度前移＝BOOLEXPR-4 R122 落码，crates/ script_runtime 5 文件＋battle 套件——与本窗文件面零交集；按 isolated-tree-verify-traps「换基必须整树」纪律重建 tree2＝git archive 838eb447＋本窗六文件＋六共享文档 **blob** 置入〔TRACKS/EVIDENCE/三 e-doc/台账——evidence_index_format 测的是入库 blob 而非盘面草稿〕、独立 CARGO_TARGET_DIR 复用〔script_runtime 变更触发 war3 lib 重编〕、testdata Junction）：定向 16 套件 **126 passed / 0 failed EXIT=0**（test_run2.log）——与旧基读数逐位一致＝换基重验双跑一致；lib 过滤四组 8/8・7/7・3/3・12/12 同值；cargo check -p war3 --all-targets EXIT=0（check4.log，rustfmt 后字节）；**读数以换基终跑为准**。TRACKS/EVIDENCE blob 反向重建校验（去本窗四替换还原==HEAD blob）双向通过。
- **全量未跑（多窗口令 2026-12-05）**。
