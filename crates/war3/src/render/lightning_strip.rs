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
//!   EV9 消费（第 75 轮 W12；零 REA job 摘要 37/37，sha256 `60c8c09a…dd00b`）：〔E13as〕
//!   s35 业务名定谳＝「关联对象型签校验谓词」（期望值＝CAbilityChainLightning 类型 ID
//!   0x414f636c 'lcOA'；期望值函数 0x6f4b8930／虚表体 0x6f4bbaf0 双钉；COL 0x6fa97f98/
//!   TD `.?AVCAbilityChainLightning@@`；slot7 偏移 +0x1c 与 s35 体虚调槽对合）＋s37
//!   步长分支语义句＝关联对象非 CAbilityChainLightning 型时步长 12 否则 25；〔E13at〕
//!   s10 负结论定谳＝读方三通道全负（[reg+0x28] 47 站甄别零业务读方＋slot9 转发壳丢
//!   返回值＋八体零外部 E8/E9＋返回值静态零消费）＝不落猜测名沿留运行期（EV9 §I.5
//!   对拍观察）＋值域谱 {0（CAgent 基）,10（CRope 基）,11,14,15}；〔E13au〕s36 业务名
//!   定谳＝「0xd01a3 周期事件间隔供给体」（0.1f 写形六类普查 0 站＝编译期常量；s30
//!   注册 this＝[+0x64] CAgentTimer 子对象；Drain 0.0f 不注册走 s42 独立周期源；
//!   CRopeBase bit1＝缺省周期衰减启用旗）；〔E13av〕SLK 语料对照负结论＝三字段零
//!   对应列（登记面注记，产品不建模；列名扫描方法＝E-0340EV3 Balance 'type' 列 join
//!   配方借注仅指认零落码）——载体＝`lightning_strip/family_vt`（E13am 块注记升级）。
//!   EV10 消费（第 77 轮 W13；零 REA job 摘要 31/31，sha256 `4842a960…713f`）：〔E13aw〕
//!   s35 A 组 5 站消费面定谳＝**TRef 型签门获取形**（五站 0x6f421540/0x6f435acf/
//!   0x6f44b21f/0x6f459d4a/0x6f4c6e72 字节级同构窗 call 6f4b8930→mov edx,[obj];
//!   mov ecx,obj→mov esi/edi,eax→slot7→mov edx,esi/edi; mov ecx,eax→call 6f02fbf0；
//!   **期望值消费站＝FUN_6f02fbf0 的 edx 实参**（期望值 'lcOA' 0x414f636c）、ecx＝
//!   slot7 虚调返回（对象实际类型 ID）；窗内 cmp/test 读站 0＝消费站唯一为 edx
//!   实参装载；EV9「伪码未显式消费」＝Ghidra 寄存器实参原型未解析伪影销案＝
//!   EV9 §E.2；E-0231 FUN_6f0380b0/E-0278 DialogCreate/E-0292 同形底座对合）＋
//!   五宿主归属＝0x6f4c6e10＝CAbilityChainLightning 虚表 slot271（0x6f9c91b0）＝
//!   CAbilityHealingWave 虚表 slot271（0x6fa33644）＝基类共享虚方法未覆写形＋
//!   0x6f4214d0 唯一 caller FUN_6f454eb0＋三助手 0x6f435a90/6f44b210/6f459cf0
//!   静态六通道零引用＝运行期触达未决死码候选不裁＝域归属 CAbility 域（'whOA'
//!   类身份定谳＝CAbilityHealingWave 归能力域窗；产品不建模登记面）；〔E13ax〕
//!   EV8「s35 57B/22条」记法裁定＝实测 20 条/54B [0x6f4bf040,0x6f4bf076)（EV8
//!   过扫粘连记法＝跨体 +3B/+2 条；54B 为准 EV8 原句不动勘误体例；产品侧零 s35
//!   体长锚＝无写码改动候选）；〔E13ay〕EV8 §H3 抽核定谳登记面＝operand-hit
//!   3586/416（EV8 §9 对合）＋直压站修正参槽 105 对/631 站（窗未解 352 站）＋
//!   抽核高频 24 体零写通（含 FUN_6f6773f0 param_1 门保护早退体）覆盖 462/631
//!   ＝73%＝抽核集零写通定谳长尾沿留——载体＝`lightning_strip/family_vt`
//!   （E13aw–E13ay 块注记升级）。
//!   EV11 消费（第 79 轮 W14；零 REA job 摘要 20/20，sha256 `5034441c…3c0a`）：〔EV11
//!   §A〕§H3 长尾 callee 精化清账＝≥2 站 callee 37 体逐体写通核＝0（regex 三形
//!   `\*param_N\s*=`／`\*\(param_N[^)]*\)\s*=`／`param_N\[[^\]]*\]\s*=` 带 `(?!=)`
//!   负向断言逐体逐对零命中；在档 0x6f6b1660 param_2 写通 0＝EV8 §C 缩放系数实参形
//!   互证）＝记法精化＝**EV10 G5.4 regex `\s*=` 吞 `==` 比较读形误报勘正候选本窗
//!   定谳**（EV10 24 体结果不受影响＝其唯一命中 FUN_6f6773f0 已 gate-protected 特判
//!   消化）＋门族扩员＝0x6f64bfb0（`*param_1 == DAT_6fbb81d4`→FUN_6f66e050+return，
//!   同 FUN_6f6773f0 门保护早退形）/0x6f209f40（`*param_6 == DAT_6fbb81d4` 分支门
//!   比较读形）两枚＝覆盖推进 462+142＝**604/631 站（95%）**＝抽核集零写通定谳经长尾
//!   复现扩证（零浮点常量取址传参后被调方不回写＝静态面闭合收窄至 1 站对余量）＋余量
//!   27 站＝27 个 1 站对沿留（运行期对拍可一并覆盖）；〔EV11 §B〕352 窗未解直压站
//!   全量分类闭合＝间呼 343（32 形全 `call [reg(±disp)]` 虚派发谱＝被调方静态未知
//!   本质不闭合形谱登记，零 CRope 域站＝EV10 §D 负结论维持）＋jmp 前向 8＋jmp 回边 1
//!   （尾跳 9 站 resolve 同体对合＝本体内分支/回边站非跨体消费，6 目标 head 全非
//!   prologue 互证）＝352 站无未定语义站残留；〔EV11 §C〕0x6f7c–0x7d·0x81 域类身份
//!   细裁＝CEventTimerEvent（五体 0x6f7c7010/6f7d1740/6f7d7780/6f7d7960/6f7d7af0
//!   虚表 slot390/5276/5791/5799/5815，vtable 基 0x6fa5d8e0，COL/TD join 零桥定谳；
//!   三松散站 0x6f7c7437/0x6f7d4d17 同字节副本 ff e0 尾跳形函数边界盲区登记＋
//!   0x6f816cd6 同族前缀变体）＝s10 两步派发站宿主域＝**域后续消费归事件域窗，产品
//!   不建模（登记面）**——载体＝`lightning_strip/family_vt`（E13am 块注记升级）。
//!   EV12 消费（第 81 轮 W15；零 REA job 摘要 27/27，sha256 `07342350…ab7a`）：〔EV12
//!   §A〕§H3 直压站面**静态全闭销案**＝长尾余量 27 个 1 站对逐体写通核＝0（regex 三形
//!   带 `(?!=)`＋门比较读形特判逐对零命中；27 体伪码＝在档复用 7〔0x6f03baf0/0x6f052f30/
//!   0x6f108da0/0x6f11df40/0x6f11ff20/0x6f25c6f0/0x6f2676d0 路径＋sha256 双钉〕＋本窗 job
//!   batch_decompile 20＋resolve 20 站全自容器＝真函数入口）＝覆盖推进 462（EV10 抽核
//!   24 体）＋142（EV11 长尾 37 体）＋27（本窗 1 站对 27 体）＝**631/631 站（100%）**
//!   （EV11「604/631 站（95%），余量＝27 个 1 站对沿留」余量句销案；105 对三批全闭合）；
//!   〔EV12 §B〕广义站台实参交叉核＝配对槽漂移封死＝逐站窗口实参表解码（capstone，DAT
//!   push 起至首 call）27 站 callee 全对合＋dat_param＝配对槽 27/27 全等（修正参槽公式
//!   npush+1 站级验证＝EV10 G5.2 配对面独立复核）＋体内全参写形扫描真写通（写向 DAT
//!   指针参）＝0＋值传播 5 体 6 处（param_1←reg=eax＝`lea eax,[ebp±x]` 装载调用方局部
//!   缓冲后 push＝出参缓冲收常量值非常量写回＝**0.0f 值拷贝**；0x6f03baf0/0x6f47ae90/
//!   0x6f4f77c0×2/0x6f546f20/0x6f66a080；0x6f11ff20 param_5/6 同值传播类）＋读形用法面
//!   （比较/装载/转传）＋**转递面沿留登记**（0x6f66a080 param_2→FUN_6f67f7e0 体不在档
//!   ＝单层口径外归域窗按需）；〔EV12 §C〕门族第三枚＝0x6f6053c0（`if (*param_3 ==
//!   DAT_6fbb81d4)` 两分支派发门＝真支 FUN_6f61bc20()／假支 FUN_6f61bc30(0,0,1,1)→
//!   两支汇合 FUN_6f46f440(uVar1,0,0,1,1)→非空 vt+0x358() 早退／空 FUN_6f5f3be0()/
//!   FUN_6f5f3ca0() vt+0x324()→尾 vt+0x354()）＝门族累计四枚（FUN_6f6773f0 param_1/
//!   0x6f64bfb0 param_1/0x6f209f40 param_6/0x6f6053c0 param_3）；〔EV12 §D〕EV10 §F
//!   余额维持核＝三助手 rdata 零锚维持＋'msAA'/'whOA' 能力域窗维持＋EV8 §I 余项原样
//!   ＋s10 N 量纲运行期面维持（§I.5 对拍观察归他机）；〔EV12 §E〕CEventTimerEvent 域
//!   归属登记现读维持＝域后续消费归事件域窗——载体＝`lightning_strip/family_vt`
//!   （E13am 块注记升级 EV12 §A/§B/§C 三段）。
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
//!   - s10 业务名静态不可证＝EV9 §B 负结论定谳（读方三通道全负＝不落猜测名）沿留
//!     运行期面（EV9 §I.5 对拍观察）＋s35 A 组 5 站消费面已定谳〔E13aw＝EV10 §A 消费
//!     ＝TRef 型签门 FUN_6f02fbf0 edx 实参；EV9 §E.2 销案〕＋三助手运行期触达面沿留
//!     归能力域窗〔EV10 §F＝EV11 §D＝EV12 §D 维持〕＋s35/s36 业务名已定谳〔E13as/E13au＝EV9 §A/§C 消费〕；
//!     槽体/三体数值对拍＝运行期面（EV8 §I.5；EV7 §H1/H5 已由 EV8 清账＝129 体逐体
//!     ＋表尾真身全转录〔E13ak–E13ao 登记面〕）；
//!   - 巡检节流器 FUN_6f138ff0/[0x6fbda4c8] 业务语义名＝EV6 §G6 登记不越证
//!     （静态面已全录）；
//!   - 驱动宿主运行期接线（wf 走查体 vt 槽 12 op0x14 面归驱动窗＝EV7 §H6 原样）＋
//!     设备带登记面（EV7 §H7＝EV6 §A 口径维持）＋GL 提交面汇合点（条带体直呼闭包
//!     GL 零命中＝归设备带 E-0254 `FUN_6f0f0f30` GL_MODELVIEW 面；恒等装卸→基 A/B
//!     槽写站 ctx+0x13c/0x16c→ctx+0xbe0=1 脏旗链对合在档不越证）。
//!
//! 驱动宿主（wf 走查体 vt 槽 12 面）＝运行期接线沿留，本模块零 bin/game_client 触碰。

