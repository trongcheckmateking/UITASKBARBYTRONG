# Lưu Ly Desktop 3.6.4

## Bản vá 3.6.4

Nếu đang dùng 3.6.3, bấm Cập nhật → Tải bản mới → Mở bản mới. Nếu dùng bản cũ hơn, giải nén toàn bộ ZIP vào thư mục mới rồi mở LuuLy.exe.

- Giữ kích thước biểu tượng đã kéo, thời lượng tập trung của dock và lựa chọn cuộn tiêu đề dài khi dừng rồi mở lại.
- Chọn Nhỏ, Vừa hoặc Lớn trên bảng chính khi dock đang dừng để thay thế kích thước tùy chỉnh. Bộ đếm của đồng hồ desktop hoạt động độc lập với bộ đếm trên dock.
- Đồng bộ số phiên bản trên bản xem thử. Chỉ vẽ lại tiến độ tải khi phần trăm thay đổi.

## Cập nhật từ trong ứng dụng

Mở LuuLy.exe rồi bấm Cập nhật, hoặc vào Cài đặt dock → Giới thiệu → Kiểm tra cập nhật. Lưu Ly kiểm tra phiên bản ổn định trên GitHub của dự án UITASKBARBYTRONG. Nếu có gói x64 mới, chọn Tải bản mới, chờ kiểm tra SHA-256 và giải nén, sau đó chọn Mở bản mới. Xác nhận khi sẵn sàng chuyển phiên. Có thể hủy trong lúc tải. Nếu tải lỗi, bản hiện tại vẫn chạy.

Nhấp chuột phải vào biểu tượng Lưu Ly trong khay hệ thống để bật hoặc tắt Tự kiểm tra mỗi ngày. Tùy chọn này mặc định tắt và chỉ kiểm tra thông tin phiên bản. Ứng dụng không tự tải hoặc cài khi chạy nền.

Bản mới ở trong %LOCALAPPDATA%\LuuLyDesktop\Versions. Giữ thư mục cũ cho đến khi xác nhận các lối tắt và cài đặt đều đúng. Gói tải chưa ký số. Chỉ tiếp tục khi tin cậy nguồn phát hành. Các bản trước 3.6.3 cần giải nén gói mới và mở LuuLy.exe một lần để có nút cập nhật.

Thanh tác vụ và trình khởi chạy cho Windows 11 x64. Có thể thử dock song song với thanh tác vụ gốc trước khi chọn thay thế. Bảng điều khiển dùng Win32 và GDI+. Dock chạy trong tiến trình Rust riêng.

## Dùng bản portable

1. Giải nén toàn bộ gói ZIP vào thư mục mới. Mã nguồn trên GitHub cần được biên dịch theo hướng dẫn bên dưới.
2. Mở **LuuLy.exe → Chạy thử** để giữ thanh tác vụ Windows. Trong chế độ này, hãy thử Start, Tìm kiếm và Tổng quan bằng các nút trên dock. Phím tắt toàn cục vẫn do Windows xử lý.
3. Muốn dùng menu Lưu Ly cho cả nút Start và phím Win, chọn **Dừng dock → Áp dụng dock**, tắt **Start của Windows** trong **Thanh tác vụ → Nút và nhóm** và bật phím Win trong **Cài đặt dock → Phím tắt**.
4. Nhấn **×** để ẩn bảng điều khiển và tiếp tục chạy nền. Mở lại từ khay hệ thống hoặc chạy lại LuuLy.exe. Chọn **Thoát hẳn** để dừng dock và trả lại thanh Windows. Nếu cần khôi phục, chạy **Khoi-phuc.cmd** trong thư mục đã giải nén.

Các tệp chạy chưa ký số. Dùng tài khoản thông thường và giữ nguyên các biện pháp bảo vệ trên máy. Xem [hướng dẫn chi tiết](Huong-dan.txt) và [quy trình kiểm thử Windows](Kiem-thu.txt).

## Chuyển từ bản cũ sang 3.6.4

Giải nén toàn bộ ZIP vào một thư mục riêng trên máy và mở **LuuLy.exe**. Không cần chạy tệp lệnh. Trong Thuộc tính → Chi tiết, phiên bản tệp là **3.6.4.0**. Chỉ mở bản mới từ tài khoản Windows đang dùng Lưu Ly. Giữ thư mục cũ đến khi kiểm tra xong.

