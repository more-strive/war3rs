# -*- coding: utf-8 -*-
# AUDIO-MODFAM-EV 探针（audio 台账轮 128·probe_audio_modfam_ev.py）：e0291 轮 127 节
# 沿留移交①②兑现＋余力④带体逐句＝域窗机读定谳＝**①Po/Re 域集类型语义**＝15+15 表前
# 缀继承形 map＝**30 表 prefix_vs_CAgentBaseAbs 全零＝slot15 家族表无 CAgentBaseAbs 槽嵌
# 入＝继承形非 vt 嵌入式（域布局共享与表布局独立机读）**＋a0b0 被八 Po/Re 体委托算 this
# 域集＝域布局跨类共享形＝**②slot15/16 成对配对拓扑**＝a010 13 站宿主全解（0x6f03a330＋
# 0x6f0fe 带十二体·off 11 统一）∩ a0b0 八 caller＝**空集＝成对方法服务不相交 caller 族**
# ＋同签名 join（a0b0 652B/209 ret 4／a010 156B/53 ret 4＝thiscall 单栈参同形）＝**③四写
# 站宿主 extent＋逐句（边界集合机验真宿主）**＝{0x6f032590 45B/14／**0x6f033890 150B/49
# ＝构造体 call_target 定谳**／0x6f036d70 45B/17 三体 wall+linear 定谳＋0x6f036194 无缝区
# 双候选并立 {0x6f035f20 16B/7 wall 锚 linear197／0x6f0360e3 399B/127 ret 前锚 linear57·
# 均非 call 靶＝归容非定谳}＝**214 条机械清单**＝e0231 站址既档 join（timerev2/timerev4
# 系）＋假起点 0x6f03390d 勘正实录（弱候选垃圾解码被边界集合机验拦下）。域词
# 不猜＝只登记机读事实与既档 join。＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe
# 启动/attach/运行期探针；零视觉判读；PIN=builder .local/audio-modfam-ev-r128/（recon7→
# facts7.json→gen_probe5.py 自 Game.dll 机械读数注入零手抄·P124/P125/P126/P127/P122 链
# 复用）；--write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_neighband3_ev as P124  # noqa: E402
import probe_audio_hostband7_ev as P125  # noqa: E402  轮 125 PIN 链
import probe_audio_a0host_ev as P126  # noqa: E402  轮 126 PIN 链
import probe_audio_caller8_ev as P127  # noqa: E402  轮 127 PIN 链
import probe_audio_neigh7_ev as P114  # noqa: E402  jcc_rel_inbound

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "audio-modfam-ev.txt")
NL = chr(10)

R96 = P124.R96
rb = R96.rb

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def emit(s):
    OUT.append(s)


def col_shape(v):
    if not (0x6F900000 <= v < 0x6FC00000):
        return False
    sig, coff, cdc, ptd, pcd = struct.unpack("<IIIII", rb(v, 20))
    return sig == 0 and coff == 0 and 0x6FA00000 <= ptd < 0x6FC00000


