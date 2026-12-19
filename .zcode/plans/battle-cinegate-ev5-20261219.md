# 任务记录：BATTLE-CINEGATE-EV5（battle 台账 R571·纯取证零码·CINEGATE 世系新窗）

## 目标

R568 沿留移交五件域窗清账（e0328 E-0328 域·详情=e0328.md 增补四十三节沿留行）＝①C620 ctx ctor 深面（0x6f956614 ctx vt 类域窗·FUN_6f04ef50 TLS 语义）②0x6f514320 编排 29 callers 逐域业务名③CBuffBar [+0x58]/[+0x5c] 实例专属消费方（CGameUI+0x404 实例链取证）④KEY-SETTER 三邻体族类归属⑤FUN_6f355210/FUN_6f383f60/FUN_6f3266a0 等 callee 业务名。

## 证据 ID 与依赖

- 母本＝E-0328（e0328.md 增补四十三节 R568 沿留五件＋增补四十 R564 CBuffBar vt 0x6f98f1e8/A190/CDB0/C9F0＋增补四十二/三十九既档）
- 既档 join＝e0264（FUN_6f383f60＝CStatBar ctor·996B 'CStatBar.cpp' vt 0x6f98f52c）/e0311（FUN_6f3266a0＝玩家队色读取体 U-QB-2·[0x6fbe6194]+slot*4 BGRA）/e0180+e0313（FUN_6f05c620 EvtSched caller 语境·'Context: interactive' 格式串）/e0177（FUN_6f34f3a0 CGameUI 取器）/e0341（FUN_6f157040/FUN_6f771ab4）/e0092/E-0152（多类共用偏移母本）/e0256-prodline＋e0250e-cells-scan（面②清单形命中）
- 零桥 capstone＋PE 直读（recon1–10＋pins.json＋gen_probe2.py 占位注入 builder）；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台；零 crates。

## 对账与让号

- 调度基点 3d600bc87；开工 fetch 零前移；台账末节现读 R568。
- **班中两度撞号让号**（同批双派撞号形态）：CINEWIRE-EV4 续棒（f9ebaa7e0）先落库 battle R569/增补四十四（R565 沿留六件·零交集）→本窗让 R569；CINEWIRE-EV4 续棒二（d7e6772ab）又先落库 battle R570/增补四十五（R569 沿留②③④⑤·零交集·其提交明记撞号预案）→本窗两度让号改取 **R571/增补四十六**（「第571轮」pickaxe 全库零命中·e0328 增补四十六零命中〔pickaxe 命中 e0300 独立节号谱非本档〕）。
- 五件面 virgin 复核零被消费；班中基点前移五笔（f9ebaa7e0/9a7d21b81/38903ff8a/d7e6772ab＋menu/render 面）与本窗零交集。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 S0）；sentinel clean；盘面他窗在途件零触碰零卷入（sdbhost20 两幻影 M＋smfwrite 未跟踪件）。

## 定谳（五件全闭·详情=e0328.md 增补四十六节）

