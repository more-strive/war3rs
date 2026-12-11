//! 闪电条带提交侧骨架（E-0313 增补 FHRES-EV §B〔E13b〕×增补 FHSTRIP-EV §B〔E13d〕
//! ×增补 SPLAT-STRIP-EV2 §A–§H〔E13e/E13f/E13g〕×增补 SPLAT-STRIP-EV3 §A–§H
//! 〔E13h/E13i/E13j＋E13k/E13l 落 `fx_env::lightning` 注记面〕消费；世界渲染线纯消费
//! 写码窗 2026-12-10 台账 w44 第 58 轮 SPLAT-STRIP-W＋第 60 轮 SPLAT-STRIP-W2
//! ＋第 62 轮 SPLAT-STRIP-W3；零 REA job、零 War3.exe）。
//!
//! # 证据契约
//!
//! ①定位：`FUN_6f87a9d0`＝闪电记录条带渲染提交体（体范围 [0x6f87a9d0, 0x6f87b0f9)＝
//!   1834 B），`FUN_6f87b100`＝其管理器条带绘制壳（[0x6f87b100, 0x6f87b12b)）；驱动链全闭＝
//!   UI 控件走查体 `FUN_6f099210` 自派发 wf vt 槽 12（CGameUI 独占覆写＝环境臂
//!   `FUN_6f3681c0`）→21 op 序列 op0x14→外层开关 `FUN_6f363020` case20（K=0xf）→
//!   内层开关 `FUN_6f76f060` case15→薄包装 `FUN_6f766810`（getter `FUN_6f766760` 惰建）→
//!   E9 尾跳 `0x6f766817`→壳→体（FHSTRIP §A）。条带通全族（六锚）全镜像 dword 引用
//!   全 0＝无 vtable 槽位/函数表项（§1.2）。
//! ②证据锚：`docs/evidence/e0313.md` 增补（FHRES-EV）§B＋增补（FHSTRIP-EV）§B
//!   ＋增补（SPLAT-STRIP-EV2）§A–§H（E13e/E13f/E13g 契约增量）＋增补
//!   （SPLAT-STRIP-EV3）§A–§H（E13h–E13l 契约增量；E13k/E13l 载体＝
//!   `world_runtime/fx_env/lightning.rs` 注记面）＋E-0295 事实⑭/㉑
//!   （`0x6f95ac20` 恒等行常量＋基 A/B wrapper 身份与四站恒等实参）＋E-0254（GL 设备带
//!   负结论对拍锚）＋E-0265/E-0235/E-0302（叶体引用面公式）；摘要
//!   `evidence/summaries/e0313n-fhstrip-ev-static.txt`（71/71，sha256 `8b13b2c8…79a4d`）
//!   ＋`evidence/summaries/e0313m-fhres-ev-static.txt`（102/102，sha256 `ff48de48…9480`
//!   〔§2.4/2.5/2.6 结构钉来源〕）＋`evidence/summaries/e0313o-splatstrip-ev2-static.txt`
//!   （52/52，sha256 `40a0126a…54ace`〔迷宫 334B 全转录/z 写回/叶体全转录/基区值定谳〕）
//!   ＋`evidence/summaries/e0313p-splatstrip-ev3-static.txt`（70/70，sha256
//!   `a1ad9e20…28e9a`〔六槽三角角色/噪声容器惰初始化勘正/站间 mov 十站命名/sqrt 语境/
//!   状态带 op 谱〕）；模型来源＝探针 `evidence/parsers/probe_e0313n_fhstrip_ev_static.py`
//!   ＋`probe_e0313o_splatstrip_ev2_static.py`＋`probe_e0313p_splatstrip_ev3_static.py`；
//!   REA job 原始输出 `evidence/raw/out-20261210123147-vtxleaf-pvpk.json`
//!   （ev_3a23c002… 叶体 asm）。
//! ③机械/语义转录：管理器壳＝`[mgr+4]` 计数**逆序 dec**（count−1→0）＋`[mgr+0x28]`
//!   旗表 0 跳过＋`[mgr+8]` 记录数组逐条 `call 0x6f87a9d0`（站 `0x6f87b120`）。每记录
//!   提交体骨架＝回调分派（`[rec+0x84]` 空→`0x6f87a9e9 je` 跳过；非空→出参预置＝两端点
//!   全 6 浮点装入出参缓冲〔装填站 0x6f87a9f2/a9fc/aa03/aa11〕→`0x6f87aa1d call esi`）→
//!   写回五站 {`0x0`,`0x8`,`0xc`,`0x14`,`0x48`}＝两 movq（x,y）＋两 mov（z：`0x6f87aa33`
//!   `[rec+8]`／`0x6f87aa3f` `[rec+0x14]`）＋脏位 `0x6f87aa42` ⇒ **resolver 契约＝变换
//!   两 3D 端点全 6 浮点含 z**（E13e §B 勘正消费）→门旗读站 `0x6f87aa49`（全镜像值站
//!   7 站＝**1 读＋6 回写**，e0313m「七读站」读法勘正）→六槽惰性恒等填充门序（E13e §A：
//!   门旗 [0x6fbf16e8]＝六槽已填位图 bit0..bit5；位 1 已填跳过／位 0 从 .rdata
//!   `0x6f95ac20`={1,0,0,0} movups×3 填 48B＋or 置位回写＝「填一次永跳」；六槽首行
//!   16b8/16ec/171c/174c/177c/17ac）→有序 25 直呼站＋恒等基装卸五站带钉源地址；顶点
//!   数学叶体双体转录（E13f：[`matrix_point_xform`]＝FUN_6f1aa530 矩阵×点含平移／
//!   [`translate_column_accum`]＝FUN_6f1ab2d0 平移列累加，累加序照抄体转录）；
//!   恒等基区值＝六槽各恒等 3×4 列主序 12 f32＝BSS 零页惰性填充（E13g §D 字节级闭合：
//!   物理形态 .data 未初始化尾、全镜像值站 18 站条带体私有闭包、C7 05 区内写站零命中）；
//!   wrapper vt 谱＝FUN_6f0e3970=vt+0x50／FUN_6f0e39e0=vt+0x54／FUN_6f0e3950=vt+0x5c
//!   （E13g §D 新录）；setter 域谱＝FUN_6f87b1b0=[rec+0x18]（AvgSegLen，自带置脏）／
//!   FUN_6f87b1d0/1e0=[rec+0x38] 记录级/索引级双 setter（E13g §E 新成员）。
//!   EV3 消费（第 62 轮 W3）：〔E13h〕六槽消费序三角角色＝`SLOT_ROLES`（恒等源
//!   slot0／保存槽 slot1·2·4／工作阵 slot3·5）＋`SLOT_STATE_OPS` 保存/装载/卸载十站
//!   命名表＋slot3/4/5 全镜像普查站表＋slot3 拷贝链/slot5 平移阵装配链锚（不接线；
//!   174c/17ac「非迷宫域零读站」EV2 读法勘正＝绘制段有写站与实参站）；〔E13i〕sqrt
//!   语境转录面 [`strip_quad_half_width`]（XY 段向量→f64 域精确 sqrt→0.001f 守卫
//!   jbe〔含无序→退化〕→单位垂直向量 z=0→×[rec+0x1c] 半宽基；ada8 以远体尾段
//!   加/减两支沿留）；〔E13j〕状态带 op 表＝`DEVICE_VT_OP_SPECTRUM` vt 槽谱＋双提交
//!   计数器＋直呼体/尾跳目标锚＋`TAIL_OP_SEQUENCE` 尾段 op 序（GL 面归设备带
//!   E-0254 不接线）；〔E13k/E13l〕[rec+0x38]=LightningColor ARGB 域名＋[0x6fbf16b0]
//!   噪声容器数据指针/atexit 析构登记勘正消费＝`fx_env::lightning` 注记与锚常量。
//!   EV4 消费（第 64 轮 W4）：〔E13n〕slot5 除数门真值表＝[`tex_divisor`]
//!   （den=(TexCoordScale==±0.0f)?1.0f:TexCoordScale，NaN 保 NaN＝C 比较语义；
//!   lahf/test ah,0x44/jp 四 outcome 机械真值表＝EV3 §A 压缩记法勘正采纳）＋
//!   [`slot5_texture_phase_matrix`] 装配段转录（slot5←slot0 三行 movdqu＋相位÷除数＋
//!   v≡start 出参缓冲就地改写 x 保留/y←−相位/z←0/pad←0＋[`translate_column_accum`]）；
//!   〔E13o〕设备 vt 槽体表＝[`DEVICE_VT_SLOT_BODIES`]（apply 0x04＋0x64/0x68/0x78/
//!   0x98 四槽基/D3d/GL 三表目标体地址＋八件转录摘要句）＋类层级三 vtable 常量
//!   （CGxDevice 0x6f95d738←D3d 0x6f95d87c←GL 0x6f95d960）＋单例安装体
//!   0x6f0e2f50（选择器 esi=1→D3d/0→GL/其余复用）＋基类纯虚槽族 [`PURECALL_SLOTS`]
//!   ＝_purecall thunk 0x6f771134＋wrapper 派发站四钉；〔E13p〕冲刷链登记面＝
//!   [`FN_PENDING_FLUSH_BODY`] 142B（逆序排空＋脏位门∧12B 值≠committed→
//!   call [vt+0x04]→committed 回写清脏→[dev+0x28]=0 排空复位）＋触发站全谱四站
//!   （E8×2/E9×2）＋apply 站双后端通道语义表（GL ch0-3/D3d ch0-4；条带通道 1/2
//!   ＝A<<24/全色 ARGB 施加面对合）＋设备域字段偏移表＋入队侧 re-pin；〔E13m/E13q〕
//!   宽度域 SLK 链＋噪声填充方＝`fx_env::lightning` 注记与锚常量。
//!   EV5 消费（第 66 轮 W5；零 REA job 摘要 121/121）：〔E13r〕基 vt 纯虚槽族业务
//!   命名表＝[`DEVICE_VT_SLOT_RESOLVE`] 五槽 resolve 双后端对偶（slot1 apply／slot9
//!   GetWindowHandle＝hWnd getter GL+0x578/D3d+0x574／slot12 GetRenderTargetRect＝
//!   GL+0xbe4/D3d+0x720／slot13 GetClientScreenOrigin＝GL cvttss2si→MapWindowPoints／
//!   slot14 CheckDeviceSurface＝GL 视口面积>1.0f 布尔/D3d 协同级+Reset 链）＋GetDC/
//!   MapWindowPoints/comiss 站钉＋RTTI 型名串三件锚；〔E13s〕35b0(ret 0x2c)→5bc0
//!   (ret 0x34) 栈参通路＝[`DRAW_SUBMIT_CALL_ARGS`] 11 栈参＋[`DRAW_SUBMIT_ZERO_NORM_PAIRS`]
//!   零归一五对（cmove 转录 [`draw_submit_arg_zero_norm`]）＋[`DRAW_SUBMIT_CALLEE_MAP`]
//!   13 栈参映射（入口 ecx/edx 上抛首两参；a11′=[ebp+0x38]＝机械推导勘正候选）＋
//!   基类体 [`FN_DRAW_SUBMIT_BASE_BODY`] 13B 计数体（add [dev+0x5c]＝绘制提交量
//!   累计）＋双后端 call-5bc0 头站两钉；〔E13u〕dev+0x18＝**深度栈计数**定谳（EV4
//!   「代际戳」读法勘正＝常量改 DEPTH 系）＋压栈体 [`FN_CONTAINER_PUSHBACK_BODY`]/
//!   弹回体 [`FN_STATE_POP_BODY`]＝值队列消费方（逆序回放至栈顶标记→通道缓存值/
//!   深度回写＋脏位复置＋通道再入队→冲刷再施加＝状态弹回复原闭环）站钉全录＋
//!   caller 全谱 9/8 站＋容器布局补域表（granularity/深度栈三域）＋54bb/54bf 站
//!   归属勘正（通道缓存表条目写；值队列条目深度写入＝0x6f0e54c8）；〔E13w〕叶体
//!   4+1 数值向量面＝[`LEAF_M_PUSH_STATIONS`] 恰 4 站＋[`LEAF_CALL_WIRING`] 四站
//!   接线表＋b041 平移列站参（M=&slot5/v=&[esp+0x3c]）；〔E13t/E13v〕载体＝
//!   `fx_env::lightning`（死站成因定谳＋家族 wiring 图 13 行＋回调目标集 16 站＋
//!   resolver 宿主域表＋WidgetDamageData 域锚）。
//!   EV6 消费（第 68 轮 W6；零 REA job 摘要 229/229，sha256 `4cf92ee7…34f7`）：〔E13x〕
//!   [dev+0x5c] 累计值**读方链定谳**＝写站双件（5bc6 基体 slot26＋5bff 第二累加体
//!   slot31＝[`FN_DRAW_SUBMIT_SECOND_ACC`]）＋计数块族（helper [`FN_TICK_NORM_HELPER`]
//!   ＋双表 {1,2,1,3}/{0,0,1,0}＋slot27 存值器 [`FN_TICK_PAIR_STORE`]＋slot28 增量累加
//!   [`FN_TICK_DELTA_ACCUM`]）＋滚动体 [`FN_FRAME_STAT_ROLL`] 快照窗八槽
//!   [`FRAME_STAT_SNAPSHOT_WINDOW`]＋帧调度体 [`FN_FRAME_SCHEDULER_BODY`] 头段（帧计数
//!   /世纪秒钟 `trunc(t×100+0.005f)`/几何量 ×1.3f）＋索引 getter
//!   [`FN_FRAME_STAT_GETTER`]＋公开 thunk [`FN_FRAME_STAT_GETTER_THUNK`]＋E8 三 caller
//!   索引谱 {1,7,7}〔[`FRAME_STAT_GETTER_CALLERS`]：索引 1＝帧计数巡检节流器／索引 7
//!   ＝FPS 显示格式化链 `" FPS: %-4.1f"`@[`ADDR_FPS_FORMAT_STRING`]〕＋**索引 2 零业务
//!   读方负结论＝累计值生命周期单帧**（[`FRAME_STAT_SNAPSHOT_INDEX_DRAW_SUBMIT`]）；
//!   〔E13aa〕slot13 GL 体界勘正＝[`GL_SLOT13_BODY_BEGIN`, [`GL_SLOT13_BODY_END`) 154B
//!   实体（EV5「157B」记法含尾填充＝勘正候选归 EV5 归属窗）＋主窗创建体 hWnd 写站
//!   [`ST_DEVICE_HWND_WRITE`] 新锚；〔E13ab〕slot5 尾段 [`STRIP_TAIL_BEGIN`,
//!   [`STRIP_TAIL_END`) 转录＝第二顶点行/±支双 12B 顶点写/游标 +0x18/段循环回边/出口
//!   装载（站表 [`TAIL_STATION_ROLES`]，不接线登记面）；〔E13y/E13z/E13ac〕载体＝
//!   `fx_env::lightning`（回调属主类 CUnit/CAgentBaseAbs＋resolver 八族 RTTI＋读站
//!   五站定性）。
//!   EV7 消费（第 70 轮 W7；零 REA job 摘要 211/211，sha256 `14e13b11…0a55bb`）：〔E13ag〕
//!   八族主表实测界＝[`FAMILY_VT_TABLE_ROWS`] 八行（7 表恰 **42 槽** +0x00..+0xA4／
//!   CMissileDrain **43 槽** +0xa8 真槽；E-0250「52 槽族口径」对本族不成立＝52 槽属
//!   CMissileBounce 0x6f9ebe4c）＋24 共享槽 [`FAMILY_VT_SHARED_SLOTS`]＋18 差异槽
//!   [`FAMILY_VT_VARYING_SLOT_OFFSETS`]＋表尾异质数据（COL 头／ASCII 字符串区／多一槽，
//!   [`FAMILY_VT_TAIL_FIRST_DWORD`] 八行，**不统一按「辅表」读**）；〔E13ah〕0x6f0e74e0
//!   归属勘正＝**GL 设备 vt slot3 体**（[`GL_VT_SLOT3_TARGET`]；唯一 dword 引用
//!   [`ADDR_GL_VT_SLOT3_ENTRY`] 0x6f95d96c＝vt+0x0c，与 slot13 vt+0x34 相隔 10 槽、
//!   非相邻函数关系；EV6 §D「下一函数」记法勘正＝「主窗创建体」只对一半；HWND 写站
//!   [`ST_DEVICE_HWND_WRITE`] 0x6f0e7512 锚不受影响仍有效；D3d 对偶
//!   [`ST_D3D_SLOT3_HWND_WRITE`]）；〔E13ai〕slot5 尾段长度记法勘正＝**端点差 407B**
//!   （[`STRIP_TAIL_LEN_BYTES`]＝0xaf3f−0xada8＝0x197；90 指令逐条累加恰等＝零填充
//!   零空洞；EV6「245B」记法不成立＝两落点均指令中段）＋三段结构站钉；
//!   〔E13ad〕slot38 登记面载体＝`fx_env::lightning`（共享前驱体/安装体/装配双域）。
//!   EV8 消费（第 73 轮 W9；零 REA job 摘要 255/255，sha256 `61baba95…0952e8`）：〔E13ak〕
//!   八族表界完整解读＝表头 IG 表句（主表基址−0x10 紧邻 `InstanceGenerator<F>` 三槽表）
//!   ＋表尾真身句（〔可选字符串块〕→〔邻类 IG 三槽表〕→〔邻类主表〕，EV7「不统一读」
//!   结构解释）＋WSIM 槽号 −4 换算句（e0231 普查行 vft=IG 表基址↔本档主表 slot13/14/15）
//!   ＝[`FAMILY_VT_TAIL_FIRST_DWORD`]/[`FAMILY_VT_TABLE_ROWS`] 注记升级；〔E13al〕
//!   CRope 基表 0x6f9b618c 41 槽＋覆写矩阵分解 129=122+7＝同上注记升级；〔E13am〕
//!   s7 类型 ID 4CC 表 [`FAMILY_S7_TYPE_ID`]＋s34 记录索引字段偏移句（六族 +0x78/
//!   Drain +0xb4/ManaFlare +0xa0）＋s36 周期常量句（0.1f 六族/0.0f Drain/CRopeBase
//!   bit1 二选一）——登记面不接线；〔E13ar〕**GL vt slot3 体 273B 记法裁定**＝
//!   [`GL_SLOT3_BODY_END`] 勘正 0x6f0e75f0→0x6f0e75f1＋[`GL_SLOT3_BODY_LEN`]=273
//!   （EV7「377B」探针手写销案＋「端点差 272B」含端 range.end 误当开区间差 1，
//!   同 slot13「157B」先例）；〔E13an/E13ao/E13ap/E13aq〕载体＝`fx_env::lightning`
//!   （生命周期闭环/镜像对/对象域注记＋零浮点常量收窄）。
//! ④显式未决/UNPROVEN（缺席登记，不建模不猜测）——EV8 §I 余额：
//!   - 设备带 vt 其余槽目标体内部（wrapper 谱 0x50/0x54/0x5c/0x60/0x6c/0x70/0x74）
//!     ＝GL 面归设备带 E-0254 沿留（纯虚五槽业务命名已落 E13r＝slot1/9/12/13/14）；
//!   - 设备带帧统计/帧调度/索引 getter 面（E13x 读方链已定谳＝**登记面，产品不建模**
//!     ＝EV6 §G7：累计值单帧生命周期、引擎内部累计无静态消费者）；
//!   - 条带体尾段站面（E13ab 已转录＝站表登记不接线：折叠点/法线载体
//!     `[esp+0x30..0x44]` 上游装配链未逐指令，顶点数学面由 E13f/E13i 承载）；
//!   - 回调属主类 slot38 共享前驱体/安装体/CAgentBaseAbs+0x54 写方族＝**EV7 §A/§B
//!     清账**（载体 `fx_env::lightning` E13ad/E13ae 落码；余＝槽6 接收方类名跨档
//!     归属沿留＝EV7 §H2）；
//!   - FUN_6f66edb0 快路后半段变换链＝**EV7 §C 静态站序清账**（载体 `fx_env::lightning`
//!     E13af 落码；余＝运行期未证四点＋朝向语义/+0x230..0x23c 四域业务名＝EV7 §H3/H4）；
//!   - 八族 42 槽业务名余额（s10 数值 getter／s35 关联对象／s36 周期覆写＝形状已
//!     登记 E13am，业务名未证＝EV8 §I.4）＋槽体/三体数值对拍＝运行期面（EV8 §I.5；
//!     EV7 §H1/H5 已由 EV8 清账＝129 体逐体＋表尾真身全转录〔E13ak–E13ao 登记面〕）；
//!   - 巡检节流器 FUN_6f138ff0/[0x6fbda4c8] 业务语义名＝EV6 §G6 登记不越证
//!     （静态面已全录）；
//!   - 驱动宿主运行期接线（wf 走查体 vt 槽 12 op0x14 面归驱动窗＝EV7 §H6 原样）＋
//!     设备带登记面（EV7 §H7＝EV6 §A 口径维持）＋GL 提交面汇合点（条带体直呼闭包
//!     GL 零命中＝归设备带 E-0254 `FUN_6f0f0f30` GL_MODELVIEW 面；恒等装卸→基 A/B
//!     槽写站 ctx+0x13c/0x16c→ctx+0xbe0=1 脏旗链对合在档不越证）。
//!
//! 驱动宿主（wf 走查体 vt 槽 12 面）＝运行期接线沿留，本模块零 bin/game_client 触碰。

use crate::world_runtime::fx_env::lightning::LightningRecord;

// ── 地址与常量锚（E13b/E13d；摘要钉值机械引用） ──

