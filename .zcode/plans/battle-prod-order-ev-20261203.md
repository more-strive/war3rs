# PROD-ORDER-EV 纯取证窗任务记录（对局线 · E-0256 增补八／E-0310 增补四 · battle R75）

- **日期**：2026-12-03
- **轨道**：TR-BATTLE（对局线 · 生产完成站 + 订单取值器 + 技能残余 native）
- **性质**：纯取证窗（**零 `crates/` 修改、零 REA job、零 `War3.exe` 启动/attach**；全程零桥 PE32 + Capstone + `evidence/parsers/uc_emu32.py` 真字节执行台）
- **轮号顺延**：开工时台账末轮为 R71，本窗初记 **R72**；提交前经 `git log` 复核，R72／R73／R74 已分别被 AI2-EV（`ac887e31`）、HIT-EV（`619cbe9e`）、E0318-D（`996a577b`）占用，故按共享文档纪律顺延为 **R75**（正文两档增补节、两探针文档串、两摘要首行已同步改名，探针逻辑零改动）。
- **开工基线**：`HEAD = 7271d848`（菜单/局域网刀，第 97 轮）；工作树内并行窗在途改动 `docs/evidence/e0213.md`、`docs/evidence/e0325.md` 与 `.zcode/plans/lan-ingame-ev-20261203.md`、`.zcode/plans/ui-audio-render-tail-ev-20261203.md`、`probe_e0318_deep_static.py`、`probe_e0325_w3gs_ingame_static.py`、`e0325-w3gs-ingame-static.txt` **零触碰**
- **目标二进制核验**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（一致）
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（一致）

## 证据 ID 与资源/REA 依赖

- **不占新 E-ID**（任务书硬约束），只做**增补**：
  - `docs/evidence/e0256.md`：生产机械静态链 → **增补八（生产真完成站与 `0xd01c4` 到期回调全链）**
  - `docs/evidence/e0310.md`：订单下发与非攻击技能 → **增补四（剩余 11 名 native + 技能残余 5 名）**
- **查库复用**：E-0256（队列结构 `+0x94/98/9c`、7 槽 `+0xa4..0xbc`、第二队列 `+0x11c..0x134`、`vt+0x32c` 三槽体定谳、增补五/六/七）、E-0310（S1–S6 落码面、U-S1/S2/S4/S6 闭合、U-S7..16）、E-0250（`0x6f115060` 节流门）、E-0211（native 注册表 1291 名与 VA）。
- **REA 依赖**：零 REA job；全部采用零桥 Capstone + `evidence/parsers/uc_emu32.py`（Unicorn 2.1.4，`.local/pylib` 后备）。

## 目标与完成面（Q1–Q3 → 契约 PO1–PO3）

1. **Q1｜E-0256 未决③：生产真完成站**。已知 `vt+0x32c` 是队首推进前置校验槽（Queue 恒 `0x2100001`／BuildQueue 恒 `0`／Research `8·9·0xdd` 校验），**不是完成动作体**。本窗从其上层反查：`CAbilityQueue::OnEvent (0x6f4075b0)` 的 `0xd01c4` 臂 → `0x6f3f0360` 完成站 → 训练族 `0x6f66ec30` 分支（`0x6f650cb0` 产出单位 / `0x6f65a140` 人口）与建造族 `0x6f6ace60` 分支（`0x6f65ef60`）；再沿 `0x6f415410` 重启计时器 + `0x6f4193c0` 排程下一格闭合循环。五类落点：**产出单位 / 完成建筑 / 升级生效 / 退还占位 / 派发 `TRAIN_FINISH`·`CONSTRUCT_FINISH`·`RESEARCH_FINISH` 事件**。
2. **Q2｜matrix §3.3 剩余 11 名清零**。订单取值器 6 名（`GetOrderPointLoc/X/Y`、`GetOrderTarget`、`GetOrderTargetUnit`、`GetOrderedUnit`）＋技能残余 5 名（`AbilityId`、`AbilityId2String`、`GetLearnedSkill`、`GetLearnedSkillLevel`、`UnitModifySkillPoints`），逐一钉入口 VA、参数/事件码门控、状态读写偏移与返回值。
3. **Q3｜E-0310 增补三沿留两未决**。`U-S15`＝`CAbilityMove` 对 `0xd0174` 目标实时位移的每帧寻路重算周期（与 E-0250 `0x6f115060` 节流门对接）；`U-S16`＝Spell Shield（`'ANss'`/`'AMim'`）在 `0x6f46e2a0` 内的冷却消耗与多护盾优先级。

## 实现范围

纯取证窗，**零 `crates/` 修改**；仅产出两个探针、两份摘要、`e0256.md`/`e0310.md` 增补节与可落码契约，并同步共享文档索引。

## 未决项（本窗后仍留）

- `U-PO1`：`0x80247`（训练完成事件）与 `0x80248`/建造族 `CONSTRUCT_FINISH` 的**广播消费者**（`0x6f65d6e0` 之后的 world 侧接收面）。
- `U-PO2`：`+0xc0` 内嵌 0x55 字节计时器容器（`0x6f3ca7e0` 初始化）的完整字段语义与 `+0xc4`/`+0xc8` 掩码的 `-1` 语义边界。
- `U-PO3`：`CAbilityResearch` 的升级落在 `0x6f3dcb10` 返回 8/9 的分支之外的**真生效体**（本窗只钉校验侧）。

## 验证结果

- **静态探针** `evidence/parsers/probe_e0256_e0310_prod_order_static.py`：**158/158 PASS**（`TOTAL STATIC CHECKS: 158/158 PASS`），双跑摘要一致
  - 探针 sha256 `af852684f41fc6cad82c0bc2ea39c89828be97d5e92578f43cfbd482202fb4e2`
  - 摘要 `evidence/summaries/e0256-e0310-prod-order-static.txt` sha256 `d52223e239c44f5945c60673ace2fdd5fc2867b6368edc041a11c3d177a1dafa`
- **真字节探针** `evidence/parsers/probe_e0256_e0310_prod_order_emu.py`：**78 向量 / 83 断言，PASS 83 FAIL 0**，双跑摘要一致
  - 探针 sha256 `2470f95a8b4045137d9a852612eb896342bdddce4cd3dc1b44869191dea63aab`
  - 摘要 `evidence/summaries/e0256-e0310-prod-order-emu.txt` sha256 `415b0e458bfb1e5f24463c0958bdf05d8a25c4d9dcc03ae266ea2b17b2a1e746`
- **轮号顺延**：初记 R72 → 提交前复核后顺延 **R75**（两探针文档串与摘要首行已同步改名，故上列四哈希为本轮最终值；逻辑断言零改动）。
- **`cargo test --workspace --test evidence_index_format`**：**5/5 PASS**（`表结构_连续无空行且行数与索引头计数一致`／`行序_id升序且唯一`／`列内容_标题56状态枚举日期规范`／`列内容_开发增补单段上限`／`链接_格式与详情档在档`）。
- **零 `crates/` 修改**：`git status` 中 `crates/` 零改动；他窗在途文件（`e0213.md`、`e0325.md`、`lan-ingame-ev`、`ui-audio-render-tail`、`probe_e0318_deep_static.py`、`probe_e0325_w3gs_ingame_static.py`、`e0325-w3gs-ingame-static.txt`）零触碰。
