# 菜单像素面残差·取证窗任务记录（2026-11-25）

## 目标

用户令（2026-11-25）：目测第 44/48 轮代码的新预览包「与 war3 还是有差距」→「先把这次修改（提交），再次取证再进行修改开发」。本窗＝取证窗（纯零桥＋我方自产程序诊断；零行为代码、零 REA job、零 War3.exe 启动／attach）。前序＝`progress-assess-round1-20261125.md`（提交 `f542b632`）。

## 基点与身份

开工 HEAD＝`f542b632`（本轮前序提交）；Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 与登记一致。本机共享 REA 桥冷（驱动未运行、队列有他窗 1 任务、钉用 node 版本低于 REA 要求）——未启动，全部取证走零桥字节直读。

## 证据 ID 与依赖

- E-0303（亮度链/混合档绑定站）：本窗增补事实⑦–⑩（`docs/evidence/e0303.md`「增补·模型路径材质注册链＋混合档实参」）。
- E-0290（filter→材质域写方）：补全注（fmt 源＝a6a0 第 8 栈参）；E-0234（六档混合表对＋alpha ref 表）；E-0233①（背景模型资源身份）；E-0235⑧/E-0299⑦（a6a0 callers 恰四站）；E-0223（FUN_6f0a4cd0）；E-0249/E-0252（FUN_6f7178d0、FUN_6f6ed730）。
- 在库 raw：`out-20261117044003-e0252-c-followups-t5u3.json`（FUN_6f12a6a0 汇编）、`out-20261117043412-e0252-b-drawblend-0203.json`（a6a0/1263c0 伪码）。
- 资源：`War3x.mpq!UI\Glues\MainMenu\MainMenu3D_exp\MainMenu3D_exp.mdx`（798,240B，sha256 `d974d486…b8ec`）。

## 消费侧诊断（我方自产程序，确定性像素统计；零视觉判读）

1. **同口径读数**：新包上带 71–77／23–25／57–60 对参考 135／173／141；全帧均 (66,70,78–81) 对 (103,107,127)。
2. **参考图行序核对**：按装载方向亮部在上（顶部 8% 有 83% 像素 >140，底部四分之一近全暗）——未上下颠倒。
3. **8×4 逐格对照（off=30000）**：缺口集中在上方中部（参考 162–182，我方 15–64，比值 0.06–0.39）；右下与左下我方反而偏亮（2.3–4.3 倍）；角层两模型单独取帧整幅 luma 0–17（几乎不贡献）。
4. **背景模型 18 部件逐件单独取帧**：上方中部暗区＝gs6（Blue_Glow2，覆盖 6.6%，均色 (0,0,7)）与 gs7（lensflare1Ax，4.6%，(8,8,8)）盖在天穹 gs14（(80,83,101)，覆盖 71%）上；gs0（Albatross）整块不透明，均色 (95,94,88)。
5. **根因定位（我方代码，只读）**：`crates/war3/src/render/model3d.rs:818` `stripped = filter_mode & !1` → 查 E-0234 六档表：filter 1 → 档 0（不透明）、filter 3 → 档 2（alpha 混合）。辉光贴图＝暗底高 alpha，alpha 混合把天空压成黑斑；原版应为加色。

## 取证结论（登记于 E-0303 增补；摘要 `evidence/summaries/e0303-model-matreg.txt`，双跑同哈希 `6cfbfd93…`）

- **事实⑦** a6a0 的 fmt＝第 8 栈参（伪码 `param_8`，EDX 隐参）→`FUN_6f1263c0` `in_EDX`→槽带条目 +0x18／趟记录 +0x00；filter 旗标＝第 9 栈参（`param_9`）→条目 +0x04（&~1）／趟记录 +0x20 bit0。E-0290②读法成立、此前缺 fmt 一支。
- **事实⑧** a6a0 直接调用方 12 处／4 函数（背景片×9、UI 片、悬崖瓦片带、地面网格），均非 MDL 模型路径；「callers 空／静态可达面双零」＝共享桥引用库假阴性。地形两站点实参（0x9→8／0xd→12，fmt 2）与运行期 `ctx+0x38c/+0x3a0` 对 (8,2)/(12,2)/(12,0) 逐对吻合。
- **事实⑨** 模型路径材质注册＝`FUN_6f133a20`（新定名）：arg2＝fmt→条目 +0x18／趟记录 +0x00，arg3＝旗标→条目 +0x04；调用链 133a20←183c40←(回调)1333f0←186220←{0x6f6a53ad, 0x6f6bd78f}，两直接调用点 fmt＝常量 3。**未闭**：逐层 `filter_mode`→条目 +0x18 的写入点（建后改写或间接入口）。
- **事实⑩** 背景模型材质表（语料锚测试 `tests/menu_bg_material_table_e0303.rs`）：加色（filter 3）5 件＝gs6/7/8/12/13，层 alpha 0.72/0.23/0.35/0.55/0.39；GEOA 仅 8 条，Stand 相位无 KGAO 隐藏件。**勘正第 47 轮**：探针样本带缺席的 {6,7,8,12,13} 是加色件、不是隐藏件；13/13 非加色部件 fmt＝filter_mode。

## 未决项

1. **加色部件的 fmt 与基 alpha 未直接观测**（同表推断 fmt＝3）。闭合通道二选一：(a) 运行期只读探针——Title 相位即可、**不按键**、启动 1 次，直读加色件槽带条目 +0x18 与色基条目 +0xc；(b) 热桥反编译 `FUN_6f6a5310`／`FUN_6f6bd6f0` 上游与条目 +0x18 写站（本机桥冷，约 10 分钟导入，且队列有他窗任务）。二者都须用户点头。
2. 条目 +0x04 建后写站（运行期 gs9/gs15＝16）；LAYS 层 alpha→色基 +0xc 的装载写方。
3. 逐格对照的另一半——右下/左下我方偏亮（参考图 1999×1125≈16:9，我方取帧 800×600＝4:3，比例不同；gs0 Albatross 不透明整块也在此域）——未归因。
4. Logo 未绘（`LOGO-EMIT-SKIP`，E-0297⑤ 运行期值）与取帧比例，属既有沿留。

## 实现范围

- 改：`docs/evidence/e0303.md`（增补一节）、`docs/evidence/e0290.md`（补全注一节）、`docs/EVIDENCE.md`（E-0303 开发/增补列、E-0290 增补列各一处 token）、`docs/TRACKS.md`（TR-RENDER 可写刀行一处指针）。
- 新：`evidence/parsers/zero_scan_callers.py`、`evidence/parsers/zero_disasm_site.py`、`evidence/parsers/e0303_matreg_extract.py`、`evidence/summaries/e0303-model-matreg.txt`、`crates/war3/tests/menu_bg_material_table_e0303.rs`（2 测：FIPS 向量自检＋材质表语料锚）。
- 本地物（不入库）：`.local/progress-assessment-20261125/`（分层取帧 `layer/`、读数脚本与输出、探针日志）。

## 验证结果

（2026-11-26 文档账目窗代录回填）本窗新增的 `crates/war3/tests/menu_bg_material_table_e0303.rs` 两测包含在 HEAD `16abe04f` 的全量门里并通过：2026-11-26 本机全量 `./war3rs.ps1 test` **EXIT=0（291 块 2942/0/0）**，日志 `.local/progress-assessment-20261126/test.log`（套件行在档），`test-exit.txt` 记录 `HEAD=16abe04f`。注：本回填为账目窗代录——该取证窗收班时自身有没有跑过全量门已无从考证（原留「（收班回填）」未回填；零桥取证刀全量门不适用，新测试当时至少未登记跑数）。
