# RENDER-MTX13-EV 任务记录（worldrender 台账第 138 轮·render 线取证窗·2026-12-17）

## 目标

调度派工令：worldrender 台账 R135 后现读顺延、接棒卸出窗 RENDER-MTX12-EV、纯取证零码、零桥 capstone 通道（REA 驱动未运行/桥冷/队列 39）。任务面按台账末节现读顺延取第一未闭件＝**第 137 轮沿留②：0x6f775c90 出参体级＋0x6f776660 体级**（R131 沿留②⑧原样·e0303 勘误候选裁定前置·[-0x38]/[-0x34] 业务名）；任务书候选池次件「0x6f7863a0 全形」开工查库确认已被第 135 轮事实 71 消费＝不重证。

## 开工对账

- fetch 后 origin/main `ddd9dcde`（调度基点 `16f8adc9` 之后 AUDIO-R69-EV 两笔/BATTLE-AGG040-EV/DOTA-SPECEFF4-W 先落·零交集）＝台账末节现读第 137 轮＝取号 **第 138 轮**。
- 前身 sess_debfbb8b（RENDER-MTX12-EV）ListSessions+ReadSession＝**idle 已收班**（R136=082e4eb0＋订正 a167ed52／MTX12b=16f8adc9 在库）·无复活撞车；前前身 sess_ec22cf4f（MTX11）needs_attention 未代批不打断。
- 班中前身 MTX11 待批卡放行复活，落三笔文档注记（0ee4c8e5/53e46af3/c8c5a4b9/0cff46d0）：其 53e46af3「自任接续评估」经避让核**显式让位本窗**（sess_bb0819b9·零触碰本窗件）＝本面归属无争议；四笔仅触其自身任务记录与 audio 面件·与本窗三共享档零交集（每次 HEAD 前移均重 fetch 核对后重建 blob 基点）。
- 盘面归属不明件零触碰（Codex E-0323/E-0333 域 M 面、MTX10 死窗留盘件、FONT-EV7 未跟踪两件、dota_lane_probe_tmp、battle 域 M 面）。

## 证据 ID 与资源/REA 依赖

- **零新 E-ID 零新 raw 零 REA job**（桥冷＝零桥 capstone＋PE 直读通道）：增补登记于 **E-0302**（docs/evidence/e0302.md·事实 80–81）。
- 查库命中引用（零重证）：e0303 L285/L445（预计数体调用形与出参语义执行级）、evidence/parsers/e0303_keyrange_extract.py B3 九站、probe_e0303_flipbook_emu.py（站钉＋「不写 edx」执行级）、e0326 L331/L355（姊妹分类器 FUN_6f1292e0 与 FUN_6f128080·probe_e0326x Q2 站钉）、e0302 R129 事实 56–58／R131 事实 59（调度体族链与九槽业务名复钉基）、R135 事实 71（0x6f7863a0 已消费裁定基）。
- 目标二进制：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a＋War3.exe sha256 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2（探针 S0 双 sha 门逐跑断言）。

## 定谳面（详见 e0302.md 增补节·事实 80–81）

1. **0x6f775c90＝层预计数体**（116B/43 条·ret 8·零 call 零 SEH）：(ecx=doc, edx=&旗, 栈{&KMTA层数, &总层数})；逐材质（doc+dc4/+dc8·步 0xa4·{+4 层数, +8 层带}）逐层（步 0x48）：总层数无条件+1｜[层+0x30]≠0→KMTA+1｜[层+0x10]≠0→旗=1；双出口 eax 恒 0＝预扫描形。
2. **0x6f776660＝「有动画」谓词**（77B/24 条·ret 8 双出口·零 call·不写 edx）：七项析取 {doc+3264+doc+2614≠doc+2508｜旗≠0｜KMTA 层数≠0｜doc+1b5c｜doc+c7c｜doc+4548｜位旗 bit3} 任一→1；纯 doc 谓词（六域零写零缓存访问）。
3. **调度体 FUN_6f774c20 两站定谳**：E8 各恰 1（0x6f774c48/0x6f774cba）·E9/imm32 零；出参槽 byte 级裁定 [-0x38]=KMTA 层数·[-0x34]=总层数·[-0x30]=旗；谓词实参 (KMTA 层数, 调度体 edx 位旗; edx=旗透传 0x6f774c7a..ba 零写)；工厂 0x6f7855c0 实参 (doc+4548 相机数, KMTA 层数, 旗≠0?总层数:0)。
4. **勘误候选（登记不翻原文）**：e0303 L285「工厂实参 2=总层数/实参 3=KMTA 层数」不成立（L445 成立）；R129 事实 57「缓存命中→克隆/miss→工厂」读法＝分叉选择器实为谓词返回值（0x6f774cc4 je 单点·分叉前仅两 call·两支均工厂新建＝「有动画/无动画」路径选择·与 e0326 勘误候选二同型同向）。
5. **姊妹 join**：e0326 FUN_6f1292e0 五项与谓词逐项平行（①项归一化逐字等值；FUN_6f128080＝KMTF 存在谓词惰性重扫 110B/48 条；doc 读域差集恰 {0xc7c}）＝e0326 待取证⑦补证面（语义名归 e0326 域窗）。

