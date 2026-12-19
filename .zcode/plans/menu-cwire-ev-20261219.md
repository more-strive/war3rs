# MENU-CWIRE-EV 任务记录（menu 台账·R499·R497 沿留③／R498 沿留③ 六件证据闭合·纯取证零码）

- 开工：2026-12-19。窗口＝MENU-CWIRE-EV（ZCode 派工·GLM-5.3-Flash·menu 线取证窗·同轮第二窗形）。
- 调度基点 HEAD=34a411f89（MENU-CSCREENS-W·R497）。

## 目标

消费 menu 台账 R497 节（提交 34a411f89）沿留移交③＝E-0273 消费注记四未决登记①②③④⑤ 六件
证据空洞，补齐 C2/C4/C1/C5 运行时接线窗的输入与验收条件：

1. OK 可见门零支＝FUN_6f2dac00 门失败支转录（事实②）
2. MM slot21 空栈支＝FUN_6f2d78a0 计数零支转录（事实②）
3. BN init ==-1 支续链＝FUN_6f2c8120 缺省网关串构造后续链（事实④）
4. gateway 失败支取串键＝FUN_6f2f1190 {5,0xe,其他} 取串键与弹窗形状（刀二增补①）
5. 档案行 +0x48 字段语义＝FUN_6f2975d0/FUN_6f28cd40（事实⑤）
6. Options case0x17/0x18 体语义＝宿主函数 case 体逐句（事实⑤）

避让（沿留②④不取）：E 级 hover 三体＋FUN_6f29f350/FUN_6f0aa210＋DirectSwitch「只登记」维持；
screenmgr_bnet_e0118 tree_id 漏补站归 CAM-CONSOLE 域窗。

## 证据 ID 与资源依赖

- 既有 E-ID：E-0273（主档）＋E-0114/E-0121（MM case 表/slot21）＋E-0120/e116 系（Options 域）＋
  E-0026/E-0055（PROFILE 族）＋E-0063（SetScreen 调用点）＋E-0246①（FUN_6f090b00=按名取串原语
  定谳——本窗取串键读数与其完全互证）＋E-0277（FUN_6f28dd60/FUN_6f0b41a0 listbox 域 join）。
- 既有 raw（查库命中·零新 REA job）：e270c（FUN_6f2c8120/FUN_6f2f1190 引用）、e270i
  （FUN_6f2dac00/FUN_6f2d78a0/FUN_6f2975d0 真身）、e270g（FUN_6f2975d0 真身）、e116a
  （FUN_6f2960d0/FUN_6f296100 真身）、e116b（FUN_6f29bdd0 真身）、e270k（FUN_6f292240 真身）、
  p0-decompile（FUN_6f2f1190 真身）。
- 目标二进制：Game.dll sha256 `e04d1716…0c3a` 动前实跑一致（探针 S0 断言内置）。
- 字节级新取证＝零桥 capstone＋PE 直读；零 War3.exe 启动/attach/运行期探针；零视觉判读。

## 对账记录

- 开工 fetch 后 HEAD==origin/main==34a411f89 零前移；台账末节现读 R497。
- 班中基点前移两笔：
  1. `ad5562c0`＝MENU-CSCREENS-W 续棒二（menu 台账 R498＝R497 沿留①三件运行时接线落码）。
     交集核证＝W2 面＝crates 六件＋e0273 消费注记五＋tr-glue 已落码行＋台账 R498 节，EVIDENCE.md
     零触碰；**本面六件在其沿留③明文「原样」移交下窗＝零交集**；取号让号 R498→R499。
  2. `129d0228`＝BATTLE-ATKW-EV（battle 台账 R559＝tr-battle 待取证① 翻面）——EVIDENCE.md/
     e0273.md/tr-glue/menu 台账四共享档零触碰＝零交集；blob 构造基换 129d0228（四档字节在两基间
     恒等，assemble 断言实读现 HEAD）。
- 取 R499 零撞号（「第499轮」pickaxe 全库零命中·「## R499」台账节零命中）；件名谱 cwire 零占用。
- 盘面他窗件（sdbhost20 两件 autocrlf 幻影 M）零触碰。

## 实现范围（纯取证零码）

- `evidence/parsers/probe_menu_cwire_ev.py`＋`evidence/summaries/menu-cwire-ev.txt` 两新件
  （零桥探针＋机械摘要）。
