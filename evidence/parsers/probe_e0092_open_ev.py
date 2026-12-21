# -*- coding: utf-8 -*-
# E-0092 未决收口探针（SAVE-E0092OPEN-EV·probe_e0092_open_ev.py）＝E-0092 未决①-⑥ 六面零桥机械读数自检
# ＝查库先行（既档引用即闭）＝0x6f160390 own-body＝e0291 取证注记四十二（R261 RENDER-OCC390-EV）既档承；
#   FUN_6f160860＝e0341 事实E21-②既档承；FUN_6f156530＝R248 render-leasedeep（22B/9）＋e0227（DeleteFileA 包装）
#   既档承；0x6f155ab0＝e0172/e0132（Prepatch.lst+bnupdate 补丁域）既档承；读侧校验域＝e0214（FUN_6f2f1fc0→
#   FUN_6f887830=CRC32）既档承；Storm 导出 465＝e0033-storm-ordinals.txt 序号表既档承（465=0x1501d770）；
#   Storm raise 站＝e0058 摘要 5 处 call 0x1501d770 既档承；Game.dll/Storm.dll 双档动前 sha256 实跑核。
# ＝本刀空洞首钉＝①键域张力解消（6f879720/6f879dd0/6f878cc0 三体＋写码侧三站 ECX=[session+0x100] 机读）
#   ②FUN_6f2f1fc0 30B 单域 crc32 包装＋0x6f887830 全引擎恰 2 站＋写侧被哈希域两域机读
#   ③OsTcp→工作者队列三跳值流全链（6f164310/6f1681a0/6f162c40/6f164d90/kick 6f166420/dispatch 6f1662e0/
#   工作者 6f166c80＋工作者对象 0x6f15aea0 诞生体＋vtable 0x6f96386c＋EDX=buf 三跳闭环）
#   ④FUN_6f1642a0 17B／FUN_6f2f2f10 26B own-body 首钉＋caller census＋0x6f878eb0/0x6f878ca0 thunk 链
#   ⑤WriteFile 另 4 容器 own-body＋caller census 存档相关性归因（0x6f1559a0 .dll 写档器／0x6f156f00 十站
#   全非存档域／0x6f055a50 档案落盘器）
#   ⑥Storm!Ordinal_465 本体 21B（0x1504bfdc 全局镜像＋尾跳 KERNEL32!SetLastError）＝SetLastError 前哨定谳
# ＝零 War3.exe 启动/attach/运行期探针；零视觉判读；零新 REA job；零 crates；全量未跑〔多窗口令〕。
import argparse
import hashlib
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(6):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
STORM = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
STORM_DLL_SHA256 = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
SUMMARY = os.path.join(REPO, "evidence", "summaries", "e0092-open-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

PASS = 0
FAIL = 0


def check(cond, label):
    global PASS, FAIL
    if cond:
        PASS += 1
    else:
        FAIL += 1
        print("CHECK-FAIL:", label)


def rb(data, secs, va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def walk(data, secs, start, cap=60000):
    seq = []
    va = start
    jmax = 0
    rets = []
    JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb",
           "jbe", "js", "jns", "jo", "jno", "jp", "jnp")
    while True:
        b = rb(data, secs, va, 16)
        if not b or b[0] == 0xCC:
            return seq, va, "hit_cc", jmax, rets
        try:
            ins = next(md.disasm(b, va))
        except Exception:
            return seq, va, "bad_decode", jmax, rets
        seq.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        nxt = va + ins.size
        if ins.mnemonic in JCC and ins.op_str.startswith("0x"):
            jmax = max(jmax, int(ins.op_str, 16))
        if ins.mnemonic == "ret" or (ins.mnemonic == "jmp" and ins.op_str.startswith("0x")):
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xEB:
                va = nxt
                continue
            nb = rb(data, secs, nxt, 1)
            cc = 0
            while nb == bytes([0xCC]):
                cc += 1
                nb = rb(data, secs, nxt + cc, 1)
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xE9:
                t = int(ins.op_str, 16)
                external = not (start <= t < nxt)
                if cc >= 1:
                    return seq, nxt, "jmp_tail_cc%d" % cc, jmax, rets
                if external:
                    return seq, nxt, "jmp_tail_seamless", jmax, rets
                va = nxt
                continue
            rets.append(ins.address - start)
            if jmax > ins.address:
                va = nxt
                continue
            if cc >= 1:
                return seq, nxt, "ret_cc%d" % cc, jmax, rets
            nb3 = rb(data, secs, nxt, 3) or b""
            if nb3[:3] in (bytes.fromhex("558bec"), bytes.fromhex("8bff55"),
                           bytes.fromhex("568bf1")):
                return seq, nxt, "ret_seamless_prologue", jmax, rets
            return seq, nxt, "ret_true_pad", jmax, rets
        va = nxt
        if len(seq) > cap:
            return seq, va, "cap", jmax, rets


def find_prologue(data, secs, addr, back=0x2000):
    for d in range(3, back):
        va = addr - d
        b = rb(data, secs, va, 3)
        if b in (bytes.fromhex("558bec"), bytes.fromhex("8bff55"), bytes.fromhex("568bf1")):
            return va
    return None


def call_census(blob, tva, target):
    """correct-method E8/E9 census: scan every E8/E9 opcode, match rel32 landing"""
    e8, e9 = [], []
    i = 0
    n = len(blob)
    while i + 5 <= n:
        if blob[i] in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", blob, i + 1)[0]
            site = tva + i
            if site + 5 + rel == target:
                (e8 if blob[i] == 0xE8 else e9).append(site)
        i += 1
    return e8, e9


def dw_census(blob, tva, target):
    pat = struct.pack("<I", target)
    hits = []
    i = 0
    while True:
        j = blob.find(pat, i)
        if j < 0:
            break
        hits.append(tva + j)
        i = j + 1
    return hits


def at(data, secs, va, hexstr, label):
    check(rb(data, secs, va, len(hexstr) // 2).hex() == hexstr, label)


def storm_import_slot(data, ssecs, want_slot):
    """resolve one Storm.dll IAT slot to (dll, name) via import table walk"""
    d = data
    e = struct.unpack_from("<I", d, 0x3C)[0]
    dirrva, _ = struct.unpack_from("<II", d, e + 24 + 96 + 8)
    off = va2off(ssecs, 0x15000000 + dirrva)
    out = None
    while True:
        ilt, _ts, _fwd, name_rva, iat = struct.unpack_from("<IIIII", d, off)
        if ilt == 0 and name_rva == 0:
            break
        noff = va2off(ssecs, 0x15000000 + name_rva)
        dllname = d[noff:d.index(b"\x00", noff)].decode("ascii", "replace")
        toff = va2off(ssecs, 0x15000000 + (ilt or iat))
        i2 = 0
        while True:
            v = struct.unpack_from("<I", d, toff + i2 * 4)[0]
            if v == 0:
                break
            slot_va = 0x15000000 + iat + i2 * 4
            if slot_va == want_slot:
                if v & 0x80000000:
                    nm = "Ordinal_%d" % (v & 0x7FFFFFFF)
                else:
                    hnoff = va2off(ssecs, 0x15000000 + v + 2)
                    nm = d[hnoff:d.index(b"\x00", hnoff)].decode("ascii", "replace")
                out = (dllname, nm)
            i2 += 1
        off += 20
    return out


def file_contains(relpath, needle):
    p = os.path.join(REPO, relpath)
    try:
        return needle.encode("utf-8") in open(p, "rb").read()
    except Exception:
        return False


SUMMARY_LINES = []


def emit(line):
    SUMMARY_LINES.append(line)


def build_summary():
    L = emit
    L("# E-0092 未决收口取证（SAVE-E0092OPEN-EV·probe_e0092_open_ev.py·零桥 PE 直读·零新 REA job）")
    L("# 确定性重生成，无时间戳。Game.dll sha256=" + GAME_DLL_SHA256)
    L("# Storm.dll sha256=" + STORM_DLL_SHA256 + "（双档动前实跑核）")
    L("")
    L("## 结论① 键域张力解消（未决①闭合）")
    L("- FUN_6f878760 ctx 构造 200B：[ctx]=0x6fa67ac0(AsyncFile vftable)·+0xC=0(键槽)·+0x24=0x6fa67aa8")
    L("  (TInstanceRecycler<ASYNCFILEOP> 内嵌)·+0x3C CS·+0x54=0/+0x58=0(op 序号域)·+0x5C 8 桶(0xC stride,")
    L("  回调对 0x6f2f18c0/0x6f2f1b20 经 FUN_6f771ab4)·+0xBC=0/+0xC0 自指/+0xC4=~自指(完成哨兵)。")
    L("- FUN_6f879720(管理器=全局 0x6fbf1668, ctx)：管理器 +0x18 u32 计数器 inc(ff 46 18)·回绕置 +0x1C=1")
    L("  →撞键链走查 cmp [x+0xC],id(39 78 0c,链自管理器+0x34=DAT_6fbf169c)→无撞→[ctx+0xC]=id(89 7b 0c)·")
    L("  ctx 插管理器+0x30 环链·返 id(EAX)。")
    L("- FUN_6f879dd0(ECX=键 id, EDX=buf 直通, {off_lo,off_hi,len,flag,key})：ECX 空返 0→锁 CS 0x6fbf1688")
    L("  (管理器+0x20)→链 DAT_6fbf169c match [x+0xC]==ECX(39 7e 0c)→命中=ctx→通知门 [ctx+0x10]!=0→")
    L("  FUN_6f878cc0(ECX=ctx, 7 栈参 {0=类型,off_lo,off_hi,EDX,len,flag,key})→FUN_6f879700 引用++→")
    L("  FUN_6f164310(ECX=[ctx+0x10]=工作者对象, EDX=buf, {off_lo,off_hi,len,seq=[ebp+0x18] 已被 seq 回传值覆写})→")
    L("  失败 FUN_6f878e00+FUN_6f8792e0→返 seq。")
    L("- 写码侧三站实证 ECX=[session+0x100]=键 id：FUN_6f2f2a80 @0x6f2f2b2e/0x6f2f2b56 + FUN_6f2f2c40 域")
    L("  @0x6f2f2d47（8b 8f 00 01 00 00 mov ecx,[edi+0x100]）。")
    L("- ASYNCFILEOP op 节点 +0xC 从不写入（FUN_6f878cc0 全字段机读：+0x0/+0x4 清零·+0x8=seq(89 7b 08)·")
    L("  +0x10..+0x2C 七字段(89 43 {18,10,14,1c,20,28,2c})·+0x24=0·+0xC 缺席；体内零 [ebx+0xC] store）。")
    L("- FUN_6f879b00 = 6f879dd0 同款键 id 链查孪生门（cmp [x+0xC],id + push 1 =操作类型 1 路·")
    L("  op fill @0x6f879b5b）。")
    L("- 双计数器分立：管理器 +0x18（键分配，回绕 +0x1C）vs ctx +0x54（op 写序号 u32 inc，回绕 ctx+0x58）。")
    L("- 勘正：「6f879dd0 链查 node+0xc==this（会话指针）」旧读法→ECX=键 id（写码侧 [session+0x100] 装载），")
    L("  链上对象=ctx 其 +0xC=键 id；op 节点键=+0x8(seq 桶键)。")
    L("")
    L("## 结论② 被哈希域（未决②闭合）")
    L("- FUN_6f2f1fc0 [0x6f2f1fc0,0x6f2f1fde) 30B 15 条 ret_cc2 = 单域 crc32 包装：crc32(0,0,0) 初始化")
    L("  + crc32(crc, ECX=buf, EDX=len) 一次·返 raw crc32·折叠不在其中。")
    L("- FUN_6f887830（zlib crc32）全引擎 E8 恰 2 站 {0x6f2f1fcc, 0x6f2f1fd6} 均在此体。")
    L("- 写侧被哈希域（FUN_6f2f2a80 机读）：crc1=crc32(块头 8B·[hdr+4] 校验槽先清零参与) @0x6f2f2b00·")
    L("  crc2=crc32(载荷 [ebx+0x10], len=[ebx+0xc]) @0x6f2f2b0d；fold16=(crc>>16)^crc 在调用方：")
    L("  word [hdr+4]=fold16(crc1) @0x6f2f2b1d(66 89 4a 04)·word [hdr+6]=fold16(crc2) @0x6f2f2b2a(66 89 4a 06)。")
    L("- 读侧域既档承（e0214）：sub=1 ECX=头基址 EDX=0x44（+0x40 清零参与）；sub=0 旋转窗。")
    L("- 勘正：「两次 FUN_6f887830 查询折叠双 u16（单函数内）」→两次独立 crc32 各折一 u16，折叠在调用方。")
    L("")
    L("## 结论③ 字段错位一跳=三跳值流闭环（未决③闭合）")
    L("- ASYNCFILEOP（FUN_6f878cc0 填）：{+0x8=seq, +0x10/+0x14=off64, +0x18=类型0/1, +0x1C=EDX=buf,")
    L("  +0x20=len, +0x24=0, +0x28=flag, +0x2C=key}。")
    L("- 跳1 FUN_6f164310 [..,0x6f16433a) 42B：ECX 空 guard→Ordinal_465(0x57)(thunk 0x6f120622)+返 0·")
    L("  直通 FUN_6f1681a0(ECX/EDX 原样·{off_lo,off_hi,len,seq})·ret 0x10。")
    L("- 跳2 FUN_6f1681a0 [..,0x6f1681ef) 79B：EnterCS([x+0x44])→句柄 [x+0x6C]==-1 门→LeaveCS+返 0·")
    L("  5 栈参直推 FUN_6f162c40(ECX=工作者对象)→vcall [vt+0x28] kick(新节点)→返 1。")
    L("- 跳3 FUN_6f162c40 [..,0x6f162cfb) 187B：Ordinal_401(0x34,\"W32\\OsTcp.cpp\",0x146c) 节点·清 +0/+4/")
    L("  +0x8..+0x17(movdqu)·+0x18=0·+0x1C=1(写旗；读路 6f164d90 同位=0)·+0x20=0·+0x24=arg5=seq·")
    L("  +0x28=arg4=len·+0x30=arg3=EDX=buf·+0x2C=0·[x+0x74] 环哨兵头插(+0=front/+4=back)。")
    L("- kick 0x6f166420 48B：node+0x20=1(c7 40 20 01)→vcall [vt+0x14]→LeaveCS→SetEvent([x+0x8C]) 唤醒·")
    L("  dispatch 0x6f1662e0 15B：SetEvent([ecx+0x8C]) only。")
    L("- 工作者 FUN_6f166c80 [..,0x6f166daa) 298B：WaitForSingleObject([x+0x8C])→[x+0x78] 尾出队（环哨兵")
    L("  FIFO）→SetFilePointer(h, node+0x10, &[node+0x14], FILE_BEGIN)→WriteFile(h, buf=node+0x30,")
    L("  len=node+0x28, &written, NULL)→vcall [vt+0x1C]=0x6f15f710(node+8, written, bytes)→vcall [vt+0x18]")
    L("  =0x6f160000 步进；读队列 [x+0x84] 同构（ReadFile buf=node+0x28·len=node+0x24·[vt+0x20]=0x6f15f5a0）·")
    L("  句柄 [x+0x6C]==-1 退出。")
    L("- 值流闭环＝无真实错位：EDX(=buf)→6f164310 EDX→6f1681a0 栈 arg3→6f162c40 [ebp+0x10]→node+0x30→")
    L("  WriteFile buf；len→…arg4→node+0x28→WriteFile count。「错位一跳」疑云＝传输链 buf 走 EDX 寄存器、")
    L("  op+0x2C 的 key/buf 槽不入传输（槽被 seq 回传值占用）。")
    L("- 勘正两条：(a)「OsTcp 节点 +0x28=旗标」→ASYNCFILEOP+0x28=flag 只在 op 节点；OsTcp 节点 +0x28=len·")
    L("  自有旗标在 +0x1C(1=写/0=读)与 +0x20(kick 置 1)。(b) 工作者对象＝FUN_6f15aea0 诞生体")
    L("  （[obj]=vftable 0x6f96386c·CreateEvent→+0x8C·CreateThread(0x6f166c80,this)→+0x88；E8 恰 1 站")
    L("  0x6f160978）＝[ctx+0x10] 传输目标（vtable+0x28 kick/+0x2C dispatch 代码槽对合）。")
    L("- vtable 0x6f96386c：+0x14=0x6f1611c0·+0x18=0x6f160000·+0x1C=0x6f15f710·+0x20=0x6f15f5a0·")
    L("  +0x28=0x6f166420·+0x2C=0x6f1662e0。FILECONNECT vftable 0x6f963a0c（工厂 FUN_6f1607a0 写入·")
    L("  +0x10=ctx id·+0x20=0x6f8794a0 控制分发器·+0x1C=句柄；其 +0x1C/+0x24/+0x2C 槽=析构三连·")
    L("  变体 vtable 0x6f963a28/0x6f963a30/0x6f963a38）。")
    L("")
    L("## 结论④ 未开五体（未决④大部闭合）")
    L("- FUN_6f160390＝e0291 注记四十二（R261）own-body 逐句既档承·extent [0x6f160390,0x6f160480) 240B/62；")
    L("  「内 jumptable」负证＝jcc census 13 条全直 jcc 零间接跳表（R261 机读）；未决④括注「6f878ca0 thunk")
    L("  目标」＝二跳链机读闭合：0x6f878ca0 {mov ecx,4; jmp 0x6f1646a0}→(E9)→0x6f160390。")
    L("- FUN_6f160860＝e0341 事实E21-②既档承（83B 入池面全闭：param[8]!=0 入池+SetEvent([ctx+0x54c])·")
    L("  否则 CloseHandle(param[7])+vcall vt+0xc 销毁；唯一 caller FUN_6f1607a0）。")
    L("- FUN_6f1642a0 [0x6f1642a0,0x6f1642b1) 17B 本刀首钉＝守卫虚调槽 +0x24：ECX 空→Ordinal_465(0x57)")
    L("  (thunk 0x6f120622)+ret；否则 vcall [vt+0x24]。「内 jumptable」负证＝纯 guard+vcall 无表。")
    L("  caller E8 恰 1 站 0x6f878f91 ∈ FUN_6f878ef0（拆除体·e0092 事实②既档承序）。")
    L("- FUN_6f2f2f10 [0x6f2f2f10,0x6f2f2f2a) 26B 本刀首钉＝块写失败前检：[session+0x100] 键门(非零才走)→")
    L("  call 0x6f878eb0（5B jmp 0x6f879d10＝「+0x14 域关闭」thunk，e0092 事实②既档承）→tail jmp 0x6f2f2da0。")
    L("  caller E8 恰 3 站 {0x6f2f2c13∈FUN_6f2f2c10 块写失败·0x6f2f2d66∈FUN_6f2f2c40 冲刷·0x6f2f32ce∈")
    L("  FUN_6f2f3170 分片冲刷（e0214-record-pump 既档承）}全存档域。勘正：e0092 事实③「thunk 6f878ef0 拆")
    L("  ctx」→实为 0x6f878eb0→0x6f879d10（6f878ef0=五参分发 thunk 另族）。")
    L("- FUN_6f156530＝R248 render-leasedeep（22B/9 ret_cc10 rets[13,21]·E9=1）＋e0227（DeleteFileA 包装·")
    L("  空名走 Ordinal_465(0x57)）既档承→引用即闭。")
    L("- 会话上层绑定面：FUN_6f878ec0（五参分发 thunk）E8 恰 3 站全在存档块写域 {0x6f2f2b42/0x6f2f2b75∈")
    L("  FUN_6f2f2a80 块写入器·0x6f2f2d4f∈FUN_6f2f2c40 冲刷}＝存档写器独占分发面；op fill（FUN_6f878cc0）")
    L("  E8 恰 2 站 {0x6f879e2b∈FUN_6f879dd0·0x6f879b5b∈FUN_6f879b00 孪生门}；ctx 构造 FUN_6f8791d0")
    L("  （E9 恰 1 站经 thunk 0x6f878c70）：Ordinal_401(0xC8,\"AsyncFile.cpp\",0x116)→FUN_6f878760→")
    L("  FUN_6f879720(管理器 0x6fbf1668 注册·返 id)→FUN_6f1642c0(DAT_6fbe3520 OsTcp 门→FUN_6f1607a0")
    L("  FILECONNECT 工厂·+0x10=ctx id·+0x20=0x6f8794a0)→WaitForSingleObject(INFINITE) 等就绪→锁 A 复查")
    L("  通知未绑→vcall slot0(1) 析构+返 0/已绑→清 +0x18→返 id。")
    L("")
    L("## 结论⑤ WriteFile 另 4 容器存档相关性归因（未决⑤闭合）")
    L("- 0x6f155ab0＝Prepatch.lst 处理器+bnupdate.exe 启动器（e0172/e0132 既档承·补丁域）；caller E8 恰 1 站")
    L("  0x6f7bc9f8 ∈ FUN_6f7bc810（e0172 既档 join）→非存档面。")
    L("- 0x6f1559a0 [..,0x6f1559fd) 93B jmp_tail_seamless 本刀机读＝Storm file API 换扩展名写档器：Storm!266")
    L("  (thunk 0x6f120634) 开/建→截 '.'(0x6f12075a)→拼 \".dll\"(串 0x6f962e60)→Storm 写档(thunk 0x6f120610)·")
    L("  返 1/2；caller E8 恰 2 站 {0x6f15602f∈0x6f155f60 CheckRevision 体（R244 既档承）·0x6f1561a7∈")
    L("  FUN_6f156110}＝BattleNet CheckRevision 域→非存档面。")
    L("- 0x6f156f00 [..,0x6f156f2d) 45B 本刀机读＝守卫 WriteFile 薄包装（ecx=句柄·edx=buf·[ebp+8]=len·")
    L("  [ebp+0xc]=&written；buf/written 任一空→Ordinal_465(0x57)+返 0）；caller E8 恰 10 站 {0x6f04949d/")
    L("  0x6f0494c3∈FUN_6f049190 FileCache 域（R248 既档承）·0x6f7ba005∈FUN_6f7b9fd4·0x6f7bcb8a∈")
    L("  FUN_6f7bcb50（R247③ 既档承）·0x6f7be466/508/5ae/601∈FUN_6f7be0ae·0x6f7be6e1∈FUN_6f7be6b0·")
    L("  0x6f84f8ec∈FUN_6f84f7a0")
    L("  下载落盘体（e0341 ev31-a 既档承）}＝FileCache/BattleNet 下载域→全 10 站零存档域命中＝非存档面。")
    L("- 0x6f055a50 [..,0x6f055b7a) 298B 本刀机读＝档案落盘器：CreateFileA(CREATE_ALWAYS·GENERIC_WRITE·")
    L("  FILE_ATTRIBUTE_NORMAL)+五段 WriteFile（0x12B 头@esi+8·byte[esi+8] 计数段@[esi+0x1c]·0x6f054b30")
    L("  取长段@[esi+0x40]·[esi+0x3c] 长段@[esi+4]·0x1A 尾段@[esi+0x20]）+CloseHandle+失败 DeleteFileA+返 0/1；")
    L("  caller E8 恰 1 站 0x6f17515b ∈ FUN_6f174fd0（宿主业务域 0x6f174xxx＝UNPROVEN 不猜·own-body 沿留域窗）")
    L("  →非存档会话域（零 0x6f2f2xxx/0x6f87xxxx 命中）。")
    L("- 总裁决：另 4 容器全部非存档面＝存档写线 WriteFile 消费面＝工作者 FUN_6f166c80 独占（e0092 事实③承）。")
    L("")
    L("## 结论⑥ Ordinal_465(0x57) Storm 侧语义（未决⑥闭合·零切桥）")
    L("- e0033 序号表既档承：Storm 导出 465 = VA 0x1501d770（非空导出 460 项序号区间 101..914）。")
    L("- 本体 [0x1501d770,0x1501d785) 21B（Storm.dll sha256 前核）：push ebp; mov ebp,esp; mov eax,[ebp+8];")
    L("  mov [0x1504bfdc],eax（Storm 全局镜像）; mov [ebp+8],eax; pop ebp; jmp [0x150411b0]。")
    L("- Storm 导入表机读：IAT 槽 0x150411b0 = KERNEL32.dll!SetLastError。")
    L("- 定谳＝SetLastError 前哨：Ordinal_465(code)={StormErr 全局 0x1504bfdc=code; SetLastError(code); 返回}。")
    L("  「raise 断言」旧读法勘正（e0134/e0294/e0331 的 raise 读法）＝仅 SetLastError 记录+全局镜像·")
    L("  返回后调用方继续（guard 臂返 0/走清理自证）；0x57=Storm 域通用「无效参数」last-error 码")
    L("  （Storm 内业 push 0x57; call 同址 e0058 摘要 5 处既档承）。")
    L("- Game.dll 调用面：guard 族 {FUN_6f164310/FUN_6f1642a0/FUN_6f156f00/FUN_6f156530(空名)/e0132 路径表")
    L("  NULL} 全走同 thunk 0x6f120622（jmp [0x6f94e674]）。")
    L("")
    L("## 账目")
    L("- 本刀＝SAVE-E0092OPEN-EV 取证窗（save 线·GLM-5.3-Flash·调度基点 6a318077）。零 War3.exe 启动/")
    L("  attach/运行期探针；零视觉判读；零新 REA job（零桥 Game.dll+Storm.dll PE 直读）；零 crates。")
    L("- 既档引用：e0291(R261)/e0341/e0227/render-leasedeep(R248)/e0172/e0132/e0214/e0033/e0058/e0294/")
    L("  e0134/e0331/e0092（含 saveflush 摘要 F4 容器行）。")
    L("- 新钉：结论①-⑥全部机读面＋FUN_6f1642a0/FUN_6f2f2f10 own-body＋工作者对象诞生体 0x6f15aea0＋")
    L("  vtable 0x6f96386c 槽表＋三跳值流＋Ordinal_465 本体＋Storm SetLastError 归属。")
    L("- 沿留：FUN_6f879b00 own-body 逐句（孪生门登记级）；FUN_6f174fd0 own-body（0x6f055a50 宿主域词）；")
    L("  FUN_6f156110 own-body；vt+0x24/vt+0x14 槽实现体；运行期时序＝他机。")
    return NL.join(SUMMARY_LINES) + NL


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    args = ap.parse_args()

    gdata, gbase, gsecs = load_pe(GAME)
    check(hashlib.sha256(gdata).hexdigest() == GAME_DLL_SHA256, "S0 Game.dll sha256")
    sdata, sbase, ssecs = load_pe(STORM)
    check(hashlib.sha256(sdata).hexdigest() == STORM_DLL_SHA256, "S0 Storm.dll sha256")

    name, tva, tsz, troff, trsz = next(s for s in gsecs if s[0] == ".text")
    blob = gdata[troff:troff + trsz]

    # ---------- S6 Ordinal_465 ----------
    at(sdata, ssecs, 0x1501D770,
       "558bec8b4508a3dcbf04158945085dff25b0110415", "S6 Storm!Ordinal_465 body 21B")
    check(struct.unpack("<I", rb(sdata, ssecs, 0x1501D777, 4))[0] == 0x1504BFDC,
          "S6 code-mirror global 0x1504bfdc")
    pair = storm_import_slot(sdata, ssecs, 0x150411B0)
    check(pair == ("KERNEL32.dll", "SetLastError"), "S6 Storm IAT 0x150411b0=KERNEL32!SetLastError")
    check(file_contains("evidence/summaries/e0033-storm-ordinals.txt", "465  0x1501d770"),
          "S6 e0033 序号表 join 465=0x1501d770")
    check(file_contains("evidence/summaries/e0058-storm-ordinals.txt", "call     0x1501d770"),
          "S6 e0058 raise-station join")
    at(gdata, gsecs, 0x6F120622, "ff2574e6946f", "S6 Game.dll Ordinal_465 thunk jmp [0x6f94e674]")

    # ---------- S1 key domain ----------
    seq, end, kind, jmax, rets = walk(gdata, gsecs, 0x6F879720)
    check((end - 0x6F879720, kind) == (0xE2, "ret_cc14"), "S1 6f879720 extent 226B ret_cc14")
    at(gdata, gsecs, 0x6F879720 + 0x20, "ff4618", "S1 mgr+0x18 counter inc")
    at(gdata, gsecs, 0x6F879720 + 0x28, "c7461c01000000", "S1 mgr+0x1C wrap flag")
    at(gdata, gsecs, 0x6F879720 + 0x50, "39780c", "S1 collision walk cmp [x+0xC],id")
    at(gdata, gsecs, 0x6F879720 + 0x79, "897b0c", "S1 [ctx+0xC]=id assign")
    seq, end, kind, jmax, rets = walk(gdata, gsecs, 0x6F879DD0)
    check((end - 0x6F879DD0, kind) == (0xBA, "ret_cc6"), "S1 6f879dd0 extent 186B ret_cc6")
    at(gdata, gsecs, 0x6F879DD0 + 0x06, "8bf9", "S1 edi=ecx key id")
    at(gdata, gsecs, 0x6F879DD0 + 0x08, "8955fc", "S1 [ebp-4]=edx buf save")
    at(gdata, gsecs, 0x6F879DD0 + 0x17, "b98816bf6f", "S1 lock CS 0x6fbf1688")
    at(gdata, gsecs, 0x6F879DD0 + 0x21, "8b359c16bf6f", "S1 chain head DAT_6fbf169c")
    at(gdata, gsecs, 0x6F879DD0 + 0x30, "397e0c", "S1 chain match [x+0xC]==key id")
    at(gdata, gsecs, 0x6F879DD0 + 0x3E, "395e10", "S1 notify gate [ctx+0x10]")
    at(gdata, gsecs, 0x6F879DD0 + 0x59, "6a00", "S1 op fill arg1=0 write type")
    at(gdata, gsecs, 0x6F879DD0 + 0x5B, "e890eeffff", "S1 call 6f878cc0")
    at(gdata, gsecs, 0x6F879DD0 + 0x62, "894518", "S1 seq overwrite [ebp+0x18] slot")
    at(gdata, gsecs, 0x6F879DD0 + 0x6D, "8b55fc", "S1 edx=[ebp-4] buf restore")
    at(gdata, gsecs, 0x6F879DD0 + 0x73, "8b4e10", "S1 ecx=[ctx+0x10] worker obj")
    at(gdata, gsecs, 0x6F879DD0 + 0x78, "e8c3a48eff", "S1 call 6f164310")
    seq, end, kind, jmax, rets = walk(gdata, gsecs, 0x6F878CC0)
    check((end - 0x6F878CC0, kind) == (0x136, "ret_cc10"), "S1 6f878cc0 extent 310B ret_cc10")
    for off, hx, lb in ((0x49, "c70300000000", "S1 op+0/+4 zero"),
                        (0x5C, "894318", "S1 op+0x18=type"),
                        (0x62, "894310", "S1 op+0x10=off_lo"),
                        (0x68, "894314", "S1 op+0x14=off_hi"),
                        (0x6E, "89431c", "S1 op+0x1C=EDX buf"),
                        (0x74, "894320", "S1 op+0x20=len"),
                        (0x7A, "894328", "S1 op+0x28=flag"),
                        (0x80, "89432c", "S1 op+0x2C=key"),
                        (0x88, "c7432400000000", "S1 op+0x24=0"),
                        (0xCE, "897b08", "S1 op+0x8=seq bucket key"),
                        (0xD3, "83e007", "S1 seq&7")):
        at(gdata, gsecs, 0x6F878CC0 + off, hx, lb)
    stores_c = [op for _off, _hx, mn, op in seq
                if mn == "mov" and op.startswith("dword ptr [ebx + 0xc]")]
    check(len(stores_c) == 0, "S1 op node +0xC never written")
    at(gdata, gsecs, 0x6F879B30, "397e0c", "S1 6f879b00 twin chain walk")
    at(gdata, gsecs, 0x6F879B41, "7456", "S1 6f879b00 notify gate")
    at(gdata, gsecs, 0x6F879B59, "6a01", "S1 6f879b00 op type=1")
    at(gdata, gsecs, 0x6F879B5B, "e860f1ffff", "S1 6f879b00 call 6f878cc0")
    at(gdata, gsecs, 0x6F2F2B2E, "8b8f00010000", "S1 writer site A ecx=[session+0x100]")
    at(gdata, gsecs, 0x6F2F2B56, "8b8f00010000", "S1 writer site B ecx=[session+0x100]")
    at(gdata, gsecs, 0x6F2F2D47, "8b8f00010000", "S1 flush site ecx=[session+0x100]")
    at(gdata, gsecs, 0x6F2F2B12, "8b55f8", "S1 writer edx=[ebp-8] hdr buf")
    at(gdata, gsecs, 0x6F2F2B53, "8d5310", "S1 writer edx=ebx+0x10 payload buf")
    at(gdata, gsecs, 0x6F2F2D45, "8bd6", "S1 flush edx=esi buf")
    e8, e9 = call_census(blob, tva, 0x6F878EC0)
    check(e8 == [0x6F2F2B42, 0x6F2F2B75, 0x6F2F2D4F] and e9 == [],
          "S1 6f878ec0 callers = 3 save-writer stations")
    e8, e9 = call_census(blob, tva, 0x6F878CC0)
    check(e8 == [0x6F879B5B, 0x6F879E2B] and e9 == [], "S1 6f878cc0 callers = twin gates")
    e8, e9 = call_census(blob, tva, 0x6F8791D0)
    check(e8 == [] and e9 == [0x6F878C70], "S1 6f8791d0 E9 thunk 0x6f878c70 only")

    # ---------- S2 hash domain ----------
    at(gdata, gsecs, 0x6F2F1FC0,
       "56578bf28bf96a0033d233c9e85f585900568bd78bc8e8555859005f5ec3",
       "S2 6f2f1fc0 body 30B")
    seq, end, kind, jmax, rets = walk(gdata, gsecs, 0x6F2F1FC0)
    check((end - 0x6F2F1FC0, kind, len(seq)) == (0x1E, "ret_cc2", 15), "S2 6f2f1fc0 extent 30B/15")
    e8, e9 = call_census(blob, tva, 0x6F887830)
    check(e8 == [0x6F2F1FCC, 0x6F2F1FD6] and e9 == [], "S2 6f887830 exactly 2 stations")
    at(gdata, gsecs, 0x6F2F2B00, "e8bbf4ffff", "S2 crc1 call hdr-8B")
    at(gdata, gsecs, 0x6F2F2B05, "8b530c", "S2 payload len=[ebx+0xc]")
    at(gdata, gsecs, 0x6F2F2B08, "8d4b10", "S2 payload buf=ebx+0x10")
    at(gdata, gsecs, 0x6F2F2B0D, "e8aef4ffff", "S2 crc2 call payload")
    at(gdata, gsecs, 0x6F2F2B17, "c1e910", "S2 fold shr16 crc1")
    at(gdata, gsecs, 0x6F2F2B1A, "33ce", "S2 fold xor crc1")
    at(gdata, gsecs, 0x6F2F2B1D, "66894a04", "S2 word [hdr+4]=fold16(crc1)")
    at(gdata, gsecs, 0x6F2F2B23, "c1e910", "S2 fold shr16 crc2")
    at(gdata, gsecs, 0x6F2F2B28, "33c8", "S2 fold xor crc2")
    at(gdata, gsecs, 0x6F2F2B2A, "66894a06", "S2 word [hdr+6]=fold16(crc2)")
    check(file_contains("docs/evidence/e0214.md", "FUN_6f2f1fc0→FUN_6f887830"),
          "S2 e0214 read-side join")

    # ---------- S3 queue conversion ----------
    seq, end, kind, jmax, rets = walk(gdata, gsecs, 0x6F162C40)
    check((end - 0x6F162C40, kind) == (0xBB, "ret_cc5"), "S3 6f162c40 extent 187B ret_cc5")
    for off, hx, lb in ((0x07, "686c140000", "S3 line 0x146c"),
                        (0x0C, "68dc36966f", "S3 OsTcp.cpp str"),
                        (0x11, "6a34", "S3 node 0x34B"),
                        (0x26, "0f57c0", "S3 xorps zero"),
                        (0x30, "f30f7f4608", "S3 movdqu +8..+17"),
                        (0x35, "c7461800000000", "S3 +0x18=0"),
                        (0x3C, "c7461c01000000", "S3 +0x1C=1 write flag"),
                        (0x4A, "894610", "S3 +0x10=arg1 off_lo"),
                        (0x50, "894614", "S3 +0x14=arg2 off_hi"),
                        (0x56, "894624", "S3 +0x24=arg5 seq"),
                        (0x5C, "894628", "S3 +0x28=arg4 len"),
                        (0x62, "c7462000000000", "S3 +0x20=0"),
                        (0x69, "c7462c00000000", "S3 +0x2C=0"),
                        (0x70, "894630", "S3 +0x30=arg3 buf"),
                        (0xA2, "8b5774", "S3 queue sentinel [x+0x74]")):
        at(gdata, gsecs, 0x6F162C40 + off, hx, lb)
    seq, end, kind, jmax, rets = walk(gdata, gsecs, 0x6F164D90)
    at(gdata, gsecs, 0x6F164D90 + 0x08, "6899140000", "S3 read line 0x1499")
    at(gdata, gsecs, 0x6F164D90 + 0x3D, "c7461c00000000", "S3 read flag +0x1C=0")
    at(gdata, gsecs, 0x6F164D90 + 0x4E, "894610", "S3 read +0x10=arg1")
    at(gdata, gsecs, 0x6F164D90 + 0x54, "894614", "S3 read +0x14=arg2")
    at(gdata, gsecs, 0x6F164D90 + 0x5A, "894620", "S3 read +0x20=arg3")
    at(gdata, gsecs, 0x6F164D90 + 0x60, "894624", "S3 read +0x24=arg4")
    at(gdata, gsecs, 0x6F164D90 + 0x67, "894628", "S3 read +0x28=arg5")
    at(gdata, gsecs, 0x6F164D90 + 0xF3, "8b8f80000000", "S3 read queue [x+0x80]")
    at(gdata, gsecs, 0x6F164D90 + 0x10E, "ff5014", "S3 vcall vt+0x14")
    at(gdata, gsecs, 0x6F164D90 + 0x11D, "ff502c", "S3 vcall vt+0x2c")
    seq, end, kind, jmax, rets = walk(gdata, gsecs, 0x6F1681A0)
    check((end - 0x6F1681A0, kind) == (0x4F, "ret_cc1"), "S3 6f1681a0 extent 79B ret_cc1")
    at(gdata, gsecs, 0x6F1681A0 + 0x0B, "ff1580e2946f", "S3 EnterCS IAT 0x6f94e280")
    at(gdata, gsecs, 0x6F1681A0 + 0x11, "837e6cff", "S3 handle gate [x+0x6C]==-1")
    at(gdata, gsecs, 0x6F1681A0 + 0x18, "ff1584e2946f", "S3 LeaveCS IAT 0x6f94e284")
    at(gdata, gsecs, 0x6F1681A0 + 0x37, "e864aaffff", "S3 call 6f162c40")
    at(gdata, gsecs, 0x6F1681A0 + 0x3C, "8b16", "S3 edx=[x] vtable")
    at(gdata, gsecs, 0x6F1681A0 + 0x41, "ff5228", "S3 vcall vt+0x28 kick")
    at(gdata, gsecs, 0x6F1681A0 + 0x45, "b801000000", "S3 ret 1")
    seq, end, kind, jmax, rets = walk(gdata, gsecs, 0x6F164310)
    check((end - 0x6F164310, kind) == (0x2A, "ret_cc6"), "S3 6f164310 extent 42B ret_cc6")
    at(gdata, gsecs, 0x6F164310 + 0x03, "85c9", "S3 guard test ecx")
    at(gdata, gsecs, 0x6F164310 + 0x07, "6a57", "S3 guard push 0x57")
    at(gdata, gsecs, 0x6F164310 + 0x09, "e804c3fbff", "S3 guard call Ordinal_465 thunk")
    at(gdata, gsecs, 0x6F164310 + 0x1A, "52", "S3 push edx")
    at(gdata, gsecs, 0x6F164310 + 0x21, "e86a3e0000", "S3 call 6f1681a0")
    at(gdata, gsecs, 0x6F164310 + 0x27, "c21000", "S3 ret 0x10")
    seq, end, kind, jmax, rets = walk(gdata, gsecs, 0x6F166420)
    at(gdata, gsecs, 0x6F166420 + 0x09, "c7402001000000", "S3 kick node+0x20=1")
    at(gdata, gsecs, 0x6F166420 + 0x12, "ff5014", "S3 kick vcall vt+0x14")
    at(gdata, gsecs, 0x6F166420 + 0x1F, "ffb68c000000", "S3 kick push [x+0x8C]")
    at(gdata, gsecs, 0x6F166420 + 0x25, "ff1558e1946f", "S3 kick SetEvent IAT")
    at(gdata, gsecs, 0x6F1662E0, "ffb18c000000ff1558e1946fc20400", "S3 dispatch 15B SetEvent only")
    seq, end, kind, jmax, rets = walk(gdata, gsecs, 0x6F166C80)
    check((end - 0x6F166C80, kind) == (0x12A, "ret_cc6"), "S3 worker extent 298B ret_cc6")
    for off, hx, lb in ((0x12, "ffb68c000000", "S3 worker wait [x+0x8C]"),
                        (0x18, "ff1560e2946f", "S3 WaitForSingleObject IAT"),
                        (0x25, "8b7e78", "S3 wr queue [x+0x78]"),
                        (0x2C, "8b5e6c", "S3 handle [x+0x6C]"),
                        (0x40, "83fbff", "S3 exit gate -1"),
                        (0x45, "8b4714", "S3 SetFilePointer high node+0x14"),
                        (0x50, "ff7710", "S3 SetFilePointer low node+0x10"),
                        (0x54, "ff1528e2946f", "S3 SetFilePointer IAT"),
                        (0x60, "ff7728", "S3 WriteFile len push node+0x28"),
                        (0x63, "ff7730", "S3 WriteFile buf push node+0x30"),
                        (0x67, "ff1574e1946f", "S3 WriteFile IAT 0x6f94e174"),
                        (0x7B, "50", "S3 completion arg node+8"),
                        (0x7C, "ff521c", "S3 vcall vt+0x1C wr done"),
                        (0x83, "ff5018", "S3 vcall vt+0x18 step"),
                        (0x90, "8bbe84000000", "S3 rd queue [x+0x84]"),
                        (0xCE, "ff7724", "S3 ReadFile len node+0x24"),
                        (0xD1, "ff7728", "S3 ReadFile buf node+0x28"),
                        (0xD5, "ff151ce2946f", "S3 ReadFile IAT 0x6f94e21c"),
                        (0xEA, "ff5220", "S3 vcall vt+0x20 rd done")):
        at(gdata, gsecs, 0x6F166C80 + off, hx, lb)
    seq, end, kind, jmax, rets = walk(gdata, gsecs, 0x6F15AEA0)
    at(gdata, gsecs, 0x6F15AEA0 + 0x4C, "c7066c38966f", "S3 worker obj vftable 0x6f96386c")
    at(gdata, gsecs, 0x6F15AEA0 + 0x58, "89868c000000", "S3 event [x+0x8C]")
    at(gdata, gsecs, 0x6F15AEA0 + 0x69, "68806c166f", "S3 thread proc 0x6f166c80")
    at(gdata, gsecs, 0x6F15AEA0 + 0x72, "ff15ece3946f", "S3 CreateThread IAT 0x6f94e3ec")
    at(gdata, gsecs, 0x6F15AEA0 + 0x7B, "898688000000", "S3 thread handle [x+0x88]")
    e8, e9 = call_census(blob, tva, 0x6F15AEA0)
    check(e8 == [0x6F160978] and e9 == [], "S3 worker creator single E8 station")
    for i, want in ((5, 0x6F1611C0), (6, 0x6F160000), (7, 0x6F15F710),
                    (8, 0x6F15F5A0), (10, 0x6F166420), (11, 0x6F1662E0)):
        v = struct.unpack("<I", rb(gdata, gsecs, 0x6F96386C + 4 * i, 4))[0]
        check(v == want, "S3 worker vtable slot +0x%02x=0x%08x" % (4 * i, want))
    at(gdata, gsecs, 0x6F878760 + 0x4D, "c707c07aa66f", "S3 ctx vftable 0x6fa67ac0")
    at(gdata, gsecs, 0x6F878760 + 0x7B, "c74724a87aa66f", "S3 ctx recycler 0x6fa67aa8")
    at(gdata, gsecs, 0x6F878760 + 0xA4, "c7475400000000", "S3 ctx +0x54=0")
    at(gdata, gsecs, 0x6F878760 + 0xAB, "c7475800000000", "S3 ctx +0x58=0")
    at(gdata, gsecs, 0x6F8791D0 + 0x78, "b96816bf6f", "S3 manager 0x6fbf1668")
    at(gdata, gsecs, 0x6F8791D0 + 0x7E, "e8cd040000", "S3 call 6f879720")
    at(gdata, gsecs, 0x6F8791D0 + 0x85, "baa094876f", "S3 edx=0x6f8794a0 dispatcher")
    at(gdata, gsecs, 0x6F8791D0 + 0x8E, "e85db08eff", "S3 call 6f1642c0")
    at(gdata, gsecs, 0x6F8791D0 + 0x98, "e8d3f68dff", "S3 WaitForSingleObject inf")
    at(gdata, gsecs, 0x6F8791D0 + 0xAD, "8b0d9c16bf6f", "S3 post-wait chain DAT")
    at(gdata, gsecs, 0x6F8791D0 + 0xD1, "ff10", "S3 fail vcall slot0(1)")
    at(gdata, gsecs, 0x6F1607A0 + 0x7D, "c7010c3a966f", "S3 FILECONNECT vft 0x6f963a0c")
    at(gdata, gsecs, 0x6F1607A0 + 0x8A, "894120", "S3 FC+0x20=[ebp+0xc]")
    at(gdata, gsecs, 0x6F1607A0 + 0x90, "894110", "S3 FC+0x10=[ebp+0x10]")
    at(gdata, gsecs, 0x6F1607A0 + 0xA1, "89791c", "S3 FC+0x1C=handle")
    at(gdata, gsecs, 0x6F878CA0, "b904000000e9f6b98eff", "S4 6f878ca0 thunk mov ecx,4+jmp")
    bts = rb(gdata, gsecs, 0x6F878CA5, 5)
    tgt = 0x6F878CA5 + 5 + struct.unpack("<i", bts[1:5])[0]
    check(tgt == 0x6F1646A0, "S4 6f878ca0 jmp target 0x6f1646a0")
    bts = rb(gdata, gsecs, 0x6F1646A0, 5)
    check(bts[0] == 0xE9, "S4 0x6f1646a0 is E9")
    tgt = 0x6F1646A0 + 5 + struct.unpack("<i", bts[1:5])[0]
    check(tgt == 0x6F160390, "S4 0x6f1646a0 -> 0x6f160390 (R261 join)")

    # ---------- S4 unopened bodies ----------
    at(gdata, gsecs, 0x6F1642A0, "85c975086a57e877c3fbffc38b01ff6024", "S4 6f1642a0 body 17B")
    seq, end, kind, jmax, rets = walk(gdata, gsecs, 0x6F1642A0)
    check((end - 0x6F1642A0, kind, len(seq)) == (0x11, "hit_cc", 7), "S4 6f1642a0 extent 17B/7")
    e8, e9 = call_census(blob, tva, 0x6F1642A0)
    check(e8 == [0x6F878F91] and e9 == [], "S4 6f1642a0 single caller in teardown")
    at(gdata, gsecs, 0x6F2F2F10, "568bf18b8e0001000085c9740de88e5f58008bce5ee976feffff",
       "S4 6f2f2f10 body 26B")
    seq, end, kind, jmax, rets = walk(gdata, gsecs, 0x6F2F2F10)
    check((end - 0x6F2F2F10, kind, len(seq)) == (0x1A, "jmp_tail_seamless", 9),
          "S4 6f2f2f10 extent 26B/9 seamless")
    at(gdata, gsecs, 0x6F878EB0, "e95b0e0000", "S4 thunk 0x6f878eb0 -> 0x6f879d10")
    e8, e9 = call_census(blob, tva, 0x6F2F2F10)
    check(e8 == [0x6F2F2C13, 0x6F2F2D66, 0x6F2F32CE] and e9 == [], "S4 6f2f2f10 3 save-domain callers")
    check(find_prologue(gdata, gsecs, 0x6F2F2C13) == 0x6F2F2C10, "S4 caller1 host FUN_6f2f2c10")
    check(find_prologue(gdata, gsecs, 0x6F2F2D66) == 0x6F2F2C40, "S4 caller2 host FUN_6f2f2c40")
    check(find_prologue(gdata, gsecs, 0x6F2F32CE) == 0x6F2F3170, "S4 caller3 host FUN_6f2f3170")
    check(file_contains("docs/evidence/e0291.md", "[0x6f160390,0x6f160480) 240B/62"),
          "S4 R261 0x6f160390 own-body join")
    check(file_contains("docs/evidence/e0341.md", "（83B）＝TCPCONNECT/FILECONNECT 面"),
          "S4 e0341 6f160860 join")
    check(file_contains("evidence/summaries/render-leasedeep-ev.txt", "6f156530` 22B/9"),
          "S4 R248 6f156530 own-body join")
    check(file_contains("docs/evidence/e0227.md", "DeleteFileA 包装"), "S4 e0227 6f156530 join")

    # ---------- S5 WriteFile containers ----------
    seq, end, kind, jmax, rets = walk(gdata, gsecs, 0x6F055A50)
    check((end - 0x6F055A50, kind, len(seq)) == (0x12A, "ret_cc6", 117), "S5 6f055a50 extent 298B/117")
    at(gdata, gsecs, 0x6F055A50 + 0x2E, "6800000040", "S5 GENERIC_WRITE")
    at(gdata, gsecs, 0x6F055A50 + 0x28, "6a02", "S5 CREATE_ALWAYS")
    at(gdata, gsecs, 0x6F055A50 + 0x23, "6880000000", "S5 FILE_ATTRIBUTE_NORMAL")
    at(gdata, gsecs, 0x6F055A50 + 0x36, "ff1578e1946f", "S5 CreateFileA IAT")
    body = rb(gdata, gsecs, 0x6F055A50, end - 0x6F055A50)
    check(body.count(bytes.fromhex("ff1574e1946f")) == 5, "S5 five WriteFile calls")
    check(bytes.fromhex("ff157ce1946f") in body, "S5 DeleteFileA on failure")
    check(bytes.fromhex("ff155ce1946f") in body, "S5 CloseHandle tail")
    e8, e9 = call_census(blob, tva, 0x6F055A50)
    check(e8 == [0x6F17515B] and e9 == [], "S5 6f055a50 single caller")
    check(find_prologue(gdata, gsecs, 0x6F17515B) == 0x6F174FD0, "S5 caller host FUN_6f174fd0")
    seq, end, kind, jmax, rets = walk(gdata, gsecs, 0x6F1559A0)
    check((end - 0x6F1559A0, kind, len(seq)) == (0x5D, "jmp_tail_seamless", 35),
          "S5 6f1559a0 extent 93B/35 seamless")
    check(rb(gdata, gsecs, 0x6F962E60, 5) == b".dll\x00", "S5 ext string .dll @0x6f962e60")
    e8, e9 = call_census(blob, tva, 0x6F1559A0)
    check(e8 == [0x6F15602F, 0x6F1561A7] and e9 == [], "S5 6f1559a0 two callers")
    check(find_prologue(gdata, gsecs, 0x6F15602F) == 0x6F155F60, "S5 caller1 host CheckRevision")
    check(find_prologue(gdata, gsecs, 0x6F1561A7) == 0x6F156110, "S5 caller2 host FUN_6f156110")
    e8, e9 = call_census(blob, tva, 0x6F155AB0)
    check(e8 == [0x6F7BC9F8] and e9 == [], "S5 6f155ab0 caller in FUN_6f7bc810")
    check(find_prologue(gdata, gsecs, 0x6F7BC9F8) == 0x6F7BC810, "S5 host FUN_6f7bc810")
    check(file_contains("docs/evidence/e0172.md", "Prepatch.lst 处理器"), "S5 e0172 patch-domain join")
    at(gdata, gsecs, 0x6F156F00,
       "558bec85d2750d6a57e81497fcff33c05dc208008b450c85c074ec6a0050ff75085251ff1574e1946f5dc20800",
       "S5 6f156f00 body 45B")
    seq, end, kind, jmax, rets = walk(gdata, gsecs, 0x6F156F00)
    check((end - 0x6F156F00, kind, len(seq)) == (0x2D, "ret_cc3", 20), "S5 6f156f00 extent 45B/20")
    e8, e9 = call_census(blob, tva, 0x6F156F00)
    want10 = [0x6F04949D, 0x6F0494C3, 0x6F7BA005, 0x6F7BCB8A, 0x6F7BE466,
              0x6F7BE508, 0x6F7BE5AE, 0x6F7BE601, 0x6F7BE6E1, 0x6F84F8EC]
    check(e8 == want10 and e9 == [], "S5 6f156f00 ten callers")
    hostset = set(find_prologue(gdata, gsecs, s) for s in want10)
    check(hostset == {0x6F049190, 0x6F7B9FD4, 0x6F7BCB50, 0x6F7BE0AE, 0x6F7BE6B0, 0x6F84F7A0},
          "S5 caller host set 6 bodies")
    check(file_contains("evidence/summaries/e0092-saveflush.txt", "0x6f155d85->0x6f155ab0"),
          "S5 saveflush F4 container join")

    # ---------- build summary ----------
    text = build_summary()
    if args.write:
        with open(SUMMARY, "wb") as f:
            f.write(text.encode("utf-8"))
        print("summary written:", SUMMARY)
    print("SELF-CHECK %d/%d %s" % (PASS, PASS + FAIL, "ALL PASS" if FAIL == 0 else "FAILURES"))
    h = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print("summary sha256 %s (%dB)" % (h, len(text.encode('utf-8'))))
    return 1 if FAIL else 0


if __name__ == "__main__":
    sys.exit(main())
