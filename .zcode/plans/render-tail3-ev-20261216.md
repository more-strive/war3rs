# RENDER-TAIL3-EV 任务记录（2026-12-16）

## 目标

render 线取证窗（ZCode 派工·GLM-5.3-Flash·接棒窗）。任务书快照＝R117 沿留移交五件；开工对账按「现读为准」顺延：台账末节现读＝第 121 轮（RENDER-MTX3-EV·65102f21），其沿留移交「第 122 轮起」的 e0264 域件＝第 120 轮 COCCUP-W 沿留①–⑧原样接转；**第一未闭件＝沿留①（U-1 锚制数学轴名·消费注记十明文「轴名归取证窗」）**。任务书所引 R117 沿留五件现态核：①八件 callee 体级已被前身本尊 RENDER-TAIL-EV R118（6161131a·增补十七）消费闭账；②FUN_6f4af1b0 已由 R118 §I 转录 extent（340B SEH 体·业务未析沿留维持＝R118 沿留②）；④'Amed' 键域已由 R118 归属裁定归对局线能力域窗（本窗不自取）；②失败码 0x4c 业务义＝R118 沿留⑤「运行期/对局域」原样接转（静态不可定谳·维持沿留）；⑤R114/R112 沿留原样接转链在档（非本窗首件）。取号 **R122**（预取·班中台账末节重读复核）。

## 证据 ID 与资源依赖

- 消费对象：E-0264 消费注记十沿留①（U-1）＝本窗取证闭账对象；增补八 L502/L717（slot28 钳制数学与「FUN_6f0bd830(1,y,x,1)」存疑记法＝勘误候选源）；R120 落码面②（arg2=px/arg3=f10−0.004f 参序中性承载）。
- 命中即引（零重证）：E-0140 事实①（CFramePointRelative {+0xc offsetX,+0x10 offsetY}·槽1=X 求值列=id%3·槽2=Y 求值行=id/3·X 用 {c1,c3}/Y 用 {c0,c2}）＋E-0222 ③（bd8a0(this,slot,relative,id,offsetX,offsetY,invalidate)·施加方节点 {+0 x,+4 y}·x/y 零变换）＋E-0143（瀑布 c1=c3−w/c0=c2−h·X 槽6/Y 槽7·四静态模板）＋E-0097 勘误②（锚点槽序 TL/T/TR/L/C/R/BL/B/BR＝id1=TOP）＋E-0061（FUN_6f0ca670=CFramePointRelative 分配器·池节点统一走 E-0055 FUN_6f04d150）＋e0223 L977（bd830 异形旧读·三锚 setter 族差异 R97 沿留⑥）＋e0223 L900/L902（FUN_6f374e60/FUN_6f377fd0 带「FUN_6f0bd830 置矩形」在档语境）。
- 基准哈希：Game.dll sha256 `e04d1716…0c3a`（探针 S0 内置断言逐跑核符）。

## 取证面（全部完成）

