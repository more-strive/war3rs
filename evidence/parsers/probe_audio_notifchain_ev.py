# -*- coding: utf-8 -*-
# AUDIO-NOTIFCHAIN-EV 探针（audio 台账轮 106·probe_audio_notifchain_ev.py）：e0291 轮 105 沿留①
# ＝通知链三体 0x6f038a60/0x6f035cc0/0x6f0f3320 own-body 体级逐句（域窗）
# ＝S0 基线＋轮 99/102/103/105 PIN 链 import（probe_audio_shorttag_ev←poolget←pooldeep←regchain2）
# ＝S1 三体 body facts（extent/count/kind/pre_cc/sha256 机读 PIN）
# ＝S2 三体全 SEQ 逐句落档（machine-formatted 零手抄·47+42+22 条）
# ＝S3 体 A 机械解＝0x6f038a60 节点→[+0x6c] 惰性类型数据对象原语
#   （ecx=tag 唯一消费参·edx 输入零读死参机验·[0x6fbb82bc] mgr·0x6f17a710 fourCC 哈希·
#   管理器表 {mask+0x30,桶+0x28} 桶步 ×3·节点 {+4 hash,+0x18 tag}＝e0211 L1294 布局逐位·
#   node[+0x6c] 缓存直返／零则 0x6f038e50 创建回写（e0239 raw-c/g join）·双 ret 站·
#   边界尾 cc×3→mov eax,'aga+' 0x2b616761 根 tag 常量自证）
# ＝S4 体 B 机械解＝0x6f035cc0 数组段删除原语
#   （ecx=子树基·[esp+4]=起删下标 arg1·[esp+8]=删除数 arg2·ret 8 弹双参·计数 [ebx+0x1c]·
#   数组基 [ebx+0xc]·元素 0x2C·越界门 arg1≥count→ret 0·clamp esi=min(arg2,count−arg1)·
#   IAT 0x6f94e46c=MSVCR120.dll!memmove 机读＝尾段下移·sub [ebx+0x1c],esi 站 0x6f035d0c
#   ＝e0231 既档站逐位 join·返 1）
# ＝S5 体 C 机械解＝0x6f0f3320 活实例链遍历通知体
#   （ecx=this 类型数据对象·[esp+4]=版本=[mgr+4]·ret 4·链头 [this+0x58]＝e0278 join·
#   逐实例 push ebx/push edi/call 0x6f0f3300 shell＝arg1 门＋eax+=0x108（this→this+0x108
#   子树·与体 B 子树基同构）＋E9 0x6f0f3313→0x6f0f3220 尾跳＝孪生体（e0278 C-B30 既档
#   [0x6f0f3220,0x6f0f32e0) 73 条·live walk count=73 join·版本过滤 [ebp+0xc]）·
#   边界尾 cc×7→0x6f0f3350 经典序言自证）
# ＝S6 caller census 三通道（A 恰 2/B 恰 4/C 恰 1 独占·shell 恰 1·0x6f038e50 恰 1·E9/dw 全零
#   ＝纯直调封口·FUN_6f038b20 96B/26 sha 35e96c08b5b0f15f…＝e0319 C29/objdata-reconcile join）
# ＝S7 短标签 caller 形 live join（body_facts(0x6f0308c0) 重读·extent/count/kind 对轮 105
#   committed PIN·三通知站 idx149/159/169＋实参装配站逐位）
# ＝S8 IAT 名面（0x6f94e46c=MSVCR120.dll!memmove＋四 knowns sanity）
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN=builder .local/audio-notifchain-ev-r106/（recon1/recon2→facts.json/facts2.json→gen_probe）
#   自 Game.dll 机械读数注入零手抄；--write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_shorttag_ev as P105  # noqa: E402  模块级零副作用＝PIN 链

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "e0291-notifchain-ev.txt")
NL = chr(10)

R96 = P105.R96
data, base, secs = R96.data, R96.base, R96.secs
md = R96.md
rb = R96.rb
CENSUS = P105.CENSUS

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def emit(s):
    OUT.append(s)