- **面①**：FUN_6f05c620 own-body [0x6f05c620,0x6f05c7ee) 462B/90 ret 0x14 全形（R568 域谱五站对合＋五参带/双锁带/清零带全装载）；handler 注册表 0x6f9565fc..0x6f956618 七项＝(handler,tag) 交替注册表（tag 全空·六 handler 零直呼纯表驱动）＝**非 RTTI vt**；**0x6f956614＝表尾项＝R568「ctx vt 类域窗」读法精化**；类域窗＝EvtSched.cpp 域机读锚链（'EvtSched.cpp' 恰 3 push 站）；唯一 caller＝FUN_6f05df90 369B 站 0x6f05e07a（e0180/e0313 既档 extent 包含核验）；表消费者互链全景（微 ctor 0x6f05c5b0/handler 自挂/子装配体 0x6f05cdf0 708B/0x6f060 带两体）；FUN_6f04ef50＝[0x6f04ef50,0x6f04ef61) 17B/6＝'Prop.cpp' 分配包装＝**TLS 槽对象分配语义精化**（0x48B·行 0x36·FUN_6f120628 debug alloc）。
- **面②**：0x6f514320 29 callers 站谱全钉（带谱 {4c:1,4f:1,50:3,51:9,54:3,5d:6,62:6} R568 对合）；27 宿主 ext 全解（0x6f5d5620 665B 最大·0x6f6288b0 扇出 11）；27 宿主全零串锚＝带归属＋e0256/e0250e 既档清单 join 机读承载零发明。
- **面③**：R568 census 10 站六宿主全解＝[+0x58]/[+0x5c] 消费形四族 {lea 取址对/mov 双写 init/test bit8(0x100) 门/mov 读}＝**装配伴生体**（全落 HOST-4770/6490 装配域带·CBuffBar vt 80 槽零命中＋.rdata/.data dword 全零＋零单例取器）；[reg+0x404] mem 31 站 26 宿主＝0x404 槽多类共享（CCampaignMenu slot55〔R569 join〕等·e0152 第四实例）；单例取器宿主恰 2（0x6f1c1f23/CDB0〔R564 join〕）基寄存器均 this＝**单例直返零站＝实例专属消费链静态面不收敛**＝E-0152 再证沿留维持。
- **面④**：KEY-SETTER 邻带 [0x6f3af400,0x6f3b1000] 23 体全零 RTTI＝纯函数带；同族第四枚 [+0x178] 微 setter 0x6f3b0b90 [0x6f3b0b90,0x6f3b0b9c) 12B/6 SEQ 全钉（站 0x6f3b0b96∈extent）；类归属静态面不收敛＝死码候选维持·域归属不裁（R568 收窄维持）。
- **面⑤**：FUN_6f355210 [0x6f355210,0x6f355281) 113B/43 ret 4＝**'RegisterBuffOnce' 按名装配体 own-body 全形**（FUN_6f39c560 谓词门→0x6f322c30 按名查取（edx='RegisterBuffOnce'）→四槽分支 {[ecx+0x110]/[+0x28]/[+0x114]/[+0x11c]/[+0x120]}→缺省 edx='Tool tip missing!'→尾调 FUN_6f3ac9f0）；caller 恰 1（0x6f359a73∈slot113 转发靶 R568 join）＋dword refs 零＝vt-only 镜像族；**三 callee 业务名全闭**（FUN_6f383f60＝CStatBar ctor〔e0264 join〕/FUN_6f3266a0＝玩家队色读取体〔e0311 join〕/FUN_6f355210 新钉）。

## 验证

- 探针 evidence/parsers/probe_e0328_cinegate_ev37.py **152 PASS / 0 FAIL**（S0 sha 门＋E1 90 条 SEQ/表 7 项/handler 零直呼/串锚/caller 链/表消费者站集＋E2 29 站/27 宿主＋E3 census 六宿主/vt 零绑定/表零引用/mem404 31 站/单例链＋E4 微 setter SEQ/邻带 23 体＋E5 43 条 SEQ/两串锚/caller/callee 集＋E6 九档 HEAD blob provenance join）
- `--write` 双跑＋`--check` 复跑三跑同哈希 sha256 d21ec20f53ce9d8038ac0037a82134aa7e427c3fb6908eb4629569d9be728c37（摘要 evidence/summaries/e0328-cinegate-ev37.txt 7948B 纯 LF·探针 sha256 11d28339c083f88f63b9fc1c21bda6fde486451d788d8b1165c8caf5050ca612 39692B）
- SEQ 块 builder 机械生成零手抄（pins.json 机械源）；生成期自检红 5 笔全检查侧（seq_check 元组拼接行丢失/域谱截位 s[2:6]→s[4:6]/模板占位引号×2——机器读数为准改模板零钉值改动）
- evidence_index_format 落 blob 后 6 passed 0 failed EXIT 0
- **全量未跑（多窗口令）**；纯取证零码刀无 cargo 面。

