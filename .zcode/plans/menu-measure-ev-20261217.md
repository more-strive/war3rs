# MENU-MEASURE-EV 任务记录（menu 台账 R446·2026-12-17）

## 目标

R445 沿留②消费＋R444 沿留②收口：FUN_6f0cf130/6f0cf810 宿主 wrapper 身份与 vt 槽 caller＝测宽域（E-0111/E-0168 域按需件）。做到两 wrapper 体级身份定谳＋vt 槽 caller 普查＋e0111/e0168 增补节登记＋台账末节写回。纯取证零码零 REA job（桥冷走零桥 capstone＋PE 直读）。不取：①FUN_6f0d8780 解析器体级（姊妹窗 MENU-R445-EV 已落 R445）③R443 沿留②④⑤。

## 证据 ID 与依赖

- 主档：E-0111（docs/evidence/e0111.md 增补节·cf130 半面）、E-0168（docs/evidence/e0168.md 增补节·cf810 半面＋宿主链）。
- 查库命中即引（不重证）：R444（probe_e0294_cf4f0_face_r444.py·cf4f0 体级/8 站普查＝S1c/S4d 复钉零漂移）、R445（probe_e0334_d8780_body_r445.py·d8780 五栈参站谱＝caller 侧对合）、e0168 事实②（E2-11「伪码参 1=0」＝本刀字节级对合）、e0217⑧（0x6f17e9c0 翻译表/506strlen）、E-0096 面③（6f78a260/270 ÷0.6f/0.8f 体·除数常量·caller 恰 3）、e0333（0x6f78a2d0 ×门乘原语）、E-0224 Q3-12（FUN_6f0cf000 AUTO_LINE_HEIGHT）、e0294⑧（FUN_6f7712e0 float 截断）、E-0334 C8（0x6f0cf660 分辨率缓存）、E-0111 渲染链（FUN_6f0d6e10 分割）。
- 目标二进制：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（探针 S0 断言核符）。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 开工对账

- fetch 后 HEAD=origin/main=d3748142；班中五笔先落（0b0732df BATTLE-SETTLEVAL-EV R452／4bece332 DOTA-TAVERN-W 第六刀／be3cc0db 姊妹窗 MENU-R445-EV R445／1bb01deb CAM-KEYSCROLL-EV R453／fc267184 AUDIO-TAIL76-EV 轮 76·均与本窗文件面零交集）。
- 姊妹窗先落保号取 R445 →本窗按「先落库保号、后到让号」改取 R446；姊妹窗沿留②点名「cf130/cf810 归姊妹窗 MENU-MEASURE-EV 面·本刀不取」＝任务面完好。
- ListSessions 避让核：MENU-R445-EV 在跑（后落库收班）、R444 窗 idle 收班；班中盘面三件 M（battle 台账/e0334/tr-battle）经 hash-object＋log --find-object 判定为已落库伪影（worktree 相对 origin 纯缺行＝BLOBFILE 不回写工作树形态），restore 归位后 ff 推进基点；落位前重 fetch 基点=fc267184（四档 blob 与开工读数零变化）。
- REA 桥未投 job（零桥通道全程）；e0168f raw（5 测宽族体 Ghidra 伪码）在库复用作形状对合。

## 实现范围（定谳清单）

- 定谳① cf130 体级：[0x6f0cf130,0x6f0cf21f) 239B/83 条·单出口 ret 0x10；签名 (ecx=透传〔6f0d6e10 ECX〕, edx=串, 栈{行高 f32, 宽 f32, 第三 f32, 引擎旗标})·x87 返回 (行数±舍入修正)×行高；cf4f0 栈参预推＋strlen 顶格混合序；[ebp+0x14] 槽双用；主环 d8780 {0·flags&0x800·flags&0x1000·&[ebp-0x10]·余量}（栈参1 色出参=0）＋6f0d6e10 7 栈参＋单行即止门 test bl,2。
- 定谳② cf810 体级：[0x6f0cf810,0x6f0cf93a) 298B·双出口 ret 0x1c；(ecx=CGxFont, edx=串, 7 栈参{余量 int 兼出参槽·行高 f32〔flags&4→6f0cf000 槽覆写〕·宽 f32·偏移数组 int*·最大行数·第三 f32·引擎旗标兼 d8780 len 出参槽})·eax=行数整数；四守卫 ucomiss ordered 相等门（NaN 不触发）；尾随 7×11B 同构 getter 微体族。
- 定谳③ caller 普查＝vt 槽引用零：两变体各恰 1 E8 {cf130←0x6f17fd31·cf810←0x6f17fe26}·零 E9·零 abs32（E8＋abs32 双通道负结论）；两 wrapper 自身亦零 abs32＝测宽包装带全直呼无 vtable 进点。
- 定谳④ 宿主链：FUN_6f17fcd0 复钉（既档 147B·÷0.6/÷0.8 原地＋0x6f17e9c0 翻译→cf130(ecx=[this+0x20])→×0.6f 回 UI·E8 恰 3＝e0096 对合·e0096 伪码渲染缺 flags 参补全）；FUN_6f17fda0 新钉 [0x6f17fda0,0x6f17fe31) 145B ret 0x18（6 栈参·FUN_6f78a220 两站原地规范化·余量=strlen+1·eax 行数整数）；FUN_6f78a220 新钉 49B ret 8（门控除法 x÷[0x6f97b49c]=0.8f/y÷[0x6f97b498]=0.6f＝6f78a2d0 ÷门对偶）；FUN_6f2a23d0 新钉 [0x6f2a23d0,0x6f2a2540) 368B ret 0x14 聊天多行拆分体（行预算 FUN_6f7712e0 截断→wrapper {行高,宽,&偏移数组,0x20,0,0}→零行/单行/多行三支·E8 恰 3 聊天屏带 {FUN_6f2b35b0/FUN_6f2bd430/FUN_6f2db540}·宿主回溯＝最近序言＋线性解码可达规则，naive 最近序言 0x6f2b1e20 被可达性检查否掉）。

## 未决项（沿留移交 R447 起）

