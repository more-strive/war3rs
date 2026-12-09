# probe_e0287d_screen22_band.py v2 — E-0287 增补（2026-12-09 菜单线取证窗，屏22 CLoadingPlayerSlot 玩家槽带消费细面）
# v2 勘误（同期收尾窗）：仅修 8 处自检预期错——② movzx 操作码 0fb7→0fb6 与两处相对偏移、
#   ③ 伪码片段 uint→int、⑥ CHighlightFrame ctor 写站偏移 0x12/0x18→0x14/0x1a、
#   ⑦ 子树声明计数 5→6（含 root）与 Loading 13→root+13；事实面与结论零改动。
# 输入 raw（subject 逐份钉 Game.dll sha256 e04d1716…7b09d0c3a）：
#   out-20261118234802-e0287c-pseudo-singles-hrh4.json（E-0287c：FUN_6f2bda00 伪码 idx3）
#   out-20261112014546-e0165-a-splash-loading-09pi.json（E-0165a：FUN_6f2eb0a0 idx15/FUN_6f2e7960 idx26/
#     CLoading 删除析构 idx30/持有者清空 idx34/FUN_6f2df750 idx36/CLoadingPlayerSlot ctor idx29）
#   out-20261209072208-e0287d-screen22-band-7x61.json（E-0287d 本班 job：FUN_6f2ddcc0 idx0/FUN_6f2e8b10 idx1/
#     FUN_6f091430 idx2/CHighlightFrame ctor idx3/0x6f2bda00 callers idx4+info idx5/高亮 callers idx6/清空 callers idx7）
# 零桥（本地 PE 字节）：FUN_6f2bda00 体逐站解码/粗键转发链三站（6f2ddcc0→6f0909c0→6f090750→slot55 分派站）/
#   显隐槽52·53 六 vtable 对表+字节机制/三 ctor vtable 写/Mpq 语料（probe_e0042+e0166 read_effective 复用）。
# 用法: python -X utf8 probe_e0287d_screen22_band.py <安装根目录> <输出摘要.txt>
import hashlib
import json
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq, strip_block_comments
import probe_e0166_bind55 as e166

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
E0165A = "out-20261112014546-e0165-a-splash-loading-09pi.json"
E0287D = "out-20261209072208-e0287d-screen22-band-7x61.json"
RAW_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "raw")
LOADING_FDF_LOCAL_SHA256 = "ae5ed0b09aa64d9b93c55330c7dfe8d970f75d2e5f1f60bb1440653da76b4d19"  # E-0130/E-0166⑥
LOADING_FDF_BASE_PREFIX = "bd3d037d8982"  # E-0007/E-0124
LOADING_NAMES13 = ["LoadingBackground", "LoadingBar", "LoadingBarText", "LoadingCustomPanel",
                   "LoadingTitleText", "LoadingSubtitleText", "LoadingText", "LoadingMeleePanel",
                   "MinimapImage", "LoadingMeleeMapName", "LoadingMeleeGameTypeLabel",
                   "LoadingMeleeGameTypeValue", "LoadingMeleePlayerContainer"]  # E-0165 §⑨ 原序

PATH = os.path.join(sys.argv[1] if len(sys.argv) > 1 else r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone", "Game.dll")
OUT = sys.argv[2] if len(sys.argv) > 2 else r"evidence\summaries\e0287d-screen22-band.txt"
ROOT = sys.argv[1] if len(sys.argv) > 1 else r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone"

blob = open(PATH, "rb").read()
assert hashlib.sha256(blob).hexdigest() == GAME_DLL_SHA256, "Game.dll sha256 mismatch"

pe = struct.unpack_from("<I", blob, 0x3C)[0]
nsec = struct.unpack_from("<H", blob, pe + 6)[0]
opt = pe + 24
image_base = struct.unpack_from("<I", blob, opt + 28)[0]
sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]
secs = []
for i in range(nsec):
    off = sec_tab + i * 40
    nm = blob[off:off + 8].rstrip(b"\0").decode("latin1")
    vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", blob, off + 8)
    secs.append((nm, image_base + vaddr, vsize, raddr, rsize))


def read(va, n):
    for nm, sva, vsz, ra, rs in secs:
        if sva <= va < sva + max(vsz, rs):
            return blob[ra + (va - sva): ra + (va - sva) + n]
    return None


