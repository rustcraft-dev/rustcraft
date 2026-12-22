module: rustcraft:electricity
# Điện

Điện mang năng lượng từ những máy tạo ra nó tới những máy dùng nó. Hãy đốt nhiên liệu trong [[CombustionGenerator|máy phát đốt]], hoặc lấy điện từ mặt trời, gió, nước và giông bão; kéo [[PowerCable|cáp điện]] tới các máy của bạn; giữ phần còn dư trong [[Battery|pin]]. Có điện, [[InductionFurnace|lò cảm ứng]] nung mà không cần nhiên liệu riêng, [[Drill|máy khoan]] đào một giếng xuống tận đáy thế giới, và [[TeslaCoil|cuộn Tesla]] canh căn cứ của bạn ban đêm.

Công suất được tính bằng watt (W): thứ một máy tạo ra hoặc dùng mỗi giây. Năng lượng được tính bằng joule (J): thứ một viên pin chứa. Giá trị lớn có thêm tiền tố: 1 kW là 1000 W, 1 kJ là 1000 J. Một máy 1 kW chạy trong một giây dùng 1 kJ.

Hầu hết các máy được làm từ [[CopperCoil|cuộn đồng]], tám sợi dây đồng quấn quanh một thỏi sắt.

{{recipe CopperCoil}}

## Mạng điện

- Các khối điện chạm mặt vào nhau thì được nối: cáp với cáp, cáp với máy, máy với máy. Không có chiều nào để mà lắp sai.
- Tất cả các khối nối với nhau tạo thành một mạng. Ở mỗi thời điểm, mạng chia những gì các máy phát tạo ra cho các máy tiêu thụ.
- Mặt trời, gió và nước cấp trước, miễn phí. Máy phát đốt chỉ đốt cho phần còn thiếu, và để sạc pin.
- Những gì các máy tiêu thụ không dùng thì sạc vào pin. Khi máy phát không đủ, pin bù phần thiếu.
- Khi cả pin cũng không bù nổi, mọi máy tiêu thụ nhận cùng một tỉ lệ so với mức chúng yêu cầu, và chạy chậm đi bấy nhiêu: mạng bị *thiếu điện*.
- Năng lượng miễn phí mà không máy nào dùng và không pin nào nhận thì mất đi: tua bin vẫn quay như thường.
- Cáp phát sáng khi mạng của nó đang truyền năng lượng.
- Một mạng có thể rất lớn, nhưng không vô tận: quá 32.768 khối thì không có gì truyền trong đó nữa.
- Không có gì nổ, cháy hay hỏng vì đấu dây sai.

{{recipe PowerCable}}

## Máy phát

### Máy phát đốt

[[CombustionGenerator]] (1,5 kW): đốt mọi nhiên liệu của lò nung. Mở nó (nút phải) và đặt nhiên liệu vào ô, hoặc để một [[Funnel|phễu]] ở bên cạnh nạp cho nó; phễu ở phía trên thì không cho nó gì. Một nhiên liệu cho 20 J với mỗi nhịp nó cháy được trong lò nung: một cục [[Coal|than đá]] chứa 32 kJ, khoảng 21 giây ở công suất tối đa. Máy phát chỉ đốt cho phần năng lượng mạng của nó dùng, nên một cục than nung được số vật phẩm trong lò cảm ứng bằng trong lò nung (8), chỉ là nhanh hơn. Nó phát sáng và bốc khói khi cháy.

{{recipe CombustionGenerator}}

### Tấm pin mặt trời

[[SolarPanel]] (150 W): tạo điện từ ánh sáng ban ngày: đủ công suất vào buổi trưa, ít hơn vào buổi sáng và buổi tối, không gì cả vào ban đêm. Mưa làm nó giảm một nửa, giông bão chỉ còn một phần tư. Nó cần bầu trời trống: không có khối nào phía trên, kể cả kính. Nó kiểm tra bầu trời mỗi 5 giây. Sáu tấm chạy được một lò cảm ứng vào buổi trưa.

