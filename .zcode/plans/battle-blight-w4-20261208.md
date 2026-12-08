# BLIGHT-W4 对局线纯消费写码窗（2026-12-08，台账 R176——初认 R174，班中 FHDRV-EV3 自修 1776e9a7=R174 与 HUD-W8 4b9897d1=R175 相继先落保号，本窗两轮让号实取 R176）

## 目标

消费 docs/evidence/e0278.md「增补（BLIGHT-EV4，R173，提交 7b97df4c）」落码契约 **C-B15..C-B23**
九件（纯消费零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）：

| 契约 | 面 | 类别 | 落法 |
|---|---|---|---|
| C-B15 | GEN-VT 注记勘正（生成器 vt 3 槽＋CEffectBlight vt 30 槽身份表） | 注记 | 常量组更新＋勘误候选注记 |
| C-B16 | L1 bit4 机制（'Acrg' 携带旗：三键常量表＋置/清对站级＋两建体 gate） | 机制 | 常量＋转录 |
| C-B17 | L2 白掩码三臂（FUN_6f233df0：0xfff/1<<slot/0xffff） | 机制 | 转录函数 |
| C-B18 | L3 '+w3a' 家族表（54 子 tag 表＋父链 +aga 库引） | 机制 | 表登记 |
| C-B19 | L4 通知族站级（66ea60 三掩码式/ceb0-d180 薄对/3c5870/46dd80/471160/同步宿主 0x6f64c990） | 机制 | 站级转录 |
| C-B20 | L5 借出链闭合注记（FUN_6f02f040 站级＋q vt 槽17 包装体＋[q+0x54]） | 注记 | 常量组更新 |
| C-B21 | L6 四界同源注记（6f724e60 恰 4×6f7203e0，T(n)=128·(n−256)） | 注记 | 零新代码 |
| C-B22 | L7 FUN_6f473080 死码定谳注记（四通道全零升格） | 注记 | 注记（零消费） |
| C-B23 | L8 bit15 共用（清保留怪癖＋上传强制位＋四站复钉） | 机制 | 常量登记＋注记 |

## 证据 ID 与依赖

- 主证：`docs/evidence/e0278.md` 增补（BLIGHT-EV4，R173）节；摘要
  `evidence/summaries/blight-ev4-static.txt`（77,858 B，sha256 f2a206c4…ff400；23/23 PASS；
  S0/GV/D/A/J/B/C/E/H/F/I 节按锚行复读）＋探针 `evidence/parsers/probe_e0278_blight_ev4_static.py`。
- 查库命中即引（零重复取证）：e0259 字段表＋§189/§224/§235、e0298 §326/§582、e0250 T(n)＋位表、
  e0211 Z1＋增补Z、e0239 事实5/6＋未决①②、e0308（FindAbility）、E-0017/E-0115（池原语）、
  e0257（FUN_6f68abb0/FUN_6f66ea60）、e0328（GetWorldBounds）。
- 产品现承载（升级而非重造）：`crates/war3/src/world_runtime/player_trig_geom/blight_core.rs`
  （BLIGHT-W2 C-B1..C-B7 R152／BLIGHT-W3 C-B8..C-B14 R167 两段在档；本窗 C-B9 的
  UNIT_FLAG_GATE_0X10 业务名、C-B10 的 GENERATOR_VT slot11 注记、C-B13 的 [+0x3c] 登记面
  均随本窗勘正/闭合）；套件 `crates/war3/tests/battle_blight_core_e0278.rs` 沿守扩展（w4_* 段）。

## 文件面（本窗只触碰）

- `crates/war3/src/world_runtime/player_trig_geom/blight_core.rs`（追加 BLIGHT-W4 段＋勘正旧注记）
- `crates/war3/tests/battle_blight_core_e0278.rs`（w4_* 扩展）
- `docs/evidence/e0278.md`（消费注记直列追加——BLOBFILE 自 HEAD 字节构造提交）
- `docs/EVIDENCE.md`（E-0278 行开发 token——BLOBFILE）
- `docs/TRACKS.md`（TR-BATTLE 段——BLOBFILE）
- `.zcode/plans/battle-parity-ledger.md`（R174 节——BLOBFILE；工作树在途=他窗自修态零触碰）
- `.zcode/plans/battle-blight-w4-20261208.md`（本记录）

