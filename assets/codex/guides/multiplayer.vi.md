# Nhiều người

Có bốn cách chơi cùng người khác. Chúng khác nhau ở chiếc máy chạy thế giới:

| Cách chơi | Thế giới chạy ở đâu | Người khác vào thế nào |
|---|---|---|
| **Mở thế giới cho bạn bè** | Máy tính của bạn | Một mã |
| **Máy chủ** | Máy của người vận hành nó | Một địa chỉ |
| **Realm** | Máy của rustcraft, cho bạn và các thành viên của bạn | Chủ realm thêm bạn vào |
| **Máy chủ chính thức** | Máy của rustcraft, cho mọi người | Một cú nhấp |

Trừ cách đầu tiên, tất cả đều vào từ **Nhiều người** trên menu chính, nơi có hai thẻ: *Máy chủ* và *Realms*. Máy chủ nhận mọi người thì không cần tài khoản; ba cách còn lại cần tài khoản rustcraft.

## Tên và skin của bạn

Không có tài khoản, bạn chơi với tên Player, và các thế giới chơi đơn giữ túi đồ cùng vị trí của bạn dù bạn có đăng nhập hay không. Khi đã đăng nhập, người chơi khác thấy tên tài khoản của bạn. Nút mang tên bạn trên menu chính mở tài khoản của bạn.

Nút **Skin** dưới hình nhân vật trên menu chính cho chọn một trong các skin có sẵn của trò chơi; đổi skin thì cần tài khoản. Để mặc skin của riêng bạn, thả một tệp PNG 64x64 vào cửa sổ khi màn hình Skin đang mở. Người chơi khác thấy skin của bạn, kể cả skin tự đưa vào.

## Vào một máy chủ

1. Mở **Nhiều người**, rồi thẻ *Máy chủ*.
2. Nhấn **Thêm máy chủ** (Ctrl+N), đặt tên và địa chỉ của nó: tên máy hoặc địa chỉ IPv4, có hoặc không có cổng, như play.example.com hoặc 10.0.0.2:8000. Không ghi cổng thì dùng 8000.
3. Chọn máy chủ và nhấn **Vào** (Enter).

Mỗi máy chủ hiện trạng thái của nó: *Trực tuyến* kèm số người chơi (như 3 / 20) và độ trễ, *Ngoại tuyến*, *Máy chủ không rõ*, *Địa chỉ sai* hoặc *Không tương thích* (phiên bản khác của trò chơi). Máy chủ hiện Ngoại tuyến vẫn có thể vào được: có khi nó chỉ giấu cổng trạng thái. Dùng Mũi tên lên và Mũi tên xuống để chọn máy chủ, Del để gỡ nó, F5 để làm mới danh sách và Esc để quay lại.

Chỉ kết nối được máy chủ qua IPv4.

### Khi không vào được

| Thông báo | Cần làm gì |
|---|---|
| Không kết nối được “…” | Máy chủ không trả lời trong vòng 10 giây. Kiểm tra rằng nó đang chạy và cả hai cổng UDP của nó đều mở. |
| “…” chạy phiên bản khác | Hãy vào bằng cùng phiên bản rustcraft với máy chủ. |
| “…” đã đầy | Máy chủ không còn chỗ cho người chơi khác. Hãy thử lại sau. |
| “…” đã từ chối bạn | Thường là một người chơi mang tên bạn đã ở trên máy chủ: đăng nhập tài khoản của bạn, hoặc thử lại sau. |
| Tên của bạn không được chấp nhận | Máy chủ từ chối cái tên bạn đang chơi. |
| Mất kết nối với “…”, “…” đã dừng | Máy chủ ngừng trả lời, hoặc đã tắt. |
| Đã ngắt kết nối khỏi “…” | Máy chủ cho bạn ra, và nói lý do: bạn bị đuổi hoặc bị cấm, hoặc không có trong danh sách cho phép. |

## Tài khoản

Bạn không cần tài khoản để chơi một mình hoặc trên máy chủ nhận mọi người. Trò chơi chỉ hỏi khi có việc cần tới nó: vào máy chủ chính thức hoặc một máy chủ, mở danh sách bạn bè, hoặc đổi skin. Khi đó cửa sổ tài khoản cho bạn đăng nhập hoặc tạo tài khoản, rồi tiếp tục việc bạn đang làm. Bạn cũng mở được nó từ nút mang tên bạn trên menu chính:

- **Tạo tài khoản**: tên người dùng gồm 3 đến 20 chữ cái, chữ số hoặc _, và mật khẩu ít nhất 10 ký tự. Sau đó trò chơi hiện một **mã khôi phục, một lần duy nhất**. Hãy ghi lại: đó là cách duy nhất để vào lại tài khoản nếu bạn quên mật khẩu.
- **Đăng nhập**: một phiên kéo dài 90 ngày sau lần dùng cuối. Launcher và rustcraft.dev đăng nhập cùng một tài khoản.
- **Quên mật khẩu?**: tên người dùng, mã khôi phục và một mật khẩu mới.
- **Đăng xuất**, từ cùng cửa sổ đó.

Trên máy chủ nhận mọi người, bạn lúc đăng nhập và lúc không đăng nhập là hai người chơi khác nhau, mỗi người có túi đồ và vị trí riêng.

## Mời bạn bè

Một thế giới Chơi đơn nhận tối đa 4 người bạn, ngay cả khi không ai trong các bạn mở được cổng, như khi dùng mạng 4G của điện thoại.

- Trong menu trò chơi ở thế giới của bạn, mở **Bạn bè** rồi bật **Mở thế giới cho bạn bè**: bạn nhận được một mã như K7Q-4PM, và **Sao chép mã** chép nó lại. Tắt công tắc này, hoặc rời thế giới, là kết thúc lời mời.
- Bạn của bạn nhấn **Vào chơi cùng bạn** ở màn hình Nhiều người và gõ mã.
- Thế giới ở lại trên máy tính của bạn: nó chỉ có đó khi bạn đang chơi. Ai có mã cũng vào được, nên hãy chỉ đưa mã cho bạn bè.

## Realms

Realm là một thế giới mà rustcraft giữ cho chạy vì bạn và các thành viên của bạn: nó vẫn có đó cả khi bạn đi vắng. Thẻ *Realms*, khi bạn đã đăng nhập, liệt kê các realm bạn làm chủ hoặc là thành viên. Bạn không cần máy chủ cũng không cần mở cổng. Hiện màn hình này còn dùng tiếng Anh.

- **Join** (vào) khởi động một realm đang dừng, chờ nó tối đa một phút, rồi vào. Thành viên nào cũng khởi động được realm.
- Chỉ chủ realm, người điều hành và thành viên vào được. Chủ realm thêm người chơi bằng tên người dùng (**Members**, thành viên), cho họ làm người điều hành hoặc trở lại làm thành viên, và gỡ họ ra.
- **Create a realm** (tạo realm: tên, seed tùy ý, chế độ chơi, độ khó, loại thế giới) chỉ dành cho những tài khoản được cấp quyền; hãy hỏi người vận hành các máy chủ của rustcraft.
- **Stop** (dừng) lưu và dừng realm. **Delete** (xóa) đưa nó khỏi danh sách của bạn; các tệp của nó được giữ 30 ngày.
- Realm không ai chơi trong 10 phút sẽ tự lưu và dừng. rustcraft chạy 3 realm cùng lúc: khi đã hết chỗ, hãy thử lại sau.

## Máy chủ chính thức

**Máy chủ chính thức**, ở đầu thẻ *Máy chủ*, là máy chủ công cộng với các mini-game: trước hết hãy đăng nhập tài khoản rustcraft. Bạn tới **Le Brasier**, một hòn đảo xanh trên mây; các bệ nhảy đưa bạn tới đảo nhỏ của từng trò chơi rồi trở về, tên trò chơi lơ lửng trên cao. Mỗi đảo nhỏ có cổng của trò chơi đó, và nhấp chuột phải vào người dẫn trò sẽ hiện thẻ giới thiệu. Đi qua cổng, hoặc gõ */play <game>*.

**Cùng một người bạn.** Gõ */party invite <name>*; bạn của bạn gõ */party accept*. Người mời là trưởng nhóm: khi trưởng nhóm đi qua một cổng, cả nhóm vào cùng một ván. Trong phòng chờ, nếu mọi người đều gõ */start* thì bỏ qua đếm ngược, và **Chơi lại** ở màn hình kết quả giữ các bạn ở cùng nhau.

**Hồ sơ của bạn.** Nhấn **J**, hoặc gõ */profile*: cấp, mảnh và kỷ lục của bạn.

**Người chơi AI.** Khi ít người trực tuyến, những người chơi do AI điều khiển có thể lấp chỗ trong các ván và làm Le Brasier nhộn nhịp hơn. Họ không nhận phần thưởng nào và không có mặt trong bảng xếp hạng nào; phần thưởng của bạn không thay đổi.