- `docs/evidence/e0273.md` 增补·MENU-CWIRE-EV 节（六件全闭＋附三面＋新未决登记六条）。
- `docs/EVIDENCE.md` E-0273 行增补列整格瘦身勘正＋加消费注记五/CWIRE 增补两 token（被裁各段
  逐段核验在档；勘正记录落台账节与任务记录）。
- `docs/tracks/tr-glue.md` 已取证 R499 行置顶插入（认领行后 1:1 前插）。
- `.zcode/plans/menu-parity-ledger.md` R499 节。
- crates/ 零触碰；他窗在途件零触碰零卷入；工作件留 .local/menu-cwire-ev-r/ 不入仓。

## 六件结论摘要（字节级全钉；详档见 e0273.md 增补节）

1. **OK 门零支**＝`test eax; je 0x6f2dac47`→`mov eax,1; pop esi; ret` 纯返 1 零副作用；精化＝
   域界查询 FUN_6f2c1a00 的 ECX＝[esi+0x4a0]（伪码隐藏实参）。
2. **slot21 空栈支**＝`xor eax,eax` 后 `mov eax,[eax]` 无条件解引用＝读 [0] 违例形态；产品
   realm_mode.rs 空栈→None＝防崩替身非原版重放（注记）。
3. **init ==-1 续链闭**＝缺省串缓冲 edi=[ebp-0x104]→汇合 0x6f2c81c1 六步尾链；
   FUN_6f30e610(ecx=0x424e4554 'BNET' FOURCC, edx=串/名+4) 伪码丢参字节找回（与 W2 R498
   PROVIDER_BNET join 站 0x6f2c81e1 互证）；FUN_6f09c700 edx=0x200。
4. **gateway 取串键闭**＝FUN_6f090b00 的 ECX＝键串指针：5→`ERROR_ID_NOTINITIALIZED`@0x6f975700／
   0xe→`ERROR_ID_NOTCONNECTED`@0x6f97f468／default→`NETERROR_DEFAULTERROR`@0x6f975718；
   0x200＝缓冲界非键；default 支 `cmp esi,1`＝死码保形（code==1 头部已分流）。
5. **+0x48 语义链闭**＝行级 +0x48＝每档勾选位；屏级 +0x240＝勾选计数/+0x23c＝阈值/+0x244＝
   「计数<阈值」可用旗（0x6f28eb80 setter）；toggle 三重门（0x201＋选中＋`+0x244≠0∨+0x48≠0`）
   ＋FUN_6f28cd40 计数±1（到阈→尾跳 arg0·回落→arg1）＋无条件尾站 0x6f297690 转发体新钉
   （跳表 7 dword·0x201 臂 vt+0x148→FUN_6f28dd60）＋FUN_6f291d50 getter＋&+0x48 thunk
   0x6f291e00 新钉；SEL 8 站普查三站既档宿主互证（LoadSaved/Delete/ViewReplay）。
6. **Options case0x17/0x18 闭**＝FUN_6f292240 同步原语（[+0x2a8]/[+0x2a4] vt+0xd0 隐藏＋泵）；
   case0x17＝+0x1ec=[[+0x264][[[+0x258]+0x1f0]]]；case0x18＝界门 id×7 步元素寻址→FUN_6f0e3290
   刷新；FUN_6f29bdd0＝线性查选（FUN_6f0b41a0(ecx=[+0x258], idx)·miss 零写）。

附三面：弹窗 FUN_6f29e8f0 寄存器形对拍（Delete ecx=2/Gateway ecx=1·edx=文本缓冲——寄存器实参
为伪码未录新增）；FUN_6f30d990 'BNET' FOURCC 会话 getter（[obj+0x2288] 门/[obj+0x228c] id·
census 64 站）；FUN_6f791920 奇偶二桶会话状态查询（miss 返 5·命中→FUN_6f7ae650）。

## 验证结果

- 探针 `probe_menu_cwire_ev.py`：**153/153 SELF-CHECK ALL PASS**；--write 双跑＋--check 复跑
  同哈希 `5a7aa0de29dfb9e0ddc3d2abe17c7fc3335a345120c0d0a922d0c4e3d0cf9293`；摘要 39793B 纯 LF；
  探针 sha256 `6d7bc5c304911a5ca23618025081bd1b8327cb865afd8e1505ac0d8bf5720809`。
