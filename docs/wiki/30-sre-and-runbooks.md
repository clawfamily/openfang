# SRE and Runbooks

## Audience
SREs, operators, incident commanders.

## Objective
Provide practical incident playbooks that reduce MTTR and improve consistency of response.

## Runbook Catalog
1. Dashboard/API unavailable.
2. Agent response failures spike.
3. Workflow scheduler backlog or stall.
4. Channel adapter outage.
5. Provider latency/degradation.

## Standard Runbook Structure
- Trigger condition.
- Severity classification.
- Immediate containment actions (0-15 min).
- Diagnostic checks (15-45 min).
- Mitigation and rollback actions.
- Recovery validation checklist.
- Post-incident tasks and ownership.

## Incident Severity Model (Example)
- **SEV1**: broad outage, critical customer impact.
- **SEV2**: major degradation, partial impact.
- **SEV3**: isolated issue with workaround.
- **SEV4**: minor/observational issue.

## Core Operational Metrics
- MTTR.
- Time-to-detection.
- Recurrence rate.
- Error budget burn.

## Postmortem Minimum Standard
- Timeline accuracy.
- Root cause quality.
- Corrective and preventive actions.
- Owners and due dates.

## Drill Recommendations
- Monthly tabletop simulation.
- Quarterly live incident drill.
- Annual cross-team resilience exercise.

## Related
- [31 Troubleshooting Atlas](31-troubleshooting-atlas.md)
- [42 Templates and SOP Library](42-templates-and-sop-library.md)
