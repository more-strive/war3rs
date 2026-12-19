# 任务记录：BATTLE-GRPWIRE-EV（battle 台账 R584·纯取证零码·R582 节沿留移交②③取证）

- 窗口：ZCode 派工体系窗（GLM-5.3-Flash），battle 线取证窗，2026-12-20。
- 任务书基点 HEAD=d38a403b1；落库前终基=提交时 HEAD（见提交消息对账句）。

## 目标

R582 节沿留移交②③取证（E-0328 增补五十四沿留⑤⑥ + E-0129 域既档谱 join；直接补齐在跑写码窗 BATTLE-CTRLGROUP-W2 R583「组唤回运行期接线」的登记阻塞项）：

- ② FUN_6f0576f0 业务名/q(0) 语义（own-body 全 SEQ＋E-0129 域既档谱 join·业务名不发明）。
- ③ wire 实参「组号+4」语义未证（站点钉值承载→机械定谳）。
- 可选余量④（FUN_6f274c60/FUN_6f46ffc0/FUN_6f78bfc0+回调 0x6f37a7d0/FUN_6f26ff80）＝量力评估后未展开（沿留承原样）。

## 证据 ID 与资源/REA 依赖

- 消费既档：E-0328（增补五十三/五十四定谳①＋R580/R582/R583 消费注记）、E-0262（0x18 包装族 wire 表）、e0210d18-sendband.txt（码imm32/子码imm16 构造证据）、E-0121（锁组/sink 桶锚·FUN_6f057830）、E-0129（同带原语谱·杀柄/定时器/分发器）、R571 增补四十六（ctx ctor FUN_6f05c620·handler 注册表 0x6f9565fc..618）、R574（cdf0「子装配体」）、e0325（模态窗查询三站 {2,1,0}）、e0335（FUN_6f373c00 第 4 参「int *pFlag?」占位）、R578（组号门/写入原语）、e0341（cs_init 0x6f157040 正名＋锁 ctor/dtor 对 join）、e0313（push 0x57 断言 join）。
- 零新 REA job（查库先行·空洞成立后全部零桥 capstone＋PE 直读闭合）。

## 未决项

1. EvtSched 元素 +8 值 0 元素的插入方运行期频道（FUN_6f05bb10/bab0/getter FUN_6f05bda0 三通道零静态引用＝函数指针/数据站频道候选）——沿留①。
2. 0x112/0x113 两 tag 的注册方与业务名——沿留②。
3. FUN_6f05b470 595B 大派发逐支＋FUN_6f05b2b0 172B own-body——沿留③。
4. ctx +0x5c 静态数组 29 槽逐槽＋handler 注册表七项逐项语义——沿留④。
5. FUN_6f0578d0 六网络带宿主逐支——沿留⑤。
6. 0x17 pair 构造环 FUN_6f69f5f0 body 未逐句（R583 登记阻塞余面）——沿留⑥。
7. 可选④四体承原样；FUN_6f373c00 快照核 2121B 承原样（R582 沿留①）。

## 实现范围

