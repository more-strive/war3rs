# 任务记录：BATTLE-CINEGATE-EV7（battle 台账 R578·纯取证零码）

## 目标

消费 battle 台账 R577 节「沿留移交」五件（R578 起·按需域窗，主面①）：①FUN_6f376360 746 条 SEQ 全展开（大体拆段）②FUN_6f67dc40 486 条逐支语义（伤害域窗）③0x6f3aa414 类名/vt 归属④0x6fbe349c 锁单元全域消费谱＋0x6f157790/0x6f158e90 域窗⑤FUN_6f3998d0/FUN_6f3b02f0 容器族原语 own-body。落档＝docs/evidence/e0328.md 增补五十三节＋台账 R578 节＋tr-battle 前沿行＋可写刀⑦＋E-0328 行增补 token＋探针/摘要两新件。

## 证据 ID 与资源/REA 依赖

- 母本：docs/evidence/e0328.md（增补五十二 R577 既钉面＋增补四十一~五十一各节 join 面）。
- 既档 join（27 token 机读·探针 E6）：e0262（DefineControlGroup／SelectControlGroup／wire 0x17 包装链）、e0213（路由器 0x40060064/0x40060066 臂·在局门·非进行局态门·列点击音 thunk·IsLiveAgile 门·UI 域 realize 总分派体·订单 id 发送体）、e0210（0x6f699da0→0x17 UnitDefineControlGroup）、e0336（vt+0x13c 死亡位取值器）、e0340（对象位置→相机跟随体·slot59·TRef 槽取·引用 append）、e0310（HeroSkill 0xd0020）、e0335（选择带公共助手·模式启用态查询）、e0250（FUN_6f1ccf30 校验）、e0165（GetTickCount/1000.0f）、e0264（FUN_6f668670）、e0067 摘要（OsTcp 初始化链含 6f157790）、tr-battle R577 行、ev40 摘要。在档 Ghidra 伪码 dump `evidence/parsers/_dump/e0260/0x6f376360.c` 与汇编走查逐支互证。
- 零 REA job（零桥 capstone＋PE 直读通道）；目标二进制 Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 S0）。

## 未决项（沿留移交 R579 起·按需域窗）

①FUN_6f376360 语义下游三体 {FUN_6f379b40 组唤回逐支（E8 caller 恰 1＝本体站 0x6f3768a5·extent 未钉）／FUN_6f39c5b0 4×4 表命中分派体 callee 深面 {FUN_6f3986c0(rec,0/1)／FUN_6f399230(rec,1)／常量 [0x6fa4a5d8]·[obj+0x154] 表身份·语义名}／FUN_6f3752c0 总分派体逐支（e0213 臂级在档·extent 本窗未钉）}②FUN_6f67dc40 伤害管线体 486 条逐支语义（伤害域窗·本刀未取）③0x6f3aa414 类名/vt 归属（静态不收敛维持·运行期他机）④键态/模态窗查询 FUN_6f0576f0 参数 {0,1,2,0x112,0x113} 业务名＋引擎键码 2 的含义（E-0009/E-0174 键码表域窗）⑤OsCall 带六宿主逐支（FUN_6f159c60 装入体 106 条／FUN_6f159b00 线程登记体 110 条／FUN_6f159730 calldump 转储体 69 条／FUN_6f1595c0 49 条／FUN_6f159dd0 21 条＝OsCall 模块域窗）⑥FUN_6f157790 其余 6 站四锁单元 {0x6fbe0c4c/0x6fbe2074/0x6fbdac08/0x6fbe34e8} 消费谱⑦FUN_6f1ccf30 [CPlayerWar3+0x98] 掩码字段语义名与 bit 序（[player+0x30]）⑧存储重分配原语 FUN_6f3a8c00 319B/117 逐支⑨ev40 摘要 `evidence/summaries/e0328-cinegate-ev40.txt`「1490B/486」笔误勘正落笔（真值 1498B·须重锁 ev40 探针哈希）。

## 实现范围（纯取证零码·零 crates）