def cstr(va, maxlen=64):
    b = read(va, maxlen)
    if b is None:
        return None
    s = b.split(b"\0")[0]
    return s.decode() if s and all(32 <= c < 127 for c in s) and len(s) > 2 else None


def vslot(vt, idx):
    return struct.unpack_from("<I", read(vt, 4 * (idx + 1)), idx * 4)[0]


def raw_pc(fname, idx):
    d = json.load(open(os.path.join(RAW_DIR, fname)))
    n = json.loads(d["results"][idx]["result"]["content"][0]["text"])
    pc = n["normalized_result"]
    return pc if isinstance(pc, str) else json.dumps(pc, ensure_ascii=False)


def raw_callers(fname, idx):
    d = json.load(open(os.path.join(RAW_DIR, fname)))
    n = json.loads(d["results"][idx]["result"]["content"][0]["text"])
    return n["normalized_result"]


def raw_info(fname, idx):
    d = json.load(open(os.path.join(RAW_DIR, fname)))
    n = json.loads(d["results"][idx]["result"]["content"][0]["text"])
    return n["normalized_result"]


L = []
A = L.append
CK = {"pass": 0, "fail": 0}


def ck(cond, label):
    CK["pass" if cond else "fail"] += 1
    if not cond:
        A("!! FAIL: %s" % label)
    return cond


A("# E-0287 增补（12-09）屏22 CLoadingPlayerSlot 玩家槽带消费细面（probe_e0287d_screen22_band.py v2）")
A("Game.dll sha256=%s（逐字节复算 match）" % GAME_DLL_SHA256)
A("")

# ── ① FUN_6f2bda00 装配级四站（零桥 0x8d 字节全解） ──
A("== ① FUN_6f2bda00（屏22 槽55 行初始化体）装配级还原 ==")
BODY_VA = 0x6f2bda00
body = read(BODY_VA, 0x90)
info = raw_info(E0287D, 5)
rng = info["body"]["ranges"][0]
ck(info["entrypoint"] == "0x6f2bda00" and info["basicblock_count"] == 6 and info["length"] == 141,
   "Ghidra info 141B/6BB（raw e0287d idx5）")
ck(rng["start"] == "0x6f2bda00" and rng["end"] == "0x6f2bda8c", "body range 0x6f2bda00..0x6f2bda8c")
ck(body[:7] == bytes.fromhex("558bec568b7508"), "head=55 8b ec 56 8b 75 08（esi=[ebp+8]=slot55 首栈参）")
ck(body[7:9] == bytes.fromhex("8bd6") and body[9:12] == bytes.fromhex("578bf9"),
   "mov edx,esi（首载）+ push edi + mov edi,ecx（this）")
STATIONS = []
off = 12
expect_fields = [0x174, 0x168, 0x16c, 0x170]
for k in range(4):
    ck(body[off] == 0xB9, "站%d 起=mov ecx,imm32" % (k + 1))
    name_va = struct.unpack_from("<I", body, off + 1)[0]
    rel = struct.unpack_from("<i", body, off + 6)[0]
    call_target = BODY_VA + off + 10 + rel
    off += 10
    if body[off:off + 2] == b"\x8b\xd6":          # 站1..3：mov edx,esi 后写站
        off += 2
    else:                                          # 站4：call 后先重载接收帧 mov ecx,[edi+0x174]
        ck(body[off:off + 6] == bytes.fromhex("8b8f74010000"), "站4 后 mov ecx,[edi+0x174]（接收帧重载）")
        off += 6
    ck(body[off:off + 2] == b"\x89\x87", "站%d 写站=mov [edi+off],eax" % (k + 1))
    fld = struct.unpack_from("<I", body, off + 2)[0]
    off += 6
    STATIONS.append((name_va, call_target, fld))
    A("  站%d: mov ecx,%#x（%r）→ call %#x → mov edx,esi → [this+%#x]=eax"
      % (k + 1, name_va, cstr(name_va), call_target, fld))
    ck(cstr(name_va) is not None, "站%d 名字串可读" % (k + 1))
    ck(call_target == 0x6f09ef40, "站%d call=FUN_6f09ef40（名字哈希查子帧纯查，E-0163①）" % (k + 1))
    ck(fld == expect_fields[k], "站%d 字段=%#x" % (k + 1, expect_fields[k]))
NAMES = [cstr(va) for va, _, _ in STATIONS]
ck(NAMES == ["LoadingPlayerSlotReadyHighlight", "LoadingPlayerSlotLevel",
             "LoadingPlayerSlotName", "LoadingPlayerSlotRace"], "四名原序对合")
