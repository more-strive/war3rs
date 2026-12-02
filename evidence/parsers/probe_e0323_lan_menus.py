#!/usr/bin/env python3
"""E-0323 零桥真字节取证探针：局域网菜单四屏全链（8 LMJoin / 9 LMCreate / 10 LMLoad / 11 GameChatroom）。

覆盖：
- Q1: MainMenu case 0x03 LAN 入口、FUN_6f840080 网络提供器 4CC 分派 ('BNET'/'LOOP'/'TCPN')、
      MainMenu case 0x1c (FUN_6f2cc960) kind==1 → FUN_6f2e4470(8) 延迟切屏 8
- Q2: CLocalMultiplayerJoin (屏 8) slot55 (0x6f2bdd90) 偏好 0x41 玩家名与 0x2f 端口、
      case 0 Create / case 1 Load / case 2 Join / case 3 Cancel 与通用延迟切屏体 FUN_6f2e4350(target)
      （勘正 E-0125：非装载准备，实为写 +0x17c=target + 保存偏好 0x41 + 淡出→case 0xb→case 0xd SetScreen）
- Q3: CLocalMultiplayerCreate (屏 9) slot55 (0x6f2bda90) 偏好 0x45 地图列表与 7 对高级选项全启、
      case 4 GameSpeedSlider (FUN_6f2e6440: 0=SLOW/1=NORMAL/2=FAST/else=UNKNOWN)、
      case 2/3 右侧双面板切换 (FUN_6f2c7150/6f2d9530→FUN_6f2e9410(0/1) + 门动 FUN_6f2af5f0)、
      case 0 Play (0x6f2cd000) + case 6 结果回调 (0x6f2d4040: DAT_6fb69028=8 + FUN_6f2e42f0(11))、
      case 1 Cancel (FUN_6f2e42f0(8)→case 8→case 0xa SetScreen(8))
- Q4: CLocalMultiplayerLoad (屏 10) slot55 (0x6f2be0e0) 完整绑定表（首次补齐 E-0243 缺失屏）与
      FUN_6f29e5b0(1) Save 模式 1 列表、case 0 OK (0x6f2cd2e0) + case 3 结果回调 (0x6f2d4120:
      DAT_6fb69028=0xa + FUN_6f2e4410(11))、case 1 Cancel (FUN_6f2e4410(8)→case 5→case 7 SetScreen(8)，
      闭合 E-0273 case 7 触发源未决项)
- Q5: CGameChatroom (屏 11) slot55 (0x6f2bcd60) 完整控件与 ChatEditBox max 0xfe、
      case 5 聊天发送回显 (0x6f2dc3e0: "|CFFFED312%s:|R %s")、
      case 1 Cancel (0x6f2c8c90→0x6f2e4220→case 0x10→case 0x12 0x6f30e9c0) 与
      FUN_6f2e2790 消费 DAT_6fb69028 退回原屏并重置哨兵 0x11
- Q6: 四屏 slot30 入场角层序列请求、离屏角层 thunk 与 slot21 ESC 键路由完整对照

运行：
  python -I evidence/parsers/probe_e0323_lan_menus.py
"""

import hashlib
import os
import struct
import sys

from capstone import CS_ARCH_X86, CS_MODE_32, Cs

sys.stdout.reconfigure(encoding="utf-8")

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3_EXE = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "War3.exe")
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0323-lan-menus.txt")

EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"