/// 条带提交体 `FUN_6f87a9d0`（体 [0x6f87a9d0, 0x6f87b0f9)＝1834 B）。
pub const FN_STRIP_SUBMIT_BODY: u32 = 0x6f87_a9d0;
/// 条带体结束（b0f9 ret＋int3 padding；后继 0x6f87b1b0=AvgSegLen setter）。
pub const STRIP_BODY_END: u32 = 0x6f87_b0f9;
/// 条带体界 CC 边界（EV3 §A 钉 0x6f87b0fa＝b0f9 ret 后 int3 padding 起点；
/// 全部值站闭包＝条带体 [0x6f87a9d0, 0x6f87b0fa)）。
pub const STRIP_BODY_CC_BOUNDARY: u32 = 0x6f87_b0fa;
/// 管理器条带绘制壳 `FUN_6f87b100`（[0x6f87b100, 0x6f87b12b)；E9 尾跳进站）。
pub const FN_STRIP_SHELL: u32 = 0x6f87_b100;
/// 条带壳结束（0x6f87b12b ret；后继 0x6f87b130=mgr add）。
pub const STRIP_SHELL_END: u32 = 0x6f87_b12b;
/// 壳内逐记录调用站 `call 0x6f87a9d0`（体 E8 caller 恰 1 站）。
pub const SHELL_CALL_STATION: u32 = 0x6f87_b120;
/// 条带薄包装 `FUN_6f766810`（12 B：`call FUN_6f766760; mov ecx,eax; jmp FUN_6f87b100`）。
pub const FN_SHELL_THIN_WRAPPER: u32 = 0x6f76_6810;
/// 薄包装头字节钉（§1.3a：`e84bffffff8bc8e9e4481100`）。
pub const THIN_WRAPPER_HEAD_BYTES: [u8; 12] = [
    0xe8, 0x4b, 0xff, 0xff, 0xff, 0x8b, 0xc8, 0xe9, 0xe4, 0x48, 0x11, 0x00,
];
/// E9 尾跳站（`0x6f766817` `e9 e4481100`→0x6f87b100；E8-only 普查盲区勘正锚）。
pub const TAIL_JUMP_STATION: u32 = 0x6f76_6817;
/// 闪电管理器 getter `FUN_6f766760`（惰建：`FUN_6f770f50()+0x34`→alloc(0x30)→ctor）。
pub const FN_LIGHTNING_MGR_GETTER: u32 = 0x6f76_6760;
/// 全局门旗 `[0x6fbf16e8]`（E13e §A：六槽已填位图 bit0..bit5＝「bit0＝门位」读法勘正；
/// 值站恰 7 全在条带体内＝独占门，1 读＋6 回写见 [`GATE_VALUE_STATIONS`]）。
pub const ADDR_STRIP_GATE: u32 = 0x6fbf_16e8;
/// 门旗读站恰 1（`0x6f87aa49` `mov eax,[gate]` a1 形；EV2 §1.4 分类）。
pub const GATE_READ_STATION: u32 = 0x6f87_aa49;
/// 恒等行常量源 `[0x6f95ac20]`（.rdata 16B；EV2 §1.6 字节钉
/// `0000803f000000000000000000000000`＝{1.0, 0.0, 0.0, 0.0}；E-0295 事实⑭对合）。
pub const ADDR_IDENT_ROW_CONST: u32 = 0x6f95_ac20;
/// [`ADDR_IDENT_ROW_CONST`] 的 f32 判读（movups×3 同常量三写的行值）。
pub const IDENT_ROW_CONST: [f32; 4] = [1.0, 0.0, 0.0, 0.0];
/// 基 B wrapper `FUN_6f0e39e0`（E-0295 事实㉑：全库 17 站；条带体内站 abb7/b0d9；
/// E13g §D：＝设备单例 **vt+0x54** 槽〔槽 21 wrapper〕）。
pub const FN_BASE_B_WRAPPER: u32 = 0x6f0e_39e0;
/// 基 A wrapper `FUN_6f0e3970`（E-0295 事实㉑：全库 16 站；条带体内站 abc1/b0e3；
/// E13g §D：＝设备单例 **vt+0x50** 槽〔基 A thunk〕）。
pub const FN_BASE_A_WRAPPER: u32 = 0x6f0e_3970;
/// 第三恒等站 `FUN_6f0e3950`（条带体内站 b04d/b0ef；b0ef 实参钉 edx/ecx 形；
/// E13g §D 新录：＝设备单例 **vt+0x5c** 槽，双参 arg1=原 ecx〔条带体传 0〕、
/// arg2=edx=`0x6fbf177c` 槽指针；vt+0x58＝蒙皮 setter〔E-0265 在档〕＝四槽谱系成形）。
pub const FN_THIRD_IDENTITY: u32 = 0x6f0e_3950;
/// 设备单例 vt 槽位谱（E13g §D）：基 A thunk=vt+0x50／槽 21 wrapper=vt+0x54／
/// 蒙皮 setter=vt+0x58〔E-0265 在档〕／第三恒等站=vt+0x5c。
pub const DEVICE_VT_SLOTS: (u32, u32, u32, u32) = (0x50, 0x54, 0x58, 0x5c);
/// sqrt IAT thunk `FUN_6f771f7a`（条带体唯一导入触点）。
pub const FN_SQRT_IAT_THUNK: u32 = 0x6f77_1f7a;
/// sqrt 导入目标（§2.3：path=FUN_6f87a9d0）。
pub const SQRT_IMPORT_TARGET: &str = "MSVCR120.dll!_libm_sse2_sqrt_precise";

// 回调分派段结构站（e0313m §2.4 字节钉）。
/// `mov esi,[edi+0x84]`（回调函数指针域读）。
pub const ST_CALLBACK_LOAD: u32 = 0x6f87_a9e1;
/// `je 0x6f87aa49`（回调空→跳过分派直达全局门）。
pub const ST_CALLBACK_NULL_SKIP: u32 = 0x6f87_a9e9;
/// `mov ecx,[edi+0x88]`（回调 ctx 域读）。
pub const ST_CTX_LOAD: u32 = 0x6f87_a9f6;
/// `call esi`（回调分派：ecx=ctx，edx/栈=端点出参缓冲；体内间接 call 恰 1 站）。
pub const ST_CALLBACK_CALL: u32 = 0x6f87_aa1d;
/// `movq [edi],xmm0`（变换后端点写回 [rec..+8)＝start.x,y）。
pub const ST_WRITEBACK_START_XY: u32 = 0x6f87_aa29;
/// `mov [edi+8],eax`（E13e §B：**start.z 写回站**；e0313m §2.4 漏登两条＝勘正候选消费）。
pub const ST_WRITEBACK_START_Z: u32 = 0x6f87_aa33;
/// `movq [edi+0xc],xmm0`（写回 [rec+0xc..+0x14)＝end.x,y）。
pub const ST_WRITEBACK_END_XY: u32 = 0x6f87_aa3a;
/// `mov [edi+0x14],eax`（E13e §B：**end.z 写回站**；对偶装回源＝eax=[esp+0x38]）。
pub const ST_WRITEBACK_END_Z: u32 = 0x6f87_aa3f;
/// `mov dword [edi+0x48],1`（脏位回置，与闪电记录 +0x48 域同址）。
pub const ST_DIRTY_SET: u32 = 0x6f87_aa42;
/// 记录基 [edi+X] 写站普查恰五站（EV2 §1.3：{0x0, 0x8, 0xc, 0x14, 0x48} 完备枚举）。
pub const RECORD_WRITEBACK_OFFSETS: [u32; 5] = [0x0, 0x8, 0xc, 0x14, 0x48];
/// `mov [esp+0x44],[edi+8]`（start.z 装入 start 出参缓冲槽；出参预置面）。
pub const ST_Z_BUFFER_LOAD_START: u32 = 0x6f87_a9fc;
/// `mov [esp+0x38],[edi+0x14]`（end.z 装入 end 出参缓冲槽；出参预置面）。
pub const ST_Z_BUFFER_LOAD_END: u32 = 0x6f87_aa03;
/// `mov eax,[0x6fbf16e8]`（门旗读站＝全镜像值站 7 站中唯一的读站）。
pub const ST_GATE_READ: u32 = GATE_READ_STATION;
/// 分派协议出参缓冲（E13e §B）：edx=&[esp+0x3c]＝start 出参（x,y@0x3c..0x44＋z@0x44）、
/// 栈参=&[esp+0x30]＝end 出参（x,y@0x30..0x38＋z@0x38）。
pub const OUT_BUF_OFFSETS: (u32, u32, u32, u32) = (0x3c, 0x44, 0x30, 0x38);
/// `lea edx,[esp+0x3c]`（EV5 §5.1 分派协议 re-pin：start 端点出参缓冲指针装入 edx）。
pub const ST_CALLBACK_START_BUF_LEA: u32 = 0x6f87_a9ee;
/// `push eax`（EV5 §5.1 re-pin：`0x6f87aa16`＝push &[esp+0x30] end 端点出参栈参，
/// 前序 lea eax 装载）。
pub const ST_CALLBACK_END_BUF_PUSH: u32 = 0x6f87_aa16;

// 装配体钉（e0313m §2.5b）。
/// 索引式装配体 `FUN_6f87b200`（ret 0xc；头钉 `558bec8b4908`）。
pub const FN_ASSEMBLE_INDEXED: u32 = 0x6f87_b200;
/// 记录级装配体 `FUN_6f87b230`（ret 4；头钉 `558bec8b5508`；0 E8 直呼）。
pub const FN_ASSEMBLE_PAIR: u32 = 0x6f87_b230;
/// 索引式取记录站 `mov eax,[ecx+eax*4]`（按管理器表取记录）。
pub const ST_ASM_INDEXED_FETCH: u32 = 0x6f87_b210;
/// 索引式写 ctx 站 `mov [eax+0x88],esi`。
pub const ST_ASM_INDEXED_CTX: u32 = 0x6f87_b213;
/// 索引式写 callback 站 `mov [eax+0x84],edx`。
pub const ST_ASM_INDEXED_CB: u32 = 0x6f87_b219;
/// 记录级写 callback 站 `mov [this+0x84],[arg]+0`。
pub const ST_ASM_PAIR_CB: u32 = 0x6f87_b238;
/// 记录级写 ctx 站 `mov [this+0x88],[arg]+4`。
pub const ST_ASM_PAIR_CTX: u32 = 0x6f87_b241;
/// 索引式装配体引擎 E8 调用面恰一站（∈`FUN_6f76f5a0` 柄壳族）。
pub const ASM_INDEXED_CALLER: u32 = 0x6f76_f5af;
/// 索引式装配体调用宿主（柄壳族；业务未定谳＝沿留）。
pub const FN_ASM_INDEXED_CALLER_HOST: u32 = 0x6f76_f5a0;

/// 条带体有序直呼站（25 站；`e0313n` §2.1 全录机械转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StripBodyStation {
    /// 站址（`call` 指令地址）。
    pub station: u32,
    /// 直呼目标 callee。
    pub callee: u32,
}

/// 有序 25 站（与 [`STRIP_BODY_CALLEES`] 去重序对合＝18 unique）。
pub const STRIP_BODY_STATIONS: [StripBodyStation; 25] = [
    StripBodyStation {
        station: 0x6f87_ab97,
        callee: 0x6f0e_3ad0,
    },
    StripBodyStation {
        station: 0x6f87_aba1,
        callee: 0x6f0e_3a00,
    },
    StripBodyStation {
        station: 0x6f87_abad,
        callee: 0x6f0e_39f0,
    },
    StripBodyStation {
        station: 0x6f87_abb7,
        callee: FN_BASE_B_WRAPPER,
    },
    StripBodyStation {
        station: 0x6f87_abc1,
        callee: FN_BASE_A_WRAPPER,
    },
    StripBodyStation {
        station: 0x6f87_ac67,
        callee: 0x6f1a_a530,
    },
    StripBodyStation {
        station: 0x6f87_acad,
        callee: 0x6f1a_a530,
    },
    StripBodyStation {
        station: 0x6f87_ad13,
        callee: FN_SQRT_IAT_THUNK,
    },
    StripBodyStation {
        station: 0x6f87_af44,
        callee: 0x6f1a_a530,
    },
    StripBodyStation {
        station: 0x6f87_af8f,
        callee: 0x6f1a_a530,
    },
    StripBodyStation {
        station: 0x6f87_b041,
        callee: 0x6f1a_b2d0,
    },
    StripBodyStation {
        station: 0x6f87_b04d,
        callee: FN_THIRD_IDENTITY,
    },
    StripBodyStation {
        station: 0x6f87_b052,
        callee: 0x6f0e_36d0,
    },
    StripBodyStation {
        station: 0x6f87_b068,
        callee: 0x6f0e_3710,
    },
    StripBodyStation {
        station: 0x6f87_b07a,
        callee: 0x6f0e_3710,
    },
    StripBodyStation {
        station: 0x6f87_b082,
        callee: 0x6f0e_34b0,
    },
    StripBodyStation {
        station: 0x6f87_b08c,
        callee: 0x6f0e_38d0,
    },
    StripBodyStation {
        station: 0x6f87_b093,
        callee: 0x6f0e_38e0,
    },
    StripBodyStation {
        station: 0x6f87_b0b5,
        callee: 0x6f0e_35b0,
    },
    StripBodyStation {
        station: 0x6f87_b0c5,
        callee: 0x6f0e_3520,
    },
    StripBodyStation {
        station: 0x6f87_b0ca,
        callee: 0x6f0e_3670,
    },
    StripBodyStation {
        station: 0x6f87_b0cf,
        callee: 0x6f0e_36c0,
    },
    StripBodyStation {
        station: 0x6f87_b0d9,
        callee: FN_BASE_B_WRAPPER,
    },
    StripBodyStation {
        station: 0x6f87_b0e3,
        callee: FN_BASE_A_WRAPPER,
    },
    StripBodyStation {
        station: 0x6f87_b0ef,
        callee: FN_THIRD_IDENTITY,
    },
];

// ── callee 谱（18 unique；`e0313n` §2.3＝对 e0313m §2.7 15 unique 勘正+3 的复核谱） ──

/// 一跳分类（沿用摘要词汇：`xform`＝0x6f0e 矩阵/状态带、`drawband`＝0x6f1a 绘制带、
/// thunk＝IAT 转发；业务命名沿留不越证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StripCalleeKind {
    /// 矩阵/状态带（`one_hop`＝一跳续入状态核；空表＝callees=0）。
    Xform { one_hop: &'static [u32] },
    /// 0x6f1a 绘制带 SSE 顶点数学叶体（callees=0；体未 dump＝缺席面）。
    DrawBandLeaf,
    /// IAT thunk（条带体唯一导入触点＝sqrt）。
    SqrtImportThunk,
}

/// 条带体 callee（按首次出现去重序＝18 unique）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StripBodyCallee {
    /// callee 入口。
    pub va: u32,
    /// 体界右开端（`[va, body_end)`；thunk 无体界记 0）。
    pub body_end: u32,
    /// 体字节数。
    pub size: u16,
    /// 一跳分类。
    pub kind: StripCalleeKind,
}

pub const STRIP_BODY_CALLEES: [StripBodyCallee; 18] = [
    StripBodyCallee {
        va: 0x6f0e_3ad0,
        body_end: 0x6f0e_3add,
        size: 13,
        kind: StripCalleeKind::Xform {
            one_hop: &[0x6f0e_73c0],
        },
    },
    StripBodyCallee {
        va: 0x6f0e_3a00,
        body_end: 0x6f0e_3a0d,
        size: 13,
        kind: StripCalleeKind::Xform {
            one_hop: &[0x6f0e_7340],
        },
    },
    StripBodyCallee {
        va: 0x6f0e_39f0,
        body_end: 0x6f0e_39fe,
        size: 14,
        kind: StripCalleeKind::Xform {
            one_hop: &[0x6f0e_7260],
        },
    },
    StripBodyCallee {
        va: FN_BASE_B_WRAPPER,
        body_end: 0x6f0e_39ed,
        size: 13,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: FN_BASE_A_WRAPPER,
        body_end: 0x6f0e_397d,
        size: 13,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f1a_a530,
        body_end: 0x6f1a_a5ce,
        size: 158,
        kind: StripCalleeKind::DrawBandLeaf,
    },
    StripBodyCallee {
        va: FN_SQRT_IAT_THUNK,
        body_end: 0,
        size: 6,
        kind: StripCalleeKind::SqrtImportThunk,
    },
    StripBodyCallee {
        va: 0x6f1a_b2d0,
        body_end: 0x6f1a_b366,
        size: 150,
        kind: StripCalleeKind::DrawBandLeaf,
    },
    StripBodyCallee {
        va: FN_THIRD_IDENTITY,
        body_end: 0x6f0e_3962,
        size: 18,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_36d0,
        body_end: 0x6f0e_36db,
        size: 11,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_3710,
        body_end: 0x6f0e_372b,
        size: 27,
        kind: StripCalleeKind::Xform {
            one_hop: &[0x6f0e_6530],
        },
    },
    StripBodyCallee {
        va: 0x6f0e_34b0,
        body_end: 0x6f0e_34e1,
        size: 49,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_38d0,
        body_end: 0x6f0e_38dd,
        size: 13,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_38e0,
        body_end: 0x6f0e_38ed,
        size: 13,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_35b0,
        body_end: 0x6f0e_363a,
        size: 138,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_3520,
        body_end: 0x6f0e_3539,
        size: 25,
        kind: StripCalleeKind::Xform {
            one_hop: &[0x6f0e_3540, 0x6f0e_3550, 0x6f0e_3640],
        },
    },
    StripBodyCallee {
        va: 0x6f0e_3670,
        body_end: 0x6f0e_3681,
        size: 17,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_36c0,
        body_end: 0x6f0e_36cb,
        size: 11,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
];

// ── 六槽惰性恒等填充门序（E13e §A；EV2 §1.2/§1.4/§1.5/§1.6 机械转录） ──

/// 门旗 .text imm32 值站恰 7（`e0313m` §2.6 站表；全在条带体内＝条带体独占门）。
/// EV2 §1.4 分类勘正：**读站恰 1**＝0x6f87aa49（[`GATE_READ_STATION`]）＋回写站 6
/// （a3 形 `mov [gate],eax`；e0313m「七读站」读法勘正）。
pub const GATE_VALUE_STATIONS: [u32; 7] = [
    0x6f87_aa4a,
    0x6f87_aa64,
    0x6f87_aa9a,
    0x6f87_aad0,
    0x6f87_ab06,
    0x6f87_ab3c,
    0x6f87_ab72,
];

/// 六门填充块静态结构（EV2 §1.5：test al,N; jne→跳过＝位 1 已填；位 0→movups×3
/// 填 48B＋or 置位回写＝「填一次永跳」；全段 18 movups／6 or／零 and 清位站）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateFillBlock {
    /// 槽序（bit0..bit5 ↔ 槽 0..5）。
    pub slot: usize,
    /// 门旗位（1/2/4/8/0x10/0x20）。
    pub bit: u32,
    /// 槽首行写址（48B＝3×movups 16B）。
    pub slot_addr: u32,
    /// `test al,N; jne` 站。
    pub test_station: u32,
    /// `or eax,N` 站。
    pub or_station: u32,
    /// `mov [gate],eax` 回写站。
    pub writeback_station: u32,
    /// movups×3 行写站（row0/row1/row2＝槽首行/+0x10/+0x20）。
    pub movups_stations: [u32; 3],
}

/// 六门填充块（按门序 bit0→bit5；jne 目标＝下一 test 站＝跳过填充块，
/// 末块 jne 目标 `0x6f87ab92`＝迷宫尾 [`ST_MAZE_TAIL_BASE_A_LOAD`]）。
pub const GATE_FILL_BLOCKS: [GateFillBlock; 6] = [
    GateFillBlock {
        slot: 0,
        bit: 1,
        slot_addr: 0x6fbf_16b8,
        test_station: 0x6f87_aa4e,
        or_station: 0x6f87_aa59,
        writeback_station: 0x6f87_aa63,
        movups_stations: [0x6f87_aa5c, 0x6f87_aa6f, 0x6f87_aa7d],
    },
    GateFillBlock {
        slot: 1,
        bit: 2,
        slot_addr: 0x6fbf_16ec,
        test_station: 0x6f87_aa84,
        or_station: 0x6f87_aa8f,
        writeback_station: 0x6f87_aa99,
        movups_stations: [0x6f87_aa92, 0x6f87_aaa5, 0x6f87_aab3],
    },
    GateFillBlock {
        slot: 2,
        bit: 4,
        slot_addr: 0x6fbf_171c,
        test_station: 0x6f87_aaba,
        or_station: 0x6f87_aac5,
        writeback_station: 0x6f87_aacf,
        movups_stations: [0x6f87_aac8, 0x6f87_aadb, 0x6f87_aae9],
    },
    GateFillBlock {
        slot: 3,
        bit: 8,
        slot_addr: 0x6fbf_174c,
        test_station: 0x6f87_aaf0,
        or_station: 0x6f87_aafb,
        writeback_station: 0x6f87_ab05,
        movups_stations: [0x6f87_aafe, 0x6f87_ab11, 0x6f87_ab1f],
    },
    GateFillBlock {
        slot: 4,
        bit: 0x10,
        slot_addr: 0x6fbf_177c,
        test_station: 0x6f87_ab26,
        or_station: 0x6f87_ab31,
        writeback_station: 0x6f87_ab3b,
        movups_stations: [0x6f87_ab34, 0x6f87_ab47, 0x6f87_ab55],
    },
    GateFillBlock {
        slot: 5,
        bit: 0x20,
        slot_addr: 0x6fbf_17ac,
        test_station: 0x6f87_ab5c,
        or_station: 0x6f87_ab67,
        writeback_station: 0x6f87_ab71,
        movups_stations: [0x6f87_ab6a, 0x6f87_ab7d, 0x6f87_ab8b],
    },
];

/// 迷宫尾站 `mov ecx,0x6fbf16ec`（`0x6f87ab92`；＝第一直呼站 `0x6f0e3ad0` 的恒等源
/// 装填；门全置时末块 jne 直达此站）。imm32 站分类：恒等装卸/槽指针装填站（§G2
/// 地址归类在档、op 逐站命名沿留）。
pub const ST_MAZE_TAIL_BASE_A_LOAD: u32 = 0x6f87_ab92;

/// 条带体恒等基区（引擎管理器 BSS 区 `[0x6fbf16b8..0x6fbf17dc)`＋门旗
/// `[0x6fbf16e8]`；E13g §D：.data 未初始化尾＝BSS 零页〔文件映射尾 `0x6fbb8000`〕，
/// PE 文件零初始字节 ⇒ 产品缺省全零态＝字节级同形）。
///
/// 门旗＝六槽已填位图（bit0..bit5↔槽 0..5）；六槽各 48B＝12 f32，惰性恒等填充后
/// 平铺序列＝[1,0,0,0]×3 ＝ **3×4 列主序恒等**（[`matrix_point_xform`] 的 m[j·3+i]
/// 布局下 col0=(1,0,0)/col1=(0,1,0)/col2=(0,0,1)/平移列=(0,0,0)；摘要「恒等 3×4」
/// 语义值定谳，物理序列以 movups×3 同常量三写为准）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StripIdentityBasis {
    /// 门旗 `[0x6fbf16e8]`（已填位图；BSS 初值 0）。
    pub gate: u32,
    /// 六槽各 12 f32（BSS 零页形态：未填充＝零）。
    pub slots: [[f32; 12]; 6],
}

impl Default for StripIdentityBasis {
    fn default() -> Self {
        Self {
            gate: 0,
            slots: [[0.0f32; 12]; 6],
        }
    }
}

/// movups×3 恒等填充（EV2 §1.2/§1.5：同一 16B 常量 [`IDENT_ROW_CONST`] 三写
/// row0/row1/row2＝48B）。
fn fill_slot_identity(slot: &mut [f32; 12]) {
    slot[0..4].copy_from_slice(&IDENT_ROW_CONST);
    slot[4..8].copy_from_slice(&IDENT_ROW_CONST);
    slot[8..12].copy_from_slice(&IDENT_ROW_CONST);
}

// ── 恒等基装卸五站带钉实参（E-0295 事实㉑＋`e0313n` §2.2＋`e0313m` §2.3/§2.6） ──

/// 恒等源地址（E-0295 事实㉑「四站实参全＝静态恒等常量」；48B 矩阵值未字节 dump）。
pub const ADDR_IDENT_SRC_START: u32 = 0x6fbf_16b8;
/// 收尾基 B wrapper（`FUN_6f0e39e0`）恒等源（imm32 站 `0x6f87b0d5`）。
pub const ADDR_IDENT_SRC_END_BASE_B: u32 = 0x6fbf_16ec;
/// 收尾基 A wrapper（`FUN_6f0e3970`）恒等源（imm32 站 `0x6f87b0df`）。
pub const ADDR_IDENT_SRC_END_BASE_A: u32 = 0x6fbf_171c;
/// 第三恒等站源（`0x6f87b0e8 mov edx,0x6fbf177c`＋`0x6f87b0ed xor ecx,ecx`）。
pub const ADDR_IDENT_SRC_THIRD: u32 = 0x6fbf_177c;

/// 恒等站实参形态（寄存器指派只钉两站；未转录者不猜）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentityArgForm {
    /// 实参源地址在档；寄存器指派未转录（起始基 B 站 abb7／收尾两站 b0d9/b0e3）。
    SrcAddressPinned,
    /// `mov ecx,<src>`（`0x6f87abbd` 钉，FHRES-EV §B「基 A 写 thunk」）。
    MovEcxSrc,
    /// `mov edx,<src>; xor ecx,ecx`（`0x6f87b0e8`/`0x6f87b0ed` 钉，e0313m §2.3）。
    MovEdxXorEcx,
}

/// 恒等基装卸站（25 站序内 seq 定位；journal 中以
/// [`LightningStripEvent::IdentityBasis`] 取代该 seq 的普通站事件）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdentityBasisOp {
    /// 25 站序内序号（0 起）。
    pub seq: u8,
    /// 站址。
    pub station: u32,
    /// wrapper callee。
    pub callee: u32,
    /// 恒等源地址。
    pub src: u32,
    /// 实参形态。
    pub arg_form: IdentityArgForm,
}

