# Ngày, đêm và thời tiết

Một ngày trong rustcraft dài 20 phút: 10 phút đêm, rồi 10 phút ngày. Thỉnh thoảng trời kéo mây, đổ mưa hoặc nổi giông bão.

## Một ngày

Chu kỳ bắt đầu lúc hoàng hôn:

| Thời điểm trong chu kỳ | Điều gì xảy ra |
|---|---|
| 0 phút | Hoàng hôn: đêm bắt đầu |
| 5 phút | Nửa đêm |
| 10 phút | Bình minh: ngày bắt đầu |
| 15 phút | Buổi trưa |
| 20 phút | Lại hoàng hôn |

Thế giới mới bắt đầu 75 giây sau bình minh, nên ngày đầu tiên cho bạn chưa tới 9 phút trước khi trời tối. Xem [[guide:first-day|ngày đầu tiên của bạn]].

Trên một thế giới tròn, mỗi nơi có giờ riêng, như trên Trái Đất thật: khi chỗ bạn đứng là buổi trưa thì bên kia hành tinh là nửa đêm, và càng đi về phía đông mặt trời càng mọc sớm. Đêm xuống theo giờ của từng nơi, với sinh vật thù địch, giường, dân làng và máy móc cũng vậy. Gần hai cực, mặt trời ở thấp suốt ngày. Từ ngoài không gian, bạn thấy nửa ngày và nửa đêm của hành tinh.

## Khi nào sinh vật thù địch xuất hiện

Sinh vật thù địch cần một chỗ tối để xuất hiện:

- dưới trời trống, chỉ vào ban đêm;
- dưới mái che hoặc dưới lòng đất, vào mọi lúc trong ngày;
- và không bao giờ khi có nguồn sáng ([[Torch]], đèn lồng, lửa trại, lò nung đang cháy, lửa, dung nham…) trong vòng 8 khối theo mỗi trục.

Ban đêm, [[mob:Stumpling]] xuất hiện trên cỏ, và trong rừng thì một nửa trong số đó là [[mob:Bramble]]. Trên y 110, một nửa số sinh vật ban đêm là [[mob:GustOwl]]. [[mob:Drowner]] không cần bóng tối: chúng trồi lên từ vùng nước sâu ít nhất 3 khối, ban đêm nhiều gấp đôi. Lúc bình minh, [[mob:Stumpling]] chìm trở lại vào lòng đất. Các sinh vật thù địch khác ở lại cho tới khi bị giết hoặc bạn đi xa (96 khối).

Sống sót từ phút đầu tiên của đêm tới bình minh thì đạt được *Vẫn còn đây lúc bình minh*, nhưng ngủ qua đêm thì không tính.

## Ngủ

Dùng [[Bedroll]] để biến nó thành điểm hồi sinh của bạn, vào bất cứ lúc nào trong ngày. Dùng vào ban đêm thì bạn cũng ngủ luôn. Khi mọi người chơi trực tuyến đều đã ngủ, đêm kết thúc ngay và mặt trời mọc.

{{recipe Bedroll}}

Len màu nào cũng làm được túi ngủ, và túi mang màu đó.

## Thời tiết

Thế giới mới bắt đầu với trời quang. Sau đó thời tiết tự thay đổi:

| Thời tiết | Kéo dài | Tiếp theo |
|---|---|---|
| Trời quang | 10 đến 100 phút | Mưa (2 trên 3) hoặc giông bão (1 trên 3) |
| Mưa | 5 đến 15 phút | Trời quang |
| Giông bão | 5 đến 15 phút | Trời quang |

### Sét

Trong giông bão, sét đánh mỗi 3 đến 15 giây, cách một người chơi từ 16 đến 160 khối. Có thể thấy và nghe nó từ xa tới 1500 khối. Sét chủ yếu để nhìn và nghe: nó không đốt cháy gì cả. Nhưng nó tìm người đang lượn bằng [[Elytra]] dưới trời trống, một trên bốn tia: tia sét đốt mất hai trái tim, và nếu bạn sống sót thì đôi cánh biến thành [[StormWings]], đã nạp đầy. Giông bão cũng nạp cho Cánh Bão Tố bạn đang đeo, đầy trong tám giây.

### Mưa và tuyết

{{table weather.precipitation | Tuyết rơi thay cho mưa ở {biomes}. | Không có gì rơi ở {biomes}. | Ở mọi nơi khác trời mưa, và mưa chuyển thành tuyết khi lên trên khoảng y 122, trên các đỉnh núi cao. | và}}

Mưa hay tuyết chỉ là vẻ ngoài của thời tiết. Tác dụng của nó giống nhau ở mọi quần xã, kể cả sa mạc, ở bất cứ đâu một khối chỉ có bầu trời phía trên.

### Trên biển

Sóng biển khơi lớn theo thời tiết: êm khi trời quang, cao hơn khi mưa, tới một khối rưỡi khi giông bão. Gió cũng mạnh lên, và thuyền chòng chành dữ dội nhưng vẫn lái được. Gần bờ thì nước lặng hơn. Xem [[guide:seas|biển và đảo]].

### Mưa làm gì

Dưới trời trống, khi mưa hoặc giông bão:

- nó dập lửa trên người chơi đang cháy, trừ khi bạn vẫn còn trong dung nham;
- nó dập các khối lửa;
- nó tưới cây trồng, khiến chúng lớn nhanh gấp đôi, như khi có nước trong vòng 4 khối. Có cả hai cũng không nhanh hơn. Xem [[guide:farming|trồng trọt]];
- nó giết [[mob:Cinderling]], và khi đó chúng không rơi ra gì;
- nó làm đầy [[RainCistern]]. Dùng [[Bucket]] lên một cái đã đầy để có [[WaterBucket]]: có nước ngay cả khi quanh đó không có giọt nào;
- nó dập tắt [[Campfire]]. Nhóm lại bằng một cây đuốc, [[Flint]] hoặc [[FlintAndSteel]].

## Lệnh

Trên máy chủ, các lệnh này cần quyền người điều hành; trong thế giới chơi đơn thì bạn luôn dùng được. Xem [[guide:commands|lệnh]].

| Lệnh | Tác dụng |
|---|---|
| /time set day | Đưa đồng hồ tới buổi trưa kế tiếp |
| /time set night | Đưa đồng hồ tới nửa đêm kế tiếp |
| /weather clear | Làm trời quang |
| /weather rain | Bắt đầu mưa |
| /weather thunder | Bắt đầu giông bão |

Đồng hồ chỉ đi tới. Thời tiết đặt bằng lệnh kéo dài như thời tiết tự nhiên cùng loại.
