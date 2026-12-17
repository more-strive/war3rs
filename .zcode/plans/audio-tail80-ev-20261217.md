# AUDIO-TAIL80-EV 任务记录（audio 台账轮 80·2026-12-17·续棒对账核转窗）

## 目标
轮 79 沿留全域处置核转＝①CSpriteUber_ 方法族（render 域勿取维持）②uc sim1（禁取维持）③轮 69/70 接转（归属窗勿取维持）④孤体运行期判别（运行期他机勿取维持）⑤TAllocatedHandleObjectLeaf 模板族全谱（查库核转闭）。纯对账零取证零码。

## 对账
- 调度基点 1d63d781 现读＝开工 fetch 后 HEAD=c2aad82d（origin/main 同点·班中多笔他窗先落 menu/battle/render 域零交集）＝audio 台账 blob 未变·末节仍轮 79＝取号轮 80 零撞号。

## 核转结论（e0281.md 核转注记 2026-12-17 AUDIO-TAIL80-EV 节）
**沿留⑤ TAllocatedHandleObjectLeaf 模板族全谱＝既档覆盖充足·核转闭（零新取证）**——覆盖证据清单（查库 hit 逐档可回查）：
- e0002-rtti-all-classes 摘要 15 hits＝TAllocatedHandle 系全 RTTI 名单在档（含 TAllocatedHandleObject<CMaterial,$0CAA@@> 等）；
- E-0134「HSPRITEBASE 真身＝TAllocatedHandleObjectLeaf 双池」（audio 线既档）；
- e0313 工厂 FUN_6f1850d0 ecx 分派→HSPRITEUBER 128 池 `TAllocatedHandleObjectLeaf<CSpriteUber_,128>`；
- e0149 FUN_6f185250 第二分配器→HSPRITEMINI 256 池 `TAllocatedHandleObjectLeaf<CSpriteMini_,256>`；
- e0299 HMODEL 池 `TAllocatedHandleObjectLeaf<CModel,256>`；e0303 CModelComplex_ 池包装（vt 0x6f96175c·e0326x TD 名）；e0304 CSpriteMini_（vftable 0x6f9646f4）；
- e0231 `TAllocatedHandleObject<CAnimData,$0IA@@>` vft=0x6fa5cff8；
- e0332-unitanim-static vt 0x6f96485c 槽谱（+0xc=0x6f182300·+0x10=0x6f1826c0＝render 域既档）。
＝模板族名单/池/vt 三层全跨域在档＝轮 79 事实 59 的 CSpriteUber_ 叶实例（FUN_6f181ae0）为 audio 台账唯一新钉件＝族余面挂各域按需＝⑤核转闭。轮 79 沿留①③④维持勿取＝**轮 80 无 audio 域可取件＝对账核转收班（零行为改动）**。

## 实现范围
docs/evidence/e0281.md 核转注记节（BLOBFILE 自 HEAD blob 现读纯 LF 尾追加·显式 --base）＋台账轮 80 节（同口径）＋docs/tracks/tr-audio.md 前沿行 1:1 锚替换（11 行守恒）＋本任务记录新件；EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；零探针零摘要（纯对账窗）；工作件留 .local/audio-tail76-ev/（build_blobs80/增量文本）不入仓。

## 验证结果
纯对账窗＝零探针零 cargo 门（全量不适用）；核转证据为查库引用清单逐档可回查；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 未决项（沿留移交·轮 81 起）
①CSpriteUber_ 方法族＝render 域在办面（E-0302）；②uc sim1＝内存富余窗；③轮 69/70 接转＝e0336/e0250 归属窗；④孤体运行期判别＝运行期他机；⑤TAllocatedHandle 模板族余面＝核转闭后挂各域按需。＝**轮 79 沿留全域处置完毕＝audio 台账串/表域可取件沿留清零＝下一棒按台账末节与各域窗在办面重新对账**。
