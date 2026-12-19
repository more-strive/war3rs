# 任务记录：BATTLE-CASTDIFF-EV（battle 台账 R586·battle 线取证窗）

- 日期：2026-12-20；窗口＝ZCode 派工体系窗（GLM-5.3-Flash）；调度基点 HEAD=3ef5fb247
- 性质：纯取证零码（两瞬移面体级转录对拍）；零 REA job（查库先行·空洞成立）；零 crates；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台；全量未跑〔多窗口令 2026-12-05〕

## 目标

R585 节（BATTLE-CAMFOLLOW-W·2ae1409ee）沿留移交①：引擎跟随尾提交原语 FUN_6f346440 与产品承载 PanCameraTo 产品面 FUN_6f344420 两瞬移面差异（e0340:564 尾原语体级转录归取证窗）＝两体 own-body 全 SEQ＋逐指令对拍分类＋caller 谱（E8+E9 双通道＋extent 归容）＋语义归判（调用契约差异·业务名不发明）。

## 对账与查库

- 开工 fetch HEAD==origin/main==3ef5fb247（调度基点同点·零班中前移）；台账末节现读 R585 取 R586（`## R586` 全 blob 零占用）；件名谱 castdiff/camdiff ls-files 零占用。
- 任务面 virgin 复核＝INDEX-battle.md 首行「R586 起沿留三件（6f346440/344420 瞬移面差异·运行期接线·666d50 位置读供给）」·本窗自任①；沿留②（运行期接线＝运行期域）③（FUN_6f666d50 位置读产品供给＝写码面）不自取承原样。
- 查库先行＝两地址 docs/evidence＋evidence/summaries＋EVIDENCE.md 全文 grep：伪码面在库（evidence/summaries/e0213-camera.txt raw e 全文·e0213:65 语义级·e0213:189 E8 恰 3·e0254:92 链位·e0313:1134 置位方 384B·e0323:56/417/426/458 语义与 callers）＝**体级 SEQ 空洞成立，零新 REA job**。
- Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 动前实跑一致（recon1 内嵌断言）。
- 盘面他窗在途件（probe_render_sdbhost20_ev.py M＋render-sdbhost20-ev.txt M＋audio-hitcc-ev.txt M＋.local_q2sub_ledger_tail.txt ??）零触碰零卷入。

## 证据 ID 与资源依赖

- 消费既档：E-0213（e0213:65 管理器方法语义级/e0213:189 caller 谱 join）、E-0313（e0313:1134 +0x38c 置位方 384B·e0313:1162 沿留）、E-0254（e0254:92 跟随链位）、E-0253（e0253:72 SetCameraPosition native 写方）、E-0340（:564 跟随链体级·:928 拖拽提交体·消费注记三十二 UNPROVEN①）、E-0323（e0323:56 定速 3000/417 句柄释放 callers/426 345e70 callers/458 341a70 callers 7 站）、E-0341（GS cookie 0x6fb6a774 join）。
- 本窗产出＝e0340.md 新增补（R586 节）·探针 evidence/parsers/probe_e0340_camdiff_ev.py＋摘要 evidence/summaries/e0340-camdiff-ev.txt 两新件。
- 零 REA job：全程零桥 capstone＋PE 直读（Game.dll 真身字节）。

## 实现范围（取证结论摘要）

1. **两体真界**：FUN_6f344420 [0x6f344420,0x6f34474e) 814B/213 条 sha 0ab06495…（尾 ret+cc(2)→0x6f344750 孪生 timed 核；早退 ret@0x6f34459c 近支出口＝je 0x6f34454f→0x6f34459f 域内跳自证非体尾）；FUN_6f346440 [0x6f346440,0x6f3465c0) 384B/121 条 sha f4240d74…＝e0313 既档 384B 恰合。全 SEQ 334 条转录在探针 PIN。
2. **逐位对拍**：文本全同对 24 位＋同靶异站 call 对 6 对＋rel32 位移伪差 0 位＋归一 call 互撞噪声 3 不计＝callee 谱交集 5 靶 {345e70/341a70/346ff0/b720/b630}·五 census 全含两体站；census 总数 {341a70=7＝e0323:458·345e70=5＝e0323:426·346ff0=4＝e0323:417} 三方既档全中。
3. **常量表**：pan min(4000.0,3000.0)=3000.0（comiss+ja@0x6f34448c＝e0323:56 指令级坐实）·阈 0.001f·倒数 1.0f；pos 阈全局 [0x6fbb8288]＝.data 非静态位（BSS 形·运行期值沿留承原样）。
4. **caller 谱**：pan E8 恰 3（JASS PanCameraTo 族薄壳双站 FUN_6f1f1950/FUN_6f1f1a60＋CameraSetup 核 FUN_6f209f40 真界精化 974B）；pos E8 恰 6（SetCameraPosition native FUN_6f1f4200·**新钉宿主 FUN_6f343c40 396B**·模式域体 FUN_6f343dd0 1603B·FUN_6f34daa0 64B/FUN_6f34dae0 146B extent join·拖拽提交 FUN_6f37c520 310B）；双目标 E9=0·dword=0。归容配方勘正＝终结者判据＋prologue 双门（初版序言形独门三站偏移实证 {0x6f34daa3/0x6f209f47/0x6f343dd6}＝体内 56 8b f1 惯式伪入口·R216 回扫盲区第三形态）。
5. **语义归判**：共同前段骨架（清 target→边界投影→取消旧 pan tween→现位读）；pan＝速度型 tween 平移契约（近支<0.001 立即设位/远支 tween z 支[+0x1e0]+[+0x1cc]=1·主支[+0x464]）；pos＝立即落位＋位移超阈通知契约（b630 单一路径→软浮差链→comiss [0x6fbb8288]→CGameUI 门→[[ui+0x3bc]+0x38c]=1 脏旗）。引擎跟随两通道皆投 346440＝**R585 UNPROVEN①就此闭合**；R583「按契约承载不猜替换」裁定由证据支撑（替换决策归写码窗·本窗不裁）。
6. **可写刀裁定**＝零新挂：双面产品承载已在档（camstate.rs FN_PAN_INSTANT/FN_POSITION＋camera.rs pan_instant/位置直写注·drag_scroll/cam_follow 接线）＋SetCameraPosition native 已实现（native_table.rs/presentation.rs）＝本证据不开新独立实现面。

