# Troubleshooting Atlas

## Audience
Operators, support engineers, implementation teams.

## Objective
Provide symptom-driven diagnosis pathways so issues are resolved faster and with fewer escalations.

## Symptom-Based Entry Points
### 1) No Agent Response
- Verify connectivity and authentication.
- Verify agent state and session context.
- Check recent errors in logs.

### 2) Slow Response
- Check provider latency.
- Check queue depth and concurrent load.
- Validate workflow complexity and context volume.

### 3) Repeated Workflow Failures
- Identify failing step pattern.
- Validate retry configuration.
- Inspect recent configuration changes.

### 4) Missing Channel Messages
- Validate connector token/permissions.
- Check routing rules and message filters.
- Confirm delivery status and fallback paths.

### 5) Authorization Errors
- Validate role and permission mapping.
- Check expired/rotated credentials.
- Confirm policy changes in recent window.

## Diagnostic Ladder
1. Scope impact.
2. Reproduce or isolate.
3. Validate dependencies.
4. Apply lowest-risk mitigation.
5. Verify outcome and monitor recurrence.

## Decision Rules
- If issue recurs >3 times/week, classify as systemic and open improvement item.
- If customer-facing impact exceeds SLA, escalate severity.

## Related
- [11 Dashboard Operations Guide](11-dashboard-operations-guide.md)
- [30 SRE and Runbooks](30-sre-and-runbooks.md)
