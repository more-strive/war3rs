# 任务记录：RENDER-BAND7B-EV（render 台账 R278·续棒取证窗·零码）

- 窗口身份：war3rs 仓库 render 线取证窗续棒（上笔 RENDER-BAND7-EV R277 同窗续做），ZCode 派工体系窗（GLM-5.3-Flash），2026-12-20。
- 任务面：R277 节（本窗上笔）沿留移交①「八件新钉 callee own-body 逐句」＝e0291 增补取证注记六十六。纯取证零码。

## 目标与范围

R277 新钉八件 callee own-body 逐件 extent 复钉 join＋全 SEQ（754 条）＋census 三通道×8＋出站通道解析＋57B 族差重导落档：{0x6f15e890/e8d0/e910 57B×3·0x6f164ec0 584B·0x6f164f40 456B·0x6f165110 319B·0x6f15fc50 312B·0x6f15fcb0 216B}。沿留②（dw 槽表域归容）＝同批 RENDER-DWSLOT-EV 面·本刀零触碰；沿留里「另刀/他机」件不取。

## 证据 ID 与资源/REA 依赖

- 消费：R277 注记六十五（probe_render_band7_ev.py PIN ast 机读提取＝TARGETS 八件＋EXT 七件 join 基准）＋R272 band12 PIN＋R269/R275 垫带指纹（0x6f120628 sha 9a5157c1 逐位 join）＋e0053（#403 free）＋R217/R275（#401 alloc·桩带谱系）。
- 查库命中（引用零重证）：E-0341（FUN_6f15e890/FUN_6f164ec0＝FUN_6f163ad0 TSGrowableArray<16B> grow callee·**本窗 census 站 0x6f163ae6∈FUN_6f163ad0 调 e890＝既档 callee 关系机读直证**）；e0313g（0x6f15fcb0 站级引用·与本窗 E8 机读并立如实注记不归一）；R268 B800（哨兵臂同谱形）＋R265（ws2_32 序号名机读先例）＋R269/R273（0x5b4 量纲/R273 沿留①域）。
- 资源：Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 J0 复核）。零新 REA job（零桥 capstone＋PE 直读）；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 crates。

## 关键机读结论（详见注记六十六与摘要）

