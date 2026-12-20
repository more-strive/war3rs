# 任务记录：AUDIO-FWDPAD-W（audio 台账轮 112 写码窗·tr-audio 可写刀⑥消费落码）

- **窗口身份**：war3rs 仓库 audio 线写码窗（ZCode 派工·GLM-5.3-Flash），调度基点 HEAD=45f7dafaf（开工 fetch 核对一致）。
- **目标**：消费 tr-audio 可写刀⑥「JASS 通知链转发垫族转录面」（取证注记四十九＋轮 106/107/108）＝转发垫 0x6f107f80＋五族体 {0x6f0f3470/0x6f0f34c0/0x6f0f3510/0x6f0f3560/0x6f10ab20} 转录＋上游链链级复读＋派发终端 [[0x6fbc5fb0]+0x254] 函数指针转发（下游行为 UNPROVEN 显式 Pending·语义标签不发明）。
- **证据 ID / 资源·REA 依赖**（零新 REA job·全部在档消费）：
  - `docs/evidence/e0291.md` 取证注记四十九（AUDIO-FWDPAD-EV·f45458834·轮 109：五站宿主归容＋第五宿主 own-body 22 条 SEQ＋装配形对拍＋caller 谱＋垫 PIN live join）；注记四十六（轮 108：垫 own-body 新钉 28B/11 ret_cc4 pre_cc8＋尾调靶 0x6f0f3510 22 条 SEQ＋族形 census）；注记四十三（轮 106：三体 A/B/C＋shell＋全链机械模型）；注记四十五（轮 107：孪生体＋跳表六路）。
  - 既档 join：e0250 增补十八③（垫＝mgr+0x254 回调分发体 28B/3 块 RET 0xc）；e0278 C-B30/C-B34/G5/:299（双掩码对空哨兵）；e0231:1288（slot17=0x6f0f3350）；e0211:972（[0x6fbc5fb0] 非空·+0x254=0x6f0307e0 Z7 覆写运行期直证）；e0269:65（RNG 单例=*0x6fbc5fb0＝JASS 会话管理器对象首域）。
  - 摘要/探针：`evidence/summaries/e0291-fwdpad-ev.txt`（60/60·sha256 27705ee8…2b062b6）＋notifchain3/2/1 三摘要；`evidence/parsers/probe_audio_fwdpad_ev.py`（sha256 2b70e261…d6705；SEQPIN/FAMSHAPES/FAMPUSHES/MASKED/CALLERHOSTS/PADPIN 机读源）。
  - 目标二进制：Game.dll sha256 e04d1716…0c3a 动前实跑一致（python 读文件核验·路径不入命令位）。
- **实现范围**：
  - `crates/war3/src/audio/notif_fwdpad.rs`（新子模块 `audio::notif_fwdpad`）：地址锚族＋FamilyPin/PadPin/ChainPin/ChainSite 四钉表＋FIFTH_BODY_SEQ（第五体 22 行 SEQPIN 机械转抄）＋pair_or_sentinel（双 −1 哨兵原语·e0278:299 join）＋fwd_pad（垫 11 条转发形：eax=[mgr+0x254]→空槽直回 ret 0xc→call eax 转发 (ecx=a1,edx=&对,栈参=a3)）＋family_dispatch（同族 22 步模板×五形机读行；装配差异如实＝四件 (实参,&对,const) 序 mgr 装载后置／第五件 (0,&对,实参) 反转序 mgr 装载前置）＋FwdpadEvent::Dispatch（派发终端事件承载·下游 UNPROVEN 不解释）。上游链轮 106 三体＋shell＋孪生＝CHAIN_PINS/CHAIN_SITES 链级复读（体级承档不重转录）。
  - `crates/war3/src/audio.rs` 一行 `pub mod notif_fwdpad;` 注册。
  - `crates/war3/tests/audio_fwdpad_e0291.rs`（新验收套件 V0–V6）。