- Khi nhận diện được một bản Lưu Ly thấp hơn, bản mới kiểm tra tệp dock và ảnh nền, yêu cầu phiên cũ thoát rồi đọc lại cấu hình. Nếu đã chạy dock, Lưu Ly mở lại ở chế độ trước đó. Không ép dừng tiến trình khi quá thời gian chờ.
- Lưu Ly cập nhật các tệp .lnk trỏ thẳng tới bản cũ đã xác minh trên Desktop, trong Programs của Start và thư mục lối tắt ghim taskbar của người dùng hiện tại. Giữ tên, tham số và biểu tượng tùy chỉnh. Nếu Windows lưu ghim riêng hoặc vẫn mở vị trí cũ, bỏ ghim rồi ghim lại từ thư mục mới.
- Mục đăng nhập LuuLyDesktop đã có được đổi đường dẫn. Nếu trước đó tắt hoặc chưa đăng ký, chương trình giữ nguyên. Bật thủ công trong **Cài đặt dock → Cài đặt nhanh → Khởi động cùng Windows** nếu muốn.
- Lối tắt dùng tệp lệnh, đường dẫn mạng, bản đã bị xóa và lối tắt dùng chung của máy nằm ngoài phạm vi cập nhật.

## Dùng các tính năng trong 3.6.4

- **Dock trái và phải** dùng một cột khi cài mới và khi nâng cấp. Wi‑Fi và loa ở hàng trên, biểu tượng pin và phần trăm ở hàng dưới nếu máy có pin. Bấm cụm này để mở Điều khiển nhanh. Cuộn trên loa để đổi âm lượng theo tùy chọn chuột. Nhấn **…** để xem các ứng dụng chưa vừa màn hình. Muốn dùng hai cột, bật **Cài đặt dock → Thanh tác vụ → Dock dọc hai cột**.
- Trong **Start**, bấm một biểu tượng nhỏ để mở thẳng ứng dụng. Bấm viền, tên, số lượng hoặc khoảng trống trong ô để mở cả nhóm. Chuột phải trên biểu tượng mở menu của ứng dụng.
- **Điều khiển nhanh → Ánh sáng đêm** bật tắt lớp màu ấm của Lưu Ly trên các màn hình chạy dock. Đặt mức Nhẹ, Vừa hoặc Đậm trong **Giao diện**. Lớp này biến mất khi thoát hẳn, độc lập với Night light của Windows.
- **Liquid Glass** dùng độ trong riêng cho bảng điều khiển và dock. Mở **Giao diện → Nền cửa sổ Lưu Ly** để chọn **Trong**, **Mờ** hoặc **Đặc**. Chọn lại chủ đề Liquid Glass khi dock đang dừng để khôi phục cài đặt kính mặc định.

## Liquid Glass và chuyển động

Chọn **Mờ** để giữ màu nền mà giảm độ rõ của chữ phía sau. Bảng chính yêu cầu nền acrylic trên các máy hỗ trợ và dùng lớp màu đậm hơn khi không khả dụng. Khi mở **Cài đặt dock**, bảng chính tự ẩn hoặc thu nhỏ. Mở lại qua biểu tượng khay hoặc LuuLy.exe. Bảng cài đặt dock có lớp làm mờ riêng cả khi dock để **Trong**.

Bật hiệu ứng trong suốt trong phần màu của Windows. Trong **Cài đặt dock → Giao diện**, chọn **Trực tiếp** và bật **Liquid Glass**. Kéo ba thanh từ 0 đến 100. Độ trong điều khiển lớp màu, Độ mờ điều khiển độ khuếch tán, Khúc xạ điều khiển độ uốn ở bốn mép. Mức 0 tắt độ mờ hoặc khúc xạ. Mức gợi ý là 62% trong, 40% mờ và 32% khúc xạ. Các phần trăm là mức điều khiển, không phải độ truyền sáng đo được.

Với nền trực tiếp và độ mờ lớn hơn 0, dock lấy mẫu nền do Windows tổng hợp để uốn nhẹ vùng sát mép nếu máy hỗ trợ. Khi độ mờ bằng 0, tâm trong và viền dùng ảnh nền. Bảng cài đặt luôn giữ lớp mờ tối thiểu để đọc chữ. Chọn **Ảnh nền** để dùng ảnh cho toàn bộ bề mặt hoặc **Đặc** để tắt kính. Ba thanh áp dụng cho dock và các bảng của dock. Bảng LuuLy.exe có chế độ Trong, Mờ và Đặc riêng.

