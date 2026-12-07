# HUD-W4 肖像双条/忙位消费窗任务记录（2026-12-07；对局台账 R130）

## 目标

消费 E-0333 增补（HUD-EV4，R129，b1d8d5de）落码契约 D1（双条刷新核）＋D2（忙位生命周期）：
让现有肖像 SetUnit 流程在 RefreshBars 站（`FUN_6f3bb8c0` 调用记录）落 D1 刷新核，
登记 D2 装载编排/完成清零/事件分派/触发壳 op 面；验收走 emu §1–§6（V1–V11、
S1–S5、O1–O11）与 static §1–§5 摘要行钉。全程零 REA job、零 War3.exe 启动/attach、
零运行期探针、零视觉模型/OCR/截图推断；落码前无新取证，缺口只登记不猜。

## 开工核对

- AGENTS.md、docs/PROJECT.md、docs/CONVENTIONS.md、docs/COLLABORATION.md、
  evidence/README.md 读毕；docs/EVIDENCE.md/TRACKS.md（HEAD 含 R129 token；
  工作树为陈旧基——BLOBFILE 不回写，提交时自 HEAD 字节构造）、
  docs/evidence/e0333.md 增补（HUD-EV4）节全文回读。
- 目标哈希 certutil 实跑：War3.exe `487622df…f2`、Game.dll `e04d1716…3a`——与
  docs/EVIDENCE.md 基线一致。
- 查库命中即引（零重复取证）：
  - E-0333 本档增补（HUD-EV4）节 D1/D2＋勘误 K8/K9/K10＋变体消费边界＋消费点映射
    （任务记录 battle-hud-ev4-20261207.md）。
  - 摘要 `evidence/summaries/e0333e-hud-ev4-{emu,static}.txt`（emu `a1e4b11d…edc`
    110/110；static `3fbe2d52…487` 194/194；LF 归一 sha256 身份钉入套件）。
  - **softfloat.rs 查库命中**：`soft_add`（FUN_6f0529d0）与 `soft_f32_to_i32`
    （FUN_6f052f30）已为 E-0250 位级转录在档——本窗零重转录，HUD-EV4 emu §1/§3
    向量转为其验收钉（±0 序/(−inf)+(+inf) 两差异与 inf→0/NaN→0x80000000 域外
    位形经本窗逐式核算与软加/截断实现一致）；仅 `soft_ceil`（FUN_6f053510，
    63 条钉）为新增原语，落 softfloat.rs（软浮点单源位，CONVENTIONS §1）。
  - 复用既有：`hp_color/hp_text_color`（H17，补阈等向量验收）、`life_frac`（H16）、
    `cvttss2si`（minimap）、`UNIT_TAG/WRAPPER_HIDE_BAR_BIT/ALIVE_VA/MAX_STAT_VA`
    等常量、`UnitView`（门④⑤承载）、`Wrapper.refs`（清站 −1 面）。
- 工作树现状：`crates/war3/src/render/terrain_*` 四件＋`e0231.md/e0313.md` 为他窗
  在途，不碰；共享文档（EVIDENCE/TRACKS/台账）提交走 BLOBFILE 自 HEAD 字节构造。

## 证据契约（写码前登记；权威面＝e0333.md 增补（HUD-EV4）节）

### D1 双条刷新核（bars.rs 新模块；`FUN_6f3bb8c0`，427 条钉）

- **五门连判**（0x6f3bb8f0..0x6f3bb93d，任一败 ⇒ 全跳＝零 op）：①`[+0x260]≠0`
  忙位；②`[+0x238]` 空；③句柄解析空（emu V1c＝解析 0）；④`[记录+0xc]≠'lga+'`；
  ⑤`[记录+0x20]≠0`。门⑤对象＝池解析记录（探针 `rec+0x20`）；HP 段位 8 测试对象
  ＝wrapper（探针 `wrapper+0x20`）——两对象分立（探针 setup_case 实证）。
