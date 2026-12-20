# 任务记录：RENDER-BAND7-EV（render 台账 R277·取证窗·零码）

- 窗口身份：war3rs 仓库 render 线取证窗，ZCode 派工体系窗（GLM-5.3-Flash），2026-12-20。
- 任务面：R272 节（RENDER-BAND12-EV·ea6dde866）沿留移交④「带内清单外七件 own-body 逐句（68B x3 容量增长包装两 E8 靶逐件异址·26B/6B/33B/37B 按需域窗）」＝e0291 增补取证注记六十五〔让号＝既定域六十四被同批 AUDIO-NOTIFMGR-EV（audio 轮 117·77ba2b1ea）班中先落库保号·㊱ 先例〕。纯取证零码。

## 目标与范围

体带 [0x6f165250,0x6f165660) 内 R272「清单外七件」逐件 own-body extent＋全 SEQ＋census 三通道＋机械解落档：{0x6f165250/0x6f1652a0/0x6f1652f0 68B×3·0x6f165340 26B·0x6f165360 6B·0x6f165600 33B·0x6f165630 37B}。清单内 12 件既档零重证（只做 live join）。沿留里「另刀/域窗/他机」件不取（R272 ①.rdata 表形域窗＝另刀·②0x6f165460 运行期归属＝他机·③E8 四站宿主域窗＝另刀）。

## 证据 ID 与资源/REA 依赖

- 消费：E-0291 取证注记六十一（R272 LAYOUT/FRONT/FAMS/FDIFF/JO＝probe_render_band12_ev.py ast 机读提取）、既档 PIN（R265 A/B·R266 V7A0·R268 B800＋stub 三件·R264 920）。
- 查库命中（引用零重证）：E-0341（0x6f15e890/0x6f164ec0＝FUN_6f163ad0 TSGrowableArray<16B> 容量门 grow callee·callee 级）；e0313g 摘要（0x6f15fcb0 站 0x6f15fd5d·引用级）；E-0231（vft 0x6f963960＝.?AVSLTCPCONN@OsNet@@／0x6f9639f0＝.?AUTCPCONNECT@OsNet@@·类名级）；R273 HST2ST（双表 0x6f963918/0x6f963960 既钉）。
- 资源：Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 J0 复核）。零新 REA job（零桥 capstone＋PE 直读）；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 crates。

## 实现范围（账目）

- evidence/parsers/probe_render_band7_ev.py（新·41,856B·sha256 f75b7d4f3c4a5e241e774d3d4d951ebd754a8f0a71c320f604cbd1514e7b8fb4）＋evidence/summaries/render-band7-ev.txt（新·7,101B 纯 LF·sha256 5ae7cc28f013454596becec5854cab907235d30aaeda6c649a390827dad62402）。
- docs/evidence/e0291.md：取证注记六十五（BLOBFILE 自 HEAD blob 尾追加·显式 --base；基 blob 尾缺终止符＝本笔补换行再追加〔581923c7 勘正先例同谱〕）。
- .zcode/plans/worldrender-parity-ledger.md：第277轮节（BLOBFILE 同款）。
- docs/tracks/tr-render.md：前沿 R277 行置顶（动态锚第一条前沿行〔R275 行〕1:1 前插·未触区字节恒等断言内置）。
- docs/EVIDENCE.md：E-0291 行增补列尾 token「；BAND7（R277）」（格 108→120≤160·段全≤50·CR 总数守恒 397·恰一行差恰一格差断言；基＝NOTIFMGR 77ba2b1ea token 现读·尾接 OSTCPHOST 之后）。
- 号位：R277（R276＝同批 RENDER-OSTCPHOST-W·班中已落库 63c1fccdc·其沿留七件承 R273 清单与本面清单外七件零交集）；注记六十五（调度令既定域六十四＝班中 NOTIFMGR 77ba2b1ea 先落库保号＝让号改取六十五·六十五零占用 build 现读核）。
- 工作件（不入仓）：.local/render-band7-ev-r277/（recon.py→facts.json→gen_probe.py→blob/×4·blobs_meta·isotree/iso-target/iso-tmp 隔离树）。

## 关键机读结论（详见注记六十四与摘要）

