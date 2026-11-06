//! Aamk hero attribute bonus ladder data and lookup.

use super::{AbilityData, MAX_ABILITY_LEVELS};

/// Per-level cumulative Aamk attributes: agility, intelligence, strength.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HeroStatLadder {
    pub cumulative: Vec<(Option<i32>, Option<i32>, Option<i32>)>,
}

/// Cumulative Aamk attribute bonus for one learned level.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeroAttributeBonus {
    pub agility: i32,
    pub intelligence: i32,
    pub strength: i32,
}

impl AbilityData {
    /// Returns the cumulative Aamk bonus for a valid level. Missing interior
    /// entries are interpolated between neighboring values; trailing gaps use
    /// the last known value.
    pub fn hero_attribute_bonus(&self, level: u32) -> Option<HeroAttributeBonus> {
        let ladder = self.hero_stats.as_deref()?;
        if level == 0 || level > u32::from(self.levels) {
            return None;
        }
        let resolve = |col: usize| -> Option<i32> {
            let get = |t: &(Option<i32>, Option<i32>, Option<i32>)| match col {
                0 => t.0,
                1 => t.1,
                _ => t.2,
            };
            let i = level as usize - 1;
            if let Some(v) = ladder.cumulative.get(i).and_then(get) {
                return Some(v);
            }
            let len = ladder.cumulative.len();
            let prev = (0..i.min(len))
                .rev()
                .find(|&j| get(&ladder.cumulative[j]).is_some());
            let next = (i + 1..len).find(|&j| get(&ladder.cumulative[j]).is_some());
            match (prev, next) {
                (Some(p), Some(n)) => {
                    let (pv, nv) = (get(&ladder.cumulative[p])?, get(&ladder.cumulative[n])?);
                    Some(pv + (nv - pv) * (i - p) as i32 / (n - p) as i32)
                }
                (Some(p), None) => get(&ladder.cumulative[p]),
                (None, _) => None,
            }
        };
        let bonus = HeroAttributeBonus {
            agility: resolve(0).unwrap_or(0),
            intelligence: resolve(1).unwrap_or(0),
            strength: resolve(2).unwrap_or(0),
        };
        (bonus.agility != 0 || bonus.intelligence != 0 || bonus.strength != 0).then_some(bonus)
    }
}

pub(super) fn from_data_columns(
    levels: u8,
    data_a: &[Option<f32>; MAX_ABILITY_LEVELS],
    data_b: &[Option<f32>; MAX_ABILITY_LEVELS],
    data_c: &[Option<f32>; MAX_ABILITY_LEVELS],
) -> HeroStatLadder {
    let n = usize::from(levels).min(MAX_ABILITY_LEVELS);
    HeroStatLadder {
        cumulative: (0..n)
            .map(|i| {
                (
                    data_a[i].map(|v| v as i32),
                    data_b[i].map(|v| v as i32),
                    data_c[i].map(|v| v as i32),
                )
            })
            .collect(),
    }
}

pub(super) fn set_value(ladder: &mut HeroStatLadder, field: [u8; 4], level: i32, value: i32) {
    if level < 1 {
        return;
    }
    let idx = level as usize - 1;
    if ladder.cumulative.len() <= idx {
        ladder.cumulative.resize(idx + 1, (None, None, None));
    }
    let slot = &mut ladder.cumulative[idx];
    match &field {
        b"Iagi" => slot.0 = Some(value),
        b"Iint" => slot.1 = Some(value),
        b"Istr" => slot.2 = Some(value),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_interpolates_holes_and_gates_level_domain() {
        let ability = AbilityData {
            levels: 4,
            hero_stats: Some(Box::new(HeroStatLadder {
                cumulative: vec![
                    (Some(2), Some(0), Some(1)),
                    (Some(4), Some(0), Some(2)),
                    (None, None, None),
                    (Some(8), Some(0), Some(4)),
                ],
            })),
            ..Default::default()
        };
        assert_eq!(ability.hero_attribute_bonus(0), None);
        assert_eq!(
            ability.hero_attribute_bonus(2),
            Some(HeroAttributeBonus {
                agility: 4,
                intelligence: 0,
                strength: 2
            })
        );
        assert_eq!(
            ability.hero_attribute_bonus(3),
            Some(HeroAttributeBonus {
                agility: 6,
                intelligence: 0,
                strength: 3
            })
        );
        assert_eq!(
            ability.hero_attribute_bonus(4),
            Some(HeroAttributeBonus {
                agility: 8,
                intelligence: 0,
                strength: 4
            })
        );
        assert_eq!(ability.hero_attribute_bonus(5), None);
    }

    #[test]
    fn w3a_value_extends_beyond_slk_slots() {
        let mut ladder = HeroStatLadder::default();
        set_value(&mut ladder, *b"Iagi", 5, 10);
        set_value(&mut ladder, *b"Istr", 5, 10);
        assert_eq!(ladder.cumulative.len(), 5);
        assert_eq!(ladder.cumulative[4], (Some(10), None, Some(10)));
    }
}
