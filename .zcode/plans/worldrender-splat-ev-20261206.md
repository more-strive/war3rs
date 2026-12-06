# SPLAT-EV 任务记录（2026-12-06·世界渲染线纯取证窗·断点续跑）

## 目标

收「地面叠层对象」（0xa0 图像池；E-0313 E5、E-0300 增补十·十一）从状态记录到屏上像素之间未取证的环：Q1 渲染对象生成体（槽记录→FUN_6f737310 顶点流）、Q2 建站实参全表、Q3 pass 序、Q4 影尺寸与偏好、Q5 类 2/3/5、Q6 队色纹理槽、Q7 选圈呈色/Dotted/脉冲——推到可落码（记录→顶点/状态/序三类契约全部给出处）。

## 证据 ID 与依赖

- 查库复用（命中即引不重取）：E-0300 增补十/十一/十二/十三/十四（回退绘制/编排/类号表/0xa0 六类总表/首模板槽链）、E-0313（E5 图像/贴花池、E7–E11）、E-0264（面①③④⑤+UPRES-EV/EV2 增补+消费注记三/四）、E-0268（面②分派器/面④坐标）、E-0279（事实③三跳薄壳）、E-0127（偏好表 unitshadows/occlusion）、E-0249/E-0252/E-0253/E-0333（地形高/网格/软浮点/外观定义表族）、世界渲染台账 w44 第⑪轮（W12）/第⑲㉑轮（UPRES）。
- 本班新登：**零新 E-ID**（五档文末增补节：e0300/e0313/e0264/e0268/e0279 各「增补（SPLAT-EV）」）；预占号 E-0337 未用（登记前核 HEAD 末号=E-0336、docs/evidence/ 无同号未跟踪件）。

## 实现/取证范围（按问）

