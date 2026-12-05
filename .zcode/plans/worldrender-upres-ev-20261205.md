# UPRES-EV 任务记录（2026-12-05）

- **窗口身份**：UPRES-EV 纯取证窗（世界渲染线，对局单位呈现深层取证班；零 `crates/` 行为码、零 REA job、零 `War3.exe` 启动/attach；零桥 capstone＋`uc_emu32`）。任务书＝`.zcode/plans/parallel-development-prompts-20261205c.md`「第十二批」〈UPRES-EV〉。
- **开工基线**：
  - 开工 `HEAD` = `94438d9a`（领先 origin/main `4b94aef2` 11 笔未推送，与派工档快照一致）；工作树未跟踪件＝三份派工档＋M-TEXT-EV 在途三件（e0334）＋缺陷窗临时件 `zz_tmp_caret_probe.rs`（全部他窗，未碰）。
  - `git log -3 --oneline` 开工已跑；AGENTS.md 用户令段已重读（「多窗口开发不要全量跑」2026-12-05 令在库 `07ec75a9`，本窗零 `crates/` 触碰、只跑 `evidence_index_format`）。
  - 目标二进制实测 sha256：`testdata/WarcraftIIIFrozenThrone/Game.dll` = `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（吻合）。
  - `python -I evidence/parsers/uc_emu32.py testdata/WarcraftIIIFrozenThrone/Game.dll --selftest`：`-- 自检 10/10 PASS`。
  - `python -I scripts/window_stage.py sentinel --fix`：clean。
  - 本机替代句已照办：公共纪律以 AGENTS.md／docs/COLLABORATION.md／evidence/README.md／docs/EVIDENCE.md「登记格式」为准；本机记忆已读（parallel-window-coordination-gotchas／shared-doc-blob-eol-window-stage-trap／war3rs-window-m-test-race-traps／python-heredoc-edit-gotchas／reread-agents-orders-land-mid-session／brief-verify-list-item-by-item／isolated-tree-verify-traps／subagent-negative-claim-recheck-recipe／uc-emu32-stub-argc-ret-n-x87-st0／corpus-mpq-baseline-testdata-explode／vtable-hunt-rtti-chain-recipe／zero-bridge-pe-mapping-e8scan-recipe／blp-jpeg4-channel-order-e0305-20261129）。
  - 工场：`.local/upres-ev-20261205/`（探索辅助件、子代理转储、blob 构造脚本，不入库）。
- **主目标**：`docs/evidence/e0264.md` 未决①–⑩：
  ①世界血条发射体（分段着色/受击暂显/显示条件；入口 FUN_6f368e90/FUN_6f36c240 两读站下游、每帧单位回调 FUN_6f6512b0 链门式、vt+0xec FUN_6f668670 语义、[0x6fb593f4] 运行期写方、healthbars 二级间接 8 站）＝与 E-0333 未决①②③同一洞；
  ②半径乘链 ECX 展开（FUN_6f635d00）；③GEOA 顶点色施加体（E-0235 未决16 域）；④玩家→TeamColor 索引解析站；⑤vt+0x8c 态值帧域映射（FUN_6f6a0b10 体）；⑥死亡期双属性清零语义（+0xb0/+0xd4）；⑦unit+0x2d0 叠层业务语义；⑧CSelectionCircleTokenizer vtable 反索与 SelectionCircle 39 站逐站语义（E-0262 未决⑦后半）；⑨Size%02d/Texture%02d Profile 源文件；⑩per-单位影名变体选择域。
- **次目标**（主目标全闭后才取，取不完如实留）：E-0254 未决①–⑥。
- **红线**：读 asm 得出的式子一律 `uc_emu32` 真字节对拍后入档；负结论两通道（字节级调用站扫描＋执行台）并留脚本；子代理负结论主窗复核后才入档（零读者→指针污点扫描、不可达→push 回调指针形引用）；E-0333 线索级静态读数须本班自行对拍才可升契约；运行期读数只写配方不执行；零 crates/、零 War3.exe、零 REA job。

## 进展（随刀滚动追加）

全部落在 `docs/evidence/e0264.md`「增补：UPRES-EV 取证窗对未决①②④⑤⑥⑦⑧⑨⑩的收窄」节（15 行）与 `docs/evidence/e0333.md` 文末「未决①②③ 收窄指针注记」（4 行）。要点：

- **定谳六项**（全部带执行台或静态钉断言）：②选圈半径＝f32((GEAR·外观定义'scaleFactor'.+0x54)×2)（miss 支 fld1，23 例逐位）；⑤vt+0x8c 槽位勘误（FUN_653150 实占 +0x88，真设体 FUN_67bb90＝`[unit+0x2e0]=态值`＋FUN_6f6a0ae0 通知；FUN_6f6a0b10 调用序全式）；⑥+0xb0/+0xd4 双体翻案＝**属性提供者发布体**（死亡位只退订、法力上限>0 门），非清零；⑦unit+0x2d0＝**UberSplat 叠层句柄**（'uberSplat' 节点+0x48 门→FUN_666d50→FUN_76d8d0）；④玩家→TeamColor 索引＝`[槽记录+0x264] mod [0x6fbe6184]`＋FUN_31f0d0 观察关系四色域→FUN_339390 双纹理槽；⑩影名变体＝外观定义 'shadow' 节点+0x4c。
- **⑧闭半**：Tokenizer vt=0x6f98a548（单槽 dtor FUN_6f31e790）；SelectionCircle 串全镜像 45 站/31 宿主（E-0262「39 站」口径差注记）；逐站语义沿留。**⑨半闭**：分档链全式（NumSizes/Size%02d/Texture%s%02d/Dotted；Profile 管理器 [0x6fbed44c]；E-0095 原语对读）；盘上源文件身份沿留。
- **①改判＋未定位维持**：E-0333 的 FUN_6512b0/650fd0 线索**改判为仇恨/CallForHelp 叠加域**（CallForHelp/CreepCallForHelp 常量实参、键 0xd01b3 布防监视、0.6f=低血阈值缺省可被 FLTB buff 覆盖）；[0x6fb593f4] 全像 12 站零写方（两通道）；叠加回调家族（FUN_661060 124 站/113 宿主）血条谓词族 FUN_5f3680/FUN_5e61b0/FUN_5e3e10＋处理器表 0x6fa0ab38/0x6fa0b338；healthbars 读站下游＝闪选圈＋发布链（非血条绘制）；SetImageColor native 薄壳锚 0x6f1ef24d。**屏上 quad 发射体仍未定位**（新候选=处理器表两态类绘制臂＋CImage 域）。
- **③未定位维持**：走查缓存宿主 FUN_748610 排除；候选=FUN_749a00/FUN_749c10 内层与材质层带。
- **E-0332 勘误候选句、R100/R102 消费注记与取证节原文：未动**（纪律沿守）。零新 E-ID（预占 E-0336 未用）。

## 验证与账目（收班时落）

- **探针**：`evidence/parsers/probe_e0264b_static.py` 56/56（摘要 `evidence/summaries/e0264b-static.txt` sha256 `b0464bdc136ecf5725a40bf44791f03da7ca24cebc0ed14654df76474d33a92d`）；`evidence/parsers/probe_e0264b_emu.py` 8/8（摘要 `e0264b-emu.txt` sha256 `2043292d00a01a110a0248aa2b883ed40d10e540092ed48161b66c413f9bdb27`）；两件均 `--write` 双跑同哈希、`--check` 逐字节一致。
- **验证口径（聚焦，如实）**：`cargo test -p war3 --test evidence_index_format`＝**5 passed / 0 failed**；**全量未跑（多窗口令）**——本窗零 `crates/` 触碰、零 War3.exe、零 REA job。
- **坑实录（本窗自纠，归档防复发）**：①替身桩 DD 05=fld **m64** 笔误（读 4B f32+4B 零＝denormal→f32 全零假象，正确 D9 05=fld m32）；②unicorn 本构建 x87 fstp 跨函数钩子后与栈指针失配（ST0 reg 与 FP[TOP] 组可读、模拟内 fstp 存错槽——在册 uc_emu32 坑②的同源扩展）；③包装器 esp 贴代码块——被调方 `fstp [ebp-4]` 写坏包装器自己的 fstp 操作数（esp 须挪真栈区）；④unicorn TB 缓存不随 mem_write 失效——逐例重写 wrap blob＋换 scratch 会执行旧指令流（包装器/捕获槽只建一次）；⑤ FUN_6f6a0b10 链的 FUN_33def0=ret 0x18「废实参」形（真实调用方压 6 参，本调用压 1——替身 argc 须按实际压参计）。⑥ `E-0335` 已被 INPUT-EV 先落（3b159791），本窗全为既有面收窄、预占 E-0336 未用。
- **账目落点**：e0264.md 增补节＋e0333.md 指针注记＋EVIDENCE.md E-0264/E-0333 两行增补 token（blob 自 HEAD 重建、排除他窗在途 E-0229 行）＋TRACKS.md 三处（台账末节索引世界渲染行 w44 第⑲轮、TR-RENDER/TR-ASSET 前沿句；blob 同法重建、排除他窗在途 TR-BATTLE「可写刀：E-0287」行）＋世界渲染台账 w44 第⑲轮节＋本任务记录。提交=window_stage commit --base（提交时 HEAD=3b159791），files changed=10 回读核对无他窗件。
- **收班核对**：提交后 `git show HEAD:docs/EVIDENCE.md` 含 UPRES-EV 两 token、`HEAD:docs/TRACKS.md` 含 w44 第⑲轮/w44⑲；剩余工作树 diff 仅他窗 E-0229 行（未卷入、未覆盖）。
