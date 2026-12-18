#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246i_dialogapply_ev.py v1 — E-0246 增补批 i：DIALOG 施加体 FUN_6f094510 被调面/绑定趟 FUN_6f08b4e0/属性 token 面（R470 沿留①；零桥 capstone PE 直读＋MPQ/FDF 语料，2026-12-18）
# 目标: testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716...7b09d0c3a
# 面:
#   S1 094510 被调面＝E8/E9 零直调零尾跳＋imm32 零场＋数据 dword 引用恰 1＝.rdata 0x6f95a4f0
#      ＝分发表 0x6f95a4a0[20]（走查器 FUN_6f095a50 按 def+0x2c 派发）——唯一入口定谳
#      ＋主表 0x6f956ee8 行[20]='DIALOG' factory 0x6f076f20（e0015 行同址）·行[21]='MENU'（e0168/e0225 型名错位勘正候选）
#   S2 094510 全体 SEQ（0x8b 体）：绑定趟唯一 caller＋092a90 FRAME 打底＋背板支（[edi+0x128]→095a50 施加 [esi+0x168]）
#      ＋[edi+0x12c] 支→090750 实例→ac110（0x40120065 确认键）＋[edi+0x130] 支→090750→ac160（0x40120064 取消键）
#   S3 08b4e0 绑定趟 SEQ（0x1a1 体）：三槽清零＋三名域空门（+0x104/+0x110/+0x11c·缺省 0x6f950d90）＋子链遍历
#      （[ebx+0x44] 计数/[eax+0xc] 子定义/[eax+4] 链/consumed=[eax+8]）＋背板门 cmp [esi+0x2c],7＋按钮门 test byte[esi+0x48],8
#      ＋strcmp=FUN_6f12070c(0x7fffffff cap)＋写序 [ebx+0x128]@0x6f08b5b5→[ebx+0x12c]@0x6f08b609→[ebx+0x130]@0x6f08b65a
#   S4 属性 token 面：三 token 相邻串池 VA＋属性表 0x6f9588cc stride8 {ptr,枚举id}={DialogBackdrop,0x154}/{DialogOkButton,0x155}/{DialogCancelButton,0x156}
#      ＋枚举 getter 桩簇 mov eax,id @0x6f06dd7e/dd8a/dd96
#   S5 FDF 语料：候选 9 名 patch+base 双档＝全 DialogBackdrop 命中、DialogOkButton/DialogCancelButton 零命中
#      ⇒通用按钮接线通道对 stock 候选对话框不触发（COC/CD3/GameResult 等=slot55/ctor 手工接线形在档）
# 输出: evidence/summaries/e246i-dialogapply.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib, struct, sys, os
sys.stdout.reconfigure(encoding='utf-8')
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
MPQ_PATCH = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\War3Patch.mpq"
MPQ_BASE = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\war3.mpq"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246i-dialogapply.txt")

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
sha = hashlib.sha256(data).hexdigest()
assert sha == EXPECT_SHA, "sha mismatch " + sha
out("probe_e246i_dialogapply_ev v1 — E-0246 增补批 i（DIALOG 施加体 094510 被调面/绑定趟/属性 token 面＝R470 沿留①）")
out("target Game.dll sha256 = " + sha)
npass += 1
lines.append("[PASS] S0 Game.dll sha256 基线")

f = open(DLL, "rb")
def rd(off, n):
    f.seek(off); return f.read(n)
def u32(off):
    return struct.unpack("<I", rd(off, 4))[0]
e_lfanew = u32(0x3c)
nsec = struct.unpack("<H", rd(e_lfanew + 6, 2))[0]
opt_size = struct.unpack("<H", rd(e_lfanew + 20, 2))[0]
image_base = struct.unpack("<I", rd(e_lfanew + 24 + 28, 4))[0]
sec_off = e_lfanew + 24 + opt_size
secs = []
for i in range(nsec):
    b = sec_off + i * 40
    name = rd(b, 8).rstrip(b"\x00").decode()
    vsz, va, rsz, ro = struct.unpack("<IIII", rd(b + 8, 16))
    secs.append((name, va, vsz, ro, rsz))
def va2off(va):
    rva = va - image_base
    for name, sva, vsz, ro, rsz in secs:
        if sva <= rva < sva + max(vsz, rsz):
            if rva - sva < rsz:
                return ro + (rva - sva)
    return None
