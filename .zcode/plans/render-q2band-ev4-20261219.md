# 任务记录：RENDER-Q2BAND-EV4（render 台账 R239·纯取证零码取证窗）

## 目标
消费 render 台账 R238 节「沿留移交」五件中的静态取证三件（①SEH 群七亚形逐形语义②hit_cc 两体尾判定③0x6f7947a0/0x6f7bc360 深层）；④三桩 ObjectChance/'.H' 域业务名（运行期/谱域窗）与⑤'.G'/'.I' 运行期他机＝归域窗/他机，承原样不派。零 War3.exe 启动/attach、零 REA job、零视觉判读、零 crates 触碰。

## 证据 ID 与资源依赖
- 基档＝docs/evidence/e0291.md（取证注记九 R237/注记十 R238 既档 PIN：seh13 逐体 seq_head、cb_78d7e0/cb_7a74d0 own-body、none_hosts hit_cc 两体）。
- 既档 join＝e0341（FUN_6f771ab4 eh ctor 迭代器注册/FUN_6f77121f atexit 族/FUN_6f1571f0+0x6f157100 通用 dtor/ctor 对/FUN_6f1571e0 销毁原语/FUN_6f018e60＝TRefInstanceIdTable<Net::NetPlayer,8> ctor/FUN_6f018f20＝锁对象 ctx+0x20 域）、R238 ③（EnterCS 0x6f1577e0/LeaveCS 0x6f158440 CS 对）、R237 ④（1B 裸 ret 占位体形）、e0274（刷新序接绘制序承载）。
- 目标二进制＝testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a（动前实跑一致，探针 S0）。
- 通道＝零桥 capstone＋PE 直读（evidence/parsers/probe_e0324_doodad_audio_static.py 基建 load_pe/va2off）。

## 实现范围（三件全闭合）
1. **①SEH 群 13 体逐体语义**：逐体机读字段全表（回调靶/计数 flag1==flag2/elemsz 0xc×2/slot 三元组/init10/seh 入口/state 旗 [1,0,0xffffffff]/尾 call 0x6f1571e0）；十回调三通道普查（E8 全零/E9 恰 0x6f7a7590 一站＝0x6f938623 unwind 转发 thunk/dw 三站类）；**勘正候选＝R238 七 sha 组中 123B flag=1 三体（540/880+930/be0）结构同构被滑窗掩码拆三形**（mov [ebp-0x10],imm32 k 窗 straddle 泄漏·机读 diff {35}/{36}/{35,36} 与窗口并集预测双锁）＝语义亚形实 5；**13/13 init 孪生双向对拍全中＝MSVC 动态析构整链机读闭环**（init 体→atexit 0x6f77121f→SEH 拆卸体→eh dtor 迭代器×2→元素 dtor→0x6f1571e0 终拆）＋孪生/构造器 13 行全表＋e0341 join。
2. **②hit_cc 两体尾判定（勘正候选）**：0x6f144440（197B/65）/0x6f144e00（37B/13）真界闭合＝hit_cc 系 walk 伪影（E9 尾出靶 0x6f158440 计入 jmax→ret 判非真尾→线性撞 cc 墙）；修正 walk（jmax 摒 jmp）两体同界 ret_cc11；A 双 E9 尾出＋早退 ret＋cc 墙 11B 后 1B 裸 ret 占位体@0x6f144510；B 单 E9 尾出＋早退 ret＋cc 墙 11B 后无缝邻体序言@0x6f144e30；内部 jcc 全在真界。
3. **③0x6f7947a0/0x6f7bc360 深层**：67B/27 条 ret_cc13 双孪生体（hex 流逐字节恒等·delta 0x27bc0·相对渲染行恰 5）＝挂起释放链冲刷原语 27 条 SEQ 全钉；三通道普查 E8 恰 1（各自回调体首站）·E9/DW 全零＝SEH 群回调私有助写定谳；环终止性承 [edi+8] 外部再置＝静态未决（不臆断）。