Khi mở lại một bảng đang thu ở cùng vị trí, Lưu Ly đảo chiều trên chính lớp kính cũ. Tắt **Khúc xạ** để giảm chi phí vẽ. Chế độ giảm chuyển động của Windows vẫn có hiệu lực.

## Nhóm ứng dụng và Liquid Glass

Mở [Nhom-ung-dung.html](Nhom-ung-dung.html) để thử bằng dữ liệu mẫu. Chọn **Microsoft** để cuộn qua 72 mục, nhấn **Esc** rồi mở **Lập trình** với 5 mục. Dùng hai nút dưới cùng để so sánh hiệu ứng và vật liệu. Bản HTML bật sẵn kính để xem thử và chỉ thao tác trong trình duyệt.


Khi mở nhóm, nội dung bung từ ô vừa chọn. Bấm mũi tên quay lại để trở về vị trí cuộn cũ. Vẫn có thể chuyển sang **Danh sách**. Chế độ giảm chuyển động của Windows và công tắc hiệu ứng của Lưu Ly được ưu tiên.

## Cài đặt

Mở **Cai-dat.html** để xem trước bố cục, tìm kiếm và thử công tắc bằng dữ liệu mẫu. Giữ thư mục Art bên cạnh. Bản mô phỏng chạy cục bộ, mọi thay đổi chỉ tồn tại trong lần xem đó. Các lệnh mở chương trình và kết nối dịch vụ cần dùng ứng dụng Windows.

Ở cửa sổ **LuuLy.exe**, chọn **Nhanh** để đặt chế độ tự ẩn, vị trí và các công tắc thường dùng trước khi chạy. **Ctrl + Tab** và **Ctrl + Shift + Tab** chuyển qua ba thẻ. Khi dock đã chạy, chọn **Cài đặt dock** để thay đổi trực tiếp.

| Bạn muốn chỉnh gì? | Mục trong Cài đặt dock |
| --- | --- |
| Tự ẩn, toàn màn hình, vị trí, khởi động cùng Windows | Cài đặt nhanh |
| Căn dock, kéo sang cạnh khác, cỡ biểu tượng, Tải xuống | Thanh tác vụ |
| Tốc độ, Win + Tab, bung thu bảng, phản sáng | Hiệu ứng |
| Cuộn, vuốt, xem trước, kéo thả, nhấp giữa | Chuột và touchpad |
| Phím Win, Alt + Tab | Phím tắt |
| Màu, kính, phông chữ và ngôn ngữ | Giao diện |
| Ứng dụng vừa dùng, nhóm ứng dụng, tìm tệp | Start và tìm kiếm |
| Giờ, mạng, pin, âm lượng | Khay hệ thống |

Nhấn **Ctrl + F** để tìm trên các trang. Thử gõ “tu an”, “win tab” hoặc “touchpad”. Thay đổi ngay trong kết quả hoặc nhấn **Enter** để đưa tiêu điểm tới lựa chọn đầu tiên. Nhấn **Esc** để xóa truy vấn và trở về vị trí trước đó. Mỗi trang giữ vị trí cuộn riêng. Từ khóa chỉ ở trong bộ nhớ khi bảng đang mở.

## Chuyển động và phím tắt

Mở **Chuyen-tab.html** để xem mô phỏng bốn nhóm phím bằng dữ liệu mẫu. Tệp này dùng ảnh nền trong thư mục Art. Các thông số thời gian bên dưới là thời lượng thiết kế ở tốc độ 1×.

