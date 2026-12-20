# BATTLE-HOTKEYLD-W 任务记录（battle 台账 R612·tr-battle 可写刀⑪消费落码·2026-12-20）

## 目标

tr-battle 可写刀⑪「+0x5ac 设键装载链模型层」（KNIFEPACK R611 挂刀）消费落码：
E-0335 增补 HOTKEYTRIG-EV2（R605）十体装载链面转产品模型层（模型层先落·运行期
接线沿留不落），回写可写刀⑪为「已落码」。

## 身份与对账

- 窗口：ZCode 派工体系窗（GLM-5.3-Flash）·battle 线写码窗。
- 开工 fetch：HEAD == origin/main == 6ce7a20eb（调度基点 c12a7ecb4，班中 RENDER-BAND4-EV R268 已先落库＝与本面零交集·核毕）。
- 对账：任务面未被并行窗消费（`hotkey_load.rs` 不存在、无 hotkeyld 套件、台账末节
  R610/R611、INDEX-battle 最前条两窗均收班）→ 正常开工。
- **撞号让号（班中两笔＋基点前移三笔）**：收班前现读取号时发现姊妹取证窗
  BATTLE-IDXWRAP-EV2 续棒已先落库 **R612**（45f7dafaf·其提交明文「避姊妹写码窗
  BATTLE-HOTKEYLD-W 消费可写刀⑪」）＝按「先落库保号、后到让号」改取 R613；其沿留
  移交指针「R613 起」预占＝按指针预占避让先例再避→**取 R614**（「## R614」台账/
  tr-battle 前沿行/证据档消费注记号/git log 四处零占用·「消费注记七」零占用）。
  班中基点前移三笔 {da74b93ef（AUDIO-2D30-EV audio 轮 111）→45f7dafaf
  （IDXWRAP-EV2 R612）→fb64ca9b5（RENDER-O540-EV render R267）}＝全部与本面零
  档案交集核毕＝四共享档 blob 自落位前一刻 HEAD blob（fb64ca9b5）现读重建·显式
  --base。
- 盘面他窗在途件（sdbhost20 系 M·audio-hitcc M·render-sdbhost20 M·band4/o540/2d30
  系 ??·.local_q2sub_ledger_tail.txt）零触碰零卷入；台账 R611「暂不挂面」清单全数
  不碰（值语义他机/零引用通道他机/⑩⑫⑬⑭域窗）。

## 证据 ID 与资源依赖

- 主证据：E-0335 增补 HOTKEYTRIG-EV2（R605·`docs/evidence/e0335.md`）＋探针
  `evidence/parsers/probe_e0335_hotkeytrig2_ev.py`（90/90·sha256 0ca53802…fb85）＋
  摘要 `evidence/summaries/e0335-hotkeytrig2-ev.txt`（6063B 纯 LF·sha256
  ebeb9841…00e86）。
- join 既档（零重证）：R606 HOTKEYTRIG-EV3（loader 真界勘正 2445B/670 sha eb47e3ee…）、
  WSIM-EV19 R274（FUN_6f34f3a0 CGameUI 单例访问器）、e0310（FindButton {a0,orderId}
  Hash8 键对）＋在库单源 `game_hud/cmdbar_bind.rs` FINDBUTTON_VA、
  `game_hud/resources/command_bar.rs` PUSH_FACE_AC790/BAR_SLOT_OFF/BAR_TAIL_TAG_OFF、
  `game_input/layout_anchors.rs` GAME_COMMANDBAR_FIELD。
- 零新 REA job（写码窗禁投）；零 War3.exe 启动/attach；零运行期探针；零视觉判读。

## 实现范围

- 新件 `crates/war3/src/game_input/hotkey_load.rs`（模型层·纯核显式输入承载）：
  - 十体 extent 锚（wrapper 358750 40B/disp 34dcb0 78B/lookup 398780 105B/
    setwrap 3b1060 36B/setter 3b1090 16B/孪生 1050·1020 各 16B/getter 398d90 13B/
    refresh ac790 266B 单源 join/loader 3ab180 2494B R605 档面·R606 真界勘正承档）
    ＋29 站锚＋偏移域词（新钉 REC_HOTKEY_OFF 0x5ac·REC_GATE_OFF 0x94·
    BAR_SLOTS_HEAD_OFF 0x154·ABILITY 键对/主域/孪生变体域；复用 0x3c8/0x190/
    0x188 单源 join 不复制钉）。
  - 12 槽扫序表 SLOT_SCAN_ORDER（外层 edi∈{0,4,8,0xc} 组优先×内层列步 0x10·
    PIN lookup SEQ 主环机械序）＋二级槽读 slot_read（`[v+edi]` 形态）。
  - 行为纯函数：lookup_by_keypair（门槛+键对线性查读逐支）、bind_dispatch（臂1
    AbilityPath→set_wrap 写 ability 主域＋刷新旗／臂2 RecordPath→record 自有域
    直写／NoBind）、set_wrap（非零门三型 outcome）、record_hotkey（getter）、
    wrapper_gate（CGameUI 门）。
  - 写方普查常量面 HOTKEY_WRITE_SITES＝R605⑧ 勘正真值 16 站三分型
    （值写 4＋清零 9＋跨类噪声 3）。
  - 机械核修正两笔（生成期手算差·脚本机械换算定谳）：SITE_TWIN_1020_WRITE=
    0x6f3b1026（非 102e）、SITE_LOADER_PREFS_CALL=0x6f3ab575（非 b5f5）；
    直方图计数单位勘注＝非空宿主键数 32（三宿主双站→35 站）。