pub const IDENTITY_BASIS_OPS: [IdentityBasisOp; 5] = [
    IdentityBasisOp {
        seq: 3,
        station: 0x6f87_abb7,
        callee: FN_BASE_B_WRAPPER,
        src: ADDR_IDENT_SRC_START,
        arg_form: IdentityArgForm::SrcAddressPinned,
    },
    IdentityBasisOp {
        seq: 4,
        station: 0x6f87_abc1,
        callee: FN_BASE_A_WRAPPER,
        src: ADDR_IDENT_SRC_START,
        arg_form: IdentityArgForm::MovEcxSrc,
    },
    IdentityBasisOp {
        seq: 22,
        station: 0x6f87_b0d9,
        callee: FN_BASE_B_WRAPPER,
        src: ADDR_IDENT_SRC_END_BASE_B,
        arg_form: IdentityArgForm::SrcAddressPinned,
    },
    IdentityBasisOp {
        seq: 23,
        station: 0x6f87_b0e3,
        callee: FN_BASE_A_WRAPPER,
        src: ADDR_IDENT_SRC_END_BASE_A,
        arg_form: IdentityArgForm::SrcAddressPinned,
    },
    IdentityBasisOp {
        seq: 24,
        station: 0x6f87_b0ef,
        callee: FN_THIRD_IDENTITY,
        src: ADDR_IDENT_SRC_THIRD,
        arg_form: IdentityArgForm::MovEdxXorEcx,
    },
];

// ── 提交骨架 journal 与入口 ──

/// 变换后端点对（E13e §B 分派协议：**两 3D 端点全 6 浮点含 z**）。
///
/// 引擎出参预置：调用前两端点全值已装入出参缓冲（装填站 0x6f87a9f2 movq start.xy／
/// `ST_Z_BUFFER_LOAD_START` start.z／0x6f87aa11 movq end.xy／`ST_Z_BUFFER_LOAD_END`
/// end.z）⇒ 产品以记录现值预置 [`StripEndpointPair`] 后交 resolver。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StripEndpointPair {
    /// 出参 edx=&[esp+0x3c]：start 全 3 浮点（x,y@0x3c..0x44＋z@0x44；
    /// 写回 `0x6f87aa29 movq [edi]`＋`0x6f87aa33 mov [edi+8]`）。
    pub start: [f32; 3],
    /// 出参栈参=&[esp+0x30]：end 全 3 浮点（x,y@0x30..0x38＋z@0x38；
    /// 写回 `0x6f87aa3a movq [edi+0xc]`＋`0x6f87aa3f mov [edi+0x14]`）。
    pub end: [f32; 3],
}

impl Default for StripEndpointPair {
    fn default() -> Self {
        Self {
            start: [0.0; 3],
            end: [0.0; 3],
        }
    }
}

/// 条带端点变换 resolver（显式注入口径，**非引擎复刻**）。
///
/// 引擎回调＝`[rec+0x84]` 函数指针＋`[rec+0x88]` ctx，分派站 `0x6f87aa1d call esi`
/// （ecx=ctx，edx/栈=两端点出参缓冲；**resolver 契约＝就地变换全 6 浮点含 z**，
/// E13e §B）；回调体外部安装（柄壳族 `FUN_6f76f5a0` 经 `FUN_6f87b200` 装配）且实现体
/// 体未 dump（EV2 §E 越证面沿留）＝业务未定谳 ⇒ 产品以本 resolver 承载「token/ctx
/// →变换后 3D 端点对」的解析，由调用方显式注入。token 置位而 resolver 不产值＝
/// [`LightningStripEvent::CallbackDispatchAbsentBody`] 登记缺席。
pub type StripEndpointResolver<'r> = dyn FnMut(u32, u32, &mut StripEndpointPair) + 'r;

/// 条带提交 journal 事件（站址/钉值机械引用）。
#[derive(Debug, Clone, PartialEq)]
pub enum LightningStripEvent {
    /// 旗表 0 跳过（壳站 `0x6f87b114 cmp [eax+esi*4],0; je`；＝记录 `active=false`）。
    RecordSkipped { index: usize },
    /// 逐记录提交体入口。
    RecordBegin { index: usize },
    /// 回调空→跳过分派直达门（`0x6f87a9e9 je 0x6f87aa49`）。
    CallbackSkip { index: usize },
    /// 回调分派＋产品 resolver 命中：变换后 x,y 写回两 movq 面＋脏位回置。
    CallbackDispatch { index: usize, token: u32, ctx: u32 },
    /// token 置位而产品无变换体＝引擎回调体未 dump＝缺席登记（不写回、不清脏）。
    CallbackDispatchAbsentBody { index: usize, token: u32, ctx: u32 },
    /// 门旗读站（`0x6f87aa49 mov eax,[0x6fbf16e8]`；每记录体调用各读一次＝全镜像
    /// 值站唯一读站，EV2 §1.4）。
    GateRead { value: u32 },
    /// 门位填充（E13e §A：位 0 未填→movups×3 填 48B＋or 置位回写；块静态结构见
    /// [`GATE_FILL_BLOCKS`]；每块一次、填后永跳）。
    GateFill {
        /// 槽序（bit0..bit5 ↔ 槽 0..5）。
        slot: usize,
        /// 门旗位。
        bit: u32,
        /// 槽首行写址（48B）。
        slot_addr: u32,
    },
    /// 有序直呼站 trace（迷宫后完整直呼路径＝摘要 §2.1 全 25 站）。
    StationCall { seq: u8, station: u32, callee: u32 },
    /// 恒等基装卸站（带钉源地址；取代该 seq 的普通站事件）。
    IdentityBasis {
        seq: u8,
        station: u32,
        callee: u32,
        src: u32,
        arg_form: IdentityArgForm,
    },
    /// 逐记录提交体出口。
    RecordEnd { index: usize },
}

/// 一次 `submit_strips` 的观察报告。
#[derive(Debug, Clone, Default)]
pub struct StripSubmitReport {
    /// 门旗末值（submit 收尾时基区 [`StripIdentityBasis::gate`]；逐记录读值在
    /// journal `GateRead` 事件上）。
    pub gate_value: u32,
    /// 逆序访问的记录下标（壳 `[mgr+4]` 计数逆序 dec 面）。
    pub visited: Vec<usize>,
    /// 旗表 0 跳过的记录下标。
    pub skipped: Vec<usize>,
    /// 本帧 journal（壳→逐记录骨架→25 站 trace）。
    pub journal: Vec<LightningStripEvent>,
}

/// 恒等装卸站查表（seq → 带钉实参）。
fn identity_op_at(seq: usize) -> Option<&'static IdentityBasisOp> {
    IDENTITY_BASIS_OPS.iter().find(|op| op.seq as usize == seq)
}

/// **管理器条带绘制壳 `FUN_6f87b100`**（E13b；与每帧壳 `FUN_6f87b640` 同族布局）：
/// `[mgr+4]` 计数**逆序 dec** 遍历 i=count−1→0；`[mgr+0x28]` 旗表 0 跳过
/// （`0x6f87b114 cmp [eax+esi*4],0; je`＝记录 `active=false`）；`[mgr+8]` 记录数组
/// 逐条 `call 0x6f87a9d0`（站 `0x6f87b120`）。引擎驱动宿主＝wf 走查体 vt 槽 12
/// op0x14 面沿留（本函数零 bin 接线）。
///
/// **每记录提交体骨架 `FUN_6f87a9d0`**（E13b/E13d/E13e/E13f/E13g 消费；只承载已定谳
/// 机制/数据面）：①回调分派段（token≠0→出参预置＋resolver 命中→写回五站
/// {x,y movq×2＋z mov×2＋脏位}；token=0→跳过）；②门旗读站；③六槽惰性恒等填充门序
/// （位 0→填 48B 恒等＋or 置位回写＝「填一次永跳」）；④有序 25 站 trace（恒等装卸
/// 站带钉）。resolver 契约＝变换两 3D 端点全 6 浮点含 z（E13e §B）。
pub fn submit_strips(
    records: &mut [LightningRecord],
    basis: &mut StripIdentityBasis,
    mut resolve: Option<&mut StripEndpointResolver<'_>>,
) -> StripSubmitReport {
    let mut report = StripSubmitReport::default();
    // 壳 FUN_6f87b100：[mgr+4] 计数逆序 dec（count−1→0）
    for i in (0..records.len()).rev() {
        // [mgr+0x28] 旗表 0 跳过（0x6f87b114 je 0x6f87b125）
        if !records[i].active {
            report
                .journal
                .push(LightningStripEvent::RecordSkipped { index: i });
            report.skipped.push(i);
            continue;
        }
        report
            .journal
            .push(LightningStripEvent::RecordBegin { index: i });
        // ①回调分派段（0x6f87a9e1..0x6f87aa42；体内间接 call 恰 1 站 0x6f87aa1d）
        let token = records[i].strip_callback;
        let ctx = records[i].strip_callback_ctx;
        if token == 0 {
            // 0x6f87a9e7 test esi,esi / 0x6f87a9e9 je 0x6f87aa49（跳过分派直达门）
            report
                .journal
                .push(LightningStripEvent::CallbackSkip { index: i });
        } else {
            match resolve.as_deref_mut() {
                Some(resolver) => {
                    // 出参预置（装填站 0x6f87a9f2 movq start.xy／0x6f87a9fc start.z／
                    // 0x6f87aa11 movq end.xy／0x6f87aa03 end.z）：两端点全 6 浮点
                    // 先装入出参缓冲再交回调变换
                    let mut pair = StripEndpointPair {
                        start: records[i].start,
                        end: records[i].end,
                    };
                    resolver(token, ctx, &mut pair);
                    // 写回面＝记录基五站 {0x0,0x8,0xc,0x14,0x48}（EV2 §1.3 完备枚举）：
                    // 两 movq（0x6f87aa29 [rec..+8) / 0x6f87aa3a [rec+0xc..+0x14)）＝
                    // start/end.x,y＋两 mov z 写回（0x6f87aa33 [rec+8]／0x6f87aa3f
                    // [rec+0x14]）＋脏位回置
                    records[i].start[0] = pair.start[0];
                    records[i].start[1] = pair.start[1];
                    records[i].start[2] = pair.start[2];
                    records[i].end[0] = pair.end[0];
                    records[i].end[1] = pair.end[1];
                    records[i].end[2] = pair.end[2];
                    // 0x6f87aa42 mov dword [edi+0x48],1（脏位回置⇒下一帧每帧体重生成）
                    records[i].dirty = true;
                    report.journal.push(LightningStripEvent::CallbackDispatch {
                        index: i,
                        token,
                        ctx,
                    });
                }
                None => {
                    // token 置位而产品无变换体＝引擎回调体未 dump＝缺席登记
                    report
                        .journal
                        .push(LightningStripEvent::CallbackDispatchAbsentBody {
                            index: i,
                            token,
                            ctx,
                        });
                }
            }
        }
        // ②门旗读站（0x6f87aa49 mov eax,[0x6fbf16e8]）＝每记录体调用各读一次
        // （EV2 §1.4：全镜像值站唯一读站）
        let read = basis.gate;
        report
            .journal
            .push(LightningStripEvent::GateRead { value: read });
        // ③六槽惰性恒等填充门序（E13e §A；0x6f87aa4e..0x6f87ab92）：位 1 已填→jne
        // 跳过；位 0→movups×3 填 48B 恒等＋or 置位＋回写门旗（eax 寄存器流＝读值
        // 起步逐块 or 累积、每块回写一次；全段零 and 清位站＝填一次永跳）
        let mut eax = read;
        for block in GATE_FILL_BLOCKS.iter() {
            if eax & block.bit != 0 {
                continue; // test al,N; jne（位 1 已填＝跳过填充块）
            }
            fill_slot_identity(&mut basis.slots[block.slot]);
            eax |= block.bit; // or eax,N（0x6f87aa59 族）
            basis.gate = eax; // mov [0x6fbf16e8],eax（0x6f87aa63 族回写站）
            report.journal.push(LightningStripEvent::GateFill {
                slot: block.slot,
                bit: block.bit,
                slot_addr: block.slot_addr,
            });
        }
        // 迷宫尾站 0x6f87ab92 mov ecx,0x6fbf16ec（恒等源装填）→第一直呼站 seq0
        // ④有序 25 直呼站 trace（摘要 §2.1 完整直呼路径；恒等装卸五站带钉源地址）
        for (seq, st) in STRIP_BODY_STATIONS.iter().enumerate() {
            let seq = seq as u8;
            if let Some(op) = identity_op_at(seq as usize) {
                report.journal.push(LightningStripEvent::IdentityBasis {
                    seq,
                    station: op.station,
                    callee: op.callee,
                    src: op.src,
                    arg_form: op.arg_form,
                });
            } else {
                report.journal.push(LightningStripEvent::StationCall {
                    seq,
                    station: st.station,
                    callee: st.callee,
                });
            }
        }
        report
            .journal
            .push(LightningStripEvent::RecordEnd { index: i });
        report.visited.push(i);
    }
    report.gate_value = basis.gate;
    report
}

// ── 顶点数学叶体双体转录（E13f；EV2 §4 全转录对拍 REA job ev_3a23c002…/ev_cad0beeb…） ──

/// **`FUN_6f1aa530(out=ECX, v=EDX, m=[esp+4])`**＝3×4 列主序矩阵×点含平移（E13f；
/// 体 [0x6f1aa530, 0x6f1aa5cd) 158 B，callees 空表双证，返回 EAX=out，RET 4）：
/// `out[i] = Σ_j m[j·3+i]·v[j] + m[9+i]`（i=0..2；第四列 m[9..11]＝平移，
/// E-0265 在档公式逐项对合）。
///
/// **累加序照抄体转录**（EV2 §4 全转录；j=1 项先行——i=0 段 `0x6f1aa54b
/// movss xmm1,[eax+0xc]`；i=1/2 段 j=0 项先行，单加法对 IEEE 可交换＝位型恒等，
/// 统一 j1 先形式）：`out[i] = ((m[3+i]·v1 + m[i]·v0) + m[6+i]·v2) + m[9+i]`
/// （通式 m[j·3+i]：j=0→m[i]、j=1→m[3+i]、j=2→m[6+i]）。
///
/// 条带体绘制中段 4×call（站 0x6f87ac67/acad/af44/af8f）指向本体；各调用点的
/// 操作数（矩阵/向量实例）未定谳＝不接线不猜测（缺席登记面）。
pub fn matrix_point_xform(v: &[f32; 3], m: &[f32; 12]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        let acc = m[3 + i] * v[1] + m[i] * v[0];
        let acc = acc + m[6 + i] * v[2];
        out[i] = acc + m[9 + i];
    }
    out
}

/// **`FUN_6f1ab2d0(M=ECX, v=[esp+4])`**＝平移列累加＝T(v)·M 复合的平移增量式
/// （E13f；体 [0x6f1ab2d0, 0x6f1ab365) 150 B，写站恰 [ecx+0x24/0x28/0x2c] 三条
/// ＝M[9..11]，RET 4；E-0235『平移列+=M·v』／E-0302『M←T(−P)·M 内联同体』对合）：
/// `M[9+i] += Σ_j M[j·3+i]·v[j]`，累加序与 [`matrix_point_xform`] 同形
/// （体转录 `0x6f1ab2d6 movss xmm1,[ecx+0xc]` 族 j1 先：
/// `M[9+i] = ((M[3+i]·v1 + M[i]·v0) + M[6+i]·v2) + M[9+i]`）。
///
/// 基九元 M[0..9] 零触碰；域分立双模型注记：`game_hud::minimap` 对同址体持
/// E-0333 语义级模型（经 FUN_6f0d0c20 复合的状态块视图），本模块＝e0313o 体级
/// 逐指令位型——收敛评估归重复点欠账登记（不改他窗文件）。条带体绘制尾段
/// 1×call（站 0x6f87b041）指向本体，操作数未定谳不接线。
pub fn translate_column_accum(m: &mut [f32; 12], v: &[f32; 3]) {
    for i in 0..3 {
        let acc = m[3 + i] * v[1] + m[i] * v[0];
        let acc = acc + m[6 + i] * v[2];
        m[9 + i] = acc + m[9 + i];
    }
}

// ── E13g 注记升级锚（EV2 §2/§3；装配谱外成员与柄壳族） ──

/// 记录级 `[rec+0x18]` f32 setter `FUN_6f87b1b0`（24 B；AvgSegLen setter＝域偏移
/// 补钉 +0x18 与 `LightningRecord::avg_seg_len` 在档对合；写站 `0x6f87b1b8`
/// `movss [ecx+0x18],xmm0`＋**自带置脏** `0x6f87b1bd mov [ecx+0x48],1`）。
pub const FN_SETTER_ASL_18: u32 = 0x6f87_b1b0;
/// 记录级 `[rec+0x38]` dword setter `FUN_6f87b1d0`（16 B；**无置脏站**；域业务名
/// 未定谳＝§G5 沿留，产品不建模）。
pub const FN_SETTER_38_REC: u32 = 0x6f87_b1d0;
/// 索引级 `[rec+0x38]` setter `FUN_6f87b1e0`（22 B；`[mgr+8]` 数组按栈参取记录；
/// sister 柄壳 `FUN_6f76f580` callee＝`0x6f76f593`）。
pub const FN_SETTER_38_INDEXED: u32 = 0x6f87_b1e0;
/// resolver 纯转发柄壳 `FUN_6f76f5a0`（24 B；E13e/EV2 §3：`push [ebp+8]` ctx→
/// 第三参＋push edx＋push ecx 透传→getter `FUN_6f766760`→`call FUN_6f87b200`
/// 索引式装配→ret 4＝实参链 (ecx=记录索引, edx=callback, 栈=ctx)）。
pub const FN_RESOLVER_SHELL: u32 = 0x6f76_f5a0;
/// sister 柄壳 `FUN_6f76f580`（28 B；(ecx=索引, [esp+4]=值)→`call FUN_6f87b1e0`
/// 索引级 setter；E8 caller 恰 2 站 0x6f1f5e76/0x6f6b2ba2）。
pub const FN_SISTER_SHELL: u32 = 0x6f76_f580;
/// .data 文件映射尾 VA（E13g §D：rawsz 0x5f000＜vsize 0xa163c ⇒ 基区
/// `[0x6fbf16b8..0x6fbf17dc)` 全在未初始化尾＝BSS 零页，e0300 增补十七先例同类）。
pub const DATA_RAW_TAIL_VA: u32 = 0x6fbb_8000;

// ── E13h 六槽消费序三角角色（SPLAT-STRIP-EV3 §A/§C；SLOT_ROLES＋保存/装载/卸载
//    站表；不接线——绘制段装配消费体＝条带体自身，产品工作阵建模归运行期接线窗） ──

/// 六槽角色（EV3 §A 定谳：恒等源/保存槽/工作阵三角分派）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StripSlotRole {
    /// 恒等源：装载基 A/B 的真值源（迷宫恒等填充对它系真值写入）。
    IdentitySource,
    /// 保存槽：状态前段保存设备态、恢复段回载（迷宫恒等填充＝每次提交被保存值
    /// 覆写的死填充）。
    SaveSlot {
        /// 被保存的设备域 ctx 偏移基（基 B=0x16c／基 A=0x13c／矩阵槽带=0x1a4）。
        device_domain: u32,
    },
    /// 工作阵：绘制段写入的顶点变换/纹理平移阵（恒等初值被同段覆写）。
    WorkMatrix {
        /// 装配来源槽地址（slot3←slot2 `0x6fbf171c`；slot5←slot0 `0x6fbf16b8`）。
        source_slot: u32,
    },
}

/// 六槽消费序角色表（槽序 bit0..bit5 ↔ 槽 0..5；槽地址＝[`GATE_FILL_BLOCKS`]
/// `slot_addr` 对合）。EV3 §A 定谳：174c/17ac「非迷宫域零读站」＝EV2 §2.2 普查名单
/// 漏两址勘正——两槽在迷宫域零站成立，但绘制段各有写站与实参站（消费体＝条带体自身）。
pub const SLOT_ROLES: [StripSlotRole; 6] = [
    // slot0 `0x6fbf16b8`：恒等源（abb2/abb7→vt+0x54 装载基 B；abbc/abc1→vt+0x50 装载基 A）
    StripSlotRole::IdentitySource,
    // slot1 `0x6fbf16ec`：设备基 B（ctx+0x16c）保存槽
    StripSlotRole::SaveSlot {
        device_domain: 0x16c,
    },
    // slot2 `0x6fbf171c`：设备基 A（ctx+0x13c）保存槽
    StripSlotRole::SaveSlot {
        device_domain: 0x13c,
    },
    // slot3 `0x6fbf174c`：顶点变换工作阵（←slot2；`0x6f87abdd push`＝FUN_6f1aa530 栈参 m）
    StripSlotRole::WorkMatrix {
        source_slot: 0x6fbf_171c,
    },
    // slot4 `0x6fbf177c`：设备矩阵槽带 idx0（ctx+0x1a4+idx·0x40B）保存槽
    StripSlotRole::SaveSlot {
        device_domain: 0x1a4,
    },
    // slot5 `0x6fbf17ac`：纹理平移阵工作槽（←slot0 拷贝＋FUN_6f1ab2d0→vt+0x5c 卸载）
    StripSlotRole::WorkMatrix {
        source_slot: 0x6fbf_16b8,
    },
];

/// slot3 `0x6fbf174c` 全镜像值站恰 6（EV3 §1 普查：ab01 迷宫 movups 写＋abd9 绘制段
/// movdqu 行 0 写＋abde/ac9c/af40/af4a push imm 实参站）。
pub const SLOT3_ADDR: u32 = 0x6fbf_174c;
pub const SLOT3_CENSUS_STATIONS: [u32; 6] = [
    0x6f87_ab01,
    0x6f87_abd9,
    0x6f87_abde,
    0x6f87_ac9c,
    0x6f87_af40,
    0x6f87_af4a,
];
/// slot4 `0x6fbf177c` 全镜像值站恰 3（ab37 迷宫写＋aba7 保存装填＋b0e9 恢复装填；
/// EV2 §2.2 ARG_177C 在档对合）。
pub const SLOT4_ADDR: u32 = 0x6fbf_177c;
pub const SLOT4_CENSUS_STATIONS: [u32; 3] = [0x6f87_ab37, 0x6f87_aba7, 0x6f87_b0e9];
/// slot5 `0x6fbf17ac` 全镜像值站恰 4（ab6d 迷宫写＋aff0 装填＋b017 movdqu 写＋
/// b047 卸载装填）。
pub const SLOT5_ADDR: u32 = 0x6fbf_17ac;
pub const SLOT5_CENSUS_STATIONS: [u32; 4] = [0x6f87_ab6d, 0x6f87_aff0, 0x6f87_b017, 0x6f87_b047];

/// 保存/装载/卸载站 op 命名（EV3 §3 站表十站；`load_station`＝mov imm32 指令起点，
/// `call_station`＝[`STRIP_BODY_STATIONS`] seq 对合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotStateOp {
    /// mov imm32 起点（槽指针装填指令地址）。
    pub load_station: u32,
    /// call 站（wrapper/直呼 callee 调用点）。
    pub call_station: u32,
    /// callee。
    pub callee: u32,
    /// 操作槽地址。
    pub slot_addr: u32,
    /// op 语义（EV3 §3 站表原句）。
    pub op: &'static str,
}