tail = body[off:]
ck(tail[:2] == bytes.fromhex("85c9"), "尾门1 test ecx,ecx（站1 帧）")
ck(b"\x83\xbf\x68\x01\x00\x00\x00" in tail and b"\x83\xbf\x6c\x01\x00\x00\x00" in tail,
   "尾门2/3 cmp [edi+0x168],0 / cmp [edi+0x16c],0")
ck(b"\x85\xc0" in tail, "尾门4 test eax,eax（站4 帧）")
ck(tail.count(b"\xc2\x08\x00") == 2 and b"\x33\xc0" in tail and b"\xb8\x01\x00\x00\x00" in tail,
   "双 ret 8（成功 eax=1/fail eax=0）+ cc 填充（体止 0x6f2bda8c）")
ck(b"\x8b\x01" in tail and b"\xff\x90\xd0\x00\x00\x00" in tail,
   "成功尾=mov eax,[ecx]（vt）→ call [eax+0xd0]（槽52，接收帧=站1 [+0x174]）")
calls = []
i = 0
while True:
    i = body.find(b"\xe8", i)
    if i < 0 or i + 5 > len(body):
        break
    calls.append(BODY_VA + i + 5 + struct.unpack_from("<i", body, i + 1)[0])
    i += 1
ck(calls == [0x6f09ef40] * 4, "体内直调恰 4×FUN_6f09ef40＝零注册对（E-0102[22] registrations=&[] 对合）")
A("  名串带 0x6f984f00 邻域: %r | %r | %r | %r" % (cstr(0x6f984f10), cstr(0x6f984f20), cstr(0x6f984f24), cstr(0x6f984f7c)))
A("  失败语义：任一门失败→ret 0（四字段已按查名返回值原样写回，miss=0 不回滚）")
A("  成功语义：全非空→[+0x174 帧] vt+0xd0（=CHighlightFrame 槽52=0x6f09a320 隐，见⑥）→ret 1")
A("")

# ── ② 粗键转发链（零桥三站解码） ──
A("== ② 粗键（查名第二寄存器 EDX）转发链 =行玩家 id ==")
h = read(0x6f2ddcc0, 0x60)
ck(h[0x17:0x1a] == bytes.fromhex("8b5d08"), "FUN_6f2ddcc0 mov ebx,[ebp+8]（槽记录参）")
ck(h[0x2d:0x31] == bytes.fromhex("0fb64330"), "movzx eax,byte[ebx+0x30]（槽记录玩家 id 字节）")
ck(h[0x31:0x36] == bytes.fromhex("b93cc3976f"), "mov ecx,0x6f97c33c")
ck(cstr(0x6f97c33c) == "LoadingPlayerSlot", "0x6f97c33c=\"LoadingPlayerSlot\"（行模板 FrameDef 名，邻串 MinimapImage）")
ck(h[0x36:0x37] == b"\x50" and h[0x37:0x39] == b"\x6a\x00", "push eax（s3=玩家 id）+ push 0（s2）")
ck(h[0x39:0x3f] == bytes.fromhex("8b97b8010000"), "mov edx,[edi+0x1b8]（行锚容器帧=CLoading+0x1b8）")
ck(h[0x3f:0x41] == b"\x6a\x00", "push 0（s1）")
ck(h[0x4d] == 0xE8 and struct.unpack_from("<i", h, 0x4e)[0] + 0x6f2ddcc0 + 0x52 == 0x6f0909c0,
   "call 0x6f0909c0（ecx=名串, edx=容器, s=(0,0,玩家id)）")
f9c0 = read(0x6f0909c0, 0x70)
i2 = f9c0.find(bytes.fromhex("ff7510"))
ck(i2 > 0 and f9c0[i2 + 3:i2 + 5] == bytes.fromhex("8bd6"), "FUN_6f0909c0: push [ebp+0x10]（s3）→ mov edx,esi（容器直传）")
ck(bytes.fromhex("ff750c") in f9c0 and bytes.fromhex("ff7508") in f9c0, "push [ebp+0xc]（s2=构建器参）+ push [ebp+8]（s1）")
j = f9c0.find(b"\xe8", i2)
ck(struct.unpack_from("<i", f9c0, j + 1)[0] + 0x6f0909c0 + j + 5 == 0x6f090750, "call 0x6f090750")
f750 = read(0x6f090750, 0x90)
k = f750.find(bytes.fromhex("ff90dc000000"))
ck(k > 0, "FUN_6f090750 体内 call [eax+0xdc]（slot55 分派站 0x6f0907c3）")
ck(bytes.fromhex("8b7d10") in f750, "mov edi,[ebp+0x10]（slot55 arg1=FUN_6f090750 第3栈参）")
ck(f750[k - 1:k] == b"\x57" and f750[k - 3:k - 1] == bytes.fromhex("8bcb"),
   "push edi（arg1）+ mov ecx,ebx（this=新屏对象）")
