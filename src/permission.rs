//! Permission decision contract — public, closed reason-code vocabulary (v1).
//!
//! This module defines **only the shape** of a permission request and its decision.
//! It does not decide anything, does not read policy files and does not know how
//! the private permission pipeline reaches a verdict. The judgment algorithm lives
//! in the private `permission` crate; this module is the part an integrator can
//! compile against and audit.
//!
//! # Why reason codes are a closed enum
//!
//! Developers need to know, *before* wiring a call, which inputs are admitted and
//! why a call was refused. A free-form string would push that burden back onto
//! every client and turn any wording change into a silent breaking change. v1
//! therefore locks a small, closed set of [`ReasonCode`] values. Adding a new code
//! is a contract change and **must bump the contract version** (see
//! [`CONTRACT_VERSION`] and the "Stability note" below).
//!
//! # Stability note
//!
//! `ReasonCode` is intentionally **closed** (no `#[non_exhaustive]` in v1): clients
//! may exhaustively match it, and adding a variant is a breaking change. That is the
//! point — the vocabulary is small enough to freeze, and every addition is an
//! explicit, versioned event rather than a silent drift.
//!
//! # Relationship to the private pipeline
//!
//! The private side maps its internal verdict/stage/reason record onto this public
//! contract before returning to a client. `action` is the three-way state;
//! `reason_code` is the auditable transition condition; `message` is a human-readable
//! explanation for developers. The algorithm that chooses between them is private.

use serde::{Deserialize, Serialize};

/// Version of this public permission contract.
///
/// v1 locks the [`ReasonCode`] vocabulary. Any new reason code requires bumping
/// this value and is a breaking change for exhaustively matching clients.
pub const CONTRACT_VERSION: u32 = 1;

/// Risk level attached to a request, as seen by the public contract.
///
/// The private pipeline may refine this with more context, but the level carried
/// on the wire is one of these three values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    /// Low-risk, read-only style operation.
    Low,
    /// Medium-risk operation that may write within the authorized workspace.
    Medium,
    /// High-risk operation (delete, command execution, external fetch, ...).
    High,
}

impl RiskLevel {
    /// Stable wire name, useful for logging and contract tests.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

/// Three-way verdict of the permission decision state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// The operation may proceed.
    Allow,
    /// The operation needs explicit human confirmation before proceeding.
    Confirm,
    /// The operation is refused.
    Deny,
}

impl Action {
    /// Stable wire name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Confirm => "confirm",
            Self::Deny => "deny",
        }
    }
}

/// Closed, version-locked set of decision reason codes.
///
/// Each variant has a public wire name (the `denied_*` / `confirm_*` strings used
/// in docs and telemetry) and a stable public meaning. The mapping from a private
/// pipeline record to one of these codes is done on the private side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReasonCode {
    /// `allowed` — the request passed and the action is `Allow`.
    #[serde(rename = "allowed")]
    Allowed,
    /// `denied_missing_scope` — the request lacks a required permission scope.
    #[serde(rename = "denied_missing_scope")]
    MissingScope,
    /// `confirm_required_high_risk` — the request is high risk and needs confirmation.
    #[serde(rename = "confirm_required_high_risk")]
    HighRiskRequiresConfirm,
    /// `denied_by_policy` — an explicit policy rule refused the request.
    #[serde(rename = "denied_by_policy")]
    PolicyDenied,
    /// `denied_unknown_tool` — the tool name is not in the authoritative tool list.
    #[serde(rename = "denied_unknown_tool")]
    UnknownTool,
}

impl ReasonCode {
    /// Stable wire name used in docs, telemetry and reason-code mappings.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Allowed => "allowed",
            Self::MissingScope => "denied_missing_scope",
            Self::HighRiskRequiresConfirm => "confirm_required_high_risk",
            Self::PolicyDenied => "denied_by_policy",
            Self::UnknownTool => "denied_unknown_tool",
        }
    }

    /// The verdict state this reason code belongs to.
    ///
    /// This is a pure, public mapping: it states which state a reason leads to,
    /// not how the private pipeline decides it.
    pub fn action(self) -> Action {
        match self {
            Self::Allowed => Action::Allow,
            Self::MissingScope | Self::PolicyDenied | Self::UnknownTool => Action::Deny,
            Self::HighRiskRequiresConfirm => Action::Confirm,
        }
    }

    /// A short, developer-facing explanation of the code (no private details).
    pub fn default_message(self) -> &'static str {
        match self {
            Self::Allowed => "Request admitted by the permission contract.",
            Self::MissingScope => "A required permission scope is missing from this request.",
            Self::HighRiskRequiresConfirm => {
                "This operation is high risk and requires explicit human confirmation."
            }
            Self::PolicyDenied => "An explicit policy rule refused this operation.",
            Self::UnknownTool => "The tool name is not present in the authoritative tool catalog.",
        }
    }
}

