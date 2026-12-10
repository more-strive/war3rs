# SPLAT-STRIP-W 世界渲染线纯消费写码窗（2026-12-10，台账 w44 第 58 轮）

## 目标

消费 E-0313 条带体绘制 callee 静态面（FHSTRIP-EV R217 提交 `0588e3bf` 交付②），把**闪电条带提交侧**从缺席口径（E13b/FHRES-W R216「产品不建模＝渲染提交边界」）按证据充分度推进到**提交骨架建模**：条带提交回调分派／[rec+0x48] 脏位回置／恒等基 A/B 装卸三面落码为 callable pass＋journal 观察面；证据未定谳站（分支迷宫/状态带 op 语义/顶点数学叶体/回调体业务）缺席登记不猜测。

## 对账结论（开工第一动作）

- **条带面未被消费确认**：
  - `docs/evidence/e0313.md` 增补（FHRES-EV R215）§B＝条带体归属定谳（FUN_6f87a9d0＝闪电记录条带渲染提交体＋FUN_6f87b100 管理器壳＋装配体两件；产品不建模）；消费注记十六（R216，`20d1a27d`）＝E13b 仅档面登记（`lightning.rs` 注释声明「条带提交体与管理器绘制壳属渲染提交侧——不建模、不接线」）；增补（FHSTRIP-EV R217）§B＝25 站有序序＋18 unique 谱（勘正+3）＋一跳分类＋GL 负结论带界，「世界渲染窗消费边界只登记」。
  - battle 台账 R216–R219：R216 纯注释窗、R217 纯取证窗、R218（BATTLE-CONTRACT-W）对账定谳零 crates 触碰、R219（WSIM-EV）＝E-0231 域（在途）——四轮均未消费条带面。
  - 世界渲染台账末节＝w44 第 57 轮 SPLAT-W5b（`0c7b8b20`）；全库 grep 零「第58轮」认领 ⇒ 本窗认领 **第 58 轮**。
  - 查库命中即引：E-0313（R215/R217 两增补）、E-0295 事实㉑（基 A/B wrapper 身份＋条带体四站恒等实参）、E-0254（GL_MODELVIEW 设备带）、E-0235 事实㊺.2（RIBB 设备带共享 callee 语义＝仅交叉引用注记，本窗不定谳条带体实参）、E-0011（OPENGL32 导入面＝GL 负结论对拍锚）、E-0322/E-0253（RNG 前序）、ribbon.rs 先例（`RibbonDeviceOp` 设备边界建模形态）。
- **开工实读**：HEAD=`d6fbd08e`；工作树他窗在途（glue/textarea 系＋menuflow＋frameui/editbox·text 两件＋menu_chat_scrollbar 系）零触碰零卷入；War3.exe `487622df`／Game.dll `e04d1716` 哈希核符；sentinel clean；本机零启动零 attach、零 REA job、零运行期探针、零视觉判读。

## 证据契约清单（站址/输入/预期机械摘自摘要；期望＝摘要登记读数非实现输出）

权威面＝`docs/evidence/e0313.md` 增补（FHRES-EV）§B＋增补（FHSTRIP-EV）§B＋契约增量表 E13c/E13d 行；验收向量＝`evidence/summaries/e0313n-fhstrip-ev-static.txt`（71/71，sha256 `8b13b2c8bfe58b57d7100426e30b670686114b819221de13121be6e6ae779a4d`）与 `evidence/summaries/e0313m-fhres-ev-static.txt`（102/102，sha256 `ff48de48c789eb81…`〔§2.4/2.5/2.6 结构钉来源〕）；模型来源＝探针 `evidence/parsers/probe_e0313n_fhstrip_ev_static.py`（sha256 `eb2668fb…f1be`）。

