# 任务记录：BATTLE-IDXWRAP-EV（battle 台账 R610·纯取证零码）

- **日期**：2026-12-20　**窗口**：ZCode 派工体系取证窗（GLM-5.3-Flash·轮询调度派出）　**线**：battle（E-0335 域）
- **调度基点**：HEAD==origin/main==3fbc174f6（开工 fetch 一致）；班中基点前移一笔 19eae0e08（BATTLE-KNIFEPACK-EV 对账包卷窗 R611·姊妹窗·明文让号 R610 归本窗）

## 目标

R609 节沿留移交②兑现＝FUN_6f26dbb0 索引包装族 own-body 体级逐句（含后继 0x6f26dbd0 体 0x6f039900 调站）。取证窗只铺指定子系统面，零码零桥 capstone＋PE 直读，零新 REA job。

## 证据 ID 与资源/REA 依赖

- 查库先行命中（引用即闭）：e0335.md AFB0-EV R609 读法差③（census 站 0x6f26dbc1 宿主＝FUN_6f26dbb0 索引选节点包装）＋probe_e0340_camdeep_ev.py census host 机读 extent [0x6f26dbb0,0x6f26dbca)＋e0340 ⑤ afb0 census 全谱（E8 116 站/62 宿主）＋e0340 既钉 df60 extent/count/kind＋e0248:33/e0254:82 格选择器读法（id*0x10+this+0x3c/+8）＋e0313:211 TIME_OF_DAY 键 2＋e0147:71/e0266:93 FUN_6f2831b0 族＋e0245:34 0x6f039900 写原语＋e0213:71 getter 臂序。
- 空洞成立：0x6f26dbb0/0x6f26dbd0/0x6f26df40 与 0x6f26dbf0..df90 带件全库零 own-body＝本窗执行。
- REA job：零（零桥 capstone＋PE 直读）。Game.dll sha256 e04d1716…0c3a 动前实跑一致。

## 实现范围（全部落档不落码）

1. **索引包装对 own-body 全 SEQ**：FUN_6f26dbb0 [0x6f26dbb0,0x6f26dbca) 26B/10 条 ret8+cc(6) pre_cc11 sha 8469be2b…df5（float 格 idx 写包装·容器基 this+8·idx<<4 内联·站 0x6f26dbc1→afb0）；0x6f26dbd0 [dbd0,dbea) 26B/10 条 ret8+cc(6) pre_cc6 sha f255d1af…bc（int 格 this+0x3c·站 0x6f26dbe1→9900）。＝e0248:33/e0254:82 格选择器算术内联机读 join。
2. **getter 形第三件**：0x6f26df40 [df40,df58) 24B/9 条 ret4+cc(8) sha 9843bd7a…5f（getter 0x6f2676d0(2)→afb0＝TIME_OF_DAY 键 2 float 格写·e0313:211 join·与 e0213:71 臂同式样独立包装体）。
3. **caller 谱三通道**：dbb0 E8/E9/dw 全零＝静态零引用（注册域窗沿留）；dbd0 E8 恰 1 站 0x6f28325d∈FUN_6f2831b0（317B/106·站 idx54·装配 idx=v 双同源 ebx·e0147:71/e0266:93 出站命令骨架 join）；df40 E8 恰 5 站五宿主归容全钉（0x6f35ce90/0x6f531506/0x6f540530/0x6f544600/0x6f547400）。
4. **站窗 join**：0x6f26dbc1（dbb0+0x11）before/after 双窗逐位＝R609 读法差③ join＋probe_e0340 census 机读 extent 四重恒等。
5. **族带 census 总表**：0x6f26dbb0..0x6f26df90 26 件 extent/条数/kind/sha/E8 全钉（五胞胎 22B sha 全同 1676e774…／0x6f877 系接口带五目标／四件 15B 尾跳桩／dd10 114B／de20/de60 定时器域对／dea0 零 E8／dee0 FloatListener 订阅 join／df20 清位／df60 SetTimeOfDayScale e0340 既钉三重 join 零重证／df90 374B TIME_OF_DAY 大核 E8 恰 10）。

## 验证结果

- 探针 evidence/parsers/probe_battle_idxwrap_ev.py **397/397 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 b84d02a6cbafc52d1f6f2ab168bb04fdb34d9d02b720e872a062f2c58d5b306e；摘要 evidence/summaries/e0335-idxwrap-ev.txt 4779B 纯 LF；探针 sha256 c672b8e334480c33e8b38e8a36eaa9977c87245689b2a25166f008a44caab4ca 27842B。
- 生成期检查侧红三笔全 builder 侧（S8 band sha 首版 16 位占位＝facts_full 机械全读回填／S1 dbb0 pre_cc·prev_tail 首轮转录看串行＝逐字节单点重读定谳 dba0=e5·尾指令 c20400@[dba2,dba5)·cc 墙 11B／next_prologue 断言读位错修读位）＝机器读数零改动·file offset 直读三方对拍裁决。
- docs/EVIDENCE.md 触及：修改证据索引行＝加跑 cargo test --workspace --test evidence_index_format（blob 回灌工作树后）。
- **全量未跑〔多窗口令〕**：只跑本刀定向验证（探针自检＋evidence_index_format）。

## 落库账目

- docs/evidence/e0335.md 增补 IDXWRAP-EV 节（BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base·前缀恒等断言·KNIFEPACK 包卷节在基零触碰）
- .zcode/plans/battle-parity-ledger.md R610 节（同款）
- docs/tracks/tr-battle.md 前沿 R610 置顶（动态锚第一条前沿行〔R609 行〕1:1 前插·未触区字节恒等断言·零可写刀挂载〔纯取证面〕）
- docs/EVIDENCE.md E-0335 行增补列＝早段瘦身迁详情档一笔（「READYCALLEE/OVR_CENSUS（R600/601）」删＝承载＝e0335 增补 READCALLEE-EV R600/OVR-CENSUS-EV R601 两节头＋台账节在档机械核·R264 先例形）＋尾 token「；IDXWRAP（R610）」＝格 155→136≤160·段全≤50〔max 43〕·混合行尾档行级字节替换·CRLF 终止保留·CR 总数守恒 397·恰一行差恰一格差断言·KNIFEPACK（R611）段在基零触碰
- evidence/parsers/probe_battle_idxwrap_ev.py＋evidence/summaries/e0335-idxwrap-ev.txt 两新件（PATH=blobfile 等号形）
- 工作件留 .local/battle-idxwrap-ev-r610/ 不入仓

## 未决项（沿留移交 R611 起·按需域窗）

①0x6f877 系五目标接口域＝带形登记不展开 ②五胞胎 22B setter 语义域 ③0x6f26dea0 零 E8 间接通道域窗 ④0x6f26df90 TIME_OF_DAY 大核逐句（e0313 既有读法 join 域）⑤dbb0 静态零引用通道＝注册域窗沿留（运行期注册通道未证）⑥R609 清单①e0213:71 站节点身份＋③R608 清单①③④⑤⑥⑦⑧承原样。**R609 节沿留移交②就此闭合（索引包装族 own-body 全 SEQ＋caller 谱＋族带总表落档不落码）**。本刀落库即收班不自任接续〔落库即补位制〕。
