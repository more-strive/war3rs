# SAVELD-W2 存读档交界二波消费窗（对局线，2026-12-07）

## 目标

纯消费写码窗：消费 docs/evidence/e0319.md「增补（Q8B-EV2，R155，提交 4b3aae5c）」交付的落码契约 C17–C20 四件。零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID。

## 认领

- 台账号位：开工 HEAD=2cc46520（末节 R156）→初认 R157；班中 R157（JGAP-Q7-W b1c497e9，三方撞号恢复链 fd80977b/ec6958ec/ae76b969）／R158（FXENV-U13-W 3760c061→ae76b969 归位）／R159（UANIM-EV5 470295b5→f8a70517）／R160（BLIGHT-EV2 4d08cb45）／R161（FHDRV-W 0f2ce6e9）／R162（BOOLEXPR-W6 ca621b67）七窗相继先落保号，本窗九轮让号**实取 R163**（blob 构造前重读 HEAD=c76bf622 末节=162 核定；认领未落任何提交＝让号干净）。
- 证据认领：E-0319 增补（Q8B-EV2）消费（消费注记三收尾直列追加）＋E-0328 §5.2 门序勘误消费＋E-0213 增补#2 勘误收口消费。

## 证据 ID 与依赖（查库命中即引，零重复取证）

- `docs/evidence/e0319.md` 增补（Q8B-EV2）§147–158：C17–C20 契约原文。
- `evidence/summaries/e0319q8b-ev2-static.txt`（sha256 `0dd3b7c4…f27801`，86/86 PASS）：A1（FUN_6f30e910 15 条）／A2（FUN_6f30e9a0 8 条）／A3（disp32=0x2288 全谱 13 站）／A4（disp32=0x610 全谱 58 站）／A5（六站全体 listing＋危险串常量直读 `0x6f962f38=b'..\x00\x00'`/`0x6f9670d0=b':\x00\x00\x00'`）／A6（FUN_6f1c3170 15 条＋FUN_6f1cf890 112 条）／A7（写档核 FUN_6f2293b0 103 条＋重载核 FUN_6f21a330 155 条）。
- `docs/evidence/e0328.md` §5.2（存读档族既有面）；`docs/evidence/e0213.md` 增补（勘误收口）＝NONE 值勘误消费源；E-0214/E-0092＝写/重载核容器映射域边界引用（沿留不重证）。
- 在库 raw 第二通道：e0213g（FUN_6f30e910）/e0213k（FUN_6f30e9a0）/e0214-f（FUN_6f2293b0）/e0214-d（FUN_6f21a330）。
- 产品现承载（单源引用不复制）：`camstate::STATE_TAG_NONE/POOL/state_tag_alive`（FUN_6f30e910 语义正身）／`tick_exec::state` 会话窄输入（multiplayer/replay，M2-W 单一真相）。

## 文件面

- `crates/war3/src/world_runtime/misc_ui_flow/flow_save.rs`（C17 站表/offset 列＋C18/C19/C20 模型）
- `crates/war3/src/script_runtime/misc_ui_flow_natives/flow_save.rs`（C17 臂翻面）
- `crates/war3/src/script_runtime/cache_hashtable_natives.rs`（C20 臂升级——任务书四文件外延一文件：C20 条文点名「现具名拒臂」在 cache_hashtable_natives，该文件工作树干净、无他窗在途，触及即登记）
- `crates/war3/tests/battle_misc_ui_flow_e0328_bridge.rs`（「盘门居末」断言修正＋翻面）
- `crates/war3/tests/battle_misc_ui_flow_e0328.rs`（EV2 机械对拍新测）
- `crates/war3/tests/battle_cache_hashtable_e0319.rs`（q8b 段扩展＋SaveGameCache 在局会话行为）
- `docs/evidence/e0319.md` 消费注记三（直列）＋EVIDENCE E-0319 行 token＋TRACKS TR-BATTLE 段＋台账 R157 节（共享文档 BLOBFILE 自 HEAD 字节构造）

## 证据契约与验收输入/预期（写码前钉）

### C17 六站门序单一源

