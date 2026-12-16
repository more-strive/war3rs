# 任务记录：RENDER-MTX2-EV（render 线取证窗·worldrender 台账第 119 轮·2026-12-16）

## 目标

消费 worldrender 台账 R116（RENDER-MATRIX-EV f1a67e4f）沿留移交本窗新增面⑦⑧⑨⑩（限 e0302 域件）：
- ⑦ FUN_6f0a3a10 17 上游站逐站回调实参值
- ⑧ uber 精灵 +0xc0/+0x108 直接写方（寄存器间接/他带通道）
- ⑨ FUN_6f784350 双带实例拷贝体全形
- ⑩ c280 附件带记录布局全图 +0..+0xc3

纯取证零码窗；零 REA job（桥冷＝零桥 capstone 通道）；零 War3.exe 启动/attach；零视觉判读。

## 对账与取号

- 开工 fetch 后 HEAD `25a7f208`＝origin/main 同点＝调度基点同点；前身 RENDER-MATRIX-EV（sess_ff434e05）ListSessions=idle 已收班（R116 f1a67e4f）无复活撞车。
- 台账末节现读第 117 轮（工作树 1948 行陈旧基＝BLOBFILE 不回写坑，改从 HEAD blob 1976 行现读）＝四件未被消费＝顺延取号 R118。
- 班中 RENDER-TAIL-EV（sess_b7787344）续棒落 R118（e0264 增补十七·6161131a·前沿行第 118 轮·与本窗 e0302 面零交集）＝按「先落库保号、后到让号」本窗让号改取 **R119**；落位基点＝落位前一刻 HEAD `4f010248`（班中他窗另落 ee1906e5 menu R426／b730477e battle R407／4f010248 battle R408 四笔全异台账）。
- 前身留盘件：`probe_render_matrix_ev.py`/`render-matrix-ev.txt` 在档为 R116 既有产出（非死窗残件），本窗引用不重证。

## 证据 ID 与资源依赖

- E-0302 各轮事实（第 62 轮㉗–㉚／第 112 轮㉜–㉟／第 114 轮㊱–㊳／第 116 轮增量一–五）＋R116 S6b/S6c 摘要表。
- 在档引用：e0134 L22-23（FUN_6f0a3a10 参数位）/e0169 L102/e0295 事实⑬/e0297 L236·L430·L451/e0321 L47/e0333 L294·L491。
- 本窗新事实：e0302.md 增补节事实㊵–㊹（探针 298/298）。
- REA 依赖：零（零桥 capstone＋PE 直读；Game.dll sha256 探针内置断言 `e04d1716…0c3a`）。

## 实现范围（取证面定谳）

1. **事实㊵ FUN_6f784350 动画对象拷贝体全形**：192 条 ret 4；头段 FUN_6f784260 83 条（[+0x44] 数据段指针直接共享不复制）；九带段步长谱 {+0x78:0x38, +0x80:0x7c, +0x94:0x80, +0x9c:0x8c, +0xa4:0x74, +0xac:0x38, +0xb4:0x40, +0xbc:0x10, +0xc4:0x10}＋尾直接 dword {+0xcc,+0xd0,+0xe0,+0xe4}；E8 恰 2。
2. **事实㊶ 数据段/动画对象双带拓扑**：工厂 FUN_6f7855c0（267 条）双产物 esi=数据段（[+0x78]=FUN_6f786e30 0xdc／[+0x80]=FUN_6f787300 0xdc）＋edi=动画对象（vt 0x6fa5d038；[+0x78]=FUN_6f787c20 0x38／[+0x80]=FUN_6f7879b0 0x7c／[+0xac]=FUN_6f786f20 0x38）；[动画+0x44]=数据段指针写站 0x6f7858e7；0xdc 分配器双体 n×0xdc+4 数组头计数（槽=元素区跳头＝c280/c2f0 0xdc 迭代正面对合）；R116 增量一「工厂双带」宿主张冠李戴勘误候选（登记不翻原文）。
3. **事实㊷ 附件带记录布局全图**：ctor FUN_6f781a30（13 条·基类 arg=7·vt 0x6fa5cfb8·+0xd8=-1 哨兵）＋基类 FUN_6f781fb0（21 条·E8 恰 8 子类族·+0xb0 子类型码／+0xac 附件槽索引／+0x58 byte 锚）＋次基类 FUN_6f782310（28 条·三段模式）＋dtor 尾 FUN_6f783db0（55 条·六指针槽）＋附件 dtor FUN_6f783830（63 条）；cdd0 定位块读法与 ctor 初值全对合；相机记录 FUN_6f781010/FUN_6f782d30 顺带。
4. **事实㊸ 17 上游站逐站回调实参值**：0x6f765130×4＋参数化透传×1（0x6f0a3911）＋实际 0×12（与 R116 S6b 七站直读表并立）。
5. **事实㊹ uber +0xc0/+0x108 写方**：ctor FUN_6f180800（205 条·slot 表 9 站）；+0xc0=slot1 子对象 [+0x1c,+0x28)（ctor movq 清零）；+0x108=slot4 子对象 FUN_6f180270（18 条）[+0x1c,+0x40) 3×3 单位矩阵初值＝唯一写方 ctor 字节级；运行期五通道全库 0 命中（disp {0x108,0x10c,0x110}／SIMD 块覆盖 0x100／lea 0x108／Draw 四体／slot1 vt 族）；R116 普查盲区修正（ctor 在普查区域外）。

## 未决项（沿留移交第 120 轮起）

① 附件记录中间区 [+0x59,+0xa8) 写入体（消费侧填充面·按需）② +0x24/+0x40 未清域与相机记录 [+0x24..+0x6f) 同性质域写方（按需）③ slot1 子对象 vt 0x6f96476c 全 16 槽函数族与 +0xc0 运行期间接写方（按需）④ FUN_6f7841e0/FUN_6f785920 拷贝编排两体与 0x6f7884xx/0x6f7889xx dtor 侧对称四体（按需）⑤ FUN_6f781dc0 与基类 7 子类 ctor 体级（按需）⑥ R118 沿留①–⑦原样接转（e0264 域·零触碰）。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_render_mtx2_ev.py`：`--write` 首跑 284/298（14 红全自身钉值缺陷：extent 尾值誊抄 9＋站址誊抄 4＋push 操作串前缀剥离缺位＋sub 段地址换算公式错＋两站体级滑窗断改局部窗＋cb0 计数含 esi 站），逐笔真字节修正后 **298/298 PASS**。
- `--write`／`--check` 双跑同哈希 sha256 `89d843d4221eacdc8dd8fe9ff6cc35cc98dafc8e111655da08539826c7a24065`；摘要 `evidence/summaries/render-mtx2-ev.txt` 9319 字节纯 LF。
- 纯取证零 crates（cargo 门不适用）；evidence_index_format 未跑（EVIDENCE.md/TRACKS.md 索引 token 零触碰）；**全量未跑（多窗口令）**。

## 文件面

- 新件：`evidence/parsers/probe_render_mtx2_ev.py`、`evidence/summaries/render-mtx2-ev.txt`、`.zcode/plans/render-mtx2-ev-20261216.md`（本件）。
- BLOBFILE 尾追加（显式 --base＝落位前一刻 HEAD `4f010248`）：`docs/evidence/e0302.md`、`.zcode/plans/worldrender-parity-ledger.md`、`docs/tracks/tr-render.md`（前沿行第 119 轮置顶·第 118 轮降前序）。
- 工作件留 `.local/render-mtx2-ev/` 不入仓；`crates/` 零触碰；他窗在途件零触碰零代修零卷入。
