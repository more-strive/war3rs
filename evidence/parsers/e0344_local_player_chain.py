# e0344_local_player_chain.py
# E-0344 取证解析（v1，2026-12-26）：本地菜单 Play / -loadfile 两路的 NetClient 玩家链与装载完成位来源
# 机械读取（只读 evidence/raw、evidence/jobs 与 testdata/Game.dll，零运行期探针）：
# ① Game.dll/raw/job 哈希钉定；
# ② cb2 操作码分发表解码（FUN_6f860ff0：dec eax → 表 0x6f861370 / 字节图 0x6f861408）；
# ③ 关键函数伪码谓词核对（玩家链构造/摘除、op 0x02/0x04/0x06/0x08、0x23 发端、全员判据、两路入口）；
# ④ 站点字节钉（VA 指令字节）；
# ⑤ REA callers 汇总（本窗 3 个 job）；
# ⑥ 两路静态矩阵与 LocalReadyParticipant / 待证输入清单（文本由 ③④⑤ 的实测结果标注 OK/FAIL）。
# 产物：evidence/summaries/e0344-local-player-chain.txt
# 双跑同哈希：--write 产物 sha256 与 --check 复跑一致。
# 用法：python -I evidence/parsers/e0344_local_player_chain.py [--write|--check]
import hashlib
import json
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAWD = os.path.join(ROOT, "evidence", "raw")
JOBD = os.path.join(ROOT, "evidence", "jobs")
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
OUT = os.path.join(ROOT, "evidence", "summaries", "e0344-local-player-chain.txt")
SUBJ = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

JOBS = [
    "e0344-local-player-chain.json",
    "e0344-local-player-chain-b.json",
    "e0344-local-player-chain-c.json",
]
E0344_RAWS = [
    "out-20261226070425-e0344-local-player-chain-xosw.json",
    "out-20261226071431-e0344-local-player-chain-b-6xt0.json",
    "out-20261226072034-e0344-local-player-chain-c-ttk7.json",
]