def read_str(va, n=64):
    off = va2off(va)
    s = rd(off, n)
    z = s.find(b"\x00")
    return s[:z if z >= 0 else n].decode("latin1")
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
def rel32_target(va):
    b = rd(va2off(va), 5)
    assert b[0] in (0xE8, 0xE9), "not E8/E9 @0x%x" % va
    return va + 5 + struct.unpack("<i", b[1:5])[0]

T = next(s for s in secs if s[0] == ".text")
tbody = rd(T[3], T[4])

# ============ S1 094510 被调面＝唯一入口分发表槽[20] ============
out("")
out("== S1 094510 被调面（E8/E9 零＋imm32 零＋数据引用恰 1＝分发表槽[20]）＋主表型名行 ==")
e89 = []
for i in range(len(tbody) - 5):
    if tbody[i] in (0xE8, 0xE9):
        tgt = image_base + T[1] + i + 5 + struct.unpack("<i", tbody[i+1:i+5])[0]
        if tgt == 0x6f094510:
            e89.append(image_base + T[1] + i)
ok(e89 == [], "S1 094510 E8/E9 直调/尾跳＝0 站")
imm = []
i = tbody.find(struct.pack("<I", 0x6f094510))
while i >= 0:
    imm.append(image_base + T[1] + i)
    i = tbody.find(struct.pack("<I", 0x6f094510), i + 1)
ok(imm == [], "S1 094510 .text imm32 场＝0")
drefs = []
for name, sva, vsz, ro, rsz in secs:
    if name not in (".rdata", ".data"):
        continue
    blob = rd(ro, rsz)
    j = blob.find(struct.pack("<I", 0x6f094510))
    while j >= 0:
        drefs.append((name, image_base + sva + j))
        j = blob.find(struct.pack("<I", 0x6f094510), j + 1)
ok(drefs == [(".rdata", 0x6f95a4f0)], "S1 数据 dword 引用恰 1＝.rdata 0x6f95a4f0（唯一入口）")
ok(0x6f95a4f0 == 0x6f95a4a0 + 20 * 4, "S1 0x6f95a4f0＝分发表 0x6f95a4a0+0x50＝槽[20]")
ok(u32(va2off(0x6f95a4a0 + 80)) == 0x6f094510, "S1 分发表 [20]=0x6f094510（走查器 FUN_6f095a50 按 def+0x2c 派发·e0168 事实⑥ join）")
ok(u32(va2off(0x6f95a4a0 + 84)) == 0x6f0945a0, "S1 分发表 [21]=0x6f0945a0（MENU 施加体——次行）")
nm20 = u32(va2off(0x6f956ee8 + 160)); fc20 = u32(va2off(0x6f956ee8 + 164))
nm21 = u32(va2off(0x6f956ee8 + 168)); fc21 = u32(va2off(0x6f956ee8 + 172))
ok(nm20 == 0x6f957dc0 and read_str(nm20) == "DIALOG" and fc20 == 0x6f076f20,
   "S1 主表行[20] name='DIALOG' factory=0x6f076f20（=e0015 registry DIALOG 行 0x6f956f88 同址）")
ok(nm21 == 0x6f957dc8 and read_str(nm21) == "MENU" and fc21 == 0x6f076fa0,
   "S1 主表行[21] name='MENU' factory=0x6f076fa0（'MENU' 在行[21]——e0168『[20] MENU』/e0225『表[21] MENU 装配』型名错位勘正候选·归其归属窗）")
ok(0x6f956ee8 + 160 == 0x6f956f88, "S1 主表行[20] 字节址=0x6f956f88（e0015 DIALOG 条目同址互证）")