- **Q1（最优先·全闭）**：FUN_6f713250 建站全契约（五栈参 file/&size/&origin/&pos/type；容量 2 幂≥8；空槽 bit0 复用；flags 时序 2→纹理→|1→位置|8→**0xb**）→索引/分配体 FUN_6f7176c0（subdiv=2−trunc(size·−0.0078125)→+0x28/+0x2c；位置 12B/法线 12B/UV 8B 三 SetCount 零填；u16 索引 n=2·((H−1)W+H)−2、行模式 `[rb,rb,rb+W,rb+1,rb+W+1,…,rb+2W−1]`）→顶点填充 FUN_6f740f10（**世界 128 网格吸附**：pos=x_min+col×128；法线=角记录+0x10；z=FUN_6f727a80(rec,7)、bit9 水上 max(water_z+2.0)、角 bit3 特殊格 +20.0([0x6fa59534])、bit4 恒高=pos.z+constHeight、+z表[imageType]@0x6fb6a680={1,3,0,5,0.8,0,64,−64,6.4,128}；槽界 +0x30..+0x44；u=(格线x−图左)/size_x、v=1−(格线y−图上)/size_y）→走查器 FUN_6f7414b0（唯一驱动=每帧 FUN_6f714d10@0x6f714d7b；位3 脏→填充清脏→AABB/块可见/视锥→位2 本帧可视）→色填 FUN_6f741330（bit10 门；bit7 雾、bit9∧bit10 水上 alpha；magic 除法 0x80808081 习语，oracle=FUN_6f63e110 本体）。**z 抬升**：渲染侧=imageType 静态表（type1→3.0）；ImageWalkableZOffset=15 的消费站=选圈每帧站 FUN_6f637730（vt+0xe0 可走查询→GEAR→FUN_6f76f520(柄,z)=FUN_6f73c7e0＝bit4+constHeight）——两通道独立。
- **Q2（全表）**：FUN_6f713250 八建站站址钉＋宿主人工核定：选圈 FUN_6f76d5f0（size=全{w,h}/origin={w/2,h/2}/type=1/Dotted→bit8；edx=&pos）与 FUN_6f74da00（UI：vt+0xf0 标量、ColorFriend 上色、vt+0xd0 可视门→FUN_6f73c770）；单位影 FUN_6f76d6d0（type=0、size={p1}/origin={p2}）与装饰影 FUN_6f74db30（vt+0xc0/0xc4/0xc8）；标记 FUN_6f76d4f0（'Occlusion'/'MarkImage'/type=3/'MarkColor'）；通用 FUN_6f76d400；UberSplat FUN_6f7290b0（已档）/FUN_6f74de40；刷新站 FUN_6f75e340（[+0x8c]==-1 门）。
- **Q3（全闭）**：分派器 17 臂跳表 @0x6f76f148 全表＋各臂 push 序——**case9=FUN_6f737400(1,0)＝选圈类 1（case 号≠类号定谳）**；case2/3=影回退 submode1/2（bit9 分流）；case0xe=门 ctx+0x970&0x4000→FUN_6f7376b0→FUN_6f737400(4,0)；帧层发射序 21 站（FUN_6f3681c0→FUN_6f363020 层表 22 臂）：UberSplat 先于影与选圈、选圈在水上影后；单槽站 FUN_6f7373d0＋薄壳 FUN_6f76f190（层 21 尾、槽号=[CGameUI+0x300]）。
- **Q4（闭）**：影尺寸源=外观定义节点 'shadowOffset'(+0x80/84)→size、'shadowSize'(+0x88/8c)→origin、'ShadowOnWater'(+0x90) 第二影门（FUN_6f339400/470/450）；FUN_6f64c1e0 显示支：主影→+0x25c、第二影 size/origin 对调→+0x260→FUN_6f76f4e0(柄,1)=bit9|bit10；特例支 FUN_6f76d720→+0x25c=−2。ModelShadows 模型影支=ctx+0x970 位 0x80（ctor 初值 0x7d91 上电含位 7；运行时形写方唯死 XOR 站）。
- **Q5（取到）**：类 3 标记建站 FUN_6f76d4f0；类 2/3/5 绘制臂=case10/11/16→FUN_6f737400(2/3/5,0)；专属绘制体未另立（同 FUN_6f737400 通道）。
- **Q6（闭）**：FUN_6f186f40(model, edx=纹理, 栈=材质 replaceableId 匹配键)——参数向定谳；材质表 {geoset+0x38: count+0xc/base+0x10, 步长 0x2c, ID@+0x14/+0x18, 纹理槽@+0x1c}；FUN_6f134530 门 [model+0x94]&0x10；站点键 1/2（FUN_6f339390）/0x15/0x16（FUN_6f336dd0）/0x15（FUN_6f36d230）/0x1f（FUN_6f5da930）/运行期（FUN_6f6a6d90）；FUN_6f339390 callers 7 勘误。
- **Q7（取到）**：呈色 FUN_6f73c7c0=[slot+0x48]（零脏位）；Dotted=bit8(0x100)（FUN_6f73c830；绘制链无读者负观察）；脉冲=FUN_6f76f520→FUN_6f73c7e0（bit4+constHeight）；FUN_6f76f4e0→FUN_6f73c770+FUN_6f73cbe0（bit9|bit10）。
- **附带**：+0x970 位 census 72 站（capstone 重同步扫）；死 XOR 八站 E8+全镜像 dword 双通道零引用（负观察）；增补十 B 两处转录勘误候选（FUN_6f0e35b0 count/pos 序、色分支方向）＋字段布局修正（{+0x54 数,+0x58 指}族）；edx 调用方链携带字节事实。

## 资源/REA 依赖

零 REA job（全程零桥 capstone＋uc_emu32 真字节执行台；`uc_emu32.py --selftest` 10/10 开工先过）；Game.dll sha256 `e04d1716…d0c3a` 开工核吻合；零 War3.exe 启动/attach；语料键值引 E-0264 增补二 Q2 语料段（不重取）。

## 探针/摘要（--write 双跑同哈希、--check 逐字节一致）

