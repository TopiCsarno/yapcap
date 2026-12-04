// SPDX-License-Identifier: MPL-2.0

mod evaluation;

pub(super) use self::evaluation::SharedRefreshEvaluationLog;
use super::refresh::{
    eligible_refresh_account_ids, includes_flagged_account, provider_refresh_due,
    reconcile_host_active_accounts, refresh_provider_task_for_process,
};
use super::{AppModel, Message};
use crate::model::{AccountSelectionStatus, AppState, ProviderId};
use crate::runtime;
use crate::shared_state::{ProviderRefreshRequest, RefreshRequestReason, SharedControlState};
use chrono::{DateTime, Utc};
use cosmic::app::Task;

#[derive(Clone)]
pub(super) struct ProviderRefreshBatch {
    pub(super) provider: ProviderId,
    pub(super) token: u64,
    pub(super) started_at: DateTime<Utc>,
    pub(super) pending_account_ids: Vec<String>,
    pub(super) request: Option<ProviderRefreshRequest>,
}

enum SharedRequestOutcome {
    Scheduled(Task<Message>),
    Consumed(&'static str),
    Pending(&'static str),
}

impl AppModel {
    pub(super) fn automatic_refresh_task(&mut self) -> Task<Message> {
        if self.refresh_owner.is_none() {
            return Task::none();
        }
        reconcile_host_active_accounts(&self.config, &mut self.state);
        let stale_providers = runtime::resolve_stale_refreshes(&mut self.state);
        let mut tasks = stale_providers
            .iter()
            .copied()
            .map(|provider| self.terminate_refresh_batch(provider))
            .filter(|task| task.units() > 0)
            .collect::<Vec<_>>();
        if !stale_providers.is_empty() {
            self.persist_runtime_if_owner("stale_refresh_resolved");
        }
        let due_providers = ProviderId::ALL
            .into_iter()
            .filter(|provider| provider_refresh_due(&self.config, &self.state, *provider))
            .collect::<Vec<_>>();
        tasks.extend(
            due_providers
                .into_iter()
                .map(|provider| self.schedule_provider_refresh(provider, false, None))
                .filter(|task| task.units() > 0),
        );
        if tasks.is_empty() {
            Task::none()
        } else {
            self.persist_runtime_if_owner("automatic_refresh_started");
            Task::batch(tasks)
        }
    }

    pub(super) fn handle_shared_control_update(
        &mut self,
        shared_control: SharedControlState,
    ) -> Task<Message> {
        if shared_control.generation <= self.shared_control.generation {
            return Task::none();
        }
        tracing::info!(
            process_id = %self.process_info.id,
            owner_status = self.owner_status(),
            generation = shared_control.generation,
            request_count = shared_control.requests.len(),
            "shared control observed"
        );
        self.shared_control = shared_control;
        self.apply_requested_reauthentications();
        self.schedule_shared_control_refreshes()
    }

    fn apply_requested_reauthentications(&mut self) {
        if self.refresh_owner.is_none() {
            return;
        }
        let mut applied = false;
        for request in &self.shared_control.requests {
            for account_id in &request.reauthenticated_account_ids {
                runtime::mark_account_reauthenticated(
                    &mut self.state,
                    request.provider,
                    account_id,
                );
                applied = true;
            }
        }
        if applied {
            self.persist_runtime_if_owner("shared_reauthentication_applied");
        }
    }

    pub(super) fn schedule_shared_control_refreshes(&mut self) -> Task<Message> {
        if self.refresh_owner.is_none() || self.shared_control.requests.is_empty() {
            return Task::none();
        }
        let requests = self.shared_control.requests.clone();
        let mut evaluation = SharedRefreshEvaluationLog::from_requests(&self.shared_control);
        let mut tasks = Vec::new();
        let mut consumed_requests = Vec::new();
        let mut pending_count = 0;
        for request in requests {
            let provider = request.provider;
            match self.evaluate_shared_request(&request) {
                SharedRequestOutcome::Scheduled(task) => {
                    evaluation.record_outcome(provider, "scheduled");
                    tasks.push(task);
                }
                SharedRequestOutcome::Consumed(reason) => {
                    evaluation.record_outcome(provider, reason);
                    consumed_requests.push(request);
                }
                SharedRequestOutcome::Pending(reason) => {
                    evaluation.record_outcome(provider, reason);
                    pending_count += 1;
                }
            }
        }
        tracing::info!(
            process_id = %self.process_info.id,
            owner_status = self.owner_status(),
            generation = self.shared_control.generation,
            request_count = self.shared_control.requests.len(),
            scheduled_provider_count = tasks.len(),
            consumed_provider_count = consumed_requests.len(),
            pending_provider_count = pending_count,
            request_reasons = %evaluation.request_reasons(),
            requesters = %evaluation.requesters(),
            outcomes = %evaluation.outcomes(),
            "owner evaluated shared refresh requests"
        );
        for request in consumed_requests {
            self.consume_shared_refresh_request_if_matches(Some(&request));
        }
        if tasks.is_empty() {
            Task::none()
        } else {
            self.persist_runtime_if_owner("shared_refresh_started");
            Task::batch(tasks)
        }
    }

    fn evaluate_shared_request(
        &mut self,
        request: &ProviderRefreshRequest,
    ) -> SharedRequestOutcome {
        let provider = request.provider;
        if !self
            .state
            .provider(provider)
            .is_some_and(|entry| entry.enabled)
        {
            return SharedRequestOutcome::Consumed("disabled");
        }
        if self.has_refresh_batch(provider) {
            return SharedRequestOutcome::Pending("already_refreshing");
        }
        let force = matches!(
            request.reason,
            RefreshRequestReason::User | RefreshRequestReason::AccountAction
        );
        let task = self.schedule_provider_refresh(provider, force, Some(request.clone()));
        if task.units() > 0 {
            return SharedRequestOutcome::Scheduled(task);
        }
        let adoption_pending = self.config.selected_account_ids(provider).is_empty()
            && !eligible_refresh_account_ids(&self.config, provider, &self.state, force).is_empty();
        if adoption_pending {
            SharedRequestOutcome::Pending("selection_pending")
        } else {
            SharedRequestOutcome::Consumed("nothing_to_refresh")
        }
    }

    pub(super) fn schedule_provider_refresh(
        &mut self,
        provider: ProviderId,
        force: bool,
        request: Option<ProviderRefreshRequest>,
    ) -> Task<Message> {
        let Some(entry) = self.state.provider(provider) else {
            return Task::none();
        };
        if !entry.enabled || entry.is_refreshing || self.has_refresh_batch(provider) {
            return Task::none();
        }
        let Some(account_ids) = self.refreshable_account_ids(provider, force) else {
            return Task::none();
        };
        let token = self.next_refresh_batch_token;
        let task = refresh_provider_task_for_process(
            &self.config,
            &self.state,
            provider,
            Some(self.refresh_task_process()),
            token,
            account_ids.clone(),
        );
        if task.units() == 0 {
            return Task::none();
        }
        let Some(started_at) = self.state.begin_provider_refresh(provider) else {
            return Task::none();
        };
        self.next_refresh_batch_token = token.wrapping_add(1).max(1);
        self.refresh_batches.push(ProviderRefreshBatch {
            provider,
            token,
            started_at,
            pending_account_ids: account_ids,
            request,
        });
        task
    }

    fn refreshable_account_ids(
        &mut self,
        provider: ProviderId,
        force: bool,
    ) -> Option<Vec<String>> {
        let mut account_ids =
            eligible_refresh_account_ids(&self.config, provider, &self.state, force);
        if account_ids.is_empty() {
            return None;
        }
        if self.config.selected_account_ids(provider).is_empty() {
            let selected_id = account_ids[0].clone();
            if !self.write_config(|config| {
                let selected = config.selected_account_ids_mut(provider);
                if selected.is_empty() {
                    selected.push(selected_id);
                }
            }) {
                return None;
            }
            runtime::reconcile_provider(&self.config, &self.detection, &mut self.state, provider);
            account_ids = eligible_refresh_account_ids(&self.config, provider, &self.state, force);
            if account_ids.is_empty() {
                return None;
            }
        }
        let selection_ready = self
            .state
            .provider(provider)
            .is_some_and(|entry| entry.account_status == AccountSelectionStatus::Ready);
        (selection_ready || includes_flagged_account(&self.config, provider, &account_ids))
            .then_some(account_ids)
    }

    fn has_refresh_batch(&self, provider: ProviderId) -> bool {
        self.refresh_batches
            .iter()
            .any(|batch| batch.provider == provider)
    }

    pub(super) fn terminate_refresh_batch(&mut self, provider: ProviderId) -> Task<Message> {
        let Some(batch_index) = self
            .refresh_batches
            .iter()
            .position(|batch| batch.provider == provider)
        else {
            return Task::none();
        };
        let batch = self.refresh_batches.remove(batch_index);
        self.state.finish_provider_refresh(provider);
        self.consume_shared_refresh_request_if_matches(batch.request.as_ref());
        self.schedule_shared_control_refreshes()
    }

    pub(super) fn consume_shared_refresh_request_if_matches(
        &mut self,
        request: Option<&ProviderRefreshRequest>,
    ) {
        let Some(request) = request else {
            return;
        };
        if self
            .shared_control
            .requests
            .iter()
            .any(|current| current == request)
        {
            self.consume_shared_refresh_request(request.provider);
        }
    }

    pub(super) fn restore_refresh_batch_markers(&self, state: &mut AppState) {
        if self.refresh_owner.is_none() {
            return;
        }
        for batch in &self.refresh_batches {
            if let Some(provider) = state.provider_mut(batch.provider) {
                provider.is_refreshing = true;
                provider.refresh_started_at = Some(batch.started_at);
            }
        }
    }
}