| Thao tác | Hiệu ứng và giới hạn |
| --- | --- |
| Win + Tab | Từng ảnh xem trước thu từ vị trí cửa sổ về lưới trong 310 ms. Khi chọn hoặc thoát, các ảnh bung về và mờ dần trong 205 ms. Có thể đảo chiều giữa chừng. Trên 24 cửa sổ hoặc khi thiếu hỗ trợ đồ họa, dùng đường hiển thị đơn giản hơn. |
| Alt + Tab | Bật **Cài đặt dock → Phím tắt → Alt+Tab** nếu muốn dùng bộ chuyển của Lưu Ly. Giữ Alt, nhấn Tab hoặc Shift + Tab để di chuyển khung chọn và phóng biểu tượng lên 1,24 lần. Thả Alt để chuyển. |
| Ctrl + Tab / Ctrl + Shift + Tab | Khi bảng có tiêu điểm, chuyển thẻ trong Cài đặt dock, Tải xuống hoặc Bảng chính. Phím tắt trong ứng dụng khác vẫn do ứng dụng đó xử lý. |
| Win + Ctrl + ← / → | Windows chuyển màn hình ảo. Lưu Ly thêm hai lớp sáng chuyển động lệch nhịp khi nhận tổ hợp phím hoặc lệnh chuyển từ dock. Hiệu ứng phản hồi lệnh nên có thể xuất hiện ở màn hình ảo cuối. |
| Chuột và touchpad | Trong Tổng quan, cuộn dọc đổi lựa chọn. Vuốt ngang trên touchpad hỗ trợ cuộn ngang để kéo khung chọn. Vuốt ngắn hoặc kéo ngược trước ngưỡng để hủy. Lọc phần quán tính sau khi chọn. |

**Cài đặt dock → Hiệu ứng → Chuyển cửa sổ và tab** có năm công tắc riêng. Tắt chuyển động trong Windows hoặc tắt hoạt ảnh trên dock để giảm hiệu ứng. Tính năng vuốt cần bật **Vuốt và Back**. Bản Chạy thử giữ phím tắt hệ thống.

### Tùy chọn cho Chrome và Edge

1. Mở `chrome://extensions` hoặc `edge://extensions`, bật chế độ nhà phát triển và chọn **Load unpacked** (Tải tiện ích đã giải nén). Chọn thư mục **Browser**.
2. Trên từng trang cần hiệu ứng, mở **Lưu Ly · Chuyển tab** và chọn **Bật trên trang này**. Chấp thuận quyền của trang nếu đồng ý. Tắt lại từ cùng nút hoặc gỡ tiện ích để dừng hoàn toàn.
3. Thử chuyển qua lại giữa hai tab đã bật. Tiện ích trượt nội dung trang đích trong 210 ms khi trình duyệt báo tab được kích hoạt, kể cả khi nhấp chuột. Hướng dựa vào vị trí tab. Tiện ích hoạt động độc lập với công tắc của dock.

Tiện ích không chặn phím, không gửi dữ liệu lên mạng và không yêu cầu quyền đọc mọi trang khi cài đặt. Chỉ áp dụng sau khi cấp quyền cho trang HTTP(S) cụ thể. Bỏ qua trang nội bộ, trang toàn màn hình, trang có biến đổi sẵn trên phần tử gốc và chế độ giảm chuyển động. Hiệu ứng có thể bị bỏ qua khi tab chưa tải xong hoặc phản hồi muộn.

### Tiện ích trên dock

| Vị trí | Thao tác |
| --- | --- |
| Start → Vừa dùng | Quay lại tối đa ba ứng dụng vừa dùng có trong danh mục. Chỉ ghi nhớ trong phiên hiện tại. Tắt công tắc để xóa danh sách. |
| Tải xuống | Chọn Tất cả, Tài liệu, Ảnh hoặc Tệp nén. Mỗi thẻ giữ tối đa tám tệp gần nhất. Kéo để sao chép, giữ Shift khi kéo để cho phép di chuyển. |
| Chuột phải Start → Hiệu năng | Xem CPU, RAM, tốc độ mạng và tối đa năm tiến trình. Bấm CPU hoặc RAM để đổi thứ tự. Có nút mở Task Manager. |
| Cài đặt dock → Cài đặt nhanh | Tự ẩn và chọn cạnh. Khởi động cùng Windows là tùy chọn. |

Nút Hiệu năng xuất hiện khi bật nhóm nút Windows và dock có đủ chỗ. Menu chuột phải Start vẫn có lệnh này trên màn hình nhỏ. Tải xuống quét một lượt trên luồng nền, bỏ qua các mục ẩn, mục hệ thống và một số đuôi tệp đang tải.

### Chuyển động và điều khiển

