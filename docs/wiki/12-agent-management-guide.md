# Agent Management Guide

## Audience
Operators, admins, and solution designers.

## Management Objective
Ensure each agent has a clear business purpose, bounded capability scope, and measurable operational performance.

## Agent Lifecycle Standard
1. Define objective and owner.
2. Select or create template.
3. Configure profile and controls.
4. Validate in controlled test scenarios.
5. Promote to production.
6. Continuously review and optimize.
7. Retire or consolidate when value declines.

## Naming Convention
Recommended format:
`{domain}_{purpose}_{schedule}_{region}_{tier}`

Examples:
- `support_triage_hourly_apac_l1`
- `sales_leadscore_daily_us_l2`

## Capability Boundary Checklist
- Does the agent truly need this tool access?
- What could go wrong if output is wrong?
- Is approval required before external action?
- Is rollback path documented?

## Quality Assurance for Agent Updates
- Regression scenario tests.
- Prompt stability checks.
- Monitoring threshold validation.
- Human sign-off for sensitive use cases.

## Retirement Triggers
- Low utilization over defined period.
- Repeated low-quality outcomes.
- Replaced by higher-value consolidated flow.

## Related
- [13 Workflows and Scheduler Guide](13-workflows-and-scheduler-guide.md)
- [23 Change Management Kit](23-change-management-kit.md)
