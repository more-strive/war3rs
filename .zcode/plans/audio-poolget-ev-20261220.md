# AUDIO-POOLGET-EV（audio 台账轮 102·取证窗）任务记录

## 目标

调度续棒令：续做 audio 台账沿留「pool_get 0x6f1e43xx/0x6f2152xx 族体级逐池变体」（E-0291 域·纯取证零码·零桥 capstone＋PE 直读·零新 REA job）。令面名「轮 100 节沿留移交③」系调度快照陈旧——**台账现读该面＝轮 99 节沿留③**（现文为准），轮 100 节当时缺节（见下）。沿留①形 D 桩已由 AUDIO-STUBUP-EV 承接勿取；②④非本面。

## 开工对账（2026-12-20）

- 开工 fetch：HEAD==origin/main==8b09ebdaa；**班中基点前移四笔** {e7bd7ebb7（BATTLE-READYCALLEE-EV battle R600）/faff7b13d（RENDER-CX6B0-EV 第二道对账注记）/9c9a26694（MENU-FRONTGATE2-EV menu R532）/AUDIO-STUBUP-EV（audio 轮 101·注记三十六）}＝落库前现读终基重建 blob·显式 --base。
- **撞号让号**：调度预警成真——AUDIO-STUBUP-EV 先落库占**轮 101＋取证注记三十六**（先落库保号先例）→ 本窗取**轮 102＋注记三十七**。
- **上刀缺陷披露与补录**：本会话前身写码窗（AUDIO-SILENCECAS-W·6fffac293）取轮 100 但**漏记台账节**（其检索锚「台账轮 100 节」当时悬空；STUBUP 轮 101 节「零占用如实注记不代补」如实）。本窗为节主续棒窗＝**补录轮 100 节**（插轮 101 节前 chronological 位·内容按 6fffac293 提交消息/任务记录复写＋补录注记）。
- 避让四窗现态：READYCALLEE/CX6B0/FRONTGATE 已落库收班；STUBUP 已落库收班＝零在途交集。
- 件名谱 poolget（parsers/summaries/plans）ls-files 零占用；sentinel clean；盘面他窗在途件（sdbhost20 两 M/audio-hitcc M/render-sdbhost20 M/q2sub ??）零触碰零卷入。
- Game.dll sha256 `e04d1716…0c3a` 动前实跑一致。

## 证据 ID 与资源/REA 依赖（消费面·零新 REA job）

- **E-0291**：轮 99 节（pool_get 目标谱「各 1 桩」＋沿留③挂号）＋取证注记十六/十八（轮 99 框架）＋取证注记十四（R243·E-0071 池原语四体深层：alloc 0x6f04d150 156B/66/d1f0 0x6f04d1f0 21B/9/d0f0 0x6f04d0f0 81B/31）＋轮 101 STUBUP 注记三十六（alloc shape 复钉 sha `88aed99e…d0a4`）。
- **E-0211 join**：`evidence/summaries/e0211-boolexpr-static.txt` S2（CBooleanAnd.gen vt 槽 {6f1e1000, 6f1df380, 6f1db230}·slot0=`push 0; call 0x6f1e4360; lea ecx,[eax+4]; call 0x6f1e1070; ret`·名串 0x6fb83060）。
- e0223ev93（d1f0 (0,0) 双零槽同型）＋轮 96/99 复合桩 census 判据。
- 探针框架复用：`probe_audio_pooldeep_ev.py`←`probe_audio_regchain2_ev.py`（load_pe/IDX8/IDX9/walk/body_facts/win3/pval 零手抄）。

## 机械转录五面（探针 28/28·全 live 普查）