## 未决项（沿留移交 R240 起·按需域窗）
①八回调 own-body（0x6f7a7590/0x6f7a7610/0x6f83de80/0x6f858bf0/0x6f858cb0/0x6f86cfe0/0x6f86d020/0x6f8789b0）；②hit_cc 两体上游 caller 谱（声域停播/注销链域窗）；③0x6f157040/0x6f157100/0x6f1571f0/0x6f1571e0 四原语 own-body（0x6f15 域窗）；④880/930 双 init 孪生重复注册语义（静态域窗）；⑤'.G'/'.I' 运行期他机（承原样续交）。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_render_q2band7_ev.py：`--write` 双跑＋`--check` 复跑三跑同哈希 sha256 2913c1e4c77fa65e81764468cba7f2af8d463fbc8eb3bd8af0c93aeef7334ca1；TOTAL 354 PASS 354 FAIL 0；摘要 evidence/summaries/render-q2band7-ev.txt 3729B 纯 LF；探针 sha256 84f6d7430d22402d527fb802edf7db650080b68d5cec8e4234c279de48df3622·33939B；PIN 表=builder gen_probe7.py 机械注入零手抄。
- cargo test --test evidence_index_format：落库后补跑读数（见下节）。
- 全量未跑〔多窗口令〕。
- 生成期自检红两笔全自身面：123B 体 seh→cb 间寄存器推送实 3 枚（eax/ecx/eax）固定偏移错位＝改寄存器跳过式定位；E4 叙述 delta 0x27c0 与机读 0x27bc0 不符＋E1 state 旗叙述 [-1,1,0,-1] 与机读 [1,0,0xffffffff] 不符＝机器读数为准改叙述零钉值改动。

## 对账
开工 fetch 后 HEAD==origin/main==572c9fc6d（前身 R238 收班点）；落库前基点前移三笔全零交集 {0a504ab9d（MENU-MAPLIST7-EV menu R509）＋885bea5e0（BATTLE-CINEWIRE-EV5 battle R575）＋9ba619939（menu 任务记录补录 docs）＝EVIDENCE 行变更 {E-0328/E-0273} 与本窗 E-0291 行行级不相交＝四 blob 全部自 9ba619939 HEAD 真身重建·显式 --base}；台账末节现读第238轮；第239轮 pickaxe 全库零命中；「取证注记十一」e0291 零命中＝面 virgin；前身窗 sess_ab0b784e 现读 idle＝已收班形态零撞车；盘面他窗在途件（sdbhost20 两 M）零触碰零卷入；sentinel clean。

## 账目
docs/evidence/e0291.md（取证注记十一）＋.zcode/plans/worldrender-parity-ledger.md（R239 节）＋docs/tracks/tr-render.md（前沿 R239 置顶＋可写刀新行「q2 带农场静态拆卸链还原」）＋docs/EVIDENCE.md（E-0291 行增补列尾加 token＋早段瘦身迁详情档）＋probe/summary 两新件＋本记录。工作件留 .local/render-q2band-ev4-r238/（recon1-4/gen_probe7/template7/land1/blobs239）不入仓。

## 续笔：RENDER-Q2BAND-EV4 续棒（render 台账 R240·调度续棒令）

### 目标
消费 R239 节沿留移交五件中的静态两件（①八回调 own-body＋④880/930 双 init 孪生重复注册语义）；②声域停播/注销链域窗、③0x6f15 同步/生命周期域窗＝归域窗不派；⑤'.G'/'.I' 运行期他机＝承原样。

