# 任务记录 · FHDRV-W2（对局线帧驱动消费写码窗，battle R185）

日期：2026-12-08　基线 HEAD：`666dcaab`（对局台账末节 R184 BLIGHT-W5）

## 目标

消费 E-0313 增补（FHDRV-EV2，R171）§C/§D/§F 与增补（FHDRV-EV3，R174）
§E/§F/§I/§J，落 world_entry 的 CPU 帧走查合同：

1. 帧数据块字段分置：p1 派生 dt／p2 归一化分数／矩形 A 帧序 `[y0,x0,y1,x1]`／
   矩形 B／翻转位 [0xb]。
2. 帧块矩形 A/B 的换入与回存、裁剪 push/pop 数值与站序、槽 11 参数绑定。
3. 帧宿主落账：p2→[+0x13c]、p3 四值→[+0x12c]、子件遍历实参=p1。
4. 登记 FUN_6f098c20 逐节点计数与析构通道勘误。

## 证据 ID

E-0313（增补 FHDRV-EV2／FHDRV-EV3；消费注记九）。

## 资源/REA 依赖

- `evidence/raw/out-20261111025442-e94a-event-up1m.json` items[7]
  （FUN_6f099210 伪码全形 179 行）＝站序权威。
- `evidence/summaries/e0313g-fhdrv-ev2-static.txt`
  （sha256 `8d44addf14049537fd0cb401661729d4ceb56067f340df82aa868af335717424`）
  §2 站表（0x6f0993d7／0x6f0995a6／0x6f0992d5／0x6f0995ca／0x6f099460）。
- `evidence/summaries/e0313h-fhdrv-ev3-static.txt`
  （sha256 `558d23f52aeed5e45f81a813c584932628b20b22115f14ad66237583e7610d10`）
  §5 三体全形（FUN_6f098690／FUN_6f78a1d0／FUN_6f0e3980）／§6 视口写方／
  §8 FUN_6f098c20 体。
- 双二进制 SHA-256 核对与档头一致（War3.exe／Game.dll）。

零新 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉推断。

## 实现范围

- `crates/war3/src/world_entry.rs`：`FrameWalkBlock`／`Slot11Params`／
  `ClipTimeSources`／`FrameHostFrameData` 契约型；`VIEWPORT_RECT_X_DIVISOR=0.8`、
  `VIEWPORT_RECT_Y_DIVISOR=0.6`；`FrameWalkEvent` 扩交换/推弹/递减/回存/槽 11
  实参事件；`FrameWalkState` 以 `block.fraction_p2` 承接种子（旧 `block_dt_seed`
  退役）。
- `crates/war3/src/world_entry/frame_walk.rs`：`walk_tree` 全站序（入口门→取值链
  〔主门之前〕→主门→翻转支→矩形 A/B 支→派发复门→分数递减→子链→B/A/翻转回存→
  latch）；`clip_band` 等值早退保预置；`viewport_quad` 按 EV3 体钉。
- `crates/war3/src/world_entry/drive.rs`：槽 11 臂签名换 `Slot11Params`（臂体
  原样零消费）；帧宿主落账在走查侧仅根臂。
- `crates/war3/tests/world_entry_fxhost_e0231_e0313.rs`：扩面十三~十七（嵌套
  交换/回存、兄弟帧分数传播、剪裁预置与数值站序、退化矩形抑弹、帧宿主落账）
  ＋面十二证据锚补 EV3/EV2 摘要机械锚。

## 验收向量（取自伪码/站窗/摘要）

- 门序：取值链在主门之前（伪码行 44-49）；主门 `&4∧&8`；复门 `&3==0`；
  尾 latch `&0x20==0→|=0x20`＋槽 30。
- 翻转：slot48 桩零初→基 A 全局体运行期 [0,0]、尾回存原值；[0xb] 回存。
- 矩形 A 换入→推栈（FUN_6f098690→FUN_6f78a1d0→FUN_6f0e3980）；B 换入；
  子链后 B→A→翻转逆序回存。
- 剪裁数值：FPS 轨恰 0.0→u/v 保预置 (0.0,1.0)；非零 u=[+0x70]·fps、
  v=([+0x6c]+[+0x70])·fps；视口 = [x0/0.8, y0/0.6, x1/0.8, y1/0.6]（帧序
  `[y0,x0,y1,x1]`）；推参 (vp0,vp2,vp1,vp3,1−v,1−u)、弹参 (…,0,1.0)。
- 弹栈门：`[2]<=[4]∧[4]≠[2]∧[3]<=[5]∧[5]≠[3]`，退化抑弹留推。
- 槽 11 实参＝(p1,p2,矩形 B) 快照；根臂落账 [+0x13c]/[+0x12c]/遍历=p1。
- 块分数递减 `-= DAT_6fbb9e18`（显式输入），子链共享同块。

## 验证结果（实跑）

- `cargo test -p war3 --test world_entry_fxhost_e0231_e0313 --test world_entry_e0231 --test battle_fx_env_e0313d`
  → 18/18 ＋ 10/10 ＋ 12/12，EXIT=0。
- `cargo check -p war3 --lib` EXIT=0。
- `rustfmt --check` 触及四件 EXIT=0（纯 LF 保持）；tests 文件布局修正后复跑绿。
- `cargo test -p war3 --test evidence_index_format`（索引有改动加跑）。
- **全量未跑（多窗口令 2026-12-05）**。

## 未决/沿留

1. 上游根实例槽 9 派发站＝EV6 §D.1 沿留不造（产品 cgameui_present 门内直接入
   走查体）。
2. p1 派生 dtime 在帧宿主内的来源 `[+0x23c]` 读站/写方未录（U-FH-4 邻域；
   显式输入）。
3. 负分数下游 FUN_6f0a27a0 族读者只落 [+0x13c] 写入事实，消费语义不建模。
4. 0.8/0.6 异除数几何理据未证＝纯钉值换算。
5. 槽 46/47/48 callee 体未转录＝`boundary_rect`/`inner_rect`/`flip_bit_c` 显式
   输入承载。
6. 析构通道 FUN_6f361130/FUN_6f3602f0 调用场景未闭，只登记不接臂；
   FUN_6f098c20 标签勘误（逐节点递归计数体，非帧时差测量）照录。

## 号位史

开工 HEAD=`666dcaab`（对局台账末节 R184 BLIGHT-W5）；本窗认领 R185 并直接落库；
他窗在途件（menu minimap 线 glue/menuflow/render 十余件 M 态）零触碰零卷入。