- 八件 extent 与 R277 PIN 逐字段 live 恒等（零重证复钉）＋subs 增量登记（e890/e8d0/e910 各 1·ec0 1·fc50 4·fcb0 3）。
- **57B 三件正名＝容量规范化原语**（arg≥imm→[ecx+0xc]=imm 钳顶／<imm→向上取 2 幂·cmovb）＝族差恰 3 字节 imm×3 {0x10/9/0x15}@{0x8,0x2c,0x31} 重导定位（R277「阈值 helper」读法收窄）。
- **Storm 桩带既档域勘正＝R277「新钉靶」三件正名非函数**：ec0/f40/110 直调通道 E8 全打桩带 {0x6f12062e=Storm!#405 桩2（slot 0x6f94e67c 机读·语义 UNPROVEN）·0x6f120628=#401 alloc（slot 0x6f94e678·R269 指纹逐位 join）·0x6f1205ce=#403 free（slot 0x6f94e5c8·e0053）}＝slot/名/同尾 0x6f120766/R269 指纹四重＝桩带内点 canonical walk 伪 extent·PADBAND 形态学承档＝「分配-拷贝-释放」形（movdqu 16B 拷贝·标签 0x6fb80bd0/0x6fb80ac0/0x6fb80c48 三枚机读·内容语义不猜）＋0x1c/0xc 步长摘链重排循环＋二次扩容臂。
- 0x6f1678c0（67B/29 ret_cc）＝本刀唯一真新 extent（110 两站调·登记不展开·沿留另刀）。
- fc50 四臂合装（recv 臂 WS2_32!#16=recv 机读·0x5b4=1460 量纲 R269 join＋哨兵臂 R268 B800 同谱＋send 臂 #19/memmove＋节点微体）＋fcb0 三臂同构独走＝fc50⊃fcb0 直穿嵌套形（vs ec0⊃f40 ret4_nocc 子界形·两形态机械差如实）＝600 arg∈{0,1} 双臂分派 R277 既档 join。
- census E8 谱八件＋站窗/宿主候选机读落档；dw 全零×8（表域＝DWSLOT 窗承原样）。

## 实现范围（账目）

- evidence/parsers/probe_render_band7b_ev.py（新·99,217B·sha256 cdc2d9ab9f75716f3c9890522c5d7c1d66dd8640ef2293176060b6b096981af8·无 NUL·py_compile 过）＋evidence/summaries/render-band7b-ev.txt（新·7,194B 纯 LF·sha256 b494fa43747f4c23df574b9a6c470529e62f28d2460607fc2064ccd3cb8b4dbd）。
- docs/evidence/e0291.md：取证注记六十六（BLOBFILE 尾追加·显式 --base·基尾终止符在）。
- .zcode/plans/worldrender-parity-ledger.md：第278轮节。
- docs/tracks/tr-render.md：前沿 R278 行置顶（动态锚第一条前沿行〔R277 行〕1:1 前插·未触区字节恒等断言内置）。
- docs/EVIDENCE.md：E-0291 行增补列尾 token「；BAND7B（R278）」（格 120→133≤160·段全≤50·CR 总数守恒 397·恰一行差恰一格差断言）。
- 号位：R278（台账末节 R277 现读顺延·R277 沿留①本窗自续零撞号）；注记六十六（现读至六十五·零占用）。
- 工作件（不入仓）：.local/render-band7b-ev-r278/（recon2.py→facts2.json→seq_skeleton.txt→gen_probe2/2b→blob/×4·isotree/iso-target/iso-tmp）。

## 验证结果

- 探针：**79/79 SELF-CHECK ALL PASS**·--write 双跑＋--check 复跑同哈希 sha256 b494fa43747f4c23df574b9a6c470529e62f28d2460607fc2064ccd3cb8b4dbd。
- evidence_index_format：隔离树实测＝**6 passed 0 failed**（隔离树＝git archive HEAD f672c7c80＋本窗四 blob overlay·独立 target/tmp·跑前跑后 docs 四档 sha256 对拍 IDENTICAL）。
- 全量未跑（多窗口令）。

## 生成期检查侧红（全 builder 侧·机器读数零改动）

①PIN 行插位断 main（同上笔形＝def main 移 BODY 头）；②BODY raw 模板 NUL 字面量转义三层错（b"\\0" 输出反斜杠零→ws2 名解析全废；heredoc 吞反斜杠记忆坑复发两度）＝净重写 gen_probe2b（chr(92) 拼装 NUL 源码＋W32_LINE 预计算入 PIN）＋gen 自检入闸（emitted 无 NUL＋py_compile）；③57B slot_imm 读位差一 0x2d→0x2c（c7410c 三字节后 imm32 界）。

## 对账与班中基点

续棒令签发基点＝上笔 R277 落库 f672c7c80；开工 fetch HEAD==origin/main==f672c7c80＝班中基点零前移。台账末节现读 R277＝取 R278；注记现读至六十五＝取六十六（六十六/六十七零占用核）；tr-render 动态锚＝R277 本窗上笔行；件名谱 band7b 零占用；同批 RENDER-DWSLOT-EV 预占沿留②＝本刀零触碰其面；盘面他窗在途件（sdbhost20 系 M＋audio-hitcc M＋q2sub 残留）零触碰零卷入。

## 未决项与沿留移交（R279 起·按需域窗）

①真新靶 0x6f1678c0 own-body 逐句（67B/29·另刀）；②FUN_6f163ad0 own-body（E-0341 宿主·另刀）；③新 E8 站宿主归容 {0x6f165931/0x6f16594d∈R273 沿留①域·0x6f16196b·0x6f163ae6/b36/afe/b4e}；④dw 槽表域归容＝DWSLOT 窗承原样；⑤八件消费面/运行期通道＝他机承原样；⑥R277/R272/R269/R271 沿留余项承原样。**R277 沿留移交①就此闭合。**
