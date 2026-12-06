# MENU-EV3 任务记录（2026-12-06，纯取证窗·菜单线收旧账）

任务书＝`.zcode/plans/parallel-development-prompts-20261205c.md`「预备任务书 › MENU-EV3」；基点 HEAD=043ee278（开工核）→收班 HEAD=fa182115（班中他窗落 SPLAT-EV/HUD-EV3/LMCREATE-W(R115)/BOOLEXPR-3(R118)/UANIM-EV3(R119) 五批，共享文档两度自新 HEAD 重建重放——见「共享文档纪律」）。目标二进制 Game.dll sha256 `e04d1716…0c3a` 开工核符；uc_emu32 --selftest 10/10。

## 目标与完成面（六问全闭）

- **Q1（最优先）E-0244 事实③ 鼠标族投递目标三级优先序勘误裁决＝成立**：六链位体（c8 体 FUN_6f09bb60＋五 helper FUN_6f09bcc0/bc10/bc80/bbd0/bd40）整函数 sha256 钉＋链核 20 字节同构＋uc_emu32 真字节六体×九组合（8 非零＋全零）派发目标逐臂全合——生效序一律 **9d80（捕获）＞9d90（活动控件）＞9d8c（接管者）**；原文「80→8c→90」＝嵌套 if 误读。第五臂＝**FUN_6f09bcc0**（c9 主派 helper——跳表 0x6f09b790 五项恰对应五 helper；事实③原枚举漏 c9 臂）。新观察：c9 体副派链仅 80 else 8c＋`[9d90]=0` 清站＋`[事件+0x18]==0` 门；cA 臂壳无 &2 离场门（c8/c9/cb/cc/cd 有门）；c8 体守卫极性＝新按⊆已按才派发（emu 位形实证）。受波及面只读登记：`glue/mousehit.rs` TargetChain::resolve（capture→takeover→active 应改 capture→active→takeover）＋同文件 443–458 旧序断言；`game_input/route.rs:579` 仅填 active（两序等价不受波及）；`game_input/router_arms.rs` 已按真序。勘误节入 e0244.md 文末（原文不改）。
- **Q2 E-0331 未决③ 闭**：FUN_6f2c5c80 行文本装配全式（键选 adv_flags bit4/bit0x16→GAMELIST_OBSERVERS/REFEREES→Storm!#578 snprintf `"(%u/%u)%s"`→Storm!#506 strlen→FUN_6f17fb90 测宽→FUN_6f2a2540 截断（max_w=0.3375−测宽）→Storm!#501 覆写＋#503 ×3 追加色码包裹）；Storm #501/#503/#506/#578 真体 uc_emu32（Storm.dll 镜像）定性（#501 覆写+NUL+cap−1／#503 NUL 处有界追加／#506 strlen／#578 委托 MSVCR _vsnprintf——台侧 CRT 最小模型实现按 install_msvcr_math 先例）。增补节入 e0331.md。
- **Q3 E-0271 未决③④ 闭＋E-0238 未决③④**：门三体（FUN_6f840080 tag 'BNET'/'LOOP'/'NPCT' 分派＋连接门 [vt+4]＋错误码 {1,4,6}；FUN_6f840010=vt+0x94 状态字节尾跳；FUN_6f83fa50=vt+0xc 转发）＋FUN_6f30e610=(ecx=tag, edx=hook 值) fastcall＋E8 callers 恰 10（LOOP×8／NPCT×1=MM case3 LAN／BNET×1=BN init）；FUN_6f2ed9d0=双门→state←1→激活链→CEventTimer(this+0x16c).start(remaining,2,this,0)；FUN_6f154da0=GetTickCount×0.001f（{0.0,2^32} 符号修正表＝E-0224 那张表）。E-0238 未决③=满标度 FUN_6f186590(1,4) 返回=装载条动画对象序列表记录 +0x14 标量（三重 FLDZ 门）；未决④=七站全常数（0.0×5＋0.05×1＋0.1×1；合并直方图 0.0×28/0.01/0.02/0.05×2/0.1×7/0.2/0.25/0.28/0.3）。未决①②已被 E-0271 增补销案（任务书点名先核，不重取）✓。
- **Q4 E-0273 未决③（＝E-0287 未决①）闭**：屏 21 槽3 转发体 FUN_6f296640 逐句（可见门→跳表六臂→vt 槽 68/69/70/19；case3/4/5 push ecx=门调用后未变的 this＝(ecx=this,栈参=this) 双传形）＋屏 21 vtable 四槽目标＋TeamSetup 槽3 FUN_6f296bb0 十一臂 handler 族逐句＋行域子原语写站（+0x188/+0x18c/+0x194/+0x198）＋case0xb 花名册摘除环＋PlayerSlot 槽3 FUN_6f296ae0 六臂（透传返回值；default 尾跳基座 6f09b470）＋内层种族码 {1,2,8,4}/档位 {0x5a,0x50,0x46,0x3c}＋事件 0x2422 工厂站。④余量：FUN_6f29f350 hover 文本装配（BNET_ICON_TIP1/2 两段 snprintf＋'|N'→FUN_6f29f460 写站）＋FUN_6f0aa210 tag 比较脏站（+0x1f4/+0x23c）＝闭；sink 链构造域=运行期（刀二负结论维持）。
- **Q5 E-0273 未决②⑤**：②=+0x168 disp32 写形全 .text 普查 149 站（三形）跨类噪声无可归属——与刀二三面零写合成双通道负结论，P3 网络回调带候选维持；⑤=SetScreen（FUN_6f2e6520）E8 callers 恰 20 复验＋20 站字面通道零 17/18（字面站 {2,0xc,1,2,0xc}；字段驱动站四：[esi+0x168]/[esi+0x2c0]/[esi+0x174]/sete dl）＋glue 带 +0x180=0x11 哨兵写站恰四（0x6f2a7915/0x6f2e6594/0x6f2e6614/0x6f2ee6d1）——E-0008「0x11 哨兵≠描述符 17 命名空间」互证、读法② 侧证。运行期值不猜。
- **Q6 E-0334 四件**：SetText +0x254 旁路站＝CTextFrame ctor FUN_6f0ae290 @0x6f0ae404 子帧槽（SetText 全体零 +0x254，写面七字段枚举）；apply[15] +0x244 支＝def+0x20c/+0x210/+0x214/+0x218 ×255.0f 打包（门 bit1）；apply[23] 与 apply[15] 同全局唯一 apply 表 0x6f95a4a0（idx23/idx15；分派器 FUN_6f095a50 索引=[def+0x2c]，idx=FDF 解析域运行期值——帧型定名止于同表同分派器）＋写 def 色通道两格（apply[15] 打包源动态供给侧）；FUN_6f0e2ac0=谓词体（管理器门→0xa8/0xaa 键 cmov 选择→键已在场即假→FUN_6f7c3a10([this+0x54],0)≠0 布尔）。增补节入 e0334.md 文末（M-TEXT-3 消费注记二之后）。