## 未决项（沿留移交 R587 起·按需域窗）

①pan z 支三 callee（FUN_6f342890/FUN_6f03afb0/FUN_6f03af40）＋FUN_6f03e6e0/FUN_6f03af40 tween 节点族 own-body（camstate/tween 域窗）；②pos 头调 FUN_6f347210 own-body（e0213:220 快跳通道域窗）；③软浮差链六 callee own-body＋[0x6fbb8288] 运行期值（e0313:1162 既档沿留承原样·运行期他机）；④FUN_6f343c40/FUN_6f343dd0/FUN_6f209f40 三宿主 own-body 逐支；⑤R585 UNPROVEN②③承原样（运行期接线＝运行期域·666d50 位置读供给＝写码面）。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_e0340_camdiff_ev.py：**TOTAL: 74 PASS / 0 FAIL**（--write）·--write 第二跑同 TOTAL·--check **TOTAL: 75 PASS / 0 FAIL** 含摘要哈希对拍 PASS；三跑同哈希＝摘要 sha256 `09b74c93f3b8b37f03b6aed6b399c6be70c575fef91e7d3625e8093ac9e01022`（6644B 纯 LF）·探针 sha256 `20b7630faac1f122f503ce135792d1c6792c2ceefd45477b3314427fcce16321`（85071B）。
- PIN=builder .local/battle-castdiff-ev-r586/{recon1.py→facts.json→build_probe.py} 自 Game.dll 机械读数注入零手抄。生成期自检红如实登记：builder 侧 5 笔全检查侧（三引号收口漏 `'''`／PIN 常量 dict 取字段两处／摘要 host int 拼串两处）＋recon 配方两笔（早退 ret 假界续走·宿主归容终结者双门勘正）——机器读数为准改检查侧零 PIN 值改动。
- evidence_index_format（受保护 swap 跑法：备份→swap 本窗 EVIDENCE.md blob→cargo test --workspace --test evidence_index_format→恢复→sha256 对拍 IDENTICAL）＝**6 passed 0 failed**（表结构/计数/升序/标题 56/状态枚举/开发增补段长/链接）。
- 四共享档 blob 构造断言全过（e0340 +8889B·台账 +7051B·tr-battle +992B·EVIDENCE −13B＝格 158→149·CR 守恒 397·恰一行差）。
- 全量未跑（多窗口令 2026-12-05）。

## 账目

docs/evidence/e0340.md（增补节·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/battle-parity-ledger.md（R586 节·同款）＋docs/tracks/tr-battle.md（前沿 R586 置顶·动态锚 R585 行 1:1 前插·未触区字节恒等断言内置）＋docs/EVIDENCE.md（E-0340 行增补列早段瘦身迁详情档〔「增补三 E-0340EV3」＋「勘误注记一 WSIM-W11」两段删＝承载=e0340.md L172/L249 节头在档机械核·零丢失〕＋格尾 token「；增补 R586 CASTDIFF 两瞬移面」·混合行尾行级字节替换·CRLF 终止保留·CR 397 守恒）＋探针/摘要两新件（PATH=blobfile 等号形）＋本记录（工作树形）。crates/ 零触碰；工作件留 .local/battle-castdiff-ev-r586/（recon1·facts.json·build_probe·build_docs·sec 稿·stage_blobs·EVIDENCE.bak）不入仓。