ck(f750[k - 8:k - 5] == bytes.fromhex("ff75fc"), "push [ebp-4]（arg2=惰性解析 out/0）")
A("  转发式：FUN_6f2ddcc0 push(s1=0,s2=0,s3=槽记录+0x30字节) → FUN_6f0909c0 逐位转发 →")
A("    FUN_6f090750 [ebp+0x10]=s3 → slot55 arg1 → FUN_6f2bda00 mov esi,[ebp+8] → 四站 mov edx,esi")
A("  ⇒ E-0166⑤「槽55 调用恒 0」值级读法勘误候选：屏22 行初始化站粗键=行玩家 id（站级 MOV EDX,ESI 转发，非 XOR EDX,EDX）")
A("  ⇒ 外层桶表 DAT_6fbb9ea4 节点首字段==粗键（E-0163①）＝每行独立名空间：N 行同名四子帧按行隔离互不串扰")
A("")

# ── ③ FUN_6f2eb0a0 带构造机制（raw e0165-a idx15 复提） ──
A("== ③ FUN_6f2eb0a0 玩家槽数组带构造（this=CLoading） ==")
band = raw_pc(E0165A, 15)
ck("FUN_6f2eb0a0" in band and len(band) == 4365, "raw e0165-a idx15 4365 字符伪码复提")
for tag in ["FUN_6f1c8400", "FUN_6f1c3330(uVar8)", "FUN_6f039860", "0x270) == 1",
            "FUN_6f090b00(0x20)", "FUN_6f2df750(uVar7)", "FUN_6f2ddcc0(iVar5",
            "FUN_6f2ddef0(local_48", "FUN_6f0bd7c0(local_a8)", "FUN_6f30dec0(0)",
            "FUN_6f249330", "0x268) == 0 ||"]:
    ck(tag in band, "带构造体含 %s" % tag)
ck("*(uint *)(local_a4 + 0x1bc) = 0" in band and "*(undefined4 *)(local_a4 + 0x1c0) = 0" in band
   and "*(undefined4 *)(local_a4 + 0x1c4) = 0" in band, "重建先清 +0x1bc/+0x1c0/+0x1c4 三元")
ck("Ordinal_403(*(int *)(local_a4 + 0x1c4)" in band, "旧数组块释放（Ordinal_403 delete[]，无逐元素析构）")
ck("*(int *)(local_a4 + 0x1c0) + 0xc" in band, "扩容目标=count+0xc（清零后=固定 0xc 槽余量）")
ck("if (*(uint *)(local_a4 + 0x1bc) < uVar7)" in band, "容量<目标→FUN_6f2df750 reserve")
A("  清点：玩家 FUN_6f1c8400×N（N=*(DAT_6fbe4238+0x9c)）→活跃下标存 auStack_9c；槽 FUN_6f1c3330(0..0xc)")
A("  分档旗：(+0x270==1 槽数)!=玩家数 ‖ 观察者数(FUN_6f039860)>1 → 旗=1（行名走格式化站 FUN_6f2ddef0）")
A("  三趟填装 FUN_6f2ddcc0：普通（FUN_6f249330()==0∧FUN_6f039860()==0）/ 封锁（!=0→FUN_6f090b00(0x40) 一次）/ 观察者")
A("  尾段 FUN_6f0bd7c0(local_a8)=容器高度按累计行高重设（E-0177 GRD 高度自适应同原语）")
A("")

