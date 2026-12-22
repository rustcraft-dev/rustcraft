# Chế độ Kiến trúc sư

Chế độ Kiến trúc sư nhào nặn thế giới bằng những nét lớn: một cái sàn, một bức tường, một hộp đá, một mái vòm kính, một cái lỗ xuyên đồi, một công trình được sao chép rồi đặt lại ở xa hơn. Nó dành cho **người điều hành** ở chế độ **Sáng tạo**: trong chơi đơn, đó là bạn. Nhấn **Tab** để bật và tắt; một bảng ở góc trên bên trái hiện các tùy chọn và phím của nó.

Khi nó bật, các nút chuột dùng để vẽ thay vì phá và đặt, và tầm với rất xa: khoảng 128 khối.

## Vẽ một hộp

- **Nhấp chuột phải hai lần** để xây. Cú nhấp đầu bắt đầu ở mặt bạn nhắm; di chuyển tâm ngắm thì hộp lớn dần trên mặt phẳng đó, màu xanh lá; cú nhấp thứ hai đặt nó, bằng khối trên tay bạn.
- **Nhấp chuột trái hai lần** để khoét, màu đỏ: các khối trong hộp thành không khí.
- **Alt và hai cú nhấp** để chọn, màu xanh dương, mà không thay đổi gì.
- Giữa hai cú nhấp, **con lăn** làm hộp dày thêm: lăn lên thì công trình cao hơn hoặc khoét sâu hơn, lăn xuống thì ngược lại. Kèm **Ctrl**, mỗi nấc đi 8 khối.
- Nút còn lại bỏ hình đang vẽ.

Dưới tâm ngắm, kích thước của hộp và số khối của nó hiện ra khi bạn vẽ. Một lần sửa chứa nhiều nhất 2.097.152 khối: hộp lớn hơn hiện màu đỏ và bị từ chối.

## Vùng chọn

Hộp vẽ sau cùng là vùng chọn, có viền xanh dương. Nhắm vào một cạnh của nó và xoay con lăn: cạnh đó được đẩy ra hoặc kéo vào, và một dấu chữ thập đánh dấu nó. Sau đó, với **Alt** và một chữ cái:

- **Alt+F** lấp đầy nó bằng khối trên tay, **Alt+D** (hoặc **Delete**) dọn trống nó.
- **Alt+R** thay, bên trong nó, mọi khối giống khối bạn nhắm bằng khối trên tay, hoặc bằng không khí khi tay không cầm gì.
- **Alt+C** sao chép nó, **Alt+X** cắt nó, **Alt+V** dán: bản sao đi theo tâm ngắm của bạn, màu cam, con lăn xoay nó từng góc phần tư, nhấp chuột phải đặt nó xuống, bao nhiêu lần tùy ý, và nhấp chuột trái kết thúc việc dán.
- **Alt+E** xếp chồng nó: các bản sao nối hàng theo hướng bạn nhìn, con lăn đếm số bản (tối đa 64) và nhấp chuột phải đặt chúng xuống. Một bức tường dài thêm, một tòa tháp cao hơn, một hàng cột.
- **Alt+Q** bỏ chọn.

Các chữ cái là chữ in trên bàn phím của bạn: trên bàn phím AZERTY, **Alt+Z** là phím có chữ Z.

## Hình, kiểu lấp và mặt nạ

- **Alt+S** đổi hình được vẽ trong hộp: hộp, hình trụ đứng, hoặc hình cầu. Hình vẽ hiện các vòng của nó.
- **Alt+H** đổi kiểu lấp: đặc, rỗng (vỏ dày một khối), tường (không sàn và không trần) hoặc cạnh (một bộ khung).
- **Alt+M** đổi mặt nạ: đè lên mọi thứ, chỉ trong không khí (thứ đang có thì ở lại), hoặc chỉ đè lên khối (không khí vẫn là không khí: một ngọn đồi khoác lớp đá khác).
- **Alt+B** trộn ngẫu nhiên mọi khối trên thanh nhanh, để có mặt đất bằng đá và sỏi hay bức tường gạch cũ kỹ.
- **Alt+A** chọn xem khi dán có đặt cả không khí hay không, làm trống những gì nó phủ lên (bản sao chính xác, mặc định), hoặc để nguyên những gì ở đó.

Khoét và dọn thì theo hình dạng nhưng luôn làm trống toàn bộ hình.

## Bản thiết kế

Bản thiết kế là một công trình được giữ trong tệp của riêng bạn, đặt lại được trong bất kỳ thế giới nào khác: một thế giới khác của bạn, hoặc một máy chủ nơi bạn là người điều hành.

- Chọn công trình (**Alt** và hai cú nhấp), rồi **Alt+P** mở các bản thiết kế của bạn. Gõ một cái tên và nhấn **Enter**: vùng chọn được lưu y nguyên, các khối giữ hướng của chúng, cả không khí nữa. Những gì đã sao chép không thay đổi.
- Trong thế giới khác, **Alt+P**, rồi **Đặt** cạnh một bản thiết kế: nó đi theo tâm ngắm, màu cam, như khi dán, con lăn xoay nó và nhấp chuột phải đặt nó xuống, bao nhiêu lần tùy ý. **Alt+Z** hoàn tác nó.
- Bản thiết kế là một tệp trong thư mục *blueprints* của thư mục trò chơi, tên của nó là tên tệp: chép tệp để chia sẻ với bạn bè, họ đặt vào thư mục của mình. Nó cũng là một bản đồ đã lưu, mà một gói có thể đặt ra từ thư mục *maps* của gói.
- Những khối mà thế giới bạn đặt vào không có (của một gói nó thiếu) thì để trống, và trò chơi nêu tên chúng. Rương được đặt xuống rỗng, và không gì ngoài khối được giữ lại.

**Xóa** hỏi lại trước khi bỏ hẳn một bản thiết kế.

## Hoàn tác và làm lại

**Alt+Z** hoàn tác lần sửa cuối của bạn, **Alt+Y** làm lại nó. Máy chủ giữ 32 lần sửa cuối của bạn khi bạn còn ở trong thế giới; mỗi người điều hành chỉ hoàn tác được của mình. Một lần sửa lớn được đặt xuống trong vài giây: bảng cho biết nó đã đi tới đâu, và các thao tác kế tiếp của bạn chờ nó xong.

## Trong trò chuyện

- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape]* lấp đầy hộp giữa hai góc: *~* là vị trí của chính bạn, *~3* là cách đó ba khối. *air* dọn trống nó. Ví dụ: */fill ~ ~-1 ~ ~10 ~-1 ~10 stone*.
- */undo* và */redo* hoàn tác và làm lại, như **Alt+Z** và **Alt+Y**.

Xem [[guide:commands|lệnh]] để biết các lệnh khác.
