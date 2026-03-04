# OpenFang Knowledge Wiki (VI) — Cẩm nang triển khai, onboarding, training và làm chủ hệ thống

> Tài liệu này dành cho **end user**, **đội vận hành nội bộ**, **đối tác triển khai**, và **PM/Tech Lead** cần đưa OpenFang vào vận hành thực tế.
> 
> Mục tiêu: giúp bạn nắm được bức tranh tổng thể sản phẩm, hiểu sâu luồng UI/UX, có lộ trình triển khai cho khách hàng và bộ khung đào tạo để team sử dụng thành thạo.

---

## 1) OpenFang là gì (góc nhìn thực chiến)

OpenFang là một **Agent Operating System** (hệ điều hành cho agent), không chỉ là chatbot. Khác biệt cốt lõi:

- Có **kernel + runtime + memory + API + UI** đầy đủ.
- Có thể chạy agent theo lịch/trigger, không phụ thuộc hoàn toàn vào thao tác chat thủ công.
- Có dashboard web để vận hành và theo dõi (chat, analytics, logs, runtime, settings, wizard).
- Có hệ sinh thái tích hợp provider/model, channel adapter, workflow, và lớp bảo mật nhiều tầng.

Khi tư vấn cho khách hàng, hãy định vị OpenFang như một **nền tảng vận hành lực lượng AI worker** thay vì một “chat app AI”.

---

## 2) Bản đồ thành phần sản phẩm (để hiểu toàn bộ dự án)

### 2.1 Các khối chính

1. **CLI (`crates/openfang-cli`)**
   - Dùng để init/start/quản trị nhanh từ terminal.
   - Có TUI cho nhiều màn hình vận hành.

2. **API Server + Web UI (`crates/openfang-api`)**
   - Cung cấp route REST/WS.
   - Phục vụ dashboard tĩnh (HTML/CSS/JS, Alpine.js).

3. **Runtime (`crates/openfang-runtime`)**
   - Driver LLM, tool runner, policy, audit, sandbox, retry, hook, v.v.

4. **Memory (`crates/openfang-memory`)**
   - Session/history/usage/knowledge.
   - Nền tảng cho tính liên tục ngữ cảnh.

5. **Migrate (`crates/openfang-migrate`)**
   - Hỗ trợ luồng di trú từ nền tảng khác.

6. **SDK (`sdk/python`, `sdk/javascript`)**
   - Tích hợp OpenFang vào app ngoài.

### 2.2 Góc nhìn dành cho stakeholder không kỹ thuật

- **Business owner**: quan tâm KPI, automation coverage, risk control.
- **Operation lead**: quan tâm uptime, queue, log, audit, approval flow.
- **Engineer/Admin**: quan tâm config, bảo mật, provider failover, monitoring.

Phân vai ngay từ đầu giúp onboarding nhanh hơn và giảm “đổ trách nhiệm” khi sự cố.

---

## 3) Bản đồ UI/UX dashboard (trọng tâm yêu cầu)

Dashboard dùng hash-router và tổ chức theo mô-đun điều hướng rõ ràng:

- Nhóm **Chat**: Chat với agent.
- Nhóm **Monitor**: Overview, Analytics, Logs.
- Nhóm **Agents/Automation/Platform**: Sessions, Approvals, Comms, Workflows, Scheduler, Channels, Skills, Hands, Runtime, Settings, Wizard.

### 3.1 Nguyên tắc UX cốt lõi hiện tại

1. **Progressive onboarding**
   - Có setup checklist và Setup Wizard nhiều bước.
   - Nếu thiếu API key/agent, UI chủ động gợi ý hành động kế tiếp.

2. **Operational visibility-first**
   - Ưu tiên hiển thị trạng thái kết nối, sức khỏe, số agent, kênh WS/HTTP.
   - Có auto-refresh và retry cho các trang theo dõi.

3. **Guardrail-first UX**
   - Prompt yêu cầu API key khi instance có auth.
   - Các thao tác nhạy cảm đi qua flow có kiểm soát/approval.