## 证据 ID／资源／REA 依赖

- 查库复用（只引不重取）：E-0244（事实③④⑥＋job b raw 五 helper 伪码）、E-0335（勘误处置①）、battle-input-consume-20261206.md、E-0331（Q10/Q11、消费注记一二）、E-0271（事实①③④、增补刀二）、E-0238（事实①②③⑤⑥、增补）、E-0212（A 节）、E-0273（事实⑥⑦、增补刀二）、E-0287（事实①）、E-0334（M-TEXT-EV2 增补、消费注记二）、e0064（vtable）、e0008/e0008c（SetScreen 20 站表/描述符表）、E-0333（FUN_6f090b00）、E-0322（无涉）。零 REA job、零新 E-ID（E-0337 未占——登记前核末号 E-0336）。
- 零桥通道：capstone（zero_disasm_func.py 直调＋本窗探针内联 disasm）＋uc_emu32（Game.dll 门三体/谓词无需执行；Storm.dll 双真本体 #501/#503/#506/#578 四体执行）。负结论双通道：Q1（raw 伪码＋emu）、Q5②（刀二三面零写＋本窗 149 站普查）、Q5⑤（E-0008 表＋本窗字面通道扫描）。

## 工件

- 探针六份：`evidence/parsers/probe_e0244b_menu_ev3_static.py`（39/39）／`probe_e0244b_menu_ev3_emu.py`（30/30）／`probe_e0331c_menu_ev3_rowtext.py`（32/32）／`probe_e0271b_menu_ev3_loadgate.py`（49/49）／`probe_e0273b_menu_ev3_teamsetup.py`（39/39）／`probe_e0334c_menu_ev3_misc.py`（25/25）——各 --write 双跑同哈希、--check 逐字节一致。
- 摘要五份：`evidence/summaries/` 同名 .txt（sha256：e0244b-static `7faec8db…`／e0244b-emu `a3f75d19…`／e0331c `14f31712…`／e0271b `d79509af…`／e0273b `1e84b476…`／e0334c `b628dfe7…`）。
- 登记节：e0244.md 勘误节＋e0331/e0271/e0238/e0273.md 各增补（MENU-EV3）节＋e0334.md 增补（MENU-EV3：Q6）节；EVIDENCE.md 六行（E-0238/E-0244/E-0271/E-0273/E-0331/E-0334）增补 token；TRACKS.md 三处（总览 TR-GLUE 行挂号句＋台账末节索引菜单行 115→116＋TR-GLUE 前沿行句首⓪）；菜单台账第 116 轮节；本记录。

