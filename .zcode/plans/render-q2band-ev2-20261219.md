# RENDER-Q2BAND-EV2 任务记录（render 台账 R231·2026-12-19·死窗接替窗）

## 世系

前身窗 sess_8ff24d11（RENDER-Q2BAND-EV·render 台账 R231·同任务面）由调度判死（两轮两段式续跑令零活动零落库；会话现态 unknown/needs_attention，updatedAt 2026-12-19T10:59Z 停滞）。本窗＝调度派工接替窗（GLM-5.3-Flash），继承 R231 号（前身取号未落库；Q2PREC sess_0184c5ee 班中落库 R232 时明记「R231 预留 Q2BAND·②③另窗面零触碰」＝让位承约兑现）。

**死窗留盘件处置**：`.local/render-q2band-ev-r231/`（recon.py–recon5.py/recon_all.py/recon_out.json/recon_out231.json；无探针、无摘要、无账目落盘）。①源内嵌「勘正候选」类标签机械核＝零命中（仅「扩候选/解引用候选」侦察术语）；②读数四族（五体尺寸/extents、sta_body 0x6f9449b0 25B/9、abs/lazy_push 站址、td RTTI tags）与本窗独立复算（recon3 全量重 derive）逐项对合零漂移＝接棒互证笔；③其读数仅作开局地图，本窗全部 PIN 由 builder 自 recon3 输出机械注入，零采信零手抄；④其目录原样保留（不清理不动）。

## 目标

render 台账第 230 轮沿留②③两件静态面（E-0291 域）取证闭合：

- **②0x6f9449b0 非对齐域读站全形**（cc-run 域窗）；
- **③五登记体子对象带业务名**（0x6f137460/4c0/540/5c0/790 五体 own-body 全形＋带语义域）。

范围边界：①④＝RENDER-Q2PREC-EV 面（其 R232 已闭）；⑤case1 门值业务语义＝运行期他机承原样；q2 产品承载（R230 消费注记三）零码面不碰。

## 证据 ID 与依赖

- 主档：E-0291（本刀落取证注记五）；既档引用即闭：E-0301（事实①②四收集步/139190 callees）、E-0300（增补十三 E 节/消费注记十二 §3/增补二十二 item2·item4/增补八十四 R218 拆卸桩与 init 表形）、E-0303（L302 q1 带构/L303 0x6f1387e0 门体业务名）、E-0265（L19 场景管线全景/位置变换）、E-0053（事实⑧ Storm!#403 free 正本）、E-0147（0x6f133f00 回调带主成员）、E-0134（FUN_6f1851b0 安装器）、E-0223（stub/thunk 农场全景）、E-0224/e0300（0x6f0de110 容量增长）、E-0165（23B 数组删除小体同构）、E-0071（池构造器 0x6f04d0a0）、E-0002（RTTI 全类表）。
- 资源：testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…0c3a 动前实跑一致，探针 S0 断言）。
- 零 REA job（零桥 capstone＋PE 直读）；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台；零 crates 触碰。

## 实现范围（取证读数摘要）

- **面②**：0x6f9449b0＝静态指针槽释放体 25B/9 ret_cc7（Storm!#403 typed-free (ptr,tag,-2,0)·tag .?AUCTransparentObject@@＝q2 距离带记录基拆卸）；q1 孪生桩 0x6f944990（[bb0]+COpaqueLayer）；cc 界带盘点 11 体（6 拆卸桩＋5 池 dtor thunk，槽/tag 谱与 thunk 绑定全钉）；登记链三源（atexit 三桩 init idx 275/276/277 连续三槽＋池构造桩 4870/48c0 死码候选＋惰性注册对←0x6f133f00 双带惰性初始化/尺寸更新体＝e0147 既档引用即闭）；census R218 十桩对合形。R229「非对齐域读站」标签消解＝census 场址为 disp32 字段址（0x6f9449b1），insn 起点 0x6f9449b0（R229 标签正确）。
- **面③**：五体 own-body META（R229 尺寸逐位对合）；append 站序双参裁决（EDX kind 站＝R229 EDX_PINS 逐位复钉＋栈参附加键源站＝e0301「第二参 0」读法销案）；callee 全表（e0301 对合＋k0 慢路 0x6f137830/0x6f139f90 新钉）；caller 闭包（E8 各恰 1∈FUN_6f139190＝精灵渲染树提交体）；k0 繁路＝q1 带生产方站级（粒度缺省器/扩带/0x14 步写入）；带锚 abs 对合（bc0 四站＝R229/R230 逐位复钉）；业务名既档引用即闭＋带身份定谳（q2=CTransparentObject 标签距离带 0x18 步／q1=COpaqueLayer 标签层记录带 0x14 步）。

## 未决项（沿留移交 R233 起·按需域窗）

