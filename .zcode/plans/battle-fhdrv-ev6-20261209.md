# 任务记录：battle FHDRV-EV6 对局线纯取证窗（对局线帧驱动第七班）

- 开工：2026-12-09。开工 `HEAD=c4882237`（=origin/main；任务书示号 3750d922 之后已落 `c4882237`＝HUD-EV10-W R211；以开工实读为准）。
- 台账号位：预认 **R212**（先落保号/后到让号；开工 HEAD 台账末节 R211＝HUD-EV10-W，R208 弃号；提交前重读台账末节核定）。
- 目标二进制核对：`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（`testdata\WarcraftIIIFrozenThrone\` 下，sha256sum 实跑）＝与档头一致。
- REA 桥判活（开工）：`node D:/tools/rea-snapshots/rea-job.mjs --status`＝驱动未运行／Ghidra 桥冷／队列 7＝已报用户，本窗不预热、不 --stop、不动队列件；取证走零桥 capstone 通道（在库摘要/raw 复读＋字节直读），Ghidra 伪码与 xrefs 面如需桥级证据＝带界沿留登记。

## 目标

清账 `docs/evidence/e0313.md` 在档沿留两簇（以档内实文为准；任务书三簇）：

1. **①挂接站 slot6 虚派发静态定位**（FHDRV-EV5 §F／§I.3、消费注记十三 C-EV5-6「挂接站 slot6 虚派发静态未定位＝两模型账面沿留」）。
2. **②帧宿主 3 秒门域逐站**（消费注记十三产品未建模面登记「[wf+0x390] AsyncIdle 累计钟／[wf+0x380]／[+0x388] 帧宿主侧 3 秒门域」）：三槽写站/读站/门臂逐站定谳，对拍 deposit 侧既有模型面（FUN_6f3617d0／产品 `IdleUi.period_accum_384`）。
3. **③⑤⑫⑳㉒ 站 dt23c 站参不建模注记的静态可证面**（若可钉则升级为定谳承载注记）。

## 证据 ID 与依赖

- 主证（命中即引零重复取证）：E-0313 全节——增补（FXENV-EV4）§E 帧内消费序 24 站／增补（FXENV-EV5）§A vt 表首、§C 帧宿主门与帧头/帧尾段、§F 根派发站归属／增补（FHDRV-EV2）§A vt 槽值表、§E 被走查实例身份／增补（FHDRV-EV3）§A slot10 逐句／增补（FHDRV-EV4）§D 注入链／增补（FHDRV-EV5）§A 写方链、§F 根派发站归属／INPUT-FHDRV-EV2 §A–§B／消费注记十三（FHDRV-W3，R204）。
- 摘要：`evidence/summaries/e0313d-fxenv-ev4-static.txt`（§2 帧宿主 24 站字节钉）、`e0313e-fxenv-ev5-static.txt`（§2 vt 全表／§C 帧宿主门）、`e0313i-fhdrv-ev4-static.txt`（§5 FUN_6f09be30 头尾窗）、`e0313k-fhdrv-ev4-static.txt`（§1 写方链／§6 挂接配对负结论）。
- 跨档命中：E-0335 Q1（[CGameUI+0x1b4]＝输入处理器槽、FUN_6f356ac0 切换体＝模式族 slot6「查询」——本窗候选排除依据）、E-0304 事实㉜㉞（FUN_6f0caa90→FUN_6f184f00→vt+0xc Draw＝⑳/⑤⑫消费链在档）、E-0293（CSpriteUber 绘制变换）、E-0231（CAgentTimer vt 0x6f95254c——ctor +0x384 常量形归属）。

## 文件面（本窗专属）

- `docs/evidence/e0313.md`：认领块登记＋增补节（FHDRV-EV6）。
- `evidence/parsers/probe_e0313l_fhdrv_ev6_static.py`＋`evidence/summaries/e0313l-fhdrv-ev6-static.txt`（双跑同哈希）。
- 共享三文档（EVIDENCE.md／TRACKS.md／battle-parity-ledger.md）：BLOBFILE 自提交时 HEAD 字节构造＋增量（台账工作树 M＝陈旧基删除形〔缺 R207–R211〕零触碰）。
- 任务记录本档。零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、不写行为代码。

## 号位与命名

- 增补节标号：**FHDRV-EV6**（任务书示号未被占用：e0313.md 现有 FHDRV-EV2/3/4/5＋INPUT-FHDRV-EV2；FXENV-EV6 为另一系列不撞）。
- 探针/摘要前缀：`e0313l-fhdrv-ev6-*`（e0313a–k 已占用，l＝顺延位）。

## 查库先行

- 三簇地址/函数名全库 grep（`libgrep.py`／`libctx.py` 逐 token）：`6f09ca30`（e0313/E-0195）、`6fbb9d88`（e0313×12/e0216/e0335/e0244/e0295/e0170/e0094）、`6f09c9f0`（e0335×8/e0313×3/e0216/e0059）、`6f09b7c0/6f09b890`（e0313 §F）、`6f09a430`（e0313/e0297/e0306/e0244/e0170/e0304/e0173/e0164/e0162）、`6f3684d8/6f3684ba`（e0313 EV4 §E/EV5 §C）、`6f3617d0`（e0313×9/e0231×3/e0300）、`6f36ffb0`（e0313/e0231×5）、`6f368930`、`6f95fe7c`（e0313/e0328）、`6f184f00`（e0313×7/e0304×3/e0303×3/e0333×2/e0125/e0124/e0306）、`6f0caa90`（e0293×5/e0313×4/e0304×3/e0297×3/e0303×2/e0147×2/e0134×2）、`6f369370`（仅 e0313 EV4 §E＝体级空洞）、`+0x1b4`（E-0335 Q1 注入链＝模式族身份）。
- 命中即引结论：E-0335 Q1 [CGameUI+0x1b4]＝输入处理器槽（模式族）→本窗 slot6 候选排除；E-0304 ㉜㉞＝FUN_6f0caa90→FUN_6f184f00→vt+0xc Draw 消费链→③簇承载注记升级依据；e0313k §1c＝FUN_6f3617d0 面已档→②簇 deposit 对拍只补钉。

## 实现范围

纯取证窗：查库复用＋零桥 capstone 探针（配方沿 probe_e0313k：PeImage＋int3/次序言体界＋decode-at-disp 覆盖窗扫描）；不写行为代码。

## 验证结果

- **零桥探针**：`python -I evidence/parsers/probe_e0313l_fhdrv_ev6_static.py`（sha256 `0f720184b2d3edfa5ce048bf15301193eafc056200fb103587db0cc7e422d133`）→**130/130 自检 PASS**；`--write` 双跑同哈希 `31878a55991085535bca64099208dcb7dbefc561119788aea177ac532c5c67b2`（摘要 14,080 B＝`evidence/summaries/e0313l-fhdrv-ev6-static.txt`，202 行）。首跑 126/130 红（authority form 判据／⑳站参钉址 0x6f3617e2→0x6f3617de／wf 域清单漏 0x6f3581b0+0x6f359220 两容器／modeanchor 回窗判据改容器判据）当轮修。
- **取证纯度**：零 REA job（桥冷未预热）、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零行为代码。**全量未跑（多窗口令 2026-12-05）——纯取证窗无码面；evidence_index_format 对本窗 EVIDENCE blob 隔离树实跑 5/5（见下）。**
- **evidence_index_format（隔离树）**：`git archive HEAD`＋本窗四共享档 blob 叠置（docs/EVIDENCE.md／docs/TRACKS.md／docs/evidence/e0313.md／.zcode/plans/battle-parity-ledger.md）＋独立 CARGO_TARGET_DIR，`cargo test --workspace --test evidence_index_format` **5 passed; 0 failed** EXIT=0（树 `.local/iso-fhdrv-ev6/`＝基 c4882237 的 crates 快照＋基 7c94246f 的四共享档 blob——基点班中四连漂移（c4882237→1530da20→7c94246f，共享档他轨窗各改一行）逐轮重造，最终 blob 与 CAS 基＝**7c94246f**；crates 基差异对本纯文档门无涉＝测试只读 docs/EVIDENCE.md；日志 `.local/fhdrv-ev6/iso-test.log`）。
- 三簇定谳概要：①wrapper 语义定谳（arg≠0 置根／arg==0 自清/无操作）＋引用面纯虚表（.rdata 157 站全 slot6）＋全 .text call/jmp [reg+0x18] 恰 499/77 站权威枚举、接收者三分类（wf 配对 0／根读配对 0／模式族 8 站排除）＝挂接站静态未定位负结论升级带界；②门域五槽站图锁死（装配 +0x388=1 初态／⑥jbe 严格>3.0f／⑧5.0f 定步／⑩FUN_6f368e90 消费清零／⑱复位三连含 +0x384／+0x38c setter FUN_6f346440／+0x388 setter 族＝FUN_6f3593f0 死码＋FUN_6f359470 事件臂）＋deposit 侧字节级同构对拍；③⑤⑫⑯⑰三体⑳三臂㉒站参＝dt23c 全数字节钉＋FUN_6f184f00 29B 壳体全录＝「站参不建模」升级定谳承载注记。

## 未决项

1. 挂接站运行期值（[0x6fbb9d88] 运行期对象身份）＝只读探针域（本机禁令下归他机/用户配合）；两模型账面维持。
2. FUN_6f346440 的 [0x6fbb8288] 全局阈运行期值与软浮和链六 callee 体级；其余五 caller（0x6f1f423a/0x6f343dc0/0x6f34dad6/0x6f34db65/0x6f37c611）容器体级（0x6f344250∈FUN_6f343dd0 已锚）。
3. FUN_6f3938c0（[CGameUI+0x3c0] 域）体级；FUN_6f266d70 事件体上游与 CEvent 投递域衔接面。
4. FUN_6f369370 昼夜模型带体级；⑰三 callee（FUN_6f3702a0/FUN_6f3b6600/FUN_6f3b8760）体级；⑳新两臂实参域 [wf+0x588]/[wf+0x58c]/[wf+0x3ac] bit1 业务名；FUN_6f34bd40 析构核 +0x380/+0x384 读面语义。
5. 扫描界：jmp 形 77 站逐站容器分类；lea 间接派生指针寻址未扫（沿 EV3 §B 界口径）；.rdata 27 站 COL 回溯未达（界 0x400）表身份＝推定同族未逐。

## 账目

- `docs/evidence/e0313.md`：认领块（工作树 CRLF 直改＋blob 自 HEAD 纯 LF 同构）＋增补节（FHDRV-EV6）＝BLOBFILE 自提交时 HEAD 字节构造（diff＝认领行 1 段＋节尾插 57 行纯增量，机械验证）。
- `docs/EVIDENCE.md`：E-0313 行增补列 token（锚唯一断言；CR 守恒 394=394）＝BLOBFILE。
- `docs/TRACKS.md`：TR-BATTLE 链头 R212 段（链头模式沿 R211 先例：`⓪ R212 …；R211 …`；CR 守恒 261=261）＝BLOBFILE。
- `.zcode/plans/battle-parity-ledger.md`：R212 节（BLOBFILE 自 HEAD 纯 LF；工作树 M＝陈旧基零触碰）。
- 任务记录本档（工作树直列）。他窗在途件（menuflow/glue/fdf slot55 系盘面、evidence/parsers/e0325f*、menu/audio/worldrender 台账）零触碰零卷入。