- **渲染态对**：保存 FUN_6f0e3ab0（6 out）→设置 FUN_6f0e3980(0,1,0,1,0,1)→尾段
  恢复（值取自保存槽）＝op 面（渲染域归属他窗，替身承载）。
- **懒建**（emu V11）：`[+0x240]`/`[+0x244]` 任一空 ⇒ 两槽各重建（单块双条）：
  alloc 0xc4（FUN_6f120628；断言 CPortraitButton.cpp 0x1b1/0x1bf）→FUN_6f0bfb10
  (父帧=[CGameUI+0x428], 2, 0)→锚(slot0, 父帧, id6, x=0x3e5b851f, y=0x3ce7d567
  HP／0x3c6147ae MP)→宽 0.078125→高 0x3c428f5c→FUN_6f0c0c20(2)/FUN_6f0c1400(0x10)
  →底色 0xff23cd00 HP／0xffc3dbff MP→材质 FUN_6f0bffc0(0xee000000 族)→字体链
  FUN_6f02a2f0('PortraitStats')→FUN_6f324ad0('MasterFont', 比例)→FUN_6f0c0b40。
  分配回值＝显式输入（不建模分配器）。
- **修饰求和**：FUN_6f37e570 构造 A/B 两聚合对象（B 先 A 后）→FUN_6f46f570
  （E8 恰 6 站）＝单 op；四字段加数按站序显式输入：HP 现值＝先 B+0x38（站
  0x6f3bbcca，槽 [-0x84]）后 A+0x38（0x6f3bbcd7，[-0xe0]）；HP 上限＝B+0x40/A+0x40
  （[-0x7c]/[-0xd8]）；MP 现值＝B+0x3c/A+0x3c（[-0x80]/[-0xdc]）；MP 上限＝
  B+0x44/A+0x44（[-0x78]/[-0xd4]）。逐字段转录沿留（增补未决①）。
- **HP 段**：存活门 FUN_6f66ea60（真字节 `[unit+0x5c]&0x10000`）∧ wrapper 位 8
  （test byte [esi+0x20],8）⇒ 跳 HP 段（缓存不动）；亡故照跑。vt+0x12c 生命→
  软加×2→**soft_ceil 上取整（K9）**→**soft_trunc 截断**→缓存 `[+0x248]` 现值/
  `[+0x24c]` 上限**无条件先写后比**→两对全等 ⇒ 跳文本/宽门/色段（cmp/je 字节距
  d50(2B)+d52 jne(2B)+d54(2B)+d56 je 重构与档文契约句一致：任一异 ⇒ 写）→
  wsprintf(buf 0x28, "%u / %u"@0x6f9910e4)（%u 无符号，0x80000000 渲染
  2147483648）→FUN_6f0c1020([+0x240])→测宽 FUN_6f0c0580 comiss 0.078125
  jbe 恰等/无序保留、>阈 ⇒ FUN_6f0c1020("")→色段（基 0xff00ff00；frac=
  FUN_6f398ff0 真链；frac>0.6 ⇒ R=cvttss2si(255−(frac−0.5)·255·2)&0xff；否则
  臂2：0.3<frac≤0.6 ⇒ /0.6、其余（含 NaN）⇒ /0.8，G=cvttss2si(·255)&0xff、
  R=0xff）→FUN_6f0bfa30([+0x240])（刷新路唯一色站）。
- **MP 段（K8/K10）**：上限门 FUN_6f03ae60(wrapper+0xb8) comiss [0x6fbb81d4]
  （≤0 或 NaN ⇒ 全跳）→FUN_6f03adf0 现值→软加×2→**直截断（无上取整）**→缓存
  `[+0x250]`/`[+0x254]` 先写后比→全等跳→wsprintf→FUN_6f0c1020([+0x244])→宽门
  同式→置空串；**刷新路零色写**（FUN_6f0bfa30 体内恰 3 站＝懒建×2＋HP×1），
  MP 色恒懒建底色 0xffc3dbff。
