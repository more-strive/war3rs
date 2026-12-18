# RENDER-D1TAIL-EV 任务记录（render worldrender 线·w44 第191轮·纯取证零码·续棒窗第三棒）

## 目标
R190 节沿留移交①闭合：D1 尾查三 callee＋换算体＋slot3 虚调包装体 own-body＝FUN_6f6cc370／FUN_6f6ce7d0／FUN_6f6ce8c0／FUN_6f6d0200／FUN_6f6d57e0。续棒窗零行为代码。

## 开工对账
- fetch 后基点两度前移：af6fe828（任务书基点·CMD-EMIT3-W battle R526）→b5c8685b（BATTLE-DEFSUP-R527 订正笔＋DOTA-CMDBAR2-W R528＋MENU-BTNCLICK2-EV menu R469＋MENU-BTNCLICK-W·均 battle/menu 域与本窗三共享档零交集）→2bc305ec（battle 台账订正笔二·同域）＝blob 构造基＝2bc305ec（builder 落库瞬刻现读·连环落库期动态基配方）。
- 台账真身末节现读 R190＝取 **R191** 零撞号；e0300 末节＝增补五十六＝本刀取 **增补五十七**；R190 沿留①全库零消费；件名零撞库。
- tr-render HEAD blob 既有伪影观察（不代修·归属其域窗）＝第186轮 RENDER-DLGHOST-EV 前沿行（L16）未降前序残留双 ⓪ 行＝DLGHOST 域窗裁决对象。
- 资源依赖＝testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…0c3a 探针 S0 断言 PASS）；零 REA job（零桥 capstone PE 直读）；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台。

## 证据 ID 与查库（own-body 空洞成立）
- **FUN_6f6cc370／FUN_6f6ce8c0**：零既档（仅 R190 增补五十六站级）＝空洞＝本刀 own-body 新钉。
- **FUN_6f6d0200**：e0340④ callers 16 站表＋e0340①⑨ FUN_6f6e6090 18 caller 表既档（站级）＝引用不重证；own-body 未钉＝本刀补钉。
- **FUN_6f6d57e0**：e0340「域判」站级＋R189「slot3 虚调包装体形」邻体探测＋e0229 U-1 在库查薄链既档＝引用不重证；own-body 未钉＝本刀补钉。
- **FUN_6f6ce7d0**：e0229e raw 载 Ghidra 伪码（体级既档 join·伪码漏 edx 参与漏 ecx 键名字面）＋e0229:180 FUN_6f17bdf0 callers 21 站含 0x6f6ce7d0；e0229:179 文字引 raw d#0＝引号错位＝本刀勘正笔。

## 实现范围（纯取证·定谳面＝e0300 增补五十七）
1. **FUN_6f6cc370 记录带选择子解析**＝[0x6f6cc370,0x6f6cc3d8) 104B/42 三出口 ret 4（越块续体形·je 目标＝首 ret 终址）＝FUN_6f17be80([this+4],X) 门→命中返 0｜未中→[this+0x110]/[this+0x114] 数组 0x108 步长逐记录 be80(rec,X) 首命中返 esi+1｜环尽 or eax,-1 返 -1＝{0=主带/i+1=自定义记录序/-1=无}＝带选择子。
2. **FUN_6f6ce7d0 字段 HDBFIELD get-or-create**＝[0x6f6ce7d0,0x6f6ce865) 149B/50＝FUN_6f6cda40(Y) 目标库→FUN_6f17be80 门→惰建 FUN_6f700320(ecx="WESTRING_WARNING_UNKNOWNDBFIELD"@0x6fa52b90 键名, edx=&buf2, 0x104, 0)→Ordinal_578(thunk 0x6f1205d4)(&buf1,0x104,buf2 格式串,X,this+8 dbname)→FUN_6f7029f0(&buf1,1) intern→FUN_6f17bdf0(目标库,X) get-or-create 匿名 HDBFIELD→eax 返回·ret 8。
3. **FUN_6f6ce8c0 变体拼名行定位+float 读**＝[0x6f6ce8c0,0x6f6ce8f2) 50B/21 零分支＝FUN_6f6caa50(this,id,Y)（"%s_%d"@0x6fa52bb0 变体拼名行·站级观察）→FUN_6f17bf30(行,HDBFIELD 柄) float→FUN_6f6c85e0(this,行) 释放→fld 返回·ret 0xc。
4. **FUN_6f6d0200 自定义记录 float 读**＝[0x6f6d0200,0x6f6d0253) 83B/40 三出口＝FUN_6f6d0090(this,块,0) 查址→零→FUN_6f6cdd90(块) 父库递归｜非零→vt slot2([块+4])+FUN_6f6e6090 类型门（实参跨调不弹栈转发形）==2→fld [rec+0x410] 全局缺省｜≠2→fld [rec+0x10] 值·ret 4。
5. **FUN_6f6d57e0 槽对象 vt slot3 域判包装**＝[0x6f6d57e0,0x6f6d5800) 32B/14 双出口无缝尾＝call [eax+0xc]（vt slot3·R189 复钉）→零返 0｜FUN_6f6d5740(slot3 返回值,id,0) 在库查直穿·ret 4。
6. **语境闭环**＝slot3 缺省变体支 ceb40（R190 A）纵深五体全闭＋命中支 cdc00→d0200＋id 查 cd480 未中→d57e0＝缺省变体取值链纵深全闭＝WorldEdit 对象数据属性取值链（八 DB 类共享 slot3 ceba0 域）纵深闭。

