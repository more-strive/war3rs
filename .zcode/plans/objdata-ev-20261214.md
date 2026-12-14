# OBJDATA-EV `'ylp+'` 键源与取值链取证窗任务记录（2026-12-14，battle 台账 R354；纯取证零码＝对账核转窗）

> 窗口性质（开工查库后改定）：任务书四面在库全数有承载、无证据空洞＝本窗按纪律转**对账核转窗**——命中面引用不重证，只落机械对拍探针＋勘误候选登记＋移交行销案。
> 号位：开工现读真尾 R348；班中七笔前移（R349–R353 依次被 CAM-EDGE-W2／HUD-EMIT-W3／HUD-MINIMAP-CLICK-W／HUD-TIP-W／HUD-MINIMAP-CLICK-EV 占用，另两笔为菜单线）＝落库前重读台账真尾 R353 顺延实取 **R354**（期间构造脚本守卫两度拦下班中变化：预读 R349→R351→R354 逐次重读让号）。

## 目标

- 任务书面（原）：①`[0x6fbb82bc]` 全 .text 读写站谱＋`'ylp+'` 键业务对象身份 ②`FUN_6f038b20`/`FUN_6f1012b0` 取值体级 ③`FUN_6f17a710` HASHKEY_4CC 哈希体级 ④`'ylp+'` 业务名语料对照。承接 render 台账 R100 沿留①＋R102 沿留②（同一面的两条移交）。
- 本窗实际范围：四面逐条对账到既有 E-ID（零重证）＋零桥 capstone/PE 直读对拍探针（机械核 EV99 事实①散文读法）＋REA 三小 job（第二通道）＋勘误候选登记＋两条移交销案。

## 开工核验