# ── ④ FUN_6f2ddcc0 逐槽填装（raw e0287d idx0） ──
A("== ④ FUN_6f2ddcc0 逐槽填装体（560B/21BB，raw callers=[0x6f2eb0a0]＝E-0215 互证） ==")
fill = raw_pc(E0287D, 0)
ck("FUN_6f2ddcc0" in fill, "raw e0287d idx0 体在档")
for tag in ["FUN_6f0909c0(0,0,*(undefined1 *)(param_1 + 0x30))", "+ 0x1c0) + 1", "FUN_6f2afc10(uVar7)",
            "FUN_6f2df750(uVar7)", "+ 0x178) = (uint)bVar1", "FUN_6f2e88e0(param_4)", "FUN_6f2e8970(puVar4)",
            "FUN_6f249330", "FUN_6f039860", "FUN_6f2e8a40", "FUN_6f3266a0", "FUN_6f2e88c0",
            "FUN_6f090b00(0x20)", "FUN_6f2e8b00(local_28)", "+ 0x268) == 1", "FUN_6f2e8b10(1)",
            "+ 0x1b8) + 0xb4", "FUN_6f0bd8a0(0,iVar5,0,0,*param_2,1)", "0.001875", "FUN_6f771125"]:
    ck(tag in fill, "填装体含 %s" % tag)
A("  行创建=FUN_6f0909c0(ecx=\"LoadingPlayerSlot\", edx=+0x1b8 容器帧, s1=0, s2=0, s3=槽记录+0x30 玩家 id 字节)")
A("    → FrameDef 名工厂链（就绪门+0x48&2→FUN_6f090750→构建器→FUN_6f095a50→slot55=FUN_6f2bda00）→行对象 0x17c（E-0013）")
A("  push_back：+0x1c0 计数+1>容量 → 量子 +0x1c8（0 则 FUN_6f2afc10(count)）向上取整 → FUN_6f2df750 reserve")
A("  行字段：+0x178=槽记录+0x30 玩家 id（消费体匹配键）；名字 FUN_6f2e8970（FUN_6f24a890(1)/6f2877b0/6f287680(0x104) 解析）")
A("  门 FUN_6f249330()==0 ∧ FUN_6f039860()==0：FUN_6f2e8a40(+0x25c&0xffffffbf)+FUN_6f2e88c0(FUN_6f3266a0())")
A("    否则 FUN_6f090b00(0x20)+FUN_6f2e8b00(local_28)")
A("  槽记录+0x268==1 → FUN_6f2e8b10(1)（建时即就绪高亮）")
A("  锚 FUN_6f0bd8a0(0, +0x1b8帧+0xb4, 0,0, 累计y,1)；行高=虚调 (行+0xb4)+0x1c；y-=h-0.001875；累计高+=h-0.001875")
A("")

# ── ⑤ 消费/高亮 ──
A("== ⑤ 更新（就绪广播）与高亮体 ==")
cons = raw_pc(E0165A, 26)
ck("FUN_6f2e7960" in cons and "+ 0x1e4) == 0" in cons and "+ 0x1cc" in cons and "+ 0x1d4" in cons
   and "+ 0x1d8" in cons and "+ 0x178)" in cons and "FUN_6f2e8b10(1)" in cons and "+ 0x1cc) = uVar2" in cons,
   "raw e0165-a idx26 消费体复提（+0x1e4==0 门/游标<计数/字节流匹配/游标=计数收尾）")
hl = raw_pc(E0287D, 1)
ck("FUN_6f2e8b10" in hl and "+ 0x174) + 0xd4" in hl and "+ 0x174) + 0xd0" in hl,
   "raw e0287d idx1 高亮体复提（(1)→[+0x174] vt+0xd4 / (0)→vt+0xd0）")
ck(raw_callers(E0287D, 6) == ["0x6f2ddcc0", "0x6f2e7960"], "FUN_6f2e8b10 callers=[建时填装,每帧消费]")
ck(raw_callers(E0287D, 4) == [], "FUN_6f2bda00 静态 callers=[]（仅经 vtable+0xdc 可达）")
ck(raw_callers(E0287D, 7) == [], "FUN_6f2b1190 静态 callers=[]（间接承载）")
A("  更新体 FUN_6f2e7960（帧消费）：门 +0x1e4==0 ∧ 就绪流长 +0x1d4≠0 ∧ 游标 +0x1cc<+0x1d4；逐下标取")
A("    就绪流字节 b=[+0x1d8+idx]（本帧新增就绪项）→ 遍历行数 +0x1c0、行指针数组 +0x1c4，行 [+0x178]")
A("    == b 者调 FUN_6f2e8b10(1)（该行就绪显）；收尾 +0x1cc=+0x1d4（本帧消费完，不重复广播）")
A("  高亮体 FUN_6f2e8b10(v)：v!=0 → [+0x174] vt+0xd4（槽53 清隐藏位=显+call 槽25）；v==0 → vt+0xd0（槽52 置位=隐）")
A("  调用面：FUN_6f2e8b10 callers=[FUN_6f2ddcc0（建时 +0x268==1 即就绪）, FUN_6f2e7960（每帧广播）]")
A("")