① FUN_6f17fa90 系（0x6f17f 带 wrapper 族第三件·FUN_6f2a2540 消费）体级＝聊天域按需；② FUN_6f2a23d0 多行环逐行语义细面（6f120634/6f12063a 序数解名与拼接语义）＝聊天域按需；③ cf130 arg3/cf810 arg6 第三 f32（透传 6f0d6e10 arg3）语义＝6f0d6e10 体级取证窗归属；④ 0x6f9517c0 ±舍入修正表双 qword 值语义（编译器 int→double 偏置常量）＝按需；⑤ R444 沿留②③④⑤ 与 R445 沿留①③ 原样（R443② 0x6f324ad0/0x6f3260d0＝font/menu 域按需·R444③ Storm!506 校验壳＝Storm 域不取）。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_e0111_measure_r446.py：**41 PASS / 0 FAIL**（首跑 S1h 一红＝检查式缺陷：0x6f0cf23a/23f 站查越体界，改独立转储 [0x6f0cf220,0x6f0cf244) 后全绿；另有 L.append 续行闭括号笔误三处同轮修复＝机器读数为准，钉值零改动）。
- --write 双跑＋--check 复跑同哈希：sha256 cc543354eefc426e00ab9b05976bb1a1e8581e443e2e42327b613a79f5e19dda；摘要 evidence/summaries/e0111-measure-r446.txt 8,776B 纯 LF（CR=0 实测）。
- 纯取证零 crates：cargo 门不适用；全量未跑（多窗口令）。
- 行尾守恒：e0111/e0168/台账/tr-glue 四档 BLOBFILE 自落位前一刻 HEAD blob fc267184 纯 LF 增量构造（节头前恰一空行接缝对齐既有约定），提交前重 fetch。**订正（落库后如实注记）：968d3595 提交命令漏传显式 --base 旗标**——无害性由事后核验证明＝fc267184..36e12d0e（班中 RENDER-MTX17/BATTLE-SETTLEDEEP 两笔）对本窗四共享档零交集（git diff --name-only 实读），提交 blob 与构造 blob 字节级全等；本订正笔与台账 R446 账目行同步订正。

## 文件面

- 新件：evidence/parsers/probe_e0111_measure_r446.py、evidence/summaries/e0111-measure-r446.txt、本任务记录。
- 共享档增量（BLOBFILE）：docs/evidence/e0111.md（增补节）、docs/evidence/e0168.md（增补节）、.zcode/plans/menu-parity-ledger.md（R446 节）、docs/tracks/tr-glue.md（前沿行 MENU-MEASURE-EV 置顶·MENU-R445-EV 降其前·行数 +1）。
- 零触碰：EVIDENCE.md/TRACKS.md 索引 token、crates/、他窗在途件（RENDER-MTX17-EV 未跟踪件）；工作件留 .local/menu-measure-ev/（recon1–3/build_blobs）不入仓。

# 续棒节（R449·2026-12-17 同窗续棒：R444 沿留⑤＝R442 沿留① E-0236 域接转核查＋R441 余项）

## 目标（续棒令面）

R444 沿留⑤核查：R442 沿留①「FUN_6f1205d4（sprintf）/0x6f324ad0/0x6f3260d0 站体格式化对 Storm 序号与格式文法＝E-0236 域接转」＋R441 余项现读。已被消费或悬空指针则顺延。

## 对账（续棒）

- fetch 后开工 HEAD=2d921653（AUDIO-TAIL77 轮 77）现读台账末节 R447 → 动手前重 fetch HEAD=origin/main=dbe4d73d：班中姊妹窗两笔先落（MENU-R447-EV R447＝0x6f324ad0/0x6f3260d0 站体格式化对闭合＋四笔勘正候选；MENU-R448-EV R448＝四笔候选裁定成立落档 e0124 三笔＋e0340 一笔）＝台账末节现读 R448 → 取号 **R449**。R448 避让核明写「R444 沿留⑤ E-0236 域接转与 R441 余项＝姊妹窗拟取互避」＝本面为我窗保留。
- R442 沿留①三件拆解：0x6f324ad0/0x6f3260d0 → R447 已闭合（引用即闭）；FUN_6f1205d4 → 查库全命中（空洞不成立）。R441 余项 → R441/R442 已逐项裁定（登记不取/运行期窗/域归属）＝静态零可做。
- ListSessions 避让核：menu 域全 idle（R444/R445/R446/R447/R448 均已落库收班）。基准哈希核符（Game.dll e04d1716…0c3a 直读门）。

## 核查定谳（零新取证·纯对账核转）

- FUN_6f1205d4＝thunk `jmp [0x6f94e5c4]`·IAT 槽 0x80000242＝**Storm.dll!Ordinal_578**；语义＝E-0236 事实⑥既档「578＝snprintf 族跳板」维持（Storm.dll 本体直读：三检断言 0x57→栈可变参→worker 0x3a3f0→ret；506=strlen 同节）。机械定谳既档＝e0134 岸波节⑦＋e0255 gold 钉；本窗直读复证零漂移（六字节 ff25c4e5946f＋IAT dword 读数）。格式文法＝消费站格式串清单既档（e0236 "%s-%d-%f" 键/"%s" 模板、e0223 键格式、e0134 '%s\%s\%s%1d%s' 拼径、e0341 16B hex 两式、e0294 双值式）。R442 记法「sprintf」以有界 snprintf 族定谳为准。＝接转即销案，零空洞。
- 勘正候选一笔（登记待裁定·不改原文）：e0279「33 读体」节把 0x6f1205d4 记作「Ordinal_403 thunk」＝序号笔误（真值 578 三源同址；#403＝分配族另 thunk·e0053⑧ 域）。
- R441 余项确认：斜体 0x80 运行期／E-0217② FT 旗标静态不可见／E-0226 运行期可达性／E-0294 ④域归属＝裁定维持，静态零可做销案。

## 验证结果（续棒·实际输出）

- 零桥直读复证一笔：thunk 六字节 `ff25c4e5946f`＋IAT [0x6f94e5c4]=0x80000242（＝by-ordinal|578）＝e0134⑦ 既档机械定谳零漂移；Game.dll sha256 门过。
- 纯文档对账零新探针零新摘要零 crates（cargo 门不适用）；全量未跑（多窗口令）。
- 行尾守恒：e0236/台账/tr-glue 三档 BLOBFILE 自落位前一刻 HEAD blob dbe4d73d 纯 LF 增量构造，**显式 --base dbe4d73d**（吸收 R446 刀漏传教训），提交前重 fetch。

