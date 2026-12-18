# RENDER-SDBHOST2-EV 任务记录（render worldrender 台账 R201·2026-12-18·RENDER-SDBHOST-EV 会话第 1 次续棒）

## 目标

消费 worldrender 台账 R199 节（本会话上棒）沿留移交顺延第一未闭件＝沿留②「本刀新增按需」
七体 own-body 全转录：

- FUN_6f6ca970（56B·vt slot5 取键串 getter·cb7e0 值①核）
- FUN_6f6ca8d0（68B·vt slot5 取串 getter·cb7e0 值②核）
- FUN_6f6e7fa0（107B·EffectID/Base/Mod/Code 四名分类器·伴生新钉）
- FUN_6f6cabe0（77B·行 4CC id getter·e0340/e0281 既档 extent 体级闭合）
- FUN_6f6cf0b0（50B·单元格读 wrapper）
- FUN_6f6d16c0（86B·「目录\文件.blp」路径拼装 getter）
- FUN_6f6d1c20（50B·out-ptr 装载 wrapper）
- FUN_6f6d0cd0（93B·读出包装 wrapper·R199 真宿主件体级闭合）

纯取证零码。零桥 capstone＋PE 直读；零 REA job、零 War3.exe 启动/attach、零运行期探针、
零视觉判读、零 unicorn/执行台、零 crates/ 触碰。

## 对账与号位

- 续棒令面路由现读：R199 沿留①「A 族界外三件」已被 R200（RENDER-SDB2B-EV·2b07972d）消费
  闭合＝引用即闭；R199 沿留③分配族活例宿主归属＝域窗承原样不自取；顺延取②＝本棒面。
- 开工 fetch：HEAD=2b07972d（台账末节现读 R200 零占＝取 R201）；提交前重 fetch 撞号核
  （SDB2B 续棒二在飞 R200 沿留面·与本棒七址零重叠＝零交集自核过）。

## 证据 ID 与依赖（查库先行零重证）

R199 增补六十五（caa50/cab20/cb7e0 own-body·七站谱·0x6f6d0cd0 extent/站语境）；R200 增补
六十六（vt slot5 分发体形）；e0229（FUN_6f17bff0 'I'/'F' 单元格核）；e0340（FUN_6f17c1f0
out-ptr 核·FUN_6f6cbb20 绑定表）；e0281（FUN_6f6cac30/FUN_6f6f1c80 extent·cookie 形）；
增补五十五（FUN_6f6c8d20 4CC→LE 键 own-body）；e0300（FUN_6f17c1a0 列值取/FUN_6f6c85e0
释放/band2 组合路径域）；e0321（FUN_6f7002c0 WESTRING 展开体）；e0213/e0252（0x6f120634=
Storm!501）；e0252（'.blp'）；contract2-bands（'%s\%s%s'）；E-0134（EffectID 列名族）；
E-0239（FUN_6f719180 惰建体名级）。
源数据：Game.dll sha256 e04d1716…0c3a（动前实跑一致）。

## 定谳摘要（全文见 e0300.md 增补六十七）

1. getter 对（kind 0x11 cap5→4CC LE 键／kind 0x12 cap 0x400→四名分类·均 vt slot5 间接虚调）
   ＝cb7e0「双值行查找备忘录」值供给核全形闭合（唯一 caller 各恰 1 站＝cb7e0 两值站）。
2. FUN_6f6e7fa0 四名分类器＝Storm!509 四连比对 {EffectID:0, Base:1, Mod:2, Code:3}·第四臂
   neg/sbb/and −4/add 3＝命中 3/miss −1；caller 恰 2（ca8d0＋邻体第三 getter 姊妹体 68B 沿留）。
3. FUN_6f6cabe0＝cab20 定位→17c1a0([this+0x11c]) 列值→4CC LE 键返 dword（值空返 0）；
   caller E8 恰 23 站·宿主全归属 17 体（FUN_6f6cbb20 两站 naive cc 回扫失效＝线性可达补钉
   第二例；FUN_6f6cac30/FUN_6f6f1c80 e0281 既档 extent 复钉；新宿主四件零在档新登记）。
4. wrapper 四件：cf0b0（→17bff0 单元格核）／d16c0（两列值＋"%s\%s%s"＋'.blp' 拼路径）／
   d1c20（→17c1f0 out-ptr 核·返目标）／d0cd0（列值→Storm!501 拷贝＋WESTRING 展开→setne 命中旗）
   ——各恰 2 caller 宿主双归属。
5. 勘正一笔：band2-nines「行构造 FUN_6f7190b0（733B）」真界机器读＝[0x6f7190b0,0x6f719179)
   201B（历史节不回改·勘正候选归其归属窗）；新宿主 FUN_6f719180 171B 行构造姊妹体（E-0239
   域既档名级·单例 0x6fbeded0·本刀 extent＋站语境首钉）。

## 未决项（沿留移交 R202 起）

- caller 宿主 own-body 按需（六件 extent 已钉＋cabe0 谱内十二件＋第三 getter 姊妹体 68B＋
  FUN_6f6e7fa0 消费拓扑）；R200 沿留①–④（SDB2B 续棒二在飞不自取）；cb7e0 死码候选运行期
  判别（运行期他机）。
- 无可写刀挂面：七体为 DB 查名/取值内部管件（延续上棒裁定），如实注明。

## 实现范围（登记面）

- docs/evidence/e0300.md 增补六十七节（纯 CRLF 尾追加·BLOBFILE 自 HEAD blob 构造·CR
  4483→4503·尾终止符断言内置·显式 --base）
- 台账 .zcode/plans/worldrender-parity-ledger.md R201 节（blob 纯 LF 追加）
- docs/tracks/tr-render.md 前沿行第 201 轮置顶·第 200 轮降前序（动态锚 1:1 前插）
- evidence/parsers/probe_render_sdbhost2_ev.py＋evidence/summaries/render-sdbhost2-ev.txt 两新件
- 本任务记录新件；crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件
  （SDB2B 续棒二在途稿）零触碰。

## 验证结果

- 探针 33/33 PASS（S0＋S1 七 extent＋D1/D2 getter 对＋D3 分类器＋D4 cabe0·23 站谱＋D5–D8
  wrapper 四件）。
- --write 双跑＋--check 复跑同哈希：sha256
  35a0d6166e46c23847e27151d98fd784e26743bb8f6496bf0f118358315e8132（摘要 21288B 纯 LF）。
- SEQ 八段 228 条 capstone 机器解码（零手抄）；关键站钉值 82 笔断言。
- 自检红四笔全自身钉值缺陷修正（push 0x11 站址偏 2／ret·sbb 站址偏 1〔sbb 实址 0x6f6e8002〕／
  唯一宿主数 17 非 19／cf0b0 条数 23 非 21）。
- 同域回归 sdbhost/sdb2/sdb2b/sdbtail/sifld/sifld2/sifld3 七支 --check 全 SAME＝零污染。
- cargo 门不适用（纯取证零码·索引 token 零触碰）；**全量未跑〔多窗口令〕**。
