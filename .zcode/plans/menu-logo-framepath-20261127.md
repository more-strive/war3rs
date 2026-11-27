# 菜单线·取证（L1）：Logo 可见绘制路径复核——帧树域——任务记录

日期：2026-11-27。窗口：L1 窗（菜单线·纯取证；任务书＝`.zcode/plans/parallel-development-prompts-20261127.md`「L1」段）。
零 `crates/` 触碰、零 REA job、零 War3.exe 启动/attach、零视觉判读、不改参数不重打预览包。

## 目标

复核主菜单 Logo 的可见绘制路径（现行说法＝帧矩形静态退化、帧路径不可见，只能来自 CSpawn 0x3c 带条目位姿基，而带在菜单相位为空）：

- **Q1** `+0x108` 这道门：谁创建；背景/角层与 Logo 帧分别由谁创建；写方全集与适用条件。
- **Q2** 尺寸因子 `+0x58/+0x5c` 写方；Logo 无 Width/Height 时是否有站给尺寸（autosize）。
- **Q3** 若帧路径可画出 Logo：帧矩形怎么来＋`FUN_6f190000` 正交支视口＋模型顶点在 UI 域的落位，定稿「Logo 落屏落码契约」；Q4 否则只写运行期读点配方。

## 开工核对

- 公共纪律：读项目记忆 `war3rs-window-common-prompt` 并照做；按轨道路由读 `INDEX-menu.md` 与零桥/执行台/手抄公式对拍/原始文本形态/工具链/UTF-8 输出六条记忆。
- `git status`（开工时）：他窗在途 5 个未提交文档改动（`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/PROJECT.md`、`README.md`、`.zcode/plans/menu-parity-ledger.md`）与两份未跟踪派工文档——**不碰、不提交**。开工 HEAD=`2c9644ca`；会话内他窗续提四刀（`53066fe6` 为落档前 HEAD）。
- 基准身份：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（探针逐跑断言）；War3.exe `487622df…e5e0f2`。
- REA 桥未预热（任务书：桥冷走零桥 capstone；不切目标、不动队列）。`python -I evidence/parsers/uc_emu32.py <Game.dll> --selftest` ⇒ 10/10 PASS（探针内再跑一次同绿）。
- 纪律补记：任务记录与认领块本应开工即建；本窗直到探针跑绿后才落笔（先探索后登记），属流程瑕疵，已在此如实记录。

## 证据 ID / 资源 / REA 依赖

- **E-0297**：本窗主承接档——增补注记六（事实㉓–㉙＋「Logo 落屏落码契约」12 条＋勘误 6 条＋消费侧勘正候选 5 条＋未决 7 条）。勘误对象＝事实⑩「帧路死透定谳」、未决⑤ 终态「平移值=运行期观察面」、增补事实⑲、注记·运行期观察事实①的「归帧树域复核」。
- **E-0295**：增补注记九——未决①②销案、开发解锁判定 4 翻案、事实①③④勘正与⑤⑥⑩补证。
- 只读引用（不改他档）：E-0293②、E-0140①②、E-0143、E-0222（锚点求值/六求值器/锚位模板，探针 S20–S22 逐值互证）、E-0097（锚位槽序）、E-0268（设备槽 18/19/20 与 ctx 矩阵域）、E-0166（槽 55 Logo 站、`MainMenuLogo_V%d`）、E-0052（CSpriteFrame ctor/vtable）、E-0190②（`DAT_6fbe55a8`＝`-loadfile` 暂存）、E-0059/E-0244（`+0x108` 旧命名「命中区对象」——本窗勘正）。
- 查库先行（零重投）：上述各档的 Ghidra 伪码/摘要在库；本窗新取证、在库为零的地址走零桥 capstone 直读——正交支 `FUN_6f0a27a0`、CSpriteFrame 布局次表 `0x6f95a994` 槽 6/7 覆写体 `FUN_6f0a3320/6f0a3260`、槽 46/47 基体 `FUN_6f0a20f0/6f0a1f80`、槽 9 视口调用序与槽 11 实参序、相机附着体 `FUN_6f0956b0`、失效环泵 `FUN_6f0bd6b0/6f0bd280/6f0bd240`、哨兵初始化桩 `0x6f002f30`、设备 vtable `0x6f95d960` 槽 `0x4c/0x50`。**零 REA job。**
- 资源（`testdata/WarcraftIIIFrozenThrone/`，MPQ 生效链 War3Patch>War3xLocal>War3x>war3，经 `probe_e0166_bind55.read_effective`）：
  `UI\FrameDef\Glue\MainMenu.fdf`（War3xLocal.mpq 20075B sha256 `aad3950a…0f65`）、`UI\FrameDef\Glue\CampaignMenu.fdf`（War3xLocal.mpq 3040B sha256 `64466afb…9334`）、
  `UI\Glues\MainMenu\WarCraftIIILogo\WarCraftIIILogo.mdx`（war3.mpq 1820B sha256 `97f40078…cde9`）、`…\WarCraftIIILogo_exp\WarCraftIIILogo_exp.mdx`（War3x.mpq 1820B sha256 `578245c6…7800`）、
  `ReplaceableTextures\WorldEditUI\WarcraftIIIFTLogo.blp`（War3Patch.mpq 350706B sha256 `cddca11c…0727`）。

