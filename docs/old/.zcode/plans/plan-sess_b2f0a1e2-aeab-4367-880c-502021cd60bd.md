# 第九十二刀（预号，提交前核）：jassvm 长尾记账收官——单位表现/商店库存/gamestate/限时文本六件族

## Context

M5 DoD 收口（91 刀）已被别窗占用在途（占用行 🔨，含 `w3sim/world.rs` owner 贯通——「3.5 升级成长跟随」也因其必经 world.rs 而让路）。本刀选**零冲突面**：jassvm 记账域——当前桩册长尾头名六件族（运行时调用 ≈356：SetUnitAnimation ×84 / SetUnitInvulnerable ×77 / SetUnitColor ×63 / DisplayTimedTextToPlayer ×46 / AddUnitToStock ×44 / GetFloatGameState ×42），出桩后桩调用 1506 → ~1150。

侦察已定案（语料 `target/probe38/common.j` = 1.26 生效版 + DotA war3map.j 调用形态全锁）：
- **SetUnitInvulnerable 是 Set-only**：common.j 无 `IsUnitInvulnerable`（只有 Destructable/Item 族有 Is）——纯记账无读回消费者，DotA 自己往 hashtable 存镜像位正是引擎缺 Is 的补证；世界侧伤害门**不做**（假设档记源码，归 sim 后续刀）
- **GetFloatGameState 真图静态零调用**，但运行时 ×42（经 Blizzard.j 包装）；`GAME_STATE_TIME_OF_DAY = ConvertFGameState(2)`，DotA `SetFloatGameState(TIME_OF_DAY, 6.00)` ×4——Get = 最近 Set 值对偶（sound `duration_override` 同款）
- **库存族 8 native 里 DotA 只用 Unit 两件**（Add/RemoveFromStock，实参形 `(u, unitId, 1,1)` / 全清循环 / 双零初始化）
- 动画三变体（Set ×65 / ByIndex ×52 / WithRarity ×0）+ Queue（×0 留桩）；SetUnitColor 无 Get 读回
- memo 机械：`ConvertFGameState`/`ConvertIGameState`/`ConvertRarityControl` 三族补进 players.rs:322 多名一臂（memo_of/memo_put 泛型 fam）——**memo 必须在缺省桩前命中**（init_globals 期常量初始化，ConvertPathingType 先例 sim.rs:441）

## 实施步骤

1. **认领（铁律 1）**：PARALLEL.md 占用表加行——面：`w3jassvm/src/interp/{cosmetic.rs(新), env.rs, interp.rs(壳缝), players.rs(memo 缝)}`、`w3jassvm/tests/corpus.rs`；与 91 刀（w3cli tests/w3game/w3net/w3server/w3sim world.rs）零交集。

2. **新域文件 `interp/cosmetic.rs`**（camera.rs 标准件形状：模块头列 war3map.j 计数 + 假设档清单 + 记账态 + miss 返 None）：
   - 单位表现记账（HashMap<Handle,…> 本域自持，不动 units.rs）：`animation`（string/index 两态 + rarity 码）、`color`（playercolor 码，经 memo 反查存码）、`invulnerable: bool`
   - 商店库存：`HashMap<Handle, HashMap<i32 unitId, (i32 current, i32 max)>>`，Add 直写/Remove 删键
   - 限时文本账：`Vec<(u8 槽, f32 x, f32 y, f32 dur, Rc<str>)>` 全量入账（quest/sound 字符串惯例）
   - natives 出桩：SetUnitAnimation / ByIndex / WithRarity / SetUnitColor / SetUnitInvulnerable / AddUnitToStock / RemoveUnitFromStock / DisplayTimedTextToPlayer；**留桩**（真图零实调，camera「未实调留桩」先例）：QueueUnitAnimation、DisplayTextToPlayer、Item/AllStock 族、SetUnitScale/VertexColor 邻居族
3. **`env.rs` 扩臂**：`float_states: HashMap<i32 码, f32>` + SetFloatGameState（写）/GetFloatGameState（读回，未设 0.0 假设档：时钟静止于最近 Set 值——昼夜循环不在本刀）+ Set/GetIntegerGameState 顺带记账（igamestate 双码，缺省 0）。
4. **players.rs memo 三族** + **interp.rs 壳缝**（mod/字段/分发三行）。
5. **测试**：
   - `cosmetic/tests.rs` 记账态直断（camera 双式：直断 + 全局读回）——六族各一件 + 库存循环（1,1/全清）+ 文本账；
   - corpus 探针 ×2：**签名锚**（MPQ 三包链 grep 六件签名原文行 + GAME_STATE 三常量值 0/1/2 + **反向锚** `IsUnitInvulnerable` 与裸 `ConvertGameState` 不存在——锁两个设计前提）；**行为探针**（真 common.j 单元 + DotA 惯用法：`SetUnitColor(u,PLAYER_COLOR_BLUE)`、BK1 形状无敌双值、库存循环、`SetFloatGameState(TIME_OF_DAY,6.00)` → `GetFloatGameState` 读回 6.00、TimedText 一发）。
   - 桩册样例核对：natives.rs:224 分类测试样例若含六件名则换（CreateQuest 先例）。
6. **门禁**：rustfmt 圈定 + `clippy -p w3jassvm --all-targets -- -D warnings` + `cargo test -p w3jassvm`（lib+corpus）+ `cargo test -p w3cli --test dota_map`（**必须**——GetFloatGameState 接真后 Blizzard.j 时间包装行为可能变，12/12 回归）+ coverage 复报（`w3cli coverage`，六件出桩数字入板）。
7. **提交**：核号（预 92，91 在途）+ pathspec（w3jassvm 四文件 + corpus 测试；docs 双板留工作树）。
8. **回写**：占用行 → ✅ 记录；ROADMAP 桩首行/复报注记。**顺带给 91 刀窗记档**：本会话侦察定案「脚本局 .w3r 回放的阻塞 = w3replay `Setup` 封闭枚举（仅合成 3v3/5v5，playback.rs:12 经 new_world 重建）+ recorder 把脚本局错标 SingleLane5v5（recorder.rs:79）→ 回放验证要么 Setup 加脚本变体要么测试本地重组装对拍（scripted_match_opts 确定性成立）」——供其「精确重放验证拆 92 刀」决策取用。

## 验证

- `cargo test -p w3jassvm`：lib + corpus 全绿（新记账测试 + 语料锁）；
- `cargo test -p w3cli --test dota_map` 12/12（行为回归——GetFloatGameState 翻真后真图泵不变红）；
- coverage 复报：六件族出桩，桩调用 1506 → ~1150（99.8% → ~99.9%）。

## 余量（不进本刀）

无敌的世界侧伤害门（w3sim face，91 落库后另刀）；昼夜时钟推进（TIME_OF_DAY 静态假设档）；Queue/Item-Stock/AllStock 族（零实调留桩）；3.5 升级成长跟随（等 w3sim/world.rs 释放）。