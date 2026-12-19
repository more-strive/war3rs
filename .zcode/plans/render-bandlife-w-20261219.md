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

## 续笔二（同会话续棒令·q1 walker SEQ 面·零行为收班〔不占轮号·零共享档写入〕）

调度续棒令派本窗以取证窗身份续做「q1 walker 0x6f1380a0 细体 SEQ 级展开」＝本记录
所载 R235 节沿留⑤「extent 已钉·SEQ 未展开」。开工对账查库即命中既档＝**本面已被
R233 取证注记六⑤（摘要 render-q2band2-ev.txt D5 条目·探针
evidence/parsers/probe_render_q2band2_ev.py 743/743 内含）完全消费**，按任务书预设
「范围已被并行窗消费」零行为收班如实写明：

- 机械核符三件：
  1. **覆盖同深度直证**＝探针源码 D5 段 `pin_seq(bd, SEQ4["q1walker"])`＝q1 walker
     本体 **117 条逐指令 SEQ 全元组对拍**（SEQ4 期望表自 entry 0x6f1380a0 起
     [addr,hex,mnemonic,op_str] 逐条·META4 {size 361·count 117·ret_cc7·iend
     0x6f138209} 与 R231 extent 复钉一致）；另 pin_seq 四件（比较器 0x6f1378b0/
     双绘制路径 0x6f13a780·0x6f13a5e0/段间 flush 0x6f13a9b0/0x13a710）＋check_body
     六体 extent＋共享比较核 0x6f137d50 caller 恰 2（CORE_CALLERS 期望表）＝D5
     SEQ 级展开完全形态；D5 叙述面（count/预算 min(·,0x2710)/快照 [ba0]/指针带
     [be8] 0x14 步/qsort 同槽 IAT/组切换检测/旗标 [rec+4]&3 双路径/尾旗
     0x6fbda4d4/双带共享核定谳）＝e0291.md 取证注记六⑤既档在档。
  2. **R235 沿留⑤登记勘正**＝「q1 walker 0x6f1380a0 细体（extent 已钉·SEQ 未
     展开）」与前述 R233 D5 SEQ 全元组已闭相抵＝本窗 R235 收班笔沿留行登记错误
     （失察取证注记六⑤ D5——当时仅引取证注记五 C7「extent 新钉」行未核 R233
     ⑤全谱）·历史节原文不回改·**以本笔勘正：q1 walker 细体 SEQ 面已于 R233
     闭合·下轮调度勿再按 R235 沿留⑤派工**。
  3. **世系核**＝开工 fetch 后本地 HEAD 92de50c00（battle R572·他窗未推）／
     origin/main f19502986（menu R508）＝两窗均零触碰 q1 walker 面（CINEGATE-EV5
     续棒 R572 沿留①-⑤全 EvtSched/HUD 域·MENU-MAPLIST6-EV R508 零 render 面）；
     同轮姊妹窗 R236（Q2BAND-EV3·取证注记八）消费面＝农场分域全谱＋R235③池活
     构造源·非 q1 walker SEQ。台账末节现读第236轮＝本笔不占轮号。
- 本笔零共享档写入零 crates 触碰零 REA job 零 War3.exe 启动/attach 零运行期探针
  零视觉判读；全量未跑〔多窗口令〕＝**q1 walker SEQ 续棒令就此对账闭（零行为·
  单件收班）**·落库即收班不自任接续。

## 续笔三（同会话续棒令二·「下一刀＝取证班」面·零行为收班〔不占轮号·零共享档写入·本会话续棒第 2 次到限〕）

调度续棒令二派本窗取证「tr-render 前沿行『下一刀＝取证班』子系统面」＝裙边体／阴影
贴图子系统＋块级 quad 源／重放置后处理四体／设备层 vt 槽与已上传支（w44⑥ 时代
2026-11-30 旧登记）。开工对账＝查库先行逐件核五件清单与沿留件现态，**全五件已在
档闭合＝引用即闭零重证**（第 155 轮 RENDER-SKIRT-EV 增补二十三 A 节已裁定前三项
＋设备态闭合；本笔把裁定未点名的余件逐件核到增补九 I 清单/增补十/增补十一既档）：

