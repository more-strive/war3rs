# 任务记录：SPLAT-STRIP-EV3 世界渲染线纯取证窗（E-0313 增补 SPLAT-STRIP-EV3，2026-12-10）

## 目标

在主目录执行 SPLAT-STRIP-EV3 世界渲染线纯取证窗：E-0313 增补（SPLAT-STRIP-EV2）§G 余额七项中可静态项六项清账（按可静态性排序）——①恒等基槽消费序映射（174c/177c/17ac 全镜像普查＋消费体定位）；②[0x6fbf16b0] 清零站角色（FUN_6f87b589 所在体语境）；③状态带站间 mov 逐站命名；④[rec+0x38] 域名定谳候选（RTTI/引用串/邻域，不越证）；⑤sqrt 触点（0x6f771f7a thunk）调用语境；⑥状态带 callee op 语义（可静态部分）。回调 esi 目标实现体与 resolver 16 宿主业务域两项不在本窗范围＝沿留维持。

## 号位与基点

- 开工实读世界渲染台账末节＝第60轮（SPLAT-STRIP-W2 已落库 `5aa0391a`），本窗顺延认领**第61轮**；班中无他窗先落本台账（提交前复核在案）。
- 开工 `git status`：他窗在途件（lan.rs/mouse.rs/editbox.rs/ai 系 M、chat_focus_tests.rs、两份 loadchain-accept 任务记录、menu-lobby-textx、probe_e0294/e0323 探针）零触碰零卷入。
- 开窗 HEAD=`5aa0391a`；任务书示号 SPLAT-STRIP-EV3 经全库 grep 确认未被占用。

## 基准身份（动前核对）

- War3.exe sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` certutil 实跑一致。
- Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` certutil 实跑一致（探针 §0 机械钉同值）。

## 证据 ID 与资源/REA 依赖（查库命中即引，零重复取证）

- E-0313 增补（SPLAT-STRIP-EV2）§A–§H（门序/z 写回/叶体/基区值/resolver/GL 对合/未决七项/契约 E13e–E13g）。
- `evidence/summaries/e0313o-splatstrip-ev2-static.txt`（52/52）；`e0313n-fhstrip-ev-static.txt`（71/71：体界 0x6f87b0fa/callee 谱/25 站/thunk pin）；`e0313m-fhres-ev-static.txt`（§2.4/§2.6 站表）；`e0313c-fxenv-ev3-static.txt`（§1 函数清单「SetColor 核 FUN_6f87b1e0／壳 FUN_6f76f580」＋§2 RNG 槽普查＋§4 每帧体 pin＋§5 fmod）；`e0313-fx-env-static.txt`（Q2 native 表）。
- `docs/evidence/e0313.md` 行 25（Q2 native 表）/72（ARGB packing A<<24|R<<16|G<<8|B，255.0f=[0x6f956ab0]）/198（每帧体行为）。
- E-0254 行 166（设备带基 A/B/槽带/GL_MODELVIEW 汇合链）；E-0328 族（FUN_6f1205ce Storm 型化释放）；E-0011（OPENGL32 50 项锚）。
- 零 REA job（本窗全量零桥 capstone＋PE 数据读；无投桥需求——六项全部可静态闭合）。

## 定谳范围与读数（探针 70/70）

1. **①恒等基槽消费序**：全镜像普查 174c 恰 6 站／17ac 恰 4 站／177c 恰 3 站（EV2 §2.2 五地址普查漏 174c/17ac＝勘正；两槽迷宫域零站成立但绘制段有写站＋实参站，消费体＝条带体自身）；六槽三角角色＝恒等源 slot0／保存槽 slot1·2·4（前段五站：3ad0→73c0 基 B 保存、3a00→7340 基 A 保存、39f0→7260 槽带 0 保存、39e0=vt+0x54／3970=vt+0x50 恒等装载）／工作阵 slot3（←slot2＝保存的基 A，FUN_6f1aa530 m 参）·slot5（←slot0＋translate_column_accum(v=(start.x,−uv 相位,0))＝纹理平移阵→vt+0x5c 卸载）；恢复三站＝保存值回载。条带体界 CC 边界钉 0x6f87b0fa。
2. **②[0x6fbf16b0]**：惰初始化块 [b558,b59b)＝门 [0x6fbf16b4] bit0 一次性支（or 置位＋清 16a8/16ac/16b0＋push FUN_6f94dd30＋call FUN_6f77121f _onexit 登记）＝CRT atexit 析构登记（EV2「每帧体清」读法勘正）；FUN_6f94dd30 25B＝FUN_6f1205ce(ptr,TD 0x6fb7df54,−2,0) Storm 型化释放；[0x6fbf16a8..16b4) 12B＝全局噪声向量容器（FUN_6f87a410 每记录重填）＋混合环 0.75/0.25（b5d0 读 16b0＝容器数据指针）。
3. **③站间 mov 逐站命名**：十站命名表（前段五站＋slot5 装配两站＋恢复三站）；b008＝恒等源站 op 语义补全；前段 mov imm32 站恰 5 互斥断言。
4. **④[rec+0x38]**：域名定谳＝**LightningColor（ARGB 打包 dword，A=最高字节 +0x3b）**——查库 EV3 §1「SetColor 核/壳」＋行 25/72 packing；本窗寄存器基址站恰 10 全生命周期收口（ctor 清 0／SLK 装填／双 getter〔a730 记录级·a740 索引级，双体全转录〕／条带尾段通道 1·2 消费〔b057 byte +0x3b→alpha、b06d dword→全色〕／双 setter／b830 清 0／c7ef movq 邻读）；RTTI 负结论＝闪电记录/管理器无类名 RTTI（非多态形态对合）。
5. **⑤sqrt**：条带体 E8 站恰 1＝0x6f87ad13（E8 全库 150 站＝CRT 通用 thunk，勘正「唯一导入触点」读法＝导入表项唯一≠调用站唯一）；语境＝dx²+dy²（XY 平面段向量）→xorps −0.0 mask 取负→cvtps2pd→CRT sqrt（**f64 域精确 sqrt 精度语义**）→cvtsd2ss→0.001f 守卫（[0x6f956678]=6f12833a）→inv=1.0f/len＋z=inv×0.0f＝XY 平面单位垂直向量 z 恒 0→×[rec+0x1c]（宽度域）×0.5f＝**条带 quad 半宽基**。
6. **⑥状态带 callee op 语义**：前段三 wrapper 统一直呼形（push 实参→`mov ecx,[0x6fbc5420]`→直呼设备体）；直呼体三件＝基 B 保存体 FUN_6f0e73c0（ctx+0x16c/17c/18c 三 movdqu）／基 A 保存体 FUN_6f0e7340 首 46B（ctx+0x13c/14c/15c）／**矩阵槽带保存体 FUN_6f0e7260＝0x40B/槽@ctx+0x1a4 新录**；尾段 vt 槽谱 0x50/0x54/0x5c/0x60/0x64/0x68/0x6c/0x70/0x74/0x78/0x98；双计数器 [0x6fbc543c]（35b0 inc/3670 dec）·[0x6fbc5440]（3550 inc/3640 dec；3540 无计数器站勘正）；通道缓存核 FUN_6f0e6530（20B/通道@ctx+0x52c，等值跳过）→FUN_6f0e53e0（261B 脏标记+延迟待提交队列）＋弹回体 FUN_6f0e6250（373B）＋容器尾插 FUN_6f0e63d0。