### 实现范围
1. **①八回调 own-body 全表**：0x6f7a7590/0x6f7a7610/0x6f83de80/0x6f858bf0/0x6f858cb0/0x6f86cfe0/0x6f86d020/0x6f8789b0＝61B/22 条 ret_cc3 全族单形（逐体 sha 全异·模板归一逐行恒等 22/22·唯 call 靶异）＝与 R238 既钉两形合流＝十回调全族闭合＋caller census 复钉。
2. **②十冲刷原语谱（①callee 面闭合）**：八新 callee {0x6f7bc440/0x6f7bc4d0/0x6f841140/0x6f865110/0x6f8651f0/0x6f875c20/0x6f875c70/0x6f879c50}＝67B/27 ret_cc13 模板恒等（hex 流逐字节恒等·唯地址差·与 R239 既钉同流）＋E8 恰 1＝各自回调体首站＝一一映射全表钉。
3. **③④死孪生定谳（勘正候选）**：880/930（及 3c0/440 同构对照）＝死孪生非双活——init 孪生 B（0x6f018d10/0x6f018470）三通道（E8/E9/全镜像 dword）全零＝不在 .rdata CRT init 表＝死体；其 atexit 的 SEH 体（0x6f94d930/0x6f94d440）传递性死＝运行期拆卸只走 880/3c0 各一次＝无双构造无双拆卸；活体 A init 表在档 {0x6f950984/0x6f95091c}；init 孪生 op 级模板恒等（差异恰 6 行＝seh 入口/rel32×3/atexit push/rel32）。

### 未决项（R241 起）
①十冲刷原语深层（[edi+8] 挂起链写方谱＝池挂起语义域窗）②hit_cc 两体上游 caller 谱（声域域窗承原样）③0x6f157040/0x6f157100/0x6f1571f0/0x6f1571e0 四原语 own-body（0x6f15 域窗承原样）④'.G'/'.I' 运行期他机（承原样）。

### 验证结果（实际输出）
- 探针 evidence/parsers/probe_render_q2band8_ev.py：--write 双跑＋--check 三跑同哈希 sha256 8b79d414baea325f070da6287c92e7ce900f3acc318b02ae953db2d44c9f109c；TOTAL 113 PASS 113 FAIL 0；摘要 evidence/summaries/render-q2band8-ev.txt 2688B 纯 LF；探针 sha256 98d2de45d66fb11be97da0e828e65146a3d7c3f088a11801f5488e856cd62ffe·20007B。
- cargo test --test evidence_index_format：落库后补跑读数（见下）。
- 全量未跑〔多窗口令〕。
- 生成期自检红一笔全检查侧：归一化漏 push imm32 形（seh 入口/atexit push 是 5 字节 push 非 call/jmp）＝E3 op 级恒等断言两红——机器读数为准改检查侧零钉值改动。
- 侦察期误读一笔自查：recon5 的 21/22 恒等读数＝len(h)==5 字节/字符混淆（hex 串 len=10）＝修正后 22/22；recon6 归一化同坑。

### 对账
开工 fetch 后 HEAD==origin/main==a3fd977cb（battle R576/menu R510 后·零前移）；台账末节现读第239轮；第240轮 pickaxe 全库零命中；「取证注记十二」零命中＝面 virgin；盘面他窗在途件（cinewire-ev5 任务记录 M·sdbhost20 两 M·smfwrite_ev38 两 ??·maplist8 两 ??）零触碰零卷入；sentinel clean。

### 账目
docs/evidence/e0291.md（取证注记十二）＋台账 R240 节＋tr-render 前沿 R240 置顶＋EVIDENCE.md E-0291 行（增补 token＋早段瘦身迁详情档〔农场东界定谳（12-19 R234）删＝承载=e0291 取证注记七 R234 在档机械核·零丢失〕）＋probe/summary 两新件＋本续笔。工作件留 .local/render-q2band-ev4-r238/ 不入仓。

## 续笔二：RENDER-Q2BAND-EV4 续棒二（render 台账 R241·调度续棒令·本会话续棒二到限）

### 目标
消费 R240 节沿留移交四件中的静态一件（①十冲刷原语深层＝池挂起链写方谱·ctor 侧闭合）；②声域域窗、③0x6f15 域窗承原样不派；④'.G'/'.I' 运行期他机承原样。

