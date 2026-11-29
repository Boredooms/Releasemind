//! Release state machine T1-T13 (docs/08-release-management/release-state-machine.md).
use crate::authz::Permission;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReleaseStatus {
    Draft,
    Analyzing,
    Ready,
    Running,
    AwaitingApproval,
    Paused,
    RollingBack,
    RolledBack,
    Completed,
    Cancelled,
    Failed,
}

impl ReleaseStatus {
    pub const ALL: [ReleaseStatus; 11] = [
        Self::Draft,
        Self::Analyzing,
        Self::Ready,
        Self::Running,
        Self::AwaitingApproval,
        Self::Paused,
        Self::RollingBack,
        Self::RolledBack,
        Self::Completed,
        Self::Cancelled,
        Self::Failed,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Analyzing => "analyzing",
            Self::Ready => "ready",
            Self::Running => "running",
            Self::AwaitingApproval => "awaiting_approval",
            Self::Paused => "paused",
            Self::RollingBack => "rolling_back",
            Self::RolledBack => "rolled_back",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
            Self::Failed => "failed",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.as_str() == s)
    }

    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::RolledBack | Self::Completed | Self::Cancelled | Self::Failed
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Command {
    Analyze,
    AnalysisComplete,
    AnalysisDegraded,
    Start,
    StageEligibleApprovalRequired,
    ApprovalGranted,
    ApprovalRejected,
    GuardrailBlock,
    DriftDetected,
    ProviderFailure,
    OperatorPause,
    Resume,
    RollbackAuthorized,
    RollbackVerified,
    RollbackFailed,
    TerminalStageVerified,
    StageFailed,
    ApprovalNoApproverTimeout,
    Cancel,
}

impl Command {
    pub const ALL: [Command; 19] = [
        Self::Analyze,
        Self::AnalysisComplete,
        Self::AnalysisDegraded,
        Self::Start,
        Self::StageEligibleApprovalRequired,
        Self::ApprovalGranted,
        Self::ApprovalRejected,
        Self::GuardrailBlock,
        Self::DriftDetected,
        Self::ProviderFailure,
        Self::OperatorPause,
        Self::Resume,
        Self::RollbackAuthorized,
        Self::RollbackVerified,
        Self::RollbackFailed,
        Self::TerminalStageVerified,
        Self::StageFailed,
        Self::ApprovalNoApproverTimeout,
        Self::Cancel,
    ];
}

/// Who may issue the command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Required {
    /// Only services (orchestrator, telemetry engine, maintenance worker).
    System,
    Permission(Permission),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    /// `T1`..`T13`, or `NoOp` bookkeeping for idempotent repeats.
    pub id: &'static str,
    pub from: ReleaseStatus,
    pub to: ReleaseStatus,
    pub required: Required,
    pub audit_action: &'static str,
    pub outbox_event: &'static str,
    /// True when the command was already satisfied (second start): no write, no audit, no outbox.
    pub no_op: bool,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("release.invalid_transition: {command:?} not allowed from {from:?}")]
pub struct TransitionError {
    pub from: ReleaseStatus,
    pub command: Command,
}

fn out(
    id: &'static str,
    from: ReleaseStatus,
    to: ReleaseStatus,
    required: Required,
    audit_action: &'static str,
    outbox_event: &'static str,
) -> Result<Outcome, TransitionError> {
    Ok(Outcome {
        id,
        from,
        to,
        required,
        audit_action,
        outbox_event,
        no_op: false,
    })
}

