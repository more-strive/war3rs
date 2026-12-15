# 音频与资产装载驱动窗台账（w24）

- 领面（2026-11-18）：主域 audio.rs/资产装载域；全库最低撞面窗。
- 起点：①D1 取证（小班 1~2 job）→ ②D1 消费 ∥ ③D3 消费 → ④D2 → ⑤D5 验收。
- DoD：
  - D1 FUN_6f3327a0 拼装体取证（E-0237 沿留/E-0129 绑定声明①）→ audio 消费
  - D2 单位音效变体枚举取证→消费（E-0129 绑定声明②）
  - D3 光标 skin 消费面半条（E-0130 未决⑤ 余七体在库未逐体，消费其已证面）
  - D4 E-0151 运行期=外部阻塞面，只登记不领，不阻塞判停
  - D5 验收：真档语料锚（PeasantDeath 等）解码→池→播放链路 headless 全绿
- 环境基线：主树 68ce72b9；w24 worktree 同基+testdata Junction；CARGO_TARGET_DIR 独立（w24-target）。
- REA：共享桥热（pid 31348，队列 0）；先查库后取证已完成（e0129/e0237/e0265/e0130/e0155/e0157 grep 在案）。

## 轮次记录

### 轮 1：D1+D2 取证班（E-0280+E-0279 挂号，纯取证零写码）

- **让号实录**：音频选择体初拟号 E-0278，本地提交后落 main 前发现 main 已前移（d1987f4a+b865e266）——b865e266=w25「E-0278 melee 闭包残 25 名 native 体级班」认领注记（22:22 落库，晚于我 w24 建窗、早于我落库）。按先认领保号让号，本班改号 **E-0280**；E-0279 无冲突保留。

- 查号：E-0280/E-0279 全库 grep 零命中（主树 docs/+.zcode/+crates/）。
- job（共享热桥 pid 31348，5 job 全成，subject=Game.dll e04d1716… 逐份断言）：
  - e278a：FUN_6f3327a0 体+callers+info+域串邻域 read_bytes。
  - e279a：批 4 体（6f339390/6f6a1200/6f33def0/6f13faa0）+callers×2。
  - e279b：串搜 UnitAckSounds/SoundInfo/.slk（13 命中，.slk 零命中）。
  - e279c：xrefs×4（UnitAckSounds←0x6f988760+0x6fa50dfc；EnvironmentSounds←代码 0x6f32f579）。
  - e279d：resolve×3+主指针数组 read_bytes（0x6f988698 起 59+ 槽）。
  - e279e：FUN_6f32f570（CSoundManagerI.cpp 出土）+FUN_6f3393e0+callers。
  - 查库零重投：6f32da10/6f31f030/6f33ce60 全体自 e129b raw 复读。
- 探针：evidence/parsers/probe_e279_unit_slk.py v1 → summaries/e279-unit-slk.txt（双跑同哈希 41742803…）。
- 定谳要点：
  - **E-0280**：FUN_6f3327a0=变体选择+名解析体（勘误 e0129「拼装体」）——三模式（flags&4 顺序轮转/flags&1 显式索引越界即败/默认随机 hi32(rand×n) 重试≤11 防 repeat）+count1→0+尾序号记忆 +0x70+Ordinal_501(出柄,表[idx],容量) 名解析；callers 恰=6f32da10+6f339670。
  - **E-0279**：单位音效变体数据源=UI\SoundInfo\UnitAckSounds.slk（15 列，1155 行，FileNames 逗号分隔+DirectoryBase 拼全路径；PeasantWhat×4/PeasantReady×1）；主指针数组 0x6f988698（UnitAckSounds=索引 56）；装载族=CSoundManagerI.cpp；死亡音不在 SoundInfo（走单位数据域）。
- 未决新增：E-0280①（da10 +0x70 save/restore asm 两读法）②（Ordinal_501 语义名沿留③）③（旗标文本→位域映射体）；E-0279①..④（同上详情档）。
- 登记：e0280.md/e0279.md+EVIDENCE 索引两行（计数 273→275）+TRACKS TR-AUDIO 挂号+未归线光标半条认领注记；evidence_index_format 5/5。
- 验证：evidence_index_format 5/5（w24-target 独立）；全量 test 未跑（纯取证零码刀，无行为面）。


### 轮 2：D1 消费刀（E-0280，纯消费零新 job）

- 落码：audio.rs § E-0280——VariantMode 三模式枚举+select_variant_core（逐句转录：零变体零即退/count1→0 不抽 RNG/随机 hi32(rand×n) 重试≤11/顺序 u32 回绕/显式越界复位 -1）+AudioPool.variant_last（+0x70 域池镜像）+pick_variant+AudioDirector::play_unit_sound_variant_pooled（da10 体序：门→裁剪→选择→装载→提交；req.name 覆写）。PlayRequest.name 注释勘误「拼装→名解析」。
- 未决①（da10 save/restore）不建模：池面记忆单一源=picker 自身写回。
- 验证：audio_variant_e0280 6/6+回归 audio_pool 10/audio_backend 4/audio_e0129 5；clippy 触及零新警（too_many_arguments 沿既有 allow 惯例）。
- 登记：e0280.md 消费注记+EVIDENCE 开发列→已落码。

### 轮 3：D3 消费刀（E-0130 面二半条，纯消费零新 job）

- 落码：window/cursor.rs 追加 SkinSet 运行期解析面（INI 文法层+CursorSkinKeys+mdx_asset_for_mdl 扩展名替换+cursor_asset 节查询；域映射粒度 E-0157② 未证不建模）。
- 验证：cursor_skin_e0130 2/2（文法层+真档回放五节对表+四种族 .mdx/.blp war3.mpq 逐名命中）+回归 window_cursor_e0130 3/3；clippy 零新警。
- 登记：e0130.md 消费注记二+EVIDENCE E-0130 开发列追加+TRACKS 未归线行改「已消费落码」。
- 沿留：未决⑤ 余七体/未决⑥ 对局内光标族（P2）=运行期装载/切换面。

### 轮 4：D2 消费+D5 验收（E-0279，纯消费零新 job）

- 落码：soundinfo.rs 新模块（SoundInfoEntry 原文格承载+variant_paths+SoundInfoTable::load 走 slk::parse_slk；lib.rs 一行注册）+audio.rs play_unit_sound_label_pooled（标签 miss=显式 Missing→变体表→E-0280 全链）。
- D5 验收：soundinfo_e0279_e0280 2/2——表形态锚（1155/PeasantWhat 4 变体全路径/Ready 单变体/Flags 恒一值/PeasantDeath 缺席=边界①）+真档全链（slk 哈希门→E-0237 多法链解码→池→RecordingBackend；随机/顺序/显式/单变体/miss/PeasantDeath 直查；五步后端序）。
- 验证：音频族五套件 27 测全绿（soundinfo 2/audio_variant 6/audio_pool 10/audio_backend 4/audio_e0129 5）；clippy 触及零新警。
- 登记：e0279.md 消费注记+EVIDENCE E-0279 开发列+TRACKS 认领行已收注记。

## DoD 判停（2026-11-18）

- D1 ✓：E-0280 取证（abe26c36）+消费（d2906229）。
- D2 ✓：E-0279 取证（abe26c36）+消费+验收（本刀）。
- D3 ✓：E-0130 面二半条消费（a1acecec）。
- D4 ✓：E-0151 运行期=外部阻塞面只登记不领（TRACKS TR-AUDIO 待取证行在案：+0x10e 队列生产者、负缓存活插入路径消费端；认领行注记「只登记不领」）。
- D5 ✓：真档语料锚 解码→池→播放 headless 全绿（soundinfo_e0279_e0280::d5_label_to_play_full_chain）。
- 未决新增沿留：E-0280①（da10 +0x70 asm 裁决）/E-0279①..④（旗标映射体/主表遍历体/.slk 拼接体/死亡音单位数据域）。

### 收班（2026-11-18 23:1x）

- 全量验证：`powershell -File ./war3rs.ps1 test`（w24 隔离 target）实测 **265 套件 2667 passed / 0 failed / 0 ignored**（exit 0；含他窗新落测试），日志 D:/Temp/w24-full-test.log。
- 五刀清单：abe26c36（E-0279/E-0280 取证）→d2906229（E-0280 D1 消费）→a1acecec（E-0130 D3 半条）→5e08e870（E-0279 D2 消费+D5 验收）+本注记刀。
- 竞速实录：三度 main 前移（b865e266+d1987f4a / e80dc937）均 merge-base 先验+rebase 收口；一次 EVIDENCE 行块冲突手工并合（保双窗行+计数 276）；E-0278 让号 w25。
- 下一班建议首刀：E-0279 未决②（文本旗标→位域映射体=CSoundManagerI 解析开关取证）或 E-0280 未决①（da10 +0x70 save/restore asm 裁决）——两者皆解锁池 flags 域语义收口。

### 轮 5：E-0280①/E-0279② 双未决取证批（E-0283 挂号候选；查号 main 零占用）

- 同步：main=cd0a2f68（无新前移）；REA 驱动未运行+队列积压 7（他窗）——按 spool README `--warm` 复热共享驱动（pid 45748，冷启动 9-10 分钟）。
- 撞面核查：E-0281（模型 file 域）/E-0282（模型带走查器）均为模型域，与本窗音频域零交集。
- job 计划：e283a=procedure_assembly[0x6f32da10]（E-0280①：picker 调用点 ECX 身份+提交支 +0x70 save/restore 极性 asm 裁决）+串搜四旗标名（E-0279②：文本旗标→位域映射体定位）；e283b（跟进）=旗标串 xrefs+解析开关体反编译。
- 轮 5 收口：E-0283 登记完成（e0283.md+索引行 277+TRACKS 挂号）；纯取证零行为码；evidence_index_format 5/5。
- 下一轮（轮 6）=E-0283 消费刀：soundinfo.rs flags 原文格→位域折算（18 名表落码+语料锚 0x1091/0x5001）+e0280.md 未决①注记更新。

### 轮 5 落库实录（E-0283）

- 落库哈希经两次竞速重放终值 **5c8fb763**（remote main=197fb9c1 线性链）。
- **事故与修复**：①共享驱动未运行→README --warm 复热后仍需 open_binary 显式复开（首投全员 target_unavailable）；②他窗未 fetch 即 CAS→本地 main 与 remote 在 77c73acf 分叉（我的收班注记被重放成孪生 56ec0a24）→配方=**rebase --onto cd0a2f68 77c73acf 整链重放（孪生 patch 自动 dropping）**——修复后线性化推送 fast-forward；③一次 rebase 冲突解析脚本 assert 失败但 rebase --continue 已吞（孪生提交带标记）→reset 丢弃重放，未污染 main；教训=冲突解析后必须 grep 标记零才 add/continue。

### 轮 6：E-0283 消费刀（纯消费零新 job）

- 面：soundinfo.rs `parse_flags`（18 名位值表落码，位值列权威非 1<<索引）+`SoundInfoEntry.flags_bits` 装载折算+语料锚（UnitAck 全体=0x1091/UnitCombat 串=0x5001 含空格容差）+e0280.md 未决①注记更新。
- 分词容差绑定声明：FUN_6f322960 体未取——token trim=语料形态绑定（'RANDOMPITCH, DYNAMICOCCLUSION' 必须容差否则不中），未逐体标注。
- 轮 6 收口：FLAG_BITS 18 名表+parse_flags（未知名零贡献/trim=语料绑定）+flags_bits 装载折算+flags_bits_iter 普查面；soundinfo 3/3+回归 11 绿；clippy 零新警。勘误=0x1091→0x1083（笔误 0x10 误入，测试锚同源勘正）。e0280.md 未决① 划线挂 E-0283 收口注记。

### 轮 7：E-0283 增补班（两残体收口，纯取证零写码）

- job e283f：批 2 体（6f3262e0/6f322960）+callers×2+info；raw sha256 8a0b8ead3f3430df…。
- 定谳：6f3262e0=标签解析两段尝试（6f332c80×2+告警串"Warning, unrecognized sound label %s!"+save 槽 1/0 成功旗被 +0x70 覆写=E-0283②链闭环）；6f322960=flags 分词器（Ordinal_504 分隔符集 " ,
	
"=空格/逗号/CR/TAB/LF——parse_flags comma+trim 假设获证精化为五分隔符全集）。
- 登记：e0283.md 增补事实③④+未决更新（新残=6f332c80）；文件名 e283f 系（E-0284 保持空号）。
- 下一轮（轮 8）消费：parse_flags 分隔符集精化+标签 miss 告警锚。
- 轮 8 收口：parse_flags 五分隔符全集（E-0283 增补事实④ 体级获证，trim 绑定注记撤销）；soundinfo 3/3+clippy 零新警。中程事故=python heredoc 反斜杠转义把控制字符写进 Rust 字面量（两轮字节手术修花）→Edit 整函数块重写收口——教训=Rust 源码含转义序列的补丁一律走 Edit 工具不走 python 字符串拼接。

### 轮 9：E-0283 增补班二（播放链闭合，纯取证零写码）

- job e283g：FUN_6f332c80 体级=标签哈希桶查表（Ordinal_590 哈希〔E-0221 Storm!590 同源互证〕+hash&mask 0xc 步进桶+侵入链双验证〔哈希+Ordinal_509 串比对 0x7fffffff〕→实例节点）；与 E-0129 事实⑨ SND 查重表同构互证。
- 播放链静态面闭合：标签→哈希桶→实例域→三模式选择→提交。
- 轮 8 事故配方入档：python heredoc 转义把控制字符写入 Rust 字面量（两轮手术修花）→Edit 整块重写收口；教训=Rust 源码转义补丁禁走 python 字符串拼接。
- 竞速配方二：rebase 冲突+管道吞退出码→链继续误 CAS/误推——防护=CAS/push 前单独显式跑 merge-base 先验（不与 rebase 同链）；main 复位配方=update-ref main <origin值> <误值>。

### 轮 10：slk 跳过臂修复+姊妹表消费（E-0229 勘误+E-0279 增补二；零新 REA job）

- 触发链：UISounds/DialogSounds 消费→DialogSounds 头部 P 记录带→查库 e0229b raw 复读引擎体→**未知首字母≠错误=if-链无臂直落跳过**（-1002 门=全部非 N 记录）；产品 UnknownRecord 错误臂=分叉，删除修复。
- 消费：UISOUNDS/DIALOG_SOUNDS 常量族+真档锚（InterfaceClick/MouseClick1.wav/ItemDrop WANT3D→1；DialogSounds 六列变体形=Flags@X5 管道分隔/FileNames ;E 残迹/.mp3 族/2438 标签〔游标承接行含〕）。
- 坑：①手抄 64 位 sha 差一位（以 manifest grep 为单一源）；②探针显式 X1 过滤漏游标承接行（2230 vs 2438——装载器游标语义才是真值）；③slk.rs:19 doc 警告=既有非本刀。
- 验证：soundinfo 4/slk 8/objdb 14/objdata 4/音频族回归绿；clippy 触及零新警。
- 轮 11 收口：Ambience(90 行)/Anim(593 行·16 列声明) 双表消费——SoundInfo 族五表全量单一装载器；soundinfo 5/5+回归绿。坑复盘=python heredoc 双重编码 mojibake+反斜杠塌缩+相邻换位哈希（三轮手术）→**含中文/反斜杠/长哈希的代码与文档注入一律 Write 工具写块文件+python 只做字节拼接**（本轮配方固化）。
- 轮 12（验收刀）：全量 `powershell -File ./war3rs.ps1 test`（w24 隔离 target）实测 **270 套件 2708 passed / 0 failed / 0 ignored**（exit 0，含他窗轮间新落测试），日志 D:/Temp/w24-r12-full-test.log——轮 5..11 累计码面总验证收口。
- 轮 12 查库定谳（零 REA）：点击链 FUN_6f33b500=纯转发、FUN_6f33bc20=thiscall ECX=调用方已解析对象（标签=逐调用站点、57 callers）——点击音标签源取证=逐屏菜单域（w22 在途），按撞面声明不越界，登记为菜单窗候选。

### 轮 13：AUDIO-EV2 纯取证窗（E-0279 死亡音源闭合＋勘误 12-03⑤＋E-0280① 执行向量；零 REA job 零写码）

- 开窗：任务书 AUDIO-EV2（开窗 HEAD=50d1b728，班中 HEAD 前移 818b08d2＝他窗菜单/对局文档与 crates 在途件，与本窗文件面零交集）。查库先行勘正任务书沿留单：E-0279②③④（E-0283/12-03 尾项窗已闭）、E-0280① asm 裁决（E-0283 事实②已闭）——真空洞＝E-0279①死亡音域与 E-0280① 执行级向量。
- 取证：`evidence/parsers/probe_e0279b_sndx_deathchain.py` 62/62（--write 双跑同哈希 `5d634d66…2930`）→ `evidence/summaries/e0279b-sndx-deathchain.txt`；Game.dll `e04d1716…`。四段＝Q1 静态（6f765130 魔数表七臂+SND 臂→6f33b210→AnimLookups 表 0x6fbe6094→节点+0x1c→6f33b890→播放核；触发 6f12ec90→6f77c280 步长 0xdc→6f77cdd0→[model+0xcc]；6f186d30 七直调方/4 站 edx=0x6f765130）；Q2 语料（修正 EVTS 遍历：953 模型带 EVTS、SND 码 863、AnimLookups 命中 849/落 AnimSounds 847、死亡钉 5 枚、单位模型带 SNDX 281）；Q3 执行台 A（da10 V1–V10：+0x70 提交≠0 恢复/==0 保持、三模式/越界/零变体/SCALEPRIORITY=基+序号 1002/master 门）；Q4 执行台 B（真 6f008b70 池＋真 6f008d30 表＋真 6f32f2c0 装载＋真 6f33b210 消费端到端：4 钉码捕获/缺席 miss/M 首字类别门反证）。
- 勘误：12-03 增补⑤「死亡音链」链形不成立（6f6a7730/60/00＝AnimKind/AnimSub/AnimAttach 叶单例取表器、6f33def0＝内容装载尾非音频提交；该带＝CUnit vt+0x88 模型态设体，E-0264 增补⑤已正名）；死亡音真源＝模型 EVTS `SNDX+码` 事件→AnimLookups→标签→播放核（e0279.md 增补⑥-⑨；e0280.md 执行向量节）。
- 台账勘正：行 34「登记：e0278.md/e0279.md」→e0280.md（轮 1 实登记面；TRACKS 待核清单 #10 归属=音频窗，随本节裁决销行并留 commit 记录）。
- 登记：e0279.md 增补⑥-⑨＋e0280.md 执行向量节＋EVIDENCE E-0279/E-0280 行增补 token＋TRACKS TR-AUDIO 待取证行/台账末节索引行/待核清单销行＋本节＋任务记录 `.zcode/plans/audio-ev2-20261209.md`。
- 沿留：AnimLookups 桶链走查第二节点（执行台合成环境未练）；FPT/SPN/UBR/MRF/MRD 分派臂体；6f76c6f0 第二 SND 站触发宿主链；0x6f35a0d9 标签实参回溯与 bc20 控件类归属（12-03 维持）；E-0151 运行期只登记不领；U-E8-①（DAT_6fbe5944 bit0 置位站，MENU-E8-W 1b9a9202 移交音频域）。
- 验证：evidence_index_format 隔离树实跑读数见任务记录；全量未跑（多窗口令 2026-12-05）；零 REA job、零 War3.exe、零 crates/、零视觉判读。