1. **主面①真界勘正**：R577『FUN_6f376360 [0x6f376360,0x6f376cf6) 2454B/746』＝缝合假界——真界三分＝主代码 [0x6f376360,0x6f376bef) 2191B/634 条（sha 56915e49…·末条 ret 4@0x6f376bec 后随 nop 填充）＋数据岛 [0x6f376bef,0x6f376c60) 113B（nop＋switch 跳表 12 项 @0x6f376bf0＋字节映射表 56 项 @0x6f376c20＋cc×8＝线性解码 58 条伪指令）＋邻体 FUN_6f376c60 [0x6f376c60,0x6f376cf6) 150B/54 条（CSelectMode slot3 路由器 0x40060066 臂·E8 caller 恰 1＝0x6f3757df·e0213 既档独立函数）；根因＝默认 walk 的 ret/jmp 后「cc 或白名单序言」停止规则遇 nop 填充＋数据岛失效；真界判定四证（条件跳转目标集不交叉 44/6·独立序言＋caller·在档伪码 dump 亦止于主代码尾·跳表全落真域）。历史节原文不回改。勘正影响面声明＝R577 站 0x6f3769e4∈主代码真域不变／span sha 不变／沿留①口径更正。
2. **主面① SEQ 全展开**：主代码六段 SEQ 634 条（S0 69／S1 99／S2 225／S3 46／S4 41／S5 154）＋邻体 SEQ 54 条全钉；switch 派发全表（数字键→控制组号：0x30('0')→9·0x31('1')→0·…·0x39('9')→8；键 2→键态支；键 3..0x2f→default）；callee census（E8 直调 34 靶 64 站＋间接 6 站＋IAT 零＋全镜像 caller 计数表）。
3. **虚槽 ABI 精化与首录**：CUnit 基表 slot59＝0x6f668670 零栈参 ⇒ 体内 `push [ebp+8]` 实归 FUN_6f1ccf30 第二栈参；FUN_6f1ccf30 51B/17 own-body 首录＝玩家关系掩码位测试 `([CPlayerWar3+0x98]>>bit)&1`（掩码字段语义名待钉）。
4. **本体专有 callee 与控制组原语首钉**：FUN_6f2753f0 83B/38 控制组写入原语（组号域 10·每组上限 12 单位·[player+0x34]+0xDC+n×20）；FUN_6f272320 32B/12 控制组快照原语（+0x14+n×20）；FUN_6f39c5b0 367B/141 4×4 表命中分派体（语义名待钉）；FUN_6f371760 58B/17 32B 事件副本构造；FUN_6f34e180 15B/5 CGameUI+0x3e0 转发薄壳；另 16 件新见小体全 SEQ＋既档体 9 件 extent 复钉。
5. **逐段语义走查**：汇编 SEQ 与在档伪码 dump 逐支互证；业务名精化注记＝本体为 CSelectMode 0x40060064 事件总处理体（DefineControlGroup 只是其数字键支）；双击同组号 0.5s 内→镜头跳组主单位。
6. **余面⑤**：FUN_6f3998d0 554B/208 掩码哈希容器再散列扩容（`键 & [this+0x24]`＝R577「容量」记法精化为掩码）／FUN_6f3b02f0 245B/97 桶槽计数调整三臂原语／FUN_6f3b6290 67B/29／FUN_6f38e420 57B/21 全 SEQ（355 条）。
7. **余面④**：0x6fbe349c 锁单元消费宿主六体七站（全带内聚 0x6f1595c0..0x6f159e11）；FUN_6f157790 全域 E8 13 站五锁单元；FUN_6f158e90 零直调函数指针六站（全 push imm32）；CS 族 IAT 站普查 Init 7/Enter 67/Leave 98/Delete 15/InterlockedExchange 2；域归属勘正候选＝R577「EvtSched 全局锁单元」应读 OsCall 模块全局锁单元（'W32\OsCall.cpp' 断言串域锚）。
8. **余面③②**：0x6f3aa414 三通道零引用复钉、静态不收敛维持；FUN_6f67dc40 extent 1498B/486 复钉＋串锚四站，逐支语义未取沿留。
9. **可写刀⑦挂出**：控制组键派发表模型＋控制组写入契约常量（模型层先落·接线沿留）写入 tr-battle「可写刀」行。