## 未决项

- 27 宿主逐域业务名＝带归属机读承载（零串锚·业务名待运行期/PDB 域窗）
- 沿留 R572＝①C620 域 handler 六函数 own-body②29 callers 逐体 callee 谱与 DAT_6fbb81d4 域归属③装配伴生体六宿主 caller 链④0x6f1c1f23 this 类名⑤FUN_6f39c560/6f322c30/6f3ac9f0 三 callee 业务名

## 落库面

docs/evidence/e0328.md（增补四十六节·BLOBFILE 自 d7e6772ab HEAD blob 纯 LF 尾追加·显式 --base）＋台账 R571 节（同款）＋docs/tracks/tr-battle.md（前沿 R571 置顶·动态锚第一条前沿行 1:1 前插·未触区字节恒等断言内置）＋docs/EVIDENCE.md（E-0328 行增补列尾加 token「；五件面域窗清账（12-19 R571）」＋早段瘦身迁详情档〔『极性裁定③翻转+busy 门单源化（12-19 R557）』删＝承载=battle 台账 R557 节在档机械核·零丢失〕·增补格 133≤160 单段 24≤50·该行 CRLF 终止保留·CR 总数守恒 397）＋evidence/parsers/probe_e0328_cinegate_ev37.py＋evidence/summaries/e0328-cinegate-ev37.txt 两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）＝crates/ 零触碰＝他窗在途件零触碰零卷入＝工作件留 .local/battle-cinegate-ev5-r570/（recon1-10/pins.json/gen_probe2/模板/blob/run 日志）不入仓。
## 续笔：续棒刀（battle 台账 R572·R571 沿留移交五件域窗清账）

### 目标

R571 节沿留移交①–⑤＝①C620 域 handler 六函数 own-body（EvtSched 域窗）②29 callers 逐体 callee 谱与 DAT_6fbb81d4 域归属③装配伴生体六宿主 caller 链④0x6f1c1f23 this 类名⑤FUN_6f39c560/6f322c30/6f3ac9f0 三 callee 业务名。

### 对账

调度续棒令（R571 落库 c0ed38869 后·名额取证）；fetch 零前移；台账末节现读 R571＝取 R572（「第572轮」pickaxe 零命中·零撞号）；班中基点前移一笔 {0cdfad77e render R235·零交集}；件名 cinegate_ev38 零占用；Game.dll sha256 e04d1716…0c3a 动前核符；sentinel clean。查库先行＝FUN_6f322c30＝e0294 own-body 既档（scriptName 查表惰建孪生·118B/50）＋e0257/e0264 名串 helper join＝引用即闭；DAT_6fbb81d4＝e0134 静态缺省单元＋e0169/e0213 既档；FUN_6f39c560/FUN_6f3ac9f0/census 六宿主 caller 链/0x6f1c1f23 类名链零在档＝空洞成立。

### 定谳（五件全闭·详情=e0328.md 增补四十七节）