# ── ⑥ 显隐极性裁决 ──
A("== ⑥ 接收帧真实 vtable 槽52/53 极性裁决（零桥） ==")
VT = {"CFrame(ctor 0x6f0a0b80)": 0x6f95a760, "CTextFrame(ctor 0x6f0a9000)": 0x6f95b050,
      "CHighlightFrame(ctor 0x6f0a66a0)": 0x6f95add4, "CGameResultDialog": 0x6f990c08,
      "CLoadingPlayerSlot": 0x6f983570, "CMinimapImage": 0x6f9832a8}
hb = read(0x6f0a66a0, 0x24)
ck(hb[0x14:0x1a] == bytes.fromhex("c706") + struct.pack("<I", 0x6f95add4),
   "CHighlightFrame ctor mov [esi],0x6f95add4")
ck(hb[0x1a:0x24] == bytes.fromhex("c786") + struct.pack("<II", 0xb4, 0x6f95aebc),
   "次表 [esi+0xb4]=0x6f95aebc")
fb = read(0x6f0a0b80, 0x55)
ck(fb[0x4a:0x50] == bytes.fromhex("c706") + struct.pack("<I", 0x6f95a760), "CFrame ctor mov [esi],0x6f95a760")
tb = read(0x6f0a9000, 0x58)
ck(tb[0x4c:0x52] == bytes.fromhex("c706") + struct.pack("<I", 0x6f95b050), "CTextFrame ctor mov [esi],0x6f95b050")
for label, vt in VT.items():
    A("  %-32s 槽52(+0xd0)=%#010x  槽53(+0xd4)=%#010x" % (label, vslot(vt, 52), vslot(vt, 53)))
ck(vslot(0x6f95add4, 52) == 0x6f09a320 and vslot(0x6f95add4, 53) == 0x6f09d450,
   "CHighlightFrame 槽52/53==CFrame 基对（继承）")
ck(vslot(0x6f95a760, 52) == 0x6f09a320 and vslot(0x6f990c08, 52) == 0x6f09a320
   and vslot(0x6f983570, 52) == 0x6f09a320, "CFrame/CGameResultDialog/CLoadingPlayerSlot 槽52 同值（E-0177 证类同对）")
ck(vslot(0x6f95b050, 52) == 0x6f0a3430 and vslot(0x6f95b050, 53) == 0x6f0a3ba0, "CTextFrame 覆写=内容族对")
ck(vslot(0x6f9832a8, 52) == 0x6f0a3430 and vslot(0x6f9832a8, 53) == 0x6f0a3ba0, "CMinimapImage 覆写=内容族对")
hide_b = read(0x6f09a320, 0x18)
show_b = read(0x6f09d450, 0x20)
ck(bytes.fromhex("8b87b0000000") in hide_b and bytes.fromhex("83c801") in hide_b,
   "hide 体 mov eax,[edi+0xb0] + or eax,1（置 bit0=隐藏）")
ck(bytes.fromhex("8b87b0000000") in show_b and bytes.fromhex("83e0fe") in show_b,
   "show 体 mov eax,[edi+0xb0] + and eax,~1（清 bit0=显示）")
ck(b"\xff\x50\x64" in show_b, "show 体 call [eax+0x64]（槽25 键盘焦点安装，E-0059 机制）")
A("  机制定谳：+0xb0 bit0=隐藏位；槽52(0x6f09a320) 置位=隐；槽53(0x6f09d450) 清位=显+call 槽25（E-0059/E-0177 同向）")
sb = read(0x6f0a3430, 0x40)
ck(sb[0x2f] == 0xE9 and struct.unpack_from("<i", sb, 0x30)[0] + 0x6f0a3430 + 0x34 == 0x6f09a320,
   "内容族槽52=释放柄（FUN_6f185450 edx=0）后尾跳 0x6f09a320（隐）")
sb2 = read(0x6f0a3ba0, 0x40)
ck(sb2[0x32] == 0xE9 and struct.unpack_from("<i", sb2, 0x33)[0] + 0x6f0a3ba0 + 0x37 == 0x6f09d450,
   "内容族槽53=通知柄（edx=1）后尾跳 0x6f09d450（显）")
