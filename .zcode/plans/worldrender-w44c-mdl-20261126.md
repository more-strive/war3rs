# 世界渲染 w44③：MDL/MDX 文件体读取器取证班（2026-11-26，纯取证零写码零启动）

窗=主目录（w44①取证+②消费同日续刀③）。开工核对：6ab5ef93（本地领先 origin
一窗，含他窗 4b2165ad 等 4 提交）；Game.dll e04d1716…b09d0c3a 逐位同；War3.exe
零启动零 attach；共享桥热（pid 36964）。

## 目标

增补六 Q 节缺段收口：MDL/MDX 文件体读取器（FUN_6f819a50+CMdlScanner/mdl_scan
→MDLDATA）——cliff/水面带绘制最后前置。

## 环境事件（360 加白交互实录）

- 检测：360安全卫士在岗（ZhuDongFangYu 主动防御=隔离者）+Defender 被动停用
  （服务停，Add-MpPreference 拒 0x800106ba）⇒ 唯一隔离者=360。
- 加白无程序化接口（信任区无 CLI+自我保护），用户手动：极速版 UI 无「信任区」
  主面板入口→指引两路（设置→白名单设置／恢复区恢复时勾「信任」）。
- 加白生效验证方案=链接重测（用户确认前不跑全量链接，防再喂墓碑）。
- 本轮取证纯静态零构建，不受风暴影响。

## 证据（E-0300 增补七，job w44f..l 七发零 isError）

查库先行：MDL 族全不在档=真空洞。零桥三跳 RTTI 反解（td→col→vtable）定位
类族+两处 MDLX 比较点，桥批取全尸。详摘=`evidence/summaries/e0300-w44c-mdlfile.txt`
（构建脚本双跑同哈希 `f9c63bd5…`）；raw 7 份 sha256 见增补七表。

## 定谳（详见 e0300.md 增补七 R/S/T 节）

- **勘误 Q-a**：MDLHANDLER vftable 真身 3 槽（vt0=析构非 MDLX 分派——增补六
  Q「8 槽」读法作废）。
- **勘误 Q-b**：FUN_6f81efb0（4563B）=扫描器错误上报 fprintf 非「大解析核」；
  0x6f749c10=注册给解析器的装配回调（FUN_6f8193a0=回调注册）非装载器本体。
- **mdl_scan/CMdlScanner=文本词法扫描器类**（行缓冲/行号/stdout；IO=CRT 函数
  指针表）；文本路=FUN_6f81ad30。
- **MDX 容器定稿**：`{magic "MDLX"} + N×{tag,len,payload}` 恰尾消费；装载仲裁
  FUN_6f81ab30（名尾改 'x' 重试）；**块表 22 块全钉**（FUN_6f81b330）。
- **块记录结构**：VERS=4B→+0x3a8；MODL=0x174B 固定；TEXS=0x10c/条→+0x12f4；
  MTLS=0xa4/材质→+0xdc8（LAYS→0x48/层，缺省 {+8=-1 纹理 id,+0x3c=2,+0x44=1.0f}）；
  GEOS=200B/记录→+0x1bb4（定序表 8 子段 NRMS/PTYP/PCNT/PVTX/GNDX/MTGC/MATS/
  VRTS+VRTX=0x1c/顶点交织 {pos,nrm,float}→+0xb8+UVAS 纹理坐标）。
- **消费闭合互证**：解析侧容器偏移与 FUN_6f749c10 消费读形同构（PCNT@+0x40
  ↔消费 +0x44 计数等五处）。
- **T 节 cliff/水面带最终契约**：实现前置全闭（容器读取器+块表子集 VERS/
  MODL/TEXS/MTLS/GEOS+跳过兜底+三记录结构+装配回调+绘制形）；文本路=声明
  不实现（消费域=二进制 .mdx）。

## 未决项（增补七 1..5）

FUN_6f828c60 层体字段｜FUN_6f81dd60 收尾（+0xb8 交织→+8/+0x18 展开关系）｜
anim-track 族（静态 cliff 模型不需）｜SNEM 块语义｜定序表全表字节钉。

## 坑（本轮实录）

1. 无 cc 填充的函数打包区让零桥 body() 越界（6f819a50 析构与 6f819a80 装载器
   粘连）——边界判定一律以 resolve_containing_procedure 为准，cc 扫描只做
   预估。
2. RTTI 三跳（td→col→vtable[-1]）在本带可靠（MDLHANDLER col 反解=已知
   vftable 互证通过）。
3. 4CC 手工字节序解码两处翻车（"SNEM"/"SDNS"）——以块处理器的错误串/字段
   语义反证为准，不硬背格式知识。
