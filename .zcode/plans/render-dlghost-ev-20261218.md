# RENDER-DLGHOST-EV 任务记录（render 线取证窗·worldrender 台账 w44 第186轮·2026-12-18）

## 目标
R184 沿留③④⑦闭合（＝R183 沿留①②＋R178 沿留①②＝SKIRT22 窗后续批）：对话框族宿主 FUN_6f6d7600／FUN_6f6da700／FUN_6f6f5c40 own-body＋文本规范体 FUN_6f704c00（跳表体）own-body＋存活候选链三层起（FUN_6f7032a0 七宿主可达性）＋FUN_6f6ea070 own-body（容器拆卸原语）＋FUN_6f746910／FUN_6f727fd0 own-body。纯取证零码。

## 证据 ID
- 主档＝E-0300（docs/evidence/e0300.md）·本刀登记＝增补五十二节
- join＝E-0313 C1/C2（FUN_6f727fd0 惰建取值体／FUN_6f746910 RemoveWeatherEffect 执行体既档站级对合）·E-0241（写壳七对表第二列 join＋FUN_6f75b830 .doo 写壳既档 45B 全等复验）·E-0211/E-0212（FUN_6f6fc280 AI 脚本装载驱动＝FUN_6f6f5c40 宿主语境）·e0229（FUN_6f17bdf0 get-or-create HDBFIELD·caller 21 站含 0x6f6d7640）·e0281（FUN_6f701b70 表引擎尾注册步·edx＝元素析构回调形）
- 增补四十四 B4/F2 站级既钉（报告站表／文本规范体 E8 恰 7／FUN_6f7032a0 七宿主站级）＝本刀 own-body 补钉与勘正的基点
- 增补四十九（CRegion 拆卸体/清零体死码既钉·方法坑①前垫 0 形）·增补五十（CRegion 全家族死码闭链裁定·应用体真身 FUN_6f6ffbf0）＝FUN_6f6ea070 可达性裁定与假宿主复验的基点

## 资源/REA 依赖
零 REA job（零桥 capstone PE 直读）。Game.dll SHA-256＝e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（探针 S0 门核符）。工具＝evidence/parsers/probe_render_dlghost_ev.py（本刀新件·SEQ 九段 951 条由 .local/render-dlghost-ev/gen_tables.py 从 Game.dll 显式右界机器解码生成·模板拼装·零手抄）＋摘要 evidence/summaries/render-dlghost-ev.txt。

## 对账与号位
- 开工 fetch HEAD=1c6c8660（调度基点一致）＝班中前移 04078210（MOUSE-PAN-W battle 域·与本窗零交集）
- RENDER-SKIRT27-EV 先落库 R185／增补五十一（本地提交 04078210 前）·其沿留②明写「FUN_6f6ea070／FUN_6f746910·FUN_6f727fd0 own-body＝R184 沿留③④＝本轮新开接替窗面」＝本窗即该接替窗·面未被消费零撞车＝本刀取 **R186／增补五十二**
- 前身窗 RENDER-SKIRT22-EV（sess_4630041d）idle 未复活；RENDER-SKIRT25-EV（sess_c63c6cf2）idle 其面（R184 沿留②＋R182 沿留②③）未落库零交集避让
- 查库先行＝八体 own-body 全库零登记（grep docs/evidence＋summaries＋parsers·均站级）＝空洞成立