## 未决项（沿留登记）

1. 回调 esi 目标实现体（resolver 变换业务真身）＝体未 dump（不在本窗范围）。
2. resolver 16 宿主业务域（安装方）＝沿留不越证。
3. 设备带 vt 槽体（0x60/0x64/0x68/0x6c/0x70/0x74/0x78/0x98 派发目标体）＝GL 提交面 E-0254 设备带域。
4. FUN_6f0e53e0 待提交队列每帧冲刷体与 GL 施加站。
5. FUN_6f87a410 噪声容器填充体逐指令（EV3 ②域）。
6. [rec+0x1c] 宽度域写方（EV3 置脏站谱外）。
7. 叶体 4+1 调用点操作数＝命名面已闭（m=&slot3/v=循环点/M=&slot5）；位型/数值向量面＝消费窗按需。

## 实现范围（纯取证零码）

零 `crates/` 触碰、零 emu 台、零新 E-ID、零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 worktree；EVIDENCE.md/TRACKS.md 不在文件域（增补 token 归收班/归属窗，R59 先例）。

## 产物与登记

- 探针 `evidence/parsers/probe_e0313p_splatstrip_ev3_static.py`（sha256 `71c1fd6fd63bee5c45d8c3fa3827972e6153f15970e97a6c7fc1109c26a58c5f`，**70/70**）。
- 摘要 `evidence/summaries/e0313p-splatstrip-ev3-static.txt`（23,249 B，双跑同哈希 `a1ad9e20a67c9a18a50d024e8fee7f125c3d498c53b5923dca44432df5728e9a`；`--write` 两跑＋备份比对逐字节一致）。
- `docs/evidence/e0313.md`：增补（SPLAT-STRIP-EV3）节（§A–§H：定谳六节＋未决七项＋契约增量 E13h–E13l）＋认领块续写（LF append＋行内 splice，全文件 LF 守恒 1513 行→认领块后续写）。
- `docs/tracks/tr-render.md`：前沿行两处锚定替换（第61轮转前沿、第60轮转前序＋尾句「已由第61轮 EV3 清账」注记；LF 守恒 13 行）。
- `.zcode/plans/worldrender-parity-ledger.md`：第61轮节（纯 CRLF append，1530 行，零 lone LF）。
- 发现模式脚本 `.local/ev3-discovery.py`/`ev3-discovery2.py`/`ev3-splice1.py`＝诊断中间件留 `.local/`（不入仓）。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 探针自检：`python -I evidence/parsers/probe_e0313p_splatstrip_ev3_static.py --write` 双跑均 `PASS 70/70`，摘要 23,249 B 双跑同哈希（备份比对一致）。首跑 59/70→逐项字节核对修正（s5/sq 窗口截断、float32 位型比较、wrapper 单例地址字节 `2054bc6f` 笔误、movzx 编码 `0FB6463B`、3540 无计数器站、b830 序言 C7 白名单）后 70/70——中途修正如实记录。
- `evidence_index_format`：`.local/run_test_temp.sh` 隔离通道实跑 `6 passed; 0 failed`（exit 0）。
- 行尾守恒：e0313.md（LF，1513 行→认领块续写后不变 CRLF 零增）/tr-render.md（LF 13 行）/台账（CRLF append 1530 行 lone-LF=0）/探针·摘要·任务记录（LF 新件）。
- sentinel：`python -I scripts/window_stage.py sentinel --fix` clean（提交前实跑）。

## 提交清单（window_stage commit 仅本窗文件）

`evidence/parsers/probe_e0313p_splatstrip_ev3_static.py`、`evidence/summaries/e0313p-splatstrip-ev3-static.txt`、`docs/evidence/e0313.md`、`docs/tracks/tr-render.md`、`.zcode/plans/worldrender-parity-ledger.md`、`.zcode/plans/render-splat-strip-ev3-20261210.md`。