- 13 体全 SEQ 646 元组对拍＋census E8/E9 双码＋host_of 三档回扫（c-1 严格终结字节→term_before(8)
  →任意形）；钉值生成器 `.local/menu-cwire-ev-r/build_probe.py` 现场重算零手抄。
- 首跑自检红 14 笔＋二跑 3 笔全检查侧（pin 长度配比 4／census 元组口径 10／capstone op_str dst
  前缀 2／读长 1）——机器读数为准逐笔改钉。
- evidence_index_format：cargo test --workspace --test evidence_index_format EXIT 0＝
  **6 passed 0 failed 0 ignored**（E-0273 行瘦身加 token 后全绿；增补列整格 132≤160）。
- 纯取证零码刀无 cargo 面（零 crates 触碰）；全量未跑〔多窗口令〕。

## 未决项（本窗新增）

①FUN_6f7ae650 own-body；②FUN_6f28dd60 0x201 臂语义（E-0277 域 join）；③TAIL 六 callee
own-body {FUN_6f29bb80/b880/b7a0/bd30/bc00/bc80}；④八宿主业务名与全形；⑤+0x23c/+0x240/+0x244
业务名与初值装载站；⑥FUN_6f0e3180/FUN_6f027ad0 own-body。

---

# 续棒二（R500）：R499 沿留①③④⑤⑥ 五件闭合

- 续棒令到达（R499 落库 9a39100b0 后·取证名额）。开工 fetch 后 HEAD==origin/main==faaccf5f0；
  menu 台账末节现读 R499＝取 R500 零撞号（「第500轮」pickaxe 零命中·他窗消息内 R500 字样属
  battle 台账号段）；件名谱 cwire2 零占用。
- **查库先行裁定**：①FUN_6f7ae650＝E-0170 事实④既档业务名「升级文件落盘请求体」——R499 沿留①
  的「GWQ 状态码评估」语境名勘正对齐（引用即闭＋own-body 116 条 SEQ 增补）；③六 callee＝E-0169
  「置旗族 b7xx」站谱既档但六体 own-body 零在档＝实增量＋读法精化（选中移动族）；④0x6f297790/
  0x6f297830 全形 E-0169 既档引用即闭；⑥FUN_6f027ad0＝E-0289「档案表」定性既档；②归 E-0277 不取。
- **五件结论**（详档 e0273.md 增补·MENU-CWIRE-EV 续棒二节）：
  1. FUN_6f7ae650 [0x6f7ae650,0x6f7ae7ec) 116 条；census E8 恰 1＝0x6f79198a∈GWQ。
  2. TAIL 六 callee＝**列表选中移动族**：共享核 FUN_6f29b880（钳制选中·census 7 站含四体 E9 汇入）＋
     bb80 next/bc00 prev/b7a0 End（真尾勘正 ..0x6f29b820）/bd30 上翻页（真尾勘正 ..0x6f29bdd0·
     [+0x224] 页步长）/bc80 下翻页。
  3. 八宿主：0x6f29ab00 勾选复位 wrapper（[+0x240]:=0＋setter(1)·零 E8 纯 vtable 安装）＋0x6f295f00
     复选点击事件包装（event+0x10 直喂计数原语·caller∈0x6f2966c0 体）＋0x6f2c91f0 容器对＋
     0x6f2d62a0 全形（[row+0x48]==6 异类同偏移）＋0x6f2d9590/0x6f2d95c0 孪生对（&+0x48 getter→
     FUN_6f2e74c0 绑定）。
  4. **RTTI 类名定谳**：FUN_6f2975d0 唯一安装 vt 0x6f977d44+0x54＝`.?AVCCheckListBox@@`＋次表
     `.?AVCCheckListBoxItem@@`＝行 +0x48 勾选位／+0x23c 阈值／+0x240 勾选计数／+0x244 可用旗类域；
     基类 slot21 十二类继承名表；初值装载站＝子类 ctor 域（基类 ctor 零三域负断言；CCheckListBox
     ctor 0x6f2885a0 {23c:0,240:0,244:1}；CMapList ctor 0x6f288bc0；CMapPreferenceBox ctor
     0x6f288ca0）＋复位 wrapper 对＋重建尾 0x6f29ab20＋异类同偏移三带负结论。
  5. FUN_6f0e3180＝`mov eax,[0x6fb665c4]; ret`；FUN_6f027ad0＝`mov eax,0x6fbb80c4; ret`（E-0289
     档案表读法字节坐实·census 含 0x6f299588∈FUN_6f299570 join）。
