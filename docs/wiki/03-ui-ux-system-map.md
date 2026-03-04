# UI/UX System Map

## Audience
End users, operators, UX reviewers, and enablement teams.

## Why This Matters
Adoption success depends on reducing user friction while preserving operational clarity. This page maps the dashboard’s information architecture and practical usage patterns.

## Main Navigation Domains
- Chat
- Monitor (Overview, Analytics, Logs)
- Agents/Sessions/Approvals
- Workflows/Scheduler
- Channels/Skills/Hands
- Runtime/Settings/Wizard

## UX Operating Principles
1. **Progressive onboarding**: wizard + checklists for first-run confidence.
2. **Visibility-first operations**: clear health/status cues for operators.
3. **Guardrail-first actions**: approvals for high-impact actions.
4. **Low-friction controls**: shortcuts, theme modes, focused views.

## Journey A: First-Time User
1. Enter dashboard.
2. Complete setup wizard.
3. Create first agent from template.
4. Send first message and confirm response quality.
5. Save a short “first value” report.

### Common Drop-off Points
- Provider key setup confusion.
- Unclear template choice.
- Lack of confidence in interpreting results.

### UX Countermeasures
- Clear prerequisites checklist.
- Opinionated defaults for first agent.
- Inline examples and “what good looks like” snippets.

## Journey B: Daily Operator Routine
1. Open Overview for current system pulse.
2. Inspect logs for anomalies.
3. Process approval queue.
4. Validate workflow schedule execution.
5. Record notable deviations.

## Journey C: Admin Change Window
1. Review change request.
2. Apply changes in controlled window.
3. Monitor immediate impact metrics.
4. Roll back if thresholds degrade.

## UX Quality Rubric
- Clarity of status language.
- Recovery guidance in error states.
- Consistency of action labels.
- Time-to-complete for key tasks.

## Related
- [11 Dashboard Operations Guide](11-dashboard-operations-guide.md)
- [31 Troubleshooting Atlas](31-troubleshooting-atlas.md)
- [23 Change Management Kit](23-change-management-kit.md)