- 字节事实（A5 全 listing）：六站门站 +0x17..+0x1e 近入口（LoadGame +0x1e／SaveGameExists +0x17／RemoveSaveDirectory +0x17／RenameSaveDirectory +0x1b／SaveGame +0x17／CopySaveGame +0x1b；ReloadGameCachesFromDisk +0x7），一律「门→路径检查 FUN_6f1e2580」序；**CopySaveGame 盘门居首**＝门→事件窗（FUN_6f1e5d90+`add eax,0x80200` 双比较 0x80303/0x80300）→计数门 `[host+0x3e8]<0x10`（jge 拒）→**inc+写回计数（0x6f1dba49-4a）**→串解析 FUN_6f1fba20×2→路径检查 src/dst×2（0x6f1dba75/0x6f1dbaa8）→源档存在查询 FUN_6f156850→复制链 FUN_6f120634/6f154230/6f156550/6f156430/6f156410→返 1/0。**路径失败也已计数**（inc 先于路径检查）。gate-reject 不计数不变。
- **SaveGame 内序**＝门→串解析 FUN_6f0516f0（resolved null/空串双站 0x6f1f36fd test/0x6f1f3701 cmp byte）→危险串预检 FUN_6f81915a×2（".."/":" 直读）→重入锁检查 `[host+0x3e4]==0`→置锁 1→路径检查 FUN_6f1e2580（0x6f1f374f，置锁后；其拒集（E-0328）＝预检集→预检过则恒过＝引擎死支沿注，锁泄漏面不建模为可达）→存档机械 FUN_6f1cabf0/6f1c2ef0/6f27be80（盘面域沿留）。
- **LoadGame 门 +0x1e 近入口坐实**＝E-0328「LoadGame 除路径校验外无已证门」勘误消费（门→raw null 站 0x6f1f0657→串解析→路径检查→FUN_6f1c9bf0）。
- 产品翻面三件：①SaveGame 空串/解析 null→拒不置锁（现「空串安全，受理置锁」翻面）；②CopySaveGame 窗内+计数未满+路径不安全→**计数 +1 且返 false**（现「不计数」翻面）；③CopySaveGame 门拒判据次序＝门→窗→计数→路径（现「窗→计数→路径→门居末」翻面）。
- 观察注记（不改行为）：SaveGameExists 路径检查返回值弃置（0x6f1f380e 无 test 分支直落 FUN_6f156850）——该名拒面语义归 FUN_6f156850 深体，E-0328「拒 ../:」归位待复核＝登记勘误候选，归取证窗。
- 验收：bridge 断言翻面＋e0328 新测对 DISK_IO_GATE_SITES（扩 4 元组 offset 列）与 EV2 摘要 A5 PASS 行机械对拍。

### C18 tag 三常量表＋FUN_6f30d990 形

- 字节事实（A1/A3）：tag 值域 {NONE 0x4e4f4e45／POOL 0x4c4f4f50／BNET 0x424e4554 新录}，imm 写站恰双站（ctor 0x6f301444/teardown 0x6f30d70a 伴 [+0x228c]=0）；动态写恰一站 FUN_6f30e610（0x6f30e7ca）；NONE 值勘误收口（E-0213 增补#2）＝dword 值为准，串装饰读序两形并存；FUN_6f30d990＝`cmp [x+0x2288],0x424e4554; jne→0; mov eax,[x+0x228c]; ret`（BNet tag 卫门值取体）；FUN_6f30cd70＝FUN_6f30e910 同构孪生（thiscall 直读版，无 FUN_6f04efb0 会话进入）；FUN_6f30e2d0 纯 getter。
- 落码：flow_save.rs 增 `NET_SESSION_TAG_BNET`（新录）＋`NET_SESSION_TAG_DOMAIN` 三常量表（NONE/POOL 以 `camstate::STATE_TAG_*` const join 单源）＋`net_session_tag_bnet_info(tag, info)`（FUN_6f30d990 形）；e910 语义单源引用 `camstate::state_tag_alive` 不复制。
- 验收：e0328 新测常量表/函数向量（机械值自 A1/A3 listing）。

### C19 +0x610 值域 {0,1} 双投影