// ── 子模块注记：闪电条带按证据面分文件承载（2026-12-11 拆分班，CODE_AUDIT 第三轮
// 沿留正身消化）——anchors（地址与常量锚＋回调协议站＋装配体＋25 直呼站表）、
// callees（条带体 callee 谱）、gate（六槽惰性恒等填充门序）、identity（恒等基区＋装卸五站）、
// submit（提交骨架 journal 与入口）、vertex_math（E13f 顶点数学叶体）、slots（E13h 六槽
// 消费序三角角色）、tex_quad（E13n 除数门＋E13i quad 半宽基）、tail（E13ab 尾段转录）、
// depth_stack（E13j 状态带 op 谱＋E13u 深度栈）、draw_submit（E13s 栈参通路）、
// frame_stat（E13x 累计值读方链）、leaf（E13w 叶体接线表）、device_vt（E13o/r＋E13aa
// 设备 vt 面）、flush_channels（E13p 冲刷链）、family_vt（E13ag–E13ar 八族主表实测界）；
// 对外路径经 glob 再导出零变更 ──

mod anchors;
mod callees;
mod depth_stack;
mod device_vt;
mod draw_submit;
mod family_vt;
mod flush_channels;
mod frame_stat;
mod gate;
mod identity;
mod leaf;
mod slots;
mod submit;
mod tail;
mod tex_quad;
mod vertex_math;

