# w21 写码窗·E-0276 消费刀：动画求值基表/多骨组组合/相机面（2026-11-18）

## 目标

消费 E-0276（菜单模型动画求值/骨骼调色板/相机取证）已登记证据：
插值基表（lineType2=Hermite/3=Bezier 基表字节定谳——社区口径对调）、
多骨组组合（逐分量等权平均——证伪首员承载）、CAMS ctor 缺省；收
E-0265 U-A/U-①（调色板逐帧写方+多骨组合）与 U-B 求值侧半面。纯消费
零新 REA job。

## 证据 ID（先查库后消费）

- **E-0276**（docs/evidence/e0276.md；raw `evidence/raw/out-20261118*-e0276*.json`
  20 有效 job；真档锚 `evidence/summaries/e0276-menu-anim-anchors.txt` 双跑
  同哈希 177fb91a…）：
  - 事实①：分派体 FUN_6f77a720+基表 @0x6fb6a8b0（Hermite 行值
    (2,−3,0,1)/(1,−2,1,0)/(1,−1,0,0)/(−2,3,0,0)）与 @0x6fb6a8f0（Bezier
    Bernstein）+四基壳公式 `out=a.value·φ0+a.outTan·φ1+b.inTan·φ2+
    b.value·φ3`（wrapper asm 钉；raw e0276r 基表 128B 直读、e0276n/e0276q
    四基壳与 Horner 单式、e0276s 操作数 asm）；
  - 事实④：FUN_6f12e600 条目写入（节点 +0xf0 组数门）+FUN_6f12e200
    全分支=逐分量等权平均（1 直拷/2 ×0.5/3 ×0.3333333/≥4 首员+累加+
    除以 N——除数 (double)N）（raw e0276g 全分支伪码）；
  - 事实⑤：CAMS ctor FUN_6f837400（+0x60=1000.0f/+0x64=8.0f 缺省+四键轨
    槽头 {2,0xffffffff}×4——raw e0276b）；
  - 真档锚：MainMenu3D_exp（War3x.mpq 798240B sha d974d486…）SEQS/BONE
    直方/PIVT/CAMS 帧与切线/多骨组员表 [109,110]/[109,110,111]/[7,8]/
    [7,8,103]；MainMenu3d KTTR lt3 帧与切线（mid t=27567/maxAbs t=53633
    in=out 切线）。
- **交叉**：E-0260 ②蒙皮核（u8 直索引零加权——不重复，只接组合面）；
  E-0260 ③「首员承载维持」注记=E-0276 证伪就地改判；E-0235 ak 班
  （0x10c 求值本体沿留）；E-0265 U-A/U-①/U-B。
- **零桥字节钉（本窗补、非 REA）**：FUN_6f12e200 的 movss 常量引用本地
  解析——3 员除数 @0x6f96183c=0x3EAAAAAA（0.3333333f32，**非 1/3 f32 的
  0x3EAAAAAB**）、2 员 @0x6f950d88=0.5f（Python PE 解析+模式扫，
  脚本一次性未入仓）。

## 资源/REA 依赖

真档语料 testdata（Junction 引主树）：War3x.mpq!MainMenu3D_exp.mdx +
war3.mpq!MainMenu3d.mdx/HeroArchMage.mdx（既有锚）；无新 REA job、无新
探针（消费探针摘要+raw）。

## 实现范围（改面锁死：render/anima+model3d 调色板域+消费面接线）

- `render/anima.rs`：
  - 新基表段：HERMITE_BASIS/BEZIER_BASIS 常量+basis_row（FUN_6f7897f0
    Horner 单式）+wrap_span（FUN_6f78a1b0）+eval_pair（FUN_6f77a720 全支
    分派：0/默认=帧A值保持、1=线性、2=Hermite、3=Bezier、>3=不写承载
    注记）+basis_eval（四基壳，a.outTan=tangents[dim+i]/b.inTan=
    tangents[i]）；sample_track 换基表求值（旧线性承载退役——模块头
    「2=Bezier/3=Hermite」标注级勘正候选落地）；
  - VertexNodeMap：palette_nodes（首员表）→**palette_members（组员全员
    表）**；节点门=全员校验（旧仅首员的空洞补）；新 palette_entry_for_
    group/build_palette_band（FUN_6f12e200 全分支转录；2 员 ×0.5、3 员
    ×0.3333333f32 字节钉常量、≥4 累加÷N f64 除）；
  - 模块头/沿留注记全量勘正（多骨组定谳+序列时间域工程承载声明）。
- `render/model3d.rs`：render_animated 调色板带=build_palette_band 单源
  （首员承载退役）；CAMS ctor 缺省常量（CAMS_CTOR/CAMS_CTOR_F32_0X60/
  0X64/四槽头 lt=2=Hermite——字段名未证不定谳注记）；animated_from
  基表升级注记。
- 消费面接线：entity_render::snapshot 换 build_palette_band 单源；
  render_frame3d/entity_render 合成模型 lineType 0→1（位移真值断言走
  线性支——旧「0=线性」承载随勘正退役）；render_frame3d VertexNodeMap
  字面量升全员表。
- 测试：anima 单测 15（基表字节锚+Horner=闭式独立对拍+分派逐值〔中值
  手算 Hermite 3.25/Bezier 4.25 两表可区分〕+多骨组钉值〔3 员
  33×0.3333333f32=0x412FFFFF≠11.0=常量对调即红〕+回绕跨度）；新
  tests/model_anim_e0276.rs 6 测；tests/model_palette_e0260.rs 5 测升
  平均语义（多骨组 910 顶点独立重算对合+平移列平均锚）。

## 未决项（沿留移交）

- E-0276 未决①：T·R·S 施加序/PIVT 消费/四元数→矩阵（slerp vs 逐分量
  ——负观察在档；旋转承载维持 slerp+注记）；②相机→设备终站
  （FUN_6f1991a0/FUN_6f19f360）；③KEVT；④billboard 臂；⑤可见度量化
  asm 复核；⑥求值 ctx 逐域；⑦相机键轨→实例值流。
- 事实②每序列当前时间生产方未证——sample_track 的 t 取模+边界钳制=
  工程承载（模块头声明）；全局序列支（GLBS 回绕/尾帧 b 回绕 0）未建模
  （wrap_span 原语已备）。
- ≥4 员分支 FUN_6f1aaba0/6f1aac20 体内细节未逐=形态转录（除数
  (double)N 读法）。
- E-0274 几何提交链消费=串行后继（本窗解锁）。

## 验证结果

- `./war3rs.ps1 test`（worktree w21，全量）：**exit 0——258 套件
  `test result: ok`、0 FAILED**（全量输出 /d/Temp/w21-e0276-full-test.log）。
- 触及套件逐项：anima 单测 15/15、tests/model_anim_e0276 6/6、
  tests/model_palette_e0260 5/5、render_frame3d 9/9、entity_render_e0235
  9/9、entity_model_binding 6/6、model_mdlx_e0235 19/19、render_game_frame
  3/3、render_world_hud_combined 8/8、render_camview_e0254 4/4。
- `./war3rs.ps1 build`（release）：**exit 0——Finished 2m08s**；全 5 警告
  均他窗预存在（world_runtime motion_chain/unit_decay/production——本窗
  触及文件零警告；全量输出 /d/Temp/w21-e0276-full-build.log）。
- rustfmt --edition 2021 已过触及七文件（单文件直调，非整 crate）。
