# BATTLE-MINIMAP-W4 任务记录（battle 台账 R387·2026-12-15）

## 目标
消费 battle 台账 R383 沿留移交（commit 78537bbc）①②⑤＋尾段消费站窄沿留：①os_pkt 上游坐标定义（他机在册·本机维持）＋0.577 边界分区语义裁定；②T2 id−6 折算写侧（缺省表写方普查）；⑤EV22 余八项维持＋尾段五条目消费站（esi*4 计算基候选）。纯取证零码。

## 证据 ID
- 新登记：e0333 增补 EV59（本窗；增补序 EV59 未被占用＝先认领先提交保号）。
- 查库命中引用（零重复取证）：E-0313 L1043/L1046（0.8/0.6 互逆常数＋os_pkt 上游定义在册）、INPUT-FHDRV-EV2 §H.3（os_pkt 上游＝窗口输入窗沿留）、e0333 EV57/EV58（R382/R383 面）、EV8 调用方界检查项（090750/0907f0 `edx=[ebx+0x2c]` 无 cmp）、E-0193 事实A（FUN_6f0920d0 哈希表 B）、e0325 EV52'（0x6f06aef0 哈希桶查询体·loop 窗 85e6875d 在库）、R381②/R382①（词12=SCROLL wrapper 直调坐实）、R383（尾段五 wrapper→ctor 链）。
- 目标二进制：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（certutil 实跑一致）。

## 资源/REA 依赖
- REA 桥冷（驱动未运行·纪律不单开冷桥）＝零桥 capstone 通道；零新 REA job。
- 在库 spool 伪码复用：D:/tools/rea-snapshots/spool/out-20261208015015-decomp-p3t0.json（HUD-EV8 认领 job·11 体；本窗用 FUN_6f366950/FUN_6f090e30/FUN_6f090e90 三体）。
- 零桥探针六批＋三内联终验：.local/battle-minimap-w4/probe_r384.py 及 b/c/d/e/f（输出双跑同哈希六则：c39167a0…/de043ee0…/8f0a5e2b…/8bf467bd…/67af18a5…/08dabb83…；留盘不入仓）。

## 实现范围（三面定谳·详见 e0333 EV59）
1. **0.577 边界分区语义裁定**：FUN_6f366950＝纯世界拾取尝试体（拒路径 0x6f366a4a 返 0 零改道；[0x6f98e000]=.rdata 编译期常量 0x3f13b646=0.577f，全镜像 disp32 恰一门读者零写方；caller 返 0＝本层未处理层级落穿）。裁定＝画布域 v≥0.577 底部条带 [0.577,0.6] 确定性不进世界拾取，outcome 与世界拾取失败等价；条带 UI 元素身份＝无字符串无数据证据不判。
2. **「T2 id−6 折算」翻正＝折算不存在**：33 def 工厂（0x6f076820..0x6f0776a0）push raw id 原样；BASE def ctor 0x6f06f570 存站 0x6f06f5fc 原样存 [edi+0x2c]；sub/寄存器/C7 三形 census 全负（C7 341 站＝噪声复现）。词区 0x6fb66230..0x6fb662c8＝单一 raw id 表三视口（词 k=loader(id k)；0x6fb66248=词6 起=finder2 +0x18 偏移基）；finder 分工翻正＝finder1 raw 全表／finder2 SIMPLE 族专用（键27..31→词33..37 尾段；键32→词38=0＝六缺一机制解释；键0..20 错位被 bit27 门挡阻）。R382①键域推定翻正（+0x100/+0x12c＝两实例化路径 cache slot，与键域无关）。
3. **尾段消费站定谳＋SIMPLE 族旗域**：尾段消费＝finder2 回退读站 0x6f090eb9 键域 27..31 直达＝唯一计算基读者·非死数据；SIMPLE 族 def 旗域＝FUN_6f090a60 [def+0x48]&0x8000000 门，全 .text 恰一站写 0x6f06fce5∈SIMPLEFRAME def ctor＝bit27 族旗；兄弟专旗 bit28..31；SIMPLEMSGFRAME 零旗位＝六缺一二重机制。
4. **EV22 余八项照录接转维持**（R284/R309 口径清单原样）＋os_pkt 上游定义在册沿留维持（他机域）。

## 未决项（沿留移交 R388 起）
- os_pkt 上游坐标定义＝他机运行期域（INPUT-FHDRV-EV2 §H.3 维持，本机不可落）。
- EV22 余八项维持（118 槽五表批注/e0294 6f2b7160/布点簇项旗/0xa9-0xaa 他机/blighted/D2 他机/R260 OnWheel CAM 域/tmHA 按需）。
- 0.577 条带 UI 元素身份＝跑态判读归他机/用户配合。
- 双实例化路旗级分工：0907f0 另两 caller（0x6f094960/0x6f095ca0 双路共用）旗门细节、bit28..31 四专旗消费门、090750 路门旗（SIMPLE 族 def 入 finder1 路→词27..32=0→`call eax` 零空门风险＝旗分工静态保证）。
- 词 39（0x6fb662cc）元数据指针面在库维持。

## 验证结果
- 纯取证零码刀＝零 cargo 面（不适用）。
- 探针确定性：六脚本输出双跑同哈希全 SAME（r384=c39167a0cc4a77b0/b=de043ee0d31c8191/c=8f0a5e2b744d5140/d=8bf467bd89f9f1ae/e=67af18a5a79dd48a/f=08dabb83cc01f6a0）。
- 全量未跑（多窗口令）。

## 撞号注记
任务书预取 R384；班中 loop 窗（无限开发循环轮训窗）battle R384 追记（0769c815）/R385 追记（b0c3cbef）先落库＋R386 指针预占（「沿留移交（R386 续）」）＝本窗让号 R387（先落库保号、后到让号）。e0333 增补序 EV59-61 未被任何窗提交占用＝保号 EV59（先认领先提交保号）。
