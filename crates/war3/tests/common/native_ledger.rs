//! 桥级台账取样（只读；分类口径同 `native_coverage_audit_e0211.rs::probe`）。
//!
//! 「拿某个当下未取证的 native 当拒面样板」不得把名写死——该名一旦入桥即红
//! （CaptainAtGoal→FirstOfGroup→DestroyTimer→UnitDamageTarget→GetAttacker／
//! ForceEnumAllies 连锁换样板；2026-12-03 GREEN-W 改现场取样）。本助手用
//! `NATIVE_TABLE × TickExecCore::try_call(名, 空参)` 现场分出当下
//! `TableUnsupported`（catch-all 兜底：`BodyNotTranscribed`「实现体未取证」／
//! `AiStubFn`「仅 AI 块注册」），供拒面样板动态取样。
//!
//! 五类口径（与审计面逐字同）：空参返回 Ok＝`ArmedOk`；具名臂在档、空参被臂内
//! null 门/域门结构化拒＝`ArmedReject`；措辞「不在注册表」＝`NotInTable`；
//! 「实现体未取证」/「仅 AI 块注册」＝`TableUnsupported`；空参发散＝`Panic`
//! （截获后宿主整体换新）。「有臂」只说明桥上存在具名分支，不代表该 native 的
//! 行为已与原版闭合。
//!
//! **全表清零时 [`pick_unsupported`] 返 `None`——调用方须 skip 并说明原因，
//! 不得假绿。**

#![allow(dead_code)]

use std::panic::{catch_unwind, AssertUnwindSafe};

use war3::jass::NATIVE_TABLE;
use war3::script_runtime::stream_vm::{NativeBridge, NativeUnsupported, Slot};
use war3::script_runtime::tick_exec::TickExecCore;

/// 桥级分类（序＝审计面打印序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    ArmedOk,
    ArmedReject,
    TableUnsupported,
    NotInTable,
    Panic,
}

/// 一个当下 `TableUnsupported` 名的取样结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnsupportedSample {
    pub name: &'static str,
    /// 空参探针读到的结构化拒锚（表内未转录体＝注册表 `fn_va`）。
    pub anchor: u32,
    /// 拒因措辞。
    pub what: &'static str,
}

/// 单名桥级探针原始结果：`Ok(Some)`＝空参过桥；`Ok(None)`＝发散（宿主已整体
/// 换新）；`Err`＝结构化拒（名／措辞／锚）。
fn probe(core: &mut TickExecCore, name: &str) -> Result<Option<Slot>, NativeUnsupported> {
    match catch_unwind(AssertUnwindSafe(|| core.try_call(name, &[]))) {
        Err(_) => {
            *core = TickExecCore::new();
            Ok(None)
        }
        Ok(Ok(slot)) => Ok(Some(slot)),
        Ok(Err(e)) => Err(e),
    }
}

/// 结构化拒措辞→分类（仅对结构化拒调用；过桥/发散由调用方另判）。
fn class_of(what: &str) -> Class {
    if what.contains("不在注册表") {
        Class::NotInTable
    } else if what.contains("实现体未取证") || what.contains("仅 AI 块注册") {
        Class::TableUnsupported
    } else {
        Class::ArmedReject
    }
}

/// 单名桥级分类。第二项＝拒因（仅结构化拒时有）。
pub fn classify(core: &mut TickExecCore, name: &str) -> (Class, Option<&'static str>) {
    match probe(core, name) {
        Ok(Some(_)) => (Class::ArmedOk, None),
        Ok(None) => (Class::Panic, None),
        Err(e) => (class_of(e.what), Some(e.what)),
    }
}

/// 当下全表 `TableUnsupported` 名集（`NATIVE_TABLE` 名字序）。每次新核现场分，
/// 不缓存——取样永远是「当下」。
pub fn table_unsupported() -> Vec<UnsupportedSample> {
    let mut core = TickExecCore::new();
    let mut out = Vec::new();
    for entry in NATIVE_TABLE.iter() {
        if let Some(sample) = sample_if_unsupported(&mut core, entry.name) {
            out.push(sample);
        }
    }
    out
}

/// 确定性取样：名字序首个 `TableUnsupported`（全表清零＝`None`）。
pub fn pick_unsupported() -> Option<UnsupportedSample> {
    let mut core = TickExecCore::new();
    NATIVE_TABLE
        .iter()
        .find_map(|entry| sample_if_unsupported(&mut core, entry.name))
}

/// 单名取样：当下 `TableUnsupported` 则带锚返回，否则 `None`。
fn sample_if_unsupported(core: &mut TickExecCore, name: &'static str) -> Option<UnsupportedSample> {
    match probe(core, name) {
        Err(e) if class_of(e.what) == Class::TableUnsupported => Some(UnsupportedSample {
            name,
            anchor: e.anchor,
            what: e.what,
        }),
        _ => None,
    }
}