- **面①**：六 handler own-body 全形＝0x6f05d8a0 23B 比较器（setle 升序布尔化）／0x6f05d2f0+0x6f05d390 孪生 deleting dtor（0x6f956604 表项挂头＋双向摘链＋'delete' tag 0x6f950b70 FUN_6f1205ce 释放〔R569 join〕）／0x6f05d420 43B dtor 包装／0x6f05c310 87B 锁构造三变体无缝体（lesson 140 三入口）／0x6f05c950 61B 链拆除析构＝桶回调对语义对合（侵入链容器构造/析构回调族）。
- **面②**：27 宿主 callee 谱全钉（FUN_6f037350×6/FUN_6f0528b0×5/FUN_6f038ae0×7 跨带共享＋各带专属）；**DAT_6fbb81d4＝引擎全域 BSS 缺省单元**（无文件镜像＝va2off 拒读机读证实·e0134 镜像 0x3fa3faf7 运行期外部读既档·3611 站九十带全域散布＝27 宿主中 4 宿主 5 站读引用站级新钉）。
- **面③**：census 六宿主 caller 谱＝**5 站三域**（0x6f34 CGameUI 域带两站直调 0x6f34e10a/0x6f34d62c＋0x6f3a 带×2＋0x6f1e×1＋两宿主零）＝装配带内零＝**R568「caller 全零」表述精化**（历史节原文不回改）＝this 传递链首环机读。
- **面④**：0x6f1c1f23 两通道零（E8/E9 零＋rdata/data dword 零）＝类名静态面不收敛负结论带界·沿留维持。
- **面⑤**：FUN_6f39c560 75B＝掩码桶查成员谓词 own-body（全局注册表 [0x6fbe6dbc]/[0x6fbe6db4]·12B 槽线性扫·caller 恰 1∈FUN_6f355210）；FUN_6f3ac9f0 154B＝注册节点查取/惰建＋三串装载 own-body（FUN_6f39c350 惰建·cap {0x104/0x40/0x400}·callers 恰 2 全∈FUN_6f355210）＝**RegisterBuffOnce 链闭包＝FUN_6f355210 是两件全部 caller 所在体（下游零逃逸）**＝buff 注册节点登记链机读闭环；FUN_6f322c30 既档复钉 extent [0x6f322c30,0x6f322caf) 127B/57＝e0294 118B/50 真界精化勘正候选＋**随带勘正＝增补四十六沿留指针「R571 起」自指针笔误**（R567 同型第二例·台账侧 R572 正确两档对读机读核·历史节原文不回改）。

### 验证

探针 evidence/parsers/probe_e0328_cinegate_ev38.py（S0＋E1–E6·SEQ 全元组对拍 builder 机械生成 pins12 机械源）；--write 双跑＋--check 复跑三跑同哈希（读数见落库提交消息）；evidence_index_format 落 blob 后 6/0；全量未跑（多窗口令）。

### 落库面

e0328.md 增补四十七＋台账 R572＋tr-battle 前沿 R572＋EVIDENCE.md E-0328 行加 token「；五件面沿留清账（12-19 R572）」＋probe/summary 两新件（cinegate_ev38 谱）＋本续笔（工作树形）。工作件留 .local/battle-cinegate-ev5-r570/（recon11-12/pins12/gen_probe38b/模板/run5-9 日志）不入仓。沿留 R573＝①census caller 五站宿主业务名②FUN_6f05cdf0 708B 深面③27 宿主各带专属 callee 名④FUN_6f39c350 惰建原语⑤0x6f05fe70 体语义。**R571 沿留五件就此域窗闭合**·落库即收班不自任接续。


---

## 续笔：续棒三刀（battle 台账 R574·R572 沿留移交五件域窗清账）

### 目标

R572 节沿留移交①–⑤＝①census caller 五站宿主业务名②FUN_6f05cdf0 708B 深面③27 宿主各带专属 callee 业务名④FUN_6f39c350 惰建原语 own-body⑤0x6f05fe70 体语义。

### 对账

同窗续棒令三（本会话第 2 次到限刀）；fetch 零前移；台账末节现读 R572＝初取 R573＝**撞号三度**＝CINEWIRE-EV5（a6e57da4b）先落库 R573/增补四十八（R570 沿留 SMF 面·与本窗零交集·其沿留指针预占 R574 面）＝本窗让号改取 **R574/增补四十九**（「第574轮」pickaxe 零命中）；班中基点前移四笔（4f4a3e898/94343c326/203b60438/a6e57da4b·零交集）；件名 cinegate_ev39 零占用；Game.dll sha256 核符；sentinel clean。查库先行＝五件面零在档＝空洞成立；既档名素材（FUN_6f038ae0 容器惰建/FUN_6f0434f0 注销/FUN_6f043700 注册/FUN_6f206680 PEVT/FUN_6f0528b0 族软浮点/FUN_6f652c40 vt 族）＝join 面引用即闭。