class Pe32:
    def __init__(self, path: str):
        with open(path, "rb") as f:
            self.data = f.read()
        self.sha256 = hashlib.sha256(self.data).hexdigest()
        pe_off = struct.unpack_from("<I", self.data, 0x3C)[0]
        nsec = struct.unpack_from("<H", self.data, pe_off + 6)[0]
        opt_sz = struct.unpack_from("<H", self.data, pe_off + 20)[0]
        self.image_base = struct.unpack_from("<I", self.data, pe_off + 24 + 28)[0]
        sec_off = pe_off + 24 + opt_sz
        self.secs = []
        for i in range(nsec):
            o = sec_off + i * 40
            name = self.data[o : o + 8].rstrip(b"\0").decode("ascii", "replace")
            vsize, vaddr, rsize, rptr = struct.unpack_from("<IIII", self.data, o + 8)
            self.secs.append((name, self.image_base + vaddr, vsize, rptr, rsize))
        self.md = Cs(CS_ARCH_X86, CS_MODE_32)

    def va2off(self, va: int):
        for _, base, vsz, rptr, rsz in self.secs:
            if base <= va < base + max(vsz, rsz):
                off = va - base
                if off < rsz:
                    return rptr + off
        return None

    def r32(self, va: int) -> int:
        o = self.va2off(va)
        assert o is not None, f"unmapped VA {va:#x}"
        return struct.unpack_from("<I", self.data, o)[0]

    def rstr(self, va: int, maxn: int = 128) -> str:
        o = self.va2off(va)
        assert o is not None, f"unmapped str VA {va:#x}"
        end = self.data.find(b"\0", o, o + maxn)
        assert end >= 0, f"unterminated str @ {va:#x}"
        return self.data[o:end].decode("ascii")

    def disasm_func(self, va: int, max_ins: int = 260):
        o = self.va2off(va)
        assert o is not None, f"unmapped func {va:#x}"
        out = []
        for ins in self.md.disasm(self.data[o : o + max_ins * 8], va):
            out.append((ins.address, ins.mnemonic, ins.op_str))
            if ins.mnemonic in ("ret", "retn") and len(out) > 2:
                no = self.va2off(ins.address + ins.size)
                if no is not None and self.data[no] == 0xCC:
                    break
            if ins.mnemonic == "jmp" and len(out) == 1:
                no = self.va2off(ins.address + ins.size)
                if no is not None and self.data[no] == 0xCC:
                    break
            if len(out) >= max_ins:
                break
        return out


def has_ins(insns, mnemonic: str, substr: str) -> bool:
    return any(m == mnemonic and substr in op for _, m, op in insns)


def has_exact_seq(insns, pairs) -> bool:
    for i in range(len(insns) - len(pairs) + 1):
        ok = True
        for k, (mn, sub) in enumerate(pairs):
            _, m, op = insns[i + k]
            if m != mn or sub not in op:
                ok = False
                break
        if ok:
            return True
    return False