- 字节事实（A2/A4）：会话带 imm 写方全谱 {0×5,1×1}（ctor 0x6f3014fc／walk 前置 0x6f309b3c/0x6f309bca／GameCreate/Join latch 1 站 0x6f309c07／复位 0x6f312194）；带外 30 站他域异物；FUN_6f30e9a0＝`cmp [x+0x610],1; sete al`（29B/8 条）＝**「对局会话在局门」**（原「录像门」标签收窄；录像回放∈会话内、单机对局同在局；磁盘 I/O 族门语义不变）；槽读法（imul ×0x304 槽索引 0x6f30ff3a/0x6f311045 等）与布尔读法＝同值域两投影。
- 落码：flow_save.rs 增 `NET_SESSION_LATCH_DOMAIN=[0,1]`＋`net_session_in_game_latch`（布尔投影形）；`disk_io_gate`/`DISK_IO_GATE_SITES`/两臂注记「录像门」→「在局门」同步；输入建模不变（multiplayer/replay 窄输入，极性列填真）。
- 验收：常量/函数向量＋bridge 既有门拒臂断言保持（replay 支语义注记更新）。

### C20 写档核/重载核/两真体站级转录

- 字节事实（A6/A7）：写档核 FUN_6f2293b0 382B/103 条＝三门（e9a0==0→e910==0→FUN_6f214220!=0，abort→xor eax,eax）→FUN_6f209810/FUN_6f215550/FUN_6f0516f0（cache 名串 null abort）→路径拼（FUN_6f120634/6f12063a×2，分隔 0x6fa6acc0）→FUN_6f2f1980(0x800,1)→`[ctx+0x64] cmp 0x400 jae` 跳写体→FUN_6f04e110/6f1fd040/6f78b3e0→`cmp [ebp-0x44c],0x800000 ja` 跳写体→FUN_6f30e2b0()→FUN_6f2f2a50(store,path,0x1b,0x17ab)→FUN_6f2f2bd0→FUN_6f2f1c20；**栈参 [ebp+8] 零站未读＝效验 token**。重载核 FUN_6f21a330 583B/155 条＝同三门→RCString 路径拼（esi==0→"Save\WorldEdit\" 0x6f970750／else 分隔 0x6fa6acc0）＋"Campaigns.w3v"（0x6f9670ec）＋ctx+0x24→FUN_6f156850→OR 链（≠0 ∨ param_1≠0 ∨ FUN_6f2293b0≠0）→FUN_6f2f2830 头读→FUN_6f2f1980(0x800,1)→FUN_6f2f2530→param_1≠0 臂（FUN_6f21ae40(0)+[ctx+0x64]=0）→0x1182 版本门：旧格式支 FUN_6f214680("Campaigns.w3v",1)→FUN_6f206980→FUN_6f2293b0 重写／新格式支 FUN_6f04d490→[ctx+0x64]→FUN_6f1fbe80→FUN_6f2f1c20。FUN_6f1c3170 42B/15 条＝`cmp [host+0x400],0`→惰建 FUN_6f1c12d0(0,0,0)＋建后 `push 0; call FUN_6f21a330` 零参臂→返槽值。FUN_6f1cf890 310B/112 条＝会话进入→null→0→句柄表链→'lga+'(0x2b61676c) tag 门＋存活门 `[x+0x20]==0`→`inc [rec+4]`→TRefCnt 尾三释放。
- 落码（以证据闭合度为界）：flow_save.rs 增站级决策链纯函数——`CACHE_KERNEL_GATE_CHAIN`（五门站表，后三站体未入档＝显式输入）、`save_cache_write_kernel_walk`（三门→名串→0x400 门→0x800000 门→Commit 站集）、`reload_game_caches_kernel_walk`（三门→OR 链→头读→param_1 臂→0x1182 门两支）、`gamecache_ctx_ensure`（惰建臂+建后零参重载核旗）、`gamecache_resolve_ladder`（null/'lga+'/存活门布尔投影）；容器压缩/AsyncFile/磁盘写入＝E-0092/E-0214 映射域边界登记沿留（不落码不冒充）。
- 臂升级（cache_hashtable_natives.rs）：`gc_save_game_cache` 过解析后增写档核前两门（会话窄输入）——在局（multiplayer/replay 任一）→返 false 零交界事件（核 0x6f2293e9/0x6f2293f6 abort 形）；过两门→交界事件＋具名拒（文案升级＝第三门 FUN_6f214220 起深体＋容器映射域沿留）。`gc_reload_game_caches` 行为不变、注记全形升级。SaveGameCache 空参 ArmedOk 126＋拒 1 审计面不变。
- 验收：e0328 新测决策链向量（机械自 A7 listing 站值）＋e0319 q8b 段扩 SaveGameCache 在局会话静默 false 零交界＋过门面保持。

