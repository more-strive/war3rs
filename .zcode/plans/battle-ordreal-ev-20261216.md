# BATTLE-ORDREAL-EV 任务记录（2026-12-16·battle 台账 R415·纯取证零码窗）

## 目标
消费 battle 台账 R414 沿留移交（R415 起）①⑤，随窗复核⑥勘误候选：
- ① FUN_6f2735e0（1453B 订单 realize 体）全转录＋[0x6fbb81d4] 缺省值语义定谳。
- ⑤ FUN_6f33bcb0 逐返码语义 1/2/3 与 FUN_6f33d980 门内表。
- ⑥ R413 消费期勘误候选①②复核回写。
勿取＝沿留② CGhostImage 全表（对象域）、③ [CUnit+0x5c] 位业务名（E-0318/E-0340 域窗）、④ 42 击彩蛋服务端/运行期件（他机）、⑦ 产品侧接线（消费刀面）。

## 开工对账
- fetch 后 HEAD=84722c83（调度基点 8ddfbf57 后班中用户手开窗两笔 2eba7bed/84722c83 先落＝选集域与本窗零交集）；台账真身末节现读 R414＝取号 R415 零撞号。
- 落库前重 fetch＝origin 顶 3930401b（班中 22283b09 audio 对账核转＋3930401b menu R432 先落＝与本窗三共享档零交集）；battle 台账末节重读仍 R414＝零撞号。
- 基准哈希 Game.dll e04d1716…0c3a（探针 T0 内置断言）；War3.exe 487622df…5e0f2 沿用（本窗零 War3.exe 读取）。
- 任务面①查库命中＝FUN_6f2735e0 全转录 R400（CTARGET-TAIL-EV2）在档（469 指令 23 call·evidence/summaries/ctarget-tail-ev-20261216.txt S5–S8 段 753 行含 469 行转录）＝join 引用即闭零重转录；真增量＝[0x6fbb81d4] 缺省值语义（发送体上下文·R396 沿留②原意）。

## 证据 ID 与依赖（查库先行·命中即引零重证）
- R400（CTARGET-TAIL-EV2）：FUN_6f2735e0 469 条全转录/slot59/64/25/FUN_6f635190。
- R398（CTARGET-TAIL-EV）：FUN_6f33d980 门体全转录/IAT 断言/E8 六站。
- R408（BATTLE-REALIZE-EV）：FUN_6f674250 段1/0x6f053b90 原语/「BSS tick 池」命名（本窗翻正候选）。
- e0231：[0x6fbb81d4] 0.0f 恒常量三证（CRT thunk 0x6f001a30）/定时器族列表头。
- E-0279：FUN_6f33bcb0 调用方/后缀表 0x6fb696b4/FUN_6f326240/FUN_6f33ded0。
- E-0129：FUN_6f32da10 播放核结构/FUN_6f144e30 HSOUND 核/cutoff 串/听者 [0x6fbe61b0/b8]（容量 5828B＝本窗勘误候选）。
- E-0151/E-0152：负缓存 FUN_6f335520/FUN_6f31fb60 门/FUN_6f324bd0 勘正。
- E-0149：GetOrAdd 核族 vt+4 虚调五孪生（本窗补第六孪生 FUN_6f32d8d0）。
- WSIM-W25（FUN_6f1ccf30）/e0264（FUN_6f635190 g1 六重门）/e0333（FUN_6f33b410）/R413（勘误候选①②原文）/E-0213 L71（FUN_6f03afb0(&DAT_6fbb81d4)）。

