# Rust Web Server on Android 11 (HTTP/HTTPS + REST + JSON + HAL bridge)

此專案示範：
1. 使用 Rust 建立可在 Android 11 執行的 Web Server。
2. 同時支援 HTTP (`:8080`) 與 HTTPS (`:8443`)。
3. RESTful API 全部使用 JSON。
4. 提供 Android HAL 存取橋接設計（JNI bridge）。
5. 提供 Android App（Kotlin）透過 HTTP/HTTPS 呼叫 API。

## API

- `GET /api/v1/health`
- `POST /api/v1/echo`
- `GET /api/v1/hal/status`

### JSON 範例

`POST /api/v1/echo` request:
```json
{ "message": "hello" }
```

response:
```json
{
  "echoed_message": "hello",
  "timestamp": "2026-05-10T00:00:00Z"
}
```

## Android 11 建置（Rust）

1. 安裝 Android NDK 並設定 toolchain。
2. 加入 target：
   - `aarch64-linux-android`
3. 編譯：
   - `cargo build --release --target aarch64-linux-android`
4. 將 binary 與 `certs/server.crt`, `certs/server.key` 佈署到 Android 裝置。

## SSL 憑證

可先用自簽憑證測試：

```bash
openssl req -x509 -newkey rsa:2048 -keyout certs/server.key -out certs/server.crt -days 365 -nodes -subj "/CN=localhost"
```

## HAL 存取說明

`src/main.rs` 內的 `android_hal_bridge` 預留 JNI 入口。上線時可串接：
- Java/Kotlin system service wrapper
- AIDL/HIDL/Binder 介面
- Vendor HAL service

`/api/v1/hal/status` 會回傳目前 HAL provider 狀態。

## Android App（HTTP/HTTPS client）

`android-app/` 內提供範例 Activity：
- 可輸入 server base URL（如 `http://10.0.2.2:8080` 或 `https://10.0.2.2:8443`）
- 呼叫 health 與 echo API
- 以 JSON 顯示 response

> 使用 HTTPS 自簽憑證時，App 端需額外匯入/信任該憑證（範例程式以開發測試為主）。
