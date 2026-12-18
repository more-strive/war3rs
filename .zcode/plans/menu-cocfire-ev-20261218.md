# MENU-COCFIRE-EV 任务记录（glue/menu 线取证窗·2026-12-18）

## 目标

消费 menu 台账 R469 节（MENU-BTNCLICK2-EV·a9993ce5＝E-0246 批 g「COC 按钮/回调链」体级闭合·「COC 按钮→close(kind) 链」否证＝类别键观察者形定谳）沿留移交①②③，纯取证零码：

- ①OK/Cancel 钮帧观察者 fire 后处理体（E-0102 fire 链既档机制下钮帧专有段）
- ②0x6f0ac090/0x6f0ac0d0 注册包装体级（OptionsMenu 侧 0x17/0x18 回发注册·e0315 高层既档）
- ③[0x6fb6639c] 事件结构 vtable 0x6f95b834 类身份（COL→RTTI 走查）

## 证据 ID 与查库先行

- 消费/引用：E-0102 事实③④⑤（类别键家族/0x40090064 普查/fire 链定案）、E-0094 事实①（三层 fire 链）、E-0115 事实①②③（观察者双对象族/节点布局/槽2 注册插入体·指令级在档）、E-0083（CDialogEvent/CDialogButton RTTI 行）、E-0177 §4（注册/查询原语伪码模型）、E-0315（spawner 注册语境·+0x2a4）、E-0165/E-0167/E-0170（事件对象域）、E-0178 H4（0x40120064/65 二分支族分发器）、E-0225（FUN_6f090750 工厂桥）、E-0130（FDF 生效档）、E-0163（FUN_6f09ef40 查名原语）、E-0244（鼠标链）、E-0108（GLUE 控件族）。
- 空洞确认（本刀取证面）：四注册包装 own-body 机器级（E-0177 只有伪码层）、fire 到达链节点代数（批 g 的 `call [eax+0x10]` 的 eax 来源未钉）、事件对象 COL→TD 类身份走查（e0083 行未走查）。
- REA 依赖：零新 job（零桥 capstone＋PE 直读＋MPQ/FDF 语料解析）；War3.exe 零启动零 attach；零运行期探针；零视觉判读。

## 实现（取证）范围

- 探针 `evidence/parsers/probe_e246h_cocfire_ev.py`（v1）→ 摘要 `evidence/summaries/e246h-cocfire.txt`（150/150 PASS·双跑同哈希 `bce81d2cf7ac3fdfafd69e7d0321dd9e4cb4b2e51735a101c6f4c7e66169e1a6`）。
- 定谳四件（详 e0246.md 批 h 节）：
  1. 注册包装四体 own-body：ac090/ac0d0＝帧->slot2(0x40120065/64,载荷,handler)＋FUN_6f056e00 注销门；ac110/ac160＝**ECX 换装形**（push 1→push ecx→mov ecx,[ebp+8]→push 类别键→FUN_6f0bf020→钮帧->slot2(0x40090064,载荷=类别键,handler=当前屏)）。**勘正＝「钮帧作为观察者」方向反转：钮帧=注册表宿主（fire 源）·当前屏=观察者·类别键走 0x40090064 载荷通道。**
  2. fire 到达链三层中继闭合：slot55 三帧非空门（新钉 0x6f29024f/253/25c→je 0x6f2902ae）→spawner ac090/ac0d0（ECX=[esi+0x2a4]·载荷 0x17/0x18·handler=OptionsMenu）→鼠标链钮帧 fire 0x40090064→FUN_6f056340 派发站（node{+4 键,+8 handler,+0xC 载荷}→event+8:=载荷）→COC slot3 0x6f296830→FUN_6f0ac020 键支→abf80/abfc0→查询门→事件结构写→**mov eax,[esi]（0x6f0abfad 新钉＝fire 宿主=COC vft 非事件对象）**→slot4=FUN_6f0991f0（event+0xC=宿主写）→FUN_6f0562e0→FUN_6f056300→FUN_6f056340→OptionsMenu（vt 0x6f9792ac·ctor 0x6f288e32 站·slot3=0x6f296850）case 0x17/0x18（e0315 既档）；键盘链 slot21 汇流；通用形=FUN_6f094510（[edi+0x12c/0x130] 旗门→FUN_6f090750→ac110/ac160）。
  3. 钮帧身份＝GLUETEXTBUTTON（FDF OptionsMenu.fdf L733/749·INHERITS StandardButtonTemplate·快捷键 O/A）→CGlueTextButtonWar3（COL 0x6fa7e974 机器走查）；CDialogButton 对照＝脚本域（slot3 空体 33c0 c20400·slot4=0x6f0562e0 直挂覆写形·ctor callers 恰 2 站）。
  4. [0x6fb6639c]=**CDialogEvent**（COL 0x6fa6f0f4→pTD 0x6fb7d214→`.?AVCDialogEvent@@` 机器走查·e0083 行复验）；vtable 2 槽定谳 {0x6f031fb0 自删哨·0x6f0abf30 析构}＋'CDialog.cpp' 串表界＋「vt+0x10 fire」措辞勘正（fire 虚调在宿主 vft·事件对象只作栈参）；CKeyEvent ctor 0x6f0abeb0（e0083 text_ref 0x6f0abec9=imm32 场归属）；静态带四对象逐键 {CSliderValueChangeEvent@0x40100064/CDialogEvent@-1/CCheckBoxChangeEvent@0x400c0064/CEvent@-1}。