/// 站间 mov 十站命名表（EV3 §C：前段五站＋slot5 装配两站＋恢复三站；b008＝b007
/// `mov ecx,0x6fbf16b8` 的 imm 起点＝恒等源站〔属 abb2 站；EV2 已按地址归类、EV3 补
/// op 语义〕）。前段 mov imm32 站恰 5＝互斥完备（[`FRONT_SEGMENT_STATIONS`]）。
pub const SLOT_STATE_OPS: [SlotStateOp; 10] = [
    SlotStateOp {
        load_station: 0x6f87_ab92,
        call_station: 0x6f87_ab97,
        callee: 0x6f0e_3ad0,
        slot_addr: ADDR_IDENT_SRC_END_BASE_B,
        op: "设备基 B 保存→slot1（直呼 FUN_6f0e73c0，ctx+0x16c）",
    },
    SlotStateOp {
        load_station: 0x6f87_ab9c,
        call_station: 0x6f87_aba1,
        callee: 0x6f0e_3a00,
        slot_addr: ADDR_IDENT_SRC_END_BASE_A,
        op: "设备基 A 保存→slot2（直呼 FUN_6f0e7340，ctx+0x13c）",
    },
    SlotStateOp {
        load_station: 0x6f87_aba6,
        call_station: 0x6f87_abad,
        callee: 0x6f0e_39f0,
        slot_addr: ADDR_IDENT_SRC_THIRD,
        op: "矩阵槽带 0 保存→slot4（直呼 FUN_6f0e7260，ctx+0x1a4）",
    },
    SlotStateOp {
        load_station: 0x6f87_abb2,
        call_station: 0x6f87_abb7,
        callee: FN_BASE_B_WRAPPER,
        slot_addr: ADDR_IDENT_SRC_START,
        op: "恒等装载→设备基 B（vt+0x54）",
    },
    SlotStateOp {
        load_station: 0x6f87_abbc,
        call_station: 0x6f87_abc1,
        callee: FN_BASE_A_WRAPPER,
        slot_addr: ADDR_IDENT_SRC_START,
        op: "恒等装载→设备基 A（vt+0x50）",
    },
    SlotStateOp {
        load_station: 0x6f87_afef,
        call_station: 0x6f87_b041,
        callee: 0x6f1a_b2d0,
        slot_addr: SLOT5_ADDR,
        op: "平移列累加（纹理平移阵）＝translate_column_accum 装配（slot5）",
    },
    SlotStateOp {
        load_station: 0x6f87_b046,
        call_station: 0x6f87_b04d,
        callee: FN_THIRD_IDENTITY,
        slot_addr: SLOT5_ADDR,
        op: "vt+0x5c 槽带装载（slot5 卸载）",
    },
    SlotStateOp {
        load_station: 0x6f87_b0d4,
        call_station: 0x6f87_b0d9,
        callee: FN_BASE_B_WRAPPER,
        slot_addr: ADDR_IDENT_SRC_END_BASE_B,
        op: "基 B 恢复（vt+0x54，←slot1）",
    },
    SlotStateOp {
        load_station: 0x6f87_b0de,
        call_station: 0x6f87_b0e3,
        callee: FN_BASE_A_WRAPPER,
        slot_addr: ADDR_IDENT_SRC_END_BASE_A,
        op: "基 A 恢复（vt+0x50，←slot2）",
    },
    SlotStateOp {
        load_station: 0x6f87_b0e8,
        call_station: 0x6f87_b0ef,
        callee: FN_THIRD_IDENTITY,
        slot_addr: ADDR_IDENT_SRC_THIRD,
        op: "vt+0x5c 槽带 0 恢复（←slot4）",
    },
];

/// 状态前段保存/装载五站 imm32 起点恰 5（EV3 §C 互斥完备断言面：
/// [0x6f87ab92, 0x6f87abc6)＝保存三站＋恒等装载两站）。
pub const FRONT_SEGMENT_STATIONS: [u32; 5] = [
    0x6f87_ab92,
    0x6f87_ab9c,
    0x6f87_aba6,
    0x6f87_abb2,
    0x6f87_abbc,
];

/// slot3 工作阵拷贝链三行（EV3 §1.2：movdqu slot2 三行 `0x6fbf171c/172c/173c`→
/// slot3 `0x6fbf174c/175c/176c`＝保存的基 A 阵复制→条带顶点按保存的基 A 阵变换
/// 〔设备基已先置恒等〕）。
pub const SLOT3_COPY_ROWS: [(u32, u32); 3] = [
    (0x6f87_abc6, 0x6f87_abd5), // 171c→174c 行 0
    (0x6f87_abe2, 0x6f87_abea), // 172c→175c 行 1
    (0x6f87_abf2, 0x6f87_abfa), // 173c→176c 行 2
];
/// `push 0x6fbf174c`（EV3 §1.2 站 0x6f87abdd＝[`matrix_point_xform`] 栈参 m＝顶点
/// 变换矩阵；af3f/af49 循环内同参复用）。
pub const ST_SLOT3_M_PUSH: u32 = 0x6f87_abdd;

/// slot5 纹理平移阵装配链锚（EV3 §1.3 [0x6f87afc7, 0x6f87b052)；除数门真值表已由
/// EV4 §B 定谳＝[`tex_divisor`]，本窗 §2.1 装配段全转录消费）。链序＝除数门
/// （ucomiss [esi+0x40] TexCoordScale vs 0.0f→lahf/test ah,0x44/jp→替换支 1.0f）→
/// 相位 `[esi+0x7c]` ÷除数→slot5←slot0 三行 movdqu（b004/b01b/b031→b013/b029/b039）→
/// v=(&[esp+0x3c]) z/pad 清零→相位取负（xorps −0.0 mask）存 `[esp+0x40]`→
/// [`translate_column_accum`]→vt+0x5c 卸载。
pub const ST_TEX_DIVISOR_UCOMISS: u32 = 0x6f87_afcc;
/// 除数替换支 `movss xmm0,[0x6f950d8c]`（=1.0f）。
pub const ST_TEX_DIVISOR_SUBST_1: u32 = 0x6f87_afd9;
/// 相位装载 `movss xmm1,[esi+0x7c]`。
pub const ST_TEX_PHASE_LOAD: u32 = 0x6f87_afe1;
/// 相位除法 `divss xmm1,xmm0`。
pub const ST_TEX_PHASE_DIV: u32 = 0x6f87_afea;
/// 平移向量 v z 槽清零 `[esp+0x44]=0`。
pub const ST_TEX_V_CLEAR_Z: u32 = 0x6f87_aff4;
/// 平移向量 v pad 清零 `[esp+0x48]=0`。
pub const ST_TEX_V_CLEAR_PAD: u32 = 0x6f87_affc;
/// 相位取负 `xorps xmm1,[0x6f95a590]`（−0.0×4 lane mask）。
pub const ST_TEX_PHASE_NEG: u32 = 0x6f87_b00c;
/// 取负相位存 v.y `movss [esp+0x40],xmm1`。
pub const ST_TEX_PHASE_STORE: u32 = 0x6f87_b023;
/// 平移向量 v 缓冲基 `[esp+0x3c]`＝(变换后 start.x〔EV2 §B 出参缓冲残留〕, −uv 相位, 0)。
pub const TEX_TRANSLATE_V_BUF: u32 = 0x3c;

// ── E13n slot5 除数门真值表＋装配段转录（SPLAT-STRIP-EV4 §B；EV3 §A 记法勘正采纳） ──

/// 除数门 lahf 站 `0x6f87afd3`（`9f`；AH bit6=ZF/bit2=PF/bit0=CF）。
pub const ST_TEX_DIVISOR_LAHF: u32 = 0x6f87_afd3;
/// 除数门 `test ah,0x44` 站 `0x6f87afd4`（`f6c444`＝ZF|PF 位合取）。
pub const ST_TEX_DIVISOR_TEST44: u32 = 0x6f87_afd4;
/// 除数门 `jp 0x6f87afe1` 站 `0x6f87afd7`（`7a08`＝跳过重载＝保原值）。
pub const ST_TEX_DIVISOR_JP: u32 = 0x6f87_afd7;
/// slot5←slot0 恒等三行 movdqu（EV4 §2.1/§2.3：源行/装载站/存储站/目标行；
/// 16b8/16c8/16d8→17ac/17bc/17cc）。
pub const SLOT5_IDENT_COPY_ROWS: [(u32, u32, u32, u32); 3] = [
    (0x6fbf_16b8, 0x6f87_b004, 0x6f87_b013, 0x6fbf_17ac),
    (0x6fbf_16c8, 0x6f87_b01b, 0x6f87_b029, 0x6fbf_17bc),
    (0x6fbf_16d8, 0x6f87_b031, 0x6f87_b039, 0x6fbf_17cc),
];

/// **slot5 除数门真值表转录**（E13n；EV4 §2.2 lahf/test ah,0x44/jp 四 outcome 机械
/// 真值表，站 [`ST_TEX_DIVISOR_UCOMISS`]..[`ST_TEX_DIVISOR_JP`]）：ucomiss
/// TexCoordScale,0.0f → lahf → `test ah,0x44` → jp＝popcount(ah&0x44) 偶则跳（跳过
/// 重载＝保原值）：有序>支（AH&0x44=0x00 偶）→保原值；有序<支（CF1→0x00 偶）→
/// 保原值；有序=支 ±0.0（ZF1→0x40 奇）→**替换 1.0f**（[`ST_TEX_DIVISOR_SUBST_1`]）；
/// 无序 NaN（0x44 偶）→保原值。定谳＝`den = (TexCoordScale==±0.0f)?1.0f:
/// TexCoordScale`（C 比较语义 NaN==0 为假 ⇒ 保 NaN；除零守卫惯用法）。EV3 §A
/// 「无序(NaN)保原值/其余替换 1.0f」压缩记法对有序非零两支读反＝勘正采纳（机械
/// 真值表为准，W3 勘正候选②闭合）。
pub fn tex_divisor(tex_coord_scale: f32) -> f32 {
    if tex_coord_scale == 0.0 {
        // 有序等值支恰 ±0.0f 两态＝替换臂（afd9 movss xmm0,[0x6f950d8c]=1.0f）
        1.0
    } else {
        // 保原值臂＝{有序> ∪ 有序< ∪ 无序}（jp 取→afe1 前不重装 xmm0）
        tex_coord_scale
    }
}

/// **slot5 纹理平移阵装配转录**（E13n；EV4 §2.1 装配段 [0x6f87afc6, 0x6f87b04f)）：
/// ①slot5←slot0 恒等三行 movdqu（[`SLOT5_IDENT_COPY_ROWS`]）；②相位 `[esi+0x7c]`
/// ÷除数（[`tex_divisor`] 真值表；[`ST_TEX_PHASE_LOAD`]／[`ST_TEX_PHASE_DIV`]）；
/// ③v≡start 出参缓冲 `[esp+0x3c]` 就地改写＝x 保留 start.x／y←−相位（b023，
/// xorps −0.0 mask 符号翻转）／z←0（[`ST_TEX_V_CLEAR_Z`]）／第 4 dword 清零
/// （[`ST_TEX_V_CLEAR_PAD`]）→[`translate_column_accum`]（[`ST_SLOT3_M_PUSH`] 族外
/// 站 0x6f87b041，M=slot5）。返回后调用方按链序续走 vt+0x5c 槽带卸载。
pub fn slot5_texture_phase_matrix(
    slot0: &[f32; 12],
    slot5: &mut [f32; 12],
    start_x: f32,
    tex_coord_scale: f32,
    uv_phase: f32,
) {
    *slot5 = *slot0; // b004/b01b/b031→b013/b029/b039 恒等三行 movdqu
    let phase = uv_phase / tex_divisor(tex_coord_scale); // afe1/afea（真值表除数）
    let v = [start_x, -phase, 0.0]; // [esp+0x3c]=start.x 残留／0x40=−相位／0x44=0
    translate_column_accum(slot5, &v); // b041 call FUN_6f1ab2d0（pad 0x48=0 不入参）
}

// ── E13i sqrt 调用语境与条带 quad 半宽基（SPLAT-STRIP-EV3 §D） ──

/// 条带体内 sqrt 调用站恰 1（0x6f87ad13＝[`STRIP_BODY_STATIONS`] seq7；thunk E8 全库
/// caller 普查＝CRT 通用 sqrt thunk 全图共用〔摘要 §4.1 机械计数 173 站；档面 §D
/// 「150 站」＝转录笔误候选，以摘要为准〕——「唯一导入触点」读法勘正＝导入表项唯一
/// ≠调用站唯一）。
pub const STRIP_SQRT_STATION: u32 = 0x6f87_ad13;
/// sqrt IAT 槽 `[0x6f94e424]`（＝[`SQRT_IMPORT_TARGET`]；在档 thunk 0x6f771f7a
/// `ff2524e4946f` re-pin）。
pub const SQRT_IAT_SLOT: u32 = 0x6f94_e424;
/// sqrt 语境转录窗口（EV3 §D [0x6f87acb1, 0x6f87ada8)；ada8 以远＝体尾段
/// **[`STRIP_TAIL_BEGIN`, [`STRIP_TAIL_END`) 已由 E13ab/EV6 §E 转录闭合**
/// （[`TAIL_STATION_ROLES`] 十二站表），不再是缺席面）。
pub const SQRT_CONTEXT_BEGIN: u32 = 0x6f87_acb1;
pub const SQRT_CONTEXT_END: u32 = 0x6f87_ada8;
/// 0.001f 守卫常量 `[0x6f956678]`（位型 `6f12833a`＝LE 0x3A83126F；jbe＝CF|ZF
/// 含无序→NaN len 走退化支）。
pub const ADDR_SQRT_GUARD_0_001: u32 = 0x6f95_6678;
/// f32 常量带锚（EV3 §D）：1.0f=`[0x6f950d8c]`／0.5f=`[0x6f950d88]`／0.0f=
/// `[0x6f950d84]`／255.0f=`[0x6f956ab0]`（SetLightningColor 打包常量对合）／
/// −0.0 mask=`[0x6f95a590]`（00000080×4 lane）。
pub const ADDR_F32_1_0: u32 = 0x6f95_0d8c;
pub const ADDR_F32_0_5: u32 = 0x6f95_0d88;
pub const ADDR_F32_0_0: u32 = 0x6f95_0d84;
pub const ADDR_F32_255_0: u32 = 0x6f95_6ab0;
pub const ADDR_NEG_ZERO_MASK: u32 = 0x6f95_a590;
/// 记录宽度域偏移 `[rec+0x1c]`（半宽基乘数；写方＝EV4 §A SLK 域定谳＝创建体写站
/// 0x6f87a3ad，`fx_env::lightning` `ST_WIDTH_WRITE_CREATE` 注记常量承载）。
pub const REC_WIDTH_OFF: u32 = 0x1c;

/// **条带 quad 半宽基转录**（E13i；EV3 §D 调用语境 [0x6f87acb1, 0x6f87ada8) 机械
/// 转录）：`dx = end.x−start.x`、`dy = end.y−start.y`（XY 平面段向量；出参缓冲槽位
/// ＝EV2 §B 分派协议对合）→ −dy（xorps −0.0 mask）→ `dy²+dx²+0`（mulss×2＋addss×2
/// 序）→ **cvtps2pd 升 f64 → CRT `_libm_sse2_sqrt_precise` → cvtsd2ss 回 f32＝双精度
/// 域精确 sqrt**（非 f32 sqrtss 路）→ comiss 守卫 `0.001f`（`jbe`＝CF|ZF：≤ 或无序
/// →退化支，NaN len 保持原始 dx,−dy 且 z=0）→ 归一化 `inv=1.0f/len`＋
/// `z = inv×0.0f`＝**XY 单位垂直向量 z 恒 0** → ×[rec+0x1c] 宽度＝**条带 quad 半宽
/// 基**（体尾段沿法线加/减双顶点偏移＝[`TAIL_STATION_ROLES`] 站表承载〔E13ab/EV6 §E
/// 转录定谳：第二顶点行/±支双 12B 顶点写/游标 +0x18/段循环回边/出口装载〕；
/// 0.5f=[0x6f950d88] 对配常量在档）。返回 `(半宽基 [f32;3], len)`。
pub fn strip_quad_half_width(start: &[f32; 2], end: &[f32; 2], width: f32) -> ([f32; 3], f32) {
    let dx = end[0] - start[0]; // 0x6f87acc7 subss
    let dy = end[1] - start[1]; // 0x6f87acd7 subss
    let ndy = -dy; // 0x6f87aced xorps [0x6f95a590]（−0.0×4 lane mask）
    let l2 = ndy * ndy + dx * dx + 0.0; // 0x6f87acfd..ad0c mulss×2＋addss×2 序
                                        // 0x6f87ad10 cvtps2pd → 0x6f87ad13 CRT sqrt → 0x6f87ad24 cvtsd2ss（f64 域精确）
    let len = (f64::from(l2).sqrt()) as f32;
    // 0x6f87ad28 comiss [0x6f956678]=0.001f ＋ 0x6f87ad2f jbe（CF|ZF：≤ 或无序→退化支）
    let (nx, ny, nz) = if len > 0.001 {
        let inv = 1.0f32 / len; // 0x6f87ad31/ad39 movss 1.0f＋divss
        (dx * inv, ndy * inv, inv * 0.0) // ad40/ad44/ad4c（z＝inv×0.0f 恒 0）
    } else {
        // 0x6f87ad52 退化支＝原始 dx,−dy＋z=0（[esp+0x28] 存值）
        (dx, ndy, 0.0)
    };
    let half = [nx * width, ny * width, nz * width]; // 0x6f87ad58..ad75 ×[rec+0x1c]
    (half, len)
}

// ── E13ab slot5 尾段 [0x6f87ada8,0x6f87af3f) 转录（SPLAT-STRIP-EV6 §E；EV3 第 61 轮
//    缺席登记面「0x6f87ada8 以远」闭合＝站表面**不接线登记**，顶点数学面由
//    E13f/E13i 承载；折叠点/法线载体 [esp+0x30..0x44] 上游装配链未逐指令＝沿留） ──

/// 尾段窗起 `0x6f87ada8`（EV3 §D sqrt 语境窗 [acb1,ada8) 之后＝首行消费段起点：
/// xmm0/xmm1/xmm2（法线分量）×w→逐分量 `add` 首行加项 [eax]/[eax+4]/[eax+8]）。
/// **E13ai/EV7 §F 长度记法定谳＝端点差 407B**（[`STRIP_TAIL_LEN_BYTES`]＝0xaf3f−
/// 0xada8＝0x197）：capstone 线性反汇编 **90 条指令**（[`STRIP_TAIL_INSN_COUNT`]）
/// 逐条字节数累加恰等于端点差，首条起于窗口首、末条 `8b7760`（[`ST_TAIL_EXIT_LOAD_60`]
/// 0x6f87af3c，3B）恰止于窗尾——零 int3 填充、零空洞、零跨界；EV6 §E 记法「245B」
/// **不成立**（0xADA8+245=0x6f87ae9d 与 0xAF3F−245=0x6f87ae4a 均落在指令中段＝非
/// 站界，窗内亦无 245B 对齐子段）——W6 登记的「记法勘正候选」由 EV7 二次机械校验
/// **定谳**。0x6f87af3f 的 `push 0x6fbf174c` 是下一段（叶体调用段）首站，不计入本段。
pub const STRIP_TAIL_BEGIN: u32 = 0x6f87_ada8;
/// 尾段窗止 `0x6f87af3f`（＝出口装载 `push 0x6fbf174c` 站；其后 af44/af8f 叶体调用
/// 段∈[`LEAF_CALL_WIRING`]）。
pub const STRIP_TAIL_END: u32 = 0x6f87_af3f;
/// 尾段端点差 407B（0x197；E13ai/EV7 §F 定谳＝90 指令全覆盖零空洞）。
pub const STRIP_TAIL_LEN_BYTES: u32 = 407;
/// 尾段指令计数（EV7 §F 三次独立校验）。
pub const STRIP_TAIL_INSN_COUNT: u32 = 90;
/// ×0.5f 常量装载站 `0x6f87ae08`（[f30f1015880d956f] movss xmm2,[0x6f950d88]＝
/// [`ADDR_F32_0_5`]；第二行 −=法线×w×0.5 配常量）。
pub const ST_TAIL_HALF_CONST_LOAD: u32 = 0x6f87_ae08;
/// ±支双 12B 顶点写四站（EV7 §6.1 pin；±支语义＝pos±normal×w×0.5）。
pub const ST_TAIL_PLUS_MOVQ: u32 = 0x6f87_aeaa;
pub const ST_TAIL_PLUS_MOV: u32 = 0x6f87_aeba;
pub const ST_TAIL_MINUS_MOVQ: u32 = 0x6f87_af04;
pub const ST_TAIL_MINUS_MOV: u32 = 0x6f87_af13;
/// 循环门 jb 站 `0x6f87af2f`（[0f825ffdffff] rel32 −0x2a1→[`ST_TAIL_LOOP_BACK_TARGET`]）。
pub const ST_TAIL_LOOP_GATE: u32 = 0x6f87_af2f;
/// 出口装载站 `0x6f87af3c`（[8b7760] `mov esi,[edi+0x60]`＝顶点阵；对偶
/// edx=[edi+0x54] 生成点基∈[`TAIL_STATION_ROLES`] [9]）。
pub const ST_TAIL_EXIT_LOAD_60: u32 = 0x6f87_af3c;
/// 段循环回边目标 `0x6f87ac94`（回边站 [`ST_TAIL_LOOP_BACK_GATE`] `jb` 目标）。
pub const ST_TAIL_LOOP_BACK_TARGET: u32 = 0x6f87_ac94;
/// 迭代游标步长 `+0x18`＝24B＝2 顶点（站 [`ST_TAIL_CURSOR_ADVANCE`] `8344241018`）。
pub const TAIL_CURSOR_STRIDE: u32 = 0x18;

/// 尾段站行（EV6 §E 逐站字节钉＋语义；`bytes`＝摘要 §5 pin 原值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TailStationRole {
    /// 站址。
    pub station: u32,
    /// 字节钉（摘要 §5 `[pin]` 原值）。
    pub bytes: &'static str,
    /// 站语义（EV6 §E 转录句）。
    pub role: &'static str,
}

/// 尾段十二站（首行消费段→第二顶点行→±支双顶点写→游标→循环门→出口装载）：
/// 每迭代两 12B 顶点（[vc+edx−0xc, vc+edx+0xc)，vc＝`[edi+0x60]` 顶点阵）＝quad 两行
/// ×±支四枚半宽消费全谱的写出侧（读侧五站见 `fx_env::lightning`
/// `WIDTH_READ_STATION_ROLES`）。
pub const TAIL_STATION_ROLES: [TailStationRole; 12] = [
    TailStationRole {
        station: 0x6f87_ade0,
        bytes: "f30f10471c",
        role: "第二顶点行宽度读 movss xmm0,[edi+0x1c]→法线分量×w→[esp+0xc]/[esp+0x1c]/xmm4 减项→×0.5f→逐分量写 [eax+ecx+0xc/0x10/0x14]（站 ae2c/ae3e/ae51）",
    },
    TailStationRole {
        station: 0x6f87_ae61,
        bytes: "f30f10471c",
        role: "+支顶点宽度读→xmm4=[esp+0x30]+n·w 三轴→×0.5f→unpcklps（站 0x6f87aea7）",
    },
    TailStationRole {
        station: 0x6f87_aeaa,
        bytes: "660fd66411f4",
        role: "+支 12B 顶点写 movq [ecx+edx−0xc]（x,y 打包）",
    },
    TailStationRole {
        station: 0x6f87_aeba,
        bytes: "894411fc",
        role: "+支顶点 z 写 mov [ecx+edx−4]",
    },
    TailStationRole {
        station: 0x6f87_aebe,
        bytes: "f30f10471c",
        role: "−支顶点宽度读→[esp+0x30/34/38] 减项→×0.5f",
    },
    TailStationRole {
        station: 0x6f87_aed2,
        bytes: "8344241018",
        role: "游标推进 add [esp+0x10],0x18（每迭代 24B＝2 顶点）",
    },
    TailStationRole {
        station: 0x6f87_af04,
        bytes: "660fd61411",
        role: "−支 12B 顶点写 movq [ecx+edx]（x,y 打包）",
    },
    TailStationRole {
        station: 0x6f87_af13,
        bytes: "89441108",
        role: "−支顶点 z 写 mov [ecx+edx+8]",
    },
    TailStationRole {
        station: 0x6f87_af2f,
        bytes: "0f825ffdffff",
        role: "段循环门 cmp esi,[esp+0x2c]→jb 0x6f87ac94（回边站）",
    },
    TailStationRole {
        station: 0x6f87_af35,
        bytes: "8b5754",
        role: "出口装载 edx=[edi+0x54]（生成点基）",
    },
    TailStationRole {
        station: 0x6f87_af3c,
        bytes: "8b7760",
        role: "出口装载 esi=[edi+0x60]（顶点阵）",
    },
    TailStationRole {
        station: 0x6f87_af3f,
        bytes: "684c17bf6f",
        role: "叶体 M 实参 push 0x6fbf174c（＝slot3，[LEAF_M_PUSH_STATIONS] 第 3 站）",
    },
];
/// 折叠点游标拷贝段 `af17..af27`（`[esp+0x30..0x44]→[esp+0x3c..0x48]`＝下一迭代起点
/// 推进）与首行暂存换位站（adb3/adc7/add8 movaps 法线分量换位）。
pub const ST_TAIL_FOLD_CURSOR_COPY: u32 = 0x6f87_af17;
pub const ST_TAIL_FOLD_CURSOR_COPY_END: u32 = 0x6f87_af27;

