# 任务记录：RENDER-LOCKVT-EV（render 台账 R257·取证窗·R256 沿留①兑现）

- 日期：2026-12-20（GLM-5.3-Flash 派工窗·同会话续棒三）
- 会话：sess_4af68b6c-d57c-40dc-b3bc-2dbacf990c31〔世系＝R255 对账核转 61073e85b＋R256 壳上游谱 aaf3b8ef3 已落库收班〕
- 开工基点：HEAD==origin/main==88d42a67（fetch 后现读）
- 落库基点：提交前现读 HEAD（显式 --base）

## 目标（调度续棒令）

render 台账 R256 节沿留移交①：h850b（0x6f158850）虚表槽槽位定位＝CDebugOsRWLock
vtable 面域窗（静态零进入通道的驱动源）。E-0291 域；源数据＝Game.dll sha256
前 8 位 e04d1716（尾段 0c3a）静态；零新 REA job。

## 查库先行（空洞成立）

- R248 措辞「caller E8=0＝虚表槽零直调形」与「0x6f1587e0＝虚表槽形·e8=0 e9=0 dw=0
  零直调零引用」＝虚表槽假设**未经定位验证**（族址从未被定位进任何 vtable）＝空洞。
- join 基准既档：R248 bodies:h850b＋调用谱站（h850←{0x6f1576d1·0x6f158802}·
  h900←{0x6f157767·0x6f1588be}）；R243 注记十四⑥ CS 原语 census 四值；R256 既档。

## 实现范围（纯取证零码）

**主面＝虚表槽证伪（R256 沿留①就此闭合＝无槽可定位）＝三通道机械定谳**：
1. **全族 46 地址×dw 全文件扫＝非 .text 命中 0**（.text 命中仅 CS 原语四件
   {cs_040=1/cs_1e0=3/ctor_100=33/dtor_1f0=132}＝R243 注记十四⑥ census 四值逐位 join）
   ＝无任何 vtable 槽/表槽含族址。
2. **RTTI 面**＝负关键词 8 形（CDebug/OsRWLock/CDebugLock 前缀组合）全零＝
   **CDebugOsRWLock 无类型描述符＝非多态类·无 vftable**（阳性对照＝COs* GUI 族
   26 TD＝通道活跃；COL VA/RVA/VA-0xC 三形 0 站如实登记＝非本面证据链不取）。
3. **孤置根集穷尽**＝{h700·h360·h3c0·h850b·orb_7e0·cx_6b0〔新钉 0x6f1576b0
   65B/24 ret_cc15 rets[62]〕} 六根 E8/E9/dw_file 三通道全零＝**『虚表槽形/虚表槽
   零直调形』读法勘正（R248 措辞降级为未证假设·本窗静态证伪·历史节原文不回改）
   ＝静态零驱动源·族层孤置（死代码候选·不发明运行期结论·承运行期他机）**。

差分＝h850/h900 E8=2 各（族内互调·R248 join 复钉）；0x6f1577e0＝KERNEL32!
EnterCriticalSection IAT 转发垫（8B/3·caller 321 站全像分布＝R527『锁原语』join）
＝邻域活性差分；建构域五体（m1/m2/ctor_100/处置域 560/5f0）零 imm32 存储站＝
域对象＝平数据表非 C++ 对象机读。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_render_lockvt_ev.py **69/69 SELF-CHECK ALL PASS**；
  --write 双跑＋--check 复跑同哈希 sha256 86f2b592862bcd1c6ef269e9aa86c40dc01d68e162558500b6792239ed02053d
  （摘要 3121B 纯 LF；探针 sha256 a98d2b474c797fa282302da760469c0edc5ee125c2f54697ea3c1dd05642e9c4 21960B）。
- PIN=builder .local/render-lockvt-ev-r257/（recon1/recon2/recon3/gen_probe1 自 Game.dll
  机械读数注入零手抄）。生成期自检红如实登记：TD/COL VA 初版误用 base+文件偏移未过节区
  映射＝勘正 fileoff→VA 反查（COL 计数 10→0 伪影随勘正如实登记）；rb 手写 offset 对
  非对齐节区错 0xC00＝归还共享 va2off 单源；cx_6b0 start hex 串未转 int。零钉值改动。
- Game.dll sha256 动前实跑一致（recon S0 断言）。
- evidence_index_format：触及 docs/EVIDENCE.md 后隔离树最小配方实跑（读数见台账 R257 节）。
- 全量未跑（多窗口令）。

## 未决项（沿留移交 R258 起·按需域窗）

1. 族层孤置运行期验证（动态初始化表/registry 断言·他机承原样）。
2. 0x6f1587e0 编排体 own-body 逐句（R248 aux 带界承原样）。
3. cx_6b0 0x6f1576b0 own-body 逐句语义（新钉·本窗 shape 带界）。
4. R256 沿留②＋R248 沿留①承原样；R254 沿留②③④⑤⑥⑦承原样。

## 账目

docs/evidence/e0291.md（取证注记三十四·BLOBFILE 纯 LF 尾追加·显式 --base）＋
.zcode/plans/worldrender-parity-ledger.md（R257 节·同款）＋docs/tracks/tr-render.md
（前沿 R257 置顶·动态锚 R256 行 1:1 前插·未触区字节恒等断言）＋docs/EVIDENCE.md
（E-0291 行增补列尾 token「；虚表槽证伪（R257）」＝无日期形沿 R248–254 token 风格＝
无合并〔audio 轮 99 窗已瘦身出格〕格 146→159≤160·段 ≤50·CR 守恒）＋probe/summary 两新件（等号形）＋本记录。

## 红线自查

零 War3.exe 启动/attach/运行期探针；零视觉判读/OCR/图像生成；零新 REA job；零 unicorn/
执行台；零 crates；盘面他窗在途件零触碰零卷入；共享档增量 BLOBFILE＋显式 --base；
提交走 sentinel --fix＋window_stage.py commit；不强推。
