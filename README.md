# Shipper Lầy Lội — v0.1.0

Game giải đố hài bằng Rust + Macroquad, khung dọc 432 × 768, chơi offline.
Đây là giai đoạn 1: hoàn thiện mã nguồn màn “Cún giữ cổng”.
Màn 2–5 đang được khóa có chủ ý để kiểm tra màn 1 trước.

## Cách chơi

- Mở game, chọn **Chơi ngay** hoặc **Chọn màn → Cún giữ cổng**.
- Chạm vào cún hoặc cổng để xem lời thoại.
- Giữ rồi kéo đồ vật bằng một ngón tay (Android) hoặc chuột trái (PC).
- Để thắng, kéo chiếc dép tổ ong xanh xuống đoạn đường bên trái, cách xa cổng, rồi thả. Cún chạy theo dép, cổng mở cho Tí đi giao trà sữa.
- Kéo ly trà sữa, kéo dép quá gần hoặc thả sai chỗ sẽ có phản ứng vui, đồ vật quay về chỗ cũ.
- Nút **Gợi ý** bật/tắt lời gợi ý. Nút **Chơi lại** đặt lại câu đố. Không mất lượt hoặc điểm vì làm sai.
- Sau màn thắng có thể chọn màn hoặc chơi lại. Thành tích màn 1 được đánh dấu trong phiên hiện tại, chưa lưu xuống máy.

## Cấu trúc

```text
shipper-lay-loi/
├── Cargo.toml
├── .gitignore
├── README.md
├── assets/
│   └── fonts/
│       ├── NotoSans-Regular.ttf
│       ├── NotoSans-Bold.ttf
│       └── LICENSE.txt
└── src/
    ├── main.rs    # Menu, chọn màn, chơi, thắng; vòng lặp game
    ├── model.rs   # Object, WinCondition, Level, logic và 6 unit test
    ├── input.rs   # Chuột và touch, quản lý ngón tay đang kéo
    ├── ui.rs      # Tỷ lệ hiển thị, font, nút, panel, vẽ chữ
    └── art.rs     # Cảnh cổng, Tí, cún, ly trà sữa, dép
```

Không cần ảnh mạng hay máy chủ. Hai TTF được nhúng bằng `include_bytes!` trực tiếp
vào chương trình/APK, tránh lỗi tìm đường dẫn khi chơi trên Android.
Hình vẽ tạo bằng các hình học Macroquad. Không sử dụng nhạc/hình có sẵn từ game khác.

## 1. Chạy trên PC

Cài Rust stable bằng Rustup: <https://rustup.rs/>.

Trên Linux Ubuntu/Debian, cài các thư viện cho cửa sổ đồ họa nếu chưa có:

```bash
sudo apt install build-essential pkg-config libx11-dev libxi-dev libgl1-mesa-dev
```

Mở terminal trong thư mục có Cargo.toml.

```bash
rustup update stable
```

```bash
cargo check
```

```bash
cargo test
```

```bash
cargo run
```

Build PC release:

```bash
cargo build --release
```

Lần đầu Cargo cần Internet để tải dependency; trò chơi đã build không cần mạng.
Trên Linux/macOS phải chạy trong phiên desktop có màn hình đồ họa.
Nếu chỉ kiểm tra logic khi đã có rustc mà chưa tải Macroquad,
có thể biên dịch riêng module dữ liệu:

```bash
rustc --edition=2021 --test src/model.rs -o model-tests
```

```bash
./model-tests
```

## 2. Build APK — Docker, cách được Macroquad khuyến nghị

Cần Docker và Internet để tải image/dependency.
Các lệnh sau dành cho Bash trên Linux/macOS hoặc WSL, chạy ở thư mục dự án.

```bash
docker pull notfl3/cargo-apk
```

```bash
docker run --rm -v "$(pwd):/root/src" -w /root/src notfl3/cargo-apk cargo quad-apk build --release
```

Tìm file APK:

```bash
find target/android-artifacts/release/apk -name '*.apk'
```

## 3. Build APK — cài SDK/NDK trên máy trực tiếp (Linux)

Cài Android Studio hoặc command line tools, JDK tương thích
và Android SDK Platform 29, Build-Tools 29.0.3, Platform-Tools, NDK r25b
bằng SDK Manager. Cấu hình bên dưới dùng đường dẫn SDK mặc định của Android Studio
trên Linux; sửa nếu đã chọn vị trí khác.

```bash
export ANDROID_HOME="$HOME/Android/Sdk"
```

