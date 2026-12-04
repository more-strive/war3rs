//! `EnumItemsInRect`／`GetEnumItem`／`GetFilterItem`（E-0309 增补五 事实四，I23）。
//!
//! 回调核 `0x6f1e98b0`（真字节 `Q4-CB-*` 5 组）：
//! 1. 精确类校验 `obj->vt[0x1c]() == 'item'`——物品表内条目天然满足，不再建模；
//! 2. **跳过已持有物品**（`[obj+0x8c/+0x90]` 解析非空）——只枚举地面物品；
//! 3. 压 Filter 槽 `0xe`（14）→ `filter != 0` 时其 `vt+0x78` 返 0 跳过动作，
//!    `filter == 0` 无条件通过；
//! 4. `code_ref != 0` 时压 Enum 槽 `0xd`（13）→ 执行 → 弹 `0xd`；
//! 5. 弹 `0xe`，恒返 1。
//!
//! `GetEnumItem@0x6f1e2170` / `GetFilterItem@0x6f1e2490` 读栈槽 `0xd`/`0xe`
//! （布局 `[reg + slot*0x10 + 0x94]`，空栈返 0），支持任意深度嵌套压弹。
//!
//! 空间枚举器 `0x6f02f3f0 → 0x6f042110` 的格网遍历顺序未证＝`U-I20`；本模块快照
//! 序由调用方给定（宿主按表序），过滤/压弹/排除已持有契约不受其影响。

use crate::world_runtime::item::ItemState;

/// `EnumItemsInRect` 枚举计划（桥侧无 VM 时记录快照，供运行器/测试驱动压弹栈执行）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemEnumPlan {
    pub rect: i32,
    pub filter: i32,
    pub action_entry: u32,
    pub snapshot: Vec<i32>,
}

/// 物品枚举栈上下文（Filter 槽 `0xe`／Enum 槽 `0xd`＋待执行计划队列）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemEnumContext {
    /// 槽 14 过滤栈（`GetFilterItem@0x6f1e2490`）。
    pub filter_stack: Vec<i32>,
    /// 槽 13 枚举栈（`GetEnumItem@0x6f1e2170`）。
    pub enum_stack: Vec<i32>,
    /// `EnumItemsInRect` 桥调用产出的待执行计划队列。
    pub enum_plans: Vec<ItemEnumPlan>,
}

impl ItemEnumContext {
    pub fn push_filter(&mut self, handle: i32) {
        self.filter_stack.push(handle);
    }

    pub fn pop_filter(&mut self) -> Option<i32> {
        self.filter_stack.pop()
    }

    #[inline]
    pub fn filter_item(&self) -> i32 {
        self.filter_stack.last().copied().unwrap_or(0)
    }

    pub fn push_enum(&mut self, handle: i32) {
        self.enum_stack.push(handle);
    }

    pub fn pop_enum(&mut self) -> Option<i32> {
        self.enum_stack.pop()
    }

    #[inline]
    pub fn enum_item(&self) -> i32 {
        self.enum_stack.last().copied().unwrap_or(0)
    }

    /// 闭环执行一次矩形枚举（严格压弹槽 `0xe` → 槽 `0xd` 顺序，支持任意嵌套）。
    ///
    /// `filter_present` 对应 `filter != 0`（假＝无条件通过）；`action_present`
    /// 对应 `code_ref != 0`（假＝不压 Enum 槽、不执行动作）。
    pub fn run_enum_in_rect<F, A>(
        &mut self,
        handles: impl IntoIterator<Item = i32>,
        filter_present: bool,
        action_present: bool,
        mut filter: F,
        mut action: A,
    ) where
        F: FnMut(&mut Self) -> bool,
        A: FnMut(&mut Self),
    {
        for h in handles {
            self.push_filter(h);
            let passed = !filter_present || filter(self);
            if passed {
                if action_present {
                    self.push_enum(h);
                    action(self);
                    self.pop_enum();
                }
            }
            self.pop_filter();
        }
    }
}

