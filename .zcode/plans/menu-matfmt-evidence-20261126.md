# 菜单加色档与层 alpha 取证窗任务记录（2026-11-26，菜单台账第 52 轮·纯取证零码）

## 目标

用户令（任务书）：把「菜单背景模型加色部件的设备混合档与层 alpha」两处没被直接观测的事实闭掉，交给写码窗修混合管线。零行为代码，不触 `crates/war3/src`。三问：

- Q1 加色 5 件（gs6/7/8/12/13，filter_mode=3，层 alpha 0.72/0.23/0.35/0.55/0.39）的设备混合档实值：槽带条目 +0x18（=趟记录 +0x00）是不是 3；E-0234 六档表第 3 档混合对与 alpha ref。
- Q2 层 alpha 怎么进色基条目 +0xc（基 alpha）：哪个体在装载或实例化时把 MDX 层 alpha 写进去；非加色件 1.0 是否同一写方缺省。
- Q3 槽带条目 +0x04 旗标的建后写站（创建恒 0，运行期 gs9/gs15 读 16=材质 shading_flags）及设备侧消费。
- 顺带：事实⑨「逐层 filter_mode→条目 +0x18 的写入点」（两直接调用点 fmt=常量 3，运行期非加色件 0/1 ⇒ 另有改写或另一间接入口）。

**结果：三问+顺带全部写方体级闭合**（Q2 的答案与任务书预设通道不同——层 alpha 不进 +0xc，进帧字节通道；据此勘正 E-0303② 假设与事实⑨ 两条）。

## 基点与身份

- 开工基点：工作树 main（16abe04f 后）；本轮纯取证，落档走 window_stage commit。
- Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（开工实测同值）。
- 共享 REA 桥状态：`binary_session` open=false（冷）；按纪律不单开冷桥 ⇒ 全程零桥字节直读。w64devkit objdump 本机缺装（`zero_disasm_site.py` 通道失效）⇒ 新建 capstone 通道 `zero_disasm_func.py` v1。
- 运行期臂：任务书未含「批准运行期臂」字样 ⇒ 不启动 War3.exe，通道 (b) 关闭（未执行）。

## 证据 ID 与依赖

- E-0303（事实①–⑩+落码契约+两轮运行期注记；本窗增补⑪–⑮）；E-0290（fmt→设备混合档链+1263c0 九域）；E-0234（m/n 轮六档混合表对+alpha ref 表+槽38/predraw/使能差分——raw 在库复读）；E-0274（消费端公式）；E-0276（k/l/m raw：c440 写方/采样器 a940/789eb0 分类器）；E-0235㉗（c440 asm 互证）；E-0233①（MainMenu3D_exp 资源身份）；E-0264（FUN_6f6bd6f0 目标指示环调用面=⑮勘正依据）；`evidence/summaries/e0303-model-matreg.txt`（事实⑦–⑩ 零桥基）。
- 在库 raw 复读：`out-20261117044003-e0252-c-followups-t5u3.json`（a6a0/1263c0 汇编→vftable 0x6f9616cc/0x6f9616ac 提取）、`out-20261117043412-e0252-b-drawblend-0203.json`（a6a0 伪码）、`out-20261115045829-e0234m-predraw-l3zz.json`（eaa60 全体=Q3 消费侧）、`out-20261115145955-e235ac-runtime-eval-yppr.json`（FUN_6f749c10=CliffGeoset 装载器定性）、`out-20261118103539-e0276k-poseinner-92zg.json`+`out-20261118103814-e0276l-sampler-i153.json`+`out-20261118103850-e0276m-interp-ye87.json`（c440/a940/789eb0 体）。

## 工作记录（事实脉络）

