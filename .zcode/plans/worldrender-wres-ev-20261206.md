# WRES-EV 窗任务记录（2026-12-06，第十二批·补位十一）

## 目标

纯取证窗（零 crates 行为码／零 REA job／零 War3.exe 启动·attach）：收三份世界渲染证据档旧账——Q1 E-0254 未决①–⑥（相机链）、Q2 E-0254 未决④（域 8/9 偏好键名）、Q3 E-0298 未决④（wpm 装载时序）、Q4 E-0305 未决②③（BLP JPEG 路 alpha 消费门／±1 LSB）＋未决④取帧配方（只写不执行）。

## 证据 ID 与依赖

- 主档：docs/evidence/e0254.md／e0298.md／e0305.md（文末各追加「增补（WRES-EV 取证窗，2026-12-06）」节；既有事实与消费注记零改动）。
- 上游只引不重取：E-0249／E-0252／E-0268（面①槽表/面③相机矩阵链）、E-0213（相机管理器/0x8026a）、E-0212、E-0235（事实⑬ IJL）、E-0045/E-0046/E-0051/E-0057（BLP 链）、E-0112（LUT 命名）、E-0321③（配置单例）、E-0264 UPRES-EV 增补（FUN_6f02a2f0 三实参读法）、E-0095（Profile）。
- 本班预期不占新 E-ID（全为既有面收窄＋勘误，无新面）——未占 E-0337。

## 方法与工具

- 零桥：evidence/parsers/zero_disasm_func.py／zero_disasm_site.py／zero_disasm_cs.py＋自构 .local/wres-scan2.py（**节表驱动全 .text 0x94D000 扫描**——早前短扫 0x5DA300 曾漏 0x6f5DB300 以上整带，修正后重跑全部关键扫描）；Game.dll sha256 e04d1716…0c3a 开工复核吻合。
- 探针：evidence/parsers/probe_wres_ev_20261206.py（sha256 `f0c0d6a300aa86ca58691e01643655661ac55608eae842f74f785a786695a364`）→摘要 evidence/summaries/wres-ev-20261206.txt（sha256 `15309e33087bb6fa6244f06e9f390999a0652a73c7b9032a70d81ea7e0874c0f`，**双跑同哈希**，146 断言 0 FAIL）。
- 语料：testdata 基线四档（Mpq/probe_e0305.Arch 双读体；War3xLocal explode 走 probe_e0209 配方）；档 sha256 先核（war3.mpq 0516a94a…、War3x 511889af…、War3Patch 873825f5…）。

## 结论速览（详三档增补节）

1. **Q1a**：3D 透视构造体＝FUN_6f0d31d0（公式逐项字节钉），唯一 3D 装载站＝FUN_6f190210 场景相机面；宿主链＝FUN_6f368480→FUN_6f346980([CGameUI+0x19c]→[+0x34])→FUN_6f190160→FUN_6f190210——E-0268 R2′ 收口；2D/UI 面＝glOrtho(FUN_6f0d30f0)/取整正交(FUN_6f0d6990)/恒等(FUN_6f0d0af0) 族；设备单例 vt＝0x6f95d960（0x6f95d8c0＝另一表分立钉定）。
2. **Q1b**：FUN_6f052xxx＝软浮点原语族（E-0254 未决②「槽访问族」前提勘正作废）；两 DAT＝BSS 尾无文件初值（一次 .reloc 伪影中间读数已仲裁撤回——E-0138 同型事故二连）；六通道零绝对写站定谳；「光标边缘检测→槽值直接写点」＝静态无。
3. **Q1c**：+0x16c＝基 B＝MODELVIEW 合成右因子＝模型/实例局部变换域（槽 21 写方 17 站全谱；相机面只写 A）。
4. **Q1d**：ctor 13 相位全序（投影影子恒等→基A/B 两个 3×4 恒等→纹理层 0/1 两个 4×4 行主序恒等→级状态块×2→尾相位 +0x19c/+0x1a0/+0x224/228/双区清零/0x7f 掩码）；E-0254 事实A「4×4 恒等@+0x13c..+0x17b」读法勘正；「+0x1b8 缺写站怪癖」经三通道仲裁=早前列表行错位、无怪癖；ctx+0x3f0＝块 2 级块 3 起点（E-0268「另属」落位）；纹理层 stride 0x40 与 PTYP 域张力在档。
5. **Q1e**：FUN_6f1aac70/6f1aae00＝节点世界矩阵追旋原语（quat/轴角）；宿主＝节点世界矩阵（全局 [0x6fbee648] 写站 4 站＝{0x6f12ed62,0x6f12edb3,0x6f13ad82,0x6f77ffe6}）。
6. **Q2**：域 8='Listener'.'ListenerDistance'／域 9='Listener'.'ListenerAOA'；FUN_6f02a2f0＝(ecx=表,edx=键,栈=档) 单浮点返回（E-0254「(gear)／st0/st1 双值」勘正）；语料＝war3.mpq UI\SoundInfo\MiscData.txt（127B sha256 d731cba5…）[Listener] 三键，唯一承载档零覆盖。
7. **Q3**：wpm 装载晚于首建无显示时序依赖（两域分立）——E-0298 未决④销案；尾段 ctx+0x824←0x6f770be0（声音发射器指针兼重建模式旗）quirk 在档；尾段四体全读闭。
8. **Q4②**：tag→[7] 索引映射 switch{2→0,3→2,4→1,5→3}（E-0112 装载侧缺口补钉）→上传 LUT——**tag=5→GL_RGB5＝alpha 上传面即弃**（21 件不消费 alpha 定谳）；JPEG 路零 tag 读取；调色板 tag3/4/5 位切与 α 分派逐值字节复核（tag5 case 无 α 读取＝E-0057 (5,8) 张力字节定谳）。
9. **Q4③**：Q16 定点整数 IDCT vs float64——uint8 域逐位一致（max|Δ|=0；舍入前 mean 0.2／6.39% ∈[0.5,1.0)）＝±1 LSB 为舍入域现象；引擎 IDCT=ijl15 内部（未决①界不变）。
10. **未决④**：只写取帧配方（六步，含判读两歧），零执行。

