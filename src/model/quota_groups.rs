// SPDX-License-Identifier: MPL-2.0

use super::{AppletWindows, ProviderId, UsageSnapshot, UsageWindow};
use crate::providers::antigravity::quota::FIVE_HOUR_WINDOW_SECONDS;
use crate::usage_display;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuotaGroupSelection<'a> {
    pub groups: Vec<&'a str>,
    pub selected: &'a str,
}

impl QuotaGroupSelection<'_> {
    #[must_use]
    pub fn contains(&self, group: &str) -> bool {
        self.groups.contains(&group)
    }
}

impl UsageSnapshot {
    #[must_use]
    pub fn quota_group_selection(
        &self,
        pinned_group: Option<&str>,
        now: DateTime<Utc>,
    ) -> Option<QuotaGroupSelection<'_>> {
        let groups = self.pinnable_groups();
        let selected = pinned_group
            .and_then(|pinned| groups.iter().copied().find(|group| *group == pinned))
            .or_else(|| self.busiest_group(&groups, now))?;
        Some(QuotaGroupSelection { groups, selected })
    }

    #[must_use]
    pub fn applet_windows(
        &self,
        pinned_group: Option<&str>,
        now: DateTime<Utc>,
    ) -> Option<AppletWindows<'_>> {
        if self.provider == ProviderId::Cursor {
            return self.windows.first().map(|primary| AppletWindows {
                primary,
                secondary: self.windows.get(2).or_else(|| self.windows.get(1)),
            });
        }
        if let Some(selection) = self.quota_group_selection(pinned_group, now) {
            return self.applet_windows_within_group(selection.selected);
        }
        self.windows.first().map(|primary| AppletWindows {
            primary,
            secondary: self.windows.get(1),
        })
    }

    fn pinnable_groups(&self) -> Vec<&str> {
        if self.provider == ProviderId::Cursor {
            return Vec::new();
        }
        let mut groups = Vec::new();
        for group in self
            .windows
            .iter()
            .filter_map(|window| window.group.as_deref())
        {
            if !group.is_empty() && !groups.contains(&group) {
                groups.push(group);
            }
        }
        if groups.len() < 2 {
            groups.clear();
        }
        groups
    }

    fn busiest_group<'a>(&self, groups: &[&'a str], now: DateTime<Utc>) -> Option<&'a str> {
        groups
            .iter()
            .copied()
            .enumerate()
            .max_by(|(index_a, group_a), (index_b, group_b)| {
                self.group_peak_displayed(group_a, now)
                    .total_cmp(&self.group_peak_displayed(group_b, now))
                    .then_with(|| index_b.cmp(index_a))
            })
            .map(|(_, group)| group)
    }

    fn group_peak_displayed(&self, group: &str, now: DateTime<Utc>) -> f32 {
        self.group_windows(group)
            .map(|window| usage_display::displayed_percent(window, now))
            .fold(0.0_f32, f32::max)
    }

    fn group_windows<'a, 'g>(
        &'a self,
        group: &'g str,
    ) -> impl Iterator<Item = &'a UsageWindow> + use<'a, 'g> {
        self.windows
            .iter()
            .filter(move |window| window.group.as_deref() == Some(group))
    }

    fn applet_windows_within_group(&self, group: &str) -> Option<AppletWindows<'_>> {
        let mut windows: Vec<&UsageWindow> = self.group_windows(group).collect();
        windows.sort_by_key(|window| window.window_seconds.unwrap_or(i64::MAX));
        let primary_index = windows
            .iter()
            .position(|window| window.window_seconds == Some(FIVE_HOUR_WINDOW_SECONDS))
            .unwrap_or(0);
        let primary = *windows.get(primary_index)?;
        let secondary = windows
            .iter()
            .enumerate()
            .rev()
            .find(|(index, _)| *index != primary_index)
            .map(|(_, window)| *window)
            .or_else(|| self.first_window_outside_group(group));
        Some(AppletWindows { primary, secondary })
    }

    fn first_window_outside_group(&self, group: &str) -> Option<&UsageWindow> {
        self.windows
            .iter()
            .find(|window| window.group.as_deref() != Some(group))
    }
}

#[cfg(test)]
mod tests;
