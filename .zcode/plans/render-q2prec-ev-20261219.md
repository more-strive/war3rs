# RENDER-Q2PREC-EV 任务记录（render 台账 R232·2026-12-19）

## 目标

R230 沿留两件静态面（取证注记四·零桥 capstone＋PE 直读·零新 REA job·零码）：
- ①视距² xmm 逐站舍入序（位精确域窗）：FUN_6f137af0/FUN_6f1390c0 两体 |pos−视点|² 计算的逐站舍入/精度序列（sqrt 有无·SS/SD 形·站序·方向·spill 位恒等）。
- ④转发壳 ret 形态／水层 pass ret 站（R229 机读面外）：0x6f743b20 壳 ret 站与 FUN_6f714040 pass ret 站补全（含三路汇合形与平衡闭链）。

范围边界（不触碰）：R230 沿留②0x6f9449b0＋③五登记体子对象带＝RENDER-Q2BAND-EV 另窗面；⑤case1 门值业务语义＝运行期他机；q2 产品承载已落码零码面。

## 证据 ID 与资源依赖

- 既有引用（查库先行）：E-0291（取证注记三/消费注记三·R229/R230 既档锚面）、E-0300（事实④ 层环单层绘制 FUN_6f737960＋增补「FUN_6f737960(block, layer_idx)」签名＋Q3 岸波开关域 FUN_6f713c20）、E-0268（ctx+0x970 旗门/case7 分派既档）、E-0274（q2_compare 键序母本）、E-0303（af0 caller census 既档）。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致·探针 S0 门）。
- 零 REA job（零桥 capstone＋PE 直读·复用 probe_e0324_doodad_audio_static 的 load_pe/va2off）。
- R230 既档 SEQ（probe_render_q2rec_prod_ev.py SEQ_PINS 四段）＝本刀正控母本（af0 51 站段/prod 61/pass 55/fwd 5 全等对拍）。

## 实现范围（取证闭合清单）

