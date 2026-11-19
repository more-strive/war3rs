# w38 资产纵深窗——MDL 残节+粒子/光照求值呈现（TR-ASSET/TR-RENDER）

开窗 2026-11-19。worktree `../war3rs-w38`（detach 基=main 18001406）+testdata
Junction+独立 target（`D:\code\GameCode\war3rs-w38\target`）。

## 目标

模型资产呈现链：残节解析补全+粒子发射器求值+光照轨施加（任务书面）。

## 面修正（第 0 步查库定谳）

任务书优先级 1「TXAN/EVTS/SNDS/SNEM 四节体出现率普查+解析」=**已完成面**：
E-0235 事实⑮ 四节体在库（ac 班）+刀12 落码（model.rs 四节 parse）+事实⑨
全语料直方图 3381 档含出现率（TXAN 78/EVTS 1014/SNDS 0/SNEM 0）。不重投。
真空洞=刀9 沿留「粒子渲染子系统独立面」+刀7 沿留「光照施加语义」。

## 第 1 轮（取证班 aq..au·E-0235 增补不占新号）

- 目标：Game.dll e04d1716…（binary_session 班前断言+六 raw subject 同值）。
- 查库：al..ap/e0276 五件/e0252-i/e0223d/e0234m/e0226d/e0265m/e0268-n 在库
  体零重投（db20/daa0/1991a0 族/ead80/efb60/ef590/138210/12e900/12eb70
  均库内复读判读）。判读工具=`evidence/parsers/dump_raw_body.py`（新）+
  `probe_e0235_emitter_stock.py`（新，盘点）。
- REA：5 job（aq 粒子运行期/ar 灯施加/as 更新站/at 符号扫/au glLight xrefs；
  aq 首批 procedure_callers 形参误投→修正 `procedure` 键重投）。raw 五份
  入仓：out-2026111913{1916,1927,1931,2127,2352,2423}-e235{aq,ar,as,at,au}*.json。
- 摘要：`evidence/summaries/e0235-particle-light-eval.txt`（双跑同 sha256
  da4d7224…1227；调用图全值+十体摘录+九条事实）。
- 登记：e0235.md 增补·aq..au（事实㉙粒子三链+事实㉚光照臂/七向量负结论）；
  EVIDENCE 索引行增补 token；工作尾认领；TRACKS TR-ASSET 挂号行。

### 关键结论

1. db20 全臂：case2=LITE→daa0（可见度采样+栈顶矩阵→palette+0x24 灯位带
   0x30 步）；case4/5/6/7=SNEM/ATCH/PREM/EVTS（记录带 +0x94/+0x9c/+0xa4，
   步 0x80/0x8c/0x74）；PRE2/CLID/RIBB 落 default=BONE 调色板直拷。
2. PREM 链：19c520 更新（GetTickCount dt/环形带 0x28 步/发射率溢流/重力
   抛物线/双端点位置）→b430 发射（锥端点插值）→ae90 锥端点构造→ad00 推进。
3. 绘制：139620 递归走查器（绘制序全钉）→198c00 PREM 可见度门→bc20 立即
   数组绘制；q2 六类+比较器 1378d0。
4. PRE2：13e0f0 安装器（doc+0x4c14 带+CParticleEmitter2 指针数组+filter
   switch→fa50）+ece0 角度臂（deg→rad→+0x1d0）。
5. 发射器族多态：CPlaneParticleEmitter（19f500）/CWeatherEmitter（744680）
   Ghidra 直标 vftable；RIBB 0x164 带（13ef60/13f100/19a750）。
6. 灯值施加站未锚（七向量穷尽）：glLight{fv,f,Modelfv} 全 xrefs=设备带
   ⇒模型侧灯值→设备唯一通道=设备虚槽 setter（槽位未定）。设备七 thunk
   槽映射（20/21/24/25/38）在档。

### 未决移交

灯值 setter 槽位与调用站；PRE2 逐帧更新步进体；RIBB 更新/绘制体；
19c520 域语义与文件域对齐（消费刀）；CWeatherEmitter 族谱（天气独立面）。

