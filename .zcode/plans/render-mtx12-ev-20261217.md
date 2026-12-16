# RENDER-MTX12-EV 任务记录（2026-12-17 派工·接棒判死窗 RENDER-MTX11-EV·同日落库）

## 目标

worldrender 台账末节（开工现读＝第 135 轮 RENDER-MTX9-EV）顺延＝e0302 域第 133 轮沿留③（＝第 135 轮沿留①）：**轨挂载族 24 体逐体体级转录（零桥 capstone）＋caller 站复核**（主件，做到批内体级全转录＋caller 站复核即止）；余量件＝任务书所列「0x6f7863a0 全形」开工对账确认**已被 R135 事实 71 消费＝不重证**，改取第 135 轮沿留③「整数族构造体 0x6f780a70 体级」（本批三异形体的下游）。纯取证零码，零 REA job（桥冷＝零桥 capstone 通道）。

## 开工对账（2026-12-17 05:3x 本地）

- fetch 后 HEAD=origin/main=`a1c285ed`（任务书调度基点 `c62daeb4`＝其后已落 7da4c3d1 AUDIO-R68-EV／6e9f5d57 DOTA-TAVERN-W／a1c285ed DOTA-SPECEFF3-W 三笔·均与本窗文件面零交集）。提交前重 fetch＝HEAD=origin/main 已前移 `458d8098`（b33ce896 BATTLE-SETTER-EV／459c511d DOTA-SPECEFF3-W 续检／458d8098 DOTA-TAVERN-W 第二刀·零交集·三共享档字节未动）＝共享档 blob 自新 HEAD 真身重造、`--base` 实传 `458d8098`。
- 前身 RENDER-MTX11-EV（sess_ec22cf4f-8f43-4228-a517-ff1567b2d318）：ListSessions+ReadSession 现态＝**status=needs_attention·executionId=runtime_command_115·updatedAt 2026-12-16T21:04:14Z（05:04 本地）**——非会话卸出，是卡在一条待批准执行上（自动放行钩子未覆盖·不代批）；其会话末条自述「台账末节 R135·本窗取 R136·读 R133–R135 证据档」，任务面零落库（`git log` 无 MTX10/MTX11 提交、盘面无其任务记录/探针）；提交前复查 updatedAt 未前移。处置：本窗为调度令指定接棒窗照常推进；MTX11 的待批执行不代批不打断（InterruptSession 会放行其队列里调度侧已排入的续跑令＝反致撞车，故不用），落库后向其会话发核转通知；**该窗待批卡需用户处置**（放行后它会按 R136 续做同面＝请先核本笔落库）。
- 前前身 RENDER-MTX10-EV（sess_327e647a-ab67-4ba7-9881-c79f52b09808）：status=unknown·updatedAt 2026-12-16T17:55:19Z（01:55 本地）·任务面零落库＝死窗。
- 死窗留盘件消化：`.local/render-mtx10-ev/`（recon1–4 侦察件／gen_probe.py／probe_template.py）与 `.local/render-mtx11-ev/`（heads.py／rng.py／tail.py 三个只读切片脚本）——**只读参考、不接手其探针模板**（MTX11 已判其模板含空转占位检查；本窗按 R134/R135 生成器配方重做，钉值全部自字节重派生）；其侦察结论仅作线索，逐条由本窗探针机械重证（其中「洞内壳 8 条」读数勘正为 7 条）。`.zcode/plans/render-mtx10-ev-20261217.md`（MTX10 未跟踪任务记录·32 行「进行中」）零触碰留盘＝归调度侧处置（删或归档），本记录已吸收其对账信息。
- 台账末节现读第 135 轮＝本窗取号 **第 136 轮**（任务书快照写「R135 起」，按「末节现读顺延」取 R136；提交前重读 HEAD blob 末节仍为 R135＝未撞号）。
- 基准哈希开工核：Game.dll `e04d1716…0c3a` MATCH、War3.exe `487622df…e0f2` MATCH（sha256sum 实读）。REA 桥：驱动未运行／Ghidra 桥冷／队列 36（未预热、未动队列）。

## 证据 ID

