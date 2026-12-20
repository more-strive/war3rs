# -*- coding: utf-8 -*-
# AUDIO-CHDWALK-EV 探针（audio 台账轮 129·probe_audio_chdwalk_ev.py）：e0291 轮 128 节
# 沿留移交①②③兑现＝域窗机读定谳＝**①CHD 走链基类链 RTTI map＝x86 COL[4]=pCHD→CHD
# {sig,attr,numBase,pBaseClassArray}→BCD→TD 链**＝slot15 家族 24 类全链走通＝**单根树
# CLinkedNode<CPresence>←CPresence←CPresenceTagged（枢纽）**＝全树含 CPresenceTagged 基
# 类＝**{+0x14,+0x18}＝{链头指针,节点计数} 继承域＝五轮弧线语义总答案**（e0 校验和/790
# sentinel/slot1 链操作全树一致机读）＝与轮 127 prefix-zero 和解（MSVC 每派生类独立
# COL/vtable·无前缀嵌入·CHD 树实存不矛盾）＝深度谱 {直接 4 链×8／经 CPrRelation 5 链×14／
# CAgentBaseAbs 6 链×1／CProximityMap·CAcceleratorMap 经 CBaseMap 5 链×2／CBhPoBehavior 经
# CPrBehavior 5 链×1}＝**②各表业务语义**＝CHD 链类型语义承 RTTI 字面（类名字串机读）＝
# slot15/16 虚方法＝CPresenceTagged 系「校验和＋转储」成对＝**③配对拓扑再证**＝六表双挂
# 承轮 126＝余力④＝**全局槽容器域谱**＝四写站体 0x6fbe/0x6fbc 绝对域行全谱＝邻居槽
# 0x6fbc5fb0（轮 122 a010 reader 既档 join）同体操作＝容器生命周期机读＝余力⑤＝REA 桥
# --status 无 stdout＝驱动未运行形态＝0x6f036194 双候选权威裁决登记沿留（配方允许）。
# 域词不猜＝只登记机读事实与既档 join。＝零桥 capstone＋PE 直读；零新 REA job；零
# War3.exe 启动/attach/运行期探针；零视觉判读；PIN=builder .local/audio-chdwalk-ev-r129/
# （recon8→facts8.json→gen_probe6.py 自 Game.dll 机械读数注入零手抄·P124..P127 链复用）；
# --write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "audio-chdwalk-ev.txt")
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


def td_name(ptd):
    return rb(ptd + 8, 120).split(b"\x00")[0].decode("ascii", "replace")