- 七件 extent 与 R272 LAYOUT 逐字段 live 恒等（零重证复钉）。
- 68B×3＝容量增长包装：容量门→旗门→[edi+0xc] 门→E8@0x21 阈值 helper（六靶之一组 {0x6f15e890/0x6f15e8d0/0x6f15e910}＝57B×3 同序言族步距 0x40·cmp imm {0x10/9/0x15} 互异）→div 对齐取余向上取整→E8@0x39 增长体（{0x6f164ec0/0x6f164f40/0x6f165110}＝584/456/319B·f40∈ec0 共享尾端 0x6f165108 紧邻子界形·110 尾+post_cc1==带 Front back_cc1 链闭合）。「两 E8 靶逐件异址」机读定谳＝六靶全异址；族内差＝E8 rel32 操作数逐件 2/4 字节差（R272 FDIFF join）。
- 26B＝容量门 ja 侧改参出帧 E9@0x11 尾跳 0x6f164f40（复用 2a0 同靶）两出口形；6B＝差值叶子；33B＝arg∈{0,1} 双臂调 0x6f15fc50/0x6f15fcb0（共享尾端子界对）；37B＝arg∈{1,2} 双 vt 槽 call [eax+0x14]/[eax+0x10]（零直调零 IAT）。
- census 三通道×7：五件全零＝静态孤儿带形（运行期通道未证＝他机沿留）；600/630 各一 .rdata dw 槽（函数→槽单向事实·表域槽位语义域窗沿留）。
- 新登记 callee extent 八件（登记不展开）：0x6f15e890/0x6f15e8d0/0x6f15e910（57B×3）＋0x6f164ec0（584B）＋0x6f164f40（456B）＋0x6f165110（319B）＋0x6f15fc50（312B）＋0x6f15fcb0（216B）。

## 验证结果

- 探针：**83/83 SELF-CHECK ALL PASS**；--write 双跑＋--check 复跑同哈希 sha256 5ae7cc28f013454596becec5854cab907235d30aaeda6c649a390827dad62402。生成期检查侧红两笔（OUTB 比对含 target_insns_n 冗余键＋间接 kind 未滤；57B imm 字节读位 +8 误＝cmp 指令界在 +6）全 builder 侧，机器读数零改动。
- evidence_index_format：隔离树实测＝**6 passed 0 failed**（隔离树＝git archive HEAD 77ba2b1ea＋本窗四 blob overlay·独立 target/tmp·跑前跑后 docs 四档 sha256 对拍 IDENTICAL；两 warning 系他窗 audio/notif_upstream 既有零触碰）。
- 全量未跑（多窗口令）。本刀纯取证零码，无 cargo 触及面（EVIDENCE 触及走 evidence_index_format 定向）。

## 未决项与沿留移交（R278 起·按需域窗）

①八件新钉 callee own-body 逐句（另刀）；②600/630 dw 槽表域归容（E-0231 vft 表窗·另刀）；③七件消费面归容（E8/E9/dw 三通道零·运行期通道他机承原样）；④R272 清单①②③⑤＋R269/R271 沿留余项承原样。**R272 沿留移交④就此闭合。**

## 对账与班中基点

调度签发基点 044e3325b；开工 fetch HEAD==b32073235（render 线 ea6dde866/b32073235 已先落＝本面基准注记六十一在基）；班中基点前移五笔 {c6e13253b（AUDIO-NOTIF9-EV audio 轮 115＝e0291 注记六十三＋EVIDENCE E-0291 行迁档形重构＝同档异节/异行零触碰）→3ae33c2a6（battle 台账行）→e7e089793（BATTLE-OVR340-W battle 写码＝E-0335 行异行零冲突·crates 零交集）→9e75cdb12（battle 任务记录）→63c1fccdc（RENDER-OSTCPHOST-W render R276 写码＝e0291 消费注记十一＋E-0291 行增补列 OSTCPHOST token＋tr-render R276 前沿行＋台账 R276 节＝同档异节/异行零触碰）→77ba2b1ea（AUDIO-NOTIFMGR-EV audio 轮 117＝e0291 注记六十四〔占本面既定域＝本刀让号改取六十五〕＋E-0291 行 NOTIFMGR token＝同档异节/异行零触碰）}＝零行为交集＝共享档 blob 自落位前一刻 HEAD blob（77ba2b1ea）现读重建·显式 --base（第一版 blob 曾基于 9e75cdb12·R276/轮 117 两度落库甩基＝两度整组重构造＋让号一笔）。台账末节现读 R276＝取 R277；tr-render 动态锚第一条前沿行＝R276 行；e0291 基 blob 尾有终止符（OSTCPHOST 笔已补）＝tail_fix 未触发。盘面他窗在途件（sdbhost20 系 M＋audio-hitcc M＋q2sub 残留）零触碰零卷入。