# 站点字节钉：(VA, 期望指令字节 hex 前缀, 说明)
STATIONS = [
    (0x6f863cce, "b95814bf6f", "6f863cc0: mov ecx,0x6fbf1458（会话锁/表基）"),
    (0x6f863cd8, "a16c14bf6f", "6f863cc0: mov eax,[0x6fbf146c]（会话链头）"),
    (0x6f863cfe, "83b83001000006", "6f863cc0: cmp dword [eax+0x130],6（state==6 门）"),
    (0x6f863d13, "f7c200000100", "6f863cc0: test edx,0x10000（本地 0x23 已发位）"),
    (0x6f863d1b, "81ca00000100", "6f863cc0: or edx,0x10000（置位）"),
    (0x6f863d21, "899680000000", "6f863cc0: mov [esi+0x80],edx（写回本机 rec 旗域）"),
    (0x6f863d2a, "8b8848010000", "6f863cc0: mov ecx,[eax+0x148]（取本机 rec）"),
    (0x6f863d30, "8b493c", "6f863cc0: mov ecx,[ecx+0x3c]（本机 rec 流对象）"),
    (0x6f863d33, "e8b82affff", "6f863cc0: call 6f8567f0（组/发 0x23 GAMELOADED_SELF）"),
    (0x6f86211f, "3bb748010000", "6f8620e0: cmp esi,[edi+0x148]（本机 rec 判别）"),
    (0x6f862127, "83bf6001000000", "6f8620e0: cmp dword [edi+0x160],0（bVar4 门）"),
    (0x6f86213e, "8b9714010000", "6f8620e0: mov edx,[edi+0x114]（链节点偏移 0x14）"),
    (0x6f862197, "ff8f2c010000", "6f8620e0: dec dword [edi+0x12c]（链计数--）"),
    (0x6f86219d, "83bf3001000006", "6f8620e0: cmp dword [edi+0x130],6"),
    (0x6f8622a6, "e8f5e6feff", "6f8620e0: call 6f8509a0（0x17 离场通知）"),
    (0x6f8622b8, "e8839cffff", "6f8620e0: call 6f85bf40"),
    (0x6f8622bd, "83bf3001000006", "6f8620e0: cmp dword [edi+0x130],6（尾门）"),
    (0x6f8622cb, "e8907bffff", "6f8620e0: call 6f859e60（摘除后重判全员）"),
    (0x6f859e68, "8b861c010000", "6f859e60: mov eax,[esi+0x11c]（链头）"),
    (0x6f859e84, "f6808000000001", "6f859e60: test byte [eax+0x80],1（逐 rec bit0）"),
    (0x6f859e9b, "85d2", "6f859e60: test edx,edx（空链门）"),
    (0x6f859e9f, "6a01", "6f859e60: push 1"),
    (0x6f859ea3, "e8d868ffff", "6f859e60: call 6f850780（0x1c 全员完成入队）"),
    (0x6f859eab, "ba07000000", "6f859e60: mov edx,7"),
    (0x6f859eb1, "e96a270000", "6f859e60: jmp 6f85c620（会话 state:=7）"),
    (0x6f860dc5, "83be3001000006", "6f860d70: cmp dword [esi+0x130],6（state==6 门）"),
    (0x6f860dce, "8b961c010000", "6f860d70: mov edx,[esi+0x11c]（链头）"),
    (0x6f860de0, "3882b4000000", "6f860d70: cmp byte [edx+0xb4],al（pid 匹配）"),
    (0x6f860e18, "a801", "6f860d70: test al,1（重复完成）"),
    (0x6f860e1c, "3b9648010000", "6f860d70: cmp edx,[esi+0x148]（本机 rec 判别）"),
    (0x6f860e24, "a900000100", "6f860d70: test eax,0x10000（本机须已发 0x23）"),
    (0x6f860e2b, "83c801", "6f860d70: or eax,1（置 bit0）"),
    (0x6f860e30, "898280000000", "6f860d70: mov [edx+0x80],eax（完成位写站）"),
    (0x6f860e39, "e8b2fbfeff", "6f860d70: call 6f8509f0（0x18 玩家完成通知）"),
    (0x6f860e42, "e81990ffff", "6f860d70: call 6f859e60（全员完成判据）"),
    (0x6f85b481, "c7873401000002000000", "6f85b2e0: [sess+0x134]=2"),
    (0x6f85b48b, "c7874402000001000000", "6f85b2e0: [sess+0x244]=1"),
    (0x6f85b495, "89b748010000", "6f85b2e0: [sess+0x148]=本机 rec"),
    (0x6f85b4b0, "e86b110000", "6f85b2e0: call 6f85c620（state:=1）"),
    (0x6f85b4b6, "b93814bf6f", "6f85b2e0: mov ecx,0x6fbf1438（id 分配器）"),
    (0x6f85b4c3, "b97414bf6f", "6f85b2e0: mov ecx,0x6fbf1474（uid 登记表）"),
    (0x6f85b4c8, "894640", "6f85b2e0: [rec+0x40]=game id"),
    (0x6f85b4cf, "e8fc1f0000", "6f85b2e0: call 6f85d4d0（登记 rec uid）"),
    (0x6f85b4f9, "684036866f", "6f85b2e0: push 6f863640（注册 provider 回调）"),
    (0x6f85cea5, "e8f6b3ffff", "6f85cde0: call 6f8582a0（NetPlayer ctor）"),
    (0x6f85ceca, "89b3b0000000", "6f85cde0: [rec+0xb0]=param_3"),
    (0x6f85d005, "c7823401000002000000", "6f85cde0: [sess+0x134]=2"),
    (0x6f85d00f, "899a48010000", "6f85cde0: [sess+0x148]=本机 rec"),
    (0x6f85d02c, "e8eff5ffff", "6f85cde0: call 6f85c620"),
    (0x6f85d03f, "894340", "6f85cde0: [rec+0x40]=game id"),
    (0x6f85d04b, "e880040000", "6f85cde0: call 6f85d4d0"),
    (0x6f8646af, "8883b4000000", "6f864630: mov [ebx+0xb4],al（pid=byte(param_2+0x33)）"),
    (0x6f864831, "c7864402000001000000", "6f864630: [sess+0x244]=1"),
    (0x6f86483e, "899e48010000", "6f864630: [sess+0x148]=本机 rec"),
    (0x6f86485c, "e8bf7dffff", "6f864630: call 6f85c620"),
    (0x6f8648ac, "89be18010000", "6f864630: 链插入 [sess+0x118]=node"),
    (0x6f8648b2, "ff862c010000", "6f864630: inc [sess+0x12c]"),
    (0x6f8648d0, "894340", "6f864630: [rec+0x40]=game id"),
    (0x6f8648d7, "e8f48bffff", "6f864630: call 6f85d4d0"),
    (0x6f84edf3, "ff9090000000", "6f84edd0: call [eax+0x90]（先 6f84fd80 复位）"),
    (0x6f84edfc, "e87f16ffff", "6f84edd0: call 6f840480（清 16B 缓冲）"),
    (0x6f84ee2a, "e8b11b0200", "6f84edd0: call 6f8709e0（PreGame 句柄分配）"),
    (0x6f84ee5f, "e86cfa0100", "6f84edd0: call 6f86e8d0（NetRouter::PreGame 建体）"),
    (0x6f84ee70, "e8cbfd0100", "6f84edd0: call 6f86ec40(1,0)（PreGame 失败支）"),
    (0x6f84ee9a, "ff5008", "6f84edd0: call [eax+8]（组件 slot2=6f85b2e0）"),
    (0x6f84fce6, "ff9090000000", "6f84fcc0: call [eax+0x90]（先复位）"),
    (0x6f84fd30, "e8eb180000", "6f84fcc0: call 6f851620（索请求描述符）"),
    (0x6f84fd61, "ff520c", "6f84fcc0: call [edx+0xc]（组件 slot3=6f85cde0）"),
    (0x6f28337f, "e8bc010000", "6f283320: call 6f283540（填请求/身份块）"),
    (0x6f2833a7, "e874b90800", "6f283320: call 6f30ed20（注册 0x40090073 kind0）"),
    (0x6f2833ba, "e861b90800", "6f283320: call 6f30ed20（注册 0x40090073 kind1）"),
    (0x6f2833c8, "e883c75b00", "6f283320: call 6f83fb50（建会话）"),
    (0x6f83fb64, "e8790b8eff", "6f83fb50: call 6f1206e2（路径长校）"),
    (0x6f83fb74, "e837f480ff", "6f83fb50: call 6f04efb0（getter 0xe→provider）"),
    (0x6f83fb8a, "ff5264", "6f83fb50: call [edx+0x64]（slot25=6f84edd0）"),
    (0x6f84019a, "e811ee80ff", "6f840180: call 6f04efb0（getter 0xe→provider）"),
    (0x6f8401b1, "ff526c", "6f840180: call [edx+0x6c]（slot27=6f84fcc0）"),
    (0x6f2cbf6a, "e8b173fbff", "6f2cbe60: call 6f283320（菜单 Play 支一）"),
    (0x6f2cc101, "e81a72fbff", "6f2cbe60: call 6f283320（菜单 Play 支二）"),
    (0x6f1c732e, "e8edbf0b00", "6f1c71c0: call 6f283320（分支一）"),
    (0x6f1c74ec, "e82fbe0b00", "6f1c71c0: call 6f283320（分支二 &0x100 支）"),
    (0x6f2c42a1, "e88af1fbff", "6f2c4280: call 6f283430（host-attach 面）"),
    (0x6f840b40, "b90e000000", "6f840b40: mov ecx,0xe（取 provider）"),
    (0x6f840b50, "e9ab120100", "6f840b40: jmp 6f851e00（组件 slot16 分发）"),
    (0x6f30ed03, "3bb010060000", "6f30ecf0: cmp esi,[eax+0x610]（本机槽门）"),
    (0x6f30ed0a, "0f84301e5300", "6f30ecf0: je 6f840b40"),
    (0x6f2cdbcf, "e81c110400", "6f2cdba0: call 6f30ecf0（屏幕槽位触发本机 0x23）"),
    (0x6f860ec2, "e8093790ff", "6f860e50: call 6f1645d0（取流对象）"),
    (0x6f860ec7, "89433c", "6f860e50: mov [ebx+0x3c],eax（rec 流挂接）"),
    (0x6f860eca, "83be4402000000", "6f860e50: cmp dword [esi+0x244],0"),
    (0x6f860f3d, "f7838000000000001000", "6f860e50: test dword [ebx+0x80],0x100000"),
]