/// Table-driven transition function. Pure: callers persist status, audit and outbox atomically.
pub fn transition(from: ReleaseStatus, cmd: Command) -> Result<Outcome, TransitionError> {
    use Command as C;
    use Permission as P;
    use ReleaseStatus as S;
    use Required::{Permission as Perm, System};

    match (from, cmd) {
        (S::Draft, C::Analyze) => out(
            "T1",
            from,
            S::Analyzing,
            Perm(P::ReleaseCreate),
            "release.analyzed",
            "release.analysis.requested",
        ),
        (S::Analyzing, C::AnalysisComplete | C::AnalysisDegraded) => out(
            "T2",
            from,
            S::Ready,
            System,
            "release.analysis.completed",
            "release.analysis.completed",
        ),
        (S::Ready, C::Start) => out(
            "T3",
            from,
            S::Running,
            Perm(P::ReleaseStart),
            "release.started",
            "rollout.stage.authorized",
        ),
        (S::Running, C::Start) => Ok(Outcome {
            id: "NoOp",
            from,
            to: from,
            required: Perm(P::ReleaseStart),
            audit_action: "",
            outbox_event: "",
            no_op: true,
        }),
        (S::Running, C::StageEligibleApprovalRequired) => out(
            "T4",
            from,
            S::AwaitingApproval,
            System,
            "approval.requested",
            "approval.requested",
        ),
        (S::AwaitingApproval, C::ApprovalGranted) => out(
            "T5",
            from,
            S::Running,
            Perm(P::ApprovalDecide),
            "approval.approved",
            "approval.decided",
        ),
        (S::AwaitingApproval, C::ApprovalRejected) => out(
            "T6",
            from,
            S::Running,
            Perm(P::ApprovalDecide),
            "approval.rejected",
            "approval.decided",
        ),
        (S::Running, C::GuardrailBlock | C::DriftDetected | C::ProviderFailure) => out(
            "T7",
            from,
            S::Paused,
            System,
            "release.paused",
            "rollout.paused",
        ),
        (S::Running | S::AwaitingApproval, C::OperatorPause) => out(
            "T7",
            from,
            S::Paused,
            Perm(P::ReleasePause),
            "release.paused",
            "rollout.paused",
        ),
        (S::Paused, C::Resume) => out(
            "T8",
            from,
            S::Running,
            Perm(P::ReleaseResume),
            "release.resumed",
            "rollout.resumed",
        ),
        (S::Running | S::Paused | S::AwaitingApproval, C::RollbackAuthorized) => out(
            "T9",
            from,
            S::RollingBack,
            Perm(P::ReleaseRollback),
            "release.rollback_started",
            "release.rollback.requested",
        ),
        (S::RollingBack, C::RollbackVerified) => out(
            "T10",
            from,
            S::RolledBack,
            System,
            "release.rolled_back",
            "release.rolled_back",
        ),
        (S::RollingBack, C::RollbackFailed) => out(
            "T11",
            from,
            S::Failed,
            System,
            "release.failed",
            "release.failed",
        ),
        (S::Running, C::TerminalStageVerified) => out(
            "T12",
            from,
            S::Completed,
            System,
            "release.completed",
            "release.completed",
        ),
        (S::Running, C::StageFailed) | (S::AwaitingApproval, C::ApprovalNoApproverTimeout) => out(
            "T7f",
            from,
            S::Failed,
            System,
            "release.failed",
            "release.failed",
        ),
        (S::Draft | S::Ready, C::Cancel) => out(
            "T13",
            from,
            S::Cancelled,
            Perm(P::ReleaseCreate),
            "release.cancelled",
            "release.cancelled",
        ),
        _ => Err(TransitionError { from, command: cmd }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use Command as C;
    use ReleaseStatus as S;

    fn ok(from: S, cmd: C) -> Outcome {
        transition(from, cmd).unwrap()
    }

    #[test]
    fn t1_to_t13_happy_paths() {
        assert_eq!(ok(S::Draft, C::Analyze).id, "T1");
        assert_eq!(ok(S::Analyzing, C::AnalysisComplete).to, S::Ready);
        assert_eq!(ok(S::Analyzing, C::AnalysisDegraded).to, S::Ready);
        assert_eq!(ok(S::Ready, C::Start).to, S::Running);
        assert_eq!(
            ok(S::Running, C::StageEligibleApprovalRequired).to,
            S::AwaitingApproval
        );
        assert_eq!(ok(S::AwaitingApproval, C::ApprovalGranted).to, S::Running);
        assert_eq!(ok(S::AwaitingApproval, C::ApprovalRejected).to, S::Running);
        assert_eq!(ok(S::Running, C::GuardrailBlock).to, S::Paused);
        assert_eq!(ok(S::Running, C::DriftDetected).to, S::Paused);
        assert_eq!(ok(S::Running, C::OperatorPause).to, S::Paused);
        assert_eq!(ok(S::AwaitingApproval, C::OperatorPause).to, S::Paused);
        assert_eq!(ok(S::Paused, C::Resume).to, S::Running);
        assert_eq!(ok(S::Paused, C::RollbackAuthorized).to, S::RollingBack);
        assert_eq!(ok(S::Running, C::RollbackAuthorized).to, S::RollingBack);
        assert_eq!(ok(S::RollingBack, C::RollbackVerified).to, S::RolledBack);
        assert_eq!(ok(S::RollingBack, C::RollbackFailed).to, S::Failed);
        assert_eq!(ok(S::Running, C::TerminalStageVerified).to, S::Completed);
        assert_eq!(ok(S::Running, C::StageFailed).to, S::Failed);
        assert_eq!(
            ok(S::AwaitingApproval, C::ApprovalNoApproverTimeout).to,
            S::Failed
        );
        assert_eq!(ok(S::Draft, C::Cancel).id, "T13");
        assert_eq!(ok(S::Ready, C::Cancel).to, S::Cancelled);
    }

    #[test]
    fn illegal_transitions_from_spec_are_rejected() {
        // advance while paused
        assert!(transition(S::Paused, C::StageEligibleApprovalRequired).is_err());
        assert!(transition(S::Paused, C::TerminalStageVerified).is_err());
        // start while draft
        assert!(transition(S::Draft, C::Start).is_err());
        // complete without running
        assert!(transition(S::Paused, C::TerminalStageVerified).is_err());
        assert!(transition(S::Ready, C::TerminalStageVerified).is_err());
        // rollback while completed
        assert!(transition(S::Completed, C::RollbackAuthorized).is_err());
        // cancelling a running release is not allowed
        assert!(transition(S::Running, C::Cancel).is_err());
    }

    #[test]
    fn second_start_is_noop() {
        let o = ok(S::Running, C::Start);
        assert!(o.no_op);
        assert_eq!(o.to, S::Running);
    }

    #[test]
    fn pausing_never_leaves_pause_via_system_command() {
        for c in Command::ALL {
            if let Ok(o) = transition(S::Paused, c) {
                assert!(
                    matches!(c, C::Resume | C::RollbackAuthorized),
                    "{c:?} -> {:?}",
                    o.to
                );
            }
        }
    }

    #[test]
    fn terminal_states_have_no_exit() {
        for s in ReleaseStatus::ALL.into_iter().filter(|s| s.is_terminal()) {
            for c in Command::ALL {
                assert!(transition(s, c).is_err(), "{s:?} accepted {c:?}");
            }
        }
    }

    #[test]
    fn status_strings_match_database_check_constraint() {
        for s in ReleaseStatus::ALL {
            assert_eq!(ReleaseStatus::parse(s.as_str()), Some(s));
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(10_000))]
        #[test]
        fn random_sequences_never_reach_invalid_state(cmds in proptest::collection::vec(0usize..Command::ALL.len(), 0..40)) {
            let mut s = S::Draft;
            let mut was_terminal = false;
            for i in cmds {
                if let Ok(o) = transition(s, Command::ALL[i]) {
                    prop_assert_eq!(o.from, s);
                    prop_assert!(!was_terminal, "left terminal state");
                    prop_assert!(!(o.no_op && o.to != o.from));
                    s = o.to;
                }
                was_terminal = s.is_terminal();
            }
            prop_assert!(ReleaseStatus::ALL.contains(&s));
        }
    }
}