4. **Giảm ma sát thao tác**
   - Keyboard shortcut (ví dụ Ctrl/Cmd+K, Ctrl/Cmd+N, Ctrl/Cmd+Shift+F).
   - Theme mode (light/system/dark), focus mode, sidebar collapse cho người dùng power-user.

### 3.2 Đánh giá UX theo hành trình người dùng

#### Hành trình A: Người mới (first-run)

- Vào dashboard → thấy wizard/checklist → cấu hình provider → tạo agent mẫu → thử chat → tùy chọn nối channel.
- Ưu điểm: giảm “blank page anxiety”, có gợi ý cụ thể theo bước.
- Khuyến nghị triển khai: luôn bắt đầu bằng 1 use-case nhỏ có đo KPI (ví dụ auto support summary).

#### Hành trình B: Vận hành hàng ngày

- Mở Overview/Analytics/Logs để kiểm tra sức khỏe.
- Xử lý approval/channels/workflow theo ca trực.
- Ưu điểm: điều hướng tách rành monitoring và execution.
- Khuyến nghị: định nghĩa runbook theo từng trang để tránh thao tác tùy hứng.

#### Hành trình C: Quản trị & mở rộng

- Runtime + Settings + Skills + Workflows.
- Mục tiêu: mở rộng automation mà vẫn giữ kiểm soát bảo mật/chất lượng.
- Khuyến nghị: áp dụng quy trình “thử nghiệm sandbox → pilot team → rollout từng phòng ban”.

---

## 4) Playbook triển khai cho khách hàng (từ PoC đến Production)

## 4.1 Giai đoạn 0 — Discovery (1–2 tuần)

Checklist:

- Xác định 3–5 quy trình lặp lại tốn thời gian (candidate cho agent hóa).
- Chuẩn hóa KPI đầu ra (thời gian xử lý, SLA, lỗi, tỷ lệ hoàn thành).
- Chọn nhóm pilot (5–20 user) có đầu mối nghiệp vụ rõ.

Deliverable:

- Business case canvas.
- Danh mục risk & compliance.
- Danh sách integration ưu tiên (kênh chat, API nội bộ, CRM/helpdesk).

## 4.2 Giai đoạn 1 — PoC (2–4 tuần)

Mục tiêu:

- Chạy 1–2 workflow trọng điểm với agent mẫu.
- Có dashboard quan sát được toàn bộ vòng đời.

Thiết lập khuyến nghị:

- 1 môi trường riêng (không trộn production data thật ở tuần đầu).
- Bật logging/analytics đầy đủ.
- Chỉ định owner cho từng module: Agents, Channels, Runtime, Security.

Exit criteria:

- KPI cải thiện tối thiểu theo mục tiêu đề ra (ví dụ giảm 30% thời gian xử lý tác vụ).
- Không có sự cố bảo mật cấp nghiêm trọng.
- Team vận hành xử lý được 80% tình huống thông thường không cần dev core can thiệp.

## 4.3 Giai đoạn 2 — Pilot Production (4–8 tuần)

- Mở rộng thêm user và workflow theo domain.
- Thiết lập chuẩn phê duyệt (approval policy), quy tắc escalation.
- Chuẩn hóa dashboard review theo ngày/tuần/tháng.

Nên làm:

- Đóng gói template agent theo từng bộ phận (Sales/Support/Research/Ops).
- Viết SOP “khi fail thì làm gì” cho từng loại lỗi phổ biến.

## 4.4 Giai đoạn 3 — Scale (liên tục)

- Triển khai đa team/đa khu vực/đa channel.
- Áp dụng governance:
  - phân quyền theo vai trò,
  - audit định kỳ,
  - review prompt/tooling hàng sprint.
- Đo ROI theo quý: tiết kiệm giờ công, giảm lỗi, tăng throughput.

---

## 5) Onboarding blueprint (30/60/90 ngày)

### 5.1 30 ngày đầu — Foundation

- Nắm kiến trúc và dashboard navigation.
- Thực hành wizard + tạo 3 agent cơ bản.
- Thiết lập channel test + workflow đơn giản.
- Học cách đọc logs, analytics, approvals.

