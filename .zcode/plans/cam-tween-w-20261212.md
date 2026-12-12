# CAM-TWEEN-W 任务记录（2026-12-12，相机补间推进刀，battle 台账 **R259**〔班中撞号改号：初取 R257 与 WSIM-W12 并行同号，其先落库 3793a768＝改号 R259；实读末节 R258〕；CAM-W R256 同班续刀·「继续跑」令）

## 目标

CAM-W 接线后渲染只消费相机域**立即值**——SetCameraField 补间支（`|dur|>=0.001`）建的 tween 永不推进。本刀消费 CAM-EV ⑴⑹ 定谳面，补**推进体与到达终止**。

## 证据 ID / 资源 / REA 依赖（查库先行，零新 REA job）

- **E-0323** 增补 CAM-EV（R223）：⑴ 真字节 V1–V5（构造面：rate=Δ/dur 真字节除法、dur 原值透传无 abs 无钳、负时长⇒rate 反号=**反向步进语义非立即结束**、角字段 [-π,π] 最短弧；产品构造面已由 A4 套件锁）×⑹ 推进与终止面（FUN_6f11f280 entry+0x40 软加 delta＋复位体 FUN_6f109f60＋提交体 FUN_6f10d7e0 对）×⑶ FLT_MAX 哨兵门（FUN_6f045600 |dur|<2e-7→FLT_MAX）×沿留㊀（主 tick 遍历序/delta 精确帧位未逐帧展开）。
- 消费移交原文：「`world_runtime/camera_fog/camera.rs` 补间门按 ⑴ ⑸ 补全（dur<0 反向步进语义＋惰性求值公式＋FLT_MAX 哨兵），Tick 侧 ⑻–⑾ 按需接线；沿留 ㊀–㊃ 不阻塞消费」。

## 实现范围

- `camera_fog/camera.rs`：`CameraFieldTween` 增 `elapsed` 域＋**`step_tweens(dt_sec)` 推进体**（逐补间 elapsed 累计＋`fields[field]+=rate·dt` 每调用一次 f32 舍入——原版推进体软加 delta 同形；角字段写侧严格回卷 A3.3；全字段钳位；`elapsed>=|duration|` 到达清、当前累计值保持；`dt<=0`/NaN 零推进）。档注沿留四项：钳位施加层差异（原版=读侧 [+0x80]/[+0x84]）、终止快照差异（原版=复位体+提交体对）、FLT_MAX 哨兵在本门不可达（立即门先行截断；哨兵入口=滚轮 FUN_6f341600 直建通道未消费）、立即门与活跃补间互斥=既有 canceled_fields 记录面承载。
- `world_entry.rs`：`camera_step_dt(dt)` 链级供给（车道缺席=false 如实）。
- `windowed.rs`：每帧喂本帧入口 ts−上帧 ts；`headless.rs`：固定 25ms（ts_of 同源）——沿留㊀ delta 帧位=**显式输入非引擎语义断言**（--timer-clock 同纪律）。
- 测试新件 `camera_tween_step_e0323.rs`（五测）；`battle_camera_fog_e0323.rs` 三处字面量机械补 `elapsed: 0.0`（语义零变）。

## 验证结果（定向；全量未跑〔多窗口令〕）

- `camera_tween_step_e0323` **5/5**：正时长步进到到达＋到达后零扰动／负时长反向 V1（rate=−3350.0 位级、反向+钳位〔100〕、dur 未到不清）／角度最短弧 V2（rate=shortest_arc_diff/dur 反号、1s 推进量=rate、写侧回卷）／立即门记录面承载（canceled_fields 含 0＋旧 tween 仍在按 rate 续推＝现状语义如实）／链级供给面（缺席 false→在场 true）。
- `battle_camera_fog_e0323` **6/6**、`game_camera_render_e0323` **3/3** 零回归；rustfmt 触及件幂等；行尾守恒（world_entry 纯 CRLF 保持；余 LF）。
- **主树编译被他窗在途件破坏**（formation_band/spell orders M 件 ORDER_* 双定义——后由 ORDER-CONST-W db2f519a 收口）：按多窗纪律不改他人文件救编译，check/套件/构建全走**隔离树**（git archive 335b4fe8＋本刀件＋独立 CARGO_TARGET_DIR）。
- 实跑对照（隔离树 debug 构建）：CAMERA-GAME 行仍 1 行（DotA 脚本未建补间——通道由套件锁、现状零扰动如实）＋世界帧满屏同前＋exit=0；PLAYABILITY playable=false 红线维持。

## 班中自检红两笔（均自己钉值错——改测试不改产品）

1. V2 期望 rate 用直差 `(target−cur)/dur` 复算——⑴ 定谳=直差经 6f3426a0 包差→**最短弧**再除 dur；改 shortest_arc_diff 复算。
2. 「立即支取消补间」臆断——产品既有承载=canceled_fields **记录面**（A4 套件锁），不移除旧 tween；改测试按现状锁＋沿留登记。

## 未决项 / 沿留移交

1. 主 tick 遍历序/delta 帧位与终止时序（CAM-EV 沿留㊀）＝待取证。
2. FLT_MAX 哨兵直建通道（滚轮 zoom FUN_6f341600，ADR-0018）＝可写刀候选。
3. 噪声发生器/旋转积分 ⑻–⑾＝按需接线（Tick 侧）。
4. R256 沿留（up 源域/视图消费归属/边界钳制）与 R255 沿留原样。
5. 零 War3.exe 启动/attach、零运行期探针、零视觉判读。
