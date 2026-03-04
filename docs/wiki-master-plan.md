# OpenFang Master Wiki Plan (English)

## Purpose
This master plan defines a production-grade documentation program to create a **complete OpenFang knowledge system** for:
- End users
- Operators
- Admin/platform teams
- Implementation partners
- Enterprise leadership stakeholders

The goal is not only documentation completeness, but **operational effectiveness**: faster onboarding, fewer incidents, better governance, measurable ROI.

---

## 1) Documentation Strategy

## Principles
1. **Task-first, role-first**: every page answers “what should I do now?”
2. **Evidence-driven operations**: include KPI formulas, checks, acceptance criteria.
3. **Governance by design**: approvals, access boundaries, escalation embedded.
4. **Scale-ready structure**: works for SMB and enterprise operating models.
5. **Cross-linked learning paths**: beginner to mastery without dead ends.

## Required Quality for Every Page
- Audience and prerequisites.
- Step-by-step procedure.
- Success checks.
- Failure modes and fixes.
- Escalation guidance.
- Links to adjacent runbooks.

---

## 2) Proposed File Structure (Final)

## A. Foundation (Product Understanding)
1. `docs/wiki/00-overview.md`
2. `docs/wiki/01-architecture-deep-dive.md`
3. `docs/wiki/02-security-and-governance.md`
4. `docs/wiki/03-ui-ux-system-map.md`

## B. User Operations (Daily Execution)
5. `docs/wiki/10-end-user-quickstart.md`
6. `docs/wiki/11-dashboard-operations-guide.md`
7. `docs/wiki/12-agent-management-guide.md`
8. `docs/wiki/13-workflows-and-scheduler-guide.md`
9. `docs/wiki/14-channels-and-comms-guide.md`
10. `docs/wiki/15-skills-and-hands-guide.md`

## C. Delivery & Adoption (Customer Implementation)
11. `docs/wiki/20-implementation-playbook.md`
12. `docs/wiki/21-onboarding-framework-30-60-90.md`
13. `docs/wiki/22-training-curriculum.md`
14. `docs/wiki/23-change-management-kit.md`
15. `docs/wiki/24-enterprise-operating-model.md`

## D. Reliability & Optimization (Mastery)
16. `docs/wiki/30-sre-and-runbooks.md`
17. `docs/wiki/31-troubleshooting-atlas.md`
18. `docs/wiki/32-observability-and-kpis.md`
19. `docs/wiki/33-cost-and-performance-optimization.md`
20. `docs/wiki/34-maturity-model.md`

## E. Reference
21. `docs/wiki/40-glossary.md`
22. `docs/wiki/41-role-based-cheatsheets.md`
23. `docs/wiki/42-templates-and-sop-library.md`
24. `docs/wiki/43-faq.md`
25. `docs/wiki/README.md`

---

## 3) Delivery Scope and Workload

## Full Program Scope
- 25 Markdown files.
- Multi-role operational playbooks.
- End-to-end implementation guidance (Discovery → Scale).
- SRE runbooks + troubleshooting trees.
- KPI and maturity governance model.

## Estimated Workload
### Phase 1 — Deep Discovery & Content Mapping (2–3 days)
- Source synthesis from current docs + key code surfaces.
- Persona-to-task mapping.
- Terminology baseline and style rules.

### Phase 2 — Core Authoring (7–10 days)
- Foundation and operations corpus.
- Customer implementation and onboarding guides.
- Initial cross-link graph.

### Phase 3 — Reliability + Governance Hardening (3–5 days)
- Incident runbooks.
- KPI model and optimization guides.
- Enterprise operating model and maturity framework.

### Phase 4 — QA and Editorial Hardening (2–3 days)
- Consistency checks.
- Link validation.
- Acceptance criteria verification.

## Total Effort
- **14–21 working days** for a high-depth production-grade wiki.
- **6–8 days MVP** if limited to onboarding + operations + implementation playbook.

---

## 4) Milestone Plan

## Milestone A (Week 1)
- Foundation + user operations published.
- Core onboarding path validated.

## Milestone B (Week 2)
- Delivery/adoption corpus published.
- Training and change assets ready.

## Milestone C (Week 3)
- Reliability/optimization/reference finalized.
- QA pass and governance sign-off package.

---

## 5) Acceptance Criteria

A release is considered complete when:
1. Every role has a complete learning path.
2. Every critical journey has an operational checklist.
3. Incident handling can be executed from docs alone.
4. KPI definitions are unambiguous and owner-assigned.
5. Governance and escalation are explicitly documented.
6. All pages are cross-linked through `docs/wiki/README.md`.

---

## 6) Maintenance Model

## Update Cadence
- Monthly: doc freshness review.
- Quarterly: major structural improvements.
- Per release: impacted pages updated before release close.

## Ownership
- Documentation owner.
- Domain owners per section.
- Operations reviewer.
- Security/governance reviewer.

## Change Control
- All material edits through PR.
- Changelog note for major guidance changes.
- Sunset policy for outdated pages.