### 轮 14：AUDIO-EV3 纯取证窗（轮 13 沿留＋域移交件清账；零 REA job 零写码）

- 开窗：任务书 AUDIO-EV3（示号开窗 HEAD 6454df43；开工实读 b2c393d7——他窗已落 cb05b337 HUD-EV10/b2c393d7 MENU-E0287-EV2，与本窗文件面零交集）；保号=轮 14（`AUDIO-EV3`/`轮 14` 全库零命中）。
- 查库先行勘正任务书：①五分派臂体（SPL/FPT/SPN/UBR/MRF/MRD）raw 早在库（e134b/e124b/e0297f，精灵/覆盖层/模型装载域）非音频空洞——音频切片=臂内到达 `FUN_6f33b210` 的面；②0x6f35a0d9 宿主 FUN_6f35a010=小地图警报体非控件点击（E-0258/E-0333 在档）。
- 取证：主探针 `evidence/parsers/probe_e0279c_audio_ev3.py`（组装静态甲乙＋语料＋三执行台；自检 **174/174**；--write 双跑同哈希 `f429af34f2104a0b1e94fc4f4b5aaaff0afaef9aaa2f0a6ca82b3458f35d2858`）→ `evidence/summaries/e0279c-audio-ev3.txt`；模块件八（e0279c_static_{common,a,b}/e0279c_corpus/e0279c_bench_{common,table,events,provider}）。Game.dll `e04d1716…` 哈希门。
- 定谳五面（e0279.md 增补⑩-⑮）：②第二 SND 站 0x6f76c6f0 宿主链＝SPN 臂经 FUN_6f12f960 装 spawn 模型内容体 [ctx+0xcc]，调用站唯一 FUN_6f77cdd0（ECX=记录+0x58+4）；勘误候选=「装载期回调」改运行期逐事件；③SPL/FPT 臂音频门=贴花节点 +0x35（Splats 数据库 Sound 列；SplatData：AWBS×13/AWST×13 全水面足迹族）≠NULL 送解析器；FUN_6f33b210 全站恰 3；⑤FUN_6f35a010 警报体 E8 站 17、标签三源（零标签/ResearchComplete 种族皮肤版名 FUN_6f324ad0 CustomSkin 域/能力虚槽 vt+0x34c）；勘误候选=12-03「+种族后缀」实为皮肤键解析；bc20 宿主 RTTI 普查=7 帧类虚表＋4 bnet case 臂（非同类对象）；④U-E8-① 闭合=置位站 0x6f32b12c∈FUN_6f32b0c0 提供者回退环（AIL_enumerate_3D_providers→逐档试开，败置旗降档），与拆除/重建体关系经真字节+执行台双通道；①桶链第二节点=真表 613 行全量执行台（Add 头插不查重→查询链首=末行 LIFO；ALSD→LavaSpawnSplit；扩容 11 次→0x1fff 上限 8192 桶、最深链 11；类别门六档向量）。
- 相邻面顺手：⑥声音选项位字 DAT_6fb694a4 位↔偏好键（FUN_6f023310 跳表：positional→0x1/environmental→0x2/music→0x200/sfx→0x8/ambient→0x400/movement→0x10/unit→0x20；0x40/0x80 无站=初态恒开）——E-0129 未决②收窄；勘误候选=「位字初值 0x7f」系邻字段 0x6fb694a0 错位误读（真值 0xffffffff）。
- e0280.md 本班零增量（+0x70 执行向量 EV2 已闭；本轮无 6f3327a0 新事实）。
- 登记：e0279.md 增补⑩-⑮＋沿留节＋EVIDENCE E-0279 行增补 token＋TRACKS 音频三行（台账索引/待取证/前沿）＋台账轮 14 节＋任务记录 `.zcode/plans/audio-ev3-20261209.md`。
- 验证：evidence_index_format 隔离树实跑读数见任务记录；全量未跑（多窗口令 2026-12-05）；零 REA job、零 War3.exe、零 crates/、零运行期探针、零视觉判读。

### 轮 15：AUDIO-EV4 纯取证窗（e0279 增补沿留可静态四项＋E-0129 未决②残余清账；零 REA job 零写码）

- 开窗：任务书 AUDIO-EV4（示号开窗 HEAD=2ba847be，开工实读同值；班中前移 063c7af4＝CHAT-HIST2-W 菜单线、终基 4bd69c59＝菜单线多窗，与本窗文件面零交集）。保号=轮 15（开窗实读台账末节＝轮 14；`AUDIO-EV4`／「轮 15」全库零命中）；提交前重读台账末节核定未抢号。
- 范围：e0279.md「增补沿留」可静态四项＋E-0129 未决②残余；E-0151 运行期面只登记不领。
- 通道：零桥 capstone＋uc_emu32（桥冷：驱动未运行、队列 9 件他窗，不预热不动队列）；零 War3.exe、零运行期探针、零 crates/、零新 E-ID。
- 查库先行勘正任务书：两寄存器掩码站宿主非「存档带/回放带」（FUN_6f1c7fe0 世界启动编排已正名）；FUN_6f3208a0 两登记站=重建/拆除体的控制台命令注册（E-0328 Cheat native 同族在档）；FUN_6f76a410/写方 e0293a/b raw 在库复读不重投。
- 取证：`evidence/parsers/probe_e0279d_audio_ev4.py`（自检 **135/135**；--write/--check 双跑同 sha256 `f129e03f314baa75c526f60dbd4e33bebbb3c7b90cf21e40a8ce232ec3cf9c7b`）→ `evidence/summaries/e0279d-audio-ev4.txt`；模块件 `evidence/parsers/e0279d_{static,bench}.py`。Game.dll `e04d1716…` 哈希门。
- 定谳四面（e0279.md 增补⑯①-④）：①两寄存器掩码站宿主＝FUN_6f1c7fe0 世界启动编排（保存/恢复体+异常展开函子＝世界启动全程 sfx 静音、退出还原——勘正「存档带/回放带」读法）；FUN_6f3208a0＝'SMDisable' 控制台命令处理函数、重建体 9/10 站 SM 命令族注册/拆除体注销、分发体=E-0328 Cheat native 落点；②SplatKeys 宿主 0x6fbee0d4＝TSHashTable<CSplatKeys>（RTTI 定谳）：构造双通道/惰建 grow/GetOrAdd/写方/缺省支（SUCK/NULL）/列映射勘正（SplatData Sound→+0x78、Water→+0x74；UberSplatData Sound→+0x58——勘正增补⑪「双槽」读法）＋执行台①（ctor 布局/惰建/GetOrAdd/缺省支/同桶共链/查询回环）；③位字消费站全表（22 直接引用＋寄存器 test 门 7 站两指令形）＋执行台③（FUN_6f33d2c0 7 掩码三态：位字终值全对＋联动差集链＋从动表 bit3→0xbc 级/0x400→or8/bit9→FUN_6f339290 音乐停链（清臂 ecx=0/置位臂 ecx=1）/bit0·2 零从动）＋消费门 bc20/b890/b670/b330 真字节——E-0129 未决②收口＝执行级；④回调 A 0x6f76c6d0＝条目号穿透的移除请求登记器：安装链七站（回调 imm32 全 .text 恰 1 站 0x6F76C8E1）、触发站 FUN_6f77ba30 越界帧（全 .text 恰 1 站 0x6F77BAF4——E-0332⑥ 触发链闭合）、带驱动 FUN_6f7637e0 移除旗链、渲染记录 ctor 显式清 +0x34（**E-0297 未决⑦「栈残差」勘正不成立**）；0x6f816458 宿主域＝MDX '@@@@' 终校验 FUN_6f8163f0（[ctx+0xcc] 类域 setter 零 E8 调用方＝静态死支恒空——异类同偏移）＋执行台②④乙（真安装/越界帧触发/上界门/返 0 短路/移除支释放；早退两态 0x405/0x425 真字节）。语料勘正候选两条：UberSplatData INIT 行 Sound=INIT 自名（非全 NULL）、列映射 Sound 单槽（非双槽）。
- 事故实录：T4 扩容真链（FUN_6f765b80 未 dump 体）在 unicorn 执行触发**三次整机卡死重启**——T4 降级为不触发扩容的同桶共链向量（5 名），扩容面带界沿留归桥；t9 回调非空三态同因（func 桩返回后 esi 毒值入返回址）降级静态承载（MDX [ctx+0xcc] 静态死支已钉），真机/用户配合面归 TR-HARNESS。
- 登记：e0279.md 增补⑯①-④＋沿留节收口＋EVIDENCE E-0279 行增补 token（BLOBFILE）＋TRACKS 台账行/待取证行（BLOBFILE）＋台账轮 15 节＋e0129.md/e0297.md 收口注记＋任务记录 `.zcode/plans/audio-ev4-20261209.md`＋探针三件＋摘要。
- 验证：探针 135/135（--write/--check 双跑同哈希 `f129e03f…`）；evidence_index_format 隔离树实跑读数见任务记录；全量未跑（多窗口令 2026-12-05）；零 REA job、零 War3.exe、零 crates/、零运行期探针、零视觉判读。
### 轮 16：AUDIO-W4 纯消费写码窗（E-0279 增补⑯②×⑪ 消费；零 REA job）

- 开窗：任务书 AUDIO-W4（开窗 HEAD 主目录多窗在途树；对账先行——War3.exe `487622df…`/Game.dll `e04d1716…` 哈希核过；台账末节核定=轮 15 未被落号，本窗认领轮 16）。任务书候选清单对账修正两条：①增补⑯③（位字消费站）已被 AUDIO-CAT-W 消费（audio::category::PREF_MASKS 单源在档），不重做；②「产品 image_splat.rs 已建模 SplatData/UberSplatData/SplatKeys 列偏移」前提不成立——产品仅 UberSplatData 列名寻址承载，无 SplatData/SplatKeys 建模也无偏移可改，「核对现有列偏移改码」修正为按勘正证据新增建模。
- 落码：新 `crates/war3/src/soundinfo/splatkeys.rs`（常量族/fnv1/SplatKeysRegistry 行为面/SplatDataTable/splat_audio_label 臂切片；扩容重分布不建模＝FUN_6f765b80 未 dump 带界沿留、触发仅计 grow_requests）＋`soundinfo.rs` 注册＋`image_splat.rs` 勘正承载两常量＋doc（零行为变化）。
- 缺席登记面：③SM 控制台命令族（产品无控制台命令域不造域）/①世界启动静音带（无宿主）/④回调 A 移除旗链（会话带宿主缺席）/四 dword 内容文件解析（E-0293 未决3 显式参数承载）；E-0151 维持只登记不领。
- 验证：audio_splatkeys_e0279 10/10＋音频/soundinfo 同域九套件 64/0＋image_splat/fx_env 域六套件 96/0（render_splat_e0300 直跑两红=TEMP 根写拦截 2026-12-10 环境漂移面，TMP/TEMP 重定向子目录 16/16）＋cargo check -p war3 --features render --lib EXIT=0＋触及件 rustfmt 幂等＋行尾守恒；evidence_index_format 读数见任务记录；全量未跑（多窗口令 2026-12-05）。
- 登记：e0279.md 消费注记五＋EVIDENCE E-0279 行开发列 token＋TRACKS 台账行轮 16＋tr-audio.md 前沿行＋本节＋任务记录 `.zcode/plans/audio-w4-20261210.md`；零 War3.exe 启动/attach、零运行期探针、零视觉判读。

### 轮 17：AUDIO-EV5 纯取证窗（AUDIO-W4 沿留「归桥」项清账＝FUN_6f765b80 扩容重分布体；REA job 三笔零执行台）

- 开窗：任务书 AUDIO-EV5（开窗 HEAD=5aa0391a 实读；台账末节核定=轮 16 未被落号，本窗认领轮 17）。哈希动前核对 War3.exe `487622df…`/Game.dll `e04d1716…` certutil 实跑一致；哨兵 clean。
- 查库先行：FUN_6f765b80 在 e0279.md 4 站（增补⑯② 执行台①「体未 dump＝带界沿留归桥」）＝空洞投 job；e0279d 摘要/在档 raw 复读不重投（fnv/colliding_names/T4 断言机械转录自 bench）。
- REA job 三笔（共享热桥 pid 35260 队列 0，首项 open_binary）：a＝体 dump（info/伪码/装配/callers/callees/xrefs＝单 caller 站 0x6f769129、callee {0x6f76cdf0,0x6f76be60}）；b＝伴从四体＋保桶体装配；c＝工厂/realloc 体。raw 三件入 evidence/raw（sha256 `46c6b6d7…`/`e573ffc0…`/`cdc007a8…`）＋job 定义三件入 evidence/jobs/。
- 定谳五面（e0279.md 增补⑰①-⑥；探针 `probe_e0279e_audio_ev5.py` 51/51，--write/--check 三跑同 sha256 `0d527aaa…`；摘要 `e0279e-audio-ev5.txt` 含 184 条逐指令转录 §A）：①体界 3 段 485B（329+99+57，三段 sha256 钉）＋体界外伴随段 0x6f765d34..6f（排水环，静态零外部入站＝沿留）；②语义＝loop1 逐桶弹头（bucket.+8 锚槽自推进）→栈上空桶形局部 cell 尾插→resize（Storm!405 realloc＝旧块释放语义、失败回落 401+拷贝+403；**扩容全程零节点释放**）→loop2 规范化 {0xc,self+4,~self+4}→掩码:=param−1→loop3 弹局部头→hash&新掩码→新桶尾插（保序搬运）；节点桶链 cell＝节点+0xc/+0x10、MRU cell＝+0x14/+0x18（增补⑯② 节点域表补全）；③触发＝衰减缓存累积器（每探测先 ≤3→0/≥4→−3、逐节点+1、>13 触发、触发前清 0；mask≥0x1fff 永不扩容＝8192 桶封顶；实参＝mask×2+2＝新桶数；单探针阈 14；返 1→GetOrAdd 重算 idx）——勘正候选＝旧读「链深阈值 13」精化；④插入序双形态＝工厂 FUN_6f767db0 头插（Ordinal_401(0x40+名长)）/grow loop3 尾插；e0279d T4 走查编码 next=[柄+0x10] 逐字节互洽（cell=柄+0xc、f4=cell+4）；⑤模型向量 v1–v5（**零 unicorn**——AUDIO-EV4 事故体的执行级承载改走纯 Python 忠实转录）＝封顶梯 11 次 grow/T4 实况重放（ZZZZ+N0000 同桶 &3=1、walk=[N0000,ZZZZ]、total==2 与 bench 断言逐值对合）/触发第 6 名 N0031（链长 8）→mask7＝T4 共链拆分 ZZZZ→桶5、N0000→桶1（保序逐名断言）/阈值 13-14/衰减表。
- 勘正候选二件：T4 登记「5 个 mod-8 碰撞名」实况＝1 名（colliding_names(5,8) 实返 ['N0000']；N0000..N0007 恰散满 mod-8 八桶，函数返回＝最长桶列表；「5」为实参非返回；bench 断言与 1 名自洽零数值冲突）；「链深阈值」精化为衰减累积器。
- 消费面登记（零 crates/，归后续消费窗）：splatkeys.rs「扩容重分布不建模＝带界沿留」可升级＝重分布建模（v1–v5 即验收向量）＋grow_requests 升级衰减缓存模型＋保桶注记精化＋fnv1 名＝项目内名注记。
- 登记：e0279.md 增补⑰＋增补⑯② 沿留行扩容面闭账＋台账轮 17 节＋tr-audio.md 前沿行＋任务记录 `.zcode/plans/audio-ev5-20261210.md`＋探针/摘要/raw 三＋job 三件。EVIDENCE.md/TRACKS.md 不在本窗文件域（索引 token 归收班窗，R168/E-0338 先例）。
- 验证：探针自检 51/51（--write/--check 三跑同哈希 `0d527aaa88425236d35b57186e4a170ad148177ab900f47635fe88c15c0c387f`）；行尾守恒（e0279.md 纯 LF 追加＋⑯② 沿留行行内替换、tr-audio.md 纯 CRLF 行内替换、台账纯 CRLF 追加、探针/摘要/任务记录 LF 新件）；零 crates/、零执行台（零 unicorn）、零 War3.exe 启动/attach、零运行期探针、零视觉判读；全量未跑（多窗口令 2026-12-05）。
### 轮 18：AUDIO-W5 纯消费写码窗（E-0279 增补⑰ 消费＝扩容重分布＋衰减缓存触发落码；零 REA job）

- 开窗：任务书 AUDIO-W5（开窗 HEAD=4616d9a0 实读；台账末节核定=轮 17 已落库〔AUDIO-EV5，4616d9a0〕，本窗认领轮 18）。哈希动前核对 War3.exe `487622df…`/Game.dll `e04d1716…` certutil 实跑一致；哨兵 clean。查库命中即引＝E-0279 增补⑰全文（e0279.md ①-⑥）＋`evidence/summaries/e0279e-audio-ev5.txt`（v1–v5 验收向量＝摘要 L11–15，预期值机械摘自摘要不取自实现输出）＋探针 `probe_e0279e_audio_ev5.py` s4_model（向量构造式逐句转录）＋e0279d 摘要（T2–T4／GetOrAdd 流程）；零新 REA job。
- 落码三件（`crates/war3/src/soundinfo/splatkeys.rs` 单文件：模块头②③④＋常量族＋行为面）：
  - ①重分布建模＝`FUN_6f765b80` 逐指令转录行为面：`SplatKeysRegistry::grow`（loop1 逐旧桶弹头＝头出序→局部链尾插→resize〔新空桶区＝loop2 规范化行为面〕→掩码:=param−1→loop3 弹局部链头 hash&新掩码 新桶尾插＝保序搬运；扩容全程零节点释放、旧数组块 realloc 语义注记）。勘正采纳＝扩容实参 **mask×2+2**（LEA EAX,[EDI*2+2]、EDI=mask，摘要 L8／L11 grow_log[0]=8）——修落码首跑「2n+2 之 n=桶数」错位（n=掩码：mask 3→8 桶非 10），旧套件钉 `GROW_NEW_BUCKETS(4)==10` 按⑰③改 `(3)==8`。
  - ②grow_requests 升级衰减缓存模型＝`FUN_6f7690b0` 字节级转录：`reserve_probe`（封顶门 mask≥0x1fff→ret0 永不扩容＋衰减 ≤3→0／≥4→−3＝纯函数 `probe_cache_decay`＋走链逐节点 +1＋cache>13 触发〔13 不触发〕＋触发前清 0＋触发实参重算 idx）；`grow_requests()` 语义＝实际扩容次数（＝grow_log 长度），新观测面 `grow_log()`／`probe_cache()`／`bucket_chain()`；`GROW_CHAIN_DEPTH`→**`GROW_CACHE_THRESHOLD`**（勘正候选二采纳：「链深阈值 13」精化为衰减累积器语义）＋新常量 `PROBE_CACHE_DECAY`=3＋触发站族四钉（0x6f7690b9／90cb／90fa／9129）＋伴从体三钉（FN_RESIZE 0x6f76be60／FN_CELL_CLEAR 0x6f76cdf0／FN_CAPACITY_GROW 0x6f76ade0）。
  - ③保桶注记精化＋勘正两件采纳＝模块头④「扩容重分布体未 dump」项闭账（增补⑰ 已闭；沿留四小件＝伴随段排水环入口／FUN_6f767470 规范站／FUN_6f76ade0 shrink 粒度／TR-HARNESS 真机面）；fnv1 名＝项目内名注记（实式 `(h^byte)×0x01000193`＝FNV-1a 形，行为不变）；T4「5 个碰撞名」勘正注记（colliding_names(5,8) 实返 ['N0000'] 1 名、「5」为实参非返回；本组 5 名＝独立机械推导自洽零冲突）＋fnv 钉 N0000=0x1735d401＋&7 拆桶位（ZZZZ→5、N0000→1）。