- **原语**（softfloat.rs）：`soft_add`＝a+b（+0)+(−0)→−0.0、(−inf)+(+inf)→+0.0
  两处非 IEEE）；`soft_ceil`（新）＝上取整到整值浮点：|x|<1（含 ±0）→+0.0f、
  NaN/±inf/整数恒等、正分数 trunc+1／负分数 trunc；`soft_trunc`＝既有
  `soft_f32_to_i32`（inf→0、NaN→0x80000000、域外 0x80000000、有限向零）。
  −inf 截断位形未单证（体 31 条已钉，逐式转录沿留）＝显式未决。

### D2 忙位生命周期（busy.rs 新模块）

- **写站** `0x6f3afd4d`（`mov [esi+0x260], edi`，宿主编排体）／**清零站**
  `0x6f3924a9`（`mov dword [esi+0x260], 0`，字节 c7 86 60 02 00 00 00 00 00 00，
  宿主 FUN_6f3924a0）——肖像族域内恰此两站。
- **清肖像体 FUN_6f38f650**（30 条钉）：`[+0x260]≠0` ⇒ 早退；否则取消 `[+0x1e4]`
  （FUN_6f7c0420）→FUN_6f0a3a10(p, mgr=0, −1, 0)＋`[+0x258]=0`→隐 `[+0x240]`/
  `[+0x244]`（FUN_6f0bf8d0）→旧 wrapper 引用 −1（归零调 vt[0]）→`[+0x238]=0`。
- **清忙位体 FUN_6f3924a0**（17 条钉）：`[+0x260]=0`→取消 `[+0x200]`/`[+0x21c]`
  →清肖像体（真跑）→FUN_6f355080(CGameUI,1)。
- **事件臂 FUN_6f3a0420**＝肖像 vt 0x6f9922fc 槽 +0xc（dword 恰 1＝0x6f992308；
  vt-only），跳转表 0x6f3a0580 五臂：0x50065→忙门（busy≠0 ⇒ 叶不调）＋叶体
  FUN_6f3b5ca0(p, [evt+0x18]f, [evt+0x14])（余门＝wrapper 解析/evt+0x10 同值，
  未决②＝显式输入）；0x50066/67→忙门＋叶体 FUN_6f3b5e50(p)；0x50068→清忙位体
  （**无忙门**）；0x50069→取消 `[+0x21c]`＋FUN_6f3afc70(p, `[+0x260]` 忙位
  wrapper, 0)；未知码直落尾调。每例尾调 FUN_6f0aac60(p2, evt) 恰一次。
- **装载编排 FUN_6f3afd10**（68 条钉）：清肖像→路径 FUN_6f324cd0→装载链
  FUN_6f3b2ce0(肖像, 路径, a2)→FUN_6f3afc70(p, wrapper, flag=`f2>0` seta——NaN⇒0)
  →**忙位写 `[+0x260]`=wrapper**→模型帧 FUN_6f0a3300（非 0 ⇒ FUN_6f32ff90/
  FUN_6f186fc0 两体＝op 面，体级未证）→**无条件投 0x50068→`[+0x200]`**（f=f1，
  载荷=肖像）→**条件投 0x50069→`[+0x21c]`**（f=f2）：条件＝f2 有序非零
  （ucomiss f2,0＋lahf＋test ah,0x44＋jnp＝有序等值才短路——NaN/等值均不投）
  ∧ f1>f2（comiss jbe——等值/无序不投）（emu O6/O7a–O7c）。
- **触发壳 FUN_6f355ef0**（61 条钉）：`[CGameUI+0x180]∈{1,3}` ⇒ FUN_6f3b3370
  ([CGameUI+0x400], 7 栈参)（无编排无壳尾段，O9）；否则惰读偏好 0x21
  （`[CGameUI+0x28c]`；O11 空缓存 ⇒ PrefGet/PrefSet）→wrapper≠0 ⇒ 编排
  （ecx=[CGameUI+0x3f4]）＋壳尾段 FUN_6f357690（6 栈参，O10/O10b）；wrapper=0
  ⇒ 编排不调、壳尾段照跑（O11）。