Trong [[guide:space|Hư Không]], trên y 1 500, nắng mạnh nhất: một tấm thấy được bầu trời cho gấp đôi công suất buổi trưa, 300 W, trong mọi thời tiết, miễn là không có hành tinh nào che nó. Gần Mặt Trời nó cho nhiều hơn, xa thì ít hơn.

{{recipe SolarPanel}}

### Tua bin gió

[[WindTurbine]] (1,2 kW): tạo điện từ gió, và gió mạnh dần theo độ cao: không có gì ở mực nước biển (y 62) hoặc thấp hơn, đủ công suất ở 64 khối trên mực nước biển (y 126) và cao hơn, một nửa ở giữa chừng. Thời tiết quyết định nó nhận được bao nhiêu ở đó: 60% công suất khi trời quang, 90% khi mưa, 120% khi giông bão. Những đợt gió chậm làm mức đó lên xuống 20% trong nửa phút.

Cánh quạt của nó quay trước mặt đã hướng về bạn khi bạn đặt nó: một cái đĩa bán kính 3 khối, ngang 7 khối trừ các góc, quanh ô phía trước mặt đó. Hãy giữ cái đĩa ấy trống khối, và không chạm đĩa của tua bin khác: hai tua bin cạnh nhau cần cách nhau 7 khối. Nếu không, cánh quạt không quay được: tua bin chỉ lộ cái trục, không tạo ra gì và báo *Bị chặn*. Nó kiểm tra đĩa của mình mỗi 2 giây.

{{recipe WindTurbine}}

### Bánh xe nước

[[WaterWheel]] (tới 1,28 kW): tạo điện từ nước chuyển động. Trục của nó chỉ về chỗ bạn đứng khi đặt nó, và bánh xe, rộng 3 khối, nằm vuông góc với trục đó: các mái chèo nhúng vào 8 ô quanh khối bánh xe, trong mặt phẳng của bánh xe. Mỗi ô có nước chảy được một điểm, mỗi ô có nước đổ xuống được hai điểm; nước đứng, tức là nguồn nước, không được điểm nào. Một điểm cho 80 W, nên nước đổ ở cả tám ô cho 1,28 kW. Nó kiểm tra nước mỗi 2 giây.

{{recipe WaterWheel}}

### Cột thu lôi

[[LightningRod]] (500 kJ mỗi tia sét): bắt sét. Trong giông bão, tia sét nào sắp đánh xuống trong vòng 64 khối quanh một cột thấy được bầu trời thì sẽ đánh vào cột gần nhất như vậy (xem [[guide:weather|thời tiết]]). 500 kJ của nó vào ngay các pin trong mạng của cột, vượt cả mức 2 kW mà pin thường nhận, tới mức chúng chứa được; phần còn lại mất đi. Một tia sét nạp đầy một viên pin và một phần tư viên nữa: hãy nối mỗi cột với hai viên. Cột nóng rực trong 5 giây sau khi bị đánh. Cột có khối phía trên, hoặc đang nhận tín hiệu, thì không bắt được gì.

{{recipe LightningRod}}

## Lưu trữ

[[Battery]] (400 kJ): nhận và cho tới 2 kW. Mặt trước cho thấy nó đầy đến đâu, bằng bốn vạch. Khi đầy, nó chạy một lò cảm ứng trong khoảng 8 phút. Bị phá thì nó mất hết điện đã nạp.

{{recipe Battery}}

## Các máy

### Lò cảm ứng

[[InductionFurnace]] (800 W): lò nung không cần nhiên liệu. Đủ điện, nó nung một vật phẩm trong 5 giây với 4 kJ, nhanh gấp đôi lò nung; thiếu điện thì nó chậm lại. Màn hình của nó giống lò nung, với đồng hồ năng lượng ở chỗ của nhiên liệu. Phễu phía trên nạp đồ cho nó và phễu phía dưới lấy đồ ra, như với lò nung; phễu ở bên cạnh thì không cho nó gì. Nó phát sáng khi chạy.