- `git fetch` 后 HEAD＝origin/main＝`cc1dfe86`（FONT-EV render 台账 R101）；班中前移七笔见「班中实录」。
- 哈希：`War3.exe`＝`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll`＝`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（certutil 引号参数形实跑一致；探针内另有 Game.dll sha256 断言）。
- 哨兵 `window_stage.py sentinel --fix`＝clean（index == HEAD tree）。
- 同名并行窗探活：ListSessions「OBJDATA」仅本会话。
- 盘面归属不明件一律他窗在途零触碰：battle 台账 M（盘面＝陈旧基，较 HEAD 少节＝BLOBFILE 提交不回写工作树）、`e0209/e0262/e0333/e0335` M、`session_hud.rs/windowed.rs/world_build.rs/game_hud.rs/world_entry.rs/game_hud/minimap.rs/battle_hud_e0333f.rs` M、班中陆续出现并已随各窗落库的源码在途件（edge_pan_drive／tip_chain／click_route／misc_sources 及其测试件）、他窗任务记录与 ev66 系 job/raw

## 证据 ID（引用面；命中即引零重证）

| 面 | 在库承载 | 现文口径 |
|---|---|---|
| ①指针槽身份与站谱 | E-0250 事实Z（`e0250.md` 增补五；摘要 `e0250g-agile-asm.txt`） | `DAT_6fbb82bc`＝UAGILE_DATA 宿主指针槽；ctor `FUN_6f02fb10`→`FUN_6f02cf00`→装槽、析构 `FUN_6f02f1f0` 清槽；全镜像 239 处（读 237／写 2） |
| ①类型注册表 | E-0239 事实1/2 | Agile mgr＝`AGILE_DATA`；`+0xc`＝`TAllocatorHashTable<AGILE_TYPE_DATA,HASHKEY_4CC,64>`；节点 `{+4 hash,+0x18 tag,+0x70 域对象引用,+0x78 父 tag,+0x7c 旗标}`；`FUN_6f0308c0` 注册、`FUN_6f0219f0` 查 |
| ①`+ply` 注册站与族属 | E-0278 L3（`e0278.md` L899–907；摘要 `evidence/summaries/blight-ev4-static.txt` L840–930） | `0x2b773361`＝`'+w3a'`＝JASS/native 对象全域父 tag，54 子 tag 全谱含 `0x2b706c79 '+ply'`；注册站 `0x6f24b8e5`：factory＝`0x6fbe47e4`、own＝`+ply` |
| ①生成器身份 | E-0223 RENDER-EV-99 事实①（`e0223.md` L892）；E-0340 增补六（`e0340.md` L304） | `InstanceGenerator<CPlayerWar3>`（vt `0x6f9716e4`、对象 `[0x6fbe47e4]`、CRT init `0x6f007846`）；`create=FUN_6f246760`／`destroy=FUN_6f241b90`／`prewarm=FUN_6f23f6b0`；CPlayerWar3 vt `0x6f9716f4`、ctor `FUN_6f2387b0` |
| ②`FUN_6f038b20` | E-0239 事实2；E-0319 增补⑤ | ＋agl 栈上下文构造体（96B／26 条／ret 4；`{+0='lga+',+4=tag,+0xc=FUN_6f038a60 结果,+0x10=域对象,+0x14..+0x20=0,+0x24/+0x28=−1}`） |
| ②`FUN_6f1012b0` | E-0239 事实5/6；E-0278 L5 | 借出原语（全体 30 条）：`[0x6fbc5fb0]+0x10` 解析→域对象 q；`EDX≠0→q vt 槽3`；栈参≠0→`q vt 槽17`；调用方取借出实例＝`[q+0x54]` |
| ②同链先例 | E-0340 增补二十八 C⑱（`'mac+'`↔`+cam` 相机）；E-0245 §33；E-0328 L371 | getter→`FUN_6f0219f0`→节点 `+0x70`→`FUN_6f038b20`→`FUN_6f1012b0(1)`→`[+0x54]`→`vt+0x1c` 校验 |
| ③`FUN_6f17a710` | E-0257 增补七（31 条、种子、16 项 LUT `0x6f964420`、位级公式、6 组 emu 向量）；E-0278 C-B28；E-0310 L434；E-0333 L148 | `HASHKEY_4CC::Hash`／`TSHash_Hash4`；产品单源 `attack_tail_slots::hash_4cc` |
| ④读序惯式 | E-0319 增补⑤（「BE 读序惯形」：`'gccm'`／`'Acrg'`）；E-0239 事实3/4（`+aga`／`+agr`／`+trg`／`+tcnd`／`+tac`／`+tex`） | `mov eax,imm32` 的业务名按大端读：`0x2b706c79`＝`+ply`（LE 字节序 `ylp+`）＝引擎内部 Agile 类型 tag（E-0278 L3「三字面展开无字符串证据＝引擎内部命名登记」），非 SLK/TXT 对象数据语料域 FourCC |

## 资源／REA 依赖

- 目标：`testdata/WarcraftIIIFrozenThrone/Game.dll`（哈希见上）。
- REA 共享桥（`D:/tools/rea-snapshots/rea-job.mjs`，驱动 pid 41180 热、队列 0；每 job 首 call 带同目标同快照 `open_binary`＝未切目标；前缀 `ev65` 系＝在库止于 `ev64-c`）：
  - `evidence/jobs/ev65-a-objdata-ply-reconcile.json`（26 调用：getter callers／七体 `procedure_info`／15 站 resolve）→ `evidence/raw/out-20261214141856-ev65-a-objdata-ply-reconcile-lh6j.json`（sha256 `516424e7eaf272f9da87168947db52a1c2da323274e08d8b4e957a63e56abe69`）
  - `evidence/jobs/ev65-b-agile-slot-writers.json`（7 调用：指针槽两写站 resolve／ctor·析构·编排体 `procedure_info`／编排体 callers）→ `evidence/raw/out-20261214142248-ev65-b-agile-slot-writers-0049.json`（`b3b2e023a26795238d1a0eeea4fbfc2af291b83cbaf3c70a8e6d0c747cc35231`）
  - `evidence/jobs/ev65-c-fill-callers-resolve.json`（7 调用：填装体五调用站 resolve＋宿主 `procedure_info`）→ `evidence/raw/out-20261214143251-ev65-c-fill-callers-resolve-omny.json`（`ecdb79de81519c05284d940b0ff00f95cf69f1e379bb4685a65d7f9d7ceec6b3`）
  - 合计 40 调用全零 isError。
- 在库 raw 复解析（探针内重读、sha256 钉）：`evidence/raw/out-20261214094058-ev99-a-ev97-leftover-chase-ogsr.json`（EV99 事实①的 Ghidra 伪码来源，`47beda63…3c3aa6`）＋`out-20261214094711-ev99-b-bodies-asm-callers-vetz.json`（填装体体界 resolve，`4b60ff9b…de359`）。

## 未决项（沿留移交，R355 起）

1. `FUN_6f248010` 十宿主逐体消费语境（站级已钉、语义未逐；`FUN_6f1ca1e0` 外九宿主＝对局玩家域）。
2. 注册编排体续链 `FUN_6f2605c0` 体级＋编排体两 caller 站→宿主配对（零桥 E8 `0x6f1c1d26`/`0x6f1ce5f6` 对 Ghidra callers `FUN_6f1c1cb0`/`FUN_6f1ce5d0`，未钉）。
3. 填装体第二段九通道语义（`FUN_6f209b80` 体级／通道号 `0..7`、`0xf` 业务名／通道位 5 `FUN_6f23dd90`／`[this+0x94]` 对象身份）——本窗只做站级计数不越证。
4. CPlayerWar3 slot30（`vt+0x78`＝`FUN_6f2491f0`，e0213 在档）在填装第一段的调用语境。
5. `hash_4cc('+ply')=0x81c23bfd` 的执行台真字节对拍（本窗模型派生级，零 unicorn）。
6. 勘误候选 K1–K7（对 E-0223 RENDER-EV-99 事实①散文）与 E-0319 增补⑤「尾跳」措辞精化＝归 e0223／e0319 归属域窗复核回写（原文不回改）。
7. R349–R353 沿留清单照录＋render 台账 R102 其余沿留维持（team map 写体 `FUN_6f1bf6b0` 体级／`FUN_6f3260b0` 常量语义／`FUN_6f358cf0` 3D→2D／`SCALE_COEFF_VA` 语义命名／事件域／COccupUI 元素体／运行期他机）。

## 实现范围

零 `crates/` 行为码；零 War3.exe 启动／attach；零运行期探针；零视觉判读；零 unicorn／执行台。净增量五件（零桥＋REA 双通道，详 `e0340.md` 增补三十）：

- N1 `'+ply'` 全镜像消费谱：getter `FUN_6f248010` E8 14 站／10 宿主（零桥站集经 Ghidra resolve 归并＝`procedure_callers` 10/10 全等；E9 零）＋立即数 `0x2b706c79` 全镜像字节级普查恰 3 站（`.text` getter／CPlayerWar3 slot7／注册桩；数据节零）。
- N2 CPlayerWar3 vt `0x6f9716f4` slot7（`+0x1c`）＝`FUN_6f249130`＝`mov eax,0x2b706c79; ret`（库内 VA 零命中）＝类级自证 tag 与 `+ply` 同值。
- N3 注册链：桩 `FUN_6f24b8e0` 23B 全字节＋编排体 `FUN_6f1c9460`（580B：115 桩调用步长 5＋尾跳 `FUN_6f2605c0`；`'+ply'` 桩第 11 个）＋表基记法和解（`mgr+0xc` 表对象 ≡ `[mgr+0x28]` 桶基／`[mgr+0x30]` 掩码）。
- N4 填装体 `FUN_6f1ca1e0` 第一段 `[0x6f1ca3a0,0x6f1ca4b4)` 27 站字节钉（`mov ecx,[0x6fbb82bc]`＝取 Agile 管理器作表根、段内该地址恰现 1 次；查表为 `FUN_6f0219f0` 同字段内联形、miss 支无 `Ordinal_465` 致命调用）＋第二段逐槽 `FUN_6f209b80` 恰 9 调用普查＋callers E8 5 站／宿主 4（`FUN_6f1c60a0` 两站：`0x6f1c60be`＋三路 `je` 共用尾块 `0x6f1c623e`）。
- N5 指针槽 239＝读 237（`A1` 172＋`8B /r` 65）＋写 2（`0x6f02fb67`∈ctor／`0x6f02f200`∈析构）复推＋三原语体 sha256（77B／96B／59B）＋位级哈希模型对 E-0257 六向量一致→派生 `hash_4cc(0x2b706c79)=0x81c23bfd`。

勘误候选（对 E-0223 RENDER-EV-99 事实①散文；原文不回改；归 e0223 归属域窗复核）：K1「以全局四字 `[0x6fbb82bc]` 建查键」→管理器指针（表根），键＝tag；K2「取第 1 项」→上下文构造体＋借出原语（`EDX=1`／栈参 `1`＝两个布尔选择臂），借出实例＝`[q+0x54]`；K3 读序（`'ylp+'` LE ↔ `'+ply'` BE）；K4 域归属（非对象数据域＝Agile 类型注册表域）；K5「双通道」为子集（逐槽 9 调用）；K6 callers 函数级 4 vs 站级 5；K7 派生门三站与换槽形、miss→node 0 支补全。另措辞精化：E-0319 增补⑤「尾跳 `FUN_6f02fc20`」实为 `call; ret`。

## 验证结果

- 零桥探针 `evidence/parsers/probe_objdata_ev_reconcile.py`（sha256 `e858e5f16dec1a34770e5f1e5e3d9e07056c55569fe9a98db5eae398e8a42791`，704 行纯 LF）**41/41 PASS** → 摘要 `evidence/summaries/objdata-ev-reconcile-20261214.txt`（125 行纯 LF）`--write` 两写、`--check` 三检同哈希 **`484039ca367f2d3cbb234add90e47beec6ff27f76a80a408bd98060d3918c757`**。
- 首跑红项全为探针自身钉值/断言写错（「自检红先核自己钉值」先例延续）：首跑 11 红（`push -2` 实为 `6a fe`／LUT 第二读站 ModRM 形／`mov [edi+8],0` 为 7 字节／`C7 05` 站址误取 imm 起点／编排体 E8 字节计数混入位移字节伪影 `+436`／填装体范围端点含尾／`FUN_6f0219f0` 的 `mov edi` 与 `cmp [ecx+4],esi` 编码臆写／在库 ev99 raw 的填装体 resolve 实在 ev99-b 件）→ 二跑 4 红 → 三跑 1 红 → 41/41。G3 红项修出真增量（填装体第五站 `0x6f1c623e`）。
- REA `ev65-a/b/c` 40 调用全零 isError。
- 纯取证零 crates＝cargo 门不适用；**全量未跑〔多窗口令 2026-12-05〕**。
- 行尾守恒：e0340／tr-battle／两台账四 blob 自落库前 HEAD blob 纯 LF 构造（尾追加／单行替换／插行，CR=0）；新件八枚纯 LF。

## 班中实录

- 开工 HEAD `cc1dfe86`；班中七笔前移逐笔 `git show --stat` 核账零涉本窗触及件：`e2a85c0e`（CAM-EDGE-W2 R349：battle 台账＋tr-battle＋camstate 系）／`aa879491`（HUD-EMIT-W3 R350：battle 台账＋e0333＋game_hud 系）／`7e63ffb8`＋`5ca76e3b`（大厅五组下拉对版修复窗＝菜单线：EVIDENCE.md／e0321／glue／menuflow／plans）／`42627b0f`（HUD-MINIMAP-CLICK-W R351：battle 台账＋tr-battle＋e0333＋minimap 系）／`6086b4a2`（HUD-TIP-W R352：battle 台账＋tr-battle＋e0333＋game_hud 系）／`df1960ba`（HUD-MINIMAP-CLICK-EV R353：battle 台账＋tr-battle＋e0333＋ev66 系）。
- 号位逐次重读：构造脚本的「轮号＝真尾＋1」守卫断言两度拦下班中变化（首构造时真尾已到 R351，再构造时已到 R353）；其间修正本窗守卫自身两处缺陷＝台账节头正则漏全角冒号形 `## R352：`、tr-battle 插行切片把前沿行重复计入。最终以 `--base`＝落库前一刻 HEAD 重造实取 R354。
- `docs/tracks/tr-battle.md` 前沿指针行在 HEAD 为 R353（HUD-MINIMAP-CLICK-EV 更新）＝随本笔改为 R354 并照录前窗。
- **他窗账目观察（本窗零触碰，如实登记）**：battle 台账 HEAD blob 内 `## R352：` 节整节逐行重复两次（L5168–5174 与 L5175–5181 全等＝HUD-TIP-W 节双落；归其窗或收班窗处置）；tr-battle 无 R351／R353 顶行（两窗只替换了前沿指针行）。
- REA 前缀：本窗 `ev65-a/b/c` 落在库 `ev64-c` 之后；班中 HUD-MINIMAP-CLICK-EV 取 `ev66-` 前缀（其任务记录明注避让本窗在途的 ev65 系）＝零撞名。
- 本窗失误一则（已处置）：一次任务记录更新误用 `python -c "…"` 双引号内联脚本（文本含反引号＝Git Bash 命令替换），命令挂起转后台即 TaskStop；核查＝python 未执行、文件未改、命令替换只跑了 `git fetch`／`git show --stat` 与一批找不到命令的哈希片段，无 War3 路径无遗留进程；改走脚本文件（项目记忆在档的禁忌，本窗重犯）。
- 共享档 blob 构造守卫：四件均以落库前一刻 HEAD blob 为基（`--base` CAS）＝e0340 纯追加／台账纯追加／tr-battle 插一行＋前沿指针行整行替换／render 台账第 99／100／101 轮节三沿留移交行逐行追加销案注记（原文行加全注、两照录行加指针注）。