## 落档

- docs/evidence/e0246.md 批 h 节（LF blob 尾追加）
- docs/EVIDENCE.md E-0246 行增补列追加「批h①②③fire到达链/包装体/CDialogEvent类身份闭」（混合行尾逐行保留·行保持 CRLF）
- docs/tracks/tr-glue.md 前沿 R470 置顶＋可写刀同笔挂载「dialog::confirm 确认/取消键名勘正＋观察者回发链模型精化〔未消费〕」
- .zcode/plans/menu-parity-ledger.md R470 节
- evidence/parsers/probe_e246h_cocfire_ev.py＋evidence/summaries/e246h-cocfire.txt（新件）

## 未决项（沿留移交·R471 起，均按需域窗）

- ①FUN_6f094510 通用装载接线站 callers 全谱＋描述符旗位 [edi+0x128/0x12c/0x130] 业务名（装载管线域）
- ②ac090/ac0d0 callers 簇宿主归属（0x6f2ebb90 带/0x6f2b2480/0x6f2b2600/0x6f357250/0x6f37e710/0x6f3919c0 等·对话框族构造域普查）
- ③静态事件对象带其余键域消费面（0x40100064/0x400c0064 的注册与 fire 通道）
- ④R469 沿留④ CD3 次表 0x6f977250 写站形态（承 R467·原样·非本刀面）

## 验证结果

- probe_e246h_cocfire_ev.py 150/150 PASS，双跑（--write 形两连跑）同哈希 `bce81d2c…e1a6`（自检红两笔全自身读长钉值缺陷〔4 字节指令读 3 字节〕机器读数为准修正）。
- evidence_index_format 隔离树跑（索引行改动面）：5 passed / 1 failed（唯一红＝E-0264 开发列 119 字 HEAD 既有红归其域窗·连续移交不代修）；全量未跑（多窗口令）。
- cargo 门其余不适用（零 crates 触碰）。

## 对账与世系

- 调度基点 HEAD=a9993ce5（fetch 后 origin/main 同值·零前移）；台账末节现读 R469＝取 R470 零撞号。
- 本窗＝新窗接续 R469 沿留（前窗世系 MENU-BTNKEY-EV→MENU-BTNCOL-EV→MENU-BTNCLICK2-EV 两棒满已收班退休·非死窗接替·无在途稿）。
- 共享档增量全部自落位前一刻 HEAD blob 构造（BLOBFILE·显式 --base·提交前重 fetch）；他窗在途件（用户手开窗 render/battle 行为码面 M 件＋各未跟踪探针件）零触碰零卷入。

## 对账注记（2026-12-18 第二道同文案续跑令消化·零行为收班）

收调度同文案续跑令（称「任务面未见落库提交」）＝假阳性重发形态（追加⑫配方·令引基点快照陈旧）。机械核符三件全过：

1. `git merge-base --is-ancestor`＝fdd7bf53（主刀·台账 R470）与 a44dfb2d（本记录验证行订正）均为 origin/main 祖先。
2. 台账真身（origin/main blob）末节现读＝**R470（2026-12-18 MENU-COCFIRE-EV＝R469 沿留①②③…）**＝「末节轮号≥基点即停发」判据成立。
3. 令引面（R469 沿留①②③）消费笔＝fdd7bf53（origin/main blob e0246.md 批 h 节在档·tr-glue 前沿 R470＋可写刀「dialog::confirm 确认/取消键名勘正〔未消费〕」挂载在档）。

盘面本窗七件（任务记录/探针/摘要/e0246/EVIDENCE/tr-glue/菜单台账）与 origin/main blob 逐件 `same`＝零行为收班勿重做勿再提交主刀。本窗世系＝调度基点 a9993ce5→fdd7bf53→a44dfb2d；班中他窗推进照常（HEAD 现读 94ef6ff4·非本窗面零触碰）。沿留面 R471 起按台账 R470 节移交行出窗。