## 验证结果
- 探针 `evidence/parsers/probe_render_d1tail_ev.py` **21/21 PASS**＝--write 双跑＋--check 同哈希 sha256 `ed030db792cd6b4f1c222a5420035bd6a655bea276492035ce9ef47f907c1849`（摘要 18388B 纯 LF）＝SEQ 六段 174 条（7+42+50+21+40+14）capstone 机器解码零手抄＋关键站钉值 14 笔断言。
- 自检红两笔（D0/N1 读字节长度 vs 期望长度不匹配）＝机器读数为准修正零改动。
- 同域回归＝txtnorm/txtnorm2/txtnorm3/dlghost/dtor/skirt26/skirt27 七支 --check 全 SAME（哈希与 R190 记录全符）＝零污染。
- 纯取证零码＝cargo 门不适用（不改 EVIDENCE.md/TRACKS.md 索引 token）；全量未跑（多窗口令）。

## 登记面
`docs/evidence/e0300.md` 增补五十七节（BLOBFILE 自 af6fe828 HEAD blob 纯 CRLF 形尾追加·尾终止符完整断言内置·显式 --base）＋台账 R191 节（blob 纯 LF）＋`docs/tracks/tr-render.md`（前沿行第 191 轮置顶·第 190 轮降前序·动态锚 1:1 前插）＋探针/摘要两新件＋本任务记录新件。crates/ 零触碰；他窗在途件（menu-btnclick-w dialog 域 M 件＋CMD-EMIT3-W battle 域）零触碰零代修零卷入。工作件留 `.local/render-d1tail-ev/` 不入仓。

## 未决项（沿留移交·第 192 轮起）
①槽对象 vt slot3 getter 体＋FUN_6f6d5800 同构包装形 own-body（本刀邻体观察·按需）②FUN_6f6cdd90 own-body（e0340 沿留③承原样）③FUN_6f6caa50/FUN_6f6deb20 own-body（变体拼名行定位链）④FUN_6f6e6090 返值类型码 ==2 门业务语义（本刀新观察）⑤R190 沿留②–⑪承原样＋E-0229「FUN_6f6d5740 目标库解析体（c8d00/cda40）未开」承原样（本刀 d5740 head 三环复验·cda40 体未动）＝**R190 沿留①就此闭合**。

## 精化笔与勘正笔
- 精化笔＝R190 D1「FUN_6f6ce7d0(this,变体,槽基址) 行柄」→「thiscall (ecx=DB 单例, 栈 X=字段名, Y=选择子)·返 FUN_6f17bdf0 HDBFIELD 柄」（push 序 edi 先/esi 后·Y 经 FUN_6f6cda40 目标库解析）；「解记录数」→「带选择子 {0=主带/i+1=自定义记录序/-1=无}」。历史节原文不回改。
- 勘正笔＝e0229:179「体级（raw d#0）」raw 引号错位（实载 e0229e raw）＋Ghidra 伪码漏 edx 参与漏 ecx=0x6fa52b90 键名字面。历史节原文不回改。

## 可写刀面
「FDF/WESTRING 文本规范化＋'<属性>' 替换」语义链维持增补五十二/五十四/五十五/五十六消费面（本刀五体为引擎 DB 值导出纵深·无新增独立 UI 落码面）。
