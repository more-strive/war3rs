# 任务记录：HEROMISC-W2 战役域沿留②消费裁决（2026-12-09）

裁决窗（纯消费：零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 `crates/` 触碰）。
台账轮次：对局台账 **R206**（开窗 `HEAD=50d1b728`，末节 R205＝HEROMISC-W）。任务书示号 R207 是「R206 已被占则顺延」
的预号——开工实读台账末节 R205、全库零 R206/R207 字样，按先落保号取 R206（提交前重读末节核定）。

## 目标

裁决并消费 `docs/evidence/e0308.md` 消费注记三沿留②——「战役域 `war3campaignMisc.txt` 未消费（范围限普通地图）」：
核对原版战役域挂载的**产品可达性**与**证据闭合度**；可达且供给面可扩＝先写证据契约与验收输入/预期再落码；
产品流不可达或证据不闭合＝裁决不落，只在 e0308.md 追加裁决注记（纯文档收班）。禁止为落码而落码。

## 证据 ID 与依赖

- **E-0308 Q2/H2**（`docs/evidence/e0308.md`、`evidence/summaries/e0308-hero-static.txt`）：常量来源与查询优先级
  ①地图覆盖→②③安装表；消费注记三（R205）沿留①–⑤，本窗对象＝沿留②。
- **E-0337 增补（MENU-E0337-EV2，R145）②**（`docs/evidence/e0337.md`、`evidence/summaries/e0337ev2-residues-static.txt`
  A 段）：挂载链 `FUN_6f68b6d0`→`FUN_6f02a5a0`→`FUN_6f022420` 域填充（+8=war3campaign/+4=war3map）→`FUN_6f0222d0`→
  `FUN_6f6d7d60` 实开「基名+Misc.txt」。raw `evidence/raw/out-20261209042657-e0337ev2a-misccustom-writer-tnle.json`
  （#04/#08/#10/#13/#14）、`out-20261209042956-e0337ev2c-writer-asm-e2v8.json`——本窗逐体复核伪码一致，零重复取证。
- **在库 raw·键级查询序**（本窗首记为文）：`out-20261209032613-e0337eva-leftovers-e03v.json`（#11 `FUN_6f022250`、
  #12 `FUN_6f022080`、#13 `FUN_6f0220f0`、#14/#17）、`out-20261209013406-e0337m-chat2-59la.json`（#00 `FUN_6f02a380`、
  #01 `FUN_6f02a420`）、`out-20261117092512-e0264-m-corpse-round2-06aa.json`（batch #02 含 `FUN_6f02a4b0`）、
  `out-20261209032907-e0337evb-leftovers2-z13d.json`（#02 `FUN_6f6d0c30`/#03 `FUN_6f6d5df0`/#07 `FUN_6f6cf080`）、
  `out-20261209033052-e0337evc-leftovers3-mt63.json`（#06 `FUN_6f18b190`）。
- **E-0026**（`docs/evidence/e0026.md`；raw `out-20261110061121-e26b-src2-qexh.json` #1 `FUN_6f1899f0`）：开档原语
  `FUN_6f18b1d0`＝纯尾调 `FUN_6f1899f0` 装载域选择。
- **E-0134 ⑤**：CustomSkin 域「this+4/this+8 两子域序查（优先域→回退域）」对合。
- **E-0212**（A3-10 嵌套开档战役支/地图支、A4-14 `FUN_6f048c10` 同形装载、未决⑨闭合段「Skirmish/BN/战役 param_3 分流序」；
  索引行增补列「未决②⑩=E-0229 续窗闭」）；**E-0123**（屏 7 Campaign 11 case 表，到 `FUN_6f2ce650` 场景装载一层）；
  **E-0322 C2**（产品 `glue/w3f.rs` 已转录 `FUN_6f6ec610→FUN_6f707130→FUN_6f706cb0`）；**E-0329**（屏 6→7 路由）。
- 语料读体：`evidence/parsers/probe_e0130_mpq_effective.Arch`（E-0130 独立第二实现，零桥）。

## 查库与产品面核对（裁决依据）