- **定谳③（wire 面）**：FUN_6f69f8d0 E8 全镜像恰 1 站 0x6f37a051∈FUN_6f379b40；站窗 mov ecx,[ebp+8]＝原始 arg1＝组号原值（S1 组号门 cmp edi,0xa；caller 0x6f3768a5 push ebx=[ebp-0x10]）；wire 块跳入边恰 0；[ebp+8] 全体写站恰 5（S3 三写在拷贝/早退路径）→ wire 站可达路径上 [ebp+8]≡组号原值。**「+4」机读根＝S3 容器 A→B TRef 拷贝环行走指针 add edx,4@0x6f379e65；拷贝路径早退返 1 不经 wire 站＝R581「组号+4」勘正候选成立（历史节原文不回改）**。包布局 {+8 0x000a0018, +0x14 word 0x18, +0x18 byte 恒 3（模式字节 [ebp-0xd] 唯一写站 0x6f379eb9 恒 3）, +0x19 byte 组号}；FUN_6f69a920 提交链；定义侧 FUN_6f69f5f0（0x17）同零 +4；Realize 布尔对合。
- **定谳②（sink 面）**：FUN_6f0576f0 域归属＝EvtSched（'EvtSched.cpp'@0x6f956624 等三串 byte-find 机读；R581 沿留⑤/R582 沿留②「E-0129 定时器域窗」指针勘正候选）；sink 注册表结构首钉（动态桩 0x6f002490/0x6f0025a0＝{CS 0x6fbb8800＋锁组 TSStaticArray(0xc,8)@0x6fbb8820＋桶组 TSStaticArray(0xc,8)@0x6fbb8880}·桶头 [idx*12+0x6fbb8888]）；**桶链节点＝R571 ctx 对象 JOIN**（FUN_6f05c620 ctor/工厂 FUN_6f05df90 0x214B/型表 0x6f9565fc..618/分型池描述符/拆卸 0x6f05fb10→FUN_6f05d420→cdf0 正名）；q 79 调用站全镜普查谱 {0:25,1:9,2:19,0x112:9,0x113:8,unknown:9}；q(0) 预算支→**FUN_6f373c00 第 4 参＝q(0) 返回值（e0335『int *pFlag?』占位闭合·九参形机读）**；元素机件族（添加方 FUN_6f05bb10 三通道零·值 0 元素业务语义沿留）；派发孪生 FUN_6f0578d0（6 网络带 callers）/FUN_6f0579b0（FUN_6f30f170）＋[ctx+0x2c]==2 拒收门；杀柄 FUN_6f057790→FUN_6f0605e0。
- 落库账目：docs/evidence/e0328.md 增补五十五节＋台账 R584 节＋tr-battle 前沿 R584 行＋EVIDENCE E-0328 行（瘦身两段＋新 token）＋探针/摘要两新件＋本记录。crates/ 零触碰。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_e0328_grpwire_ev43.py：--write 三跑同哈希 **sha256 c72000eafd9839edc82a748be0269f348c43f44c1616d018e343183d94b0e52c**（28/0 SELF-CHECK）＋--check 复跑 **29/0**（含摘要哈希对拍）。
- 探针 sha256 1a6cfe61a23eb9311b310447efd562f7926260e0cce4b25f2595c1ebd027f6dd（45247B）；摘要 evidence/summaries/e0328-grpwire-ev43.txt（9397B 纯 LF）。
- PIN=builder gen43.py→ev43.json→build43.py 自 Game.dll 机械读数注入零手抄；生成期自检红四笔全检查侧（backwin 拟合方向/ctor idx 手数/adder idx 手数/K6 +0x1cc 写形）——机器读数为准改检查侧零钉值改动。
- evidence_index_format：落库后跑（本窗改 EVIDENCE.md 行；读数见提交消息/收班简报）。
- 全量未跑〔多窗口令〕；纯取证零码无 cargo 面。

## 对账纪要

- 开工 fetch HEAD==origin/main==d38a403b1＝调度基点。班中基点前移五笔：83512a2d2（menu R518 补删）/acfe08085（menu R519）/18a872d4d、9e8736323（audio 轮 93）/**18c974e5a（CTRLGROUP-W2 三棒 R583＝同台账面·其沿留登记阻塞面＝本窗定谳对象·让号形取 R584）**/5f0412bb9（render R246）——逐笔核触及面与本面零行为交集。
- 台账取号：R583 已被三棒窗占用（先落库保号），本窗取 R584（`## R584`/「第584轮」全库零命中）。
- 件名谱：grpwire 零占用（jobs/ev43-* 为旧 REA job 名异族不撞）。
- 盘面他窗在途件（BATTLE-CAMFOLLOW-W camstate/camfollow/cam_camfollow_e0340/battle-camfollow-w 任务记录＋sdbhost20 两 M＋audio-hitcc-ev.txt M＋.local tail ??）零触碰零卷入。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 S0）。