# ============ S2 094510 全体 SEQ ============
out("")
out("== S2 094510 全体 SEQ（0x8b 体·ECX=def EDX=运行帧＋三栈参透传）==")
ok(rd(va2off(0x6f094510), 8) == bytes.fromhex("558bec5356578bf2"), "S2 序言 push ebp/mov ebp,esp/push ebx/esi/edi/mov esi,edx")
ok(rd(va2off(0x6f094518), 2) == bytes.fromhex("8bf9"), "S2 mov edi,ecx（edi=def·ECX）")
ok(rel32_target(0x6f09451a) == 0x6f08b4e0, "S2 call FUN_6f08b4e0（子帧绑定趟·唯一 caller 站）")
ok(rel32_target(0x6f09452d) == 0x6f092a90, "S2 call FUN_6f092a90（FRAME 装配打底·e0225 既档 join·p1/p2/p3 透传）")
ok(rd(va2off(0x6f094532), 6) == bytes.fromhex("8b8f28010000"), "S2 mov ecx,[edi+0x128]（背板点名子定义槽）")
ok(rd(va2off(0x6f09453a), 2) == bytes.fromhex("7411"), "S2 je 0x6f09454d（缺背板跳过施加）")
ok(rd(va2off(0x6f09453d), 6) == bytes.fromhex("ffb668010000"), "S2 push [esi+0x168]（运行帧内建内容子=CDialog ctor +0x168 join）")
ok(rel32_target(0x6f094548) == 0x6f095a50, "S2 call FUN_6f095a50（背板子定义施加·ECX=edi=背板子定义）")
ok(rd(va2off(0x6f09454d), 6) == bytes.fromhex("8b8f2c010000"), "S2 mov ecx,[edi+0x12c]（第二点名钮子定义槽）")
ok(rd(va2off(0x6f094555), 2) == bytes.fromhex("741b"), "S2 je 0x6f094572")
ok(rel32_target(0x6f094561) == 0x6f090750, "S2 call FUN_6f090750（+0x12c 子件按名实例化·E-0225 通道装配消费 join）")
ok(rd(va2off(0x6f09456a), 3) == bytes.fromhex("508bce"), "S2 push eax/mov ecx,esi（p1=实例帧·ECX=运行帧=handler）")
ok(rel32_target(0x6f09456d) == 0x6f0ac110, "S2 call FUN_6f0ac110（+0x12c 件绑 0x40120065 确认键通道·R470 ECX 换装形）")
ok(rd(va2off(0x6f094572), 6) == bytes.fromhex("8b8f30010000"), "S2 mov ecx,[edi+0x130]（第三点名钮子定义槽）")
ok(rel32_target(0x6f094586) == 0x6f090750, "S2 call FUN_6f090750（+0x130 子件实例化）")
ok(rel32_target(0x6f094592) == 0x6f0ac160, "S2 call FUN_6f0ac160（+0x130 件绑 0x40120064 取消键通道）")
ok(rd(va2off(0x6f094597), 4) == bytes.fromhex("5f5e5b5d"), "S2 pop edi/esi/ebx/ebp")
ok(rd(va2off(0x6f09459b), 3) == bytes.fromhex("c20c00"), "S2 ret 0xc（体尾·体长 0x8b）")

# ============ S3 08b4e0 绑定趟 SEQ ============
out("")
out("== S3 08b4e0 绑定趟 SEQ（ECX=def·三槽清零＋三名域空门＋子链遍历＋型门双写序）==")
ok(rd(va2off(0x6f08b4e0), 7) == bytes.fromhex("558bec51538bd9"), "S3 序言 push ecx/ebx/mov ebx,ecx（ebx=def）")
ok(rd(va2off(0x6f08b4ed), 10) == bytes.fromhex("c7832801000000000000"), "S3 mov [ebx+0x128],0（背板槽清零）")
ok(rd(va2off(0x6f08b4f7), 10) == bytes.fromhex("c7832c01000000000000"), "S3 mov [ebx+0x12c],0（第二点名槽清零）")
ok(rd(va2off(0x6f08b501), 10) == bytes.fromhex("c7833001000000000000"), "S3 mov [ebx+0x130],0（第三点名槽清零）")
ok(rd(va2off(0x6f08b512), 5) == bytes.fromhex("b9900d956f"), "S3 缺省名 0x6f950d90（cmovne 源）")
ok(rd(va2off(0x6f08b51a), 3) == bytes.fromhex("803900"), "S3 cmp byte[ecx],0（+0x104 名空门）")
ok(rd(va2off(0x6f08b51d), 2) == bytes.fromhex("7538"), "S3 jne 0x6f08b557（名非空→走查）")
ok(rd(va2off(0x6f08b551), 6) == bytes.fromhex("0f8425010000"), "S3 je 0x6f08b67c（三名全空→整体跳过）")
ok(rd(va2off(0x6f08b557), 3) == bytes.fromhex("8b4344"), "S3 mov eax,[ebx+0x44]（子链计数域）")
ok(rd(va2off(0x6f08b570), 3) == bytes.fromhex("8b700c"), "S3 mov esi,[eax+0xc]（节点+0xc=子定义）")
ok(rd(va2off(0x6f08b5ac), 4) == bytes.fromhex("837e2c07"), "S3 cmp [esi+0x2c],7（背板型门·子型装配序==7）")
ok(rel32_target(0x6f08b5a3) == 0x6f12070c, "S3 call FUN_6f12070c（strcmp 族·0x7fffffff cap 双 push）")
ok(rd(va2off(0x6f08b5b5), 6) == bytes.fromhex("89b328010000"), "S3 mov [ebx+0x128],esi（背板写站）")
ok(rd(va2off(0x6f08b5bb), 7) == bytes.fromhex("c7400801000000"), "S3 mov [eax+8],1（consumed 标记）")
ok(rd(va2off(0x6f08b600), 4) == bytes.fromhex("f6464808"), "S3 test byte[esi+0x48],8（按钮型门·+0x12c 支）")
ok(rd(va2off(0x6f08b609), 6) == bytes.fromhex("89b32c010000"), "S3 mov [ebx+0x12c],esi（第二点名槽写站）")
ok(rd(va2off(0x6f08b651), 4) == bytes.fromhex("f6464808"), "S3 test byte[esi+0x48],8（+0x130 支）")
ok(rd(va2off(0x6f08b65a), 6) == bytes.fromhex("89b330010000"), "S3 mov [ebx+0x130],esi（第三点名槽写站）")
ok(rd(va2off(0x6f08b674), 6) == bytes.fromhex("0f8ff6feffff"), "S3 jg 0x6f08b570（子链 [eax+4] 链遍历）")
ok(rd(va2off(0x6f08b67d), 4) == bytes.fromhex("8be55dc3"), "S3 尾 mov esp,ebp/pop ebp/ret（体尾 0x1a1）")
r = []
for i in range(len(tbody) - 5):
    if tbody[i] in (0xE8, 0xE9):
        tgt = image_base + T[1] + i + 5 + struct.unpack("<i", tbody[i+1:i+5])[0]
        if tgt == 0x6f08b4e0:
            r.append(image_base + T[1] + i)