- ①主面 FUN_6f137af0（14 fp 站全谱·站序=指令序）：load x@0x6f137af9/load y@0x6f137aff→sub y@0x6f137b06/sub x@0x6f137b0e（方向=pos−视点·xmm−[0x6fbc6bd8/bdc/be0]）→load z@0x6f137b16→sub z@0x6f137b1b→mul y²@0x6f137b28/mul x²@0x6f137b2c/mul z²@0x6f137b33→add (y²+x²)@0x6f137b37/add (+z²)@0x6f137b3b→spill [ebp+8]@0x6f137b3f→（扩容支跨越）→reload@0x6f137b81→store rec+8@0x6f137ba5。fp 计数恰 {movss:6, subss:3, mulss:3, addss:2}；sqrt 族/x87 族/sd-pd-ps 形零命中（负断言）＝存储值=平方距离非根值；全 SS 形 binary32 逐站 ISA 单精度舍入；spill/reload=movss 位恒等（扩容支跨支保值）；spill 槽=arg0 实参槽复用（头段 mov eax,[ebp+8]@0x6f137af3）。头段 6 站补钉＝R230 51 站段正控全等（51+6=57 全形补齐）。
- ①对偶面 FUN_6f1390c0（12 fp 站）：同序同寄存器指派；直接 store rec+8@0x6f139180 零 spill；双体 12 共享站归一恒等（eax↔ebx 归一·非 movss 站字节恒等）＝同一 binary32 舍入序两体实现。
- ④主面 FUN_6f714040：唯一 ret 站 0x6f7140e0 裸 ret c3（ret_cc15）；三路汇合形 {旗门 je@0x6f714050→0x6f7140dc=pop ebx｜空层 js@0x6f714075→0x6f7140d5=mov ecx,ebx｜正常 jns@0x6f7140d1 落空→pop edi/esi}；零栈参负断言⇒裸 ret thiscall {ecx=ctx} 自洽；尾 call 0x6f713c20@0x6f7140d7＝e0300 Q3 岸波域既档 join（旗门过即调·层计数无关）。
- ④副面 0x6f743b20：ret 站 0x6f743b2d 裸 ret c3（ret_cc2·14B=1+1+6+5+1）；转发形 {push edx=arg1 层序·push ecx=arg0 cell·mov ecx,[ecx+0x90]=this'水面实例·call→0x6f737960}。
- ④闭链 0x6f737960：[0x6f737960,0x6f737a4c) 236B/71 ret_cc4·唯一 ret 站 0x6f737a49 ret 8（c20800）＝2 参清栈⇒壳（push 8B）+裸 ret 链零残留；入参 {arg0=[ebp+8]=cell·arg1=[ebp+0xc]=层序}＝e0300 既档签名对合；体内部=事实④域不展开。

## 未决项

- R230 沿留②③＝Q2BAND 另窗面（零触碰）；⑤case1 门值业务语义＝运行期他机承原样。
- 视距²运行期实值对拍＝bit-exact 域已由指令形钉死，运行期测量非本刀面（如需走 unicorn 执行台域窗守内存护栏）。
- callee 0x6f737960 体内部＝e0300 事实④域既有未决（本刀仅钉 extent/ret/入参平衡面）。

## 无新可写刀说明

①证据与产品位型承载对合：`render/drawpass/batch.rs` 的 `Q2Type5Record::view_dist_sq: u32`＋`per_cell_dist_sq` 平行切片契约（模块注记「逐站 xmm 舍入序不在本刀机读面」「xmm 机算域＝显式入参」）——本刀机读闭合了该语义层，产品位型契约不变，无需落码刀；q2_compare 键符号性勘正已由 R230 落码。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_render_q2prec_ev.py`：**TOTAL 241 PASS 241 FAIL 0**（--write 双跑＋--check 复跑同哈希 sha256 c235de9f1bf854fe9b44e444cb1a0211adb59a0ce4a7ac7736f932cf2f5e3a52；摘要 3291B 纯 LF；探针 sha256 c465839f3f4f43484562709012dad60282dddaea878e1859cad4f91662ae53cc 37633B）。
- PIN 表=builder gen_probe.py 自 recon_out.json 机械注入零手抄；生成期自检红四笔全检查侧（共享站归一带字节假红／视点 x 地址 needle 笔误 6bbc→6fbc／mov ecx,ebx 双站按 js 目标选站／emit 站序分组与机器序不符〔load z 交错〕）——机器读数为准改钉。
- evidence_index_format：E-0291 行增补列 150/160·最长段 27/50·标题列 29/56；瘦身腾位三 token（6f13a390=趟→段全链／q2 六类分发／段域与 E-0285 互证）被瘦指段全在档实读断言内置。
- 全量未跑（多窗口令）。

## 对账

- 调度基点 HEAD=5768caa7b；开工 fetch（TLS 瞬态按记忆配方重试后成功）HEAD==origin/main==5768caa7b 零前移；台账末节现读第230轮；R231 预留 RENDER-Q2BAND-EV（开工时未落库未推送）；第232轮／「RENDER-Q2PREC」pickaxe 全库零命中＝任务面未被并行窗消费。班中基点前移三笔 {744816d2d（menu R503）＋4d3513b21（battle R564）＋c63ac3269（CINEGATE 追续）}＝仅 EVIDENCE.md 交集（E-0273/E-0328 行与本窗 E-0291 行行级不相交；e0291/台账/tr-render 三档零交集；EVIDENCE.md blob 自新基 c63ac3269 真身重建含两新行机读核验；提交 --base 实传新基）。
- Game.dll sha256 动前实跑一致；sentinel clean。
- 盘面他窗在途件（menu-parity-ledger/EVIDENCE.md/e0273/tr-glue/sdbhost20 两件幻影 M＋CINEWIRE-EV3/CINEGATE-EV4/MENU-MAPLIST 六件未跟踪）零触碰零卷入；EVIDENCE.md 盘面==HEAD 字节恒等（stat 幻影）。
- 并行避让：RENDER-Q2BAND-EV／BATTLE-CINEWIRE-EV4／BATTLE-CINEGATE-EV4／MENU-MAPLIST-EV 面零交集。

## 账目

- docs/evidence/e0291.md（取证注记四·BLOBFILE 自 c63ac3269 HEAD blob 纯 LF 尾追加·显式 --base）
- .zcode/plans/worldrender-parity-ledger.md（R232 节·同款）
- docs/tracks/tr-render.md（前沿 R232 置顶·动态锚第一条前沿行 1:1 前插·未触区字节恒等断言内置）
- docs/EVIDENCE.md（E-0291 行增补列尾加 token＋瘦身腾位·mixed blob 行级替换·CR 守恒＋行数守恒＋未触区恒等断言内置）
- evidence/parsers/probe_render_q2prec_ev.py＋evidence/summaries/render-q2prec-ev.txt 两新件（PATH=blobfile 等号形·件名 q2prec 谱双查零占用）
- 本任务记录新件；工作件留 .local/render-q2prec-ev-r232/（recon.py/recon_out.json/gen_probe.py/build_blobs.py/blobfile/日志）不入仓
