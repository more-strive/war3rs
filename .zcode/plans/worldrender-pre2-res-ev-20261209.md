# PRE2-RES-EV 世界渲染线纯取证窗（2026-12-09，世界渲染台账 w44 第 52 轮）

## 目标

清账 `docs/evidence/e0326.md` 消费注记五（PRE2-HOST-W）沿留四件（零码纯取证）：

- ④ db20 kind 字节（节点 `+0xb0`）写站与值映射；
- ⑤ 渲染对象销毁/池回收站与 init 克隆（`FUN_6f132190`）vs 更新重建（`FUN_6f13e0f0`）两写站时序分工；
- ⑥ dt 生产方（`[ctx0+0x9c]+idx*0x8c+0x88` 写站）与初始化回调注册带 `FUN_6f05df90` 体级语义（批量点精确触发时机）＋序列钟接线必要性复验；
- ⑦ PRE2 纹理源精确施加站（安装体尾 `FUN_6f1a1310`（记录 `+0x1b0`）/`FUN_6f19ef80` 两站与 TEXS/replaceable 绑定，失败位语义）。

## 身份与基点

- `War3.exe` sha256 `487622df…e5e0f2`、`Game.dll` sha256 `e04d1716…0c3a`（`testdata/WarcraftIIIFrozenThrone/`，开工实算一致）。
- 开窗 HEAD=`2ba847be`（任务书示号一致）；班中三次推进：`063c7af4`（菜单线 CHAT-HIST2-W R157）→ 班末 `5363d22b`/`356cb31a`（对局线两笔）→ **`9271d7e9`（HEALTHBAR-EV 世界渲染第53轮，顺延认领并明记「第52轮＝PRE2-RES-EV 在途认领」＝本窗保号被尊重）**。共享档增量 blob 全部自 **9271d7e9** HEAD 字节构造（EVIDENCE CR=394／TRACKS CR=261 守恒；台账纯 LF）。
- 号位：开窗实读台账末节＝第51轮，本窗认领第52轮；提交前重读 HEAD 末节＝51→53（53=HEALTHBAR-EV），52 空位维持＝本窗节插入 51 与 53 之间。

## 证据 ID / 资源 / REA 依赖

- 消费：E-0326（增补二事实⑧–⑪、消费注记五）；查库命中并引用（零重复取证）：E-0302 事实⑳＋摘要 `e0302-billboard-emu.txt` K0 节（节点 `+0xb0` 写站/七子类 ctor/RTTI 表）、E-0180 事实⑤＋E-0313 增补 FXENV-EV6 §B（`FUN_6f057210→FUN_6f05df90` EvtSched 带体——本窗勘误候选三针对其「周期回调/period 1000.0f」读法）、E-0206（AUEvtContext 族/布防原语/boot 布防站）、E-0235 事实㉕㉙、E-0252 事实④（名→纹理装载器 `FUN_6f197450`——本窗勘误候选四针对其分类器 1/3 标注）、E-0274（PRE2 安装器 filter 观察复读）、E-0175/E-0127/E-0121/E-0272/E-0289（偏好链，增补二已引）、E-0035（`[0x6fbdabe4]` tick 全局）。
- 语料：本窗零语料读取（全静态字节面）。
- REA：桥冷实读（驱动未运行、队列 8→10 件他窗 status 探针）——不预热不投 job，全程零桥（capstone 直查＋全 .text 锚点函数枚举）。

## 未决项（开工时）

- ④⑤⑥⑦ 四件（见目标）；结果＝全部闭合（见下），沿留余额七项带界登记（见增补三「沿留余额」）。

## 实现范围

纯取证：零 `crates/` 触碰、零新 E-ID（增补三落 E-0326）、零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。文件面＝`docs/evidence/e0326.md`（认领块＋增补三）、世界渲染台账第52轮节、`docs/TRACKS.md` 台账索引渲染行第52轮段、`docs/EVIDENCE.md` E-0326 行开发/增补 token、本记录、`evidence/parsers/probe_e0326x_pre2_res.py`、`evidence/summaries/e0326x-pre2-res.txt`。

## 查库结论

- ④查库即中：E-0302 事实⑳＋`e0302-billboard-emu.txt` K0 节已在库钉「节点 ctor `FUN_6f781fb0(this,typeId)` 写 `+0xb0`、七子类 ctor 族与 RTTI 名」——本窗只补「MDX 标签→typeId」值映射链（上窗「全 .text 零直写＝块拷贝嫌疑」的假阴性机理一并闭合：写站是寄存器形 `mov [esi+0xb0],al`，立即数直写扫描天然零命中）。
- ⑥查库即中：E-0180 事实⑤＋E-0313 EV6 §B 已在库钉 `FUN_6f057210→FUN_6f05df90` 体级（EvtSched 源串/`FUN_6f05b360`/`FUN_6f05d5d0`）——但其「`FUN_6f05b360`＝周期回调注册、1000.0f=period」读法与 `0x6f0280e0` 一次性初始化体自相矛盾，本窗沿 `FUN_6f05ae90` 执行器/`FUN_6f05fca0` 启动体字节面改述为事件槽订阅（勘误候选三）。
- ⑦查库即中：E-0252 事实④已在库钉 `FUN_6f197450` 名→纹理装载器与 TGA/BLP 分型——任务书⑦指认的两站（`6f1a1310`/`6f19ef80`）字节面为生命段颜色/时间 setter（勘正），真纹理站＝安装体 `0x6f13e3c6/0x6f13e427`。
- ⑤无在库体级（增补二只有壳层拓扑），本窗全量补钉。

