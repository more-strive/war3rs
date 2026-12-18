# RENDER-TXTNORM3-EV 任务记录（render worldrender 线·w44 第190轮·纯取证零码·续棒窗第二棒）

## 目标
R189 节沿留移交①闭合：slot3 五 callee own-body＝属性解析域 slot3 宿主类纵深（FUN_6f6ceb40 尾查／FUN_6f6c9ec0 带键查／FUN_6f6cd480 id 查／FUN_6f6cdc00 命中取值／FUN_6f6c8d00 id→键串）。续棒窗零行为代码。

## 开工对账
- fetch 后 origin/main 经历两笔前移：b9db7b9b（用户窗 MOUSE-SELECT-W R525·令内预期）→8b958d78（MENU-BTNCOL-EV menu R467·令内避让窗落库·menu 域与本窗三共享档零交集·其 EVIDENCE.md 索引行改动与本窗零冲突）＝blob 构造基＝8b958d78（builder 运行时现读·动态基配方·构造后新鲜度断言 PASS）。
- 台账真身末节现读 R189＝取 **R190** 零撞号；e0300 末节＝增补五十五＝本刀取 **增补五十六**；沿留①全库零消费；件名零撞库。
- 资源依赖＝testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…0c3a 探针 S0 断言 PASS）；零 REA job（零桥 capstone PE 直读）；零 War3.exe 启动/attach；零运行期探针；零视觉判读。

## 证据 ID 与查库（语义面既档分裂·own-body 空洞成立）
- **FUN_6f6c8d00**：E-0229「在库查薄链首环 c8d00→cda40→f17bd90 行哈希查」＋e0281「父行 id 重键 c8d00」既档＝引用不重证；own-body 未钉＝本刀补钉。
- **FUN_6f6c9ec0**：E-0249「field_array[fieldIdx].name→9ec0 取 HDBFIELD→cdcc0 出值」＋值导出体 FUN_6f6cb680 既档＝引用不重证；own-body 未钉＝本刀补钉。
- **FUN_6f6cd480**：e0281「cf110 属性原语 fallback band」＋e0340「GetParentId 链 bswap32→cd480」既档＝引用不重证；own-body 未钉＝本刀补钉。
- **FUN_6f6cdc00／FUN_6f6ceb40**：零既档（仅 R189 站级）＝空洞＝本刀 own-body 新钉。

## 实现范围（纯取证·定谳面＝e0300 增补五十六）
1. **FUN_6f6ceb40 尾查**＝[0x6f6ceb40,0x6f6ceb94) 84B/40 条双出口 ret 0xc＝变体==-1 门→FUN_6f6cc370(槽基址) 解记录数→FUN_6f6ce7d0 行柄→FUN_6f6ce8c0 值 fstp→FUN_6f17bc50 收尾→fld 返回＝缺省变体(-1)取值查·float FPU 返回。
2. **FUN_6f6c9ec0 带键查**＝[0x6f6c9ec0,0x6f6c9ed4) 20B/8 条＝FUN_6f6cb680(键串,槽基址,0) 三参薄转发＝E-0249 值导出 join。
3. **FUN_6f6cd480 id 查**＝[0x6f6cd480,0x6f6cd4ba) 58B/28 条双出口 ret 4＝FUN_6f6cb5e0(id,1) 行索引→[行表+idx*24] 行柄（stride 0x18 对合）｜-1→FUN_6f6d57e0（R189 探测邻体·slot3 虚调包装形）+neg/sbb 掩码 id 直通。
4. **FUN_6f6cdc00 命中取值**＝[0x6f6cdc00,0x6f6cdc5a) 90B/30 条双出口 ret 8＝五 dword 记录块清零→FUN_6f6cb680(键串,槽基址,&块)→FUN_6f6d0200 换算 float。
5. **FUN_6f6c8d00 id→键串**＝[0x6f6c8d00,0x6f6c8d1f) 31B/12 条无序言形＝dword→LE 4CC 串+NUL＝**FUN_6f6c8d20 精确逆变换**（互逆对拍 c8d20('GLDI')=0x49444C47→c8d00=b'GLDI\0' 恒等钉死）。
6. **slot3 语境闭环**＝五体全落 FUN_6f6cb680 值导出域＋e0229 记录带族（cb5e0 行索引/cb680 值导出/17bc50 行柄收尾）＝值导出域语义链全闭（R189 既钉五站全部兑现 callee own-body）。

## 验证结果
- 探针 `evidence/parsers/probe_render_txtnorm3_ev.py` **12/12 PASS**＝--write 双跑＋--check 同哈希 sha256 `73543d5b558c57bf39ae95a83b5072a5017d30998f9614285005d143ef95f0da`（摘要 11530B 纯 LF）＝SEQ 五段 118 条（40+8+28+30+12）capstone 机器解码零手抄＋32 笔关键站钉值。
- 自检红一笔（四体条数手数漏 40/8/28/12）＝机器读数为准修正零改动。
- 同域回归＝txtnorm/txtnorm2/dlghost/dtor/skirt26/skirt27 六支 --check 全 SAME＝零污染。
- 纯取证零码＝cargo 门不适用（不改 EVIDENCE.md/TRACKS.md 索引 token）；全量未跑（多窗口令）。

## 登记面
`docs/evidence/e0300.md` 增补五十六节（BLOBFILE 自 8b958d78 HEAD blob 纯 CRLF 形尾追加·**尾终止符完整断言内置**〔e1a6a141 勘正笔后新纪律〕·显式 --base）＋台账 R190 节（blob 纯 LF）＋`docs/tracks/tr-render.md`（前沿行第 190 轮置顶·第 189 轮降前序·动态锚 1:1 前插）＋探针/摘要两新件＋本任务记录新件。crates/ 零触碰；他窗在途件（用户窗 render/battle 行为域＋MENU-BTNKEY 续棒＋MENU-BTNCLICK-W＋CMD-EMIT3-W 域）零触碰零代修零卷入。工作件留 `.local/render-txtnorm-ev/` 不入仓。

## 未决项（沿留移交·第 191 轮起）
①D1 尾查三 callee {FUN_6f6cc370 槽基址→记录数/FUN_6f6ce7d0 变体→行柄/FUN_6f6ce8c0 行柄→值}＋FUN_6f6d0200 换算体＋FUN_6f6d57e0 slot3 虚调包装体 own-body（本刀新增·按需）②R188 沿留①SoundInfo 字段域三 callee③七写壳活性通道④FUN_6f6ff420 大体⑤两原语 64 宿主体级⑥Storm 域两项⑦运行期两项⑧增补九 I 原样＋E-0229「FUN_6f6d5740 目标库解析体（c8d00/cda40）未开」承原样（本刀 c8d00 own-body 闭合其首环面·cda40 未动）＝**R189 沿留①就此闭合**。

## 可写刀面
「FDF/WESTRING 文本规范化＋'\<属性\>' 替换」语义链维持增补五十二/五十四/五十五消费面（本刀五体为引擎 DB 值导出纵深·无新增独立 UI 落码面）。
