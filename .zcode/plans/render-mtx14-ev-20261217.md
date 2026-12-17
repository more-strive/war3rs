# RENDER-MTX14-EV 任务记录（2026-12-17，render 线取证窗·worldrender 台账第 139 轮）

## 目标
R138 沿留三项现读核非悬空后，取沿留①「业务名域窗件」第一可独立闭合子面：第四资源装配步 FUN_6f785480 own-body 全形（五装配步唯一未具名步·R129 仅站钉）＋caller 站复核＋doc 域头业务名（R138 点名的 0x1b5c 域与 0xc7c 域所在域头）＋分配器族↔CAnim 族类名带 join。纯取证零码零桥 capstone 通道。

## 证据 ID 与资源/REA 依赖
- 底座＝E-0302（docs/evidence/e0302.md）：R129 事实 56–58（编排体对/调度体/终检体）、R126 事实 51/52（工厂/克隆/分配器两族 26 体）、R133 事实 64–66（绑定器族/第十域/+0x1c 门）、R134–R137 事实 67–79（resolve/挂载/数组原语）、R138 事实 80–81（预计数体/谓词/调度体两站）。
- 交叉＝E-0303 L285/L286（装配五步业务名四缺一·勘误候选前置已由 R138 裁定）、E-0306 L197（SEQ 步权重变换既档）、E-0326 L325/L331（九槽业务名表/姊妹分类器）、E-0235（既档动画域面）。
- REA：桥冷（驱动未运行/队列 43）＝零 REA job，全程零桥 capstone 直读盘面字节（Game.dll sha256 e04d1716…0c3a·War3.exe 487622df…e0f2 开工复核）。

## 实现范围（纯取证·零产品代码）
- 事实 82：FUN_6f785480 全形（108 条 [0x6f785480,0x6f7855be) ret 8·ABI/主循环三 call/尾段 CAnimObjStatus 定容）＝0x1b58 域头=CAnimTransform 源域。
- 事实 83：caller 恰 1 站窗＋轻装路（编排体一）零 STEP4 站负结论。
- 事实 84：doc 域头三件业务名（0x3ac 序列域→[ds+0x1c] 门名＝序列数·0xc78 逐序列 dword 源域·0x4544 相机域三站链）＋0x21f8＝第十域名＝CAnimGeoset 源基＋谓词六域有名（e0326 待取证⑦ 补证·零触碰）。
- 事实 85：分配器族 25 体↔43 串标签带 join＋八域类名三重闭合（24 体各轨业务名闭）＋工厂 22 槽全图＋偏移谱 +0x28/+0x2c 收口＋勘误候选三件（R126 站归属/R126 vt 读法/R135 相机读法）。

## 未决项（沿留移交·第 140 轮起）
①业务名域窗余项：record+0x50 reporter 索引与 arg3+8 表／reporter vt+0xc 报错槽／强制模式位旗 arg2 bit2 业务名／e0326 待取证⑦ 语义名正式登记（登记归 e0326 域窗）。②按需件原样：[头+8] 全库写方普查／追加体农场前邻 reserve 族／帧带体（E-0282 域）。③按需件新增：0x6f779990（SEQ 步内 ds+0x8 带二次调用体·站 0x6f785373）体级。④运行期件（他机）：谓词七项运行期真值谱／出参槽运行期写序。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_render_mtx14_ev.py：`--write` 双跑 PASS 302/302（两跑摘要同哈希 sha256 ac9a93f45295804d5242d5b42441856bd91170b21f1aebaa8c92e8fb24d9fea3）；`--check` 复跑 PASS 303/303（含 summary_hash 检）。摘要 evidence/summaries/render-mtx14-ev.txt（2131B 纯 LF·11 行）。
- 自检红一轮 10 笔全自身检查式缺陷（rel32 返回 (站,op) 元组对比 int×4／栈参回扫 push eax 原文×3／extent 尾址差 3×1／变量名笔误×2），逐笔修正后绿·钉值零改动。
- 在档静态探针复核零漂移：probe_render_mtx13_ev --check 286/286·probe_render_mtx12b_ev 343/343·probe_render_mtx12_ev 595/595·probe_render_mtx5b_ev --check 85/85。
- 全量未跑（多窗口令）；纯取证零码·cargo 门不适用。

## 红线自查
零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR/图像生成；零 REA job（桥冷零桥通道）；crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰；e0326.md 零触碰（补证面只在 e0302 侧登记）；他窗在途件（battle/dota 域 M 面与未跟踪探针件、Codex 六文件 M 面、用户清理窗改动）零触碰零卷入。