- Chọn **Cài đặt dock → Hiệu ứng** để điều chỉnh bung thu bảng, Win + Tab và phản hồi biểu tượng. Chuyen-dong.html là bản minh họa cũ cho các quỹ đạo cửa sổ đã loại bỏ.
- Rê chuột trên ứng dụng để xem trước. Kéo vạch nhỏ để đổi cạnh. Có tùy chọn cho cuộn, vuốt, nút Back và cảm ứng trên touchpad.
- **Win + S** mở Tìm kiếm, **Win + Tab** mở Tổng quan khi đã áp dụng dock và bật phím tắt. Xem **Xem-truoc.html** để thử giao diện mô phỏng 3.0. Một số tính năng gốc như Jump Lists vẫn cần thanh Windows.

## Biên dịch từ mã nguồn

Cần Python 3.11 trở lên, Rust với Cargo (đã dùng 1.93.1), MinGW-w64 x64 có GCC, ar và windres, cùng Zig 0.13.0 trong PATH. Mở terminal tại thư mục chứa README này.

```sh
rustup target add x86_64-pc-windows-gnu
python tools/build.py
```

Trên Linux có thể dùng `python3`. Đặt `WINDRES` và `RC_x86_64_pc_windows_gnu` thành `x86_64-w64-mingw32-windres` nếu cần. Bản dựng dùng Cargo.lock và sinh **dist/LuuLy-Desktop-3.6.4-Win11-x64.zip**. Script cập nhật mã SHA-256 của dock trong bản sao mã nguồn điều khiển, biên dịch hai chương trình kiểm thử Windows, kiểm tra định dạng x64 và đóng gói cùng mã nguồn. Hãy giữ LuuLy.exe và Engine/smooth.exe cùng phiên bản.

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
python Source/test_tabs.py
python Source/test_settings.py
python Source/test_groups.py
python Source/test_tab_motion.py
```

Bài thử chuyển tab kiểm tra bản mô phỏng và hoạt ảnh DOM trong Chromium với API tiện ích giả lập. Để chạy riêng kiểm thử cài tiện ích trong hồ sơ tạm, đặt `CHROME_FOR_TESTING` thành đường dẫn tới Chrome for Testing đầy đủ và chạy `python Source/test_browser.py`. Bài thử cần hỗ trợ tiện ích và một máy chủ cục bộ. Quyền cho địa chỉ thử chỉ có trong bản sao tạm.

Kiểm thử chạy nền dùng g++ và mô phỏng Windows Shell. Có thể đặt biến môi trường `CHROMIUM_PATH` để dùng trình duyệt đã cài. Với bố cục, biên dịch `Source/check.cpp` bằng g++ C++17 và chạy trong thư mục tạm. Tạo thư mục `build/toml` trong đó và đặt `LL_PROFILE_TEST=1` để xuất cấu hình kiểm tra.

Bản portable có **Thu-trong-Sandbox.cmd** cho máy đã bật Windows Sandbox. Có thể chạy riêng **Kiem-tra-Win11.cmd** hoặc **Kiem-tra-Chuyen-dong.cmd**. Đây là các bước cần xác nhận trên Windows. Kiểm thử Linux và trình duyệt chưa đo được tốc độ khung hình DWM hoặc phản hồi touchpad thật.

## Nguồn và ghi công

Dock bắt nguồn từ [Smooth 0.6.0 của fursonek và các cộng tác viên](https://github.com/fursonek/smooth/tree/v0.6.0). Xem [các thay đổi](dock/LUULY.md), [giấy phép GPL-3.0-only](dock/LICENSE) và giấy phép kèm từng thư viện trong `dock/crates`. Mã nguồn sửa đổi và Cargo.lock nằm trong `dock/`, mã điều khiển trong `Source/`.

Các dự án đã tham khảo về cách tổ chức giao diện và công việc nền

- [smooth-plus](https://github.com/Z-n1ght/smooth-plus) gợi ý sắp xếp ứng dụng theo lần sử dụng gần nhất.
- [Arke](https://github.com/Koimsurai/Arke) gợi ý cách xử lý danh sách tệp ở nền.
- [Argus](https://github.com/ray-lea/argus) gợi ý cách trình bày chỉ số hệ thống và tiến trình trong một bảng nhỏ.
- [SmooAI/smooth](https://github.com/SmooAI/smooth) là dự án điều phối tác vụ AI. Phần tham khảo giới hạn ở việc tách công việc nền và hiển thị trạng thái.