## 文件面（续棒）

- 共享档增量（BLOBFILE）：docs/evidence/e0236.md（接转核查注记节）、.zcode/plans/menu-parity-ledger.md（R449 节）、docs/tracks/tr-glue.md（前沿行续棒 R449 置顶·MENU-R448-EV 行降其前·+1 行）。
- 任务记录本文件追续棒节。零新探针/摘要/crates；工作件留 .local/menu-measure-ev/（build_blobs2）不入仓。

# 续棒三节（R451·2026-12-17 同窗续棒三：R446 沿留①②核转消费）

## 目标（续棒令三面）

menu 台账末节沿留现读顺延自取第一件未闭可取件。候选盘点：R447①②＝姊妹窗拟取面互避；**R446①（FUN_6f17fa90 系体级·本窗自留）**＝查库对账即现已闭合 → R446②（多行环序数解名＋拼接语义）＝解名亦在档、余逐行语义细面＝取「核转消费＋空洞小补证」刀形。

## 对账（续棒三）

- fetch 后 HEAD=c0f0e588（AUDIO-TAIL78 轮 78）现读台账末节 R449 → 动手期班中姊妹窗 MENU-R450-EV 先落（b5782779·R447③④ 面＝0x6f325510 带结构＋6f2e67f0 extent 勘正·与本刀零交集）＝按「先落库保号、后到让号」R450→改取 **R451**。R450 沿留⑤列「R446①②原样」＝未消费确认。
- R446① 查库对账＝**查库漏检产物**：fa90 体级全形已由 e0294 FONT-EV8b（R442·我 R446 落沿留时只 grep 到 e0333 邻域站点漏了全词）＋e0331 Q11 闭合＝销案。R446② 序数解名＝e0302 L961（#501/#503 桩表机械定谳）＋e0331 L252（#501 执行级）＋e0279 L982（#503 拼接用法）既档＝解名半件销案；余逐行语义细面＝小补证。
- ListSessions 避让核（前刀已做·menu 域全 idle）＋基准哈希核符。

## 定谳（续棒三·探针 15/15）

1. **fa90 销案＋extent 补钉**：[0x6f17fa90,0x6f17fb37) 167B/50 条·单出口 ret 0x18@0x6f17fb34；族谱＝与 FUN_6f17fda0 序言/两站 6f78a220 逐指令同构（0x6f17f wrapper 族三件统一骨架）；差异＝内层 FUN_6f0cefa0 测宽包装线＋used_w ×0.8f 回读＋eax=fit_chars 直返。
2. **勘正候选两笔（登记待裁定·不改原文）**：(a) e0294 FONT-EV8b 门配对句写反——字节级真值 arg1÷[0x6f97b498]=0.6f（第一站 y 门 edx=&[ebp+8]）/arg2÷[0x6f97b49c]=0.8f（第二站 x 门）；产串体槽序钉（[esp]=0x3dee147b=max_w→fa90 arg1·[esp+4]=高→arg2）⇒ max_w_ui÷0.6·行高÷0.8·与 fcd0/fda0 线槽序相反；数值「0.1453125」按错误配对算出＝存疑。(b) e0331 L173 参数命名序错位。E-0334「h÷0.6·max_w÷0.8」作为布局域约定维持＝fa90 测宽核线门配对相反＝跨 wrapper 族门配对非统一（新发现）；入向 ÷0.6/回程 ×0.8 不互逆＝used_w 域语义未决（不猜测）。
3. **多行环逐行语义闭合**：line0 特支 #501 直拷 arg4 缓冲（len=offsets[1]+1 含断行符）→edi 推进→环 esi=1..min(行数,预算)（≤1 不进环）→行长差分（末行 strlen 分支）→≤0x200 钳+1→#501 行临时提取→#503(arg4, 行临时, arg5 尺寸帽) 拼接→edi+=行长·esi++ 回边；#501/#503 序数解名引用即闭＋直读复证零漂移。

## 验证结果（续棒三·实际输出）

- 探针 evidence/parsers/probe_e0168_r450_residues.py：**15 PASS / 0 FAIL**；--write 双跑＋--check 复跑同哈希 sha256 9b81fc0ce119d0b5fc4ea4238749174611b2d2641e44e47fcaa1786a3dd2075b；摘要 evidence/summaries/e0168-r450-residues.txt 4,367B 纯 LF。自检红两轮 5 笔全自身检查式缺陷（期望桩字节 hex 笔误×2＋转储窗外站查×3〔含 0x6f2a2590 中指令起解错位一笔〕）＝机器读数为准，钉值零改动。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。
- 行尾守恒：e0168/台账/tr-glue 三档 BLOBFILE 自落位前一刻 HEAD blob b5782779 纯 LF 增量构造，**显式 --base b5782779**，提交前重 fetch。

## 文件面（续棒三）

- 新件：evidence/parsers/probe_e0168_r450_residues.py、evidence/summaries/e0168-r450-residues.txt。
- 共享档增量（BLOBFILE）：docs/evidence/e0168.md（核转消费注记节）、.zcode/plans/menu-parity-ledger.md（R451 节）、docs/tracks/tr-glue.md（前沿行续棒三 R451 置顶·MENU-R450-EV 行降其前·+1 行）＋任务记录本节。工作件留 .local/menu-measure-ev/（recon4/build_blobs3）不入仓。

# 续棒四节（R452·2026-12-17 同窗续棒四：R451 沿留①消费＝勘误候选归档裁定窗）

## 目标（续棒令四面）

menu 台账末节沿留现读顺延，自取第一件未闭可取件＝R451 沿留①（两笔勘正候选裁定窗·本刀沿留首选·循 PREFS-CAND13-ADJ-EV R438/MENU-R448-EV R448 先例）。

## 对账（续棒四）

- fetch 后 HEAD=origin/main=8215683f（本窗前刀顶·零新落库）＝台账末节现读 R451＝取号 **R452** 零撞号。
- 查库对账（R448 先例法）：e0294.md FONT-EV8b 节原文未被勘正（候选 (a) 未消费·门配对句/数值句零勘正位命中）＋e0331.md Q11 段原文未被勘正（候选 (b) 未消费·零勘正位节）＝裁定条件成立。
- 裁定复核证据＝R451 探针 probe_e0168_r450_residues.py **--check 在档复跑 15/15 PASS 同哈希 9b81fc0c…075b**（只读零改动）＝字节级证据基座在档零漂移。

