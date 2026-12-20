# -*- coding: utf-8 -*-
# AUDIO-NOTIFCHAIN2-EV 探针（audio 台账轮 107·probe_audio_notifchain2_ev.py）：e0291 轮 106 沿留①
# ＝通知链下游孪生体 0x6f0f3220 own-body 体级逐句（192B/73·域窗）
# ＝S0 基线＋轮 99/102/103/105/106 PIN 链 import（probe_audio_notifchain_ev←shorttag←poolget←pooldeep←regchain2）
# ＝S1 twin extent PIN＋e0278 C-B30 双恒等 join（count 73＋iend 0x6f0f32e0）
# ＝S2 全 73 条 SEQ 逐句落档（machine-formatted 零手抄）
# ＝S3 机械解＝增量更新条目遍历体（版本过滤前门＋六路跳表分派＋尾调）
#   （ebx=[ebp+8]=子树基（shell 改写后 this+0x108）·edx=ecx=实例·count 门 [ebx+0x1c]·
#   主环 entry=[ebx+0xc]+off·stride 0x2C＝体 B 同构·kind=[entry+8] ≤5 →跳表 0x6f0f32e0·
#   case2 直跳 skip＝e0278 逐位 join·五实臂 {0x6f0f2630/0x6f0f2500/0x6f0f27d0/0x6f0f2900/
#   0x6f0f2880}＝e0278 G1 event_walk 臂复用·各臂版本门 [entry+0x20]/[entry+0] vs
#   [ebp+0xc]=版本=[mgr+4] jb skip·entry {+8 kind,+0xc/+0x10/+0x14 参域,+0x20 版本}·
#   推进 add edi,0x2c·尾调 call 0x6f0f3510(实例,0)＝e0278『尾调 (this,0)』join·ret 8）
# ＝S4 跳表数据岛机验（6 dword 全落体界内＋岛尾 2 dword cc＝真界自证·kind ret_true_pad
#   ＝尾 ret 零垫直连数据岛）
# ＝S5 census＝twin E8 0/E9 恰 1（0x6f0f3313 shell 缝）/dw 0＝唯一进入通道＝shell E8 恰 1
#   （0x6f0f3336∈体 C 独占·轮 106 PIN live 复钉）＝C→shell→twin 全链封口
# ＝S6 轮 106 caller 形 live join（body_facts(0x6f0f3320) 重读对 committed PIN·环站逐位）
# ＝S7 尾调靶 FUN_6f0f3510 extent 新钉（71B/22 ret_cc9 pre_cc9）
# ＝S8 五臂 live extent 对拍 e0278 G1（53/60/24/14/13 全等）
# ＝S9 对偶壳 0x6f0f2f00＝0x6f0f3300 逐位孪生形（＋0x108→E9 尾跳 0x6f0f2e50·e0278 G3 join·
#   census 恰 1 站 0x6f0f336a·event_walk 跳表 0x6f0f2ee8 机读）
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN=builder .local/audio-notifchain-ev-r106/（recon3/recon4→facts3.json/facts4.json→
#   gen_probe2）自 Game.dll 机械读数注入零手抄；--write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_notifchain_ev as P106  # noqa: E402  模块级零副作用＝PIN 链

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "e0291-notifchain2-ev.txt")
NL = chr(10)

R96 = P106.R96
data, base, secs = R96.data, R96.base, R96.secs
md = R96.md
rb = R96.rb
CENSUS = P106.CENSUS

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def emit(s):
    OUT.append(s)


FT = 0x6F0F3220


