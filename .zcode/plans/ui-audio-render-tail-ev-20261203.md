# UI/Audio/Render 尾项纯取证窗（2026-12-03）

- 窗口定位：**纯取证窗**（零 crates/ 行为码、零 REA job、零 War3.exe 启动/attach）。零桥 PE32 + Capstone + uc_emu32 真字节通道。
- 目标二进制：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（testdata/WarcraftIIIFrozenThrone/）。
- 证据归属：仅增补 e0169.md（TR-WIN）/e0279.md（TR-AUDIO）/e0234.md（TR-RENDER），不占新 E-ID。
- 跨轨道：TR-WIN / TR-AUDIO / TR-RENDER（开工读 INDEX-menu.md、INDEX-audio.md、INDEX-worldrender.md）。
- 不触碰他窗在途文件：docs/evidence/e0213.md、docs/evidence/e0325.md、.zcode/plans/lan-ingame-ev-20261203.md。

## 任务（Q1/Q2/Q3）

### Q1 · TR-WIN E-0169 新未决五项
- 粘滞字写方（+0x1d0/+0x1d8）逐真字节复验（e0198④ 站级：+0x1d8 四连站 0x6f093612/2e/4d/6c，+0x1d0 主站 0x6f0935ee），宿主函数与触发源。
- 四新类别键 0x40090067/0x40090068/0x400e0064/0x400e0065：注册站、触发源、派发消费链（FUN_6f0bf060/FUN_6f0be4f0/FUN_6f0ad240 + FUN_6f0566d0 查询站）。

### Q2 · TR-AUDIO E-0279 未决①③④ + 点击音标签源
- FUN_6f33bc20 / 前跳转发 FUN_6f33b500 全 .text E8 扫描，逐调用点提取标签名/控件类/事件条件，形成「屏/控件→音效标签」对照表（注意在库计数：e0129 记 b500=57 callers、bc20=36 callers，需真字节裁决）。
- 未决③ 主指针数组 @0x6f988698 遍历体；未决④ `.slk` 扩展名拼接体；未决① 死亡音单位数据域（e0265 vt+0x88 链 FUN_6f653150→FUN_6f33def0）。

### Q3 · TR-RENDER E-0234 黑顶机制体级闭合
- FUN_6f13ac00 体级完整转录（e0303 ㊴/㊵ 已证=逐层纹理通道装载器，非 blend/depth 趟设置——裁决 E-0291 未决① 标签）。
- glDepthMask 原语 FUN_6f0ea4d0 全 .text 调用站 + 趟发射体（FUN_6f13a180/a780/a830 等）深度写决策；裁决混合趟是否关深度写（黑顶机制）。

## 依赖
- 证据：e0169/e0198（域A/B 四原语/站表）、e0129/e0279（点击音转发器/计数）、e0234 u 轮（ea4d0 glDepthMask 影子）、e0291（趟级 FUN_6f13ac00 标签）、e0303 ㊴㊵（通道装载器）、e0265（死亡音链）。
- 工具：evidence/parsers/zero_disasm_func.py、uc_emu32.py。

## 交付
1. evidence/parsers/probe_ui_audio_render_tail_static.py + probe_ui_audio_render_tail_emu.py。
2. 摘要 evidence/summaries/ui-audio-render-tail-*.txt，双跑同 SHA-256。
3. e0169.md/e0279.md/e0234.md 增补节 + 可落码契约。
4. EVIDENCE.md/TRACKS.md/台账同步（路径=blob文件纪律），evidence_index_format 绿，提交 push。

## 实现范围
零行为码。

## 验证结果

- 探针：`evidence/parsers/probe_ui_audio_render_tail_static.py` **90/90 PASS**（零桥 PE32+Capstone，不启动进程）；`probe_ui_audio_render_tail_emu.py` **37/37 PASS**（uc_emu32 真字节，不启动进程）。
- 摘要：`evidence/summaries/ui-audio-render-tail-static.txt` sha256 `ad15e52558e476136fdf6d08cffc1014df04b372be79c371505afd0cc858801b`；`ui-audio-render-tail-emu.txt` sha256 `d81071e49422abf52f13a4cc898395f00008f1e29bc2b0fbf2a53f4d0cd25e43`；各双跑同哈希。
- Q1 闭合：粘滞字写方=FUN_6f0932b0（FDF setup-apply）+0x1d8=1 四站 0x6f093610/62c/64b/66a（E-0198④ 所记为 disp32 字段地址，指令起点勘误）；0x67/0x68/0x400e0064/65 全站表、注册/注销、触发源、fire、分发器与接收体真字节锁定；0x400b0068 通用件实例。
- Q2 闭合：bc20 直接 E8 站 34（30 静态标签表+4 动态）；b500=68/GlueScreenClick、b4f0=3/InterfaceError、b330=3/ConstructingBuilding；SoundInfo 遍历 FUN_6f32fb20（槽 50..56）、`.slk` 拼接 FUN_6f17c020、死亡音链标签=调用方参数；勘误 e0279 三条（槽 50、`.slk` 字面 0x6f9645ac、E-0129 计数口径）。
- Q3 闭合：glDepthMask 仅 3 站；深度写唯一状态路 eaa60/eb3c0/ea2a0/ea4d0（state bit3 初值 1，块 d0 bit3 强制关）；eb230 混合趟 102 条无 glDepthMask；FUN_6f13ac00=纯纹理装载体（E-0291 未决① 裁定）；契约=保持 state bit3=1、块 d0 bit3=0；残余=菜单块 d0 实样未采样。
- 文档：e0169/e0279/e0234 三份增补段（不新增 E-ID）；EVIDENCE.md 四行（含 E-0291 未决① token）；TRACKS.md 三轨总览+节内待取证/前沿；`cargo test --workspace --test evidence_index_format` 结果见收尾。
- 未决沿留：菜单块 d0 实样；0x6f0f0a90/0x6f0f0bf0 外层调用方；0x6f35a0d9 标签实参回溯；标签表控件类归属；域B bit8/bit4 独立写站。