## 裁定（续棒四·纯文档裁定零新取证）

- **裁定①成立落档（候选 (a)·e0294 勘正位三处）**：①门配对句写反＝真值 arg1÷[0x6f97b498]=0.6f（第一站 y 门 edx=&[ebp+8]）/arg2÷[0x6f97b49c]=0.8f（第二站 x 门 ecx=&[ebp+0xc]）＝6f78a220 本体门与 fa90 两站槽向联合唯一决定；②产串体调用面槽序句写反＝真值 [esp]=arg1=max_w·[esp+4]=arg2=高＝fa90 arg1=max_w·arg2=高；③数值「0.1453125」更正 0.19375（÷0.6·域语义终证按需）。维持面＝E-0334「h÷0.6·max_w÷0.8」记法作为 fcd0/fda0 布局域约定维持＝fa90 测宽核线门配对相反＝跨 wrapper 族门配对非统一升格裁定。
- **裁定②成立落档（候选 (b)·e0331 勘正位一笔）**：Q11 调用式第 3/4 位命名 `font_h, max_w` 错位＝正确序 `(font, src, max_w, font_h, …)`；「h÷0.6、max_w÷0.8 实参变换同档」句随更正；fit_chars==0 早退等消费语义句维持。

## 验证结果（续棒四·实际输出）

- R451 探针 --check 在档复跑：**15 PASS / 0 FAIL**·同哈希 9b81fc0ce119d0b5fc4ea4238749174611b2d2641e44e47fcaa1786a3dd2075b（只读）。纯文档裁定零新探针零新摘要零 crates（cargo 门不适用）；全量未跑（多窗口令）。
- 行尾守恒：e0294/e0331/台账/tr-glue 四档 BLOBFILE 自落位前一刻 HEAD blob 8215683f 纯 LF 增量构造，**显式 --base 8215683f**，提交前重 fetch。

## 文件面（续棒四）

- 共享档增量（BLOBFILE）：docs/evidence/e0294.md（勘正位节）、docs/evidence/e0331.md（勘正位节）、.zcode/plans/menu-parity-ledger.md（R452 节）、docs/tracks/tr-glue.md（前沿行续棒四 R452 置顶·+1 行）＋任务记录本节。零新探针/摘要/crates；工作件留 .local/menu-measure-ev/（build_blobs4）不入仓。

# 续棒五节（R455·2026-12-17 同窗续棒五：R452 裁定笔部分撤销与更正＋0x3dee147b 语义翻面＋used_w 闭案）

## 目标（续棒令五面）

R452 本刀沿留①（used_w 域语义与不互逆解释·调度令点名首选）。查库复核 E-0334 既档面时发现 R452 裁定②③与 F11 真字节矛盾＝刀形转「裁定笔更正」。

## 对账（续棒五）

- fetch 后 HEAD=8215683f 现读台账末节 R452 → 班中姊妹窗两笔先落（MENU-R453-EV 354b212c＝R450① 面／MENU-R454-EV＝R453② 销案＋两笔候选登记·其沿留④列「R452 后沿留件＝used_w/…＝调度令互避不取」＝姊妹窗令面与本草五令面互补·used_w 归本窗）＝按「先落库保号」R454→改取 **R455**。
- R453 沿留④「R446①②原样」＝陈旧接转（R451 已销案闭）＝台账现态更新。
- 基准哈希核符（Game.dll e04d1716…0c3a）。

## 更正定谳（机械证明链三分辩）

1. **证明链**：①F11 真字节＝uc fa90('ABCDE', h=0.012, max_w=0.03)→容纳 3·used_w(UI)=0x3CDF6B0F（E-0334 摘要 L458 在档）；②读码模型双假设分辩（在档件 fit_model+G+GLYPHS 复跑）＝假设 B（h÷0.6=0.02·max_w÷0.8=0.0375）→容纳 3＝真字节全等／假设 A（R452 裁定·max_w÷0.6=0.05·h÷0.8=0.015）→容纳 5≠3 被否；③F9 锚复现（容纳 2＝摘要 L417 全等）。
2. **更正①**：R452 裁定①「e0294 门配对句写反」改判撤销＝e0294 自身命名系统（arg1=常量槽·arg2=高槽）下「arg1÷0.8·arg2÷0.6」＝max_w÷0.8·h÷0.6 语义正确＝两档 arg 编号系统异构非勘误；R452 落「真值 arg1÷0.6/arg2÷0.8」改以栈槽号口径表述维持。
3. **更正②**：R452 裁定②槽地址句写反维持＋语义翻面＝[esp]=arg1 槽=h=0x3dee147b·[esp+4]=arg2 槽=max_w（F11 容纳数证明：arg1=h/arg2=max_w→预算 0.0375→容纳 3＝真字节；若 arg1=max_w→预算 0.02→容纳 ≤2 与 F9 锚矛盾）。
4. **更正③**：R452 裁定③撤销＋**0x3dee147b=0.11625 语义勘正＝行高（h·UI 域）非 max_w**（对 R442 定谳① 语义标注勘正；真 max_w＝站体 arg2 槽 FUN_6f0999d0 getter 宽度域·getter 全形按需）；「0.19375」更正笔作废；fa90 引擎域 h'=0.19375·max_w'=getter÷0.8。
5. **e0331 勘正位整体撤销**：e0331/e0334 命名序「font_h, max_w」正确维持（F11 真字节＋读码模型双向锁死）；R452 落的候选 (b) 勘正位建立在错误链式前提上＝撤销。
6. **used_w 域语义闭案（R452 沿留①兑现）**：fa90 真链＝max_w(UI)÷0.8→核预算·核内 used_w 同域→×0.8 回 UI＝出入口互逆自洽·「不互逆」疑云销案（R451 疑云＝把 ÷0.6 误安 max_w 所致）；E-0334 L100 记法宣告为全链权威面。
7. **0x3dee147b 语义标注勘正的教训**：链式语义标注（产串 arg1=max_w·沿承 R442 推断）未经 uc 向量交叉验证即落裁定＝F9/F11 向量表在档却未查＝「裁定窗须交叉执行台向量」配方入库。

