# FlashSale — đối chiếu bằng chứng 28/11/2026

HEAD được kiểm tra là `4f6bd50b659dba7e88c70be96cb5d67fe8ce3f72`. Các báo cáo Maven lịch sử chưa lưu Git SHA hoặc fingerprint của toàn bộ source đầu vào. SHA hiện tại chỉ xác định mốc rà soát.

| Mục | Bằng chứng quan sát được | Trạng thái |
|---|---|---|
| k6 payment | Ba raw log ghi p95 384,19 / 564,69 / 599,17 ms, 0 phản hồi 401 và 100% request failed trong cả ba lượt. Ma trận portfolio local ghi mốc nền `f91deba` với thay đổi local và image ID riêng. | `NOT_CONFIRMED_THRESHOLD`. Không đưa số latency, throughput hoặc claim đạt ngưỡng lên CV. |
| Flyway V3 | Surefire báo 2/2 đạt. Log Flyway ghi migration V3 trên schema rỗng và schema baseline 1. Test legacy chỉ tạo bảng `payment_records` tối giản, không seed giao dịch hoặc tạo bảng outbox. V3 bỏ qua thay index khi bảng outbox vắng mặt. | Đã chạy trên working tree lịch sử. Chưa có xác nhận nâng cấp legacy có dữ liệu và outbox, hoặc kết quả gắn với commit chứa V3. |
| RabbitMQ | Surefire báo 18/18 đạt. Log ghi Testcontainers khởi động `rabbitmq:3-management-alpine` và có testcase `duplicateOrderEvent_persistsAndPublishesOnlyOnce`. Test gửi cùng một sự kiện hai lần qua broker, kiểm tra một sự kiện đầu ra và một hàng outbox. | Có bằng chứng tích hợp lịch sử. Chưa có kết quả gắn với HEAD hiện tại. |

Migration V3 hiện chưa được Git theo dõi. SHA-256 của file tại thời điểm rà soát là `47018eddc9ab6c9ba65a7a23d298e633b7a51ecfd2a75cbf6aeb28c7fa1a522a`. Hash này nhận diện file hiện có. Báo cáo Maven cũ không ghi hash file đã chạy.

- [Trích báo cáo Surefire lịch sử](flashsale-surefire-historical-2026-11-28.txt)

## Điều kiện chốt theo commit

Sau khi V3 có SHA chứa thay đổi, chạy test Flyway trên schema rỗng và fixture legacy có sẵn payment, outbox và index cũ. Ghi nhận số hàng trước/sau, index mới và lịch sử Flyway. Chạy bài RabbitMQ gửi trùng trên cùng SHA. Lưu SHA đầy đủ, trạng thái Git, phiên bản image phụ thuộc, lệnh và kết quả từng test. Các báo cáo hiện có được giữ ở mức bằng chứng local lịch sử.

## Đối chiếu CV

Đã trích text từ 43 PDF trong ba bộ mới nhất: 14 LinkedIn Apply, 14 LinkedIn Evidence và 15 CV theo JD. Đã dò thêm các file TeX hiện có của ba bộ. Không tìm thấy claim FlashSale về p95, ngưỡng k6, tăng tốc outbox 129×, Flyway V3 hoặc giao trùng qua broker cần sửa trong các bản này. Giữ nguyên PDF. Phạm vi này không bao gồm các CV lưu trữ cũ hoặc nội dung đã gửi cho nhà tuyển dụng.