### 定谳（五件全闭·详情=e0328.md 增补四十九节）

- **面①**：census caller 五站宿主＝五站四宿主。**0x6f34d500 871B/270＝AttackNotify 域体**（四串锚站 0x6f34d633/0x6f34d852→0x6f98b86c AttackNotifyDelay·0x6f34d6ab→0x6f98b880 AttackNotifyRange·0x6f34d796→0x6f98b8a0 PingAttackColor＝PDB 同级机读锚·caller 0x6f3585e7 0x6f35 带）＝census [+0x5c] bit8 门消费域＝攻击通知延迟＝R571 装配伴生体下游消费语境首环机读。余三宿主孤儿形（0x6f1efcf0 72B/0x6f3aa414 286B 双站/0x6f34e100 15B 微体·零串锚零 vt 零引用＝静态不收敛沿留）。
- **面②**：FUN_6f05cdf0 子装配体 own-body 708B/226 全 SEQ（vt 四站对合 R571 既钉）；callee 谱九件（FUN_6f1205ce delete tag〔R569 join〕/FUN_6f771b16〔e0278 join〕等）；**caller 恰 1＝0x6f05d426∈FUN_6f05d420（R572 dtor 包装站）＝消费闭环**。
- **面③**：专属 callee 族代表 12 件侦察＝**八代表容器惰建+注销配对惯式全符**（FUN_6f038ae0〔e0256〕+FUN_6f0434f0〔e0213〕各带同构）；既档名 join 8 件（事件注册/软浮点三原语/PEVT 广播/vt 族/int 属性写族/键 0x1f 装载/motion 域）；0x6f5aa950/0x6f5aab10＝cells-scan 站谱形既档＝0x6f5d 带域归属；余带内 callee 静态不收敛沿留。
- **面④**：FUN_6f39c350 156B/64＝**掩码容器查/建原语 own-body 全形**（[esi+0x24] 掩码门→FUN_6f39b830 初始化→FUN_6f39e490 查/建）；callers 恰 2 {0x6f39e7de 新钉·0x6f3aca38＝R572 miss 臂既钉}＝与 FUN_6f39c560 谓词同族对合。
- **面⑤**：FUN_6f05fe70 67B/29＝**链清扫环 own-body 全形**（计数环逐项双向摘链＝0x6f05c950 桶析构回调批量前置＝桶回调语义闭环）。

### 验证

探针 evidence/parsers/probe_e0328_cinegate_ev39.py（S0＋E1–E6·SEQ builder 机械生成 pins13 机械源）；--write 双跑＋--check 复跑三跑同哈希（读数见落库提交消息）；evidence_index_format 落 blob 后 6/0；全量未跑（多窗口令）。生成期自检红族全检查侧（E1 串锚站址/串 VA 两形辨析＝body_strs hex(a) 是 push 指令站非串 VA／E3 _c3 定义序／E6 断言 token 三条形态——机器读数为准改断言零钉值改动）。

### 落库面

e0328.md 增补四十九＋台账 R574＋tr-battle 前沿 R574＋EVIDENCE.md E-0328 行（瘦身迁 R567 token 至增补四十二承载·加「；沿留五件清账（12-19 R574）」·格 150/160）＋probe/summary 两新件（cinegate_ev39 谱）＋本续笔（blobfile 形）。沿留 R575＝①0x6f34d500 871B 深面②三孤儿宿主业务名③FUN_6f39b830/e490 查建对④0x6f3769e4/0x6f3585e7 所在体⑤cdf0 callee 九件业务名。**R572 沿留五件就此域窗闭合**·落库即收班（续棒三到限·后续归新窗）。
