# Shipper Lầy Lội

**Shipper Lầy Lội** là game giải đố hài hước, được viết bằng Rust và Macroquad. Game hoạt động offline trong khung dọc `432 × 768`, có giao diện tối ưu cho Android và chạy được trên máy tính.

Phiên bản `0.1.0` hoàn thiện màn chơi đầu tiên **“Cún giữ cổng”**. Bốn màn tiếp theo đang được liệt kê và chưa mở khóa.

## Cách chơi

1. Mở menu và chọn **Chơi ngay**.
2. Chạm cún, Tí hoặc cổng để xem các phản ứng hài.
3. Giữ chuột hoặc ngón tay rồi kéo ly trà sữa hoặc dép.
4. Kéo **dép tổ ong xanh** xuống đoạn đường bên trái và thả xa cổng.
5. Cún chạy theo dép, cổng mở và Tí vào trong cổng để hoàn thành đơn hàng.

Kéo sai vật hoặc thả sai vị trí sẽ đưa vật về chỗ cũ và hiện thông báo vui. Màn chơi không trừ lượt hoặc điểm.

## Điều khiển

| Thiết bị | Thao tác |
| --- | --- |
| Android | Chạm, giữ và kéo bằng ngón tay |
| Windows/Linux/macOS | Chuột trái để chạm, giữ và kéo |

Trong game có nút **Gợi ý**, **Chơi lại**, **Quay lại** và lựa chọn màn sau khi thắng. Thành tích màn 1 chỉ lưu trong phiên chơi hiện tại.

## Màn chơi

| Màn | Nội dung | Trạng thái |
| ---: | --- | --- |
| 1 | Cún giữ cổng | Đã hoàn thiện |
| 2 | Khách ngủ say | Đang phát triển |
| 3 | Đường ngập | Đang phát triển |
| 4 | Bảo vệ khó tính | Đang phát triển |
| 5 | Ly hết đá | Đang phát triển |

## Cấu trúc dự án

```text
shipper-lay-loi/
├── assets/fonts/       Font Noto Sans tiếng Việt
├── src/
│   ├── art.rs          Hình ảnh và cảnh chơi bằng Macroquad
│   ├── input.rs        Xử lý chuột và cảm ứng
│   ├── main.rs         Menu, màn hình và vòng lặp game
│   ├── model.rs        Dữ liệu, điều kiện thắng và unit test
│   └── ui.rs           Nút, chữ, bố cục và thanh tỉ lệ
├── Cargo.toml
└── README.md
```

Hai font TTF được nhúng trực tiếp bằng `include_bytes!`, nên không cần máy chủ hoặc tài nguyên mạng khi chạy game.

## Yêu cầu

- Rust stable
- Cargo
- Windows: Rustup và trình điều khiển đồ họa tương thích OpenGL
- Linux: gói phát triển cửa sổ và OpenGL

Trên Ubuntu/Debian:

```bash
sudo apt install build-essential pkg-config libx11-dev libxi-dev libgl1-mesa-dev
```

## Chạy trên máy tính

```bash
cargo run
```

Kiểm tra mã nguồn:

```bash
cargo check
```

Chạy unit test:

```bash
cargo test
```

Build bản phát hành:

```bash
cargo build --release
```

File chạy trên Windows nằm trong `target/release/shipper-lay-loi.exe`.

## Build APK Android

Xem [hướng dẫn Macroquad Android](https://macroquad.rs/articles/android/) trước khi build.

Cấu hình dự án trong `Cargo.toml`:

- Tên gói: `vn.shipperlayloi.game`
- SDK tối thiểu: Android 7.0, API 24
- Target SDK: API 29
- Màn hình dọc, fullscreen
- ARM 32-bit, ARM 64-bit và x86_64

Cài công cụ build APK và các target Android:

```bash
cargo install cargo-quad-apk
rustup target add armv7-linux-androideabi
rustup target add aarch64-linux-android
rustup target add x86_64-linux-android
```

Build bản thử nghiệm:

```bash
cargo quad-apk build
```

Build bản release:

```bash
cargo quad-apk build --release
```

APK được tạo trong `target/android-artifacts/debug/apk/` hoặc `target/android-artifacts/release/apk/`. Có thể cài thử bằng ADB:

```bash
adb devices
adb install -r duong-dan-den-file.apk
```

### Build bằng Docker

```bash
docker pull notfl3/cargo-apk

docker run --rm -v "$(pwd):/root/src" -w /root/src notfl3/cargo-apk cargo quad-apk build --release
```

APK release có thể tìm bằng:

```bash
find target/android-artifacts/release/apk -name "*.apk"
```

## Kiểm tra trước khi phát hành

- Menu hiển thị đúng tiếng Việt và nút hoạt động.
- Chạm cún, cổng hoặc Tí hiện phản ứng.
- Kéo ly trà sữa sai vị trí, ly quay lại tay Tí.
- Kéo dép gần cổng, dép quay lại vị trí ban đầu.
- Kéo dép xuống vùng đường bên trái và xa cổng để thắng.
- Hủy kéo hoặc kéo ra ngoài cảnh không kích hoạt thắng.
- Nút gợi ý, chơi lại và chọn màn hoạt động.
- Thử trên Android 7 trở lên và trên cửa sổ máy tính có kích thước khác nhau.

## Công nghệ

- [Rust](https://www.rust-lang.org/)
- [Macroquad](https://macroquad.rs/)
- [Cargo Quad APK](https://github.com/not-fl3/cargo-quad-apk)
- [Noto Sans](https://fonts.google.com/noto/specimen/Noto+Sans), giấy phép SIL OFL 1.1 trong `assets/fonts/LICENSE.txt`