// ── E13j 状态带 callee op 谱（SPLAT-STRIP-EV3 §E；GL 面归设备带 E-0254 不接线） ──

/// 设备单例 `[0x6fbc5420]`（状态带 wrapper 统一形「push 实参→mov ecx,[singleton]→
/// 直呼/派发→ret」）。
pub const ADDR_DEVICE_SINGLETON: u32 = 0x6fbc_5420;
/// 双提交计数器：A=`[0x6fbc543c]`（FUN_6f0e35b0 自增／FUN_6f0e3670 自减）／
/// B=`[0x6fbc5440]`（FUN_6f0e3550 自增／FUN_6f0e3640 自减；FUN_6f0e3540 无计数器站
/// ＝逐字节钉勘正）。
pub const ADDR_SUBMIT_COUNTER_A: u32 = 0x6fbc_543c;
pub const ADDR_SUBMIT_COUNTER_B: u32 = 0x6fbc_5440;
/// 前段直呼保存体三件（EV3 §E）：FUN_6f0e73c0＝基 B 保存（ctx+0x16c/17c/18c 三
/// movdqu→[ebp+8] 48B，ret 4）／FUN_6f0e7340＝基 A 保存（ctx+0x13c/14c/15c；首 46B，
/// 邻接 FUN_6f0e7370 六 dword getter 独立体不属本链）／FUN_6f0e7260＝矩阵槽带保存
/// （arg1=idx `shl eax,6`＝idx·64B 步长，ctx+0x1a4+idx·0x40..+0x1dc 12 浮点→
/// [ebp+0xc]，ret 8）。
pub const FN_BASE_B_SAVE_BODY: u32 = 0x6f0e_73c0;
pub const FN_BASE_A_SAVE_BODY: u32 = 0x6f0e_7340;
pub const FN_BAND_SAVE_BODY: u32 = 0x6f0e_7260;
/// 设备矩阵槽带谱（EV3 §E 新录：**0x40B/槽，基址 ctx+0x1a4**）。
pub const DEVICE_MATRIX_BAND_BASE_OFF: u32 = 0x1a4;
pub const DEVICE_MATRIX_BAND_STRIDE: u32 = 0x40;
/// 通道缓存值设定核 `FUN_6f0e6530`（ctx+0x52c 缓存表基、esi=通道×5＝20B/通道条目、
/// 等值跳过；变更→[`FN_DIRTY_PENDING_ENQUEUE`]）。
pub const DEVICE_CHANNEL_CACHE_OFF: u32 = 0x52c;
pub const FN_CHANNEL_CACHE_SET: u32 = 0x6f0e_6530;
/// 脏标记＋延迟待提交队列体 `FUN_6f0e53e0`（EV4 §4.2 re-pin：体 [0x6f0e53e0,
/// 0x6f0e54e2) 258B＝脏位门→通道 push→脏位置 1→同深度去重门→值队列 20B push→
/// 条目 +0x10 入队深度←[dev+0x18]（站 [`ST_ENQUEUE_VALQUEUE_DEPTH_WRITE`]＝EV5 §D
/// 站归属勘正）；每帧冲刷体＝[`FN_PENDING_FLUSH_BODY`] EV4 §D 已转录）。
pub const FN_DIRTY_PENDING_ENQUEUE: u32 = 0x6f0e_53e0;
/// 状态弹回遍历体 `FUN_6f0e6250`（373B [0x6f0e6250,0x6f0e63c5)；FUN_6f0e36c0 尾跳
/// 目标；**E13u/EV5 §4.1 定谳＝值队列消费方**）：[dev+0x18] 深度读出
/// [`ST_DEPTH_POP_DEPTH_READ`]→栈顶标记 [`ST_DEPTH_POP_TOP_READ`]（＝保存的值队列
/// 计数）→值队列 [dev+0x0c] **逆序回放至标记**（20B 条目 {+0 通道,+4 12B 保存值,
/// +0x10 入队深度}；条目 +0x10 门≠0 跳过）→通道缓存 [dev+0x52c+ch×0x14] 值/深度
/// 回写（movq+mov，[`ST_DEPTH_POP_CACHE_WRITEBACK`]）＋脏位复置 [entry+0x10]=1
/// （[`ST_DEPTH_POP_DIRTY_RESET`]）＋通道再入队（[dev+0x24] 通道队列 push，
/// granularity [dev+0x30] 对齐 [`ST_DEPTH_POP_GRAIN_ALIGN`]）→后续冲刷
/// [`FN_PENDING_FLUSH_BODY`] 再施加＝**状态弹回复原闭环**（EV3 §E「b0cf 弹回复原」
/// 真身）；深度出界尾段＝容器增容 4c00/5c60 后 [dev+0x18]←esi＝深度递减站
/// [`ST_DEPTH_POP_DEC`]。
pub const FN_STATE_POP_BODY: u32 = 0x6f0e_6250;
/// 设备域容器尾插体 `FUN_6f0e63d0`（77B [0x6f0e63d0,0x6f0e641d)；FUN_6f0e36d0 尾跳
/// 目标；**E13u＝深度压栈体（递增方）**）：`ebx=[ecx+8]`＝[dev+0x8] 值队列计数＝
/// 压入标记（[`ST_DEPTH_PUSH_MARK_LOAD`]）→深度栈容器 [dev+0x14]{+0x14 cap,
/// +0x18 count,+0x1c array} 尾插（4c00/5c60 增容）→[dev+0x18]++＝递增站
/// [`ST_DEPTH_PUSH_INC`]；caller 全谱见 [`DEPTH_PUSH_WRAPPER_CALLERS`]/
/// [`DEPTH_POP_WRAPPER_CALLERS`]＝dev+0x18 单调 push/pop 往返（状态括号面）。
pub const FN_CONTAINER_PUSHBACK_BODY: u32 = 0x6f0e_63d0;
/// 深度栈压栈 wrapper `FUN_6f0e36d0`（E9 尾跳→[`FN_CONTAINER_PUSHBACK_BODY`]，
/// 36d6 `e9f52c00`）。
pub const FN_DEPTH_PUSH_WRAPPER: u32 = 0x6f0e_36d0;
/// 状态弹回 wrapper `FUN_6f0e36c0`（E9 尾跳→[`FN_STATE_POP_BODY`]，36c6 `e9852b00`）。
pub const FN_DEPTH_POP_WRAPPER: u32 = 0x6f0e_36c0;
/// 压栈体标记装载站 `0x6f0e63d1`（`8b5908` ebx=[ecx+8]＝[dev+0x8] 值队列计数＝压入
/// 标记）。
pub const ST_DEPTH_PUSH_MARK_LOAD: u32 = 0x6f0e_63d1;
/// 深度栈计数递增站 `0x6f0e6415`（`894604` mov [esi+4],eax＝[dev+0x18]++）。
pub const ST_DEPTH_PUSH_INC: u32 = 0x6f0e_6415;
/// 弹回体深度读出站 `0x6f0e625e`（`8b5718` mov edx,[edi+0x18]）。
pub const ST_DEPTH_POP_DEPTH_READ: u32 = 0x6f0e_625e;
/// 弹回体栈顶标记读站 `0x6f0e6264`（`8b5c90fc` mov ebx,[array+edx*4-4]＝保存的值
/// 队列计数标记）。
pub const ST_DEPTH_POP_TOP_READ: u32 = 0x6f0e_6264;
/// 弹回体值队列 array 装载站 `0x6f0e6281`（`8b5f0c` mov ebx,[edi+0xc]＝逆序回放基）。
pub const ST_DEPTH_POP_VALQUEUE_BASE: u32 = 0x6f0e_6281;
/// 弹回体通道队列 granularity 对齐站 `0x6f0e62ad`（`8b4f30` mov ecx,[edi+0x30]）。
pub const ST_DEPTH_POP_GRAIN_ALIGN: u32 = 0x6f0e_62ad;
/// 弹回体脏位复置站 `0x6f0e6317`（`c7411001000000` mov dword [ecx+0x10],1＝通道缓存
/// 条目脏位置 1）。
pub const ST_DEPTH_POP_DIRTY_RESET: u32 = 0x6f0e_6317;
/// 弹回体通道缓存值/深度回写站 `0x6f0e6324`（`660fd601` movq [ecx],xmm0＝12B 值域
/// 头；后随 [ebx+0xc]→[ecx+8]/[ebx+0x10]→[ecx+0xc]）。
pub const ST_DEPTH_POP_CACHE_WRITEBACK: u32 = 0x6f0e_6324;
/// 弹回体深度递减站 `0x6f0e63bb`（`897718` mov [edi+0x18],esi＝[dev+0x18]−−）。
pub const ST_DEPTH_POP_DEC: u32 = 0x6f0e_63bb;
/// 弹回体尾段深度栈容器 lea 站 `0x6f0e6396`（`8d4f14` lea ecx,[edi+0x14]＝出界增容
/// 支容器基；EV5 §4.2 pin 表）。
pub const ST_DEPTH_STACK_CONTAINER_LEA: u32 = 0x6f0e_6396;
/// 压栈 wrapper caller 全谱恰 9 站（EV5 §4.3＝走查带 0x6f13axxx×5＋0x6f19bxxx×2
/// ＋0x6f2d7d93＋条带体 b052＝状态括号面压入侧）。
pub const DEPTH_PUSH_WRAPPER_CALLERS: [u32; 9] = [
    0x6f13_a212,
    0x6f13_a288,
    0x6f13_a63d,
    0x6f13_a843,
    0x6f13_a89a,
    0x6f19_bcbf,
    0x6f19_bce9,
    0x6f2d_7d93,
    0x6f87_b052,
];
/// 弹回 wrapper caller 全谱恰 8 站（EV5 §4.3＝走查带×5＋0x6f19bd2e＋0x6f2d7e22＋
/// 条带体 b0cf＝状态括号面弹出侧）。
pub const DEPTH_POP_WRAPPER_CALLERS: [u32; 8] = [
    0x6f13_a34c,
    0x6f13_a373,
    0x6f13_a6c3,
    0x6f13_a8e8,
    0x6f13_a8ff,
    0x6f19_bd2e,
    0x6f2d_7e22,
    0x6f87_b0cf,
];
/// 条带绘制提交 wrapper 形 `FUN_6f0e35b0`（138B [0x6f0e35b0,0x6f0e363a)：序言锁存
/// edx→[ebp-4]/ecx→[ebp-8]→`inc [0x6fbc543c]`＝[`ST_WRAPPER_COUNTER_INC`]→**零归一
/// 五对** cmove（[`DRAW_SUBMIT_ZERO_NORM_PAIRS`]，转录 [`draw_submit_arg_zero_norm`]）
/// →`mov edi,[0x6fbc5420]` 单例→13 重推→[`ST_DISPATCH_VT68`] `call [ebx+0x68]`
/// →`ret 0x2c`＝[`ST_WRAPPER_RET_2C`] 11 栈参清栈；**E13s/EV5 §B 栈参通路定谳**＝
/// wrapper 把 fastcall (ecx,edx) 上抛为 callee 首两栈参＋11 栈参平移（
/// [`DRAW_SUBMIT_CALLEE_MAP`]），基体计数、派生体消费全参；调用形 b0b5＝ecx=[esi+0x5c]、
/// edx=[esi+0x60] 顶点缓冲、栈 [`DRAW_SUBMIT_CALL_ARGS`]）。
pub const FN_DRAW_SUBMIT_WRAPPER: u32 = 0x6f0e_35b0;
/// vt+0x6c/0x70/0x74 三连序 wrapper `FUN_6f0e3520`（25B：push [ebp+8]→call
/// FUN_6f0e3550→FUN_6f0e3540→FUN_6f0e3640；调用形 b0c5 ecx=4）。
pub const FN_TRIPLE_OP_WRAPPER: u32 = 0x6f0e_3520;

// ── E13s 35b0(ret 0x2c)→5bc0(ret 0x34) 栈参通路逐字节（SPLAT-STRIP-EV5 §B；
//    登记面注记，产品设备带不建模） ──

/// 条带体绘制提交调用站 `0x6f87b0b5`（`e8f68486ff` call [`FN_DRAW_SUBMIT_WRAPPER`]；
/// 前序＝b093 call vt+0x60 wrapper→b098 `mov edx,[esi+0x60]`→b09b `mov ecx,[esi+0x5c]`
/// →11 push 序 b09e..b0b3＝[`STRIP_BODY_STATIONS`] seq 对合）。
pub const ST_DRAW_CALL_SITE: u32 = 0x6f87_b0b5;
/// wrapper 提交计数器自增站 `0x6f0e35b6`（`ff053c54bc6f` inc [0x6fbc543c]＝
/// [`ADDR_SUBMIT_COUNTER_A`]；对合自减方 FUN_6f0e3670＝EV3 双计数器谱）。
pub const ST_WRAPPER_COUNTER_INC: u32 = 0x6f0e_35b6;
/// wrapper 清栈尾站 `0x6f0e3637`（`c22c00` ret 0x2c＝11 栈参）。
pub const ST_WRAPPER_RET_2C: u32 = 0x6f0e_3637;
/// 基类绘制提交计数体 `FUN_6f0e5bc0`（13B [0x6f0e5bc0,0x6f0e5bcd)：`mov eax,[ebp+8]`
/// →[`ST_BASE_BODY_COUNTER_ADD`]→[`ST_BASE_BODY_RET_34`]＝只消费首栈参累加
/// [dev+0x5c]＝**绘制提交量累计**（**E13x/EV6 §A 读方链定谳**＝写站全设备带恰两件
/// {本站 0x6f0e5bc6＋[`ST_BASE_BODY_SECOND_ACC_ADD`]}，读方＝滚动体快照窗索引 2
/// [`FRAME_STAT_SNAPSHOT_INDEX_DRAW_SUBMIT`] 且 **E8 全 .text 零业务读方**⇒累计值
/// 生命周期＝单帧、引擎内部累计无静态消费者；产品设备带不建模＝登记面），其余 12 参
/// 原样上抛）。
pub const FN_DRAW_SUBMIT_BASE_BODY: u32 = 0x6f0e_5bc0;
/// 基类体累加站 `0x6f0e5bc6`（`01415c` add [ecx+0x5c],eax；[dev+0x5c]＝设备域累计域）。
pub const ST_BASE_BODY_COUNTER_ADD: u32 = 0x6f0e_5bc6;
/// 基类体清栈尾站 `0x6f0e5bca`（`c23400` ret 0x34＝13 栈参＝fastcall 两参上抛＋
/// 11 栈参平移）。
pub const ST_BASE_BODY_RET_34: u32 = 0x6f0e_5bca;
/// D3d 覆写体先调基站 `0x6f0eeab0`（`e80b71ffff` call 0x6f0e5bc0；∈FUN_6f0eea50
/// SEH 帧＋13 参重推后；后随实参镜像 DAT_6fbc5ea0..＝EV4 §3.4 对合）。
pub const ST_D3D_CALL_BASE_BODY: u32 = 0x6f0e_eab0;
/// GL 覆写体先调基站 `0x6f0f17d1`（`e8ea43ffff` call 0x6f0e5bc0；∈FUN_6f0f17a0；
/// 后随增容门 [dev+0xb88]<arg0→FUN_6f0d3620×2＝EV4 §3.4 对合）。
pub const ST_GL_CALL_BASE_BODY: u32 = 0x6f0f_17d1;

/// 条带体调用点 11 栈参表（EV5 §2.1；callee/wrapper 入口侧视角 [ebp+0x08..0x30]
/// ＝a1..a11，低址→高址＝push 逆序；push 执行序 b09e..b0b3 逆读）。
pub const DRAW_SUBMIT_CALL_ARGS: [(u32, &'static str); 11] = [
    (0x08, "0xc"),
    (0x0c, "0"),
    (0x10, "0"),
    (0x14, "0"),
    (0x18, "0"),
    (0x1c, "0"),
    (0x20, "0"),
    (0x24, "[esi+0x6c]"),
    (0x28, "8"),
    (0x2c, "0"),
    (0x30, "0"),
];
/// wrapper 零归一五对（EV5 §2.2 cmove 字节钉转录：guard==0 ⇒ 值←0；站对＝
/// 35c4/35c8・35ce/35da・35dd/35eb・35f6/35f8・3600/3602）。
pub const DRAW_SUBMIT_ZERO_NORM_PAIRS: [(u32, u32); 5] = [
    (0x0c, 0x10), // a2==0 ⇒ a3←0
    (0x14, 0x18), // a4==0 ⇒ a5←0
    (0x1c, 0x20), // a6==0 ⇒ a7←0
    (0x24, 0x28), // a8==0 ⇒ a9←0（esi 载体）
    (0x2c, 0x30), // a10==0 ⇒ a11←0（ecx 载体）
];
/// callee 13 栈参映射（EV5 §2.3）：入口 ecx=[esi+0x5c]→callee [ebp+0x8]／入口
/// edx=[esi+0x60]→[ebp+0xc]／a1..a11 平移。**a11′=[ebp+0x38] 端点勘正候选**＝摘要/
/// 详情档端点写「a11′→[ebp+0x34]」，机械推导双约束（13 push 执行序 cdecl 末 push
/// ＝最低址＋ret 0x34=52B=13 dword 清栈）定 a11′=[ebp+0x38]（归 EV5 归属窗；
/// 「读法以字节为准」W44 修正表先例）。
pub const DRAW_SUBMIT_CALLEE_MAP: [(u32, &'static str); 13] = [
    (0x08, "入口 ecx=[esi+0x5c]"),
    (0x0c, "入口 edx=[esi+0x60]"),
    (0x10, "a1=0xc"),
    (0x14, "a2"),
    (0x18, "a3′"),
    (0x1c, "a4"),
    (0x20, "a5′"),
    (0x24, "a6"),
    (0x28, "a7′"),
    (0x2c, "a8"),
    (0x30, "a9′"),
    (0x34, "a10"),
    (0x38, "a11′"),
];
/// wrapper 零归一五对转录（EV5 §2.2 cmove 语义）：guard（a2/a4/a6/a8/a10）==0 ⇒
/// 对应值（a3/a5/a7/a9/a11）←0，a1 恒透传。设备域登记面转录（产品不接线＝wrapper
/// 属设备带 vt+0x68 派发域，[`draw_submit_arg_zero_norm`] 仅作位型对拍载体）。
pub fn draw_submit_arg_zero_norm(args: &mut [u32; 11]) {
    for &(guard, value) in &DRAW_SUBMIT_ZERO_NORM_PAIRS {
        let g = ((guard - 0x8) / 4) as usize;
        let v = ((value - 0x8) / 4) as usize;
        if args[g] == 0 {
            args[v] = 0;
        }
    }
}

// ── E13x [dev+0x5c] 累计值读方链（SPLAT-STRIP-EV6 §A；零 REA job＝字节级定谳；
//    设备带帧统计/调度/索引 getter 面＝**登记面，产品不建模**＝EV6 §G7） ──

/// 第二累加写站 `0x6f0e5bff`（`01465c` add [esi+0x5c],eax∈`FUN_6f0e5bf0`；全设备带
/// [0x6f0e2db0,0x6f0f2000) disp-0x5c 写站数恰 2＝{0x6f0e5bc6 基体, 本站}）。
pub const ST_BASE_BODY_SECOND_ACC_ADD: u32 = 0x6f0e_5bff;
/// 第二累加体 `FUN_6f0e5bf0`（36B [0x6f0e5bf0,0x6f0e5c14)＝**slot31（vt+0x7c）基表
/// 目标**，[`VT_CGXDEVICE_BASE`]+0x7c 活档直读）：`add [dev+0x5c],a1`→call
/// [`FN_TICK_NORM_HELPER`]→`add [dev+0x60],ret`→`inc [dev+0x64]`→`ret 0x14`（5 栈参）；
/// E8 caller 恰 2＝双后端绘制提交体内（0x6f0eed1c D3d／0x6f0f192d GL）。
pub const FN_DRAW_SUBMIT_SECOND_ACC: u32 = 0x6f0e_5bf0;
/// 计数换算 helper `FUN_6f0e5b70`（39B [0x6f0e5b70,0x6f0e5b97)）＝`a2/tbl1[a1]−tbl2[a1]`
/// ＝tick→归一单位换算（除数表项 ==1 跳除）；E8 全谱 5 站＝{0x6f0e5ba9, 0x6f0e5c02,
/// 0x6f0ee9b9, 0x6f0eea16, 0x6f0eee6a}＝双后端绘制提交体内成对调用。
pub const FN_TICK_NORM_HELPER: u32 = 0x6f0e_5b70;
/// 除数表 `[0x6fb665e8]` 静态初值 {1,2,1,3}（项 ==1 跳过除法）。
pub const ADDR_TICK_DIVISOR_TABLE: u32 = 0x6fb6_65e8;
pub const TICK_DIVISOR_TABLE: [u32; 4] = [1, 2, 1, 3];
/// 基表 `[0x6fb66600]` 静态初值 {0,0,1,0}（helper 减法项）。
pub const ADDR_TICK_BASE_TABLE: u32 = 0x6fb6_6600;
pub const TICK_BASE_TABLE: [u32; 4] = [0, 0, 1, 0];
/// slot27（vt+0x6c）存值器 `FUN_6f0e5bd0`（19B）＝`[dev+0x74]=a1; [dev+0x78]=a2`
/// （原始 tick 对）；E8 恰 2 站（0x6f0eec63／0x6f0f18e6）。
pub const FN_TICK_PAIR_STORE: u32 = 0x6f0e_5bd0;
/// slot28（vt+0x70）增量累加体 `FUN_6f0e5ba0`（22B [0x6f0e5ba0,0x6f0e5bb6)）＝
/// `push [dev+0x78]; push [dev+0x74]; call helper; add [dev+0x60]; inc [dev+0x64]`；
/// E8 恰 2 站（0x6f0ee9f4／0x6f0f1753）＝「存 tick 对→算增量累加→计数」成对。
pub const FN_TICK_DELTA_ACCUM: u32 = 0x6f0e_5ba0;
/// 存值器 tick 对双域 `[dev+0x74]`／`[dev+0x78]`。
pub const DEVICE_FIELD_TICK_PAIR_A: u32 = 0x74;
pub const DEVICE_FIELD_TICK_PAIR_B: u32 = 0x78;
/// 帧统计滚动体 `FUN_6f0e5b40`（42B [0x6f0e5b40,0x6f0e5b6a)；E-0174「帧统计滚动体」在档名）
/// ＝8×`[dev+0x54+i*4]→[dev+0x34+i*4]` 拷贝＋源清零＋`[dev+0x58]←[dev+0x38]`（帧计数
/// 跨滚动保持，故索引 1 去重门跨帧有效）；唯一 caller＝[`ST_FRAME_STAT_ROLL_CALL`]。
pub const FN_FRAME_STAT_ROLL: u32 = 0x6f0e_5b40;
pub const ST_FRAME_STAT_ROLL_CALL: u32 = 0x6f0e_66da;

/// 快照窗槽行（EV6 §1.5：滚动体源窗 `[dev+0x54+i*4]`→快照窗 `[dev+0x34+i*4]`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameStatSnapshotSlot {
    /// 快照窗偏移（索引 getter 索引＝(offset−0x34)/4）。
    pub offset: u32,
    /// 槽语义（EV6 §1.5 快照窗映射原句）。
    pub role: &'static str,
}

/// 快照窗八槽映射（[`FN_FRAME_STAT_GETTER`]＝`mov eax,[ecx+eax*4+0x34]; ret 4`，
/// 索引 0..7 逐槽）。
pub const FRAME_STAT_SNAPSHOT_WINDOW: [FrameStatSnapshotSlot; 8] = [
    FrameStatSnapshotSlot {
        offset: 0x34,
        role: "帧时刻 A",
    },
    FrameStatSnapshotSlot {
        offset: 0x38,
        role: "帧计数（滚动体 [+0x58]←[+0x38] 跨滚动保持）",
    },
    FrameStatSnapshotSlot {
        offset: 0x3c,
        role: "绘制提交量（[dev+0x5c] 滚出）＝索引 2、零业务读方（负结论）",
    },
    FrameStatSnapshotSlot {
        offset: 0x40,
        role: "增量累计（[dev+0x60]）",
    },
    FrameStatSnapshotSlot {
        offset: 0x44,
        role: "调用次数（[dev+0x64]）",
    },
    FrameStatSnapshotSlot {
        offset: 0x48,
        role: "几何量（帧调度体 ×1.3f 后 [dev+0x68]，站 0x6f0e6659）",
    },
    FrameStatSnapshotSlot {
        offset: 0x4c,
        role: "时间增量（[dev+0x6c] 滚出）",
    },
    FrameStatSnapshotSlot {
        offset: 0x50,
        role: "世纪秒钟（trunc(t×100+0.005) 滚出）＝索引 7 消费方 FPS 链",
    },
];
/// 索引 2＝快照窗 `+0x3c`（绘制提交量）：**全 .text 零业务读方**（getter E8 全谱恰 3 站
/// 且索引谱 {1,7,7}；设备带 disp-0x5c 恰两累加站；滚动体每帧清零活窗）⇒[dev+0x5c]
/// 累计值生命周期＝单帧、引擎内部累计但无静态消费者（EV6 §1.11 负结论）。
pub const FRAME_STAT_SNAPSHOT_INDEX_DRAW_SUBMIT: u8 = 2;
/// 帧调度体 `FUN_6f0e65a0`（328B [0x6f0e65a0,0x6f0e66e8)；基表 slot17，E-0106 在档）
/// 头段新转录站七枚（[`FRAME_SCHEDULER_STATIONS`]）＋滚动体收尾
/// [`ST_FRAME_STAT_ROLL_CALL`]。
pub const FN_FRAME_SCHEDULER_BODY: u32 = 0x6f0e_65a0;
/// 帧调度体头段站（EV6 §1.6 逐站字节钉 ff4658/894654/894670/c7466800000000/
/// 014668/8b4668/894668）。
pub const ST_FRAME_SCHED_FRAME_COUNT_INC: u32 = 0x6f0e_65a9;
pub const ST_FRAME_SCHED_TIME_TRUNC: u32 = 0x6f0e_65d3;
pub const ST_FRAME_SCHED_CENTISEC: u32 = 0x6f0e_65e9;
pub const ST_FRAME_SCHED_GEOM_RESET: u32 = 0x6f0e_65ec;
pub const ST_FRAME_SCHED_GEOM_ACC: u32 = 0x6f0e_6622;
pub const ST_FRAME_SCHED_GEOM_READBACK: u32 = 0x6f0e_6629;
pub const ST_FRAME_SCHED_GEOM_WRITEBACK: u32 = 0x6f0e_6659;
/// 时间查询体 `FUN_6f0e6da0`（128 项环 [0x6fb66650] 8B 项／环头 [0x6fb66648]／0x7f 掩码
/// ／差值累加器 [0x6fb66a50/0x6fb66a54/0x6fb66a60]；帧调度体头段调用）。
pub const FN_FRAME_TIME_QUERY: u32 = 0x6f0e_6da0;
pub const ADDR_FRAME_TIME_RING_HEAD: u32 = 0x6fb6_6648;
pub const ADDR_FRAME_TIME_RING_ITEMS: u32 = 0x6fb6_6650;
/// 几何量系数 `1.3f`@`[0x6f95d804]`（(double)(unsigned) 修正表→×1.3f→trunc 回写）与
/// 世纪秒圆整加项 `0.005f`@`[0x6f95be18]`（`t×100.0f+0.005f`）。
pub const ADDR_F32_1_3: u32 = 0x6f95_d804;
pub const ADDR_F32_0_005: u32 = 0x6f95_be18;
/// 索引 getter `FUN_6f0e5b30`（14B [0x6f0e5b30,0x6f0e5b3e)）＝
/// `mov eax,[ecx+eax*4+0x34]; ret 4`（快照窗索引 0..7）。
pub const FN_FRAME_STAT_GETTER: u32 = 0x6f0e_5b30;
/// 公开 thunk `FUN_6f0e3510`（13B，单例带）＝`push ecx; mov ecx,[0x6fbc5420]; call
/// 5b30; ret`（[`ADDR_DEVICE_SINGLETON`]）；call 站 [`ST_GETTER_THUNK_CALL`]。
pub const FN_FRAME_STAT_GETTER_THUNK: u32 = 0x6f0e_3510;
pub const ST_GETTER_THUNK_CALL: u32 = 0x6f0e_3517;

/// getter caller 行（EV6 §1.8：E8 全谱恰 3 站＋索引谱 {1,7,7}）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameStatGetterCaller {
    /// E8 调用站。
    pub station: u32,
    /// 索引实参（`mov ecx,imm` 站址在 station−5 区，逐站字节钉 b901000000 等）。
    pub index: u8,
    /// 消费方业务名。
    pub note: &'static str,
}