- **未决项**（承原样·不补猜）：①族常量 {2,0,3,1} 与反转形业务语义不猜；②实例 {+0x14,+0x18} 域写方＝注册域窗沿留；③0x6f0f34c0/0x6f10ab20 静态零引用＝运行期注册通道未证；④派发靶 0x6f0307e0 own-body＝Ipse/事件总线归属窗承原样；⑤族四体全 SEQ 逐句＝族域窗承原样；⑥上游链运行期虚调/壳进入通道＝他机；⑦宿主接线（mgr 单例读数接入＋事件面）＝接线刀沿留。
- **验证结果**（实际输出）：
  - 新套件 `cargo test --workspace --test audio_fwdpad_e0291`＝**7 passed 0 failed**（V0 体锚钉表／V1 垫转发形／V2 第五件装配反转＋SEQPIN 22 条对拍／V3 四件常量矩阵＋FAMPUSHES push 序对拍／V4 哨兵原语＋零引用件／V5 站链复读／V6 摘要哈希门 27705ee8…2b062b6＋TOTAL 60/60 行）。
  - 同域回归合跑：audio_fwdpad 7/7＋audio_hostwire_e0291 6/6＋audio_music_cascade_e0291 14/14＋audio_silence_band_e0279_r82 9/9＝**36 passed 0 failed**。
  - `cargo check -p war3 --lib` EXIT 0（14s）；rustfmt 单文件双件 CLEAN。
  - probe_audio_fwdpad_ev.py --check 复跑 **60/60 PASS**（开工档完整性核；第一跑见「开工」节）。
  - `evidence_index_format`：提交前新 EVIDENCE.md blob 回灌工作树后实跑（结果见下「共享档账目」）。
  - **全量未跑（多窗口令）**。
- **开发过程检查侧笔误三笔**（全检查侧·模型/期望零改动）：①Rig::hooks 返回借用局部闭包（E0515）＝照 music_cascade 先例改调用方作用域 make_hooks! 宏；②数组字段访问 pushes.3 .1（数组无元组字段语法）＝改下标；③assert 消息字面花括号未转义＋V4 wrap 值手误（0x14 wrapping_neg≠−1）＝改 u32::MAX；另 FAMILY_PINS 导入漏列补齐。
- **对账**：开工 fetch HEAD==origin/main==45f7dafaf（调度基点一致）＝**班中基点前移四笔 {fb64ca9b5（RENDER-O540-EV render R267·e0291 注记五十五＋E-0291 行增补列瘦身＝与本面同档异节/异列零触碰）→a8bf318d6（BATTLE-HOTKEYLD-W battle R614 写码窗·零档案交集）→2a3e4b8ba（RENDER-2D00-EV render R269·e0291 注记五十六＋E-0291 行增补列顶格＝同档异节/异列零触碰）→071ae29a5（BATTLE-HOTKEYCLR-W battle R615 写码窗·其 EVIDENCE 触及＝E-0335 行与本面 E-0291 行异行零冲突·零档案交集）}＝与本面零行为交集＝共享档 blob 自落位前一刻 HEAD blob（071ae29a5）现读重建·显式 --base〔形态⑰⑱〕＝台账末节现读轮 111＝本刀取轮 112＝「## 轮 112」四处零占用＝件名谱 notif_fwdpad/fwdpad_e0291 零占用＝刀⑥「可取」无人认领＝Game.dll 动前一致＝sentinel clean＝盘面他窗在途件（sdbhost20 系 M＝render·audio-hitcc M·q2sub 残留）零触碰零卷入＝零 War3.exe 启动/attach 零运行期探针 零视觉判读 零新 REA job 零 unicorn/执行台。
- **共享档账目**（BLOBFILE 自 HEAD blob 现读·显式 --base·提交前重 fetch 核基点）：
  - docs/evidence/e0291.md＝消费注记九（纯 LF 尾追加·前缀恒等断言）。
  - .zcode/plans/audio-asset-ledger.md＝轮 112 节（纯 LF 尾追加·同款）。
  - docs/tracks/tr-audio.md＝已落码弹窗插行（轮 104 行后）＋可写刀⑥「可取（…60/60）。」→「已落码（audio 轮 112，见上方已落码行）。」1:1 替换＋前沿行轮 111→轮 112 置顶 1:1 替换＝行数 14→15。
  - docs/EVIDENCE.md＝E-0291 行开发列尾加 token「；转发垫族落码（12-20 轮 112）」＝格 80→100≤100·该行 CRLF 终止保留·CR 总数守恒 397·恰一行差恰一格差断言；触及加跑 `cargo test --test evidence_index_format`（6 passed 0 failed·跑前跑后 EVIDENCE.md sha256 对拍 IDENTICAL）。
  - 本任务记录（工作树形）＝crates 其余零触碰＝工作件留 .local/audio-fwdpad-w-r112/（build_blobs·blob×4·消息·日志）不入仓。