PREFIX = {'6f95275c': {'method': '6f1a77e0', 'slots': 26, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f03a950', '6f03a590', '6f03a0c0', '6f1a76f0', '6f1a7790', '6f03a750', '6f03a830', '6f03a970', '6f03a450', '6f03a4a0', '6f03a460', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f1a77e0', '6f03a350', '73657250', '65636e65', '67676154', '00006465', '5472505b', '74205d67']}, '6f95ffac': {'method': '6f1a77e0', 'slots': 22, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f0f6c00', '6f0f4a80', '6f0f41a0', '6f0f44b0', '6f0f44d0', '6f03a750', '6f03a830', '6f03a970', '6f03a450', '6f0f4970', '6f0f4940', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f1a77e0', '6f03a350', '6150724c', '6e696874', '73795367', '00000000', '00000004']}, '6f96009c': {'method': '6f1a77e0', 'slots': 17, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f0faa90', '6f0f9e70', '6f0f8d90', '6f0f9040', '6f0f91c0', '6f03a750', '6f03a830', '6f03a970', '6f03a450', '6f0f9b80', '6f0f9750', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f1a77e0', '6f03a350']}, '6f960104': {'method': '6f1a77e0', 'slots': 55, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f0faab0', '6f0f9ef0', '6f0f8f50', '6f0f90f0', '6f0f9220', '6f03a750', '6f03a830', '6f03a970', '6f03a450', '6f0f9c10', '6f0f9800', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f1a77e0', '6f03a350', '786f7250', '74696d69', '70614d79', '00000000', '65736142', '0070614d']}, '6f9601e4': {'method': '6f1a77e0', 'slots': 22, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f101fb0', '6f100b30', '6f0fd210', '6f11e080', '6f11e0c0', '6f03a750', '6f03a830', '6f03a970', '6f11e1a0', '6f11e350', '6f11e260', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f1a77e0', '6f03a350', '6f771134', '6f102770', '65427250', '69766168', '0000726f']}, '6f960250': {'method': '6f1a77e0', 'slots': 17, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f101e80', '6f100670', '6f0fcad0', '6f0fdeb0', '6f0fdf60', '6f03a750', '6f03a830', '6f03a970', '6f03a450', '6f100650', '6f100630', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f1a77e0', '6f03a350']}, '6f960298': {'method': '6f1a77e0', 'slots': 21, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f101e90', '6f1006b0', '6f0fcd90', '6f0fdeb0', '6f0fdf60', '6f03a750', '6f03a830', '6f03a970', '6f03a450', '6f100660', '6f100640', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f1a77e0', '6f03a350', '65636341', '6172656c', '4d726f74', '00007061']}, '6f960300': {'method': '6f1a77e0', 'slots': 21, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f101ec0', '6f100770', '6f0fce60', '6f10f090', '6f10f100', '6f03a750', '6f03a830', '6f03a970', '6f03a450', '6f10f720', '6f10f4f0', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f1a77e0', '6f03a350', '6150724c', '6e696874', '63634167', '00000000']}, '6f960a98': {'method': '6f1a77e0', 'slots': 23, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f101ea0', '6f1006f0', '6f0fce00', '6f11e080', '6f11e0c0', '6f03a750', '6f03a830', '6f03a970', '6f11e1a0', '6f11e350', '6f11e260', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f1a77e0', '6f03a350', '6f771134', '6f102770', '6f506842', '61686542', '726f6976', '00000000']}, '6f960044': {'method': '6f0f9380', 'slots': 17, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f0f9380', '6f0f9310', '65526d50', '6e6f6967', '00000000', '6d50435b', '005d6752', '255b7409', '6c205d64', '5d64255b', '255b6220', '72205d64', '5d64255b', '00000000', '6b736d09', '2578305b', '00005d58']}, '6f960b34': {'method': '6f0fe980', 'slots': 29, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f0fe980', '6f0fdfb0', '6f120520', '6f120440', '6f506842', '6a6f7250', '69746365', '0000656c', '736f505b', '72506842', '005d6a6f', '61747309', '78207472', '5d73255b', '255b7920', '00005d73', '6c657609', '255b7820', '79205d73', '5d73255b', '67616d20', '5d73255b', '69726f20']}, '6f960460': {'method': '6f0ffbd0', 'slots': 42, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f0ffbd0', '6f0fe710', '6c437250', '65747375', '00000072', '4372505b', '00005d6c', '656d5b09', '7265626d', '00005d73', '75250909', '203e2d20', '75255b74', '5b62205d', '205d7525', '2073666f', '73255b78', '5b79205d', '205d7325', '5b74706f', '58257830', '0000005d', '79617709']}, '6f961060': {'method': '6f0ffbd0', 'slots': 2, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f0ffbd0', '6f0fe710']}, '6f960394': {'method': '6f100270', 'slots': 31, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f100270', '6f0fe8a0', '6c437250', '65747375', '6f724772', '00007075', '4372505b', '6f72476c', '005d7075', '72626d09', '5d75255b', '72707620', '5d73255b', '72637620', '5d73255b', '72696c20', '5d73255b', '00000000', '74677409', '255b7420', '62205d75', '5d75255b', '00000000']}, '6f961018': {'method': '6f100270', 'slots': 2, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f100270', '6f0fe8a0']}, '6f9527c8': {'method': '6f10a0b0', 'slots': 22, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f03a930', '6f03a510', '6f03a060', '6f109f60', '6f109f90', '6f03a750', '6f03a830', '6f03a970', '6f03a450', '6f10a610', '6f10a480', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f10a0b0', '6f10a010', '6f03a850', '6f10ac50', '65527250', '6974616c', '00006e6f']}, '6f952834': {'method': '6f10a0b0', 'slots': 21, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f03a960', '6f03a5d0', '6f03a0f0', '6f0f2350', '6f0f23b0', '6f03a750', '6f03a830', '6f03a970', '6f03a450', '6f0f2bc0', '6f0f2ad0', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f10a0b0', '6f10a010', '6f0f3350', '6f10ac50', '67416c52', '00746e65']}, '6f95288c': {'method': '6f10a0b0', 'slots': 23, 'prefix_vs_CAgentBaseAbs': 23, 'table23': ['6f03a8d0', '6f03a4d0', '6f039ff0', '6f0f2350', '6f0f23b0', '6f03a750', '6f03a830', '6f03a970', '6f03a3b0', '6f0f2bc0', '6f0f2ad0', '6f03a4b0', '6f03a8b0', '6f03a470', '6f03a860', '6f10a0b0', '6f03a330', '6f0f3350', '6f10ac50', '65674143', '6142746e', '632e6573', '00007070']}, '6f960d7c': {'method': '6f10a0b0', 'slots': 21, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f101f10', '6f1008b0', '6f0fcfb0', '6f11dcb0', '6f11dcd0', '6f03a750', '6f03a830', '6f03a970', '6f11dd00', '6f11de10', '6f11ddc0', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f10a0b0', '6f10a010', '6f03a850', '6f10ac50', '6b4c6f50', '0073694c']}, '6f960dd4': {'method': '6f10a0b0', 'slots': 19, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f03a960', '6f03a5d0', '6f0fcc30', '6f0f2350', '6f0f23b0', '6f03a750', '6f03a830', '6f03a970', '6f03a450', '6f0f2bc0', '6f0f2ad0', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f10a0b0', '6f10a010', '6f0f3350', '6f10ac50']}, '6f960e34': {'method': '6f10a0b0', 'slots': 26, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f101fe0', '6f100bf0', '6f0fd2e0', '6f0f2380', '6f0f2420', '6f03a750', '6f03a830', '6f03a970', '6f03a450', '6f0f2c40', '6f0f2b80', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f10a0b0', '6f10a010', '6f03a850', '6f10ac50', '67416c52', '44746e65', '00006665', '00000000']}, '6f960f8c': {'method': '6f10a0b0', 'slots': 19, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f101fe0', '6f100bf0', '6f1060a0', '6f0f2380', '6f0f2420', '6f03a750', '6f03a830', '6f03a970', '6f03a450', '6f0f2c40', '6f0f2b80', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f10a0b0', '6f10a010', '6f03a850', '6f10ac50']}, '6f960cbc': {'method': '6f0fec40', 'slots': 23, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f101ed0', '6f1007b0', '6f0fcef0', '6f10d0a0', '6f10d150', '6f03a750', '6f03a830', '6f03a970', '6f10d1a0', '6f10d380', '6f10d2f0', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f0fec40', '6f0fe090', '6f03a850', '6f10ac50', '67466f50', '0073694c', '4c67465b', '005d7369']}, '6f960c18': {'method': '6f0fecb0', 'slots': 40, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f101ee0', '6f1007f0', '6f0fcf20', '6f10d0d0', '6f10d160', '6f03a750', '6f03a830', '6f03a970', '6f10d240', '6f10d3a0', '6f10d310', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f0fecb0', '6f0fe0d0', '6f03a850', '6f10ac50', '67466f50', '736c7550', '646f4d65', '00000000']}, '6f9608e0': {'method': '6f0fefb0', 'slots': 30, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f101f20', '6f1008f0', '6f0fcfe0', '6f10b400', '6f10b570', '6f03a750', '6f03a830', '6f03a970', '6f10b690', '6f10b850', '6f10b740', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f0fefb0', '6f0fe240', '6f03a850', '6f10ac50', '6f506f50', '65746e49', '694c6672', '00000073']}, '6f960858': {'method': '6f0ff080', 'slots': 33, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f101f30', '6f100930', '6f0fd050', '6f10b440', '6f10b5a0', '6f03a750', '6f03a830', '6f03a970', '6f10b6c0', '6f10b890', '6f10b780', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f0ff080', '6f0fe290', '6f03a850', '6f10ac50', '6f506f50', '6f6c6556', '79746963', '00646f4d']}, '6f960608': {'method': '6f0ff750', 'slots': 32, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f101f70', '6f100a30', '6f0fd150', '6f10d970', '6f10dab0', '6f03a750', '6f03a830', '6f03a970', '6f10db20', '6f10ddb0', '6f10dcb0', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f0ff750', '6f0fe520', '6f03a850', '6f10ac50', '65526f50', '746e6f43', '6f756e69', '6f4d7375']}, '6f96068c': {'method': '6f0ff820', 'slots': 37, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f101f80', '6f100a70', '6f0fd180', '6f10d9b0', '6f10dac0', '6f03a750', '6f03a830', '6f03a970', '6f10db90', '6f10dde0', '6f10dce0', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f0ff820', '6f0fe580', '6f03a850', '6f10ac50', '65526f50', '736c7550', '646f4d65', '00000000']}, '6f960724': {'method': '6f0ff990', 'slots': 32, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f101f90', '6f100ab0', '6f0fd1b0', '6f10da00', '6f10dad0', '6f03a750', '6f03a830', '6f03a970', '6f10dc00', '6f10de30', '6f10dd20', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f0ff990', '6f0fe5f0', '6f03a850', '6f10ac50', '65526f50', '65726854', '6c6f6873', '73694c64']}, '6f96050c': {'method': '6f1003e0', 'slots': 28, 'prefix_vs_CAgentBaseAbs': 0, 'table23': ['6f101ff0', '6f100c30', '6f0fd380', '6f10d6a0', '6f10d6c0', '6f03a750', '6f03a830', '6f03a970', '6f03a450', '6f10d740', '6f10d700', '6f03a4c0', '6f03a8c0', '6f03a490', '6f03a8a0', '6f1003e0', '6f0fe930', '6f03a850', '6f10ac50', '72506c52', '7265706f', '00007974', '6f72505b']}}
BASET = ['6f03a8d0', '6f03a4d0', '6f039ff0', '6f0f2350', '6f0f23b0', '6f03a750', '6f03a830', '6f03a970', '6f03a3b0', '6f0f2bc0', '6f0f2ad0', '6f03a4b0', '6f03a8b0', '6f03a470', '6f03a860', '6f10a0b0', '6f03a330', '6f0f3350', '6f10ac50', '65674143', '6142746e', '632e6573', '00007070']
A010H = [{'site': '6f03a339', 'host': {'start': '6f03a330', 'iend': '6f03a350', 'size': 32, 'count': 15, 'kind': 'ret_seamless_prologue', 'pre_cc': 10, 'sha256': '0c87a7208c6327e55f7e6804504d2ec42b71b50c68a383efb5576479add7ba71', 'head8': '558bec56ff75088b', 'off': 9}}, {'site': '6f0fe09b', 'host': {'start': '6f0fe090', 'iend': '6f0fe0cd', 'size': 61, 'count': 23, 'kind': 'ret_cc3', 'pre_cc': 12, 'sha256': '3a7d7a207efe7b1663042700ac1e50167def916815d1962ed4ea4da0a4f7143d', 'head8': '558bec56578b7d08', 'off': 11}}, {'site': '6f0fe0db', 'host': {'start': '6f0fe0d0', 'iend': '6f0fe134', 'size': 100, 'count': 35, 'kind': 'ret_cc12', 'pre_cc': 3, 'sha256': '9d643ea0d99b24294e2db19475cf62d845616d5e160db696200e1c865bec5214', 'head8': '558bec56578b7d08', 'off': 11}}, {'site': '6f0fe14b', 'host': {'start': '6f0fe140', 'iend': '6f0fe1b4', 'size': 116, 'count': 39, 'kind': 'ret_cc12', 'pre_cc': 12, 'sha256': '63d86a3eff9e4615f5801fdb37d18a638ae5701b0898fb1f558bf1c574c65fc1', 'head8': '558bec56578b7d08', 'off': 11}}, {'site': '6f0fe1cb', 'host': {'start': '6f0fe1c0', 'iend': '6f0fe237', 'size': 119, 'count': 40, 'kind': 'ret_cc9', 'pre_cc': 12, 'sha256': 'd85c3fe415692659070038d435cbe7a35a8a2216e54a5f9c7af4c42fa2b56387', 'head8': '558bec56578b7d08', 'off': 11}}, {'site': '6f0fe24b', 'host': {'start': '6f0fe240', 'iend': '6f0fe290', 'size': 80, 'count': 29, 'kind': 'ret_seamless_prologue', 'pre_cc': 9, 'sha256': '3f72f0d865e73f97e4c75fff6ba4ada7b95b5929568716ecc5970917fe22974b', 'head8': '558bec56578b7d08', 'off': 11}}, {'site': '6f0fe29b', 'host': {'start': '6f0fe290', 'iend': '6f0fe2fd', 'size': 109, 'count': 38, 'kind': 'ret_cc3', 'pre_cc': 0, 'sha256': '1b876540bf71bbba9ed663ac39121d61cde4a94882f3e88772165cbf25491821', 'head8': '558bec56578b7d08', 'off': 11}}, {'site': '6f0fe30b', 'host': {'start': '6f0fe300', 'iend': '6f0fe401', 'size': 257, 'count': 78, 'kind': 'ret_cc15', 'pre_cc': 3, 'sha256': '5fb62cfc653382e429caca57372c468dc5f9e04fe381fb74ce182f24f79d20ff', 'head8': '558bec56578b7d08', 'off': 11}}, {'site': '6f0fe52b', 'host': {'start': '6f0fe520', 'iend': '6f0fe57d', 'size': 93, 'count': 33, 'kind': 'ret_cc3', 'pre_cc': 12, 'sha256': '95a5539c16594ae0ee45bd23613e95d151110e40c27faf65e5277322afb30d67', 'head8': '558bec56578b7d08', 'off': 11}}, {'site': '6f0fe58b', 'host': {'start': '6f0fe580', 'iend': '6f0fe5ee', 'size': 110, 'count': 38, 'kind': 'ret_cc2', 'pre_cc': 3, 'sha256': '06d1edbc09a2329678dfc6cd5ae4897f0b09f476aea5678952c04a228099b84e', 'head8': '558bec56578b7d08', 'off': 11}}, {'site': '6f0fe5fb', 'host': {'start': '6f0fe5f0', 'iend': '6f0fe640', 'size': 80, 'count': 29, 'kind': 'ret_seamless_prologue', 'pre_cc': 2, 'sha256': '173781257bff8fdae7186927d9d60989dedfc787b44593e735aeba76b547d0ef', 'head8': '558bec56578b7d08', 'off': 11}}, {'site': '6f0fe64b', 'host': {'start': '6f0fe640', 'iend': '6f0fe708', 'size': 200, 'count': 63, 'kind': 'ret_cc8', 'pre_cc': 0, 'sha256': 'f48b2002900db4f30506ef0f042f4f35a11ed31f90603d944985ddc77d1c5701', 'head8': '558bec56578b7d08', 'off': 11}}, {'site': '6f0fe93b', 'host': {'start': '6f0fe930', 'iend': '6f0fe980', 'size': 80, 'count': 29, 'kind': 'ret_seamless_prologue', 'pre_cc': 10, 'sha256': '5cf0337bc992a8624b22740a6c8cea941496e04de46a681d36328ee330fe2f67', 'head8': '558bec56578b7d08', 'off': 11}}]
PAIR = {'a0b0_callers': ['6f0fec40', '6f0fecb0', '6f0fefb0', '6f0ff080', '6f0ff750', '6f0ff820', '6f0ff990', '6f1003e0'], 'a010_caller_hosts': ['6f03a330', '6f0fe090', '6f0fe0d0', '6f0fe140', '6f0fe1c0', '6f0fe240', '6f0fe290', '6f0fe300', '6f0fe520', '6f0fe580', '6f0fe5f0', '6f0fe640', '6f0fe930'], 'intersection': []}
WR = {'6f0325b1': {'site': '6f0325b1', 'host': {'start': '6f032590', 'iend': '6f0325bd', 'size': 45, 'count': 14, 'kind': 'ret_cc3', 'pre_cc': 3, 'post_cc': 3, 'sha256': 'ef982c46d3fd23bc4b10e63243a122bbb6c94eff8fe669d6f7d8f6b138360b90', 'head8': '568b35a440be6f85'}, 'seq': [[1862477200, '56', 'push', 'esi'], [1862477201, '8b35a440be6f', 'mov', 'esi, dword ptr [0x6fbe40a4]'], [1862477207, '85f6', 'test', 'esi, esi'], [1862477209, '7416', 'je', '0x6f0325b1'], [1862477211, '8bce', 'mov', 'ecx, esi'], [1862477213, 'e81ebeffff', 'call', '0x6f02e3c0'], [1862477218, '6a00', 'push', '0'], [1862477220, '6aff', 'push', '-1'], [1862477222, '68700b956f', 'push', '0x6f950b70'], [1862477227, '56', 'push', 'esi'], [1862477228, 'e81de00e00', 'call', '0x6f1205ce'], [1862477233, 'c705a440be6f00000000', 'mov', 'dword ptr [0x6fbe40a4], 0'], [1862477243, '5e', 'pop', 'esi'], [1862477244, 'c3', 'ret', '']], 'size': 45, 'post_cc': 3, 'next_start': '6f0325c0', 'attribution': 'wall+linear 定谳', 'site_form': 'c705'}, '6f03390f': {'site': '6f03390f', 'host': {'start': '6f033890', 'iend': '6f033926', 'size': 150, 'count': 49, 'kind': 'ret_cc10', 'pre_cc': 4, 'post_cc': 10, 'sha256': 'a4ca0e68e37d3d82ecd823a0ec4ab900aa7a3a1fe56063bac722d0e27e817c98', 'head8': '558bec6aff6851fe'}, 'seq': [[1862482064, '55', 'push', 'ebp'], [1862482065, '8bec', 'mov', 'ebp, esp'], [1862482067, '6aff', 'push', '-1'], [1862482069, '6851fe8a6f', 'push', '0x6f8afe51'], [1862482074, '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], [1862482080, '50', 'push', 'eax'], [1862482081, '83ec08', 'sub', 'esp, 8'], [1862482084, '56', 'push', 'esi'], [1862482085, '57', 'push', 'edi'], [1862482086, 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'], [1862482091, '33c5', 'xor', 'eax, ebp'], [1862482093, '50', 'push', 'eax'], [1862482094, '8d45f4', 'lea', 'eax, [ebp - 0xc]'], [1862482097, '64a300000000', 'mov', 'dword ptr fs:[0], eax'], [1862482103, '6a08', 'push', '8'], [1862482105, '6a66', 'push', '0x66'], [1862482107, '687822956f', 'push', '0x6f952278'], [1862482112, '68dc000000', 'push', '0xdc'], [1862482117, 'e85ecd0e00', 'call', '0x6f120628'], [1862482122, '8945f0', 'mov', 'dword ptr [ebp - 0x10], eax'], [1862482125, '8945ec', 'mov', 'dword ptr [ebp - 0x14], eax'], [1862482128, 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'], [1862482135, '85c0', 'test', 'eax, eax'], [1862482137, '740b', 'je', '0x6f0338e6'], [1862482139, '8bc8', 'mov', 'ecx, eax'], [1862482141, 'e8ee9bffff', 'call', '0x6f02d4d0'], [1862482146, '8bf0', 'mov', 'esi, eax'], [1862482148, 'eb02', 'jmp', '0x6f0338e8'], [1862482150, '33f6', 'xor', 'esi, esi'], [1862482152, '8b3da440be6f', 'mov', 'edi, dword ptr [0x6fbe40a4]'], [1862482158, 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], [1862482165, '85ff', 'test', 'edi, edi'], [1862482167, '7416', 'je', '0x6f03390f'], [1862482169, '8bcf', 'mov', 'ecx, edi'], [1862482171, 'e8c0aaffff', 'call', '0x6f02e3c0'], [1862482176, '6a00', 'push', '0'], [1862482178, '6aff', 'push', '-1'], [1862482180, '68700b956f', 'push', '0x6f950b70'], [1862482185, '57', 'push', 'edi'], [1862482186, 'e8bfcc0e00', 'call', '0x6f1205ce'], [1862482191, '8935a440be6f', 'mov', 'dword ptr [0x6fbe40a4], esi'], [1862482197, '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], [1862482200, '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], [1862482207, '59', 'pop', 'ecx'], [1862482208, '5f', 'pop', 'edi'], [1862482209, '5e', 'pop', 'esi'], [1862482210, '8be5', 'mov', 'esp, ebp'], [1862482212, '5d', 'pop', 'ebp'], [1862482213, 'c3', 'ret', '']], 'size': 150, 'post_cc': 10, 'next_start': '6f033930', 'attribution': 'wall+linear+call_target 定谳（构造体）', 'site_form': '89'}, '6f036194': {'site': '6f036194', 'host': None, 'seq': [[1862492387, '93', 'xchg', 'ebx, eax'], [1862492388, 'b56f', 'mov', 'ch, 0x6f'], [1862492390, '8d8b10010000', 'lea', 'ecx, [ebx + 0x110]'], [1862492396, 'e8efc4ffff', 'call', '0x6f0325e0'], [1862492401, '8d8b10010000', 'lea', 'ecx, [ebx + 0x110]'], [1862492407, 'e854f0ffff', 'call', '0x6f035150'], [1862492412, '85f6', 'test', 'esi, esi'], [1862492414, '7402', 'je', '0x6f036102'], [1862492416, 'ffd6', 'call', 'esi'], [1862492418, '8b4f40', 'mov', 'ecx, dword ptr [edi + 0x40]'], [1862492421, '85c9', 'test', 'ecx, ecx'], [1862492423, '741a', 'je', '0x6f036123'], [1862492425, 'e8f2efffff', 'call', '0x6f035100'], [1862492430, '8b4f40', 'mov', 'ecx, dword ptr [edi + 0x40]'], [1862492433, 'e8baf2ffff', 'call', '0x6f0353d0'], [1862492438, '8b4f40', 'mov', 'ecx, dword ptr [edi + 0x40]'], [1862492441, '85c9', 'test', 'ecx, ecx'], [1862492443, '7406', 'je', '0x6f036123'], [1862492445, '8b01', 'mov', 'eax, dword ptr [ecx]'], [1862492447, '6a01', 'push', '1'], [1862492449, 'ff10', 'call', 'dword ptr [eax]'], [1862492451, '8b4f44', 'mov', 'ecx, dword ptr [edi + 0x44]'], [1862492454, '85c9', 'test', 'ecx, ecx'], [1862492456, '741a', 'je', '0x6f036144'], [1862492458, 'e8d1efffff', 'call', '0x6f035100'], [1862492463, '8b4f44', 'mov', 'ecx, dword ptr [edi + 0x44]'], [1862492466, 'e899f2ffff', 'call', '0x6f0353d0'], [1862492471, '8b4f44', 'mov', 'ecx, dword ptr [edi + 0x44]'], [1862492474, '85c9', 'test', 'ecx, ecx'], [1862492476, '7406', 'je', '0x6f036144'], [1862492478, '8b01', 'mov', 'eax, dword ptr [ecx]'], [1862492480, '6a01', 'push', '1'], [1862492482, 'ff10', 'call', 'dword ptr [eax]'], [1862492484, '85f6', 'test', 'esi, esi'], [1862492486, '7402', 'je', '0x6f03614a'], [1862492488, 'ffd6', 'call', 'esi'], [1862492490, '8b1db05fbc6f', 'mov', 'ebx, dword ptr [0x6fbc5fb0]'], [1862492496, '85db', 'test', 'ebx, ebx'], [1862492498, '7416', 'je', '0x6f03616a'], [1862492500, '8bcb', 'mov', 'ecx, ebx'], [1862492502, 'e8d5f70c00', 'call', '0x6f105930'], [1862492507, '6a00', 'push', '0'], [1862492509, '6aff', 'push', '-1'], [1862492511, '68700b956f', 'push', '0x6f950b70'], [1862492516, '53', 'push', 'ebx'], [1862492517, 'e864a40e00', 'call', '0x6f1205ce'], [1862492522, '8b1da440be6f', 'mov', 'ebx, dword ptr [0x6fbe40a4]'], [1862492528, 'c705b05fbc6f00000000', 'mov', 'dword ptr [0x6fbc5fb0], 0'], [1862492538, '85db', 'test', 'ebx, ebx'], [1862492540, '7416', 'je', '0x6f036194'], [1862492542, '8bcb', 'mov', 'ecx, ebx'], [1862492544, 'e83b82ffff', 'call', '0x6f02e3c0'], [1862492549, '6a00', 'push', '0'], [1862492551, '6aff', 'push', '-1'], [1862492553, '68700b956f', 'push', '0x6f950b70'], [1862492558, '53', 'push', 'ebx'], [1862492559, 'e83aa40e00', 'call', '0x6f1205ce'], [1862492564, 'c705a440be6f00000000', 'mov', 'dword ptr [0x6fbe40a4], 0'], [1862492574, '8b5f34', 'mov', 'ebx, dword ptr [edi + 0x34]'], [1862492577, '85db', 'test', 'ebx, ebx'], [1862492579, '742e', 'je', '0x6f0361d3'], [1862492581, '895db8', 'mov', 'dword ptr [ebp - 0x48], ebx'], [1862492584, '8bcb', 'mov', 'ecx, ebx'], [1862492586, 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'], [1862492593, 'e83af1ffff', 'call', '0x6f0352f0'], [1862492598, '8bcb', 'mov', 'ecx, ebx'], [1862492600, 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], [1862492607, 'e81c6f0100', 'call', '0x6f04d0e0'], [1862492612, '6a00', 'push', '0'], [1862492614, '6aff', 'push', '-1'], [1862492616, '68700b956f', 'push', '0x6f950b70'], [1862492621, '53', 'push', 'ebx'], [1862492622, 'e8fba30e00', 'call', '0x6f1205ce'], [1862492627, 'c7473400000000', 'mov', 'dword ptr [edi + 0x34], 0'], [1862492634, '85f6', 'test', 'esi, esi'], [1862492636, '7402', 'je', '0x6f0361e0'], [1862492638, 'ffd6', 'call', 'esi'], [1862492640, '837d0800', 'cmp', 'dword ptr [ebp + 8], 0'], [1862492644, '7409', 'je', '0x6f0361ef'], [1862492646, '8bcf', 'mov', 'ecx, edi'], [1862492648, 'e8f3baffff', 'call', '0x6f031ce0'], [1862492653, 'eb5f', 'jmp', '0x6f03624e'], [1862492655, '33db', 'xor', 'ebx, ebx'], [1862492657, '395f5c', 'cmp', 'dword ptr [edi + 0x5c], ebx'], [1862492660, '7616', 'jbe', '0x6f03620c'], [1862492662, '8b4760', 'mov', 'eax, dword ptr [edi + 0x60]'], [1862492665, '8b0c98', 'mov', 'ecx, dword ptr [eax + ebx*4]'], [1862492668, '85c9', 'test', 'ecx, ecx'], [1862492670, '7406', 'je', '0x6f036206'], [1862492672, '8b01', 'mov', 'eax, dword ptr [ecx]'], [1862492674, '6a01', 'push', '1'], [1862492676, 'ff10', 'call', 'dword ptr [eax]'], [1862492678, '43', 'inc', 'ebx'], [1862492679, '3b5f5c', 'cmp', 'ebx, dword ptr [edi + 0x5c]'], [1862492682, '72ea', 'jb', '0x6f0361f6'], [1862492684, '8b4760', 'mov', 'eax, dword ptr [edi + 0x60]'], [1862492687, '85c0', 'test', 'eax, eax'], [1862492689, '740f', 'je', '0x6f036222'], [1862492691, '6a00', 'push', '0'], [1862492693, '6afe', 'push', '-2'], [1862492695, '68c0a8b76f', 'push', '0x6fb7a8c0'], [1862492700, '50', 'push', 'eax'], [1862492701, 'e8aca30e00', 'call', '0x6f1205ce'], [1862492706, 'c7475800000000', 'mov', 'dword ptr [edi + 0x58], 0'], [1862492713, 'c7475c00000000', 'mov', 'dword ptr [edi + 0x5c], 0'], [1862492720, 'c7476000000000', 'mov', 'dword ptr [edi + 0x60], 0'], [1862492727, 'ff774c', 'push', 'dword ptr [edi + 0x4c]'], [1862492730, '6a00', 'push', '0'], [1862492732, 'ff7750', 'push', 'dword ptr [edi + 0x50]'], [1862492735, 'e876b47300', 'call', '0x6f7716ba'], [1862492740, '83c40c', 'add', 'esp, 0xc'], [1862492743, 'c7475400000000', 'mov', 'dword ptr [edi + 0x54], 0'], [1862492750, '85f6', 'test', 'esi, esi'], [1862492752, '7402', 'je', '0x6f036254'], [1862492754, 'ffd6', 'call', 'esi'], [1862492756, '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], [1862492759, '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], [1862492766, '59', 'pop', 'ecx'], [1862492767, '5f', 'pop', 'edi'], [1862492768, '5e', 'pop', 'esi'], [1862492769, '5b', 'pop', 'ebx'], [1862492770, '8b4df0', 'mov', 'ecx, dword ptr [ebp - 0x10]'], [1862492773, '33cd', 'xor', 'ecx, ebp'], [1862492775, 'e8b9ae7300', 'call', '0x6f771125'], [1862492780, '8be5', 'mov', 'esp, ebp'], [1862492782, '5d', 'pop', 'ebp'], [1862492783, 'c20800', 'ret', '8']], 'size': 399, 'post_cc': 14, 'next_start': '83f18b56', 'candidates': [{'start': '6f035f20', 'start_hex': '6f035f20', 'iend': '6f035f30', 'size': 16, 'count': 7, 'kind': 'ret_seamless_prologue', 'pre_cc': 12, 'sha256': '84ec9eb6a1bdd786612b17083b9a4844370d47c083261177cb8fe59867a147e9', 'head8': '8b411c85c0740850', 'post_cc': 0, 'seq': [[1862491936, '8b411c', 'mov', 'eax, dword ptr [ecx + 0x1c]'], [1862491939, '85c0', 'test', 'eax, eax'], [1862491941, '7408', 'je', '0x6f035f2f'], [1862491943, '50', 'push', 'eax'], [1862491944, '6a00', 'push', '0'], [1862491946, 'e831fdffff', 'call', '0x6f035c60'], [1862491951, 'c3', 'ret', '']]}, {'start': '6f0360e3', 'start_hex': '6f0360e3', 'iend': '6f036272', 'size': 399, 'count': 127, 'kind': 'ret_cc14', 'pre_cc': 1, 'sha256': '577507643a98534d4a6cc764ef3664f55fdbb31ffcfc3e42ad5bed327851f16d', 'head8': '93b56f8d8b100100', 'post_cc': 14, 'seq': [[1862492387, '93', 'xchg', 'ebx, eax'], [1862492388, 'b56f', 'mov', 'ch, 0x6f'], [1862492390, '8d8b10010000', 'lea', 'ecx, [ebx + 0x110]'], [1862492396, 'e8efc4ffff', 'call', '0x6f0325e0'], [1862492401, '8d8b10010000', 'lea', 'ecx, [ebx + 0x110]'], [1862492407, 'e854f0ffff', 'call', '0x6f035150'], [1862492412, '85f6', 'test', 'esi, esi'], [1862492414, '7402', 'je', '0x6f036102'], [1862492416, 'ffd6', 'call', 'esi'], [1862492418, '8b4f40', 'mov', 'ecx, dword ptr [edi + 0x40]'], [1862492421, '85c9', 'test', 'ecx, ecx'], [1862492423, '741a', 'je', '0x6f036123'], [1862492425, 'e8f2efffff', 'call', '0x6f035100'], [1862492430, '8b4f40', 'mov', 'ecx, dword ptr [edi + 0x40]'], [1862492433, 'e8baf2ffff', 'call', '0x6f0353d0'], [1862492438, '8b4f40', 'mov', 'ecx, dword ptr [edi + 0x40]'], [1862492441, '85c9', 'test', 'ecx, ecx'], [1862492443, '7406', 'je', '0x6f036123'], [1862492445, '8b01', 'mov', 'eax, dword ptr [ecx]'], [1862492447, '6a01', 'push', '1'], [1862492449, 'ff10', 'call', 'dword ptr [eax]'], [1862492451, '8b4f44', 'mov', 'ecx, dword ptr [edi + 0x44]'], [1862492454, '85c9', 'test', 'ecx, ecx'], [1862492456, '741a', 'je', '0x6f036144'], [1862492458, 'e8d1efffff', 'call', '0x6f035100'], [1862492463, '8b4f44', 'mov', 'ecx, dword ptr [edi + 0x44]'], [1862492466, 'e899f2ffff', 'call', '0x6f0353d0'], [1862492471, '8b4f44', 'mov', 'ecx, dword ptr [edi + 0x44]'], [1862492474, '85c9', 'test', 'ecx, ecx'], [1862492476, '7406', 'je', '0x6f036144'], [1862492478, '8b01', 'mov', 'eax, dword ptr [ecx]'], [1862492480, '6a01', 'push', '1'], [1862492482, 'ff10', 'call', 'dword ptr [eax]'], [1862492484, '85f6', 'test', 'esi, esi'], [1862492486, '7402', 'je', '0x6f03614a'], [1862492488, 'ffd6', 'call', 'esi'], [1862492490, '8b1db05fbc6f', 'mov', 'ebx, dword ptr [0x6fbc5fb0]'], [1862492496, '85db', 'test', 'ebx, ebx'], [1862492498, '7416', 'je', '0x6f03616a'], [1862492500, '8bcb', 'mov', 'ecx, ebx'], [1862492502, 'e8d5f70c00', 'call', '0x6f105930'], [1862492507, '6a00', 'push', '0'], [1862492509, '6aff', 'push', '-1'], [1862492511, '68700b956f', 'push', '0x6f950b70'], [1862492516, '53', 'push', 'ebx'], [1862492517, 'e864a40e00', 'call', '0x6f1205ce'], [1862492522, '8b1da440be6f', 'mov', 'ebx, dword ptr [0x6fbe40a4]'], [1862492528, 'c705b05fbc6f00000000', 'mov', 'dword ptr [0x6fbc5fb0], 0'], [1862492538, '85db', 'test', 'ebx, ebx'], [1862492540, '7416', 'je', '0x6f036194'], [1862492542, '8bcb', 'mov', 'ecx, ebx'], [1862492544, 'e83b82ffff', 'call', '0x6f02e3c0'], [1862492549, '6a00', 'push', '0'], [1862492551, '6aff', 'push', '-1'], [1862492553, '68700b956f', 'push', '0x6f950b70'], [1862492558, '53', 'push', 'ebx'], [1862492559, 'e83aa40e00', 'call', '0x6f1205ce'], [1862492564, 'c705a440be6f00000000', 'mov', 'dword ptr [0x6fbe40a4], 0'], [1862492574, '8b5f34', 'mov', 'ebx, dword ptr [edi + 0x34]'], [1862492577, '85db', 'test', 'ebx, ebx'], [1862492579, '742e', 'je', '0x6f0361d3'], [1862492581, '895db8', 'mov', 'dword ptr [ebp - 0x48], ebx'], [1862492584, '8bcb', 'mov', 'ecx, ebx'], [1862492586, 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'], [1862492593, 'e83af1ffff', 'call', '0x6f0352f0'], [1862492598, '8bcb', 'mov', 'ecx, ebx'], [1862492600, 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], [1862492607, 'e81c6f0100', 'call', '0x6f04d0e0'], [1862492612, '6a00', 'push', '0'], [1862492614, '6aff', 'push', '-1'], [1862492616, '68700b956f', 'push', '0x6f950b70'], [1862492621, '53', 'push', 'ebx'], [1862492622, 'e8fba30e00', 'call', '0x6f1205ce'], [1862492627, 'c7473400000000', 'mov', 'dword ptr [edi + 0x34], 0'], [1862492634, '85f6', 'test', 'esi, esi'], [1862492636, '7402', 'je', '0x6f0361e0'], [1862492638, 'ffd6', 'call', 'esi'], [1862492640, '837d0800', 'cmp', 'dword ptr [ebp + 8], 0'], [1862492644, '7409', 'je', '0x6f0361ef'], [1862492646, '8bcf', 'mov', 'ecx, edi'], [1862492648, 'e8f3baffff', 'call', '0x6f031ce0'], [1862492653, 'eb5f', 'jmp', '0x6f03624e'], [1862492655, '33db', 'xor', 'ebx, ebx'], [1862492657, '395f5c', 'cmp', 'dword ptr [edi + 0x5c], ebx'], [1862492660, '7616', 'jbe', '0x6f03620c'], [1862492662, '8b4760', 'mov', 'eax, dword ptr [edi + 0x60]'], [1862492665, '8b0c98', 'mov', 'ecx, dword ptr [eax + ebx*4]'], [1862492668, '85c9', 'test', 'ecx, ecx'], [1862492670, '7406', 'je', '0x6f036206'], [1862492672, '8b01', 'mov', 'eax, dword ptr [ecx]'], [1862492674, '6a01', 'push', '1'], [1862492676, 'ff10', 'call', 'dword ptr [eax]'], [1862492678, '43', 'inc', 'ebx'], [1862492679, '3b5f5c', 'cmp', 'ebx, dword ptr [edi + 0x5c]'], [1862492682, '72ea', 'jb', '0x6f0361f6'], [1862492684, '8b4760', 'mov', 'eax, dword ptr [edi + 0x60]'], [1862492687, '85c0', 'test', 'eax, eax'], [1862492689, '740f', 'je', '0x6f036222'], [1862492691, '6a00', 'push', '0'], [1862492693, '6afe', 'push', '-2'], [1862492695, '68c0a8b76f', 'push', '0x6fb7a8c0'], [1862492700, '50', 'push', 'eax'], [1862492701, 'e8aca30e00', 'call', '0x6f1205ce'], [1862492706, 'c7475800000000', 'mov', 'dword ptr [edi + 0x58], 0'], [1862492713, 'c7475c00000000', 'mov', 'dword ptr [edi + 0x5c], 0'], [1862492720, 'c7476000000000', 'mov', 'dword ptr [edi + 0x60], 0'], [1862492727, 'ff774c', 'push', 'dword ptr [edi + 0x4c]'], [1862492730, '6a00', 'push', '0'], [1862492732, 'ff7750', 'push', 'dword ptr [edi + 0x50]'], [1862492735, 'e876b47300', 'call', '0x6f7716ba'], [1862492740, '83c40c', 'add', 'esp, 0xc'], [1862492743, 'c7475400000000', 'mov', 'dword ptr [edi + 0x54], 0'], [1862492750, '85f6', 'test', 'esi, esi'], [1862492752, '7402', 'je', '0x6f036254'], [1862492754, 'ffd6', 'call', 'esi'], [1862492756, '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], [1862492759, '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], [1862492766, '59', 'pop', 'ecx'], [1862492767, '5f', 'pop', 'edi'], [1862492768, '5e', 'pop', 'esi'], [1862492769, '5b', 'pop', 'ebx'], [1862492770, '8b4df0', 'mov', 'ecx, dword ptr [ebp - 0x10]'], [1862492773, '33cd', 'xor', 'ecx, ebp'], [1862492775, 'e8b9ae7300', 'call', '0x6f771125'], [1862492780, '8be5', 'mov', 'esp, ebp'], [1862492782, '5d', 'pop', 'ebp'], [1862492783, 'c20800', 'ret', '8']]}], 'attribution': '无缝区双候选并立（wall 锚 0x6f035f20 16B/7 linear197／ret 前锚 0x6f0360e3 399B/127 linear57·均非 call 靶）＝归容非定谳', 'site_form': 'c705'}, '6f036d94': {'site': '6f036d94', 'host': {'start': '6f036d70', 'iend': '6f036d9d', 'size': 45, 'count': 17, 'kind': 'ret_cc3', 'pre_cc': 3, 'post_cc': 3, 'sha256': '8e4260357b1c2eed5b9e0b92a702a004aa7c35991207b7884081ff537daead16', 'head8': '568b35a440be6f57'}, 'seq': [[1862495600, '56', 'push', 'esi'], [1862495601, '8b35a440be6f', 'mov', 'esi, dword ptr [0x6fbe40a4]'], [1862495607, '57', 'push', 'edi'], [1862495608, '8bf9', 'mov', 'edi, ecx'], [1862495610, '85f6', 'test', 'esi, esi'], [1862495612, '7416', 'je', '0x6f036d94'], [1862495614, '8bce', 'mov', 'ecx, esi'], [1862495616, 'e83b76ffff', 'call', '0x6f02e3c0'], [1862495621, '6a00', 'push', '0'], [1862495623, '6aff', 'push', '-1'], [1862495625, '68700b956f', 'push', '0x6f950b70'], [1862495630, '56', 'push', 'esi'], [1862495631, 'e83a980e00', 'call', '0x6f1205ce'], [1862495636, '893da440be6f', 'mov', 'dword ptr [0x6fbe40a4], edi'], [1862495642, '5f', 'pop', 'edi'], [1862495643, '5e', 'pop', 'esi'], [1862495644, 'c3', 'ret', '']], 'size': 45, 'post_cc': 3, 'next_start': '6f036da0', 'attribution': 'wall+linear 定谳', 'site_form': '89'}}


def run():
    # ---- S0 基线 ----
    chk(R96.base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(R96.data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99..127 PIN 链"
         " import（probe_audio_caller8_ev←a0host←hostband7←neighband3←…）复用零手抄")

    # ---- S1 ①表前缀继承形 map ----
    base_lo = 0x6F95288C
    base_t = PREFIX["6f95288c"]
    chk(base_t["slots"] == 23 and base_t["prefix_vs_CAgentBaseAbs"] == 23,
        "S1 base table self-prefix 23")
    zero = 0
    for lo_s, m in PREFIX.items():
        if lo_s == "6f95288c":
            continue
        lo = int(lo_s, 16)
        if m["slots"] is not None:
            hi = lo + m["slots"] * 4
            chk(col_shape(struct.unpack("<I", rb(hi, 4))[0]),
                "S1 %s hi COL live" % lo_s)
        bt = [struct.unpack("<I", rb(base_lo + 4 * i, 4))[0] for i in
              range(min(23, m["slots"] if m["slots"] else 23))]
        st = [struct.unpack("<I", rb(lo + 4 * i, 4))[0] for i in
              range(min(23, m["slots"] if m["slots"] else 23))]
        pref = 0
        for i in range(len(bt)):
            if bt[i] == st[i]:
                pref += 1
            else:
                break
        chk(pref == m["prefix_vs_CAgentBaseAbs"], "S1 %s prefix %d" % (lo_s, pref))
        if pref == 0:
            zero += 1
    chk(zero == len(PREFIX) - 1, "S1 all-non-base prefix zero")
    emit("[S1] **①Po/Re 域集类型语义＝表前缀继承形 map**＝30 表（15 slot15 家族表＋八 "
         "caller 挂载表等）prefix_vs_CAgentBaseAbs 全零（基表自指 23）＝**slot15 家族表"
         "无 CAgentBaseAbs 槽嵌入＝继承形非 vt 嵌入式＝域布局共享与表布局独立机读**＝八 "
         "Po/Re 体委托 a0b0 算 this 域集（域布局跨类共享形）＝继承链机读化＝域窗沿留（CHD"
         " 走链＝x86 COL 无 CHD 指针域＝基类链 RTTI 化他法域窗）")

    # ---- S2 ②slot15/16 配对拓扑 ----
    for x in A010H:
        h = x["host"]
        chk(h is not None, "S2 %s host found" % x["site"])
        g = R96.body_facts(int(h["start"], 16))
        chk(("%08x" % g["start"], g["iend"] - g["start"], len(g["seq"]), g["kind"]) ==
            (h["start"], h["size"], h["count"], h["kind"]),
            "S2 %s host extent live" % x["site"])
        chk(int(h["start"], 16) <= int(x["site"], 16) < int(h["iend"], 16),
            "S2 %s within host" % x["site"])
    hosts15 = [x["host"]["start"] for x in A010H]
    inter = [h for h in PAIR["a0b0_callers"] if h in hosts15]
    chk(len(inter) == 0, "S2 a0b0 caller ∩ a010 caller == empty")
    offs = sorted(set(x["host"]["off"] for x in A010H))
    emit("[S2] **②slot15/16 成对配对拓扑＝a010 13 站宿主全解**＝{0x6f03a330 32B/15 "
         "ret_seamless_prologue off 9（注记七十 a010 调用壳既档 join）＋0x6f0fe 带十二体"
         " off 11 统一（61B/23～257B/78·轮 122 带内既档密度承档）}＝**∩ a0b0 八 caller＝"
         "空集＝成对方法服务不相交 caller 族机读**（dump 侧＝0x6f0fe 位置行为带／checksum"
         " 侧＝Po/Re 修正子族）＝**同签名 join**＝{a0b0 0x6f10a0b0 652B/209 ret 4（轮 126"
         " 既钉）／a010 0x6f10a010 156B/53 ret 4（轮 122 既钉）＝thiscall 单栈参同 arg 形}"
         "＝「校验和＋转储」同签名同槽邻＝业务配对语义 UNPROVEN（域窗沿留承轮 127）")
    chk(offs == [9, 11], "S2 a010 station off forms {9,11}")

    # ---- S3 ③四写站宿主 extent＋全 SEQ（边界集合机验真宿主）----
    tot = 0
    for s, w in WR.items():
        bodies = []
        if w.get("host"):
            bodies.append((w["host"], w["seq"]))
        else:
            for c in w["candidates"]:
                bodies.append((c, c["seq"]))
        for h, seq in bodies:
            g = R96.body_facts(int(h["start"], 16))
            chk(("%08x" % g["start"], ("%08x" % g["iend"]), g["iend"] - g["start"],
                 len(g["seq"]), g["kind"], g["pre_cc"]) ==
                (h["start"], h["iend"], h["size"], h["count"], h["kind"], h["pre_cc"]),
                "S3 %s host %s extent live" % (s, h["start"]))
            chk(g["sha256"] == h["sha256"], "S3 %s host %s sha" % (s, h["start"]))
            iend = int(h["start"], 16) + h["size"]
            chk(rb(iend, h["post_cc"]) == bytes([0xCC]) * h["post_cc"],
                "S3 %s host %s post wall" % (s, h["start"]))
            rows = [[a, hh, m, o] for a, hh, m, o in g["seq"]]
            chk(rows == seq, "S3 %s host %s seq rows (%d)" % (s, h["start"], len(rows)))
            tot += len(rows)
        emit("[S3] %s 全 %d 条（%s）：" % (s, len(bodies[-1][1]),
                                          w.get("attribution", "")))
        for h, seq in bodies:
            emit(NL.join("%4d %s %-14s %-6s %s" % (j, r[0], r[1], r[2], r[3])
                         for j, r in enumerate(seq)))
    chk(tot == 214, "S3 total rows 214")
    # 站行核：四站字节形＋落位（6f036194 落双候选 ret 前锚内）
    site_expect = {"6f0325b1": ("6f032590", "c705"), "6f03390f": ("6f033890", "8935"),
                   "6f036194": ("6f0360e3", "c705"), "6f036d94": ("6f036d70", "893d")}
    for s, (hs, pre) in site_expect.items():
        w = WR[s]
        rows = w["seq"] if w.get("host") else \
            [r for c in w["candidates"] for r in c["seq"]]
        hit = [r for r in rows if ("%08x" % r[0]) == s]
        chk(len(hit) == 1 and hit[0][1].startswith(pre),
            "S3 %s station row %s form" % (s, pre))
    emit("[S3b] **③四写站宿主 extent＋逐句（边界集合机验真宿主）＝{0x6f032590 45B/14 "
         "ret_cc3（c705 imm0 init·wall+linear 定谳）／**0x6f033890 150B/49 ret_cc10（8935 "
         "赋值＝SEH 帧构造体·wall+linear+call_target 三通道定谳＝[slot] 构造站**）／"
         "0x6f036d70 45B/17 ret_cc3（893d 赋值·wall+linear 定谳）三体定谳＋0x6f036194 无缝"
         "区双候选并立 {0x6f035f20 16B/7 ret_seamless_prologue wall 锚 linear197／"
         "0x6f0360e3 399B/127 ret_cc14 ret 前锚 linear57·均非 call 靶＝归容非定谳如实}＝"
         "**214 条机械清单**＝e0231 timerev2/timerev4 系站址既档 join（四站址逐位合）＝"
         "假起点 0x6f03390d 勘正实录＝弱候选垃圾解码（push cs 起）被边界集合机验拦下＝真"
         "宿主 0x6f033890＝机读形＝{init 清零形×2＋对象赋值形×2＋构造体}＝容器构造/赋值生命"
         "周期站谱＝域词（容器对象归属）＝池/句柄域窗沿留")

    emit("[沿留] ①CHD 走链他法基类链 RTTI 化＝域窗沿留（x86 COL 无 CHD 指针域）②各表业"
         "务语义＝域窗沿留③slot15/16 成对业务配对语义＝域窗沿留承轮 127④容器对象归属与 "
         "0x6f032/0x6f036 带余体＝池/句柄域窗沿留⑤运行期＝他机承原样⑥轮 127 沿留③⑤⑥承"
         "原样＝**轮 127 沿留移交①②（域集类型语义＋配对拓扑）＋余力④（四写站带体逐句）"
         "就此闭合（30 表前缀继承形 map＋a010 13 站拓扑空集＋同签名 join＋四站五体 214 条"
         "SEQ＋e0231 既档 join 落档不落码）**＝调度检索锚：本刀按提交哈希或台账轮 128 节"
         "「Po/Re 域集语义与配对拓扑就此闭合」句核落库")

    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for fl in FAILS:
            emit("[FAIL] " + fl)
    print(NL.join(OUT))
    if FAILS:
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv or "--check" in sys.argv:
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
        if "--write" in sys.argv:
            mode = "WRITE-NEW" if h_old == "absent" else ("REWRITE-SAME" if h_new == h_old else "REWRITE-DIFF")
            with open(path, "w", encoding="utf-8", newline=NL) as fh:
                fh.write(out)
            sys.stderr.write("[probe] summary %s sha256 %s\n" % (mode, h_new))
            if FAILS:
                sys.exit(1)
        else:
            sys.stderr.write("[probe] check %s sha256 %s\n"
                             % ("MATCH" if h_new == h_old else "MISMATCH", h_new))
            if h_new != h_old or FAILS:
                sys.exit(1)
    else:
        run()