Kết quả mong đợi: user tự chạy được end-to-end một use-case đơn giản.

### 5.2 60 ngày — Reliability

- Tối ưu prompt/profile/tool access theo role.
- Thiết lập lịch chạy + cảnh báo + chuẩn phản ứng sự cố.
- Đánh giá chi phí model/provider và tinh chỉnh.

Kết quả mong đợi: hệ thống ổn định, có runbook trực ca.

### 5.3 90 ngày — Mastery

- Chuẩn hóa thư viện workflow/template nội bộ.
- Huấn luyện đội “champion” cho từng phòng ban.
- Định kỳ cải tiến theo dữ liệu usage/logs/quality.

Kết quả mong đợi: tổ chức có năng lực tự mở rộng OpenFang mà không phụ thuộc cá nhân.

---

## 6) Training framework chi tiết (đào tạo làm chủ OpenFang)

### 6.1 Theo vai trò

1. **End User**
   - Dùng chat hiệu quả.
   - Hiểu khi nào cần approval/escalation.
   - Đọc kết quả agent, phản hồi chất lượng.

2. **Operator**
   - Quản lý phiên, workflow, scheduler, channel.
   - Giám sát analytics/logs, xử lý lỗi thường gặp.
   - Tuân thủ runbook và SLA.

3. **Admin/Tech Lead**
   - Quản trị cấu hình provider, runtime policy, security baseline.
   - Thiết kế chuẩn naming/segmentation cho agent.
   - Quản trị release/rollback.

### 6.2 Theo cấp độ năng lực

- **L1 (Cơ bản)**: biết chạy, biết theo dõi.
- **L2 (Vận hành)**: biết xử lý lỗi/rollback.
- **L3 (Tối ưu)**: biết cải tiến chất lượng + chi phí + tốc độ.

### 6.3 Giáo án mẫu 5 buổi

1. Buổi 1: Tổng quan kiến trúc + định vị nghiệp vụ.
2. Buổi 2: Dashboard hands-on (wizard, agents, chat).
3. Buổi 3: Workflows/channels/scheduler thực chiến.
4. Buổi 4: Monitoring, logs, troubleshooting.
5. Buổi 5: Governance, security, bài thi vận hành mô phỏng.

---

## 7) SOP vận hành hàng ngày (mẫu áp dụng ngay)

### 7.1 Daily startup checklist

- Kiểm tra kết nối dashboard và trạng thái agent.
- Kiểm tra cảnh báo mới trong logs.
- Kiểm tra queue approvals còn tồn.
- Kiểm tra workflow/scheduler chạy đúng khung giờ.

### 7.2 Incident handling (khung 15–30 phút đầu)

1. Xác định phạm vi ảnh hưởng (1 agent hay toàn hệ thống).
2. Kiểm tra logs/runtime/settings thay đổi gần nhất.
3. Nếu liên quan provider/model: chuyển model fallback.
4. Nếu liên quan workflow: tạm dừng trigger gây lỗi.
5. Ghi nhận RCA sơ bộ và cập nhật tình trạng cho stakeholder.

### 7.3 Weekly governance review

- Top lỗi lặp lại và hành động khắc phục.
- Hiệu quả workflow theo KPI.
- Chi phí model/provider theo business value.
- Rà soát policy/approval để cân bằng tốc độ vs an toàn.

---

## 8) Tư vấn kiến trúc triển khai theo quy mô khách hàng

### 8.1 SME (nhỏ-vừa)

- Ưu tiên 1 instance tập trung.
- 3–10 agent lõi theo use-case rõ.
- Trọng tâm: time-to-value nhanh, vận hành đơn giản.

### 8.2 Mid-market

- Tách môi trường Dev/UAT/Prod.
- Có owner theo domain nghiệp vụ.
- Triển khai chuẩn dashboard review + change management.

### 8.3 Enterprise

- Phân lớp governance theo BU/region.
- Tách policy nghiêm cho use-case nhạy cảm.
- Gắn OpenFang vào chuỗi ITSM/SOC/compliance hiện hữu.