## 验证结果（续棒五·实际输出）

- 读码模型在档件复跑三分辩（B=3 全等／A=5 被否／F9 锚=2 全等）＝probe_e0334_menu_text_fonts_emu.py fit_model+G+GLYPHS 复跑读数入档；纯档 blob 直读；零新探针零新摘要零 crates（cargo 门不适用）；全量未跑（多窗口令）。
- 行尾守恒：e0294/e0331/台账/tr-glue 四档 BLOBFILE 自落位前一刻 HEAD blob 7eb7bc24 纯 LF 增量构造，**显式 --base 7eb7bc24**，提交前重 fetch。

## 文件面（续棒五）

- 共享档增量（BLOBFILE）：docs/evidence/e0294.md（勘正更正位节）、docs/evidence/e0331.md（勘正位撤销节）、.zcode/plans/menu-parity-ledger.md（R455 节）、docs/tracks/tr-glue.md（前沿行续棒五 R455 置顶·+1 行）＋任务记录本节。e0334.md 零改动（原记法正确＝引证维持）。工作件留 .local/menu-measure-ev/（build_blobs5）不入仓。

# 续跑节（R457·2026-12-17 停轮后续跑：R455 沿留②兑现＋R446④ 销案小补证刀）

## 目标（续跑令面）

R455 后自取未闭件＝R455 沿留②（FUN_6f0999d0 getter 全形·本刀新登记按需·非互避非占用）＋R446④（舍入表值·小件顺带）。勿取＝R456 窗面（姊妹窗勘误候选裁定窗已落）与 R452 后互避区。

## 对账（续跑）

- fetch 后 HEAD=origin/main=3ea36b3d（render R149 先落·零交集）＝台账末节现读 R456（姊妹窗 MENU-R456-EV 勘误候选裁定窗·(α)(β) 裁定落档）＝取号 **R457** 零撞号。
- 查库对账：6f0999d0 读法多面在档（e0224 事实②/槽66 序/未决 b 闭/E-0275/E-0334）＝extent 未记＝小空洞；0x6f9517c0 表值未读（R451 沿留·R446④ 同源）＝小补证刀形。基准哈希核符。

## 补钉定谳（直读两笔）

1. **FUN_6f0999d0 extent 补钉**＝[0x6f0999d0,0x6f0999ed) 29B/12 条·**bare ret 0**（thiscall 无栈清混形）·尾邻 0x6f0999ed 同族 getter；**bare ret 0＝站体预摆链体级互证**＝FUN_6f2efb20 真字节全序（本窗直读）＝`push 0x104/push &[ebp-0x108]/call 6f0999d0（ecx=帧·x87 返回）/push ecx/fstp [esp]（帧高→arg2 槽）/call 6f0999b0（柄→edx）/mov dword [esp],0x3dee147b（arg1 槽）/call 0x6f2a2540`＝站体按产串体四参槽序预摆·getter 不清栈＝四槽完整到达。
2. **站体链语义自洽注记（R455 join）**＝FUN_6f2a2540(ecx=intern 名·edx=柄·栈{arg1=0x3dee147b·arg2=帧高·arg3=&buf=dst·arg4=0x104})＝arg1=max_w UI 预算（R442 维持）·arg2=帧高（6f0999d0·e0224 既档）＝fa90→6f0cefa0（薄壳原样透传无换序·R451 直读）→6f0db5c0＝**max_w 预算随帧高自适应的站体设计面**（max_w 引擎域=帧高÷0.8·行高引擎域=0.11625÷0.6·两线系数归位）＝R452/R455 两代裁定更正链数据流闭合。
3. **R446④ 销案**：cf130 尾段表值直读＝[0x6f9517c0]=0.0·[0x6f9517c8]=2^32＝编译器 cvtdq2pd 无符号 int→double 转换偏置标准形＝行数（非负）恒走 +0.0 路径＝「±舍入修正」措辞降格·语义零影响。

## 验证结果（续跑·实际输出）

- 零桥直读补钉两笔（线性解码至 bare ret＋尾邻字节·双 qword float64 读数）；零新探针零新摘要零 crates（cargo 门不适用）；全量未跑（多窗口令）。
- 行尾守恒：e0224/e0168/台账/tr-glue 四档 BLOBFILE 自落位前一刻 HEAD blob 3ea36b3d 纯 LF 增量构造，**显式 --base 3ea36b3d**，提交前重 fetch。

## 文件面（续跑）

- 共享档增量（BLOBFILE）：docs/evidence/e0224.md（增补节）、docs/evidence/e0168.md（增补注记）、.zcode/plans/menu-parity-ledger.md（R457 节）、docs/tracks/tr-glue.md（前沿行续跑 R457 置顶·MENU-R456-EV 行降其前·+1 行）＋任务记录本节。工作件留 .local/menu-measure-ev/（build_blobs6）不入仓。

# 续棒六节（R459·2026-12-17 续棒六：R457 沿留④销案＝6f0999d0 own-body 全形＋站体两槽销案）

## 目标（续棒令六面）

R457 本刀沿留余项首选＝6f0999d0 站体形式 (buf,0x104) 槽消费语义。勿取＝R458 沿留件（姊妹窗 MENU-R458 窗·其沿留④列「6f0999d0 getter 全形原样」未取＝非占用确认）。

## 对账（续棒六）

- fetch 后 HEAD=origin/main=18414ab4（姊妹窗 MENU-R458-EV R458 先落·R445② 剩余面＝d8780 八 caller 逐站五栈参实参表·与本刀零交集）＝台账末节现读 R458＝取号 **R459** 零撞号。基准哈希核符。

## 定谳（own-body 全形·真字节 12 条）