1. **产品战役流不可达**：
   - `crates/war3/src/game_session/load.rs` `LoadSession::run` 容器尾缀门：`Some(ContainerKind::W3n) => StartOutcome::Unsupported`；
     `--map` 与菜单 Play 两路同经此门（`crates/war3/src/bin/game_client/main.rs` 装载段：`LOAD-UNSUPPORTED`→`EXIT_MAP`）。
   - 菜单 Play 交接唯一写站＝Skirmish Play 块（`crates/war3/src/menuflow/runtime.rs`）；屏 6→7 战役路由
     （`menuflow/campaign.rs` `pump_sp_closure_screens`）只切屏不发 Play；`runtime_host.rs` 头注「战役 .w3n」＝结构化失败。
   - 回归锁：`crates/war3/tests/game_session_e0212.rs`、`game_host_chain_e0212_e0209.rs`（`.w3n → Unsupported`）。
   - 供给面现状：`script_bootstrap.rs` `load_hero_misc_texts`（基础档=EffectChain 生效链；覆盖档=`read_map_file` 地图档域）
     ＋`world_runtime/hero/xp.rs` `parse_misc_text(base, map_override)` 两层＋`hero_natives.rs` `install_hero_misc`。
2. **键级查询序（raw 在库）**：`FUN_6f02a380`〔int〕/`FUN_6f02a4b0`〔float〕/`FUN_6f02a420→FUN_6f0220f0`〔串〕——
   单例 `(＋4≠0 ∨ ＋8≠0) ∧ FUN_6f022250(节,键)≠0` 走域取值，否则回落基础配置（`FUN_6f18b1a0` 惰装节→`FUN_6f18aff0`/
   `FUN_6f18b070`）；`FUN_6f022250`＝先 `＋4≠0 ∧ FUN_6f6d5df0≠0` 后 `＋8≠0 ∧ FUN_6f6d5df0≠0`；`FUN_6f022080`（int）/
   `FUN_6f0220f0`（串）同序取值 ⇒ **地图域(＋4) → 战役域(＋8) → 基础配置**。float 域取值体 `FUN_6f0221d0` 伪码不在库。
3. **开档原语同形**：基础档（`FUN_6f02a5a0`：`FUN_6f18b1d0(doc,[0x6fb59308],0)`）与 ＋4/＋8 两域（`FUN_6f6d7d60`：
   `FUN_6f18b1d0(doc,path,0)`）同原语同参形；其 0 支 `FUN_6f048c10` 打开域＝E-0026 未决（未逐参反编译）。
4. **战役流证据空洞**：任务发射链（屏 7 任务→启动请求战役支→`.w3n` 嵌套开档→任务图装载→世界启动 `FUN_6f68b6d0`
   时文件链组成）库内无体级证据；`war3campaignMisc.txt` 在战役流下的取档真身与链位未钉。

## 语料读数（本地诊断，未入证据库——W2-④）