1. **getter 族定谳**：复合桩 census live 复算＝`call pool_get` 目标 **1074 件各恰 1 复合桩**（轮 99「各 1 桩」join·族界 [0x6f0219e0, 0x6f668d90]）；**单形 6B/2 条 ret_cc10＝`mov eax, <池柄全局>; ret`（B8 imm32+C3）零异形·sha 1074 全异＝「逐池变体」＝imm32 实参差**。
2. **池柄全局谱**：1074 全唯一·全落 .data·带谱 {0x6fbe 带 1066/0x6fbf 带 7/0x6fbb805c 1}·界 [0x6fbb805c, 0x6fbf18ec]；getter 体带 26 带（0x6f4b 136/0x6f5c 135/0x6f57 121/0x6f53 109/0x6f61 107/0x6f3f 94/0x6f4f 98 等·散布类域旁＝非单一桩 farm）。
3. **getter↔RTTI 名池一一映射 1074/1074**（每桩 TAG 串 cstr==本池名·e0211 S2 join：0x6f1e4360←'.?AVCBooleanAnd@@'·cstr(0x6fb83060) live 复核）。
4. **每池恰三站形谱（caller 面新证·轮 99 只普查复合桩形）**：E8 caller 直方图 **{3: 1074}**·E9 恰 0＝3222 站全 resolving＝每池 {d0f0 复合排水站 1074｜d1f0 排水站 1074〔站前窗 `push 0; push 0; push esi` 1074 全族同形＝e0223ev93 双零槽全族机读 join〕｜第三站 {**0x6f04d150 名串分配形 890**＝`call getter; push -2; push <本池 RTTI 名串>; push 0; lea ecx,[eax+4]; call 0x6f04d150`＝名串 cstr==本池 tag 名 **890/890 mismatch 0**／类 ctor 形 184＝ctor 184 全互异〔CBooleanAnd→0x6f1e1070＝e0211 S2 同体〕}}＝每池组合 {d0f0|d1f0|other: 890 池·ctor|d0f0|d1f0: 184 池}。
5. **e0211 三槽 extent join 机械全闭**：0x6f1e4360（柄 0x6fbe4438）三站 {0x6f1db239/0x6f1df395/0x6f1e1002} 全落 e0211 S2 三体 extent〔体形 {0x6f1db230 23B/7 ret_cc9/0x6f1df380 39B/17 ret_cc9/0x6f1e1000 16B/5 ret_true_pad} live 核〕＋slot0 站 after＝lea; call 0x6f1e1070; ret＝e0211 quote 构造体同址。

## 验证结果

- 探针 `evidence/parsers/probe_audio_poolget_ev.py` **28/28 SELF-CHECK ALL PASS**＝--write 双跑（WRITE-NEW→REWRITE-SAME）＋--check 复跑同哈希 sha256 `d1d780e1b7e52ce34ec8f87fb7f2b9b2bbe7674c8036cc38f395c6210a6bd633`（摘要 `evidence/summaries/e0291-poolget-ev.txt` 3591B 纯 LF 13 行；探针 sha256 `813e5f5ec757fe9691ce4e55256fc0d9bd04534691bcb1200e5016d6a97234b2` 232939B）。
- PIN=builder `.local/audio-poolget-r101/{recon1-5→facts×5→gen_probe}` 自 Game.dll 机械读数注入零手抄；期望值零取自实现输出。
- 生成期自检红如实两笔全检查侧（①sys.path 次序＝ModuleNotFoundError②S8 窗参＝stop_call 截断漏 ret·plain run 28/27 抓出）；--write 分支 FAILS 时 run() 内 fail-fast sys.exit 先于摘要写出＝空输出系轮 99 模板既有语义非新坑；机器读数为准零钉值改动。
- 全量未跑（多窗口令）。零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台；crates/ 零触碰。

## 未决项/沿留（轮 103 起·按需）

- ①d1f0/0x6f04d150 own-body 深层＝E-0071 池域窗承原样（注记十四 R243 深层＋轮 101 shape 复钉既档）；②池柄全局 1074 写方（池对象注册链·注记十八② 邻域·按需）；③复合桩宿主 1074 体级（构造/生成体域·按需）；④轮 99 沿留②④（flavor 行号源码级/tag==0 站归判）＋轮 101 沿留①②③承原样。

## 账目

- docs/evidence/e0291.md（取证注记三十七·纯 LF 尾追加·BLOBFILE 自 HEAD blob·显式 --base）
- .zcode/plans/audio-asset-ledger.md（**轮 100 补录节**插轮 101 节前＋轮 102 节尾追加·同款）
- docs/tracks/tr-audio.md（前沿行轮 101→轮 102 1:1 锚替换·行数守恒）
- docs/EVIDENCE.md（E-0291 行增补列瘦身「Q2LEASE 四件（R244）」删＝承载＝取证注记十五（R244）节头在档机械核＋尾 token「；poolget 族三站谱（轮 102）」＝格 155→158≤160·段全≤50·CR 397 守恒·恰一行差恰一格差）
- evidence/parsers/probe_audio_poolget_ev.py＋evidence/summaries/e0291-poolget-ev.txt 两新件（PATH=blobfile 等号形）
- 任务记录本档（工作树形）＝crates/ 零触碰＝工作件留 .local/audio-poolget-r101/ 不入仓