A("  裁决：屏22 尾虚调接收帧=站1 名 LoadingPlayerSlotReadyHighlight（HIGHLIGHT 型→CHighlightFrame，槽52/53=基对继承）")
A("    ⇒ 构建成功路径=隐藏 ReadyHighlight（行初始未就绪）——E-0287③「（显示）」读法勘误；")
A("    E-0177 极性（0xd4=显/0xd0=隐）定谳；同对象内证=FUN_6f2e8b10(1)→0xd4 就绪显 /(0)→0xd0 未就绪隐")
A("")

# ── ⑦ Loading.fdf 双档语料 ──
A("== ⑦ Loading.fdf 双档语料（基档 war3.mpq / 生效链 War3xLocal） ==")
base_mpq = Mpq(os.path.join(ROOT, "war3.mpq"))
base_raw = base_mpq.read(r"UI\FrameDef\Glue\Loading.fdf")
base_sha = hashlib.sha256(base_raw).hexdigest()
ck(base_sha.startswith(LOADING_FDF_BASE_PREFIX), "基档 sha 前缀 %s" % LOADING_FDF_BASE_PREFIX)
arch_eff, eff_raw = e166.read_effective(ROOT, r"UI\FrameDef\Glue\Loading.fdf", e166.explode_tables())
eff_sha = hashlib.sha256(eff_raw).hexdigest()
ck(arch_eff == "War3xLocal.mpq", "生效档=War3xLocal.mpq")
ck(eff_sha == LOADING_FDF_LOCAL_SHA256, "生效档 sha==E-0130/E-0166⑥ 登记值")
ck(len(base_raw) == 4114 and len(eff_raw) == 4114, "两档 4114B（同长异字节）")

def parse_frames(text):
    """全部 Frame 声明 (type, name, depth) 原序。文法：Frame "TYPE" "NAME" [INHERITS "X"] {。"""
    toks = strip_block_comments(text).split()
    out, depth = [], 0
    i, n = 0, len(toks)
    while i < n:
        t = toks[i]
        if t == "{":
            depth += 1
        elif t == "}":
            depth = max(0, depth - 1)
        elif (t.lower() == "frame" and i + 2 < n and toks[i + 1].startswith('"')
              and toks[i + 2].startswith('"')):
            out.append((toks[i + 1].strip('",'), toks[i + 2].strip('",'), depth))
        i += 1
    return out


def top_frames(text):
    return [nm for ty, nm, d in parse_frames(text) if d == 0]


def subtree_rows(text, root_name):
    """root 声明之后（含 root 前）本根子树内全部 Frame 声明 (type,name,depth) 原序。"""
    rows = parse_frames(text)
    for idx, (ty, nm, d) in enumerate(rows):
        if nm == root_name and d == 0:
            out = [(ty, nm, d)]
            for ty2, nm2, d2 in rows[idx + 1:]:
                if d2 == 0:
                    break
                out.append((ty2, nm2, d2))
            return out
    return None


def direct_children(text, root_name):
    return [(t, n) for t, n, d in subtree_rows(text, root_name) if d == 1]


base_txt = base_raw.decode("ascii", "replace")
eff_txt = eff_raw.decode("ascii", "replace")
A("  基档 顶层根: %s" % top_frames(base_txt))
A("  生效档 顶层根: %s" % top_frames(eff_txt))
ck(top_frames(base_txt) == ["Loading", "LoadingPlayerSlot"] == top_frames(eff_txt),
   "双档均恰 2 顶层根（独立根：Loading + LoadingPlayerSlot）")
for label, txt in (("基档", base_txt), ("生效档", eff_txt)):
    lps = subtree_rows(txt, "LoadingPlayerSlot")
    A("  %s LoadingPlayerSlot 子树声明: %s" % (label, lps))
    ck(lps == [("FRAME", "LoadingPlayerSlot", 0), ("HIGHLIGHT", "LoadingPlayerSlotReadyHighlight", 1),
               ("BACKDROP", "LoadingPlayerSlotBackdrop", 1), ("TEXT", "LoadingPlayerSlotLevel", 2),
               ("TEXT", "LoadingPlayerSlotName", 2), ("TEXT", "LoadingPlayerSlotRace", 2)],
       "%s LoadingPlayerSlot 子树型名深全表" % label)