- **验证**：探针 `probe_menu_cwire2_ev.py` **131/131 SELF-CHECK ALL PASS**；--write 双跑＋--check
  同哈希 `f919e101a7984240e3d8cec61dfbc41f52a2105d81324c9eebfcf1a6a38d8729`（摘要 41300B 纯 LF；
  探针 sha256 `aa607f7f…221a` 66764B）。首跑自检红全检查侧（census 元组口径第四犯＋pin 读长＋
  `+` 连锁比较＋%s 双层括号＋站址 imm 场两犯＋摘要悬空引用——机器读数为准改钉）。
- **账目**：e0273.md 增补续节（BLOBFILE 自 faaccf5f01db HEAD blob 纯 LF 尾追加·显式 --base）＋
  EVIDENCE.md E-0273 行增补列 132→160 加 CWIRE2 token（R499 token 同行瘦身「详见档→见档」·
  恰 160/160）＋tr-glue 已取证 R500 行置顶＋台账 R500 节＋探针/摘要两新件（等号形）＋本记录续笔。
- **新未决**：①FUN_6f29b710/0x6f28ddb0/FUN_6f28ced0/FUN_6f2b1530/FUN_6f2e74c0 五原语 own-body；
  ②0x6f2966c0 体全形与 slot 身份；③CCheckListBoxItem 行 ctor 与行 +0x48 初值站；④H4 行类 +0x48
  类型码域类名；⑤E-0170 事实④与 116 条 SEQ 差集并读。

---

# 续棒三（R501）：R500 沿留①②③④⑤ 五件闭合

- 续棒令到达（R500 落库 42fd33dce 后·取证名额）。开工 fetch 后 HEAD==origin/main==cf5d3c99d；
  menu 台账末节现读 R500＝取 R501 零撞号；班中基点前移三笔（CINEGATE-EV 续棒/CINEWIRE-W R561/
  Q2WIRE-W 追记·全他轨零交集）。
- **查库先行裁定（四件既档引用即闭）**：FUN_6f29b710＝E-0316 滚动对位三支全形；0x6f28ddb0＝E-0277
  选中变更事件 type6 定谳；FUN_6f2b1530＝E-0317 **CMapInfoPane::Clear**、FUN_6f2e74c0＝E-0317
  **CMapInfoPane::SetMapPath**（类名级）；④H4＝E-0316「文件链 entry {+0x48 type,+0x4c name}·
  type∈{5,6} 目录/上级」结构既档。
- **本刀新钉**：FUN_6f28ced0 拆链 67 条（census 含 0x6f29ab47∈重建尾＝E-0122 join）；Clear 32 条
  （census 16 站含 H5/H6 孪生站）；SetMapPath 24 条（census 14 站含 H5/H6 三站＋0x6f2b3519 E9
  E-0317 尾跳对合）；**勘正两笔**＝①R500「H1 caller∈0x6f2966c0 体」＝数据区伪宿主（screen21 跳表
  0x6f2966b0 六项数据区·dword 全钉）→真宿主 **0x6f296460 体** 26 条 SEQ；②E-0169「FUN_6f293c70
  init」＝**CCheckListBoxItem vt slot68 虚槽装载体**（非构造器）→**行 ctor＝0x6f288600 体**（vt 双装
  0x6f977bf4/0x6f977d1c 后者＝R500 已证 0xb4 次表对合＋体零 +0x48 负断言＝行勾选位构造不置位·
  R499 构造零值承载字节坐实）；**H5/H6 读法勘正**＝两 callee 按 E-0317＝Clear＋SetMapPath（非
  「勾选位绑定」）；**⑤E-0170 并读**＝事实④与 R500 116 条 SEQ 零冲突全对合（SEQ 增补面六项登记）。
- **验证**：探针 `probe_menu_cwire3_ev.py` **32/32 SELF-CHECK ALL PASS**；--write 双跑＋--check 同哈希
  `570953bbdb461ac02ab0c4d27e5b5e19876d095cdffbbe88c598371548a8b27e`（摘要 9716B 纯 LF；探针
  sha256 `41a668f8…32e22` 25135B）。生成期自检红三笔全检查侧。