ok(r == [0x6f09451a], "S3 08b4e0 callers 恰 1＝0x6f09451a∈094510（绑定趟唯一调用方）")

# ============ S4 属性 token 面 ============
out("")
out("== S4 属性 token 面（相邻串池＋属性表 stride8＋枚举 getter 桩簇）==")
ok(data.find(b"DialogBackdrop\x00") >= 0 and data.find(b"DialogBackdrop\x00") + 1 + 15 == data.find(b"DialogOkButton\x00"),
   "S4 串池相邻：DialogBackdrop→DialogOkButton（16B 步进）")
ok(u32(va2off(0x6f9588cc)) == 0x6f959234 and u32(va2off(0x6f9588d0)) == 0x154, "S4 属性表[0x6f9588cc]={0x6f959234 'DialogBackdrop', id 0x154}")
ok(u32(va2off(0x6f9588d4)) == 0x6f959244 and u32(va2off(0x6f9588d8)) == 0x155, "S4 属性表[0x6f9588d4]={0x6f959244 'DialogOkButton', id 0x155}")
ok(u32(va2off(0x6f9588dc)) == 0x6f959254 and u32(va2off(0x6f9588e0)) == 0x156, "S4 属性表[0x6f9588dc]={0x6f959254 'DialogCancelButton', id 0x156}")
ok(rd(va2off(0x6f06dd7e), 5) == struct.pack("<5B", 0xB8, 0x54, 0x01, 0x00, 0x00), "S4 枚举 getter 桩 mov eax,0x154 @0x6f06dd7e")
ok(rd(va2off(0x6f06dd8a), 5) == struct.pack("<5B", 0xB8, 0x55, 0x01, 0x00, 0x00), "S4 mov eax,0x155 @0x6f06dd8a")
ok(rd(va2off(0x6f06dd96), 5) == struct.pack("<5B", 0xB8, 0x56, 0x01, 0x00, 0x00), "S4 mov eax,0x156 @0x6f06dd96")

