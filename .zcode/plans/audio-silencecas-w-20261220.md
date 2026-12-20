# AUDIO-SILENCECAS-W（audio 台账轮 100·消费落码）任务记录

## 目标

消费 docs/tracks/tr-audio.md 可写刀⑤「静音旗停播级联模型」（12-20 轮 92 AUDIO-HITCC-EV 挂出·取证已闭可落码·纯模型层）：级联链 `0x6f339290→0x6f33a250→0x6f33b120→B 0x6f144e00→stop_sample 0x6f1712d0`，三全局句柄 {0x6fbe61cc/0x6fbe61d0/0x6fbe5b5c}，主静音旗 [0x6fb6949c]/位字 [0x6fb694a4]。

## 开工对账（2026-12-20）

- 开工 fetch：HEAD == origin/main == `2ea72b82a`（RENDER-LOCKVT-EV render R257；较派工基点 dc2b89210 前移一笔，与本面零共享档交集）。
- 台账末节现读 `.zcode/plans/audio-asset-ledger.md` 轮 99（AUDIO-POOLDEEP-EV 3cb30ea19 已落库）→ 本窗取**轮 100**（「## 轮 100」零占用）。
- tr-audio 可写刀⑤现文：仍挂「取证已闭可落码」未被任何窗消费＝任务面有效，非核转。
- sentinel --fix：clean。盘面他窗在途件（M probe_render_sdbhost20_ev.py / M audio-hitcc-ev.txt / M render-sdbhost20-ev.txt / ?? .local_q2sub_ledger_tail.txt）零触碰零卷入。
- Game.dll sha256 `e04d1716…0c3a` 动前实跑一致（testdata/WarcraftIIIFrozenThrone/Game.dll，13187048B）。

## 证据 ID 与资源/REA 依赖（消费面·零新 REA job）

- **E-0291**：`docs/evidence/e0291.md` 取证注记十六③⑤（级联链与常量面·轮 92）、注记十八④（判定门 0x6f33a250/装载臂 0x6f33c360/停后重装臂 0x6f339af0 own-body·轮 93 沿留④闭合）、注记二十③（参数化重布防体 0x6f339c60＝三通道全零死体候选）。
- 摘要（**读 HEAD 版**——盘面 audio-hitcc-ev.txt 为他窗在途 M 件零触碰）：`evidence/summaries/audio-hitcc-ev.txt`（235/235·a521feb3…d034）、`audio-hitcc2-ev.txt`（223/223·37d0d330…e58a）、`audio-hitcc3-ev.txt`（92/92·7564da49…e43e）。
- 探针 PIN＝SEQ 机读源：`evidence/parsers/probe_audio_hitcc_ev.py`（旗门/停链助手/B/收尾体/位字原语尾跳钉）、`probe_audio_hitcc2_ev.py`（判定门/装载臂/停后重装臂 SEQ）、`probe_audio_hitcc3_ev.py`。
- callee 既档：e0279.md 增补⑳③（L659 收尾体语义 join／L655 STOP_INNER／L656 延迟释放体）、E-0129 事实④（清挂起/定时/停止链）、E-0170（定时建柄包装）、E-0324（ResumeMusic native）。
- 在库模型单源复用：`crates/war3/src/audio/category.rs`（位字单源/WordView.clear/raise/MUSIC_ENTRY/music_entry 差集双态）、`backend.rs`（AudioBackend/StopScope::Handle＝0x6f1712d0 停播面）、`global.rs`/`chain.rs` 锚（MASTER_ALT_GATE/MUSIC_HANDLES/PENDING_MUSIC/MUSIC_ACTIVE/MUSIC_LOAD_FAILED/VARIANT_COUNT/MASTER_OBJECT/SCREEN_MUSIC_LOOKUP/STOP_INNER）。

## 机械勘误候选（本窗新发现·登记）

**布防间隔字注记「0x3d4ccccd=0.08f」＝值换算误**：hex 三档（E-0129 事实④/e0279.md 增补⑳③ L659/e0291 注记十六）机读一致；f32 解码 `0x3d4ccccd`＝0.05（0.05000000074505806），0.08f 位形＝0x3da3d70a。hex 为机读权威，产品钉 hex＋f32 解码 0.05；历史节原文不回改，消费注记登记。

## 证据契约（写码前落笔）

七体逐句转录（SEQ 机读·分支方向/杀柄序/布防旗 0/1 异形/主句柄不清零逐条）：

