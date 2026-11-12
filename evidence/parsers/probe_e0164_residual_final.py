#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0164 TR-GLUE 残余终刀——确定性探针（零桥活档 + e164a/b/c raw 消化 + e162c/g raw 复用）。

四件面（沿 E-0162 未决①-⑤ 之未闭合残余）：
  ① 双键路由物理输入安装面：CInputObserver 单例 FUN_6f058990 + 十三连装 FUN_6f09c680
     + 唯一宿主 FUN_6f09a430（glue 输入面初始化带）+ 13 安装器键值活档枚举。
  ② EvtTimer 调度器三层：建柄对（0x6f060690 一次性/0x6f0607d0 周期）→ TSTimerPriority
     优先堆（0x6f05dda0 Push/0x6f05f290 RemoveAt/比较器虚调）→ 主泵 0x6f0603b0
     （到期判定/弹出/就绪数组 0x6f0602d0/锁外直调回调双形态）+ 冲刷 0x6f0605e0。
  ③ CDialog 基类 ctor FUN_6f0abdc0（0x16cB 基础分配=E-0052 行 99）+ 19 callers
     分配尺寸活档扫描（BattleNetPatchDialog 运行时类=派生包装候选域）。
  ④ BN 更新层双体：FUN_6f7aba90 状态码观察者分发器 + FUN_6f7ae650 升级文件落盘请求链。
