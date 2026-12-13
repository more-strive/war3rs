# 任务记录：OVL-BUCKET-EV overlay 覆盖桶根因取证窗（2026-12-13）

## 目标

消费 CAM-CLASSARG-W（R295，58d4dacc）沿留移交前两件（用户报障「地面观感」链）：
①覆盖桶 16 泛滥根因＝origin 负偏移域绕回假设取证（w3e 装载链 origin 字段→覆盖域 origin 归一步骤）；②Blight 变体（桶 16 红@75%＝Blight 域色洗候选活证，E-0259/E-0278 域联动＝只登记域界不越证）。

## 号位

开工实读前沿 R295（CAM-CLASSARG-W 58d4dacc＝任务书快照读法）；班中 WSIM-EV25 f38046e8 先落库占 R296＝按「先落库保号、后到让号」让号实取 **R297**；台账/tr-battle blob 基点 f38046e8。MENU-W20（ade23a69）班中落库＝菜单台账域零涉。

## 证据 ID

- 主档（引用零重证）：**E-0298**（本窗落档档——事实②⑥⑦⑧＋四期 O/P/Q＋WRES-EV §1/§2＝覆盖网格 ctx+0x17c 域/wpm 位映射/折叠读写方/写方调用域负结果/gate asm/装载序字节钉）；E-0252（事实② 桶系统＋勘正1 纯色桶纹理＋勘正3 R6 候选证伪）；E-0249（事实E 子格网格初始化＋R6）；E-0300（增补四 P 量化式翻案＝X9/Y10=(origin+col×128)/128+256）；E-0278（blight 域：SetBlightLoc/Rect→FUN_6f472160/6f472530/tile 核 6f473180/刷写 6f473a70）；E-0259（战争迷雾全域）；E-0327（U3 刷写域）；E-0212（w3e 读序在库）。台账面：R290（ev30-a/b raw＝FUN_6f7178d0/6f7250b0/6f726960 伪码在库）、R294（实测 {16:229,376,15:10,496,skip:128}）、R295（ev31-c 双表钉值＋假设登记）。
- 本窗新增：e0298.md 增补节（§1 gate 定谳／§2 caller 普查／§3 根因定谳／§4 Blight 域界／§5 FUN_6f7251e0）＋双探针＋双摘要（零 REA job 零 raw）。

## 资源/REA 依赖

- 零桥通道：testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…0c3a 动前 certutil 核符）capstone 线性反汇编＋PE 直读＋E8/E9 census＋55 8B EC 回溯宿主解析。
- 语料：testdata/DotA v6.83d.w3x（sha256 f7bbaad8…140c）→war3map.w3e 116,568B 内存抽取（probe_e0130_mpq_effective.Arch 复用，资产不落盘）。
- 产品侧只读核：crates/war3/src/render/terrain_overlay/{mesh.rs,coverage_source.rs}＋terrain_normal.rs（quantize/CornerRecordLoad）＋terrain_blend.rs（桶判别）——零触碰。

## 定谳摘要

- ①**根因＝origin 负值绕回假设证伪（机制+值级双负）**：DotA origin=(-8192.0,-8192.0) 实测成立；量化 X9/Y10=col/row+192（(origin+32768)×0.0078125=192）值域 [192,320] 全正零负值零越界。真根因＝R294 rec0 源替换把 rec0 坐标量化窗（X9 bit8/X9 bit0/Y10 bit1）当覆盖平面折叠——cov bit7 三源 8 组合 7 组置位＝7/8=87.5% 泛滥比精确复现 R294 实测。引擎侧＝装载期 ctx+0x17c 全零（事实⑧）＋首建先于 ctx+0x824 置位→空桶组＝**「origin 归一步骤」在覆盖域不存在**（w3e 角点数据不入覆盖网格）。
- ②**Blight 域界**：blight 核带对覆盖写方零 E8/E9 直连；「桶16 红@75%=Blight 显示域」维持候选登记不越证；初始 blight 显示域未取证沿留。
- 勘误候选三件（归归属窗）：四期事实 O「gate=1=仅 plane0」→gate=param_4=−1 全四平面折叠（字节级）；WRES-EV §2「FUN_6f725150 消费面仍 plane0」措辞；R290「ctx+0x17c 角点数组（w3e 角面域装载）」两处精化。
- 新登记 FUN_6f7251e0＝桶→纹理启动器（双表按桶值第二消费）；FUN_6f74e120 caller 全谱 20 站 13 宿主（0x6f74d5..0x6f75e2 footprint 域族，业务名沿留）。

## 未决项（沿留移交 R298 起）

①修复面消费入口＝overlay 覆盖字节源回归引擎语义（装载期空/运行期戳记域；rec0 模板回退或改载裁决归消费窗）；②footprint 域族业务名＋ctx+0x1ac 脏区网格写方谱；③blight→显示链运行期（他机）＋初始 blight 显示域；④R293 队色 per-instance／R279 清单余项／R296 沿留原样接转。

## 实现范围

纯取证零 crates/；零 REA job（零桥＋语料直读）；零 War3.exe 启动/attach；零运行期探针；零视觉判读。账目＝docs/evidence/e0298.md（增补节纯 CRLF 追加零删除）＋evidence/parsers/{probe_e0298_ovl_bucket_engine.py,probe_e0298_ovl_bucket_corpus.py}＋evidence/summaries/{e0298-ovl-bucket-engine.txt,e0298-ovl-bucket-corpus.txt}＋docs/tracks/tr-battle.md（前沿行 R297 插入 BLOBFILE＋行级守卫）＋.zcode/plans/battle-parity-ledger.md（R297 节 HEAD blob 追加）＋本记录（LF）。EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰。

## 验证结果

- probe_e0298_ovl_bucket_engine.py 19 断言 ALL PASS；probe_e0298_ovl_bucket_corpus.py 13 断言 ALL PASS；摘要 --write/--check 双跑同哈希 engine=96f60e29faa976924bdb40cec9d49c7789f1da9d8224329a0864a9f9c7750d7a／corpus=9b6edc1318bffc5a9b811b9d5096be97de26a580dace1a35f2fe98221df468b4。
- 班中自检红五笔全属探针自身钉值/解析笔误（B2 期望串序反／pe_sections chars 偏移 36 误读 24／E2 capstone 渲染 eax*4 无空格／H3 值域 [192,320] 误钉 [192,319]／J1 组合数 7 误钉 8＝空组合不入桶16）——逐笔核自己钉值修正后全绿（自检红先例）。
- 行尾守恒：e0298.md 纯 CRLF（blob i/crlf 保形，numstat +53/-0）；台账/tr-battle blob 纯 LF 构造 BLOBFILE（tr-battle 前 6 行逐字节不变旧行原样移位、行数 115→116；ledger 尾锚校验 4642→4663 行 CR=0）。
- **全量未跑（多窗口令 2026-12-05；纯取证零 crates 故 cargo 门不适用）**。
- 构造/探索脚本留 .local/ovl-bucket-ev/ 不入仓。