/// E8 全谱恰 3 caller（索引谱 {1,7,7}）：索引 1＝帧计数**巡检节流器**（[0x6fbda4cc]
/// 上帧比对同帧去重→[0x6fbda4c8] 累加→≥0x3a98(15000) 门→FUN_6f0e2df0 单例→vt+0x38
/// slot14 恢复门→FUN_6f0e2e90 重启路径，E-0056 在档真身）；索引 7＝**FPS 显示格式化链**
/// 两站（世纪秒÷100.0f）。
pub const FRAME_STAT_GETTER_CALLERS: [FrameStatGetterCaller; 3] = [
    FrameStatGetterCaller {
        station: 0x6f13_9001,
        index: 1,
        note: "索引 1＝帧计数（FUN_6f138ff0：同帧去重门 0x6f139006＋累加＋15000 巡检门 0x6f139023→重启链）",
    },
    FrameStatGetterCaller {
        station: 0x6f34_24b9,
        index: 7,
        note: "索引 7＝世纪秒钟→(double) 修正表→÷100.0f→sqrt 链（CRT thunk 0x6f771f7a）",
    },
    FrameStatGetterCaller {
        station: 0x6f3b_0c0d,
        index: 7,
        note: "索引 7＝世纪秒钟→÷100.0f→FUN_6f1205d4 格式化（容量 0x40）→[obj+0x148] 文本＝FPS 显示",
    },
];
/// 巡检节流器域锚（索引 1 消费方）：上帧帧计数 `[0x6fbda4cc]`／累加 `[0x6fbda4c8]`／
/// 门阈值 0x3a98＝15000（0x6f139023）／同帧去重比对站 0x6f139006。
pub const ADDR_PATROL_LAST_FRAME_COUNT: u32 = 0x6fbd_a4cc;
pub const ADDR_PATROL_FRAME_COUNT_ACC: u32 = 0x6fbd_a4c8;
pub const ST_PATROL_FRAME_DEDUP_CMP: u32 = 0x6f13_9006;
pub const ST_PATROL_GATE_15000: u32 = 0x6f13_9023;
pub const PATROL_GATE_THRESHOLD: u32 = 0x3a98;
/// 世纪秒÷100.0f 除数常量 `[0x6f9517b8]`（索引 7 两站共同前序）。
pub const ADDR_F32_100_0: u32 = 0x6f95_17b8;
/// FPS 文本格式化体 `FUN_6f1205d4`（容量 0x40；结果写入 `[obj+0x148]`）。
pub const FN_FPS_FORMAT: u32 = 0x6f12_05d4;
pub const FPS_FORMAT_CAPACITY: u32 = 0x40;
pub const FPS_TEXT_FIELD_OFF: u32 = 0x148;
/// 格式串 `" FPS: %-4.1f"`@`[0x6f994008]`（同簇 `"mem (MB): %5.2f/"`@`[0x6f994018]`）。
pub const ADDR_FPS_FORMAT_STRING: u32 = 0x6f99_4008;
pub const ADDR_MEM_FORMAT_STRING: u32 = 0x6f99_4018;
/// FPS 节流门 `[0x6fbe6e4c]`：写站 0x6f3b0c02（10s＝0x2710）／250ms（0xfa）分支
/// 0x6f3b0c32。
pub const ADDR_FPS_THROTTLE_GATE: u32 = 0x6fbe_6e4c;
pub const ST_FPS_THROTTLE_WRITE: u32 = 0x6f3b_0c02;
pub const ST_FPS_THROTTLE_BRANCH_250MS: u32 = 0x6f3b_0c32;
pub const FPS_THROTTLE_LONG_MS: u32 = 0x2710;
pub const FPS_THROTTLE_SHORT_MS: u32 = 0xfa;

/// 设备单例 vt 槽谱（EV3 §E 派发偏移全集＝(槽偏移, wrapper)；0x50 基 A 装载／
/// 0x54 基 B 装载／0x5c 槽带装载＝[`DEVICE_VT_SLOTS`] 四槽谱对合，0x58 蒙皮 setter
/// ＝E-0265 在档不在条带体谱内）。
pub const DEVICE_VT_OP_SPECTRUM: [(u32, u32); 11] = [
    (0x50, 0x6f0e_3970), // 基 A 装载
    (0x54, 0x6f0e_39e0), // 基 B 装载
    (0x5c, 0x6f0e_3950), // 槽带装载
    (0x60, 0x6f0e_38e0),
    (0x64, 0x6f0e_38d0),
    (0x68, 0x6f0e_35b0), // 绘制提交形
    (0x6c, 0x6f0e_3550),
    (0x70, 0x6f0e_3540), // 无计数器站（逐字节钉勘正）
    (0x74, 0x6f0e_3640),
    (0x78, 0x6f0e_3670),
    (0x98, 0x6f0e_34b0), // UV 区（&[rec+0x20]）
];

/// 条带尾段 op 序命名（EV3 §E 机械层；站址＝[`STRIP_BODY_STATIONS`] seq 12..21 逐站
/// 对合；GL 命名面归设备带 E-0254 不越证）。
pub const TAIL_OP_SEQUENCE: [(u32, &'static str); 10] = [
    (
        0x6f87_b052,
        "设备域容器压栈（FUN_6f0e36d0→尾跳 FUN_6f0e63d0）",
    ),
    (
        0x6f87_b068,
        "通道值设定（FUN_6f0e3710→6530；通道 1＝[rec+0x3b] A<<24）",
    ),
    (0x6f87_b07a, "通道值设定（通道 2＝[rec+0x38] 全色 ARGB）"),
    (0x6f87_b082, "vt+0x98 UV 区（&[rec+0x20]）"),
    (0x6f87_b08c, "vt+0x64（实参 2）"),
    (0x6f87_b093, "vt+0x60（实参 0）"),
    (0x6f87_b0b5, "vt+0x68 绘制提交"),
    (0x6f87_b0c5, "vt+0x6c/0x70/0x74 三连序（ecx=4）"),
    (0x6f87_b0ca, "vt+0x78"),
    (
        0x6f87_b0cf,
        "状态弹回复原（FUN_6f0e36c0→尾跳 FUN_6f0e6250）",
    ),
];

// ── E13w 叶体 4+1 数值向量面（SPLAT-STRIP-EV5 §7；调用点操作数接线表，不接线＝
//    EV3 §G 原口径「运行期数值＝消费窗按需」维持） ──

/// `push 0x6fbf174c`（m=&slot3）站恰 4（EV5 §7.1 字节 `684c17bf6f` 条带体内普查＝
/// 4 调 4 推 1:1 对合，callee ret 4 消费；slot3＝[`SLOT3_ADDR`]）。
pub const LEAF_M_PUSH_STATIONS: [u32; 4] = [0x6f87_abdd, 0x6f87_ac9b, 0x6f87_af3f, 0x6f87_af49];
/// [`matrix_point_xform`]（FUN_6f1aa530）调用站恰 4（EV5 §7.2 call 钉 e8×4）＝
/// [`LEAF_M_PUSH_STATIONS`] 1:1 对合。
pub const LEAF_XFORM_CALL_STATIONS: [u32; 4] = [0x6f87_ac67, 0x6f87_acad, 0x6f87_af44, 0x6f87_af8f];
/// 生成点域装载站 `0x6f87ac64`（`8b5754` mov edx,[edi+0x54]＝v=rec+0x54 生成点，
/// 站 ac67 前序）。
pub const ST_LEAF_GENPT_LOAD: u32 = 0x6f87_ac64;
/// [`translate_column_accum`]（FUN_6f1ab2d0）调用站 `0x6f87b041`（`e88a0293ff`；
/// EV4 §B v 载体勘正精化对合＝纹理平移列累加）。
pub const ST_LEAF_TRANSLATE_CALL: u32 = 0x6f87_b041;
/// 平移列 M 装载站 `0x6f87afef`（`b9ac17bf6f` mov ecx,0x6fbf17ac＝&slot5＝
/// [`SLOT5_ADDR`]；v=edx=&[esp+0x3c]＝start 出参缓冲载体）。
pub const ST_LEAF_TRANSLATE_M_SLOT5: u32 = 0x6f87_afef;

/// 叶体调用点接线行（EV5 §7.2：m=slot3 恒；v 源/出参目的地逐站）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeafCallWiring {
    /// call 站。
    pub station: u32,
    /// v 实参源（edx 载体）。
    pub v_source: &'static str,
    /// 出参/写回目的地（ecx 载体/ret 消费面）。
    pub out_dest: &'static str,
}

/// 四站接线表（EV5 §7.2＝EV3 §G 命名面之上补出参/写回目的地；站序＝条带体出现序）。
pub const LEAF_CALL_WIRING: [LeafCallWiring; 4] = [
    LeafCallWiring {
        station: 0x6f87_ac67,
        v_source: "edx=[edi+0x54]（rec+0x54 生成点）",
        out_dest: "ret 12B→movq+mov 写 [esp+0x3c..0x44]＝start 端点出参缓冲（OUT_BUF 0x3c/0x44 对合）",
    },
    LeafCallWiring {
        station: 0x6f87_acad,
        v_source: "edx=[edi+0x54]+i×12（折线点，ac9b 前 sal/shr 索引）",
        out_dest: "ecx=&[esp+0x34]→与 [esp+0x3c] start 差分＝段向量（acb2..accb 面）",
    },
    LeafCallWiring {
        station: 0x6f87_af44,
        v_source: "edx=[edi+0x54]",
        out_dest: "ecx=&[esp+0x54]→ret 双写 [esi+0xc..0x14]（esi=[edi+0x60]＝rec+0x60 域，af52/af5a）＋[rec+0x60..0x6b]（af60/af6b）",
    },
    LeafCallWiring {
        station: 0x6f87_af8f,
        v_source: "edx=[eax+0x54]+i×12（折线点，af85/af88）",
        out_dest: "ecx=&[esp+0x58]→折线点列回写 [esi+edi*4-0xc..-4]（af9c/afa5）",
    },
];

// ── E13o 设备 vt 三表 resolve＋槽体表（SPLAT-STRIP-EV4 §C）／E13p 冲刷链登记面
//    （§D）（GL 命名面归设备带 E-0254 不越证；产品设备带不建模＝登记面注记） ──

/// 设备类层级三 vtable（EV4 §3.1；池名标签＝分配点源文件名，Storm 命名约定）：
/// CGxDevice 基（ctor FUN_6f0e3ee0 站 0x6f0e3f09 写）←CGxDeviceD3d（内层 ctor 双站
/// 0x6f0e80f8/0x6f0e8310 写；外层 FUN_6f0e85b0 分配 0x1EF8 B）←CGxDeviceOpenGL
/// （内层 FUN_6f0e8630 站 0x6f0e8638/0x6f0e87c9 写；外层 FUN_6f0e8900 分配 0xBFC B）。
pub const VT_CGXDEVICE_BASE: u32 = 0x6f95_d738;
pub const VT_CGXDEVICE_D3D: u32 = 0x6f95_d87c;
pub const VT_CGXDEVICE_OPENGL: u32 = 0x6f95_d960;
/// 池名标签串地址（分配点源文件名）：D3d `CGxDeviceD3d\CGxDeviceD3d.cpp`＝0x6f95d93c／
/// GL `CGxDeviceOpenGL\CGxDeviceOpenGl.cpp`＝0x6f95da14。
pub const ADDR_POOL_LABEL_D3D: u32 = 0x6f95_d93c;
pub const ADDR_POOL_LABEL_GL: u32 = 0x6f95_da14;
/// 单例安装体 `FUN_6f0e2f50`（EV4 §3.1）：`sub esi,0` 选择器 esi=1→D3d ctor（站
/// [`ST_DEVICE_CTOR_D3D_CALL`]）／0→GL ctor（[`ST_DEVICE_CTOR_GL_CALL`]）／其余→
/// 复用 [`ADDR_DEVICE_SINGLETON`] 现有单例；安装站 [`ST_DEVICE_SINGLETON_INSTALL`]；
/// 销毁双站 0x6f0e3131/0x6f0e3c50（vt+8 析构后清零）。
pub const FN_DEVICE_SINGLETON_INSTALLER: u32 = 0x6f0e_2f50;
pub const ST_DEVICE_SINGLETON_INSTALL: u32 = 0x6f0e_2fbd;
pub const ST_DEVICE_CTOR_D3D_CALL: u32 = 0x6f0e_2fa7;
pub const ST_DEVICE_CTOR_GL_CALL: u32 = 0x6f0e_2fb6;
/// 基类纯虚槽族 thunk `0x6f771134`（`jmp [0x6f94e484]`＝MSVCR120!_purecall，IAT
/// 解析在档；EV4 §3.1：vt+0x04/0x24/0x30/0x34/0x38 全族）。
pub const PURECALL_THUNK: u32 = 0x6f77_1134;
pub const PURECALL_SLOTS: [u32; 5] = [0x04, 0x24, 0x30, 0x34, 0x38];

// ── E13r 基 vt 纯虚槽族业务命名＝五槽 resolve 双后端对偶（SPLAT-STRIP-EV5 §1；
//    语义命名非符号名；GL 对偶与 slot9 两域＝EV5 新证，D3d 三槽名 E-0226 在档引用；
//    GL 命名面归设备带 E-0254 不越证＝本表为命名/目标体登记面） ──

/// 设备域窗口句柄偏移双域（EV5 §1.2）：GL **+0x578**＝GetDC 实参域（hWnd）／
/// D3d **+0x574**＝MapWindowPoints 源窗口（E-0226 在档同址）＝两后端同槽异域。
/// **E13aa/EV6 §D 写方新锚**＝主窗创建体内 `mov [edi+0x578],eax`（站
/// [`ST_DEVICE_HWND_WRITE`]），读域＝slot9 getter（[`DEVICE_VT_SLOT_RESOLVE`] 行 2）＋
/// GetDC 链体 push（[`ST_GETDC_ARG_PUSH`]）。
pub const DEVICE_FIELD_HWND_GL: u32 = 0x578;
pub const DEVICE_FIELD_HWND_D3D: u32 = 0x574;

// ── E13aa slot13 GL 体界勘正＋主窗创建体新锚（SPLAT-STRIP-EV6 §D；EV5 §G5 销案） ──

