# 任务记录：A1-EV 纯取证窗（E-0257 增补七 ＋ E-0258 增补一｜battle R67｜攻击域沿留①..⑥闭合＋UD 侍僧采集链与未决①–⑦全链静态＋uc_emu32 真字节对拍）

## 1. 任务目标与范围

- **窗口性质**：TR-BATTLE 纯取证窗（`A1-EV`，零 `crates/` 行为码修改、零新 E-ID、零 REA job、零 War3.exe 启动/attach）。
- **编号与轮号**：不新领 E-ID，直接增补至 `docs/evidence/e0257.md`（增补七）与 `docs/evidence/e0258.md`（增补一）；对局台账原拟 `R66`，提交前 `git fetch` 复核并行窗 `C2-W`（`58905b1c`）已占 `R66`，顺延为 **`R67`**（零撞轮）。
- **开工基线**：
  - `HEAD == origin/main` = `ed025d1b0fb57c2ae8be987caeccc246a16f57d7`（`B10-EV` R65 已落库）。
  - `War3.exe` SHA-256 = `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（核对一致）。
  - `Game.dll` SHA-256 = `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（核对一致）。
  - 共享 index 哨兵：`python -I scripts/window_stage.py sentinel --fix` → `SENTINEL: clean (index == HEAD tree)`。
- **并行避让清单**（严禁触碰）：`crates/`、`e0213.md`、`e0323.md`、`e0329.md`、`e0235.md`、`e0300.md`、`e0326.md`、`menu-parity-ledger.md`、`worldrender-parity-ledger.md`。
- **取证范围（两面 Q1–Q2）**：
  - **Q1｜攻击域 E-0257 增补七（闭合增补六沿留①..⑥与勘正候选）**：
    1. `FUN_6f327020`/`FUN_6f322c30` 查表核体级 asm 与 `FUN_6f17a710` 哈希核、`DAT_6fbe6130`/`0x6fbe6158` 表基身份；
    2. 终裁 `byte33` 极性（增补六勘正候选）与 `FUN_6f6bd110` 弹道发射编排体完整体级 asm；
    3. 追查四宿主上层函数级 resolve、`FUN_6f02a380` 键名/体、`Execute` 臂装配后域覆写、`0x6fbe4238` 单例位号语义与 `'lga+'` (`0x2b61676c`) 对象域语义；
    4. `uc_emu32` 真字节对拍 ≥ 30 组攻击域向量。
  - **Q2｜资源采集域 E-0258 增补一（UD 侍僧采集链＋未决①–⑦）**：
    1. 静态全尸解析 UD 侍僧采集（`CAbilityAcolyteHarvest` / `'Aaha'` / 闹鬼金矿 `CAbilityBlightedGoldMine` / `'Abgm'` 5 槽占用、周期入账、无需往返、打断/矿尽/主矿摧毁分支）；
    2. 逐条闭合 `e0258.md` 未决①–⑦（UD 侍僧链、`0xf` 白名单与 `unit+0xac`、`FUN_6f675070(5)` 与 `self[8]&0x40000000`、`'Agld'`/`'Agmb'` 类归属、树实体与 doo 放置域对接、`FUN_6f668e40()` 返 3 映射、载金/载木上限 `+0x194/+0x198` 赋值与升级加成站点，并覆盖人/兽/暗夜采集差异与金矿占用/耗尽/换矿行为）；
    3. `uc_emu32` 真字节对拍 ≥ 30 组采集域向量；
    4. 交付清晰可落码契约（交后续消费写码窗）。

## 2. 既有证据依赖与查库边界（引用不重证）

- `E-0257`（含增补一..六、消费注记八）、`E-0258`（含 2026-11-18 勘误与消费刀）、`E-0256`（经济 `db10`/`db50`/`db90`）、`E-0229`/`E-0241`（SLK/doo 放置域）、`E-0197`/`E-0215`/`E-0319`（`'+agl'`/`0x2b61676c` agile 类层级标记）。
- REA 依赖：零 REA job；全程零桥 Capstone 静态反汇编与 `evidence/parsers/uc_emu32.py` 真字节执行对拍。

## 3. 计划产物与文件面