## 实现范围（定谳面·e0300 增补五十二 A–H）
- FUN_6f6d7600 并体勘正：体 A [0x6f6d7600,0x6f6d7640) 64B/19 条 SoundChannels 容器拆卸体（Storm!403 '.?AUSoundDBChannel@@'＋FUN_6f701b70 edx=元素析构回调形）＋体 B [0x6f6d7640,0x6f6d79ad) 877B/246 条 **SoundInfo 条目装载体**（五键 HDBFIELD＋14 字段 setter 环＋WANT3D＋1.0f 缺省·报告站 0x6f6d7676）＝caller FUN_6f6bfe00 283B/69（新钉）
- FUN_6f6da700 并体勘正：体 A [0x6f6da700,0x6f6daae0) 1015B/270 条 **TriggerTypes 三表装载体**（条目 stride 0x1a0·TriggerParams 按名查·PARAMWITHBADTYPE 站 0x6f6da98b）＋体 B 23B/10 条 vt slot5 转发小体＝caller FUN_6f6c0200 218B/58（新钉）
- FUN_6f6f5c40 178B/59 条 **档内文件读长查询体**（Storm!279 出参长度直返＋'Scripts\\' 前缀回落）＝宿主 FUN_6f6fc280＝E-0211 AI 脚本装载驱动 join
- FUN_6f704c00 文本规范体：代码 556B/153 条＋双表数据区 56B＝三臂跳表（|c+8hex 剥 10／|n 写 0xa／|X 剥 2）＋44 项 byte 重映射＋'<' 属性替换器（'*' ×100.0f／'+' abs 掩码）＝war3 FDF/WESTRING 文本转义规范＝E8 恰 7 七宿主 extent 全表（增补四十四 B2 站级复验）
- FUN_6f7032a0 存活候选链三层起＝七写壳宿主 extent 全表（e0241 写壳七对 join·七宿主 E8/E9/imm32 三通道全零直调＝E-0241 未决④全谱一致）＝末站真宿主 FUN_6f75b830 勘正（cc 回扫假宿主 0x6f75b669＝序言直贴形态第三例）
- FUN_6f6ea070 206B/81 条 **容器拆卸原语**（元素 stride 0x50·Storm!403 五站 RTTI 描述符）＝E8 恰 4＋**E9 桩双形**（0x6f6ea520 孤儿桩＋0x6f6ead70 EH funclet 桩→0x6f9312e9/0x6f9313f9 双站）＝无活构造路直调链（CRegion 死码闭链自洽）＝FUN_6f6eb3a0 43B/18＋FUN_6f6ecaf0 30B/8 孤儿对（新钉）
- FUN_6f746910 172B/65 条 **RemoveWeatherEffect 执行体**（E-0313 C2 join·记录槽表 swap-with-last stride 0x2c·movdqu 全形复制·FUN_6f746d70(&[mgr+0x34]) lea 取址收缩）＝caller 恰 2
- FUN_6f727fd0 158B/49 条 **天气管理器惰建取值体**（E-0313 C1 join·[世界+0x78c] 槽·总开关 [世界+0x970]>>12&1）＝七宿主全表＝**读法精化：CRegion [+0x94]＝世界对象（惰建入口）·管理器驻 [世界+0x78c]**＝假宿主 0x6f6ffb90→真身 FUN_6f6ffbf0 归容复验
- X1–X4 指令级执行对拍（容器拆卸释放序六站／swap-with-last 0x2c 全形／文本规范三臂／惰建两支）＋X5 裁定省略（三支控制流已静态钉死）

## 未决项（沿留移交·第 187 轮起）
①FUN_6f7023a0 own-body（'<' 属性解析体·按需）②FUN_6f6e7db0/FUN_6f6e7d60/FUN_6f6c5b90 own-body（SoundInfo 字段域·按需）③FUN_6f6eb3a0/FUN_6f6ecaf0 孤儿对 own-body（按需）④七写壳宿主活性引用通道（非 E8/E9/imm 通道·E-0241 未决④全谱沿留维持）⑤FUN_6f6ff420 own-body（R184 沿留①·大体转录按需）⑥FUN_6f6eebd0 own-body＝R184 沿留②（SKIRT25 窗在途避让·未落库）⑦R185 节沿留①③–⑩承原样（SKIRT27 域等）⑧Storm!264＝Storm 域窗⑨FUN_6f0e3830＝待桥维持⑩增补九 I 其余项原样

## 验证结果
- 探针 `python -I evidence/parsers/probe_render_dlghost_ev.py` **22/22 PASS**（S0＋D1a–D1c＋D2a–D2c＋D3a/D3b＋D4a–D4c＋D5＋D6a/D6b＋D7＋D8＋X1–X4＋X5）
- --write 双跑同哈希＋--check 复跑 SAME＝sha256 `91edf4d86073fe49e2466202812561c28a0550f9a4bfdc8d77ef942ae08bfee9`（摘要 17413B 纯 LF）
- 自检红多轮均自身面（机器读数为准）＝方法坑七笔（op_str 空格翻脏形／Emu mem_addr 双基址覆盖／movdqu xmmword 误判寄存器／extent 右界含尾 ret 排除＋ins_map 字节数手抄两笔／cookie 桩 ret=0 覆盖出口 eax／桩记录断言混列／lea 取址误读值载入＋ctor 桩 argc 臆断）
- 纯取证零 crates（cargo 门不适用）；**全量未跑（多窗口令）**
- 工作件留 .local/render-dlghost-ev/（recon×3／gen_tables／模板两半／fix 系列／dbg 系列／build_blobs／blob 三件）不入仓；evidence/parsers/probe_dbg_tmp.py 临时插桩件已删

## 账目
- docs/evidence/e0300.md（增补五十二节·BLOBFILE 自 HEAD blob 纯 CRLF 真身尾追加·显式 --base）
- .zcode/plans/worldrender-parity-ledger.md（R186 节·BLOBFILE 自 HEAD blob 纯 LF 真身尾追加）
- docs/tracks/tr-render.md（前沿行 R186 置顶·R185 降前序·第一条前沿行动态锚 1:1 前插·BLOBFILE）
- evidence/parsers/probe_render_dlghost_ev.py＋evidence/summaries/render-dlghost-ev.txt（两新件）
- 本任务记录（新件）＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝crates/ 零触碰＝他窗在途件零触碰零代修零卷入
