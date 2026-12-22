module: rustcraft:villages
# Dân làng và trao đổi

Mỗi ngôi làng có dân làng thuộc tám nghề: nông dân, thợ rèn, người vẽ bản đồ, ngư dân, người chăn cừu, thủ thư, thầy thuốc và thợ đá. Họ mua những gì bạn có nhiều bằng [[Coin|xu]], và bán thức ăn, dụng cụ, giáp, len, sách, thuốc, đá, cùng đường tới hầm ngục gần nhất.

## Cách trao đổi

- Dùng lên một dân làng (nhấp chuột phải) để mở các món họ chào.
- Mỗi lần trao đổi lấy cái giá từ túi đồ của bạn và đưa hàng cho bạn. Không đủ trả thì bị từ chối.
- Cửa sổ trao đổi đóng lại nếu bạn đi xa hơn **5 khối**.
- Lần trao đổi đầu tiên cho bạn thành tựu [[page:achievements|Giá phải chăng]].

### Xu

Xu là loại tiền duy nhất, và không chế tạo được. Hãy kiếm xu bằng cách bán đồ cho dân làng, hoặc đi tìm: rương xác tàu có 2 đến 9 xu trong một nửa trường hợp, rương kho báu chôn giấu 8 đến 24, và một món kho báu khi câu cá có thể là 4 xu. Xem [[guide:structures|công trình]] và [[guide:fishing|câu cá]].

### Hàng tồn và nhập hàng

Mỗi món chào có số lượng: số lần dân làng bán nó trong một ngày. Hết thì phải chờ. Mọi dân làng nhập lại toàn bộ hàng **lúc mặt trời mọc**. Số lượng tính riêng cho từng dân làng, nên hai thợ rèn bán được gấp đôi số kiếm.

### Cấp bậc

Dân làng được thêm kinh nghiệm sau mỗi lần trao đổi, nhiều hơn với các món ở cấp cao, và đi lên từ **Tập sự** tới Học việc, Thợ phụ, Chuyên gia và **Bậc thầy**. Mỗi cấp mở khóa các món của cấp đó: cửa sổ trao đổi cho thấy cấp của dân làng, kinh nghiệm của họ, và những món còn khóa. Thứ tự các món dưới đây là thứ tự cấp của chúng.

## Các món chào

{{table trading.offers | Bạn đưa | Bạn nhận | Mỗi ngày | Đường tới hầm ngục gần nhất}}

### Đường tới một hầm ngục

Món cuối cùng của người vẽ bản đồ không cho vật phẩm nào: họ nói cho bạn trong trò chuyện nơi có hầm ngục gần nhất, bất kể loại nào (tàn tích, hầm mộ hoặc thánh địa), tìm trong vòng 2048 khối. Câu trả lời nêu loại, khoảng cách, một trong tám hướng la bàn, và với hầm mộ và thánh địa thì cả số khối lên hoặc xuống. Ví dụ: *“Hầm ngục gần nhất là hầm mộ, cách 100 khối về phía bắc, sâu 40 khối”*.

Trong thế giới không có hầm ngục, câu trả lời là *“Thế giới này không có hầm ngục nào được biết”*. Đọc thêm về hầm ngục trong [[guide:structures|công trình]].

## Dân làng

- Ban ngày, dân làng đi loanh quanh nhà và nghỉ giữa các lần đi. **Ban đêm họ về nhà và ở yên đó.** Họ đi qua được cửa, và đứng yên khi đang trao đổi.
- Không gì làm dân làng bị thương: đòn đánh, mũi tên và thuốc ném đều không hề hấn. Kẻ thù phớt lờ dân làng và chỉ săn người chơi.

### Nghề và trạm làm việc

Mỗi ngôi nhà nhỏ hay lớn trong làng có một dân làng, sinh ra bên trong, cùng trạm làm việc của họ. Các nghề lần lượt theo thứ tự xây nhà. Mỗi nghề có trạm riêng: thùng ủ phân của nông dân, bàn rèn của thợ rèn, bàn hải đồ của người vẽ bản đồ, lò hun cá của ngư dân, khung dệt của người chăn cừu, bàn đọc của thủ thư, bàn thuốc của thầy thuốc và cưa đá của thợ đá. Các công trình khác, như lò rèn, kho thóc hay ruộng, không có dân làng.

### Một ngôi làng lớn lên

Ban ngày, hai dân làng ở gần nhau sinh một đứa con khi trong làng có một chiếc giường chưa có dân làng nào ở cạnh, mỗi người nhiều nhất hai ngày một lần. Đứa con sinh ra đã trưởng thành, cạnh chiếc giường trống, và nhận nghề của một trạm làm việc trong làng còn thiếu người, nếu không có thì theo nghề của bố hoặc mẹ. Hãy đặt thêm giường và trạm làm việc trong làng, và làng sẽ lớn lên.

## Bảng đơn hàng

Cạnh giếng của mỗi ngôi làng có một bảng đơn hàng. Dùng nó (nhấp chuột phải) để đọc ba đơn hàng trong ngày, nộp những đơn bạn đã hoàn thành, và xem danh tiếng của mình. Nhận một đơn bằng **/orders take <number>** khi đứng cạnh bảng; **/orders** liệt kê các đơn của bạn và **/orders drop <number>** bỏ một đơn. Bạn giữ nhiều nhất ba đơn.

- **Giao hàng**: mang hàng tới bảng, bảng sẽ nhận.
- **Hạ gục**: hạ các sinh vật thuộc một loài sau khi đã nhận đơn.
- **Khám phá**: đi tới một nơi, rồi quay lại. Trò chuyện báo cho bạn khi đã tới.

Đơn hàng trả xu và **danh tiếng**. Từ 15 danh tiếng, rồi từ 40, các bảng đăng những đơn lớn hơn, trả hậu hơn.
