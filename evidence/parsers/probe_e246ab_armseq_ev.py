#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246ab_armseq_ev.py v1 — E-0246 增补批 ab（MENU-ARMSEQ2-EV 2026-12-19·menu 台账 R494·死窗 MENU-ARMSEQ-EV 留盘件收编续用）
#   ② A 段 CGameState 查询族与 SEH 面＝FUN_6f351690（CGameUI vt[3] id0 臂宿主＝聊天输入提交体）真体 215 条 SEQ 复钉
#      ＋SEH 帧（__ehhandler$ thunk 0x6f8da1fb〔GS 双复核〕→FuncInfo 0x6faf5ec0〔magic 19930522〕→MSVCR120!__CxxFrameHandler3）
#      ＋语义站钉＋直接 callee own-body 新钉（取文本/收件选择/斜杠命令分派/消息构造与发送/回显显示/玩家聊天事件）
#   ① 臂宿主 own-body 首批 24 体（496 条）SEQ 复钉＋批 w 探针源 B_NN／R493 登记表 hosts.rs／Game.dll 三方互证
#      ＋语义站钉＋四臂分发实参／速度三臂位级／定时器句柄族／模式键模板头归一恒等
#   余批 6 体（id1/2/6/13/15/25＝415 条）沿留第二批。
#   补钉：id28（P3 处理块）49 条 SEQ＋E8 恰 3 站站址／id0 唯一 ret 站 0x6f3518f6（R493 U4）；
#        全体体界三通道（条件跳转靶域内／外部零入引除声明第二入口／尾指令 ret|尾跳 jmp／尾垫·次体）；
#        0x6f18cdd0 第二入口薄壳＋0x6f18cde0 取值器（K_18cb00 同全局 0x6fb689cc）。
#   零桥 capstone＋PE 直读，零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
#   生成器机械产出（期望值全机读注入·手写站钉生成期逐条校验）。
# 输出: evidence/summaries/e246ab-armseq.txt（断言全 PASS＋sha256 双跑同哈希；--check 校验字节恒等）
import ast
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(REPO, "evidence", "summaries", "e246ab-armseq.txt")
HOSTS_RS = os.path.join(REPO, "crates", "war3", "src", "glue", "gameui", "vt3_dispatch", "hosts.rs")
PROBE_W = os.path.join(HERE, "probe_e246w_armhosts_ev.py")

MODE = "--write"
if "--check" in sys.argv: MODE = "--check"

lines = []
def out(s=""):
    print(s)
    lines.append(s)
npass = 0
def ok(cond, label):
    global npass
    assert cond, "FAIL: " + label
    npass += 1
    lines.append("[PASS] " + label)

data = open(DLL, "rb").read()
ok(hashlib.sha256(data).hexdigest() == EXPECT_SHA, "S0 Game.dll sha256 基线 e04d1716…0c3a")

def u32a(off):
    return struct.unpack("<I", data[off:off + 4])[0]
e_lfanew = u32a(0x3c)
nsec = struct.unpack("<H", data[e_lfanew + 6:e_lfanew + 8])[0]
opt_size = struct.unpack("<H", data[e_lfanew + 20:e_lfanew + 22])[0]
image_base = u32a(e_lfanew + 24 + 28)
sec_off = e_lfanew + 24 + opt_size
secs = []
for i in range(nsec):
    b = sec_off + i * 40
    nm = data[b:b + 8].rstrip(b"\x00").decode()
    vsz, va, rsz, ro = struct.unpack("<IIII", data[b + 8:b + 24])
    secs.append((nm, va, vsz, ro, rsz))
T = next(s for s in secs if s[0] == ".text")
tbody = data[T[3]:T[3] + T[4]]
TEXT_VA0 = image_base + T[1]
def rva2off(rva):
    for nm, sva, vsz, ro, rsz in secs:
        if sva <= rva < sva + max(vsz, rsz):
            return ro + (rva - sva)
def va2off(va):
    rva = va - image_base
    for nm, sva, vsz, ro, rsz in secs:
        if sva <= rva < sva + max(vsz, rsz) and rva - sva < rsz:
            return ro + (rva - sva)
def sec_of(va):
    rva = va - image_base
    for nm, sva, vsz, ro, rsz in secs:
        if sva <= rva < sva + max(vsz, rsz):
            return nm
def cstr(va, maxn=200):
    o = va2off(va)
    assert o is not None, hex(va)
    bs = bytearray()
    while len(bs) < maxn and data[o + len(bs)]:
        bs.append(data[o + len(bs)])
    return bytes(bs).decode("latin-1")
iat_name = {}
imp_rva = u32a(e_lfanew + 24 + 96 + 8)
o = rva2off(imp_rva)
while True:
    oft, ts, fc, name, ft = struct.unpack("<IIIII", data[o:o + 20])
    if oft == 0 and ft == 0: break
    dll = cstr(image_base + name)
    t = rva2off(oft or ft)
    k = 0
    while True:
        v = u32a(t + 4 * k)
        if v == 0: break
        iat_name[image_base + ft + 4 * k] = "%s!%s" % (dll, ("#%d" % (v & 0xffff)) if v & 0x80000000 else cstr(image_base + v + 2))
        k += 1
    o += 20
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
def walk_range(va_start, va_end):
    pos = va2off(va_start)
    out_ins = []
    cur = va_start
    while cur < va_end:
        ins = next(md.disasm(data[pos:pos + 16], cur))
        out_ins.append(ins)
        pos += ins.size
        cur += ins.size
    assert out_ins and out_ins[-1].address + out_ins[-1].size == va_end, "range decode mismatch 0x%x..0x%x" % (va_start, va_end)
    return out_ins
def seg_sha(insns):
    return hashlib.sha256(b"".join(i.bytes for i in insns)).hexdigest()
def pad_after(en):
    n = 0
    o = va2off(en)
    while n < 64 and data[o + n] == 0xCC:
        n += 1
    return n
def thunk_name(t):
    b0 = data[va2off(t):va2off(t) + 6]
    if b0[:2] == b"\xff\x25":
        return iat_name.get(struct.unpack("<I", b0[2:6])[0])
    return None