| Trò chơi | Khi có hai người |
|---|---|
| Bản Sao | Chép lại năm mẫu trên bệ của mình; tổng điểm cao nhất thắng. |
| Bức Tường | Né các bức tường cạnh nhau; thắng hai hiệp là thắng ván. |
| Sụp Đổ | Trụ lại trên những sàn tuyết vỡ vụn dưới chân, ba hiệp. |
| Mê Cung | Đua trên đường chạy với bóng ma của nhau. |
| Con Đèo | Bắc cầu qua khoảng không và nhảy vào khung thành bên kia; ai đạt 5 trước thắng. |
| Cái Lồng | Đánh văng đối thủ, hoặc giữ trung tâm; thắng 4 trong 7 hiệp. |
| Cuộc Xuống Vực | Cùng nhau xuống Vực Thẳm và leo về với chiến lợi phẩm. |
| Bed Wars | Giữ giường của bạn, mua đồ ở người bán hàng, bắc cầu sang và phá giường của họ; trận tay đôi căn cứ đấu căn cứ. |
| Skyblock | Phát triển hòn đảo của bạn từ một chữ L cỏ trên khoảng không: đá cuội của máy sinh, thử thách và đơn hàng trên trời; cấp cao nhất thắng. |

## Chạy máy chủ của riêng bạn

Gói phát hành cho Windows và Linux chứa trò chơi và máy chủ riêng cạnh nhau: bin/rustcraft-server (bin\rustcraft-server.exe trên Windows). Giữ thư mục data cạnh bin. Khởi động nó từ terminal:

**rustcraft-server --world survival --op YourName**

Tùy chọn --op cho bạn làm người điều hành đầu tiên. Rồi mở **hai cổng UDP** trên tường lửa và chuyển tiếp chúng trên router: cổng trò chơi (mặc định 8000) và cổng kế tiếp (8001), nơi trả lời danh sách máy chủ. Người chơi vào bằng địa chỉ và cổng trò chơi của bạn.

Dừng máy chủ bằng Ctrl+C: nó lưu thế giới và người chơi, rồi thoát. Thế giới cũng được lưu mỗi 60 giây và khi một người chơi rời đi.

### Tùy chọn của máy chủ

rustcraft-server --help liệt kê tất cả. Seed, loại thế giới, chế độ chơi và độ khó chỉ áp dụng khi thế giới được tạo: thế giới đã có thì giữ nguyên.

| Tùy chọn | Mặc định | Tác dụng |
|---|---|---|
| --port <port> | 8000 | Cổng UDP của trò chơi. Danh sách máy chủ hỏi trạng thái ở cổng + 1. |
| --world <name> | default | Thế giới được tải từ saves/<name>, được tạo nếu chưa có. |
| --seed <number> | ngẫu nhiên | Seed của thế giới mới. |
| --world-type <type> | default | Cho thế giới mới: default, large-biomes, archipelago hoặc single-biome. |
| --biome <key> | | Quần xã của thế giới một quần xã, như plains. |
| --game-mode <mode> | survival | Chế độ chơi của người chơi trong thế giới mới: survival hoặc creative. |
| --difficulty <level> | normal | Cho thế giới mới: peaceful, easy, normal hoặc hard. |
| --max-players <count> | 64 | Số người chơi nhiều nhất cùng lúc, từ 1 đến 64. |
| --max-render-distance <chunks> | 64 | Tầm nhìn xa nhất mà người chơi xin được. Giá trị cao tốn bộ nhớ của máy chủ. |
| --op <name> | | Cho người chơi này làm người điều hành trước khi máy chủ khởi động. Có thể lặp lại. |
| --auth <mode> | offline | offline nhận mọi người với tên họ đưa ra; hub chỉ nhận người chơi đã đăng nhập tài khoản rustcraft. |
| --public-address <host[:port]> | | Địa chỉ người chơi gõ để vào. Bắt buộc với --auth hub. |
| --game-folder-path <path> | xem bên dưới | Nơi máy chủ giữ các bản lưu và danh sách. |

Thư mục trò chơi chứa các bản lưu và danh sách. Mặc định là ~/.local/share/rustcraft trên Linux, %APPDATA%\rustcraft trên Windows và ~/Library/Application Support/rustcraft trên macOS. Mỗi thế giới là một thư mục trong saves/.

### Với Docker