| # | 面 | 锚 | 预期（机械钉） |
|---|---|---|---|
| C1 | 条带体范围 | e0313m §2.1／FHRES-EV §B | [0x6f87a9d0, 0x6f87b0f9)＝1834 B；后继 0x6f87b1b0=AvgSegLen setter |
| C2 | 条带壳 FUN_6f87b100 | e0313m §2.3 转录＋FHSTRIP §A | [0x6f87b100, 0x6f87b12b)：`[mgr+4]` 计数逆序 dec（count−1→0）、`[mgr+0x28]` 旗表 0 跳过、`[mgr+8]` 数组逐条 `call 0x6f87a9d0`（站 0x6f87b120） |
| C3 | 驱动链全闭 | e0313n §1.1–1.6 | 走查体 FUN_6f099210 自派发 wf vt 槽 12（0x6f099449/44d `ff5030`＝环境臂 FUN_6f3681c0，槽 12＝CGameUI 独占覆写、实例 DAT_6fbe6350）→21 op 序列 op0x14 恰一站 0x6f368368（p2=2,p3=4,p4=edi）→外层开关 FUN_6f363020 case20（0x6f36316f K=0xf）→内层开关 FUN_6f76f060 case15（0x6f76f143 尾跳钉 `e9c876ffff`→0x6f766810）→薄包装 0x6f766810（字节钉 `e84bffffff8bc8e9e4481100`）→E9 尾跳站 0x6f766817→FUN_6f87b100；getter FUN_6f766760 惰建（E8 caller 9 站） |
| C4 | 回调分派段 | e0313m §2.4 | 0x6f87a9e1 `mov esi,[edi+0x84]`／0x6f87a9e7 test／0x6f87a9e9 `je 0x6f87aa49`（空→直达门跳过分派）／0x6f87a9f6 `mov ecx,[edi+0x88]`（ctx）／0x6f87aa1d `call esi`（ecx=ctx，edx/栈=端点出参缓冲；体内间接 call 恰 1 站）／0x6f87aa29 `movq [edi],xmm0`（写回 [rec..+8)）／0x6f87aa3a `movq [edi+0xc],xmm0`（写回 [rec+0xc..+0x14)＝end.x,y）／0x6f87aa42 `mov dword [edi+0x48],1`（脏位回置） |
| C5 | 全局门 | e0313m §2.6 | `[0x6fbf16e8]`；.text imm32 读站恰 7：0x6f87aa4a/aa64/aa9a/aad0/ab06/ab3c/ab72（全在体内＝条带体独占门）；bit0＝门位（FHRES-EV §B）；**极性与 aa4a..ab96 分支迷宫未转录＝缺席** |
| C6 | 恒等基装卸五站 | e0313n §2.2＋e0313m §2.6＋E-0295 事实㉑ | 0x6f87abb7/0x6f87b0d9→FUN_6f0e39e0（基 B wrapper）；0x6f87abc1/0x6f87b0e3→FUN_6f0e3970（基 A wrapper，起始实参钉 `mov ecx,0x6fbf16b8`）；0x6f87b0ef→FUN_6f0e3950（第三恒等站，edx=0x6fbf177c、ecx=0）；四站实参全＝静态恒等常量（起始 0x6fbf16b8×2、收尾 0x6fbf16ec〔基 B〕/0x6fbf171c〔基 A〕）；恒等矩阵 48B 值未字节 dump（E-0295 读体结论＝恒等行常量） |
| C7 | 有序 25 直呼站 | e0313n §2.1 | 0x6f87ab97→0x6f0e3ad0／aba1→3a00／abad→39f0／abb7→39e0／abc1→3970／ac67→0x6f1aa530／acad→同／ad13→0x6f771f7a（IAT thunk）／af44→同／af8f→同／b041→0x6f1ab2d0／b04d→0x6f0e3950／b052→36d0／b068→3710／b07a→3710／b082→34b0／b08c→38d0／b093→38e0／b0b5→35b0／b0c5→3520／b0ca→3670／b0cf→36c0／b0d9→39e0／b0e3→3970／b0ef→3950；体内间接 call 恰 1＝0x6f87aa1d `call esi` |
| C8 | 尾段三站字节钉（谱勘正+3 锚） | e0313n §2.1b | 0x6f87b0c5=`e8568486ff`（→0x6f0e3520）／0x6f87b0ca=`e8a18586ff`（→0x6f0e3670）／0x6f87b0cf=`e8ec8586ff`（→0x6f0e36c0） |
| C9 | callee 谱 18 unique＋一跳分类 | e0313n §2.3（对 e0313m §2.7 15 unique 勘正+3） | 3ad0 [..3add) 13B xform→FUN_6f0e73c0；3a00 13B→0x6f0e7340；39f0 14B→0x6f0e7260；39e0 13B callees=0；3970 13B callees=0；0x6f1aa530 158B drawband callees=0；0x6f771f7a thunk 6B→MSVCR120.dll!_libm_sse2_sqrt_precise（条带体唯一导入触点）；0x6f1ab2d0 150B drawband callees=0；3950 18B callees=0；36d0 11B callees=0；3710 27B→0x6f0e6530；34b0 49B callees=0；38d0 13B callees=0；38e0 13B callees=0；35b0 138B callees=0；3520 25B→{0x6f0e3540,0x6f0e3550,0x6f0e3640}；3670 17B callees=0；36c0 11B callees=0 |
| C10 | GL 负结论带界 | e0313n §2.3 | 绘制带纵深（≤3 跳递归）GL IAT 名零命中＝**条带体直呼闭包内无 GL 提交面**；GL/顶点数组词汇（E-0011）归设备带（E-0254 FUN_6f0f0f30 GL_MODELVIEW 面）＝世界渲染窗沿留 |
| C11 | 记录回调槽位与装配体 | e0313m §2.5/§2.5b | ctor FUN_6f879ed0 站 0x6f879f7d/0x6f879f87 写 `[rec+0x80]`/`[rec+0x84]`=0 零初始化；装配体 FUN_6f87b200（头钉 `558bec8b4908`；0x6f87b210 `mov eax,[ecx+eax*4]` 按管理器表取记录；0x6f87b213 `mov [eax+0x88],esi`=ctx；0x6f87b219 `mov [eax+0x84],edx`=callback；E8 恰一站 0x6f76f5af∈FUN_6f76f5a0；ret 0xc）；FUN_6f87b230（头钉 `558bec8b5508`；0x6f87b238 `mov [this+0x84],[arg]+0`；0x6f87b241 `mov [this+0x88],[arg]+4`；0 E8 直呼；ret 4） |
| C12 | 全镜像绝对引用负结论 | e0313n §1.2 | 六锚（0x6f87b100/0x6f87a9d0/0x6f87b640/0x6f87b3b0/0x6f87b200/0x6f87b230）全镜像 dword 引用全 0＝条带通全族无 vtable 槽位/函数表项 |