- **沿留移交**（轮 113 起·按需域窗）：见台账轮 112 节沿留行。本刀落库即收班不自任接续〔落库即补位制〕。

---

## 第 2 刀：AUDIO-FWDPAD-W ⑦（audio 台账轮 113·tr-audio 可写刀⑦消费落码）

- **目标**：消费 tr-audio 可写刀⑦「通知链上游宿主带五体转录面」（取证注记五十一·轮 110＋注记五十四·轮 111）＝0x6f0f23b0 三表 slot4 虚方法宿主＋0x6f0f2d30/0x6f0f2dd0/0x6f0f2420/0x6f0f2380 四伴体＝五体 thiscall 原语逐句转录，派发终端承⑥（`audio::notif_fwdpad` 族体四 const=1 单源 join）。
- **证据 ID / 依赖**：e0291.md 注记五十一（64/64·摘要 sha 10cee6caa41450ef00ca60cd8072c328229d76f5f23bb44e4c50f74739be2d8c）＋注记五十四（136/136·sha b2b5c0cc98e5a08d5a59e6e40ab70b847745ecfbf324a045d9c4bc4aa4100056）；探针 probe_audio_23b0_ev.py/probe_audio_2d30_ev.py（--check 双跑同哈希复跑 MATCH）；轮 106 B 0x6f035cc0 原语 join（notif_fwdpad::FN_CHAIN_SEG_DELETE 同址单源）；轮 108 mgr 单例 [0x6fbc5fb0]。
- **实现范围**：`crates/war3/src/audio/notif_upstream.rs` 新子模块（UPSTREAM_PINS 五体钉表＋BAND_PINS 邻域带九体＋VT_23B0_SLOTS 三表＋VT_CRlAGENTDEF/VT_LINKEDLIST_CRlAGENTDEF 双真表＝0x6f960f54 勘正候选承档＋HOST_CALL_SITES 四站窗＋HostMirror 域镜像＋五转录函数 host_23b0/fwd_dispatch/walk_reverse/remove_segdel/session_register；摘除对邻对象写站＝LinkRewrite 事件承载）＋`audio.rs` 一行注册＋验收套件 `audio_notifup_e0291.rs` U0–U7。
- **验证结果**（实际输出）：新套件 **8 passed 0 failed**（首跑 7/8＝U1 期望漏四转发事件两笔检查侧·模型零改动期望补齐）；同域回归合跑 audio_fwdpad 7/7＋audio_music_cascade 14/14＋audio_hostwire 6/6＋audio_silence_band 9/9＋audio_notifup 8/8＝**44 passed 0 failed**；cargo check 绿（构建含）；rustfmt 双件 CLEAN；双探针 --check 复跑 PASS（64/64·136/136）。**全量未跑（多窗口令）**。
- **对账**：开工 fetch HEAD==origin/main==838b763d9（刀⑥落库）＝刀⑦「可取」无人认领＝ListSessions 在产窗仅 BATTLE-HOTKEYCVT-W（battle 域零交集）＝**班中基点前移一笔 {82cc8661d（RENDER-3350-EV render R270·e0291 尾追加＋E-0291 行增补列＝同档异节/异列零触碰·cell4 锚断言实证）}**＝blob 自 82cc8661d 现读重建·显式 --base＝取轮 113「## 轮 113」四处零占用＝件名谱零占用＝sentinel clean＝他窗在途件零触碰零卷入。
- **共享档账目**：e0291.md 消费注记十（尾追加）＋audio 台账轮 113 节＋tr-audio（⑦已落码弹窗插行＋刀⑦翻面＋前沿轮 113 替换·行数 16→17）＋docs/EVIDENCE.md E-0291 行开发列**自并瘦身**（静音级联/宿主接线/转发垫/上游带四 audio token 合并＋本刀尾 token＝「静音级联＋宿主接线＋转发垫＋上游带落码（12-20 轮 100/104/112/113）」＝格 100→83≤100·段全≤50·承载＝消费注记七/八/九/十节头在档机械核·CR 397 守恒）＋evidence_index_format 实跑。
- **沿留移交**：见台账轮 113 节沿留行（bit24 旗域/元素类归属他机/五 callee own-body/族四体全 SEQ/0x6f0307e0/注册域窗三件/宿主接线/七邻体）。本刀落库即收班〔本窗满 2 刀换窗〕。