/// Public input contract: what is submitted to the private decision pipeline.
///
/// `args` is **pass-through only**: this crate neither parses nor interprets it.
/// The private pipeline owns argument validation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRequest {
    /// Name of the tool being requested (must match the authoritative tool catalog).
    pub tool_name: String,
    /// Opaque arguments, forwarded verbatim. Parsing is a private concern.
    pub args: serde_json::Value,
    /// Risk level declared for this request.
    pub risk_level: RiskLevel,
}

impl PermissionRequest {
    /// Construct a request from its three public fields.
    pub fn new(
        tool_name: impl Into<String>,
        args: serde_json::Value,
        risk_level: RiskLevel,
    ) -> Self {
        Self {
            tool_name: tool_name.into(),
            args,
            risk_level,
        }
    }
}

/// Public output contract: the structured decision returned to a client.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionDecision {
    /// The three-way verdict.
    pub action: Action,
    /// Closed reason code explaining the verdict.
    pub reason_code: ReasonCode,
    /// Developer-facing, human-readable explanation.
    pub message: String,
}

impl PermissionDecision {
    /// Build a decision whose `message` is the reason code's default explanation.
    pub fn from_reason(code: ReasonCode) -> Self {
        Self {
            action: code.action(),
            reason_code: code,
            message: code.default_message().to_string(),
        }
    }

    /// Build a decision with a custom developer-facing message.
    pub fn with_message(code: ReasonCode, message: impl Into<String>) -> Self {
        Self {
            action: code.action(),
            reason_code: code,
            message: message.into(),
        }
    }

    /// Convenience: an `Allow` decision with the canonical reason code.
    pub fn allow() -> Self {
        Self::from_reason(ReasonCode::Allowed)
    }
}

/// A reason-code → verdict consistency check that clients can run without the
/// private pipeline. Always true for a decision built through [`PermissionDecision`];
/// useful when deserializing an untrusted decision.
impl PermissionDecision {
    /// Returns `true` when `action` agrees with `reason_code`'s public mapping.
    pub fn is_consistent(&self) -> bool {
        self.action == self.reason_code.action()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reason_codes_are_closed_and_map_to_the_right_action() {
        let all = [
            ReasonCode::Allowed,
            ReasonCode::MissingScope,
            ReasonCode::HighRiskRequiresConfirm,
            ReasonCode::PolicyDenied,
            ReasonCode::UnknownTool,
        ];
        assert_eq!(all.len(), 5);
        assert_eq!(ReasonCode::Allowed.action(), Action::Allow);
        assert_eq!(
            ReasonCode::HighRiskRequiresConfirm.action(),
            Action::Confirm
        );
        for code in [
            ReasonCode::MissingScope,
            ReasonCode::PolicyDenied,
            ReasonCode::UnknownTool,
        ] {
            assert_eq!(code.action(), Action::Deny);
        }
    }

    #[test]
    fn wire_names_are_stable() {
        assert_eq!(ReasonCode::MissingScope.as_str(), "denied_missing_scope");
        assert_eq!(
            ReasonCode::HighRiskRequiresConfirm.as_str(),
            "confirm_required_high_risk"
        );
        assert_eq!(ReasonCode::PolicyDenied.as_str(), "denied_by_policy");
        assert_eq!(ReasonCode::UnknownTool.as_str(), "denied_unknown_tool");
        assert_eq!(ReasonCode::Allowed.as_str(), "allowed");
        assert_eq!(Action::Allow.as_str(), "allow");
        assert_eq!(RiskLevel::High.as_str(), "high");
    }

    #[test]
    fn serde_round_trip_uses_snake_case_reason_codes() {
        let decision = PermissionDecision::from_reason(ReasonCode::HighRiskRequiresConfirm);
        let value = serde_json::to_value(&decision).expect("serialize");
        assert_eq!(value["reasonCode"], "confirm_required_high_risk");
        assert_eq!(value["action"], "confirm");
        let restored: PermissionDecision = serde_json::from_value(value).expect("deserialize");
        assert_eq!(restored, decision);
    }

    #[test]
    fn request_args_are_passed_through_verbatim() {
        let args = json!({"path": "src/main.rs", "nested": {"k": [1, 2, 3]}});
        let request = PermissionRequest::new("read_file", args.clone(), RiskLevel::Low);
        assert_eq!(request.args, args);
        assert_eq!(request.tool_name, "read_file");
        assert_eq!(request.risk_level, RiskLevel::Low);
    }

    #[test]
    fn decisions_are_self_consistent() {
        for code in [
            ReasonCode::Allowed,
            ReasonCode::MissingScope,
            ReasonCode::HighRiskRequiresConfirm,
            ReasonCode::PolicyDenied,
            ReasonCode::UnknownTool,
        ] {
            assert!(PermissionDecision::from_reason(code).is_consistent());
        }
        let mut tampered = PermissionDecision::allow();
        tampered.action = Action::Deny;
        assert!(!tampered.is_consistent());
    }

    #[test]
    fn contract_version_is_pinned() {
        assert_eq!(CONTRACT_VERSION, 1);
    }
}
