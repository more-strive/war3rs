# battle-unit-anim-ev3-20261206（UANIM-EV3 纯取证窗·对局台账 R118）

## 目标

给「单位动画接线」写码窗补证据前置（任务书 Q1–Q7）：出生→站立触发面、一次性登记再武装、UnitSide 字段写方、生命周期消息发送面、泵前置门与回调体、K4 读法裁定、有序表插入与环容量。零 REA job、零 War3.exe 启动/attach、零 crates/ 触碰、零新 E-ID（E-0336/0247/0333 增补）。

## 证据 ID 与依赖

- 消费在库：E-0336（①–⑩＋消费注记）、E-0332（④⑤⑥⑨）、E-0265（②）、E-0247（事实面/增补三）、E-0264（⑦⑤）、e0333 增补（'lga+' 池双表）、UANIM-3 任务记录（接线点登记/K4–K7/T7–T8/附录向量）。
- 新取证＝三档文末增补：`e0336.md「增补（UANIM-EV3）」`（正文全量）、`e0247.md「增补四（UANIM-EV3）」`（死亡转移域）、`e0333.md「增补五（UANIM-EV3 指针）」`（'lga+' 状态域写核指针）。

## 资源/REA 依赖

零桥 capstone 5.x（survey1–17 脚本在 `.local/uanim-ev3-20261206/`，未入仓）＋uc_emu32（Game.dll 单镜像；开工 `--selftest` 10/10）。目标 Game.dll sha256 `e04d1716…0c3a`（开工核验一致）。

## 逐问结论（详见 e0336.md 增补节）

- **Q1（最优先）**：出生→站立＝建单位体 FUN_6f65a140 无条件调 vt+0x1ac（FUN_6f66c930 单位初始化体）→尾段 FUN_6f66b7b0(记录, birth=1, ubersplat=1)。任务书链式前提勘正：vt+0x13c＝FUN_671fc0（[unit+0x5c] 死亡位取值器），FUN_6f6a6050＝复生体（恰 2 直调方：DestructableRestoreLife native、FUN_6f3dbe50←FUN_6f407770 case 0xD01DA）。复生两路 arg1 极性 emu R1/R2 钉。
- **Q2**：再武装＝三宿主再进入：vt+0x1ac 五站（建单位/读档重建/选择域重显×2/观察链广播/镜像 re-init）；FUN_6f653220 订单体 12 E8 方点名；vt+0x40 disp8 19 站对象归属未定谳（运行期）。
- **Q3**：+0x2f8/0x2fc/0x1fc/0x280bit4＝FUN_6f66c930 自 init 块；bit5 swim 写方恰 3 体 6 站；'lga+' 状态域写核＝FUN_6f03ed40→[记录+0x94]+0x3c 高字节；+0xc0/0xc4 速率域写方＝负结论双通道（沿留运行期）；+0x1ec/+0x300 写方未定谳（同偏移他类域干扰）沿留。
- **Q4**：FUN_6f65ab50 全树＋FUN_6f6747f0 投递原语＋FUN_6f5c8a80/65c480 时机＋24 处理器映射（u8 选择子表×跳转表）——正文在 e0247.md 增补四；emu D1–D3 三向量。
- **Q5**：FUN_6f139ae0＝可见性剔除测试体（泵前置门真身）；FUN_6f67f510＝36B 态快照拷贝；FUN_6f67f540＝12B 载荷构建；FUN_6f185a40/50＝精灵 vt+0x44/+0x48 跳板（基表槽＝ret4 空桩/恒等矩阵桩）。
- **Q6（K4）**：真字节裁定成立——第三参＝(精灵旗 0x4000000 ∨ 记录旗 0x800)?8:0 且入口清精灵旗 0x4000000（站 0x6f183a5d/a62/ad1/ad9/b37–3f）；记录旗 &=~0xac0 保 0x100。R100 读法两处不符（产品修法见 e0336.md（三））。
- **Q7**：有序表插入＝旗 bit0 ∨ 回调≠0（T8 定谳）＋按浮点降序插入（FUN_6f18ee20）；环容量增长支未定位，沿留。

## 未决项（沿留）

'lga+' 记录 +0xc0/+0xc4 写方（运行期）；[unit+0x1ec]/[+0x300] 单位域写方；vt+0x40 disp8 站对象归属；环容量增长支；FUN_6f57f7e0 订单表项语义；训练完成/units.doo 放置是否经 FUN_6f65a140（30 方逐一归属）＝下一取证余项（主链已闭：凡经者必触发出生→站立）。

## 实现范围

零行为码。落盘件：探针 `evidence/parsers/probe_e0336c_unitanim_ev3_{static,emu}.py`、摘要 `evidence/summaries/e0336c-unitanim-ev3-{static,emu}.txt`、三档增补、EVIDENCE 三行 token、TRACKS 三句、台账 R118、本记录。

## 验证结果

- 探针：static **31/31**（sha256 `cc9240f29b68…`）、emu **9/9**（sha256 `f21ae9eeff37…`）；`--write` 双跑同哈希、`--check` 逐字节一致（两件）。
- `evidence_index_format`：隔离树（git archive HEAD＋本窗 blob/新件叠置、独立 CARGO_TARGET_DIR、testdata 直用）实跑值见「收班」节回填；全量未跑（多窗口令 2026-12-05）。
- 静态普查留痕：vt+0x13c 直呼 78 站/66 函数；FUN_6f66b7b0 恰 4 E8 方；FUN_6f6a6050 恰 2；FUN_6f65ab50 恰 2；三槽体 E8/push 全零；swim bit5 恰 3 体 6 站；0xD01DA 四站。

（收班节由收班笔回填 evidence_index_format 实际值与提交号。）