- **SetUnit 接线**：`set_unit` 尾段 RefreshBars 站（FUN_6f3bb8c0 调用记录）即
  D1 刷新核执行站（引擎序＝换对象/类型键写后）；忙位门语义＝D2 生命周期
  （编排写站置忙、0x50068 分派清零）。MP 显隐门的 max_mana 读（H18）与 D1
  MP 上限门读同为 FUN_6f03ae60(wrapper+0xb8) 单源复用。

## 验收输入/预期（摘要向量；预期值绝不取自本实现输出）

- emu §1：soft_add 14 定向位型（含两非 IEEE 差异行）。
- emu §2：soft_ceil 24 定向位型＋200 随机点（域 [−5000,5000]；模型 |x|<1⇒+0.0
  否则 ceil——探针 Python `random.Random(7)` 不可移植镜像，套件用测试侧 LCG
  ＋独立 f64-ceil oracle 对拍，域同探针）。
- emu §3：soft_trunc 10 定向（inf→0、NaN/2^31→0x80000000）。
- emu §4：V1a–V1e（五门独立早退＝零 op）、V2（正常路替身序列 save6→set6→
  aggregate→text→colour→mana_max→mana_cur→mana_max→text→set6；HP「200 / 200」、
  MP「50 / 100」；缓存 200/200、50/100；frac=1.0 ⇒ 色 0xff00ff00）、V3（两对
  全等＝无文本/无色写＋缓存仍重写）、V4（上限缓存异 ⇒ HP 文本）、V5a/V5b
  （宽门恰等保留／>阈追加空串）、V6a–V6f（色段阈等与两端）、V7a/V7b（存活
  ∧位8 跳 HP 段 MP 照跑／亡故 HP 照跑）、V8a/V8b（MP 上限 0/NaN 全跳）、
  V9（修饰加数「112 / 301」「52 / 101」——MP 无 ceil）、V10（NaN 现值
  0x80000000 ％u 渲染 2147483648）、V11（懒建双 ctor_render＋MasterFont×2）。
- emu §5：S1a–S1d（忙门/叶体）、S2a–S2e（0x50068 清忙位体全链）、S3a/S3b
  （0x50069 取消＋重放）、S4（未知码直落尾调）、S5（尾调恰一次）。
- emu §6：O1（编排序）–O8（flag seta/条件投递）、O9–O11（触发壳三分支）。
- static §1（21 整函数钉条数）、§2（站位引证逐地址）、§3（引用普查）、§4
  （串/浮点常数）、§5（跳转表五臂）＝套件行钉。

## 实现范围（落码清单）

- `world_runtime/softfloat.rs`：＋`soft_ceil`（FUN_6f053510；E-0333 HUD-EV4 锚）。
- `game_hud/portrait/bars.rs` 新：D1 刷新核（`refresh_bars`＋`BarOp`/`BarEnv`/
  `BarUnit`/`BarAddends`/`BarId`＋懒建 op 面常量）。
- `game_hud/portrait/busy.rs` 新：D2（`load_orchestration`/`clear_busy`/
  `clear_portrait`/`dispatch_event`/`load_trigger`＋`BusyOp`/`LoadEnv`/
  `GameUiView`/`PortraitEvent`）。
- `game_hud/portrait.rs`：Portrait 增缓存/管理器/三挂起槽字段（+0x248..+0x254/
  +0x258/+0x1e4/+0x200/+0x21c）；`SetUnitEnv` 增 D1 输入字段；`set_unit` 增
  `bars_out` 参并在 RefreshBars 站执行刷新核；模块头增补消费注记。
- `tests/battle_hud_e0333d.rs` 新套件（emu §1–§6 向量＋static 行钉＋接线与
  忙位生命周期状态迁移）；`tests/battle_hud_e0333.rs` 机械更新（Portrait/
  SetUnitEnv 字面量＋set_unit 调用形，断言零改写）。

## 验证计划