- 验收向量 v1–v5（`audio_splatkeys_e0279` +5 测＝15/15）：v1 封顶梯 400 名全同桶 &0x1fff→mask 梯 [3,7,…,8191]＋grow_log [8,…,8192]＋封顶后探测恒不扩容；v2 T4 实况重放（total==2／mask 3／cache 1／walk=[N0000,ZZZZ]）；v3 触发＝ext[6]=N0031 探时链长 8→mask 7＋桶分布 {1:[N0035,N0022,N0013,N0008,N0000], 5:[N0031,N0026,N0017,N0004,ZZZZ]}＋保序搬运逐桶断言；v4 阈值＝探前链长 13 不触发／14 触发（13/14 节点桶＝隔离插入期缓存累积构造：B=插名、E=空桶 0 直探纯衰减，cache 轨机械核算）；v5 衰减表 {0,1,3→0; 4→1; 5→2; 13→10; 14→11}＋空链不触发。
- 缺席面：resize 内存侧（Storm!405 realloc／失败回落 401+拷贝+403）＝行为面新空桶承载、内存语义注记不落码（无进程模型）；shrink 路径（本表无收缩入口）；真机运行期面归 TR-HARNESS；E-0151 维持只登记不领。
- 验证（定向；全量未跑〔多窗口令 2026-12-05〕）：audio_splatkeys_e0279 **15/15**（首跑 12/3＝扩容实参桶数错位红，按⑰③勘正修复后全绿——班中一红如实记录）；同域音频/soundinfo 九套件 **64/0**（backend 10／category 5／e0129 4／pool 5／variant 6／doodad 4／animlookups 7／e0279_e0280 6／tail_win 17）；image_splat/fx_env 八套件 **83/0**（render_splat_e0300 直跑两红＝在档 TEMP 根写拦截环境面，TMP/TEMP 重定向子目录后 16/16〔AUDIO-W4 同配方〕；gpu 5／w 21／battle_fx_env e0313 五套件 8+8+6+12+7）；cargo check -p war3 --features render --lib EXIT=0（warning 全数既有面，零 splatkeys 新警）；触及两件 rustfmt 幂等＋行尾守恒（splatkeys.rs／套件纯 LF 守恒、台账纯 CRLF 追加）。
- 登记：台账轮 18 节＋任务记录 `.zcode/plans/audio-w5-20261210.md`；EVIDENCE.md/TRACKS.md/tr-audio.md/e0279.md 不在本窗文件域（索引 token 与轨道行归收班窗，R168/R174 先例）；零 render/（SPLAT-STRIP-W3 在途）、零 world_runtime/tick/ai、零 glue/cases/font（FONT-W2 在途）、零 evidence/ 证据档、零 dist/.local 出包面、零 menu_resolution_*、零两份 loadchain-accept 任务记录、他窗在途件零触碰零卷入；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

### 轮 19：AUDIO-W5R 对账核转＋缺席面③条件落码窗（任务书①②查库对账定谳零重复落码＋E-0279 增补⑯①甲世界启动静音带落码；零 REA job）

- 开窗：任务书 AUDIO-W5（快照「台账末节＝轮 17」）——实读末节＝轮 18（AUDIO-W5，3897af93，2026-12-10 22:30 落库）：任务书①②（E-0279 增补⑰ 消费面）已被轮 18 全量消费，按任务书④／R218·R202 先例转对账核转、零重复落码；③未被消费→按「在档证据闭合才落码」裁断。开窗 HEAD 26e21a33（班中前移至 351d8467，与本窗文件面零交集）。哈希动前核对 War3.exe `487622df…`/Game.dll `e04d1716…` sha256sum 一致；哨兵 clean。
- 对账核转（①②）：轮 18 两件自落库零漂移（`git diff 3897af93 HEAD` 与工作树 diff 皆空）；第二通道独立模型（`.local/audio-w5-recon/indep_model.py`，直接转录 raw 汇编 FUN_6f7690b0/FUN_6f7682d0/FUN_6f767db0 与 §A，不抄 EV5 Sim，零 unicorn）19/19 复现 e0279e 摘要 L11–15 全部向量；`reserve_probe` 与 raw 保桶体汇编逐指令对合。轮 18 的 e0279.md 消费注记由本窗补登（消费注记六）。
- 对账勘正候选三件（登记开放；本窗对轮 18 已落码零改动）：甲＝产品 `get_or_create`「同名命中早退」无引擎对应（FUN_6f769790 伪码／FUN_6f7682d0 汇编＋e0293 摘要 L235+ 伪码／工厂 FUN_6f767db0 汇编三体零查找支、EV5 模型 Sim.insert 同形；引擎每次必探测必建节点头插，产品命中即返——仅同名重复可区分、零生产消费者；同名重复向量未入档）；乙＝查询比较策略已在档（FUN_6f76a410 哈希∧Ordinal_509 名串双验证），产品模块头④「未证」陈述过时、`query` 仅比哈希；丙＝累积阈站址口径（摘要 L8 cmp@0x6f7690f6 vs 详情档⑰③/产品常量 ja@0x6f7690fa）＋摘要 raw 路径注记缺 `raw/`＋MRU 链重挂未建模未列。
- ③裁断与落码：**世界启动静音带＝钉级闭合→落码**——新 `crates/war3/src/audio/category/silence_band.rs`（`save_and_mute`＝入口保存体 FUN_6f1bb270〔保存值＝word&8 原值→apply(8,false)〕、`restore`＝出口恢复体 FUN_6f1bd9e0〔apply(8,保存值≠0)〕、站址八钉；`category.rs` 加 `pub mod silence_band;`＋证据锚一句＋SFX doc 指针）；新套件 `audio_category_e0279b` 7/7（先复读 e0279d 摘要 LF 归一 sha256 f129e03f… 锚串与 e0279d_static/e0279c_static_a 钉元组共 27 条，再断言 B1–B6）。**SM 控制台命令族＝在档证据不闭合→零落码、登记未决**（重建体注册站计数矛盾：摘要 L13「9 站」vs 详情档⑯①「10 个」；名↔处理函数配对表未列；处理体仅 FUN_6f3208a0 有钉）；产品宿主现状＝Cheat 命令面仅有名集合注入（tick_exec `register_cheat_command`）与命中计数，注册/注销/分派与处理函数面未建模（动态注册支归 U-M4）。
- 顺手勘正一件：`audio::category::tests::initial_word_is_all_open_and_pref_bits_subset` 钉 `PREF_MASK_UNION == 0x62b` 漏 `0x10`（movement；七键并集实为 0x63b），自 24bd6035 起 lib 单测即红——改钉 0x63b（仅测试字面量，产品行为零变）。
- 缺席面：静音带宿主接线未做（保存站须在世界初始化之前、恢复站在跑 main 之后，早退/异常路同样恢复；归 game_client 世界启动序列接线窗——bin/game_client 不在本窗文件域）；E-0151 维持只登记不领；真机运行期面归 TR-HARNESS。
- 验证（定向；全量未跑〔多窗口令 2026-12-05〕）：新套件 audio_category_e0279b 7/7＋同域十套件 79/0（audio_splatkeys_e0279 15／audio_backend_e0029_e0129 10／audio_category_e0279 5／audio_e0129 4／audio_pool_e0237_e0129 5／audio_variant_e0280 6／battle_doodad_audio_e0324 4／soundinfo_animlookups_e0279 7／soundinfo_e0279_e0280 6／tail_win_audio_render_20261203 17）＝86/0 EXIT=0；`cargo test -p war3 --lib audio::category` 5/5；`cargo check -p war3 --lib` EXIT=0（1 既有告警＝prmaps_patrol.rs erefs）；变异红证两处（M1 恢复体恒置位→B4 红、M2 保存值布尔归一→B1 红）后还原逐字节核对；rustfmt 触及三件幂等、行尾守恒（三件纯 LF）。班中两次 LNK1104（测试 exe 被占用＝多窗期 target 争用，--no-run 重试收敛）。
- 登记：e0279.md 消费注记六（轮 18 补登＋对账结论＋勘正候选三件＋③落码与未决＋单测钉勘正）＋台账本节＋tr-audio.md 三处（可写刀行／待取证行尾段／前沿行）＋任务记录 `.zcode/plans/audio-w5r-20261211.md`；EVIDENCE.md／TRACKS.md 不在本窗文件域（E-0279 行开发/增补 token〔AUDIO-EV5 增补⑰、AUDIO-W5 消费、AUDIO-W5R〕与 TRACKS 台账末节索引音频行〔现停轮 16〕归收班窗）；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn。
### 轮 20：AUDIO-EV6 纯取证窗（SM 控制台命令族缺席面定谳＝R19 三缺口全收口；查库定谳＋零桥 capstone；零 REA job 零写码）

- 开窗：任务书 AUDIO-EV6（快照「台账末节＝轮 19 AUDIO-W5R f382c4e7」——实读末节＝轮 19 同值未变，SM 控制台命令族未被处置＝本窗保号轮 20）。开窗 HEAD 99151e74（班中并行窗在途：WSIM-W7/EV10 域 world_sim_sub/e0231/e0247/ws17 系、MENU-EV19 域 e0287/e0277、EVIDENCE-INDEX-W2 域 EVIDENCE/TRACKS、plan-sess_30216a08——零触碰零卷入）。哈希动前核对 War3.exe `487622df…`/Game.dll `e04d1716…` sha256sum 一致；哨兵 clean。
- 查库先行（定谳主通道）：①e0279d 摘要 L13「重建体 SM 命令族 9 站」清单 vs 详情档增补⑯①「回调 10 个」＝矛盾面定位；②在库 raw 零重证＝e0337eva `out-20261209032613-…e03v.json` results[7]/[8]（FUN_6f339df0/FUN_6f33d380 全体伪码 ev_4314ef5c…/ev_45dc601d…）机械抽取＝重建体 FUN_6f179ce0 出现 11 处＋拆除体 FUN_6f179e60 出现 11 处（伪码把首栈参 X 渲染为 arg0＝Ghidra 原型推断伪影）；③e0279d_static 探针 `1b:sm-band-10-cb-pairs`（135/135 在档）＝谓词「每回调恰 2 imm32 引用」成立但清单 10 件漏 0x6f320990；④E-0328 在档面＝仅分发体 Cheat 入口＋0x6fbe3c8c 表指针（SM 注册面不在档＝真洞确认）。
- 取证收口（零桥 capstone 真字节；`probe_e0279f_audio_ev6.py` 自检 52/52，--write 双跑同 sha256 `d137cf7bf97f1cc370ee0e332fc0b4c50b191aeff7c60c9f5029b66119253971`；摘要 `e0279f-audio-ev6.txt`）：三缺口全闭＝①注册站恰 11（0x6f33a05a..18a）＋注销站同 11 同序（0x6f33d3b6..d41a；全 .text 各恰 16＝本族 11＋邻接 5 站宿主 {FUN_6f35d2d0/6f707f00/6f736200/6f743aa0×2} 界外）；②配对表 11 对（ecx=名串互异 11 值 'SMReload/ps/ptm/SMLoadCustomSLK/SMUnloadCustomSLK/SMEnable/SMDisable/ChannelVolume/SMEnvironment/SMVerbose/SM3DVolumeScale'、edx=旗 {0,1,2}、栈参 (X,0,回调,0,0)、X=dword 常量槽 {0x6f989c24=8/0x6f989c28=3/0x6f989c2c=3/0x6f989c38=4}）；③处理体 11 体全量逐指令（3..21 指令/体）＝AUDIO-W5R 移交件闭合（0x6f3208d1 宿主＝FUN_6f3208c0 SMEnable 体，置位原语 FUN_6f339a60 站）。
- 勘正候选（登记开放）：⑯① 名单四记法无站对应＝{ChannelVolumes/SMReloadCustomSLK/SMAmbience/『ChannelVolume(0x6f3208a0)』}（0x6f3208a0＝SMDisable 原判维持）；真名单 ps/ptm/SMLoadCustomSLK/SMVerbose/SM3DVolumeScale 五件旧名单未覆盖；e0279d 摘要「9 站」叙事漏列；e0279d 探针 sm-band 清单漏件；e0337eva 伪码 arg0 读法＝伪影。
- 定谳＝三择一 b：证据不闭合→本窗取证收口（零 REA job——查库命中 raw＋零桥 capstone 全覆盖，无体 dump 语义需求）；证据现已闭合，消费面归下一写码窗（产品无控制台命令域建模＝`tick_exec::register_cheat_command` 名集合注入＋`flow_save` CheatState 命中计数本窗复读零漂移；落码形态候选＝SM 注册/注销/分发行为面，宿主耦合＝Cheat 分发域 E-0328/U-M4 动态注册支未建模——消费窗须先有控制台命令宿主承载或按缺席登记维持）。
- 登记：e0279.md 增补⑱（①②③④四节）＋台账本节＋tr-audio.md 三行（可写刀/待取证/前沿）＋任务记录 `.zcode/plans/audio-ev6-20261212.md`＋探针/摘要各一件；EVIDENCE.md/TRACKS.md 不在本窗文件域（E-0279 行增补 token 归收班窗，R186/R189/R224 先例）；他窗在途件零触碰零卷入。
- 验证：探针 52/52＋双跑同哈希 `d137cf7b…`；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 crates/、零 unicorn；全量未跑（多窗口令 2026-12-05）。
### 轮 21：AUDIO-W6 SM 控制台命令族纯消费写码窗（增补⑱ 三面消费落码；零 REA job 零新 E-ID）

- 开窗：任务书 AUDIO-W6（快照「台账末节＝轮 20 AUDIO-EV6 7eafe16d」——实读末节同值未变＝保号本窗）。开窗读数 HEAD 7eafe16d，班中前移两笔落库（dcd1beba WSIM-W7 R243／16cedc0a ERRATA-BATTLE-W）；并行在途 WSIM-EV10/MENU-EV20（battle 台账/e0231.md/tr-battle.md/ws17 系/menu-ev20 系/e0287 系 M＋未跟踪）零触碰零卷入。哈希动前 sha256sum 实跑一致 War3.exe `487622df…`/Game.dll `e04d1716…`；哨兵 clean。
- 消费对账：SM 面此前零消费记录（消费注记五 W4／六 W5R 均不覆盖 SM 族）＝零重复落码；增补⑱ 现读为准（①11 站勘正两旧读法／②11 对配对表＋勘正⑯① 四记法／③11 体全量逐指令／④定谳＝名集合注入形）。
- 落码（本刀允许域三件）：①`audio/sm_console.rs` 新模块——配对表 `SM_CONSOLE_COMMANDS` 11 行逐行机械转录（站址/名串址/名/旗/X 槽/回调）＋注销站 11 站按表序对齐（注销序＝注册序）＋`X_CONSTANT_SLOTS` 六件单源（含未引用两槽 0x6f989c30=4/0x6f989c34=3）＋`x_slot_value` 读面＋逐行 `call_face`＝增补⑱③ 十一 callee 注记（回调不执行）；②`tick_exec::unregister_cheat_command` 新增（注销原语 FUN_6f179e60 产品面，集合移除；register_cheat_command 文档补 SM 面消费者注记）；③`audio.rs` 声明 `pub mod sm_console`。注册/注销行为面＝`register_console_commands`/`unregister_console_commands` 按表序逐名经名集合注入/移除＝EV6 定谳「名集合注入形」沿；分发面＝既有 `Cheat` native 名集合命中零改动。
- 不造面：勘正⑯① 四记法无站对应件零落码；0x6fbe3c8c 静态表其余条目不猜；宿主耦合 E-0328/U-M4 动态注册支维持登记不造；沿留维持＝callee 语义面八体＋X 槽语义＋FUN_6f179ce0/6f179e60 原语自身语义（重复注册/未注册注销＝产品名集合承载不可区分面，本窗新登记低优）。
- ③CheatState 零漂移复读（EV6 复读维持本窗再读零漂移）：flow_save CheatState{last,dispatched,unmatched}＋cheat() 形零漂移＋Cheat 臂 known 闭包链零改动；套件 native 级断言钉死（初值 (0,0)／11 名全命中／"=" 复用／未知名未命中／"=" 无上一条返 None）。
- 验证：新套件 `audio_sm_console_e0279` **6/6**（EV6 摘要 sha256 `d137cf7b…` 门＋探针四钉表锚串＋配对表逐字段＋X 槽单源＋调用面＋注册/注销经 Cheat native 行为面）；同域回归 audio 系 7 套件 **52 测 0 红**（backend 10/category 5+7/splatkeys 15/variant 6/e0129 4/pool 5）＋tick_exec 系本窗面 0 红（e0328 35／bridge cheat 面 preload_cheat_and_campaign_bridge 1／jass_tick_exec 40／tick_runtime 33）；`cargo check -p war3 --lib` EXIT=0；rustfmt 四触及件二跑收敛幂等（state.rs blob 纯 LF 守恒、盘面 rustfmt 转 LF＝autocrlf 检出形无污染）；lib 内嵌单测 0 命中（1112 过滤）。bridge 其余 3 测（math_and_string_bridge/world_aux_bridge/empty_args_classification）红＝**继承红非本窗面**（12dc7972 gameclient-string-heap 运行期串堆 0x70000000 返值形漂移未同步该套件期望＝E-0328 域窗欠账，本窗零触碰零卷入，欠账移交该域窗）。全量未跑（多窗口令 2026-12-05）。班中 LNK1104 两笔（target 争用，--no-run 重试即收敛）；班中套件三红全自身笔误（字面表 id0 null 占位未 +1／"=" 复用上一条测试序〔未知名夹中间〕／期望值陈旧算术）修正后绿——"=" 复用无已知过滤＝E-0328 既有形如实落注。
- 登记：e0279.md 消费注记七（纯 LF 追加 509→540 行）＋台账本节（CRLF 追加）＋tr-audio.md 三行行内替换（可写刀③改已消费＋待取证沿留追加原语语义＋前沿最近一刀前置，行尾守恒）＋任务记录 `.zcode/plans/audio-w6-20261212.md`（新件）＋新模块/新套件各一件；EVIDENCE.md/TRACKS.md 不在本窗文件域（E-0279 行消费 token 归收班窗，R186/R189/R224 先例）；他窗在途件零触碰零卷入。
### 轮 22：AUDIO-EV7 纯取证窗（AUDIO-W6 轮 21 沿留三件清账＝注册/注销原语＋callee 八体＋X 槽四通道；REA job 五件零执行台）