## 进度日志

### 1. 零桥直读（结构面）

- `+0x108`＝布局子对象（frame+0xb4）的 +0x54 有效标志；写方 6 站；槽 9 的 A/B 换入以 flags2 bit0 为门；CSpriteFrame 次表槽 6/7 覆写＝内容包围盒回退；
  内容安装尾调槽 57 入环；正交支 `FUN_6f0a27a0` 原点对＝本帧布局左下角；`FUN_6f190000→FUN_6f0d30f0`＝glOrtho(左,右,下,上,−500,+500)（E-0295⑤ 原式无误）。
- 负结论「FDF 帧 flags2 bit0 不置位」双通道：帧带 [0x6f090000,0x6f0d0000) 内立即数置位站恰 4 处（CScrollFrame/CScreenFrame 构造体），寄存器形经定值链或入 bit0 的恰 1 处（相机附着体 `FUN_6f0956b0`，门 [精灵+0x98]），其余为 flags3｜常量 bit1/bit6、死码或非帧对象。

### 2. 执行台（`evidence/parsers/probe_e0297_logo_framepath.py` 61/61）

- 通道：unicorn 跑真实构造体→真实 SetAllPoints/SetPoint→真实内容安装→真实失效环泵→真实槽 9 绘制链至 `FUN_6f12f0a0` 根基截取；设备挂真实 vtable、OPENGL32 导入实参捕获；
  独立式＝Python 浮点式（矩形/视图平移/复合矩阵/顶点像素）。每条读 asm 手写的式子都对拍后才入档。
- 首轮探索性执行台的错读（已在会话中向用户更正）：先按「视口＝本帧矩形」前提读出「Logo 只见右上四分之一」；重读槽 46/47（门＝flags2 bit0，FDF 帧不置位）后前提作废，
  执行台对照（bit0 强制置位才收窄到 [130,528,223,72]）确认原版走全屏支。
- 探针调试中修掉的自身错误（引擎读数未改钉值转绿）：OPENGL32 导入是 stdcall（桩须按实参个数清栈）；`or` 立即数编码是 `/1`（首版按 `/7`=cmp 扫出假阳性）；
  真实内容安装与 Draw 需要模型动画对象（`FUN_6f186fa0`／`FUN_6f183a30` 两个桩，头注如实列出）；CRT `_except1`／`_libm_sse2_sqrt_precise` 导入桩；GEOS 子块布局（[tag][n][n×elem]，extent 在 MATS 与 UVAS 之间）。
