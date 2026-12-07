// SPDX-License-Identifier: MPL-2.0

use crate::model::ProviderId;
use crate::shared_state::{RefreshRequestReason, SharedControlState};

#[derive(Default)]
pub(in crate::app) struct SharedRefreshEvaluationLog {
    user_request_count: usize,
    account_action_request_count: usize,
    provider_selected_request_count: usize,
    requesters: Vec<String>,
    outcomes: Vec<String>,
}

impl SharedRefreshEvaluationLog {
    pub(in crate::app) fn from_requests(shared_control: &SharedControlState) -> Self {
        let mut summary = Self::default();
        for request in &shared_control.requests {
            if !summary.requesters.contains(&request.requesting_process_id) {
                summary
                    .requesters
                    .push(request.requesting_process_id.clone());
            }
            match request.reason {
                RefreshRequestReason::User => summary.user_request_count += 1,
                RefreshRequestReason::AccountAction => summary.account_action_request_count += 1,
                RefreshRequestReason::ProviderSelected => {
                    summary.provider_selected_request_count += 1;
                }
            }
        }
        summary
    }

    pub(super) fn record_outcome(&mut self, provider: ProviderId, outcome: &str) {
        self.outcomes
            .push(format!("{}:{outcome}", provider.label()));
    }

    pub(super) fn request_reasons(&self) -> String {
        let counts = [
            ("user", self.user_request_count),
            ("account_action", self.account_action_request_count),
            ("provider_selected", self.provider_selected_request_count),
        ];
        let reasons = counts
            .into_iter()
            .filter(|(_, count)| *count > 0)
            .map(|(reason, count)| format!("{reason}:{count}"))
            .collect::<Vec<_>>();
        join_or_none(&reasons)
    }

    pub(in crate::app) fn requesters(&self) -> String {
        join_or_none(&self.requesters)
    }

    pub(super) fn outcomes(&self) -> String {
        join_or_none(&self.outcomes)
    }
}

fn join_or_none(values: &[String]) -> String {
    if values.is_empty() {
        "none".to_string()
    } else {
        values.join(",")
    }
}