- [0x6f0999d0,0x6f0999ed) 29B/12 条·bare ret 0：帧+0x34 字号 float 门（comiss 0）→jbe 父链支（[ecx+0x30] 柄→call 6f17fb40 +0x1b0/DAT_6fbbd358）→fld [ebp-4] x87 直取；e0224 事实②/槽66 序既档读法逐站零漂移。**体级零栈参读站**（唯一栈访问＝自身 [ebp-4] 局部）。
- **销案（R457 沿留④）**：站体 (buf,0x104) 两槽对 6f0999d0 不可见＝纯为 FUN_6f2a2540 预摆的 arg3(dst)/arg4(cap)·R457 预摆链读法成立。连带 e0340 站体转录「FUN_6f0999d0(0x104)」＝Ghidra 站体渲染伪影注记（R448 候选① 同族第三例·消费窗以真字节为准·e0340 原文不改）。

## 验证结果（续棒六·实际输出）

- 零桥直读一笔（own-body 29B 线性解码全 12 条＋父链支 0x6f0999ed 段复钉·尾邻字节核）；零新探针零新摘要零 crates（cargo 门不适用）；全量未跑（多窗口令）。
- 行尾守恒：e0224/台账/tr-glue 三档 BLOBFILE 自落位前一刻 HEAD blob 18414ab4 纯 LF 增量构造，**显式 --base 18414ab4**，提交前重 fetch。

## 文件面（续棒六）

- 共享档增量（BLOBFILE）：docs/evidence/e0224.md（增补注记）、.zcode/plans/menu-parity-ledger.md（R459 节）、docs/tracks/tr-glue.md（前沿行续棒六 R459 置顶·MENU-R458-EV 行降其前·+1 行）＋任务记录本节。零新探针/摘要/crates；工作件留 .local/menu-measure-ev/（build_blobs7）不入仓。

# 续棒七节（R462·2026-12-17 调度裁定指派：R447① 六查表原语体级闭合＋R447⑤ 现态核转）

## 目标（调度指派令面）

R447①（六查表原语 6f022250/022160/332f60/332a80/327020/322c30 体级＝注册表域按需）＋R447⑤（接转清单现态核转）。勿取＝R450②③④（姊妹窗已闭 ae2f6f11/后续笔）·R458/R459/R461 已闭面·三台账与 DotA 酒馆域。

## 对账（续棒七）

- fetch 后 HEAD=e65428c6（卷入恢复笔）现读台账末节 R461（姊妹窗 MENU-R461-EV＝调度裁定 R450②③④ 归其窗三件闭合·沿留⑤列「R447① 原样」＝指派本窗吻合）＝取号 **R462**；动手期 render/battle/audio 域数笔先落（顶 def7217b·与本刀四档零交集·台账末节仍 R461）。
- 查库对账＝**引用即闭两件**：FUN_6f332a80 全式（e0134 全式＋e0147「RET 0x4 三出口」汇编钉既档）＋FUN_6f332f60（e0134「≡332a80 字节级同体克隆·callers=[0x6f326230] 唯一」）；e0134 L43 已载 022250/022160「两子域序查＋6f6d5df0/6f6d0c80 薄壳链」＝空洞＝四体 extent/own-body 全形＋332 双体 extent/三出口站址/caller 站级表。基准哈希核符。

## 定谳（探针 16/16）

1. **332a80 extent 补钉**＝[0x6f332a80,0x6f332af3) 115B/50 条·三出口全 ret 4 {空表早退 0x6f332a90/miss 0x6f332ae7/命中 0x6f332af0}；全式站级逐站对合零漂移；caller 7 站 {0x6f324161/187/1e9∈FUN_6f324120 带·0x6f324b22/b48/b79∈FUN_6f324ad0·0x6f325629∈Default 查名微体}＝e0134 五查询点读法以本站级表为准。
2. **332f60 extent 补钉＋克隆精化**＝[0x6f332f60,0x6f332fd3) 115B/50 条三出口同构；byte diff vs 332a80＝4 字节全为两处 call rel32 重定位＝「字节级同体」读法精化＝逐指令同构克隆（非同字节）；caller 恰 1 站 0x6f326236。
3. **022250/022160 extent 补钉＋单域勘正候选**：022250 38B/16 条 ret 8＝优先域命中谓词体（[esi+4] 子域·6f6d5df0→eax=1）；022160 52B/26 条 ret 0xc＝优先域取值体（6f6d5df0→6f6d0c80）——**勘正候选（登记待裁定）**＝e0134「this+4/this+8 两子域序查」两体真字节各仅 [esi+4]（this+8 体内不可见·回退由调用方序实现）；caller 18 站/2 站。
4. **327020/322c30 own-body 新钉（同构孪生）**：327020 118B/50 条 bare ret＝平键查表惰建体（6f17a710 哈希→全局三元组 {掩码 0x6fbe6138·桶基 0x6fbe6130·宿主 0x6fbe6114}→桶走查→miss 惰建 6f32d970→节点 {+4 键·+0x18 值}→vt[0]→eax=节点·caller 117 站）；322c30 118B/50 条＝scriptName 查表惰建孪生（{0x6fbe6160/0x6fbe6158/0x6fbe613c·6f32d330}·caller 124 站）；byte diff 7 字节全为重定位＋全局三元组差。
5. **R447⑤ 现态核转销案**＝R444②③④⑤/R445①②/R446①②③④ 逐项现态（R446①②＝R451 销案·R446④＝R457 销案·R444②＝R446 闭·R444③＝R447 定谳①②闭·R444④ Storm 路线排除·R445① 运行期·R446③ 域窗）＝清单全清·余项全属域窗/互避区/运行期。

## 验证结果（续棒七·实际输出）

- 探针 evidence/parsers/probe_e0294_reglookup_r462.py：**16 PASS / 0 FAIL**；--write 双跑＋--check 复跑同哈希 sha256 05f6a105240851c429ff12a064cc2f412c5cba56a8ed38b3ce8ab622223a58f6；摘要 evidence/summaries/e0294-reglookup-r462.txt 3,319B 纯 LF。自检红一轮 1 笔＝裸 ret tx_map 渲染尾空格（R450 同坑第四犯）＝机器读数为准，钉值零改动。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。
- 行尾守恒：e0294/e0168/台账/tr-glue 四档 BLOBFILE 自落位前一刻 HEAD blob（提交时现顶）纯 LF 增量构造，显式 --base，提交前重 fetch。

## 文件面（续棒七）

