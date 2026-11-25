# 任务记录：菜单台账第 45 轮——菜单像素面亮度链取证窗（E-0303）

日期：2026-11-25。性质：纯取证窗（零行为代码、零 War3.exe 启动/attach）。

## 目标

按任务书六问（按价值序），把第 44 轮判读「部分达标」的残差 1.3–2.5× 归因到证据：色基条目写方（Q1）、帧字节数组写方（Q2）、Background 层 alpha 0.5 去向（Q3）、菜单路径灯光/雾+shading 去向（Q4）、趟记录四域↔HMATERIALDATA 对接序（Q5）、菜单带混合档绑定站（Q6）。前三问必答、后三问做到闭合或「有搜索空间证据的负结论」。

## 开工核对

- 基点：main `29173344`（=origin/main，`git fetch` 后 merge-base --is-ancestor 通过）。
- 基准身份：War3.exe `487622df…e5e0f2`、Game.dll `e04d1716…09d0c3a` 与 EVIDENCE 逐位同（实测）。
- 工作树：仅 `.gitignore` 一处修改（任务书已知他窗在途，不碰不提交）；worktree w45/w46 为 prunable 陈旧残留（不动）。
- 号位：索引最大 E-0302，本窗新条目=E-0303（开工全库 grep 零命中）。

## 证据 ID 与 REA 依赖

- **新登记：E-0303**（docs/evidence/e0303.md；索引行+TRACKS TR-RENDER 三处挂号）。
- REA：共享热桥 driver pid 26348（8 job 26 调用全零 isError、零切桥零冷桥）：
  - job a `job-e0303a-brightness-writers.json` → `out-20261125034812-e0303a-brightness-writers-6tdt.json`（sha256 `7e6f591b…fb17e`）
  - job b `job-e0303b-frame-alpha-readers.json` → `out-20261125035058-e0303b-frame-alpha-readers-xg3f.json`（`e056b375…b1ea10`）
  - job c `job-e0303c-registration-fmt.json` → `out-20261125035322-e0303c-registration-fmt-xmss.json`（`8f495679…102ef2`）
  - job b2 `job-e0303b2-alpha-reader-sites.json` → `out-20261125035323-e0303b2-alpha-reader-sites-j1i8.json`（`93972769…2af81`）
  - job d `job-e0303d-reader-bodies.json` → `out-20261125035820-e0303d-reader-bodies-a9o5.json`（`cb90fcb5…9d1a1db`）
  - job b3 `job-e0303b3-frame-readers.json` → `out-20261125040108-e0303b3-frame-readers-2050.json`（`875bf0ad…a292d9b`）
  - job b4 `job-e0303b4-reader-bodies.json` → `out-20261125040141-e0303b4-reader-bodies-c5x4.json`（`396a38cf…490f`）
  - job e `job-e0303e-matreg-chain.json` → `out-20261125040701-e0303e-matreg-chain-1vcd.json`（`31c213d0…4c18`）
- 零桥复读（不重投）：约 25 体分布在 e124b/e0276k/e0276l/e0276t/e0276a3/e0223c/e0223d/e0234b/e0234k/e0234m/e0234u/e0251_d/e0282d/e0283c/e0274c/e0274e/e0274g/e0276c/e0276h/e0276p/e0295ad/e0295ah/e108b/e146d/e146e/e134b/e235ac/e235af（详见 e0303.md 查库先行节）。
- 解析：`evidence/parsers/probe_e0303_extract.py` v1（dump 定点提取 + `--summary` 41 断言）→ `evidence/summaries/e0303-brightness-chain.txt`（**双跑同 sha256 `c6f58431546df1253497844140a569c4d909962704123c7b2f732cbcfdc970d0`**，stdout 双跑逐位同）。

## 六问结果（详证见 e0303.md 事实①–⑥）

1. **Q1 闭**：色基条目 {BGRA 基色，×B/×G/×R 标量} 初始化=FUN_6f12ae10 恒等白（标量四环族零写方=恒等）；逐帧写方=c3d0→b710/b7a0（KGAC RGB+基alpha×KGAO 的 A）与 c360→c700（另一 0x10 步带，对象图未拼死=未决②）。菜单语料=恒等白 ⇒ 色基面不是残差来源。
2. **Q2 闭**：帧字节数组写方=FUN_6f77c440（KGAO→量化→[node+0x50]+趟+0x1c 同位）；层 alpha 走色基+0xc 相乘路；KGAO 双重施加在语料 {0,1} 下不可分辨=登记。
3. **Q3 闭（双否证）**：FUN_6f0a3930 写 +0x1a8=0.5 原值（e0233②「1/x」勘正）；读者面 disp32 全 .text 扫描（837 命中逐一定性）=模型带零真读者+帧带六命中全他类 ⇒ **帧 alpha 0.5 不进模型带亮度链，逆数 2.0 候选死**。残余=精灵态机/Color 偏好施加链（运行期面）。
4. **Q4 静态闭+运行期面**：菜单链 17 体零灯雾写方；使能六段 bit0=GL_LIGHTING/bit1=GL_FOG；ctor 缺省 +0x388/+0x504=0x7f、8 灯镜像 0、灯源/雾参数/环境块初值静态不可判；shading 去向未锚（注册链 callers 空）。探针配方=[DAT_6fbc5420]+偏移集（e0303.md 事实④）。
5. **Q5 闭**：FUN_6f12b100=趟记录 append（0x2c 步初值 {0,0,0,-1,-1,0,0,0,0,10,10}）+FUN_6f1263c0 七域覆写；+0x1c=帧字节偏移（判读刀「趟记录[0]=门数组指针」改述）；+0x20 bit0=filter&1（写消两证合一）；+0x00=注册EDX=混合 fmt。
6. **Q6 闭（唯一静洞）**：槽38 record=槽带条目基址（asm 0x6f13a2db..312 逐指令）→ctx+0x38c..0x3a0；predraw=GL 名直绑+MODULATE+fmt 混合对；菜单带不经 6f704950/6f737xxx；**fmt=注册站 EDX（实值静态不可达=唯一静洞）**，运行期探针=ctx+0x3a0。