- 消费：E-0302（`docs/evidence/e0302.md`）R131 事实 61／R133 事实 64–66（轨挂载族 24 体全图、+0x1c 门、尾挂五站）／R134 事实 67（resolve 族八域步长表）与事实 68（FUN_6f785db0 体钉）／R135 事实 71（0x6f7863a0 薄壳·浮点族八成员同形与源步 {8/0x10/0x14}·构造体不建门）与事实 72（「步长」尾参＝插值类型强制模式）；本档 L120–124（事实⑥ 帧范围构造体 FUN_6f78a090 直呼站 11 处）与 L470–475（事实㉖ 整数族 FUN_6f780a70）。
- E-0303（`docs/evidence/e0303.md`）L438／L446／L448：层遍历 FUN_6f776790「翻页追加→构造（FUN_6f786020→FUN_6f780a70）」与事实㉗ 翻页轨记录构造体（门·记录 0x1c 布局·线型字段恒 0）＝洞内壳与整数族 #1 既档面（命中即引仅补字节钉）。
- 在库 raw：`evidence/raw/out-20261210153630-e0323-cam-ev2-b6-yphl.json`（E-0323 cam-ev2·0x6f78a090 caller 表含 0x6f785fa0）。
- 查库空洞核（9987 件全扫·`os.walk`）：24 体地址在 docs/evidence 仅本档 R133 事实 66 全图行与沿留行；探针侧 mtx7（call 目标身份钉）／mtx8（0x6f785ea0 体界钉）／mtx9（0x6f7860b0 邻接包装钉）；evidence/raw 仅 EVTS 体 0x6f785fa0 作 0x6f78a090 caller 表成员；crates/ 零命中 ⇒ **除 0x6f7860b0（R135 已钉）外 23 体无 own-body 转录＝体级空洞**。洞内壳 0x6f786020 与整数族 #1 0x6f780a70＝e0303 域既档（语义级＋执行级）；整数族 #2 0x6f780af0＝仅 E-0323 raw 的 call 目标身份。零新 E-ID 零新 raw。

## 资源/REA 依赖