1. **旗门/存体 `FUN_6f339290`**（46B/15 ret_cc2）：`cmp [0x6fb6949c],ecx; jne 存`；等值路 `test edx,edx; je ret`（edx=第二实参·语义未证）；存后 `test ecx,ecx`：ecx==0 → `call 0x6f33a250` 判定门，通过→`xor ecx,ecx; jmp 0x6f33b120` 停链（级联），不过→ret；ecx≠0 → `xor ecx,ecx; jmp 0x6f33c360` 装载臂。
2. **判定门 `FUN_6f33a250`**（28B/10 ret_cc4）：`mov ecx,[0x6fbe5b5c]; test; je 0` → `call 0x6f144c10` 检查体(ecx=主句柄)，`test eax; je 0` → 返 1。E8 恰 7 站宿主 {0x6f329be0/0x6f3308e0/0x6f339290/0x6f339be0/0x6f339c60/0x6f33b670/0x6f33d870}（注记十八④）。
3. **音乐停链助手 `FUN_6f33b120`**（99B/25 ret_cc13）：主句柄空门 `cmp [0x6fbe5b5c],0→ret`；杀柄 `0x6f057790`（**先布防槽 [0x6fbe61cc] 后挂起槽 [0x6fbe61d0]**·各自非零才杀·各清零）；`mov ecx,[主句柄]; call 0x6f144c10`；检查体==0→ret；≠0 → `test esi(入参)`：≠0→`jne 0x6f339be0` 收尾布防，==0→`mov ecx,[主句柄]; jmp B`。
4. **单句柄停播体 B `FUN_6f144e00`**（37B/13 ret_cc11）：`esi=ecx; test; je ret`；EnterCS(0x6fbda770/0x6f1577e0) → `call 0x6f1712d0(handle)` stop_sample+set_sample_volume → LeaveCS(0x6f158440) 尾跳。**主句柄不清零**（SEQ 零 [0x6fbe5b5c] 写站）。
5. **收尾体/定时布防 `FUN_6f339be0`**（115B/23 ret_cc13；e0279 增补⑳③ L659 join）：杀柄（**先挂起槽后布防槽**·与停链助手反序·机读）＋双清 → `call 判定门`；不过→ret；过 → `[0x6fb69494]=1＋ecx=0x6f3308e0＋[0x6fbe61d4]=0x3e8＋[0x6fbe5b54]=1＋[esp]=0x3d4ccccd → call 0x6f057d50 → [0x6fbe61cc]=eax`。宿主 0x6f33bb90（ptm·站 0x6f33bc0c）。
6. **装载臂 `FUN_6f33c360`**（182B/49 ret_cc10；E9 恰 4 站宿主 {0x6f1f32d0 ResumeMusic native/0x6f339290/0x6f339af0/0x6f33e1c0}·E8 零＝纯尾跳频道）：`cmp [0x6fb6949c],0→je ret`；`[0x6fbe5b60]`≠0→`call 0x6f32df30` 清核，返非零→ret；主句柄≠0→检查体，非零→ret，零→播放提交支（`edx=[0x6fb694a0]`·esi≠0 时 `cmovne edx,eax`（=检查体返回 0）·`mov ecx,[主句柄]·push -1·push [0x6fb69490]·push eax`→`call 0x6f145020`）；esi==0→ret；esi≠0→定时重布防同族形（`[0x6fb69494]=1＋[0x6fbe61d4]=0x3e8＋**[0x6fbe5b54]=0**＋0.08 间隔→[0x6fbe61cc]=eax`）；主句柄==0 支：`[0x6fbe5f7c]==0→jmp 0x6f33d840` 轻量面，≠0→`push 0;push 0;push -1;xor edx;xor ecx;call 0x6f33b540`。
7. **停后重装臂 `FUN_6f339af0`**（51B/10 jmp_tail_cc13）：`[0x6fbe5b60]`≠0→`mov edx,1; call 0x6f33d940`（STOP_INNER）＋`mov ecx,[0x6fbe5b60]; call 0x6f33a300`＋`[0x6fbe5b60]=0`；尾 `mov ecx,1; jmp 装载臂`＝停止后立即重装载。
8. **native 面**：StopMusic thunk `0x6f1f81f0`（12B/5 jmp_tail）→停链助手；ResumeMusic native `0x6f1f32d0` E9→装载臂。位字原语 clear `0x6f3399d0`/raise `0x6f339a60` E9 尾跳站 {0x6f339a54/0x6f339ae6}→旗门（实参态未证）。

未证边界（注入替身/事件承载，不补猜）：检查体 `FUN_6f144c10`（15B/7·callee 0x6f170260·e0279 增补⑳③「C1/C2/C3 共同判定门源」）本体语义；旗门第二实参 edx；播放提交旗字 [0x6fb694a0]；清核 0x6f32df30/轻量面 0x6f33d840 语义；native 入口实参态；0x6f339c60 运行期间接通道（死体候选承原样）；临界区（单线程模型不仿真）。