## 未决项（沿留登记，消费期发现）

- SaveGameExists 路径检查返回值弃置站（0x6f1f380e-14）——拒面归 FUN_6f156850 深体，E-0328「拒 ../:」归位待复核（勘误候选归取证窗）。
- 写档核第三门 FUN_6f214220/FUN_6f209810/FUN_6f215550 三站深体（显式输入沿留）；重载核 OR 链第三支 FUN_6f2293b0 递归值；FUN_6f2f2a50/6f2f2bd0/6f2f2830/6f2f2530/6f2f1980 容器深域（E-0092/E-0214）；FUN_6f21ae40/FUN_6f214680/FUN_6f206980/FUN_6f04d490/FUN_6f1fbe80/FUN_6f1c12d0 惰建/旧格式支体。
- FUN_6f30e610 BNet 动态 tag 运行期值域（他机）；间接寻址 +0x610 写站；六站门后尾段逐句（CopySaveGame 复制链 FUN_6f120634/6f154230/6f156550/6f156430/6f156410 未入档）。
- SaveGame 置锁后路径检查失败的锁泄漏死支（预检同集故不可达＝沿注不建模）。

## 验证结果（聚焦口径，全量未跑——多窗口令 2026-12-05）

- **验证环境＝隔离树**（`.local/saveld-w2-iso`＝git archive HEAD=c76bf622 时点为 31b9fc78＋本窗六件叠加、独立 target、testdata Junction）：主目录 lib 班中被他窗在途 `blight_core.rs` 中间态挡编译（BLIGHT-W2 在途件，零触碰待其自愈——R142/R152 先例；收班时主目录 lib 已自愈，evidence_index_format 在主目录实跑）。
- **触及套件＋同域回归五套件 94 测 0 红 EXIT=0**（fmt 前后各一轮，fmt 后终态）：`battle_cache_hashtable_e0319` 10/10（新测 `q8b_ev2_save_cache_kernel_front_gates`＋h6 拒因锚翻面 FUN_6f21a330＋q8b 既有锚保持）＋`battle_misc_ui_flow_e0328` 32/32（新测 `q8b_ev2_gate_order_tag_latch_and_cache_kernels`）＋`battle_misc_ui_flow_e0328_bridge` 14/14（save_load_bridge 翻面：空串站拒／危险串预检拒／Copy 盘门居首＋计数站先于路径＝1 断言／事件序 38）＋`jass_tick_exec_e0211_e0231` 23/23＋`native_coverage_audit_e0211` 15/15（ArmedOk/Reject 计数零变化）。
- `cargo check -p war3 --all-targets` EXIT=0（触及件零新警告；146 条警告全为他窗域文件）＋rustfmt 六触及件全过（纯 LF 保持）＋LNK1104 --no-run 循环收敛（共享 target 与 iso 重链各一轮，逐轮失败名单浮动＝竞争收敛）。
- `evidence_index_format` 5/5 EXIT=0（主目录共享 target 实跑；EVIDENCE E-0319 行开发段 29 字／增补段 42 字≤限机械锁）。
- 账目四件 BLOBFILE 自 HEAD=c76bf622 字节构造（锚唯一预验、CR 恰 1 守恒、台账/e0319 纯 LF、delta：e0319 +6,247 B／EVIDENCE +130 B／TRACKS +1,307 B／台账 +6,684 B）；提交后 `git diff HEAD~1 HEAD` 三共享文档逐行核他窗段落存在性（R162 段/R161 段/E-0211 行/E-0313 行等零回退）。
- 首跑自纠实录（均当轮修）：①DISK_IO_GATE_SITES 扩 4 元组后 e0319 既有 q8b 解构断言翻 4 元组；②新测解析器四处（行序 header 取 nth(1)＝行以 `--` 开头／危险串行筛选加 `b'` 条件＝header 行同含地址／行序字段按名解析＝countgate@ 内含 gate@ 子串／CopySaveGame 入口 0x6f1d 非 0x6f1f）；③h6 拒因锚 6f1da950→FUN_6f21a330（RELOAD_CACHES_GAP 文案全形升级连带）；④bridge 事件序重排（空串拒不置锁→受理/重入拒先行＝SaveGame7、总数 38）；⑤EV2 摘要哈希 python 对拍 raw=LF 同值（纯 LF 文件）。