- 读数：主菜单 Logo 矩形 {0.5285, 0.13, 0.6, 0.35355}；视图平移 (−0.27, 0.2285, 0)；glViewport/glScissor 全屏；四顶点 x∈[17.91, 241.46]、距顶 y∈[18.20, 129.70]；NDC 全在 [−1,1]；剔除门=1。战役屏同机制第二样本。

### 3. 落档

- `e0297.md` 增补注记六、`e0295.md` 增补注记九、`docs/EVIDENCE.md` E-0295/E-0297 增补 token、菜单台账第 60 节、`docs/TRACKS.md` 两句、本记录。
- 共享档全带他窗在途改动 ⇒ 提交一律「HEAD blob＋本窗增量」构造（`window_stage.py commit 路径=blob文件`）：`e0297.md`（HEAD 混合行尾，尾节 LF）、`e0295.md`（HEAD 纯 CRLF）、台账（HEAD LF）。

## 未决项

见 `docs/evidence/e0297.md` 增补注记六「未决」1–7：内容模型文件身份（`MainMenuLogo_V%d` 版本化名解析）；基档贴图 `Textures\WarcraftIII-logo-alpha.blp` 本件 MPQ 解压失败；精灵 +0x98 置位条件；槽 55 实参 param_3；非 4:3 宽高比 UI 域换算；帧带外写站；Title 屏徽标是否同帧路。
消费侧勘正候选（未改，归归属窗）：`crates/war3/src/fdf/layout.rs` 头注、`menuflow/runtime.rs` 跳过理由、`glue/builders.rs` 注释、`evidence/harness/menu-acceptance-20261119.md` 行 6／真机项 5、`docs/P0_EVIDENCE_GAPS.md` E-0297 行、E-0166 两处措辞；`docs/TRACKS.md` TR-GLUE 前沿行②「可与 E-0297⑤ 合并一次执行」（E-0270 运行期带值观察）——⑤ 销案后为陈旧交叉引用，归 E-0270 归属窗。

## 实现范围

无行为代码。新增 `evidence/parsers/probe_e0297_logo_framepath.py`（sha256 `50beb8a104c7b3c2f0e15c282bf346129eb98c7cbb88159a0af672a4051d378f`）与摘要 `evidence/summaries/e0297-logo-framepath.txt`（sha256 `283a822476ee854fe13689744803c0dccb37f9b08bd59e480072684dfccc2de3`）。

## 验证结果

- 探针：61/61，连续两次运行摘要同 sha256 `283a8224…2de3`（`python -I evidence/parsers/probe_e0297_logo_framepath.py testdata/WarcraftIIIFrozenThrone/Game.dll testdata/WarcraftIIIFrozenThrone <摘要路径>`）。
- `cargo test --workspace --test evidence_index_format`（主目录；工作树 `docs/EVIDENCE.md` 含本窗两行增补 token）→ `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`，EXIT=0（表结构／标题状态日期／行序／开发增补单段上限／链接五项全绿）。
- 零行为代码不跑全量（聚焦口径）。
- 环境注：本会话 shell 继承的是旧工具链环境变量（`CARGO_HOME`/`RUSTUP_HOME` 仍指带点旧目录），测试命令显式带 `CARGO_HOME=D:\c-migrated\cargo RUSTUP_HOME=D:\c-migrated\rustup PATH=/d/c-migrated/cargo/bin:…`；`war3` lib 的 13 条告警为既有存量，非本窗引入（零 `crates/` 触碰）。

## 提交清单