- `testdata\WarcraftIIIFrozenThrone\Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（探针 S0 双 sha 门）。
- 零桥 capstone 5.0.7（`.local/render-mtx12-ev/` recon1–4 侦察／scan_lib 查库／gen_probe.py＋probe_template_a/b.py 钉值生成器／build_blobs.py／verify_text.py 手录项对拍）；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 认领（范围与文件面）

E-0302 增补节（轨挂载族 24 体＋洞内壳＋整数族双副本·事实 73–76）·worldrender 台账第 136 轮节·tr-render 前沿行第 136 轮置顶·探针/摘要两新件·本记录。crates/ 零触碰；EVIDENCE.md／TRACKS.md 索引 token 零触碰；他窗在途件零触碰零代修零卷入。

## 定谳摘要（e0302 事实 73–76）

- 事实 73：24 体＝**21 标准薄壳**（27B/10 条·ret 0xc·`浮点族成员(轨=&[rec+场], 结果+目的偏移, 强制模式)`·族头签名全 .text 恰 21 命中）＋三异形＝LITE 对挂 0x6f785ee0（浮点族 #2 两次·&rec+0xa8→结果+0xe0／&rec+0xc4→结果+0xfc）／EVTS 0x6f785fa0（**纯时刻键轨记录构造体内联实例**·记录＝结果+0xc4 尺寸 0x18）／RIBB 异形 0x6f786320（→整数族 #2 0x6f780af0·结果+0x150·不传强制模式）；农场区 [0x6f785e94,0x6f7863c0)＝31 体＋31 段 cc 垫 180B·零入边。
- 事实 74：24 体 E8 各恰 1 站（事实 66 站址零漂移）；标准站 21 处 9 条窗口同模＝前置门 `cmp [rec+场+4],0`（源轨键数）＝**勘误候选①**；LITE 对挂门＝`[rec+0xac]≠0 ∨ [rec+0xc8]≠0` 或关系＝**勘误候选②**（R133「∧」读法不成立）；EVTS 站无轨键数前置门（24 站中唯一）；+0x1c 门五站复钉。
- 事实 75：结果槽步长闭合＝`align4(0xc4＋0x1c×(尾挂记录＋轨挂载记录数)＋域附加字节)` 与 resolve 族八域 `imul` 步长逐域相等（ATCH e4／BONE c8／EVTS dc／HELP c4／LITE 188／PRE2 1a8／PREM 188／RIBB 16c 八域全闭）。
- 事实 76：洞内壳 0x6f786020（第 25 壳·ret 8→整数族 #1·唯一 caller FUN_6f776790 站 0x6f7767f9＝e0303 既档面字节钉）；整数族 #1 0x6f780a70／#2 0x6f780af0＝逐字节同体双副本（各 128B/51 条·仅三处 call rel32 位移 4 字节异）；EVTS 内联实例 vs #1 归一化差集 32 行；被调身份钉（0x6f78a060＝Storm!#401 分配·tag `Interp.cpp`·行 0x7a／0x6f789700／0x6f784e70／0x6f78a090 E8 11 站零漂移）。

## 未决项（沿留移交·第 137 轮起）

1. 数组助手第三 caller 宿主（0x6f786cc1／0x6f786cd9 所在体）体级（第 135 轮沿留②原样）。
2. 被调体带体级（本刀仅钉不展开）：0x6f788bf0 键数组分配体带（跳表 0x6f788c20·E8 2）与取槽体 0x6f784e70／0x6f789700／0x6f789940／0x6f786520／0x6f786530／0x6f7865b0；浮点族八成员逐体钉值按需（第 135 轮沿留③余项）。
3. 业务名域窗件（偏移谱域窗·第 135 轮沿留④原样）＋24 体各轨业务名（域窗件）。
4. 0x6f775c90 出参体级＋0x6f776660 体级（第 135 轮沿留⑤原样·e0303 勘误候选前置）。
5. 运行期件（他机顺延）。
6. 按需/域窗件原样。
7. 两条勘误候选（事实 74）归 e0302 归属窗裁定；调度侧待处置：MTX11 待批卡、MTX10 未跟踪任务记录的去留。

## 实现范围

- `docs/evidence/e0302.md` 增补节（事实 73–76·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）。
- `.zcode/plans/worldrender-parity-ledger.md` 第 136 轮节（同口径）。
- `docs/tracks/tr-render.md` 前沿行第 136 轮置顶·第 135 轮降前序（1:1 锚替换·同口径）。
- `evidence/parsers/probe_render_mtx12_ev.py`＋`evidence/summaries/render-mtx12-ev.txt` 两新件＋本记录。

## 验证结果

- 探针 `evidence/parsers/probe_render_mtx12_ev.py`：`--write` 双跑各 **PASS 594/594**，摘要 sha256 两跑同 `ef59dcc98572e672b76d14b488b6f21d808b08fe4137b1473d3f1c29b7d615b3`；`--check` 复跑 **PASS 595/595**（含 summary_hash 检）。
- 自检红一轮 50 笔全自身检查式缺陷（标准壳 `pop ebp`/`ret` 偏移各差 1 共 42 笔／对挂窗口 lea 次序／对挂 je 计数〔实为 1 je＋1 jne〕／EVTS 站键数门假设〔实无＝真发现〕／目的槽未排序比较／#2 尾后副本计数〔16B 体〕／tag 串 bytes 比 str），逐笔修正后绿、钉值零改动。
- 登记文本手录项机械对拍 `verify_text.py`：33/33 OK（+0x1c 门 je 目标五值、四类站窗口条数、域附加字节写站三处、洞内壳宿主链四站、整数族 #1/#2 六站各一、跳表站）。
- 纯取证零码（cargo 门不适用）；**全量未跑（多窗口令）**；evidence_index_format 未跑（索引 token 零触碰）。
- 三共享档 blob 守恒核（基 `458d8098`）：e0302（257209→272207 B·CR=0）／世界渲染台账（709954→718527 B·CR=0）／tr-render（48037→50163 B·CR=0·L11/L12/L13 锚断言过·前沿行唯一）。
- 坑实录（本窗实录，非用户原话）：①临时内联 `python -c` 扫描两次报「零 caller」假阴性＝本窗脚本漏加 ImageBase（拿节 RVA 当 VA 比对），非内联通道本身不可靠；地址扫描一律复用在档助手块（探针/生成器同一份 `va2off`／`rel32_map`），临时脚本结论须经文件版复核后才入档；②标准壳指令偏移须按字节累计（`add eax,imm32` 5B），勿凭条数心算；③无 cc 垫的相邻同形体（整数族 #2 尾接 32 份 16B 副本带）线性反汇编会顺流越界，体界以「与同形体逐字节对拍＋ret 尾」定。
- 落库：`082e4eb0`（基 `458d8098`·6 件·已推 origin/main·`git show --stat` 核恰 6 件·提交后三共享档 `git checkout --` 回写同步〔提交前已核盘面 diff 恰为本窗增量缺失〕）；前身窗核转通知已排入 sess_ec22cf4f 队列（accepted/queued·commandId app-control-7658a7c9…）；本订正笔＝其后一笔单文件提交（仅订正上条坑实录①的归因并追记本行，探针/证据档/台账零改动）。

---

# 自任接续刀 R137（RENDER-MTX12b-EV·2026-12-17 同窗）

## 目标

R136 落库后按调度令「同域沿留若有可独立闭合的下一件且无他窗在做可自任接续再做一刀」核避让（ListSessions render 面唯本窗在跑·前身 sess_ec22cf4f 仍 needs_attention 未复活；fetch 后 origin/main `a167ed52`）自任接续：**第 135 轮沿留②数组助手第三 caller 宿主（＝第 136 轮沿留①）＋第 136 轮沿留②被调体带体级（键数组分配体带／逐键追加体农场／取槽体族）**。纯取证零码，零 REA job（桥冷＝零桥 capstone 通道）。取号 **第 137 轮**。提交前重 fetch＝HEAD=origin/main 已前移 `26da777b`（BATTLE-CLOSURE-EV／DOTA-TAVERN-W 第三刀·battle/dota 域·零交集·三共享档字节未动）＝共享档 blob 自新 HEAD 真身重造、`--base` 实传 `26da777b`。

## 证据 ID

- 消费：E-0302 R135 事实 70/71（数组助手三体·浮点族八成员与源键步）／R136 事实 73/76（EVTS 内联实例·整数族双副本）／本档 L122（事实⑥「切线预处理 FUN_6f784ea0/ee0」）与 L764（R123 vt thunk 0x6f786590/0x6f7865a0）；E-0235 L541、E-0276 L26 与 L74 未决 6、E-0282 L109/L190/L289、E-0299 L90、`docs/EVIDENCE.md` L398 残项⑩（0x6f789940 取槽原语与「步长源」沿留）；`evidence/parsers/uc_emu32.py` T2 执行级（trk{基,7,0x28}·下标 5→基+0x28×5）。
- 查库空洞核（29 体地址·9990 件全扫·`os.walk`）：0x6f789940 在档最广（上列）；0x6f789950＝E-0282 L190；0x6f788bf0／0x6f784e70＝e0303 探针 E 表身份；0x6f788c30／0x6f784ee0／0x6f784ea0＝R135 与 mtx9 探针的 call 目标身份；余 17 体全零命中＝体级空洞。零新 E-ID 零新 raw。

## 资源/REA 依赖

- Game.dll／War3.exe sha256 同 R136（探针 S0 双 sha 门）；零桥 capstone（`.local/render-mtx12-ev/` recon5–6 侦察／gen_probe_b.py＋head_b.txt＋probe_template_d.py 钉值生成器／verify_text_b.py 手录项对拍 22/22）。

## 定谳摘要（e0302 事实 77–79）

- 事实 77：0x6f786ca0＝数组 reserve 变体（need=n+used·arg2 取整旗门控粒度取整·E8/E9/imm32 零引用＝第 135 轮「数组助手第三 caller 宿主」闭合为无直接 caller 的模板实例）；0x6f78a060＝数组分配体（(头,count,元素尺寸)→Storm!#401(count×尺寸, `Interp.cpp`, 行 0x7a, 0)→[头+8]=尺寸·[头+0]=基）；0x6f789940＝取槽体 `[头+0]+[头+8]×下标`（E8 23）＋0x6f789950 逐字节同体副本（E8 2）；0x6f789700＝追加体。
- 事实 78：键数组分配体带 [0x6f788be0,0x6f788d40)＝两 setter＋五分配体（各 0x40＝码 0x2e〔16 条〕＋`8b ff`＋四项跳表·同模·`[rec+0x18]>3` 缺省不分配·表 {0,1}→小 {2,3}→大）尺寸对 {bf0 8/0x10·c30 8/0x10·c70 0x10/0x28·cb0 0x10/0x28·cf0 0x14/0x34}；逐键追加体农场 [0x6f784e70,0x6f7850b0) 九体（写覆盖恰＝元素尺寸·三对同形）；取槽体族九体（烘焙尺寸 8/0x10/0x14/0x28/0x34·探针分类器重算）＋getter 五体（vt 槽 imm32 钉）。
- 事实 79 步长源闭合（跨条目沿留闭：E-0235 L541／E-0276 未决 6／EVIDENCE.md 残项⑩）：取槽体运行期读 [头+8]←分配体 `[头+8]=元素尺寸`←尺寸由分配体按线型查表选定←十构造体成员「分配体→(大,小)追加体→取槽体」尺寸逐成员吻合（F1/F2/F4/F5→c30·F3→c70·F6→cf0·F7/F8→cb0·整数族→bf0）＝键元素尺寸来源定谳。

## 未决项（沿留移交·第 138 轮起）

1. 业务名域窗件（偏移谱域窗）＋24 体各轨业务名。
2. 0x6f775c90 出参体级＋0x6f776660 体级。
3. 运行期件（他机顺延）。
4. 按需/域窗件原样。
5. 按需件：`[头+8]` 全库写方普查、追加体农场前邻 reserve 族（tag 0x6f950b70 一带）与 0x6f7898c0／0x6f789960 等帧带体（E-0282 域·不自取）。
6. 归属窗待办：E-0235／E-0276 的「步长源」沿留按事实 79 关闭；调度侧待处置：MTX11 待批卡、MTX10 未跟踪任务记录。

## 实现范围

- `docs/evidence/e0302.md` 增补节（事实 77–79·BLOBFILE 纯 LF 尾追加·显式 --base）；`.zcode/plans/worldrender-parity-ledger.md` 第 137 轮节；`docs/tracks/tr-render.md` 前沿行第 137 轮置顶·第 136 轮降前序；`evidence/parsers/probe_render_mtx12b_ev.py`＋`evidence/summaries/render-mtx12b-ev.txt` 两新件；本记录追记。crates/ 零触碰；EVIDENCE.md／TRACKS.md 零触碰；他窗在途件零触碰。

## 验证结果

- 探针 `evidence/parsers/probe_render_mtx12b_ev.py`：`--write` 双跑各 **PASS 342/342**，摘要 sha256 两跑同 `4b7ab7a1cfafd6022da0c118ff630dd6f00179ba6dfac3ed780c539f955e5177`；`--check` 复跑 **PASS 343/343**（含 summary_hash 检）。
- 自检红三轮共 79 笔次全自身检查式缺陷（分配体条数误数 18 实为 16 与两 push 偏移各差 1／带前垫起点手录错／`push 8` 十进制形与条件跳转未记号化／追加体记录查表混入垫片下标／写槽匹配用 fullmatch 且漏 movq/movdqu 助记符／capstone 小位移印十进制使正则漏 4 与 8／同寄存器基址＋变址应按 k+1 倍且首模式过宽重复计数），逐笔修正后绿、钉值零改动。
- 登记文本手录项机械对拍 `verify_text_b.py`：22/22 OK。
- recon5 首版 sweep 在跳表数据处遇不可解码字节即原地死循环（后台任务已 TaskStop）；工作件 sweep 加 1 字节数据记录守卫，R137 探针助手块同守卫；R136 探针的 sweep 只跑在全程可解码的农场区，不受影响。
- 纯取证零码（cargo 门不适用）；**全量未跑（多窗口令）**；evidence_index_format 未跑（索引 token 零触碰）。
- 三共享档 blob 守恒核（基 `26da777b`）：e0302（272207→282025 B·CR=0）／世界渲染台账（718527→723967 B·CR=0）／tr-render（50163→52331 B·CR=0·L11/L12/L13 锚断言过·前沿行唯一）。
