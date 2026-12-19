# RENDER-BANDLIFE-W 任务记录（render 台账 R235·2026-12-19）

## 目标
消费 e0291.md 取证注记五（R231·取证已闭），将 q1/q2 带生命周期证据以注记级承载落
`render/drawpass/batch.rs`（batch.rs R229 段邻接·纯注记级零行为改动），并联动
tr-render 可写刀翻面／EVIDENCE.md E-0291 开发行／e0291.md 消费注记四／台账 R235 节。

## 证据 ID 与依赖
- **E-0291 取证注记五**（R231·`docs/evidence/e0291.md`）＝本刀唯一证据面；验收入口
  `evidence/summaries/render-q2band-ev2.txt`（B1–B6/C1–C8·479/479 PASS·--write 双跑
  ＋--check 同哈希 a7cfd157019b2fd1…b9f6440800d4ddce5f）。
- 既档引用（查库命中即引用零重证）：e0300 增补八十四 R218（登记桩形同构/init 表
  定界）／e0303 L302/L303（q1 带构五域/门体业务名）／e0265（繁路=逐趟入 q1）／
  E-0274（渲染对象键 [esi+0x120]/比较器）／E-0071（池构造器 0x6f04d0a0）／e0053
  事实⑧（Storm!#403 序号导入）／e0147（惰性宿主回调带主成员）／e0134（安装器）／
  E-0265（位置变换 0x6f1aa530）／e0301 事实①②（callee 表/caller 闭包面）／e0300
  消费注记十二 §3（五类 RenderQueueCategory 业务名）／e0223（stub 农场全景
  0x6f944278）。

## 实现范围（只改本刀）
- `crates/war3/src/render/drawpass/batch.rs`：模块头 R231 续笔注记＋新段「R231 续笔：
  带生命周期注记」（插 R229 段尾·事实③段前）约 40 常量＝带身份（Q1_RECORD_STRIDE
  0x14/Q1_BAND_TAG/Q2_BAND_TAG/拆卸桩对/typed-free thunk＋IAT）＋stub 农场（带界/slot
  tag 谱/thunk 绑定/push 站谱）＋登记链三源（atexit 桩/init 表界/池构造桩/惰性对/
  宿主）＋append 站序（Q2_APPEND_KEY_SOURCES 双参裁决/Q2_APPEND_CALLEES/
  FN_SPRITE_SUBMIT_HOST 闭包）＋k0 繁路（Q1_PROD_SLOWPATH_STAS/对偶扩容族/粒度缺省
  0xc）＋带锚 census（Q1_RECORD_BASE_REFS/Q2_RECORD_BASE_CENSUS_STA/FLUSH_RESET_STA）
  ＋C7 上下文体 extent＋C8 五类步长谱；另 FLUSH_RESET_COUNTERS doc 角色定谳注记升级、
  Q2_RECORD_BASE_REFS doc 量纲注记。**零行为函数零 import 零既有钉值改动**。
- `crates/war3/tests/drawpass_batch_e0291.rs`：use 扩展＋r231_* 七测钉值对拍（头部
  doc R231 扩展注记）。
- 文档面：docs/tracks/tr-render.md 可写刀行翻面「已落」（行级替换）；docs/EVIDENCE.md
  E-0291 行开发列尾加「；带生命周期注记承载（12-19 R235）」＋早段瘦身迁详情档
  （「；四体+case5 直呼承载（12-19 R227）」删·承载=消费注记二 R227 节在档机械核·
  整格 85≤100·该行 CRLF 终止保留·CR 总数守恒）；docs/evidence/e0291.md 消费注记四
  （BLOBFILE 尾追加）；.zcode/plans/worldrender-parity-ledger.md R235 节（BLOBFILE
  尾追加·显式 --base）；本记录（工作树新件）。

## 开工对账（三通道核未消费成立）
- git fetch 后 HEAD==origin/main==38903ff8a（调度基点一致·零前移）。
- ①tr-render 可写刀行现文＝本面仍「取证已闭」态未翻面；②e0291.md 零消费注记四；
  ③git log 近期 render/drawpass 提交全为取证/他面消费（R224/R227/R230 消费＋
  R232-R234 取证）零本面消费提交。空洞成立。
- 盘面他窗在途件（sdbhost20 两幻影 M）零触碰零卷入。

## 未决项（沿留 R236 起·按需域窗）
①0x6f9448d0 前后带外延（0x6f9447xx/a01/a71 stub 农场全带界——R231 沿留①承原样）
②'.G' tag 语义（2B 串非 RTTI TD 名形·运行期他机）③4870/48c0 池活构造源（同池多
ctor 桩在表性）④三迭代 helper 体语义（extent 已闭·语义承原样）⑤q1 walker 0x6f1380a0
细体（extent 已钉·SEQ 未展开）。
消费中零证据空洞（取证注记五覆盖全本刀面·零新登记零现场取证）。

## 验证结果（实际输出）
- `cargo test --test drawpass_batch_e0291`：test result: ok. **32 passed; 0 failed**
  （25 既有＋r231_* 七测新增）。班中一红自修＝r231_append_stations append 站序对合
  初版按位错位（Q2_APPEND_CALLERS 站址升序＝体址序 {k4,k2,k1,k0,k3} 与 CALLEES
  kind 序不对应）→改集合级并集排序对合后绿——检查侧修正零钉值改动。
- 同域回归五套件＝drawpass_e0274 5/5·drawpass_lays_e0288 9/9·menu_band_order_e0274
  11/11·menu_queue_bands_e0303 5/5·本套件 32/32＝62/0 全绿；lib drawpass 13/13。
- rustfmt --check（--edition 2021）batch.rs＋测试两文件绿；cargo check -p war3 --lib
  绿（班中 rustfmt 三轮折行修正＝行宽格式面）。
- **全量未跑（多窗口令）**。
- evidence_index_format：落 blob 后跑（EVIDENCE.md 行级替换后验证）。

## 生成期自检红三笔（全检查侧·机器读数为准改钉零钉值改动）
①bytes 正则含中文字面量 SyntaxError→pattern .encode() 形；②开发格 replace 后尾
空格残留致「） ；」单段断言假红→rstrip 后 append；③台账/任务记录「整格 89」笔误
→按实测 85 勘正（消息文本对齐机器读数）。