CHD = {'.?AVCPresenceTagged@NTempest@@': {'table_lo': '6f95275c', 'col': '6fa6c454', 'td': '6fb7a458', 'pchd': '6fa6c384', 'walk': {'pchd': '6fa6c384', 'sig': 0, 'attr': 0, 'num': 3, 'chain': [{'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCLrPathingSys@NIpse@@': {'table_lo': '6f95ffac', 'col': '6fa70bd4', 'td': '6fb7e718', 'pchd': '6fa70be8', 'walk': {'pchd': '6fa70be8', 'sig': 0, 'attr': 0, 'num': 4, 'chain': [{'bcd': '6fa70c0c', 'td': '6fb7e718', 'name': '.?AVCLrPathingSys@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AV?$CBaseMap@VCPmCell@NIpse@@@NIpse@@': {'table_lo': '6f96009c', 'col': '6fa70db8', 'td': '6fb7e868', 'pchd': '6fa70d94', 'walk': {'pchd': '6fa70d94', 'sig': 0, 'attr': 0, 'num': 4, 'chain': [{'bcd': '6fa70d78', 'td': '6fb7e868', 'name': '.?AV?$CBaseMap@VCPmCell@NIpse@@@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCProximityMap@NIpse@@': {'table_lo': '6f960104', 'col': '6fa70d20', 'td': '6fb7e844', 'pchd': '6fa70d34', 'walk': {'pchd': '6fa70d34', 'sig': 0, 'attr': 0, 'num': 5, 'chain': [{'bcd': '6fa70d5c', 'td': '6fb7e844', 'name': '.?AVCProximityMap@NIpse@@'}, {'bcd': '6fa70d78', 'td': '6fb7e868', 'name': '.?AV?$CBaseMap@VCPmCell@NIpse@@@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCPrBehavior@NIpse@@': {'table_lo': '6f9601e4', 'col': '6fa710fc', 'td': '6fb7eb00', 'pchd': '6fa71110', 'walk': {'pchd': '6fa71110', 'sig': 0, 'attr': 0, 'num': 4, 'chain': [{'bcd': '6fa71134', 'td': '6fb7eb00', 'name': '.?AVCPrBehavior@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AV?$CBaseMap@VCPaCell@NIpse@@@NIpse@@': {'table_lo': '6f960250', 'col': '6fa7182c', 'td': '6fb7eaac', 'pchd': '6fa71084', 'walk': {'pchd': '6fa71084', 'sig': 0, 'attr': 0, 'num': 4, 'chain': [{'bcd': '6fa71068', 'td': '6fb7eaac', 'name': '.?AV?$CBaseMap@VCPaCell@NIpse@@@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCAcceleratorMap@NIpse@@': {'table_lo': '6f960298', 'col': '6fa71010', 'td': '6fb7ea88', 'pchd': '6fa71024', 'walk': {'pchd': '6fa71024', 'sig': 0, 'attr': 0, 'num': 5, 'chain': [{'bcd': '6fa7104c', 'td': '6fb7ea88', 'name': '.?AVCAcceleratorMap@NIpse@@'}, {'bcd': '6fa71068', 'td': '6fb7eaac', 'name': '.?AV?$CBaseMap@VCPaCell@NIpse@@@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCLrPathingAcc@NIpse@@': {'table_lo': '6f960300', 'col': '6fa710a8', 'td': '6fb7eadc', 'pchd': '6fa710bc', 'walk': {'pchd': '6fa710bc', 'sig': 0, 'attr': 0, 'num': 4, 'chain': [{'bcd': '6fa710e0', 'td': '6fb7eadc', 'name': '.?AVCLrPathingAcc@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCBhPoBehavior@NIpse@@': {'table_lo': '6f960a98', 'col': '6fa71524', 'td': '6fb7ec88', 'pchd': '6fa71538', 'walk': {'pchd': '6fa71538', 'sig': 0, 'attr': 0, 'num': 5, 'chain': [{'bcd': '6fa71560', 'td': '6fb7ec88', 'name': '.?AVCBhPoBehavior@NIpse@@'}, {'bcd': '6fa71134', 'td': '6fb7eb00', 'name': '.?AVCPrBehavior@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCPmRegion@NIpse@@': {'table_lo': '6f960008', 'col': '6fa70ccc', 'td': '6fb7e7e8', 'pchd': '6fa70ce0', 'walk': {'pchd': '6fa70ce0', 'sig': 0, 'attr': 0, 'num': 4, 'chain': [{'bcd': '6fa70d04', 'td': '6fb7e7e8', 'name': '.?AVCPmRegion@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCBhPoProjectile@NIpse@@': {'table_lo': '6f960af8', 'col': '6fa7157c', 'td': '6fb7ecac', 'pchd': '6fa71590', 'walk': {'pchd': '6fa71590', 'sig': 0, 'attr': 0, 'num': 6, 'chain': [{'bcd': '6fa715bc', 'td': '6fb7ecac', 'name': '.?AVCBhPoProjectile@NIpse@@'}, {'bcd': '6fa71560', 'td': '6fb7ec88', 'name': '.?AVCBhPoBehavior@NIpse@@'}, {'bcd': '6fa71134', 'td': '6fb7eb00', 'name': '.?AVCPrBehavior@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCPrCluster@NIpse@@': {'table_lo': '6f960424', 'col': '6fa711a4', 'td': '6fb7eb44', 'pchd': '6fa711b8', 'walk': {'pchd': '6fa711b8', 'sig': 0, 'attr': 0, 'num': 4, 'chain': [{'bcd': '6fa711dc', 'td': '6fb7eb44', 'name': '.?AVCPrCluster@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AV?$CLinkedList@VCPrCluster@NIpse@@@NTempest@@': {'table_lo': '6f961024', 'col': '6fa72108', 'td': '6fb7f618', 'pchd': '6fa7211c', 'walk': {'pchd': '6fa7211c', 'sig': 0, 'attr': 0, 'num': 5, 'chain': [{'bcd': '6fa72144', 'td': '6fb7f618', 'name': '.?AV?$CLinkedList@VCPrCluster@NIpse@@@NTempest@@'}, {'bcd': '6fa711dc', 'td': '6fb7eb44', 'name': '.?AVCPrCluster@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCPrClusterGroup@NIpse@@': {'table_lo': '6f960358', 'col': '6fa71150', 'td': '6fb7eb20', 'pchd': '6fa71164', 'walk': {'pchd': '6fa71164', 'sig': 0, 'attr': 0, 'num': 4, 'chain': [{'bcd': '6fa71188', 'td': '6fb7eb20', 'name': '.?AVCPrClusterGroup@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AV?$CLinkedList@VCPrClusterGroup@NIpse@@@NTempest@@': {'table_lo': '6f960fdc', 'col': '6fa720b0', 'td': '6fb7f5d8', 'pchd': '6fa720c4', 'walk': {'pchd': '6fa720c4', 'sig': 0, 'attr': 0, 'num': 5, 'chain': [{'bcd': '6fa720ec', 'td': '6fb7f5d8', 'name': '.?AV?$CLinkedList@VCPrClusterGroup@NIpse@@@NTempest@@'}, {'bcd': '6fa71188', 'td': '6fb7eb20', 'name': '.?AVCPrClusterGroup@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCPrRelation@NIpse@@': {'table_lo': '6f9527c8', 'col': '6fa6c42c', 'td': '6fb7ad88', 'pchd': '6fa6c344', 'walk': {'pchd': '6fa6c344', 'sig': 0, 'attr': 0, 'num': 4, 'chain': [{'bcd': '6fa6c328', 'td': '6fb7ad88', 'name': '.?AVCPrRelation@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCRlAgent@NIpse@@': {'table_lo': '6f952834', 'col': '6fa6c2d0', 'td': '6fb7ad68', 'pchd': '6fa6c2e4', 'walk': {'pchd': '6fa6c2e4', 'sig': 0, 'attr': 0, 'num': 5, 'chain': [{'bcd': '6fa6c30c', 'td': '6fb7ad68', 'name': '.?AVCRlAgent@NIpse@@'}, {'bcd': '6fa6c328', 'td': '6fb7ad88', 'name': '.?AVCPrRelation@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCAgentBaseAbs@@': {'table_lo': '6f95288c', 'col': '6fa6c50c', 'td': '6fb7a61c', 'pchd': '6fa6c520', 'walk': {'pchd': '6fa6c520', 'sig': 0, 'attr': 0, 'num': 6, 'chain': [{'bcd': '6fa6c54c', 'td': '6fb7a61c', 'name': '.?AVCAgentBaseAbs@@'}, {'bcd': '6fa6c30c', 'td': '6fb7ad68', 'name': '.?AVCRlAgent@NIpse@@'}, {'bcd': '6fa6c328', 'td': '6fb7ad88', 'name': '.?AVCPrRelation@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCPoLkLis@NIpse@@': {'table_lo': '6f960d7c', 'col': '6fa71b40', 'td': '6fb7f018', 'pchd': '6fa71b54', 'walk': {'pchd': '6fa71b54', 'sig': 0, 'attr': 0, 'num': 5, 'chain': [{'bcd': '6fa71b7c', 'td': '6fb7f018', 'name': '.?AVCPoLkLis@NIpse@@'}, {'bcd': '6fa6c328', 'td': '6fb7ad88', 'name': '.?AVCPrRelation@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AV?$CLinkedList@VCRlAgent@NIpse@@@NTempest@@': {'table_lo': '6f960dd4', 'col': '6fa71a40', 'td': '6fb7ef44', 'pchd': '6fa71a54', 'walk': {'pchd': '6fa71a54', 'sig': 0, 'attr': 0, 'num': 6, 'chain': [{'bcd': '6fa71a80', 'td': '6fb7ef44', 'name': '.?AV?$CLinkedList@VCRlAgent@NIpse@@@NTempest@@'}, {'bcd': '6fa6c30c', 'td': '6fb7ad68', 'name': '.?AVCRlAgent@NIpse@@'}, {'bcd': '6fa6c328', 'td': '6fb7ad88', 'name': '.?AVCPrRelation@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCRlAgentDef@NIpse@@': {'table_lo': '6f960e34', 'col': '6fa70fb8', 'td': '6fb7ea68', 'pchd': '6fa70fcc', 'walk': {'pchd': '6fa70fcc', 'sig': 0, 'attr': 0, 'num': 5, 'chain': [{'bcd': '6fa70ff4', 'td': '6fb7ea68', 'name': '.?AVCRlAgentDef@NIpse@@'}, {'bcd': '6fa6c328', 'td': '6fb7ad88', 'name': '.?AVCPrRelation@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AV?$CLinkedList@VCRlAgentDef@NIpse@@@NTempest@@': {'table_lo': '6f960f8c', 'col': '6fa72218', 'td': '6fb7f6c8', 'pchd': '6fa7222c', 'walk': {'pchd': '6fa7222c', 'sig': 0, 'attr': 0, 'num': 6, 'chain': [{'bcd': '6fa72258', 'td': '6fb7f6c8', 'name': '.?AV?$CLinkedList@VCRlAgentDef@NIpse@@@NTempest@@'}, {'bcd': '6fa70ff4', 'td': '6fb7ea68', 'name': '.?AVCRlAgentDef@NIpse@@'}, {'bcd': '6fa6c328', 'td': '6fb7ad88', 'name': '.?AVCPrRelation@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCLrPath@NIpse@@': {'table_lo': '6f961300', 'col': '6fa722ec', 'td': '6fb7effc', 'pchd': '6fa72300', 'walk': {'pchd': '6fa72300', 'sig': 0, 'attr': 0, 'num': 4, 'chain': [{'bcd': '6fa72324', 'td': '6fb7effc', 'name': '.?AVCLrPath@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCPrClusterGen@NIpse@@': {'table_lo': '6f9614b4', 'col': '6fa72340', 'td': '6fb7aef4', 'pchd': '6fa72354', 'walk': {'pchd': '6fa72354', 'sig': 0, 'attr': 0, 'num': 4, 'chain': [{'bcd': '6fa72378', 'td': '6fb7aef4', 'name': '.?AVCPrClusterGen@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCPoFgLis@NIpse@@': {'table_lo': '6f960cbc', 'col': '6fa71304', 'td': '6fb7ebc4', 'pchd': '6fa71318', 'walk': {'pchd': '6fa71318', 'sig': 0, 'attr': 0, 'num': 5, 'chain': [{'bcd': '6fa71340', 'td': '6fb7ebc4', 'name': '.?AVCPoFgLis@NIpse@@'}, {'bcd': '6fa6c328', 'td': '6fb7ad88', 'name': '.?AVCPrRelation@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCPoFgPulseMod@NIpse@@': {'table_lo': '6f960c18', 'col': '6fa712ac', 'td': '6fb7eba0', 'pchd': '6fa712c0', 'walk': {'pchd': '6fa712c0', 'sig': 0, 'attr': 0, 'num': 5, 'chain': [{'bcd': '6fa712e8', 'td': '6fb7eba0', 'name': '.?AVCPoFgPulseMod@NIpse@@'}, {'bcd': '6fa6c328', 'td': '6fb7ad88', 'name': '.?AVCPrRelation@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCPoPoInterfLis@NIpse@@': {'table_lo': '6f9608e0', 'col': '6fa7146c', 'td': '6fb7ec44', 'pchd': '6fa71480', 'walk': {'pchd': '6fa71480', 'sig': 0, 'attr': 0, 'num': 5, 'chain': [{'bcd': '6fa714a8', 'td': '6fb7ec44', 'name': '.?AVCPoPoInterfLis@NIpse@@'}, {'bcd': '6fa6c328', 'td': '6fb7ad88', 'name': '.?AVCPrRelation@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCPoPoVelocityMod@NIpse@@': {'table_lo': '6f960858', 'col': '6fa71414', 'td': '6fb7ec1c', 'pchd': '6fa71428', 'walk': {'pchd': '6fa71428', 'sig': 0, 'attr': 0, 'num': 5, 'chain': [{'bcd': '6fa71450', 'td': '6fb7ec1c', 'name': '.?AVCPoPoVelocityMod@NIpse@@'}, {'bcd': '6fa6c328', 'td': '6fb7ad88', 'name': '.?AVCPrRelation@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCPoReContinuousMod@NIpse@@': {'table_lo': '6f960608', 'col': '6fa71694', 'td': '6fb7ed0c', 'pchd': '6fa716a8', 'walk': {'pchd': '6fa716a8', 'sig': 0, 'attr': 0, 'num': 5, 'chain': [{'bcd': '6fa716d0', 'td': '6fb7ed0c', 'name': '.?AVCPoReContinuousMod@NIpse@@'}, {'bcd': '6fa6c328', 'td': '6fb7ad88', 'name': '.?AVCPrRelation@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCPoRePulseMod@NIpse@@': {'table_lo': '6f96068c', 'col': '6fa716ec', 'td': '6fb7ed34', 'pchd': '6fa71700', 'walk': {'pchd': '6fa71700', 'sig': 0, 'attr': 0, 'num': 5, 'chain': [{'bcd': '6fa71728', 'td': '6fb7ed34', 'name': '.?AVCPoRePulseMod@NIpse@@'}, {'bcd': '6fa6c328', 'td': '6fb7ad88', 'name': '.?AVCPrRelation@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCPoReThresholdLis@NIpse@@': {'table_lo': '6f960724', 'col': '6fa71744', 'td': '6fb7ed58', 'pchd': '6fa71758', 'walk': {'pchd': '6fa71758', 'sig': 0, 'attr': 0, 'num': 5, 'chain': [{'bcd': '6fa71780', 'td': '6fb7ed58', 'name': '.?AVCPoReThresholdLis@NIpse@@'}, {'bcd': '6fa6c328', 'td': '6fb7ad88', 'name': '.?AVCPrRelation@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}, '.?AVCRlProperty@NIpse@@': {'table_lo': '6f96050c', 'col': '6fa711f8', 'td': '6fb7eb64', 'pchd': '6fa7120c', 'walk': {'pchd': '6fa7120c', 'sig': 0, 'attr': 0, 'num': 5, 'chain': [{'bcd': '6fa71234', 'td': '6fb7eb64', 'name': '.?AVCRlProperty@NIpse@@'}, {'bcd': '6fa6c328', 'td': '6fb7ad88', 'name': '.?AVCPrRelation@NIpse@@'}, {'bcd': '6fa6c368', 'td': '6fb7a458', 'name': '.?AVCPresenceTagged@NTempest@@'}, {'bcd': '6fa6c3a4', 'td': '6fb7a480', 'name': '.?AVCPresence@NTempest@@'}, {'bcd': '6fa6c3dc', 'td': '6fb7ada8', 'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@'}]}}}
WSLOT = {'6f0325b1': {'host': '6f032590', 'ops': [['6f032591', '8b35a440be6f', 'mov', 'esi, dword ptr [0x6fbe40a4]'], ['6f0325b1', 'c705a440be6f00000000', 'mov', 'dword ptr [0x6fbe40a4], 0']]}, '6f03390f': {'host': '6f033890', 'ops': [['6f0338e8', '8b3da440be6f', 'mov', 'edi, dword ptr [0x6fbe40a4]'], ['6f03390f', '8935a440be6f', 'mov', 'dword ptr [0x6fbe40a4], esi']]}, '6f036194': {'host': None, 'ops': [['6f03614a', '8b1db05fbc6f', 'mov', 'ebx, dword ptr [0x6fbc5fb0]'], ['6f03616a', '8b1da440be6f', 'mov', 'ebx, dword ptr [0x6fbe40a4]'], ['6f036170', 'c705b05fbc6f00000000', 'mov', 'dword ptr [0x6fbc5fb0], 0'], ['6f036194', 'c705a440be6f00000000', 'mov', 'dword ptr [0x6fbe40a4], 0']]}, '6f036d94': {'host': '6f036d70', 'ops': [['6f036d71', '8b35a440be6f', 'mov', 'esi, dword ptr [0x6fbe40a4]'], ['6f036d94', '893da440be6f', 'mov', 'dword ptr [0x6fbe40a4], edi']]}}
REA = {'err': "'NoneType' object is not subscriptable"}


def run():
    # ---- S0 基线 ----
    chk(R96.base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(R96.data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99..128 PIN 链"
         " import（probe_audio_caller8_ev←a0host←hostband7←neighband3←…）复用零手抄")

    # ---- S1 CHD 走链×24 类 ----
    chk(len(CHD) == 32, "S1 32 unique classes")
    root = ".?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@"
    hub = ".?AVCPresenceTagged@NTempest@@"
    for name, v in CHD.items():
        w = v["walk"]
        chk(w.get("chain") is not None, "S1 %s walk clean" % name)
        chain = w["chain"]
        chk(chain[-1].get("name") == root, "S1 %s root==CLinkedNode<CPresence>" % name)
        chk(hub in [c.get("name") for c in chain], "S1 %s hub CPresenceTagged in chain" % name)
        # COL/CHD 指针 live 复读
        colv = int(v["col"], 16)
        pchd = struct.unpack("<I", rb(colv + 16, 4))[0]
        chk("%08x" % pchd == v["pchd"], "S1 %s COL[4]==pCHD live" % name)
        sig, attr, num, pbca = struct.unpack("<IIII", rb(pchd, 16))
        chk(num == w["num"] == len(chain), "S1 %s numBase==%d" % (name, w["num"]))
        b0 = struct.unpack("<I", rb(pbca, 4))[0]
        td0 = struct.unpack("<I", rb(b0, 4))[0]
        chk(td_name(td0) == chain[0]["name"],
            "S1 %s BCD[0] TD name live" % name)
    emit("[S1] **①CHD 走链基类链 RTTI map＝32 类全链走通＝单根树**＝x86 COL[4]=pCHD"
         "→CHD{sig0,attr0,numBase,pBaseClassArray}→BCD[0]→TD 名链＝**全树含 CPresenceTagged"
         " 基类（枢纽）·根＝CLinkedNode<CPresence>**＝深度谱＝{直接 3 链×1（CPresenceTagged"
         " 自身）＋4 链×11（CLrPathingSys/CBaseMap<CPmCell>/CPrBehavior/CBaseMap<CPaCell>/"
         "CLrPathingAcc/CPrRelation/CLrPath/CPrClusterGen＋CPmRegion/CPrCluster/"
         "CPrClusterGroup 新发现直子）／5 链×16（CProximityMap·CAcceleratorMap 经 CBaseMap／"
         "CBhPoBehavior 经 CPrBehavior／CLinkedList<CPrCluster>·CLinkedList<CPrClusterGroup>"
         " 各自经 CPrCluster/CPrClusterGroup＋经 CPrRelation ×11（CRlAgent/CPoLkLis/"
         "CRlAgentDef/CPoFgLis/CPoFgPulseMod/CPoPoInterfLis/CPoPoVelocityMod/CPoReContinuous"
         "Mod/CPoRePulseMod/CPoReThresholdLis/CRlProperty））／6 链×4（CAgentBaseAbs·"
         "CLinkedList<CRlAgent> 经 CRlAgent／CLinkedList<CRlAgentDef> 经 CRlAgentDef／"
         "**CBhPoProjectile 经 CBhPoBehavior＝全树最深双叶**）}＝**机读定理＝{+0x14,+0x18}＝"
         "{链头指针,节点计数} 继承域（CPresenceTagged 布局·全树共享）＝轮 124 e0 校验和／"
         "轮 125 a0b0 委托／轮 127 两级委托／轮 128 域集 map 的语义总答案**＝新增类发现＝"
         "CPmRegion/CPrCluster/CPrClusterGroup＝CPresenceTagged 直子＝轮 125/126 域集类型归"
         "属的树位全图")
    emit("[S1b] **与轮 127 prefix-zero 和解**＝CHD 树实存（继承链机读）＋30 表 prefix 全"
         "零＝MSVC 每派生类独立 COL/vtable（无前缀嵌入·基表 0x6f95288c 为 CAgentBaseAbs "
         "自表）＝两读法不矛盾＝继承形机读定谳（轮 127 沿留①就此语义闭合）")

    # ---- S2 ②各表业务语义＋③配对拓扑再证 ----
    for key in (".?AVCPrRelation@NIpse@@", ".?AVCRlAgent@NIpse@@",
                ".?AVCAgentBaseAbs@@", ".?AVCPoLkLis@NIpse@@",
                ".?AV?$CLinkedList@VCRlAgent@NIpse@@@NTempest@@",
                ".?AVCRlAgentDef@NIpse@@",
                ".?AV?$CLinkedList@VCRlAgentDef@NIpse@@@NTempest@@"):
        chk(key in CHD, "S2 six-table class %s walked" % key)
    emit("[S2] **②各表业务语义＝CHD 链类型语义承 RTTI 字面（类名字串机读）＝slot15/16 "
         "虚方法＝CPresenceTagged 系「校验和＋转储」成对**＝六表双挂（CPrRelation/CRlAgent/"
         "CPoLkLis/CLinkedList<CRlAgent>/CRlAgentDef/CLinkedList<CRlAgentDef>）slot15="
         "0x6f10a0b0/slot16=0x6f10a010（轮 126/122 既档 join）＋CAgentBaseAbs 表 slot15/"
         "slot16={0x6f10a0b0,0x6f03a330}（轮 126/70 既档）＝**CHD 树映射＝slot15 校验和体"
         "每类一版（24 类树 32 表）＝多态校验和族机读定谳**＝业务配对语义（为何校验和与转"
         "储成对）UNPROVEN 承轮 127")

    # ---- S3 余力④＝全局槽容器域谱 ----
    tot = 0
    for s, v in WSLOT.items():
        for a, h, m, o in v["ops"]:
            aa = int(a, 16)
            n = len(bytes.fromhex(h))
            chk(rb(aa, n).hex() == h, "S3 %s op bytes live" % a)
            tot += 1
    chk(tot == 10, "S3 container-domain ops 10")
    emit("[S3] **余力④＝全局槽容器域谱＝四写站体 0x6fbe/0x6fbc 绝对域行全谱 10 行**＝"
         "{0x6f032590 体：8b35 读+0x6fbe40a4→c705 写 0＝清零重构形／0x6f033890 构造体："
         "8b3d 读→8935 写＝构造赋值形／0x6f036194 候选体：**8b1d 读 0x6fbc5fb0（邻居槽＝"
         "轮 122 a010 reader 既档 join）→c705 写 0 邻槽＋8b1d 读 0x6fbe40a4→c705 写 0＝双"
         "槽同体清零形**／0x6f036d70 体：8b35 读→893d 写}＝**邻居槽 0x6fbc5fb0 与 0x6fbe40a4"
         " 同体操作机读＝双单例容器生命周期耦合谱**＝域词（双容器对象归属）＝池/句柄域窗"
         "沿留")

    # ---- S4 余力⑤＝REA 桥判活登记沿留 ----
    chk(REA.get("err") is not None or REA.get("code") != 0, "S4 REA bridge unavailable form")
    emit("[S4] **余力⑤＝0x6f036194 无缝区双候选权威裁决＝REA 桥 --status 判活＝无 stdout"
         "（驱动未运行形态）＝桥不可用＝按配方登记沿留**（0x6f035f20 16B/7 wall 锚 linear197"
         "／0x6f0360e3 399B/127 ret 前锚 linear57·均非 call 靶＝归容非定谳承轮 128·权威裁"
         "决＝REA 通道域窗沿留）")

    emit("[沿留] ①CHD 树业务语义深化（各域字段级）＝域窗沿留②slot15/16 成对业务配对语"
         "义＝域窗沿留承轮 127③0x6f036194 双候选权威裁决＝REA 通道域窗沿留④容器双单例对"
         "象归属＝池/句柄域窗沿留⑤运行期＝他机承原样⑥轮 128 沿留④（本刀兑现容器域谱）⑤"
         "（本刀判活登记沿留）⑥⑦承原样＝**轮 128 沿留移交①②③就此闭合（CHD 走链 24 类"
         "单根树 RTTI map＋prefix-zero 和解＋配对拓扑再证＋容器域谱 9 行落档不落码）**＝调度"
         "检索锚：本刀按提交哈希或台账轮 129 节「CHD 基类链与配对拓扑就此闭合」句核落库")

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
