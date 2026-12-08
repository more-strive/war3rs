# 任务记录：对局 HUD 线纯取证窗 HUD-EV9（E-0333 沿留清账＋K18 裁决）

- **日期**：2026-12-08
- **窗口类型**：纯取证窗（零 `crates/` 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉/OCR 推断、零行为代码）
- **开工基线与号位史**：
  - 开工 `HEAD`：`243df282eeed7083877d9d394ae2c905494b75b2`（对局台账末节 R191，预认领 R192）
  - 班中 `Q8B-W4`（`34c3b9ddb548cd70415140adcebab9e420a2a185`）先落保号 R192，本窗让号干净实取 **R193**
  - `War3.exe` sha256：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（核验一致）
  - `Game.dll` sha256：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（核验一致）
  - REA 共享桥：`node D:/tools/rea-snapshots/rea-job.mjs --status` → 驱动未运行、Ghidra 桥冷（队列 8 项）；已报用户，本窗不预热、不投 job、不动队列，全程走零桥 `capstone` 通道。
- **目标与定谳**：
  1. **EV7 沿留三件**：
     - `FUN_6f0faac0`：2 条（`lea eax,[ecx+0x598]; ret`），前体 `c3`+10×`cc` 封口，全镜像 E8/E9/dword/`.reloc`/近基址窗全零＝六通道静态孤儿/死码定谳。
     - `'AUnP'` 运行期 create 派发：交叉 E-0278 BLIGHT-EV3 ⑧ / BLIGHT-EV4，`InstanceGenerator<CAbilityUpgradeInProgress>`（vt `0x6fa175e4` slot0=`0x6f575180`）经 `FUN_6f0308c0` 写入 `[0x6fbb82bc]` 节点 `[node+0x70]`，运行期由 `FUN_6f02f040` 查表经 `vt[0]` 虚调。
     - `Data.h` `0x8fc` 类：`FUN_6f66b840`→ctor `FUN_6f682b00`→vt `0x6fa4dcfc` RTTI = **`.?AVCUnitDatabase@@`**，存全局 `[0x6fbec280]` 并装载四张单位 SLK 表。
  2. **EV8 / W9 沿留**：
     - Draw `[ebp-0x1a0..]`：`0x6f3a315b..0x6f3a31ae` 六次 `movaps xmm0,[0x6f95ac20]`（`(1.0,0.0,0.0,0.0)`）初始化，随后 `0x6f3a3228`/`0x6f3a34aa`/`0x6f3a3aa9` 三处 `lea ecx,[ebp-0x1a0]` 交 `FUN_6f0e3970`。
     - `FUN_6f0ba100` 52 张宿主虚表：**52/52 全部 RTTI 定名**（`CSimpleFrame` 体系），且 **52/52 统一 `slot26`（`+0x68`）**。
     - `FUN_6f0b8580`（40 条，`ret 0xc`，`CSimpleTop.cpp:0x8e`）：定位 `[+0x874+layer*24]`，`sub_layer==-1` 取 `[frame+0x84]`，8B `{frame,sub_layer}` 经 `FUN_6f0b7670` 入队，原空调 `FUN_6f0b74c0(layer)` 激活。
     - G4 四查询体同构遍历壳（`0x6f2760d0→0x6f680620`、`0x6f2762b0→0x6f680830`、`0x6f276210→0x6f680780`、`0x6f276170→0x6f6806d0`）＋`cls1` 失败谓词全形（仅 `selector==6 ∧ result==0xdd` 置 `[esp+0x38]=1` 落穿 `cls0`）。
     - 调用方 `FUN_6f090750`/`6f0907f0` 直传 `[ebx+0x2c]` 本体无界检查；`FUN_6f76d940` 8 条拷 `[terrain+0xc4]` 16B 世界边界；`FUN_6f770280` 地形单例→`0x6f72c850`；查库命中 `FUN_6f76fab0`/`6f76e630`（E-0327）、`FUN_6f0920d0`（E-0193）、`FUN_6f0a9560`（E-0224）。
  3. **K18 归属窗裁决**：两项均成立（`0x6fb66230[0..7]` 6 项非零且 `[6][7]` 与 `0x6fb66248[0][1]` 同目；查表 `0x6f366850..0x6f36694E` 有效 255B 末字节 `0x02`）。
- **证据 ID**：`E-0333`（`docs/evidence/e0333.md` 增补（HUD-EV9）节；零新 E-ID）
- **资源/REA 依赖**：零 REA job；`evidence/parsers/probe_e0333j_hud_ev9_static.py` → `evidence/summaries/e0333j-hud-ev9-static.txt`
- **实现范围**：纯取证与账目登记（`docs/evidence/e0333.md`＋`EVIDENCE.md`/`TRACKS.md`/对局台账 BLOBFILE＋探针与摘要＋本任务记录）。
- **未决项**：顶中居中父挂接/走查域机制面（菜单/框架布局域）；255B 表无字符串证据维持机制名；`cursor_info[8..10]` 与内层 `FUN_6f680620/6f680830/6f680780/6f6806d0` 业务深体（单位/命令域）。
- **验证结果**：
  - `probe_e0333j_hud_ev9_static.py`：**41/41 PASS**，摘要 `e0333j-hud-ev9-static.txt`（7,645 B）双跑同 sha256 `882f1cd95c95d499e6409033757074474476d5556e5eaaf73d3dfcec15725658`，`--check` 逐字节一致。
  - `evidence_index_format`：**5/5 PASS**（EXIT=0，blob 覆写 `docs/EVIDENCE.md` 实跑后还原）。
  - 全量未跑（纯取证窗零 `crates/` 触碰；多窗口令 2026-12-05）。