主刀提交哈希由收尾补记回填（本记录随主刀入库，哈希不可内嵌于自身）。刀面 8 文件：`evidence/parsers/probe_e0297_logo_framepath.py`、`evidence/summaries/e0297-logo-framepath.txt`、`docs/evidence/e0297.md`、`docs/evidence/e0295.md`、`.zcode/plans/menu-parity-ledger.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、本记录。

## 坑实录

- OPENGL32 导入（glViewport/glScissor/glDepthRange/glMatrixMode/glLoadMatrixf）在调用站无 `add esp` ⇒ stdcall，桩必须按实参个数清栈（返回 `(n, 0)`），否则后续 `ret` 弹到地址 0。
- `or r/m32, imm8` 的 ModRM reg 字段是 `/1`（`0x48|rm`），不是 `/7`；首版字节型扫描按 `/7` 扫出的是 `cmp` 假阳性，且 `take()` 必须核助记符。
- 字节型通道的「≥2 锚点一致」在数据区/跳转表区不成立为真值（同相位的线性流互相印证）——负结论只在帧子系统带内断言，带外只报数。
- 真实内容安装 `FUN_6f0a3a10` 的精灵侧标志初始化、真实 Draw 的序列初始化都要模型动画对象（`FUN_6f12fa70` 在 `[model+0x98]==0` 时走 Storm #465 致命支）——合成模型只给 CModelData 界时这两处以桩代行并在头注列出。
- CRT `_except1`（浮点转整型的「非精确」异常处理）只在像素值非整数时才被调到——对照场景（528.5）才暴露，首场景（0/800/600）全整数掩盖了它。
- 32 位 unicorn 设 FS 段：`UC_X86_REG_FS_BASE` 写入是空操作，要走 GDT（`UC_X86_REG_GDTR=(0, base, limit, 0)`＋段选择子）。
- 长文本一律编辑工具写片段文件再脚本拼接；bash heredoc 内 `\\x00`/`\\n` 被转义（本轮把 NUL 字节写进了探针一次）。
- 共享档行尾三态（`git ls-files --eol`）：`e0297.md` i/mixed、`e0295.md` i/crlf、台账 i/lf w/crlf、EVIDENCE/TRACKS i/lf——blob 一律自 `git show HEAD:` 字节级追加/替换。

## 收尾补记

- **提交清单**：主刀 `dc3013ba`（父 `53066fe6`；8 文件 1279+/4−；`window_stage.py commit`＝临时 index＋CAS，五个共享档走 `PATH=BLOBFILE`）。收尾补记＝本节所在提交（哈希自见 `git log`）。
- **推送**：经直连推送（`git -c http.proxy= -c https.proxy=`，不改配置）——全局代理路对 GitHub 报 `TLS … unexpected eof`；`53066fe6..dc3013ba` 快进，`ls-remote` 回读远端＝本地 HEAD。
- **提交后回读**：files changed=8；五档 HEAD blob 与构造件逐字节相同；行尾字节形不变（`e0297.md` CR 355→355、`e0295.md` 纯 CRLF 328→341、台账／EVIDENCE／TRACKS 零 CR）；`git diff 父..HEAD --numstat`＝三档纯追加、EVIDENCE／TRACKS 各 +2/−2。
- **共享文件面**：他窗在途改动零卷入（`docs/EVIDENCE.md` 状态段 1 行、`docs/TRACKS.md` 4 行、台账第 58 节 1 条目测回执 bullet、`README.md`、`docs/PROJECT.md`、未跟踪派工档与 e0303 探针/摘要）——提交前后 `git status --porcelain` 原样；哨兵提交前 clean，共享 index 已由提交工具同步到新 HEAD。
- **`.local` 清理**：`.local/l1-logo-framepath/`（探索脚本、转储、blob 构造件、测试日志）全目录删除——均可由探针与 `git show` 再生成，测试结论已录本记录；`.git/l1-commitmsg-r60.txt` 用毕删除。
- **记忆指针**：新建 `war3rs-menu-l1-logo-framepath-20261127.md`（指针行在 `INDEX-menu.md`「菜单像素面·取证轮次与窗口呈现」小节最前，计数 21→22）；`war3rs-menu-logo-waived-20261120.md` 补注（用户 11-20 的 Logo 豁免未撤回，技术前提已变）；`war3rs-unicorn-exec-channel.md` 补 ⑦（GDT/FS、OPENGL32 stdcall 桩、`or` 编码 /1、两个需模型动画对象的替身）。未动 `MEMORY.md`。