- 新件：evidence/parsers/probe_e0294_reglookup_r462.py、evidence/summaries/e0294-reglookup-r462.txt。
- 共享档增量（BLOBFILE）：docs/evidence/e0294.md（增补节）、docs/evidence/e0168.md（增补注记）、.zcode/plans/menu-parity-ledger.md（R462 节）、docs/tracks/tr-glue.md（前沿行续棒七 R462 置顶·MENU-R461-EV 行降其前·+1 行）＋任务记录本节。工作件留 .local/menu-measure-ev/（build_blobs8）不入仓。

# 续跑二节（R463·2026-12-17 停轮后续跑：R462 沿留④兑现＝五 callee own-body＋全局三元组普查）

## 目标（续跑令面）

R462 后自取未闭件＝R462 沿留④首选（五 callee own-body＋全局三元组普查·本刀新登记按需·非互避非占用）。勿取＝R461 窗面、互避区、三台账与 DotA 酒馆域。

## 对账（续跑二）

- fetch 后 HEAD=origin/main=2a2af67c（本窗前刀 R462 顶）＝班中 render R153/续棒十等笔先落（render 域零交集）＝台账末节现读 R462＝取号 **R463** 零撞号。
- 查库对账＝五 callee 既档读数（6f17a710＝e0258「HASHKEY_4CC::Hash」uc 5 组实证点名＋e0257 L598/602「哈希核体级＝沿留」；6f32d970/6f32d330＝e0257 调用面既档；6f6d5df0/6f6d0c80＝e0134「6f18b190 薄壳」既档）＝空洞＝五体 own-body extent/全形＋六址普查。基准哈希核符。

## 补钉定谳（探针 14/14）

