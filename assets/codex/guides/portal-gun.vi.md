module: rustcraft:portals
# Súng cổng

[[PortalGun|Súng cổng]] mở hai cánh cổng, một xanh dương và một cam: đi vào cổng này là bạn ra ở cổng kia, giữ nguyên tốc độ, và bạn nhìn xuyên qua được chúng. Nút tấn công bắn cổng xanh, nút sử dụng bắn cổng cam.

{{recipe PortalGun}}

## Cổng mở ở đâu

Cổng rộng 2 khối và cao 3 khối, trên tường, sàn hoặc trần. 6 ô tường của nó phải là khối đặc trọn vẹn (không phải kính, lá cây hay tấm chống cổng), và không có gì đặc trong 6 ô phía trước. Cổng đóng lại nếu bức tường của nó thay đổi. Bắn lại một màu thì cổng màu đó dời đi.

## Bắn gần và bắn xa

- **Gần**: khối trong vòng 128 khối bị trúng ngay, đúng chỗ bạn nhắm.
- **Xa**: quá 128 khối, phát bắn bay tiếp, từ 0,4 đến 4 giây tùy quãng đường, tới bất cứ thứ gì bạn thấy: một ngọn núi ở chân trời, một hành tinh trên bầu trời, Trái Đất nhìn từ một mặt trăng. Ở nơi nó rơi xuống, nếu mặt bị trúng không đủ chỗ thì cổng nhảy sang sàn hoặc tường gần nhất trong vòng 8 khối. Khối đang nhắm được viền sáng trong phạm vi thế giới được tải quanh bạn.
- Phát bắn xa không mở được cổng thì nói vì sao ở phía trên thanh nhanh: nó đã cháy trong mặt trời, không đủ chỗ, thế giới ở đó chưa sẵn sàng, nơi đó được bảo vệ, hoặc súng hết lượt nạp.

## Lượt nạp

Ở chế độ sinh tồn, mỗi phát bắn xa tốn một lượt nạp của súng; bắn gần thì miễn phí, và ở chế độ sáng tạo thì phát nào cũng miễn phí.

- Súng chứa 8 lượt, hiện bằng thanh bên dưới nó trong ô và trong chú thích. Súng vừa làm xong thì chưa có lượt nào.
- Để nạp, hãy bắn vào một viên [[Battery|pin]] trong tầm tay: súng cắm vào và lấy bao nhiêu lượt mà năng lượng của pin trả nổi, 50 kJ mỗi lượt, và không mở cổng ở đó. Một viên pin đầy nạp đầy một khẩu súng rỗng. Xem [[guide:electricity|điện]] để biết cách sạc pin.
- Các lượt nạp ở lại trong súng, dù nó đi đâu, và được lưu cùng nó.

## Giữa các thế giới

Cổng có thể đứng ở một thế giới khác với cổng kia: trên một hành tinh và trên Trái Đất, trên Mặt Trăng và trên các hành tinh của bầu trời nơi đó. Qua nó bạn thấy thế giới kia đúng như ở đó, bầu trời, mặt trời và màn đêm của nó, và bạn bước qua để vào đó, chịu trọng lượng và không khí của nó. Sinh vật và vật phẩm rơi cũng đi qua được; phương tiện thì dừng lại ở bức tường của cổng. Mặt đất quanh các cổng của bạn vẫn được tải khi bạn đi vắng.

## Nên biết

- Phát bắn xa của người chơi không phải người điều hành thì không mở cổng trong vòng 16 khối quanh điểm hồi sinh của máy chủ.
- Trò chơi nào chỉ cho người chơi xây trong khu của mình thì cũng giữ các phát bắn xa ở trong đó.
- Bắn xa được tới đâu là do luật *portal_gun_reach* của */gamerule* (0, mặc định, là không giới hạn; 128 là chỉ bắn gần), trong [[guide:commands|lệnh]]. Các trò chơi của mạng chính thức giữ súng ở tầm gần, trừ khi trò chơi quy định khác.
