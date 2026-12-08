# battle-hud-w9 任务记录（2026-12-08，对局台账 R181）

## 目标

纯消费写码窗：全量消费 docs/evidence/e0333.md「增补（HUD-EV8，R178，提交 2b9cb03a）」落码契约 **H1–H6** 六件（对局 HUD 线 HUD-W9）。勘误候选 K18（0x6fb66230 非全零＋254B→255B extent）旧证原文不动归归属窗复核——本窗只在产品面按 EV8 定谳承载（extent 修入 panel_ctrl 常量、finder① 表非全零入 frame_chain），EV7 原文零触碰。

## 证据 ID 与资源依赖

- 契约源＝E-0333 增补（HUD-EV8）节（e0333.md L764–780）。
- 验收向量＝evidence/summaries/e0333i-hud-ev8-static.txt（18,745 B，sha256 7cfe1049…3769，115 断言；套件 LF 归一身份钉逐字节核）。
- 查库命中即引（零重复取证、零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）：e0333 全档（EV6 §3 §7/消费注记九 G1–G5 已落面）＋e0333h 两摘要＋E-0255（FUN_6f771125 沿留源＝cookie 翻案承载）＋E-0300（恒等阵）＋e0244（槽10 基座）＋产品现承载 R140/R142/R156/R170/R175。
- 二进制身份核＝War3.exe 487622df…／Game.dll e04d1716…（testdata 基准语料逐跑断言源，本窗未启动）。

## 实现范围（H1–H6 逐件）

- **H1**＝`game_hud/frame_slot14.rs`：`dispatch_single_plan` 修面（38 条全解码定谳）——新增 `mask_gate_open`（钮态位全在兴趣掩码内才派发）；捕获通知三重门（F90==0 ∧ 钮态≠0 ∧ F8C≠0 ⇒ F8C slot7(1)）；通知后 F90 重读参与目标选择（`focus_priority_post` 显式输入）；目标序修为 **F80>F90>F8C**（W8 沿留「参与序」闭合，旧读法 F90>F80 翻正）；三帧全空无派发；恒返 1。
- **H2**＝同文件：树走查触发语境常量段（TRIGGER_SLOT_BODY_VA=FUN_6f0ba100 52 条/序言 56 8b f1/52 虚表共享、两门站、4 位层循环站、登记体唯一调用站 0x6f0ba158、尾槽 slot11、0x6f0ba0f0 thunk→slot26、登记体 0x94 门/池 0x6f04d150/失效旗 0x204/0x168 门/实参站）＋`tree_walk` 触发域注记（帧更新槽非事件泵）＝定谳承载。
- **H3**＝`game_hud/panel_ctrl.rs`：selector−2 界面（SELECTOR_LOAD/SUB/BOUND 站＋arm_value_for_selector 全表闭合——直方图 {3:251,1:2,0:1,2:1} 非 3 值恰钉位四枚＝全表机械闭合）；LOOKUP_TABLE_RANGE 修 255B（0x6f366850..0x6f36694E 含末字节 0x02）＋TABLE_LAST_BYTE＋LOOKUP_HISTOGRAM；四臂语义常量（cls0 点查 FUN_6f2760d0/cls1 域查 FUN_6f2762b0＋失败路两分支枚举 Cls1FailRoute（0xdd 置旗落穿 cls0 重试／selector==4 缺省）/cls2 两段 FUN_6f276210+6f276170（门 ∉{0,0x57}）/cls3 无查询直释放 0x6fbe64dc）＋臂头尾计数包裹（FUN_6f359d40/6f358930＝CGameUI+0x288 ±1，FUN_6f34f3a0 取用）＋成功路（队列按旗 0x6fbe64bc/649c、24B SpriteHitWar3、FUN_6f363400 入队、环回 0x6f366160）＋结果装配补站（0x6f366812/0x6f366817 cmovne、entry 写站 0x6f366823）。
- **H4**＝`game_hud/minimap/draw.rs`：早退面拆分＝`EARLY_EXIT_FUNCTIONAL_CALLS`（门清＋恒等阵恰 2 功能项）＋cookie 核段（COOKIE_GLOBAL 0x6fb6a774/值 0xbb40e64e/四条全解码 COOKIE_CHECK_BODY/慢路 0x6f771c63 int 0x29/调用站 17320 编译器级/形例站 0x6f01a237）＝FUN_6f771125 非管线步骤定谳承载（E-0255「Draw 尾段」翻案）；emu S2/S3/S4 observed 三项序列常量维持。
- **H5**＝同文件：点管线承载＝ACCUM_SITES 恰 2（pass1 0x6f3a38e5/pass2 0x6f3a39fb）＋点暂存站 0x6f3a3868/0x6f3a3991＋装配站（pass1 五站/pass2 两站在档钉）＋基矩阵区初装三站＋M(+0x750) 读站三（M_PING_OFF 同槽单源）＋`assemble_point_block`（首 12 dword＝基矩阵区 48B movdqu 装载域逐 dword；尾 4 dword＝栈残留域显式输入）＋`point_pipeline`（pass_filter 日志逐点＝状态块重装配→ACCUM 累加，每站 fresh 块形）。
- **H6**＝`game_hud/frame_chain.rs`：DEFAULT_TABLE_EMPTY_VA 更名 DEFAULT_TABLE_FINDER1_VA（非全零修）＋FINDER1_DEFAULT_TABLE_NONZERO 六条已钉（[01]/[03..07]，[06][07] 与装载体条目表 [00][01] 同目）＋DEFAULT_LOADER_ENTRIES 21 条目表＋DEFAULT_LOADER_CTORS 21→ctor 表（[00]=[13]/[02]=[03] 共用）＋entry[0] thunk（0x6f08edd4→0x6f0a9560）＋SIZE_PRIMITIVE_VAS＋DEFAULT_LOADER_NO_ANCHOR_NOTE＝无锚语义负结论注记；「顶中居中」机制面注记全线收窄＝装载体外（父挂接/走查域）。
- 套件＝`tests/battle_hud_e0333h.rs` 扩展：旧 G1 行为向量按修面签名更新＋新六测 `ev8_identity_pins`/`h1_gate_and_capture`/`h2_trigger_chain_pins`/`h3_selector_table_and_four_arms`/`h4_cookie_annotation`/`h5_point_pipeline`/`h6_loader_negative_conclusion`（e0333i 摘要站钉逐行机械解析＋行为向量；摘要 sha256 身份钉）。
- 本窗文件面＝game_hud/{frame_slot14,panel_ctrl,frame_chain,minimap/draw}.rs＋battle_hud_e0333h.rs＋账目四共享文档。他窗在途件（TIMER-W4 timers/tick 测试三件、menuflow/rustfmt 扫尾十余件、Q8B-W3 save 面）零触碰零卷入。

