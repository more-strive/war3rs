# MENU-BTNKEY-EV 任务记录（2026-12-18）

## 目标
E-0246 两取证子面（调度指派兑现，台账 R465 后取号 R466）：①未决⑤残余「弹窗按钮 OK/Yes/No 逐钮↔kind 对应」（弹窗按钮点击面未接）＝静态走查（回投链 E-0272 既档引用不重证）；②「模板消费帧未证」＝弹窗模板帧消费链接证。

## 证据 ID 与依赖
- 消费既档（零重证）：E-0246（事实②模板表/关闭链＋raw e-display FUN_6f29c500 伪码＋消费注记五）；E-0272（刀三 kind 值域 {0,1,2}＋事实③键路＋沿留清单⑤改判行）；E-0178（§A1 装配伪码＋§D 8 绑定＋未决① 0x97723c 引用位）；E-0102（FUN_6f0bf020 注册原语约定＋fire 链）；E-0117（聚合型注册读法）；E-0294（R442③/R464 6f0a62a0 宿主地图＋FUN_6f0a62a0 体级 ret 0x14）；e270n raw（六窗字节交叉）。
- 新取证：`evidence/parsers/probe_e246e_btnkey.py`（零桥 capstone 5.0.7＋PE 直读，`python -I` 双跑）→ `evidence/summaries/e246e-btnkey.txt`（**110/110 PASS，双跑同哈希 `1233e8979a0dc66bcd2320fe7edb4437a0f9dde4395472d9fa7196039a485d45`**，纯 LF 7069B）；基线 Game.dll `e04d1716…0c3a`（S0 断言）。零 REA job、零 War3.exe 启动/attach、零视觉判读。

## 定谳（详见 docs/evidence/e0246.md 批 e 节）
1. **逐钮↔kind**＝CDialogWar3::slot3 帧比较体 0x6f296580（0x74B）：DialogButtonOK(+0x194)→close(kind=0,flag=1)、DialogButtonNo(+0x19c)→close(kind=2,flag=1)、DialogButtonYes(+0x198)→close(kind=1,flag=1)；门 event+8==0＝装配期注册事件号 0（注册↔分发闭环）＋[+0xb0]&3 可见门＋载荷 event+0xc=被点钮帧指针；xref＝E8/E9 零直调、.rdata dword 唯一 0x6f97716c（=slot3 槽位）。
2. **装配期**＝slot55 体 0x6f28fcf0 三注册站 0x6f28fe4b/5b/6b＝`FUN_6f0bf020(ECX=钮帧, push 0(事件号)/esi(宿主)/1)`——E-0178 §A1「键 usercall 伪影」解明（Ghidra 丢 ECX 渲染 `FUN_6f0bf020(0,in_ECX,1)`）；ECX 装载点=守卫链中段 0x6f28fdfc＋站间 0x6f28fe50/60。
3. **CDialogWar3 vtable RTTI 走查**（COL 0x6f97715c→TD 0x6fb895a8→`.?AVCDialogWar3@@`；表基 0x6f977160；COL 的 TD/CD 字段存直接 VA 非 RVA——配方注记）：slot3=0x6f296580／slot20=0x6f297050／slot21=0x6f297630／slot55=0x6f28fcf0；**E-0178 未决①收窄＝0x6f97723c 唯一引用位=slot55 槽位（屏族 FDF 装配槽约定，OptionsMenu slot55=0x6f2902c0 同构）**；邻位 COL 0x6fa7f19c→CDialogDismissedEvent。
4. **模板消费帧闭合**＝FUN_6f29c500 施加站 0x6f29c51f `mov ecx,[edi+0x190]`→FUN_6f0a62a0(模板表[mode],0,0,0,1)——消费帧=**+0x190 DialogIcon**（模板 .blp=图标贴图非弹窗背景）；模板表[3]复用[1]指针（0x6f975cc4）；显隐组两支字节级钉死。
5. **勘正候选**：E-0272 刀三「COptionsConfirmDialog 键路三支」标签＝COL 实读宿主 CDialogWar3 误植候选（归 E-0272 域窗复核）；邻域 +0x194/+0x198 数字槽 setter 族（0x6f29c5d0/0x6f29c670·FILEPROGRESS_UNKNOWN/ERROR 键串+'%u'）不在 CDialogWar3 84 槽内＝类归属未钉沿留。
6. slot21 键路 0x6f297630 ESC→[+0x184]/回车→[+0x180]＝w19 消费注记零漂移复钉（e270n 六窗交叉同值）。

## 未决项（移交 R467 起）
①邻域数字槽 setter 族类归属（FileProgress 候选·0x6f29c5d0/0x6f29c670 COL 走查按需）；②COptionsConfirmDialog 与 CDialogWar3 表关系（0x6f97724c/0x6f977274 两邻 COL 候选）；③模态查询 FUN_6f292320 表属（不在主表 84 槽内）。
**范围外移交（归属窗处置）**：E-0264 开发列整格 119 字超 100＝HEAD blob（8809fff7）既有红（evidence_index_format「列内容_开发增补整格上限」）——非本窗登记行，归 E-0264 域窗（UPRES-W/HPBAR-W/CMDBAR-CORE-W 写码线）迁段处置，本窗不代修。

## 实现范围
纯取证零码：e0246.md 批 e 节＋EVIDENCE.md E-0246 行（开发列去「模板消费帧沿留」＋增补列加批 e 段）＋tr-glue.md（可写刀行 E-0246 段更新为弹窗按钮点击面可写刀＋前沿 R466 置顶）＋台账 R466 节＋探针＋摘要＋本记录。零 crates 触碰（工作树 crates 面四 M＋一 ??＝他窗在途，零触碰零卷入）。

## 验证结果（实际输出）
- `python -I evidence/parsers/probe_e246e_btnkey.py` 两连跑全 PASS（110/110），摘要 sha256 双跑同值 `1233e897…5d45`。
- `cargo test --test evidence_index_format`（隔离树 .local/iso-btnkey＝archive HEAD 干净基线＋拷本窗 5 件＋独立 target——主树 lib 编译被他在途 EntityId E0425 挡）：**5 passed / 1 failed**——唯一红＝E-0264 开发列 119 字（HEAD 既有红，见上移交）；本窗 E-0246 行整格/列长/链接断言全绿。
- 全量未跑（多窗口令）。

## 收尾
- git status 复核本窗文件圈定提交（window_stage.py commit，BLOBFILE 显式 --base 提交前重 fetch）；探针草稿与隔离树、独立 target 均在 .local/（可再生成，留 .local 不入仓）。