## 未决项（沿留移交·第 139 轮起）

①业务名域窗件（偏移谱域窗·0xc7c/0x1b5c 语义名归 e0326 域窗·R137 沿留①原样）＋24 体各轨业务名；②按需件原样（[头+8] 全库写方普查·追加体农场前邻 reserve 族·帧带体 E-0282 域不自取）；③运行期件（他机：谓词七项运行期真值谱/出参槽运行期写序）。两勘误候选的原文订正归各归属窗（e0303 L285 归 e0303 域窗·R129 归 e0302 归属窗）。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰；零 War3.exe 启动/attach/运行期探针；零视觉判读/OCR；零 unicorn/执行台。登记面＝e0302.md 增补节（事实 80–81）＋worldrender 台账 R138 节＋docs/tracks/tr-render.md 前沿行（第 138 轮置顶·第 137 轮降前序）＋探针/摘要两新件＋本任务记录＝三共享档 BLOBFILE 自 HEAD blob 纯 LF 增量构造·显式 --base·提交前重 fetch。工作件（recon.py/gen_pin.py/probe_template_head·_tail.py/build_blobs.py/hdrs.py/slice.py/scan.py＋运行日志）留 .local/render-mtx13-ev/ 不入仓。

## 验证结果（只写实际输出）

- 探针 `evidence/parsers/probe_render_mtx13_ev.py`（钉值由 gen_pin.py 自字节派生·零手抄）：
  - 无参跑 **PASS 285/285**（exit 0）；
  - `--write` 双跑：两次均 exit 0，摘要 sha256 两次同值 **431f9ef2fcecb9cfc4d546b2745efc1a5412501c4073db545f6c5903883edb03**；
  - `--check` 复跑：**PASS 286/286**（含 summary_hash 检·exit 0）；
  - 摘要 evidence/summaries/render-mtx13-ev.txt 9 行 1184 字节·CR=0（纯 LF）。
- 自检红两轮 11 笔全为本窗手写期望缺陷（读域列表按值序非书写序×2、cmp 行过滤漏助记符门×2、jcc opcode 误取整条字节×1、站一窗口漏列 mov esi,ecx×1、摘要 S5 计数两笔×2、模板编辑器竞争重读×3），逐笔修正后绿·**钉值零改动**＝「自检红先核自己钉值」先例续证。
- 在档静态探针复核（同面站点互证）全绿：probe_render_mtx5b_ev.py --check **85/85**；probe_render_mtx6_ev.py --check **186/186**；e0303_keyrange_extract.py **320/320**；probe_e0326x_pre2_res.py **272/0**。
- cargo 门不适用（零代码改动）；全量未跑（多窗口令）。

## 收尾

提交＝python -I scripts/window_stage.py sentinel --fix → window_stage.py commit（BLOBFILE×3＋工作树路径×3·显式 --base）→ push 被拒则 fetch 重放；收尾 git status --porcelain 复核无本窗残留。落库后向前身 MTX11 会话发核转通知（其已显式让位收班，礼貌回执）。
## 续棒核转（2026-12-17 续棒 1·零行为零取证零码）

- 调度续棒令＝R138 节沿留移交现读顺延第一未闭件＝开工对账 fetch 后 origin/main `7259f30a`（d15ec070 之后五笔：DOTA-BUY-W 两刀／BATTLE-UIREAL-EV 核转／RENDER-MTX10-EV 复活核转／SPELLSLOT-EV·均与本窗文件面零交集）＝worldrender 台账末节现读仍＝第 138 轮（无 R139+·无人续轮）＝R138 沿留行现读原文逐件裁定：①业务名域窗件（偏移谱域窗·0xc7c/0x1b5c 语义名归 e0326 域窗·R137 沿留①原样＋24 体各轨业务名）＝任务书避雷④「偏移谱域窗／按需/域窗件」不自取类；②按需件原样（`[头+8]` 全库写方普查·追加体农场前邻 reserve 族·帧带体 E-0282 域不自取）＝避雷④「按需/域窗件」不自取类；③运行期件（他机顺延：谓词七项运行期真值谱／出参槽运行期写序）＝避雷④「运行期他机」不自取类＝**三项全为不自取类＝无可独立闭合的下一件＝零行为核转收班**（沿留①归偏移谱域窗／e0326 域窗·沿留②按需件待认领窗按需自取·沿留③他机）＝避让核＝ListSessions render 面全 idle（MTX10 01:22Z／MTX11 01:09Z 复活核转均已收班·无同面在跑窗）＝用户手开「清理未提交与已删除文件」窗在清理盘面＝本窗只动本窗任务记录（BLOBFILE 自 HEAD blob 构造增量）·零触碰其他盘面件＝纯文档单文件·零行为改动·共享档零触碰·零探针零 crates·cargo 门不适用·全量未跑〔多窗口令〕。