{{recipe InductionFurnace}}

### Máy khoan

[[Drill]] (2 kW): đào cột 3×3 bên dưới nó, từng lớp một, xuống tận đáy thế giới. Ở mỗi lớp nó đào tám ô quanh ô giữa trước, từ phía bắc theo chiều kim đồng hồ, rồi đến ô giữa, nơi nó đặt một đoạn ống khoan trước khi xuống tiếp. Một khối tốn 1 kJ, cộng 1,5 kJ cho mỗi điểm độ cứng: đất 1,75 kJ, đá 3,25 kJ, một giây rưỡi ở công suất tối đa. Một lớp đá mất khoảng 15 giây.

Những gì nó đào được thì vào thùng chứa trên đầu máy khoan, không có thì vào thùng ở bên cạnh: bắc, đông, nam, rồi tây. Không có thùng nào ở đó thì đồ rơi trên đầu máy khoan. Phá máy khoan thì ống của nó mất theo; ống không có vật phẩm và không rơi ra gì.

Nó không bao giờ đào một lớp mà nó không đào trọn được. Nó dừng lại và nói vì sao:

- khi các thùng chứa đều đầy: *Đầy*;
- khi gặp nước, dung nham, hoặc một khối ngập nước: *Bị ngập*;
- khi gặp khối không gì phá được, như đá nền hoặc hắc diện thạch: *Khối không phá được*;
- khi gặp khối đang chứa đồ, như rương, lò nung hoặc máy điện: *Chạm vào thùng chứa*;
- khi gặp nơi không vụ nổ nào được phá, như vùng được một mod bảo vệ, một cánh cổng, hoặc bất cứ đâu trong thế giới mà vụ nổ không phá khối: *Được che chắn*;
- khi tới đáy thế giới: *Đã chạm đáy*.

Người điều hành có thể cấm máy khoan: trong thế giới tắt luật *drilling* (*/gamerule drilling false*), máy khoan không đào gì và không đòi điện: *Bị luật cấm*.

{{recipe Drill}}

### Cuộn Tesla

[[TeslaCoil]] (2 kW): canh giữ căn cứ. Nó tích một lượng 2 kJ, mất một giây từ lúc cạn. Nhiều nhất mỗi giây một lần, khi đã tích đủ, nó phóng vào sinh vật thù địch gần nhất nó thấy trong vòng 8 khối quanh đỉnh: một tia điện gây 6 sát thương (3 trái tim) và một cú đẩy nhẹ, tiêu hết lượng đã tích. Nó không bao giờ phóng vào người chơi, dân làng, sinh vật đã thuần, trùm hay kẻ canh giữ.

{{recipe TeslaCoil}}

## Đưa điện đi xa

### Cột điện và dây trên không

[[PowerPole|Cột điện]] dẫn điện như cáp, và mắc được dây trên không. Cầm một [[WireSpool|cuộn dây]] và dùng nó lên một cột, rồi lên một cột khác: một sợi dây treo giữa hai cột và nối mạng của chúng như thể chúng chạm nhau. Mỗi đường dây tốn một cuộn.

- Hai cột cách nhau tối đa 32 khối, không có gì đặc chắn đường dây.
- Một cột mắc tối đa 4 đường dây. Hai cột chạm nhau thì đã được nối sẵn.
- Dùng một cuộn dây lên hai cột đã có dây nối thì dây hạ xuống: bạn nhận lại cuộn của nó.
- Phá một cột thì các đường dây của nó rơi xuống, mỗi đường rơi ra cuộn dây của mình.
- Đường dây chỉ dẫn điện khi chunk của cả hai cột được tải.

{{recipe PowerPole}}

{{recipe WireSpool}}

### Cầu dao