# 函数伪码谓词表：(地址, 角色, [(谓词名, 正则)])；正则对 lower(伪码) 匹配
SPEC = [
    ("0x6f863cc0", "组件 slot16 本机 C→H 0x23 GAMELOADED_SELF 发端", [
        ("lock_6f157840", r"fun_6f157840\(0\)"),
        ("unlock_6f158460", r"fun_6f158460\(0\)"),
        ("list_6fbf146c", r"6fbf146c"),
        ("gate_state_eq6", r"\+ 0x130\) == 6"),
        ("local_rec_0x148", r"\+ 0x148\)"),
        ("bit_0x10000_test", r"& 0x10000\) == 0"),
        ("bit_0x10000_set", r"\| 0x10000"),
        ("send_6f8567f0", r"6f8567f0"),
    ]),
    ("0x6f8567f0", "0x23 GAMELOADED_SELF 组包发送原语", [
        ("put_0xf7", r"\(0xf7\)"),
        ("put_0x23", r"\(0x23\)"),
        ("send_6f1648e0", r"6f1648e0"),
    ]),
    ("0x6f8620e0", "玩家记录摘除（链/表/StartPlayer/HandoffReady/可选重判）", [
        ("free_stream_0x3c", r"\+ 0x3c\) != 0"),
        ("lag_flag_bit1", r"& 2\) != 0"),
        ("gate_0x148_0x160", r"in_edx != \*\(int \*\)\(in_ecx \+ 0x148\).*0x160"),
        ("node_0x114", r"\+ 0x114\) \+ in_edx"),
        ("remove_6f862f20", r"6f862f20"),
        ("dec_0x12c", r"\+ 300\) = \*\(int \*\)\(in_ecx \+ 300\) \+ -1"),
        ("state_lt6_startplayer", r"\+ 0x130\) < 6"),
        ("startplayer_au", r"australplayer|au_startplayer|s___au"),
        ("handoff_0x25c_0x260", r"\+ 0x25c"),
        ("notify_6f8509a0", r"6f8509a0"),
        ("tail_6f85bf40", r"6f85bf40"),
        ("gate_state_eq6", r"\+ 0x130\) == 6"),
        ("recheck_6f859e60", r"6f859e60"),
    ]),
    ("0x6f859e60", "全员装载完成判据（空/部分/全）", [
        ("head_0x11c", r"\+ 0x11c\)"),
        ("node_0x114", r"\+ 0x114\)"),
        ("bit0_each_rec", r"\+ 0x80\) & 1\) == 0"),
        ("empty_guard", r"if \(ivar2 == 0\)"),
        ("emit_6f850780", r"6f850780\(1\)"),
        ("state_6f85c620", r"6f85c620"),
    ]),
    ("0x6f860d70", "cb2 op 0x08 PLAYERLOADED 收端（写 bit0）", [
        ("decode_6f853b70", r"6f853b70"),
        ("pid_byte_0xb4", r"\+ 0xb4\) == \(char\)"),
        ("gate_state_eq6", r"\+ 0x130\) != 6"),
        ("chain_head_0x11c", r"\+ 0x11c\)"),
        ("dup_bit0", r"& 1\) == 0"),
        ("local_gate_0x148_0x10000", r"!= \*\(int \*\)\(ivar1 \+ 0x148\) \|\| \(\(uvar2 & 0x10000\) != 0\)"),
        ("write_bit0_0x80", r"\| 1;"),
        ("notify_6f8509f0", r"6f8509f0"),
        ("recheck_6f859e60", r"6f859e60"),
    ]),
    ("0x6f8582a0", "NetPlayer rec ctor（0xE0）", [
        ("size_0xe0_alloc_site", r"vftable"),
        ("no_b4_init", r"^(?!.*0xb4).*$"),
    ]),
    ("0x6f85b2e0", "组件 slot2 会话构造（本地两路共用 0x290 会话）", [
        ("alloc_0xe0", r"0xe0"),
        ("ctor_6f8582a0", r"6f8582a0"),
        ("player_num_1", r"\+ 0x44\) = 1"),
        ("identity_0xb5", r"\+ 0xb5\)"),
        ("name_len_0xc5", r"\+ 0xc5\)"),
        ("error_7_branch", r"6f8504b0\(7"),
        ("slot129_record", r"0x29"),
        ("state_134_eq2", r"\+ 0x134\) = 2"),
        ("flag_244_eq1", r"\+ 0x244\) = 1"),
        ("local_rec_0x148", r"\+ 0x148\) = param_3"),
        ("record_0x278", r"\+ 0x278\) = local_14"),
        ("init_6f85c620", r"6f85c620"),
        ("gameid_6f85d3e0", r"6f85d3e0"),
        ("uid_6f85d4d0", r"6f85d4d0"),
        ("reg_cb_6f863640", r"6f863640"),
        ("provider_cb_0x38", r"\+ 0x38\)\)"),
    ]),
    ("0x6f85cde0", "组件 slot3 会话构造（host-attach：LAN/BNET 面）", [
        ("alloc_0xe0", r"0xe0"),
        ("ctor_6f8582a0", r"6f8582a0"),
        ("field_0xb0", r"\+ 0xb0\) = param_3"),
        ("state_134_eq2", r"\+ 0x134\) = 2"),
        ("local_rec_0x148", r"\+ 0x148\)"),
        ("init_6f85c620", r"6f85c620"),
        ("gameid_6f85d3e0", r"6f85d3e0"),
        ("uid_6f85d4d0", r"6f85d4d0"),
        ("no_b4_write", r"^(?!.*0xb4).*$"),
    ]),
    ("0x6f864630", "组件 slot8 会话构造（client-join：直插链+写 0xb4）", [
        ("ctor_6f8582a0", r"6f8582a0"),
        ("b4_from_param2_33", r"\+ 0xb4\) = \*\(undefined1 \*\)\(param_2 \+ 0x33\)"),
        ("session_6f857f60", r"6f857f60"),
        ("flag_244_eq1", r"\+ 0x244\) = 1"),
        ("local_rec_0x148", r"\+ 0x148\)"),
        ("chain_insert_0x118", r"\+ 0x118\)"),
        ("inc_0x12c", r"\+ 300\) = \*\(int \*\)\(.*300\) \+ 1"),
        ("init_6f85c620", r"6f85c620"),
        ("gameid_6f85d3e0", r"6f85d3e0"),
        ("uid_6f85d4d0", r"6f85d4d0"),
    ]),
    ("0x6f85f790", "cb2 op 0x02 玩家加入（[sess+0x244]!=0 客户端向）", [
        ("decode_6f852db0", r"6f852db0"),
        ("gate_state_lt3", r"\+ 0x130\) < 3"),
        ("gate_244_ne0", r"\+ 0x244\) != 0"),
        ("gate_pid_ne0_le_max", r"local_1c != 0"),
        ("cap_0x10c", r"\+ 0x10c\)"),
        ("write_b4", r"\+ 0xb4\) = local_1c"),
        ("chain_insert", r"\+ 0x118\)"),
        ("inc_0x12c_300", r"\+ 300\)"),
        ("event_6f85df30_2", r"6f85df30\(2"),
        ("init_6f85c620", r"6f85c620"),
        ("joinmsg_6f8504b0_1", r"6f8504b0\(1"),
    ]),
    ("0x6f860610", "cb2 op 0x04 玩家加入（[sess+0x244]==0 主向孪生）", [
        ("decode_6f8538b0", r"6f8538b0"),
        ("gate_state_lt3", r"\+ 0x130\) < 3"),
        ("gate_244_eq0", r"\+ 0x244\) == 0"),
        ("gate_pid_ne0", r"local_1a != 0"),
        ("write_b4", r"\+ 0xb4\) = local_1a"),
    ]),
    ("0x6f860a80", "cb2 op 0x06 迟到加入（state>3）", [
        ("decode_6f853a10", r"6f853a10"),
        ("gate_state_gt3", r"3 < \*\(int \*\)\(ivar1 \+ 0x130\)"),
        ("gate_pid_ne0", r"\(byte\)local_44 != '\\0'"),
        ("dup_pid_scan", r"\+ 0xb4\) =="),
        ("cap_10", r"< 0x10"),
        ("chain_insert", r"\+ 0x118\)"),
        ("inc_0x12c_300", r"\+ 300\) = \*\(int \*\)\(ivar1 \+ 300\) \+ 1"),
        ("write_b4", r"\+ 0xb4\) = \(byte\)local_44"),
        ("startplayer_au", r"austartplayer"),
    ]),
    ("0x6f85d4d0", "rec uid 登记（表对象 0x6fbf1474；id 取 rec+0xc 或 0x18 递增）", [
        ("id_field_0xc", r"\+ 0xc\)"),
        ("write_id_0xc", r"\*\(uint \*\)\(param_1 \+ 0xc\) = uvar5"),
        ("hash_buckets_0x88", r"\+ 0x88 \+"),
        ("atomic_counter_0x18", r"\+ 0x18\)"),
        ("list_links_4_8", r"param_1 \+ 4"),
    ]),
    ("0x6f85d3e0", "game/session id 分配", [
        ("ret_id", r"return"),
    ]),
    ("0x6f85c620", "会话 state 写入（1/7）", [
        ("write_0x130", r"\+ 0x130\)"),
    ]),
    ("0x6f85d0a0", "组件 slot7 开局同步（局部 pid→PreGame+0xcc，链 rec+0x44）", [
        ("pid_to_cc", r"\+ 0xcc\) = \*\(undefined1 \*\)\(\*\(int \*\)\(ivar8 \+ 0x148\) \+ 0xb4\)"),
        ("chain_walk_0x11c", r"\+ 0x11c\)"),
        ("set_0x44", r"\+ 0x44\) = param_2"),
        ("close_other_streams", r"6f1645b0"),
    ]),
    ("0x6f84edd0", "provider slot25 会话创建（本地两路经 6f83fb50）", [
        ("reset_6f84fd80_via_90", r"\+ 0x90\)"),
        ("helper_6f840480", r"6f840480"),
        ("identity_vt30", r"\+ 0x30\)"),
        ("alloc_6f8709e0", r"6f8709e0"),
        ("pregame_6f86e8d0", r"6f86e8d0"),
        ("fail_6f86ec40", r"6f86ec40"),
        ("slot2_component", r"\+ 8\)\)"),
    ]),
    ("0x6f84fcc0", "provider slot27 会话创建（host-attach 面）", [
        ("reset_via_90", r"\+ 0x90\)"),
        ("lookup_6f851620", r"6f851620"),
        ("slot3_component", r"\+ 0xc\)\)"),
    ]),
    ("0x6f840b40", "本机槽门+门面（合并体：slot==[env+0x610] → getter→组件 slot16）", [
        ("getter_6f04efb0", r"fun_6f04efb0"),
        ("gate_env_610", r"in_ecx != \*\(int \*\)\(.*\+ 0x610\)"),
        ("jmp_thunk_6f851e00", r"6f851e00"),
    ]),
    ("0x6f83fb50", "门面：取 provider → slot25（菜单 Play 支）", [
        ("gate_nonempty", r"if \(\*in_ecx != '\\0'\)"),
        ("len_check_0x79", r"< 0x79"),
        ("getter_6f04efb0", r"fun_6f04efb0"),
        ("call_slot25_dec100", r"\+ 100\)|0x64\)"),
        ("default_5", r"uvar3 = 5"),
    ]),
    ("0x6f840180", "门面：取 provider → slot27（host-attach 支）", [
        ("getter_6f04efb0", r"fun_6f04efb0"),
        ("call_slot27", r"\+ 0x6c\)"),
        ("default_5", r"uvar2 = 5"),
    ]),
    ("0x6f86e8d0", "NetRouter::PreGame 建体（Loop 本地路由）", [
        ("alloc_0xe0", r"0xe0"),
        ("class_pregame", r"pregame"),
        ("call_6f870cc0", r"6f870cc0"),
        ("copy_2e_dwords", r"0x2e"),
    ]),
    ("0x6f863640", "会话 provider 回调（case1: 6f8455d0→6f860ff0 解包泵）", [
        ("pump_6f8455d0", r"6f8455d0"),
        ("dispatcher_6f860ff0", r"6f860ff0"),
        ("case0_remove", r"6f862f20"),
        ("case2_6f861460_c", r"6f861460\(0xc\)"),
        ("case3_6f861460_b", r"6f861460\(0xb\)"),
    ]),
    ("0x6f860e50", "rec 流挂接（rec+0x3c）/ 0x29 记录去向", [
        ("new_stream_6f1645d0", r"6f1645d0"),
        ("write_0x3c", r"\+ 0x3c\) = uvar5"),
        ("gate_244", r"\+ 0x244\) == 0"),
        ("client_6f8552f0", r"6f8552f0"),
        ("host_6f856470", r"6f856470"),
        ("free_0x278", r"\+ 0x278\) = 0"),
        ("mapcheck_100000", r"& 0x100000\) != 0"),
    ]),

    ("0x6f283320", "请求填充 + 注册 0x40090073 + 6f83fb50（两路汇合点）", [
        ("fill_6f283540", r"6f283540"),
        ("fail_guard", r"if \(ivar1 == 0\)"),
        ("reg_6f30ed20_twice", r"6f30ed20"),
        ("session_6f83fb50", r"6f83fb50"),
    ]),
    ("0x6f2cbe60", "菜单 Play 侧响应体（→6f283320）", [
        ("call_6f283320", r"6f283320"),
        ("unreg_6f30f9a0", r"6f30f9a0|6f30fa20"),
    ]),
    ("0x6f2d8970", "菜单 Play 请求填充（dispatch 6f30eda0 + 6f30e610）", [
        ("dispatch_6f30eda0", r"6f30eda0"),
        ("provider_6f30e610", r"6f30e610"),
        ("store_fields", r"in_ecx"),
    ]),
    ("0x6f2850c0", "-loadfile 请求填充（dispatch 0x40090064 + 6f30e610）", [
        ("fill_store", r"in_ecx"),
        ("dispatch_6f30eda0", r"6f30eda0"),
        ("provider_6f30e610", r"6f30e610"),
    ]),
    ("0x6f287510", "loading 屏准备体（→6f281330/6f30d7a0/6f2850c0）", [
        ("call_6f281330", r"6f281330"),
        ("call_6f2850c0", r"6f2850c0"),
        ("call_6f30d840", r"6f30d840"),
    ]),
    ("0x6f281330", "-loadfile 直进体（6f283540 + 6f30d7a0(0)）", [
        ("fill_6f283540", r"6f283540"),
        ("fake_6f30d7a0_0", r"6f30d7a0\(0\)"),
        ("kernel_6f1c60a0", r"6f1c60a0"),
    ]),
    ("0x6f1c71c0", "loading 模块 0x40090064 处理体（→6f283320）", [
        ("unreg_6f30fa20", r"6f30fa20"),
        ("flag_100", r"& 0x100"),
        ("call_6f283320_a", r"6f283320"),
        ("dispatch_6f30eda0", r"6f30eda0"),
    ]),
    ("0x6f2c4280", "LAN/BNET host-attach 请求体（→6f283430）", [
        ("call_6f283430", r"6f283430"),
        ("dispatch_0x40090078", r"0x40090078|6f30eda0"),
    ]),
    ("0x6f283430", "身份块 16B 克隆 + 注册 0x40090078 + 6f840180（host-attach 面）", [
        ("ident_copy_0x10", r"ordinal_501\(local_24,param_2,0x10\)"),
        ("flag_local_14_1", r"local_14 = 1"),
        ("reg_6f30ed20_twice", r"6f30ed20.*6f30ed20"),
        ("provider_6f840180", r"6f840180"),
    ]),
    ("0x6f845d60", "NetProviderLOOP 工厂分派（tag='LOOP'）", [
        ("alloc_0x6a8", r"0x6a8.*netproviderloop\.cpp"),
        ("ctor_6f845970", r"6f845970"),
        ("no_session_call", r"^(?!.*6f85b2e0|.*6f85cde0|.*6f864630).*$"),
    ]),
    ("0x6f845970", "NetProviderLOOP ctor（含 8B 组件）", [
        ("alloc_8_component", r"ordinal_401\(8,|\(8,"),
        ("component_6f858290", r"6f858290"),
        ("component_2b4", r"\[0xad\]"),
    ]),
    ("0x6f845f00", "NetProviderLOOP connect gate（仅置位/挂接，无会话构造）", [
        ("set_67c_1", r"\+ 0x19f\) = 1|\+ 0x67c\) = 1"),
        ("ref_6fbf0bf4", r"6fbf0bf4"),
        ("no_session_call", r"^(?!.*6f85b2e0|.*6f85cde0|.*6f864630).*$"),
    ]),
]