def main():
    pe = Pe32(GAME_DLL)
    with open(WAR3_EXE, "rb") as f:
        war3_sha = hashlib.sha256(f.read()).hexdigest()

    results = []

    def check(tag: str, cond: bool, detail: str):
        results.append((tag, cond, detail))

    # ── 基线身份 ──
    check("B0", pe.sha256 == EXPECTED_GAME_SHA, f"Game.dll sha256={pe.sha256[:16]}..")
    check("B1", war3_sha == EXPECTED_WAR3_SHA, f"War3.exe sha256={war3_sha[:16]}..")

    # ── Q1: 主菜单 LAN 入口与提供器分派 ──
    f_840080 = pe.disasm_func(0x6F840080, 100)
    check(
        "Q1-1",
        has_ins(f_840080, "cmp", "0x424e4554")
        and has_ins(f_840080, "cmp", "0x4c4f4f50")
        and has_ins(f_840080, "cmp", "0x5443504e")
        and has_ins(f_840080, "call", "0x6f84ab40")
        and has_ins(f_840080, "call", "0x6f04f010"),
        "FUN_6f840080 4CC 分派 'BNET'(6f847440)/'LOOP'(6f845d60)/'TCPN'(6f84ab40) 并注册槽 0xe",
    )

    f_mm1c = pe.disasm_func(0x6F2CC960, 80)
    check(
        "Q1-2",
        has_ins(f_mm1c, "mov", "0x40090064")
        and has_exact_seq(f_mm1c, [("push", "8"), ("mov", "edi"), ("call", "0x6f2e4470")])
        and pe.rstr(0x6F985494) == "NETERROR_COULDNOTCONNECT",
        "MM case 0x1c (0x6f2cc960): 注销 0x40090064, kind==1→FUN_6f2e4470(8), 失败串 NETERROR_COULDNOTCONNECT",
    )

    # ── Q2: 屏 8 CLocalMultiplayerJoin ──
    vt8 = 0x6F98450C
    check(
        "Q2-0",
        (pe.r32(vt8 + 3 * 4), pe.r32(vt8 + 21 * 4), pe.r32(vt8 + 30 * 4), pe.r32(vt8 + 55 * 4))
        == (0x6F2D2140, 0x6F2D7820, 0x6F2D7C50, 0x6F2BDD90),
        "CLocalMultiplayerJoin vt=0x6f98450c slot3/21/30/55 逐槽吻合",
    )

    f_lmj55 = pe.disasm_func(0x6F2BDD90, 240)
    check(
        "Q2-1",
        pe.rstr(0x6F98507C) == "PlayerNameEditBox"
        and has_exact_seq(f_lmj55, [("push", "0xf"), ("call", "0x6f0b05f0")])
        and has_exact_seq(f_lmj55, [("push", "0x41"), ("mov", "esi"), ("call", "0x6f023e60")])
        and has_ins(f_lmj55, "call", "0x6f0b0450")
        and has_exact_seq(f_lmj55, [("push", "0x2f"), ("call", "0x6f023ed0")])
        and has_ins(f_lmj55, "call", "0x6f840df0"),
        "LMJoin::slot55: PlayerNameEditBox(+0x1c4) max=15, 读偏好 0x41 填初值, 读偏好 0x2f 设端口",
    )

    f_lmj_c0 = pe.disasm_func(0x6F2CD240, 60)
    check(
        "Q2-2",
        has_exact_seq(f_lmj_c0, [("push", "9"), ("mov", "esi"), ("call", "0x6f2e4350")])
        and pe.rstr(0x6F984FFC) == "NETERROR_NOPLAYERNAMESPECIFIED",
        "LMJoin case0 CreateButton (0x6f2cd240): 校验 +0x1c4 非空→FUN_6f2e4350(9), 空弹 NETERROR_NOPLAYERNAMESPECIFIED",
    )

    f_lmj_c1 = pe.disasm_func(0x6F2D8570, 60)
    check(
        "Q2-3",
        has_exact_seq(f_lmj_c1, [("push", "0xa"), ("mov", "esi"), ("call", "0x6f2e4350")])
        and has_ins(f_lmj_c1, "mov", "0x6f984ffc"),
        "LMJoin case1 LoadButton (0x6f2d8570): 校验 +0x1c4 非空→FUN_6f2e4350(10), 空弹 NETERROR_NOPLAYERNAMESPECIFIED",
    )

    f_lmj_c2 = pe.disasm_func(0x6F2D63F0, 120)
    check(
        "Q2-4",
        pe.rstr(0x6F9804A4) == "NETERROR_NOGAMESPECIFIED"
        and pe.rstr(0x6F97E868) == "ERROR_ID_GAMEFULL"
        and pe.rstr(0x6F97E8BC) == "NETERROR_JOINGAMEFAILED"
        and has_ins(f_lmj_c2, "mov", "0x6f9804a4")
        and has_ins(f_lmj_c2, "mov", "0x6f97e868"),
        "LMJoin case2 JoinButton (0x6f2d63f0): 玩家名非空→选中非空(NETERROR_NOGAMESPECIFIED)→未满员(ERROR_ID_GAMEFULL)",
    )

    f_lmj_c6 = pe.disasm_func(0x6F2D4DB0, 90)
    check(
        "Q2-5",
        has_ins(f_lmj_c6, "mov", "0x40090078")
        and has_ins(f_lmj_c6, "mov", "dword ptr [0x6fb69028], 8")
        and has_ins(f_lmj_c6, "push", "0xb")
        and has_ins(f_lmj_c6, "call", "0x6f2e4350"),
        "LMJoin case6 (0x6f2d4db0): kind==1→DAT_6fb69028=8 + FUN_6f2e4350(11) 进 GameChatroom",
    )

    f_2e4350 = pe.disasm_func(0x6F2E4350, 90)
    check(
        "Q2-6",
        has_ins(f_2e4350, "mov", "dword ptr [edi + 0x17c], eax")
        and has_exact_seq(f_2e4350, [("push", "0x41"), ("mov", "eax"), ("call", "0x6f025930")])
        and has_ins(f_2e4350, "push", "0xb")
        and has_ins(f_2e4350, "call", "0x6f3225f0"),
        "FUN_6f2e4350(target) 勘正 E-0125: 写 +0x17c=target + 玩家名写偏好 0x41 + 淡出→case 0xb",
    )

    # ── Q3: 屏 9 CLocalMultiplayerCreate ──
    vt9 = 0x6F984674
    check(
        "Q3-0",
        (pe.r32(vt9 + 3 * 4), pe.r32(vt9 + 21 * 4), pe.r32(vt9 + 30 * 4), pe.r32(vt9 + 55 * 4))
        == (0x6F2D1F40, 0x6F2D77E0, 0x6F2D7C40, 0x6F2BDA90),
        "CLocalMultiplayerCreate vt=0x6f984674 slot3/21/30/55 逐槽吻合",
    )

    f_lmc55 = pe.disasm_func(0x6F2BDA90, 230)
    check(
        "Q3-1",
        pe.rstr(0x6F984FA0) == "GameSpeedSlider"
        and pe.rstr(0x6F980580) == "GameSpeedValue"
        and has_ins(f_lmc55, "lea", "[ecx + 0x44]")
        and has_ins(f_lmc55, "call", "0x6f2a16f0")
        and has_ins(f_lmc55, "mov", "dword ptr [esi + 0x208], 0")
        and not has_ins(f_lmc55, "call", "0x6f2b4730"),
        "LMCreate::slot55: 偏好 0x44+min(v,1), 初始 panel=0 (MapInfoPanel 显/AdvOpt 隐), 零调用 0x6f2b4730 (7 对全启)",
    )

    f_speed = pe.disasm_func(0x6F2E6440, 60)
    check(
        "Q3-2",
        pe.rstr(0x6F97FF84) == "SLOW"
        and pe.rstr(0x6F97FF8C) == "NORMAL"
        and pe.rstr(0x6F97FF94) == "FAST"
        and pe.rstr(0x6F979CB4) == "UNKNOWN"
        and has_ins(f_speed, "cvttss2si", "[eax + 0x1f4]"),
        "LMCreate case4 FUN_6f2e6440: GameSpeedSlider(+0x1f4) 截断 0=SLOW/1=NORMAL/2=FAST/else=UNKNOWN → GameSpeedValue",
    )

    f_lmc_c2 = pe.disasm_func(0x6F2C7150, 10)
    f_lmc_c3 = pe.disasm_func(0x6F2D9530, 10)
    f_lmc_sw = pe.disasm_func(0x6F2E9410, 80)
    check(
        "Q3-3",
        has_exact_seq(f_lmc_c2, [("push", "0"), ("call", "0x6f2e9410")])
        and has_exact_seq(f_lmc_c3, [("push", "1"), ("call", "0x6f2e9410")])
        and has_ins(f_lmc_sw, "cmp", "dword ptr [edi + 0x208], ebx")
        and has_ins(f_lmc_sw, "push", "0xe"),
        "LMCreate case2(AdvOptBtn→0 MapInfoPanel)/case3(MapInfoBtn→1 AdvOptPanel) → FUN_6f2e9410 面板切换体",
    )

    f_lmc_c5 = pe.disasm_func(0x6F2DBCC0, 40)
    check(
        "Q3-4",
        has_ins(f_lmc_c5, "call", "0x6f29be90") and has_ins(f_lmc_c5, "call", "0x6f2e74c0"),
        "LMCreate case5 (0x6f2dbcc0): 读 MapListBox 选中路径→FUN_6f2e74c0 刷新 MapInfoPane",
    )

    f_lmc_c0 = pe.disasm_func(0x6F2CD000, 150)
    f_lmc_c6 = pe.disasm_func(0x6F2D4040, 90)
    check(
        "Q3-5",
        pe.rstr(0x6F97FF54) == "NETERROR_NOMAPSELECTED"
        and pe.rstr(0x6F97FF6C) == "NETERROR_MAPLOADERROR"
        and pe.rstr(0x6F984F94) == "GAMENAME"
        and has_ins(f_lmc_c0, "call", "0x6f2c1510")
        and has_ins(f_lmc_c0, "call", "0x6f283320")
        and has_ins(f_lmc_c6, "mov", "0x40090073")
        and has_ins(f_lmc_c6, "mov", "dword ptr [0x6fb69028], 8")
        and has_ins(f_lmc_c6, "push", "0xb")
        and has_ins(f_lmc_c6, "call", "0x6f2e42f0"),
        "LMCreate case0 Play + case6 (0x6f2d4040): 打包 adv_flags→GAMENAME+pref0x41→kind==1 写 DAT_6fb69028=8 + FUN_6f2e42f0(11)",
    )

    f_2e42f0 = pe.disasm_func(0x6F2E42F0, 50)
    check(
        "Q3-6",
        has_ins(f_2e42f0, "mov", "dword ptr [esi + 0x174], eax")
        and has_ins(f_2e42f0, "push", "8")
        and has_ins(f_2e42f0, "call", "0x6f3225f0"),
        "FUN_6f2e42f0(target): 写 +0x174=target + 淡出→case 8 (0x6f2af0e0)→case 0xa SetScreen([+0x174])",
    )

    # ── Q4: 屏 10 CLocalMultiplayerLoad ──
    vt10 = 0x6F9847E0
    check(
        "Q4-0",
        (pe.r32(vt10 + 3 * 4), pe.r32(vt10 + 21 * 4), pe.r32(vt10 + 30 * 4), pe.r32(vt10 + 55 * 4))
        == (0x6F2D22F0, 0x6F2D7860, 0x6F2D7C60, 0x6F2BE0E0),
        "CLocalMultiplayerLoad vt=0x6f9847e0 slot3/21/30/55 (0x6f2be0e0) 逐槽吻合",
    )

    f_lml55 = pe.disasm_func(0x6F2BE0E0, 140)
    check(
        "Q4-1",
        pe.rstr(0x6F9807F4) == "GameSettingsPanel"
        and pe.rstr(0x6F980808) == "FileListFrame"
        and pe.rstr(0x6F97BAD4) == "MapListBox"
        and pe.rstr(0x6F97BAE0) == "MapInfoPane"
        and pe.rstr(0x6F979808) == "OKButton"
        and pe.rstr(0x6F979814) == "CancelButton"
        and has_exact_seq(f_lml55, [("push", "1"), ("mov", "eax"), ("mov", "dword ptr [esi + 0x1c0], eax"), ("call", "0x6f29e5b0")])
        and has_ins(f_lml55, "cmp", "dword ptr [ecx + 0x1f0], 1")
        and has_ins(f_lml55, "mov", "dword ptr [eax + 0x180], 0x3e29999a"),
        "LMLoad::slot55 (0x6f2be0e0): 复用 FileListFrame+MapListBox FUN_6f29e5b0(1) Save 模式 1, count>1 选 idx=1, MapInfoPane+OK/Cancel",
    )

    f_lml_c0 = pe.disasm_func(0x6F2CD2E0, 130)
    f_lml_c3 = pe.disasm_func(0x6F2D4120, 90)
    check(
        "Q4-2",
        pe.rstr(0x6F9807B8) == "NETERROR_NOSAVEDGAMESELECTED"
        and has_ins(f_lml_c0, "push", "0x41")
        and has_ins(f_lml_c0, "call", "0x6f283320")
        and has_ins(f_lml_c3, "mov", "0x40090073")
        and has_ins(f_lml_c3, "mov", "dword ptr [0x6fb69028], 0xa")
        and has_ins(f_lml_c3, "push", "0xb")
        and has_ins(f_lml_c3, "call", "0x6f2e4410"),
        "LMLoad case0 OK + case3 (0x6f2d4120): 空选弹 NETERROR_NOSAVEDGAMESELECTED, kind==1 写 DAT_6fb69028=0xa + FUN_6f2e4410(11)",
    )

    f_2e4410 = pe.disasm_func(0x6F2E4410, 50)
    check(
        "Q4-3",
        has_ins(f_2e4410, "mov", "dword ptr [esi + 0x178], eax")
        and has_ins(f_2e4410, "push", "5")
        and has_ins(f_2e4410, "call", "0x6f3225f0"),
        "FUN_6f2e4410(target) 闭 E-0273 case7 触发源: 写 +0x178=target + 淡出→case 5 (0x6f2af140)→case 7 SetScreen([+0x178])",
    )

    # ── Q5: 屏 11 CGameChatroom ──
    vt11 = 0x6F982F7C
    check(
        "Q5-0",
        (pe.r32(vt11 + 3 * 4), pe.r32(vt11 + 21 * 4), pe.r32(vt11 + 30 * 4), pe.r32(vt11 + 55 * 4))
        == (0x6F2D1B70, 0x6F2D7740, 0x6F2D7C20, 0x6F2BCD60),
        "CGameChatroom vt=0x6f982f7c slot3/21/30/55 逐槽吻合",
    )

    f_gc55 = pe.disasm_func(0x6F2BCD60, 180)
    check(
        "Q5-1",
        pe.rstr(0x6F97EF70) == "ChatTextArea"
        and pe.rstr(0x6F98322C) == "ChatEditBox"
        and pe.rstr(0x6F983270) == "GameNameValue"
        and pe.rstr(0x6F983280) == "StartGameButton"
        and has_exact_seq(f_gc55, [("push", "0xfe"), ("call", "0x6f0b05f0")])
        and has_ins(f_gc55, "call", "0x6f0b0130")
        and has_ins(f_gc55, "call", "0x6f0b0170"),
        "Chatroom::slot55: TeamSetup+ChatTextArea+ChatEditBox(max=0xfe, case5/case4)+GameNameValue+MapInfoPane+Start/Cancel",
    )

    f_gc_c5 = pe.disasm_func(0x6F2DC3E0, 90)
    check(
        "Q5-2",
        pe.rstr(0x6F98281C) == "|CFFFED312%s:|R %s"
        and has_ins(f_gc_c5, "push", "0x6f98281c")
        and has_ins(f_gc_c5, "cmp", "al, 0x2f")
        and has_ins(f_gc_c5, "cmp", "eax, 0x424e4554"),
        "Chatroom case5 (0x6f2dc3e0): 聊天发送回显 '|CFFFED312%s:|R %s' (仅 BNET 拦 '/' 命令)",
    )

    f_gc_c1 = pe.disasm_func(0x6F2C8C90, 20)
    f_2e4220 = pe.disasm_func(0x6F2E4220, 60)
    f_2e2790 = pe.disasm_func(0x6F2E2790, 90)
    check(
        "Q5-3",
        has_ins(f_gc_c1, "jmp", "0x6f2e4220")
        and has_ins(f_2e4220, "push", "0x10")
        and has_ins(f_2e4220, "call", "0x6f3225f0")
        and has_ins(f_2e2790, "mov", "ecx, dword ptr [0x6fb69028]")
        and has_ins(f_2e2790, "call", "0x6f2e6520")
        and has_ins(f_2e2790, "mov", "dword ptr [0x6fb69028], 0x11"),
        "Chatroom case1→FUN_6f2e4220→case 0x10→case 0x12→FUN_6f2e2790 消费 DAT_6fb69028 SetScreen 返回并重置 0x11",
    )

    # ── Q6: 四屏角层序列请求 (slot30 + 离屏 thunk + 门动) + slot21 ESC ──
    for tag, va, layer, w0, w1_enter, tag_enter in [
        ("Q6-1", 0x6F2E3990, 4, 0x0E, 0, 0x0C),  # LMJoin
        ("Q6-2", 0x6F2E3930, 4, 0x0F, 0, 0x09),  # LMCreate
        ("Q6-3", 0x6F2E39F0, 4, 0x0F, 0, 0x06),  # LMLoad
        ("Q6-4", 0x6F2E3870, 4, 0x0B, 0, 0x0F),  # Chatroom
    ]:
        ins = pe.disasm_func(va, 40)
        ok = (
            has_ins(ins, "push", hex(tag_enter) if tag_enter >= 10 else str(tag_enter))
            and has_ins(ins, "mov", f"dword ptr [ebp - 8], {hex(w0)}")
            and has_ins(ins, "mov", f"dword ptr [ebp - 4], {w1_enter}")
            and has_ins(ins, "mov", f"ecx, {layer}")
            and has_ins(ins, "mov", f"dword ptr [ebp - 0x10], {hex(w0)}")
            and has_ins(ins, "mov", "dword ptr [ebp - 0xc], 2")
            and has_ins(ins, "call", "0x6f2e9660")
        )
        check(
            tag,
            ok,
            f"slot30 @ {va:#x}: layer={layer} {{{w0:#x},0}} f0(cont,tag={tag_enter:#x}) → {{{w0:#x},2}} f1",
        )

    for tag, va, w0, tag_leave in [
        ("Q6-5", 0x6F2AF110, 0x0E, 0x0D),  # LMJoin case 0xb
        ("Q6-6", 0x6F2AF0E0, 0x0F, 0x0A),  # LMCreate case 8
        ("Q6-7", 0x6F2AF140, 0x0F, 0x07),  # LMLoad case 5
        ("Q6-8", 0x6F2AF080, 0x0B, 0x12),  # Chatroom case 0x10
    ]:
        ins = pe.disasm_func(va, 25)
        t_str = hex(tag_leave) if tag_leave >= 10 else str(tag_leave)
        ok = (
            has_ins(ins, "push", t_str)
            and has_ins(ins, "mov", f"dword ptr [ebp - 8], {hex(w0)}")
            and has_ins(ins, "mov", "dword ptr [ebp - 4], 1")
            and has_ins(ins, "mov", "ecx, 4")
            and has_ins(ins, "call", "0x6f2e9660")
        )
        check(tag, ok, f"leave thunk @ {va:#x}: layer=4 {{{w0:#x},1}} f0(cont,tag={tag_leave:#x})")

    f_door = pe.disasm_func(0x6F2AF5F0, 70)
    check(
        "Q6-9",
        has_ins(f_door, "mov", "dword ptr [ebp - 0x1c], 0x12")
        and has_ins(f_door, "mov", "dword ptr [ebp - 0x18], 3")
        and has_ins(f_door, "mov", "dword ptr [ebp - 0xc], 0xf")
        and has_ins(f_door, "mov", "dword ptr [ebp - 0x10], 0x12")
        and has_ins(f_door, "mov", "dword ptr [ebp - 8], 4"),
        "LMCreate 门动 FUN_6f2af5f0: open(1)→层2 {0x12,3}→{0xf,2} tag 0xb; close(0)→层2 {0x12,3,4} tag 0xc",
    )

    check(
        "Q6-10",
        has_ins(pe.disasm_func(0x6F2D7820, 25), "call", "0x6f2e4350")
        and has_ins(pe.disasm_func(0x6F2D77E0, 25), "call", "0x6f2e42f0")
        and has_ins(pe.disasm_func(0x6F2D7860, 25), "call", "0x6f2e4410")
        and has_ins(pe.disasm_func(0x6F2D7740, 25), "call", "0x6f2cf8d0"),
        "四屏 slot21 ESC(0x200): 8→6f2e4350(2) / 9→6f2e42f0(8) / 10→6f2e4410(8) / 11→6f2cf8d0(→Cancel)",
    )

    passed = sum(1 for _, ok, _ in results if ok)
    total = len(results)
    lines = [
        "# E-0323 零桥真字节取证摘要：局域网菜单四屏全链（8/9/10/11）",
        f"# Game.dll sha256: {pe.sha256}",
        f"# War3.exe sha256: {war3_sha}",
        f"# RESULT: {passed}/{total} PASS",
        "",
    ]
    for tag, ok, detail in results:
        lines.append(f"[{'PASS' if ok else 'FAIL'}] {tag}: {detail}")

    text = "\n".join(lines) + "\n"
    os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
    with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)

    h = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print(f"E-0323 probe: {passed}/{total} PASS, summary sha256={h}")
    if passed != total:
        for tag, ok, detail in results:
            if not ok:
                print(f"  FAIL {tag}: {detail}")
        sys.exit(1)


if __name__ == "__main__":
    main()