lps_eff = subtree_rows(eff_txt, "LoadingPlayerSlot")
eff_named = [n for _, n, _ in lps_eff]
ck(set(NAMES) <= set(eff_named), "四查名全在 FDF 子帧声明中")
ck(len(eff_named) == 6 and len(set(eff_named)) == 6,
   "子树 6 具名声明（root+Highlight+Backdrop+三 TEXT；四查名不含 Backdrop/root）")
TYPE_OF = {n: t for t, n, _ in lps_eff}
ck(TYPE_OF["LoadingPlayerSlotReadyHighlight"] == "HIGHLIGHT"
   and all(TYPE_OF[n] == "TEXT" for n in NAMES[1:]),
   "接收类映射：ReadyHighlight=HIGHLIGHT（CHighlightFrame）/Level·Name·Race=TEXT（CTextFrame）")
base_load = [n for _, n, _ in subtree_rows(base_txt, "Loading") if n]
eff_load = [n for _, n, _ in subtree_rows(eff_txt, "Loading") if n]
A("  生效档 Loading 子树具名声明序: %s" % eff_load)
ck(base_load == eff_load, "双档 Loading 子树具名声明同序")
ck(eff_load[:1] == ["Loading"] and eff_load[1:] == LOADING_NAMES13,
   "Loading 子树 root+13 具名 == E-0165 §⑨ 绑定对表原序")
diff_bytes = sum(a != b for a, b in zip(base_raw, eff_raw))
A("  版本覆盖：两档 4114B 同长，差异 %d 字节；声明面同构；基档 sha=%s… 生效档 sha256=%s"
  % (diff_bytes, base_sha[:12], eff_sha))
ck(r"UI\Widgets\Glues\Loading-NameBackground.blp" in eff_txt, "BackdropBackground 路径在生效档（E-0124 登记同值）")
ck(eff_txt.count("UseActiveContext") == 5, "UseActiveContext×5（行子帧上下文限定，基档同数）")
ck(strip_block_comments(base_txt).count("UseActiveContext") == 5, "UseActiveContext×5（基档）")
A("")

# ── ⑧ 拆卸/释放链 ──
A("== ⑧ 拆卸/释放链 ==")
dtor = raw_pc(E0165A, 30)
ck("FUN_6f2ab620" in dtor and "+ 0x1d8)" in dtor and "+ 0x1c4)" in dtor and "FUN_6f7c02e0" in dtor
   and "FUN_6f0a0f00" in dtor, "CLoading 删除析构复提（ready 流 tag 'E_' + 数组 tag PAVC + 计时器注销 + 基析构）")
clear = raw_pc(E0165A, 34)
ck("FUN_6f2b1190" in clear and "in_ECX[2]" in clear, "持有者清空体复提（free [X+8]→三元清零；this=+0x1bc 三元向量）")
grow = raw_pc(E0165A, 36)
ck("FUN_6f2df750" in grow and "Ordinal_405" in grow and "Ordinal_401" in grow and "Ordinal_403" in grow,
   "容器原语复提（realloc 尝试→分配回退→min 拷贝→释放旧）")
ctor_row = raw_pc(E0165A, 29)
ck("FUN_6f2a7bb0" in ctor_row and "CLoadingPlayerSlot::vftable" in ctor_row and "FUN_6f0a0b80" in ctor_row,
   "行 ctor 复提（CFrame 基 FUN_6f0a0b80+双写 vtable 0x6f983570）")
A("  FUN_6f2ab620（CLoading 删除析构）：free +0x1d8（tag s__E_6fb7a8b4='E_'）→ free +0x1c4（tag .PAVCLoadingPlayerSlot@@）")
A("    → FUN_6f7c02e0 计时器注销 → FUN_6f0a0f00 基析构；行对象本体由帧树（容器子帧）销毁，+0x1c4 数组块为指针壳")
A("  FUN_6f2b1190（向量清空，this=+0x1bc 三元）：free [X+8]→X[0..2]=0；FUN_6f2ad1e0（持有者删除析构）：free [X+8]+delete this")
A("  FUN_6f2df750（reserve）：Ordinal_405 realloc→Ordinal_401 回退→min(old,new) 指针拷贝→Ordinal_403 释放旧")
A("")
A("== 断言合计 ==")
A("PASS=%d FAIL=%d" % (CK["pass"], CK["fail"]))

open(OUT, "w", encoding="utf-8", newline="\n").write("\n".join(L) + "\n")
print("written %s  PASS=%d FAIL=%d" % (OUT, CK["pass"], CK["fail"]))