## 产品边界成文（写码前）

- **推进口径**：条带提交侧从「不建模（E13b/FHRES-W R216）」推进到「**提交骨架建模**」——只承载 E13c/E13d 已定谳机制/数据面：
  1. 管理器条带壳（C2）＝逆序 dec 遍历＋旗表 0 跳过＋逐记录提交体调用；
  2. 每记录提交体骨架首段（C4）＝回调分派（token≠0→分派；=0→跳过分派直达门）＋端点 x,y 写回（两 movq 写回面）＋脏位回置 `[rec+0x48]=1`；
  3. 门读站观测量（C5，值显式输入承载、极性缺席）；
  4. 恒等基 A/B 装卸站序（C6/C7：五站带钉源地址）；
  5. 25 站有序 trace journal（C7/C8/C9：站序＋callee＋分类数据面）。
- **显式注入口径**：回调体业务（引擎=外部安装、体未 dump）⇒ 产品 transform=显式 resolver 注入（非引擎复刻）；token 置位而产品无变换体＝登记缺席（不写回、不清脏、不猜变换）。
- **缺席登记面（不建模不猜测）**：①门极性与 aa4a..ab96 分支迷宫（7 读站之间未转录）；②状态带 callee op 语义（一跳分类在档、业务命名沿留不越证）＋顶点数学叶体 FUN_6f1aa530/FUN_6f1ab2d0（体未 dump）＝绘制段只落站序/谱数据面；③回调体变换业务（FUN_6f76f5a0 柄壳族安装、体未 dump）；④恒等矩阵 48B 值（未字节 dump）；⑤sqrt 精度路径（IAT 触点在档；几何生成既有 face 不触及）；⑥GL 提交面汇合点（设备带 E-0254，负结论带界）；⑦站间 mov 级状态装载（ab93/ab9d/abca/b008 等 imm32 站角色未定谳）。
- **接线边界**：零 bin/game_client 触碰（驱动宿主＝wf 走查体 vt 槽 12 面，运行期接线沿留）；本刀交付＝callable pass＋journal 观察面＋证据数据面（站表/谱表/门站表/装配体钉）。

## 文件域与增量

- 新 `crates/war3/src/render/lightning_strip.rs`：锚常量段＋`StripBodyStation`（25 站）＋`StripBodyCallee`（18 unique 谱＋一跳分类）＋门读站表＋装配体钉＋`LightningStripEvent` journal＋`submit_strips`（壳＋每记录提交体骨架）＋`StripSubmitReport`＋显式缺席面清单。
- 增量 `crates/war3/src/world_runtime/fx_env/lightning.rs`：`LightningRecord` 三回调槽位字段（`+0x80`/`+0x84`/`+0x88`，ctor 零初始化语义＋E13b 锚）＋索引式/记录级两装配体方法（C11 机制转录）——**消费面必需的记录布局单源补全**（记录即 0x8c 引擎记录的单一源；文件不在他窗在途碰撞清单）。既有行为零改动（advance/geometry_core 等路径不触碰）。
- `crates/war3/src/render/mod.rs`：挂模块。
- 新套件 `crates/war3/tests/render_splat_strip_e0313.rs`（required-features=render）。
- 他窗件零触碰：两测试件字面构造（battle_fx_env_e0313b/c）因新增字段需补三行零值＝本刀增量的编译连带，非行为改动，同域回归一并实跑。

## 号位

世界渲染台账 w44 第 58 轮（末节第 57 轮 SPLAT-W5b `0c7b8b20`；全库零第 58 轮认领）。

## 验证结果