## 验收向量（audio_music_cascade_e0291）

- V0 体锚/extent 钉表 10 行＋上游/引用站表（旗门 E9 两站/判定门 E8 七站/装载臂 E9 四站/停链助手引用三站/B 唯一站 0x6f33b17c）。
- V1 旗门等值路：edx==0→纯 ret（零事件零改写）；edx≠0→进存路。
- V2 旗门差集路 ecx=0＋判定门假→ret（alt_gate=0·零停播零杀柄）。
- V3 旗门差集路 ecx=0＋判定门真→停播级联全链（事件序＝判定门检查→杀布防→杀挂起→停链检查→B 停播 Handle(主句柄)；armed/pending 双清·主句柄保持·alt_gate=0）。
- V4 旗门 ecx≠0→装载臂（entry=0）。
- V5 判定门三臂（主句柄 0／检查体 0／双非零）。
- V6 停链助手：主句柄 0 即 ret；检查体 0→杀柄双清后**零停播零布防**。
- V7 停链助手入参≠0→收尾布防（杀柄序＝先挂起后布防·反序断言；布防四存储 {load_failed=1·delay=0x3e8·flag=1·armed=ret}·timer_arm 实参 {0x6f3308e0·0x3d4ccccd}）。
- V8 B 体：句柄 0 零停播；非零恰一次 StopScope::Handle；主句柄不清零。
- V9 装载臂矩阵七臂（ret 门/清核非零 ret/检查体非零 ret/播放提交 edx 两态＋重布防 flag=0/轻量面/查找全零参）。
- V10 停后重装臂（active≠0 支三事件＋active=0→装载臂 entry=1；active==0 直通）。
- V11 间隔字勘误候选机械解码（0x3d4ccccd→0.05；0.08f→0x3da3d70a）。
- V12 位字差集联动（WordView.clear(MUSIC)/raise(MUSIC)→music_entry 双态→旗门级联端到端·进程位字串行闸）。

## 实现范围

- `crates/war3/src/audio/music_cascade.rs`（新子模块）：体锚/extent 钉表＋全局锚（新锚 ARMED_HANDLE 0x6fbe61cc/ARM_DELAY 0x6fbe61d4/ARM_FLAG 0x6fbe5b54/SUBMIT_FLAG_WORD 0x6fb694a0·间隔字常量）＋状态结构镜像＋注入面（checker/kill/timer_arm/clear_core/events/backend）＋七体转录函数＋事件枚举。
- `crates/war3/src/audio.rs`：`pub mod music_cascade;` 挂载。
- `crates/war3/tests/audio_music_cascade_e0291.rs`（新验收套件 V0–V12）。
- **不改** `director.rs::apply_audio_toggle`（bit9 停链臂由 0x6f33d870 形换级联链面＝宿主接线，沿留归属窗）；不改既有套件。

## 未决项/沿留（轮 101 起·按需）

- ①宿主接线刀：`apply_audio_toggle` bit9 停链臂 0x6f33d870 形→级联模型替换＋AudioDirector 持 MusicCascadeState（三句柄进程全局承载形裁决归接线窗）。
- ②检查体 0x6f144c10 own-body 逐句（15B/7·callee 0x6f170260 谱）＝取证域窗。
- ③旗门第二实参 edx 与位字原语尾跳站实参态（0x6f339a54/0x6f339ae6 前 SEQ 段）＝取证域窗。
- ④0x6f339c60 参数化重布防体运行期间接通道（死体候选复核·他机承原样）；⑤'.G'/'.I' 承原样。
- ⑥native StopMusic/ResumeMusic 入口实参态（JASS 分派帧面）。

## 验证结果

- 定向套件 `audio_music_cascade_e0291`（cargo test --workspace --test 形）：**14 passed 0 failed** EXIT 0（首跑 12/14 红＋二跑 13/14 红全检查侧钉值笔误四笔＝V7 双清断言漏布防回写盖过/V9③④⑤事件流期望漏 CheckerCalled 前置/assert 消息串花括号未 `{{}}` 转义/BackendCall 私有模块路径——模型零改动，期望值对 SEQ 改检查侧；`cargo test -p` 形未用＝workspace 形与全量门同指纹）。
- 同域回归九套件：**83 passed 0 failed** EXIT 0（audio_backend 10＋audio_category_e0279 5＋e0279b 7＋audio_e0129 4＋audio_pool 5＋audio_silence_band_r82 9＋audio_sm_console 9＋audio_splatkeys 28＋audio_variant 6）。
- `cargo check -p war3 --lib` EXIT 0；rustfmt --edition 2021 三触及件（music_cascade.rs/audio.rs/套件）--check CLEAN。
- 全量未跑（多窗口令）。零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台。