- 注册 `game_input.rs`（pub mod＋pub use re-export）。
- 新套件 `crates/war3/tests/battle_hotkeyld_e0335.rs`：S0 身份/S1 十体 extent＋
  join 单源恒等/S1c 偏移域词/S2 29 站锚（站址对拍＋关键指令文本防串位）/
  S3 census caller 谱（13/7/2/0/0/0/35）/S4 band 直方图/S5 写方普查/S5b 扫读序/
  S6 行为对拍（slot_read/lookup 双门槛键对/分派双臂两存并存/set_wrap 三型/
  getter 域词区分/wrapper 门/臂2 缺表归属如实）。

## 未决项（沿留·如实登记）

- a1/a2/v 实参值语义与热键字符/订单键对映射＝运行期他机（R605 沿留⑥承原样）；
  本件不发明值语义。
- 构造期 35 宿主调用链、loader 进入通道（全镜像零静态引用＝vt 槽候选）、孪生
  thunk 0x6f3b1050/0x6f3b1020 零引用运行期通道＝R605 沿留⑤他机承原样。
- loader FUN_6f3ab180 段级站序模型＝⑫域（R606 已闭取证·消费归 hotkey 域窗）；
  FindButton Hash8 本体、tooltip 刷新体逐句＝在库单源已消费（e0310/e0333）。
- refresh census 宿主标签 `0x6f3b1050` 系探针 host_of 回扫启发式产物（站
  0x6f3b107a 落 setwrap extent 内）＝extent 归容勘注在档（PIN 原样登记不回改）。

## 验证结果

- 定向套件 `cargo test -p war3 --test battle_hotkeyld_e0335`＝**16 passed 0 failed**
  （首跑 13/16：夹具列基双层套错×2＋直方图计数单位误读 1＝测试侧修正·产品 PIN
  表零改动）。
- 同域回归（同一命令）：battle_input_e0335 16/16＋battle_input_e0335b 16/16＋
  battle_input_e0335c 9/9＋battle_takerprot_e0335 10/10＝合计 63/63 零回归。
- `cargo check -p war3 --lib` 绿（13.7s）；触及三文件 rustfmt 单文件幂等
  （--check FMT_CLEAN）。
- **全量未跑（多窗口令）**——按任务书验证口径只跑本刀定向套件＋同域回归＋
  cargo check 触及面。

## 账目

- 台账 `battle-parity-ledger.md` **R614 节**（BLOBFILE 自 HEAD blob（fb64ca9b5）
  纯 LF 尾追加·显式 --base·+6609B）。
- `docs/tracks/tr-battle.md`：前沿行 R614 置顶（第一条前沿行动态锚〔现顶 R612
  行〕1:1 前插·R612 行原样保留次位·未触区字节恒等断言内置）＋可写刀行⑪「未消费·
  R611 挂出」→「已落码 R614·BATTLE-HOTKEYLD-W·套件 battle_hotkeyld_e0335
  16/16·消费注记七」恰一处段替换。
- `docs/evidence/e0335.md` 消费注记七（纯 LF 尾追加·+5151B·显式 --base；IDXWRAP-EV2
  增补节在基零触碰）。
- `docs/EVIDENCE.md` E-0335 行开发列＝早段合并瘦身一笔（TAKERPROT2 两 token 合并
  →「TAKERPROT2 消费=9d8c 协议族＋arg0 链补全（注记三/六）」·承载＝消费注记三/六
  节头在档机械核）＋尾 token「；HOTKEYLD 消费=设键装载链模型层（注记七）」＝格
  93→96≤100·段全≤45〔4/26/38/25〕·CR 总数守恒 397·恰一行差断言·增补列（姊妹窗
  IDXWRAP2 token）零触碰。
- evidence_index_format **6 passed 0 failed**（blob 回灌工作树后跑）。
- 工作件留 `.local/battle-hotkeyld-w-r612/`（证据切片/探针 PIN 换算/结构 dump/
  blob×4/构造脚本）不入仓。
