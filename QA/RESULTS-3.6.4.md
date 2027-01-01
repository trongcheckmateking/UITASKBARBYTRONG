# Kiểm thử Lưu Ly Desktop 3.6.4

[Biên dịch](https://github.com/trongcheckmateking/UITASKBARBYTRONG/actions/runs/53106623521) · [Lượt kiểm thử cuối](https://github.com/trongcheckmateking/UITASKBARBYTRONG/actions/runs/53107257932) · [Tải bản Windows x64](https://github.com/trongcheckmateking/UITASKBARBYTRONG/releases/tag/v3.6.4)

Gói `LuuLy-Desktop-3.6.4-Win11-x64.zip` có 11.223.875 byte. SHA-256 của tệp đã thử là `41050fa3097b71ffe12b86fb904149b7063d73a67cd92c8201c9ffccd3cd6db5`.

## Các lỗi đã tái hiện và kiểm tra lại

Chỉnh trong Cài đặt dock, thoát hẳn rồi mở lại Lưu Ly và chạy dock. Đọc giá trị lưu trong `%LOCALAPPDATA%\LuuLyDesktop\Dock\config.toml` sau khi khởi động lại.

| Lựa chọn ban đầu | 3.6.3 khi ghi lại cấu hình | 3.6.4 sau khi mở lại |
| --- | --- | --- |
| Kích thước 19 px | Trở về 29 px | 19 px |
| Cuộn tiêu đề dài đã tắt | Tự bật | Vẫn tắt |
| Tập trung 90 phút | Trở về 25 phút | 90 phút |

Đã xác nhận ba lỗi cũ bằng hàm ghi cấu hình của 3.6.3. Trên bản vá, bộ thử Windows thao tác qua UI Automation với dock đang chạy. Việc chọn lại một kích thước có sẵn trong bảng điều khiển vẫn thay đổi kích thước theo yêu cầu. Thời lượng tập trung của đồng hồ desktop và dock độc lập.

## Kết quả tự động

| Phạm vi | Kết quả |
| --- | --- |
| [Rust](https://github.com/trongcheckmateking/UITASKBARBYTRONG/actions/runs/53107257932/job/164453088504) | 252 bài kiểm thử qua ở core, motion và shapes. |
| [Bộ điều khiển](../Source/check.cpp) | Qua 204 trường hợp về kích thước, thời lượng và cuộn tiêu đề. Qua 864 cấu hình, 46.656 bố cục, 44 điều khiển và 16 tổ hợp hiệu ứng. |
| [Trình duyệt](https://github.com/trongcheckmateking/UITASKBARBYTRONG/actions/runs/53107257932/job/164453087797) | Qua thử nghiệm quyền tiện ích và chuyển tab trên Chromium. Bản xem trước bao gồm 14 trang cài đặt, 5 kích thước màn hình cho Start, 4 mức thu phóng, nhóm 72 ứng dụng, tìm kiếm và quay lại vị trí cuộn. |
| [Gói Windows](https://github.com/trongcheckmateking/UITASKBARBYTRONG/actions/runs/53107257932/job/164453139364) | Qua kiểm tra 47/47 ảnh kết xuất, 44 bài kiểm thử shell và 29 bài kiểm thử nền tảng đã chọn. Qua kiểm tra từ chối sai số byte hoặc SHA-256, giải nén và xác nhận phiên bản. |
| [Từ 3.5.0](https://github.com/trongcheckmateking/UITASKBARBYTRONG/actions/runs/53107257932/job/164453139362) và [từ 3.6.3](https://github.com/trongcheckmateking/UITASKBARBYTRONG/actions/runs/53107257932/job/164453139363) | Mở bản mới trong thư mục riêng. Đã thử dock đang chạy và đang dừng, lối tắt Desktop, Start và tệp ghim trên thanh tác vụ, lệnh khởi động, tắt mở liên tiếp, tùy chọn kính và cấu hình sau khi mở lại. |

Hai lượt đầu phát hiện bài kiểm tra có thể đọc cờ hoàn tất của phiên cũ hoặc mở lối tắt khi Windows đang thay tệp. Bộ thử [upgrade.ps1](upgrade.ps1) nay chờ đường dẫn đúng của bản mới trước khi đọc các lối tắt. Lượt kiểm tra lại dùng cùng tệp ZIP, đã so sánh từng byte.

## Chuyển động và giới hạn

Windows 11 Enterprise 10.0.26200 ARM64 trên GitHub Actions chạy ứng dụng x64 qua giả lập. Đã thử mở và đóng Start, thư mục, tìm kiếm, tổng quan, Tải xuống, ẩn hiện dock, hai cạnh dọc, vùng bấm của biểu tượng và viền nhóm, ánh sáng đêm, đổi hướng khúc xạ và chế độ giảm chuyển động. Cửa sổ thử riêng đi qua mở, thu nhỏ, khôi phục, từ chối đóng và đóng.

Trong 1893 mẫu DwmFlush, trung vị là 15,83 ms, phân vị 95 là 30,87 ms và cao nhất là 48,20 ms. Đây là thời gian chờ vòng đồng bộ với trình quản lý cửa sổ trên máy ảo. Số đo này không cho biết tốc độ khung hình trên laptop. Các bài thử tự động kiểm tra trạng thái, vùng tương tác và khả năng kết xuất. Cảm giác rê chuột, vuốt touchpad vật lý, kính trên GPU thật và khay hệ thống của máy cá nhân vẫn cần thử theo [Kiem-thu.txt](../Kiem-thu.txt). Các bài dành riêng cho Sandbox và thử thủ công không được tính vào số bài đã qua.

## Chạy lại

- Xem [README](../README.md) để chuẩn bị công cụ và dựng gói. Trên máy thử Windows, giải nén cả thư mục và chạy `Kiem-tra-Win11.cmd`. Dùng `Kiem-tra-Chuyen-dong.cmd` để chạy riêng chuỗi hiệu ứng.
- [Quy trình kiểm thử](../.github/workflows/luuly-win11.yml) dùng máy ảo sạch cho mỗi đường nâng cấp. Các gói cũ trong Actions có thời hạn lưu. Khi hết hạn, cần cung cấp lại đúng ZIP cũ theo mã SHA-256 của bộ thử. Không chạy bài di chuyển lối tắt trên hồ sơ cá nhân.
- [Quy trình phát hành](../.github/workflows/luuly-release.yml) đối chiếu sáu công việc đã qua, số byte và SHA-256 trước khi đăng. Sau khi đăng, quy trình tải lại gói công khai và thử kênh cập nhật với WinHTTP và [LuuLy.exe 3.6.3](previous.ps1).
