# Chế độ chơi

Một thế giới được tạo với chế độ chơi, độ khó và loại thế giới, tất cả chọn trong hộp thoại **Thế giới mới** của màn hình Chơi đơn (Ctrl + N). Chế độ chơi và độ khó đổi được về sau bằng lệnh; loại thế giới thì không.

## Sinh tồn và Sáng tạo

Có hai chế độ chơi. Sinh tồn là mặc định.

|  | Sinh tồn | Sáng tạo |
|---|---|---|
| Sát thương | Rơi, sinh vật, lửa, dung nham, chết đuối và cơn đói làm bạn bị thương | Không gì làm bạn bị thương |
| Cơn đói và dưỡng khí | Thức ăn giảm dần, dưỡng khí cạn khi ở dưới nước | Không bao giờ |
| Máu | Chỉ hồi khi thức ăn từ 18 trở lên | Tự hồi, 1 điểm mỗi 4 giây |
| Bay | Không | Có, bật tắt bằng F hoặc nhảy hai lần; các khối chặn bạn như khi đi bộ |
| Vật phẩm | Đào, chế tạo, nhặt được | Lấy từ trình duyệt vật phẩm cạnh túi đồ |
| Phù phép và đe | Tốn cấp kinh nghiệm | Miễn phí |
| Cung và nỏ | Mỗi phát tốn một mũi tên hoặc tên nỏ | Không cần đạn |
| Hiệu ứng từ sinh vật | Độc, chậm chạp và các hiệu ứng khác có tác dụng | Không bao giờ; thuốc vẫn có tác dụng |
| Chết | Bạn đánh rơi mọi thứ mang theo | Bạn không rơi gì |
| Thành tựu | Đạt được | Không đạt được; chỉ tính thời gian chơi |

Ở chế độ Sáng tạo, danh mục của trình duyệt vật phẩm phát đồ: một cú nhấp đặt cả chồng vào con trỏ, chuột phải lấy một món, và Shift + nhấp cho cả chồng vào túi đồ. Chồng đồ thả lại lên danh mục thì bị hủy. Chuyển từ Sáng tạo sang Sinh tồn khi đang bay thì bạn được đặt chân lại xuống đất.

### Phiêu lưu

Chế độ thứ ba, Phiêu lưu, là Sinh tồn mà bạn không phá cũng không đặt được khối: không xô, không lửa, không xới đất, không gieo trồng. Cửa, cần gạt, nút và ghế vẫn dùng được. Đây là chế độ của các bản đồ trên mạng chính thức.

### Khán giả

Chế độ thứ tư, Khán giả, cho bạn đi xem mà không ai thấy: bạn luôn bay, xuyên qua các khối, không ai nhìn thấy bạn, và bạn không chạm vào thứ gì. Bạn không phá, không đặt, không dùng khối, không đánh cũng không bị đánh, và không nhặt gì; sinh vật phớt lờ bạn. **/spectator** bật chế độ này, và gõ lần nữa thì về lại chế độ trước đó.

### Đổi chế độ

Gõ **/gamemode creative**, **/gamemode survival** hoặc **/gamemode adventure** (hay **/gamemode spectator**) vào trò chuyện (T). Lệnh chỉ đổi chế độ của riêng bạn. Trong thế giới chơi đơn bạn luôn dùng được; trên máy chủ thì cần quyền người điều hành. Xem [[guide:commands|Lệnh]].

Chế độ của mỗi người chơi được lưu cùng với họ. Chế độ chọn cho thế giới là chế độ mà người chơi mới bắt đầu.

## Độ khó

Độ khó thuộc về thế giới và áp dụng cho mọi người trong đó. Nó thay đổi sức đánh của sinh vật thù địch, và cả việc chúng có tồn tại hay không. Bình thường là mặc định.

| Độ khó | Tác dụng |
|---|---|
| Hòa bình | Không có sinh vật thù địch. Những con đã ở trong thế giới bị xóa. Mẹ Than Hồng không bao giờ thức dậy. |
| Dễ | Một đòn *d* gây một nửa cộng 1, làm tròn xuống, và không bao giờ hơn *d*. |
| Bình thường | Các đòn gây trọn sát thương. |
| Khó | Các đòn gây thêm một nửa nữa, làm tròn xuống. |

Đòn của một số kẻ thù thành ra thế nào, tính bằng điểm máu (bạn có 20):

{{table game-modes.blows | Sinh vật | Dễ | Bình thường | Khó}}

Càng xuống sâu, kẻ thù đánh càng mạnh: xem [[guide:depths|Vùng sâu]]. Giáp giảm bớt các đòn này (xem [[page:armour|Giáp]]). Độ khó không ảnh hưởng đến cú rơi, lửa, chết đuối hay cơn đói.

Đổi độ khó bằng **/difficulty peaceful**, **easy**, **normal** hoặc **hard**. Khi chọn Hòa bình, kẻ thù biến mất ở nhịp kế tiếp.

## Loại thế giới

| Loại | Thế giới trông ra sao |
|---|---|
| Mặc định | Lục địa, biển và mọi quần xã ở kích thước thường. |
| Quần xã lớn | Các quần xã rộng gấp đôi, lục địa cũng vậy. |
| Quần đảo | Các hòn đảo rải rác trên biển rộng. |
| Một quần xã | Đâu đâu cũng là một quần xã duy nhất. |

Xem [[page:biomes|các quần xã]] để biết từng loại.

Hộp thoại Thế giới mới cho chọn Mặc định, Quần xã lớn và Quần đảo. Thế giới một quần xã thì do máy chủ riêng tạo ra, khi nó tạo thế giới của mình:

**rustcraft-server --world-type single-biome --biome desert**

Quần xã được gọi bằng khóa của nó, như **plains**, **jungle** hoặc **ice_spikes**. Các tùy chọn **--world-type**, **--game-mode** và **--difficulty** của máy chủ chỉ áp dụng cho thế giới do nó tạo ra: thế giới đã có thì giữ nguyên. Xem [[guide:multiplayer|Nhiều người]].

Ô seed của hộp thoại Thế giới mới nhận một số từ 0 đến 4294967295; để trống thì seed là ngẫu nhiên.

## Xem thêm

- [[guide:first-day|Ngày đầu tiên của bạn]] ở chế độ Sinh tồn
- [[guide:health|Máu và cơn đói]]
- [[guide:controls|Điều khiển]]