[[Breaker]] dẫn điện như cáp khi nó đóng. Dùng nó (nút phải) để mở hoặc đóng. Tín hiệu mở nó chừng nào còn tín hiệu; hết tín hiệu nó tự đóng lại, trừ khi bạn đã mở nó bằng tay. Khi tín hiệu đang giữ nó mở, dùng nó chỉ hủy lần mở bằng tay. Cầu dao mở không nối gì: nó cắt mạng làm đôi, và mỗi bên tự chạy riêng. Đặt một cái giữa một phần căn cứ và phần còn lại, thêm một cần gạt bên cạnh, là tắt được phần đó.

{{recipe Breaker}}

## Tín hiệu

Điện và tín hiệu phối hợp với nhau:

- Máy phát hay máy nào nhận tín hiệu thì dừng: máy phát đốt ngừng đốt, tấm pin, tua bin hay bánh xe không tạo ra gì, cột thu lôi không bắt sét, lò cảm ứng ngừng nung, máy khoan ngừng đào, cuộn Tesla ngừng tích điện và phóng. Một [[Lever|cần gạt]] cạnh máy phát sẽ tắt nó.
- Cầu dao nhận tín hiệu thì mở.
- Pin thì không dừng. Một [[Gauge|đồng hồ tín hiệu]] có pin phía sau đọc được pin đầy đến đâu, như khi nó đọc rương: 0 khi cạn, tới 15 khi đầy.

## Đồng hồ vạn năng

Cầm [[Multimeter]] và nhắm vào một khối điện trong tầm với: một thẻ ở góc trên bên phải cho biết nó đọc được gì.

- Máy đó: nó là gì, đang làm gì, công suất nó cho (+) hoặc nhận (-), và năng lượng nó chứa.
- Mạng của nó: công suất được tạo ra, được yêu cầu và đã cấp, năng lượng đã trữ trên tổng sức chứa của các pin, mức đáp ứng (phần đã cấp so với phần được yêu cầu), và có bao nhiêu máy sản xuất, lưu trữ, tiêu thụ và dẫn điện.
- Biểu đồ của 30 giây gần nhất: các cột là lượng đã tạo ra, các vạch là lượng được yêu cầu.

{{recipe Multimeter}}

## Trên phương tiện

[[guide:vehicles|Phương tiện]] có mạng điện của riêng nó. Các khối điện của nó chạm nhau thì được nối như trong thế giới, và chạy trong lúc nó đi trên nước, lăn bánh hoặc bay: cáp, cầu dao, pin, tấm pin mặt trời, máy phát đốt, và các bộ phận bên dưới. Mạng của một phương tiện không bao giờ nối với mạng của thế giới, cũng không nối với mạng của phương tiện khác, kể cả khi cáp của chúng chạm nhau: chỉ phích cắm tàu đưa điện qua được, một chiều, từ bờ lên tàu.

- Tua bin gió, bánh xe nước, cột thu lôi, máy khoan, cuộn Tesla, lò cảm ứng, máy tái tạo khí và ổ cắm bờ cần thế giới quanh chúng: trên phương tiện chúng không làm gì và báo *Không dùng trên phương tiện*. Cuộn dây cũng không mắc được dây ở đó.
- Tấm pin mặt trời trên phương tiện cần bầu trời phía trên, cả trên phương tiện lẫn trong thế giới. Nó cho ít hơn khi phương tiện nghiêng, và không gì cả khi lật ngược; trong Hư Không, nó cho gấp đôi công suất buổi trưa, dù phương tiện quay hướng nào, và không gì cả trong bóng của một hành tinh.
- [[CombustionGenerator|Máy phát đốt]] trên phương tiện đốt bình nhiên liệu của phương tiện, thứ nhiên liệu của các động cơ, chứ không có ô riêng: dùng nhiên liệu lên nó (nút phải) là đổ vào bình, như với động cơ. Khi phương tiện được lái ở chế độ Sáng tạo thì nó không đốt gì.
- Pin trên phương tiện giữ nguyên điện khi thế giới được lưu, và viên pin bị văng ra trong một vụ va chạm vẫn giữ điện của mình.
- Phương tiện nằm hẳn ở nơi thế giới không được tải thì đứng yên, mạng điện của nó cũng vậy.