方法：读体＝`probe_e0130_mpq_effective.Arch`；按名哈希查（MISSING＝哈希未命中；ENTRY-HIT＝命中但 0x08 explode 本读体
不解码）；切片落仓外 `%TEMP%\heromisc_w2\`。脚本 `.local/battle-heromisc-w2/corpus_campaign_misc.py` v2
（sha256 `991dff084c96a907a463d0bc6f62c4378b971d6bf28b85afd3b764080e8605e7`），输出 `corpus-campaign-misc.v2.run{1,2}.txt`
**双跑同哈希** `8657383a8b406dbab75820f46b83ae02bf9a52174c84eb0c539205210f52c4f9`（SUMMARY_SHA256
`b35396d96efca937b554b7dd5a8b530727c6de134ac415e5c096e9864fa83749`）。

- 安装四档（sha256：War3Patch.mpq `873825f5…3b53f`／War3xLocal.mpq `973f32a6…f86e`／War3x.mpq `511889af…5da`／
  war3.mpq `0516a94a…799c`）：`war3campaignMisc.txt` **全 MISSING**；`war3mapMisc.txt` 作为独立文件**全 MISSING**；
  正控 `Units\MiscGame.txt`＝War3Patch.mpq PRESENT 6145B sha256 `2228cf869991d6ec…5bf`（E-0308 §4 钉值）、
  War3xLocal.mpq ENTRY-HIT（explode，生效链被键 8 覆盖）。
- `DemoCampaign.w3n`（War3x.mpq 档内唯一 `.w3n`；3,295,404B sha256 `c37e59f3bdf821e47e3337708a8f1afa2547bc24d959fdbd6ecf235a8afa976b`；
  HM3W／MPQ@0x200／block=31 exists=25）：`war3campaignMisc.txt` MISSING；正控 `war3campaign.w3f` PRESENT 303B
  sha256 `1c4f7e7024e3461fa46428cb9e281036ba23c789a91a065a13fd6dad22367727`。
- `Maps\Campaign\` 容器（War3Patch.mpq 56／war3.mpq 44）：`war3campaignMisc.txt` MISSING **100/100**。
- 磁盘 `DotA v6.83d.w3x`（8,230,219B sha256 `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c`）：
  `war3campaignMisc.txt` MISSING。
- ⇒ 基准语料内 `war3campaignMisc.txt` **零样本**（＋8 域对语料内一切对局恒空）。

**附带读数（＋4 地图域真档样本，R205 已落码面）**：
- `Maps\Campaign\OrcX02.w3x`、`OrcX02_02/03/05/06/07/08/09/10.w3x`、`OrcX03a.w3x`（10 图，War3Patch.mpq）档内
  `war3mapMisc.txt` 72B sha256 `4f5b191bae43c21ae215e3fd34ae65bc9f32d65c100c90fd8e9f253762ec7cbf`
  ＝`[Misc] MaxHeroLevel=15 / PawnItemRate=0.25 / HeroFactorXP=80,70,60,50`；
- `OrcX02_04.w3x` 72B sha256 `4824aa689e3ebdfd07c5aaca13fa73108f71e55a5e8a46a99929dd50350d9057`（同三键，键序
  `MaxHeroLevel/HeroFactorXP/PawnItemRate`）；
- `OrcX03b.w3x` 92B sha256 `fe8d9c43f050415ef36f28b9b7c417dea60be6724a3b45e6fb747edeb41ce124`（另含 `BoneDecayTime=43.0`）；
- `DotA v6.83d.w3x` 档内 `war3mapMisc.txt` 1758B sha256 `75d1a959a5ca1469df1531eb3837f1b5abc61f2fb031bcc4d61d7a3068a55ab8`
  （`MaxHeroLevel=25`／`MaxUnitLevel=25`／`NeedHeroXP` 24 值／`HeroFactorXP=100,100,100,100,100` 等）。
- 与消费注记三沿留④不冲突：沿留④指「覆盖档作为独立文件在安装 MPQ」，该形态仍零命中；上列是地图档域覆盖的真档样本。

## 裁决

**不落码；沿留②维持，改述为带触发条件的沿留。** 三条任一即不落，本窗三条全中：
1. 产品战役流不可达（`.w3n` 在装载单源门 `Unsupported`，菜单无战役 Play 发起站）；
2. 战役流证据不闭合（任务发射链与＋8 取档链无体级证据）；
3. 语料零真档样本（无真档验收向量，只能合成）。

触发条件（任一成立另开写码窗）：**T1** 战役流入产品（`.w3n` 会话支＋任务发射链）且链证据闭合；**T2** 出现＋8 域
非空的可达真档样本（如地图档自带 `war3campaignMisc.txt`）且开档原语 0 支打开域（E-0026 未决）钉死。
可扩形备案（非契约）：`parse_misc_text` 增战役层，覆盖序＝基础档→战役域→地图域（地图域最优先）。

## 实现范围

零行为码。文档四件：`docs/evidence/e0308.md`（认领块登记一行＋裁决注记一节）、`.zcode/plans/battle-parity-ledger.md`
（R206 节）、`docs/TRACKS.md`（TR-BATTLE 概览行链头 R206）、本任务记录。`docs/EVIDENCE.md` 不动（纯裁决无新消费边，
E-0308 行开发/增补列仍准确）。`docs/evidence/e0337.md`、`menuflow/**`、`crates/**` 零触碰。

## 未决项（本窗新登记，W2-①…⑤）

1. **W2-① 战役流取档链**（归战役面取证窗）：任务发射链→`.w3n` 嵌套开档→任务图装载→世界启动 `FUN_6f68b6d0` 时文件链
   组成；`war3campaignMisc.txt` 在战役流下的取档真身与链位。
2. **W2-② 查询链余洞**：float 域取值体 `FUN_6f0221d0` 伪码不在库；`FUN_6f022250/022080/0220f0` 两探测/取值调用的
   thiscall ECX 绑定（域文档＝`[+4]`/`[+8]` 槽所指对象）asm 级未钉（Ghidra cdecl 渲染隐藏 ECX；先后序由控制流钉死）。
3. **W2-③ 开档原语 0 支** `FUN_6f048c10` 打开域（E-0026 未决；＋4/＋8 共同上游，与沿留④同一空洞）。
4. **W2-④ 语料读数入证据库**：探针＋摘要登记（双跑同哈希）后方可作验收锚——本窗文件面不含 `evidence/`，读数留
   `.local/battle-heromisc-w2/`。
5. **W2-⑤ 真档验收样本交后续写码窗**（＋4 面）：OrcX 12 图＋DotA `war3mapMisc.txt`——本窗不落码不写套件。
6. **注释时效候选**（归 `game_session` 归属窗）：`game_session/load.rs`、`objdata_model.rs` 与两套件的拒因文本
   「E-0212 未决⑩未取证」已过时——E-0212 索引行增补列记「未决②⑩=E-0229 续窗闭（w3f 解析核 FUN_6f706cb0）」，
   raw `out-20261112082435-e0212f-mapopen-6amq.json`（batch 含 `FUN_6f6ec610`/`FUN_6f6f0e90`）、
   `out-20261112083348-e0212h-walkers-47qo.json`（batch 含 `FUN_6f707130`）在库，产品 `glue/w3f.rs` 已转录；
   `.w3n` 支未支持的真因＝会话/运行时承载缺位（战役流未实现），非证据未取。

## 验证结果

（主目录共享 target 定向实跑；全量未跑——多窗口令 2026-12-05。）

- `python -I scripts/window_stage.py sentinel --fix`：`SENTINEL: clean (index == HEAD tree)` EXIT=0。
- `cargo test --workspace --test evidence_index_format`：**5 passed; 0 failed**，EXIT=0（表结构连续／列内容标题 56·
  状态枚举·日期／行序 ID 升序／开发增补单段上限／链接格式与详情档在档，五测全 ok）。本窗 `docs/EVIDENCE.md` 零触碰，
  读数对当时主目录工作树形。
- `cargo check -p war3 --all-targets`：**EXIT=101**——`war3 (lib test)` 6 error，全在 `menuflow/lan.rs`
  （E0425/E0433 `ChatFaceHandles` 未定义 @782/@816；E0609 `chat_lines` 字段缺 @966/@977/@1542/@1865）；lib 本体零 error
  （28 warnings 既有基线）。**归属＝他窗 menu-chat 在途件**：班中 `git status` 现身 `crates/war3/src/menuflow/lan.rs`、
  `glue/mod.rs`、`font/{markup,misc_ui}.rs`（M）与 `glue/textarea.rs`、`glue/textarea/`（??）及数个证据档 M；核 HEAD：
  `git grep ChatFaceHandles HEAD -- crates/` 零命中（符号仅在途件内）、`chat_lines` 字段 HEAD `lan.rs:770` 自洽定义
  ⇒ 红读数来自在途编辑中状态，非 HEAD 自带、非本窗件。本窗零 `crates/` 触碰＝无可检 Rust 触及面；不代修他窗件
  （提交清单零 `crates/` 件）；提交态绿读数待他窗收口后主目录重跑。
- 语料诊断探针：双跑同哈希（见「语料读数」节），脚本 EXIT=0。
- 日志：`.local/battle-heromisc-w2/{sentinel-pre,test-evidence_index_format,check-war3-all-targets}.txt`。

## 账目

三共享档（e0308.md／对局台账／TRACKS.md）BLOBFILE 自提交时 HEAD 字节构造（`.local/battle-heromisc-w2/build_blobs.py`，
回读校验＝剥增量逐字节==HEAD、锚唯一）：e0308.md HEAD blob 纯 LF 65,230→74,127B（LF 470→557，零 CR；认领行插既有
认领块末、裁决注记尾追）；对局台账 HEAD blob 纯 LF 948,827→954,165B（LF 3,801→3,811，零 CR；R206 节尾追）；
TRACKS.md HEAD blob CRLF 379,091→379,888B（CR 262=262 守恒、LF 262 不变；TR-BATTLE 概览行单锚替换——链头插 R206、
原 `⓪ R205` 降为 `R205`）。任务记录为新文件。提交 `--base` 钉构造时 HEAD（防 blob 竞速盲区）；提交后核父、核清单、
核他窗行全保留。

他窗在途件（班中现身：menu-chat 系 `crates/war3/src/menuflow/{lan,assemble}.rs`、`glue/{mod,textarea}.rs`、
`glue/textarea/`、`font/{markup,misc_ui}.rs`；证据窗 `docs/EVIDENCE.md`、`docs/evidence/{e0300,e0325}.md` M 与四份
计划 ??）零触碰零卷入；本窗三共享档不在其 M 列（工作树==HEAD）。`docs/evidence/e0337.md`、`menuflow/**` 零触碰。