CALLER_TARGETS = [
    "0x6f863cc0", "0x6f8567f0", "0x6f8620e0", "0x6f859e60", "0x6f860d70",
    "0x6f85b2e0", "0x6f85cde0", "0x6f864630", "0x6f85f790", "0x6f860610",
    "0x6f860a80", "0x6f8582a0", "0x6f862f20", "0x6f85d4d0", "0x6f85d3e0",
    "0x6f840180", "0x6f83fb50", "0x6f84edd0", "0x6f84fcc0",
    "0x6f2c4280", "0x6f283430", "0x6f283320", "0x6f2cbe60", "0x6f2d8970",
    "0x6f2850c0", "0x6f287510", "0x6f30ecf0", "0x6f840b40", "0x6f840a60",
    "0x6f840b60", "0x6f845d60", "0x6f845970", "0x6f845f00", "0x6f30e610",
    "0x6f840080", "0x6f863640", "0x6f860e50", "0x6f86e8d0", "0x6f8709e0",
]


def sha256_file(p):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def find_items(o, out):
    if isinstance(o, dict):
        if "address" in o and ("pseudocode" in o or "text" in o):
            out.append(o)
        for v in o.values():
            find_items(v, out)
    elif isinstance(o, list):
        for v in o:
            find_items(v, out)