零触碰：TIMER-EV3（e0231 面）、HUD-W8（game_hud/**）、菜单线窗（menuflow/**、mpq/huffman、
glue/evtrt/timers、render/terrain_cliff_fallback、script_runtime/ai_natives、world_runtime/ai、
unit_anim）、FHDRV-EV3 撞号自修（台账工作树、e0313 面）。

## 证据契约（写码前预写；验收输入/预期随测试落）

1. **C-B15**：`GENERATOR_VT`=0x6f9adc98 恰 3 槽 {slot0=create 0x6f472c80／slot1=0x6f472b80
   destroy（17 条=[vt+4] dispose＋FUN_6f472d80 分配器→[alloc+4]→FUN_6f04d1f0 池归还）／
   slot2=0x6f472a90 池管理（7 条=FUN_6f472d80→FUN_6f04d0f0 池原语 tag 0x6fb9276c）}；COL 封界
   [0x6f9adc94]=0x6fa906c8／[0x6f9adca4]=0x6fa90670；CEffectBlight vt=0x6f9adca8 恰 30 槽
   （+0x00..+0x77；+0x78=0x6f9add20 类记录＝FUN_6f472d70 getter 锚非槽）；30 槽值全表
   （GV 节枚举直录）；五锚（+0x0c=0x6f473050 消息门／+0x1c=0x6f472d90 'Xbli' getter／
   +0x44=0x6f472a20 ref 走查／+0x48=0x6f473110 七字段写体／+0x4c=0x6f472f40 读对偶）。
   旧 `GENERATOR_VT` 注记「slot11=FUN_6f472d90」＝勘误候选退役（0x6f472d90 所在址 0x6f9adcc4
   =CEffectBlight vt+0x1c）；`EFFECT_VT_BASE` 0x6f9adca8 维持（COL 场封界证实）。
2. **C-B16**：键三件（getter 体 2 条 mov eax,IMM;ret 形）：'Babr' 0x42616272@FUN_6f3f8360
   （E8 5 站，含监视体 0x6f41cb5d）／'Ablr' 0x41626c72@FUN_6f3f7fb0（E8 6 站，含同步体
   0x6f41da25）／'Acrg' 0x41637267@FUN_6f57b380（E8 10 站，含清位体 0x6f46e57b）；置位体
   FUN_6f4718c0（42 条；or [esi+0x5c],0x10@0x6f4718c7→工厂 0x6f46bca0（E8 唯一调用者
   0x6f4718cb）→[vt+0x84] 初始化→FUN_6f46dd80 挂通知→arg≠0 支 FUN_6f037350→[obj+0xc]
   =='agl' 0x2b61676c 门（cmove）→记录 [+0x6c/+0x70]=[ctx+0x14/+0x18]，arg==0 支双 −1；
   E8 调用者恰 2 站 0x6f4fa5eb/0x6f5824d9）；清位体 FUN_6f46e570（16 条 push esi 形无序言
   ＝find_entry 归并坑修正 true_host；键构造→FindAbility→FUN_6f471160 摘除→and
   [esi+0x5c],0xffffffef@0x6f46e590；E8 调用者 6 站）；普查 40 站/36 体（测形 38＋置形 1＋
   清形 1）；两建体 gate 站 0x6f41cb1f/0x6f41da97（test byte [reg+0x5c],0x10＝disp8 F6 46
   5C 10 形）；消费语义＝bit4 置 ⇒ 两建体实测臂计 0（C-B9 build_blight_monitor 同形复锚）。
   SLK/数据面语义名沿留（对象数据面，无展开语料）。
3. **C-B17**：FUN_6f233df0（54 条）三臂式：`[+0x3c] = (byte[+0x24]&1)==1 ? 0xffff :
   (FUN_6f039860(player+0xf0)!=0 ? 0xfff : u16(1<<(player[+0x30]&31)))`——站 0xffff@0x6f233e16／
   0xfff@0x6f233e2c／shl ax,cl@0x6f233e3b／观察门 FUN_6f039860@0x6f233e23／状态位@0x6f233e0e
   （ shl dx 用 16 位目标：slot≥16 位移出=0）；[+0x3e]=u16 [player+0x2e0]（联盟掩码）；
   [+0x40]=0 后逐位 OR 累计（联盟位 i 置 → [ebx+0x40]|=u16 [player_i+0x2e0]）；本机玩家
   =0x6fbe4238+0x28 经 FUN_6f1c3330。业务名闭合＝本地玩家白掩码（e0259 §189/§224/§235 链：
   上传 mask=u16(+0x3c)|0x8000／对账按 +0x3c 位传播）——C-B13「业务名未证」登记面翻面。
4. **C-B18**：'+w3a' 0x2b773361＝JASS/native 对象全域父 tag；子 tag 全集 54 枚（C 节枚举
   直录 54 值）；56 E8 站中恰 54 站完整注册桩形（push imm32@st−5→call getter→mov ecx,own→
   call 0x6f0308c0），2 站非桩形 0x6f1d301f/0x6f1d779f；父链库引=e0211 Z1（父 '+aga'＝根注册
   站 0x6f021c8f；bExp←+w3a thunk 0x6f1f2b40；hdlr 注册调用 0x6f1f2bd1）；'Xbli' 注册桩站
   0x6f4730b5∈0x6f4730b0（C-B10 复合）；'w3a' 字面展开无字符串证据＝引擎内部命名登记。
5. **C-B19**：①FUN_6f66ea60（17 条 ret 4）创建旗查询谓词＝`bit16(0x10000)∧(arg==0∨bit7 清
   ∨bit27 置)`——test eax,0x10000@0x6f66ea66／cmp [ebp+8],0@0x6f66ea6d／test al,al（bit7
   经 SF 测＝无 imm 站）@0x6f66ea73／test eax,0x8000000@0x6f66ea77；E8 144＋E9 1（0x6f66e554）。
   ②通知薄对 FUN_6f67ceb0（or [ecx+0x20],0x40）／FUN_6f67d180（and [ecx+0x20],0xffffffbf）
   各 2 条＋共享尾 jmp 0x6f67fc20；E8 callers ceb0 恰 5 站／d180 恰 6 站（含同步宿主两臂
   0x6f64ca19/ca36/c9a8）。③FUN_6f3c5870（66 条 SEH）头段=call 0x6f3f7fb0@0x6f3c58a7→call
   0x6f0219f0@0x6f3c58b0→借出 call 0x6f1012b0@0x6f3c58d1→edi=[q+0x54]→tag 同判 call
   0x6f02fbf0@0x6f3c58e8；唯一调用者 0x6f41da3c∈同步体缺支。④FUN_6f46dd80（260 条）头门=
   test byte [ability+0x20],0x40@0x6f46ddaa（置位即早退 jne 0x6f46e079）→[vt+0x1e0] 虚调
   @0x6f46ddb8→'+agl' 门 sete/cmovne@0x6f46de1b/de29→[ctx+0x14/+0x18]→[ability+0x24/+0x28]
   缺省双 −1；调用者 52 站。⑤FUN_6f471160（204 条）头门=test byte [ability+0x20],8@0x6f471176
   →or 0x8@0x6f47117d→[unit+0x1dc] 订单队列走查（0x6f044150 迭代＋[vt+0x1a8] 通知＋跳自）；
   调用者 211 站。⑥同步宿主 FUN_6f64c990（E8 恰 2 站 0x6f65362b/0x6f66ce67）＝EV3
   BUILD_SYNC_CALL_SITE 0x6f64c9f8 宿主面闭合：test esi,esi→call [esi vt+0x368]@0x6f64c9d2→
   ≠0?ecx=[esi+0xe0]:ecx=[ebp−4]→call FUN_6f66ef30@0x6f64c9e7（kind 选择器 40 条＝表查命中返
   [节点+0x78] miss 返 0；表 0x6fbec494/0x6fbec48c −1 门）→cmp esi,2→sete dl→call
   FUN_6f41da10@0x6f64c9f8→dec/sub esi 三臂→kind∈{1,2,3} 臂 call FUN_6f67ceb0；宿主体 call
   表前 10＝[0x6f1c3200,0x6f67d180,0x6f61be20,0x6f46f440,0x6f66ef30,0x6f41da10,0x6f039860,
   0x6f67ceb0,0x6f039860,0x6f67ceb0]。
6. **C-B20**：解析器 FUN_6f02f040（51 条 ret）＝[0x6fbc5fb0] Ipse→+0x10 槽（缺省 0x6f102450；
   AGILE 初始化站 0x6f031d31 覆写装本体＝e0239 未决①闭合）→体=mov edi,[0x6fbb82bc] AGILE 表
   @0x6f02f04e→hash [ebx+4] FUN_6f17a710@0x6f02f05d→[mgr+0x30] −1 门→桶 [mgr+0x28]→节点
   {+4 hash,+0x18 tag} 链→miss@0x6f02f09a→FUN_6f102450／hit@0x6f02f0ab→FUN_6f03a760；
   q vt 0x6f95288c（CAgentBaseAbs 19 槽 +0x00..+0x48；+0x4c 起 'CAgentBase.cpp' 类名串封界）
   slot3(+0xc)=0x6f0f2350／slot17(+0x44)=0x6f0f3350 包装体（call 0x6f0f2f20→[q+0x50]／call
   0x6f0f2f00→call 0x6f0f2f30→尾 call 0x6f0f3470@0x6f0f337a）＝e0211:847「槽17=FUN_6f0f3470」
   读法精化＝虚槽宿主＋委托核两层非勘误；调用方取借出实例=[q+0x54]；全链闭合=FUN_6f1012b0→
   解析器→q→槽17 包装→0x6f0f3470 事件→处理器 FUN_6f0307e0 kind2→生成器槽0 create→
   FUN_6f03aa50⇒[q+0x54]→FUN_6f038110 挂接；EV3「借出函数体静态不可达」注记翻面（体恒在
   镜像、BSS 装机值属运行期）。
7. **C-B21**：FUN_6f724e60（51 条 ret 4）体恰 4× call FUN_6f7203e0（角→世界 T(n)=128·(n−256)
   ＝e0250 Agile 矩形与地形管理器原点同源）＝零新代码注记＋T 原语常量登记；产品
   motion_mapdomain MapDomainRect 同源承载（R38/R43 在库）维持。
8. **C-B22**：FUN_6f473080 死码定谳升格注记（E8/E9/.text imm/全文件 imm 四通道全零；vt 带
   dump 零出现；体=[0x6f473080,0x6f4730a5) 19 条＝[vt+4] dispose＋FUN_6f04d1f0 池归还形；
   callee 库引 E-0017/E-0115）；FUN_6f473a10 四通道复验全零（C-B11 定谳沿守）。零消费面。
9. **C-B23**：bit15=玩家 15 位共用定谳（写通路 mask=u16 1<<(slot&31) 站 0x6f1f3f92/0x6f1f3f9a/
   0x6f1f3fa1＝slot0..15 映射 bits0..15；清写 AND 0x8000 站 0x6f233528＝bit15 恒保留＝玩家 15
   腐地不可经清路清除怪癖；噪点 0x7fff 站 0x6f232347 显式避让；上传 u16(+0x3c)|0x8000 站
   0x6f233dcb＝渲染参与位恒含）；白掩码 0xfff 制下 bit15 仅由上传强制位呈现；bit15 渲染消费
   深体 FUN_6f770710＝沿留（e0259 §224 链）。

## 实现范围

- blight_core.rs 追加 `BLIGHT-W4` 段（常量＋表＋三转录函数：
  `create_flag_query_6f66ea60` 谓词／`local_player_mask_6f233df0` 三臂＋联盟累计／
  bit4 置清协议记录），并勘正既有注记（GENERATOR_VT slot11／UNIT_FLAG_GATE_0X10 业务名／
  GRID_UPLOAD_MASK_BIT15 业务名／row_fill_clear 怪癖／FN_WORLD_BOUNDS_CORE 同源／
  FN_GENERATOR_DISPOSE_CANDIDATE 升格／FN_LEND_CHAIN_CORE 翻面闭合）。
- battle_blight_core_e0278.rs 追加 w4_* 测试段（锚值机械对拍：54 tag 表逐值、30 槽表锚、
  三臂位型真值表、谓词真值表、站级锚）。
- 深体 callee 未入档＝依赖接口/显式输入沿留（不猜不冒充）：FUN_6f46bca0 工厂深体、
  FUN_6f037350 句柄解析、FUN_6f17a710 哈希、FUN_6f102450/FUN_6f03a760/FUN_6f03a170 q 侧、
  FUN_6f0f2f00/0x6f0f2f20/0x6f0f2f30 包装体 callee、FUN_6f0307e0 处理器、FUN_6f044150 迭代、
  FUN_6f039860 观察格、FUN_6f1c3330 玩家槽解析、FUN_6f7203e0 T 原语体。

## 验证（聚焦口径）

- `cargo test --workspace --test battle_blight_core_e0278`（w4_* 新段＋W2/W3 沿守回归）
- 同域回归：battle_player_trig_geom_e0327、native_coverage_audit_e0211、
  jass_tick_exec_e0211_e0231、melee_e0278（按触及面）
- `cargo check -p war3`＋触及件 rustfmt --check
- 全量未跑（多窗口令 2026-12-05）

## 验证结果

- `cargo test --workspace --test battle_blight_core_e0278`：**32/32 EXIT=0**
  （w1..w3 沿守 26 测＋w4 新 6 测；w4 表类三测测试期解析
  evidence/summaries/blight-ev4-static.txt 逐值机械对拍——生成器 3 槽/CEffectBlight
  30 槽/54 子 tag；锚类测试锁 [PASS] 行与体档行）。首跑迭代实录＝E0599（数组无
  dedup→to_vec）＋E0425（use 漏 LEND_SITE_MGR）＋format string（`{+0x6c,…}`
  占位符误读→`{{}}` 转义）＋消费语义断言两轮误写（expected==actual 才静默——
  C-B9 谓词四象限重写）＋摘要锚缩进（体档行 4 空格非 6）当轮自纠。
- 同域回归四套件 EXIT=0：battle_player_trig_geom_e0327 **7/7**＋
  native_coverage_audit_e0211 **15/15**＋jass_tick_exec_e0211_e0231 **30/30**＋
  melee_e0278 **10/10**（未翻面——审计套件无 blight 面，纯回归）。
- `cargo check -p war3` EXIT=0（21 warning 全为他窗在途件既有面：unit_decay.rs/
  production.rs 等，零本窗新增）。
- rustfmt 触及双件（blight_core.rs＋battle_blight_core_e0278.rs）套用后
  `--check` 绿；`git ls-files --eol` 双件 i/lf w/lf＝LF 守恒。
- 聚焦口径，全量未跑（多窗口令 2026-12-05）。

## 账目终态

- 共享文档四份 BLOBFILE 自 HEAD=4b9897d1 字节构造（build_blobs.py：锚唯一预验＋
  CR 守恒断言〔EVIDENCE/TRACKS 各 1 CR〕＋e0278 归一工作树逐字节等值交叉验证）：
  e0278.md 消费注记六（+8,103 B）／EVIDENCE E-0278 行增补列尾插消费 token（44 字
  ≤50）／TRACKS TR-BATTLE ⓪ R176 段头插式 newest-first（P2 后锚 ⓪ R175 预验）／
  台账 R176 节尾追加（节间无空行沿守）。
- 号位史＝开工（HEAD=2eae6de0 末节 R173 撞号版）初认 R174；班中 FHDRV-EV3 自修
  1776e9a7＝R174（BLIGHT-EV4 的 R173 台账节随之恢复）＋HUD-W8 4b9897d1＝R175 相继
  先落保号，本窗两轮让号实取 R176（blob 构造前重读 HEAD=4b9897d1 末节=175 核定；
  认领未落任何提交＝让号干净）。

## 未决项

- 见上「深体 callee 未入档＝沿留」清单；SLK/数据面键语义名（'Babr'/'Ablr'/'Acrg'）沿留。