## 未决项（沿留）

- DAT_6fbede80/DAT_6fbb82c4 运行期写方与值语义（经指针实参的 11 push 站宿主域）；0x8026a 槽值观察者承载的激发端。
- 纹理层阵列 layer≥2 与 PTYP 域张力（ctx+0xac 层数运行期值）；FUN_6f18b030 逗号表分档内部。
- ijl15 内部映射（E-0305 未决①，不在本班范围）；FUN_6f190210 的 [director+0x38]==1 支 FUN_6f184f00 体。
- 3D 相机对象（[CGameUI+0x19c]+0x34）的域值写方（角度域槽→对象字段的施加面）＝相机域→投影链最后一环，沿留下窗。

## 验证结果（实际输出）

- 探针双跑 EXIT=0／0，146/146 PASS；双跑同哈希（摘要 15309e33…74c0f 两轮逐字节相同）。**接手窗开工复跑（10:5x）**：EXIT=0、146/146、stdout EOL 归一后与在档摘要逐字节一致、sha256 同为 15309e33…74c0f；uc_emu32 selftest 10/10。
- evidence_index_format：盘面 EVIDENCE.md 对齐 HEAD blob＋本窗三行后跑——**5/5 全绿**（表结构/标题56/行序/开发增补单段上限/链接格式；`cargo test -p war3 --test evidence_index_format` 实际输出 5 passed / 0 failed）；**全量未跑（多窗口令）**——本窗零 crates/ 触碰，无需全量门。
- **接手窗补验（断电接手，登记前逐条溯源）**：①增补节草稿「槽 21 wrapper callers 17 站」原列 15 站——全 .text E8 复扫实测 17 站，补录 0x6f87abb7/0x6f87b0d9 两站（0x6f87a9d0 大体内、`mov ecx,0x6fbf16b8/0x6fbf171c` 全局单例载入形），已写进 e0254 增补 §3；槽 19 wrapper 13 站逐站对拍一致。②e0305 增补 §1 上传体两站字节复读：0x6f0eb865=`8B 46 1C`（mov eax,[esi+0x1c]）、0x6f0eb8aa=`8B 04 85 40 FA 95 6F`（mov eax,[eax*4+0x6f95fa40]）与草稿一致。③wrapper 体身份复读：FUN_6f0e3940=`call [eax+0x4c]`（槽19）、FUN_6f0e39e0=`call [eax+0x54]`（槽21）。④散件溯源：[CGameUI+0x19c]@0x6f3685ba、[CGameUI+0x330] 脏旗@0x6f368841/8bf、FUN_6f770f50（mov eax,0x6fbee150; ret）、tag 映射体（wres-193b30）、FUN_6f7bf140 位切站族（wres-7bf140）全对上。补验脚本在 .local/wres-ev-20261206/（reverify_callers.py／reverify_0x87ctx.py）。

## 过程坑实录（防再撞）

- E8/E9 目标站必须算 rel32（绝对字节搜对 call 目标恒空）；disp8/disp32 与 imm8 编码形差异（83 C0 FE＝add eax,-2 非立即数原值；8B 46 1C disp8 形）。
- 设备虚表两表分立（0x6f95d738=ctor 写的基表／0x6f95d8c0=CGxDevice3d 部分接口表／**0x6f95d960=单例活表**）——槽号须配对正确的基址，以 wrapper 体 `call [eax+disp]` 为准绳。
- .data BSS 尾读数＝毗邻节伪影（.reloc 字段像浮点斜坡）——E-0138 教训再犯一次，三通道仲裁撤回；ctor 列表一次行错位同法仲裁。
- **断电接手坑**：E8 caller 扫描清单（17 站）在散件丢失后无法从摘要 PASS 行还原明细——接手窗用同一算术（rel32 目标==wrapper）重扫即机械复现；「站计数断言」过≠明细站号在档，增补节列站号明细的条目须当场落盘散件或直接进档。

## 收尾报告（登记与提交账目）

- 登记：e0254.md／e0298.md／e0305.md 各追加「增补（WRES-EV 取证窗，2026-12-06）」节（既有事实与消费注记零改动）；EVIDENCE.md 自 HEAD blob 重建＋仅 E-0254/E-0298/E-0305 三行增补列 token（盘面过时底稿＝倒退形已消除，PATH=BLOBFILE 提交）；TRACKS.md 五处（台账末节索引世界渲染行前置第㉒轮／TR-RENDER 前沿行句首⓪换第㉒轮＋待取证行 E-0254·E-0298·E-0305 三处闭注／TR-ASSET 待取证行与前沿行前置 w44㉒）；世界渲染台账追加第㉒轮节（末节重读=第㉑轮，节号顺延无撞）。
- E-ID：未占新号（全为既有面收窄＋勘误；E-0337 未用——登记前核末号 E-0336 不变）。
- 散件归拢：.local 根 40 个 wres-*.txt 归入 .local/wres-ev-20261206/；接手窗补验脚本同目录。
- 红线自查：零 crates/ 行为码、零 REA job、零 War3.exe 启动/attach、零探针与摘要改动（摘要 sha256 与前任登记一致）、三档既有事实与消费注记原文零改动（只在文末追加）。
