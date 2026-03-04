# Security and Governance

## Audience
Security, compliance, platform admins, and enterprise governance owners.

## Security Goals
1. Protect credentials and sensitive data paths.
2. Ensure integrity of actions and execution history.
3. Maintain service availability under normal and degraded conditions.
4. Enforce least privilege for users, agents, and integrations.

## Governance Goals
- Make AI operations reviewable and controllable.
- Define who can approve what, and when.
- Keep change velocity without uncontrolled risk.

## Role Model (Example)
- **End User**: submit requests, view outcomes.
- **Operator**: manage runtime health, incident triage.
- **Admin**: policy, provider/channel configuration, access controls.
- **Security Reviewer**: control validation and periodic audit.

## Minimum Control Baseline
- API key management policy.
- Secret rotation schedule.
- Approval policies for sensitive operations.
- Incident severity and escalation matrix.
- Audit retention policy.

## Approval Design Guidance
Use approvals for:
- External customer-impacting actions.
- Financial/transactional actions.
- Data export or destructive actions.
- Workflow changes in production windows.

## Governance Cadence
- Daily: monitor exceptions and critical approvals.
- Weekly: review incidents and repeated failure patterns.
- Monthly: policy drift check.
- Quarterly: control effectiveness review.

## Common Governance Anti-Patterns
- Granting broad permissions “temporarily” without expiry.
- Shipping workflow changes without rollback playbook.
- Measuring activity volume but not quality and risk.

## Compliance Readiness Questions
- Can you show who approved sensitive actions?
- Can you trace operational changes to owners and dates?
- Can you produce evidence for incident response quality?

## Related
- [24 Enterprise Operating Model](24-enterprise-operating-model.md)
- [42 Templates and SOP Library](42-templates-and-sop-library.md)
- [34 Maturity Model](34-maturity-model.md)