## 未决项（沿留移交）

- E-0244：未决②–⑥ 原样（勘误节未动它们）；glue TargetChain 改序小刀＝下一消费刀入口（含 mousehit.rs 443–458 断言同步）。
- E-0331：未决①（P3 逐消息映射）、消费注记一 (b)-(f) 原样；E-0238 未决⑤（运行期时序）原样。
- E-0271：未决①（P3）、未决②（刀二已域界）原样；E-0273：未决②（P3 网络回调带）、未决⑤运行期字段驱动值、TeamSetup 子原语 FUN_6f29a520/a640 细面、sink 链构造域＝沿留。
- E-0334：apply 表 idx（+0x2c）写方＝FDF 解析域（帧型定名待 FDF 域窗）；FUN_6f0e2b10（C12 句）未动。

## 验证结果（实际输出）

- 六份探针全绿（断言数见上）；`--check` 逐字节一致各跑两轮；Game.dll sha256 探针内置门全过；uc_emu32 --selftest 10/10。
- **evidence_index_format**：主目录他窗在途 crates/ 件（native_ledger.rs 等）不编——按任务书预案走隔离树：`git archive fa182115`＋本窗 blob 叠置（六证据档＋EVIDENCE＋TRACKS＋台账 BLOBFILE→隔离树工作树路径），独立 CARGO_TARGET_DIR＋testdata Junction；结果＝5 passed / 0 failed（两跑，第二跑 blobs 复置后同值）。**全量未跑（多窗口令 2026-12-05）**；本窗零 crates/ 触碰。
- 提交＝window_stage.py commit（HEAD＋仅本窗增量；共享文档走 PATH=BLOBFILE；探针/摘要/任务记录走工作树路径）。

## 共享文档纪律（班中 HEAD 六次前移实况）

开工时 HEAD=043ee278；班中 HUD-EV3×4、SPLAT-EV×2、LMCREATE-W×2、BOOLEXPR-3、UANIM-EV3×2 相继落库至 fa182115。六份共享文档（e0244/e0331/e0271/e0238/e0273/e0334/EVIDENCE/TRACKS/台账）全部自**收班时 HEAD blob** 重建后仅叠加本窗增量（assemble.py 字节级，锚 assert 恰一次）；未按盘面底稿入库。盘面他窗在途件（native_ledger.rs、e0262/e0310——两件盘面为**过时底稿**〔盘面 diff 会删 HEAD 已登记的 INPUT-EV2 增补节〕，非本窗任务面）只读不碰不卷入，归属窗自决。

## 坑实录

1. E-0244 job b raw 盘面哈希≠登记哈希＝checkout CRLF 幽灵（HEAD blob 哈希=登记值）——非完整性事故；字节钉工作一律以 git blob 为基。
2. ret 4（c2 04 00）三字节——整函数钉两度按「pop+ret 2 字节」截尾致 sha 不符；bb60 忘 `push esi` 站致偏移错位——偏移表必须从真字节逐条数。
3. uc_emu32 func hook 的 (tag,slot) 记录依赖 hook 时刻 EIP=哨兵址（勿用 self.name 反查残值）；w32 只收 dword 不收 bytes。
4. 风暴 #503≠#501 同族想当然——emu 实证 #503=有界追加（非覆写）：行文本四站语义才能闭环。
5. 装载泵守卫极性＝新按⊆已按才派发（`[+0x18] & ~[+0x14]==0`）——按「≠0 派发」设位形全臂假红。
6. 多出口体（早退 ret）线性反汇编勿在首个 ret 折断——FUN_6f186590/FUN_6f840080 指令表断头。
7. Storm!#578 真格式化在 MSVCR `_vsnprintf` 导入——「真字节对拍」按台先例给 CRT 最小模型实现并在探针头注明被验边界。
8. disp32 写形普查的 modrm 窗口（C7 80..87／89 80..87／83|81 /0 /1）与 +0x2c disp8（C7 40..47 2c）两族勿混；+0x254 带内普查先按 VA 带过滤再配 modrm。
9. heredoc/JSON 双层转义吃 `\\x`——含 \xNN 字面锚的补丁一律 Write 落盘或 chr(92) 构造（两次实案）。