pub use anchors::*;
pub use callees::*;
pub use depth_stack::*;
pub use device_vt::*;
pub use draw_submit::*;
pub use family_vt::*;
pub use flush_channels::*;
pub use frame_stat::*;
pub use gate::*;
pub use identity::*;
pub use leaf::*;
pub use slots::*;
pub use submit::*;
pub use tail::*;
pub use tex_quad::*;
pub use vertex_math::*;

/// 显式缺席登记面（E13c–E13w＋E13ad–E13aj＋E13ak–E13ar＋E13as–E13av＋E13aw–E13ay＋EV11 §A–§G＋EV12 §A–§F
/// 消费后余额＝EV8 §I＋EV9 §E＋EV12 §F 沿留；本模块零建模零猜测的边界清单）。
pub const ABSENT_FACES: [&str; 7] = [
    "设备带 vt 其余槽目标体内部（wrapper 谱 0x50/0x54/0x5c/0x60/0x6c/0x70/0x74）＝GL 面归设备带 E-0254 沿留（纯虚五槽业务命名已落 E13r＝slot1/9/12/13/14）",
    "设备带帧统计/帧调度/索引 getter 面＝E13x 读方链已定谳（登记面，产品不建模＝EV6 §G7：索引 2 全 .text 零业务读方、[dev+0x5c] 生命周期单帧）",
    "条带体尾段 [0x6f87ada8,0x6f87af3f) 站面＝E13ab 已转录＋E13ai 407B 端点定谳（TAIL_STATION_ROLES 表登记不接线：折叠点/法线载体 [esp+0x30..0x44] 上游装配链未逐指令）",
    "CAgentBaseAbs+0x54 槽6 接收方类名（E-0267 记 CTriggerRegion）＝跨档归属沿留＝EV7 §H2（字段定性已定谳＝引用计数对象指针〔E13ae 落码，载体 fx_env::lightning〕；slot38 共享前驱体/安装体真身＝EV7 §A 清账）",
    "FUN_6f66edb0 运行期未证四点＋FUN_6f66ed10 朝向语义/+0x230..0x23c 四域业务名＝EV7 §H3/H4 沿留（静态站序已落 E13af＝EV7 §C 清账，载体 fx_env::lightning）",
    "s10 业务名静态不可证＝EV9 §B 负结论定谳（读方三通道全负＝不落猜测名）沿留运行期面（EV9 §I.5 对拍观察）＋s35 A 组 5 站消费面已定谳（E13aw＝EV10 §A 消费＝TRef 型签门 FUN_6f02fbf0 edx 实参；EV9 §E.2 销案）＋三助手运行期触达面沿留归能力域窗（EV10 §F）＋s35/s36 业务名已定谳（E13as/E13au＝EV9 §A/§C 消费）；槽体/三体数值对拍＝运行期面（EV8 §I.5）；EV7 §H1/H5 已由 EV8 清账＝129 体逐体＋表尾真身全转录（E13ak–E13ao 登记面）；EV8 §H3 抽核定谳（E13ay＝EV10 §C 消费）＝直压站 105 对/631 站抽核 24 体零写通覆盖 73%＋长尾清账（EV11 §A 消费＝§H3 长尾 37 体零写通＋regex (?!=) 记法精化＋门族扩员 0x6f64bfb0/0x6f209f40）＝写通核覆盖 604/631 站（95%）→余量清账（EV12 §A 消费＝1 站对 27 体逐体写通核 0〔regex 三形带 (?!=)＋门比较读形特判〕＋广义站台实参交叉核＝DAT 指针参零写通·dat_param＝配对槽 27/27 全等〔修正参槽公式站级验证〕）＝写通核覆盖 631/631 站（100%）＝§H3 直压站面静态全闭销案（残余＝运行期对拍面 §I.5 归他机；值传播面〔5 体 param_1 出参缓冲收常量值＝0.0f 值拷贝〕＋转递面〔0x6f66a080 param_2→FUN_6f67f7e0〕登记归域窗按需＋门族第三枚 0x6f6053c0＝门族累计四枚）；352 窗未解站分类闭合（EV11 §B＝间呼 343 形谱登记＋尾跳 9 站 resolve 同体）＝无未定语义站残留；CEventTimerEvent 域归属定谳（EV11 §C＝后续消费归事件域窗，产品不建模＝EV12 §E 现读维持）",
    "驱动宿主运行期接线（wf 走查体 vt 槽 12 op0x14 面）＝bin/game_client 零触碰沿留＝EV7 §H6 原样；巡检节流器业务语义名＝§G6 登记不越证；设备带登记面＝EV7 §H7（EV6 §A 口径维持）；GL 提交面汇合点＝设备带 E-0254 不越证",
];