## 未决项（沿留，移交后续窗）

- 捕获通知体对 F90 的改写值（运行期＝显式输入，产品宿主供给）；FUN_6f0b8580 层循环体逐式；FUN_6f0ba100 的 52 张宿主虚表逐类身份与槽位号（EV8 沿留维持）。
- cls1 臂失败谓词全形（两分支条件显式输入，谓词本体＝沿留）；G4 逐式深体（四查询体逐式＝臂级已闭，逐式沿留维持）。
- 基矩阵区头段装载源逐站（[ebp-0x1a0..] 区内容＝显式输入域，EV8 沿留注记维持）。
- K18 勘误候选（EV7 §6/§7 原文）＝归归属窗裁决，本窗零触碰 EV7 原文。

## 验证结果（主目录共享 target 定向实跑）

- `cargo test --workspace --test battle_hud_e0333h`＝**21 passed / 0 failed EXIT=0**（18 旧测含修面更新＋6 新测；首跑 18/3 红自纠三则＝h1 门开判定位算错〔bit8⊂掩码位 8＝门开为真〕、h5 逐点重装配语义〔每站 fresh 块 acc 基＝region 尾 3 浮〕、h6「同目」对象＝装载体条目表非 ctor 表〔补 DEFAULT_LOADER_ENTRIES 后全对拍〕，实录见上）；rustfmt 后复跑仍 21/21 EXIT=0。
- 同域回归＝`cargo test --workspace --test battle_hud_e0333{,b,b_pins,c,d,e,f,g}`＝**8 套件 122 测全绿 EXIT=0**（28+12+0+16+18+15+12+21）；首跑 LNK1104 一次（共享 target 并发），`--no-run` 预热后复跑即绿＝收敛配方沿守。
- rustfmt 五触及件幂等，行尾 LF 全保持（git ls-files --eol 复核 i/lf w/lf×5）。
- `cargo check -p war3 --all-targets` EXIT=101＝**他窗在途件挡**（crate::netsession KEY_SAVE_COMPLETE/FN_SAVE_COMPLETE 缺失＋tmp_sp_leftpanel_probe `assemble` private＝Q8B-W3 save 面与探针件，均非本窗文件；按多窗纪律不代修）：本窗触及面经定向套件（lib 非测试面＋本套件＋同域 8 套件）构建与运行全绿承载，--all-targets 复核待他窗收口后由收班窗统一补跑。
- **全量未跑（多窗口令 2026-12-05）**；fontraster 门内套件未触及（零 font 域改动）；lib 单测（cfg(test)）同样被上述他窗在途件挡，未跑。

## 号位史

开工（任务书基=cd425e6c 末节 R179）初认 R180；班中 BLIGHT-EV5（92f154f8＋f60a0b63）先落保号 R180（开工 grep TRACKS/台账即见 R180 已落＝让号干净），本窗实取 **R181**；blob 构造前重读 HEAD 末节核定（唯一闸）。

## 时限注记

本班 11:00 停止令（用户令）：六件契约全量落码＋套件＋同域回归在时限压力下全数闭合，账目紧随收尾；开工读档与落码逾 11:00 约 20 分（11:00 时点六件码面已就绪、验证进行中），收尾未中断未挂起，如实登记。

## 追记（提交后逐行核捕获＝blob 竞速盲区第八例）

f4f78e7d 的 TRACKS 段构造锚取「P2  ⓪ R180 BLIGHT-EV5」整段替换，P2 相位前缀随段右移（行头错形「⓪ R181 …）；P2  ⓪ R180」）；R180/R179/R178/R177 段文本保位逐字节零触碰、台账/EVIDENCE 零波及。勘正提交＝现 HEAD 基重放仅移 P2 回行首（净 0 B、CR 守恒 1=1）；教训＝段锚含相位前缀时替换串须拆出 P2 保位。
