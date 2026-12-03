# S3-EV 纯取证窗任务记录（E-0310 增补三：U-S1 超距追击＋U-S2 引导波次＋U-S4 高频派生代表簇与 `vt+0x394` 勘正＋`UnitResetCooldown` 余时与 `OrderId2String` 串 id 承载）

- **目标**：在不新领 E-ID、零 `crates/` 改动、零 REA job、零 `War3.exe` 启动/attach 的纯取证窗纪律下，以零桥 Capstone 静态反汇编＋`uc_emu32` 真字节执行台全面闭合 `docs/evidence/e0310.md` 消费注记一遗留的四大深层未决（U-S1 / U-S2 / U-S4 / U-S6＋`OrderId2String`）。
- **证据 ID**：`E-0310` 增补三（`docs/evidence/e0310.md`；不新领 E-ID；顺延 B10-EV 增补二，未改动 B10-EV 正文）。
- **日期 / 基线 / 轮号**：2026-12-03；开工基 `8e18e182`（R68），提交前同步最新 `HEAD == origin/main == 1d377623`（R69 D2-W），本窗顺延 **battle R70**。
- **资源 / 二进制依赖（只读盘面，零 REA job）**：
  - `War3.exe`：`514,536 B`，sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `Game.dll`：`13,187,048 B`，sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  - 引用不重证：`docs/evidence/e0310.md` Q1–Q5＋增补二（U-S3 已闭于 `ed025d1b`）、E-0250（运动链）、E-0240（承伤管线）、E-0257（弹道/攻击）。
- **并行避让**：严守零触碰 `crates/`、`docs/evidence/e0213.md`、`docs/evidence/e0324.md`、`docs/evidence/e0330.md`、`docs/evidence/e0169.md`、`docs/evidence/e0279.md`、`docs/evidence/e0294.md`、`menu-parity-ledger.md`、`worldrender-parity-ledger.md`。
- **交付产物与契约**：
  - `evidence/parsers/probe_e0310_us1_us2_us4_static.py` → `evidence/summaries/e0310-us1-us2-us4-static.txt`（**81/81 PASS**，双跑同 `sha256=70483d086f727c986f5c9a10790752c53bbe834f46206da2587d53a933a5977c`）
  - `evidence/parsers/probe_e0310_us1_us2_us4_emu.py` → `evidence/summaries/e0310-us1-us2-us4-emu.txt`（**51/51 PASS**，双跑同 `sha256=ea271473ff6559916daaeca00f1309cafc8e798f89c579828cb35c8b5fc51932`）
  - 增量更新：`docs/evidence/e0310.md`（增补三，交付可落码契约 **S10–S13** ＋ `vt+0x394` 勘正）、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/battle-parity-ledger.md`（R70）。
- **未决项**：U-S1 / U-S2 / U-S4（代表簇）/ U-S6 / `OrderId2String` 主链均已闭合；登记剩余非阻塞细项 `U-S14`（冷门派生技能按需补齐）、`U-S15`（`CAbilityMove` `0xd0174` 目标实时位移寻路重算周期，对接 E-0250 `0x6f115060`）、`U-S16`（Spell Shield `0x6f46e2a0` 内部冷却与多护盾优先级）。
- **实现范围**：纯取证窗，零 `crates/` 行为代码修改。
- **验证结果**：
  - `python -I evidence/parsers/probe_e0310_us1_us2_us4_static.py` 双跑同哈希：**81/81 PASS**，`70483d086f727c986f5c9a10790752c53bbe834f46206da2587d53a933a5977c`
  - `python -I evidence/parsers/probe_e0310_us1_us2_us4_emu.py` 双跑同哈希：**51/51 PASS**，`ea271473ff6559916daaeca00f1309cafc8e798f89c579828cb35c8b5fc51932`
  - `cargo test -p war3 --test evidence_index_format -- --nocapture`：**5/5 PASS**（0 failed, 0 ignored）。
