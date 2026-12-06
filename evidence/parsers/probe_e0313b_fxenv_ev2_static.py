#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313b_fxenv_ev2_static.py — E-0313 增补（FXENV-EV2）静态取证探针（零桥 capstone 纯字节读）

产出静态事实：逐帧体/宿主链函数清单、E8 调用方普查、常量钉值、双池转接站表、
闪电管理器/TextTag 池访问器形态。无 unicorn、无 REA 桥。
用法：
  python -I evidence/parsers/probe_e0313b_fxenv_ev2_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313b-fxenv-ev2-static.txt（双跑同哈希）。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa: E402

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313b-fxenv-ev2-static.txt")


def main():
    img = PeImage(GAME)
    m = img

    def rd(va, n):
        off = m.va2off(va)
        assert off is not None, "unmapped 0x%08x" % va
        return m.data[off:off + n]

    def exec_ranges():
        return [(sva, raw, rsize) for name, sva, vsize, raw, rsize in m.secs if name == ".text"]

    checks = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    def callers(va):
        """E8 直调站点表。"""
        return m.callers(va) if hasattr(m, "callers") else e8_callers(va)

    # ---------- E8 引用普查（自实现，避免 PeImage 接口差） ----------
    def e8_callers(target):
        out = []
        data = m.data
        for sva, raw, rsize in exec_ranges():
            blob = data[raw:raw + rsize]
            i = 0
            while True:
                j = blob.find(b"\xe8", i)
                if j < 0 or j + 5 > len(blob):
                    break
                rel = struct.unpack_from("<i", blob, j + 1)[0]
                if sva + j + 5 + rel == target:
                    out.append(sva + j)
                i = j + 1
        return out

    lines = []
    lines.append("# E-0313 增补（FXENV-EV2）静态取证摘要（逐帧老化·贴花相位·闪电几何·宿主链）")
    lines.append("# Game.dll sha256=%s" % EXPECTED_GAME_SHA256)
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    chk("id_game_dll", sha == EXPECTED_GAME_SHA256, sha)
    lines.append("")

    # ---------- §1 逐帧推进域函数清单 ----------
    lines.append("## §1 函数清单（FXENV-EV2 新开面；入口/首指令字节门/角色）")
    funs = [
        ("FUN_6f8781e0", 0x6F8781E0, "TextTag 池逐帧推进核（跳过门 0x12／age+=dt／Permanent alpha／淡出/销毁分派）"),
        ("FUN_6f878260", 0x6F878260, "TextTag 淡出核（clamp((lsp−age)/(lsp−fp),0,0.99)×base_alpha）"),
        ("FUN_6f877060", 0x6F877060, "TextTag 销毁核（bit4 拦截/vt+4 删帧/压空闲/活跃−1；自动销毁与 DestroyTextTag 同体）"),
        ("FUN_6f8770e0", 0x6F8770E0, "TextTag 记录查找（h≥100→0；bit4→0）"),
        ("FUN_6f878010", 0x6F878010, "SetTextTagText 池侧核（删旧帧/FUN_6f0cece0 建帧/FUN_6f0cea80/FUN_6f0ceab0 挂屏）"),
        ("FUN_6f876b00", 0x6F876B00, "TextTag 全参创建体（pool₂ 通道：pos/vel/height/color/lifespan/fadepoint/旗）"),
        ("FUN_6f26e900", 0x6F26E900, "native→池₁ 转接（add ecx,0x2c8→FUN_6f8781e0，dt 值传参）"),
        ("FUN_6f368480", 0x6F368480, "CGameUI 每帧宿主（vt 0x6f98dcfc；dt=[+0x238] IdleTick 累计；尾清零）"),
        ("FUN_6f766bc0", 0x6F766BC0, "pool₂ 惰建访问器（[0x6f770f50()+0x30]；ctor FUN_6f876550(串id, 0.05f)）"),
        ("FUN_6f766c80", 0x6F766C80, "pool₂ 推进壳（FUN_6f766bc0→FUN_6f8781e0）"),
        ("FUN_6f770670", 0x6F770670, "环境上下文逐帧总推进（vt+0x20/子系统/TextTag/天气/闪电/尾段）"),
        ("FUN_6f73ec80", 0x6F73EC80, "贴花相位推进核（dt→tick ×256；三相位；完结 DestroyImage+复位返 0）"),
        ("FUN_6f7426d0", 0x6F7426D0, "贴花集合逐记录宿主（[coll+8] 计数/[coll+0xc] 数组；完结压 [coll+0x14] 复用表）"),
        ("FUN_6f742860", 0x6F742860, "贴花总推进宿主（FUN_6f7276d0 + [world+0xb0]→FUN_6f7426d0）"),
        ("FUN_6f72e0e0", 0x6F72E0E0, "贴花推进门（[rec+0x2c]!=-1 → 1）"),
        ("FUN_6f87a410", 0x6F87A410, "闪电几何生成体（段点数 trunc(len/AvgSegLen+2)+1；噪声∈(−1,1]×NS×len）"),
        ("FUN_6f87b3b0", 0x6F87B3B0, "闪电记录每帧体（TexCoordScale fmod 相位/脏位门重生成/0.75×rec+0.25×全局缓冲抖动）"),
        ("FUN_6f87b640", 0x6F87B640, "闪电管理器逐记录（旗表 0 跳过→FUN_6f87b3b0）"),
        ("FUN_6f766820", 0x6F766820, "闪电推进壳（管理器访问器 0x6f766760→FUN_6f87b640）"),
        ("FUN_6f262a60", 0x6F262A60, "CGameState ctor（+0x2c8 池内嵌；+0x5c/+0x80 属性对象；+0x28 格构造）"),
        ("FUN_6f36ea90", 0x6F36EA90, "光照装载回调 A（out=(T×[light+0x39c])÷[light+0x398] 软乘软除）"),
        ("FUN_6f362650", 0x6F362650, "光照装载回调 B（[light+0x19c]→FUN_6f3431c0 取 12B→out）"),
        ("FUN_6f36ea70", 0x6F36EA70, "光照装载回调 C（[light+0x18c] 12B 快照→out）"),
    ]
    for name, va, role in funs:
        b = rd(va, 8)
        lines.append("  %s 0x%x  head=%s  # %s" % (name, va, b.hex(), role))
        chk("head.%s" % name, b[0:3] in (bytes.fromhex("558bec"), bytes.fromhex("568bce"), bytes.fromhex("8b01")) or b[0] in (0x55, 0x56, 0x8B, 0xB8, 0xE8, 0xF3, 0x33), b.hex())
    lines.append("")

    # ---------- §2 调用方普查 ----------
    lines.append("## §2 E8 调用方普查（直调站点）")
    census = [
        ("FUN_6f8781e0", 0x6F8781E0, ["0x6f26e914", "0x6f766c95"], "native 转接／pool₂ 壳"),
        ("FUN_6f878260", 0x6F878260, ["0x6f87822f"], "推进核淡出支"),
        ("FUN_6f877060", 0x6F877060, ["0x6f8770b4", "0x6f878239"], "native 销毁／推进核销毁支（自动销毁同体）"),
        ("FUN_6f878010", 0x6F878010, ["0x6f26ddda"], "SetTextTagText 转接"),
        ("FUN_6f876b00", 0x6F876B00, ["0x6f76d778"], "pool₂ 全参创建转发"),
        ("FUN_6f876550", 0x6F876550, ["0x6f262d30", "0x6f766c2c"], "CGameState ctor 池内嵌／pool₂ 惰建＝双池两 ctor 站"),
        ("FUN_6f73ec80", 0x6F73EC80, ["0x6f7426f9"], "贴花集合宿主"),
        ("FUN_6f7426d0", 0x6F7426D0, ["0x6f74287c"], "贴花总推进"),
        ("FUN_6f742860", 0x6F742860, ["0x6f7706f5"], "环境总推进内"),
        ("FUN_6f87a410", 0x6F87A410, ["0x6f87b40c", "0x6f87b5a6"], "每帧体重生成／第二缓冲（噪声双采样）"),
        ("FUN_6f87b3b0", 0x6F87B3B0, ["0x6f87b66b"], "管理器逐记录"),
        ("FUN_6f87b640", 0x6F87B640, ["0x6f766835"], "闪电推进壳"),
        ("FUN_6f766820", 0x6F766820, ["0x6f770705"], "环境总推进尾段"),
        ("FUN_6f26e900", 0x6F26E900, ["0x6f3688ba"], "CGameUI 帧宿主"),
        ("FUN_6f36ea90", 0x6F36EA90, [], "A6 回调注册（装载链指针承载）"),
        ("FUN_6f362650", 0x6F362650, [], "A6 回调注册"),
        ("FUN_6f36ea70", 0x6F36EA70, [], "A6 回调注册"),
    ]
    for name, va, expect, note in census:
        got = ["0x%x" % c for c in e8_callers(va)]
        lines.append("  %s callers(E8)=%s  # %s" % (name, got, note))
        chk("callers.%s" % name, got == expect, "got=%s expect=%s" % (got, expect))

    # ---------- §3 常量钉值 ----------
    lines.append("## §3 常量钉值（文件镜像）")
    consts = [
        (0x6F964D88, 0x3F7D70A4, "TextTag 淡出钳制上界 0.99f"),
        (0x6F95AD98, 0x40000000, "闪电段点数 +2.0f／字高钳制分子 2.0"),
        (0x6F994ED0, 0x43800000, "贴花 dt→tick 系数 256.0f"),
        (0x6F95BE14, 0x3B800000, "贴花推进 dt 门 0.00390625f（2^-8＝1 tick）"),
        (0x6F9517A0, 0x3E800000, "闪电每帧抖动：全局缓冲点权 0.25f"),
        (0x6F9654A0, 0x3F400000, "闪电每帧抖动：rec 段点权 0.75f"),
        (0x6F950D8C, 0x3F800000, "通用 1.0f"),
        (0x6F95D544, 0x3FC00000, "FUN_6f7637e0 精灵表快速旗速度 1.5f"),
        (0x6FB78224, 0x00000064, "TextTag 池容量 cell=100"),
        (0x6FA67A48, 0x00000064, "native 侧槽界 cell=100"),
    ]
    for va, want, note in consts:
        got = img.u32(va)
        lines.append("  [0x%x] = 0x%08x  # %s" % (va, got, note))
        chk("const.0x%x" % va, got == want, "got=0x%08x" % got)
    lines.append("")

    # ---------- §4 双池转接站表 ----------
    lines.append("## §4 add ecx,0x2c8 转接站表（native→池₁ 通路全集）")
    text_pat = bytes.fromhex("81c1c8020000")
    sites = []
    for sva, raw, rsize in exec_ranges():
        blob = m.data[raw:raw + rsize]
        i = 0
        while True:
            j = blob.find(text_pat, i)
            if j < 0:
                break
            sites.append(sva + j)
            i = j + 1
    want_sites = [0x6F265FCA, 0x6F2669A3, 0x6F26C7F0, 0x6F26DC9E, 0x6F26DCB3, 0x6F26DCCE,
                  0x6F26DCEE, 0x6F26DD03, 0x6F26DD96, 0x6F26DDB3, 0x6F26DDCE, 0x6F26DDF3,
                  0x6F26DE0E, 0x6F26E909, 0x6F8CBCC6]
    lines.append("  站点=%s（%d 处）" % (["0x%x" % s for s in sites], len(sites)))
    chk("pool1-adapter-sites", sites == want_sites, "got=%d 处" % len(sites))
    lines.append("")

    # ---------- §5 闪电专用 RNG 槽 ----------
    lines.append("## §5 闪电专用 RNG 状态槽 0x6fbf16a0")
    off = m.va2off(0x6FBF16A0)
    lines.append("  0x6fbf16a0 文件映射=%s（.data rsize 尾后＝BSS 语义，文件无值）" % ("0x%x" % off if off is not None else "无"))
    chk("rng-slot-bss", off is None, "BSS 无文件映射；uc 台静态初始化 thunk（call 0x6f944720）后实测 {0xee721ed6, 0x34708874}，见 emu 摘要 T4 geo.rng-slot-value")
    refs = []
    pat = struct.pack("<I", 0x6FBF16A0)
    for sva, raw, rsize in exec_ranges():
        blob = m.data[raw:raw + rsize]
        i = 0
        while True:
            j = blob.find(pat, i)
            if j < 0:
                break
            refs.append(sva + j)
            i = j + 1
    lines.append("  .text imm32 引用=%s（三站 mov ecx=槽＋第二 RNG 族 0x6fbf16a8 区）" % ["0x%x" % r for r in refs])
    chk("rng-slot-refs", len(refs) == 4, "got=%d 处" % len(refs))
    lines.append("")

    # ---------- §6 CGameUI 帧宿主关键字段 ----------
    lines.append("## §6 CGameUI 帧宿主（FUN_6f368480）dt 槽语义")
    lines.append("  [CGameUI+0x23c]＝AsyncIdleTick 事件载荷累计（FUN_6f3617d0 写），帧头取出清零→[+0x390] 累计钟")
    lines.append("  [CGameUI+0x238]＝IdleTick 事件载荷累计（FUN_6f361830 写），TextTag 推进 dt 源，帧尾清零")
    lines.append("  帧头 FUN_6f30d610（游戏毫秒）→FUN_6f186d60（写显式时间槽 [0x6fbe3d70]，E-0332 S5.2 同站）")
    chk("host.dt-clear-site", rd(0x6F368A51, 7) == bytes.fromhex("c7863802000000"), rd(0x6F368A51, 7).hex())
    chk("host.todtag-site", rd(0x6F3688BA, 1) == bytes([0xE8]), "call 0x6f26e900 站 E8")
    lines.append("")

    # ---------- 汇总 ----------
    for name, ok, detail in checks:
        if not ok:
            lines.append("  [FAIL] %s %s" % (name, detail))
    lines.append("checks: %d / %d" % (sum(1 for _, ok, _ in checks if ok), len(checks)))
    out = "\n".join(lines) + "\n"
    if "[FAIL]" in out and "--write" in sys.argv:
        print(out)
        print("存在 FAIL，拒写摘要")
        return 1
    if "--write" in sys.argv:
        open(SUMMARY_OUT, "wb").write(out.encode("utf-8"))
        h = hashlib.sha256(out.encode("utf-8")).hexdigest()
        print("--write 完成：%d B，sha256 %s" % (len(out.encode("utf-8")), h))
        print("checks: %d / %d" % (sum(1 for _, ok, _ in checks if ok), len(checks)))
        return 0
    print(out)
    return 0 if "[FAIL]" not in out else 1


if __name__ == "__main__":
    sys.exit(main())