## 撞号与基点

开工基点 e54f6090d（fetch 首试 TLS eof 瞬态·第二次成功·零前移）；取 R578（「第578轮」/`## R578` 全库零命中）。件名避让：`cinegate_ev7`／`cinegate-ev7` 谱已被旧世系 DOTA-CINEGATE-EV7 占用→新件走 `cinegate_ev41` 谱。班中基点前移四笔 {f7f97b9cb（RENDER-Q2TEARDOWN-W render R242）＋5d7588523／23faf45ac（MENU-MAPLIST8-EV menu R512）＋4f420c39e（MENU-CAMPLOAD-EV menu R513）}＝零撞号；消费面交集仅 docs/EVIDENCE.md 同档异列。四 blob 自落位前一刻 HEAD 真身构造（显式 --base，提交前重 fetch 再核）。

## 验证结果

- 探针 `evidence/parsers/probe_e0328_cinegate_ev41.py`：`--write` **222 PASS / 0 FAIL**（双跑）、`--check` **223 PASS / 0 FAIL**（含摘要哈希对拍），三跑同哈希 sha256 0438e56820b86f5e0e4b15b1d1bfc7ed300025331580c4cafd35908fac7fc3d3（摘要 `evidence/summaries/e0328-cinegate-ev41.txt` 8156B 纯 LF；探针 sha256 5eca9e8c291ab11ef340ed8d90f5b7c2a9876adf966b8c1f80204edfaa208a8b 86189B）。builder 机械生成零手抄（全部钉值自 Game.dll 字节重算，生成期交叉核对断言与 recon 独立脚本读数对合）。
- 断言有效性变异测试 10 组全红（主代码段 SEQ／邻体 SEQ／容器族 SEQ／跳表／字节表／census 站表／专有 callee 谱／锁单元引用站／IAT 站数／主代码 sha 各注入坏钉值必红）。
- `cargo test --workspace --test evidence_index_format`：**6 passed; 0 failed**，EXIT=0（Compiling 0）。
- 全量未跑（多窗口令）；纯取证零 crates 零 cargo 行为面。
- 盘面他窗在途件（sdbhost20 两 M）零触碰零卷入；工作件留 `.local/battle-cinegate-ev7-r578/` 不入仓。

## 公共代码复用查库（AGENTS「先查再写」）

纯取证刀，未新增控件/布局/输入/资源装载/数学原语/测试辅助产品代码；探针 helper 与 `probe_e0328_cinegate_ev40.py` 同形（va2off/decode_range/lin_walk/body_sha/dwords_refs/iat_map/blob），新增单遍 E8/E9 索引（替代逐靶全节扫描）与 `str_anchors`/`ins_at` 两个取证辅助，均在该探针内自洽。

## 提交后复核（补录）

- 主刀提交 **256e37fc47c73302c1ff791980b26632ab5c12be**（`window_stage commit`·显式 `--base 4f420c39e`·7 件 +635/−2）。push 第 1 次代理 TLS eof 瞬态（rc=128）、第 2 次成功（`4f420c39e..256e37fc4 main -> main`）；推后 `origin/main==256e37fc4`，`merge-base --is-ancestor` 成立。
- 读回核验：7 件 HEAD blob＝本窗 blob＝工作树字节恒等；`docs/evidence/e0328.md` 与 battle 台账＝父 blob 纯尾追加；`docs/EVIDENCE.md` 仅 L358（E-0328 行）一行差、CR 总数 397 守恒；`docs/tracks/tr-battle.md` 仅 +1 前沿行（L6）与 L371 可写刀行尾追加 917B。
- `evidence_index_format` 6 passed; 0 failed（EXIT=0，落 blob 后跑）。
- `git status --porcelain`：仅他窗在途 `evidence/parsers/probe_render_sdbhost20_ev.py`、`evidence/summaries/render-sdbhost20-ev.txt` 两件 M（零触碰零卷入），本窗零残留。