Mỗi bản phát hành có kèm một image của máy chủ. Thế giới được ghi vào volume:

**docker run -d --name rustcraft --read-only -v rustcraft-data:/data -p 8000:8000/udp -p 8001:8001/udp ghcr.io/rustcraft-dev/rustcraft/rustcraft-server**

Các đối số sau tên image thay cho mặc định --world world --port 8000, ví dụ --world survival --seed 42 --max-players 8 --op Alice. Nhật ký xem bằng docker logs, và docker stop lưu thế giới trước khi thoát.

## Người điều hành và quyền

Trên một máy chủ riêng, mọi lệnh đều là của người điều hành, kể cả lệnh của các mod, trừ những lệnh mở cho tất cả mọi người: /list, /report, /orders và các lệnh của máy chủ chính thức. Những người khác nhận được câu trả lời “Bạn phải là người điều hành để dùng /…”. Trong chơi đơn, bạn luôn là người điều hành. Các lệnh có ở [[guide:commands|trang lệnh]].

- /op <player> và /deop <player> cho một người chơi làm người điều hành, hoặc thôi làm.
- /kick <player> [reason] ngắt kết nối một người chơi, người đó thấy lý do. /ban <player> [reason] còn từ chối họ cho tới khi có /pardon <player>.
- /whitelist on chỉ cho người chơi trong danh sách cho phép, và người điều hành, vào. /whitelist add, remove và list quản lý danh sách; /whitelist off lại cho mọi người vào.

Tên được so sánh không phân biệt chữ hoa chữ thường. Tên có khoảng trắng thì đặt trong dấu ngoặc kép: /kick "Bad Guy". Máy chủ giữ các danh sách trong thư mục trò chơi của nó, thành ops.ron, banned.ron và whitelist.ron. Bạn cũng có thể cho ai đó làm người điều hành bằng cách ghi ["name"] vào ops.ron khi máy chủ đang dừng.

Trên máy chủ khởi động với --auth hub, các danh sách giữ tài khoản chứ không phải tên: người điều hành vẫn là người điều hành sau khi đổi tên. Trên một **realm**, chủ realm quản lý thành viên và người điều hành từ thẻ Realms; ở đó, /op, /deop, /ban, /pardon và /whitelist chỉ trả lời như vậy. /kick vẫn có tác dụng.

## Những gì người chơi dùng chung

- **Thời gian và thời tiết** giống nhau cho mọi người. /time và /weather đổi chúng cho cả máy chủ.
- **Độ khó** thuộc về thế giới.
- **Chế độ chơi** thuộc về từng người chơi: /gamemode chỉ đổi của riêng bạn. Người chơi mới bắt đầu ở chế độ chơi của thế giới.
- **Ngủ**: đêm chỉ được bỏ qua khi mọi người chơi trực tuyến còn sống (trừ khán giả của một mini-game) cùng ngủ trên [[Bedroll|túi ngủ]]; trò chuyện đếm số người đang ngủ, và ai cũng có thể dậy trước buổi sáng bằng cách nhảy hoặc lén. Mỗi người chơi có điểm hồi sinh riêng.
- **Túi đồ, vị trí, kinh nghiệm và thành tựu** là của riêng từng người chơi, được thế giới giữ theo tên (hoặc theo tài khoản trên máy chủ yêu cầu tài khoản).
- **Đánh người chơi khác**: đòn đánh, mũi tên, tên nỏ và rìu ném làm người chơi khác bị thương, trừ khi luật thế giới *pvp* bị tắt (mặc định là bật).
- **Trò chuyện**: nhấn T, gõ, rồi nhấn Enter. Mọi người chơi trực tuyến đều đọc được; câu trả lời của một lệnh chỉ gửi cho người đã gõ nó.

Mỗi người chơi chọn tầm nhìn, từ 1 đến 64 chunk, trong Cài đặt > Hình ảnh hoặc bằng O và P. Máy chủ có thể cho ít hơn, tới mức --max-render-distance của nó, và thẻ Hình ảnh cho biết điều đó.

## Discord

Máy chủ Discord chính thức chỉ cách một cú nhấp, từ liên kết *discord* ở cuối menu chính. Khi Discord đang mở trên máy tính, hồ sơ của bạn ở đó cho thấy bạn đang chơi rustcraft, và bạn đang ở trong menu, chơi một mình, chơi nhiều người hay ở trên máy chủ chính thức. Để ẩn đi: **Cài đặt**, **Giao diện**, “Trạng thái Discord”.