/// 收集矩形内**地面未持有**物品句柄（`0x6f02f3f0` 快照的产品面）。
///
/// 边界含端点（矩形四界直接拷贝）；顺序＝输入序，格网遍历序未证＝`U-I20`。
pub fn ground_items_in_rect<'a, I>(
    items: I,
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
) -> Vec<i32>
where
    I: IntoIterator<Item = (i32, &'a ItemState)>,
{
    items
        .into_iter()
        .filter(|(_, it)| !it.is_owned())
        .filter(|(_, it)| it.x >= min_x && it.x <= max_x && it.y >= min_y && it.y <= max_y)
        .map(|(h, _)| h)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ground(h: i32, x: f32, y: f32) -> (i32, ItemState) {
        (h, ItemState::new(0x6b_6e_67, x, y))
    }

    #[test]
    fn snapshot_skips_owned_and_outside() {
        let (h1, i1) = ground(1, 0.0, 0.0);
        let (h2, mut i2) = ground(2, 5.0, 5.0);
        i2.owner_8c = Some(0x9000); // 已持有 → 跳过
        let (h3, i3) = ground(3, 10.0, 10.0);
        let (h4, i4) = ground(4, 11.0, 0.0); // 出界
        let got = ground_items_in_rect(
            [(h1, &i1), (h2, &i2), (h3, &i3), (h4, &i4)],
            0.0,
            0.0,
            10.0,
            10.0,
        );
        assert_eq!(got, vec![1, 3], "跳过已持有与出界；含端点");
    }

    #[test]
    fn null_filter_passes_and_null_action_skips_enum_slot() {
        let mut ctx = ItemEnumContext::default();
        let mut seen = Vec::new();
        ctx.run_enum_in_rect(
            [1, 2],
            false,
            false,
            |_| false,
            |c| seen.push(c.enum_item()),
        );
        assert!(seen.is_empty(), "action_present=false 不执行");
        // filter 仍逐件压弹后复位。
        assert_eq!(ctx.filter_stack, Vec::<i32>::new());
        assert_eq!(ctx.enum_item(), 0);

        // null filter + action：全部执行，Enum 槽内读到当前件。
        let mut hits = Vec::new();
        ctx.run_enum_in_rect([7, 8], false, true, |_| false, |c| hits.push(c.enum_item()));
        assert_eq!(hits, vec![7, 8]);
        assert!(ctx.enum_stack.is_empty());
    }

    #[test]
    fn filter_can_read_filter_slot_and_veto() {
        let mut ctx = ItemEnumContext::default();
        let mut hits = Vec::new();
        ctx.run_enum_in_rect(
            [1, 2, 3],
            true,
            true,
            |c| c.filter_item() != 2,
            |c| hits.push(c.enum_item()),
        );
        assert_eq!(hits, vec![1, 3], "filter=2 被否决");
        assert_eq!(ctx.filter_item(), 0, "弹空返 0");
        assert_eq!(ctx.enum_item(), 0);
    }

    #[test]
    fn nested_enum_depth_two_restores_stacks() {
        let mut ctx = ItemEnumContext::default();
        let mut log = Vec::new();
        ctx.run_enum_in_rect(
            [10, 11],
            true,
            true,
            |_| true,
            |c| {
                let outer = c.enum_item();
                log.push(("outer", outer));
                // 嵌套期间栈顶换成内层件；弹后外层恢复。
                let outer_filter = c.filter_item();
                c.run_enum_in_rect(
                    [20],
                    true,
                    true,
                    |_ic| outer_filter == 10,
                    |ic| {
                        log.push(("inner", ic.enum_item()));
                    },
                );
                assert_eq!(c.filter_item(), outer_filter, "内层弹后恢复外层 Filter");
                assert_eq!(c.enum_item(), outer, "内层弹后恢复外层 Enum");
            },
        );
        assert_eq!(log, vec![("outer", 10), ("inner", 20), ("outer", 11)]);
        assert!(ctx.enum_stack.is_empty() && ctx.filter_stack.is_empty());
    }
}
