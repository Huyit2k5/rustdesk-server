# Server hỗ trợ từ xa Softdreams

Bản sửa của [rustdesk-server](https://github.com/rustdesk/rustdesk-server) (AGPL-3.0).
Khác bản gốc một điểm: ID có tiền tố `SD_CODE_PREFIX` là **mã hỗ trợ do Softdreams cấp**.
Mã không ghi vào DB và được chuyển sang máy mới khi máy cũ im lặng quá
`SD_CODE_IDLE_SECS` giây. Không đặt `SD_CODE_PREFIX` thì chạy y như bản gốc.

## Cần chuẩn bị

- Máy chủ Linux có IP public, đã cài Docker và Docker Compose. Cấu hình nhỏ là đủ
  (1 vCPU, 1 GB RAM); băng thông chỉ tốn khi phiên phải đi qua relay.
- Tên miền trỏ bản ghi A về IP đó, ví dụ `remote.example.vn`.
- Mở tường lửa (cả tường lửa của nhà cung cấp cloud):

  | Cổng | Giao thức | Dùng cho |
  |---|---|---|
  | 21115 | TCP | hbbs, kiểm tra NAT |
  | 21116 | TCP + UDP | hbbs, đăng ký ID và ghép nối |
  | 21117 | TCP | hbbr, relay |

  Ví dụ với ufw:
  ```sh
  ufw allow 21115:21117/tcp && ufw allow 21116/udp
  ```

## Triển khai

```sh
git clone -b softdreams https://github.com/Huyit2k5/rustdesk-server.git
cd rustdesk-server/softdreams
cp .env.example .env        # sửa SD_RELAY_HOST thành tên miền thật
docker compose pull         # dùng image do GitHub Actions build
# hoặc build ngay trên máy chủ: docker compose build
docker compose up -d
docker compose logs hbbs | grep -E "Key:|Start"
```

Image trên GHCR mặc định là private. Hoặc chuyển package `rustdesk-server-sd`
sang public trong GitHub, hoặc đăng nhập trên máy chủ trước khi pull:
`docker login ghcr.io` (token chỉ cần quyền `read:packages`).

## Khóa server (quan trọng)

Lần chạy đầu hbbs tự sinh cặp khóa `data/id_ed25519` (bí mật) và
`data/id_ed25519.pub` (công khai). Dòng `Key: ...` trong log là public key:
- client cần public key này (`SD_RS_PUB_KEY` khi build client, hoặc ô Key khi cấu hình tay);
- **sao lưu cả hai file** ra nơi an toàn. Mất hoặc đổi khóa thì mọi client đã
  phát hành phải build lại hoặc cấu hình lại;
- muốn giữ khóa của server đang chạy thử, chép hai file đó vào `data/` **trước**
  lần `up` đầu tiên.

`-k _` buộc mọi client phải có đúng public key mới đăng ký và kết nối được.

## Vận hành

| Việc | Lệnh |
|---|---|
| Xem log | `docker compose logs -f hbbs` |
| Cập nhật bản mới | `docker compose pull && docker compose up -d` |
| Dừng | `docker compose down` (dữ liệu và khóa vẫn trong `data/`) |
| Sao lưu | chép thư mục `data/` (khóa + `db_v2.sqlite3`) |

Mã `SD…` không nằm trong `db_v2.sqlite3`; khởi động lại server thì máy đang
online tự đăng ký lại trong vài giây.

## Kiểm tra từ một máy

RustDesk → Cài đặt → Mạng → Máy chủ ID/Relay: ID server = tên miền, Key =
public key ở trên. Log hbbs có dòng `update_pk <ID> ...` là máy đã đăng ký.

## Giấy phép

AGPL-3.0, như bản gốc. Ai dùng server hoặc client bản sửa đều có quyền nhận
mã nguồn của bản sửa: giữ repo này truy cập được và ghi link tới nó trong app.
