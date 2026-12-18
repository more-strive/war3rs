# RENDER-SLOTV3-EV 任务记录（render worldrender 线·w44 第193轮·纯取证零码·续棒窗第四棒）

## 目标
R191 节沿留移交①闭合：槽对象 vt slot3 getter 体＋FUN_6f6d5800 同构包装形 own-body。续棒窗零行为代码。

## 开工对账
- fetch 后基点 origin/main=58df308f（RENDER-SIFLD-EV 落库 R192·取 R190 沿留② SoundInfo 面·与本窗沿留①零交集·同档 e0300.md 互列避雷窗）＝台账真身末节现读 R192＝取 **R193** 零撞号；e0300 末节＝增补五十八＝本刀取 **增补五十九**；R191 沿留①全库零消费；件名零撞库。
- 资源依赖＝testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…0c3a 探针 S0 断言 PASS）；零 REA job（零桥 capstone PE 直读）；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台。

## 证据 ID 与查库（空洞成立）
- **FUN_6f6d5800／FUN_6f6e24a0／FUN_6f6e4420／七 stub 族／CCustomData 4 槽族类名**：全库零既档（仅 R191 邻体站级观察）＝空洞＝本刀 own-body 新钉。
- **join（引用不重证）**＝e0340⑤「CCustom*Data 七族 vtable 常量全表」（10 槽包装族·CCustomUnitData 0x6fa4ddec/CCustomItemData 0x6fa4de14 与本刀 4 槽族并存互证）＋e0340①「CCustomObjectData 布局 [+0x24]/[+0x28]·基构造体 FUN_6f6bf790」＋e0340④「d0090 查址核 this 布局」＋e0340⑦⑨「懒单例访问器 133B 族＋ctor {6f6c05f0,6f6bf480} 对」＋e0229 七 DB ctor 全表＋R189 C2 单例 getter 四 DAT＋R191 d57e0 派发形。

## 实现范围（纯取证·定谳面＝e0300 增补五十九）
1. **COL→RTTI 类族全表**＝CCustomData 基类 4 槽 vt 0x6fa4dd10 slot3=裸 ret 0x6f6993d0＋七派生 C*CustomData 4 槽 vt slot3=装配 stub 七站（类名 TD+8 内联串机械钉·九类全符；vt−4→COL sig0→+12 TD→TD+8 配方）。
2. **七 stub 同构 own-body**＝29B/8 条＝push [ecx+8]+push 0+getter_A（裸 ret 不弹栈·2 参留 setter）+setter FUN_6f6e4420（[DB_A+0x1d4]=[this+8] band0）+getter_B+jmp FUN_6f6e24a0＝七类装配配对全表（CUnit/CItem 共享 getter_B 0x6f7060b0）。
3. **FUN_6f6e24a0 共享尾 own-body**＝31B/10＝FUN_6f6d40a0([DB_B+0x1cc],0)+FUN_6f6d4010([DB_B+0x1f4],0)＝143B 孪生体站级·stub 返值＝d4010 尾 eax＝R191 test eax 门值源。
4. **FUN_6f6e4420 双槽环 setter own-body**＝18B/5＝[this+0x1d4+i*8]=obj·E8 全库恰 7 站全在 stub 族＝唯一写站闭。
5. **FUN_6f6d5800 own-body**＝14B/7＝FUN_6f6d5740(this,id,0) 薄转发＝R191「同构包装形」复钉。
6. **单例 getter↔DAT↔ctor 全表**＝13 单例机械提取（e0340⑦⑨ join＋e0229 八 DB ctor join＋三辅库 ctor 新观察 {0x6f6bf8d0/0x6f6bfa70/0x6f6c0460}）。

## 验证结果
- 探针 `evidence/parsers/probe_render_slotv3_ev.py` **10/10 PASS**＝--write 双跑＋--check 同哈希 sha256 `dabad9f19a0aa311bfd65a5387d1d438428fd984922559a916a021636acc8e96`（摘要 13227B 纯 LF）＝SEQ 十段 80 条（7+8×7+10+7）capstone 机器解码零手抄。
- 自检红三笔全自身缺陷（D6 提取逻辑首版误 break 于 alloc thunk＋D3 mov 偏移 st+7→st+10＋D4 真尾 0x6f6e24bf 差一）＝机器读数为准修正零改动。
- 同域回归＝txtnorm/txtnorm2/txtnorm3/d1tail/sifld/dlghost/dtor 七支 --check 全 SAME＝零污染。
- 纯取证零码＝cargo 门不适用（不改 EVIDENCE.md/TRACKS.md 索引 token）；全量未跑（多窗口令）。

## 登记面
`docs/evidence/e0300.md` 增补五十九节（BLOBFILE 自 HEAD blob 纯 CRLF 形尾追加·尾终止符完整断言内置·显式 --base）＋台账 R193 节（blob 纯 LF）＋`docs/tracks/tr-render.md`（前沿行第 193 轮置顶·第 192 轮降前序·动态锚 1:1 前插）＋探针/摘要两新件＋本任务记录新件。crates/ 零触碰；他窗在途件（用户窗 render/battle 行为码面 M 件）零触碰零代修零卷入。工作件留 `.local/render-d1tail-ev/` 不入仓。

## 未决项（沿留移交·第 194 轮起）
①FUN_6f6d40a0/FUN_6f6d4010 143B 孪生体 own-body（DB_B 子对象重建环·本刀站级观察·DB 域窗按需）②FUN_6f6d4010 返值语义（d57e0 test eax 门值源＝环残值/约定）③三辅库 ctor {0x6f6bf8d0/0x6f6bfa70/0x6f6c0460} 体级（e0229 域窗按需）④CCustomData 族 [+8] 对象类属与装配链嵌套关系（e0229 CCustom*Data 域窗）⑤R192 SIFLD 沿留①–⑤承原样＋R191 沿留②–⑤承原样＝**R191 沿留①就此闭合**。

## 精化笔
R191「槽对象（[DB+0x1d4+i*8] 槽基对象）」按本刀机械读数精化＝双槽环值域由七 stub 装配链写入〔setter(this=DB_A,0,[this+8])·本刀唯一写站〕＝槽位存储对象＝装配链 [CCustomData 族 this+8]（类属与嵌套关系＝e0229 CCustom*Data 域窗沿留·本刀仅机械面）·历史节原文不回改。

## 可写刀面
「FDF/WESTRING 文本规范化＋'<属性>' 替换」语义链维持增补五十二/五十四/五十五/五十六/五十八消费面（本刀为引擎 DB 装配链纵深·无新增独立 UI 落码面）。