## 实现范围（纯取证·零 crates）
1. **定谳①[0x6fbb81d4]**：BSS dword 槽（.data vsz>rsz 假红坑复核）·CRT thunk 0x6f001a30 写 0·FUN_6f6a0180 缺省支（站 0x6f6a0229 读/0x6f6a0240 缺省支/0x6f6a0253 源支）＝发送记录 +0x40/+0x44 两 dword 缺省 0；同区 thunk 族常量槽 {0x6fbb81c4←−100000/81c8←−10000/81d0←−1/8294←9999/8298←10000/81f8←9}；R408「BSS tick 池」命名翻正候选＝FUN_6f674250 位旗支基值 −100000（选集比较值沉底）；E-0213 L343「+0x16」记法勘误候选＝真位 +0x18。
2. **定谳⑤a**：FUN_6f33bcb0 体界 [0x6f33bcb0,0x6f33befd) 589B/185 条（E-0279 体界首录）·返值 {0,4,透传} 全支 transcription。
3. **定谳⑤b**：FUN_6f32da10 真体界 [0x6f32da10,0x6f32dea9) 1178B/336 条（E-0129 容量勘误候选）·返 3（lea eax,[edi+3] 标签缺失）/0（flags 门）/4×2 站/FUN_6f33dea0 两支。
4. **定谳⑤c**：返码折叠器 FUN_6f33dea0 34B {0→0,1→1,3→2,其他→4}·FUN_6f33bcb0 返值域终表 {0,1,2,3,4}（2=播放成功/1=负缓存/3=缺音/0=门拒/4=环境面拒）·调用方四支语义对合·Pissed −1＝域外防御死值。
5. **定谳⑤d 门内表**：登记体 0x6f335ae0（97B·节点+0x18=GetTickCount+0xfa=250ms 截止·GetOrAdd FUN_6f32d8d0 第六孪生）E8 恰 1 caller 0x6f33de6b∈FUN_6f33ddd0（静态孤儿）；撤销体 FUN_6f33c290（107B）E8 恰 1 caller 0x6f65c508∈FUN_6f65c480（bit16 门·单位清理链）；[0x6fbe5ef4]/[0x6fbe5efc] Game.dll 内零静态写站（.text disp32/imm32＋全文件字节扫描双通道·恰 6 hits 全读形）＝门语义＝单位 ack 音 250ms 节流窗。
6. **勘误⑥复核双绿**：①FUN_6f673640 布尔化 @0x6f673687 = (r != 1)（R396①「＝==1」半句勘误成立）；②FUN_6f6735c0 = YesAttack 确认体（edx=3@0x6f6735fa）·AutoCastButtonClick 真宿主 FUN_6f673620（21B·站 0x6f67362a 与消费注记对合）＝R398 E8 六站列表业务名张冠李戴勘误成立。

## 落档账目
- docs/evidence/e0213.md（增补 BATTLE-ORDREAL-EV R415 节·BLOBFILE 自 3930401b HEAD blob 纯 LF 尾追加·显式 --base）。
- .zcode/plans/battle-parity-ledger.md（R415 节·同口径）。
- docs/tracks/tr-battle.md（前沿行 R415 置顶插入·同口径）。
- evidence/parsers/probe_battle_ordreal_ev.py（新件）＋evidence/summaries/battle-ordreal-ev-20261216.txt（新件·自足含两体全转录）。
- 本任务记录（LF 新件）。
- 工作件留 .local/battle-ordreal-ev/（recon1..18 侦察脚本/f33bcb0_full.txt/f32da10_full.txt/build_blobs.py/blob 件/tmp）不入仓。
- EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰零代修零卷入。

## 未决项（沿留移交 R416 起）
1. FUN_6f33ddd0 登记宿主全形与承载通道（E8 零 caller 静态孤儿＝vt 槽定位·播后登记时序闭环）。
2. [0x6fbe5ef4]/[0x6fbe5efc] 运行期初始化链（双通道零静态写站负结论在档·他机验证面）。
3. [0x6fbe61c4] 前置门业务名（登记体使能旗·听者/音频系统就绪域候选）。
4. CGhostImage 字段全表（照录 R397 沿留①·类布局专项）。
5. [CUnit+0x5c] bit19/25/26/27/16 位业务名（归 E-0318/E-0340 域窗）。
6. 42 击彩蛋服务端消费链与运行期值（他机）。
7. R409 沿留④码→音效标签逐码键控（FUN_6f34fc10 switch）与⑤光标 RGB 表 id9..17 字节补钉。
8. 产品侧接线（FUN_6f38b940 右键分派带接入对局帧/GUI 宿主）归消费刀。

## 验证结果（实际输出）
- 探针 `python -I evidence/parsers/probe_battle_ordreal_ev.py --write`：**PASS=76 FAIL=0**，sha256 = 1d85f7bb3e163269c5620e0c89d030fa1baa79f059e2c63d7d38e42be983bc96。
- `--check` 复跑：same=True（同哈希）。
- 自检红三轮 26 笔全自身缺陷（首轮 18 pin 长度/站址；次轮 7 rel32 5B 尾漏＋expect 45→4d 笔误；末轮 1 源支 11B→12B）逐笔真字节修正＝「自检红先核自己钉值」先例续证。
- 纯取证零 crates＝cargo 门不适用；全量未跑〔多窗口令〕。
- evidence_index_format 未跑＝EVIDENCE.md/TRACKS.md 索引 token 零触碰。
- sentinel：clean (index == HEAD tree)。