## 核心定谳

（全文见 `docs/evidence/e0326.md` 增补三事实⑫–⑮；此处仅列骨架）

- 事实⑫：kind 写站＋值映射链全钉，**HELP=0/LITE=1/ATCH=2/BONE=3/PREM=4/PRE2=5/RIBB=6/EVTS=7**；勘误候选一＝增补二事实⑩「case2=LITE」→实为 case2=ATCH、case1=LITE。
- 事实⑬：`+0x94` bit0x10=复杂体旗（基构造器实参）；主对象 W1（1261d0 分类器 1292e0 复杂/简单分叉；e790→13e0f0 唯一站 0x6f126113）vs 派生克隆 W2（130d90 init 序：785b30 动画克隆〔CAnimComplex_ `push 0x80`＝dt 写带门〕→132190 holder 克隆）；销毁＝vt[0] 1307b0→199af0 回收（旗 `+0x194|=0x100`）→vt[1] 池释放；勘误候选二＝增补二事实⑧「已有/首装支」→复杂/简单分叉。
- 事实⑭：dt 生产方＝`FUN_6f77a1e0`（三带全部槽写环；`dt=(now−[+0x4c])×[0x6fb6a7a0]`、写带门旗 0x80 内 ×0.001f）；`FUN_6f05df90`＝事件槽订阅（槽7=一次性启动 `0x6f0280e0`、槽4=清理 `0x6f027700`；`0x447a0000`=排序键非周期）；批量点＝调度线程启动事件一次性（增补二事实⑪「初始化相位」维持且字节化）；序列钟必要性复验维持。
- 事实⑮：真纹理站＝`0x6f13e3c6 FUN_6f197450`→`0x6f13e427 FUN_6f19efc0`（`[+0x18c]` 纹理引用＋24B 渲染态 `[+0x16c]`）；源＝`[doc+0x12f4]` TEXS 带（条目步 0x10c、旗@+0x108）；replaceable_id 安装体零读（42 项读集负结论）；分类器真式＝无`.`→3/`.tga`→0/`.blp`→1/其他→3（勘误候选四＝E-0252④ 1/3 互换）；失败返 0 且安装体无空判（可达性归 `6f0e37e0` 缺档行为＝沿留带界）。

## 验证结果

- 探针 `evidence/parsers/probe_e0326x_pre2_res.py`：**272/272 PASS**（修正七处站址偏移后），摘要 `evidence/summaries/e0326x-pre2-res.txt` 13,774 B sha256 `5b9d5176c413f5dfd42ebabe278840a818dc00430b47f0c621d4e11774a6ff97`，`--write`/`--check` 逐字节同，双跑 stdout 同哈希 `5b9d5176…ff97`。
- `evidence_index_format`：隔离树实跑（git archive HEAD=9271d7e9＋本窗三 blob＋e0326 工作树版叠加、独立 CARGO_TARGET_DIR、testdata Junction）读数见下（收班回填）：隔离树实跑 `cargo test --workspace --test evidence_index_format`＝**5 passed / 0 failed EXIT=0**（冷构建约 2 分钟；全量未跑〔多窗口令 2026-12-05〕，纯取证窗零 crates/）。
- 共享档 blob：EVIDENCE CR=394／TRACKS CR=261 守恒、台账纯 LF（149,877 B，52 节插于 51/53 之间）；`git show --stat` 核清单＝仅本窗五文件＋三共享档。
- 全量未跑（多窗口令 2026-12-05）。

## 未决项（收班）

- 沿留余额七项（增补三登记）：`6f0e37e0` 缺档行为、replaceable_id 绘制期消费、`1292e0` 四计数域命名、`77a720` 序列带插值体、`0x6fbb8960` 事件源与线程创建站 `6f05e410` 体、`19d6b0` 体、（⑦' 失败可达性）。
- 勘误候选四件待归属窗核定：增补二事实⑩（case2 标注）、增补二事实⑧（两支命名）、E-0180⑤＋E-0313 EV6 §B（周期→订阅）、E-0252④（分类器 1/3）。
- 写码契约 R-EV3-1..3 交写码窗（dt 生产转录／序列钟＝序列带区间时间／纹理施加语义）。
