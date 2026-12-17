# BATTLE-THETA-EV 任务记录（battle 台账 R456，2026-12-17）

## 目标

续棒令第二刀（R454 落库 51ef8f70 核实后自任接续）：battle 台账末节 R455 沿留④＝**R346⑨b θ 精校**（明确归取证窗）＝双轴驱动施加段 θ 参数构造公式静态闭合。纯取证零码零 REA job（零桥 capstone PE 直读；SEH 装设体惯例零 uc 向量；θ 运行期真值采样维持 R346⑨b 他机）。

## 对账与取号

- fetch 后 HEAD=origin/main=f23e8e78（班中 audio 轮 77/render R144/menu R447/CAM-KEYSCROLL-W R455/MENU 订正多笔先落，均零触碰本窗面）＝台账真身末节现读 R455＝**取号 R456 零撞号**。
- 首查 R452 沿留②已被本窗 R454 消费；R455 沿留③ FUN_6f0d2370 全库零在档（更大新体·留下一轮）——取沿留④。
- 查库先行：R346⑥ 双轴驱动站序（e0213.md §⑥）＋CAM-EV4 sin/cos 桩身份勘正＋R346⑨b「运行期真值采样＝他机」均在档＝引用不重证；空洞＝施加段 θ 参数构造站字节级精校（「θ=axis」记法的 fmul/fstp/cvtps2pd 序未逐＝写码窗「axis=0 槽 delta 恒零」发现的引擎侧根源未定谳）。

## 定谳要点（详 docs/evidence/e0213.md 增补节）

1. **双槽体 extent**：Y 槽 FUN_6f347970 [0x6f347970,0x6f347ae0) 368B（sha 3b1a81a9…）；X 槽 FUN_6f343290 [0x6f343290,0x6f34340d) 381B（sha 7d20aaff…）。
2. **θ 参数序字节级定谳＝R346⑥「θ=axis/axis−偏置」记法成立（非勘误）**：sin/cos 参数＝axis 原值（Y）/axis−[0x6fb696f8] 朝向偏置（X·subss @0x6f34333c）经 cvtps2pd 转 double 于 xmm0 直接作弧度（msvc SSE2 约定·返回 cvtsd2ss）；±v＝符号核 ±1.0f（FUN_6f3469c0 0x1dB）×3000.0f（0x6f951ea8/0x6f951eac 双常量槽）×speed——fmul d8 4d 08＋fstp d9 5d 08 x87/SSE 混编站。
3. **axis 域裁定**：双槽体都创建 (cosθ,sinθ) 双分量 MovementModifier（FUN_6f03e6e0 五参）＝引擎 axis 是弧度角域不是 0..3 槽语义域；引擎 axis=0 产生 (±v, 0)＝「axis=0 槽 delta 恒零」根源＝sin(0)=0（cos 分量非零）；产品「轴语义分量显式承载」决策正当性字节级定谳（产品若直传槽号入引擎式公式将得 sin(0..3) 错值）。
4. 清槽臂对合（active==0→FUN_6f0467f0＋vt[+8]＋dec/vt[0] 析构＋清槽）。

## 消费契约

产品 camstate/key_scroll.rs 既有「轴语义分量显式承载」不需改动（决策已字节级定谳）；axis 弧度角装配源（键盘臂宿主体 axis 实参来源）若后续要做引擎式连续角对拍，先取证 R456 沿留①。

## 未决项

见 e0213 增补沿留：axis 弧度角装配源体级＝相机域窗按需；[0x6fb696f8] 写方＝R346⑨c 他机；θ 真值采样＝R346⑨b 他机；FUN_6f0d2370 体级＝R453/R455 沿留③前置原样；FUN_6f347210 边界钳制＝沿守原样。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰。新增件：evidence/parsers/probe_battle_theta_ev.py、evidence/summaries/battle-theta-ev.txt、.zcode/plans/battle-theta-ev-20261217.md（本件）。共享档增量（BLOBFILE 自 HEAD blob f23e8e78 纯 LF·显式 --base）：docs/evidence/e0213.md（增补·+11 行）、.zcode/plans/battle-parity-ledger.md（R456 节·+8 行）、docs/tracks/tr-battle.md（R456 前沿行置顶·+1 行）。工作件留 .local/battle-settleval-ev/（recon_theta/recon_iat/build_blobs3）不入仓。

## 验证结果（实际输出）

- 探针：`python -I evidence/parsers/probe_battle_theta_ev.py` → **TOTAL 26 checks: 26 PASS / 0 FAIL**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `177dbbcf06e3d415fc9a2b878f02f83dc576191fad75161193c9b852de118425`。
- 自检红一轮 1 笔自身站址笔误（0x6f3479bf→0x6f3479c1）机器读数为准，钉值零改动。
- cargo 面不适用（纯取证零 crates）；全量未跑（多窗口令）。
- 行尾守恒：三共享档 BLOBFILE 纯 LF 增量（+11/+8/+1），UTF-8 合法＋尾字节完整，显式 --base，提交前重 fetch。