- **新套件 `render_splat_strip_e0313` 13/13 全绿**（exit 0，走 `.local/run_test_temp.sh` 通道；TEMP 根 360 拦用子目录）：
  - `summary_identity_and_pass_counts`（两摘要 sha256 `8b13b2c8…`/`ff48de48…`＋PASS 71/71＋102/102＋目标身份）；
  - `driver_chain_pins`（E9 尾跳站 0x6f766817/E9＋薄包装字节钉 `e84bffffff8bc8e9e4481100`）；
  - `ordered_25_stations_transcribed`（摘要 §2.1 机械解析 25 站逐行对拍＋去重 18 unique 对合谱表）；
  - `tail_three_byte_pins`（§2.1b 三站字节钉＋站表在位）；
  - `callee_spectrum_one_hop_classification`（§2.3 逐行：体界/字节数/分类〔xform one_hop/drawband callees=0/thunk〕＋sqrt 导入触点＋GL 负结论）；
  - `gate_reader_stations_exclusive_to_body`（§2.6 七读站全在体界）；
  - `callback_dispatch_structural_pins`（§2.4 八结构站字节钉）；
  - `identity_basis_ops_pinned`（E-0295 四站恒等实参原文＋§2.6 imm32 站对合＋第三站 edx/ecx 钉＋五站 seq/callee/src/arg_form）；
  - `assembler_mechanism_and_ctor_zero_init`（§2.5/§2.5b 钉＋产品装配机制先 ctx 后 callback 站序＋越界拒绝）；
  - `shell_reverse_order_and_flag_skip`（壳转录四站＋visited=[2,0]/skipped=[1] 逆序行为）；
  - `callback_dispatch_write_back_dirty_and_absent`（分派支 x,y 写回＋z 不动＋dirty=true／跳过支零触碰／缺席支不写回不清脏）；
  - `station_trace_journal_order`（25 站 seq 连续＋恒等五站以 IdentityBasis 事件承载）；
  - `absent_faces_declared`（详情档「业务命名沿留不越证」原句＋缺席面七项 token）。
- **同域回归**：`battle_fx_env_e0313` 系 5 套件 41/41（8+8+6+12+7；lightning.rs 增量后全绿）＋`render_splat_e0300` 16/16＋`render_terrain_e0212` 5/5；全部 exit 0。
- **`cargo check -p war3 --features render --lib` EXIT=0**（29 警告全部在档既有件，非本刀引入）。
- **rustfmt 幂等**（触及 6 rust 件 `--check` 过）＋**行尾守恒**：mod.rs 纯 CRLF（i/crlf 保持）、lightning.rs/e0313b.rs 纯 CRLF 恢复（rustfmt 翻转后按配方还原）、e0313c.rs/新两件纯 LF、Cargo.toml 归一纯 CRLF（heredoc 追加段 LF→CRLF）。
- **全量未跑（多窗口令 2026-12-05）**——本窗只跑定向套件＋同域回归＋触及面 check。

## 共享文档收尾

- `docs/evidence/e0313.md`：消费注记十七＋「索引行迁移」节续迁四项（纯追加，LF）。
- `docs/EVIDENCE.md`：E-0313 行开发/增补列两 token（**index-row 基提交绑定**：blob 自 HEAD=`13778555` 基构造，基=`83cf26ba…`，他窗 FONT-EV 两行在途 M 零卷入）。
- `docs/TRACKS.md`：台账末节索引行世界渲染行→第 58 轮（纯 CRLF 保持）。
- `docs/tracks/tr-render.md`：前沿行第 58 轮 SPLAT-STRIP-W 置顶、第 57 轮转前序（纯 LF 保持）。
- `.zcode/plans/worldrender-parity-ledger.md`：w44 第 58 轮节（**BLOBFILE 通道**：blob 自 HEAD 基构造〔盘面 EOL-only M 避让〕＋工作树 CRLF 追加）。

## 沿留

1. **条带提交绘制段取证班**（下一刀候选）：顶点数学叶体 `FUN_6f1aa530`（158 B）/`FUN_6f1ab2d0`（150 B）体级转录＋状态带 callee op 语义（0x6f0e3xxx 一跳下游 0x6f0e7xxx/0x6f0e6530）＋门极性与分支迷宫 aa4a..ab96 结构＋恒等矩阵 48B 值 dump。
2. **回调体业务域**：`FUN_6f76f5a0` 柄壳族安装体（谁装配回调/变换语义）＝resolver 产品消费方定位。
3. **运行期接线**：wf 走查体 vt 槽 12 op0x14 面归驱动窗（bin/game_client 本窗零触碰）；resolver 注入点＝游戏装配侧。
4. **GL 提交面汇合点**：设备带 E-0254（负结论带界维持）。
5. 外层/内层动作开关其余 case 业务名、环境臂 20 op 业务面（FHSTRIP §D 2/3 沿留维持）。