- **账目**：e0273.md 增补续棒三节＋EVIDENCE.md E-0273 行（**门处方瘦身**：CWIRE/CWIRE2 两 token 并段
  「CWIRE/CWIRE2/CWIRE3 三增补（12-19 R499..R501 见档）」＋注记四/五短形·增补列 160→129·被裁段全在
  档实读）＋tr-glue 已取证 R501 行置顶＋台账 R501 节＋probe3/摘要两新件（等号形）＋本记录续笔。
- **新未决**：①FUN_6f288a20/FUN_6f291b10/FUN_6f0566d0 三站 own-body；②[esi+0x240]/[esi+0x2a8]
  嵌套列表装载站（0x6f2d 带零存站·0x6f2d9829/98df 旁族第三对读站）；③H4 文件链 entry 行类 RTTI 名；
  ④0x6f296460 体 slot 安装谱。

---

# 续棒四（R502）：R501 沿留①②③④ 四件闭合

- 续棒令到达（R501 落库 d7e93d65f 后·取证名额）。开工 fetch 后 HEAD==origin/main==a1199bb59；
  menu 台账末节现读 R501＝取 R502 零撞号；班中基点前移一笔（CINEWIRE-W 续棒·battle 面零交集）。
- **查库先行裁定（①三件全数既档引用即闭）**：FUN_6f291b10＝E-0277 事实④「可见首行计算体」全形；
  FUN_6f0566d0＝E-0277 事件桶定谳（34 raw 命中多档）；FUN_6f288a20＝E-0169 `CListBoxItemWar3::ctor`
  （RTTI .?AVCListBoxItemWar3@@·基 ctor FUN_6f0bddc0）＝**类层级定谳 CCheckListBoxItem :
  CListBoxItemWar3 派生覆写形**（0x6f288600 先调基 ctor 再覆写双表）＋E-0209/E-0198 两档 join。
- **本刀新钉/定谳**：
  1. ②装载站负结论强化：两 disp 全域铺开（多类共享偏移）而 **0x6f2d 带内零存站**（0x240 仅两读站∈
     **旁族第三体 0x6f2d9770** 122 条 SEQ·0x2a8 带内连读站都无）；H5/H6 caller 宿主定界＝0x6f2d1270
     体（379B）/0x6f2d1430 体（828B）。
  2. ③语境定谳：H4 行类＝E-0316 既档 **MapListBox（Skirmish 屏 +0x1f8 按名建制·CListBoxWar3 子类）
     文件链 entry**（引用即闭）；行条目堆 struct 无 COL＝RTTI 名静态不可判定负结论；CMapInfoPane
     语境同源（R500 的 0x6f2920f0/0x6f292190 配置体＝MapListBox 域·E-0316 Q2 对合）。
  3. **④0x6f296460 安装谱定谳＝CCheckListBox::slot3**（.rdata 恰 1 站 0x6f977d50＝vt+0xc 事件分发槽）
     ＝**R499/R500 全链闭：slot3 点击→FUN_6f295f00→计数±1；slot21 0x201 回车→三重门翻转→计数原语
     ——CCheckListBox 两分发入口对勾选状态完整静态面闭合**。
- **验证**：探针 `probe_menu_cwire4_ev.py` **11/11 SELF-CHECK ALL PASS**；--write 双跑＋--check 同哈希
  `53ada7805d753dce3602ddbcaf55153686e940cd0271eb8a0b1ec4df699ca1e3`（摘要 8491B 纯 LF；探针 sha256
  `b600766b…fbd48` 15232B）。生成期自检红一笔（摘要 walk 串参）。
- **账目**：e0273.md 增补续棒四节＋EVIDENCE.md E-0273 行（三增补段改四增补段·129→136）＋tr-glue
  已取证 R502 行置顶＋台账 R502 节＋probe4/摘要两新件（等号形）＋本记录续笔。
- **新未决**：①0x6f2d1270/0x6f2d1430 两消费语境体全形与屏类名；②0x6f2d9770 旁族体全形语义；
  ③H5/H6 esi 屏对象 ctor（带外装载域窗）；④MapListBox 行条目分配站（E-0316 Q3 域 join 按需）。
