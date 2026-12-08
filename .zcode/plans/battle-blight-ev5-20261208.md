# BLIGHT-EV5 纯取证窗任务记录（2026-12-08，对局线）

## 目标

E-0278 消费注记六（BLIGHT-W4，R176，提交 1baae3dd）沿留清账＝BLIGHT-EV5：

1. ①深 callee 十件体级定谳（在档三件引不重取：FUN_6f17a710＝E-0257 增补七
   HASHKEY_4CC::Hash、FUN_6f044150＝e0250 掩码对迭代原语、FUN_6f1c3330＝e0213/e0165
   槽记录访问器；真缺体级＝FUN_6f46bca0 工厂／FUN_6f037350 句柄解析／q 域
   FUN_6f102450·FUN_6f03a760·FUN_6f03a170（查库后判在档＝e0211 增补Z＋Z-2 闭合条，
   引＋复钉）／FUN_6f0f2f00·0x6f0f2f20·0x6f0f2f30 包装 callee 三件（真缺）／
   FUN_6f0307e0 处理器（查库后判在档＝e0239 未决②闭合＋e0211-boolexpr S6，引＋复钉）／
   FUN_6f039860 观察格（查库后判在档＝e0209 L438＋e0211 L380 翻案条，引＋复钉）／
   FUN_6f7203e0 T 原语（查库后判在档＝e0250 L660，引＋复钉））；
2. ②键三件 SLK/数据面语义名（'Babr'/'Ablr'/'Acrg'，E-0130 覆盖序 MPQ→SLK/TXT 检索）；
3. ③bit15 渲染消费深体 FUN_6f770710（真缺）。

## 证据 ID 与依赖

- 主域：docs/evidence/e0278.md（增补 BLIGHT-EV4 R173＋消费注记六 BLIGHT-W4 R176）；
- 摘要：evidence/summaries/blight-ev4-static.txt（sha256 f2a206c4…400）＋blight-ev3/ev2 摘要；
- 查库引（不重取）：e0257 增补七（FUN_6f17a710 体级＋LUT 0x6f964420）、e0250 L471/L678/
  L660（FUN_6f044150 walker／FUN_6f7203e0 T(n) 位构造）、e0213 L95＋e0165 L41
  （FUN_6f1c3330 槽数组访问器＋switch [rec+0x25c]&0xffffffbf）、e0209 L438＋e0211 L380
  （FUN_6f039860 四条格读原语／FUN_6f037350=句柄表查找体 [0x6fbe40a8] 双表＋tag 校验）、
  e0211 L1294（C16 闭合＝FUN_6f03a760/FUN_6f03a170/根惰建/自由链 emu 三跑）、
  e0239 L65/L66＋e0211-boolexpr-static S6（FUN_6f0307e0 kind1/2 两臂＋11 项子序列）、
  e0239 L82（FUN_6f102450 十六分支全表 raw-f）、e0259 L224（FUN_6f770710 链锚）；
- 配方先例：probe_e0278_blight_ev4_static.py（体级提取）＋probe_e0250e_bodies.py（边界规则）
  ＋probe_e0130_mpq_effective.py（E-0130 覆盖序 Arch）＋probe_e279_unit_slk.py（SLK 读法）；
- 新取证件（本窗产出）：probe/summary blight-ev5-*。

## 未决项

- 无（任务面全部定谳；沿留不追项已登记＝FUN_6f0f2e50 深体／FUN_6f0529d0 深体／
  FUN_6f02f0e0 深体／FUN_6f1c3330 后继 switch 体归属／'Ablr'·'Acrg' 语义名只在引擎侧）。

## 实现范围

纯取证：零 crates/ 触碰、零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID、
零行为代码。产出＝e0278.md 增补（BLIGHT-EV5）节＋落码契约 C-B24..C-B29（交纯消费写码窗）
＋EVIDENCE 行 token＋TRACKS 段＋台账 R180 节＋任务记录（本件）。

## 验证结果

- probe_e0278_blight_ev5_static.py 27/27 PASS（首跑 24/27 三 FAIL 当轮自纠如实＝capstone
  op_str 含「eax, 」前缀/十六分支提取漏 esi 二三连比 alt 形改分支窗收集）；摘要
  evidence/summaries/blight-ev5-static.txt（41,722 B）双跑同哈希 --check SAME×2。
- probe_e0278_blight_ev5_slk.py 8/8 PASS（首跑三轮自纠如实＝KEY_NAMES str 误 .decode()/
  SLK 同 row 后续 cell 省略 Y 补当前行状态/hits dict 误 append/TXT 命中行缺 Bufftip 上下文
  改命中行＋后文 6 行）；摘要 evidence/summaries/blight-ev5-slk.txt（11,668 B）双跑同哈希
  --check SAME×2。
- evidence_index_format：主目录实跑（blob 落盘后，基 HEAD=ffdf0751）＝5 passed 0 failed，
  EXIT=0（.local/ev5-eif-test.log；token 段 49 字≤50 机械锁）。
- 账目四件 BLOBFILE 自 HEAD=ffdf0751 字节构造（锚唯一预验＋CR 守恒 EVIDENCE/TRACKS 0=0、
  台账/e0278 纯 LF 0=0）＋物化到工作树后定向套件实跑。
- 号位史＝开工（HEAD=1baae3dd 末节 R176）初认 R177；班中 TIMER-EV3（6233232e）/HUD-EV8/
  Q8B-EV4（cd425e6c＋ffdf0751 号勘正）相继先落保号 R177/R178/R179，本窗 blob 构造前重读
  HEAD=ffdf0751 末节=179 核定让号实取 R180。
- 聚焦口径，全量未跑（多窗口令 2026-12-05；纯取证零 crates/ 无验证门）。