---

## 9) Khuyến nghị nâng cao UI/UX khi triển khai thực tế

Dù UI hiện tại đã có hướng đi rõ, khi rollout diện rộng bạn nên bổ sung quy trình sử dụng:

1. **Thiết kế dashboard theo vai trò**
   - End user: chỉ cần Chat + Sessions + Approvals.
   - Operator: cần thêm Overview + Analytics + Logs + Runtime.

2. **Chuẩn hóa naming convention**
   - Tên agent, workflow, kênh phải phản ánh phòng ban/mục tiêu/SLA.
   - Ví dụ: `sales_lead_daily_apac`, `support_triage_l1`.

3. **Giảm cognitive load bằng template**
   - Không để user tạo agent từ số 0 quá nhiều.
   - Dùng template có guardrails sẵn.

4. **Review UX theo dữ liệu thật**
   - Theo dõi điểm rơi lỗi thao tác (wizard step drop-off, approval delay).
   - Tinh chỉnh đào tạo thay vì chỉ tinh chỉnh phần mềm.

---

## 10) Khung đánh giá trưởng thành vận hành OpenFang

Chấm theo 5 trục (thang 1–5):

1. **Adoption**: tần suất dùng và độ phủ use-case.
2. **Reliability**: tỉ lệ lỗi, MTTR, chất lượng phản hồi.
3. **Governance**: chuẩn phân quyền, audit, change control.
4. **Optimization**: tối ưu cost/latency/quality.
5. **Enablement**: năng lực tự đào tạo và tự mở rộng của tổ chức.

Mục tiêu thực tế sau 1–2 quý: đạt trung bình >=3.5/5 ở cả 5 trục.

---

## 11) Tài nguyên học sâu theo chủ đề

Khi đào sâu, nên đọc theo thứ tự:

1. `docs/getting-started.md` — bắt đầu chạy nhanh.
2. `docs/configuration.md` — cấu hình đầy đủ.
3. `docs/architecture.md` — hiểu nội tạng hệ thống.
4. `docs/workflows.md` — dàn dựng quy trình tự động.
5. `docs/channel-adapters.md` + `docs/providers.md` — tích hợp đầu vào/đầu ra.
6. `docs/security.md` + `docs/production-checklist.md` — vận hành an toàn.
7. `docs/troubleshooting.md` — xử lý sự cố.

---

## 12) Kết luận

Nếu triển khai đúng cách, OpenFang không chỉ là “thêm một công cụ AI”, mà là hạ tầng để tổ chức chuyển từ xử lý thủ công sang **vận hành bán tự động/tự động có kiểm soát**.

Để thành công:

- Bắt đầu nhỏ nhưng đo lường chặt.
- Chuẩn hóa onboarding + training theo vai trò.
- Giữ governance đi cùng tốc độ mở rộng.
- Dùng dữ liệu vận hành (analytics/logs/approvals) làm nguồn cải tiến liên tục.

---

## Phụ lục A — Checklist triển khai nhanh cho partner/integrator

- [ ] Chốt use-case ưu tiên và KPI định lượng.
- [ ] Cài đặt môi trường + provider key + khởi tạo hệ thống.
- [ ] Chạy setup wizard, tạo agent đầu tiên.
- [ ] Kích hoạt workflow/scheduler mẫu.
- [ ] Nối 1 channel giao tiếp chính.
- [ ] Thiết lập runbook và quy trình escalation.
- [ ] Đào tạo 3 nhóm: user / operator / admin.
- [ ] Review KPI tuần 1 và tối ưu.

## Phụ lục B — Mẫu KPI dashboard cho ban điều hành

- Productivity gain (% thời gian tiết kiệm).
- SLA compliance (% đúng hạn).
- First-pass quality (% kết quả đạt chuẩn ngay lần đầu).
- Incident rate (sự cố/tuần).
- Approval turnaround (thời gian xử lý phê duyệt).
- Cost per successful task (chi phí/tác vụ hoàn thành).