# ======================= 数据（生成器机读注入） =======================
BODIES = {}
BODIES_ORDER = ['F690', 'P3', 'A3', 'A4', 'A5', 'A7', 'A8', 'A9', 'A10', 'A11', 'A12', 'A14', 'A16', 'A17', 'A18', 'A19', 'A20', 'A21', 'A22', 'A23', 'A24', 'A26', 'A27', 'A29', 'A31', 'A32', 'K_399630', 'K_0aedf0', 'K_399430', 'K_349820', 'K_349840', 'K_1c4fb0', 'K_350af0', 'K_179c60', 'K_34dfa0', 'K_30d990', 'K_350c20', 'K_350ac0', 'K_302060', 'K_30db40', 'K_355cf0', 'K_241ea0', 'K_354700', 'K_18cb00', 'K_350b30', 'K_0566d0', 'K_314e10', 'K_3582a0', 'K_34f730', 'K_34f6d0', 'K_358350', 'K_3926b0', 'K_355620', 'K_350bb0', 'K_34da80', 'K_354fc0', 'K_34e6c0', 'K_34e720', 'K_358be0', 'K_356e50', 'K_350a70', 'ALT_18cdd0', 'GET_18cde0']
BODIES['F690'] = dict(start=0x6f351690, end=0x6f351974, group='id0', n=215, sha='a87be4df48ddffc502c445e0242f0b7eadf6713205a964e4228ce6a74571b3e7', pad=12, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('push', '-1'), ('push', '0x6f8da1fb'), ('mov', 'eax, dword ptr fs:[0]'), ('push', 'eax'), ('sub', 'esp, 0x1fc'), ('mov', 'eax, dword ptr [0x6fb6a774]'), ('xor', 'eax, ebp'), ('mov', 'dword ptr [ebp - 0x10], eax'), ('push', 'ebx'), ('push', 'esi'), ('push', 'edi'), ('push', 'eax'), ('lea', 'eax, [ebp - 0xc]'), ('mov', 'dword ptr fs:[0], eax'), ('mov', 'ebx, ecx'), ('mov', 'dword ptr [ebp - 0x1fc], ebx'), ('mov', 'ecx, dword ptr [ebx + 0x3fc]'), ('call', '0x6f399630'), ('mov', 'esi, eax'), ('test', 'esi, esi'), ('je', '0x6f3518c9'), ('cmp', 'byte ptr [esi], 0'), ('je', '0x6f3518c9'), ('call', '0x6f30e910'), ('test', 'eax, eax'), ('jne', '0x6f3516ff'), ('lea', 'edx, [eax + 1]'), ('mov', 'ecx, esi'), ('call', '0x6f179c60'), ('test', 'eax, eax'), ('jne', '0x6f3518c9'), ('push', 'esi'), ('mov', 'ecx, ebx'), ('call', '0x6f354700'), ('test', 'eax, eax'), ('jne', '0x6f3518c9'), ('cmp', 'byte ptr [esi], 0x2f'), ('jne', '0x6f35173a'), ('call', '0x6f30e2d0'), ('cmp', 'eax, 0x424e4554'), ('jne', '0x6f35173a'), ('call', '0x6f350af0'), ('test', 'eax, eax'), ('jne', '0x6f3518c9'), ('push', 'esi'), ('mov', 'ecx, ebx'), ('call', '0x6f34dfa0'), ('jmp', '0x6f3518c9'), ('push', '0xff'), ('lea', 'eax, [ebp - 0x15c]'), ('push', 'eax'), ('push', 'esi'), ('call', '0x6f1206e2'), ('mov', 'edx, eax'), ('mov', 'ecx, esi'), ('call', '0x6f2a2300'), ('push', '0x20'), ('lea', 'ecx, [ebp - 0x1f8]'), ('call', '0x6f302060'), ('push', '0x80'), ('lea', 'eax, [ebp - 0x15c]'), ('mov', 'dword ptr [ebp - 4], 0'), ('push', 'eax'), ('lea', 'eax, [ebp - 0x1e0]'), ('push', 'eax'), ('call', '0x6f120634'), ('mov', 'ecx, dword ptr [ebx + 0x3fc]'), ('call', '0x6f399430'), ('mov', 'edx, eax'), ('mov', 'ecx, edx'), ('mov', 'dword ptr [ebp - 0x204], edx'), ('mov', 'dword ptr [ebp - 0x160], edx'), ('sub', 'ecx, 0'), ('je', '0x6f351960'), ('dec', 'ecx'), ('je', '0x6f3518f9'), ('dec', 'ecx'), ('je', '0x6f3517ef'), ('lea', 'eax, [edx - 3]'), ('cmp', 'eax, 0xb'), ('ja', '0x6f3517cc'), ('lea', 'ecx, [edx - 3]'), ('push', '0'), ('lea', 'edx, [ebp - 0x1f8]'), ('call', '0x6f349820'), ('jmp', '0x6f351853'), ('push', 'edx'), ('push', '0x6f98d948'), ('lea', 'eax, [ebp - 0x5c]'), ('push', '0x40'), ('push', 'eax'), ('call', '0x6f1205d4'), ('add', 'esp, 0x10'), ('lea', 'ecx, [ebp - 0x5c]'), ('mov', 'edx, 4'), ('call', '0x6f18cb00'), ('jmp', '0x6f351853'), ('mov', 'edi, dword ptr [0x6fbe4238]'), ('xor', 'esi, esi'), ('xor', 'ebx, ebx'), ('movzx', 'eax, word ptr [edi + 0x28]'), ('mov', 'dword ptr [ebp - 0x200], eax'), ('push', 'ebx'), ('mov', 'ecx, edi'), ('call', '0x6f1c3330'), ('cmp', 'dword ptr [eax + 0x270], 0'), ('je', '0x6f351830'), ('cmp', 'ebx, dword ptr [ebp - 0x200]'), ('je', '0x6f351830'), ('lea', 'ecx, [eax + 0xf0]'), ('call', '0x6f039860'), ('test', 'eax, eax'), ('je', '0x6f351830'), ('mov', 'byte ptr [ebp + esi - 0x1c], bl'), ('inc', 'esi'), ('inc', 'ebx'), ('cmp', 'ebx, 0xc'), ('jb', '0x6f351803'), ('test', 'esi, esi'), ('je', '0x6f35184d'), ('push', '0'), ('lea', 'eax, [ebp - 0x1f8]'), ('mov', 'edx, esi'), ('push', 'eax'), ('lea', 'ecx, [ebp - 0x1c]'), ('call', '0x6f349840'), ('mov', 'ebx, dword ptr [ebp - 0x1fc]'), ('xor', 'ecx, ecx'), ('call', '0x6f30db40'), ('mov', 'edi, dword ptr [ebp - 0x204]'), ('push', 'ecx'), ('mov', 'dword ptr [esp], 0x41200000'), ('mov', 'ecx, ebx'), ('movzx', 'esi, al'), ('lea', 'eax, [ebp - 0x1e0]'), ('push', 'edi'), ('push', 'eax'), ('push', 'esi'), ('call', '0x6f355cf0'), ('mov', 'ecx, dword ptr [ebx + 0x23c]'), ('test', 'ecx, ecx'), ('je', '0x6f35189a'), ('mov', 'ecx, dword ptr [ecx + 0xc]'), ('test', 'ecx, ecx'), ('je', '0x6f35189a'), ('push', 'edi'), ('lea', 'eax, [ebp - 0x1e0]'), ('push', 'eax'), ('push', 'esi'), ('call', '0x6f38d030'), ('mov', 'ecx, dword ptr [0x6fbe4238]'), ('lea', 'edx, [ebp - 0x1e0]'), ('push', 'edx'), ('movzx', 'eax, word ptr [ecx + 0x28]'), ('push', 'eax'), ('call', '0x6f1c3330'), ('mov', 'ecx, eax'), ('call', '0x6f241ea0'), ('mov', 'dword ptr [ebp - 4], 0xffffffff'), ('mov', 'dword ptr [ebp - 0x1f8], 0x6f95214c'), ('mov', 'ecx, dword ptr [ebx + 0x3fc]'), ('push', '0'), ('call', '0x6f392060'), ('mov', 'eax, 1'), ('mov', 'ecx, dword ptr [ebp - 0xc]'), ('mov', 'dword ptr fs:[0], ecx'), ('pop', 'ecx'), ('pop', 'edi'), ('pop', 'esi'), ('pop', 'ebx'), ('mov', 'ecx, dword ptr [ebp - 0x10]'), ('xor', 'ecx, ebp'), ('call', '0x6f771125'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '4'), ('mov', 'eax, dword ptr [0x6fbe4238]'), ('mov', 'ecx, eax'), ('mov', 'dword ptr [ebp - 0x200], eax'), ('movzx', 'edi, word ptr [eax + 0x28]'), ('push', 'edi'), ('call', '0x6f1c3330'), ('mov', 'ecx, eax'), ('call', '0x6f23de10'), ('xor', 'esi, esi'), ('mov', 'dword ptr [ebp - 0x208], eax'), ('xor', 'ebx, ebx'), ('mov', 'ecx, dword ptr [ebp - 0x200]'), ('push', 'ebx'), ('call', '0x6f1c3330'), ('mov', 'eax, dword ptr [eax + 0x270]'), ('test', 'eax, eax'), ('je', '0x6f351955'), ('cmp', 'eax, 2'), ('je', '0x6f351955'), ('cmp', 'ebx, edi'), ('je', '0x6f351955'), ('mov', 'ecx, dword ptr [ebp - 0x208]'), ('push', 'ebx'), ('call', '0x6f1c4fb0'), ('test', 'eax, eax'), ('je', '0x6f351955'), ('mov', 'byte ptr [ebp + esi - 0x1c], bl'), ('inc', 'esi'), ('inc', 'ebx'), ('cmp', 'ebx, 0xc'), ('jb', '0x6f351921'), ('jmp', '0x6f351836'), ('push', '0'), ('lea', 'edx, [ebp - 0x1f8]'), ('mov', 'cl, 0xfd'), ('call', '0x6f349820'), ('jmp', '0x6f351853')], e8=[(1865750220, 1866044976), (1865750244, 1865476368), (1865750258, 1863818336), (1865750274, 1865762560), (1865750292, 1865474768), (1865750304, 1865747184), (1865750320, 1865736096), (1865750343, 1863452386), (1865750352, 1865032448), (1865750365, 1865424992), (1865750396, 1863452212), (1865750407, 1866044464), (1865750466, 1865717792), (1865750488, 1863452116), (1865750504, 1863895808), (1865750534, 1864119088), (1865750562, 1862506592), (1865750600, 1865717824), (1865750613, 1865472832), (1865750646, 1865768176), (1865750677, 1865994288), (1865750700, 1864119088), (1865750707, 1864638112), (1865750737, 1866014816), (1865750766, 1870074149), (1865750795, 1864119088), (1865750802, 1864621584), (1865750824, 1864119088), (1865750855, 1864126384), (1865750890, 1865717792)], ind=[], rets=[1865750774], jmp=[(1865750229, 'je', 1865750729), (1865750238, 'je', 1865750729), (1865750251, 'jne', 1865750271), (1865750265, 'jne', 1865750729), (1865750281, 'jne', 1865750729), (1865750290, 'jne', 1865750330), (1865750302, 'jne', 1865750330), (1865750311, 'jne', 1865750729), (1865750325, 'jmp', 1865750729), (1865750431, 'je', 1865750880), (1865750438, 'je', 1865750777), (1865750445, 'je', 1865750511), (1865750453, 'ja', 1865750476), (1865750471, 'jmp', 1865750611), (1865750509, 'jmp', 1865750611), (1865750546, 'je', 1865750576), (1865750554, 'je', 1865750576), (1865750569, 'je', 1865750576), (1865750580, 'jb', 1865750531), (1865750584, 'je', 1865750605), (1865750659, 'je', 1865750682), (1865750666, 'je', 1865750682), (1865750837, 'je', 1865750869), (1865750842, 'je', 1865750869), (1865750846, 'je', 1865750869), (1865750862, 'je', 1865750869), (1865750873, 'jb', 1865750817), (1865750875, 'jmp', 1865750582), (1865750895, 'jmp', 1865750611)])
BODIES['P3'] = dict(start=0x6f351c70, end=0x6f351d42, group='id28', n=49, sha='30bcb9573153b2ca7a45191e70106a394914e71514a0f8153e20656100e4760b', pad=14, seq=[('push', 'esi'), ('mov', 'esi, ecx'), ('mov', 'eax, dword ptr [esi + 0x41c]'), ('cmp', 'byte ptr [eax + 0xac], 0xff'), ('jae', '0x6f351ca7'), ('mov', 'ecx, dword ptr [esi + 0x3f4]'), ('mov', 'eax, dword ptr [ecx]'), ('call', 'dword ptr [eax + 0xd0]'), ('mov', 'ecx, dword ptr [esi + 0x41c]'), ('mov', 'eax, dword ptr [ecx]'), ('call', 'dword ptr [eax + 0xd0]'), ('mov', 'eax, 1'), ('pop', 'esi'), ('ret', '4'), ('push', '0'), ('call', '0x6f354fc0'), ('mov', 'eax, dword ptr [esi + 0x3c0]'), ('mov', 'dword ptr [eax + 0x624], 1'), ('mov', 'dword ptr [eax + 0x61c], 1'), ('mov', 'ecx, dword ptr [esi + 0x3f4]'), ('mov', 'eax, dword ptr [ecx]'), ('call', 'dword ptr [eax + 0xd4]'), ('mov', 'ecx, dword ptr [esi + 0x3ec]'), ('mov', 'eax, dword ptr [ecx]'), ('mov', 'dword ptr [ecx + 0x90], 1'), ('call', 'dword ptr [eax + 0x68]'), ('mov', 'ecx, dword ptr [esi + 0x3f0]'), ('mov', 'eax, dword ptr [ecx]'), ('mov', 'dword ptr [ecx + 0x90], 1'), ('call', 'dword ptr [eax + 0x68]'), ('mov', 'ecx, dword ptr [esi + 0x3e4]'), ('mov', 'eax, dword ptr [ecx]'), ('mov', 'dword ptr [ecx + 0x90], 1'), ('call', 'dword ptr [eax + 0x68]'), ('mov', 'eax, dword ptr [esi + 0x3ac]'), ('test', 'eax, eax'), ('je', '0x6f351d27'), ('push', 'eax'), ('mov', 'ecx, esi'), ('call', '0x6f356bf0'), ('mov', 'eax, dword ptr [esi + 0x3a8]'), ('test', 'eax, eax'), ('je', '0x6f351d39'), ('push', 'eax'), ('mov', 'ecx, esi'), ('call', '0x6f356900'), ('mov', 'eax, 1'), ('pop', 'esi'), ('ret', '4')], e8=[(1865751721, 1865764800), (1865751842, 1865772016), (1865751860, 1865771264)], ind=[(1865751690, 'dword ptr [eax + 0xd0]'), (1865751704, 'dword ptr [eax + 0xd0]'), (1865751760, 'dword ptr [eax + 0xd4]'), (1865751784, 'dword ptr [eax + 0x68]'), (1865751805, 'dword ptr [eax + 0x68]'), (1865751826, 'dword ptr [eax + 0x68]')], rets=[1865751716, 1865751871], jmp=[(1865751680, 'jae', 1865751719), (1865751837, 'je', 1865751847), (1865751855, 'je', 1865751865)])
BODIES['A3'] = dict(start=0x6f353180, end=0x6f3531a1, group='arm', n=13, sha='d2b108b880d875218c4d84dbcecf283fdb869ac82c54acef8c404fdfebe6cf5e', pad=15, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('mov', 'eax, dword ptr [ebp + 8]'), ('push', '0'), ('push', '0'), ('push', '1'), ('movzx', 'eax, byte ptr [eax + 0x15]'), ('push', 'eax'), ('push', '1'), ('call', '0x6f354240'), ('mov', 'eax, 1'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865757075, 1865761344)], ind=[], rets=[1865757086], jmp=[])
BODIES['A4'] = dict(start=0x6f353530, end=0x6f353551, group='arm', n=13, sha='2da498da86d352d1d9c2eebd4ab86d77669cb405730f7aab5f055cec7352ca72', pad=15, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('mov', 'eax, dword ptr [ebp + 8]'), ('push', '0'), ('push', '0'), ('push', '1'), ('movzx', 'eax, byte ptr [eax + 0x15]'), ('push', 'eax'), ('push', '0'), ('call', '0x6f354240'), ('mov', 'eax, 1'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865758019, 1865761344)], ind=[], rets=[1865758030], jmp=[])
BODIES['A5'] = dict(start=0x6f353330, end=0x6f35336c, group='arm', n=23, sha='468a93f15baac1dc9d3be440786b28f53e504d70408e197e4c484652601d2acd', pad=4, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('push', 'esi'), ('mov', 'esi, dword ptr [ebp + 8]'), ('mov', 'edx, 1'), ('push', 'edi'), ('mov', 'edi, ecx'), ('mov', 'ecx, dword ptr [esi + 0x14]'), ('call', '0x6f358be0'), ('cmp', 'dword ptr [esi + 0x18], 0'), ('je', '0x6f353361'), ('push', '0'), ('push', '0'), ('push', '1'), ('push', '0xff'), ('push', '0'), ('mov', 'ecx, edi'), ('call', '0x6f354240'), ('pop', 'edi'), ('mov', 'eax, 1'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865757506, 1865780192), (1865757532, 1865761344)], ind=[], rets=[1865757545], jmp=[(1865757515, 'je', 1865757537)])
BODIES['A7'] = dict(start=0x6f351f50, end=0x6f351fad, group='arm', n=33, sha='0badf4d874fb631e85e8210780d845ac860f7915cd2d0ee6d4b0ddf02ce90c68', pad=3, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('push', 'esi'), ('mov', 'esi, dword ptr [0x6fbe4238]'), ('test', 'esi, esi'), ('je', '0x6f351fa3'), ('mov', 'eax, dword ptr [esi + 0x30]'), ('test', 'dword ptr [eax + 0x38], 0x4000'), ('ja', '0x6f351fa3'), ('call', '0x6f30e910'), ('test', 'eax, eax'), ('je', '0x6f351f7c'), ('call', '0x6f30e9a0'), ('test', 'eax, eax'), ('je', '0x6f351fa3'), ('mov', 'eax, dword ptr [ebp + 8]'), ('xor', 'cl, cl'), ('mov', 'al, byte ptr [eax + 0x18]'), ('cmp', 'cl, al'), ('mov', 'ecx, 2'), ('sbb', 'dl, dl'), ('and', 'dl, al'), ('cmp', 'dl, cl'), ('movzx', 'eax, dl'), ('cmovb', 'ecx, eax'), ('movzx', 'eax, cl'), ('mov', 'ecx, dword ptr [esi + 0x30]'), ('push', 'eax'), ('call', '0x6f212450'), ('mov', 'eax, 1'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865752426, 1865476368), (1865752435, 1865476512), (1865752478, 1864442960)], ind=[], rets=[1865752490], jmp=[(1865752412, 'je', 1865752483), (1865752424, 'ja', 1865752483), (1865752433, 'je', 1865752444), (1865752442, 'je', 1865752483)])
BODIES['A8'] = dict(start=0x6f352000, end=0x6f352043, group='arm', n=22, sha='1059fe6edfbd8af4c0d614bb6fa475922ccc1c2d447ce881840f7afc8eef1557', pad=13, seq=[('push', 'esi'), ('mov', 'esi, dword ptr [0x6fbe4238]'), ('mov', 'eax, dword ptr [esi + 0x30]'), ('test', 'dword ptr [eax + 0x38], 0x4000'), ('ja', '0x6f35203a'), ('call', '0x6f30e910'), ('test', 'eax, eax'), ('je', '0x6f352025'), ('call', '0x6f30e9a0'), ('test', 'eax, eax'), ('je', '0x6f35203a'), ('mov', 'ecx, dword ptr [esi + 0x30]'), ('mov', 'al, byte ptr [ecx + 0x47]'), ('cmp', 'al, 2'), ('jae', '0x6f35203a'), ('inc', 'al'), ('movzx', 'eax, al'), ('push', 'eax'), ('call', '0x6f212450'), ('mov', 'eax, 1'), ('pop', 'esi'), ('ret', '4')], e8=[(1865752595, 1865476368), (1865752604, 1865476512), (1865752629, 1864442960)], ind=[], rets=[1865752640], jmp=[(1865752593, 'ja', 1865752634), (1865752602, 'je', 1865752613), (1865752611, 'je', 1865752634), (1865752621, 'jae', 1865752634)])
BODIES['A9'] = dict(start=0x6f351fb0, end=0x6f351ff3, group='arm', n=22, sha='93fbf620f10d30eed717ebb1074bd3bac2d92a80c804b3c73764a5a010f99b47', pad=13, seq=[('push', 'esi'), ('mov', 'esi, dword ptr [0x6fbe4238]'), ('mov', 'eax, dword ptr [esi + 0x30]'), ('test', 'dword ptr [eax + 0x38], 0x4000'), ('ja', '0x6f351fea'), ('call', '0x6f30e910'), ('test', 'eax, eax'), ('je', '0x6f351fd5'), ('call', '0x6f30e9a0'), ('test', 'eax, eax'), ('je', '0x6f351fea'), ('mov', 'ecx, dword ptr [esi + 0x30]'), ('mov', 'al, byte ptr [ecx + 0x47]'), ('test', 'al, al'), ('je', '0x6f351fea'), ('dec', 'al'), ('movzx', 'eax, al'), ('push', 'eax'), ('call', '0x6f212450'), ('mov', 'eax, 1'), ('pop', 'esi'), ('ret', '4')], e8=[(1865752515, 1865476368), (1865752524, 1865476512), (1865752549, 1864442960)], ind=[], rets=[1865752560], jmp=[(1865752513, 'ja', 1865752554), (1865752522, 'je', 1865752533), (1865752531, 'je', 1865752554), (1865752541, 'je', 1865752554)])
BODIES['A10'] = dict(start=0x6f3535c0, end=0x6f353611, group='arm', n=31, sha='a35f79ddb29adc459dcfa877c9e737df6f4b3ea0f709d8f9aaa15ac91102f1bc', pad=15, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('sub', 'esp, 8'), ('push', 'esi'), ('mov', 'esi, ecx'), ('lea', 'edx, [ebp - 8]'), ('lea', 'ecx, [ebp - 4]'), ('call', '0x6f30e420'), ('mov', 'edx, dword ptr [ebp - 8]'), ('mov', 'ecx, dword ptr [ebp - 4]'), ('cmp', 'edx, 1'), ('jbe', '0x6f3535e5'), ('dec', 'edx'), ('mov', 'dword ptr [ebp - 8], edx'), ('jmp', '0x6f3535ee'), ('cmp', 'ecx, 8'), ('jae', '0x6f3535ee'), ('inc', 'ecx'), ('mov', 'dword ptr [ebp - 4], ecx'), ('call', '0x6f30f910'), ('mov', 'ecx, esi'), ('call', '0x6f355620'), ('pop', 'esi'), ('test', 'eax, eax'), ('je', '0x6f353606'), ('mov', 'ecx, eax'), ('call', '0x6f3bae40'), ('mov', 'eax, 1'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865758159, 1865475104), (1865758190, 1865480464), (1865758197, 1865766432), (1865758209, 1866182208)], ind=[], rets=[1865758222], jmp=[(1865758173, 'jbe', 1865758181), (1865758179, 'jmp', 1865758190), (1865758184, 'jae', 1865758190), (1865758205, 'je', 1865758214)])
BODIES['A11'] = dict(start=0x6f353560, end=0x6f3535b1, group='arm', n=31, sha='b76740dae54c12618abe0cdae7c11c4491a940b93b04abbb2869a03771ec1a15', pad=15, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('sub', 'esp, 8'), ('push', 'esi'), ('mov', 'esi, ecx'), ('lea', 'edx, [ebp - 4]'), ('lea', 'ecx, [ebp - 8]'), ('call', '0x6f30e420'), ('mov', 'ecx, dword ptr [ebp - 8]'), ('mov', 'edx, dword ptr [ebp - 4]'), ('cmp', 'ecx, 1'), ('jbe', '0x6f353585'), ('dec', 'ecx'), ('mov', 'dword ptr [ebp - 8], ecx'), ('jmp', '0x6f35358e'), ('cmp', 'edx, 2'), ('jae', '0x6f35358e'), ('inc', 'edx'), ('mov', 'dword ptr [ebp - 4], edx'), ('call', '0x6f30f910'), ('mov', 'ecx, esi'), ('call', '0x6f355620'), ('pop', 'esi'), ('test', 'eax, eax'), ('je', '0x6f3535a6'), ('mov', 'ecx, eax'), ('call', '0x6f3bae40'), ('mov', 'eax, 1'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865758063, 1865475104), (1865758094, 1865480464), (1865758101, 1865766432), (1865758113, 1866182208)], ind=[], rets=[1865758126], jmp=[(1865758077, 'jbe', 1865758085), (1865758083, 'jmp', 1865758094), (1865758088, 'jae', 1865758094), (1865758109, 'je', 1865758118)])
BODIES['A12'] = dict(start=0x6f3531b0, end=0x6f35321d, group='arm', n=41, sha='fa18e7353d678071a577d2112adb05b6d06676ff89ab900cf31f68f5c2441037', pad=3, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('mov', 'eax, dword ptr [ebp + 8]'), ('push', 'esi'), ('push', 'edi'), ('mov', 'edi, ecx'), ('mov', 'edx, dword ptr [eax + 0x10]'), ('mov', 'cl, byte ptr [eax + 0x18]'), ('call', '0x6f30e020'), ('xor', 'ecx, ecx'), ('movzx', 'esi, al'), ('call', '0x6f30df40'), ('movzx', 'eax, al'), ('cmp', 'esi, eax'), ('jne', '0x6f3531e6'), ('push', '0'), ('push', '0'), ('push', '1'), ('push', 'esi'), ('push', '0'), ('mov', 'ecx, edi'), ('call', '0x6f354240'), ('call', '0x6f30e9a0'), ('test', 'eax, eax'), ('je', '0x6f353212'), ('mov', 'ecx, edi'), ('call', '0x6f355620'), ('mov', 'esi, eax'), ('test', 'esi, esi'), ('je', '0x6f353212'), ('push', '0'), ('mov', 'ecx, esi'), ('call', '0x6f3be5c0'), ('push', 'dword ptr [esi + 0x178]'), ('mov', 'ecx, edi'), ('call', '0x6f356f30'), ('pop', 'edi'), ('mov', 'eax, 1'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865757120, 1865474080), (1865757130, 1865473856), (1865757153, 1865761344), (1865757158, 1865476512), (1865757169, 1865766432), (1865757184, 1866196416), (1865757197, 1865772848)], ind=[], rets=[1865757210], jmp=[(1865757140, 'jne', 1865757158), (1865757165, 'je', 1865757202), (1865757178, 'je', 1865757202)])
BODIES['A14'] = dict(start=0x6f351f40, end=0x6f351f4f, group='arm', n=4, sha='be130b761fc4e05e36688a00e4f06747948e83d17abb1cada251046d2bea1cca', pad=1, seq=[('push', '0'), ('call', '0x6f34e6c0'), ('mov', 'eax, 1'), ('ret', '4')], e8=[(1865752386, 1865737920)], ind=[], rets=[1865752396], jmp=[])
BODIES['A16'] = dict(start=0x6f3532c0, end=0x6f3532ff, group='arm', n=16, sha='4745f90fdd401addd38e91ba7595c016eea3ee2b5a7e4ae1f91225dd2b128cc0', pad=1, seq=[('push', 'esi'), ('mov', 'esi, ecx'), ('mov', 'ecx, dword ptr [esi + 0x248]'), ('test', 'ecx, ecx'), ('je', '0x6f3532dc'), ('call', '0x6f057790'), ('mov', 'dword ptr [esi + 0x248], 0'), ('push', 'ecx'), ('xor', 'edx, edx'), ('mov', 'dword ptr [esp], 0x40800000'), ('mov', 'ecx, 0x6f358090'), ('call', '0x6f057d50'), ('mov', 'dword ptr [esi + 0x248], eax'), ('mov', 'eax, 1'), ('pop', 'esi'), ('ret', '4')], e8=[(1865757389, 1862629264), (1865757419, 1862630736)], ind=[], rets=[1865757436], jmp=[(1865757387, 'je', 1865757404)])
BODIES['A17'] = dict(start=0x6f353300, end=0x6f353308, group='arm', n=2, sha='0313bfd0cef5226e9622da4eb89d7f2953dbe8898785549f15943417f539bac8', pad=8, seq=[('mov', 'eax, 1'), ('ret', '4')], e8=[], ind=[], rets=[1865757445], jmp=[])
BODIES['A18'] = dict(start=0x6f353280, end=0x6f3532b7, group='arm', n=16, sha='f137bd102a4ebb4095a58f864884438019427f0e6643b284565e705c51041c15', pad=9, seq=[('push', 'esi'), ('mov', 'esi, ecx'), ('mov', 'ecx, dword ptr [esi + 0x248]'), ('test', 'ecx, ecx'), ('je', '0x6f3532a5'), ('call', '0x6f057790'), ('mov', 'dword ptr [esi + 0x248], 0'), ('mov', 'eax, 1'), ('pop', 'esi'), ('ret', '4'), ('push', '0'), ('mov', 'ecx, esi'), ('call', '0x6f34e720'), ('mov', 'eax, 1'), ('pop', 'esi'), ('ret', '4')], e8=[(1865757325, 1862629264), (1865757353, 1865738016)], ind=[], rets=[1865757346, 1865757364], jmp=[(1865757323, 'je', 1865757349)])
BODIES['A19'] = dict(start=0x6f353320, end=0x6f35332f, group='arm', n=4, sha='7bfe989341754a06275452e0da1e837503d495c72f611597bdfc790dece4508b', pad=1, seq=[('push', '1'), ('call', '0x6f34e720'), ('mov', 'eax, 1'), ('ret', '4')], e8=[(1865757474, 1865738016)], ind=[], rets=[1865757484], jmp=[])
BODIES['A20'] = dict(start=0x6f353310, end=0x6f35331f, group='arm', n=4, sha='d6b9bd1a3a36aa7efbeb67ab4cfe6246e2b1fc4ad38543ff31a947bf4d9e90dc', pad=1, seq=[('push', '0'), ('call', '0x6f34e720'), ('mov', 'eax, 1'), ('ret', '4')], e8=[(1865757458, 1865738016)], ind=[], rets=[1865757468], jmp=[])
BODIES['A21'] = dict(start=0x6f353040, end=0x6f353088, group='arm', n=25, sha='9a187fe197c54f6f65682a7d1cdc1362eecab25037768bcbf257811dc120f33d', pad=8, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('push', 'esi'), ('mov', 'esi, ecx'), ('push', 'dword ptr [esi + 0x210]'), ('call', '0x6f350bb0'), ('test', 'eax, eax'), ('je', '0x6f35306f'), ('mov', 'eax, dword ptr [ebp + 8]'), ('cmp', 'dword ptr [eax + 0x10], 4'), ('jne', '0x6f35306f'), ('mov', 'ecx, esi'), ('call', '0x6f34da80'), ('mov', 'eax, 1'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4'), ('push', '1'), ('push', 'dword ptr [esi + 0x224]'), ('mov', 'ecx, esi'), ('call', '0x6f356ac0'), ('mov', 'eax, 1'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865756748, 1865747376), (1865756768, 1865734784), (1865756793, 1865771712)], ind=[], rets=[1865756780, 1865756805], jmp=[(1865756755, 'je', 1865756783), (1865756764, 'jne', 1865756783)])
BODIES['A22'] = dict(start=0x6f353090, end=0x6f3530e7, group='arm', n=29, sha='18fb86f192fa1b264ac00d2689daa02eafb5c1db7adc867352845bb7d2543623', pad=9, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('push', 'esi'), ('mov', 'esi, ecx'), ('push', 'dword ptr [esi + 0x210]'), ('call', '0x6f350bb0'), ('test', 'eax, eax'), ('je', '0x6f3530bf'), ('mov', 'eax, dword ptr [ebp + 8]'), ('cmp', 'dword ptr [eax + 0x10], 4'), ('jne', '0x6f3530bf'), ('mov', 'ecx, esi'), ('call', '0x6f34da80'), ('mov', 'eax, 1'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4'), ('mov', 'ecx, dword ptr [esi + 0x3c0]'), ('xor', 'eax, eax'), ('cmp', 'dword ptr [ecx + 0x62c], eax'), ('sete', 'al'), ('push', 'eax'), ('call', '0x6f3b4fe0'), ('mov', 'ecx, esi'), ('call', '0x6f3573b0'), ('mov', 'eax, 1'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865756828, 1865747376), (1865756848, 1865734784), (1865756881, 1866158048), (1865756888, 1865774000)], ind=[], rets=[1865756860, 1865756900], jmp=[(1865756835, 'je', 1865756863), (1865756844, 'jne', 1865756863)])
BODIES['A23'] = dict(start=0x6f352d30, end=0x6f352d6d, group='arm', n=23, sha='8b348248e4c3dad9942a3e8f4137fe2f1541adc686e75250be318f5555666d8a', pad=3, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('push', 'esi'), ('mov', 'esi, ecx'), ('push', 'dword ptr [esi + 0x210]'), ('call', '0x6f350bb0'), ('test', 'eax, eax'), ('je', '0x6f352d5f'), ('mov', 'eax, dword ptr [ebp + 8]'), ('cmp', 'dword ptr [eax + 0x10], 4'), ('jne', '0x6f352d5f'), ('mov', 'ecx, esi'), ('call', '0x6f34da80'), ('mov', 'eax, 1'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4'), ('push', '1'), ('mov', 'ecx, esi'), ('call', '0x6f352d70'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865755964, 1865747376), (1865755984, 1865734784), (1865756003, 1865756016)], ind=[], rets=[1865755996, 1865756010], jmp=[(1865755971, 'je', 1865755999), (1865755980, 'jne', 1865755999)])
BODIES['A24'] = dict(start=0x6f352fe0, end=0x6f353037, group='arm', n=29, sha='b6b78766bde11dd5328bfcd656678c6c88fdfacad6853ea7f9056894d3c608b8', pad=9, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('push', 'esi'), ('mov', 'esi, ecx'), ('push', 'dword ptr [esi + 0x210]'), ('call', '0x6f350bb0'), ('test', 'eax, eax'), ('je', '0x6f35300f'), ('mov', 'eax, dword ptr [ebp + 8]'), ('cmp', 'dword ptr [eax + 0x10], 4'), ('jne', '0x6f35300f'), ('mov', 'ecx, esi'), ('call', '0x6f34da80'), ('mov', 'eax, 1'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4'), ('mov', 'ecx, dword ptr [esi + 0x3c0]'), ('xor', 'eax, eax'), ('cmp', 'dword ptr [ecx + 0x630], eax'), ('sete', 'al'), ('push', 'eax'), ('call', '0x6f3b4b70'), ('mov', 'ecx, esi'), ('call', '0x6f356270'), ('mov', 'eax, 1'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865756652, 1865747376), (1865756672, 1865734784), (1865756705, 1866156912), (1865756712, 1865769584)], ind=[], rets=[1865756684, 1865756724], jmp=[(1865756659, 'je', 1865756687), (1865756668, 'jne', 1865756687)])
BODIES['A26'] = dict(start=0x6f352fa0, end=0x6f352fe0, group='arm', n=20, sha='267cf325fd44d6179edc222bf5b74f8fc9de0266a042dbc9b6db882ece9fcd76', pad=0, seq=[('push', 'esi'), ('push', 'edi'), ('mov', 'esi, ecx'), ('call', '0x6f34f8b0'), ('mov', 'ecx, esi'), ('mov', 'edi, eax'), ('call', '0x6f34f820'), ('mov', 'edx, dword ptr [edi]'), ('mov', 'ecx, edi'), ('mov', 'esi, eax'), ('mov', 'dword ptr [edi + 0x90], 0'), ('call', 'dword ptr [edx + 0x64]'), ('mov', 'edx, dword ptr [esi]'), ('mov', 'ecx, esi'), ('mov', 'dword ptr [esi + 0x90], 0'), ('call', 'dword ptr [edx + 0x64]'), ('pop', 'edi'), ('mov', 'eax, 1'), ('pop', 'esi'), ('ret', '4')], e8=[(1865756580, 1865742512), (1865756589, 1865742368)], ind=[(1865756610, 'dword ptr [edx + 0x64]'), (1865756627, 'dword ptr [edx + 0x64]')], rets=[1865756637], jmp=[])
BODIES['A27'] = dict(start=0x6f351ec0, end=0x6f351efb, group='arm', n=22, sha='af3fb80949e68146095e10530a8a011775bfb9c957195d1d18ad47ad22caea5d', pad=5, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('push', 'esi'), ('mov', 'esi, ecx'), ('push', 'dword ptr [esi + 0x210]'), ('call', '0x6f350bb0'), ('test', 'eax, eax'), ('je', '0x6f351eef'), ('mov', 'eax, dword ptr [ebp + 8]'), ('cmp', 'dword ptr [eax + 0x10], 4'), ('jne', '0x6f351eef'), ('mov', 'ecx, esi'), ('call', '0x6f34da80'), ('mov', 'eax, 1'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4'), ('mov', 'ecx, esi'), ('call', '0x6f351f00'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865752268, 1865747376), (1865752288, 1865734784), (1865752305, 1865752320)], ind=[], rets=[1865752300, 1865752312], jmp=[(1865752275, 'je', 1865752303), (1865752284, 'jne', 1865752303)])
BODIES['A29'] = dict(start=0x6f353490, end=0x6f353501, group='arm', n=27, sha='1c8e1f17d200b61b54c1c30afef1078193549920fdf20d94131fb933117d80bb', pad=15, seq=[('push', 'esi'), ('mov', 'esi, ecx'), ('mov', 'eax, dword ptr [esi + 0x374]'), ('cmp', 'dword ptr [eax + 0x15c], 1'), ('jne', '0x6f3534ce'), ('mov', 'ecx, dword ptr [esi + 0x428]'), ('mov', 'eax, dword ptr [ecx]'), ('mov', 'dword ptr [ecx + 0x90], 0'), ('call', 'dword ptr [eax + 0x64]'), ('mov', 'ecx, dword ptr [esi + 0x424]'), ('mov', 'eax, dword ptr [ecx]'), ('call', 'dword ptr [eax + 0xd0]'), ('mov', 'eax, 1'), ('pop', 'esi'), ('ret', '4'), ('push', '0'), ('call', '0x6f354fc0'), ('mov', 'ecx, dword ptr [esi + 0x428]'), ('mov', 'eax, dword ptr [ecx]'), ('mov', 'dword ptr [ecx + 0x90], 1'), ('call', 'dword ptr [eax + 0x68]'), ('mov', 'ecx, dword ptr [esi + 0x424]'), ('mov', 'eax, dword ptr [ecx]'), ('call', 'dword ptr [eax + 0xd4]'), ('mov', 'eax, 1'), ('pop', 'esi'), ('ret', '4')], e8=[(1865757904, 1865764800)], ind=[(1865757876, 'dword ptr [eax + 0x64]'), (1865757887, 'dword ptr [eax + 0xd0]'), (1865757927, 'dword ptr [eax + 0x68]'), (1865757938, 'dword ptr [eax + 0xd4]')], rets=[1865757899, 1865757950], jmp=[(1865757856, 'jne', 1865757902)])
BODIES['A31'] = dict(start=0x6f351290, end=0x6f3512cf, group='arm', n=23, sha='4713f5050fd6ea0afa5a8604a9df1fc10e850300a9a45f99293eb55d1ffca3b4', pad=1, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('push', 'esi'), ('mov', 'esi, ecx'), ('cmp', 'dword ptr [esi + 0x1ac], 0'), ('jne', '0x6f3512a6'), ('xor', 'eax, eax'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4'), ('push', 'dword ptr [esi + 0x210]'), ('call', '0x6f350bb0'), ('test', 'eax, eax'), ('je', '0x6f3512c5'), ('mov', 'eax, dword ptr [ebp + 8]'), ('cmp', 'dword ptr [eax + 0x10], 4'), ('jne', '0x6f3512c5'), ('mov', 'ecx, esi'), ('call', '0x6f34da80'), ('mov', 'eax, 1'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865749164, 1865747376), (1865749184, 1865734784)], ind=[], rets=[1865749155, 1865749196], jmp=[(1865749149, 'jne', 1865749158), (1865749171, 'je', 1865749189), (1865749180, 'jne', 1865749189)])
BODIES['A32'] = dict(start=0x6f353450, end=0x6f35348f, group='arm', n=23, sha='e2a64ac8f3eee694d2b3ba0eaea2d1b11be69aa6eb80049a3b086a4df645c334', pad=1, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('push', 'esi'), ('mov', 'esi, ecx'), ('cmp', 'dword ptr [esi + 0x1ac], 0'), ('jne', '0x6f353466'), ('xor', 'eax, eax'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4'), ('push', 'dword ptr [esi + 0x210]'), ('call', '0x6f350bb0'), ('test', 'eax, eax'), ('je', '0x6f353485'), ('mov', 'eax, dword ptr [ebp + 8]'), ('cmp', 'dword ptr [eax + 0x10], 4'), ('jne', '0x6f353485'), ('mov', 'ecx, esi'), ('call', '0x6f34da80'), ('mov', 'eax, 1'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865757804, 1865747376), (1865757824, 1865734784)], ind=[], rets=[1865757795, 1865757836], jmp=[(1865757789, 'jne', 1865757798), (1865757811, 'je', 1865757829), (1865757820, 'jne', 1865757829)])
BODIES['K_399630'] = dict(start=0x6f399630, end=0x6f39963b, group='callee', n=2, sha='6e1b13e483cce7b6ae99aa3cb9a8332991f3bb356af2937d722de95468596824', pad=5, seq=[('mov', 'ecx, dword ptr [ecx + 0x1e0]'), ('jmp', '0x6f0aedf0')], e8=[], ind=[], rets=[], jmp=[(1866044982, 'jmp', 1862987248)])
BODIES['K_0aedf0'] = dict(start=0x6f0aedf0, end=0x6f0aedf7, group='callee', n=2, sha='90cab353dad15ba5653b1b22448c57ab8ef08a339436587802efecbfc9a1170d', pad=9, seq=[('mov', 'eax, dword ptr [ecx + 0x1e4]'), ('ret', '')], e8=[], ind=[], rets=[1862987254], jmp=[])
BODIES['K_399430'] = dict(start=0x6f399430, end=0x6f399437, group='callee', n=2, sha='7d56de4f8316f6f0da7a99ceb06e117cb0b8209bf050f3b748f84b62b0dcfa24', pad=9, seq=[('mov', 'eax, dword ptr [ecx + 0x1e8]'), ('ret', '')], e8=[], ind=[], rets=[1866044470], jmp=[])
BODIES['K_349820'] = dict(start=0x6f349820, end=0x6f34983e, group='callee', n=12, sha='42b029fc94d4e46da962e1bf099797bb0d968800032ad679c7cb99242d3c4227', pad=2, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('push', 'ecx'), ('push', 'dword ptr [ebp + 8]'), ('mov', 'byte ptr [ebp - 4], cl'), ('lea', 'ecx, [ebp - 4]'), ('push', 'edx'), ('mov', 'edx, 1'), ('call', '0x6f349840'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865717811, 1865717824)], ind=[], rets=[1865717819], jmp=[])
BODIES['K_349840'] = dict(start=0x6f349840, end=0x6f3499ce, group='callee', n=91, sha='ceca1154c18150bd08d86a14275646eb0e8d748687e9dfcafc7bcc4e668b5172', pad=2, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('push', '-1'), ('push', '0x6f8d904c'), ('mov', 'eax, dword ptr fs:[0]'), ('push', 'eax'), ('sub', 'esp, 0x5d4'), ('mov', 'eax, dword ptr [0x6fb6a774]'), ('xor', 'eax, ebp'), ('mov', 'dword ptr [ebp - 0x10], eax'), ('push', 'ebx'), ('push', 'esi'), ('push', 'edi'), ('push', 'eax'), ('lea', 'eax, [ebp - 0xc]'), ('mov', 'dword ptr fs:[0], eax'), ('mov', 'edi, edx'), ('mov', 'ebx, ecx'), ('mov', 'esi, dword ptr [ebp + 8]'), ('mov', 'dword ptr [ebp - 0x5d8], 0'), ('mov', 'dword ptr [ebp - 0x5d4], 0'), ('mov', 'dword ptr [ebp - 0x5d0], 0'), ('mov', 'dword ptr [ebp - 0x5cc], 0'), ('mov', 'dword ptr [ebp - 0x5c8], 0xffffffff'), ('lea', 'eax, [ebp - 0x5d0]'), ('mov', 'dword ptr [ebp - 4], 0'), ('push', 'eax'), ('lea', 'eax, [ebp - 0x5d4]'), ('mov', 'dword ptr [ebp - 0x5dc], 0x6f973210'), ('push', 'eax'), ('lea', 'eax, [ebp - 0x5d8]'), ('push', 'eax'), ('lea', 'ecx, [ebp - 0x5dc]'), ('call', 'dword ptr [0x6f973210]'), ('lea', 'ecx, [ebp - 0x5dc]'), ('mov', 'dword ptr [ebp - 4], 1'), ('mov', 'dword ptr [ebp - 0x5dc], 0x6f975438'), ('call', '0x6f840920'), ('mov', 'al, byte ptr [esi + 0x14]'), ('lea', 'ecx, [ebp - 0x5dc]'), ('mov', 'byte ptr [ebp - 0x5e0], al'), ('push', 'dword ptr [ebp - 0x5e0]'), ('mov', 'dword ptr [ebp - 4], 2'), ('call', '0x6f04dfa0'), ('mov', 'edx, esi'), ('lea', 'ecx, [ebp - 0x5dc]'), ('call', '0x6f314e10'), ('push', 'dword ptr [ebp + 0xc]'), ('lea', 'eax, [ebp - 0x5dc]'), ('mov', 'edx, edi'), ('push', 'eax'), ('mov', 'ecx, ebx'), ('call', '0x6f30f2f0'), ('mov', 'dword ptr [ebp - 0x5dc], 0x6f973210'), ('mov', 'eax, dword ptr [ebp - 0x5d0]'), ('mov', 'dword ptr [ebp - 4], 3'), ('cmp', 'eax, -1'), ('je', '0x6f349979'), ('lea', 'eax, [ebp - 0x5d0]'), ('push', 'eax'), ('lea', 'eax, [ebp - 0x5d4]'), ('push', 'eax'), ('lea', 'eax, [ebp - 0x5d8]'), ('push', 'eax'), ('lea', 'ecx, [ebp - 0x5dc]'), ('call', 'dword ptr [0x6f973214]'), ('mov', 'eax, dword ptr [ebp - 0x5d0]'), ('mov', 'dword ptr [ebp - 4], 0xffffffff'), ('mov', 'dword ptr [ebp - 0x5dc], 0x6f95211c'), ('cmp', 'eax, -1'), ('je', '0x6f3499b0'), ('lea', 'eax, [ebp - 0x5d0]'), ('push', 'eax'), ('lea', 'eax, [ebp - 0x5d4]'), ('push', 'eax'), ('lea', 'eax, [ebp - 0x5d8]'), ('push', 'eax'), ('lea', 'ecx, [ebp - 0x5dc]'), ('call', 'dword ptr [0x6f952120]'), ('mov', 'ecx, dword ptr [ebp - 0xc]'), ('mov', 'dword ptr fs:[0], ecx'), ('pop', 'ecx'), ('pop', 'edi'), ('pop', 'esi'), ('pop', 'ebx'), ('mov', 'ecx, dword ptr [ebp - 0x10]'), ('xor', 'ecx, ebp'), ('call', '0x6f771125'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '8')], e8=[(1865718000, 1870924064), (1865718033, 1862590368), (1865718046, 1865502224), (1865718065, 1865478896), (1865718211, 1870074149)], ind=[(1865717971, 'dword ptr [0x6f973210]'), (1865718125, 'dword ptr [0x6f973214]'), (1865718186, 'dword ptr [0x6f952120]')], rets=[1865718219], jmp=[(1865718096, 'je', 1865718137), (1865718157, 'je', 1865718192)])
BODIES['K_1c4fb0'] = dict(start=0x6f1c4fb0, end=0x6f1c4fd1, group='callee', n=13, sha='01d0c0a91bcc77c835e7dfbf288d4f85e940ebd49094b941e23ab865680a3b2f', pad=15, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('add', 'ecx, 0x38'), ('call', '0x6f039860'), ('mov', 'ecx, dword ptr [ebp + 8]'), ('mov', 'edx, 1'), ('shl', 'edx, cl'), ('and', 'eax, edx'), ('neg', 'eax'), ('sbb', 'eax, eax'), ('neg', 'eax'), ('pop', 'ebp'), ('ret', '4')], e8=[(1864126390, 1862506592)], ind=[], rets=[1864126414], jmp=[])
BODIES['K_350af0'] = dict(start=0x6f350af0, end=0x6f350b30, group='callee', n=24, sha='81885c5c56893110a2584625acca1047f99a65752232a4ea8610273c815e89b0', pad=0, seq=[('mov', 'ecx, dword ptr [0x6fbe4238]'), ('push', 'esi'), ('test', 'ecx, ecx'), ('je', '0x6f350b2c'), ('movzx', 'eax, word ptr [ecx + 0x28]'), ('push', 'eax'), ('call', '0x6f1c3330'), ('mov', 'esi, eax'), ('test', 'esi, esi'), ('je', '0x6f350b2c'), ('lea', 'ecx, [esi + 0xf0]'), ('call', '0x6f039860'), ('test', 'eax, eax'), ('je', '0x6f350b2c'), ('mov', 'ecx, esi'), ('call', '0x6f249330'), ('test', 'eax, eax'), ('jne', '0x6f350b2c'), ('mov', 'eax, 1'), ('pop', 'esi'), ('ret', ''), ('xor', 'eax, eax'), ('pop', 'esi'), ('ret', '')], e8=[(1865747200, 1864119088), (1865747217, 1862506592), (1865747228, 1864667952)], ind=[], rets=[1865747243, 1865747247], jmp=[(1865747193, 'je', 1865747244), (1865747209, 'je', 1865747244), (1865747224, 'je', 1865747244), (1865747235, 'jne', 1865747244)])
BODIES['K_179c60'] = dict(start=0x6f179c60, end=0x6f179c65, group='callee', n=1, sha='6046aa8aa2760a8e51784ee025c322b8c5ec1761b154f5762b41bdba2bf27e0c', pad=11, seq=[('jmp', '0x6f179230')], e8=[], ind=[], rets=[], jmp=[(1863818336, 'jmp', 1863815728)])
BODIES['K_34dfa0'] = dict(start=0x6f34dfa0, end=0x6f34e003, group='callee', n=32, sha='4278260602bcf36f71630b06bf442b4eca34a05f2459d3daa86c6a2986526c50', pad=13, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('sub', 'esp, 0x104'), ('mov', 'eax, dword ptr [0x6fb6a774]'), ('xor', 'eax, ebp'), ('mov', 'dword ptr [ebp - 4], eax'), ('push', 'esi'), ('mov', 'esi, dword ptr [ebp + 8]'), ('call', '0x6f30e2d0'), ('cmp', 'eax, 0x424e4554'), ('jne', '0x6f34dff2'), ('test', 'esi, esi'), ('je', '0x6f34dff2'), ('cmp', 'byte ptr [esi], 0'), ('je', '0x6f34dff2'), ('push', '0x100'), ('push', 'esi'), ('lea', 'eax, [ebp - 0x104]'), ('push', 'eax'), ('call', '0x6f120634'), ('push', '0'), ('call', '0x6f30d990'), ('lea', 'edx, [ebp - 0x104]'), ('mov', 'ecx, eax'), ('call', '0x6f790560'), ('mov', 'ecx, dword ptr [ebp - 4]'), ('xor', 'ecx, ebp'), ('pop', 'esi'), ('call', '0x6f771125'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865736119, 1865474768), (1865736153, 1863452212), (1865736160, 1865472400), (1865736173, 1870202208), (1865736184, 1870074149)], ind=[], rets=[1865736192], jmp=[(1865736129, 'jne', 1865736178), (1865736133, 'je', 1865736178), (1865736138, 'je', 1865736178)])
BODIES['K_30d990'] = dict(start=0x6f30d990, end=0x6f30d9ba, group='callee', n=12, sha='e631ee016c757088a2efffdbd1aa9ea0e4be9fb574ba3615fd9ed886bf55c5f7', pad=6, seq=[('mov', 'ecx, 0xd'), ('call', '0x6f04efb0'), ('mov', 'eax, dword ptr [eax + 0x10]'), ('mov', 'eax, dword ptr [eax + 8]'), ('test', 'eax, eax'), ('je', '0x6f30d9b7'), ('cmp', 'dword ptr [eax + 0x2288], 0x424e4554'), ('jne', '0x6f30d9b7'), ('mov', 'eax, dword ptr [eax + 0x228c]'), ('ret', ''), ('xor', 'eax, eax'), ('ret', '')], e8=[(1865472405, 1862594480)], ind=[], rets=[1865472438, 1865472441], jmp=[(1865472418, 'je', 1865472439), (1865472430, 'jne', 1865472439)])
BODIES['K_350c20'] = dict(start=0x6f350c20, end=0x6f350c44, group='callee', n=13, sha='dd429f2cb5b03af345979d1d0672ada05241eaa17daf5967a15b1f72c813cbda', pad=12, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('mov', 'eax, dword ptr [ebp + 8]'), ('cmp', 'eax, 0xc'), ('jae', '0x6f350c3e'), ('test', 'byte ptr [ecx + eax*4 + 0x1e0], 1'), ('je', '0x6f350c3e'), ('mov', 'eax, 1'), ('pop', 'ebp'), ('ret', '4'), ('xor', 'eax, eax'), ('pop', 'ebp'), ('ret', '4')], e8=[], ind=[], rets=[1865747515, 1865747521], jmp=[(1865747497, 'jae', 1865747518), (1865747507, 'je', 1865747518)])
BODIES['K_350ac0'] = dict(start=0x6f350ac0, end=0x6f350ae6, group='callee', n=12, sha='93ab2159173368161bd7b6d5d20d1f32dc54dcb0c37dbf0577e4c9fe440771fe', pad=10, seq=[('mov', 'ecx, dword ptr [0x6fbe4238]'), ('test', 'ecx, ecx'), ('je', '0x6f350ae3'), ('movzx', 'eax, word ptr [ecx + 0x28]'), ('push', 'eax'), ('call', '0x6f1c3330'), ('test', 'eax, eax'), ('je', '0x6f350ae3'), ('lea', 'ecx, [eax + 0xf0]'), ('jmp', '0x6f039860'), ('xor', 'eax, eax'), ('ret', '')], e8=[(1865747151, 1864119088)], ind=[], rets=[1865747173], jmp=[(1865747144, 'je', 1865747171), (1865747158, 'je', 1865747171), (1865747166, 'jmp', 1862506592)])
BODIES['K_302060'] = dict(start=0x6f302060, end=0x6f3020ac, group='callee', n=18, sha='26b8bcd7bec520dbbcb31074af156fbdbc76e2b9018318aa953ff4a63cf542f2', pad=4, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('mov', 'dl, byte ptr [ebp + 8]'), ('movzx', 'eax, dl'), ('and', 'eax, 0xffff'), ('mov', 'dword ptr [ecx + 4], 0'), ('or', 'eax, 0xb0000'), ('mov', 'dword ptr [ecx + 0xc], 0'), ('mov', 'dword ptr [ecx + 8], eax'), ('mov', 'eax, ecx'), ('mov', 'dword ptr [ecx + 0x10], 2'), ('mov', 'byte ptr [ecx + 0x14], dl'), ('mov', 'byte ptr [ecx + 0x15], 0'), ('mov', 'dword ptr [ecx], 0x6f986fa4'), ('mov', 'byte ptr [ecx + 0x18], 0'), ('mov', 'dword ptr [ecx + 0x98], 0'), ('pop', 'ebp'), ('ret', '4')], e8=[], ind=[], rets=[1865425065], jmp=[])
BODIES['K_30db40'] = dict(start=0x6f30db40, end=0x6f30db6a, group='callee', n=15, sha='fa675e1f97206b146d36c3b34a9e9c2985dad29f77850941d3fb9bafde2c59ce', pad=6, seq=[('push', 'esi'), ('mov', 'esi, ecx'), ('mov', 'ecx, 0xd'), ('call', '0x6f04efb0'), ('mov', 'eax, dword ptr [eax + 0x10]'), ('mov', 'edx, dword ptr [eax + 8]'), ('test', 'edx, edx'), ('je', '0x6f30db66'), ('imul', 'eax, esi, 0x304'), ('pop', 'esi'), ('mov', 'al, byte ptr [eax + edx + 0x2dc]'), ('ret', ''), ('or', 'al, 0xff'), ('pop', 'esi'), ('ret', '')], e8=[(1865472840, 1862594480)], ind=[], rets=[1865472869, 1865472873], jmp=[(1865472853, 'je', 1865472870)])
BODIES['K_355cf0'] = dict(start=0x6f355cf0, end=0x6f355e17, group='callee', n=86, sha='b5abdb413cbad8637d3b106e87d3e6fedba70b863bb895bdf99e6fa6b9fe3f17', pad=9, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('sub', 'esp, 0x2a8'), ('mov', 'eax, dword ptr [0x6fb6a774]'), ('xor', 'eax, ebp'), ('mov', 'dword ptr [ebp - 4], eax'), ('push', 'ebx'), ('mov', 'ebx, dword ptr [ebp + 0xc]'), ('push', 'esi'), ('mov', 'esi, ecx'), ('push', 'edi'), ('mov', 'edi, dword ptr [ebp + 8]'), ('cmp', 'dword ptr [esi + 0x1ac], 0'), ('je', '0x6f355e04'), ('cmp', 'dword ptr [esi + 0x3ec], 0'), ('je', '0x6f355e04'), ('mov', 'eax, dword ptr [ebp + 0x10]'), ('sub', 'eax, 0'), ('je', '0x6f355d66'), ('dec', 'eax'), ('je', '0x6f355d5f'), ('dec', 'eax'), ('je', '0x6f355d3d'), ('mov', 'ecx, 0x6f98d778'), ('jmp', '0x6f355d6b'), ('call', '0x6f350b30'), ('lea', 'edx, [ebp - 0x2a4]'), ('push', '0x200'), ('test', 'eax, eax'), ('je', '0x6f355d58'), ('mov', 'ecx, 0x6f98d744'), ('jmp', '0x6f355d76'), ('mov', 'ecx, 0x6f98d75c'), ('jmp', '0x6f355d76'), ('mov', 'ecx, 0x6f98d72c'), ('jmp', '0x6f355d6b'), ('mov', 'ecx, 0x6f98d718'), ('lea', 'edx, [ebp - 0x2a4]'), ('push', '0x200'), ('call', '0x6f090b00'), ('mov', 'edx, edi'), ('lea', 'ecx, [ebp - 0x2a8]'), ('call', '0x6f34f6d0'), ('push', 'ebx'), ('mov', 'edx, 1'), ('mov', 'ecx, edi'), ('call', '0x6f34f730'), ('push', 'eax'), ('mov', 'eax, dword ptr [ebp - 0x2a8]'), ('movzx', 'ecx, al'), ('push', 'ecx'), ('movzx', 'eax, ah'), ('push', 'eax'), ('movzx', 'eax, byte ptr [ebp - 0x2a6]'), ('push', 'eax'), ('movzx', 'eax, byte ptr [ebp - 0x2a5]'), ('push', 'eax'), ('lea', 'eax, [ebp - 0x2a4]'), ('push', 'eax'), ('push', '0x6f98d790'), ('lea', 'eax, [ebp - 0xa4]'), ('push', '0x9f'), ('push', 'eax'), ('call', '0x6f1205d4'), ('mov', 'ecx, dword ptr [esi + 0x3ec]'), ('lea', 'edx, [ebp - 0x2a8]'), ('movss', 'xmm0, dword ptr [ebp + 0x14]'), ('add', 'esp, 0x28'), ('mov', 'dword ptr [ebp - 0x2a8], 0xffffffff'), ('mov', 'eax, dword ptr [ecx]'), ('push', '0'), ('push', 'ecx'), ('movss', 'dword ptr [esp], xmm0'), ('push', 'edx'), ('lea', 'edx, [ebp - 0xa4]'), ('push', 'edx'), ('call', 'dword ptr [eax + 0x6c]'), ('mov', 'ecx, dword ptr [ebp - 4]'), ('pop', 'edi'), ('pop', 'esi'), ('xor', 'ecx, ebp'), ('pop', 'ebx'), ('call', '0x6f771125'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '0x10')], e8=[(1865768253, 1865747248), (1865768310, 1862863616), (1865768323, 1865742032), (1865768336, 1865742128), (1865768396, 1863452116), (1865768460, 1870074149)], ind=[(1865768449, 'dword ptr [eax + 0x6c]')], rets=[1865768468], jmp=[(1865768213, 'je', 1865768452), (1865768226, 'je', 1865768452), (1865768238, 'je', 1865768294), (1865768241, 'je', 1865768287), (1865768244, 'je', 1865768253), (1865768251, 'jmp', 1865768299), (1865768271, 'je', 1865768280), (1865768278, 'jmp', 1865768310), (1865768285, 'jmp', 1865768310), (1865768292, 'jmp', 1865768299)])
BODIES['K_241ea0'] = dict(start=0x6f241ea0, end=0x6f241f39, group='callee', n=50, sha='5a306906f18a62be7742797f1384c546dced808f7a364d71ef7b7a37b7b28b47', pad=7, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('push', '-1'), ('push', '0x6f8c69f8'), ('mov', 'eax, dword ptr fs:[0]'), ('push', 'eax'), ('sub', 'esp, 0x20'), ('push', 'esi'), ('mov', 'eax, dword ptr [0x6fb6a774]'), ('xor', 'eax, ebp'), ('push', 'eax'), ('lea', 'eax, [ebp - 0xc]'), ('mov', 'dword ptr fs:[0], eax'), ('mov', 'esi, ecx'), ('push', '0x80210'), ('call', '0x6f0566d0'), ('test', 'eax, eax'), ('je', '0x6f241f27'), ('lea', 'ecx, [ebp - 0x2c]'), ('call', '0x6f237d20'), ('push', 'esi'), ('lea', 'ecx, [ebp - 0x2c]'), ('mov', 'dword ptr [ebp - 4], 0'), ('call', '0x6f24d050'), ('push', 'dword ptr [ebp + 8]'), ('lea', 'ecx, [ebp - 0x18]'), ('call', '0x6f051310'), ('mov', 'eax, dword ptr [esi]'), ('lea', 'ecx, [ebp - 0x2c]'), ('push', 'ecx'), ('mov', 'ecx, esi'), ('call', 'dword ptr [eax + 0x10]'), ('lea', 'ecx, [ebp - 0x18]'), ('mov', 'dword ptr [ebp - 4], 2'), ('call', '0x6f050a40'), ('mov', 'ecx, dword ptr [ebp - 0x1c]'), ('mov', 'byte ptr [ebp - 4], 1'), ('test', 'ecx, ecx'), ('je', '0x6f241f27'), ('dec', 'dword ptr [ecx + 4]'), ('jne', '0x6f241f27'), ('mov', 'eax, dword ptr [ecx]'), ('call', 'dword ptr [eax]'), ('mov', 'ecx, dword ptr [ebp - 0xc]'), ('mov', 'dword ptr fs:[0], ecx'), ('pop', 'ecx'), ('pop', 'esi'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '4')], e8=[(1864638157, 1862624976), (1864638169, 1864596768), (1864638185, 1864683600), (1864638196, 1862603536), (1864638222, 1862601280)], ind=[(1864638209, 'dword ptr [eax + 0x10]'), (1864638245, 'dword ptr [eax]')], rets=[1864638262], jmp=[(1864638164, 'je', 1864638247), (1864638236, 'je', 1864638247), (1864638241, 'jne', 1864638247)])
BODIES['K_354700'] = dict(start=0x6f354700, end=0x6f3549a2, group='callee', n=202, sha='0ed8b999d1d656e875713b0a4f14c0f8f3ff0b9b44b3813ef7e38f5dab1c2335', pad=0, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('sub', 'esp, 0x14c'), ('mov', 'eax, dword ptr [0x6fb6a774]'), ('xor', 'eax, ebp'), ('mov', 'dword ptr [ebp - 4], eax'), ('push', 'ebx'), ('mov', 'ebx, dword ptr [ebp + 8]'), ('push', 'edi'), ('mov', 'edi, ecx'), ('cmp', 'byte ptr [ebx], 0x2f'), ('je', '0x6f354733'), ('pop', 'edi'), ('xor', 'eax, eax'), ('pop', 'ebx'), ('mov', 'ecx, dword ptr [ebp - 4]'), ('xor', 'ecx, ebp'), ('call', '0x6f771125'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '4'), ('push', 'esi'), ('xor', 'esi, esi'), ('lea', 'eax, [ebx + 1]'), ('lea', 'esp, [esp]'), ('push', 'dword ptr [esi*8 + 0x6f98b484]'), ('push', 'dword ptr [esi*8 + 0x6f98b480]'), ('push', 'eax'), ('call', '0x6f12070c'), ('test', 'eax, eax'), ('je', '0x6f354776'), ('inc', 'esi'), ('lea', 'eax, [ebx + 1]'), ('cmp', 'esi, 8'), ('jl', '0x6f354740'), ('pop', 'esi'), ('pop', 'edi'), ('xor', 'eax, eax'), ('pop', 'ebx'), ('mov', 'ecx, dword ptr [ebp - 4]'), ('xor', 'ecx, ebp'), ('call', '0x6f771125'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '4'), ('cmp', 'esi, 7'), ('ja', '0x6f354761'), ('jmp', 'dword ptr [esi*4 + 0x6f3549a4]'), ('mov', 'eax, dword ptr [0x6fbe4238]'), ('test', 'eax, eax'), ('je', '0x6f35479e'), ('mov', 'ecx, dword ptr [eax + 0x30]'), ('test', 'ecx, ecx'), ('je', '0x6f35479e'), ('add', 'ecx, 4'), ('call', '0x6f0516f0'), ('test', 'eax, eax'), ('jne', '0x6f3547a3'), ('mov', 'eax, 0x6f98d968'), ('mov', 'edx, dword ptr [edi + 0x3ec]'), ('mov', 'ecx, eax'), ('push', '0'), ('call', '0x6f3582a0'), ('pop', 'esi'), ('pop', 'edi'), ('mov', 'eax, 1'), ('pop', 'ebx'), ('mov', 'ecx, dword ptr [ebp - 4]'), ('xor', 'ecx, ebp'), ('call', '0x6f771125'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '4'), ('lea', 'ecx, [ebx + 1]'), ('add', 'ecx, dword ptr [esi*8 + 0x6f98b484]'), ('call', '0x6f358350'), ('mov', 'esi, eax'), ('cmp', 'esi, 0xc'), ('je', '0x6f3548f9'), ('push', 'esi'), ('mov', 'ecx, edi'), ('call', '0x6f350c20'), ('test', 'eax, eax'), ('jne', '0x6f3548f9'), ('or', 'dword ptr [edi + esi*4 + 0x1e0], 1'), ('lea', 'edx, [ebp - 0x144]'), ('push', '0x9f'), ('mov', 'ecx, 0x6f98d97c'), ('call', '0x6f090b00'), ('mov', 'edx, 1'), ('mov', 'ecx, esi'), ('call', '0x6f34f730'), ('push', 'eax'), ('lea', 'eax, [ebp - 0x144]'), ('push', 'eax'), ('lea', 'eax, [ebp - 0xa4]'), ('push', '0x9f'), ('push', 'eax'), ('call', '0x6f1205d4'), ('mov', 'ecx, dword ptr [edi + 0x3ec]'), ('lea', 'edx, [ebp - 0x14c]'), ('add', 'esp, 0x10'), ('mov', 'dword ptr [ebp - 0x14c], 0xffffffff'), ('push', '0'), ('push', 'ecx'), ('mov', 'dword ptr [esp], 0x41200000'), ('push', 'edx'), ('lea', 'edx, [ebp - 0xa4]'), ('jmp', '0x6f3548f3'), ('lea', 'ecx, [ebx + 1]'), ('add', 'ecx, dword ptr [esi*8 + 0x6f98b484]'), ('call', '0x6f358350'), ('mov', 'esi, eax'), ('cmp', 'esi, 0xc'), ('je', '0x6f3548f9'), ('push', 'esi'), ('mov', 'ecx, edi'), ('call', '0x6f350c20'), ('test', 'eax, eax'), ('je', '0x6f3548f9'), ('and', 'dword ptr [edi + esi*4 + 0x1e0], 0xfffffffe'), ('lea', 'edx, [ebp - 0xa4]'), ('push', '0x9f'), ('mov', 'ecx, 0x6f98d994'), ('call', '0x6f090b00'), ('mov', 'edx, 1'), ('mov', 'ecx, esi'), ('call', '0x6f34f730'), ('push', 'eax'), ('lea', 'eax, [ebp - 0xa4]'), ('push', 'eax'), ('lea', 'eax, [ebp - 0x144]'), ('push', '0x9f'), ('push', 'eax'), ('call', '0x6f1205d4'), ('mov', 'ecx, dword ptr [edi + 0x3ec]'), ('lea', 'edx, [ebp - 0x148]'), ('add', 'esp, 0x10'), ('mov', 'dword ptr [ebp - 0x148], 0xffffffff'), ('push', '0'), ('push', 'ecx'), ('mov', 'dword ptr [esp], 0x41200000'), ('push', 'edx'), ('lea', 'edx, [ebp - 0x144]'), ('mov', 'eax, dword ptr [ecx]'), ('push', 'edx'), ('call', 'dword ptr [eax + 0x6c]'), ('call', '0x6f30e2d0'), ('xor', 'ecx, ecx'), ('cmp', 'eax, 0x424e4554'), ('pop', 'esi'), ('setne', 'cl'), ('pop', 'edi'), ('mov', 'eax, ecx'), ('pop', 'ebx'), ('mov', 'ecx, dword ptr [ebp - 4]'), ('xor', 'ecx, ebp'), ('call', '0x6f771125'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '4'), ('call', '0x6f35e090'), ('pop', 'esi'), ('pop', 'edi'), ('mov', 'eax, 1'), ('pop', 'ebx'), ('mov', 'ecx, dword ptr [ebp - 4]'), ('xor', 'ecx, ebp'), ('call', '0x6f771125'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '4'), ('mov', 'edx, dword ptr [edi + 0x3ec]'), ('mov', 'ecx, 0x6f98d9ac'), ('push', '0'), ('mov', 'dword ptr [edi + 0x1dc], 1'), ('call', '0x6f3582a0'), ('pop', 'esi'), ('pop', 'edi'), ('mov', 'eax, 1'), ('pop', 'ebx'), ('mov', 'ecx, dword ptr [ebp - 4]'), ('xor', 'ecx, ebp'), ('call', '0x6f771125'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '4'), ('mov', 'edx, dword ptr [edi + 0x3ec]'), ('mov', 'ecx, 0x6f98d9d0'), ('push', '0'), ('mov', 'dword ptr [edi + 0x1dc], 0'), ('call', '0x6f3582a0'), ('mov', 'ecx, dword ptr [ebp - 4]'), ('mov', 'eax, 1'), ('pop', 'esi'), ('pop', 'edi'), ('xor', 'ecx, ebp'), ('pop', 'ebx'), ('call', '0x6f771125'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865762600, 1870074149), (1865762639, 1863452428), (1865762667, 1870074149), (1865762709, 1862604528), (1865762733, 1865777824), (1865762751, 1870074149), (1865762772, 1865778000), (1865762791, 1865747488), (1865762828, 1862863616), (1865762840, 1865742128), (1865762865, 1863452116), (1865762927, 1865778000), (1865762942, 1865747488), (1865762975, 1862863616), (1865762987, 1865742128), (1865763012, 1863452116), (1865763065, 1865474768), (1865763090, 1870074149), (1865763101, 1865801872), (1865763119, 1870074149), (1865763153, 1865777824), (1865763171, 1870074149), (1865763205, 1865777824), (1865763223, 1870074149)], ind=[(1865763062, 'dword ptr [eax + 0x6c]')], rets=[1865762608, 1865762675, 1865762759, 1865763098, 1865763127, 1865763179, 1865763231], jmp=[(1865762589, 'je', 1865762611), (1865762646, 'je', 1865762678), (1865762655, 'jl', 1865762624), (1865762681, 'ja', 1865762657), (1865762697, 'je', 1865762718), (1865762704, 'je', 1865762718), (1865762716, 'jne', 1865762723), (1865762782, 'je', 1865763065), (1865762798, 'jne', 1865763065), (1865762912, 'jmp', 1865763059), (1865762937, 'je', 1865763065), (1865762949, 'je', 1865763065)])
BODIES['K_18cb00'] = dict(start=0x6f18cb00, end=0x6f18cd06, group='callee', n=162, sha='d3bb5914c053f54702fd12dd6d48767e4364657ada1d3784a27d6d90f3c5b6d2', pad=10, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('sub', 'esp, 0x10'), ('push', 'ebx'), ('mov', 'ebx, edx'), ('mov', 'dword ptr [ebp - 8], ecx'), ('mov', 'dword ptr [ebp - 0x10], ebx'), ('call', '0x6f18cde0'), ('test', 'eax, eax'), ('jne', '0x6f18cb1d'), ('pop', 'ebx'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', ''), ('push', 'esi'), ('push', 'edi'), ('call', '0x6f0ca010'), ('test', 'eax, eax'), ('jne', '0x6f18cbcc'), ('push', '8'), ('push', '-2'), ('push', '0x6fb81ca0'), ('push', '0x14'), ('call', '0x6f120628'), ('mov', 'esi, eax'), ('test', 'esi, esi'), ('je', '0x6f18cb68'), ('mov', 'dword ptr [esi], 0'), ('mov', 'edi, esi'), ('mov', 'dword ptr [esi + 4], 0'), ('mov', 'dword ptr [esi + 8], 0'), ('mov', 'dword ptr [esi + 0xc], 0'), ('mov', 'dword ptr [esi + 0x10], 3'), ('jmp', '0x6f18cb6f'), ('xor', 'esi, esi'), ('mov', 'edi, 0x6fb689dc'), ('mov', 'edx, dword ptr [edi]'), ('test', 'edx, edx'), ('je', '0x6f18cb9e'), ('mov', 'ecx, dword ptr [edi + 4]'), ('test', 'ecx, ecx'), ('jg', '0x6f18cb80'), ('not', 'ecx'), ('jmp', '0x6f18cb87'), ('mov', 'eax, edi'), ('sub', 'eax, dword ptr [edx + 4]'), ('add', 'ecx, eax'), ('mov', 'dword ptr [ecx], edx'), ('mov', 'ecx, dword ptr [edi]'), ('mov', 'eax, dword ptr [edi + 4]'), ('mov', 'dword ptr [ecx + 4], eax'), ('mov', 'dword ptr [edi], 0'), ('mov', 'dword ptr [edi + 4], 0'), ('mov', 'edx, dword ptr [0x6fb689dc]'), ('mov', 'ecx, esi'), ('mov', 'dword ptr [edi], edx'), ('push', 'ebx'), ('push', 'dword ptr [ebp - 8]'), ('mov', 'eax, dword ptr [edx + 4]'), ('mov', 'dword ptr [edi + 4], eax'), ('mov', 'dword ptr [edx + 4], esi'), ('mov', 'dword ptr [0x6fb689dc], edi'), ('call', '0x6f18ca60'), ('pop', 'edi'), ('pop', 'esi'), ('mov', 'eax, 1'), ('pop', 'ebx'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', ''), ('mov', 'ecx, eax'), ('call', '0x6f0ca1d0'), ('mov', 'esi, dword ptr [0x6fb689e0]'), ('mov', 'edi, eax'), ('mov', 'dword ptr [ebp - 4], edi'), ('test', 'esi, esi'), ('jle', '0x6f18cc68'), ('mov', 'ecx, dword ptr [0x6fb689d0]'), ('mov', 'ebx, eax'), ('mov', 'edi, edi'), ('mov', 'edi, dword ptr [esi + 8]'), ('test', 'edi, edi'), ('je', '0x6f18cc5b'), ('mov', 'edx, dword ptr [esi + 0x10]'), ('cmp', 'edx, ecx'), ('jl', '0x6f18cc5b'), ('cmp', 'dword ptr [0x6fbe3ed8], 0'), ('je', '0x6f18cc0b'), ('cmp', 'edx, ecx'), ('jne', '0x6f18cc5b'), ('movzx', 'ecx, byte ptr [edx*8 + 0x6fb68994]'), ('movzx', 'eax, byte ptr [edx*8 + 0x6fb68995]'), ('or', 'ecx, 0xffffff00'), ('movss', 'xmm0, dword ptr [edx*8 + 0x6fb68998]'), ('shl', 'ecx, 8'), ('or', 'ecx, eax'), ('movzx', 'eax, byte ptr [edx*8 + 0x6fb68996]'), ('shl', 'ecx, 8'), ('or', 'ecx, eax'), ('lea', 'eax, [ebp - 0xc]'), ('push', '0'), ('push', 'eax'), ('push', '0'), ('push', 'ecx'), ('mov', 'dword ptr [ebp - 0xc], ecx'), ('mov', 'ecx, ebx'), ('movss', 'dword ptr [esp], xmm0'), ('push', 'edi'), ('call', '0x6f0a7a80'), ('mov', 'ecx, dword ptr [0x6fb689d0]'), ('mov', 'esi, dword ptr [esi + 4]'), ('test', 'esi, esi'), ('jg', '0x6f18cbf0'), ('mov', 'ebx, dword ptr [ebp - 0x10]'), ('mov', 'edi, dword ptr [ebp - 4]'), ('mov', 'ecx, 0x6fb689d8'), ('call', '0x6f18c750'), ('mov', 'eax, dword ptr [0x6fb689d0]'), ('cmp', 'ebx, eax'), ('jl', '0x6f18ccd4'), ('cmp', 'dword ptr [0x6fbe3ed8], 0'), ('je', '0x6f18cc88'), ('cmp', 'ebx, eax'), ('jne', '0x6f18ccd4'), ('movzx', 'ecx, byte ptr [ebx*8 + 0x6fb68994]'), ('movzx', 'eax, byte ptr [ebx*8 + 0x6fb68995]'), ('or', 'ecx, 0xffffff00'), ('movss', 'xmm0, dword ptr [ebx*8 + 0x6fb68998]'), ('shl', 'ecx, 8'), ('or', 'ecx, eax'), ('movzx', 'eax, byte ptr [ebx*8 + 0x6fb68996]'), ('shl', 'ecx, 8'), ('or', 'ecx, eax'), ('lea', 'eax, [ebp - 0x10]'), ('push', '0'), ('push', 'eax'), ('push', '0'), ('push', 'ecx'), ('movss', 'dword ptr [esp], xmm0'), ('push', 'dword ptr [ebp - 8]'), ('mov', 'dword ptr [ebp - 0x10], ecx'), ('mov', 'ecx, edi'), ('call', '0x6f0a7a80'), ('pop', 'edi'), ('pop', 'esi'), ('mov', 'eax, 1'), ('pop', 'ebx'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', ''), ('mov', 'ecx, 0x6fb689d8'), ('call', '0x6f18c750'), ('call', '0x6f0ca010'), ('test', 'eax, eax'), ('je', '0x6f18cd05'), ('mov', 'ecx, eax'), ('call', '0x6f0ca1d0'), ('test', 'eax, eax'), ('je', '0x6f18cd05'), ('mov', 'ecx, eax'), ('jmp', '0x6f0a7e50'), ('ret', '')], e8=[(1863895823, 1863896544), (1863895839, 1863098384), (1863895863, 1863452200), (1863895995, 1863895648), (1863896014, 1863098832), (1863896144, 1862957696), (1863896173, 1863894864), (1863896271, 1862957696), (1863896293, 1863894864), (1863896298, 1863098384), (1863896309, 1863098832)], ind=[], rets=[1863895836, 1863896011, 1863896287, 1863896325], jmp=[(1863895830, 'jne', 1863895837), (1863895846, 'jne', 1863896012), (1863895872, 'je', 1863895912), (1863895910, 'jmp', 1863895919), (1863895923, 'je', 1863895966), (1863895930, 'jg', 1863895936), (1863895934, 'jmp', 1863895943), (1863896032, 'jle', 1863896168), (1863896053, 'je', 1863896155), (1863896060, 'jl', 1863896155), (1863896069, 'je', 1863896075), (1863896073, 'jne', 1863896155), (1863896160, 'jg', 1863896048), (1863896185, 'jl', 1863896276), (1863896194, 'je', 1863896200), (1863896198, 'jne', 1863896276), (1863896305, 'je', 1863896325), (1863896316, 'je', 1863896325), (1863896320, 'jmp', 1862958672)])
BODIES['K_350b30'] = dict(start=0x6f350b30, end=0x6f350b52, group='callee', n=12, sha='4d6fbc3e7edaadeef9cc9c351301acc102f6a3f11d1a989e96a6bab2b047625e', pad=14, seq=[('mov', 'ecx, dword ptr [0x6fbe4238]'), ('test', 'ecx, ecx'), ('je', '0x6f350b4f'), ('movzx', 'eax, word ptr [ecx + 0x28]'), ('push', 'eax'), ('call', '0x6f1c3330'), ('test', 'eax, eax'), ('je', '0x6f350b4f'), ('mov', 'ecx, eax'), ('jmp', '0x6f249330'), ('xor', 'eax, eax'), ('ret', '')], e8=[(1865747263, 1864119088)], ind=[], rets=[1865747281], jmp=[(1865747256, 'je', 1865747279), (1865747270, 'je', 1865747279), (1865747274, 'jmp', 1864667952)])
BODIES['K_0566d0'] = dict(start=0x6f0566d0, end=0x6f0566ee, group='callee', n=13, sha='41fc389c13291f87ccbb7fb343bfa899608ed04bb404fcec0246249375fe3f02', pad=2, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('mov', 'ecx, dword ptr [ecx + 8]'), ('test', 'ecx, ecx'), ('je', '0x6f0566e8'), ('push', '0'), ('push', 'dword ptr [ebp + 8]'), ('call', '0x6f056710'), ('pop', 'ebp'), ('ret', '4'), ('xor', 'eax, eax'), ('pop', 'ebp'), ('ret', '4')], e8=[(1862624991, 1862625040)], ind=[], rets=[1862624997, 1862625003], jmp=[(1862624984, 'je', 1862625000)])
BODIES['K_314e10'] = dict(start=0x6f314e10, end=0x6f314e31, group='callee', n=14, sha='0444dcc7d558fd9edd3d4f5d1962c1119cfd1ac83645c1cbd0162250cf9068b1', pad=15, seq=[('push', 'esi'), ('mov', 'esi, edx'), ('push', 'edi'), ('mov', 'edi, ecx'), ('push', 'dword ptr [esi + 0x98]'), ('call', '0x6f04e1d0'), ('lea', 'eax, [esi + 0x18]'), ('mov', 'ecx, edi'), ('push', 'eax'), ('call', '0x6f04ea50'), ('mov', 'eax, edi'), ('pop', 'edi'), ('pop', 'esi'), ('ret', '')], e8=[(1865502236, 1862590928), (1865502247, 1862593104)], ind=[], rets=[1865502256], jmp=[])
BODIES['K_3582a0'] = dict(start=0x6f3582a0, end=0x6f35834b, group='callee', n=56, sha='717c5fc5243c77822a37f09c0ab4ef52342b45dc315d3d553d23d7d0a94dc121', pad=5, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('sub', 'esp, 0xa8'), ('mov', 'eax, dword ptr [0x6fb6a774]'), ('xor', 'eax, ebp'), ('mov', 'dword ptr [ebp - 4], eax'), ('mov', 'eax, dword ptr [ebp + 8]'), ('push', 'esi'), ('mov', 'esi, edx'), ('test', 'esi, esi'), ('je', '0x6f35833a'), ('test', 'eax, eax'), ('jne', '0x6f3582cd'), ('mov', 'dword ptr [ebp - 0xa8], 0xffffffff'), ('jmp', '0x6f3582d5'), ('mov', 'eax, dword ptr [eax]'), ('mov', 'dword ptr [ebp - 0xa8], eax'), ('push', 'ecx'), ('lea', 'eax, [ebp - 0xa8]'), ('mov', 'eax, dword ptr [eax]'), ('movzx', 'ecx, al'), ('push', 'ecx'), ('mov', 'ecx, eax'), ('shr', 'ecx, 8'), ('movzx', 'ecx, cl'), ('push', 'ecx'), ('mov', 'ecx, eax'), ('shr', 'eax, 0x18'), ('shr', 'ecx, 0x10'), ('movzx', 'ecx, cl'), ('push', 'ecx'), ('push', 'eax'), ('push', '0x6f98c950'), ('lea', 'eax, [ebp - 0xa4]'), ('push', '0x9f'), ('push', 'eax'), ('call', '0x6f1205d4'), ('mov', 'eax, dword ptr [esi]'), ('add', 'esp, 0x20'), ('mov', 'dword ptr [ebp - 0xa8], 0xffffffff'), ('push', '0'), ('push', 'ecx'), ('mov', 'dword ptr [esp], 0x41200000'), ('lea', 'ecx, [ebp - 0xa8]'), ('push', 'ecx'), ('lea', 'ecx, [ebp - 0xa4]'), ('push', 'ecx'), ('mov', 'ecx, esi'), ('call', 'dword ptr [eax + 0x6c]'), ('mov', 'ecx, dword ptr [ebp - 4]'), ('xor', 'ecx, ebp'), ('pop', 'esi'), ('call', '0x6f771125'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865777929, 1863452116), (1865777984, 1870074149)], ind=[(1865777975, 'dword ptr [eax + 0x6c]')], rets=[1865777992], jmp=[(1865777851, 'je', 1865777978), (1865777855, 'jne', 1865777869), (1865777867, 'jmp', 1865777877)])
BODIES['K_34f730'] = dict(start=0x6f34f730, end=0x6f34f75a, group='callee', n=18, sha='07508a3484dc122b93ca3d59b75e005fc71666ae0b01e28c7b5e2dd57998660f', pad=6, seq=[('mov', 'eax, ecx'), ('mov', 'ecx, dword ptr [0x6fbe4238]'), ('push', 'esi'), ('mov', 'esi, edx'), ('test', 'ecx, ecx'), ('je', '0x6f34f753'), ('push', 'eax'), ('call', '0x6f1c3330'), ('test', 'eax, eax'), ('je', '0x6f34f753'), ('push', 'esi'), ('mov', 'ecx, eax'), ('call', '0x6f24a890'), ('pop', 'esi'), ('ret', ''), ('mov', 'eax, 0x6f950d90'), ('pop', 'esi'), ('ret', '')], e8=[(1865742144, 1864119088), (1865742156, 1864673424)], ind=[], rets=[1865742162, 1865742169], jmp=[(1865742141, 'je', 1865742163), (1865742151, 'je', 1865742163)])
BODIES['K_34f6d0'] = dict(start=0x6f34f6d0, end=0x6f34f72e, group='callee', n=41, sha='66e0ef335c783b175856bc4c00ba40c824c5b9f9f916d61d6e03f15451097a2b', pad=2, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('push', 'ecx'), ('push', 'esi'), ('mov', 'esi, ecx'), ('mov', 'ecx, dword ptr [0x6fbe4238]'), ('push', 'edi'), ('mov', 'edi, edx'), ('test', 'ecx, ecx'), ('je', '0x6f34f713'), ('push', 'edi'), ('call', '0x6f1c3330'), ('test', 'eax, eax'), ('je', '0x6f34f713'), ('lea', 'ecx, [eax + 0xf0]'), ('call', '0x6f039860'), ('test', 'eax, eax'), ('je', '0x6f34f713'), ('lea', 'eax, [ebp - 4]'), ('mov', 'dword ptr [ebp - 4], 0xffffffff'), ('mov', 'eax, dword ptr [eax]'), ('mov', 'dword ptr [esi], eax'), ('mov', 'eax, esi'), ('pop', 'edi'), ('pop', 'esi'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', ''), ('mov', 'ecx, edi'), ('call', '0x6f3266b0'), ('pop', 'edi'), ('mov', 'eax, dword ptr [eax]'), ('mov', 'dword ptr [ebp - 4], eax'), ('lea', 'eax, [ebp - 4]'), ('mov', 'eax, dword ptr [eax]'), ('mov', 'dword ptr [esi], eax'), ('mov', 'eax, esi'), ('pop', 'esi'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '')], e8=[(1865742053, 1864119088), (1865742068, 1862506592), (1865742101, 1865574064)], ind=[], rets=[1865742098, 1865742125], jmp=[(1865742050, 'je', 1865742099), (1865742060, 'je', 1865742099), (1865742075, 'je', 1865742099)])
BODIES['K_358350'] = dict(start=0x6f358350, end=0x6f358406, group='callee', n=59, sha='a5f0369a9220084cab79bac9f07287f16ef96a23c4be266b3b7a04f4c7632a7e', pad=10, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('sub', 'esp, 0xa8'), ('mov', 'eax, dword ptr [0x6fb6a774]'), ('xor', 'eax, ebp'), ('mov', 'dword ptr [ebp - 4], eax'), ('push', 'esi'), ('push', '0'), ('push', '0x6f98d964'), ('push', '0x9f'), ('lea', 'eax, [ebp - 0xa4]'), ('mov', 'byte ptr [ebp - 0xa4], 0'), ('push', 'eax'), ('lea', 'eax, [ebp - 0xa8]'), ('mov', 'esi, ecx'), ('push', 'eax'), ('mov', 'dword ptr [ebp - 0xa8], esi'), ('call', '0x6f12068e'), ('cmp', 'dword ptr [ebp - 0xa8], esi'), ('je', '0x6f3583e1'), ('cmp', 'byte ptr [ebp - 0xa4], 0'), ('je', '0x6f3583e1'), ('xor', 'esi, esi'), ('jmp', '0x6f3583b0'), ('lea', 'esp, [esp]'), ('mov', 'edi, edi'), ('mov', 'edx, 1'), ('mov', 'ecx, esi'), ('call', '0x6f34f730'), ('test', 'eax, eax'), ('je', '0x6f3583db'), ('cmp', 'byte ptr [eax], 0'), ('je', '0x6f3583db'), ('push', '0x7fffffff'), ('push', 'eax'), ('lea', 'eax, [ebp - 0xa4]'), ('push', 'eax'), ('call', '0x6f120682'), ('test', 'eax, eax'), ('je', '0x6f3583f5'), ('inc', 'esi'), ('cmp', 'esi, 0xc'), ('jb', '0x6f3583b0'), ('mov', 'eax, 0xc'), ('pop', 'esi'), ('mov', 'ecx, dword ptr [ebp - 4]'), ('xor', 'ecx, ebp'), ('call', '0x6f771125'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', ''), ('mov', 'ecx, dword ptr [ebp - 4]'), ('mov', 'eax, esi'), ('xor', 'ecx, ebp'), ('pop', 'esi'), ('call', '0x6f771125'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '')], e8=[(1865778061, 1863452302), (1865778103, 1865742128), (1865778130, 1863452290), (1865778156, 1870074149), (1865778173, 1870074149)], ind=[], rets=[1865778164, 1865778181], jmp=[(1865778072, 'je', 1865778145), (1865778081, 'je', 1865778145), (1865778085, 'jmp', 1865778096), (1865778110, 'je', 1865778139), (1865778115, 'je', 1865778139), (1865778137, 'je', 1865778165), (1865778143, 'jb', 1865778096)])
BODIES['K_3926b0'] = dict(start=0x6f3926b0, end=0x6f392735, group='callee', n=48, sha='2bf5943d515a115970f3b2bb5cde924281133e7956aec6441ecc6e1149476f4a', pad=11, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('mov', 'ecx, dword ptr [ecx + 0x20]'), ('pop', 'ebp'), ('jmp', '0x6f3926c0'), ('int3', ''), ('int3', ''), ('int3', ''), ('int3', ''), ('push', 'ebp'), ('mov', 'ebp, esp'), ('sub', 'esp, 8'), ('mov', 'edx, 0x6f989524'), ('cmp', 'dword ptr [ebp + 8], 0'), ('push', 'esi'), ('mov', 'esi, ecx'), ('push', '0'), ('je', '0x6f3926e8'), ('push', '0x6f989534'), ('lea', 'ecx, [ebp + 8]'), ('call', '0x6f02a260'), ('lea', 'eax, [ebp + 8]'), ('jmp', '0x6f3926f8'), ('push', '0x6f989550'), ('lea', 'ecx, [ebp - 4]'), ('call', '0x6f02a260'), ('lea', 'eax, [ebp - 4]'), ('mov', 'ecx, dword ptr [esi + 0x580]'), ('mov', 'eax, dword ptr [eax]'), ('mov', 'dword ptr [ebp - 8], eax'), ('test', 'ecx, ecx'), ('je', '0x6f392710'), ('lea', 'eax, [ebp - 8]'), ('push', 'eax'), ('call', '0x6f3afde0'), ('cmp', 'dword ptr [ebp + 0xc], 0'), ('je', '0x6f39272e'), ('push', '0'), ('push', 'esi'), ('push', '0xb'), ('push', 'ecx'), ('lea', 'ecx, [esi + 0x584]'), ('mov', 'dword ptr [esp], 0x3e19999a'), ('call', '0x6f7c0480'), ('pop', 'esi'), ('mov', 'esp, ebp'), ('pop', 'ebp'), ('ret', '8')], e8=[(1866016478, 1862443616), (1866016496, 1862443616), (1866016523, 1866137056), (1866016553, 1870398592)], ind=[], rets=[1866016562], jmp=[(1866016439, 'jmp', 1866016448), (1866016468, 'je', 1866016488), (1866016486, 'jmp', 1866016504), (1866016517, 'je', 1866016528), (1866016532, 'je', 1866016558)])
BODIES['K_355620'] = dict(start=0x6f355620, end=0x6f355634, group='callee', n=7, sha='bcea69c674fd1aad9cbacad7f1ddefd27c5229b1be82fa1a859f541d8873552d', pad=12, seq=[('mov', 'eax, dword ptr [ecx + 0x3c8]'), ('test', 'eax, eax'), ('je', '0x6f355631'), ('mov', 'eax, dword ptr [eax + 0x15c]'), ('ret', ''), ('xor', 'eax, eax'), ('ret', '')], e8=[], ind=[], rets=[1865766448, 1865766451], jmp=[(1865766440, 'je', 1865766449)])
BODIES['K_350bb0'] = dict(start=0x6f350bb0, end=0x6f350bc5, group='callee', n=8, sha='566286843ad1ee1ece20bf627004ad4a5a8a234bb9c242de6d750cdbbd8ee48c', pad=11, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('mov', 'ecx, dword ptr [ecx + 0x1b4]'), ('xor', 'eax, eax'), ('cmp', 'ecx, dword ptr [ebp + 8]'), ('sete', 'al'), ('pop', 'ebp'), ('ret', '4')], e8=[], ind=[], rets=[1865747394], jmp=[])
BODIES['K_34da80'] = dict(start=0x6f34da80, end=0x6f34da9c, group='callee', n=11, sha='92fb14ff548faafbc9178c956ee9109e2607528a9c5b29618e8ca8794a7a3c65', pad=4, seq=[('push', 'esi'), ('mov', 'esi, ecx'), ('push', 'dword ptr [esi + 0x210]'), ('call', '0x6f350bb0'), ('test', 'eax, eax'), ('je', '0x6f34da9a'), ('mov', 'ecx, esi'), ('pop', 'esi'), ('jmp', '0x6f356e50'), ('pop', 'esi'), ('ret', '')], e8=[(1865734793, 1865747376)], ind=[], rets=[1865734811], jmp=[(1865734800, 'je', 1865734810), (1865734805, 'jmp', 1865772624)])
BODIES['K_354fc0'] = dict(start=0x6f354fc0, end=0x6f354fda, group='callee', n=7, sha='887538824b0171064ddb786095f7db8ec15d484cf3cfe26e2fc1499c3b18c079', pad=6, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('mov', 'eax, dword ptr [ebp + 8]'), ('or', 'dword ptr [ecx + 0x284], eax'), ('mov', 'dword ptr [ecx + 0x26c], 1'), ('pop', 'ebp'), ('ret', '4')], e8=[], ind=[], rets=[1865764823], jmp=[])
BODIES['K_34e6c0'] = dict(start=0x6f34e6c0, end=0x6f34e715, group='callee', n=30, sha='e1fa1b1fd96997648a97ab2b406310e1d7bd69bd3b42bc2747da101d45cf9945', pad=11, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('cmp', 'dword ptr [ebp + 8], 0'), ('push', 'esi'), ('mov', 'esi, ecx'), ('je', '0x6f34e6fa'), ('call', '0x6f350a70'), ('test', 'eax, eax'), ('je', '0x6f34e710'), ('push', 'dword ptr [esi + 0x230]'), ('mov', 'ecx, esi'), ('call', '0x6f350bb0'), ('test', 'eax, eax'), ('jne', '0x6f34e710'), ('push', '1'), ('push', 'dword ptr [esi + 0x230]'), ('mov', 'ecx, esi'), ('call', '0x6f356ac0'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4'), ('push', 'dword ptr [esi + 0x230]'), ('call', '0x6f350bb0'), ('test', 'eax, eax'), ('je', '0x6f34e710'), ('mov', 'ecx, esi'), ('call', '0x6f356e50'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865737932, 1865747056), (1865737949, 1865747376), (1865737968, 1865771712), (1865737984, 1865747376), (1865737995, 1865772624)], ind=[], rets=[1865737975, 1865738002], jmp=[(1865737930, 'je', 1865737978), (1865737939, 'je', 1865738000), (1865737956, 'jne', 1865738000), (1865737991, 'je', 1865738000)])
BODIES['K_34e720'] = dict(start=0x6f34e720, end=0x6f34e775, group='callee', n=30, sha='641640c68ea13f642dc36eea465f1ff9aa22b4a5bb651244d0fd5bf8b81fa4b7', pad=11, seq=[('push', 'ebp'), ('mov', 'ebp, esp'), ('cmp', 'dword ptr [ebp + 8], 0'), ('push', 'esi'), ('mov', 'esi, ecx'), ('je', '0x6f34e75a'), ('call', '0x6f350a70'), ('test', 'eax, eax'), ('je', '0x6f34e770'), ('push', 'dword ptr [esi + 0x234]'), ('mov', 'ecx, esi'), ('call', '0x6f350bb0'), ('test', 'eax, eax'), ('jne', '0x6f34e770'), ('push', '1'), ('push', 'dword ptr [esi + 0x234]'), ('mov', 'ecx, esi'), ('call', '0x6f356ac0'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4'), ('push', 'dword ptr [esi + 0x234]'), ('call', '0x6f350bb0'), ('test', 'eax, eax'), ('je', '0x6f34e770'), ('mov', 'ecx, esi'), ('call', '0x6f356e50'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4')], e8=[(1865738028, 1865747056), (1865738045, 1865747376), (1865738064, 1865771712), (1865738080, 1865747376), (1865738091, 1865772624)], ind=[], rets=[1865738071, 1865738098], jmp=[(1865738026, 'je', 1865738074), (1865738035, 'je', 1865738096), (1865738052, 'jne', 1865738096), (1865738087, 'je', 1865738096)])
BODIES['K_358be0'] = dict(start=0x6f358be0, end=0x6f358c07, group='callee', n=18, sha='130bff6b1d28de3d78ef676f4094290304f26bcaef9b7d2b455aa611d22c7710', pad=9, seq=[('push', 'esi'), ('push', 'edi'), ('mov', 'esi, edx'), ('mov', 'edi, ecx'), ('xor', 'edx, edx'), ('xor', 'ecx, ecx'), ('call', '0x6f34f3a0'), ('test', 'eax, eax'), ('je', '0x6f358c04'), ('mov', 'ecx, dword ptr [eax + 0x228]'), ('test', 'ecx, ecx'), ('je', '0x6f358c04'), ('push', 'esi'), ('push', 'edi'), ('call', '0x6f3926b0'), ('pop', 'edi'), ('pop', 'esi'), ('ret', '')], e8=[(1865780202, 1865741216), (1865780223, 1866016432)], ind=[], rets=[1865780230], jmp=[(1865780209, 'je', 1865780228), (1865780219, 'je', 1865780228)])
BODIES['K_356e50'] = dict(start=0x6f356e50, end=0x6f356eb2, group='callee', n=43, sha='c300833a7bb7718330b38b44e07db4d8d5b3cec95007fe4d231f2815af1f8329', pad=14, seq=[('push', 'esi'), ('push', 'edi'), ('push', '0'), ('mov', 'edi, ecx'), ('call', '0x6f34f760'), ('push', 'eax'), ('mov', 'ecx, edi'), ('call', '0x6f356ac0'), ('mov', 'esi, dword ptr [edi + 0x1bc]'), ('test', 'esi, esi'), ('je', '0x6f356e70'), ('dec', 'esi'), ('jmp', '0x6f356e72'), ('xor', 'esi, esi'), ('add', 'edi, 0x1b8'), ('cmp', 'esi, dword ptr [edi + 4]'), ('jbe', '0x6f356eac'), ('cmp', 'esi, dword ptr [edi]'), ('jbe', '0x6f356eac'), ('push', 'ebx'), ('mov', 'ebx, dword ptr [edi + 0xc]'), ('test', 'ebx, ebx'), ('jne', '0x6f356e93'), ('push', 'esi'), ('mov', 'ecx, edi'), ('call', '0x6f34d960'), ('mov', 'ebx, eax'), ('xor', 'edx, edx'), ('mov', 'eax, esi'), ('div', 'ebx'), ('mov', 'ecx, esi'), ('test', 'edx, edx'), ('je', '0x6f356ea3'), ('sub', 'ecx, edx'), ('add', 'ecx, ebx'), ('push', 'ecx'), ('mov', 'ecx, edi'), ('call', '0x6f354b10'), ('pop', 'ebx'), ('mov', 'dword ptr [edi + 4], esi'), ('pop', 'edi'), ('pop', 'esi'), ('ret', '')], e8=[(1865772630, 1865742176), (1865772638, 1865771712), (1865772684, 1865734496), (1865772710, 1865763600)], ind=[], rets=[1865772721], jmp=[(1865772651, 'je', 1865772656), (1865772654, 'jmp', 1865772658), (1865772667, 'jbe', 1865772716), (1865772671, 'jbe', 1865772716), (1865772679, 'jne', 1865772691), (1865772701, 'je', 1865772707)])
BODIES['K_350a70'] = dict(start=0x6f350a70, end=0x6f350a8b, group='callee', n=14, sha='6875106f1b202b819da0283eb01ec30db073bc3f6d2152dd8d73ad9f66872ae1', pad=5, seq=[('push', 'esi'), ('mov', 'esi, ecx'), ('test', 'esi, esi'), ('je', '0x6f350a87'), ('call', '0x6f099980'), ('xor', 'edx, edx'), ('cmp', 'esi, eax'), ('pop', 'esi'), ('sete', 'dl'), ('mov', 'eax, edx'), ('ret', ''), ('xor', 'eax, eax'), ('pop', 'esi'), ('ret', '')], e8=[(1865747063, 1862900096)], ind=[], rets=[1865747078, 1865747082], jmp=[(1865747061, 'je', 1865747079)])
BODIES['ALT_18cdd0'] = dict(start=0x6f18cdd0, end=0x6f18cddf, group='alt', n=4, sha='40dd241f9399f390767124039df0942c3b67f4e6a1bd7596a08b1a7cb41cb3ed', pad=1, seq=[('mov', 'dword ptr [0x6fb689cc], ecx'), ('test', 'ecx, ecx'), ('je', '0x6f18cce0'), ('ret', '')], e8=[], ind=[], rets=[1863896542], jmp=[(1863896536, 'je', 1863896288)])
BODIES['GET_18cde0'] = dict(start=0x6f18cde0, end=0x6f18cde6, group='alt', n=2, sha='5b5935ec83239ec3953d8aaa4035ae4951de9f6a8bbdb1b0dc5d5d28e19e1ccd', pad=10, seq=[('mov', 'eax, dword ptr [0x6fb689cc]'), ('ret', '')], e8=[], ind=[], rets=[1863896549], jmp=[])
PINS = [
('F690', 2, 1865750163, 'push', '-1', 'SEH:trylevel 槽初值 -1 [ebp-4]'),
('F690', 3, 1865750165, 'push', '0x6f8da1fb', 'SEH:__ehhandler$ thunk（非 FuncInfo）'),
('F690', 4, 1865750170, 'mov', 'eax, dword ptr fs:[0]', 'SEH:旧 fs:0 链'),
('F690', 5, 1865750176, 'push', 'eax', 'SEH:旧链入栈 [ebp-0xc]'),
('F690', 6, 1865750177, 'sub', 'esp, 0x1fc', 'SEH:局部带 0x1fc'),
('F690', 7, 1865750183, 'mov', 'eax, dword ptr [0x6fb6a774]', 'GS:cookie'),
('F690', 8, 1865750188, 'xor', 'eax, ebp', 'GS:cookie^ebp'),
('F690', 9, 1865750190, 'mov', 'dword ptr [ebp - 0x10], eax', 'GS:存入副本 [ebp-0x10]'),
('F690', 13, 1865750196, 'push', 'eax', 'GS:推入副本 [ebp-0x218]'),
('F690', 14, 1865750197, 'lea', 'eax, [ebp - 0xc]', 'SEH:登记节点=&[ebp-0xc]'),
('F690', 15, 1865750200, 'mov', 'dword ptr fs:[0], eax', 'SEH:安装'),
('F690', 16, 1865750206, 'mov', 'ebx, ecx', 'this→ebx'),
('F690', 17, 1865750208, 'mov', 'dword ptr [ebp - 0x1fc], ebx', 'this 存局部'),
('F690', 18, 1865750214, 'mov', 'ecx, dword ptr [ebx + 0x3fc]', '[CGameUI+0x3fc] 聊天条 CChatEditBar（e0328 join）'),
('F690', 19, 1865750220, 'call', '0x6f399630', '文本 getter〔语义名待钉·用法推断〕'),
('F690', 20, 1865750225, 'mov', 'esi, eax', '文本指针→esi'),
('F690', 21, 1865750227, 'test', 'esi, esi', '空指针门'),
('F690', 22, 1865750229, 'je', '0x6f3518c9', '→收尾'),
('F690', 23, 1865750235, 'cmp', 'byte ptr [esi], 0', '空串门'),
('F690', 24, 1865750238, 'je', '0x6f3518c9', '→收尾'),
('F690', 25, 1865750244, 'call', '0x6f30e910', '对局活（tag∉{NONE,POOL}）'),
('F690', 26, 1865750249, 'test', 'eax, eax', ''),
('F690', 27, 1865750251, 'jne', '0x6f3516ff', '活→跳过控制台命令'),
('F690', 28, 1865750253, 'lea', 'edx, [eax + 1]', 'edx=1'),
('F690', 29, 1865750256, 'mov', 'ecx, esi', ''),
('F690', 30, 1865750258, 'call', '0x6f179c60', 'Cheat native 分发（E9 thunk→0x6f179230·E-0328 join）'),
('F690', 31, 1865750263, 'test', 'eax, eax', ''),
('F690', 32, 1865750265, 'jne', '0x6f3518c9', '已消费→收尾'),
('F690', 33, 1865750271, 'push', 'esi', ''),
('F690', 34, 1865750272, 'mov', 'ecx, ebx', ''),
('F690', 35, 1865750274, 'call', '0x6f354700', "斜杠命令分派〔用法推断·跳表 8 项 '/' 前缀〕"),
('F690', 36, 1865750279, 'test', 'eax, eax', ''),
('F690', 37, 1865750281, 'jne', '0x6f3518c9', '命中→收尾'),
('F690', 38, 1865750287, 'cmp', 'byte ptr [esi], 0x2f', "'/' 门"),
('F690', 39, 1865750290, 'jne', '0x6f35173a', ''),
('F690', 40, 1865750292, 'call', '0x6f30e2d0', '状态 tag 读（+0x2288·E-0213 join）'),
('F690', 41, 1865750297, 'cmp', 'eax, 0x424e4554', 'tag==0x424e4554（FourCC BNET）门'),
('F690', 42, 1865750302, 'jne', '0x6f35173a', ''),
('F690', 43, 1865750304, 'call', '0x6f350af0', '谓词〔语义名待钉·用法推断〕'),
('F690', 44, 1865750309, 'test', 'eax, eax', ''),
('F690', 45, 1865750311, 'jne', '0x6f3518c9', '观察者→收尾'),
('F690', 46, 1865750317, 'push', 'esi', ''),
('F690', 47, 1865750318, 'mov', 'ecx, ebx', ''),
('F690', 48, 1865750320, 'call', '0x6f34dfa0', '带文本发送〔语义名待钉·用法推断〕'),
('F690', 49, 1865750325, 'jmp', '0x6f3518c9', '→收尾'),
('F690', 50, 1865750330, 'push', '0xff', ''),
('F690', 51, 1865750335, 'lea', 'eax, [ebp - 0x15c]', '缓冲 1'),
('F690', 52, 1865750341, 'push', 'eax', ''),
('F690', 53, 1865750342, 'push', 'esi', ''),
('F690', 54, 1865750343, 'call', '0x6f1206e2', 'Storm!#506 strlen(text)'),
('F690', 55, 1865750348, 'mov', 'edx, eax', ''),
('F690', 56, 1865750350, 'mov', 'ecx, esi', ''),
('F690', 57, 1865750352, 'call', '0x6f2a2300', '换行格式化（E-0294 own-body 199B/69·E-0325 称规整）·ecx=源 edx=源长 栈{源,目的,cap 0xff}'),
('F690', 58, 1865750357, 'push', '0x20', '消息子类字节 0x20'),
('F690', 59, 1865750359, 'lea', 'ecx, [ebp - 0x1f8]', '消息对象'),
('F690', 60, 1865750365, 'call', '0x6f302060', 'CNetMessageGameChat ctor'),
('F690', 61, 1865750370, 'push', '0x80', ''),
('F690', 62, 1865750375, 'lea', 'eax, [ebp - 0x15c]', ''),
('F690', 63, 1865750381, 'mov', 'dword ptr [ebp - 4], 0', 'SEH:state 0 进入'),
('F690', 64, 1865750388, 'push', 'eax', ''),
('F690', 65, 1865750389, 'lea', 'eax, [ebp - 0x1e0]', '消息文本域=消息+0x18'),
('F690', 66, 1865750395, 'push', 'eax', ''),
('F690', 67, 1865750396, 'call', '0x6f120634', 'Storm!#501 拷贝 cap 0x80'),
('F690', 68, 1865750401, 'mov', 'ecx, dword ptr [ebx + 0x3fc]', ''),
('F690', 69, 1865750407, 'call', '0x6f399430', '收件选择 getter〔语义名待钉·用法推断〕'),
('F690', 70, 1865750412, 'mov', 'edx, eax', ''),
('F690', 72, 1865750416, 'mov', 'dword ptr [ebp - 0x204], edx', '选择值存局部'),
('F690', 73, 1865750422, 'mov', 'dword ptr [ebp - 0x160], edx', '→消息+0x98'),
('F690', 74, 1865750428, 'sub', 'ecx, 0', ''),
('F690', 75, 1865750431, 'je', '0x6f351960', 'case 0'),
('F690', 76, 1865750437, 'dec', 'ecx', ''),
('F690', 77, 1865750438, 'je', '0x6f3518f9', 'case 1'),
('F690', 78, 1865750444, 'dec', 'ecx', ''),
('F690', 79, 1865750445, 'je', '0x6f3517ef', 'case 2'),
('F690', 80, 1865750447, 'lea', 'eax, [edx - 3]', ''),
('F690', 81, 1865750450, 'cmp', 'eax, 0xb', ''),
('F690', 82, 1865750453, 'ja', '0x6f3517cc', 'default'),
('F690', 83, 1865750455, 'lea', 'ecx, [edx - 3]', 'case 3..13：槽号'),
('F690', 84, 1865750458, 'push', '0', ''),
('F690', 85, 1865750460, 'lea', 'edx, [ebp - 0x1f8]', ''),
('F690', 86, 1865750466, 'call', '0x6f349820', '追加单字节'),
('F690', 88, 1865750476, 'push', 'edx', ''),
('F690', 89, 1865750477, 'push', '0x6f98d948', "'Unknown chat recipient %u'"),
('F690', 90, 1865750482, 'lea', 'eax, [ebp - 0x5c]', ''),
('F690', 91, 1865750485, 'push', '0x40', ''),
('F690', 92, 1865750487, 'push', 'eax', ''),
('F690', 93, 1865750488, 'call', '0x6f1205d4', 'Storm!#578 格式化'),
('F690', 94, 1865750493, 'add', 'esp, 0x10', ''),
('F690', 95, 1865750496, 'lea', 'ecx, [ebp - 0x5c]', ''),
('F690', 96, 1865750499, 'mov', 'edx, 4', ''),
('F690', 97, 1865750504, 'call', '0x6f18cb00', '系统消息显示'),
('F690', 99, 1865750511, 'mov', 'edi, dword ptr [0x6fbe4238]', 'gs 单例'),
('F690', 102, 1865750521, 'movzx', 'eax, word ptr [edi + 0x28]', '本机槽'),
('F690', 103, 1865750525, 'mov', 'dword ptr [ebp - 0x200], eax', ''),
('F690', 104, 1865750531, 'push', 'ebx', ''),
('F690', 105, 1865750532, 'mov', 'ecx, edi', ''),
('F690', 106, 1865750534, 'call', '0x6f1c3330', '槽→CPlayerWar3*'),
('F690', 107, 1865750539, 'cmp', 'dword ptr [eax + 0x270], 0', '槽状态门'),
('F690', 108, 1865750546, 'je', '0x6f351830', ''),
('F690', 109, 1865750548, 'cmp', 'ebx, dword ptr [ebp - 0x200]', '本机槽除外'),
('F690', 110, 1865750554, 'je', '0x6f351830', ''),
('F690', 111, 1865750556, 'lea', 'ecx, [eax + 0xf0]', ''),
('F690', 112, 1865750562, 'call', '0x6f039860', '格读'),
('F690', 113, 1865750567, 'test', 'eax, eax', ''),
('F690', 114, 1865750569, 'je', '0x6f351830', ''),
('F690', 115, 1865750571, 'mov', 'byte ptr [ebp + esi - 0x1c], bl', '收件字节入表'),
('F690', 116, 1865750575, 'inc', 'esi', ''),
('F690', 117, 1865750576, 'inc', 'ebx', ''),
('F690', 118, 1865750577, 'cmp', 'ebx, 0xc', '12 槽界'),
('F690', 119, 1865750580, 'jb', '0x6f351803', ''),
('F690', 120, 1865750582, 'test', 'esi, esi', ''),
('F690', 121, 1865750584, 'je', '0x6f35184d', ''),
('F690', 122, 1865750586, 'push', '0', ''),
('F690', 123, 1865750588, 'lea', 'eax, [ebp - 0x1f8]', ''),
('F690', 124, 1865750594, 'mov', 'edx, esi', ''),
('F690', 125, 1865750596, 'push', 'eax', ''),
('F690', 126, 1865750597, 'lea', 'ecx, [ebp - 0x1c]', ''),
('F690', 127, 1865750600, 'call', '0x6f349840', '按槽字节表发送'),
('F690', 128, 1865750605, 'mov', 'ebx, dword ptr [ebp - 0x1fc]', 'this 复位'),
('F690', 129, 1865750611, 'xor', 'ecx, ecx', ''),
('F690', 130, 1865750613, 'call', '0x6f30db40', '本机槽字节'),
('F690', 131, 1865750618, 'mov', 'edi, dword ptr [ebp - 0x204]', ''),
('F690', 132, 1865750624, 'push', 'ecx', ''),
('F690', 133, 1865750625, 'mov', 'dword ptr [esp], 0x41200000', '10.0f'),
('F690', 134, 1865750632, 'mov', 'ecx, ebx', ''),
('F690', 135, 1865750634, 'movzx', 'esi, al', ''),
('F690', 136, 1865750637, 'lea', 'eax, [ebp - 0x1e0]', ''),
('F690', 137, 1865750643, 'push', 'edi', ''),
('F690', 138, 1865750644, 'push', 'eax', ''),
('F690', 139, 1865750645, 'push', 'esi', ''),
('F690', 140, 1865750646, 'call', '0x6f355cf0', '本机回显〔语义名待钉·用法推断〕'),
('F690', 141, 1865750651, 'mov', 'ecx, dword ptr [ebx + 0x23c]', '[CGameUI+0x23c]＝CChatMode（e0083 join）→[+0xc] 非空门'),
('F690', 142, 1865750657, 'test', 'ecx, ecx', ''),
('F690', 143, 1865750659, 'je', '0x6f35189a', ''),
('F690', 144, 1865750661, 'mov', 'ecx, dword ptr [ecx + 0xc]', ''),
('F690', 145, 1865750664, 'test', 'ecx, ecx', ''),
('F690', 146, 1865750666, 'je', '0x6f35189a', ''),
('F690', 147, 1865750668, 'push', 'edi', ''),
('F690', 148, 1865750669, 'lea', 'eax, [ebp - 0x1e0]', ''),
('F690', 149, 1865750675, 'push', 'eax', ''),
('F690', 150, 1865750676, 'push', 'esi', ''),
('F690', 151, 1865750677, 'call', '0x6f38d030', 'CChatMode evt0 载荷转发（e0209 ChatDialog@0 join）'),
('F690', 152, 1865750682, 'mov', 'ecx, dword ptr [0x6fbe4238]', ''),
('F690', 153, 1865750688, 'lea', 'edx, [ebp - 0x1e0]', ''),
('F690', 154, 1865750694, 'push', 'edx', ''),
('F690', 155, 1865750695, 'movzx', 'eax, word ptr [ecx + 0x28]', ''),
('F690', 156, 1865750699, 'push', 'eax', ''),
('F690', 157, 1865750700, 'call', '0x6f1c3330', ''),
('F690', 158, 1865750705, 'mov', 'ecx, eax', ''),
('F690', 159, 1865750707, 'call', '0x6f241ea0', '事件 id 0x80210＝EVENT_PLAYER_CHAT(16)（E-0263 §6 join）·体 0x6f241ea0 语义名待钉'),
('F690', 160, 1865750712, 'mov', 'dword ptr [ebp - 4], 0xffffffff', 'SEH:state 复位'),
('F690', 161, 1865750719, 'mov', 'dword ptr [ebp - 0x1f8], 0x6f95214c', '基类 vt 重盖（TRefCnt）'),
('F690', 162, 1865750729, 'mov', 'ecx, dword ptr [ebx + 0x3fc]', ''),
('F690', 163, 1865750735, 'push', '0', ''),
('F690', 164, 1865750737, 'call', '0x6f392060', '聊天条 CChatEditBar 显隐切换 arg=0（e0328/e0333⑦ join）'),
('F690', 165, 1865750742, 'mov', 'eax, 1', '恒返 1'),
('F690', 166, 1865750747, 'mov', 'ecx, dword ptr [ebp - 0xc]', ''),
('F690', 167, 1865750750, 'mov', 'dword ptr fs:[0], ecx', 'SEH:卸链'),
('F690', 172, 1865750761, 'mov', 'ecx, dword ptr [ebp - 0x10]', ''),
('F690', 173, 1865750764, 'xor', 'ecx, ebp', ''),
('F690', 174, 1865750766, 'call', '0x6f771125', 'GS:check'),
('F690', 177, 1865750774, 'ret', '4', ''),
('F690', 178, 1865750777, 'mov', 'eax, dword ptr [0x6fbe4238]', ''),
('F690', 181, 1865750790, 'movzx', 'edi, word ptr [eax + 0x28]', ''),
('F690', 182, 1865750794, 'push', 'edi', ''),
('F690', 183, 1865750795, 'call', '0x6f1c3330', ''),
('F690', 185, 1865750802, 'call', '0x6f23de10', 'GetPlayerAlliance（E-0245 join）'),
('F690', 187, 1865750809, 'mov', 'dword ptr [ebp - 0x208], eax', ''),
('F690', 191, 1865750824, 'call', '0x6f1c3330', ''),
('F690', 192, 1865750829, 'mov', 'eax, dword ptr [eax + 0x270]', ''),
('F690', 193, 1865750835, 'test', 'eax, eax', ''),
('F690', 194, 1865750837, 'je', '0x6f351955', ''),
('F690', 195, 1865750839, 'cmp', 'eax, 2', ''),
('F690', 196, 1865750842, 'je', '0x6f351955', ''),
('F690', 197, 1865750844, 'cmp', 'ebx, edi', ''),
('F690', 198, 1865750846, 'je', '0x6f351955', ''),
('F690', 199, 1865750848, 'mov', 'ecx, dword ptr [ebp - 0x208]', ''),
('F690', 200, 1865750854, 'push', 'ebx', ''),
('F690', 201, 1865750855, 'call', '0x6f1c4fb0', '联盟对象位测 0x6f1c4fb0〔语义名待钉〕'),
('F690', 202, 1865750860, 'test', 'eax, eax', ''),
('F690', 203, 1865750862, 'je', '0x6f351955', ''),
('F690', 204, 1865750864, 'mov', 'byte ptr [ebp + esi - 0x1c], bl', ''),
('F690', 205, 1865750868, 'inc', 'esi', ''),
('F690', 206, 1865750869, 'inc', 'ebx', ''),
('F690', 207, 1865750870, 'cmp', 'ebx, 0xc', ''),
('F690', 208, 1865750873, 'jb', '0x6f351921', ''),
('F690', 209, 1865750875, 'jmp', '0x6f351836', ''),
('F690', 210, 1865750880, 'push', '0', ''),
('F690', 211, 1865750882, 'lea', 'edx, [ebp - 0x1f8]', ''),
('F690', 212, 1865750888, 'mov', 'cl, 0xfd', ''),
('F690', 213, 1865750890, 'call', '0x6f349820', '追加字节 0xfd'),
('F690', 214, 1865750895, 'jmp', '0x6f351853', ''),
('K_399630', 0, 1866044976, 'mov', 'ecx, dword ptr [ecx + 0x1e0]', '[+0x3fc]+0x1e0'),
('K_399630', 1, 1866044982, 'jmp', '0x6f0aedf0', 'thunk→取文本'),
('K_0aedf0', 0, 1862987248, 'mov', 'eax, dword ptr [ecx + 0x1e4]', '[帧+0x1e4]=文本指针'),
('K_399430', 0, 1866044464, 'mov', 'eax, dword ptr [ecx + 0x1e8]', '[+0x3fc]+0x1e8=收件选择'),
('K_349820', 2, 1865717795, 'push', 'ecx', '局部字节槽'),
('K_349820', 3, 1865717796, 'push', 'dword ptr [ebp + 8]', ''),
('K_349820', 4, 1865717799, 'mov', 'byte ptr [ebp - 4], cl', ''),
('K_349820', 5, 1865717802, 'lea', 'ecx, [ebp - 4]', ''),
('K_349820', 6, 1865717805, 'push', 'edx', ''),
('K_349820', 7, 1865717806, 'mov', 'edx, 1', ''),
('K_349820', 8, 1865717811, 'call', '0x6f349840', '转调'),
('K_1c4fb0', 2, 1864126387, 'add', 'ecx, 0x38', ''),
('K_1c4fb0', 3, 1864126390, 'call', '0x6f039860', ''),
('K_1c4fb0', 5, 1864126398, 'mov', 'edx, 1', ''),
('K_1c4fb0', 6, 1864126403, 'shl', 'edx, cl', ''),
('K_1c4fb0', 7, 1864126405, 'and', 'eax, edx', ''),
('K_350af0', 0, 1865747184, 'mov', 'ecx, dword ptr [0x6fbe4238]', ''),
('K_350af0', 4, 1865747195, 'movzx', 'eax, word ptr [ecx + 0x28]', ''),
('K_350af0', 6, 1865747200, 'call', '0x6f1c3330', ''),
('K_350af0', 10, 1865747211, 'lea', 'ecx, [esi + 0xf0]', ''),
('K_350af0', 11, 1865747217, 'call', '0x6f039860', ''),
('K_350af0', 15, 1865747228, 'call', '0x6f249330', ''),
('K_350af0', 17, 1865747235, 'jne', '0x6f350b2c', ''),
('K_350af0', 18, 1865747237, 'mov', 'eax, 1', ''),
('K_179c60', 0, 1863818336, 'jmp', '0x6f179230', 'E9 thunk'),
('K_34dfa0', 8, 1865736119, 'call', '0x6f30e2d0', ''),
('K_34dfa0', 9, 1865736124, 'cmp', 'eax, 0x424e4554', ''),
('K_34dfa0', 15, 1865736140, 'push', '0x100', ''),
('K_34dfa0', 19, 1865736153, 'call', '0x6f120634', ''),
('K_34dfa0', 20, 1865736158, 'push', '0', ''),
('K_34dfa0', 21, 1865736160, 'call', '0x6f30d990', ''),
('K_34dfa0', 24, 1865736173, 'call', '0x6f790560', ''),
('K_30d990', 0, 1865472400, 'mov', 'ecx, 0xd', ''),
('K_30d990', 3, 1865472413, 'mov', 'eax, dword ptr [eax + 8]', ''),
('K_30d990', 6, 1865472420, 'cmp', 'dword ptr [eax + 0x2288], 0x424e4554', ''),
('K_30d990', 8, 1865472432, 'mov', 'eax, dword ptr [eax + 0x228c]', ''),
('K_350c20', 3, 1865747494, 'cmp', 'eax, 0xc', ''),
('K_350c20', 5, 1865747499, 'test', 'byte ptr [ecx + eax*4 + 0x1e0], 1', ''),
('K_350c20', 7, 1865747509, 'mov', 'eax, 1', ''),
('K_350ac0', 0, 1865747136, 'mov', 'ecx, dword ptr [0x6fbe4238]', ''),
('K_350ac0', 5, 1865747151, 'call', '0x6f1c3330', ''),
('K_350ac0', 8, 1865747160, 'lea', 'ecx, [eax + 0xf0]', ''),
('K_350ac0', 9, 1865747166, 'jmp', '0x6f039860', ''),
('K_302060', 2, 1865424995, 'mov', 'dl, byte ptr [ebp + 8]', ''),
('K_302060', 5, 1865425006, 'mov', 'dword ptr [ecx + 4], 0', ''),
('K_302060', 6, 1865425013, 'or', 'eax, 0xb0000', ''),
('K_302060', 8, 1865425025, 'mov', 'dword ptr [ecx + 8], eax', ''),
('K_302060', 10, 1865425030, 'mov', 'dword ptr [ecx + 0x10], 2', ''),
('K_302060', 11, 1865425037, 'mov', 'byte ptr [ecx + 0x14], dl', ''),
('K_302060', 13, 1865425044, 'mov', 'dword ptr [ecx], 0x6f986fa4', ''),
('K_302060', 15, 1865425054, 'mov', 'dword ptr [ecx + 0x98], 0', ''),
('K_302060', 17, 1865425065, 'ret', '4', ''),
('K_30db40', 2, 1865472835, 'mov', 'ecx, 0xd', ''),
('K_30db40', 3, 1865472840, 'call', '0x6f04efb0', ''),
('K_30db40', 8, 1865472855, 'imul', 'eax, esi, 0x304', ''),
('K_30db40', 10, 1865472862, 'mov', 'al, byte ptr [eax + edx + 0x2dc]', ''),
('K_355cf0', 7, 1865768196, 'mov', 'ebx, dword ptr [ebp + 0xc]', ''),
('K_355cf0', 11, 1865768203, 'mov', 'edi, dword ptr [ebp + 8]', ''),
('K_355cf0', 12, 1865768206, 'cmp', 'dword ptr [esi + 0x1ac], 0', ''),
('K_355cf0', 14, 1865768219, 'cmp', 'dword ptr [esi + 0x3ec], 0', ''),
('K_355cf0', 16, 1865768232, 'mov', 'eax, dword ptr [ebp + 0x10]', ''),
('K_355cf0', 23, 1865768246, 'mov', 'ecx, 0x6f98d778', ''),
('K_355cf0', 25, 1865768253, 'call', '0x6f350b30', ''),
('K_355cf0', 30, 1865768273, 'mov', 'ecx, 0x6f98d744', ''),
('K_355cf0', 32, 1865768280, 'mov', 'ecx, 0x6f98d75c', ''),
('K_355cf0', 34, 1865768287, 'mov', 'ecx, 0x6f98d72c', ''),
('K_355cf0', 36, 1865768294, 'mov', 'ecx, 0x6f98d718', ''),
('K_355cf0', 42, 1865768323, 'call', '0x6f34f6d0', ''),
('K_355cf0', 46, 1865768336, 'call', '0x6f34f730', ''),
('K_355cf0', 59, 1865768379, 'push', '0x6f98d790', ''),
('K_355cf0', 63, 1865768396, 'call', '0x6f1205d4', ''),
('K_355cf0', 64, 1865768401, 'mov', 'ecx, dword ptr [esi + 0x3ec]', ''),
('K_355cf0', 66, 1865768413, 'movss', 'xmm0, dword ptr [ebp + 0x14]', ''),
('K_355cf0', 72, 1865768436, 'movss', 'dword ptr [esp], xmm0', ''),
('K_355cf0', 76, 1865768449, 'call', 'dword ptr [eax + 0x6c]', ''),
('K_355cf0', 85, 1865768468, 'ret', '0x10', ''),
('K_241ea0', 14, 1864638152, 'push', '0x80210', ''),
('K_241ea0', 15, 1864638157, 'call', '0x6f0566d0', ''),
('K_241ea0', 19, 1864638169, 'call', '0x6f237d20', ''),
('K_241ea0', 23, 1864638185, 'call', '0x6f24d050', ''),
('K_241ea0', 26, 1864638196, 'call', '0x6f051310', ''),
('K_241ea0', 31, 1864638209, 'call', 'dword ptr [eax + 0x10]', ''),
('K_241ea0', 34, 1864638222, 'call', '0x6f050a40', ''),
('K_354700', 10, 1865762586, 'cmp', 'byte ptr [ebx], 0x2f', ''),
('K_354700', 13, 1865762592, 'xor', 'eax, eax', ''),
('K_354700', 23, 1865762614, 'lea', 'eax, [ebx + 1]', ''),
('K_354700', 25, 1865762624, 'push', 'dword ptr [esi*8 + 0x6f98b484]', ''),
('K_354700', 26, 1865762631, 'push', 'dword ptr [esi*8 + 0x6f98b480]', ''),
('K_354700', 28, 1865762639, 'call', '0x6f12070c', ''),
('K_354700', 29, 1865762644, 'test', 'eax, eax', ''),
('K_354700', 30, 1865762646, 'je', '0x6f354776', ''),
('K_354700', 33, 1865762652, 'cmp', 'esi, 8', ''),
('K_354700', 37, 1865762659, 'xor', 'eax, eax', ''),
('K_354700', 45, 1865762678, 'cmp', 'esi, 7', ''),
('K_354700', 46, 1865762681, 'ja', '0x6f354761', ''),
('K_354700', 47, 1865762683, 'jmp', 'dword ptr [esi*4 + 0x6f3549a4]', ''),
('K_354700', 48, 1865762690, 'mov', 'eax, dword ptr [0x6fbe4238]', ''),
('K_354700', 55, 1865762709, 'call', '0x6f0516f0', ''),
('K_354700', 58, 1865762718, 'mov', 'eax, 0x6f98d968', ''),
('K_354700', 62, 1865762733, 'call', '0x6f3582a0', ''),
('K_354700', 65, 1865762740, 'mov', 'eax, 1', ''),
('K_354700', 74, 1865762765, 'add', 'ecx, dword ptr [esi*8 + 0x6f98b484]', ''),
('K_354700', 75, 1865762772, 'call', '0x6f358350', ''),
('K_354700', 77, 1865762779, 'cmp', 'esi, 0xc', ''),
('K_354700', 81, 1865762791, 'call', '0x6f350c20', ''),
('K_354700', 84, 1865762804, 'or', 'dword ptr [edi + esi*4 + 0x1e0], 1', ''),
('K_354700', 87, 1865762823, 'mov', 'ecx, 0x6f98d97c', ''),
('K_354700', 110, 1865762920, 'add', 'ecx, dword ptr [esi*8 + 0x6f98b484]', ''),
('K_354700', 111, 1865762927, 'call', '0x6f358350', ''),
('K_354700', 117, 1865762942, 'call', '0x6f350c20', ''),
('K_354700', 120, 1865762951, 'and', 'dword ptr [edi + esi*4 + 0x1e0], 0xfffffffe', ''),
('K_354700', 123, 1865762970, 'mov', 'ecx, 0x6f98d994', ''),
('K_354700', 146, 1865763062, 'call', 'dword ptr [eax + 0x6c]', ''),
('K_354700', 147, 1865763065, 'call', '0x6f30e2d0', ''),
('K_354700', 149, 1865763072, 'cmp', 'eax, 0x424e4554', ''),
('K_354700', 151, 1865763078, 'setne', 'cl', ''),
('K_354700', 161, 1865763101, 'call', '0x6f35e090', ''),
('K_354700', 164, 1865763108, 'mov', 'eax, 1', ''),
('K_354700', 172, 1865763130, 'mov', 'edx, dword ptr [edi + 0x3ec]', ''),
('K_354700', 173, 1865763136, 'mov', 'ecx, 0x6f98d9ac', ''),
('K_354700', 174, 1865763141, 'push', '0', ''),
('K_354700', 175, 1865763143, 'mov', 'dword ptr [edi + 0x1dc], 1', ''),
('K_354700', 176, 1865763153, 'call', '0x6f3582a0', ''),
('K_354700', 179, 1865763160, 'mov', 'eax, 1', ''),
('K_354700', 188, 1865763188, 'mov', 'ecx, 0x6f98d9d0', ''),
('K_354700', 190, 1865763195, 'mov', 'dword ptr [edi + 0x1dc], 0', ''),
('K_354700', 191, 1865763205, 'call', '0x6f3582a0', ''),
('K_354700', 193, 1865763213, 'mov', 'eax, 1', ''),
('K_354700', 201, 1865763231, 'ret', '4', ''),
('K_18cb00', 21, 1863895856, 'push', '0x6fb81ca0', "'.?AUMSGBUFFER@@'"),
('K_18cb00', 23, 1863895863, 'call', '0x6f120628', ''),
('K_18cb00', 61, 1863895989, 'mov', 'dword ptr [0x6fb689dc], edi', ''),
('K_18cb00', 90, 1863896075, 'movzx', 'ecx, byte ptr [edx*8 + 0x6fb68994]', ''),
('K_18cb00', 108, 1863896144, 'call', '0x6f0a7a80', ''),
('K_350b30', 0, 1865747248, 'mov', 'ecx, dword ptr [0x6fbe4238]', ''),
('K_350b30', 5, 1865747263, 'call', '0x6f1c3330', ''),
('K_350b30', 9, 1865747274, 'jmp', '0x6f249330', ''),
('K_0566d0', 2, 1862624979, 'mov', 'ecx, dword ptr [ecx + 8]', ''),
('K_0566d0', 7, 1862624991, 'call', '0x6f056710', ''),
('K_314e10', 4, 1865502230, 'push', 'dword ptr [esi + 0x98]', ''),
('K_314e10', 5, 1865502236, 'call', '0x6f04e1d0', ''),
('K_314e10', 6, 1865502241, 'lea', 'eax, [esi + 0x18]', ''),
('K_314e10', 9, 1865502247, 'call', '0x6f04ea50', ''),
('K_3582a0', 32, 1865777912, 'push', '0x6f98c950', ''),
('K_3582a0', 36, 1865777929, 'call', '0x6f1205d4', ''),
('K_3582a0', 42, 1865777952, 'mov', 'dword ptr [esp], 0x41200000', ''),
('K_3582a0', 48, 1865777975, 'call', 'dword ptr [eax + 0x6c]', ''),
('K_34f730', 7, 1865742144, 'call', '0x6f1c3330', ''),
('K_34f730', 12, 1865742156, 'call', '0x6f24a890', ''),
('K_34f730', 15, 1865742163, 'mov', 'eax, 0x6f950d90', ''),
('K_355620', 0, 1865766432, 'mov', 'eax, dword ptr [ecx + 0x3c8]', ''),
('K_355620', 3, 1865766442, 'mov', 'eax, dword ptr [eax + 0x15c]', ''),
('K_350bb0', 2, 1865747379, 'mov', 'ecx, dword ptr [ecx + 0x1b4]', ''),
('K_350bb0', 4, 1865747387, 'cmp', 'ecx, dword ptr [ebp + 8]', ''),
('K_350bb0', 5, 1865747390, 'sete', 'al', ''),
('K_34da80', 2, 1865734787, 'push', 'dword ptr [esi + 0x210]', ''),
('K_34da80', 3, 1865734793, 'call', '0x6f350bb0', ''),
('K_34da80', 8, 1865734805, 'jmp', '0x6f356e50', ''),
('K_354fc0', 3, 1865764806, 'or', 'dword ptr [ecx + 0x284], eax', ''),
('K_354fc0', 4, 1865764812, 'mov', 'dword ptr [ecx + 0x26c], 1', ''),
('K_34e6c0', 6, 1865737932, 'call', '0x6f350a70', ''),
('K_34e6c0', 9, 1865737941, 'push', 'dword ptr [esi + 0x230]', ''),
('K_34e6c0', 11, 1865737949, 'call', '0x6f350bb0', ''),
('K_34e6c0', 14, 1865737958, 'push', '1', ''),
('K_34e6c0', 15, 1865737960, 'push', 'dword ptr [esi + 0x230]', ''),
('K_34e6c0', 17, 1865737968, 'call', '0x6f356ac0', ''),
('K_34e6c0', 21, 1865737978, 'push', 'dword ptr [esi + 0x230]', ''),
('K_34e6c0', 22, 1865737984, 'call', '0x6f350bb0', ''),
('K_34e6c0', 26, 1865737995, 'call', '0x6f356e50', ''),
('K_34e720', 9, 1865738037, 'push', 'dword ptr [esi + 0x234]', ''),
('K_34e720', 17, 1865738064, 'call', '0x6f356ac0', ''),
('K_34e720', 21, 1865738074, 'push', 'dword ptr [esi + 0x234]', ''),
('K_34e720', 26, 1865738091, 'call', '0x6f356e50', ''),
('K_358be0', 6, 1865780202, 'call', '0x6f34f3a0', ''),
('K_358be0', 9, 1865780211, 'mov', 'ecx, dword ptr [eax + 0x228]', ''),
('K_358be0', 14, 1865780223, 'call', '0x6f3926b0', ''),
('K_356e50', 4, 1865772630, 'call', '0x6f34f760', ''),
('K_356e50', 7, 1865772638, 'call', '0x6f356ac0', ''),
('K_356e50', 8, 1865772643, 'mov', 'esi, dword ptr [edi + 0x1bc]', ''),
('K_356e50', 14, 1865772658, 'add', 'edi, 0x1b8', ''),
('K_350a70', 4, 1865747063, 'call', '0x6f099980', ''),
('A3', 2, 1865757059, 'mov', 'eax, dword ptr [ebp + 8]', ''),
('A3', 3, 1865757062, 'push', '0', ''),
('A3', 4, 1865757064, 'push', '0', ''),
('A3', 5, 1865757066, 'push', '1', ''),
('A3', 6, 1865757068, 'movzx', 'eax, byte ptr [eax + 0x15]', ''),
('A3', 7, 1865757072, 'push', 'eax', ''),
('A3', 8, 1865757073, 'push', '1', ''),
('A3', 9, 1865757075, 'call', '0x6f354240', ''),
('A3', 10, 1865757080, 'mov', 'eax, 1', ''),
('A4', 8, 1865758017, 'push', '0', ''),
('A4', 9, 1865758019, 'call', '0x6f354240', ''),
('A5', 4, 1865757495, 'mov', 'edx, 1', ''),
('A5', 6, 1865757501, 'mov', 'edi, ecx', ''),
('A5', 7, 1865757503, 'mov', 'ecx, dword ptr [esi + 0x14]', ''),
('A5', 8, 1865757506, 'call', '0x6f358be0', ''),
('A5', 9, 1865757511, 'cmp', 'dword ptr [esi + 0x18], 0', ''),
('A5', 10, 1865757515, 'je', '0x6f353361', ''),
('A5', 14, 1865757523, 'push', '0xff', ''),
('A5', 17, 1865757532, 'call', '0x6f354240', ''),
('A7', 3, 1865752404, 'mov', 'esi, dword ptr [0x6fbe4238]', ''),
('A7', 6, 1865752414, 'mov', 'eax, dword ptr [esi + 0x30]', ''),
('A7', 7, 1865752417, 'test', 'dword ptr [eax + 0x38], 0x4000', ''),
('A7', 8, 1865752424, 'ja', '0x6f351fa3', ''),
('A7', 9, 1865752426, 'call', '0x6f30e910', ''),
('A7', 12, 1865752435, 'call', '0x6f30e9a0', ''),
('A7', 14, 1865752442, 'je', '0x6f351fa3', ''),
('A7', 15, 1865752444, 'mov', 'eax, dword ptr [ebp + 8]', ''),
('A7', 16, 1865752447, 'xor', 'cl, cl', ''),
('A7', 17, 1865752449, 'mov', 'al, byte ptr [eax + 0x18]', ''),
('A7', 18, 1865752452, 'cmp', 'cl, al', ''),
('A7', 19, 1865752454, 'mov', 'ecx, 2', ''),
('A7', 20, 1865752459, 'sbb', 'dl, dl', ''),
('A7', 21, 1865752461, 'and', 'dl, al', ''),
('A7', 22, 1865752463, 'cmp', 'dl, cl', ''),
('A7', 23, 1865752465, 'movzx', 'eax, dl', ''),
('A7', 24, 1865752468, 'cmovb', 'ecx, eax', ''),
('A7', 25, 1865752471, 'movzx', 'eax, cl', ''),
('A7', 26, 1865752474, 'mov', 'ecx, dword ptr [esi + 0x30]', ''),
('A7', 28, 1865752478, 'call', '0x6f212450', ''),
('A8', 2, 1865752583, 'mov', 'eax, dword ptr [esi + 0x30]', ''),
('A8', 3, 1865752586, 'test', 'dword ptr [eax + 0x38], 0x4000', ''),
('A8', 12, 1865752616, 'mov', 'al, byte ptr [ecx + 0x47]', ''),
('A8', 13, 1865752619, 'cmp', 'al, 2', ''),
('A8', 14, 1865752621, 'jae', '0x6f35203a', ''),
('A8', 15, 1865752623, 'inc', 'al', ''),
('A8', 18, 1865752629, 'call', '0x6f212450', ''),
('A9', 3, 1865752506, 'test', 'dword ptr [eax + 0x38], 0x4000', ''),
('A9', 12, 1865752536, 'mov', 'al, byte ptr [ecx + 0x47]', ''),
('A9', 13, 1865752539, 'test', 'al, al', ''),
('A9', 14, 1865752541, 'je', '0x6f351fea', ''),
('A9', 15, 1865752543, 'dec', 'al', ''),
('A9', 18, 1865752549, 'call', '0x6f212450', ''),
('A10', 5, 1865758153, 'lea', 'edx, [ebp - 8]', ''),
('A10', 6, 1865758156, 'lea', 'ecx, [ebp - 4]', ''),
('A10', 7, 1865758159, 'call', '0x6f30e420', ''),
('A10', 8, 1865758164, 'mov', 'edx, dword ptr [ebp - 8]', ''),
('A10', 9, 1865758167, 'mov', 'ecx, dword ptr [ebp - 4]', ''),
('A10', 10, 1865758170, 'cmp', 'edx, 1', ''),
('A10', 11, 1865758173, 'jbe', '0x6f3535e5', ''),
('A10', 12, 1865758175, 'dec', 'edx', ''),
('A10', 13, 1865758176, 'mov', 'dword ptr [ebp - 8], edx', ''),
('A10', 15, 1865758181, 'cmp', 'ecx, 8', ''),
('A10', 16, 1865758184, 'jae', '0x6f3535ee', ''),
('A10', 17, 1865758186, 'inc', 'ecx', ''),
('A10', 18, 1865758187, 'mov', 'dword ptr [ebp - 4], ecx', ''),
('A10', 19, 1865758190, 'call', '0x6f30f910', ''),
('A10', 21, 1865758197, 'call', '0x6f355620', ''),
('A10', 26, 1865758209, 'call', '0x6f3bae40', ''),
('A11', 5, 1865758057, 'lea', 'edx, [ebp - 4]', ''),
('A11', 6, 1865758060, 'lea', 'ecx, [ebp - 8]', ''),
('A11', 7, 1865758063, 'call', '0x6f30e420', ''),
('A11', 8, 1865758068, 'mov', 'ecx, dword ptr [ebp - 8]', ''),
('A11', 9, 1865758071, 'mov', 'edx, dword ptr [ebp - 4]', ''),
('A11', 10, 1865758074, 'cmp', 'ecx, 1', ''),
('A11', 11, 1865758077, 'jbe', '0x6f353585', ''),
('A11', 12, 1865758079, 'dec', 'ecx', ''),
('A11', 13, 1865758080, 'mov', 'dword ptr [ebp - 8], ecx', ''),
('A11', 15, 1865758085, 'cmp', 'edx, 2', ''),
('A11', 16, 1865758088, 'jae', '0x6f35358e', ''),
('A11', 17, 1865758090, 'inc', 'edx', ''),
('A11', 18, 1865758091, 'mov', 'dword ptr [ebp - 4], edx', ''),
('A11', 19, 1865758094, 'call', '0x6f30f910', ''),
('A11', 21, 1865758101, 'call', '0x6f355620', ''),
('A11', 26, 1865758113, 'call', '0x6f3bae40', ''),
('A12', 6, 1865757114, 'mov', 'edx, dword ptr [eax + 0x10]', ''),
('A12', 7, 1865757117, 'mov', 'cl, byte ptr [eax + 0x18]', ''),
('A12', 8, 1865757120, 'call', '0x6f30e020', ''),
('A12', 10, 1865757127, 'movzx', 'esi, al', ''),
('A12', 11, 1865757130, 'call', '0x6f30df40', ''),
('A12', 12, 1865757135, 'movzx', 'eax, al', ''),
('A12', 13, 1865757138, 'cmp', 'esi, eax', ''),
('A12', 14, 1865757140, 'jne', '0x6f3531e6', ''),
('A12', 18, 1865757148, 'push', 'esi', ''),
('A12', 21, 1865757153, 'call', '0x6f354240', ''),
('A12', 22, 1865757158, 'call', '0x6f30e9a0', ''),
('A12', 26, 1865757169, 'call', '0x6f355620', ''),
('A12', 32, 1865757184, 'call', '0x6f3be5c0', ''),
('A12', 33, 1865757189, 'push', 'dword ptr [esi + 0x178]', ''),
('A12', 35, 1865757197, 'call', '0x6f356f30', ''),
('A14', 0, 1865752384, 'push', '0', ''),
('A14', 1, 1865752386, 'call', '0x6f34e6c0', ''),
('A16', 2, 1865757379, 'mov', 'ecx, dword ptr [esi + 0x248]', ''),
('A16', 4, 1865757387, 'je', '0x6f3532dc', ''),
('A16', 5, 1865757389, 'call', '0x6f057790', ''),
('A16', 6, 1865757394, 'mov', 'dword ptr [esi + 0x248], 0', ''),
('A16', 8, 1865757405, 'xor', 'edx, edx', ''),
('A16', 9, 1865757407, 'mov', 'dword ptr [esp], 0x40800000', ''),
('A16', 10, 1865757414, 'mov', 'ecx, 0x6f358090', ''),
('A16', 11, 1865757419, 'call', '0x6f057d50', ''),
('A16', 12, 1865757424, 'mov', 'dword ptr [esi + 0x248], eax', ''),
('A17', 0, 1865757440, 'mov', 'eax, 1', ''),
('A17', 1, 1865757445, 'ret', '4', ''),
('A18', 2, 1865757315, 'mov', 'ecx, dword ptr [esi + 0x248]', ''),
('A18', 4, 1865757323, 'je', '0x6f3532a5', ''),
('A18', 5, 1865757325, 'call', '0x6f057790', ''),
('A18', 6, 1865757330, 'mov', 'dword ptr [esi + 0x248], 0', ''),
('A18', 9, 1865757346, 'ret', '4', ''),
('A18', 12, 1865757353, 'call', '0x6f34e720', ''),
('A19', 0, 1865757472, 'push', '1', ''),
('A19', 1, 1865757474, 'call', '0x6f34e720', ''),
('A20', 0, 1865757456, 'push', '0', ''),
('A20', 1, 1865757458, 'call', '0x6f34e720', ''),
('A21', 4, 1865756742, 'push', 'dword ptr [esi + 0x210]', ''),
('A21', 5, 1865756748, 'call', '0x6f350bb0', ''),
('A21', 9, 1865756760, 'cmp', 'dword ptr [eax + 0x10], 4', ''),
('A21', 12, 1865756768, 'call', '0x6f34da80', ''),
('A21', 13, 1865756773, 'mov', 'eax, 1', ''),
('A21', 17, 1865756783, 'push', '1', ''),
('A21', 18, 1865756785, 'push', 'dword ptr [esi + 0x224]', ''),
('A21', 20, 1865756793, 'call', '0x6f356ac0', ''),
('A22', 17, 1865756863, 'mov', 'ecx, dword ptr [esi + 0x3c0]', ''),
('A22', 19, 1865756871, 'cmp', 'dword ptr [ecx + 0x62c], eax', ''),
('A22', 20, 1865756877, 'sete', 'al', ''),
('A22', 21, 1865756880, 'push', 'eax', ''),
('A22', 22, 1865756881, 'call', '0x6f3b4fe0', ''),
('A22', 24, 1865756888, 'call', '0x6f3573b0', ''),
('A23', 17, 1865755999, 'push', '1', ''),
('A23', 19, 1865756003, 'call', '0x6f352d70', ''),
('A24', 19, 1865756695, 'cmp', 'dword ptr [ecx + 0x630], eax', ''),
('A24', 22, 1865756705, 'call', '0x6f3b4b70', ''),
('A24', 24, 1865756712, 'call', '0x6f356270', ''),
('A26', 3, 1865756580, 'call', '0x6f34f8b0', ''),
('A26', 6, 1865756589, 'call', '0x6f34f820', ''),
('A26', 10, 1865756600, 'mov', 'dword ptr [edi + 0x90], 0', ''),
('A26', 11, 1865756610, 'call', 'dword ptr [edx + 0x64]', ''),
('A26', 14, 1865756617, 'mov', 'dword ptr [esi + 0x90], 0', ''),
('A26', 15, 1865756627, 'call', 'dword ptr [edx + 0x64]', ''),
('A27', 18, 1865752305, 'call', '0x6f351f00', ''),
('A29', 2, 1865757843, 'mov', 'eax, dword ptr [esi + 0x374]', ''),
('A29', 3, 1865757849, 'cmp', 'dword ptr [eax + 0x15c], 1', ''),
('A29', 4, 1865757856, 'jne', '0x6f3534ce', ''),
('A29', 5, 1865757858, 'mov', 'ecx, dword ptr [esi + 0x428]', ''),
('A29', 7, 1865757866, 'mov', 'dword ptr [ecx + 0x90], 0', ''),
('A29', 8, 1865757876, 'call', 'dword ptr [eax + 0x64]', ''),
('A29', 9, 1865757879, 'mov', 'ecx, dword ptr [esi + 0x424]', ''),
('A29', 11, 1865757887, 'call', 'dword ptr [eax + 0xd0]', ''),
('A29', 16, 1865757904, 'call', '0x6f354fc0', ''),
('A29', 17, 1865757909, 'mov', 'ecx, dword ptr [esi + 0x428]', ''),
('A29', 19, 1865757917, 'mov', 'dword ptr [ecx + 0x90], 1', ''),
('A29', 20, 1865757927, 'call', 'dword ptr [eax + 0x68]', ''),
('A29', 21, 1865757930, 'mov', 'ecx, dword ptr [esi + 0x424]', ''),
('A29', 23, 1865757938, 'call', 'dword ptr [eax + 0xd4]', ''),
('A31', 4, 1865749142, 'cmp', 'dword ptr [esi + 0x1ac], 0', ''),
('A31', 5, 1865749149, 'jne', '0x6f3512a6', ''),
('A31', 6, 1865749151, 'xor', 'eax, eax', ''),
('A31', 9, 1865749155, 'ret', '4', ''),
('A31', 11, 1865749164, 'call', '0x6f350bb0', ''),
('A31', 15, 1865749176, 'cmp', 'dword ptr [eax + 0x10], 4', ''),
('A31', 18, 1865749184, 'call', '0x6f34da80', ''),
('A31', 19, 1865749189, 'mov', 'eax, 1', ''),
('A32', 4, 1865757782, 'cmp', 'dword ptr [esi + 0x1ac], 0', ''),
('A32', 5, 1865757789, 'jne', '0x6f353466', ''),
('A32', 6, 1865757791, 'xor', 'eax, eax', ''),
('A32', 9, 1865757795, 'ret', '4', ''),
('A32', 11, 1865757804, 'call', '0x6f350bb0', ''),
('A32', 18, 1865757824, 'call', '0x6f34da80', ''),
('A32', 19, 1865757829, 'mov', 'eax, 1', ''),
('P3', 2, 1865751667, 'mov', 'eax, dword ptr [esi + 0x41c]', '[CGameUI+0x41c] 帧槽'),
('P3', 3, 1865751673, 'cmp', 'byte ptr [eax + 0xac], 0xff', '面板门（[帧+0xac]≠0xff）'),
('P3', 4, 1865751680, 'jae', '0x6f351ca7', '<0xff→隐藏支；≥0xff→显示支'),
('P3', 7, 1865751690, 'call', 'dword ptr [eax + 0xd0]', '隐藏支 vt+0xd0（[+0x3f4]）'),
('P3', 10, 1865751704, 'call', 'dword ptr [eax + 0xd0]', '隐藏支 vt+0xd0（[+0x41c]）'),
('P3', 13, 1865751716, 'ret', '4', '隐藏支 ret 4@0x6f351ca4'),
('P3', 15, 1865751721, 'call', '0x6f354fc0', 'E8 站① 0x6f351ca9→0x6f354fc0（旗体·栈参 0）'),
('P3', 17, 1865751732, 'mov', 'dword ptr [eax + 0x624], 1', '[CGameUI+0x3c0]+0x624=1'),
('P3', 18, 1865751742, 'mov', 'dword ptr [eax + 0x61c], 1', '[CGameUI+0x3c0]+0x61c=1'),
('P3', 21, 1865751760, 'call', 'dword ptr [eax + 0xd4]', '显示支 vt+0xd4（[+0x3f4]）'),
('P3', 25, 1865751784, 'call', 'dword ptr [eax + 0x68]', 'vt+0x68（[+0x3ec]·[+0x90]=1）'),
('P3', 29, 1865751805, 'call', 'dword ptr [eax + 0x68]', 'vt+0x68（[+0x3f0]·[+0x90]=1）'),
('P3', 33, 1865751826, 'call', 'dword ptr [eax + 0x68]', 'vt+0x68（[+0x3e4]·[+0x90]=1）'),
('P3', 39, 1865751842, 'call', '0x6f356bf0', 'E8 站② 0x6f351d22→0x6f356bf0（[+0x3ac] 非空门后）'),
('P3', 45, 1865751860, 'call', '0x6f356900', 'E8 站③ 0x6f351d34→0x6f356900（[+0x3a8] 非空门后）'),
('P3', 48, 1865751871, 'ret', '4', '显示支 ret 4@0x6f351d3f'),
('ALT_18cdd0', 0, 1863896528, 'mov', 'dword ptr [0x6fb689cc], ecx', '第二入口薄壳（非标序言）'),
('ALT_18cdd0', 1, 1863896534, 'test', 'ecx, ecx', ''),
('ALT_18cdd0', 2, 1863896536, 'je', '0x6f18cce0', '跨体回跳 K_18cb00 内站 0x6f18cce0'),
('ALT_18cdd0', 3, 1863896542, 'ret', '', '裸 ret@0x6f18cdde'),
('GET_18cde0', 0, 1863896544, 'mov', 'eax, dword ptr [0x6fb689cc]', '同全局取值器')
]
STRS = [(1872288072, 'Unknown chat recipient %u'), (1872288104, 'Unknown map name!'), (1872288124, 'SQUELCH_PLAYER_NOTIFY'), (1872288148, 'UNSQUELCH_PLAYER_NOTIFY'), (1872288172, 'Showing incoming minimap signals'), (1872288208, 'Hiding incoming minimap signals'), (1872287512, 'CHAT_RECIPIENT_ALL'), (1872287532, 'CHAT_RECIPIENT_ALLIES'), (1872287556, 'CHAT_RECIPIENT_REFEREES'), (1872287580, 'CHAT_RECIPIENT_OBSERVERS'), (1872287608, 'CHAT_RECIPIENT_PRIVATE'), (1872287632, '%s |c%2.2x%2.2x%2.2x%2.2x%s: |r%s'), (1872283984, '|c%2.2x%2.2x%2.2x%2.2x%s|r'), (1872039312, ''), (1872118772, '='), (1872118776, ' ,;()"\t'), (1872279568, 'mapname'), (1872279576, 'squelch'), (1872279584, 'unsquelch'), (1872279596, 'ignore'), (1872279604, 'unignore'), (1872279616, 'fps'), (1872279620, 'showminimapsignals'), (1872279640, 'hideminimapsignals')]
IMPORTS = [(1863452116, 'Storm.dll!#578'), (1863452200, 'Storm.dll!#401'), (1863452212, 'Storm.dll!#501'), (1863452290, 'Storm.dll!#509'), (1863452302, 'Storm.dll!#504'), (1863452386, 'Storm.dll!#506'), (1863452428, 'Storm.dll!#508')]
SLASH = [(1872278656, 1872279568, 2147483647, 'mapname'), (1872278664, 1872279576, 7, 'squelch'), (1872278672, 1872279584, 9, 'unsquelch'), (1872278680, 1872279596, 6, 'ignore'), (1872278688, 1872279604, 8, 'unignore'), (1872278696, 1872279616, 3, 'fps'), (1872278704, 1872279620, 18, 'showminimapsignals'), (1872278712, 1872279640, 18, 'hideminimapsignals')]
SLASH_JMP = [1865762690, 1865762762, 1865762917, 1865762762, 1865762917, 1865763101, 1865763130, 1865763182]
SEH = {'thunk': 1871553019, 'thunk_end': 1871553059, 'thunk_seq': [('mov', 'edx, dword ptr [esp + 8]'), ('lea', 'eax, [edx + 0xc]'), ('mov', 'ecx, dword ptr [edx - 0x20c]'), ('xor', 'ecx, eax'), ('call', '0x6f771125'), ('mov', 'ecx, dword ptr [edx - 4]'), ('xor', 'ecx, eax'), ('call', '0x6f771125'), ('mov', 'eax, 0x6faf5ec0'), ('jmp', '0x6f771234')], 'thunk_pad': 13, 'funcinfo': 1873764032, 'hdr': [429065506, 1, 1873764024, 0, 0, 0, 0, 0], 'unwind': 1873764024, 'unwind_raw': 'fffffffff0a18d6f', 'iat_slot': 1872028800, 'iat_name': 'MSVCR120.dll!__CxxFrameHandler3', 'dispatch': 1870074420, 'dispatch_bytes': 'ff2580e4946f', 'cookie_fn': 1870074149, 'cookie_fn_bytes': '3b0d74a7b66f7502f3c3e92f0b00', 'msg_vt': 1872261028, 'msg_vt0': 1862475696, 'refcnt_vt': 1872044364}
DISPATCH = [('A3', 1865757075, [(3, '0'), (4, '0'), (5, '1'), (7, 'eax'), (8, '1')]), ('A4', 1865758019, [(3, '0'), (4, '0'), (5, '1'), (7, 'eax'), (8, '0')]), ('A5', 1865757532, [(11, '0'), (12, '0'), (13, '1'), (14, '0xff'), (15, '0')]), ('A12', 1865757153, [(15, '0'), (16, '0'), (17, '1'), (18, 'esi'), (19, '0')])]
TEMPL = [('A21', 4), ('A22', 4), ('A23', 4), ('A24', 4), ('A27', 4), ('A31', 10), ('A32', 10)]
EXT = [('X_354240', 1865761344, 1865762421, 273, '36be3e9c222e97305bad167d12773b1968e2baaa512296894bde31bf18431d34', 11, [(1865761406, 1864119088), (1865761413, 1864667952), (1865761426, 1865473856), (1865761447, 1865474144), (1865761498, 1864119088), (1865761505, 1864667952), (1865761585, 1865859648), (1865761608, 1865818400), (1865761619, 1865859648), (1865761648, 1865863728), (1865761681, 1865472128), (1865761690, 1865472272), (1865761714, 1866147680), (1865761739, 1865742032), (1865761751, 1865742128), (1865761798, 1863452116), (1865761859, 1864136208), (1865761870, 1866012544), (1865761883, 1866015504), (1865761896, 1866015712), (1865761909, 1866015584), (1865761922, 1866015856), (1865761949, 1865887216), (1865761954, 1865783408), (1865761963, 1865764800), (1865761968, 1865476368), (1865762036, 1862863616), (1865762045, 1865474368), (1865762081, 1863452116), (1865762184, 1864136208), (1865762197, 1866015232), (1865762210, 1866015504), (1865762223, 1866015712), (1865762236, 1866015584), (1865762249, 1866015856), (1865762274, 1865764800), (1865762279, 1865476368), (1865762321, 1862863616), (1865762349, 1863452116), (1865762410, 1870074149)], 'E-0231『暂停/恢复主分发体』伪码在档·cmd_observer::dispatch_plan'), ('X_3be5c0', 1866196416, 1866196930, 147, 'c072cf7b096bcfef492b49b32afb0890070ce688bd81b4988ea930c04e5cec0f', 14, [(1866196442, 1863004464), (1866196531, 1864119088), (1866196563, 1862506592), (1866196637, 1864673424), (1866196649, 1863006960), (1866196658, 1865574064), (1866196674, 1862506592), (1866196717, 1862967936), (1866196728, 1862967824), (1866196815, 1863008672), (1866196842, 1864119088), (1866196857, 1862506592), (1866196872, 1865574064), (1866196898, 1863001200), (1866196905, 1862967824), (1866196916, 1863008352)], 'E-0279『12 槽表重填』'), ('X_3bae40', 1866182208, 1866182323, 41, 'e59d61e51fb232b4209dce076ebccff0842c7951e3eef5cf6a38090996f0ef8c', 13, [(1866182233, 1865475104), (1866182260, 1863452116), (1866182285, 1863452116), (1866182303, 1863061536), (1866182314, 1870074149)], 'E-0231 通知体'), ('X_2a2300', 1865032448, 1865032647, 69, '2c8bc21331dd04cd72d5bd1fd9d79743412b57d2387bf4962be6fc31d8f189b8', 9, [(1865032498, 1870074149), (1865032532, 1863120112), (1865032573, 1863452212), (1865032599, 1863452386), (1865032612, 1863120112), (1865032636, 1870074149)], 'E-0294/E-0331 换行格式化·色码剥离规整体'), ('X_392060', 1866014816, 1866015030, 69, 'ab6d8452b1e6d60522a8da09fc57575e358154a4691ba5acf71c9b08fa127be1', 10, [(1866014860, 1862913184), (1866014872, 1866152832), (1866014926, 1862629104), (1866014941, 1862629104), (1866014956, 1866042528), (1866014964, 1866149344), (1866015005, 1862913184)], 'e0333⑦/e0328 聊天条 CChatEditBar 显隐切换 214B'), ('X_30f2f0', 1865478896, 1865479502, 159, '839395fa44609ac65ddb6b28cac285524499693ff725341724b4529fbef442cf', 2, [(1865478973, 1862594480), (1865479215, 1865467232), (1865479302, 1870924416), (1865479374, 1865467232), (1865479394, 1870921664), (1865479405, 1864694768), (1865479429, 1870917664), (1865479449, 1865488208), (1865479467, 1864697040), (1865479491, 1870074149)], '槽字节表发送体〔用法推断·e0319q8b 站级在档·own-body SEQ 零在档〕'), ('X_356ac0', 1865771712, 1865772010, 101, '41b8b831d40731d21d5bbd012106b359cc35917e356de3ee738a00ac1fe4723b', 6, [(1865771741, 1862913184), (1865771813, 1866015232), (1865771849, 1865731408), (1865771886, 1865690864), (1865771899, 1865706080), (1865771937, 1866014816), (1865771948, 1866012544), (1865771967, 1866015232), (1865771989, 1865772624)], 'E-0177 输入处理器切换 298B/101 条')]
BATCH1 = [3, 4, 5, 7, 8, 9, 10, 11, 12, 14, 16, 17, 18, 19, 20, 21, 22, 23, 24, 26, 27, 29, 31, 32]
LEFT = [1, 2, 6, 13, 15, 25]
BOUND = {'F690': {'e8in': [], 'e9in': [1865751117], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'jmp', 'last_out': 1865750611, 'next3': 'cccccc', 'ndw_in': 0}, 'P3': {'e8in': [], 'e9in': [1865751027], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A3': {'e8in': [], 'e9in': [1865751153], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A4': {'e8in': [], 'e9in': [1865751162], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A5': {'e8in': [], 'e9in': [1865751171], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A7': {'e8in': [], 'e9in': [1865751180], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A8': {'e8in': [], 'e9in': [1865751189], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A9': {'e8in': [], 'e9in': [1865751198], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A10': {'e8in': [1865744585], 'e9in': [1865751207], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A11': {'e8in': [1865737641], 'e9in': [1865751216], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A12': {'e8in': [], 'e9in': [1865751225], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A14': {'e8in': [], 'e9in': [1865751243], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cc558b', 'ndw_in': 0}, 'A16': {'e8in': [], 'e9in': [1865751252], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'ccb801', 'ndw_in': 0}, 'A17': {'e8in': [], 'e9in': [1865751261], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A18': {'e8in': [], 'e9in': [1865751270], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A19': {'e8in': [], 'e9in': [1865751279], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cc558b', 'ndw_in': 0}, 'A20': {'e8in': [], 'e9in': [1865751288], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cc6a01', 'ndw_in': 0}, 'A21': {'e8in': [], 'e9in': [1865751081], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A22': {'e8in': [], 'e9in': [1865751054], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A23': {'e8in': [], 'e9in': [1865751063], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A24': {'e8in': [], 'e9in': [1865751072], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A26': {'e8in': [], 'e9in': [1865751099], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': '558bec', 'ndw_in': 0}, 'A27': {'e8in': [], 'e9in': [1865751108], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A29': {'e8in': [], 'e9in': [1865751036], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'A31': {'e8in': [], 'e9in': [1865751315], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cc558b', 'ndw_in': 0}, 'A32': {'e8in': [], 'e9in': [1865751306], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cc568b', 'ndw_in': 0}, 'K_399630': {'e8in': [1865750220], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'jmp', 'last_out': 1862987248, 'next3': 'cccccc', 'ndw_in': 0}, 'K_0aedf0': {'e8in': [1863011656, 1864994909, 1865003839, 1865030418, 1865099120, 1865170812, 1865171084, 1865183357, 1865188702, 1865188719, 1865188732, 1865188745, 1865189534, 1865189547, 1865189564, 1865189577, 1865191594, 1865191690, 1865192391, 1865206315, 1865206950, 1865208412, 1865209308, 1865209337, 1865209779, 1865216606, 1865216619, 1865217117, 1865217177, 1865224085, 1865228714, 1865233087, 1865244002, 1865245708, 1865246749, 1865247316, 1865254284, 1865257422, 1865258894, 1865258907, 1865258920, 1865259934, 1865259947, 1865260346, 1865269738, 1865269906, 1865270293, 1865271086, 1865271099, 1865273925, 1865274057, 1865298465, 1865298515, 1865301862, 1865302930, 1865306494, 1866008157], 'e9in': [1865157062, 1865157830, 1866044982], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_399430': {'e8in': [1865750407], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_349820': {'e8in': [1865750466, 1865750890], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccc55', 'ndw_in': 0}, 'K_349840': {'e8in': [1865717811, 1865750600], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccc55', 'ndw_in': 0}, 'K_1c4fb0': {'e8in': [1864703937, 1865750855], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_350af0': {'e8in': [1865750304, 1865753215, 1866025901, 1866088666, 1866147865, 1866149391], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': '8b0d38', 'ndw_in': 0}, 'K_179c60': {'e8in': [1865750258], 'e9in': [1864216569], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'jmp', 'last_out': 1863815728, 'next3': 'cccccc', 'ndw_in': 0}, 'K_34dfa0': {'e8in': [1865750320], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_30d990': {'e8in': [1864965993, 1865089522, 1865089735, 1865090030, 1865090382, 1865091379, 1865091575, 1865091936, 1865092486, 1865092998, 1865095146, 1865098076, 1865101554, 1865106400, 1865106646, 1865106835, 1865106948, 1865107791, 1865157255, 1865157495, 1865157931, 1865159125, 1865162343, 1865165870, 1865171398, 1865172263, 1865173524, 1865173713, 1865173906, 1865176800, 1865183645, 1865188973, 1865189830, 1865195552, 1865196620, 1865196706, 1865196805, 1865196857, 1865198432, 1865200047, 1865213008, 1865213108, 1865216708, 1865218759, 1865258598, 1865259165, 1865260033, 1865271191, 1865272556, 1865276579, 1865298535, 1865306524, 1865314436, 1865341220, 1865341524, 1865341796, 1865343852, 1865344030, 1865344291, 1865347609, 1865354702, 1865355746, 1865736160], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_350c20': {'e8in': [1864700585, 1865750047, 1865762791, 1865762942], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_350ac0': {'e8in': [1865733426, 1865749979, 1865777480, 1866012357, 1866015138, 1866025303, 1866101767, 1866198073], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [1862506592], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_302060': {'e8in': [1865750365], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_30db40': {'e8in': [1864893680, 1864893938, 1864898742, 1864900628, 1864901577, 1864902583, 1864903896, 1864909348, 1864964171, 1865000761, 1865159744, 1865270085, 1865270472, 1865291198, 1865750613, 1865752674, 1865753197, 1865757231, 1865795095, 1866088808, 1866147820], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_355cf0': {'e8in': [1865750124, 1865750646], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_241ea0': {'e8in': [1865750707], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_354700': {'e8in': [1865750274], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': '8bff82', 'ndw_in': 0}, 'K_18cb00': {'e8in': [1862884407, 1862885567, 1862886825, 1862887532, 1862921957, 1863855174, 1863895770, 1863896748, 1864104809, 1864135520, 1864135577, 1864136180, 1864906612, 1865263195, 1865263289, 1865311759, 1865484223, 1865485103, 1865493034, 1865543324, 1865703385, 1865750504, 1865772991, 1866895535, 1867557007, 1868983454, 1869309784, 1869907661, 1871304611], 'e9in': [1869036575], 'ie8': [], 'ie9': [], 'ijcc': [1863896536], 'dw': [], 'jt_out': [1862958672], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_350b30': {'e8in': [1865768253, 1865994371, 1866088633, 1866109763, 1866147788, 1866149370, 1866149507], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [1864667952], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_0566d0': {'e8in': [1862635727, 1862635807, 1862635887, 1862635967, 1862636047, 1862636127, 1862636207, 1862636287, 1862636367, 1862636447, 1862636527, 1862636607, 1862636687, 1862636798, 1862636862, 1862636926, 1862636990, 1862637054, 1862637118, 1862637182, 1862637246, 1862637310, 1862637374, 1862637438, 1862637502, 1862637566, 1862975378, 1862975442, 1862976296, 1862978446, 1862978569, 1862981259, 1862982212, 1862983793, 1862986888, 1862986936, 1862986984, 1862998333, 1863002753, 1863004632, 1863007192, 1863011224, 1863050155, 1863050296, 1863050363, 1863050424, 1863050488, 1863050555, 1863051992, 1863052072, 1863052652, 1863053475, 1863053635, 1863099382, 1864435805, 1864436582, 1864637988, 1864638157, 1864638328, 1864638594, 1864638834, 1864639074, 1864639330, 1864639586, 1864639842, 1864640098, 1864640354, 1864640610, 1864640946, 1864641202, 1864641464, 1864641720, 1864641976, 1864642232, 1864642504, 1864642760, 1864643016, 1864643266, 1864643528, 1864643790, 1864644050, 1864644306, 1864644578, 1864644846, 1864645106, 1864645362, 1864645618, 1864645874, 1864646136, 1864646386, 1864646658, 1864646942, 1864647214, 1864647486, 1864647758, 1864648030, 1864648290, 1864648558, 1864648824, 1864649090, 1864649352, 1864649624, 1864649896, 1864650168, 1864650434, 1864650690, 1864704945, 1864758058, 1864758096, 1864949016, 1864949096, 1864949210, 1864982186, 1864982342, 1864989105, 1864989179, 1864991754, 1864991955, 1864992043, 1865005514, 1865182418, 1865182514, 1865182680, 1865183082, 1865197640, 1865197736, 1865211330, 1865211426, 1865233160, 1865233256, 1865249580, 1865249619, 1865258652, 1865842235, 1866083971, 1868770683, 1868941201, 1868941333, 1868941353, 1868941560, 1868942145, 1868942402, 1868942673, 1868942945, 1868943217, 1868943495, 1868943969, 1868943990, 1868944904, 1868945489, 1868945621, 1868945641, 1868945864, 1868946130, 1868946424, 1868946708, 1868946993, 1868947265, 1868947528, 1868947896, 1868948177, 1868948454, 1868948742, 1868949028, 1868949049, 1868949602, 1868950049, 1868950340, 1868950361, 1868950888, 1868951172, 1868951460, 1868951748, 1868952049, 1868952353, 1868952635, 1868952656, 1868953019, 1868953040, 1868953403, 1868953424, 1868953787, 1868953808, 1868954171, 1868954192, 1868954566, 1868954587, 1868955124, 1868955416, 1868955700, 1868955988, 1868956276, 1868956564, 1868956856], 'e9in': [1862503479], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccc55', 'ndw_in': 0}, 'K_314e10': {'e8in': [1865718046], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_3582a0': {'e8in': [1865762733, 1865763153, 1865763205], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_34f730': {'e8in': [1865736952, 1865757674, 1865761751, 1865762840, 1865762987, 1865764584, 1865768336, 1865768557, 1865778103, 1866149471, 1866154358], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_34f6d0': {'e8in': [1864700656, 1865761739, 1865768323, 1865768544], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccc8b', 'ndw_in': 0}, 'K_358350': {'e8in': [1865762772, 1865762927], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_3926b0': {'e8in': [1865780223], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_355620': {'e8in': [1864882075, 1865634071, 1865752098, 1865753707, 1865757169, 1865758101, 1865758197, 1865773557], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_350bb0': {'e8in': [1865734793, 1865736658, 1865737949, 1865737984, 1865738045, 1865738080, 1865739481, 1865739545, 1865740527, 1865740610, 1865749164, 1865752268, 1865755589, 1865755964, 1865756652, 1865756748, 1865756828, 1865757804, 1865776695, 1865782467, 1865782484, 1865783191, 1865783223, 1865841118, 1865841131, 1865841396, 1865841933, 1865841966, 1865841999, 1865842032, 1865870758, 1865870792, 1865870826, 1865870863, 1865896584, 1865899523, 1865902278, 1866011240, 1866019034, 1866047902, 1866047912, 1866067303, 1866068711, 1866073064, 1866073656, 1866119683], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_34da80': {'e8in': [1865749184, 1865752288, 1865755609, 1865755984, 1865756672, 1865756768, 1865756848, 1865757824], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [1865772624], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_354fc0': {'e8in': [1864620722, 1864621568, 1864623712, 1864651568, 1864681984, 1864684880, 1864700214, 1865736692, 1865739202, 1865751721, 1865755162, 1865757904, 1865761963, 1865762274, 1865764919, 1865770604, 1865772548, 1865772828, 1865776755, 1865783811, 1865795926, 1865796395, 1865796771, 1865797247, 1865797538, 1865991681, 1866009794, 1866216462, 1866219235, 1866219955], 'e9in': [1864668035], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_34e6c0': {'e8in': [1865752386, 1865752711], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_34e720': {'e8in': [1865757353, 1865757458, 1865757474, 1865777323], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_358be0': {'e8in': [1864151281, 1864151451, 1865757506], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_356e50': {'e8in': [1865737995, 1865738091, 1865739506, 1865739570, 1865740656, 1865771989, 1865776706, 1865899534, 1866011251, 1866017148, 1866017641, 1866019045, 1866047994, 1866068639, 1866068771, 1866068833, 1866069114, 1866070126, 1866070427, 1866071178, 1866073674, 1866074299, 1866076049, 1866076097, 1866076221, 1866076706, 1866078785, 1866079179, 1866079306, 1866079375, 1866079457, 1866079892, 1866079967, 1866080022, 1866080381, 1866080459, 1866091231, 1866092069, 1866092488, 1866092554, 1866094097, 1866095028, 1866095095, 1866096097, 1866096145, 1866097420, 1866098032, 1866099290, 1866099425, 1866099560, 1866100224, 1866119897, 1866214406, 1866214765, 1866214929, 1866215357, 1866215456, 1866215645, 1866215841, 1866216236, 1866219454], 'e9in': [1865734805, 1866047398, 1866067316, 1866068724], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'K_350a70': {'e8in': [1864450866, 1864451045, 1864452130, 1864548042, 1865737932, 1865738028, 1865740931, 1865741033, 1865753368, 1865754044, 1865754111, 1865754316, 1865754396, 1865773697, 1865782290, 1865782450, 1865784978, 1865836967, 1866068105, 1866089152], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}, 'ALT_18cdd0': {'e8in': [1862435886], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [1863896288], 'jc_out': [1863896288], 'last': 'ret', 'last_out': None, 'next3': 'cca1cc', 'ndw_in': 0}, 'GET_18cde0': {'e8in': [1863895823], 'e9in': [], 'ie8': [], 'ie9': [], 'ijcc': [], 'dw': [], 'jt_out': [], 'jc_out': [], 'last': 'ret', 'last_out': None, 'next3': 'cccccc', 'ndw_in': 0}}
ALT_SITES = {1863896536: 'ALT_18cdd0 je→K_18cb00 内站 0x6f18cce0'}
B_W = {}
for m in re.finditer(r"^(B_\d\d) = (\[\n.*?\n\])$", open(PROBE_W, "rb").read().decode("utf-8"), re.S | re.M):
    B_W[m.group(1)] = [tuple(x) for x in ast.literal_eval(m.group(2))]
hs = open(HOSTS_RS, "rb").read().decode("utf-8")
ARMS_RS = {}
for m in re.finditer(r"id: (\d+),\s*arm: (0x6f[0-9a-f_]+),\s*host: (0x6f[0-9a-f_]+),\s*end: (0x6f[0-9a-f_]+),\s*insns: (\d+),\s*body_sha256: \"([0-9a-f]{64})\",\s*tail_pad_cc: (\d+),", hs):
    ARMS_RS[int(m.group(1))] = dict(arm=int(m.group(2).replace("_", ""), 16), host=int(m.group(3).replace("_", ""), 16), end=int(m.group(4).replace("_", ""), 16), insns=int(m.group(5)), sha=m.group(6), pad=int(m.group(7)))

# ======================= S1 体 SEQ/sha/尾垫/census 复钉 =======================
out("")
out("== S1 体 SEQ 全元组＋sha256＋尾垫＋E8/间接/ret/跳转 census（id0 真体 1＋id28 P3 1＋臂首批 24＋callee 新钉 %d＋第二入口/取值器 2） ==" % (len(BODIES_ORDER) - 28))
DECODED = {}
for key in BODIES_ORDER:
    B = BODIES[key]
    ins = walk_range(B["start"], B["end"])
    DECODED[key] = ins
    got = [(i.mnemonic, i.op_str) for i in ins]
    ok(got == B["seq"] and len(got) == B["n"], "S1 %s [0x%x,0x%x) SEQ %d 条全元组对拍＋尾指令 %s" % (key, B["start"], B["end"], B["n"], got[-1][0]))
    ok(seg_sha(ins) == B["sha"], "S1 %s 体字节 sha256 整流锚 %s…" % (key, B["sha"][:12]))
    ok(pad_after(B["end"]) == B["pad"], "S1 %s 真尾垫 %dcc [0x%x,0x%x)" % (key, B["pad"], B["end"], B["end"] + B["pad"]))
    e8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
    ind = [(i.address, i.op_str) for i in ins if i.mnemonic == "call" and not i.op_str.startswith("0x")]
    rets = [i.address for i in ins if i.mnemonic in ("ret", "retf")]
    jmp = [(i.address, i.mnemonic, int(i.op_str, 16)) for i in ins if (i.mnemonic.startswith("j") and i.op_str.startswith("0x"))]
    ok(e8 == B["e8"] and ind == B["ind"] and rets == B["rets"] and jmp == B["jmp"],
       "S1 %s census 恒等（E8 %d 站／间接 call %d／ret %d／直接跳转 %d）" % (key, len(e8), len(ind), len(rets), len(jmp)))
    out("  BODY %-10s [0x%08x,0x%08x) 0x%-4x n=%-3d pad=%-2d sha=%s E8=%d ind=%d rets=%s" % (
        key, B["start"], B["end"], B["end"] - B["start"], B["n"], B["pad"], B["sha"][:16], len(e8), len(ind), ",".join("0x%x" % r for r in rets)))

# ======================= S2 SEH 面（FUN_6f351690） =======================
out("")
out("== S2 SEH 面＝__ehhandler$ thunk〔GS 双复核〕→FuncInfo→MSVCR120!__CxxFrameHandler3 ==")
th = walk_range(SEH["thunk"], SEH["thunk_end"])
ok([(i.mnemonic, i.op_str) for i in th] == [tuple(x) for x in SEH["thunk_seq"]], "S2 thunk [0x6f8da1fb,0x6f8da223) SEQ %d 条全元组＋尾垫 %dcc" % (len(th), SEH["thunk_pad"]))
ok(pad_after(SEH["thunk_end"]) == SEH["thunk_pad"] and th[-1].mnemonic == "jmp" and th[-1].op_str == "0x%x" % SEH["dispatch"], "S2 thunk 尾 jmp 0x6f771234（共享 EH 分发 IAT thunk）")
ok(th[0].op_str == "edx, dword ptr [esp + 8]" and th[1].op_str == "eax, [edx + 0xc]", "S2 thunk 取 EstablisherFrame→[esp+8]·键=edx+0xc")
cookie_sites = [(i.address, i.op_str) for i in th if i.mnemonic == "call"]
ok(cookie_sites == [(0x6f8da20a, "0x6f771125"), (0x6f8da214, "0x6f771125")], "S2 thunk cookie 复核双 call 站 {0x6f8da20a/0x6f8da214}→0x6f771125")
ok(th[2].op_str == "ecx, dword ptr [edx - 0x20c]" and th[5].op_str == "ecx, dword ptr [edx - 4]", "S2 thunk 双副本读站 [edx-0x20c]（推入副本）＋[edx-4]（存入副本）")
ok(data[va2off(SEH["cookie_fn"]):va2off(SEH["cookie_fn"]) + 14].hex() == SEH["cookie_fn_bytes"] and SEH["cookie_fn_bytes"].startswith("3b0d74a7b66f"), "S2 0x6f771125＝__security_check_cookie（cmp ecx,[0x6fb6a774] 起 14B 钉）")
movs = [i for i in th if i.mnemonic == "mov" and i.op_str.startswith("eax, 0x")]
ok(len(movs) == 1 and int(movs[0].op_str.split(", ")[1], 16) == SEH["funcinfo"], "S2 thunk 尾 mov eax,<FuncInfo>＝0x6faf5ec0（push 值＝__ehhandler$ thunk 地址 0x6f8da1fb·非 FuncInfo·非 FuncInfo 表项）")
hdr = [u32a(va2off(SEH["funcinfo"] + 4 * k)) for k in range(8)]
ok(hdr == SEH["hdr"], "S2 FuncInfo@0x6faf5ec0 头 8 dword 钉 magic=%08x maxState=%d pUnwindMap=0x%x nTryBlocks=%d pTryBlockMap=%d nIPMapEntries=%d pIPtoStateMap=0x%x +28=0x%x" % tuple([hdr[0]] + hdr[1:3] + [hdr[3], hdr[4], hdr[5]] + [hdr[6], hdr[7]]))
ok(hdr[0] == 0x19930522 and hdr[1] == 1 and hdr[3] == 0 and hdr[5] == 0, "S2 FuncInfo＝空 unwind 帧（nTryBlocks=0·无 try/catch·nIP=0·仅 EH 链展开）")
ok(data[va2off(SEH["unwind"]):va2off(SEH["unwind"]) + 8].hex() == SEH["unwind_raw"] and hdr[2] == SEH["unwind"] and struct.unpack("<i", data[va2off(SEH["unwind"]):va2off(SEH["unwind"]) + 4])[0] == -1, "S2 unwind[0] action=-1（无 unwind 函数·次 dword 填充原样钉 %s）" % SEH["unwind_raw"])
ok(sec_of(SEH["funcinfo"]) == ".rdata" and data[va2off(SEH["dispatch"]):va2off(SEH["dispatch"]) + 6].hex() == SEH["dispatch_bytes"], "S2 0x6f771234＝6B ff25 IAT thunk→[0x6f94e480]（E-0278 注记〔BATTLE-CARRY9-EV 续棒二·R542 沿留③闭合〕join）")
ok(iat_name.get(SEH["iat_slot"]) == SEH["iat_name"] == "MSVCR120.dll!__CxxFrameHandler3", "S2 IAT 槽 0x6f94e480＝%s（导入表机读）" % SEH["iat_name"])
# 帧算术互证：F690 的登记节点/副本偏移 ↔ thunk 读站
f = DECODED["F690"]
i_lea = next(i for i in f if i.mnemonic == "lea" and i.op_str.startswith("eax, [ebp - ") and i.address < 0x6f3516c0)
frame = int(i_lea.op_str.split("ebp - ")[1].rstrip("]"), 16)   # 登记节点＝ebp-F（F=0xc＝EstablisherFrame edx 相对 ebp 的偏移·正数）
i_sub = next(i for i in f if i.mnemonic == "sub" and i.op_str.startswith("esp, "))
loc = int(i_sub.op_str.split(", ")[1], 16)
pushes = [i for i in f if i_lea.address < 0 and False]  # 占位（下方按序重算）
n_push = 0
for i in f:
    if i.address <= i_sub.address: continue
    if i.address >= i_lea.address: break
    if i.mnemonic == "push": n_push += 1
pushed_off = frame + loc + 4 * n_push
th_push = int(th[2].op_str.split("edx - ")[1].rstrip("]"), 16)    # thunk [edx-0x20c]＝推入副本（edx=ebp-0xc）
th_store = int(th[5].op_str.split("edx - ")[1].rstrip("]"), 16)   # thunk [edx-4]＝存入副本 [ebp-0x10]
i_store = next(i for i in f if i.mnemonic == "mov" and i.op_str == "dword ptr [ebp - 0x10], eax")
ok(frame == 0xc and pushed_off == th_push + frame and th_store + frame == 0x10, "S2 帧算术互证＝登记节点 ebp-0xc·推入副本 [ebp-0x%x]＝thunk [edx-0x20c]·存入副本 [ebp-0x10]＝thunk [edx-4]" % pushed_off)
state_writes = [(i.address, i.op_str) for i in f if i.mnemonic == "mov" and i.op_str.startswith("dword ptr [ebp - 4], ")]
ok(state_writes == [(0x6f35176d, "dword ptr [ebp - 4], 0"), (0x6f3518b8, "dword ptr [ebp - 4], 0xffffffff")], "S2 state 写站双 {0x6f35176d=0 进入〔消息 ctor 后〕/0x6f3518b8=-1 复位〔玩家聊天事件后〕}＝CNetMessageGameChat 生存期护栏（trylevel）")
i_vt = next(i for i in f if i.mnemonic == "mov" and i.op_str == "dword ptr [ebp - 0x1f8], 0x6f95214c")
ok(i_vt.address == 0x6f3518bf and SEH["refcnt_vt"] == 0x6f95214c, "S2 生存期尾基类 vt 重盖站 0x6f3518bf（→0x6f95214c .?AVTRefCnt@@ E-0313 join）")
ok(u32a(va2off(SEH["msg_vt"])) == SEH["msg_vt0"], "S2 消息 ctor 写 vt 0x6f986fa4 slot0=0x%x" % SEH["msg_vt0"])

# ======================= S3 语义站钉 =======================
out("")
out("== S3 语义站钉（%d 枚·手写站经生成期校验·运行期逐条对 Game.dll） ==" % len(PINS))
out("  注记三类＝库内身份 join（标 E-ID/eXXXX）／用法推断（标〔语义名待钉〕或未标 E-ID 的语义词＝按调用形推断·非库内事实）／纯机读描述")
by_key = {}
for key, idx, addr, mn, ops, tag in PINS:
    by_key.setdefault(key, []).append((idx, addr, mn, ops, tag))
for key in BODIES_ORDER:
    pins = by_key.get(key)
    if not pins: continue
    B = BODIES[key]
    ins = walk_range(B["start"], B["end"])
    bad = []
    for idx, addr, mn, ops, tag in pins:
        i = ins[idx]
        if i.address != addr or i.mnemonic != mn or i.op_str != ops:
            bad.append((idx, hex(addr), i.address, i.mnemonic, i.op_str))
    ok(not bad, "S3 %s 站钉 %d 枚全符（idx↔地址↔助记符↔操作数）%s" % (key, len(pins), (" 差异:%r" % bad[:3]) if bad else ""))
    for idx, addr, mn, ops, tag in pins:
        out("  PIN %-10s #%-3d 0x%08x %-7s %-40s %s" % (key, idx, addr, mn, ops, tag))
pin_addrs = set(p[2] for p in PINS)
body_addrs = set(i.address for key in BODIES_ORDER for i in DECODED[key])
ok(pin_addrs <= body_addrs, "S3 站钉地址全集 ⊆ 体指令起点集（零站址串位）")

# ======================= S4 串锚 =======================
out("")
out("== S4 串锚（.rdata C 串机读） ==")
for va, txt in STRS:
    ok(cstr(va) == txt, "S4 0x%x=%r" % (va, txt))

# ======================= S5 导入 thunk 名 =======================
out("")
out("== S5 导入 thunk 名（体内 call 靶 FF 25 形·导入表机读） ==")
for t, nm in IMPORTS:
    ok(thunk_name(t) == nm, "S5 thunk 0x%x＝%s" % (t, nm))

# ======================= S6 斜杠命令表 =======================
out("")
out("== S6 FUN_6f354700 斜杠命令名表 0x6f98b480〔8×{名串,长度上限}〕＋跳表 0x6f3549a4 ==")
for va, nptr, mx, nm in SLASH:
    a, m = struct.unpack("<II", data[va2off(va):va2off(va) + 8])
    ok(a == nptr and m == mx and cstr(nptr) == nm, "S6 表项 0x%x＝{0x%x %r, 上限 0x%x}" % (va, nptr, nm, mx))
kp = DECODED["K_354700"]
ok(kp[47].op_str == "dword ptr [esi*4 + 0x6f3549a4]" and kp[-1].address == 0x6f35499f and kp[-1].size == 3 and kp[-1].mnemonic == "ret" and kp[-1].op_str == "4", "S6 体尾 ret 4@0x6f35499f..0x6f3549a2（extent [0x6f354700,0x6f3549a2)·2A2B/%d 条＝首 ret 0x6f354730 非真尾·真尾＝第 7 ret·后随 2B 热补丁垫）" % len(kp))
ok(data[va2off(0x6f3549a2):va2off(0x6f3549a2) + 2].hex() == "8bff" and pad_after(0x6f3549a2) == 0, "S6 真尾后 2B 热补丁垫 mov edi,edi [0x6f3549a2,0x6f3549a4)（非 CC 垫）＝跳表紧邻")
ok([u32a(va2off(0x6f3549a4 + 4 * k)) for k in range(8)] == SLASH_JMP, "S6 跳表 8 项＝%s" % ",".join("0x%x" % v for v in SLASH_JMP))
ok(pad_after(0x6f3549c4) == 12 and data[va2off(0x6f3549d0)] == 0x55, "S6 跳表后 12cc 垫→0x6f3549d0 次体序言 55（真尾判据·表非指令）")

# ======================= S7 四臂分发实参 =======================
out("")
out("== S7 暂停/恢复分发体 FUN_6f354240 四臂调用实参（cmd_observer.rs「调用方实参未证·沿留 1」四臂面闭合） ==")
DISPATCH_EXPECT = {
    "A3": (["0", "0", "1", "eax", "1"], "(pause=1, sender=[evt+0x15] 槽字节, apply_ui=1, 0, write_0260=0)"),
    "A4": (["0", "0", "1", "eax", "0"], "(pause=1, sender=[evt+0x15] 槽字节, apply_ui=0, 0, write_0260=0)"),
    "A5": (["0", "0", "1", "0xff", "0"], "(pause=0, sender=0xff 本机 UI, apply_ui=1, 0, write_0260=0)"),
    "A12": (["0", "0", "1", "esi", "0"], "(pause=0, sender=esi 转换槽, apply_ui=1, 0, write_0260=0)"),
}
for aid, csite, pushes in DISPATCH:
    ins = DECODED[aid]
    ci = next(k for k, i in enumerate(ins) if i.address == csite)
    got = [(k, i.op_str) for k, i in enumerate(ins) if ci - 8 <= k < ci and i.mnemonic == "push"]
    exp_ops = DISPATCH_EXPECT[aid][0]
    ok(got == pushes and [x[1] for x in pushes] == exp_ops and ins[ci].op_str == "0x6f354240",
       "S7 %s 站 0x%x 前五 push（程序序）＝%s ⇒ 栈参 param_1..5 %s" % (aid, csite, exp_ops, DISPATCH_EXPECT[aid][1]))

# ======================= S8 速度三臂位级 =======================
out("")
out("== S8 速度族三臂（id7 档设定 clamp／id8 档+1／id9 档−1）位级 ==")
a7 = DECODED["A7"][15:25]
ok([(i.mnemonic, i.op_str) for i in a7] == [("mov", "eax, dword ptr [ebp + 8]"), ("xor", "cl, cl"), ("mov", "al, byte ptr [eax + 0x18]"), ("cmp", "cl, al"), ("mov", "ecx, 2"), ("sbb", "dl, dl"), ("and", "dl, al"), ("cmp", "dl, cl"), ("movzx", "eax, dl"), ("cmovb", "ecx, eax")], "S8 id7 min 块 10 条机读（a7[15:25]）")
def a7_eval(b):
    al = b; cl = 0
    cf = cl < al                    # cmp cl, al
    ecx = 2; cl = 2                 # mov ecx, 2
    dl = (0 - cf) & 0xff            # sbb dl, dl
    dl &= al                        # and dl, al
    cf = dl < cl                    # cmp dl, cl
    eax = dl                        # movzx eax, dl
    if cf: ecx = eax                # cmovb ecx, eax
    return ecx & 0xff               # movzx eax, cl
ok(all(a7_eval(b) == min(b, 2) for b in range(256)), "S8 id7 位级 oracle：256 值全等于 min(b,2)")
lock_sites = sorted((i.address for key in ("A7", "A8", "A9") for i in DECODED[key] if i.mnemonic == "test" and i.op_str == "dword ptr [eax + 0x38], 0x4000"))
ok(lock_sites == [0x6f351f61, 0x6f351fba, 0x6f35200a] and all(next(j for j in DECODED[k] if j.address == s + 7).mnemonic == "ja" for k, s in (("A7", 0x6f351f61), ("A9", 0x6f351fba), ("A8", 0x6f35200a))), "S8 MAP_LOCK_SPEED 门 test [session+0x38],0x4000＋ja 三站 {0x6f351f61/0x6f351fba/0x6f35200a}（E-0328 join）")
tier_reads = sorted((i.address, key) for key in ("A8", "A9") for i in DECODED[key] if i.mnemonic == "mov" and i.op_str == "al, byte ptr [ecx + 0x47]")
ok([a for a, _ in tier_reads] == [0x6f351fd8, 0x6f352028], "S8 档缓存读站 [session+0x47] 双 {id9@0x6f351fd8/id8@0x6f352028}（E-0231 §10 join）")
ok(DECODED["A8"][13].op_str == "al, 2" and DECODED["A8"][14].mnemonic == "jae" and DECODED["A8"][15].mnemonic == "inc" and DECODED["A9"][13].mnemonic == "test" and DECODED["A9"][14].mnemonic == "je" and DECODED["A9"][15].mnemonic == "dec", "S8 id8＝t<2 则 t+1／id9＝t≠0 则 t−1（上界 2·下界 0）")
ok(all(any(i.mnemonic == "call" and i.op_str == "0x6f212450" for i in DECODED[k]) for k in ("A7", "A8", "A9")) and all(any(i.mnemonic == "call" and i.op_str == "0x6f30e910" for i in DECODED[k]) and any(i.mnemonic == "call" and i.op_str == "0x6f30e9a0" for i in DECODED[k]) for k in ("A7", "A8", "A9")), "S8 三臂共 callee＝0x6f212450 档核＋0x6f30e910 对局活＋0x6f30e9a0 在局门（各恰 1）")
for k in ("A10", "A11"):
    tg = sorted(set(t for _, t in BODIES[k]["e8"]))
    ok(tg == [0x6f30e420, 0x6f30f910, 0x6f355620, 0x6f3bae40], "S8 %s 加/减速支 callee 集＝{读取体/setter/通知门/通知体}（E-0231 join）" % k)

# ======================= S9 模式键模板段 =======================
out("")
out("== S9 模式键模板臂 {21,22,23,24,27,31,32} 公共谓词＋施加段 9 条归一恒等（je/jne 同靶 L 归一·call 靶绝对值保持） ==")
EP9 = bytes.fromhex("b8010000005e5dc20400")   # mov eax,1; pop esi; pop ebp; ret 4
def norm9(key, i0):
    ins = DECODED[key][i0:i0 + 9]
    jt = set(int(i.op_str, 16) for i in ins if i.mnemonic.startswith("j") and i.op_str.startswith("0x"))
    assert len(jt) == 1, (key, jt)
    L = jt.pop()
    res = [((i.mnemonic, "@L") if (i.mnemonic.startswith("j") and i.op_str.startswith("0x")) else (i.mnemonic, i.op_str)) for i in ins]
    return res, L, ins[-1].address + ins[-1].size
heads = {k: norm9(k, i0) for k, i0 in TEMPL}
ref = heads["A21"][0]
ok(all(heads[k][0] == ref for k in heads), "S9 七体公共段 9 条归一恒等＝push [esi+0x210]→0x6f350bb0→空门 je L→[evt+0x10]==4 门 jne L→0x6f34da80(esi)（两门同靶 L）")
out("  COMMON9 %s" % " ; ".join("%s %s" % t for t in ref))
for k in ("A21", "A22", "A23", "A24", "A27"):
    res, L, after_call = heads[k]
    ok(L == after_call + 10 and data[va2off(after_call):va2off(after_call) + 10] == EP9, "S9 %s 条件体后随返 1 定式 10B@0x%x（直落返 1）·L=0x%x＝其后臂专属续体" % (k, after_call, L))
for k in ("A31", "A32"):
    res, L, after_call = heads[k]
    ok(L == after_call and data[va2off(L):va2off(L) + 10] == EP9 and L + 10 == BODIES[k]["end"], "S9 %s L=0x%x＝返 1 定式 10B 本址＝函数尾（条件不成立亦返 1）" % (k, L))
def _jout(k, i):
    return i.mnemonic.startswith("j") and i.op_str.startswith("0x") and not (DECODED[k][0].address <= int(i.op_str, 16) < DECODED[k][-1].address + DECODED[k][-1].size)
ok(all(not _jout(k, i) for k in heads for i in DECODED[k]), "S9 七体全部直接跳转目标落本体内（单臂进入·零外跳）")
for k, i0 in TEMPL:
    ins = DECODED[k]
    ok(sum(1 for i in ins if i.mnemonic == "cmp" and i.op_str == "dword ptr [eax + 0x10], 4") == 1 and sum(1 for i in ins if i.mnemonic == "call" and i.op_str == "0x6f34da80") == 1 and sum(1 for i in ins if i.mnemonic == "call" and i.op_str == "0x6f350bb0") == 1, "S9 %s 三锚各恰 1＝[evt+0x10]==4 门＋0x6f350bb0＋0x6f34da80" % k)
for k in ("A31", "A32"):
    ins = DECODED[k]
    ok(ins[4].op_str == "dword ptr [esi + 0x1ac], 0" and ins[5].mnemonic == "jne" and int(ins[5].op_str, 16) == ins[10].address and ins[6].mnemonic == "xor" and ins[6].op_str == "eax, eax" and ins[9].mnemonic == "ret", "S9 %s 前置门 [CGameUI+0x1ac]==0→返 0（ResumeB 读域·转发门块同域）" % k)

# ======================= S10 定时器句柄族 =======================
out("")
out("== S10 定时器句柄族 {id16 全配对重布防/id18 释放半边}＋[CGameUI+0x248] 槽 ==")
a16 = DECODED["A16"]; a18 = DECODED["A18"]
w248 = sorted((i.address, i.op_str) for k in ("A16", "A18") for i in DECODED[k] if "+ 0x248]" in i.op_str)
ok(w248 == [(0x6f353283, "ecx, dword ptr [esi + 0x248]"), (0x6f353292, "dword ptr [esi + 0x248], 0"), (0x6f3532c3, "ecx, dword ptr [esi + 0x248]"), (0x6f3532d2, "dword ptr [esi + 0x248], 0"), (0x6f3532f0, "dword ptr [esi + 0x248], eax")], "S10 [+0x248] 读 2/清 2/写柄 1 站全表（地址序＝id18 读/清在前·id16 读/清/写在后）")
ok(a16[9].op_str == "dword ptr [esp], 0x40800000" and a16[10].op_str == "ecx, 0x6f358090" and a16[11].op_str == "0x6f057d50" and a16[7].mnemonic == "push" and a16[8].op_str == "edx, edx", "S10 id16 重布防＝0x6f057d50(ecx=island3 0x6f358090, edx=0, {4.0f})→[+0x248]（E-0340 island3 join）")
ok(a18[4].mnemonic == "je" and int(a18[4].op_str, 16) == a18[10].address and a18[9].mnemonic == "ret" and a18[15].mnemonic == "ret", "S10 id18 双出口：柄在→杀柄清槽 ret 4@0x%x／柄空→0x6f34e720(this,0) ret 4@0x%x" % (a18[9].address, a18[15].address))
k6 = DECODED["K_34e6c0"]; k7 = DECODED["K_34e720"]
ok(len(k6) == len(k7) == 30, "S10 0x6f34e6c0/0x6f34e720 等长 30 条（孪生对前提）")
def _twin_norm(i):
    # 孪生对拍判据＝跳转按位移归一（站址位移伪差·lesson R520）·call 靶绝对值保持·槽偏移归一
    ops = i.op_str
    if i.mnemonic.startswith("j") and ops.startswith("0x"):
        ops = "rel%+d" % (int(ops, 16) - i.address)
    return (i.mnemonic, ops.replace("0x230", "SLOT").replace("0x234", "SLOT"))
diff = [(hex(k6[n].address), k6[n].mnemonic, k6[n].op_str, k7[n].op_str) for n in range(len(k6)) if _twin_norm(k6[n]) != _twin_norm(k7[n])]
ok(not diff, "S10 孪生对 30 条归一恒等·仅槽偏移 0x230↔0x234（跳转按位移归一·call 靶恒等）" + ("" if not diff else " 差异:%r" % diff[:4]))
rawdiff = [n for n in range(len(k6)) if k6[n].bytes != k7[n].bytes]
ok(len(rawdiff) >= 1 and all(k6[n].mnemonic == k7[n].mnemonic for n in rawdiff), "S10 原字节差 %d 站全为同助记符站（槽偏移 imm 字节差）" % len(rawdiff))
out("  TWIN rawdiff idx=%s sites=%s" % (rawdiff, [hex(k6[n].address) for n in rawdiff]))

# ======================= S11 三方互证 =======================
out("")
out("== S11 三方互证＝Game.dll 机读 ↔ 批 w 探针源 B_NN ↔ R493 登记表 hosts.rs ARMS ==")
ok(len(ARMS_RS) == 33 and len(B_W) == 30, "S11 登记表 33 项＋批 w B_NN 30 列表解析")
tot = 0
for i in range(1, 33):
    if i in (28, 30): continue
    a = ARMS_RS[i]
    ins = walk_range(a["host"], a["end"])
    seq = [(x.mnemonic, x.op_str) for x in ins]
    ok(seq == B_W["B_%02d" % i] and len(ins) == a["insns"] and seg_sha(ins) == a["sha"] and pad_after(a["end"]) == a["pad"], "S11 id%d 机读≡B_%02d≡hosts.rs（%d 条·sha·尾垫 %d）" % (i, i, a["insns"], a["pad"]))
    tot += len(ins)
    if ("A%d" % i) in BODIES:
        ok(seq == BODIES["A%d" % i]["seq"], "S11 id%d ≡ 本探针 BODIES 首批" % i)
ok(tot == 911, "S11 30 臂合计 911 条（批 w join）")
ok(BODIES["F690"]["n"] == 215 and ARMS_RS[0]["host"] == 0x6f351690 and ARMS_RS[0]["end"] == 0x6f351974 and seg_sha(DECODED["F690"]) == ARMS_RS[0]["sha"] and ARMS_RS[0]["pad"] == 12, "S11 id0 真体 ≡ hosts.rs（215 条·sha·尾垫 12）")
b1 = sum(BODIES["A%d" % i]["n"] for i in BATCH1)
ln_ = sum(ARMS_RS[i]["insns"] for i in LEFT)
ok(b1 == 496 and ln_ == 415 and b1 + ln_ == 911 and sorted(BATCH1 + LEFT) == [i for i in range(1, 33) if i not in (28, 30)], "S11 首批 24 体 496 条＋余批 6 体 415 条＝911（partition 恒等）")

# ======================= S12 仅 extent 面与汇总 =======================
out("")
out("== S12 仅 extent＋census 面（own-body SEQ 沿留·在档 join）与汇总 ==")
for key, s, en, n, sha, pad, e8, note in EXT:
    ins = walk_range(s, en)
    ok(len(ins) == n and seg_sha(ins) == sha and pad_after(en) == pad and [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")] == e8, "S12 %s [0x%x,0x%x) %d 条·E8 %d 站＝%s" % (key, s, en, n, len(e8), note))
callee_total = sum(BODIES[k]["n"] for k in BODIES_ORDER if BODIES[k]["group"] == "callee")
ok(callee_total == 1178 and len([k for k in BODIES_ORDER if BODIES[k]["group"] == "callee"]) == 35, "S12 callee 新钉 %d 体合计 %d 条" % (35, callee_total))
grand = sum(BODIES[k]["n"] for k in BODIES_ORDER)
alt_total = sum(BODIES[k]["n"] for k in BODIES_ORDER if BODIES[k]["group"] == "alt")
ok(grand == 215 + 496 + callee_total + 49 + alt_total, "S12 SEQ 六类合计 215+496+%d+49+%d=%d" % (callee_total, alt_total, grand))
ok(alt_total == 6 and BODIES["P3"]["n"] == 49 and BODIES["P3"]["group"] == "id28", "S12 第二入口/取值器 2 体合计 6 条＋id28 P3 49 条")

# ======================= S13 体界三通道 =======================
out("")
out("== S13 体界三通道＝全 .text E8/E9/jcc rel32 索引↔非 .text dword 索引（条件跳转靶域内／外部零入引除声明第二入口／尾指令 ret|尾跳 jmp） ==")
E8X = {}; E9X = {}; JCCX = {}
def _build(tag, table):
    pos = 0
    while True:
        j = tbody.find(tag, pos)
        if j < 0 or j + 6 > len(tbody): break
        if tag == b"\x0f":
            op = tbody[j + 1]
            if not (0x80 <= op <= 0x8f):
                pos = j + 1; continue
            site = TEXT_VA0 + j; tgt = site + 6 + struct.unpack("<i", tbody[j + 2:j + 6])[0]
        else:
            site = TEXT_VA0 + j; tgt = site + 5 + struct.unpack("<i", tbody[j + 1:j + 5])[0]
        table.setdefault(tgt, []).append(site); pos = j + 1
_build(b"\xe8", E8X); _build(b"\xe9", E9X); _build(b"\x0f", JCCX)
DWX = {}
for nm, sva, vsz, ro, rsz in secs:
    if nm == ".text" or rsz == 0: continue
    for k, v in enumerate(struct.unpack_from("<%dI" % (rsz // 4), data, ro)):
        DWX.setdefault(v, []).append((nm, image_base + sva + 4 * k))
ok(len(E8X) > 1000 and len(E9X) > 100, "S13 索引建立（E8 靶 %d／E9 靶 %d／jcc 靶 %d／dword 靶 %d）" % (len(E8X), len(E9X), len(JCCX), len(DWX)))
for key in BODIES_ORDER:
    B = BODIES[key]; s, en, ins = B["start"], B["end"], DECODED[key]
    bnd = BOUND[key]
    e8in = sorted(E8X.get(s, [])); e9in = sorted(E9X.get(s, []))
    ie8 = sorted(x for tgt, ss in E8X.items() if s < tgt < en for x in ss if not (s <= x < en))
    ie9 = sorted(x for tgt, ss in E9X.items() if s < tgt < en for x in ss if not (s <= x < en))
    ijcc = sorted(x for tgt, ss in JCCX.items() if s < tgt < en for x in ss if not (s <= x < en))
    dw = sorted(DWX.get(s, []))
    jt_out = sorted(set(int(i.op_str, 16) for i in ins[:-1] if i.mnemonic.startswith("j") and i.op_str.startswith("0x") and not (s <= int(i.op_str, 16) < en)))
    jc_out = sorted(set(int(i.op_str, 16) for i in ins if i.mnemonic.startswith("j") and i.mnemonic != "jmp" and i.op_str.startswith("0x") and not (s <= int(i.op_str, 16) < en)))
    last = ins[-1]
    last_out = int(last.op_str, 16) if (last.mnemonic.startswith("j") and last.op_str.startswith("0x")) else None
    got = dict(e8in=e8in, e9in=e9in, ie8=ie8, ie9=ie9, ijcc=ijcc, dw=dw, jt_out=jt_out, jc_out=jc_out,
               last=last.mnemonic, last_out=last_out, next3=data[va2off(en):va2off(en) + 3].hex())
    ok(got == {k: bnd[k] for k in got}, "S13 %s 体界恒等 [0x%x,0x%x) 尾=%s 外入 E8=%d E9=%d 体内站外引 jcc=%d dw=%d 条件外跳=%d" % (
        key, s, en, last.mnemonic, len(e8in), len(e9in), len(ijcc), len(dw), len(jc_out)))
    ok(ie8 == [] and ie9 == [], "S13 %s 外部 E8/E9 入体内站＝0（零直调中段）" % key)
    ok(all(x in ALT_SITES for x in ijcc) and (jc_out == [] or key == "ALT_18cdd0"), "S13 %s 外部 jcc 入体内站⊆声明第二入口＋条件跳转靶全在体内" % key)
    ok(last.mnemonic in ("ret", "jmp") and ((last.mnemonic == "ret") == (last_out is None)), "S13 %s 尾指令 %s%s（ret 形／尾 jmp 靶%s）" % (key, last.mnemonic, "" if last_out is None else "→0x%x" % last_out, "体内合并点" if (last_out is not None and s <= last_out < en) else ("体外尾调" if last_out is not None else "")))
    out("  BOUND %-10s E8in=%s E9in=%s ijcc=%s dw=%s jt_out=%s jc_out=%s next=%s" % (
        key, [hex(x) for x in e8in], [hex(x) for x in e9in], [hex(x) for x in ijcc], ["%s:0x%x" % t for t in dw], [hex(x) for x in jt_out], [hex(x) for x in jc_out], got["next3"]))
ok(BOUND["K_18cb00"]["ijcc"] == [0x6f18cdd8] and BOUND["ALT_18cdd0"]["jc_out"] == [0x6f18cce0] and all(BOUND[k]["ijcc"] == [] for k in BODIES_ORDER if k != "K_18cb00"), "S13 全体唯一外部入引＝0x6f18cdd8（ALT_18cdd0 je→0x6f18cce0∈K_18cb00 [0x6f18cb00,0x6f18cd06)）")

# ======================= S14 R493 U4 补钉＝id0 ret 站址＋id28（P3）E8 站址 =======================
out("")
out("== S14 R493 U4 补钉＝id0 宿主唯一 ret 站＋id28（P3）E8 恰 3 站站址 ==")
ok(BODIES["F690"]["rets"] == [0x6f3518f6] and DECODED["F690"][177].mnemonic == "ret" and DECODED["F690"][177].op_str == "4" and DECODED["F690"][-1].mnemonic == "jmp" and DECODED["F690"][-1].op_str == "0x6f351853", "S14 id0 宿主 FUN_6f351690 唯一 ret 站＝ret 4@0x6f3518f6（idx 177）；体尾＝jmp 0x6f351853@0x6f35196f（case 0 支尾跳合并点）")
ok(BODIES["P3"]["e8"] == [(0x6f351ca9, 0x6f354fc0), (0x6f351d22, 0x6f356bf0), (0x6f351d34, 0x6f356900)] and len(BODIES["P3"]["ind"]) == 6 and BODIES["P3"]["rets"] == [0x6f351ca4, 0x6f351d3f], "S14 id28（P3）体内 E8 恰 3 站 {0x6f351ca9→0x6f354fc0／0x6f351d22→0x6f356bf0／0x6f351d34→0x6f356900}＋间接 call 6＋ret 4 站 {0x6f351ca4/0x6f351d3f}（R493 沿留④『id28（P3）E8 站址在档未钉』补钉）")
ok(BOUND["P3"]["e9in"] == [0x6f3519f3] and BOUND["P3"]["e8in"] == [], "S14 id28 进入通道＝E8 恰 0＋E9 恰 1 站 0x6f3519f3（臂块 id28 尾跳·批 v JUMPTBL[28]=0x6f3519ef 臂起）")
PROBE_V = os.path.join(HERE, "probe_e246v_runaway_ev.py")
mv = re.search(r"^DISP_6f3519c0_P3 = (\[\n.*?\n\])$", open(PROBE_V, "rb").read().decode("utf-8"), re.S | re.M)
P3_V = [tuple(x) for x in ast.literal_eval(mv.group(1))]
jt_v = ast.literal_eval(re.search(r"^JUMPTBL = (\[.*?\])$", open(PROBE_V, "rb").read().decode("utf-8"), re.M).group(1))
ok(len(jt_v) == 33 and int(jt_v[28], 16) == 0x6f3519ef and 0x6f3519ef <= 0x6f3519f3 < 0x6f3519f8, "S14 批 v 探针源 JUMPTBL[28]＝0x6f3519ef（id28 臂起·9B 臂块 [0x6f3519ef,0x6f3519f8)·尾跳站 0x6f3519f3∈臂块）")
ok([(i.mnemonic, i.op_str) for i in DECODED["P3"]] == P3_V and seg_sha(DECODED["P3"]) == "30bcb9573153b2ca7a45191e70106a394914e71514a0f8153e20656100e4760b", "S14 id28（P3）≡批 v 探针源 DISP_6f3519c0_P3 49 条全元组＋体 sha256 30bcb957…760b（批 v S2 join）")
ok(BODIES["ALT_18cdd0"]["seq"][0][1] == "dword ptr [0x6fb689cc], ecx" and BOUND["ALT_18cdd0"]["e8in"] == [0x6f02842e] and BOUND["GET_18cde0"]["e8in"] == [0x6f18cb0f] and BODIES["GET_18cde0"]["seq"] == [("mov", "eax, dword ptr [0x6fb689cc]"), ("ret", "")], "S14 全局 0x6fb689cc 写壳 0x6f18cdd0〔E8 恰 1 站 0x6f02842e〕＋取值器 0x6f18cde0〔E8 恰 1 站 0x6f18cb0f∈K_18cb00 体内〕")
kcb = DECODED["K_18cb00"]
ok(0x6f18cb00 <= 0x6f18cb0f < 0x6f18cd06 and any(i.address == 0x6f18cb0f and i.op_str == "0x6f18cde0" for i in kcb), "S14 K_18cb00 体内站 0x6f18cb0f call 0x6f18cde0（取值器唯一直调方）")

# ======================= S15 库内 join 坐实＝批 u/v 缝合假界＋Cheat thunk＋callee 真界 =======================
out("")
out("== S15 库内 join 坐实＝批 w 勘正候选①②（批 u/v『FUN_6f351690 0x32A/243』合并窗＋站 0x6f35199c 归属）机读坐实＋Cheat thunk＋两 callee 真界 ==")
mg = data[va2off(0x6f351690):va2off(0x6f3519ba)]
ok(len(mg) == 0x32a and hashlib.sha256(mg).hexdigest() == "51890878216d212e7d335cf95d25c8a8fcb1587771c41d061ea69e04855b1940", "S15 批 u/v 所钉 [0x6f351690,0x6f3519ba) 0x32A 体 sha256 51890878…1940 机读复现＝真体 [0x6f351690,0x6f351974) 0x2E4/215＋尾垫 12cc＋FUN_6f351980 0x3A/16 的合并区间（非单函数·批 w 勘正候选①机读坐实）")
i30 = walk_range(0x6f351980, 0x6f3519ba)
ok(len(i30) == 16 and i30[-1].mnemonic == "ret" and i30[-1].op_str == "4" and i30[-1].address == 0x6f3519b7 and pad_after(0x6f3519ba) == 6 and data[va2off(0x6f351974):va2off(0x6f351980)] == b"\xcc" * 12, "S15 FUN_6f351980 [0x6f351980,0x6f3519ba) 16 条·ret 4@0x6f3519b7·尾垫 6cc（F690 真体尾垫 12cc [0x6f351974,0x6f351980) 之后）")
ok(ARMS_RS[30]["host"] == 0x6f351980 and ARMS_RS[30]["end"] == 0x6f3519ba and ARMS_RS[30]["insns"] == 16 and ARMS_RS[30]["sha"] == seg_sha(i30), "S15 R493 登记表 id30 行（host 0x6f351980／end 0x6f3519ba／16 条／体 sha256 %s…）↔ 本探针 FUN_6f351980 机读恒等" % seg_sha(i30)[:12])
ok(i30[7].address == 0x6f35199c and i30[7].mnemonic == "mov" and i30[7].op_str == "dword ptr [ecx + 0x180], eax" and i30[1].mnemonic == "cmp" and i30[1].op_str == "dword ptr [ecx + 0x180], 2" and i30[0].mnemonic == "xor" and i30[4].mnemonic == "sete" and i30[5].mnemonic == "add" and i30[5].op_str == "eax, 3", "S15 站 0x6f35199c＝mov [ecx+0x180],eax（idx 7）＝[CGameUI+0x180]←3+([+0x180]==2)·读门 0x6f351982 cmp [+0x180],2（批 w 勘正候选②机读坐实＝批 t⑤『写站宿主 FUN_6f351690 @0x6f35199c』真宿主为 FUN_6f351980·站∉F690 真体）")
ok(data[va2off(0x6f179c60):va2off(0x6f179c60) + 5] == bytes.fromhex("e9cbf5ffff") and 0x6f179c60 + 5 + struct.unpack("<i", data[va2off(0x6f179c61):va2off(0x6f179c65)])[0] == 0x6f179230, "S15 0x6f179c60＝e9 cb f5 ff ff→0x6f179230（E-0328 Cheat native 落点·单指令 thunk·F690 站 0x6f3516f2 的 call 靶）")
i2a = walk_range(0x6f2a2300, 0x6f2a23c7)
ok(len(i2a) == 69 and i2a[-1].mnemonic == "ret" and i2a[-1].op_str == "8" and i2a[-1].address == 0x6f2a23c4 and [i.address for i in i2a if i.mnemonic == "ret"] == [0x6f2a233a, 0x6f2a23c4], "S15 FUN_6f2a2300 [0x6f2a2300,0x6f2a23c7) 199B/69 条·ret 8×2 {0x6f2a233a 早退／0x6f2a23c4 尾}＝E-0294『换行格式化 199B/69 条·ret 8』机读对合")
x60 = walk_range(0x6f392060, 0x6f392136)
ok(len(x60) == 69 and x60[-1].mnemonic == "ret" and x60[-1].op_str == "4" and x60[-1].address == 0x6f392133 and [i.address for i in x60 if i.mnemonic == "ret"] == [0x6f3920c6, 0x6f392133], "S15 FUN_6f392060 [0x6f392060,0x6f392136) 214B/69 条·ret 4×2 {0x6f3920c6／0x6f392133}＝e0333⑦『214B』字节数对合（其区间尾记法 0x6f392135 勘正候选＝ret 4 三字节·右界 0x6f392136）")

digest = hashlib.sha256(("\n".join(lines) + "\n").encode("utf-8")).hexdigest()
out("")
out("PASS=%d" % npass)
out("summary digest sha256=%s" % digest)
text = ("\n".join(lines) + "\n").encode("utf-8")
if MODE == "--write":
    if os.path.exists(SUMMARY):
        old = open(SUMMARY, "rb").read()
        if old != text:
            print("SUMMARY MISMATCH vs existing file — not overwriting (exit 2)")
            sys.exit(2)
        print("SUMMARY EXISTS IDENTICAL")
    else:
        open(SUMMARY, "wb").write(text)
        print("SUMMARY WRITTEN %d bytes" % len(text))
else:
    old = open(SUMMARY, "rb").read()
    if old != text:
        print("CHECK MISMATCH")
        sys.exit(1)
    print("CHECK SAME")