### 实现范围
1. **①十数组 ctor own-body 全表**：0x6f78d660/0x6f7a5450/0x6f7a54b0/0x6f7a54f0/0x6f83dca0/0x6f857e60/0x6f857ec0/0x6f86c600/0x6f86c620/0x6f878710＝32B/9 条逐字节恒等单形（十 sha 全同 628a3e87 系·hex 流恒等·op 流恒等）＝租约元素三字段初始化原语 {+0=0·+4=node 链·+8=~&node 补码哨兵}＝E8 直调全零＝eh ctor 迭代器函数指针通道＝dw 站全表（init 孪生含站＋域内站分类·0x6f857ec0 双孪生站＋五域内站）。
2. **②哨兵编码语义闭环**：ctor 写站 [ecx+8]=~&elem+4（负值哨兵＝无挂起态）↔冲刷原语 jle 门（>0＝挂起描述符）↔回调 not ecx 哨兵还原↔hitcc-A +0x20/+0x24 同构释放惯式五行＝三处惯式一编码＝租约元素布局全解＝「计数 ≤0 取反」惯式源头发明站定谳；+8 正值挂起写方＝池分配路径＝寄存器间接静态不收敛＝沿留登记。
3. **③对照面（防混淆机读）**：E-0071 池原语三体 extent/kind 复钉（0x6f04d0f0 81B/31 ret_cc15 ctx 挂起链清扫＋Ordinal_403 逐节点 delete｜0x6f04d150 156B/66 ret_cc4 池分配＋inc ctx+8｜0x6f04d1f0 21B/9 ret_cc11 池释放＋dec ctx+8）＝池 ctx+8 计数器与元素 +8 哨兵两形对照＝深层归池域窗沿留（零越域）。

### 未决项（R242 起）
①+8 正值挂起写方谱（池分配 armed 站＝池挂起语义域窗续交·静态不收敛项）②hit_cc 两体上游 caller 谱（声域域窗承原样）③0x6f157040/0x6f157100/0x6f1571f0/0x6f1571e0 四原语 own-body（0x6f15 域窗承原样）④E-0071 池原语深层（池域窗续交）⑤'.G'/'.I' 运行期他机（承原样）。

### 验证结果（实际输出）
- 探针 evidence/parsers/probe_render_q2band9_ev.py：--write 双跑＋--check 三跑同哈希 sha256 2d8b1e10de3254a7723728694b41db552ba766cb8abeca1cc79c660c8604171e；TOTAL 114 PASS 114 FAIL 0；摘要 evidence/summaries/render-q2band9-ev.txt 2537B 纯 LF；探针 sha256 ba25bdea58e110224febbcf0e01f4a8fca1ea6fe82d49eb5113b6143cf4ea4ca·16770B。
- cargo test --test evidence_index_format：落库后补跑读数（见下）。
- 全量未跑〔多窗口令〕。
- 生成期自检红三笔全检查侧：twin_extents（起点，终点）形误作（起点，长度）判别＝E3 22 红；E2 exp 行 lea 渲染带 dword ptr 前缀误置；E2 回调哨兵行字符串判别改结构行判别——机器读数为准改检查侧零钉值改动。

### 对账
开工 fetch 后 HEAD==origin/main==35ee14963（menu R511 后·零前移）；台账末节现读第240轮；第241轮 pickaxe 全库零命中；「取证注记十三」零命中＝面 virgin；盘面他窗在途件（sdbhost20 两 M）零触碰零卷入；sentinel clean。

### 账目
docs/evidence/e0291.md（取证注记十三）＋台账 R241 节＋tr-render 前沿 R241 置顶＋EVIDENCE.md E-0291 行（增补 token「；十 ctor 单形＋哨兵编码（12-19 R241）」＋早段瘦身迁详情档〔农场分域谱＋S 核 157＋四件闭（12-19 R236）删＝承载=e0291 取证注记八 R236 在档机械核·零丢失〕）＋probe/summary 两新件＋本续笔。工作件留 .local/render-q2band-ev4-r238/ 不入仓。