定向：`battle_hud_e0333d`（新）＋`battle_hud_e0333` 28＋`battle_hud_e0333b` 12
（同域回归）＋`cargo test -p war3 --lib game_hud::`＋`cargo check -p war3
--all-targets`＋触及文件 rustfmt＋`evidence_index_format` 隔离树。
**全量未跑（多窗口令 2026-12-05）。**

## 未决（消费期登记；不猜）

①修饰求和器 FUN_6f46f570 逐字段转录（聚合槽→统计字段映射＝消费显式输入，
本窗按站序对承载）；②0x50065/66/67 臂余门（wrapper 解析 FUN_6f037810＋
evt+0x10 同值）与叶体真体逐句；③FUN_6f7c0480/6f7c0420 投递/取消体级；
④'PnUA' +0xa8 字段语义域；⑤soft_trunc −inf 位形未单证（31 条钉逐式转录沿留）；
⑥FUN_6f32ff90/6f186fc0 两体（编排模型帧非 0 支）；⑦E-0333 既有未决①②③⑤⑥⑦⑧
维持；⑧屏上发射不落（零 quad；文本/色值＋op 面承载＝HUD-W 以来的红线）。

## 收班（2026-12-07；对局台账 R133）

- **实现＋套件入库＝代提交 `0cae1c8c`**（他窗规范代提交——「其他窗口停止开发后遗留的在途改动，本窗代为收尾入库」，提交信息完整记录本窗刀面与验证〔check --all-targets EXIT=0＋e0333 28＋e0333d 18〕并登记 fdf 3 红归属；按 COLLABORATION「规范代提交→核毕干净退场」不重复提交不 revert）。代提交快照先于本窗末轮 rustfmt——六触及文件的格式形随 R133 登记批入库（功能零差异，fmt 后三套件复跑全绿）。
- **验证终数（主目录定向实跑）**：`battle_hud_e0333d` **18/18**（自 12 红三轮自纠至全绿：实测键形「；实测 」、EVT 常量位宽 `0x5_0065`（首稿 `0x50_0065`＝七位十六进制笔误）、§1 地址无 0x 前缀解析、int_seq 剥 `('post', ` 与括号、O9/O10 嵌套表改 contains、O3/O6 拆独立布景〔emu 两例 f1/f2 各异〕、portrait_id 十进制换算两次订正〔268502784＝0x10010700〕、V11 字体行分离、V6 定标句在探针非摘要）；`battle_hud_e0333` **28/28**＋`battle_hud_e0333b` **12/12**＋lib `game_hud::` **19/19**；`cargo check -p war3 --all-targets` 零错（grep -c error=0）；rustfmt 六件。lib 全量 3 红＝`fdf::fields::listboxitem_apply`（1d12f15c 既有态；本窗触及面零交集、工作树该文件零改动；0cae1c8c 已记录，待菜单线单独刀修——本窗不修他窗件）。**全量未跑（多窗口令 2026-12-05）**。
- **登记批（R133）**：e0333.md 消费注记四（直列）＋EVIDENCE E-0333 行开发列 token（BLOBFILE 自 HEAD=c89f28e8 字节构造）＋TRACKS TR-BATTLE R133 段（BLOBFILE）＋台账 R133 节（BLOBFILE——R130/R131/R132 已被他窗占用，本窗轮次取 R133）＋任务记录本节（直列）＋六触及文件格式形。提交经 `window_stage.py sentinel --fix`＋`commit`；提交前重核 HEAD 基点（R132 先例：核构造基点与提交父之间全链）。
- **环境事件**：会话中途 HEAD 自 b1d8d5de 前移至 c89f28e8（TIMER-ELAPSED-W R130／FXENV-EV4 R131／TRIGCLEAR-W R132／arch R3 math 下沉〔softfloat.rs 变兼容转发壳，`use crate::world_runtime::softfloat::` 路径经壳保持有效〕）——本窗触及文件被代提交收走后仅余 rustfmt 格式形，无基点冲突。
