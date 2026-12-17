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