/// slot13 GL 体 `FUN_6f0e7440` **实体界**＝[0x6f0e7440,0x6f0e74da)＝**154 B**（`ret 4`
/// 站 [`ST_GL_SLOT13_RET4`]＋0x6f0e74da..df int3×6 填充）；EV5 §A「[440,4dd) 157B」记法
/// 含尾填充＝**勘正候选归 EV5 归属窗**（e0313s 摘要 §1 slot13 行同步；本窗按端点落码，
/// 不改证据档字节；W44 修正表「读法以字节为准」先例）。EV5 §G5「4dd 以远零碎」销案＝
/// 体界内无剩余段。
pub const GL_SLOT13_BODY_BEGIN: u32 = 0x6f0e_7440;
pub const GL_SLOT13_BODY_END: u32 = 0x6f0e_74da;
pub const GL_SLOT13_BODY_LEN: u32 = 154;
pub const ST_GL_SLOT13_RET4: u32 = 0x6f0e_74d7;
/// **GL 设备 vt slot3 体 `0x6f0e74e0`**（E13ah/EV7 §E 归属勘正）：唯一全段 dword
/// 引用＝[`ADDR_GL_VT_SLOT3_ENTRY`] 0x6f95d96c＝GL vtable [`VT_CGXDEVICE_OPENGL`]
/// +0x0c＝**slot3**（与 slot13 vt+0x34 在表内相隔 10 槽——**非相邻函数关系**；
/// EV6 §D「0x6f0e74e0 起＝下一函数主窗创建体」记法只对「是主窗创建体」一半，漏了
/// 「它是 GL vt slot3 槽体」这层）。体界 [0x6f0e74e0, 0x6f0e75f1)＝**273B（0x111）**
/// （E13ar/EV8 §10.4 记法裁定＝三方一致：Ghidra range 含端 [0x6f0e74e0,0x6f0e75f0]
/// total_bytes=273＋零桥线性覆盖 273B；EV7 摘要 §5.3「377B」系探针手写字面量销案，
/// EV7 详情档「端点差 0x110＝272B」系把含端 range.end 误当开区间差 1，同 slot13
/// 「157B」先例）（`ret 0x14` [`ST_GL_SLOT3_RET`] 0x6f0e75d5＋失败路 ret 0x14
/// 0x6f0e75ee，末站 3B 止于 0x6f0e75f1，后随 int3×15）：先 `call` 基表 slot3
/// [`FN_BASE_VT_SLOT3_BODY`] 0x6f0e4f10（矩形复制到 +0x94/+0xa4）→
/// `mov [0x6fbc546c],1`→`call FUN_6f0e7d10`（主窗创建，[`ST_MAIN_WINDOW_CREATE_CALL`]）
/// →**`mov [edi+0x578],eax`（[`ST_DEVICE_HWND_WRITE`]＝hWnd 域写站，锚不受影响
/// 仍有效）**→test eax 非零门→[dev+0x94] 装载支→GetDC 链→七字段初始化→
/// `[0x6fbc5450]=arg`→`[0x6fbc546c]=0`→`ret 0x14`；失败路 `call [vt+0x10]`（slot4）。
pub const FN_MAIN_WINDOW_CREATE_BODY: u32 = 0x6f0e_74e0;
/// GL vt slot3 归属锚：dword 引用站 0x6f95d96c（＝GL vtable+0x0c）与体界。
pub const GL_VT_SLOT3_TARGET: u32 = 0x6f0e_74e0;
pub const ADDR_GL_VT_SLOT3_ENTRY: u32 = 0x6f95_d96c;
/// slot13 dword 引用站 0x6f95d994（＝GL vtable+0x34；slot3/slot13 相隔 13−3=10 槽）。
pub const ADDR_GL_SLOT13_ENTRY: u32 = 0x6f95_d994;
/// GL vt slot3 体界（E13ah 端点式；**E13ar 勘正＝尾端 0x6f0e75f1、长度 273B**——
/// 旧值 0x6f0e75f0/272B 系 Ghidra 含端 range.end 误当开区间差 1）。
pub const GL_SLOT3_BODY_BEGIN: u32 = 0x6f0e_74e0;
pub const GL_SLOT3_BODY_END: u32 = 0x6f0e_75f1;
/// GL vt slot3 体长＝273B（E13ar；D3d slot3 体 0x6f0ebf70 Ghidra total_bytes=122
/// 同口径参照）。
pub const GL_SLOT3_BODY_LEN: u32 = 273;
/// 基表 slot3 体 `FUN_6f0e4f10`（GL slot3 首调＝矩形复制到 +0x94/+0xa4）。
pub const FN_BASE_VT_SLOT3_BODY: u32 = 0x6f0e_4f10;
pub const ST_GL_SLOT3_BASE_CALL: u32 = 0x6f0e_74f7;
pub const ST_GL_SLOT3_RET: u32 = 0x6f0e_75d5;
pub const ST_GL_SLOT3_FAILPATH_RET: u32 = 0x6f0e_75ee;
/// D3d 对偶：D3d vtable [`VT_CGXDEVICE_D3D`] slot3＝0x6f0ebf70；同构站
/// `mov [ebx+0x578],eax`（[`ST_D3D_SLOT3_HWND_WRITE`] 0x6f0ebfc8）＋ret 0x14
/// ＝与 GL 同语义（E-0226 槽12/13 对偶域延伸）。
pub const FN_D3D_VT_SLOT3_BODY: u32 = 0x6f0e_bf70;
pub const ST_D3D_SLOT3_HWND_WRITE: u32 = 0x6f0e_bfc8;
pub const ST_MAIN_WINDOW_CREATE_CALL: u32 = 0x6f0e_750d;
pub const ST_MAIN_WINDOW_FLAG_SET: u32 = 0x6f0e_7501;
pub const ADDR_MAIN_WINDOW_FLAG: u32 = 0x6fbc_546c;
pub const ST_DEVICE_HWND_WRITE: u32 = 0x6f0e_7512;
/// GL GetDC 链体 `FUN_6f0e78b0`（设备初始化域；E-0254 事实B 宿主）关键站两钉：
/// `0x6f0e78b3` `ffb678050000` push [esi+0x578]（GetDC 实参域=hWnd）／`0x6f0e78b9`
/// `ff1520e8946f` call [0x6f94e820]＝USER32!GetDC（IAT 直读→[esi+0x57c]=HDC＝
/// E-0106 ⑩ gamma 链同域对合）。
pub const FN_GETDC_CHAIN_BODY: u32 = 0x6f0e_78b0;
pub const ST_GETDC_ARG_PUSH: u32 = 0x6f0e_78b3;
pub const ST_GETDC_CALL: u32 = 0x6f0e_78b9;
/// slot13 GL 体 MapWindowPoints 调用站 `0x6f0e7486`（`ff1530e8946f` call
/// [0x6f94e830]＝USER32!MapWindowPoints IAT 直读；前序 cvttss2si(+0xbf0/+0xbec)
/// 浮点截断）。
pub const ST_MAPWINDOWPOINTS_CALL: u32 = 0x6f0e_7486;
/// slot14 GL 体面积门两钉：`0x6f0f0a56` `0f2f0d8c0d956f` comiss xmm1,[0x6f950d8c]
/// ＝1.0f（=[`ADDR_F32_1_0`]）／`0x6f0f0a5d` `0f97c0` seta al（布尔）；体头钉
/// `0x6f0f0a30` movss xmm1,[ecx+0xbf0]＝(h−y)·(w−x)>1.0f 面积门（E-0300 在档）。
pub const ST_SURFACE_GATE_COMISS: u32 = 0x6f0f_0a56;
pub const ST_SURFACE_GATE_SETA: u32 = 0x6f0f_0a5d;
/// RTTI 型名串三件（EV5 §1.4 活档直读）：基 TD 0x6fb7e454 name@+8＝`.?AVCGxDevice@@`
/// （E-0106 锚对合）／D3d `.?AVCGxDeviceD3d@@` 命中 0x6fb7e48c／GL
/// `.?AVCGxDeviceOpenGl@@`（**小写 l**＝池名标签 0x6f95da14 同形）命中 0x6fb7e4a8。
pub const ADDR_RTTI_TD_BASE: u32 = 0x6fb7_e454;
pub const ADDR_RTTI_NAME_D3D: u32 = 0x6fb7_e48c;
pub const ADDR_RTTI_NAME_GL: u32 = 0x6fb7_e4a8;

/// 基 vt 纯虚槽族 resolve 行（EV5 §1.1；slot N＝vt+N·4 序号约定＝slot1/9/12/13/14）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceVtSlotResolve {
    /// vt 槽偏移。
    pub slot: u32,
    /// CGxDevice 基表目标体（全族＝[`PURECALL_THUNK`]）。
    pub base: u32,
    /// CGxDeviceD3d 表目标体。
    pub d3d: u32,
    /// CGxDeviceOpenGL 表目标体。
    pub gl: u32,
    /// 语义名（EV5 §1 命名定谳；语义命名非符号名）。
    pub name: &'static str,
    /// 双后端对偶域注记。
    pub note: &'static str,
}

/// 基 vt 纯虚槽族五槽业务命名表（EV5 §1：基表全 [`PURECALL_THUNK`] _purecall 强制
/// 后端实现，D3d/GL 派生目标体 resolve＝零 E8 caller 纯虚派发域；slot12/13 GL 体界
/// 29B/157B/61B＝摘要转录；slot9 双体 7B＝`mov eax,[ecx+±hWnd 域]; ret`）。
pub const DEVICE_VT_SLOT_RESOLVE: [DeviceVtSlotResolve; 5] = [
    DeviceVtSlotResolve {
        slot: 0x04,
        base: PURECALL_THUNK,
        d3d: 0x6f0e_f170,
        gl: 0x6f0e_a310,
        name: "apply（通道施加）",
        note: "＝[DEVICE_VT_SLOT_BODIES] 首行 apply 站（E13p 通道语义表承载）",
    },
    DeviceVtSlotResolve {
        slot: 0x24,
        base: PURECALL_THUNK,
        d3d: 0x6f0e_c230,
        gl: 0x6f0e_78a0,
        name: "GetWindowHandle（hWnd getter）",
        note: "GL 体 mov eax,[ecx+0x578]（[DEVICE_FIELD_HWND_GL]=GetDC 实参域，[ST_GETDC_ARG_PUSH]/[ST_GETDC_CALL] 域锚）/D3d mov eax,[ecx+0x574]（[DEVICE_FIELD_HWND_D3D]=MapWindowPoints 源窗口，E-0226）；双体 7B",
    },
    DeviceVtSlotResolve {
        slot: 0x30,
        base: PURECALL_THUNK,
        d3d: 0x6f0e_cc50,
        gl: 0x6f0f_0a70,
        name: "GetRenderTargetRect（渲染目标矩形 getter）",
        note: "GL 29B＝movdqu [ecx+0xbe4]→[out] 4 dword（视口矩形域 dev+0xbe4..0xbf3）ret 4/D3d this+0x720..0x72c 直拷（E-0226）＝两域异址同语义",
    },
    DeviceVtSlotResolve {
        slot: 0x34,
        base: PURECALL_THUNK,
        d3d: 0x6f0e_cce0,
        gl: 0x6f0e_7440,
        name: "GetClientScreenOrigin（客户区屏幕坐标 getter）",
        note: "GL 154B 实体 [GL_SLOT13_BODY_BEGIN,GL_SLOT13_BODY_END)＝cvttss2si(+0xbf0/+0xbec)→MapWindowPoints（[ST_MAPWINDOWPOINTS_CALL] IAT）→cvtdq2ps 回浮点出参（EV6 §D 体界勘正＝EV5「157B」含尾填充）/D3d MapWindowPoints(this+0x574,NULL)（E-0226）＝逐语义对偶",
    },
    DeviceVtSlotResolve {
        slot: 0x38,
        base: PURECALL_THUNK,
        d3d: 0x6f0e_cb40,
        gl: 0x6f0f_0a30,
        name: "CheckDeviceSurface（设备面有效/恢复门）",
        note: "GL 61B＝(h−y)·(w−x)>1.0f comiss+seta 布尔（[ST_SURFACE_GATE_COMISS]/[ST_SURFACE_GATE_SETA]，E-0300 视口面积门）/D3d TestCooperativeLevel+GetClientRect 最小化门+Reset 链（E-0226/E-0175）＝两后端同答「设备面当前可用否/恢复」",
    },
];
/// wrapper 派发站字节 re-pin（EV4 §3.3）：FUN_6f0e34b0 `call [eax+0x98]`＝
/// [`ST_DISPATCH_VT98`]（b082 站）／FUN_6f0e38d0 `call [eax+0x64]`＝
/// [`ST_DISPATCH_VT64`]（b08c 站）／FUN_6f0e35b0 `call [ebx+0x68]`＝
/// [`ST_DISPATCH_VT68`]（b0b5 站）／FUN_6f0e3670 尾跳 `jmp [eax+0x78]`＝
/// [`ST_DISPATCH_VT78_TAILJMP`]（b0ca 站）＝EV3 双计数器谱字节级对合。
pub const ST_DISPATCH_VT98: u32 = 0x6f0e_34b9;
pub const ST_DISPATCH_VT64: u32 = 0x6f0e_38d9;
pub const ST_DISPATCH_VT68: u32 = 0x6f0e_362e;
pub const ST_DISPATCH_VT78_TAILJMP: u32 = 0x6f0e_367e;

/// 设备 vt 槽目标体行（EV4 §3.2 三表 resolve ▲ 行＋apply 站；GL 命名面归设备带
/// E-0254 不越证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceVtSlotBody {
    /// vt 槽偏移。
    pub slot: u32,
    /// CGxDevice 基表目标体。
    pub base: u32,
    /// CGxDeviceD3d 表目标体。
    pub d3d: u32,
    /// CGxDeviceOpenGL 表目标体。
    pub gl: u32,
    /// 槽体语义（EV4 §3.4 转录摘要句；GL 命名面不越证）。
    pub note: &'static str,
}

/// 设备 vt 槽体表（EV4 §3.2/§3.4 本窗五槽：apply 站 vt+0x04＝基 [`PURECALL_THUNK`]
/// 纯虚强制后端实现／0x78 D3d＝E9 尾跳回基体别名入口）。
pub const DEVICE_VT_SLOT_BODIES: [DeviceVtSlotBody; 5] = [
    DeviceVtSlotBody {
        slot: 0x04,
        base: PURECALL_THUNK,
        d3d: 0x6f0e_f170,
        gl: 0x6f0e_a310,
        note: "apply 站：GL ch0-3 通道施加（493B）/D3d ch0-4（349B）＝E13p 通道语义表",
    },
    DeviceVtSlotBody {
        slot: 0x64,
        base: 0x6f0e_7030,
        d3d: 0x6f0e_7030,
        gl: 0x6f0e_7030,
        note: "三表同体 29B＝[dev+0x228]=arg（条带尾段 b08c vt+0x64(2) 目标域）",
    },
    DeviceVtSlotBody {
        slot: 0x68,
        base: 0x6f0e_5bc0,
        d3d: 0x6f0e_ea50,
        gl: 0x6f0f_17a0,
        note: "基 12B 计数体 [dev+0x5c]+=arg（ret 0x34＝13 栈参）/D3d 461B 绘制提交（先调基计数＋实参镜像 DAT_6fbc5ea0..＋纹理级绑定 FUN_6f0edd10([dev+0x228],0x4000,&[dev+0x6c0+slot*4],0xc000,dev+0x6d8)＋D3D 对象 vt +0x30/+0x164/+0x190）/GL 301B 绘制提交（先调基计数＋增容门 [dev+0xb88]<arg0＋实参镜像 DAT_6fbc5f74..＋FUN_6f0f1370＋扩展门 DAT_6fbc5df8≠0→(*DAT_6fbc5dfc)(0,slot)）",
    },
    DeviceVtSlotBody {
        slot: 0x78,
        base: 0x6f0e_5c50,
        d3d: 0x6f0e_eeea,
        gl: 0x6f0f_1b60,
        note: "基 1B 空 ret（CC padding 至 5c5c）＝基/D3d 实效 no-op/D3d 5B E9 尾跳回基体＝别名入口（e9ab6dffff）/GL 29B 扩展门 DAT_6fbc5df8≠0→尾跳 [0x6fbc5e00] 扩展分派表",
    },
    DeviceVtSlotBody {
        slot: 0x98,
        base: 0x6f0e_5840,
        d3d: 0x6f0e_5840,
        gl: 0x6f0e_5840,
        note: "三表同体 749B＝UV 区镜像+变更侦测（arg=&[rec+0x20] UV 区 6 dword→[dev+0x38c..0x3a3]，对 [dev+0x508..0x51f] 逐 dword 比对→[dev+0x520]=changed?1:0）",
    },
];

/// 待提交队列冲刷体 `FUN_6f0e54f0`（EV4 §D [0x6f0e54f0, 0x6f0e557e) 142B＝通道缓存
/// 同步逆序排空）：`[dev+0x28]` 通道队列计数空→尾站 [`ST_FLUSH_DRAIN_RESET`] 排空
/// 复位；逆序 i=count−1..0：通道=[dev+0x2c][i]→缓存条目=[dev+0x52c]+ch×0x14（20B/
/// 通道）→**脏位门 [entry+0x10]≠0 ∧ 12B 值≠committed [dev+0x538]+ch×0xc**→
/// [`ST_FLUSH_APPLY_CALL`] `call [vt+0x04]` apply(ch)→无条件 committed←entry 12B
/// （[`ST_FLUSH_COMMIT_WRITEBACK`] movq+mov）＋清脏（[`ST_FLUSH_CLEAR_DIRTY`]）。
pub const FN_PENDING_FLUSH_BODY: u32 = 0x6f0e_54f0;
/// 冲刷体 apply 调用站 `0x6f0e5544`（`ff5004` call [vt+4]；脏∧12B 值≠committed 才调）。
pub const ST_FLUSH_APPLY_CALL: u32 = 0x6f0e_5544;
/// committed 回写站 `0x6f0e5550`（movq＝committed←entry 前 8B，后随 4B mov，无条件）。
pub const ST_FLUSH_COMMIT_WRITEBACK: u32 = 0x6f0e_5550;
/// 清脏站 `0x6f0e5565`（`[entry+0x10]=0`）。
pub const ST_FLUSH_CLEAR_DIRTY: u32 = 0x6f0e_5565;
/// 排空复位尾站 `0x6f0e5572`（`[dev+0x28]=0`）。
pub const ST_FLUSH_DRAIN_RESET: u32 = 0x6f0e_5572;
/// 入队侧等值跳过门站 `0x6f0e6547`（[`FN_CHANNEL_CACHE_SET`] 6530 体：entry[0] 首
/// dword 比对等值跳过）。
pub const ST_CACHE_EQ_SKIP_GATE: u32 = 0x6f0e_6547;
/// 入队核脏位门站 `0x6f0e53f8`（[`FN_DIRTY_PENDING_ENQUEUE`]：已置→跳通道入队）。
pub const ST_ENQUEUE_DIRTY_GATE: u32 = 0x6f0e_53f8;
/// 脏位置 1 站 `0x6f0e544b`。
pub const ST_ENQUEUE_DIRTY_SET: u32 = 0x6f0e_544b;
/// 同深度去重门站 `0x6f0e5458`（`3b4118` cmp eax,[dev+0x18]＝同深度不重复入队；
/// **E13u/EV5 §D 读法勘正**＝EV4「代际门」→同深度去重门（dev+0x18＝深度栈计数，
/// 无代际循环递增；勘正候选归 EV4 归属窗，产品按 EV5 定谳采纳））。
pub const ST_ENQUEUE_DEPTH_DEDUP_GATE: u32 = 0x6f0e_5458;
/// 通道缓存表条目写站 `0x6f0e54bb`（movdqu 16B；**EV5 §D 勘正候选②采纳**＝
/// EV4 §4.2「值队列条目 push」→54bb/54bf 实为**通道缓存表条目写**（movdqu 16B＋
/// dword＝[`ST_ENQUEUE_CACHE_ENTRY_WRITE`]）；勘正候选归 EV4 归属窗，产品按 EV5
/// 定谳采纳）。
pub const ST_ENQUEUE_VALUE_PUSH: u32 = 0x6f0e_54bb;
/// 通道缓存表条目 dword 写站 `0x6f0e54bf`（同上勘正＝通道缓存表域非值队列条目）。
pub const ST_ENQUEUE_CACHE_ENTRY_WRITE: u32 = 0x6f0e_54bf;
/// 值队列条目 +0x10 入队深度写入站 `0x6f0e54c8`（`89430c` mov [ebx+0xc],eax；ebx＝
/// 条目+4 视角，eax=[dev+0x18]@`0x6f0e54c5` `8b4018`＝EV5 §D 站归属定谳，EV4 §D
/// 「54c8 entry 代际←[dev+0x18]」地址正确读法精化）。
pub const ST_ENQUEUE_VALQUEUE_DEPTH_WRITE: u32 = 0x6f0e_54c8;
/// 入队深度读出站 `0x6f0e54c5`（`8b4018` mov eax,[dev+0x18]＝深度栈计数读出）。
pub const ST_ENQUEUE_DEPTH_READ: u32 = 0x6f0e_54c5;
/// 设备域容器布局定谳表（EV4 §4.1 基础上 EV5 §4.4 补域）：**+0x04 值队列**
/// {+0x04 cap,+0x08 count,+0x0c array,+0x10 granularity}（20B 条目 {+0 通道,
/// +4 12B 值,+0x10 入队深度}）；**+0x14 深度栈**{+0x14 cap,+0x18 count,+0x1c array}
/// （4B 条目＝值队列计数标记）；**+0x24 通道队列**{+0x24 cap,+0x28 count,+0x2c
/// array,+0x30 granularity}（4B 条目＝通道号）；**+0x52c 通道缓存表**（20B/通道
/// {12B 值,+0xc 深度,+0x10 脏位}）；**+0x538 committed 表**（12B/通道）。
pub const DEVICE_FIELD_VAL_QUEUE: u32 = 0x04;
pub const DEVICE_FIELD_VAL_QUEUE_GRAIN: u32 = 0x10;
pub const DEVICE_FIELD_DEPTH_CAP: u32 = 0x14;
/// 深度栈计数（**EV5 §D 定谳＝深度栈计数**，渲染态保存栈深度 push++/pop−− 单调
/// 往返；EV4「代际戳」读法勘正候选归 EV4 归属窗，产品按 EV5 定谳采纳）。
pub const DEVICE_FIELD_DEPTH_COUNT: u32 = 0x18;
pub const DEVICE_FIELD_DEPTH_ARRAY: u32 = 0x1c;
pub const DEVICE_FIELD_CH_QUEUE: u32 = 0x24;
pub const DEVICE_FIELD_CH_QUEUE_GRAIN: u32 = 0x30;
pub const DEVICE_FIELD_CACHE_TABLE: u32 = 0x52c;
pub const DEVICE_FIELD_COMMITTED_TABLE: u32 = 0x538;

/// 冲刷触发站（EV4 §4.3 全谱＝E8 恰 2＋E9 恰 2；宿主体界右开端）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlushTriggerStation {
    /// 触发指令站。
    pub station: u32,
    /// 形（"E8" call／"E9" 尾跳 jmp）。
    pub form: &'static str,
    /// 宿主体入口。
    pub host: u32,
    /// 宿主体界右开端。
    pub host_end: u32,
    /// 触发语境。
    pub note: &'static str,
}

/// 冲刷触发站全谱四站（EV4 §4.3；E-0254 勘正候选＝组合链第五件实为尾跳，归归属窗）。
pub const FLUSH_TRIGGER_STATIONS: [FlushTriggerStation; 4] = [
    FlushTriggerStation {
        station: 0x6f0e_aa17,
        form: "E8",
        host: 0x6f0e_a500,
        host_end: 0x6f0e_aa5d,
        note: "设备初始化全量尾（E-0254 事实B 宿主，callers={FUN_6f0e78b0} GetDC/wglMakeCurrent 链）＝初始化后全量 apply",
    },
    FlushTriggerStation {
        station: 0x6f0e_aa50,
        form: "E9",
        host: 0x6f0e_aa30,
        host_end: 0x6f0e_aa55,
        note: "每帧绘制组装末站尾跳 jmp 0x6f0e54f0（ad80 矩阵重合成/ac20/aa60/eb230 后）＝E-0254 组合链第五件精化＝尾跳",
    },
    FlushTriggerStation {
        station: 0x6f0e_f8d1,
        form: "E8",
        host: 0x6f0e_f590,
        host_end: 0x6f0e_f93d,
        note: "D3d 帧体（渲染态前置 FUN_6f0ef3a0(0,7,1)/(0,0x8e,0)/(0,0x1a,1)）＝D3d 帧内冲刷",
    },
    FlushTriggerStation {
        station: 0x6f0e_f930,
        form: "E9",
        host: 0x6f0e_f590,
        host_end: 0x6f0e_f93d,
        note: "同 D3d 体体尾尾跳（同体第二触发站＝调用形与尾跳形并存）",
    },
];

/// 每帧绘制组装尾跳壳 `FUN_6f0eaa30`（37B [aa30,aa55)：四 call 0x6f0ead80/0x6f0eac20/
/// 0x6f0eaa60/0x6f0eb230＋尾跳 [`FLUSH_TRIGGER_STATIONS`] [1]）。
pub const FN_PERFRAME_ASSEMBLY_TAIL: u32 = 0x6f0e_aa30;

/// apply 站通道语义行（EV4 §4.4；值源＝缓存条目 [0x52c+ch×0x14]；GL 体 493B
/// [0x6f0ea310,0x6f0ea4fd)／D3d 体 349B [0x6f0ef170,0x6f0ef2cd)；ARGB 解包＝
/// a=byte3/r=byte2/g=byte1/b=byte0 ×(1/255)；条带尾段通道 1（[rec+0x3b] A<<24 打包）
/// /通道 2（[rec+0x38] 全色）施加面对合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApplyChannelSemantics {
    /// 设备通道号。
    pub channel: u8,
    /// GL 后端施加语义（apply 行 gl 体 0x6f0ea310）。
    pub gl: &'static str,
    /// D3d 后端施加语义（apply 行 d3d 体 0x6f0ef170）。
    pub d3d: &'static str,
    /// 对合注记。
    pub note: &'static str,
}