## 未决项（移交）

见 e0303.md「未决项」①–⑦；要点=①注册站调用方（混合 fmt 实值+帧字节偏移分配，运行期探针首选）②[ctx+0xc4] 带对象图拼接 ③标量族外写方 ④运行期三值班（混合档/灯雾初值/环境块+kgac 色值——只读探针需用户批准口径）⑤精灵态机/Color 偏好施加链 ⑥趟记录 +0x24/+0x28 与 UV 覆写体。

## 实现范围

零 `crates/` 改动（纯取证）。产物=evidence/{jobs×8, raw×8, parsers/probe_e0303_extract.py, summaries/e0303-brightness-chain.txt} + docs/evidence/e0303.md + docs/EVIDENCE.md 索引行（302 条）+ docs/TRACKS.md TR-RENDER 挂号 + 台账第 45 轮节 + 本记录。`.local/e0303/` 为过程工作区（提交前清理可再生部分）。

## 验证结果

- `./war3rs.ps1 test -Suite evidence_index_format`（单套件）实测绿（见收尾命令输出）——零码改不重跑全量门。
- 摘要断言 41/41 PASS、双跑同哈希（stdout 逐位同）。
- 8 份 raw subject 全部钉 Game.dll `e04d1716…`（探针锁死，subject.digest-all-target PASS）。

## 红线遵守

未改第 44 轮判读规则与门槛（D 收口口径留用户裁决）；证据不闭合处全部写未决（混合档实值/灯雾初值/态机施加链/对象图拼接），无猜测回退；e0233②「1/x」与 e0290 判读刀「趟记录[0]」两处为**证据改述/勘正**（引用定案写回原档语义域，不改历史档正文）——实际勘正登记在 E-0303 详情档与索引增补列，e0233.md/e0290.md 原文未动（归属窗回写惯例，两窗均为本窗已闭环面，故直接在 E-0303 载明勘正语义）。

## 卷入实录（2026-11-25 14:1x 补记，收班推送前）

- 提交 9868b812（本窗）经工作树路径提交 EVIDENCE.md/TRACKS.md 时，扫入 **w43a 窗在途** 的
  E-0300 行增量（EVIDENCE 开发列一行/TRACKS 可写刀前缀+待取证行②+前沿行②）——提交前
  diff 核对（12:2x）时其增量尚未落盘，提交瞬间（12:34）竞速卷入；e0262 同族事故第 N 起。
- 处置实录：先按 e0262 先例构造对切 blob 走 CAS amend——**CAS 前置校验失败（main 已前移）**
  拦住过时操作；随后确认 w43a 已自落完整提交 **030bc9de**（14:14，E-0300 第二批消费刀+
  e0300.md 消费注记四+band2 套件 8/8+全量 EXIT=0）——被卷入行=对方已收口完整成品的登记面，
  **按纪律干净退场**（不回滚不 amend 不 reset，留对方 git log 自见）。护栏教训：对切 amend
  的 CAS 前置校验（rev-parse 复验）必须先于 blob 构造——本次 blob 构造在前、CAS 在后，
  幸被拦住；后续配方=先 CAS 前置、后构造。

## 补刀三发（收班后静态穷尽，2026-11-25 14:4x）

- 收班报告后补走 xrefs/指针扫描通路（Q6 唯一静洞的剩余搜索空间）：3 job（f/g/h）全零 isError。
- **工具可信度对照**：xrefs 对 FUN_6f1263c0 返 0，但 FUN_6f12a6a0 体级直呼它（E-0290+本窗双证）⇒ xrefs 通道带内不可信，其负结果作废；procedure_callers（E-0290 证明可用）+search_bytes（裸扫描可用）的负结果有效。
- **负结论升级**：FUN_6f12a6a0 可达面双零（callers ∅ + 地址字节全镜像三段 ∅）——混合 fmt 实值静态通道穷尽，运行期探针=唯一剩余通道；落码契约口径不变。
- 验证：evidence_index_format 重跑（见收尾输出）；提交=本补节+e0303.md 增补+台账补刀行。