### Động cơ điện

[[ElectricMotor]] (1 kW): quay chân vịt và bánh xe như [[VehicleEngine|động cơ]], bằng điện trên phương tiện thay cho nhiên liệu. Nó lấy đúng mức mà việc lái đòi hỏi, tới 1 kW, và không lấy gì khi nghỉ hoặc khi phanh giữ bánh; ở công suất tối đa nó khỏe bằng một động cơ. Thiếu điện, nó yếu đi bấy nhiêu. Động cơ và động cơ điện góp chung sức: động cơ cấp trước, động cơ điện lo phần còn lại. Chân vịt trong Hư Không, nơi không có gì để đẩy vào, thì không đòi gì.

{{recipe ElectricMotor}}

### Động cơ ion

[[IonThruster]] (3 kW): đẩy phương tiện đi ngược hướng miệng phun chỉ bằng điện, khỏe bằng một phần ba [[VehicleThruster|động cơ đẩy]], không đốt nhiên liệu cũng không đốt ergol, và không cần không khí: nó đẩy trong Hư Không như trên mặt đất. Nó lấy bao nhiêu trong 3 kW của mình là tùy mức ga; thiếu điện thì nó đẩy yếu hơn. Vì yếu, nó dành cho việc bay đường dài trong Hư Không không tốn ergol, nhờ nắng trên các tấm pin: việc cất cánh hãy để cho [[RocketNozzle|miệng phun tên lửa]]. Luồng phun của nó sáng màu xanh lơ khi đẩy.

{{recipe IonThruster}}

### Phích cắm tàu và ổ cắm bờ

[[ShipPlug|Phích cắm tàu]] trên một phương tiện sạc cho nó từ [[ShoreSocket|ổ cắm bờ]] đứng trong thế giới, trên một mạng của bờ: bến tàu, bãi đáp, nhà ga.

- Đặt ổ cắm ở nơi tàu đậu, trên mạng của bờ, và đặt phích trên tàu ở chỗ mặt trước của nó tựa vào ổ khi tàu đã neo. Phích đặt áp vào một khối thì quay lưng về khối đó; ổ cắm thì quay về phía bạn khi bạn đặt nó.
- Phích được cắm khi phương tiện của nó đứng yên: đã thả neo, hoặc chậm hơn nửa khối mỗi giây. Đã cắm rồi thì nó chỉ rút ra khi quá một khối mỗi giây. Khi rút ra, nó báo *Đã rút điện*.
- Điện chỉ đi một chiều, từ bờ lên tàu: ổ cắm lấy tới 4 kW từ mạng của nó, và phích đưa cho pin và máy trên tàu như một máy phát, qua một bộ đệm 8 kJ. Trên tàu, nó đứng sau mặt trời và trước lúc các máy phát đốt bình nhiên liệu. Không có gì sinh ra hay mất đi dọc đường. Tàu đã đầy pin thì không lấy gì: ổ cắm báo *Đầy*.
- Một ổ cắm cấp cho một phích. Mặt trước của chúng sáng lên, kèm một tiếng tách, khi năng lượng đang truyền. Đã rút ra, phích vẫn cho hết phần còn trong bộ đệm.

{{recipe ShipPlug}}

{{recipe ShoreSocket}}

### Khi cầm lái

Khi bạn lái một phương tiện có pin, dòng chữ phía trên thanh nhanh có thêm mức điện của chúng, tính gộp tất cả, hoặc báo rằng đã hết pin. Có động cơ điện hoặc động cơ ion trên phương tiện, nó báo *Thiếu điện* khi chúng nhận chưa tới một nửa mức yêu cầu: pin sắp cạn.

[[Multimeter|Đồng hồ vạn năng]] đọc các khối của phương tiện như các khối của thế giới: nhắm vào một khối trong tầm với, từ trên phương tiện hoặc từ bên cạnh nó.

