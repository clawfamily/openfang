# Dashboard Operations Guide

## Audience
Operations staff and on-call responders.

## Objective
Standardize daily operations so teams can detect issues early, maintain SLA quality, and reduce escalation noise.

## Daily Operations Runbook
### 1) Morning Health Sweep (5–10 min)
- Check connectivity and high-level health.
- Confirm active agents and queue behavior.
- Identify overnight anomalies from logs.

### 2) Queue and Approvals Pass
- Review pending approvals by priority.
- Escalate blocked approvals beyond SLA threshold.

### 3) Workflow Execution Verification
- Confirm scheduled jobs executed as expected.
- Check for retries, stalls, or repeated failures.

### 4) Midday Drift Check
- Validate no sudden latency or error spikes.
- Verify channel stability for customer-facing flows.

### 5) End-of-Day Summary
- Record key incidents/actions.
- Note unresolved risks for next shift.

## Screen-Level Operator Guide
### Overview
- Use for quick pulse and immediate red flags.

### Analytics
- Use for trend and performance review.

### Logs
- Use for diagnosis, RCA clues, and timeline reconstruction.

### Runtime
- Use for execution behavior verification.

### Settings
- Use only during controlled change windows.

## Escalation Rules
- **L1**: isolated issue, clear workaround.
- **L2**: repeated workflow degradation.
- **L3**: broad outage/security-sensitive anomaly.

## Weekly Review Checklist
- Top recurring failures and corrective actions.
- Approval bottleneck analysis.
- SLA attainment vs target.
- Candidate optimizations for next week.

## Related
- [30 SRE and Runbooks](30-sre-and-runbooks.md)
- [32 Observability and KPIs](32-observability-and-kpis.md)