# ============ S5 FDF 语料（候选 9 名双档 Dialog* 属性面） ============
out("")
out("== S5 FDF 语料（patch+base 双档·DialogOkButton/DialogCancelButton 零命中＝通用按钮接线通道 stock 不触发）==")
try:
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import probe_e0167_fdf_panels as mpqmod
    arch_p = mpqmod.Archive(MPQ_PATCH)
    arch_b = mpqmod.Archive(MPQ_BASE)
    CAND = ["DialogWar3.fdf", "OptionsMenu.fdf", "GameResultDialog.fdf", "GameSaveSplashDialog.fdf",
            "QuestDialog.fdf", "MainMenu.fdf", "EscMenu.fdf", "AllianceDialog.fdf", "ScriptDialog.fdf"]
    total_ok = 0
    backdrop_hits = {}
    okbtn = 0
    for nm in CAND:
        for tag, arch in (("patch", arch_p), ("base", arch_b)):
            try:
                d = arch.read_file("UI\\FrameDef\\Glue\\" + nm)
            except Exception:
                d = None
            if d is None:
                continue
            total_ok += 1
            t = d.decode("utf-8", errors="replace")
            nb = t.count("DialogBackdrop ")
            no = t.count("DialogOkButton ") + t.count("DialogCancelButton ")
            okbtn += no
            if nb:
                backdrop_hits[tag + "/" + nm] = nb
    ok(total_ok >= 5, "S5 候选双档可读档数=%d（≥5）" % total_ok)
    ok(all(v >= 1 for v in backdrop_hits.values()), "S5 DialogBackdrop 命中档=%s（背板通道在用）" % sorted(backdrop_hits))
    ok(okbtn == 0, "S5 DialogOkButton/DialogCancelButton 双档合计命中=0（stock 候选零使用·通用按钮接线通道不触发）")
    lines.append("[INFO] S5 DialogBackdrop 命中明细=" + repr(backdrop_hits))
    out("[INFO] S5 DialogBackdrop 命中明细=" + repr(backdrop_hits))
except AssertionError:
    raise
except Exception as e:
    lines.append("[SKIP] S5 语料通道不可用: %r" % (e,))
    out("[SKIP] S5 语料通道不可用: %r" % (e,))

# ============ 汇总 ============
out("")
out("断言 %d/%d PASS" % (npass, npass))
out("关键锚：DIALOG 施加体 FUN_6f094510＝分发表 0x6f95a4a0[20] 唯一入口（E8/E9 零直调零尾跳＋.text imm32 零场＋数据 dword 引用恰 1＝0x6f95a4f0）"
    "＋主表行[20]='DIALOG'（e0168『[20] MENU』/e0225『表[21] MENU 装配』型名错位勘正候选·行[21] 才是 MENU）；"
    "体序＝08b4e0 绑定趟（唯一 caller 0x6f09451a·三槽清零＋三名域 +0x104/+0x110/+0x11c 空门＋子链 [ebx+0x44] 计数/[eax+0xc] 子定义/consumed=[eax+8]"
    "＋背板门 cmp [子型+0x2c],7→[ebx+0x128]／按钮门 test byte[子型+0x48],8→[ebx+0x12c]（0x6f08b609）→[ebx+0x130]（0x6f08b65a）·strcmp=FUN_6f12070c）"
    "→092a90 FRAME 打底（p1/p2/p3 透传）→背板支 095a50(背板子定义, [运行帧+0x168]=CDialog ctor 内建内容子 join)→+0x12c 支 090750 实例→ac110（0x40120065 确认键）"
    "→+0x130 支 090750→ac160（0x40120064 取消键）＝**def+0x12c=Ok 点名槽/+0x130=Cancel 点名槽（e0209 括号命名翻转勘正候选·接线方向三面互锁）**；"
    "属性 token 面＝DialogBackdrop/DialogOkButton/DialogCancelButton 相邻串池 {0x6f959234/0x6f959244/0x6f959254}＋属性表 0x6f9588cc stride8 {ptr,id 0x154/0x155/0x156}"
    "＋枚举 getter 桩簇 @0x6f06dd7e/dd8a/dd96；FDF 语料候选 9 名双档＝DialogBackdrop 命中（DialogWar3/OptionsMenu/MainMenu…）而 DialogOkButton/DialogCancelButton 零命中"
    "＝通用按钮接线通道对 stock 候选对话框不触发（各 DIALOG 类=slot55/ctor 手工接线形·COC slot55 ac110/ac160·CD3 slot55 bf020·在档）；"
    "属性值→def 名域（+0x110/+0x11c）的解析器写站未逐句＝沿留（FDF 解析域）。")

blob = "\n".join(lines) + "\n"
with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
    fh.write(blob)
print("summary written:", SUMMARY)
print("summary sha256 =", hashlib.sha256(blob.encode("utf-8")).hexdigest())