```bash
export NDK_HOME="$ANDROID_HOME/ndk/25.1.8937393"
```

```bash
export PATH="$PATH:$ANDROID_HOME/platform-tools:$ANDROID_HOME/cmdline-tools/latest/bin"
```

Nếu chưa cài các gói, dùng sdkmanager:

```bash
sdkmanager "platform-tools" "platforms;android-29" "build-tools;29.0.3" "ndk;25.1.8937393"
```

```bash
sdkmanager --licenses
```

```bash
cargo install cargo-quad-apk
```

```bash
rustup target add armv7-linux-androideabi
```

```bash
rustup target add aarch64-linux-android
```

```bash
rustup target add x86_64-linux-android
```

Build APK thử nghiệm:

```bash
cargo quad-apk build
```

Build APK release:

```bash
cargo quad-apk build --release
```

Kết quả nằm trong `target/android-artifacts/debug/apk/`
hoặc `target/android-artifacts/release/apk/`.
Tìm đúng tên file APK mà công cụ đã tạo và cài lên điện thoại:

```bash
adb devices
```

```bash
adb install -r /duong/dan/toi/file.apk
```

Điện thoại cần bật USB debugging hoặc chuyển file APK sang máy và mở trình cài đặt.
APK mặc định có thể được ký bằng khóa debug của công cụ để thử nghiệm cục bộ.
Không phải cấu hình phát hành Google Play.
Cấu hình Cargo đặt `min_sdk_version = 24` (Android 7.0), khóa dọc, hỗ trợ ARM 32/64-bit và x86_64.
Khả năng tương thích thực tế cần kiểm tra trên thiết bị.

## 4. Kiểm tra màn 1 trước khi thêm màn khác

- [ ] Game hiện menu, chữ Việt đủ dấu, nút Chơi ngay chạy đúng.
- [ ] Menu Chọn màn liệt kê 5 màn, hiện chỉ màn 1 có thể chơi.
- [ ] Chạm cún hoặc cổng có phản ứng, không bị trừ lượt.
- [ ] Kéo ly trà sữa rồi thả: báo sai, ly trở lại tay Tí.
- [ ] Kéo dép gần cổng: báo sai, dép trở về vị trí.
- [ ] Kéo dép về phần đường bên trái: cún chạy theo, cổng mở, Tí tiến vào cổng.
- [ ] Hủy thao tác kéo hoặc kéo ra ngoài cảnh không tự thắng.
- [ ] Sau khi qua màn, nút Chọn màn / Chơi lại hoạt động.
- [ ] Thử trên điện thoại Android 7+ với cảm ứng, đổi kích cỡ màn hình PC.

### Trạng thái xác minh tại thời điểm bàn giao

- Mã nguồn đầy đủ cho màn 1 đã được tạo.
- Kiểm tra tĩnh được định dạng Cargo.toml và font chứa các chữ tiếng Việt.
- Mã có 6 unit test Rust dành cho logic, nhưng chưa chạy được.
- Các lệnh `cargo check`, `cargo test`, `cargo quad-apk build` đều bị chặn do
  môi trường tạo dự án không cài Cargo/Rust; chưa có APK, chưa xác nhận biên dịch hoặc chạy thật.
- Không mở khóa màn 2–5 trước khi hoàn tất kiểm tra màn 1.

## 5. Kế hoạch mở rộng

Mỗi màn vẫn dùng `Object` và `WinCondition` trong model.rs.
Màn 1 sử dụng `WinCondition::MoveAway` để nhận đúng loại vật, khoảng cách và vùng thả.
Khi duyệt màn 1, bổ sung loại vật và biến thể enum mới:

| Màn | Tình huống | Đáp án | Biến thể dự kiến |
| --- | --- | --- | --- |
| 2 | Khách ngủ say | Kéo cục Wi-Fi khỏi ổ điện | MoveAway |
| 3 | Đường ngập | Đưa thau vào vùng nước làm thuyền | DropOn |
| 4 | Bảo vệ cản đường | Đưa bộ ria lên mặt Tí | DropOn |
| 5 | Ly hết đá | Kéo chữ ĐÁ vào ly | DropOn |

## Tài liệu

- Macroquad cho Android: <https://macroquad.rs/articles/android/>
- Cargo Quad APK: <https://github.com/not-fl3/cargo-quad-apk>
- Macroquad: <https://docs.rs/macroquad/0.4.14/macroquad/>
- Font Noto Sans: giấy phép SIL OFL 1.1 đi kèm trong assets/fonts/LICENSE.txt.