①0x6f9448d0 前后带外延（0x6f9447xx/a01/a71 stub 农场全带界）；②'.G' tag 语义（2B 串非 RTTI TD 名形）；③4870/48c0 池活构造源（同池多 ctor 桩 0x6f004700/4928/4a28 在表性·R218 死码候选同构）；④三迭代 helper 体语义（e0301 未决① extent 级已闭·语义承原样）；⑤q1 带消费 walker 0x6f1380a0 细体（本刀仅 extent 钉）。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_render_q2band_ev2.py`：**TOTAL 479 PASS 479 FAIL 0**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `a7cfd157019b2fd1a366d23674587fddb43d2800c55c67b9f6440800d4ddce5f`（摘要 9223B 纯 LF）；探针 sha256 `3453ab4a36735aef03d9bf3b681ee31cdcf602fed44aba96c556c6216ad8b8de`（54661B）。PIN 表＝builder gen_probe.py 自 pins.json 机械注入零手抄。
- 生成期自检红四笔全自身面：builder FIVE 常量缺/JSON true 注入 Python 形/C2 三元组比较错/flush 复位站 insn 起点 ±1——机器读数为准改钉，零钉值改动。
- `cargo test --workspace --test evidence_index_format`＝**6 passed 0 failed**（EVIDENCE.md 行编辑随跑；提交后复跑待记）。

## 收班追续（同会话·落库后）

- **提交哈希＝`2658f8d9fa2aaa433ece805a9999e79dd927fdea`，已推 origin/main**（`cdde8ddb5..2658f8d9f main -> main`，退出码直判 attempt 1 OK；首推管道 `git push|tail` 假绿一发自食＝记忆 war3rs-git-proxy-tls-direct-push 坑在档复证·改退出码循环即过）。
- **提交消息文本三处陈旧勘误注记**（消息文件生成于 cdde8ddb5 落库前·账目字节面全对·消息文本不回改＝本注销案）：①消息言「班中基点前移两笔」＝实为**三笔**（＋cdde8ddb5＝MENU-MAPLIST2-EV menu 台账 R504·与本窗四共享档行级不相交·其落库后本窗 build_blobs 第二次运行已全量自新基重建）；②消息言「BLOBFILE 自 fb6ef6cb7」＝实际终版四 blob 全部自 **cdde8ddb5** HEAD blob 构建（build_blobs 每次运行重读现 HEAD）；③消息言「增补格 152/160」＝实测 **151/160**（build_blobs 终版印读 151·最长段 27/50）。
- 机械核符＝HEAD blob 七件逐件对拍（e0291 a101c3546dfa/ledger ae5b442f4474/tr-render 3beaf05aa77a/EVIDENCE 0f1ca1532e97/probe eff4e09a6a12/summary 575780040978/本记录 001f5ddc86fd 全等）＋EVIDENCE HEAD blob sha256 `26bcb8ffff62bd71…` 与 blob_evidence.md 恒等＋CR 守恒 397/LF 398＋E-0291 行终态 151/160·R228 token 已删·R231 token 在位。**查哈希坑一笔＝裸 `git hash-object` 过 clean filter＝混合行尾档假 mismatch（0f1ca1 vs 9cf6f4）——核哈希用 `git show HEAD:<path>|sha256sum` 或 `--no-filters`**。
- evidence_index_format 复跑＝提交前（他窗在途态）6/0＋提交后（本行受检态）**6/0**。
- 收班残留复核＝git status --porcelain 仅存 sdbhost20 两幻影 M（他窗 BLOBFILE 残留·零触碰）＋CINEGATE-EV35 两在飞件（他窗在途·零触碰）＝**本窗零残留**；工作件留 .local/render-q2band-ev2-r231/ 不入仓；前身窗留盘 .local/render-q2band-ev-r231/ 原样保留。
- 纯取证零码刀无 cargo 面；**全量未跑〔多窗口令〕**。
- 对账：调度基点 c63ac3269＝开工 fetch 后 HEAD==origin/main==c63ac3269＝班中前移三笔 {fb6ef6cb7 CINEWIRE-EV4 battle R565＋fc1e9f7f3 Q2PREC render R232＋cdde8ddb5 MENU-MAPLIST2-EV menu R504}＝均与本窗四共享档行级不相交（E-0291 行同格先后编辑＝自 fc1e9f7f3 后 blob 重建）＝第231轮台账零命中＝「取证注记五」零命中＝任务面未被消费＝sentinel clean＝盘面他窗在途件零触碰零卷入。
- 账目：docs/evidence/e0291.md（取证注记五·BLOBFILE）＋.zcode/plans/worldrender-parity-ledger.md（R231 节·BLOBFILE·落库序在 R232 后＝号位回填）＋docs/tracks/tr-render.md（前沿 R231 置顶 1:1 前插＋可写刀行尾 token·BLOBFILE）＋docs/EVIDENCE.md（E-0291 行增补列尾加 token＋「 ；case1/case3 沿留落码（R228）」瘦身迁详情档〔承载=消费注记二续在档〕·151/160·CR 守恒 397·BLOBFILE）＋探针/摘要两新件（PATH=blobfile 等号形）＋本记录（工作树形）。
- 收尾：git status --porcelain 复核无本窗残留（工作件留 .local/render-q2band-ev2-r231/ 不入仓）。