1. **FUN_6f0bd830 全形** 37 条 ret 0x10 [0x6f0bd830,0x6f0bd892)：旧槽元素清理链（vt+0xc 相对帧 getter→bdd20 注销→ca5b0 释放）→栈上双 float 槽 {v2=[ebp+0x10]→[esp+4]@0x6f0bd865、v1=[ebp+0xc]→[esp]@0x6f0bd870}→call ca630@0x6f0bd875→返回值写回 [esi+slot*4+8]@0x6f0bd87e→invalidate≠0→bd630(this,0)@0x6f0bd888。
2. **FUN_6f0ca630 全形** 16 条 ret 8：池 0x6fbba124＋FUN_6f04d150（E-0055 族）＋eh 0x6fb7cc78→新节点 {+0 vtable=0x6f95d45c（CFramePoint 基类）, +4=参1, +8=参2}（指令字节 f30f114004/f30f114008）。
3. **双 vtable 槽表**＝CFramePoint 0x6f95d45c（COL 0x6fa70310）{ca550 析构下转 0x6f95d448, ca6c0 `fld [ecx+4]`＝X 求值位, ca7c0 `fld [ecx+8]`＝Y 求值位, ca610 `xor eax,eax; ret`＝相对帧 getter 恒 0}；CFramePointRelative 0x6f95d470（COL 0x6fa7035c·E-0140 互证）四槽逐位平行。
4. **slot28 调用站 0x6f3abd6d..0x6f3abd81 20B**＝mov ecx,esi＋movss [esp+4],xmm3＋movss [esp],xmm0＋push 1＋call bd830（E8@0x6f3abd7c）＝FUN_6f0bd830(1/TOP, v1=xmm0, v2=xmm3, 1)。
5. **callers 谱**＝E8 恰 9 站（0x6f2ca60a/0x6f2d3483/0x6f2dd9b4/0x6f2e4c84/0x6f374f77∈FUN_6f374e60/0x6f378332/0x6f378393∈FUN_6f377fd0 带/0x6f3811ba/0x6f3abd7c slot28）；dword 引用＝0（纯直呼负结论）。
6. **U-1 定谳**＝FUN_6f0bd830(this, slot, offsetX, offsetY, invalidate)：第 2 栈参=offsetX（X/水平）、第 3 栈参=offsetY（Y/垂直）；slot28＝(1/TOP, offsetX=px, offsetY=f10−0.004f, invalidate=1)。**增补八「FUN_6f0bd830(1,y,x,1)」记法 y/x 反置＝勘误成立**（裁定登记·原文不翻）；coccup.rs 参序中性承载零行为差异（轴名是文档语义）。

## 未决项（沿留移交·第 123 轮起）

①bd830 其余 8 站 callers 语境体级（0x6f2x 屏幕构造带四站/0x6f3811ba）按需；②ca630 池 0x6fbba124 归属域与 0x6f95d448（CFramePoint 析构下转再基类 vtable）类名按需；③消费注记十沿留②–⑦原样接转（U-2 wf+0xb4 副表逐槽体与 CTextArea rect 写方/U-3 g1 两旗业务名（运行期）/U-4 [cargo+0x50] 字段号与 [Adro+0xf8]/[+0x100] 写方/U-5 FUN_6f38e220 缺省粒度体/U-6 FUN_6f03d790 位置填充体/U-8 drop_one 全槽递减语义运行期含义）；④U-8 产品侧接线归下一消费刀。任务书 R117 沿留余件现态：R118 沿留①–⑦（e0264 域）未被三轮消费·原样在档待领。

## 实现范围

纯取证零码：crates/ 零触碰；零 REA job（桥态未触·零桥 capstone 通道即闭）；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台。EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件零触碰零代修零卷入（盘面现读 ?? 两件＝AUDIO-OECAL2-EV 域·零触碰）。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_render_tail3_ev.py`：**PASS 49 / FAIL 0 ／ ALL CHECKS PASS**。首跑 6 红全自身钉值缺陷（entry 序言按首两条指令钉／cfrel COL 位次 cf[5]／slot28 站窗 20B 起点 0x6f3abd6d／modrm disp8 位算／D9 /0 FLD modrm=41 形）逐笔真字节修正＝「自检红先核自己钉值」先例续证。
- `--write` 双跑＋`--check` 同哈希：`05e264885073e986d8f24a051c4fd7bf7aa5f42e94df71cd2d397945a98377cb`；摘要 `evidence/summaries/render-tail3-ev.txt` 纯 LF；反汇编全文 `.local/render-tail3-ev/` 留盘不入仓。
- 纯取证零码无 cargo 面；全量未跑（多窗口令）。

## 账目

- docs/evidence/e0264.md（增补十八·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）
- .zcode/plans/worldrender-parity-ledger.md（R122 节·同口径）
- docs/tracks/tr-render.md（前沿行第 122 轮置顶·第 121 轮降前序·同口径）
- evidence/parsers/probe_render_tail3_ev.py ＋ evidence/summaries/render-tail3-ev.txt（两新件）
- 本任务记录 .zcode/plans/render-tail3-ev-20261216.md（新件 LF）
- 工作件 .local/render-tail3-ev/（disasm 六体转录）不入仓