1. **迭代器族解剖**：FUN_6f1333f0（ECX=遍历属主，EDX=回调，栈参=请求记录；回调(ECX=材质号, EDX=用途带 out 记录, 栈参=请求记录)）五调用点回调全表；FUN_6f186130/6f6ece50/185480 三包装器定位；a6a0 传回调 FUN_6f12dde0+记录=NULL。
2. **133a20 链勘正（事实⑮）**：FUN_6f6a5310/6f6bd6f0 调用方=0x6f363650（E-0264 指示环）+FUN_6f3702a0——133a20 链=选中圈/纹理施加路径非 MDL 模型路；任务书预设「FUN_6f6a5310/6f6bd6f0 上游=模型路」前提被推翻。
3. **CMaterial vftable 穷尽**（0x6f9616cc/0x6f9616ac 立即数全 .text 扫描）：6/4 写站，**0x6f13ca34/80=新定谳模型路创建体 FUN_6f13ca00**；0x6f121xxx/0x6f124xxx/0x6f125xxx=拷贝算子族。
4. **FUN_6f13ca00 全函数**（Q1 闭）：CMaterial+CMaterialShared 创建→逐层（0x48 步）槽条目/趟记录九域全式；**fmt=跳转表 M(filter_mode) @0x6f13cc04 {0→0,1→1,2→2,3→3,4→3,5→4,>5→0}**；+0x04=f(filter)|f(shading) 逐指令（Q3 写侧）；head=([layer+0x28]==-1?0:2)。
5. **FUN_6f13c890 编排体**：doc 材质 0xa4×N 循环调 ca00；**第二循环=逐层帧字节 init**（Q2 主链）：`band[[arg3+8]][趟记录+0x1c]=quantize([layer+0x44]×255.0f+512.0f)`（C1@0x6f956ab0/C2@0x6f961898 钉值；f32 bits>>14 与我方 quantize_byte 同形；模型实例 +0x38 自指 +0x48 容器=与 c440 消费端同带缝合）。
6. **FUN_6f13c3e0 编排链+manager 布局**：+0xdc0 材质容器（带=+0xdc8=E-0303④ 对合+改述通用）、+0x12ec 纹理容器（0x10c）、+0x1bb0 geoset 数；HMODEL+0x78=count。
7. **LAYS 解析链**（⑫）：FUN_6f829010（MATS 0xa4 append）→FUN_6f828240（层 0x48 数组）→FUN_6f8284b0（层 chunk 臂：+0x00=filter 枚举 FUN_6f8280d0 {0x12e→3,0x12f→4,0x141→2,0x181→5,0x182→6,0x1c6→1}；+0x04=九臂位累积；+0x08=纹理 id 版本门 0x320；+0x24/+0x28=两 int）→FUN_6f8280a0（+0x44=静态 alpha fstp／+0x2c=alpha 轨）。
8. **Q3 消费侧**：e0234m raw 复读 FUN_6f0eaa60 全体=使能差分对 (ctx+0x38c,+0x508) 位抽取 bit0..4→LIGHTING/FOG(NoFog 偏好)/DepthFunc/DepthMask/CULL_FACE；+0x38c=槽38 暂存 record[0]=条目+0x04。
9. **Q2 残差定性**：可见度记录带（c440 @ctx[1]+0x88）构建体未定位；a940 kind==0→写 255 分支在场；推断级读法=记录带仅 KGAO 有轨件（语料 GEOA 仅 5 KGAO）→加色 5 件 alpha init 存活；运行期单点配方=[ctx[1]+0x8c] 应=5。

## 未决项

1. 可见度记录带构建体与种群（Q2 唯一残差）——静态构建体未定位；运行期单点=菜单态读 `[ctx[1]+0x8c]`（推断级预期=5 非 18）。不阻塞落码（契约 7 按推断级承载，若运行期反转则契约 7 反转）。
2. FUN_6f13c1b0/FUN_6f13c270 体（趟记录 +0x20/+0x24 UV 两域）——非阻塞。
3. 加色 5 件 q1 带缺席机制（第 47/49 轮观察沿留）——非阻塞。
4. 第 51 节未决③④（逐格对照右下/左下偏亮、Logo LOGO-EMIT-SKIP）原样沿留。

## 实现范围

- 改：`docs/evidence/e0303.md`（增补节=事实⑪–⑮+落码契约 4 定稿/7/8 新增+可直接落码清单）、`docs/EVIDENCE.md`（E-0303 行开发/增补列 token 四段）、`docs/TRACKS.md`（TR-RENDER 前沿一处指针）、`.zcode/plans/menu-parity-ledger.md`（第 52 轮节，CRLF）、本任务记录。
- 新：`evidence/parsers/zero_disasm_func.py` v1、`evidence/parsers/e0303_matfmt_extract.py` v1、`evidence/summaries/e0303-model-matfmt.txt`。
- 本地物（不入库）：`.local/_f749c10.txt`、`.local/_1263c0.txt`、`.local/_1263c0_asm.txt`、`.local/_e0303_supp.md`、`.local/_ledger_r52.md`、`.local/_sum_run2.txt`。

## 验证结果

- `e0303_matfmt_extract.py` 断言 **38/38 PASS**；`--summary` 双跑逐字节相同，摘要 sha256 `dd3999cdb46ab8b3f3340f0293cd7ee56303a5ef70db6a6b4e7b102f4997b48d`。
- `evidence_index_format` 5/5 PASS（增补列拆段后；首投单段 58 字超限即红即修——列字数纪律实测生效）。
- 零 `crates/` 改动、零 REA job、零 War3.exe 启动/attach ⇒ 全量门不适用（沿第 48 轮 2938/0 基线）。
- commit 门：window_stage 圈定提交 **b38258d0**（8 文件；TRACKS.md 走 BLOBFILE=HEAD 基+仅本窗一行，他窗 R33 两行在途不卷入——SKIP-WORKTREE-SYNC 实证；evidence_index_format 提交后复跑 5/5）。

## 坑实录

1. heredoc 截断复发（e0303.md 补节被截半行）——按既知纪律改 Write 工具+python 拼接；先截回 180 行原基再追加（原文件 LF、台账 CRLF 分別处理）。
2. capstone rel32 调用方扫描基址用错 ImageBase（应减节 VA 而非镜像基）——zero_scan_callers 的绝对 VA 条件为准。
3. capstone disasm 早停在首个 ret（含早退分支的体在多臂跳转表前就断）——`stop_at_ret=False` 参数化。
4. capstone 小立即数渲染为十进制（`or dword ptr [x],2` 非 `0x2`）——断言期望串按渲染形态构造。
5. 任务书「热桥反编译」通道因共享桥冷不可用；objdump 亦缺装——capstone 为本机新立的第三通道，登记入 parsers。