## 续棒二（2026-12-18 台账 R472（撞号让号＝原取 R471 被 MENU-CONFIRMFIX-W 先落库保号 28e52203·消费批 h 可写刀与本面零冲突）：R470 沿留①「FUN_6f094510 通用装载接线站 callers 全谱＋def 点名槽业务名」闭合）

调度续棒令（本会话第 2 次续棒·下轮满 2 换新窗）面路由现读＝R470 节沿留①。对账＝fetch 后 HEAD 69b41696（他窗笔），菜单台账末节现读仍 R470＝取 R471 零撞；避雷窗 MENU-CONFIRMFIX-W（confirm.rs 写码）与本面零交集。

**查库先行**＝FUN_6f094510 两形全库检索：E-0225 事实②（090750 callers 恰四·「装配表[21] MENU 装配」·def+0x12c 通道装配消费实证）、**E-0209 未决②收口（asm 级已档：094510=DIALOG 施加体·首调 FUN_6f08b4e0=子帧绑定趟·def+0x128（背板）/+0x12c/+0x130 点名子定义槽·背板施加链）**、E-0168 事实⑥（分发表 0x6f95a4a0 39 槽·[20] 值 0x6f094510）、e0325 事实㉟㊱、e0168b/e0325l 摘要＝空洞（094510 自身被调面普查/绑定趟写序定谳/槽[20] 型名勘正）零桥补证。

**定谳四件**（详 e0246.md 批 i 节）：
1. 094510 被调面＝**分发表 0x6f95a4a0[20] 唯一入口**（E8/E9 直调/尾跳 0＋imm32 场 0＋数据 dword 引用恰 1＝0x6f95a4f0＝槽[20]·走查器按 def+0x2c 派发）。
2. 槽[20] 型名＝**DIALOG**（主表 0x6f956ee8 行[20]='DIALOG'/0x6f076f20＝e0015 DIALOG 条目同址；行[21]='MENU'——e0168『[20] MENU』/e0225『表[21] MENU 装配』型名错位＝勘正候选归其归属窗）。
3. 094510 全体 SEQ（0x8b）＋绑定趟 FUN_6f08b4e0 体级（0x1a1·唯一 caller 0x6f09451a·三槽清零＋三名域 def+0x104/110/11c 空门＋子链遍历＋背板门 cmp [子型+0x2c],7→[ebx+0x128]／按钮门 test byte[子型+0x48],8→[ebx+0x12c]→[ebx+0x130]·strcmp=FUN_6f12070c）；094510 后段＝092a90 打底→背板支 095a50(背板子定义,[运行帧+0x168])＝CDialog ctor 内建内容子 join→+0x12c 支 090750 实例→ac110（0x40120065 确认键）→+0x130 支→ac160（0x40120064 取消键）。
4. **def+0x12c=Ok 点名槽／+0x130=Cancel 点名槽**——E-0209 括号命名「+0x12c（Cancel）/+0x130（Ok）」翻转＝勘正候选（归 E-0209 归属窗·历史节不回改·接线方向三面互锁）；属性 token 面＝三 token 相邻串池＋属性表 0x6f9588cc stride8 {ptr,id 0x154/0x155/0x156}＋枚举 getter 桩簇（拼写=Dialog**Ok**Button·'DialogOKButton' 全镜像零）；stock 候选语料 DialogOkButton/DialogCancelButton 零命中＝通用按钮接线通道 dormant（各 DIALOG 类＝slot55/ctor 手工接线形）。

**验证**＝probe_e246i_dialogapply_ev.py 59/59 PASS 双跑同哈希 `6afb3f73…f542d`（自检红三笔全自身读长/门槛钉值缺陷·机器读数为准修正）＋evidence_index_format 隔离树（索引行改动面）；全量未跑（多窗口令）。

**落档**＝e0246.md 批 i 节＋EVIDENCE.md E-0246 行增补列（mixed 行尾逐行保留）＋tr-glue 前沿 R471 置顶＋台账 R471 节＋探针/摘要两新件＋本记录续笔。

**沿留移交（R472 起，均按需域窗）**＝①属性值→def 名域（+0x110/+0x11c）解析器写站（枚举 id 0x154/0x155/0x156 switch 臂——FDF 解析域·E-0019/E-0030 域窗）②全 glue 语料全集 Dialog*Button 扫（E-0130 39 名域全集）③094510 栈参 p1/p2/p3 语义④ac090/ac0d0 callers 簇宿主归属（R470② 原样）⑤静态事件对象带其余键域消费面（R470③ 原样）⑥R469 沿留④ CD3 次表写站形态（承 R467 原样）。＝R470 沿留①就此闭合·本刀落库即收班不自任接续〔落库即补位制·本会话两棒满换新窗〕。
