# Lưu Ly Desktop 3.3

Thanh tác vụ và trình khởi chạy cho Windows 11 x64. Có thể thử dock song song với thanh tác vụ gốc trước khi chọn thay thế. Bảng điều khiển dùng Win32 và GDI+. Dock chạy trong tiến trình Rust riêng.

## Dùng bản portable

1. Thoát hẳn phiên bản cũ. Giải nén toàn bộ gói **LuuLy-Desktop-3.3-Win11-x64.zip** sang một thư mục mới. Gói tải mã nguồn từ GitHub cần được biên dịch theo hướng dẫn bên dưới.
2. Mở **LuuLy.exe → Chạy thử** để giữ thanh tác vụ Windows. Trong chế độ này, hãy thử Start, Tìm kiếm và Tổng quan bằng các nút trên dock. Phím tắt toàn cục vẫn do Windows xử lý.
3. Muốn dùng menu Lưu Ly cho cả nút Start và phím Win, chọn **Dừng dock → Áp dụng dock**, tắt **Start của Windows** trong **Thanh tác vụ → Nút và nhóm** và bật phím Win trong **Cài đặt dock → Phím tắt**.
4. Nhấn **×** để ẩn bảng điều khiển và tiếp tục chạy nền. Mở lại từ khay hệ thống hoặc chạy lại LuuLy.exe. Chọn **Thoát hẳn** để dừng dock và trả lại thanh Windows. Nếu cần khôi phục, chạy **Khoi-phuc.cmd** trong thư mục đã giải nén.

Các tệp chạy chưa ký số. Dùng tài khoản thông thường và giữ nguyên các biện pháp bảo vệ trên máy. Xem [hướng dẫn chi tiết](Huong-dan.txt) và [quy trình kiểm thử Windows](Kiem-thu.txt).

## Điểm mới trong 3.3

| Vị trí | Thao tác |
| --- | --- |
| Start → Vừa dùng | Quay lại tối đa ba ứng dụng vừa dùng có trong danh mục. Chỉ ghi nhớ trong phiên hiện tại. Tắt công tắc để xóa danh sách. |
| Tải xuống | Chọn Tất cả, Tài liệu, Ảnh hoặc Tệp nén. Mỗi thẻ giữ tối đa tám tệp gần nhất. Kéo để sao chép, giữ Shift khi kéo để cho phép di chuyển. |
| Chuột phải Start → Hiệu năng | Xem CPU, RAM, tốc độ mạng và tối đa năm tiến trình. Bấm CPU hoặc RAM để đổi thứ tự. Có nút mở Task Manager. |
| Cài đặt dock → Chung → Truy cập nhanh | Bật, tắt từng mục trên, tự ẩn, xem trước cửa sổ và kéo dock sang bốn cạnh. Khởi động cùng Windows là tùy chọn. |

Nút Hiệu năng xuất hiện khi bật nhóm nút Windows và dock có đủ chỗ. Menu chuột phải Start vẫn có lệnh này trên màn hình nhỏ. Tải xuống quét một lượt trên luồng nền, bỏ qua các mục ẩn, mục hệ thống và một số đuôi tệp đang tải.

### Chuyển động và điều khiển

- Trong **Cài đặt dock → Giao diện**, chọn riêng hiệu ứng bung bảng, mở cửa sổ, thu nhỏ, khôi phục và đóng. Mở **Chuyen-dong.html** để thử quỹ đạo mô phỏng ở ba tốc độ. Giữ thư mục Art bên cạnh tệp HTML.
- Với ứng dụng khác, Lưu Ly dùng hình thu nhỏ do Windows cung cấp hoặc thẻ đại diện. Khi cửa sổ đã đóng, hiệu ứng có thể chỉ còn biểu tượng. Chế độ toàn màn hình, giảm chuyển động và nội dung được bảo vệ có thể làm thay đổi hoặc bỏ qua hiệu ứng.
- Rê chuột trên ứng dụng để xem trước. Kéo vạch nhỏ để đổi cạnh. Có tùy chọn cho cuộn, vuốt, nút Back và cảm ứng trên touchpad.
- **Win + S** mở Tìm kiếm, **Win + Tab** mở Tổng quan khi đã áp dụng dock và bật phím tắt. Xem **Xem-truoc.html** để thử giao diện mô phỏng 3.0. Một số tính năng gốc như Jump Lists vẫn cần thanh Windows.

## Biên dịch từ mã nguồn

Cần Python 3.11 trở lên, Rust với Cargo (đã dùng 1.93.1), MinGW-w64 x64 có GCC, ar và windres, cùng Zig 0.13.0 trong PATH. Mở terminal tại thư mục chứa README này.

```sh
rustup target add x86_64-pc-windows-gnu
python tools/build.py
```

Trên Linux có thể dùng `python3`. Đặt `WINDRES` và `RC_x86_64_pc_windows_gnu` thành `x86_64-w64-mingw32-windres` nếu cần. Bản dựng dùng Cargo.lock và sinh **dist/LuuLy-Desktop-3.3-Win11-x64.zip**. Script cập nhật mã SHA-256 của dock trong bản sao mã nguồn điều khiển, biên dịch hai chương trình kiểm thử Windows, kiểm tra định dạng x64 và đóng gói cùng mã nguồn. Hãy giữ LuuLy.exe và Engine/smooth.exe cùng phiên bản.

### Kiểm thử

```sh
cd dock
cargo test --locked -p smooth-core -p smooth-motion -p smooth-shapes
cd ..
python Source/test_resident.py
python -m pip install playwright
python -m playwright install chromium
python Source/test_motion.py
python Source/test_preview.py
```

Kiểm thử chạy nền dùng g++ và mô phỏng Windows Shell. Có thể đặt biến môi trường `CHROMIUM_PATH` để dùng trình duyệt đã cài. Với bố cục, biên dịch `Source/check.cpp` bằng g++ C++17 và chạy trong thư mục tạm. Tạo thư mục `build/toml` trong đó và đặt `LL_PROFILE_TEST=1` để xuất cấu hình kiểm tra.

Bản portable có **Thu-trong-Sandbox.cmd** cho máy đã bật Windows Sandbox. Có thể chạy riêng **Kiem-tra-Win11.cmd** hoặc **Kiem-tra-Chuyen-dong.cmd**. Đây là các bước cần xác nhận trên Windows. Kiểm thử Linux và trình duyệt chưa đo được tốc độ khung hình DWM hoặc phản hồi touchpad thật.

## Nguồn và ghi công

Dock bắt nguồn từ [Smooth 0.6.0 của fursonek và các cộng tác viên](https://github.com/fursonek/smooth/tree/v0.6.0). Xem [các thay đổi](dock/LUULY.md), [giấy phép GPL-3.0-only](dock/LICENSE) và giấy phép kèm từng thư viện trong `dock/crates`. Mã nguồn sửa đổi và Cargo.lock nằm trong `dock/`, mã điều khiển trong `Source/`.

Các dự án đã tham khảo về cách tổ chức giao diện và công việc nền

- [smooth-plus](https://github.com/Z-n1ght/smooth-plus) gợi ý sắp xếp ứng dụng theo lần sử dụng gần nhất.
- [Arke](https://github.com/Koimsurai/Arke) gợi ý cách xử lý danh sách tệp ở nền.
- [Argus](https://github.com/ray-lea/argus) gợi ý cách trình bày chỉ số hệ thống và tiến trình trong một bảng nhỏ.
- [SmooAI/smooth](https://github.com/SmooAI/smooth) là dự án điều phối tác vụ AI. Phần tham khảo giới hạn ở việc tách công việc nền và hiển thị trạng thái.