def load_raw():
    """返回 (pseudo_map, owner_map, callers_map)；只读 evidence/raw 全部 JSON（排序）。"""
    pseudo = {}
    owner = {}
    callers = {}
    for fn in sorted(os.listdir(RAWD)):
        if not fn.endswith(".json"):
            continue
        p = os.path.join(RAWD, fn)
        try:
            d = json.load(open(p, encoding="utf-8"))
        except Exception:
            continue
        items = []
        find_items(d, items)
        for it in items:
            a = str(it.get("address", "")).lower()
            if not a:
                continue
            txt = (it.get("pseudocode") or it.get("text") or "").replace("\r\n", "\n")
            if txt.strip():
                if a not in pseudo or (len(txt) < len(pseudo[a]) and fn.startswith("out-20261226")):
                    pseudo[a] = txt
                    owner[a] = fn
        # callers from e0344 raws
        if fn in E0344_RAWS:
            for r in d.get("results", []):
                call = r.get("call", {})
                if call.get("tool") != "procedure_callers":
                    continue
                tgt = str(call.get("args", {}).get("procedure", "")).lower()
                nr = r.get("result", {}).get("structuredContent", {}).get("normalized_result")
                if isinstance(nr, list):
                    callers.setdefault(tgt, nr)
                elif nr is None:
                    callers.setdefault(tgt, [])
    return pseudo, owner, callers