- 开窗：任务书 AUDIO-EV7（快照「台账末节＝轮 21 AUDIO-W6 c9cf43e5/bdb56b76」——实读末节同值未变＝保号本窗）。开窗读数 HEAD 1eb2fcc2（班中他窗在途：WSIM-EV11 ws18 系 raw/jobs 未跟踪、RUSTFMT-RESTORE-W 域 audio/**＋audio_sm_console_e0279.rs 呈 M——零触碰零卷入）。哈希动前 sha256sum 实跑一致 War3.exe `487622df…`/Game.dll `e04d1716…`；哨兵 clean。
- 查库先行勘正任务书：callee 八体名单以 e0279.md 增补⑱③ 现文为准＝{6f33ccd0/6f33afa0/6f33a6d0/6f144e30/6f33bb90/6f33c300/6f33d9d0/6f179f20}（任务书列 6f145160＝在档件增补⑬ 零重证、漏 6f33ccd0）；在档命中即引＝FUN_6f144e30（E-0129 事实⑤）/FUN_6f145160（增补⑬）；真洞＝六 callee＋注册/注销原语＋写表体＋分发链。
- REA job 五件（共享热桥 pid 23144 队列 0，免 open_binary）：a＝原语三体（6f179ce0/6f179e60/6f179d50 各 info/伪码/汇编/callers/callees）；b＝callee 七体（六真洞＋6f33afa0 深体）；c＝X 槽面（read_bytes 0x6f989c24 40B＋0x6f989c20 8B＋六槽 xrefs）；d＝分发链（注册站双带 96B×2 read_bytes＋6f1772e0/6f178730/6f179980/6f17a2a0/6f1451b0 五体）；e＝ABI 收口（0x6f819136 thunk/6f179230 分发主入口/6f178cb0/6f177160）。raw 五件入 evidence/raw（sha256 `bae7d1eb…`/`033450ed…`/`b7c4b86d…`/`5f9c4802…`/`530bd8b3…`）＋job 五件入 evidence/jobs/。
- 定谳五面（e0279.md 增补⑲①-⑤）：①注册键＝Storm!#580(名串,0,0,0) 哈希高^低（0x6f819136＝STORM.DLL::Ordinal_580 6B 导入 thunk；9 压参借其 stdcall 清参弹前 4 残 5 转传）＋节点域全谱 {+0 键, +0x18/1c/30/34 哈希, +0x20 旗, +0x24 X 值快拷贝, +0x28/2c 拷贝臂, +0x38 名串, +0x3c "General", +0x40 回调}＋重复注册＝同键 GetOrAdd 覆写、未注册注销＝零命中零操作静默返、注销匹配键＝[节点+0x40]==ECX 回调指针；②X 槽四通道定谳＝按址快照 dword 值源→+0x24→分发参数解析消费面（8/3/4 值语义沿留＝FUN_6f78a8c0 未 dump；0x6f989c30/34 零引用＝非消费面）；③分发链六体（6f179230 381B 分发主入口/6f1772e0 85B 分发尾段 CALL [节点+0x40]/6f178cb0 25B memcpy wrapper/6f177160 84B 第二表 intern/6f178730 156B 主表 GetOrAdd/6f17a2a0 121B 摘除原语＋6f179980 82B 第二表清理）＝E-0328 在档描述体级补齐；④callee 六体逐体＋补体 6f1451b0 通道音量体（块步进 0x14/+0xc 音量槽/钳位 [0,1.0]/1<<通道掩码重应用）＝SM ChannelVolume 链全闭合；⑤6f179f20＝1B 纯 RET 空体（SMVerbose 处理体调用＝零操作）。
- AUDIO-W6「名集合承载不可区分面＝低优」升级材料：节点 +0x38 名串＋+0x24 X 值快照＋+0x3c 标签＋+0x40 回调＝同回调双名表节点层可区分；产品名集合承载差异面如实保留（消费窗按需升级）。
- 登记：e0279.md 增补⑲①-⑤（纯 LF 追加 540→636 行）＋台账本节（纯 CRLF 追加）＋tr-audio.md 两行行内替换（待取证沿留收口＋前沿最近一刀前置，纯 CRLF 守恒）＋任务记录 `.zcode/plans/audio-ev7-20261212.md`（新件 LF）＋探针/摘要各一件＋job/raw 五+五件；EVIDENCE.md/TRACKS.md 不在本窗文件域（E-0279 行增补 token 归收班窗，R186/R189/R224 先例）。
- 验证：探针 351/351（--write/--check 双跑同 sha256 `1d9caca0ebe5bd844440af15f77c70de4b4371809e055acd3ca032d47cbaa550`；班中自检红 5 笔全自身钉值/形状笔误修正后绿）；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 crates/；全量未跑（多窗口令 2026-12-05）。
- 沿留移交（增补⑲⑤ 七件）：X 值 8/3/4 业务语义（FUN_6f78a8c0）/FUN_6f179d20/第二表 0x6fbe3cb4 内层四体/四 callee 下游十二体/主表惰建两体（6f178090/6f178cd0）/+0x24 释放面/0x6f736280 勘正候选。
### 轮 22 消费记录：AUDIO-W7 SM 控制台命令族纯消费注记窗（增补⑲ 四面注记级对齐；零 REA job 零新 E-ID 零行为改动）

- 开窗：任务书 AUDIO-W7（快照「台账末节＝轮 22」——实读末节同值未变＝保号消费）。开窗读数 HEAD 147ee883；哈希动前 sha256sum 实跑一致 War3.exe `487622df…`/Game.dll `e04d1716…`；哨兵 clean。并行在途 AUDIO-EV8（e0279 增补节/台账轮 23 写权＝域外零触碰零卷入）＋他窗在途件（render walk·mod/tick_exec state.rs/e0340 系/menu-ev21a 系/plan-sess 会话件）零触碰零卷入。
- 消费对账：轮 22（AUDIO-EV7）零消费记录＝零重复落码；增补⑲ 现读为准（①注册/注销原语三体②X 槽四通道③分发链六体④callee 六体逐体⑤沿留七件）；查库先行＝EV7 raw 五件+job 五件在档即引（本窗零新 REA job）。
- 落注（允许域两 rust 件＋三共享文档）：①SMVerbose callee＝1B 纯 RET 空体正名——`sm_console.rs` SMVerbose 行 `call_face` 行内替换（旧注「call FUN_6f179f20→虚槽 call [ecx+0xc]＝报告打印形」系处理链路读法；EV7 定谳 callee 空体零操作、报告经处理体虚槽完成）＋套件增补「空体/零操作」断言面（原三钉维持）；②分发链全体承载注记升级＝头①补 `FUN_6f179230` 381B 体级链（'=' 复用 0x6fbe3b88/Ordinal_504 分词/Storm!#580 哈希→6f1793b0 主表查询/miss "Invalid command %s."/hit FUN_6f78a8c0 参数解析/FUN_6f1772e0 尾段 CALL [节点+0x40]＝回调/Ordinal_403 释放/Ordinal_501 '=' 缓存回写 0x100 cap）＋注册键定谳＝Storm!#580(名串,0,0,0) 64 位哈希高^低非时间戳落头注（替代旧「哈希二元组」记法）＋邻接宿主行按 callers 恰 6 更新（0x6f736200/280 勘正候选双读并录＝登记开放增补⑲⑤⑦）；③重复注册/未注册注销定谳＝头注④＋register/unregister doc＋套件注销面 doc（同键 GetOrAdd 全域覆写＋零命中零操作静默返幂等＋注销匹配键＝回调指针非名串＋同回调双名节点层可区分＝AUDIO-W6 低优面升级材料；产品名集合承载差异面如实保留）；④X 槽四通道定谳＝头注④/`x_slot` 字段/`X_CONSTANT_SLOTS`/`x_slot_value` doc 统一正名（按址快照 dword 值源→+0x24→分发参数解析消费面；8/3/4 值语义沿留维持；0x6f989c30/34 零引用＝非消费面数据带残留；0x6f989c20=0 在档注记）＋套件断言语对齐。
- 登记：e0279.md 消费注记八（纯 LF 尾追加 585→628 行、孤立 CR 1 保持）＋台账本节（纯 CRLF 尾追加）＋tr-audio.md 两行行内替换（可写刀③扩 W7 消费＋前沿最近一刀前置，纯 CRLF 守恒）＋任务记录 `.zcode/plans/audio-w7-20261212.md`（新件 LF）；EVIDENCE.md/TRACKS.md 不在本窗文件域（E-0279 行消费 token 归收班窗，R186/R189/R224 先例）。
- 验证：`audio_sm_console_e0279` 6/6＋同域 audio 系 11 套件 86 测 0 红＋lib `audio::` 14/14（sm_console 零内嵌单测）＋`cargo check -p war3 --lib` EXIT=0 零警＋rustfmt 触及两件 `--check` CLEAN＋行尾守恒（sm_console 纯 LF 215→250、测试件纯 CRLF 445→453）；执行通道＝用户 Temp（`target/debug/build/war3/*/out/` 新鲜件拷 `/tmp/audio-w7/` 执行；deps/ 陈旧件空输出误读作废＋LNK1104 两笔 --no-run 重试收敛＝多窗 target 争用非代码错）；全量未跑（多窗口令 2026-12-05）。
- 台账勘误观察（不改轮 22 节原文）：轮 22 节「e0279.md 纯 LF 追加 540→636 行」与 AUDIO-EV7 提交信息「540→585」不一致；本窗实读现 585 行、增补⑲①–⑤ 全文在档＝636 系笔误登记备查。

### 轮 23：AUDIO-EV8 纯取证窗（AUDIO-EV7 轮 22 增补⑲⑤ 沿留七件清账＝参数解析体 X 语义＋表内层七体＋下游十体＋勘误裁定＋释放面；REA job 九件零执行台）

- 开窗：任务书 AUDIO-EV8（快照「台账末节＝轮 22 AUDIO-EV7 147ee883」——实读末节同值＝保号本窗；班中并行窗 AUDIO-W7 落库 5d4257d8＝轮 22 消费记录节＋e0279.md 消费注记八，其提交信息明列本窗写权协调＝按新基点续写零冲突）。开窗读数 HEAD 147ee883（班中前移 5d4257d8 AUDIO-W7；并行在途 WSIM-EV12/MENU-EV21/BATTLE-NATIVE-EV e0340 系/render walk·mod/tick_exec state.rs M 件零触碰零卷入）。哈希动前 sha256sum 实跑一致 War3.exe `487622df…`/Game.dll `e04d1716…`；哨兵 clean。
- 查库先行：任务书 ③ 十二体全库 grep＝FUN_6f339670 在档多档（E-0149/E-0324/E-0129/E-0283）零重证、FUN_6f057d50＝E-0170 asm 体级在档零重证、其余十体＋②七体＋①FUN_6f78a8c0＝真洞；FUN_6f179d20＝E-0266/verdict master 有调用站记录（弃权族注册站语境）；0x6f736200＝E-0300 已 dump 全体（callee 零 6f179ce0＝勘误裁定关键材料）；e0279d 旧模型「+0x24/28/2c 帮助串」待①定谳勘正。
- REA job 九件（共享热桥 pid 23144 队列 0 免 open_binary；raw 九件+job 九件入 evidence/raw|jobs）：a 参数解析体 7call `bcbff1a1…`／b 表内层七体 35call `951cd086…`／c 下游音频五体 25call `1b5635ff…`／d SLK/环境五体 25call `f7a857f8…`／e 勘误裁定面 6call `151fcdb8…`／f 助体三体+三真值串 18call `1e94128c…`／g 站定位 4call `69518f42…`／h d20 caller+内层 GetOrAdd 5call `856fe81f…`／i teardown 双体 6call `d1fabac0…`。
- 定谳五面（e0279.md 增补⑳①-⑤）：①FUN_6f78a8c0 761B 体级＝callers [6f179230] 全引擎唯一＋ABI (ECX=strtok 上下文值, 栈 7 参 RET 0x1c)＋类型码表 {2=串布尔 "1"/"true"/"on"、3=strtoul、4=atof、5=atoi、8=字符串第二遍写 char*}＝**X 值 8=串参/3=整参/4=浮点参解锁；+0x20 旗语义升级＝参数个数**；缺参面（SM +0x2c=0→解析失败静默返）＋助体三件（6f78a7b0 分配/6f78a820 槽寻址/6f78a730 串区 grow）；②七体＝FUN_6f179d20 35B 哈希先行 trampoline（ECX=旗/EDX=X 槽/转传 ECX=0 名串 NULL；caller 6f35d610 两站 XOR byte 钉＝旗 0/X NULL；callers 恰 18 0x6f35dxxx 族＝E-0266 弃权族）＋第二表内层四体（6f179410 按标签/6f1794a0 按命令键/6f1771c0 挂载/6f17a320 摘除＝主表同布局）＋主表惰建 6f178090（mask=3 起步空桶自链哨兵）＋扩容 6f178cd0（链长>13→mask*2+2，上限 0x1ffe）＋补件 6f178870 内层 GetOrAdd；③十体 dump＋两件在档零重证（按旗选类停播/延迟释放引用计数/起播裁决体〔VERBOSE 虚槽报告站＋音量 0 告警站〕/薄宿主/收尾体 0.08f 重布防/SLK 装载薄壳/SysMessage 派发体/removeAll 同族〔SMReload 共用清空通道〕/环境表查找/环境施加薄壳；6f339670=E-0149/E-0324、6f057d50=E-0170 零重证）；④勘误裁定＝e0279f「邻接宿主第三件 0x6f736200」**应勘正为 FUN_6f736280**（三通道：xrefs 16 站第 14＝0x6f7362a9＋byte 钉 `e8323aa4ff`＝CALL 6f179ce0＋体界 6f736200 [..,27c) 不含站/6f736280 两段含站＋rcp 定位；AUDIO-W7 消费注记八「双读并录」就此定谳闭账）；⑤释放面＝清空入口 FUN_6f178060 25B 双表 removeAll(0) byte 钉＋FUN_6f178220/6f1782b0 各 143B 同构（param=0→虚槽 [vt+0] 唯一静态可见释放通道）＋写表体重复注册汇编级复核（旧块指针直接覆盖无 Ordinal_403）＝**维持「泄漏面静态不可证」**＋DAT_6fbe3c8c xrefs 13 站/链头 4 站/BSS 全零实证。
- 登记：e0279.md 增补⑳①-⑤＋增补⑳⑥ 沿留（纯 LF 尾追加 628→681 行、孤立 CR 1 保持；与 AUDIO-W7 消费注记八节隔离）＋台账本节（纯 CRLF 追加 228→238）＋tr-audio.md 两行行内替换（待取证沿留收口＋前沿最近一刀前置，纯 CRLF 11 行守恒）＋任务记录 `.zcode/plans/audio-ev8-20261212.md`（新件 LF）＋探针/摘要各一件＋job/raw 九+九件；EVIDENCE.md/TRACKS.md 不在本窗文件域（E-0279 行增补 token 归收班窗，R186/R189/R224 先例）。
- 验证：探针 384/384（--write/--check 双跑同 sha256 `01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b`；班中自检红 1 笔＝6f35d610 第二站 XOR EDX 站址笔误 68d→68b，核 raw 修正后绿）；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 crates/；全量未跑（多窗口令 2026-12-05；纯取证零 crates 无 cargo 门）。
- 沿留移交（增补⑳⑥ 七件低优）：FUN_6f33ba00 下游四体（6f32a9b0/6f144b30/6f145020/6f18ce10）／FUN_6f33d1a0+6f33a250+FUN_6f144c10（判定门源）／6f31f1b0 下游（6f145820/6f145720）+6f32f820+6f18cb00／表族助体七件+第二表旁站三件（6f177690/6f1776c0/6f1799e0）+6f78a840（参数解析变体宿主候选）／FUN_6f174d50 上游／X 类型码 2/5 现役宿主（5 邻接宿主注册带）／FUN_6f324070 哈希源槽值域（E-0266 域）。
### 轮 23 消费记录：AUDIO-W8 SM 控制台命令族纯消费注记窗（增补⑳ 五面注记级对齐；零 REA job 零新 E-ID 零行为改动）

- 开窗：任务书 AUDIO-W8（快照「台账末节＝轮 23」——实读末节同值未变＝轮 23 无消费记录＝保号消费）。开窗读数 HEAD afedef6d，班中前移 c14a9b3b EVIDENCE-INDEX-W5（其提交明列本窗 AUDIO-W8 在途零预登＝无冲突）；并行在途 WSIM-W9（world_sim_sub request_queue.rs M 件）/E-0340EV2/render walk·mod/tick_exec state.rs M 件/plan-sess·poltest 未跟踪件＝他窗域零触碰零卷入。哈希动前 certutil 安全形实跑一致 War3.exe `487622df…`/Game.dll `e04d1716…`；哨兵 clean。
- 消费对账：轮 23（AUDIO-EV8）零消费记录＝零重复落码；增补⑳ 现读为准（①参数解析体②表内层七体③下游十体④勘误裁定⑤释放面）；查库先行＝EV8 raw 九件+job 九件+探针+摘要在档即引（本窗零新 REA job）；EV8 摘要件＝1B 标记（单 LF）＝探针 main() 未调 build_summary()（自检 384/384 真实过；正文面由 e0279.md 增补⑳①-⑤ 承载）＝登记观察不改其域件（sha 锁），补写与否归 EV8 域窗。
- 落注（允许域两 rust 件＋三共享文档）：①X 快照值 8/3/4 业务语义解锁＝`sm_console.rs` `X_CONSTANT_SLOTS`/`x_slot_value`/`x_slot` 字段 doc 按增补⑳① 定谳正名（8=1 串参/3=1 strtoul 整参/4=1 atof 浮点参）＋`flag` 字段正名＝节点 +0x20＝参数个数（0/1/2 参逐行）＋ChannelVolume 类型码数组 0x6f989c2c 起 2 dword [3,4]＝(通道 int, 音量 float) 机械推演面（UNPROVEN 标注＝逐 dword 读取未单独 dump；处理体读参形对合）＋`0x6f989c30` 值消费面精化（无站按址引用维持，值经数组第二元素被消费）；类型码 2/5 现役宿主＝增补⑳⑥⑥ 沿留维持；②FUN_6f78a8c0 分发参数解析体级＝头① hit 支扩（761B/callers 恰 [FUN_6f179230]/ABI 7 栈参 RET 0x1c/ECX=strtok 继承链每命令独立解析/缺参面 SM +0x2c=0 静默返/助体三件/e0279d 帮助串旧模型勘正随注）；③表内层七体+下游十体+释放面⑤＝头新增⑤登记面节（不在产品承载＝回调不执行维持）＋勘误裁定④＝头③ 勘正 `FUN_6f736280` 定谳闭账（AUDIO-W7 双读并录收口；0x6f736200 独立真身仍在档）；④套件 `audio_sm_console_e0279.rs` 断言面增补＝EV8 摘要标记哈希门＋e0279.md 增补⑳ 锚串复读新测＋X 语义机械 join 新测（flag=参数个数逐行/槽值-命令名映射/ChannelVolume [3,4] 数据钉/ps 族同址）＝零行为。
- 登记：e0279.md 消费注记九（纯 LF 尾追加 681→732 行、孤立 CR 1 保持，BLOBFILE 通道路径备制）＋台账本节（纯 CRLF 尾追加 238→N）＋tr-audio.md 两行行内替换（可写刀③扩 W8 消费＋前沿最近一刀前置，纯 CRLF 守恒）＋任务记录 `.zcode/plans/audio-w8-20261212.md`（新件 LF）；EVIDENCE.md/TRACKS.md 不在本窗文件域（E-0279 行消费 token 归收班窗，R186/R189/R224 先例；EVIDENCE-INDEX-W5 已出窗＝消费 token 仍归下一登记窗）。
- 验证：`audio_sm_console_e0279` 8/8（原 6 测＋EV8 锚复读＋X 语义 join；班中自检红 1 笔＝新测「3→整参」臂漏 ChannelVolume〔X 槽值 3＝[3,4] 双参首码〕修正后绿）＋同域 audio 系 11 套件 86 测 0 红＋lib `audio::` 内嵌单测 14/14＋`cargo check -p war3 --lib` EXIT=0 零警＋rustfmt 触及两件 `--check` CLEAN（测试件 rustfmt --write 一度转 LF＝机械还原 CRLF 盘面形后 --check 复绿）＋行尾守恒（sm_console 纯 LF 250→308、测试件纯 CRLF 453→611、e0279.md LF+孤立 CR 1、台账纯 CRLF、tr-audio 纯 CRLF 11 行）；测试执行＝用户 Temp 子目录通道（`target/debug/build/war3/*/out/` 新鲜件拷 `%TEMP%\audio-w8\` 执行 cwd=项目根；deps/ 陈旧件 lib exe 一度误读按 cargo 实报路径重拷）；全量未跑（多窗口令 2026-12-05）。
- 沿留维持：增补⑳⑥ 七件低优原样；EV8 摘要件 1B 标记观察归 EV8 域窗；可写刀①同名重复向量与②静音带接线沿留原样。

### 轮 23 勘误补记：AUDIO-REG-FIX-W 登记面清尾窗（AUDIO-W8 移交两尾巴清账＋X [3,4] 定谳复核；零 REA job 零新 E-ID 零 crates 行为改动）

- 开窗：任务书 AUDIO-REG-FIX-W（快照「AUDIO-W8 e12f8f19 移交观察，现读为准」——实读末节轮 23 消费记录在档＝两尾巴未被处置＝保号清尾）。开窗读数 HEAD e12f8f19 哨兵 clean；哈希动前 certutil 安全形实跑一致 War3.exe `487622df…`/Game.dll `e04d1716…`；并行在途 WSIM-W9（world_sim_sub request_queue.rs M 件）/E-0340EV2/render walk·mod/tick_exec state.rs M 件/plan-sess·poltest 未跟踪件零触碰零卷入。
- 轮 22 节行数笔误勘正（不改轮 22 节原文＝AUDIO-W7 消费记录备查条的定谳补记）：git show 147ee883 --numstat 实测＝docs/evidence/e0279.md +45/-0（540→585 行，与 AUDIO-EV7 提交信息「纯 LF 追加 540→585 行」一致）＋台账本档 +10/-0（210→220 行）；轮 22 节「e0279.md 增补⑲①-⑤（纯 LF 追加 540→636 行）」中 636 系笔误，正确读数 540→585。
- EV8 摘要件补写定稿（AUDIO-W8 移交观察收口＝消费注记九④「补写与否归 EV8 域窗裁决」执行）：探针 probe_e0279h_audio_ev8.py main() 已补 build_summary() 调用（+1 行＝纯 LF 690→691 守恒）；摘要 evidence/summaries/e0279h-audio-ev8.txt 15202B 纯 LF 166 行＝自检 384/384＋--write/--check 双跑同哈希 `7cc8b959f9a1…3d03c` 接替旧 1B 标记 sha `01ba4719…546b`（作废留痕）＝e0279.md 勘误注记一；套件 EV8_SUMMARY_SHA256 常量同步接替＋doc 对齐（零行为，测试件纯 CRLF 611→612 守恒）。
- ChannelVolume 类型码数组 [3,4] UNPROVEN→定谳（消费注记九① UNPROVEN 标注收口）：在档 ev7c raw `out-20261212005709-audio-ev7c-xslots-pyif.json` read_bytes(0x6f989c24,40) 复读逐 dword＝0x6f989c2c=3/0x6f989c30=4（0x6f989c3c 'SMReload'、0x6f989c48 'ps' 名串址旁证对合）＝字节级实证；0x6f989c34=3 数据带残留沿留维持；sm_console.rs 行内 UNPROVEN 注记更新归下一消费窗（本窗零触碰＝域外）。
- 登记：docs/evidence/e0279.md 勘误注记一（BLOBFILE 通道 LF 尾追加 732→737 行、孤立 CR 1 保持）＋台账本节（纯 CRLF 追加 246→255）＋探针 main() 修复＋摘要补写＋套件常量同步；EVIDENCE.md/TRACKS.md 不在本窗文件域（索引 token 归收班窗）；tr-audio.md 零触碰（任务书允许域外）。
- 验证：探针自检 384/384＋--write/--check 双跑同哈希；套件 audio_sm_console_e0279 8/8（用户 Temp 子目录通道 /tmp/audio-reg-fix/，cwd=项目根）；行尾守恒（探针纯 LF/测试件纯 CRLF/摘要纯 LF/e0279.md LF+孤立 CR 1/台账纯 CRLF）；全量未跑（多窗口令 2026-12-05）。
### 轮 24：AUDIO-W9 X [3,4] 定谳 sm_console.rs 注记落地消费窗（勘误注记一② 承载面收口；零 REA job 零新 E-ID 零行为改动）

- 开窗：任务书 AUDIO-W9（AUDIO-REG-FIX-W 810c5b45 移交「sm_console.rs 行内 UNPROVEN 注记更新归下一消费窗」）。开窗读数 HEAD 810c5b45 哨兵 clean；哈希动前 sha256sum 实跑一致 War3.exe `487622df…`/Game.dll `e04d1716…`；实读 e0279.md 消费注记九/勘误注记一①②现文＋audio-reg-fix 任务记录＋sm_console.rs 现文＝移交面未被处置＝保号消费；并行在途 WSIM-W9（world_sim_sub M 件）/E-0340EV2（e0340 系）/render walk·mod/tick_exec state.rs M 件零触碰零卷入。
- ① sm_console.rs 头④ ChannelVolume {3,4} 双参「机械推演面＝UNPROVEN」→「定谳＝勘误注记一②：ev7c raw read_bytes(0x6f989c24,40) 复读逐 dword 0x6f989c2c=3/0x6f989c30=4 字节级实证（0x6f989c3c/0x6f989c48 名串址旁证对合）＋处理体读参形 [ebp+8]/[ebp+0xc] 对合维持」＝勘误注记一② 落地；X_CONSTANT_SLOTS/x_slot_value 两 doc「推演面」→「字节级实证定谳（勘误注记一②）」；头窗号行扩 AUDIO-W6＋消费窗 AUDIO-W7/W8/W9；顺带同文件域内陈旧面收口＝头② EV8 摘要注记按勘误注记一① 补写定稿改写（15202B 纯 LF／sha256 `7cc8b959…3d03c` 接替 `01ba4719…546b` 作废留痕）。0x6f989c34=3 数据带残留沿留维持。纯 LF 308→311 行守恒。
- ② 套件 audio_sm_console_e0279.rs 注释面两处对齐（x_snapshot_value_semantics_unlocked_amendment20 doc UNPROVEN→定谳＋行内注「[3,4] 双参首码＝3（推演面）」→「（定谳）」）；断言面零改动＝零行为。纯 CRLF 612 行守恒。
- 登记：docs/evidence/e0279.md 消费注记十（LF 尾追加 737→770 行、孤立 CR 1 保持）＋台账本节（纯 CRLF 追加 255→262）＋docs/tracks/tr-audio.md（可写刀③扩 W9 消费＋前沿最近一刀前置 AUDIO-W9）；EVIDENCE.md/TRACKS.md 不在本窗文件域（索引 token 归收班窗）；evidence_index_format 未跑＝索引表零触碰。
- 验证（定向；全量未跑〔多窗口令 2026-12-05〕）：audio_sm_console_e0279 8/8＋同域 audio 系 12 套件 94 测 0 红（backend 10/category 5/categoryb 7/e0129 4/pool 5/splatkeys 15/variant 6/animlookups 7/soundinfo 6/tail_win 17/doodad 4）＋lib audio:: 内嵌单测 14/14＋cargo check -p war3 --lib EXIT=0〔首跑 10 错＝并行窗在途件瞬时竞态，目标级重跑归绿；4 warning 全 menuflow 他窗域〕＋rustfmt 触及两件 --check CLEAN＋行尾守恒；测试执行＝用户 Temp 子目录通道（/tmp/audio-w9/，cwd=项目根）。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
### 轮 25：AUDIO-W10 可写刀①同名重复向量对账消费窗（SM 面注记核验零漂移＋套件幂等断言两钉收口；splatkeys 甲/乙向量未入档维持门＋静音带接线归域外维持；零 REA job 零新 E-ID 零行为改动）

- 开窗：任务书 AUDIO-W10（AUDIO-W9 90961d10 移交「可写刀①同名重复向量②静音带接线 原样沿留」；现读为准）。开窗读数 HEAD 90961d10 哨兵 clean；哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`；实读 tr-audio 可写刀行＋台账轮 16-24 现文＋e0279.md 增补⑲⑳/消费注记六⑩现文＋sm_console.rs/silence_band.rs/套件/tick_exec state.rs（只读）现文；并行在途 WSIM-W9/E-0340EV2/用户报障窗（menuflow/bin game_client/render M 件）零触碰零卷入。
- ① SM 面对账：增补⑲① 重复注册定谳的承载注记＝AUDIO-W7 消费注记八④ 已落（头④＋register/unregister 两 doc），本窗逐句核验零漂移＝降级如实交付（任务书④ R218/R202 先例）；建模升级不启动（回调不执行＝E-0328/U-M4 维持＋静态表 11 名 11 回调互异零重复注册生产者＋「按需升级」无需求触发＝不造域沿）；断言面收口＝套件新测 `duplicate_register_and_unregistered_unregister_are_idempotent_amendment19`（空集合注销静默返零 panic／重复注册 11 名恰各命中一次／重复注销全未命中＝增补⑲① 幂等面产品承载机械钉死）＝套件 8→9。
- ② splatkeys 面对账：同名重复向量未入档（消费注记六 甲「未入档——待取证窗探针登记后方可作验收向量」现读＋tr-audio 待取证行 ② 仍在；EV5 v1–v5 全异名不覆盖）＋soundinfo/splatkeys.rs 本窗文件域外＝双重不满足零落码，未决项维持（待取证窗投同名重复向量探针→下一写码窗删早退段〔或另立「按名取节点」产品侧 API 注明非引擎语义〕＋补同名重复向量，消费注记六 甲 处置沿）。
- ③ 静音带接线对账：宿主＝game_client 世界启动序列接线窗（保存站世界初始化前/恢复站跑 main 后/异常展开函子 0x6f8bde40 恢复义务＝轮 19 缺席面现读）；bin/game_client 本窗域外禁触碰＝零落码维持未决；「音频池触发接线」候选读法无证据对应（引擎静音带＝世界启动编排带非池触发，增补⑯①甲）＝不采。
- 登记：e0279.md 消费注记十一（LF 尾追加、孤立 CR 1 保持）＋台账本节（纯 CRLF 追加）＋tr-audio.md 可写刀行＋前沿行两行四处锚替换；EVIDENCE.md/TRACKS.md 不在本窗文件域（索引 token 归收班窗；EVIDENCE-INDEX-W6 域）；evidence_index_format 未跑＝索引表零触碰；sm_console.rs 零触碰（注记核验零漂移＝文件零改动）；.local/audio-w10/ 工具脚本（不入仓）＋任务记录 `.zcode/plans/audio-w10-20261212.md`（新件 LF）。
- 验证（定向；全量未跑〔多窗口令 2026-12-05〕）：audio_sm_console_e0279 **9/9**＋同域 audio 系 12 套件 **95 测 0 红**（sm_console 9/categoryb 7/category 5/backend 10/e0129 4/pool 5/splatkeys 15/variant 6/animlookups 7/soundinfo 6/doodad 4/tail_win 17）＋lib `audio::` 内嵌单测 **14/14**＋`cargo check -p war3 --lib` EXIT=0 零警＋rustfmt 触及一件 `--check` CLEAN＋行尾守恒（套件纯 CRLF 612→651、e0279 LF+孤立 CR 1 保持、台账纯 CRLF 追加、tr-audio 纯 CRLF 11 行守恒）；测试执行＝cargo 直跑通道（Temp 子目录副本预拷备而未用＝本轮零占用零 LNK1104）；班中补丁脚本自检红 1 笔（行数增量公式漏计头注锚行尾 CRLF 顶尾）写盘前拦红修正＝零盘面影响。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- 顺手观察登记（不改其域件）：`script_runtime/tick_exec/state.rs` `unregister_cheat_command` doc「原语自身语义（未注册名注销行为）未取证＝登记沿留」＝陈旧句（增补⑲① 已定谳零命中零操作静默返；sm_console.rs 侧 doc 已对齐）；该文件他窗在途 M 件零触碰＝归其域窗收口。
### 轮 26：AUDIO-EV9 纯取证窗（splatkeys 同名重复向量族登记＝消费注记六 甲「未入档」清账＋乙 验收向量；零桥＋在档 raw 对拍；零 REA job 零执行台）

- 开窗：任务书 AUDIO-EV9（AUDIO-W10 19ee850d 轮 25 登记「splatkeys 甲/乙面验收向量仍未入档＝门维持」；现读为准）。开窗读数 HEAD 19ee850d〔班中前移 e18adccc DOTA-START-W 用户报障窗落库＝menuflow/game_client 域，与本窗文件面零交集〕；哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`；实读 tr-audio 待取证行②＋台账轮 16-25 现文＋e0279.md 消费注记六甲/十一 现文＝向量未登记未消费＝保号取证；并行在途 WSIM-W10（world_runtime attack_chain 系/e0247/e0340 M 件）/用户报障窗在途（render walk·mod/tick_exec state.rs M 件）零触碰零卷入。
- 查库先行：GetOrCreate FUN_6f769790 伪码＝e0293 摘要 L66+、GetOrAdd 汇编＝pl0o results[4]（消费注记六 甲 引用面）、查询 FUN_6f76a410 伪码＝e0293 L41–64＋e0279d_static 2b:getorcreate/getoradd/query-body 钉组、EV5 摘要 L11–15 v1–v5＋EV5 探针 Sim——全数在档零新 REA job、零新 raw、零新 E-ID。
- 取证：探针 `evidence/parsers/probe_e0279i_audio_ev9.py`（自检 **60/60**；--write 双跑＋复写三跑同 sha256 `711be98e054ebb2322a8a6d16d822f17042498178cb8de434795b70a7c3daaed`）→ 摘要 `evidence/summaries/e0279i-audio-ev9.txt`（28 行纯 LF）；三通道＝①字节钉（GetOrCreate 同组重钉＋GetOrAdd 直调 callee 普查恰 {惰建,保桶}＋E8 站恰 3＝本窗新钉）②在档 raw 对拍（pl0o[4] GetOrAdd CALL 全谱恰 {惰建,保桶}＋间接工厂、CMP 全谱恰掩码门一条＝零哈希比对支；t8ag[2] 工厂零 CMP＝「体内零比较指令」定谳＋头插五 store 站）③纯 Python 模型（EV5 Sim 忠实转录扩展，先复现 v1–v5 同值＝正确性门）。
- 向量族（摘要 L17–21＝下一写码窗验收向量）：V6 v2 态续调同名 GetOrCreate＝节点 3/cache 2/链 [N0000#3,N0000#2,ZZZZ#1]（轮 19 模型预期逐值对合）；V7 同名连调首次扩容＝**续调第 7 次＝全程第 9 次 GetOrAdd**（轮 19 散文「第 9 次」计数基对合成立，两种计数并录；逐调用 cache 轨 10 行在档）；V8 写侧同名无就地覆写（最新记录胜、旧节点滞留链上）；V9 查询三态（惰建前早退/同名取最新/缺席 miss）；V10 同名异串哈希碰撞对 ('u3ti12v2','kgnaubwe',1764961533) 引擎双门 miss（产品仅比哈希假命中对偶）。
- 登记：e0279.md 增补㉑①-③（LF 尾追加 780→、孤立 CR 1 保持）＋台账本节（纯 CRLF 追加）＋tr-audio.md 三处锚替换（待取证行② 闭合＋可写刀行① 门解锁注记＋前沿最近一刀前置 AUDIO-EV9＋下一刀承接段更新，纯 CRLF 11 行守恒）；EVIDENCE.md/TRACKS.md 不在本窗文件域（E-0279 行增补 token 归收班窗，R186/R189/R224 先例）；evidence_index_format 未跑＝索引表零触碰。
- 验证：探针 60/60 双跑同哈希（班中自检红 1 笔＝raw CALL 普查断言把间接工厂调用误并入直调集，修正后绿）；行尾守恒（e0279.md LF+孤立 CR 1 保持、台账纯 CRLF 追加、tr-audio 纯 CRLF 11 行守恒、探针/摘要/任务记录纯 LF 新件）；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 crates/；全量未跑（多窗口令 2026-12-05；纯取证零 crates 无 cargo 门）。
- 沿留移交：Ordinal_509 折叠 SplatKeys 域未单独验证／SplatData.slk Name 列唯一性未逐行核验／写方缺省支（SUCK/NULL 节点）与同名交互未取证／同名重复引擎执行级归 TR-HARNESS；E-0151 运行期维持只登记不领；增补⑳⑥ 七件低优原样接转。
### 轮 27：AUDIO-W11 同名重复向量族消费窗（可写刀① 门解锁首刀＝splatkeys 删早退段＋query 双门＋套件 V6–V10 五测 15→20；零 REA job 零新 E-ID）

- 开窗：任务书 AUDIO-W11（轮 26 AUDIO-EV9 ba38585d 登记「下一写码窗删早退段＋套件补同名用例」；现读为准）。开窗读数 HEAD ba38585d 哨兵 clean；哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`；实读台账末节轮 26 现文（其后零消费记录＝保号消费）＋e0279.md 增补㉑①-③＋e0279i 摘要 L17–21＋splatkeys.rs/套件现文（get_or_create 同名命中早退段／query 单门哈希比较）；并行在途 WSIM-W10 域（world_runtime attack_chain 系 M 件/e0247/e0340/tr-battle）＋render walk·mod/tick_exec state.rs M 件＋plan-sess/battle_slot248 未跟踪件零触碰零卷入。
- 消费对账：轮 26（AUDIO-EV9）零消费记录＝零重复落码；增补㉑①-③ 现读为准（V6–V10 验收向量＝摘要 L17–21；消费面＝「删早退段＋套件同名用例；query 双门可选」）；查库先行＝EV9 探针/摘要在档即引（本窗零新 REA job 零新 raw 零新 E-ID）；query 双门（乙）同批消费采纳入刀（乙 面已在档定谳＝消费注记六 乙＋V10 区分验收向量）。
- 落码（允许域两 rust 件；纯 LF 守恒）：①`soundinfo/splatkeys.rs`：get_or_create 删同名命中早退段＝零查找支承载（增补㉑① 站序 0x6f769799→0x6f76979c→0x6f7697ac 无条件 GetOrAdd）＋query 名门落码＝双门承载（0x6f76a442 哈希∧0x6f76a44f/452 Ordinal_509＝V10 区分验收对齐）＋头注四段式更新（①窗号/②增补㉑ 锚/③零查找支+双门转录句/④HASHKEY_STRI 未证 marker 闭账＝沿留收窄折叠面）＋write_loaded/NoNode doc 同名面＋新站址常量四钉（GET_OR_CREATE_CALL_ORDINAL590_SITE/GET_OR_CREATE_CALL_GET_OR_ADD_SITE/QUERY_HASH_GATE_SITE/QUERY_NAME_GATE_SITE）＝646→675 行；②套件 `audio_splatkeys_e0279.rs`：增补㉑ 节（头注锚＋v2_state() 基座＋V6–V10 五测＋站址四钉并入 layout 测）＝721→935 行、15→20 测。
- 登记：e0279.md 消费注记十二（LF 尾追加、孤立 CR 1 保持）＋台账本节（纯 CRLF 追加）＋tr-audio.md 可写刀行①＋前沿行两行三锚替换（纯 CRLF 11 行守恒）＋任务记录 `.zcode/plans/audio-w11-20261212.md`（新件 LF）；EVIDENCE.md/TRACKS.md 不在本窗文件域（E-0279 行消费 token 归收班窗，R186/R189/R224 先例）；evidence_index_format 未跑＝索引表零触碰。
- 验证（定向；全量未跑〔多窗口令 2026-12-05〕）：audio_splatkeys_e0279 20/20（V6–V10 一次过＋原 v1–v5/T2–T4 零回归；rustfmt 后终跑同值）＋同域 audio 系 12 套件 100 测 0 红＋lib 全量 1120/0 红（含 audio:: 内嵌单测）＋cargo check -p war3 --lib EXIT=0 零警＋rustfmt 触及两件 --check 幂等 CLEAN（套件三处格式差 --write 收口：导入序＋两处折行）＋行尾守恒（两 rust 件纯 LF、e0279.md LF+孤立 CR 1、台账纯 CRLF、tr-audio 纯 CRLF 11 行）；测试执行＝cargo 直跑通道（零 LNK1104 零 Temp 占用）；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- 顺手观察登记（不改其域件）：测试目标 soundinfo_e0279_e0280／audio_variant_e0280 各 1 笔 unused imports warning（NameResolver/SoundSource）＝既有测试件面非本窗触及件（两文件零改动）＝归其域窗顺手收口。
- 沿留移交：增补㉑③ 四件原样接转（Ordinal_509 折叠/SplatData Name 列唯一性/写方缺省支同名交互/引擎执行级归 TR-HARNESS）＋GetOrAdd MRU 链重挂低优沿留（消费注记六 丙）＋静音带接线归 game_client 世界启动序列接线窗（AUDIO-W10 ③ 沿）＝可写刀② 维持；可写刀③ SM 族已消费沿（轮 21-25）。

### 轮 28：AUDIO-EV10 音频线沿留两件小取证窗（增补㉑③ 沿留①② 收口＝Ordinal_509 折叠定谳＋SplatData Name 唯一性闭；零桥＋在档 join；零 REA job 零执行台）

- 开窗：任务书 AUDIO-EV10（AUDIO-W11 轮 27 沿留移交两件＝增补㉑③/消费注记十二④ 末两条，现读为准）。开窗读数 HEAD 13ded9f5 哨兵 clean；哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`；实读 e0279.md 增补㉑①-③＋消费注记十二④现文＋e0279i 摘要＋台账末节轮 27 现文＝两件未清账＝保号取证；并行在途 CAM-EV3 用户窗（camera_fog 系未跟踪件/evidence cam-ev3 零触碰）＋他窗在途 M 件零触碰零卷入。
- 查库先行（五处在库命中零重证）：E-0058（Storm #509=_strnicmp 终裁＋TARGETS RVA＋STORM_SHA＋断言处理器 0x1501d770）、E-0221 事实④（Storm!590 normalize 体＋哈希核 0x1503ba80 esi=0x9e3779b9＋thunk jmp [0x6f94e6c0]＋位精确转录沿留）、E-0275（thunk 0x6f120682 jmp [0x6f94e6b4]）、E-0293（查询体双门）、E-0130 effective 行（SplatData.slk=War3x.mpq/58314B/81129f05…）＋e0279.md L183/224 Sound 分布；EV9 QUERY_PINS/GET_OR_CREATE_PINS/fnv 钉/V10 碰撞对在库重钉＝零新 job 零新 raw 零新 E-ID。
- 定谳两件（e0279.md 增补㉒①-③）：①Ordinal_509 折叠与否＝**闭**——SplatKeys 查询名门→thunk→IAT→Storm!#509→MSVCR120!_strnicmp 全链零桥机械走链（Game.dll 导入表 113 项序数→槽 VA 本窗新走：#509→0x6f94e6b4/#590→0x6f94e6c0）＋Storm!#509 体钉（双非空断言+CALL [0x150412c0]+ret 0xc）＝名门折叠定谳；哈希侧 join＝Storm!#590 normalize（E-0221 同站重钉）＝哈希门亦折叠；折叠模型向量族 W1–W5（V6 复现正确性门；W1/W2 大小写直对两读法并录＝核心区分验收；W3 斜杠变体双世界 miss＝两门折叠域不同；W4 V10 双读法稳健；W5 仅修名门不足＝哈希门 normalize 前置必需）；**新登记勘正候选＝E-0279 域 fnv1 系 bench #590 替身非引擎真值（真实哈希=Storm!590 normalize+核，E-0221 在档；EV9「引擎键哈希」措辞/V10 门链读法候选收窄，miss 结论不变）归域窗裁定**。②SplatData.slk 141 行 Name 列唯一性＝**闭**——生效源 War3x.mpq（E-0130 同值）三读法（exact/upper-fold/normalize-fold）全零重复＋零空名＋纯大写数字字符普查（零小写零斜杠＝折叠读法语料无差别面）＋fnv 141 名零重值；真实语料同名可达性＝零，V6–V8/W1–W2 维持区分验收向量；Sound 列在档分布复核同值；带音 27 行全列表钉。
- 登记：e0279.md 增补㉒①-③（「## 索引行迁移（2026-12-12 EVIDENCE-INDEX-W10 迁段）」节前锚插、LF+孤立 CR 1 保持＝python 字节锚插入脚本）＋台账本节（纯 CRLF 追加）＋tr-audio.md 待取证/前沿两行锚替换（纯 CRLF 11 行守恒）＋任务记录 `.zcode/plans/audio-ev10-20261212.md`（新件 LF）＋探针/摘要各一件；EVIDENCE.md/TRACKS.md 不在本窗文件域（E-0279 行增补 token 归收班窗，R186/R189/R224 先例）；evidence_index_format 未跑＝索引表零触碰。
- 验证：探针 47/47（--write 双跑＋复读三跑同 sha256 `9e0f1fec12a591e68cd42eadb7faa3b2c3c20c56a1a282dbed8bb7dfcc35c2d1`；班中自检红 2 笔＝W2 注册读法误用 v2 态/W3 桶比对象笔误＝自身断言设计修正非事实面）；行尾守恒（摘要纯 LF 18 行、e0279.md LF+孤立 CR 1 保持、台账纯 CRLF 追加、tr-audio 纯 CRLF 11 行守恒、探针纯 LF 新件）；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 crates/；全量未跑（多窗口令 2026-12-05；纯取证零 crates 无 cargo 门）。
- 沿留移交：Storm!590 哈希核位精确转录＝E-0221 域沿留原样；写方缺省支同名交互未取证原样；引擎执行级归 TR-HARNESS 原样；折叠对齐消费候选（哈希门+名门两面，依赖核转录）＋fnv1 勘正候选归域窗裁定；GetOrAdd MRU 链重挂低优原样；E-0151 运行期维持只登记不领。

### 轮 29：AUDIO-W12 增补㉒ 消费窗（折叠定谳/Name 唯一性/W 向量族消费＝注记对齐零行为＋fnv1 勘误候选裁定闭账；零 REA job 零新 E-ID）

- 开窗：任务书 AUDIO-W12（轮 28 AUDIO-EV10 87d12d4f 沿留移交「折叠对齐消费候选＋fnv1 勘误候选归域窗裁定」，现读为准）。开窗读数 HEAD 87d12d4f 哨兵 clean；哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`/Storm.dll `f8f519cf…`；实读台账末节轮 28 现文（其后零消费记录＝保号消费，实取轮 29）＋e0279.md 增补㉒①-③＋消费注记十二＋e0279j 摘要＋splatkeys.rs/套件现文（W11 双门形）；并行在途 CAM-FINISH-W（camera_fog M 件＋cam-finish-brief 未跟踪件）零触碰零卷入。
- 消费裁定三件：①折叠定谳消费＝登记面注记对齐（名门 strnicmp 折叠＋哈希门 normalize 亦折叠落注 doc；产品精确字节等值＝注册读法承载声明）＋**行为对齐裁定不启动**（增补㉒③ 两面 gate＝W5 哈希 normalize 前置＋名门 fold 两面同改；哈希门真值依赖 Storm!590 位精确转录＝E-0221 域窗沿留）＝沿留登记；②SplatData Name 唯一性消费＝get_or_create doc「真实语料同名可达性＝零」早退段删除安全性确认＋套件唯一性测（三读法零重复＋普查集钉＋141 fnv 零重值＋装载面 141 异名节点）；③fnv1 勘误候选＝域窗裁定闭账＝勘误注记二（fnv1＝bench #590 替身非引擎真值；EV9「引擎键哈希」措辞/V10 门链读法收窄＝注册读法描述、引擎读法哈希门拒＝W4，miss 结论不变；sha 锁件零改；splatkeys.rs 头③/fnv1 doc/套件 fnv1 测 doc 措辞对齐）。
- 落码（允许域两 rust 件；纯 LF 守恒；零行为改动＝纯注记＋套件断言）：①`soundinfo/splatkeys.rs` 头注①②③④（窗号/增补㉒ 锚/哈希＝bench #590 替身勘误注记二句/查询双门折叠定谳句/④折叠定谳闭账＋两面 gate 声明）＋QUERY_NAME_GATE_SITE/query/fnv1/get_or_create 四 doc＝675→707 行；②套件 `audio_splatkeys_e0279.rs` 增补㉒ 节（头注锚＋Storm 折叠链站址六钉 0x6f120682/0x6f120694/0x1503a680/0x1503aad0/0x150412c0/0x1503ba80＋norm normalize 模型助手＋W1/W2 大小写直对区分向量＋W3 斜杠变体＋W4 V10 折叠读法稳健＋W5 仅修名门不足＋splat_data_name_uniqueness_ev10）＝935→1166 行、20→25 测；W 族预期值全数机械摘自 e0279j 摘要两读法并录面（不取自实现输出）。
- 登记：e0279.md 消费注记十三＋勘误注记二（LF+孤立 CR 1 保持＝python 字节锚插「索引行迁移（2026-12-12 EVIDENCE-INDEX-W10 迁段）」节前）＋台账本节（纯 CRLF 追加）＋tr-audio.md 待取证/前沿两行锚替换（纯 CRLF 11 行守恒）＋任务记录 `.zcode/plans/audio-w12-20261212.md`（新件 LF）；EVIDENCE.md/TRACKS.md 不在本窗文件域（E-0279 行消费 token 归收班窗，R186/R189/R224 先例）；evidence_index_format 未跑＝索引表零触碰。
- 验证（定向；全量未跑〔多窗口令 2026-12-05〕）：audio_splatkeys_e0279 **25/25**（W 族五测＋原 V6–V10/v1–v5/T2–T4 零回归）＋同域 audio 系 12 套件 **105 测 0 红**（backend 10/category 5/categoryb 7/e0129 4/pool 5/sm_console 9/splatkeys 25/variant 6/doodad 4/animlookups 7/soundinfo 6/tail_win 17）＋lib `audio::` 内嵌单测 **14/14**＋`cargo check -p war3 --lib` EXIT=0 零警（1m43s）＋rustfmt 触及两件 --check 幂等 CLEAN＋行尾守恒（两 rust 件纯 LF、e0279.md LF+孤立 CR 1、台账纯 CRLF、tr-audio 纯 CRLF 11 行）；测试执行＝cargo 直跑通道（零 LNK1104 零 Temp 占用）；班中自检红 1 笔＝唯一性测「链深恒 1」断言设计笔误（Name 唯一性≠单桶单节点、桶共链＝哈希碰撞面非同名）当场修正「链上零同名」面＝自检红先核自己钉值先例。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- 沿留移交：Storm!590 哈希核位位精确转录＝E-0221 域窗沿留原样（本窗零触碰）；折叠行为对齐（哈希 normalize 前置＋名门 fold 两面）＝E-0221 转录落档后域窗另刀裁定＝tr-audio 沿留登记；写方缺省支（SUCK/NULL 节点）同名交互未取证原样；引擎执行级归 TR-HARNESS 原样；GetOrAdd MRU 链重挂低优原样；静音带宿主接线归 game_client 世界启动序列接线窗（可写刀② 维持）；E-0151 运行期只登记不领维持。
### 轮 30：AUDIO-EV11 Storm!590 哈希核位转录落档窗（e0221 增补＝沿留3 余半闭合＋导入链复验＋折叠对齐裁定数据面；零桥三模型；零 REA job 零新 E-ID 零 crates）

- 开窗：任务书 AUDIO-EV11（轮 29 AUDIO-W12 沿留移交两件「Storm!590 哈希核位位精确转录＝E-0221 域窗沿留原样＋折叠行为对齐＝E-0221 转录落档后域窗另刀裁定」，现读为准）。开窗读数 HEAD ab359d98 哨兵 clean；哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`/Storm.dll `f8f519cf…e63eb`；实读 docs/evidence/e0221.md 全档现文（事实①-⑤/12-07 增补/勘误②/12-10 增补）＋e0279.md 增补㉒/消费注记十三/勘误注记二现文＋e0279j 摘要＋台账末节轮 29 现文＝两件未清账＝保号取证；并行在途 WSIM-EV17（battle 台账/e0340/e0250/tr-battle/evidence 其新系）/P3-GLUE-W（e0270/e0271/tr-glue/menu 台账）零触碰零卷入。
- 查库先行：E-0221 事实④⑤（Storm!590 定位/33 型走查哈希折叠）＋E-0058（#509=_strnicmp 终裁/TARGETS/STORM_SHA/断言处理器）＋E-0275（thunk）＋E-0033（序号表）＋e0279.md 增补㉒①（normalize 体站钉/W1–W5 向量族）＋消费注记十三（折叠对齐两面 gate 不启动裁定）＋勘误注记二（fnv1=bench #590 替身）＋e0279j 摘要＝全数在档零重证＝**零 REA job 零新 E-ID 零新 raw**。
- 转录（e0221.md 增补节①）：Storm!590 [0x1503aad0,0x1503ab4e) 48 指令＋哈希核 [0x1503ba80,0x1503bc76) 195 指令＝逐指令三元组钉表（capstone 5.0.7 线性解码全等）；normalize 语义全形化（a-z→大写/'/'→'\' cmove ebx=0x5c/0x3ff 截停 1023 封顶/首 NUL 截停 strlen 语义/push 0 @0x1503ab2a 隐藏第三参）；核算法闭形＝lookup2 族 mix（移位序 13/8/13/12/16/5/3/10/15）＋a=b=0x9e3779b9/c=[ebp+8]（导出路径恒 0）＋0xaaaaaaab÷12 块循环＋**c+=原长**＋尾臂跳转表 11 项（**c 车移位 8/16/24＝与 lookup2.c 经典 0/8/16 不同＝本体变体**）＋rem0 无早退直落终混＋返回 c 车。
- 三模型对合（.local/audio-ev11/ 班前探索先行）：C 真字节解释器（capstone 驱动实字节执行，未覆盖形态硬失败）≡A 寄存器级转录≡B 公式级＝759 向量确定性语料全等＋折叠/截断/C 串首 NUL 截停性质门＝位精确性机械门；班中模型 A rem_len 未减笔误由 fuzz 揪出修正＝对合门实担责先例。
- 真值向量族新钉（产品折叠对齐依赖件）：N0000/n0000=e0318022（&3=2）/ZZZZ=a5e3519a/WSL0=c94bc0cf/AB\CD≡AB/CD=c5bdb2ee（斜杠折叠）/U3TI12V2=98ab3a30/KGNAUBWE=0f8fefde（W4 引擎读法哈希门拒真值）/INIT=34a7203e/空串=bd49d10d/rem 类 0..24 全臂＋截断类（m*1023=2492016f=m*1024=m*2000≠m*1022）；fnv1 替身差面复核（≠1735d401/e6eac4a5/130a399b＝EV10 在档值仅替身对照）＝勘误注记二维持。
- 导入/导出链复验（任务②）＝闭零漂移：ord_base=101/nfuncs=814/#508→0x1503a640/#509→0x1503a680/#590→0x1503aad0/MSVCR120!_strnicmp IAT 0x150412c0（+strncmp 0x150412c4）＝E-0058 同值；Game.dll Storm 113 项 #509→0x6f94e6b4/#590→0x6f94e6c0＝EV10 同值；thunk 原字节两枚＝E-0275/E-0221 同值。
- caller 普查新钉：核 .text rel32 恰一站 0x1503ab37＋两目标 imm32 全文件零＝非导出引用面闭；push 0＝核 [ebp+8] 槽 c_init=0 机制定谳（E-0221 事实④ 补全第三初值面）；Storm!590 内部 rel32 恰四站 {0x15024e0c,0x15025878,0x1503a15c,0x1503e6af}＝尾 push 一值（[ebp+8]/ecx/arg）＝c_init 取 caller 值（地址相关内用面，宿主体语义归域窗按需）。
- 登记：e0221.md 增补节（纯 CRLF 241→279 追加零删除）＋台账本节（纯 CRLF 追加）＋tr-audio.md 待取证/前沿两行锚替换（纯 CRLF 11 行守恒）＋任务记录 `.zcode/plans/audio-ev11-20261212.md`（新件 LF）＋探针/摘要各一件；EVIDENCE.md/TRACKS.md 不在本窗文件域（E-0221 行增补 token 拟议「增补 AUDIO-EV11（轮 30）」归收班窗，R186/R189/R224 先例）；evidence_index_format 未跑＝索引表零触碰。
- 验证：探针自检 **91/91 全过**（--write 双跑＋复读三跑同 sha256 `3ef01f1406be83f3ee187014d57880a76cb8e070bee22b1dcc2377d9d87d0f63`；班中自检红六笔＝导出目录/导入目录 RVA→off 换算两笔＋SEC_CHECK 全局名一笔＋Game.dll IAT 槽取「槽 VA」非文件内容一笔＋core-next 切片 5/6 字节一笔＋CORE 计数按表长钉一笔＝全数自检面非事实面；探索期红一笔＝模型 A rem_len 未减＝fuzz 揪出）；行尾守恒（e0221 纯 CRLF 保持、台账纯 CRLF 追加、tr-audio 纯 CRLF 11 行守恒、探针/摘要/任务记录纯 LF 新件）；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 crates/；全量未跑（多窗口令 2026-12-05；纯取证零 crates 无 cargo 门）。
- 沿留移交：折叠对齐落码＝域窗另刀（哈希门 normalize 前置＋名门 fold 两面同改；真值向量族＝验收向量）＝tr-audio 可写刀候选；Storm!590 内部四 caller 宿主体语义（域窗按需）；引擎执行级（unicorn/真机）归 TR-HARNESS 原样；写方缺省支同名交互/GetOrAdd MRU 低优原样；静音带接线归 game_client 接线窗维持；E-0151 维持只登记不领。
### 轮 31：AUDIO-W13 Storm!590 折叠对齐落码窗（消费＝e0221 增补 AUDIO-EV11 ①②⑤＋e0279 增补㉒/消费注记十三/勘误注记二；两面 gate 落码＋fnv1 正名＋真值向量族改钉；零 REA job 零新 E-ID 零新 raw）

- 开窗：任务书 AUDIO-W13（轮 30 AUDIO-EV11 沿留移交「折叠对齐落码＝域窗另刀＝刀门已解锁〔真值向量族为验收向量〕」，现读为准）。开窗读数 HEAD bf256a2f 哨兵 clean；哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`/Storm.dll `f8f519cf…e63eb`；实读台账末节轮 30 现文（其后零消费记录＝保号消费，实取轮 31）＋tr-audio 前沿/待取证两行现文＋e0221.md 增补节全节＋e0279.md 增补㉒/消费注记十三/勘误注记二现文＋audio-ev11-storm590 摘要＋探针 TRUE/REM/TRUNC/S5 钉表＋splatkeys.rs/套件现文；并行在途（render W14 收尾/menu EV25/WSIM-EV18/INDEX-W12/CAM 窗/compiler 窗域 M 件）零触碰零卷入。
- 查库先行：E-0221 增补①②③⑤（权威面）＋E-0058/E-0275/E-0033 同值链＋e0279 增补㉒①（W 族两读法）＋增补㉑①②（V 族/双门/零查找支）＋e0279i/e0279j 摘要＝全数在档零重证＝零 REA job 零新 E-ID；消费中发现空洞＝名门 count 参站段（0x6f76a445..a44e）未钉＝登记未决（EV9 QUERY_PINS 跳站区；全串折叠等值承载在在档向量域内零分歧），不投新 job。
- 落码：`soundinfo/splatkeys.rs`（707→854 行）＝①`storm590_normalize`＋`storm590_mix`＋`storm590_core`＋`storm590_hash` 四函数（E-0221 增补① 公式级闭形逐句转录）＋②get_or_create/query 哈希面 fnv1→storm590_hash（哈希门 normalize 前置）＋③名门 `strnicmp_fold_eq`（ASCII 大小写折叠、斜杠敏感）＝两面 gate 两面同改（W5）＋④`STORM_*` 常量族九钉产品单源＋⑤fnv1 doc 正名（替身锚存留，产品行为零引用）＋头注①③④ 对齐。
- 套件改钉：`audio_splatkeys_e0279.rs`（1166→1397 行，25→28 测）＝新增三测（chain_pins/truth_family/rem_trunc_nul＝探针 S5/S6 表机械摘抄）＋fnv1 测更名正名＋替身差面三钉＋T2–T4/v1–v5/V6–V10 哈希相关值真值再推导（ZZZZ/N0000 共桶 2；V7 梯表行 8–10 再推导）＋W1–W5 对齐读法改写＋唯一性测哈希面改 storm590；结构面零改动。
- 登记：e0279.md 消费注记十四（LF+孤立 CR 1 保持＝字节锚插「索引行迁移」节前）＋台账本节（纯 CRLF 追加）＋tr-audio.md 待取证/前沿两行锚替换（纯 CRLF 11 行守恒）＋任务记录 `.zcode/plans/audio-w13-20261212.md`（新件 LF）；EVIDENCE.md/TRACKS.md 零触碰（索引 token 归收班窗）；evidence_index_format 未跑＝索引表零触碰。
- 验证（定向；全量未跑〔多窗口令 2026-12-05〕）：`audio_splatkeys_e0279` **28/28**（首跑 27/28＝normalize 单元断言钉值笔误当场修＝自检面；真值向量族 47 钉一次全过）＋同域 audio 系 11 套件 **80 测 0 红**＋lib `audio::` **14/14**＋lib `soundinfo::` **6/6**＋`cargo check -p war3 --lib` EXIT=0 零警＋rustfmt 触及两件幂等 CLEAN（套件首跑红＝折行差当场应用归一）＋行尾守恒（两 rust 件纯 LF CR=0）＋`cargo check --all-targets` 红＝他窗在途件（jass_compiler_e0211.rs＝compiler 窗域 E0046）零触碰零代修。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- 沿留移交（轮 32 起）：名门 count 参与截停交叉面＝下一取证窗零桥单站转录（查询体 0x6f76a445..a44e）＝可写刀候选前置；写方缺省支（SUCK/NULL 节点）同名交互未取证原样；Storm!590 内部四 caller 宿主体语义归域窗按需原样；引擎执行级归 TR-HARNESS 原样；GetOrAdd MRU 低优原样；静音带接线归 game_client 接线窗维持；E-0151 只登记不领维持。
### 轮 32：AUDIO-EV12 名门 count 参站段转录窗（消费＝e0279 消费注记十四④/⑥ 沿留收口；零桥 capstone 单站段转录＋模型面机械推导；零 REA job 零新 raw 零新 E-ID）

- 开窗：任务书 AUDIO-EV12（轮 31 AUDIO-W13 沿留移交「名门 count 参与截停交叉面＝下一取证窗零桥单站转录〔查询体 0x6f76a445..a44e〕」，现读为准）。开窗读数 HEAD 1dfcad64 哨兵 clean；哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`/Storm.dll `f8f519cf…e63eb`；实读台账末节轮 31 现文（其后零消费记录＝保号消费，实取轮 32）＋tr-audio 前沿/待取证两行现文＋e0279.md 增补㉑㉒/消费注记十二/十三/十四现文＋EV9 QUERY_PINS/GET_OR_CREATE_PINS 钉表＋zero_disasm_func.py 先例；班中他窗两笔落库（30297768 MENU-EV26/7a77ce1a WSIM-EV19＝零触及本窗域件，e0279.md blob 基点按落位后 HEAD 重造核验同值 173780B）；并行在途（render/compiler/CAM 窗域 M 件）零触碰零卷入。
- 查库先行：名门 count 站段（0x6f76a445..a44e）全库 grep 零命中＝空洞确认；家族面在档（E-0055 同形模板 `Ordinal_509(p[5],名,0x7fffffff)` 复核/E-0134 节点双门/E-0147 汇编钉 PUSH 0x7fffffff/E-0021 AUGATEWAY 上限/E-0122 cap）＝命中即引零重证；增补㉒① Storm!#509 折叠链/E-0058 #509=_strnicmp/E-0275/E-0221 thunk 记录全数在档＝零 REA job 零新 raw 零新 E-ID。
- 转录：查询体 FUN_6f76a410 名门实参装配段 0x6f76a445..0x6f76a44e 十字节 `75 14 68 ff ff ff 7f ff 75 08`＝三指令（0x6f76a445 `jne 0x6f76a45b` 哈希门失败支→链推进／0x6f76a447 `push 0x7fffffff` count＝常量 INT32_MAX／0x6f76a44c `push [ebp+8]` 查询名串）；段内恰三指令零长度计算指令＝count 不派生自串长＝字节级；对齐校验（自入口线性解码恰好落站＝EV9 对齐规则沿）＋body 界 0x6f76a483（ret 4 后 cc 填充）＋位序对合（哈希门 0x6f76a442→实参装配 count→查询名→节点 intern 名逆序压栈＝cdecl→call Ordinal_509 0x6f76a452→test/je 命中出口）＝e0279.md 增补㉓①。
- 语义定性：count 参与形式＝**仅装载**（常量上限不派生不停退；0x7fffffff＞normalize 封顶域 0x3ff+1=0x400＝比较边界由 NUL 截停决定）；模型向量 X1–X5（等串/大小写异形命中＋前缀查询拒＋**截停类跨长度 insert 1024 查询 1023 拒**〔真值哈希侧异长必异哈希 c+=原长＝E-0221 增补① 在档哈希门先行拒，名门独立语义面亦拒＝双门链终裁一致〕＋异串前缀拒）＝等值域＝双串折叠全等（含长度相等）＝「全串折叠等值」承载升级字节级定谳＝消费注记十四④ 域条件无界化＝e0279.md 增补㉓②；家族面同值互证（六实例在档）＝增补㉓② 收尾。
- 登记：e0279.md 增补㉓（LF+孤立 CR 1 保持＝字节锚插「索引行迁移」节前，BLOBFILE 构造自落位后 HEAD blob）＋台账本节（纯 CRLF 追加）＋tr-audio.md 待取证/前沿两行锚替换（纯 CRLF 11 行守恒）＋任务记录 `.zcode/plans/audio-ev12-20261212.md`（新件 LF）；EVIDENCE.md/TRACKS.md 零触碰（索引 token 归收班窗）；evidence_index_format 未跑＝索引表零触碰。
- 验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 无 cargo 门〕）：探针 `probe_e0279k_audio_ev12.py` **20/20**（--write 双跑＋--check 复跑同 sha256 `04ea8190…7965`；班中自检红 1 笔＝strnicmp 模型大小写折叠移位方向笔误〔大写→小写应 +0x20 首版写 −0x20〕＝本窗模型笔误非事实面当场修＝自检红先核自己钉值先例）＋行尾守恒（e0279.md CR=1 孤立 CR 保持/台账 uniform CRLF 追加/tr-audio 纯 CRLF 11 行守恒/探针+摘要纯 LF 新件）。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- 沿留移交（轮 33 起）：count 面消费候选＝产品 splatkeys.rs strnicmp_fold_eq/头注 count 上限面注记（仅装载常量＝截停类跨长度拒面）注记级对齐零行为＝归下一写码窗按需（增补㉓③）；写方缺省支（SUCK/NULL 节点）同名交互未取证原样；Storm!590 内部四 caller 宿主体语义归域窗按需原样（E-0221 未决9）；引擎执行级归 TR-HARNESS 原样；GetOrAdd MRU 链重挂低优原样；静音带接线归 game_client 接线窗维持；E-0151 只登记不领维持。
### 轮 33：AUDIO-W14 count 面注记对齐消费窗（消费＝e0279 增补㉓③ 消费候选兑现＝splatkeys.rs count 上限面注记级对齐零行为；零 REA job 零新 E-ID 零新 raw）

- 开窗：任务书 AUDIO-W14（轮 32 AUDIO-EV12 沿留单件＝count 面消费候选注记级对齐）。开窗读数 HEAD 0ce7ec2f 哨兵 clean；哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`/Storm.dll `f8f519cf…e63eb`；实读台账末节轮 32 现文（其后零消费记录＝保号消费，实取轮 33）＋tr-audio 前沿/待取证两行现文＋e0279.md 增补㉓①②③/消费注记十四现文＋splatkeys.rs/套件现文；班中他窗落库两笔（0ce7ec2f MENU-W15＝开工基已含、03d65323 CAM-CONSOLE-GATE-W＝零触及本窗域件）；并行在途（battle 面 R269 订正窗 M 件 battle-parity-ledger/tr-battle/objdb/unit_attrs、CAM 窗 cam-finish-brief）零触碰零卷入。
- 查库先行：count 面消费点全库 grep＝splatkeys.rs 两处旧读法（`strnicmp_fold_eq` doc「count 取值未转录＝未决」＋头注④ 沿留句「截停类跨长度查询交叉面依赖 count 语义未证」）＋`QUERY_NAME_GATE_SITE` doc「折叠行为对齐待两面同改」W13 落码后置旧句＝勘正点定位；套件 `audio_splatkeys_e0279` 注释面普查＝零 count 旧读法锚＝零改动；增补㉓①② 定谳现文在档＝零 REA job 零新 raw 零新 E-ID。
- 对齐：splatkeys.rs 五处注记（零行为零断言）＝①`strnicmp_fold_eq` doc 旧读法勘正正名＝增补㉓①② 字节级定谳承载（count＝0x7fffffff 常量仅装载〔实参装配段 0x6f76a445..a44e＝段内零长度计算指令＝不派生自串长、不停退〕＞normalize 封顶域 0x400＝上限恒不可达＝比较边界由 NUL 截停决定→等值域＝双串折叠全等〔含长度相等〕；本实现〔长度相等∧逐字节 ASCII 折叠等〕恰为该等值域承载＝实现已等价）②头注④ 同面勘正（X4 NUL 截停拒面已闭＝双门链终裁一致；沿留句收口）③头注③ 名门句补 count 常量钉 ④头注窗清单补 AUDIO-W14/增补㉓ ⑤`QUERY_NAME_GATE_SITE` doc 两处对齐（W13 落码后置旧句勘正＋`Ordinal_509(节点+0x1c,名,0x7fffffff)` 三参形＋count 站段注记）＝e0279.md 消费注记十五。
- 登记：e0279.md 消费注记十五（字节级插入「索引行迁移」节前＝纯追加零删除；LF+孤立 CR 1 保持）＋台账本节（纯 CRLF 追加）＋tr-audio.md 待取证/前沿两行锚替换（纯 CRLF 11 行守恒）＋任务记录 `.zcode/plans/audio-w14-20261212.md`（新件 LF）；EVIDENCE.md/TRACKS.md 零触碰（索引 token 归收班窗）；evidence_index_format 未跑＝索引表零触碰。
- 验证（定向；全量未跑〔多窗口令 2026-12-05〕）：`cargo check -p war3 --lib` EXIT=0＋`audio_splatkeys_e0279` **28/28**＋lib `soundinfo::`＋`audio::` 内嵌 **20/20**（14+6）＋rustfmt 触及件 `--check` 幂等 CLEAN＋行尾守恒（splatkeys.rs 纯 LF CR=0 保持 854→865 行）。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- 沿留移交（轮 34 起）：count 面注记级对齐已闭＝无新沿留件；写方缺省支（SUCK/NULL 节点）同名交互未取证原样；Storm!590 内部四 caller 宿主体语义归域窗按需原样（E-0221 未决9）；引擎执行级归 TR-HARNESS 原样；GetOrAdd MRU 链重挂低优原样；静音带接线归 game_client 接线窗维持；E-0151 只登记不领维持。
### 轮 34：AUDIO-EV13 写方缺省支（SUCK/NULL 节点）同名交互取证窗（消费＝e0279 消费注记十五③ 沿留句收口＝与增补㉑ V6–V10 对偶的写侧面；零桥 capstone＋导入表机械走链＋零桥语料扫描＋模型向量族 D1–D6；零 REA job 零新 raw 零新 E-ID）

- 开窗：任务书 AUDIO-EV13（轮 33 AUDIO-W14 沿留移交「写方缺省支（SUCK/NULL 节点）同名交互未取证原样」，现读为准）。开窗读数 HEAD 7eeba42e 哨兵 clean；哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`；实读台账末节轮 33 现文（其后零消费记录＝保号消费，实取轮 34）＋tr-audio 前沿/待取证两行现文＋e0279.md 全文（增补⑯②/㉑/㉒/㉓/消费注记十四/十五现文）＋e0293.md＋e0293-uber-geometry 摘要 FUN_6f762ef0 伪码＋e0293a raw batch_decompile 全伪码＋e0279d bench T3＋e0279i 摘要 V6–V10＋EV9/EV11/EV12 探针源；并行在途（CAM 窗 terrain/windowed/camera_fog/world_entry/terrain_geoset_gpu/cam-finish-brief M 件＋battle 台账/tr-battle M 件）零触碰零卷入。
- 查库先行：FUN_6f762ef0 miss 支在档面＝e0293①（成功段/miss 支伪码级）＋e0279d bench T3（执行级：缺省节点 SUCK/NULL/四域 0/注册在案＝query 回环命中被查名）＋EV9 直调站恰 3（0x6f76336b∈FUN_6f762ef0）＝语义级在档、站级/交互面空洞确认（hash 源/intern 名/调用侧触发条件/Water 标签递归均未钉）；EV11 真值向量族/E-0221 增补①/E-0058/E-0275 thunk 记录全数在档＝零 REA job 零新 raw 零新 E-ID。
- 转录＝e0279.md 增补㉔①②：FUN_6f762ef0 体界 [0x6f762ef0,0x6f76341a)＝双门触发汇流 0x6f7632e7＋缺省支全序（暂存 #501(SUCK@0x6fa5a900/NULL@0x6fa5a8f8)＋CSplatKeys vftable 0x6fa5a8d0＋五清零＋#590(被查名 ebx)→GetOrAdd(thiscall ECX=0x6fbee0d4, 栈 (hash,0,0)) @0x6f76336b EV9 join＋[节点+8]:=hash＋intern 尾 #403(stpl.h 0xad7)/#507(stpl.h 0xad8)＝**intern 名＝被查名**＋四域 0〔+0x2c movss 0.0f〕+0x3c=0＋双 ext 装填＋返 0 xor eax,eax）；成功段对合＝GetOrCreate @0x6f76326e 同被查名、返 1＝双支同名同 hash 同 intern 形异内容＝同形 intern 序列三处（FUN_6f762ef0 缺省支/FUN_6f769790/FUN_6f769730 变体二 (hash,名,p2,p3) ret 0x10 ECX host 穿透＝E-0055 模板面扩员）；调用侧 FUN_6f7646d0＝查询#1 @0x6f764789 miss→parser#1 @0x6f76479d→**+0x3c 门#1 @0x6f7647a5＝缺省节点注册后查询恒命中不再重解析（负缓存）**＋臂支旗门 @0x6f7647bf→#506(ext1) 空检→**查询#2 @0x6f7647e7＝Water 标签（ext1）作名**→parser#2 @0x6f7647fb→+0x3c 门#2 @0x6f764803→"NULL" 门 @0x6f764a92→送达 @0x6f764aa4＝ext2 从不作名查询；E8 普查＝parser 恰 2 站/查询恰 2 站/GetOrAdd 恰 3 站（EV9 join）；thunk ordinal 机械走链＝{5ce:#403,628:#401,634:#501,682:#509,**688:#507**,68e:#504,694:#590,6e2:#506}＝**EV12 GOC_PINS 0x6f120688 归属定谳＝#507 strdup**；虚表带＝宿主 vt 0x6fa5a8e0 {vt0=0x6f767b80, vt4=0x6f767db0＝工厂 EV9/⑰④ join}＋字面带 SplatData(0x6fa5a8bf)/INIT/NULL/SUCK/BirthTime/PauseTime 邻接。
- 语料普查＝增补㉔③：SplatData.slk（War3x 58314B sha `81129f05…2823d` EV10 同源重钉）141 行 Water 列 26 值域零空值（WSS1×28/WSS0×21/WSL1×15/WSL0×14/W 族×20/NULL×2/INIT×1）；**SUCK 三列全零＝缺省 SUCK 串作名语料不可达**（exact+fold）；**Water="NULL"×2＝FWR0/FWR1＝标签递归路径语料值域可达面**；24 W* 标签＋INIT 即行名＝标签→行自 join；Name∩{SUCK,NULL}=∅。
- 模型＝增补㉔④：EV9 Sim 忠实转录（HASH 参数化＋write_loaded/write_default_miss/arm_acquire 扩展）；正确性门 G1＝fnv 下 V6–V10 全量复现同值（e0279i 逐值）＋G2＝storm590 真值 join（TRUE 18＋REM 25＋TRUNC 4＝E-0221 增补② 原样）；D1 负缓存（缺省节点注册被查名下、二问不再解析、hash=0xA5E3519A TRUE join）／D2 实 ROW 后到挤位（V8 同构）／D3 双名缺省非单例（ZZZZ/N0000 真值同桶 &3=2）／D4 碰撞双门稳健（哈希门先行拒）／D5 Water 标签递归构造域（ext1="SUCK" 作名→D("SUCK") 注册→门#2 静默；臂旗关对照）／D6 Water="NULL" 语料值域可达实例（FWR0→D("NULL") 注册）。
- 登记：e0279.md 增补㉔（LF+孤立 CR 1 保持＝纯追加零删除「索引行迁移」节后；blob 自落位前 HEAD blob 重造核验同值 181996B）＋台账本节（纯 CRLF 追加）＋tr-audio.md 待取证/前沿两行锚替换（纯 CRLF 11 行守恒）＋任务记录 `.zcode/plans/audio-ev13-20261212.md`（新件 LF）；EVIDENCE.md/TRACKS.md 零触碰（索引 token 归收班窗）；evidence_index_format 未跑＝索引表零触碰。
- 验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 无 cargo 门〕）：探针 `probe_e0279l_audio_ev13.py` **75/75**（--write 双跑＋--check 复跑同 sha256 `08801d31…fddb`；班中自检红 6 笔全数＝本窗钉值/模型笔误非事实面〔body-end 预期串少一对 cc＝int3 run=6 机械对拍修正／"SplatData" 起址 0x6fa5a8bf 少一字节／REM/TRUNC 字节型 'A'+(i%26) 循环非全 A＝EV11 用法核正／storm590 str/bytes 入口包装／D2 向量 ext1 二查 db 缺行改自 join 形〕＝自检红先核自己钉值先例）＋行尾守恒（e0279.md CR=1 孤立 CR 保持纯追加／台账 uniform CRLF 追加／tr-audio 纯 CRLF 11 行守恒／探针+摘要纯 LF 新件）。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- 沿留移交（轮 35 起）：臂支旗 [ebp-0x44] 行级触发条件（FUN_6f76e630 门 else 臂）归 E-0134④ 域按需原样；FUN_6f769730 宿主域归属归按需原样（形状已转录）；+0x3c 记录域↔slk 列映射＝E-0293 未决3 原样；缺省支面消费候选（负缓存语义注记＋Water 标签递归作名面）归下一写码窗按需（增补㉔⑤）；Storm!590 内部四 caller 宿主体语义归域窗按需原样（E-0221 未决9）；引擎执行级归 TR-HARNESS 原样；GetOrAdd MRU 链重挂低优原样；静音带接线归 game_client 接线窗维持；E-0151 只登记不领维持。
### 轮 35：AUDIO-W15 缺省支面注记消费窗（消费＝e0279 增补㉔⑤ 消费候选＝负缓存语义注记＋Water 标签递归作名面注记级对齐；零 REA job 零新 raw 零新 E-ID 零断言改动）

- 开窗：任务书 AUDIO-W15（轮 34 AUDIO-EV13 沿留移交「缺省支面消费候选（负缓存语义注记＋Water 标签递归作名面）归下一写码窗按需＝增补㉔⑤」，现读为准）。开窗读数 HEAD ce98604f 哨兵 clean；哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`；实读台账末节轮 34 现文（其后零消费记录＝保号消费，实取轮 35）＋tr-audio 前沿/待取证两行现文＋e0279.md 增补㉔①–⑤/消费注记十五现文＋splatkeys.rs 全文＋套件注释面普查（零缺省支/负缓存/Water 递归陈旧锚＝tests 件零触碰）；并行在途（WSIM-W19 objdb/unit_attrs/e0250/e0340 M 件＋MENU-EV27 e0341/ev27 系未跟踪件＋CAM 窗 cam-finish-brief）零触碰零卷入。
- 承载判定：①负缓存＝产品承载（write_default 缺省节点注册被查名下〔intern 名＝被查名＝get_or_create name.to_string() 同形〕＋query 双门命中→record=0→NodeNotReady＝可观测面）＝注记对齐；臂流面「命中跳解析＝同名词重复 arm 不增殖节点」未接线（臂切片纯读、产品侧零调用点）＝登记归属 game_client 接线窗。②Water 标签递归作名面＝产品零承载（splat_audio_label 止于首查节点 ext2 判读，无二查）＝登记未承载（承接需臂支旗显式输入；行级触发条件不在档不造＝E-0134④ 域沿留）。
- 注记落点＝splatkeys.rs 五处（头注③ 写方缺省支句补 intern 名＝被查名/负缓存承载＋头注④ 旧「未取证」句收口划线＝增补㉔ 已闭＋头注窗清单补 AUDIO-W15＋write_default doc 负缓存承载段〔D1/D3/D4＋㉔③ 语料可达面随注〕＋splat_audio_label doc Water 递归作名面未承载登记段〔㉔② 臂尾链＋D5/D6 随注〕＋NodeNotReady doc 负缓存可观测出口随注）＝零行为零断言零触碰 tests。
- 登记：e0279.md 消费注记十六（LF+孤立 CR 1 保持＝BLOBFILE 自落位前 HEAD blob 纯追加零删除 +3345B）＋台账本节（纯 CRLF 追加）＋tr-audio.md 待取证/前沿两行锚更新（CRLF 行数守恒）＋任务记录 `.zcode/plans/audio-w15-20261212.md`（新件 LF）；EVIDENCE.md/TRACKS.md 零触碰（索引 token 归收班窗）；evidence_index_format 未跑＝索引表零触碰。
- 验证（定向；全量未跑〔多窗口令 2026-12-05〕）：cargo check -p war3 --lib EXIT=0＋audio_splatkeys_e0279 28/28＋audio 系同域 12 套件 108 测 0 红（backend 10/category 5/categoryb 7/e0129 4/pool 5/sm_console 9/variant 6/battle_doodad 4/animlookups 7/soundinfo 6/tail_win 17/splatkeys 28）＋lib soundinfo::/audio:: 内嵌 20/20（6+14）＋rustfmt 触及件 --check 幂等 CLEAN＋行尾守恒（splatkeys.rs 纯 LF CR=0 865→888 行）。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- 沿留移交（轮 36 起）：臂支旗 [ebp-0x44] 行级触发条件（FUN_6f76e630 门 else 臂）归 E-0134④ 域按需原样；FUN_6f769730 宿主域归属归按需原样（形状已转录）；+0x3c 记录域↔slk 列映射＝E-0293 未决3 原样；Storm!590 内部四 caller 宿主体语义归域窗按需原样（E-0221 未决9）；引擎执行级归 TR-HARNESS 原样；GetOrAdd MRU 链重挂低优原样；静音带接线归 game_client 接线窗维持；E-0151 只登记不领维持；缺省支面注记已闭＝无新沿留件。
### 轮 36：AUDIO-EV14 臂支旗行级触发条件取证窗（消费＝R35 沿留移交最前件＝E-0134④ 域收口＋e0279 消费注记十六 FPT 门空洞闭；零桥 capstone＋caller 普查；零 REA job 零新 raw 零新 E-ID）

- 开窗：任务书 AUDIO-EV（音频线轮训复活轮；台账轮 35（2026-12-12）后长期未轮训，现读为准）。开窗读数 HEAD 0f3fee38 哨兵 clean；哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`（探针内三哈希门含 Storm.dll `f8f519cf…e63eb`）；实读台账末节轮 35 现文（其后零消费记录＝保号消费，实取轮 36）＋INDEX-audio.md＋tr-audio 前沿/待取证两行现文＋e0134.md 全档（④ 魔数分派装载器族）＋e0279.md 增补⑪/L183 执行台/L328 契约行（「FUN_6f76e7d0 真体未证＝显式输入」）＋e0134-s1-sprite-bridge.txt（FUN_6f7646d0 伪码/callees 在库 raw）＋e0279l 摘要＋E-0327 L108/E-0250 L60/E-0333 L772-808 在库 FUN_6f76e630 call-site 面；班中盘面现他窗未跟踪探针三件（probe_slotload_ev/probe_list_pump2_ev_wsctx/probe_tga_loader_alpha_host＝SLOT-LOAD-EV/LIST-PUMP2-EV/TGA 窗在途）＋M 六件（battle/worldrender 台账/e0223/e0317/e0333/tr-battle）零触碰零卷入。
- 查库先行：臂支旗行级触发条件全库 grep 零命中（FUN_6f76e630 命中均 call-site 角色面＝E-0327 GetLocationZ／E-0250 上覆物修正／E-0333 体级沿留（其域）／E-0134④ 门名）；e0279 L328「FUN_6f76e7d0 真体未证＝显式输入」＝空洞确认；在库 join＝bridge 伪码 FUN_6f7646d0 全形＋callees 列（含 0x6f76e5d0 悬案）＋EV13 站序（0x6f7647bf/7c9/80c）＋E-0327/E-0250g/E-0333 三站在档站（0x6f6320fd/0x6f650227/0x6f366764）＝零 REA job 零新 raw 零新 E-ID。
- 转录（e0134.md 增补 AUDIO-EV14 节）＝四定谳：①**臂支旗 [ebp-0x44] 行级触发条件字节级闭合**＝旗=1 ⟺ FUN_6f76e630({x,y,z})≠0 ∧ 高度出参 [ebp-0x7c]>struct.z（comiss+jbe @0x6f76473c/40）；旗槽全域恰 3 整数站（750 写 1/760 写 0/7bf 读门）＋movss 复用 5 站＝生命周期止于读门；EV13 [ebp-0x44] 读法字节级证实（在库 bridge 伪码 local_48/44 错位 4 字节＝Ghidra 帧基伪影勘正注记，byte 事实零漂移）②**三蹦床＋两真体全形**＝e630 13B→df50 59 条（四界门开区间＋格索引＋0x1C/格记录带＋e430(rec,层0,阈0) 三关＋eax 恒 1＋15 位打包高度解码−6144.0＋层 0 偏移＝[−2048,+2048)）；e7d0 13B→e520 24 条（格索引 −1 早退＋商/余分解 div [terrain+0xb4]+1）→e560（商/余界门＋rec'+8 低 nibble＋16B 表＋0x6f7274a0）→**[obj+0x124]＝FPT 门真值**；e5d0＝5B jmp 0x6f766910 thunk＝装载体 callees 列悬案销案（④ 门读法收窄两门＋thunk 别名）③**新机械事实＝FPT 门关退出尾 mov eax,1＝零送达返 1**（与 +0x3c 未就绪 xor eax,eax 返 0 两出口分立；e0279 增补⑪ join 不冲突）④**caller 普查**＝e7d0 恰 1 站 0x6f76476b∈装载体＝FPT 门消费者全引擎唯一（音频域专属）＋e630 恰 16 站（装载体 1＋地形/拾取 15；三站在档 join）＋df50/e520 各恰 1 站全经蹦床＋e5d0 恰 2 站（解析器＋装载体）。
- 登记：docs/evidence/e0134.md 增补 AUDIO-EV14 节（blob 纯 LF 尾追加·BLOBFILE 自落位前 HEAD blob 0f3fee38＋显式 --base）＋台账本节（BLOBFILE 同口径）＋docs/tracks/tr-audio.md 待取证/前沿两行锚替换（LF blob 11 行守恒）＋任务记录 `.zcode/plans/audio-ev14-20261215.md`（新件 LF）＋探针/摘要各一件；EVIDENCE.md/TRACKS.md 零触碰（索引 token 归收班窗）；evidence_index_format 未跑＝索引表零触碰；e0279.md 零触碰（其沿留行指针语义仍真＝消费注记/勘正归其域窗）；crates/ 零触碰。
- 验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 无 cargo 门〕）：探针 `probe_e0134_armflag_audio_ev14.py` **165/165**（--write 双跑＋--check 复跑同 sha256 `292ccb32…3157`；班中自检红 2 笔全数＝本窗探针笔误非事实面〔旗槽普查期望元组 int/hex 键型错位；e7d0 尾窗期望差 2 字节＝cc cc 后序言在 0x6f76e7e0〕＝「自检红先核自己钉值」先例续证）＋行尾守恒（e0134.md blob 纯 LF 尾追加／台账 blob 纯 LF／tr-audio blob 纯 LF 11 行守恒／探针+摘要+任务记录纯 LF 新件）。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- 沿留移交（轮 37 起）：①FUN_6f76e630 其余 15 站逐站宿主业务名（0x6f67d290 宿主×10 体级等）＝地形/拾取域按需②terrain 结构域语义逐域（+0xb4/+0xc4..+0xd0 界对/+0xe4 记录带/+0xf0/+0xf4 16B 表/+0x310 层表根/+0x30c 使能）＝地形域按需（E-0327/E-0250/E-0333 沿留原样）③FUN_6f72e0f0/0x6f7274a0/0x6f7231a0 三体内部＝地形域按需④消费候选＝splatkeys.rs `splat_audio_label` FPT 使能门真值来源＋臂支旗语义注记级对齐（e0134.md 增补 AUDIO-EV14 消费接口段）归下一写码窗按需⑤原样接转＝FUN_6f769730 宿主域归属／+0x3c 列映射（E-0293 未决3）／Storm!590 内部四 caller（E-0221 未决9）／引擎执行级 TR-HARNESS／GetOrAdd MRU 低优／静音带接线归 game_client／E-0151 只登记不领。
### 轮 37：AUDIO-EV15 宿主全谱取证窗（消费＝R36 沿留①＝FUN_6f76e630 其余 15 站逐站宿主业务名＋e0264 未决 R3 负侧闭；查库大半 join＋零桥补两空洞；零 REA job 零新 raw 零新 E-ID）

- 开窗：调度注记续棒（WATCHER·R36 落库 89db6078 确认后续跑；R37 沿留①②③④⑤现读自任取面＝取最前①）。开窗读数 HEAD 89db6078→班中前移四笔（fcd96bf9 SLOT-LOAD-EV／ce83e3e2 PLATFORM-EV TGA-ALPHA／ca6777db EDGE-PUMP3-EV／d61b6d8c PLATFORM-EV TGA-ARMS＝零涉本窗触及件）＝落库基点 d61b6d8c；哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`／Storm.dll `f8f519cf…e63eb`；实读台账末节轮 36 现文（保号消费实取轮 37）＋tr-audio 前沿/待取证两行现文＋e0134.md 增补 AUDIO-EV14 节＋e0264.md 未决 R 列表＋E-0327/E-0250/E-0313/E-0333/E-0340/e0129-audio/e0256/e0193 在库命中行；他窗在途 M 件与未跟踪件零触碰零卷入。
- 查库先行（含教训登记）：班中首查多模式 grep 因命令行超长「Argument list too long」＋2>/dev/null 吞错＝假阴性「全库零命中」（本机 grep=ugrep 包装层）；改 python 逐模式复查＝宿主大半在库命中（FUN_6f3655d0=e0333 L660/710/722 命令卡/选板总控体 1403 条钉·FUN_6f366950=对局宿主 CFrame 槽10·FUN_6f650050=e0264 L242/250 槽位勘误行〔CUnit vt+0xe4·out=+0x280>>1&1〕·FUN_6f67d290=e0250g L4305 站·FUN_6f680220=e0264 L171 GEAR 'ScaleFactor' 读带·FUN_6f370920=e0313 L914/972 Unit 同步体·FUN_6f376ef0=e0340 L587 选择/模态恢复带·FUN_6f38b940=e0340 L586 右键分派带尾 callee·FUN_6f36da30=e0129-audio L117 警报标签族 callers 成员·FUN_6f67a920=e0250 L880 放置链支·FUN_6f6320b0=E-0327 GetLocationZ）＝join 零重复取证；真空洞仅 FUN_6f363830/FUN_6f38b8a0＝零桥最小体级补面。
- 定谳（e0134.md 增补 AUDIO-EV15 节）＝①**16 站全表**（find_calls 对齐 E8＋序言回溯双校验）＝除装载体站外 15 站宿主七体全谱②**七宿主事实卡**＝体界/ caller 普查/RTTI 全钉：FUN_6f363830（0x509B＝交互带可行走覆载查询包装体·E8 恰 4 站四交互带宿主共享·真空洞补面）/FUN_6f3655d0（0x1484B＝命令卡选板总控）/FUN_6f36da30（0x5ddB＝警报标签族对局交互宿主·体含 walkable_z＋FUN_6f33bc20 双面）/FUN_6f6320b0（GetLocationZ）/FUN_6f650050（CUnit vt+0xe4·纯虚槽）/FUN_6f67d290（0x80fB＝**单位可行走覆载多点采样体**＝CUnit vt57 尾调唯一 callee·九站逐样本 movss 采样模式·站语境=样本 {x,y,0}→高度>栈参阈＝与音频旗门同形）/FUN_6f680220（GEAR 'ScaleFactor' 读带·上游=FUN_6f370920 Unit 同步＋FUN_6f67a920 CUnit vt+0x180 放置链支）③**e0264 未决 R3 负侧三通道闭**＝FUN_6f650050 E8=0/E9=0/imm32 恰 1＝虚表槽 0x6fa4a7e8 自身＝静态纯虚槽（负结论两通道成立·运行期分派面归他机）＝收口注记同轮落 e0264.md④**勘正注记一**＝R36 各档「0x6f67d290 宿主×10」应读 ×9（16 站计数）＋「0x6f366764＝E-0333 拾取 bVar14 组合域」精化为命令卡/选板总控体内结果装配段⑤FUN_6f38b8a0（真空洞补面）＝目标可见性∧可行走联合判定体（FUN_6f34f3a0 可见性门 join E-0279⑫）。
- 登记：docs/evidence/e0134.md（增补 AUDIO-EV15 节·BLOBFILE 自落位前 HEAD blob d61b6d8c 纯 LF 尾追加·显式 --base）＋docs/evidence/e0264.md（R3 收口注记·BLOBFILE 同口径〔e0264 全线纯 LF〕）＋台账本节（BLOBFILE）＋docs/tracks/tr-audio.md（待取证/前沿两行锚替换·LF blob 11 行守恒）＋任务记录 `.zcode/plans/audio-ev15-20261215.md`（新件 LF）＋探针/摘要各一件；EVIDENCE.md/TRACKS.md 零触碰（索引 token 归收班窗）；evidence_index_format 未跑＝索引表零触碰；crates/ 零触碰。
- 验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 无 cargo 门〕）：探针 `probe_e0134_callers_audio_ev15.py` **92/92**（--write 双跑＋--check 复跑同 sha256 `369597cc…1aa55`；班中自检红 7 笔全数＝本窗探针 prologue 断言串笔误〔单指令实测 vs 两指令期望串＋逗号归一不匹配〕当场修正＝「自检红先核自己钉值」先例续证）＋行尾守恒（e0134/e0264/台账/tr-audio 四 blob 纯 LF／探针+摘要+任务记录纯 LF 新件）。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- 沿留移交（轮 38 起）：①R36 沿留②③原样接转＝terrain 结构域语义逐域（+0xb4/+0xc4..+0xd0 界对/+0xe4 记录带/+0xf0/+0xf4 16B 表/+0x310 层表根/+0x30c 使能）＋0x6f72e0f0/0x6f7274a0/0x6f7231a0 三体内业＝地形域按需②FUN_6f67d290 采样点全集语义（九样本布局/阈源 [ebp+8] 上游）＝单位域按需③FUN_6f36da30 体含警报标签 FUN_6f33bc20 站定位＝E-0279 增补⑫ 域按需④消费候选＝splatkeys.rs splat_audio_label FPT 使能门真值＋臂支旗语义注记对齐归写码窗按需（e0134 增补 AUDIO-EV14 消费接口段）⑤原样接转＝FUN_6f769730 宿主域归属／+0x3c 列映射（E-0293 未决3）／Storm!590 内部四 caller（E-0221 未决9）／引擎执行级 TR-HARNESS／GetOrAdd MRU 低优／静音带接线归 game_client／E-0151 只登记不领。