## 本窗性质
ZCode 派工体系窗（轮询调度派出·GLM-5.3-Flash）；落库即收班不自任接续（同域无未竟独立可闭合面·额度口径）。

## R416 续棒追记（2026-12-16·调度续棒令）
- 面＝R415 沿留② CGhostImage 字段全表（调度路由「对象域属 battle 台账辖区本窗续做」）。
- 查库先行＝三轮覆盖大面 join 命中（R398 ctor 全形＋vt 26 槽＋域归属勘误／R400 九槽体级＋字段带补强／R399 RefMini 翻正／e0313 '+wgh'／E-0279 队色刷新）＝沿留字面清单已被 R398 勘误裁定＋R400 消化＝本窗聚合终表＋残余空洞补证。
- 增量＝①字段带逐槽终表（+0xc..+0x60 三轮聚合）②vt 26 槽聚合（含 slot3 恒 0 空桩/slot12 ret 4 桩/slot6 单例门/slot20/21 SEH 族本窗贴形）③勘误候选二件（R398 ⑨臂两站精读均 bit10＝「bit10/bit8」记法勘误；word+0x48 bit8(0x100) 全 .text 直接立即数形零站＝静态不可达死位候选·双通道负结论）。残余沿留＝+0x38/+0x3c 句柄对／word+0x4c／bit8（他机）／CControl 共享族六体（域窗）。
- 验证＝探针扩段 S7–S8 累计 **88/88**；--write 双跑同哈希 be77bbcd9db2aeb13bb41a44f6ea4d180b44dfb938cfa801c3356f544cc9cb02；--check same=True；自检红两轮 9 笔全自身缺陷逐笔真字节修正；纯取证零 crates＝cargo 门不适用；全量未跑〔多窗口令〕。
- 对账＝fetch 后 origin 顶 4b6a8f4c（menu R433·零交集）＝台账末节现读 R415＝取号 R416 零撞号；三共享档 BLOBFILE 自 4b6a8f4c HEAD blob 纯 LF·显式 --base。

## R417 二次续棒追记（2026-12-16·调度续棒令·上限棒）
- 面＝R414 沿留③ [CUnit+0x5c] bit16/19/25/26/27 位业务名定谳（调度路由「归 E-0318/E-0340 域窗＝本轨辖区可接」＝落档 e0318.md）。
- 查库先行＝谓词读面 R399 全在档（FUN_6f66e310=bit25 谓词／FUN_6f66ecd0=bit26 谓词／FUN_6f66ea60 位基门 bit16→bit27 三级精化·L398/399/402）＋R413 C4（bit19 彩蛋资格门）＋E-0340 morph 位族＝本窗真增量＝写方谱＋置位体贴形＋E-0318 位表补条。
- 增量＝①位谱（直接立即数形全 .text 普查＝bit16:3/bit19:10/bit25:34/bit26:4/bit27:12·AI 域 0x6f89 带占 bit25 七站）②置位体贴形（bit16 置位薄桩 FUN_6f67b1f0 8B／bit19 置位薄桩 FUN_6f67b170 8B／类型变换体 FUN_6f66c930 bit16 站 0x6f66c9ba＝FUN_6f65b3c0==2 门〔邻站 or 0x20000000＝bit29 morph 族〕／bit27 置位族三体 FUN_6f3db260/FUN_6f4150b0/FUN_6f419230）③五位归名终表＋位表补条落 e0318.md 增补节（bit16=morph 形态写入旗／bit19=42 击彩蛋资格旗／bit25=建造中反馈旗 A／bit26=建造中反馈旗 B／bit27=slot60 位基门末判）。
- 验证＝探针扩段 S9 累计 **99/99**；--write 双跑同哈希 658182a7692a365e9e1ff17dea416833b8cfdf45d12a295c27ea016ac6a7828e；--check same=True；自检红一轮 5 笔全自身长度差逐笔真字节修正；纯取证零 crates＝cargo 门不适用；全量未跑〔多窗口令〕。
- 对账＝fetch 后 origin 顶 b59a5699（MENU-SYNCW-W menu 台账·零交集）＝台账末节现读 R416＝取号 R417 零撞号；三共享档 BLOBFILE 自 b59a5699 HEAD blob 纯 LF·显式 --base。