## 验证

R1 纯取证零行为码（无测试面）；登记格式受 evidence_index_format 回归锁
（提交前跑）。

## 第 2 轮（消费刀·纯消费零新 job）

- 落码：`crates/war3/src/render/particles.rs`（PREM 求值域：advance_cursor/
  ConeGeometry/cone_endpoints/ParticleRecord/PremInputs/PremRing::emit/
  ::update——19c520/b430/ae90/ad00 体级转录；文件域→对象域映射未证=
  显式输入承载）+`render/model_lights.rs`（visibility_quantize c440+
  evaluate_light_band daa0 臂+LightBandEntry；灯值施加站未锚=值轨仅暴露）
  +render/mod.rs 注册+tests 两新。
- 验收：particles_e0235 7/7（锥代数/插值端点+轴对换/率溢流+重力抛物线/
  超龄回收/生命界重置+负 dt/环回绕/ReviveDemon 真档锚+双跑确定性）+
  model_lights_e0235 3/3（量化实测锚/MainMenu3d 5 灯带锚/lt0 时间恒值）；
  索引纪律 5/5；全量 war3rs.ps1 test exit 0（聚合计数见台账行）+build
  exit 0。勘正：刀10 KPEV「线性」→lt 实值 0。
- 沿留：灯值施加站（设备 45 槽逐槽判读/宿主 ctor 反查=下一向量）；PRE2
  逐帧更新体；RIBB 更新/绘制体；bc20 GPU 接线；域对齐刀。

## 第 3 轮（小批取证 av/aw——灯 setter 槽定谳）

- 消费 E-0106 §⑪ OGL 45 槽常量（devchain/glstate.rs 零桥）判读未名槽 22 体：
  **槽33 FUN_6f0e5690=整灯 setter**（0x22c+idx·0x24 九 dword+使能/脏域
  0x4c8+idx·4=影子带差分机制）/槽34 5660=单域/槽35 5760=全局环境光
  （0x36c/0x370=ead80 比较域写方对合）。三 setter callers 全空=虚分派
  ——喂送站经单例 thunk 带（下一向量）。
- 登记：e0235.md 增补·av/aw（E-0106 45 槽语义推进联动注记）。

## 多窗事故与修复实录（本窗第 2 轮提交时）

R2 CAS 时 prev main=4f6e88c9（w39 两刀 488b37f5+4f6e88c9 已落）——首投
CAS 误顶（3f6f4073 直接顶掉 w39 两刀）。**立即重放修复**：merge-base 祖先
先验确认误顶→`git rebase --onto 4f6e88c9 d48883c9`（TRACKS 不同节区
自动合并零冲突）→b75ee30e 树级=我 R2+w39 全量（delta 核对=恰 w39 文件）
→CAS 重放 3f6f4073→b75ee30e。修复后 w39 两刀在主线，触及面四套件复验
绿（5+3+7+6）。教训再证：**CAS 前必须 merge-base --is-ancestor 先验**
（本窗首犯——update-ref 的 expected-old 只保证原子性不保证非_FAST_FORWARD）。

## 第 4 轮（小批取证 ax/ay/az/ba——灯喂送链全形）

- search_bytes call 位移形（ff 50/90 {84,88,8c}）+resolve 定位转发 thunk
  三连：3410（整灯→槽33）/33f0（单域→槽34）/3440（环境光→槽35）；
  误命中 0x6f2963a0 排除（CMouseEvent 族同位移非设备）。
- 喂送站：FUN_6f0cc650=区域 tile 灯计算站（tile 键 (iy<<16)|(ix&0xffff)
  哈希缓存+灯数组 DAT_6fbba154 距离衰减 I/(d²a+db+1)；callers=
  6f13a510+6f73a830=场景 pass）；FUN_6f027e20=全局环境光（caller=
  GameMain 门控 0x27fb0）。
- 灯值施加链全形在档；LITE 带↔DAT_6fbba154 对接点=最后未决（下一窗）。