- `evidence/parsers/probe_e0257_e0258_attack_gather_static.py`
- `evidence/parsers/probe_e0257_e0258_attack_gather_emu.py`
- `evidence/summaries/e0257-e0258-attack-gather-static.txt`
- `evidence/summaries/e0257-e0258-attack-gather-emu.txt`
- `docs/evidence/e0257.md`（增补七 + 落码契约）
- `docs/evidence/e0258.md`（增补一 + 落码契约）
- 共享文档增量：`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/battle-parity-ledger.md`

## 4. 进展与未决项

- **已完成（Q1–Q2 全链静态＋`uc_emu32` 真字节闭环）**：
  - **Q1（`E-0257` 增补七）**：闭合增补六沿留①④⑤⑥并落地四处勘正（①`FUN_6f327020`/`6f322c30` 为 `UnitUIDef` 128 槽/`AbilityUIDef` 32 槽 4CC 哈希缓存，裸 `RET 0` 且 `EDX` 未用；②`byte[+0x33]` 极性终裁 `'A'..='Z'→0x400000 TARGET_HERO` 其余 `→0x800000 TARGET_NONHERO`；③`0x6f654a10`/`0x6f654a30` 经 `0x6f654a25: int3` 分离，四宿主 29 处调用全函数级 resolve；④`[0x6fbe4238]=CGameState`，`FUN_6f1c4fe0(+0x38)=ALLIANCE_PASSIVE`、`FUN_6f1ccfd0(+0x78)=ALLIANCE_SHARED_SPELLS`），补齐 `FUN_6f6bd110` 260 指令体级与 `'+agl'`、`FUN_6f02a380` 键名及 `Execute` 八臂 `0x6f47efd0`/`f220`；交付落码契约 **A7-1..A7-3**。
  - **Q2（`E-0258` 增补一）**：12 类 RTTI 谱系全钉；UD 侍僧 `'Aaha'`／闹鬼金矿 `'Abgm'` 5 槽环、速率缩放 `base/ratio`、周期 `0xd01c4` 直调 `0x6f23db10` 入账不返城、`'Buns'` 反召唤驱逐与耗尽自毁、`OnMineDeath` 同步杀矿/恢复原矿全闭；暗夜小精灵 `'Awha'`／缠绕金矿 `'Aegm'` 全闭；逐条闭合 `e0258.md` 未决①–⑦（含 `0xf=PLAYER_NEUTRAL_PASSIVE`、`0x6f3edc40` 后摇锁 bit30、`'Agmb'`=矿基类勘正、`CDestructable` 树对接、`FUN_6f668e40` 四种族表、SLK `DataC/DataB` 与 `'rlum'` 升级 `0x6f698dd0`/`f90 → vt+0x33c/338` 非零门控、`GoldMine::TakeGold 0x6f5c8d80` 钳位爆矿）；交付落码契约 **H1..H4**。
- **残余非阻塞项**：
  - `E-0257`：152 处 `[+0x248]/[+0x24c]` 候选写站全表噪声去噪（不阻塞现有攻击主链与 12 站已核 CUnit 写站）；`0xa9/0xaa` 命名标签。
  - `E-0258`：低金矿/矿尽告警的 UI 音频与小地图视觉表现接线（随 UI/音频窗对接）。

## 5. 验证结果

- **静态探针（双跑同哈希）**：`python -I evidence/parsers/probe_e0257_e0258_attack_gather_static.py --write && --check` → **`PASS=40 FAIL=0`**；`evidence/summaries/e0257-e0258-attack-gather-static.txt`（6,426 B）`sha256=ef9817c0b3cfd563a8944404ce8bf5010039b1baed9f93ddd3e22d9a832fd4b6`。
- **真字节探针（双跑同哈希）**：`python -I evidence/parsers/probe_e0257_e0258_attack_gather_emu.py --write && --check` → **`PASS=83 FAIL=0`**（`ID=1 + Q1=36 + Q2=46 = 82` 组真字节向量）；`evidence/summaries/e0257-e0258-attack-gather-emu.txt`（4,706 B）`sha256=d9f6789bb5198eaf16261ed2c6ae6ba87e20ca5d7d10d1e8b5c9f54409efcd8c`。
- **索引格式守卫**：`cargo test --workspace --test evidence_index_format` → **5 passed / 0 failed**（`表结构`、`列内容_标题56状态枚举日期规范`、`行序_id升序且唯一`、`列内容_开发增补单段上限`、`链接_格式与详情档在档` 全绿）。
- **纪律核查**：零 `crates/` 行为码触碰、零 REA job、零新 E-ID、零 War3.exe 启动/attach、并行窗文件零覆盖。
