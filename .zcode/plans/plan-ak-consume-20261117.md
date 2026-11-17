# 2026-11-17 E-0235 ak 班消费刀（dev-gndx-groups 续窗·刀12）

## 目标

E-0235 增补 ak（e1e89550+53757c41）的结构性收成消费：管理器/装载带/
渲染分派形入 `render/anima.rs`。

## 证据契约

- 原版输入：模型管理器（0x6fbedf5c 静态槽）+矩阵组带装载体产物+渲染
  分派虚调链。
- E-ID：E-0235 增补 ak（事实㉒管理器/㉓装载带/㉔分派形+小件三则）；
  零新 REA job。
- 输出/副作用：anima.rs ak 段（常量族+render_tier_map+
  RuntimeMatrixGroup/runtime_matrix_band+模块头定谳段）。
- 定向验收：lib anima 8/8+回归族。
- 未决差异：槽 0x10c 求值本体（62 callers 反推链）；`value`（+0）语义；
  多骨组合语义=求值体域内。

## 资源/REA 依赖

零新 REA job；语料不触。

## 验证结果（实际输出）

cargo test -p war3 --lib anima 8/8（新增 ak_tier_map_and_band_shape）；
回归 model_mdlx 19/entity_render 9/render_game_frame 4 全绿；check
--all-targets 零错误。