def run():
    chk(base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    chk(len(CENSUS) == 1074, "S0 census import 1074")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99/102/103/105/106 PIN 链"
         " import（1074 池柄/短码/通知链锚）复用零手抄")

    # ---- S1 twin extent PIN ----
    bf = R96.body_facts(FT)
    chk(bf["start"] == FT and bf["iend"] == 0x6f0f32e0 and bf["size"] == 192
        and bf["count"] == 73 and bf["kind"] == 'ret_true_pad' and bf["pre_cc"] == 12,
        "S1 twin extent")
    chk(bf["sha256"] == 'b7edf13c535098145f31b2ad3bdb4b63c1191c461e91dc7b9f55f12046fec209', "S1 twin sha")
    chk(bf["count"] == 73 and bf["iend"] == 0x6F0F32E0, "S1 e0278 C-B30 dual identity join")
    chk(rb(FT - 8, 8) == bytes([0xCC]) * 8, "S1 prev8 cc wall")
    emit("[S1] 孪生体 0x6f0f3220 机读 extent＝[0x6f0f3220,0x6f0f32e0) 192B/73"
         " ret_true_pad pre_cc12 sha b7edf13c53509814…＝e0278 C-B30 既档 extent/条数双恒等 join"
         "＝尾 ret 零垫直连跳表数据岛（kind ret_true_pad 形·真界自证见 S4）")
    emit("[S2] 孪生体 0x6f0f3220 全 73 条逐句：")
    emit(NL.join("%3d %08x %-16s %s %s" % (kk, a, h, m, o)
                 for kk, (a, h, m, o) in enumerate(bf["seq"])))

    # ---- S3 机械解 ----
    idx = {kk: (a, h, m, o) for kk, (a, h, m, o) in enumerate(bf["seq"])}
    chk(idx[0][2:] == ('push', 'ebp'), "T i0 push ebp")
    chk(idx[1][2:] == ('mov', 'ebp, esp'), "T i1 mov ebp, esp")
    chk(idx[2][2:] == ('push', 'ecx'), "T i2 push ecx")
    chk(idx[3][2:] == ('push', 'ebx'), "T i3 push ebx")
    chk(idx[4][2:] == ('mov', 'ebx, dword ptr [ebp + 8]'), "T i4 mov ebx, dword ptr [ebp + 8]")
    chk(idx[5][2:] == ('mov', 'edx, ecx'), "T i5 mov edx, ecx")
    chk(idx[7][2:] == ('xor', 'esi, esi'), "T i7 xor esi, esi")
    chk(idx[8][2:] == ('mov', 'dword ptr [ebp - 4], edx'), "T i8 mov dword ptr [ebp - 4], edx")
    chk(idx[9][2:] == ('cmp', 'dword ptr [ebx + 0x1c], esi'), "T i9 cmp dword ptr [ebx + 0x1c], esi")
    chk(idx[10][2:] == ('jbe', '0x6f0f32cf'), "T i10 jbe 0x6f0f32cf")
    chk(idx[11][2:] == ('push', 'edi'), "T i11 push edi")
    chk(idx[12][2:] == ('xor', 'edi, edi'), "T i12 xor edi, edi")
    chk(idx[13][2:] == ('lea', 'esp, [esp]'), "T i13 lea esp, [esp]")
    chk(idx[14][2:] == ('mov', 'eax, dword ptr [ebx + 0xc]'), "T i14 mov eax, dword ptr [ebx + 0xc]")
    chk(idx[15][2:] == ('add', 'eax, edi'), "T i15 add eax, edi")
    chk(idx[16][2:] == ('mov', 'ecx, dword ptr [eax + 8]'), "T i16 mov ecx, dword ptr [eax + 8]")
    chk(idx[17][2:] == ('cmp', 'ecx, 5'), "T i17 cmp ecx, 5")
    chk(idx[18][2:] == ('ja', '0x6f0f32c1'), "T i18 ja 0x6f0f32c1")
    chk(idx[19][2:] == ('jmp', 'dword ptr [ecx*4 + 0x6f0f32e0]'), "T i19 jmp dword ptr [ecx*4 + 0x6f0f32e0]")
    chk(idx[20][2:] == ('mov', 'ecx, dword ptr [ebp + 0xc]'), "T i20 mov ecx, dword ptr [ebp + 0xc]")
    chk(idx[21][2:] == ('cmp', 'dword ptr [eax + 0x20], ecx'), "T i21 cmp dword ptr [eax + 0x20], ecx")
    chk(idx[22][2:] == ('jb', '0x6f0f32c1'), "T i22 jb 0x6f0f32c1")
    chk(idx[23][2:] == ('push', '0'), "T i23 push 0")
    chk(idx[24][2:] == ('push', 'eax'), "T i24 push eax")
    chk(idx[25][2:] == ('mov', 'ecx, edx'), "T i25 mov ecx, edx")
    chk(idx[26][2:] == ('call', '0x6f0f2630'), "T i26 call 0x6f0f2630")
    chk(idx[27][2:] == ('jmp', '0x6f0f32be'), "T i27 jmp 0x6f0f32be")
    chk(idx[28][2:] == ('mov', 'ecx, dword ptr [ebp + 0xc]'), "T i28 mov ecx, dword ptr [ebp + 0xc]")
    chk(idx[29][2:] == ('cmp', 'dword ptr [eax], ecx'), "T i29 cmp dword ptr [eax], ecx")
    chk(idx[30][2:] == ('jb', '0x6f0f32c1'), "T i30 jb 0x6f0f32c1")
    chk(idx[31][2:] == ('push', 'dword ptr [eax + 0x10]'), "T i31 push dword ptr [eax + 0x10]")
    chk(idx[32][2:] == ('mov', 'ecx, edx'), "T i32 mov ecx, edx")
    chk(idx[33][2:] == ('push', 'dword ptr [eax + 0xc]'), "T i33 push dword ptr [eax + 0xc]")
    chk(idx[34][2:] == ('call', '0x6f0f2500'), "T i34 call 0x6f0f2500")
    chk(idx[35][2:] == ('jmp', '0x6f0f32be'), "T i35 jmp 0x6f0f32be")
    chk(idx[36][2:] == ('mov', 'ecx, dword ptr [ebp + 0xc]'), "T i36 mov ecx, dword ptr [ebp + 0xc]")
    chk(idx[37][2:] == ('cmp', 'dword ptr [eax], ecx'), "T i37 cmp dword ptr [eax], ecx")
    chk(idx[38][2:] == ('jb', '0x6f0f32c1'), "T i38 jb 0x6f0f32c1")
    chk(idx[39][2:] == ('push', 'dword ptr [eax + 0x14]'), "T i39 push dword ptr [eax + 0x14]")
    chk(idx[40][2:] == ('mov', 'ecx, edx'), "T i40 mov ecx, edx")
    chk(idx[41][2:] == ('push', 'dword ptr [eax + 0x10]'), "T i41 push dword ptr [eax + 0x10]")
    chk(idx[42][2:] == ('push', 'dword ptr [eax + 0xc]'), "T i42 push dword ptr [eax + 0xc]")
    chk(idx[43][2:] == ('call', '0x6f0f27d0'), "T i43 call 0x6f0f27d0")
    chk(idx[44][2:] == ('jmp', '0x6f0f32be'), "T i44 jmp 0x6f0f32be")
    chk(idx[45][2:] == ('mov', 'ecx, dword ptr [ebp + 0xc]'), "T i45 mov ecx, dword ptr [ebp + 0xc]")
    chk(idx[46][2:] == ('cmp', 'dword ptr [eax], ecx'), "T i46 cmp dword ptr [eax], ecx")
    chk(idx[47][2:] == ('jb', '0x6f0f32c1'), "T i47 jb 0x6f0f32c1")
    chk(idx[48][2:] == ('push', 'dword ptr [eax + 0xc]'), "T i48 push dword ptr [eax + 0xc]")
    chk(idx[49][2:] == ('mov', 'ecx, edx'), "T i49 mov ecx, edx")
    chk(idx[50][2:] == ('call', '0x6f0f2900'), "T i50 call 0x6f0f2900")
    chk(idx[51][2:] == ('jmp', '0x6f0f32be'), "T i51 jmp 0x6f0f32be")
    chk(idx[52][2:] == ('mov', 'ecx, dword ptr [ebp + 0xc]'), "T i52 mov ecx, dword ptr [ebp + 0xc]")
    chk(idx[53][2:] == ('cmp', 'dword ptr [eax], ecx'), "T i53 cmp dword ptr [eax], ecx")
    chk(idx[54][2:] == ('jb', '0x6f0f32c1'), "T i54 jb 0x6f0f32c1")
    chk(idx[55][2:] == ('push', 'dword ptr [eax + 0x10]'), "T i55 push dword ptr [eax + 0x10]")
    chk(idx[56][2:] == ('mov', 'ecx, edx'), "T i56 mov ecx, edx")
    chk(idx[57][2:] == ('push', 'dword ptr [eax + 0xc]'), "T i57 push dword ptr [eax + 0xc]")
    chk(idx[58][2:] == ('call', '0x6f0f2880'), "T i58 call 0x6f0f2880")
    chk(idx[59][2:] == ('mov', 'edx, dword ptr [ebp - 4]'), "T i59 mov edx, dword ptr [ebp - 4]")
    chk(idx[60][2:] == ('inc', 'esi'), "T i60 inc esi")
    chk(idx[61][2:] == ('add', 'edi, 0x2c'), "T i61 add edi, 0x2c")
    chk(idx[62][2:] == ('cmp', 'esi, dword ptr [ebx + 0x1c]'), "T i62 cmp esi, dword ptr [ebx + 0x1c]")
    chk(idx[63][2:] == ('jb', '0x6f0f3240'), "T i63 jb 0x6f0f3240")
    chk(idx[64][2:] == ('pop', 'edi'), "T i64 pop edi")
    chk(idx[65][2:] == ('push', '0'), "T i65 push 0")
    chk(idx[66][2:] == ('mov', 'ecx, edx'), "T i66 mov ecx, edx")
    chk(idx[67][2:] == ('call', '0x6f0f3510'), "T i67 call 0x6f0f3510")
    chk(idx[68][2:] == ('pop', 'esi'), "T i68 pop esi")
    chk(idx[69][2:] == ('pop', 'ebx'), "T i69 pop ebx")
    chk(idx[70][2:] == ('mov', 'esp, ebp'), "T i70 mov esp, ebp")
    chk(idx[71][2:] == ('pop', 'ebp'), "T i71 pop ebp")
    chk(idx[72][2:] == ('ret', '8'), "T i72 ret 8")
    emit("[S3] 孪生体机械解＝增量更新条目遍历体（版本过滤前门＋六路跳表分派＋尾调）＝签名"
         " (ecx=实例, [esp+8]=子树基, [esp+0xc]=版本)·ret 8 弹双参＝ebx=[ebp+8]=子树基"
         "（shell 0x6f0f3300 改写后 this+0x108·轮 106 join）·edx=ecx=实例·[ebp-4] 落栈"
         "→count 门 [ebx+0x1c]==0 →直跳尾调＝主环 entry=[ebx+0xc]+off·stride 0x2C（体 B"
         " 同构数组）·kind=[entry+8] cmp 5 ja skip→jmp [ecx*4+0x6f0f32e0] 六路跳表＝"
         "**case2 直跳 skip 站 0x6f0f32c1＝e0278『case 2 直跳 0x6f0f32c1 跳过』逐位 join**"
         "＝五实臂 {case0→0x6f0f2630(entry,0)·case1→0x6f0f2500(entry[+0xc],entry[+0x10])·"
         "case3→0x6f0f27d0(entry[+0xc],entry[+0x10],entry[+0x14])·case4→0x6f0f2900"
         "(entry[+0xc])·case5→0x6f0f2880(entry[+0xc],entry[+0x10])}·ecx=实例＝"
         "**e0278 G1 event_walk 臂复用（this 位=实例·第三参形差异如实注记：event_walk "
         "case0 带 [ebp+0xc] 第三参·孪生体恒 0）**＝各臂版本门 {case0 [entry+0x20]·"
         "case1/3/4/5 [entry+0]} vs [ebp+0xc]=版本（[mgr+4]·轮 106 join）jb skip＝"
         "**按版本过滤增量遍历**＝entry 布局机读 {+8 kind,+0xc/+0x10/+0x14 参域,"
         "+0x20 版本}·stride 0x2C＝合流 0x6f0f32be edx=[ebp-4] 恢复实例→inc esi·"
         "add edi,0x2c·cmp [ebx+0x1c] jb 回边＝尾调 push 0·ecx=edx·call 0x6f0f3510"
         "（e0278『尾调 FUN_6f0f3510(this, 0)』join·this=实例 edx 机读）·ret 8")

    # ---- S4 跳表数据岛机验 ----
    jtv = [struct.unpack_from("<I", rb(0x6F0F32E0 + 4 * i, 4), 0)[0] for i in range(6)]
    chk([hex(x) for x in jtv] == ['0x6f0f3254', '0x6f0f3268', '0x6f0f32c1', '0x6f0f327e', '0x6f0f3297', '0x6f0f32aa'], "S4 jumptable six dwords")
    chk(all(FT <= t < bf["iend"] for t in jtv), "S4 all six targets inside twin body")
    chk(jtv[2] == 0x6F0F32C1, "S4 case2 direct skip join e0278")
    chk(rb(0x6F0F32F8, 8) == bytes([0xCC]) * 8, "S4 island tail cc run")
    emit("[S4] 跳表数据岛机验＝0x6f0f32e0..0x6f0f3300 8 dword＝六路 {0x6f0f3254(case0 臂)·"
         "0x6f0f3268(case1 臂)·**0x6f0f32c1(case2＝skip 站)**·0x6f0f327e(case3 臂)·"
         "0x6f0f3297(case4 臂)·0x6f0f32aa(case5 臂)}＋尾 2 dword cc＝**六靶全落体界内**"
         "（边界集合机验＝操作数字节假阳闸姊妹形）＝walk iend 恰落岛起点＝真界自证"
         "（无 R606 式缝合假界·数据岛非代码）")

    # ---- S5 census ----
    i8, i9, dw = R96.callers_of(FT)
    chk(len(i8) == 0, "S5 twin E8 zero")
    chk(sorted(hex(x) for x in i9) == ['0x6f0f3313'], "S5 twin E9 = shell seam only")
    chk(len(dw) == 0, "S5 twin dw zero")
    i8s, i9s, dws = R96.callers_of(0x6F0F3300)
    chk(sorted(hex(x) for x in i8s) == ["0x6f0f3336"], "S5 shell E8 = body C exclusive")
    emit("[S5] census 三通道＝孪生体 E8 0·**E9 恰 1 站 0x6f0f3313＝shell 0x6f0f3300 尾跳缝**"
         "·dw 0＝**唯一进入通道＝shell 缝**＝shell E8 恰 1 站 0x6f0f3336∈体 C 内环独占"
         "（轮 106 PIN live 复钉）＝**C→shell→twin 全链封口**（体 B 平行剪除臂独立）")

    # ---- S6 轮 106 caller 形 live join ----
    bf6 = R96.body_facts(0x6F0F3320)
    chk(bf6["start"] == 0x6F0F3320 and bf6["iend"] == 0x6F0F3349 and bf6["count"] == 22
        and bf6["kind"] == "ret_cc7", "S6 body C committed PIN live join")
    idx6 = {kk: (a, h, m, o) for kk, (a, h, m, o) in enumerate(bf6["seq"])}
    chk(idx6[5][2:] == ("mov", "esi, dword ptr [edi + 0x58]"), "S6 i5 list head")
    chk(idx6[13][2:] == ("call", "0x6f0f3300"), "S6 i13 shell call")
    chk(idx6[14][2:] == ("mov", "esi, dword ptr [esi + 8]"), "S6 i14 next")
    chk(idx6[16][2:] == ("jne", "0x6f0f3332"), "S6 i16 loop back")
    emit("[S6] 轮 106 caller 形 live join＝body_facts(0x6f0f3320) 重读 extent/count/kind 对"
         "轮 106 committed PIN（[0x6f0f3320,0x6f0f3349) 22 ret_cc7）＝环站逐位（链头"
         " [edi+0x58]·call 0x6f0f3300·esi=[esi+8]·jne 回边）＝体 C 逐实例派发形复钉")

    # ---- S7 尾调靶 ----
    bfT = R96.body_facts(0x6F0F3510)
    chk(bfT["start"] == 0x6F0F3510 and bfT["iend"] == 0x6f0f3557 and bfT["size"] == 71
        and bfT["count"] == 22 and bfT["kind"] == 'ret_cc9'
        and bfT["pre_cc"] == 9, "S7 tail body extent")
    chk(bfT["sha256"] == '7e3124b64801d949da66423f644e91a5dc44510754224bb0e752eb1e99e1e75c', "S7 tail body sha")
    chk(idx[65][2:] == ("push", "0") and idx[66][2:] == ("mov", "ecx, edx")
        and idx[67][2:] == ("call", "0x6f0f3510"), "S7 tail call stations")
    emit("[S7] 尾调靶 FUN_6f0f3510 extent 新钉＝[0x6f0f3510,0x6f0f3557) 71B/"
         "22 ret_cc9 pre_cc9 sha 7e3124b64801d949…＝e0278『尾调"
         " FUN_6f0f3510(this, 0)』靶身份 join（实参机读＝ecx=实例·stack 恒 0）＝体级逐句"
         "域窗沿留（e0278 C-B30 承原样）")

    # ---- S8 五臂 live extent 对拍 ----
    bf0 = R96.body_facts(0x6F0F2630)
    chk(bf0["count"] == 53 and bf0["size"] == bf0["iend"] - 0x6F0F2630, "S8 case0 live count 53 join e0278 G1")

    bf1 = R96.body_facts(0x6F0F2500)
    chk(bf1["count"] == 60 and bf1["size"] == bf1["iend"] - 0x6F0F2500, "S8 case1 live count 60 join e0278 G1")

    bf2 = R96.body_facts(0x6F0F27D0)
    chk(bf2["count"] == 24 and bf2["size"] == bf2["iend"] - 0x6F0F27D0, "S8 case3 live count 24 join e0278 G1")

    bf3 = R96.body_facts(0x6F0F2900)
    chk(bf3["count"] == 14 and bf3["size"] == bf3["iend"] - 0x6F0F2900, "S8 case4 live count 14 join e0278 G1")

    bf4 = R96.body_facts(0x6F0F2880)
    chk(bf4["count"] == 13 and bf4["size"] == bf4["iend"] - 0x6F0F2880, "S8 case5 live count 13 join e0278 G1")

    emit("[S8] 五臂 live extent 对拍 e0278 G1＝case0 0x6f0f2630 live 0B/53＝e0278 G1 既档条数逐位 join＋case1 0x6f0f2500 live 0B/60＝e0278 G1 既档条数逐位 join＋case3 0x6f0f27d0 live 0B/24＝e0278 G1 既档条数逐位 join＋case4 0x6f0f2900 live 0B/14＝e0278 G1 既档条数逐位 join＋case5 0x6f0f2880 live 0B/13＝e0278 G1 既档条数逐位 join＝臂体 own-body 承原样"
         "（e0278 在档·本窗零重证）＝臂形 join＝case0 FUN_6f0f2630(this, entry, [ebp+0xc])"
         " 53 条（e0278:1293·R191 已锚）／case1 FUN_6f0f2500(this, idx, subkind) 60 条／"
         "case3 FUN_6f0f27d0(this, idxA, idxB, op) 24 条／case4 FUN_6f0f2900(this, idx) "
         "14 条／case5 FUN_6f0f2880(this, idx, val) 13 条")

    # ---- S9 对偶壳 ----
    bf2 = R96.body_facts(0x6F0F2F00)
    chk(bf2["start"] == 0x6F0F2F00 and bf2["size"] == 28 and bf2["count"] == 11
        and bf2["kind"] == 'ret_cc4' and bf2["pre_cc"] == 0, "S9 twin shell extent")
    chk(bf2["sha256"] == 'e6a53c30b02d6b3ba2ad2ed7bb4e6c917ab88f64754adebfa8285a9f7083f2ca', "S9 twin shell sha")
    idx2 = {kk: (a, h, m, o) for kk, (a, h, m, o) in enumerate(bf2["seq"])}
    chk(idx2[2][2:] == ('mov', 'eax, dword ptr [ebp + 8]'), "S2 i2 mov eax, dword ptr [ebp + 8]")
    chk(idx2[3][2:] == ('test', 'eax, eax'), "S2 i3 test eax, eax")
    chk(idx2[4][2:] == ('je', '0x6f0f2f18'), "S2 i4 je 0x6f0f2f18")
    chk(idx2[5][2:] == ('add', 'eax, 0x108'), "S2 i5 add eax, 0x108")
    chk(idx2[6][2:] == ('mov', 'dword ptr [ebp + 8], eax'), "S2 i6 mov dword ptr [ebp + 8], eax")
    chk(idx2[7][2:] == ('pop', 'ebp'), "S2 i7 pop ebp")
    chk(idx2[8][2:] == ('jmp', '0x6f0f2e50'), "S2 i8 jmp 0x6f0f2e50")
    chk(idx2[9][2:] == ('pop', 'ebp'), "S2 i9 pop ebp")
    chk(idx2[10][2:] == ('ret', '8'), "S2 i10 ret 8")
    jt2v = [struct.unpack_from("<I", rb(0x6F0F2EE8 + 4 * i, 4), 0)[0] for i in range(6)]
    chk([hex(x) for x in jt2v] == ['0x6f0f2e7c', '0x6f0f2e89', '0x6f0f2e98', '0x6f0f2ea7', '0x6f0f2eb9', '0x6f0f2ec5'], "S9 event_walk jumptable six dwords")
    i82, i92, dw2 = R96.callers_of(0x6F0F2F00)
    chk([hex(x) for x in i82] == ["0x6f0f336a"], "S9 shell2 census join e0278 G3")
    emit("[S9] 对偶壳 0x6f0f2f00＝[0x6f0f2f00,0x6f0f2f1c) 28B/11"
         " ret_cc4＝arg1 门＋**eax+=0x108（首栈参 this→this+0x108）**＋E9 0x6f0f2f13→"
         "0x6f0f2e50 尾跳＝**与 shell 0x6f0f3300 逐位孪生形**（0x6f0f3300→0x6f0f3220）"
         "＝双壳分派两路遍历 {event_walk 0x6f0f2e50（无版本过滤·跳表 0x6f0f2ee8 六路"
         " 0x6f0f2e7c……＝e0278 G1 既档·live %(ew_count)d 条参考形）／孪生体 0x6f0f3220"
         "（版本过滤·跳表 0x6f0f32e0）}＝臂体五件复用＝0x6f0f2f00 census E8 恰 1 站"
         " 0x6f0f336a∈0x6f0f3350＝e0278 G3 逐位 join（其 E8 1064/E9 8 全库最热句柄原语"
         " G2 语境既档）＝0x6f0f2f00 own-body 本窗新钉 extent/shape（e0278 G3『11 条 ret 8』"
         " 读法 join）")

    # ---- 沿留 ----
    emit("[沿留] ①尾调靶 FUN_6f0f3510 own-body 逐句（extent 本窗已钉·域窗按需）②孪生体"
         " entry 条目装载链/写方（{+8 kind,+0xc/+0x10/+0x14,+0x20 版本} 域·注册域窗）③"
         " case 臂深体语义（e0278 深体沿留承原样·0x6f0f2630 拷 0x2cB 形 R191 锚）④"
         " 0x6f0f2e50 event_walk 自身 60/59 条计数差注记（e0278 G1 既档承原样·live 参考形）"
         "⑤轮 106 沿留③④⑤＋各轮承原样＋运行期件他机承原样")

    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            emit("[FAIL] " + f)
    print(NL.join(OUT))
    if FAILS:
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        mode = "WRITE-NEW" if h_old == "absent" else ("REWRITE-SAME" if h_new == h_old else "REWRITE-DIFF")
        with open(path, "w", encoding="utf-8", newline=NL) as fh:
            fh.write(out)
        sys.stderr.write("[probe] summary %s sha256 %s\n" % (mode, h_new))
        if FAILS:
            sys.exit(1)
    elif "--check" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        sys.stderr.write("[probe] check %s sha256 %s\n"
                         % ("MATCH" if h_new == h_old else "MISMATCH", h_new))
        if h_new != h_old or FAILS:
            sys.exit(1)
    else:
        run()