FA = 0x6F038A60
FB = 0x6F035CC0
FC = 0x6F0F3320

# ---- PE import table parse（零桥 IAT VA→(dll,name)·recon2 同款）----
def _rva2off(rva):
    va = base + rva
    for nm, va0, vs, ro, rs in secs:
        if va0 <= va < va0 + max(vs, rs):
            return ro + (va - va0)
    return None


def _iat_map():
    imports = {}
    off = _rva2off(struct.unpack_from("<I", data, struct.unpack_from("<I", data, 0x3C)[0] + 0x18 + 96 + 8)[0])
    while True:
        oft, tds, fwd, name_rva, ft = struct.unpack_from("<IIIII", data, off)
        if oft == 0 and ft == 0:
            break
        noff = _rva2off(name_rva)
        k = data.index(b"\x00", noff)
        dll = data[noff:k].decode("ascii")
        thunk = oft if oft else ft
        i = 0
        while True:
            t = struct.unpack_from("<I", data, _rva2off(thunk) + 4 * i)[0]
            if t == 0:
                break
            if t & 0x80000000:
                nm = "#" + str(t & 0xFFFF)
            else:
                toff = _rva2off(t)
                k = data.index(b"\x00", toff + 2)
                nm = data[toff + 2:k].decode("ascii")
            imports[base + ft + 4 * i] = dll + "!" + nm
            i += 1
        off += 20
    return imports