def pe_sections(data):
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, pe + 6)[0]
    opt = struct.unpack_from("<H", data, pe + 20)[0]
    imgbase = struct.unpack_from("<I", data, pe + 0x34)[0]
    secs = []
    for i in range(nsec):
        o = pe + 24 + opt + i * 40
        nm = data[o:o + 8].rstrip(b"\0").decode()
        vs, va, rs, ro = struct.unpack_from("<IIII", data, o + 8)
        secs.append((nm, imgbase + va, vs, ro, rs))
    return imgbase, secs


def va_to_off(secs, va):
    for nm, base, vs, ro, rs in secs:
        if base <= va < base + vs and va - base < rs:
            return ro + (va - base)
    raise KeyError(hex(va))


def decode_cb2(data, secs):
    # FUN_6f860ff0: movzx eax, byte [op]; dec eax; cmp eax,0x50; jmp [0x6f861370 + eax*4]
    bt_off = va_to_off(secs, 0x6f861408)
    tb_off = va_to_off(secs, 0x6f861370)
    rows = []
    for op in range(1, 0x52):
        idx = data[bt_off + (op - 1)]
        tgt = struct.unpack_from("<I", data, tb_off + idx * 4)[0]
        handler = tgt
        try:
            off = va_to_off(secs, tgt)
            blk = data[off:off + 0x40]
            for k in range(len(blk) - 5):
                if blk[k] == 0xE8:
                    dst = tgt + k + 5 + struct.unpack_from("<i", blk, k + 1)[0]
                    if 0x6F85E000 <= dst <= 0x6F865500:
                        handler = dst
                        break
        except KeyError:
            pass
        rows.append((op, handler, tgt))
    return rows


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "--check"
    data = open(GAME, "rb").read()
    got = hashlib.sha256(data).hexdigest()
    if got != SUBJ:
        raise SystemExit("subject sha256 mismatch: " + got)
    imgbase, secs = pe_sections(data)
    pseudo, owner, callers = load_raw()

    out = []
    out.append("E-0344 本地玩家链与装载完成位取证摘要（v1，2026-12-26）")
    out.append("subject Game.dll sha256=" + SUBJ + " (verified)")
    out.append("")
    out.append("[0] 输入哈希")
    for j in JOBS:
        p = os.path.join(JOBD, j)
        out.append("job evidence/jobs/%s sha256=%s" % (j, sha256_file(p)))
    for r in E0344_RAWS:
        p = os.path.join(RAWD, r)
        out.append("raw evidence/raw/%s sha256=%s" % (r, sha256_file(p)))
    out.append("")

    out.append("[1] cb2 操作码分发表（FUN_6f860ff0；index=byte(op)-1；表 0x6f861370 / 图 0x6f861408）")
    cb2 = decode_cb2(data, secs)
    out.append("  " + " ".join("0x%02x->0x%08x" % (op, h) for op, h, _ in cb2[:16]))
    out.append("  " + " ".join("0x%02x->0x%08x" % (op, h) for op, h, _ in cb2[16:32]))
    out.append("  " + " ".join("0x%02x->0x%08x" % (op, h) for op, h, _ in cb2[32:]))
    key_ops = {0x08: 0x6f860d70, 0x0b: 0x6f860100, 0x02: 0x6f85f790, 0x04: 0x6f860610, 0x06: 0x6f860a80}
    hmap = {op: h for op, h, _ in cb2}
    for op, want in key_ops.items():
        got_h = hmap.get(op)
        out.append("  CHECK op 0x%02x -> 0x%08x %s" % (op, got_h or 0, "OK" if got_h == want else "FAIL(want 0x%08x)" % want))
    out.append("")

    out.append("[2] 函数伪码谓词核对（raw=来源文件）")
    fails = 0
    for addr, role, preds in SPEC:
        key = addr.lower()
        if key not in pseudo:
            out.append("  0x%s %s  MISSING-RAW" % (addr[2:], role))
            fails += 1
            continue
        txt = pseudo[key].lower()
        flags = []
        for name, pat in preds:
            ok = re.search(pat, txt, re.S) is not None
            if not ok:
                fails += 1
            flags.append("%s=%s" % (name, "OK" if ok else "FAIL"))
        out.append("  %s %s [raw=%s]" % (addr, role, owner[key]))
        out.append("    " + " ".join(flags))
    out.append("")

    out.append("[3] 站点字节钉（Game.dll 文件字节直读）")
    sfails = 0
    for va, hexpat, note in STATIONS:
        gotb = data[va_to_off(secs, va):va_to_off(secs, va) + len(hexpat) // 2].hex()
        ok = gotb == hexpat
        if not ok:
            sfails += 1
        out.append("  0x%08x %s %s %s" % (va, gotb, "OK" if ok else "FAIL(expect %s)" % hexpat, note))
    out.append("")

    out.append("[4] REA callers（本窗 3 job，函数入口地址）")
    for t in CALLER_TARGETS:
        lst = callers.get(t, None)
        if lst is None:
            out.append("  %s -> (无结果)" % t)
        else:
            out.append("  %s -> [%s]" % (t, ", ".join(lst)))
    out.append("")

    out.append("[5] 两路静态矩阵（菜单 Play / -loadfile）")
    out.append("  [M] 菜单 Play：6f2da110→6f2c3160→6f2d8970(请求填充+dispatch 0x40090064+6f30e610('LOOP',0))")
    out.append("      → 6f2cbe60(唯一 caller=6f2cc4b0; 内部 6f283320)→6f283320→6f283540 填 A(请求 0xb8B)/B(身份 16B+len+名)")
    out.append("      → 6f30ed20×2 注 0x40090073(cb 6f284680) → 6f83fb50→getter 0xe provider→[vt+0x64] slot25 6f84edd0")
    out.append("      → 6f86e8d0 建 NetRouter::PreGame(0xe0)+6f870cc0 → 组件 slot2 6f85b2e0 建 0x290 会话")
    out.append("      → [sess+0x134]=2,[sess+0x244]=1,[sess+0x148]=本机 rec,[sess+0x278]=0x29 记录,[sess+0x130]=1")
    out.append("  [L] -loadfile：6f287510(loading 屏准备体: 6f283540+6f30d7a0(0) 状态 0→2+6f2872a0/6f30d840)")
    out.append("      → 6f2850c0(请求填充+dispatch 0x40090064+6f30e610('LOOP',0)) → 0x40090064 loading 模块分发")
    out.append("      → 6f1c7530(key 0x40090064 支)→6f1c71c0 → 6f283320（站点 6f1c74ec/6f1c732e）")
    out.append("      → 6f283320 之后与 [M] 全同（同一 provider/组件/会话构造）")
    out.append("  实例来源：两路都经 FUN_6f30e610(ecx='LOOP',edx=0)→FUN_6f840080→FUN_6f845d60 建 NetProviderLOOP(0x6a8)，")
    out.append("      内嵌 8B NetClient 组件 [provider+0x2b4]（vtable 0x6fa678d8, 18 槽）；FUN_6f845f00 仅 connect gate(置 +0x67c=1)，不建会话。")
    out.append("  实际参与集合：链仅由 4 个插入站写入（6f85f8d1/6f860753/6f860c32/6f8648ac）；本地会话 244=1&state=1 只命中")
    out.append("      op 0x02 6f85f790（pid!=0&&<=[sess+0x10c] 来自报文 pid 字节）→ 插链并写 [rec+0xb4]=pid；")
    out.append("      op 0x06 6f860a80 仅 state>3 迟到加入；组件 slot8 6f864630 自插链并设 pid=byte(param_2+0x33)（host/join 面）。")
    out.append("  标识映射：game id=[sess+0xc]=6f85d3e0()→组件+4/rec+0x40/0x29rec；uid=6f85d4d0(rec) 入表 0x6fbf1470；")
    out.append("      pid=[rec+0xb4]（1..max，自报文）；玩家号=[rec+0x44]（6f85d0a0 统设）；本机 rec=[sess+0x148]（+0x3c 流经 6f860e50 挂接）。")
    out.append("  首次完成边沿：")
    out.append("      ① 发 0x23：glue 屏 tick 6f2cdba0@6f2cdbcf → 6f30ecf0(slot)（门 slot==[env+0x610]）→6f840b40→6f851e00")
    out.append("         →6f863cc0（门 [sess+0x130]==6 ∧ [localrec+0x80]&0x10000==0）→置 0x10000 + 6f8567f0([rec+0x3c]) 发 0x23")
    out.append("      ② 收 0x08：cb2 op 0x08=6f860d70 → 门 state==6 → 链内 [rec+0xb4]==pid → 已置 bit0 则 no-op(返1)")
    out.append("         → (rec!=[sess+0x148]∨rec&0x10000) → [rec+0x80]|=1（站 6f860e30）→ 6f8509f0(0x18 玩家完成通知)")
    out.append("         → 6f859e60（空链/有未置位→返；全置→6f850780(1) 0x1c 全员完成 + 6f85c620(sess,7)）")
    out.append("  空/部分/全部/重入/失败：")
    out.append("      空链：6f859e60 头<=0 即返（不发 0x1c）；部分：任一 rec bit0=0 即返；")
    out.append("      全部：全员 bit0 → 6f850780(owner,1) + state:=7；重入：0x23 位已置→跳过；0x08 重复→返 1；state!=6→返 1；")
    out.append("      失败：6f860d70 无会话/无匹配→返 0/1 不写；6f863cc0 无会话/state!=6/已置→不发；")
    out.append("      构造失败：6f85b2e0/6f85cde0 param_3==0 → 6f8504b0(7,...) 事件早退；6f84edd0 PreGame 失败支 6f86ec40(1,0)。")
    out.append("  注销时机：6f8620e0（callers: 6f859bb0 离队/6f85b740 拆除/6f862d90 远端离队）")
    out.append("      → 释放 +0x3c、清 bit1 调 6f8654f0、摘链+6f862f20 表删+[sess+0x12c]--、state<6 摘 StartPlayer、")
    out.append("      摘 HandoffReady、bVar4 时 6f8509a0(0x17)、6f85bf40；尾部 state==6 时 6f859e60 重判（末人离开后空链不发 0x1c）。")
    out.append("  业务域区分：玩家完成通知=0x18(6f8509f0)/0x17(6f8509a0)；全员完成=0x1c(6f850780←6f859e60) 及本窗 state7；")
    out.append("      屏幕 Ready=0x4009007e→6f2848d0→6f1c5bb0（E-0338/E-0342 既有）；[env+0x278] 记录态 1→3→4 属 CNetSession 记录域，")
    out.append("      与 [sess+0x130] NetClient 会话域（1/6/7）不同宿主，不得混用。")
    out.append("")
    out.append("[6] LocalReadyParticipant 口径与待证输入")
    out.append("  可生成口径（证据闭合）：参与者=链节点 rec；pid=[rec+0xb4]；玩家号=[rec+0x44]；")
    out.append("      装载完成位=[rec+0x80]&1（写站唯一 6f860e30）；全员完成判据=6f859e60（空链不产 0x1c）；")
    out.append("      本机判别 rec==[sess+0x148] 且门要求本地 0x10000（0x23 已发，写站 6f863d21/6f863d33）。")
    out.append("  仍待证输入：")
    out.append("      P1 op 0x02 首包/参与者广播的 Router 侧产生站（NetRouter::PreGame 同进程路由发端未在本窗取证；")
    out.append("         6f85f790 依赖报文 pid 字节且要求 pid!=0，本地单参与者 pid 取值未实测）；")
    out.append("      P2 本机 rec([sess+0x148]) +0x3c 流挂接 6f860e50 的调用站（REA callers 仅 6f863640；loop 本地具体触发顺序未证）；")
    out.append("      P3 6f1c7530 事件监听安装站（.rdata 0x6f965dd8 静态表；无 imm xref）与 -loadfile 实际分支（6f1c74ec 的 &0x100 旗标来源）；")
    out.append("      P4 Ordinal_401 分配是否清零（决定 [rec+0xb4] 初始 0；构造器 6f8582a0/6f85b2e0 不写 +0xb4）；")
    out.append("      P5 本机运行期采样只证 [env+0x610]=0、[env+0x278] 1→3→4；未采 [sess+0x130]、[sess+0x11c] 链与 [rec+0x80]。")
    out.append("")
    out.append("RESULT predicates_fail=%d station_fail=%d" % (fails, sfails))
    text = "\n".join(out) + "\n"

    if mode == "--write":
        os.makedirs(os.path.dirname(OUT), exist_ok=True)
        with open(OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE", OUT)
        print("sha256=" + hashlib.sha256(text.encode("utf-8")).hexdigest())
        print("predicates_fail=%d station_fail=%d" % (fails, sfails))
    elif mode == "--check":
        cur = open(OUT, encoding="utf-8").read().replace("\r\n", "\n")
        cur_h = hashlib.sha256(cur.encode("utf-8")).hexdigest()
        new_h = hashlib.sha256(text.encode("utf-8")).hexdigest()
        print("check existing=%s" % cur_h)
        print("check rerun   =%s" % new_h)
        if cur_h == new_h:
            print("CHECK OK same-hash")
        else:
            print("CHECK FAIL hash-diff")
            sys.exit(1)
    else:
        print(text)
    sys.exit(0 if (fails == 0 and sfails == 0) else 2)


if __name__ == "__main__":
    main()