## Máy nói gì

| Trạng thái | Ý nghĩa |
|---|---|
| Đang chạy | Nó đang hoạt động: máy phát cấp điện, máy tiêu thụ nhận đủ mọi thứ nó yêu cầu, cáp hoặc cầu dao đang dẫn năng lượng. |
| Nghỉ | Nó không có việc gì: không có gì để nung, cuộn Tesla đã tích đủ và đang chờ, máy phát mà không ai cần điện, pin không nhận cũng không cho, cột thu lôi đang đợi sét. |
| Thiếu điện | Máy nhận ít hơn mức nó yêu cầu, và chạy chậm đi bấy nhiêu. |
| Bị tín hiệu dừng | Nó đang nhận tín hiệu. |
| Hết nhiên liệu | Máy phát đốt không có gì để đốt. |
| Không thấy trời | Tấm pin mặt trời hoặc cột thu lôi có khối phía trên. |
| Ban đêm | Tấm pin mặt trời vào ban đêm. |
| Không có gió | Tua bin gió ở mực nước biển hoặc thấp hơn. |
| Bị chặn | Tua bin gió có khối trong đĩa của nó, hoặc chạm đĩa của tua bin khác. |
| Không có nước | Bánh xe nước không có nước chảy hay nước đổ quanh trục. |
| Đầy | Pin đã chứa hết mức; máy khoan có các thùng chứa đều đầy; [[AirRegenerator|máy tái tạo khí]] có căn phòng đã đầy không khí; [[ShoreSocket|ổ cắm bờ]] có con tàu không nhận thêm nữa. |
| Bị ngập | Máy khoan gặp nước, dung nham hoặc một khối ngập nước. |
| Khối không phá được | Máy khoan gặp khối không gì phá được. |
| Chạm vào thùng chứa | Máy khoan gặp khối đang chứa đồ. |
| Được che chắn | Máy khoan gặp nơi không vụ nổ nào được phá. |
| Đã chạm đáy | Máy khoan ở đáy thế giới. |
| Đang sạc | Pin đang nhận năng lượng. |
| Đang xả | Pin đang cho năng lượng. |
| Mở | Cầu dao đang mở. |
| Chưa nối | Nó không chạm khối điện nào khác. |
| Mạng quá lớn | Mạng của nó vượt giới hạn: không có gì truyền. |
| Không dùng trên phương tiện | Tua bin gió, bánh xe nước, cột thu lôi, máy khoan, cuộn Tesla, lò cảm ứng, máy tái tạo khí hoặc ổ cắm bờ đặt trên phương tiện: nó cần thế giới quanh mình, và ở đó không làm gì. |
| Bị luật cấm | Máy khoan trong thế giới tắt luật *drilling*. |
| Chưa kín | [[AirRegenerator|Máy tái tạo khí]] không thổi vào căn phòng kín nào: bị bịt tường, ở ngoài trời, hoặc trong phòng có lỗ hở. Nó không đòi điện. |
| Chỉ trên phương tiện | [[ShipPlug|Phích cắm tàu]], [[ElectricMotor|động cơ điện]] hoặc [[IonThruster|động cơ ion]] đặt trong thế giới: nó chỉ hoạt động trên phương tiện, và ở đây không làm gì. |
| Đã rút điện | [[ShipPlug|Phích cắm tàu]] có mặt trước không tựa vào [[ShoreSocket|ổ cắm bờ]] nào, hoặc ổ cắm không có phích nào tựa vào. Phích chỉ được cắm khi phương tiện của nó đứng yên: đã thả neo, hoặc gần như bất động. |

## Nên biết

- Chỉ các khối trong chunk được tải mới tham gia: mạng lan vào một chunk chưa tải thì chạy mà không có những gì ở đó.
- Nước chảy và dung nham không bao giờ cuốn trôi khối điện hay ống của máy khoan: chúng dừng lại như gặp một bức tường.