1. **6f17a710 哈希核 own-body**＝[0x6f17a710,0x6f17a75d) 77B/31 条·bare ret 0·ecx=键指针（解引首 dword）＝查表差分哈希（初值 0x7fed7fed/0xeeeeeeee·表 0x6f964420 256 项 [高4位]−[低4位]·每字节环 xor/移位/lea [esi+3]）→eax=esi＝**Game.dll 本地哈希核·与 332a80 线 Storm!#590 双哈希并存（族谱发现）**；E-0257 沿留①后半/未决⑧「哈希核体级」本刀核转闭合（e0257 原文不改）。
2. **薄壳对**：6f6d5df0 29B/12 条 ret 8＝edx=[ebp+8]/ecx=[ecx+4] 换参/call 6f18b190/**布尔化三站 neg/sbb/neg**；6f6d0c80 24B/9 条 ret 0xc＝同换参/call 6f18b190·eax 直返。
3. **GetOrAdd 核孪生**：6f32d970 [0x6f32d970,0x6f32da0c) 156B/64 条 ret 0xc＝空表门（→扩容器 6f32a250）→溢出保障器（6f330850）→桶走查（edi*12）→GetOrAdd 虚调 call [edx+4]→失败回退宿主头框→头插法链重挂五站族→eax=节点；6f32d330＝逐指令同构孪生（扩容器 6f329d10/保障器 6f330070·byte diff 三字节全为两处 rel32）＝**E-0157「GetOrAdd 核族」对合候选**（五件既档族外两实例）。
4. **全局三元组六址普查＝静态写站零**：平键域 [0x6fbe6114]=6 refs（CRT 初始化带 2/0x6f322 带 1/327020 imm32/.rdata 邻区 2）·[0x6fbe6130]/[0x6fbe6138] 各恰 1 ref（327020 读）；scriptName 域 [0x6fbe613c]=6 refs·[0x6fbe6158]/[0x6fbe6160] 各恰 1 ref（322c30 读）＝桶基/掩码/宿主＝运行期初始化域（静态无写方负证·E-0220 同形）＝「运行期填充谱」静态面销案。

## 验证结果（续跑二·实际输出）

- 探针 evidence/parsers/probe_e0294_reglookup_callees_r463.py：**14 PASS / 0 FAIL**；--write 双跑＋--check 复跑同哈希 sha256 5091dfbbbb79be9c64fdca8df80a594b5d724fd90a7a4e8b410a740d14dfa3f6；摘要 evidence/summaries/e0294-reglookup-callees-r463.txt 3,206B 纯 LF。自检红一轮 1 笔＝孪生 diff 期望表错写（26,27,84,85→真值 16,31,32）＝机器读数为准，钉值零改动。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。
- 行尾守恒：e0294/e0168/台账/tr-glue 四档 BLOBFILE 自落位前一刻 HEAD blob（提交时现顶）纯 LF 增量构造，显式 --base，提交前重 fetch。

## 文件面（续跑二）

- 新件：evidence/parsers/probe_e0294_reglookup_callees_r463.py、evidence/summaries/e0294-reglookup-callees-r463.txt。
- 共享档增量（BLOBFILE）：docs/evidence/e0294.md（增补节）、docs/evidence/e0168.md（增补注记）、.zcode/plans/menu-parity-ledger.md（R463 节）、docs/tracks/tr-glue.md（前沿行续跑二 R463 置顶·续棒七 R462 行降其前·+1 行）＋任务记录本节。工作件留 .local/menu-measure-ev/（build_blobs9）不入仓。

# 续棒七节（R464·2026-12-17 续棒七：R447②＋R442③ 合并办＝两查名函数 caller 全谱逐宿主域归属）

## 目标（续棒令面）

互避解除后自取＝R447②（324ad0 224 站逐宿主域归属）＋R442③（6f0a62a0 85 站全谱域窗）合并办。勿取＝R461 窗面、互避区、三台账与 DotA 酒馆域。

## 对账（续棒七）

- fetch 后 HEAD=origin/main=d93f5625（RENDER-SKIRT 追收官裁定节·零交集）＝台账真身末节现读双 R463（姊妹窗 MENU-R463-EV 对账核转窗 b8cf8c48 先落保号＋本窗续跑二 26d838d3 后落＝**撞号事实在档**·本刀取号 **R464** 零撞号）。
- 面路由＝调度令明示互避解除可自取（R450②③⑤＋R447②）；姊妹窗 R463-EV 沿留④列「R462①②③④原样」＝未取确认。
- 基准哈希核符（Game.dll e04d1716…0c3a 探针 S0 门）。

## 定谳（探针 11/11）

1. **324ad0 229 站逐宿主（R447② 闭合）**＝E8 224＋E9 5（种族尾跳块既档）＝宿主回溯 **107 宿主**＋NONE 15 站＝229 站全覆盖；域带＝glue/菜单屏带（0x6f20..0x6f2f）46 宿主＋音频/资产带（0x6f31..0x6f3c）56 宿主＋尾带 5 宿主；既档 join＝e0124 五名全命中（FUN_6f33b540/CGlueMgr 尾 FUN_6f2e50d0〔站 0x6f2e50f9 尾调 NONE 形〕/FUN_6f2c2d10/FUN_6f2e6520）＋e0340 站体面（FUN_6f2b52a0 8 站/FUN_6f2e67f0 3 站/FUN_6f2efb20 2 站）全 join。
2. **6f0a62a0 85 站逐宿主（R442③ 闭合）**＝E8 85＋E9 0＝38 宿主＋NONE 3 站；域带＝CTextFrame 带（0x6f0932b0）＋glue 屏带（FUN_6f294610 7 站/FUN_6f2e7180 6 站/FUN_6f2e9b90 6 站/FUN_6f2efb20 5 站/FUN_6f2e9e70 5 站 等）＋对局带（0x6f37f380/0x6f39ca70/0x6f39ed80/0x6f3bf490/0x6f3c1f10）。
3. **NONE 站 18 站**＝打包区裸尾调（机器反汇编线性解码无 55 8B EC 可达序言＝宿主不猜）＝零桥回溯上限如实登记·逐站反汇编向上文段归属＝按需沿留。

## 验证结果（续棒七·实际输出）

- 探针 evidence/parsers/probe_e0294_hostmap_r464.py：**11 PASS / 0 FAIL**；--write 双跑＋--check 复跑同哈希 sha256 7fc157f615fcd7b108aa4bc8d716ae8f3222b4edb8920464c064c2d588b09288；摘要 evidence/summaries/e0294-hostmap-r464.txt 2,883B 纯 LF。自检红一轮 2 笔＝NONE 清单排序期望错写＋域带计数阈值手猜（真值 glue=46/audio=56/tail=5）＝机器读数为准，钉值零改动。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。
- 行尾守恒：e0294/台账/tr-glue 三档 BLOBFILE 自落位前一刻 HEAD blob（提交时现顶）纯 LF 增量构造，显式 --base，提交前重 fetch。

## 文件面（续棒七）

- 新件：evidence/parsers/probe_e0294_hostmap_r464.py、evidence/summaries/e0294-hostmap-r464.txt。
- 共享档增量（BLOBFILE）：docs/evidence/e0294.md（增补节）、.zcode/plans/menu-parity-ledger.md（R464 节）、docs/tracks/tr-glue.md（前沿行续棒七 R464 置顶·+1 行）＋任务记录本节。工作件留 .local/menu-measure-ev/（build_blobs10）不入仓。

# 末次续棒节（R465·2026-12-17 末次续棒：R464 沿留①自判不成刀＋menu 台账沿留盘清声明）

## 目标（末次续棒令面）

R464 沿留①（18 NONE 站逐站裸体归属界定·本刀沿留①）本窗自判是否成刀；若判零可做＝零行为对账核转收班（落 R465 对账节）·如实写明沿留盘清。

## 自判（不成刀·按需维持）

18 NONE 站裸体归属界定器需「跳表目标回查＋int3 run 端点修正」两级界定（打包区无 cc 垫密集流·单轮额度内不可稳交付；R450 打包区五件套既档＝无序言裸体形态在档佐证）＝本窗自判不成刀·按需维持原样（宿主不猜红线不变·R464 探针 NONE 清单/域带分布维持权威面）。

## 沿留盘清声明（menu 台账本线静态自取面竭）

R465 起 menu 台账沿留＝①18 NONE 站逐站裸体归属＝按需维持（本刀自判）②宿主逐个业务名＝音频/资产域窗按需③R461①②③④＋R450②③⑤＋R447② 互避区＋R445①＋R446③ 原样＝**menu 台账本线静态自取面竭**（余项全属域窗/互避区/运行期他机/按需）＝本线就此盘清。

**本线十刀总账（R446-R464·本窗）**＝R446 测宽域两体级＋R449 E-0236 接转销案＋R451 fa90/多行环核转＋R452 勘误候选裁定＋R455 裁定笔更正＋R457 小补证＋R460 撞车让号销案＋R462 六查表原语体级（调度指派）＋R463 五 callee own-body＋R464 两查名函数逐宿主域归属（合并办）＝全程零 War3.exe/attach/视觉判读/unicorn 新跑·零 REA job·零 crates。

## 验证结果（末次续棒·实际输出）

纯档 blob 直读对账＝零新探针零新摘要零 crates（cargo 门不适用）；全量未跑（多窗口令）。
行尾守恒：台账/tr-glue 两档 BLOBFILE 自落位前一刻 HEAD blob（提交时现顶）纯 LF 增量构造，显式 --base，提交前重 fetch。

## 文件面（末次续棒）

共享档增量（BLOBFILE）：.zcode/plans/menu-parity-ledger.md（R465 节）、docs/tracks/tr-glue.md（前沿行末次续棒 R465 置顶·+1 行）＋任务记录本节。工作件留 .local/menu-measure-ev/（build_blobs11）不入仓。

# 续棒六节改号更正（R459→R460·撞车调和）

- **撞车**：本刀初拟号 R459·动手前姊妹窗 MENU-R459-EV 同号先落（23bfb593·对账核转窗＝零可取件裁定＋六代沿留全盘＋死锁区清单交调度·动 e0294/台账/tr-glue）＝按「先落库保号」改取 **R460**。
- **归属调和**：姊妹窗 R459 沿留④主张「6f0999d0 消费语义＝姊妹窗自留」·与调度令（R458 后基点·明示「R457 本刀沿留余项为首选＝本窗续做」）冲突＝按后发调度令路由本窗兑现；本刀销案笔纯增零覆盖（姊妹窗未做此件·其零可取件裁定基于纯档对账未含本件直读）·台账 R460 节如实注记撞车调和。
- 刀面不变：own-body 全形（29B/12 条·零栈参读站）＝站体两槽销案＋e0340 渲染伪影注记；基点＝23bfb593。