def run():
    chk(base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    chk(len(CENSUS) == 1074, "S0 census import 1074")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99/102/103/105 PIN 链"
         " import（1074 池柄/短码锚）复用零手抄")

    # ---- S1 三体 body facts PIN ----
    bfA = R96.body_facts(FA)
    bfB = R96.body_facts(FB)
    bfC = R96.body_facts(FC)
    chk(bfA["start"] == FA and bfA["iend"] == 0x6f038acd and bfA["size"] == 109
        and bfA["count"] == 47 and bfA["kind"] == 'ret_cc3' and bfA["pre_cc"] == 1,
        "S1 body A extent")
    chk(bfA["sha256"] == 'c646568be79e9f8cef508155ece074ea301ecdc8eb8a91b1737b3174f956ba80', "S1 body A sha")
    chk(bfB["start"] == FB and bfB["iend"] == 0x6f035d1b and bfB["size"] == 91
        and bfB["count"] == 42 and bfB["kind"] == 'ret_cc5' and bfB["pre_cc"] == 4,
        "S1 body B extent")
    chk(bfB["sha256"] == 'b63bb5645695a1144c862ddfb1a97dade8ab23cb371f1614da551e62e6cb18df', "S1 body B sha")
    chk(bfC["start"] == FC and bfC["iend"] == 0x6f0f3349 and bfC["size"] == 41
        and bfC["count"] == 22 and bfC["kind"] == 'ret_cc7' and bfC["pre_cc"] == 4,
        "S1 body C extent")
    chk(bfC["sha256"] == 'aae9be39fbddf7f19c11c130d5ecd6df82f16c1b78111c8889612f10d4d22722', "S1 body C sha")
    emit("[S1] 三体机读 extent＝A [0x6f038a60,0x6f038acd) 109B/47 ret_cc3 pre_cc1"
         " sha c646568be79e9f8c…＝B [0x6f035cc0,0x6f035d1b) 91B/42 ret_cc5 pre_cc4"
         " sha b63bb5645695a114…＝C [0x6f0f3320,0x6f0f3349) 41B/22 ret_cc7 pre_cc4"
         " sha aae9be39fbddf7f1…（0x6f0f3320 extent 站级 e0278 C-B30『尾 0x6f0f3510』＝尾调站非 extent"
         " 终点·机读 extent 收敛 [0x6f0f3320,0x6f0f3349)）")
    emit("[S2] 体 A 0x6f038a60 全 %d 条逐句：" % bfA["count"])
    emit(NL.join("%3d %08x %-16s %s %s" % (kk, a, h, m, o)
                 for kk, (a, h, m, o) in enumerate(bfA["seq"])))
    emit("[S2] 体 B 0x6f035cc0 全 %d 条逐句：" % bfB["count"])
    emit(NL.join("%3d %08x %-16s %s %s" % (kk, a, h, m, o)
                 for kk, (a, h, m, o) in enumerate(bfB["seq"])))
    emit("[S2] 体 C 0x6f0f3320 全 %d 条逐句：" % bfC["count"])
    emit(NL.join("%3d %08x %-16s %s %s" % (kk, a, h, m, o)
                 for kk, (a, h, m, o) in enumerate(bfC["seq"])))

    # ---- S3 体 A 机械解 ----
    idx = {kk: (a, h, m, o) for kk, (a, h, m, o) in enumerate(bfA["seq"])}
    chk(idx[3][2:] == ('mov', 'dword ptr [ebp - 4], ecx'), "A i3 mov dword ptr [ebp - 4], ecx")
    chk(idx[4][2:] == ('lea', 'ecx, [ebp - 4]'), "A i4 lea ecx, [ebp - 4]")
    chk(idx[6][2:] == ('mov', 'esi, dword ptr [0x6fbb82bc]'), "A i6 mov esi, dword ptr [0x6fbb82bc]")
    chk(idx[7][2:] == ('call', '0x6f17a710'), "A i7 call 0x6f17a710")
    chk(idx[9][2:] == ('mov', 'eax, dword ptr [esi + 0x30]'), "A i9 mov eax, dword ptr [esi + 0x30]")
    chk(idx[11][2:] == ('je', '0x6f038ac6'), "A i11 je 0x6f038ac6")
    chk(idx[12][2:] == ('and', 'eax, edx'), "A i12 and eax, edx")
    chk(idx[14][2:] == ('lea', 'ecx, [eax + eax*2]'), "A i14 lea ecx, [eax + eax*2]")
    chk(idx[15][2:] == ('mov', 'eax, dword ptr [esi + 0x28]'), "A i15 mov eax, dword ptr [esi + 0x28]")
    chk(idx[16][2:] == ('mov', 'esi, dword ptr [eax + ecx*4 + 8]'), "A i16 mov esi, dword ptr [eax + ecx*4 + 8]")
    chk(idx[21][2:] == ('cmp', 'dword ptr [esi + 4], edx'), "A i21 cmp dword ptr [esi + 4], edx")
    chk(idx[23][2:] == ('cmp', 'dword ptr [esi + 0x18], eax'), "A i23 cmp dword ptr [esi + 0x18], eax")
    chk(idx[26][2:] == ('mov', 'esi, dword ptr [ecx + esi + 4]'), "A i26 mov esi, dword ptr [ecx + esi + 4]")
    chk(idx[29][2:] == ('xor', 'esi, esi'), "A i29 xor esi, esi")
    chk(idx[33][2:] == ('mov', 'eax, dword ptr [esi + 0x6c]'), "A i33 mov eax, dword ptr [esi + 0x6c]")
    chk(idx[35][2:] == ('jne', '0x6f038ac8'), "A i35 jne 0x6f038ac8")
    chk(idx[36][2:] == ('call', '0x6f038e50'), "A i36 call 0x6f038e50")
    chk(idx[37][2:] == ('mov', 'dword ptr [esi + 0x6c], eax'), "A i37 mov dword ptr [esi + 0x6c], eax")
    chk(idx[41][2:] == ('ret', ''), "A i41 ret ")
    chk(idx[42][2:] == ('xor', 'eax, eax'), "A i42 xor eax, eax")
    chk(idx[46][2:] == ('ret', ''), "A i46 ret ")
    chk(not any("edx" in o for _, _, _, o in bfA["seq"][:8]), "S3 edx dead-arg head zero-read")
    chk(idx[8][2:] == ("mov", "edx, eax"), "S3 edx first write = hash result")
    chk(rb(0x6F038ACD, 16).hex() == 'ccccccb86167612bc3cccccccccccccc', "S3 A boundary tail bytes")
    chk(struct.unpack_from("<I", rb(0x6F038AD1, 4), 0)[0] == 0x2B616761,
        "S3 next-fn 'aga+' root constant")
    emit("[S3] 体 A 机械解＝0x6f038a60 节点→[+0x6c] 惰性类型数据对象原语（e0239 raw-b 读法 join）"
         "＝签名 (ecx=tag fourCC 唯一消费参)·[ebp-4] 落栈取址 &amp;tag→esi=[0x6fbb82bc] mgr"
         "→call 0x6f17a710（fourCC 哈希·e0211 L1294 join）→管理器表 {mask [esi+0x30],桶"
         " [esi+0x28]} 桶步 ×3·节点 {+4 hash,+0x18 tag} 走查（短标签 Phase2 同款布局逐位）"
         "＝**edx 输入死参机验**＝step0-7 零 'edx' 操作数·step8 edx=eax 覆写＝短标签 caller"
         " edx=冲突旗/e0319 借出链 edx=1 两形均未消费＝mask==−1/节点 miss → xor eax,eax 返 0"
         "＝node[+0x6c]≠0 缓存直返／==0 → call 0x6f038e50（[0x6f038e50,0x6f038ea7)"
         " 87B/23 ret_cc9＝e0239 raw-c/g 创建体 join·E8 caller 恰 1"
         " 站 0x6f038ab9 即本体）"
         "→[esi+0x6c]=eax 回写缓存→返 eax＝双 ret 站 0x6f038ac5（创建路）/0x6f038acc（共享尾）"
         "＝边界尾 cc×3→mov eax,'aga+' 0x2b616761 根 tag 常量（e0239 boot join）自证")

    # ---- S4 体 B 机械解 ----
    idx = {kk: (a, h, m, o) for kk, (a, h, m, o) in enumerate(bfB["seq"])}
    chk(idx[3][2:] == ('mov', 'ebx, ecx'), "B i3 mov ebx, ecx")
    chk(idx[5][2:] == ('mov', 'edi, dword ptr [ebp + 8]'), "B i5 mov edi, dword ptr [ebp + 8]")
    chk(idx[6][2:] == ('mov', 'edx, dword ptr [ebx + 0x1c]'), "B i6 mov edx, dword ptr [ebx + 0x1c]")
    chk(idx[7][2:] == ('cmp', 'edi, edx'), "B i7 cmp edi, edx")
    chk(idx[8][2:] == ('jb', '0x6f035cd9'), "B i8 jb 0x6f035cd9")
    chk(idx[10][2:] == ('xor', 'eax, eax'), "B i10 xor eax, eax")
    chk(idx[13][2:] == ('ret', '8'), "B i13 ret 8")
    chk(idx[15][2:] == ('mov', 'esi, dword ptr [ebp + 0xc]'), "B i15 mov esi, dword ptr [ebp + 0xc]")
    chk(idx[16][2:] == ('lea', 'eax, [edi + esi]'), "B i16 lea eax, [edi + esi]")
    chk(idx[17][2:] == ('cmp', 'eax, edx'), "B i17 cmp eax, edx")
    chk(idx[18][2:] == ('jbe', '0x6f035ce8'), "B i18 jbe 0x6f035ce8")
    chk(idx[19][2:] == ('mov', 'esi, edx'), "B i19 mov esi, edx")
    chk(idx[20][2:] == ('sub', 'esi, edi'), "B i20 sub esi, edi")
    chk(idx[21][2:] == ('sub', 'edx, edi'), "B i21 sub edx, edi")
    chk(idx[22][2:] == ('sub', 'edx, esi'), "B i22 sub edx, esi")
    chk(idx[23][2:] == ('je', '0x6f035d0c'), "B i23 je 0x6f035d0c")
    chk(idx[24][2:] == ('imul', 'eax, edx, 0x2c'), "B i24 imul eax, edx, 0x2c")
    chk(idx[26][2:] == ('lea', 'eax, [edi + esi]'), "B i26 lea eax, [edi + esi]")
    chk(idx[27][2:] == ('imul', 'eax, eax, 0x2c'), "B i27 imul eax, eax, 0x2c")
    chk(idx[28][2:] == ('add', 'eax, dword ptr [ebx + 0xc]'), "B i28 add eax, dword ptr [ebx + 0xc]")
    chk(idx[30][2:] == ('imul', 'eax, edi, 0x2c'), "B i30 imul eax, edi, 0x2c")
    chk(idx[31][2:] == ('add', 'eax, dword ptr [ebx + 0xc]'), "B i31 add eax, dword ptr [ebx + 0xc]")
    chk(idx[33][2:] == ('call', 'dword ptr [0x6f94e46c]'), "B i33 call dword ptr [0x6f94e46c]")
    chk(idx[34][2:] == ('add', 'esp, 0xc'), "B i34 add esp, 0xc")
    chk(idx[35][2:] == ('sub', 'dword ptr [ebx + 0x1c], esi'), "B i35 sub dword ptr [ebx + 0x1c], esi")
    chk(idx[36][2:] == ('mov', 'eax, 1'), "B i36 mov eax, 1")
    chk(idx[41][2:] == ('ret', '8'), "B i41 ret 8")
    chk(rb(0x6F035D0C, 3).hex() == "29731c", "S4 e0231 station bytes sub [ebx+0x1c],esi")
    chk(rb(0x6F035D1B, 16).hex() == 'cccccccccc8b411c85c07506b8010000', "S4 B boundary tail bytes")
    emit("[S4] 体 B 机械解＝0x6f035cc0 数组段删除原语＝签名 (ecx=子树基, [esp+4]=起删下标"
         " arg1, [esp+8]=删除数 arg2)·ret 8 弹双参＝ebx=ecx·edi=arg1·edx=[ebx+0x1c] 计数"
         "→越界门 arg1≥count → xor eax,eax ret 8（返 0）＝esi=arg2·clamp esi=min(arg2,"
         " count−arg1)（lea [edi+esi]/cmp/jbe/…）＝edx=count−arg1−esi 尾段元素数·==0 跳过"
         " memmove 直减计数＝call [0x6f94e46c]＝IAT 机读 **MSVCR120.dll!memmove**"
         "（dst=base+arg1×0x2C, src=base+(arg1+esi)×0x2C, size=edx×0x2C·数组基 [ebx+0xc]"
         "·计数 [ebx+0x1c]·元素 0x2C）＝**sub [ebx+0x1c],esi 站 0x6f035d0c＝e0231 既档站"
         "逐位 join**·mov eax,1 返 1·ret 8＝短标签 caller 形 (td+0x108, 0, [td+0x124])"
         "＝首段 [td+0x124] 待删元素剪除＝边界尾 cc×5→mov eax,[ecx+0x1c] 计数 getter stub 自证")

    # ---- S5 体 C 机械解＋shell 链 ----
    idx = {kk: (a, h, m, o) for kk, (a, h, m, o) in enumerate(bfC["seq"])}
    chk(idx[4][2:] == ('mov', 'edi, ecx'), "C i4 mov edi, ecx")
    chk(idx[5][2:] == ('mov', 'esi, dword ptr [edi + 0x58]'), "C i5 mov esi, dword ptr [edi + 0x58]")
    chk(idx[7][2:] == ('je', '0x6f0f3343'), "C i7 je 0x6f0f3343")
    chk(idx[9][2:] == ('mov', 'ebx, dword ptr [ebp + 8]'), "C i9 mov ebx, dword ptr [ebp + 8]")
    chk(idx[10][2:] == ('push', 'ebx'), "C i10 push ebx")
    chk(idx[11][2:] == ('push', 'edi'), "C i11 push edi")
    chk(idx[12][2:] == ('mov', 'ecx, esi'), "C i12 mov ecx, esi")
    chk(idx[13][2:] == ('call', '0x6f0f3300'), "C i13 call 0x6f0f3300")
    chk(idx[14][2:] == ('mov', 'esi, dword ptr [esi + 8]'), "C i14 mov esi, dword ptr [esi + 8]")
    chk(idx[16][2:] == ('jne', '0x6f0f3332'), "C i16 jne 0x6f0f3332")
    chk(idx[21][2:] == ('ret', '4'), "C i21 ret 4")
    bfS = R96.body_facts(0x6F0F3300)
    chk(bfS["start"] == 0x6F0F3300 and bfS["iend"] == 0x6f0f331c and bfS["size"] == 28
        and bfS["count"] == 11 and bfS["kind"] == 'ret_cc4'
        and bfS["pre_cc"] == 8, "S5 shell extent")
    chk(bfS["sha256"] == '4c6c9e7f3e21f35a674bce2ba28eadc302ea750e2cdddecdacc51f0246ac7dca', "S5 shell sha")
    idxS = {kk: (a, h, m, o) for kk, (a, h, m, o) in enumerate(bfS["seq"])}
    chk(idxS[2][2:] == ('mov', 'eax, dword ptr [ebp + 8]'), "S i2 mov eax, dword ptr [ebp + 8]")
    chk(idxS[3][2:] == ('test', 'eax, eax'), "S i3 test eax, eax")
    chk(idxS[4][2:] == ('je', '0x6f0f3318'), "S i4 je 0x6f0f3318")
    chk(idxS[5][2:] == ('add', 'eax, 0x108'), "S i5 add eax, 0x108")
    chk(idxS[6][2:] == ('mov', 'dword ptr [ebp + 8], eax'), "S i6 mov dword ptr [ebp + 8], eax")
    chk(idxS[7][2:] == ('pop', 'ebp'), "S i7 pop ebp")
    chk(idxS[8][2:] == ('jmp', '0x6f0f3220'), "S i8 jmp 0x6f0f3220")
    chk(idxS[9][2:] == ('pop', 'ebp'), "S i9 pop ebp")
    chk(idxS[10][2:] == ('ret', '8'), "S i10 ret 8")
    relS = struct.unpack_from("<i", rb(0x6F0F3314, 4), 0)[0]
    chk(0x6F0F3313 + 5 + relS == 0x6F0F3220, "S5 shell E9 target twin 0x6f0f3220")
    bfT = R96.body_facts(0x6F0F3220)
    chk(bfT["count"] == 73, "S5 twin live walk count join e0278 C-B30 73 条")
    chk(rb(0x6F0F3349, 16).hex() == 'cccccccccccccc558bec568bf18b4d08', "S5 C boundary tail bytes")
    chk(rb(0x6F0F3350, 3) == bytes([0x55, 0x8B, 0xEC]), "S5 afterC classic prologue")
    emit("[S5] 体 C 机械解＝0x6f0f3320 活实例链遍历通知体＝签名 (ecx=this 类型数据对象,"
         " [esp+4]=版本)·ret 4 弹 [mgr+4]＝edi=ecx→esi=[edi+0x58] 活实例链头（e0278『遍历"
         " [def+0x58] 活实例链表』join）→空退＝环 {push ebx([ebp+8])·push edi(this)·ecx=esi"
         "·call 0x6f0f3300·esi=[esi+8] next·jne} 逐实例派发＝**shell 0x6f0f3300"
         " [0x6f0f3300,0x6f0f331c) 28B/11 ret_cc4 pre_cc8**＝arg1 门（test/je→pop ebp"
         " ret 8）＋**eax+=0x108（this→this+0x108 子树·与体 B 子树基同构）**＋[ebp+8]=eax"
         " 改写＋pop ebp＋E9 0x6f0f3313→0x6f0f3220 尾跳＝E9 缝宿主实形＝孪生体 0x6f0f3220"
         "（e0278 C-B30 既档 [0x6f0f3220,0x6f0f32e0) 73 条·live walk count=73"
         " join·按版本号 [ebp+0xc] 过滤＝[mgr+4]·尾调 0x6f0f3510 既档承原样）＝边界尾 cc×7"
         "→0x6f0f3350 55 8b ec 经典序言自证")

    # ---- S6 caller census 三通道 ----
    i8A, i9A, dwA = R96.callers_of(FA)
    i8B, i9B, dwB = R96.callers_of(FB)
    i8C, i9C, dwC = R96.callers_of(FC)
    i8S, i9S, dwS = R96.callers_of(0x6F0F3300)
    i8E, i9E, dwE = R96.callers_of(0x6F038E50)
    chk(sorted(hex(x) for x in i8A) == ['0x6f030a53', '0x6f038b30'], "S6 A E8 census")
    chk(len(i9A) == 0 and len(dwA) == 0, "S6 A E9/dw zero")
    chk(sorted(hex(x) for x in i8B) == ['0x6f030a71', '0x6f035d50', '0x6f0362e3', '0x6f0f246c'], "S6 B E8 census")
    chk(len(i9B) == 0 and len(dwB) == 0, "S6 B E9/dw zero")
    chk(sorted(hex(x) for x in i8C) == ['0x6f030a8c'], "S6 C E8 census = shorttag exclusive")
    chk(len(i9C) == 0 and len(dwC) == 0, "S6 C E9/dw zero")
    chk(sorted(hex(x) for x in i8S) == ['0x6f0f3336'], "S6 shell E8 census = body C exclusive")
    chk(sorted(hex(x) for x in i8E) == ['0x6f038ab9'], "S6 creation body E8 census = body A exclusive")
    bf20 = R96.body_facts(0x6F038B20)
    chk(bf20["start"] == 0x6F038B20 and bf20["iend"] == 0x6f038b80 and bf20["size"] == 96
        and bf20["count"] == 26, "S6 FUN_6f038b20 extent join e0319 C29")
    chk(bf20["sha256"] == '35e96c08b5b0f15f60627b4de75bbc3ca54e99313d114cd1671219682714141a', "S6 FUN_6f038b20 sha join objdata-reconcile")
    chk(0x6F038B20 <= 0x6F038B30 < bf20["iend"] and any(a == 0x6F038B30 and m == "call" and o == "0x6f038a60"
        for a, h, m, o in bf20["seq"]), "S6 station 0x6f038b30 in B20 body calls A")
    emit("[S6] caller census 三通道＝A E8 恰 2 {0x6f030a53＝短标签 Phase4 join 站·0x6f038b30"
         "∈FUN_6f038b20}·B E8 恰 4 {0x6f030a71＝短标签 join 站·0x6f035d50·0x6f0362e3·"
         "0x6f0f246c（e0278 事件域邻域站）}·**C E8 恰 1 站 0x6f030a8c＝短标签通知链独占**"
         "·shell E8 恰 1 站 0x6f0f3336＝体 C 内环独占·0x6f038e50 E8 恰 1 站 0x6f038ab9"
         "＝体 A 独占＝**五目标 E9/dw 通道全零＝纯直调封口**＝FUN_6f038b20"
         " [0x6f038b20,0x6f038b80) 96B/26 sha 35e96c08b5b0f15f…＝e0319 C29 96B/26/ret 4"
         " 既档 join＋objdata-ev-reconcile sha 35e96c08…141a 逐位 join")

    # ---- S7 短标签 caller 形 live join ----
    bf7 = R96.body_facts(0x6F0308C0)
    chk(bf7["start"] == 0x6F0308C0 and bf7["iend"] == 0x6F030AA2 and bf7["count"] == 180
        and bf7["kind"] == "ret_cc14", "S7 shorttag committed PIN live join")
    idx7 = {kk: (a, h, m, o) for kk, (a, h, m, o) in enumerate(bf7["seq"])}
    chk(idx7[147][2:] == ('mov', 'edx, dword ptr [ebp - 8]'), "S7 i147 mov edx, dword ptr [ebp - 8]")
    chk(idx7[148][2:] == ('mov', 'ecx, eax'), "S7 i148 mov ecx, eax")
    chk(idx7[149][2:] == ('call', '0x6f038a60'), "S7 i149 call 0x6f038a60")
    chk(idx7[150][2:] == ('mov', 'ebx, eax'), "S7 i150 mov ebx, eax")
    chk(idx7[151][2:] == ('test', 'ebx, ebx'), "S7 i151 test ebx, ebx")
    chk(idx7[153][2:] == ('mov', 'eax, dword ptr [ebx + 0x124]'), "S7 i153 mov eax, dword ptr [ebx + 0x124]")
    chk(idx7[154][2:] == ('lea', 'ecx, [ebx + 0x108]'), "S7 i154 lea ecx, [ebx + 0x108]")
    chk(idx7[157][2:] == ('push', 'eax'), "S7 i157 push eax")
    chk(idx7[158][2:] == ('push', '0'), "S7 i158 push 0")
    chk(idx7[159][2:] == ('call', '0x6f035cc0'), "S7 i159 call 0x6f035cc0")
    chk(idx7[162][2:] == ('push', 'ebx'), "S7 i162 push ebx")
    chk(idx7[163][2:] == ('call', 'dword ptr [eax + 0x20]'), "S7 i163 call dword ptr [eax + 0x20]")
    chk(idx7[164][2:] == ('cmp', 'dword ptr [ebp - 8], 0'), "S7 i164 cmp dword ptr [ebp - 8], 0")
    chk(idx7[166][2:] == ('mov', 'eax, dword ptr [ebp - 0x10]'), "S7 i166 mov eax, dword ptr [ebp - 0x10]")
    chk(idx7[168][2:] == ('push', 'dword ptr [eax + 4]'), "S7 i168 push dword ptr [eax + 4]")
    chk(idx7[169][2:] == ('call', '0x6f0f3320'), "S7 i169 call 0x6f0f3320")
    chk(idx7[172][2:] == ('push', 'esi'), "S7 i172 push esi")
    chk(idx7[173][2:] == ('call', 'dword ptr [eax + 4]'), "S7 i173 call dword ptr [eax + 4]")
    emit("[S7] 短标签 caller 形 live join＝body_facts(0x6f0308c0) 重读 extent/count/kind 对"
         "轮 105 committed PIN（[0x6f0308c0,0x6f030aa2) 180 ret_cc14）＝通知三站 idx149"
         " call 0x6f038a60（edx=[ebp-8]=冲突旗·ecx=slot7 返值）/idx159 call 0x6f035cc0"
         "（push [ebx+0x124]·push 0＝(td+0x108,0,[td+0x124])）/idx169 call 0x6f0f3320"
         "（ecx=ebx=0x6f038a60 返值·push [mgr+4]）＋实参装配站逐位＝冲突旗双门机读"
         "（slot7 返零/[td+0x124] 零/冲突旗零三早退·idx152/156/165 je 0x6f030a99）")

    # ---- S8 IAT 名面 ----
    imap = _iat_map()
    chk(imap.get(0x6F94E46C) == 'MSVCR120.dll!memmove', "S8 IAT 0x6f94e46c memmove")
    chk(imap.get(0x6F94E284) == 'KERNEL32.dll!LeaveCriticalSection', "S8 sanity LeaveCriticalSection")
    chk(imap.get(0x6F94E1A0) == 'KERNEL32.dll!InterlockedExchange', "S8 sanity InterlockedExchange")
    chk(imap.get(0x6F94E268) == 'KERNEL32.dll!InitializeCriticalSection', "S8 sanity InitializeCriticalSection")
    chk(imap.get(0x6F94E280) == 'KERNEL32.dll!EnterCriticalSection', "S8 sanity EnterCriticalSection")
    emit("[S8] IAT 名面＝0x6f94e46c＝MSVCR120.dll!memmove（体 B 尾段下移调用·机读）＋四"
         " sanity knowns（LeaveCriticalSection/InterlockedExchange/InitializeCriticalSection/"
         "EnterCriticalSection）＝导入表解析器自证")

    # ---- 沿留 ----
    emit("[沿留] ①通知链下游孪生体 0x6f0f3220 own-body 逐句（e0278 C-B30 站级在档·体级 SEQ"
         " 空洞·域窗按需）②0x6f0f3510 own-body（孪生尾调·域窗按需）③体 B 非短标签 caller 三站"
         " {0x6f035d50/0x6f0362e3/0x6f0f246c} 宿主归容（域窗按需）④[td+0x124] 待删数域写方"
         "（注册域窗）⑤[mgr+4] 版本域写方/语义（AGILE 管理器运行期面·他机承原样）⑥轮 105 沿留"
         "②④＋各轮承原样＋运行期件他机承原样")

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
