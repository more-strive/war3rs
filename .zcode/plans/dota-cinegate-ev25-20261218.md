# DOTA-CINEGATE-EV25 任务记录（2026-12-18·续棒第五刀）

## 目标
续棒令取 R504 沿留⑤＝新见 callee 五体拼刀（先取 1–3 件小体）。fetch 后台账末节现读 **R504**＝初取 R505＝构造期班中他窗 EV20 续棒四先落库 **R505**（a13bd899＝闭 R504 沿留② FUN_6f2edd80 182 行全转录·其令明注本面「沿留⑤ EV24 续棒在办」＝点名保留·增补二十七被占）＝让号改取 **R506**·增补二十八（先落库保号、后到让号）＝重 fetch 后 HEAD=origin/main=a13bd899＝取 R506 零撞号。其注记六档引勘正（FRAME_FETCH 实档 e0233 族·e0281 无此名）已随引本刀探针。刀名谱顺延 EV25。两形查库＋extent-bracket 核查＝五 callee extent 全部零既钉（真洞成立）；件名空间核查 ev25 零冲突。

## 拼刀成员（三小体）与余件
- **本刀三件**＝FUN_6f2e9190（26B→真 76B/32）＋FUN_6f2e91e0（52B→真 239B/76·相邻对）＋FUN_6f3a7920（49B/18·尾 cc 干净）。
- **余件沿留**＝FUN_6f7e3710（151B/47·尾 jmp dword ptr [eax*4+0x6f7e3884] 跳表派发·身份富既档＝JASS native 注册原语 e0213/e0250「E-0172 注册同构」）＋FUN_6f66a710（51B/20·首 ret 后续体疑假界·需线性可达验证·e0336 标签表线性扫既档语义）＝另批。

## 证据 ID 与依赖
- 闭合：R504 沿留⑤（EV20 续棒三刀）→本刀 R505（余二件沿留承⑤）。
- 既档 join：R504 增补二十六（FUN_6f2c6b00 帧推进链 census·五 callee 新见点名）、e0281 事实域（FRAME_FETCH 标签本世系 e0328 ev3/ev4/ev5 既档）、e0279（0x6f2e91e0 caller 列表 0x 形）、e0297（FUN_6f2edd80 ZFog）、e0333（FUN_6f3afc70 重放链＋FUN_6f3a7920 现动画语义）、e0334（"%s%d" 串 0x6f986290）、e0008 摘要（"Scene" 串 0x6f97bbf8）、e0124（FUN_6f04f1a0）、e0287（FUN_6f1205d4）、E-0169（FUN_6f771125 cookie 校验·经 e0328 既档引用）。
- 零桥取证：capstone＋PE 直读（Game.dll sha256 e04d1716…0c3a 探针 S0 门）；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 实现范围（纯取证零码）
- **FUN_6f2e9190**＝[0x6f2e9190,0x6f2e91dc) 76B/32 ret 4＝**首 ret 假界勘正**（jb 0x6f2e91aa 越早退块入续体·侦察 26B→真 76B·续体 50B）＝帧记录取用链：索引门 [esi+0x1c4]→FUN_6f0a3300（FRAME_FETCH）→FUN_6f185810(frame,idx)→零门→FUN_6f0a2570(this,rec)＋FUN_6f04f1a0(rec)→返 1（败返 0）。
- **FUN_6f2e91e0**＝[0x6f2e91e0,0x6f2e92cf) 239B/76 ret 4＝同形假界勘正＋cookie 0x6fb6a774＋sub esp 0x20c＋**三出口 FUN_6f771125**＝Scene%d 惰性装载器：索引门→[esi+0x1d8] 零门→FUN_6f1205d4(buf,0x104,"%s%d","Scene",idx)（**格式串实读 0x6f986290="%s%d"/0x6f97bbf8="Scene"**）→FUN_6f02a420([esi+0x1d8] 对象,buf,0x104,0)→零/空门→FUN_6f2ee650(this,0)→FUN_6f339670(buf,0,0,0xf,0xf,0x400,0)→**[esi+0x1d4]=handle 缓存写**→FUN_6f33ba00(handle)→返 1。
- **FUN_6f3a7920**＝[0x6f3a7920,0x6f3a7951) 49B/18 裸 ret＝现动画 id getter（e0333 既档语义字节级坐实）：FUN_6f0a3300(this,1,0)→FUN_6f185aa0(frame,&[ebp-4])（种子 0xa）→cmove 败回 4→返 id。
- caller 谱＝FUN_6f2e9190 E8 恰 1 {0x6f2c6b50∈FUN_6f2c6b00}·FUN_6f2e91e0 E8 恰 2 {0x6f2c6b24∈FUN_6f2c6b00/0x6f2edfb6∈FUN_6f2edd80}·FUN_6f3a7920 E8 恰 3 {0x6f3aef5a∈FUN_6f3aeeb0 新钉/0x6f3afc98∈FUN_6f3afc70/0x6f3b5d1e∈FUN_6f3b5ca0}·E9/imm32 三体恰 0。
- 账目＝e0328.md 增补二十八节＋台账 R506 节＋tr-battle.md 前沿行 R506 置顶＋探针/摘要两新件＋本任务记录；EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰零卷入。

## 未决项（沿留移交 R507 起）
①FUN_6f7e3710 own-body 逐句（151B/47·跳表派发尾 [eax*4+0x6f7e3884]·JASS native 注册原语身份 e0213/e0250 既档）＝按需②FUN_6f66a710 own-body 逐句（51B/20·多 ret 疑假界需线性可达验证·e0336 标签线性扫既档语义）＝按需③FUN_6f2e9190 续体新 callee（FUN_6f185810/FUN_6f0a2570/FUN_6f04f1a0）与 FUN_6f2e91e0 链新 callee（FUN_6f2ee650/FUN_6f339670/FUN_6f33ba00）extent 面归各既档域窗＝按需④R505 沿留①②③④承原样⑤R504 沿留①②③④承原样。

## 验证结果
探针 `evidence/parsers/probe_e0328_cinegate_ev25.py` **105 PASS / 0 FAIL**（S0＋E1 真 extent/假界勘正/SEQ 22＋E2 真 extent/SEQ 30/cookie 三出口/格式串实读＋E3 extent/SEQ 14/尾 cc＋E4 caller 三通道/域归属/宿主回扫＋J1 十四断言九档既档 join）＝`--write` 双跑＋`--check` 复跑 EXIT=0＝摘要 sha256 `3281a1f3819dad8a712a248cd224de45e1aa0cd2fcc8183a265affb2da97967d`（2525B 纯 LF）＝自检红五笔均自身面（假界位置断言构造错改尺寸差断言／裸 ret 尾空格坑三度／R504 移交串「注册器」插词／FRAME_FETCH 标签在 e0328 本世系节非 e0281／Scene 串在 e0008 摘要件非 e0008.md＝原文/机器读数为准钉值修正）。纯取证零 crates（cargo 门不适用）；**全量未跑（多窗口令）**。