- `evidence/parsers/probe_splat_ev_static.py` **84/84** → `evidence/summaries/splat-ev-static.txt` sha256 `4da56f5f08fc90baece3ec305039c07be26650ab564eb1035f4cf395e87197a4`（stdout 双跑同哈希 4da56f5f…）。
- `evidence/parsers/probe_splat_ev_emu.py` **17/17** → `evidence/summaries/splat-ev-emu.txt` sha256 `75a714f6bf2eabe020bbf691709d8868222a0b3be20fbeaed77feaa9e172407b`（stdout 双跑同哈希 75a714f6…）。替身清单见探针头注（argc 全按真体 ret N/4：FUN_6f7231a0=1、FUN_6f04f200/1a0=thiscall 零栈参返 ECX、FUN_6f725d90 写 4 字节等——五处替身参错均以真体 ret/实参序复勘修正）。

## 登记面

五档文末「增补（SPLAT-EV）」节（e0300 A–K／e0313 A–E／e0264 A–D／e0268 A–B／e0279 A–C）；EVIDENCE 五行增补 token；TRACKS 四处（TR-RENDER/TR-ASSET 挂号、台账末节索引、世界渲染前沿句）；世界渲染台账第㉓轮节。零新 E-ID；预占 E-0337 未用。

## 未决项（有界，登记于 e0300 增补 J 节）

①FUN_6f6eff30 六平面逐面式；②FUN_6f714d10 全体逐句与每帧宿主链；③纹理 wrap/clamp 装载侧（UV 越出采样语义）；④FUN_6f7376b0/FUN_6f74de40 类 4 深参；⑤运行期实值（他机配方：0xa0 注册时序、[宿主+0x838] 视域矩形）。

## 验证结果

- 双探针裸跑 PASS/FAIL 见上；--check 逐字节一致；stdout 双跑同哈希。
- `evidence_index_format`：隔离树（git archive HEAD 93328b11＋本窗全部 blob/新件叠置、独立 target、testdata Junction）实跑——见收班节回填。
- 全量未跑（多窗口令 2026-12-05）；本窗零 crates/ 触碰。
- 断点续跑说明：本窗曾遇模型流中断一次（编排窗续跑指令），续跑点=「写静态探针」；续跑后先 `git status`/`ls` 核对落点（盘面仅 probe_splat_ev_emu.py）再续，未重开工。

## 收班（提交后回填）

- 主提交 **28d6a41b**（`feat(worldrender): SPLAT-EV 纯取证窗落库…`，基于 93328b11）：files changed=**13** 回读核对＝8 blob 条目（五证据档＋EVIDENCE＋TRACKS＋世界渲染台账）＋5 工作树件（双探针 737+575 行、双摘要 19+86 行、本任务记录 45 行）＋1615/−9；五条 SKIP-WORKTREE-SYNC＝五证据档盘面偏离基点（本窗追加段）——良性，已逐一 cat-file 核等后把盘面写平（blob 字节，disk==blob 五/五）。
- **evidence_index_format**：隔离树（`git archive 93328b11`＋本窗 8 blob/5 新件叠置、独立 target、testdata Junction）实跑 **5 passed / 0 failed**（首轮红＝增补 token 单段超 50 字上限＋字面 `|` 未转义致列数 9 断言炸——token 拆短段＋`bit9|bit10`→`bit9·bit10` 后绿；拆分后 EVIDENCE 行仍满足 7 列）。主目录直跑无效（共享文档走 BLOBFILE），未跑。
- 提交脚本守卫：八 blob 双通道基点守卫（追加式 startswith／替换式「逆替换还原==HEAD blob」逐字节）＋HEAD CAS＝window_stage 自带；blob 基=93328b11 守卫全过。
- 全量未跑（多窗口令 2026-12-05）；零 crates/ 触碰；零 REA job；零 War3.exe 启动/attach；零新 E-ID（E-0337 未用）。
- 收尾清理：隔离树已 rm（junction 先摘、0 重解析点核实）；`.local/splat-ev/` 中间件（blob/脚本/分段稿）随目录清理（内容已全量入 git）。