/// apply 站双后端通道语义表（EV4 §4.4；ch1+ch2 D3d 合并单次材质＝SetMaterial 单次
/// 提交）。
pub const APPLY_CHANNEL_SEMANTICS: [ApplyChannelSemantics; 5] = [
    ApplyChannelSemantics {
        channel: 0,
        gl: "glPolygonOffset(f×−16.0,−1.0f)＋glEnable/glDisable(0x8037 GL_POLYGON_OFFSET_FILL)",
        d3d: "FUN_6f0ef3a0(0,0xc3,trunc(值))＝D3DRS_SLOPESCALEDEPTHBIAS",
        note: "GL×−16 与 D3d depth bias 对应域",
    },
    ApplyChannelSemantics {
        channel: 1,
        gl: "glMaterialfv(0x408 GL_FRONT,0x1602 GL_AMBIENT_AND_DIFFUSE,ARGB÷255)",
        d3d: "ch1+ch2 合并单次材质：0x44B 材质体（D3DMATERIAL9 尺寸 68B）FUN_6f0f01e0(0x3b808081)×2＝ARGB÷255 装填→vt+0xc4([dev+0x584],&mat)＝SetMaterial→清缓存 +0x24/+0x38 双槽",
        note: "条带尾段通道 1＝[rec+0x3b] alpha<<24 打包施加面",
    },
    ApplyChannelSemantics {
        channel: 2,
        gl: "glMaterialfv(0x408 GL_FRONT,0x1600 GL_EMISSION,ARGB÷255)",
        d3d: "同 ch1 合并单次材质（SetMaterial 单次提交）",
        note: "条带尾段通道 2＝[rec+0x38] 全色 ARGB 施加面",
    },
    ApplyChannelSemantics {
        channel: 3,
        gl: "glEnable/glDisable(0xba1 GL_TEXTURE_2D)",
        d3d: "FUN_6f0ef3a0(0,0x8f,布尔)＝状态 0x8f 布尔",
        note: "纹理使能布尔通道",
    },
    ApplyChannelSemantics {
        channel: 4,
        gl: "—（GL 面无此通道）",
        d3d: "门 [dev+0x5a4]&0x1000000→FUN_6f0ef3a0(1,0,钳<2 后+1 浮化)＝纹理级状态",
        note: "D3d 独有纹理级通道",
    },
];
/// GL apply 体关键站域头（EV4 §4.4 [pin 域]）：0x6f0ea330 ch0 glPolygonOffset call
/// 域／0x6f0ea343 0x8037 imm 域／0x6f0ea390 ch1 glMaterialfv call 域／0x6f0ea3b9
/// 0x1600/0x1602 imm 域。
pub const ST_APPLY_CH0_GL: u32 = 0x6f0e_a330;
pub const ST_APPLY_CH0_EN_GATE: u32 = 0x6f0e_a343;
pub const ST_APPLY_CH1_GL: u32 = 0x6f0e_a390;
pub const ST_APPLY_MAT_IMM_DOMAIN: u32 = 0x6f0e_a3b9;
/// D3d apply 派发助手 `FUN_6f0ef3a0(target,state,value)`／材质装填 `FUN_6f0f01e0`。
pub const FN_APPLY_D3D_STATE_HELPER: u32 = 0x6f0e_f3a0;
pub const FN_APPLY_D3D_MAT_FILL: u32 = 0x6f0f_01e0;
/// slot 0x98 UV 区设备域三偏移（EV4 §3.4）：镜像 [dev+0x38c..0x3a3]／快照比对
/// [dev+0x508..0x51f]／变更旗 [dev+0x520]；slot 0x64 写域 [dev+0x228]（D3d 绘制提交
/// 纹理级绑定索引消费域）。
pub const DEVICE_FIELD_UV_MIRROR: u32 = 0x38c;
pub const DEVICE_FIELD_UV_SNAPSHOT: u32 = 0x508;
pub const DEVICE_FIELD_UV_CHANGED: u32 = 0x520;
pub const DEVICE_FIELD_TEX_STAGE: u32 = 0x228;

// ── E13ag 八族主表实测界＋slot38 登记面（SPLAT-STRIP-EV7 §A/§D；摘要 §4 钉值
//    机械引用；**只登记地址，不按类名推断业务语义**；载体域＝弹道/特效闪电族，另见
//    `fx_env::lightning::RESOLVER_HOST_FAMILIES`） ──

/// 八族主表实测界行（EV7 §4.1 活档直读：逐表反向/前向扫描定界；首槽＝slot0 目标，
/// 末槽＝+0xa4/+0xa8 撤消壳）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FamilyVtTableRow {
    /// 族 RTTI 名（COL TD 通道；槽体语义不按类名推断）。
    pub family: &'static str,
    /// 主表基址（首槽 slot0 目标所在）。
    pub base: u32,
    /// 槽数（7 表恰 42／CMissileDrain 43）。
    pub slots: u32,
    /// 末槽偏移（+0xa4＝41 号槽；Drain +0xa8＝42 号槽）。
    pub last_off: u32,
    /// COL 地址（RTTI CompleteObjectLocator）。
    pub col: u32,
}

/// 八族主表实测界（E13ag/EV7 §4.1）：**7 表恰 42 槽（+0x00..+0xA4）；CMissileDrain
/// 43 槽**（+0xa8＝真槽 0x6f5b6340，体内含 0x6f0434f0／0x6f043700 记录填充调用）。
/// **槽数勘正句：42 槽非 52**——E-0250 行715「52 槽族口径」对本族**不成立**
/// （52 槽属 CMissileBounce 0x6f9ebe4c，E-0250 行469 已勘正），本表以实测端点为准。
/// 槽数机械推导＝(末槽偏移÷4)+1：(0xa4/4)+1=42、(0xa8/4)+1=43。
///
/// **〔E13al/EV8 §3〕CRope 基表句**：CRope vftable `0x6f9b618c`（COL 0x6fa92608，
/// 链 CRope→CAgentWar3→CAgent→CObserver→TRefCnt）＝**41 槽**（+0x00..+0xa0）⇒
/// 八族各 42 槽＝CRope 41 槽继承/覆写＋**新增 slot41（+0xa4）＝族启动体**；Drain
/// 另多 slot42（+0xa8）。**〔E13al/EV8 §3.2〕覆写矩阵分解句**：EV7「24 共享＋
/// 18 差异 129 体」细化＝24 共享槽全部＝CRope 基值（纯继承）；18 差异槽 129 体＝
/// **122 个族覆写体（每体恰属一族）＋7 个 CRope 基值体**（s10 SpiritLink/ForkedLightning、
/// s17 s18 s19 SpiritLink/ForkedLightning、s33 SpiritLink、s35 除 ChainLightning 外
/// 七族、s36 除 Drain/CRopeBase 外六族——**多族同址全为继承，多族共用同一覆写体的
/// 组 0 个**）；连同 Drain 新增 s42，覆写/新增族格共 **123**。
pub const FAMILY_VT_TABLE_ROWS: [FamilyVtTableRow; 8] = [
    FamilyVtTableRow {
        family: "CEffectChainLightning",
        base: 0x6f9c_91c8,
        slots: 42,
        last_off: 0xa4,
        col: 0x6fa9_80b4,
    },
    FamilyVtTableRow {
        family: "CMissileSpiritLink",
        base: 0x6f9e_338c,
        slots: 42,
        last_off: 0xa4,
        col: 0x6faa_04e4,
    },
    FamilyVtTableRow {
        family: "CMissileDrain",
        base: 0x6fa2_0328,
        slots: 43,
        last_off: 0xa8,
        col: 0x6fab_4d50,
    },
    FamilyVtTableRow {
        family: "CMissileForkedLightning",
        base: 0x6fa3_0e58,
        slots: 42,
        last_off: 0xa4,
        col: 0x6fab_a108,
    },
    FamilyVtTableRow {
        family: "CMissileLightningAttack",
        base: 0x6fa3_c034,
        slots: 42,
        last_off: 0xa4,
        col: 0x6fab_da24,
    },
    FamilyVtTableRow {
        family: "CMissileManaBurn",
        base: 0x6fa3_f0d0,
        slots: 42,
        last_off: 0xa4,
        col: 0x6fab_e844,
    },
    FamilyVtTableRow {
        family: "CMissileManaFlare",
        base: 0x6fa3_f1b8,
        slots: 42,
        last_off: 0xa4,
        col: 0x6fab_e948,
    },
    FamilyVtTableRow {
        family: "CRopeBase",
        base: 0x6fa5_09ac,
        slots: 42,
        last_off: 0xa4,
        col: 0x6fac_a490,
    },
];

/// 共享槽谱行（八表同值；slot 号＝偏移÷4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FamilyVtSharedSlot {
    /// 槽偏移。
    pub off: u32,
    /// slot 序号。
    pub slot: u32,
    /// 八表同值目标体。
    pub target: u32,
}

/// 共享槽谱 24 槽（EV7 §4.2 八表同值；含 +0x98 slot38＝共享前驱体
/// `0x6f6b2b50`〔`fx_env::lightning::FN_INSTALL_SLOT_SHARED_PRED`〕）。
pub const FAMILY_VT_SHARED_SLOTS: [FamilyVtSharedSlot; 24] = [
    FamilyVtSharedSlot {
        off: 0x00,
        slot: 0,
        target: 0x6f02_18c0,
    },
    FamilyVtSharedSlot {
        off: 0x08,
        slot: 2,
        target: 0x6f05_6af0,
    },
    FamilyVtSharedSlot {
        off: 0x10,
        slot: 4,
        target: 0x6f05_62e0,
    },
    FamilyVtSharedSlot {
        off: 0x14,
        slot: 5,
        target: 0x6f05_6300,
    },
    FamilyVtSharedSlot {
        off: 0x18,
        slot: 6,
        target: 0x6f03_8eb0,
    },
    FamilyVtSharedSlot {
        off: 0x20,
        slot: 8,
        target: 0x6f03_85c0,
    },
    FamilyVtSharedSlot {
        off: 0x24,
        slot: 9,
        target: 0x6f02_1750,
    },
    FamilyVtSharedSlot {
        off: 0x2c,
        slot: 11,
        target: 0x6f03_8bb0,
    },
    FamilyVtSharedSlot {
        off: 0x30,
        slot: 12,
        target: 0x6f03_8ba0,
    },
    FamilyVtSharedSlot {
        off: 0x40,
        slot: 16,
        target: 0x6f02_1bc0,
    },
    FamilyVtSharedSlot {
        off: 0x50,
        slot: 20,
        target: 0x6f03_9300,
    },
    FamilyVtSharedSlot {
        off: 0x54,
        slot: 21,
        target: 0x6f03_8da0,
    },
    FamilyVtSharedSlot {
        off: 0x5c,
        slot: 23,
        target: 0x6f03_85d0,
    },
    FamilyVtSharedSlot {
        off: 0x60,
        slot: 24,
        target: 0x6f02_1a90,
    },
    FamilyVtSharedSlot {
        off: 0x64,
        slot: 25,
        target: 0x6f02_19d0,
    },
    FamilyVtSharedSlot {
        off: 0x68,
        slot: 26,
        target: 0x6f02_1760,
    },
    FamilyVtSharedSlot {
        off: 0x6c,
        slot: 27,
        target: 0x6f02_1740,
    },
    FamilyVtSharedSlot {
        off: 0x70,
        slot: 28,
        target: 0x6f02_17e0,
    },
    FamilyVtSharedSlot {
        off: 0x74,
        slot: 29,
        target: 0x6f02_17c0,
    },
    FamilyVtSharedSlot {
        off: 0x78,
        slot: 30,
        target: 0x6f6b_6510,
    },
    FamilyVtSharedSlot {
        off: 0x7c,
        slot: 31,
        target: 0x6f6b_78b0,
    },
    FamilyVtSharedSlot {
        off: 0x80,
        slot: 32,
        target: 0x6f4a_88c0,
    },
    FamilyVtSharedSlot {
        off: 0x94,
        slot: 37,
        target: 0x6f4a_f600,
    },
    FamilyVtSharedSlot {
        off: 0x98,
        slot: 38,
        target: 0x6f6b_2b50,
    },
];

/// 差异槽 18 个偏移（EV7 §4.4；八族目标地址见摘要 §4.4 全表，**只登记偏移与
/// 地址谱，不按类名推断业务名**；八族异值全表由探针摘要承载）。
pub const FAMILY_VT_VARYING_SLOT_OFFSETS: [u32; 18] = [
    0x04, 0x0c, 0x1c, 0x28, 0x34, 0x38, 0x3c, 0x44, 0x48, 0x4c, 0x58, 0x84, 0x88, 0x8c, 0x90, 0x9c,
    0xa0, 0xa4,
];

/// 槽 38（+0x98）＝共享前驱体（E13ad/EV7 §4.3）：八表同值 0x6f6b2b50；+0x9c=安装
/// body 壳／+0xa0=NULL 壳（EV6 §C 八族表）；+0xa4=各族撤消副产品体（八表异值）。
pub const FAMILY_VT_SLOT38_SHARED_PRED: u32 = 0x6f6b_2b50;

/// CMissileDrain 43rd 槽目标体（+0xa8 真槽；体内含 0x6f0434f0／0x6f043700 记录填充
/// 调用——其余七族 +0xa8 起是表尾异质数据，见 [`FAMILY_VT_TAIL_FIRST_DWORD`]）。
pub const CM_DRAIN_EXTRA_SLOT_TARGET: u32 = 0x6f5b_6340;

/// 八族表尾首 dword 行（EV7 §4.5：**因族而异，不可统一按「辅表 COL 头」读**；
/// `kind`＝形态分类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FamilyVtTailDword {
    /// 族名。
    pub family: &'static str,
    /// 表尾首 dword 读址（42 槽族 +0xa8／Drain 43 槽 +0xac）。
    pub addr: u32,
    /// 首 dword 值。
    pub value: u32,
    /// 形态分类（COL 头／ASCII 字符串区／其他）。
    pub kind: &'static str,
}

/// 八族表尾首 dword（EV7 §4.5 逐行；addr＝基址+表尾偏移机械推导，value＝摘要
/// §4.5 钉值）：COL 头三族／ASCII 串三族／其他一族／Drain 的表尾在 +0xac（多一槽
/// 后移）。
///
/// **〔E13ak/EV8 §2.3 表尾真身句〕**：EV7「表尾首 dword＝COL 头/ASCII 串/多一槽，
/// 不统一读」由此得完整结构解释——表尾不是「辅表」，是 .rdata 的相邻排布＝
/// 〔可选 C 字符串字面量块（零结尾＋NUL 对齐填充）〕→〔邻类 `InstanceGenerator`
/// 三槽表〕→〔邻类主表〕。逐族：ChainLightning 无串块（尾 IG=CMissileChainLightning
/// ＋主表 50 槽）；SpiritLink 无串块（CBuffSpiritLink＋216 槽）；Drain 无串块
/// （CBuffDrainBonus＋215 槽）；ForkedLightning 串 `"CAbilityForkedLightning"／
/// "CMissileForkedLightning"`（CBuffFrostArmor＋215）；LightningAttack 5 串
/// （CAbilityLocustSwarm＋267）；ManaBurn 3 串含格式串 `"-%d"`（尾 IG=CMissileManaFlare
/// ＋主表 42——与 ManaFlare 表头 IG 表同址互证）；ManaFlare 无串块（CBuffManaFlareAoe
/// ＋215）；CRopeBase `"CRope"／"CRopeBase"`（CDelayedAreaDamage＋30）。其中
/// `"C<族名>"` 串正是该族 slot22 类型名 getter 的返回字面量（[`FAMILY_S7_TYPE_ID`]
/// 邻域语义面）；邻类主表＝邻类范围，只登记不解读。
pub const FAMILY_VT_TAIL_FIRST_DWORD: [FamilyVtTailDword; 8] = [
    FamilyVtTailDword {
        family: "CEffectChainLightning",
        addr: 0x6f9c_9270,
        value: 0x6fa9_8220,
        kind: "COL头 '.?AV?$InstanceGenerator@VCMissileChainLightning@@@@'",
    },
    FamilyVtTailDword {
        family: "CMissileSpiritLink",
        addr: 0x6f9e_3434,
        value: 0x6faa_0650,
        kind: "COL头 '.?AV?$InstanceGenerator@VCBuffSpiritLink@@@@'",
    },
    FamilyVtTailDword {
        family: "CMissileDrain",
        addr: 0x6fa2_03d4,
        value: 0x6fab_4ebc,
        kind: "COL头 '.?AV?$InstanceGenerator@VCBuffDrainBonus@@@@'（+0xac＝43 槽后移）",
    },
    FamilyVtTailDword {
        family: "CMissileForkedLightning",
        addr: 0x6fa3_0f00,
        value: 0x6962_4143,
        kind: "ASCII串数据 'CAbi…'（LE 43 41 62 69）",
    },
    FamilyVtTailDword {
        family: "CMissileLightningAttack",
        addr: 0x6fa3_c0dc,
        value: 0x6962_4143,
        kind: "ASCII串数据 'CAbi…'",
    },
    FamilyVtTailDword {
        family: "CMissileManaBurn",
        addr: 0x6fa3_f178,
        value: 0x6962_4143,
        kind: "ASCII串数据 'CAbi…'",
    },
    FamilyVtTailDword {
        family: "CMissileManaFlare",
        addr: 0x6fa3_f260,
        value: 0x6fab_eb24,
        kind: "COL头 '.?AV?$InstanceGenerator@VCBuffManaFlareAoe@@@@'",
    },
    FamilyVtTailDword {
        family: "CRopeBase",
        addr: 0x6fa5_0a54,
        value: 0x706f_5243,
        kind: "其他 'CRop…'（LE 43 52 6f 70）",
    },
];

// ── E13ak IG 表句＋WSIM 槽号换算句／E13am 类型 ID 表＋记录索引与周期常量句
//    （SPLAT-STRIP-EV8 §2.2/§2.3/§5；登记面不接线） ──

/// **〔E13ak/EV8 §2.2 表头 IG 表句〕**：八族主表基址−0x10 处紧邻一张
/// `InstanceGenerator<F>` 三槽表（COL＝`.?AV?$InstanceGenerator@V<族名>@@@@`），
/// 三槽占 `[igv, igv+0xc)`，其后即主表 COL 指针位；八族 IG 类名逐族断言全对
/// （摘要 §2.2）。逐族表头 IG 表基址＝主表 base−0x10：0x6f9c91b8／0x6f9e337c／
/// 0x6fa20318／0x6fa30e48／0x6fa3c024／0x6fa3f0c0／0x6fa3f1a8／0x6fa5099c
/// （机械推导式＝[`FAMILY_VT_TABLE_ROWS`] base−0x10，八行全数成立）。
/// **〔E13ak/EV8 §2.3 WSIM 槽号换算句〕**：`e0231-wsimsub-ev-static` 普查行以
/// IG 三槽表基址记 `vft=`，其 s17/s18/s19（+0x44/+0x48/+0x4c）实读落在本档主表
/// +0x34/+0x38/+0x3c＝slot13/14/15（**槽号偏 +4**）；八行机械核对成立（e0231 已自注
/// 「generator 小表跨界读」，两档以本换算互指）。
///
/// **〔E13am/EV8 §5.1 s7 类型 ID 表〕**（`mov eax,imm; ret` 6B；字串按 LE/BE 并列
/// 登记，不解释类名字义〔E-0250 口径〕）：八族＋CRope 基类共 9 行；参照同槽同类＝
/// CAgent `'aga+'`（E-0178）/CUnit `'u3w+'`（EV7）。
/// **〔E13am/EV8 §5.3 s34 记录索引字段偏移句〕**：getter 体 `mov eax,[ecx+disp]; ret`
/// 字段偏移因族而异——六族 +0x78、**Drain +0xb4、ManaFlare +0xa0**（勘正 EV7 §A
/// 「s34 取记录 id」的统一偏移读法）；CRope 基值 0x6f49f070＝`or eax,-1; ret` 恒返 −1。
/// **〔E13am/EV8 §5.4 s36 周期覆写句〕**：出参写 DAT_6fb593bc（0x3dcccccd＝0.1f）
/// 六族／Drain 写 DAT_6fbb81d4（0.0f，[`CB_FASTPATH_UNPROVEN_NOTES`] 同址只读定谳）／
/// CRopeBase 0x6f6b3630 39B 按 [this+0x20] bit1 二选一。s37 衰减步长＝s35()≠0?12:25
/// （0xfffffff3+0x19 机械形，§5.6）。s10 数值 getter N＝{ChainLightning 14/SpiritLink
/// 10/Drain 14/ForkedLightning 10/LightningAttack 11/ManaBurn 14/ManaFlare 15/
/// CRopeBase 11}（业务名未证＝EV8 §I.4 沿留）。**登记面不接线**＝产品不建模族对象。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FamilyS7TypeIdRow {
    /// 族名（CRope＝基类行）。
    pub family: &'static str,
    /// s7 getter 体地址（`mov eax,imm32; ret` 6B）。
    pub body: u32,
    /// 返回 imm32（4CC；LE/BE 字串并列见摘要 §5.1）。
    pub imm: u32,
}

/// s7 类型 ID getter 八族 4CC 表（EV8 §5.1 逐行钉值；登记面不接线）。
pub const FAMILY_S7_TYPE_ID: [FamilyS7TypeIdRow; 9] = [
    FamilyS7TypeIdRow {
        family: "CEffectChainLightning",
        body: 0x6f4b_c010,
        imm: 0x584f_636c,
    },
    FamilyS7TypeIdRow {
        family: "CMissileSpiritLink",
        body: 0x6f4f_9f20,
        imm: 0x4d73_706c,
    },
    FamilyS7TypeIdRow {
        family: "CMissileDrain",
        body: 0x6f5c_9700,
        imm: 0x4d4e_6472,
    },
    FamilyS7TypeIdRow {
        family: "CMissileForkedLightning",
        body: 0x6f5c_9740,
        imm: 0x4d4e_666c,
    },
    FamilyS7TypeIdRow {
        family: "CMissileLightningAttack",
        body: 0x6f61_e400,
        imm: 0x4d6c_6974,
    },
    FamilyS7TypeIdRow {
        family: "CMissileManaBurn",
        body: 0x6f61_e410,
        imm: 0x4d45_6d62,
    },
    FamilyS7TypeIdRow {
        family: "CMissileManaFlare",
        body: 0x6f61_e420,
        imm: 0x4d6d_666c,
    },
    FamilyS7TypeIdRow {
        family: "CRopeBase",
        body: 0x6f6b_4bd0,
        imm: 0x4d4e_6664,
    },
    FamilyS7TypeIdRow {
        family: "CRope（基类）",
        body: 0x6f6b_4bc0,
        imm: 0x422d_526f,
    },
];

/// 显式缺席登记面（E13c–E13w＋E13ad–E13aj＋E13ak–E13ar 消费后余额＝EV8 §I 沿留；
/// 本模块零建模零猜测的边界清单）。
pub const ABSENT_FACES: [&str; 7] = [
    "设备带 vt 其余槽目标体内部（wrapper 谱 0x50/0x54/0x5c/0x60/0x6c/0x70/0x74）＝GL 面归设备带 E-0254 沿留（纯虚五槽业务命名已落 E13r＝slot1/9/12/13/14）",
    "设备带帧统计/帧调度/索引 getter 面＝E13x 读方链已定谳（登记面，产品不建模＝EV6 §G7：索引 2 全 .text 零业务读方、[dev+0x5c] 生命周期单帧）",
    "条带体尾段 [0x6f87ada8,0x6f87af3f) 站面＝E13ab 已转录＋E13ai 407B 端点定谳（TAIL_STATION_ROLES 表登记不接线：折叠点/法线载体 [esp+0x30..0x44] 上游装配链未逐指令）",
    "CAgentBaseAbs+0x54 槽6 接收方类名（E-0267 记 CTriggerRegion）＝跨档归属沿留＝EV7 §H2（字段定性已定谳＝引用计数对象指针〔E13ae 落码，载体 fx_env::lightning〕；slot38 共享前驱体/安装体真身＝EV7 §A 清账）",
    "FUN_6f66edb0 运行期未证四点＋FUN_6f66ed10 朝向语义/+0x230..0x23c 四域业务名＝EV7 §H3/H4 沿留（静态站序已落 E13af＝EV7 §C 清账，载体 fx_env::lightning）",
    "八族 42 槽业务名余额（s10 数值 getter／s35 关联对象／s36 周期覆写＝形状已登记 E13am，业务名未证＝EV8 §I.4）＋槽体/三体数值对拍＝运行期面（EV8 §I.5）；EV7 §H1/H5 已由 EV8 清账＝129 体逐体＋表尾真身全转录（E13ak–E13ao 登记面）",
    "驱动宿主运行期接线（wf 走查体 vt 槽 12 op0x14 面）＝bin/game_client 零触碰沿留＝EV7 §H6 原样；巡检节流器业务语义名＝§G6 登记不越证；设备带登记面＝EV7 §H7（EV6 §A 口径维持）；GL 提交面汇合点＝设备带 E-0254 不越证",
];
