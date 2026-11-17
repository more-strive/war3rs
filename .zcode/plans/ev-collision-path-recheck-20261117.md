# E-0261 移动碰撞与寻路复查取证窗（R2 备选线J，纯取证零码）

窗口：ev-collision-path-recheck-20261117。目标 `testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（开工 sha256sum 复核吻合）。热桥 driver 24588 沿用（18 job 串行零 isError 零切目标零 --stop）。

## 目标（任务书）

E-0250「寻路未见」反证面四项复查：①步进体上游路径点/避障站（负观察复核：扩大函数族扫描面）②单位碰撞域（collision size 来源=objdb→挤开/阻挡站）③编队移动 formation 偏移站④不可达目标行为（贴墙/超时放弃+CAgentCantPathEvent 发射面）。如实定谳：有则闭，无则把「引擎无寻路体」做成有分母的负结论。

## 执行记录

1. 查库先行：e0250.md 全文+E-0229 事实P-3+E-0212 消费注记+E-0127 formationtoggle+dump 复用（e0250-mov-*×18+e0250-c1..16 内 0x6f216530/6f69d0c0/6f21d0a0/6f2110e0/6f216170/6f7732d0/6f773630/6f115650 十体直接消费）。
2. 认领 E-0261（E-0260 已被备选线G 占）→TRACKS 挂号→18 job（a/a2/b/b2/b3/b4/b5/c/d/e/f/g/h/i/j/k/l/m）全投。
3. 四项目标定谳（详见 docs/evidence/e0261.md 与 evidence/summaries/e0261-mov-recheck.txt）：
   - ①=命中并闭环：订单验证层四站族（线扫 FUN_6f115480/航点链 FUN_6f114340+截断 FUN_6f1125b0/环回退核 FUN_6f0f6940/单点重验证 FUN_6f11c7d0/6f11b5d0）；「A* 未见」升级为调用面穷尽级负结论（中层全链 callers 直证+可走性管理器 DAT_6fbc5fec 11 站封闭）。
   - ②=绑定面闭：名表索引 41=collision→FUN_6f693130 绑定总表 collision→记录槽 +0x3f8、formation→+0x98；槽值运行期读方/格位面写站=沿留 N3（负观察分母在档）。
   - ③=机械闭：编队散开=逐员布点查询（FUN_6f03c310→6f03c3b0 可视锁→6f10ef30 自由点搜索，18 callers）非偏移表；布点四连查命中→改发自身现位单；CGroup 广播带同点透传零偏移。
   - ④=负观察补强+放弃面闭：CAgent*Event 家族五 TD 全零 .text 引用（沿留⑭ 家族级）；放弃站=FUN_6f0f6940 预算环+FUN_6f11b550 谓词阈值；贴墙=两输出形。
4. 勘正边界注（归 E-0250 回写）：0x6f03d3e0/e790≠Get/SetUnitX 链（0x6f03 带两族并存）；事实N「已证运动链零可走性消费」表述补「运动带订单验证层消费同面」。
5. 零桥探针 `evidence/parsers/probe_e0261_mov_recheck.py`（python -I）：PASS=34，双跑同哈希 `74829a2e7a408e87677aeebd96df34d3ceacf7f0c71e4f8883eecf51b87801ca`（18 raw 账本+R1..R10 断言）。
6. 登记：docs/evidence/e0261.md（新档）+docs/EVIDENCE.md 索引行+docs/TRACKS.md 收班行+docs/evidence/e0250.md 三处回写（沿留② 定谳升级/⑭ 补强/⑩ 直证升级）+摘要+dump 47 体。

## 提交外科注

共享树他窗在途：docs/evidence/e0255.md（huddyn 窗）不碰不代提交；docs/TRACKS.md 混他窗 E-0260 认领行（相邻行）——直造 blob 剥他窗行提交（配方 #34/#49），其后他窗行保留工作树待其自提。

## 未决项（沿留 N1..N9）

见 e0261.md 沿留节（航点数组写方/线扫算术逐指令/collision 槽读方与动态写站/formation 字段消费体/验证层入口全集/CAgent 发射面/12 槽阵恒等/BSS 运行期值/UI 钳制 15 站）。

## 验证结果

纯取证窗零写码——验证=零桥探针双跑同哈希（PASS=34）+raw 账本哈希全表；无 cargo 面（零产品码改动）。