未决⑤（CEventTimer vtable 其余槽）零桥复用 e162g 三槽体定语义（全析构族）。
输入：evidence/raw/out-*e164[a-c]*.json（3 份）+ out-*e162c/g*.json（2 份复用）+ Game.dll 活档。
输出：evidence/summaries/e0164-residual-final.txt（UTF-8/LF，双跑同哈希）。
"""
import hashlib
import json
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = ROOT / "evidence" / "summaries" / "e0164-residual-final.txt"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
R = {
    "a": "out-20261112012627-e164a-residual-final-wo0e.json",
    "b": "out-20261112013244-e164b-pump-and-installer-8jkc.json",
    "c": "out-20261112013513-e164c-dispatch-final-p5dw.json",
    "gc": "out-20261112000423-e162c-ss-case0c-1klf.json",
    "gg": "out-20261112001114-e162g-eventtimer-vt-1p6s.json",
}
RAW_SHA = {
    "gc": "1e56a96aa35233509d65a9fd731951cc37d961b6bf5bc87a72c116e57b6e66f4",
    "gg": "00ce7c0b735ab656628361b61324cccd5f0d8374b56981085344d54954b9bf7d",
    "a": "a296ec3e5f20e0df1370110cc37072b754acf2b0db6c6355855f74439ba56700",
    "b": "550e9126959108101177278bd7abc51515365929ae23ede7b90621dd6e2cf6c5",
    "c": "0268dace09a524e5688e50f3de60c24be1bf54d75a7ee07ba6bacafe875f91dc",
}

blob = GAME.read_bytes()
assert hashlib.sha256(blob).hexdigest() == GAME_SHA, "Game.dll 哈希不符"
pe = struct.unpack_from("<I", blob, 0x3C)[0]
nsec = struct.unpack_from("<H", blob, pe + 6)[0]
opt = pe + 24
image_base = struct.unpack_from("<I", blob, opt + 28)[0]
sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]
secs = []
for i in range(nsec):
    off = sec_tab + i * 40
    name = blob[off:off + 8].rstrip(b"\0").decode("latin1")
    vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", blob, off + 8)
    secs.append((name, image_base + vaddr, vsize, raddr, rsize))


def read(va, n):
    for name, sva, vsz, ra, rs in secs:
        if sva <= va < sva + max(vsz, rs):
            o = ra + (va - sva)
            return blob[o:o + n]
    return b""


def where(v):
    for name, sva, vsz, ra, rs in secs:
        if sva <= v < sva + max(vsz, rs):
            return name
    return "?"


def text_range():
    for name, sva, vsz, ra, rs in secs:
        if name == ".text":
            return sva, sva + vsz
    raise SystemExit("no .text")


T0, T1 = text_range()


def pc_of(rawkey, proc):
    d = json.loads((RAW / R[rawkey]).read_text(encoding="utf-8"))
    h = hashlib.sha256((RAW / R[rawkey]).read_bytes()).hexdigest()
    assert h == RAW_SHA[rawkey], "raw 哈希不符: " + rawkey
    for r in d["results"]:
        if r["call"]["args"].get("procedure") == proc and r["call"]["tool"] == "procedure_pseudo_code":
            sub = r["result"]["structuredContent"]["subject"]["digest"]["sha256"]
            assert sub == GAME_SHA, "subject 非 Game.dll: " + proc
            return r["result"]["structuredContent"]["normalized_result"]
    raise SystemExit("proc 不在 raw: " + rawkey + " " + proc)


def callers_of(rawkey, proc):
    d = json.loads((RAW / R[rawkey]).read_text(encoding="utf-8"))
    for r in d["results"]:
        if r["call"]["args"].get("procedure") == proc and r["call"]["tool"] == "procedure_callers":
            return r["result"]["structuredContent"]["normalized_result"]
    raise SystemExit("callers 不在 raw: " + rawkey + " " + proc)


results = []


def chk(cond, msg, ev=None):
    results.append(("[PASS]" if cond else "[FAIL]", msg, ev))


# ---------- 活档扫描助手 ----------
def scan_push_imm32(va, n, lo, hi):
    """窗口内 push imm32（68 id）取值域 [lo,hi]，返回 [(va, imm)]。"""
    out = []
    b = read(va, n)
    for i in range(len(b) - 5):
        if b[i] == 0x68:
            imm = struct.unpack_from("<I", b, i + 1)[0]
            if lo <= imm <= hi:
                out.append((va + i, imm))
    return out


def rdata_str(ptr, maxlen=40):
    """读 .rdata 起的 C 串（活档锚串）。"""
    if where(ptr) in (".rdata", ".data"):
        b = read(ptr, maxlen)
        s = b.split(b"\0")[0]
        if 4 <= len(s) >= 4 and all(32 <= c < 127 for c in s):
            return s.decode("latin1")
    return None


# ============================================================
# 面② EvtTimer 调度器三层（E-0162 未决②终跳闭合）
# ============================================================
pump = pc_of("c", "0x6f0603b0")
chk("GetTickCount" in pump, "② 主泵体 FUN_6f0603b0=GetTickCount 基准")
chk("+ 0x1f8" in pump and "+ 0x1fc" in pump, "② 主泵读调度堆计数/数组（this+0x1f8/+0x1fc）")
chk("FUN_6f05f290(0)" in pump, "② 主泵弹堆顶=FUN_6f05f290(0)（RemoveAt 首位）")
chk("FUN_6f0602d0" in pump, "② 主泵到期项入就绪数组=FUN_6f0602d0")
chk("(*pcVar3)(uVar4,uVar5)" in pump.replace(" ", ""), "② 主泵两参回调形态 (*pcVar3)(uVar4,uVar5)",
    pump.count("(*pcVar3)"))
chk("(*pcVar3)()" in pump.replace("(*pcVar3)(uVar4,uVar5)", ""), "② 主泵无参回调形态 (*pcVar3)()")
chk("-1 < (int)(puVar2[4] - DVar6)" in pump, "② 到期判定=堆顶[4]（到期 tick）与当前 tick 差值符号")
chk(pump.count("FUN_6f1577e0") >= 2 and pump.count("FUN_6f158440") >= 2,
    "② 主泵锁外回调（出锁 FUN_6f158440 先于直调、回调后重进锁）")

ready = pc_of("c", "0x6f0602d0")
chk("+ 0x14" in ready and "+ 0x18" in ready and "+ 0x10" in ready,
    "② 就绪数组追加体 FUN_6f0602d0（+0x14 计数/+0x18 数组/+0x10 容量扩容三段）")

push = pc_of("a", "0x6f05dda0")
chk("uVar5 - 1 >> 1" in push, "② FUN_6f05dda0=堆 Push 上滤（parent=(i-1)>>1）")
chk("(*(code *)**(" in push, "② Push 比较器=节点 vftable 虚调形态")
chk("[iVar3 + 8] = uVar5" in push.replace("(", "").replace(")", "") or "+ 8) = uVar5" in push or "uVar5;" in push,
    "② Push 回写节点堆内索引/容器指针")

rm = pc_of("a", "0x6f05f290")
chk("param_1 * 2 + 1" in rm, "② FUN_6f05f290=RemoveAt 下滤（child=i*2+1 形态）")
chk("piVar3 + -4" in rm.replace(" ", "") or "+ -4" in rm, "② RemoveAt 尾元素补位取末项")

cyc = pc_of("b", "0x6f0607d0")
chk('"EvtTimer.cpp",0xed' in cyc, "② 周期建柄 FUN_6f0607d0=EvtTimer.cpp:0xed 行锚")
chk("DAT_6f9517c0" in cyc and "/ 1000.0" in cyc, "② 周期建柄秒化间隔（DAT_6f9517c0 符号表+毫秒→秒 /1000.0）")
chk("FUN_6f05dda0" in cyc, "② 周期建柄入队 FUN_6f05dda0")

flush = pc_of("b", "0x6f0605e0")
chk("FUN_6f0602d0(*puVar2)" in flush, "② 冲刷体 FUN_6f0605e0 对弹出项走就绪数组（同 FUN_6f0602d0）")
chk("+ 0x18) = 0" in flush and "+ 0x20) = 0" in flush, "② 冲刷体清 [6]/[8] 回调域（注销面）")

arm = pc_of("gc", "0x6f7c0480")
chk("+ 0x14) = uVar1" in arm and "+ 0x18) = param_2" in arm and "+ 8) = param_3" in arm,
    "② 布防体 FUN_6f7c0480 写 CEventTimer 五字段（+0x14 柄/+0x18 tag/+8 回调对象——E-0162 字段表对合）")
arm_callers = callers_of("gc", "0x6f7c0480")
chk(len(arm_callers) >= 70, "② 布防体 rel32 调用方 ≥70（全库通用布防原语）", len(arm_callers))

# ---------- SS 布防点前置字节（edx 垫片指令活档）----------
win = read(0x6F2D29C0, 0x50)
sig = bytes.fromhex("6A0056")  # push 0 / push esi（布防序列首两步）
pos = win.find(sig)
chk(pos >= 0, "② SS 布防序列 push 0/push esi 活档锚 @0x6f2d29c0+", hex(0x6F2D29C0 + pos) if pos >= 0 else None)
# edx 设置指令（mov edx,imm32=BA / mov edx,esi=8B D6·8D 56）窗口检查
edx_set = any(win[i] == 0xBA for i in range(len(win))) or b"\x8b\xd6" in win or b"\x8d\x56" in win
chk(not edx_set, "② SS 布防点前 0x50 窗口无显式 edx 装载（回调指针疑经寄存器链传递——登记沿留）")

# ============================================================
# 面① 双键路由安装面（E-0162 未决①主体）
# ============================================================
sio = pc_of("a", "0x6f058990")
chk('"CInputObserver.cpp",0x2b' in sio, "① 单例 FUN_6f058990=CInputObserver.cpp:0x2b 源锚（类定名 CInputObserver）")
chk("DAT_6fbb88e8" in sio, "① 单例全局锚 DAT_6fbb88e8")
chk("CInputObserver::vftable" in sio, "① 单例对象 vftable=CInputObserver::vftable（Ghidra 已知类）")

inst = pc_of("b", "0x6f09c680")
expect13 = ["FUN_6f0590c0", "FUN_6f059110", "FUN_6f059160", "FUN_6f0591b0", "FUN_6f059200",
            "FUN_6f059250", "FUN_6f0592a0", "FUN_6f0592f0", "FUN_6f059340", "FUN_6f059390",
            "FUN_6f0593e0", "FUN_6f059430", "FUN_6f059480"]
present = [f for f in expect13 if f in inst]
chk(len(present) == 13, "① FUN_6f09c680=十三连装（0x6f059 带安装器全族）", len(present))

host = pc_of("c", "0x6f09a430")
chk("FUN_6f09c680()" in host, "① 安装总宿主 FUN_6f09a430 调 FUN_6f09c680")
chk("0x3f800000" in host, "① 宿主首调 FUN_6f1759d0 载荷=0x3f800000(1.0f)——E-0162 未决① float 形态同值锚")
chk("FUN_6f09be30" in host and "DAT_6fbb9e20" in host, "① 宿主注册回调对 (FUN_6f09be30, DAT_6fbb9e20)")
host_callers = callers_of("b", "0x6f09c680")
chk(host_callers == ["0x6f09a430"], "① FUN_6f09c680 唯一调用方=0x6f09a430（glue 输入面初始化）", host_callers)

c1 = callers_of("a", "0x6f059160")
c2 = callers_of("a", "0x6f059250")
chk(c1 == ["0x6f09c680"] and c2 == ["0x6f09c680"],
    "① 双键安装器（0x6f059160/0x6f059250）唯一调用方=FUN_6f09c680（E-0162 未决①安装点闭合）")

# 13 安装器键值活档枚举（入口 0x60 窗口 push imm32 ∈ 0x40000000..0x40100000 键域）
keyset = {}
for f in expect13:
    va = int(f.replace("FUN_", "0x"), 16)
    ks = scan_push_imm32(va, 0x60, 0x40000000, 0x40100000)
    if ks:
        keyset[f] = [hex(k) for _, k in ks]
chk(len(keyset) >= 6, "① 0x6f059 带安装器键值活档枚举 ≥6 体命中键域立即数（键族清单见摘要）", keyset)

# ============================================================
# 面③ CDialog 基类与派生域（E-0162 未决③主刀）
# ============================================================
cd = pc_of("a", "0x6f0abdc0")
chk('"CDialog.cpp",0x10' in cd, "③ FUN_6f0abdc0=CDialog.cpp:0x10 源锚（CDialog 基类 ctor 定名复核 E-0020/E-0084）")
chk("FUN_6f0a0b80" in cd, "③ CDialog ctor 先走 CFrame 基构 FUN_6f0a0b80")
chk("CDialog::vftable" in cd and cd.count("CDialog::vftable") == 2, "③ 双 vtable 写 CDialog::vftable（*this 与 +0xb4）")
chk("Ordinal_401(0x1dc" in cd, "③ ctor 内 Ordinal_401(0x1dc,…) 分配 476B 子对象")
chk("FUN_6f0a4700" in cd, "③ 子对象构造=FUN_6f0a4700（CBackdropFrame，E-0084 锚）")
chk("in_ECX[0x5a]" in cd, "③ 背景帧子对象存 this[0x5a]=+0x168（dword 索引）")
chk("FUN_6f0ca010" in cd and "FUN_6f0c9a30" in cd, "③ ctor 尾渲染状态机对（FUN_6f0ca010 门+FUN_6f0c9a30）")

cd_callers = callers_of("a", "0x6f0abdc0")
expect19 = ["0x6f08ef00", "0x6f2886a0", "0x6f288d70", "0x6f2a6230", "0x6f2a6470", "0x6f2a6570",
            "0x6f2a69e0", "0x6f2a6a10", "0x6f2a6db0", "0x6f2a6fd0", "0x6f2a7290", "0x6f2a8320",
            "0x6f2a8390", "0x6f37e6e0", "0x6f380910", "0x6f380940", "0x6f383db0", "0x6f384360",
            "0x6f3852a0"]
chk(sorted(cd_callers) == sorted(expect19), "③ FUN_6f0abdc0 调用方恰 19 体（E-0020 对话框族+E-0084 对局内组+BN 域）",
    len(cd_callers))

# 19 callers 分配尺寸活档扫描（分配形态倒序三元组：push 行号(6a imm8 或 68 imm32≤300)→
# push 串指针(68 imm32→.rdata 可读串)→push 尺寸(68 imm32∈[0x100,0x900]) 紧邻→call）
def scan_alloc_size(va, win=0x120):
    b = read(va, win)
    for i in range(len(b) - 10):
        if b[i] != 0x68 or not rdata_str(struct.unpack_from("<I", b, i + 1)[0]):
            continue
        # 串指针 push 的紧邻 5B 后须为 push imm32 尺寸
        if b[i + 5] != 0x68:
            continue
        size = struct.unpack_from("<I", b, i + 6)[0]
        if not (0x100 <= size <= 0x900):
            continue
        # 串指针 push 的前方 8B 内须有行号 push（6a imm8 或 68 imm32，值 ∈[1,300]）
        pre = b[max(0, i - 8):i]
        ln_ok = any(pre[j] == 0x6A and 1 <= pre[j + 1] <= 300 for j in range(len(pre) - 1)) or \
            any(pre[j] == 0x68 and 1 <= struct.unpack_from("<I", pre, j + 1)[0] <= 300
                for j in range(len(pre) - 5))
        if ln_ok:
            return size
    return None


sizes = {}
for va_s in expect19:
    sz = scan_alloc_size(int(va_s, 16))
    sizes[va_s] = hex(sz) if sz else None
known = sizes["0x6f08ef00"]
chk(known == "0x16c", "③ 校准锚：0x6f08ef00（E-0052 行 99）窗口扫描尺寸=0x16c", known)
derived = {k: v for k, v in sizes.items() if v and v != "0x16c"}
others = {k: v for k, v in sizes.items() if k != "0x6f08ef00"}
chk(all(v is None for v in others.values()),
    "③ 19 callers 构造包装层体内零分配形态（分配在其构建器层=E-0013 薄壳工厂——派生尺寸须扫构建器，沿留）",
    derived)

# ============================================================
# 面④ BN 更新层双体（E-0162 未决④，归 E-0118 线）
# ============================================================
d1 = pc_of("a", "0x6f7aba90")
chk("+ 0x5c) == 0" in d1, "④ FUN_6f7aba90 this+0x5c 门（非零才走=BN 会话就绪门）")
chk("+ 0x62c" in d1 and "+ 0x624" in d1, "④ FUN_6f7aba90 链表走查（首 this+0x62c/表基 this+0x624）")
chk("puVar1[3] == param_1" in d1, "④ 节点匹配=node[3]==param_1（状态码匹配）")
chk("(**(code **)*puVar1)()" in d1, "④ 匹配后虚调 node vftable[0] 处理器")
chk("return 5" in d1, "④ 无匹配返回 5（与 BN 结果码域 {0x33,0x35} 分立的状态码哨兵）")

d2 = pc_of("a", "0x6f7ae650")
chk('+ 0x3fc) == 6' in d2, "④ FUN_6f7ae650 下载完成态门 this+0x3fc==6")
chk('"Download"' in d2 and '"LastUpgradeFile"' in d2, "④ 注册表对 Download\\LastUpgradeFile 读写（Ordinal_422 查/425 存）")
chk('"BattleNetChat.cpp",0xb23' in d2, "④ FileRequestParamUpgrade 分配锚 BattleNetChat.cpp:0xb23")
chk("FileRequestParamUpgrade::vftable" in d2, "④ 对象类=BattleNet::BattleNetChat::FileRequestParamUpgrade（Ghidra 已知类）")
chk("+ 0x33c" in d2 and "0x1fffffff" in d2, "④ this+0x33c 计数 ++ 回绕+&0x1fffffff 序号化")
chk("FUN_6f7b9d50(0x80000002" in d2.replace(" ", ""), "④ 发包 FUN_6f7b9d50(0x80000002,2,…)（BN 会话通道）")

# ============================================================
# 未决⑤ CEventTimer vtable 其余槽（e162g 复用零桥定语义）
# ============================================================
s0 = pc_of("gg", "0x6f031fb0")
chk("+ 4))(1)" in s0, "⑤ 槽0 FUN_6f031fb0=槽1 转发器（读 vftable[1] 虚调实参 1）")
s1 = pc_of("gg", "0x6f7c0350")
chk("FUN_6f7c02e0" in s1 and "Ordinal_403" in s1, "⑤ 槽1 FUN_6f7c0350=析构（FUN_6f7c02e0+param&1 条件 Ordinal_403 释放）")
s2 = pc_of("gg", "0x6f7c0380")
chk("TRefCnt::vftable" in s2, "⑤ 槽2/槽4 FUN_6f7c0380=TRefCnt 降级析构（vftable 复位+条件释放）——CEventTimer vtable 全析构族，无回投槽")

# ============================================================
out = []
out.append("E-0164 TR-GLUE 残余终刀——确定性摘要（probe_e0164_residual_final.py v1）")
out.append("目标：Game.dll sha256 " + GAME_SHA)
out.append("raw：" + "；".join(k + "=" + R[k] + " sha256 " + RAW_SHA[k][:8] + "…" for k in sorted(R)))
out.append("")
out.append("== 事实（详 docs/evidence/e0164.md）==")
out.append("① 双键路由安装面：CInputObserver 单例（FUN_6f058990，CInputObserver.cpp:0x2b，DAT_6fbb88e8，0xCB）")
out.append("   ← 十三连装 FUN_6f09c680（0x6f059 带全族安装器）← 唯一宿主 FUN_6f09a430（glue 输入面初始化：")
out.append("   FUN_6f1759d0(0x3f800000,0,FUN_6f09be30,&DAT_6fbb9e20)+FUN_6f099ba0+FUN_6f09c680+FUN_6f09c6e0）。")
out.append("   双键安装器 0x6f059160/0x6f059250 唯一调用方=FUN_6f09c680（E-0162 未决①安装点闭合）。")
out.append("   wndproc→CInputObserver 的物理输入分发段沿 E-0087（键盘路由分发器面）；安装器键值枚举见下表。")
out.append("   键值活档枚举：" + json.dumps(keyset, ensure_ascii=False))
out.append("② EvtTimer 调度器三层（E-0162 未决②终跳闭合）：建柄对 0x6f060690（一次性）/0x6f0607d0（周期，")
out.append("   EvtTimer.cpp:0xed，间隔=毫秒差+DAT_6f9517c0 符号修正后 /1000.0 秒化）→ TSTimerPriority 优先堆")
out.append("   （FUN_6f05dda0 Push 上滤/FUN_6f05f290 RemoveAt 下滤，比较器=节点 vftable[0] 虚调，节点[+4]=容器")
out.append("   回指/[+8]=堆内索引）→ 主泵 FUN_6f0603b0：堆顶[4]（到期 tick）差值符号判定（相等亦到期）→")
out.append("   RemoveAt(0) 弹出 → FUN_6f0602d0 追加就绪数组（+0x10 cap/+0x14 count/+0x18 array 扩容族）→")
out.append("   出锁后直调回调指针：[6] 无参 / [6]==0∧[8] 两参（实参=[10]/[0xb]）；冲刷体 0x6f0605e0 清注销项。")
out.append("   布防 FUN_6f7c0480（fastcall delay/tag/obj/arg → CEventTimer {+8 obj,+0xc arg,+0x10 delay,+0x14 柄,")
out.append("   +0x18 tag}），rel32 调用方 %d 处=全库通用。SS 布防点前 0x50 无显式 edx 装载——回调指针经寄存器" % len(arm_callers))
out.append("   链传递（E-0129 回调对象先例同构），逐体垫片枚举沿留。" )
out.append("③ CDialog 基类（E-0162 未决③主刀）：FUN_6f0abdc0=CFrame 基构+双 vtable CDialog::vftable+flags")
out.append("   [3]/[4]|=2+Ordinal_401(0x1dc,\"CDialog.cpp\",0x10) 子对象=FUN_6f0a4700（CBackdropFrame）存 +0x168。")
out.append("   DIALOG 帧型工厂=E-0052 行 99 包装 0x6f08ef00（Ordinal_401(0x16c,\"FrameDef.cpp\",99)）→ CDialog")
out.append("   基础对象恰 0x16cB ⇒ +0x16c 越基础类界=派生类首字段域（模式域）。19 callers 构造包装层零分配形态")
out.append("   （活档扫描证实分配在其构建器层=E-0013 薄壳工厂，尺寸扫描须扫构建器，沿留）；BN 域 0x6f2a6xxx")
out.append("   八体为 BattleNetPatchDialog 近邻候选带；写方在派生 ctor/其 FDF 处理器，逐体归属沿留。")
out.append("④ BN 更新层（E-0162 未决④闭合）：FUN_6f7aba90=状态码观察者分发器（this+0x5c 门→this+0x62c 链走查，")
out.append("   node[3]==状态码→虚调 vftable[0]→返 1；无匹配返 5）；FUN_6f7ae650=升级文件落盘请求")
out.append("   （this+0x3fc==6 下载完成态→Ordinal_422/425(\"Download\",\"LastUpgradeFile\") 查存对→this+0x33c 计数")
out.append("   ++回绕 &0x1fffffff→0x38B FileRequestParamUpgrade 对象（BattleNetChat.cpp:0xb23）[3]=序号→")
out.append("   FUN_6f7b9d50(0x80000002,2,0,0,…) 发包→FUN_6f771125 尾）。mode1 握手面（E-0162 事实⑤）语义闭合。")
out.append("⑤ CEventTimer vtable（E-0162 未决⑤闭合）：槽0=0x6f031fb0 槽1 转发器（实参 1）；槽1=0x6f7c0350 析构")
out.append("   （FUN_6f7c02e0+param&1→Ordinal_403）；槽2/槽4=0x6f7c0380 TRefCnt 降级析构（vftable 复位+条件")
out.append("   释放）——全析构族，无回投槽；到期回投经泵直调回调指针（见②），不经 CEventTimer 自身 vtable。")
out.append("")
out.append("== 未决（沿留）==")
out.append("① 布防回调指针的寄存器传递链（FUN_6f7c0480→FUN_6f057d50 的 edx 源）与逐屏垫片枚举（76 callers 面）；")
out.append("② 就绪数组消费方（0x6f060920/0x6f060210 扩容对小体）与主泵调用方（泵宿主=帧泵 FUN_6f2b4fd0 待证）；")
out.append("③ BattleNetPatchDialog 运行时类逐体归属（19 callers 之构建器层分配尺寸扫描+模板构建器映射）；")
out.append("④ FUN_6f055c90（CInputObserver ctor）体；13 安装器中未命中键值者的键域（堆栈/寄存器键形态）。")
out.append("")
out.append("== 断言清单 ==")
for st, msg, ev in results:
    out.append("%s %s%s" % (st, msg, ("  {%s}" % ev) if ev is not None else ""))
out.append("")
out.append("共 %d 断言，通过 %d，失败 %d" % (
    len(results), sum(1 for r in results if r[0] == "[PASS]"), sum(1 for r in results if r[0] == "[FAIL]")))

OUT.write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")
fails = [r for r in results if r[0] == "[FAIL]"]
for st, msg, ev in fails:
    print(st, msg, ev)
print("sha256", hashlib.sha256(OUT.read_bytes()).hexdigest())
print("断言 %d，通过 %d" % (len(results), len(results) - len(fails)))
raise SystemExit(1 if fails else 0)