- **①裙边体 FUN_6f736d50**＝增补九 A1 门 `[0x6fb6a5f0]` 恒 0 早退→w44⑧ 落码
  `CliffDrawOp::Skirt` 空操作（audit `skirt=gate0`）——增补二十三 A 节裁定引用即闭。
- **②阴影贴图子系统**＝增补九 B 节数据面闭合（填充式/LUT/标脏/pass 编排/回退门）
  →落码 `terrain_fog_mask.rs`／`terrain_cliff_shadow.rs`。
- **③块级 quad 源**＝增补九 B9 整式闭合（`FUN_6f740ac0`＋`FUN_6f718400`·K4 勘正
  J6 角序）→落码 `block_quad_positions`／`block_slot_uv`／`node_uv`。
- **④重放置后处理四体**＝增补九既档闭合：「三体是增量链接形尾跳 thunk
  （`55 8b ec 5d e9 rel32`）：`FUN_6f7424b0→FUN_6f718400`、`FUN_6f740df0→
  FUN_6f7160f0`、`FUN_6f741b90→FUN_6f7178d0`」＋`FUN_6f741770` 本体与矩形实参
  `FUN_6f725030` 闭＋`FUN_6f73f580` 恒不上传（`ctx+0x150≡0`·唯一置 1＝控制台
  `termesh`·带界负结论 I4）＋上传体 `FUN_6f73f430` 整式；调用序＝脏位分派器
  `FUN_6f721a50` bit0 支 `FUN_6f741770`（法线流刷新）→`FUN_6f73f750(ctx,块)`：
  逐条目 bit0 置位→`FUN_6f742080`／`FUN_6f73f610`（位置自 +0x34 重置/重变换/重
  吸附）→`FUN_6f73f580(块)`→清 bit0·唯一调用站 `0x6f721aa9`→w44⑧ 落码
  「重放置 bit0 支全序」（消费注记八 F 节）＝**裁定引用即闭**。
- **⑤设备层 vt 槽与已上传支**＝增补九「④设备层调用边界（槽 24/25/26/27/28/29/
  30/38/40/42/43 的 GL 侧在库体·已上传支 `ctx+0x150`·`FUN_6f705120` 与
  `ctx+0x95c`·逐块灯）」＋增补十（I2 投影 pass 与回退绘制设备态＋I7 脏后重传
  路径＋I5 0xa0 槽回退对象注册方·2026-12-01 worldrender-shadowstate-ev 窗·
  `e0300-w10-stateformula.py` 真字节对拍 9/0）＋增补十一（shadow 上电初值
  0x7f／块 +0x40/+0x44 z 写方 `FUN_6f71f370`／特殊格三谓词全四路·w44⑪）＝闭合。
- **沿留件现态核**＝I1 待桥 43 体 Ghidra 复采＝「桥热另窗」沿留续交（本令红线零
  新 REA job·本窗不可取）；I3（表 0 起点色 BSS 带界负结论）/I4（termesh 控制台
  可达性）/I8/I9（创建站宿主可达性/死码判定界）＝负结论带界在档；I10＝D3D 派生
  体不逐（任务书口径）；I11/J1–J6＝运行期他机配方在档（他机执行·不自取）；
  I5/I6/I7＝增补十＋第 155 轮闭合。
- **定谳＝调度快照陈旧（同 BIGFAM/第 155 轮形态）**：w44⑥ 时代「下一刀＝取证班」
  五件清单经 w44⑦ 增补九/w44⑧ 落码/增补十（shadowstate 12-01）/增补十一（w44⑪）
  /第 155 轮 RENDER-SKIRT-EV（12-17）全部消化；本笔零新取证零重证。
- 本笔零共享档写入零 crates 触碰零 REA job 零 War3.exe 启动/attach 零运行期探针
  零视觉判读；全量未跑〔多窗口令〕＝**「取证班」面续棒令二就此对账闭（零行为·
  单件收班·本会话续棒第 2 次到限＝后续面归新窗）**·落库即收班不自任接续。


